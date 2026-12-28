//! Cotizaciones de la obra: los encabezados arriba y los renglones de la elegida abajo
//! (RN‑36 a RN‑42; diseño §7.8).

use std::collections::{BTreeMap, BTreeSet};

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::quotes::{
    LineState, QuoteForm, QuoteStatus, copied_lines, exact_money, is_small_rate, line_change, outdated_lines,
    quote_status, state_in, still_priced_by, supplier_inactive, tax_label,
};
use neodapus_app::{Command, ProjectDocument, ViewId};
use neodapus_domain::{AttachmentOwner, CostPart, Quantity, Quote, QuoteLine, TaxMode, norm_v1, same_unit};

use super::comparison::change_text;
use super::{Ask, Dialog, Footer, about, arrows, cell, count, footer, header, note, number, others};
use crate::actions::Action;
use crate::app::NeoApp;
use crate::dialogs::resource::{buttons, capitalized, modal, today};
use crate::icons::Icon;
use crate::script::mark;
use crate::views::documents::button_text;
use crate::widgets::small_ribbon_button;

#[derive(Clone, Debug, Default)]
pub struct QuotesState {
    /// Solo las de este proveedor.
    pub supplier: Option<u64>,
    pub text: String,
    pub voided: bool,
    pub selected: Option<u64>,
    /// Renglones marcados de la elegida.
    pub lines: BTreeSet<u64>,
    scroll: bool,
}

impl QuotesState {
    /// Deja a la vista solo las de un proveedor.
    pub fn show_only(&mut self, supplier: Option<u64>) {
        *self = Self { supplier, ..Self::default() };
    }

    pub fn select(&mut self, id: Option<u64>) {
        if self.selected != id {
            self.selected = id;
            self.lines.clear();
        }
        self.scroll = true;
    }
}

/// Captura del encabezado.
#[derive(Clone, Debug)]
pub struct QuoteDialog {
    pub form: QuoteForm,
    start: QuoteForm,
    /// Renglones que se copian de otra.
    lines: Vec<QuoteLine>,
    /// De qué se copia y qué recursos se quedaron fuera.
    copied: Option<(String, Vec<String>)>,
    /// Aceptó que los importes se lean en la otra moneda.
    keep_amounts: bool,
    pub discarding: bool,
    pub attempted: bool,
    focus: bool,
    error: Option<String>,
    serial: u64,
}

impl QuoteDialog {
    pub fn is_touched(&self) -> bool {
        self.form.is_touched(&self.start) || (self.form.id().is_none() && !self.lines.is_empty())
    }
}

fn open(app: &mut NeoApp, form: QuoteForm, lines: Vec<QuoteLine>, copied: Option<(String, Vec<String>)>) {
    let serial = app.views.purchasing.next_serial();
    app.views.purchasing.dialog = Some(Dialog::Quote(Box::new(QuoteDialog {
        start: form.clone(),
        form,
        lines,
        copied,
        keep_amounts: false,
        discarding: false,
        attempted: false,
        focus: true,
        error: None,
        serial,
    })));
}

pub fn run(app: &mut NeoApp, ask: Ask) {
    app.open_view(ViewId::Quotes);
    let Some(session) = app.session.as_ref() else { return };
    let catalog = &session.doc().catalog;
    let st = &app.views.purchasing.quotes;
    if ask == Ask::AddQuote {
        let form = QuoteForm::for_new(catalog, st.supplier, today());
        open(app, form, Vec::new(), None);
        return;
    }
    let Some(q) = st.selected.and_then(|id| catalog.quotes.get(id)) else {
        app.log.info("Seleccione una cotización.");
        return;
    };
    let id = q.id;
    match ask {
        Ask::EditQuote => {
            let form = QuoteForm::for_edit(q);
            open(app, form, Vec::new(), None);
        }
        Ask::CopyQuote => {
            let (lines, out) = copied_lines(catalog, id);
            let (form, from) = (QuoteForm::for_copy(catalog, q), catalog.quote_label(q));
            open(app, form, lines, Some((from, out)));
        }
        Ask::QuoteDocuments => app.dialogs.documents.window = Some(AttachmentOwner::Quote(id)),
        Ask::EditLines if q.voided => app.log.warn("Una cotización anulada ya no cambia sus renglones."),
        Ask::EditLines => super::lines::open(app, id, false),
        Ask::VoidQuote if q.voided => app.log.info("Esa cotización ya está anulada."),
        Ask::VoidQuote | Ask::RemoveQuote => {
            let void = ask == Ask::VoidQuote;
            app.views.purchasing.dialog = Some(Dialog::EndQuote { id, void, error: None });
        }
        Ask::RemoveLines => {
            let ids: Vec<u64> = st.lines.iter().copied().collect();
            if ids.is_empty() {
                app.log.info("Marque los renglones que quiere quitar.");
            } else {
                app.views.purchasing.dialog = Some(Dialog::RemoveLines { quote: id, ids, error: None });
            }
        }
        Ask::ApplyQuote => {
            let marked = &st.lines;
            // Sin marcar ninguno, todos los que tienen precio; de los demás se avisa.
            let mut out = 0;
            let outdated = outdated_lines(catalog);
            let mut lines = Vec::new();
            for l in catalog.lines_of(id) {
                match state_in(l, &outdated) {
                    _ if marked.contains(&l.id) => lines.push(l.id),
                    LineState::Ready(_) if marked.is_empty() => lines.push(l.id),
                    _ => out += usize::from(marked.is_empty()),
                }
            }
            if out > 0 {
                let what = count(out, "renglón queda", "renglones quedan");
                app.log.warn(format!("{what} fuera porque su precio no se puede usar: vea su situación."));
            }
            super::apply::open(app, lines);
        }
        _ => {}
    }
}

