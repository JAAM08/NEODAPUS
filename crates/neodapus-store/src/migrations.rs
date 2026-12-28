//! Migraciones del esquema del archivo de obra.
//!
//! Cada migración lleva el esquema de la versión `n - 1` a la `n`. Nunca se
//! modifica una migración publicada: los cambios se agregan como una nueva.
//! Las etapas M1.3 en adelante (matrices, categorías, equipo, sobrecostos,
//! programa) y M2 (estimaciones) agregarán migraciones sin reescribir éstas.
//!
//! La obra y la biblioteca tienen cada una su lista. Un cambio al catálogo se
//! agrega a las dos en la misma etapa; una prueba compara sus tablas.

use std::collections::BTreeMap;

use chrono::{Local, NaiveDateTime, Utc};
use neodapus_app::ids::new_uid;
use neodapus_app::{CURRENCIES_PATH, MissingCurrency, StoreFailure};
use neodapus_domain::{
    CODE_NORM_VERSION, CurrencyRole, CurrencySet, FileKind, FinancialSettings, ResourceId, ResourceKind,
    legacy_duplicates, norm_v1,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::catalog_read::DATETIME;
use crate::catalog_schema::{
    Edition, ORIGIN_TABLE, RESOURCE_COLUMNS, RESOURCE_INDEXES, TABLES_AFTER_RESOURCE, TABLES_BEFORE_RESOURCE,
    create_resource_table, damaged, drop_triggers, triggers_v1, triggers_v2, v2, v3, v4, verify_data, verify_edition,
};
use crate::fault;
use crate::sqlite::{date_from_sql, date_to_sql, dec_from_sql, fail};

/// Qué hacer con una obra de M1.1 que no dice su moneda. El programa nunca supone
/// una (D-072).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Unstated<'a> {
    /// No se actualiza: hay que preguntarla.
    #[default]
    Ask,
    /// La que eligió el usuario.
    Chosen(&'a str),
    /// El resultado no se va a usar para eso: solo se revisa la obra, o su contenido
    /// se sustituye en la misma transacción. Queda [`NOT_STATED`], nunca una moneda.
    Leave,
}

/// Código ISO 4217 de «sin moneda».
const NOT_STATED: &str = "XXX";
const NO_CURRENCY: &str =
    "la obra no dice en qué moneda están sus importes: ábrala desde Proyecto › Abrir para elegirla";

/// Lo que una actualización recibe y lo que averigua.
#[derive(Debug, Default)]
pub(crate) struct Upgrade<'a> {
    pub unstated: Unstated<'a>,
    /// Avisos para el usuario.
    pub notices: Vec<String>,
    /// La obra no decía su moneda.
    pub missing: Option<MissingCurrency>,
    /// Recursos de una obra de M1.1 con costo sin fecha: la del precio es la de hoy
    /// (RN‑17), pero la del recurso no se supone.
    pub(crate) undated: Vec<i64>,
}

impl<'a> Upgrade<'a> {
    pub fn new(unstated: Unstated<'a>) -> Self {
        Self { unstated, ..Self::default() }
    }
}

/// Paso de una migración que no se puede expresar en SQL fijo. Corre en la misma
/// transacción que el resto.
type CodeStep = fn(&Transaction<'_>, &mut Upgrade<'_>) -> Result<(), StoreFailure>;

