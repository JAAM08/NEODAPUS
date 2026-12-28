//! La lista de recursos en pantalla: barra de búsqueda y filtros, agrupadores y tabla.
//! La usan los ocho catálogos, «Todos los recursos» y «Familias». Qué se ve y en qué
//! orden lo decide [`neodapus_app::resource_list`]; aquí solo se dibuja.

use std::rc::Rc;

use egui::{Align, Layout, Rect, RichText, Sense, vec2};
use egui_extras::{Column, TableBuilder};
use neodapus_app::resource_list::{
    FamilyFilter, GroupBy, ListQuery, ListRow, ListView, OldPrices, StatusFilter, SupplierFilter, document_count,
    family_names, replaced_by, supplier_name,
};
use neodapus_app::resources::CellField;
use neodapus_app::{Command, ProjectDocument};
use neodapus_calc::CostTable;
use neodapus_domain::{
    AttachmentOwner, Catalog, MAX_COLUMN_WIDTH, MIN_RESOURCE_COLUMN, Resource, ResourceColumn as C, ResourceColumnSpec,
    ResourceFieldKind, ResourceId, ResourceKind, ResourceList, ResourceStatus, compound_sign,
};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::{self, Icon};
use crate::script::mark;
use crate::state::{ListPlace, ResourceListState};
use crate::theme::Palette;
use crate::views::catalog::{
    EditOutcome, context_menu, cost_cell, cost_ui, edit_ui, finish_edit, list_keyboard, status_ui, visible_columns,
};
use crate::views::catalog_fields::{FieldCell, field_cell, field_ui};

/// Alto de un renglón.
const ROW_H: f32 = 21.0;
/// Ancho mínimo de la descripción, que ocupa lo que sobre.
const DESCRIPTION_MIN: f32 = 180.0;

/// Título de columna que se arrastra: a otro lugar, o al área de agrupar.
#[derive(Clone, Copy, Debug)]
pub struct DragColumn(pub C);

/// Recursos que se arrastran.
#[derive(Clone, Debug)]
pub struct DragResources(pub Vec<ResourceId>);

/// «9 recursos», o «1 de 9 recursos» si algo oculta los demás (F‑21).
pub fn count_text(view: &ListView, filtered: bool) -> String {
    let name = |n: usize| if n == 1 { "recurso" } else { "recursos" };
    if filtered {
        format!("{} de {} {}", view.matching, view.total, name(view.total))
    } else {
        format!("{} {}", view.total, name(view.total))
    }
}

/// Título de una columna con la moneda de su costo.
pub fn column_title(doc: &ProjectDocument, list: ResourceList, c: C) -> String {
    let set = &doc.catalog.currencies;
    // En mano de obra lo que se captura es el salario base, como dice su ficha (F‑20).
    let labor = list == ResourceList::Kind(ResourceKind::Labor);
    let code = match c {
        C::NationalCost => &set.national.code,
        C::ForeignCost => set.foreign.as_ref().map_or(&set.national.code, |f| &f.code),
        C::BaseCost | C::FinalCost => &set.project.code,
        C::Field(_) => return c.name_in(doc.catalog.fields.all()).into_owned(),
        _ => return c.title().to_string(),
    };
    let name = if labor && matches!(c, C::NationalCost | C::ForeignCost) { "Salario base" } else { c.title() };
    format!("{name} {code}")
}

fn column_help(list: ResourceList, c: C) -> &'static str {
    let kind = |k| list == ResourceList::Kind(k);
    match c {
        C::Status => "Activo, inactivo u homologado, y avisos",
        C::Compound if kind(ResourceKind::Equipment) => "H costo horario · + compuesto · vacío renta",
        C::Compound => "+ compuesto · H equipo de costo horario",
        C::BaseCost => "Costos capturados, convertidos a la moneda de la obra y sumados",
        C::FinalCost if kind(ResourceKind::Labor) => {
            "Costo base con sus fórmulas de costo. Todavía sin salario real (M1.4)"
        }
        C::FinalCost if kind(ResourceKind::Equipment) => {
            "Costo base con sus fórmulas de costo. Todavía sin costo horario (M1.5)"
        }
        C::FinalCost if list == ResourceList::All => {
            "Costo base con sus fórmulas de costo. Todavía sin salario real (M1.4) ni costo horario (M1.5)"
        }
        C::FinalCost => "Costo base con sus fórmulas de costo",
        C::PriceDate => "De cuándo es el costo capturado",
        C::Supplier => "El de la ficha del recurso",
        C::ReplacedBy => "El recurso que se usa en su lugar",
        C::Date => "De creación o actualización del recurso",
        C::Index(_) => "Se usa en las fórmulas de costo",
        C::Documents => "Cuántos tiene. Doble clic para verlos",
        _ => "",
    }
}

/// Lo que dice la definición de un campo personalizado (M1.2.8, sección 4.1).
fn field_help(doc: &ProjectDocument, c: C) -> Option<String> {
    let C::Field(id) = c else { return None };
    let f = doc.catalog.fields.get(id)?;
    let mut out = vec![format!("{} · {} · {}", f.title(), f.kind.label(), f.scope_label())];
    out.extend([&f.description, &f.comment].into_iter().filter(|t| !t.is_empty()).cloned());
    if f.kind == ResourceFieldKind::Formula {
        out.push(format!("= {}", f.expression));
    }
    Some(out.join("\n"))
}

fn right_aligned(doc: &ProjectDocument, c: C) -> bool {
    let numeric = |id| doc.catalog.fields.get(id).is_some_and(|f| f.kind.is_numeric());
    matches!(c, C::Field(id) if numeric(id))
        || matches!(c, C::NationalCost | C::ForeignCost | C::BaseCost | C::FinalCost | C::Index(_) | C::Documents)
}

/// Texto junto al ratón mientras se arrastra.
pub fn drag_label(ctx: &egui::Context, pal: &Palette, text: &str) {
    let Some(p) = ctx.pointer_interact_pos() else { return };
    egui::Area::new(egui::Id::unique("arrastre"))
        .order(egui::Order::Tooltip)
        .fixed_pos(p + vec2(14.0, 10.0))
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(pal.accent_soft).show(ui, |ui| {
                ui.label(RichText::new(text).color(pal.text));
            });
        });
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui, place: ListPlace) {
    // Los identificadores de los controles no se cruzan entre dos listas abiertas.
    ui.push_id(place.key(), |ui| {
        toolbar(app, ui, place);
        table(app, ui, place);
    });
}

