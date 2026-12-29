//! Buscador de recursos (manual, págs. 61 a 65; diseño §6.4). Busca en la biblioteca activa,
//! en otras obras y en la obra; lo elegido se copia al catálogo o, si ya está en la obra, se
//! enseña ahí.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::{Align, Key, Layout, Modifiers, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::ProjectDocument;
use neodapus_app::filters::ListFilter;
use neodapus_app::resource_list::OldPrices;
use neodapus_app::resource_search::{ResourceQuery, SearchField};
use neodapus_app::sources::{
    ALL_DATED, Book, FamilyChoice, Hit, MIXED_CURRENCIES, Shelf, SortBy, SourceQuery, family_names, mixed_currencies,
    search, without_price,
};
use neodapus_app::transfer::Pick;
use neodapus_calc::CostTable;
use neodapus_domain::{ResourceColumn as C, ResourceId, ResourceKind, ResourceStatus, ResourceSubkind};

use super::resource::{modal, today};
use super::resource_copy::CopyDraft;
use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::{self, Icon};
use crate::script::mark;
use crate::views::budget::{Nav, nav_target};
use crate::views::catalog::{CostCell, cost_cell, cost_ui, status_ui};

const ROW_H: f32 = 22.0;
pub const COLUMNS: [(SortBy, f32); 9] = [
    (SortBy::Column(C::Status), 40.0),
    (SortBy::Column(C::Code), 96.0),
    (SortBy::Column(C::Description), 0.0),
    (SortBy::Column(C::Unit), 50.0),
    (SortBy::Column(C::FinalCost), 116.0),
    (SortBy::Column(C::PriceDate), 78.0),
    (SortBy::Column(C::Family), 104.0),
    (SortBy::Column(C::Kind), 88.0),
    (SortBy::Source, 120.0),
];

/// Para qué se busca.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// El catálogo desde donde se llamó.
    Catalog,
    /// Lo mismo, desde el botón «Catálogo» de un alta (manual, pág. 61).
    Form,
    /// Los renglones de una cotización, que solo llevan recursos de la obra.
    Quote,
}

/// Uno de los lugares donde se puede buscar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    /// La obra o la biblioteca abierta.
    Own,
    /// La activa: su archivo y su identidad.
    Library(PathBuf, String),
    Project(PathBuf),
}

