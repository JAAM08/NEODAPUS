//! Sesión de trabajo: una obra o una biblioteca abierta, con su historial, sus totales y sus
//! validaciones.
//!
//! La biblioteca usa la misma sesión para tener los mismos catálogos y el mismo deshacer
//! (D‑150). Su documento lleva el catálogo y nada más: ni hoja, ni versiones, ni ligas.

use std::collections::BTreeMap;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use neodapus_calc::{BudgetTotals, CostTable, CustomValues, costing};
use neodapus_domain::{Attachment, Catalog, LibraryInfo, ProjectInfo, ResourceId, StoredContent};

use crate::command::{Command, Effect};
use crate::document::{LibraryDocument, ProjectDocument};
use crate::error::AppError;
use crate::history::History;
use crate::messages::MessageLog;
use crate::ports::{LibraryStore, OpenedLibrary, Opening, ProjectStore, SaveReport, SavedBase};
use crate::task::Control;
use crate::usage::{NoUsage, UsageSource};
use crate::validation::{Issue, validate};

/// Obra abierta.
#[derive(Debug)]
pub struct Session {
    doc: ProjectDocument,
    history: History,
    path: Option<PathBuf>,
    totals: BudgetTotals,
    custom: CustomValues,
    /// Costo base y final de cada recurso con la configuración vigente (RN‑16).
    costs: CostTable,
    issues: Vec<Issue>,
    /// Estado del archivo en el último guardado o lectura (para guardar solo cambios).
    base: Option<Arc<SavedBase>>,
    last_save: Option<SaveReport>,
    save_notices: Vec<String>,
    /// Avisos de la apertura (actualización de una obra anterior, correcciones
    /// del historial). Se muestran con las validaciones durante la sesión.
    notices: Vec<String>,
    /// La apertura agregó algo que todavía no está en el archivo: una corrección del
    /// historial (RN‑19) o la moneda que faltaba (D-072).
    corrected: bool,
    /// Cambia cada vez que cambia la obra y no se repite entre sesiones: con esto la
    /// interfaz sabe si lo que calculó sigue vigente.
    revision: u64,
    /// Dónde se usa cada recurso. En M1.2 no hay usos reales (§9.4).
    usage: Arc<dyn UsageSource>,
    /// Lo que se leyó o guardó por última vez, si lo abierto es una biblioteca.
    library: Option<Arc<OpenedLibrary>>,
}

impl Session {
    /// Obra nueva sin archivo todavía.
    pub fn new_project(info: ProjectInfo) -> Self {
        Self::from_document(ProjectDocument::new(info), None)
    }

    pub fn from_document(doc: ProjectDocument, path: Option<PathBuf>) -> Self {
        let mut s = Self {
            doc,
            history: History::new(),
            path,
            totals: BudgetTotals::default(),
            custom: CustomValues::default(),
            costs: CostTable::default(),
            issues: Vec::new(),
            base: None,
            last_save: None,
            save_notices: Vec::new(),
            notices: Vec::new(),
            corrected: false,
            revision: 0,
            usage: Arc::new(NoUsage),
            library: None,
        };
        s.refresh();
        s
    }

    /// Abre una obra desde un archivo. Si es de una versión anterior y no dice su
    /// moneda, falla con [`AppError::NeedsCurrency`]: se pregunta y se abre con
    /// [`Self::open_with_currency`].
    pub fn open(store: &dyn ProjectStore, path: &Path) -> Result<Self, AppError> {
        Self::open_impl(store, path, None)
    }

    /// Abre una obra que no dice su moneda con la que eligió el usuario. El archivo
    /// no cambia hasta guardar, y la obra queda con cambios pendientes.
    pub fn open_with_currency(store: &dyn ProjectStore, path: &Path, code: &str) -> Result<Self, AppError> {
        Self::open_impl(store, path, Some(&neodapus_domain::initial_currency_code(code)?))
    }

    fn open_impl(store: &dyn ProjectStore, path: &Path, currency: Option<&str>) -> Result<Self, AppError> {
        let crate::ports::Opened { mut doc, mut notices, token } = match store.open(path, currency)? {
            Opening::Ready(o) => *o,
            Opening::NeedsCurrency(m) => return Err(AppError::NeedsCurrency(m)),
        };
        // La base es lo que hay en el archivo, sin las correcciones de abajo. Se
        // conserva aunque el archivo no tenga marca: con ella se sabe si otra
        // sesión lo cambió.
        let base = Some(Arc::new(SavedBase { doc: doc.clone(), token: token.unwrap_or_default() }));
        let fixed = reconcile(&mut doc, &mut notices);
        let mut s = Self::from_document(doc, Some(path.to_path_buf()));
        s.base = base;
        s.corrected = fixed || currency.is_some();
        s.notices = notices;
        s.refresh();
        Ok(s)
    }

    /// Abre una biblioteca para editarla.
    pub fn open_library(store: &dyn LibraryStore, path: &Path) -> Result<Self, AppError> {
        Ok(Self::from_library(store.open(path)?, path))
    }

