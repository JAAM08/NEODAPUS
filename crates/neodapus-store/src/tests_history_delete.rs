//! La protección del historial contra un `DELETE` directo compara los precios con
//! todos sus decimales, igual que el dominio (RN‑44, D‑097): en archivos nuevos, en
//! los que ya existían y por cada forma de llegar al archivo.

use std::path::{Path, PathBuf};

use neodapus_app::{LibraryDocument, ProjectStore, Session};
use neodapus_domain::*;
use rusqlite::Connection;
use rust_decimal::Decimal;

use crate::catalog_schema::{Edition, v3, verify_data, verify_edition, verify_schema};
use crate::connection::open_in_memory;
use crate::migrations::Upgrade;
use crate::sqlite::{dec_from_sql, open_checked};
use crate::testkit::*;
use crate::tests_catalog2::{base_of, lines, sample};
use crate::tests_in_place::check_file;
use crate::tests_migration::user_version;
use crate::{SqliteLibraryStore, SqliteStore};
use ResourceKind as K;

type Price = Option<CapturedPrice>;

/// Precio del 1 o del 2 de diciembre; un importe vacío es un costo que no hay.
fn on(national: &str, foreign: &str, d: u32) -> Price {
    let part = |t: &str| (!t.is_empty()).then(|| money(t));
    Some(CapturedPrice { national: part(national), foreign: part(foreign), date: day(d) })
}

/// Precios por los que pasó un recurso y si eso impide eliminarlo.
fn cases() -> Vec<(&'static str, Vec<Price>, bool)> {
    vec![
        ("doceavo decimal, misma fecha", vec![on("99999.123456789012", "", 1), on("99999.123456789013", "", 1)], true),
        (
            "24 cifras, misma fecha",
            vec![on("999999999999.000000000001", "", 1), on("999999999999.000000000002", "", 1)],
            true,
        ),
        (
            "doceavo decimal en el costo extranjero",
            vec![on("1", "99999.123456789012", 1), on("1", "99999.123456789013", 1)],
            true,
        ),
        ("mismo importe, otra fecha", vec![on("99999.123456789012", "", 1), on("99999.123456789012", "", 2)], true),
        ("sin costo extranjero y con costo extranjero en cero", vec![on("10", "", 1), on("10", "0", 1)], true),
        ("el mismo importe pasa de nacional a extranjero", vec![on("10", "", 1), on("", "10", 1)], true),
        ("diez y cien", vec![on("10", "", 1), on("100", "", 1)], true),
        ("10, 10.0 y 10.00", vec![on("10", "", 1), None, on("10.0", "", 1), None, on("10.00", "", 1)], false),
        (
            "0, 0.0 y 0.000000000000",
            vec![on("0", "", 1), None, on("0.0", "", 1), None, on("0.000000000000", "", 1)],
            false,
        ),
        ("0.5 y 0.500", vec![on("0.5", "0.5", 1), None, on("0.500", "0.50", 1)], false),
        ("100 y 100.000", vec![on("100", "", 1), None, on("100.000", "", 1)], false),
        ("un solo precio", vec![on("99999.123456789012", "", 1)], false),
        ("un solo precio, quitado", vec![on("99999.123456789012", "", 1), None], false),
        ("ningún precio", vec![None], false),
    ]
}

/// Catálogo con un recurso por caso, y el id de cada uno.
fn catalog() -> (Catalog, Vec<ResourceId>) {
    let mut c = Catalog::default();
    c.currencies.foreign = Some(Currency::described("USD", "0.05".parse().unwrap()));
    let mut ids = Vec::new();
    for (i, (_, prices, _)) in cases().iter().enumerate() {
        let id = add(&mut c, Resource { price: prices[0], ..res(i as u64 + 1, K::Matrix, &format!("C-{i}")) });
        for p in &prices[1..] {
            let r = Resource { price: *p, ..c.resources.get(id).unwrap().clone() };
            c.update_resource(r, PriceMeta::new(PriceChange::Captured, at(1), rule())).unwrap();
        }
        ids.push(id);
    }
    (c, ids)
}

