//! Estado de la interfaz que no pertenece a la obra: preferencias de
//! distribución (persistentes entre sesiones) y estado de cada vista.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use neodapus_domain::{NodeField, NodeId, ResourceId, ResourceKind};
use serde::{Deserialize, Serialize};

use crate::theme::ThemeMode;

/// Columnas de la hoja de presupuesto.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BudgetColumn {
    RowNumber,
    Kind,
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
    pub const ALL: [BudgetColumn; 10] = [
        Self::RowNumber,
        Self::Kind,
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
            Self::RowNumber => "#",
            Self::Kind => "Tipo",
            Self::Code => "Partida",
            Self::Description => "Concepto",
            Self::Unit => "Unidad",
            Self::Quantity => "Cantidad",
            Self::UnitPrice => "PU",
            Self::Amount => "Importe",
            Self::Share => "%",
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
            Self::RowNumber => 34.0,
            Self::Kind => 128.0,
            Self::Code => 74.0,
            Self::Description => 400.0,
            Self::Unit => 50.0,
            Self::Quantity => 88.0,
            Self::UnitPrice => 100.0,
            Self::Amount => 128.0,
            Self::Share => 60.0,
            Self::Origin => 92.0,
        }
    }

    pub fn is_numeric(self) -> bool {
        matches!(self, Self::Quantity | Self::UnitPrice | Self::Amount | Self::Share | Self::RowNumber)
    }

    /// La descripción no se puede ocultar: es el ancla de la hoja.
    pub fn can_hide(self) -> bool {
        !matches!(self, Self::Description)
    }
}

/// Exploradores del costado derecho (pestañas verticales).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RightPanel {
    Reports,
    Parametric,
}

impl RightPanel {
    pub const ALL: [RightPanel; 2] = [Self::Reports, Self::Parametric];
    pub fn label(self) -> &'static str {
        match self {
            Self::Reports => "Explorador de reportes",
            Self::Parametric => "Explorador de paramétricos",
        }
    }
}

/// Pestañas del panel contextual inferior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContextTab {
    /// Desglose del concepto: fichas por tipo de insumo y su tabla.
    #[default]
    Breakdown,
    Takeoff,
    Notes,
    Detail,
    Validation,
    Messages,
}

impl ContextTab {
    pub const ALL: [ContextTab; 6] =
        [Self::Breakdown, Self::Takeoff, Self::Notes, Self::Detail, Self::Validation, Self::Messages];
    pub fn label(self) -> &'static str {
        match self {
            Self::Breakdown => "Desglose",
            Self::Detail => "Detalle",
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
    pub right_panel: Option<RightPanel>,
    pub context_tab: ContextTab,
    pub hidden_columns: HashSet<BudgetColumn>,
    pub recent: Vec<PathBuf>,
    /// Último acceso a cada obra reciente, ya formateado (dd/mm/aaaa hh:mm).
    pub recent_access: HashMap<PathBuf, String>,
    /// Carpeta donde se proponen las obras nuevas.
    pub default_dir: Option<PathBuf>,
    /// Conceptos en dos renglones («ajustar renglones a textos»).
    pub wrap_rows: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Light,
            show_explorer: true,
            show_context: true,
            ribbon_collapsed: false,
            right_panel: None,
            context_tab: ContextTab::Breakdown,
            hidden_columns: [BudgetColumn::Origin].into(),
            recent: Vec::new(),
            recent_access: HashMap::new(),
            default_dir: None,
            wrap_rows: true,
        }
    }
}

impl Prefs {
    pub const MAX_RECENT: usize = 8;

    pub fn push_recent(&mut self, p: PathBuf) {
        self.recent.retain(|x| x != &p);
        self.recent_access.insert(p.clone(), chrono::Local::now().format("%d/%m/%Y %H:%M").to_string());
        self.recent.insert(0, p);
        self.recent.truncate(Self::MAX_RECENT);
        let keep: HashSet<PathBuf> = self.recent.iter().cloned().collect();
        self.recent_access.retain(|k, _| keep.contains(k));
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
    /// Solo para la corrida de capturas: muestra el menú contextual de este renglón.
    pub preview_menu: Option<NodeId>,
    /// «Resumen de agrupadores»: oculta los conceptos.
    pub groups_only: bool,
    /// Pedir foco para el filtro en el siguiente cuadro.
    pub focus_filter: bool,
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
    Cost,
    SecondaryCost,
    UnitCost,
    Date,
    Family,
}

impl CatalogColumn {
    pub const ALL: [CatalogColumn; 8] = [
        Self::Code,
        Self::Description,
        Self::Unit,
        Self::Cost,
        Self::SecondaryCost,
        Self::UnitCost,
        Self::Date,
        Self::Family,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Code => "Clave",
            Self::Description => "Descripción",
            Self::Unit => "Unidad",
            Self::Cost => "Costo base",
            Self::SecondaryCost => "Costo base 2ª moneda",
            Self::UnitCost => "Costo unitario",
            Self::Date => "Fecha",
            Self::Family => "Familia",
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

/// Hasta qué nivel se explotan los insumos (la explosión real llega en M1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ExplodeDepth {
    #[default]
    Basic,
    FirstLevel,
    Composite,
    CompositeFirstLevel,
}

impl ExplodeDepth {
    pub const ALL: [ExplodeDepth; 4] = [Self::Basic, Self::FirstLevel, Self::Composite, Self::CompositeFirstLevel];
    pub fn label(self) -> &'static str {
        match self {
            Self::Basic => "Insumos básicos",
            Self::FirstLevel => "Primer nivel de composición",
            Self::Composite => "Insumos compuestos",
            Self::CompositeFirstLevel => "Compuestos en primer nivel",
        }
    }
}

/// Opciones con que se arma la explosión de insumos.
#[derive(Clone, Debug)]
pub struct ExplosionOptions {
    /// Solo los conceptos seleccionados en la hoja (si no, todo el presupuesto).
    pub selected_only: bool,
    pub depth: ExplodeDepth,
    pub include: HashSet<ResourceKind>,
}

impl Default for ExplosionOptions {
    fn default() -> Self {
        Self { selected_only: false, depth: ExplodeDepth::Basic, include: ResourceKind::ALL.into_iter().collect() }
    }
}

/// Estado de todas las vistas.
#[derive(Clone, Debug, Default)]
pub struct ViewStates {
    pub budget: BudgetViewState,
    /// Tipos contraídos en las vistas agrupadas por tipo (todos los insumos, explosión).
    pub grouped_collapsed: HashSet<ResourceKind>,
    /// Filtro de las vistas agrupadas por tipo.
    pub grouped_filter: String,
    /// Ficha activa del desglose (None = todos los tipos de insumo).
    pub breakdown_kind: Option<ResourceKind>,
    /// Nota en edición en el panel contextual: (elemento, texto).
    pub notes: Option<(NodeId, String)>,
    pub catalogs: HashMap<ResourceKind, CatalogViewState>,
    pub explosion: ExplosionOptions,
    /// Panel «Matrices donde se usa» bajo los catálogos.
    pub usage_panel: bool,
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