// ---------------------------------------------------------------- barra

fn combo<T: PartialEq + Copy>(ui: &mut egui::Ui, key: &str, value: &mut T, shown: &str, options: &[(T, String)]) {
    let place = ui.scope_id();
    let r = egui::ComboBox::from_id_salt((place, key)).selected_text(shown).width(118.0).truncate().show_ui(ui, |ui| {
        for (i, (v, label)) in options.iter().enumerate() {
            let r = ui.selectable_value(value, *v, label);
            mark(ui.ctx(), format!("lista.{key}.{i}"), r.rect);
        }
    });
    mark(ui.ctx(), format!("lista.{key}"), r.response.rect);
}

fn toolbar(app: &mut NeoApp, ui: &mut egui::Ui, place: ListPlace) {
    let pal = app.palette;
    let list = place.list();
    let Some(session) = app.session.as_ref() else { return };
    // Qué catálogo se ve y de qué biblioteca se toma (§7.2).
    let library = if session.is_library() {
        format!("Editando la biblioteca «{}»", session.title())
    } else {
        crate::views::reference::active_text(app)
    };
    let doc = session.doc();
    let st = app.views.lists.entry(place).or_insert_with(|| ResourceListState::new(list));
    let view = st.view(session, list);
    let queue = &mut app.queue;
    // En «Familias» la rama se elige en el árbol: ahí no cuenta como filtro.
    let filtered = st.query.is_filtered();
    let removable = match place {
        ListPlace::Families => ListQuery { family: FamilyFilter::All, ..st.query.clone() }.is_filtered(),
        _ => filtered,
    };
    let title = match (place, st.query.family) {
        (ListPlace::Families, FamilyFilter::All) => "Todas las familias".to_string(),
        (ListPlace::Families, FamilyFilter::None) => "Sin familia".to_string(),
        (
            ListPlace::Families,
            FamilyFilter::Family(id) | FamilyFilter::Subfamily(id) | FamilyFilter::OnlyFamily(id),
        ) => doc.catalog.families.label(Some(id)),
        _ => list.label().to_string(),
    };
    st.query.forget_missing_fields(list, &doc.catalog);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong());
        let r = ui.label(RichText::new(count_text(&view, filtered)).color(pal.text_muted));
        mark(ui.ctx(), "lista.cuenta", r.rect);
        let s = &mut st.query.search;
        let edit = egui::TextEdit::singleline(&mut s.text).hint_text("Buscar en la vista").desired_width(210.0);
        let r = ui.add(edit);
        mark(ui.ctx(), "lista.buscar", r.rect);
        if !s.text.is_empty() && crate::widgets::tool_button(ui, &pal, Icon::Close, true, "Quitar búsqueda").clicked()
        {
            s.text.clear();
        }
        ui.label(RichText::new("en").color(pal.text_muted));
        let mut options = vec![(None, "Todas las columnas".to_string())];
        let fields = doc.catalog.fields.all();
        options.extend(C::in_list(list, fields).into_iter().map(|c| (Some(c), c.name_in(fields).to_string())));
        let shown = s.column.map_or("Todas las columnas".into(), |c| c.name_in(fields));
        combo(ui, "buscar_en", &mut s.column, &shown, &options);
        let r = ui.checkbox(&mut s.at_start, "Al inicio");
        mark(ui.ctx(), "lista.al_inicio", r.rect);
        r.on_hover_text("Solo lo que empieza con ese texto");
        ui.separator();
        let r = ui.add(egui::Button::new(RichText::new(library).small().color(pal.text_muted)).frame(false).truncate());
        mark(ui.ctx(), "lista.biblioteca", r.rect);
        if r.on_hover_text("Ver las bibliotecas").clicked() {
            queue.push(Action::OpenView(neodapus_app::ViewId::ReferenceLibrary));
        }
    });
    ui.horizontal_wrapped(|ui| {
        filters_bar(ui, &pal, doc, st, place, queue);
        if removable {
            let r = ui.button("Quitar filtros");
            mark(ui.ctx(), "lista.quitar_filtros", r.rect);
            if r.clicked() {
                let family = st.query.family;
                st.query.clear_filters();
                if place == ListPlace::Families {
                    st.query.family = family;
                }
            }
        }
        ui.separator();
        groups_bar(ui, &pal, &doc.catalog, st, place.list());
    });
    if doc.info.is_demo {
        ui.label(RichText::new("Recursos de demostración: costos ficticios.").small().color(pal.warn));
    }
}

