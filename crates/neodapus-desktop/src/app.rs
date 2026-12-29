//! Aplicación de escritorio: estado de la ventana y despacho de acciones.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use egui_dock::DockState;
use neodapus_app::resource_list::StatusFilter;
use neodapus_app::{
    APP_DISPLAY_NAME, AppError, Command, DEVELOPMENT_STAGE, Effect, MessageLog, PROJECT_FILE_EXTENSION, Session,
    ViewId, budget_ops, clipboard,
};
use neodapus_domain::{DomainError, ResourceId};
use neodapus_store::{SqliteLibraryStore, SqliteStore};

use crate::actions::Action;
use crate::dialogs::Dialogs;
use crate::dialogs::resource_compare::Way;
use crate::drafts::DraftScope;
use crate::screenshot::ScreenshotScript;
use crate::state::{ContextTab, ListPlace, Prefs, ResourceListState, ViewStates};
use crate::theme::{self, Palette};

const PREFS_KEY: &str = "neodapus.prefs";
const DOCK_KEY: &str = "neodapus.dock";

/// Opciones de arranque.
#[derive(Clone, Debug, Default)]
pub struct StartupOptions {
    pub open: Option<PathBuf>,
    pub demo: bool,
    pub screenshot_dir: Option<PathBuf>,
    /// Con `screenshot_dir`: corre la prueba de uso en vez del recorrido.
    pub usage_test: bool,
    /// Mide «Duplicados posibles» con 50 000 recursos y deja ahí el resultado.
    pub measure_dir: Option<PathBuf>,
    /// Medir documentos en vez de duplicados.
    pub measure_documents: bool,
    pub measure_fields: bool,
    pub measure_search: bool,
    pub reset_layout: bool,
}

pub struct NeoApp {
    pub store: SqliteStore,
    pub libraries: SqliteLibraryStore,
    pub session: Option<Session>,
    pub log: MessageLog,
    pub prefs: Prefs,
    pub dock: Option<DockState<ViewId>>,
    pub views: ViewStates,
    pub dialogs: Dialogs,
    pub queue: Vec<Action>,
    pub search_query: String,
    pub focus_search: bool,
    pub palette: Palette,
    /// Acción pendiente de confirmar porque hay cambios sin guardar.
    pub confirm_discard: Option<Action>,
    /// Lo no aplicado se descartó en la pregunta y falta contestar la de guardar.
    pub drafts_discarded: bool,
    pub(crate) allow_close: bool,
    last_title: String,
    pub screenshot: Option<ScreenshotScript>,
    measure: Option<crate::measure::Measure>,
    measure_documents: Option<crate::measure_documents::Measure>,
    measure_fields: Option<crate::measure_fields::Measure>,
    measure_search: Option<crate::measure_search::Measure>,
    /// Vista con foco en el área central durante este cuadro.
    pub focused_view: Option<ViewId>,
    /// Eventos de teclado que la prueba de uso entrega a egui, uno por
    /// cuadro (`None` = un cuadro sin eventos).
    pub injected: std::collections::VecDeque<crate::script::Injected>,
    /// Lo último que se copió de una lista de recursos, con sus columnas y sus monedas.
    pub copied: Option<neodapus_app::resource_paste::Copied>,
    /// Archivos leídos para buscar en ellos y copiar de ellos.
    pub books: crate::books::Books,
    /// Altas de la obra que falta proponer a la biblioteca activa.
    pub proposed: std::collections::BTreeSet<ResourceId>,
    /// Dónde se buscó la última vez.
    pub search_in: crate::dialogs::resource_search::Where,
    pub ctx: egui::Context,
    /// Lo que corre en otro hilo. Mientras hay algo, lo abierto no se toca.
    pub task: Option<crate::tasks::Task>,
    /// Qué hacer cuando termine de guardarse lo que se está guardando.
    pub after_save: Option<Action>,
    /// Cómo terminó el último guardado.
    pub saved: bool,
}

/// Pide el archivo de una biblioteca.
fn pick_library(title: &str) -> Option<PathBuf> {
    let files = &[neodapus_app::LIBRARY_FILE_EXTENSION];
    crate::script::pick_file(rfd::FileDialog::new().set_title(title).add_filter("Biblioteca de NEODAPUS", files))
}

/// Carpeta propuesta para obras nuevas: «NEODAPUS» dentro de la carpeta personal.
pub fn default_projects_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from);
    home.unwrap_or_else(|| PathBuf::from(".")).join(APP_DISPLAY_NAME)
}

pub fn default_dock() -> DockState<ViewId> {
    DockState::new(vec![ViewId::Start])
}

impl NeoApp {
    pub fn new(cc: &eframe::CreationContext<'_>, opts: StartupOptions) -> Self {
        let mut prefs: Prefs = cc.storage.and_then(|s| eframe::get_value(s, PREFS_KEY)).unwrap_or_default();
        let mut dock: DockState<ViewId> =
            cc.storage.and_then(|s| eframe::get_value(s, DOCK_KEY)).unwrap_or_else(default_dock);
        if opts.reset_layout || opts.screenshot_dir.is_some() || opts.measure_dir.is_some() {
            prefs = Prefs::default();
            dock = default_dock();
            // También se olvida el estado guardado de egui (desplazamientos,
            // anchos de columna), para empezar desde una ventana limpia.
            cc.egui_ctx.memory_mut(|m| *m = Default::default());
        }
        // Las vistas que requieren obra no se restauran sin obra.
        dock.retain_tabs(|v| !v.needs_project());
        if dock.iter_all_tabs().next().is_none() {
            dock = default_dock();
        }
        theme::apply(&cc.egui_ctx, prefs.theme);
        let mut app = Self {
            store: SqliteStore,
            libraries: SqliteLibraryStore,
            session: None,
            log: MessageLog::default(),
            copied: None,
            palette: Palette::for_mode(prefs.theme),
            prefs,
            dock: Some(dock),
            views: ViewStates::default(),
            dialogs: Dialogs::default(),
            queue: Vec::new(),
            search_query: String::new(),
            focus_search: false,
            confirm_discard: None,
            drafts_discarded: false,
            allow_close: false,
            last_title: String::new(),
            screenshot: opts
                .screenshot_dir
                .map(|d| if opts.usage_test { ScreenshotScript::usage(d) } else { ScreenshotScript::new(d) }),
            measure_fields: opts
                .measure_dir
                .clone()
                .filter(|_| opts.measure_fields)
                .map(crate::measure_fields::Measure::new),
            measure_search: opts
                .measure_dir
                .clone()
                .filter(|_| opts.measure_search)
                .map(crate::measure_search::Measure::new),
            measure: opts
                .measure_dir
                .clone()
                .filter(|_| !opts.measure_documents && !opts.measure_fields && !opts.measure_search)
                .map(crate::measure::Measure::new),
            measure_documents: opts
                .measure_dir
                .filter(|_| opts.measure_documents)
                .map(crate::measure_documents::Measure::new),
            focused_view: None,
            injected: Default::default(),
            books: Default::default(),
            proposed: Default::default(),
            search_in: Default::default(),
            ctx: cc.egui_ctx.clone(),
            task: None,
            after_save: None,
            saved: false,
        };
        app.log.info(format!("{APP_DISPLAY_NAME} {DEVELOPMENT_STAGE} iniciado."));
        if let Some(p) = opts.open {
            app.queue.push(Action::OpenPath(p));
        } else if opts.demo || app.screenshot.as_ref().is_some_and(|s| s.opens_demo) {
            app.queue.push(Action::OpenDemo);
        }
        app
    }

    pub fn has_project(&self) -> bool {
        self.session.is_some()
    }

    /// `true` si lo abierto es una biblioteca y no una obra.
    pub fn in_library(&self) -> bool {
        self.session.as_ref().is_some_and(Session::is_library)
    }

    pub fn is_dirty(&self) -> bool {
        self.session.as_ref().is_some_and(Session::is_dirty)
    }

    // ------------------------------------------------------------------ vistas

    pub fn open_view(&mut self, view: ViewId) {
        if view.needs_project() && self.session.is_none() {
            self.log.warn(format!("«{}» requiere una obra abierta.", view.title()));
            return;
        }
        if self.in_library() && !view.works_in_library() {
            self.log.info(format!("«{}» es de una obra; lo abierto es una biblioteca.", view.title()));
            return;
        }
        let dock = self.dock.get_or_insert_with(default_dock);
        if dock.find_tab(&view).is_none() {
            dock.push_to_first_leaf(view);
        }
        // La vista abierta queda al frente y con el foco del teclado: así,
        // por ejemplo, Insert agrega un concepto en cuanto se abre la obra,
        // sin tener que hacer clic en la hoja primero.
        if let Some(path) = dock.find_tab(&view) {
            let _ = dock.set_active_tab(path);
            dock.set_focused_node_and_surface(path.node_path());
        }
    }

    pub fn active_view(&mut self) -> Option<ViewId> {
        self.dock.as_mut().and_then(|d| d.find_active_focused().map(|(_, v)| *v))
    }

    fn close_project_views(&mut self) {
        if let Some(d) = self.dock.as_mut() {
            d.retain_tabs(|v| !v.needs_project());
            if d.iter_all_tabs().next().is_none() {
                *d = default_dock();
            }
        }
    }

    // ------------------------------------------------------------------ edición

