//! Hoja de presupuesto: árbol de agrupadores y conceptos con edición en celda.

use std::str::FromStr;

use egui::{Align, Key, Layout, Modifiers, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::budget_ops::VisibleRow;
use neodapus_app::edit_ops::DropTarget;
use neodapus_app::filters::{cell_value, visible_rows_filtered};
use neodapus_app::{Command, ViewId};
use neodapus_domain::{
    ColumnKey, ColumnSpec, CustomFieldKind, FieldValue, Money, NodeField, NodeId, NodeValue, Quantity,
    money::group_thousands,
};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::Icon;
use crate::state::{BudgetColumn, CellEdit, ColumnExt, DropZone};

/// Lo que se arrastra en la hoja: el renglón tomado (si está seleccionado,
/// viaja toda la selección).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DragRows(pub NodeId);

const ROW_H: f32 = 22.0;
/// Altura de un concepto: dos renglones de descripción.
const CONCEPT_ROW_H: f32 = 36.0;
/// Ancho mínimo de la hoja; por debajo aparece la barra de desplazamiento horizontal.
const BUDGET_MIN_WIDTH: f32 = 900.0;

/// Renglones visibles de la hoja: contraídos, filtro y «resumen de agrupadores».
pub fn sheet_rows(app: &NeoApp) -> Vec<VisibleRow> {
    let Some(session) = app.session.as_ref() else { return Vec::new() };
    let st = &app.views.budget;
    let doc = session.doc();
    let totals = session.totals();
    let custom = session.custom_values();
    let mut rows = visible_rows_filtered(&doc.budget, &st.collapsed, &st.filter, &st.column_filters, |id, col| {
        let node = doc.budget.get(id).expect("renglón existente");
        cell_value(node, col, &doc.sheet, totals.amount(id).0, |f| custom.get(id, f).and_then(|r| r.clone().ok()))
    });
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
                    RichText::new("PU capturado a mano · arrastre el asa de la columna Tipo para mover renglones")
                        .small()
                        .color(pal.brand),
                )
                .truncate(),
            );
        },
    );
    filter_chips(app, ui);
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

/// Filtros por columna activos y renglones cortados, con su botón para quitarlos.
fn filter_chips(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let sheet = &session.doc().sheet;
    let labels: Vec<String> = app
        .views
        .budget
        .column_filters
        .iter()
        .map(|f| format!("{} {} {}", column_label(sheet, f.column), f.op.sheet_label(), f.value.trim()))
        .collect();
    let cut = app.views.budget.cut.as_ref().map(|(ids, _)| ids.len());
    if labels.is_empty() && cut.is_none() {
        return;
    }
    let mut remove: Option<usize> = None;
    let mut clear_cut = false;
    ui.horizontal_wrapped(|ui| {
        crate::icons::icon(ui, Icon::Filter, 13.0, pal.accent);
        for (i, l) in labels.iter().enumerate() {
            ui.label(RichText::new(l).small().color(pal.text));
            if crate::widgets::tool_button(ui, &pal, Icon::Close, true, "Quitar este filtro").clicked() {
                remove = Some(i);
            }
        }
        if !labels.is_empty() && ui.small_button("Quitar filtros").clicked() {
            app.queue.push(Action::ClearColumnFilters);
        }
        if let Some(n) = cut {
            ui.separator();
            crate::icons::icon(ui, Icon::Cut, 13.0, pal.brand);
            ui.label(
                RichText::new(format!("{n} renglón(es) cortados: seleccione el destino y pegue (Ctrl+V)"))
                    .small()
                    .color(pal.brand),
            );
            if crate::widgets::tool_button(ui, &pal, Icon::Close, true, "Cancelar el corte").clicked() {
                clear_cut = true;
            }
        }
    });
    if let Some(i) = remove {
        app.views.budget.column_filters.remove(i);
    }
    if clear_cut {
        app.views.budget.cut = None;
    }
}

/// Encabezado de una columna (propia o personalizada).
pub fn column_label(sheet: &neodapus_domain::SheetSettings, key: ColumnKey) -> String {
    match key {
        ColumnKey::Builtin(b) => b.label().to_string(),
        ColumnKey::Custom(f) => sheet.field(f).map_or_else(|| "?".into(), |f| f.name.clone()),
    }
}

