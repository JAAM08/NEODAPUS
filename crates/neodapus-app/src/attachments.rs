//! Documentos adjuntos: agregarlos, comprobar su huella, guardar una copia y la carpeta
//! privada donde viven mientras no se guardan (RN‑56 a RN‑63 y `docs/DISEÑO_M1.2.md` §5.12).
//!
//! Los mensajes de un documento dañado dicen qué se encontró, no quién lo cambió: eso no se
//! puede saber.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use neodapus_domain::attachments::{MAX_FILE_NAME_CHARS, PIECE, check_file_name, last_component, size_text};
use neodapus_domain::check::is_invisible;
use neodapus_domain::{
    ATTACHMENTS_WARNING, Attachment, AttachmentBlob, AttachmentOwner, Catalog, DomainError, FileKind, HASH_ALGORITHM,
    MAX_ATTACHMENT_BYTES, MAX_ATTACHMENTS_TOTAL, ResourceStatus, StoredContent,
};
use sha2::{Digest, Sha256};

use crate::document_type::{self, DocumentType};
use crate::error::AppError;
use crate::task::{CANCELED_TEXT, Control, CopyError, copy_watched};

// ---------------------------------------------------------------- huella

/// Calcula una huella SHA‑256 mientras se le escribe.
#[derive(Default)]
pub struct Hasher(Sha256);

impl Hasher {
    /// La huella, en hexadecimal y minúsculas, como se guarda.
    pub fn finish(self) -> String {
        self.0.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}

impl Write for Hasher {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.update(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Hasher::default();
    h.0.update(bytes);
    h.finish()
}

/// Escribe en dos lados a la vez.
struct Both<'a>(&'a mut dyn Write, &'a mut dyn Write);

impl Write for Both<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write_all(buf)?;
        self.1.write_all(buf)?;
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()?;
        self.1.flush()
    }
}

// ---------------------------------------------------------------- estado de un documento

/// Lo que impide usar un documento que está en la lista.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Damage {
    /// Mide otra cosa que lo anotado.
    Size { registered: u64, actual: u64 },
    /// Mide lo mismo y su huella es otra.
    Altered,
    /// El sistema dio un error al leerlo. Se puede volver a intentar.
    Unreadable(String),
    /// Su nombre o su tipo no se admiten: lo puso otro programa.
    Refused(String),
}

impl Damage {
    /// `true` si el contenido se leyó y no es de confiar.
    pub fn is_altered(&self) -> bool {
        matches!(self, Self::Size { .. } | Self::Altered)
    }

    /// El mensaje completo para el usuario.
    pub fn message(&self, file_name: &str, place: FileKind) -> String {
        let place = match place {
            FileKind::Project => "la obra",
            FileKind::Library => "la biblioteca",
        };
        let file_name = shown_name(file_name);
        let rest = format!("El documento no se abrirá. El resto de {place} permanece disponible");
        match self {
            Self::Size { registered, actual } => {
                let (mut a, mut b) = (size_text(*actual), size_text(*registered));
                if a == b {
                    (a, b) = (format!("{actual} bytes"), format!("{registered} bytes"));
                }
                format!("El tamaño de {file_name} no coincide con el registrado ({a} en vez de {b}). {rest}")
            }
            Self::Altered => format!("El contenido de {file_name} no coincide con su huella registrada. {rest}"),
            Self::Unreadable(why) => format!(
                "No se pudo leer {file_name} del archivo de {place} ({why}). Revise que el disco siga conectado"
            ),
            Self::Refused(why) => format!("{file_name} no se puede usar: {why}. {rest}"),
        }
    }
}

/// Un nombre para enseñarlo. Uno que puso otro programa puede traer signos invisibles o que
/// invierten el texto: se ven como «�».
pub fn shown_name(name: &str) -> String {
    name.chars().map(|c| if c.is_control() || is_invisible(c) { char::REPLACEMENT_CHARACTER } else { c }).collect()
}

/// Lo que se nota sin leer el documento: su tamaño.
pub fn size_damage(a: &Attachment) -> Option<Damage> {
    let (registered, actual) = (a.data.size(), a.data.len());
    (registered != actual).then_some(Damage::Size { registered, actual })
}

/// Por qué no se terminó de usar un documento.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UseError {
    Damaged(Damage),
    /// No se pudo escribir la copia.
    Write(String),
    Canceled,
}

impl UseError {
    pub fn message(&self, file_name: &str, place: FileKind) -> String {
        match self {
            Self::Damaged(d) => d.message(file_name, place),
            Self::Write(why) => why.clone(),
            Self::Canceled => CANCELED_TEXT.into(),
        }
    }
}

/// Escribe el contenido de un documento en `out` y comprueba su tamaño y su huella. Si no
/// coinciden es un error, y quien la llama descarta lo escrito.
pub fn copy_verified(a: &Attachment, out: &mut dyn Write, control: &Control) -> Result<(), UseError> {
    if let Some(d) = size_damage(a) {
        return Err(UseError::Damaged(d));
    }
    let mut hash = Hasher::default();
    let copied = copy_watched(control, &mut Both(out, &mut hash), |w| a.data.copy_to(w));
    match copied {
        Ok(()) if a.hash_algorithm == HASH_ALGORITHM && hash.finish() == a.hash => Ok(()),
        Ok(()) => Err(UseError::Damaged(Damage::Altered)),
        Err(CopyError::Read(e)) => Err(UseError::Damaged(Damage::Unreadable(e.to_string()))),
        Err(CopyError::Write(e)) => Err(UseError::Write(format!("no se pudo escribir la copia: {e}"))),
        Err(CopyError::Canceled) => Err(UseError::Canceled),
    }
}

/// Comprueba la huella de un documento sin copiarlo a ningún lado.
pub fn verify(a: &Attachment, control: &Control) -> Result<(), UseError> {
    copy_verified(a, &mut io::sink(), control)
}

/// Prepara un documento de otro archivo para agregarlo aquí: lo lee completo, comprueba que
/// sea el que se guardó y deja su contenido en la carpeta privada, para no depender más del
/// otro archivo. El error es el motivo.
pub(crate) fn take_in(a: &mut Attachment, place: FileKind, control: &Control) -> Result<(), String> {
    check_listed(a).map_err(|d| d.message(&a.file_name, place))?;
    let folder = workspace().map_err(|e| format!("no se pudo abrir la carpeta temporal: {e}"))?;
    let mut failed = None;
    let kept = folder.keep(a.data.len(), |file| {
        copy_verified(a, file, control).map_err(|e| {
            failed = Some(e.message(&a.file_name, place));
            io::Error::other("copia detenida")
        })
    });
    let kept = kept.map_err(|e| failed.unwrap_or_else(|| format!("no se pudo copiar: {e}")))?;
    a.data = AttachmentBlob::stored(a.data.len(), a.data.len(), kept);
    Ok(())
}

/// Comprueba el nombre y el tipo de un documento que ya está en la lista: otro programa pudo
/// cambiarlos. No lee el contenido.
fn check_listed(a: &Attachment) -> Result<DocumentType, Damage> {
    check_file_name(&a.file_name).map_err(|e| Damage::Refused(e.to_string()))?;
    DocumentType::from_name(&a.file_name)
        .ok_or_else(|| Damage::Refused("los archivos de ese tipo no se admiten".into()))
}