    /// Crea una biblioteca vacía en un archivo nuevo y la abre.
    pub fn create_library(store: &dyn LibraryStore, path: &Path, doc: &LibraryDocument) -> Result<Self, AppError> {
        if doc.info.name.trim().is_empty() {
            return Err(AppError::Invalid(NAMELESS.into()));
        }
        Ok(Self::from_library(create_file(store, path, doc)?, path))
    }

    fn from_library(opened: OpenedLibrary, path: &Path) -> Self {
        let mut doc = container(&opened.doc);
        let mut notices = opened.notices.clone();
        let fixed = reconcile(&mut doc, &mut notices);
        let mut s = Self::from_document(doc, Some(path.to_path_buf()));
        s.library = Some(Arc::new(opened));
        s.corrected = fixed;
        s.notices = notices;
        s.refresh();
        s
    }

    /// Guarda en el archivo actual, escribiendo solo lo que cambió desde el
    /// último guardado (si el almacén lo permite).
    pub fn save(&mut self, store: &dyn ProjectStore) -> Result<PathBuf, AppError> {
        self.project_only()?;
        let done = self.save_job(None)?.run_project(store, &Control::new())?;
        Ok(self.finish_save(done))
    }

    /// Guarda en un archivo nuevo (completo) y lo adopta como archivo de la obra.
    pub fn save_as(&mut self, store: &dyn ProjectStore, path: &Path) -> Result<(), AppError> {
        self.project_only()?;
        let done = self.save_job(Some(path))?.run_project(store, &Control::new())?;
        self.finish_save(done);
        Ok(())
    }

    /// Prepara un guardado que puede ir en otro hilo, con avance y cancelación: en su archivo,
    /// o en `path` si se da. Guarda lo que hay ahora: lo que cambie mientras corre queda
    /// pendiente ([`Self::finish_save`]).
    pub fn save_job(&self, path: Option<&Path>) -> Result<SaveJob, AppError> {
        let own = self.path.as_deref();
        let target = path.or(own).ok_or(AppError::NoFilePath)?.to_path_buf();
        let same = path.is_none_or(|p| own.is_some_and(|own| crate::libraries::same_file(own, p)));
        if self.library.is_some() && path.is_some() && target.exists() {
            return Err(already_there(&target));
        }
        // «Guardar como» en la ruta de una obra que ya no está ahí: se eligió escribirla completa.
        let same = same && (self.library.is_some() || path.is_none() || target.exists());
        Ok(SaveJob {
            path: target,
            own: self.path.clone(),
            same,
            base: self.base.clone(),
            library: self.library.clone().map(|l| (l, self.library_document())),
            doc: self.doc.clone(),
            revision: self.revision,
        })
    }

    /// Adopta el resultado de un guardado que terminó. Devuelve dónde quedó. Solo da por
    /// guardado lo que se escribió: si la obra cambió desde entonces, sigue con cambios.
    pub fn finish_save(&mut self, done: SaveDone) -> PathBuf {
        self.path = Some(done.path.clone());
        self.save_notices = done.notices;
        if self.revision == done.revision {
            self.doc.catalog.mark_saved();
            self.history.mark_saved();
        } else {
            let written = match &done.kind {
                DoneKind::Project(_, doc) => &doc.catalog,
                DoneKind::Library(saved) => &saved.doc.catalog,
            };
            self.doc.catalog.mark_saved_as(written);
            self.history.mark_pending();
        }
        match done.kind {
            DoneKind::Project(report, doc) => {
                self.base =
                    (!report.token.is_empty()).then(|| Arc::new(SavedBase { doc: *doc, token: report.token.clone() }));
                self.last_save = Some(report);
            }
            DoneKind::Library(saved) => self.library = Some(saved),
        }
        self.corrected = false;
        done.path
    }

    /// Lo que conviene decir del último guardado.
    pub fn save_notices(&self) -> &[String] {
        &self.save_notices
    }

    /// Una biblioteca nunca se escribe como obra.
    fn project_only(&self) -> Result<(), AppError> {
        match self.library {
            Some(_) => Err(AppError::Invalid("lo abierto es una biblioteca, no una obra".into())),
            None => Ok(()),
        }
    }

    /// Guarda la biblioteca en su archivo. Si otra sesión la cambió, no escribe nada.
    pub fn save_library(&mut self, store: &dyn LibraryStore) -> Result<PathBuf, AppError> {
        self.library.as_ref().ok_or(AppError::NoFilePath)?;
        let done = self.save_job(None)?.run_library(store, &Control::new())?;
        Ok(self.finish_save(done))
    }

    /// Guarda la biblioteca en un archivo nuevo, que es otra biblioteca con su propia
    /// identidad, y sigue en él. No sustituye un archivo que ya exista.
    pub fn save_library_as(&mut self, store: &dyn LibraryStore, path: &Path) -> Result<(), AppError> {
        if self.library.is_none() {
            return Err(AppError::Invalid("lo abierto es una obra, no una biblioteca".into()));
        }
        let done = self.save_job(Some(path))?.run_library(store, &Control::new())?;
        self.finish_save(done);
        Ok(())
    }

