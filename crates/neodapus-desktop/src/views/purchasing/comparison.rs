//! Comparativo de cotizaciones: un renglón por recurso y una columna por proveedor, en la
//! moneda de la obra (RN‑39 y RN‑40; diseño §7.9). El más bajo se señala; elegir y
//! aplicar siempre lo hace el usuario.

use std::collections::BTreeSet;

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::quotes::{
    Comparison, Offer, Picks, compare_with, exact_money, line_summary, quote_code, supplier_inactive,
};
use neodapus_app::{ProjectDocument, ViewId};
use neodapus_domain::{Catalog, Money, ResourceId, RoundingStrategy, norm_v1};

use super::quotes::code_of;
use super::{Ask, Dialog, arrows, cell, count, number};
use crate::actions::Action;
use crate::app::NeoApp;
use crate::dialogs::resource::{buttons, capitalized, modal, today};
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
    included: BTreeSet<u64>,
    result: std::rc::Rc<Comparison>,
}

#[derive(Clone, Debug, Default)]
pub struct ComparisonState {
    /// Los recursos que se pidió comparar; `None` = todos los que tienen cotización.
    pub ids: Option<Vec<ResourceId>>,
    pub text: String,
    pub active: Option<ResourceId>,
    /// El renglón de cotización elegido para cada recurso.
    pub picks: Picks,
    /// Cotizaciones de proveedores inactivos que el usuario incluyó. Solo en este
    /// comparativo: no se guarda y otro empieza sin ninguna (RN‑40c).
    pub included: BTreeSet<u64>,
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
            && c.included == self.included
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
        let result = std::rc::Rc::new(compare_with(doc, &ids, day, &self.included));
        let (ids, included) = (self.ids.clone(), self.included.clone());
        self.cached = Some(Cached { revision, day, ids, included, result: result.clone() });
        result
    }

    /// Reactivado su proveedor, una cotización ya cuenta sola: la inclusión se olvida. Si se
    /// vuelve a desactivar, hay que confirmarla otra vez.
    pub fn forget_active(&mut self, catalog: &Catalog) {
        self.included.retain(|id| catalog.quotes.get(*id).is_some_and(|q| supplier_inactive(catalog, q)));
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
            let mut seen = BTreeSet::new();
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
    st.included.clear();
    st.active = st.ids.as_ref().and_then(|v| v.first().copied());
    app.open_view(ViewId::QuoteComparison);
}

pub fn apply_chosen(app: &mut NeoApp) {
    let lines: Vec<u64> = app.views.purchasing.comparison.picks.lines().values().copied().collect();
    if lines.is_empty() {
        app.log.info("Elija primero un precio: haga clic en él.");
    } else {
        super::apply::open(app, lines);
    }
}

