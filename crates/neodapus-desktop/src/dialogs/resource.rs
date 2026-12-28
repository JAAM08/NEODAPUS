//! Ficha de un recurso (`docs/DISEÑO_M1.2.md` §7.3) y los diálogos de alta por
//! naturaleza, eliminación, conversión y deshacer con otra clave.
//!
//! Aquí solo se escribe y se muestra: qué se admite lo dice
//! [`neodapus_app::resources`], igual que en las celdas.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use chrono::{Local, NaiveDate, Utc};
use egui::{Align, Key, Layout, RichText};
use neodapus_app::resources::{COMMON_UNITS, RemovalPlan, ResourceForm, problems, removal_plan, usual_unit};
use neodapus_app::{CURRENCIES_PATH, Command, ProjectDocument, Session, cost_ops};
use neodapus_domain::text::natural_cmp;
use neodapus_domain::{
    Catalog, CodeOwner, CostPart, FormField, FormProblem, Ownership, PercentBase, Provenance, Resource,
    ResourceFieldKind, ResourceId, ResourceKind, ResourceStatus, ResourceSubkind, takes_supplier,
};

use crate::app::NeoApp;
use crate::script::mark;
use crate::theme::Palette;

/// Fecha de hoy en el equipo del usuario.
pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// Pestañas de la ficha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormTab {
    General,
    Price,
    Formulas,
    Kind,
    More,
    /// Los personalizados que valen para su naturaleza (M1.2.8).
    Fields,
    Documents,
}

impl FormTab {
    pub const ALL: [FormTab; 7] =
        [Self::General, Self::Price, Self::Formulas, Self::Kind, Self::More, Self::Fields, Self::Documents];
    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Price => "Precio",
            Self::Formulas => "Fórmulas e índices",
            Self::Kind => "Datos del tipo",
            Self::More => "Datos adicionales",
            Self::Fields => "Campos",
            Self::Documents => "Documentos",
        }
    }
    /// Pestaña en que se captura un dato.
    fn of(field: FormField) -> Self {
        use FormField as F;
        match field {
            F::Code
            | F::UserCode
            | F::Description
            | F::Unit
            | F::Subkind
            | F::Compound
            | F::Family
            | F::Status
            | F::Date => Self::General,
            F::National | F::Foreign | F::PriceDate | F::Supplier => Self::Price,
            F::Formula(_) | F::Index(_) => Self::Formulas,
            F::Weight | F::Inegi | F::Specs => Self::More,
            F::Values | F::Value(_) => Self::Fields,
            _ => Self::Kind,
        }
    }
}

/// Ficha abierta.
pub struct FormDialog {
    pub form: ResourceForm,
    pub tab: FormTab,
    /// Ya se intentó aceptar: se señalan también los datos que faltan.
    attempted: bool,
    /// Llevar el cursor a la clave en el siguiente cuadro.
    focus_code: bool,
    /// Se pidió cancelar con algo escrito: se confirma antes de perderlo.
    discarding: bool,
    /// Falla al guardar que no es de un dato.
    error: Option<String>,
    /// Datos que ya se han enseñado en esta ficha: su cuadro de texto ya es de ella.
    seen: BTreeSet<String>,
    /// Se pidió dejar la ficha e ir al recurso que ya tiene esa clave.
    go_to: Option<ResourceId>,
    /// Se pidió revertir la homologación en la que se sustituyó ese recurso.
    revert: Option<ResourceId>,
    /// Se llamó desde «Todos»: el botón «Catálogo» busca en todas las naturalezas.
    from_all: bool,
    /// Se pidió el buscador con el botón «Catálogo» (manual, pág. 61).
    catalog: bool,
    /// Se pidió copiar el que la biblioteca activa tiene con esa clave.
    from_library: Option<ResourceId>,
}

impl FormDialog {
    /// Si está preguntando por los cambios que se perderían.
    pub fn is_discarding(&self) -> bool {
        self.discarding
    }

    fn new(form: ResourceForm) -> Self {
        let focus_code = form.is_new();
        Self {
            form,
            tab: FormTab::General,
            attempted: false,
            focus_code,
            discarding: false,
            error: None,
            seen: BTreeSet::new(),
            go_to: None,
            revert: None,
            from_all: false,
            catalog: false,
            from_library: None,
        }
    }

    pub fn for_new(kind: ResourceKind) -> Self {
        Self::new(ResourceForm::for_new(kind, today()))
    }

    pub fn for_new_from_all(kind: ResourceKind) -> Self {
        Self { from_all: true, ..Self::for_new(kind) }
    }

    pub fn for_edit(doc: &ProjectDocument, id: ResourceId) -> Option<Self> {
        doc.catalog.resources.get(id).map(|r| Self::new(ResourceForm::for_edit(r)))
    }

    /// Al cerrar la ventana: si hay algo escrito, hace la misma pregunta que Esc y
    /// contesta `true` (F-02).
    pub fn ask_before_losing(&mut self) -> bool {
        self.discarding |= self.form.is_touched(today());
        self.discarding
    }

    pub fn asks_to_discard(&self) -> bool {
        self.discarding
    }

    /// `true` si el problema se muestra ya. En un alta no se reclama lo que falta
    /// hasta intentar aceptar.
    fn shows(&self, field: FormField) -> bool {
        let f = &self.form;
        self.attempted
            || !f.is_new()
            || match field {
                FormField::Code => !f.code.is_empty(),
                FormField::Description => !f.description.is_empty(),
                FormField::Unit => !f.unit.is_empty(),
                FormField::National => !f.national.trim().is_empty(),
                FormField::Subkind => false,
                _ => true,
            }
    }
}

/// Eliminación en espera de confirmar.
pub struct RemovalDialog {
    pub ids: Vec<ResourceId>,
    /// Desactivar también los que están en uso.
    pub deactivate_used: bool,
}

/// Conversión a otra naturaleza.
pub struct ConvertDialog {
    pub id: ResourceId,
    pub kind: ResourceKind,
    pub subkind: Option<ResourceSubkind>,
}

/// Deshacer necesita otra clave (RN‑05).
pub struct UndoCodeDialog {
    /// Claves ya elegidas en este mismo deshacer.
    pub codes: BTreeMap<ResourceId, String>,
    pub id: ResourceId,
    pub message: String,
    pub code: String,
}

/// Diálogos de los catálogos. A lo más uno abierto.
#[derive(Default)]
pub struct ResourceDialogs {
    pub form: Option<FormDialog>,
    pub choose_kind: bool,
    pub removal: Option<RemovalDialog>,
    pub convert: Option<ConvertDialog>,
    /// Edición en celda que conviene confirmar antes: aviso y comando.
    pub confirm: Option<(String, Box<Command>)>,
    /// Unidad escrita en una celda que cambia también el costo: se ofrece la ficha (H‑12).
    pub unit: Option<(ResourceId, String)>,
    pub undo_code: Option<UndoCodeDialog>,
}

impl ResourceDialogs {
    pub fn is_open(&self) -> bool {
        self.form.is_some()
            || self.choose_kind
            || self.removal.is_some()
            || self.convert.is_some()
            || self.confirm.is_some()
            || self.unit.is_some()
            || self.undo_code.is_some()
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    if app.session.is_none() {
        app.dialogs.resource = ResourceDialogs::default();
        return;
    }
    form(app, ctx);
    choose_kind(app, ctx);
    removal(app, ctx);
    convert(app, ctx);
    confirm(app, ctx);
    unit(app, ctx);
    undo_code(app, ctx);
}

// ---------------------------------------------------------------- la ficha

enum Answer {
    Accept { another: bool },
    Cancel,
}

/// Observaciones de la ficha en este cuadro, para ponerlas junto a su dato.
struct Notes<'a> {
    pal: &'a Palette,
    problems: Vec<&'a FormProblem>,
    warnings: &'a [(FormField, String)],
    seen: &'a RefCell<BTreeSet<String>>,
}

