//! Pruebas de recuperación del archivo de obra (SQLite).
//!
//! Un guardado se hace en una sola transacción con diario de reversión
//! (`journal_mode = DELETE`). Si el programa muere a la mitad (corte de luz,
//! cierre forzado), SQLite deja el diario «caliente» y la siguiente apertura
//! regresa el archivo a la versión anterior completa. Estas pruebas lo provocan
//! de verdad: un proceso hijo empieza a guardar, fuerza a SQLite a escribir
//! páginas en el archivo antes de confirmar y se termina con `abort()` (sin
//! destructores ni reversión ordenada).

use std::path::{Path, PathBuf};
use std::process::Command as Process;

use neodapus_app::demo::demo_document;
use neodapus_app::task::Control;
use neodapus_app::{ProjectDocument, ProjectStore, SavedBase};
use neodapus_domain::{BudgetNode, FileKind, Money, Quantity, Resource, ResourceKind};
use rust_decimal::Decimal;

use crate::SqliteStore;
use crate::fault::testing::{Fault, arm};
use crate::stored::Writing;
use crate::testkit::{add, dump_file, id_of, project, res, rich_catalog};

const ENV_FILE: &str = "NEODAPUS_CRASH_FILE";
const ENV_MODE: &str = "NEODAPUS_CRASH_MODE";

/// Obra distinta y grande: muchas páginas que escribir.
fn big_document() -> ProjectDocument {
    let mut doc = demo_document();
    doc.info.name = "Obra grande que nunca se terminó de guardar".into();
    let parent = doc.budget.roots()[0];
    for i in 0..600 {
        let n = BudgetNode::concept(
            format!("X-{i:04}"),
            format!("Concepto de relleno número {i} con una descripción larga para ocupar páginas del archivo"),
            "pza",
            Quantity(Decimal::from(i + 1)),
            Money(Decimal::new(12345 + i64::from(i), 2)),
        );
        doc.budget.insert(Some(parent), None, n).unwrap();
    }
    doc
}

/// Obra con 400 recursos cuyas claves están rotadas `shift` lugares; al rotar,
/// además se elimina uno y se da de alta otro.
fn keys(shift: usize) -> ProjectDocument {
    let mut c = rich_catalog(FileKind::Project);
    let ids: Vec<_> =
        (0..400).map(|i| add(&mut c, res(6000 + i, ResourceKind::Material, &format!("CORTE-{i:03}")))).collect();
    if shift > 0 {
        for pass in ["PASO", "CORTE"] {
            for (i, id) in ids.iter().enumerate() {
                let r = c.resources.get(*id).unwrap().clone();
                c.replace_resource(Resource { code: format!("{pass}-{:03}", (i + shift) % 400), ..r }).unwrap();
            }
        }
        c.remove_resource(id_of(&c, ResourceKind::Material, "L-MAT")).unwrap();
        add(&mut c, res(7000, ResourceKind::Material, "L-MAT"));
    }
    project(c)
}

/// Lo que hace el proceso hijo. Solo corre si la prueba lo lanza con las
/// variables de entorno; en una corrida normal se ignora.
#[test]
#[ignore = "lo lanza crash_during_save_keeps_previous_version en un proceso aparte"]
fn crash_helper() {
    let (Ok(file), Ok(mode)) = (std::env::var(ENV_FILE), std::env::var(ENV_MODE)) else { return };
    let mut conn = crate::testkit::conn(Path::new(&file));
    // Caché mínima: SQLite tiene que escribir páginas en el archivo de la obra
    // (después de asegurar el diario) antes de confirmar.
    conn.pragma_update(None, "cache_size", 1).unwrap();
    let tx = conn.transaction().unwrap();
    if mode == "actualización" {
        // Muere con el archivo ya convertido y sin confirmar.
        crate::migrations::migrate(&tx, FileKind::Project, &mut Default::default()).unwrap();
        std::process::abort();
    }
    if let Some(step) = mode.strip_prefix("catálogo, paso ") {
        // Muere dentro del guardado en sitio, justo después de ese paso.
        arm(Fault::Abort(step.parse().unwrap()));
        let (old, new, control) = (keys(0), keys(1), Control::new());
        let mut w = Writing::new(&control, &new.catalog);
        let _ = crate::catalog_write::write_changes(&tx, &old.catalog, &new.catalog, &mut w);
        unreachable!("la falla provocada termina el proceso");
    }
    let (big, control) = (big_document(), Control::new());
    let mut w = Writing::new(&control, &big.catalog);
    match mode.as_str() {
        "completo" => {
            SqliteStore::write(&tx, &big, "token-del-hijo", &mut w).unwrap();
        }
        _ => {
            crate::incremental::write_changes(&tx, &demo_document(), &big, &mut w).unwrap();
        }
    }
    // Corte a la mitad: no hay commit ni reversión ordenada.
    std::process::abort();
}

