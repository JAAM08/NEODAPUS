//! Lectura del catálogo. Todo valor ilegible o incoherente es un error que dice
//! dónde está; nunca se corrige en silencio (D‑036).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use neodapus_app::StoreFailure;
use neodapus_domain::{
    Attachment, AttachmentBlob, AttachmentOwner, CapturedPrice, Catalog, CostOrigin, CostPart, Currency, CurrencyRole,
    CurrencySet, EquipmentData, Family, FamilyTree, FieldFormat, FileKind, FormulaSource, KindData, LaborData,
    MaterialData, MergeRecord, MergeSource, Money, Ownership, PercentBase, PriceBook, PriceChange, PriceRecord,
    PriceSnapshot, Provenance, Quote, QuoteLine, RecordedPrice, Resource, ResourceCatalog, ResourceField,
    ResourceFieldKind, ResourceId, ResourceKind, ResourceOrigin, ResourceStatus, ResourceSubkind, ResourceValue,
    RoundingStrategy, Supplier, Table, TaxMode, WorkData,
};
use rusqlite::{Connection, Row};
use rust_decimal::Decimal;

use crate::sqlite::{date_from_sql, dec_from_sql, fail, id_from_sql, read_counter};
use crate::stored::InFile;

/// Formato de fecha y hora: ISO 8601 en UTC, sin fracciones de segundo.
pub(crate) const DATETIME: &str = "%Y-%m-%dT%H:%M:%SZ";

type Res<T> = Result<T, StoreFailure>;

/// Lee todos los renglones de una consulta y los convierte con `f`.
fn rows<T>(conn: &Connection, what: &str, sql: &str, mut f: impl FnMut(&Fields<'_, '_>) -> Res<T>) -> Res<Vec<T>> {
    let context = format!("lectura de {what}");
    let mut stmt = conn.prepare(sql).map_err(fail(&context))?;
    // SQLite busca una columna por su nombre preguntando el de todas, en cada dato: con miles
    // de renglones es casi todo el tiempo. Se preguntan una vez.
    let columns: Vec<String> = stmt.column_names().map(String::from).collect();
    let mut rows = stmt.query([]).map_err(fail(&context))?;
    let mut out = Vec::new();
    while let Some(row) = rows.next().map_err(fail(&context))? {
        out.push(f(&Fields { row, what, columns: &columns })?);
    }
    Ok(out)
}

/// Renglón leído por nombre de columna, con errores que nombran el campo.
struct Fields<'a, 's> {
    row: &'a Row<'s>,
    what: &'a str,
    columns: &'a [String],
}

