//! Comparar los recursos de la obra con una biblioteca: actualizar la obra con lo que cambió
//! allá, o enviar a la biblioteca lo de la obra (diseño §4.2; `docs/PLAN_M1.2.6.md`, pasos 6
//! y 7). Una columna es de la obra y la otra de la biblioteca, siempre en ese orden. Qué se
//! puede pasar y por qué lo dicen [`neodapus_app::compare`] y [`neodapus_app::send`].

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use egui::{Align, Key, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::Command;
use neodapus_app::carry::{self, Carry, DocumentTotals, FieldReport};
use neodapus_app::compare::{self, Answers, Choice, Datum, Difference, Found, Row};
use neodapus_app::send::{self, Item, Sent};
use neodapus_app::sources::{ALL_DATED, Book};
use neodapus_app::transfer::{Lost, MissingPart, Notice, Outcome, Pick, PreviewRow, Source, SourceName};
use neodapus_domain::{CurrencySet, ResourceId, takes_supplier};

use super::carry as carry_ui;
use super::resource::{capitalized, modal};
use super::resource_copy::{
    Asking, Waiting, answer_all, consent, detail_area, lost_text, missing_part, supplier_choice,
};
use crate::app::NeoApp;
use crate::script::mark;
use crate::views::catalog_fields::ImportDialog;

const ROW_H: f32 = 22.0;

/// Hacia dónde va lo que se marca.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// De la biblioteca a la obra.
    Update,
    /// De la obra a la biblioteca.
    Send,
}

/// Una biblioteca registrada.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Library {
    uid: String,
    name: String,
    path: PathBuf,
}

pub struct CompareDraft {
    pub way: Way,
    library: Library,
    /// Los elegidos en la lista; ninguno = todos los que tienen liga con la biblioteca.
    ids: Option<BTreeSet<ResourceId>>,
    /// Lo que se leyó de la biblioteca y se está comparando.
    pub book: Option<Arc<Book>>,
    pub items: Vec<Sent>,
    /// Qué se hace con los que la biblioteca no tiene.
    picks: Vec<Pick>,
    pub choice: Choice,
    pub answers: Answers,
    /// Lo que ya se aceptó: cada fórmula por separado. `None` es el recurso nuevo completo.
    pub accepted: BTreeSet<(ResourceId, Option<Datum>)>,
    /// Lugar en `items` del que se ve con detalle.
    pub active: usize,
    /// Esconder los que no tienen diferencias.
    pub only_changes: bool,
    /// Se confirmó y se está viendo si la biblioteca sigue igual.
    checking: bool,
    /// Lo confirmado, que falta escribir en la biblioteca.
    commands: Vec<Command>,
    /// Qué se lleva además de la ficha. Empieza sin nada elegido.
    carry: Carry,
    /// Se ven los campos en lugar del renglón elegido.
    show_fields: bool,
    pub note: Option<String>,
    scroll: bool,
}

/// Lo que se pidió en este cuadro.
enum Asked {
    Library(Library),
    /// Todos los datos de un recurso, o ninguno.
    Whole(usize, bool),
    Datum(usize, Datum, bool),
    Answer(usize, MissingPart),
    AnswerAll(MissingPart),
    /// Los documentos y los campos.
    Carry(carry_ui::Asked),
    Supplier(usize, Option<u64>),
    MarkPrices,
    MarkAll,
    Clear,
}

impl CompareDraft {
    fn new(way: Way, library: Library, ids: Option<Vec<ResourceId>>) -> Self {
        Self {
            way,
            library,
            ids: ids.map(|i| i.into_iter().collect()),
            book: None,
            items: Vec::new(),
            picks: Vec::new(),
            choice: Choice::new(),
            answers: Answers::new(),
            accepted: BTreeSet::new(),
            active: 0,
            only_changes: way == Way::Update,
            checking: false,
            commands: Vec::new(),
            carry: Carry::default(),
            show_fields: false,
            note: None,
            scroll: false,
        }
    }

    fn project_name(app: &NeoApp) -> SourceName {
        SourceName::Project { name: app.session.as_ref().map(|s| s.title().to_string()).unwrap_or_default() }
    }

    /// Compara otra vez con lo que se leyó de la biblioteca. Lo marcado que ya no se puede
    /// pasar deja de estarlo.
    fn refresh(&mut self, app: &NeoApp) {
        let (Some(s), Some(b)) = (app.session.as_ref(), &self.book) else { return };
        let doc = s.doc();
        self.items = match self.way {
            Way::Update => compare::linked(doc, &Source { carry: &self.carry, ..b.source() })
                .into_iter()
                .filter(|r| self.ids.as_ref().is_none_or(|ids| ids.contains(&r.target)))
                .map(|r| Sent { id: r.target, item: Item::There(r) })
                .collect(),
            Way::Send => {
                let name = Self::project_name(app);
                send::review(&b.file.doc, &self.library.uid, &project(app, &name, &self.carry), &self.picks)
            }
        };
        self.active = self.active.min(self.items.len().saturating_sub(1));
        let mut choice = Choice::new();
        for r in self.rows() {
            let Some(marked) = self.choice.get(&r.target) else { continue };
            let still: BTreeSet<Datum> = r.available().filter(|d| marked.contains(d)).collect();
            if !still.is_empty() {
                choice.insert(r.target, still);
            }
        }
        self.choice = choice;
    }