fn journal_of(path: &Path) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push("-journal");
    PathBuf::from(p)
}

pub(crate) fn crash_while_saving(path: &Path, mode: &str) {
    let before = std::fs::read(path).unwrap();
    let status = Process::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "tests_recovery::crash_helper", "--nocapture", "--test-threads=1"])
        .env(ENV_FILE, path)
        .env(ENV_MODE, mode)
        .status()
        .unwrap();
    assert!(!status.success(), "el proceso hijo debía terminar abruptamente");
    let journal = journal_of(path);
    assert!(journal.exists(), "debe quedar el diario caliente del guardado interrumpido");
    assert!(std::fs::metadata(&journal).unwrap().len() > 0);
    // El archivo quedó a medias: ya tiene páginas del guardado que no terminó.
    assert_ne!(std::fs::read(path).unwrap(), before, "el hijo debía alcanzar a escribir en el archivo");
}

#[test]
fn crash_during_save_keeps_previous_version() {
    for mode in ["completo", "incremental"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("corte.neodapus");
        let original = demo_document();
        SqliteStore.save(&path, &original).unwrap();

        crash_while_saving(&path, mode);

        // Abrir recupera la versión anterior completa, idéntica.
        let back = SqliteStore.load(&path).unwrap_or_else(|e| panic!("{mode}: {e}"));
        assert_eq!(back, original, "{mode}: la obra debe volver a la última versión guardada");
        assert!(!journal_of(&path).exists(), "{mode}: la recuperación consume el diario");
        // Y se puede seguir trabajando: el guardado siguiente funciona.
        let big = big_document();
        SqliteStore.save(&path, &big).unwrap();
        assert_eq!(SqliteStore.load(&path).unwrap(), big, "{mode}");
    }
}

#[test]
fn crash_inside_the_in_place_save_keeps_previous_version() {
    // §10 de M1.2: un corte del proceso después de poner las claves temporales
    // (paso 2) o de las altas (paso 4) deja el catálogo exactamente como estaba.
    for step in [2, 4] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("corte.neodapus");
        let original = keys(0);
        SqliteStore.save(&path, &original).unwrap();
        let tables = dump_file(&path);
        crash_while_saving(&path, &format!("catálogo, paso {step}"));
        assert_eq!(SqliteStore.load(&path).unwrap(), original, "paso {step}");
        assert_eq!(dump_file(&path), tables, "paso {step}: cada tabla");
        // El mismo guardado, sin el corte, termina.
        let base = SavedBase { doc: original, token: SqliteStore.save_token(&path).unwrap() };
        assert!(SqliteStore.save_changes(&path, Some(&base), &keys(1)).unwrap().incremental);
        assert_eq!(SqliteStore.load(&path).unwrap(), keys(1), "paso {step}");
    }
}