    fn library_document(&self) -> LibraryDocument {
        let info = LibraryInfo { name: self.doc.info.name.clone(), description: self.doc.info.description.clone() };
        LibraryDocument { info, catalog: self.doc.catalog.clone() }
    }

    /// `true` si lo abierto es una biblioteca.
    pub fn is_library(&self) -> bool {
        self.library.is_some()
    }

    /// Identidad del archivo de la biblioteca abierta.
    pub fn library_uid(&self) -> Option<&str> {
        self.library.as_deref().map(|l| l.file_uid.as_str())
    }

    /// Cómo se hizo el último guardado.
    pub fn last_save(&self) -> Option<&SaveReport> {
        self.last_save.as_ref()
    }

    /// Ejecuta una modificación registrándola en el historial.
    pub fn execute(&mut self, cmd: Command) -> Result<Effect, AppError> {
        if self.is_library() {
            check_library_command(&cmd, &self.doc)?;
        }
        self.check_uses(&cmd)?;
        let cmd = crate::merge::with_uses(cmd, &self.doc, self.usage())?;
        let effect = self.history.execute(cmd, &mut self.doc)?;
        self.refresh();
        Ok(effect)
    }

    pub fn undo(&mut self) -> Result<(String, Effect), AppError> {
        let r = self.history.undo(&mut self.doc)?;
        self.refresh();
        Ok(r)
    }

    /// Deshace dando otra clave a los recursos que ya no pueden regresar con la suya
    /// (después de un [`neodapus_domain::DomainError::CodeTaken`]).
    pub fn undo_with(&mut self, codes: &BTreeMap<ResourceId, String>) -> Result<(String, Effect), AppError> {
        let r = self.history.undo_with(&mut self.doc, codes)?;
        self.refresh();
        Ok(r)
    }

    /// Un recurso en uso no se elimina ni se convierte (RN‑09, RN‑45).
    fn check_uses(&self, cmd: &Command) -> Result<(), AppError> {
        let (id, what) = match cmd {
            Command::Batch { commands, .. } => return commands.iter().try_for_each(|c| self.check_uses(c)),
            Command::RemoveResource { id } => (*id, "no se elimina; se puede desactivar o reemplazar por otro"),
            Command::ConvertResource { id, .. } => (*id, "no se convierte a otra naturaleza"),
            _ => return Ok(()),
        };
        let uses = self.usage.uses(&self.doc, id).len();
        if uses == 0 {
            return Ok(());
        }
        let code = self.doc.catalog.resources.get(id).map(|r| r.code.clone()).unwrap_or_default();
        Err(AppError::Invalid(format!("«{code}» se usa en {uses} lugar(es): {what}")))
    }

    pub fn usage(&self) -> &dyn UsageSource {
        &*self.usage
    }

    /// Cambia la fuente de usos. En M1.2 solo la usan las pruebas y el recorrido.
    pub fn set_usage(&mut self, usage: Arc<dyn UsageSource>) {
        self.usage = usage;
    }

    pub fn redo(&mut self) -> Result<(String, Effect), AppError> {
        let r = self.history.redo(&mut self.doc)?;
        self.refresh();
        Ok(r)
    }

    /// Recalcula totales y validaciones. Es barato para presupuestos de miles de
    /// conceptos; en M1.3 se hará incremental cuando existan matrices.
    fn refresh(&mut self) {
        static REVISIONS: AtomicU64 = AtomicU64::new(1);
        self.revision = REVISIONS.fetch_add(1, Ordering::Relaxed);
        self.totals = BudgetTotals::compute(&self.doc.budget, &self.doc.info.rounding);
        self.custom = CustomValues::compute(&self.doc.budget, &self.doc.sheet, &self.totals, &self.doc.info.rounding);
        self.costs = CostTable::compute(&self.doc.catalog, self.doc.info.rounding.strategy);
        self.issues = if self.is_library() { library_issues(&self.doc) } else { validate(&self.doc) };
        self.issues.extend(crate::resources::resource_issues(&self.doc.catalog));
        self.issues.extend(crate::validation::field_issues(&self.doc.catalog));
        self.issues.extend(crate::quotes::quote_issues(&self.doc.catalog));
        self.issues.extend(crate::cost_ops::cost_issues(&self.doc, &self.costs));
        self.issues.extend(self.notices.iter().map(|n| crate::validation::Issue {
            severity: crate::validation::Severity::Warning,
            node: None,
            message: n.clone(),
        }));
        for id in &self.totals.overflow {
            let label = self.doc.budget.get(*id).map(|n| n.code.clone()).unwrap_or_default();
            self.issues.push(crate::validation::Issue {
                severity: crate::validation::Severity::Error,
                node: Some(*id),
                message: format!("{label}: el importe excede el rango que se puede calcular; se muestra en cero."),
            });
        }
    }

