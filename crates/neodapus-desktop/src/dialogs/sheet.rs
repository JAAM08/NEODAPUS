//! Diálogos de la hoja de presupuesto (M1.1): columnas y estilos por nivel,
//! edición masiva, buscar y reemplazar, numeración de claves, agrupar,
//! filtros por columna, pegado con asistente y versiones nuevas.

use std::collections::BTreeSet;

use egui::RichText;
use neodapus_app::clipboard::{PasteMapping, PasteTarget, parse_mapped, split_table};
use neodapus_app::edit_ops::{self, Found, NumberingScheme, ScaleField, TEXT_FIELDS};
use neodapus_app::filters::{ColumnFilter, FilterOp};
use neodapus_domain::text::MatchOptions;
use neodapus_domain::{ColumnKey, LevelStyle, NodeField, NodeId, Percent, SheetSettings, VersionKind};

use crate::app::NeoApp;
use crate::views::budget::column_label;

/// Configuración de columnas y estilos por nivel en edición.
#[derive(Clone, Debug)]
pub struct ColumnsDraft {
    pub sheet: SheetSettings,
    pub error: Option<String>,
}

/// Edición masiva por porcentaje.
#[derive(Clone, Debug)]
pub struct MassEditDraft {
    pub field: ScaleField,
    pub percent: String,
    pub selection_only: bool,
    pub message: Option<String>,
}

/// Buscar y reemplazar.
#[derive(Clone, Debug, Default)]
pub struct FindDraft {
    pub needle: String,
    pub replacement: String,
    pub exact_case: bool,
    pub whole_word: bool,
    pub selection_only: bool,
    pub fields: [bool; 4],
    pub hits: Vec<Found>,
    pub current: usize,
    pub message: Option<String>,
}

/// Numeración de claves.
#[derive(Clone, Debug)]
pub struct RenumberDraft {
    pub scheme: NumberingScheme,
    pub digits: String,
    pub selection_only: bool,
    pub message: Option<String>,
}

/// Agrupar la selección.
#[derive(Clone, Debug, Default)]
pub struct GroupDraft {
    pub description: String,
}

/// Filtro por columna en edición.
#[derive(Clone, Debug)]
pub struct FilterDraft {
    pub column: ColumnKey,
    pub op: FilterOp,
    pub value: String,
    pub error: Option<String>,
}

/// Asistente para pegar.
#[derive(Clone, Debug)]
pub struct PasteWizard {
    pub text: String,
    pub mapping: PasteMapping,
}

/// Versión nueva.
#[derive(Clone, Debug)]
pub struct VersionDraft {
    pub kind: VersionKind,
    pub name: String,
    pub notes: String,
    pub error: Option<String>,
}

/// Diálogos de la hoja abiertos.
#[derive(Default)]
pub struct SheetDialogs {
    pub columns: Option<ColumnsDraft>,
    pub mass: Option<MassEditDraft>,
    pub find: Option<FindDraft>,
    pub renumber: Option<RenumberDraft>,
    pub group: Option<GroupDraft>,
    pub filter: Option<FilterDraft>,
    pub paste: Option<PasteWizard>,
    pub version: Option<VersionDraft>,
}

impl SheetDialogs {
    pub fn open_mass(&mut self) {
        self.mass = Some(MassEditDraft {
            field: ScaleField::UnitPrice,
            percent: String::new(),
            selection_only: true,
            message: None,
        });
    }
    pub fn open_find(&mut self) {
        if self.find.is_none() {
            self.find = Some(FindDraft { fields: [true, true, false, false], ..Default::default() });
        }
    }
    pub fn open_renumber(&mut self) {
        let scheme = NumberingScheme::default();
        let digits = scheme.digits.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(", ");
        self.renumber = Some(RenumberDraft { scheme, digits, selection_only: false, message: None });
    }
    pub fn open_version(&mut self, kind: VersionKind) {
        let name = format!("{} {}", kind.label(), chrono::Local::now().format("%d/%m/%Y"));
        self.version = Some(VersionDraft { kind, name, notes: String::new(), error: None });
    }
}

fn scope(app: &NeoApp, selection_only: bool) -> BTreeSet<NodeId> {
    if selection_only { app.views.budget.selection.clone() } else { BTreeSet::new() }
}

