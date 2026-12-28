//! Columnas de las listas de recursos (esquema 8, M1.2.4): se guardan con la obra, y
//! llegar a ese esquema no cambia nada más.

use neodapus_app::{Command, ProjectDocument, ProjectStore, Session};
use neodapus_domain::*;

use crate::SqliteStore;
use crate::testkit::*;
use crate::tests_catalog2::{base_of, lines, sample};
use crate::tests_in_place::check_file;
use crate::tests_migration::user_version;

const MATERIALS: ResourceList = ResourceList::Kind(ResourceKind::Material);

/// Otro orden, una columna oculta, un índice a la vista y un ancho.
fn arranged(list: ResourceList) -> Vec<ResourceColumnSpec> {
    let mut c = ResourceColumns::initial(list);
    let at = |c: &[ResourceColumnSpec], x| c.iter().position(|s| s.column == x).unwrap();
    let i = at(&c, ResourceColumn::Unit);
    c[i].visible = false;
    let i = at(&c, ResourceColumn::Index(3));
    c[i].visible = true;
    let i = at(&c, ResourceColumn::FinalCost);
    c[i].width = Some(177);
    let last = c.remove(i);
    c.insert(0, last);
    c
}

fn content(path: &std::path::Path) -> Dump {
    let mut d = dump_file(path);
    without_v4(&mut d);
    d.get_mut("app_meta").unwrap().retain(|r| !r.contains("«save_token»"));
    d
}

#[test]
fn a_project_of_schema_7_only_gains_its_new_columns_and_table() {
    let (_dir, path, expected) = sample("esquema-7", "neodapus");
    assert_eq!(user_version(&path), 7);
    let (original, before) = (std::fs::read(&path).unwrap(), content(&path));
    let base = base_of(&path);
    assert_eq!(std::fs::read(&path).unwrap(), original, "abrir no cambia el archivo");
    let s = Session::from_document(base.doc.clone(), None);
    assert_eq!(format!("costo_directo\t{}\n{}", s.totals().direct_cost.0, lines(&base.doc.catalog)), expected);
    assert_eq!(base.doc.resource_columns, ResourceColumns::default());

    // Interrumpida a la mitad, el archivo queda como estaba.
    crate::tests_recovery::crash_while_saving(&path, "actualización");
    let base = base_of(&path);
    assert_eq!((user_version(&path), std::fs::read(&path).unwrap() == original), (7, true));

    let report = SqliteStore.save_changes(&path, Some(&base), &base.doc).unwrap();
    assert_eq!((report.incremental, report.rows_written, user_version(&path)), (true, 0, 9));
    let mut after = content(&path);
    assert_eq!(after.remove("resource_column"), Some(Vec::new()));
    assert!(after == before, "ningún valor de ninguna tabla cambió");
    check_file(&path, &base.doc);
}

#[test]
fn columns_are_kept_when_saving_closing_and_opening() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("columnas.neodapus");
    let mut s = Session::from_document(neodapus_app::demo::demo_document(), None);
    s.save_as(&SqliteStore, &path).unwrap();
    let costs = s.totals().direct_cost;
    for list in [MATERIALS, ResourceList::All] {
        s.execute(Command::SetResourceColumns { list, columns: arranged(list) }).unwrap();
    }
    assert!(s.is_dirty());
    s.save(&SqliteStore).unwrap();
    let r = s.last_save().unwrap();
    let written = arranged(MATERIALS).len() + arranged(ResourceList::All).len();
    assert_eq!((r.incremental, r.rows_written), (true, written), "solo las columnas");
    let back = Session::open(&SqliteStore, &path).unwrap();
    assert_eq!(back.doc(), s.doc());
    assert_eq!(back.doc().resource_columns.of(MATERIALS), arranged(MATERIALS));
    assert_eq!(back.doc().resource_columns.of(ResourceList::Kind(ResourceKind::Tool)).len(), 19);
    assert_eq!(back.totals().direct_cost, costs, "el costo directo no se mueve");
    check_file(&path, s.doc());

    // Restablecer deja la tabla vacía, y deshacer regresa las anteriores.
    for list in [MATERIALS, ResourceList::All] {
        s.execute(Command::SetResourceColumns { list, columns: ResourceColumns::initial(list) }).unwrap();
    }
    s.save(&SqliteStore).unwrap();
    assert!(dump_file(&path)["resource_column"].is_empty());
    s.undo().unwrap();
    s.undo().unwrap();
    s.save(&SqliteStore).unwrap();
    assert_eq!(SqliteStore.load(&path).unwrap().resource_columns.of(MATERIALS), arranged(MATERIALS));
}

