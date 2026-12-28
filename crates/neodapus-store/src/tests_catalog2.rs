//! Catálogo v2 y v3: una obra 5 y una biblioteca 1 llegan al esquema vigente. Con la obra
//! y la biblioteca que escribió esa versión (`tests/datos/LEEME.md`): qué se conserva, qué se
//! agrega, y qué pasa si se interrumpe, si el archivo está alterado o si lo tienen
//! abierto dos sesiones.

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate};
use neodapus_app::resources::{CellField, set_cell};
use neodapus_app::{LibraryDocument, ProjectStore, SavedBase, Session};
use neodapus_domain::*;
use rusqlite::Connection;

use crate::catalog_schema::{Edition, verify_edition};
use crate::migrations::latest_version;
use crate::testkit::*;
use crate::tests_in_place::check_file;
use crate::tests_migration::{fixture, user_version};
use crate::{SqliteLibraryStore, SqliteStore};
use ResourceKind as K;

/// Copia de un archivo de prueba y el texto que lo describe.
pub(crate) fn sample(name: &str, ext: &str) -> (tempfile::TempDir, PathBuf, String) {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/datos");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("{name}.{ext}"));
    std::fs::copy(data.join(format!("{name}.{ext}")), &path).unwrap();
    (dir, path, std::fs::read_to_string(data.join(format!("{name}.txt"))).unwrap())
}

fn project_5() -> (tempfile::TempDir, PathBuf, String) {
    sample("esquema-5", "neodapus")
}

fn library_1() -> (tempfile::TempDir, PathBuf, String) {
    sample("biblioteca-1", "neodapuslib")
}

/// Lo que leyó de cada recurso el programa que escribió el archivo: ficha, precio e
/// historial.
pub(crate) fn lines(c: &Catalog) -> String {
    let m = |v: Option<Money>| v.map(|m| m.0.to_string()).unwrap_or_default();
    let one = |r: &Resource| {
        let records = c.prices.of(r.id).map(|h| h.records().to_vec()).unwrap_or_default();
        let history: Vec<_> = records
            .iter()
            .map(|x| {
                let p = x.captured();
                let date = p.map(|p| p.date.to_string()).unwrap_or_default();
                format!("{}:{}:{}:{date}", x.id, x.origin.key(), m(p.and_then(|p| p.national)))
            })
            .collect();
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            r.id.0,
            r.uid,
            r.kind.key(),
            r.code,
            r.status.key(),
            m(r.price.and_then(|p| p.national)),
            m(r.price.and_then(|p| p.foreign)),
            r.cost_date().map(|d| d.to_string()).unwrap_or_default(),
            history.join(" ")
        )
    };
    c.resources.all().iter().map(one).collect()
}

/// Cada tabla sin lo que agregan el v2 y el esquema 8, ni la marca de guardado.
fn old_content(path: &Path) -> Dump {
    let mut d = dump_file(path);
    for (table, column) in [("resource", " resource_date="), ("resource_equipment", " owner=")] {
        for row in d.get_mut(table).unwrap() {
            // Las columnas nuevas quedan al final.
            if let Some(i) = row.rfind(column) {
                row.truncate(i);
            }
        }
    }
    without_v4(&mut d);
    d.get_mut("app_meta").unwrap().retain(|r| !r.contains("«save_token»"));
    assert!(d.remove("resource_column").is_none_or(|rows| rows.is_empty()));
    d
}

fn by_code(c: &Catalog, code: &str) -> Resource {
    c.resources.all().iter().find(|r| r.code == code).unwrap_or_else(|| panic!("falta {code}")).clone()
}

fn cell(s: &mut Session, code: &str, field: CellField, text: &str) {
    let id = by_code(&s.doc().catalog, code).id;
    let c = set_cell(&s.doc().catalog, id, field, text, at(30), day(24)).unwrap().unwrap();
    s.execute(c).unwrap();
}

pub(crate) fn base_of(path: &Path) -> SavedBase {
    SavedBase { doc: SqliteStore.load(path).unwrap(), token: SqliteStore.save_token(path).unwrap() }
}