    pub fn doc(&self) -> &ProjectDocument {
        &self.doc
    }
    /// Cambia con cada modificación de la obra.
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn history(&self) -> &History {
        &self.history
    }
    pub fn totals(&self) -> &BudgetTotals {
        &self.totals
    }
    /// Valores de los campos calculados.
    pub fn custom_values(&self) -> &CustomValues {
        &self.custom
    }
    /// Costos derivados de los recursos con las monedas y fórmulas vigentes.
    pub fn costs(&self) -> &CostTable {
        &self.costs
    }
    pub fn issues(&self) -> &[Issue] {
        &self.issues
    }
    /// Avisos que dio la apertura de la obra.
    pub fn notices(&self) -> &[String] {
        &self.notices
    }
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
    pub fn is_dirty(&self) -> bool {
        // Las columnas no se guardan en una biblioteca: cambiarlas no deja nada pendiente.
        let edited = if self.is_library() { self.history.is_dirty_beyond_columns() } else { self.history.is_dirty() };
        self.corrected || edited || (self.path.is_none() && !self.doc.info.is_demo)
    }
    pub fn title(&self) -> &str {
        &self.doc.info.name
    }
}

/// Un guardado listo para correr, también en otro hilo.
#[derive(Debug)]
pub struct SaveJob {
    path: PathBuf,
    /// Dónde estaba lo que se abrió.
    own: Option<PathBuf>,
    /// Va en el archivo que se abrió.
    same: bool,
    base: Option<Arc<SavedBase>>,
    library: Option<(Arc<OpenedLibrary>, LibraryDocument)>,
    doc: ProjectDocument,
    /// Qué versión de lo abierto es `doc`.
    revision: u64,
}

/// Un guardado que terminó, para [`Session::finish_save`].
#[derive(Debug)]
pub struct SaveDone {
    path: PathBuf,
    /// La de [`SaveJob`]: lo que se escribió.
    revision: u64,
    notices: Vec<String>,
    kind: DoneKind,
}

#[derive(Debug)]
enum DoneKind {
    Project(SaveReport, Box<ProjectDocument>),
    Library(Arc<OpenedLibrary>),
}