    /// Qué pasa con los campos que tienen valor, en el archivo que recibe.
    fn reports(&self, app: &NeoApp) -> Vec<FieldReport> {
        let (Some(s), Some(b)) = (app.session.as_ref(), &self.book) else { return Vec::new() };
        let one = |s: &'_ Sent| match &s.item {
            Item::New(r) if r.acts() => Some((r.kind, r.values.clone())),
            Item::There(r) => Some((r.kind, r.values.clone())),
            _ => None,
        };
        let some: Vec<_> = self.items.iter().filter_map(one).collect();
        let some = some.iter().map(|(kind, values)| (0, *kind, values.as_slice()));
        let name = Self::project_name(app);
        match self.way {
            Way::Update => carry::report(&s.doc().catalog, &[Source { carry: &self.carry, ..b.source() }], some),
            Way::Send => carry::report(&b.file.doc.catalog, &[project(app, &name, &self.carry)], some),
        }
    }

    /// Los documentos de los que entran como nuevos en la biblioteca.
    fn documents(&self) -> Option<DocumentTotals> {
        let b = self.book.as_ref().filter(|_| self.way == Way::Send)?;
        let new = self.items.iter().filter_map(|s| if let Item::New(r) = &s.item { Some(r.clone()) } else { None });
        Some(DocumentTotals::of(&b.file.doc.catalog, &new.collect::<Vec<_>>()))
    }

    /// Abre «Importar definiciones…» con las que faltan en el archivo que recibe.
    fn import_missing(&self, app: &mut NeoApp) {
        let missing = carry::missing_definitions(&self.reports(app), 0);
        app.dialogs.fields.import = Some(match self.way {
            Way::Update => ImportDialog::missing(&self.library.path, missing),
            Way::Send => ImportDialog::to_library(&self.library.path, &self.library.uid, &self.library.name, missing),
        });
    }

    /// Los que ya están en los dos archivos.
    fn rows(&self) -> impl Iterator<Item = &Row> {
        self.items.iter().filter_map(|s| if let Item::There(r) = &s.item { Some(r) } else { None })
    }

    /// Los que se ven en la lista.
    fn visible(&self) -> Vec<usize> {
        let shown = |s: &Sent| !self.only_changes || !matches!(&s.item, Item::There(r) if r.is_equal());
        (0..self.items.len()).filter(|i| shown(&self.items[*i])).collect()
    }

    /// Cuántos cambian en el archivo que recibe y cuántos entran como nuevos.
    pub fn counts(&self) -> (usize, usize) {
        let new = self.items.iter().filter(|s| matches!(&s.item, Item::New(r) if r.acts())).count();
        (self.choice.values().filter(|d| !d.is_empty()).count(), new)
    }

    /// Los que llevan una fórmula con importe fijo a otra moneda.
    fn needs_consent(&self) -> BTreeSet<(ResourceId, Option<Datum>)> {
        let needs = |s: &Sent| match &s.item {
            Item::New(r) => r.needs_consent().then_some((s.id, None)).into_iter().collect(),
            Item::There(r) => compare::consents(r, &self.choice).map(|d| (s.id, Some(d))).collect::<Vec<_>>(),
            Item::Repeated { .. } => Vec::new(),
        };
        self.items.iter().flat_map(needs).collect()
    }

    fn unanswered(&self) -> Vec<ResourceId> {
        compare::unanswered(self.rows(), &self.choice, &self.answers).iter().map(|r| r.target).collect()
    }

    fn mark(&mut self, i: usize, data: BTreeSet<Datum>) {
        let Item::There(r) = &self.items[i].item else { return };
        if data.is_empty() {
            self.choice.remove(&r.target);
        } else {
            self.choice.insert(r.target, data);
        }
        // Quitar la marca del precio quita también lo contestado sobre él.
        let priced = self.choice.get(&r.target).is_some_and(|d| d.contains(&Datum::Price));
        if !priced {
            self.answers.remove(&r.target);
        }
    }

    fn include(&mut self, i: usize, on: bool) {
        let id = self.items[i].id;
        self.picks.iter_mut().filter(|p| p.id == id).for_each(|p| p.include = on);
    }

    fn clear(&mut self) {
        (self.choice, self.answers, self.accepted) = Default::default();
    }

    fn apply(&mut self, app: &NeoApp, asked: Asked) {
        self.note = None;
        let again = match asked {
            Asked::Datum(..) | Asked::Answer(..) | Asked::AnswerAll(_) | Asked::MarkPrices => false,
            Asked::Carry(_) => true,
            _ => self.way == Way::Send,
        };
        let available = |s: &Self, i: usize| match &s.items[i].item {
            Item::There(r) => r.at_once().collect(),
            _ => BTreeSet::new(),
        };
        match asked {
            Asked::Carry(a) => match a {
                carry_ui::Asked::Documents(on) => self.carry.documents = on,
                carry_ui::Asked::ShowFields(on) => self.show_fields = on,
                carry_ui::Asked::Choose { field, kind, to, .. } => self.carry.choose(field, kind, to),
                // Lo abre [`show`], que tiene la aplicación.
                carry_ui::Asked::Import(_) => {}
            },
            Asked::Library(l) => {
                self.library = l;
                (self.carry, self.show_fields) = Default::default();
                (self.book, self.items, self.active) = (None, Vec::new(), 0);
                self.picks.iter_mut().for_each(|p| (p.include, p.supplier) = (true, None));
                self.clear();
            }
            Asked::Whole(i, on) => {
                let data = if on { available(self, i) } else { BTreeSet::new() };
                self.mark(i, data);
                self.include(i, on);
            }
            Asked::Datum(i, d, on) => {
                let Item::There(r) = &self.items[i].item else { return };
                let mut data = self.choice.get(&r.target).cloned().unwrap_or_default();
                if on {
                    data.insert(d)
                } else {
                    data.remove(&d)
                };
                self.mark(i, data);
            }
            Asked::Answer(i, m) => {
                if let Item::There(r) = &self.items[i].item {
                    self.answers.insert(r.target, m);
                }
            }
            Asked::AnswerAll(m) => self.answers.extend(self.unanswered().into_iter().map(|id| (id, m))),
            Asked::Supplier(i, s) => {
                let id = self.items[i].id;
                self.picks.iter_mut().filter(|p| p.id == id).for_each(|p| p.supplier = s);
            }
            Asked::MarkPrices => {
                for i in self.visible() {
                    if available(self, i).contains(&Datum::Price) {
                        let Item::There(r) = &self.items[i].item else { continue };
                        let mut data = self.choice.get(&r.target).cloned().unwrap_or_default();
                        data.insert(Datum::Price);
                        self.mark(i, data);
                    }
                }
            }
            Asked::MarkAll => {
                for i in self.visible() {
                    let data = available(self, i);
                    self.mark(i, data);
                    self.include(i, true);
                }
            }
            Asked::Clear => {
                self.clear();
                (0..self.items.len()).for_each(|i| self.include(i, false));
            }
        }
        // Marcar datos no cambia la comparación; elegir qué se envía como nuevo, sí.
        if again {
            self.refresh(app);
        }
    }

    /// Lo elegido de un recurso que no se admite junto.
    fn conflicts(&self, app: &NeoApp, r: &Row) -> Vec<String> {
        let (Some(s), Some(b), Some(data)) = (app.session.as_ref(), &self.book, self.choice.get(&r.target)) else {
            return Vec::new();
        };
        let answer = self.answers.get(&r.target).copied();
        match self.way {
            Way::Update => compare::conflicts(s.doc(), &Source { carry: &self.carry, ..b.source() }, r, data, answer),
            Way::Send => {
                let name = Self::project_name(app);
                compare::conflicts(&b.file.doc, &project(app, &name, &self.carry), r, data, answer)
            }
        }
    }
}

