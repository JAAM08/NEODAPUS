//! Implementación del puerto `ProjectStore` sobre SQLite.

use std::path::Path;
use std::str::FromStr;

use chrono::NaiveDate;
use neodapus_app::{Opened, Opening, Peek, ProjectDocument, ProjectStore, SaveReport, SavedBase, StoreFailure};
use neodapus_domain::{
    ContractInfo, CustomFieldKind, FileKind, FinancialSettings, MAX_ID, Party, Percent, ProjectInfo, ResourceColumns,
    Responsible, RoundingPolicy, RoundingStrategy, TenderInfo, TenderKind, WorkType,
};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};
use rust_decimal::Decimal;

use crate::catalog_read::read_catalog;
use crate::catalog_schema::{create_triggers, damaged, drop_triggers, tables_of, verify_data, verify_schema};
use crate::catalog_write::{SaveError, compare_marks, write_all};
use crate::conflict;
use crate::connection::{copy, open_for_reading, open_in_memory, open_rw};
use crate::migrations::{Unstated, Upgrade, catalog_since, current_version, latest_version, migrate};
use crate::nodes::{Tree, TreeWriter, read_tree};
use crate::settings::{
    read_info_extra, read_resource_columns, read_sheet, read_versions, write_info_extra, write_resource_columns,
    write_sheet, write_version,
};

/// Tablas propias de la obra (sin las del catálogo ni `app_meta`), en el orden en
/// que se vacían respetando llaves foráneas.
const PROJECT_TABLES: [&str; 15] = [
    "resource_column",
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
    "responsible",
    "level_label",
    "party",
    "project",
];

/// Marca nueva para un guardado: hora en nanosegundos, proceso y contador.
pub(crate) fn new_token() -> String {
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
        _ => {
            // Los triggers del catálogo abortan con «neodapus: motivo». Si llegan
            // aquí es un error del programa o un archivo cambiado por fuera.
            let text = e.to_string();
            let text = text.strip_prefix("neodapus: ").unwrap_or(&text);
            StoreFailure(format!("{context}: {text}"))
        }
    }
}

