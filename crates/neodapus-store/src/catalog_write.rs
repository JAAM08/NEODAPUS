//! Escritura del catálogo.
//!
//! - [`write_changes`]: guardado **en sitio** (`docs/DISEÑO_M1.2.md` §8.4.6).
//!   Ningún recurso se borra y reinserta: conserva su id, su `uid` y todas sus
//!   referencias, y los triggers y llaves foráneas están activos todo el tiempo.
//! - [`write_all`]: contenido completo en un archivo cuyas tablas están vacías y
//!   sin triggers (archivo nuevo, «Guardar como», obra de un esquema anterior).
//!   Es lo único, con la migración, que escribe marcas de repetición heredada.
//!
//! En las tablas protegidas solo hay `INSERT` y `UPDATE … WHERE id`; nunca
//! `REPLACE` ni `ON CONFLICT` (lo comprueba una prueba sobre este código).

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use neodapus_app::StoreFailure;
use neodapus_domain::{
    Attachment, AttachmentOwner, Catalog, CurrencyRole, Entity, Family, KindData, MergeRecord, PriceRecord, Quote,
    QuoteLine, Resource, ResourceField, ResourceId, ResourceValue, Supplier, TEMP_CODE_MARK, Table, norm_v1,
};
use rusqlite::{Transaction, params};
use rust_decimal::Decimal;

use crate::catalog_read::{ALL_KINDS, DATETIME, VOIDED, counters};
use crate::catalog_schema::TEMP_CODES;
use crate::fault;
use crate::sqlite::{date_to_sql, fail, id_to_sql};
use crate::stored::Writing;

/// Falla al escribir: de SQLite o de una regla que se comprueba antes.
#[derive(Debug)]
pub(crate) enum SaveError {
    Sql(rusqlite::Error),
    Rule(String),
}

impl From<rusqlite::Error> for SaveError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

impl SaveError {
    pub(crate) fn into_failure(self, context: &str) -> StoreFailure {
        match self {
            Self::Sql(e) => fail(context)(e),
            Self::Rule(m) => StoreFailure(format!("{context}: {m}")),
        }
    }
}

type Saved = Result<usize, SaveError>;

fn dec(v: &Option<Decimal>) -> Option<String> {
    v.map(|d| d.to_string())
}

fn money(v: &Option<neodapus_domain::Money>) -> Option<String> {
    v.map(|m| m.0.to_string())
}

fn time(t: DateTime<Utc>) -> String {
    t.format(DATETIME).to_string()
}

fn opt_id(id: Option<u64>) -> rusqlite::Result<Option<i64>> {
    id.map(id_to_sql).transpose()
}

/// Texto temporal único, que nunca choca con uno del usuario (RN‑02 prohíbe
/// U+E000 en las claves; los nombres temporales no sobreviven al guardado).
fn temporary(what: impl std::fmt::Display) -> String {
    format!("{TEMP_CODE_MARK}swap:{what}")
}

// ---------------------------------------------------------------- renglones

fn put_family(tx: &Transaction<'_>, f: &Family, new: bool) -> Saved {
    let sql = if new {
        "INSERT INTO family (id, parent_id, name, name_norm, sort_index) VALUES (?1, ?2, ?3, ?4, ?5)"
    } else {
        "UPDATE family SET parent_id = ?2, name = ?3, name_norm = ?4, sort_index = ?5 WHERE id = ?1"
    };
    Ok(tx.prepare_cached(sql)?.execute(params![
        id_to_sql(f.id)?,
        opt_id(f.parent)?,
        f.name,
        f.name_norm(),
        f.sort_index
    ])?)
}

fn put_supplier(tx: &Transaction<'_>, s: &Supplier, new: bool) -> Saved {
    let sql = if new {
        "INSERT INTO supplier (id, name, name_norm, rfc, contact, phone, email, city, notes, active)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)"
    } else {
        "UPDATE supplier SET name = ?2, name_norm = ?3, rfc = ?4, contact = ?5, phone = ?6, email = ?7, city = ?8,
            notes = ?9, active = ?10 WHERE id = ?1"
    };
    Ok(tx.prepare_cached(sql)?.execute(params![
        id_to_sql(s.id)?,
        s.name,
        s.name_norm(),
        s.rfc,
        s.contact,
        s.phone,
        s.email,
        s.city,
        s.notes,
        s.active
    ])?)
}

/// El mismo número, escrito igual: 1.5 y 1.50 no lo son.
fn exact(a: Option<Decimal>, b: Option<Decimal>) -> bool {
    a.map(|n| n.serialize()) == b.map(|n| n.serialize())
}

