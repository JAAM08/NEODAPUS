//! Archivo de biblioteca de referencia (`.neodapuslib`): el mismo esquema de
//! catálogo que la obra, sin hoja, versiones ni datos de una obra
//! (`docs/DISEÑO_M1.2.md` §4.2 y §8.5).
//!
//! Buscar en ellas, copiar y registrarlas es de `neodapus-app` (M1.2.6), por el puerto
//! [`LibraryStore`].

use std::path::Path;

use neodapus_app::attachments::opening_notices;
use neodapus_app::task::Control;
use neodapus_app::{LibraryDocument, LibraryIdentity, LibraryStore, SaveReport, StoreFailure};

pub use neodapus_app::OpenedLibrary;
use neodapus_domain::{FileKind, LibraryInfo};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

use crate::catalog_read::read_catalog;
use crate::catalog_schema::{create_triggers, drop_triggers, verify_data, verify_schema};
use crate::catalog_write::{compare_marks, write_all, write_changes};
use crate::conflict;
use crate::connection::{open_for_reading, open_rw};
use crate::fault;
use crate::migrations::{Upgrade, catalog_since, migrate};
use crate::new_file::{NewFile, last_moment};
use crate::sqlite::{
    WriteMode, backup_file, check_identity, clear_file, fail, full_token, meta, new_token, open_checked,
    write_identity, write_mode, write_token,
};
use crate::stored::{Writing, now_in};

const KIND: FileKind = FileKind::Library;
const CONTEXT: &str = "no se pudo guardar la biblioteca";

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

pub(crate) fn read_info(conn: &Connection) -> Result<LibraryInfo, StoreFailure> {
    let text = |key| meta(conn, key).map(Option::unwrap_or_default);
    Ok(LibraryInfo { name: text("library_name")?, description: text("library_description")? })
}

impl SqliteLibraryStore {
    pub fn open(&self, path: &Path) -> Result<OpenedLibrary, StoreFailure> {
        let mut up = Upgrade::default();
        let conn = open_checked(path, KIND, &mut up)?;
        let info = read_info(&conn)?;
        let file_uid = meta(&conn, "file_uid")?.unwrap_or_default();
        let token =
            full_token(&conn)?.ok_or_else(|| StoreFailure("el archivo no contiene datos de una biblioteca".into()))?;
        let catalog = read_catalog(&conn, KIND, path)?;
        up.notices.extend(opening_notices(&catalog, KIND));
        Ok(OpenedLibrary { doc: LibraryDocument { info, catalog }, file_uid, token, notices: up.notices })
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
        self.save_impl(path, base, doc, true, &Control::new())
    }

    fn save_impl(
        &self,
        path: &Path,
        base: Option<&OpenedLibrary>,
        doc: &LibraryDocument,
        replace: bool,
        control: &Control,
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
        let Some(base) = base else {
            let new = NewFile { path, kind: KIND, replace, unchanged: None, context: CONTEXT, control };
            let w = new.write(&doc.catalog, |tx, token, w| write_whole(tx, doc, token, w))?;
            return Ok(SaveReport { incremental: false, rows_written: w.rows, token: w.token, notices: w.notices });
        };
        let mut conn = open_rw(path)?;
        check_identity(&conn, KIND)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(fail("no se pudo iniciar la transacción"))?;
        let blank = conflict::is_blank(&tx)?;
        let applied = migrate(&tx, KIND, &mut Upgrade::default())?;
        tx.pragma_update(None, "application_id", crate::LIBRARY_APPLICATION_ID).map_err(fail("configuración"))?;
        let disk =
            conflict::OnDisk { token: full_token(&tx)?, blank, migrated: applied.contains(&catalog_since(KIND)) };
        // Igual que en la obra: nada que otra sesión haya cambiado se pierde.
        let known = conflict::Known::Library(&base.doc.info, &base.doc.catalog);
        conflict::check(&tx, path, &disk, &base.token, known, conflict::Chosen::No, CONTEXT)?;
        let mode = write_mode(disk.token.as_deref(), &base.token, disk.migrated);
        let token = new_token();
        let mut w = Writing::new(control, &doc.catalog);
        let rows = if mode == WriteMode::Replace {
            clear_file(&tx, KIND).map_err(fail(CONTEXT))?;
            let rows = write_whole(&tx, doc, &token, &mut w)?;
            // El archivo quedó vacío por fuera: sigue siendo la misma biblioteca y las
            // ligas de las obras la reconocen.
            tx.execute("UPDATE app_meta SET value = ?1 WHERE key = 'file_uid'", [&base.file_uid])
                .map_err(fail(CONTEXT))?;
            verify_schema(&tx, KIND)?;
            verify_data(&tx)?;
            rows
        } else {
            verify_schema(&tx, KIND)?;
            verify_data(&tx)?;
            write_info(&tx, &doc.info).map_err(fail(CONTEXT))?;
            write_changes(&tx, &base.doc.catalog, &doc.catalog, &mut w).map_err(|e| e.into_failure(CONTEXT))?
        };
        let token = write_token(&tx, &token, CONTEXT)?;
        fault::check(30).map_err(fail(CONTEXT))?;
        last_moment(control)?;
        tx.commit().map_err(fail("no se pudo confirmar el guardado"))?;
        // Ya está guardado: desde aquí nada es un error del guardado.
        fault::check(32).map_err(fail(CONTEXT))?;
        compare_marks(&conn, &doc.catalog);
        now_in(path, doc.catalog.attachments.all().iter().filter(|a| w.has(a.id)));
        let incremental = mode == WriteMode::Changes;
        Ok(SaveReport { incremental, rows_written: rows, token, notices: w.notices() })
    }
}