#[test]
fn the_published_migrations_still_give_the_schema_of_the_files_they_wrote() {
    // Los archivos los escribió 5080561; si alguien cambiara la migración 5 o la 1 de
    // biblioteca, dejarían de coincidir.
    let (_d, project, _) = project_5();
    let (_l, library, _) = library_1();
    verify_edition(&conn(&project), FileKind::Project, Edition::V1).unwrap();
    verify_edition(&conn(&library), FileKind::Library, Edition::V1).unwrap();
}

#[test]
fn a_project_of_schema_5_keeps_every_value_of_every_table() {
    let (_dir, path, expected) = project_5();
    let original = std::fs::read(&path).unwrap();
    let before = old_content(&path);
    let doc = SqliteStore.load(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), original, "abrir no cambia el archivo");
    let s = Session::from_document(doc.clone(), None);
    assert_eq!(format!("costo_directo\t{}\n{}", s.totals().direct_cost.0, lines(&doc.catalog)), expected);

    // Guardar sin cambios actualiza el archivo en su lugar.
    let report = SqliteStore.save_changes(&path, Some(&base_of(&path)), &doc).unwrap();
    assert_eq!((report.incremental, report.rows_written), (true, 0), "no se reescribe nada");
    assert_eq!(user_version(&path), latest_version(FileKind::Project));
    assert_eq!(old_content(&path), before, "ni un valor distinto, tampoco la identidad del archivo");
    check_file(&path, &doc);

    // Lo nuevo: cada recurso con la fecha que mostraba, o la de su alta si no tenía precio.
    for r in doc.catalog.resources.all() {
        let created = r.created.map(|t| t.with_timezone(&Local).date_naive());
        // El de prueba con marca heredada no trae fecha de alta, pero sí precio.
        assert_eq!(r.date, r.cost_date().or(created), "{}", r.code);
        assert!(r.date.is_some());
    }
    let c = &doc.catalog;
    assert_eq!((by_code(c, "F-MATRIZ").price, by_code(c, "F-MATRIZ").date), (None, Some(day(22))));
    let KindData::Equipment(e) = by_code(c, "L-EQ").data else { panic!() };
    assert_eq!((e.owner.as_str(), e.brand.as_str()), ("", "CAT"));
}

#[test]
fn a_price_lost_before_the_history_registered_it_is_noted_when_opening() {
    let (_dir, path, _) = project_5();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    assert!(s.is_dirty() && s.notices().len() == 1, "{:?}", s.notices());
    assert!(s.notices()[0].contains("1 recurso(s)") && s.notices()[0].contains("F-A-PORCENTUAL"));
    let id = by_code(&s.doc().catalog, "F-A-PORCENTUAL").id;
    let last = s.doc().catalog.prices.of(id).unwrap().last().unwrap().clone();
    assert_eq!((last.origin, last.captured()), (PriceChange::Correction, None));
    assert_eq!(last.previous.unwrap().national, Some(money("10")), "queda dicho cuál tenía");
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    let s = Session::open(&SqliteStore, &path).unwrap();
    assert!(!s.is_dirty() && s.notices().is_empty(), "una sola vez");
}

#[test]
fn a_library_of_schema_1_is_updated_in_place_and_keeps_its_identity() {
    let (_dir, path, expected) = library_1();
    let original = std::fs::read(&path).unwrap();
    let before = old_content(&path);
    let base = SqliteLibraryStore.open(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), original, "abrir no cambia el archivo");
    assert_eq!(format!("file_uid\t{}\n{}", base.file_uid, lines(&base.doc.catalog)), expected);
    let report = SqliteLibraryStore.save(&path, Some(&base), &base.doc).unwrap();
    assert!(report.incremental);
    assert_eq!((user_version(&path), old_content(&path)), (latest_version(FileKind::Library), before));
    let back = SqliteLibraryStore.open(&path).unwrap();
    // Con el `file_uid` recuerda cada obra de qué biblioteca copió.
    assert_eq!((&back.doc, &back.file_uid), (&base.doc, &base.file_uid));
}

