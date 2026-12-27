//! «Duplicados posibles» (`docs/PLAN_M1.2.7.md`, decisión 1; diseño §6.7): los grupos que se
//! encontraron, por qué se juntaron y en qué se distinguen. No cambia nada.
//!
//! La búsqueda corre en segundo plano y Esc la detiene. Mientras tanto se puede seguir
//! trabajando en las demás vistas.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::text::LayoutJob;
use egui::{Align, Key, Layout, RichText, Sense, TextFormat};
use egui_extras::{Column, TableBuilder};
use neodapus_app::ViewId;
use neodapus_app::duplicates::{self, Comparison, Difference, Found, Group, PERCENT, PERCENTS, Progress, Reason};
use neodapus_domain::{Catalog, Resource, ResourceId, ResourceKind, ResourceStatus};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::script::mark;
use crate::theme::Palette;

const ROW_H: f32 = 22.0;

/// Una búsqueda en curso. Si se deja de usar, se detiene.
pub struct Running {
    progress: Arc<Progress>,
    answer: Arc<Mutex<Option<Answer>>>,
    pub started: Instant,
    /// Cuándo se pidió detenerla.
    stopped: Option<Instant>,
    revision: u64,
}

struct Answer {
    found: Option<Found>,
    at: Instant,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}

/// Cómo quedó la última búsqueda.
#[derive(Clone, Debug, Default)]
pub enum Outcome {
    #[default]
    None,
    /// Se detuvo antes de terminar, en ese momento.
    Stopped(Instant),
    /// Terminó, y tardó eso.
    Done(Duration),
}

pub struct DuplicatesState {
    /// Lo escrito en «Parecido».
    pub percent: String,
    problem: Option<String>,
    pub running: Option<Running>,
    pub outcome: Outcome,
    pub found: Option<Found>,
    /// El catálogo en que se buscó.
    revision: u64,
    /// Se ven los que tienen otra unidad.
    pub apart: bool,
    kind: Option<ResourceKind>,
    reason: Option<Reason>,
    /// Grupo elegido, en la lista que se ve completa.
    pub active: usize,
    /// El que se compara con el primero.
    pub member: usize,
    scroll: bool,
    /// Los demás parecidos al elegido, para no buscarlos en cada cuadro.
    others: Option<(ResourceId, Vec<ResourceId>)>,
}

impl Default for DuplicatesState {
    fn default() -> Self {
        Self {
            percent: PERCENT.to_string(),
            problem: None,
            running: None,
            outcome: Outcome::None,
            found: None,
            revision: 0,
            apart: false,
            kind: None,
            reason: None,
            active: 0,
            member: 1,
            scroll: false,
            others: None,
        }
    }
}

impl DuplicatesState {
    fn groups(&self) -> &[Group] {
        self.found.as_ref().map_or(&[], |f| if self.apart { &f.apart } else { &f.groups })
    }

    /// Los que se ven con los filtros.
    fn visible(&self) -> Vec<usize> {
        let shown =
            |g: &Group| self.kind.is_none_or(|k| k == g.kind) && self.reason.is_none_or(|r| g.reasons.contains(&r));
        self.groups().iter().enumerate().filter(|(_, g)| shown(g)).map(|(i, _)| i).collect()
    }

    fn select(&mut self, group: usize) {
        (self.active, self.member, self.scroll) = (group, 1, true);
    }

    /// Detiene la búsqueda en curso. No queda ningún resultado.
    pub fn stop(&mut self) {
        if let Some(r) = self.running.as_mut().filter(|r| r.stopped.is_none()) {
            r.progress.cancel();
            r.stopped = Some(Instant::now());
        }
    }

    pub fn is_stopping(&self) -> bool {
        self.running.as_ref().is_some_and(|r| r.stopped.is_some())
    }

    pub fn fraction(&self) -> Option<f32> {
        self.running.as_ref().map(|r| r.progress.fraction())
    }