/// Dibuja los diálogos de la hoja que estén abiertos.
pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    columns(app, ctx);
    mass(app, ctx);
    find(app, ctx);
    renumber(app, ctx);
    group(app, ctx);
    filter(app, ctx);
    paste(app, ctx);
    version(app, ctx);
}

fn rgb_edit(ui: &mut egui::Ui, value: &mut Option<[u8; 3]>, label: &str) {
    let mut on = value.is_some();
    ui.checkbox(&mut on, label);
    match (on, value.as_mut()) {
        (true, Some(c)) => {
            ui.color_edit_button_srgb(c);
        }
        (true, None) => *value = Some([0x8E, 0x2A, 0xAE]),
        (false, _) => *value = None,
    }
}

fn columns(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut draft) = app.dialogs.sheet.columns.take() else { return };
    let pal = app.palette;
    let mut open = true;
    let mut accept = false;
    let mut cancel = false;
    egui::Window::new("Columnas y estilos de la hoja")
        .open(&mut open)
        .resizable(true)
        .default_width(560.0)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Se guardan con la obra: quien la abra la verá igual. Concepto no se puede ocultar.")
                    .small()
                    .color(pal.text_muted),
            );
            crate::widgets::section(ui, &pal, "Orden, visibilidad y ancho");
            let n = draft.sheet.columns.len();
            let mut swap: Option<(usize, usize)> = None;
            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                egui::Grid::new("cols_cfg").num_columns(5).striped(true).spacing([8.0, 3.0]).show(ui, |ui| {
                    ui.strong("Visible");
                    ui.strong("Columna");
                    ui.strong("Ancho");
                    ui.strong("");
                    ui.strong("");
                    ui.end_row();
                    let sheet_names = draft.sheet.clone();
                    for (i, c) in draft.sheet.columns.iter_mut().enumerate() {
                        let can_hide = !matches!(c.key, ColumnKey::Builtin(b) if !b.can_hide());
                        ui.add_enabled(can_hide, egui::Checkbox::without_text(&mut c.visible));
                        ui.label(column_label(&sheet_names, c.key));
                        if c.key == ColumnKey::Builtin(neodapus_domain::BuiltinColumn::Description) {
                            ui.label(RichText::new("ocupa el resto").small().color(pal.text_muted));
                        } else {
                            let mut w = c.width.unwrap_or(match c.key {
                                ColumnKey::Builtin(b) => b.default_width(),
                                ColumnKey::Custom(_) => 100,
                            });
                            if ui
                                .add(
                                    egui::DragValue::new(&mut w)
                                        .range(neodapus_domain::MIN_COLUMN_WIDTH..=neodapus_domain::MAX_COLUMN_WIDTH)
                                        .suffix(" pt"),
                                )
                                .changed()
                            {
                                c.width = Some(w);
                            }
                        }
                        if crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Up, i > 0, "Subir").clicked() {
                            swap = Some((i, i - 1));
                        }
                        if crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Down, i + 1 < n, "Bajar").clicked()
                        {
                            swap = Some((i, i + 1));
                        }
                        ui.end_row();
                    }
                });
            });
            if let Some((a, b)) = swap {
                draft.sheet.columns.swap(a, b);
            }
            if ui.small_button("Anchos iniciales").clicked() {
                for c in &mut draft.sheet.columns {
                    c.width = None;
                }
            }
            crate::widgets::section(ui, &pal, "Estilo de los agrupadores por nivel");
            let labels = app.session.as_ref().map(|s| s.doc().info.level_labels.clone()).unwrap_or_default();
            let mut remove: Option<usize> = None;
            let levels = draft.sheet.level_styles.len();
            for (i, st) in draft.sheet.level_styles.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    let name = labels.get(i).cloned().unwrap_or_else(|| format!("Nivel {}", i + 1));
                    ui.label(RichText::new(format!("{}. {name}", i + 1)).strong());
                    ui.checkbox(&mut st.bold, "Negritas");
                    ui.checkbox(&mut st.italic, "Cursiva");
                    rgb_edit(ui, &mut st.text_color, "Color");
                    rgb_edit(ui, &mut st.fill_color, "Fondo");
                    if levels > 1 && i == levels - 1 && ui.small_button("Quitar").clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                draft.sheet.level_styles.remove(i);
            }
            if levels < 8 && ui.small_button("Agregar nivel").clicked() {
                draft.sheet.level_styles.push(LevelStyle::default());
            }
            ui.label(RichText::new("Los niveles más profundos usan el último estilo.").small().color(pal.text_muted));
            if let Some(e) = &draft.error {
                ui.colored_label(pal.error, e);
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Aceptar").clicked() {
                    accept = true;
                }
                if ui.button("Cancelar").clicked() {
                    cancel = true;
                }
                if ui.button("Campos personalizados…").clicked() {
                    app.queue.push(crate::actions::Action::OpenView(neodapus_app::ViewId::CustomFields));
                    cancel = true;
                }
            });
        });
    if accept {
        match neodapus_app::command::check_sheet(&draft.sheet) {
            Ok(()) => {
                let cmd = neodapus_app::Command::SetSheet(Box::new(draft.sheet.clone()));
                if app.session.as_ref().is_some_and(|s| s.doc().sheet != draft.sheet) && app.execute(cmd).is_some() {
                    app.log.success("Configuración de la hoja actualizada.");
                }
                return;
            }
            Err(e) => draft.error = Some(e.to_string()),
        }
    }
    if open && !cancel {
        app.dialogs.sheet.columns = Some(draft);
    }
}