fn filters_bar(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    st: &mut ResourceListState,
    place: ListPlace,
    queue: &mut Vec<Action>,
) {
    let q = &mut st.query;
    if place.list() == ResourceList::All {
        let mut options = vec![(None, "Todas las naturalezas".to_string())];
        options.extend(ResourceKind::ALL.map(|k| (Some(k), k.catalog_label().to_string())));
        let shown = q.kind.map_or("Todas las naturalezas", |k| k.catalog_label());
        combo(ui, "naturaleza", &mut q.kind, shown, &options);
    }
    if place != ListPlace::Families {
        let tree = &doc.catalog.families;
        let family = match q.family {
            FamilyFilter::Family(id) | FamilyFilter::OnlyFamily(id) => Some(id),
            FamilyFilter::Subfamily(id) => tree.get(id).and_then(|f| f.parent),
            _ => None,
        };
        // Una familia que ya no existe no se queda filtrando.
        if family.is_some_and(|f| tree.get(f).is_none()) {
            q.family = FamilyFilter::All;
        }
        let mut top = match (q.family, family) {
            (FamilyFilter::None, _) => FamilyFilter::None,
            (_, Some(f)) => FamilyFilter::Family(f),
            _ => FamilyFilter::All,
        };
        let before = top;
        let mut options =
            vec![(FamilyFilter::All, "Todas las familias".to_string()), (FamilyFilter::None, "Sin familia".into())];
        options.extend(tree.children(None).iter().map(|f| (FamilyFilter::Family(f.id), f.name.clone())));
        let shown = options.iter().find(|(o, _)| *o == top).map_or("Todas las familias", |(_, l)| l).to_string();
        combo(ui, "familia", &mut top, &shown, &options);
        if top != before {
            q.family = top;
        }
        if let FamilyFilter::Family(f) = top
            && !tree.children(Some(f)).is_empty()
        {
            let mut options = vec![
                (FamilyFilter::Family(f), "Todas las subfamilias".to_string()),
                (FamilyFilter::OnlyFamily(f), "Sin subfamilia".into()),
            ];
            options.extend(tree.children(Some(f)).iter().map(|s| (FamilyFilter::Subfamily(s.id), s.name.clone())));
            let shown = options.iter().find(|(o, _)| *o == q.family).map_or("", |(_, l)| l).to_string();
            combo(ui, "subfamilia", &mut q.family, &shown, &options);
        }
    }
    if C::Supplier.applies_to(place.list()) {
        supplier_filter(ui, doc, q);
    }
    old_prices_filter(ui, pal, q);
    let options = StatusFilter::ALL.map(|s| (s, s.label().to_string()));
    let mut status = q.status;
    combo(ui, "estado", &mut status, q.status.label(), &options);
    if status != q.status {
        q.set_status(status);
    }
    let text = match q.filters.len() {
        0 => "Por columna…".to_string(),
        n => format!("Por columna ({n})…"),
    };
    let button = egui::Button::new(text);
    let r = ui.add(if q.filters.is_empty() { button } else { button.fill(pal.accent_soft) });
    mark(ui.ctx(), "lista.por_columna", r.rect);
    let tips: Vec<String> = q.filters.iter().map(|f| crate::dialogs::lists::filter_text(&doc.catalog, f)).collect();
    let r = r.on_hover_text(if tips.is_empty() { "Condiciones sobre las columnas".into() } else { tips.join("\n") });
    if r.clicked() {
        queue.push(Action::FilterResources(None));
    }
}

/// Los proveedores de la obra. Si no hay ninguno, no ocupa lugar en la barra.
fn supplier_filter(ui: &mut egui::Ui, doc: &ProjectDocument, q: &mut ListQuery) {
    let all = &doc.catalog.suppliers;
    // Un proveedor que ya no existe no se queda filtrando.
    if matches!(q.supplier, SupplierFilter::One(id) if all.get(id).is_none()) {
        q.supplier = SupplierFilter::All;
    }
    if all.all().is_empty() && q.supplier == SupplierFilter::All {
        return;
    }
    let mut options = vec![
        (SupplierFilter::All, "Todos los proveedores".to_string()),
        (SupplierFilter::None, "Sin proveedor".into()),
    ];
    let mut names: Vec<_> = all.all().iter().collect();
    names.sort_by(|a, b| neodapus_domain::text::natural_cmp(&a.name, &b.name));
    options.extend(names.iter().map(|s| {
        let name = if s.active { s.name.clone() } else { format!("{} (inactivo)", s.name) };
        (SupplierFilter::One(s.id), name)
    }));
    let shown = options.iter().find(|(o, _)| *o == q.supplier).map_or("", |(_, l)| l).to_string();
    combo(ui, "proveedor", &mut q.supplier, &shown, &options);
}

/// «Sin precio reciente» (§6.4): se escribe de cuántos días y la lista cambia al escribirlo.
fn old_prices_filter(ui: &mut egui::Ui, pal: &Palette, q: &mut ListQuery) {
    let today = crate::dialogs::resource::today();
    // La medianoche no deja la lista con la fecha de ayer.
    if let Some(o) = &mut q.old_prices {
        o.today = today;
    }
    let (text, fill) = match q.old_prices {
        Some(o) => (o.label(), Some(pal.accent_soft)),
        None => ("Precio reciente…".to_string(), None),
    };
    let button = egui::Button::new(text);
    let r = ui.add(fill.into_iter().fold(button, |b, c| b.fill(c)));
    mark(ui.ctx(), "lista.precio_viejo", r.rect);
    let key = ui.scope_id().with("precio_viejo");
    let close = egui::PopupCloseBehavior::CloseOnClickOutside;
    let popup = egui::Popup::menu(&r).close_behavior(close).show(|ui| {
        ui.set_min_width(300.0);
        // Lo que se está escribiendo; al abrir, los días con que se filtra.
        let kept: Option<String> = ui.data(|d| d.get_temp(key));
        let opening = kept.is_none();
        let mut days = kept.unwrap_or_else(|| q.old_prices.map_or(String::new(), |o| o.days.to_string()));
        ui.horizontal(|ui| {
            ui.label("Precio de más de");
            let edit = ui.add(egui::TextEdit::singleline(&mut days).desired_width(56.0));
            mark(ui.ctx(), "lista.precio_viejo.dias", edit.rect);
            if opening {
                edit.request_focus();
            }
            ui.label("días");
        });
        match OldPrices::read(&days, today) {
            Ok(o) => q.old_prices = o,
            Err(e) => {
                ui.colored_label(pal.error, e);
            }
        }
        let hint = "Los recursos sin precio salen aparte. Vacío, no filtra.";
        ui.label(RichText::new(hint).small().color(pal.text_muted));
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.data_mut(|d| d.insert_temp(key, days));
        if enter {
            ui.close();
        }
    });
    if popup.is_none() {
        ui.data_mut(|d| d.remove_temp::<String>(key));
    }
    r.on_hover_text("Para ver los recursos cuyo precio ya tiene muchos días, y los que no tienen");
}

