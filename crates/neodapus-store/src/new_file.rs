//! Escribir un archivo completo: «Guardar como», una obra nueva o una biblioteca nueva.
//!
//! Se arma y se comprueba un archivo temporal en la misma carpeta, y solo al final toma su
//! nombre (`docs/DISEÑO_M1.2.md` §5.12, RN‑72). Si algo falla o se cancela, el archivo que
//! hubiera ahí queda idéntico y no aparece ninguno nuevo. El archivo nuevo tampoco lleva lo
//! que el anterior guardaba en su espacio libre.

use std::path::{Path, PathBuf};

use neodapus_app::StoreFailure;
use neodapus_app::attachments::{Hasher, Staged};
use neodapus_app::task::{CANCELED_TEXT, Control, CopyError, copy_watched};
use neodapus_domain::{Catalog, FileKind, StoredContent};
use rusqlite::{Connection, Transaction, TransactionBehavior};

use crate::catalog_schema::{verify_data, verify_schema};
use crate::catalog_write::compare_marks;
use crate::connection::{open_for_reading, open_rw};
use crate::fault;
use crate::migrations::{Unstated, Upgrade, migrate};
use crate::place::{place, real};
use crate::sqlite::{check_identity, check_integrity, fail, full_token, new_token, write_token};
use crate::stored::{InFile, Writing, now_in};

pub(crate) struct NewFile<'a> {
    pub path: &'a Path,
    pub kind: FileKind,
    /// Sustituir el que haya. Sin esto, uno que ya exista es un error.
    pub replace: bool,
    /// Un archivo que no debe cambiar mientras se escribe este, y su marca.
    pub unchanged: Option<(&'a Path, &'a str)>,
    /// Con qué empiezan los mensajes de error.
    pub context: &'a str,
    pub control: &'a Control,
}

/// Lo que quedó escrito.
pub(crate) struct Written {
    pub rows: usize,
    pub token: String,
    pub notices: Vec<String>,
}

