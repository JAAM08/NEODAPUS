//! Esquema de catálogo, el mismo en la obra (`.neodapus`) y en la biblioteca
//! (`.neodapuslib`): tablas, índices y triggers (`docs/DISEÑO_M1.2.md` §8.3 y
//! §8.4). El v1 llega a la obra en la migración 5 y a la biblioteca en su esquema
//! 1; el v2 ([`v2`]), en la 6 y en el 2; el v3 ([`v3`]), en la 7 y en el 3; el v4
//! ([`v4`]), en la 9 y en el 4.
//!
//! Los triggers son la garantía de que ni un error del programa ni una sentencia
//! SQL directa repiten una clave dentro de una naturaleza, cambian o borran el
//! historial, ni sustituyen una fila protegida con `REPLACE`.

use std::sync::OnceLock;

use neodapus_app::StoreFailure;
use neodapus_domain::FileKind;
use rusqlite::Connection;

use crate::sqlite::fail;

/// Tablas a las que `resource` hace referencia.
pub(crate) const TABLES_BEFORE_RESOURCE: &str = r#"
CREATE TABLE currency (
    role         TEXT PRIMARY KEY CHECK (role IN ('obra','nacional','extranjera')),
    code         TEXT NOT NULL,
    name         TEXT NOT NULL DEFAULT '',
    symbol       TEXT NOT NULL DEFAULT '',
    abbreviation TEXT NOT NULL DEFAULT '',
    fraction     TEXT NOT NULL DEFAULT '',
    factor       TEXT NOT NULL -- unidades de esta moneda por 1 de la obra
);

CREATE TABLE cost_formula (
    kind       TEXT NOT NULL,
    part       TEXT NOT NULL CHECK (part IN ('nacional','extranjera')),
    expression TEXT NOT NULL,
    PRIMARY KEY (kind, part)
);

CREATE TABLE family (
    id         INTEGER PRIMARY KEY,
    parent_id  INTEGER REFERENCES family (id),
    name       TEXT NOT NULL,
    name_norm  TEXT NOT NULL,
    sort_index INTEGER NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX family_sibling_name ON family (IFNULL(parent_id, 0), name_norm);
-- El anterior es sobre una expresión: no sirve para buscar hijos por
-- `parent_id`, que es lo que hace la llave foránea al borrar una familia.
CREATE INDEX family_parent ON family (parent_id);

CREATE TABLE supplier (
    id        INTEGER PRIMARY KEY,
    name      TEXT NOT NULL,
    name_norm TEXT NOT NULL UNIQUE,
    rfc       TEXT NOT NULL DEFAULT '',
    contact   TEXT NOT NULL DEFAULT '',
    phone     TEXT NOT NULL DEFAULT '',
    email     TEXT NOT NULL DEFAULT '',
    city      TEXT NOT NULL DEFAULT '',
    notes     TEXT NOT NULL DEFAULT '',
    active    INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1))
);
"#;

/// Columnas que M1.2 agrega a `resource`. La obra las recibe con `ALTER TABLE` y
/// la biblioteca en su `CREATE TABLE`, con la misma definición. Las que deciden
/// un trigger o el índice parcial son `NOT NULL`: en SQLite una comparación con
/// NULL no activa un `RAISE` ni un `CHECK`.
pub(crate) const RESOURCE_COLUMNS: &[&str] = &[
    "uid TEXT NOT NULL DEFAULT ''",
    "code_norm TEXT NOT NULL DEFAULT ''",
    "legacy_dup INTEGER NOT NULL DEFAULT 0 CHECK (typeof(legacy_dup) = 'integer' AND legacy_dup IN (0, 1))",
    "user_code TEXT NOT NULL DEFAULT ''",
    "subkind TEXT",
    "is_compound INTEGER NOT NULL DEFAULT 0 CHECK (is_compound IN (0, 1))",
    "percent_base TEXT CHECK (percent_base IN ('mo','m','e','he'))",
    "family_id INTEGER REFERENCES family (id) ON DELETE RESTRICT",
    "supplier_id INTEGER REFERENCES supplier (id) ON DELETE RESTRICT",
    "cost_national TEXT",
    "cost_foreign TEXT",
    "cost_origin TEXT NOT NULL DEFAULT 'capturado' CHECK (cost_origin IN ('capturado','composicion'))",
    "formula_national TEXT NOT NULL DEFAULT ''",
    "formula_foreign TEXT NOT NULL DEFAULT ''",
    "index1 TEXT",
    "index2 TEXT",
    "index3 TEXT",
    "index4 TEXT",
    "index5 TEXT",
    "index6 TEXT",
    "weight_kg TEXT",
    "inegi_index TEXT NOT NULL DEFAULT ''",
    "specs TEXT NOT NULL DEFAULT ''",
    "status TEXT NOT NULL DEFAULT 'activo' CHECK (status IN ('activo','inactivo','homologado'))",
    "merged_into INTEGER REFERENCES resource (id) ON DELETE RESTRICT",
    "created TEXT",
    "updated TEXT",
];

/// `resource` completa, para la biblioteca. Las primeras columnas son las de la
/// migración 1 de la obra, sin `family` ni `cost` (sin uso desde el esquema 5).
pub(crate) fn create_resource_table() -> String {
    let base = [
        "id INTEGER PRIMARY KEY",
        "kind TEXT NOT NULL",
        "code TEXT NOT NULL DEFAULT ''",
        "description TEXT NOT NULL DEFAULT ''",
        "unit TEXT NOT NULL DEFAULT ''",
        "cost_date TEXT",
    ];
    let all: Vec<&str> = base.iter().chain(RESOURCE_COLUMNS).copied().collect();
    format!("CREATE TABLE resource (\n    {}\n);", all.join(",\n    "))
}