    /// Recoge lo que terminó.
    fn poll(&mut self) {
        let Some(r) = &self.running else { return };
        let Some(answer) = r.answer.lock().ok().and_then(|mut a| a.take()) else { return };
        // Si se pidió detenerla, no se enseña nada aunque haya alcanzado a terminar.
        match (answer.found, r.stopped) {
            (Some(found), None) => {
                self.outcome = Outcome::Done(answer.at.duration_since(r.started));
                self.revision = r.revision;
                self.apart = found.groups.is_empty() && !found.apart.is_empty();
                self.found = Some(found);
                self.select(0);
            }
            _ => self.outcome = Outcome::Stopped(answer.at),
        }
        self.running = None;
    }
}

impl NeoApp {
    /// Busca con el parecido escrito. Lo que se veía se quita: es de otra búsqueda.
    pub fn find_duplicates(&mut self, ctx: &egui::Context) {
        let Some(s) = self.session.as_ref() else { return };
        let st = &mut self.views.duplicates;
        let percent = match duplicates::read_percent(&st.percent) {
            Ok(p) => p,
            Err(e) => {
                st.problem = Some(e);
                return;
            }
        };
        let old = st.found.take();
        (st.problem, st.others, st.outcome) = (None, None, Outcome::None);
        st.percent = percent.to_string();
        let (progress, answer) = (Arc::new(Progress::default()), Arc::new(Mutex::new(None)));
        let started = Instant::now();
        let items = duplicates::items(&s.doc().catalog);
        let (own, tell, ctx) = (progress.clone(), answer.clone(), ctx.clone());
        std::thread::spawn(move || {
            // Lo de la búsqueda anterior se suelta aquí, para no detener la ventana.
            drop(old);
            let found = duplicates::find(items, percent, &own);
            if let Ok(mut a) = tell.lock() {
                *a = Some(Answer { found, at: Instant::now() });
            }
            ctx.request_repaint();
        });
        // La anterior, si la había, se detiene sola.
        st.running = Some(Running { progress, answer, started, stopped: None, revision: s.revision() });
    }

    /// Se llama en cada cuadro, esté o no a la vista.
    pub fn poll_duplicates(&mut self, ctx: &egui::Context) {
        self.views.duplicates.poll();
        if self.views.duplicates.running.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    // Al abrirla se busca de una vez con el valor inicial.
    let st = &app.views.duplicates;
    if st.running.is_none() && st.found.is_none() && matches!(st.outcome, Outcome::None) && st.problem.is_none() {
        app.find_duplicates(&ctx);
    }
    let mine =
        app.focused_view == Some(ViewId::Duplicates) && !app.dialogs.covers_lists() && !egui::Popup::is_any_open(&ctx);
    if mine && app.views.duplicates.running.is_some() && ctx.input(|i| i.key_pressed(Key::Escape)) {
        app.views.duplicates.stop();
    }
    if top(app, ui) {
        app.find_duplicates(&ctx);
    }
    let pal = app.palette;
    let NeoApp { session, views, queue, .. } = app;
    let (Some(s), st) = (session.as_ref(), &mut views.duplicates) else { return };
    ui.separator();
    if let Some(done) = st.fraction() {
        ui.add_space(12.0);
        let stopping = st.is_stopping();
        let text = if stopping { "Deteniendo la búsqueda…" } else { "Buscando duplicados posibles…" };
        ui.label(text);
        let bar = egui::ProgressBar::new(done).desired_width(320.0).show_percentage();
        let r = ui.add(bar);
        mark(&ctx, "duplicados.avance", r.rect);
        let r = ui.add_enabled(!stopping, egui::Button::new("Detener (Esc)"));
        mark(&ctx, "duplicados.detener", r.rect);
        if r.clicked() {
            st.stop();
        }
        ui.label(RichText::new("Puede seguir trabajando en las demás vistas.").small().color(pal.text_muted));
        return;
    }
    if matches!(st.outcome, Outcome::Stopped(_)) {
        let r = ui.label("La búsqueda se detuvo y no hay resultados. Presione Buscar para empezar otra vez.");
        mark(&ctx, "duplicados.detenida", r.rect);
        return;
    }
    let catalog = &s.doc().catalog;
    if st.found.is_none() {
        return;
    }
    if st.revision != s.revision() {
        let text = "Hubo cambios después de esta búsqueda. Presione Buscar para verla al día.";
        let r = ui.label(RichText::new(text).color(pal.warn));
        mark(&ctx, "duplicados.cambio", r.rect);
    }
    if st.apart {
        let text = "Coinciden, pero su unidad es distinta. No se pueden homologar: corrija la clave o la unidad de los que \
                    estén mal.";
        ui.label(RichText::new(text).color(pal.text_muted));
    }
    let visible = st.visible();
    if visible.is_empty() {
        let text = if st.groups().is_empty() { "No se encontró ninguno." } else { "Ninguno con ese filtro." };
        let r = ui.label(text);
        mark(&ctx, "duplicados.ninguno", r.rect);
        return;
    }
    if !visible.contains(&st.active) {
        st.select(visible[0]);
    }
    let free = mine && ctx.memory(|m| m.focused().is_none());
    for (k, by) in [(Key::ArrowDown, 1), (Key::ArrowUp, -1)] {
        if free
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k))
            && let Some(at) = visible.iter().position(|i| *i == st.active)
        {
            st.select(visible[at.saturating_add_signed(by).min(visible.len() - 1)]);
        }
    }
    let height = ui.available_height();
    list(ui, &pal, catalog, st, &visible, (height * 0.36).max(70.0));
    ui.separator();
    detail(ui, &pal, catalog, st, queue);
}