    /// Ejecuta un comando sobre la obra y ajusta la selección.
    pub fn execute(&mut self, cmd: Command) -> Option<Effect> {
        let label = cmd.label();
        match self.try_execute(cmd) {
            Ok(effect) => Some(effect),
            Err(e) => {
                self.log.error(format!("{label}: {e}"));
                None
            }
        }
    }

    /// Como [`Self::execute`], pero quien llama muestra el error.
    pub fn try_execute(&mut self, cmd: Command) -> Result<Effect, AppError> {
        if self.task.is_some() {
            return Err(AppError::Invalid(crate::tasks::BUSY.into()));
        }
        let session = self.session.as_mut().ok_or_else(|| AppError::Invalid("no hay una obra abierta".into()))?;
        let next = session.doc().catalog.resources.next_id();
        let effect = session.execute(cmd)?;
        if self.prefs.propose_new && !session.is_library() {
            self.proposed.extend(effect.resources.iter().filter(|id| id.0 >= next));
        }
        self.after_change(&effect);
        Ok(effect)
    }

    /// Selecciona lo que cambió y olvida lo que ya no existe, en cada lista.
    fn after_resources(&mut self, effect: &Effect) {
        let Some(session) = self.session.as_ref() else { return };
        let resources = &session.doc().catalog.resources;
        for (place, st) in &mut self.views.lists {
            st.prune(|id| {
                resources.get(id).is_some_and(|r| match place {
                    ListPlace::Catalog(kind) => r.kind == *kind,
                    ListPlace::All | ListPlace::Families => true,
                })
            });
        }
        for n in &effect.notices {
            self.log.warn(n.clone());
        }
        let Some(first) = effect.resources.first().and_then(|id| resources.get(*id)) else { return };
        let same: Vec<_> = effect
            .resources
            .iter()
            .copied()
            .filter(|id| resources.get(*id).is_some_and(|r| r.kind == first.kind))
            .collect();
        for (place, ids) in [
            (ListPlace::Catalog(first.kind), &same),
            (ListPlace::All, &effect.resources),
            (ListPlace::Families, &effect.resources),
        ] {
            let st = self.views.list(place);
            st.select_all(ids);
            st.scroll_to = Some(first.id);
        }
    }

    /// Dónde está la lista de recursos abierta, si la vista activa es una.
    pub fn list_place(&mut self) -> Option<ListPlace> {
        ListPlace::of(self.active_view()?)
    }

    /// Recursos que enseña la lista de la vista activa.
    pub fn visible_resources(&mut self) -> BTreeSet<ResourceId> {
        match (self.list_place(), self.session.as_ref()) {
            (Some(place), Some(s)) => {
                let st = self.views.lists.entry(place).or_insert_with(|| ResourceListState::new(place.list()));
                st.view(s, place.list()).ids.iter().copied().collect()
            }
            _ => BTreeSet::new(),
        }
    }

    /// Enseña lo que se acaba de copiar: en «Todos» si desde ahí se llamó.
    pub fn show_copied(&mut self, ids: &[ResourceId]) {
        let all = self.list_place() == Some(ListPlace::All);
        self.show_in(ids, all);
    }

    /// Enseña esos recursos ya seleccionados: en su catálogo, o en «Todos» si son de varios.
    pub(crate) fn show_resources(&mut self, ids: &[ResourceId]) {
        self.show_in(ids, false);
    }

    fn show_in(&mut self, ids: &[ResourceId], all: bool) {
        let resources = &self.session.as_ref().expect("verificado").doc().catalog.resources;
        let found: Vec<_> = ids.iter().filter_map(|id| resources.get(*id)).map(|r| (r.id, r.kind, r.status)).collect();
        let Some(&(first, kind, _)) = found.first() else { return };
        let same = !all && found.iter().all(|(_, k, _)| *k == kind);
        let place = if same { ListPlace::Catalog(kind) } else { ListPlace::All };
        self.open_view(place.view());
        let st = self.views.list(place);
        // Nada de la lista los puede esconder: ni un filtro ni un grupo contraído.
        let keep = st.query.status;
        st.query.clear_filters();
        if found.iter().all(|(_, _, status)| keep.accepts(*status)) {
            st.query.set_status(keep);
        } else if found.iter().all(|(_, _, status)| StatusFilter::Merged.accepts(*status)) {
            st.query.set_status(StatusFilter::Merged);
        }
        st.query.collapsed.clear();
        let ids: Vec<ResourceId> = found.iter().map(|(id, ..)| *id).collect();
        st.select_all(&ids);
        st.scroll_to = Some(first);
    }

    /// Copia recursos dentro de su catálogo, con clave consecutiva (manual, pág. 253).
    pub fn copy_resources_here(&mut self, ids: &[ResourceId]) {
        let Some(s) = self.session.as_ref() else { return };
        let Some(cmd) = neodapus_app::resources::duplicate(&s.doc().catalog, ids, chrono::Utc::now()) else { return };
        if let Some(effect) = self.execute(cmd) {
            let resources = &self.session.as_ref().expect("verificado").doc().catalog.resources;
            let codes: Vec<String> =
                effect.resources.iter().filter_map(|id| resources.get(*id)).map(|r| r.code.clone()).collect();
            let what = match codes.as_slice() {
                [one] => format!("Copia creada con la clave «{one}»"),
                many => format!("{} copias creadas, de «{}» a «{}»", many.len(), many[0], many[many.len() - 1]),
            };
            self.log.success(format!("{what}. Ctrl+Z para deshacer."));
            self.warn_if_hidden(&effect.resources);
        }
    }

    /// Recursos seleccionados y a la vista, el activo primero. Lo que el filtro oculta
    /// sigue seleccionado, pero ninguna acción lo alcanza (F-03): se avisa cuántos son.
    pub fn selected_resources(&mut self) -> Vec<ResourceId> {
        let visible = self.visible_resources();
        let Some(place) = self.list_place() else { return Vec::new() };
        let st = self.views.list(place);
        let active = st.active.filter(|a| st.selection.contains(a));
        let mut ids: Vec<ResourceId> =
            active.into_iter().chain(st.selection.iter().copied().filter(|id| Some(*id) != active)).collect();
        let all = ids.len();
        ids.retain(|id| visible.contains(id));
        if all > ids.len() {
            self.log.warn(format!("{} seleccionado(s) no están a la vista y no se incluyen.", all - ids.len()));
        }
        ids
    }

    /// Avisa si lo que se acaba de agregar no se ve en la lista activa.
    pub fn warn_if_hidden(&mut self, ids: &[ResourceId]) {
        if self.list_place().is_none() {
            return;
        }
        let visible = self.visible_resources();
        let Some(s) = self.session.as_ref() else { return };
        for r in ids.iter().filter(|id| !visible.contains(id)).filter_map(|id| s.doc().catalog.resources.get(*id)) {
            self.log.warn(format!(
                "«{}» se agregó, pero la lista no lo enseña por el filtro o porque su grupo está contraído.",
                r.code
            ));
        }
    }

    /// Deshace dando otra clave a los recursos indicados (RN‑05).
    pub fn undo_with(&mut self, codes: BTreeMap<ResourceId, String>) {
        if self.busy() {
            return;
        }
        let Some(result) = self.session.as_mut().map(|s| s.undo_with(&codes)) else { return };
        match result {
            Ok((label, effect)) => {
                self.after_step("Deshacer", &label, &effect);
            }
            Err(AppError::Domain(e @ DomainError::CodeTaken { .. })) => {
                let message = e.to_string();
                let DomainError::CodeTaken { id, suggestion, .. } = e else { return };
                self.dialogs.resource.undo_code =
                    Some(crate::dialogs::resource::UndoCodeDialog { codes, id, message, code: suggestion });
            }
            Err(e @ AppError::NothingToUndo) => self.log.info(e.to_string()),
            Err(e) => self.log.error(format!("Deshacer: {e}")),
        }
    }

    /// Después de deshacer o rehacer. La barra de estado enseña el último mensaje, así que
    /// lo que no pudo regresar se dice al final.
    fn after_step(&mut self, what: &str, label: &str, effect: &Effect) {
        self.log.info(format!("{what}: {label}"));
        self.after_change(effect);
        if effect.notices.len() > 1 {
            self.log.warn(format!("{what} dejó {} avisos: vea Mensajes", effect.notices.len()));
        }
    }

    fn after_change(&mut self, effect: &Effect) {
        self.after_resources(effect);
        let Some(session) = self.session.as_ref() else { return };
        self.views.purchasing.comparison.forget_active(&session.doc().catalog);
        let budget = &session.doc().budget;
        // Pestañas de desglose de elementos que ya no existen.
        if let Some(d) = self.dock.as_mut() {
            d.retain_tabs(|v| !matches!(v, ViewId::ConceptBreakdown(id) if !budget.contains(*id)));
        }
        if self.views.budget.cut.as_ref().is_some_and(|(ids, _)| ids.iter().any(|id| !budget.contains(*id))) {
            self.views.budget.cut = None;
        }
        let st = &mut self.views.budget;
        st.prune(|id| budget.contains(id));
        if let Some(first) = effect.created.first() {
            // Mostrar lo creado: expandir ancestros y seleccionar.
            let mut cur = budget.get(*first).and_then(|n| n.parent);
            while let Some(p) = cur {
                st.collapsed.remove(&p);
                cur = budget.get(p).and_then(|n| n.parent);
            }
            st.select_only(*first);
            st.scroll_to = Some(*first);
        }
    }

    // ------------------------------------------------------------------ archivo