/// Migración: versión destino, SQL y, si hace falta, un paso en código después.
pub struct Migration {
    pub version: i32,
    pub description: &'static str,
    pub sql: &'static str,
    code: Option<CodeStep>,
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        description: "Esquema inicial M1.0: obra, partes, responsables, niveles, presupuesto y recursos",
        sql: r#"
CREATE TABLE app_meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE project (
    id                       INTEGER PRIMARY KEY CHECK (id = 1),
    code                     TEXT NOT NULL DEFAULT '',
    name                     TEXT NOT NULL,
    description              TEXT NOT NULL DEFAULT '',
    location                 TEXT NOT NULL DEFAULT '',
    city                     TEXT NOT NULL DEFAULT '',
    state                    TEXT NOT NULL DEFAULT '',
    work_type                TEXT NOT NULL,
    cost_date                TEXT,
    start_date               TEXT,
    end_date                 TEXT,
    currency                 TEXT NOT NULL,
    secondary_currency       TEXT,
    exchange_rate            TEXT NOT NULL,
    tax_name                 TEXT NOT NULL,
    tax_rate                 TEXT NOT NULL,
    indicator_name           TEXT NOT NULL DEFAULT '',
    indicator_rate           TEXT NOT NULL DEFAULT '0',
    quantity_decimals        INTEGER NOT NULL,
    unit_price_decimals      INTEGER NOT NULL,
    amount_decimals          INTEGER NOT NULL,
    rounding_strategy        TEXT NOT NULL,
    is_demo                  INTEGER NOT NULL DEFAULT 0,
    tender_kind              TEXT NOT NULL,
    tender_number            TEXT NOT NULL DEFAULT '',
    tender_call_number       TEXT NOT NULL DEFAULT '',
    tender_description       TEXT NOT NULL DEFAULT '',
    tender_publication_date  TEXT,
    tender_opening_date      TEXT,
    contract_number          TEXT NOT NULL DEFAULT '',
    contract_signing_date    TEXT,
    contract_start_date      TEXT,
    contract_end_date        TEXT,
    contract_advance_percent TEXT NOT NULL DEFAULT '0'
);

CREATE TABLE party (
    role                    TEXT PRIMARY KEY CHECK (role IN ('cliente', 'concursante')),
    name                    TEXT NOT NULL DEFAULT '',
    rfc                     TEXT NOT NULL DEFAULT '',
    address                 TEXT NOT NULL DEFAULT '',
    city                    TEXT NOT NULL DEFAULT '',
    state                   TEXT NOT NULL DEFAULT '',
    postal_code             TEXT NOT NULL DEFAULT '',
    email                   TEXT NOT NULL DEFAULT '',
    phone                   TEXT NOT NULL DEFAULT '',
    legal_representative    TEXT NOT NULL DEFAULT '',
    representative_position TEXT NOT NULL DEFAULT '',
    cmic_registry           TEXT NOT NULL DEFAULT '',
    repse_registry          TEXT NOT NULL DEFAULT ''
);

CREATE TABLE responsible (
    sort_index INTEGER PRIMARY KEY,
    role       TEXT NOT NULL DEFAULT '',
    name       TEXT NOT NULL DEFAULT '',
    job_title  TEXT NOT NULL DEFAULT ''
);

CREATE TABLE level_label (
    depth INTEGER PRIMARY KEY,
    label TEXT NOT NULL
);

CREATE TABLE budget_node (
    id            INTEGER PRIMARY KEY,
    parent_id     INTEGER REFERENCES budget_node (id),
    sibling_index INTEGER NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('agrupador', 'concepto')),
    code          TEXT NOT NULL DEFAULT '',
    description   TEXT NOT NULL DEFAULT '',
    unit          TEXT NOT NULL DEFAULT '',
    quantity      TEXT NOT NULL DEFAULT '0',
    unit_price    TEXT NOT NULL DEFAULT '0',
    price_origin  TEXT NOT NULL DEFAULT 'capturado',
    notes         TEXT NOT NULL DEFAULT ''
);
CREATE INDEX budget_node_parent ON budget_node (parent_id, sibling_index);

