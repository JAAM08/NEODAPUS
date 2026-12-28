//! Lo que comparten las listas de recursos (catálogos, «Todos los recursos» y
//! «Familias»): la celda de costo, el estado, la edición en celda, el teclado y el menú
//! contextual. La lista se dibuja en [`crate::views::resource_list`] y la ficha está en
//! [`crate::dialogs::resource`].

use egui::{Align, Key, Layout, RichText, Sense};
use neodapus_app::ProjectDocument;
use neodapus_app::resource_list::StatusFilter;
use neodapus_app::resources::{
    CellField, cell_text, date_notice, parse_date, set_cell, switches_percent, undo_warning,
};
use neodapus_calc::CostTable;
use neodapus_domain::{
    Catalog, Currency, CurrencySet, Money, Resource, ResourceColumn, ResourceId, ResourceStatus, ResourceSubkind,
    RoundingPolicy,
};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::state::{ListPlace, ResourceEdit, ResourceListState};
use crate::views::budget::{Nav, nav_target};

/// Contenido de una celda de costo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CostCell {
    Amount(String),
    /// Sin dato: la parte no se capturó o el recurso no tiene precio.
    Empty,
    /// El costo sale de un análisis que todavía no existe.
    ToAnalyze,
    /// No se puede calcular, con su motivo.
    Error(String),
}

/// Celda de costo de un recurso. Los costos capturados van en su moneda; los
/// derivados, en la de la obra. Un cero capturado es un importe: solo lo que no se
/// capturó sale vacío o «por analizar».
pub fn cost_cell(
    r: &Resource,
    costs: &CostTable,
    set: &CurrencySet,
    column: ResourceColumn,
    rounding: &RoundingPolicy,
) -> CostCell {
    let amount =
        |c: &Currency, m: Money| CostCell::Amount(c.format(m, rounding.unit_price_decimals, rounding.strategy));
    // Lo compuesto toma su costo de su composición, en cualquier naturaleza, y el equipo de
    // costo horario, de su análisis; la renta se captura (RN‑08a, D‑114, D‑127).
    let analyzed = r.is_compound || r.subkind == Some(ResourceSubkind::EquipmentHourly);
    let Some(price) = r.price else {
        return match column {
            ResourceColumn::ForeignCost => CostCell::Empty,
            _ if analyzed => CostCell::ToAnalyze,
            _ => CostCell::Empty,
        };
    };
    let derived = |v: Option<&Result<Money, String>>| match v {
        Some(Ok(m)) => amount(&set.project, *m),
        Some(Err(e)) => CostCell::Error(e.clone()),
        None => CostCell::Empty,
    };
    match column {
        ResourceColumn::NationalCost => price.national.map_or(CostCell::Empty, |m| amount(&set.national, m)),
        ResourceColumn::ForeignCost => match (price.foreign, &set.foreign) {
            (Some(m), Some(c)) => amount(c, m),
            _ => CostCell::Empty,
        },
        ResourceColumn::BaseCost => derived(costs.get(r.id).map(|c| &c.base)),
        _ => derived(costs.get(r.id).map(|c| &c.final_cost)),
    }
}

/// Dibuja una celda de costo a la derecha. `color` es el del renglón: en gris si el
/// recurso está inactivo (F‑21).
pub fn cost_ui(ui: &mut egui::Ui, pal: &crate::theme::Palette, cell: &CostCell, color: egui::Color32) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| match cell {
        CostCell::Amount(t) => {
            ui.label(RichText::new(t).monospace().color(color));
        }
        CostCell::Empty => {
            ui.label(RichText::new("—").monospace().color(pal.text_muted));
        }
        CostCell::ToAnalyze => {
            ui.label(RichText::new("por analizar").monospace().color(pal.text_muted));
        }
        CostCell::Error(e) => {
            ui.label(RichText::new("Error").strong().color(pal.error)).on_hover_text(e);
        }
    });
}

