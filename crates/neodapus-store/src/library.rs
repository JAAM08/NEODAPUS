//! Archivo de biblioteca de referencia (`.neodapuslib`): el mismo esquema de
//! catálogo que la obra, sin hoja, versiones ni datos de una obra
//! (`docs/DISEÑO_M1.2.md` §4.2 y §8.5).
//!
//! M1.2.1 entrega el archivo (crear, leer, guardar en sitio y distinguirlo de
//! una obra). Buscar, copiar y registrar bibliotecas es de M1.2.6.

use std::path::Path;

use neodapus_app::{LibraryDocument, SaveReport, StoreFailure};
use neodapus_domain::{FileKind, LibraryInfo};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

use crate::catalog_read::read_catalog;
use crate::catalog_schema::{create_triggers, verify_data, verify_schema};
use crate::catalog_write::{compare_marks, write_all, write_changes};
use crate::conflict;
use crate::connection::open_rw;
use crate::migrations::migrate;
use crate::sqlite::{
    WriteMode, check_identity, clear_file, fail, full_token, meta, new_token, open_checked, write_identity, write_mode,
};

const KIND: FileKind = FileKind::Library;
const CONTEXT: &str = "no se pudo guardar la biblioteca";

/// Biblioteca leída, con su identidad, su marca de guardado y los avisos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedLibrary {
    pub doc: LibraryDocument,
    /// UUID del archivo; con él la obra recuerda de dónde copió un recurso.
    pub file_uid: String,
    pub token: String,
    pub notices: Vec<String>,
}

/// Almacén de bibliotecas en archivos SQLite.
#[derive(Clone, Copy, Debug, Default)]
pub struct SqliteLibraryStore;

fn write_info(tx: &Transaction<'_>, info: &LibraryInfo) -> rusqlite::Result<()> {
    for (key, value) in [("library_name", &info.name), ("library_description", &info.description)] {
        tx.execute(
            "INSERT INTO app_meta (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
    }
    Ok(())
}

fn read_info(conn: &Connection) -> Result<LibraryInfo, StoreFailure> {
    let text = |key| meta(conn, key).map(Option::unwrap_or_default);
    Ok(LibraryInfo { name: text("library_name")?, description: text("library_description")? })
}

impl SqliteLibraryStore {
    pub fn open(&self, path: &Path) -> Result<OpenedLibrary, StoreFailure> {
        let mut notices = Vec::new();
        let conn = open_checked(path, KIND, &mut notices)?;
        let info = read_info(&conn)?;
        let file_uid = meta(&conn, "file_uid")?.unwrap_or_default();
        let token =
            full_token(&conn)?.ok_or_else(|| StoreFailure("el archivo no contiene datos de una biblioteca".into()))?;
        let catalog = read_catalog(&conn, KIND)?;
        Ok(OpenedLibrary { doc: LibraryDocument { info, catalog }, file_uid, token, notices })
    }

    /// Guarda la biblioteca. Con `base` (lo que se leyó) escribe solo los cambios;
    /// sin ella, el contenido completo en un archivo nuevo o en lugar del que haya.
    /// Si otra sesión la cambió después de leer `base`, no guarda nada.
    pub fn save(
        &self,
        path: &Path,
        base: Option<&OpenedLibrary>,
        doc: &LibraryDocument,
    ) -> Result<SaveReport, StoreFailure> {
        doc.catalog.check().map_err(|e| StoreFailure(format!("{CONTEXT}: {e}")))?;
        if let Some(r) = doc.catalog.resources.all().iter().find(|r| r.origin.is_some()) {
            return Err(StoreFailure(format!(
                "{CONTEXT}: «{}» trae liga de origen, que solo existe en una obra",
                r.code
            )));
        }
        if !doc.catalog.resources.legacy_duplicates().is_empty() {
            return Err(StoreFailure(format!("{CONTEXT}: una biblioteca no admite claves repetidas")));
        }
        let mut conn = open_rw(path)?;
        check_identity(&conn, KIND)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(fail("no se pudo iniciar la transacción"))?;
        let applied = migrate(&tx, KIND, &mut Vec::new())?;
        tx.pragma_update(None, "application_id", crate::LIBRARY_APPLICATION_ID).map_err(fail("configuración"))?;
        let on_disk = full_token(&tx)?;
        // Igual que en la obra: nada que otra sesión haya cambiado se pierde.
        if let Some(b) = base {
            let known = conflict::Known { token: &b.token, catalog: &b.doc.catalog };
            conflict::check(&tx, KIND, on_disk.as_deref(), known, !applied.is_empty(), CONTEXT)?;
            if on_disk.is_some() && read_info(&tx)? != b.doc.info {
                return Err(conflict::conflict(CONTEXT, &["nombre o descripción de la biblioteca".to_string()]));
            }
        }
        let mode = write_mode(on_disk.as_deref(), base.map(|b| b.token.as_str()), !applied.is_empty());
        let token = new_token();
        let rows = if mode == WriteMode::Replace {
            clear_file(&tx, KIND).map_err(fail(CONTEXT))?;
            write_identity(&tx, KIND, &token).map_err(fail(CONTEXT))?;
            let rows = write_all(&tx, &doc.catalog).map_err(|e| e.into_failure(CONTEXT))?;
            create_triggers(&tx, KIND).map_err(fail(CONTEXT))?;
            verify_schema(&tx, KIND)?;
            verify_data(&tx)?;
            rows
        } else {
            verify_schema(&tx, KIND)?;
            verify_data(&tx)?;
            let known =
                base.map(|b| &b.doc.catalog).ok_or_else(|| StoreFailure(format!("{CONTEXT}: falta la base")))?;
            write_changes(&tx, known, &doc.catalog).map_err(|e| e.into_failure(CONTEXT))?
        };
        write_info(&tx, &doc.info).map_err(fail(CONTEXT))?;
        tx.execute("UPDATE app_meta SET value = ?1 WHERE key = 'save_token'", [&token]).map_err(fail(CONTEXT))?;
        let token = full_token(&tx)?.unwrap_or_default();
        tx.commit().map_err(fail("no se pudo confirmar el guardado"))?;
        compare_marks(&conn, &doc.catalog);
        Ok(SaveReport { incremental: mode == WriteMode::Changes, rows_written: rows, token })
    }
}