impl From {
    pub fn path(&self) -> Option<&Path> {
        match self {
            Self::Own => None,
            Self::Library(p, _) | Self::Project(p) => Some(p),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Place {
    pub from: From,
    /// El nombre del archivo hasta que se lee.
    pub name: String,
    pub on: bool,
    /// Lo que se leyó. Ninguno en la obra abierta.
    pub book: Option<Arc<Book>>,
}

/// Dónde se buscó la última vez: la siguiente empieza igual.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Where {
    own: bool,
    library: bool,
    projects: BTreeSet<PathBuf>,
}

impl Default for Where {
    fn default() -> Self {
        Self { own: false, library: true, projects: BTreeSet::new() }
    }
}

/// Lo que se arrastra del buscador a la lista.
#[derive(Clone, Copy, Debug)]
pub struct DragFound;

/// Búsqueda en curso.
#[derive(Clone, Debug)]
pub struct ResourceSearchDraft {
    pub query: SourceQuery,
    /// Lo último que se buscó, con sus resultados.
    pub searched: Option<SourceQuery>,
    pub places: Vec<Place>,
    /// Los resultados. Su `source` es el lugar en `places`.
    pub found: Vec<Hit>,
    pub active: Option<Hit>,
    pub marked: BTreeSet<Hit>,
    pub sort: Vec<(SortBy, bool)>,
    pub target: Target,
    /// Los días de «precio de más de», como se escriben.
    days: String,
    days_error: Option<String>,
    /// Cuántos no tienen precio y cuántos no dicen su fecha.
    without_price: (usize, usize),
    request_focus: bool,
    scroll: bool,
    /// Falta volver a buscar.
    stale: bool,
    /// Se está llevando lo elegido a la lista con el ratón.
    dragging: bool,
}

impl ResourceSearchDraft {
    fn new(kind: Option<ResourceKind>, target: Target, places: Vec<Place>) -> Self {
        Self {
            query: SourceQuery { base: ResourceQuery { kind, ..Default::default() }, ..Default::default() },
            searched: None,
            places,
            found: Vec::new(),
            active: None,
            marked: BTreeSet::new(),
            sort: vec![(SortBy::Column(C::Code), true)],
            target,
            days: String::new(),
            days_error: None,
            without_price: (0, 0),
            request_focus: true,
            scroll: false,
            stale: false,
            dragging: false,
        }
    }

    /// Para agregar renglones a la cotización que se captura.
    pub fn for_quote() -> Self {
        let own = Place { from: From::Own, name: String::new(), on: true, book: None };
        Self::new(None, Target::Quote, vec![own])
    }

    /// Busca y deja los resultados listos para dibujarse. Es lo que mide `--medir-busqueda`.
    pub fn run(&mut self, app: &NeoApp) {
        let Some(own) = own_shelf(app) else { return };
        let (at, shelves): (Vec<usize>, Vec<Shelf<'_>>) = self
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.on)
            .filter_map(|(i, p)| match &p.book {
                Some(b) => Some((i, b.shelf())),
                None => (p.from == From::Own).then_some((i, own)),
            })
            .unzip();
        let found = search(&shelves, &self.query, &self.sort);
        self.without_price = if self.query.old_prices.is_some() { without_price(&shelves, &found) } else { (0, 0) };
        self.found = found.into_iter().map(|h| Hit { source: at[h.source], id: h.id }).collect();
        self.searched = Some(self.query.clone());
        let all: BTreeSet<Hit> = self.found.iter().copied().collect();
        self.marked.retain(|h| all.contains(h));
        if self.active.is_none_or(|a| !all.contains(&a)) {
            self.active = self.found.first().copied();
        }
        self.scroll = true;
    }

    /// Condiciones por columna sobre los resultados.
    pub fn set_filters(&mut self, rows: Vec<ListFilter>, any: bool) {
        (self.query.filters, self.query.any) = (rows, any);
        self.stale = true;
    }

    /// Los marcados o, si no hay, el seleccionado.
    pub fn chosen(&self) -> Vec<Hit> {
        if self.marked.is_empty() {
            self.active.into_iter().collect()
        } else {
            self.found.iter().copied().filter(|h| self.marked.contains(h)).collect()
        }
    }

    /// Los elegidos que están en el archivo abierto.
    fn own(&self) -> Vec<ResourceId> {
        self.chosen().into_iter().filter(|h| self.places[h.source].from == From::Own).map(|h| h.id).collect()
    }

    fn is_from_others(&self) -> bool {
        self.chosen().iter().any(|h| self.places[h.source].from != From::Own)
    }

    /// Dónde se está buscando, para empezar igual la próxima vez. De lo que no se pudo
    /// elegir se conserva lo que había.
    fn place(&self, last: &Where) -> Where {
        let on = |f: &dyn Fn(&From) -> bool| self.places.iter().find(|p| f(&p.from)).map(|p| p.on);
        let projects: BTreeSet<PathBuf> = self
            .places
            .iter()
            .filter(|p| p.on)
            .filter_map(|p| match &p.from {
                From::Project(p) => Some(p.clone()),
                _ => None,
            })
            .collect();
        let library = on(&|f| matches!(f, From::Library(..)));
        // Sola en la lista, la obra sale marcada aunque nadie la haya elegido.
        let alone = library.is_none() && projects.is_empty();
        let own = if alone { last.own } else { on(&|f| *f == From::Own).unwrap_or(last.own) };
        Where { own, library: library.unwrap_or(last.library), projects }
    }
}

fn own_shelf(app: &NeoApp) -> Option<Shelf<'_>> {
    app.session.as_ref().map(|s| Shelf {
        catalog: &s.doc().catalog,
        costs: s.costs(),
        has_currency: true,
        undated: &ALL_DATED,
    })
}

/// Los catálogos de los lugares elegidos que ya se leyeron.
fn chosen_shelves<'a>(app: &'a NeoApp, places: &'a [Place]) -> Vec<Shelf<'a>> {
    let own = own_shelf(app).filter(|_| places.iter().any(|p| p.on && p.from == From::Own));
    let others = places.iter().filter(|p| p.on).filter_map(|p| p.book.as_ref()).map(|b| b.shelf());
    own.into_iter().chain(others).collect()
}

/// El documento y los costos de un lugar.
fn contents<'a>(app: &'a NeoApp, p: &'a Place) -> Option<(&'a ProjectDocument, &'a CostTable)> {
    match &p.book {
        Some(b) => Some((&b.file.doc, &b.costs)),
        None if p.from == From::Own => app.session.as_ref().map(|s| (s.doc(), s.costs())),
        None => None,
    }
}

impl NeoApp {
    /// Abre el buscador. Con `kind`, en esa naturaleza; sin ella, en todas.
    pub fn open_search(&mut self, ctx: &egui::Context, kind: Option<ResourceKind>, target: Target) {
        let own_name = if self.in_library() { "Esta biblioteca" } else { "Esta obra" };
        let own = Place { from: From::Own, name: own_name.into(), on: true, book: None };
        let mut places = vec![own];
        let own_path = self.session.as_ref().and_then(|s| s.path()).map(Path::to_path_buf);
        let is_own = |p: &Path| own_path.as_deref().is_some_and(|o| neodapus_app::libraries::same_file(o, p));
        // Editando una biblioteca las fuentes son otras: no se mezclan con las de las obras.
        let last = if self.in_library() { Where::default() } else { self.search_in.clone() };
        if let Some(e) = self.prefs.libraries.active().filter(|e| !is_own(&e.path)) {
            let from = From::Library(e.path.clone(), e.file_uid.clone());
            places.insert(0, Place { from, name: e.name.clone(), on: last.library, book: None });
        }
        for p in self.prefs.known_projects().into_iter().filter(|p| !is_own(p)) {
            let name = p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let on = last.projects.contains(&p);
            places.push(Place { from: From::Project(p), name, on, book: None });
        }
        // La biblioteca activa es donde se busca por omisión; sin ella, la obra (§6.4).
        let others = places.iter().any(|p| p.on && p.from != From::Own);
        if let Some(own) = places.iter_mut().find(|p| p.from == From::Own) {
            own.on = last.own || !others;
        }
        for p in places.iter().filter(|p| p.on) {
            self.read_place(ctx, &p.from);
        }
        self.dialogs.search = Some(ResourceSearchDraft::new(kind, target, places));
    }

