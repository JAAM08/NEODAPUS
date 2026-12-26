//! Leer una obra o una biblioteca para buscar en ella y copiar de ella, sin abrirla ni
//! cambiarla (M1.2.6).

use std::path::Path;
use std::time::UNIX_EPOCH;

use neodapus_app::sources::{SourceFile, SourceStore};
use neodapus_app::{ProjectStore, StoreFailure};
use neodapus_domain::FileKind;

use crate::connection::open_for_reading;
use crate::sqlite::{fail, full_token, meta};
use crate::{SqliteLibraryStore, SqliteStore, file_kind};

/// Lector de los archivos en que se busca.
#[derive(Clone, Copy, Debug, Default)]
pub struct SqliteSourceStore;

impl SourceStore for SqliteSourceStore {
    fn read_source(&self, path: &Path) -> Result<SourceFile, StoreFailure> {
        // La marca se toma antes de leer: si alguien guarda en medio, después no coincide y
        // se vuelve a leer.
        let mark = self.mark(path)?;
        Ok(if file_kind(path)? == Some(FileKind::Library) {
            let o = SqliteLibraryStore.open(path)?;
            SourceFile::of_library(path, o.file_uid, &o.doc, mark)
        } else {
            let peek = SqliteStore.peek(path)?;
            let has_currency = peek.currencies().is_some();
            SourceFile::of_project(path, peek.into_doc(), has_currency, mark)
        })
    }

    fn mark(&self, path: &Path) -> Result<String, StoreFailure> {
        if !path.is_file() {
            return Err(StoreFailure(format!("no existe el archivo {}", path.display())));
        }
        let conn = open_for_reading(path)?;
        let tables: i64 = conn
            .query_row("SELECT count(*) FROM sqlite_master WHERE name = 'app_meta'", [], |r| r.get(0))
            .map_err(fail("lectura"))?;
        if tables > 0
            && meta(&conn, "save_token")?.is_some()
            && let Some(t) = full_token(&conn)?
        {
            return Ok(t);
        }
        // Una obra anterior a M1.1 no lleva marca: se usan su tamaño y su fecha.
        let m = std::fs::metadata(path).map_err(|e| StoreFailure(format!("no se pudo leer el archivo: {e}")))?;
        let when = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).unwrap_or_default();
        Ok(format!("{}-{}", m.len(), when.as_nanos()))
    }
}