impl Fields<'_, '_> {
    fn get<T: rusqlite::types::FromSql>(&self, col: &str) -> Res<T> {
        let found = self.columns.iter().position(|c| c == col);
        let read = found.map_or_else(|| self.row.get(col), |i| self.row.get(i));
        read.map_err(|e| fail(&format!("lectura de {} ({col})", self.what))(e))
    }
    fn text(&self, col: &str) -> Res<String> {
        self.get(col)
    }
    fn field(&self, col: &str) -> String {
        match (self.what, col) {
            ("recursos", "cost_national") => "costo de recurso".into(),
            ("recursos", "cost_date") => "fecha de costo de recurso".into(),
            ("recursos", "resource_date") => "fecha de recurso".into(),
            _ => format!("{} ({col})", self.what),
        }
    }
    /// Convierte un dato. El nombre del campo solo se arma si algo está mal: en una obra
    /// grande son millones de datos.
    fn named<T>(&self, col: &str, read: impl Fn(&str) -> Res<T>) -> Res<T> {
        read("").or_else(|_| read(&self.field(col)))
    }
    fn id(&self, col: &str) -> Res<u64> {
        let v = self.get(col)?;
        self.named(col, |name| id_from_sql(v, name))
    }
    fn opt_id(&self, col: &str) -> Res<Option<u64>> {
        self.get::<Option<i64>>(col)?.map(|v| self.named(col, |name| id_from_sql(v, name))).transpose()
    }
    fn u32(&self, col: &str) -> Res<u32> {
        let v: i64 = self.get(col)?;
        u32::try_from(v).map_err(|_| StoreFailure(format!("valor inválido en {} ({v})", self.field(col))))
    }
    fn flag(&self, col: &str) -> Res<bool> {
        let v = self.get(col)?;
        self.named(col, |name| crate::settings::flag(v, name))
    }
    fn dec(&self, col: &str) -> Res<Decimal> {
        let s = self.text(col)?;
        self.named(col, |name| dec_from_sql(&s, name))
    }
    fn opt_dec(&self, col: &str) -> Res<Option<Decimal>> {
        self.get::<Option<String>>(col)?.map(|s| self.named(col, |name| dec_from_sql(&s, name))).transpose()
    }
    fn money(&self, col: &str) -> Res<Option<Money>> {
        Ok(self.opt_dec(col)?.map(Money))
    }
    fn opt_date(&self, col: &str) -> Res<Option<NaiveDate>> {
        let s: Option<String> = self.get(col)?;
        self.named(col, |name| date_from_sql(s.as_deref(), name))
    }
    fn date(&self, col: &str) -> Res<NaiveDate> {
        self.opt_date(col)?.ok_or_else(|| StoreFailure(format!("falta la fecha en {}", self.field(col))))
    }
    fn opt_time(&self, col: &str) -> Res<Option<DateTime<Utc>>> {
        self.get::<Option<String>>(col)?
            .map(|s| {
                NaiveDateTime::parse_from_str(&s, DATETIME).map(|d| d.and_utc()).map_err(|_| {
                    StoreFailure(format!(
                        "fecha y hora inválida en {} («{s}»); se esperaba AAAA-MM-DDThh:mm:ssZ",
                        self.field(col)
                    ))
                })
            })
            .transpose()
    }
    fn time(&self, col: &str) -> Res<DateTime<Utc>> {
        self.opt_time(col)?.ok_or_else(|| StoreFailure(format!("falta la fecha y hora en {}", self.field(col))))
    }
    fn key<T>(&self, col: &str, parse: fn(&str) -> Option<T>) -> Res<T> {
        let s = self.text(col)?;
        parse(&s).ok_or_else(|| StoreFailure(format!("valor desconocido «{s}» en {}", self.field(col))))
    }
    fn opt_key<T>(&self, col: &str, parse: fn(&str) -> Option<T>) -> Res<Option<T>> {
        match self.get::<Option<String>>(col)? {
            None => Ok(None),
            Some(_) => self.key(col, parse).map(Some),
        }
    }
    fn indices(&self) -> Res<[Option<Decimal>; 6]> {
        let mut v = [None; 6];
        for (i, slot) in v.iter_mut().enumerate() {
            *slot = self.opt_dec(&format!("index{}", i + 1))?;
        }
        Ok(v)
    }
    /// Datos capturados de un precio: los dos costos y la fecha van juntos.
    fn price(&self, national: &str, foreign: &str, date: &str) -> Res<Option<CapturedPrice>> {
        let (n, f) = (self.money(national)?, self.money(foreign)?);
        let d = self.opt_date(date)?;
        match (n.is_some() || f.is_some(), d) {
            (false, None) => Ok(None),
            (true, Some(date)) => Ok(Some(CapturedPrice { national: n, foreign: f, date })),
            (true, None) => Err(StoreFailure(format!("falta la {} en un precio", self.field(date)))),
            (false, Some(_)) => Err(StoreFailure(format!("hay {} sin costo", self.field(date)))),
        }
    }
}

fn inconsistent(e: neodapus_domain::DomainError) -> StoreFailure {
    StoreFailure(format!("catálogo de recursos inconsistente: {e}"))
}

