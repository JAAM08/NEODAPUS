//! Ventanas de diálogo del armazón: obra nueva, datos de la obra, columnas,
//! confirmación de cambios sin guardar, atajos y «Acerca de».

mod carry;
mod currency;
pub mod library;
pub mod lists;
pub mod merge;
mod open;
mod project;
pub mod purge;
pub mod resource;
pub mod resource_compare;
pub mod resource_copy;
pub mod resource_paste;
pub mod resource_search;
pub mod sheet;

use egui::RichText;
use neodapus_app::{APP_DISPLAY_NAME, APP_TECHNICAL_NAME, DEVELOPMENT_STAGE, PROJECT_FILE_EXTENSION};
use neodapus_domain::ProjectInfo;

use crate::app::NeoApp;
use crate::drafts::{DraftScope, DraftsAnswer, DraftsPrompt};

pub use currency::CurrencyDialog;
pub use open::OpenDialog;
pub use project::{ProjectDialog, Section as ParamsPage};

/// Datos del diálogo «Crear obra».
#[derive(Clone, Debug, Default)]
pub struct NewProjectDraft {
    pub name: String,
    pub folder: String,
    pub show_params: bool,
}

/// Resultado de «Crear obra»: datos, archivo destino y si se abren los parámetros.
pub struct NewProjectRequest {
    pub info: ProjectInfo,
    pub path: std::path::PathBuf,
    pub show_params: bool,
}

