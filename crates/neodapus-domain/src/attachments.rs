//! Documentos adjuntos: de quién son, su contenido y las reglas de su nombre
//! (`docs/DISEÑO_M1.2.md` §5.9 y §5.12).
//!
//! El contenido no se carga al abrir un archivo (bitácora D‑055): [`AttachmentBlob`] sabe
//! cuánto mide y de dónde leerlo. Quien lo use comprueba antes su huella.

use std::fmt;
use std::io::{self, Write};
use std::sync::{Arc, RwLock};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::check::{check_text, is_invisible};
use crate::error::DomainError;
use crate::resource::ResourceId;
use crate::table::Entity;

/// Tamaño máximo de un adjunto: 25 MB (RN‑56).
pub const MAX_ATTACHMENT_BYTES: usize = 25 * 1024 * 1024;
/// Lo que caben todos los adjuntos de una obra o biblioteca: 300 MB (RN‑56).
pub const MAX_ATTACHMENTS_TOTAL: u64 = 300 * 1024 * 1024;
/// Desde aquí se avisa que se están llenando: 80 %.
pub const ATTACHMENTS_WARNING: u64 = MAX_ATTACHMENTS_TOTAL / 10 * 8;
/// Largo máximo del nombre, en puntos de código (RN‑58).
pub const MAX_FILE_NAME_CHARS: usize = 180;
/// Largo máximo de la descripción, en puntos de código (M1.2.8, detalle 28).
pub const MAX_ATTACHMENT_DESCRIPTION: usize = 256;
/// Algoritmo de la huella (DP‑17).
pub const HASH_ALGORITHM: &str = "sha256";

/// Dueño de un adjunto: exactamente uno (RN‑56).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AttachmentOwner {
    Resource(ResourceId),
    Supplier(u64),
    Quote(u64),
}

/// Tamaño de cada parte al leer o escribir un contenido.
pub const PIECE: usize = 256 * 1024;

/// Lugar donde está guardado un contenido que no se cargó en memoria: el archivo de la
/// obra o una copia de la sesión.
pub trait StoredContent: fmt::Debug + Send + Sync {
    /// Escribe el contenido completo en `out`, desde el principio y por partes. Devuelve
    /// cuántos bytes entregó. Si `out` da un error, se detiene y lo regresa.
    fn copy_to(&self, out: &mut dyn Write) -> io::Result<u64>;
}

#[derive(Clone)]
enum Source {
    Memory(Arc<Vec<u8>>),
    Stored(Arc<dyn StoredContent>),
}

struct Content {
    /// Lo que mide de verdad, en bytes.
    len: u64,
    /// Cambia al guardar: el contenido pasa de la carpeta temporal al archivo, y al revés
    /// cuando se quita. Lo comparten todas las copias, también las de deshacer.
    source: RwLock<Source>,
}

/// Contenido de un adjunto. Clonarlo no copia los bytes.
#[derive(Clone)]
pub struct AttachmentBlob {
    /// Lo que se anotó que mide. Distinto de lo que mide de verdad quiere decir que otro
    /// programa cambió el archivo: se conserva para que se note.
    registered: u64,
    content: Arc<Content>,
}

impl AttachmentBlob {
    /// Un contenido que está en memoria.
    pub fn new(bytes: Vec<u8>) -> Self {
        let len = bytes.len() as u64;
        Self::with(len, len, Source::Memory(Arc::new(bytes)))
    }

    /// Un contenido guardado: lo anotado, lo que mide y de dónde se lee.
    pub fn stored(registered: u64, len: u64, from: Arc<dyn StoredContent>) -> Self {
        Self::with(registered, len, Source::Stored(from))
    }

    fn with(registered: u64, len: u64, source: Source) -> Self {
        Self { registered, content: Arc::new(Content { len, source: RwLock::new(source) }) }
    }

    /// Tamaño anotado, en bytes.
    pub fn size(&self) -> u64 {
        self.registered
    }

