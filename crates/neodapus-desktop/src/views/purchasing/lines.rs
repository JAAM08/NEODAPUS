//! Captura de los renglones de una cotización, todos en una cuadrícula y con el teclado:
//! Tab pasa al dato siguiente, Intro al precio del renglón de abajo y Ctrl+Intro acepta.
//! Bajo la cuadrícula se dice cómo se entendió el renglón en que se está.

use egui::{Align, Layout, RichText};
use egui_extras::{Column, TableBuilder};
use neodapus_app::Command;
use neodapus_app::quotes::{LineField, LineForm, LineState, exact_money, line_state};
use neodapus_domain::{ResourceId, TaxMode, quotable};

use super::quotes::{code_of, small_rate};
use super::{Dialog, Footer, cell, count, footer, header, note};
use crate::app::NeoApp;
use crate::dialogs::resource::{capitalized, enter_pressed};
use crate::dialogs::resource_search::ResourceSearchDraft;
use crate::script::mark;

#[derive(Clone, Debug)]
struct Row {
    form: LineForm,
    /// Como estaba al abrir.
    start: LineForm,
    /// Distinto en cada renglón: sus cuadros de texto no se confunden al quitar uno.
    key: u64,
}

#[derive(Clone, Debug)]
pub struct LinesDialog {
    pub quote: u64,
    rows: Vec<Row>,
    /// Renglón en que se escribe.
    active: usize,
    /// Llevar el cursor al precio de ese renglón.
    focus: Option<usize>,
    /// Llevar el cursor a «Agregar recursos…», cuando no hay renglones.
    focus_add: bool,
    /// Lo que no se pudo agregar.
    refused: Vec<String>,
    pub discarding: bool,
    attempted: bool,
    error: Option<String>,
    serial: u64,
    next_key: u64,
}

impl LinesDialog {
    pub fn is_touched(&self) -> bool {
        self.rows.iter().any(|r| r.form.id == 0 || r.form != r.start)
    }

    fn push(&mut self, form: LineForm) {
        self.rows.push(Row { start: form.clone(), form, key: self.next_key });
        self.next_key += 1;
    }
}

/// Abre la captura con los renglones que se pueden cambiar. `new` si la cotización se
/// acaba de capturar.
pub fn open(app: &mut NeoApp, quote: u64, new: bool) {
    let serial = app.views.purchasing.next_serial();
    let Some(c) = app.session.as_ref().map(|s| &s.doc().catalog) else { return };
    let mut d = LinesDialog {
        quote,
        rows: Vec::new(),
        active: 0,
        focus: None,
        focus_add: false,
        refused: Vec::new(),
        discarding: false,
        attempted: false,
        error: None,
        serial,
        next_key: 0,
    };
    let applied = c.applied_lines();
    for l in c.lines_of(quote).into_iter().filter(|l| !applied.contains(&l.id)) {
        d.push(LineForm::for_edit(l));
    }
    d.focus = (!d.rows.is_empty()).then_some(0);
    d.focus_add = d.rows.is_empty();
    let empty = d.rows.is_empty();
    app.views.purchasing.dialog = Some(Dialog::Lines(Box::new(d)));
    // Recién capturada y vacía, lo que sigue es buscar sus recursos.
    if new && empty {
        app.dialogs.search = Some(ResourceSearchDraft::for_quote());
    }
}

/// Recursos elegidos en el buscador: un renglón para cada uno que se pueda cotizar.
pub fn add(app: &mut NeoApp, ids: &[ResourceId]) {
    let Some(c) = app.session.as_ref().map(|s| &s.doc().catalog) else { return };
    let Some(Dialog::Lines(d)) = &mut app.views.purchasing.dialog else { return };
    let Some(q) = c.quotes.get(d.quote) else { return };
    let first = d.rows.len();
    let mut refused = Vec::new();
    for r in ids.iter().filter_map(|id| c.resources.get(*id)) {
        match quotable(r) {
            Err(_) => refused.push(r.code.clone()),
            Ok(()) => d.push(LineForm::for_new(r, q)),
        }
    }
    d.refused = refused;
    d.discarding = false;
    if d.rows.len() > first {
        (d.active, d.focus) = (first, Some(first));
    }
}

const ROW: f32 = 27.0;