/// El catálogo de prueba en una obra y en una biblioteca, cada una escrita de una vez
/// y en dos guardados (el segundo, solo con los cambios).
fn files(dir: &Path, c: &Catalog) -> Vec<PathBuf> {
    let names = ["una.neodapus", "dos.neodapus", "una.neodapuslib", "dos.neodapuslib"];
    let paths: Vec<PathBuf> = names.iter().map(|n| dir.join(n)).collect();
    SqliteStore.save(&paths[0], &project(c.clone())).unwrap();
    let empty = Catalog { currencies: c.currencies.clone(), ..Catalog::default() };
    SqliteStore.save(&paths[1], &project(empty.clone())).unwrap();
    let base = base_of(&paths[1]);
    assert!(SqliteStore.save_changes(&paths[1], Some(&base), &project(c.clone())).unwrap().incremental);
    let library = |catalog| LibraryDocument { catalog, ..LibraryDocument::default() };
    SqliteLibraryStore.save(&paths[2], None, &library(c.clone())).unwrap();
    SqliteLibraryStore.save(&paths[3], None, &library(empty)).unwrap();
    let base = SqliteLibraryStore.open(&paths[3]).unwrap();
    assert!(SqliteLibraryStore.save(&paths[3], Some(&base), &library(c.clone())).unwrap().incremental);
    paths
}

fn count(c: &Connection, table: &str, column: &str, id: ResourceId) -> i64 {
    c.query_row(&format!("SELECT count(*) FROM {table} WHERE {column} = ?1"), [id.0 as i64], |r| r.get(0)).unwrap()
}

/// `DELETE` directo del recurso: `true` si el archivo lo rechazó por su historial. En
/// ese caso no perdió nada; si lo aceptó, se fueron el recurso y sus registros.
fn refused(c: &Connection, id: ResourceId) -> bool {
    let records = count(c, "price_record", "resource_id", id);
    let r = c.execute("DELETE FROM resource WHERE id = ?1", [id.0 as i64]);
    let left = (count(c, "resource", "id", id), count(c, "price_record", "resource_id", id));
    match r {
        Ok(n) => {
            assert_eq!((n, left), (1, (0, 0)));
            false
        }
        Err(e) => {
            assert!(e.to_string().contains("historial de precios; se desactiva"), "{e}");
            assert_eq!(left, (1, records));
            true
        }
    }
}

#[test]
fn a_direct_delete_compares_the_prices_with_all_their_decimals() {
    let (c, ids) = catalog();
    let dir = tempfile::tempdir().unwrap();
    for path in files(dir.path(), &c) {
        let sql = conn(&path);
        for ((what, _, protected), id) in cases().iter().zip(&ids) {
            assert_eq!(refused(&sql, *id), *protected, "{what}, {}", path.display());
        }
    }
    // Y el dominio dice lo mismo en cada caso.
    for ((what, _, protected), id) in cases().iter().zip(&ids) {
        assert_eq!(c.clone().remove_resource(*id).is_err(), *protected, "dominio: {what}");
    }
}

/// La forma única del SQL separa y junta los textos igual que `Decimal`.
#[test]
fn the_sql_form_of_a_decimal_is_the_same_only_for_the_same_number() {
    let mut texts: Vec<String> = [
        "0",
        "-0",
        "0.0",
        "-0.00",
        "000",
        "10",
        "10.0",
        "10.00",
        "010",
        "0010.0",
        "100",
        "1",
        "1.0",
        "0.1",
        "00.10",
        "0.01",
        "0.010",
        "-0.01",
        "0.000000000001",
        "-0.000000000001",
        "-1",
        "-1.0",
        "-10",
        "-010.00",
        "99999.123456789012",
        "99999.123456789013",
        "99999.12345678901",
        "999999999999.000000000001",
        "999999999999.000000000002",
        "999999999999.999999999999",
        "999999999999",
        "999999999999.0",
    ]
    .map(String::from)
    .to_vec();
    // Y vecinos de números de todos los tamaños, con 0 a 12 decimales.
    let mut seed = 20_261_224u64;
    for _ in 0..150 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let (digits, scale) = ((seed >> 33) as i128 * 10_000_000 + (seed & 0xffff) as i128, (seed >> 20) as u32 % 13);
        for near in [digits, digits + 1, digits * 10, digits * 100] {
            texts.push(Decimal::from_i128_with_scale(near, scale).to_string());
        }
    }
    let numbers: Vec<Decimal> = texts.iter().map(|t| dec_from_sql(t, "prueba").unwrap()).collect();
    let sql = open_in_memory().unwrap();
    let mut form = sql.prepare(&format!("SELECT {} FROM (SELECT ?1 AS c)", v3::exact("c"))).unwrap();
    let mut form = |t: Option<&str>| -> (Option<i64>, Option<String>) {
        form.query_row([t], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
    };
    let forms: Vec<_> = texts.iter().map(|t| form(Some(t))).collect();
    for (i, a) in numbers.iter().enumerate() {
        for (j, b) in numbers.iter().enumerate() {
            assert_eq!(forms[i] == forms[j], a == b, "{} y {}", texts[i], texts[j]);
        }
    }
    // Sin costo no es lo mismo que costo cero.
    assert_eq!(form(None), (None, None));
    assert_ne!(form(None), form(Some("0")));
}