/// Lo que el usuario pidió en el diálogo «Abrir obra».
pub enum OpenRequest {
    Path(std::path::PathBuf),
    Browse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmAnswer {
    Save,
    Discard,
    Cancel,
}

#[derive(Default)]
pub struct Dialogs {
    pub new_project: Option<NewProjectDraft>,
    new_project_result: Option<NewProjectRequest>,
    pub open: Option<OpenDialog>,
    open_result: Option<OpenRequest>,
    /// Obra que no dice su moneda, en espera de que el usuario la elija.
    pub currency: Option<CurrencyDialog>,
    pub project_menu: bool,
    pub settings: bool,
    pub explosion: bool,
    pub project: Option<ProjectDialog>,
    project_result: Option<neodapus_app::Command>,
    pub sheet: sheet::SheetDialogs,
    pub resource: resource::ResourceDialogs,
    pub lists: lists::ListDialogs,
    pub search: Option<resource_search::ResourceSearchDraft>,
    /// Vista previa de una copia entre archivos.
    pub copy: Option<resource_copy::CopyDraft>,
    /// Comparación con una biblioteca, para actualizar la obra o para enviarle.
    pub compare: Option<resource_compare::CompareDraft>,
    /// «Homologar recursos» y «Revertir homologación».
    pub merge: Option<merge::MergeDialog>,
    pub revert: Option<merge::RevertDialog>,
    /// «Depurar catálogo».
    pub purge: Option<purge::PurgeDialog>,
    pub paste: Option<resource_paste::PasteDraft>,
    pub about: bool,
    pub shortcuts: bool,
    pub confirm_open: bool,
    confirm_result: Option<ConfirmAnswer>,
    /// Pregunta de lo escrito y no aplicado.
    pub drafts: Option<DraftsPrompt>,
    drafts_result: Option<DraftsAnswer>,
    /// Obra que se va a enviar a la papelera, en espera de confirmación.
    pub delete_project: Option<std::path::PathBuf>,
    pub library: library::LibraryDialogs,
    /// Documentos adjuntos: su ventana y lo que se pregunta.
    pub documents: crate::views::documents::DocumentDialogs,
    /// Campos personalizados de los catálogos.
    pub fields: crate::views::catalog_fields::FieldDialogs,
}

impl Dialogs {
    pub fn open_new_project(&mut self, folder: &std::path::Path) {
        self.new_project =
            Some(NewProjectDraft { name: String::new(), folder: folder.display().to_string(), show_params: true });
    }
    /// Un diálogo de los recursos o de sus listas está abierto: el teclado es suyo.
    pub fn covers_lists(&self) -> bool {
        self.library.is_open()
            || self.resource.is_open()
            || self.documents.is_open()
            || self.fields.is_open()
            || self.lists.is_open()
            || self.search.is_some()
            || self.copy.is_some()
            || self.compare.is_some()
            || self.merge.is_some()
            || self.revert.is_some()
            || self.purge.is_some()
            || self.paste.is_some()
    }
    pub fn take_open(&mut self) -> Option<OpenRequest> {
        self.open_result.take()
    }
    pub fn open_project_params(&mut self, doc: &neodapus_app::ProjectDocument, library: bool) {
        self.project = Some(ProjectDialog::for_doc(doc).in_library(library));
    }
    pub fn take_new_project(&mut self) -> Option<NewProjectRequest> {
        self.new_project_result.take()
    }
    pub fn take_project_params(&mut self) -> Option<neodapus_app::Command> {
        self.project_result.take()
    }
    pub fn take_drafts_answer(&mut self) -> Option<DraftsAnswer> {
        self.drafts_result.take()
    }
    pub fn take_confirm(&mut self) -> Option<ConfirmAnswer> {
        self.confirm_result.take()
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    // Una pregunta de los documentos va sola: la ficha o la ventana que la abrió espera.
    if crate::views::documents::question(app, ctx) {
        return;
    }
    // Importar definiciones desde una copia también: al terminar, la vista previa se rehace.
    if app.dialogs.copy.is_some() || app.dialogs.compare.is_some() {
        let before = app.dialogs.fields.import.is_some();
        crate::views::catalog_fields::dialogs(app, ctx);
        if before {
            if app.dialogs.fields.import.is_none() {
                resource_copy::again(app);
                resource_compare::again(app);
            }
            return;
        }
    }
    new_project(app, ctx);
    if let Some(mut dlg) = app.dialogs.open.take() {
        match dlg.show(ctx, &app.palette, &app.prefs.recent, &app.prefs.recent_access, &app.store) {
            open::Outcome::Open => app.dialogs.open = Some(dlg),
            open::Outcome::Accept(p) => app.dialogs.open_result = Some(OpenRequest::Path(p)),
            open::Outcome::Browse => app.dialogs.open_result = Some(OpenRequest::Browse),
            open::Outcome::Cancel => {}
        }
    }
    currency::show(app, ctx);
    settings(app, ctx);
    explosion(app, ctx);
    // Sin obra abierta el diálogo no tiene sobre qué trabajar: se cierra.
    if let Some(mut dlg) = app.dialogs.project.take()
        && let Some(outcome) = app.session.as_ref().map(|s| dlg.show(ctx, &app.palette, s.doc()))
    {
        match outcome {
            project::Outcome::Open => {
                if std::mem::take(&mut dlg.fields_requested) {
                    app.queue.push(crate::actions::Action::OpenView(neodapus_app::ViewId::CustomFields));
                }
                if std::mem::take(&mut dlg.import_requested)
                    && let Some(path) = crate::script::pick_file(
                        rfd::FileDialog::new()
                            .set_title("Importar parámetros de otra obra")
                            .add_filter("Obra de NEODAPUS", &[neodapus_app::PROJECT_FILE_EXTENSION]),
                    )
                {
                    import_params_from(app, &mut dlg, &path);
                }
                app.dialogs.project = Some(dlg);
            }
            project::Outcome::Accept(cmd) => app.dialogs.project_result = Some(*cmd),
            project::Outcome::Cancel => {}
        }
    }
    sheet::show(app, ctx);
    resource::show(app, ctx);
    crate::views::documents::window(app, ctx);
    lists::show(app, ctx);
    resource_search::show(app, ctx);
    resource_copy::show(app, ctx);
    resource_compare::show(app, ctx);
    merge::show(app, ctx);
    purge::show(app, ctx);
    library::show(app, ctx);
    resource_paste::show(app, ctx);
    crate::views::catalog_fields::dialogs(app, ctx);
    crate::views::families::dialogs(app, ctx);
    crate::views::purchasing::dialogs(app, ctx);
    drafts(app, ctx);
    confirm(app, ctx);
    confirm_delete(app, ctx);
    about(app, ctx);
    shortcuts(app, ctx);
}

fn new_project(app: &mut NeoApp, ctx: &egui::Context) {
    let pal = app.palette;
    let Some(draft) = app.dialogs.new_project.as_mut() else { return };
    let mut close = false;
    let mut accept = false;
    let mut browse = false;
    egui::Modal::new(egui::Id::unique("new_project")).show(ctx, |ui| {
        ui.set_width(520.0);
        ui.heading("Crear obra");
        ui.add_space(4.0);
        egui::Grid::new("np").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Nombre de la obra");
            let r = ui.add(
                egui::TextEdit::singleline(&mut draft.name)
                    .desired_width(360.0)
                    .hint_text("p. ej. Local comercial Irapuato"),
            );
            if ui.memory(|m| m.focused().is_none()) {
                r.request_focus();
            }
            ui.end_row();
            ui.label("Crear en");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut draft.folder).desired_width(320.0));
                if crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Folder, true, "Elegir carpeta").clicked() {
                    browse = true;
                }
            });
            ui.end_row();
        });
        ui.checkbox(&mut draft.show_params, "Después de crear la obra, mostrar sus parámetros");
        let name = draft.name.trim();
        let file = std::path::Path::new(draft.folder.trim())
            .join(format!("{}.{PROJECT_FILE_EXTENSION}", safe_file_name(name)));
        let problem = if name.is_empty() {
            Some("Escriba el nombre de la obra.".to_string())
        } else if draft.folder.trim().is_empty() {
            Some("Elija la carpeta donde se guardará.".to_string())
        } else if file.exists() {
            Some(format!("Ya existe {}.", file.display()))
        } else {
            None
        };
        ui.label(
            RichText::new(match &problem {
                Some(p) => p.clone(),
                None => format!("Se guardará en {}", file.display()),
            })
            .small()
            .color(if problem.is_some() { pal.warn } else { pal.text_muted }),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Cancelar").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    close = true;
                }
                let ok = problem.is_none();
                if ui.add_enabled(ok, egui::Button::new(RichText::new("Aceptar").strong())).clicked()
                    || (ok && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                {
                    accept = true;
                }
            });
        });
    });
    if browse
        && let Some(dir) = rfd::FileDialog::new().set_title("Carpeta de la obra").pick_folder()
        && let Some(d) = app.dialogs.new_project.as_mut()
    {
        d.folder = dir.display().to_string();
    }
    if accept {
        let d = app.dialogs.new_project.take().unwrap_or_default();
        let name = d.name.trim().to_string();
        let path =
            std::path::Path::new(d.folder.trim()).join(format!("{}.{PROJECT_FILE_EXTENSION}", safe_file_name(&name)));
        let info = ProjectInfo { name, ..Default::default() };
        app.dialogs.new_project_result = Some(NewProjectRequest { info, path, show_params: d.show_params });
    } else if close {
        app.dialogs.new_project = None;
    }
}

