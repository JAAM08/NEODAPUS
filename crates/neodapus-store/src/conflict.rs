//! Conflicto entre dos sesiones que tienen abierto el mismo archivo (C31).
//!
//! Se comparan tres estados: la **base** (lo que la sesión leyó o guardó por
//! última vez), el **archivo** tal como está al guardar y el **documento** que
//! se quiere guardar. Las diferencias entre base y documento son lo que hizo el
//! usuario; las que haya entre base y archivo las hizo otra sesión, y esta no
//! las conoce.
//!
//! Regla: si el contenido del archivo no es exactamente el de la base, no se
//! guarda nada. Vale para todo: catálogo, presupuesto, hoja, versiones y datos
//! generales (D-061), y en una biblioteca, su nombre y descripción. Así, todo lo
//! que después se elimina o cambia lo conocía la sesión, y ninguna lista de casos
//! puede quedar incompleta. No se fusiona: resolverlo es del usuario.

use std::collections::BTreeMap;
use std::path::Path;

use neodapus_app::attachments::shown_name;
use neodapus_app::{ProjectDocument, StoreFailure};
use neodapus_domain::{Budget, BudgetNode, Catalog, Entity, FileKind, LibraryInfo, norm_v1};
use rusqlite::{Connection, Transaction};

use crate::catalog_read::read_catalog;
use crate::catalog_schema::{verify_data, verify_schema};
use crate::incremental::same_row;
use crate::library::read_info;
use crate::sqlite::{SqliteStore, fail};

/// Lo que la sesión conoce del archivo: su contenido completo.
#[derive(Clone, Copy)]
pub(crate) enum Known<'a> {
    Project(&'a ProjectDocument),
    Library(&'a LibraryInfo, &'a Catalog),
}

/// Lo que hay en el archivo al guardar.
pub(crate) struct OnDisk {
    /// Marca del archivo, ver [`crate::sqlite::full_token`].
    pub token: Option<String>,
    /// No tiene ningún dato, ver [`is_blank`]. No se deduce de que falte la marca.
    pub blank: bool,
    /// Venía de antes del catálogo de M1.2 y se acaba de actualizar en esta
    /// transacción: sus `uid` son nuevos. Desde el esquema 5 la actualización conserva
    /// todo, y se compara y se guarda como cualquier otro archivo.
    pub migrated: bool,
}

