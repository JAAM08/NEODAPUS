//! Bibliotecas de referencia: crearlas, editarlas con las operaciones de los catálogos,
//! registrarlas y reconocerlas (`docs/PLAN_M1.2.6.md`, paso 2; decisiones 1, 3 y 9 de la
//! bitácora D‑150).

mod copia_datos;

use std::path::{Path, PathBuf};

use copia_datos::*;
use neodapus_app::command::Command;
use neodapus_app::libraries::{Added, Registry, State, state};
use neodapus_app::{AppError, LibraryDocument, LibraryStore, ProjectStore, Session, ids};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteStore, file_kind};
use rusqlite::Connection;
use rust_decimal_macros::dec;

const LIBS: &SqliteLibraryStore = &SqliteLibraryStore;

fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn named(name: &str) -> LibraryDocument {
    LibraryDocument { info: LibraryInfo { name: name.into(), description: String::new() }, ..Default::default() }
}

fn create(d: &tempfile::TempDir, name: &str) -> Session {
    Session::create_library(LIBS, &d.path().join(format!("{name}.neodapuslib")), &named(name)).unwrap()
}

fn material(code: &str) -> Resource {
    Resource { price: Some(price(Some(dec!(10)), None, 10)), ..res(K::Material, code, "m") }
}

fn saved(path: &Path) -> LibraryDocument {
    LibraryStore::open(LIBS, path).unwrap().doc
}

fn why<T: std::fmt::Debug>(r: Result<T, AppError>) -> String {
    r.unwrap_err().to_string()
}

// ---------------------------------------------------------------- crear y editar

#[test]
fn a_library_is_edited_with_the_same_operations_and_the_same_undo() {
    let d = dir();
    let mut s = create(&d, "Precios");
    let path = s.path().unwrap().to_path_buf();
    assert!(s.is_library() && !s.is_dirty() && s.title() == "Precios");
    assert_eq!(file_kind(&path).unwrap(), Some(FileKind::Library));
    // Lo mismo que en una obra: familia, proveedor, recurso, precio nuevo y cotización.
    let f = family(&mut s, None, "Eléctrico");
    let p = supplier(&mut s, "Condumex");
    let id = add(&mut s, Resource { family: Some(f), supplier: Some(p), ..material("C-1") });
    assert!(s.is_dirty());
    s.save_library(LIBS).unwrap();
    assert!(!s.is_dirty());
    assert_eq!(saved(&path).catalog, s.doc().catalog);
    let mut r = s.doc().catalog.resources.get(id).unwrap().clone();
    r.price = Some(price(Some(dec!(12.5)), None, 20));
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    s.save_library(LIBS).unwrap();
    let cost = |s: &Session| s.doc().catalog.resources.get(id).unwrap().national_cost().0;
    assert_eq!((cost(&s), s.doc().catalog.prices.of(id).unwrap().records().len()), (dec!(12.5), 2));
    // Deshacer algo ya guardado no borra el historial (RN‑20) y se guarda igual.
    s.undo().unwrap();
    assert_eq!((cost(&s), s.is_dirty()), (dec!(10), true));
    s.save_library(LIBS).unwrap();
    assert!(s.doc().catalog.prices.of(id).unwrap().records().len() >= 2);
    let again = Session::open_library(LIBS, &path).unwrap();
    assert_eq!(again.doc().catalog, s.doc().catalog);
    assert!(!again.is_dirty() && again.issues().is_empty(), "{:?}", again.issues());
    assert_eq!(again.library_uid(), s.library_uid());
}

