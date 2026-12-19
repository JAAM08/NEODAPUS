//! Hoja de presupuesto: árbol de agrupadores y conceptos con edición en celda.

use std::str::FromStr;

use egui::{Align, Key, Layout, Modifiers, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::budget_ops::{VisibleRow, visible_rows};
use neodapus_app::{Command, ViewId};
use neodapus_domain::{Money, NodeField, NodeId, NodeValue, Quantity};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::Icon;
use crate::state::{BudgetColumn, CellEdit};

const ROW_H: f32 = 22.0;
/// Altura de un concepto: dos renglones de descripción.
const CONCEPT_ROW_H: f32 = 36.0;
/// Ancho mínimo de la hoja; por debajo aparece la barra de desplazamiento horizontal.
const BUDGET_MIN_WIDTH: f32 = 900.0;

/// Renglones visibles de la hoja: contraídos, filtro y «resumen de agrupadores».
pub fn sheet_rows(app: &NeoApp) -> Vec<VisibleRow> {
    let Some(session) = app.session.as_ref() else { return Vec::new() };
    let st = &app.views.budget;
    let mut rows = visible_rows(&session.doc().budget, &st.collapsed, &st.filter);
    if st.groups_only {
        rows.retain(|r| r.kind != neodapus_domain::NodeKind::Concept);
    }
    rows
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let rows = sheet_rows(app);
    let empty = session.doc().budget.is_empty();

    // Barra propia de la vista.
    let counts = format!("{} renglón(es) visibles · {} seleccionados", rows.len(), app.views.budget.selection.len());
    let crate::state::BudgetViewState { filter, focus_filter, .. } = &mut app.views.budget;
    egui::Sides::new().shrink_right().truncate().show(
        ui,
        |ui| {
            let fr = ui.add(
                egui::TextEdit::singleline(filter)
                    .hint_text("Filtrar renglones por clave, descripción o unidad")
                    .desired_width(300.0),
            );
            if std::mem::take(focus_filter) {
                fr.request_focus();
            }
            if !filter.is_empty()
                && crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Close, true, "Quitar filtro").clicked()
            {
                filter.clear();
            }
            ui.label(RichText::new(counts).color(pal.text_muted));
        },
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new("PU capturado a mano · las matrices llegan en M1.3").small().color(pal.brand),
                )
                .truncate(),
            );
        },
    );
    ui.add_space(2.0);

    // El teclado se atiende también con la hoja vacía: Ctrl+V debe poder pegar.
    keyboard(app, ui, &rows);
    if empty {
        empty_state(app, ui);
        return;
    }
    if rows.is_empty() {
        ui.label(RichText::new("Ningún renglón coincide con el filtro.").color(pal.text_muted));
        return;
    }

    // Desplazamiento horizontal: en ventanas angostas ninguna columna se pierde.
    egui::ScrollArea::horizontal().id_salt("budget_hscroll").auto_shrink([false, false]).show(ui, |ui| {
        ui.set_min_width(BUDGET_MIN_WIDTH);
        table(app, ui, &rows);
    });
}

fn empty_state(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("El presupuesto está vacío").heading().color(pal.text));
        ui.label(
            RichText::new(
                "Empiece con un capítulo y agregue conceptos dentro de él, o pegue renglones copiados de Excel.",
            )
            .color(pal.text_muted),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - 420.0).max(0.0) / 2.0);
            if ui.button("Insertar agrupador (Ctrl+G)").clicked() {
                app.queue.push(Action::InsertGroup);
            }
            if ui.button("Insertar concepto (Insert)").clicked() {
                app.queue.push(Action::InsertConcept);
            }
            if ui.button("Pegar desde Excel").clicked() {
                app.queue.push(Action::Paste);
            }
        });
    });
}

/// Movimiento del renglón activo con el teclado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Down,
    Up,
    First,
    Last,
    PageDown,
    PageUp,
}

