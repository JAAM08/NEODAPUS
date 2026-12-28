//! Estado de la interfaz que no pertenece a la obra: preferencias de
//! distribución (persistentes entre sesiones) y estado de cada vista.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

use neodapus_app::filters::ColumnFilter;
use neodapus_app::resource_list::{self, ListQuery, ListView};
use neodapus_app::{Session, ViewId};
use neodapus_domain::{ColumnKey, CostPart, NodeId, ResourceColumn, ResourceId, ResourceKind, ResourceList, VersionId};
use serde::{Deserialize, Serialize};

use crate::theme::ThemeMode;

/// Columnas propias de la hoja (definidas en el dominio; se guardan con la obra).
pub use neodapus_domain::BuiltinColumn as BudgetColumn;

/// Extensiones de interfaz para las columnas propias.
pub trait ColumnExt {
    fn width_px(self) -> f32;
}

impl ColumnExt for BudgetColumn {
    fn width_px(self) -> f32 {
        f32::from(self.default_width())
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
    /// Historial de precios del recurso elegido.
    Prices,
    /// Lo que se ha cotizado del recurso elegido.
    Quotes,
    Validation,
    Messages,
}

impl ContextTab {
    pub const ALL: [ContextTab; 8] = [
        Self::Breakdown,
        Self::Takeoff,
        Self::Notes,
        Self::Detail,
        Self::Prices,
        Self::Quotes,
        Self::Validation,
        Self::Messages,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Breakdown => "Desglose",
            Self::Detail => "Detalle",
            Self::Takeoff => "Generadores",
            Self::Notes => "Notas",
            Self::Prices => "Precios",
            Self::Quotes => "Cotizaciones",
            Self::Validation => "Validación",
            Self::Messages => "Mensajes",
        }
    }

    /// Es de un renglón de la hoja de presupuesto.
    pub fn is_of_the_sheet(self) -> bool {
        matches!(self, Self::Breakdown | Self::Takeoff | Self::Notes | Self::Detail)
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
    pub recent: Vec<PathBuf>,
    /// Todas las obras que se han abierto, para buscar en ellas.
    pub projects: Vec<PathBuf>,
    /// Último acceso a cada obra reciente, ya formateado (dd/mm/aaaa hh:mm).
    pub recent_access: HashMap<PathBuf, String>,
    /// Carpeta donde se proponen las obras nuevas.
    pub default_dir: Option<PathBuf>,
    /// Conceptos en dos renglones («ajustar renglones a textos»).
    pub wrap_rows: bool,
    /// Bibliotecas registradas y cuál es la activa.
    pub libraries: neodapus_app::libraries::Registry,
    /// Proponer a la biblioteca activa cada recurso nuevo de la obra (manual, págs. 55 y 147).
    pub propose_new: bool,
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
            recent: Vec::new(),
            projects: Vec::new(),
            recent_access: HashMap::new(),
            default_dir: None,
            wrap_rows: true,
            libraries: Default::default(),
            propose_new: false,
        }
    }
}

impl Prefs {
    pub const MAX_RECENT: usize = 8;

    pub fn push_recent(&mut self, p: PathBuf) {
        for list in [&mut self.recent, &mut self.projects] {
            list.retain(|x| x != &p);
        }
        self.projects.insert(0, p.clone());
        self.recent_access.insert(p.clone(), chrono::Local::now().format("%d/%m/%Y %H:%M").to_string());
        self.recent.insert(0, p);
        self.recent.truncate(Self::MAX_RECENT);
        let keep: HashSet<PathBuf> = self.recent.iter().cloned().collect();
        self.recent_access.retain(|k, _| keep.contains(k));
    }

    /// Obras en que se puede buscar: las que se han abierto alguna vez.
    pub fn known_projects(&self) -> Vec<PathBuf> {
        neodapus_app::sources::distinct(self.recent.iter().chain(&self.projects).cloned())
    }
}