    /// Lo que mide de verdad.
    pub fn len(&self) -> u64 {
        self.content.len
    }

    pub fn is_empty(&self) -> bool {
        self.content.len == 0
    }

    fn source(&self) -> Source {
        self.content.source.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Escribe el contenido completo en `out`, por partes. No comprueba la huella. Es un error
    /// si entrega otra cantidad de bytes que la que mide.
    pub fn copy_to(&self, out: &mut dyn Write) -> io::Result<()> {
        let given = match self.source() {
            Source::Memory(b) => {
                b.chunks(PIECE).try_for_each(|c| out.write_all(c))?;
                b.len() as u64
            }
            Source::Stored(s) => s.copy_to(out)?,
        };
        if given == self.len() {
            Ok(())
        } else {
            Err(io::Error::new(io::ErrorKind::UnexpectedEof, "el contenido no está completo"))
        }
    }

    /// El contenido completo, en memoria.
    pub fn read_all(&self) -> io::Result<Vec<u8>> {
        let mut out = Vec::with_capacity(usize::try_from(self.len()).unwrap_or_default());
        self.copy_to(&mut out)?;
        Ok(out)
    }

    /// Desde ahora este contenido, en todas sus copias, se lee de otro lugar. Quien la llama
    /// ya escribió ahí los mismos bytes.
    pub fn moved_to(&self, place: Arc<dyn StoredContent>) {
        *self.content.source.write().unwrap_or_else(|e| e.into_inner()) = Source::Stored(place);
    }

    /// Otro contenido, por ahora en el mismo lugar que este. Lo que se copia a otra obra o
    /// biblioteca lo lleva, para que guardar una no le cambie a la otra de dónde leer.
    pub fn separate(&self) -> Self {
        Self::with(self.registered, self.len(), self.source())
    }

    /// `true` si las dos son copias del mismo contenido, sin leerlo.
    pub fn is_same_content(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.content, &o.content)
    }
}

/// Dos contenidos en memoria se comparan byte por byte. Uno guardado no se lee para
/// comparar: cuentan sus medidas, y la huella que el adjunto lleva aparte.
impl PartialEq for AttachmentBlob {
    fn eq(&self, o: &Self) -> bool {
        self.registered == o.registered
            && self.content.len == o.content.len
            && (self.is_same_content(o)
                || match (self.source(), o.source()) {
                    (Source::Memory(a), Source::Memory(b)) => a == b,
                    _ => true,
                })
    }
}

impl Eq for AttachmentBlob {}

impl fmt::Debug for AttachmentBlob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AttachmentBlob({} bytes)", self.len())
    }
}

impl Serialize for AttachmentBlob {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.read_all().map_err(serde::ser::Error::custom)?.serialize(s)
    }
}

impl<'de> Deserialize<'de> for AttachmentBlob {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Vec::<u8>::deserialize(d).map(Self::new)
    }
}

/// Documento adjunto.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: u64,
    pub owner: AttachmentOwner,
    pub file_name: String,
    pub media_type: String,
    pub hash_algorithm: String,
    pub hash: String,
    pub added: DateTime<Utc>,
    pub description: String,
    pub data: AttachmentBlob,
}

impl Entity for Attachment {
    const WHAT: &'static str = "documentos adjuntos";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    /// Lo que se exige también a uno que ya está en un archivo. Un nombre peligroso que puso
    /// otro programa no impide abrir la obra: impide abrir ese documento.
    fn check(&self) -> Result<(), DomainError> {
        check_text("nombre del adjunto", &self.file_name, 1, MAX_FILE_NAME_CHARS)?;
        if self.data.size() > MAX_ATTACHMENT_BYTES as u64 {
            return Err(DomainError::InvalidValue {
                field: "adjunto",
                reason: format!("«{}» pesa más de 25 MB", self.file_name),
            });
        }
        Ok(())
    }
}

