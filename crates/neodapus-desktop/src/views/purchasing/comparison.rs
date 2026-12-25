//! Comparativo de cotizaciones: un renglón por recurso y una columna por proveedor, en la
//! moneda de la obra (RN‑39 y RN‑40; diseño §7.9). El más bajo se señala; elegir y
//! aplicar siempre lo hace el usuario.

use std::collections::BTreeMap;

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::quotes::{Comparison, Offer, compare, exact_money, line_summary, quote_code};
use neodapus_app::{ProjectDocument, ViewId};
use neodapus_domain::{Money, ResourceId, RoundingStrategy, norm_v1};

use super::quotes::code_of;
use super::{Ask, arrows, cell, count, number};
use crate::actions::Action;
use crate::app::NeoApp;
use crate::dialogs::resource::{capitalized, today};
use crate::icons::Icon;
use crate::script::mark;
use crate::theme::Palette;
use crate::widgets::small_ribbon_button;

/// Lo ya comparado, mientras no cambie nada de lo que depende.
#[derive(Clone, Debug)]
struct Cached {
    revision: u64,
    day: chrono::NaiveDate,
    ids: Option<Vec<ResourceId>>,
    result: std::rc::Rc<Comparison>,
}

#[derive(Clone, Debug, Default)]
pub struct ComparisonState {
    /// Los recursos que se pidió comparar; `None` = todos los que tienen cotización.
    pub ids: Option<Vec<ResourceId>>,
    pub text: String,
    pub active: Option<ResourceId>,
    /// El renglón de cotización elegido para cada recurso.
    pub picks: BTreeMap<ResourceId, u64>,
    scroll: bool,
    cached: Option<Cached>,
    /// Veces que se ha comparado, para la prueba de uso.
    pub builds: usize,
}

impl ComparisonState {
    fn comparison(&mut self, doc: &ProjectDocument, revision: u64) -> std::rc::Rc<Comparison> {
        let day = today();
        if let Some(c) = &self.cached
            && (c.revision, c.day) == (revision, day)
            && c.ids == self.ids
        {
            return c.result.clone();
        }
        let ids = self.ids.clone().unwrap_or_else(|| {
            let mut ids: Vec<_> = doc.catalog.quote_lines.all().iter().map(|l| l.resource).collect();
            ids.sort();
            ids.dedup();
            let key = |id: &ResourceId| doc.catalog.resources.get(*id).map(|r| (r.kind, r.code.clone()));
            ids.sort_by(|a, b| match (key(a), key(b)) {
                (Some(a), Some(b)) => a.0.cmp(&b.0).then(neodapus_domain::text::natural_cmp(&a.1, &b.1)),
                (a, b) => a.is_none().cmp(&b.is_none()),
            });
            ids
        });
        self.builds += 1;
        let result = std::rc::Rc::new(compare(doc, &ids, day));
        self.cached = Some(Cached { revision, day, ids: self.ids.clone(), result: result.clone() });
        result
    }
}

/// Compara los recursos elegidos en la lista abierta, o los de la cotización elegida.
pub fn open(app: &mut NeoApp) {
    let view = app.active_view();
    if view == Some(ViewId::QuoteComparison) {
        return;
    }
    let ids: Option<Vec<ResourceId>> = if view == Some(ViewId::Quotes) {
        let st = &app.views.purchasing.quotes;
        let c = app.session.as_ref().map(|s| &s.doc().catalog);
        st.selected.zip(c).map(|(id, c)| {
            let mut ids: Vec<_> = c
                .lines_of(id)
                .iter()
                .filter(|l| st.lines.is_empty() || st.lines.contains(&l.id))
                .map(|l| l.resource)
                .collect();
            let mut seen = std::collections::BTreeSet::new();
            ids.retain(|id| seen.insert(*id));
            ids
        })
    } else if app.list_place().is_some() {
        Some(app.selected_resources())
    } else {
        None
    };
    let st = &mut app.views.purchasing.comparison;
    st.ids = ids.filter(|v| !v.is_empty());
    st.text.clear();
    st.picks.clear();
    st.active = st.ids.as_ref().and_then(|v| v.first().copied());
    app.open_view(ViewId::QuoteComparison);
}

pub fn apply_chosen(app: &mut NeoApp) {
    let lines: Vec<u64> = app.views.purchasing.comparison.picks.values().copied().collect();
    if lines.is_empty() {
        app.log.info("Elija primero un precio: haga clic en él.");
    } else {
        super::apply::open(app, lines);
    }
}