/// Celda en edición.
#[derive(Clone, Debug, PartialEq)]
pub struct CellEdit {
    pub id: NodeId,
    pub column: ColumnKey,
    pub buffer: String,
    pub error: Option<String>,
    pub request_focus: bool,
    /// Recién abierta: el cuadro de texto todavía recuerda lo de la celda anterior.
    pub fresh: bool,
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
    /// Filtros por columna (se combinan con «y»).
    pub column_filters: Vec<ColumnFilter>,
    /// Renglones cortados: se mueven al pegar. Se guarda también el texto que
    /// se puso en el portapapeles para reconocerlo.
    pub cut: Option<(BTreeSet<NodeId>, String)>,
    /// Anchos medidos de las columnas al empezar a arrastrar un borde.
    pub width_baseline: Option<Vec<f32>>,
    /// Renglón sobre el que se arrastra y en qué parte (para la guía visual).
    pub drop_hint: Option<(NodeId, DropZone)>,
}

/// Parte del renglón donde se soltaría lo que se arrastra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropZone {
    Before,
    Inside,
    After,
}

impl DropZone {
    /// Zona según la posición vertical relativa (0 = borde superior, 1 = inferior).
    pub fn from_fraction(t: f32, is_group: bool) -> Self {
        if is_group {
            if t < 0.3 {
                Self::Before
            } else if t > 0.7 {
                Self::After
            } else {
                Self::Inside
            }
        } else if t < 0.5 {
            Self::Before
        } else {
            Self::After
        }
    }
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

/// Dónde se ve una lista de recursos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ListPlace {
    Catalog(ResourceKind),
    All,
    /// Los recursos de la rama elegida en «Familias y subfamilias».
    Families,
}

impl ListPlace {
    pub fn of(view: ViewId) -> Option<Self> {
        Some(match view {
            ViewId::Catalog(kind) => Self::Catalog(kind),
            ViewId::AllResources => Self::All,
            ViewId::Families => Self::Families,
            _ => return None,
        })
    }

    pub fn view(self) -> ViewId {
        match self {
            Self::Catalog(kind) => ViewId::Catalog(kind),
            Self::All => ViewId::AllResources,
            Self::Families => ViewId::Families,
        }
    }

    /// Qué recursos y qué columnas tiene. Familias usa las columnas de «Todos».
    pub fn list(self) -> ResourceList {
        match self {
            Self::Catalog(kind) => ResourceList::Kind(kind),
            Self::All | Self::Families => ResourceList::All,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Families => "familias",
            p => p.list().key(),
        }
    }
}

/// Celda de una lista de recursos en edición.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceEdit {
    pub id: ResourceId,
    pub column: ResourceColumn,
    pub buffer: String,
    pub error: Option<String>,
    pub request_focus: bool,
    /// Recién abierta: el cuadro de texto todavía recuerda lo de la celda anterior.
    pub fresh: bool,
}

/// Lo calculado de una lista y con qué: vale mientras no cambie nada de eso.
#[derive(Clone, Debug)]
struct Cached {
    revision: u64,
    query: ListQuery,
    keep: Option<ResourceId>,
    view: Rc<ListView>,
}

/// Estado de una lista de recursos: qué se ve, la selección y la celda abierta.
#[derive(Clone, Debug)]
pub struct ResourceListState {
    pub query: ListQuery,
    pub selection: BTreeSet<ResourceId>,
    pub active: Option<ResourceId>,
    pub anchor: Option<ResourceId>,
    /// Última columna pulsada: F2 edita ahí.
    pub column: Option<ResourceColumn>,
    pub editing: Option<ResourceEdit>,
    pub scroll_to: Option<ResourceId>,
    /// Desplazamiento y alto visible de la lista en el último cuadro.
    pub viewport: (f32, f32),
    /// Anchos medidos al empezar a arrastrar un borde.
    pub width_baseline: Option<Vec<f32>>,
    /// Columnas y anchos con los que se dibujó la tabla.
    pub layout: Option<(Vec<ResourceColumn>, Vec<u32>)>,
    cached: Option<Cached>,
    /// Cuántas veces se calculó la lista: una por cambio, no una por cuadro.
    pub builds: usize,
}

impl ResourceListState {
    pub fn new(list: ResourceList) -> Self {
        Self {
            query: ListQuery::initial(list),
            selection: BTreeSet::new(),
            active: None,
            anchor: None,
            column: None,
            editing: None,
            scroll_to: None,
            viewport: (0.0, 0.0),
            layout: None,
            width_baseline: None,
            cached: None,
            builds: 0,
        }
    }

