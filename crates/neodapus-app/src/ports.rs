//! Puertos hacia la infraestructura. La capa de servicios define el contrato;
//! los adaptadores (como `neodapus-store`) lo implementan.

use std::path::Path;

use crate::document::ProjectDocument;

/// Falla de un adaptador de almacenamiento, con mensaje legible.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct StoreFailure(pub String);

/// Persistencia de obras. Cada obra es un archivo independiente.
pub trait ProjectStore {
    /// Escribe la obra completa en `path` (crea el archivo si no existe).
    fn save(&self, path: &Path, doc: &ProjectDocument) -> Result<(), StoreFailure>;
    /// Lee una obra desde `path`, aplicando migraciones si es de una versión anterior.
    fn load(&self, path: &Path) -> Result<ProjectDocument, StoreFailure>;
    /// Copia consistente de un archivo de obra (respaldo).
    fn backup(&self, source: &Path, destination: &Path) -> Result<(), StoreFailure>;
}