#[test]
fn a_library_has_no_sheet_no_versions_no_links_and_only_its_name() {
    let d = dir();
    let mut s = create(&d, "Precios");
    let before = s.doc().clone();
    let node = BudgetNode::concept("1", "Concepto", "m", Quantity(dec!(1)), Money(dec!(1)));
    let origin = ResourceOrigin {
        library_file_uid: ids::new_uid(),
        library_name: "Otra".into(),
        origin_uid: ids::new_uid(),
        copied_at: now(),
        copied_national: None,
        copied_foreign: None,
        copied_price_date: None,
    };
    let mut info = before.info.clone();
    info.client.name = "Alguien".into();
    let bad = [
        Command::Insert { parent: None, index: None, node },
        Command::SetSheet(Box::default()),
        Command::SetProjectInfo(Box::new(info)),
        Command::SetProjectInfo(Box::new(ProjectInfo { name: " ".into(), ..before.info.clone() })),
        Command::AddResource { resource: Box::new(Resource { origin: Some(origin), ..material("L") }), at: now() },
    ];
    for cmd in bad {
        // Tampoco dentro de un lote, ni en parte.
        let good = Command::AddFamily { parent: None, name: "Se queda fuera".into() };
        let batch = Command::Batch { label: "lote".into(), commands: vec![good, cmd.clone()] };
        for c in [cmd, batch] {
            let label = c.label();
            assert!(matches!(s.execute(c), Err(AppError::Invalid(_))), "{label}");
        }
    }
    assert!(*s.doc() == before && !s.is_dirty() && !s.history().can_undo());
    assert!(s.doc().budget.is_empty());
    // El nombre y la descripción sí, y se deshacen.
    let info = ProjectInfo { name: "Precios 2026".into(), description: "Bajío".into(), ..before.info.clone() };
    s.execute(Command::SetProjectInfo(Box::new(info))).unwrap();
    s.save_library(LIBS).unwrap();
    let path = s.path().unwrap().to_path_buf();
    assert_eq!(saved(&path).info, LibraryInfo { name: "Precios 2026".into(), description: "Bajío".into() });
    s.undo().unwrap();
    assert_eq!(s.title(), "Precios");
}

/// Las columnas son de la obra: en una biblioteca se pueden mover, pero no se guardan ni
/// dejan algo pendiente.
#[test]
fn columns_leave_nothing_to_save() {
    let d = dir();
    let mut s = create(&d, "Precios");
    let list = ResourceList::Kind(K::Material);
    let mut columns = s.doc().resource_columns.of(list);
    columns[0].width = Some(333);
    let change = Command::SetResourceColumns { list, columns };
    s.execute(change.clone()).unwrap();
    assert!(!s.is_dirty());
    add(&mut s, material("A"));
    assert!(s.is_dirty());
    s.undo().unwrap();
    assert!(!s.is_dirty(), "queda la columna, que no cuenta");
    s.redo().unwrap();
    s.save_library(LIBS).unwrap();
    s.execute(change).unwrap();
    assert!(!s.is_dirty());
    s.undo().unwrap();
    s.undo().unwrap();
    assert!(s.is_dirty(), "se deshizo un alta ya guardada");
    // En una obra siguen contando.
    let mut o = project("O", "MXN", ("MXN", dec!(1)), None);
    o.save_as(&SqliteStore, &d.path().join("o.neodapus")).unwrap();
    let mut columns = o.doc().resource_columns.of(list);
    columns[0].width = Some(333);
    o.execute(Command::SetResourceColumns { list, columns }).unwrap();
    assert!(o.is_dirty());
}

#[test]
fn a_new_library_never_replaces_a_file() {
    let d = dir();
    let taken = d.path().join("obra.neodapuslib");
    std::fs::write(&taken, "algo importante").unwrap();
    assert!(why(Session::create_library(LIBS, &taken, &named("X"))).contains("elija otro nombre"));
    // Ni si aparece después de elegir el nombre: el archivo se crea de forma exclusiva.
    assert!(LibraryStore::create(LIBS, &taken, &named("X")).is_err());
    assert_eq!(std::fs::read(&taken).unwrap(), b"algo importante");
    // Un error al escribirla no deja un archivo a medias que después estorbe.
    let mut broken = named("X");
    broken.catalog.resources = ResourceCatalog::from_stored(
        vec![Resource { id: ResourceId(1), family: Some(99), ..material("A") }],
        Default::default(),
    )
    .unwrap();
    let half = d.path().join("a medias.neodapuslib");
    assert!(LibraryStore::create(LIBS, &half, &broken).is_err() && !half.exists());
    let mut s = create(&d, "A");
    let old = s.library_uid().unwrap().to_string();
    assert!(why(s.save_library_as(LIBS, &taken)).contains("elija otro nombre"));
    assert_eq!(std::fs::read(&taken).unwrap(), b"algo importante");
    // Si no se puede crear, no deja un archivo a medias.
    let nowhere = d.path().join("no").join("existe.neodapuslib");
    assert!(Session::create_library(LIBS, &nowhere, &named("X")).is_err() && !nowhere.exists());
    let nameless = d.path().join("sin nombre.neodapuslib");
    assert!(why(Session::create_library(LIBS, &nameless, &named(" "))).contains("no tiene nombre"));
    assert!(!nameless.exists());
    // Con otro nombre es otra biblioteca: tiene su propia identidad.
    add(&mut s, material("A"));
    let (first, copy) = (s.path().unwrap().to_path_buf(), d.path().join("copia.neodapuslib"));
    s.save_library_as(LIBS, &copy).unwrap();
    assert_ne!(s.library_uid().unwrap(), old);
    assert_eq!((s.path(), s.is_dirty()), (Some(copy.as_path()), false));
    assert_eq!(saved(&copy).catalog.resources.len(), 1);
    assert!(saved(&first).catalog.resources.is_empty(), "la primera queda como estaba");
    // Y se sigue guardando en la nueva.
    add(&mut s, material("B"));
    s.save_library(LIBS).unwrap();
    assert_eq!(saved(&copy).catalog.resources.len(), 2);
}