/// El parecido, qué se ve y los filtros. `true` si se pide buscar.
fn top(app: &mut NeoApp, ui: &mut egui::Ui) -> bool {
    let pal = app.palette;
    let st = &mut app.views.duplicates;
    let mut search = false;
    ui.horizontal_wrapped(|ui| {
        ui.label("Parecido");
        let tip = format!(
            "Cuántas palabras comparten las descripciones, de {} a {} %. Siempre abre en {PERCENT} % y no se guarda",
            PERCENTS.start(),
            PERCENTS.end()
        );
        let r = ui.add(egui::TextEdit::singleline(&mut st.percent).desired_width(34.0)).on_hover_text(tip);
        mark(ui.ctx(), "duplicados.parecido", r.rect);
        search |= r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        ui.label("%");
        let r = ui.button("Buscar");
        mark(ui.ctx(), "duplicados.buscar", r.rect);
        search |= r.clicked();
        let Some(f) = &st.found else { return };
        ui.separator();
        let mut change = None;
        for (apart, key, label, n) in
            [(false, "posibles", "Posibles", f.groups.len()), (true, "otra_unidad", "Con otra unidad", f.apart.len())]
        {
            let r = ui.selectable_label(st.apart == apart, format!("{label} ({n})"));
            mark(ui.ctx(), format!("duplicados.{key}"), r.rect);
            if r.clicked() {
                change = Some(apart);
            }
        }
        if let Some(a) = change.filter(|a| *a != st.apart) {
            st.apart = a;
            st.select(0);
        }
        ui.separator();
        let any = "Todos los catálogos";
        let r = egui::ComboBox::from_id_salt("duplicados_catalogo")
            .selected_text(st.kind.map_or(any, ResourceKind::catalog_label))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut st.kind, None, any);
                for k in ResourceKind::ALL {
                    ui.selectable_value(&mut st.kind, Some(k), k.catalog_label());
                }
            });
        mark(ui.ctx(), "duplicados.catalogo", r.response.rect);
        let any = "Todos los motivos";
        let r = egui::ComboBox::from_id_salt("duplicados_motivo")
            .width(170.0)
            .selected_text(st.reason.map_or(any, Reason::label))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut st.reason, None, any);
                for (i, r) in Reason::ALL.into_iter().enumerate() {
                    let answer = ui.selectable_value(&mut st.reason, Some(r), r.label());
                    mark(ui.ctx(), format!("duplicados.motivo.{i}"), answer.rect);
                }
            });
        mark(ui.ctx(), "duplicados.motivo", r.response.rect);
    });
    if let Some(e) = &st.problem {
        let r = ui.label(RichText::new(e).color(pal.error));
        mark(ui.ctx(), "duplicados.problema", r.rect);
    }
    search
}

