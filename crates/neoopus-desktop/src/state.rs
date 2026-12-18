//! Estado de la interfaz que no pertenece a la obra: preferencias de
//! distribución (persistentes entre sesiones) y estado de cada vista.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use neoopus_domain::{NodeField, NodeId, ResourceId, ResourceKind};
use serde::{Deserialize, Serialize};

use crate::theme::ThemeMode;

/// Columnas de la hoja de presupuesto.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BudgetColumn {
    Code,
    Description,
    Unit,
    Quantity,
    UnitPrice,
    Amount,
    Share,
    Origin,
}

impl BudgetColumn {
    pub const ALL: [BudgetColumn; 8] = [
        Self::Code,
        Self::Description,
        Self::Unit,
        Self::Quantity,
        Self::UnitPrice,
        Self::Amount,
        Self::Share,
        Self::Origin,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Code => "Clave",
            Self::Description => "Descripción",
            Self::Unit => "Unidad",
            Self::Quantity => "Cantidad",
            Self::UnitPrice => "P. unitario",
            Self::Amount => "Importe",
            Self::Share => "% del total",
            Self::Origin => "Origen del PU",
        }
    }

    /// Campo editable que corresponde a la columna, si lo hay.
    pub fn field(self) -> Option<NodeField> {
        match self {
            Self::Code => Some(NodeField::Code),
            Self::Description => Some(NodeField::Description),
            Self::Unit => Some(NodeField::Unit),
            Self::Quantity => Some(NodeField::Quantity),
            Self::UnitPrice => Some(NodeField::UnitPrice),
            _ => None,
        }
    }

    pub fn default_width(self) -> f32 {
        match self {
            Self::Code => 90.0,
            Self::Description => 420.0,
            Self::Unit => 56.0,
            Self::Quantity => 96.0,
            Self::UnitPrice => 110.0,
            Self::Amount => 128.0,
            Self::Share => 72.0,
            Self::Origin => 92.0,
        }
    }

    pub fn is_numeric(self) -> bool {
        matches!(self, Self::Quantity | Self::UnitPrice | Self::Amount | Self::Share)
    }

    /// La descripción no se puede ocultar: es el ancla de la hoja.
    pub fn can_hide(self) -> bool {
        !matches!(self, Self::Description)
    }
}

/// Pestañas del explorador lateral.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExplorerTab {
    #[default]
    Project,
    Views,
    Reports,
    Parametric,
}

impl ExplorerTab {
    pub const ALL: [ExplorerTab; 4] = [Self::Project, Self::Views, Self::Reports, Self::Parametric];
    pub fn label(self) -> &'static str {
        match self {
            Self::Project => "Proyecto",
            Self::Views => "Vistas",
            Self::Reports => "Reportes",
            Self::Parametric => "Paramétricas",
        }
    }
}

/// Pestañas del panel contextual inferior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContextTab {
    #[default]
    Detail,
    Matrix,
    Takeoff,
    Notes,
    Validation,
    Messages,
}

impl ContextTab {
    pub const ALL: [ContextTab; 6] =
        [Self::Detail, Self::Matrix, Self::Takeoff, Self::Notes, Self::Validation, Self::Messages];
    pub fn label(self) -> &'static str {
        match self {
            Self::Detail => "Detalle",
            Self::Matrix => "Matriz",
            Self::Takeoff => "Generadores",
            Self::Notes => "Notas",
            Self::Validation => "Validación",
            Self::Messages => "Mensajes",
        }
    }
}

/// Preferencias persistentes del usuario.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: ThemeMode,
    pub show_explorer: bool,
    pub show_context: bool,
    pub ribbon_collapsed: bool,
    pub explorer_tab: ExplorerTab,
    pub context_tab: ContextTab,
    pub hidden_columns: HashSet<BudgetColumn>,
    pub recent: Vec<PathBuf>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Light,
            show_explorer: true,
            show_context: true,
            ribbon_collapsed: false,
            explorer_tab: ExplorerTab::Project,
            context_tab: ContextTab::Detail,
            hidden_columns: [BudgetColumn::Origin].into(),
            recent: Vec::new(),
        }
    }
}

impl Prefs {
    pub const MAX_RECENT: usize = 8;

    pub fn push_recent(&mut self, p: PathBuf) {
        self.recent.retain(|x| x != &p);
        self.recent.insert(0, p);
        self.recent.truncate(Self::MAX_RECENT);
    }