/// Tablas que hacen referencia a `resource`.
pub(crate) const TABLES_AFTER_RESOURCE: &str = r#"
CREATE TABLE resource_material (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    brand       TEXT NOT NULL DEFAULT '',
    country     TEXT NOT NULL DEFAULT '',
    origin      TEXT CHECK (origin IN ('nacional','extranjero'))
);
CREATE TABLE resource_labor (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    imss_class  TEXT NOT NULL DEFAULT ''
);
CREATE TABLE resource_equipment (
    resource_id       INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    ownership         TEXT CHECK (ownership IN ('propio','rentado','rentado_compra')),
    origin            TEXT CHECK (origin IN ('nacional','extranjero')),
    brand             TEXT NOT NULL DEFAULT '',
    model             TEXT NOT NULL DEFAULT '',
    plates            TEXT NOT NULL DEFAULT '',
    serial            TEXT NOT NULL DEFAULT '',
    country           TEXT NOT NULL DEFAULT '',
    capacity          TEXT NOT NULL DEFAULT '',
    useful_life_hours TEXT,
    hours_used        TEXT
);
CREATE TABLE resource_work (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    scope       TEXT NOT NULL DEFAULT ''
);

CREATE TABLE quote (
    id               INTEGER PRIMARY KEY,
    supplier_id      INTEGER NOT NULL REFERENCES supplier (id) ON DELETE RESTRICT,
    quote_date       TEXT NOT NULL,
    valid_until      TEXT,
    folio            TEXT NOT NULL DEFAULT '',
    currency_role    TEXT NOT NULL CHECK (currency_role IN ('nacional','extranjera')),
    default_tax_mode TEXT NOT NULL CHECK (default_tax_mode IN ('sin_iva','con_iva')),
    default_tax_rate TEXT,
    status           TEXT NOT NULL DEFAULT 'vigente' CHECK (status IN ('vigente','anulada')),
    notes            TEXT NOT NULL DEFAULT ''
);
CREATE TABLE quote_line (
    id                   INTEGER PRIMARY KEY,
    quote_id             INTEGER NOT NULL REFERENCES quote (id) ON DELETE RESTRICT,
    resource_id          INTEGER NOT NULL REFERENCES resource (id) ON DELETE RESTRICT,
    sort_index           INTEGER NOT NULL,
    supplier_description TEXT NOT NULL DEFAULT '',
    quoted_unit          TEXT NOT NULL,
    original_price       TEXT NOT NULL,
    tax_mode             TEXT NOT NULL CHECK (tax_mode IN ('sin_iva','con_iva')),
    tax_rate             TEXT,
    unit_factor          TEXT NOT NULL DEFAULT '1',
    net_price            TEXT,
    comparable_price     TEXT
);
CREATE INDEX quote_line_resource ON quote_line (resource_id);

CREATE TABLE price_record (
    id INTEGER PRIMARY KEY,
    -- CASCADE solo alcanza al registro inicial: los triggers impiden borrar un
    -- recurso con más historial y un registro de un recurso que existe.
    resource_id INTEGER NOT NULL REFERENCES resource (id) ON DELETE CASCADE,
    cost_national TEXT, cost_foreign TEXT, price_date TEXT NOT NULL,
    prev_cost_national TEXT, prev_cost_foreign TEXT, prev_price_date TEXT,
    currency_obra TEXT NOT NULL, currency_national TEXT NOT NULL, currency_foreign TEXT,
    factor_national TEXT NOT NULL, factor_foreign TEXT,
    formula_national TEXT NOT NULL DEFAULT '',
    formula_national_source TEXT NOT NULL CHECK (formula_national_source IN ('general','particular','ninguna')),
    formula_foreign TEXT NOT NULL DEFAULT '',
    formula_foreign_source TEXT NOT NULL CHECK (formula_foreign_source IN ('general','particular','ninguna')),
    index1 TEXT, index2 TEXT, index3 TEXT, index4 TEXT, index5 TEXT, index6 TEXT,
    rounding_strategy TEXT NOT NULL,
    calc_version INTEGER NOT NULL,
    base_cost TEXT NOT NULL,
    final_cost TEXT,
    final_error TEXT,
    recorded_at TEXT NOT NULL,
    origin TEXT NOT NULL CHECK (origin IN
      ('alta','captura','cotizacion','biblioteca','pegado','edicion_masiva','migracion','correccion','deshacer')),
    quote_line_id INTEGER REFERENCES quote_line (id) ON DELETE RESTRICT,
    note TEXT NOT NULL DEFAULT '',
    CHECK ((final_cost IS NULL) <> (final_error IS NULL))
);
CREATE INDEX price_record_resource ON price_record (resource_id, recorded_at);

CREATE TABLE merge_record (
    id          INTEGER PRIMARY KEY,
    target_id   INTEGER NOT NULL REFERENCES resource (id) ON DELETE RESTRICT,
    merged_at   TEXT NOT NULL,
    reverted_at TEXT,
    note        TEXT NOT NULL DEFAULT ''
);
CREATE TABLE merge_source (
    merge_id    INTEGER NOT NULL REFERENCES merge_record (id) ON DELETE RESTRICT,
    source_id   INTEGER NOT NULL REFERENCES resource (id) ON DELETE RESTRICT,
    prev_status TEXT NOT NULL CHECK (prev_status IN ('activo','inactivo')),
    moved_uses  TEXT NOT NULL DEFAULT '[]',
    PRIMARY KEY (merge_id, source_id)
);

