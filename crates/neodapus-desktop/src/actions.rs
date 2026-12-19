//! Acciones de la interfaz. Botones, menús y atajos solo encolan acciones;
//! `NeoApp::dispatch` las ejecuta en un único lugar.

use std::path::PathBuf;

use neodapus_app::ViewId;
use neodapus_domain::NodeId;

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
}