    fn read_place(&mut self, ctx: &egui::Context, from: &From) {
        match from {
            From::Own => {}
            From::Library(path, uid) => self.books.ask_library(ctx, path, uid),
            From::Project(path) => self.books.ask(ctx, path),
        }
    }

    pub fn close_search(&mut self, d: &ResourceSearchDraft) {
        if d.target == Target::Quote {
            return;
        }
        if !self.in_library() {
            self.search_in = d.place(&self.search_in);
        }
        // Lo leído se queda para la siguiente búsqueda; lo que no se usó, no.
        let mut keep: BTreeSet<PathBuf> =
            d.places.iter().filter(|p| p.on).filter_map(|p| p.from.path()).map(Path::to_path_buf).collect();
        keep.extend(self.prefs.libraries.active().map(|e| e.path.clone()));
        self.books.keep(&keep);
    }
}

/// Lo que se pidió en este cuadro.
#[derive(Default)]
struct Asked {
    run: bool,
    go: bool,
    close: bool,
    filters: bool,
    another: bool,
    turned: bool,
    forget: Option<PathBuf>,
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    // Mientras se ven sus condiciones o la vista previa de la copia, espera.
    if app.dialogs.copy.is_some() || app.dialogs.lists.filter.is_some() {
        return;
    }
    let Some(mut d) = app.dialogs.search.take() else { return };
    if app.session.is_none() {
        return;
    }
    let mut asked = Asked {
        run: (arrived(app, &mut d) | std::mem::take(&mut d.stale)) && d.searched.is_some(),
        ..Asked::default()
    };
    // Al soltar, la lista de abajo ya se llevó la carga: cuenta que se estaba arrastrando.
    let released = ctx.input(|i| i.pointer.any_released());
    d.dragging &= released || egui::DragAndDrop::has_payload_of_type::<DragFound>(ctx);
    if d.dragging {
        dragging(app, ctx, d);
        return;
    }
    let pal = app.palette;
    let field = egui::Id::unique("texto_del_buscador");
    keyboard(ctx, &mut d, field, &mut asked);
    let before = d.query.clone();
    let title = match (d.target, app.in_library()) {
        (Target::Quote, _) => "Agregar recursos a la cotización".to_string(),
        (_, true) => format!("Buscar recursos para la biblioteca «{}»", app.session.as_ref().map_or("", |s| s.title())),
        (_, false) => format!("Buscar recursos para «{}»", app.session.as_ref().map_or("", |s| s.title())),
    };
    let screen = ctx.content_rect().size();
    let esc = modal(ctx, "buscador_de_recursos", &title, 1000.0_f32.min(screen.x - 40.0), |ui| {
        if d.target != Target::Quote {
            where_to_search(ui, app, &mut d, &mut asked);
        }
        ui.horizontal(|ui| {
            let f = &mut d.query.base.field;
            egui::ComboBox::from_id_salt("campo").selected_text(f.label()).width(150.0).show_ui(ui, |ui| {
                for (i, x) in SearchField::ALL.into_iter().enumerate() {
                    ui.selectable_value(f, x, format!("{}  (Alt+{})", x.label(), i + 1));
                }
            });
            let edit = egui::TextEdit::singleline(&mut d.query.base.text).id(field).hint_text("Palabras a buscar");
            let r = ui.add(edit.desired_width(440.0));
            mark(ui.ctx(), "buscador.texto", r.rect);
            if std::mem::take(&mut d.request_focus) {
                r.request_focus();
            }
            let has_text = !d.query.base.text.is_empty();
            if crate::widgets::tool_button(ui, &pal, Icon::Close, has_text, "Limpiar").clicked() {
                d.query.base.text.clear();
                d.request_focus = true;
            }
            let r = ui.button("Buscar");
            mark(ui.ctx(), "buscador.buscar", r.rect);
            asked.run |= r.clicked();
        });
        options(ui, app, &mut d, &mut asked);
        ui.separator();
        let mixed = d.target != Target::Quote && mixed_currencies(&chosen_shelves(app, &d.places));
        if mixed {
            let r = ui.label(RichText::new(format!("{MIXED_CURRENCIES}.")).small().color(pal.text_muted));
            mark(ui.ctx(), "buscador.nota_moneda", r.rect);
        }
        let height = (screen.y - if mixed { 360.0 } else { 330.0 }).clamp(120.0, 300.0);
        results(ui, app, &mut d, height, &mut asked);
        ui.add_space(6.0);
        footer(ui, app, &d, &mut asked);
    });
    // Un filtro se aplica al momento; el texto espera a Intro o al botón.
    let mut same_text = before;
    same_text.base.text = d.query.base.text.clone();
    asked.run |= d.searched.is_some() && (d.query != same_text || asked.turned);
    if asked.run {
        d.run(app);
        if !d.found.is_empty() {
            ctx.memory_mut(|m| m.surrender_focus(field));
        }
    }
    if asked.filters {
        use super::lists::{FilterDraft, FilterOf, new_filter};
        let mut rows = d.query.filters.clone();
        if rows.is_empty() {
            rows.push(new_filter(&neodapus_domain::Catalog::default(), C::FinalCost));
        }
        app.dialogs.lists.filter = Some(FilterDraft { of: FilterOf::Search, rows, any: d.query.any, error: None });
    }
    if asked.another {
        another_project(app, ctx, &mut d);
    }
    if let Some(p) = asked.forget {
        app.prefs.projects.retain(|x| *x != p);
        d.places.retain(|x| x.from.path() != Some(&p) || x.on);
    }
    if asked.go && accept(app, &d) {
        return;
    }
    if esc || asked.close {
        app.close_search(&d);
    } else {
        app.dialogs.search = Some(d);
    }
}