CREATE TABLE resource_field (
    id         INTEGER PRIMARY KEY,
    sort_index INTEGER NOT NULL,
    scope      TEXT NOT NULL,
    name       TEXT NOT NULL,
    kind       TEXT NOT NULL CHECK (kind IN ('texto','numero','fecha','sino','formula')),
    decimals   INTEGER NOT NULL DEFAULT 0,
    expression TEXT NOT NULL DEFAULT ''
);
CREATE TABLE resource_value (
    resource_id INTEGER NOT NULL REFERENCES resource (id) ON DELETE CASCADE,
    field_id    INTEGER NOT NULL REFERENCES resource_field (id) ON DELETE CASCADE,
    value       TEXT NOT NULL,
    PRIMARY KEY (resource_id, field_id)
);

CREATE TABLE attachment (
    id INTEGER PRIMARY KEY,
    -- dueño: exactamente uno, con llave foránea real; nunca se borra en cascada
    resource_id INTEGER REFERENCES resource (id) ON DELETE RESTRICT,
    supplier_id INTEGER REFERENCES supplier (id) ON DELETE RESTRICT,
    quote_id    INTEGER REFERENCES quote (id) ON DELETE RESTRICT,
    file_name TEXT NOT NULL,
    media_type TEXT NOT NULL,
    size_bytes INTEGER NOT NULL CHECK (size_bytes BETWEEN 0 AND 26214400),
    hash_algorithm TEXT NOT NULL,
    hash TEXT NOT NULL,
    added TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    CHECK ((resource_id IS NOT NULL) + (supplier_id IS NOT NULL) + (quote_id IS NOT NULL) = 1)
);
CREATE INDEX attachment_resource ON attachment (resource_id) WHERE resource_id IS NOT NULL;
CREATE INDEX attachment_supplier ON attachment (supplier_id) WHERE supplier_id IS NOT NULL;
CREATE INDEX attachment_quote ON attachment (quote_id) WHERE quote_id IS NOT NULL;
CREATE TABLE attachment_blob (
    attachment_id INTEGER PRIMARY KEY REFERENCES attachment (id) ON DELETE CASCADE,
    data          BLOB NOT NULL
);
"#;

/// Liga con la biblioteca: solo en la obra.
pub(crate) const ORIGIN_TABLE: &str = r#"
CREATE TABLE resource_origin (
    resource_id          INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    library_file_uid     TEXT NOT NULL,
    origin_uid           TEXT NOT NULL,
    library_name         TEXT NOT NULL DEFAULT '',
    copied_at            TEXT NOT NULL,
    copied_cost_national TEXT,
    copied_cost_foreign  TEXT,
    copied_price_date    TEXT
);
"#;

/// Índices que se crean después del paso de datos.
pub(crate) const RESOURCE_INDEXES: &str = r#"
CREATE UNIQUE INDEX resource_uid ON resource (uid);
CREATE UNIQUE INDEX resource_kind_code_unique ON resource (kind, code_norm) WHERE legacy_dup = 0;
CREATE INDEX resource_kind_code_norm ON resource (kind, code_norm);
CREATE INDEX resource_family ON resource (family_id);
CREATE INDEX resource_status_kind ON resource (status, kind);

-- Una por llave foránea sin índice propio: al borrar una fila, SQLite busca
-- quién la referencia, y sin ellos recorre la tabla entera cada vez.
CREATE INDEX resource_merged_into ON resource (merged_into) WHERE merged_into IS NOT NULL;
CREATE INDEX resource_supplier ON resource (supplier_id) WHERE supplier_id IS NOT NULL;
CREATE INDEX resource_value_field ON resource_value (field_id);
CREATE INDEX quote_supplier ON quote (supplier_id);
CREATE INDEX quote_line_quote ON quote_line (quote_id);
CREATE INDEX price_record_quote_line ON price_record (quote_line_id) WHERE quote_line_id IS NOT NULL;
CREATE INDEX merge_record_target ON merge_record (target_id);
CREATE INDEX merge_source_source ON merge_source (source_id);
"#;

/// Lo que cambia en el catálogo v2: la fecha propia del recurso, el propietario del
/// equipo y un historial que admite «sin precio». SQLite no cambia un `NOT NULL` ni
/// un `CHECK`: la tabla del historial se crea de nuevo y se copia entera.
pub(crate) mod v2 {
    pub(crate) const COLUMNS: &str = "
ALTER TABLE resource ADD COLUMN resource_date TEXT;
ALTER TABLE resource_equipment ADD COLUMN owner TEXT NOT NULL DEFAULT '';
";

