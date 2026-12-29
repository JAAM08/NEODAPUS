//! Implementación del puerto `ProjectStore` sobre SQLite.

use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;

use chrono::NaiveDate;
use neodapus_app::attachments::{check_all, opening_notices};
use neodapus_app::task::{CANCELED_TEXT, Control};
use neodapus_app::{
    ArchiveStore, Opened, Opening, Peek, ProjectDocument, ProjectStore, SaveReport, SavedBase, StoreFailure,
};
use neodapus_domain::{
    Attachment, ContractInfo, CustomFieldKind, FileKind, FinancialSettings, MAX_ID, Party, Percent, ProjectInfo,
    ResourceColumns, Responsible, RoundingPolicy, RoundingStrategy, StoredContent, TenderInfo, TenderKind, WorkType,
};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};
use rust_decimal::Decimal;

use crate::catalog_read::read_catalog;
use crate::catalog_schema::{create_triggers, damaged, drop_triggers, tables_of, verify_data, verify_schema};
use crate::catalog_write::{SaveError, compare_marks, write_all};
use crate::conflict::{self, Chosen};
use crate::connection::{copy, open_for_reading, open_rw, open_rw_existing, open_scratch};
use crate::fault;
use crate::migrations::{Unstated, Upgrade, catalog_since, current_version, latest_version, migrate};
use crate::new_file::{NewFile, last_moment};
use crate::nodes::{Tree, TreeWriter, read_tree};
use crate::settings::{
    read_info_extra, read_resource_columns, read_sheet, read_versions, write_info_extra, write_resource_columns,
    write_sheet, write_version,
};
use crate::stored::{InFile, Writing, now_in};