#[test]
fn crash_recovery_also_works_when_saving_next() {
    // Si después del corte lo primero que se hace es guardar (no abrir), el
    // guardado también parte de la versión recuperada y no de la mitad.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("corte2.neodapus");
    let mut original = demo_document();
    SqliteStore.save(&path, &original).unwrap();
    crash_while_saving(&path, "completo");
    original.info.name = "Guardada después del corte".into();
    SqliteStore.save(&path, &original).unwrap();
    assert_eq!(SqliteStore.load(&path).unwrap(), original);
}

#[test]
fn damaged_file_gives_clear_error_and_backup_restores_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dañada.neodapus");
    let backup = dir.path().join("respaldo.neodapus");
    let doc = big_document();
    SqliteStore.save(&path, &doc).unwrap();
    SqliteStore.backup(&path, &backup).unwrap();

    // Basura en medio de varias páginas de datos (no en el encabezado).
    let mut bytes = std::fs::read(&path).unwrap();
    let page = 4096;
    assert!(bytes.len() > 8 * page);
    for p in [3, 5, 7] {
        for b in &mut bytes[p * page + 8..p * page + 400] {
            *b = 0xA5;
        }
    }
    std::fs::write(&path, &bytes).unwrap();
    let err = SqliteStore.load(&path).unwrap_err();
    eprintln!("páginas dañadas: {err}");
    assert!(err.0.contains("dañado"), "{err}");
    assert!(err.0.contains("respaldo"), "{err}");

    // Archivo cortado (por ejemplo, una copia incompleta).
    std::fs::write(&path, &bytes[..bytes.len() / 3]).unwrap();
    let err = SqliteStore.load(&path).unwrap_err();
    eprintln!("archivo cortado: {err}");
    assert!(err.0.contains("dañado"), "{err}");

    // El respaldo está intacto y se abre igual que la obra original.
    assert_eq!(SqliteStore.load(&backup).unwrap(), doc);
}

#[test]
fn half_written_file_is_never_taken_for_an_empty_project() {
    // Un archivo vacío (0 bytes, como deja una copia que falló al empezar) no
    // se abre como obra vacía.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vacio.neodapus");
    std::fs::write(&path, b"").unwrap();
    let err = SqliteStore.load(&path).unwrap_err();
    assert!(err.0.contains("no contiene datos de obra"), "{err}");
}

fn sides(path: &Path) -> Vec<PathBuf> {
    let side = |s: &str| {
        let mut p = path.as_os_str().to_owned();
        p.push(s);
        PathBuf::from(p)
    };
    ["-journal", "-wal", "-shm"].map(side).into_iter().filter(|p| p.exists()).collect()
}