impl Notes<'_> {
    /// Identificador del cuadro de texto de un dato. Todas las fichas usan el mismo, así
    /// que la primera vez olvida lo que se escribió en la ficha anterior.
    fn id(&self, ui: &egui::Ui, key: &str) -> egui::Id {
        let id = egui::Id::unique(("ficha", key));
        if self.seen.borrow_mut().insert(key.to_string()) {
            crate::widgets::forget_undo(ui.ctx(), id);
        }
        id
    }

    /// Bajo el dato: por qué no se acepta, o qué conviene saber.
    fn show(&self, ui: &mut egui::Ui, field: FormField) {
        for p in self.problems.iter().filter(|p| p.field == field) {
            ui.label(RichText::new(capitalized(&p.reason)).small().color(self.pal.error));
        }
        for (_, w) in self.warnings.iter().filter(|(f, _)| *f == field) {
            ui.label(RichText::new(capitalized(w)).small().color(self.pal.warn));
        }
    }

    /// Renglón de texto con su etiqueta y sus observaciones. Devuelve la respuesta.
    fn text(
        &self,
        ui: &mut egui::Ui,
        label: &str,
        field: FormField,
        key: &str,
        text: &mut String,
        width: f32,
    ) -> egui::Response {
        ui.label(label);
        let r = ui
            .vertical(|ui| {
                let bad = self.problems.iter().any(|p| p.field == field);
                let mut edit = egui::TextEdit::singleline(text).id(self.id(ui, key)).desired_width(width);
                if bad {
                    edit = edit.text_color(self.pal.error);
                }
                let r = ui.add(edit);
                mark(ui.ctx(), format!("ficha.{key}"), r.rect);
                self.show(ui, field);
                r
            })
            .inner;
        ui.end_row();
        r
    }
}

pub fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    let mut out: String = c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default();
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

fn form(app: &mut NeoApp, ctx: &egui::Context) {
    // Mientras se captura un proveedor o se ve un registro desde aquí, la ficha espera.
    if app.views.purchasing.is_open() || app.dialogs.search.is_some() || app.dialogs.copy.is_some() {
        return;
    }
    let Some(mut dlg) = app.dialogs.resource.form.take() else { return };
    let pal = app.palette;
    let library = if dlg.form.is_new() { library(app, ctx, dlg.seen.is_empty()) } else { Library::None };
    let mut document_state = std::mem::take(&mut app.views.documents);
    let session = app.session.as_ref().expect("verificado en show");
    let doc = session.doc();
    let (catalog, now) = (&doc.catalog, today());
    let all = dlg.form.problems(catalog, now);
    let warnings = dlg.form.warnings(catalog, now);
    let seen = RefCell::new(std::mem::take(&mut dlg.seen));
    let problems = all.iter().filter(|p| dlg.shows(p.field)).collect();
    let notes = Notes { pal: &pal, problems, warnings: &warnings, seen: &seen };
    let current = dlg.form.id().and_then(|id| catalog.resources.get(id));
    let merged = current.is_some_and(|r| r.status == ResourceStatus::Merged);
    let mut answer = None;
    let mut multiline_focus = false;
    let mut ask = None;
    let place = app.place();
    let mut document_ask = None;
    let screen = ctx.content_rect();
    egui::Modal::new(egui::Id::unique("ficha_de_recurso")).show(ctx, |ui| {
        ui.set_width(660.0_f32.min(screen.width() - 40.0));
        let kind = dlg.form.kind();
        ui.horizontal(|ui| {
            let title = match current {
                None => format!("Alta · {}", kind.label()),
                Some(r) => format!("{} · {}", kind.label(), r.code),
            };
            ui.heading(title);
            if let Some(r) = current.filter(|r| r.status != ResourceStatus::Active) {
                ui.label(RichText::new(r.status.label()).color(pal.warn));
            }
        });
        ui.horizontal(|ui| {
            for t in FormTab::ALL {
                let bad = notes.problems.iter().any(|p| FormTab::of(p.field) == t);
                let text = RichText::new(t.label()).color(if bad { pal.error } else { pal.text });
                let r = ui.selectable_label(dlg.tab == t, text);
                mark(ui.ctx(), format!("ficha.pestana.{}", t.label()), r.rect);
                if r.clicked() {
                    dlg.tab = t;
                }
            }
        });
        ui.separator();
        // Alto fijo: la ventana no salta al cambiar de pestaña.
        let height = 380.0_f32.min(screen.height() - 200.0);
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), height), Layout::top_down(Align::Min), |ui| {
            ui.set_min_height(height);
            egui::ScrollArea::vertical().id_salt("ficha_datos").auto_shrink([false, false]).show(ui, |ui| {
                if dlg.tab == FormTab::Documents {
                    // También en un homologado se ven y se abren.
                    return document_ask = documents(ui, app.palette, place, catalog, current, &mut document_state);
                }
                ui.add_enabled_ui(!merged, |ui| match dlg.tab {
                    FormTab::General => general(ui, app, &library, &mut dlg, &notes, &mut multiline_focus),
                    FormTab::Price => ask = price(ui, session, &mut dlg.form, &notes),
                    FormTab::Formulas => formulas(ui, doc, &mut dlg.form, &notes),
                    FormTab::Kind => kind_data(ui, &mut dlg.form, &notes, &mut multiline_focus),
                    FormTab::More => more(ui, &mut dlg.form, &notes, &mut multiline_focus),
                    FormTab::Fields => fields(ui, session, &mut dlg.form, &notes, &mut multiline_focus),
                    FormTab::Documents => {}
                });
            });
        });
        ui.separator();
        if let Some(r) = current {
            let asked = merges(ui, &pal, catalog, r, dlg.form.is_touched(now));
            (dlg.go_to, dlg.revert) = (dlg.go_to.or(asked.0), asked.1);
        }
        if let Some(e) = &dlg.error {
            ui.label(RichText::new(e).color(pal.error));
        }
        if dlg.discarding {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Hay datos sin guardar en la ficha. ¿Descartarlos?").color(pal.warn));
                let r = ui.button("Descartar");
                mark(ui.ctx(), "ficha.descartar", r.rect);
                if r.clicked() {
                    answer = Some(Answer::Cancel);
                }
                let r = ui.button("Seguir editando");
                mark(ui.ctx(), "ficha.seguir", r.rect);
                if r.clicked() {
                    dlg.discarding = false;
                }
            });
        } else {
            ui.horizontal(|ui| {
                if !notes.problems.is_empty() {
                    let n = notes.problems.len();
                    ui.label(RichText::new(format!("{n} dato(s) por corregir")).small().color(pal.error));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let r = ui.add_enabled(!merged, egui::Button::new(RichText::new("Aceptar").strong()));
                    mark(ui.ctx(), "ficha.aceptar", r.rect);
                    if r.on_hover_text("Enter").clicked() {
                        answer = Some(Answer::Accept { another: false });
                    }
                    if dlg.form.is_new() {
                        let r = ui.button("Aceptar y nuevo");
                        mark(ui.ctx(), "ficha.aceptar_y_nuevo", r.rect);
                        if r.on_hover_text("Ctrl+Enter").clicked() {
                            answer = Some(Answer::Accept { another: true });
                        }
                    }
                    let r = ui.button("Cancelar");
                    mark(ui.ctx(), "ficha.cancelar", r.rect);
                    if r.on_hover_text("Esc").clicked() {
                        answer = Some(Answer::Cancel);
                    }
                });
            });
        }
        // Enter acepta desde cualquier renglón de texto; sobre un botón o una lista
        // hace lo suyo, y en un texto de varios renglones agrega uno.
        let (enter, esc) = ui.input(|i| (enter_pressed(&i.events), i.key_pressed(Key::Escape)));
        let (enter, command) = (enter.is_some(), enter.is_some_and(|m| m.command));
        let free = ui.ctx().memory(|m| m.focused().is_none()) && !egui::Popup::is_any_open(ui.ctx());
        if enter && !merged && !dlg.discarding && ((command && dlg.form.is_new()) || (free && !multiline_focus)) {
            answer = Some(Answer::Accept { another: command && dlg.form.is_new() });
        }
        if esc && !egui::Popup::is_any_open(ui.ctx()) {
            if dlg.discarding {
                dlg.discarding = false;
            } else {
                answer = Some(Answer::Cancel);
            }
        }
    });
    drop(notes);
    dlg.seen = seen.into_inner();
    app.views.documents = document_state;
    if let Some(id) = dlg.go_to {
        app.queue.push(crate::actions::Action::SelectResource(id));
        return;
    }
    if let Some(id) = dlg.revert {
        app.queue.push(crate::actions::Action::RevertMerge(id));
        return;
    }
    if std::mem::take(&mut dlg.catalog) {
        let kind = (!dlg.from_all).then(|| dlg.form.kind());
        app.open_search(ctx, kind, super::resource_search::Target::Form);
        app.dialogs.resource.form = Some(dlg);
        return;
    }
    if let (Some(id), Library::Ready(book)) = (dlg.from_library.take(), library) {
        let picks = vec![neodapus_app::transfer::Pick::new(0, id)];
        app.dialogs.copy = Some(super::resource_copy::CopyDraft::new(app, vec![book], picks, 0));
        app.dialogs.resource.form = Some(dlg);
        return;
    }
    // También al aceptar: lo escrito en la descripción de un documento se aplica.
    // Una que no se admite deja abierta la ficha, con lo escrito y el motivo.
    if let Some((owner, asks)) = document_ask
        && !crate::views::documents::run_all(app, owner, asks)
    {
        app.dialogs.resource.form = Some(dlg);
        return;
    }
    // Ni con el aviso ya a la vista: aceptar otra vez no pierde lo escrito.
    if matches!(answer, Some(Answer::Accept { .. })) && !crate::views::documents::accept_written(app) {
        app.dialogs.resource.form = Some(dlg);
        return;
    }
    match answer {
        None => {
            app.dialogs.resource.form = Some(dlg);
            use crate::views::purchasing::{history, suppliers};
            match ask {
                Some(PriceAsk::AddSupplier) => suppliers::open(app, None, suppliers::Origin::Resource),
                Some(PriceAsk::Record(id, i)) => history::open(app, id, i),
                None => {}
            }
        }
        Some(Answer::Cancel) => {
            if dlg.form.is_touched(now) && !dlg.discarding && !merged {
                dlg.discarding = true;
                app.dialogs.resource.form = Some(dlg);
            }
        }
        Some(Answer::Accept { another }) => accept(app, dlg, another),
    }
}