/// Pone en su lugar lo que terminó de leerse. `true` si algo cambió.
fn arrived(app: &NeoApp, d: &mut ResourceSearchDraft) -> bool {
    let mut changed = false;
    for (n, p) in d.places.iter_mut().enumerate() {
        let Some(path) = p.from.path() else { continue };
        let book = app.books.get(path);
        let same = match (&p.book, book) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            // Lo marcado era de otro archivo que estaba en esa ruta: ya no vale.
            if let (Some(a), Some(b)) = (&p.book, book) {
                d.marked.retain(|h| h.source != n || a.is_same(h.id, b));
                d.active = d.active.filter(|h| h.source != n || a.is_same(h.id, b));
            }
            p.book = book.cloned();
            if let Some(b) = book {
                p.name = match &b.file.name {
                    neodapus_app::transfer::SourceName::Library { name, .. }
                    | neodapus_app::transfer::SourceName::Project { name } => name.clone(),
                };
            }
            changed |= p.on;
        }
    }
    if changed {
        // Un resultado de lo que ya no se puede leer deja de estar.
        let readable: Vec<bool> = d.places.iter().map(|p| p.from == From::Own || p.book.is_some()).collect();
        d.found.retain(|h| readable[h.source]);
        d.marked.retain(|h| readable[h.source]);
        d.active = d.active.filter(|h| readable[h.source]);
    }
    changed
}

/// Lleva lo elegido a donde se pidió. `true` si el buscador ya terminó.
fn accept(app: &mut NeoApp, d: &ResourceSearchDraft) -> bool {
    let own = d.own();
    if d.target == Target::Quote {
        crate::views::purchasing::lines::add(app, &own);
        return true;
    }
    if !d.is_from_others() {
        if own.is_empty() {
            return false;
        }
        app.close_search(d);
        app.dialogs.resource.form = None;
        app.queue.push(Action::ShowResources(own));
        return true;
    }
    let mut books: Vec<Arc<Book>> = Vec::new();
    let mut picks = Vec::new();
    for h in d.chosen() {
        let Some(b) = &d.places[h.source].book else { continue };
        let at = books.iter().position(|x| Arc::ptr_eq(x, b)).unwrap_or_else(|| {
            books.push(b.clone());
            books.len() - 1
        });
        picks.push(Pick::new(at, h.id));
    }
    app.dialogs.copy = Some(CopyDraft::new(app, books, picks, own.len()));
    // El buscador se queda debajo: al cancelar la copia sigue como estaba.
    false
}

/// Otra obra que no está en la lista.
fn another_project(app: &mut NeoApp, ctx: &egui::Context, d: &mut ResourceSearchDraft) {
    let dialog = rfd::FileDialog::new()
        .set_title("Buscar en otra obra")
        .add_filter("Obra de NEODAPUS", &[neodapus_app::PROJECT_FILE_EXTENSION]);
    let Some(path) = crate::script::pick_file(dialog) else { return };
    let same = |p: &Place| p.from.path().is_some_and(|x| neodapus_app::libraries::same_file(x, &path));
    let own = app.session.as_ref().and_then(|s| s.path());
    if own.is_some_and(|o| neodapus_app::libraries::same_file(o, &path)) {
        d.places.iter_mut().filter(|p| p.from == From::Own).for_each(|p| p.on = true);
        return;
    }
    if let Some(p) = d.places.iter_mut().find(|p| same(p)) {
        p.on = true;
    } else {
        let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        d.places.push(Place { from: From::Project(path.clone()), name, on: true, book: None });
        app.prefs.projects.insert(0, path.clone());
    }
    app.books.ask(ctx, &path);
}