/// Área de agrupar (manual, págs. 66 y 67): se arrastra ahí el título de una columna, se
/// combinan varias, se cambia su orden y se quitan.
fn groups_bar(ui: &mut egui::Ui, pal: &Palette, catalog: &Catalog, st: &mut ResourceListState, list: ResourceList) {
    let fields = catalog.fields.all();
    let q = &mut st.query;
    let mut remove = None;
    let mut centers: Vec<f32> = Vec::new();
    let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(6, 1)).corner_radius(3);
    let (inner, dropped) = ui.dnd_drop_zone::<DragColumn, _>(frame, |ui| {
        ui.set_min_height(20.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Agrupar:").color(pal.text_muted));
            for (i, g) in q.group.iter().enumerate() {
                let button = egui::Button::new(g.label(fields)).fill(pal.accent_soft).sense(Sense::click_and_drag());
                let r = ui.add(button);
                r.dnd_set_drag_payload(DragColumn(g.column()));
                if r.dragged() {
                    drag_label(ui.ctx(), pal, &g.label(fields));
                }
                centers.push(r.rect.center().x);
                mark(ui.ctx(), format!("grupo.{}", g.column().key()), r.rect);
                r.on_hover_text("Arrástrelo para cambiar su orden");
                let r = crate::widgets::tool_button(ui, pal, Icon::Close, true, "Quitar este grupo");
                mark(ui.ctx(), format!("grupo.{}.quitar", g.column().key()), r.rect);
                if r.clicked() {
                    remove = Some(i);
                }
            }
            let mut free = GroupBy::options(list, catalog);
            free.retain(|g| !q.group.contains(g));
            if q.group.is_empty() {
                ui.label(RichText::new("arrastre aquí un título").italics().color(pal.text_muted));
            }
            if !free.is_empty() {
                let r = ui.small_button("Elegir…");
                mark(ui.ctx(), "agrupar.elegir", r.rect);
                egui::Popup::menu(&r).show(|ui| {
                    for g in free {
                        let r = ui.button(g.label(fields));
                        mark(ui.ctx(), format!("agrupar.{}", g.column().key()), r.rect);
                        if r.clicked() {
                            q.group.push(g);
                        }
                    }
                });
            }
        });
    });
    mark(ui.ctx(), "agrupar.area", inner.response.rect);
    if let Some(i) = remove {
        q.group.remove(i);
    }
    if let Some(g) = dropped.and_then(|c| GroupBy::from_column(c.0)).filter(|g| g.applies_to(list)) {
        let x = ui.ctx().pointer_interact_pos().map_or(f32::MAX, |p| p.x);
        let was = q.group.iter().position(|o| *o == g);
        let mut at = centers.iter().filter(|c| **c < x).count();
        if let Some(w) = was {
            q.group.remove(w);
            at -= usize::from(w < at);
        }
        q.group.insert(at.min(q.group.len()), g);
    }
}

// ---------------------------------------------------------------- tabla

/// Lo que se hizo en la tabla en este cuadro; se aplica al terminar de dibujar.
#[derive(Default)]
struct Done {
    clicked: Option<(ResourceId, egui::Modifiers, C)>,
    double: Option<(ResourceId, C)>,
    toggle: Option<String>,
    sort: Option<(C, bool)>,
    /// Columna que se suelta y sobre cuál.
    reorder: Option<(C, C)>,
    header: Option<Action>,
    copy: Option<Vec<ResourceId>>,
    outcome: Option<EditOutcome>,
}

/// Un renglón ya dibujado, para lo que se pinta encima.
struct Drawn {
    index: usize,
    /// Celda de la clave, o la primera en un grupo.
    rect: Rect,
    selected: bool,
}