// ---------------------------------------------------------------- carpeta privada

const FOLDER_PREFIX: &str = "neodapus-docs-";
const LOCK_NAME: &str = "en-uso";

/// Carpeta temporal privada de esta ventana del programa. Tiene los documentos agregados y
/// no guardados, los quitados que Ctrl+Z puede regresar y las copias que se abren.
#[derive(Debug)]
pub struct Workspace {
    path: PathBuf,
    /// Mientras esté tomado, otra ventana sabe que esta carpeta se usa.
    _lock: File,
}

#[cfg(unix)]
fn create_private(path: &Path) -> io::Result<()> {
    std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(path)
}

/// En Windows la carpeta temporal ya es solo del usuario, y la nueva hereda sus permisos.
#[cfg(not(unix))]
fn create_private(path: &Path) -> io::Result<()> {
    std::fs::create_dir(path)
}

impl Workspace {
    /// Crea una carpeta nueva dentro de `parent`, que solo puede leer el usuario.
    pub fn create_in(parent: &Path) -> io::Result<Self> {
        let path = parent.join(format!("{FOLDER_PREFIX}{}", crate::ids::new_uid()));
        create_private(&path)?;
        let lock = File::create_new(path.join(LOCK_NAME))?;
        lock.lock()?;
        Ok(Self { path, _lock: lock })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Escribe un contenido en un archivo nuevo de la carpeta y lo deja como un documento
    /// que se lee de ahí. El archivo se borra cuando ya nadie lo usa.
    fn keep(&self, len: u64, write: impl FnOnce(&mut dyn Write) -> io::Result<()>) -> io::Result<Arc<TempContent>> {
        let path = self.path.join(format!("{}.doc", crate::ids::new_uid()));
        let mut file = File::create_new(&path)?;
        let kept = Arc::new(TempContent { path, len });
        // Sin esperar a que el disco lo tenga: es una copia temporal y al guardar se comprueba
        // su huella. Esperar solo atrasa.
        write(&mut file)?;
        if file.metadata()?.len() != len {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "la copia no quedó completa"));
        }
        Ok(kept)
    }

    /// Borra las carpetas que dejaron otras ventanas: las de un corte y las que tenían un
    /// documento abierto al cerrar. Una carpeta cuya ventana sigue abierta no se toca.
    pub fn clean_leftovers(parent: &Path) -> usize {
        let Ok(entries) = std::fs::read_dir(parent) else { return 0 };
        let ours = entries.flatten().filter(|e| {
            e.file_name().to_string_lossy().starts_with(FOLDER_PREFIX) && e.file_type().is_ok_and(|t| t.is_dir())
        });
        ours.filter(|e| {
            let lock = e.path().join(LOCK_NAME);
            match File::options().read(true).write(true).open(&lock) {
                Ok(f) if f.try_lock().is_err() => return false, // sigue abierta
                Ok(_) => {}
                // Sin el archivo que la marca: se quedó a medio borrar.
                Err(x) if x.kind() == io::ErrorKind::NotFound => {}
                Err(_) => return false,
            }
            remove_pending(&e.path());
            remove_folder(&e.path())
        })
        .count()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        // Lo que un programa tenga abierto se queda; se borra al iniciar la próxima vez.
        remove_folder(&self.path);
    }
}

/// Borra una carpeta con sus copias de solo lectura. `true` si ya no está.
fn remove_folder(dir: &Path) -> bool {
    fn unlock(dir: &Path) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                unlock(&e.path());
            } else {
                set_read_only(&e.path(), false);
            }
        }
    }
    unlock(dir);
    std::fs::remove_dir_all(dir).is_ok()
}

fn set_read_only(path: &Path, on: bool) {
    let Ok(m) = std::fs::symlink_metadata(path) else { return };
    if m.is_symlink() {
        return;
    }
    let mut p = m.permissions();
    #[cfg(unix)]
    std::os::unix::fs::PermissionsExt::set_mode(&mut p, if on { 0o400 } else { 0o600 });
    #[cfg(not(unix))]
    p.set_readonly(on);
    let _ = std::fs::set_permissions(path, p);
}

/// Un contenido en la carpeta privada. Se borra solo al soltar el último que lo usa.
#[derive(Debug)]
struct TempContent {
    path: PathBuf,
    len: u64,
}

impl StoredContent for TempContent {
    fn copy_to(&self, out: &mut dyn Write) -> io::Result<u64> {
        let mut file = File::open(&self.path)?;
        let mut buf = vec![0; PIECE];
        let mut given = 0;
        // Uno de más: si creció, se nota.
        while given <= self.len {
            let n = match file.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            };
            out.write_all(&buf[..n])?;
            given += n as u64;
        }
        Ok(given)
    }
}

impl Drop for TempContent {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

static WORKSPACE: Mutex<Option<Arc<Workspace>>> = Mutex::new(None);

/// La carpeta privada de esta ventana. La crea la primera vez que hace falta.
pub fn workspace() -> io::Result<Arc<Workspace>> {
    let mut w = WORKSPACE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(w) = w.as_ref().filter(|w| w.path.is_dir()) {
        return Ok(w.clone());
    }
    let new = Arc::new(Workspace::create_in(&std::env::temp_dir())?);
    *w = Some(new.clone());
    Ok(new)
}

/// Al iniciar el programa: borra lo que quedó de otras veces.
pub fn clean_leftovers() -> usize {
    Workspace::clean_leftovers(&std::env::temp_dir())
}

/// Al cerrar el programa: borra la carpeta privada.
pub fn close_workspace() {
    WORKSPACE.lock().unwrap_or_else(PoisonError::into_inner).take();
}

/// Copia a la carpeta privada un contenido que va a dejar de estar donde está: un documento
/// quitado que se guarda, para que Ctrl+Z lo pueda regresar. Lo lleva con los bytes que
/// tiene, también si está alterado.
pub fn keep_aside(data: &AttachmentBlob, control: &Control) -> Result<(), CopyError> {
    keep_aside_from(data, data, control)
}

/// Como [`keep_aside`], leyendo los mismos bytes de `from`.
fn keep_aside_from(data: &AttachmentBlob, from: &AttachmentBlob, control: &Control) -> Result<(), CopyError> {
    let folder = workspace().map_err(CopyError::Write)?;
    let mut failed = None;
    let kept = folder.keep(data.len(), |file| {
        copy_watched(control, file, |w| from.copy_to(w)).map_err(|e| {
            failed = Some(e);
            io::Error::other("copia detenida")
        })
    });
    match kept {
        Ok(k) => {
            data.moved_to(k);
            Ok(())
        }
        Err(e) => Err(failed.unwrap_or(CopyError::Write(e))),
    }
}

// ---------------------------------------------------------------- agregar

/// Un archivo elegido por el usuario, ya leído, comprobado y copiado a la carpeta privada.
#[derive(Clone, Debug)]
pub struct NewDocument {
    pub file_name: String,
    pub kind: DocumentType,
    pub hash: String,
    pub data: AttachmentBlob,
    /// Un texto cuya codificación no se pudo confirmar.
    pub unconfirmed: bool,
}

/// Lee un archivo para agregarlo. El error es el mensaje completo.
pub fn read_new(path: &Path, control: &Control) -> Result<NewDocument, String> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    read_named(&name, path, control)
}