/// La obra abierta como origen.
fn project<'a>(app: &'a NeoApp, name: &'a SourceName, carry: &'a Carry) -> Source<'a> {
    let d = app.session.as_ref().expect("hay una obra abierta").doc();
    let rounding = d.info.rounding.strategy;
    Source { name, catalog: &d.catalog, has_currency: true, rounding, undated: &ALL_DATED, carry }
}

impl NeoApp {
    fn libraries_to_compare(&self) -> Vec<Library> {
        let one = |e: &neodapus_app::libraries::Entry| Library {
            uid: e.file_uid.clone(),
            name: e.name.clone(),
            path: e.path.clone(),
        };
        self.prefs.libraries.entries().iter().map(one).collect()
    }

    /// Abre la comparación. Para actualizar, sin `ids` son todos los que se copiaron de esa
    /// biblioteca.
    pub fn open_compare(&mut self, ctx: &egui::Context, way: Way, ids: Option<Vec<ResourceId>>) {
        let Some(s) = self.session.as_ref() else { return };
        if s.is_library() {
            self.log.info("Esto se usa desde una obra: lo que está abierto es una biblioteca.");
            return;
        }
        let known = self.libraries_to_compare();
        let active = self.prefs.libraries.active().map(|e| e.file_uid.clone());
        // Los elegidos dicen de cuál vinieron; si no, la activa.
        let theirs = ids.as_deref().filter(|_| way == Way::Update).and_then(|ids| {
            let from = |id: &ResourceId| Some(&s.doc().catalog.resources.get(*id)?.origin.as_ref()?.library_file_uid);
            ids.iter().find_map(from)
        });
        let find = |uid: Option<&String>| uid.and_then(|u| known.iter().find(|l| l.uid == *u));
        let Some(library) = find(theirs).or_else(|| find(active.as_ref())).or(known.first()).cloned() else {
            self.log.info("No hay bibliotecas registradas: cree una o registre la que ya tiene.");
            self.open_view(neodapus_app::ViewId::ReferenceLibrary);
            return;
        };
        if way == Way::Send && ids.as_ref().is_none_or(|i| i.is_empty()) {
            self.log.info("Seleccione los recursos que quiere enviar a la biblioteca.");
            return;
        }
        // En el orden en que se eligieron.
        let picks = ids.iter().flatten().filter(|_| way == Way::Send).map(|id| Pick::new(0, *id)).collect();
        let mut d = CompareDraft::new(way, library, ids);
        d.picks = picks;
        self.books.ask_library(ctx, &d.library.path, &d.library.uid);
        self.dialogs.compare = Some(d);
    }