CREATE TABLE resource (
    id          INTEGER PRIMARY KEY,
    kind        TEXT NOT NULL,
    code        TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    unit        TEXT NOT NULL DEFAULT '',
    family      TEXT NOT NULL DEFAULT '',
    cost        TEXT NOT NULL DEFAULT '0',
    cost_date   TEXT
);
CREATE INDEX resource_kind_code ON resource (kind, code);
"#,
        code: None,
    },
    Migration {
        version: 2,
        description: "M1.1: hoja configurable (columnas, campos personalizados, estilos por nivel), divisiones y \
                      logotipos de la obra, y versiones del presupuesto",
        sql: r#"
CREATE TABLE division (
    sort_index INTEGER PRIMARY KEY,
    label      TEXT NOT NULL,
    value      TEXT NOT NULL DEFAULT ''
);

CREATE TABLE logo (
    role   TEXT PRIMARY KEY CHECK (role IN ('cliente', 'concursante')),
    format TEXT NOT NULL CHECK (format IN ('png', 'jpeg')),
    data   BLOB NOT NULL
);

CREATE TABLE custom_field (
    id            INTEGER PRIMARY KEY,
    sort_index    INTEGER NOT NULL,
    name          TEXT NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('texto', 'numero', 'formula')),
    decimals      INTEGER NOT NULL DEFAULT 0,
    expression    TEXT NOT NULL DEFAULT '',
    sum_in_groups INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE sheet_column (
    sort_index INTEGER PRIMARY KEY,
    key        TEXT NOT NULL UNIQUE,
    visible    INTEGER NOT NULL,
    width      INTEGER
);

CREATE TABLE level_style (
    depth      INTEGER PRIMARY KEY,
    bold       INTEGER NOT NULL,
    italic     INTEGER NOT NULL,
    text_color TEXT,
    fill_color TEXT
);

-- Valores de campos personalizados por elemento (los calculados no se guardan).
CREATE TABLE node_value (
    node_id  INTEGER NOT NULL REFERENCES budget_node (id),
    field_id INTEGER NOT NULL,
    kind     TEXT NOT NULL CHECK (kind IN ('texto', 'numero')),
    value    TEXT NOT NULL,
    PRIMARY KEY (node_id, field_id)
);

CREATE TABLE budget_version (
    id                  INTEGER PRIMARY KEY,
    sort_index          INTEGER NOT NULL,
    kind                TEXT NOT NULL,
    name                TEXT NOT NULL,
    created             TEXT NOT NULL,
    notes               TEXT NOT NULL DEFAULT '',
    frozen              INTEGER NOT NULL DEFAULT 0,
    quantity_decimals   INTEGER NOT NULL,
    unit_price_decimals INTEGER NOT NULL,
    amount_decimals     INTEGER NOT NULL,
    rounding_strategy   TEXT NOT NULL
);

CREATE TABLE version_node (
    version_id    INTEGER NOT NULL REFERENCES budget_version (id),
    id            INTEGER NOT NULL,
    parent_id     INTEGER,
    sibling_index INTEGER NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('agrupador', 'concepto')),
    code          TEXT NOT NULL DEFAULT '',
    description   TEXT NOT NULL DEFAULT '',
    unit          TEXT NOT NULL DEFAULT '',
    quantity      TEXT NOT NULL DEFAULT '0',
    unit_price    TEXT NOT NULL DEFAULT '0',
    price_origin  TEXT NOT NULL DEFAULT 'capturado',
    notes         TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (version_id, id)
);

CREATE TABLE version_node_value (
    version_id INTEGER NOT NULL REFERENCES budget_version (id),
    node_id    INTEGER NOT NULL,
    field_id   INTEGER NOT NULL,
    kind       TEXT NOT NULL CHECK (kind IN ('texto', 'numero')),
    value      TEXT NOT NULL,
    PRIMARY KEY (version_id, node_id, field_id)
);
"#,
        code: None,
    },
    Migration {
        version: 3,
        description: "M1.1: unidad y cantidad en los agrupadores (parámetro de cálculo de la obra y de cada versión)",
        sql: r#"
ALTER TABLE project ADD COLUMN group_quantities INTEGER NOT NULL DEFAULT 0;
ALTER TABLE budget_version ADD COLUMN group_quantities INTEGER NOT NULL DEFAULT 0;
"#,
        code: None,
    },
    Migration {
        version: 4,
        description: "M1.1: cantidad de agrupador capturada o no (cero explícito ≠ sin capturar)",
        // Hasta la versión 3, una cantidad 0 en un agrupador significaba «sin
        // capturar» y cualquier otra se multiplicaba. Se conserva ese
        // significado: solo las distintas de 0 quedan marcadas como capturadas,
        // así el costo directo de una obra anterior no cambia (bitácora D-045).
        sql: r#"
ALTER TABLE budget_node ADD COLUMN quantity_set INTEGER NOT NULL DEFAULT 0;
ALTER TABLE version_node ADD COLUMN quantity_set INTEGER NOT NULL DEFAULT 0;
UPDATE budget_node SET quantity_set = 1 WHERE kind = 'agrupador' AND CAST(quantity AS REAL) <> 0;
UPDATE version_node SET quantity_set = 1 WHERE kind = 'agrupador' AND CAST(quantity AS REAL) <> 0;
"#,
        code: None,
    },
    Migration {
        version: 5,
        description: "M1.2: catálogo de recursos completo (monedas, familias, proveedores, historial, cotizaciones, \
                      homologaciones, campos, adjuntos), clave única por naturaleza y protección de la historia",
        sql: "",
        code: Some(project_5),
    },
    Migration {
        version: 6,
        description: CATALOG_2,
        sql: "",
        code: Some(|tx, up| catalog_2(tx, up, FileKind::Project)),
    },
    Migration { version: 7, description: CATALOG_3, sql: "", code: Some(|tx, _| catalog_3(tx, FileKind::Project)) },
    Migration {
        version: 8,
        description: "M1.2.4: columnas de cada lista de recursos",
        // Sin renglones, la lista usa las columnas iniciales (bitácora D-114).
        sql: RESOURCE_COLUMN_TABLE,
        code: None,
    },
    Migration { version: 9, description: CATALOG_4, sql: "", code: Some(|tx, _| catalog_4(tx, FileKind::Project)) },
];