fn reasons(g: &Group) -> String {
    let all: Vec<&str> = g.reasons.iter().map(|r| r.label()).collect();
    all.join(", ")
}

/// Los grupos.
fn list(ui: &mut egui::Ui, pal: &Palette, catalog: &Catalog, st: &mut DuplicatesState, visible: &[usize], height: f32) {
    let scroll = std::mem::take(&mut st.scroll).then(|| visible.iter().position(|i| *i == st.active)).flatten();
    let mut picked = None;
    ui.push_id("duplicados_grupos", |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt("grupos")
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .sense(Sense::click())
            .auto_shrink([false, true])
            .min_scrolled_height(40.0)
            .max_scroll_height((height - 24.0).max(40.0));
        if let Some(at) = scroll {
            t = t.scroll_to_row(at, None);
        }
        t.column(Column::exact(94.0).clip(true))
            .column(Column::initial(210.0).at_least(90.0).resizable(true).clip(true))
            .column(Column::exact(60.0).clip(true))
            .column(Column::initial(110.0).at_least(60.0).resizable(true).clip(true))
            .column(Column::remainder().at_least(120.0).clip(true))
            .header(20.0, |mut h| {
                for title in ["Catálogo", "Por qué", "Cuántos", "Clave", "Descripción"] {
                    h.col(|ui| drop(ui.label(RichText::new(title).strong().size(11.5).color(pal.text_muted))));
                }
            })
            .body(|body| {
                body.rows(ROW_H, visible.len(), |mut row| {
                    let i = visible[row.index()];
                    let g = &st.groups()[i];
                    row.set_selected(i == st.active);
                    let first = g.members.first().and_then(|id| catalog.resources.get(*id));
                    let (code, text) = first.map_or(("", ""), |r| (&r.code, &r.description));
                    let cells = [g.kind.catalog_label(), &reasons(g), &g.members.len().to_string(), code, text]
                        .map(String::from);
                    let mut clicked = false;
                    for t in cells {
                        clicked |= row.col(|ui| drop(ui.add(egui::Label::new(t).truncate()))).1.clicked();
                    }
                    let r = row.response();
                    mark(&r.ctx, format!("duplicados.grupo.{code}"), r.rect);
                    mark(&r.ctx, format!("duplicados.grupo.{i}"), r.rect);
                    if clicked || r.clicked() {
                        picked = Some(i);
                    }
                });
            });
    });
    if let Some(i) = picked {
        st.select(i);
        st.scroll = false;
    }
}

/// La descripción con lo distinto resaltado.
fn highlighted(text: &str, marks: &[std::ops::Range<usize>], pal: &Palette) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font = egui::FontId::proportional(13.0);
    let plain = TextFormat { font_id: font.clone(), color: pal.text, ..Default::default() };
    let strong = TextFormat { font_id: font, color: pal.text, background: pal.warn_soft, ..Default::default() };
    let mut at = 0;
    for m in marks {
        job.append(&text[at..m.start], 0.0, plain.clone());
        job.append(&text[m.clone()], 0.0, strong.clone());
        at = m.end;
    }
    job.append(&text[at..], 0.0, plain);
    job
}

/// La descripción en un renglón de una lista. Si no cabe hasta lo primero que se resalta, se
/// enseña desde un poco antes de ahí: lo distinto nunca queda escondido por el corte.
pub(crate) fn description(ui: &mut egui::Ui, text: &str, marks: &[std::ops::Range<usize>], pal: &Palette) {
    let width = ui.available_width();
    let wide = |ui: &mut egui::Ui, t: &str| {
        let font = egui::FontId::proportional(13.0);
        ui.painter().layout_no_wrap(t.to_owned(), font, pal.text).size().x
    };
    let from = marks.first().filter(|_| wide(ui, text) > width).map_or(0, |first| {
        if wide(ui, &format!("{}…", &text[..first.end])) <= width {
            return 0;
        }
        // Dos palabras antes, para que se entienda de qué se habla.
        let before = text[..first.start].trim_end();
        before.rmatch_indices(' ').nth(1).map_or(first.start, |(at, _)| at + 1)
    });
    if from == 0 {
        ui.add(egui::Label::new(highlighted(text, marks, pal)).truncate());
        return;
    }
    let shown = format!("… {}", &text[from..]);
    let shift = shown.len() - (text.len() - from);
    let moved: Vec<_> = marks.iter().map(|m| m.start - from + shift..m.end - from + shift).collect();
    let label = egui::Label::new(highlighted(&shown, &moved, pal)).truncate().show_tooltip_when_elided(false);
    ui.add(label).on_hover_text(text);
}