/// Cómo se escribe una obra en el archivo que se eligió.
enum Way<'a> {
    /// Completa, en un archivo nuevo o en lugar del que haya.
    Whole,
    /// En el archivo que se abrió, sobre lo que se conoce de él.
    Opened(&'a SavedBase),
    /// En la obra que se movió, sobre lo que se conoce de ella.
    Moved(&'a SavedBase),
    /// En lugar de una copia de la obra, que sigue en esa ruta y con esa marca.
    Copy(&'a Path, String),
}

impl SaveJob {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn is_library(&self) -> bool {
        self.library.is_some()
    }

    fn known(&self) -> Option<&Catalog> {
        match &self.library {
            Some((l, _)) => Some(&l.doc.catalog),
            None => self.base.as_ref().map(|b| &b.doc.catalog),
        }
    }

    /// Bytes de documentos que hay que leer y escribir. Con cero, guardar es inmediato.
    pub fn document_bytes(&self) -> u64 {
        let (now, known) = (&self.doc.catalog.attachments, self.known().map(|c| &c.attachments));
        let new = now.all().iter().filter(|a| !self.same || known.is_none_or(|k| k.get(a.id).is_none()));
        let removed = known.into_iter().flat_map(|k| k.all()).filter(|a| now.get(a.id).is_none());
        new.chain(removed).map(|a| a.data.len()).sum()
    }

    /// Antes de guardar, lo que se quitó pasa a la carpeta privada para que Ctrl+Z lo pueda
    /// regresar (RN‑62). Que no se pueda no detiene el guardado.
    fn keep_removed(
        &self,
        elsewhere: &dyn Fn(&Attachment) -> Option<Arc<dyn StoredContent>>,
        control: &Control,
    ) -> Vec<String> {
        let kept = |k| crate::attachments::keep_removed(k, &self.doc.catalog, elsewhere, control);
        let lost = self.known().map(kept);
        let lost = lost.unwrap_or_default().into_iter();
        lost.map(|n| format!("No se pudo conservar «{n}» para deshacer: Ctrl+Z ya no lo podrá regresar.")).collect()
    }

    /// Cómo se escribe en el archivo elegido, según lo que haya en él y donde se abrió la obra.
    ///
    /// Si la obra ya no está donde se abrió, lo que se elige en «Guardar como» puede ser ella
    /// misma: se guarda con las comprobaciones de siempre. Otro archivo no se sustituye (RN‑72a).
    /// Con la obra en su lugar y cambiada por otra sesión, ninguna copia de ella se sustituye,
    /// tampoco una idéntica a lo que esta sesión conoce (D‑217).
    fn way(&self, store: &dyn ProjectStore) -> Result<Way<'_>, AppError> {
        let base = self.base.as_deref();
        let (Some(known), Some(own), false) = (base, &self.own, self.same) else {
            return Ok(base.filter(|_| self.same).map_or(Way::Whole, Way::Opened));
        };
        if !self.path.exists() {
            return Ok(Way::Whole);
        }
        // Que no se pueda saber si está no es que no esté.
        let there = |p: &Path| p.is_file() || std::fs::metadata(p).is_err_and(|e| e.kind() != io::ErrorKind::NotFound);
        let mark = |p: &Path| there(p).then(|| store.save_token(p).unwrap_or_default());
        let (here, chosen) = (mark(own), mark(&self.path));
        let is_ours = |m: &Option<String>| m.as_deref().is_some_and(|m| same_identity(m, &known.token));
        if is_ours(&chosen) {
            return match here {
                // En su lugar y como se conoce: lo elegido es una copia, y se sustituye.
                Some(here) if same_identity(&here, &known.token) && same_save(&here, &known.token) => {
                    Ok(Way::Copy(own, here))
                }
                // Lo que manda es que la obra cambió, no en qué se distingue la copia. Una copia
                // vieja que quedó en el lugar de una obra movida se ve igual, y también se detiene.
                Some(here) if same_identity(&here, &known.token) => {
                    let documents = if self.doc.catalog.attachments.all().is_empty() {
                        ""
                    } else {
                        ". Si la otra sesión quitó un documento que aquí sigue, antes quítelo también aquí"
                    };
                    Err(AppError::Invalid(format!(
                        "la obra que hay en {} cambió desde que se abrió, y {} es un archivo de esa misma obra, que no \
                         se sustituye. No se escribió nada y sus cambios siguen aquí, sin guardar. Guárdelos con un \
                         nombre nuevo{documents}. Si movió la obra y en su lugar quedó una copia anterior, cambie esa \
                         copia de nombre o de carpeta y vuelva a elegir la que movió",
                        own.display(),
                        self.path.display()
                    )))
                }
                // Está ahí y ahora no se deja leer: otra sesión la está guardando, otro programa la tiene
                // tomada o falta permiso. Puede haber cambiado.
                Some(here) if here.is_empty() && may_be_database(own) => Err(AppError::Invalid(format!(
                    "no se pudo leer {} para comprobar que la obra no cambió, y {} es un archivo de esa misma obra. No \
                     se escribió nada y sus cambios siguen aquí, sin guardar. Vuelva a intentarlo o guárdelos con un \
                     nombre nuevo",
                    own.display(),
                    self.path.display()
                ))),
                // De esquema anterior, sin identidad: no se sabe si es otra obra o la misma, que otra
                // sesión ya guardó en el formato de hoy.
                Some(here) if !here.is_empty() && identity(chosen.as_deref().unwrap_or_default()).is_empty() => {
                    Err(AppError::Invalid(format!(
                        "el archivo que hay en {} cambió desde que se abrió la obra y ya no se puede reconocer, y {} es \
                         un archivo de esa misma obra, que no se sustituye. No se escribió nada y sus cambios siguen \
                         aquí, sin guardar. Guárdelos con un nombre nuevo",
                        own.display(),
                        self.path.display()
                    )))
                }
                // Ya no está ahí: lo elegido puede ser la movida, con lo que otra sesión le haya guardado.
                _ => Ok(Way::Moved(known)),
            };
        }
        if is_ours(&here) {
            return Ok(Way::Whole);
        }
        // Una de esquema anterior no trae identidad: si otra sesión ya la guardó, no se reconoce.
        let gone = if here.is_some() {
            format!("el archivo que hay en {} no es la obra que se abrió o ya no se puede reconocer", own.display())
        } else {
            format!("la obra ya no está en {}", own.display())
        };
        Err(AppError::Invalid(format!(
            "{gone}, y en {} hay otro archivo, que no se sustituye. No se escribió nada y sus cambios \
             siguen aquí, sin guardar. Elija un nombre nuevo o, si la movió, su archivo donde esté ahora",
            self.path.display()
        )))
    }

    pub fn run_project(self, store: &dyn ProjectStore, control: &Control) -> Result<SaveDone, AppError> {
        control.expect(self.document_bytes());
        let way = self.way(store)?;
        // Si es la movida, lo que se quitó todavía está en ella.
        let moved = matches!(way, Way::Moved(_));
        let there = |a: &Attachment| if moved { store.document_in(&self.path, a) } else { None };
        let mut notices = self.keep_removed(&there, control);
        let report = match way {
            Way::Whole => store.save_watched(&self.path, None, &self.doc, control)?,
            Way::Opened(base) => store.save_watched(&self.path, Some(base), &self.doc, control)?,
            Way::Moved(base) => store.save_chosen(&self.path, base, &self.doc, control)?,
            Way::Copy(own, token) => store.save_over_copy(&self.path, own, &token, &self.doc, control)?,
        };
        notices.extend(report.notices.iter().cloned());
        let (path, revision) = (self.path, self.revision);
        Ok(SaveDone { path, revision, notices, kind: DoneKind::Project(report, Box::new(self.doc)) })
    }

    pub fn run_library(self, store: &dyn LibraryStore, control: &Control) -> Result<SaveDone, AppError> {
        control.expect(self.document_bytes());
        let mut notices = self.keep_removed(&|_| None, control);
        let (base, doc) = self.library.as_ref().ok_or(AppError::NoFilePath)?;
        let mut saved = if self.same {
            store.save_watched(&self.path, base, doc, control)?
        } else {
            store.create_watched(&self.path, doc, control)?
        };
        notices.append(&mut saved.notices);
        let (path, revision) = (self.path, self.revision);
        Ok(SaveDone { path, revision, notices, kind: DoneKind::Library(Arc::new(saved)) })
    }
}

/// Si la marca de un archivo (`file_uid/save_token`) es de la obra que se conoce con `known`.
/// Una de esquema anterior no trae `file_uid`: cuenta su último guardado, y si tampoco lo
/// tiene decide el almacén, que compara el contenido.
fn same_identity(on_disk: &str, known: &str) -> bool {
    if identity(on_disk).is_empty() { same_save(on_disk, known) } else { identity(on_disk) == identity(known) }
}

/// La del archivo, sin la del guardado. Vacía en los esquemas 1 a 4.
fn identity(token: &str) -> &str {
    token.split_once('/').map_or("", |(file, _)| file)
}

/// `true` si es un archivo de SQLite, aunque ahora no se pueda leer su contenido, o si no se deja
/// ni abrir para saberlo.
fn may_be_database(path: &Path) -> bool {
    let mut head = [0; 16];
    match std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)) {
        Ok(()) => head == *b"SQLite format 3\0",
        // Más corto que eso no es una obra.
        Err(e) => e.kind() != io::ErrorKind::UnexpectedEof,
    }
}