/// Punto de estado: lleno = activo, hueco = inactivo; con aviso si algo está por
/// corregir. Devuelve lo que dice al pasar el ratón.
pub fn status_ui(
    ui: &mut egui::Ui,
    pal: &crate::theme::Palette,
    r: &Resource,
    doc: &ProjectDocument,
    costs: &CostTable,
) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(12.0, 14.0), Sense::hover());
    let center = rect.center();
    match r.status {
        ResourceStatus::Active => drop(ui.painter().circle_filled(center, 3.5, pal.ok)),
        ResourceStatus::Inactive => {
            ui.painter().circle_stroke(center, 3.5, egui::Stroke::new(1.3, pal.text_muted));
        }
        ResourceStatus::Merged => {
            crate::icons::paint(ui.painter(), rect, crate::icons::Icon::Equal, pal.text_muted);
        }
    }
    let mut notes: Vec<String> = r.form_problems().iter().map(ToString::to_string).collect();
    if doc.catalog.repeats_code(r) {
        notes.push("clave repetida desde una obra anterior".into());
    }
    if let Some(e) = costs.get(r.id).and_then(|c| c.final_cost.as_ref().err()) {
        notes.push(e.clone());
    }
    let mut text = r.status.label().to_string();
    if let Some(by) = doc.catalog.replacement_text(r) {
        text = format!("{text}: {by}");
    }
    if !notes.is_empty() {
        crate::icons::icon(ui, crate::icons::Icon::Warning, 12.0, pal.warn).on_hover_text(notes.join("\n"));
        text = format!("{text}\n{}", notes.join("\n"));
    }
    resp.on_hover_text(text);
}

/// Empieza a editar una celda, si se puede.
pub fn start_edit(app: &mut NeoApp, place: ListPlace, id: ResourceId, column: ResourceColumn) {
    let Some(s) = app.session.as_ref() else { return };
    let catalog = &s.doc().catalog;
    let Some(field) = CellField::editable(catalog, column) else { return };
    let Some(r) = catalog.resources.get(id) else { return };
    if r.status == ResourceStatus::Merged {
        app.log.info(format!("«{}» está homologado; solo se consulta.", r.code));
        return;
    }
    let buffer = cell_text(catalog, r, field);
    let st = app.views.list(place);
    st.select_only(id);
    st.column = Some(column);
    st.editing = Some(ResourceEdit { id, column, buffer, error: None, request_focus: true, fresh: true });
}

/// La celda que abre F2: la de la última columna pulsada, si se captura; si no, la
/// descripción.
pub fn column_to_edit(app: &mut NeoApp, place: ListPlace) -> ResourceColumn {
    let Some(s) = app.session.as_ref() else { return ResourceColumn::Description };
    let shown = visible_columns(s.doc(), place, StatusFilter::All);
    let last = app.views.list(place).column;
    last.filter(|c| shown.contains(c) && CellField::editable(&s.doc().catalog, *c).is_some())
        .unwrap_or(ResourceColumn::Description)
}

/// Columnas que se ven en esa lista. Sin moneda extranjera en la obra, su costo no se
/// muestra.
///
/// Con el filtro «Homologados» sale también cuál sustituye a cada uno.
pub fn visible_columns(doc: &ProjectDocument, place: ListPlace, status: StatusFilter) -> Vec<ResourceColumn> {
    let foreign = doc.catalog.currencies.foreign.is_some();
    let list = doc.columns_of(place.list());
    let mut out: Vec<_> = list
        .iter()
        .filter(|c| c.visible && (foreign || c.column != ResourceColumn::ForeignCost))
        .map(|c| c.column)
        .collect();
    if status == StatusFilter::Merged {
        let at = out.iter().position(|c| *c == ResourceColumn::Description).map_or(out.len(), |i| i + 1);
        out.insert(at, ResourceColumn::ReplacedBy);
    }
    out
}