/// Nombre de archivo seguro a partir del nombre de la obra.
pub fn safe_file_name(name: &str) -> String {
    let s: String =
        name.chars().map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') { c } else { '_' }).collect();
    let s = s.trim().trim_matches('.').to_string();
    if s.is_empty() { "obra".into() } else { s }
}

/// Configuración general: preferencias de la aplicación (no de la obra).
fn settings(app: &mut NeoApp, ctx: &egui::Context) {
    if !app.dialogs.settings {
        return;
    }
    let pal = app.palette;
    let mut open = true;
    let mut theme = app.prefs.theme;
    egui::Window::new("Configuración general")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_width(460.0);
            crate::widgets::section(ui, &pal, "Apariencia");
            ui.horizontal(|ui| {
                ui.radio_value(&mut theme, crate::theme::ThemeMode::Light, "Tema claro");
                ui.radio_value(&mut theme, crate::theme::ThemeMode::Dark, "Tema oscuro");
            });
            ui.checkbox(&mut app.prefs.wrap_rows, "Conceptos en dos renglones en la hoja de presupuesto");
            let mut show_ribbon = !app.prefs.ribbon_collapsed;
            if ui.checkbox(&mut show_ribbon, "Mostrar la cinta completa").changed() {
                app.prefs.ribbon_collapsed = !show_ribbon;
            }
            crate::widgets::section(ui, &pal, "Obras");
            ui.horizontal(|ui| {
                ui.label("Carpeta para obras nuevas:");
                let shown = app
                    .prefs
                    .default_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "(la carpeta personal)".into());
                ui.add(egui::Label::new(RichText::new(shown).monospace()).truncate());
            });
            ui.horizontal(|ui| {
                if ui.button("Cambiar carpeta…").clicked()
                    && let Some(dir) = rfd::FileDialog::new().set_title("Carpeta para obras nuevas").pick_folder()
                {
                    app.prefs.default_dir = Some(dir);
                }
                if ui.button("Olvidar obras recientes").clicked() {
                    app.prefs.recent.clear();
                    app.prefs.recent_access.clear();
                }
            });
            crate::widgets::section(ui, &pal, "Distribución");
            if ui.button("Restablecer paneles y pestañas").clicked() {
                app.queue.push(crate::actions::Action::ResetLayout);
            }
            ui.label(
                RichText::new("Los cambios se aplican de inmediato y se recuerdan al cerrar el programa.")
                    .small()
                    .color(pal.text_muted),
            );
        });
    if theme != app.prefs.theme {
        app.queue.push(crate::actions::Action::ToggleTheme);
    }
    if !open {
        app.dialogs.settings = false;
    }
}