/// Importe en la moneda de la obra, con dos decimales más que los precios de la obra
/// solo si hacen falta para distinguirlo.
fn amount(o: &Offer, rounding: RoundingStrategy) -> String {
    o.in_project.map_or("—".into(), |v| exact_money(Money(v.round_dp(4)), rounding))
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc();
    let c = &doc.catalog;
    let rounding = doc.info.rounding.strategy;
    let st = &mut app.views.purchasing.comparison;
    let result = st.comparison(doc, session.revision());
    // Lo que ya no se puede elegir deja de estarlo.
    st.picks
        .retain(|id, line| result.rows.iter().any(|r| r.resource == *id && r.offers.iter().any(|o| o.line == *line)));
    let words: Vec<String> = norm_v1(&st.text).split_whitespace().map(str::to_string).collect();
    let rows: Vec<_> = result
        .rows
        .iter()
        .filter(|r| {
            let Some(x) = c.resources.get(r.resource) else { return false };
            let hay = norm_v1(&format!("{} {}", x.code, x.description));
            words.iter().all(|w| hay.contains(w))
        })
        .collect();
    let mut ask = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
        let button = |ui: &mut egui::Ui, g: Icon, key: &str, text: &str, on: bool, tip: &str| {
            let r = small_ribbon_button(ui, &pal, g, text, on, tip);
            mark(ui.ctx(), format!("comparativo.{key}"), r.rect);
            r.clicked() && on
        };
        let tip = "Elige el precio más bajo de cada recurso. Los empates y los que tienen un aviso los decide usted";
        if button(ui, Icon::Check, "mas_bajos", "Elegir los más bajos", !rows.is_empty(), tip) {
            for r in &rows {
                if let [one] = r.lowest[..] {
                    st.picks.insert(r.resource, one);
                }
            }
            let left = |r: &&&neodapus_app::quotes::CompareRow| {
                (r.lowest.len() > 1 || !r.to_decide.is_empty()) && !st.picks.contains_key(&r.resource)
            };
            let left = rows.iter().filter(left).count();
            if left > 0 {
                let text = count(left, "recurso queda", "recursos quedan");
                app.log.warn(format!("{text} sin elegir: los empates y los avisos los decide usted."));
            }
        }
        if button(ui, Icon::Close, "ninguno", "Quitar lo elegido", !st.picks.is_empty(), "No elegir ninguno") {
            st.picks.clear();
        }
        let text = format!("Aplicar lo elegido ({})…", st.picks.len());
        let tip = "Muestra antes qué precio tenía cada recurso y cuál queda";
        if button(ui, Icon::Growth, "aplicar", &text, !st.picks.is_empty(), tip) {
            ask = Some(Ask::ApplyChosen);
        }
        ui.separator();
        let edit = egui::TextEdit::singleline(&mut st.text).hint_text("Clave o descripción").desired_width(180.0);
        let r = ui.add(edit);
        mark(ui.ctx(), "comparativo.texto", r.rect);
        if st.ids.is_some() {
            let r = ui.button("Ver todos los cotizados");
            mark(ui.ctx(), "comparativo.todos", r.rect);
            if r.clicked() {
                st.ids = None;
            }
        }
        ui.label(RichText::new(count(rows.len(), "recurso", "recursos")).small().color(pal.text_muted));
    });
    let code = &c.currencies.project.code;
    let mut text = format!("Precios sin IVA por unidad del recurso, en {code}.");
    if let Some(f) = &c.currencies.foreign {
        let rate = f.factor.normalize();
        text += &format!(" Lo cotizado en {} se divide entre {rate}, el tipo de cambio de la obra.", f.code);
    }
    ui.label(RichText::new(text).small().color(pal.text_muted));
    ui.add_space(2.0);
    if rows.is_empty() {
        ui.add_space(12.0);
        let text = if result.rows.is_empty() {
            "Todavía no hay cotizaciones que comparar. Captúrelas en Insumos › Cotizaciones."
        } else {
            "Ningún recurso cumple."
        };
        ui.label(RichText::new(text).color(pal.text_muted));
        return;
    }
    if st.active.is_none_or(|a| !rows.iter().any(|r| r.resource == a)) {
        st.active = Some(rows[0].resource);
    }
    let at = st.active.and_then(|a| rows.iter().position(|r| r.resource == a));
    let scroll = std::mem::take(&mut st.scroll).then_some(at).flatten();
    let height = ui.available_height();
    let detail_h = (height * 0.36).clamp(110.0, 230.0);
    let mut pick: Option<(ResourceId, u64)> = None;
    let mut active = None;
    let picks = &st.picks;
    let current = st.active;
    ui.allocate_ui(egui::vec2(ui.available_width(), height - detail_h), |ui| {
        egui::ScrollArea::horizontal().id_salt("comparativo_ancho").auto_shrink([false, false]).show(ui, |ui| {
            ui.style_mut().interaction.selectable_labels = false;
            let mut t = TableBuilder::new(ui)
                .id_salt(("comparativo", result.suppliers.len()))
                .striped(true)
                .sense(Sense::click())
                .cell_layout(Layout::left_to_right(Align::Center))
                .auto_shrink([false, false])
                .column(Column::initial(90.0).clip(true).resizable(true))
                .column(Column::initial(230.0).clip(true).resizable(true))
                .column(Column::initial(52.0).clip(true).resizable(true))
                .column(Column::initial(100.0).clip(true).resizable(true));
            for _ in &result.suppliers {
                t = t.column(Column::initial(136.0).clip(true).resizable(true));
            }
            if let Some(i) = scroll {
                t = t.scroll_to_row(i, None);
            }
            t.header(20.0, |mut h| {
                let names = result.suppliers.iter().map(|id| c.suppliers.get(*id).map_or("", |s| s.name.as_str()));
                let titles: Vec<&str> =
                    ["Clave", "Descripción", "Unidad", ">Costo de hoy"].into_iter().chain(names).collect();
                super::header(&mut h, &pal, &titles);
            })
            .body(|body| {
                body.rows(36.0, rows.len(), |mut row| {
                    let x = rows[row.index()];
                    let Some(r) = c.resources.get(x.resource) else { return };
                    row.set_selected(current == Some(x.resource));
                    // La clave sirve de marca: el centro del renglón puede caer entre dos columnas.
                    let (at, _) = row.col(|ui| cell(ui, &r.code, pal.text));
                    row.col(|ui| cell(ui, &r.description, pal.text));
                    row.col(|ui| cell(ui, &r.unit, pal.text));
                    row.col(|ui| {
                        let text = x
                            .current
                            .map_or("Sin precio".into(), |m| m.format(doc.info.rounding.unit_price_decimals, rounding));
                        number(ui, text, pal.text);
                    });
                    for s in &result.suppliers {
                        // La mejor de ese proveedor; las demás salen abajo.
                        let o = x.offers.iter().find(|o| o.supplier == *s);
                        let (rect, resp) = row.col(|ui| {
                            if let Some(o) = o {
                                let chosen = picks.get(&x.resource) == Some(&o.line);
                                let low = (x.lowest.contains(&o.line), x.lowest.len() > 1);
                                offer(ui, &pal, o, low, chosen, rounding, doc);
                            }
                        });
                        if let Some(o) = o {
                            let name = c.suppliers.get(*s).map_or("", |s| s.name.as_str());
                            mark(&resp.ctx, format!("comparativo.precio.{}.{name}", r.code), rect);
                            if resp.clicked() {
                                pick = Some((x.resource, o.line));
                            }
                        }
                    }
                    let resp = row.response();
                    mark(&resp.ctx, format!("comparativo.renglon.{}", r.code), at);
                    if resp.clicked() {
                        active = Some(x.resource);
                    }
                });
            });
        });
    });
    ui.separator();
    if let Some(x) = current.and_then(|a| rows.iter().find(|r| r.resource == a)) {
        let chosen = picks.get(&x.resource).copied();
        detail(ui, doc, x, chosen, &pal, &mut pick);
    }
    if let Some((id, line)) = pick {
        active = Some(id);
        // Otro clic en lo elegido lo quita.
        if st.picks.get(&id) == Some(&line) {
            st.picks.remove(&id);
        } else {
            st.picks.insert(id, line);
        }
    }
    if let Some(i) = arrows(app, ui.ctx(), ViewId::QuoteComparison, rows.len(), at) {
        active = Some(rows[i].resource);
        app.views.purchasing.comparison.scroll = true;
    }
    if active.is_some() {
        app.views.purchasing.comparison.active = active;
    }
    if let Some(a) = ask {
        app.queue.push(Action::Purchasing(a));
    }
}