/// Los del grupo elegido, y en qué se distingue el elegido del primero.
fn detail(ui: &mut egui::Ui, pal: &Palette, catalog: &Catalog, st: &mut DuplicatesState, queue: &mut Vec<Action>) {
    let g = st.groups()[st.active].clone();
    let get = |id: &ResourceId| catalog.resources.get(*id);
    // Los que se eliminaron después de buscar ya no están.
    let there: Vec<&Resource> = g.members.iter().filter_map(get).collect();
    let Some((first, rest)) = there.split_first() else {
        ui.label(RichText::new("Los de este grupo ya no están en el catálogo.").color(pal.text_muted));
        return;
    };
    if rest.is_empty() {
        ui.label(RichText::new(format!("De este grupo solo queda «{}».", first.code)).color(pal.text_muted));
        return;
    }
    st.member = st.member.clamp(1, rest.len());
    let chosen = rest[st.member - 1];
    let v = duplicates::compare(catalog, first, chosen);
    let height = (ui.available_height() * 0.45).clamp(60.0, 24.0 + ROW_H * (there.len() as f32 + 0.5));
    members(ui, pal, catalog, st, &there, &v, height);
    ui.separator();
    ui.push_id("duplicados_detalle", |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("«{}» comparado con «{}»", chosen.code, first.code)).strong());
                for (key, r) in [("primero", *first), ("elegido", chosen)] {
                    let b = ui.small_button(format!("Ver «{}» en su catálogo", r.code));
                    mark(ui.ctx(), format!("duplicados.ver.{key}"), b.rect);
                    if b.clicked() {
                        queue.push(Action::SelectResource(r.id));
                    }
                }
                let ids: Vec<ResourceId> =
                    there.iter().filter(|r| r.status != ResourceStatus::Merged).map(|r| r.id).collect();
                let can = !st.apart && ids.len() > 1;
                let b = ui.add_enabled(can, egui::Button::new("Homologar…").small());
                mark(ui.ctx(), "duplicados.homologar", b.rect);
                let why = if st.apart { "Su unidad es distinta" } else { "Solo queda uno sin homologar" };
                let b = b.on_disabled_hover_text(why);
                if b.on_hover_text("Elegir cuáles son el mismo y cuál se conserva").clicked() {
                    queue.push(Action::HomologatePossible(ids));
                }
            });
            differences(ui, pal, first, chosen, &v);
            others(ui, pal, catalog, st, chosen, &g);
        });
    });
}

