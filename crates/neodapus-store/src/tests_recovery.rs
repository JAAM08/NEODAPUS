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
use neodapus_app::{ProjectDocument, ProjectStore};
use neodapus_domain::{BudgetNode, Money, Quantity};
use rusqlite::Connection;
use rust_decimal::Decimal;

use crate::SqliteStore;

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

/// Lo que hace el proceso hijo. Solo corre si la prueba lo lanza con las
/// variables de entorno; en una corrida normal se ignora.
#[test]
#[ignore = "lo lanza crash_during_save_keeps_previous_version en un proceso aparte"]
fn crash_helper() {
    let (Ok(file), Ok(mode)) = (std::env::var(ENV_FILE), std::env::var(ENV_MODE)) else { return };
    let mut conn = Connection::open(&file).unwrap();
    // Caché mínima: SQLite tiene que escribir páginas en el archivo de la obra
    // (después de asegurar el diario) antes de confirmar.
    conn.pragma_update(None, "cache_size", 1).unwrap();
    let tx = conn.transaction().unwrap();
    let big = big_document();
    match mode.as_str() {
        "completo" => {
            SqliteStore::write(&tx, &big, "token-del-hijo").unwrap();
        }
        _ => {
            crate::incremental::write_changes(&tx, &demo_document(), &big).unwrap();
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

fn crash_while_saving(path: &Path, mode: &str) {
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