/// Renglón al que se llega con un movimiento. `None` si no hay renglones:
/// así una hoja vacía (o filtrada sin resultados) nunca indexa fuera de rango.
pub fn nav_target(len: usize, pos: Option<usize>, nav: Nav) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let pos = pos.map(|p| p.min(last));
    Some(match nav {
        Nav::Down => pos.map_or(0, |p| (p + 1).min(last)),
        Nav::Up => pos.map_or(0, |p| p.saturating_sub(1)),
        Nav::First => 0,
        Nav::Last => last,
        Nav::PageDown => pos.map_or(0, |p| (p + PAGE).min(last)),
        Nav::PageUp => pos.map_or(0, |p| p.saturating_sub(PAGE)),
    })
}

/// Renglones que avanza Re Pág / Av Pág.
const PAGE: usize = 20;

fn keyboard(app: &mut NeoApp, ui: &mut egui::Ui, rows: &[VisibleRow]) {
    if app.focused_view != Some(ViewId::BudgetSheet) || app.views.budget.editing.is_some() {
        return;
    }
    if ui.ctx().memory(|m| m.focused().is_some()) {
        return;
    }
    let st = &mut app.views.budget;
    // Se actualiza en cada tecla para que varias pulsaciones en el mismo
    // cuadro (tecla mantenida) avancen un renglón cada una.
    let mut pos = st.active.and_then(|a| rows.iter().position(|r| r.id == a));
    let events = ui.input(|i| i.events.clone());
    for e in events {
        match e {
            egui::Event::Copy => app.queue.push(Action::Copy),
            egui::Event::Paste(text) => {
                app.paste_text(&text);
                return;
            }
            egui::Event::Key { key, pressed: true, modifiers, .. } if modifiers.alt => {
                let _ = key; // Alt+flechas se atienden como atajos globales
            }
            egui::Event::Key { key, pressed: true, modifiers, .. } => {
                let st = &mut app.views.budget;
                let move_to = |st: &mut crate::state::BudgetViewState, idx: usize, extend: bool| {
                    let id = rows[idx].id;
                    if extend {
                        let anchor = st.anchor.and_then(|a| rows.iter().position(|r| r.id == a)).unwrap_or(idx);
                        let (a, b) = if anchor <= idx { (anchor, idx) } else { (idx, anchor) };
                        st.selection = rows[a..=b].iter().map(|r| r.id).collect();
                        st.active = Some(id);
                    } else {
                        st.select_only(id);
                    }
                    st.scroll_to = Some(id);
                };
                let nav = match key {
                    Key::ArrowDown => Some(Nav::Down),
                    Key::ArrowUp => Some(Nav::Up),
                    Key::Home if modifiers.command => Some(Nav::First),
                    Key::End if modifiers.command => Some(Nav::Last),
                    Key::PageDown => Some(Nav::PageDown),
                    Key::PageUp => Some(Nav::PageUp),
                    _ => None,
                };
                if let Some(nav) = nav {
                    if let Some(i) = nav_target(rows.len(), pos, nav) {
                        move_to(st, i, modifiers.shift);
                        pos = Some(i);
                    }
                    continue;
                }
                match key {
                    Key::ArrowRight if modifiers == Modifiers::NONE => {
                        if let Some(id) = st.active {
                            st.collapsed.remove(&id);
                        }
                    }
                    Key::ArrowLeft if modifiers == Modifiers::NONE => {
                        if let Some(p) = pos
                            && rows[p].kind == neodapus_domain::NodeKind::Group
                        {
                            st.collapsed.insert(rows[p].id);
                        }
                    }
                    Key::F2 | Key::Enter if modifiers == Modifiers::NONE => {
                        if let Some(id) = st.active {
                            let col = if rows
                                .iter()
                                .find(|r| r.id == id)
                                .is_some_and(|r| r.kind == neodapus_domain::NodeKind::Concept)
                                && key == Key::Enter
                            {
                                BudgetColumn::Quantity
                            } else {
                                BudgetColumn::Description
                            };
                            start_edit(app, id, col);
                            return;
                        }
                    }
                    Key::Escape => {
                        st.selection.clear();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn cell_text(app: &NeoApp, id: NodeId, col: BudgetColumn) -> String {
    let Some(s) = app.session.as_ref() else { return String::new() };
    let Some(n) = s.doc().budget.get(id) else { return String::new() };
    let r = s.doc().info.rounding;
    match col {
        BudgetColumn::Code => n.code.clone(),
        BudgetColumn::Description => n.description.clone(),
        BudgetColumn::Unit => n.unit.clone(),
        BudgetColumn::Quantity if !n.is_group() => n.quantity.format(r.quantity_decimals),
        BudgetColumn::UnitPrice if !n.is_group() => n.unit_price.format(r.unit_price_decimals),
        BudgetColumn::Amount => s.totals().amount(id).format(r.amount_decimals),
        BudgetColumn::Share => s.totals().share_percent(id).map(|p| format!("{p:.2} %")).unwrap_or_default(),
        BudgetColumn::Origin if !n.is_group() => n.price_origin.label().to_string(),
        _ => String::new(),
    }
}

fn editable(app: &NeoApp, id: NodeId, col: BudgetColumn) -> bool {
    let kind = app.session.as_ref().and_then(|s| s.doc().budget.get(id)).map(|n| n.kind);
    match (col.field(), kind) {
        (Some(f), Some(k)) => f.applies_to(k),
        _ => false,
    }
}

pub fn start_edit(app: &mut NeoApp, id: NodeId, col: BudgetColumn) {
    if !editable(app, id, col) {
        return;
    }
    let buffer = match col {
        BudgetColumn::Quantity | BudgetColumn::UnitPrice => {
            let n = app.session.as_ref().and_then(|s| s.doc().budget.get(id));
            match (col, n) {
                (BudgetColumn::Quantity, Some(n)) => n.quantity.0.normalize().to_string(),
                (BudgetColumn::UnitPrice, Some(n)) => n.unit_price.0.normalize().to_string(),
                _ => String::new(),
            }
        }
        _ => cell_text(app, id, col),
    };
    app.views.budget.select_only(id);
    app.views.budget.editing = Some(CellEdit { id, column: col, buffer, error: None, request_focus: true });
}

/// Intenta aplicar la edición; devuelve `true` si terminó (aplicada o sin cambios).
fn commit_edit(app: &mut NeoApp) -> bool {
    let Some(edit) = app.views.budget.editing.clone() else { return true };
    let Some(field) = edit.column.field() else { return true };
    let value = match field {
        NodeField::Quantity => match Quantity::from_str(edit.buffer.trim()) {
            Ok(q) if !q.is_negative() => NodeValue::Quantity(q),
            Ok(_) => return fail(app, "La cantidad no puede ser negativa."),
            Err(e) => return fail(app, &format!("Cantidad no válida: {}. Ejemplo: 1,250.5", e.reason)),
        },
        NodeField::UnitPrice => match Money::from_str(edit.buffer.trim()) {
            Ok(m) => NodeValue::Money(m),
            Err(e) => return fail(app, &format!("Precio no válido: {}. Ejemplo: $1,250.00", e.reason)),
        },
        NodeField::Code | NodeField::Unit => NodeValue::Text(edit.buffer.trim().to_string()),
        _ => NodeValue::Text(edit.buffer.clone()),
    };
    let current = app.session.as_ref().and_then(|s| s.doc().budget.field(edit.id, field).ok());
    app.views.budget.editing = None;
    if current.as_ref() != Some(&value) {
        app.execute(Command::SetField { id: edit.id, field, value });
    }
    true
}

fn fail(app: &mut NeoApp, msg: &str) -> bool {
    if let Some(e) = app.views.budget.editing.as_mut() {
        e.error = Some(msg.to_string());
        e.request_focus = true;
    }
    false
}

fn next_editable(app: &NeoApp, id: NodeId, from: BudgetColumn, backwards: bool) -> Option<BudgetColumn> {
    let cols = app.prefs.visible_columns();
    let idx = cols.iter().position(|c| *c == from)?;
    let order: Vec<BudgetColumn> =
        if backwards { cols[..idx].iter().rev().copied().collect() } else { cols[idx + 1..].to_vec() };
    order.into_iter().find(|c| editable(app, id, *c))
}

fn table(app: &mut NeoApp, ui: &mut egui::Ui, rows: &[VisibleRow]) {
    let pal = app.palette;
    let cols = app.prefs.visible_columns();
    let scroll_idx = app.views.budget.scroll_to.take().and_then(|id| rows.iter().position(|r| r.id == id));
    let wrap = app.prefs.wrap_rows;
    // Los conceptos ocupan dos renglones de texto; los agrupadores, uno.
    let heights: Vec<f32> = rows
        .iter()
        .map(|r| if wrap && r.kind == neodapus_domain::NodeKind::Concept { CONCEPT_ROW_H } else { ROW_H })
        .collect();
    // Desplazamiento solo vertical: `scroll_to_row` también movería la barra
    // horizontal que envuelve la tabla y escondería las primeras columnas.
    let scroll_offset = scroll_idx.map(|i| {
        let view_h = (ui.available_height() - 24.0).max(ROW_H);
        let spacing = ui.spacing().item_spacing.y;
        // Se alinea al borde superior de un renglón para que ninguno quede
        // cortado bajo el encabezado, dejando el renglón buscado hacia el centro.
        let mut first = i;
        let mut above = heights[i] / 2.0;
        while first > 0 && above + heights[first - 1] + spacing <= view_h / 2.0 {
            first -= 1;
            above += heights[first] + spacing;
        }
        heights[..first].iter().map(|h| h + spacing).sum::<f32>()
    });

    let mut builder = TableBuilder::new(ui)
        .id_salt("budget_table")
        .striped(false)
        .resizable(true)
        .sense(Sense::click())
        .cell_layout(Layout::left_to_right(Align::Center))
        .auto_shrink([false, false]);
    for c in &cols {
        let col = if *c == BudgetColumn::Description {
            Column::remainder().at_least(200.0).clip(true)
        } else {
            Column::initial(c.default_width()).at_least(40.0).clip(true)
        };
        builder = builder.column(col);
    }
    if let Some(offset) = scroll_offset {
        builder = builder.vertical_scroll_offset(offset);
    }

    // Acciones diferidas (no se puede mutar la sesión mientras se dibuja).
    let mut clicked: Option<(NodeId, Modifiers)> = None;
    let mut double: Option<(NodeId, BudgetColumn)> = None;
    let mut toggle: Option<NodeId> = None;
    let mut edit_result: Option<EditOutcome> = None;
    let mut context_target: Option<NodeId> = None;

    let level_labels: Vec<String> = app.session.as_ref().map(|s| s.doc().info.level_labels.clone()).unwrap_or_default();
    let direct_cost = app.session.as_ref().map(|s| s.totals().direct_cost.format(2)).unwrap_or_default();

    builder
        .header(24.0, |mut header| {
            for c in &cols {
                header.col(|ui| {
                    let label = if *c == BudgetColumn::Amount {
                        format!("Importe {direct_cost}")
                    } else {
                        c.label().to_string()
                    };
                    let text = RichText::new(label).strong().size(11.5).color(pal.text);
                    if c.is_numeric() {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add(egui::Label::new(text).truncate())
                        });
                    } else {
                        ui.with_layout(Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                            ui.add(egui::Label::new(text).truncate())
                        });
                    }
                });
            }
        })
        .body(|body| {
            body.heterogeneous_rows(heights.into_iter(), |mut row| {
                let index = row.index();
                let r = rows[index];
                let is_group = r.kind == neodapus_domain::NodeKind::Group;
                let selected = app.views.budget.selection.contains(&r.id);
                row.set_selected(selected);
                for c in &cols {
                    let (_rect, resp) = row.col(|ui| {
                        if is_group && !selected {
                            ui.painter().rect_filled(
                                ui.max_rect().expand2(egui::vec2(4.0, 1.0)),
                                0.0,
                                pal.group_row(r.depth),
                            );
                        }
                        let editing_here =
                            app.views.budget.editing.as_ref().is_some_and(|e| e.id == r.id && e.column == *c);
                        if editing_here {
                            edit_result = edit_cell(app, ui);
                            return;
                        }
                        let dim = |rt: RichText| if r.is_match { rt } else { rt.color(pal.text_muted) };
                        match c {
                            BudgetColumn::RowNumber => {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(RichText::new((index + 1).to_string()).size(11.0).color(pal.text_muted));
                                });
                            }
                            BudgetColumn::Kind => {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                ui.add_space(r.depth as f32 * 12.0);
                                if is_group {
                                    let collapsed = app.views.budget.collapsed.contains(&r.id);
                                    let glyph = if !r.has_children {
                                        Icon::Dot
                                    } else if collapsed {
                                        Icon::ChevronRight
                                    } else {
                                        Icon::ChevronDown
                                    };
                                    let tr = crate::icons::icon_button(
                                        ui,
                                        glyph,
                                        10.0,
                                        true,
                                        pal.text_muted,
                                        pal.accent_soft,
                                        if collapsed { "Expandir" } else { "Contraer" },
                                    );
                                    if tr.clicked() && r.has_children {
                                        toggle = Some(r.id);
                                    }
                                    crate::icons::icon(ui, Icon::Open, 14.0, pal.brand);
                                    let lvl =
                                        level_labels.get(r.depth).or(level_labels.last()).cloned().unwrap_or_default();
                                    ui.add(
                                        egui::Label::new(dim(RichText::new(lvl).strong().color(pal.text)))
                                            .truncate()
                                            .selectable(false),
                                    );
                                } else {
                                    ui.add_space(18.0);
                                    crate::icons::icon(ui, Icon::Columns, 13.0, pal.accent);
                                    ui.add(
                                        egui::Label::new(dim(RichText::new("Concepto").color(pal.text)))
                                            .truncate()
                                            .selectable(false),
                                    );
                                }
                            }
                            BudgetColumn::Description => {
                                let text = cell_text(app, r.id, *c);
                                if is_group {
                                    ui.add(
                                        egui::Label::new(dim(RichText::new(text).strong().color(pal.text)))
                                            .truncate()
                                            .selectable(false),
                                    );
                                } else {
                                    // Dos renglones visibles; el resto se recorta y se ve completo en la ayuda.
                                    let label = egui::Label::new(dim(RichText::new(&text).size(11.5).color(pal.text)))
                                        .selectable(false);
                                    let resp = ui.add(if wrap { label.wrap() } else { label.truncate() });
                                    if text.len() > if wrap { 90 } else { 50 } {
                                        resp.on_hover_text(text);
                                    }
                                }
                            }
                            _ => {
                                let text = cell_text(app, r.id, *c);
                                let mut rt = RichText::new(text);
                                if is_group {
                                    rt = rt.strong().color(if *c == BudgetColumn::Code && r.depth == 0 {
                                        pal.brand
                                    } else {
                                        pal.text
                                    });
                                }
                                rt = dim(rt);
                                if *c == BudgetColumn::Origin {
                                    rt = rt.small().color(pal.text_muted);
                                }
                                if c.is_numeric() {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.add(egui::Label::new(rt.monospace()).truncate().selectable(false));
                                    });
                                } else {
                                    ui.add(egui::Label::new(rt).truncate().selectable(false));
                                }
                            }
                        }
                    });
                    if resp.double_clicked() {
                        double = Some((r.id, *c));
                    } else if resp.clicked() {
                        clicked = Some((r.id, resp.ctx.input(|i| i.modifiers)));
                    }
                    if resp.secondary_clicked() {
                        context_target = Some(r.id);
                    }
                }
                row.response().context_menu(|ui| context_menu(app, ui, r.id));
            });
        });

    // Aplicar resultados de la edición.
    match edit_result {
        Some(EditOutcome::Commit) => {
            commit_edit(app);
        }
        Some(EditOutcome::CommitAndMove { backwards }) => {
            if let Some(e) = app.views.budget.editing.clone()
                && commit_edit(app)
                && let Some(next) = next_editable(app, e.id, e.column, backwards)
            {
                start_edit(app, e.id, next);
            }
        }
        Some(EditOutcome::Cancel) => app.views.budget.editing = None,
        None => {}
    }
    if let Some(id) = toggle {
        let c = &mut app.views.budget.collapsed;
        if !c.remove(&id) {
            c.insert(id);
        }
    }
    if let Some(id) = context_target
        && !app.views.budget.selection.contains(&id)
    {
        app.views.budget.select_only(id);
    }
    if let Some((id, col)) = double {
        if editable(app, id, col) {
            start_edit(app, id, col);
        } else if col == BudgetColumn::Amount || col == BudgetColumn::Share {
            app.log.info("El importe se calcula: cantidad × precio unitario.");
        }
    } else if let Some((id, mods)) = clicked {
        if app.views.budget.editing.is_some() {
            commit_edit(app);
        }
        let st = &mut app.views.budget;
        if mods.command {
            if !st.selection.remove(&id) {
                st.selection.insert(id);
            }
            st.active = Some(id);
            st.anchor = Some(id);
        } else if mods.shift {
            let a = st.anchor.and_then(|a| rows.iter().position(|r| r.id == a));
            let b = rows.iter().position(|r| r.id == id);
            if let (Some(a), Some(b)) = (a, b) {
                let (x, y) = if a <= b { (a, b) } else { (b, a) };
                st.selection = rows[x..=y].iter().map(|r| r.id).collect();
                st.active = Some(id);
            }
        } else {
            st.select_only(id);
        }
    }
}