fn table(app: &mut NeoApp, ui: &mut egui::Ui, place: ListPlace) {
    let pal = app.palette;
    let list = place.list();
    let focused =
        app.focused_view == Some(place.view()) && !app.dialogs.covers_lists() && !crate::views::families::is_open(app);
    let Some(session) = app.session.as_ref() else { return };
    let (doc, costs) = (session.doc(), session.costs());
    let st = app.views.lists.entry(place).or_insert_with(|| ResourceListState::new(list));
    let view: Rc<ListView> = st.view(session, list);
    if focused {
        list_keyboard(ui, st, &view.ids);
        if st.editing.is_none() && ui.ctx().memory(|m| m.focused().is_none()) {
            for e in ui.input(|i| i.events.clone()) {
                match e {
                    egui::Event::Copy => app.queue.push(Action::Copy),
                    egui::Event::Paste(text) => app.queue.push(Action::PasteResources(text)),
                    _ => {}
                }
            }
        }
    }
    if app.focused_view == Some(place.view()) {
        app.views.list_area = Some(ui.available_rect_before_wrap());
    }
    if view.rows.is_empty() {
        empty(ui, &pal, st, place, view.total, &mut app.queue);
        return;
    }
    let columns = visible_columns(doc, place, st.query.status);
    let specs = doc.columns_of(list);
    let width_of = |c: C| {
        let w = specs.iter().find(|s| s.column == c).and_then(|s| s.width).unwrap_or(c.default_width());
        f32::from(w)
    };
    let requested: Vec<f32> = columns.iter().map(|c| width_of(*c)).collect();
    // Los anchos de la tabla se vuelven a tomar si cambian las columnas guardadas.
    let salt = (columns.clone(), requested.iter().map(|w| *w as u32).collect::<Vec<_>>());
    let gap = ui.spacing().item_spacing.x;
    let min_width: f32 = columns
        .iter()
        .zip(&requested)
        .map(|(c, w)| gap + if *c == C::Description { DESCRIPTION_MIN } else { *w })
        .sum::<f32>()
        + 16.0;
    let row_h = ROW_H + ui.spacing().item_spacing.y;
    // Con otras columnas la tabla es otra: se queda donde estaba.
    let kept = (st.layout.as_ref() != Some(&salt)).then_some(st.viewport.0).filter(|y| *y > 0.0);
    let scroll = st
        .scroll_to
        .take()
        .and_then(|id| view.rows.iter().position(|r| *r == ListRow::Item(id)))
        .and_then(|i| st.scroll_offset(i, row_h))
        .or(kept);
    if st.layout.as_ref() != Some(&salt) {
        st.width_baseline = None;
    }
    st.layout = Some(salt.clone());
    let rounding = doc.info.rounding;
    let mut done = Done::default();
    let mut drawn: Vec<Drawn> = Vec::new();
    let mut header_rects: Vec<Rect> = Vec::with_capacity(columns.len());
    let queue = &mut app.queue;
    let area = ui.available_rect_before_wrap();
    let scroll_area = egui::ScrollArea::horizontal().id_salt("horizontal").auto_shrink([false, false]);
    scroll_area.show(ui, |ui| {
        ui.set_min_width(min_width);
        // Un clic sobre un texto selecciona el renglón, no el texto.
        ui.style_mut().interaction.selectable_labels = false;
        let mut table = TableBuilder::new(ui)
            .cell_layout(Layout::left_to_right(Align::Center))
            .id_salt((place.key(), salt))
            .striped(true)
            .resizable(true)
            .sense(Sense::click_and_drag())
            // Con poco lugar se recorre; si no, los últimos quedarían escondidos.
            .min_scrolled_height(24.0)
            .auto_shrink([false, false]);
        if let Some(y) = scroll {
            table = table.vertical_scroll_offset(y);
        }
        for (c, w) in columns.iter().zip(&requested) {
            table = table.column(match c {
                C::Description => Column::remainder().at_least(DESCRIPTION_MIN).clip(true),
                _ => Column::initial(*w).at_least(f32::from(MIN_RESOURCE_COLUMN)).clip(true),
            });
        }
        let out = table
            .header(22.0, |mut h| {
                for c in columns.iter().copied() {
                    let (_, resp) = h.col(|ui| header_cell(ui, &pal, doc, list, &st.query, c, &mut done));
                    header_rects.push(resp.rect);
                }
            })
            .body(|body| {
                body.rows(ROW_H, view.rows.len(), |mut row| {
                    let index = row.index();
                    let id = match &view.rows[index] {
                        ListRow::Group { path, depth, label, .. } => {
                            let mut first = None;
                            let mut hit = false;
                            for _ in &columns {
                                let (_, resp) = row.col(|ui| {
                                    let all = ui.max_rect().expand2(vec2(4.0, 1.0));
                                    ui.painter().rect_filled(all, 0.0, pal.group_row(*depth));
                                });
                                first.get_or_insert(resp.rect);
                                hit |= resp.clicked();
                            }
                            if hit {
                                done.toggle = Some(path.clone());
                            }
                            if let Some(rect) = first {
                                mark(&row.response().ctx, format!("lista.grupo.{label}"), rect);
                                drawn.push(Drawn { index, rect, selected: false });
                            }
                            return;
                        }
                        ListRow::Item(id) => *id,
                    };
                    let Some(r) = doc.catalog.resources.get(id) else { return };
                    let selected = st.selection.contains(&id);
                    row.set_selected(selected);
                    let active = r.status == ResourceStatus::Active;
                    let color = if active { pal.text } else { pal.text_muted };
                    for c in columns.iter().copied() {
                        let (rect, resp) = row.col(|ui| {
                            if let Some(e) = st.editing.as_mut().filter(|e| e.id == id && e.column == c) {
                                if e.request_focus {
                                    // A la vista, también a la derecha de la clave fija.
                                    let mut seen = ui.max_rect();
                                    seen.min.x -= width_of(C::Code) + 12.0;
                                    ui.scroll_to_rect(seen, None);
                                }
                                done.outcome = edit_ui(ui, &pal, e);
                                return;
                            }
                            cell(ui, &pal, doc, costs, r, c, color, &rounding);
                        });
                        if c == C::Code {
                            drawn.push(Drawn { index, rect: resp.rect, selected });
                        }
                        // La clave fija tapa lo que queda debajo: ahí no se puede pulsar.
                        if let Some(f) = CellField::from_column(c)
                            && area.contains_rect(rect.intersect(area))
                            && rect.center().x > area.left()
                            && rect.center().x < area.right()
                        {
                            mark(&resp.ctx, format!("celda.{}.{f:?}", r.code), rect);
                        }
                        // Recorrida a la derecha, la clave fija la puede tapar.
                        let code = drawn.last().map(|d| d.rect).filter(|d| d.left() < area.left() - 1.0);
                        let from = code.map_or(area.left(), |d| area.left() + d.width() + 10.0);
                        if c == C::Documents && rect.center().x > from && rect.center().x < area.right() {
                            mark(&resp.ctx, format!("celda.{}.Documentos", r.code), rect);
                        }
                        if resp.double_clicked() {
                            done.double = Some((id, c));
                        } else if resp.clicked() {
                            done.clicked = Some((id, resp.ctx.input(|i| i.modifiers), c));
                        }
                    }
                    let resp = row.response();
                    mark(&resp.ctx, format!("renglon.{}.{}", r.kind.key(), r.code), resp.rect.intersect(area));
                    if resp.drag_started() {
                        let ids = if selected { st.selection.iter().copied().collect() } else { vec![id] };
                        // Solo va lo que se ve: lo que oculta el filtro no se arrastra.
                        let ids: Vec<ResourceId> = view.ids.iter().copied().filter(|i| ids.contains(i)).collect();
                        egui::DragAndDrop::set_payload(&resp.ctx, DragResources(ids));
                        if !selected {
                            st.select_only(id);
                        }
                    }
                    if resp.dragged()
                        && let Some(d) = egui::DragAndDrop::payload::<DragResources>(&resp.ctx)
                    {
                        let text = if d.0.len() == 1 { r.code.clone() } else { format!("{} recursos", d.0.len()) };
                        drag_label(&resp.ctx, &pal, &text);
                    }
                    if let Some(d) = resp.dnd_release_payload::<DragResources>()
                        && !d.0.contains(&id)
                    {
                        done.copy = Some(d.0.clone());
                    }
                    if resp.secondary_clicked() && !selected {
                        st.select_only(id);
                    }
                    resp.context_menu(|ui| context_menu(ui, &pal, queue, r));
                });
            });
        st.viewport = (out.state.clamped_offset().y, out.inner_rect.height());
        overlay(ui, &pal, doc, &columns, &view, &drawn, &header_rects, out.inner_rect, st, &mut done);
    });
    finish(app, ui, place, &columns, &requested, &specs, &header_rects, &view, done);
}