/// Mientras se arrastra, la ventana se quita para ver la lista donde se suelta (§6.4).
fn dragging(app: &mut NeoApp, ctx: &egui::Context, mut d: ResourceSearchDraft) {
    let n = d.chosen().len();
    let text = if n == 1 { "1 recurso".to_string() } else { format!("{n} recursos") };
    crate::views::resource_list::drag_label(ctx, &app.palette, &format!("{text} · suéltelo en la lista para copiarlo"));
    let (released, at) = ctx.input(|i| (i.pointer.any_released(), i.pointer.interact_pos()));
    let over = at.zip(app.views.list_area).is_some_and(|(p, area)| area.contains(p));
    if released {
        d.dragging = false;
        egui::DragAndDrop::clear_payload(ctx);
        if over && accept(app, &d) {
            return;
        }
    }
    ctx.request_repaint();
    app.dialogs.search = Some(d);
}

fn keyboard(ctx: &egui::Context, d: &mut ResourceSearchDraft, field: egui::Id, asked: &mut Asked) {
    for (i, k) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4].into_iter().enumerate() {
        if ctx.input_mut(|i| i.consume_key(Modifiers::ALT, k)) {
            d.query.base.field = SearchField::ALL[i];
            d.request_focus = true;
        }
    }
    if egui::Popup::is_any_open(ctx) {
        return;
    }
    let focused = ctx.memory(|m| m.focused());
    let typing = focused == Some(field);
    if focused.is_some() && !typing {
        return;
    }
    // La tecla se queda aquí: la vista previa que abre no la debe tomar como un «sí».
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        if d.searched.as_ref() == Some(&d.query) {
            asked.go = !d.chosen().is_empty();
        } else {
            asked.run = true;
        }
    }
    let at = d.active.and_then(|a| d.found.iter().position(|x| *x == a));
    if typing {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) && !d.found.is_empty() {
            ctx.memory_mut(|m| m.surrender_focus(field));
        }
        return;
    }
    let mut step = |k: Key, m: Modifiers, nav: Nav| {
        if ctx.input_mut(|i| i.consume_key(m, k))
            && let Some(i) = nav_target(d.found.len(), at, nav)
        {
            d.active = Some(d.found[i]);
            d.scroll = true;
        }
    };
    step(Key::ArrowDown, Modifiers::NONE, Nav::Down);
    step(Key::ArrowUp, Modifiers::NONE, Nav::Up);
    step(Key::PageDown, Modifiers::NONE, Nav::PageDown);
    step(Key::PageUp, Modifiers::NONE, Nav::PageUp);
    step(Key::Home, Modifiers::NONE, Nav::First);
    step(Key::End, Modifiers::NONE, Nav::Last);
    if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::A)) {
        d.marked = d.found.iter().copied().collect();
    }
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space))
        && let Some(a) = d.active
        && !d.marked.remove(&a)
    {
        d.marked.insert(a);
    }
}