/// Los documentos del recurso. No esperan a Aceptar: se agregan y se quitan al momento.
fn documents(
    ui: &mut egui::Ui,
    pal: Palette,
    place: neodapus_domain::FileKind,
    catalog: &Catalog,
    current: Option<&Resource>,
    st: &mut crate::views::documents::DocumentsState,
) -> Option<(neodapus_domain::AttachmentOwner, Vec<crate::views::documents::Ask>)> {
    let Some(r) = current else {
        let l = ui.label("Acepte primero la ficha. Después de darlo de alta se le pueden agregar documentos.");
        mark(ui.ctx(), "documentos.alta", l.rect);
        return None;
    };
    let owner = neodapus_domain::AttachmentOwner::Resource(r.id);
    let asks = crate::views::documents::list(ui, &pal, place, catalog, owner, st, 190.0);
    let text = "Los cambios de esta pestaña se hacen al momento, sin esperar a «Aceptar». Ctrl+Z los deshace.";
    ui.label(RichText::new(text).small().color(pal.text_muted));
    Some((owner, asks))
}

/// Las teclas modificadoras con que se pulsó Enter en este cuadro. Van en el evento: el
/// estado general ya no tiene Ctrl si se soltó en el mismo cuadro (N-05).
pub fn enter_pressed(events: &[egui::Event]) -> Option<egui::Modifiers> {
    events.iter().find_map(|e| match e {
        egui::Event::Key { key: Key::Enter, pressed: true, modifiers, .. } => Some(*modifiers),
        _ => None,
    })
}

fn accept(app: &mut NeoApp, mut dlg: FormDialog, another: bool) {
    let Some(session) = app.session.as_mut() else { return };
    dlg.attempted = true;
    dlg.error = None;
    match dlg.form.command(&session.doc().catalog, Utc::now(), today()) {
        Err(list) => {
            // A la pestaña del primer dato por corregir.
            if !list.iter().any(|p| FormTab::of(p.field) == dlg.tab)
                && let Some(p) = list.first()
            {
                dlg.tab = FormTab::of(p.field);
            }
            app.dialogs.resource.form = Some(dlg);
        }
        Ok(None) => {}
        Ok(Some(cmd)) => {
            let (label, kind) = (cmd.label(), dlg.form.kind());
            match app.try_execute(cmd) {
                Ok(effect) => {
                    app.log.success(format!("{label}. Ctrl+Z para deshacer."));
                    if dlg.form.is_new() {
                        app.warn_if_hidden(&effect.resources);
                    }
                    if another {
                        // La siguiente ficha empieza con la misma clasificación.
                        let mut next = FormDialog { from_all: dlg.from_all, ..FormDialog::for_new(kind) };
                        (next.form.subkind, next.form.family) = (dlg.form.subkind, dlg.form.family);
                        app.dialogs.resource.form = Some(next);
                    }
                }
                Err(e) => {
                    dlg.error = Some(capitalized(&e.to_string()));
                    app.dialogs.resource.form = Some(dlg);
                }
            }
        }
    }
}

fn grid(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([14.0, 7.0]).min_col_width(130.0).show(ui, add);
}

/// Lista con una opción vacía.
fn pick<T: Copy + PartialEq>(ui: &mut egui::Ui, key: &str, value: &mut Option<T>, none: &str, options: &[(T, String)]) {
    let shown = value.and_then(|v| options.iter().find(|(o, _)| *o == v)).map_or(none, |(_, l)| l);
    let r = egui::ComboBox::from_id_salt(("ficha", key)).selected_text(shown).width(230.0).show_ui(ui, |ui| {
        let r = ui.selectable_value(value, None, none);
        mark(ui.ctx(), format!("ficha.{key}.ninguno"), r.rect);
        for (i, (v, label)) in options.iter().enumerate() {
            let r = ui.selectable_value(value, Some(*v), label);
            mark(ui.ctx(), format!("ficha.{key}.{i}"), r.rect);
        }
    });
    mark(ui.ctx(), format!("ficha.{key}"), r.response.rect);
}

/// La biblioteca activa, para ofrecer lo que tiene con la clave que se escribe (§6.1).
enum Library {
    None,
    Reading,
    Ready(std::sync::Arc<neodapus_app::sources::Book>),
    Unreadable(String),
}

/// `first` = la ficha se acaba de abrir: se ve si el archivo cambió.
fn library(app: &mut NeoApp, ctx: &egui::Context, first: bool) -> Library {
    let Some(e) = app.prefs.libraries.active() else { return Library::None };
    let own = app.session.as_ref().and_then(|s| s.path());
    if own.is_some_and(|o| neodapus_app::libraries::same_file(o, &e.path)) {
        return Library::None;
    }
    let (path, name, uid) = (e.path.clone(), e.name.clone(), e.file_uid.clone());
    if first {
        app.books.ask_library(ctx, &path, &uid);
    }
    match (app.books.get(&path), app.books.problem(&path)) {
        (Some(b), _) => Library::Ready(b.clone()),
        (None, Some(why)) => Library::Unreadable(format!("No se pudo leer la biblioteca «{name}»: {why}.")),
        (None, None) => Library::Reading,
    }
}

/// Bajo la clave: lo que hay en la biblioteca activa con esa misma clave y naturaleza.
/// `true` si se pidió copiarlo.
fn offer(ui: &mut egui::Ui, app: &NeoApp, library: &Library, f: &ResourceForm, pal: &Palette) -> Option<ResourceId> {
    if f.code.trim().is_empty() {
        return None;
    }
    let small = |ui: &mut egui::Ui, text: String| ui.label(RichText::new(text).small().color(pal.text_muted));
    let book = match library {
        Library::None => return None,
        Library::Reading => {
            small(ui, "Leyendo la biblioteca activa…".into());
            return None;
        }
        Library::Unreadable(why) => {
            small(ui, why.clone());
            return None;
        }
        Library::Ready(b) => b,
    };
    let catalog = &book.file.doc.catalog;
    let id = catalog.resources.find_code(f.kind(), &f.code)?;
    let r = catalog.resources.get(id).filter(|r| r.status == ResourceStatus::Active)?;
    let price = super::resource_copy::price_text(r.price.as_ref(), &catalog.currencies, app);
    let date = r.price.map(|p| format!(" del {}", p.date.format("%d/%m/%Y"))).unwrap_or_default();
    let name = &book.file.doc.info.name;
    let text = format!("Está en la biblioteca «{name}»: {}, {}, {price}{date}.", r.description, r.unit);
    let r = ui.add(egui::Label::new(RichText::new(text).small().color(pal.accent)).wrap());
    mark(ui.ctx(), "ficha.en_la_biblioteca", r.rect);
    let r = ui.small_button("Copiar de la biblioteca…");
    mark(ui.ctx(), "ficha.copiar_de_la_biblioteca", r.rect);
    let tip = "Enseña lo que se va a copiar. Si prefiere uno nuevo, siga capturando.";
    r.on_hover_text(tip).clicked().then_some(id)
}