enum EditOutcome {
    Commit,
    CommitAndMove { backwards: bool },
    Cancel,
}

fn edit_cell(app: &mut NeoApp, ui: &mut egui::Ui) -> Option<EditOutcome> {
    let pal = app.palette;
    let edit = app.views.budget.editing.as_mut()?;
    let numeric = edit.column.is_numeric();
    let mut te = egui::TextEdit::singleline(&mut edit.buffer)
        .desired_width(f32::INFINITY)
        .id(egui::Id::unique("budget_cell_edit"));
    if numeric {
        te = te.align(egui::Align2::RIGHT_CENTER);
    }
    if edit.error.is_some() {
        te = te.text_color(pal.error);
    }
    let resp = ui.add(te);
    if edit.request_focus {
        resp.request_focus();
        edit.request_focus = false;
    }
    if let Some(err) = &edit.error {
        resp.clone().on_hover_text(err.clone());
        resp.show_tooltip_text(err.clone());
    }
    let (enter, esc, tab, shift) = ui
        .input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape), i.key_pressed(Key::Tab), i.modifiers.shift));
    if esc {
        return Some(EditOutcome::Cancel);
    }
    if tab && (resp.has_focus() || resp.lost_focus()) {
        return Some(EditOutcome::CommitAndMove { backwards: shift });
    }
    if resp.lost_focus() || (enter && resp.has_focus()) {
        return Some(EditOutcome::Commit);
    }
    None
}

