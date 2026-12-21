//! Implementación del puerto `ProjectStore` sobre SQLite.

use std::path::Path;
use std::str::FromStr;

use chrono::NaiveDate;
use neodapus_app::{ProjectDocument, ProjectStore, SaveReport, SavedBase, StoreFailure};
use neodapus_domain::{
    ContractInfo, CustomFieldKind, FinancialSettings, MAX_ID, Money, Party, Percent, ProjectInfo, Resource,
    ResourceCatalog, ResourceId, ResourceKind, Responsible, RoundingPolicy, RoundingStrategy, TenderInfo, TenderKind,
    WorkType,
};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, Transaction, params};
use rust_decimal::Decimal;

use crate::APPLICATION_ID;
use crate::migrations::{current_version, latest_version, migrate};
use crate::nodes::{Tree, TreeWriter, read_tree};
use crate::settings::{read_info_extra, read_sheet, read_versions, write_info_extra, write_sheet, write_version};

/// Tablas de la obra, en el orden en que se vacían (respetando llaves foráneas).
const TABLES: [&str; 16] = [
    "node_value",
    "version_node_value",
    "version_node",
    "budget_version",
    "custom_field",
    "sheet_column",
    "level_style",
    "division",
    "logo",
    "budget_node",
    "resource",
    "responsible",
    "level_label",
    "party",
    "project",
    "app_meta",
];

/// Marca nueva para un guardado: hora en nanosegundos, proceso y contador.
fn new_token() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    format!("{nanos:x}-{:x}-{:x}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed))
}

/// Almacén de obras en archivos SQLite.
#[derive(Clone, Copy, Debug, Default)]
pub struct SqliteStore;

pub(crate) fn fail(context: &str) -> impl Fn(rusqlite::Error) -> StoreFailure + '_ {
    move |e| match e.sqlite_error_code() {
        Some(rusqlite::ErrorCode::DatabaseCorrupt) | Some(rusqlite::ErrorCode::NotADatabase) => StoreFailure(format!(
            "{context}: el archivo está dañado o no es una base de datos válida ({e}). Abra un respaldo de la obra"
        )),
        _ => StoreFailure(format!("{context}: {e}")),
    }
}

/// Revisión rápida de la estructura del archivo (`PRAGMA quick_check`): un
/// archivo dañado se rechaza con un mensaje claro en vez de leerse a medias.
fn check_integrity(conn: &Connection) -> Result<(), StoreFailure> {
    let mut stmt = conn.prepare("PRAGMA quick_check(5)").map_err(fail("revisión del archivo"))?;
    let rows: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(fail("revisión del archivo"))?
        .collect::<Result<_, _>>()
        .map_err(fail("revisión del archivo"))?;
    if rows.len() == 1 && rows[0] == "ok" {
        Ok(())
    } else {
        // El detalle técnico va a la bitácora; el mensaje queda legible.
        tracing::warn!("revisión del archivo: {}", rows.join(" | "));
        Err(StoreFailure(
            "el archivo está dañado: su estructura interna no es válida. Abra un respaldo de la obra".into(),
        ))
    }
}

/// Convierte un identificador entero de SQLite (con signo) a uno del dominio.
/// Rechaza ceros, negativos y valores por encima de [`MAX_ID`].
pub(crate) fn id_from_sql(v: i64, what: &str) -> Result<u64, StoreFailure> {
    u64::try_from(v).ok().filter(|id| (1..=MAX_ID).contains(id)).ok_or_else(|| {
        StoreFailure(format!("identificador inválido ({v}) en {what}: debe ser un entero entre 1 y {MAX_ID}"))
    })
}

/// Convierte un identificador del dominio al entero con signo de SQLite.
pub(crate) fn id_to_sql(id: u64) -> rusqlite::Result<i64> {
    i64::try_from(id).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn date_to_sql(d: Option<NaiveDate>) -> Option<String> {
    d.map(|d| d.format("%Y-%m-%d").to_string())
}

/// Lee una fecha guardada. Una fecha que no se puede interpretar es un error
/// (no se descarta en silencio): el archivo está dañado o lo editó otro programa.
fn date_from_sql(s: Option<String>, field: &str) -> Result<Option<NaiveDate>, StoreFailure> {
    match s {
        None => Ok(None),
        Some(s) if s.trim().is_empty() => Ok(None),
        Some(s) => NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
            .map(Some)
            .map_err(|_| StoreFailure(format!("fecha inválida en {field} («{s}»); se esperaba el formato AAAA-MM-DD"))),
    }
}

/// Lee un decimal guardado como texto. Solo se acepta la forma que escribe el
/// programa (`-123.45`: signo opcional, dígitos y punto decimal) con máximo
/// 12 decimales; cualquier otra cosa (exponentes, guiones bajos, espacios,
/// más decimales) es un error que nombra el campo, nunca un valor redondeado.
pub(crate) fn dec_from_sql(s: &str, field: &str) -> Result<Decimal, StoreFailure> {
    let invalid = |why: &str| StoreFailure(format!("valor decimal inválido en {field} («{s}»): {why}"));
    let body = s.strip_prefix('-').unwrap_or(s);
    let (int, frac) = match body.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (body, None),
    };
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    if !digits(int) || frac.is_some_and(|f| !digits(f)) {
        return Err(invalid("no tiene la forma de un número decimal"));
    }
    if frac.is_some_and(|f| f.len() > neodapus_domain::MAX_INPUT_DECIMALS) {
        return Err(invalid(&format!("tiene más de {} decimales", neodapus_domain::MAX_INPUT_DECIMALS)));
    }
    Decimal::from_str(s).map_err(|e| invalid(&e.to_string()))
}