    /// Lo que se ve de la lista. Solo se calcula si cambió la obra o la consulta.
    pub fn view(&mut self, session: &Session, list: ResourceList) -> Rc<ListView> {
        let (revision, keep) = (session.revision(), self.editing.as_ref().map(|e| e.id));
        if let Some(c) = &self.cached
            && (c.revision, c.keep) == (revision, keep)
            && c.query == self.query
        {
            return c.view.clone();
        }
        let view = Rc::new(resource_list::build(&session.doc().catalog, session.costs(), list, &self.query, keep));
        self.builds += 1;
        self.cached = Some(Cached { revision, query: self.query.clone(), keep, view: view.clone() });
        view
    }

    pub fn select_only(&mut self, id: ResourceId) {
        self.selection = [id].into();
        (self.active, self.anchor) = (Some(id), Some(id));
    }

    /// Selecciona varios; el primero queda como activo.
    pub fn select_all(&mut self, ids: &[ResourceId]) {
        self.selection = ids.iter().copied().collect();
        (self.active, self.anchor) = (ids.first().copied(), ids.first().copied());
    }

    /// Clic en un renglón de la lista `rows`, con las teclas de siempre: Ctrl agrega
    /// o quita, Mayús extiende desde el último.
    pub fn click(&mut self, id: ResourceId, m: egui::Modifiers, rows: &[ResourceId]) {
        if m.shift {
            self.extend_to(id, rows);
        } else if m.command {
            if !self.selection.remove(&id) {
                self.selection.insert(id);
            }
            (self.active, self.anchor) = (Some(id), Some(id));
        } else {
            self.select_only(id);
        }
    }

    /// Selecciona desde el ancla hasta `id`.
    pub fn extend_to(&mut self, id: ResourceId, rows: &[ResourceId]) {
        let at = |x: ResourceId| rows.iter().position(|r| *r == x);
        let Some(to) = at(id) else { return };
        let from = self.anchor.and_then(at).unwrap_or(to);
        self.selection = rows[from.min(to)..=from.max(to)].iter().copied().collect();
        self.active = Some(id);
    }

    /// Desplazamiento para que se vea el renglón `i`, de alto `row`; `None` si ya se ve.
    pub fn scroll_offset(&self, i: usize, row: f32) -> Option<f32> {
        let (top, height) = self.viewport;
        let y = i as f32 * row;
        if height <= 0.0 {
            // La lista todavía no se dibuja: se deja con unos renglones encima.
            Some((y - 5.0 * row).max(0.0))
        } else if y < top {
            Some(y)
        } else if y + row > top + height {
            Some((y + row - height).max(0.0))
        } else {
            None
        }
    }