    pub(crate) const PRICE_RECORD: &str = r#"
ALTER TABLE price_record RENAME TO price_record_v1;
CREATE TABLE price_record (
    id INTEGER PRIMARY KEY,
    -- CASCADE: los triggers impiden borrar un recurso que ha cambiado de precio y
    -- un registro de un recurso que existe.
    resource_id INTEGER NOT NULL REFERENCES resource (id) ON DELETE CASCADE,
    -- Sin costos, sin fecha y sin resultados: el recurso se quedó sin precio.
    cost_national TEXT, cost_foreign TEXT, price_date TEXT,
    prev_cost_national TEXT, prev_cost_foreign TEXT, prev_price_date TEXT,
    currency_obra TEXT NOT NULL, currency_national TEXT NOT NULL, currency_foreign TEXT,
    factor_national TEXT NOT NULL, factor_foreign TEXT,
    formula_national TEXT NOT NULL DEFAULT '',
    formula_national_source TEXT NOT NULL CHECK (formula_national_source IN ('general','particular','ninguna')),
    formula_foreign TEXT NOT NULL DEFAULT '',
    formula_foreign_source TEXT NOT NULL CHECK (formula_foreign_source IN ('general','particular','ninguna')),
    index1 TEXT, index2 TEXT, index3 TEXT, index4 TEXT, index5 TEXT, index6 TEXT,
    rounding_strategy TEXT NOT NULL,
    calc_version INTEGER NOT NULL,
    base_cost TEXT,
    final_cost TEXT,
    final_error TEXT,
    recorded_at TEXT NOT NULL,
    origin TEXT NOT NULL CHECK (origin IN
      ('alta','captura','cotizacion','biblioteca','pegado','edicion_masiva','migracion','correccion','deshacer',
       'eliminacion')),
    quote_line_id INTEGER REFERENCES quote_line (id) ON DELETE RESTRICT,
    note TEXT NOT NULL DEFAULT '',
    CHECK ((price_date IS NULL) = (cost_national IS NULL AND cost_foreign IS NULL)),
    CHECK ((price_date IS NULL) = (base_cost IS NULL)),
    CHECK ((final_cost IS NOT NULL) + (final_error IS NOT NULL) = (price_date IS NOT NULL)),
    CHECK (CASE WHEN price_date IS NULL THEN origin IN ('eliminacion','deshacer','correccion')
                                             AND quote_line_id IS NULL
                ELSE origin <> 'eliminacion' END)
);
INSERT INTO price_record (id, resource_id, cost_national, cost_foreign, price_date,
       prev_cost_national, prev_cost_foreign, prev_price_date,
       currency_obra, currency_national, currency_foreign, factor_national, factor_foreign,
       formula_national, formula_national_source, formula_foreign, formula_foreign_source,
       index1, index2, index3, index4, index5, index6, rounding_strategy, calc_version,
       base_cost, final_cost, final_error, recorded_at, origin, quote_line_id, note)
SELECT id, resource_id, cost_national, cost_foreign, price_date,
       prev_cost_national, prev_cost_foreign, prev_price_date,
       currency_obra, currency_national, currency_foreign, factor_national, factor_foreign,
       formula_national, formula_national_source, formula_foreign, formula_foreign_source,
       index1, index2, index3, index4, index5, index6, rounding_strategy, calc_version,
       base_cost, final_cost, final_error, recorded_at, origin, quote_line_id, note
  FROM price_record_v1 ORDER BY id;
DROP TABLE price_record_v1;
CREATE INDEX price_record_resource ON price_record (resource_id, recorded_at);
CREATE INDEX price_record_quote_line ON price_record (quote_line_id) WHERE quote_line_id IS NOT NULL;
"#;

    /// Triggers que sustituyen al del mismo nombre del v1. Lo que protege el
    /// historial es haber tenido más de un precio (RN‑44). Compara los costos como
    /// `REAL`, que no distingue todos sus decimales: lo corrige [`super::v3`].
    pub(super) const TRIGGERS: &[&str] = &["CREATE TRIGGER resource_protect_delete BEFORE DELETE ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: code_norm no corresponde a la clave')
     WHERE neodapus_norm(OLD.code) IS NOT OLD.code_norm;
    SELECT RAISE(ABORT, 'neodapus: recurso homologado; no se elimina')
     WHERE OLD.status = 'homologado';
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene historial de precios; se desactiva')
     WHERE (SELECT count(*) FROM (
            SELECT DISTINCT CAST(cost_national AS REAL), CAST(cost_foreign AS REAL), price_date
              FROM price_record WHERE resource_id = OLD.id AND price_date IS NOT NULL)) > 1;
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene renglones de cotización; se desactiva')
     WHERE EXISTS (SELECT 1 FROM quote_line WHERE resource_id = OLD.id);
    SELECT RAISE(ABORT, 'neodapus: el recurso aparece en una homologación; se desactiva')
     WHERE EXISTS (SELECT 1 FROM merge_record WHERE target_id = OLD.id)
        OR EXISTS (SELECT 1 FROM merge_source WHERE source_id = OLD.id)
        OR EXISTS (SELECT 1 FROM resource WHERE merged_into = OLD.id);
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene documentos adjuntos; se desactiva')
     WHERE EXISTS (SELECT 1 FROM attachment WHERE resource_id = OLD.id);
END"];
}

/// Lo que cambia en el catálogo v3: la protección del historial compara los costos
/// con todos sus decimales (D‑097). El v2 los pasaba a `REAL`, que distingue unas 16
/// cifras: dos precios que solo diferían en la 17.ª le parecían el mismo.
pub(crate) mod v3 {
    /// El único trigger del catálogo que cambia.
    pub(crate) const PROTECT_DELETE: &str = "resource_protect_delete";

    /// Forma única, en SQL y sin pasar por punto flotante, de un decimal guardado como
    /// texto (`-123.45`): si es negativo y sus cifras sin ceros sobrantes. Dos textos
    /// dan lo mismo si y solo si son el mismo número: «10», «10.0», «010» y «10.00» dan
    /// «10»; «-0» y «0.00», nada; sin costo (NULL), NULL. Solo usa funciones propias de
    /// SQLite, así que no depende de lo que registre cada conexión.
    pub(crate) fn exact(column: &str) -> String {
        format!(
            "substr({column}, 1, 1) = '-' AND ltrim({column}, '-0.') <> '',
                   ltrim(CASE WHEN instr({column}, '.') THEN rtrim(rtrim({column}, '0'), '.') ELSE {column} END, '-0')"
        )
    }

