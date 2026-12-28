//! «Homologar recursos» (manual, págs. 117 y 118; `docs/PLAN_M1.2.7.md`, paso 4): primero se
//! marcan los que son el mismo y después se elige cuál se conserva, viendo lo que cambia. Y
//! «Revertir homologación». Qué se puede y por qué lo dice [`neodapus_app::merge`].

use std::collections::HashMap;

use chrono::Utc;
use egui::{Align, Key, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::compare::exact_price;
use neodapus_app::merge::{self, Draft, DraftRow, MergeRow, MovedUse, NoProposal, Notice, Review};
use neodapus_app::{ProjectDocument, Session, duplicates};
use neodapus_domain::text::{fold, natural_key};
use neodapus_domain::{CapturedPrice, Catalog, CostPart, Money, Resource, ResourceId, ResourceKind, ResourceStatus};

use super::resource::{buttons, capitalized, modal, today};
use super::resource_copy::detail_area;
use crate::app::NeoApp;
use crate::script::mark;
use crate::theme::Palette;
use crate::views::duplicates::{description, difference_rows};

const ROW_H: f32 = 22.0;
/// Lo que mide cada aviso debajo de la descripción.
const NOTICE_H: f32 = 15.0;

/// Las columnas de la lista del primer paso, con su filtro.
const COLUMNS: [&str; 7] = ["Clave", "Descripción", "Tipo", "Unidad", "Precio", "Fecha", "Estado"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// «Seleccione los recursos que desea homologar».
    Mark,
    /// «Seleccione el recurso que desea conservar».
    Keep,
}

/// Un renglón de la lista del primer paso, con lo que ven sus filtros.
struct Entry {
    id: ResourceId,
    hay: [String; COLUMNS.len()],
}

pub struct MergeDialog {
    pub draft: Draft,
    pub step: Step,
    /// La obra con la que se hizo lo que se ve.
    revision: u64,
    list: Vec<Entry>,
    filters: [String; COLUMNS.len()],
    only_marked: bool,
    /// Los de la lista que pasan los filtros. `None` si hay que volver a verlos.
    visible: Option<Vec<usize>>,
    /// El renglón elegido, con el que se comparan los detalles.
    pub active: Option<ResourceId>,
    scroll: bool,
    pub review: Option<Review>,
    /// Lo que se avisa en cada renglón, sin tener que elegirlo.
    notices: HashMap<ResourceId, Vec<Notice>>,
    /// Lo que pasaría al terminar y si se puede, calculado una vez: pueden ser miles.
    summary: String,
    ready: bool,
    proposal: Option<Result<ResourceId, NoProposal>>,
    pub note: Option<String>,
    /// Al terminar, enseñar en su catálogo el que se conservó.
    show_after: bool,
}

/// Lo que se pidió en este cuadro.
enum Asked {
    Toggle(ResourceId),
    Choose(ResourceId),
    Include(ResourceId, bool),
    Accept(ResourceId, bool),
    Next,
    Back,
    Finish,
    Cancel,
}

impl MergeDialog {
    fn new(draft: Draft, step: Step, show_after: bool, s: &Session) -> Self {
        let mut d = Self {
            draft,
            step,
            revision: s.revision(),
            list: Vec::new(),
            filters: Default::default(),
            only_marked: false,
            visible: None,
            active: None,
            scroll: false,
            review: None,
            notices: HashMap::new(),
            summary: String::new(),
            ready: false,
            proposal: None,
            note: None,
            show_after,
        };
        // Con uno solo se empieza por los de su naturaleza, que son los que se pueden juntar.
        let kinds: Vec<ResourceKind> =
            d.draft.items().iter().filter_map(|id| s.doc().catalog.resources.get(*id)).map(|r| r.kind).collect();
        if step == Step::Mark
            && let [first, rest @ ..] = kinds.as_slice()
            && rest.iter().all(|k| k == first)
        {
            d.filters[2] = first.label().into();
        }
        match step {
            Step::Mark => d.read(s),
            Step::Keep => d.propose(s),
        }
        d
    }

    /// Lee la lista del primer paso. Los ya homologados no salen: primero se revierten.
    fn read(&mut self, s: &Session) {
        let doc = s.doc();
        let mut all: Vec<&Resource> =
            doc.catalog.resources.all().iter().filter(|r| r.status != ResourceStatus::Merged).collect();
        let place = |k: ResourceKind| ResourceKind::ALL.iter().position(|x| *x == k);
        all.sort_by_cached_key(|r| (place(r.kind), natural_key(&r.code), r.id));
        self.list = all.into_iter().map(|r| Entry { id: r.id, hay: cells(doc, r).map(|t| fold(&t)) }).collect();
        self.visible = None;
    }

    fn visible(&mut self) -> &[usize] {
        let (list, draft, only) = (&self.list, &self.draft, self.only_marked);
        let wanted = self.filters.each_ref().map(|f| fold(f.trim()));
        self.visible.get_or_insert_with(|| {
            let shown = |e: &Entry| {
                (!only || draft.holds(e.id)) && e.hay.iter().zip(&wanted).all(|(h, w)| w.is_empty() || h.contains(w))
            };
            list.iter().enumerate().filter(|(_, e)| shown(e)).map(|(i, _)| i).collect()
        })
    }

    /// Propone cuál se conserva y calcula lo que pasaría.
    fn propose(&mut self, s: &Session) {
        self.proposal = Some(self.draft.propose(&s.doc().catalog));
        let target = self.draft.target();
        self.active = self.draft.items().iter().copied().find(|id| Some(*id) != target);
        self.look(s);
    }

    /// Calcula otra vez lo que pasaría con lo elegido.
    fn look(&mut self, s: &Session) {
        self.review = self.draft.review(s.doc(), s.usage(), s.costs(), today());
        let rows = self.review.iter().flat_map(|r| &r.rows).map(|r| &r.merge);
        self.notices = rows.filter(|m| m.block.is_none()).map(|m| (m.resource.id, m.notices())).collect();
        if let Some(t) = self.review.as_ref().map(|r| &r.preview)
            && let Some(n) = t.proof.note()
        {
            self.notices.insert(t.target.id, vec![Notice { text: capitalized(n), serious: true }]);
        }
        self.summary = summary(s.doc(), self);
        self.ready = self.review.as_ref().is_some_and(|r| self.draft.command(r, Utc::now()).is_some());
    }

    /// Cuál se propone, o por qué ninguno.
    pub fn proposal_text(&self, doc: &ProjectDocument) -> Option<String> {
        let c = &doc.catalog;
        match self.proposal? {
            Ok(id) if self.draft.is_replacing() => {
                c.resources.get(id).map(|r| format!("«{}» va a reemplazar a los demás.", r.code))
            }
            found => Some(merge::proposal_text(c, self.draft.items().iter().copied(), found)),
        }
    }

    /// Lo que se avisa en un renglón.
    pub fn notices(&self, id: ResourceId) -> &[Notice] {
        self.notices.get(&id).map_or(&[], Vec::as_slice)
    }

    /// La obra cambió con la ventana abierta: se vuelve a leer y hay que revisar otra vez.
    fn changed(&mut self, s: &Session) {
        if self.revision == s.revision() {
            return;
        }
        self.revision = s.revision();
        self.draft.prune(&s.doc().catalog);
        self.draft.forget_accepted();
        self.note = Some("La obra cambió mientras elegía. Revise otra vez antes de terminar.".into());
        match self.step {
            Step::Mark => self.read(s),
            Step::Keep => self.look(s),
        }
    }

    /// Cuántos hacen falta para seguir, si faltan.
    fn lacks(&self) -> Option<&'static str> {
        let more = self.draft.items().iter().any(|id| !self.draft.is_replaced(*id));
        if self.draft.is_replacing() {
            (!more).then_some("Marque el recurso que los va a reemplazar")
        } else {
            (self.draft.items().len() < 2).then_some("Marque dos o más")
        }
    }

    /// Elige cuál se conserva, como al marcarlo en la lista.
    pub fn keep(&mut self, s: &Session, id: ResourceId) {
        self.apply(s, Asked::Choose(id));
    }

    fn apply(&mut self, s: &Session, asked: Asked) {
        self.note = None;
        match asked {
            Asked::Toggle(id) => {
                // Al reemplazar se elige uno solo: el anterior deja de estarlo.
                if self.draft.is_replacing() && !self.draft.holds(id) {
                    let old: Vec<ResourceId> =
                        self.draft.items().iter().copied().filter(|x| !self.draft.is_replaced(*x)).collect();
                    old.into_iter().for_each(|x| self.draft.toggle(x));
                }
                self.draft.toggle(id);
                if self.only_marked {
                    self.visible = None;
                }
            }
            Asked::Choose(id) => {
                let before = self.draft.target();
                self.draft.choose(Some(id));
                // El que se iba a conservar queda como otro cualquiera.
                if let Some(b) = before.filter(|b| *b != id && self.active == Some(id)) {
                    self.active = Some(b);
                }
                self.look(s);
            }
            Asked::Include(id, on) => {
                self.draft.include(id, on);
                self.look(s);
            }
            Asked::Accept(id, on) => {
                self.draft.accept(id, on);
                self.look(s);
            }
            Asked::Next => {
                self.step = Step::Keep;
                self.propose(s);
            }
            Asked::Back => {
                self.step = Step::Mark;
                self.review = None;
                self.draft.choose(None);
                self.read(s);
            }
            Asked::Finish | Asked::Cancel => {}
        }
    }
}