/// Quién sustituye a un homologado, o a quiénes sustituyó el que se quedó. Contesta a cuál se
/// pidió ir y de cuál se pidió revertir su homologación.
fn merges(
    ui: &mut egui::Ui,
    pal: &crate::theme::Palette,
    catalog: &Catalog,
    r: &Resource,
    touched: bool,
) -> (Option<ResourceId>, Option<ResourceId>) {
    let (mut go_to, mut revert) = (None, None);
    let undo = |ui: &mut egui::Ui, key: String, label: String, tip: &str| {
        let b = ui.add_enabled(!touched, egui::Button::new(label).small());
        mark(ui.ctx(), key, b.rect);
        b.on_disabled_hover_text("Primero acepte o cancele lo que escribió en la ficha").on_hover_text(tip).clicked()
    };
    if let (Some(by), Some(text)) = (r.merged_into, catalog.replacement_text(r)) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Homologado: {text}. Solo se consulta.")).color(pal.warn));
            let b = ui.small_button("Ir a ese recurso");
            mark(ui.ctx(), "ficha.ir_al_que_sustituye", b.rect);
            if b.clicked() {
                go_to = Some(by);
            }
            if undo(ui, "ficha.revertir".into(), "Revertir homologación…".into(), "Ver qué regresa") {
                revert = Some(r.id);
            }
        });
        return (go_to, revert);
    }
    let list = catalog.replaced_by(r.id);
    if list.is_empty() {
        return (go_to, revert);
    }
    let names = list.iter().filter_map(|id| catalog.resources.get(*id));
    let all: Vec<String> = names.map(|x| format!("«{}» {}", x.code, x.description)).collect();
    let codes: Vec<String> =
        list.iter().take(4).filter_map(|id| catalog.resources.get(*id)).map(|x| format!("«{}»", x.code)).collect();
    let more = if list.len() > 4 { format!(" y {} más", list.len() - 4) } else { String::new() };
    ui.horizontal_wrapped(|ui| {
        let l = ui.label(RichText::new(format!("Sustituye a {}{more}.", codes.join(", "))).color(pal.text_muted));
        mark(ui.ctx(), "ficha.sustituye_a", l.rect);
        l.on_hover_text(all.join("\n"));
        for (i, m) in catalog.merges.live_of_target(r.id).enumerate() {
            let day = m.merged_at.with_timezone(&Local).format("%d/%m/%Y");
            if undo(ui, format!("ficha.revertir.{i}"), format!("Revertir la del {day}…"), &m.note) {
                revert = m.sources.first().map(|s| s.resource);
            }
        }
    });
    (go_to, revert)
}

fn general(
    ui: &mut egui::Ui,
    app: &NeoApp,
    library: &Library,
    dlg: &mut FormDialog,
    n: &Notes<'_>,
    multiline: &mut bool,
) {
    use FormField as F;
    let Some(doc) = app.session.as_ref().map(Session::doc) else { return };
    let kind = dlg.form.kind();
    let focus = std::mem::take(&mut dlg.focus_code);
    let f = &mut dlg.form;
    grid(ui, "ficha_general", |ui| {
        ui.label("Naturaleza");
        ui.label(RichText::new(kind.label()).strong());
        ui.end_row();
        let options: Vec<_> =
            ResourceSubkind::ALL.into_iter().filter(|s| s.kind() == kind).map(|s| (s, s.label().to_string())).collect();
        if !options.is_empty() {
            ui.label(if kind == ResourceKind::Tool { "Tipo de factor" } else { "Subtipo" });
            ui.vertical(|ui| {
                let required = matches!(kind, ResourceKind::Equipment | ResourceKind::Subcontract);
                pick(ui, "subtipo", &mut f.subkind, if required { "Elija uno" } else { "Sin especificar" }, &options);
                n.show(ui, F::Subkind);
            });
            ui.end_row();
        }
        ui.label("Clave");
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let bad = n.problems.iter().any(|p| p.field == F::Code);
                let mut edit = egui::TextEdit::singleline(&mut f.code).id(n.id(ui, "clave")).desired_width(230.0);
                if bad {
                    edit = edit.text_color(n.pal.error);
                }
                let r = ui.add(edit);
                mark(ui.ctx(), "ficha.clave", r.rect);
                if focus {
                    r.request_focus();
                }
                if f.is_new() {
                    let r = ui.button("Catálogo");
                    mark(ui.ctx(), "ficha.catalogo", r.rect);
                    dlg.catalog = r
                        .on_hover_text("Buscar uno que ya existe en la biblioteca o en otra obra, y copiarlo")
                        .clicked();
                }
            });
            n.show(ui, F::Code);
        });
        ui.end_row();
        // §6.1: si la clave ya existe, se puede ir a ese recurso. La de un sustituido lleva al
        // que se quedó, si no hay duda de cuál es.
        let taken = doc.catalog.resources.find_code(kind, &f.code).filter(|id| Some(*id) != f.id());
        if let Some(id) = taken.filter(|_| f.is_new()) {
            let (id, text) = match doc.catalog.code_owner(kind, &f.code) {
                CodeOwner::One { id, own: false } => (id, "Ir al recurso que lo sustituye"),
                _ => (id, "Ir al recurso que ya la tiene"),
            };
            ui.label("");
            let r = ui.small_button(text);
            mark(ui.ctx(), "ficha.ir_al_recurso", r.rect);
            if r.on_hover_text("Cierra esta alta sin guardarla").clicked() {
                dlg.go_to = Some(id);
            }
            ui.end_row();
        } else if f.is_new() {
            ui.label("");
            dlg.from_library = ui.vertical(|ui| offer(ui, app, library, f, n.pal)).inner;
            ui.end_row();
        }
        n.text(ui, "Clave de usuario", F::UserCode, "clave_usuario", &mut f.user_code, 230.0);
        ui.label("Descripción");
        ui.vertical(|ui| {
            let edit = egui::TextEdit::multiline(&mut f.description).id(n.id(ui, "descripcion"));
            let r = ui.add(edit.desired_rows(3).desired_width(460.0));
            mark(ui.ctx(), "ficha.descripcion", r.rect);
            *multiline |= r.has_focus();
            n.show(ui, F::Description);
        });
        ui.end_row();
        ui.label("Unidad");
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut f.unit).id(n.id(ui, "unidad")).desired_width(90.0));
                mark(ui.ctx(), "ficha.unidad", r.rect);
                egui::ComboBox::from_id_salt("ficha_unidades").selected_text("Usuales").width(90.0).show_ui(ui, |ui| {
                    for u in COMMON_UNITS {
                        if ui.selectable_label(f.unit == u, u).clicked() {
                            f.unit = u.to_string();
                        }
                    }
                });
                // Solo en un alta con la unidad vacía; la acepta el usuario (H‑19).
                if let Some(u) = usual_unit(kind).filter(|_| f.is_new() && f.unit.trim().is_empty()) {
                    let r = ui.small_button(format!("Usar {u}"));
                    mark(ui.ctx(), "ficha.unidad_sugerida", r.rect);
                    if r.on_hover_text("La unidad habitual en esta naturaleza; puede escribir otra").clicked() {
                        f.unit = u.to_string();
                    }
                }
                if let Some(b) = PercentBase::from_unit(&f.unit) {
                    ui.label(
                        RichText::new(format!("Porcentual sobre {}: sin costo propio; se calcula en M1.3.", b.label()))
                            .small()
                            .color(n.pal.text_muted),
                    );
                }
            });
            n.show(ui, F::Unit);
            // Decisión de NEODAPUS (bitácora D-081): también se admite por pieza.
            if kind == ResourceKind::Tool && !f.unit.trim().is_empty() && !PercentBase::has_sign(&f.unit) {
                let text = "Con esta unidad lleva costo propio. La herramienta de mano y el equipo de seguridad \
                            suelen ir como (%)mo, sin costo.";
                ui.label(RichText::new(text).small().color(n.pal.text_muted));
            }
        });
        ui.end_row();
        n.text(ui, "Fecha", F::Date, "fecha", &mut f.date, 100.0);
        ui.label("Familia");
        ui.vertical(|ui| {
            let mut families: Vec<_> =
                doc.catalog.families.all().iter().map(|x| (x.id, doc.catalog.families.label(Some(x.id)))).collect();
            families.sort_by(|a, b| natural_cmp(&a.1, &b.1));
            pick(ui, "familia", &mut f.family, "Sin familia", &families);
            // H‑16: con la lista vacía, cómo crear la primera.
            if families.is_empty() {
                let text = "La obra no tiene familias. Agregue la primera en Insumos › Familias y subfamilias.";
                let r = ui.label(RichText::new(text).small().color(n.pal.text_muted));
                mark(ui.ctx(), "ficha.sin_familias", r.rect);
            }
            n.show(ui, F::Family);
        });
        ui.end_row();
        ui.label("");
        ui.vertical(|ui| {
            match kind {
                ResourceKind::Tool => {}
                ResourceKind::Matrix => {
                    ui.label(RichText::new("Una matriz siempre es compuesta.").small().color(n.pal.text_muted));
                }
                _ => {
                    let r = ui.checkbox(&mut f.is_compound, "Compuesto (su composición se captura en M1.3)");
                    mark(ui.ctx(), "ficha.compuesto", r.rect);
                }
            }
            n.show(ui, F::Compound);
            let r = ui.checkbox(&mut f.active, "Activo");
            mark(ui.ctx(), "ficha.activo", r.rect);
            n.show(ui, F::Status);
        });
        ui.end_row();
    });
}