/// Un precio del comparativo: el importe arriba y, abajo, su fecha y lo que haya que saber.
fn offer(
    ui: &mut egui::Ui,
    pal: &Palette,
    o: &Offer,
    (lowest, tie): (bool, bool),
    chosen: bool,
    rounding: RoundingStrategy,
    doc: &ProjectDocument,
) {
    if chosen {
        ui.painter().rect_filled(ui.max_rect(), 2.0, pal.accent_soft);
    }
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let color = match (o.counts(), lowest) {
            (_, true) => pal.ok,
            (true, _) => pal.text,
            _ => pal.text_muted,
        };
        let mut t = RichText::new(amount(o, rounding)).color(color);
        if lowest {
            t = t.strong();
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if chosen {
                crate::icons::icon(ui, Icon::Check, 12.0, pal.accent);
            }
            ui.add(egui::Label::new(t).truncate());
        });
        let note = if o.doubt.is_some() { pal.warn } else { pal.text_muted };
        let mut under = o.date.format("%d/%m/%Y").to_string();
        if lowest {
            under += if tie { " · empate" } else { " · el más bajo" };
        } else if let Some(why) = o.why_not() {
            under = format!("{under} · {why}");
        } else if let Some(d) = &o.doubt {
            // La fecha se lee abajo; aquí importa que se alcance a leer el aviso.
            under = d.short();
        }
        if o.currency == neodapus_domain::CostPart::Foreign {
            under += &format!(" · en {}", code_of(doc, o.currency));
        }
        let r = ui.add(egui::Label::new(RichText::new(&under).small().color(note)).truncate());
        r.on_hover_text(o.doubt.map_or(under, |d| d.text()));
    });
}