/// Opciones de la explosión de insumos. Lo que filtra hoy es qué tipos de
/// insumo aparecen; el alcance y el nivel se aplican cuando existan matrices.
fn explosion(app: &mut NeoApp, ctx: &egui::Context) {
    if !app.dialogs.explosion {
        return;
    }
    let pal = app.palette;
    let mut open = true;
    let mut accept = false;
    let mut opts = app.views.explosion.clone();
    let mut open_params_explosion = false;
    egui::Window::new("Opciones de la explosión de insumos")
        .id(egui::Id::unique("explosion_opts"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_width(380.0);
            let draft = ui.data_mut(|d| d.get_temp_mut_or_insert_with(egui::Id::unique("explosion_draft"), || opts.clone()).clone());
            opts = draft;
            crate::widgets::section(ui, &pal, "Explotar");
            ui.horizontal(|ui| {
                ui.radio_value(&mut opts.selected_only, false, "Todo el presupuesto");
                ui.radio_value(&mut opts.selected_only, true, "Solo los conceptos seleccionados");
            });
            crate::widgets::section(ui, &pal, "Hasta");
            egui::Grid::new("explo_depth").num_columns(2).show(ui, |ui| {
                for (i, d) in crate::state::ExplodeDepth::ALL.into_iter().enumerate() {
                    ui.radio_value(&mut opts.depth, d, d.label());
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
            crate::widgets::section(ui, &pal, "Incluir insumos");
            egui::Grid::new("explo_kinds").num_columns(3).show(ui, |ui| {
                for (i, k) in neodapus_domain::ResourceKind::ALL.into_iter().enumerate() {
                    let mut on = opts.include.contains(&k);
                    if ui.checkbox(&mut on, k.catalog_label()).changed() {
                        if on {
                            opts.include.insert(k);
                        } else {
                            opts.include.remove(&k);
                        }
                    }
                    if i % 3 == 2 {
                        ui.end_row();
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Incluir todos").clicked() {
                    opts.include = neodapus_domain::ResourceKind::ALL.into_iter().collect();
                }
                if ui.button("Excluir todos").clicked() {
                    opts.include.clear();
                }
            });
            crate::widgets::section(ui, &pal, "Opciones de la obra para la explosión y el programa de suministros");
            ui.add_enabled(false, egui::Checkbox::new(&mut false, "Explotar los componentes de los costos horarios"))
                .on_disabled_hover_text(crate::widgets::pending_tooltip(neodapus_app::Stage::M1_5, "Costo horario de equipo"));
            ui.label(RichText::new("Tipo de ajuste").small());
            ui.horizontal(|ui| {
                ui.add_enabled(false, egui::RadioButton::new(true, "Sin ajuste"));
                ui.add_enabled(false, egui::RadioButton::new(false, "Sobre los insumos de mayor importe"));
            });
            if ui.button("Cambiar configuración de la obra…").clicked() {
                open_params_explosion = true;
            }
            ui.label(
                RichText::new("Hoy se aplica qué tipos aparecen. El alcance y el nivel de composición se aplican cuando existan las matrices (M1.3).")
                    .small()
                    .color(pal.brand),
            );
            ui.data_mut(|d| d.insert_temp(egui::Id::unique("explosion_draft"), opts.clone()));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Cancelar").clicked() {
                        app.dialogs.explosion = false;
                    }
                    if ui.button(RichText::new("Aceptar").strong()).clicked() {
                        accept = true;
                    }
                });
            });
        });
    if open_params_explosion && let Some(s) = app.session.as_ref() {
        app.dialogs.project = Some(ProjectDialog::for_doc(s.doc()).at(ParamsPage::Explosion));
    }
    if accept {
        app.views.explosion = opts;
        app.dialogs.explosion = false;
        app.queue.push(crate::actions::Action::OpenView(neodapus_app::ViewId::ResourceExplosion));
    }
    if !open || !app.dialogs.explosion {
        app.dialogs.explosion = false;
        ctx.data_mut(|d| d.remove::<crate::state::ExplosionOptions>(egui::Id::unique("explosion_draft")));
    }
}