impl SqliteStore {
    fn open_rw(path: &Path) -> Result<Connection, StoreFailure> {
        let conn = Connection::open(path).map_err(fail("no se pudo abrir el archivo"))?;
        conn.pragma_update(None, "foreign_keys", true).map_err(fail("configuración"))?;
        Ok(conn)
    }

    /// Abre en solo lectura. Si un guardado anterior se interrumpió (por ejemplo,
    /// un corte de luz), SQLite necesita escribir una vez para deshacer esa
    /// transacción a medias; en ese caso se abre en escritura solo para eso.
    fn open_for_reading(path: &Path) -> Result<Connection, StoreFailure> {
        let probe = |c: &Connection| c.query_row("PRAGMA schema_version", [], |r| r.get::<_, i64>(0)).map(|_| ());
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(fail("no se pudo abrir el archivo"))?;
        match probe(&conn) {
            Err(rusqlite::Error::SqliteFailure(e, _)) if e.code == rusqlite::ErrorCode::ReadOnly => {
                drop(conn);
                let rw = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
                    .map_err(fail("no se pudo recuperar el archivo tras un guardado interrumpido"))?;
                probe(&rw).map_err(fail("no se pudo recuperar el archivo tras un guardado interrumpido"))?;
                drop(rw);
                Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .map_err(fail("no se pudo abrir el archivo"))
            }
            Err(e) => Err(fail("no se pudo leer el archivo")(e)),
            Ok(()) => Ok(conn),
        }
    }

    fn check_identity(conn: &Connection) -> Result<(), StoreFailure> {
        let app_id: i32 = conn.query_row("PRAGMA application_id", [], |r| r.get(0)).map_err(fail("lectura"))?;
        let version = current_version(conn).map_err(fail("lectura"))?;
        if app_id != APPLICATION_ID {
            let has_tables: i64 = conn
                .query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table'", [], |r| r.get(0))
                .map_err(fail("lectura"))?;
            if has_tables > 0 || version != 0 {
                return Err(StoreFailure("el archivo no es una obra de NEODAPUS".into()));
            }
        }
        if version > latest_version() {
            return Err(StoreFailure(format!(
                "la obra se guardó con una versión más reciente del programa (esquema {version}; esta versión conoce hasta {})",
                latest_version()
            )));
        }
        Ok(())
    }

    /// Escribe la obra completa (vacía antes todas las tablas). Devuelve los renglones escritos.
    pub(crate) fn write(tx: &Transaction<'_>, doc: &ProjectDocument, token: &str) -> rusqlite::Result<usize> {
        for t in TABLES {
            tx.execute(&format!("DELETE FROM {t}"), [])?;
        }
        tx.execute(
            "INSERT INTO app_meta (key, value) VALUES ('created_with', ?1), ('format', 'neodapus'), ('save_token', ?2)",
            params![format!("{} {}", neodapus_app::APP_TECHNICAL_NAME, env!("CARGO_PKG_VERSION")), token],
        )?;
        Self::write_counters(tx, doc)?;
        let mut rows = Self::write_info(tx, &doc.info)?;
        rows += write_info_extra(tx, &doc.info)?;
        rows += write_sheet(tx, &doc.sheet)?;
        rows += TreeWriter::new(tx, Tree::Working)?.insert_all(&doc.budget)?;
        for r in doc.resources.all() {
            rows += Self::insert_resource(tx, r)?;
        }
        for (i, v) in doc.versions.all().iter().enumerate() {
            rows += write_version(tx, v, i)?;
        }
        Ok(rows)
    }

    /// Contadores de identificadores: así un identificador eliminado no se
    /// reutiliza al volver a abrir la obra.
    pub(crate) fn write_counters(tx: &Transaction<'_>, doc: &ProjectDocument) -> rusqlite::Result<usize> {
        let mut rows = 0;
        for (key, value) in [
            ("next_node_id", doc.budget.next_id()),
            ("next_field_id", doc.sheet.next_field_id),
            ("next_version_id", doc.versions.next_id()),
        ] {
            rows += tx.execute(
                "INSERT OR REPLACE INTO app_meta (key, value) VALUES (?1, ?2)",
                params![key, value.to_string()],
            )?;
        }
        Ok(rows)
    }