/// Con qué empiezan los mensajes de un guardado.
const CONTEXT: &str = "no se pudo guardar la obra";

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
pub(crate) fn date_from_sql(s: Option<&str>, field: &str) -> Result<Option<NaiveDate>, StoreFailure> {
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
    pub(crate) fn write(
        tx: &Transaction<'_>,
        doc: &ProjectDocument,
        token: &str,
        w: &mut Writing<'_>,
    ) -> Result<usize, SaveError> {
        clear_file(tx, FileKind::Project)?;
        write_identity(tx, FileKind::Project, token)?;
        let mut rows = write_all(tx, &doc.catalog, w)?;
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
        rows += write_resource_columns(tx, &doc.resource_columns.stored(doc.catalog.fields.all()))?;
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

    /// `source` es el archivo de la obra: `conn` puede ser una copia actualizada de ella.
    pub(crate) fn read(conn: &Connection, source: &Path) -> Result<ProjectDocument, StoreFailure> {
        Self::read_with(conn, read_resource_columns(conn)?, source)
    }

    /// Lee la obra para trabajar con ella. Si lo único dañado es el acomodo de las columnas
    /// de los catálogos, que solo es apariencia, abre con el inicial y lo avisa: no hay
    /// razón para dejar fuera los precios. El archivo no se toca; todo lo demás se
    /// comprueba igual.
    fn read_to_work(
        conn: &Connection,
        source: &Path,
        notices: &mut Vec<String>,
    ) -> Result<ProjectDocument, StoreFailure> {
        let columns = read_resource_columns(conn).unwrap_or_else(|e| {
            notices.push(format!(
                "El acomodo de las columnas de los catálogos está dañado en el archivo ({}); se muestran las \
                 iniciales. Los datos y los precios no se alteraron. Se corrige al acomodar las columnas y guardar.",
                e.0
            ));
            ResourceColumns::default()
        });
        let doc = Self::read_with(conn, columns, source)?;
        notices.extend(opening_notices(&doc.catalog, FileKind::Project));
        Ok(doc)
    }

    fn read_with(
        conn: &Connection,
        resource_columns: ResourceColumns,
        source: &Path,
    ) -> Result<ProjectDocument, StoreFailure> {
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
            cost_date: date_from_sql(opt(7).as_deref(), "fecha de costos")?,
            start_date: date_from_sql(opt(8).as_deref(), "fecha de inicio")?,
            end_date: date_from_sql(opt(9).as_deref(), "fecha de término")?,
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
                publication_date: date_from_sql(opt(22).as_deref(), "publicación de la licitación")?,
                opening_date: date_from_sql(opt(23).as_deref(), "apertura de propuestas")?,
            },
            contract: ContractInfo {
                number: t(24),
                signing_date: date_from_sql(opt(25).as_deref(), "firma del contrato")?,
                start_date: date_from_sql(opt(26).as_deref(), "inicio del contrato")?,
                end_date: date_from_sql(opt(27).as_deref(), "término del contrato")?,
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

        let catalog = read_catalog(conn, FileKind::Project, source)?;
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
        // La columna de un campo que no está no estorba, y otro campo no la hereda.
        let resource_columns = resource_columns.stored(catalog.fields.all());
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
/// esquema anterior, lo actualiza **en una copia temporal** (el archivo no cambia hasta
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
        let mut copied = open_scratch()?;
        copy(&conn, &mut copied, &Control::new()).map_err(fail("no se pudo leer el archivo"))?;
        let tx = copied.transaction().map_err(fail("migración"))?;
        migrate(&tx, kind, up)?;
        tx.commit().map_err(fail("migración"))?;
        conn = copied;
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
    /// Otro archivo con el mismo nombre, uno que se vació o uno anterior al catálogo de
    /// M1.2: contenido completo.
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
pub(crate) fn write_mode(on_disk: Option<&str>, base: &str, migrated: bool) -> WriteMode {
    let (Some(disk), false) = (on_disk, migrated) else { return WriteMode::Replace };
    let file = |t: &str| t.split_once('/').map(|(f, _)| f.to_string()).filter(|f| !f.is_empty());
    if file(disk).is_some() && file(disk) == file(base) { WriteMode::Changes } else { WriteMode::Replace }
}

impl SqliteStore {
    /// Escribe la obra completa. `unchanged`: ver [`NewFile::unchanged`].
    fn write_whole(
        path: &Path,
        unchanged: Option<(&Path, &str)>,
        doc: &ProjectDocument,
        control: &Control,
    ) -> Result<SaveReport, StoreFailure> {
        let new = NewFile { path, kind: FileKind::Project, replace: true, unchanged, context: CONTEXT, control };
        let w = new
            .write(&doc.catalog, |tx, token, w| Self::write(tx, doc, token, w).map_err(|e| e.into_failure(CONTEXT)))?;
        Ok(SaveReport { incremental: false, rows_written: w.rows, token: w.token, notices: w.notices })
    }

    /// Sin `base` escribe uno completo con [`NewFile`]. Con ella
    /// guarda en su lugar: solo los cambios si corresponde al archivo; si no, ver
    /// [`WriteMode`]. Todo en una transacción: si algo falla, el archivo queda como estaba.
    fn save_impl(
        &self,
        path: &Path,
        base: Option<&SavedBase>,
        doc: &ProjectDocument,
        chosen: Chosen,
        control: &Control,
    ) -> Result<SaveReport, StoreFailure> {
        let kind = FileKind::Project;
        doc.catalog.check().map_err(|e| StoreFailure(format!("{CONTEXT}: {e}")))?;
        let Some(base) = base else { return Self::write_whole(path, None, doc, control) };
        // La obra que se abrió ya no está: no se crea otra en su lugar, porque quedarían dos y
        // la movida sería la vieja (RN‑72a).
        // Uno vacío que apareció ahí tampoco es ella.
        let here = std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0);
        if !here {
            // Los documentos que ya tenía se leen de ese archivo: con otro nombre no se podría.
            let stays = |a: &neodapus_domain::Attachment| base.doc.catalog.attachments.get(a.id).is_some();
            let way = if doc.catalog.attachments.all().iter().any(stays) {
                "Regréselo a su lugar y guarde otra vez o, si lo movió, elíjalo en «Guardar como» donde esté ahora. Con un \
                 nombre nuevo no se puede: sus documentos están en ese archivo"
            } else {
                "Regréselo a su lugar y guarde otra vez, o use «Guardar como» con un nombre nuevo o, si lo movió, con el \
                 archivo donde esté ahora"
            };
            return Err(StoreFailure(format!(
                "{CONTEXT}: el archivo ya no está en {}; pudo moverse, cambiar de nombre o eliminarse. No se creó otro, y \
                 sus cambios siguen aquí sin guardar. {way}",
                path.display()
            )));
        }
        let mut conn = open_rw_existing(path)?;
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
        // se sobrescribe.
        conflict::check(&tx, path, &disk, &base.token, conflict::Known::Project(&base.doc), chosen, CONTEXT)?;
        let mode = write_mode(disk.token.as_deref(), &base.token, disk.migrated);
        let token = new_token();
        let mut w = Writing::new(control, &doc.catalog);
        let rows = match mode {
            WriteMode::Changes => {
                // Si alguien quitó protecciones después de abrir, no se escribe.
                verify_schema(&tx, kind)?;
                crate::incremental::write_changes(&tx, &base.doc, doc, &mut w).map_err(|e| e.into_failure(CONTEXT))?
            }
            WriteMode::Replace => {
                let rows = Self::write(&tx, doc, &token, &mut w).map_err(|e| e.into_failure(CONTEXT))?;
                verify_schema(&tx, kind)?;
                verify_data(&tx)?;
                rows
            }
        };
        let token = write_token(&tx, &token, CONTEXT)?;
        fault::check(30).map_err(fail(CONTEXT))?;
        last_moment(control)?;
        tx.commit().map_err(fail("no se pudo confirmar el guardado"))?;
        // Ya está guardado: desde aquí nada es un error del guardado.
        fault::check(32).map_err(fail(CONTEXT))?;
        compare_marks(&conn, &doc.catalog);
        // Todos: si la obra se movió, los que ya tenía también se leen de aquí.
        now_in(path, doc.catalog.attachments.all().iter());
        let incremental = mode == WriteMode::Changes;
        Ok(SaveReport { incremental, rows_written: rows, token, notices: w.notices() })
    }
}

impl ProjectStore for SqliteStore {
    fn save(&self, path: &Path, doc: &ProjectDocument) -> Result<(), StoreFailure> {
        self.save_impl(path, None, doc, Chosen::No, &Control::new()).map(|_| ())
    }

    fn save_changes(
        &self,
        path: &Path,
        base: Option<&SavedBase>,
        doc: &ProjectDocument,
    ) -> Result<SaveReport, StoreFailure> {
        self.save_impl(path, base, doc, Chosen::No, &Control::new())
    }

    fn save_watched(
        &self,
        path: &Path,
        base: Option<&SavedBase>,
        doc: &ProjectDocument,
        control: &Control,
    ) -> Result<SaveReport, StoreFailure> {
        self.save_impl(path, base, doc, Chosen::No, control)
    }

    fn save_chosen(
        &self,
        path: &Path,
        base: &SavedBase,
        doc: &ProjectDocument,
        control: &Control,
    ) -> Result<SaveReport, StoreFailure> {
        let now = &doc.catalog.attachments;
        let documents = base.doc.catalog.attachments.all().iter().any(|a| now.get(a.id).is_some());
        self.save_impl(path, Some(base), doc, Chosen::Yes { documents }, control)
    }

    fn save_over_copy(
        &self,
        path: &Path,
        own: &Path,
        token: &str,
        doc: &ProjectDocument,
        control: &Control,
    ) -> Result<SaveReport, StoreFailure> {
        doc.catalog.check().map_err(|e| StoreFailure(format!("{CONTEXT}: {e}")))?;
        Self::write_whole(path, Some((own, token)), doc, control)
    }

    fn document_in(&self, path: &Path, document: &Attachment) -> Option<Arc<dyn StoredContent>> {
        Some(Arc::new(InFile::new(path, id_to_sql(document.id).ok()?, &document.hash)))
    }

    fn save_token(&self, path: &Path) -> Option<String> {
        full_token(&open_for_reading(path).ok()?).ok()?
    }

    fn load(&self, path: &Path) -> Result<ProjectDocument, StoreFailure> {
        Self::read(&open_checked(path, FileKind::Project, &mut Upgrade::default())?, path)
    }

    fn peek(&self, path: &Path) -> Result<Peek, StoreFailure> {
        let mut up = Upgrade::new(Unstated::Leave);
        let conn = open_checked(path, FileKind::Project, &mut up)?;
        let doc = Self::read_to_work(&conn, path, &mut up.notices)?;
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
        let doc = Self::read_to_work(&conn, path, &mut up.notices)?;
        // De la misma lectura que el contenido: si otra sesión guarda justo
        // ahora, la marca sigue siendo la de lo que se leyó.
        let token = full_token(&conn)?;
        Ok(Opening::Ready(Box::new(Opened { doc, notices: up.notices, token })))
    }

    fn backup(&self, source: &Path, destination: &Path) -> Result<(), StoreFailure> {
        self.backup_watched(source, destination, &Control::new())
    }

    fn backup_watched(&self, source: &Path, destination: &Path, control: &Control) -> Result<(), StoreFailure> {
        if source == destination {
            return Err(StoreFailure("el respaldo no puede sobrescribir la obra original".into()));
        }
        backup_file(source, destination, FileKind::Project, control)
    }
}

/// Copia un archivo página por página en uno nuevo. Es el mismo archivo: conserva su
/// identidad, su formato y también su espacio libre.
pub(crate) fn backup_file(
    source: &Path,
    destination: &Path,
    kind: FileKind,
    control: &Control,
) -> Result<(), StoreFailure> {
    let context = "no se pudo crear el respaldo";
    let src = open_for_reading(source)?;
    // Una sola lectura: si otra sesión guarda mientras tanto, la copia no la mezcla.
    src.execute_batch("BEGIN").map_err(fail(context))?;
    check_identity(&src, kind)?;
    let mut dst = open_rw(destination)?;
    if copy(&src, &mut dst, control).map_err(fail(context))? { Ok(()) } else { Err(StoreFailure(CANCELED_TEXT.into())) }
}

impl ArchiveStore for SqliteStore {
    fn kind(&self, path: &Path) -> Result<Option<FileKind>, StoreFailure> {
        crate::file_kind(path)
    }

    fn copy(&self, source: &Path, to: &Path, kind: FileKind, control: &Control) -> Result<(), StoreFailure> {
        backup_file(source, to, kind, control)
    }

    fn check(&self, path: &Path, kind: FileKind, control: &Control) -> Result<Vec<String>, StoreFailure> {
        let catalog = match kind {
            FileKind::Project => self.peek(path)?.into_doc().catalog,
            FileKind::Library => crate::SqliteLibraryStore.open(path)?.doc.catalog,
        };
        check_all(&catalog, kind, control).map_err(StoreFailure)
    }

    fn place(&self, from: &Path, to: &Path, replace: bool) -> std::io::Result<()> {
        crate::place::place(from, to, replace)
    }
}
