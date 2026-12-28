//! Documentos adjuntos (manual, pág. 121; `docs/PLAN_M1.2.8.md` §3): la lista de los de un
//! recurso, un proveedor o una cotización, con Agregar, Abrir, Guardar una copia y Quitar.
//! Es la misma en la ficha, debajo del catálogo y en su ventana. Lo que se admite lo dice
//! [`neodapus_app::attachments`]; lo que lee archivos está en [`crate::documents`].

use std::path::PathBuf;

use egui::{Align, Key, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::attachments::{self, locked, of_owner, owner_label, shown_name, size_damage, total_size};
use neodapus_domain::attachments::{MAX_ATTACHMENTS_TOTAL, size_text};
use neodapus_domain::{AttachmentOwner, Catalog, FileKind};

use crate::app::NeoApp;
use crate::dialogs::resource::{buttons, capitalized, modal};
use crate::icons::Icon;
use crate::script::mark;
use crate::state::ListPlace;
use crate::theme::Palette;
use crate::widgets::small_ribbon_button;

/// Lo que se puede pedir de los documentos de un dueño.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// Ver su lista en una ventana.
    Show,
    /// Elegir archivos y agregarlos.
    Add,
    Open(u64),
    /// «Guardar una copia…».
    Export(u64),
    /// Quitar uno, con confirmación.
    Remove(u64),
    Describe(u64, String),
}

/// Lo elegido en la lista y la descripción que se escribe.
#[derive(Clone, Debug, Default)]
pub struct DocumentsState {
    owner: Option<AttachmentOwner>,
    pub selected: Option<u64>,
    edit: Option<Edit>,
    /// El cuadro de la descripción se dibujó en este cuadro de la ventana.
    drawn: bool,
}

#[derive(Clone, Debug)]
struct Edit {
    id: u64,
    text: String,
    error: Option<String>,
}

impl DocumentsState {
    /// Al ver los de otro dueño se empieza de nuevo.
    fn follow(&mut self, owner: AttachmentOwner, c: &Catalog) -> Vec<Ask> {
        let mut left = Vec::new();
        if self.owner != Some(owner) {
            // Lo escrito para el de antes se aplica: salir del cuadro lo acepta.
            left.extend(self.written(c));
            *self = Self { owner: Some(owner), ..Self::default() };
        }
        let gone = |id: u64| c.attachments.get(id).is_none_or(|a| a.owner != owner);
        if self.selected.is_some_and(gone) {
            self.selected = None;
        }
        left
    }

    /// La descripción escrita que todavía no se aplica.
    fn written(&self, c: &Catalog) -> Option<Ask> {
        let e = self.edit.as_ref()?;
        c.attachments.get(e.id).filter(|a| a.description != e.text).map(|_| Ask::Describe(e.id, e.text.clone()))
    }
}

/// Lo que se pregunta antes de hacer algo. Va sola: lo que haya abierto espera.
#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    Remove(u64),
    /// Ya hay un archivo donde se va a guardar la copia.
    Replace {
        id: u64,
        to: PathBuf,
    },
    /// El sistema no lo pudo abrir: por qué.
    NotOpened {
        id: u64,
        why: String,
    },
}

/// Lo que está abierto de los documentos.
#[derive(Clone, Debug, Default)]
pub struct DocumentDialogs {
    /// De quién es la lista que se ve en su ventana.
    pub window: Option<AttachmentOwner>,
    pub question: Option<Question>,
}

impl DocumentDialogs {
    pub fn is_open(&self) -> bool {
        self.window.is_some() || self.question.is_some()
    }
}

/// «2 documentos», «1 documento».
fn count(n: usize) -> String {
    if n == 1 { "1 documento".into() } else { format!("{n} documentos") }
}

/// Texto de un botón que lleva a los documentos de ese dueño, con cuántos tiene.
pub fn button_text(c: &Catalog, owner: Option<AttachmentOwner>) -> String {
    match owner.map_or(0, |o| of_owner(c, o).count()) {
        0 => "Documentos…".into(),
        n => format!("Documentos ({n})…"),
    }
}