/// Como [`inconsistent`]; si son las homologaciones, dice qué pasó y qué hacer.
fn inconsistent_merges(kind: FileKind, e: neodapus_domain::DomainError) -> StoreFailure {
    let neodapus_domain::DomainError::InvalidValue { field: "homologación", reason } = e else {
        return inconsistent(e);
    };
    let file = match kind {
        FileKind::Project => "la obra",
        FileKind::Library => "la biblioteca",
    };
    StoreFailure(format!(
        "sus homologaciones y sus recursos no coinciden: {reason}. Pasa si {file} se cambió con otro programa o con una \
         versión anterior de NEODAPUS. El archivo quedó como estaba: abra un respaldo, o deshaga ese cambio con el \
         programa donde se hizo"
    ))
}

/// Datos por naturaleza, valores y liga de cada recurso.
#[derive(Default)]
struct Satellites {
    data: BTreeMap<u64, KindData>,
    values: BTreeMap<u64, BTreeMap<u64, ResourceValue>>,
    origins: BTreeMap<u64, ResourceOrigin>,
}

fn read_satellites(conn: &Connection, kind: FileKind, fields: &Table<ResourceField>) -> Res<Satellites> {
    let mut s = Satellites::default();
    let mut put = |found: Vec<(u64, KindData)>| -> Res<()> {
        for (id, d) in found {
            if s.data.insert(id, d).is_some() {
                return Err(StoreFailure(format!("el recurso #{id} tiene datos de dos naturalezas")));
            }
        }
        Ok(())
    };
    put(rows(conn, "datos de materiales", "SELECT * FROM resource_material", |f| {
        let d = MaterialData {
            brand: f.text("brand")?,
            country: f.text("country")?,
            origin: f.opt_key("origin", Provenance::from_key)?,
        };
        Ok((f.id("resource_id")?, KindData::Material(d)))
    })?)?;
    put(rows(conn, "datos de mano de obra", "SELECT * FROM resource_labor", |f| {
        Ok((f.id("resource_id")?, KindData::Labor(LaborData { imss_class: f.text("imss_class")? })))
    })?)?;
    put(rows(conn, "datos de equipo", "SELECT * FROM resource_equipment", |f| {
        let d = EquipmentData {
            ownership: f.opt_key("ownership", Ownership::from_key)?,
            origin: f.opt_key("origin", Provenance::from_key)?,
            owner: f.text("owner")?,
            brand: f.text("brand")?,
            model: f.text("model")?,
            plates: f.text("plates")?,
            serial: f.text("serial")?,
            country: f.text("country")?,
            capacity: f.text("capacity")?,
            useful_life_hours: f.opt_dec("useful_life_hours")?,
            hours_used: f.opt_dec("hours_used")?,
        };
        Ok((f.id("resource_id")?, KindData::Equipment(Box::new(d))))
    })?)?;
    put(rows(conn, "datos de trabajos", "SELECT * FROM resource_work", |f| {
        Ok((f.id("resource_id")?, KindData::Work(WorkData { scope: f.text("scope")? })))
    })?)?;
    for (resource, field, text) in rows(conn, "valores de campos del catálogo", "SELECT * FROM resource_value", |f| {
        Ok((f.id("resource_id")?, f.id("field_id")?, f.text("value")?))
    })? {
        let def = fields.get(field).ok_or_else(|| {
            StoreFailure(format!("el recurso #{resource} tiene un valor del campo {field}, que no existe"))
        })?;
        let label = || format!("campo «{}» del recurso #{resource}", def.name);
        let bad = || StoreFailure(format!("valor inválido en el {} («{text}»)", label()));
        let v = match def.kind {
            ResourceFieldKind::Text => ResourceValue::Text(text),
            ResourceFieldKind::Number => {
                ResourceValue::Number(dec_from_sql(&text, "").or_else(|_| dec_from_sql(&text, &label()))?)
            }
            ResourceFieldKind::Date => {
                let date = date_from_sql(Some(&text), "").or_else(|_| date_from_sql(Some(&text), &label()))?;
                ResourceValue::Date(date.ok_or_else(bad)?)
            }
            ResourceFieldKind::Flag => match text.as_str() {
                "0" => ResourceValue::Flag(false),
                "1" => ResourceValue::Flag(true),
                _ => return Err(bad()),
            },
            ResourceFieldKind::Formula => return Err(bad()),
        };
        s.values.entry(resource).or_default().insert(field, v);
    }
    if kind == FileKind::Project {
        s.origins = rows(conn, "ligas con bibliotecas", "SELECT * FROM resource_origin", |f| {
            let o = ResourceOrigin {
                library_file_uid: f.text("library_file_uid")?,
                origin_uid: f.text("origin_uid")?,
                library_name: f.text("library_name")?,
                copied_at: f.time("copied_at")?,
                copied_national: f.money("copied_cost_national")?,
                copied_foreign: f.money("copied_cost_foreign")?,
                copied_price_date: f.opt_date("copied_price_date")?,
            };
            Ok((f.id("resource_id")?, o))
        })?
        .into_iter()
        .collect();
    }
    Ok(s)
}

