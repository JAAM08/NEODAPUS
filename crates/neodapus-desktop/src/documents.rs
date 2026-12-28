//! Documentos adjuntos en la ventana: agregarlos, abrir una copia y guardarla aparte
//! (`docs/PLAN_M1.2.8.md` §3). La lista está en [`crate::views::documents`]. Lo que lee archivos corre como tarea ([`crate::tasks`]).

use std::path::{Path, PathBuf};

use neodapus_app::Command;
use neodapus_app::attachments::{
    Addition, can_export, can_replace, copy_to_open, export, locked, plan_add, read_new, shown_name,
};
use neodapus_domain::{AttachmentOwner, FileKind};

use crate::app::NeoApp;
use crate::dialogs::resource::capitalized;
use crate::views::documents::Question;

impl NeoApp {
    /// Lo que está abierto: una obra o una biblioteca.
    pub fn place(&self) -> FileKind {
        if self.in_library() { FileKind::Library } else { FileKind::Project }
    }

    /// Pide los archivos y los agrega. Si no se le puede agregar nada, lo dice antes.
    pub fn pick_documents(&mut self, owner: AttachmentOwner) {
        let Some(s) = self.session.as_ref() else { return };
        if let Some(why) = locked(&s.doc().catalog, owner) {
            return self.log.warn(capitalized(&why));
        }
        let dialog = rfd::FileDialog::new()
            .set_title("Agregar documentos")
            .add_filter("Documentos que se admiten", &neodapus_app::document_type::allowed_extensions())
            .add_filter("Todos los archivos", &["*"]);
        if let Some(paths) = crate::script::pick_files(dialog).filter(|p| !p.is_empty()) {
            self.add_documents(owner, paths);
        }
    }

    /// Abre una copia de solo lectura con el programa que el sistema tiene para ese tipo.
    pub fn open_document(&mut self, id: u64) {
        self.prepare_document(id, move |app, path| {
            let Err(e) = crate::script::open_file(path) else { return };
            // El usuario cerró la ventana en que Windows pregunta con qué abrirlo.
            if cfg!(windows) && e.raw_os_error() == Some(1223) {
                return app.log.info("No se abrió el documento.");
            }
            let extension = path.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
            let why = not_opened(&e, &extension);
            app.log.warn(why.clone());
            app.dialogs.documents.question = Some(Question::NotOpened { id, why });
        });
    }

    /// «Guardar una copia…»: dice primero si no se puede, y si ya hay un archivo ahí pregunta.
    pub fn export_document(&mut self, id: u64) {
        let place = self.place();
        let Some(a) = self.session.as_ref().and_then(|s| s.doc().catalog.attachments.get(id)) else { return };
        if let Err(why) = can_export(a, place) {
            return self.log.error(format!("{why}."));
        }
        let name = shown_name(&a.file_name);
        let dialog = rfd::FileDialog::new().set_title("Guardar una copia del documento").set_file_name(name);
        let Some(to) = crate::script::save_file(dialog) else {
            return self.log.info("No se guardó ninguna copia.");
        };
        if let Err(why) = can_replace(&to) {
            return self.log.error(format!("{}.", capitalized(&why)));
        }
        if to.exists() {
            self.dialogs.documents.question = Some(Question::Replace { id, to });
        } else {
            self.export_to(id, to, false);
        }
    }

    /// Guarda la copia en `to`. `replace`, solo si el usuario ya confirmó que se reemplace.
    pub fn export_to(&mut self, id: u64, to: PathBuf, replace: bool) {
        let place = self.place();
        let Some(a) = self.session.as_ref().and_then(|s| s.doc().catalog.attachments.get(id)).cloned() else { return };
        self.run_task("Guardando una copia…", a.data.len(), move |control| {
            control.expect(a.data.len());
            let made = export(&a, place, &to, replace, control);
            let canceled = made.is_err() && control.is_canceled();
            Box::new(move |app| match made {
                Ok(()) => app.log.success(format!("Copia guardada en {}", to.display())),
                Err(_) if canceled => app.log.info("Se canceló: no se guardó ninguna copia."),
                Err(why) => app.log.error(capitalized(&why)),
            })
        });
    }

    /// Lee los archivos elegidos y agrega los que se admiten, todos en un solo Ctrl+Z. De los
    /// demás dice el motivo.
    pub fn add_documents(&mut self, owner: AttachmentOwner, paths: Vec<PathBuf>) {
        let Some(s) = self.session.as_ref() else { return };
        let mut catalog = s.doc().catalog.clone();
        let bytes = crate::tasks::weight(paths.iter().map(PathBuf::as_path));
        self.run_task("Agregando documentos…", bytes, move |control| {
            control.expect(bytes);
            let (mut ready, mut refused): (Vec<Addition>, Vec<String>) = Default::default();
            for path in paths {
                let read = read_new(&path, control)
                    .and_then(|new| plan_add(&catalog, owner, &new, chrono::Utc::now(), control));
                if control.is_canceled() {
                    break;
                }
                match read {
                    Ok(a) => {
                        // Los siguientes se comparan también con este.
                        let _ = catalog.attachments.add(a.attachment.clone());
                        ready.push(a);
                    }
                    Err(why) => refused.push(why),
                }
            }
            let canceled = control.commit().is_err();
            Box::new(move |app| {
                if canceled {
                    return app.log.info("Se canceló: no se agregó ningún documento.");
                }
                refused.into_iter().for_each(|why| app.log.warn(format!("{why}.")));
                app.documents_ready(ready);
            })
        });
    }

    fn documents_ready(&mut self, ready: Vec<Addition>) {
        if ready.is_empty() {
            return;
        }
        let (items, notices): (Vec<_>, Vec<_>) = ready.into_iter().map(|a| (a.attachment, a.notices)).unzip();
        let count = items.len();
        if self.execute(Command::AddAttachments(items)).is_some() {
            self.log.success(format!("{count} documento(s) agregados. Guarde para que queden en el archivo."));
            notices.into_iter().flatten().for_each(|n| self.log.warn(format!("{n}.")));
        }
    }

    /// Prepara la copia de solo lectura de un documento y se la da a `then`.
    pub fn prepare_document(&mut self, id: u64, then: impl FnOnce(&mut NeoApp, &Path) + Send + 'static) {
        let place = self.place();
        let Some(a) = self.session.as_ref().and_then(|s| s.doc().catalog.attachments.get(id)).cloned() else { return };
        self.run_task("Abriendo el documento…", a.data.len(), move |control| {
            control.expect(a.data.len());
            let copy = copy_to_open(&a, place, control);
            let canceled = control.is_canceled();
            Box::new(move |app| match copy {
                Ok(path) => then(app, &path),
                Err(_) if canceled => app.log.info("Se canceló: el documento no se abrió."),
                Err(why) => app.log.error(format!("{why}.")),
            })
        });
    }
}

/// Por qué no se abrió. 1155 es la respuesta de Windows cuando no hay un programa para ese
/// tipo de archivo.
fn not_opened(e: &std::io::Error, extension: &str) -> String {
    if cfg!(windows) && e.raw_os_error() == Some(1155) {
        return format!(
            "Windows no tiene un programa para abrir archivos .{extension}. Puede guardar una copia o instalar uno."
        );
    }
    format!("El sistema no pudo abrir el archivo .{extension}: {e}. Puede guardar una copia.")
}