/// Si las dos marcas son del mismo guardado.
fn same_save(on_disk: &str, known: &str) -> bool {
    on_disk.rsplit('/').next() == known.rsplit('/').next()
}

fn already_there(path: &Path) -> AppError {
    AppError::Invalid(format!(
        "ya hay un archivo en {}. Una biblioteca nueva no sustituye a otro archivo: elija otro nombre",
        path.display()
    ))
}

const NAMELESS: &str = "La biblioteca no tiene nombre.";

/// Registra en el historial los precios de la ficha que no coinciden con él (RN‑19) y lo
/// avisa. `true` si agregó algo.
fn reconcile(doc: &mut ProjectDocument, notices: &mut Vec<String>) -> bool {
    let (fixed, left) = doc.catalog.reconcile_prices(chrono::Utc::now(), costing(doc.info.rounding.strategy));
    if !fixed.is_empty() {
        notices.push(format!(
            "El precio de {} recurso(s) no coincidía con su historial ({}): se agregó un registro de corrección con lo que dice la ficha, sin cambiarla.",
            fixed.len(),
            sample(&fixed)
        ));
    }
    if !left.is_empty() {
        notices.push(format!(
            "El precio de {} recurso(s) no coincide con su historial ({}) y no se pudo registrar la corrección.",
            left.len(),
            sample(&left)
        ));
    }
    !fixed.is_empty()
}

fn create_file(store: &dyn LibraryStore, path: &Path, doc: &LibraryDocument) -> Result<OpenedLibrary, AppError> {
    if path.exists() {
        return Err(already_there(path));
    }
    Ok(store.create(path, doc)?)
}

/// El documento con que la sesión lleva una biblioteca. Su redondeo es el habitual del
/// programa (D‑150): la biblioteca no tiene uno propio.
pub(crate) fn container(library: &LibraryDocument) -> ProjectDocument {
    ProjectDocument {
        info: ProjectInfo {
            name: library.info.name.clone(),
            description: library.info.description.clone(),
            ..ProjectInfo::default()
        },
        catalog: library.catalog.clone(),
        ..ProjectDocument::default()
    }
}

fn library_issues(doc: &ProjectDocument) -> Vec<Issue> {
    let nameless = doc.info.name.trim().is_empty();
    nameless
        .then(|| Issue { severity: crate::validation::Severity::Warning, node: None, message: NAMELESS.into() })
        .into_iter()
        .collect()
}