fn empty(
    ui: &mut egui::Ui,
    pal: &Palette,
    st: &mut ResourceListState,
    place: ListPlace,
    total: usize,
    queue: &mut Vec<Action>,
) {
    ui.add_space(12.0);
    if place == ListPlace::Families && total > 0 {
        let text = "Esta familia no tiene recursos con esos filtros. Arrastre los que le correspondan hasta su nombre, a la izquierda.";
        ui.label(RichText::new(text).color(pal.text_muted));
    } else if st.query.status == StatusFilter::Merged && total == 0 {
        ui.label(RichText::new("No hay recursos homologados.").color(pal.text_muted));
        if ui.button("Quitar filtros").clicked() {
            st.query.clear_filters();
        }
    } else if total == 0 {
        let what = match place.list() {
            ResourceList::Kind(k) => format!("El catálogo de {} está vacío.", k.catalog_label().to_lowercase()),
            ResourceList::All => "Todavía no hay recursos.".to_string(),
        };
        let text = format!("{what} Agregue un recurso con Insert o péguelo desde Excel con Ctrl+V.");
        ui.label(RichText::new(text).color(pal.text_muted));
        let r = ui.button("Agregar recurso");
        mark(ui.ctx(), "catalogo.agregar", r.rect);
        if r.clicked() {
            queue.push(Action::AddResource);
        }
    } else {
        ui.label(RichText::new("Ningún recurso cumple los filtros.").color(pal.text_muted));
        if ui.button("Quitar filtros").clicked() {
            st.query.clear_filters();
        }
    }
}

fn header_cell(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    list: ResourceList,
    q: &ListQuery,
    c: C,
    done: &mut Done,
) {
    let rect = ui.max_rect();
    let resp = ui.interact(rect, ui.scope_id().with(("encabezado", c.key())), Sense::click_and_drag());
    mark(ui.ctx(), format!("encabezado.{}", c.key()), rect.intersect(ui.clip_rect()));
    let edge = egui::pos2(rect.right() + ui.spacing().item_spacing.x * 0.5, rect.center().y);
    mark(ui.ctx(), format!("borde.{}", c.key()), Rect::from_center_size(edge, vec2(2.0, 2.0)));
    paint_header(ui, pal, doc, list, q, c, rect);
    if resp.clicked() {
        done.sort = Some((c, ui.input(|i| i.modifiers.shift)));
    }
    resp.dnd_set_drag_payload(DragColumn(c));
    if resp.dragged() {
        drag_label(ui.ctx(), pal, &c.name_in(doc.catalog.fields.all()));
    }
    if let Some(from) = resp.dnd_release_payload::<DragColumn>()
        && from.0 != c
    {
        done.reorder = Some((from.0, c));
    }
    let hint = resp.dnd_hover_payload::<DragColumn>().is_some_and(|d| d.0 != c);
    if hint {
        ui.painter().vline(rect.left(), rect.y_range(), egui::Stroke::new(2.0, pal.accent));
    }
    let help = field_help(doc, c).unwrap_or_else(|| column_help(list, c).to_string());
    let order = "Clic para ordenar; Mayús+clic agrega otro criterio";
    let resp = resp.on_hover_text(if help.is_empty() { order.to_string() } else { format!("{help}.\n{order}") });
    resp.context_menu(|ui| {
        ui.set_min_width(230.0);
        let mut item = |ui: &mut egui::Ui, key: &str, text: &str, a: Action| {
            let r = ui.button(text);
            mark(ui.ctx(), format!("encabezado.menu.{key}"), r.rect);
            if r.clicked() {
                done.header = Some(a);
                ui.close();
            }
        };
        item(ui, "filtrar", "Filtrar por esta columna…", Action::FilterResources(Some(c)));
        if let Some(g) = GroupBy::from_column(c).filter(|g| g.applies_to(list) && !q.group.contains(g)) {
            item(ui, "agrupar", "Agrupar por esta columna", Action::GroupResources(g));
        }
        if c != C::Description {
            item(ui, "ajustar", "Ajustar al contenido", Action::FitResourceColumns(Some(c)));
        }
        if c.can_hide() {
            item(ui, "ocultar", "Ocultar columna", Action::HideResourceColumn(c));
        }
        item(ui, "columnas", "Configurar columnas…", Action::ConfigureColumns);
    });
}

/// Título con su marca de orden: el triángulo dice hacia dónde y el número, en qué lugar.
fn paint_header(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    list: ResourceList,
    q: &ListQuery,
    c: C,
    rect: Rect,
) {
    let sorted = q.sort.iter().position(|(s, _)| *s == c);
    let mut text_rect = rect;
    if let Some(i) = sorted {
        let up = q.sort[i].1;
        let size = 9.0;
        let at = Rect::from_center_size(egui::pos2(rect.right() - size / 2.0, rect.center().y), vec2(size, size));
        icons::paint(ui.painter(), at, if up { Icon::ChevronUp } else { Icon::ChevronDown }, pal.accent);
        text_rect.max.x -= size + 1.0;
        if q.sort.len() > 1 {
            let font = egui::FontId::proportional(9.0);
            let p = egui::pos2(text_rect.right(), rect.center().y);
            ui.painter().text(p, egui::Align2::RIGHT_CENTER, i + 1, font, pal.accent);
            text_rect.max.x -= 7.0;
        }
    }
    let filtered = q.filters.iter().any(|f| f.column == c);
    let color = if filtered { pal.accent } else { pal.text_muted };
    let title = RichText::new(column_title(doc, list, c)).strong().size(11.5).color(color);
    let layout =
        if right_aligned(doc, c) { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
    if text_rect.width() > 4.0 {
        ui.scope_builder(egui::UiBuilder::new().max_rect(text_rect).layout(layout), |ui| {
            ui.add(egui::Label::new(title).truncate().selectable(false).show_tooltip_when_elided(false));
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn cell(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    costs: &CostTable,
    r: &Resource,
    c: C,
    color: egui::Color32,
    rounding: &neodapus_domain::RoundingPolicy,
) {
    let text = |ui: &mut egui::Ui, t: &str| {
        ui.add(egui::Label::new(RichText::new(t).color(color)).truncate().selectable(false));
    };
    match c {
        C::Status => status_ui(ui, pal, r, doc, costs),
        C::Compound => {
            ui.label(RichText::new(compound_sign(r)).monospace().strong().color(color));
        }
        C::Code => {
            ui.add(egui::Label::new(RichText::new(&r.code).monospace().color(color)).truncate().selectable(false));
        }
        C::UserCode => text(ui, &r.user_code),
        // Una descripción de varios renglones se ve corrida; completa, en la ficha.
        C::Description => text(ui, &r.description.replace(['\r', '\n'], " ")),
        C::Unit => text(ui, &r.unit),
        C::Kind => text(ui, r.kind.label()),
        C::Family => text(ui, family_names(&doc.catalog, r.family).0),
        C::Subfamily => text(ui, family_names(&doc.catalog, r.family).1),
        C::Supplier => text(ui, supplier_name(&doc.catalog, r.supplier)),
        C::ReplacedBy => text(ui, &replaced_by(&doc.catalog, r)),
        C::Date | C::PriceDate => {
            let d = if c == C::Date { r.date } else { r.cost_date() };
            text(ui, &d.map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default());
        }
        C::Documents => {
            let n = document_count(&doc.catalog, r.id);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(if n == 0 { String::new() } else { n.to_string() }).monospace().color(color));
            });
        }
        C::Index(n) => {
            let v = r.indices.get(usize::from(n) - 1).copied().flatten();
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(v.map(|v| v.to_string()).unwrap_or_default()).monospace().color(color));
            });
        }
        C::Field(id) => field_ui(ui, pal, &field_cell(doc, costs, r, id), right_aligned(doc, c), color),
        C::NationalCost | C::ForeignCost | C::BaseCost | C::FinalCost => {
            cost_ui(ui, pal, &cost_cell(r, costs, &doc.catalog.currencies, c, rounding), color);
        }
    }
}