fn members(
    ui: &mut egui::Ui,
    pal: &Palette,
    catalog: &Catalog,
    st: &mut DuplicatesState,
    there: &[&Resource],
    v: &Comparison,
    height: f32,
) {
    let mut picked = None;
    ui.push_id("duplicados_miembros", |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        TableBuilder::new(ui)
            .id_salt("miembros")
            .cell_layout(Layout::left_to_right(Align::Center))
            .sense(Sense::click())
            .auto_shrink([false, true])
            .min_scrolled_height(40.0)
            .max_scroll_height((height - 24.0).max(40.0))
            .column(Column::initial(110.0).at_least(60.0).resizable(true).clip(true))
            .column(Column::remainder().at_least(160.0).clip(true))
            .column(Column::exact(70.0).clip(true))
            .column(Column::exact(70.0).clip(true))
            .column(Column::exact(70.0).clip(true))
            .header(20.0, |mut h| {
                for title in ["Clave", "Descripción", "Unidad", "Estado", "Parecido"] {
                    h.col(|ui| drop(ui.label(RichText::new(title).strong().size(11.5).color(pal.text_muted))));
                }
            })
            .body(|body| {
                body.rows(ROW_H, there.len(), |mut row| {
                    let i = row.index();
                    let r = there[i];
                    row.set_selected(i == st.member);
                    // El primero se resalta frente al elegido; cada otro, frente al primero.
                    let own =
                        if i == st.member || i == 0 { None } else { Some(duplicates::compare(catalog, there[0], r)) };
                    let v = own.as_ref().unwrap_or(v);
                    let marks = &v.marks[usize::from(i > 0)];
                    let mut clicked = false;
                    let mut col = |add: &mut dyn FnMut(&mut egui::Ui)| clicked |= row.col(|ui| add(ui)).1.clicked();
                    col(&mut |ui| drop(ui.add(egui::Label::new(&r.code).truncate())));
                    col(&mut |ui| description(ui, &r.description, marks, pal));
                    col(&mut |ui| drop(ui.add(egui::Label::new(&r.unit).truncate())));
                    col(&mut |ui| drop(ui.label(r.status.label())));
                    let percent = if i == 0 { "El primero".into() } else { format!("{} %", v.percent) };
                    col(&mut |ui| drop(ui.label(&percent)));
                    let resp = row.response();
                    mark(&resp.ctx, format!("duplicados.miembro.{i}"), resp.rect);
                    if (clicked || resp.clicked()) && i > 0 {
                        picked = Some(i);
                    }
                });
            });
    });
    if let Some(i) = picked {
        st.member = i;
    }
}

fn differences(ui: &mut egui::Ui, pal: &Palette, first: &Resource, chosen: &Resource, v: &Comparison) {
    if v.differences.is_empty() {
        let r = ui.label("No hay diferencias en su descripción ni en su ficha: marca, familia, proveedor y tipo.");
        mark(ui.ctx(), "duplicados.iguales", r.rect);
        return;
    }
    egui::Grid::new("duplicados_diferencias").num_columns(3).striped(true).spacing([18.0, 4.0]).show(ui, |ui| {
        for title in ["", &first.code, &chosen.code] {
            ui.label(RichText::new(title).strong().size(11.5).color(pal.text_muted));
        }
        ui.end_row();
        difference_rows(ui, pal, &v.differences);
    });
}

/// Un renglón por diferencia, en una tabla de tres columnas ya empezada.
pub(crate) fn difference_rows(ui: &mut egui::Ui, pal: &Palette, all: &[Difference]) {
    for d in all {
        let r = ui.label(d.label);
        mark(ui.ctx(), format!("duplicados.diferencia.{}", d.label), r.rect);
        for side in [&d.a, &d.b] {
            match side {
                Some(t) => ui.label(RichText::new(t).background_color(pal.warn_soft)),
                None => ui.label(RichText::new("no lo dice").italics().color(pal.text_muted)),
            };
        }
        ui.end_row();
    }
}

/// Los parecidos al elegido que están en otros grupos.
fn others(ui: &mut egui::Ui, pal: &Palette, catalog: &Catalog, st: &mut DuplicatesState, chosen: &Resource, g: &Group) {
    if st.others.as_ref().is_none_or(|(id, _)| *id != chosen.id) {
        st.others = st.found.as_ref().map(|f| (chosen.id, f.near(chosen.id)));
    }
    let near = st.others.as_ref().map_or(&[][..], |(_, all)| all);
    let codes: Vec<&str> = near
        .iter()
        .filter(|id| !g.members.contains(id))
        .filter_map(|id| catalog.resources.get(*id))
        .map(|r| r.code.as_str())
        .collect();
    if codes.is_empty() {
        return;
    }
    let few = codes[..codes.len().min(12)].iter().map(|c| format!("«{c}»")).collect::<Vec<_>>().join(", ");
    let more = codes.len().saturating_sub(12);
    let more = if more > 0 { format!(" y {more} más") } else { String::new() };
    let text = format!("«{}» también se parece a {few}{more}, que están en otros grupos.", chosen.code);
    let r = ui.label(RichText::new(text).color(pal.text_muted));
    mark(ui.ctx(), "duplicados.otros", r.rect);
}