/// Tiempo en que una pregunta recién abierta no atiende sus botones, en segundos. Es el
/// doble clic más lento con la configuración normal de Windows.
const QUESTION_PAUSE: f64 = 0.5;

/// Si la pregunta ya atiende sus botones. El segundo clic de un doble clic cae donde se
/// abrió la pregunta y no debe contestarla (N-11).
fn takes_clicks(ctx: &egui::Context, question: &str, open: bool) -> bool {
    let id = egui::Id::unique("pregunta_abierta_desde").with(question);
    if !open {
        ctx.data_mut(|d| d.remove::<f64>(id));
        return false;
    }
    let now = ctx.input(|i| i.time);
    let left = QUESTION_PAUSE - (now - ctx.data_mut(|d| *d.get_temp_mut_or(id, now)));
    if left > 0.0 {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
    }
    left <= 0.0
}

/// Botón de una pregunta. Las pruebas lo encuentran cuando ya atiende.
fn answer_button(ui: &mut egui::Ui, label: &str, key: &str, ready: bool) -> bool {
    let r = ui.add_enabled(ready, egui::Button::new(label));
    if ready {
        crate::script::mark(ui.ctx(), key, r.rect);
    }
    r.clicked()
}

/// «Cambios sin aplicar»: lo escrito que todavía no está en la obra.
fn drafts(app: &mut NeoApp, ctx: &egui::Context) {
    let ready = takes_clicks(ctx, "borradores", app.dialogs.drafts.is_some());
    let Some(prompt) = &app.dialogs.drafts else { return };
    let pal = app.palette;
    let names: Vec<String> = app.drafts_in(prompt.scope).iter().map(|d| app.draft_label(d)).collect();
    let stay = if prompt.scope == DraftScope::All { "Cancelar" } else { "Seguir escribiendo" };
    let mut answer = None;
    egui::Modal::new(egui::Id::unique("drafts_prompt")).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.heading("Cambios sin aplicar");
        ui.label("Escribió esto y todavía no lo aplica. No está en la obra ni en el archivo:");
        for n in &names {
            ui.label(RichText::new(format!("• {n}")).strong());
        }
        if let Some(e) = &prompt.error {
            ui.add_space(4.0);
            ui.label(RichText::new(e).color(pal.error));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            for (label, key, a) in [
                ("Aplicar", "borradores.aplicar", DraftsAnswer::Apply),
                ("Descartar", "borradores.descartar", DraftsAnswer::Discard),
                (stay, "borradores.cancelar", DraftsAnswer::Cancel),
            ] {
                if answer_button(ui, label, key, ready) {
                    answer = Some(a);
                }
            }
        });
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            answer = Some(DraftsAnswer::Cancel);
        }
    });
    app.dialogs.drafts_result = answer;
}