/// Aplica la celda en edición con las reglas de la ficha. `true` si terminó.
pub fn commit_edit(app: &mut NeoApp, place: ListPlace) -> bool {
    let Some(edit) = app.views.list(place).editing.clone() else { return true };
    if app.task.is_some() {
        // La celda sigue abierta con lo escrito hasta que la tarea termine.
        if let Some(e) = app.views.list(place).editing.as_mut() {
            e.request_focus = true;
        }
        return false;
    }
    let (Some(field), Some(s)) = (CellField::from_column(edit.column), app.session.as_ref()) else { return true };
    let catalog = &s.doc().catalog;
    let Some(r) = catalog.resources.get(edit.id) else { return true };
    let fail = |app: &mut NeoApp, message: String| {
        if let Some(e) = app.views.list(place).editing.as_mut() {
            (e.error, e.request_focus) = (Some(message), true);
        }
        false
    };
    let today = crate::dialogs::resource::today();
    let cmd = match set_cell(catalog, edit.id, field, &edit.buffer, chrono::Utc::now(), today) {
        Ok(c) => c,
        // De ordinaria a porcentual, o al revés, cambia también el costo: en la ficha (H‑12).
        Err(_) if field == CellField::Unit && switches_percent(r, &edit.buffer) => {
            app.dialogs.resource.unit = Some((edit.id, edit.buffer.trim().to_string()));
            app.views.list(place).editing = None;
            return true;
        }
        Err(e) => return fail(app, e.to_string()),
    };
    let warning = (field == CellField::Code).then(|| undo_warning(catalog, edit.id, Some((r.kind, &edit.buffer))));
    let notice = matches!(field, CellField::Date | CellField::PriceDate)
        .then(|| parse_date(&edit.buffer).ok().and_then(|d| date_notice(d, today)))
        .flatten()
        .map(|why| format!("«{}»: la {} ({}) {why}.", r.code, field.label(), edit.buffer.trim()));
    if let Some(cmd) = cmd {
        // Lo que no se podrá deshacer igual después de guardar se confirma antes (RN‑05).
        if let Some(text) = warning.flatten() {
            app.dialogs.resource.confirm = Some((text, Box::new(cmd)));
        } else if let Err(e) = app.try_execute(cmd) {
            return fail(app, e.to_string());
        } else if let Some(n) = notice {
            app.log.warn(n);
        }
    }
    app.views.list(place).editing = None;
    true
}

/// Siguiente celda que se captura en el mismo renglón.
fn next_cell(
    catalog: &Catalog,
    columns: &[ResourceColumn],
    from: ResourceColumn,
    backwards: bool,
) -> Option<ResourceColumn> {
    let i = columns.iter().position(|c| *c == from)?;
    let editable = |c: &&ResourceColumn| CellField::editable(catalog, **c).is_some();
    if backwards {
        columns[..i].iter().rev().find(editable).copied()
    } else {
        columns[i + 1..].iter().find(editable).copied()
    }
}

/// Termina, cambia de celda o cancela según lo que se hizo en el cuadro de texto.
pub fn finish_edit(app: &mut NeoApp, place: ListPlace, columns: &[ResourceColumn], outcome: EditOutcome) {
    match outcome {
        EditOutcome::Commit => drop(commit_edit(app, place)),
        EditOutcome::Move { backwards } => {
            let from = app.views.list(place).editing.as_ref().map(|e| (e.id, e.column));
            if let Some((id, column)) = from
                && commit_edit(app, place)
                && !app.dialogs.resource.is_open()
                && let Some(s) = app.session.as_ref()
                && let Some(next) = next_cell(&s.doc().catalog, columns, column, backwards)
            {
                start_edit(app, place, id, next);
            }
        }
        EditOutcome::Cancel => app.views.list(place).editing = None,
    }
}

pub enum EditOutcome {
    Commit,
    Move { backwards: bool },
    Cancel,
}

