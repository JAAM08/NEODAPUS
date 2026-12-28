//! # neodapus-store
//!
//! Adaptador de persistencia SQLite. Implementa el puerto
//! [`neodapus_app::ProjectStore`]: **una obra = un archivo SQLite** que se puede
//! leer sin el programa (esquema documentado en `docs/ARCHITECTURE.md`).
//!
//! - Versión de esquema en `PRAGMA user_version`; migraciones en [`migrations`].
//! - `PRAGMA application_id` identifica los archivos de obra.
//! - Importes y cantidades se guardan como TEXTO decimal, nunca como REAL.
//! - Guardar es atómico: todo ocurre en una transacción.
//! - Desde M1.1 se guarda solo lo que cambió cuando el archivo es el mismo que
//!   se leyó (marca `save_token` en `app_meta`).
//! - Desde M1.2 el catálogo de recursos se guarda **en sitio**, y el archivo
//!   protege con triggers la clave única por naturaleza y la historia. La
//!   biblioteca de referencia (`.neodapuslib`) usa el mismo esquema de catálogo.

mod catalog_read;
mod catalog_schema;
mod catalog_write;
mod conflict;
mod connection;
mod fault;
mod incremental;
mod library;
pub mod migrations;
mod new_file;
mod nodes;
mod place;
mod settings;
mod source;
mod sqlite;
mod stored;

pub use library::{OpenedLibrary, SqliteLibraryStore};
pub use source::SqliteSourceStore;
pub use sqlite::SqliteStore;

use neodapus_app::StoreFailure;
use neodapus_domain::FileKind;

/// Identificador de aplicación grabado en cada archivo de obra ("NEO1").
pub const APPLICATION_ID: i32 = 0x4E45_4F31;
/// Identificador de aplicación de una biblioteca de referencia ("NEOL").
pub const LIBRARY_APPLICATION_ID: i32 = 0x4E45_4F4C;

/// Qué es un archivo por su contenido, no por su extensión (RN‑69). `None` = no es de
/// NEODAPUS o está vacío.
pub fn file_kind(path: &std::path::Path) -> Result<Option<FileKind>, StoreFailure> {
    if !path.is_file() {
        return Err(StoreFailure(format!("no existe el archivo {}", path.display())));
    }
    let conn = connection::open_for_reading(path)?;
    let id: i32 = conn.query_row("PRAGMA application_id", [], |r| r.get(0)).map_err(sqlite::fail("lectura"))?;
    Ok(match id {
        APPLICATION_ID => Some(FileKind::Project),
        LIBRARY_APPLICATION_ID => Some(FileKind::Library),
        _ => None,
    })
}

/// Valor de `app_meta.format` para cada tipo de archivo.
pub(crate) fn format_of(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Project => "neodapus",
        FileKind::Library => "neodapuslib",
    }
}

#[cfg(test)]
mod testkit;
#[cfg(test)]
mod tests_audit;
#[cfg(test)]
mod tests_carry;
#[cfg(test)]
mod tests_catalog2;
#[cfg(test)]
mod tests_columns;
#[cfg(test)]
mod tests_conflict;
#[cfg(test)]
mod tests_costs;
#[cfg(test)]
mod tests_currency;
#[cfg(test)]
mod tests_documents;
#[cfg(test)]
mod tests_files;
#[cfg(test)]
mod tests_format9;
#[cfg(test)]
mod tests_history_delete;
#[cfg(test)]
mod tests_in_place;
#[cfg(test)]
mod tests_integrity;
#[cfg(test)]
mod tests_m11;
#[cfg(test)]
mod tests_migration;
#[cfg(test)]
mod tests_quotes;
#[cfg(test)]
mod tests_recovery;
#[cfg(test)]
mod tests_resources;
#[cfg(test)]
mod tests_sqlite;