/// Revisión rápida de la estructura del archivo (`PRAGMA quick_check`): un
/// archivo dañado se rechaza con un mensaje claro en vez de leerse a medias.
pub(crate) fn check_integrity(conn: &Connection) -> Result<(), StoreFailure> {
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

pub(crate) fn date_to_sql(d: Option<NaiveDate>) -> Option<String> {
    d.map(|d| d.format("%Y-%m-%d").to_string())
}

/// Lee una fecha guardada. Una fecha que no se puede interpretar es un error
/// (no se descarta en silencio): el archivo está dañado o lo editó otro programa.
pub(crate) fn date_from_sql(s: Option<String>, field: &str) -> Result<Option<NaiveDate>, StoreFailure> {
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
    /// Escribe la obra completa en lugar de lo que hubiera en el archivo.
    /// Devuelve los renglones escritos.
    pub(crate) fn write(tx: &Transaction<'_>, doc: &ProjectDocument, token: &str) -> Result<usize, SaveError> {
        clear_file(tx, FileKind::Project)?;
        write_identity(tx, FileKind::Project, token)?;
        let mut rows = write_all(tx, &doc.catalog)?;
        rows += Self::write_project_tables(tx, doc)?;
        create_triggers(tx, FileKind::Project)?;
        Ok(rows)
    }

    /// Escribe todo menos el catálogo, en tablas que se vacían antes.
    fn write_project_tables(tx: &Transaction<'_>, doc: &ProjectDocument) -> rusqlite::Result<usize> {
        for t in PROJECT_TABLES {
            tx.execute(&format!("DELETE FROM {t}"), [])?;
        }
        Self::write_counters(tx, doc)?;
        let mut rows = Self::write_info(tx, &doc.info)?;
        rows += write_info_extra(tx, &doc.info)?;
        rows += write_sheet(tx, &doc.sheet)?;
        rows += write_resource_columns(tx, &doc.resource_columns)?;
        rows += TreeWriter::new(tx, Tree::Working)?.insert_all(&doc.budget)?;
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

    pub(crate) fn read(conn: &Connection) -> Result<ProjectDocument, StoreFailure> {
        Self::read_with(conn, read_resource_columns(conn)?)
    }

    /// Lee la obra para trabajar con ella. Si lo único dañado es el acomodo de las columnas
    /// de los catálogos, que solo es apariencia, abre con el inicial y lo avisa: no hay
    /// razón para dejar fuera los precios. El archivo no se toca; todo lo demás se
    /// comprueba igual.
    fn read_to_work(conn: &Connection, notices: &mut Vec<String>) -> Result<ProjectDocument, StoreFailure> {
        let columns = read_resource_columns(conn).unwrap_or_else(|e| {
            notices.push(format!(
                "El acomodo de las columnas de los catálogos está dañado en el archivo ({}); se muestran las \
                 iniciales. Los datos y los precios no se alteraron. Se corrige al acomodar las columnas y guardar.",
                e.0
            ));
            ResourceColumns::default()
        });
        Self::read_with(conn, columns)
    }

    fn read_with(conn: &Connection, resource_columns: ResourceColumns) -> Result<ProjectDocument, StoreFailure> {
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

        let catalog = read_catalog(conn, FileKind::Project)?;
        let mut versions = read_versions(conn)?;
        if let Some(n) = read_counter(conn, "next_node_id")? {
            if n < budget.next_id() {
                return Err(StoreFailure(format!(
                    "el contador de elementos ({n}) es menor que un identificador en uso"
                )));
            }
            budget.ensure_next_id(n).map_err(|e| StoreFailure(e.to_string()))?;
        }
        if let Some(n) = read_counter(conn, "next_field_id")? {
            if n < sheet.next_field_id {
                return Err(StoreFailure(format!("el contador de campos ({n}) es menor que un identificador en uso")));
            }
            sheet.next_field_id = n;
        }
        if let Some(n) = read_counter(conn, "next_version_id")? {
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
        Ok(ProjectDocument { info, budget, catalog, sheet, versions, resource_columns })
    }
}

/// Contador guardado en `app_meta`, si existe.
pub(crate) fn read_counter(conn: &Connection, key: &str) -> Result<Option<u64>, StoreFailure> {
    meta(conn, key)?
        .map(|s| {
            s.parse::<u64>()
                .ok()
                .filter(|n| (1..=MAX_ID + 1).contains(n))
                .ok_or_else(|| StoreFailure(format!("contador inválido «{s}» en {key}")))
        })
        .transpose()
}

/// Valor de `app_meta`.
pub(crate) fn meta(conn: &Connection, key: &str) -> Result<Option<String>, StoreFailure> {
    conn.query_row("SELECT value FROM app_meta WHERE key = ?1", [key], |r| r.get(0)).optional().map_err(fail("lectura"))
}

/// Vacía el archivo para escribir un contenido completo. Quita antes los
/// triggers: el contenido anterior se sustituye entero (es otro archivo con el
/// mismo nombre, o una obra de un esquema anterior), y el nuevo trae sus marcas
/// de repetición heredada. Quien la llama vuelve a crear los triggers y
/// verifica todo antes de confirmar la transacción.
pub(crate) fn clear_file(tx: &Transaction<'_>, kind: FileKind) -> rusqlite::Result<()> {
    drop_triggers(tx)?;
    if kind == FileKind::Project {
        for t in PROJECT_TABLES {
            tx.execute(&format!("DELETE FROM {t}"), [])?;
        }
    }
    tx.execute("UPDATE resource SET merged_into = NULL", [])?;
    for t in tables_of(kind) {
        tx.execute(&format!("DELETE FROM {}", t.name), [])?;
    }
    tx.execute("DELETE FROM app_meta", [])?;
    Ok(())
}

/// Identidad de un archivo recién escrito: tipo, `file_uid` nuevo y marca de
/// guardado. Una copia hecha con «Guardar como» es otro archivo.
pub(crate) fn write_identity(tx: &Transaction<'_>, kind: FileKind, token: &str) -> rusqlite::Result<()> {
    for (key, value) in [
        ("created_with", format!("{} {}", neodapus_app::APP_TECHNICAL_NAME, env!("CARGO_PKG_VERSION"))),
        ("format", crate::format_of(kind).to_string()),
        ("file_kind", kind.key().to_string()),
        ("file_uid", neodapus_app::ids::new_uid()),
        ("code_norm_version", neodapus_domain::CODE_NORM_VERSION.to_string()),
        ("save_token", token.to_string()),
    ] {
        tx.execute("INSERT INTO app_meta (key, value) VALUES (?1, ?2)", params![key, value])?;
    }
    Ok(())
}

/// Reconoce el archivo por su contenido, no por su extensión (RN‑69):
/// `application_id`, versión, `format` y `file_kind`. Un archivo vacío pasa.
pub(crate) fn check_identity(conn: &Connection, expected: FileKind) -> Result<(), StoreFailure> {
    let app_id: i32 = conn.query_row("PRAGMA application_id", [], |r| r.get(0)).map_err(fail("lectura"))?;
    let version = current_version(conn).map_err(fail("lectura"))?;
    let actual = match app_id {
        crate::APPLICATION_ID => FileKind::Project,
        crate::LIBRARY_APPLICATION_ID => FileKind::Library,
        _ => {
            let tables: i64 = conn
                .query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table'", [], |r| r.get(0))
                .map_err(fail("lectura"))?;
            if tables > 0 || version != 0 {
                return Err(StoreFailure(match expected {
                    FileKind::Project => "el archivo no es una obra de NEODAPUS".into(),
                    FileKind::Library => "el archivo no es una biblioteca de NEODAPUS".into(),
                }));
            }
            return Ok(());
        }
    };
    if actual != expected {
        return Err(StoreFailure(match actual {
            FileKind::Library => "el archivo es una biblioteca de recursos (.neodapuslib), no es una obra; ábrala desde Insumos › Biblioteca".into(),
            FileKind::Project => {
                "el archivo es una obra (.neodapus), no es una biblioteca; ábrala desde Proyecto › Abrir".into()
            }
        }));
    }
    if version > latest_version(actual) {
        let what = if actual == FileKind::Project { "la obra" } else { "la biblioteca" };
        return Err(StoreFailure(format!(
            "{what} se guardó con una versión más reciente del programa (esquema {version}; esta versión conoce hasta {})",
            latest_version(actual)
        )));
    }
    // Las obras de esquema 1 a 4 no tienen `file_kind`: son obras (RN‑70).
    if version == latest_version(actual) {
        let (format, kind) = (meta(conn, "format")?, meta(conn, "file_kind")?);
        if format.as_deref() != Some(crate::format_of(actual)) || kind.as_deref() != Some(actual.key()) {
            return Err(damaged("su tipo de archivo no corresponde a su contenido"));
        }
    }
    Ok(())
}

/// Aviso cuando la extensión es la del otro tipo de archivo; manda el contenido.
pub(crate) fn extension_notice(path: &Path, kind: FileKind) -> Option<String> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    match kind {
        FileKind::Project if ext == neodapus_app::LIBRARY_FILE_EXTENSION => {
            Some("El archivo tiene extensión de biblioteca (.neodapuslib), pero es una obra.".into())
        }
        FileKind::Library if ext == neodapus_app::PROJECT_FILE_EXTENSION => {
            Some("El archivo tiene extensión de obra (.neodapus), pero es una biblioteca.".into())
        }
        _ => None,
    }
}

/// Abre un archivo para leerlo: comprueba identidad y estructura y, si es de un
/// esquema anterior, lo actualiza **en memoria** (el archivo no cambia hasta
/// guardar). Devuelve una conexión con el esquema actual ya verificado.
pub(crate) fn open_checked(path: &Path, kind: FileKind, up: &mut Upgrade<'_>) -> Result<Connection, StoreFailure> {
    if !path.exists() {
        return Err(StoreFailure(format!("no existe el archivo {}", path.display())));
    }
    // Se abre en solo lectura: abrir o previsualizar una obra no modifica el
    // archivo, y funciona aunque esté en una carpeta sin permiso de escritura.
    let mut conn = open_for_reading(path)?;
    // Todo se lee en una sola transacción: si otra sesión guarda mientras tanto,
    // no se mezcla parte de lo anterior con parte de lo nuevo.
    conn.execute_batch("BEGIN").map_err(fail("no se pudo leer el archivo"))?;
    check_identity(&conn, kind)?;
    check_integrity(&conn)?;
    if current_version(&conn).map_err(fail("lectura"))? < latest_version(kind) {
        let mut mem = open_in_memory()?;
        copy(&conn, &mut mem).map_err(fail("no se pudo leer el archivo"))?;
        let tx = mem.transaction().map_err(fail("migración"))?;
        migrate(&tx, kind, up)?;
        tx.commit().map_err(fail("migración"))?;
        conn = mem;
    }
    verify_schema(&conn, kind)?;
    verify_data(&conn)?;
    up.notices.extend(extension_notice(path, kind));
    Ok(conn)
}

/// Cómo se va a escribir en el archivo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WriteMode {
    /// El archivo tiene el contenido que se leyó: solo los cambios. Si otra
    /// sesión lo cambió, [`crate::conflict`] ya rechazó el guardado.
    Changes,
    /// Archivo nuevo, otro archivo o uno anterior al catálogo de M1.2: contenido
    /// completo.
    Replace,
}

/// Marca que se entrega a la sesión: identidad del archivo y su último guardado.
/// Si falta una de las dos, queda vacía; `None` solo si faltan ambas.
pub(crate) fn full_token(conn: &Connection) -> Result<Option<String>, StoreFailure> {
    let (uid, token) = (meta(conn, "file_uid")?, meta(conn, "save_token")?);
    if uid.is_none() && token.is_none() {
        return Ok(None);
    }
    Ok(Some(format!("{}/{}", uid.unwrap_or_default(), token.unwrap_or_default())))
}

/// Anota la marca de este guardado y devuelve la completa. La agrega si faltaba.
pub(crate) fn write_token(tx: &Transaction<'_>, token: &str, context: &str) -> Result<String, StoreFailure> {
    tx.execute(
        "INSERT INTO app_meta (key, value) VALUES ('save_token', ?1)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        [token],
    )
    .map_err(fail(context))?;
    Ok(full_token(tx)?.unwrap_or_default())
}

/// Decide el modo: si es el mismo archivo que se leyó, se escribe en sitio. Que
/// su contenido siga siendo el de la base ya lo comprobó [`crate::conflict`].
pub(crate) fn write_mode(on_disk: Option<&str>, base: Option<&str>, migrated: bool) -> WriteMode {
    let (Some(disk), Some(base), false) = (on_disk, base, migrated) else { return WriteMode::Replace };
    let file = |t: &str| t.split_once('/').map(|(f, _)| f.to_string()).filter(|f| !f.is_empty());
    if file(disk).is_some() && file(disk) == file(base) { WriteMode::Changes } else { WriteMode::Replace }
}

impl SqliteStore {
    /// Guarda solo los cambios si `base` corresponde al archivo; si no, ver
    /// [`WriteMode`]. Todo en una transacción: si algo falla, el archivo queda
    /// como estaba.
    fn save_impl(
        &self,
        path: &Path,
        base: Option<&SavedBase>,
        doc: &ProjectDocument,
    ) -> Result<SaveReport, StoreFailure> {
        const CONTEXT: &str = "no se pudo guardar la obra";
        let kind = FileKind::Project;
        doc.catalog.check().map_err(|e| StoreFailure(format!("{CONTEXT}: {e}")))?;
        let mut conn = open_rw(path)?;
        check_identity(&conn, kind)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(fail("no se pudo iniciar la transacción"))?;
        let blank = conflict::is_blank(&tx)?;
        // Una obra anterior al catálogo de M1.2 siempre se reescribe completa (ver
        // [`write_mode`]): lo que ponga aquí la migración no se guarda, y la moneda es la
        // de `doc`. Las de después se actualizan en su lugar.
        let applied = migrate(&tx, kind, &mut Upgrade::new(Unstated::Leave))?;
        if !applied.is_empty() {
            tracing::info!("esquema actualizado a {:?} en {}", applied, path.display());
        }
        tx.pragma_update(None, "application_id", crate::APPLICATION_ID).map_err(fail("configuración"))?;
        let disk =
            conflict::OnDisk { token: full_token(&tx)?, blank, migrated: applied.contains(&catalog_since(kind)) };
        // Antes de escribir nada: lo que otra sesión haya cambiado no se borra ni
        // se sobrescribe. Sin base es un archivo elegido por el usuario para
        // sustituirlo («Guardar como», obra nueva).
        if let Some(b) = base {
            let known = conflict::Known::Project(&b.doc);
            conflict::check(&tx, &disk, &b.token, known, CONTEXT)?;
        }
        let mode = write_mode(disk.token.as_deref(), base.map(|b| b.token.as_str()), disk.migrated);
        let token = new_token();
        if mode != WriteMode::Replace {
            // Si alguien quitó protecciones después de abrir, no se escribe.
            verify_schema(&tx, kind)?;
        }
        let rows = match (mode, base) {
            (WriteMode::Changes, Some(b)) => {
                crate::incremental::write_changes(&tx, &b.doc, doc).map_err(|e| e.into_failure(CONTEXT))?
            }
            _ => {
                let rows = Self::write(&tx, doc, &token).map_err(|e| e.into_failure(CONTEXT))?;
                verify_schema(&tx, kind)?;
                verify_data(&tx)?;
                rows
            }
        };
        let token = write_token(&tx, &token, CONTEXT)?;
        tx.commit().map_err(fail("no se pudo confirmar el guardado"))?;
        compare_marks(&conn, &doc.catalog);
        Ok(SaveReport { incremental: mode == WriteMode::Changes, rows_written: rows, token })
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
        full_token(&open_for_reading(path).ok()?).ok()?
    }

    fn load(&self, path: &Path) -> Result<ProjectDocument, StoreFailure> {
        Self::read(&open_checked(path, FileKind::Project, &mut Upgrade::default())?)
    }

    fn peek(&self, path: &Path) -> Result<Peek, StoreFailure> {
        let mut up = Upgrade::new(Unstated::Leave);
        let conn = open_checked(path, FileKind::Project, &mut up)?;
        let doc = Self::read_to_work(&conn, &mut up.notices)?;
        let undated =
            up.undated.iter().filter_map(|id| u64::try_from(*id).ok()).map(neodapus_domain::ResourceId).collect();
        Ok(Peek::new(doc, up.missing.is_none()).with_undated(undated))
    }

    fn open(&self, path: &Path, currency: Option<&str>) -> Result<Opening, StoreFailure> {
        let mut up = Upgrade::new(currency.map_or(Unstated::Ask, Unstated::Chosen));
        let conn = match open_checked(path, FileKind::Project, &mut up) {
            Err(e) => match up.missing {
                Some(m) if currency.is_none() => return Ok(Opening::NeedsCurrency(Box::new(m))),
                _ => return Err(e),
            },
            Ok(c) => c,
        };
        if currency.is_some() && up.missing.is_none() {
            // Entre la pregunta y la respuesta alguien le puso moneda: la suya manda.
            return Err(StoreFailure("otra sesión ya definió la moneda de esta obra; ábrala de nuevo".into()));
        }
        let doc = Self::read_to_work(&conn, &mut up.notices)?;
        // De la misma lectura que el contenido: si otra sesión guarda justo
        // ahora, la marca sigue siendo la de lo que se leyó.
        let token = full_token(&conn)?;
        Ok(Opening::Ready(Box::new(Opened { doc, notices: up.notices, token })))
    }

    fn backup(&self, source: &Path, destination: &Path) -> Result<(), StoreFailure> {
        if source == destination {
            return Err(StoreFailure("el respaldo no puede sobrescribir la obra original".into()));
        }
        let src = open_for_reading(source)?;
        check_identity(&src, FileKind::Project)?;
        let mut dst = open_rw(destination)?;
        copy(&src, &mut dst).map_err(fail("no se pudo crear el respaldo"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::APPLICATION_ID;
    use crate::testkit::tamper;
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
        tamper(&path, "UPDATE resource SET cost_date = 'ayer'");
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
            // Sin llaves foráneas ni triggers, para poder simular un archivo dañado.
            tamper(&path, sql);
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
            ("UPDATE resource SET cost_national = '-1' WHERE cost_national IS NOT NULL", "negativo"),
        ];
        for (sql, expected) in cases {
            SqliteStore.save(&path, &demo_document()).unwrap();
            tamper(&path, sql);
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
            ("UPDATE resource SET cost_national = '3.0000000000000'", "costo"),
            ("UPDATE project SET tax_rate = '16.0000000000001'", "impuesto"),
            ("UPDATE project SET exchange_rate = '1.0000000000001'", "cambio"),
        ] {
            SqliteStore.save(&path, &demo_document()).unwrap();
            tamper(&path, sql);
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