/// Lo que hay en una carpeta, para comprobar que no quede nada de más.
fn listing(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> =
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

/// Las tres maneras de poner un archivo en un lugar donde quedó un guardado a medias.
type Put = fn(&Path, &Path, &ProjectDocument) -> Result<(), String>;
const PUTS: [(&str, Put); 3] = [
    ("restaurar o respaldar", |backup, to, _| {
        neodapus_app::library::copy_archive(&SqliteStore, backup, to, &Control::new()).map(drop)
    }),
    ("«Guardar como»", |_, to, doc| {
        let mut s = neodapus_app::Session::from_document(doc.clone(), None);
        s.save_as(&SqliteStore, to).map_err(|e| e.to_string())
    }),
    ("guardar en ese archivo", |_, to, doc| SqliteStore.save(to, doc).map(drop).map_err(|e| e.0)),
];

/// Revisión 1 de M1.2.8: el diario de un guardado que se cortó pertenece al archivo que se
/// sustituye. Si se queda a su lado, SQLite lo aplica sobre el nuevo y lo destruye.
#[test]
fn a_file_put_over_an_interrupted_save_is_the_new_one() {
    for (what, put) in PUTS {
        for mode in ["completo", "incremental"] {
            let dir = tempfile::tempdir().unwrap();
            let (path, backup) = (dir.path().join("obra.neodapus"), dir.path().join("respaldo.neodapus"));
            let doc = ProjectDocument {
                info: neodapus_domain::ProjectInfo { name: "La del respaldo".into(), ..big_document().info },
                ..big_document()
            };
            SqliteStore.save(&backup, &doc).unwrap();
            SqliteStore.save(&path, &demo_document()).unwrap();
            crash_while_saving(&path, mode);

            put(&backup, &path, &doc).unwrap_or_else(|e| panic!("{what}, {mode}: {e}"));
            let back = SqliteStore.load(&path).unwrap_or_else(|e| panic!("{what}, {mode}: {e}"));
            assert_eq!(back, doc, "{what}, {mode}");
            assert_eq!(listing(dir.path()), ["obra.neodapus", "respaldo.neodapus"], "{what}, {mode}");
        }
    }
}

/// Lo mismo si el archivo ya no está y solo quedó su diario.
#[test]
fn a_journal_left_alone_does_not_touch_the_new_file() {
    for (what, put) in PUTS {
        let dir = tempfile::tempdir().unwrap();
        let (path, backup) = (dir.path().join("obra.neodapus"), dir.path().join("respaldo.neodapus"));
        let doc = big_document();
        SqliteStore.save(&backup, &doc).unwrap();
        SqliteStore.save(&path, &demo_document()).unwrap();
        crash_while_saving(&path, "completo");
        std::fs::remove_file(&path).unwrap();

        put(&backup, &path, &doc).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!(SqliteStore.load(&path).unwrap_or_else(|e| panic!("{what}: {e}")), doc, "{what}");
        assert_eq!(listing(dir.path()), ["obra.neodapus", "respaldo.neodapus"], "{what}");
    }
    // Una biblioteca nueva y lo que sale de un .zip, igual.
    let dir = tempfile::tempdir().unwrap();
    let (path, zip) = (dir.path().join("obra.neodapus"), dir.path().join("r.zip"));
    let doc = demo_document();
    SqliteStore.save(&path, &doc).unwrap();
    assert!(neodapus_app::library::backup_many_zip(&SqliteStore, std::slice::from_ref(&path), &zip).zip.is_some());
    crash_while_saving(&path, "completo");
    let shelf = dir.path().join("b.neodapuslib");
    std::fs::rename(journal_of(&path), journal_of(&shelf)).unwrap();
    std::fs::copy(journal_of(&shelf), journal_of(&path)).unwrap();
    std::fs::remove_file(&path).unwrap();
    let restored = neodapus_app::library::restore_zip(&SqliteStore, &zip, dir.path()).unwrap();
    assert_eq!(restored[0].result.as_deref(), Ok(path.as_path()));
    assert_eq!(SqliteStore.load(&path).unwrap(), doc, "restaurar de un .zip");
    let empty = neodapus_app::LibraryDocument::default();
    neodapus_app::LibraryStore::create(&crate::SqliteLibraryStore, &shelf, &empty).unwrap();
    assert_eq!(neodapus_app::LibraryStore::open(&crate::SqliteLibraryStore, &shelf).unwrap().doc, empty);
    assert_eq!(listing(dir.path()), ["b.neodapuslib", "obra.neodapus", "r.zip"]);
}

/// Una obra dañada, que ya no se puede recuperar ni con su diario, sí se sustituye por su
/// respaldo.
#[test]
fn a_damaged_file_with_its_journal_is_replaced_by_its_backup() {
    let dir = tempfile::tempdir().unwrap();
    let (path, backup) = (dir.path().join("obra.neodapus"), dir.path().join("respaldo.neodapus"));
    let doc = big_document();
    SqliteStore.save(&backup, &doc).unwrap();
    for broken in ["encabezado", "diario"] {
        SqliteStore.save(&path, &demo_document()).unwrap();
        crash_while_saving(&path, "completo");
        let hurt = if broken == "diario" { journal_of(&path) } else { path.clone() };
        let mut bytes = std::fs::read(&hurt).unwrap();
        bytes.iter_mut().take(3_000).for_each(|b| *b = 0xA5);
        std::fs::write(&hurt, bytes).unwrap();
        neodapus_app::library::copy_archive(&SqliteStore, &backup, &path, &Control::new()).unwrap();
        assert_eq!(SqliteStore.load(&path).unwrap(), doc, "{broken}");
        assert!(sides(&path).is_empty(), "{broken}");
    }
}

/// Mientras otro programa guarda en ese archivo no se sustituye, y su guardado termina bien.
/// También a la mitad de uno grande, cuando ni siquiera se puede leer.
#[test]
fn a_file_that_is_being_saved_is_not_replaced() {
    use rusqlite::TransactionBehavior as B;
    [B::Immediate, B::Exclusive].into_iter().for_each(being_saved);
}

fn being_saved(behavior: rusqlite::TransactionBehavior) {
    let dir = tempfile::tempdir().unwrap();
    let (path, backup) = (dir.path().join("obra.neodapus"), dir.path().join("respaldo.neodapus"));
    SqliteStore.save(&backup, &big_document()).unwrap();
    SqliteStore.save(&path, &demo_document()).unwrap();
    let mut other = crate::testkit::conn(&path);
    let tx = other.transaction_with_behavior(behavior).unwrap();
    tx.execute("UPDATE project SET name = 'La otra ventana'", []).unwrap();
    let e = neodapus_app::library::copy_archive(&SqliteStore, &backup, &path, &Control::new()).unwrap_err();
    assert!(e.contains("otro programa está guardando"), "{e}");
    let mut own = neodapus_app::Session::from_document(big_document(), None);
    let e = own.save_as(&SqliteStore, &path).unwrap_err().to_string();
    assert!(e.contains("otro programa está guardando"), "{e}");
    tx.commit().unwrap();
    drop(other);
    assert_eq!(SqliteStore.load(&path).unwrap().info.name, "La otra ventana");
    assert_eq!(listing(dir.path()), ["obra.neodapus", "respaldo.neodapus"]);
}

/// Un diario que ya no sirve no es otro programa guardando: «Guardar como» encima sí se puede.
#[test]
fn a_dead_journal_does_not_stop_save_as() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obra.neodapus");
    SqliteStore.save(&path, &demo_document()).unwrap();
    std::fs::write(dir.path().join("obra.neodapus-journal"), [0; 700]).unwrap();
    let doc = big_document();
    SqliteStore.save(&path, &doc).unwrap();
    assert_eq!(SqliteStore.load(&path).unwrap(), doc);
    assert_eq!(listing(dir.path()), ["obra.neodapus"]);
}