fn price(ui: &mut egui::Ui, session: &Session, f: &mut ResourceForm, n: &Notes<'_>) -> Option<PriceAsk> {
    use FormField as F;
    let doc = session.doc();
    let set = &doc.catalog.currencies;
    let (mut add_supplier, mut ask) = (false, None);
    let labor = f.kind() == ResourceKind::Labor;
    grid(ui, "ficha_precio", |ui| {
        let what = if labor { "Salario base" } else { "Costo" };
        n.text(ui, &format!("{what} {}", set.national.code), F::National, "nacional", &mut f.national, 140.0);
        match &set.foreign {
            Some(c) => {
                n.text(ui, &format!("{what} {}", c.code), F::Foreign, "extranjero", &mut f.foreign, 140.0);
            }
            None if !f.foreign.is_empty() => {
                n.text(ui, "Costo extranjero", F::Foreign, "extranjero", &mut f.foreign, 140.0);
            }
            None => {
                ui.label("Costo extranjero");
                ui.label(
                    RichText::new(format!("La obra no tiene moneda extranjera ({CURRENCIES_PATH})."))
                        .small()
                        .color(n.pal.text_muted),
                );
                ui.end_row();
            }
        }
        n.text(ui, "Fecha del precio", F::PriceDate, "fecha_precio", &mut f.price_date, 100.0);
        if f.price_date.trim().is_empty() {
            ui.label("");
            ui.label(RichText::new("Vacía: la de hoy, si captura un costo.").small().color(n.pal.text_muted));
            ui.end_row();
        }
        if takes_supplier(f.kind()) {
            ui.label("Proveedor por omisión");
            ui.vertical(|ui| {
                add_supplier = crate::views::purchasing::suppliers::picker(
                    ui,
                    n.pal,
                    &doc.catalog,
                    "ficha.proveedor",
                    &mut f.supplier,
                    "Sin proveedor",
                    false,
                );
                n.show(ui, F::Supplier);
            });
            ui.end_row();
        }
    });
    let (r, _) = f.read(today());
    if let (Some(p), Some(old)) = (r.price, f.id().and_then(|id| doc.catalog.resources.get(id)).and_then(|r| r.price))
        && p != old
        && p.date == today()
        && f.price_date.trim() == old.date.format("%d/%m/%Y").to_string()
        && old.date != today()
    {
        ui.label(
            RichText::new("Al aceptar, el costo nuevo queda con la fecha de hoy; escriba otra si no es la suya.")
                .small()
                .color(n.pal.text_muted),
        );
    }
    let old = f.id().and_then(|id| doc.catalog.resources.get(id)).and_then(|r| r.price);
    if old.is_some() && r.price.is_none() && !r.needs_cost() {
        let text = "Al aceptar, el recurso queda sin precio; el que tenía se conserva en su historial.";
        ui.label(RichText::new(text).small().color(n.pal.text_muted));
    }
    crate::widgets::section(ui, n.pal, "Cálculo");
    steps(ui, doc, &r, n.pal);
    if let Some(id) = f.id()
        && doc.catalog.prices.of(id).is_some_and(|h| !h.records().is_empty())
    {
        crate::widgets::section(ui, n.pal, "Historial");
        if let Some(i) = crate::views::purchasing::history::table(ui, doc, id, n.pal, "ficha") {
            ask = Some(PriceAsk::Record(id, i));
        }
    }
    if add_supplier { Some(PriceAsk::AddSupplier) } else { ask }
}

/// Lo que se pide desde «Precio» y se hace en su propio diálogo.
#[derive(Clone, Copy)]
enum PriceAsk {
    AddSupplier,
    /// Ver un registro del historial.
    Record(ResourceId, usize),
}

/// Lo que hay que decir donde se vea el costo final de una categoría (hallazgo H-15).
/// Se quita en M1.4, cuando el cálculo use el salario real.
pub const BASE_SALARY_ONLY: &str =
    "Calculado con el salario base. Todavía no incluye el FASAR ni el salario real, que llegan en M1.4.";

/// Partes convertidas, fórmulas y costos de lo escrito, sin guardar nada.
fn steps(ui: &mut egui::Ui, doc: &ProjectDocument, r: &neodapus_domain::Resource, pal: &Palette) {
    let (snapshot, s) = match cost_ops::breakdown(doc, r) {
        None => {
            let text = match (r.percent_base, r.is_compound) {
                (Some(b), _) => {
                    format!("Se calculará como porcentaje de {} al usarse en una matriz (M1.3).", b.label())
                }
                (None, true) => "Su costo saldrá de su composición (M1.3); mientras tanto se puede capturar.".into(),
                _ if r.subkind == Some(ResourceSubkind::EquipmentHourly) => {
                    "Su costo saldrá del análisis de costo horario (M1.5); mientras tanto se puede capturar.".into()
                }
                _ => "Escriba el costo para ver el cálculo.".into(),
            };
            ui.label(RichText::new(text).color(pal.text_muted));
            return;
        }
        Some(Err(e)) => {
            ui.label(RichText::new(capitalized(&e)).color(pal.error));
            return;
        }
        Some(Ok(x)) => x,
    };
    let project = &doc.catalog.currencies.project;
    let rounding = doc.info.rounding;
    let money = |v| project.format(neodapus_domain::Money(v), rounding.unit_price_decimals, rounding.strategy);
    let part = |ui: &mut egui::Ui, name: &str, b, formula: &str, f: &Option<Result<rust_decimal::Decimal, String>>| {
        let Some(b) = b else { return };
        ui.label(name);
        ui.label(RichText::new(money(b)).monospace());
        ui.label(if formula.is_empty() { RichText::new("sin fórmula").color(pal.text_muted) } else { formula.into() });
        match f {
            Some(Ok(v)) => ui.label(RichText::new(money(*v)).monospace()),
            Some(Err(e)) => ui.label(RichText::new("Error").color(pal.error)).on_hover_text(e),
            None => ui.label(""),
        };
        ui.end_row();
    };
    egui::Grid::new("ficha_calculo").num_columns(4).spacing([18.0, 3.0]).show(ui, |ui| {
        for h in ["Parte", &format!("Convertida a {}", project.code), "Fórmula", "Resultado"] {
            ui.label(RichText::new(h).small().strong().color(pal.text_muted));
        }
        ui.end_row();
        part(ui, "Nacional", s.converted.national, &snapshot.formula_national, &s.national);
        part(ui, "Extranjera", s.converted.foreign, &snapshot.formula_foreign, &s.foreign);
    });
    ui.horizontal(|ui| {
        ui.label("Costo base:");
        ui.label(RichText::new(money(s.result.base.0)).monospace());
        ui.add_space(12.0);
        ui.label(RichText::new("Costo final:").strong());
        let r = match &s.result.final_cost {
            Ok(v) => ui.label(RichText::new(money(v.0)).monospace().strong()),
            Err(e) => ui.label(RichText::new(capitalized(e)).color(pal.error)),
        };
        mark(ui.ctx(), "ficha.costo_final", r.rect);
    });
    if r.kind == ResourceKind::Labor {
        ui.label(RichText::new(BASE_SALARY_ONLY).small().color(pal.text_muted));
    }
}