/// La lista de un dueño. Devuelve lo que se pidió, para hacerlo al terminar de dibujar.
/// `rows` es el alto de la tabla.
pub fn list(
    ui: &mut egui::Ui,
    pal: &Palette,
    place: FileKind,
    c: &Catalog,
    owner: AttachmentOwner,
    st: &mut DocumentsState,
    rows: f32,
) -> Vec<Ask> {
    let mut ask = st.follow(owner, c);
    let docs: Vec<_> = of_owner(c, owner).collect();
    let closed = locked(c, owner);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
        let one = st.selected;
        let mut button = |ui: &mut egui::Ui, g: Icon, key: &str, text: &str, on: bool, tip: &str, a: Option<Ask>| {
            let r = small_ribbon_button(ui, pal, g, text, on, tip);
            mark(ui.ctx(), format!("documentos.{key}"), r.rect);
            if r.clicked() && on {
                ask.extend(a);
            }
        };
        let free = closed.is_none();
        let tip = "Elegir uno o varios archivos. Se copian completos dentro de este archivo";
        button(ui, Icon::AddRow, "agregar", "Agregar…", free, tip, Some(Ask::Add));
        let tip = "Con el programa de este equipo para ese tipo de archivo (doble clic)";
        button(ui, Icon::Open, "abrir", "Abrir", one.is_some(), tip, one.map(Ask::Open));
        let tip = "Sacarlo a una carpeta, igual al que se agregó";
        button(ui, Icon::SaveAs, "copia", "Guardar una copia…", one.is_some(), tip, one.map(Ask::Export));
        let tip = "Quitar el documento elegido";
        button(ui, Icon::Delete, "quitar", "Quitar…", one.is_some() && free, tip, one.map(Ask::Remove));
    });
    if let Some(why) = &closed {
        let r = ui.label(RichText::new(capitalized(why)).color(pal.warn));
        mark(ui.ctx(), "documentos.solo_consulta", r.rect);
    }
    ui.add_space(2.0);
    if docs.is_empty() {
        let r = ui.label(RichText::new("No tiene documentos adjuntos.").color(pal.text_muted));
        mark(ui.ctx(), "documentos.ninguno", r.rect);
    } else {
        let ids: Vec<u64> = docs.iter().map(|a| a.id).collect();
        let (area, clicked) = table(ui, pal, place, &docs, st, rows, &mut ask);
        ask.extend(keys(ui, pal, area, clicked, &ids, closed.is_none(), st));
        description(ui, pal, c, closed.is_none(), st, &mut ask);
    }
    let own: u64 = docs.iter().map(|a| a.data.len()).sum();
    let all = total_size(c);
    let mut text =
        "Se abre una copia de solo lectura: lo que cambie en ella no regresa aquí. Para conservar un cambio, \
                    guárdelo con otro nombre y agréguelo como otro documento."
            .to_string();
    if all > 0 {
        let mine = if docs.is_empty() { String::new() } else { format!("{}, {}. ", count(docs.len()), size_text(own)) };
        text = format!("{mine}En todo el archivo, {} de {}. {text}", size_text(all), size_text(MAX_ATTACHMENTS_TOTAL));
    }
    ui.add(egui::Label::new(RichText::new(text).small().color(pal.text_muted)).wrap());
    ask
}

