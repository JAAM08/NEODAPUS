//! Poner un archivo terminado en su lugar, también cuando ahí quedó un guardado a medias.
//!
//! SQLite deja junto a cada archivo lo que necesita para deshacer un guardado que se cortó.
//! Ese diario es del archivo que estaba: si se queda, lo aplica sobre el que llega y lo
//! destruye. Todo lo que sustituye o estrena una obra o una biblioteca pasa por aquí.

use std::io;
use std::path::{Path, PathBuf};

use neodapus_app::attachments::{Staged, place_file};
use rusqlite::{ErrorCode, TransactionBehavior};

use crate::connection::open_as_is;

/// Lo que SQLite pone junto a un archivo, además de él.
const SIDES: [&str; 3] = ["-journal", "-wal", "-shm"];

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut side = path.as_os_str().to_os_string();
    side.push(suffix);
    side.into()
}

/// El archivo de verdad, si `path` es un acceso directo a él.
pub(crate) fn real(path: &Path) -> io::Result<PathBuf> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_symlink() => std::fs::canonicalize(path),
        _ => Ok(path.to_path_buf()),
    }
}

fn busy(path: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::ResourceBusy, format!("otro programa está guardando en {}", path.display()))
}

/// Pone `from` en `to`. Sin `replace` no sustituye a ninguno. Si algo falla, lo que hubiera
/// ahí queda como estaba, con lo suyo.
pub(crate) fn place(from: &Path, to: &Path, replace: bool) -> io::Result<()> {
    let to = &real(to)?;
    if let Ok(m) = std::fs::metadata(to) {
        if !replace {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        if m.permissions().readonly() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} es de solo lectura", to.display()),
            ));
        }
        if m.len() > 0 {
            settle(to)?;
        }
    }
    // Lo que siga ahí ya no sirve: es de un archivo que no está o que no se pudo recuperar.
    let dir = to.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut aside: Vec<(PathBuf, Staged)> = Vec::new();
    let mut done = Ok(());
    for side in SIDES.map(|s| beside(to, s)).into_iter().filter(|p| std::fs::symlink_metadata(p).is_ok()) {
        let staged = Staged::new(dir);
        done = std::fs::rename(&side, staged.path());
        if done.is_err() {
            break;
        }
        aside.push((side, staged));
    }
    let done = done.and_then(|()| place_file(from, to, replace));
    if done.is_err() {
        for (side, staged) in &aside {
            let _ = std::fs::rename(staged.path(), side);
        }
    }
    done
}

/// Que nadie esté guardando en ese archivo. Un diario a su lado no lo dice: puede ser uno que
/// ya no sirve.
pub(crate) fn free(path: &Path) -> io::Result<()> {
    let hold = || open_as_is(path)?.transaction_with_behavior(TransactionBehavior::Immediate)?.rollback();
    match hold() {
        Err(e) if held(&e) => Err(busy(path)),
        _ => Ok(()),
    }
}

/// Si el error es que otro programa tiene el archivo.
fn held(e: &rusqlite::Error) -> bool {
    matches!(e, rusqlite::Error::SqliteFailure(e, _)
        if matches!(e.code, ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked))
}

/// SQLite termina de deshacer el guardado que se hubiera cortado y el archivo queda completo
/// por sí solo. Un archivo dañado, que ya no se puede recuperar, no es un error: se sustituye.
/// Sí lo es que alguien esté guardando en él.
fn settle(path: &Path) -> io::Result<()> {
    let one = || -> rusqlite::Result<bool> {
        let mut conn = open_as_is(path)?;
        conn.transaction_with_behavior(TransactionBehavior::Immediate)?.rollback()?;
        let mode: String = conn.query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Ok(true);
        }
        // Lo que otro programa dejó aparte vuelve al archivo; no se puede si lo tiene abierto.
        let after: String = conn.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))?;
        Ok(after.eq_ignore_ascii_case("delete"))
    };
    match one() {
        Ok(true) => Ok(()),
        Ok(false) => Err(busy(path)),
        Err(e) if held(&e) => Err(busy(path)),
        Err(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Si el archivo nuevo no se puede poner, el diario del que estaba regresa a su lugar.
    #[test]
    fn a_failed_replacement_returns_the_journal() {
        let dir = tempfile::tempdir().unwrap();
        let to = dir.path().join("obra.neodapus");
        std::fs::write(&to, b"").unwrap();
        for side in SIDES {
            std::fs::write(beside(&to, side), side).unwrap();
        }
        assert!(place(&dir.path().join("no existe"), &to, true).is_err());
        for side in SIDES {
            assert_eq!(std::fs::read(beside(&to, side)).unwrap(), side.as_bytes());
        }
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 4, "sin temporales");
        let from = dir.path().join("nuevo");
        std::fs::write(&from, b"nuevo").unwrap();
        place(&from, &to, true).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"nuevo");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