/// Escribe por partes: si el disco está ocupado, cancelar no espera a los 25 MB (D‑192).
fn write_pieces(out: &mut dyn Write, bytes: &[u8], control: &Control) -> io::Result<()> {
    for piece in bytes.chunks(PIECE) {
        control.check().map_err(|_| io::Error::other(CANCELED_TEXT))?;
        out.write_all(piece)?;
    }
    Ok(())
}

/// Como [`read_new`], con el nombre aparte. Del nombre se toma solo la última parte.
pub fn read_named(name: &str, path: &Path, control: &Control) -> Result<NewDocument, String> {
    let name = last_component(name);
    let no = |why: String| format!("{} no se agregó. {why}", if name.is_empty() { "El archivo" } else { name });
    check_file_name(name).map_err(|e| no(capital(&e.to_string())))?;
    let failed = |e: io::Error| no(format!("No se pudo leer: {e}"));
    let mut file = File::open(path).map_err(failed)?;
    let before = file.metadata().map_err(failed)?;
    if before.is_dir() {
        return Err(no("Es una carpeta".into()));
    }
    // Se cuentan los bytes que de verdad llegan, no los que dice el sistema.
    let mut bytes = Vec::new();
    let mut buf = vec![0; PIECE];
    loop {
        control.check().map_err(|_| no(capital(CANCELED_TEXT)))?;
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                bytes.extend_from_slice(&buf[..n]);
                control.advance(n as u64);
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(failed(e)),
        }
        if bytes.len() > MAX_ATTACHMENT_BYTES {
            let size = before.len().max(bytes.len() as u64);
            let over = size - MAX_ATTACHMENT_BYTES as u64;
            return Err(no(format!("Pesa {} y se admiten 25 MB: se pasa por {}", size_text(size), size_text(over))));
        }
    }
    if bytes.len() as u64 != before.len() || file.metadata().map_err(failed)?.len() != before.len() {
        return Err(no("Cambió mientras se leía. Espere a que termine de guardarse o descargarse".into()));
    }
    let id = document_type::identify(name, &bytes).map_err(no)?;
    let len = bytes.len() as u64;
    let kept = workspace()
        .and_then(|w| w.keep(len, |f| write_pieces(f, &bytes, control)))
        .map_err(|e| no(format!("No se pudo copiar a la carpeta temporal: {e}")))?;
    let hash = sha256_hex(&bytes);
    let data = AttachmentBlob::stored(len, len, kept);
    Ok(NewDocument { file_name: name.to_string(), kind: id.kind, hash, data, unconfirmed: id.unconfirmed })
}

pub(crate) fn capital(text: &str) -> String {
    let mut c = text.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Cuánto pesan todos los documentos de un catálogo: lo anotado o lo real, lo que sea más.
pub fn total_size(c: &Catalog) -> u64 {
    c.attachments.all().iter().map(|a| a.data.size().max(a.data.len())).sum()
}

/// De quién es un documento, para decirlo en un mensaje: «recurso «A»».
pub fn owner_label(c: &Catalog, owner: AttachmentOwner) -> String {
    match owner {
        AttachmentOwner::Resource(id) => {
            let code = c.resources.get(id).map(|r| r.code.clone()).unwrap_or_default();
            format!("recurso «{code}»")
        }
        AttachmentOwner::Supplier(id) => {
            let name = c.suppliers.get(id).map(|s| s.name.clone()).unwrap_or_default();
            format!("proveedor «{name}»")
        }
        AttachmentOwner::Quote(id) => {
            let q = c.quotes.get(id);
            let supplier = q.and_then(|q| c.suppliers.get(q.supplier)).map(|s| s.name.clone()).unwrap_or_default();
            match q.map(|q| q.folio.trim()).filter(|f| !f.is_empty()) {
                Some(folio) => format!("cotización «{folio}» de «{supplier}»"),
                None => format!("cotización de «{supplier}»"),
            }
        }
    }
}

/// Lo que se nota al abrir una obra o biblioteca sin leer sus documentos: los que miden otra
/// cosa que lo anotado.
pub fn opening_notices(c: &Catalog, place: FileKind) -> Vec<String> {
    let damaged = c.attachments.all().iter().filter_map(|a| size_damage(a).map(|d| (a, d)));
    damaged.map(|(a, d)| format!("{} ({}).", d.message(&a.file_name, place), owner_label(c, a.owner))).collect()
}

/// Lee todos los documentos y comprueba su huella. Devuelve los que están alterados; es un
/// error si uno no se puede leer o si se cancela.
pub fn check_all(c: &Catalog, place: FileKind, control: &Control) -> Result<Vec<String>, String> {
    let mut altered = Vec::new();
    for a in c.attachments.all() {
        match verify(a, control) {
            Ok(()) => {}
            Err(UseError::Damaged(d)) if d.is_altered() => {
                altered.push(format!("{} ({})", shown_name(&a.file_name), owner_label(c, a.owner)));
            }
            Err(e) => return Err(format!("{} ({})", e.message(&a.file_name, place), owner_label(c, a.owner))),
        }
    }
    Ok(altered)
}

/// Aparta el contenido de los documentos que están en `base` y ya no en `now`, antes de
/// guardar: así Ctrl+Z los puede regresar (RN‑62). Los que no se puedan leer o copiar no
/// detienen el guardado: devuelve cuáles ya no regresarían.
///
/// `elsewhere` dice en qué otro lugar puede estar ese documento, si donde se leía ya no se puede:
/// en la obra que se movió. Lo que no se pudo conservar se sigue leyendo de donde estaba.
pub fn keep_removed(
    base: &Catalog,
    now: &Catalog,
    elsewhere: &dyn Fn(&Attachment) -> Option<Arc<dyn StoredContent>>,
    control: &Control,
) -> Vec<String> {
    let there = |a: &Attachment| {
        elsewhere(a).is_some_and(|place| {
            let from = AttachmentBlob::stored(a.data.size(), a.data.len(), place);
            keep_aside_from(&a.data, &from, control).is_ok()
        })
    };
    let removed = base.attachments.all().iter().filter(|a| now.attachments.get(a.id).is_none());
    let lost = removed.filter(|a| keep_aside(&a.data, control).is_err() && !there(a)).map(|a| a.file_name.clone());
    lost.collect()
}

/// Los documentos de un dueño, en el orden en que se agregaron.
pub fn of_owner(c: &Catalog, owner: AttachmentOwner) -> impl Iterator<Item = &Attachment> {
    c.attachments.all().iter().filter(move |a| a.owner == owner)
}

/// Por qué no se puede cambiar nada en los documentos de ese dueño. `None` si se puede.
pub fn locked(c: &Catalog, owner: AttachmentOwner) -> Option<String> {
    match owner {
        AttachmentOwner::Resource(id) => match c.resources.get(id) {
            None => Some("ese recurso ya no existe".into()),
            Some(r) if r.status == ResourceStatus::Merged => {
                let by = r.merged_into.and_then(|t| c.resources.get(t)).map(|t| t.code.clone()).unwrap_or_default();
                Some(format!("«{}» está homologado y solo se consulta: lo sustituye «{by}»", r.code))
            }
            Some(_) => None,
        },
        AttachmentOwner::Supplier(id) => c.suppliers.get(id).is_none().then(|| "ese proveedor ya no existe".into()),
        AttachmentOwner::Quote(id) => match c.quotes.get(id) {
            None => Some("esa cotización ya no existe".into()),
            Some(q) if q.voided => Some("la cotización está anulada y ya no cambia".into()),
            Some(_) => None,
        },
    }
}

/// Un precio que se aplicó desde una cotización.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedFrom {
    pub code: String,
    /// Con todos sus decimales y su moneda.
    pub price: String,
    pub at: chrono::DateTime<chrono::Utc>,
}