/// Una cotización en la lista.
struct Row<'a> {
    quote: &'a Quote,
    supplier: String,
    lines: usize,
    applied: usize,
}

/// Las que cumplen los filtros; `voided`, si también cuentan las anuladas.
fn matching<'a>(doc: &'a ProjectDocument, st: &QuotesState, voided: bool) -> Vec<Row<'a>> {
    let c = &doc.catalog;
    let applied = c.applied_lines();
    let mut n: BTreeMap<u64, (usize, usize)> = BTreeMap::new();
    for l in c.quote_lines.all() {
        let x = n.entry(l.quote).or_default();
        x.0 += 1;
        x.1 += usize::from(applied.contains(&l.id));
    }
    let words: Vec<String> = norm_v1(&st.text).split_whitespace().map(str::to_string).collect();
    let mut out: Vec<Row> = c
        .quotes
        .all()
        .iter()
        .filter(|q| (voided || !q.voided) && st.supplier.is_none_or(|s| s == q.supplier))
        .map(|quote| {
            let supplier = c.suppliers.get(quote.supplier).map(|s| s.name.clone()).unwrap_or_default();
            let (lines, applied) = n.get(&quote.id).copied().unwrap_or_default();
            Row { quote, supplier, lines, applied }
        })
        .filter(|r| {
            let hay = norm_v1(&format!("{} {} {}", r.supplier, r.quote.folio, r.quote.notes));
            words.iter().all(|w| hay.contains(w))
        })
        .collect();
    out.sort_by(|a, b| b.quote.date.cmp(&a.quote.date).then(b.quote.id.cmp(&a.quote.id)));
    out
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc();
    let c = &doc.catalog;
    let st = &mut app.views.purchasing.quotes;
    if st.supplier.is_some_and(|id| c.suppliers.get(id).is_none()) {
        st.supplier = None;
    }
    let rows = matching(doc, st, st.voided);
    // Lo elegido siempre está a la vista: si un filtro lo esconde, deja de estarlo.
    if st.selected.is_some_and(|id| !rows.iter().any(|r| r.quote.id == id)) {
        st.selected = None;
        st.lines.clear();
    }
    let current = st.selected.and_then(|id| c.quotes.get(id));
    let mut ask = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
        let mut button = |ui: &mut egui::Ui, g: Icon, key: &str, text: &str, on: bool, tip: &str, a: Ask| {
            let r = small_ribbon_button(ui, &pal, g, text, on, tip);
            mark(ui.ctx(), format!("cotizaciones.{key}"), r.rect);
            if r.clicked() && on {
                ask = Some(a);
            }
        };
        let one = current.is_some();
        let live = current.is_some_and(|q| !q.voided);
        button(ui, Icon::AddRow, "agregar", "Agregar", true, "Capturar una cotización (Insert)", Ask::AddQuote);
        button(ui, Icon::Pencil, "modificar", "Encabezado", one, "Fecha, vigencia, folio… (Mayús+F2)", Ask::EditQuote);
        let tip = "Agregar o corregir los precios (F2)";
        button(ui, Icon::Table, "renglones", "Renglones…", live, tip, Ask::EditLines);
        let tip = "Una cotización nueva con los mismos renglones";
        button(ui, Icon::Copy, "copiar", "Copiar…", one, tip, Ask::CopyQuote);
        let tip = "Pasar al catálogo los renglones marcados, o todos";
        button(ui, Icon::Check, "aplicar", "Aplicar precios…", live, tip, Ask::ApplyQuote);
        let tip = "Comparar lo que cotizó cada proveedor para estos recursos";
        button(ui, Icon::Balance, "comparar", "Comparar", one, tip, Ask::Compare);
        let text = button_text(c, current.map(|q| AttachmentOwner::Quote(q.id)));
        let tip = "Los de la cotización, como el PDF que mandó el proveedor";
        button(ui, Icon::Paperclip, "documentos", &text, one, tip, Ask::QuoteDocuments);
        button(ui, Icon::Lock, "anular", "Anular…", live, "Queda a la vista, pero ya no cuenta", Ask::VoidQuote);
        button(ui, Icon::Delete, "eliminar", "Eliminar…", one, "Si no se ha aplicado (Supr)", Ask::RemoveQuote);
    });
    ui.horizontal_wrapped(|ui| {
        let shown = st.supplier.and_then(|id| c.suppliers.get(id)).map_or("Todos los proveedores", |s| &s.name);
        let r = egui::ComboBox::from_id_salt("filtro_proveedor").selected_text(shown).width(220.0).show_ui(ui, |ui| {
            let r = ui.selectable_value(&mut st.supplier, None, "Todos los proveedores");
            mark(ui.ctx(), "cotizaciones.proveedor.todos", r.rect);
            let mut all: Vec<_> = c.suppliers.all().iter().collect();
            all.sort_by(|a, b| neodapus_domain::text::natural_cmp(&a.name, &b.name));
            for s in all {
                let r = ui.selectable_value(&mut st.supplier, Some(s.id), &s.name);
                mark(ui.ctx(), format!("cotizaciones.proveedor.{}", s.name), r.rect);
            }
        });
        mark(ui.ctx(), "cotizaciones.proveedor", r.response.rect);
        let edit = egui::TextEdit::singleline(&mut st.text).hint_text("Proveedor, folio o notas").desired_width(200.0);
        let r = ui.add(edit);
        mark(ui.ctx(), "cotizaciones.texto", r.rect);
        let r = ui.checkbox(&mut st.voided, "Ver anuladas");
        mark(ui.ctx(), "cotizaciones.anuladas", r.rect);
        ui.label(RichText::new(count(rows.len(), "cotización", "cotizaciones")).small().color(pal.text_muted));
    });
    ui.add_space(2.0);
    if c.quotes.all().is_empty() {
        ui.add_space(12.0);
        let text = "La obra todavía no tiene cotizaciones. Capture la primera con «Agregar» o con Insert.";
        ui.label(RichText::new(text).color(pal.text_muted));
    } else if rows.is_empty() {
        ui.add_space(12.0);
        // Un proveedor puede tener solo anuladas: la lista de proveedores las cuenta (Q‑28).
        let voided = if st.voided { 0 } else { matching(doc, st, true).len() };
        let mut text = "Ninguna cotización cumple.".to_string();
        if voided > 0 {
            text += &format!(" Hay {}: marque «Ver anuladas».", count(voided, "anulada oculta", "anuladas ocultas"));
        }
        let r = ui.label(RichText::new(text).color(pal.text_muted));
        if voided > 0 {
            mark(ui.ctx(), "cotizaciones.hay_anuladas", r.rect);
        }
    }
    let at = st.selected.and_then(|id| rows.iter().position(|r| r.quote.id == id));
    let scroll = std::mem::take(&mut st.scroll).then_some(at).flatten();
    let (mut pick, mut open_it) = (None, false);
    let day = today();
    let height = ui.available_height();
    if !rows.is_empty() {
        ui.scope(|ui| {
            ui.style_mut().interaction.selectable_labels = false;
            let list_h = if current.is_some() { (height * 0.42).max(90.0) } else { height };
            let mut t = TableBuilder::new(ui)
                .id_salt("cotizaciones")
                .striped(true)
                .sense(Sense::click())
                .cell_layout(Layout::left_to_right(Align::Center))
                .auto_shrink([false, true])
                .min_scrolled_height(60.0)
                .max_scroll_height((list_h - 24.0).max(60.0))
                .column(Column::initial(82.0).clip(true).resizable(true))
                .column(Column::remainder().at_least(170.0).clip(true))
                .column(Column::initial(100.0).clip(true).resizable(true))
                .column(Column::initial(66.0).clip(true).resizable(true))
                .column(Column::initial(150.0).clip(true).resizable(true))
                .column(Column::initial(82.0).clip(true).resizable(true))
                .column(Column::initial(74.0).clip(true).resizable(true))
                .column(Column::initial(74.0).clip(true).resizable(true))
                .column(Column::exact(74.0).clip(true));
            if let Some(i) = scroll {
                t = t.scroll_to_row(i, None);
            }
            t.header(20.0, |mut h| {
                let titles = [
                    "Fecha",
                    "Proveedor",
                    "Folio",
                    "Moneda",
                    "IVA de sus precios",
                    "Vigencia",
                    "Renglones",
                    "Aplicados",
                    "Estado",
                ];
                header(&mut h, &pal, &titles);
            })
            .body(|body| {
                body.rows(22.0, rows.len(), |mut row| {
                    let x = &rows[row.index()];
                    let q = x.quote;
                    row.set_selected(st.selected == Some(q.id));
                    let status = quote_status(q, day);
                    let color = if q.voided { pal.text_muted } else { pal.text };
                    let until = q.valid_until.map_or("Sin vigencia".into(), |d| d.format("%d/%m/%Y").to_string());
                    let texts = [
                        q.date.format("%d/%m/%Y").to_string(),
                        super::supplier_label(c, q.supplier),
                        q.folio.clone(),
                        code_of(doc, q.currency),
                        capital(&tax_label(q.default_tax_mode, q.default_tax_rate)),
                        until,
                        x.lines.to_string(),
                        if x.applied > 0 { x.applied.to_string() } else { "—".into() },
                    ];
                    let mut at = egui::Rect::NOTHING;
                    for (i, t) in texts.into_iter().enumerate() {
                        let (rect, _) = row.col(|ui| cell(ui, t, color));
                        if i == 0 {
                            at = rect;
                        }
                    }
                    let state = match status {
                        QuoteStatus::Current => pal.ok,
                        QuoteStatus::Voided => pal.text_muted,
                        _ => pal.warn,
                    };
                    row.col(|ui| cell(ui, status.label(), state));
                    let r = row.response();
                    mark(&r.ctx, format!("cotizaciones.renglon.{}.{}", x.supplier, q.folio), at);
                    if r.clicked() || r.double_clicked() {
                        pick = Some(q.id);
                    }
                    open_it |= r.double_clicked();
                });
            });
        });
    }
    if let Some(q) = current {
        ui.separator();
        lines_table(ui, doc, q, &mut st.lines, &pal, &mut ask);
    }
    if let Some(i) = arrows(app, ui.ctx(), ViewId::Quotes, rows.len(), at) {
        pick = rows.get(i).map(|r| r.quote.id);
    }
    if pick.is_some() {
        app.views.purchasing.quotes.select(pick);
    }
    if open_it {
        ask = Some(Ask::EditLines);
    }
    if let Some(a) = ask {
        app.queue.push(Action::Purchasing(a));
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Código de la moneda de una cotización.
pub fn code_of(doc: &ProjectDocument, part: CostPart) -> String {
    let set = &doc.catalog.currencies;
    match part {
        CostPart::National => set.national.code.clone(),
        CostPart::Foreign => set.foreign.as_ref().map(|c| c.code.clone()).unwrap_or_default(),
    }
}

/// Los renglones de la cotización elegida.
fn lines_table(
    ui: &mut egui::Ui,
    doc: &ProjectDocument,
    q: &Quote,
    marked: &mut BTreeSet<u64>,
    pal: &crate::theme::Palette,
    ask: &mut Option<Ask>,
) {
    let c = &doc.catalog;
    let rounding = doc.info.rounding.strategy;
    let applied = c.applied_lines();
    let lines = c.lines_of(q.id);
    marked.retain(|id| lines.iter().any(|l| l.id == *id));
    ui.horizontal_wrapped(|ui| {
        let off = if supplier_inactive(c, q) { " · proveedor inactivo" } else { "" };
        ui.label(RichText::new(format!("Renglones de {}{off}", c.quote_label(q))).strong());
        ui.label(RichText::new(count(lines.len(), "renglón", "renglones")).small().color(pal.text_muted));
        if !marked.is_empty() {
            let r = ui.small_button(format!("Quitar {}…", count(marked.len(), "marcado", "marcados")));
            mark(ui.ctx(), "cotizaciones.quitar_renglones", r.rect);
            if r.clicked() {
                *ask = Some(Ask::RemoveLines);
            }
        }
        if !q.notes.trim().is_empty() {
            ui.add(egui::Label::new(RichText::new(&q.notes).small().color(pal.text_muted)).truncate());
        }
    });
    if lines.is_empty() {
        let text = "Todavía no tiene renglones. Agréguelos con «Renglones…» o con F2.";
        ui.label(RichText::new(text).color(pal.text_muted));
        return;
    }
    let code = code_of(doc, q.currency);
    let outdated = outdated_lines(c);
    ui.push_id("renglones", |ui| {
        TableBuilder::new(ui)
            .id_salt("renglones_de_cotizacion")
            .striped(true)
            .cell_layout(Layout::left_to_right(Align::Center))
            .auto_shrink([false, false])
            .min_scrolled_height(60.0)
            .column(Column::exact(24.0))
            .column(Column::initial(84.0).clip(true).resizable(true))
            .column(Column::remainder().at_least(110.0).clip(true))
            .column(Column::initial(96.0).clip(true).resizable(true))
            .column(Column::initial(56.0).clip(true).resizable(true))
            .column(Column::initial(104.0).clip(true).resizable(true))
            .column(Column::initial(118.0).clip(true).resizable(true))
            .column(Column::initial(90.0).clip(true).resizable(true))
            .column(Column::initial(124.0).clip(true).resizable(true))
            .column(Column::initial(74.0).clip(true).resizable(true))
            .column(Column::exact(112.0).clip(true))
            .header(20.0, |mut h| {
                h.col(|ui| {
                    let mut all = marked.len() == lines.len();
                    let r = ui.checkbox(&mut all, "").on_hover_text("Marcar todos");
                    mark(ui.ctx(), "cotizaciones.marcar_todos", r.rect);
                    if r.changed() {
                        *marked = if all { lines.iter().map(|l| l.id).collect() } else { BTreeSet::new() };
                    }
                });
                let price = format!(">Precio {code}");
                let titles = [
                    "Clave",
                    "Descripción",
                    &price,
                    "Por",
                    "Equivalencia",
                    "IVA",
                    ">Neto sin IVA",
                    ">Comparable sin IVA",
                    ">Contra hoy",
                    "Situación",
                ];
                header(&mut h, pal, &titles);
            })
            .body(|body| {
                body.rows(22.0, lines.len(), |mut row| {
                    let l = lines[row.index()];
                    let r = c.resources.get(l.resource);
                    let (code, unit) = r.map_or(("", ""), |r| (&r.code, &r.unit));
                    row.col(|ui| {
                        let mut on = marked.contains(&l.id);
                        let r = ui.checkbox(&mut on, "");
                        mark(ui.ctx(), format!("cotizaciones.marca.{code}"), r.rect);
                        if r.changed() && !marked.remove(&l.id) {
                            marked.insert(l.id);
                        }
                    });
                    let color = if q.voided { pal.text_muted } else { pal.text };
                    row.col(|ui| cell(ui, code, color));
                    row.col(|ui| {
                        let r = ui.scope(|ui| cell(ui, r.map_or("", |r| r.description.as_str()), color)).response;
                        if !l.supplier_description.is_empty() {
                            r.on_hover_text(format!("Según el proveedor: {}", l.supplier_description));
                        }
                    });
                    let eq = match same_unit(unit, &l.quoted_unit) {
                        true if l.unit_factor == rust_decimal::Decimal::ONE => "—".to_string(),
                        _ => {
                            let f = Quantity(l.unit_factor);
                            let f = f.format(l.unit_factor.normalize().scale(), rounding);
                            format!("1 {} = {f} {unit}", l.quoted_unit)
                        }
                    };
                    let state = state_in(l, &outdated);
                    let (comparable, tone) = match state {
                        LineState::Ready(p) => (format!("{} / {unit}", exact_money(p, rounding)), color),
                        _ => ("—".into(), color),
                    };
                    let (status, s_color) = match state {
                        LineState::Outdated => ("Ya no corresponde", pal.error),
                        _ if applied.contains(&l.id) => ("Aplicado", pal.ok),
                        LineState::Ready(_) => ("Sin aplicar", pal.text_muted),
                        LineState::Incomplete => ("Falta la tasa", pal.warn),
                        LineState::Mismatch => ("No cuadra", pal.error),
                    };
                    row.col(|ui| number(ui, exact_money(l.original_price, rounding), color));
                    row.col(|ui| cell(ui, l.quoted_unit.as_str(), color));
                    row.col(|ui| cell(ui, eq, color));
                    row.col(|ui| cell(ui, capital(&tax_label(l.tax_mode, l.tax_rate)), color));
                    let net = l.net_price.map_or("—".into(), |m| exact_money(m, rounding));
                    row.col(|ui| number(ui, net, color));
                    row.col(|ui| number(ui, comparable, tone));
                    row.col(|ui| number(ui, change_text(line_change(doc, q, l, state)), color));
                    row.col(|ui| {
                        let r = ui.scope(|ui| cell(ui, status, s_color)).response;
                        if let Some(why) = state.why_not() {
                            r.on_hover_text(capitalized(why));
                        }
                    });
                });
            });
    });
}

// ---------------------------------------------------------------- encabezado

const FIELDS: [&str; 9] =
    ["proveedor", "fecha", "vigencia", "moneda", "moneda de la cotización", "IVA", "tasa de IVA", "folio", "notas"];

pub fn dialog(app: &mut NeoApp, ctx: &egui::Context, mut d: Box<QuoteDialog>) -> Option<Dialog> {
    let pal = app.palette;
    let doc = app.session.as_ref()?.doc();
    let c = &doc.catalog;
    let base = d.form.id().and_then(|id| c.quotes.get(id));
    if d.form.id().is_some() && base.is_none() {
        return None;
    }
    // Ya aplicada o anulada: solo se corrigen folio, vigencia y notas.
    let locked = base.is_some_and(|q| q.voided || c.quote_is_applied(q.id));
    let problems = d.form.read(c).err().unwrap_or_default();
    let shown: &[String] = if d.attempted || base.is_some() { &problems } else { &[] };
    let warnings = d.form.warnings(c, today());
    let moved = d.form.reinterpreted(c);
    if moved == 0 {
        d.keep_amounts = false;
    }
    let title = match (base, &d.copied) {
        (Some(q), _) => format!("Cotización de {}", c.quote_label(q)),
        (None, Some(_)) => "Copiar cotización".into(),
        _ => "Agregar cotización".into(),
    };
    let width = 560.0_f32.min(ctx.content_rect().width() - 40.0);
    let (mut answer, mut add_supplier, mut in_notes) = (None, false, false);
    egui::Modal::new(egui::Id::unique("cotizacion")).show(ctx, |ui| {
        ui.set_width(width);
        ui.heading(title);
        if locked {
            let why = if base.is_some_and(|q| q.voided) { "Está anulada" } else { "Ya se aplicó" };
            let text = format!(
                "{why}: solo se corrigen el folio, la vigencia y las notas. Para otra fecha, proveedor o precio, \
                 capture una nueva con «Copiar…»."
            );
            ui.label(RichText::new(text).small().color(pal.warn));
        }
        if let Some((from, out)) = &d.copied {
            let mut text = format!("Lleva {} de {from}.", count(d.lines.len(), "renglón", "renglones"));
            if !out.is_empty() {
                text += &format!(" No se copian, porque ya no se cotizan: {}.", out.join(", "));
            }
            ui.label(RichText::new(text).small().color(pal.text_muted));
        }
        ui.add_space(4.0);
        ui.push_id(d.serial, |ui| {
            egui::Grid::new("cotizacion_datos").num_columns(2).spacing([14.0, 7.0]).show(ui, |ui| {
                let f = &mut d.form;
                let notes = |ui: &mut egui::Ui, fields: &[&str]| {
                    for p in fields.iter().flat_map(|x| about(shown, x)) {
                        note(ui, pal.error, p);
                    }
                };
                let focus = std::mem::take(&mut d.focus);
                // Empieza en lo primero que falta.
                let first = focus && !locked && f.supplier.is_none();
                ui.label("Proveedor");
                ui.vertical(|ui| {
                    ui.add_enabled_ui(!locked, |ui| {
                        add_supplier = super::suppliers::picker(
                            ui,
                            &pal,
                            c,
                            "cotizacion.proveedor",
                            &mut f.supplier,
                            "Elija uno",
                            first,
                        );
                    });
                    notes(ui, &["proveedor"]);
                });
                ui.end_row();
                let text = |ui: &mut egui::Ui, label: &str, key: &str, value: &mut String, on, w, field, hint| {
                    ui.label(label);
                    let r = ui
                        .vertical(|ui| {
                            let edit = egui::TextEdit::singleline(value).id_salt(key).desired_width(w).hint_text(hint);
                            let r = ui.add_enabled(on, edit);
                            mark(ui.ctx(), format!("cotizacion.{key}"), r.rect);
                            notes(ui, &[field]);
                            r
                        })
                        .inner;
                    ui.end_row();
                    r
                };
                let r = text(ui, "Fecha", "fecha", &mut f.date, !locked, 110.0, "fecha", "dd/mm/aaaa");
                if focus && !locked && !first {
                    r.request_focus();
                }
                let r =
                    text(ui, "Vigente hasta", "vigencia", &mut f.valid_until, true, 110.0, "vigencia", "Sin vigencia");
                if focus && locked {
                    r.request_focus();
                }
                text(ui, "Folio", "folio", &mut f.folio, true, 200.0, "folio", "");
                ui.label("Precios en");
                ui.vertical(|ui| {
                    ui.add_enabled_ui(!locked, |ui| {
                        ui.horizontal(|ui| {
                            let set = &c.currencies;
                            let r = ui.radio_value(&mut f.currency, Some(CostPart::National), &set.national.code);
                            mark(ui.ctx(), "cotizacion.moneda.nacional", r.rect);
                            if let Some(x) = &set.foreign {
                                let r = ui.radio_value(&mut f.currency, Some(CostPart::Foreign), &x.code);
                                mark(ui.ctx(), "cotizacion.moneda.extranjera", r.rect);
                            }
                        });
                    });
                    notes(ui, &["moneda", "moneda de la cotización"]);
                    if moved > 0 {
                        let text = format!(
                            "Los precios de {} se leerán en {}, con el mismo número",
                            count(moved, "renglón", "renglones"),
                            f.currency.map(|p| code_of(doc, p)).unwrap_or_default()
                        );
                        let r = ui.checkbox(&mut d.keep_amounts, text);
                        mark(ui.ctx(), "cotizacion.mismos_importes", r.rect);
                    }
                });
                ui.end_row();
                ui.label("Los precios");
                ui.vertical(|ui| {
                    ui.add_enabled_ui(!locked, |ui| {
                        ui.horizontal(|ui| {
                            let r = ui.radio_value(&mut f.tax, Some(TaxMode::Without), "No incluyen IVA");
                            mark(ui.ctx(), "cotizacion.sin_iva", r.rect);
                            let r = ui.radio_value(&mut f.tax, Some(TaxMode::Included), "Incluyen IVA");
                            mark(ui.ctx(), "cotizacion.con_iva", r.rect);
                        });
                        if f.tax == Some(TaxMode::Included) {
                            ui.horizontal(|ui| {
                                ui.label("Tasa");
                                let r = rate_box(ui, "cotizacion.tasa", &mut f.rate, &mut f.small_rate_ok, 60.0);
                                drop(r);
                                ui.label("%");
                                let own = doc.info.financial.tax_rate.0.normalize();
                                let r = ui.button(format!("Usar la de la obra ({own} %)"));
                                mark(ui.ctx(), "cotizacion.tasa_de_la_obra", r.rect);
                                if r.clicked() {
                                    f.rate = own.to_string();
                                    f.small_rate_ok = false;
                                }
                            });
                            small_rate(ui, "cotizacion.tasa_chica", &f.rate, &mut f.small_rate_ok);
                        }
                    });
                    // Lo que ya se escribió y no se entiende se dice siempre.
                    let rate = about(&problems, "tasa de IVA");
                    if !rate.is_empty() && f.tax == Some(TaxMode::Included) {
                        rate.iter().for_each(|p| note(ui, pal.error, p));
                    }
                    notes(ui, &["IVA"]);
                    if base.is_none() || !locked {
                        let text = "Se propone a cada renglón nuevo; los que ya están no cambian.";
                        ui.label(RichText::new(text).small().color(pal.text_muted));
                    }
                });
                ui.end_row();
                ui.label("Notas");
                ui.vertical(|ui| {
                    let r = ui.add(
                        egui::TextEdit::multiline(&mut f.notes)
                            .id_salt("notas")
                            .desired_rows(2)
                            .desired_width(width - 130.0),
                    );
                    in_notes = r.has_focus();
                    mark(ui.ctx(), "cotizacion.notas", r.rect);
                    notes(ui, &["notas"]);
                });
                ui.end_row();
            });
        });
        for p in others(shown, &FIELDS) {
            note(ui, pal.error, p);
        }
        for w in &warnings {
            note(ui, pal.warn, w);
        }
        if let Some(e) = &d.error {
            ui.colored_label(pal.error, e);
        }
        let blocked = (moved > 0 && !d.keep_amounts).then_some("Confirme en qué moneda quedan los precios.");
        let accept = if base.is_none() { "Aceptar y capturar renglones" } else { "Aceptar" };
        let f = Footer { key: "cotizacion", accept, blocked, touched: d.is_touched(), enter: !in_notes };
        answer = footer(ui, &pal, f, &mut d.discarding);
    });
    if add_supplier {
        super::suppliers::open(app, None, super::suppliers::Origin::Quote);
        return Some(Dialog::Quote(d));
    }
    match answer {
        Some(false) => return None,
        Some(true) => {}
        None => return Some(Dialog::Quote(d)),
    }
    d.attempted = true;
    d.error = None;
    let new = d.form.id().is_none();
    match d.form.command(c, d.lines.clone(), d.keep_amounts) {
        Err(_) => {}
        Ok(None) => return None,
        Ok(Some(cmd)) => match app.try_execute(cmd) {
            Ok(effect) => {
                let id = effect.quote.or(d.form.id());
                let label = app.session.as_ref().and_then(|s| {
                    let c = &s.doc().catalog;
                    Some(c.quote_label(c.quotes.get(id?)?))
                });
                let done = if new { "agregada" } else { "modificada" };
                let label = label.unwrap_or_default();
                app.log.success(format!("Cotización de {label} {done}. Ctrl+Z para deshacer."));
                let st = &mut app.views.purchasing.quotes;
                // Un filtro no esconde la que se acaba de capturar.
                if new {
                    st.text.clear();
                    st.supplier = st.supplier.filter(|s| d.form.supplier == Some(*s));
                }
                st.select(id);
                if new && let Some(id) = id {
                    super::lines::open(app, id, true);
                }
                return None;
            }
            Err(e) => d.error = Some(capitalized(&e.to_string())),
        },
    }
    Some(Dialog::Quote(d))
}

/// Cuadro de la tasa. Cambiarla deshace la confirmación de una tasa chica.
pub fn rate_box(ui: &mut egui::Ui, key: &str, rate: &mut String, ok: &mut bool, width: f32) -> egui::Response {
    let r = ui.add(egui::TextEdit::singleline(rate).id_salt(key.to_string()).desired_width(width));
    mark(ui.ctx(), key, r.rect);
    if r.changed() {
        *ok = false;
    }
    r
}

/// Pregunta por una tasa menor que 1 %: casi siempre se quiso escribir otra.
pub fn small_rate(ui: &mut egui::Ui, key: &str, rate: &str, ok: &mut bool) {
    if is_small_rate(rate) {
        let r = ui.checkbox(ok, format!("Sí, la tasa es de {} %", rate.trim()));
        mark(ui.ctx(), key, r.rect);
    }
}

// ---------------------------------------------------------------- anular, eliminar y quitar

pub fn end_dialog(app: &mut NeoApp, ctx: &egui::Context, id: u64, void: bool, error: Option<String>) -> Option<Dialog> {
    let pal = app.palette;
    let c = &app.session.as_ref()?.doc().catalog;
    let q = c.quotes.get(id)?;
    let label = c.quote_label(q);
    let n = c.lines_of(id).len();
    let applied = c.quote_is_applied(id);
    let priced = still_priced_by(c, id).len();
    let (title, accept, can) = if void {
        (format!("Anular la cotización de {label}"), "Anular", true)
    } else {
        (format!("Eliminar la cotización de {label}"), "Eliminar", !applied)
    };
    let mut answer = None;
    let esc = modal(ctx, "terminar_cotizacion", &title, 480.0, |ui| {
        if void {
            ui.label("Sus precios dejan de contar en el comparativo y ya no se pueden aplicar. Queda a la vista con «Ver anuladas».");
            if priced > 0 {
                let has = count(priced, "recurso tiene", "recursos tienen");
                let text = format!(
                    "{has} hoy un precio de esta cotización y lo {}.",
                    if priced == 1 { "conserva" } else { "conservan" }
                );
                let r = ui.label(RichText::new(text).color(pal.warn));
                mark(ui.ctx(), "cotizaciones.conservan", r.rect);
            }
        } else if can {
            ui.label(format!(
                "Se elimina con {}. No se ha aplicado ningún precio suyo.",
                count(n, "renglón", "renglones")
            ));
        } else {
            ui.label("Ya se aplicó un precio suyo y el historial la cita: no se elimina. Puede anularla.");
        }
        if let Some(e) = &error {
            ui.colored_label(pal.error, e);
        }
        answer = buttons(ui, "cotizaciones.terminar", accept, can);
    });
    match answer {
        Some(true) => {
            let cmd = if void { Command::VoidQuote { id } } else { Command::RemoveQuote { id } };
            match app.try_execute(cmd) {
                Ok(_) => {
                    let done = if void { "anulada" } else { "eliminada" };
                    app.log.success(format!("Cotización de {label} {done}. Ctrl+Z para deshacer."));
                    None
                }
                Err(e) => Some(Dialog::EndQuote { id, void, error: Some(capitalized(&e.to_string())) }),
            }
        }
        Some(false) => None,
        None if esc => None,
        None => Some(Dialog::EndQuote { id, void, error }),
    }
}

pub fn remove_lines_dialog(
    app: &mut NeoApp,
    ctx: &egui::Context,
    quote: u64,
    ids: Vec<u64>,
    error: Option<String>,
) -> Option<Dialog> {
    let pal = app.palette;
    let c = &app.session.as_ref()?.doc().catalog;
    let label = c.quote_label(c.quotes.get(quote)?);
    let applied = c.applied_lines();
    let stay = ids.iter().filter(|id| applied.contains(id)).count();
    let what = count(ids.len(), "renglón", "renglones");
    let mut answer = None;
    let esc = modal(ctx, "quitar_renglones", &format!("Quitar {what}"), 440.0, |ui| {
        ui.label(format!("De la cotización de {label}."));
        if stay > 0 {
            let text = format!("{} ya se aplicó y no se quita; desmárquelo.", count(stay, "renglón", "renglones"));
            ui.colored_label(pal.warn, text);
        }
        if let Some(e) = &error {
            ui.colored_label(pal.error, e);
        }
        answer = buttons(ui, "cotizaciones.quitar", "Quitar", stay == 0);
    });
    match answer {
        Some(true) => match app.try_execute(Command::RemoveQuoteLines { quote, ids: ids.clone() }) {
            Ok(_) => {
                app.log.success(format!("Quitó {what} de la cotización de {label}. Ctrl+Z para deshacer."));
                None
            }
            Err(e) => Some(Dialog::RemoveLines { quote, ids, error: Some(capitalized(&e.to_string())) }),
        },
        Some(false) => None,
        None if esc => None,
        None => Some(Dialog::RemoveLines { quote, ids, error }),
    }
}