/// La lista con el teclado: con Tab o un clic se llega a ella, las flechas eligen, Intro abre y Supr
/// quita, como el doble clic y el botón.
fn keys(
    ui: &egui::Ui,
    pal: &Palette,
    area: egui::Rect,
    clicked: bool,
    docs: &[u64],
    free: bool,
    st: &mut DocumentsState,
) -> Option<Ask> {
    let id = ui.scope_id().with("lista_de_documentos");
    let r = ui.interact(area, id, Sense::focusable_noninteractive());
    mark(ui.ctx(), "documentos.lista", area);
    if clicked {
        // Las teclas son para el documento que se acaba de elegir, no para el recurso. Va
        // después de `interact`, que suelta el teclado si el clic fue en un renglón.
        r.request_focus();
    }
    if !r.has_focus() {
        return None;
    }
    let filter = egui::EventFilter { vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
    ui.painter().rect_stroke(area, 2.0, egui::Stroke::new(1.0, pal.accent), egui::StrokeKind::Inside);
    let pressed = |k| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
    let by = isize::from(pressed(Key::ArrowDown)) - isize::from(pressed(Key::ArrowUp));
    if by != 0 || r.gained_focus() {
        let now = docs.iter().position(|d| st.selected == Some(*d));
        let to = now.map_or(0, |n| n.saturating_add_signed(by).min(docs.len() - 1));
        st.selected = Some(docs[to]);
    }
    let one = st.selected?;
    if pressed(Key::Enter) {
        return Some(Ask::Open(one));
    }
    (free && pressed(Key::Delete)).then_some(Ask::Remove(one))
}

fn table(
    ui: &mut egui::Ui,
    pal: &Palette,
    place: FileKind,
    docs: &[&neodapus_domain::Attachment],
    st: &mut DocumentsState,
    height: f32,
    ask: &mut Vec<Ask>,
) -> (egui::Rect, bool) {
    let mut clicked = false;
    let area = ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let name = ((ui.available_width() - 200.0) * 0.5).max(150.0);
        TableBuilder::new(ui)
            .id_salt("documentos")
            .striped(true)
            .sense(Sense::CLICK)
            .cell_layout(Layout::left_to_right(Align::Center))
            .auto_shrink([false, true])
            .min_scrolled_height(44.0)
            .max_scroll_height(height)
            .column(Column::exact(name).clip(true))
            .column(Column::remainder().at_least(60.0).clip(true))
            .column(Column::exact(66.0).clip(true))
            .column(Column::exact(106.0).clip(true))
            .header(20.0, |mut h| {
                for t in ["Nombre", "Descripción", "Tamaño", "Agregado"] {
                    h.col(|ui| {
                        ui.label(RichText::new(t).strong().size(11.5).color(pal.text_muted));
                    });
                }
            })
            .body(|body| {
                body.rows(22.0, docs.len(), |mut row| {
                    let a = docs[row.index()];
                    let n = row.index();
                    row.set_selected(st.selected == Some(a.id));
                    let damage = size_damage(a).map(|d| d.message(&a.file_name, place));
                    let name = shown_name(&a.file_name);
                    row.col(|ui| {
                        if let Some(why) = &damage {
                            crate::icons::icon(ui, Icon::Warning, 12.0, pal.warn).on_hover_text(why);
                        }
                        ui.add(egui::Label::new(RichText::new(&name).color(pal.text)).truncate()).on_hover_text(&name);
                    });
                    row.col(|ui| {
                        ui.add(egui::Label::new(RichText::new(&a.description).color(pal.text)).truncate());
                    });
                    row.col(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(size_text(a.data.len())).color(pal.text))
                        });
                    });
                    row.col(|ui| {
                        let added = a.added.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M").to_string();
                        ui.label(RichText::new(added).color(pal.text));
                    });
                    let r = row.response();
                    mark(&r.ctx, format!("documentos.renglon.{n}"), r.rect);
                    if r.clicked() || r.double_clicked() {
                        st.selected = Some(a.id);
                        clicked = true;
                    }
                    if r.double_clicked() {
                        ask.push(Ask::Open(a.id));
                    }
                });
            });
    });
    (area.response.rect, clicked)
}