fn formulas(ui: &mut egui::Ui, doc: &ProjectDocument, f: &mut ResourceForm, n: &Notes<'_>) {
    let kind = f.kind();
    grid(ui, "ficha_formulas", |ui| {
        for (i, part) in CostPart::ALL.into_iter().enumerate() {
            let (label, key) = match part {
                CostPart::National => ("Fórmula nacional", "formula_nacional"),
                CostPart::Foreign => ("Fórmula extranjera", "formula_extranjera"),
            };
            n.text(ui, label, FormField::Formula(part), key, &mut f.formulas[i], 440.0);
            ui.label("");
            let general = doc.catalog.formulas.get(kind, part);
            let text = match (f.formulas[i].trim().is_empty(), general) {
                (true, Some(g)) => format!("Vacía: usa la general de {}, «{g}».", kind.catalog_label()),
                (true, None) => "Vacía y sin fórmula general: el costo final es igual al convertido.".into(),
                (false, Some(g)) => format!("Sustituye a la general, «{g}»."),
                (false, None) => format!("Puede usar: {}.", neodapus_calc::resource_cost::cost_words(part).join(", ")),
            };
            ui.label(RichText::new(text).small().color(n.pal.text_muted));
            ui.end_row();
        }
    });
    crate::widgets::section(ui, n.pal, "Índices");
    egui::Grid::new("ficha_indices").num_columns(6).spacing([10.0, 6.0]).show(ui, |ui| {
        for (row, note) in [(0, "Para la fórmula nacional"), (3, "Para la fórmula extranjera")] {
            for (i, text) in f.indices.iter_mut().enumerate().skip(row).take(3) {
                ui.label(format!("Índice {}", i + 1));
                ui.vertical(|ui| {
                    let key = format!("indice{}", i + 1);
                    let edit = egui::TextEdit::singleline(text).id(n.id(ui, &key));
                    let r = ui.add_sized([80.0, 20.0], edit);
                    mark(ui.ctx(), format!("ficha.{key}"), r.rect);
                    n.show(ui, FormField::Index(i as u8 + 1));
                });
            }
            ui.label(RichText::new(note).small().color(n.pal.text_muted));
            ui.end_row();
        }
    });
    crate::widgets::section(ui, n.pal, "Prueba con lo capturado");
    steps(ui, doc, &f.read(today()).0, n.pal);
}

fn kind_data(ui: &mut egui::Ui, f: &mut ResourceForm, n: &Notes<'_>, multiline: &mut bool) {
    use FormField as F;
    let provenance = Provenance::ALL.map(|p| (p, p.label().to_string()));
    let kind = f.kind();
    match kind {
        ResourceKind::Material => grid(ui, "ficha_tipo", |ui| {
            n.text(ui, "Marca", F::Brand, "marca", &mut f.brand, 260.0);
            n.text(ui, "País", F::Country, "pais", &mut f.country, 260.0);
            ui.label("Origen");
            pick(ui, "origen", &mut f.provenance, "Sin especificar", &provenance);
            ui.end_row();
        }),
        ResourceKind::Labor => {
            grid(ui, "ficha_tipo", |ui| {
                n.text(ui, "Clase de riesgo IMSS", F::ImssClass, "clase_imss", &mut f.imss_class, 160.0);
            });
            ui.label(
                RichText::new("El factor de salario real y el salario real se calculan en M1.4.")
                    .small()
                    .color(n.pal.text_muted),
            );
        }
        ResourceKind::Equipment => {
            grid(ui, "ficha_tipo", |ui| {
                ui.label("Propiedad");
                pick(
                    ui,
                    "propiedad",
                    &mut f.ownership,
                    "Sin especificar",
                    &Ownership::ALL.map(|o| (o, o.label().to_string())),
                );
                ui.end_row();
                let r = n.text(ui, "Propietario", F::Owner, "propietario", &mut f.owner, 260.0);
                r.on_hover_text("Proveedor del equipo");
                ui.label("Origen");
                pick(ui, "origen", &mut f.provenance, "Sin especificar", &provenance);
                ui.end_row();
                n.text(ui, "Marca", F::Brand, "marca", &mut f.brand, 260.0);
                n.text(ui, "Modelo", F::Model, "modelo", &mut f.model, 260.0);
                n.text(ui, "Placas", F::Plates, "placas", &mut f.plates, 160.0);
                n.text(ui, "Número de serie", F::Serial, "serie", &mut f.serial, 260.0);
                n.text(ui, "País", F::Country, "pais", &mut f.country, 260.0);
                n.text(ui, "Capacidad", F::Capacity, "capacidad", &mut f.capacity, 160.0);
                n.text(ui, "Vida útil (horas)", F::UsefulLife, "vida_util", &mut f.useful_life, 100.0);
                n.text(ui, "Horas de uso", F::HoursUsed, "horas_uso", &mut f.hours_used, 100.0);
            });
            ui.label(RichText::new("El costo horario se analiza en M1.5.").small().color(n.pal.text_muted));
        }
        ResourceKind::Subcontract => grid(ui, "ficha_tipo", |ui| {
            ui.label("Alcance");
            ui.vertical(|ui| {
                let edit = egui::TextEdit::multiline(&mut f.scope).id(n.id(ui, "alcance"));
                let r = ui.add(edit.desired_rows(8).desired_width(460.0));
                mark(ui.ctx(), "ficha.alcance", r.rect);
                *multiline |= r.has_focus();
                n.show(ui, F::Scope);
            });
            ui.end_row();
        }),
        _ => {
            ui.label(
                RichText::new(format!("{} no tiene datos particulares en esta etapa.", kind.label()))
                    .color(n.pal.text_muted),
            );
        }
    }
}

fn more(ui: &mut egui::Ui, f: &mut ResourceForm, n: &Notes<'_>, multiline: &mut bool) {
    use FormField as F;
    grid(ui, "ficha_mas", |ui| {
        n.text(ui, "Peso (kg por unidad)", F::Weight, "peso", &mut f.weight, 120.0);
        n.text(ui, "Índice INEGI", F::Inegi, "inegi", &mut f.inegi, 260.0);
        ui.label("Especificaciones");
        ui.vertical(|ui| {
            let edit = egui::TextEdit::multiline(&mut f.specs).id(n.id(ui, "especificaciones"));
            let r = ui.add(edit.desired_rows(10).desired_width(460.0));
            mark(ui.ctx(), "ficha.especificaciones", r.rect);
            *multiline |= r.has_focus();
            n.show(ui, F::Specs);
        });
        ui.end_row();
    });
}

/// Los campos personalizados que valen para este recurso. Uno calculado solo se ve.
fn fields(ui: &mut egui::Ui, session: &Session, f: &mut ResourceForm, n: &Notes<'_>, multiline: &mut bool) {
    use crate::views::catalog_fields::{FieldCell, field_cell, value_edit};
    let doc = session.doc();
    let own = doc.catalog.fields_for(f.kind());
    if own.is_empty() {
        let text = "No hay campos personalizados para esta naturaleza. Se agregan en Herramientas › Campos.";
        let r = ui.label(RichText::new(text).color(n.pal.text_muted));
        mark(ui.ctx(), "ficha.campos.ninguno", r.rect);
        return;
    }
    n.show(ui, FormField::Values);
    grid(ui, "ficha_campos", |ui| {
        for x in own {
            let help = [&x.description, &x.comment].into_iter().filter(|t| !t.is_empty()).cloned();
            let help = help.collect::<Vec<_>>().join("\n");
            let r = ui.label(x.title());
            if !help.is_empty() {
                r.on_hover_text(help);
            }
            let key = format!("ficha.campo.{}", x.name);
            ui.vertical(|ui| {
                if x.kind == ResourceFieldKind::Formula {
                    let (text, why) = match field_cell(doc, session.costs(), f.base(), x.id) {
                        _ if f.is_new() => ("Se calcula al aceptar".into(), None),
                        FieldCell::Shown(t, why) => (t, why),
                        FieldCell::Empty(why) => ("—".into(), why),
                        FieldCell::Error(e) => ("Error".into(), Some(e)),
                    };
                    let r = ui.label(RichText::new(text).monospace());
                    mark(ui.ctx(), &key, r.rect);
                    let note = why.map(|w| capitalized(&w)).unwrap_or_else(|| format!("= {}", x.expression));
                    ui.label(RichText::new(note).small().color(n.pal.text_muted));
                    return;
                }
                let field = FormField::Value(x.id);
                let bad = n.problems.iter().any(|p| p.field == field).then_some(n.pal.error);
                let mut text = f.value_text(x);
                let id = n.id(ui, &format!("campo.{}", x.id));
                if let Some(r) = value_edit(ui, x, &key, id, &mut text, bad) {
                    *multiline |= x.kind == ResourceFieldKind::Text && r.has_focus();
                }
                f.set_value(x, text);
                n.show(ui, field);
                // Un valor antiguo que no cabe se conserva mientras no se cambie.
                if let FieldCell::Shown(_, Some(why)) = field_cell(doc, session.costs(), f.base(), x.id) {
                    ui.label(RichText::new(capitalized(&why)).small().color(n.pal.warn));
                }
            });
            ui.end_row();
        }
    });
}