/// `true` si no hay nada que perder: ninguna tabla tiene filas (archivo nuevo, o
/// el que había se borró). Se pregunta **antes** de migrar, porque la migración
/// escribe datos propios en un archivo nuevo.
pub(crate) fn is_blank(conn: &Connection) -> Result<bool, StoreFailure> {
    let err = || fail("revisión del archivo");
    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite!_%' ESCAPE '!'")
        .and_then(|mut s| s.query_map([], |r| r.get(0))?.collect())
        .map_err(err())?;
    for t in tables {
        let sql = format!("SELECT EXISTS (SELECT 1 FROM \"{}\")", t.replace('"', "\"\""));
        if conn.query_row(&sql, [], |r| r.get(0)).map_err(err())? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Comprueba, dentro de la transacción de guardado y antes de escribir el
/// contenido, que el del archivo es el que conoce la sesión. `token` es la marca
/// que conoce la sesión. Que falte la del archivo no dice nada de su contenido
/// (C32): se compara igual que si fuera otra.
pub(crate) fn check(
    tx: &Transaction<'_>,
    path: &Path,
    disk: &OnDisk,
    token: &str,
    known: Known<'_>,
    chosen: Chosen,
    context: &str,
) -> Result<(), StoreFailure> {
    if disk.blank {
        return Ok(());
    }
    // La marca es única en cada guardado. En una obra de esquema anterior solo
    // cuenta su parte propia: el `file_uid` se acaba de generar. Dos archivos sin
    // marca no son por eso el mismo contenido.
    let save = |t: &str| t.rsplit('/').next().unwrap_or_default().to_string();
    let same = disk
        .token
        .as_deref()
        .is_some_and(|d| !save(d).is_empty() && if disk.migrated { save(d) == save(token) } else { d == token });
    if same {
        return Ok(());
    }
    let (changes, removed) = compare(tx, path, known, disk.migrated).map_err(|e| {
        StoreFailure(format!(
            "{context}: otra sesión modificó este archivo y su contenido no se puede leer: {e}. No se escribió nada y \
             sus cambios siguen aquí, sin guardar; guárdelos con otro nombre"
        ))
    })?;
    if changes.is_empty() { Ok(()) } else { Err(conflict(context, path, chosen, &changes, &removed)) }
}

/// Lo que cambió entre lo que conoce la sesión y lo que hay en el archivo, y los documentos que
/// ya no están en él.
fn compare(
    tx: &Transaction<'_>,
    path: &Path,
    known: Known<'_>,
    migrated: bool,
) -> Result<(Vec<String>, Vec<String>), StoreFailure> {
    let removed = |base: &Catalog, now: &Catalog| {
        let gone = base.attachments.all().iter().filter(|a| now.attachments.get(a.id).is_none());
        gone.map(|a| shown_name(&a.file_name)).collect()
    };
    let kind = match known {
        Known::Project(_) => FileKind::Project,
        Known::Library(..) => FileKind::Library,
    };
    verify_schema(tx, kind)?;
    verify_data(tx)?;
    Ok(match known {
        Known::Project(base) => {
            let now = SqliteStore::read(tx, path)?;
            let mut out = catalog_changes(&base.catalog, &now.catalog, migrated);
            out.extend(project_changes(base, &now));
            (out, removed(&base.catalog, &now.catalog))
        }
        Known::Library(info, catalog) => {
            let now = read_catalog(tx, kind, path)?;
            let mut out = catalog_changes(catalog, &now, migrated);
            if read_info(tx)? != *info {
                out.push("nombre o descripción de la biblioteca".into());
            }
            (out, removed(catalog, &now))
        }
    })
}

/// Si el archivo es el que se abrió o uno de la misma obra que se eligió en «Guardar como».
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Chosen {
    No,
    /// `true`: la obra tiene documentos guardados en el archivo que se abrió.
    Yes {
        documents: bool,
    },
}

/// Mensaje de conflicto. En uno elegido no se sabe si lo cambió otra sesión o es una copia
/// anterior, y no se afirma.
fn conflict(context: &str, path: &Path, chosen: Chosen, changes: &[String], removed: &[String]) -> StoreFailure {
    // Con otro nombre se escriben todos los documentos, y esos ya no están en el archivo.
    let removed = if removed.is_empty() {
        String::new()
    } else {
        format!(
            ". Los documentos que ya no están en el archivo ({}) no se pueden guardar con otro nombre: si siguen aquí, antes quítelos",
            removed.join(", ")
        )
    };
    if let Chosen::Yes { documents } = chosen {
        let documents =
            if documents { ". Si movió la obra, antes regrésela a su lugar: ahí están sus documentos" } else { "" };
        return StoreFailure(format!(
            "{context}: {} es de esta misma obra y tiene un contenido que esta sesión no conoce ({}): pudo guardarlo \
             otra sesión o ser una copia anterior. No se escribió nada y sus cambios siguen aquí, sin guardar. Guárdelos \
             con un nombre nuevo{documents}{removed}",
            path.display(),
            changes.join("; ")
        ));
    }
    StoreFailure(format!(
        "{context}: otra sesión modificó este archivo y esta sesión no conoce esos cambios ({}). \
         No se escribió nada y sus cambios siguen aquí, sin guardar. Abra nuevamente el archivo para resolver el \
         conflicto; si no quiere perder lo suyo, antes guárdelo con otro nombre{removed}",
        changes.join("; ")
    ))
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

fn catalog_changes(base: &Catalog, now: &Catalog, migrated: bool) -> Vec<String> {
    if migrated {
        // Los `uid` y las fechas que pone la migración son otros cada vez.
        if legacy_view(now) == legacy_view(base) { Vec::new() } else { vec!["recursos".to_string()] }
    } else if now == base {
        Vec::new()
    } else {
        describe(base, now)
    }
}

/// Lo que cambió fuera del catálogo. La decisión es de la comparación completa
/// de cada parte; el detalle es para el mensaje.
fn project_changes(base: &ProjectDocument, now: &ProjectDocument) -> Vec<String> {
    let mut out = Vec::new();
    if base.budget != now.budget {
        out.push(describe_budget(&base.budget, &now.budget));
    }
    if base.versions != now.versions {
        let (b, n) = (base.versions.all(), now.versions.all());
        let detail = changes("versiones del presupuesto", b.iter().map(|v| (v.id.0, v)), n.iter().map(|v| (v.id.0, v)));
        out.push(detail.unwrap_or_else(|| "orden o identificadores de las versiones".into()));
    }
    if base.sheet != now.sheet {
        out.push("configuración de la hoja".into());
    }
    let columns = |d: &ProjectDocument| d.resource_columns.stored(d.catalog.fields.all());
    if columns(base) != columns(now) {
        out.push("columnas de los catálogos".into());
    }
    if base.info != now.info {
        out.push("datos generales de la obra".into());
    }
    out
}

fn describe_budget(base: &Budget, now: &Budget) -> String {
    fn rows(b: &Budget) -> impl Iterator<Item = (u64, &BudgetNode)> {
        b.preorder().into_iter().filter_map(|id| b.get(id)).map(|n| (n.id.0, n))
    }
    // Sin su lugar ni su lista de hijos: insertar un concepto no cambia a los demás.
    let same = |a: &BudgetNode, b: &BudgetNode| same_row(a, 0, b, 0) && a.extra == b.extra;
    changes_by("elementos del presupuesto", rows(base), rows(now), same)
        .unwrap_or_else(|| "orden o identificadores del presupuesto".into())
}

/// Altas, cambios y bajas de una tabla, por identificador.
fn changes<'a, T: PartialEq + 'a>(
    what: &str,
    base: impl Iterator<Item = (u64, &'a T)>,
    now: impl Iterator<Item = (u64, &'a T)>,
) -> Option<String> {
    changes_by(what, base, now, |a, b| a == b)
}

fn changes_by<'a, T: 'a>(
    what: &str,
    base: impl Iterator<Item = (u64, &'a T)>,
    now: impl Iterator<Item = (u64, &'a T)>,
    same: impl Fn(&T, &T) -> bool,
) -> Option<String> {
    let (base, now): (BTreeMap<_, _>, BTreeMap<_, _>) = (base.collect(), now.collect());
    let added = now.keys().filter(|id| !base.contains_key(id)).count();
    let removed = base.keys().filter(|id| !now.contains_key(id)).count();
    let edited = now.iter().filter(|(id, x)| base.get(id).is_some_and(|b| !same(b, x))).count();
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