/// Lo que se ve de un recurso en la lista.
fn cells(doc: &ProjectDocument, r: &Resource) -> [String; COLUMNS.len()] {
    [
        r.code.clone(),
        r.description.clone(),
        r.kind.label().into(),
        r.unit.clone(),
        price(doc, r.price.as_ref()),
        date(r),
        r.status.label().into(),
    ]
}

fn price(doc: &ProjectDocument, p: Option<&CapturedPrice>) -> String {
    exact_price(p, &doc.catalog.currencies, &doc.info.rounding)
}

fn date(r: &Resource) -> String {
    r.price.map_or(String::new(), |p| p.date.format("%d/%m/%Y").to_string())
}

/// Un importe en la moneda de la obra, con todos sus decimales.
fn money(doc: &ProjectDocument, m: Money) -> String {
    let c = &doc.catalog.currencies.national;
    format!("{} {}", c.format(m, m.0.normalize().scale().max(2), doc.info.rounding.strategy), c.code)
}

fn part_name(p: CostPart) -> &'static str {
    match p {
        CostPart::National => "costo nacional",
        CostPart::Foreign => "costo extranjero",
    }
}

/// Una parte del precio con su importe: «costo extranjero de US$2.30 USD».
fn part(doc: &ProjectDocument, r: &Resource, p: CostPart) -> String {
    let only = r.price.map(|x| match p {
        CostPart::National => CapturedPrice { foreign: None, ..x },
        CostPart::Foreign => CapturedPrice { national: None, ..x },
    });
    format!("{} de {}", part_name(p), price(doc, only.as_ref()))
}