    /// `resource_protect_delete`. Lo que protege el historial es haber tenido más de un
    /// precio (RN‑44): cuentan los dos costos y la fecha, como en
    /// `PriceHistory::has_several_prices`.
    pub(crate) fn protect_delete() -> String {
        let (national, foreign) = (exact("cost_national"), exact("cost_foreign"));
        format!(
            "CREATE TRIGGER {PROTECT_DELETE} BEFORE DELETE ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: code_norm no corresponde a la clave')
     WHERE neodapus_norm(OLD.code) IS NOT OLD.code_norm;
    SELECT RAISE(ABORT, 'neodapus: recurso homologado; no se elimina')
     WHERE OLD.status = 'homologado';
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene historial de precios; se desactiva')
     WHERE (SELECT count(*) FROM (
            SELECT DISTINCT
                   {national},
                   {foreign},
                   price_date
              FROM price_record WHERE resource_id = OLD.id AND price_date IS NOT NULL)) > 1;
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene renglones de cotización; se desactiva')
     WHERE EXISTS (SELECT 1 FROM quote_line WHERE resource_id = OLD.id);
    SELECT RAISE(ABORT, 'neodapus: el recurso aparece en una homologación; se desactiva')
     WHERE EXISTS (SELECT 1 FROM merge_record WHERE target_id = OLD.id)
        OR EXISTS (SELECT 1 FROM merge_source WHERE source_id = OLD.id)
        OR EXISTS (SELECT 1 FROM resource WHERE merged_into = OLD.id);
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene documentos adjuntos; se desactiva')
     WHERE EXISTS (SELECT 1 FROM attachment WHERE resource_id = OLD.id);
END"
        )
    }
}

/// Lo que cambia en el catálogo v4 (M1.2.8): cada campo personalizado lleva su descripción,
/// su comentario, la longitud de un texto, y el formato y la moneda de un número. Las
/// columnas no rechazan un valor inválido: lo dice el programa, para poder abrir el archivo.
pub(crate) mod v4 {
    pub(crate) const COLUMNS: [&str; 5] = [
        "ALTER TABLE resource_field ADD COLUMN description TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE resource_field ADD COLUMN comment TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE resource_field ADD COLUMN max_length INTEGER",
        "ALTER TABLE resource_field ADD COLUMN format TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE resource_field ADD COLUMN currency TEXT NOT NULL DEFAULT ''",
    ];
}

/// Triggers escritos a mano del catálogo v1 (§8.4.4 y §8.4.5). No se modifican: un
/// cambio va en la versión que siga.
const TRIGGERS: &[&str] = &[
    // --- Clave única por naturaleza.
    "CREATE TRIGGER resource_key_insert BEFORE INSERT ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: code_norm no corresponde a la clave')
     WHERE NEW.code_norm IS NOT neodapus_norm(NEW.code);
    SELECT RAISE(ABORT, 'neodapus: un recurso nuevo no entra como repetición heredada')
     WHERE NEW.legacy_dup IS NOT 0;
    SELECT RAISE(ABORT, 'neodapus: uid inválido')
     WHERE length(NEW.uid) IS NOT 36;
END",
    "CREATE TRIGGER resource_key_update BEFORE UPDATE ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: code_norm no corresponde a la clave')
     WHERE NEW.code_norm IS NOT neodapus_norm(NEW.code);
    SELECT RAISE(ABORT, 'neodapus: el uid no cambia')
     WHERE NEW.uid IS NOT OLD.uid;
    SELECT RAISE(ABORT, 'neodapus: la marca de repetición heredada no se pone')
     WHERE NEW.legacy_dup IS NULL OR NEW.legacy_dup NOT IN (0, 1)
        OR (OLD.legacy_dup = 0 AND NEW.legacy_dup IS NOT 0);
    SELECT RAISE(ABORT, 'neodapus: un recurso que cambia de clave o de naturaleza deja de ser heredado')
     WHERE NEW.legacy_dup = 1 AND (NEW.kind IS NOT OLD.kind OR NEW.code_norm IS NOT OLD.code_norm);
    SELECT RAISE(ABORT, 'neodapus: una repetición heredada necesita el ancla de su grupo')
     WHERE NEW.legacy_dup = 1 AND NOT EXISTS (
           SELECT 1 FROM resource a
            WHERE a.kind = NEW.kind AND a.code_norm = NEW.code_norm
              AND a.legacy_dup = 0 AND a.id <> NEW.id);
END",
    "CREATE TRIGGER resource_anchor_after_delete AFTER DELETE ON resource
WHEN OLD.legacy_dup = 0
BEGIN
    UPDATE resource SET legacy_dup = 0
     WHERE id = (SELECT min(id) FROM resource
                  WHERE kind = OLD.kind AND code_norm = OLD.code_norm AND legacy_dup = 1);
END",
    "CREATE TRIGGER resource_anchor_after_update AFTER UPDATE OF kind, code_norm ON resource
WHEN OLD.legacy_dup = 0 AND (NEW.kind IS NOT OLD.kind OR NEW.code_norm IS NOT OLD.code_norm)
BEGIN
    UPDATE resource SET legacy_dup = 0
     WHERE id = (SELECT min(id) FROM resource
                  WHERE kind = OLD.kind AND code_norm = OLD.code_norm AND legacy_dup = 1);
END",
    // --- Eliminación e historia.
    "CREATE TRIGGER resource_protect_delete BEFORE DELETE ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: code_norm no corresponde a la clave')
     WHERE neodapus_norm(OLD.code) IS NOT OLD.code_norm;
    SELECT RAISE(ABORT, 'neodapus: recurso homologado; no se elimina')
     WHERE OLD.status = 'homologado';
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene historial de precios; se desactiva')
     WHERE (SELECT count(*) FROM price_record WHERE resource_id = OLD.id) > 1
        OR EXISTS (SELECT 1 FROM price_record
                    WHERE resource_id = OLD.id AND origin NOT IN ('alta','migracion'));
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene renglones de cotización; se desactiva')
     WHERE EXISTS (SELECT 1 FROM quote_line WHERE resource_id = OLD.id);
    SELECT RAISE(ABORT, 'neodapus: el recurso aparece en una homologación; se desactiva')
     WHERE EXISTS (SELECT 1 FROM merge_record WHERE target_id = OLD.id)
        OR EXISTS (SELECT 1 FROM merge_source WHERE source_id = OLD.id)
        OR EXISTS (SELECT 1 FROM resource WHERE merged_into = OLD.id);
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene documentos adjuntos; se desactiva')
     WHERE EXISTS (SELECT 1 FROM attachment WHERE resource_id = OLD.id);
END",
    "CREATE TRIGGER price_record_no_update
BEFORE UPDATE OF id, resource_id, cost_national, cost_foreign, price_date,
       prev_cost_national, prev_cost_foreign, prev_price_date,
       currency_obra, currency_national, currency_foreign, factor_national, factor_foreign,
       formula_national, formula_national_source, formula_foreign, formula_foreign_source,
       index1, index2, index3, index4, index5, index6, rounding_strategy, calc_version,
       base_cost, final_cost, final_error, recorded_at, origin, quote_line_id
ON price_record
BEGIN SELECT RAISE(ABORT, 'neodapus: el historial de precios no se modifica'); END",
    "CREATE TRIGGER price_record_no_delete BEFORE DELETE ON price_record
WHEN EXISTS (SELECT 1 FROM resource WHERE id = OLD.resource_id)
BEGIN SELECT RAISE(ABORT, 'neodapus: el historial de precios no se borra'); END",
    "CREATE TRIGGER merge_record_no_delete BEFORE DELETE ON merge_record
BEGIN SELECT RAISE(ABORT, 'neodapus: los registros de homologación no se borran'); END",
    "CREATE TRIGGER merge_source_no_delete BEFORE DELETE ON merge_source
BEGIN SELECT RAISE(ABORT, 'neodapus: los registros de homologación no se borran'); END",
    "CREATE TRIGGER merge_record_update BEFORE UPDATE OF id, target_id, merged_at, reverted_at ON merge_record
WHEN NEW.id IS NOT OLD.id OR NEW.target_id IS NOT OLD.target_id OR NEW.merged_at IS NOT OLD.merged_at
  OR OLD.reverted_at IS NOT NULL OR NEW.reverted_at IS NULL
BEGIN SELECT RAISE(ABORT, 'neodapus: de una homologación solo se registra su reversión'); END",
    "CREATE TRIGGER merge_source_no_update BEFORE UPDATE ON merge_source
BEGIN SELECT RAISE(ABORT, 'neodapus: los registros de homologación no se modifican'); END",
    // --- Adjuntos.
    "CREATE TRIGGER attachment_owner_fixed BEFORE UPDATE OF resource_id, supplier_id, quote_id ON attachment
BEGIN SELECT RAISE(ABORT, 'neodapus: un adjunto no cambia de dueño'); END",
    "CREATE TRIGGER attachment_blob_no_delete BEFORE DELETE ON attachment_blob
WHEN EXISTS (SELECT 1 FROM attachment WHERE id = OLD.attachment_id)
BEGIN SELECT RAISE(ABORT, 'neodapus: los bytes de un adjunto solo se borran con él'); END",
    "CREATE TRIGGER attachment_blob_no_update BEFORE UPDATE ON attachment_blob
BEGIN SELECT RAISE(ABORT, 'neodapus: los bytes de un adjunto no se reemplazan'); END",
    // --- Colisiones en `resource` (las demás tablas se generan abajo).
    "CREATE TRIGGER resource_no_collision_insert BEFORE INSERT ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: el recurso choca con uno existente; no se reemplaza')
     WHERE EXISTS (SELECT 1 FROM resource WHERE id = NEW.id)
        OR EXISTS (SELECT 1 FROM resource WHERE uid = NEW.uid)
        OR EXISTS (SELECT 1 FROM resource
                    WHERE kind = NEW.kind AND code_norm = NEW.code_norm AND legacy_dup = 0);
END",
    "CREATE TRIGGER resource_no_collision_update BEFORE UPDATE ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: el id de un recurso no cambia')
     WHERE NEW.id IS NOT OLD.id;
    SELECT RAISE(ABORT, 'neodapus: el recurso choca con uno existente; no se reemplaza')
     WHERE EXISTS (SELECT 1 FROM resource WHERE uid = NEW.uid AND id <> OLD.id)
        OR (NEW.legacy_dup = 0 AND EXISTS (
            SELECT 1 FROM resource
             WHERE kind = NEW.kind AND code_norm = NEW.code_norm
               AND legacy_dup = 0 AND id <> OLD.id));
END",
];

/// Tabla del catálogo y cómo se protege.
pub(crate) struct CatalogTable {
    pub name: &'static str,
    /// Condiciones «hay una fila igual» de la llave primaria y de cada índice
    /// único, comparando con `NEW`. La primera es la llave primaria.
    unique: &'static [&'static str],
    /// Genera el trigger de colisión para `UPDATE` (las que no lo generan ya
    /// tienen uno que no deja cambiar su llave).
    on_update: bool,
}