    /// Olvida los recursos que ya no están en la lista de su naturaleza.
    pub fn prune(&mut self, exists: impl Fn(ResourceId) -> bool) {
        self.selection.retain(|id| exists(*id));
        for x in [&mut self.active, &mut self.anchor, &mut self.scroll_to] {
            if x.is_some_and(|id| !exists(id)) {
                *x = None;
            }
        }
        if self.editing.as_ref().is_some_and(|e| !exists(e.id)) {
            self.editing = None;
        }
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
#[derive(Default)]
pub struct ViewStates {
    pub budget: BudgetViewState,
    /// Tipos contraídos en las vistas agrupadas por tipo de la explosión de insumos.
    pub grouped_collapsed: HashSet<ResourceKind>,
    /// Filtro de las vistas agrupadas por tipo.
    pub grouped_filter: String,
    /// Ficha activa del desglose (None = todos los tipos de insumo).
    pub breakdown_kind: Option<ResourceKind>,
    /// Nota en edición en el panel contextual.
    pub notes: Option<crate::drafts::NoteDraft>,
    /// Las listas de recursos que se han abierto.
    pub lists: HashMap<ListPlace, ResourceListState>,
    /// Dónde se dibujó la lista de recursos en este cuadro, para soltar ahí.
    pub list_area: Option<egui::Rect>,
    pub families: FamiliesState,
    pub duplicates: crate::views::duplicates::DuplicatesState,
    /// La búsqueda global incluye también recursos inactivos.
    pub search_inactive: bool,
    pub explosion: ExplosionOptions,
    /// Panel «Matrices donde se usa» bajo los catálogos.
    pub usage_panel: bool,
    /// Panel de documentos adjuntos bajo los catálogos. A lo más uno de los dos.
    pub documents_panel: bool,
    pub documents: crate::views::documents::DocumentsState,
    pub where_used: crate::views::where_used::WhereUsedState,
    pub versions: VersionsViewState,
    pub library: LibraryViewState,
    pub reference: crate::views::reference::ReferenceState,
    pub fields: FieldsViewState,
    pub cost_formulas: CostFormulasState,
    /// Proveedores, cotizaciones y comparativo.
    pub purchasing: crate::views::purchasing::PurchasingState,
}

impl ViewStates {
    /// La lista de ese lugar, con su estado inicial si no se había abierto.
    pub fn list(&mut self, place: ListPlace) -> &mut ResourceListState {
        self.lists.entry(place).or_insert_with(|| ResourceListState::new(place.list()))
    }
}

/// Estado de «Familias y subfamilias».
#[derive(Clone, Debug, Default)]
pub struct FamiliesState {
    /// Alta o cambio de nombre en curso.
    pub naming: Option<FamilyNaming>,
    pub removing: Option<FamilyMove>,
    pub merging: Option<FamilyMove>,
    pub error: Option<String>,
}

/// Nombre de familia que se escribe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyNaming {
    pub target: FamilyTarget,
    pub name: String,
    pub request_focus: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FamilyTarget {
    /// Alta: familia, o subfamilia de la que se da.
    New(Option<u64>),
    Rename(u64),
}

/// Familia que se elimina o se fusiona, y a dónde van sus recursos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FamilyMove {
    pub id: u64,
    pub to: Option<u64>,
}

/// Estado de «Fórmulas de costo»: la fórmula en edición y los datos de la prueba.
#[derive(Clone, Debug, Default)]
pub struct CostFormulasState {
    pub editing: Option<(ResourceKind, CostPart)>,
    pub text: String,
    /// La fórmula que tenía la obra al empezar.
    pub original: String,
    pub request_focus: bool,
    /// Se acaba de elegir otra fórmula.
    pub fresh: bool,
    /// Recurso del que se tomaron los datos de la prueba.
    pub sample: Option<ResourceId>,
    /// Costo nacional, costo extranjero e índices 1 a 6, como se escriben.
    pub national: String,
    pub foreign: String,
    pub indices: [String; 6],
}

/// Estado de la vista de versiones.
#[derive(Clone, Debug, Default)]
pub struct VersionsViewState {
    pub selected: Option<VersionId>,
    /// Pide confirmación para congelar o restaurar.
    pub confirm: Option<VersionConfirm>,
    pub rename: Option<(VersionId, String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionConfirm {
    Freeze(VersionId),
    Restore(VersionId),
    Delete(VersionId),
}

/// Estado de «Obras en carpeta».
#[derive(Clone, Debug, Default)]
pub struct LibraryViewState {
    pub folder: String,
    pub recursive: bool,
    pub query: String,
    pub scan: Option<neodapus_app::library::FolderScan>,
    pub selected: BTreeSet<PathBuf>,
    pub dest: String,
    /// Respaldar todas las seleccionadas en un solo archivo `.zip`.
    pub zip: bool,
    pub last_backup: Vec<neodapus_app::library::BackupOutcome>,
    /// `.zip` creado en el último respaldo comprimido.
    pub last_zip: Option<PathBuf>,
    pub error: Option<String>,
}

/// Formulario de campo personalizado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDraft {
    /// `None` = campo nuevo.
    pub editing: Option<neodapus_domain::FieldId>,
    pub name: String,
    /// 0 = texto, 1 = número, 2 = fórmula.
    pub kind: u8,
    pub decimals: u32,
    pub expression: String,
    pub sum_in_groups: bool,
}

impl Default for FieldDraft {
    fn default() -> Self {
        Self {
            editing: None,
            name: String::new(),
            kind: 1,
            decimals: 2,
            expression: String::new(),
            sum_in_groups: true,
        }
    }
}

impl FieldDraft {
    pub fn kind(&self) -> neodapus_domain::CustomFieldKind {
        use neodapus_domain::CustomFieldKind as K;
        match self.kind {
            0 => K::Text,
            1 => K::Number { decimals: self.decimals },
            _ => K::Formula {
                expression: self.expression.trim().to_string(),
                decimals: self.decimals,
                sum_in_groups: self.sum_in_groups,
            },
        }
    }
    pub fn from_field(f: &neodapus_domain::CustomField) -> Self {
        use neodapus_domain::CustomFieldKind as K;
        let (kind, decimals, expression, sum) = match &f.kind {
            K::Text => (0, 0, String::new(), false),
            K::Number { decimals } => (1, *decimals, String::new(), false),
            K::Formula { expression, decimals, sum_in_groups } => (2, *decimals, expression.clone(), *sum_in_groups),
        };
        Self { editing: Some(f.id), name: f.name.clone(), kind, decimals, expression, sum_in_groups: sum }
    }
}

/// Estado de la vista de campos personalizados.
#[derive(Clone, Debug, Default)]
pub struct FieldsViewState {
    pub draft: FieldDraft,
    pub import_report: Vec<String>,
    /// Se ve la parte de los catálogos y no la de la hoja. En una biblioteca, siempre.
    pub of_catalogs: bool,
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
        assert!(p.known_projects().len() > Prefs::MAX_RECENT, "para buscar valen todas las que se abrieron");
        assert_eq!(p.known_projects().iter().filter(|x| x.ends_with("5")).count(), 1);
        assert_eq!(p.recent[0], PathBuf::from("/o/5"));
        assert_eq!(p.recent.iter().filter(|x| x.as_path() == std::path::Path::new("/o/5")).count(), 1);
    }