/// Lo que va encima de la tabla: el nombre de los grupos y, si la tabla se desplazó de
/// lado, la clave, que siempre queda a la vista.
#[allow(clippy::too_many_arguments)]
fn overlay(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    columns: &[C],
    view: &ListView,
    drawn: &[Drawn],
    header: &[Rect],
    body: Rect,
    st: &ResourceListState,
    done: &mut Done,
) {
    let clip = ui.clip_rect();
    let painter = ui.painter().with_clip_rect(clip.intersect(body));
    let visuals = ui.visuals().clone();
    let code = columns.iter().position(|c| *c == C::Code).map(|i| header[i]);
    let pinned = code.filter(|r| r.left() < clip.left() - 1.0).map(|r| r.width() + 10.0);
    for d in drawn {
        match &view.rows[d.index] {
            ListRow::Group { depth, by, label, count, collapsed, .. } => {
                let x = d.rect.left().max(clip.left()) + 4.0 + *depth as f32 * 14.0;
                let y = d.rect.center().y;
                let at = Rect::from_center_size(egui::pos2(x + 5.0, y), vec2(10.0, 10.0));
                let icon = if *collapsed { Icon::ChevronRight } else { Icon::ChevronDown };
                icons::paint(&painter, at, icon, pal.text_muted);
                let font = egui::FontId::proportional(12.5);
                let name = match by {
                    GroupBy::OldPrices => label.clone(),
                    _ => format!("{}: {label}", by.label(doc.catalog.fields.all())),
                };
                let p = egui::pos2(x + 16.0, y);
                let r = painter.text(p, egui::Align2::LEFT_CENTER, name, font.clone(), pal.text);
                let n = format!("· {count} {}", if *count == 1 { "recurso" } else { "recursos" });
                painter.text(egui::pos2(r.right() + 6.0, y), egui::Align2::LEFT_CENTER, n, font, pal.text_muted);
            }
            ListRow::Item(id) => {
                let Some(w) = pinned else { continue };
                // La celda en edición se ve completa.
                if st.editing.as_ref().is_some_and(|e| e.id == *id && e.column == C::Code) {
                    continue;
                }
                let Some(r) = doc.catalog.resources.get(*id) else { continue };
                let rect =
                    Rect::from_x_y_ranges(clip.left()..=clip.left() + w, d.rect.y_range()).expand2(vec2(0.0, 1.0));
                painter.rect_filled(rect, 0.0, pal.surface);
                if d.selected {
                    painter.rect_filled(rect, 0.0, visuals.selection.bg_fill);
                } else if d.index % 2 == 0 {
                    painter.rect_filled(rect, 0.0, visuals.faint_bg_color);
                }
                let color = if r.status == ResourceStatus::Active { pal.text } else { pal.text_muted };
                let p = egui::pos2(rect.left() + 5.0, rect.center().y);
                let own = painter.with_clip_rect(painter.clip_rect().intersect(rect));
                own.text(p, egui::Align2::LEFT_CENTER, &r.code, egui::FontId::monospace(12.0), color);
                painter.vline(rect.right(), rect.y_range(), egui::Stroke::new(1.0, pal.border_strong));
            }
        }
    }
    if let (Some(w), Some(natural)) = (pinned, code) {
        let rect = Rect::from_x_y_ranges(clip.left()..=clip.left() + w, natural.y_range()).expand2(vec2(0.0, 1.0));
        ui.painter().rect_filled(rect, 0.0, pal.surface);
        ui.painter().vline(rect.right(), rect.y_range(), egui::Stroke::new(1.0, pal.border_strong));
        let resp = ui.interact(rect, ui.scope_id().with("clave_fija"), Sense::click());
        mark(ui.ctx(), "lista.clave_fija", rect);
        paint_header(ui, pal, doc, ResourceList::All, &st.query, C::Code, rect.shrink2(vec2(5.0, 1.0)));
        if resp.clicked() {
            done.sort = Some((C::Code, ui.input(|i| i.modifiers.shift)));
        }
        // Un clic sobre la clave fija es sobre la clave, no sobre lo que tapa.
        if ui.ctx().pointer_interact_pos().is_some_and(|p| p.x <= rect.right()) {
            if let Some((_, _, c)) = &mut done.clicked {
                *c = C::Code;
            }
            if let Some((_, c)) = &mut done.double {
                *c = C::Code;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn finish(
    app: &mut NeoApp,
    ui: &egui::Ui,
    place: ListPlace,
    columns: &[C],
    requested: &[f32],
    specs: &[ResourceColumnSpec],
    header: &[Rect],
    view: &ListView,
    done: Done,
) {
    let st = app.views.list(place);
    if let Some((c, add)) = done.sort {
        st.query.sort_click(c, add);
    }
    if let Some(p) = done.toggle
        && !st.query.collapsed.remove(&p)
    {
        st.query.collapsed.insert(p);
    }
    if let Some((id, m, c)) = done.clicked {
        st.click(id, m, &view.ids);
        st.column = Some(c);
    }
    if let Some((id, c)) = done.double {
        st.select_only(id);
        app.queue.push(match c {
            // Manual, pág. 121: doble clic en la columna abre la lista.
            C::Documents => Action::Documents(Some(AttachmentOwner::Resource(id)), crate::views::documents::Ask::Show),
            _ => Action::EditResource,
        });
    }
    app.queue.extend(done.header);
    let list = place.list();
    let mut new = specs.to_vec();
    if let Some((from, to)) = done.reorder {
        let at = |v: &[ResourceColumnSpec], c| v.iter().position(|s| s.column == c);
        if let (Some(a), Some(b)) = (at(&new, from), at(&new, to)) {
            // Hacia la derecha queda después de la otra; hacia la izquierda, antes.
            let moved = new.remove(a);
            new.insert(b, moved);
        }
    }
    // Al soltar el borde de una columna se guarda su ancho con la obra.
    let (down, released) = ui.input(|i| (i.pointer.any_down(), i.pointer.any_released()));
    let widths: Vec<f32> = header.iter().map(Rect::width).collect();
    let st = app.views.list(place);
    // Una tabla nueva se mide en un cuadro sin anchos.
    let measured = widths.iter().all(|w| w.is_finite());
    if !measured {
        st.width_baseline = None;
    } else if down && st.width_baseline.is_none() {
        st.width_baseline = Some(widths);
    } else if released {
        // La tabla enseña el ancho final en el cuadro que sigue.
        ui.ctx().request_repaint();
    } else if !down
        && let Some(base) = st.width_baseline.take()
        && base.len() == widths.len()
    {
        for (((c, old), now), req) in columns.iter().zip(&base).zip(&widths).zip(requested) {
            if *c != C::Description && (now - old).abs() >= 1.5 {
                let w = (req + now - old).round().clamp(f32::from(MIN_RESOURCE_COLUMN), f32::from(MAX_COLUMN_WIDTH));
                for s in new.iter_mut().filter(|s| s.column == *c) {
                    s.width = Some(w as u16);
                }
            }
        }
    }
    if new != specs {
        app.execute(Command::SetResourceColumns { list, columns: new });
    }
    if let Some(ids) = done.copy.filter(|_| place != ListPlace::Families) {
        app.copy_resources_here(&ids);
    }
    if let Some(o) = done.outcome {
        finish_edit(app, place, columns, o);
    }
}

/// Anchos que hacen caber el contenido de esas columnas (S‑04). La descripción no: ocupa
/// lo que sobra.
pub fn fitted(app: &mut NeoApp, ctx: &egui::Context, place: ListPlace, only: Option<C>) -> Vec<ResourceColumnSpec> {
    let list = place.list();
    let Some(session) = app.session.as_ref() else { return Vec::new() };
    let st = app.views.lists.entry(place).or_insert_with(|| ResourceListState::new(list));
    let view = st.view(session, list);
    let (doc, costs) = (session.doc(), session.costs());
    let mut specs = doc.columns_of(list);
    let fonts = |text: String, size: f32, mono: bool| {
        let font = if mono { egui::FontId::monospace(size) } else { egui::FontId::proportional(size) };
        ctx.fonts_mut(|f| f.layout_no_wrap(text, font, egui::Color32::BLACK).size().x)
    };
    for s in specs.iter_mut().filter(|s| s.visible && s.column != C::Description) {
        if only.is_some_and(|o| o != s.column) {
            continue;
        }
        let c = s.column;
        let mut w = fonts(column_title(doc, list, c), 12.5, false) + 20.0;
        // El texto más largo: se mide solo cada texto distinto.
        let mut seen = std::collections::HashSet::new();
        for r in view.ids.iter().filter_map(|id| doc.catalog.resources.get(*id)) {
            let text = match c {
                C::Status => continue,
                _ => crate::views::resource_list::shown_text(doc, costs, r, c),
            };
            if seen.insert(text.clone()) {
                w = w.max(fonts(text, 13.0, right_aligned(doc, c) || c == C::Code) + 12.0);
            }
        }
        if c != C::Status {
            s.width = Some(w.ceil().clamp(f32::from(MIN_RESOURCE_COLUMN), 600.0) as u16);
        }
    }
    specs
}

/// Lo que dice una celda, como texto: para medir, copiar y probar.
pub fn shown_text(doc: &ProjectDocument, costs: &CostTable, r: &Resource, c: C) -> String {
    use crate::views::catalog::CostCell;
    let date = |d: Option<chrono::NaiveDate>| d.map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default();
    match c {
        C::Status => r.status.label().to_string(),
        C::Compound => compound_sign(r).to_string(),
        C::Code => r.code.clone(),
        C::UserCode => r.user_code.clone(),
        C::Description => r.description.clone(),
        C::Unit => r.unit.clone(),
        C::Kind => r.kind.label().to_string(),
        C::Family => family_names(&doc.catalog, r.family).0.to_string(),
        C::Subfamily => family_names(&doc.catalog, r.family).1.to_string(),
        C::Supplier => supplier_name(&doc.catalog, r.supplier).to_string(),
        C::ReplacedBy => replaced_by(&doc.catalog, r),
        C::Date => date(r.date),
        C::PriceDate => date(r.cost_date()),
        C::Documents => match document_count(&doc.catalog, r.id) {
            0 => String::new(),
            n => n.to_string(),
        },
        C::Index(n) => r.indices.get(usize::from(n) - 1).copied().flatten().map(|v| v.to_string()).unwrap_or_default(),
        C::Field(id) => match field_cell(doc, costs, r, id) {
            FieldCell::Empty(_) => String::new(),
            FieldCell::Shown(text, _) => text,
            FieldCell::Error(_) => "Error".into(),
        },
        C::NationalCost | C::ForeignCost | C::BaseCost | C::FinalCost => {
            match cost_cell(r, costs, &doc.catalog.currencies, c, &doc.info.rounding) {
                CostCell::Amount(t) => t,
                CostCell::Empty => "—".into(),
                CostCell::ToAnalyze => "por analizar".into(),
                CostCell::Error(_) => "Error".into(),
            }
        }
    }
}