/// Un archivo nunca se abre ni se guarda como lo que no es.
#[test]
fn projects_and_libraries_do_not_mix() {
    let d = dir();
    let mut lib = create(&d, "A");
    let lib_path = lib.path().unwrap().to_path_buf();
    let mut o = project("Obra", "MXN", ("MXN", dec!(1)), None);
    let obra_path = d.path().join("obra.neodapus");
    o.save_as(&SqliteStore, &obra_path).unwrap();
    assert!(why(Session::open(&SqliteStore, &lib_path)).contains("ábrala desde Insumos › Biblioteca"));
    assert!(why(Session::open_library(LIBS, &obra_path)).contains("es una obra"));
    let bytes = (std::fs::read(&lib_path).unwrap(), std::fs::read(&obra_path).unwrap());
    for r in [lib.save(&SqliteStore).map(drop), lib.save_as(&SqliteStore, &d.path().join("x.neodapus"))] {
        assert!(why(r).contains("es una biblioteca"));
    }
    assert!(o.save_library(LIBS).is_err() && o.save_library_as(LIBS, &d.path().join("y.neodapuslib")).is_err());
    assert!(!d.path().join("x.neodapus").exists() && !d.path().join("y.neodapuslib").exists());
    assert_eq!((std::fs::read(&lib_path).unwrap(), std::fs::read(&obra_path).unwrap()), bytes);
    // Por el contenido, aunque la extensión diga otra cosa.
    let odd = d.path().join("rara.neodapus");
    std::fs::copy(&lib_path, &odd).unwrap();
    assert_eq!(file_kind(&odd).unwrap(), Some(FileKind::Library));
    assert!(Session::open_library(LIBS, &odd).unwrap().issues().iter().any(|i| i.message.contains("extensión")));
    assert_eq!(file_kind(&obra_path).unwrap(), Some(FileKind::Project));
    let text = d.path().join("texto.neodapuslib");
    std::fs::write(&text, "esto no es una base de datos, solo texto de relleno para que sea largo").unwrap();
    assert!(file_kind(&text).is_err() && Session::open_library(LIBS, &text).is_err());
    let empty = d.path().join("vacia.neodapuslib");
    std::fs::write(&empty, "").unwrap();
    assert_eq!(file_kind(&empty).unwrap(), None);
    assert!(why(Session::open_library(LIBS, &empty)).contains("no contiene datos de una biblioteca"));
    assert!(LIBS.identity(&empty).unwrap_err().0.contains("no contiene datos de una biblioteca"));
}

// ---------------------------------------------------------------- guardar cuando algo falla

#[test]
fn two_sessions_never_overwrite_each_other() {
    let d = dir();
    let mut a = create(&d, "A");
    let path = a.path().unwrap().to_path_buf();
    let mut b = Session::open_library(LIBS, &path).unwrap();
    add(&mut a, material("DE-A"));
    add(&mut b, material("DE-B"));
    a.save_library(LIBS).unwrap();
    let kept = saved(&path);
    let e = why(b.save_library(LIBS));
    assert!(e.contains("otra sesión modificó este archivo") && e.contains("recursos"), "{e}");
    assert_eq!(saved(&path), kept);
    assert!(b.is_dirty() && b.doc().catalog.resources.find_code(K::Material, "DE-B").is_some());
    // Lo suyo se puede salvar en otra biblioteca.
    b.save_library_as(LIBS, &d.path().join("b.neodapuslib")).unwrap();
    assert_eq!(saved(&path), kept);
}

#[test]
fn a_failed_save_leaves_the_file_and_the_work_as_they_were() {
    let d = dir();
    let mut s = create(&d, "A");
    let path = s.path().unwrap().to_path_buf();
    add(&mut s, material("UNO"));
    s.save_library(LIBS).unwrap();
    add(&mut s, material("DOS"));
    // Ocupado por otro programa.
    let c = Connection::open(&path).unwrap();
    c.execute_batch("BEGIN EXCLUSIVE").unwrap();
    assert!(s.save_library(LIBS).is_err() && s.is_dirty());
    c.execute_batch("ROLLBACK").unwrap();
    drop(c);
    // Borrado: no se vuelve a crear a medias, y lo hecho sigue aquí.
    let aside = d.path().join("aparte");
    std::fs::rename(&path, &aside).unwrap();
    assert!(why(s.save_library(LIBS)).contains("ya no está el archivo") && !path.exists());
    std::fs::rename(&aside, &path).unwrap();
    s.save_library(LIBS).unwrap();
    assert_eq!(saved(&path).catalog, s.doc().catalog);
}