/// Ficha común de un recurso. Un alta (`legacy`) lleva su marca de repetición heredada: solo la
/// escritura completa la pone; una en sitio entra con `false`. Al actualizar (`old`) solo se
/// escriben los datos que cambiaron: volver a escribir los demás, con sus índices, era casi la
/// mitad del tiempo de guardar 50 000 recursos cambiados (D‑190). No toca `uid`, `legacy_dup`
/// ni `merged_into`.
fn put_resource(tx: &Transaction<'_>, old: Option<&Resource>, r: &Resource, legacy: bool) -> Saved {
    use rusqlite::types::Value;
    let mut names: Vec<&str> = Vec::with_capacity(33);
    let mut values: Vec<Value> = Vec::with_capacity(33);
    // Se escribe si es un alta o si `$datum` no es igual en los dos.
    macro_rules! put {
        ($($column:literal: |$x:ident| $datum:expr => $value:expr;)*) => {$(
            if old.is_none_or(|$x| $datum) {
                names.push($column);
                values.push($value.into());
            }
        )*};
    }
    let (p, i) = (r.price.as_ref(), &r.indices);
    let national = |r: &Resource| r.price.as_ref().and_then(|p| p.national).map(|m| m.0);
    let foreign = |r: &Resource| r.price.as_ref().and_then(|p| p.foreign).map(|m| m.0);
    // Al que cambia de clave o de naturaleza se le puso antes una temporal: van las tres.
    let moved = |o: &Resource| o.kind != r.kind || o.code != r.code;
    let date = |r: &Resource| r.price.as_ref().map(|p| p.date);
    put! {
        "kind": |o| moved(o) => r.kind.key().to_string();
        "code": |o| moved(o) => r.code.clone();
        "code_norm": |o| moved(o) => r.code_norm();
        "user_code": |o| o.user_code != r.user_code => r.user_code.clone();
        "description": |o| o.description != r.description => r.description.clone();
        "unit": |o| o.unit != r.unit => r.unit.clone();
        "subkind": |o| o.subkind != r.subkind => r.subkind.map(|s| s.key().to_string());
        "is_compound": |o| o.is_compound != r.is_compound => i64::from(r.is_compound);
        "percent_base": |o| o.percent_base != r.percent_base => r.percent_base.map(|b| b.key().to_string());
        "family_id": |o| o.family != r.family => opt_id(r.family)?;
        "supplier_id": |o| o.supplier != r.supplier => opt_id(r.supplier)?;
        "resource_date": |o| o.date != r.date => date_to_sql(r.date);
        "cost_national": |o| !exact(national(o), national(r)) => p.and_then(|p| money(&p.national));
        "cost_foreign": |o| !exact(foreign(o), foreign(r)) => p.and_then(|p| money(&p.foreign));
        "cost_date": |o| date(o) != date(r) => date_to_sql(p.map(|p| p.date));
        "cost_origin": |o| o.cost_origin != r.cost_origin => r.cost_origin.key().to_string();
        "formula_national": |o| o.formula_national != r.formula_national => r.formula_national.clone();
        "formula_foreign": |o| o.formula_foreign != r.formula_foreign => r.formula_foreign.clone();
        "index1": |o| !exact(o.indices[0], i[0]) => dec(&i[0]);
        "index2": |o| !exact(o.indices[1], i[1]) => dec(&i[1]);
        "index3": |o| !exact(o.indices[2], i[2]) => dec(&i[2]);
        "index4": |o| !exact(o.indices[3], i[3]) => dec(&i[3]);
        "index5": |o| !exact(o.indices[4], i[4]) => dec(&i[4]);
        "index6": |o| !exact(o.indices[5], i[5]) => dec(&i[5]);
        "weight_kg": |o| !exact(o.weight_kg, r.weight_kg) => dec(&r.weight_kg);
        "inegi_index": |o| o.inegi_index != r.inegi_index => r.inegi_index.clone();
        "specs": |o| o.specs != r.specs => r.specs.clone();
        "status": |o| o.status != r.status => r.status.key().to_string();
        "created": |o| o.created != r.created => r.created.map(time);
        "updated": |o| o.updated != r.updated => r.updated.map(time);
    }
    values.push(id_to_sql(r.id.0)?.into());
    let sql = if old.is_none() {
        values.push(r.uid.clone().into());
        values.push(i64::from(legacy).into());
        let marks = vec!["?"; values.len()].join(", ");
        format!("INSERT INTO resource ({}, id, uid, legacy_dup) VALUES ({marks})", names.join(", "))
    } else if names.is_empty() {
        return Ok(0); // cambió algo que va en otra tabla
    } else {
        format!("UPDATE resource SET {} = ? WHERE id = ?", names.join(" = ?, "))
    };
    let rows = tx.prepare_cached(&sql)?.execute(rusqlite::params_from_iter(values))?;
    if rows != 1 {
        return Err(SaveError::Rule(format!("el recurso «{}» no está en el archivo", r.code)));
    }
    Ok(rows)
}

fn put_merged_into(tx: &Transaction<'_>, r: &Resource) -> Saved {
    Ok(tx
        .prepare_cached("UPDATE resource SET merged_into = ?2 WHERE id = ?1")?
        .execute(params![id_to_sql(r.id.0)?, opt_id(r.merged_into.map(|t| t.0))?])?)
}

