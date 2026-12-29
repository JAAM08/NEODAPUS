//! El contenido de los documentos en el archivo: se lee solo cuando se pide, por partes, y
//! se escribe al agregarlo (`docs/DISEÑO_M1.2.md` §5.12).

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use neodapus_app::attachments::{Hasher, owner_label, shown_name};
use neodapus_app::task::{CANCELED_TEXT, Control, CopyError, copy_watched};
use neodapus_domain::attachments::PIECE;
use neodapus_domain::{Attachment, Catalog, HASH_ALGORITHM, StoredContent};
use rusqlite::{MAIN_DB, OptionalExtension, Transaction, params};

use crate::catalog_write::SaveError;
use crate::connection::open_for_reading;
use crate::fault;
use crate::sqlite::id_to_sql;

/// El archivo está y el documento ya no.
const GONE: &str = "ya no está en el archivo; quizá otra sesión lo quitó";

/// Un contenido en una obra o biblioteca. Cada lectura abre el archivo y lo cierra.
#[derive(Debug)]
pub(crate) struct InFile {
    path: PathBuf,
    id: i64,
    /// La huella anotada en su ficha. Si la del archivo es otra, ese archivo ya no tiene este
    /// documento: lo cambiaron por otra obra o alguien lo quitó.
    hash: String,
}

impl InFile {
    pub(crate) fn new(path: &Path, id: i64, hash: &str) -> Self {
        Self { path: path.to_path_buf(), id, hash: hash.to_string() }
    }
}

impl StoredContent for InFile {
    fn copy_to(&self, out: &mut dyn Write) -> io::Result<u64> {
        let failed = |e: rusqlite::Error| io::Error::other(e.to_string());
        let gone = |what: String| io::Error::new(io::ErrorKind::NotFound, what);
        if !self.path.is_file() {
            return Err(gone(format!(
                "ya no está el archivo {}, donde se guarda. Regréselo a su lugar y vuelva a intentarlo o, si lo movió, \
                 elíjalo en «Guardar como». Si ya no existe, quite sus documentos y use «Guardar como»: lo demás sí se guarda",
                self.path.display()
            )));
        }
        let conn = open_for_reading(&self.path).map_err(|e| io::Error::other(e.0))?;
        conn.execute_batch("BEGIN").map_err(failed)?;
        let sql = "SELECT a.hash FROM attachment a JOIN attachment_blob b ON b.attachment_id = a.id WHERE a.id = ?1";
        let hash: Option<String> = conn.query_row(sql, [self.id], |r| r.get(0)).optional().map_err(failed)?;
        if hash.as_ref() != Some(&self.hash) {
            return Err(gone(GONE.into()));
        }
        let blob = conn.blob_open(MAIN_DB, "attachment_blob", "data", self.id, true).map_err(failed)?;
        let (len, mut at) = (blob.len(), 0);
        let mut buf = vec![0; PIECE.min(len)];
        while at < len {
            fault::reading(self.id, at)?;
            let n = blob.read_at(&mut buf, at).map_err(failed)?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])?;
            at += n;
        }
        Ok(at as u64)
    }
}

/// Lo que acompaña a la escritura de un catálogo: a quién avisar y de qué.
pub(crate) struct Writing<'a> {
    pub control: &'a Control,
    /// Para decir de quién es un documento.
    pub catalog: &'a Catalog,
    /// Documentos que se escribieron con los bytes que tienen, que no son los de su huella.
    pub altered: Vec<String>,
    /// Identificador, huella anotada y huella de los bytes que se escribieron.
    pub written: Vec<(i64, String, String)>,
}

impl<'a> Writing<'a> {
    pub fn new(control: &'a Control, catalog: &'a Catalog) -> Self {
        Self { control, catalog, altered: Vec::new(), written: Vec::new() }
    }

    fn label(&self, a: &Attachment) -> String {
        format!("{} ({})", shown_name(&a.file_name), owner_label(self.catalog, a.owner))
    }

    /// Qué hacer cuando otra sesión quitó documentos: sin ellos, lo demás sí se guarda. Los nombra
    /// todos, para no descubrirlos de uno en uno.
    fn way_out(&self, e: &io::Error) -> String {
        if e.to_string() != GONE {
            return String::new();
        }
        let gone = |a: &&Attachment| a.data.copy_to(&mut Closed).is_err_and(|e| e.to_string() == GONE);
        let names: Vec<_> =
            self.catalog.attachments.all().iter().filter(gone).map(|a| shown_name(&a.file_name)).collect();
        format!(
            ". Quite aquí ({}) y guarde otra vez: lo demás sí se guarda. Si lo necesita, búsquelo en \
             un respaldo",
            names.join(", ")
        )
    }

    /// Escribe el contenido de un documento cuya ficha ya está. Lo lleva con los bytes que
    /// tiene, también si está alterado; si no se puede leer, no se escribe nada de nada.
    pub fn put(&mut self, tx: &Transaction<'_>, a: &Attachment) -> Result<usize, SaveError> {
        let mut bytes = Vec::with_capacity(usize::try_from(a.data.len()).unwrap_or_default());
        copy_watched(self.control, &mut bytes, |w| a.data.copy_to(w)).map_err(|e| match e {
            CopyError::Canceled => SaveError::Rule(CANCELED_TEXT.into()),
            CopyError::Read(e) | CopyError::Write(e) => {
                SaveError::Rule(format!("no se pudo leer el documento {}: {e}{}", self.label(a), self.way_out(&e)))
            }
        })?;
        let mut hash = Hasher::default();
        let _ = hash.write_all(&bytes);
        let hash = hash.finish();
        if a.data.size() != a.data.len() || a.hash_algorithm != HASH_ALGORITHM || hash != a.hash {
            self.altered.push(self.label(a));
        }
        let id = id_to_sql(a.id)?;
        self.written.push((id, a.hash.clone(), hash));
        fault::writing(&mut bytes);
        fault::check(12)?;
        let sql = "INSERT INTO attachment_blob (attachment_id, data) VALUES (?1, ?2)";
        Ok(tx.prepare_cached(sql)?.execute(params![id, bytes])?)
    }

    /// `true` si se escribió el contenido de ese documento.
    pub fn has(&self, id: u64) -> bool {
        self.written.iter().any(|(x, ..)| u64::try_from(*x) == Ok(id))
    }

    /// Lo que se le dice al usuario de los alterados.
    pub fn notices(self) -> Vec<String> {
        self.altered
            .iter()
            .map(|x| format!("El documento {x} está alterado: se guardó con los bytes que tiene."))
            .collect()
    }
}

/// No recibe nada: con él, leer un documento solo dice si se puede empezar.
struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Después de escribir, los documentos se leen de `path`, también los que Ctrl+Z regrese.
pub(crate) fn now_in(path: &Path, documents: impl Iterator<Item = impl std::borrow::Borrow<Attachment>>) {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    for a in documents {
        let a = a.borrow();
        if let Ok(id) = id_to_sql(a.id) {
            a.data.moved_to(Arc::new(InFile::new(&path, id, &a.hash)));
        }
    }
}
