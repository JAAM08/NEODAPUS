//! Escribir un archivo completo: «Guardar como», una obra nueva o una biblioteca nueva.
//!
//! Se arma y se comprueba un archivo temporal en la misma carpeta, y solo al final toma su
//! nombre (`docs/DISEÑO_M1.2.md` §5.12, RN‑72). Si algo falla o se cancela, el archivo que
//! hubiera ahí queda idéntico y no aparece ninguno nuevo. El archivo nuevo tampoco lleva lo
//! que el anterior guardaba en su espacio libre.

use std::path::{Path, PathBuf};

use neodapus_app::StoreFailure;
use neodapus_app::attachments::{Hasher, Staged, place_file};
use neodapus_app::task::{CANCELED_TEXT, Control, CopyError, copy_watched};
use neodapus_domain::{Catalog, FileKind, StoredContent};
use rusqlite::{Transaction, TransactionBehavior};

use crate::catalog_schema::{verify_data, verify_schema};
use crate::catalog_write::compare_marks;
use crate::connection::{open_for_reading, open_rw};
use crate::fault;
use crate::migrations::{Unstated, Upgrade, migrate};
use crate::sqlite::{check_identity, check_integrity, fail, new_token, write_token};
use crate::stored::{InFile, Writing, now_in};

pub(crate) struct NewFile<'a> {
    pub path: &'a Path,
    pub kind: FileKind,
    /// Sustituir el que haya. Sin esto, uno que ya exista es un error.
    pub replace: bool,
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
        self.control.commit().map_err(|_| StoreFailure(CANCELED_TEXT.into()))?;
        place_file(staged.path(), &target, self.replace).map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => self.no(format!("ya hay un archivo en {}", self.path.display())),
            _ => self.no(format!("no se pudo poner el archivo en {}: {e}", self.path.display())),
        })?;
        now_in(self.path, catalog.attachments.all().iter());
        Ok(Written { rows, token, notices: w.notices() })
    }

    /// Dónde va a quedar. Si ya hay un archivo, comprueba que se pueda sustituir: que sea del
    /// mismo tipo y que nadie esté a la mitad de guardarlo.
    fn target(&self) -> Result<PathBuf, StoreFailure> {
        let Ok(m) = std::fs::symlink_metadata(self.path) else { return Ok(self.path.to_path_buf()) };
        if !self.replace {
            return Err(self.no(format!("ya hay un archivo en {}", self.path.display())));
        }
        let target = if m.is_symlink() { std::fs::canonicalize(self.path) } else { Ok(self.path.to_path_buf()) };
        let target = target.map_err(|e| self.no(e))?;
        let meta = std::fs::metadata(&target).map_err(|e| self.no(e))?;
        if meta.is_dir() {
            return Err(self.no(format!("{} es una carpeta", target.display())));
        }
        if meta.permissions().readonly() {
            return Err(self.no(format!("{} es de solo lectura", target.display())));
        }
        if meta.len() > 0 {
            // Al abrirlo, SQLite termina de deshacer un guardado que se hubiera cortado.
            check_identity(&open_for_reading(&target)?, self.kind)?;
        }
        // Un diario que quedara a su lado se aplicaría sobre el archivo nuevo.
        for suffix in ["-journal", "-wal"] {
            let mut side = target.as_os_str().to_os_string();
            side.push(suffix);
            if std::fs::metadata(PathBuf::from(side)).is_ok_and(|m| m.len() > 0) {
                return Err(self.no(format!("otro programa está guardando en {}", target.display())));
            }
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