fn read_currencies(conn: &Connection) -> Res<CurrencySet> {
    let mut found: BTreeMap<CurrencyRole, Currency> = rows(conn, "monedas", "SELECT * FROM currency", |f| {
        let c = Currency {
            code: f.text("code")?,
            name: f.text("name")?,
            symbol: f.text("symbol")?,
            abbreviation: f.text("abbreviation")?,
            fraction: f.text("fraction")?,
            factor: f.dec("factor")?,
        };
        Ok((f.key("role", CurrencyRole::from_key)?, c))
    })?
    .into_iter()
    .collect();
    let mut need = |role: CurrencyRole| {
        found.remove(&role).ok_or_else(|| StoreFailure(format!("falta la moneda «{}» del catálogo", role.key())))
    };
    let (project, national) = (need(CurrencyRole::Project)?, need(CurrencyRole::National)?);
    Ok(CurrencySet { project, national, foreign: found.remove(&CurrencyRole::Foreign) })
}

fn read_resources(conn: &Connection, sat: &mut Satellites) -> Res<ResourceCatalog> {
    let mut legacy = BTreeSet::new();
    let items = rows(conn, "recursos", "SELECT * FROM resource ORDER BY id", |f| {
        let code = f.text("code")?;
        let raw_id: i64 = f.get("id")?;
        let label = if code.is_empty() { format!("#{raw_id}") } else { format!("«{code}»") };
        let id = id_from_sql(raw_id, &format!("el recurso {label}"))?;
        if f.flag("legacy_dup")? {
            legacy.insert(ResourceId(id));
        }
        Ok(Resource {
            id: ResourceId(id),
            uid: f.text("uid")?,
            kind: f.key("kind", ResourceKind::from_key)?,
            code,
            user_code: f.text("user_code")?,
            description: f.text("description")?,
            unit: f.text("unit")?,
            subkind: f.opt_key("subkind", ResourceSubkind::from_key)?,
            is_compound: f.flag("is_compound")?,
            percent_base: f.opt_key("percent_base", PercentBase::from_key)?,
            family: f.opt_id("family_id")?,
            supplier: f.opt_id("supplier_id")?,
            price: f.price("cost_national", "cost_foreign", "cost_date")?,
            date: f.opt_date("resource_date")?,
            cost_origin: f.key("cost_origin", CostOrigin::from_key)?,
            formula_national: f.text("formula_national")?,
            formula_foreign: f.text("formula_foreign")?,
            indices: f.indices()?,
            weight_kg: f.opt_dec("weight_kg")?,
            inegi_index: f.text("inegi_index")?,
            specs: f.text("specs")?,
            status: f.key("status", ResourceStatus::from_key)?,
            merged_into: f.opt_id("merged_into")?.map(ResourceId),
            created: f.opt_time("created")?,
            updated: f.opt_time("updated")?,
            data: sat.data.remove(&id).unwrap_or_default(),
            values: sat.values.remove(&id).unwrap_or_default(),
            origin: sat.origins.remove(&id),
        })
    })?;
    ResourceCatalog::from_stored(items, legacy).map_err(inconsistent)
}