/// Datos por naturaleza. Son tablas puramente dependientes: se actualizan por
/// su llave; al cambiar de naturaleza se borra la fila anterior.
fn put_kind_data(tx: &Transaction<'_>, id: ResourceId, old: &KindData, new: &KindData) -> Saved {
    if old == new {
        return Ok(0);
    }
    let sid = id_to_sql(id.0)?;
    let mut rows = 0;
    if old.kind() != new.kind() {
        let sql = match old {
            KindData::None => None,
            KindData::Material(_) => Some("DELETE FROM resource_material WHERE resource_id = ?1"),
            KindData::Labor(_) => Some("DELETE FROM resource_labor WHERE resource_id = ?1"),
            KindData::Equipment(_) => Some("DELETE FROM resource_equipment WHERE resource_id = ?1"),
            KindData::Work(_) => Some("DELETE FROM resource_work WHERE resource_id = ?1"),
        };
        if let Some(sql) = sql {
            rows += tx.execute(sql, [sid])?;
        }
    }
    rows += match new {
        KindData::None => 0,
        KindData::Material(m) => tx.execute(
            "INSERT INTO resource_material (resource_id, brand, country, origin) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (resource_id) DO UPDATE SET brand = excluded.brand, country = excluded.country,
                origin = excluded.origin",
            params![sid, m.brand, m.country, m.origin.map(|o| o.key())],
        )?,
        KindData::Labor(l) => tx.execute(
            "INSERT INTO resource_labor (resource_id, imss_class) VALUES (?1, ?2)
             ON CONFLICT (resource_id) DO UPDATE SET imss_class = excluded.imss_class",
            params![sid, l.imss_class],
        )?,
        KindData::Equipment(e) => tx.execute(
            "INSERT INTO resource_equipment (resource_id, ownership, origin, brand, model, plates, serial, country,
                capacity, useful_life_hours, hours_used, owner)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT (resource_id) DO UPDATE SET ownership = excluded.ownership, origin = excluded.origin,
                brand = excluded.brand, model = excluded.model, plates = excluded.plates, serial = excluded.serial,
                country = excluded.country, capacity = excluded.capacity,
                useful_life_hours = excluded.useful_life_hours, hours_used = excluded.hours_used,
                owner = excluded.owner",
            params![
                sid,
                e.ownership.map(|o| o.key()),
                e.origin.map(|o| o.key()),
                e.brand,
                e.model,
                e.plates,
                e.serial,
                e.country,
                e.capacity,
                dec(&e.useful_life_hours),
                dec(&e.hours_used),
                e.owner
            ],
        )?,
        KindData::Work(w) => tx.execute(
            "INSERT INTO resource_work (resource_id, scope) VALUES (?1, ?2)
             ON CONFLICT (resource_id) DO UPDATE SET scope = excluded.scope",
            params![sid, w.scope],
        )?,
    };
    Ok(rows)
}

fn put_values(
    tx: &Transaction<'_>,
    id: ResourceId,
    old: &BTreeMap<u64, ResourceValue>,
    new: &BTreeMap<u64, ResourceValue>,
) -> Saved {
    let sid = id_to_sql(id.0)?;
    let mut rows = 0;
    for f in old.keys().filter(|f| !new.contains_key(f)) {
        rows += tx.execute(
            "DELETE FROM resource_value WHERE resource_id = ?1 AND field_id = ?2",
            params![sid, id_to_sql(*f)?],
        )?;
    }
    for (f, v) in new.iter().filter(|(f, v)| old.get(f) != Some(v)) {
        let text = match v {
            ResourceValue::Text(t) => t.clone(),
            ResourceValue::Number(n) => n.to_string(),
            ResourceValue::Date(d) => date_to_sql(Some(*d)).unwrap_or_default(),
            ResourceValue::Flag(b) => if *b { "1" } else { "0" }.to_string(),
        };
        rows += tx
            .prepare_cached(
                "INSERT INTO resource_value (resource_id, field_id, value) VALUES (?1, ?2, ?3)
                 ON CONFLICT (resource_id, field_id) DO UPDATE SET value = excluded.value",
            )?
            .execute(params![sid, id_to_sql(*f)?, text])?;
    }
    Ok(rows)
}

fn put_origin(tx: &Transaction<'_>, old: Option<&Resource>, r: &Resource) -> Saved {
    let before = old.and_then(|o| o.origin.as_ref());
    if before == r.origin.as_ref() {
        return Ok(0);
    }
    let sid = id_to_sql(r.id.0)?;
    let Some(o) = &r.origin else {
        return Ok(tx.execute("DELETE FROM resource_origin WHERE resource_id = ?1", [sid])?);
    };
    Ok(tx.execute(
        "INSERT INTO resource_origin (resource_id, library_file_uid, origin_uid, library_name, copied_at,
            copied_cost_national, copied_cost_foreign, copied_price_date) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT (resource_id) DO UPDATE SET library_file_uid = excluded.library_file_uid,
            origin_uid = excluded.origin_uid, library_name = excluded.library_name, copied_at = excluded.copied_at,
            copied_cost_national = excluded.copied_cost_national, copied_cost_foreign = excluded.copied_cost_foreign,
            copied_price_date = excluded.copied_price_date",
        params![
            sid,
            o.library_file_uid,
            o.origin_uid,
            o.library_name,
            time(o.copied_at),
            money(&o.copied_national),
            money(&o.copied_foreign),
            date_to_sql(o.copied_price_date)
        ],
    )?)
}

