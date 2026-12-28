//! Acciones de la interfaz. Botones, menús y atajos solo encolan acciones;
//! `NeoApp::dispatch` las ejecuta en un único lugar.

use std::path::PathBuf;

use neodapus_app::ViewId;
use neodapus_domain::{ColumnKey, NodeId};

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    // Proyecto
    NewProject,
    OpenProjectDialog,
    OpenPath(PathBuf),
    OpenDemo,
    Save,
    SaveAs,
    CloseProject,
    Backup,
    /// Enviar el archivo de una obra a la papelera (pide el archivo y confirma).
    DeleteProjectFile,
    Restore,
    ProjectParams,
    /// Abrir o cerrar el menú Proyecto (lista de comandos de la obra).
    ToggleProjectMenu,
    /// Buscar un archivo de obra con el diálogo del sistema.
    BrowseProject,
    /// Preferencias de la aplicación (no de la obra).
    GeneralSettings,
    Exit,
    // Edición general
    Undo,
    Redo,
    Copy,
    CopyWithHeaders,
    Paste,
    SelectAll,
    // Presupuesto
    InsertGroup,
    /// Agrupador nuevo dentro del agrupador activo (un nivel abajo).
    InsertGroupChild,
    InsertConcept,
    Delete,
    MoveUp,
    MoveDown,
    Indent,
    Outdent,
    ExpandAll,
    CollapseAll,
    /// Mostrar los agrupadores hasta el nivel indicado (1 = primer nivel).
    ShowLevel(usize),
    /// Alternar «Resumen de agrupadores» (oculta los conceptos).
    GroupsSummary,
    /// Alternar conceptos en dos renglones.
    ToggleWrapRows,
    /// Opciones de la explosión de insumos.
    ExplosionOptions,
    /// Mostrar u ocultar «Matrices donde se usa» bajo el catálogo.
    ToggleUsagePanel,
    /// Mostrar u ocultar los documentos adjuntos bajo el catálogo.
    ToggleDocumentsPanel,
    /// Documentos de un proveedor, una cotización o un recurso; `None`, el recurso elegido.
    Documents(Option<neodapus_domain::AttachmentOwner>, crate::views::documents::Ask),
    ConfigureColumns,
    /// Mostrar el desglose del concepto activo en el panel inferior.
    ShowBreakdown,
    /// Editar la descripción del renglón activo (F2).
    EditActive,
    /// Llevar el foco al filtro de la hoja.
    FocusFilter,
    /// Recalcular importes y validar.
    Recalculate,
    ShowValidation,
    SelectNode(NodeId),
    /// Mostrar la nota del renglón activo en lugar de la que se escribía (N-06).
    LeaveNote,
    /// Abrir una fórmula general en el editor, o cerrarlo.
    EditFormula(Option<(neodapus_domain::ResourceKind, neodapus_domain::CostPart)>),
    // Hoja (M1.1)
    /// Cortar la selección: al pegar dentro de la hoja se mueve.
    Cut,
    /// Agrupar la selección en un agrupador nuevo.
    GroupSelection,
    /// Edición masiva por porcentaje.
    MassEdit,
    /// Buscar y reemplazar texto (Ctrl+H).
    FindReplace,
    /// Numerar o renumerar claves.
    Renumber,
    /// Filtrar por una columna (abre el editor de filtros).
    FilterColumn(Option<ColumnKey>),
    /// Quitar todos los filtros por columna.
    ClearColumnFilters,
    /// Desglose del concepto activo en una pestaña propia.
    BreakdownTab,
    /// Pegar con el asistente de columnas.
    PasteWizard,
    // Catálogos (M1.2.3)
    /// Alta de un recurso en el catálogo abierto; en «Todos» se elige la naturaleza.
    AddResource,
    /// Ficha del recurso activo.
    EditResource,
    /// Editar en celda el recurso activo (F2).
    EditResourceCell,
    /// Eliminar o desactivar la selección, con vista previa (RN‑45).
    RemoveResources,
    /// Desactivar la selección, o reactivarla si ya está inactiva.
    ToggleResourceActive,
    /// Convertir el recurso activo a otra naturaleza.
    ConvertResource,
    /// Pegar ese texto en la lista de recursos abierta.
    PasteResources(String),
    /// Buscar recursos en los catálogos de la obra.
    SearchResources,
    /// Mostrar y seleccionar esos recursos en su catálogo, o en «Todos» si son de varios.
    ShowResources(Vec<neodapus_domain::ResourceId>),
    /// Cambiar la familia de la selección (Ctrl+Mayús+F).
    ChangeFamily,
    /// El mismo valor de un campo personalizado en los recursos elegidos.
    ChangeFieldOfSelection,
    /// Importar definiciones de campos de otra obra o biblioteca.
    ImportFieldDefinitions,
    /// Condiciones por columna de la lista abierta; con una columna, agrega una sobre ella.
    FilterResources(Option<neodapus_domain::ResourceColumn>),
    /// Agrupar la lista abierta también por eso.
    GroupResources(neodapus_app::resource_list::GroupBy),
    /// Ajustar al contenido una columna de la lista abierta, o todas.
    FitResourceColumns(Option<neodapus_domain::ResourceColumn>),
    HideResourceColumn(neodapus_domain::ResourceColumn),
    /// Proveedores, cotizaciones y comparativo (M1.2.5).
    Purchasing(crate::views::purchasing::Ask),
    // Biblioteca (M1.2.6)
    /// Crear una biblioteca (pide nombre, moneda y carpeta).
    NewLibrary,
    /// Registrar una biblioteca que ya existe (pide el archivo).
    RegisterLibrary,
    /// Buscar el archivo de una biblioteca registrada que se movió.
    LocateLibrary(String),
    /// Respaldar en un .zip una biblioteca registrada.
    BackupLibrary(String),
    /// Elegir un respaldo .zip y dónde dejar lo que trae.
    RestoreZip,
    /// Comparar con su biblioteca los recursos seleccionados, o todos los que vinieron de una.
    CompareWithLibrary {
        selected: bool,
    },
    // Homologar (M1.2.7)
    /// «Homologar recursos», con los seleccionados ya marcados.
    Homologate,
    /// Lo mismo con un grupo de «Duplicados posibles»: ninguno empieza marcado.
    HomologatePossible(Vec<neodapus_domain::ResourceId>),
    /// Revertir la homologación en la que se sustituyó ese recurso.
    RevertMerge(neodapus_domain::ResourceId),
    /// «Depurar catálogo»: quitar los que no se usan.
    Purge,
    /// Enviar a una biblioteca los recursos seleccionados.
    SendToLibrary,
    /// Ir a un recurso en su catálogo.
    SelectResource(neodapus_domain::ResourceId),
    // Navegación y entorno
    OpenView(ViewId),
    FocusSearch,
    ToggleExplorer,
    ToggleContext,
    ToggleRibbon,
    ToggleTheme,
    ResetLayout,
    ShowMessages,
    Shortcuts,
    About,
}