#[test]
fn every_correction_works_on_a_file_of_the_previous_version_before_and_after_saving() {
    let (_dir, path, _) = project_5();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    s.save(&SqliteStore).unwrap();
    let first = s.doc().clone();
    // Quitar el precio de una matriz y ponerle fecha al recurso; deshacer sin guardar.
    cell(&mut s, "F-PRIMER-COSTO", CellField::National, "");
    cell(&mut s, "F-PRIMER-COSTO", CellField::Date, "02/01/2026");
    let changed = s.doc().clone();
    s.undo().unwrap();
    s.undo().unwrap();
    assert_eq!(
        (&s.doc().catalog.resources, s.doc().catalog.prices.len()),
        (&first.catalog.resources, first.catalog.prices.len())
    );
    s.redo().unwrap();
    s.redo().unwrap();
    assert_eq!(s.doc().catalog.resources, changed.catalog.resources);
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    // Después de guardar, deshacer agrega; el archivo cuenta las dos cosas.
    s.undo().unwrap();
    s.undo().unwrap();
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    let back = Session::open(&SqliteStore, &path).unwrap();
    assert_eq!(back.doc(), s.doc());
    let r = by_code(&back.doc().catalog, "F-PRIMER-COSTO");
    assert_eq!((r.national_cost(), r.date), (money("88"), Some(day(22))));
    let history: Vec<_> = back.doc().catalog.prices.of(r.id).unwrap().records().iter().map(|x| x.origin).collect();
    assert_eq!(history, [PriceChange::Captured, PriceChange::Removed, PriceChange::Undo]);
}

#[test]
fn an_interrupted_update_leaves_the_file_exactly_as_it_was() {
    let (_dir, path, expected) = project_5();
    let original = std::fs::read(&path).unwrap();
    crate::tests_recovery::crash_while_saving(&path, "actualización");
    // La siguiente apertura recupera el archivo entero, en su esquema anterior.
    let doc = SqliteStore.load(&path).unwrap();
    assert!(expected.ends_with(&lines(&doc.catalog)));
    assert_eq!(user_version(&path), 5);
    assert_eq!(std::fs::read(&path).unwrap(), original, "byte por byte");
    // Y la actualización se puede volver a hacer.
    SqliteStore.save_changes(&path, Some(&base_of(&path)), &doc).unwrap();
    check_file(&path, &doc);
}

#[test]
fn a_file_altered_outside_the_program_is_refused_and_not_touched() {
    let drop_trigger = "DROP TRIGGER price_record_no_delete";
    let foreign = "CREATE TRIGGER ajeno AFTER INSERT ON price_record BEGIN SELECT 1; END";
    let column = "ALTER TABLE price_record ADD COLUMN otra TEXT";
    let cases = [
        (drop_trigger, "falta el trigger «price_record_no_delete»"),
        (foreign, "trigger ajeno «ajeno»"),
        (column, "la tabla «price_record» no es el del programa"),
    ];
    for (sql, why) in cases {
        let (_dir, path, _) = project_5();
        let base = base_of(&path);
        external(&path).execute_batch(sql).unwrap();
        refused(&path, &base, why);
    }
    for (sql, why) in [
        ("UPDATE price_record SET cost_national = NULL WHERE id = 3", "no tiene ningún costo"),
        ("UPDATE resource SET code = 'x' WHERE id = 3", "forma normalizada no corresponde"),
    ] {
        let (_dir, path, _) = project_5();
        let base = base_of(&path);
        tamper(&path, sql);
        refused(&path, &base, why);
    }
}

fn refused(path: &Path, base: &SavedBase, why: &str) {
    let bytes = std::fs::read(path).unwrap();
    for e in
        [SqliteStore.load(path).unwrap_err().0, SqliteStore.save_changes(path, Some(base), &base.doc).unwrap_err().0]
    {
        assert!(e.contains(why) && e.contains("está dañado"), "{e}");
    }
    assert_eq!(std::fs::read(path).unwrap(), bytes, "{why}: no se modificó");
}