fn put_field(tx: &Transaction<'_>, f: &ResourceField, new: bool) -> Saved {
    let sql = if new {
        "INSERT INTO resource_field (id, sort_index, scope, name, kind, decimals, expression, description, comment,
            max_length, format, currency) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)"
    } else {
        "UPDATE resource_field SET sort_index = ?2, scope = ?3, name = ?4, kind = ?5, decimals = ?6, expression = ?7,
            description = ?8, comment = ?9, max_length = ?10, format = ?11, currency = ?12 WHERE id = ?1"
    };
    Ok(tx.execute(
        sql,
        params![
            id_to_sql(f.id)?,
            f.sort_index,
            f.scope.map_or(ALL_KINDS, |k| k.key()),
            f.name,
            f.kind.key(),
            f.decimals,
            f.expression,
            f.description,
            f.comment,
            f.max_length,
            f.format.key(),
            f.currency
        ],
    )?)
}

fn put_quote(tx: &Transaction<'_>, q: &Quote, new: bool) -> Saved {
    let sql = if new {
        "INSERT INTO quote (id, supplier_id, quote_date, valid_until, folio, currency_role, default_tax_mode,
            default_tax_rate, status, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)"
    } else {
        "UPDATE quote SET supplier_id = ?2, quote_date = ?3, valid_until = ?4, folio = ?5, currency_role = ?6,
            default_tax_mode = ?7, default_tax_rate = ?8, status = ?9, notes = ?10 WHERE id = ?1"
    };
    Ok(tx.execute(
        sql,
        params![
            id_to_sql(q.id)?,
            id_to_sql(q.supplier)?,
            date_to_sql(Some(q.date)),
            date_to_sql(q.valid_until),
            q.folio,
            q.currency.key(),
            q.default_tax_mode.key(),
            dec(&q.default_tax_rate),
            if q.voided { VOIDED } else { "vigente" },
            q.notes
        ],
    )?)
}

fn put_quote_line(tx: &Transaction<'_>, l: &QuoteLine, new: bool) -> Saved {
    let sql = if new {
        "INSERT INTO quote_line (id, quote_id, resource_id, sort_index, supplier_description, quoted_unit,
            original_price, tax_mode, tax_rate, unit_factor, net_price, comparable_price)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)"
    } else {
        "UPDATE quote_line SET quote_id = ?2, resource_id = ?3, sort_index = ?4, supplier_description = ?5,
            quoted_unit = ?6, original_price = ?7, tax_mode = ?8, tax_rate = ?9, unit_factor = ?10, net_price = ?11,
            comparable_price = ?12 WHERE id = ?1"
    };
    Ok(tx.prepare_cached(sql)?.execute(params![
        id_to_sql(l.id)?,
        id_to_sql(l.quote)?,
        id_to_sql(l.resource.0)?,
        l.sort_index,
        l.supplier_description,
        l.quoted_unit,
        l.original_price.0.to_string(),
        l.tax_mode.key(),
        dec(&l.tax_rate),
        l.unit_factor.to_string(),
        money(&l.net_price),
        money(&l.comparable_price)
    ])?)
}

/// Agrega un registro al historial. Es la única escritura de `price_record`,
/// además del cambio de nota.
fn insert_price(tx: &Transaction<'_>, r: &PriceRecord) -> Saved {
    let (s, prev) = (&r.snapshot, r.previous.as_ref());
    let (price, captured) = (r.price.as_ref(), r.captured());
    let (final_cost, final_error) = match price.map(|p| &p.final_cost) {
        Some(Ok(v)) => (Some(v.0.to_string()), None),
        Some(Err(e)) => (None, Some(e.as_str())),
        None => (None, None),
    };
    Ok(tx
        .prepare_cached(
            "INSERT INTO price_record (id, resource_id, cost_national, cost_foreign, price_date,
                prev_cost_national, prev_cost_foreign, prev_price_date,
                currency_obra, currency_national, currency_foreign, factor_national, factor_foreign,
                formula_national, formula_national_source, formula_foreign, formula_foreign_source,
                index1, index2, index3, index4, index5, index6, rounding_strategy, calc_version,
                base_cost, final_cost, final_error, recorded_at, origin, quote_line_id, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21,
                ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32)",
        )?
        .execute(params![
            id_to_sql(r.id)?,
            id_to_sql(r.resource.0)?,
            captured.and_then(|p| money(&p.national)),
            captured.and_then(|p| money(&p.foreign)),
            date_to_sql(captured.map(|p| p.date)),
            prev.and_then(|p| money(&p.national)),
            prev.and_then(|p| money(&p.foreign)),
            date_to_sql(prev.map(|p| p.date)),
            s.currency_project,
            s.currency_national,
            s.currency_foreign,
            s.factor_national.to_string(),
            dec(&s.factor_foreign),
            s.formula_national,
            s.formula_national_source.key(),
            s.formula_foreign,
            s.formula_foreign_source.key(),
            dec(&s.indices[0]),
            dec(&s.indices[1]),
            dec(&s.indices[2]),
            dec(&s.indices[3]),
            dec(&s.indices[4]),
            dec(&s.indices[5]),
            s.rounding.key(),
            s.calc_version,
            price.map(|p| p.base_cost.0.to_string()),
            final_cost,
            final_error,
            time(r.recorded_at),
            r.origin.key(),
            opt_id(r.quote_line)?,
            r.note
        ])?)
}