// ---------------------------------------------------------------- los demás

/// Ancho de los diálogos cortos.
const WIDTH: f32 = 480.0;

/// Marco de los diálogos cortos: título, contenido y si se pulsó Esc.
pub fn modal(ctx: &egui::Context, id: &str, title: &str, width: f32, add: impl FnOnce(&mut egui::Ui)) -> bool {
    egui::Modal::new(egui::Id::unique(id))
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.heading(title);
            ui.add_space(4.0);
            // Esc cierra primero la lista abierta: se ve antes, porque al dibujarse se cierra.
            let list_open = egui::Popup::is_any_open(ui.ctx());
            add(ui);
            ui.input(|i| i.key_pressed(Key::Escape)) && !list_open && !egui::Popup::is_any_open(ui.ctx())
        })
        .inner
}

/// Botones de un diálogo corto. `Some(true)` = aceptar, `Some(false)` = cancelar.
pub fn buttons(ui: &mut egui::Ui, key: &str, accept: &str, enabled: bool) -> Option<bool> {
    ui.add_space(8.0);
    // Un renglón y no el alto que sobre: el diálogo mide lo que lleva.
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        let ok = ui.add_enabled(enabled, egui::Button::new(RichText::new(accept).strong()));
        mark(ui.ctx(), format!("{key}.aceptar"), ok.rect);
        let no = ui.button("Cancelar");
        mark(ui.ctx(), format!("{key}.cancelar"), no.rect);
        if ok.clicked() { Some(true) } else { no.clicked().then_some(false) }
    })
    .inner
}

/// Alta desde «Todos los recursos»: primero la naturaleza (RN‑07).
fn choose_kind(app: &mut NeoApp, ctx: &egui::Context) {
    if !app.dialogs.resource.choose_kind {
        return;
    }
    let mut picked = None;
    let mut cancel = false;
    let esc = modal(ctx, "elegir_naturaleza", "Agregar recurso", WIDTH, |ui| {
        ui.label("¿De qué naturaleza es?");
        egui::Grid::new("naturalezas").num_columns(4).spacing([6.0, 6.0]).show(ui, |ui| {
            for (i, k) in ResourceKind::ALL.into_iter().enumerate() {
                let r = ui.add(egui::Button::new(k.label()).min_size(egui::vec2(108.0, 28.0)));
                mark(ui.ctx(), format!("naturaleza.{}", k.key()), r.rect);
                if r.clicked() {
                    picked = Some(k);
                }
                if i % 4 == 3 {
                    ui.end_row();
                }
            }
        });
        ui.add_space(6.0);
        cancel = ui.button("Cancelar").clicked();
    });
    if let Some(k) = picked {
        app.dialogs.resource.form = Some(FormDialog::for_new_from_all(k));
    }
    if picked.is_some() || cancel || esc {
        app.dialogs.resource.choose_kind = false;
    }
}

/// Cuántos recursos se borran y cuántos se desactivan al confirmar.
fn removal_counts(plan: &RemovalPlan, used_too: bool) -> (usize, usize) {
    use neodapus_app::resources::Removal as R;
    let used = plan.items.iter().filter(|i| i.active && matches!(i.outcome, R::Blocked(_))).count();
    let off = plan.count(|r| matches!(r, R::Deactivate(_))) + if used_too { used } else { 0 };
    (plan.count(|r| *r == R::Delete), off)
}

/// Lo que se hizo, para los mensajes.
fn removal_done((deleted, off): (usize, usize)) -> String {
    let deleted = (deleted > 0).then(|| format!("{deleted} recurso(s) eliminado(s)"));
    let off = (off > 0).then(|| format!("{off} desactivado(s)"));
    deleted.into_iter().chain(off).collect::<Vec<_>>().join(", ")
}

/// Texto del botón que confirma la eliminación.
fn removal_button(counts: (usize, usize)) -> String {
    match counts {
        (0, 0) => "Eliminar".into(),
        (d, 0) => format!("Eliminar {d}"),
        (0, o) => format!("Desactivar {o}"),
        (d, o) => format!("Eliminar {d} y desactivar {o}"),
    }
}

fn removal(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut dlg) = app.dialogs.resource.removal.take() else { return };
    let pal = app.palette;
    let session = app.session.as_ref().expect("verificado en show");
    let plan = removal_plan(session.doc(), session.usage(), &dlg.ids);
    if plan.items.is_empty() {
        return;
    }
    let used = plan.count(|r| matches!(r, neodapus_app::resources::Removal::Blocked(_)));
    let command = plan.command(dlg.deactivate_used, Utc::now());
    let (mut answer, mut replace) = (None, false);
    let esc = modal(ctx, "eliminar_recursos", "Eliminar recursos", WIDTH, |ui| {
        ui.label(RichText::new(plan.summary()).strong());
        ui.add_space(4.0);
        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            for i in &plan.items {
                ui.add(egui::Label::new(RichText::new(&i.label)).truncate());
                ui.label(RichText::new(i.reason()).small().color(pal.text_muted));
                if let Some(w) = &i.warning {
                    ui.label(RichText::new(capitalized(w)).small().color(pal.warn));
                }
                ui.add_space(3.0);
            }
        });
        if used > 0 {
            ui.separator();
            let r = ui.checkbox(&mut dlg.deactivate_used, "Desactivar los que están en uso");
            mark(ui.ctx(), "eliminar.desactivar_usados", r.rect);
            ui.label(
                RichText::new("Siguen valiendo donde ya se usan y dejan de proponerse para usos nuevos.")
                    .small()
                    .color(pal.text_muted),
            );
            let r = ui.button("Reemplazar por otro recurso…");
            mark(ui.ctx(), "eliminar.reemplazar", r.rect);
            replace = r.on_hover_text("Homologar los que están en uso con otro que usted elija").clicked();
        }
        answer = buttons(
            ui,
            "eliminar_recursos",
            &removal_button(removal_counts(&plan, dlg.deactivate_used)),
            command.is_some(),
        );
    });
    match answer {
        Some(true) => {
            if let Some(cmd) = command
                && app.execute(cmd).is_some()
            {
                let done = removal_done(removal_counts(&plan, dlg.deactivate_used));
                app.log.success(format!("{done}. Ctrl+Z para deshacer."));
            }
        }
        Some(false) => {}
        None if esc => {}
        None if replace => {
            let ids = plan.blocked();
            app.open_replace(&ids);
        }
        None => app.dialogs.resource.removal = Some(dlg),
    }
}

fn convert(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut dlg) = app.dialogs.resource.convert.take() else { return };
    let pal = app.palette;
    let session = app.session.as_ref().expect("verificado en show");
    let catalog = &session.doc().catalog;
    let Some(r) = catalog.resources.get(dlg.id) else { return };
    let mut answer = None;
    let esc = modal(ctx, "convertir_recurso", "Convertir a otra naturaleza", WIDTH, |ui| {
        ui.add(egui::Label::new(format!("{} · {}", r.code, r.description)).truncate());
        ui.label(RichText::new(format!("Hoy está en {}.", r.kind.catalog_label())).color(pal.text_muted));
        let uses = session.usage().uses(session.doc(), r.id).len();
        let blocked = catalog
            .conversion_block(r)
            .or_else(|| (uses > 0).then(|| format!("«{}» se usa en {uses} lugar(es); no se convierte", r.code)));
        if let Some(why) = blocked {
            ui.add_space(4.0);
            ui.label(RichText::new(capitalized(&why)).color(pal.error));
            answer = buttons(ui, "convertir", "Convertir", false);
            return;
        }
        ui.add_space(4.0);
        grid(ui, "convertir_datos", |ui| {
            ui.label("Naturaleza");
            let c = egui::ComboBox::from_id_salt("convertir_a").selected_text(dlg.kind.label()).show_ui(ui, |ui| {
                for k in ResourceKind::ALL.into_iter().filter(|k| *k != r.kind) {
                    let o = ui.selectable_label(dlg.kind == k, k.label());
                    mark(ui.ctx(), format!("convertir.{}", k.key()), o.rect);
                    if o.clicked() {
                        (dlg.kind, dlg.subkind) = (k, None);
                    }
                }
            });
            mark(ui.ctx(), "convertir.naturaleza", c.response.rect);
            ui.end_row();
            let subkinds: Vec<_> = ResourceSubkind::ALL
                .into_iter()
                .filter(|s| s.kind() == dlg.kind)
                .map(|s| (s, s.label().to_string()))
                .collect();
            if !subkinds.is_empty() {
                ui.label("Subtipo");
                pick(ui, "convertir_subtipo", &mut dlg.subkind, "Sin especificar", &subkinds);
                ui.end_row();
            }
        });
        let losses = catalog.conversion_losses(r, dlg.kind);
        if !losses.is_empty() {
            ui.label(
                RichText::new(format!("Se descarta lo que no existe allá: {}.", losses.join(", "))).color(pal.warn),
            );
        }
        if let Some(w) = neodapus_app::resources::undo_warning(catalog, r.id, Some((dlg.kind, &r.code))) {
            ui.label(RichText::new(capitalized(&w)).small().color(pal.warn));
        }
        let bad = problems(catalog, &catalog.converted(r, dlg.kind, dlg.subkind));
        for p in &bad {
            ui.label(RichText::new(capitalized(&p.to_string())).color(pal.error));
        }
        answer = buttons(ui, "convertir", "Convertir", bad.is_empty());
    });
    match answer {
        Some(true) => {
            let cmd = Command::ConvertResource { id: dlg.id, kind: dlg.kind, subkind: dlg.subkind, at: Utc::now() };
            let label = cmd.label();
            if app.execute(cmd).is_some() {
                app.log.success(format!("{label}. Ctrl+Z para deshacer."));
            }
        }
        Some(false) => {}
        None if esc => {}
        None => app.dialogs.resource.convert = Some(dlg),
    }
}