    /// Propone a la biblioteca activa lo que se dio de alta, si se pidió (manual, págs. 55 y
    /// 147). Espera a que no haya otra ventana.
    pub(crate) fn propose_new(&mut self, ctx: &egui::Context) {
        if self.proposed.is_empty() || self.dialogs.covers_lists() {
            return;
        }
        let ids = std::mem::take(&mut self.proposed);
        let Some(s) = self.session.as_ref().filter(|s| !s.is_library()) else { return };
        let ids = send::proposable(s.doc(), &ids);
        if self.prefs.propose_new && self.prefs.libraries.active().is_some() && !ids.is_empty() {
            self.open_compare(ctx, Way::Send, Some(ids));
        }
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.compare.take() else { return };
    if app.session.is_none() {
        return;
    }
    arrived(app, &mut d);
    if d.checking && !finish(app, &mut d) {
        return;
    }
    if !d.commands.is_empty() {
        send(app, d);
        return;
    }
    let pal = app.palette;
    let screen = ctx.content_rect().size();
    let (mut answer, mut asked): (Option<bool>, Option<Asked>) = (None, None);
    let project = app.session.as_ref().map(|s| s.title().to_string()).unwrap_or_default();
    let title = match d.way {
        Way::Update => format!("Actualizar «{project}» desde la biblioteca «{}»", d.library.name),
        Way::Send => format!("Enviar de «{project}» a la biblioteca «{}»", d.library.name),
    };
    let (mut reports, totals) = (d.reports(app), d.documents());
    // Al actualizar, si todos tienen a dónde ir, sus diferencias ya lo dicen todo.
    if d.way == Way::Update && reports.iter().all(|r| r.stays.is_empty() && r.chosen.is_none()) {
        reports.clear();
    }
    d.show_fields &= !reports.is_empty();
    let too_big = d.carry.documents && totals.is_some_and(|t| t.too_big().is_some());
    let carried = !reports.is_empty() || totals.is_some_and(|t| t.count > 0);
    let busy = d.checking || app.task.is_some();
    let esc = modal(ctx, "comparar_con_biblioteca", &title, 1000.0_f32.min(screen.x - 40.0), |ui| {
        ui.add_enabled_ui(!busy, |ui| {
            top(ui, app, &mut d, &mut asked);
            let waiting = waiting(app, &d);
            // La pregunta para todos ocupa dos renglones.
            let less = [!waiting.is_empty(), carried, too_big].into_iter().filter(|x| *x).count() as f32 * 24.0;
            let height = (screen.y - 440.0 - less).clamp(80.0, 230.0);
            table(ui, app, &mut d, height, &mut asked);
            ui.separator();
            let height = (screen.y - 400.0).clamp(150.0, 230.0);
            detail_area(ui, "comparar_detalle", height, height.min(170.0), |ui| {
                let here = match d.way {
                    Way::Update => app.session.as_ref().map(|s| s.doc()),
                    Way::Send => d.book.as_ref().map(|b| &b.file.doc),
                };
                if let Some(here) = here.filter(|_| d.show_fields) {
                    let from = if d.way == Way::Update { &d.library.name } else { &project };
                    let a = carry_ui::fields(ui, &pal, "comparar", &here.catalog, &[from], &reports);
                    asked = a.map(Asked::Carry);
                } else {
                    detail(ui, app, &d, &project, &mut asked);
                }
            });
            ui.separator();
            let documents = totals.map(|t| (t, d.carry.documents));
            if let Some(a) = carry_ui::line(ui, &pal, "comparar", documents, &reports, d.show_fields) {
                asked = Some(Asked::Carry(a));
            }
            let fixed = d.needs_consent();
            let to = if d.way == Way::Update { "la obra" } else { "la biblioteca" };
            let code = |s: &'_ Sent| match &s.item {
                Item::New(r) => r.code.clone(),
                Item::There(r) => r.code.clone(),
                Item::Repeated { code, .. } => code.clone(),
            };
            let codes: Vec<String> =
                d.items.iter().filter(|s| fixed.iter().any(|(id, _)| *id == s.id)).map(code).collect();
            let codes: Vec<&str> = codes.iter().map(String::as_str).collect();
            consent(ui, "comparar.acepto", &fixed, &mut d.accepted, &codes, to);
            if let Some(m) = answer_all(ui, &pal, "comparar", &waiting) {
                asked = Some(Asked::AnswerAll(m));
            }
            if let Some(n) = &d.note {
                let r = ui.label(RichText::new(n).color(pal.warn));
                mark(ui.ctx(), "comparar.nota", r.rect);
            }
            ui.horizontal(|ui| {
                let r = ui.label(RichText::new(summary(&d)).small().color(pal.text_muted));
                mark(ui.ctx(), "comparar.resumen", r.rect);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (change, new) = d.counts();
                    let ready = change + new > 0 && waiting.is_empty() && fixed.is_subset(&d.accepted) && !too_big;
                    let label = match (d.way, change + new) {
                        (Way::Update, 0) => "Actualizar la obra".to_string(),
                        (Way::Update, n) => format!("Actualizar {n} de la obra"),
                        (Way::Send, 0) => "Enviar a la biblioteca".into(),
                        (Way::Send, n) => format!("Enviar {n} a la biblioteca «{}»", d.library.name),
                    };
                    let r = ui.add_enabled(ready, egui::Button::new(RichText::new(label).strong()));
                    mark(ui.ctx(), "comparar.aceptar", r.rect);
                    let tip = match d.way {
                        Way::Update => "Solo lo marcado. Todo junto se deshace con un Ctrl+Z",
                        Way::Send => "Solo lo marcado. Se guarda en la biblioteca y la obra no cambia",
                    };
                    if r.on_hover_text(tip).clicked() {
                        answer = Some(true);
                    }
                    let r = ui.button("Cancelar");
                    mark(ui.ctx(), "comparar.cancelar", r.rect);
                    if r.on_hover_text("Cierra sin cambiar nada (Esc)").clicked() {
                        answer = Some(false);
                    }
                });
            });
        });
    });
    if let Some(a) = asked {
        let other = matches!(a, Asked::Library(_));
        if let Asked::Carry(carry_ui::Asked::Import(_)) = a {
            d.import_missing(app);
        }
        d.apply(app, a);
        if other {
            app.books.ask_library(ctx, &d.library.path, &d.library.uid);
        }
    }
    // Lo que se está escribiendo termina: cerrar no lo detendría.
    if app.task.is_none() && (esc || answer == Some(false)) {
        return;
    }
    if answer == Some(true) {
        d.checking = true;
        d.note = None;
        app.books.ask_library(ctx, &d.library.path, &d.library.uid);
    }
    app.dialogs.compare = Some(d);
}

/// Compara otra vez: el archivo que recibe ganó campos.
pub fn again(app: &mut NeoApp) {
    if let Some(mut d) = app.dialogs.compare.take() {
        d.refresh(app);
        app.dialogs.compare = Some(d);
    }
}