/// Una biblioteca solo tiene catálogos: lo demás no tendría dónde guardarse. Tampoco lleva
/// ligas de origen, que son de la obra (§4.2).
fn check_library_command(cmd: &Command, doc: &ProjectDocument) -> Result<(), AppError> {
    let no = |why: &str| Err(AppError::Invalid(why.into()));
    match cmd {
        Command::Batch { commands, .. } => commands.iter().try_for_each(|c| check_library_command(c, doc)),
        Command::SetProjectInfo(new) => {
            let (name, description) = (new.name.clone(), new.description.clone());
            if name.trim().is_empty() {
                no(NAMELESS)
            } else if **new != (ProjectInfo { name, description, ..doc.info.clone() }) {
                no("una biblioteca solo tiene nombre y descripción, no datos de una obra")
            } else {
                Ok(())
            }
        }
        Command::AddResource { resource, .. } if resource.origin.is_some() => {
            no("los recursos de una biblioteca no llevan liga de origen")
        }
        Command::ImportResources(i) if i.has_links() => no("los recursos de una biblioteca no llevan liga de origen"),
        Command::UpdateResources(u) if u.items.iter().any(|i| i.link.is_some()) => {
            no("los recursos de una biblioteca no llevan liga de origen")
        }
        Command::SetField { .. }
        | Command::Insert { .. }
        | Command::InsertTree { .. }
        | Command::Remove { .. }
        | Command::Restore(_)
        | Command::Move { .. }
        | Command::RestoreProjectInfo(_)
        | Command::Wrap { .. }
        | Command::Unwrap { .. }
        | Command::SetExtra { .. }
        | Command::SetSheet(_)
        | Command::RestoreSheet(_)
        | Command::RemoveField { .. }
        | Command::RestoreField { .. }
        | Command::CreateVersion(_)
        | Command::DeleteVersion { .. }
        | Command::RestoreVersion { .. }
        | Command::RenameVersion { .. }
        | Command::FreezeVersion { .. }
        | Command::ReplaceBudget(_) => no("una biblioteca no tiene hoja de presupuesto ni versiones"),
        // Todo lo del catálogo.
        Command::SetCurrencies { .. }
        | Command::RestoreCurrencies { .. }
        | Command::SetCostFormula { .. }
        | Command::RestoreCostFormula { .. }
        | Command::SetResourceFormulas(_)
        | Command::AddResource { .. }
        | Command::SetResource { .. }
        | Command::SetResourceStatus { .. }
        | Command::ConvertResource { .. }
        | Command::RemoveResource { .. }
        | Command::SetResourceColumns { .. }
        | Command::AddFamily { .. }
        | Command::SetFamily(_)
        | Command::RemoveFamily { .. }
        | Command::ReturnFamily(_)
        | Command::ReturnFamilies(_)
        | Command::UndoFamily { .. }
        | Command::RedoFamily(_)
        | Command::SetFamilies { .. }
        | Command::SetPriceNote { .. }
        | Command::ReturnPriceNote { .. }
        | Command::AddSupplier(_)
        | Command::SetSupplier(_)
        | Command::RemoveSupplier { .. }
        | Command::ReturnSupplier { .. }
        | Command::AddQuote { .. }
        | Command::SetQuote { .. }
        | Command::PutQuoteLines { .. }
        | Command::RemoveQuoteLines { .. }
        | Command::VoidQuote { .. }
        | Command::RemoveQuote { .. }
        | Command::ReturnQuote(_)
        | Command::ApplyQuotes { .. }
        | Command::ReturnResource(_)
        | Command::ImportResources(_)
        | Command::UpdateResources(_)
        | Command::MergeResources(_)
        | Command::AddCatalogField(_)
        | Command::SetCatalogField { .. }
        | Command::RemoveCatalogField { .. }
        | Command::SetCatalogValues { .. }
        | Command::ReturnCatalogFields(_)
        | Command::AddAttachments(_)
        | Command::RemoveAttachments { .. }
        | Command::DescribeAttachment { .. }
        | Command::ReturnAttachments(_)
        | Command::RevertMerge { .. }
        | Command::ReturnMerge(_) => Ok(()),
    }
}

/// Las primeras claves de una lista, para un aviso.
fn sample(codes: &[String]) -> String {
    let mut s = codes.iter().take(5).map(|c| format!("«{c}»")).collect::<Vec<_>>().join(", ");
    if codes.len() > 5 {
        s.push('…');
    }
    s
}

