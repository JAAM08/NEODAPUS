//! Conflicto entre dos sesiones que tienen abierto el mismo archivo (C31).
//!
//! Se comparan tres estados: la **base** (lo que la sesión leyó o guardó por
//! última vez), el **archivo** tal como está al guardar y el **documento** que
//! se quiere guardar. Las diferencias entre base y documento son lo que hizo el
//! usuario; las que haya entre base y archivo las hizo otra sesión, y esta no
//! las conoce.
//!
//! Regla: si el catálogo del archivo no es exactamente el de la base, no se
//! guarda nada. Así, todo lo que después se elimina o cambia en el catálogo lo
//! conocía la sesión, y ninguna lista de casos puede quedar incompleta. No se
//! fusiona: resolverlo es del usuario.
//!
//! El presupuesto, la hoja, las versiones y los datos de la obra siguen la regla
//! aprobada en M1.1 (D-033: si el archivo cambió por fuera, se reescriben).

use std::collections::BTreeMap;

use neodapus_app::StoreFailure;
use neodapus_domain::{Catalog, Entity, FileKind, norm_v1};
use rusqlite::Transaction;

use crate::catalog_read::read_catalog;
use crate::catalog_schema::{verify_data, verify_schema};
use crate::sqlite::fail;

/// Lo que la sesión conoce del archivo: su marca y su catálogo.
#[derive(Clone, Copy)]
pub(crate) struct Known<'a> {
    pub token: &'a str,
    pub catalog: &'a Catalog,
}

/// Comprueba, dentro de la transacción de guardado y antes de escribir el
/// contenido, que el catálogo del archivo es el que conoce la sesión. `on_disk`
/// es la marca del archivo; `migrated`, que venía de un esquema anterior y se
/// acaba de actualizar en esta misma transacción.
pub(crate) fn check(
    tx: &Transaction<'_>,
    kind: FileKind,
    on_disk: Option<&str>,
    known: Known<'_>,
    migrated: bool,
    context: &str,
) -> Result<(), StoreFailure> {
    if on_disk.is_none() && is_blank(tx, kind)? {
        // Archivo nuevo, o el que había se borró: no hay nada que perder.
        return Ok(());
    }
    // La marca es única en cada guardado. En una obra de esquema anterior solo
    // cuenta su parte propia: el `file_uid` se acaba de generar.
    let save = |t: &str| t.rsplit('/').next().unwrap_or_default().to_string();
    let same = match on_disk {
        Some(d) if migrated => !save(d).is_empty() && save(d) == save(known.token),
        Some(d) => d == known.token,
        None => false,
    };
    if same {
        return Ok(());
    }
    verify_schema(tx, kind)?;
    verify_data(tx)?;
    let current = read_catalog(tx, kind)?;
    let changes = if migrated {
        // Los `uid` y las fechas que pone la migración son otros cada vez.
        if legacy_view(&current) == legacy_view(known.catalog) { Vec::new() } else { vec!["recursos".to_string()] }
    } else if current == *known.catalog {
        Vec::new()
    } else {
        describe(known.catalog, &current)
    };
    if changes.is_empty() { Ok(()) } else { Err(conflict(context, &changes)) }
}

/// Mensaje de conflicto.
pub(crate) fn conflict(context: &str, changes: &[String]) -> StoreFailure {
    StoreFailure(format!(
        "{context}: otra sesión modificó el catálogo de este archivo y esta sesión no conoce esos cambios ({}). \
         No se escribió nada y sus cambios siguen aquí, sin guardar. Abra nuevamente el archivo para resolver el \
         conflicto; si no quiere perder lo suyo, antes guárdelo con otro nombre",
        changes.join("; ")
    ))
}

fn is_blank(tx: &Transaction<'_>, kind: FileKind) -> Result<bool, StoreFailure> {
    match kind {
        FileKind::Library => Ok(true),
        FileKind::Project => tx
            .query_row("SELECT NOT EXISTS (SELECT 1 FROM project)", [], |r| r.get(0))
            .map_err(fail("lectura de la obra")),
    }
}

/// Lo que un esquema 1 a 4 guardaba de cada recurso. Sin la fecha: a un costo
/// sin fecha la migración le pone la del día.
fn legacy_view(c: &Catalog) -> Vec<(u64, &'static str, &str, &str, &str, String, String)> {
    let family = |id: Option<u64>| id.and_then(|f| c.families.get(f)).map(|f| norm_v1(&f.name)).unwrap_or_default();
    c.resources
        .all()
        .iter()
        .map(|r| {
            let cost = r.national_cost().0.normalize().to_string();
            (r.id.0, r.kind.key(), r.code.as_str(), r.description.as_str(), r.unit.as_str(), family(r.family), cost)
        })
        .collect()
}

/// Altas, cambios y bajas de una tabla, por identificador.
fn changes<'a, T: PartialEq + 'a>(
    what: &str,
    base: impl Iterator<Item = (u64, &'a T)>,
    now: impl Iterator<Item = (u64, &'a T)>,
) -> Option<String> {
    let (base, now): (BTreeMap<_, _>, BTreeMap<_, _>) = (base.collect(), now.collect());
    let added = now.keys().filter(|id| !base.contains_key(id)).count();
    let removed = base.keys().filter(|id| !now.contains_key(id)).count();
    let edited = now.iter().filter(|(id, x)| base.get(id).is_some_and(|b| b != *x)).count();
    let parts: Vec<String> = [(added, "alta"), (edited, "cambio"), (removed, "baja")]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, w)| format!("{n} {w}{}", if n == 1 { "" } else { "s" }))
        .collect();
    (!parts.is_empty()).then(|| format!("{what}: {}", parts.join(", ")))
}

fn table<'a, T: Entity + PartialEq>(base: &'a [T], now: &'a [T]) -> Option<String> {
    changes(T::WHAT, base.iter().map(|x| (x.raw_id(), x)), now.iter().map(|x| (x.raw_id(), x)))
}

/// Qué cambió otra sesión, para el mensaje. Nunca queda vacío: la decisión ya
/// la tomó la comparación de los dos catálogos completos.
fn describe(base: &Catalog, now: &Catalog) -> Vec<String> {
    let mut out: Vec<String> = [
        changes(
            "recursos",
            base.resources.all().iter().map(|r| (r.id.0, r)),
            now.resources.all().iter().map(|r| (r.id.0, r)),
        ),
        changes("historial de precios", base.prices.all().map(|r| (r.id, r)), now.prices.all().map(|r| (r.id, r))),
        table(base.families.all(), now.families.all()),
        table(base.suppliers.all(), now.suppliers.all()),
        table(base.quotes.all(), now.quotes.all()),
        table(base.quote_lines.all(), now.quote_lines.all()),
        table(base.attachments.all(), now.attachments.all()),
        table(base.merges.all(), now.merges.all()),
        table(base.fields.all(), now.fields.all()),
    ]
    .into_iter()
    .flatten()
    .collect();
    if (&base.currencies, &base.formulas) != (&now.currencies, &now.formulas) {
        out.push("monedas o fórmulas generales".into());
    }
    if out.is_empty() {
        out.push("identificadores del catálogo".into());
    }
    out
}