/// Nombres que Windows reserva para dispositivos, también con extensión.
const RESERVED: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];

fn is_reserved(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or_default().trim_end().to_uppercase();
    let numbered = |p: &str| {
        base.strip_prefix(p).is_some_and(|n| {
            let mut c = n.chars();
            matches!((c.next(), c.next()), (Some('1'..='9' | '¹' | '²' | '³'), None))
        })
    };
    RESERVED.contains(&base.as_str()) || numbered("COM") || numbered("LPT")
}

/// La última parte de una ruta: el nombre del archivo, sin su carpeta.
pub fn last_component(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or_default()
}

/// RN‑58 y M1.2.8, detalle 13: un nombre que se puede usar en Windows, que no esconde nada
/// y que no trae una ruta. Se revisa al agregar y otra vez al abrir.
pub fn check_file_name(name: &str) -> Result<(), DomainError> {
    let bad = |reason: String| Err(DomainError::InvalidValue { field: "nombre del documento", reason });
    if name.trim().is_empty() {
        return bad("está vacío".into());
    }
    let n = name.chars().count();
    if n > MAX_FILE_NAME_CHARS {
        return bad(format!("mide {n} caracteres y se admiten {MAX_FILE_NAME_CHARS}"));
    }
    for c in name.chars() {
        let code = c as u32;
        match c {
            '/' | '\\' => return bad("trae una ruta y solo se admite el nombre".into()),
            '<' | '>' | ':' | '"' | '|' | '?' | '*' => {
                return bad(format!("tiene «{c}», que Windows no admite en un nombre"));
            }
            c if c.is_control() => return bad(format!("tiene un carácter de control (U+{code:04X})")),
            c if is_invisible(c) => return bad(format!("tiene un carácter que no se ve (U+{code:04X})")),
            _ => {}
        }
    }
    if name.ends_with(|c: char| c == '.' || c.is_whitespace()) {
        return bad("termina en punto o en espacio".into());
    }
    if is_reserved(name) {
        return bad(format!("«{name}» es un nombre reservado de Windows"));
    }
    Ok(())
}

/// La descripción de un documento, como se guarda: sin espacios en los extremos, de un solo
/// renglón y de hasta 256 puntos de código. Nunca se recorta.
pub fn clean_attachment_description(text: &str) -> Result<String, DomainError> {
    let bad = |reason: String| Err(DomainError::InvalidValue { field: "descripción del documento", reason });
    let t = text.trim();
    let n = t.chars().count();
    if n > MAX_ATTACHMENT_DESCRIPTION {
        return bad(format!("mide {n} caracteres y se admiten {MAX_ATTACHMENT_DESCRIPTION}"));
    }
    match t.chars().find(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')) {
        Some('\n' | '\r' | '\u{2028}' | '\u{2029}') => bad("va en un solo renglón".into()),
        Some(c) => bad(format!("tiene un carácter que no se admite (U+{:04X})", c as u32)),
        None => Ok(t.to_string()),
    }
}