fn read_prices(conn: &Connection) -> Res<PriceBook> {
    let records = rows(conn, "historial de precios", "SELECT * FROM price_record ORDER BY id", |f| {
        let captured = f.price("cost_national", "cost_foreign", "price_date")?;
        let result = (f.opt_dec("final_cost")?, f.get::<Option<String>>("final_error")?);
        let final_cost = match (captured, result) {
            (Some(_), (Some(v), None)) => Some(Ok(Money(v))),
            (Some(_), (None, Some(e))) => Some(Err(e)),
            (None, (None, None)) => None,
            _ => return Err(StoreFailure("un registro del historial no tiene un solo resultado".into())),
        };
        let price = match (captured, f.money("base_cost")?, final_cost) {
            (Some(captured), Some(base_cost), Some(final_cost)) => {
                Some(RecordedPrice { captured, base_cost, final_cost })
            }
            (None, None, None) => None,
            _ => return Err(StoreFailure("un registro del historial no tiene su costo base".into())),
        };
        Ok(PriceRecord {
            id: f.id("id")?,
            resource: ResourceId(f.id("resource_id")?),
            price,
            previous: f.price("prev_cost_national", "prev_cost_foreign", "prev_price_date")?,
            snapshot: PriceSnapshot {
                currency_project: f.text("currency_obra")?,
                currency_national: f.text("currency_national")?,
                currency_foreign: f.get("currency_foreign")?,
                factor_national: f.dec("factor_national")?,
                factor_foreign: f.opt_dec("factor_foreign")?,
                formula_national: f.text("formula_national")?,
                formula_national_source: f.key("formula_national_source", FormulaSource::from_key)?,
                formula_foreign: f.text("formula_foreign")?,
                formula_foreign_source: f.key("formula_foreign_source", FormulaSource::from_key)?,
                indices: f.indices()?,
                rounding: f.key("rounding_strategy", RoundingStrategy::from_key)?,
                calc_version: f.u32("calc_version")?,
            },
            recorded_at: f.time("recorded_at")?,
            origin: f.key("origin", PriceChange::from_key)?,
            quote_line: f.opt_id("quote_line_id")?,
            note: f.text("note")?,
        })
    })?;
    PriceBook::from_stored(records).map_err(inconsistent)
}

fn read_merges(conn: &Connection, kind: FileKind) -> Res<Table<MergeRecord>> {
    let mut sources: BTreeMap<u64, Vec<MergeSource>> = BTreeMap::new();
    for (id, s) in rows(conn, "homologaciones", "SELECT * FROM merge_source ORDER BY merge_id, source_id", |f| {
        let s = MergeSource {
            resource: ResourceId(f.id("source_id")?),
            previous_status: f.key("prev_status", ResourceStatus::from_key)?,
            moved_uses: f.text("moved_uses")?,
        };
        Ok((f.id("merge_id")?, s))
    })? {
        sources.entry(id).or_default().push(s);
    }
    let merges = rows(conn, "homologaciones", "SELECT * FROM merge_record ORDER BY id", |f| {
        let id = f.id("id")?;
        Ok(MergeRecord {
            id,
            target: ResourceId(f.id("target_id")?),
            merged_at: f.time("merged_at")?,
            reverted_at: f.opt_time("reverted_at")?,
            note: f.text("note")?,
            sources: sources.remove(&id).unwrap_or_default(),
        })
    })?;
    Table::from_stored(merges).map_err(|e| inconsistent_merges(kind, e))
}