/// Pone lo que se leyó de la biblioteca. Si ya había algo a la vista y cambió, se compara
/// otra vez y no queda nada marcado.
fn arrived(app: &NeoApp, d: &mut CompareDraft) {
    if d.checking || app.task.is_some() || app.books.is_reading(&d.library.path) {
        return;
    }
    let book = app.books.get(&d.library.path);
    let same = match (&d.book, book) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    if !same {
        if let (Some(old), Some(new), Some(s)) = (&d.book, book, app.session.as_ref()) {
            let (own, old, new) = (&s.doc().catalog, &old.file.doc.catalog, &new.file.doc.catalog);
            match d.way {
                Way::Update => d.carry.keep_same((old, own), (new, own)),
                Way::Send => d.carry.keep_same((own, old), (own, new)),
            }
        }
        d.book = book.cloned();
        d.items.clear();
        d.clear();
        d.refresh(app);
    }
}

/// Con la biblioteca revisada, actualiza la obra o empieza a escribir en la biblioteca.
/// `false` si ya terminó.
fn finish(app: &mut NeoApp, d: &mut CompareDraft) -> bool {
    if app.books.is_reading(&d.library.path) {
        return true;
    }
    d.checking = false;
    match app.books.get(&d.library.path) {
        Some(b) if d.book.as_ref().is_some_and(|a| Arc::ptr_eq(a, b)) => {}
        Some(_) => {
            arrived(app, d);
            let name = &d.library.name;
            d.note = Some(format!(
                "«{name}» cambió mientras la revisaba y no se pasó nada. Esto es lo que dice ahora: márquelo otra vez."
            ));
            return true;
        }
        None => {
            let why = app.books.problem(&d.library.path).unwrap_or("no se encuentra");
            d.note = Some(format!("No se pasó nada: «{}» ya no se puede leer: {why}.", d.library.name));
            return true;
        }
    }
    let (Some(s), Some(b)) = (app.session.as_ref(), d.book.clone()) else { return false };
    let (now, accepted) = (chrono::Utc::now(), d.needs_consent().is_subset(&d.accepted));
    if d.way == Way::Send {
        let name = CompareDraft::project_name(app);
        let source = project(app, &name, &d.carry);
        let commands = send::commands(&b.file.doc, &source, &d.items, &d.choice, &d.answers, accepted, now);
        if commands.is_empty() {
            d.note = Some("No hay nada que enviar.".into());
            return true;
        }
        d.commands = commands;
        return true;
    }
    let rows: Vec<Row> = d.rows().cloned().collect();
    let source = Source { carry: &d.carry, ..b.source() };
    let Some(cmd) = compare::command(s.doc(), &source, &rows, &d.choice, &d.answers, accepted, now) else {
        d.note = Some("Con lo elegido, la obra queda como está.".into());
        return true;
    };
    let label = cmd.label();
    match app.try_execute(cmd) {
        Ok(effect) => {
            app.log.success(format!("{label}. Ctrl+Z para deshacer."));
            app.show_copied(&effect.resources);
            false
        }
        Err(e) => {
            d.note = Some(format!("No cambió nada: {}", capitalized(&e.to_string())));
            true
        }
    }
}

/// Escribe en la biblioteca lo confirmado.
fn send(app: &mut NeoApp, mut d: CompareDraft) {
    let commands = std::mem::take(&mut d.commands);
    let (store, path, uid) = (app.libraries, d.library.path.clone(), d.library.uid.clone());
    let bytes = crate::tasks::weight([path.as_path()]) + send::document_bytes(&commands);
    app.dialogs.compare = Some(d);
    app.run_task("Enviando a la biblioteca", bytes, move |control| {
        let answer = send::write(&store, &path, &uid, commands, control).map_err(|e| e.to_string());
        let answer = if answer.is_err() && control.is_canceled() { Err("se canceló".into()) } else { answer };
        Box::new(move |app| {
            if let Some(mut d) = app.dialogs.compare.take()
                && written(app, &mut d, answer)
            {
                app.dialogs.compare = Some(d);
            }
        })
    });
}

/// Lo que contestó la escritura en la biblioteca. `false` si ya terminó bien.
fn written(app: &mut NeoApp, d: &mut CompareDraft, answer: Result<(), String>) -> bool {
    match answer {
        Ok(()) => {
            let (change, new) = d.counts();
            let say = |n, what| (n > 0).then(|| format!("{n} {what}"));
            let both = [say(new, "nuevo(s)"), say(change, "actualizado(s)")];
            let what = both.into_iter().flatten().collect::<Vec<_>>().join(" y ");
            app.log.success(format!("Enviado a la biblioteca «{}»: {what}. La obra no cambió.", d.library.name));
            app.views.reference.forget();
            false
        }
        Err(e) => {
            d.note = Some(format!("No se envió nada y la biblioteca quedó como estaba: {e}"));
            true
        }
    }
}

fn summary(d: &CompareDraft) -> String {
    if d.checking {
        return "Revisando que la biblioteca no haya cambiado…".into();
    }
    let equal = d.rows().filter(|r| r.is_equal()).count();
    let missing = d.rows().filter(|r| r.source.is_none()).count();
    let changed = d.rows().filter(|r| !r.differences().is_empty()).count();
    let new = d.items.iter().filter(|s| matches!(s.item, Item::New(_))).count();
    let mut out = Vec::new();
    let mut say = |n: usize, what: &str| {
        if n > 0 {
            out.push(format!("{n} {what}"));
        }
    };
    say(new, "que la biblioteca no tiene");
    say(changed, "con diferencias");
    say(equal, "sin diferencias");
    say(missing, "que ya no están en la biblioteca");
    let (change, fresh) = d.counts();
    format!("{}. Marcados: {}.", out.join(", "), change + fresh)
}