impl NewFile<'_> {
    fn no(&self, why: impl std::fmt::Display) -> StoreFailure {
        StoreFailure(format!("{}: {why}", self.context))
    }

    /// Escribe el archivo con lo que ponga `fill`, que recibe la marca de guardado.
    pub fn write(
        &self,
        catalog: &Catalog,
        fill: impl FnOnce(&Transaction<'_>, &str, &mut Writing<'_>) -> Result<usize, StoreFailure>,
    ) -> Result<Written, StoreFailure> {
        let target = self.target()?;
        let dir = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        if !dir.is_dir() {
            return Err(self.no(format!("no existe la carpeta {}", dir.display())));
        }
        let documents: u64 = catalog.attachments.all().iter().map(|a| a.data.len()).sum();
        // Lo que se escribe ya lo cuenta quien la llama; aquí, lo que se vuelve a leer.
        self.control.expect(documents);
        let staged = Staged::new(dir);
        let mut w = Writing::new(self.control, catalog);
        let (rows, token) = {
            let mut conn = open_rw(staged.path())?;
            let begin = conn.transaction_with_behavior(TransactionBehavior::Immediate);
            let tx = begin.map_err(fail("no se pudo iniciar la transacción"))?;
            migrate(&tx, self.kind, &mut Upgrade::new(Unstated::Leave))?;
            let id = match self.kind {
                FileKind::Project => crate::APPLICATION_ID,
                FileKind::Library => crate::LIBRARY_APPLICATION_ID,
            };
            tx.pragma_update(None, "application_id", id).map_err(fail("configuración"))?;
            let token = new_token();
            let rows = fill(&tx, &token, &mut w)?;
            let token = write_token(&tx, &token, self.context)?;
            fault::check(30).map_err(fail(self.context))?;
            tx.commit().map_err(fail("no se pudo confirmar el guardado"))?;
            (rows, token)
        };
        self.verify(staged.path(), catalog, &w)?;
        fault::check(31).map_err(fail(self.context))?;
        // Mientras viva, nadie más puede guardar en ese archivo.
        let _held = self.unchanged.map(|(p, token)| self.hold(p, token)).transpose()?;
        self.control.commit().map_err(|_| StoreFailure(CANCELED_TEXT.into()))?;
        fault::check(33).map_err(fail(self.context))?;
        place(staged.path(), &target, self.replace).map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => self.no(format!("ya hay un archivo en {}", self.path.display())),
            std::io::ErrorKind::ResourceBusy => self.no(e),
            _ => self.no(format!("no se pudo poner el archivo en {}: {e}", self.path.display())),
        })?;
        now_in(self.path, catalog.attachments.all().iter());
        Ok(Written { rows, token, notices: w.notices() })
    }

    /// Comprueba que ese archivo siga con su marca y lo deja en lectura: SQLite no confirma un
    /// guardado de otra sesión hasta que se suelte.
    fn hold(&self, path: &Path, token: &str) -> Result<Connection, StoreFailure> {
        let changed = || {
            self.no(format!(
                "la obra que hay en {} cambió mientras se guardaba, y {} es un archivo de esa misma obra, que no se \
                 sustituye. No se escribió nada y sus cambios siguen aquí, sin guardar. Guárdelos con un nombre nuevo",
                path.display(),
                self.path.display()
            ))
        };
        let conn = open_for_reading(path).map_err(|_| changed())?;
        conn.execute_batch("BEGIN").map_err(fail(self.context))?;
        match full_token(&conn) {
            Ok(now) if now.as_deref().unwrap_or_default() == token => Ok(conn),
            _ => Err(changed()),
        }
    }

    /// Dónde va a quedar. Si ya hay un archivo, comprueba que se pueda sustituir: que sea del
    /// mismo tipo y que nadie esté a la mitad de guardarlo.
    fn target(&self) -> Result<PathBuf, StoreFailure> {
        if std::fs::symlink_metadata(self.path).is_err() {
            return Ok(self.path.to_path_buf());
        }
        if !self.replace {
            return Err(self.no(format!("ya hay un archivo en {}", self.path.display())));
        }
        let target = real(self.path).map_err(|e| self.no(e))?;
        let meta = std::fs::metadata(&target).map_err(|e| self.no(e))?;
        if meta.is_dir() {
            return Err(self.no(format!("{} es una carpeta", target.display())));
        }
        if meta.permissions().readonly() {
            return Err(self.no(format!("{} es de solo lectura", target.display())));
        }
        // Si alguien está guardando en él, se dice antes de leerlo y de escribir nada.
        crate::place::free(&target).map_err(|e| self.no(e))?;
        if meta.len() > 0 {
            // Al abrirlo, SQLite termina de deshacer un guardado que se hubiera cortado.
            check_identity(&open_for_reading(&target)?, self.kind)?;
        }
        Ok(target)
    }

    /// Lee lo que se escribió, con la estructura y los bytes de cada documento.
    fn verify(&self, path: &Path, catalog: &Catalog, w: &Writing<'_>) -> Result<(), StoreFailure> {
        let conn = open_for_reading(path)?;
        check_integrity(&conn)?;
        verify_schema(&conn, self.kind)?;
        verify_data(&conn)?;
        compare_marks(&conn, catalog);
        for (id, noted, expected) in &w.written {
            let mut hash = Hasher::default();
            let from = InFile::new(path, *id, noted);
            match copy_watched(self.control, &mut hash, |out| from.copy_to(out).map(drop)) {
                Ok(()) if hash.finish() == *expected => {}
                Err(CopyError::Canceled) => return Err(StoreFailure(CANCELED_TEXT.into())),
                _ => return Err(self.no("un documento no quedó igual en el archivo nuevo")),
            }
        }
        Ok(())
    }
}