fn mass(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.sheet.mass.take() else { return };
    let pal = app.palette;
    let mut open = true;
    let mut apply = false;
    let mut close = false;
    let selected = app.views.budget.selection.len();
    egui::Window::new("Edición masiva por porcentaje").open(&mut open).collapsible(false).resizable(false).show(
        ctx,
        |ui| {
            ui.label("Aumenta o disminuye la cantidad o el precio unitario de varios conceptos a la vez.");
            egui::Grid::new("mass").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label("Campo");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut d.field, ScaleField::UnitPrice, ScaleField::UnitPrice.label());
                    ui.radio_value(&mut d.field, ScaleField::Quantity, ScaleField::Quantity.label());
                });
                ui.end_row();
                ui.label("Porcentaje");
                ui.add(egui::TextEdit::singleline(&mut d.percent).hint_text("p. ej. 5 o -3.5").desired_width(120.0));
                ui.end_row();
                ui.label("Alcance");
                ui.vertical(|ui| {
                    ui.radio_value(
                        &mut d.selection_only,
                        true,
                        format!("Selección y su contenido ({selected} renglón(es))"),
                    );
                    ui.radio_value(&mut d.selection_only, false, "Todo el presupuesto");
                });
                ui.end_row();
            });
            ui.label(
                RichText::new(
                    "El resultado se redondea a los decimales de la obra. Los precios que salen de matriz no se tocan.",
                )
                .small()
                .color(pal.text_muted),
            );
            if let Some(m) = &d.message {
                ui.colored_label(pal.warn, m);
            }
            ui.horizontal(|ui| {
                if ui.button("Aplicar").clicked() {
                    apply = true;
                }
                if ui.button("Cerrar").clicked() {
                    close = true;
                }
            });
        },
    );
    if apply && apply_mass(app, &mut d) {
        return;
    }
    if open && !close {
        app.dialogs.sheet.mass = Some(d);
    }
}

/// Aplica la edición masiva del diálogo. Devuelve `true` si se aplicó.
pub fn apply_mass(app: &mut NeoApp, d: &mut MassEditDraft) -> bool {
    let Some(s) = app.session.as_ref() else { return false };
    let pct = d.percent.trim().trim_end_matches('%').trim().parse::<neodapus_domain::Quantity>();
    match pct {
        Err(e) => d.message = Some(format!("Porcentaje no válido {e}")),
        Ok(q) => {
            let sel = scope(app, d.selection_only);
            if d.selection_only && sel.is_empty() {
                d.message = Some("Seleccione renglones o elija «Todo el presupuesto».".into());
            } else {
                match edit_ops::scale(&s.doc().budget, &sel, d.field, Percent(q.0), &s.doc().info.rounding) {
                    Err(e) => d.message = Some(e.to_string()),
                    Ok(edit) => {
                        let skipped = edit.skipped.len();
                        for why in &edit.skipped {
                            app.log.warn(format!("Edición masiva: {why}."));
                        }
                        match edit.command {
                            Some(cmd) => {
                                if app.execute(cmd).is_some() {
                                    app.log.success(format!(
                                            "Edición masiva aplicada a {} concepto(s); {skipped} omitido(s). Ctrl+Z para deshacer.",
                                            edit.changed
                                        ));
                                    return true;
                                }
                            }
                            None => d.message = Some(format!("Ningún concepto cambia ({skipped} omitido(s)).")),
                        }
                    }
                }
            }
        }
    }
    false
}