#[test]
fn altered_columns_are_refused_with_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("alterada.neodapus");
    let mut doc = neodapus_app::demo::demo_document();
    doc.resource_columns.set(MATERIALS, arranged(MATERIALS)).unwrap();
    SqliteStore.save(&path, &doc).unwrap();
    let cases = [
        ("UPDATE resource_column SET key = 'inventada' WHERE key = 'unidad'", "no se conoce la columna «inventada»"),
        ("UPDATE resource_column SET list = 'otra'", "lista desconocida «otra»"),
        ("DELETE FROM resource_column WHERE key = 'unidad'", "falta la columna «Unidad»"),
        ("UPDATE resource_column SET visible = 0 WHERE key = 'clave'", "no se puede ocultar"),
        ("UPDATE resource_column SET width = 5 WHERE key = 'clave'", "fuera de rango"),
        ("UPDATE resource_column SET width = -5 WHERE key = 'clave'", "ancho inválido"),
    ];
    for (sql, reason) in cases {
        let copy = dir.path().join("copia.neodapus");
        std::fs::copy(&path, &copy).unwrap();
        external(&copy).execute_batch(sql).unwrap();
        let e = SqliteStore.load(&copy).unwrap_err().0;
        assert!(e.contains(reason), "{sql}: {e}");
    }
}

/// P‑22: el acomodo dañado no deja fuera la obra. Se abre con el inicial y un aviso, el
/// archivo queda byte por byte igual y los precios son los mismos; con un precio dañado
/// sigue sin abrir.
#[test]
fn damaged_columns_open_with_the_initial_ones_and_a_notice() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("alterada.neodapus");
    let mut doc = neodapus_app::demo::demo_document();
    doc.resource_columns.set(MATERIALS, arranged(MATERIALS)).unwrap();
    SqliteStore.save(&path, &doc).unwrap();
    external(&path).execute_batch("UPDATE resource_column SET key = 'inventada' WHERE key = 'unidad'").unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    assert_eq!(s.doc().resource_columns, ResourceColumns::default());
    assert!(!s.is_dirty() && s.notices().iter().any(|n| n.contains("inventada")), "{:?}", s.notices());
    let same = ProjectDocument { resource_columns: ResourceColumns::default(), ..doc.clone() };
    assert_eq!(s.doc(), &same);
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "abrir no escribe");
    // Acomodar las columnas y guardar lo corrige.
    let columns = arranged(MATERIALS);
    s.execute(Command::SetResourceColumns { list: MATERIALS, columns }).unwrap();
    s.save(&SqliteStore).unwrap();
    assert_eq!(SqliteStore.load(&path).unwrap(), doc);
    // Con las columnas y además un precio dañados, sigue sin abrir.
    let sql =
        "UPDATE resource_column SET list = 'otra'; UPDATE resource SET cost_national = 'x' WHERE code = 'MAT-001'";
    tamper(&path, sql);
    assert!(Session::open(&SqliteStore, &path).is_err(), "lo demás se comprueba igual");
}

/// R‑04: aunque la tabla falte o haya perdido un campo, la obra abre, avisa, y al acomodar
/// las columnas y guardar queda como la de una obra nueva.
#[test]
fn a_lost_table_of_columns_is_made_again_on_save() {
    let dir = tempfile::tempdir().unwrap();
    let clean = dir.path().join("buena.neodapus");
    let mut doc = neodapus_app::demo::demo_document();
    SqliteStore.save(&clean, &doc).unwrap();
    let shape = |p: &std::path::Path| -> Vec<String> {
        let c = external(p);
        let mut q = c.prepare("SELECT sql FROM sqlite_master WHERE tbl_name = 'resource_column'").unwrap();
        q.query_map([], |r| r.get::<_, Option<String>>(0)).unwrap().map(|x| x.unwrap().unwrap_or_default()).collect()
    };
    doc.resource_columns.set(MATERIALS, arranged(MATERIALS)).unwrap();
    for (i, damage) in [
        "DROP TABLE resource_column",
        "ALTER TABLE resource_column DROP COLUMN width",
        "ALTER TABLE resource_column RENAME COLUMN key TO otra",
    ]
    .into_iter()
    .enumerate()
    {
        let path = dir.path().join(format!("{i}.neodapus"));
        std::fs::copy(&clean, &path).unwrap();
        external(&path).execute_batch(damage).unwrap();
        let mut s = Session::open(&SqliteStore, &path).unwrap();
        assert_eq!(s.notices().len(), 1, "{damage}: {:?}", s.notices());
        s.execute(Command::SetResourceColumns { list: MATERIALS, columns: arranged(MATERIALS) }).unwrap();
        s.save(&SqliteStore).unwrap_or_else(|e| panic!("{damage}: {e}"));
        assert_eq!(SqliteStore.load(&path).unwrap(), doc, "{damage}");
        assert_eq!(shape(&path), shape(&clean), "{damage}: la misma tabla que en una obra nueva");
        assert!(Session::open(&SqliteStore, &path).unwrap().notices().is_empty(), "{damage}");
    }
}