/// La descripción del elegido. Se aplica con Intro o al salir del cuadro; si no se admite,
/// se dice por qué y el documento conserva la que tenía.
fn description(
    ui: &mut egui::Ui,
    pal: &Palette,
    c: &Catalog,
    enabled: bool,
    st: &mut DocumentsState,
    ask: &mut Vec<Ask>,
) {
    if st.edit.as_ref().is_some_and(|e| Some(e.id) != st.selected) {
        // Se eligió otro: lo escrito para el anterior se aplica antes que lo demás.
        ask.splice(0..0, st.written(c));
        st.edit = None;
    }
    let Some(a) = st.selected.and_then(|id| c.attachments.get(id)) else { return };
    st.drawn = true;
    let edit = st.edit.get_or_insert_with(|| Edit { id: a.id, text: a.description.clone(), error: None });
    ui.horizontal(|ui| {
        ui.label("Descripción");
        let id = egui::Id::unique(("descripcion_de_documento", a.id));
        // Admite pegar varios renglones para poder decir que no se admiten: un cuadro de un
        // renglón los juntaría sin avisar.
        let field = egui::TextEdit::multiline(&mut edit.text)
            .id(id)
            .desired_rows(1)
            .return_key(None)
            .hint_text("Opcional, hasta 256 caracteres")
            .desired_width(f32::INFINITY);
        let r = ui.add_enabled(enabled, field);
        mark(ui.ctx(), "documentos.descripcion", r.rect);
        if r.has_focus() || r.lost_focus() {
            // Intro y Esc son de este cuadro, no de la ficha que lo contiene.
            let (enter, esc) = ui.input_mut(|i| {
                let m = egui::Modifiers::NONE;
                (i.consume_key(m, Key::Enter), i.consume_key(m, Key::Escape))
            });
            if esc {
                (edit.text, edit.error) = (a.description.clone(), None);
                ui.memory_mut(|m| m.surrender_focus(id));
            } else if (enter || r.lost_focus()) && edit.text != a.description {
                // Antes que el botón que se haya presionado para salir.
                ask.insert(0, Ask::Describe(a.id, edit.text.clone()));
            }
            if enter {
                ui.memory_mut(|m| m.surrender_focus(id));
            }
        }
    });
    // Un cambio que llegó de otro lado (Ctrl+Z) se ve de inmediato.
    let writing = ui.ctx().memory(|m| m.focused()) == Some(egui::Id::unique(("descripcion_de_documento", a.id)));
    if !writing && edit.error.is_none() && ask.is_empty() && edit.text != a.description {
        edit.text = a.description.clone();
    }
    if let Some(e) = &edit.error {
        let r = ui.label(RichText::new(e).small().color(pal.error));
        mark(ui.ctx(), "documentos.descripcion.error", r.rect);
    }
}

/// Hace todo lo que se pidió, en orden. Una descripción que no se admite detiene lo demás:
/// `false`.
pub fn run_all(app: &mut NeoApp, owner: AttachmentOwner, asks: Vec<Ask>) -> bool {
    for ask in asks {
        run(app, owner, ask);
        if app.views.documents.edit.as_ref().is_some_and(|e| e.error.is_some()) {
            return false;
        }
    }
    true
}

/// Aplica la descripción que quedó escrita. `false` si no se admite: el cuadro dice por qué.
pub fn accept_written(app: &mut NeoApp) -> bool {
    let Some(c) = app.session.as_ref().map(|s| &s.doc().catalog) else { return true };
    let Some(Ask::Describe(id, text)) = app.views.documents.written(c) else { return true };
    describe(app, id, text)
}

/// Al final de cada cuadro: si el de la descripción ya no está (otra pestaña, otra vista, se
/// aceptó la ficha), lo escrito se aplica como al salir de él.
pub fn leave(app: &mut NeoApp) {
    if std::mem::take(&mut app.views.documents.drawn) || app.task.is_some() {
        return;
    }
    if !accept_written(app)
        && let Some(why) = app.views.documents.edit.as_ref().and_then(|e| e.error.clone())
    {
        app.log.warn(format!("La descripción del documento no cambió. {why}"));
    }
    app.views.documents.edit = None;
}

/// `false` si no se admite. Entonces ese documento queda elegido, con lo escrito y el motivo.
fn describe(app: &mut NeoApp, id: u64, text: String) -> bool {
    let done = app.try_execute(neodapus_app::Command::DescribeAttachment { id, text: text.clone() });
    let error = done.err().map(|e| format!("{} Quedó la anterior.", capitalized(&e.to_string())));
    let (st, failed) = (&mut app.views.documents, error.is_some());
    if failed {
        (st.selected, st.edit) = (Some(id), Some(Edit { id, text, error }));
    } else if let Some(e) = st.edit.as_mut().filter(|e| e.id == id) {
        e.error = None;
    }
    !failed
}