impl NeoApp {
    /// Abre «Homologar recursos» con esos ya marcados. Con dos o más se pasa a elegir cuál
    /// se conserva.
    pub fn open_merge(&mut self, ids: &[ResourceId]) {
        let Some(s) = self.session.as_ref() else { return };
        let get = |id: &ResourceId| s.doc().catalog.resources.get(*id);
        if let [one] = ids
            && let Some(r) = get(one).filter(|r| r.status == ResourceStatus::Merged)
        {
            let by = s.doc().catalog.replacement_text(r).unwrap_or_default();
            self.log.info(format!("«{}» ya está homologado: {by}. Para cambiarlo, revierta esa homologación.", r.code));
            return;
        }
        let step = if ids.len() > 1 { Step::Keep } else { Step::Mark };
        self.dialogs.merge = Some(MergeDialog::new(Draft::new(ids.iter().copied(), true), step, true, s));
    }

    /// Los de un grupo de «Duplicados posibles»: ninguno empieza marcado.
    pub fn open_merge_possible(&mut self, ids: &[ResourceId]) {
        let Some(s) = self.session.as_ref() else { return };
        self.dialogs.merge = Some(MergeDialog::new(Draft::new(ids.iter().copied(), false), Step::Keep, false, s));
    }

    /// Reemplazar esos por otro, que se elige en la lista.
    pub fn open_replace(&mut self, ids: &[ResourceId]) {
        let Some(s) = self.session.as_ref() else { return };
        self.dialogs.merge = Some(MergeDialog::new(Draft::replacing(ids), Step::Mark, true, s));
    }

    /// Pide revertir la homologación en la que se sustituyó ese recurso.
    pub fn open_revert(&mut self, id: ResourceId) {
        let Some(s) = self.session.as_ref() else { return };
        if s.doc().catalog.merges.live_of_source(id).is_some() {
            self.dialogs.revert = Some(RevertDialog { id, note: None });
        }
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    homologate(app, ctx);
    revert(app, ctx);
}

fn homologate(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.merge.take() else { return };
    let Some(s) = app.session.as_ref() else { return };
    let pal = app.palette;
    d.changed(s);
    let screen = ctx.content_rect().size();
    let mut asked = None;
    let title = if d.draft.is_replacing() { "Reemplazar por otro recurso" } else { "Homologar recursos" };
    let esc = modal(ctx, "homologar", title, 1040.0_f32.min(screen.x - 40.0), |ui| match d.step {
        Step::Mark => mark_step(ui, &pal, s, &mut d, screen.y, &mut asked),
        Step::Keep => keep_step(ui, &pal, s, &mut d, screen.y, &mut asked),
    });
    match asked {
        Some(Asked::Cancel) => return,
        Some(Asked::Finish) => {
            if finish(app, &mut d) {
                return;
            }
        }
        Some(a) => d.apply(s, a),
        None if esc => return,
        None => {}
    }
    app.dialogs.merge = Some(d);
}

/// Homologa lo revisado. `false` si no se pudo y la ventana sigue abierta.
fn finish(app: &mut NeoApp, d: &mut MergeDialog) -> bool {
    let Some(cmd) = d.review.as_ref().and_then(|r| d.draft.command(r, Utc::now())) else { return false };
    let label = cmd.label();
    let out: Vec<String> = d.review.iter().flat_map(Review::left_out).map(|r| r.merge.resource.code.clone()).collect();
    match app.try_execute(cmd) {
        Ok(_) => {
            if out.is_empty() {
                app.log.success(format!("{label}. Ctrl+Z para deshacer."));
            } else {
                let codes: Vec<String> = out.iter().map(|c| format!("«{c}»")).collect();
                let verb = if codes.len() == 1 { "Quedó fuera" } else { "Quedaron fuera" };
                app.log.warn(format!("{label}. {verb} {}. Ctrl+Z para deshacer.", some_of(&codes, 6)));
            }
            if let Some(t) = d.draft.target().filter(|_| d.show_after) {
                app.show_copied(&[t]);
            }
            true
        }
        Err(e) => {
            if let Some(s) = app.session.as_ref() {
                d.look(s);
            }
            d.note = Some(format!("No cambió nada: {}", capitalized(&e.to_string())));
            false
        }
    }
}

/// Mueve el renglón elegido con las flechas. Con la barra espaciadora contesta `true`.
pub(super) fn keys(ui: &egui::Ui, rows: &[ResourceId], active: &mut Option<ResourceId>, scroll: &mut bool) -> bool {
    let ctx = ui.ctx();
    if ctx.memory(|m| m.focused().is_some()) || egui::Popup::is_any_open(ctx) || rows.is_empty() {
        return false;
    }
    let pressed = |k| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
    for (k, by) in [(Key::ArrowDown, 1), (Key::ArrowUp, -1), (Key::PageDown, 10), (Key::PageUp, -10)] {
        if pressed(k) {
            let at = active.and_then(|a| rows.iter().position(|r| *r == a));
            let to = at.map_or(0, |at| at.saturating_add_signed(by).min(rows.len() - 1));
            (*active, *scroll) = (Some(rows[to]), true);
        }
    }
    active.is_some_and(|a| rows.contains(&a)) && pressed(Key::Space)
}

pub(super) fn title_cell(ui: &mut egui::Ui, pal: &Palette, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).strong().size(11.5).color(pal.text_muted)).truncate());
}

