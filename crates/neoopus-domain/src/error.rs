//! Errores de dominio: violaciones de invariantes del modelo.

use crate::budget::NodeId;

/// Error de dominio. Indica que una operación violaría una regla del modelo.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    #[error("el elemento {0} no existe en el presupuesto")]
    NodeNotFound(NodeId),
    #[error("un concepto no puede contener otros elementos")]
    ConceptCannotHaveChildren,
    #[error("la posición {index} está fuera de rango (hay {len} elementos)")]
    IndexOutOfRange { index: usize, len: usize },
    #[error("el elemento {0} ya existe en el presupuesto")]
    DuplicateNode(NodeId),
    #[error("no se puede mover un agrupador dentro de sí mismo")]
    CycleDetected,
    #[error("el campo «{field}» no aplica a un {kind}")]
    FieldNotApplicable { field: &'static str, kind: &'static str },
    #[error("valor inválido para «{field}»: {reason}")]
    InvalidValue { field: &'static str, reason: String },
}