fn find_fields(d: &FindDraft) -> Vec<NodeField> {
    TEXT_FIELDS.iter().zip(d.fields).filter(|(_, on)| *on).map(|(f, _)| *f).collect()
}

fn options(d: &FindDraft) -> MatchOptions {
    MatchOptions { exact_case: d.exact_case, whole_word: d.whole_word }
}

fn find(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.sheet.find.take() else { return };
    let pal = app.palette;
    let mut open = true;
    let (mut search, mut next, mut replace_one, mut replace_all) = (false, false, false, false);
    egui::Window::new("Buscar y reemplazar").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
        egui::Grid::new("find").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Buscar");
            let r = ui.add(egui::TextEdit::singleline(&mut d.needle).desired_width(280.0));
            if r.changed() {
                d.hits.clear();
            }
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                search = true;
            }
            ui.end_row();
            ui.label("Reemplazar con");
            ui.add(egui::TextEdit::singleline(&mut d.replacement).desired_width(280.0));
            ui.end_row();
            ui.label("En");
            ui.horizontal(|ui| {
                for (f, on) in TEXT_FIELDS.iter().zip(d.fields.iter_mut()) {
                    if ui.checkbox(on, f.label()).changed() {
                        d.hits.clear();
                    }
                }
            });
            ui.end_row();
            ui.label("Opciones");
            ui.horizontal(|ui| {
                let a = ui.checkbox(&mut d.exact_case, "Distinguir mayúsculas y acentos").changed();
                let b = ui.checkbox(&mut d.whole_word, "Palabra completa").changed();
                let c = ui.checkbox(&mut d.selection_only, "Solo en la selección").changed();
                if a || b || c {
                    d.hits.clear();
                }
            });
            ui.end_row();
        });
        let total: usize = d.hits.iter().map(|h| h.count).sum();
        if !d.hits.is_empty() {
            ui.label(format!(
                "{} coincidencia(s) en {} campo(s); actual {} de {}.",
                total,
                d.hits.len(),
                d.current + 1,
                d.hits.len()
            ));
        }
        if let Some(m) = &d.message {
            ui.colored_label(pal.text_muted, m);
        }
        ui.horizontal(|ui| {
            if ui.button("Buscar").clicked() {
                search = true;
            }
            if ui.add_enabled(!d.hits.is_empty(), egui::Button::new("Siguiente")).clicked() {
                next = true;
            }
            if ui.add_enabled(!d.hits.is_empty(), egui::Button::new("Reemplazar")).clicked() {
                replace_one = true;
            }
            if ui.button("Reemplazar todo").clicked() {
                replace_all = true;
            }
        });
    });
    if let Some(s) = app.session.as_ref() {
        let sel = scope(app, d.selection_only);
        let refresh = |d: &mut FindDraft, b: &neodapus_domain::Budget| {
            d.hits = edit_ops::find(b, &sel, &d.needle, &find_fields(d), options(d));
            d.current = d.current.min(d.hits.len().saturating_sub(1));
        };
        if search || (replace_all && d.hits.is_empty()) {
            d.current = 0;
            refresh(&mut d, &s.doc().budget);
            d.message = if d.hits.is_empty() { Some("No hay coincidencias.".into()) } else { None };
            if let Some(h) = d.hits.first() {
                app.queue.push(crate::actions::Action::SelectNode(h.id));
            }
        } else if next && !d.hits.is_empty() {
            d.current = (d.current + 1) % d.hits.len();
            app.queue.push(crate::actions::Action::SelectNode(d.hits[d.current].id));
        }
        if (replace_one || replace_all) && !d.hits.is_empty() {
            let s = app.session.as_ref().expect("verificado");
            let hits: Vec<Found> = if replace_all { d.hits.clone() } else { vec![d.hits[d.current]] };
            match edit_ops::replace(&s.doc().budget, &hits, &d.needle, &d.replacement, options(&d)) {
                Ok((Some(cmd), n)) => {
                    if app.execute(cmd).is_some() {
                        d.message = Some(format!("{n} reemplazo(s). Ctrl+Z para deshacer."));
                        app.log.success(format!("Reemplazar «{}»: {n} cambio(s).", d.needle));
                    }
                }
                Ok((None, _)) => d.message = Some("Nada que reemplazar.".into()),
                Err(e) => d.message = Some(e.to_string()),
            }
            if let Some(s) = app.session.as_ref() {
                refresh(&mut d, &s.doc().budget);
            }
        }
    }
    if open {
        app.dialogs.sheet.find = Some(d);
    }
}