/// Decisión 3: una biblioteca de una versión más nueva se rechaza y no cambia.
#[test]
fn a_newer_library_is_rejected_untouched() {
    let d = dir();
    let s = create(&d, "A");
    let path = s.path().unwrap().to_path_buf();
    let c = Connection::open(&path).unwrap();
    let v: i32 = c.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    c.pragma_update(None, "user_version", v + 1).unwrap();
    drop(c);
    let bytes = std::fs::read(&path).unwrap();
    let text = "versión más reciente del programa";
    assert!(why(Session::open_library(LIBS, &path)).contains(text));
    assert!(LIBS.identity(&path).unwrap_err().0.contains(text));
    assert!(Registry::default().add(LIBS, &path).unwrap_err().contains(text));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

// ---------------------------------------------------------------- registrar y reconocer

fn file(d: &tempfile::TempDir, name: &str) -> PathBuf {
    d.path().join(format!("{name}.neodapuslib"))
}

#[test]
fn libraries_are_registered_by_identity_and_the_first_is_active() {
    let d = dir();
    let (a, b) = (create(&d, "A"), create(&d, "B"));
    let (a_uid, b_uid) = (a.library_uid().unwrap().to_string(), b.library_uid().unwrap().to_string());
    let mut r = Registry::default();
    assert!(r.active().is_none());
    assert_eq!(r.add(LIBS, &file(&d, "A")).unwrap(), Added::New(a_uid.clone()));
    assert_eq!(r.add(LIBS, &file(&d, "B")).unwrap(), Added::New(b_uid.clone()));
    // La misma ruta escrita de otra forma es el mismo archivo.
    let odd = d.path().join(".").join("A.neodapuslib");
    assert_eq!(r.add(LIBS, &odd).unwrap(), Added::Already(a_uid.clone()));
    assert_eq!((r.entries().len(), r.active().unwrap().name.as_str()), (2, "A"));
    r.set_active(Some(&b_uid));
    assert_eq!(r.active().unwrap().file_uid, b_uid);
    // Una que no está en la lista no puede ser la activa.
    r.set_active(Some("otra"));
    assert!(r.active().is_none());
    r.set_active(Some(&b_uid));
    assert_eq!(r.forget(&b_uid).unwrap().path, file(&d, "B"));
    assert!(r.active().is_none() && file(&d, "B").exists(), "quitarla de la lista no borra el archivo");
    // Una obra no se registra.
    let mut o = project("Obra", "MXN", ("MXN", dec!(1)), None);
    o.save_as(&SqliteStore, &d.path().join("o.neodapus")).unwrap();
    assert!(r.add(LIBS, &d.path().join("o.neodapus")).unwrap_err().contains("es una obra"));
    assert_eq!(r.entries().len(), 1);
}

/// Decisión 9: una copia hecha en el Explorador tiene la misma identidad. Se enseñan los dos
/// archivos y nada cambia hasta que se elija.
#[test]
fn a_copied_file_is_shown_beside_the_registered_one() {
    let d = dir();
    let mut a = create(&d, "A");
    let uid = a.library_uid().unwrap().to_string();
    add(&mut a, material("UNO"));
    a.save_library(LIBS).unwrap();
    let mut r = Registry::default();
    r.add(LIBS, &file(&d, "A")).unwrap();
    std::fs::copy(file(&d, "A"), file(&d, "A - copia")).unwrap();
    add(&mut a, material("DOS"));
    a.save_library(LIBS).unwrap();
    let before = (r.clone(), std::fs::read(file(&d, "A")).unwrap(), std::fs::read(file(&d, "A - copia")).unwrap());
    let Added::Collision(c) = r.add(LIBS, &file(&d, "A - copia")).unwrap() else { panic!("no se detectó") };
    assert_eq!((&c.known.path, c.known.resources), (&file(&d, "A"), Some(2)));
    assert_eq!((&c.other.path, c.other.resources), (&file(&d, "A - copia"), Some(1)));
    assert!(c.known.modified.is_some() && c.other.modified.is_some() && c.known.problem.is_none());
    let now = (r.clone(), std::fs::read(file(&d, "A")).unwrap(), std::fs::read(file(&d, "A - copia")).unwrap());
    assert_eq!(now, before);
    // Elegir la otra solo cambia el archivo registrado.
    r.relocate(LIBS, &uid, &file(&d, "A - copia")).unwrap();
    assert_eq!((r.entries().len(), &r.active().unwrap().path), (1, &file(&d, "A - copia")));
}

#[test]
fn a_moved_library_is_found_by_its_identity() {
    let d = dir();
    let uid = create(&d, "A").library_uid().unwrap().to_string();
    let mut r = Registry::default();
    r.add(LIBS, &file(&d, "A")).unwrap();
    assert!(matches!(state(LIBS, r.get(&uid).unwrap()), State::Ready(id) if id.info.name == "A"));
    std::fs::rename(file(&d, "A"), file(&d, "movida")).unwrap();
    assert_eq!(state(LIBS, r.get(&uid).unwrap()), State::Missing);
    // Encontrarla también pregunta: la registrada se enseña como que ya no está.
    let Added::Collision(c) = r.add(LIBS, &file(&d, "movida")).unwrap() else { panic!("no se detectó") };
    assert_eq!((c.known.problem.as_deref(), c.known.name.as_str()), (Some("no se encuentra en esa ruta"), "A"));
    // Otra biblioteca en su lugar no la sustituye.
    create(&d, "B");
    std::fs::rename(file(&d, "B"), file(&d, "A")).unwrap();
    assert!(matches!(state(LIBS, r.get(&uid).unwrap()), State::Replaced(id) if id.info.name == "B"));
    let before = r.clone();
    assert!(r.relocate(LIBS, &uid, &file(&d, "A")).unwrap_err().contains("es otra biblioteca"));
    assert_eq!(r, before);
    r.relocate(LIBS, &uid, &file(&d, "movida")).unwrap();
    assert!(matches!(state(LIBS, r.get(&uid).unwrap()), State::Ready(_)));
    std::fs::write(file(&d, "movida"), vec![7; 9000]).unwrap();
    assert!(matches!(state(LIBS, r.get(&uid).unwrap()), State::Unreadable(_)));
}

/// La identidad se lee sin tocar el archivo y sin revisar su contenido.
#[test]
fn reading_a_library_never_changes_it() {
    let d = dir();
    let mut s = create(&d, "A");
    add(&mut s, material("UNO"));
    s.save_library(LIBS).unwrap();
    let path = s.path().unwrap();
    let bytes = std::fs::read(path).unwrap();
    let id = LIBS.identity(path).unwrap();
    let whole = LibraryStore::open(LIBS, path).unwrap();
    assert_eq!((id.file_uid, id.token, id.info, id.resources), (whole.file_uid, whole.token, whole.doc.info, 1));
    assert_eq!(std::fs::read(path).unwrap(), bytes);
    assert!(SqliteStore.peek(path).is_err());
}

/// Una biblioteca se redondea como lo hace el programa por omisión (decisión 10), y al
/// abrirla se revisa su historial igual que el de una obra.
#[test]
fn a_library_opens_with_the_usual_rounding_and_its_history_checked() {
    let d = dir();
    let mut s = create(&d, "A");
    let id = add(&mut s, material("A"));
    s.save_library(LIBS).unwrap();
    assert_eq!(s.doc().info.rounding, RoundingPolicy::default());
    let path = s.path().unwrap().to_path_buf();
    let conn = Connection::open(&path).unwrap();
    let flags =
        rusqlite::functions::FunctionFlags::SQLITE_UTF8 | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC;
    conn.create_scalar_function("neodapus_norm", 1, flags, |c| Ok(norm_v1(&c.get::<String>(0)?))).unwrap();
    conn.execute("UPDATE resource SET cost_national = '77.70'", []).unwrap();
    drop(conn);
    let mut s = Session::open_library(LIBS, &path).unwrap();
    assert_eq!(s.doc().info.rounding, RoundingPolicy::default());
    assert!(s.notices().iter().any(|n| n.contains("se agregó un registro de corrección")), "{:?}", s.notices());
    assert!(s.is_dirty(), "la corrección queda por guardar");
    let last = s.doc().catalog.prices.of(id).unwrap().records().last().unwrap().clone();
    assert_eq!(last.price.and_then(|p| p.captured.national), Some(Money(dec!(77.70))));
    s.save_library(LIBS).unwrap();
    assert!(Session::open_library(LIBS, &path).unwrap().notices().is_empty());
}
