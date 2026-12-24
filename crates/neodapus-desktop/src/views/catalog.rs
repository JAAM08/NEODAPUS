//! Catálogos de recursos: consulta, filtro, orden, selección múltiple y edición en
//! celda, con los costos capturados en su moneda y los derivados (base y final) en la
//! de la obra. La ficha está en [`crate::dialogs::resource`].

use egui::{Align, Key, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::resources::{CellField, cell_text, set_cell, undo_warning};
use neodapus_app::search::matches;
use neodapus_app::{ProjectDocument, Stage, ViewId};
use neodapus_calc::CostTable;
use neodapus_domain::{
    Currency, CurrencySet, FamilyTree, Money, Resource, ResourceId, ResourceKind, ResourceStatus, RoundingPolicy,
};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::state::{CatalogColumn, CatalogViewState, ResourceEdit, StatusFilter};
use crate::views::budget::{Nav, nav_target};

/// Alto de un renglón de los catálogos.
const ROW_H: f32 = 21.0;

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
    column: CatalogColumn,
    rounding: &RoundingPolicy,
) -> CostCell {
    let amount =
        |c: &Currency, m: Money| CostCell::Amount(c.format(m, rounding.unit_price_decimals, rounding.strategy));
    let analyzed = matches!(r.kind, ResourceKind::Equipment | ResourceKind::Auxiliary | ResourceKind::Matrix);
    let Some(price) = r.price else {
        return match column {
            CatalogColumn::ForeignCost => CostCell::Empty,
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
        CatalogColumn::NationalCost => price.national.map_or(CostCell::Empty, |m| amount(&set.national, m)),
        CatalogColumn::ForeignCost => match (price.foreign, &set.foreign) {
            (Some(m), Some(c)) => amount(c, m),
            _ => CostCell::Empty,
        },
        CatalogColumn::BaseCost => derived(costs.get(r.id).map(|c| &c.base)),
        _ => derived(costs.get(r.id).map(|c| &c.final_cost)),
    }
}

/// Dibuja una celda de costo a la derecha.
pub fn cost_ui(ui: &mut egui::Ui, pal: &crate::theme::Palette, cell: &CostCell) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| match cell {
        CostCell::Amount(t) => {
            ui.label(RichText::new(t).monospace().color(pal.text));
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

/// Filtra y ordena recursos según el estado de la vista. Puro y probado.
pub fn rows<'a>(
    items: impl Iterator<Item = &'a Resource>,
    families: &FamilyTree,
    costs: &CostTable,
    filter: &str,
    sort: CatalogColumn,
    ascending: bool,
) -> Vec<&'a Resource> {
    let mut v: Vec<&Resource> = items
        .filter(|r| matches(filter, &format!("{} {} {} {}", r.code, r.description, r.unit, families.label(r.family))))
        .collect();
    let captured = |r: &Resource, foreign: bool| r.price.and_then(|p| if foreign { p.foreign } else { p.national });
    let derived = |r: &Resource, last: bool| {
        costs.get(r.id).map_or((1, None), |c| match if last { &c.final_cost } else { &c.base } {
            Ok(m) => (2, Some(*m)),
            Err(_) => (0, None),
        })
    };
    v.sort_by(|a, b| {
        let o = match sort {
            CatalogColumn::Status => a.status.key().cmp(b.status.key()),
            CatalogColumn::Code => a.code.cmp(&b.code),
            CatalogColumn::Description => a.description.to_lowercase().cmp(&b.description.to_lowercase()),
            CatalogColumn::Unit => a.unit.cmp(&b.unit),
            CatalogColumn::Family => families.label(a.family).cmp(&families.label(b.family)),
            // Lo que no tiene precio va antes que cualquier importe; lo que falla, antes que todo.
            CatalogColumn::NationalCost => captured(a, false).cmp(&captured(b, false)),
            CatalogColumn::ForeignCost => captured(a, true).cmp(&captured(b, true)),
            CatalogColumn::BaseCost => derived(a, false).cmp(&derived(b, false)),
            CatalogColumn::FinalCost => derived(a, true).cmp(&derived(b, true)),
            CatalogColumn::PriceDate => a.cost_date().cmp(&b.cost_date()),
            CatalogColumn::Date => a.date.cmp(&b.date),
        };
        let o = o.then_with(|| a.code.cmp(&b.code));
        if ascending { o } else { o.reverse() }
    });
    v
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
    if !doc.catalog.resources.same_code(r.id).is_empty() {
        notes.push("clave repetida desde una obra anterior".into());
    }
    if let Some(e) = costs.get(r.id).and_then(|c| c.final_cost.as_ref().err()) {
        notes.push(e.clone());
    }
    let mut text = r.status.label().to_string();
    if !notes.is_empty() {
        crate::icons::icon(ui, crate::icons::Icon::Warning, 12.0, pal.warn).on_hover_text(notes.join("\n"));
        text = format!("{text}\n{}", notes.join("\n"));
    }
    resp.on_hover_text(text);
}

/// Empieza a editar una celda, si se puede.
pub fn start_edit(app: &mut NeoApp, kind: ResourceKind, id: ResourceId, column: CatalogColumn) {
    let (Some(field), Some(s)) = (column.cell(), app.session.as_ref()) else { return };
    let catalog = &s.doc().catalog;
    let Some(r) = catalog.resources.get(id) else { return };
    if r.status == ResourceStatus::Merged {
        app.log.info(format!("«{}» está homologado; solo se consulta.", r.code));
        return;
    }
    let buffer = cell_text(catalog, r, field);
    let st = app.views.catalogs.entry(kind).or_default();
    st.select_only(id);
    st.editing = Some(ResourceEdit { id, column, buffer, error: None, request_focus: true, fresh: true });
}

/// Aplica la celda en edición con las reglas de la ficha. `true` si terminó.
pub fn commit_edit(app: &mut NeoApp, kind: ResourceKind) -> bool {
    let Some(edit) = app.views.catalogs.entry(kind).or_default().editing.clone() else { return true };
    let (Some(field), Some(s)) = (edit.column.cell(), app.session.as_ref()) else { return true };
    let catalog = &s.doc().catalog;
    let fail = |app: &mut NeoApp, message: String| {
        if let Some(e) = app.views.catalogs.entry(kind).or_default().editing.as_mut() {
            (e.error, e.request_focus) = (Some(message), true);
        }
        false
    };
    let now = chrono::Utc::now();
    let cmd = match set_cell(catalog, edit.id, field, &edit.buffer, now, crate::dialogs::resource::today()) {
        Ok(c) => c,
        Err(e) => return fail(app, e.to_string()),
    };
    let warning = (field == CellField::Code).then(|| undo_warning(catalog, edit.id, Some((kind, &edit.buffer))));
    if let Some(cmd) = cmd {
        // Lo que no se podrá deshacer igual después de guardar se confirma antes (RN‑05).
        if let Some(text) = warning.flatten() {
            app.dialogs.resource.confirm = Some((text, Box::new(cmd)));
        } else if let Err(e) = app.try_execute(cmd) {
            return fail(app, e.to_string());
        }
    }
    app.views.catalogs.entry(kind).or_default().editing = None;
    true
}

/// Siguiente celda que se captura en el mismo renglón.
fn next_cell(columns: &[CatalogColumn], from: CatalogColumn, backwards: bool) -> Option<CatalogColumn> {
    let i = columns.iter().position(|c| *c == from)?;
    let editable = |c: &&CatalogColumn| c.cell().is_some();
    if backwards {
        columns[..i].iter().rev().find(editable).copied()
    } else {
        columns[i + 1..].iter().find(editable).copied()
    }
}

enum EditOutcome {
    Commit,
    Move { backwards: bool },
    Cancel,
}

fn edit_ui(ui: &mut egui::Ui, pal: &crate::theme::Palette, edit: &mut ResourceEdit) -> Option<EditOutcome> {
    let numeric = matches!(edit.column, CatalogColumn::NationalCost | CatalogColumn::ForeignCost);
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
/// recursos. Lo comparten los catálogos y «Todos los insumos».
pub fn list_keyboard(ui: &egui::Ui, st: &mut CatalogViewState, rows: &[ResourceId]) {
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

/// Menú contextual de un recurso. `cells` = la vista edita en celda.
pub fn context_menu(
    ui: &mut egui::Ui,
    pal: &crate::theme::Palette,
    queue: &mut Vec<Action>,
    active: bool,
    cells: bool,
) {
    use crate::icons::Icon as I;
    use crate::widgets::{menu_future, menu_item};
    ui.set_min_width(290.0);
    let mut pick = |ui: &mut egui::Ui, g: I, label: &str, keys: &str, a: Action| {
        if menu_item(ui, pal, Some(g), label, keys, true) {
            queue.push(a);
        }
    };
    pick(ui, I::AddRow, "Agregar recurso", "Insert", Action::AddResource);
    pick(ui, I::Pencil, "Ficha del recurso", "Mayús+F2", Action::EditResource);
    if cells {
        pick(ui, I::Table, "Editar en celda", "F2", Action::EditResourceCell);
    }
    ui.separator();
    let state = if active { "Desactivar" } else { "Reactivar" };
    pick(ui, I::Check, state, "Ctrl+Mayús+D", Action::ToggleResourceActive);
    pick(ui, I::Refresh, "Convertir a…", "", Action::ConvertResource);
    pick(ui, I::Delete, "Eliminar", "Supr", Action::RemoveResources);
    ui.separator();
    menu_future(
        ui,
        pal,
        Some(I::Family),
        "Cambiar familia",
        Stage::M1_2,
        "Familia de varios recursos a la vez (M1.2.4)",
    );
    menu_future(ui, pal, Some(I::Equal), "Homologar", Stage::M1_2, "Sustituir por otro recurso (M1.2.7)");
}

/// Los recursos que enseña el catálogo con su filtro y su orden.
pub fn visible<'a>(
    doc: &'a ProjectDocument,
    costs: &CostTable,
    st: &CatalogViewState,
    kind: ResourceKind,
) -> Vec<&'a Resource> {
    let items = doc.catalog.resources.of_kind(kind).filter(|r| st.status.accepts(r.status));
    let mut list = rows(items, &doc.catalog.families, costs, &st.filter, st.sort, st.ascending);
    // El renglón en edición no desaparece aunque ya no cumpla el filtro.
    if let Some(r) = st.editing.as_ref().and_then(|e| doc.catalog.resources.get(e.id))
        && !list.iter().any(|x| x.id == r.id)
    {
        list.push(r);
    }
    list
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui, kind: ResourceKind) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc();
    let focused = app.focused_view == Some(ViewId::Catalog(kind)) && !app.dialogs.resource.is_open();
    let st = app.views.catalogs.entry(kind).or_default();
    let queue = &mut app.queue;

    ui.horizontal(|ui| {
        ui.label(RichText::new(kind.catalog_label()).strong());
        ui.label(RichText::new(format!("{} recurso(s)", doc.catalog.resources.count_of(kind))).color(pal.text_muted));
        ui.add(
            egui::TextEdit::singleline(&mut st.filter)
                .hint_text("Filtrar por clave, descripción, unidad o familia")
                .desired_width(300.0),
        );
        if !st.filter.is_empty()
            && crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Close, true, "Quitar filtro").clicked()
        {
            st.filter.clear();
        }
        egui::ComboBox::from_id_salt(("catalog_status", kind.key())).selected_text(st.status.label()).show_ui(
            ui,
            |ui| {
                for s in StatusFilter::ALL {
                    ui.selectable_value(&mut st.status, s, s.label());
                }
            },
        );
    });
    if doc.info.is_demo {
        ui.label(RichText::new("Recursos de demostración: costos ficticios.").small().color(pal.warn));
    }
    let costs = session.costs();
    let list = visible(doc, costs, st, kind);
    let ids: Vec<ResourceId> = list.iter().map(|r| r.id).collect();
    if focused {
        list_keyboard(ui, st, &ids);
    }
    if list.is_empty() {
        ui.add_space(12.0);
        if doc.catalog.resources.count_of(kind) == 0 {
            ui.label(
                RichText::new(format!(
                    "El catálogo de {} está vacío. Agregue un recurso con Insert o con el botón Agregar.",
                    kind.catalog_label().to_lowercase()
                ))
                .color(pal.text_muted),
            );
            let r = ui.button("Agregar recurso");
            crate::script::mark(ui.ctx(), "catalogo.agregar", r.rect);
            if r.clicked() {
                queue.push(Action::AddResource);
            }
        } else {
            ui.label(RichText::new("Ningún recurso cumple los filtros.").color(pal.text_muted));
            if ui.button("Quitar filtros").clicked() {
                st.filter.clear();
                st.status = StatusFilter::All;
            }
        }
        return;
    }
    let rounding = doc.info.rounding;
    let set = &doc.catalog.currencies;
    // Sin moneda extranjera en la obra, su columna no se muestra.
    let columns: Vec<CatalogColumn> =
        CatalogColumn::ALL.into_iter().filter(|c| *c != CatalogColumn::ForeignCost || set.foreign.is_some()).collect();
    let mut clicked: Option<(ResourceId, egui::Modifiers)> = None;
    let mut double: Option<ResourceId> = None;
    let mut sort_click: Option<CatalogColumn> = None;
    let mut outcome: Option<EditOutcome> = None;
    let usage = app.views.usage_panel;
    let total_h = ui.available_height();
    let table_h = if usage { (total_h * 0.5).max(120.0) } else { total_h };
    let row_h = ROW_H + ui.spacing().item_spacing.y;
    let scroll =
        st.scroll_to.take().and_then(|id| ids.iter().position(|x| *x == id)).and_then(|i| st.scroll_offset(i, row_h));
    ui.allocate_ui(egui::vec2(ui.available_width(), table_h), |ui| {
        egui::ScrollArea::horizontal().id_salt(("catalog_h", kind.key())).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_min_width(1110.0);
            // Un clic sobre un texto selecciona el renglón, no el texto.
            ui.style_mut().interaction.selectable_labels = false;
            let mut table = TableBuilder::new(ui)
                .cell_layout(Layout::left_to_right(Align::Center))
                .id_salt(("catalog", kind.key(), columns.len()))
                .striped(true)
                .resizable(true)
                .sense(Sense::click())
                .auto_shrink([false, false]);
            if let Some(y) = scroll {
                table = table.vertical_scroll_offset(y);
            }
            for c in &columns {
                table = table.column(match c {
                    CatalogColumn::Status => Column::initial(38.0),
                    CatalogColumn::Code => Column::initial(90.0),
                    CatalogColumn::Description => Column::remainder().at_least(200.0).clip(true),
                    CatalogColumn::Unit => Column::initial(60.0),
                    CatalogColumn::Date => Column::initial(80.0),
                    CatalogColumn::PriceDate => Column::initial(116.0),
                    CatalogColumn::Family => Column::initial(110.0).clip(true),
                    _ => Column::initial(122.0),
                });
            }
            let out = table
                .header(22.0, |mut h| {
                    for c in columns.iter().copied() {
                        h.col(|ui| {
                            let arrow =
                                if st.sort == c { if st.ascending { " (asc.)" } else { " (desc.)" } } else { "" };
                            let label = match c {
                                CatalogColumn::NationalCost => format!("{} {}", c.label(), set.national.code),
                                CatalogColumn::ForeignCost => {
                                    format!("{} {}", c.label(), set.foreign.as_ref().map_or("", |f| &f.code))
                                }
                                CatalogColumn::BaseCost | CatalogColumn::FinalCost => {
                                    format!("{} {}", c.label(), set.project.code)
                                }
                                _ => c.label().to_string(),
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("{label}{arrow}")).strong().color(pal.text_muted),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text(match c {
                                    CatalogColumn::Status => "Activo, inactivo u homologado, y avisos. Ordenar",
                                    CatalogColumn::BaseCost => {
                                        "Costos capturados, convertidos a la moneda de la obra y sumados. Ordenar"
                                    }
                                    CatalogColumn::FinalCost if kind == ResourceKind::Labor => {
                                        "Costo base con sus fórmulas de costo. Todavía sin salario real (M1.4). Ordenar"
                                    }
                                    CatalogColumn::FinalCost if kind == ResourceKind::Equipment => {
                                        "Costo base con sus fórmulas de costo. Todavía sin costo horario (M1.5). Ordenar"
                                    }
                                    CatalogColumn::FinalCost => "Costo base con sus fórmulas de costo. Ordenar",
                                    CatalogColumn::PriceDate => "De cuándo es el costo capturado. Ordenar",
                                    CatalogColumn::Date => "De creación o actualización del recurso. Ordenar",
                                    _ => "Ordenar",
                                })
                                .clicked()
                            {
                                sort_click = Some(c);
                            }
                        });
                    }
                })
                .body(|body| {
                    body.rows(ROW_H, list.len(), |mut row| {
                        let r = list[row.index()];
                        row.set_selected(st.selection.contains(&r.id));
                        let off = r.status != ResourceStatus::Active;
                        let color = if off { pal.text_muted } else { pal.text };
                        for c in columns.iter().copied() {
                            let (rect, resp) = row.col(|ui| {
                                if let Some(e) = st.editing.as_mut().filter(|e| e.id == r.id && e.column == c) {
                                    outcome = edit_ui(ui, &pal, e);
                                    return;
                                }
                                match c {
                                    CatalogColumn::Status => {
                                        status_ui(ui, &pal, r, doc, costs);
                                    }
                                    CatalogColumn::Code => {
                                        ui.label(RichText::new(&r.code).monospace().color(color));
                                    }
                                    CatalogColumn::Description => {
                                        let text = RichText::new(&r.description).color(color);
                                        ui.add(egui::Label::new(text).truncate().selectable(false));
                                    }
                                    CatalogColumn::Unit => {
                                        ui.label(RichText::new(&r.unit).color(color));
                                    }
                                    CatalogColumn::Date | CatalogColumn::PriceDate => {
                                        let d = if c == CatalogColumn::Date { r.date } else { r.cost_date() };
                                        let d = d.map(|d| d.format("%d/%m/%Y").to_string());
                                        ui.label(RichText::new(d.unwrap_or_default()).color(color));
                                    }
                                    CatalogColumn::Family => {
                                        ui.label(
                                            RichText::new(doc.catalog.families.label(r.family)).color(pal.text_muted),
                                        );
                                    }
                                    _ => cost_ui(ui, &pal, &cost_cell(r, costs, set, c, &rounding)),
                                }
                            });
                            if let Some(field) = c.cell() {
                                crate::script::mark(&resp.ctx, format!("celda.{}.{field:?}", r.code), rect);
                            }
                            if resp.double_clicked() {
                                double = Some(r.id);
                            } else if resp.clicked() {
                                clicked = Some((r.id, resp.ctx.input(|i| i.modifiers)));
                            }
                        }
                        let resp = row.response();
                        if resp.secondary_clicked() && !st.selection.contains(&r.id) {
                            st.select_only(r.id);
                        }
                        resp.context_menu(|ui| context_menu(ui, &pal, queue, !off, true));
                    });
                });
            st.viewport = (out.state.clamped_offset().y, out.inner_rect.height());
        });
    });
    if usage {
        let selected = st.active.or(st.selection.first().copied()).and_then(|id| doc.catalog.resources.get(id));
        let title = match selected {
            Some(r) => format!("Matrices donde se usa {} · {}", r.code, r.description),
            None => "Matrices donde se usa (seleccione un insumo)".to_string(),
        };
        ui.separator();
        let mut close = false;
        egui::Sides::new().shrink_left().truncate().show(
            ui,
            |ui| {
                ui.label(RichText::new(title).strong());
            },
            |ui| {
                close = crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Close, true, "Cerrar").clicked();
                let _ = crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Down, false, "Siguiente (M1.3)");
                let _ = crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Up, false, "Anterior (M1.3)");
            },
        );
        egui::Grid::new(("usage", kind.key())).num_columns(8).striped(true).spacing([18.0, 4.0]).show(ui, |ui| {
            for h in ["#", "Clave", "Tipo", "Descripción", "Unidad", "Cantidad", "Rendimiento", "Total"] {
                ui.label(RichText::new(h).strong().color(pal.text_muted));
            }
            ui.end_row();
        });
        ui.label(
            RichText::new("Las matrices de precio unitario llegan en M1.3; aquí se listarán las que usan este insumo, con su cantidad y rendimiento.")
                .italics()
                .color(pal.brand),
        );
        if close {
            app.views.usage_panel = false;
        }
    }
    let st = app.views.catalogs.entry(kind).or_default();
    if let Some(c) = sort_click {
        if st.sort == c {
            st.ascending = !st.ascending;
        } else {
            st.sort = c;
            st.ascending = true;
        }
    }
    if let Some((id, m)) = clicked {
        st.click(id, m, &ids);
    }
    if let Some(id) = double {
        st.select_only(id);
        app.queue.push(Action::EditResource);
    }
    match outcome {
        Some(EditOutcome::Commit) => drop(commit_edit(app, kind)),
        Some(EditOutcome::Move { backwards }) => {
            let from = app.views.catalogs.entry(kind).or_default().editing.as_ref().map(|e| (e.id, e.column));
            if let Some((id, column)) = from
                && commit_edit(app, kind)
                && !app.dialogs.resource.is_open()
                && let Some(next) = next_cell(&columns, column, backwards)
            {
                start_edit(app, kind, id, next);
            }
        }
        Some(EditOutcome::Cancel) => app.views.catalogs.entry(kind).or_default().editing = None,
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            for column in [CatalogColumn::NationalCost, CatalogColumn::BaseCost, CatalogColumn::FinalCost] {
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

    fn sorted(doc: &neodapus_app::ProjectDocument, filter: &str, sort: CatalogColumn, up: bool) -> Vec<String> {
        let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
        rows(doc.catalog.resources.of_kind(ResourceKind::Material), &doc.catalog.families, &costs, filter, sort, up)
            .iter()
            .map(|r| r.code.clone())
            .collect()
    }

    #[test]
    fn filter_and_sort_resources() {
        let mut doc = neodapus_app::demo::demo_document();
        let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
        let families = &doc.catalog.families;
        let mats = || doc.catalog.resources.of_kind(ResourceKind::Material);
        let v = rows(mats(), families, &costs, "", CatalogColumn::NationalCost, false);
        assert!(v.windows(2).all(|w| w[0].national_cost() >= w[1].national_cost()));
        let f = rows(mats(), families, &costs, "electrico", CatalogColumn::Code, true);
        assert!(!f.is_empty() && f.iter().all(|r| families.label(r.family) == "Eléctrico"));
        assert!(rows(mats(), families, &costs, "zzz", CatalogColumn::Code, true).is_empty());
        // Por costo final manda el convertido: 35 MXN + 42 USD = 875 y no 35 ni 42.
        let v = rows(mats(), families, &costs, "", CatalogColumn::FinalCost, true);
        let finals: Vec<_> = v.iter().map(|r| costs.get(r.id).unwrap().final_cost.clone().unwrap()).collect();
        assert!(finals.windows(2).all(|w| w[0] <= w[1]));
        assert!(v.first().unwrap().code != "MAT-009" && v.iter().any(|r| r.code == "MAT-009"));
        assert_eq!(sorted(&doc, "", CatalogColumn::ForeignCost, false)[0], "MAT-009");
        // Uno sin costo final queda junto a los demás errores, al principio.
        let id = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-003").unwrap();
        own_formula(&mut doc, id, "costo * indice1", "");
        assert_eq!(sorted(&doc, "", CatalogColumn::FinalCost, true)[0], "MAT-003");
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
            [CatalogColumn::NationalCost, CatalogColumn::ForeignCost, CatalogColumn::BaseCost, CatalogColumn::FinalCost]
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
                    for c in [CatalogColumn::NationalCost, CatalogColumn::BaseCost, CatalogColumn::FinalCost] {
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
            let missing = match kind {
                ResourceKind::Equipment | ResourceKind::Auxiliary | ResourceKind::Matrix => CostCell::ToAnalyze,
                _ => CostCell::Empty,
            };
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
                    CatalogColumn::NationalCost,
                    CatalogColumn::ForeignCost,
                    CatalogColumn::BaseCost,
                    CatalogColumn::FinalCost,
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