/// Columnas de cada lista de recursos. Solo es apariencia: si el archivo la perdió o está
/// dañada, al acomodar las columnas y guardar se vuelve a crear (R‑04).
pub(crate) const RESOURCE_COLUMN_TABLE: &str = r#"
CREATE TABLE resource_column (
    list       TEXT NOT NULL,
    sort_index INTEGER NOT NULL CHECK (sort_index >= 0),
    key        TEXT NOT NULL,
    visible    INTEGER NOT NULL CHECK (visible IN (0, 1)),
    width      INTEGER,
    PRIMARY KEY (list, key)
);
"#;

/// Esquema de la biblioteca de referencia (`.neodapuslib`).
pub const LIBRARY_MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        description: "M1.2: biblioteca de referencia con el esquema de catálogo v1",
        sql: "CREATE TABLE app_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        code: Some(library_1),
    },
    Migration {
        version: 2,
        description: CATALOG_2,
        sql: "",
        code: Some(|tx, up| catalog_2(tx, up, FileKind::Library)),
    },
    Migration { version: 3, description: CATALOG_3, sql: "", code: Some(|tx, _| catalog_3(tx, FileKind::Library)) },
    Migration { version: 4, description: CATALOG_4, sql: "", code: Some(|tx, _| catalog_4(tx, FileKind::Library)) },
];

const CATALOG_2: &str = "M1.2.3: fecha propia del recurso, propietario del equipo e historial que registra cuando se \
                         quita un precio";
const CATALOG_3: &str = "M1.2.3: la protección del historial de precios compara los costos con todos sus decimales";
const CATALOG_4: &str = "M1.2.8: descripción, comentario, longitud, formato y moneda de los campos del catálogo";

/// Versión en que ese tipo de archivo recibió el catálogo v1. Al pasar por ella, la
/// migración genera los `uid` de los recursos y del archivo; desde ahí se conservan.
pub(crate) fn catalog_since(kind: FileKind) -> i32 {
    match kind {
        FileKind::Project => 5,
        FileKind::Library => 1,
    }
}

/// Migraciones de un tipo de archivo.
pub fn migrations_of(kind: FileKind) -> &'static [Migration] {
    match kind {
        FileKind::Project => MIGRATIONS,
        FileKind::Library => LIBRARY_MIGRATIONS,
    }
}

/// Versión de esquema más reciente que conoce esta compilación.
pub fn latest_version(kind: FileKind) -> i32 {
    migrations_of(kind).last().map(|m| m.version).unwrap_or(0)
}

pub fn current_version(conn: &Connection) -> rusqlite::Result<i32> {
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
}

/// Aplica las migraciones pendientes dentro de la transacción dada.
/// Devuelve la lista de versiones aplicadas y deja en `up` lo que averiguó.
pub(crate) fn migrate(tx: &Transaction<'_>, kind: FileKind, up: &mut Upgrade<'_>) -> Result<Vec<i32>, StoreFailure> {
    migrate_to(tx, kind, latest_version(kind), up)
}

/// Igual que [`migrate`], hasta esa versión.
pub(crate) fn migrate_to(
    tx: &Transaction<'_>,
    kind: FileKind,
    to: i32,
    up: &mut Upgrade<'_>,
) -> Result<Vec<i32>, StoreFailure> {
    let sql = || fail("migración");
    let from = current_version(tx).map_err(sql())?;
    let mut applied = Vec::new();
    for m in migrations_of(kind).iter().filter(|m| m.version > from && m.version <= to) {
        tx.execute_batch(m.sql).map_err(sql())?;
        if let Some(step) = m.code {
            step(tx, up)?;
        }
        tx.pragma_update(None, "user_version", m.version).map_err(sql())?;
        applied.push(m.version);
    }
    Ok(applied)
}