/// Servicio de alto nivel usado por la interfaz para registrar mensajes de
/// las operaciones de archivo.
pub fn describe_result<T>(log: &mut MessageLog, ok: &str, r: &Result<T, AppError>) {
    match r {
        Ok(_) => log.success(ok),
        Err(e) => log.error(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::StoreFailure;
    use neodapus_domain::{BudgetNode, Money, NodeField, NodeValue, Quantity};
    use rust_decimal_macros::dec;
    use std::cell::RefCell;
    use std::collections::HashMap;

    /// Almacén en memoria para probar la sesión sin SQLite.
    #[derive(Default)]
    struct MemStore(RefCell<HashMap<PathBuf, ProjectDocument>>);
    impl ProjectStore for MemStore {
        fn save(&self, path: &Path, doc: &ProjectDocument) -> Result<(), StoreFailure> {
            self.0.borrow_mut().insert(path.into(), doc.clone());
            Ok(())
        }
        fn load(&self, path: &Path) -> Result<ProjectDocument, StoreFailure> {
            self.0.borrow().get(path).cloned().ok_or_else(|| StoreFailure("no existe".into()))
        }
        fn backup(&self, s: &Path, d: &Path) -> Result<(), StoreFailure> {
            let doc = self.load(s)?;
            self.save(d, &doc)
        }
    }

    #[test]
    fn totals_follow_edits_and_undo() {
        let mut s = Session::new_project(ProjectInfo::default());
        let g = s
            .execute(Command::Insert { parent: None, index: None, node: BudgetNode::group("01", "g") })
            .unwrap()
            .created[0];
        let c = s
            .execute(Command::Insert {
                parent: Some(g),
                index: None,
                node: BudgetNode::concept("01.01", "c", "m", Quantity(dec!(2)), Money(dec!(10))),
            })
            .unwrap()
            .created[0];
        assert_eq!(s.totals().direct_cost.0, dec!(20.00));
        s.execute(Command::SetField {
            id: c,
            field: NodeField::Quantity,
            value: NodeValue::Quantity(Quantity(dec!(3))),
        })
        .unwrap();
        assert_eq!(s.totals().amount(g).0, dec!(30.00));
        s.undo().unwrap();
        assert_eq!(s.totals().direct_cost.0, dec!(20.00));
        assert!(s.issues().is_empty());
    }

    #[test]
    fn group_quantity_edits_undo_redo_and_option_recalculate() {
        // Casa tipo (agrupador) con dos conceptos; la obra permite cantidad en agrupadores.
        let mut info = ProjectInfo::default();
        info.rounding.group_quantities = true;
        let mut s = Session::new_project(info);
        let casa = s
            .execute(Command::Insert { parent: None, index: None, node: BudgetNode::group("01", "Casa tipo") })
            .unwrap()
            .created[0];
        let cuarto = s
            .execute(Command::Insert { parent: Some(casa), index: None, node: BudgetNode::group("01.1", "Cuarto") })
            .unwrap()
            .created[0];
        for (code, q, pu) in [("a", dec!(2), dec!(10)), ("b", dec!(1), dec!(5.55))] {
            s.execute(Command::Insert {
                parent: Some(cuarto),
                index: None,
                node: BudgetNode::concept(code, code, "m", Quantity(q), Money(pu)),
            })
            .unwrap();
        }
        assert_eq!(s.totals().direct_cost.0, dec!(25.55));
        let set_q = |s: &mut Session, id, q| {
            s.execute(Command::SetField { id, field: NodeField::Quantity, value: NodeValue::Quantity(Quantity(q)) })
                .unwrap();
        };
        set_q(&mut s, cuarto, dec!(3)); // 3 cuartos por casa
        assert_eq!(s.totals().amount(cuarto).0, dec!(76.65));
        set_q(&mut s, casa, dec!(20)); // 20 casas
        assert_eq!(s.totals().group_price(casa).unwrap().0, dec!(76.65));
        assert_eq!(s.totals().direct_cost.0, dec!(1533.00));
        s.undo().unwrap();
        assert_eq!(s.totals().direct_cost.0, dec!(76.65), "deshacer quita la cantidad de la casa");
        s.redo().unwrap();
        assert_eq!(s.totals().direct_cost.0, dec!(1533.00), "rehacer la regresa");
        // Apagar la opción recalcula sin perder las cantidades capturadas.
        let mut off = s.doc().info.clone();
        off.rounding.group_quantities = false;
        s.execute(Command::SetProjectInfo(Box::new(off))).unwrap();
        assert_eq!(s.totals().direct_cost.0, dec!(25.55));
        assert_eq!(s.doc().budget.get(casa).unwrap().group_quantity, Some(Quantity(dec!(20))));
        s.undo().unwrap();
        assert_eq!(s.totals().direct_cost.0, dec!(1533.00));
        // Cero explícito en la casa: importe cero; deshacer regresa 20.
        set_q(&mut s, casa, dec!(0));
        assert_eq!(s.totals().direct_cost.0, dec!(0.00));
        assert_eq!(s.totals().amount(cuarto).0, dec!(76.65), "el cuarto conserva su importe");
        s.undo().unwrap();
        assert_eq!(s.totals().direct_cost.0, dec!(1533.00));
        // Borrar la cantidad (sin capturar) cuenta como una casa.
        s.execute(Command::SetField { id: casa, field: NodeField::Quantity, value: NodeValue::GroupQuantity(None) })
            .unwrap();
        assert_eq!(s.totals().direct_cost.0, dec!(76.65));
        s.undo().unwrap();
        assert_eq!(s.doc().budget.get(casa).unwrap().group_quantity, Some(Quantity(dec!(20))));
        s.redo().unwrap();
        assert_eq!(s.doc().budget.get(casa).unwrap().group_quantity, None);
    }

    #[test]
    fn save_open_roundtrip_through_port() {
        let store = MemStore::default();
        let mut s = Session::from_document(crate::demo::demo_document(), None);
        assert!(matches!(s.save(&store), Err(AppError::NoFilePath)));
        let p = PathBuf::from("/tmp/obra.neodapus");
        s.save_as(&store, &p).unwrap();
        assert!(!s.is_dirty());
        let reopened = Session::open(&store, &p).unwrap();
        assert_eq!(reopened.doc(), s.doc());
        assert_eq!(reopened.totals(), s.totals());
    }
}