/// Las fuentes: la biblioteca activa, la obra y otras obras (manual, pág. 65).
fn where_to_search(ui: &mut egui::Ui, app: &mut NeoApp, d: &mut ResourceSearchDraft, asked: &mut Asked) {
    let pal = app.palette;
    let ctx = ui.ctx().clone();
    let mut wanted = Vec::new();
    ui.horizontal(|ui| {
        ui.label("Buscar en");
        let mut turn = |ui: &mut egui::Ui, p: &mut Place, label: String, key: String| {
            let r = ui.checkbox(&mut p.on, label);
            mark(ui.ctx(), key, r.rect);
            if r.changed() {
                asked.turned = true;
                wanted.extend(p.on.then(|| p.from.clone()));
            }
            r
        };
        for p in d.places.iter_mut().filter(|p| !matches!(p.from, From::Project(_))) {
            let library = matches!(p.from, From::Library(..));
            let label = if library { format!("Biblioteca «{}»", p.name) } else { p.name.clone() };
            let r = turn(ui, p, label, format!("buscador.fuente.{}", if library { "biblioteca" } else { "propia" }));
            if let Some(path) = p.from.path() {
                r.on_hover_text(path.display().to_string());
            }
        }
        let on = d.places.iter().filter(|p| p.on && matches!(p.from, From::Project(_))).count();
        let text = match on {
            0 => "Otras obras…".to_string(),
            1 => {
                let one = d.places.iter().find(|p| p.on && matches!(p.from, From::Project(_)));
                format!("Otras obras: «{}»", one.map_or("", |p| &p.name))
            }
            n => format!("Otras obras: {n}"),
        };
        let r = ui.button(text);
        mark(ui.ctx(), "buscador.otras_obras", r.rect);
        let close = egui::PopupCloseBehavior::CloseOnClickOutside;
        egui::Popup::menu(&r).close_behavior(close).show(|ui| {
            ui.set_min_width(380.0);
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                let mut any = false;
                for p in d.places.iter_mut() {
                    let From::Project(path) = p.from.clone() else { continue };
                    any = true;
                    let exists = path.exists();
                    ui.horizontal(|ui| {
                        let name = p.name.clone();
                        let r = ui
                            .add_enabled_ui(exists || p.on, |ui| {
                                turn(ui, p, name.clone(), format!("buscador.obra.{name}"))
                            })
                            .inner;
                        r.on_hover_text(path.display().to_string());
                        if !exists {
                            ui.label(RichText::new("no se encuentra").small().color(pal.text_muted));
                            if ui.small_button("Quitar de la lista").clicked() {
                                asked.forget = Some(path);
                            }
                        }
                    });
                }
                if !any {
                    ui.label(RichText::new("Aquí salen las obras que ha abierto.").color(pal.text_muted));
                }
            });
            let r = ui.button("Buscar el archivo de otra obra…");
            mark(ui.ctx(), "buscador.otra_obra", r.rect);
            if r.clicked() {
                asked.another = true;
                ui.close();
            }
        });
        if app.prefs.libraries.active().is_none() && !app.in_library() {
            ui.label(
                RichText::new("Sin biblioteca activa: se elige en Insumos › Biblioteca.").small().color(pal.text_muted),
            );
        }
    });
    for from in wanted {
        app.read_place(&ctx, &from);
    }
    // Lo que todavía no se puede buscar, o no se podrá copiar.
    for p in d.places.iter().filter(|p| p.on) {
        let Some(path) = p.from.path() else { continue };
        let name = &p.name;
        if let Some(e) = app.books.problem(path) {
            let r = ui.label(RichText::new(format!("«{name}»: {e}")).small().color(pal.error));
            mark(ui.ctx(), "buscador.no_se_leyo", r.rect);
        } else if p.book.is_none() {
            ui.horizontal(|ui| {
                ui.spinner();
                let r = ui.label(RichText::new(format!("Leyendo «{name}»… Esc cierra el buscador.")).small());
                mark(ui.ctx(), "buscador.leyendo", r.rect);
            });
        } else if p.book.as_ref().is_some_and(|b| !b.file.has_currency) {
            let text =
                format!("«{name}» no dice su moneda: se puede buscar en ella, pero para copiar ábrala y configúrela.");
            let r = ui.label(RichText::new(text).small().color(pal.warn));
            mark(ui.ctx(), "buscador.sin_moneda", r.rect);
        }
    }
}