fn insert_merge(tx: &Transaction<'_>, m: &MergeRecord) -> Saved {
    let mut rows = tx.execute(
        "INSERT INTO merge_record (id, target_id, merged_at, reverted_at, note) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id_to_sql(m.id)?, id_to_sql(m.target.0)?, time(m.merged_at), m.reverted_at.map(time), m.note],
    )?;
    for s in &m.sources {
        rows += tx.execute(
            "INSERT INTO merge_source (merge_id, source_id, prev_status, moved_uses) VALUES (?1, ?2, ?3, ?4)",
            params![id_to_sql(m.id)?, id_to_sql(s.resource.0)?, s.previous_status.key(), s.moved_uses],
        )?;
    }
    Ok(rows)
}

fn insert_attachment(tx: &Transaction<'_>, a: &Attachment, w: &mut Writing<'_>) -> Saved {
    let (resource, supplier, quote) = match a.owner {
        AttachmentOwner::Resource(r) => (Some(r.0), None, None),
        AttachmentOwner::Supplier(s) => (None, Some(s), None),
        AttachmentOwner::Quote(q) => (None, None, Some(q)),
    };
    let mut rows = tx.execute(
        "INSERT INTO attachment (id, resource_id, supplier_id, quote_id, file_name, media_type, size_bytes,
            hash_algorithm, hash, added, description) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            id_to_sql(a.id)?,
            opt_id(resource)?,
            opt_id(supplier)?,
            opt_id(quote)?,
            a.file_name,
            a.media_type,
            // Lo anotado, que no se corrige aunque el contenido mida otra cosa.
            i64::try_from(a.data.size()).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?,
            a.hash_algorithm,
            a.hash,
            time(a.added),
            a.description
        ],
    )?;
    rows += w.put(tx, a)?;
    Ok(rows)
}

fn write_currencies(tx: &Transaction<'_>, old: Option<&Catalog>, c: &Catalog) -> Saved {
    let mut rows = 0;
    for role in CurrencyRole::ALL {
        let before = old.and_then(|o| o.currencies.get(role));
        match c.currencies.get(role) {
            now if now == before => {}
            None => rows += tx.execute("DELETE FROM currency WHERE role = ?1", [role.key()])?,
            Some(m) => {
                rows += tx.execute(
                    "INSERT INTO currency (role, code, name, symbol, abbreviation, fraction, factor)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                     ON CONFLICT (role) DO UPDATE SET code = excluded.code, name = excluded.name,
                        symbol = excluded.symbol, abbreviation = excluded.abbreviation, fraction = excluded.fraction,
                        factor = excluded.factor",
                    params![role.key(), m.code, m.name, m.symbol, m.abbreviation, m.fraction, m.factor.to_string()],
                )?;
            }
        }
    }
    if let Some(o) = old {
        for (k, p, _) in o.formulas.iter().filter(|(k, p, _)| c.formulas.get(*k, *p).is_none()) {
            rows += tx.execute("DELETE FROM cost_formula WHERE kind = ?1 AND part = ?2", [k.key(), p.key()])?;
        }
    }
    for (k, p, e) in c.formulas.iter().filter(|(k, p, e)| old.and_then(|o| o.formulas.get(*k, *p)) != Some(e)) {
        rows += tx.execute(
            "INSERT INTO cost_formula (kind, part, expression) VALUES (?1, ?2, ?3)
             ON CONFLICT (kind, part) DO UPDATE SET expression = excluded.expression",
            [k.key(), p.key(), e],
        )?;
    }
    Ok(rows)
}