pub fn dialog(app: &mut NeoApp, ctx: &egui::Context, mut d: Box<LinesDialog>) -> Option<Dialog> {
    let pal = app.palette;
    let doc = app.session.as_ref()?.doc();
    let c = &doc.catalog;
    let rounding = doc.info.rounding.strategy;
    let q = c.quotes.get(d.quote)?;
    let read: Vec<_> = d.rows.iter().map(|r| r.form.read(c, rounding)).collect();
    let applied = c.applied_lines();
    let fixed = c.lines_of(d.quote).iter().filter(|l| applied.contains(&l.id)).count();
    let screen = ctx.content_rect();
    let width = 1120.0_f32.min(screen.width() - 40.0);
    let (mut answer, mut search, mut drop_row) = (None, false, None);
    let mut focused = None;
    egui::Modal::new(egui::Id::unique("renglones")).show(ctx, |ui| {
        ui.set_width(width);
        ui.horizontal(|ui| {
            ui.heading(format!("Renglones de {}", c.quote_label(q)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = ui.button("Agregar recursos…");
                mark(ui.ctx(), "renglones.agregar", r.rect);
                if std::mem::take(&mut d.focus_add) {
                    r.request_focus();
                }
                search = r.on_hover_text("Buscarlos en los catálogos de la obra").clicked();
            });
        });
        if fixed > 0 {
            let has = if fixed == 1 { "ya se aplicó y no cambia" } else { "ya se aplicaron y no cambian" };
            let text = format!(
                "{} {has}; para otro precio, capture una cotización nueva.",
                count(fixed, "renglón", "renglones")
            );
            ui.label(RichText::new(text).small().color(pal.text_muted));
        }
        if !d.refused.is_empty() {
            let text = format!(
                "No se agregaron, porque están inactivos, homologados o son porcentuales: {}.",
                d.refused.join(", ")
            );
            ui.label(RichText::new(text).small().color(pal.warn));
        }
        ui.add_space(4.0);
        let height = 330.0_f32.min(screen.height() - 290.0).max(120.0);
        if d.rows.is_empty() {
            ui.allocate_ui(egui::vec2(width, 90.0), |ui| {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    let text = "No hay renglones que capturar. Agregue los recursos que cotizó el proveedor.";
                    ui.label(RichText::new(text).color(pal.text_muted));
                });
            });
        } else {
            let code = code_of(doc, q.currency);
            let to = d.focus;
            ui.push_id(d.serial, |ui| {
                let mut t = TableBuilder::new(ui)
                    .id_salt("cuadricula_renglones")
                    .striped(true)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .auto_shrink([false, true])
                    .min_scrolled_height(height)
                    .max_scroll_height(height)
                    .column(Column::exact(88.0).clip(true))
                    .column(Column::remainder().at_least(120.0).clip(true))
                    .column(Column::exact(104.0))
                    .column(Column::exact(72.0))
                    .column(Column::exact(178.0).clip(true))
                    .column(Column::exact(94.0))
                    .column(Column::exact(58.0))
                    .column(Column::exact(130.0).clip(true))
                    .column(Column::exact(130.0))
                    .column(Column::exact(26.0));
                if let Some(i) = to {
                    t = t.scroll_to_row(i, None);
                }
                t.header(20.0, |mut h| {
                    let price = format!("Precio {code}");
                    let titles = [
                        "Clave",
                        "Descripción",
                        &price,
                        "Por",
                        "Equivalencia",
                        "IVA",
                        "Tasa %",
                        "Sin IVA, por unidad",
                        "Según el proveedor",
                        "",
                    ];
                    header(&mut h, &pal, &titles);
                })
                .body(|body| {
                    body.rows(ROW, d.rows.len(), |mut row| {
                        let i = row.index();
                        let x = &mut d.rows[i];
                        let id = x.key;
                        let f = &mut x.form;
                        let Some(r) = c.resources.get(f.resource) else { return };
                        // En uno nuevo no se reclama lo que falta hasta intentar aceptar.
                        let claim = d.attempted || f.id != 0;
                        let bad = |field: LineField, empty: bool| {
                            (claim || !empty) && read[i].as_ref().is_err_and(|e| e.iter().any(|(at, _)| *at == field))
                        };
                        let edit = |ui: &mut egui::Ui, key: &str, text: &mut String, wrong: bool, hint: &str| {
                            let mut e = egui::TextEdit::singleline(text)
                                .id(egui::Id::unique(("renglon", d.serial, id, key.to_string())))
                                .desired_width(ui.available_width() - 8.0)
                                .hint_text(hint);
                            if wrong {
                                e = e.text_color(pal.error);
                            }
                            let resp = ui.add(e);
                            mark(ui.ctx(), format!("renglones.{key}.{i}"), resp.rect);
                            resp
                        };
                        let mut here = false;
                        row.col(|ui| cell(ui, &r.code, pal.text));
                        row.col(|ui| cell(ui, &r.description, pal.text));
                        row.col(|ui| {
                            let wrong = bad(LineField::Price, f.price.trim().is_empty());
                            let resp = edit(ui, "precio", &mut f.price, wrong, "");
                            if to == Some(i) {
                                resp.request_focus();
                            }
                            here |= resp.has_focus() || resp.gained_focus();
                        });
                        row.col(|ui| {
                            let wrong = bad(LineField::Unit, f.unit.trim().is_empty());
                            here |= edit(ui, "unidad", &mut f.unit, wrong, "").has_focus();
                        });
                        row.col(|ui| {
                            if f.same_unit(c) {
                                cell(ui, "La misma unidad", pal.text_muted);
                                return;
                            }
                            ui.spacing_mut().item_spacing.x = 4.0;
                            let unit = f.unit.trim();
                            let left = if unit.is_empty() { "trae".to_string() } else { format!("1 {unit} trae") };
                            ui.add(egui::Label::new(left).truncate());
                            let wrong = bad(LineField::Factor, f.factor.trim().is_empty());
                            ui.scope(|ui| {
                                ui.set_max_width(58.0);
                                here |= edit(ui, "equivalencia", &mut f.factor, wrong, "").has_focus();
                            });
                            ui.add(egui::Label::new(&r.unit).truncate());
                        });
                        row.col(|ui| {
                            let before = f.tax;
                            let shown = if f.tax == Some(TaxMode::Included) { "Incluido" } else { "Sin IVA" };
                            let resp = egui::ComboBox::from_id_salt(("iva", id))
                                .selected_text(shown)
                                .width(82.0)
                                .show_ui(ui, |ui| {
                                    let r = ui.selectable_value(&mut f.tax, Some(TaxMode::Without), "Sin IVA");
                                    mark(ui.ctx(), format!("renglones.iva.{i}.sin"), r.rect);
                                    let mut chosen = r.clicked();
                                    let r = ui.selectable_value(&mut f.tax, Some(TaxMode::Included), "Incluido");
                                    mark(ui.ctx(), format!("renglones.iva.{i}.con"), r.rect);
                                    chosen |= r.clicked();
                                    super::close_after(ui, chosen)
                                });
                            if resp.inner == Some(true) {
                                resp.response.request_focus();
                            }
                            mark(ui.ctx(), format!("renglones.iva.{i}"), resp.response.rect);
                            here |= resp.response.has_focus() || before != f.tax;
                        });
                        row.col(|ui| {
                            if f.tax != Some(TaxMode::Included) {
                                cell(ui, "—", pal.text_muted);
                                return;
                            }
                            let resp = edit(ui, "tasa", &mut f.rate, bad(LineField::Rate, false), "");
                            if resp.changed() {
                                f.small_rate_ok = false;
                            }
                            here |= resp.has_focus();
                        });
                        row.col(|ui| {
                            let (text, color) = match &read[i] {
                                Ok(l) => match line_state(l) {
                                    LineState::Ready(p) => {
                                        (format!("{} / {}", exact_money(p, rounding), r.unit), pal.text)
                                    }
                                    _ => ("Falta la tasa".to_string(), pal.warn),
                                },
                                Err(_) if f.price.trim().is_empty() && !claim => (String::new(), pal.text_muted),
                                Err(_) => ("Revise los datos".into(), pal.error),
                            };
                            cell(ui, text, color);
                        });
                        row.col(|ui| {
                            let wrong = bad(LineField::Description, false);
                            here |= edit(ui, "descripcion", &mut f.description, wrong, "").has_focus();
                        });
                        row.col(|ui| {
                            // Uno que ya está guardado se quita en la vista, donde se confirma.
                            if f.id == 0 {
                                let r = crate::widgets::tool_button(
                                    ui,
                                    &pal,
                                    crate::icons::Icon::Close,
                                    true,
                                    "No agregarlo",
                                );
                                mark(ui.ctx(), format!("renglones.quitar.{i}"), r.rect);
                                if r.clicked() {
                                    drop_row = Some(i);
                                }
                            }
                        });
                        if here {
                            focused = Some(i);
                        }
                    });
                });
            });
            // El cursor llega cuando el renglón ya se dibujó.
            if to.is_some() {
                d.focus = None;
            }
            if let Some(i) = focused {
                d.active = i;
            }
            detail(ui, &mut d, &read, c, rounding, &pal);
        }
        if let Some(e) = &d.error {
            ui.colored_label(pal.error, e);
        }
        let wrong = read.iter().filter(|r| r.is_err()).count();
        let blocked = match (d.rows.is_empty(), wrong) {
            (true, _) => Some("Agregue al menos un recurso.".to_string()),
            (_, n) if n > 0 && d.attempted => Some(format!("Falta corregir {}.", count(n, "renglón", "renglones"))),
            _ => None,
        };
        let f = Footer {
            key: "renglones",
            accept: "Aceptar",
            blocked: blocked.as_deref(),
            touched: d.is_touched(),
            enter: false,
        };
        answer = footer(ui, &pal, f, &mut d.discarding);
        // Intro baja al precio del renglón siguiente; en el último se queda ahí.
        let plain = ui.input(|i| enter_pressed(&i.events)).is_some_and(|m| m.is_none());
        if plain && !d.discarding && answer.is_none() && ctx.memory(|m| m.focused().is_none()) && !d.rows.is_empty() {
            d.focus = Some((d.active + 1).min(d.rows.len() - 1));
        }
    });
    if let Some(i) = drop_row {
        d.rows.remove(i);
        d.active = d.active.min(d.rows.len().saturating_sub(1));
        d.focus_add = d.rows.is_empty();
    }
    if search {
        app.dialogs.search = Some(ResourceSearchDraft::for_quote());
        return Some(Dialog::Lines(d));
    }
    match answer {
        Some(false) => return None,
        Some(true) => {}
        None => return Some(Dialog::Lines(d)),
    }
    d.attempted = true;
    d.error = None;
    if let Some(i) = read.iter().position(|r| r.is_err()) {
        (d.active, d.focus) = (i, Some(i));
        return Some(Dialog::Lines(d));
    }
    // Solo lo que cambió.
    let changed = d.rows.iter().zip(read).filter(|(r, _)| r.form.id == 0 || r.form != r.start);
    let lines: Vec<_> = changed.filter_map(|(_, l)| l.ok()).collect();
    if lines.is_empty() {
        return None;
    }
    let n = lines.len();
    match app.try_execute(Command::PutQuoteLines { quote: d.quote, lines }) {
        Ok(_) => {
            let what = count(n, "renglón guardado", "renglones guardados");
            app.log.success(format!("{what} en la cotización. Ctrl+Z para deshacer."));
            app.views.purchasing.quotes.select(Some(d.quote));
            None
        }
        Err(e) => {
            d.error = Some(capitalized(&e.to_string()));
            Some(Dialog::Lines(d))
        }
    }
}