    fn read_counter(conn: &Connection, key: &str) -> Result<Option<u64>, StoreFailure> {
        let v: Option<String> = conn
            .query_row("SELECT value FROM app_meta WHERE key = ?1", [key], |r| r.get(0))
            .optional()
            .map_err(fail("lectura"))?;
        v.map(|s| {
            s.parse::<u64>()
                .ok()
                .filter(|n| (1..=MAX_ID + 1).contains(n))
                .ok_or_else(|| StoreFailure(format!("contador inválido «{s}» en {key}")))
        })
        .transpose()
    }

    pub(crate) fn insert_resource(tx: &Transaction<'_>, r: &Resource) -> rusqlite::Result<usize> {
        tx.execute(
            "INSERT INTO resource (id, kind, code, description, unit, family, cost, cost_date)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id_to_sql(r.id.0)?,
                r.kind.key(),
                r.code,
                r.description,
                r.unit,
                r.family,
                r.cost.0.to_string(),
                date_to_sql(r.cost_date)
            ],
        )
    }

    /// Escribe datos generales, partes, responsables y etiquetas de nivel (tablas vacías).
    pub(crate) fn write_info(tx: &Transaction<'_>, i: &ProjectInfo) -> rusqlite::Result<usize> {
        let mut rows = 0;
        let f = &i.financial;
        rows += tx.execute(
            "INSERT INTO project (id, code, name, description, location, city, state, work_type, cost_date, start_date,
                end_date, currency, secondary_currency, exchange_rate, tax_name, tax_rate, indicator_name, indicator_rate,
                quantity_decimals, unit_price_decimals, amount_decimals, rounding_strategy, is_demo, tender_kind,
                tender_number, tender_call_number, tender_description, tender_publication_date, tender_opening_date,
                contract_number, contract_signing_date, contract_start_date, contract_end_date, contract_advance_percent)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21,
                ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33)",
            params![
                i.code,
                i.name,
                i.description,
                i.location,
                i.city,
                i.state,
                i.work_type.key(),
                date_to_sql(i.cost_date),
                date_to_sql(i.start_date),
                date_to_sql(i.end_date),
                f.currency,
                f.secondary_currency,
                f.exchange_rate.to_string(),
                f.tax_name,
                f.tax_rate.0.to_string(),
                f.indicator_name,
                f.indicator_rate.0.to_string(),
                i.rounding.quantity_decimals,
                i.rounding.unit_price_decimals,
                i.rounding.amount_decimals,
                i.rounding.strategy.key(),
                i.is_demo,
                i.tender.kind.key(),
                i.tender.number,
                i.tender.call_number,
                i.tender.description,
                date_to_sql(i.tender.publication_date),
                date_to_sql(i.tender.opening_date),
                i.contract.number,
                date_to_sql(i.contract.signing_date),
                date_to_sql(i.contract.start_date),
                date_to_sql(i.contract.end_date),
                i.contract.advance_percent.0.to_string(),
            ],
        )?;
        tx.execute("UPDATE project SET group_quantities = ?1 WHERE id = 1", [i.rounding.group_quantities])?;
        for (role, p) in [("cliente", &i.client), ("concursante", &i.contractor)] {
            rows += tx.execute(
                "INSERT INTO party (role, name, rfc, address, city, state, postal_code, email, phone,
                    legal_representative, representative_position, cmic_registry, repse_registry)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    role,
                    p.name,
                    p.rfc,
                    p.address,
                    p.city,
                    p.state,
                    p.postal_code,
                    p.email,
                    p.phone,
                    p.legal_representative,
                    p.representative_position,
                    p.cmic_registry,
                    p.repse_registry
                ],
            )?;
        }
        for (idx, r) in i.responsibles.iter().enumerate() {
            rows += tx.execute(
                "INSERT INTO responsible (sort_index, role, name, job_title) VALUES (?1, ?2, ?3, ?4)",
                params![idx as i64, r.role, r.name, r.position],
            )?;
        }
        for (depth, label) in i.level_labels.iter().enumerate() {
            rows +=
                tx.execute("INSERT INTO level_label (depth, label) VALUES (?1, ?2)", params![depth as i64, label])?;
        }
        Ok(rows)
    }

    fn read_party(conn: &Connection, role: &str) -> Result<Party, StoreFailure> {
        conn.query_row(
            "SELECT name, rfc, address, city, state, postal_code, email, phone, legal_representative,
                representative_position, cmic_registry, repse_registry FROM party WHERE role = ?1",
            [role],
            |r| {
                Ok(Party {
                    name: r.get(0)?,
                    rfc: r.get(1)?,
                    address: r.get(2)?,
                    city: r.get(3)?,
                    state: r.get(4)?,
                    postal_code: r.get(5)?,
                    email: r.get(6)?,
                    phone: r.get(7)?,
                    legal_representative: r.get(8)?,
                    representative_position: r.get(9)?,
                    cmic_registry: r.get(10)?,
                    repse_registry: r.get(11)?,
                })
            },
        )
        .optional()
        .map_err(fail("lectura de partes"))?
        .ok_or_else(|| {
            StoreFailure(format!(
                "falta el registro del {role} en la obra; el archivo está incompleto o fue modificado fuera de NEODAPUS"
            ))
        })
    }

    fn read(conn: &Connection) -> Result<ProjectDocument, StoreFailure> {
        // Columnas leídas como texto y validadas después, para dar errores claros.
        struct Raw {
            texts: Vec<Option<String>>,
            ints: [i64; 4],
        }
        let raw = conn
            .query_row(
                "SELECT code, name, description, location, city, state, work_type, cost_date, start_date, end_date,
                    currency, secondary_currency, exchange_rate, tax_name, tax_rate, indicator_name, indicator_rate,
                    rounding_strategy, tender_kind, tender_number, tender_call_number, tender_description,
                    tender_publication_date, tender_opening_date, contract_number, contract_signing_date,
                    contract_start_date, contract_end_date, contract_advance_percent,
                    quantity_decimals, unit_price_decimals, amount_decimals, is_demo
                 FROM project WHERE id = 1",
                [],
                |r: &Row<'_>| {
                    let mut texts = Vec::with_capacity(29);
                    for k in 0..29 {
                        texts.push(r.get::<_, Option<String>>(k)?);
                    }
                    Ok(Raw { texts, ints: [r.get(29)?, r.get(30)?, r.get(31)?, r.get(32)?] })
                },
            )
            .optional()
            .map_err(fail("lectura de la obra"))?
            .ok_or_else(|| StoreFailure("el archivo no contiene datos de obra".into()))?;
        let t = |k: usize| raw.texts[k].clone().unwrap_or_default();
        let opt = |k: usize| raw.texts[k].clone();
        // Decimales: enteros entre 0 y el máximo que admite el redondeo.
        let to_u32 = |v: i64, field: &str| {
            u32::try_from(v).ok().filter(|d| *d <= RoundingPolicy::MAX_DECIMALS).ok_or_else(|| {
                StoreFailure(format!(
                    "valor inválido en {field} ({v}); debe estar entre 0 y {}",
                    RoundingPolicy::MAX_DECIMALS
                ))
            })
        };

        let mut level_labels = Vec::new();
        {
            let mut stmt = conn.prepare("SELECT label FROM level_label ORDER BY depth").map_err(fail("lectura"))?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(fail("lectura"))?;
            for l in rows {
                level_labels.push(l.map_err(fail("lectura"))?);
            }
        }
        let mut responsibles = Vec::new();
        {
            let mut stmt = conn
                .prepare("SELECT role, name, job_title FROM responsible ORDER BY sort_index")
                .map_err(fail("lectura"))?;
            let rows = stmt
                .query_map([], |r| Ok(Responsible { role: r.get(0)?, name: r.get(1)?, position: r.get(2)? }))
                .map_err(fail("lectura"))?;
            for r in rows {
                responsibles.push(r.map_err(fail("lectura"))?);
            }
        }
        let info = ProjectInfo {
            code: t(0),
            name: t(1),
            description: t(2),
            location: t(3),
            city: t(4),
            state: t(5),
            work_type: WorkType::from_key(&t(6))
                .ok_or_else(|| StoreFailure(format!("tipo de obra desconocido «{}»", t(6))))?,
            cost_date: date_from_sql(opt(7), "fecha de costos")?,
            start_date: date_from_sql(opt(8), "fecha de inicio")?,
            end_date: date_from_sql(opt(9), "fecha de término")?,
            financial: FinancialSettings {
                currency: t(10),
                secondary_currency: opt(11),
                exchange_rate: dec_from_sql(&t(12), "tipo de cambio")?,
                tax_name: t(13),
                tax_rate: Percent(dec_from_sql(&t(14), "tasa de impuesto")?),
                indicator_name: t(15),
                indicator_rate: Percent(dec_from_sql(&t(16), "indicador económico")?),
            },
            rounding: RoundingPolicy {
                quantity_decimals: to_u32(raw.ints[0], "decimales de cantidad")?,
                unit_price_decimals: to_u32(raw.ints[1], "decimales de precio")?,
                amount_decimals: to_u32(raw.ints[2], "decimales de importe")?,
                strategy: RoundingStrategy::from_key(&t(17))
                    .ok_or_else(|| StoreFailure(format!("criterio de redondeo desconocido «{}»", t(17))))?,
                group_quantities: crate::settings::flag(
                    conn.query_row("SELECT group_quantities FROM project WHERE id = 1", [], |r| r.get(0))
                        .map_err(fail("lectura de la obra"))?,
                    "la opción de cantidad en agrupadores",
                )?,
            },
            tender: TenderInfo {
                kind: TenderKind::from_key(&t(18))
                    .ok_or_else(|| StoreFailure(format!("tipo de licitación desconocido «{}»", t(18))))?,
                number: t(19),
                call_number: t(20),
                description: t(21),
                publication_date: date_from_sql(opt(22), "publicación de la licitación")?,
                opening_date: date_from_sql(opt(23), "apertura de propuestas")?,
            },
            contract: ContractInfo {
                number: t(24),
                signing_date: date_from_sql(opt(25), "firma del contrato")?,
                start_date: date_from_sql(opt(26), "inicio del contrato")?,
                end_date: date_from_sql(opt(27), "término del contrato")?,
                advance_percent: Percent(dec_from_sql(&t(28), "anticipo")?),
            },
            client: Self::read_party(conn, "cliente")?,
            contractor: Self::read_party(conn, "concursante")?,
            responsibles,
            level_labels: if level_labels.is_empty() { ProjectInfo::default().level_labels } else { level_labels },
            is_demo: raw.ints[3] != 0,
            divisions: Vec::new(),
            client_logo: None,
            contractor_logo: None,
        };

        let mut info = info;
        read_info_extra(conn, &mut info)?;
        let sheet = read_sheet(conn)?;
        let mut budget = read_tree(conn, Tree::Working)?;
        let mut sheet = sheet;
        // Los valores capturados deben corresponder a un campo capturable de su mismo tipo.
        for id in budget.ids() {
            let n = budget.get(id).expect("id existente");
            for (fid, v) in &n.extra {
                let label = if n.code.is_empty() { format!("#{}", id.0) } else { format!("«{}»", n.code) };
                let def = sheet.field(*fid).ok_or_else(|| {
                    StoreFailure(format!("el elemento {label} tiene un valor del {fid}, que no existe en la hoja"))
                })?;
                if matches!(def.kind, CustomFieldKind::Formula { .. }) {
                    return Err(StoreFailure(format!(
                        "el elemento {label} tiene un valor guardado del campo calculado «{}»",
                        def.name
                    )));
                }
                def.check_value(v).map_err(|e| StoreFailure(format!("valor inválido en el elemento {label}: {e}")))?;
            }
        }

        let mut items = Vec::new();
        {
            let mut stmt = conn
                .prepare("SELECT id, kind, code, description, unit, family, cost, cost_date FROM resource ORDER BY id")
                .map_err(fail("lectura de recursos"))?;
            let mapped = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        [
                            r.get::<_, String>(2)?,
                            r.get::<_, String>(3)?,
                            r.get::<_, String>(4)?,
                            r.get::<_, String>(5)?,
                        ],
                        r.get::<_, String>(6)?,
                        r.get::<_, Option<String>>(7)?,
                    ))
                })
                .map_err(fail("lectura de recursos"))?;
            for m in mapped {
                let (id, kind, [code, description, unit, family], cost, date) =
                    m.map_err(fail("lectura de recursos"))?;
                let label = if code.is_empty() { format!("#{id}") } else { format!("«{code}»") };
                items.push(Resource {
                    id: ResourceId(id_from_sql(id, &format!("el recurso {label}"))?),
                    kind: ResourceKind::from_key(&kind)
                        .ok_or_else(|| StoreFailure(format!("tipo de recurso desconocido «{kind}»")))?,
                    code,
                    description,
                    unit,
                    family,
                    cost: Money(dec_from_sql(&cost, "costo de recurso")?),
                    cost_date: date_from_sql(date, "fecha de costo de recurso")?,
                });
            }
        }
        let resources = ResourceCatalog::from_items(items)
            .map_err(|e| StoreFailure(format!("catálogo de recursos inconsistente: {e}")))?;
        let mut versions = read_versions(conn)?;
        if let Some(n) = Self::read_counter(conn, "next_node_id")? {
            if n < budget.next_id() {
                return Err(StoreFailure(format!(
                    "el contador de elementos ({n}) es menor que un identificador en uso"
                )));
            }
            budget.ensure_next_id(n).map_err(|e| StoreFailure(e.to_string()))?;
        }
        if let Some(n) = Self::read_counter(conn, "next_field_id")? {
            if n < sheet.next_field_id {
                return Err(StoreFailure(format!("el contador de campos ({n}) es menor que un identificador en uso")));
            }
            sheet.next_field_id = n;
        }
        if let Some(n) = Self::read_counter(conn, "next_version_id")? {
            if n < versions.next_id() {
                return Err(StoreFailure(format!(
                    "el contador de versiones ({n}) es menor que un identificador en uso"
                )));
            }
            versions.ensure_next_id(n).map_err(|e| StoreFailure(e.to_string()))?;
        }
        let problems = info.problems();
        if problems.iter().any(|p| p.contains("logotipo") || p.contains("división")) {
            return Err(StoreFailure(format!("datos de la obra inválidos: {}", problems.join(" "))));
        }
        Ok(ProjectDocument { info, budget, resources, sheet, versions })
    }
}