/// Una sentencia que alcanza a un recurso protegido no elimina ninguno, y lo que ya se
/// había hecho en la transacción sigue ahí.
#[test]
fn a_refused_delete_removes_nothing_and_keeps_the_transaction() {
    let (c, ids) = catalog();
    let dir = tempfile::tempdir().unwrap();
    for path in files(dir.path(), &c) {
        let mut sql = conn(&path);
        let tx = sql.transaction().unwrap();
        // El último recurso no ha tenido precio: ese sí se elimina.
        assert!(!refused(&tx, *ids.last().unwrap()));
        let left = |c: &Connection, t: &str| -> i64 {
            c.query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get(0)).unwrap()
        };
        let before = (left(&tx, "resource"), left(&tx, "price_record"));
        assert_eq!(before.0, ids.len() as i64 - 1);
        let e = tx.execute("DELETE FROM resource", []).unwrap_err().to_string();
        assert!(e.contains("historial de precios; se desactiva"), "{e}");
        assert_eq!((left(&tx, "resource"), left(&tx, "price_record")), before);
        tx.commit().unwrap();
        assert_eq!((left(&sql, "resource"), left(&sql, "price_record")), before);
    }
}

/// Por cada camino hacia el archivo: con la conexión del programa, sin llaves foráneas
/// ni triggers recursivos, y desde un programa ajeno.
#[test]
fn every_connection_finds_the_protection() {
    let (c, ids) = catalog();
    let dir = tempfile::tempdir().unwrap();
    for path in files(dir.path(), &c) {
        let kind = if path.extension().unwrap() == "neodapus" { FileKind::Project } else { FileKind::Library };
        // Sin `neodapus_norm`, como hasta ahora, no se elimina ninguno.
        let outside = external(&path);
        for id in &ids {
            let e = outside.execute("DELETE FROM resource WHERE id = ?1", [id.0 as i64]).unwrap_err().to_string();
            assert!(e.contains("neodapus_norm"), "{e}");
        }
        drop(outside);
        // La de lectura no escribe en ningún caso.
        let reading = open_checked(&path, kind, &mut Upgrade::default()).unwrap();
        assert!(reading.execute("DELETE FROM resource", []).is_err());
        drop(reading);
        let bare = conn(&path);
        bare.pragma_update(None, "foreign_keys", false).unwrap();
        bare.pragma_update(None, "recursive_triggers", false).unwrap();
        for ((what, _, protected), id) in cases().iter().zip(&ids) {
            let r = bare.execute("DELETE FROM resource WHERE id = ?1", [id.0 as i64]);
            assert_eq!(r.is_err(), *protected, "{what}: {r:?}");
        }
    }
}

/// Recursos de los archivos de esquema 6 y biblioteca 2 y si su historial los protege.
const SAMPLES: [(&str, bool); 6] = [
    ("P-DECIMALES", true),
    ("P-GRANDE", true),
    ("P-FECHA", true),
    ("P-EQUIVALENTE", false),
    ("P-UNO", false),
    ("P-SIN", false),
];

fn by_code(c: &Connection, code: &str) -> ResourceId {
    ResourceId(c.query_row("SELECT id FROM resource WHERE code = ?1", [code], |r| r.get::<_, i64>(0)).unwrap() as u64)
}

fn check_samples(path: &Path) {
    let copy = path.with_extension("copia");
    std::fs::copy(path, &copy).unwrap();
    let c = conn(&copy);
    for (code, protected) in SAMPLES {
        assert_eq!(refused(&c, by_code(&c, code)), protected, "{code}, {}", path.display());
    }
}