fn context_menu(app: &mut NeoApp, ui: &mut egui::Ui, id: NodeId) {
    use crate::icons::Icon as I;
    use crate::widgets::{menu_future, menu_item};
    use neodapus_app::{Stage, ViewId};
    let pal = app.palette;
    ui.set_min_width(330.0);
    let mut act: Option<Action> = None;
    let mut pick = |ui: &mut egui::Ui, g: I, label: &str, keys: &str, a: Action| {
        if menu_item(ui, &pal, Some(g), label, keys, true) {
            act = Some(a);
        }
    };
    pick(ui, I::AddRow, "Agregar elemento", "Insert", Action::InsertConcept);
    pick(ui, I::AddGroup, "Agregar agrupador", "Ctrl+Mayús+A", Action::InsertGroup);
    pick(ui, I::Indent, "Agregar agrupador en siguiente nivel", "Ctrl+Mayús+G", Action::InsertGroupChild);
    pick(ui, I::Pencil, "Modificar", "F2", Action::EditActive);
    pick(ui, I::Delete, "Eliminar", "Supr", Action::Delete);
    pick(ui, I::Matrix, "Desglosar", "Mayús+F2", Action::ShowBreakdown);
    menu_future(
        ui,
        &pal,
        Some(I::Matrix),
        "Desglosar en pestaña nueva",
        Stage::M1_3,
        "Matriz del concepto en otra pestaña",
    );
    menu_future(ui, &pal, Some(I::Gantt), "Reiniciar actividad", Stage::M1_7, "Quitar fechas y duración del programa");
    menu_future(ui, &pal, Some(I::Close), "Desasociar matriz", Stage::M1_3, "Volver al precio unitario capturado");
    ui.separator();
    pick(ui, I::Chart, "Análisis", "F4", Action::OpenView(ViewId::BudgetAnalysis));
    pick(ui, I::Refresh, "Recalcular", "F9", Action::Recalculate);
    pick(ui, I::Search, "En catálogos", "F5", Action::FocusSearch);
    ui.separator();
    menu_future(ui, &pal, Some(I::Family), "Cambiar familia", Stage::M1_2, "Familia y subfamilia del concepto");
    menu_future(ui, &pal, Some(I::Cut), "Cortar", Stage::M1_1, "Cortar y pegar renglones");
    pick(ui, I::Copy, "Copiar", "Ctrl+C", Action::Copy);
    pick(ui, I::Paste, "Pegar", "Ctrl+V", Action::Paste);
    pick(ui, I::Table, "Copiar con encabezados", "", Action::CopyWithHeaders);
    ui.separator();
    pick(ui, I::Up, "Subir", "Alt+Arriba", Action::MoveUp);
    pick(ui, I::Down, "Bajar", "Alt+Abajo", Action::MoveDown);
    pick(ui, I::Indent, "Sangrar", "Alt+Der.", Action::Indent);
    pick(ui, I::Outdent, "Desangrar", "Alt+Izq.", Action::Outdent);
    pick(ui, I::Columns, "Columnas…", "", Action::ConfigureColumns);
    if let Some(a) = act {
        // La acción se aplica al renglón del menú.
        if !app.views.budget.selection.contains(&id) {
            app.views.budget.select_only(id);
        }
        app.views.budget.active = Some(id);
        app.queue.push(a);
    }
}

