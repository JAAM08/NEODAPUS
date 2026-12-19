//! Documento de obra: todo lo que se guarda en un archivo de obra.

use neodapus_domain::{Budget, ProjectInfo, ResourceCatalog, SheetSettings, VersionList};
use serde::{Deserialize, Serialize};

/// Contenido completo de una obra.
///
/// M1.1 agrega la configuración de la hoja (columnas, campos personalizados,
/// estilos por nivel) y las versiones del presupuesto. Las etapas posteriores
/// de M1 agregarán matrices, categorías, equipos, sobrecostos y programa; M2
/// agregará su propio documento referido a éste, sin modificar su estructura.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectDocument {
    pub info: ProjectInfo,
    pub budget: Budget,
    pub resources: ResourceCatalog,
    pub sheet: SheetSettings,
    pub versions: VersionList,
}

impl ProjectDocument {
    pub fn new(info: ProjectInfo) -> Self {
        Self {
            info,
            budget: Budget::new(),
            resources: ResourceCatalog::new(),
            sheet: SheetSettings::default(),
            versions: VersionList::new(),
        }
    }
}
