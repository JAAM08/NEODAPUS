//! Puertos hacia la infraestructura. La capa de servicios define el contrato;
//! los adaptadores (como `neodapus-store`) lo implementan.

use std::path::Path;

use crate::document::ProjectDocument;

/// Falla de un adaptador de almacenamiento, con mensaje legible.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct StoreFailure(pub String);

/// Estado del archivo tal como se leyó o se guardó por última vez: sirve de
/// base para guardar solo lo que cambió.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedBase {
    pub doc: ProjectDocument,
    /// Marca que el almacén escribe en cada guardado. Si la del archivo no
    /// coincide, otra sesión lo guardó: el almacén compara `doc` con lo que hay
    /// ahora y rechaza el guardado si perdería algo del catálogo. Vacía si el
    /// archivo se abrió sin marca (obras de M1.0).
    pub token: String,
}

/// Cómo se guardó una obra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveReport {
    /// `true` si solo se escribieron los cambios.
    pub incremental: bool,
    /// Renglones insertados, modificados o eliminados.
    pub rows_written: usize,
    pub token: String,
}

/// Obra leída, con los avisos que dio al abrirla (por ejemplo, lo que cambió
/// al actualizar una obra de una versión anterior).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub doc: ProjectDocument,
    pub notices: Vec<String>,
    /// Marca de guardado que tenía el archivo cuando se leyó `doc`, tomada en
    /// la misma lectura.
    pub token: Option<String>,
}

/// Persistencia de obras. Cada obra es un archivo independiente.
pub trait ProjectStore {
    /// Escribe la obra completa en `path` (crea el archivo si no existe).
    fn save(&self, path: &Path, doc: &ProjectDocument) -> Result<(), StoreFailure>;
    /// Lee una obra desde `path`, aplicando migraciones si es de una versión anterior.
    fn load(&self, path: &Path) -> Result<ProjectDocument, StoreFailure>;
    /// Como [`Self::load`], pero también devuelve los avisos para el usuario.
    fn open(&self, path: &Path) -> Result<Opened, StoreFailure> {
        Ok(Opened { doc: self.load(path)?, notices: Vec::new(), token: self.save_token(path) })
    }
    /// Copia consistente de un archivo de obra (respaldo).
    fn backup(&self, source: &Path, destination: &Path) -> Result<(), StoreFailure>;

    /// Guarda escribiendo solo lo que cambió respecto a `base`. Sin `base` el
    /// contenido sustituye al archivo que hubiera, por decisión del usuario. La
    /// implementación por omisión reescribe todo.
    fn save_changes(
        &self,
        path: &Path,
        base: Option<&SavedBase>,
        doc: &ProjectDocument,
    ) -> Result<SaveReport, StoreFailure> {
        let _ = base;
        self.save(path, doc)?;
        Ok(SaveReport { incremental: false, rows_written: 0, token: String::new() })
    }

    /// Marca de guardado del archivo (si el almacén la maneja).
    fn save_token(&self, path: &Path) -> Option<String> {
        let _ = path;
        None
    }
}