/// Contadores del catálogo que cambiaron. `app_meta` no es una tabla protegida.
pub(crate) fn write_counters(tx: &Transaction<'_>, old: Option<&Catalog>, c: &Catalog) -> Result<(), SaveError> {
    let before = old.map(counters);
    for (i, (key, value)) in counters(c).into_iter().enumerate() {
        if before.is_none_or(|b| b[i].1 != value) {
            tx.execute(
                "INSERT INTO app_meta (key, value) VALUES (?1, ?2)
                 ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                params![key, value.to_string()],
            )?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- completo

/// Escribe el catálogo entero en tablas vacías **sin triggers**: conserva las
/// marcas de repetición heredada, que los triggers no dejarían entrar. Quien la
/// llama crea después los triggers y verifica el archivo antes de confirmar.
pub(crate) fn write_all(tx: &Transaction<'_>, c: &Catalog, w: &mut Writing<'_>) -> Saved {
    let mut rows = write_currencies(tx, None, c)?;
    // Primero las familias y luego las subfamilias.
    for f in c.families.all().iter().filter(|f| f.parent.is_none()) {
        rows += put_family(tx, f, true)?;
    }
    for f in c.families.all().iter().filter(|f| f.parent.is_some()) {
        rows += put_family(tx, f, true)?;
    }
    for s in c.suppliers.all() {
        rows += put_supplier(tx, s, true)?;
    }
    for r in c.resources.all() {
        rows += put_resource(tx, None, r, c.resources.is_legacy_duplicate(r.id))?;
    }
    for r in c.resources.all().iter().filter(|r| r.merged_into.is_some()) {
        put_merged_into(tx, r)?;
    }
    let empty = Catalog { currencies: c.currencies.clone(), formulas: c.formulas.clone(), ..Catalog::default() };
    rows += write_dependents(tx, &empty, c, w)?;
    write_counters(tx, None, c)?;
    Ok(rows)
}

// ---------------------------------------------------------------- en sitio

/// Diferencias entre dos listas por identificador.
struct Diff<'a, T> {
    new: Vec<&'a T>,
    changed: Vec<(&'a T, &'a T)>,
    removed: Vec<&'a T>,
}

fn diff<'a, T: Entity + PartialEq>(old: &'a Table<T>, new: &'a Table<T>) -> Diff<'a, T> {
    diff_items(old.all(), new.all(), |id| old.get(id), |id| new.get(id))
}

fn diff_items<'a, T: Entity + PartialEq>(
    old: &'a [T],
    new: &'a [T],
    in_old: impl Fn(u64) -> Option<&'a T>,
    in_new: impl Fn(u64) -> Option<&'a T>,
) -> Diff<'a, T> {
    let mut d = Diff { new: Vec::new(), changed: Vec::new(), removed: Vec::new() };
    for x in new {
        match in_old(x.raw_id()) {
            None => d.new.push(x),
            Some(o) if o != x => d.changed.push((o, x)),
            _ => {}
        }
    }
    d.removed = old.iter().filter(|x| in_new(x.raw_id()).is_none()).collect();
    d
}

/// Renglones dependientes de los recursos (paso 5): campos, datos por
/// naturaleza, valores, ligas, cotizaciones, historial, homologaciones y
/// adjuntos. Los recursos ya están en su forma final.
fn write_dependents(tx: &Transaction<'_>, base: &Catalog, doc: &Catalog, w: &mut Writing<'_>) -> Saved {
    let mut rows = 0;
    let fields = diff(&base.fields, &doc.fields);
    for f in &fields.new {
        rows += put_field(tx, f, true)?;
    }
    for (_, f) in &fields.changed {
        rows += put_field(tx, f, false)?;
    }
    let (no_values, no_data) = (BTreeMap::new(), KindData::None);
    for r in doc.resources.all() {
        let old = survivor(base, r);
        if old == Some(r) {
            continue;
        }
        rows += put_kind_data(tx, r.id, old.map_or(&no_data, |o| &o.data), &r.data)?;
        rows += put_values(tx, r.id, old.map_or(&no_values, |o| &o.values), &r.values)?;
        rows += put_origin(tx, old, r)?;
    }
    let quotes = diff(&base.quotes, &doc.quotes);
    for q in &quotes.new {
        rows += put_quote(tx, q, true)?;
    }
    for (_, q) in &quotes.changed {
        rows += put_quote(tx, q, false)?;
    }
    let lines = diff(&base.quote_lines, &doc.quote_lines);
    for l in &lines.new {
        rows += put_quote_line(tx, l, true)?;
    }
    for (_, l) in &lines.changed {
        rows += put_quote_line(tx, l, false)?;
    }
    for r in doc.resources.all() {
        let known = survivor(base, r).and_then(|_| base.prices.of(r.id)).map_or(&[][..], |h| h.records());
        for (i, rec) in doc.prices.of(r.id).map_or(&[][..], |h| h.records()).iter().enumerate() {
            match known.get(i) {
                None => rows += insert_price(tx, rec)?,
                Some(o) if o.note != rec.note => {
                    rows += tx.execute(
                        "UPDATE price_record SET note = ?2 WHERE id = ?1",
                        params![id_to_sql(rec.id)?, rec.note],
                    )?;
                }
                Some(_) => {}
            }
        }
    }
    let merges = diff(&base.merges, &doc.merges);
    for m in &merges.new {
        rows += insert_merge(tx, m)?;
    }
    for (o, m) in &merges.changed {
        let id = id_to_sql(m.id)?;
        if o.reverted_at != m.reverted_at {
            rows += tx.execute(
                "UPDATE merge_record SET reverted_at = ?2 WHERE id = ?1",
                params![id, m.reverted_at.map(time)],
            )?;
        }
        if o.note != m.note {
            rows += tx.execute("UPDATE merge_record SET note = ?2 WHERE id = ?1", params![id, m.note])?;
        }
    }
    let files = diff(&base.attachments, &doc.attachments);
    for a in &files.new {
        rows += insert_attachment(tx, a, w)?;
    }
    for (_, a) in &files.changed {
        rows += tx.execute(
            "UPDATE attachment SET file_name = ?2, media_type = ?3, description = ?4 WHERE id = ?1",
            params![id_to_sql(a.id)?, a.file_name, a.media_type, a.description],
        )?;
    }
    for f in &fields.removed {
        rows += tx.execute("DELETE FROM resource_field WHERE id = ?1", [id_to_sql(f.id)?])?;
    }
    Ok(rows)
}

