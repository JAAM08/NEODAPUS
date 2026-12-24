//! Errores de dominio: violaciones de invariantes del modelo.

use crate::budget::NodeId;
use crate::resource::ResourceId;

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
    #[error("identificador inválido ({id}) en {what}: debe estar entre 1 y {max}", max = crate::budget::MAX_ID)]
    InvalidId { what: &'static str, id: u64 },
    #[error("el recurso {0} está repetido en el catálogo")]
    DuplicateResource(ResourceId),
    #[error("se agotaron los identificadores de {0}")]
    IdsExhausted(&'static str),
    #[error("identificador repetido ({id}) en {what}")]
    DuplicateId { what: &'static str, id: u64 },
    #[error("no existe el elemento {id} en {what}")]
    NotFound { what: &'static str, id: u64 },
    #[error("el contador de {what} ({value}) es menor que un identificador en uso o está fuera de rango")]
    InvalidCounter { what: &'static str, value: u64 },
    #[error("la clave «{code}» ya existe en {catalog} («{existing}»); la clave es única dentro de cada catálogo")]
    DuplicateCode { catalog: &'static str, code: String, existing: String },
    /// Deshacer volvería a repetir una clave que en el archivo ya no está repetida
    /// (RN‑05). `existing` es la descripción de quien la ocupa.
    #[error(
        "la clave «{code}» ya la ocupa «{existing}» en {catalog} y la obra ya se guardó así: solo se puede regresar con otra clave, por ejemplo «{suggestion}»"
    )]
    CodeTaken { id: ResourceId, catalog: &'static str, code: String, existing: String, suggestion: String },
    #[error("el recurso {label} no es válido: {reason}")]
    InvalidResource { label: String, reason: String },
    /// Operación que borraría información que se conserva (RN‑45).
    #[error("{0}")]
    Protected(String),
}