    pub(crate) fn replace_session(&mut self, session: Session, path: Option<&Path>) {
        let library = session.is_library();
        self.session = Some(session);
        self.views = ViewStates::default();
        self.dialogs.project = None;
        // Una búsqueda o una copia son del archivo que estaba abierto.
        self.dialogs.documents = Default::default();
        self.dialogs.search = None;
        self.dialogs.copy = None;
        self.dialogs.compare = None;
        (self.dialogs.merge, self.dialogs.revert, self.dialogs.purge) = (None, None, None);
        self.proposed.clear();
        self.close_project_views();
        if let Some(p) = path.filter(|_| !library) {
            self.prefs.push_recent(p.to_path_buf());
        }
        self.open_view(if library { ViewId::AllResources } else { ViewId::BudgetSheet });
        if let Some(d) = self.dock.as_mut()
            && let Some(start) = d.find_tab(&ViewId::Start)
        {
            d.remove_tab(start);
        }
    }

    fn pick_save_path(&self, suggested: &str) -> Option<PathBuf> {
        let mut p = rfd::FileDialog::new()
            .set_title("Guardar obra")
            .add_filter("Obra de NEODAPUS", &[PROJECT_FILE_EXTENSION])
            .set_file_name(format!("{suggested}.{PROJECT_FILE_EXTENSION}"))
            .save_file()?;
        if p.extension().is_none_or(|e| e != PROJECT_FILE_EXTENSION) {
            p.set_extension(PROJECT_FILE_EXTENSION);
        }
        Some(p)
    }

