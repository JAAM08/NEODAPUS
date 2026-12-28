//! Migración de obras de esquema 1 a 4 (`docs/DISEÑO_M1.2.md` §8.5 y §10,
//! M1.2.1). Los archivos de `tests/datos` los escribió el programa de cada
//! versión; ver `tests/datos/LEEME.md`.

use std::path::{Path, PathBuf};

use neodapus_app::{ProjectStore, Session};
use neodapus_domain::{FileKind, PriceChange, ResourceId, ResourceKind, is_uuid_v4, norm_v1};
use rust_decimal_macros::dec;

use crate::SqliteStore;
use crate::migrations::latest_version;
use crate::testkit::*;

/// Copia de la obra de prueba de ese esquema y lo que leyó de ella su versión.
pub(crate) fn fixture(dir: &Path, version: i32) -> (PathBuf, String) {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/datos");
    let path = dir.join(format!("esquema-{version}.neodapus"));
    std::fs::copy(data.join(format!("esquema-{version}.neodapus")), &path).unwrap();
    (path, std::fs::read_to_string(data.join(format!("esquema-{version}.txt"))).unwrap())
}

pub(crate) fn user_version(path: &Path) -> i32 {
    external(path).query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap()
}

/// Los mismos recursos, con su costo y su costo directo, que leyó la versión
/// que escribió el archivo.
fn assert_same_as_written(s: &Session, expected: &str) {
    let mut lines = expected.lines();
    let direct = lines.next().unwrap().strip_prefix("costo_directo\t").unwrap();
    assert_eq!(s.totals().direct_cost.0.to_string(), direct, "costo directo al centavo");
    let c = &s.doc().catalog;
    let rows: Vec<Vec<&str>> = lines.map(|l| l.split('\t').collect()).collect();
    assert_eq!(c.resources.len(), rows.len());
    assert_eq!(rows.len(), 30);
    let today = chrono::Local::now().date_naive();
    for (r, w) in c.resources.all().iter().zip(rows) {
        let [id, kind, code, description, unit, family, amount, date] = w[..] else { panic!("{w:?}") };
        assert_eq!(r.id.0.to_string(), id);
        assert_eq!((r.kind.key(), r.code.as_str()), (kind, code));
        assert_eq!((r.description.as_str(), r.unit.as_str()), (description, unit));
        assert_eq!(r.national_cost().0.to_string(), amount, "{code}: el costo no pierde ni una cifra");
        let own = r.family.map(|f| c.families.get(f).unwrap().name_norm()).unwrap_or_default();
        assert_eq!(own, norm_v1(family), "{code}: su familia");
        match date {
            // El precio necesita fecha y toma la de hoy; la del recurso no se supone.
            "" => {
                assert!((today - r.cost_date().unwrap()).num_days() <= 1, "sin fecha: la de hoy");
                assert_eq!(r.date, None, "{code}");
            }
            d => assert_eq!([r.cost_date(), r.date].map(|x| x.unwrap().to_string()), [d, d]),
        }
        assert!(is_uuid_v4(&r.uid));
        assert_eq!(r.is_compound, r.kind == ResourceKind::Matrix);
        // Un registro inicial por recurso, con la fotografía de la migración.
        let [h] = c.prices.of(r.id).unwrap().records() else { panic!("{code}: un registro inicial") };
        assert_eq!((h.origin, h.previous), (PriceChange::Migration, None));
        assert_eq!(h.captured(), r.price);
        assert_eq!((cost(h).base_cost, cost(h).final_cost.clone()), (r.national_cost(), Ok(r.national_cost())));
        assert!(h.snapshot.is_plain() && h.snapshot.factor_national == dec!(1));
    }
}

fn assert_marks(s: &Session) {
    use ResourceKind::*;
    let r = &s.doc().catalog.resources;
    let id = ResourceId;
    // El ancla es siempre la de id menor; entre naturalezas no hay repetición.
    assert_eq!(r.duplicate_groups(), vec![(Material, vec![id(22), id(23), id(24)]), (Material, vec![id(25), id(26)]),]);
    assert_eq!(r.legacy_duplicates().iter().map(|i| i.0).collect::<Vec<_>>(), [23, 24, 26]);
    assert_eq!(r.find_code(Labor, "001"), Some(id(27)));
    assert_eq!(r.find_code(Equipment, "001"), Some(id(28)));
}