/// Muestra el menú contextual fijo junto a un renglón; solo lo usa la corrida
/// automática de capturas, que no puede hacer clic derecho.
pub fn preview_context_menu(app: &mut NeoApp, ctx: &egui::Context, id: NodeId, pos: egui::Pos2) {
    egui::Area::new(egui::Id::unique("budget_menu_preview")).order(egui::Order::Foreground).fixed_pos(pos).show(
        ctx,
        |ui| {
            egui::Frame::menu(ui.style()).show(ui, |ui| {
                // Se dibuja con acciones desactivadas: la vista previa no debe ejecutar nada.
                let queued = app.queue.len();
                context_menu(app, ui, id);
                app.queue.truncate(queued);
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Nav; 6] = [Nav::Down, Nav::Up, Nav::First, Nav::Last, Nav::PageDown, Nav::PageUp];

    #[test]
    fn navigation_on_empty_sheet_never_moves() {
        for nav in ALL {
            assert_eq!(nav_target(0, None, nav), None);
            // Un activo «colgado» de una vista anterior tampoco provoca un índice inválido.
            assert_eq!(nav_target(0, Some(5), nav), None);
        }
    }

    #[test]
    fn navigation_stays_in_range() {
        assert_eq!(nav_target(1, Some(0), Nav::Down), Some(0));
        assert_eq!(nav_target(1, Some(0), Nav::Up), Some(0));
        assert_eq!(nav_target(30, Some(25), Nav::PageDown), Some(29));
        assert_eq!(nav_target(30, Some(5), Nav::PageUp), Some(0));
        assert_eq!(nav_target(30, None, Nav::Down), Some(0));
        assert_eq!(nav_target(30, Some(99), Nav::Up), Some(28), "posición fuera de rango se acota");
        for len in 1..5 {
            for nav in ALL {
                for pos in [None, Some(0), Some(len - 1), Some(len + 3)] {
                    let t = nav_target(len, pos, nav).unwrap();
                    assert!(t < len);
                }
            }
        }
    }
}
