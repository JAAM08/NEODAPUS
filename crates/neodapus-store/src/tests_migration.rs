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

/// Lo que esas tablas dicen en el archivo, solo con las columnas que ya tenía `old`: se lee
/// con SQL, sin el programa.
fn rows_as_in(old: &Path, new: &Path, tables: &[&str]) -> Vec<(String, Vec<String>)> {
    let (old, new) = (external(old), external(new));
    let columns = |t: &str| -> Vec<String> {
        let mut q = old.prepare(&format!("SELECT name FROM pragma_table_info('{t}')")).unwrap();
        q.query_map([], |r| r.get(0)).unwrap().collect::<Result<_, _>>().unwrap()
    };
    let one = |t: &&str| {
        let columns = columns(t);
        assert!(!columns.is_empty(), "«{t}» no existía");
        let parts: Vec<String> = columns.iter().map(|c| format!("'{c}=' || quote({c})")).collect();
        let sql = format!("SELECT {} FROM {t} ORDER BY 1", parts.join(" || ' ' || "));
        let mut q = new.prepare(&sql).unwrap();
        let rows = q.query_map([], |r| r.get(0)).unwrap().collect::<Result<Vec<String>, _>>().unwrap();
        (t.to_string(), rows)
    };
    tables.iter().map(one).collect()
}

/// La hoja que se ve en pantalla es la que tenía el archivo, renglón por renglón.
fn assert_same_sheet(s: &Session, old: &Path) {
    let db = external(old);
    let mut q = db
        .prepare(
            "SELECT id, parent_id, sibling_index, kind, code, description, unit, quantity, unit_price, notes
             FROM budget_node",
        )
        .unwrap();
    let mut rows = q.query([]).unwrap();
    let (b, mut seen, mut concepts) = (&s.doc().budget, 0, 0);
    while let Some(r) = rows.next().unwrap() {
        let node = |id: i64| neodapus_domain::NodeId(id as u64);
        let id = node(r.get(0).unwrap());
        let n = b.get(id).unwrap_or_else(|| panic!("falta el renglón {id:?}"));
        let parent = r.get::<_, Option<i64>>(1).unwrap().map(node);
        let place = b.children_of(parent).iter().position(|x| *x == id).map(|i| i as i64);
        assert_eq!(place, Some(r.get(2).unwrap()), "{}: dentro de cuál está y en qué lugar", n.code);
        let text = |i: usize| r.get::<_, String>(i).unwrap();
        assert_eq!((n.code.clone(), n.description.clone(), n.unit.clone()), (text(4), text(5), text(6)));
        assert_eq!(n.notes, text(9), "{}: sus notas", n.code);
        if text(3) == "concepto" {
            concepts += 1;
            assert_eq!((n.quantity.0.to_string(), n.unit_price.0.to_string()), (text(7), text(8)), "{}", n.code);
        }
        seen += 1;
    }
    assert_eq!((seen, b.len()), (28, 28), "los 28 renglones, y ninguno de más");
    assert!(concepts > 15, "{concepts}");
}

#[test]
fn files_of_every_previous_schema_open_with_the_same_content() {
    for version in 1..=4 {
        let dir = tempfile::tempdir().unwrap();
        let (path, expected) = fixture(dir.path(), version);
        let original = std::fs::read(&path).unwrap();
        let mut s = Session::open(&SqliteStore, &path).unwrap_or_else(|e| panic!("esquema {version}: {e}"));
        assert_same_as_written(&s, &expected);
        assert_same_sheet(&s, &path);
        assert_marks(&s);
        assert_eq!(std::fs::read(&path).unwrap(), original, "abrir no cambia el archivo");
        let old = dir.path().join("original.neodapus");
        std::fs::copy(&path, &old).unwrap();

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
        assert_same_sheet(&back, &old);
        assert_eq!(rows_as_in(&old, &path, &["budget_node"]), rows_as_in(&old, &old, &["budget_node"]));
        assert_marks(&back);
        assert!(back.notices().is_empty(), "ya migrada no repite los avisos de la migración");
    }
}