/// Biblioteca, esquema 1: el catálogo completo, con `resource` creada entera.
fn library_1(tx: &Transaction<'_>, _: &mut Upgrade<'_>) -> Result<(), StoreFailure> {
    let sql = || fail("esquema de la biblioteca");
    for s in [TABLES_BEFORE_RESOURCE, &create_resource_table(), TABLES_AFTER_RESOURCE, RESOURCE_INDEXES] {
        tx.execute_batch(s).map_err(sql())?;
    }
    create_all(tx, &triggers_v1(FileKind::Library)).map_err(sql())
}

/// Obra, esquema 5 (M1.2): tablas del catálogo, paso de datos, índices y
/// triggers, y verificación (`docs/DISEÑO_M1.2.md` §8.5). Si algo falla, la
/// transacción se revierte y la obra no cambia.
fn project_5(tx: &Transaction<'_>, up: &mut Upgrade<'_>) -> Result<(), StoreFailure> {
    let sql = || fail("migración 5");
    // 5a: tablas y columnas, en un orden en que cada referencia ya existe.
    tx.execute_batch(TABLES_BEFORE_RESOURCE).map_err(sql())?;
    for column in RESOURCE_COLUMNS {
        tx.execute_batch(&format!("ALTER TABLE resource ADD COLUMN {column}")).map_err(sql())?;
    }
    tx.execute_batch(TABLES_AFTER_RESOURCE).map_err(sql())?;
    tx.execute_batch(ORIGIN_TABLE).map_err(sql())?;
    // Paso de datos, todavía sin triggers ni índices.
    project_5_data(tx, up)?;
    // 5b: índices y triggers. Desde aquí nadie puede poner la marca heredada.
    tx.execute_batch(RESOURCE_INDEXES).map_err(sql())?;
    create_all(tx, &triggers_v1(FileKind::Project)).map_err(sql())?;
    verify_data(tx)
}

fn create_all(tx: &Transaction<'_>, triggers: &[String]) -> rusqlite::Result<()> {
    triggers.iter().try_for_each(|t| tx.execute_batch(t))
}

/// Catálogo v2 (obra 6, biblioteca 2). Cambia el archivo en su lugar: ningún
/// recurso ni registro cambia de id, de `uid` ni de contenido. Si algo falla, la
/// transacción se revierte y el archivo no cambia.
fn catalog_2(tx: &Transaction<'_>, up: &mut Upgrade<'_>, kind: FileKind) -> Result<(), StoreFailure> {
    let sql = || fail("actualización del catálogo");
    // Al crear los triggers de nuevo se perdería el rastro de un archivo alterado
    // fuera del programa: se comprueba antes, con el esquema que debe tener.
    verify_edition(tx, kind, Edition::V1)?;
    verify_data(tx)?;
    let blank = "SELECT EXISTS (SELECT 1 FROM price_record WHERE cost_national IS NULL AND cost_foreign IS NULL)";
    if tx.query_row(blank, [], |r| r.get(0)).map_err(sql())? {
        return Err(damaged("un registro del historial de precios no tiene ningún costo"));
    }
    drop_triggers(tx).map_err(sql())?;
    tx.execute_batch(v2::COLUMNS).map_err(sql())?;
    resource_dates(tx, up)?;
    tx.execute_batch(v2::PRICE_RECORD).map_err(sql())?;
    create_all(tx, &triggers_v2(kind)).map_err(sql())?;
    verify_data(tx)
}

/// Catálogo v3 (obra 7, biblioteca 3). Sustituye un trigger; ninguna tabla, índice ni
/// dato cambia. Si el archivo no tiene el esquema que debe, no se actualiza.
fn catalog_3(tx: &Transaction<'_>, kind: FileKind) -> Result<(), StoreFailure> {
    let sql = || fail("actualización del catálogo");
    verify_edition(tx, kind, Edition::V2)?;
    tx.execute_batch(&format!("DROP TRIGGER {}", v3::PROTECT_DELETE)).map_err(sql())?;
    tx.execute_batch(&v3::protect_delete()).map_err(sql())
}