impl SqliteStore {
    /// Guarda completo o, si `base` corresponde al archivo, solo los cambios.
    fn save_impl(
        &self,
        path: &Path,
        base: Option<&SavedBase>,
        doc: &ProjectDocument,
    ) -> Result<SaveReport, StoreFailure> {
        let mut conn = Self::open_rw(path)?;
        Self::check_identity(&conn)?;
        let tx = conn.transaction().map_err(fail("no se pudo iniciar la transacción"))?;
        let applied = migrate(&tx).map_err(fail("migración"))?;
        if !applied.is_empty() {
            tracing::info!("esquema actualizado a {:?} en {}", applied, path.display());
        }
        tx.pragma_update(None, "application_id", APPLICATION_ID).map_err(fail("configuración"))?;
        let on_disk: Option<String> = tx
            .query_row("SELECT value FROM app_meta WHERE key = 'save_token'", [], |r| r.get(0))
            .optional()
            .map_err(fail("lectura"))?;
        let token = new_token();
        let incremental = applied.is_empty()
            && base.is_some_and(|b| !b.token.is_empty() && on_disk.as_deref() == Some(b.token.as_str()));
        let rows = match (incremental, base) {
            (true, Some(b)) => {
                let rows =
                    crate::incremental::write_changes(&tx, &b.doc, doc).map_err(fail("no se pudo guardar la obra"))?;
                tx.execute("UPDATE app_meta SET value = ?1 WHERE key = 'save_token'", [&token])
                    .map_err(fail("no se pudo guardar la obra"))?;
                rows
            }
            _ => Self::write(&tx, doc, &token).map_err(fail("no se pudo guardar la obra"))?,
        };
        tx.commit().map_err(fail("no se pudo confirmar el guardado"))?;
        Ok(SaveReport { incremental, rows_written: rows, token })
    }
}