#[test]
fn two_sessions_with_a_file_of_schema_5_do_not_lose_each_others_work() {
    const FOREIGN: &str = "otra sesión modificó este archivo";
    // La otra sesión es de esta versión: guarda y actualiza el archivo.
    let (_dir, path, _) = project_5();
    let mut a = Session::open(&SqliteStore, &path).unwrap();
    let mut b = Session::open(&SqliteStore, &path).unwrap();
    cell(&mut b, "L-MAT", CellField::Description, "De B");
    b.save(&SqliteStore).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    cell(&mut a, "L-MO", CellField::Description, "De A");
    let e = a.save(&SqliteStore).unwrap_err().to_string();
    assert!(e.contains(FOREIGN) && a.is_dirty(), "{e}");
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    // La otra es de la versión anterior: guarda sin subir el esquema, y cambia datos
    // que un esquema 4 no tenía. Se nota igual y no se pierde.
    for sql in [
        "UPDATE resource_equipment SET brand = 'De B' WHERE resource_id = 10",
        "UPDATE supplier SET phone = '1' WHERE id = 1",
        "UPDATE resource SET cost_date = '2026-12-02' WHERE id = 3",
    ] {
        let (_dir, path, _) = project_5();
        let mut a = Session::open(&SqliteStore, &path).unwrap();
        cell(&mut a, "L-MO", CellField::Description, "De A");
        tamper(&path, &format!("{sql}; UPDATE app_meta SET value = 'otra' WHERE key = 'save_token'"));
        let bytes = std::fs::read(&path).unwrap();
        let e = a.save(&SqliteStore).unwrap_err().to_string();
        assert!(e.contains(FOREIGN) && a.is_dirty(), "{sql}: {e}");
        assert_eq!((std::fs::read(&path).unwrap(), user_version(&path)), (bytes, 5), "{sql}");
        // Lo propio se puede guardar aparte.
        a.save_as(&SqliteStore, &path.with_extension("copia.neodapus")).unwrap();
    }
    // Si la otra guardó exactamente lo mismo, no hay conflicto.
    let (_dir, path, _) = project_5();
    let mut a = Session::open(&SqliteStore, &path).unwrap();
    cell(&mut a, "L-MO", CellField::Description, "De A");
    tamper(&path, "UPDATE app_meta SET value = 'otra' WHERE key = 'save_token'");
    a.save(&SqliteStore).unwrap();
    check_file(&path, a.doc());
}