/// Eliminar una familia con recursos los mueve, y se deshace igual después de guardar.
#[test]
fn families_removed_and_merged_are_saved_and_return_after_saving() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("familias.neodapus");
    let mut s = Session::from_document(neodapus_app::demo::demo_document(), None);
    let now = at(5);
    let id = |s: &Session, n: &str| s.doc().catalog.families.find(None, n).unwrap();
    let electric = id(&s, "Eléctrico");
    s.execute(Command::AddFamily { parent: Some(electric), name: "Cable".into() }).unwrap();
    let cable = s.doc().catalog.families.find(Some(electric), "Cable").unwrap();
    let some: Vec<ResourceId> =
        s.doc().catalog.resources.all().iter().filter(|r| r.family == Some(electric)).map(|r| r.id).take(2).collect();
    s.execute(neodapus_app::families::assign(&s.doc().catalog, &some, Some(cable), now).unwrap()).unwrap();
    s.save_as(&SqliteStore, &path).unwrap();
    let before = s.doc().clone();
    let other = s.doc().catalog.families.children(None).into_iter().find(|f| f.id != electric).unwrap().id;

    for step in ["eliminar", "fusionar"] {
        let c = &s.doc().catalog;
        let cmd = match step {
            "eliminar" => neodapus_app::families::remove(c, electric, Some(other), now),
            _ => neodapus_app::families::merge(c, electric, other, now),
        };
        s.execute(cmd.unwrap()).unwrap();
        assert!(s.doc().catalog.families.get(electric).is_none());
        assert_eq!(s.doc().catalog.resources.len(), before.catalog.resources.len());
        s.save(&SqliteStore).unwrap();
        assert!(s.last_save().unwrap().incremental, "{step}");
        check_file(&path, s.doc());
        s.undo().unwrap();
        s.save(&SqliteStore).unwrap();
        check_file(&path, s.doc());
        let c = &s.doc().catalog;
        assert_eq!(c.resources, before.catalog.resources, "{step}: cada recurso con su familia");
        assert_eq!(c.families.all(), before.catalog.families.all(), "{step}: con sus identificadores");
    }
}

/// Si otra sesión cambió las columnas o las familias, guardar encima se rechaza y lo dice.
#[test]
fn another_sessions_columns_and_families_are_not_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dos.neodapus");
    let mut s = Session::from_document(neodapus_app::demo::demo_document(), None);
    s.save_as(&SqliteStore, &path).unwrap();
    let original = std::fs::read(&path).unwrap();
    let columns = || Command::SetResourceColumns { list: MATERIALS, columns: arranged(MATERIALS) };
    let family = || Command::AddFamily { parent: None, name: "Nueva".into() };
    for (theirs, mine, named) in [(columns(), family(), "columnas de los catálogos"), (family(), columns(), "famili")]
    {
        std::fs::write(&path, &original).unwrap();
        let mut a = Session::open(&SqliteStore, &path).unwrap();
        let mut b = Session::open(&SqliteStore, &path).unwrap();
        b.execute(theirs).unwrap();
        b.save(&SqliteStore).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        a.execute(mine).unwrap();
        let kept = a.doc().clone();
        let e = a.save(&SqliteStore).unwrap_err().to_string();
        assert!(e.contains("otra sesión modificó este archivo") && e.contains(named), "{e}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "el archivo no cambia");
        assert_eq!((a.doc(), a.is_dirty()), (&kept, true), "lo propio sigue en la sesión");
    }
}

/// Una obra que acomodó sus columnas en M1.2.4 no trae la del proveedor: abre sin aviso,
/// con su acomodo de siempre y la columna nueva oculta al final. Que falte otra sigue
/// siendo un daño.
#[test]
fn columns_arranged_before_the_supplier_column_stay_as_they_were() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("m124.neodapus");
    let mut doc = neodapus_app::demo::demo_document();
    doc.resource_columns.set(MATERIALS, arranged(MATERIALS)).unwrap();
    SqliteStore.save(&path, &doc).unwrap();
    external(&path).execute_batch("DELETE FROM resource_column WHERE key = 'proveedor'").unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    assert!(s.notices().is_empty() && !s.is_dirty(), "{:?}", s.notices());
    let mut expected = arranged(MATERIALS);
    expected.retain(|c| c.column != ResourceColumn::Supplier);
    let got = s.doc().resource_columns.of(MATERIALS);
    assert_eq!(got[..got.len() - 1], expected);
    let last = ResourceColumnSpec { column: ResourceColumn::Supplier, visible: false, width: None };
    assert_eq!(got.last(), Some(&last));
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "abrir no escribe");
    // Guardar otra cosa no choca con lo que leyó, y mostrar la columna se conserva.
    let mut columns = got.clone();
    columns.last_mut().unwrap().visible = true;
    s.execute(Command::SetResourceColumns { list: MATERIALS, columns: columns.clone() }).unwrap();
    s.save(&SqliteStore).unwrap();
    assert_eq!(SqliteStore.load(&path).unwrap().resource_columns.of(MATERIALS), columns);
    external(&path).execute_batch("DELETE FROM resource_column WHERE key IN ('proveedor', 'unidad')").unwrap();
    assert!(SqliteStore.load(&path).unwrap_err().0.contains("falta la columna «Unidad»"));
}