impl CatalogTable {
    /// Protegida contra `REPLACE` y `ON CONFLICT`. Las demás son datos puramente
    /// dependientes, donde sustituir una fila equivale a actualizarla.
    #[cfg(test)]
    pub(crate) fn is_protected(&self) -> bool {
        self.name == "resource" || !self.unique.is_empty()
    }
}

const fn dependent(name: &'static str) -> CatalogTable {
    CatalogTable { name, unique: &[], on_update: false }
}
const fn protected(name: &'static str, unique: &'static [&'static str], on_update: bool) -> CatalogTable {
    CatalogTable { name, unique, on_update }
}

/// Todas las tablas del catálogo, en un orden en que se pueden vaciar sin violar
/// llaves foráneas (`resource.merged_into` se limpia antes).
pub(crate) const CATALOG_TABLES: &[CatalogTable] = &[
    protected("attachment_blob", &["attachment_id = NEW.attachment_id"], false),
    protected("attachment", &["id = NEW.id"], true),
    protected("price_record", &["id = NEW.id"], false),
    protected("quote_line", &["id = NEW.id"], true),
    protected("quote", &["id = NEW.id"], true),
    protected("merge_source", &["merge_id = NEW.merge_id AND source_id = NEW.source_id"], false),
    protected("merge_record", &["id = NEW.id"], false),
    dependent("resource_value"),
    protected("resource_field", &["id = NEW.id"], true),
    dependent("resource_material"),
    dependent("resource_labor"),
    dependent("resource_equipment"),
    dependent("resource_work"),
    dependent("resource_origin"),
    protected("resource", &[], false),
    protected(
        "family",
        &["id = NEW.id", "IFNULL(parent_id, 0) = IFNULL(NEW.parent_id, 0) AND name_norm = NEW.name_norm"],
        true,
    ),
    protected("supplier", &["id = NEW.id", "name_norm = NEW.name_norm"], true),
    dependent("cost_formula"),
    dependent("currency"),
];

/// Tablas del catálogo que existen en ese tipo de archivo.
pub(crate) fn tables_of(kind: FileKind) -> impl Iterator<Item = &'static CatalogTable> {
    CATALOG_TABLES.iter().filter(move |t| kind == FileKind::Project || t.name != "resource_origin")
}