/// Catálogo v4 (obra 9, biblioteca 4). Agrega cinco columnas a los campos personalizados y
/// no toca nada más. Un texto no guardaba su longitud: toma la mayor, para que lo que ya
/// está quepa. Un número queda sin formato: no se adivina si guarda dinero.
fn catalog_4(tx: &Transaction<'_>, kind: FileKind) -> Result<(), StoreFailure> {
    let sql = || fail("actualización del catálogo");
    verify_edition(tx, kind, Edition::V3)?;
    verify_data(tx)?;
    fault::check(20).map_err(sql())?;
    for (i, column) in (21..).zip(v4::COLUMNS) {
        tx.execute_batch(column).map_err(sql())?;
        fault::check(i).map_err(sql())?;
    }
    let text = neodapus_domain::ResourceFieldKind::Text.key();
    let max = neodapus_domain::fields::MAX_TEXT_LENGTH as i64;
    tx.execute("UPDATE resource_field SET max_length = ?1 WHERE kind = ?2", params![max, text]).map_err(sql())?;
    fault::check(26).map_err(sql())?;
    verify_data(tx)
}

/// La fecha del recurso: la que hasta ahora se veía en su ficha, que era la de su
/// precio; sin precio, la del día en que se dio de alta. Si no se sabe, vacía.
fn resource_dates(tx: &Transaction<'_>, up: &mut Upgrade<'_>) -> Result<(), StoreFailure> {
    let sql = || fail("actualización del catálogo");
    tx.execute("UPDATE resource SET resource_date = cost_date", []).map_err(sql())?;
    for id in &up.undated {
        tx.execute("UPDATE resource SET resource_date = NULL WHERE id = ?1", [id]).map_err(sql())?;
    }
    let unpriced: Vec<(i64, String)> = tx
        .prepare("SELECT id, created FROM resource WHERE cost_date IS NULL AND created IS NOT NULL")
        .and_then(|mut s| s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())
        .map_err(sql())?;
    for (id, created) in unpriced {
        // Una fecha ilegible la reclama la lectura, con su lugar.
        let Ok(t) = NaiveDateTime::parse_from_str(&created, DATETIME) else { continue };
        let day = t.and_utc().with_timezone(&Local).date_naive();
        tx.execute("UPDATE resource SET resource_date = ?2 WHERE id = ?1", params![id, date_to_sql(Some(day))])
            .map_err(sql())?;
    }
    Ok(())
}

/// Lo que hay que saber para preguntar la moneda de una obra que no la dice
/// (M1.1 dejaba el campo vacío), D-072.
fn missing_currency(tx: &Transaction<'_>, f: &FinancialSettings) -> Result<MissingCurrency, StoreFailure> {
    let err = || fail("lectura de la moneda");
    let count = |sql: &str| tx.query_row(sql, [], |r| r.get::<_, i64>(0)).map(|n| n as usize).map_err(err());
    let secondary = f.secondary_currency.as_deref().map(str::trim).filter(|s| !s.is_empty());
    Ok(MissingCurrency {
        project: tx.query_row("SELECT name FROM project WHERE id = 1", [], |r| r.get(0)).map_err(err())?,
        secondary: secondary.map(|s| (s.to_string(), f.exchange_rate)),
        unit_prices: count("SELECT count(*) FROM budget_node WHERE CAST(unit_price AS REAL) <> 0")?,
        version_prices: count("SELECT count(*) FROM version_node WHERE CAST(unit_price AS REAL) <> 0")?,
        frozen_versions: count(
            "SELECT count(*) FROM budget_version v WHERE v.frozen <> 0 AND EXISTS
                (SELECT 1 FROM version_node n WHERE n.version_id = v.id AND CAST(n.unit_price AS REAL) <> 0)",
        )?,
        resource_costs: count("SELECT count(*) FROM resource WHERE CAST(cost AS REAL) <> 0")?,
        first_records: count("SELECT count(*) FROM resource")?,
    })
}

struct OldResource {
    id: i64,
    kind: String,
    code: String,
    family: String,
    cost: String,
    date: Option<String>,
}