fn is_numeric_column(sheet: &neodapus_domain::SheetSettings, key: ColumnKey) -> bool {
    match key {
        ColumnKey::Builtin(b) => b.is_numeric(),
        ColumnKey::Custom(f) => sheet.field(f).is_some_and(|f| f.kind.is_numeric()),
    }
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
    // Con una ventana encima, lo que se teclea o se pega no es de la hoja.
    if app.dialogs.covers_lists() || ui.ctx().memory(|m| m.focused().is_some() || m.top_modal_layer().is_some()) {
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
            egui::Event::Cut => app.queue.push(Action::Cut),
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

pub(crate) fn cell_text(app: &NeoApp, id: NodeId, key: ColumnKey) -> String {
    let Some(s) = app.session.as_ref() else { return String::new() };
    let Some(n) = s.doc().budget.get(id) else { return String::new() };
    let r = s.doc().info.rounding;
    let col = match key {
        ColumnKey::Builtin(b) => b,
        ColumnKey::Custom(fid) => {
            let Some(f) = s.doc().sheet.field(fid) else { return String::new() };
            return match &f.kind {
                CustomFieldKind::Text | CustomFieldKind::Number { .. } => match n.extra.get(&fid) {
                    Some(FieldValue::Text(t)) => t.clone(),
                    Some(FieldValue::Number(v)) => group_thousands(*v, f.kind.decimals(), r.strategy),
                    None => String::new(),
                },
                CustomFieldKind::Formula { decimals, .. } => match s.custom_values().get(id, fid) {
                    Some(Ok(v)) => group_thousands(*v, *decimals, r.strategy),
                    Some(Err(_)) => "#ERROR".into(),
                    None => String::new(),
                },
            };
        }
    };
    match col {
        BudgetColumn::Code => n.code.clone(),
        BudgetColumn::Description => n.description.clone(),
        BudgetColumn::Unit if !n.is_group() || r.group_quantities => n.unit.clone(),
        BudgetColumn::Quantity if !n.is_group() => n.quantity.format(r.quantity_decimals, r.strategy),
        // Agrupador con cantidad (si la obra lo permite): se ve como un
        // renglón de concepto, con precio unitario = suma de sus hijos.
        // Vacía si no se capturó (cuenta como 1); «0.000» si es cero explícito.
        BudgetColumn::Quantity if r.group_quantities => {
            n.group_quantity.map(|q| q.format(r.quantity_decimals, r.strategy)).unwrap_or_default()
        }
        BudgetColumn::UnitPrice if !n.is_group() => n.unit_price.format(r.unit_price_decimals, r.strategy),
        BudgetColumn::UnitPrice if r.group_quantities => {
            s.totals().group_price(id).map(|p| p.format(r.amount_decimals, r.strategy)).unwrap_or_default()
        }
        BudgetColumn::Amount => s.totals().amount(id).format(r.amount_decimals, r.strategy),
        BudgetColumn::Share => s.totals().share_percent(id).map(|p| format!("{p:.2} %")).unwrap_or_default(),
        BudgetColumn::Origin if !n.is_group() => n.price_origin.label().to_string(),
        _ => String::new(),
    }
}

/// Mensaje de error de un campo calculado (para la ayuda emergente).
fn formula_error(app: &NeoApp, id: NodeId, key: ColumnKey) -> Option<String> {
    let ColumnKey::Custom(fid) = key else { return None };
    app.session.as_ref()?.custom_values().get(id, fid)?.clone().err()
}

/// Ayuda en la cantidad de un agrupador (si la obra la permite).
fn group_quantity_hint(app: &NeoApp, id: NodeId, key: ColumnKey) -> Option<&'static str> {
    let s = app.session.as_ref()?;
    let n = s.doc().budget.get(id)?;
    if key != ColumnKey::Builtin(BudgetColumn::Quantity) || !n.is_group() || !s.doc().info.rounding.group_quantities {
        return None;
    }
    Some(match n.group_quantity {
        None => "Sin capturar: cuenta como 1 (importe = suma de sus renglones). F2 para capturar.",
        Some(q) if q.is_zero() => {
            "Cero capturado: el importe del agrupador es cero. Borre la cantidad para «sin capturar»."
        }
        Some(_) => "Importe = cantidad × suma de sus renglones. Borre la cantidad para «sin capturar».",
    })
}

/// ¿Se puede capturar esta celda?
pub(crate) fn is_editable(app: &NeoApp, id: NodeId, key: ColumnKey) -> bool {
    editable(app, id, key)
}

fn editable(app: &NeoApp, id: NodeId, key: ColumnKey) -> bool {
    let Some(s) = app.session.as_ref() else { return false };
    let Some(n) = s.doc().budget.get(id) else { return false };
    match key {
        ColumnKey::Builtin(b) => {
            b.field().is_some_and(|f| f.applies_to(n.kind))
                // Unidad y cantidad de un agrupador, solo si la obra lo permite.
                && (!n.is_group() || s.doc().info.rounding.group_quantities)
        }
        ColumnKey::Custom(fid) => s.doc().sheet.field(fid).is_some_and(|f| f.kind.is_capturable()),
    }
}

pub fn start_edit(app: &mut NeoApp, id: NodeId, col: impl Into<ColumnKey>) {
    let col = col.into();
    if !editable(app, id, col) {
        return;
    }
    let n = app.session.as_ref().and_then(|s| s.doc().budget.get(id));
    let buffer = match (col, n) {
        (ColumnKey::Builtin(BudgetColumn::Quantity), Some(n)) if n.is_group() => {
            n.group_quantity.map(|q| q.0.normalize().to_string()).unwrap_or_default()
        }
        (ColumnKey::Builtin(BudgetColumn::Quantity), Some(n)) => n.quantity.0.normalize().to_string(),
        (ColumnKey::Builtin(BudgetColumn::UnitPrice), Some(n)) => n.unit_price.0.normalize().to_string(),
        (ColumnKey::Custom(fid), Some(n)) => match n.extra.get(&fid) {
            Some(FieldValue::Number(v)) => v.normalize().to_string(),
            Some(FieldValue::Text(t)) => t.clone(),
            None => String::new(),
        },
        _ => cell_text(app, id, col),
    };
    app.views.budget.select_only(id);
    app.views.budget.editing =
        Some(CellEdit { id, column: col, buffer, error: None, request_focus: true, fresh: true });
}

/// Intenta aplicar la edición; devuelve `true` si terminó (aplicada o sin cambios).
pub fn commit_edit(app: &mut NeoApp) -> bool {
    let Some(edit) = app.views.budget.editing.clone() else { return true };
    if app.task.is_some() {
        // La celda sigue abierta con lo escrito hasta que la tarea termine.
        if let Some(e) = app.views.budget.editing.as_mut() {
            e.request_focus = true;
        }
        return false;
    }
    if let ColumnKey::Custom(fid) = edit.column {
        let Some(s) = app.session.as_ref() else { return true };
        let cmd = match neodapus_app::fields::set_value(&s.doc().sheet, edit.id, fid, &edit.buffer) {
            Ok(c) => c,
            Err(e) => return fail(app, &e.to_string()),
        };
        let current = s.doc().budget.get(edit.id).and_then(|n| n.extra.get(&fid).cloned());
        if let Command::SetExtra { value, .. } = &cmd
            && *value != current
            && let Err(e) = app.try_execute(cmd)
        {
            return fail(app, &e.to_string());
        }
        app.views.budget.editing = None;
        return true;
    }
    let ColumnKey::Builtin(builtin) = edit.column else { return true };
    let Some(field) = builtin.field() else { return true };
    let is_group = app.session.as_ref().and_then(|s| s.doc().budget.get(edit.id)).is_some_and(|n| n.is_group());
    let value = match field {
        // Agrupador: vacío = sin capturar (cuenta como 1); «0» = cero explícito.
        NodeField::Quantity if is_group && edit.buffer.trim().is_empty() => NodeValue::GroupQuantity(None),
        NodeField::Quantity if is_group => match Quantity::from_str(edit.buffer.trim()) {
            Ok(q) if !q.is_negative() => NodeValue::GroupQuantity(Some(q)),
            Ok(_) => return fail(app, "La cantidad no puede ser negativa."),
            Err(e) => {
                return fail(
                    app,
                    &format!("Cantidad no válida: {}. Ejemplo: 2, o vacía para «sin capturar»", e.reason),
                );
            }
        },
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
    // Si la obra no lo acepta, la celda se queda abierta con el motivo.
    if current.as_ref() != Some(&value)
        && let Err(e) = app.try_execute(Command::SetField { id: edit.id, field, value })
    {
        return fail(app, &e.to_string());
    }
    app.views.budget.editing = None;
    true
}

fn fail(app: &mut NeoApp, msg: &str) -> bool {
    if let Some(e) = app.views.budget.editing.as_mut() {
        e.error = Some(msg.to_string());
        e.request_focus = true;
    }
    false
}

fn next_editable(app: &NeoApp, id: NodeId, from: ColumnKey, backwards: bool) -> Option<ColumnKey> {
    let cols: Vec<ColumnKey> = app.session.as_ref()?.doc().sheet.visible_columns().iter().map(|c| c.key).collect();
    let idx = cols.iter().position(|c| *c == from)?;
    let order: Vec<ColumnKey> =
        if backwards { cols[..idx].iter().rev().copied().collect() } else { cols[idx + 1..].to_vec() };
    order.into_iter().find(|c| editable(app, id, *c))
}

fn table(app: &mut NeoApp, ui: &mut egui::Ui, rows: &[VisibleRow]) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let sheet = session.doc().sheet.clone();
    let cols: Vec<ColumnSpec> = sheet.visible_columns();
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

    // El estado de la tabla (anchos) depende de la configuración guardada en la
    // obra: si cambia, la tabla vuelve a tomar los anchos guardados.
    let layout_salt = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for c in &cols {
            c.key.storage_key().hash(&mut h);
            c.width.hash(&mut h);
        }
        h.finish()
    };
    let requested: Vec<f32> = cols
        .iter()
        .map(|c| {
            c.width.map(f32::from).unwrap_or(match c.key {
                ColumnKey::Builtin(b) => b.width_px(),
                ColumnKey::Custom(_) => 100.0,
            })
        })
        .collect();
    let dragging = egui::DragAndDrop::has_payload_of_type::<DragRows>(ui.ctx());
    let mut builder = TableBuilder::new(ui)
        .id_salt(("budget_table", layout_salt))
        .striped(false)
        .resizable(true)
        .sense(Sense::click())
        .cell_layout(Layout::left_to_right(Align::Center))
        .auto_shrink([false, false]);
    for (c, w) in cols.iter().zip(&requested) {
        let col = if c.key == ColumnKey::Builtin(BudgetColumn::Description) {
            Column::remainder().at_least(200.0).clip(true)
        } else {
            Column::initial(*w).at_least(f32::from(neodapus_domain::MIN_COLUMN_WIDTH)).clip(true)
        };
        builder = builder.column(col);
    }
    if let Some(offset) = scroll_offset {
        builder = builder.vertical_scroll_offset(offset);
    }

    // Acciones diferidas (no se puede mutar la sesión mientras se dibuja).
    let mut clicked: Option<(NodeId, Modifiers)> = None;
    let mut double: Option<(NodeId, ColumnKey)> = None;
    let mut toggle: Option<NodeId> = None;
    let mut edit_result: Option<EditOutcome> = None;
    let mut context_target: Option<NodeId> = None;
    let mut dropped: Option<(NodeId, NodeId, DropZone)> = None;
    let mut hint: Option<(NodeId, DropZone)> = None;
    let mut header_widths: Vec<f32> = Vec::with_capacity(cols.len());
    let mut header_menu: Option<Action> = None;

    let level_labels: Vec<String> = session.doc().info.level_labels.clone();
    let direct_cost = session.totals().direct_cost.format(2, session.doc().info.rounding.strategy);
    let filtered: Vec<ColumnKey> = app.views.budget.column_filters.iter().map(|f| f.column).collect();
    let current_hint = app.views.budget.drop_hint;

    builder
        .header(24.0, |mut header| {
            for c in &cols {
                let (rect, resp) = header.col(|ui| {
                    let mut label = if c.key == ColumnKey::Builtin(BudgetColumn::Amount) {
                        format!("Importe {direct_cost}")
                    } else {
                        column_label(&sheet, c.key)
                    };
                    if filtered.contains(&c.key) {
                        label = format!("{label} (filtrada)");
                    }
                    let text = RichText::new(label).strong().size(11.5).color(pal.text);
                    if is_numeric_column(&sheet, c.key) {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add(egui::Label::new(text).truncate())
                        });
                    } else {
                        ui.with_layout(Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                            ui.add(egui::Label::new(text).truncate())
                        });
                    }
                });
                header_widths.push(rect.width());
                let key = c.key;
                resp.context_menu(|ui| {
                    ui.set_min_width(220.0);
                    if ui.button("Filtrar por esta columna…").clicked() {
                        header_menu = Some(Action::FilterColumn(Some(key)));
                        ui.close();
                    }
                    if filtered.contains(&key) && ui.button("Quitar filtros").clicked() {
                        header_menu = Some(Action::ClearColumnFilters);
                        ui.close();
                    }
                    if ui.button("Configurar columnas…").clicked() {
                        header_menu = Some(Action::ConfigureColumns);
                        ui.close();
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
                let style = sheet.level_style(r.depth);
                let fill = if is_group {
                    style.fill_color.map(|[r, g, b]| egui::Color32::from_rgb(r, g, b)).unwrap_or(pal.group_row(r.depth))
                } else {
                    egui::Color32::TRANSPARENT
                };
                let group_text = style.text_color.map(|[r, g, b]| egui::Color32::from_rgb(r, g, b));
                row.set_selected(selected);
                for c in &cols {
                    let (_rect, resp) = row.col(|ui| {
                        if is_group && !selected {
                            ui.painter().rect_filled(ui.max_rect().expand2(egui::vec2(4.0, 1.0)), 0.0, fill);
                        }
                        let editing_here =
                            app.views.budget.editing.as_ref().is_some_and(|e| e.id == r.id && e.column == c.key);
                        if editing_here {
                            edit_result = edit_cell(app, ui);
                            return;
                        }
                        let dim = |rt: RichText| if r.is_match { rt } else { rt.color(pal.text_muted) };
                        let group_style = |rt: RichText| {
                            let mut rt = rt.color(group_text.unwrap_or(pal.text));
                            if style.bold {
                                rt = rt.strong();
                            }
                            if style.italic {
                                rt = rt.italics();
                            }
                            rt
                        };
                        match c.key {
                            ColumnKey::Builtin(BudgetColumn::RowNumber) => {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(RichText::new((index + 1).to_string()).size(11.0).color(pal.text_muted));
                                });
                            }
                            ColumnKey::Builtin(BudgetColumn::Kind) => {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                // Asa para arrastrar el renglón (y la selección, si es parte de ella).
                                ui.dnd_drag_source(egui::Id::unique(("drag_row", r.id)), DragRows(r.id), |ui| {
                                    crate::icons::icon(ui, crate::icons::Icon::Grip, 12.0, pal.text_muted);
                                })
                                .response
                                .on_hover_text("Arrastre para mover el renglón (o la selección)");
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
                                        egui::Label::new(dim(group_style(RichText::new(lvl))))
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
                            ColumnKey::Builtin(BudgetColumn::Description) => {
                                let text = cell_text(app, r.id, c.key);
                                if is_group {
                                    ui.add(
                                        egui::Label::new(dim(group_style(RichText::new(text))))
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
                            key => {
                                let text = cell_text(app, r.id, key);
                                let error = formula_error(app, r.id, key);
                                let mut rt = RichText::new(text);
                                if is_group {
                                    rt = group_style(rt);
                                    if key == ColumnKey::Builtin(BudgetColumn::Code)
                                        && r.depth == 0
                                        && group_text.is_none()
                                    {
                                        rt = rt.color(pal.brand);
                                    }
                                }
                                rt = dim(rt);
                                if key == ColumnKey::Builtin(BudgetColumn::Origin) {
                                    rt = rt.small().color(pal.text_muted);
                                }
                                if error.is_some() {
                                    rt = rt.color(pal.error);
                                }
                                let resp = if is_numeric_column(&sheet, key) {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.add(egui::Label::new(rt.monospace()).truncate().selectable(false))
                                    })
                                    .inner
                                } else {
                                    ui.add(egui::Label::new(rt).truncate().selectable(false))
                                };
                                if let Some(e) = error {
                                    resp.on_hover_text(e);
                                } else if let Some(hint) = group_quantity_hint(app, r.id, key) {
                                    resp.on_hover_text(hint);
                                }
                            }
                        }
                    });
                    if c.key == ColumnKey::Builtin(BudgetColumn::Description) {
                        crate::script::mark(&resp.ctx, format!("hoja.{}", r.id.0), resp.rect);
                    }
                    if resp.double_clicked() {
                        double = Some((r.id, c.key));
                    } else if resp.clicked() {
                        clicked = Some((r.id, resp.ctx.input(|i| i.modifiers)));
                    }
                    if resp.secondary_clicked() {
                        context_target = Some(r.id);
                    }
                }
                let resp = row.response();
                // Soltar renglones arrastrados: antes, dentro (agrupador) o después.
                if dragging
                    && let Some(pos) = resp.ctx.pointer_interact_pos()
                    && resp.rect.contains(pos)
                {
                    let t = (pos.y - resp.rect.top()) / resp.rect.height().max(1.0);
                    let zone = DropZone::from_fraction(t, is_group);
                    hint = Some((r.id, zone));
                    if let Some(p) = resp.dnd_release_payload::<DragRows>() {
                        dropped = Some((p.0, r.id, zone));
                    }
                }
                if current_hint.is_some_and(|(id, _)| id == r.id) {
                    let zone = current_hint.map(|(_, z)| z).unwrap_or(DropZone::After);
                    let rect = resp.rect;
                    let stroke = egui::Stroke::new(2.0, pal.accent);
                    match zone {
                        DropZone::Before => {
                            resp.ctx.debug_painter().hline(rect.x_range(), rect.top(), stroke);
                        }
                        DropZone::After => {
                            resp.ctx.debug_painter().hline(rect.x_range(), rect.bottom(), stroke);
                        }
                        DropZone::Inside => {
                            resp.ctx.debug_painter().rect_stroke(rect, 2.0, stroke, egui::StrokeKind::Inside);
                        }
                    }
                }
                resp.context_menu(|ui| context_menu(app, ui, r.id));
            });
        });
    app.views.budget.drop_hint = if dragging { hint } else { None };
    if let Some(a) = header_menu {
        app.queue.push(a);
    }

    // Anchos: al soltar el borde de una columna se guarda el ancho nuevo con la obra.
    let pointer_down = ui.input(|i| i.pointer.any_down());
    let released = ui.input(|i| i.pointer.any_released());
    let st = &mut app.views.budget;
    if pointer_down && st.width_baseline.is_none() {
        st.width_baseline = Some(header_widths.clone());
    } else if released
        && let Some(base) = st.width_baseline.take()
        && base.len() == header_widths.len()
    {
        let mut new_sheet = sheet.clone();
        let mut changed = false;
        for ((c, (old, new)), req) in cols.iter().zip(base.iter().zip(&header_widths)).zip(&requested) {
            if c.key == ColumnKey::Builtin(BudgetColumn::Description) || (new - old).abs() < 1.5 {
                continue;
            }
            if let Some(Command::SetSheet(s)) = neodapus_app::fields::set_width(&new_sheet, c.key, req + (new - old)) {
                new_sheet = *s;
                changed = true;
            }
        }
        if changed {
            app.execute(Command::SetSheet(Box::new(new_sheet)));
        }
    } else if !pointer_down {
        st.width_baseline = None;
    }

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
    if let Some((dragged, onto, zone)) = dropped {
        drop_rows(app, dragged, onto, zone);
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
        } else if matches!(col, ColumnKey::Builtin(BudgetColumn::Amount | BudgetColumn::Share)) {
            app.log.info("El importe se calcula: cantidad × precio unitario.");
        } else if matches!(col, ColumnKey::Custom(_)) {
            app.log.info("Ese campo se calcula con su fórmula (Herramientas › Campos).");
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

/// Mueve lo arrastrado: la selección completa si el renglón tomado es parte
/// de ella; si no, solo ese renglón.
pub fn drop_rows(app: &mut NeoApp, dragged: NodeId, onto: NodeId, zone: DropZone) {
    let Some(s) = app.session.as_ref() else { return };
    let sel = if app.views.budget.selection.contains(&dragged) {
        app.views.budget.selection.clone()
    } else {
        [dragged].into()
    };
    let target = match zone {
        DropZone::Before => DropTarget::Before(onto),
        DropZone::After => DropTarget::After(onto),
        DropZone::Inside => DropTarget::Inside(onto),
    };
    match neodapus_app::edit_ops::move_nodes(&s.doc().budget, &sel, target) {
        Ok(Some(cmd)) => {
            let label = cmd.label();
            if app.execute(cmd).is_some() {
                app.views.budget.selection = sel;
                app.views.budget.active = Some(dragged);
                if zone == DropZone::Inside {
                    app.views.budget.collapsed.remove(&onto);
                }
                app.log.info(format!("{label}. Ctrl+Z para deshacer."));
            }
        }
        Ok(None) => {}
        Err(e) => app.log.warn(format!("No se puede mover ahí: {e}")),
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
    let numeric = app.session.as_ref().is_some_and(|s| is_numeric_column(&s.doc().sheet, edit.column));
    let id = egui::Id::unique("budget_cell_edit");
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
    pick(ui, I::Matrix, "Desglosar en pestaña nueva", "Ctrl+Mayús+F2", Action::BreakdownTab);
    menu_future(ui, &pal, Some(I::Gantt), "Reiniciar actividad", Stage::M1_7, "Quitar fechas y duración del programa");
    menu_future(ui, &pal, Some(I::Close), "Desasociar matriz", Stage::M1_3, "Volver al precio unitario capturado");
    ui.separator();
    pick(ui, I::Chart, "Análisis", "F4", Action::OpenView(ViewId::BudgetAnalysis));
    pick(ui, I::Refresh, "Recalcular", "F9", Action::Recalculate);
    pick(ui, I::Search, "En catálogos", "F5", Action::FocusSearch);
    ui.separator();
    menu_future(ui, &pal, Some(I::Family), "Cambiar familia", Stage::M1_2, "Familia y subfamilia del concepto");
    pick(ui, I::Cut, "Cortar", "Ctrl+X", Action::Cut);
    pick(ui, I::Copy, "Copiar", "Ctrl+C", Action::Copy);
    pick(ui, I::Paste, "Pegar", "Ctrl+V", Action::Paste);
    pick(ui, I::Table, "Copiar con encabezados", "", Action::CopyWithHeaders);
    pick(ui, I::Import, "Pegar con asistente…", "", Action::PasteWizard);
    ui.separator();
    pick(ui, I::AddGroup, "Agrupar selección…", "Ctrl+Mayús+J", Action::GroupSelection);
    pick(ui, I::Percent, "Edición masiva…", "", Action::MassEdit);
    pick(ui, I::Search, "Buscar y reemplazar…", "Ctrl+H", Action::FindReplace);
    pick(ui, I::Levels, "Numerar claves…", "", Action::Renumber);
    ui.separator();
    pick(ui, I::Up, "Subir", "Alt+Arriba", Action::MoveUp);
    pick(ui, I::Down, "Bajar", "Alt+Abajo", Action::MoveDown);
    pick(ui, I::Indent, "Sangrar", "Alt+Der.", Action::Indent);
    pick(ui, I::Outdent, "Desangrar", "Alt+Izq.", Action::Outdent);
    pick(ui, I::Filter, "Filtrar por columna…", "", Action::FilterColumn(None));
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