/// Nombre de un trigger por su SQL.
fn trigger_name(sql: &str) -> Option<&str> {
    sql.split_whitespace().nth(2)
}

/// Todos los triggers del catálogo vigente (v3) para un tipo de archivo.
pub(crate) fn triggers(kind: FileKind) -> Vec<String> {
    let newest = |t: String| if trigger_name(&t) == Some(v3::PROTECT_DELETE) { v3::protect_delete() } else { t };
    triggers_v2(kind).into_iter().map(newest).collect()
}

/// Los del catálogo v2, para la migración que lo creó.
pub(crate) fn triggers_v2(kind: FileKind) -> Vec<String> {
    let newer = |old: &String| v2::TRIGGERS.iter().find(|t| trigger_name(t) == trigger_name(old));
    triggers_v1(kind).into_iter().map(|t| newer(&t).map_or(t, |n| n.to_string())).collect()
}

/// Los del catálogo v1: los escritos a mano, las guardias de conexión y los que
/// impiden sustituir una fila.
pub(crate) fn triggers_v1(kind: FileKind) -> Vec<String> {
    let mut out: Vec<String> = TRIGGERS.iter().map(|t| t.to_string()).collect();
    for t in tables_of(kind) {
        let name = t.name;
        // Guardias: sin `neodapus_norm` la sentencia no se puede preparar. En
        // `resource` la función ya la llaman sus propios triggers.
        if name != "resource" {
            for op in ["insert", "update", "delete"] {
                out.push(format!(
                    "CREATE TRIGGER {name}_guard_{op} BEFORE {} ON {name}\nBEGIN SELECT neodapus_norm(''); END",
                    op.to_uppercase()
                ));
            }
        }
        if t.unique.is_empty() {
            continue;
        }
        let raise = format!(
            "BEGIN SELECT RAISE(ABORT, 'neodapus: la fila de {name} choca con una existente; no se reemplaza'); END"
        );
        let exists: Vec<String> = t.unique.iter().map(|c| format!("EXISTS (SELECT 1 FROM {name} WHERE {c})")).collect();
        out.push(format!(
            "CREATE TRIGGER {name}_no_collision_insert BEFORE INSERT ON {name}\nWHEN {}\n{raise}",
            exists.join("\n  OR ")
        ));
        if t.on_update {
            let others: String = t.unique[1..]
                .iter()
                .map(|c| format!("\n  OR EXISTS (SELECT 1 FROM {name} WHERE {c} AND id <> OLD.id)"))
                .collect();
            out.push(format!(
                "CREATE TRIGGER {name}_no_collision_update BEFORE UPDATE ON {name}\nWHEN NEW.id IS NOT OLD.id{others}\n{raise}"
            ));
        }
    }
    out
}

/// Crea todos los triggers del catálogo.
pub(crate) fn create_triggers(conn: &Connection, kind: FileKind) -> rusqlite::Result<()> {
    triggers(kind).iter().try_for_each(|t| conn.execute_batch(t))
}

/// Quita todos los triggers del archivo. Solo lo usa la escritura completa, que
/// sustituye el contenido entero del archivo y los vuelve a crear antes de
/// confirmar, igual que la migración.
pub(crate) fn drop_triggers(conn: &Connection) -> rusqlite::Result<()> {
    let names: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'trigger'")?
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    for n in names {
        conn.execute_batch(&format!("DROP TRIGGER \"{}\"", n.replace('"', "\"\"")))?;
    }
    Ok(())
}

/// Objeto del esquema: tipo, nombre, tabla y SQL.
type SchemaObject = (String, String, String, Option<String>);

/// Tablas e índices del catálogo y **todos** los triggers del archivo.
fn schema_objects(conn: &Connection, kind: FileKind) -> rusqlite::Result<Vec<SchemaObject>> {
    let mut stmt = conn.prepare("SELECT type, name, tbl_name, sql FROM sqlite_master ORDER BY type, name")?;
    let all: Vec<SchemaObject> =
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<Result<_, _>>()?;
    Ok(all
        .into_iter()
        .filter(|(ty, _, table, _)| ty == "trigger" || tables_of(kind).any(|t| t.name.eq_ignore_ascii_case(table)))
        .collect())
}

/// Edición del catálogo: la que dejan las migraciones 5 (obra) y 1 (biblioteca), la
/// de la 6 y la 2, la de la 7 y la 3, y la vigente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edition {
    V1,
    V2,
    V3,
    Current,
}