/// Confirma una edición en celda que después no se podrá deshacer igual.
fn confirm(app: &mut NeoApp, ctx: &egui::Context) {
    let Some((text, cmd)) = app.dialogs.resource.confirm.take() else { return };
    let mut answer = None;
    let esc = modal(ctx, "confirmar_celda", "Cambiar la clave", WIDTH, |ui| {
        ui.label(capitalized(&text));
        answer = buttons(ui, "confirmar_celda", "Cambiar", true);
    });
    match answer {
        Some(true) => drop(app.execute(*cmd)),
        Some(false) => {}
        None if esc => {}
        None => app.dialogs.resource.confirm = Some((text, cmd)),
    }
}

/// Deshacer con otra clave: la anterior ya está ocupada en el archivo.
/// De unidad ordinaria a porcentual, o al revés, desde la celda (H‑12): un porcentual no
/// tiene costo propio (pág. 95), así que cambian dos datos y se confirma en la ficha.
fn unit(app: &mut NeoApp, ctx: &egui::Context) {
    let Some((id, text)) = app.dialogs.resource.unit.take() else { return };
    let doc = app.session.as_ref().expect("verificado en show").doc();
    let Some(r) = doc.catalog.resources.get(id) else { return };
    let mut answer = None;
    let esc = modal(ctx, "unidad_porcentual", "Cambiar la unidad", WIDTH, |ui| {
        ui.label(RichText::new(format!("{} · de «{}» a «{text}»", r.code, r.unit)).strong());
        ui.label(if r.percent_base.is_none() {
            "Un recurso porcentual no lleva costo propio, así que también hay que quitar su costo. \
             Se hace en la ficha, con la unidad ya escrita."
        } else {
            "Con esa unidad el recurso lleva costo propio y hay que capturarlo. Se hace en la ficha, con la unidad \
             ya escrita."
        });
        answer = buttons(ui, "unidad", "Abrir la ficha", true);
    });
    match answer {
        Some(true) => {
            if let Some(mut d) = FormDialog::for_edit(doc, id) {
                d.form.unit = text;
                app.dialogs.resource.form = Some(d);
            }
        }
        Some(false) => {}
        None if esc => {}
        None => app.dialogs.resource.unit = Some((id, text)),
    }
}

fn undo_code(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut dlg) = app.dialogs.resource.undo_code.take() else { return };
    let mut answer = None;
    let esc = modal(ctx, "deshacer_con_clave", "Deshacer con otra clave", WIDTH, |ui| {
        ui.label(capitalized(&dlg.message));
        ui.horizontal(|ui| {
            ui.label("Clave con la que regresa:");
            let r = ui.add(egui::TextEdit::singleline(&mut dlg.code).desired_width(180.0));
            mark(ui.ctx(), "deshacer.clave", r.rect);
        });
        answer = buttons(ui, "deshacer", "Deshacer", !dlg.code.trim().is_empty());
    });
    match answer {
        Some(true) => {
            dlg.codes.insert(dlg.id, dlg.code.clone());
            app.undo_with(dlg.codes);
        }
        Some(false) => {}
        None if esc => {}
        None => app.dialogs.resource.undo_code = Some(dlg),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// N-05: el estado general ya puede no tener Ctrl si se soltó en el mismo cuadro.
    #[test]
    fn enter_takes_ctrl_from_its_own_event() {
        let enter = |modifiers| egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let events = [
            egui::Event::ModifiersChanged(egui::Modifiers::COMMAND),
            enter(egui::Modifiers::COMMAND),
            egui::Event::ModifiersChanged(egui::Modifiers::NONE),
        ];
        assert_eq!(enter_pressed(&events), Some(egui::Modifiers::COMMAND));
        assert_eq!(enter_pressed(&[enter(egui::Modifiers::NONE)]), Some(egui::Modifiers::NONE));
        assert_eq!(enter_pressed(&events[..1]), None);
    }

    #[test]
    fn a_new_form_complains_about_what_is_missing_only_after_trying() {
        let doc = neodapus_app::demo::demo_document();
        let mut d = FormDialog::for_new(ResourceKind::Equipment);
        let shown =
            |d: &FormDialog| d.form.problems(&doc.catalog, today()).into_iter().filter(|p| d.shows(p.field)).count();
        assert_eq!(shown(&d), 0);
        d.form.code = "EQ-001".into();
        assert_eq!(shown(&d), 1, "una clave repetida se dice de inmediato");
        d.attempted = true;
        assert_eq!(shown(&d), 5, "clave, descripción, unidad, subtipo y costo");
        let d = FormDialog::for_edit(&doc, doc.catalog.resources.all()[0].id).unwrap();
        assert_eq!(shown(&d), 0);
    }

    /// Textos que dibuja `add`, sin abrir una ventana.
    fn drawn(mut add: impl FnMut(&mut egui::Ui)) -> String {
        fn collect(shape: &egui::Shape, out: &mut String) {
            match shape {
                egui::Shape::Text(t) => *out += &format!("{}\n", t.galley.text()),
                egui::Shape::Vec(v) => v.iter().for_each(|s| collect(s, out)),
                _ => {}
            }
        }
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 900.0));
        let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        let mut out = egui::Context::default().run_ui(input, |ui| add(ui));
        out.textures_delta.clear();
        let mut text = String::new();
        out.shapes.iter().for_each(|s| collect(&s.shape, &mut text));
        text
    }

    /// Hallazgo H-15: hasta M1.4 el costo final de mano de obra sale del salario base, y
    /// se dice donde se ve.
    #[test]
    fn the_final_cost_of_labor_says_that_it_comes_from_the_base_salary() {
        let doc = neodapus_app::demo::demo_document();
        let pal = Palette::light();
        for kind in ResourceKind::ALL {
            let mut f = ResourceForm::for_new(kind, today());
            f.national = "650.50".into();
            let text = drawn(|ui| steps(ui, &doc, &f.read(today()).0, &pal));
            assert!(text.contains("Costo final:"), "{kind:?}: {text}");
            assert_eq!(text.contains(BASE_SALARY_ONLY), kind == ResourceKind::Labor, "{kind:?}: {text}");
        }
    }

    #[test]
    fn a_removal_says_what_it_did() {
        assert_eq!(removal_button((2, 1)), "Eliminar 2 y desactivar 1");
        assert_eq!(removal_done((2, 1)), "2 recurso(s) eliminado(s), 1 desactivado(s)");
        assert_eq!(removal_done((0, 1)), "1 desactivado(s)");
    }

    #[test]
    fn every_datum_has_its_tab() {
        use FormField as F;
        for (f, t) in [
            (F::Code, FormTab::General),
            (F::Foreign, FormTab::Price),
            (F::Index(6), FormTab::Formulas),
            (F::Serial, FormTab::Kind),
            (F::Weight, FormTab::More),
        ] {
            assert_eq!(FormTab::of(f), t);
        }
        assert_eq!(capitalized("es obligatoria"), "Es obligatoria.");
    }
}