    fn sanitized_name(&self) -> String {
        let name = self.session.as_ref().map(|s| s.title().to_string()).unwrap_or_else(|| "obra".into());
        name.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).take(60).collect()
    }

    /// Acepta la celda que siga abierta, como al salir de ella con Enter. `false` si no
    /// se puede: se queda abierta con el motivo, o espera la respuesta de un aviso.
    fn accept_open_cell(&mut self) -> bool {
        if !crate::views::documents::accept_written(self) {
            return false;
        }
        if !crate::views::budget::commit_edit(self) {
            self.open_view(ViewId::BudgetSheet);
            return false;
        }
        let open: Vec<_> = self.views.lists.iter().filter(|(_, s)| s.editing.is_some()).map(|(p, _)| *p).collect();
        for place in open {
            if !crate::views::catalog::commit_edit(self, place) {
                self.open_view(place.view());
                return false;
            }
        }
        self.dialogs.resource.confirm.is_none() && self.dialogs.resource.unit.is_none()
    }

    /// Si al dejar la obra se perdería algo: cambios sin guardar o una celda abierta que
    /// no se puede aceptar.
    pub fn would_lose_work(&mut self) -> bool {
        !self.accept_open_cell() || self.is_dirty()
    }

    /// Guarda; devuelve `true` si ya quedó guardado. Lo escrito en una celda abierta entra
    /// en el guardado; si no es válido, no se guarda nada (F-02). Con documentos que leer o
    /// escribir sigue en otro hilo: devuelve `false` y [`NeoApp::task`] lo dice.
    pub fn save(&mut self, force_dialog: bool) -> bool {
        self.saved = false;
        if !self.accept_open_cell() {
            self.log.warn("No se guardó: antes corrija la celda abierta o cancélela con Esc, o conteste el aviso.");
            return false;
        }
        let Some(session) = self.session.as_ref() else { return false };
        let library = session.is_library();
        let other = force_dialog || session.path().is_none();
        let path = if other {
            let path = if library { self.pick_library_path() } else { self.pick_save_path(&self.sanitized_name()) };
            if path.is_none() {
                self.log.info("Guardado cancelado.");
                return false;
            }
            path
        } else {
            None
        };
        self.save_to(path.as_deref());
        self.saved
    }

    /// Guarda en su archivo, o en `path` si se da (lo que hace «Guardar como» después de
    /// elegir el nombre).
    pub fn save_to(&mut self, path: Option<&Path>) {
        self.saved = false;
        let Some(session) = self.session.as_ref() else { return };
        let job = match session.save_job(path) {
            Ok(j) => j,
            Err(e) => return self.log.error(format!("No se pudo guardar: {e}")),
        };
        let (project, library) = (self.store, self.libraries);
        let (other, discarded) = (path.is_some(), self.drafts_discarded);
        let title = if job.is_library() { "Guardando la biblioteca…" } else { "Guardando la obra…" };
        self.run_task(title, job.document_bytes(), move |control| {
            let done =
                if job.is_library() { job.run_library(&library, control) } else { job.run_project(&project, control) };
            Box::new(move |app| app.save_finished(done, other, discarded))
        });
    }

    fn save_finished(
        &mut self,
        done: Result<neodapus_app::session::SaveDone, neodapus_app::AppError>,
        other: bool,
        drafts_discarded: bool,
    ) {
        let library = self.in_library();
        if library {
            self.views.reference.forget();
        }
        let Some(session) = self.session.as_mut() else { return };
        let path = match done {
            Ok(d) => session.finish_save(d),
            Err(e) => {
                let error = e.to_string();
                if error.contains(neodapus_app::task::CANCELED_TEXT) {
                    return self.log.info("Guardado cancelado: ningún archivo cambió.");
                }
                return self.log.error(format!("No se pudo guardar: {error}"));
            }
        };
        self.saved = true;
        for n in session.save_notices().to_vec() {
            self.log.warn(n);
        }
        // «Guardada» no incluye lo que se escribió y no se ha aplicado (N-02).
        let what = if library { "Biblioteca" } else { "Obra" };
        match self.drafts_text().filter(|_| !drafts_discarded) {
            Some(left) => self
                .log
                .warn(format!("Guardada, pero falta aplicar: {left}. Eso no está en el archivo {}", path.display())),
            None => self.log.success(format!("{what} guardada en {}", path.display())),
        }
        if library {
            self.library_saved(&path, other);
        } else {
            self.prefs.push_recent(path);
        }
    }

    fn open_path(&mut self, path: PathBuf) {
        // Manda el contenido, no la extensión (RN‑69).
        if matches!(neodapus_store::file_kind(&path), Ok(Some(neodapus_domain::FileKind::Library))) {
            return self.open_library(&path);
        }
        let store = self.store;
        let bytes = crate::tasks::weight([path.as_path()]);
        self.run_task("Abriendo la obra…", bytes, move |control| {
            let opened = Session::open(&store, &path);
            let canceled = control.commit().is_err();
            Box::new(move |app| match canceled {
                true => app.log.info(format!("No se abrió {}: se canceló.", path.display())),
                false => app.after_open(path, opened),
            })
        });
    }

    /// Respuesta del diálogo «Moneda de la obra». `None` = canceló.
    pub fn currency_answered(&mut self, path: PathBuf, code: Option<String>) {
        let Some(code) = code else {
            self.log.info(format!("No se abrió {}: falta definir su moneda. El archivo no cambió.", path.display()));
            return;
        };
        let opened = Session::open_with_currency(&self.store, &path, &code);
        let ok = opened.is_ok();
        self.after_open(path, opened);
        if ok {
            self.log.success(format!("Moneda de la obra: {code}. Guarde la obra para conservarla."));
        }
    }

    fn after_open(&mut self, path: PathBuf, opened: Result<Session, neodapus_app::AppError>) {
        match opened {
            Ok(s) => {
                self.log.success(format!("Obra abierta: {}", path.display()));
                for n in s.notices() {
                    self.log.warn(n.clone());
                }
                self.replace_session(s, Some(&path));
            }
            Err(neodapus_app::AppError::NeedsCurrency(m)) => {
                self.dialogs.currency = Some(crate::dialogs::CurrencyDialog::new(path, *m));
            }
            Err(e) => {
                self.prefs.recent.retain(|p| p.exists());
                self.log.error(format!("No se pudo abrir {}: {e}", path.display()));
            }
        }
    }

    fn backup(&mut self) {
        if self.in_library() {
            if let Some(s) = self.session.as_ref()
                && let Some(path) = s.path().map(Path::to_path_buf)
            {
                let name = s.title().to_string();
                self.backup_library(&path, &name);
            }
            return;
        }
        if self.session.as_ref().and_then(|s| s.path()).is_none() {
            self.log.warn("Guarde la obra en un archivo antes de respaldarla.");
            return;
        }
        if self.is_dirty() {
            self.log.warn("El respaldo copia la última versión guardada; hay cambios sin guardar que no se incluirán.");
        }
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M");
        let Some(dest) = rfd::FileDialog::new()
            .set_title("Respaldar obra")
            .add_filter("Obra de NEODAPUS", &[PROJECT_FILE_EXTENSION])
            .set_file_name(format!("{}-respaldo-{stamp}.{PROJECT_FILE_EXTENSION}", self.sanitized_name()))
            .save_file()
        else {
            return;
        };
        self.backup_to(&dest);
    }

    /// Envía a la papelera el archivo de una obra (después de confirmar).
    /// No elimina la obra abierta ni un archivo que no sea obra de NEODAPUS.
    /// ¿Se puede eliminar esa obra? Se revisa antes de pedir la confirmación
    /// y otra vez al confirmar: no la obra abierta, no un archivo que no sea
    /// `.neodapus` y no uno que no abre como obra. Explica el motivo en los
    /// mensajes.
    pub fn can_delete_project_file(&mut self, path: &Path) -> bool {
        let same = |a: &Path, b: &Path| match (a.canonicalize(), b.canonicalize()) {
            (Ok(x), Ok(y)) => x == y,
            _ => a == b,
        };
        if self.session.as_ref().and_then(|s| s.path()).is_some_and(|p| same(p, path)) {
            self.log.warn("Esa obra está abierta: ciérrela antes de eliminarla.");
            return false;
        }
        if path.extension().is_none_or(|e| !e.eq_ignore_ascii_case(PROJECT_FILE_EXTENSION)) {
            self.log.warn(format!("Solo se eliminan archivos .{PROJECT_FILE_EXTENSION}."));
            return false;
        }
        if let Err(e) = neodapus_app::ProjectStore::peek(&self.store, path) {
            self.log.warn(format!(
                "No se eliminó {}: no abre como obra de NEODAPUS ({e}). Si es un archivo dañado, bórrelo desde el Explorador.",
                path.display()
            ));
            return false;
        }
        true
    }

    /// Envía la obra a la papelera (lo que hace «Enviar a la papelera» en la
    /// confirmación) y la quita de las obras recientes.
    pub fn delete_project_file(&mut self, path: &Path) -> bool {
        if !self.can_delete_project_file(path) {
            return false;
        }
        let same = |a: &Path, b: &Path| match (a.canonicalize(), b.canonicalize()) {
            (Ok(x), Ok(y)) => x == y,
            _ => a == b,
        };
        match trash::delete(path) {
            Ok(()) => {
                self.prefs.recent.retain(|p| !same(p, path) && p.exists());
                self.prefs.projects.retain(|p| !same(p, path));
                self.log.success(format!("Obra enviada a la papelera: {}", path.display()));
                true
            }
            Err(e) => {
                self.log.error(format!("No se pudo enviar a la papelera {}: {e}", path.display()));
                false
            }
        }
    }

    /// Respalda la obra abierta en `dest` (lo que hace «Respaldar» después de
    /// elegir el archivo). Devuelve `true` si ya se creó el respaldo.
    pub fn backup_to(&mut self, dest: &Path) -> bool {
        self.saved = false;
        let Some(src) = self.session.as_ref().and_then(|s| s.path().map(Path::to_path_buf)) else {
            self.log.warn("Guarde la obra en un archivo antes de respaldarla.");
            return false;
        };
        let (store, dest) = (self.store, dest.to_path_buf());
        self.run_task("Respaldando la obra…", crate::tasks::weight([src.as_path()]), move |control| {
            let made = neodapus_app::library::copy_archive(&store, &src, &dest, control);
            Box::new(move |app| match made {
                Ok(notices) => {
                    app.saved = true;
                    app.log.success(format!("Respaldo creado: {}", dest.display()));
                    notices.into_iter().for_each(|n| app.log.warn(n));
                }
                Err(e) => app.log.error(format!("No se pudo respaldar: {e}")),
            })
        });
        self.saved
    }

    fn restore(&mut self) {
        let Some(src) = rfd::FileDialog::new()
            .set_title("Restaurar: elija el respaldo")
            .add_filter("Obra de NEODAPUS", &[PROJECT_FILE_EXTENSION])
            .pick_file()
        else {
            return;
        };
        let Some(dest) = rfd::FileDialog::new()
            .set_title("Restaurar: dónde guardar la obra restaurada")
            .add_filter("Obra de NEODAPUS", &[PROJECT_FILE_EXTENSION])
            .set_file_name(format!("restaurada.{PROJECT_FILE_EXTENSION}"))
            .save_file()
        else {
            return;
        };
        let store = self.store;
        self.run_task("Restaurando la obra…", crate::tasks::weight([src.as_path()]), move |control| {
            let made = neodapus_app::library::copy_archive(&store, &src, &dest, control);
            Box::new(move |app| match made {
                Ok(notices) => {
                    app.log.success(format!("Respaldo restaurado en {}", dest.display()));
                    notices.into_iter().for_each(|n| app.log.warn(n));
                    app.open_path(dest);
                }
                Err(e) => app.log.error(format!("No se pudo restaurar: {e}")),
            })
        });
    }

    // ------------------------------------------------------------------ despacho

    pub fn dispatch(&mut self, ctx: &egui::Context, action: Action) {
        if action.discards_project() && self.asks_before_leaving(action.clone()) {
            return;
        }
        self.run(ctx, action);
    }

    /// Ejecuta una acción sin preguntar por cambios pendientes.
    fn run(&mut self, ctx: &egui::Context, action: Action) {
        if self.busy() {
            return;
        }
        let needs_session = !matches!(
            action,
            Action::NewProject
                | Action::OpenProjectDialog
                | Action::OpenPath(_)
                | Action::OpenDemo
                | Action::Exit
                | Action::Restore
                | Action::OpenView(_)
                | Action::ToggleProjectMenu
                | Action::GeneralSettings
                | Action::NewLibrary
                | Action::RegisterLibrary
                | Action::LocateLibrary(_)
                | Action::BackupLibrary(_)
                | Action::RestoreZip
                | Action::BrowseProject
                | Action::FocusSearch
                | Action::ToggleExplorer
                | Action::ToggleContext
                | Action::ToggleRibbon
                | Action::ToggleTheme
                | Action::ResetLayout
                | Action::ShowMessages
                | Action::Shortcuts
                | Action::About
        );
        if needs_session && self.session.is_none() {
            self.log.warn("Esa acción requiere una obra abierta.");
            return;
        }
        if self.in_library() && action.is_for_the_sheet() {
            self.log.info("Una biblioteca no tiene hoja de presupuesto.");
            return;
        }
        match action {
            Action::NewProject => {
                let dir = self.prefs.default_dir.clone().unwrap_or_else(default_projects_dir);
                self.dialogs.open_new_project(&dir);
            }
            Action::ToggleProjectMenu => self.dialogs.project_menu = !self.dialogs.project_menu,
            Action::GeneralSettings => self.dialogs.settings = true,
            Action::NewLibrary => self.ask_new_library(),
            Action::RegisterLibrary => {
                if let Some(path) = pick_library("Registrar una biblioteca") {
                    self.register_library(&path);
                }
            }
            Action::BackupLibrary(uid) => {
                if let Some(e) = self.prefs.libraries.get(&uid).cloned() {
                    self.backup_library(&e.path, &e.name);
                }
            }
            Action::RestoreZip => crate::views::library::ask_restore_zip(self),
            Action::LocateLibrary(uid) => {
                if let Some(path) = pick_library("Buscar el archivo de la biblioteca") {
                    self.locate_library(&uid, &path);
                }
            }
            Action::BrowseProject => {
                if let Some(p) = rfd::FileDialog::new()
                    .set_title("Abrir obra")
                    .add_filter("Obra de NEODAPUS", &[PROJECT_FILE_EXTENSION])
                    .pick_file()
                {
                    self.open_path(p);
                }
            }
            Action::OpenProjectDialog => {
                // Sin obras recientes se va directo al explorador de archivos.
                if self.prefs.recent.is_empty() && self.screenshot.is_none() {
                    self.queue.push(Action::BrowseProject);
                } else {
                    self.dialogs.open = Some(crate::dialogs::OpenDialog::default());
                }
            }
            Action::OpenPath(p) => self.open_path(p),
            Action::OpenDemo => {
                let s = Session::from_document(neodapus_app::demo::demo_document(), None);
                self.log.warn("Se abrió la obra de demostración: los datos son ficticios.");
                self.replace_session(s, None);
            }
            Action::Save => {
                self.save(false);
            }
            Action::SaveAs => {
                self.save(true);
            }
            Action::CloseProject => {
                let what = if self.in_library() { "Biblioteca cerrada." } else { "Obra cerrada." };
                self.session = None;
                self.views = ViewStates::default();
                self.close_project_views();
                self.open_view(ViewId::Start);
                self.log.info(what);
            }
            Action::Backup => self.backup(),
            Action::DeleteProjectFile => {
                if let Some(path) = crate::script::pick_file(
                    rfd::FileDialog::new()
                        .set_title("Eliminar obra")
                        .add_filter("Obra de NEODAPUS", &[PROJECT_FILE_EXTENSION]),
                ) && self.can_delete_project_file(&path)
                {
                    self.dialogs.delete_project = Some(path);
                }
            }
            Action::Restore => self.restore(),
            Action::ProjectParams => {
                if let Some(s) = self.session.as_ref() {
                    self.dialogs.open_project_params(s.doc(), s.is_library());
                }
            }
            Action::Exit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Action::Undo => {
                self.undo_with(BTreeMap::new());
            }
            Action::Redo => {
                let r = self.session.as_mut().map(Session::redo);
                match r {
                    Some(Ok((label, effect))) => {
                        self.after_step("Rehacer", &label, &effect);
                    }
                    Some(Err(e)) => self.log.info(e.to_string()),
                    None => {}
                }
            }
            Action::Copy | Action::CopyWithHeaders if self.list_place().is_some() => {
                self.copy_resources(ctx, action == Action::CopyWithHeaders);
            }
            Action::Paste if self.list_place().is_some() => {
                match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                    Ok(text) => self.paste_resources(&text),
                    Err(e) => {
                        self.log.warn(format!("No se pudo leer el portapapeles ({e}). Use Ctrl+V sobre la lista."));
                    }
                }
            }
            Action::PasteResources(text) => self.paste_resources(&text),
            Action::Copy => self.copy_selection(ctx, false),
            Action::CopyWithHeaders => self.copy_selection(ctx, true),
            Action::Paste => match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                Ok(text) => self.paste_text(&text),
                Err(e) => self.log.warn(format!("No se pudo leer el portapapeles ({e}). Use Ctrl+V sobre la hoja.")),
            },
            Action::SelectAll => {
                let rows = crate::views::budget::sheet_rows(self);
                self.views.budget.selection = rows.iter().map(|r| r.id).collect();
            }
            Action::AddResource => match self.active_view() {
                Some(ViewId::Catalog(kind)) => {
                    self.dialogs.resource.form = Some(crate::dialogs::resource::FormDialog::for_new(kind));
                }
                _ => self.dialogs.resource.choose_kind = true,
            },
            Action::EditResource => {
                let id = self.selected_resources().first().copied();
                let doc = self.session.as_ref().expect("verificado").doc();
                match id.and_then(|id| crate::dialogs::resource::FormDialog::for_edit(doc, id)) {
                    Some(d) => self.dialogs.resource.form = Some(d),
                    None => self.log.info("Seleccione un recurso para ver su ficha."),
                }
            }
            Action::EditResourceCell => {
                let id = self.selected_resources().first().copied();
                match (self.list_place(), id) {
                    (Some(place), Some(id)) => {
                        let column = crate::views::catalog::column_to_edit(self, place);
                        crate::views::catalog::start_edit(self, place, id, column);
                    }
                    _ => self.log.info("Seleccione un recurso para modificarlo."),
                }
            }
            Action::RemoveResources => {
                let ids = self.selected_resources();
                if ids.is_empty() {
                    self.log.info("Seleccione recursos para eliminar.");
                } else {
                    let d = crate::dialogs::resource::RemovalDialog { ids, deactivate_used: false };
                    self.dialogs.resource.removal = Some(d);
                }
            }
            Action::ToggleResourceActive => self.toggle_active(),
            Action::ConvertResource => {
                let id = self.selected_resources().first().copied();
                let catalog = &self.session.as_ref().expect("verificado").doc().catalog;
                match id.and_then(|id| catalog.resources.get(id)) {
                    Some(r) => {
                        let kind = neodapus_domain::ResourceKind::ALL.into_iter().find(|k| *k != r.kind);
                        self.dialogs.resource.convert = Some(crate::dialogs::resource::ConvertDialog {
                            id: r.id,
                            kind: kind.expect("hay ocho naturalezas"),
                            subkind: None,
                        });
                    }
                    None => self.log.info("Seleccione un recurso para convertirlo."),
                }
            }
            Action::SelectResource(id) => self.show_resources(&[id]),
            Action::ShowResources(ids) => self.show_resources(&ids),
            Action::SearchResources => {
                let kind = match self.list_place() {
                    Some(ListPlace::Catalog(kind)) => Some(kind),
                    _ => None,
                };
                self.open_search(ctx, kind, crate::dialogs::resource_search::Target::Catalog);
            }
            Action::CompareWithLibrary { selected } => {
                let ids = selected.then(|| self.selected_resources());
                self.open_compare(ctx, Way::Update, ids);
            }
            Action::Homologate => {
                let ids = self.selected_resources();
                self.open_merge(&ids);
            }
            Action::HomologatePossible(ids) => self.open_merge_possible(&ids),
            Action::Purge => self.open_purge(),
            Action::RevertMerge(id) => self.open_revert(id),
            Action::SendToLibrary => {
                let ids = self.selected_resources();
                self.open_compare(ctx, Way::Send, Some(ids));
            }
            Action::InsertGroup | Action::InsertConcept => {
                self.open_view(ViewId::BudgetSheet);
                let s = self.session.as_ref().expect("verificado");
                let active = self.views.budget.active;
                let cmd = if action == Action::InsertGroup {
                    budget_ops::insert_group(&s.doc().budget, active)
                } else {
                    budget_ops::insert_concept(&s.doc().budget, active)
                };
                if let Some(eff) = self.execute(cmd)
                    && let Some(id) = eff.created.first()
                {
                    self.views.budget.editing = Some(crate::state::CellEdit {
                        id: *id,
                        column: crate::state::BudgetColumn::Description.into(),
                        buffer: self
                            .session
                            .as_ref()
                            .and_then(|s| s.doc().budget.get(*id))
                            .map(|n| n.description.clone())
                            .unwrap_or_default(),
                        error: None,
                        request_focus: true,
                        fresh: true,
                    });
                }
            }
            Action::Delete => {
                let s = self.session.as_ref().expect("verificado");
                if let Some(cmd) = budget_ops::delete(&s.doc().budget, &self.views.budget.selection) {
                    let label = cmd.label();
                    if self.execute(cmd).is_some() {
                        self.log.info(format!("{label}. Ctrl+Z para deshacer."));
                    }
                } else {
                    self.log.info("Seleccione renglones para eliminar.");
                }
            }
            Action::MoveUp | Action::MoveDown | Action::Indent | Action::Outdent => {
                let s = self.session.as_ref().expect("verificado");
                let b = &s.doc().budget;
                let Some(id) = self.views.budget.active else {
                    self.log.info("Seleccione un renglón.");
                    return;
                };
                let cmd = match action {
                    Action::MoveUp => budget_ops::shift(b, id, -1),
                    Action::MoveDown => budget_ops::shift(b, id, 1),
                    Action::Indent => budget_ops::indent(b, id),
                    _ => budget_ops::outdent(b, id),
                };
                match cmd {
                    Some(c) => {
                        self.execute(c);
                        self.views.budget.select_only(id);
                        self.views.budget.scroll_to = Some(id);
                    }
                    None => self.log.info("Ese movimiento no es posible para el renglón activo."),
                }
            }
            Action::ExpandAll => self.views.budget.collapsed.clear(),
            Action::CollapseAll => {
                if let Some(s) = self.session.as_ref() {
                    let b = &s.doc().budget;
                    self.views.budget.collapsed =
                        b.preorder().into_iter().filter(|id| b.get(*id).is_some_and(|n| n.is_group())).collect();
                }
            }
            Action::ChangeFamily => {
                let ids = self.selected_resources();
                if ids.is_empty() {
                    self.log.info("Seleccione los recursos que cambian de familia.");
                } else {
                    let (family, subfamily) = crate::dialogs::lists::common_family(self, &ids);
                    self.dialogs.lists.family = Some(crate::dialogs::lists::FamilyDraft { ids, family, subfamily });
                }
            }
            Action::ChangeFieldOfSelection => {
                let ids = self.selected_resources();
                crate::views::catalog_fields::ask_batch(self, ids);
            }
            Action::ImportFieldDefinitions => crate::views::catalog_fields::ask_import(self, ctx),
            Action::FilterResources(column) => match self.list_place() {
                Some(place) => {
                    let q = &self.views.list(place).query;
                    let (mut rows, any) = (q.filters.clone(), q.any);
                    if rows.is_empty() || column.is_some() {
                        let c = column.unwrap_or(neodapus_domain::ResourceColumn::Description);
                        let s = self.session.as_ref().expect("hay una lista abierta");
                        rows.push(crate::dialogs::lists::new_filter(&s.doc().catalog, c));
                    }
                    self.dialogs.lists.filter = Some(crate::dialogs::lists::FilterDraft {
                        of: crate::dialogs::lists::FilterOf::List(place),
                        rows,
                        any,
                        error: None,
                    });
                }
                None => self.log.info("Abra un catálogo para filtrar por columna."),
            },
            Action::GroupResources(by) => {
                if let Some(place) = self.list_place() {
                    let q = &mut self.views.list(place).query;
                    if !q.group.contains(&by) {
                        q.group.push(by);
                    }
                }
            }
            Action::FitResourceColumns(only) => {
                if let Some(place) = self.list_place() {
                    let columns = crate::views::resource_list::fitted(self, ctx, place, only);
                    self.set_resource_columns(place, columns);
                }
            }
            Action::HideResourceColumn(c) => {
                if let (Some(place), Some(s)) = (self.list_place(), self.session.as_ref()) {
                    let mut columns = s.doc().columns_of(place.list());
                    for x in columns.iter_mut().filter(|x| x.column == c) {
                        x.visible = false;
                    }
                    self.set_resource_columns(place, columns);
                }
            }
            Action::ConfigureColumns if self.list_place().is_some() => {
                let place = self.list_place().expect("verificado");
                let columns = self.session.as_ref().expect("verificado").doc().columns_of(place.list());
                self.dialogs.lists.columns = Some(crate::dialogs::lists::ColumnsDraft { place, columns, error: None });
            }
            Action::ConfigureColumns => {
                let sheet = self.session.as_ref().expect("verificado").doc().sheet.clone();
                self.dialogs.sheet.columns = Some(crate::dialogs::sheet::ColumnsDraft { sheet, error: None });
            }
            Action::Cut => self.cut_selection(ctx),
            Action::GroupSelection => {
                if self.views.budget.selection.is_empty() {
                    self.log.info("Seleccione los renglones que desea agrupar.");
                } else {
                    self.dialogs.sheet.group = Some(Default::default());
                }
            }
            Action::MassEdit => self.dialogs.sheet.open_mass(),
            Action::FindReplace => {
                self.open_view(ViewId::BudgetSheet);
                self.dialogs.sheet.open_find();
            }
            Action::Renumber => self.dialogs.sheet.open_renumber(),
            Action::FilterColumn(col) => {
                let column =
                    col.unwrap_or(neodapus_domain::ColumnKey::Builtin(crate::state::BudgetColumn::Description));
                self.dialogs.sheet.filter = Some(crate::dialogs::sheet::FilterDraft {
                    column,
                    op: neodapus_app::filters::FilterOp::Contains,
                    value: String::new(),
                    error: None,
                });
            }
            Action::ClearColumnFilters => {
                self.views.budget.column_filters.clear();
                self.log.info("Filtros por columna quitados.");
            }
            Action::BreakdownTab => match self.views.budget.active {
                Some(id) => self.open_view(ViewId::ConceptBreakdown(id)),
                None => self.log.info("Seleccione un concepto para desglosarlo."),
            },
            Action::PasteWizard => match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                Ok(text) => self.open_paste_wizard(text),
                Err(e) => self.log.warn(format!("No se pudo leer el portapapeles ({e}).")),
            },
            Action::InsertGroupChild => {
                self.open_view(ViewId::BudgetSheet);
                let s = self.session.as_ref().expect("verificado");
                let cmd = budget_ops::insert_group_child(&s.doc().budget, self.views.budget.active);
                if let Some(eff) = self.execute(cmd)
                    && let Some(id) = eff.created.first().copied()
                {
                    self.views.budget.select_only(id);
                    crate::views::budget::start_edit(self, id, crate::state::BudgetColumn::Description);
                }
            }
            Action::ShowLevel(n) => {
                let s = self.session.as_ref().expect("verificado");
                self.views.budget.collapsed = budget_ops::collapsed_for_level(&s.doc().budget, n);
                self.views.budget.groups_only = false;
                self.log.info(format!("Agrupadores visibles hasta el nivel {n}."));
            }
            Action::GroupsSummary => {
                self.views.budget.groups_only = !self.views.budget.groups_only;
                if self.views.budget.groups_only {
                    self.views.budget.collapsed.clear();
                }
            }
            Action::ToggleWrapRows => self.prefs.wrap_rows = !self.prefs.wrap_rows,
            Action::ExplosionOptions => self.dialogs.explosion = true,
            Action::ToggleUsagePanel => {
                (self.views.usage_panel, self.views.documents_panel) = (!self.views.usage_panel, false);
            }
            Action::ToggleDocumentsPanel => {
                (self.views.documents_panel, self.views.usage_panel) = (!self.views.documents_panel, false);
            }
            Action::Documents(owner, ask) => {
                let own = || self.selected_resources().first().copied().map(neodapus_domain::AttachmentOwner::Resource);
                match owner.or_else(own) {
                    Some(owner) => crate::views::documents::run(self, owner, ask),
                    None => self.log.info("Seleccione un recurso para ver o agregar sus documentos."),
                }
            }
            Action::ShowBreakdown => {
                self.prefs.show_context = true;
                self.prefs.context_tab = ContextTab::Breakdown;
            }
            Action::EditActive => {
                self.open_view(ViewId::BudgetSheet);
                match self.views.budget.active {
                    Some(id) => crate::views::budget::start_edit(self, id, crate::state::BudgetColumn::Description),
                    None => self.log.info("Seleccione un renglón para modificarlo."),
                }
            }
            Action::FocusFilter => {
                self.open_view(ViewId::BudgetSheet);
                self.views.budget.focus_filter = true;
            }
            Action::Recalculate => {
                let s = self.session.as_ref().expect("verificado");
                let t = s.totals();
                let issues = s.issues().len();
                self.log.info(format!(
                    "Recalculado: {} concepto(s), costo directo {}. {} observación(es) de validación.",
                    t.concept_count,
                    t.direct_cost.format(2, s.doc().info.rounding.strategy),
                    issues
                ));
            }
            Action::ShowValidation => {
                self.prefs.show_context = true;
                self.prefs.context_tab = ContextTab::Validation;
            }
            // El panel toma la del renglón activo cuando no hay otra.
            Action::LeaveNote => self.views.notes = None,
            Action::EditFormula(target) => {
                let same = target.is_some() && target == self.views.cost_formulas.editing;
                if !same && !self.asks_before_replacing(DraftScope::Formula, Action::EditFormula(target)) {
                    let st = &mut self.views.cost_formulas;
                    match (target, self.session.as_ref()) {
                        (Some((kind, part)), Some(s)) => {
                            crate::views::cost_formulas::edit(st, s.doc(), kind, part);
                        }
                        _ => st.editing = None,
                    }
                }
            }
            Action::SelectNode(id) => {
                self.open_view(ViewId::BudgetSheet);
                if let Some(s) = self.session.as_ref() {
                    let b = &s.doc().budget;
                    let mut cur = b.get(id).and_then(|n| n.parent);
                    while let Some(p) = cur {
                        self.views.budget.collapsed.remove(&p);
                        cur = b.get(p).and_then(|n| n.parent);
                    }
                }
                self.views.budget.filter.clear();
                self.views.budget.select_only(id);
                self.views.budget.scroll_to = Some(id);
            }
            Action::Purchasing(ask) => crate::views::purchasing::run(self, ask),
            Action::OpenView(v) => self.open_view(v),
            Action::FocusSearch => self.focus_search = true,
            Action::ToggleExplorer => self.prefs.show_explorer = !self.prefs.show_explorer,
            Action::ToggleContext => self.prefs.show_context = !self.prefs.show_context,
            Action::ToggleRibbon => self.prefs.ribbon_collapsed = !self.prefs.ribbon_collapsed,
            Action::ToggleTheme => {
                self.prefs.theme = self.prefs.theme.toggled();
                self.palette = Palette::for_mode(self.prefs.theme);
                theme::apply(ctx, self.prefs.theme);
            }
            Action::ResetLayout => {
                let theme = self.prefs.theme;
                let recent = std::mem::take(&mut self.prefs.recent);
                let projects = std::mem::take(&mut self.prefs.projects);
                let libraries = std::mem::take(&mut self.prefs.libraries);
                self.prefs = Prefs { theme, recent, projects, libraries, ..Prefs::default() };
                let mut dock = default_dock();
                if self.session.is_some() {
                    let home = if self.in_library() { ViewId::AllResources } else { ViewId::BudgetSheet };
                    dock = DockState::new(vec![home]);
                }
                self.dock = Some(dock);
                self.log.info("Distribución de la ventana restablecida.");
            }
            Action::ShowMessages => {
                self.prefs.show_context = true;
                self.prefs.context_tab = ContextTab::Messages;
            }
            Action::Shortcuts => self.dialogs.shortcuts = !self.dialogs.shortcuts,
            Action::About => self.dialogs.about = true,
        }
    }

    /// Desactiva la selección, o la reactiva si toda está inactiva.
    fn set_resource_columns(&mut self, place: ListPlace, columns: Vec<neodapus_domain::ResourceColumnSpec>) {
        let list = place.list();
        if self.session.as_ref().is_some_and(|s| s.doc().columns_of(list) != columns) {
            self.execute(Command::SetResourceColumns { list, columns });
        }
    }

    fn toggle_active(&mut self) {
        let ids = self.selected_resources();
        let Some(s) = self.session.as_ref() else { return };
        let catalog = &s.doc().catalog;
        let any_active = ids
            .iter()
            .filter_map(|id| catalog.resources.get(*id))
            .any(|r| r.status == neodapus_domain::ResourceStatus::Active);
        match neodapus_app::resources::set_active(catalog, &ids, !any_active, chrono::Utc::now()) {
            Some(cmd) => {
                let label = cmd.label();
                if self.execute(cmd).is_some() {
                    self.log.success(format!("{label}. Ctrl+Z para deshacer."));
                }
            }
            None => self.log.info("Seleccione recursos activos o inactivos para cambiar su estado."),
        }
    }

    pub fn copy_selection(&mut self, ctx: &egui::Context, with_header: bool) {
        let Some(s) = self.session.as_ref() else { return };
        let b = &s.doc().budget;
        // Un agrupador seleccionado se copia con todo su contenido, aunque esté contraído.
        let sel = &self.views.budget.selection;
        let ids = clipboard::expand_selection(b, |id| sel.contains(&id));
        if ids.is_empty() {
            self.log.info("Seleccione renglones para copiar.");
            return;
        }
        let totals = s.totals();
        let text = clipboard::to_tsv(b, &ids, |id| totals.amount(id), with_header);
        ctx.copy_text(text);
        let extra = if with_header { " con encabezados" } else { "" };
        self.log.info(format!("{} renglón(es) copiados{extra} como texto tabulado (compatible con Excel).", ids.len()));
    }

    /// Copia los recursos seleccionados y a la vista, con las columnas de la lista (manual,
    /// pág. 60). En «Todos» siempre va la naturaleza: sin ella no se podrían pegar.
    fn copy_resources(&mut self, ctx: &egui::Context, with_header: bool) {
        use neodapus_app::resource_paste::Copied;
        use neodapus_domain::{ResourceColumn, ResourceList};
        let Some(place) = self.list_place() else { return };
        let chosen: BTreeSet<ResourceId> = self.selected_resources().into_iter().collect();
        if chosen.is_empty() {
            self.log.info("Seleccione recursos para copiar.");
            return;
        }
        let Some(s) = self.session.as_ref() else { return };
        let doc = s.doc();
        let status = self.views.lists.get(&place).map_or(StatusFilter::All, |st| st.query.status);
        let mut columns = crate::views::catalog::visible_columns(doc, place, status);
        if place.list() == ResourceList::All && !columns.contains(&ResourceColumn::Kind) {
            columns.push(ResourceColumn::Kind);
        }
        let Some(st) = self.views.lists.get_mut(&place) else { return };
        let view = st.view(s, place.list());
        let ids: Vec<ResourceId> = view.ids.iter().copied().filter(|id| chosen.contains(id)).collect();
        let text = neodapus_app::resource_paste::to_tsv(&doc.catalog, s.costs(), &columns, &ids, with_header);
        // Al pegar exactamente esto se sabe qué era cada columna y en qué moneda, aunque no
        // lleve encabezados y aunque sea en otra obra.
        let currencies = doc.catalog.currencies.clone();
        let fields = doc.catalog.fields.all().to_vec();
        let copied = Copied { text: text.clone(), columns, currencies, fields, with_header };
        self.copied = Some(copied);
        ctx.copy_text(text);
        let what = if ids.len() == 1 { "1 recurso copiado".into() } else { format!("{} recursos copiados", ids.len()) };
        let extra = if with_header { " con encabezados" } else { "" };
        self.log.info(format!("{what}{extra}. Se puede pegar en Excel."));
    }

    /// Abre la vista previa del pegado de recursos.
    pub fn paste_resources(&mut self, text: &str) {
        let Some(place) = self.list_place() else { return };
        let Some(s) = self.session.as_ref() else { return };
        let columns = crate::views::catalog::visible_columns(s.doc(), place, StatusFilter::All);
        let st = self.views.lists.entry(place).or_insert_with(|| ResourceListState::new(place.list()));
        let view = st.view(s, place.list());
        let targets = neodapus_app::resource_paste::targets(&view.ids, &st.selection);
        let to = neodapus_app::resource_paste::Place {
            visible: &columns,
            clicked: st.column,
            targets,
            copied: self.copied.as_ref(),
        };
        match neodapus_app::resource_paste::Setup::new(&s.doc().catalog, place.list(), text, to) {
            Some(setup) => self.dialogs.paste = Some(crate::dialogs::resource_paste::PasteDraft::new(place, setup)),
            None => self.log.info("El portapapeles no trae renglones."),
        }
    }

    /// Corta la selección: la copia al portapapeles y la marca para moverla
    /// al pegar dentro de la hoja.
    pub fn cut_selection(&mut self, ctx: &egui::Context) {
        let Some(s) = self.session.as_ref() else { return };
        let ids = budget_ops::top_level(&s.doc().budget, &self.views.budget.selection);
        if ids.is_empty() {
            self.log.info("Seleccione renglones para cortar.");
            return;
        }
        let b = &s.doc().budget;
        let sel = &self.views.budget.selection;
        let all = clipboard::expand_selection(b, |id| sel.contains(&id));
        let totals = s.totals();
        let text = clipboard::to_tsv(b, &all, |id| totals.amount(id), false);
        ctx.copy_text(text.clone());
        self.views.budget.cut = Some((ids.iter().copied().collect(), text));
        self.log.info(format!("{} renglón(es) cortados: seleccione el destino y pegue (Ctrl+V).", ids.len()));
    }

    /// Abre el asistente de columnas con el texto dado.
    pub fn open_paste_wizard(&mut self, text: String) {
        let Some(s) = self.session.as_ref() else { return };
        if text.trim().is_empty() {
            self.log.info("El portapapeles está vacío.");
            return;
        }
        let mapping = clipboard::guess_mapping(&text, &s.doc().sheet);
        self.dialogs.sheet.paste = Some(crate::dialogs::sheet::PasteWizard { text, mapping });
    }

    pub fn paste_text(&mut self, text: &str) {
        // Pegar lo que se cortó en esta hoja: se mueve en lugar de duplicarse.
        if let Some((ids, cut_text)) = self.views.budget.cut.clone()
            && cut_text.trim() == text.trim()
        {
            let Some(s) = self.session.as_ref() else { return };
            let b = &s.doc().budget;
            let target = match self.views.budget.active.and_then(|a| b.get(a)) {
                Some(n) if n.is_group() && !ids.contains(&n.id) => neodapus_app::edit_ops::DropTarget::Inside(n.id),
                Some(n) => neodapus_app::edit_ops::DropTarget::After(n.id),
                None => neodapus_app::edit_ops::DropTarget::End,
            };
            match neodapus_app::edit_ops::move_nodes(b, &ids, target) {
                Ok(Some(cmd)) => {
                    if self.execute(cmd).is_some() {
                        self.views.budget.selection = ids;
                        self.views.budget.cut = None;
                        self.log.success("Renglones movidos. Ctrl+Z para deshacer.");
                    }
                }
                Ok(None) => self.views.budget.cut = None,
                Err(e) => self.log.warn(format!("No se pueden pegar ahí: {e}")),
            }
            return;
        }
        // Texto con columnas que no se reconocen: se abre el asistente.
        if !clipboard::is_native_format(text) {
            self.open_paste_wizard(text.to_string());
            return;
        }
        self.paste_parsed(clipboard::parse_tsv(text));
    }

    /// Inserta renglones ya interpretados (pegado directo o del asistente).
    pub fn paste_parsed(&mut self, parsed: clipboard::ParsedPaste) {
        for (line, why) in &parsed.rejected {
            self.log.warn(format!("Pegar: renglón {line} ignorado ({why})."));
        }
        for (line, what) in &parsed.notes {
            self.log.info(format!("Pegar: renglón {line}, {what} para conservar una estructura válida."));
        }
        let Some(s) = self.session.as_ref() else { return };
        match budget_ops::paste(&s.doc().budget, self.views.budget.active, parsed.nodes) {
            Some(cmd) => {
                let label = cmd.label();
                if let Some(eff) = self.execute(cmd) {
                    self.views.budget.selection = eff.created.iter().copied().collect();
                    self.log.success(label);
                }
            }
            None => self.log.info("El portapapeles no contiene renglones reconocibles ([Nivel,] Clave, Descripción, Unidad, Cantidad, P. unitario)."),
        }
    }

    pub fn create_project(&mut self, req: crate::dialogs::NewProjectRequest) {
        if self.busy() {
            return;
        }
        let name = req.info.name.clone();
        if let Some(dir) = req.path.parent()
            && let Err(e) = std::fs::create_dir_all(dir)
        {
            self.log.error(format!("No se pudo crear la carpeta {}: {e}", dir.display()));
            return;
        }
        let mut session = Session::new_project(req.info);
        match session.save_as(&self.store, &req.path) {
            Ok(_) => {
                self.replace_session(session, Some(&req.path));
                self.log.success(format!("Obra nueva «{name}» guardada en {}.", req.path.display()));
                if req.show_params {
                    self.dispatch_later(Action::ProjectParams);
                }
            }
            Err(e) => self.log.error(format!("No se pudo crear la obra en {}: {e}", req.path.display())),
        }
    }

    fn dispatch_later(&mut self, action: Action) {
        self.queue.push(action);
    }

    fn window_title(&self) -> String {
        match &self.session {
            Some(s) => {
                let file = s
                    .path()
                    .and_then(|p| p.file_name())
                    .map(|f| f.to_string_lossy().to_string())
                    .unwrap_or_else(|| "sin guardar".into());
                let what = if s.is_library() { "Biblioteca " } else { "" };
                format!("{}{what}{} · {file} — {APP_DISPLAY_NAME}", if s.is_dirty() { "* " } else { "" }, s.title())
            }
            None => format!("{APP_DISPLAY_NAME} {DEVELOPMENT_STAGE}"),
        }
    }

    // ------------------------------------------------------------------ atajos

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, KeyboardShortcut as K, Modifiers as M};
        // Con una ficha o su diálogo abiertos, las teclas son suyas.
        if self.task.is_some()
            || self.dialogs.covers_lists()
            || crate::views::families::is_open(self)
            || self.views.purchasing.is_open()
            || self.dialogs.currency.is_some()
            || self.dialogs.drafts.is_some()
        {
            return;
        }
        let text_focus = ctx.memory(|m| m.focused().is_some()) && ctx.egui_wants_keyboard_input();
        let fire = |s: K, a: Action, q: &mut Vec<Action>| {
            if ctx.input_mut(|i| i.consume_shortcut(&s)) {
                q.push(a);
            }
        };
        // Esc cierra la lista de atajos antes de que otra cosa lo use.
        if self.dialogs.shortcuts && ctx.input_mut(|i| i.consume_key(M::NONE, Key::Escape)) {
            self.dialogs.shortcuts = false;
        }
        let mut q = Vec::new();
        fire(K::new(M::COMMAND, Key::N), Action::NewProject, &mut q);
        fire(K::new(M::COMMAND, Key::O), Action::OpenProjectDialog, &mut q);
        fire(K::new(M::COMMAND | M::SHIFT, Key::S), Action::SaveAs, &mut q);
        fire(K::new(M::COMMAND, Key::S), Action::Save, &mut q);
        // Antes que Ctrl+F, que también acepta Mayús.
        if self.list_place().is_some() {
            fire(K::new(M::COMMAND | M::SHIFT, Key::F), Action::ChangeFamily, &mut q);
        }
        fire(K::new(M::COMMAND, Key::F), Action::FocusSearch, &mut q);
        // F5 depende del lugar (§6.4): en un catálogo abre el buscador de recursos, y no
        // interrumpe lo que se escribe ni un diálogo abierto.
        match self.list_place() {
            Some(ListPlace::Catalog(_) | ListPlace::All) => {
                if !text_focus && ctx.memory(|m| m.top_modal_layer().is_none()) && !egui::Popup::is_any_open(ctx) {
                    fire(K::new(M::NONE, Key::F5), Action::SearchResources, &mut q);
                }
            }
            _ => fire(K::new(M::NONE, Key::F5), Action::FocusSearch, &mut q),
        }
        fire(K::new(M::NONE, Key::F7), Action::ToggleExplorer, &mut q);
        fire(K::new(M::NONE, Key::F8), Action::ToggleContext, &mut q);
        fire(K::new(M::COMMAND, Key::F1), Action::ToggleRibbon, &mut q);
        fire(K::new(M::NONE, Key::F1), Action::Shortcuts, &mut q);
        fire(K::new(M::COMMAND, Key::P), Action::ProjectParams, &mut q);
        if !text_focus && self.session.is_some() {
            fire(K::new(M::COMMAND | M::SHIFT, Key::Z), Action::Redo, &mut q);
            fire(K::new(M::COMMAND, Key::Z), Action::Undo, &mut q);
            fire(K::new(M::COMMAND, Key::Y), Action::Redo, &mut q);
            if self.list_place().is_some() {
                fire(K::new(M::COMMAND | M::SHIFT, Key::D), Action::ToggleResourceActive, &mut q);
                let add = Action::Documents(None, crate::views::documents::Ask::Add);
                fire(K::new(M::COMMAND | M::SHIFT, Key::J), add, &mut q);
                fire(K::new(M::SHIFT, Key::F2), Action::EditResource, &mut q);
                fire(K::new(M::NONE, Key::F2), Action::EditResourceCell, &mut q);
                fire(K::new(M::NONE, Key::Insert), Action::AddResource, &mut q);
                fire(K::new(M::NONE, Key::Delete), Action::RemoveResources, &mut q);
            }
            for (m, k, ask) in crate::views::purchasing::shortcuts(self.active_view()) {
                fire(K::new(m, k), Action::Purchasing(ask), &mut q);
            }
            if self.active_view_is_budget() {
                fire(K::new(M::COMMAND | M::SHIFT, Key::Insert), Action::InsertGroup, &mut q);
                fire(K::new(M::COMMAND | M::SHIFT, Key::A), Action::InsertGroup, &mut q);
                fire(K::new(M::COMMAND | M::SHIFT, Key::G), Action::InsertGroupChild, &mut q);
                if !ctx.input(|i| i.modifiers.command) {
                    fire(K::new(M::SHIFT, Key::F2), Action::ShowBreakdown, &mut q);
                }
                fire(K::new(M::NONE, Key::F4), Action::OpenView(ViewId::BudgetAnalysis), &mut q);
                fire(K::new(M::NONE, Key::F9), Action::Recalculate, &mut q);
                fire(K::new(M::NONE, Key::Insert), Action::InsertConcept, &mut q);
                fire(K::new(M::COMMAND, Key::G), Action::InsertGroup, &mut q);
                fire(K::new(M::COMMAND, Key::Enter), Action::InsertConcept, &mut q);
                fire(K::new(M::NONE, Key::Delete), Action::Delete, &mut q);
                fire(K::new(M::ALT, Key::ArrowUp), Action::MoveUp, &mut q);
                fire(K::new(M::ALT, Key::ArrowDown), Action::MoveDown, &mut q);
                fire(K::new(M::ALT, Key::ArrowRight), Action::Indent, &mut q);
                fire(K::new(M::ALT, Key::ArrowLeft), Action::Outdent, &mut q);
                fire(K::new(M::COMMAND, Key::A), Action::SelectAll, &mut q);
                fire(K::new(M::COMMAND, Key::H), Action::FindReplace, &mut q);
                fire(K::new(M::COMMAND | M::SHIFT, Key::J), Action::GroupSelection, &mut q);
                fire(K::new(M::COMMAND | M::SHIFT, Key::F2), Action::BreakdownTab, &mut q);
            }
        }
        self.queue.extend(q);
    }

    fn active_view_is_budget(&mut self) -> bool {
        matches!(self.active_view(), Some(ViewId::BudgetSheet))
    }
}

