//! Documentos: todo lo que se guarda en un archivo de obra o de biblioteca.

use neodapus_domain::{
    Budget, Catalog, CurrencySet, LibraryInfo, ProjectInfo, ResourceColumnSpec, ResourceColumns, ResourceList,
    SheetSettings, VersionList,
};
use serde::{Deserialize, Serialize};

/// Contenido completo de una obra.
///
/// M1.1 agrega la configuración de la hoja (columnas, campos personalizados,
/// estilos por nivel) y las versiones del presupuesto; M1.2 agrega el catálogo
/// completo (recursos, historial, proveedores…). Las etapas posteriores
/// de M1 agregarán matrices, categorías, equipos, sobrecostos y programa; M2
/// agregará su propio documento referido a éste, sin modificar su estructura.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectDocument {
    pub info: ProjectInfo,
    pub budget: Budget,
    pub catalog: Catalog,
    pub sheet: SheetSettings,
    pub versions: VersionList,
    /// Columnas de las listas de recursos (M1.2.4).
    pub resource_columns: ResourceColumns,
}

impl ProjectDocument {
    pub fn new(info: ProjectInfo) -> Self {
        // Una obra nueva no tiene importes que interpretar: sin moneda, empieza en MXN.
        let currencies =
            CurrencySet::from_financial(&info.financial).map(|(set, _)| set).unwrap_or_default().described();
        Self {
            info,
            budget: Budget::new(),
            catalog: Catalog { currencies, ..Catalog::default() },
            sheet: SheetSettings::default(),
            versions: VersionList::new(),
            resource_columns: ResourceColumns::default(),
        }
    }

    /// Las columnas de una lista, con las de sus campos personalizados.
    pub fn columns_of(&self, list: ResourceList) -> Vec<ResourceColumnSpec> {
        self.resource_columns.with_fields(list, &self.catalog.fields_in_order())
    }

    /// Las iniciales, con las de los campos al final.
    pub fn initial_columns(&self, list: ResourceList) -> Vec<ResourceColumnSpec> {
        ResourceColumns::default().with_fields(list, &self.catalog.fields_in_order())
    }
}

/// Contenido de una biblioteca de referencia (`.neodapuslib`): solo el catálogo
/// y su nombre, sin hoja, versiones ni datos de una obra. Sus recursos no llevan
/// liga de origen.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryDocument {
    pub info: LibraryInfo,
    pub catalog: Catalog,
}