/// El mismo recurso (id y `uid`) en la base, si ya existía.
fn survivor<'a>(base: &'a Catalog, r: &Resource) -> Option<&'a Resource> {
    base.resources.get(r.id).filter(|o| o.uid == r.uid)
}

/// Lo que el archivo no dejaría hacer se dice antes con un mensaje claro: el
/// historial y las homologaciones solo crecen, y un adjunto no cambia de dueño
/// ni de contenido.
fn check_append_only(base: &Catalog, doc: &Catalog) -> Result<(), SaveError> {
    let rule = |m: String| Err(SaveError::Rule(m));
    for r in doc.resources.all().iter().filter(|r| survivor(base, r).is_some()) {
        let (old, new) = (base.prices.of(r.id), doc.prices.of(r.id));
        if old == new {
            continue; // casi siempre, y si comparten los registros no hay que leerlos
        }
        let old = old.map_or(&[][..], |h| h.records());
        let new = new.map_or(&[][..], |h| h.records());
        let same = |a: &PriceRecord, b: &PriceRecord| {
            // Casi siempre son iguales con todo y nota: copiarlos solo para comparar era lento.
            a == b
                || PriceRecord { note: String::new(), ..a.clone() } == PriceRecord { note: String::new(), ..b.clone() }
        };
        if new.len() < old.len() || old.iter().zip(new).any(|(a, b)| !same(a, b)) {
            return rule(format!(
                "el historial de precios de «{}» solo se agrega; sus registros no se borran ni se modifican",
                r.code
            ));
        }
    }
    let merges = diff(&base.merges, &doc.merges);
    let only_reverted = |o: &MergeRecord, m: &MergeRecord| {
        (o.reverted_at.is_none() || o.reverted_at == m.reverted_at)
            && MergeRecord { reverted_at: m.reverted_at, note: m.note.clone(), ..o.clone() } == *m
    };
    if !merges.removed.is_empty() || merges.changed.iter().any(|(o, m)| !only_reverted(o, m)) {
        return rule("los registros de homologación no se borran ni se modifican; solo se anota su reversión".into());
    }
    for (o, a) in diff(&base.attachments, &doc.attachments).changed {
        if (o.owner, &o.data, &o.hash, &o.hash_algorithm, o.added)
            != (a.owner, &a.data, &a.hash, &a.hash_algorithm, a.added)
        {
            return rule(format!(
                "el documento adjunto «{}» no cambia de dueño ni de contenido; agregue otro",
                o.file_name
            ));
        }
    }
    neodapus_app::quotes::check_saved(base, doc).map_err(SaveError::Rule)
}