fn top(ui: &mut egui::Ui, app: &NeoApp, d: &mut CompareDraft, asked: &mut Option<Asked>) {
    let pal = app.palette;
    ui.horizontal_wrapped(|ui| {
        ui.label("Biblioteca");
        let known = app.libraries_to_compare();
        let r = egui::ComboBox::from_id_salt("comparar_biblioteca")
            .selected_text(&d.library.name)
            .width(200.0)
            .show_ui(ui, |ui| {
                for l in &known {
                    let r = ui.selectable_label(l.uid == d.library.uid, &l.name);
                    mark(ui.ctx(), format!("comparar.biblioteca.{}", l.name), r.rect);
                    if r.on_hover_text(l.path.display().to_string()).clicked() && l.uid != d.library.uid {
                        *asked = Some(Asked::Library(l.clone()));
                    }
                }
            });
        mark(ui.ctx(), "comparar.biblioteca", r.response.rect);
        ui.separator();
        for (key, label, what) in [
            ("precios", "Marcar los precios", Asked::MarkPrices),
            ("todo", "Marcar todo", Asked::MarkAll),
            ("nada", "Quitar las marcas", Asked::Clear),
        ] {
            let r = ui.button(label);
            mark(ui.ctx(), format!("comparar.{key}"), r.rect);
            if r.clicked() {
                *asked = Some(what);
            }
        }
        let r = ui.checkbox(&mut d.only_changes, "Solo los que tienen diferencias");
        mark(ui.ctx(), "comparar.solo_cambios", r.rect);
    });
    if let Some(e) = app.books.problem(&d.library.path) {
        let r = ui.label(RichText::new(format!("No se puede leer «{}»: {e}.", d.library.name)).color(pal.error));
        mark(ui.ctx(), "comparar.no_se_leyo", r.rect);
    } else if d.book.is_none() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(format!("Leyendo «{}»…", d.library.name));
        });
    } else if d.items.is_empty() {
        ui.label(RichText::new("Ningún recurso de la obra vino de esta biblioteca.").color(pal.text_muted));
    }
    let others = unregistered(app, d);
    if !others.is_empty() {
        let text = format!("También hay recursos de {}, que no está registrada en este equipo.", others.join(" y de "));
        let r = ui.label(RichText::new(text).small().color(pal.text_muted));
        mark(ui.ctx(), "comparar.sin_registrar", r.rect);
    }
}

/// Las bibliotecas de las que vinieron recursos de la obra y que no están registradas.
fn unregistered(app: &NeoApp, d: &CompareDraft) -> Vec<String> {
    let Some(s) = app.session.as_ref().filter(|_| d.way == Way::Update) else { return Vec::new() };
    let mut out: Vec<(String, String)> = Vec::new();
    for o in s.doc().catalog.resources.all().iter().filter_map(|r| r.origin.as_ref()) {
        if app.prefs.libraries.get(&o.library_file_uid).is_none() && !out.iter().any(|(u, _)| *u == o.library_file_uid)
        {
            out.push((o.library_file_uid.clone(), format!("«{}»", o.library_name)));
        }
    }
    out.into_iter().map(|(_, n)| n).collect()
}

/// Los importes por los que falta preguntar, con la clave de su recurso.
fn waiting(app: &NeoApp, d: &CompareDraft) -> Vec<Waiting> {
    let missing = compare::unanswered(d.rows(), &d.choice, &d.answers);
    let one = |r: &Row| Some(Waiting::new(app, receiving(app, d)?, &r.code, r.lost()?));
    missing.into_iter().filter_map(one).collect()
}

/// Las monedas del archivo que recibe.
fn receiving<'a>(app: &'a NeoApp, d: &'a CompareDraft) -> Option<&'a CurrencySet> {
    let doc = if d.way == Way::Update { app.session.as_ref()?.doc() } else { &d.book.as_ref()?.file.doc };
    Some(&doc.catalog.currencies)
}

/// Qué pasa con un recurso, en pocas palabras.
fn what_happens(item: &Item) -> String {
    match item {
        Item::New(r) => match &r.outcome {
            Outcome::Refused(why) => format!("No se puede enviar: {}", why.join("; ")),
            _ => "La biblioteca no lo tiene: entra como nuevo".into(),
        },
        Item::Repeated { with, .. } => format!("«{with}» ya es ese recurso de la biblioteca"),
        Item::There(r) => match &r.found {
            Found::Gone => "Ya no está en la biblioteca".into(),
            Found::OtherKind(k) => format!("En la biblioteca es {}", k.label().to_lowercase()),
            Found::Differences(d) if d.is_empty() => "Sin diferencias".into(),
            Found::Differences(d) => {
                let names = |blocked: bool, what: &str| {
                    let some = d.iter().filter(|d| d.blocked.is_some() == blocked);
                    let some = some.map(|d| d.label.as_str()).collect::<Vec<_>>().join(", ");
                    (!some.is_empty()).then(|| format!("{what}: {some}"))
                };
                let both = [names(false, "Cambia"), names(true, "Distinto y no se puede pasar")];
                both.into_iter().flatten().collect::<Vec<_>>().join(". ")
            }
        },
    }
}