/// Las obras de muestra no traen versiones ni campos de la hoja. Aquí se escriben con el
/// esquema de cada versión que ya los tenía, con dos versiones congeladas y campos con valor.
#[test]
fn versions_and_sheet_fields_of_every_previous_schema_are_kept() {
    use neodapus_app::{fields, versions};
    use neodapus_domain::{CustomFieldKind, VersionKind};
    let mut s = Session::from_document(neodapus_app::demo::demo_document(), None);
    let ids: Vec<_> = s.doc().budget.roots().to_vec();
    let formula = CustomFieldKind::Formula { expression: "importe * 0.1".into(), decimals: 2, sum_in_groups: true };
    for (name, kind) in [("Zona", CustomFieldKind::Text), ("Décimo", formula)] {
        let (add, field) = fields::add_field(&s.doc().sheet, name, kind).unwrap();
        s.execute(add).unwrap();
        if name == "Zona" {
            let value = fields::set_value(&s.doc().sheet, ids[0], field, "Ñandú, planta alta").unwrap();
            s.execute(value).unwrap();
        }
    }
    for (kind, name) in [(VersionKind::Tender, "Concurso"), (VersionKind::Contract, "Contrato")] {
        let v = versions::snapshot(s.doc(), kind, name, "Notas", at(1).naive_utc()).unwrap();
        s.execute(v).unwrap();
        let id = s.doc().versions.all().last().unwrap().id;
        s.execute(neodapus_app::Command::FreezeVersion { id, frozen: true }).unwrap();
        // Después de congelar la primera, la obra sigue cambiando.
        s.execute(neodapus_app::Command::Remove { id: *s.doc().budget.roots().last().unwrap() }).unwrap();
    }
    let dir = tempfile::tempdir().unwrap();
    let new = dir.path().join("hoy.neodapus");
    s.save_as(&SqliteStore, &new).unwrap();
    let direct = |s: &Session| -> Vec<_> {
        let all = s.doc().versions.all().iter().map(|v| versions::totals(v).direct_cost);
        all.chain([s.totals().direct_cost]).collect()
    };
    assert_eq!(direct(&s).len(), 3);
    assert!(direct(&s)[0] != direct(&s)[1] && direct(&s)[1] != direct(&s)[2], "cada una con su costo");
    let tables = [
        "budget_node",
        "custom_field",
        "sheet_column",
        "level_style",
        "node_value",
        "budget_version",
        "version_node",
        "version_node_value",
    ];
    // Desde el 5 el catálogo tiene otra forma: esos esquemas los cubren sus propias pruebas.
    for version in 2..=4 {
        let old = dir.path().join(format!("esquema-{version}.neodapus"));
        write_as_schema(&new, &old, version);
        let path = dir.path().join(format!("abierta-{version}.neodapus"));
        std::fs::copy(&old, &path).unwrap();
        let mut back = Session::open(&SqliteStore, &path).unwrap_or_else(|e| panic!("esquema {version}: {e}"));
        assert_eq!(back.doc().versions, s.doc().versions, "esquema {version}: versiones");
        assert_eq!(back.doc().sheet, s.doc().sheet, "esquema {version}: campos y columnas de la hoja");
        assert_eq!(back.doc().budget, s.doc().budget, "esquema {version}: la hoja, con sus valores");
        assert_eq!(direct(&back), direct(&s), "esquema {version}: costo directo de la obra y de cada versión");
        back.save(&SqliteStore).unwrap();
        assert_eq!(user_version(&path), latest_version(FileKind::Project));
        assert_eq!(rows_as_in(&old, &path, &tables), rows_as_in(&old, &old, &tables), "esquema {version}");
        assert_eq!(Session::open(&SqliteStore, &path).unwrap().doc(), back.doc());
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