/// La obra y la biblioteca las escribió `c1e5617`, con la comparación anterior dentro.
#[test]
fn a_file_with_the_previous_protection_receives_the_exact_one_when_saved() {
    let (_d, project, expected) = sample("esquema-6", "neodapus");
    let (_l, library, expected_library) = sample("biblioteca-2", "neodapuslib");
    verify_edition(&conn(&project), FileKind::Project, Edition::V2).unwrap();
    verify_edition(&conn(&library), FileKind::Library, Edition::V2).unwrap();
    // El defecto, en el archivo como estaba: dos precios distintos y se dejaba eliminar.
    for path in [&project, &library] {
        let copy = path.with_extension("defecto");
        std::fs::copy(path, &copy).unwrap();
        let c = conn(&copy);
        assert!(!refused(&c, by_code(&c, "P-DECIMALES")) && !refused(&c, by_code(&c, "P-GRANDE")));
    }

    let (original, before) = (std::fs::read(&project).unwrap(), content(&project));
    let base = base_of(&project);
    assert_eq!(std::fs::read(&project).unwrap(), original, "abrir no cambia el archivo");
    let s = Session::from_document(base.doc.clone(), None);
    assert_eq!(format!("costo_directo\t{}\n{}", s.totals().direct_cost.0, lines(&base.doc.catalog)), expected);
    let report = SqliteStore.save_changes(&project, Some(&base), &base.doc).unwrap();
    assert_eq!((report.incremental, report.rows_written, user_version(&project)), (true, 0, 9));
    assert!(content(&project) == before, "ningún valor de ninguna tabla cambió");
    check_file(&project, &base.doc);
    check_samples(&project);

    let (original, before) = (std::fs::read(&library).unwrap(), content(&library));
    let base = SqliteLibraryStore.open(&library).unwrap();
    assert_eq!(std::fs::read(&library).unwrap(), original, "abrir no cambia el archivo");
    assert_eq!(format!("file_uid\t{}\n{}", base.file_uid, lines(&base.doc.catalog)), expected_library);
    let report = SqliteLibraryStore.save(&library, Some(&base), &base.doc).unwrap();
    assert_eq!((report.incremental, user_version(&library)), (true, 4));
    assert!(content(&library) == before, "ningún valor de ninguna tabla cambió");
    let c = conn(&library);
    verify_schema(&c, FileKind::Library).unwrap();
    verify_data(&c).unwrap();
    drop(c);
    assert_eq!(SqliteLibraryStore.open(&library).unwrap().doc, base.doc);
    check_samples(&library);
}

/// Las tablas, sin la marca que cambia en cada guardado ni la que agrega el esquema 8.
fn content(path: &Path) -> Dump {
    let mut d = dump_file(path);
    without_v4(&mut d);
    d.get_mut("app_meta").unwrap().retain(|r| !r.contains("«save_token»"));
    assert!(d.remove("resource_column").is_none_or(|rows| rows.is_empty()));
    d
}

#[test]
fn an_update_from_schema_6_is_all_or_nothing() {
    // Interrumpida a la mitad, el archivo queda como estaba.
    let (_dir, path, _) = sample("esquema-6", "neodapus");
    let original = std::fs::read(&path).unwrap();
    crate::tests_recovery::crash_while_saving(&path, "actualización");
    let base = base_of(&path);
    assert_eq!((user_version(&path), std::fs::read(&path).unwrap() == original), (6, true));
    SqliteStore.save_changes(&path, Some(&base), &base.doc).unwrap();
    check_file(&path, &base.doc);
    // Un archivo alterado fuera del programa se rechaza y no se toca.
    let (_dir, path, _) = sample("esquema-6", "neodapus");
    let base = base_of(&path);
    external(&path).execute_batch("DROP TRIGGER resource_protect_delete").unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let load = SqliteStore.load(&path).unwrap_err().0;
    let save = SqliteStore.save_changes(&path, Some(&base), &base.doc).unwrap_err().0;
    for e in [load, save] {
        assert!(e.contains("falta el trigger «resource_protect_delete»") && e.contains("está dañado"), "{e}");
    }
    assert!(std::fs::read(&path).unwrap() == bytes);
}