fn mark_step(
    ui: &mut egui::Ui,
    pal: &Palette,
    s: &Session,
    d: &mut MergeDialog,
    screen: f32,
    asked: &mut Option<Asked>,
) {
    let doc = s.doc();
    let text = if d.draft.is_replacing() {
        let codes: Vec<String> = d
            .draft
            .items()
            .iter()
            .filter(|id| d.draft.is_replaced(**id))
            .filter_map(|id| doc.catalog.resources.get(*id))
            .map(|r| format!("«{}»", r.code))
            .collect();
        format!("Seleccione el recurso que va a reemplazar a {}", some_of(&codes, 6))
    } else {
        "Seleccione los recursos que desea homologar".into()
    };
    ui.label(text);
    ui.add_space(4.0);
    d.visible();
    let rows: Vec<ResourceId> = d.visible.iter().flatten().map(|i| d.list[*i].id).collect();
    if keys(ui, &rows, &mut d.active, &mut d.scroll) {
        *asked = d.active.map(Asked::Toggle);
    }
    let scroll = std::mem::take(&mut d.scroll).then(|| rows.iter().position(|id| Some(*id) == d.active)).flatten();
    let mut filtered = false;
    let mut picked = None;
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt("homologar_lista")
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .sense(Sense::click())
            .auto_shrink([false, false])
            .max_scroll_height((screen - 330.0).clamp(140.0, 420.0));
        if let Some(at) = scroll {
            t = t.scroll_to_row(at, None);
        }
        t.column(Column::exact(58.0))
            .column(Column::initial(120.0).at_least(70.0).resizable(true).clip(true))
            .column(Column::remainder().at_least(150.0).clip(true))
            .column(Column::initial(96.0).at_least(60.0).resizable(true).clip(true))
            .column(Column::initial(60.0).at_least(44.0).resizable(true).clip(true))
            .column(Column::initial(140.0).at_least(80.0).resizable(true).clip(true))
            .column(Column::exact(78.0).clip(true))
            .column(Column::exact(66.0).clip(true))
            .header(46.0, |mut h| {
                h.col(|ui| drop(ui.vertical(|ui| title_cell(ui, pal, "Selección"))));
                for (i, title) in COLUMNS.into_iter().enumerate() {
                    h.col(|ui| {
                        ui.vertical(|ui| {
                            title_cell(ui, pal, title);
                            let hint = if i < 2 { "Filtrar" } else { "" };
                            let edit = egui::TextEdit::singleline(&mut d.filters[i])
                                .id(egui::Id::unique(("homologar_filtro", i)))
                                .hint_text(hint)
                                .desired_width(f32::INFINITY);
                            let r = ui.add(edit).on_hover_text(format!("Los que contienen esto en {title}"));
                            mark(ui.ctx(), format!("homologar.filtro.{title}"), r.rect);
                            filtered |= r.changed();
                        });
                    });
                }
            })
            .body(|body| {
                body.rows(ROW_H, rows.len(), |mut row| {
                    let id = rows[row.index()];
                    let Some(r) = doc.catalog.resources.get(id) else { return };
                    row.set_selected(Some(id) == d.active);
                    let mut clicked = false;
                    row.col(|ui| {
                        let mut on = d.draft.holds(id);
                        let fixed = d.draft.is_replaced(id);
                        let c = ui.add_enabled(!fixed, egui::Checkbox::without_text(&mut on));
                        mark(ui.ctx(), format!("homologar.marca.{}", r.code), c.rect);
                        if c.changed() {
                            *asked = Some(Asked::Toggle(id));
                        }
                        c.on_disabled_hover_text("Es el que se va a reemplazar");
                    });
                    for t in cells(doc, r) {
                        clicked |= row.col(|ui| drop(ui.add(egui::Label::new(t).truncate()))).1.clicked();
                    }
                    let resp = row.response();
                    mark(&resp.ctx, format!("homologar.fila.{}", r.code), resp.rect);
                    if clicked || resp.clicked() {
                        picked = Some(id);
                    }
                });
            });
    });
    if rows.is_empty() {
        let r = ui.label(RichText::new("Ninguno con esos filtros.").color(pal.text_muted));
        mark(ui.ctx(), "homologar.ninguno", r.rect);
    }
    d.active = picked.or(d.active);
    let active: Vec<String> = d
        .filters
        .iter()
        .zip(COLUMNS)
        .filter(|(f, _)| !f.trim().is_empty())
        .map(|(f, c)| format!("{c} contiene «{}»", f.trim()))
        .collect();
    ui.separator();
    ui.horizontal(|ui| {
        let r = ui.checkbox(&mut d.only_marked, format!("Ver solo los marcados ({})", d.draft.items().len()));
        mark(ui.ctx(), "homologar.solo_marcados", r.rect);
        filtered |= r.changed();
        ui.separator();
        if active.is_empty() {
            ui.label(RichText::new(format!("{} recursos, sin filtros", rows.len())).color(pal.text_muted));
        } else {
            let r = ui.small_button("Quitar filtros");
            mark(ui.ctx(), "homologar.quitar_filtros", r.rect);
            if r.clicked() {
                d.filters = Default::default();
                filtered = true;
            }
            let text = format!("{} de {}: {}", rows.len(), d.list.len(), active.join(" y "));
            ui.add(egui::Label::new(RichText::new(text).color(pal.text_muted)).truncate());
        }
    });
    if filtered {
        d.visible = None;
    }
    show_note(ui, pal, d);
    footer(ui, |ui| {
        let r = ui.add_enabled(d.lacks().is_none(), egui::Button::new(RichText::new("Siguiente").strong()));
        mark(ui.ctx(), "homologar.siguiente", r.rect);
        if r.clicked() {
            *asked = Some(Asked::Next);
        }
        ui.add_enabled(false, egui::Button::new("Atrás"));
        cancel(ui, asked);
        if let Some(why) = d.lacks() {
            ui.label(RichText::new(why).small().color(pal.text_muted));
        }
    });
}