/// El esquema exacto que debe tener un archivo: se obtiene aplicando las migraciones
/// a una base de datos vacía.
fn expected(kind: FileKind, edition: Edition) -> Result<&'static [SchemaObject], StoreFailure> {
    static CELLS: [OnceLock<Vec<SchemaObject>>; 8] = [const { OnceLock::new() }; 8];
    let cell = &CELLS[usize::from(kind == FileKind::Library) + 2 * edition as usize];
    let version = match edition {
        Edition::V1 => crate::migrations::catalog_since(kind),
        Edition::V2 => crate::migrations::catalog_since(kind) + 1,
        Edition::V3 => crate::migrations::catalog_since(kind) + 2,
        Edition::Current => crate::migrations::latest_version(kind),
    };
    if let Some(v) = cell.get() {
        return Ok(v);
    }
    let mut conn = crate::connection::open_in_memory()?;
    let tx = conn.transaction().map_err(fail("esquema"))?;
    crate::migrations::migrate_to(&tx, kind, version, &mut Default::default())?;
    let v = schema_objects(&tx, kind).map_err(fail("esquema"))?;
    Ok(cell.get_or_init(|| v))
}

pub(crate) fn damaged(detail: &str) -> StoreFailure {
    tracing::warn!("catálogo rechazado al abrir: {detail}");
    StoreFailure(format!(
        "el archivo está dañado: el catálogo fue modificado fuera de NEODAPUS ({detail}). Abra un respaldo"
    ))
}

/// §8.4.7, punto 2: tablas, índices y triggers son exactamente los esperados.
pub(crate) fn verify_schema(conn: &Connection, kind: FileKind) -> Result<(), StoreFailure> {
    verify_edition(conn, kind, Edition::Current)
}

pub(crate) fn verify_edition(conn: &Connection, kind: FileKind, edition: Edition) -> Result<(), StoreFailure> {
    let expected = expected(kind, edition)?;
    let actual = schema_objects(conn, kind).map_err(fail("lectura del esquema"))?;
    for e in expected {
        match actual.iter().find(|a| (&a.0, &a.1) == (&e.0, &e.1)) {
            None => return Err(damaged(&format!("falta {} «{}»", spanish(&e.0), e.1))),
            Some(a) if a != e => return Err(damaged(&format!("{} «{}» no es el del programa", spanish(&e.0), e.1))),
            _ => {}
        }
    }
    // Un trigger ajeno podría cambiar datos sin que el programa lo sepa.
    if let Some(a) = actual.iter().find(|a| a.0 == "trigger" && !expected.iter().any(|e| e.1 == a.1)) {
        return Err(damaged(&format!("tiene un trigger ajeno «{}»", a.1)));
    }
    Ok(())
}

fn spanish(ty: &str) -> &'static str {
    match ty {
        "table" => "la tabla",
        "index" => "el índice",
        "trigger" => "el trigger",
        _ => "el objeto",
    }
}

/// Un documento está en la lista y en el archivo no hay contenido.
pub(crate) const NO_CONTENT: &str = "El archivo está dañado: hay un documento sin su contenido. Abra un respaldo";

/// §8.4.7, punto 3: datos que solo pueden venir de una modificación externa.
pub(crate) fn verify_data(conn: &Connection) -> Result<(), StoreFailure> {
    const CHECKS: &[(&str, &str)] = &[
        (
            "hay claves cuya forma normalizada no corresponde",
            "SELECT count(*) FROM resource WHERE code_norm IS NOT neodapus_norm(code)",
        ),
        (
            "hay marcas de repetición heredada inválidas",
            "SELECT count(*) FROM resource WHERE typeof(legacy_dup) <> 'integer' OR legacy_dup NOT IN (0, 1)",
        ),
        (
            "hay una repetición heredada sin su ancla",
            "SELECT count(*) FROM resource r WHERE legacy_dup = 1 AND NOT EXISTS (
                SELECT 1 FROM resource a WHERE a.kind = r.kind AND a.code_norm = r.code_norm AND a.legacy_dup = 0)",
        ),
        ("quedó una clave temporal de un guardado", TEMP_CODES),
        ("hay un recurso sin uid válido", "SELECT count(*) FROM resource WHERE length(uid) IS NOT 36"),
        ("hay un uid repetido", "SELECT count(*) - count(DISTINCT uid) FROM resource"),
        (
            "hay un adjunto sin un solo dueño",
            "SELECT count(*) FROM attachment
              WHERE (resource_id IS NOT NULL) + (supplier_id IS NOT NULL) + (quote_id IS NOT NULL) <> 1",
        ),
    ];
    for (what, sql) in CHECKS {
        let n: i64 = conn.query_row(sql, [], |r| r.get(0)).map_err(fail("revisión del catálogo"))?;
        if n != 0 {
            return Err(damaged(what));
        }
    }
    // Un documento de otro tamaño no impide abrir: lo dice el programa (M1.2.8, 18B). Uno
    // sin contenido sí, sin repararlo y sin decir quién lo quitó.
    let empty = "SELECT count(*) FROM attachment a WHERE NOT EXISTS (
                    SELECT 1 FROM attachment_blob b WHERE b.attachment_id = a.id)";
    if conn.query_row(empty, [], |r| r.get::<_, i64>(0)).map_err(fail("revisión de los documentos"))? != 0 {
        return Err(StoreFailure(NO_CONTENT.into()));
    }
    Ok(())
}

/// Claves temporales que quedan en el archivo (§8.4.6, paso 6).
pub(crate) const TEMP_CODES: &str = "SELECT count(*) FROM resource WHERE substr(code, 1, 1) = char(57344)";