/// Las fichas de los documentos. Su contenido no se lee: solo se sabe cuánto mide y que está
/// en `source`.
fn read_attachments(conn: &Connection, source: &Path) -> Res<Table<Attachment>> {
    let sql = "SELECT a.*, octet_length(b.data) AS real_size
                 FROM attachment a JOIN attachment_blob b ON b.attachment_id = a.id ORDER BY a.id";
    let source = std::path::absolute(source).unwrap_or_else(|_| source.to_path_buf());
    let size = |f: &Fields<'_, '_>, col: &str| -> Res<u64> {
        let n: i64 = f.get(col)?;
        u64::try_from(n).map_err(|_| StoreFailure(format!("valor inválido en {} ({n})", f.field(col))))
    };
    let items = rows(conn, "documentos adjuntos", sql, |f| {
        let owner = match (f.opt_id("resource_id")?, f.opt_id("supplier_id")?, f.opt_id("quote_id")?) {
            (Some(r), None, None) => AttachmentOwner::Resource(ResourceId(r)),
            (None, Some(s), None) => AttachmentOwner::Supplier(s),
            (None, None, Some(q)) => AttachmentOwner::Quote(q),
            _ => return Err(StoreFailure("un documento adjunto no tiene un solo dueño".into())),
        };
        let hash = f.text("hash")?;
        Ok(Attachment {
            id: f.id("id")?,
            owner,
            file_name: f.text("file_name")?,
            media_type: f.text("media_type")?,
            hash_algorithm: f.text("hash_algorithm")?,
            hash: hash.clone(),
            added: f.time("added")?,
            description: f.text("description")?,
            data: AttachmentBlob::stored(
                size(f, "size_bytes")?,
                size(f, "real_size")?,
                Arc::new(InFile::new(&source, f.get("id")?, &hash)),
            ),
        })
    })?;
    Table::from_stored(items).map_err(inconsistent)
}

