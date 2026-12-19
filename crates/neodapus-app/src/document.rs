//! Documento de obra: todo lo que se guarda en un archivo de obra.

use neodapus_domain::{Budget, ProjectInfo, ResourceCatalog};
use serde::{Deserialize, Serialize};

/// Contenido completo de una obra.
///
/// Las etapas posteriores de M1 agregarán aquí matrices, categorías, equipos,
/// sobrecostos y programa; M2 agregará su propio documento referido a éste,
/// sin modificar su estructura.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectDocument {
    pub info: ProjectInfo,
    pub budget: Budget,
    pub resources: ResourceCatalog,
}

impl ProjectDocument {
    pub fn new(info: ProjectInfo) -> Self {
        Self { info, budget: Budget::new(), resources: ResourceCatalog::new() }
    }
}
