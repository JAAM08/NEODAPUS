//! Único punto donde el programa abre conexiones SQLite.
//!
//! Cada conexión (obra o biblioteca, lectura o escritura, archivo o memoria)
//! registra la función `neodapus_norm` y activa y **comprueba** las llaves
//! foráneas y los triggers recursivos antes de cualquier otra cosa
//! (`docs/DISEÑO_M1.2.md` §8.4.3). Sin la función, toda escritura del catálogo
//! la rechazan sus triggers.

use std::path::Path;

use neodapus_app::StoreFailure;
use neodapus_app::task::Control;
use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, OpenFlags};

use crate::sqlite::fail;

/// Memoria para lo que se escribe antes de confirmar, en KiB. Alcanza para un documento de
/// 25 MB con holgura: hasta ahí el archivo no se toca antes de confirmar, y cancelar es soltar
/// memoria. Con la de fábrica, de 2 MB, se escribía antes y cancelar esperaba al disco para
/// regresar el archivo: 1.1 s en una medición de Windows (D-181).
const WRITE_CACHE: i64 = 64 * 1024;

/// Abre (o crea) un archivo para escribir.
pub(crate) fn open_rw(path: &Path) -> Result<Connection, StoreFailure> {
    open_writing(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE)
}

/// Como [`open_rw`], pero si no está no lo crea.
pub(crate) fn open_rw_existing(path: &Path) -> Result<Connection, StoreFailure> {
    open_writing(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
}

fn open_writing(path: &Path, flags: OpenFlags) -> Result<Connection, StoreFailure> {
    let conn = Connection::open_with_flags(path, flags).map_err(fail("no se pudo abrir el archivo"))?;
    // Antes que los ajustes de las pruebas, que piden la mínima para interrumpir a medias.
    conn.pragma_update(None, "cache_size", -WRITE_CACHE).map_err(fail("configuración"))?;
    // Al actualizar un recurso solo van sus datos cambiados: hay más órdenes distintas.
    conn.set_prepared_statement_cache_capacity(64);
    prepare(&conn)?;
    Ok(conn)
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

/// Base de datos temporal, para actualizar una obra anterior sin tocar su archivo. Lo que
/// no cabe en la memoria de SQLite va a un archivo temporal suyo, que él borra.
pub(crate) fn open_scratch() -> Result<Connection, StoreFailure> {
    let conn = Connection::open("").map_err(fail("configuración"))?;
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

/// Abre un archivo que ya existe sin pedirle nada, ni que sea de NEODAPUS: solo para que
/// SQLite termine de deshacer lo que se cortó antes de sustituirlo ([`crate::place`]).
pub(crate) fn open_as_is(path: &Path) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
}

/// Páginas que se copian entre un aviso de avance y el siguiente.
const STEP_PAGES: i32 = 512;

/// Copia una base de datos completa sobre otra (API de respaldo de SQLite), por partes. Al
/// cancelar devuelve `false` y el destino no sirve.
pub(crate) fn copy(from: &Connection, to: &mut Connection, control: &Control) -> rusqlite::Result<bool> {
    use rusqlite::backup::{Backup, StepResult};
    let page: i64 = from.query_row("PRAGMA page_size", [], |r| r.get(0))?;
    let bytes = |pages: i32| u64::from(pages.max(0) as u32) * page.max(0) as u64;
    let backup = Backup::new(from, to)?;
    let (mut busy, mut left) = (0, None);
    while control.check().is_ok() {
        match backup.step(STEP_PAGES)? {
            StepResult::Done => return Ok(true),
            StepResult::More => {
                let now = backup.progress();
                match left {
                    None => control.expect(bytes(now.remaining)),
                    Some(l) => control.advance(bytes(l - now.remaining)),
                }
                left = Some(now.remaining);
            }
            // El origen puede estar ocupado un momento; se insiste hasta 5 segundos.
            _ if busy < 50 => {
                busy += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            _ => {
                let e = rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY);
                return Err(rusqlite::Error::SqliteFailure(e, None));
            }
        }
    }
    Ok(false)
}

fn prepare(conn: &Connection) -> Result<(), StoreFailure> {
    let config = fail("configuración");
    register_norm(conn).map_err(&config)?;
    conn.pragma_update(None, "foreign_keys", true).map_err(&config)?;
    conn.pragma_update(None, "recursive_triggers", true).map_err(&config)?;
    crate::fault::opened(conn).map_err(&config)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Hasta un documento de 25 MB, el archivo no cambia antes de confirmar: cancelar no
    /// tiene nada que regresar.
    #[test]
    fn a_canceled_document_never_reaches_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.neodapus");
        let mut conn = open_rw(&path).unwrap();
        conn.execute_batch("CREATE TABLE t (b BLOB NOT NULL)").unwrap();
        let before = std::fs::read(&path).unwrap();
        let tx = conn.transaction().unwrap();
        tx.execute("INSERT INTO t VALUES (zeroblob(?1))", [neodapus_domain::attachments::MAX_ATTACHMENT_BYTES as i64])
            .unwrap();
        let mut blob = tx.blob_open("main", "t", "b", 1, false).unwrap();
        for _ in 0..25 {
            std::io::Write::write_all(&mut blob, &vec![7; 1024 * 1024]).unwrap();
        }
        drop(blob);
        assert!(std::fs::read(&path).unwrap() == before, "se escribió antes de confirmar");
        tx.rollback().unwrap();
        assert!(std::fs::read(&path).unwrap() == before);
    }
}