/// Opciones de búsqueda (págs. 64 y 65) y filtros de NEODAPUS.
fn options(ui: &mut egui::Ui, app: &NeoApp, d: &mut ResourceSearchDraft, asked: &mut Asked) {
    let pal = app.palette;
    let q = &mut d.query.base;
    ui.horizontal(|ui| {
        ui.label("La primera palabra debe estar");
        ui.radio_value(&mut q.at_start, false, "en cualquier lugar");
        let r = ui.radio_value(&mut q.at_start, true, "al inicio");
        mark(ui.ctx(), "buscador.al_inicio", r.rect);
        ui.add_space(16.0);
        ui.label("Debe contener");
        let r = ui.radio_value(&mut q.any_word, false, "todas las palabras");
        mark(ui.ctx(), "buscador.todas", r.rect);
        let r = ui.radio_value(&mut q.any_word, true, "al menos una");
        mark(ui.ctx(), "buscador.alguna", r.rect);
    });
    ui.horizontal_wrapped(|ui| {
        let q = &mut d.query.base;
        let shown = q.kind.map_or("Todas las naturalezas", |k| k.catalog_label());
        let r = egui::ComboBox::from_id_salt("naturaleza").selected_text(shown).width(150.0).show_ui(ui, |ui| {
            let r = ui.selectable_value(&mut q.kind, None, "Todas las naturalezas");
            mark(ui.ctx(), "buscador.naturaleza.todas", r.rect);
            for k in ResourceKind::ALL {
                let r = ui.selectable_value(&mut q.kind, Some(k), k.catalog_label());
                mark(ui.ctx(), format!("buscador.naturaleza.{}", k.key()), r.rect);
            }
        });
        mark(ui.ctx(), "buscador.naturaleza", r.response.rect);
        let subkinds: Vec<_> =
            ResourceSubkind::ALL.into_iter().filter(|s| q.kind.is_none_or(|k| s.kind() == k)).collect();
        if q.subkind.is_some_and(|s| !subkinds.contains(&s)) {
            q.subkind = None;
        }
        if !subkinds.is_empty() {
            let name = |s: ResourceSubkind| {
                if q.kind.is_some() { s.label().to_string() } else { format!("{}: {}", s.kind().label(), s.label()) }
            };
            let shown = q.subkind.map_or("Todos los subtipos".to_string(), name);
            let mut chosen = q.subkind;
            egui::ComboBox::from_id_salt("subtipo").selected_text(shown).width(130.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut chosen, None, "Todos los subtipos");
                for s in subkinds {
                    ui.selectable_value(&mut chosen, Some(s), name(s));
                }
            });
            q.subkind = chosen;
        }
        let shelves = chosen_shelves(app, &d.places);
        let family = &mut d.query.family;
        let r = egui::ComboBox::from_id_salt("familia").selected_text(family.label()).width(150.0).show_ui(ui, |ui| {
            ui.selectable_value(family, FamilyChoice::All, FamilyChoice::All.label());
            ui.selectable_value(family, FamilyChoice::None, FamilyChoice::None.label());
            for (name, subs) in family_names(&shelves) {
                let r = ui.selectable_value(family, FamilyChoice::Family(name.clone()), &name);
                mark(ui.ctx(), format!("buscador.familia.{name}"), r.rect);
                for s in subs {
                    let text = format!("    {s}");
                    ui.selectable_value(family, FamilyChoice::Subfamily(name.clone(), s), text);
                }
            }
        });
        mark(ui.ctx(), "buscador.familia", r.response.rect);
        let r = ui.checkbox(&mut d.query.base.inactive, "Incluir inactivos");
        mark(ui.ctx(), "buscador.inactivos", r.rect);
        if d.target == Target::Quote {
            return;
        }
        ui.label("Precio de más de");
        let r = ui.add(egui::TextEdit::singleline(&mut d.days).desired_width(44.0));
        mark(ui.ctx(), "buscador.dias", r.rect);
        if r.changed() {
            match OldPrices::read(&d.days, today()) {
                Ok(o) => (d.query.old_prices, d.days_error) = (o, None),
                Err(e) => d.days_error = Some(e),
            }
        }
        ui.label("días");
        let n = d.query.filters.len();
        let text = if n == 0 { "Por columna…".to_string() } else { format!("Por columna: {n}") };
        let button = egui::Button::new(text);
        let r = ui.add(if n > 0 { button.fill(pal.accent_soft) } else { button });
        mark(ui.ctx(), "buscador.por_columna", r.rect);
        asked.filters = r.on_hover_text("Condiciones sobre las columnas de los resultados").clicked();
    });
    if let Some(e) = &d.days_error {
        ui.label(RichText::new(e).small().color(pal.error));
    }
}

fn results(ui: &mut egui::Ui, app: &NeoApp, d: &mut ResourceSearchDraft, height: f32, asked: &mut Asked) {
    let pal = app.palette;
    let row = std::mem::take(&mut d.scroll).then(|| d.found.iter().position(|x| Some(*x) == d.active)).flatten();
    let columns: Vec<_> =
        COLUMNS.into_iter().filter(|(c, _)| d.target != Target::Quote || *c != SortBy::Source).collect();
    let drags = d.target == Target::Catalog;
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt("resultados")
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .sense(if drags { Sense::click_and_drag() } else { Sense::click() })
            .auto_shrink([false, false])
            .min_scrolled_height(height)
            .max_scroll_height(height);
        if let Some(i) = row {
            t = t.scroll_to_row(i, None);
        }
        for (c, w) in &columns {
            t = t.column(match c {
                SortBy::Column(C::Description) => Column::remainder().at_least(140.0).clip(true),
                _ => Column::exact(*w).clip(true),
            });
        }
        t.header(20.0, |mut h| {
            for (c, _) in &columns {
                let (title, key) = match c {
                    SortBy::Source => ("Fuente", "fuente".to_string()),
                    SortBy::Column(c) => (c.title(), c.key().into_owned()),
                };
                let (_, r) = h.col(|ui| {
                    ui.label(RichText::new(title).strong().size(11.5).color(pal.text_muted));
                    if let Some((_, up)) = d.sort.iter().find(|(s, _)| s == c) {
                        let icon = if *up { Icon::ChevronUp } else { Icon::ChevronDown };
                        icons::icon(ui, icon, 9.0, pal.accent);
                    }
                });
                mark(&r.ctx, format!("buscador.titulo.{key}"), r.rect);
                if r.clicked() {
                    let up = d.sort.first().is_none_or(|(s, up)| s != c || !up);
                    d.sort = vec![(*c, up)];
                    asked.run |= d.searched.is_some();
                }
            }
        })
        .body(|body| {
            body.rows(ROW_H, d.found.len(), |mut row| {
                let hit = d.found[row.index()];
                let place = &d.places[hit.source];
                let Some((doc, costs)) = contents(app, place) else { return };
                let Some(r) = doc.catalog.resources.get(hit.id) else { return };
                row.set_selected(d.active == Some(hit));
                let marked = d.marked.contains(&hit);
                let color = if r.status == ResourceStatus::Active { pal.text } else { pal.text_muted };
                let mut toggled = false;
                for (c, _) in &columns {
                    let (_, resp) = row.col(|ui| {
                        let text = |ui: &mut egui::Ui, s: &str| {
                            ui.add(egui::Label::new(RichText::new(s).color(color)).truncate());
                        };
                        let c = match c {
                            SortBy::Source => return text(ui, &place.name),
                            SortBy::Column(c) => *c,
                        };
                        match c {
                            C::Status => {
                                let mut on = marked;
                                let r2 = ui.checkbox(&mut on, "");
                                mark(ui.ctx(), format!("buscador.marca.{}", r.code), r2.rect);
                                toggled = r2.changed();
                                status_ui(ui, &pal, r, doc, costs);
                            }
                            C::FinalCost => {
                                let set = &doc.catalog.currencies;
                                let mut cost = cost_cell(r, costs, set, c, &doc.info.rounding);
                                // Sin moneda declarada, el importe va solo: la que trae no es suya.
                                if let CostCell::Amount(t) = &mut cost
                                    && place.book.as_ref().is_some_and(|b| !b.file.has_currency)
                                {
                                    *t = t.replace(&set.project.code, "").trim().to_string();
                                }
                                cost_ui(ui, &pal, &cost, color)
                            }
                            C::PriceDate if place.book.as_ref().is_some_and(|b| b.file.undated.contains(&r.id)) => {
                                text(ui, "sin fecha")
                            }
                            C::Family => text(ui, &doc.catalog.families.label(r.family)),
                            c => text(ui, &crate::views::resource_list::shown_text(doc, costs, r, c)),
                        }
                    });
                    if resp.clicked() {
                        d.active = Some(hit);
                    }
                    if resp.double_clicked() {
                        d.active = Some(hit);
                        d.marked.clear();
                        asked.go = true;
                    }
                }
                let resp = row.response();
                mark(&resp.ctx, format!("buscador.renglon.{}.{}", r.kind.key(), r.code), resp.rect);
                mark(&resp.ctx, format!("buscador.renglon.{}.{}.{}", place.name, r.kind.key(), r.code), resp.rect);
                if toggled && !d.marked.remove(&hit) {
                    d.marked.insert(hit);
                }
                if drags && resp.drag_started() && place.from != From::Own {
                    if !marked {
                        d.marked.clear();
                        d.active = Some(hit);
                    }
                    egui::DragAndDrop::set_payload(&resp.ctx, DragFound);
                    d.dragging = true;
                }
            });
        });
    });
}

