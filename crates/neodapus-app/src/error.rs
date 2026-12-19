//! Errores de la capa de servicios.

use neodapus_domain::DomainError;

use crate::ports::StoreFailure;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("error de almacenamiento: {0}")]
    Store(#[from] StoreFailure),
    #[error("no hay nada que deshacer")]
    NothingToUndo,
    #[error("no hay nada que rehacer")]
    NothingToRedo,
    #[error("la obra no tiene archivo; use «Guardar como»")]
    NoFilePath,
    #[error("{0}")]
    Invalid(String),
}
