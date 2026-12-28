//! Documentos adjuntos en la ventana: agregarlos y preparar la copia que se abre
//! (`docs/PLAN_M1.2.8.md` §3). Lo que lee archivos corre como tarea ([`crate::tasks`]).

use std::path::{Path, PathBuf};

use neodapus_app::Command;
use neodapus_app::attachments::{Addition, copy_to_open, plan_add, read_new};
use neodapus_domain::{AttachmentOwner, FileKind};

use crate::app::NeoApp;

impl NeoApp {
    /// Lo que está abierto: una obra o una biblioteca.
    pub fn place(&self) -> FileKind {
        if self.in_library() { FileKind::Library } else { FileKind::Project }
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
