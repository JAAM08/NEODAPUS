//! Migraciones del esquema del archivo de obra.
//!
//! Cada migración lleva el esquema de la versión `n - 1` a la `n`. Nunca se
//! modifica una migración publicada: los cambios se agregan como una nueva.
//! Las etapas M1.2 en adelante (matrices, categorías, equipo, sobrecostos,
//! programa) y M2 (estimaciones) agregarán migraciones sin reescribir éstas.

use rusqlite::{Connection, Transaction};

/// Migración: versión destino y SQL.
pub struct Migration {
    pub version: i32,
    pub description: &'static str,
    pub sql: &'static str,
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
    },
    Migration {
        version: 3,
        description: "M1.1: unidad y cantidad en los agrupadores (parámetro de cálculo de la obra y de cada versión)",
        sql: r#"
ALTER TABLE project ADD COLUMN group_quantities INTEGER NOT NULL DEFAULT 0;
ALTER TABLE budget_version ADD COLUMN group_quantities INTEGER NOT NULL DEFAULT 0;
"#,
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
    },
];

/// Versión de esquema más reciente que conoce esta compilación.
pub fn latest_version() -> i32 {
    MIGRATIONS.last().map(|m| m.version).unwrap_or(0)
}

pub fn current_version(conn: &Connection) -> rusqlite::Result<i32> {
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
}

/// Aplica las migraciones pendientes dentro de la transacción dada.
/// Devuelve la lista de versiones aplicadas.
pub fn migrate(tx: &Transaction<'_>) -> rusqlite::Result<Vec<i32>> {
    let from: i32 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let mut applied = Vec::new();
    for m in MIGRATIONS.iter().filter(|m| m.version > from) {
        tx.execute_batch(m.sql)?;
        tx.pragma_update(None, "user_version", m.version)?;
        applied.push(m.version);
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_strictly_increasing_from_one() {
        for (i, m) in MIGRATIONS.iter().enumerate() {
            assert_eq!(m.version, i as i32 + 1);
            assert!(!m.description.is_empty());
        }
    }

    #[test]
    fn migrate_is_idempotent() {
        let mut c = Connection::open_in_memory().unwrap();
        let tx = c.transaction().unwrap();
        assert_eq!(migrate(&tx).unwrap(), vec![1, 2, 3, 4]);
        assert!(migrate(&tx).unwrap().is_empty());
        tx.commit().unwrap();
        assert_eq!(current_version(&c).unwrap(), latest_version());
    }
}