/// Un guardado en su lugar: nada se cambia si el usuario alcanzó a cancelar.
pub(crate) fn last_moment(control: &Control) -> Result<(), StoreFailure> {
    control.commit().map_err(|_| StoreFailure(CANCELED_TEXT.into()))
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::Arc;
    use std::time::Duration;

    use neodapus_app::{Command, ProjectDocument, ProjectStore, Session};
    use neodapus_domain::{Attachment, AttachmentBlob, AttachmentOwner, Supplier};

    use super::*;
    use crate::SqliteStore;
    use crate::testkit::*;
    use crate::tests_conflict::pdf;

    /// Una obra guardada y un respaldo idéntico.
    fn project_and_copy() -> (tempfile::TempDir, PathBuf, PathBuf, ProjectDocument) {
        let dir = tempfile::tempdir().unwrap();
        let (own, copy) = (dir.path().join("Obra.neodapus"), dir.path().join("Respaldo.neodapus"));
        let doc = project(rich_catalog(FileKind::Project));
        SqliteStore.save(&own, &doc).unwrap();
        SqliteStore.backup(&own, &copy).unwrap();
        let doc = SqliteStore.load(&own).unwrap();
        (dir, own, copy, doc)
    }

    /// Un documento que, mientras se lee para escribirlo, hace que otra sesión guarde la obra.
    #[derive(Debug)]
    struct AnotherSaves(PathBuf);

    impl StoredContent for AnotherSaves {
        fn copy_to(&self, out: &mut dyn io::Write) -> io::Result<u64> {
            let base = crate::tests_in_place::open(&self.0);
            let mut theirs = base.doc.clone();
            theirs.catalog.suppliers.add(Supplier::new("AJENO")).unwrap();
            SqliteStore.save_changes(&self.0, Some(&base), &theirs).unwrap();
            out.write_all(b"%PDF")?;
            Ok(4)
        }
    }

    /// Otra sesión guarda la obra entre la comprobación y la escritura: el respaldo no se toca.
    #[test]
    fn a_project_that_changes_while_its_copy_is_written_stops_it() {
        let (dir, own, copy, mut doc) = project_and_copy();
        let token = SqliteStore.save_token(&own).unwrap();
        let mut hash = Hasher::default();
        io::Write::write_all(&mut hash, b"%PDF").unwrap();
        let data = AttachmentBlob::stored(4, 4, Arc::new(AnotherSaves(own.clone())));
        let owner = AttachmentOwner::Supplier(doc.catalog.suppliers.all()[0].id);
        let a = pdf(owner);
        doc.catalog.attachments.add(Attachment { data, hash: hash.finish(), ..a }).unwrap();
        let kept = std::fs::read(&copy).unwrap();
        let e = SqliteStore.save_over_copy(&copy, &own, &token, &doc, &Control::new()).unwrap_err().0;
        assert!(e.contains("cambió mientras se guardaba") && e.contains("con un nombre nuevo"), "{e}");
        assert_eq!(std::fs::read(&copy).unwrap(), kept, "el respaldo queda igual");
        let now = SqliteStore.load(&own).unwrap();
        assert!(now.catalog.suppliers.all().iter().any(|s| s.name == "AJENO"), "lo de la otra sesión sigue");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2, "no quedan archivos de paso");
    }

    /// Otra sesión está a la mitad de guardar la obra y no se puede leer: tampoco se toca el respaldo.
    #[test]
    fn a_project_that_cannot_be_read_now_does_not_let_its_copy_be_replaced() {
        let (_dir, own, copy, _) = project_and_copy();
        let mut s = Session::open(&SqliteStore, &own).unwrap();
        s.execute(Command::AddSupplier(Box::new(Supplier::new("MÍO")))).unwrap();
        let kept = std::fs::read(&copy).unwrap();
        let other = conn(&own);
        other.execute_batch("BEGIN EXCLUSIVE").unwrap();
        let e = s.save_as(&SqliteStore, &copy).unwrap_err().to_string();
        assert!(e.contains("no se pudo leer") && e.contains("misma obra"), "{e}");
        assert!(s.is_dirty() && std::fs::read(&copy).unwrap() == kept);
        other.execute_batch("ROLLBACK").unwrap();
        s.save_as(&SqliteStore, &copy).unwrap();
        assert!(!s.is_dirty());
    }

    /// Mientras el archivo toma su lugar, nadie puede guardar en la obra; después sí.
    #[test]
    fn the_project_cannot_change_while_the_copy_takes_its_place() {
        let (_dir, own, copy, _) = project_and_copy();
        let token = SqliteStore.save_token(&own).unwrap();
        let control = Control::new();
        let kind = FileKind::Project;
        let new = NewFile { path: &copy, kind, replace: true, unchanged: None, context: "prueba", control: &control };
        assert!(new.hold(&own, "otra/marca").is_err());
        let held = new.hold(&own, &token).unwrap();
        let other = conn(&own);
        other.busy_timeout(Duration::from_millis(50)).unwrap();
        let change = || other.execute("UPDATE app_meta SET value = 'x' WHERE key = 'save_token'", []);
        assert!(change().unwrap_err().to_string().contains("locked"));
        drop(held);
        assert_eq!(change().unwrap(), 1);
        assert!(new.hold(&own, &token).is_err(), "ya es otro guardado");
    }

    /// Lo mismo en el guardado completo: la obra sigue sujeta en el último paso, justo antes de poner
    /// el archivo en su lugar, y se suelta al terminar.
    #[test]
    fn the_project_is_held_until_the_copy_is_in_its_place() {
        let (_dir, own, copy, doc) = project_and_copy();
        let token = SqliteStore.save_token(&own).unwrap();
        let (own2, copy2, kept) = (own.clone(), copy.clone(), std::fs::read(&copy).unwrap());
        let seen = std::rc::Rc::new(std::cell::Cell::new(false));
        let done = seen.clone();
        fault::testing::at(33, move || {
            assert!(std::fs::read(&copy2).unwrap() == kept, "todavía no toma su lugar");
            let other = conn(&own2);
            other.busy_timeout(Duration::from_millis(50)).unwrap();
            let e = other.execute("UPDATE app_meta SET value = 'x' WHERE key = 'save_token'", []).unwrap_err();
            assert!(e.to_string().contains("locked"), "{e}");
            done.set(true);
        });
        SqliteStore.save_over_copy(&copy, &own, &token, &doc, &Control::new()).unwrap();
        assert!(seen.get(), "pasó por ese paso");
        let other = conn(&own);
        other.busy_timeout(Duration::from_millis(50)).unwrap();
        other.execute("UPDATE app_meta SET value = 'x' WHERE key = 'save_token'", []).unwrap();
    }
}