fn at_the_end((no_price, no_date): (usize, usize)) -> String {
    let say = |n, what| (n > 0).then(|| format!("{n} {what}"));
    let both = [say(no_price, "sin precio"), say(no_date, "con precio sin fecha")];
    both.into_iter().flatten().collect::<Vec<_>>().join(" y ")
}

fn footer(ui: &mut egui::Ui, app: &NeoApp, d: &ResourceSearchDraft, asked: &mut Asked) {
    let pal = app.palette;
    ui.horizontal(|ui| {
        let mut text = match (&d.searched, d.found.len(), d.marked.len()) {
            (None, ..) => "Escriba y pulse Intro. Sin palabras salen todos los que cumplen los filtros.".to_string(),
            (_, 0, _) if !d.places.iter().any(|p| p.on) => "Elija dónde buscar.".into(),
            (_, 0, _) => "Ningún recurso cumple.".into(),
            (_, 1, 0) => "1 recurso.".into(),
            (_, n, 0) => format!("{n} recursos. Espacio marca y Ctrl+A marca todos."),
            (_, n, m) => format!("{n} recursos, {m} marcados."),
        };
        if d.without_price != (0, 0) {
            text.push_str(&format!(" Al final, {}.", at_the_end(d.without_price)));
        }
        let r = ui.label(RichText::new(text).small().color(pal.text_muted));
        mark(ui.ctx(), "buscador.cuenta", r.rect);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let others = d.is_from_others();
            let n = d.chosen().len();
            let label = match (d.target, others) {
                (Target::Quote, _) if n > 1 => format!("Agregar {n} renglones"),
                (Target::Quote, _) => "Agregar renglón".to_string(),
                (_, false) if n > 1 => "Ir a los recursos".into(),
                (_, false) => "Ir al recurso".into(),
                (_, true) if n > 1 => format!("Agregar {n} recursos…"),
                (_, true) => "Agregar recurso…".into(),
            };
            let r = ui.add_enabled(n > 0, egui::Button::new(RichText::new(label).strong()));
            mark(ui.ctx(), "buscador.ir", r.rect);
            let tip = match (d.target, others) {
                (Target::Quote, _) => "A la cotización que está capturando (Intro)",
                (_, true) => "Enseña qué se va a copiar antes de hacerlo (Intro)",
                _ => "Lo muestra y lo selecciona en su catálogo (Intro)",
            };
            asked.go |= r.on_hover_text(tip).clicked();
            let r = ui.button("Cerrar");
            mark(ui.ctx(), "buscador.cerrar", r.rect);
            asked.close = r.clicked();
        });
    });
}