/// Un tamaño como se lee en un mensaje: «820 bytes», «45.2 KB», «1.9 MB».
pub fn size_text(bytes: u64) -> String {
    let tenths = |unit: u64| {
        let t = (u128::from(bytes) * 10 + u128::from(unit) / 2) / u128::from(unit);
        format!("{}.{}", t / 10, t % 10)
    };
    match bytes {
        0..1024 => format!("{bytes} byte{}", if bytes == 1 { "" } else { "s" }),
        1024..1_048_576 => format!("{} KB", tenths(1024)),
        _ => format!("{} MB", tenths(1024 * 1024)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_the_last_part_of_the_path() {
        for p in ["ficha.pdf", "..\\ficha.pdf", "C:/ficha.pdf", "C:\\obra\\ficha.pdf", "/x/y\\ficha.pdf"] {
            assert_eq!(last_component(p), "ficha.pdf", "{p}");
        }
        assert_eq!(last_component("carpeta/"), "");
    }

    /// CA‑02a y CA‑02b.
    #[test]
    fn dangerous_names_are_rejected_and_accents_are_not() {
        let rejected = [
            "fi\u{7}cha.pdf",
            "ficha\u{202E}fdp.exe",
            "fi\u{200B}cha.pdf",
            "fi\u{AD}cha.pdf",
            "CON.pdf",
            "con",
            "Aux.txt",
            "LPT1.txt",
            "COM¹.pdf",
            "lpt².dxf",
            "CON .pdf",
            "nul.tar.pdf",
            "ficha.pdf.",
            "ficha.pdf ",
            "ficha.pdf\u{A0}",
            "..\\ficha.pdf",
            "C:/ficha.pdf",
            "a:b.pdf",
            "¿qué?.pdf",
            "a|b.pdf",
            "",
            "  ",
            "..",
        ];
        for n in rejected {
            assert!(check_file_name(n).is_err(), "{n:?}");
        }
        for n in [
            "Ficha técnica Ñandú.pdf",
            "Ω 日本.pdf",
            "ficha te\u{301}cnica.pdf",
            "COM10.pdf",
            "CONTRATO.pdf",
            "LPT.pdf",
        ] {
            check_file_name(n).unwrap();
        }
        let long = |n: usize| format!("{}.pdf", "ñ".repeat(n - 4));
        check_file_name(&long(180)).unwrap();
        assert!(check_file_name(&long(181)).unwrap_err().to_string().contains("mide 181"));
    }

    /// CA‑12.
    #[test]
    fn a_description_is_one_line_of_up_to_256_code_points() {
        let text = |n: usize| format!("{}😀", "ñ".repeat(n - 1));
        assert_eq!(clean_attachment_description(&format!("  {} ", text(256))).unwrap(), text(256));
        assert!(clean_attachment_description(&text(257)).unwrap_err().to_string().contains("mide 257"));
        for bad in ["uno\ndos", "uno\r\ndos", "uno\u{2028}dos", "uno\u{0}", "uno\tdos"] {
            assert!(clean_attachment_description(bad).is_err(), "{bad:?}");
        }
        assert_eq!(clean_attachment_description(" ").unwrap(), "");
    }

    #[derive(Debug)]
    struct Elsewhere(Vec<u8>);
    impl StoredContent for Elsewhere {
        fn copy_to(&self, out: &mut dyn Write) -> io::Result<u64> {
            out.write_all(&self.0).map(|()| self.0.len() as u64)
        }
    }

    #[test]
    fn every_copy_follows_the_content_when_it_moves() {
        let a = AttachmentBlob::new(vec![1, 2, 3]);
        let copy = a.clone();
        a.moved_to(Arc::new(Elsewhere(vec![1, 2, 3])));
        assert_eq!(copy.read_all().unwrap(), [1, 2, 3]);
        assert!(copy.is_same_content(&a) && copy == a);
        assert_ne!(AttachmentBlob::new(vec![1, 2]), AttachmentBlob::new(vec![1, 3]));
        assert_ne!(AttachmentBlob::new(vec![1, 2]), AttachmentBlob::new(vec![1, 2, 3]));
    }

    #[test]
    fn a_short_or_long_reading_is_an_error() {
        let given = |n: usize| AttachmentBlob::stored(3, 3, Arc::new(Elsewhere(vec![0; n])));
        assert!(given(2).read_all().is_err() && given(4).read_all().is_err());
        assert_eq!(given(3).read_all().unwrap().len(), 3);
    }

    #[test]
    fn sizes_are_readable() {
        for (n, t) in [(0, "0 bytes"), (1, "1 byte"), (1023, "1023 bytes"), (1536, "1.5 KB"), (26_214_400, "25.0 MB")] {
            assert_eq!(size_text(n), t);
        }
    }
}