/// Los precios del historial que salieron de una cotización, en el orden de sus renglones. Se
/// enseñan antes de quitar el documento que los respalda (detalle 17).
pub fn applied_prices(c: &Catalog, quote: u64) -> Vec<AppliedFrom> {
    let mut out = Vec::new();
    for line in c.lines_of(quote) {
        for r in c.prices.all().filter(|r| r.quote_line == Some(line.id)) {
            let Some(p) = r.captured() else { continue };
            let part = |m: Option<neodapus_domain::Money>, code: &str| {
                m.map(|m| {
                    let rounding = neodapus_domain::RoundingStrategy::default();
                    format!("{} {code}", crate::quotes::exact_money(m, rounding))
                })
            };
            let foreign = r.snapshot.currency_foreign.as_deref().unwrap_or_default();
            let parts = [part(p.national, &r.snapshot.currency_national), part(p.foreign, foreign)];
            let price = parts.into_iter().flatten().collect::<Vec<_>>().join(" + ");
            let code = c.resources.get(r.resource).map(|r| r.code.clone()).unwrap_or_default();
            out.push(AppliedFrom { code, price, at: r.recorded_at });
        }
    }
    out
}

/// Un documento listo para agregarse, con lo que conviene avisar.
#[derive(Clone, Debug)]
pub struct Addition {
    pub attachment: Attachment,
    pub notices: Vec<String>,
}

/// Decide si un documento entra en ese dueño: que quepa y que no esté ya. Uno idéntico se
/// reconoce por su huella y se confirma byte por byte (detalle 14). El error es el mensaje.
pub fn plan_add(
    c: &Catalog,
    owner: AttachmentOwner,
    new: &NewDocument,
    added: chrono::DateTime<chrono::Utc>,
    control: &Control,
) -> Result<Addition, String> {
    let no = |why: String| format!("{} no se agregó. {why}", new.file_name);
    if let Some(why) = locked(c, owner) {
        return Err(no(capital(&why)));
    }
    let (now, more) = (total_size(c), new.data.len());
    if now + more > MAX_ATTACHMENTS_TOTAL {
        let over = now + more - MAX_ATTACHMENTS_TOTAL;
        return Err(no(format!(
            "Los documentos sumarían {} y caben 300 MB: se pasa por {}",
            size_text(now + more),
            size_text(over)
        )));
    }
    let mut notices = Vec::new();
    for x in of_owner(c, owner) {
        if x.hash == new.hash && x.data.len() == more {
            let same = same_bytes(&x.data, &new.data, control).map_err(|e| {
                no(format!("Parece igual a «{}», que ya está, y no se pudieron comparar: {e}", x.file_name))
            })?;
            if same {
                return Err(no(format!("Ya está aquí como «{}», con el mismo contenido", x.file_name)));
            }
        }
        if x.file_name.to_lowercase() == new.file_name.to_lowercase() {
            notices.push(format!(
                "Ya había un documento «{}» con otro contenido. Quedan los dos: se distinguen por descripción, tamaño \
                 y fecha",
                x.file_name
            ));
        }
    }
    notices.dedup();
    if new.unconfirmed {
        notices.push(document_type::unconfirmed_notice(&new.file_name, new.kind));
    }
    if now + more > ATTACHMENTS_WARNING {
        notices.push(format!("Los documentos ya suman {} de 300 MB", size_text(now + more)));
    }
    let attachment = Attachment {
        id: 0,
        owner,
        file_name: new.file_name.clone(),
        media_type: new.kind.media_type().into(),
        hash_algorithm: HASH_ALGORITHM.into(),
        hash: new.hash.clone(),
        added: neodapus_domain::whole_second(added),
        description: String::new(),
        data: new.data.clone(),
    };
    Ok(Addition { attachment, notices })
}

// ---------------------------------------------------------------- comandos

/// Unos documentos antes de un cambio. `None` = no estaba.
pub type DocumentState = Vec<(u64, Option<Attachment>)>;

fn editable(c: &Catalog, owner: AttachmentOwner) -> Result<(), AppError> {
    locked(c, owner).map_or(Ok(()), |why| Err(AppError::Invalid(why)))
}

fn existing(c: &Catalog, id: u64) -> Result<&Attachment, AppError> {
    Ok(c.attachments.get(id).ok_or(DomainError::NotFound { what: "adjuntos", id })?)
}

/// Agrega documentos ya preparados por [`plan_add`], todos o ninguno.
pub(crate) fn add(c: &mut Catalog, items: Vec<Attachment>) -> Result<DocumentState, AppError> {
    let more: u64 = items.iter().map(|a| a.data.size().max(a.data.len())).sum();
    if total_size(c) + more > MAX_ATTACHMENTS_TOTAL {
        return Err(AppError::Invalid("los documentos pasarían de 300 MB".into()));
    }
    for a in &items {
        editable(c, a.owner)?;
        neodapus_domain::Entity::check(a)?;
        check_listed(a).map_err(|d| AppError::Invalid(d.message(&a.file_name, FileKind::Project)))?;
    }
    items.into_iter().map(|a| Ok((c.attachments.add(a)?, None))).collect()
}

/// Quita documentos, todos o ninguno.
pub(crate) fn remove(c: &mut Catalog, ids: &[u64]) -> Result<DocumentState, AppError> {
    for id in ids {
        editable(c, existing(c, *id)?.owner)?;
    }
    let ids: std::collections::BTreeSet<u64> = ids.iter().copied().collect();
    ids.into_iter().map(|id| Ok((id, Some(c.attachments.remove(id)?)))).collect()
}

/// Cambia la descripción de un documento, lo único suyo que se edita.
pub(crate) fn describe(c: &mut Catalog, id: u64, text: &str) -> Result<DocumentState, AppError> {
    let a = existing(c, id)?.clone();
    editable(c, a.owner)?;
    let description = neodapus_domain::attachments::clean_attachment_description(text)?;
    if a.description == description {
        return Ok(Vec::new());
    }
    let old = c.attachments.replace(Attachment { description, ..a })?;
    Ok(vec![(id, Some(old))])
}

/// Deja unos documentos como estaban, con su identificador de siempre (deshacer).
pub(crate) fn put_back(c: &mut Catalog, state: DocumentState) -> Result<DocumentState, AppError> {
    let mut before = DocumentState::new();
    for (id, a) in state {
        let old = match a {
            Some(a) => c.attachments.put_back(a)?,
            None => c.attachments.get(id).is_some().then(|| c.attachments.remove(id)).transpose()?,
        };
        before.push((id, old));
    }
    Ok(before)
}