fn renumber(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.sheet.renumber.take() else { return };
    let pal = app.palette;
    let mut open = true;
    let mut apply = false;
    let mut close = false;
    egui::Window::new("Numerar claves").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
        egui::Grid::new("renum").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Prefijo");
            ui.add(egui::TextEdit::singleline(&mut d.scheme.prefix).desired_width(80.0));
            ui.end_row();
            ui.label("Separador");
            ui.add(egui::TextEdit::singleline(&mut d.scheme.separator).desired_width(40.0));
            ui.end_row();
            ui.label("Dígitos por nivel");
            ui.add(egui::TextEdit::singleline(&mut d.digits).desired_width(120.0).hint_text("2, 2, 3"));
            ui.end_row();
            ui.label("Número inicial");
            ui.add(egui::DragValue::new(&mut d.scheme.start).range(0..=999_999));
            ui.end_row();
        });
        ui.checkbox(&mut d.scheme.hierarchical, "Incluir la clave del agrupador (01.02.003)");
        ui.checkbox(&mut d.scheme.include_concepts, "Numerar también los conceptos");
        ui.add_enabled(
            d.scheme.include_concepts,
            egui::Checkbox::new(&mut d.scheme.separate_counters, "Contadores separados para agrupadores y conceptos"),
        );
        ui.checkbox(&mut d.selection_only, "Solo dentro de los agrupadores seleccionados");
        ui.label(
            RichText::new("Las claves anteriores se reemplazan; Ctrl+Z deshace toda la numeración.")
                .small()
                .color(pal.text_muted),
        );
        if let Some(m) = &d.message {
            ui.colored_label(pal.warn, m);
        }
        ui.horizontal(|ui| {
            if ui.button("Numerar").clicked() {
                apply = true;
            }
            if ui.button("Cerrar").clicked() {
                close = true;
            }
        });
    });
    if apply && apply_renumber(app, &mut d) {
        return;
    }
    if open && !close {
        app.dialogs.sheet.renumber = Some(d);
    }
}