fn show_note(ui: &mut egui::Ui, pal: &Palette, d: &MergeDialog) {
    if let Some(n) = &d.note {
        let r = ui.label(RichText::new(n).color(pal.warn));
        mark(ui.ctx(), "homologar.nota", r.rect);
    }
}

fn footer(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(6.0);
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), add);
}

fn cancel(ui: &mut egui::Ui, asked: &mut Option<Asked>) {
    let r = ui.button("Cancelar");
    mark(ui.ctx(), "homologar.cancelar", r.rect);
    if r.on_hover_text("Cierra sin cambiar nada (Esc)").clicked() {
        *asked = Some(Asked::Cancel);
    }
}

/// «A», «B» y 3 más.
fn some_of(names: &[String], most: usize) -> String {
    let more = names.len().saturating_sub(most);
    let shown = &names[..names.len() - more];
    match (shown, more) {
        (all, n) if n > 0 => format!("{} y {n} más", all.join(", ")),
        ([start @ .., last], _) if !start.is_empty() => format!("{} y {last}", start.join(", ")),
        (all, _) => all.join(""),
    }
}

/// Qué pasa con un recurso de la lista, en pocas palabras.
fn outcome(doc: &ProjectDocument, d: &MergeDialog, id: ResourceId, pal: &Palette) -> (String, egui::Color32) {
    if d.draft.target() == Some(id) {
        return ("Se conserva".into(), pal.accent);
    }
    let Some(row) = row_of(d, id) else { return ("Elija cuál se conserva".into(), pal.text_muted) };
    if let Some(why) = &row.merge.block {
        return (format!("No se puede: {why}"), pal.error);
    }
    if row.waits() {
        let set = &doc.catalog.currencies;
        let code = |p: &CostPart| match p {
            CostPart::National => set.national.code.clone(),
            CostPart::Foreign => set.foreign.as_ref().map(|c| c.code.clone()).unwrap_or_default(),
        };
        let parts = row.merge.missing.iter().map(code).collect::<Vec<_>>().join(" y ");
        return (format!("Falta aceptar su costo en {parts}"), pal.warn);
    }
    if row.acts() { ("Se sustituye".into(), pal.text) } else { ("Sin marcar: queda igual".into(), pal.text_muted) }
}

fn row_of(d: &MergeDialog, id: ResourceId) -> Option<&DraftRow> {
    d.review.as_ref()?.rows.iter().find(|r| r.merge.resource.id == id)
}

fn keep_step(
    ui: &mut egui::Ui,
    pal: &Palette,
    s: &Session,
    d: &mut MergeDialog,
    screen: f32,
    asked: &mut Option<Asked>,
) {
    let doc = s.doc();
    ui.label("Seleccione el recurso que desea conservar");
    if let Some(t) = d.proposal_text(doc) {
        let r = ui.label(RichText::new(t).small().color(pal.text_muted));
        mark(ui.ctx(), "homologar.propuesta", r.rect);
    }
    ui.add_space(4.0);
    let items = d.draft.items().to_vec();
    let space = keys(ui, &items, &mut d.active, &mut d.scroll);
    if let Some(id) = d.active.filter(|id| space && row_of(d, *id).is_some_and(|r| r.merge.block.is_none())) {
        *asked = Some(Asked::Include(id, !d.draft.is_included(id)));
    }
    keep_table(ui, pal, doc, d, &items, screen, asked);
    ui.separator();
    let height = (screen - 430.0).clamp(130.0, 260.0);
    detail_area(ui, "homologar_detalle", height, height.min(170.0), |ui| details(ui, pal, s, d, asked));
    ui.separator();
    let text = "Al que se conserva no se le agrega nada de los demás: cada uno guarda su precio, historial, \
                cotizaciones, proveedor, familia, documentos, campos, fórmulas y liga con la biblioteca, y se puede consultar. \
                La homologación se puede revertir, aun después de guardar.";
    ui.label(RichText::new(text).small().color(pal.text_muted));
    show_note(ui, pal, d);
    let r = ui.label(RichText::new(&d.summary).strong());
    mark(ui.ctx(), "homologar.resumen", r.rect);
    footer(ui, |ui| {
        let r = ui.add_enabled(d.ready, egui::Button::new(RichText::new("Terminar").strong()));
        mark(ui.ctx(), "homologar.terminar", r.rect);
        if r.on_hover_text("Todo junto se deshace con un Ctrl+Z").clicked() {
            *asked = Some(Asked::Finish);
        }
        let r = ui.button("Atrás");
        mark(ui.ctx(), "homologar.atras", r.rect);
        if r.clicked() {
            *asked = Some(Asked::Back);
        }
        cancel(ui, asked);
    });
}

