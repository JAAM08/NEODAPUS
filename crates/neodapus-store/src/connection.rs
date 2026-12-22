//! Único punto donde el programa abre conexiones SQLite.
//!
//! Cada conexión (obra o biblioteca, lectura o escritura, archivo o memoria)
//! registra la función `neodapus_norm` y activa y **comprueba** las llaves
//! foráneas y los triggers recursivos antes de cualquier otra cosa
//! (`docs/DISEÑO_M1.2.md` §8.4.3). Sin la función, toda escritura del catálogo
//! la rechazan sus triggers.

use std::path::Path;

use neodapus_app::StoreFailure;
use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, OpenFlags};

use crate::sqlite::fail;

/// Abre (o crea) un archivo para escribir.
pub(crate) fn open_rw(path: &Path) -> Result<Connection, StoreFailure> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE;
    open_with(path, flags, "no se pudo abrir el archivo")
}

fn open_with(path: &Path, flags: OpenFlags, context: &str) -> Result<Connection, StoreFailure> {
    let conn = Connection::open_with_flags(path, flags).map_err(fail(context))?;
    prepare(&conn)?;
    Ok(conn)
}

/// Base de datos en memoria (migraciones de obras anteriores).
pub(crate) fn open_in_memory() -> Result<Connection, StoreFailure> {
    let conn = Connection::open_in_memory().map_err(fail("configuración"))?;
    prepare(&conn)?;
    Ok(conn)
}

/// Abre en solo lectura. Si un guardado anterior se interrumpió (por ejemplo,
/// un corte de luz), SQLite necesita escribir una vez para deshacer esa
/// transacción a medias; en ese caso se abre en escritura solo para eso.
pub(crate) fn open_for_reading(path: &Path) -> Result<Connection, StoreFailure> {
    let probe = |c: &Connection| c.query_row("PRAGMA schema_version", [], |r| r.get::<_, i64>(0)).map(|_| ());
    let conn = open_with(path, OpenFlags::SQLITE_OPEN_READ_ONLY, "no se pudo abrir el archivo")?;
    match probe(&conn) {
        Err(rusqlite::Error::SqliteFailure(e, _)) if e.code == rusqlite::ErrorCode::ReadOnly => {
            drop(conn);
            let context = "no se pudo recuperar el archivo tras un guardado interrumpido";
            let rw = open_with(path, OpenFlags::SQLITE_OPEN_READ_WRITE, context)?;
            probe(&rw).map_err(fail(context))?;
            drop(rw);
            open_with(path, OpenFlags::SQLITE_OPEN_READ_ONLY, "no se pudo abrir el archivo")
        }
        Err(e) => Err(fail("no se pudo leer el archivo")(e)),
        Ok(()) => Ok(conn),
    }
}

/// Copia una base de datos completa sobre otra (API de respaldo de SQLite).
pub(crate) fn copy(from: &Connection, to: &mut Connection) -> rusqlite::Result<()> {
    use rusqlite::backup::{Backup, StepResult};
    let backup = Backup::new(from, to)?;
    // El origen puede estar ocupado un momento; se insiste hasta 5 segundos.
    for _ in 0..50 {
        match backup.step(-1)? {
            StepResult::Done => return Ok(()),
            StepResult::More => {}
            _ => std::thread::sleep(std::time::Duration::from_millis(100)),
        }
    }
    Err(rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY), None))
}

fn prepare(conn: &Connection) -> Result<(), StoreFailure> {
    let config = fail("configuración");
    register_norm(conn).map_err(&config)?;
    conn.pragma_update(None, "foreign_keys", true).map_err(&config)?;
    conn.pragma_update(None, "recursive_triggers", true).map_err(&config)?;
    check_pragmas(conn)
}

/// Lee de vuelta los dos ajustes: si alguno no quedó activo, la conexión no se usa.
pub(crate) fn check_pragmas(conn: &Connection) -> Result<(), StoreFailure> {
    for name in ["foreign_keys", "recursive_triggers"] {
        let on: i64 =
            conn.pragma_query_value(None, name, |r| r.get(0)).map_err(fail("no se pudo comprobar la configuración"))?;
        if on != 1 {
            return Err(StoreFailure(format!("SQLite no activó «{name}»; no se usa el archivo sin esa protección")));
        }
    }
    Ok(())
}

/// Registra `neodapus_norm(texto)`, que llama a [`neodapus_domain::norm_v1`].
/// Un argumento que no es texto es un error.
pub(crate) fn register_norm(conn: &Connection) -> rusqlite::Result<()> {
    conn.create_scalar_function(
        "neodapus_norm",
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC | FunctionFlags::SQLITE_INNOCUOUS,
        |ctx| {
            let text = ctx.get_raw(0).as_str().map_err(|e| rusqlite::Error::UserFunctionError(Box::new(e)))?;
            Ok(neodapus_domain::norm_v1(text))
        },
    )
}