pub fn edit_ui(ui: &mut egui::Ui, pal: &crate::theme::Palette, edit: &mut ResourceEdit) -> Option<EditOutcome> {
    let numeric =
        matches!(edit.column, ResourceColumn::NationalCost | ResourceColumn::ForeignCost | ResourceColumn::Index(_));
    let id = egui::Id::unique("catalog_cell_edit");
    if std::mem::take(&mut edit.fresh) {
        crate::widgets::forget_undo(ui.ctx(), id);
    }
    let mut te = egui::TextEdit::singleline(&mut edit.buffer).desired_width(f32::INFINITY).id(id);
    if numeric {
        te = te.align(egui::Align2::RIGHT_CENTER);
    }
    if edit.error.is_some() {
        te = te.text_color(pal.error);
    }
    let resp = ui.add(te);
    if std::mem::take(&mut edit.request_focus) {
        resp.request_focus();
    }
    if let Some(e) = &edit.error {
        resp.show_tooltip_text(e.clone());
    }
    let (enter, esc, tab, shift) = ui
        .input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape), i.key_pressed(Key::Tab), i.modifiers.shift));
    if esc {
        Some(EditOutcome::Cancel)
    } else if tab && (resp.has_focus() || resp.lost_focus()) {
        Some(EditOutcome::Move { backwards: shift })
    } else if resp.lost_focus() || (enter && resp.has_focus()) {
        Some(EditOutcome::Commit)
    } else {
        None
    }
}

/// Flechas, Re Pág, Av Pág, Ctrl+Inicio y Ctrl+Fin, Ctrl+A y Esc en una lista de
/// recursos. Lo comparten los catálogos y «Todos los recursos».
pub fn list_keyboard(ui: &egui::Ui, st: &mut ResourceListState, rows: &[ResourceId]) {
    if st.editing.is_some() || ui.ctx().memory(|m| m.focused().is_some()) {
        return;
    }
    for e in ui.input(|i| i.events.clone()) {
        let egui::Event::Key { key, pressed: true, modifiers, .. } = e else { continue };
        let nav = match key {
            Key::ArrowDown => Nav::Down,
            Key::ArrowUp => Nav::Up,
            Key::Home if modifiers.command => Nav::First,
            Key::End if modifiers.command => Nav::Last,
            Key::PageDown => Nav::PageDown,
            Key::PageUp => Nav::PageUp,
            Key::A if modifiers.command => {
                st.selection = rows.iter().copied().collect();
                st.active = st.active.or(rows.first().copied());
                continue;
            }
            Key::Escape => {
                st.selection.clear();
                continue;
            }
            _ => continue,
        };
        let pos = st.active.and_then(|a| rows.iter().position(|r| *r == a));
        if let Some(i) = nav_target(rows.len(), pos, nav) {
            if modifiers.shift {
                st.extend_to(rows[i], rows);
            } else {
                st.select_only(rows[i]);
            }
            st.scroll_to = Some(rows[i]);
        }
    }
}

/// Menú contextual de un recurso.
pub fn context_menu(ui: &mut egui::Ui, pal: &crate::theme::Palette, queue: &mut Vec<Action>, r: &Resource) {
    use crate::icons::Icon as I;
    use crate::widgets::menu_item;
    ui.set_min_width(290.0);
    let mut pick = |ui: &mut egui::Ui, g: I, label: &str, keys: &str, a: Action| {
        if menu_item(ui, pal, Some(g), label, keys, true) {
            queue.push(a);
        }
    };
    pick(ui, I::AddRow, "Agregar recurso", "Insert", Action::AddResource);
    pick(ui, I::Pencil, "Ficha del recurso", "Mayús+F2", Action::EditResource);
    pick(ui, I::Table, "Editar en celda", "F2", Action::EditResourceCell);
    ui.separator();
    pick(ui, I::Copy, "Copiar", "Ctrl+C", Action::Copy);
    pick(ui, I::Table, "Copiar con encabezados", "", Action::CopyWithHeaders);
    pick(ui, I::Paste, "Pegar…", "Ctrl+V", Action::Paste);
    ui.separator();
    pick(ui, I::Search, "Buscar en catálogos…", "", Action::SearchResources);
    let compare = Action::CompareWithLibrary { selected: true };
    pick(ui, I::Library, "Comparar con la biblioteca…", "", compare);
    pick(ui, I::Library, "Enviar a la biblioteca…", "", Action::SendToLibrary);
    pick(ui, I::Family, "Cambiar familia…", "Ctrl+Mayús+F", Action::ChangeFamily);
    pick(ui, I::Formula, "Cambiar un campo…", "", Action::ChangeFieldOfSelection);
    let state = if r.status == ResourceStatus::Active { "Desactivar" } else { "Reactivar" };
    pick(ui, I::Check, state, "Ctrl+Mayús+D", Action::ToggleResourceActive);
    pick(ui, I::Refresh, "Convertir a…", "", Action::ConvertResource);
    let documents = Action::Documents(None, crate::views::documents::Ask::Show);
    pick(ui, I::Paperclip, "Documentos adjuntos…", "", documents);
    pick(ui, I::Delete, "Eliminar", "Supr", Action::RemoveResources);
    ui.separator();
    if r.status == ResourceStatus::Merged {
        pick(ui, I::Undo, "Revertir homologación…", "", Action::RevertMerge(r.id));
    } else {
        pick(ui, I::Equal, "Homologar…", "", Action::Homologate);
    }
}