fn keep_table(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    d: &mut MergeDialog,
    items: &[ResourceId],
    screen: f32,
    asked: &mut Option<Asked>,
) {
    let c = &doc.catalog;
    let target = d.draft.target().and_then(|t| c.resources.get(t));
    let shown = d.active.and_then(|a| c.resources.get(a)).filter(|a| target.is_some_and(|t| t.id != a.id));
    let scroll = std::mem::take(&mut d.scroll).then(|| items.iter().position(|id| Some(*id) == d.active)).flatten();
    let mut picked = None;
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt("homologar_conservar")
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .sense(Sense::click())
            .auto_shrink([false, true])
            .min_scrolled_height(60.0)
            .max_scroll_height((screen - 470.0).clamp(80.0, 200.0 + (screen - 728.0).clamp(0.0, 120.0)));
        if let Some(at) = scroll {
            t = t.scroll_to_row(at, None);
        }
        t.column(Column::exact(60.0))
            .column(Column::exact(58.0))
            .column(Column::initial(110.0).at_least(60.0).resizable(true).clip(true))
            .column(Column::remainder().at_least(140.0).clip(true))
            .column(Column::initial(76.0).at_least(50.0).resizable(true).clip(true))
            .column(Column::initial(50.0).at_least(40.0).resizable(true).clip(true))
            .column(Column::initial(120.0).at_least(80.0).resizable(true).clip(true))
            .column(Column::exact(76.0).clip(true))
            .column(Column::initial(160.0).at_least(100.0).resizable(true).clip(true))
            .header(20.0, |mut h| {
                for t in
                    ["Conservar", "Sustituir", "Clave", "Descripción", "Tipo", "Unidad", "Precio", "Fecha", "Qué pasa"]
                {
                    h.col(|ui| title_cell(ui, pal, t));
                }
            })
            .body(|body| {
                let heights: Vec<f32> = items.iter().map(|id| ROW_H + NOTICE_H * d.notices(*id).len() as f32).collect();
                body.heterogeneous_rows(heights.into_iter(), |mut row| {
                    let id = items[row.index()];
                    let Some(r) = c.resources.get(id) else { return };
                    row.set_selected(Some(id) == d.active);
                    let kept = d.draft.target() == Some(id);
                    row.col(|ui| {
                        let why = d.draft.target_block(c, id);
                        let b = ui.add_enabled(why.is_none(), egui::RadioButton::new(kept, ""));
                        mark(ui.ctx(), format!("homologar.conserva.{}", r.code), b.rect);
                        if b.clicked() && !kept {
                            *asked = Some(Asked::Choose(id));
                        }
                        b.on_disabled_hover_text(capitalized(&why.unwrap_or_default()));
                    });
                    row.col(|ui| {
                        if kept {
                            return;
                        }
                        let block = row_of(d, id).and_then(|r| r.merge.block.clone());
                        let mut on = d.draft.is_included(id) && block.is_none();
                        let b = ui.add_enabled(block.is_none(), egui::Checkbox::without_text(&mut on));
                        mark(ui.ctx(), format!("homologar.sustituye.{}", r.code), b.rect);
                        if b.changed() {
                            *asked = Some(Asked::Include(id, on));
                        }
                        b.on_disabled_hover_text(capitalized(&block.unwrap_or_default()));
                    });
                    // Lo distinto se resalta frente al que se conserva; en él, frente al elegido.
                    let marks = match (target, shown) {
                        (Some(t), Some(a)) if kept => duplicates::compare(c, t, a).marks[0].clone(),
                        (Some(t), _) if !kept => duplicates::compare(c, t, r).marks[1].clone(),
                        _ => Vec::new(),
                    };
                    let mut clicked = row.col(|ui| drop(ui.add(egui::Label::new(&r.code).truncate()))).1.clicked();
                    let told = row.col(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            if !d.notices(id).is_empty() {
                                ui.add_space(3.0);
                            }
                            description(ui, &r.description, &marks, pal);
                            for (i, n) in d.notices(id).iter().enumerate() {
                                let color = if n.serious { pal.warn } else { pal.text_muted };
                                let text = RichText::new(&n.text).size(11.0).color(color);
                                let l = ui.add(egui::Label::new(text).truncate());
                                mark(ui.ctx(), format!("homologar.aviso.{}.{i}", r.code), l.rect);
                            }
                        });
                    });
                    clicked |= told.1.clicked();
                    let mut cell = |t: egui::WidgetText| {
                        clicked |= row.col(|ui| drop(ui.add(egui::Label::new(t).truncate()))).1.clicked();
                    };
                    cell(r.kind.label().into());
                    cell(r.unit.as_str().into());
                    cell(price(doc, r.price.as_ref()).into());
                    cell(date(r).into());
                    let (text, color) = outcome(doc, d, id, pal);
                    cell(RichText::new(text).color(color).into());
                    let resp = row.response();
                    mark(&resp.ctx, format!("homologar.renglon.{}", r.code), resp.rect);
                    if clicked || resp.clicked() {
                        picked = Some(id);
                    }
                });
            });
    });
    d.active = picked.or(d.active);
}