impl ProjectStore for SqliteStore {
    fn save(&self, path: &Path, doc: &ProjectDocument) -> Result<(), StoreFailure> {
        self.save_impl(path, None, doc).map(|_| ())
    }

    fn save_changes(
        &self,
        path: &Path,
        base: Option<&SavedBase>,
        doc: &ProjectDocument,
    ) -> Result<SaveReport, StoreFailure> {
        self.save_impl(path, base, doc)
    }

    fn save_token(&self, path: &Path) -> Option<String> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        conn.query_row("SELECT value FROM app_meta WHERE key = 'save_token'", [], |r| r.get(0)).optional().ok()?
    }

    fn load(&self, path: &Path) -> Result<ProjectDocument, StoreFailure> {
        if !path.exists() {
            return Err(StoreFailure(format!("no existe el archivo {}", path.display())));
        }
        // Se abre en solo lectura: abrir o previsualizar una obra no modifica el
        // archivo, y funciona aunque esté en una carpeta sin permiso de escritura.
        let conn = Self::open_for_reading(path)?;
        Self::check_identity(&conn)?;
        check_integrity(&conn)?;
        if current_version(&conn).map_err(fail("lectura"))? >= latest_version() {
            return Self::read(&conn);
        }
        // Obra de una versión anterior del esquema: se actualiza en memoria y el
        // archivo no cambia hasta que el usuario guarde.
        drop(conn);
        let mut mem = Connection::open_in_memory().map_err(fail("migración"))?;
        mem.restore(rusqlite::MAIN_DB, path, None::<fn(rusqlite::backup::Progress)>)
            .map_err(fail("no se pudo leer el archivo"))?;
        let tx = mem.transaction().map_err(fail("migración"))?;
        migrate(&tx).map_err(fail("migración"))?;
        tx.commit().map_err(fail("migración"))?;
        Self::read(&mem)
    }

    fn backup(&self, source: &Path, destination: &Path) -> Result<(), StoreFailure> {
        if source == destination {
            return Err(StoreFailure("el respaldo no puede sobrescribir la obra original".into()));
        }
        let src = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(fail("no se pudo abrir la obra"))?;
        Self::check_identity(&src)?;
        src.backup(rusqlite::MAIN_DB, destination, None::<fn(rusqlite::backup::Progress)>)
            .map_err(fail("no se pudo crear el respaldo"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_app::demo::demo_document;
    use neodapus_domain::NodeField;

    #[test]
    fn save_and_load_roundtrip_is_lossless() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("demo.neodapus");
        let mut doc = demo_document();
        doc.info.tender.number = "LO-011000999-E1-2027".into();
        doc.info.contract.signing_date = NaiveDate::from_ymd_opt(2027, 1, 5);
        let first = doc.budget.concepts()[0].id;
        doc.budget.set_field(first, NodeField::Notes, neodapus_domain::NodeValue::Text("nota".into())).unwrap();
        SqliteStore.save(&path, &doc).unwrap();
        let loaded = SqliteStore.load(&path).unwrap();
        assert_eq!(loaded, doc);
        // Guardar otra vez sobre el mismo archivo reemplaza, no duplica.
        SqliteStore.save(&path, &loaded).unwrap();
        assert_eq!(SqliteStore.load(&path).unwrap(), doc);
    }

    #[test]
    fn amounts_are_stored_as_decimal_text() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.neodapus");
        SqliteStore.save(&path, &demo_document()).unwrap();
        let conn = Connection::open(&path).unwrap();
        let ty: String =
            conn.query_row("SELECT DISTINCT typeof(unit_price) FROM budget_node", [], |r| r.get(0)).unwrap();
        assert_eq!(ty, "text");
        let app_id: i32 = conn.query_row("PRAGMA application_id", [], |r| r.get(0)).unwrap();
        assert_eq!(app_id, APPLICATION_ID);
    }

    #[test]
    fn rejects_foreign_and_future_files() {
        let dir = tempfile::tempdir().unwrap();
        let foreign = dir.path().join("otro.db");
        Connection::open(&foreign).unwrap().execute_batch("CREATE TABLE x (a);").unwrap();
        assert!(SqliteStore.load(&foreign).unwrap_err().0.contains("no es una obra"));
        assert!(SqliteStore.save(&foreign, &demo_document()).is_err());

        let future = dir.path().join("futuro.neodapus");
        SqliteStore.save(&future, &demo_document()).unwrap();
        Connection::open(&future).unwrap().pragma_update(None, "user_version", 99).unwrap();
        assert!(SqliteStore.load(&future).unwrap_err().0.contains("más reciente"));

        assert!(SqliteStore.load(&dir.path().join("no-existe.neodapus")).is_err());
    }

    #[test]
    fn backup_produces_an_openable_copy() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("obra.neodapus");
        let dst = dir.path().join("obra-respaldo.neodapus");
        SqliteStore.save(&src, &demo_document()).unwrap();
        SqliteStore.backup(&src, &dst).unwrap();
        assert_eq!(SqliteStore.load(&dst).unwrap(), SqliteStore.load(&src).unwrap());
        assert!(SqliteStore.backup(&src, &src).is_err());
    }

    #[test]
    fn corrupted_decimal_gives_clear_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mal.neodapus");
        SqliteStore.save(&path, &demo_document()).unwrap();
        Connection::open(&path)
            .unwrap()
            .execute("UPDATE budget_node SET quantity = 'abc' WHERE kind = 'concepto'", [])
            .unwrap();
        let err = SqliteStore.load(&path).unwrap_err();
        assert!(err.0.contains("cantidad"), "{err}");
    }

    #[test]
    fn corrupted_date_gives_clear_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fecha.neodapus");
        SqliteStore.save(&path, &demo_document()).unwrap();
        Connection::open(&path).unwrap().execute("UPDATE project SET cost_date = '2026-02-31'", []).unwrap();
        let err = SqliteStore.load(&path).unwrap_err();
        assert!(err.0.contains("fecha de costos") && err.0.contains("2026-02-31"), "{err}");
        // Una fecha de recurso dañada también se informa.
        SqliteStore.save(&path, &demo_document()).unwrap();
        Connection::open(&path).unwrap().execute("UPDATE resource SET cost_date = 'ayer'", []).unwrap();
        assert!(SqliteStore.load(&path).unwrap_err().0.contains("fecha de costo de recurso"));
    }

    #[test]
    fn unknown_rounding_strategy_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("redondeo.neodapus");
        SqliteStore.save(&path, &demo_document()).unwrap();
        Connection::open(&path).unwrap().execute("UPDATE project SET rounding_strategy = 'magia'", []).unwrap();
        assert!(SqliteStore.load(&path).unwrap_err().0.contains("redondeo"));
    }

    #[test]
    fn unknown_price_origin_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("origen.neodapus");
        SqliteStore.save(&path, &demo_document()).unwrap();
        Connection::open(&path)
            .unwrap()
            .execute("UPDATE budget_node SET price_origin = 'adivinado' WHERE kind = 'concepto'", [])
            .unwrap();
        let err = SqliteStore.load(&path).unwrap_err();
        assert!(err.0.contains("origen del precio unitario") && err.0.contains("adivinado"), "{err}");
    }

    #[test]
    fn invalid_ids_are_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ids.neodapus");
        let cases = [
            ("UPDATE budget_node SET id = -7 WHERE parent_id IS NULL AND sibling_index = 0", "(-7)"),
            ("UPDATE budget_node SET id = 0 WHERE parent_id IS NULL AND sibling_index = 0", "(0)"),
            ("UPDATE budget_node SET parent_id = -1 WHERE parent_id IS NOT NULL", "padre del elemento"),
            (
                "UPDATE budget_node SET id = 9223372036854775807 WHERE parent_id IS NULL AND sibling_index = 0",
                "(9223372036854775807)",
            ),
            ("UPDATE resource SET id = -3 WHERE id = (SELECT MIN(id) FROM resource)", "el recurso"),
        ];
        for (sql, expected) in cases {
            SqliteStore.save(&path, &demo_document()).unwrap();
            let conn = Connection::open(&path).unwrap();
            // Sin llaves foráneas para poder simular un archivo dañado.
            conn.pragma_update(None, "foreign_keys", false).unwrap();
            conn.execute(sql, []).unwrap();
            drop(conn);
            let err = SqliteStore.load(&path).unwrap_err();
            assert!(err.0.contains("identificador inválido") && err.0.contains(expected), "{sql}: {err}");
        }
    }

    #[test]
    fn opening_does_not_modify_the_file_and_works_read_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("solo-lectura.neodapus");
        SqliteStore.save(&path, &demo_document()).unwrap();
        let before = std::fs::read(&path).unwrap();
        let mut perms = std::fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(&path, perms.clone()).unwrap();
        let doc = SqliteStore.load(&path).unwrap();
        assert_eq!(doc, demo_document());
        assert_eq!(std::fs::read(&path).unwrap(), before, "abrir no debe cambiar el archivo");
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        std::fs::set_permissions(&path, perms).unwrap();
    }

    #[test]
    fn out_of_range_values_are_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rango.neodapus");
        let cases = [
            ("UPDATE budget_node SET quantity = '-3' WHERE kind = 'concepto'", "negativa"),
            ("UPDATE budget_node SET unit_price = '5000000000000' WHERE kind = 'concepto'", "fuera de rango"),
            ("UPDATE budget_node SET sibling_index = sibling_index + 10 WHERE parent_id IS NULL", "salteadas"),
            ("UPDATE resource SET cost = '-1'", "negativo"),
        ];
        for (sql, expected) in cases {
            SqliteStore.save(&path, &demo_document()).unwrap();
            Connection::open(&path).unwrap().execute(sql, []).unwrap();
            let err = SqliteStore.load(&path).unwrap_err();
            assert!(err.0.contains(expected), "{sql}: {err}");
        }
    }

    #[test]
    fn missing_party_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("partes.neodapus");
        for role in ["cliente", "concursante"] {
            SqliteStore.save(&path, &demo_document()).unwrap();
            Connection::open(&path).unwrap().execute("DELETE FROM party WHERE role = ?1", [role]).unwrap();
            let err = SqliteStore.load(&path).unwrap_err();
            assert!(err.0.contains(&format!("falta el registro del {role}")), "{role}: {err}");
        }
    }

    #[test]
    fn stored_values_with_more_than_12_decimals_are_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("doce.neodapus");
        // 13 decimales en cada columna decimal que se guarda: siempre es error al abrir.
        for (sql, field) in [
            ("UPDATE budget_node SET quantity = '1.0000000000001' WHERE kind = 'concepto'", "cantidad"),
            ("UPDATE budget_node SET unit_price = '2.1234567890123' WHERE kind = 'concepto'", "precio"),
            ("UPDATE resource SET cost = '3.0000000000000'", "costo"),
            ("UPDATE project SET tax_rate = '16.0000000000001'", "impuesto"),
            ("UPDATE project SET exchange_rate = '1.0000000000001'", "cambio"),
        ] {
            SqliteStore.save(&path, &demo_document()).unwrap();
            Connection::open(&path).unwrap().execute(sql, []).unwrap();
            let err = SqliteStore.load(&path).unwrap_err();
            assert!(err.0.contains("más de 12 decimales"), "{field}: {err}");
        }
        // Formas que `Decimal` aceptaría pero el programa nunca escribe.
        for bad in ["1_000", " 5", "5 ", "+5", "1e3", ".5", "5.", "--5", ""] {
            SqliteStore.save(&path, &demo_document()).unwrap();
            Connection::open(&path)
                .unwrap()
                .execute("UPDATE budget_node SET quantity = ?1 WHERE kind = 'concepto'", [bad])
                .unwrap();
            let err = SqliteStore.load(&path).unwrap_err();
            assert!(err.0.contains("no tiene la forma"), "«{bad}»: {err}");
        }
        // Exactamente 12 decimales sí se abre, y se conserva tal cual.
        SqliteStore.save(&path, &demo_document()).unwrap();
        Connection::open(&path)
            .unwrap()
            .execute("UPDATE budget_node SET quantity = '1.123456789012' WHERE id = (SELECT MIN(id) FROM budget_node WHERE kind = 'concepto')", [])
            .unwrap();
        let doc = SqliteStore.load(&path).unwrap();
        assert!(doc.budget.concepts().iter().any(|n| n.quantity.0.to_string() == "1.123456789012"));
    }

    #[test]
    fn decimals_above_maximum_are_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("decimales.neodapus");
        for (column, value) in [("quantity_decimals", 9), ("unit_price_decimals", 40), ("amount_decimals", -1)] {
            SqliteStore.save(&path, &demo_document()).unwrap();
            Connection::open(&path).unwrap().execute(&format!("UPDATE project SET {column} = {value}"), []).unwrap();
            let err = SqliteStore.load(&path).unwrap_err();
            assert!(err.0.contains("entre 0 y 8"), "{column}: {err}");
        }
        // El máximo permitido sí se abre.
        SqliteStore.save(&path, &demo_document()).unwrap();
        Connection::open(&path).unwrap().execute("UPDATE project SET quantity_decimals = 8", []).unwrap();
        assert_eq!(SqliteStore.load(&path).unwrap().info.rounding.quantity_decimals, 8);
    }
}