/// Compara dos contenidos byte por byte, sin cargar los dos en memoria.
pub fn same_bytes(a: &AttachmentBlob, b: &AttachmentBlob, control: &Control) -> io::Result<bool> {
    if a.len() != b.len() {
        return Ok(false);
    }
    if a.is_same_content(b) {
        return Ok(true);
    }
    // El segundo es el que se acaba de leer y cabe en memoria.
    let known = b.read_all()?;
    struct Compare<'a> {
        with: &'a [u8],
        at: usize,
        equal: bool,
    }
    impl Write for Compare<'_> {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let end = self.at + buf.len();
            self.equal &= self.with.get(self.at..end) == Some(buf);
            self.at = end;
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut cmp = Compare { with: &known, at: 0, equal: true };
    match copy_watched(control, &mut cmp, |w| a.copy_to(w)) {
        Ok(()) => Ok(cmp.equal && cmp.at == known.len()),
        Err(CopyError::Read(e) | CopyError::Write(e)) => Err(e),
        Err(CopyError::Canceled) => Err(io::Error::other(CANCELED_TEXT)),
    }
}

// ---------------------------------------------------------------- abrir y guardar una copia

/// Prepara la copia de solo lectura que se abre con el programa del sistema: comprueba su
/// nombre, su tipo y su huella. Cada vez es una copia nueva, así que lo que se le cambie a
/// una no aparece en la siguiente ni en la obra.
pub fn copy_to_open(a: &Attachment, place: FileKind, control: &Control) -> Result<PathBuf, String> {
    let fail = |e: UseError| e.message(&a.file_name, place);
    check_listed(a).map_err(|d| d.message(&a.file_name, place))?;
    let folder = workspace().map_err(|e| format!("no se pudo crear la carpeta temporal: {e}"))?;
    let dir = folder.path.join(format!("abrir-{}", crate::ids::new_uid()));
    std::fs::create_dir(&dir).map_err(|e| format!("no se pudo crear la carpeta temporal: {e}"))?;
    let path = dir.join(short_enough(&a.file_name));
    let made = File::create_new(&path)
        .map_err(|e| UseError::Write(format!("no se pudo crear la copia temporal: {e}")))
        .and_then(|mut f| {
            // Con todo el contenido a la mano se revisa también que sea del tipo que dice.
            let mut bytes = Vec::with_capacity(usize::try_from(a.data.len()).unwrap_or_default());
            copy_verified(a, &mut bytes, control)?;
            document_type::identify(&a.file_name, &bytes).map_err(|why| UseError::Damaged(Damage::Refused(why)))?;
            f.write_all(&bytes).map_err(|e| UseError::Write(format!("no se pudo escribir la copia temporal: {e}")))
        });
    match made {
        Ok(()) => {
            mark_as_downloaded(&path);
            set_read_only(&path, true);
            Ok(path)
        }
        Err(e) => {
            remove_folder(&dir);
            Err(fail(e))
        }
    }
}

/// Le pone a la copia la marca de «archivo de internet» de Windows, con la que Word y Excel
/// suelen abrirla en vista protegida (decisión 8b). Es un complemento: en un disco que no la
/// conserva, el documento se abre igual y no se dice que esté protegido.
fn mark_as_downloaded(path: &Path) {
    #[cfg(windows)]
    {
        let mut stream = path.as_os_str().to_os_string();
        stream.push(":Zone.Identifier");
        let _ = std::fs::write(stream, "[ZoneTransfer]\r\nZoneId=3\r\n");
    }
    #[cfg(not(windows))]
    let _ = path;
}

/// El nombre para la copia temporal. Un sistema admite nombres de hasta 255 bytes: uno más
/// largo se acorta por en medio y conserva su extensión. El de la obra no cambia.
fn short_enough(name: &str) -> String {
    const MAX: usize = 200;
    if name.len() <= MAX || name.chars().count() > MAX_FILE_NAME_CHARS {
        return name.to_string();
    }
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let mut end = MAX.saturating_sub(ext.len() + 1).min(stem.len());
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}.{ext}", stem[..end].trim_end())
}

/// Si se puede sacar una copia de ese documento, sin leerlo: se dice antes de preguntar
/// dónde guardarla.
pub fn can_export(a: &Attachment, place: FileKind) -> Result<(), String> {
    let known = check_listed(a).err().or_else(|| size_damage(a));
    known.map_or(Ok(()), |d| Err(d.message(&a.file_name, place)))
}

/// Una copia nunca se pone en el lugar de una obra ni de una biblioteca, abierta o no: se
/// perdería completa.
pub fn can_replace(to: &Path) -> Result<(), String> {
    let mut first = [0; 16];
    let database = File::open(to).and_then(|mut f| f.read_exact(&mut first)).is_ok() && first == *b"SQLite format 3\0";
    let own = [crate::PROJECT_FILE_EXTENSION, crate::LIBRARY_FILE_EXTENSION];
    let named = to.extension().is_some_and(|e| own.iter().any(|x| e.eq_ignore_ascii_case(x)));
    if database || (named && to.exists()) {
        return Err(format!(
            "{} es una obra o una biblioteca y se perdería completa. Elija otro nombre para la copia",
            to.display()
        ));
    }
    Ok(())
}

/// Guarda una copia del documento fuera de la obra (decisión 7). Escribe un archivo temporal
/// en la misma carpeta, comprueba sus bytes y solo entonces le pone su nombre. `replace` es
/// `true` solo si el usuario ya confirmó que se sustituya el que había.
pub fn export(a: &Attachment, place: FileKind, to: &Path, replace: bool, control: &Control) -> Result<(), String> {
    can_export(a, place)?;
    let name = &a.file_name;
    let shown = to.display();
    if !replace && to.exists() {
        return Err(format!("ya hay un archivo en {shown}; no se cambió"));
    }
    if to.is_dir() {
        return Err(format!("{shown} es una carpeta"));
    }
    can_replace(to)?;
    let dir = to.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let staged = Staged::new(dir);
    let mut file = File::create_new(staged.path()).map_err(|e| format!("no se pudo guardar {name} en {shown}: {e}"))?;
    copy_verified(a, &mut file, control).map_err(|e| match e {
        UseError::Write(why) => format!("no se pudo guardar {name} en {shown}: {why}"),
        e => e.message(name, place),
    })?;
    file.sync_all().map_err(|e| format!("no se pudo guardar {name} en {shown}: {e}"))?;
    drop(file);
    // Se lee lo escrito: el disco pudo aceptar otra cosa.
    let mut hash = Hasher::default();
    File::open(staged.path())
        .and_then(|mut f| io::copy(&mut f, &mut hash))
        .map_err(|e| format!("no se pudo comprobar la copia de {name}: {e}"))?;
    if hash.finish() != a.hash {
        return Err(format!("la copia de {name} no quedó igual; no se guardó"));
    }
    control.commit().map_err(|_| CANCELED_TEXT.to_string())?;
    place_file(staged.path(), to, replace).map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => format!("ya hay un archivo en {shown}; no se cambió"),
        _ => format!("no se pudo guardar {name} en {shown}: {e}"),
    })
}