/// Todo lo cotizado para un recurso, también lo que no cuenta y por qué.
fn detail(
    ui: &mut egui::Ui,
    doc: &ProjectDocument,
    x: &neodapus_app::quotes::CompareRow,
    chosen: Option<u64>,
    pal: &Palette,
    pick: &mut Option<(ResourceId, u64)>,
) {
    let c = &doc.catalog;
    let Some(r) = c.resources.get(x.resource) else { return };
    egui::ScrollArea::vertical().id_salt("comparativo_detalle").auto_shrink([false, false]).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(format!("{} · {}", r.code, r.description)).strong()).truncate());
        if x.offers.is_empty() {
            ui.label(RichText::new("Nadie lo ha cotizado.").color(pal.text_muted));
            return;
        }
        if x.mixed {
            let text = "Hay precios en monedas distintas: la comparación depende del tipo de cambio de la obra.";
            ui.label(RichText::new(text).small().color(pal.warn));
        }
        if x.lowest.len() > 1 {
            let text = format!(
                "{} empatan con el precio más bajo: elija uno.",
                count(x.lowest.len(), "cotización", "cotizaciones")
            );
            ui.label(RichText::new(text).small().color(pal.warn));
        }
        if !x.to_decide.is_empty() {
            let text = "El precio más bajo tiene un aviso: revíselo y elija usted. Si una cotización sobra, anúlela.";
            ui.label(RichText::new(text).small().color(pal.warn));
        }
        offers(ui, doc, x, chosen, pal, "comparativo.elegir", pick);
    });
}

/// La tabla de lo cotizado para un recurso. En el comparativo cada precio se elige; en el
/// panel inferior, donde `chosen` no aplica, se abre su vista previa.
pub fn offers(
    ui: &mut egui::Ui,
    doc: &ProjectDocument,
    x: &neodapus_app::quotes::CompareRow,
    chosen: Option<u64>,
    pal: &Palette,
    key: &str,
    pick: &mut Option<(ResourceId, u64)>,
) {
    let c = &doc.catalog;
    let rounding = doc.info.rounding.strategy;
    let Some(r) = c.resources.get(x.resource) else { return };
    egui::Grid::new((key.to_string(), x.resource)).num_columns(5).spacing([14.0, 4.0]).striped(true).show(ui, |ui| {
        for h in ["", "Cotización", "En la obra", "Contra el costo de hoy", "Cómo se calculó"] {
            ui.label(RichText::new(h).small().strong().color(pal.text_muted));
        }
        ui.end_row();
        for (i, o) in x.offers.iter().enumerate() {
            let (Some(q), Some(l)) = (c.quotes.get(o.quote), c.quote_lines.get(o.line)) else { continue };
            let ready = o.state.why_not().is_none();
            let on = chosen == Some(o.line);
            let label = match key {
                "comparativo.elegir" if on => "Elegido",
                "comparativo.elegir" => "Elegir",
                _ => "Aplicar…",
            };
            let b = ui.add_enabled(ready, egui::Button::new(label).small().selected(on));
            mark(ui.ctx(), format!("{key}.{i}"), b.rect);
            if b.clicked() {
                *pick = Some((x.resource, o.line));
            }
            ui.label(c.quote_label(q));
            let lowest = x.lowest.contains(&o.line);
            let t = RichText::new(amount(o, rounding)).color(if lowest { pal.ok } else { pal.text });
            ui.label(if lowest { t.strong() } else { t });
            ui.label(change_text(x.change(o)));
            let mut how = line_summary(l, &r.unit, &quote_code(c, o.currency), rounding);
            if let Some(why) = o.why_not() {
                how = format!("{how}. No cuenta: {}", capitalized(why).trim_end_matches('.').to_lowercase());
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                if let Some(d) = &o.doubt {
                    ui.label(RichText::new(d.text()).small().color(pal.warn));
                }
                ui.add(egui::Label::new(RichText::new(how).small().color(pal.text_muted)));
            });
            ui.end_row();
        }
    });
}

/// «+12.5 %», «Igual», o «—» si no hay contra qué comparar.
pub fn change_text(v: Option<rust_decimal::Decimal>) -> String {
    let Some(v) = v.map(|v| v.round_dp(2).normalize()) else { return "—".into() };
    match v.is_zero() {
        true => "Igual".into(),
        false => format!("{}{v} %", if v.is_sign_positive() { "+" } else { "" }),
    }
}