/// El elegido frente al que se conserva: precios completos, costo, diferencias y lo que hay
/// que aceptar.
fn details(ui: &mut egui::Ui, pal: &Palette, s: &Session, d: &MergeDialog, asked: &mut Option<Asked>) {
    let doc = s.doc();
    let get = |id: ResourceId| doc.catalog.resources.get(id);
    let Some(target) = d.draft.target().and_then(get) else {
        ui.label(RichText::new("Elija cuál se conserva para ver lo que cambiaría.").color(pal.text_muted));
        return;
    };
    let row = d.active.filter(|a| *a != target.id).and_then(|a| row_of(d, a));
    let other = row.map(|r| &r.merge);
    if let Some(why) = d.review.as_ref().and_then(|r| r.preview.block.as_ref()) {
        ui.label(RichText::new(capitalized(why)).color(pal.error));
    }
    if let Some(why) = other.and_then(|r| r.block.as_ref()) {
        let r = ui.label(RichText::new(capitalized(why)).color(pal.error));
        mark(ui.ctx(), "homologar.impedimento", r.rect);
    }
    if let Some(row) = row.filter(|r| r.merge.block.is_none()) {
        losses(ui, pal, doc, target, row, asked);
    }
    let cost = |r: &Resource| match s.costs().get(r.id).map(|x| &x.final_cost) {
        Some(Ok(m)) => money(doc, *m),
        _ => "sin costo".into(),
    };
    let note = |r: &Resource| merge::date_proof(&doc.catalog, r).note();
    egui::Grid::new("homologar_datos").num_columns(3).striped(true).spacing([18.0, 4.0]).show(ui, |ui| {
        let title = |ui: &mut egui::Ui, t: String| ui.label(RichText::new(t).strong().size(11.5).color(pal.text_muted));
        title(ui, String::new());
        title(ui, format!("Se conserva «{}»", target.code));
        if let Some(o) = other {
            title(ui, format!("Se compara «{}»", o.resource.code));
        }
        ui.end_row();
        let both = || [Some(target), other.map(|o| &o.resource)].into_iter().flatten();
        ui.label("Precio completo");
        for r in both() {
            ui.label(price(doc, r.price.as_ref()));
        }
        ui.end_row();
        ui.label("Fecha del precio");
        for r in both() {
            ui.vertical(|ui| {
                ui.label(if r.price.is_some() { date(r) } else { "sin precio".into() });
                if let Some(n) = note(r) {
                    let l = ui.label(RichText::new(n).small().color(pal.warn));
                    mark(ui.ctx(), format!("homologar.fecha_sin_comprobar.{}", r.code), l.rect);
                }
            });
        }
        ui.end_row();
        ui.label("Costo final");
        for r in both() {
            ui.label(cost(r));
        }
        ui.end_row();
        if let Some(o) = other {
            let v = duplicates::compare(&doc.catalog, target, &o.resource);
            difference_rows(ui, pal, &v.differences);
        }
    });
    let Some(row) = row else { return };
    let (m, code) = (&row.merge, &row.merge.resource.code);
    if m.block.is_some() {
        return;
    }
    ui.add_space(4.0);
    if m.offers > 0 {
        let text = if m.offers == 1 {
            format!("1 cotización vigente de «{code}» dejaría de contar en el comparativo.")
        } else {
            format!("{} cotizaciones vigentes de «{code}» dejarían de contar en el comparativo.", m.offers)
        };
        let r = ui.label(RichText::new(text).color(pal.warn));
        mark(ui.ctx(), "homologar.cotizaciones", r.rect);
    }
    if let Some(text) = merge::left_out(&doc.catalog, &m.resource) {
        let r = ui.add(egui::Label::new(RichText::new(text).color(pal.warn)).wrap());
        mark(ui.ctx(), "homologar.se_quedan", r.rect);
    }
    uses(ui, doc, m);
}

/// Lo que se perdería del precio: lo que falta se acepta; lo que está en cero solo se avisa.
fn losses(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    target: &Resource,
    row: &DraftRow,
    asked: &mut Option<Asked>,
) {
    let (m, code) = (&row.merge, &row.merge.resource.code);
    if !m.missing.is_empty() {
        let parts: Vec<String> = m.missing.iter().map(|p| part(doc, &m.resource, *p)).collect();
        let text = format!(
            "«{code}» tiene {}, y «{}» no. Donde se use «{code}» ya no contaría.",
            parts.join(" y "),
            target.code
        );
        ui.label(RichText::new(text).color(pal.warn));
        let mut on = row.accepted;
        let r = ui.add_enabled(row.included, egui::Checkbox::new(&mut on, format!("Aceptarlo para «{code}»")));
        mark(ui.ctx(), "homologar.acepto", r.rect);
        if r.changed() {
            *asked = Some(Asked::Accept(m.resource.id, on));
        }
    }
    for p in &m.zeroed {
        let text = format!(
            "«{code}» tiene {}, y en «{}» el {} está en cero.",
            part(doc, &m.resource, *p),
            target.code,
            part_name(*p)
        );
        let r = ui.label(RichText::new(text).color(pal.warn));
        mark(ui.ctx(), "homologar.en_cero", r.rect);
    }
    if !m.missing.is_empty() || !m.zeroed.is_empty() {
        ui.add_space(4.0);
    }
}

fn uses(ui: &mut egui::Ui, doc: &ProjectDocument, m: &MergeRow) {
    let text = match m.uses.len() {
        0 => format!("«{}» no se usa en la obra: no hay nada que mover.", m.resource.code),
        n => format!("Se mueven {n} uso(s) de «{}»: {}.", m.resource.code, before_after(doc, &m.uses)),
    };
    let r = ui.label(text);
    mark(ui.ctx(), "homologar.usos", r.rect);
}

fn before_after(doc: &ProjectDocument, uses: &[MovedUse]) -> String {
    let sum = |f: fn(&MovedUse) -> Option<Money>| uses.iter().map(|u| Some(f(u)?.0)).sum::<Option<_>>().map(Money);
    let show = |m: Option<Money>| m.map_or("importe sin calcular".into(), |m| money(doc, m));
    format!("de {} a {}", show(sum(|u| u.before)), show(sum(|u| u.after)))
}

fn effect(doc: &ProjectDocument, uses: usize, m: Option<Money>) -> String {
    match m {
        _ if uses == 0 => "Ninguno se usa en la obra: el costo directo no cambia.".into(),
        None => "El cambio en el costo directo no se puede calcular.".into(),
        Some(m) if m.is_zero() => "El costo directo no cambia.".into(),
        Some(m) if m.0.is_sign_negative() => format!("El costo directo baja {}.", money(doc, Money(-m.0))),
        Some(m) => format!("El costo directo sube {}.", money(doc, m)),
    }
}