/// Guarda en sitio las diferencias entre `base` y `doc`, dentro de la transacción
/// de quien la llama. `base` debe ser lo que hay en el archivo **y** lo que la
/// sesión conocía: lo que falta en `doc` se elimina como decisión del usuario.
/// Quien la llama lo asegura con [`crate::conflict::check`].
pub(crate) fn write_changes(tx: &Transaction<'_>, base: &Catalog, doc: &Catalog, w: &mut Writing<'_>) -> Saved {
    if base == doc {
        return Ok(0);
    }
    check_append_only(base, doc)?;
    let mut rows = 0;
    let del = |sql: &str, id: u64| -> Saved { Ok(tx.execute(sql, [id_to_sql(id)?])?) };

    // Antes del paso 1: adjuntos quitados y cotizaciones eliminadas, en el orden
    // de RN‑42 (adjuntos, renglones, cotización). Un renglón aplicado o un
    // adjunto que quede lo rechazan las llaves RESTRICT.
    for a in diff(&base.attachments, &doc.attachments).removed {
        rows += del("DELETE FROM attachment WHERE id = ?1", a.id)?;
    }
    for l in diff(&base.quote_lines, &doc.quote_lines).removed {
        rows += del("DELETE FROM quote_line WHERE id = ?1", l.id)?;
    }
    for q in diff(&base.quotes, &doc.quotes).removed {
        rows += del("DELETE FROM quote WHERE id = ?1", q.id)?;
    }
    rows += write_currencies(tx, Some(base), doc)?;

    // Familias y proveedores nuevos o cambiados, antes que los recursos que los
    // usan. Sus nombres únicos se liberan con nombres temporales, igual que las
    // claves; los eliminados se borran al final.
    let families =
        diff_items(base.families.all(), doc.families.all(), |id| base.families.get(id), |id| doc.families.get(id));
    let place = |f: &Family| (f.parent, f.name_norm());
    let moved = families.changed.iter().filter(|(o, n)| place(o) != place(n)).map(|(o, _)| *o);
    for f in moved.chain(families.removed.iter().copied()) {
        let t = temporary(f.id);
        tx.execute("UPDATE family SET name = ?2, name_norm = ?2 WHERE id = ?1", params![id_to_sql(f.id)?, t])?;
    }
    for level in [true, false] {
        for f in families.new.iter().filter(|f| f.parent.is_none() == level) {
            rows += put_family(tx, f, true)?;
        }
    }
    for (_, f) in &families.changed {
        rows += put_family(tx, f, false)?;
    }
    let suppliers = diff(&base.suppliers, &doc.suppliers);
    let renamed = suppliers.changed.iter().filter(|(o, n)| o.name_norm() != n.name_norm()).map(|(o, _)| *o);
    for s in renamed.chain(suppliers.removed.iter().copied()) {
        let t = temporary(s.id);
        tx.execute("UPDATE supplier SET name = ?2, name_norm = ?2 WHERE id = ?1", params![id_to_sql(s.id)?, t])?;
    }
    for s in &suppliers.new {
        rows += put_supplier(tx, s, true)?;
    }
    for (_, s) in &suppliers.changed {
        rows += put_supplier(tx, s, false)?;
    }

    // Paso 1: recursos eliminados. Las cascadas quitan sus datos dependientes y
    // el registro inicial; los triggers rechazan cualquier otro caso.
    for r in base.resources.all() {
        if doc.resources.get(r.id).is_none_or(|n| n.uid != r.uid) {
            rows += del("DELETE FROM resource WHERE id = ?1", r.id.0)?;
        }
    }
    fault::check(1)?;

    let changed: Vec<(&Resource, &Resource)> =
        doc.resources.all().iter().filter_map(|n| survivor(base, n).filter(|o| *o != n).map(|o| (o, n))).collect();
    // Paso 2: claves temporales para los que cambian de clave o naturaleza.
    for (o, _) in changed.iter().filter(|(o, n)| (o.kind, o.code_norm()) != (n.kind, n.code_norm())) {
        let t = temporary(&o.uid);
        tx.prepare_cached("UPDATE resource SET code = ?2, code_norm = ?3, legacy_dup = 0 WHERE id = ?1")?
            .execute(params![id_to_sql(o.id.0)?, t, norm_v1(&t)])?;
    }
    fault::check(2)?;

    // Paso 3: valores finales.
    for (o, n) in &changed {
        rows += put_resource(tx, Some(o), n, false)?;
    }
    fault::check(3)?;

    // Paso 4: altas, siempre sin marca. Al final, el recurso que sustituye a
    // cada homologado: puede ser uno que acaba de entrar.
    for r in doc.resources.all().iter().filter(|r| survivor(base, r).is_none()) {
        rows += put_resource(tx, None, r, false)?;
    }
    for r in doc.resources.all() {
        if survivor(base, r).and_then(|o| o.merged_into) != r.merged_into {
            put_merged_into(tx, r)?;
        }
    }
    fault::check(4)?;

    // Paso 5: tablas dependientes, y lo que ya nadie usa.
    rows += write_dependents(tx, base, doc, w)?;
    for level in [false, true] {
        for f in families.removed.iter().filter(|f| f.parent.is_none() == level) {
            rows += del("DELETE FROM family WHERE id = ?1", f.id)?;
        }
    }
    for s in &suppliers.removed {
        rows += del("DELETE FROM supplier WHERE id = ?1", s.id)?;
    }
    fault::check(5)?;

    // Paso 6: ninguna clave ni nombre temporal llega al archivo.
    let temp_names = "SELECT (SELECT count(*) FROM family WHERE substr(name, 1, 1) = char(57344))
                           + (SELECT count(*) FROM supplier WHERE substr(name, 1, 1) = char(57344))";
    for sql in [TEMP_CODES, temp_names] {
        let left: i64 = tx.query_row(sql, [], |r| r.get(0))?;
        if left != 0 {
            return Err(SaveError::Rule("quedó una clave temporal; no se guardó nada".into()));
        }
    }
    write_counters(tx, Some(base), doc)?;
    fault::check(6)?;
    Ok(rows)
}

/// Paso 7: después de confirmar, las marcas del archivo deben ser las que
/// predijo el dominio. Una diferencia es un error del programa: el archivo manda
/// y queda en la bitácora.
pub(crate) fn compare_marks(conn: &rusqlite::Connection, c: &Catalog) -> bool {
    let marks: rusqlite::Result<Vec<i64>> = conn
        .prepare("SELECT id FROM resource WHERE legacy_dup = 1 ORDER BY id")
        .and_then(|mut s| s.query_map([], |r| r.get(0))?.collect());
    let expected: Vec<i64> = c.resources.legacy_duplicates().iter().map(|i| i.0 as i64).collect();
    match marks {
        Ok(m) if m == expected => true,
        other => {
            tracing::error!("las repeticiones heredadas del archivo ({other:?}) no son las esperadas ({expected:?})");
            false
        }
    }
}