fn table(ui: &mut egui::Ui, app: &NeoApp, d: &mut CompareDraft, height: f32, asked: &mut Option<Asked>) {
    let pal = app.palette;
    let visible = d.visible();
    if !visible.contains(&d.active) {
        d.active = visible.first().copied().unwrap_or(0);
    }
    let step = |k: Key, by: isize, d: &mut CompareDraft| {
        if ui.ctx().memory(|m| m.focused().is_none())
            && !egui::Popup::is_any_open(ui.ctx())
            && ui.ctx().input_mut(|i| i.consume_key(egui::Modifiers::NONE, k))
            && let Some(at) = visible.iter().position(|i| *i == d.active)
        {
            d.active = visible[at.saturating_add_signed(by).min(visible.len() - 1)];
            d.scroll = true;
        }
    };
    step(Key::ArrowDown, 1, d);
    step(Key::ArrowUp, -1, d);
    let scroll = std::mem::take(&mut d.scroll).then(|| visible.iter().position(|i| *i == d.active)).flatten();
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt("comparar")
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .sense(Sense::click())
            .auto_shrink([false, true])
            .max_scroll_height(height);
        if let Some(at) = scroll {
            t = t.scroll_to_row(at, None);
        }
        t.column(Column::exact(22.0))
            .column(Column::exact(100.0).clip(true))
            .column(Column::remainder().at_least(140.0).clip(true))
            .column(Column::exact(90.0).clip(true))
            .column(Column::exact(400.0).clip(true))
            .header(20.0, |mut h| {
                for title in ["", "Clave", "Descripción", "Tipo", "Qué pasa"] {
                    h.col(|ui| drop(ui.label(RichText::new(title).strong().size(11.5).color(pal.text_muted))));
                }
            })
            .body(|body| {
                body.rows(ROW_H, visible.len(), |mut line| {
                    let i = visible[line.index()];
                    let s = &d.items[i];
                    line.set_selected(d.active == i);
                    let (code, description, kind) = match &s.item {
                        Item::New(r) => (&r.code, &r.description, r.kind.label()),
                        Item::There(r) => (&r.code, &r.description, r.kind.label()),
                        Item::Repeated { code, description, .. } => (code, description, ""),
                    };
                    let asks = match &s.item {
                        Item::There(r) if priced(d, r) && !d.answers.contains_key(&r.target) => {
                            r.lost().zip(receiving(app, d)).map(|(l, set)| lost_text(l, set, app))
                        }
                        _ => None,
                    };
                    let (can, on) = match &s.item {
                        Item::New(r) => (!matches!(r.outcome, Outcome::Refused(_)), r.acts()),
                        Item::There(r) => {
                            let on = d.choice.get(&r.target).is_some_and(|c| !c.is_empty());
                            (on || r.at_once().next().is_some(), on)
                        }
                        Item::Repeated { .. } => (false, false),
                    };
                    let color = if can { pal.text } else { pal.text_muted };
                    let mut clicked = false;
                    let mut cell = |line: &mut egui_extras::TableRow<'_, '_>, add: &mut dyn FnMut(&mut egui::Ui)| {
                        clicked |= line.col(|ui| add(ui)).1.clicked();
                    };
                    let text = |ui: &mut egui::Ui, s: &str| {
                        ui.add(egui::Label::new(RichText::new(s).color(color)).truncate());
                    };
                    cell(&mut line, &mut |ui| {
                        let mut value = on;
                        // Marcados solo algunos de sus datos, la casilla sale a medias.
                        let half = matches!(&s.item, Item::There(r) if on
                            && d.choice.get(&r.target).is_some_and(|c| r.at_once().any(|x| !c.contains(&x))));
                        let r = ui.add_enabled(can, egui::Checkbox::without_text(&mut value).indeterminate(half));
                        mark(ui.ctx(), format!("comparar.marca.{code}"), r.rect);
                        if r.changed() {
                            *asked = Some(Asked::Whole(i, !on));
                        }
                    });
                    cell(&mut line, &mut |ui| text(ui, code));
                    cell(&mut line, &mut |ui| text(ui, description));
                    cell(&mut line, &mut |ui| text(ui, kind));
                    let what = what_happens(&s.item);
                    cell(&mut line, &mut |ui| match &asks {
                        Some(amount) => {
                            let t = format!("Falta elegir sobre {amount}. {what}");
                            ui.add(egui::Label::new(RichText::new(t).color(pal.warn)).truncate());
                        }
                        None => text(ui, &what),
                    });
                    let r = line.response();
                    mark(&r.ctx, format!("comparar.renglon.{code}"), r.rect);
                    if clicked || r.clicked() {
                        d.active = i;
                    }
                });
            });
    });
}

/// El recurso elegido: cada dato en la obra y en la biblioteca.
fn detail(ui: &mut egui::Ui, app: &NeoApp, d: &CompareDraft, project: &str, asked: &mut Option<Asked>) {
    let pal = app.palette;
    let i = d.active;
    if !d.visible().contains(&i) {
        return;
    }
    match &d.items[i].item {
        Item::Repeated { code, description, with } => {
            ui.label(RichText::new(format!("{code} · {description}")).strong());
            ui.label(format!(
                "En la biblioteca los dos son el mismo recurso, y «{with}» va primero. Envíe solo uno de los dos."
            ));
        }
        Item::New(r) => new_detail(ui, app, d, i, r, asked),
        Item::There(r) => {
            ui.label(RichText::new(format!("{} · {} · {}", r.kind.label(), r.code, r.description)).strong());
            if r.source.is_none() {
                ui.label("Se borró de la biblioteca o su archivo es otro. El de la obra se queda como está.");
            }
            // El precio va primero y su pregunta, justo debajo.
            let (price, rest) = r.differences().split_at(r.differences().partition_point(|x| x.datum == Datum::Price));
            differences(ui, d, i, r, (project, pal.warn), price, asked);
            if let Some(lost) = r.lost().filter(|_| priced(d, r)) {
                let who = match d.way {
                    Way::Update => ("la obra", "la biblioteca"),
                    Way::Send => ("la biblioteca", "la obra"),
                };
                if let Some(m) = asking(ui, app, d, r, lost, who) {
                    *asked = Some(Asked::Answer(i, m));
                }
            }
            differences(ui, d, i, r, (project, pal.warn), rest, asked);
            for n in &r.notices {
                ui.label(RichText::new(format!("• {}", capitalized(n))).color(pal.warn));
            }
            if let (Some(s), Some(b)) = (app.session.as_ref(), &d.book) {
                let (own, library) =
                    if d.way == Way::Update { (Some(r.target), r.source) } else { (r.source, Some(r.target)) };
                let sides = [("En la obra", &s.doc().catalog, own), ("En la biblioteca", &b.file.doc.catalog, library)];
                carry_ui::both_lists(ui, &pal, "comparar", sides);
            }
            for why in d.conflicts(app, r) {
                let text = format!("Con lo marcado no se puede: {why}");
                let l = ui.label(RichText::new(text).color(pal.error));
                mark(ui.ctx(), "comparar.no_junto", l.rect);
            }
        }
    }
}