/// Importe en la moneda de la obra, con dos decimales más que los precios de la obra
/// solo si hacen falta para distinguirlo.
fn amount(o: &Offer, rounding: RoundingStrategy) -> String {
    o.shown().map_or("—".into(), |v| exact_money(Money(v), rounding))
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
    let left_out = st.picks.keep_offered(&result);
    if left_out > 0 {
        let text = count(left_out, "precio", "precios");
        app.log.warn(format!("Se soltó {text} de lo elegido: su proveedor está inactivo."));
    }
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
        let tip = "Elige el precio más bajo de cada recurso. Los empates y los que tienen un aviso los decide usted; lo que ya eligió a mano se queda";
        if button(ui, Icon::Check, "mas_bajos", "Elegir los más bajos", !rows.is_empty(), tip) {
            let shown = rows.iter().map(|r| r.resource).collect();
            let left = st.picks.choose_lowest(&result, &shown);
            if left > 0 {
                let text = count(left, "recurso queda", "recursos quedan");
                app.log.warn(format!("{text} sin elegir: los empates y los avisos los decide usted."));
            }
        }
        if button(ui, Icon::Close, "ninguno", "Quitar lo elegido", !st.picks.lines().is_empty(), "No elegir ninguno") {
            st.picks.clear();
        }
        let text = format!("Aplicar lo elegido ({})…", st.picks.lines().len());
        let tip = "Muestra antes qué precio tenía cada recurso y cuál queda";
        if button(ui, Icon::Growth, "aplicar", &text, !st.picks.lines().is_empty(), tip) {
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
                // Con más recursos es otro comparativo: lo incluido se confirmó para los de antes.
                if !st.included.is_empty() {
                    st.included.clear();
                    app.log.info("Lo que incluyó de proveedores inactivos valía para el comparativo anterior.");
                }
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
    let mut pick: Option<Chosen> = None;
    let mut active = None;
    let picks = st.picks.lines();
    let current = st.active;
    // En la ventana más chica, con el panel inferior abierto, no alcanza para las dos partes.
    let table_h = (height - detail_h).max(60.0);
    ui.allocate_ui(egui::vec2(ui.available_width(), table_h), |ui| {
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
                // Lo de inactivo va primero: un nombre largo se corta.
                let names: Vec<String> = result
                    .suppliers
                    .iter()
                    .filter_map(|id| c.suppliers.get(*id))
                    .map(|s| match s.active {
                        true => s.name.clone(),
                        false => format!("Inactivo: {}", s.name),
                    })
                    .collect();
                let titles: Vec<&str> = ["Clave", "Descripción", "Unidad", ">Costo de hoy"]
                    .into_iter()
                    .chain(names.iter().map(String::as_str))
                    .collect();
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
                            // Una que ni incluida se puede elegir solo selecciona el renglón.
                            if resp.clicked() && (o.can_include() || !o.left_out()) {
                                pick = Some(Chosen { resource: x.resource, line: o.line, include: include_for(o) });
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
    let mut include = None;
    if let Some(p) = pick {
        active = Some(p.resource);
        match p.include {
            Include::No => st.picks.toggle(p.resource, p.line), // Otro clic en lo elegido lo quita.
            Include::Ask(quote) => include = Some(quote),
            Include::Undo(quote) => drop(st.included.remove(&quote)),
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
    if let Some(quote) = include {
        app.views.purchasing.dialog = Some(Dialog::Include(quote));
    }
}

/// Lo que se pulsó en una oferta.
#[derive(Clone, Copy, Debug)]
pub struct Chosen {
    pub resource: ResourceId,
    pub line: u64,
    pub include: Include,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Include {
    /// Elegir ese precio.
    No,
    /// Es de un proveedor inactivo: hay que confirmar antes de incluir su cotización.
    Ask(u64),
    /// Dejar de incluirla.
    Undo(u64),
}

fn include_for(o: &Offer) -> Include {
    if o.left_out() { Include::Ask(o.quote) } else { Include::No }
}

/// Antes de incluir una cotización de un proveedor inactivo: de quién es y qué pasa.
pub fn include_dialog(app: &mut NeoApp, ctx: &egui::Context, quote: u64) -> Option<Dialog> {
    let pal = app.palette;
    let doc = app.session.as_ref()?.doc();
    let c = &doc.catalog;
    let q = c.quotes.get(quote).filter(|q| supplier_inactive(c, q))?;
    let name = c.suppliers.get(q.supplier)?.name.clone();
    let label = c.quote_label(q);
    let st = &app.views.purchasing.comparison;
    // Qué pasaría: en cuántos de los recursos que se comparan contaría.
    let shown: Vec<ResourceId> = st.cached.iter().flat_map(|c| c.result.rows.iter().map(|r| r.resource)).collect();
    let mut with = st.included.clone();
    with.insert(quote);
    let table = compare_with(doc, &shown, today(), &with);
    let offers: Vec<_> = table.rows.iter().flat_map(|r| &r.offers).filter(|o| o.quote == quote).collect();
    let n = offers.iter().filter(|o| o.counts()).count();
    let effect = match (n, offers.iter().find_map(|o| o.why_not())) {
        (0, Some(why)) => format!("Podrá elegirla a mano, pero no contará para el precio más bajo: {why}."),
        _ => format!("Contará para el precio más bajo en {} de este comparativo.", count(n, "recurso", "recursos")),
    };
    let mut answer = None;
    let esc = modal(ctx, "incluir_inactivo", "Incluir una cotización de un proveedor inactivo", 480.0, |ui| {
        let r = ui.label(RichText::new(format!("El proveedor «{name}» está inactivo.")).strong().color(pal.warn));
        mark(ui.ctx(), "comparativo.incluir.aviso", r.rect);
        ui.label(format!("¿Incluir en este comparativo su cotización de {label}? {effect}"));
        ui.add_space(4.0);
        let text = "El proveedor sigue inactivo y no cambia ningún precio. Vale solo para este comparativo: no se guarda \
                    con la obra.";
        ui.label(RichText::new(text).small().color(pal.text_muted));
        answer = buttons(ui, "comparativo.incluir", "Incluir", true);
    });
    match answer {
        Some(true) => {
            app.views.purchasing.comparison.included.insert(quote);
            app.log.warn(format!("Se incluyó en el comparativo la cotización de {label}. «{name}» sigue inactivo."));
            None
        }
        Some(false) => None,
        None if esc => None,
        None => Some(Dialog::Include(quote)),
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
        if o.inactive && o.included {
            // Incluirla no lo hace un proveedor activo.
            under = format!("inactivo, incluida · {under}");
        }
        if o.currency == neodapus_domain::CostPart::Foreign {
            under += &format!(" · en {}", code_of(doc, o.currency));
        }
        let r = ui.add(egui::Label::new(RichText::new(&under).small().color(note)).truncate());
        r.on_hover_text(o.doubt.map_or(under, |d| capitalized(&d.text())));
    });
}

/// Todo lo cotizado para un recurso, también lo que no cuenta y por qué.
fn detail(
    ui: &mut egui::Ui,
    doc: &ProjectDocument,
    x: &neodapus_app::quotes::CompareRow,
    chosen: Option<u64>,
    pal: &Palette,
    pick: &mut Option<Chosen>,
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
    pick: &mut Option<Chosen>,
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
            let comparing = key == "comparativo.elegir";
            let on = chosen == Some(o.line);
            // En el panel se abre la vista previa, que avisa del proveedor inactivo y pide
            // aceptarlo; aquí primero hay que incluirla.
            let ready = if comparing { o.can_pick() || o.can_include() } else { o.state.why_not().is_none() };
            let label = match comparing {
                true if o.can_include() => "Incluir…",
                true if on => "Elegido",
                true => "Elegir",
                false => "Aplicar…",
            };
            let include = if comparing { include_for(o) } else { Include::No };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let b = ui.add_enabled(ready, egui::Button::new(label).small().selected(on));
                mark(ui.ctx(), format!("{key}.{i}"), b.rect);
                if b.clicked() {
                    *pick = Some(Chosen { resource: x.resource, line: o.line, include });
                }
                if comparing && o.inactive && o.included {
                    let b = ui.add(egui::Button::new("No incluir").small());
                    mark(ui.ctx(), format!("comparativo.no_incluir.{i}"), b.rect);
                    if b.clicked() {
                        *pick = Some(Chosen { resource: x.resource, line: o.line, include: Include::Undo(o.quote) });
                    }
                }
            });
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                // Que quepa en uno o dos renglones, con lo que se diga del proveedor debajo.
                ui.set_min_width(230.0);
                ui.label(c.quote_label(q));
                if o.inactive {
                    let text = if o.included { "Proveedor inactivo, incluida a mano" } else { "Proveedor inactivo" };
                    let r = ui.label(RichText::new(text).small().color(pal.warn));
                    mark(ui.ctx(), format!("{key}.inactivo.{i}"), r.rect);
                    if o.included {
                        mark(ui.ctx(), format!("{key}.incluida.{i}"), r.rect);
                    }
                }
            });
            let lowest = x.lowest.contains(&o.line);
            let t = RichText::new(amount(o, rounding)).color(if lowest { pal.ok } else { pal.text });
            ui.label(if lowest { t.strong() } else { t });
            ui.label(change_text(x.change(o)));
            let how = o.explained(line_summary(l, &r.unit, &quote_code(c, o.currency), rounding));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                if let Some(d) = &o.doubt {
                    ui.label(RichText::new(capitalized(&d.text())).small().color(pal.warn));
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