/// Obra con una matriz que pasó por esos precios (vacío = sin precio), uno por guardado.
fn matrix_with(prices: &[&str]) -> (tempfile::TempDir, PathBuf, ResourceId) {
    let mut c = Catalog::default();
    let priced = |p: &str| (!p.is_empty()).then(|| price(p));
    let id = add(&mut c, Resource { price: priced(prices[0]), ..res(1, K::Matrix, "M") });
    for p in &prices[1..] {
        let r = Resource { price: priced(p), ..c.resources.get(id).unwrap().clone() };
        c.update_resource(r, PriceMeta::new(PriceChange::Captured, at(1), rule())).unwrap();
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("matriz.neodapus");
    SqliteStore.save(&path, &project(c)).unwrap();
    (dir, path, id)
}

#[test]
fn the_file_protects_by_itself_what_the_domain_protects() {
    let cases: [(&[&str], bool); 9] = [
        (&[""], false),
        (&["10"], false),
        (&["", "10"], false),
        (&["10", ""], false),
        (&["10", "", "10"], false),
        (&["10", "", "10.00"], false),
        (&["0.1", "", "0.100000000000"], false),
        (&["10", "12"], true),
        (&["10", "", "10.000000000001"], true),
    ];
    for (prices, protected) in cases {
        let (_dir, path, id) = matrix_with(prices);
        let mut doc = SqliteStore.load(&path).unwrap();
        // Un DELETE directo, sin pasar por el dominio.
        let copy = path.with_extension("directo.neodapus");
        std::fs::copy(&path, &copy).unwrap();
        let direct = conn(&copy).execute("DELETE FROM resource", []);
        assert_eq!(direct.is_err(), protected, "{prices:?}: {direct:?}");
        // Y el dominio dice lo mismo: si deja eliminar, el guardado no falla.
        let base = base_of(&path);
        assert_eq!(doc.catalog.remove_resource(id).is_err(), protected, "{prices:?}");
        SqliteStore.save_changes(&path, Some(&base), &doc).unwrap();
        check_file(&path, &doc);
    }
}

/// Decisión de Antonio (D‑090): el mismo importe con otra fecha es otro precio, también
/// para el archivo, sea obra o biblioteca.
#[test]
fn the_same_amount_on_another_date_is_another_price_in_every_file() {
    let on = |n: &str, f: &str, m: u32| {
        let part = |t: &str| (!t.is_empty()).then(|| money(t));
        Some(CapturedPrice { national: part(n), foreign: part(f), date: NaiveDate::from_ymd_opt(2026, m, 1).unwrap() })
    };
    let cases: [(&[Option<CapturedPrice>], bool); 7] = [
        (&[on("100.00", "", 1), on("100.00", "", 2)], true),
        (&[on("100.00", "", 1), None, on("100.00", "", 2)], true),
        (&[on("", "5", 1), on("", "5", 2)], true),
        (&[on("0", "", 1), on("0", "", 2)], true),
        (&[on("100.00", "", 1), None, on("100.00", "", 1)], false),
        (&[on("100.00", "", 1), None, on("100", "", 1)], false),
        (&[on("", "5", 1), None, on("", "5.0", 1)], false),
    ];
    for (prices, protected) in cases {
        let mut c = Catalog::default();
        c.currencies.foreign = Some(Currency::described("USD", "0.05".parse().unwrap()));
        let id = add(&mut c, Resource { price: prices[0], ..res(1, K::Matrix, "M") });
        for p in &prices[1..] {
            let r = Resource { price: *p, ..c.resources.get(id).unwrap().clone() };
            c.update_resource(r, PriceMeta::new(PriceChange::Captured, at(1), rule())).unwrap();
        }
        let dir = tempfile::tempdir().unwrap();
        let (obra, lib) = (dir.path().join("m.neodapus"), dir.path().join("m.neodapuslib"));
        SqliteStore.save(&obra, &project(c.clone())).unwrap();
        let library = LibraryDocument { catalog: c, ..LibraryDocument::default() };
        SqliteLibraryStore.save(&lib, None, &library).unwrap();
        let read = [SqliteStore.load(&obra).unwrap().catalog, SqliteLibraryStore.open(&lib).unwrap().doc.catalog];
        for (path, mut c) in [obra, lib].iter().zip(read) {
            assert_eq!(c.prices.of(id).unwrap().records().len(), prices.len(), "{path:?} {prices:?}");
            // El dominio, con lo que leyó del archivo, y el archivo por sí mismo.
            assert_eq!(c.remove_resource(id).is_err(), protected, "dominio {path:?} {prices:?}");
            let direct = conn(path).execute("DELETE FROM resource", []);
            assert_eq!(direct.is_err(), protected, "archivo {path:?} {prices:?}: {direct:?}");
        }
    }
}

/// Lo mismo en una obra que escribió la versión anterior, al actualizarse.
#[test]
fn another_date_protects_a_resource_of_a_file_of_the_previous_version() {
    let (_dir, path, _) = project_5();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let id = by_code(&s.doc().catalog, "F-PRIMER-COSTO").id;
    assert!(s.doc().catalog.related_info(id).is_empty());
    let amount = s.doc().catalog.resources.get(id).unwrap().national_cost();
    cell(&mut s, "F-PRIMER-COSTO", CellField::PriceDate, "01/02/2026");
    assert_eq!(s.doc().catalog.resources.get(id).unwrap().national_cost(), amount, "el importe no cambió");
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    assert_eq!(s.doc().catalog.related_info(id), [RelatedInfo::PriceHistory]);
    assert!(conn(&path).execute("DELETE FROM resource WHERE id = ?1", [id.0 as i64]).is_err());
}

#[test]
fn a_record_without_a_price_is_whole_or_is_refused() {
    let (_dir, path, _) = matrix_with(&["10", ""]);
    let c = conn(&path);
    let copy = |changes: &str| {
        let sql = format!(
            "CREATE TEMP TABLE t AS SELECT * FROM price_record WHERE id = 2; UPDATE t SET id = 3{changes};
             INSERT INTO price_record SELECT * FROM t"
        );
        let r = c.execute_batch(&sql);
        c.execute_batch("DROP TABLE IF EXISTS temp.t").unwrap();
        r.map_err(|e| e.to_string())
    };
    for bad in [
        ", cost_national = '5'",
        ", price_date = '2026-12-01'",
        ", base_cost = '0'",
        ", final_cost = '0'",
        ", final_error = 'x'",
        ", origin = 'captura'",
        ", cost_national = '5', price_date = '2026-12-01', base_cost = '5', final_cost = '5'",
    ] {
        assert!(copy(bad).unwrap_err().contains("CHECK"), "{bad}");
    }
    copy("").unwrap();
    // El historial sigue sin poderse cambiar ni borrar.
    assert!(c.execute("UPDATE price_record SET origin = 'deshacer' WHERE id = 2", []).is_err());
    assert!(c.execute("DELETE FROM price_record WHERE id = 2", []).is_err());
    assert_eq!(c.execute("UPDATE price_record SET note = 'x' WHERE id = 2", []).unwrap(), 1);
}

#[test]
fn a_deleted_resource_returns_with_all_its_history_after_saving() {
    let (_dir, path, id) = matrix_with(&["", "10", ""]);
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let before = s.doc().catalog.prices.of(id).unwrap().records().to_vec();
    s.execute(neodapus_app::Command::RemoveResource { id }).unwrap();
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    s.undo().unwrap();
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    let after = s.doc().catalog.prices.of(id).unwrap().records().to_vec();
    assert_eq!(after.len(), 2);
    for (a, b) in after.iter().zip(&before) {
        assert_eq!((a.origin, &a.price, a.previous, a.recorded_at), (b.origin, &b.price, b.previous, b.recorded_at));
        assert!(a.id > b.id && a.note == "restaurado");
    }
}

#[test]
fn files_of_every_schema_reach_the_current_one_in_one_step() {
    for version in 1..=4 {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = fixture(dir.path(), version);
        let mut s = Session::open(&SqliteStore, &path).unwrap();
        // El precio de un recurso sin fecha tomó la de hoy; la del recurso queda por
        // capturar y no estorba para editar lo demás.
        let undated: Vec<u64> =
            s.doc().catalog.resources.all().iter().filter(|r| r.date.is_none()).map(|r| r.id.0).collect();
        assert_eq!(undated.len(), 2, "esquema {version}");
        cell(&mut s, "SIN-FECHA", CellField::Description, "Editado");
        cell(&mut s, "SIN-FECHA", CellField::Date, "05/01/2026");
        s.save(&SqliteStore).unwrap();
        check_file(&path, s.doc());
        let date = by_code(&SqliteStore.load(&path).unwrap().catalog, "SIN-FECHA").date;
        assert_eq!(date, NaiveDate::from_ymd_opt(2026, 1, 5));
    }
}

#[test]
fn an_unreadable_date_of_the_resource_is_an_error_with_its_place() {
    let (_dir, path, _) = matrix_with(&[""]);
    tamper(&path, "UPDATE resource SET resource_date = '31/02/2026'");
    let e = SqliteStore.load(&path).unwrap_err().0;
    assert!(e.contains("fecha inválida en fecha de recurso"), "{e}");
    let _: Connection = conn(&path);
}
