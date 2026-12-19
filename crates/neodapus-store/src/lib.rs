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

pub mod migrations;
mod sqlite;

pub use sqlite::SqliteStore;

/// Identificador de aplicación grabado en cada archivo de obra ("NEO1").
pub const APPLICATION_ID: i32 = 0x4E45_4F31;