    #[test]
    fn description_column_cannot_be_hidden() {
        assert!(!BudgetColumn::Description.can_hide());
        assert!(BudgetColumn::Code.width_px() > 0.0);
    }

    #[test]
    fn catalog_selection_with_the_usual_keys() {
        use egui::Modifiers as M;
        let rows: Vec<ResourceId> = [5, 3, 9, 1].map(ResourceId).to_vec();
        let mut s = ResourceListState::new(ResourceList::All);
        let picked = |s: &ResourceListState| s.selection.iter().map(|r| r.0).collect::<Vec<_>>();
        s.click(rows[1], M::NONE, &rows);
        s.click(rows[3], M::SHIFT, &rows);
        assert_eq!((picked(&s), s.active), (vec![1, 3, 9], Some(rows[3])));
        s.click(rows[0], M::SHIFT, &rows);
        assert_eq!(picked(&s), [3, 5], "Mayús extiende siempre desde el ancla");
        s.click(rows[2], M::COMMAND, &rows);
        s.click(rows[0], M::COMMAND, &rows);
        assert_eq!(picked(&s), [3, 9]);
        s.viewport = (100.0, 200.0);
        let offsets = [2, 6, 20].map(|i| s.scroll_offset(i, 20.0));
        assert_eq!(offsets, [Some(40.0), None, Some(220.0)], "solo se mueve lo necesario");
        s.prune(|id| id == rows[2]);
        assert_eq!((picked(&s), s.active), (vec![9], None));
    }

    #[test]
    fn drop_zones() {
        assert_eq!(DropZone::from_fraction(0.1, true), DropZone::Before);
        assert_eq!(DropZone::from_fraction(0.5, true), DropZone::Inside);
        assert_eq!(DropZone::from_fraction(0.9, true), DropZone::After);
        assert_eq!(DropZone::from_fraction(0.5, false), DropZone::After);
        assert_eq!(DropZone::from_fraction(0.2, false), DropZone::Before);
    }

    #[test]
    fn field_draft_roundtrip() {
        let f = neodapus_domain::CustomField {
            id: neodapus_domain::FieldId(3),
            name: "Total".into(),
            kind: neodapus_domain::CustomFieldKind::Formula {
                expression: "cantidad*2".into(),
                decimals: 1,
                sum_in_groups: false,
            },
        };
        let d = FieldDraft::from_field(&f);
        assert_eq!(d.kind(), f.kind);
        assert_eq!(d.editing, Some(f.id));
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