/// Una lista de recursos y, si se pide, dónde se usa el elegido o sus documentos.
pub fn show(app: &mut NeoApp, ui: &mut egui::Ui, place: ListPlace) {
    let documents = app.views.documents_panel;
    if !app.views.usage_panel && !documents {
        return crate::views::resource_list::show(app, ui, place);
    }
    // Lo que necesita cada parte para que se vean al menos dos renglones suyos.
    const LIST: f32 = 150.0;
    let panel_h: f32 = if documents { 150.0 } else { 104.0 };
    let height = ui.available_height();
    let mut both = |ui: &mut egui::Ui, height: f32| {
        let (width, gap) = (ui.available_width(), ui.spacing().item_spacing.y);
        let list_h = (height * 0.6).clamp(LIST, height - panel_h - gap);
        for (h, uses) in [(list_h, false), (height - list_h - gap, true)] {
            // Cada parte se queda en su lugar, aunque no le alcance.
            let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, h));
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                ui.shrink_clip_rect(rect);
                if uses && documents {
                    crate::views::documents::panel(app, ui, place);
                } else if uses {
                    crate::views::where_used::show(app, ui, place);
                } else {
                    crate::views::resource_list::show(app, ui, place);
                }
            });
            ui.advance_cursor_after_rect(rect);
        }
    };
    let least = LIST + panel_h + ui.spacing().item_spacing.y;
    if height >= least {
        both(ui, height);
    } else {
        // No caben las dos: se recorre todo junto.
        egui::ScrollArea::vertical()
            .id_salt("lista_y_usos")
            .auto_shrink([false, false])
            .min_scrolled_height(0.0)
            .show(ui, |ui| both(ui, least));
    }
}

#[cfg(test)]
mod tests {
    use neodapus_app::resource_list::{self, ListQuery};
    use neodapus_domain::{ResourceKind, ResourceList};

    use super::*;