/// Hace lo que se pidió de los documentos de `owner`.
pub fn run(app: &mut NeoApp, owner: AttachmentOwner, ask: Ask) {
    match ask {
        Ask::Show => app.dialogs.documents.window = Some(owner),
        Ask::Add => app.pick_documents(owner),
        Ask::Open(id) => app.open_document(id),
        Ask::Export(id) => app.export_document(id),
        Ask::Remove(id) => app.dialogs.documents.question = Some(Question::Remove(id)),
        Ask::Describe(id, text) => drop(describe(app, id, text)),
    }
}

/// Debajo del catálogo: los del recurso elegido en la lista.
pub fn panel(app: &mut NeoApp, ui: &mut egui::Ui, place: ListPlace) {
    let pal = app.palette;
    let kind = app.place();
    let st = app.views.list(place);
    let id = st.active.filter(|a| st.selection.contains(a)).or(st.selection.first().copied());
    let NeoApp { session, views, .. } = app;
    let Some(s) = session.as_ref() else { return };
    let catalog = &s.doc().catalog;
    let r = id.and_then(|id| catalog.resources.get(id));
    ui.separator();
    let title = r.map_or("Documentos adjuntos".into(), |r| format!("Documentos de {} · {}", r.code, r.description));
    let mut close = false;
    egui::Sides::new().shrink_left().truncate().show(
        ui,
        |ui| {
            let r = ui.label(RichText::new(title).strong());
            mark(ui.ctx(), "documentos.titulo", r.rect);
        },
        |ui| {
            let r = crate::widgets::tool_button(ui, &pal, Icon::Close, true, "Cerrar");
            mark(ui.ctx(), "documentos.cerrar_panel", r.rect);
            close = r.clicked();
        },
    );
    let mut ask = None;
    match r {
        None => drop(ui.label(RichText::new("Seleccione un recurso de la lista.").color(pal.text_muted))),
        Some(r) => {
            let owner = AttachmentOwner::Resource(r.id);
            egui::ScrollArea::vertical().id_salt("panel_documentos").auto_shrink([false, false]).show(ui, |ui| {
                ask = Some((owner, list(ui, &pal, kind, catalog, owner, &mut views.documents, 110.0)));
            });
        }
    }
    if close {
        views.documents_panel = false;
    }
    if let Some((owner, a)) = ask {
        run_all(app, owner, a);
    }
}

/// «del recurso …», «de la cotización …».
fn of_whom(c: &Catalog, owner: AttachmentOwner) -> String {
    let article = if matches!(owner, AttachmentOwner::Quote(_)) { "de la" } else { "del" };
    format!("{article} {}", owner_label(c, owner))
}

/// La ventana con los de un dueño.
pub fn window(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(owner) = app.dialogs.documents.window else { return };
    let (pal, place) = (app.palette, app.place());
    let NeoApp { session, views, .. } = app;
    let Some(c) = session.as_ref().map(|s| &s.doc().catalog) else {
        app.dialogs.documents.window = None;
        return;
    };
    let title = format!("Documentos {}", of_whom(c, owner));
    let (mut ask, mut close) = (Vec::new(), false);
    let width = 640.0_f32.min(ctx.content_rect().width() - 40.0);
    let esc = modal(ctx, "documentos_adjuntos", &title, width, |ui| {
        let rows = (ctx.content_rect().height() - 300.0).clamp(90.0, 320.0);
        ask = list(ui, &pal, place, c, owner, &mut views.documents, rows);
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let r = ui.button("Cerrar");
            mark(ui.ctx(), "documentos.cerrar", r.rect);
            close = r.on_hover_text("Esc").clicked();
        });
    });
    // «Cerrar» no pierde una descripción que no se admite: el cuadro dice por qué.
    let done = run_all(app, owner, ask);
    if esc || (close && done && accept_written(app)) {
        app.dialogs.documents.window = None;
    }
}