fn summary(doc: &ProjectDocument, d: &MergeDialog) -> String {
    let (Some(r), Some(t)) = (&d.review, d.draft.target().and_then(|t| doc.catalog.resources.get(t))) else {
        return "Elija cuál se conserva.".into();
    };
    let acts: Vec<&DraftRow> = r.rows.iter().filter(|x| x.acts()).collect();
    let codes = |rows: &[&DraftRow]| {
        let all: Vec<String> = rows.iter().map(|x| format!("«{}»", x.merge.resource.code)).collect();
        some_of(&all, 4)
    };
    let waits: Vec<&DraftRow> = r.rows.iter().filter(|x| x.waits()).collect();
    let mut out = match acts.len() {
        0 if waits.is_empty() => return "Marque en «Sustituir» los que son el mismo recurso.".into(),
        0 => String::new(),
        n => {
            let verb = if n == 1 { "se sustituye" } else { "se sustituyen" };
            let used = acts.iter().map(|x| x.merge.uses.len()).sum();
            let effect = effect(doc, used, d.draft.effect(r));
            format!("Se conserva «{}» y {verb} {}. {effect} ", t.code, codes(&acts))
        }
    };
    let count = |f: &dyn Fn(&MergeRow) -> bool| acts.iter().filter(|x| f(&x.merge)).count();
    let told: Vec<String> = [
        (count(&|m| !m.zeroed.is_empty()), "con un costo que quedaría en cero"),
        (count(&|m| !m.missing.is_empty()), "con un costo que ya no contaría"),
        (count(&MergeRow::differs), "con datos distintos"),
        (count(&|m| m.proof.note().is_some()), "con fecha sin comprobar"),
        (count(&|m| m.offers > 0), "con cotizaciones que dejan de contar"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, what)| format!("{n} {what}"))
    .collect();
    if !told.is_empty() {
        out += &format!("Revise antes de terminar: {}. ", told.join(", "));
    }
    if !waits.is_empty() {
        let verb = if waits.len() == 1 { "se queda" } else { "se quedan" };
        out += &format!(
            "{} {verb} fuera mientras no acepte lo que se pierde de su precio: elija su renglón.",
            codes(&waits)
        );
    }
    out.trim_end().into()
}

/// «Revertir homologación».
pub struct RevertDialog {
    /// Uno de los sustituidos; se revierte la homologación completa.
    pub id: ResourceId,
    note: Option<String>,
}

fn revert(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.revert.take() else { return };
    let Some(s) = app.session.as_ref() else { return };
    let (doc, pal) = (s.doc(), app.palette);
    // Si mientras tanto ya se revirtió, no queda nada que preguntar.
    let Some(v) = merge::revert_preview(doc, s.usage(), s.costs(), d.id) else { return };
    let mut answer = None;
    let esc = modal(ctx, "revertir_homologacion", "Revertir homologación", 560.0, |ui| {
        let when = v.merged_at.with_timezone(&chrono::Local).format("%d/%m/%Y");
        ui.label(format!("Estos se sustituyeron por «{}» el {when} y regresan juntos:", v.target.code));
        ui.add_space(4.0);
        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
            for x in &v.rows {
                let r =
                    ui.add(egui::Label::new(format!("{} · {}", x.resource.code, x.resource.description)).truncate());
                mark(ui.ctx(), format!("revertir.{}", x.resource.code), r.rect);
                let back = format!("Regresa como {}", x.back_to.label().to_lowercase());
                let text = match x.uses.len() {
                    0 => format!("{back}."),
                    n => format!("{back} y recupera {n} uso(s): {}.", before_after(doc, &x.uses)),
                };
                ui.label(RichText::new(text).small().color(pal.text_muted));
                if let Some(why) = clash(&doc.catalog, &x.resource) {
                    ui.label(RichText::new(why).small().color(pal.warn));
                }
                ui.add_space(3.0);
            }
        });
        ui.separator();
        let used = v.rows.iter().map(|r| r.uses.len()).sum();
        ui.label(RichText::new(effect(doc, used, v.effect())).strong());
        let text = format!("«{}» queda como está. El registro de la homologación se conserva.", v.target.code);
        ui.label(RichText::new(text).small().color(pal.text_muted));
        if let Some(n) = &d.note {
            let r = ui.label(RichText::new(n).color(pal.error));
            mark(ui.ctx(), "revertir.nota", r.rect);
        }
        answer = buttons(ui, "revertir_homologacion", "Revertir", true);
    });
    match answer {
        Some(true) => {
            let cmd = neodapus_app::Command::RevertMerge { id: v.id, at: Utc::now() };
            match app.try_execute(cmd) {
                Ok(_) => {
                    let ids: Vec<ResourceId> = v.rows.iter().map(|r| r.resource.id).collect();
                    app.log.success(format!("Revertir homologación: {} recurso(s). Ctrl+Z para deshacer.", ids.len()));
                    app.show_copied(&ids);
                }
                Err(e) => {
                    d.note = Some(format!("No cambió nada: {}", capitalized(&e.to_string())));
                    app.dialogs.revert = Some(d);
                }
            }
        }
        Some(false) => {}
        None if esc => {}
        None => app.dialogs.revert = Some(d),
    }
}

/// Aviso si otro recurso vigente usa hoy su clave.
fn clash(c: &Catalog, r: &Resource) -> Option<String> {
    let same = c.resources.same_code(r.id).into_iter().filter_map(|id| c.resources.get(id));
    same.into_iter()
        .any(|x| x.status != ResourceStatus::Merged)
        .then(|| format!("Otro recurso ya tiene la clave «{}»: quedaría repetida.", r.code))
}