/// Contadores del catálogo en `app_meta`, con su clave.
pub(crate) fn counters(c: &Catalog) -> [(&'static str, u64); 9] {
    [
        ("next_resource_id", c.resources.next_id()),
        ("next_family_id", c.families.next_id()),
        ("next_supplier_id", c.suppliers.next_id()),
        ("next_quote_id", c.quotes.next_id()),
        ("next_quote_line_id", c.quote_lines.next_id()),
        ("next_price_record_id", c.prices.next_id()),
        ("next_merge_id", c.merges.next_id()),
        ("next_resource_field_id", c.fields.next_id()),
        ("next_attachment_id", c.attachments.next_id()),
    ]
}

/// Lee el catálogo completo de una obra o biblioteca y comprueba su coherencia. `source` es
/// el archivo de donde se leerán después sus documentos: `conn` puede ser una copia que se
/// actualizó a este formato.
pub(crate) fn read_catalog(conn: &Connection, kind: FileKind, source: &Path) -> Res<Catalog> {
    let mut formulas = neodapus_domain::CostFormulaSet::default();
    for (k, p, e) in rows(conn, "fórmulas de costo", "SELECT * FROM cost_formula", |f| {
        Ok((f.key("kind", ResourceKind::from_key)?, f.key("part", CostPart::from_key)?, f.text("expression")?))
    })? {
        // «Sin fórmula» es no tener renglón: uno vacío significa que la fórmula se perdió.
        if e.trim().is_empty() {
            let what = format!("la fórmula {} de {} está vacía", p.key(), k.catalog_label());
            return Err(StoreFailure(format!("catálogo de recursos inconsistente: {what}")));
        }
        formulas.set(k, p, &e).map_err(inconsistent)?;
    }
    let families = rows(conn, "familias", "SELECT * FROM family", |f| {
        Ok(Family {
            id: f.id("id")?,
            parent: f.opt_id("parent_id")?,
            name: f.text("name")?,
            sort_index: f.u32("sort_index")?,
        })
    })?;
    let suppliers = rows(conn, "proveedores", "SELECT * FROM supplier", |f| {
        Ok(Supplier {
            id: f.id("id")?,
            name: f.text("name")?,
            rfc: f.text("rfc")?,
            contact: f.text("contact")?,
            phone: f.text("phone")?,
            email: f.text("email")?,
            city: f.text("city")?,
            notes: f.text("notes")?,
            active: f.flag("active")?,
        })
    })?;
    let fields = rows(conn, "campos del catálogo", "SELECT * FROM resource_field", |f| {
        let scope = f.text("scope")?;
        Ok(ResourceField {
            id: f.id("id")?,
            sort_index: f.u32("sort_index")?,
            scope: if scope == ALL_KINDS { None } else { Some(f.key("scope", ResourceKind::from_key)?) },
            name: f.text("name")?,
            kind: f.key("kind", ResourceFieldKind::from_key)?,
            decimals: f.u32("decimals")?,
            expression: f.text("expression")?,
            description: f.text("description")?,
            comment: f.text("comment")?,
            max_length: f.get("max_length")?,
            format: FieldFormat::from_key(&f.text("format")?),
            currency: f.text("currency")?,
        })
    })?;
    let quotes = rows(conn, "cotizaciones", "SELECT * FROM quote", |f| {
        Ok(Quote {
            id: f.id("id")?,
            supplier: f.id("supplier_id")?,
            date: f.date("quote_date")?,
            valid_until: f.opt_date("valid_until")?,
            folio: f.text("folio")?,
            currency: f.key("currency_role", CostPart::from_key)?,
            default_tax_mode: f.key("default_tax_mode", TaxMode::from_key)?,
            default_tax_rate: f.opt_dec("default_tax_rate")?,
            voided: f.text("status")? == VOIDED,
            notes: f.text("notes")?,
        })
    })?;
    let lines = rows(conn, "renglones de cotización", "SELECT * FROM quote_line", |f| {
        Ok(QuoteLine {
            id: f.id("id")?,
            quote: f.id("quote_id")?,
            resource: ResourceId(f.id("resource_id")?),
            sort_index: f.u32("sort_index")?,
            supplier_description: f.text("supplier_description")?,
            quoted_unit: f.text("quoted_unit")?,
            original_price: Money(f.dec("original_price")?),
            tax_mode: f.key("tax_mode", TaxMode::from_key)?,
            tax_rate: f.opt_dec("tax_rate")?,
            unit_factor: f.dec("unit_factor")?,
            net_price: f.money("net_price")?,
            comparable_price: f.money("comparable_price")?,
        })
    })?;
    let fields = Table::from_stored(fields).map_err(inconsistent)?;
    let mut sat = read_satellites(conn, kind, &fields)?;
    let mut c = Catalog {
        currencies: read_currencies(conn)?,
        formulas,
        families: FamilyTree::from_stored(families).map_err(inconsistent)?,
        suppliers: Table::from_stored(suppliers).map_err(inconsistent)?,
        resources: read_resources(conn, &mut sat)?,
        prices: read_prices(conn)?,
        quotes: Table::from_stored(quotes).map_err(inconsistent)?,
        quote_lines: Table::from_stored(lines).map_err(inconsistent)?,
        merges: read_merges(conn, kind)?.into(),
        fields,
        attachments: read_attachments(conn, source)?,
    };
    type SetCounter<'a> = &'a mut dyn FnMut(u64) -> Result<(), neodapus_domain::DomainError>;
    let set = |key: &str, f: SetCounter<'_>| -> Res<()> {
        read_counter(conn, key)?.map_or(Ok(()), |n| f(n).map_err(|e| StoreFailure(e.to_string())))
    };
    set("next_resource_id", &mut |n| c.resources.set_next_id(n))?;
    set("next_family_id", &mut |n| c.families.set_next_id(n))?;
    set("next_supplier_id", &mut |n| c.suppliers.set_next_id(n))?;
    set("next_quote_id", &mut |n| c.quotes.set_next_id(n))?;
    set("next_quote_line_id", &mut |n| c.quote_lines.set_next_id(n))?;
    set("next_price_record_id", &mut |n| c.prices.set_next_id(n))?;
    set("next_merge_id", &mut |n| c.merges.set_next_id(n))?;
    set("next_resource_field_id", &mut |n| c.fields.set_next_id(n))?;
    set("next_attachment_id", &mut |n| c.attachments.set_next_id(n))?;
    c.check().map_err(|e| inconsistent_merges(kind, e))?;
    Ok(c)
}

/// Alcance de un campo que aplica a todas las naturalezas.
pub(crate) const ALL_KINDS: &str = "todos";
/// Estado de una cotización anulada.
pub(crate) const VOIDED: &str = "anulada";