/// La pregunta abierta. `true` si hay una: lo demás no se dibuja.
pub fn question(app: &mut NeoApp, ctx: &egui::Context) -> bool {
    let Some(q) = app.dialogs.documents.question.take() else { return false };
    let id = match &q {
        Question::Remove(id) | Question::Replace { id, .. } | Question::NotOpened { id, .. } => *id,
    };
    let Some(c) = app.session.as_ref().map(|s| &s.doc().catalog) else { return false };
    let Some(a) = c.attachments.get(id) else { return false };
    let pal = app.palette;
    let here = if app.place() == FileKind::Library { "la biblioteca" } else { "la obra" };
    let name = shown_name(&a.file_name);
    let mut answer = None;
    let esc = match &q {
        Question::Remove(_) => modal(ctx, "quitar_documento", &format!("Quitar «{name}»"), 520.0, |ui| {
            ui.label(format!(
                "Es {}. Ya no estará en {here}. Ctrl+Z lo regresa mientras no la cierre.",
                of_whom(c, a.owner)
            ));
            ui.label(
                "Una parte de su contenido puede quedar en este archivo hasta que use «Guardar como». Si va a mandarle \
                     el archivo a alguien, use «Guardar como» y mande el nuevo.",
            );
            applied(ui, &pal, c, a.owner);
            answer = buttons(ui, "documentos.quitar", "Quitar", true);
        }),
        Question::Replace { to, .. } => {
            let file = to.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let folder = to.parent().map(|p| p.display().to_string()).unwrap_or_default();
            modal(ctx, "reemplazar_copia", "Ya hay un archivo con ese nombre", 520.0, |ui| {
                ui.label(format!("«{file}» ya existe en la carpeta"));
                ui.monospace(&folder);
                ui.label(format!("¿Reemplazarlo con la copia de «{name}»? El que está ahí se pierde."));
                answer = buttons(ui, "documentos.reemplazar", "Reemplazar", true);
            })
        }
        Question::NotOpened { why, .. } => modal(ctx, "no_se_abrio", &format!("No se abrió «{name}»"), 480.0, |ui| {
            let r = ui.label(why);
            mark(ui.ctx(), "documentos.no_abrio.motivo", r.rect);
            answer = buttons(ui, "documentos.no_abrio", "Guardar una copia…", true);
        }),
    };
    match (answer, q) {
        (Some(true), Question::Remove(id)) => {
            if app.execute(neodapus_app::Command::RemoveAttachments { ids: vec![id] }).is_some() {
                app.log.success(format!("Documento «{name}» quitado. Ctrl+Z para deshacer."));
            }
        }
        (Some(true), Question::Replace { id, to }) => app.export_to(id, to, true),
        (Some(true), Question::NotOpened { id, .. }) => app.export_document(id),
        (Some(false), _) => {}
        (None, _) if esc => {}
        (None, q) => app.dialogs.documents.question = Some(q),
    }
    true
}

/// Los precios que salieron de la cotización de la que se quita el documento (detalle 17).
fn applied(ui: &mut egui::Ui, pal: &Palette, c: &Catalog, owner: AttachmentOwner) {
    let AttachmentOwner::Quote(quote) = owner else { return };
    let prices = attachments::applied_prices(c, quote);
    if prices.is_empty() {
        return;
    }
    ui.add_space(4.0);
    let text = if prices.len() == 1 {
        "La cotización y este precio se quedan como están. Solo deja de estar el documento que lo respalda.".to_string()
    } else {
        let n = prices.len();
        format!(
            "La cotización y estos {n} precios se quedan como están. Solo deja de estar el documento que los respalda."
        )
    };
    ui.label(text);
    egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
        egui::Grid::new("precios_aplicados").num_columns(3).striped(true).spacing([16.0, 3.0]).show(ui, |ui| {
            for t in ["Recurso", "Precio", "Se aplicó"] {
                ui.label(RichText::new(t).strong().size(11.5).color(pal.text_muted));
            }
            ui.end_row();
            for (n, p) in prices.iter().enumerate() {
                let r = ui.label(&p.code);
                mark(ui.ctx(), format!("documentos.precio.{n}"), r.rect);
                ui.monospace(&p.price);
                ui.label(p.at.with_timezone(&chrono::Local).format("%d/%m/%Y").to_string());
                ui.end_row();
            }
        });
    });
}