fn confirm(app: &mut NeoApp, ctx: &egui::Context) {
    let ready = takes_clicks(ctx, "guardar", app.dialogs.confirm_open);
    if !app.dialogs.confirm_open {
        return;
    }
    let name = app.session.as_ref().map(|s| s.title().to_string()).unwrap_or_default();
    let mut answer = None;
    egui::Modal::new(egui::Id::unique("confirm_discard")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading("Cambios sin guardar");
        ui.label(format!("La obra «{name}» tiene cambios sin guardar. ¿Desea guardarlos antes de continuar?"));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if answer_button(ui, "Guardar", "cambios.guardar", ready) {
                answer = Some(ConfirmAnswer::Save);
            }
            if answer_button(ui, "No guardar", "cambios.no_guardar", ready) {
                answer = Some(ConfirmAnswer::Discard);
            }
            if answer_button(ui, "Cancelar", "cambios.cancelar", ready)
                || ui.input(|i| i.key_pressed(egui::Key::Escape))
            {
                answer = Some(ConfirmAnswer::Cancel);
            }
        });
    });
    if let Some(a) = answer {
        app.dialogs.confirm_open = false;
        app.dialogs.confirm_result = Some(a);
    }
}

fn confirm_delete(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(path) = app.dialogs.delete_project.clone() else { return };
    let pal = app.palette;
    let name = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    let mut answer = None;
    egui::Modal::new(egui::Id::unique("confirm_delete")).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.heading("Eliminar obra");
        ui.label(format!("¿Enviar «{name}» a la papelera?"));
        ui.label(RichText::new(path.display().to_string()).small().color(pal.text_muted));
        ui.label(
            RichText::new("Se puede recuperar desde la papelera del sistema mientras no se vacíe.")
                .small()
                .color(pal.text_muted),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let ok = ui.button(RichText::new("Enviar a la papelera").color(pal.error));
            crate::script::mark(ui.ctx(), "eliminar.confirmar", ok.rect);
            if ok.clicked() {
                answer = Some(true);
            }
            let cancel = ui.button("Cancelar");
            crate::script::mark(ui.ctx(), "eliminar.cancelar", cancel.rect);
            if cancel.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                answer = Some(false);
            }
        });
    });
    if let Some(yes) = answer {
        app.dialogs.delete_project = None;
        if yes {
            app.delete_project_file(&path);
        }
    }
}

fn about(app: &mut NeoApp, ctx: &egui::Context) {
    if !app.dialogs.about {
        return;
    }
    let pal = app.palette;
    let mut open = true;
    egui::Window::new(format!("Acerca de {APP_DISPLAY_NAME}")).open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.label(RichText::new(format!("{APP_DISPLAY_NAME} · etapa {DEVELOPMENT_STAGE}, en desarrollo")).strong());
        let version = format!("Número interno de versión: {}. Se cambia cuando se cierra la etapa.", env!("CARGO_PKG_VERSION"));
        ui.label(RichText::new(version).small().color(pal.text_muted));
        ui.label(format!(
            "Nombre técnico: «{APP_TECHNICAL_NAME}». Archivo de obra: SQLite con extensión .{PROJECT_FILE_EXTENSION}. El logo y la paleta siguen en revisión."
        ));
        ui.add_space(4.0);
        ui.label("Licencia GPL-3.0-or-later. JADIT — JADA Ingeniería Integral.");
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Desarrollo de sala limpia: toma como referencia funcional la forma de trabajo de los programas de presupuestos usados en México, \
                 sin copiar su código, íconos, imágenes, textos ni formatos. Identidad visual propia.",
            )
            .small()
            .color(pal.text_muted),
        );
    });
    app.dialogs.about = open;
}