/// Cómo se entendió el renglón en que se está, o qué le falta.
fn detail(
    ui: &mut egui::Ui,
    d: &mut LinesDialog,
    read: &[Result<neodapus_domain::QuoteLine, Vec<(LineField, String)>>],
    c: &neodapus_domain::Catalog,
    rounding: neodapus_domain::RoundingStrategy,
    pal: &crate::theme::Palette,
) {
    let i = d.active.min(d.rows.len() - 1);
    let Some(q) = c.quotes.get(d.quote) else { return };
    let row = &mut d.rows[i];
    let code = c.resources.get(row.form.resource).map(|r| r.code.clone()).unwrap_or_default();
    let area = ui.available_width();
    ui.allocate_ui(egui::vec2(area, 58.0), |ui| {
        ui.set_min_height(58.0);
        ui.add_space(4.0);
        ui.label(RichText::new(code).small().strong().color(pal.text_muted));
        match &read[i] {
            Ok(_) => {
                let r = ui.label(
                    RichText::new(row.form.summary(c, q.currency, rounding).unwrap_or_default()).color(pal.text),
                );
                mark(ui.ctx(), "renglones.resumen", r.rect);
            }
            Err(list) => {
                for (field, why) in list.iter().take(2) {
                    let missing = *field == LineField::Price && row.form.price.trim().is_empty();
                    let color = if missing && !d.attempted { pal.text_muted } else { pal.error };
                    note(ui, color, why);
                }
            }
        }
        if row.form.tax == Some(TaxMode::Included) {
            small_rate(ui, "renglones.tasa_chica", &row.form.rate, &mut row.form.small_rate_ok);
        }
    });
}