    /// Auditoría de M1.2.4, punto I (P‑20): qué muestra la celda de costo por subtipo, compuesto y precio.
    #[test]
    fn punto_i_por_analizar_segun_subtipo() {
        use neodapus_domain::{Money, Resource, ResourceSubkind::*};
        let analizar = |k, s, comp: bool, precio: Option<&str>| {
            let doc = neodapus_app::demo::demo_document();
            let mut r = Resource::new("auditoria-i", k, "AUD-I", "Prueba", "hr");
            r.subkind = s;
            r.is_compound = comp || k == ResourceKind::Matrix;
            let demo = doc.catalog.resources.of_kind(ResourceKind::Material).find_map(|r| r.price).unwrap();
            r.price = precio.map(|p| neodapus_domain::CapturedPrice {
                national: Some(p.parse::<Money>().unwrap()),
                foreign: None,
                ..demo
            });
            let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
            cost_cell(&r, &costs, &doc.catalog.currencies, ResourceColumn::NationalCost, &RoundingPolicy::default())
        };
        let mut mal = vec![];
        for (k, s, comp, debe) in [
            (ResourceKind::Equipment, Some(EquipmentHourly), false, CostCell::ToAnalyze),
            (ResourceKind::Equipment, Some(EquipmentRental), false, CostCell::Empty),
            (ResourceKind::Equipment, Some(EquipmentRental), true, CostCell::ToAnalyze),
            (ResourceKind::Material, None, false, CostCell::Empty),
            (ResourceKind::Material, None, true, CostCell::ToAnalyze),
            (ResourceKind::Labor, None, true, CostCell::ToAnalyze),
            (ResourceKind::Auxiliary, None, false, CostCell::Empty),
            (ResourceKind::Auxiliary, None, true, CostCell::ToAnalyze),
            (ResourceKind::Matrix, None, true, CostCell::ToAnalyze),
            (ResourceKind::Subcontract, Some(WorkSubcontract), false, CostCell::Empty),
        ] {
            let c = analizar(k, s, comp, None);
            println!("{k:?} {s:?} compuesto={comp} sin precio: {c:?} (debe {debe:?})");
            if c != debe {
                mal.push(format!("{k:?} {s:?} {comp}"));
            }
            for (p, t) in [("0", "$0.00"), ("12.5", "$12.50")] {
                let c = analizar(k, s, comp, Some(p));
                if c != CostCell::Amount(t.into()) {
                    mal.push(format!("{k:?} {s:?} {comp} con {p}: {c:?}"));
                }
            }
        }
        assert!(mal.is_empty(), "{mal:?}");
    }

    /// F-05: los catálogos enseñan los costos con el criterio de redondeo de la obra.
    #[test]
    fn costs_are_shown_with_the_rounding_rule_of_the_project() {
        use neodapus_domain::RoundingStrategy::{HalfAwayFromZero, HalfEven, Truncate};
        let mut doc = neodapus_app::demo::demo_document();
        let id = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-001").unwrap();
        let today = crate::dialogs::resource::today();
        for (captured, rule, shown) in
            [("10.129", HalfAwayFromZero, "$10.13"), ("10.129", Truncate, "$10.12"), ("10.125", HalfEven, "$10.12")]
        {
            let c = set_cell(&doc.catalog, id, CellField::National, captured, chrono::Utc::now(), today);
            if let Some(c) = c.unwrap() {
                c.apply(&mut doc).unwrap();
            }
            let costs = CostTable::compute(&doc.catalog, rule);
            let rounding = RoundingPolicy { strategy: rule, ..RoundingPolicy::default() };
            let r = doc.catalog.resources.get(id).unwrap();
            for column in [ResourceColumn::NationalCost, ResourceColumn::BaseCost, ResourceColumn::FinalCost] {
                let cell = cost_cell(r, &costs, &doc.catalog.currencies, column, &rounding);
                assert_eq!(cell, CostCell::Amount(shown.into()), "{captured} {rule:?} {column:?}");
            }
        }
    }

    fn own_formula(
        doc: &mut neodapus_app::ProjectDocument,
        id: neodapus_domain::ResourceId,
        national: &str,
        foreign: &str,
    ) {
        let (national, foreign) = (national.to_string(), foreign.to_string());
        let f = neodapus_app::command::ResourceFormulas { id, national, foreign, indices: [None; 6], updated: None };
        neodapus_app::Command::SetResourceFormulas(Box::new(f)).apply(doc).unwrap();
    }

    fn sorted(doc: &neodapus_app::ProjectDocument, filter: &str, sort: ResourceColumn, up: bool) -> Vec<String> {
        let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
        let list = ResourceList::Kind(ResourceKind::Material);
        let mut q = ListQuery { sort: vec![(sort, up)], ..ListQuery::initial(list) };
        q.search.text = filter.into();
        let v = resource_list::build(&doc.catalog, &costs, list, &q, None);
        v.ids.iter().map(|id| doc.catalog.resources.get(*id).unwrap().code.clone()).collect()
    }