fn asking(
    ui: &mut egui::Ui,
    app: &NeoApp,
    d: &CompareDraft,
    r: &Row,
    lost: &Lost,
    who: (&str, &str),
) -> Option<MissingPart> {
    let (own, library) = (app.session.as_ref()?.doc(), &d.book.as_ref()?.file.doc);
    let (to, from) = if d.way == Way::Update { (own, library) } else { (library, own) };
    let price = |doc: &neodapus_app::ProjectDocument, id| doc.catalog.resources.get(id).and_then(|r| r.price);
    let (own, new) = (price(to, r.target), price(from, r.source?)?);
    let answer = d.answers.get(&r.target).copied();
    missing_part(ui, app, "comparar", &Asking { lost, own, new, set: &to.catalog.currencies, who, answer })
}

/// `true` si se eligió pasar su precio.
fn priced(d: &CompareDraft, r: &Row) -> bool {
    d.choice.get(&r.target).is_some_and(|c| c.contains(&Datum::Price))
}

fn differences(
    ui: &mut egui::Ui,
    d: &CompareDraft,
    i: usize,
    r: &Row,
    (project, warn): (&str, egui::Color32),
    some: &[Difference],
    asked: &mut Option<Asked>,
) {
    let Some(first) = some.first() else { return };
    let titles = r.differences().first() == Some(first);
    let chosen = d.choice.get(&r.target);
    // Las cuatro columnas miden lo mismo en las dos partes de la lista.
    let name = 150.0;
    let width = ((ui.available_width() - name - 40.0) / 3.0).clamp(150.0, 260.0);
    let notes_width = (ui.available_width() - name - 2.0 * width - 40.0).max(120.0);
    let cell = |ui: &mut egui::Ui, text: &str, strong: bool, whole: bool| {
        ui.scope(|ui| {
            ui.set_width(width);
            let t = RichText::new(text);
            let t = if strong { t.strong() } else { t };
            let l = egui::Label::new(t);
            ui.add(if whole { l.wrap() } else { l.truncate() }).on_hover_text(text);
        });
    };
    let muted = ui.visuals().weak_text_color();
    let id = ("comparar_datos", r.target, titles);
    egui::Grid::new(id).num_columns(4).spacing([12.0, 4.0]).striped(true).show(ui, |ui| {
        if titles {
            ui.label("");
            cell(ui, &format!("En la obra «{project}»"), true, false);
            cell(ui, &format!("En la biblioteca «{}»", d.library.name), true, false);
            ui.label("");
            ui.end_row();
        }
        for x in some {
            let mut on = chosen.is_some_and(|c| c.contains(&x.datum));
            let c = ui
                .scope(|ui| {
                    ui.set_width(name);
                    ui.add_enabled(x.blocked.is_none(), egui::Checkbox::new(&mut on, &x.label))
                })
                .inner;
            mark(ui.ctx(), format!("comparar.dato.{}", x.label), c.rect);
            if c.changed() {
                *asked = Some(Asked::Datum(i, x.datum, on));
            }
            let (own, library) = if d.way == Way::Update { (&x.here, &x.there) } else { (&x.there, &x.here) };
            // El precio se lee completo; lo demás puede ser un texto largo.
            let whole = x.datum == Datum::Price;
            cell(ui, own, false, whole);
            cell(ui, library, false, whole);
            let mut notes: Vec<String> = x.blocked.iter().map(|b| format!("No se puede: {b}")).collect();
            notes.extend(x.notices.iter().map(|n| capitalized(&n.to_string())));
            // Con su ancho fijo: si no, el renglón crece hasta llenar el detalle.
            ui.scope(|ui| {
                ui.set_width(notes_width);
                // Lo que quedaría distinto de como se lee hoy, con el color de los avisos.
                let changes = x.notices.iter().any(|n| matches!(n, Notice::PriceInOtherUnit { .. }));
                let color = if changes { warn } else { muted };
                let l = ui.add(egui::Label::new(RichText::new(notes.join(". ")).small().color(color)).wrap());
                mark(ui.ctx(), format!("comparar.nota.{}", x.label), l.rect);
            });
            ui.end_row();
        }
    });
}

/// Uno que la biblioteca no tiene.
fn new_detail(ui: &mut egui::Ui, app: &NeoApp, d: &CompareDraft, i: usize, r: &PreviewRow, asked: &mut Option<Asked>) {
    let pal = app.palette;
    let (Some(s), Some(b)) = (app.session.as_ref(), &d.book) else { return };
    ui.label(RichText::new(format!("{} · {} · {}", r.kind.label(), r.code, r.description)).strong());
    let price = super::resource_copy::price_text(r.price.as_ref(), &s.doc().catalog.currencies, app);
    let date = r.price.map(|p| format!(", {}", p.date.format("%d/%m/%Y"))).unwrap_or_default();
    ui.label(format!("{} · {price}{date}", r.unit));
    match &r.outcome {
        Outcome::Refused(why) => {
            for w in why {
                ui.label(RichText::new(capitalized(w)).color(pal.error));
            }
        }
        _ => {
            ui.label("Entra con su ficha, sus fórmulas y su precio, sin convertir nada.");
            if takes_supplier(r.kind)
                && let Some(chosen) = supplier_choice(ui, &b.file.doc.catalog, r, "comparar", "En la biblioteca")
            {
                *asked = Some(Asked::Supplier(i, chosen));
            }
        }
    }
    for n in &r.notices {
        let color = if n.needs_consent() { pal.error } else { pal.warn };
        ui.label(RichText::new(format!("• {}", capitalized(&n.to_string()))).color(color));
    }
}