pub const SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+N", "Nueva obra"),
    ("Ctrl+O", "Abrir obra"),
    ("Ctrl+S", "Guardar"),
    ("Ctrl+Mayús+S", "Guardar como"),
    ("Ctrl+P", "Parámetros del proyecto"),
    ("Ctrl+Z", "Deshacer"),
    ("Ctrl+Y · Ctrl+Mayús+Z", "Rehacer"),
    ("Ctrl+F", "Buscar en la obra y sus catálogos"),
    (
        "F5",
        "En una lista de recursos, buscarlos en la biblioteca, en otras obras y en la obra; en las demás vistas, como Ctrl+F",
    ),
    ("F4", "Análisis de presupuesto"),
    ("F9", "Recalcular"),
    ("Mayús+F2", "Desglose del concepto"),
    ("Insert · Ctrl+Enter", "Insertar concepto"),
    ("Ctrl+G · Ctrl+Mayús+A", "Insertar agrupador"),
    ("Ctrl+Mayús+G", "Insertar agrupador en el siguiente nivel"),
    ("Supr", "Eliminar selección"),
    ("F2", "Editar descripción"),
    ("Enter", "Editar cantidad (en concepto) / aplicar edición"),
    ("Tab · Mayús+Tab", "Siguiente / anterior celda en edición"),
    ("Esc", "Cancelar edición / quitar selección"),
    ("↑ ↓ · Re Pág · Av Pág", "Moverse entre renglones (Mayús extiende la selección)"),
    ("← →", "Contraer / expandir agrupador"),
    ("Alt+↑ · Alt+↓", "Subir / bajar renglón"),
    ("Alt+→ · Alt+←", "Sangrar / desangrar"),
    ("Ctrl+C · Ctrl+V", "Copiar / pegar renglones (formato Excel)"),
    ("Ctrl+A", "Seleccionar todo"),
    ("En catálogos: Insert", "Agregar recurso"),
    ("En catálogos: F2", "Editar en celda (Tab pasa a la siguiente)"),
    ("En catálogos: Mayús+F2 · doble clic", "Ficha del recurso"),
    ("En catálogos: Supr", "Eliminar o desactivar, con vista previa"),
    ("En catálogos: Ctrl+Mayús+D", "Desactivar o reactivar"),
    ("En catálogos: Ctrl+C y Ctrl+V", "Copiar los seleccionados y pegar desde Excel, con vista previa"),
    ("En catálogos: Ctrl+Mayús+F", "Cambiar la familia de la selección"),
    ("En catálogos: Ctrl+Mayús+J", "Adjuntar documentos al recurso seleccionado"),
    ("En catálogos: Mayús+clic en un título", "Ordenar también por esa columna"),
    ("En la ficha: Enter · Ctrl+Enter", "Aceptar / aceptar y nuevo"),
    ("F7 · F8", "Mostrar u ocultar explorador / panel inferior"),
    ("Ctrl+F1", "Contraer o expandir la cinta"),
    ("F1", "Abrir o cerrar esta lista (también se cierra con Esc)"),
];

fn shortcuts(app: &mut NeoApp, ctx: &egui::Context) {
    if !app.dialogs.shortcuts {
        return;
    }
    let mut open = true;
    egui::Window::new("Atajos de teclado")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            // Cabe en cualquier pantalla: lo que no, se desplaza (F-04).
            let height = (ctx.content_rect().height() - 90.0).max(120.0);
            egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
                egui::Grid::new("shortcuts").num_columns(2).striped(true).spacing([16.0, 3.0]).show(ui, |ui| {
                    for (k, d) in SHORTCUTS {
                        ui.label(RichText::new(*k).monospace());
                        ui.label(*d);
                        ui.end_row();
                    }
                });
            });
        })
        .inspect(|w| crate::script::mark(ctx, "atajos.ventana", w.response.rect));
    app.dialogs.shortcuts = open;
}

/// Importa en el diálogo de datos de la obra los parámetros de la obra en
/// `path` (también lo usa la prueba de uso).
pub fn import_params_from(app: &mut NeoApp, dlg: &mut ProjectDialog, path: &std::path::Path) -> bool {
    let Some(sheet) = app.session.as_ref().map(|s| s.doc().sheet.clone()) else { return false };
    let result = neodapus_app::ProjectStore::peek(&app.store, path)
        .map_err(|e| e.to_string())
        .and_then(|source| dlg.apply_import(&source, &sheet));
    match result {
        Ok(()) => {
            app.log.info(format!("Parámetros de {} listos; se aplican al aceptar.", path.display()));
            true
        }
        Err(e) => {
            app.log.error(format!("No se pudieron importar los parámetros de {}: {e}", path.display()));
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::safe_file_name;

    #[test]
    fn file_names_are_safe() {
        assert_eq!(safe_file_name("Local comercial Irapuato"), "Local comercial Irapuato");
        assert_eq!(safe_file_name("Obra 1/2: etapa*A"), "Obra 1_2_ etapa_A");
        assert_eq!(safe_file_name("..."), "obra");
        assert_eq!(safe_file_name("  "), "obra");
    }
}
