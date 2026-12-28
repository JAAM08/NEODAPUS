//! Guardar y abrir una obra completa: ida y vuelta, archivos ajenos o futuros y datos dañados.

use crate::APPLICATION_ID;
use crate::SqliteStore;
use crate::testkit::tamper;
use chrono::NaiveDate;
use neodapus_app::ProjectStore;
use neodapus_app::demo::demo_document;
use neodapus_domain::NodeField;
use rusqlite::Connection;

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
    let ty: String = conn.query_row("SELECT DISTINCT typeof(unit_price) FROM budget_node", [], |r| r.get(0)).unwrap();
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
