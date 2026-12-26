//! Bibliotecas de referencia en la ventana: crearlas, registrarlas, reconocer una que se
//! movió, abrirlas para editarlas y guardarlas (`docs/PLAN_M1.2.6.md`, paso 2).

use std::path::Path;

use neodapus_app::libraries::Added;
use neodapus_app::{APP_DISPLAY_NAME, LIBRARY_FILE_EXTENSION, LibraryDocument, Session};

use crate::app::{NeoApp, default_projects_dir};
use crate::dialogs::library::{Answer, NewLibraryDraft};

impl NeoApp {
    pub fn ask_new_library(&mut self) {
        let dir = self.prefs.default_dir.clone().unwrap_or_else(default_projects_dir);
        // Con las monedas de la obra abierta se puede copiar de una a otra sin configurar más.
        let own = self.session.as_ref().filter(|s| !s.is_library()).map(|s| s.doc().catalog.currencies.clone());
        self.dialogs.library.new = Some(NewLibraryDraft::new(&dir, own));
    }

    /// Lo contestado en los diálogos de bibliotecas.
    pub(crate) fn library_answers(&mut self) {
        match self.dialogs.library.take() {
            Some(Answer::Create(path, doc)) => self.create_library(&path, &doc),
            Some(Answer::Use { file_uid, path }) => self.relocate_library(&file_uid, &path),
            None => {}
        }
    }

    /// Crea la biblioteca y la registra. La obra abierta sigue abierta.
    pub fn create_library(&mut self, path: &Path, doc: &LibraryDocument) {
        if let Some(dir) = path.parent()
            && let Err(e) = std::fs::create_dir_all(dir)
        {
            self.log.error(format!("No se pudo crear la carpeta {}: {e}", dir.display()));
            return;
        }
        match Session::create_library(&self.libraries, path, doc) {
            Ok(_) => {
                self.log.success(format!("Biblioteca nueva «{}» en {}.", doc.info.name, path.display()));
                self.register_library(path);
                self.open_view(neodapus_app::ViewId::ReferenceLibrary);
            }
            Err(e) => self.log.error(format!("No se pudo crear la biblioteca: {e}")),
        }
    }

    /// Registra un archivo. Si otro registrado tiene la misma identidad, se enseñan los dos
    /// y no cambia nada hasta que se elija (D‑150).
    pub fn register_library(&mut self, path: &Path) {
        self.views.reference.forget();
        match self.prefs.libraries.add(&self.libraries, path) {
            Ok(Added::New(uid)) => {
                let name = self.prefs.libraries.get(&uid).map(|e| e.name.clone()).unwrap_or_default();
                let active = self.prefs.libraries.active().is_some_and(|a| a.file_uid == uid);
                let more = if active { " Es la activa." } else { "" };
                self.log.success(format!("Biblioteca «{name}» registrada.{more}"));
            }
            Ok(Added::Already(_)) => self.log.info("Esa biblioteca ya está registrada."),
            Ok(Added::Collision(c)) => self.dialogs.library.collision = Some(*c),
            Err(e) => self.log.error(format!("No se registró {}: {e}", path.display())),
        }
    }

    /// El archivo que se eligió para una biblioteca que no estaba en su ruta.
    pub fn locate_library(&mut self, file_uid: &str, path: &Path) {
        match neodapus_app::LibraryStore::identity(&self.libraries, path) {
            // Otra identidad: se explica, y no se registra por su cuenta.
            Ok(id) if id.file_uid != file_uid => self.relocate_library(file_uid, path),
            // La misma: se enseña dónde estaba y dónde está antes de cambiarla.
            Ok(_) => self.register_library(path),
            Err(e) => self.log.error(format!("No se puede usar {}: {e}", path.display())),
        }
    }

    fn relocate_library(&mut self, file_uid: &str, path: &Path) {
        self.views.reference.forget();
        match self.prefs.libraries.relocate(&self.libraries, file_uid, path) {
            Ok(()) => self.log.success(format!("La biblioteca ahora es el archivo {}.", path.display())),
            Err(e) => self.log.error(format!("No cambió nada: {e}.")),
        }
    }

    pub fn open_library(&mut self, path: &Path) {
        match Session::open_library(&self.libraries, path) {
            Ok(s) => {
                self.log.success(format!("Biblioteca abierta para editarla: {}", path.display()));
                for n in s.notices() {
                    self.log.warn(n.clone());
                }
                self.replace_session(s, Some(path));
            }
            Err(e) => self.log.error(format!("No se pudo abrir {}: {e}", path.display())),
        }
    }

    /// Guarda la biblioteca abierta; con `other`, en un archivo nuevo, que es otra
    /// biblioteca y queda registrada.
    pub(crate) fn save_library(&mut self, other: bool) -> bool {
        let name = self.session.as_ref().map(|s| s.title().to_string()).unwrap_or_default();
        let result = if other {
            let mut path = match crate::script::save_file(
                rfd::FileDialog::new()
                    .set_title("Guardar la biblioteca con otro nombre")
                    .add_filter(format!("Biblioteca de {APP_DISPLAY_NAME}"), &[LIBRARY_FILE_EXTENSION])
                    .set_file_name(format!("{}.{LIBRARY_FILE_EXTENSION}", crate::dialogs::safe_file_name(&name))),
            ) {
                Some(p) => p,
                None => {
                    self.log.info("Guardado cancelado.");
                    return false;
                }
            };
            if path.extension().is_none_or(|e| e != LIBRARY_FILE_EXTENSION) {
                path.set_extension(LIBRARY_FILE_EXTENSION);
            }
            let session = self.session.as_mut().expect("verificado");
            session.save_library_as(&self.libraries, &path).map(|()| path)
        } else {
            self.session.as_mut().expect("verificado").save_library(&self.libraries)
        };
        self.views.reference.forget();
        match result {
            Ok(path) => {
                match self.drafts_text().filter(|_| !self.drafts_discarded) {
                    Some(left) => self.log.warn(format!("Guardada, pero falta aplicar: {left}.")),
                    None => self.log.success(format!("Biblioteca guardada en {}", path.display())),
                }
                if other {
                    self.register_library(&path);
                } else if let Some(uid) = self.session.as_ref().and_then(Session::library_uid) {
                    self.prefs.libraries.rename(uid, &name);
                }
                true
            }
            Err(e) => {
                self.log.error(format!("No se pudo guardar: {e}"));
                false
            }
        }
    }
}