/// Un archivo que otro programa dejó en modo WAL lleva cambios aparte: tampoco se mezclan.
#[test]
fn a_wal_file_is_replaced_with_its_side_files() {
    let dir = tempfile::tempdir().unwrap();
    let (path, backup) = (dir.path().join("obra.neodapus"), dir.path().join("respaldo.neodapus"));
    let doc = big_document();
    SqliteStore.save(&backup, &doc).unwrap();
    SqliteStore.save(&path, &demo_document()).unwrap();
    // Los tres archivos como quedan si ese programa se corta con cambios sin pasar.
    let from = dir.path().join("wal");
    std::fs::create_dir(&from).unwrap();
    std::fs::copy(&path, from.join("obra.neodapus")).unwrap();
    let other = crate::testkit::conn(&from.join("obra.neodapus"));
    other.pragma_update(None, "journal_mode", "WAL").unwrap();
    other.execute("UPDATE project SET name = 'Con WAL'", []).unwrap();
    for f in listing(&from) {
        std::fs::copy(from.join(&f), dir.path().join(&f)).unwrap();
    }
    drop(other);
    std::fs::remove_dir_all(&from).unwrap();
    assert_eq!(sides(&path).len(), 2);
    neodapus_app::library::copy_archive(&SqliteStore, &backup, &path, &Control::new()).unwrap();
    assert_eq!(SqliteStore.load(&path).unwrap(), doc);
    assert_eq!(listing(dir.path()), ["obra.neodapus", "respaldo.neodapus"]);
}