    #[test]
    fn filter_and_sort_resources() {
        let mut doc = neodapus_app::demo::demo_document();
        let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
        let get = |code: &String| {
            let id = doc.catalog.resources.find_code(ResourceKind::Material, code).unwrap();
            doc.catalog.resources.get(id).unwrap()
        };
        let v = sorted(&doc, "", ResourceColumn::NationalCost, false);
        assert!(v.windows(2).all(|w| get(&w[0]).national_cost() >= get(&w[1]).national_cost()));
        let f = sorted(&doc, "electrico", ResourceColumn::Code, true);
        assert!(!f.is_empty() && f.iter().all(|c| doc.catalog.families.label(get(c).family) == "Eléctrico"));
        assert!(sorted(&doc, "zzz", ResourceColumn::Code, true).is_empty());
        // Por costo final manda el convertido: 35 MXN + 42 USD = 875 y no 35 ni 42.
        let v = sorted(&doc, "", ResourceColumn::FinalCost, true);
        let finals: Vec<_> = v.iter().map(|c| costs.get(get(c).id).unwrap().final_cost.clone().unwrap()).collect();
        assert!(finals.windows(2).all(|w| w[0] <= w[1]));
        assert!(v[0] != "MAT-009" && v.iter().any(|c| c == "MAT-009"));
        assert_eq!(sorted(&doc, "", ResourceColumn::ForeignCost, false)[0], "MAT-009");
        // Uno sin costo final queda junto a los demás errores, al principio.
        let id = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-003").unwrap();
        own_formula(&mut doc, id, "costo * indice1", "");
        assert_eq!(sorted(&doc, "", ResourceColumn::FinalCost, true)[0], "MAT-003");
    }

    #[test]
    fn cost_cells_show_each_currency_and_never_an_invented_amount() {
        let mut doc = neodapus_app::demo::demo_document();
        let find = |doc: &neodapus_app::ProjectDocument, kind, code: &str| {
            doc.catalog.resources.find_code(kind, code).unwrap()
        };
        let cells = |doc: &neodapus_app::ProjectDocument, id| {
            let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
            let r = doc.catalog.resources.get(id).unwrap();
            [
                ResourceColumn::NationalCost,
                ResourceColumn::ForeignCost,
                ResourceColumn::BaseCost,
                ResourceColumn::FinalCost,
            ]
            .map(|c| cost_cell(r, &costs, &doc.catalog.currencies, c, &RoundingPolicy::default()))
        };
        let amount = |t: &str| CostCell::Amount(t.into());
        let id = find(&doc, ResourceKind::Material, "MAT-009");
        assert_eq!(cells(&doc, id), [amount("$35.00"), amount("US$42.00"), amount("$875.00"), amount("$875.00")]);
        own_formula(&mut doc, id, "", "costo * indice4");
        let c = cells(&doc, id);
        assert_eq!(c[2], amount("$875.00"), "el costo base no depende de la fórmula");
        assert!(matches!(&c[3], CostCell::Error(e) if e.contains("índice 4")), "{c:?}");
    }