/// Aplica la numeración del diálogo. Devuelve `true` si se aplicó.
pub fn apply_renumber(app: &mut NeoApp, d: &mut RenumberDraft) -> bool {
    let Some(s) = app.session.as_ref() else { return false };
    let digits: Result<Vec<usize>, _> =
        d.digits.split([',', ' ']).filter(|t| !t.trim().is_empty()).map(|t| t.trim().parse::<usize>()).collect();
    match digits {
        Err(_) => d.message = Some("Escriba los dígitos como números separados por comas (2, 2, 3).".into()),
        Ok(digits) => {
            d.scheme.digits = digits;
            let sel = scope(app, d.selection_only);
            if d.selection_only && sel.is_empty() {
                d.message = Some("Seleccione los agrupadores a numerar.".into());
            } else {
                match edit_ops::renumber(&s.doc().budget, &sel, &d.scheme) {
                    Err(e) => d.message = Some(e.to_string()),
                    Ok(None) => d.message = Some("Las claves ya están numeradas así.".into()),
                    Ok(Some(cmd)) => {
                        let label = cmd.label();
                        if app.execute(cmd).is_some() {
                            app.log.success(format!("{label}. Ctrl+Z para deshacer."));
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

fn group(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.sheet.group.take() else { return };
    let mut keep = true;
    let mut accept = false;
    egui::Modal::new(egui::Id::unique("group_dlg")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.heading("Agrupar selección");
        ui.label("Los renglones seleccionados quedan dentro de un agrupador nuevo, en el lugar del primero.");
        let r = ui.add(egui::TextEdit::singleline(&mut d.description).hint_text("Descripción del agrupador"));
        if ui.memory(|m| m.focused().is_none()) {
            r.request_focus();
        }
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            accept = true;
        }
        ui.horizontal(|ui| {
            let r = ui.button("Agrupar");
            crate::script::mark(ui.ctx(), "agrupar.aceptar", r.rect);
            if r.clicked() {
                accept = true;
            }
            if ui.button("Cancelar").clicked() {
                keep = false;
            }
        });
    });
    if accept && let Some(s) = app.session.as_ref() {
        match edit_ops::group_selection(&s.doc().budget, &app.views.budget.selection, &d.description) {
            Ok(cmd) => {
                if app.execute(cmd).is_some() {
                    app.log.success("Selección agrupada. Ctrl+Z para deshacer.");
                }
            }
            Err(e) => app.log.warn(format!("No se pudo agrupar: {e}")),
        }
        keep = false;
    }
    if keep {
        app.dialogs.sheet.group = Some(d);
    }
}

fn filter(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.sheet.filter.take() else { return };
    let Some(sheet) = app.session.as_ref().map(|s| s.doc().sheet.clone()) else { return };
    let pal = app.palette;
    let mut open = true;
    let mut apply = false;
    let mut close = false;
    egui::Window::new("Filtrar por columna").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
        egui::Grid::new("filter").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Columna");
            egui::ComboBox::from_id_salt("filter_col").selected_text(column_label(&sheet, d.column)).show_ui(
                ui,
                |ui| {
                    for c in &sheet.columns {
                        ui.selectable_value(&mut d.column, c.key, column_label(&sheet, c.key));
                    }
                },
            );
            ui.end_row();
            ui.label("Condición");
            egui::ComboBox::from_id_salt("filter_op").selected_text(d.op.sheet_label()).show_ui(ui, |ui| {
                for op in FilterOp::ALL {
                    ui.selectable_value(&mut d.op, op, op.sheet_label());
                }
            });
            ui.end_row();
            if d.op.needs_value() {
                ui.label("Valor");
                let r = ui.add(egui::TextEdit::singleline(&mut d.value).desired_width(200.0));
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    apply = true;
                }
                ui.end_row();
            }
        });
        ui.label(
            RichText::new(
                "Los filtros se suman: un renglón se ve si cumple todos. Los agrupadores aparecen como contexto.",
            )
            .small()
            .color(pal.text_muted),
        );
        if let Some(e) = &d.error {
            ui.colored_label(pal.error, e);
        }
        ui.horizontal(|ui| {
            if ui.button("Agregar filtro").clicked() {
                apply = true;
            }
            if ui.button("Cerrar").clicked() {
                close = true;
            }
        });
    });
    if apply {
        let f = ColumnFilter { column: d.column, op: d.op, value: d.value.clone() };
        match f.check() {
            Ok(()) => {
                if !app.views.budget.column_filters.contains(&f) {
                    app.views.budget.column_filters.push(f);
                }
                return;
            }
            Err(e) => d.error = Some(e.to_string()),
        }
    }
    if open && !close {
        app.dialogs.sheet.filter = Some(d);
    }
}