fn project_5_data(tx: &Transaction<'_>, up: &mut Upgrade<'_>) -> Result<(), StoreFailure> {
    let sql = || fail("migración 5");
    for (key, value) in [
        ("file_kind", FileKind::Project.key().to_string()),
        ("file_uid", new_uid()),
        ("code_norm_version", CODE_NORM_VERSION.to_string()),
    ] {
        tx.execute("INSERT INTO app_meta (key, value) VALUES (?1, ?2)", params![key, value]).map_err(sql())?;
    }
    // Monedas: obra y nacional = moneda base; la secundaria, con el factor invertido.
    let project = tx
        .query_row(
            "SELECT currency, secondary_currency, exchange_rate, rounding_strategy FROM project WHERE id = 1",
            [],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            },
        )
        .optional()
        .map_err(sql())?;
    let Some((currency, secondary_currency, rate, rounding)) = project else {
        // Sin la fila de la obra solo un archivo nuevo o vacío no tiene datos que
        // pasar; si hay recursos, el archivo está incompleto (C32).
        let resources: bool = tx.query_row("SELECT EXISTS (SELECT 1 FROM resource)", [], |r| r.get(0)).map_err(sql())?;
        if resources {
            return Err(StoreFailure(
                "el archivo está incompleto: tiene recursos, pero faltan los datos generales de la obra. No se \
                 modificó; abra un respaldo"
                    .into(),
            ));
        }
        return Ok(());
    };
    let exchange_rate = dec_from_sql(&rate, "tipo de cambio")?;
    let mut financial = FinancialSettings { currency, secondary_currency, exchange_rate, ..Default::default() };
    let asked = financial.currency.trim().is_empty();
    if asked {
        up.missing = Some(missing_currency(tx, &financial)?);
        financial.currency = match up.unstated {
            Unstated::Ask => return Err(StoreFailure(NO_CURRENCY.into())),
            Unstated::Chosen(code) => code.to_string(),
            Unstated::Leave => NOT_STATED.to_string(),
        };
        // La misma moneda escrita distinto («usd») no es otra.
        if let Some(s) = financial.secondary_currency.as_mut().filter(|s| s.trim() != financial.currency)
            && s.trim().eq_ignore_ascii_case(&financial.currency)
        {
            s.clone_from(&financial.currency);
        }
    }
    let (set, converted) = CurrencySet::from_financial(&financial).ok_or_else(|| StoreFailure(NO_CURRENCY.into()))?;
    for role in CurrencyRole::ALL {
        let Some(c) = set.get(role) else { continue };
        tx.execute(
            "INSERT INTO currency (role, code, factor) VALUES (?1, ?2, ?3)",
            params![role.key(), c.code, c.factor.to_string()],
        )
        .map_err(sql())?;
    }
    if let Some(f) = &set.foreign {
        let base = &set.project.code;
        up.notices.push(if asked && f.code == *base {
            format!(
                "La moneda secundaria es la misma que se eligió para la obra ({base}): su tipo de cambio es 1. El que tenía capturado, {rate}, ya no se usa."
            )
        } else if converted {
            format!(
                "Revise el tipo de cambio de {0}: ahora se guarda como {1} {0} por 1 {base} (antes, {rate} {base} por 1 {0}). Ningún importe cambia. Se corrige en {CURRENCIES_PATH}.",
                f.code, f.factor
            )
        } else {
            format!(
                "Revise el tipo de cambio de {0}: el anterior ({rate}) no se puede expresar en {0} por 1 {base} y quedó en 1. Ningún importe cambia. Corríjalo en {CURRENCIES_PATH}.",
                f.code
            )
        });
    }

    let old: Vec<OldResource> = tx
        .prepare("SELECT id, kind, code, family, cost, cost_date FROM resource ORDER BY id")
        .and_then(|mut s| {
            s.query_map([], |r| {
                Ok(OldResource {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    code: r.get(2)?,
                    family: r.get(3)?,
                    cost: r.get(4)?,
                    date: r.get(5)?,
                })
            })?
            .collect()
        })
        .map_err(sql())?;
    // Repeticiones heredadas: es el único momento en que se escribe la marca 1.
    let mut keys = Vec::with_capacity(old.len());
    for r in &old {
        let kind = ResourceKind::from_key(&r.kind)
            .ok_or_else(|| StoreFailure(format!("tipo de recurso desconocido «{}»", r.kind)))?;
        keys.push((
            ResourceId(crate::sqlite::id_from_sql(r.id, &format!("el recurso «{}»", r.code))?),
            kind,
            r.code.as_str(),
        ));
    }
    let legacy = legacy_duplicates(keys);

    let now = Utc::now();
    let (now_text, today) = (now.format(DATETIME).to_string(), chrono::Local::now().date_naive());
    let mut families: BTreeMap<String, i64> = BTreeMap::new();
    let mut undated = Vec::new();
    for (i, r) in old.iter().enumerate() {
        // Familias: cada texto distinto (normalizado) es una familia.
        let norm = norm_v1(&r.family);
        let family = if norm.is_empty() {
            None
        } else if let Some(id) = families.get(&norm) {
            Some(*id)
        } else {
            let id = families.len() as i64 + 1;
            tx.execute(
                "INSERT INTO family (id, name, name_norm, sort_index) VALUES (?1, ?2, ?3, ?4)",
                params![id, r.family.trim(), norm, id - 1],
            )
            .map_err(sql())?;
            families.insert(norm, id);
            Some(id)
        };
        let cost = dec_from_sql(&r.cost, "costo de recurso")?.to_string();
        let date = match date_from_sql(r.date.as_deref(), "fecha de costo de recurso")? {
            Some(d) => d,
            None => {
                // Un precio necesita fecha; por omisión, la de hoy (RN‑17).
                up.undated.push(r.id);
                undated.push(if r.code.trim().is_empty() { format!("#{}", r.id) } else { r.code.trim().to_string() });
                today
            }
        }
        .format("%Y-%m-%d")
        .to_string();
        tx.execute(
            "UPDATE resource SET uid = ?2, code_norm = ?3, legacy_dup = ?4, family_id = ?5, cost_national = ?6,
                cost_date = ?7, is_compound = (kind = 'matriz') WHERE id = ?1",
            params![r.id, new_uid(), norm_v1(&r.code), legacy.contains(&ResourceId(r.id as u64)), family, cost, date],
        )
        .map_err(sql())?;
        // Registro inicial del historial (RN‑21).
        tx.execute(
            "INSERT INTO price_record (id, resource_id, cost_national, price_date, currency_obra, currency_national,
                currency_foreign, factor_national, factor_foreign, formula_national_source, formula_foreign_source,
                rounding_strategy, calc_version, base_cost, final_cost, recorded_at, origin)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'ninguna', 'ninguna', ?10, ?11, ?3, ?3, ?12, 'migracion')",
            params![
                i as i64 + 1,
                r.id,
                cost,
                date,
                set.project.code,
                set.national.code,
                set.foreign.as_ref().map(|f| f.code.clone()),
                set.national.factor.to_string(),
                set.foreign.as_ref().map(|f| f.factor.to_string()),
                rounding,
                neodapus_domain::CALC_VERSION,
                now_text
            ],
        )
        .map_err(sql())?;
    }
    if !undated.is_empty() {
        let list = undated.iter().take(5).map(|c| format!("«{c}»")).collect::<Vec<_>>().join(", ");
        up.notices.push(format!(
            "{} recurso(s) tenían costo sin fecha ({list}{}): se les puso la de hoy, porque ahora todo precio lleva fecha.",
            undated.len(),
            if undated.len() > 5 { "…" } else { "" }
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog_schema::verify_schema;
    use crate::connection::open_in_memory;

    #[test]
    fn versions_are_strictly_increasing_from_one() {
        for kind in [FileKind::Project, FileKind::Library] {
            for (i, m) in migrations_of(kind).iter().enumerate() {
                assert_eq!(m.version, i as i32 + 1);
                assert!(!m.description.is_empty());
            }
        }
    }

    #[test]
    fn migrate_is_idempotent() {
        for (kind, versions) in
            [(FileKind::Project, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]), (FileKind::Library, vec![1, 2, 3, 4])]
        {
            let mut c = open_in_memory().unwrap();
            let tx = c.transaction().unwrap();
            assert_eq!(migrate(&tx, kind, &mut Upgrade::default()).unwrap(), versions);
            assert!(migrate(&tx, kind, &mut Upgrade::default()).unwrap().is_empty());
            verify_schema(&tx, kind).unwrap();
            tx.commit().unwrap();
            assert_eq!(current_version(&c).unwrap(), latest_version(kind));
        }
    }
}