    pub fn visible_columns(&self) -> Vec<BudgetColumn> {
        BudgetColumn::ALL.into_iter().filter(|c| !self.hidden_columns.contains(c)).collect()
    }
}

/// Celda en edición.
#[derive(Clone, Debug, PartialEq)]
pub struct CellEdit {
    pub id: NodeId,
    pub column: BudgetColumn,
    pub buffer: String,
    pub error: Option<String>,
    pub request_focus: bool,
}

/// Estado de la hoja de presupuesto.
#[derive(Clone, Debug, Default)]
pub struct BudgetViewState {
    pub selection: BTreeSet<NodeId>,
    pub active: Option<NodeId>,
    pub anchor: Option<NodeId>,
    pub collapsed: HashSet<NodeId>,
    pub editing: Option<CellEdit>,
    pub filter: String,
    pub scroll_to: Option<NodeId>,
}

impl BudgetViewState {
    pub fn select_only(&mut self, id: NodeId) {
        self.selection.clear();
        self.selection.insert(id);
        self.active = Some(id);
        self.anchor = Some(id);
    }

    /// Quita de la selección los elementos que ya no existen.
    pub fn prune(&mut self, exists: impl Fn(NodeId) -> bool) {
        self.selection.retain(|id| exists(*id));
        self.collapsed.retain(|id| exists(*id));
        if self.active.is_some_and(|a| !exists(a)) {
            self.active = self.selection.iter().next().copied();
        }
        if self.anchor.is_some_and(|a| !exists(a)) {
            self.anchor = self.active;
        }
        if self.editing.as_ref().is_some_and(|e| !exists(e.id)) {
            self.editing = None;
        }
    }
}

/// Columnas de los catálogos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CatalogColumn {
    Code,
    Description,
    Unit,
    Family,
    Cost,
    Date,
}

impl CatalogColumn {
    pub const ALL: [CatalogColumn; 6] =
        [Self::Code, Self::Description, Self::Unit, Self::Family, Self::Cost, Self::Date];
    pub fn label(self) -> &'static str {
        match self {
            Self::Code => "Clave",
            Self::Description => "Descripción",
            Self::Unit => "Unidad",
            Self::Family => "Familia",
            Self::Cost => "Costo",
            Self::Date => "Fecha de costo",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CatalogViewState {
    pub filter: String,
    pub sort: CatalogColumn,
    pub ascending: bool,
    pub selection: BTreeSet<ResourceId>,
}

impl Default for CatalogViewState {
    fn default() -> Self {
        Self { filter: String::new(), sort: CatalogColumn::Code, ascending: true, selection: BTreeSet::new() }
    }
}

/// Estado de todas las vistas.
#[derive(Clone, Debug, Default)]
pub struct ViewStates {
    pub budget: BudgetViewState,
    /// Nota en edición en el panel contextual: (elemento, texto).
    pub notes: Option<(NodeId, String)>,
    pub catalogs: HashMap<ResourceKind, CatalogViewState>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_list_is_unique_and_bounded() {
        let mut p = Prefs::default();
        for i in 0..12 {
            p.push_recent(PathBuf::from(format!("/o/{i}")));
        }
        p.push_recent(PathBuf::from("/o/5"));
        assert_eq!(p.recent.len(), Prefs::MAX_RECENT);
        assert_eq!(p.recent[0], PathBuf::from("/o/5"));
        assert_eq!(p.recent.iter().filter(|x| x.as_path() == std::path::Path::new("/o/5")).count(), 1);
    }

    #[test]
    fn description_column_always_visible() {
        let mut p = Prefs::default();
        p.hidden_columns.insert(BudgetColumn::Code);
        let v = p.visible_columns();
        assert!(v.contains(&BudgetColumn::Description));
        assert!(!v.contains(&BudgetColumn::Code));
        assert!(!BudgetColumn::Description.can_hide());
    }

    #[test]
    fn prune_drops_missing_nodes() {
        let mut s = BudgetViewState::default();
        s.select_only(NodeId(1));
        s.selection.insert(NodeId(2));
        s.collapsed.insert(NodeId(1));
        s.prune(|id| id == NodeId(2));
        assert_eq!(s.selection.iter().copied().collect::<Vec<_>>(), vec![NodeId(2)]);
        assert_eq!(s.active, Some(NodeId(2)));
        assert!(s.collapsed.is_empty());
    }
}