impl Action {
    /// Acciones que descartan la obra abierta y requieren confirmar si hay cambios.
    pub fn discards_project(&self) -> bool {
        matches!(
            self,
            Action::NewProject
                | Action::OpenProjectDialog
                | Action::OpenPath(_)
                | Action::OpenDemo
                | Action::CloseProject
                | Action::Exit
                | Action::Restore
        )
    }

    /// Acciones de la hoja de presupuesto: no hacen nada en una biblioteca (D‑150).
    pub fn is_for_the_sheet(&self) -> bool {
        matches!(
            self,
            Action::InsertGroup
                | Action::InsertGroupChild
                | Action::InsertConcept
                | Action::MoveUp
                | Action::MoveDown
                | Action::Indent
                | Action::Outdent
                | Action::ExpandAll
                | Action::CollapseAll
                | Action::ShowLevel(_)
                | Action::GroupsSummary
                | Action::ExplosionOptions
                | Action::ShowBreakdown
                | Action::BreakdownTab
                | Action::EditActive
                | Action::FocusFilter
                | Action::Recalculate
                | Action::SelectNode(_)
                | Action::GroupSelection
                | Action::MassEdit
                | Action::FindReplace
                | Action::Renumber
                | Action::FilterColumn(_)
                | Action::ClearColumnFilters
                | Action::PasteWizard
        )
    }
}