    /// D‑093: los 0.00 que trae una obra de M1.1 se ven $0.00, también después de editar
    /// otro dato, guardar y reabrir. Nunca «por analizar» ni vacíos.
    #[test]
    fn an_inherited_zero_is_shown_as_zero() {
        use neodapus_app::resources::{CellField, set_cell};
        use neodapus_app::{ProjectStore, Session};
        use neodapus_store::SqliteStore;
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../neodapus-store/tests/datos");
        let dir = std::env::temp_dir().join(format!("neodapus-ceros-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for version in 1..=4 {
            let path = dir.join(format!("{version}.neodapus"));
            std::fs::copy(data.join(format!("esquema-{version}.neodapus")), &path).unwrap();
            // Tres equipos, dos auxiliares, un equipo más y un material, escritos en cero.
            let shown = |s: &Session| {
                for id in [15, 16, 17, 18, 19, 28, 30].map(neodapus_domain::ResourceId) {
                    let r = s.doc().catalog.resources.get(id).unwrap();
                    for c in [ResourceColumn::NationalCost, ResourceColumn::BaseCost, ResourceColumn::FinalCost] {
                        let cell = cost_cell(r, s.costs(), &s.doc().catalog.currencies, c, &RoundingPolicy::default());
                        assert_eq!(cell, CostCell::Amount("$0.00".into()), "esquema {version}: {id:?} {c:?}");
                    }
                }
            };
            let mut s = Session::open(&SqliteStore, &path).unwrap();
            shown(&s);
            let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
            for id in [15, 18].map(neodapus_domain::ResourceId) {
                let edit = set_cell(&s.doc().catalog, id, CellField::Description, "Otra", chrono::Utc::now(), today);
                s.execute(edit.unwrap().unwrap()).unwrap();
            }
            shown(&s);
            s.save(&SqliteStore).unwrap();
            shown(&Session::from_document(SqliteStore.load(&path).unwrap(), None));
            std::fs::remove_file(&path).unwrap();
        }
        std::fs::remove_dir(&dir).unwrap();
    }

    /// P‑01: sin capturar, cero y otro importe se ven distinto en las ocho
    /// naturalezas y en las cuatro columnas.
    #[test]
    fn a_captured_zero_is_not_shown_as_a_missing_cost() {
        use neodapus_domain::{CapturedPrice, ResourceSubkind as S};
        let amount = |t: &str| CostCell::Amount(t.into());
        let money = |t: &str| t.parse::<Money>().unwrap();
        for kind in ResourceKind::ALL {
            // Todos son compuestos, salvo la herramienta (F‑18).
            let missing = if kind == ResourceKind::Tool { CostCell::Empty } else { CostCell::ToAnalyze };
            let cells = |national: Option<&str>, foreign: Option<&str>| {
                let mut doc = neodapus_app::demo::demo_document();
                let price = (national.is_some() || foreign.is_some()).then(|| CapturedPrice {
                    national: national.map(money),
                    foreign: foreign.map(money),
                    date: chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
                });
                let mut r = Resource {
                    price,
                    subkind: match kind {
                        ResourceKind::Equipment => Some(S::EquipmentHourly),
                        ResourceKind::Subcontract => Some(S::WorkPiecework),
                        _ => None,
                    },
                    is_compound: kind != ResourceKind::Tool,
                    ..Resource::new("00000000-0000-4000-8000-0000000ce400", kind, "CERO", "Cero", "pza")
                };
                let costing = neodapus_calc::costing(doc.info.rounding.strategy);
                if r.price.is_none() && kind == ResourceKind::Tool {
                    r.set_unit("(%)mo");
                }
                let id = doc.catalog.create_resource(r, chrono::Utc::now(), costing).unwrap();
                let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
                let r = doc.catalog.resources.get(id).unwrap();
                [
                    ResourceColumn::NationalCost,
                    ResourceColumn::ForeignCost,
                    ResourceColumn::BaseCost,
                    ResourceColumn::FinalCost,
                ]
                .map(|c| cost_cell(r, &costs, &doc.catalog.currencies, c, &RoundingPolicy::default()))
            };
            let [zero, usd] = [amount("$0.00"), amount("US$0.00")];
            let blank = CostCell::Empty;
            assert_eq!(cells(None, None), [missing.clone(), blank.clone(), missing.clone(), missing], "{kind:?}");
            assert_eq!(cells(Some("0"), None), [zero.clone(), blank.clone(), zero.clone(), zero.clone()], "{kind:?}");
            assert_eq!(cells(None, Some("0")), [blank.clone(), usd.clone(), zero.clone(), zero.clone()], "{kind:?}");
            assert_eq!(cells(Some("0"), Some("0")), [zero.clone(), usd, zero.clone(), zero], "{kind:?}");
            let ten = amount("$10.00");
            assert_eq!(cells(Some("10"), None), [ten.clone(), blank, ten.clone(), ten], "{kind:?}");
        }
    }
}