const STAGED_PREFIX: &str = ".neodapus-tmp-";
const PENDING_SUFFIX: &str = ".temporal";

/// Nombre para un archivo o una carpeta temporal junto al destino. Lo que haya con ese nombre
/// se borra al soltarlo, si no llegó a tomar su nombre final. Queda anotado en la carpeta
/// privada: si el programa se corta, se borra al iniciar la próxima vez.
#[derive(Debug)]
pub struct Staged {
    path: PathBuf,
    note: Option<PathBuf>,
    /// La carpeta privada no se cierra antes que esto.
    _folder: Option<Arc<Workspace>>,
}

impl Staged {
    pub fn new(dir: &Path) -> Self {
        let id = crate::ids::new_uid();
        let dir = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
        let path = dir.join(format!("{STAGED_PREFIX}{id}"));
        let folder = workspace().ok();
        let note = folder.as_ref().map(|w| w.path.join(format!("{id}{PENDING_SUFFIX}")));
        let note = note.filter(|n| std::fs::write(n, path.as_os_str().as_encoded_bytes()).is_ok());
        Self { path, note, _folder: folder }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Borra un temporal y lo que SQLite pudo dejar a su lado.
fn remove_staged(path: &Path) {
    let _ = std::fs::remove_dir_all(path);
    let _ = std::fs::remove_file(path);
    for suffix in ["-journal", "-wal", "-shm"] {
        let mut side = path.as_os_str().to_os_string();
        side.push(suffix);
        let _ = std::fs::remove_file(PathBuf::from(side));
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        remove_staged(&self.path);
        if let Some(n) = &self.note {
            let _ = std::fs::remove_file(n);
        }
    }
}

/// Borra los temporales que dejó anotados una ventana que se cortó.
fn remove_pending(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for e in entries.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(PENDING_SUFFIX)) {
        let Ok(path) = std::fs::read_to_string(e.path()).map(PathBuf::from) else { continue };
        // Solo lo que lleva el nombre de un temporal del programa.
        if path.is_absolute() && path.file_name().is_some_and(|n| n.to_string_lossy().starts_with(STAGED_PREFIX)) {
            remove_staged(&path);
        }
    }
}

/// Pone un archivo ya terminado en su lugar, en un solo paso. Sin `replace` no sustituye a
/// ninguno, ni si aparece en este momento. Una obra o una biblioteca van por
/// [`crate::ArchiveStore::place`], que además cuida lo que SQLite dejó junto a la anterior.
pub fn place_file(from: &Path, to: &Path, replace: bool) -> io::Result<()> {
    if replace {
        return std::fs::rename(from, to);
    }
    // El nombre se aparta con un archivo vacío: crearlo falla si ya hay uno.
    drop(File::create_new(to)?);
    std::fs::rename(from, to).inspect_err(|_| {
        if std::fs::metadata(to).is_ok_and(|m| m.len() == 0) {
            let _ = std::fs::remove_file(to);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use neodapus_domain::{Resource, ResourceId, ResourceKind};

    fn at() -> chrono::DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 28, 15, 0, 0).unwrap()
    }

    fn pdf(text: &str) -> Vec<u8> {
        format!("%PDF-1.7\n{text}").into_bytes()
    }

    fn file(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, bytes).unwrap();
        p
    }

    fn read(dir: &Path, name: &str, bytes: &[u8]) -> Result<NewDocument, String> {
        read_new(&file(dir, name, bytes), &Control::new())
    }

    /// Un catálogo con dos recursos.
    fn catalog() -> (Catalog, AttachmentOwner, AttachmentOwner) {
        let mut c = Catalog::default();
        let mut add = |n: u32, code: &str| {
            let uid = format!("0b1f9d3e-6c1a-4a53-9a34-5f1d6c1f{n:04}");
            let r = Resource::new(uid, ResourceKind::Material, code, "Cable", "m");
            let costing = neodapus_calc::costing(neodapus_domain::RoundingStrategy::default());
            AttachmentOwner::Resource(c.add_resource(r, at(), costing).unwrap())
        };
        let (a, b) = (add(1, "A"), add(2, "B"));
        (c, a, b)
    }

    fn add(c: &mut Catalog, owner: AttachmentOwner, new: &NewDocument) -> Result<Vec<String>, String> {
        let x = plan_add(c, owner, new, at(), &Control::new())?;
        c.attachments.add(x.attachment).unwrap();
        Ok(x.notices)
    }

    #[test]
    fn the_hash_is_the_published_one() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    /// Sección 8.6: exactos, por un byte, vacío.
    #[test]
    fn a_document_enters_up_to_the_exact_limit() {
        let dir = tempfile::tempdir().unwrap();
        let mut b = pdf("");
        b.resize(MAX_ATTACHMENT_BYTES, 7);
        let d = read(dir.path(), "a.pdf", &b).unwrap();
        assert_eq!((d.data.len(), d.hash.as_str()), (26_214_400, sha256_hex(&b).as_str()));
        assert_eq!(d.data.read_all().unwrap(), b);
        b.push(7);
        let e = read(dir.path(), "a.pdf", &b).unwrap_err();
        assert!(e.contains("se pasa por 1 byte"), "{e}");
        assert!(read(dir.path(), "a.pdf", b"").unwrap_err().contains("vacío"));
        assert!(read_new(dir.path(), &Control::new()).is_err(), "una carpeta");
        assert!(read_new(&dir.path().join("no-existe.pdf"), &Control::new()).unwrap_err().contains("no se agregó"));
    }

    /// El total de 300 MB, sin escribir 300 MB: el contenido solo dice cuánto mide.
    #[test]
    fn the_total_is_300_mb_exactly_and_warns_from_240() {
        #[derive(Debug)]
        struct Nothing;
        impl StoredContent for Nothing {
            fn copy_to(&self, _: &mut dyn Write) -> io::Result<u64> {
                Err(io::Error::other("no se lee"))
            }
        }
        let sized = |n: u64, hash: &str| NewDocument {
            file_name: format!("{hash}.pdf"),
            kind: DocumentType::Pdf,
            hash: hash.into(),
            data: AttachmentBlob::stored(n, n, Arc::new(Nothing)),
            unconfirmed: false,
        };
        let (mut c, a, b) = catalog();
        for i in 0..11 {
            let warned = !add(&mut c, a, &sized(MAX_ATTACHMENT_BYTES as u64, &format!("x{i}"))).unwrap().is_empty();
            assert_eq!(warned, i >= 9, "{i}: avisa al pasar de 240 MB");
        }
        let left = MAX_ATTACHMENTS_TOTAL - total_size(&c);
        assert_eq!(left, 25 * 1024 * 1024);
        add(&mut c, b, &sized(left - 1, "casi")).unwrap();
        assert!(add(&mut c, b, &sized(2, "pasa")).unwrap_err().contains("se pasa por 1 byte"));
        add(&mut c, b, &sized(1, "justo")).unwrap();
    }

    /// CA‑01, CA‑02 y «el mismo documento en dos recursos».
    #[test]
    fn an_identical_document_is_recognized_and_a_namesake_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let (mut c, a, b) = catalog();
        let one = read(dir.path(), "ficha.pdf", &pdf("uno")).unwrap();
        assert_eq!(add(&mut c, a, &one).unwrap(), Vec::<String>::new());
        let again = read(dir.path(), "otro nombre.pdf", &pdf("uno")).unwrap();
        assert!(add(&mut c, a, &again).unwrap_err().contains("Ya está aquí como «ficha.pdf»"));
        add(&mut c, b, &again).unwrap();
        let namesake = read(dir.path(), "FICHA.pdf", &pdf("dos")).unwrap();
        assert!(add(&mut c, a, &namesake).unwrap()[0].contains("Quedan los dos"));
        assert_eq!(of_owner(&c, a).count(), 2);
        // Misma huella y otro contenido, simulado: se comparan los bytes y entran los dos.
        let forged = NewDocument { hash: one.hash.clone(), ..read(dir.path(), "x.pdf", &pdf("dos")).unwrap() };
        add(&mut c, a, &forged).unwrap();
        assert_eq!(of_owner(&c, a).count(), 3);
    }