impl eframe::App for NeoApp {
    /// La prueba de uso entrega aquí sus teclas, como si las escribiera una
    /// persona: pasan por la misma entrada de egui que el teclado real.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        use crate::script::Injected;
        loop {
            match self.injected.front() {
                Some(&Injected::Call(f)) => {
                    self.injected.pop_front();
                    f(self, ctx);
                }
                Some(&Injected::Until(done, left)) => {
                    self.injected.pop_front();
                    if done(self) {
                        continue;
                    }
                    if left == 0 {
                        tracing::warn!("prueba: lo que se esperaba no terminó");
                        continue;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    self.injected.push_front(Injected::Until(done, left - 1));
                    raw_input.focused = true;
                    ctx.request_repaint();
                    return;
                }
                _ => break,
            }
        }
        if crate::script::feed(&mut self.injected, ctx, raw_input) {
            raw_input.focused = true;
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        crate::script::clear_marks(&ctx);
        self.palette = Palette::for_mode(self.prefs.theme);

        // Cierre de ventana con cambios pendientes.
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            let form = self.dialogs.resource.form.as_mut().is_some_and(|f| f.ask_before_losing())
                | self.views.purchasing.ask_before_losing();
            if self.task.is_some() {
                // Una tarea en curso se espera o se cancela; no se corta.
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            } else if form {
                // La ficha hace su propia pregunta; al contestarla se puede cerrar.
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            } else if self.asks_before_leaving(Action::Exit) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
        }

        self.poll_task(&ctx);
        crate::tasks::hold_input(self, &ctx);
        self.books.poll();
        self.poll_duplicates(&ctx);
        self.propose_new(&ctx);
        self.views.list_area = None;
        self.focused_view = self.active_view();
        self.handle_shortcuts(&ctx);
        if let Some(mut script) = self.screenshot.take() {
            script.tick(self, &ctx);
            self.screenshot = Some(script);
        }
        if let Some(mut m) = self.measure.take() {
            m.tick(self, &ctx);
            self.measure = Some(m);
        }
        if let Some(mut m) = self.measure_fields.take() {
            m.tick(self, &ctx);
            self.measure_fields = Some(m);
        }
        if let Some(mut m) = self.measure_search.take() {
            m.tick(self, &ctx);
            self.measure_search = Some(m);
        }
        if let Some(mut m) = self.measure_documents.take() {
            m.tick(self, &ctx);
            self.measure_documents = Some(m);
        }

        crate::shell::topbar::show(self, ui);
        crate::shell::ribbon::show(self, ui);
        crate::shell::statusbar::show(self, ui);
        crate::shell::sidetabs::show(self, ui);
        if self.prefs.show_explorer {
            crate::shell::explorer::show(self, ui);
        }
        if self.prefs.show_context && self.session.is_some() {
            crate::shell::context::show(self, ui);
        }
        crate::shell::workspace::show(self, ui);
        crate::dialogs::show(self, &ctx);

        // Despacho diferido: los controles solo encolan.
        let queued: Vec<Action> = std::mem::take(&mut self.queue);
        for a in queued {
            self.dispatch(&ctx, a);
        }
        if let Some(id) = self.views.budget.preview_menu {
            crate::views::budget::preview_context_menu(self, &ctx, id, egui::pos2(560.0, 250.0));
        }
        if let Some(req) = self.dialogs.take_new_project() {
            self.create_project(req);
        }
        self.library_answers();
        match self.dialogs.take_open() {
            Some(crate::dialogs::OpenRequest::Path(p)) => self.dispatch(&ctx, Action::OpenPath(p)),
            Some(crate::dialogs::OpenRequest::Browse) => self.dispatch(&ctx, Action::BrowseProject),
            None => {}
        }
        // Datos, monedas y lo importado en una sola acción (un solo Ctrl+Z).
        if let Some(cmd) = self.dialogs.take_project_params()
            && self.execute(cmd).is_some()
        {
            let what = if self.in_library() { "la biblioteca" } else { "la obra" };
            self.log.success(format!("Datos de {what} actualizados."));
        }
        if let Some(answer) = self.dialogs.take_drafts_answer() {
            self.drafts_answered(&ctx, answer);
        }
        if let Some(answer) = self.dialogs.take_confirm() {
            let pending = self.confirm_discard.take();
            if let Some(action) = pending {
                match answer {
                    crate::dialogs::ConfirmAnswer::Save => {
                        if self.save(false) {
                            self.confirm_then(&ctx, action);
                        } else if self.task.is_some() {
                            self.after_save = Some(action);
                        }
                    }
                    crate::dialogs::ConfirmAnswer::Discard => self.confirm_then(&ctx, action),
                    crate::dialogs::ConfirmAnswer::Cancel => {}
                }
            }
            self.drafts_discarded = false;
        }
        crate::views::documents::leave(self);
        // Al final: una tarea que empezó en este cuadro ya tapa lo demás para el siguiente.
        crate::tasks::show(self, &ctx);

        let title = self.window_title();
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.screenshot.is_some()
            || self.measure.is_some()
            || self.measure_documents.is_some()
            || self.measure_fields.is_some()
            || self.measure_search.is_some()
        {
            return; // la corrida de capturas no altera las preferencias del usuario
        }
        eframe::set_value(storage, PREFS_KEY, &self.prefs);
        if let Some(d) = &self.dock {
            eframe::set_value(storage, DOCK_KEY, d);
        }
    }
}

impl NeoApp {
    /// Ejecuta la acción que se había detenido para confirmar.
    pub(crate) fn confirm_then(&mut self, ctx: &egui::Context, action: Action) {
        if action == Action::Exit {
            self.allow_close = true;
        }
        self.run(ctx, action);
    }
}