/// Escribe la biblioteca completa en tablas vacías y sin triggers.
fn write_whole(
    tx: &Transaction<'_>,
    doc: &LibraryDocument,
    token: &str,
    w: &mut Writing<'_>,
) -> Result<usize, StoreFailure> {
    drop_triggers(tx).map_err(fail(CONTEXT))?;
    write_identity(tx, KIND, token).map_err(fail(CONTEXT))?;
    let rows = write_all(tx, &doc.catalog, w).map_err(|e| e.into_failure(CONTEXT))?;
    create_triggers(tx, KIND).map_err(fail(CONTEXT))?;
    write_info(tx, &doc.info).map_err(fail(CONTEXT))?;
    Ok(rows)
}

impl LibraryStore for SqliteLibraryStore {
    fn open(&self, path: &Path) -> Result<OpenedLibrary, StoreFailure> {
        Self::open(self, path)
    }

    fn identity(&self, path: &Path) -> Result<LibraryIdentity, StoreFailure> {
        if !path.is_file() {
            return Err(StoreFailure(format!("no existe el archivo {}", path.display())));
        }
        let conn = open_for_reading(path)?;
        conn.execute_batch("BEGIN").map_err(fail("no se pudo leer el archivo"))?;
        check_identity(&conn, KIND)?;
        let empty = || StoreFailure("el archivo no contiene datos de una biblioteca".into());
        // Un archivo vacío pasa la revisión de tipo, pero no tiene ni tablas.
        let tables: i64 = conn
            .query_row("SELECT count(*) FROM sqlite_master WHERE name = 'app_meta'", [], |r| r.get(0))
            .map_err(fail("lectura"))?;
        if tables == 0 {
            return Err(empty());
        }
        let resources: i64 =
            conn.query_row("SELECT count(*) FROM resource", [], |r| r.get(0)).map_err(fail("lectura"))?;
        Ok(LibraryIdentity {
            file_uid: meta(&conn, "file_uid")?.filter(|u| neodapus_domain::is_uuid_v4(u)).ok_or_else(empty)?,
            info: read_info(&conn)?,
            token: full_token(&conn)?.ok_or_else(empty)?,
            resources: usize::try_from(resources).unwrap_or_default(),
        })
    }

    fn create_watched(
        &self,
        path: &Path,
        doc: &LibraryDocument,
        control: &Control,
    ) -> Result<OpenedLibrary, StoreFailure> {
        // Nunca sustituye un archivo, ni si aparece en este momento.
        let report = self.save_impl(path, None, doc, false, control)?;
        let opened = Self::open(self, path)?;
        // Los documentos son los mismos de la sesión, para que Ctrl+Z los siga encontrando.
        Ok(OpenedLibrary { notices: report.notices, doc: doc.clone(), ..opened })
    }

    fn save_watched(
        &self,
        path: &Path,
        base: &OpenedLibrary,
        doc: &LibraryDocument,
        control: &Control,
    ) -> Result<OpenedLibrary, StoreFailure> {
        // Sin esta revisión, SQLite crearía uno nuevo en su lugar.
        if !path.is_file() {
            return Err(StoreFailure(format!("{CONTEXT}: ya no está el archivo {}", path.display())));
        }
        let report = self.save_impl(path, Some(base), doc, true, control)?;
        Ok(OpenedLibrary {
            doc: doc.clone(),
            file_uid: base.file_uid.clone(),
            token: report.token,
            notices: report.notices,
        })
    }

    fn backup(&self, source: &Path, destination: &Path, control: &Control) -> Result<(), StoreFailure> {
        backup_file(source, destination, KIND, control)
    }
}