    /// CA‑03: quitar y deshacer; y la descripción, que se cambia y se deshace.
    #[test]
    fn documents_are_added_described_and_removed_with_undo() {
        use crate::{command::Command, document::ProjectDocument, session::Session};
        let dir = tempfile::tempdir().unwrap();
        let (c, a, _) = catalog();
        let mut s = Session::from_document(ProjectDocument { catalog: c, ..Default::default() }, None);
        let start = s.doc().clone();
        let bytes = pdf("contenido");
        let new = read(dir.path(), "ficha.pdf", &bytes).unwrap();
        let x = plan_add(&s.doc().catalog, a, &new, at(), &Control::new()).unwrap().attachment;
        s.execute(Command::AddAttachments(vec![x])).unwrap();
        s.execute(Command::DescribeAttachment { id: 1, text: "  Ficha técnica \n".into() }).unwrap();
        assert_eq!(s.doc().catalog.attachments.get(1).unwrap().description, "Ficha técnica");
        let full = s.doc().clone();
        assert!(s.execute(Command::RemoveAttachments { ids: vec![1, 9] }).is_err());
        assert_eq!(*s.doc(), full, "todos o ninguno");
        s.execute(Command::RemoveAttachments { ids: vec![1] }).unwrap();
        assert!(s.doc().catalog.attachments.is_empty());
        s.undo().unwrap();
        assert_eq!(*s.doc(), full);
        assert_eq!(s.doc().catalog.attachments.get(1).unwrap().data.read_all().unwrap(), bytes);
        s.undo().unwrap();
        s.undo().unwrap();
        assert_eq!(s.doc().catalog.attachments.all(), start.catalog.attachments.all());
        for _ in 0..2 {
            s.redo().unwrap();
        }
        assert_eq!(*s.doc(), full);
    }

    /// CA‑11a: en un homologado no se agrega nada.
    #[test]
    fn a_merged_resource_is_only_consulted() {
        let dir = tempfile::tempdir().unwrap();
        let (mut c, a, _) = catalog();
        let r = c.resources.get(ResourceId(1)).unwrap().clone();
        c.resources
            .replace(Resource { status: ResourceStatus::Merged, merged_into: Some(ResourceId(2)), ..r })
            .unwrap();
        let d = read(dir.path(), "a.pdf", &pdf("")).unwrap();
        assert!(add(&mut c, a, &d).unwrap_err().contains("lo sustituye «B»"));
    }

    fn listed(name: &str, bytes: &[u8]) -> Attachment {
        Attachment {
            id: 1,
            owner: AttachmentOwner::Supplier(1),
            file_name: name.into(),
            media_type: String::new(),
            hash_algorithm: HASH_ALGORITHM.into(),
            hash: sha256_hex(bytes),
            added: at(),
            description: String::new(),
            data: AttachmentBlob::new(bytes.to_vec()),
        }
    }

    /// Los mensajes de la sección 3.2: qué se encontró, nunca quién lo cambió.
    #[test]
    fn each_kind_of_damage_has_its_message() {
        let good = listed("ficha.pdf", &pdf("bien"));
        verify(&good, &Control::new()).unwrap();
        let altered = Attachment { data: AttachmentBlob::new(pdf("mal ")), ..good.clone() };
        let shorter = Attachment { data: AttachmentBlob::stored(13, 12, broken()), ..good.clone() };
        let unreadable = Attachment { data: AttachmentBlob::stored(13, 13, broken()), ..good.clone() };
        let message = |a: &Attachment| verify(a, &Control::new()).unwrap_err().message("ficha.pdf", FileKind::Project);
        assert_eq!(
            message(&altered),
            "El contenido de ficha.pdf no coincide con su huella registrada. El documento no se abrirá. El resto de \
             la obra permanece disponible"
        );
        assert!(message(&shorter).contains("(12 bytes en vez de 13 bytes)"));
        assert!(message(&unreadable).starts_with("No se pudo leer ficha.pdf del archivo de la obra"));
        for m in [message(&altered), message(&shorter), message(&unreadable)] {
            for w in ["modificado", "otro programa", "fuera de NEODAPUS", "sin contenido"] {
                assert!(!m.contains(w), "{m}");
            }
        }
        let big = Damage::Size { registered: 2 * 1024 * 1024, actual: 1_992_294 };
        assert!(big.message("ficha.pdf", FileKind::Library).contains("(1.9 MB en vez de 2.0 MB)"));
    }

    fn broken() -> Arc<dyn StoredContent> {
        #[derive(Debug)]
        struct Broken;
        impl StoredContent for Broken {
            fn copy_to(&self, out: &mut dyn Write) -> io::Result<u64> {
                out.write_all(b"%PDF")?;
                Err(io::Error::other("error de disco"))
            }
        }
        Arc::new(Broken)
    }

    /// CA‑02a en una obra cambiada por fuera, CA‑06 y CA‑06c.
    #[test]
    fn what_is_opened_is_a_checked_read_only_copy() {
        let a = listed("ficha.pdf", &pdf("bien"));
        let open = |a: &Attachment| copy_to_open(a, FileKind::Project, &Control::new());
        let p = open(&a).unwrap();
        assert_eq!((p.file_name().unwrap().to_str(), std::fs::read(&p).unwrap()), (Some("ficha.pdf"), pdf("bien")));
        assert!(std::fs::metadata(&p).unwrap().permissions().readonly());
        // CA‑06b: en NTFS la copia lleva la marca de internet, y sus bytes son los mismos.
        #[cfg(windows)]
        assert!(std::fs::read_to_string(format!("{}:Zone.Identifier", p.display())).unwrap().contains("ZoneId=3"));
        // Cambiar la copia no cambia la siguiente.
        set_read_only(&p, false);
        std::fs::write(&p, b"otra cosa").unwrap();
        assert_eq!(std::fs::read(open(&a).unwrap()).unwrap(), pdf("bien"));
        for name in ["..\\..\\x.pdf", "CON.pdf", "fi\u{202E}cha.pdf", "ficha.exe", "../x.pdf"] {
            let e = open(&Attachment { file_name: name.into(), ..a.clone() }).unwrap_err();
            assert!(e.contains("no se puede usar"), "{e}");
        }
        // Un programa que otro metió con nombre de PDF y con su huella correcta.
        assert!(open(&listed("ficha.pdf", b"MZ programa")).unwrap_err().contains("no es un PDF"));
        // Otras pruebas usan la misma carpeta al mismo tiempo: se busca por su nombre.
        let left = |name: &str| {
            let all = std::fs::read_dir(workspace().unwrap().path()).unwrap().flatten();
            all.filter(|e| e.path().join(name).exists()).count()
        };
        let named = |name: &str, data| Attachment { file_name: name.into(), data, ..a.clone() };
        open(&named("completa.pdf", a.data.clone())).unwrap();
        assert_eq!(left("completa.pdf"), 1);
        assert!(open(&named("cortada.pdf", AttachmentBlob::stored(13, 13, broken()))).is_err());
        assert_eq!(left("cortada.pdf"), 0, "no queda copia de lo que se alcanzó a leer");
    }