fn paste(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut w) = app.dialogs.sheet.paste.take() else { return };
    let Some(sheet) = app.session.as_ref().map(|s| s.doc().sheet.clone()) else { return };
    let pal = app.palette;
    let mut open = true;
    let mut accept = false;
    let mut close = false;
    let rows = split_table(&w.text);
    let width = rows.iter().map(|(_, c)| c.len()).max().unwrap_or(0);
    w.mapping.columns.resize(width, PasteTarget::Ignore);
    let options = PasteTarget::options(&sheet);
    egui::Window::new("Pegar con asistente de columnas")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(760.0)
        .show(ctx, |ui| {
            ui.label("Indique qué es cada columna del texto copiado. Las columnas sin uso se ignoran.");
            ui.checkbox(&mut w.mapping.skip_header, "El primer renglón trae encabezados");
            egui::ScrollArea::both().max_height(300.0).show(ui, |ui| {
                egui::Grid::new("paste_map").striped(true).spacing([8.0, 3.0]).show(ui, |ui| {
                    for (i, target) in w.mapping.columns.iter_mut().enumerate() {
                        egui::ComboBox::from_id_salt(("paste_col", i))
                            .width(120.0)
                            .selected_text(target.label(&sheet))
                            .show_ui(ui, |ui| {
                                for o in &options {
                                    ui.selectable_value(target, *o, o.label(&sheet));
                                }
                            });
                    }
                    ui.end_row();
                    for (k, (_, cells)) in rows.iter().take(8).enumerate() {
                        for i in 0..width {
                            let t = cells.get(i).map(String::as_str).unwrap_or("");
                            let mut rt = RichText::new(t.chars().take(30).collect::<String>()).small();
                            if k == 0 && w.mapping.skip_header {
                                rt = rt.strikethrough().color(pal.text_muted);
                            }
                            ui.label(rt);
                        }
                        ui.end_row();
                    }
                });
            });
            let preview = parse_mapped(&w.text, &w.mapping, &sheet);
            ui.label(format!(
                "Se pegarían {} renglón(es); {} rechazado(s); {} ajuste(s) de nivel.",
                preview.nodes.len(),
                preview.rejected.len(),
                preview.notes.len()
            ));
            for (line, why) in preview.rejected.iter().take(4) {
                ui.colored_label(pal.warn, format!("Renglón {line}: {why}"));
            }
            ui.horizontal(|ui| {
                if ui.add_enabled(!preview.nodes.is_empty(), egui::Button::new("Pegar")).clicked() {
                    accept = true;
                }
                if ui.button("Cancelar").clicked() {
                    close = true;
                }
            });
        });
    if accept {
        let parsed = parse_mapped(&w.text, &w.mapping, &sheet);
        app.paste_parsed(parsed);
        return;
    }
    if open && !close {
        app.dialogs.sheet.paste = Some(w);
    }
}

fn version(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.sheet.version.take() else { return };
    let pal = app.palette;
    let mut keep = true;
    let mut accept = false;
    egui::Modal::new(egui::Id::unique("version_dlg")).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.heading("Guardar versión del presupuesto");
        ui.label("Se guarda una copia del presupuesto de trabajo tal como está, con su redondeo.");
        egui::Grid::new("ver").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Tipo");
            ui.horizontal(|ui| {
                for k in VersionKind::ALL {
                    ui.radio_value(&mut d.kind, k, k.label());
                }
            });
            ui.end_row();
            ui.label("Nombre");
            ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(300.0));
            ui.end_row();
            ui.label("Notas");
            ui.add(egui::TextEdit::multiline(&mut d.notes).desired_rows(2).desired_width(300.0));
            ui.end_row();
        });
        if let Some(e) = &d.error {
            ui.colored_label(pal.error, e);
        }
        ui.horizontal(|ui| {
            if ui.button("Guardar versión").clicked() {
                accept = true;
            }
            if ui.button("Cancelar").clicked() {
                keep = false;
            }
        });
    });
    if accept && let Some(s) = app.session.as_ref() {
        let now = chrono::Local::now().naive_local();
        match neodapus_app::versions::snapshot(s.doc(), d.kind, &d.name, &d.notes, now) {
            Ok(cmd) => {
                if app.execute(cmd).is_some() {
                    app.log.success(format!("Versión «{}» guardada. Recuerde guardar la obra.", d.name.trim()));
                    app.views.versions.selected =
                        app.session.as_ref().and_then(|s| s.doc().versions.all().last().map(|v| v.id));
                    keep = false;
                }
            }
            Err(e) => d.error = Some(e.to_string()),
        }
    }
    if keep {
        app.dialogs.sheet.version = Some(d);
    }
}