#[test]
fn files_of_every_previous_schema_open_with_the_same_content() {
    for version in 1..=4 {
        let dir = tempfile::tempdir().unwrap();
        let (path, expected) = fixture(dir.path(), version);
        let original = std::fs::read(&path).unwrap();
        let mut s = Session::open(&SqliteStore, &path).unwrap_or_else(|e| panic!("esquema {version}: {e}"));
        assert_same_as_written(&s, &expected);
        assert_marks(&s);
        assert_eq!(std::fs::read(&path).unwrap(), original, "abrir no cambia el archivo");

        // Avisos: tipo de cambio, costos sin fecha y un aviso por grupo repetido.
        let warnings: Vec<_> = s.issues().iter().map(|i| i.message.clone()).collect();
        let has = |parts: &[&str]| warnings.iter().filter(|w| parts.iter().all(|p| w.contains(p))).count();
        let menu = neodapus_app::CURRENCIES_PATH;
        assert_eq!(has(&["Revise el tipo de cambio de USD", "0.054054054054", menu]), 1, "{warnings:#?}");
        assert_eq!(has(&["2 recurso(s) tenían costo sin fecha", "«SIN-FECHA»", "«#30»"]), 1, "{warnings:#?}");
        assert_eq!(has(&["Materiales: clave «001» repetida en 3 recursos"]), 1, "{warnings:#?}");
        assert_eq!(has(&["Materiales: clave «Ácido» repetida en 2 recursos"]), 1, "{warnings:#?}");
        assert_eq!(has(&["repetida en"]), 2, "solo dentro de una naturaleza: {warnings:#?}");

        // Guardar lo lleva al esquema vigente y al abrir de nuevo da lo mismo.
        let doc = s.doc().clone();
        s.save(&SqliteStore).unwrap();
        assert!(!s.last_save().unwrap().incremental, "cambiar de esquema reescribe el archivo");
        assert_eq!(user_version(&path), latest_version(FileKind::Project));
        let back = Session::open(&SqliteStore, &path).unwrap();
        assert_eq!(back.doc(), &doc, "esquema {version}: ida y vuelta");
        assert_same_as_written(&back, &expected);
        assert_marks(&back);
        assert!(back.notices().is_empty(), "ya migrada no repite los avisos de la migración");
    }
}

#[test]
fn an_upgraded_file_keeps_saving_only_the_changes() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = fixture(dir.path(), 4);
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    s.save(&SqliteStore).unwrap();
    let mut info = s.doc().info.clone();
    info.name = "Con otro nombre".into();
    s.execute(neodapus_app::Command::SetProjectInfo(Box::new(info))).unwrap();
    s.save(&SqliteStore).unwrap();
    assert!(s.last_save().unwrap().incremental);
    assert_eq!(SqliteStore.load(&path).unwrap(), *s.doc());
}

#[test]
fn a_migration_that_fails_leaves_the_file_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = fixture(dir.path(), 4);
    external(&path).execute("UPDATE resource SET cost = 'abc' WHERE id = 30", []).unwrap();
    let before = std::fs::read(&path).unwrap();
    let err = SqliteStore.load(&path).unwrap_err();
    assert!(err.0.contains("costo de recurso"), "{err}");
    // Tampoco al guardar en ese archivo: la migración corre en la misma transacción.
    let doc = project(rich_catalog(FileKind::Project));
    let base = neodapus_app::SavedBase { doc: doc.clone(), token: String::new() };
    let err = SqliteStore.save_changes(&path, Some(&base), &doc).unwrap_err();
    assert!(err.0.contains("costo de recurso"), "{err}");
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn a_file_of_a_future_schema_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("futura.neodapus");
    SqliteStore.save(&path, &project(rich_catalog(FileKind::Project))).unwrap();
    let next = latest_version(FileKind::Project) + 1;
    external(&path).pragma_update(None, "user_version", next).unwrap();
    let before = std::fs::read(&path).unwrap();
    for err in [
        SqliteStore.load(&path).unwrap_err(),
        SqliteStore.save(&path, &project(rich_catalog(FileKind::Project))).unwrap_err(),
    ] {
        assert!(err.0.contains("más reciente") && err.0.contains(&format!("esquema {next}")), "{err}");
    }
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