    /// CA‑05c y CA‑08a a CA‑08d.
    #[test]
    fn a_copy_is_saved_whole_or_not_at_all() {
        let dir = tempfile::tempdir().unwrap();
        let files = || {
            let mut v: Vec<_> = std::fs::read_dir(dir.path()).unwrap().flatten().map(|e| e.file_name()).collect();
            v.sort();
            v
        };
        let a = listed("ficha.pdf", &pdf("bien"));
        let to = dir.path().join("copia.pdf");
        let export = |a: &Attachment, replace| export(a, FileKind::Project, &to, replace, &Control::new());
        export(&a, false).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), pdf("bien"));
        std::fs::write(&to, b"lo que ya estaba").unwrap();
        assert!(export(&a, false).unwrap_err().contains("ya hay un archivo"));
        let shorter = Attachment { data: AttachmentBlob::stored(13, 12, broken()), ..a.clone() };
        let unreadable = Attachment { data: AttachmentBlob::stored(13, 13, broken()), ..a.clone() };
        let altered = Attachment { data: AttachmentBlob::new(pdf("mal ")), ..a.clone() };
        for bad in [&shorter, &unreadable, &altered] {
            assert!(export(bad, true).is_err());
            assert_eq!(std::fs::read(&to).unwrap(), b"lo que ya estaba");
        }
        assert!(can_export(&shorter, FileKind::Project).is_err(), "se dice antes de preguntar dónde");
        assert_eq!(files(), ["copia.pdf"], "sin temporales");
        let canceled = Control::new();
        canceled.cancel();
        assert!(super::export(&a, FileKind::Project, &to, true, &canceled).unwrap_err().contains("canceló"));
        assert_eq!((files().len(), std::fs::read(&to).unwrap()), (1, b"lo que ya estaba".to_vec()));
        export(&a, true).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), pdf("bien"));
        assert!(super::export(&a, FileKind::Project, &dir.path().join("no/x.pdf"), false, &Control::new()).is_err());
        // Nunca en el lugar de una obra o de una biblioteca, aunque se confirme.
        for (name, before) in [
            ("obra.neodapus", &b"rota"[..]),
            ("OBRA.NEODAPUSLIB", b""),
            ("sin extension", b"SQLite format 3\0lo demas"),
        ] {
            let own = dir.path().join(name);
            std::fs::write(&own, before).unwrap();
            let e = super::export(&a, FileKind::Project, &own, true, &Control::new()).unwrap_err();
            assert!(e.contains("se perdería completa") && std::fs::read(&own).unwrap() == before, "{e}");
        }
    }

    /// CA‑02b: el nombre se conserva; la copia temporal se acorta si el sistema no lo admite.
    #[test]
    fn a_long_name_in_another_alphabet_still_opens() {
        let name = format!("{}.pdf", "日".repeat(176));
        check_file_name(&name).unwrap();
        let p = copy_to_open(&listed(&name, &pdf("")), FileKind::Project, &Control::new()).unwrap();
        assert!(p.to_string_lossy().ends_with(".pdf"));
        assert_eq!(short_enough("Ω 日本.pdf"), "Ω 日本.pdf");
    }

    #[test]
    fn leftovers_are_deleted_and_an_open_window_is_not_touched() {
        let dir = tempfile::tempdir().unwrap();
        let open = Workspace::create_in(dir.path()).unwrap();
        let dead = dir.path().join(format!("{FOLDER_PREFIX}muerta"));
        std::fs::create_dir_all(dead.join("abrir-1")).unwrap();
        std::fs::write(dead.join(LOCK_NAME), b"").unwrap();
        std::fs::write(dead.join("abrir-1/ficha.pdf"), b"x").unwrap();
        set_read_only(&dead.join("abrir-1/ficha.pdf"), true);
        std::fs::create_dir(dir.path().join("de otro programa")).unwrap();
        // Un «Guardar como» que se cortó, anotado; y una nota que apunta a otra cosa.
        let (half, mine) = (dir.path().join(format!("{STAGED_PREFIX}x")), dir.path().join("obra.neodapus"));
        for (i, p) in [&half, &mine].into_iter().enumerate() {
            std::fs::write(p, b"x").unwrap();
            std::fs::write(dead.join(format!("{i}{PENDING_SUFFIX}")), p.as_os_str().as_encoded_bytes()).unwrap();
        }
        assert_eq!(Workspace::clean_leftovers(dir.path()), 1);
        assert!(!half.exists() && mine.is_file());
        assert!(!dead.exists() && open.path().is_dir() && dir.path().join("de otro programa").is_dir());
        let p = open.path().to_path_buf();
        drop(open);
        assert!(!p.exists());
    }

    /// Cancelar mientras se copia a la carpeta temporal se atiende en la siguiente parte.
    #[test]
    fn canceling_does_not_wait_for_the_whole_temporary_copy() {
        struct Slow<'a>(Vec<u8>, &'a Control);
        impl Write for Slow<'_> {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.0.extend_from_slice(buf);
                if self.0.len() == 2 * PIECE {
                    self.1.cancel();
                }
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let bytes: Vec<u8> = (0..4 * PIECE + 7).map(|i| i as u8).collect();
        let (control, whole) = (Control::new(), Control::new());
        let mut slow = Slow(Vec::new(), &control);
        assert!(write_pieces(&mut slow, &bytes, &control).is_err());
        assert_eq!(slow.0.len(), 2 * PIECE);
        let mut all = Vec::new();
        write_pieces(&mut all, &bytes, &whole).unwrap();
        assert_eq!(all, bytes);
    }

    #[test]
    fn a_content_set_aside_can_still_be_read_and_is_deleted_when_nobody_uses_it() {
        let data = AttachmentBlob::new(vec![9; PIECE + 3]);
        let copy = data.clone();
        keep_aside(&data, &Control::new()).unwrap();
        assert_eq!(copy.read_all().unwrap(), vec![9; PIECE + 3]);
        let w = workspace().unwrap();
        let kept = w.keep(3, |f| f.write_all(b"abc")).unwrap();
        let path = kept.path.clone();
        assert!(path.is_file());
        drop(kept);
        assert!(!path.exists());
        assert!(w.keep(4, |f| f.write_all(b"abc")).is_err());
        assert!(matches!(
            keep_aside(&AttachmentBlob::stored(3, 3, broken()), &Control::new()),
            Err(CopyError::Read(_))
        ));
    }
}
