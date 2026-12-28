//! Qué tipo de documento es un archivo, por su contenido y no solo por su extensión
//! (RN‑59 y `docs/DISEÑO_M1.2.md` §5.12). La lista es cerrada: lo que no está no entra.
//!
//! Nada de aquí ejecuta, interpreta ni descomprime el documento completo: se leen su firma
//! y, en los de Office y ODF, la lista de sus partes.

use std::io::{Cursor, Read};

/// Tipos que se admiten.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DocumentType {
    Pdf,
    Png,
    Jpeg,
    Gif,
    Webp,
    Tiff,
    Bmp,
    Heic,
    Docx,
    Xlsx,
    Pptx,
    Odt,
    Ods,
    Txt,
    Csv,
    Dxf,
    Dwg,
}

impl DocumentType {
    pub const ALL: [DocumentType; 17] = [
        Self::Pdf,
        Self::Png,
        Self::Jpeg,
        Self::Gif,
        Self::Webp,
        Self::Tiff,
        Self::Bmp,
        Self::Heic,
        Self::Docx,
        Self::Xlsx,
        Self::Pptx,
        Self::Odt,
        Self::Ods,
        Self::Txt,
        Self::Csv,
        Self::Dxf,
        Self::Dwg,
    ];

    /// Extensiones, en minúsculas.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Pdf => &["pdf"],
            Self::Png => &["png"],
            Self::Jpeg => &["jpg", "jpeg"],
            Self::Gif => &["gif"],
            Self::Webp => &["webp"],
            Self::Tiff => &["tif", "tiff"],
            Self::Bmp => &["bmp"],
            Self::Heic => &["heic"],
            Self::Docx => &["docx"],
            Self::Xlsx => &["xlsx"],
            Self::Pptx => &["pptx"],
            Self::Odt => &["odt"],
            Self::Ods => &["ods"],
            Self::Txt => &["txt"],
            Self::Csv => &["csv"],
            Self::Dxf => &["dxf"],
            Self::Dwg => &["dwg"],
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Pdf => "PDF",
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::Gif => "GIF",
            Self::Webp => "WEBP",
            Self::Tiff => "TIFF",
            Self::Bmp => "BMP",
            Self::Heic => "HEIC",
            Self::Docx => "documento de Word",
            Self::Xlsx => "hoja de Excel",
            Self::Pptx => "presentación de PowerPoint",
            Self::Odt => "texto de OpenDocument",
            Self::Ods => "hoja de OpenDocument",
            Self::Txt => "texto",
            Self::Csv => "CSV",
            Self::Dxf => "DXF",
            Self::Dwg => "DWG",
        }
    }

    /// Tipo de medio que se anota en el archivo.
    pub fn media_type(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
            Self::Tiff => "image/tiff",
            Self::Bmp => "image/bmp",
            Self::Heic => "image/heic",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Pptx => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            Self::Odt => "application/vnd.oasis.opendocument.text",
            Self::Ods => "application/vnd.oasis.opendocument.spreadsheet",
            Self::Txt => "text/plain",
            Self::Csv => "text/csv",
            Self::Dxf => "image/vnd.dxf",
            Self::Dwg => "image/vnd.dwg",
        }
    }

    /// El tipo que dice la extensión de un nombre: la última.
    pub fn from_name(name: &str) -> Option<Self> {
        let ext = name.rsplit_once('.')?.1.to_lowercase();
        Self::ALL.into_iter().find(|t| t.extensions().contains(&ext.as_str()))
    }

    fn is_text(self) -> bool {
        matches!(self, Self::Txt | Self::Csv | Self::Dxf)
    }
}

/// Lo que se averiguó de un documento que sí se admite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identified {
    pub kind: DocumentType,
    /// Un texto que no es UTF‑8 y cabe en Windows‑1252: puede estar en otra codificación de
    /// un byte y no hay manera de confirmarlo.
    pub unconfirmed: bool,
}

/// Las extensiones admitidas, para el mensaje y para la ventana de elegir archivo.
pub fn allowed_extensions() -> Vec<&'static str> {
    DocumentType::ALL.into_iter().flat_map(|t| t.extensions().iter().copied()).collect()
}

/// Comprueba que el contenido sea de un tipo admitido y que la extensión lo diga. El error
/// es el motivo, para completar «ficha.pdf no se agregó. …».
pub fn identify(name: &str, bytes: &[u8]) -> Result<Identified, String> {
    let Some(kind) = DocumentType::from_name(name) else {
        let list = allowed_extensions().join(", ");
        return Err(match name.rsplit_once('.') {
            Some((_, ext)) => format!("Los archivos .{} no se admiten. Se admiten: {list}", ext.to_lowercase()),
            None => format!("Su nombre no tiene extensión. Se admiten: {list}"),
        });
    };
    if bytes.is_empty() {
        return Err("El archivo está vacío".into());
    }
    if kind.is_text() {
        return identify_text(kind, bytes);
    }
    let unconfirmed = false;
    if matches!(
        kind,
        DocumentType::Docx | DocumentType::Xlsx | DocumentType::Pptx | DocumentType::Odt | DocumentType::Ods
    ) {
        return check_package(kind, bytes).map(|()| Identified { kind, unconfirmed });
    }
    match signature(bytes).or_else(|| late_pdf(kind, bytes)) {
        Some(found) if found == kind => Ok(Identified { kind, unconfirmed }),
        Some(found) => Err(format!("Su extensión dice {} y su contenido es {}", kind.label(), found.label())),
        None => Err(format!("Su contenido no es un {}", kind.label())),
    }
}

// ---------------------------------------------------------------- firmas

/// Un PDF puede traer algo antes de su inicio, como lo que le agrega un servidor de correo.
/// Los lectores lo buscan en los primeros 1024 bytes (ISO 32000‑1, anexo H, nota 13). Vale
/// solo si el nombre ya dice que es un PDF y lo de antes no es de otro tipo.
fn late_pdf(kind: DocumentType, b: &[u8]) -> Option<DocumentType> {
    const REACH: usize = 1024;
    let start = &b[..b.len().min(REACH)];
    let found = kind == DocumentType::Pdf && !start.starts_with(b"MZ") && start.windows(5).any(|w| w == b"%PDF-");
    found.then_some(kind)
}

fn signature(b: &[u8]) -> Option<DocumentType> {
    use DocumentType as T;
    let at = |i: usize, s: &[u8]| b.get(i..i + s.len()) == Some(s);
    if at(0, b"%PDF-") {
        return Some(T::Pdf);
    }
    if at(0, b"\x89PNG\r\n\x1a\n") {
        return Some(T::Png);
    }
    if at(0, b"\xff\xd8\xff") {
        return Some(T::Jpeg);
    }
    if at(0, b"GIF87a") || at(0, b"GIF89a") {
        return Some(T::Gif);
    }
    if at(0, b"RIFF") && at(8, b"WEBP") {
        return Some(T::Webp);
    }
    if [&b"II*\0"[..], b"MM\0*", b"II+\0", b"MM\0+"].iter().any(|s| at(0, s)) {
        return Some(T::Tiff);
    }
    if at(0, b"BM") && b.get(14..18).is_some_and(|h| matches!(h, [12 | 40 | 52 | 56 | 64 | 108 | 124, 0, 0, 0])) {
        return Some(T::Bmp);
    }
    if is_heic(b) {
        return Some(T::Heic);
    }
    // Todas las versiones de DWG empiezan con «AC» y cuatro cifras: AC1015, AC1032.
    if at(0, b"AC") && b.get(2..6).is_some_and(|v| v.iter().all(u8::is_ascii_digit)) {
        return Some(T::Dwg);
    }
    None
}

/// La primera caja de un HEIC es «ftyp» y dice que es compatible con HEVC. AVIF usa la
/// misma caja con otras marcas y no se admite.
fn is_heic(b: &[u8]) -> bool {
    const BRANDS: [&[u8]; 8] = [b"heic", b"heix", b"hevc", b"hevx", b"heim", b"heis", b"hevm", b"hevs"];
    let (Some(len), Some(b"ftyp")) = (b.get(0..4), b.get(4..8)) else { return false };
    let len = u32::from_be_bytes([len[0], len[1], len[2], len[3]]) as usize;
    let Some(body) = b.get(8..len).filter(|x| x.len() >= 8 && x.len() <= 4096) else { return false };
    // La marca principal, su versión y después las compatibles.
    let brands = std::iter::once(&body[0..4]).chain(body[8..].as_chunks::<4>().0.iter().map(|x| &x[..]));
    brands.into_iter().any(|x| BRANDS.contains(&x))
}

// ---------------------------------------------------------------- Office y ODF

/// Lo que puede medir en total un documento de Office ya descomprimido. Uno real de 25 MB
/// queda muy abajo; uno hecho para inflarse, muy arriba.
const MAX_INFLATED: u64 = 1024 * 1024 * 1024;
/// Partes que puede tener.
const MAX_PARTS: usize = 20_000;
/// Lo que se lee de la lista de tipos.
const MAX_MANIFEST: u64 = 4 * 1024 * 1024;

fn check_package(kind: DocumentType, bytes: &[u8]) -> Result<(), String> {
    use DocumentType as T;
    let label = kind.label();
    if bytes.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1") {
        return Err(format!(
            "Es un documento con contraseña o de un formato antiguo de Office. Guárdelo sin contraseña como {label} \
             o como PDF"
        ));
    }
    if !bytes.starts_with(b"PK\x03\x04") {
        return Err(format!("Su contenido no es el de un archivo .{}", kind.extensions()[0]));
    }
    let broken = || format!("Su contenido está dañado: no se puede leer como {label}");
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| broken())?;
    if zip.len() > MAX_PARTS {
        return Err("Tiene demasiadas partes para ser un documento normal".into());
    }
    let mut total: u64 = 0;
    let mut names = Vec::with_capacity(zip.len());
    for i in 0..zip.len() {
        let part = zip.by_index_raw(i).map_err(|_| broken())?;
        total = total.saturating_add(part.size());
        names.push(part.name().replace('\\', "/").to_lowercase());
    }
    if total > MAX_INFLATED {
        return Err("Está hecho para ocupar mucho más de lo que pesa al abrirlo".into());
    }
    let odf = matches!(kind, T::Odt | T::Ods);
    let list = if odf { "mimetype" } else { "[Content_Types].xml" };
    let mut text = Vec::new();
    match zip.by_name(list) {
        Ok(part) => part.take(MAX_MANIFEST + 1).read_to_end(&mut text).map(drop).map_err(|_| broken())?,
        Err(_) => return Err(format!("Es un archivo comprimido y no un documento de tipo {label}")),
    }
    if text.len() as u64 > MAX_MANIFEST {
        return Err("La lista de sus partes es demasiado grande para ser un documento normal".into());
    }
    let text = plain(&String::from_utf8_lossy(&text)).to_lowercase();
    let macros = names.iter().any(|n| {
        n.ends_with("vbaproject.bin")
            || n.ends_with("vbadata.xml")
            || n.contains("macrosheets/")
            || (odf && (n.starts_with("basic/") || n.starts_with("scripts/")))
    });
    if macros || text.contains("macroenabled") || text.contains("vbaproject") || text.contains("macrosheet") {
        return Err("Trae macros. Guárdelo sin macros o como PDF".into());
    }
    let main = match kind {
        T::Docx => "wordprocessingml.document.main+xml",
        T::Xlsx => "spreadsheetml.sheet.main+xml",
        T::Pptx => "presentationml.presentation.main+xml",
        _ => {
            return if text.trim() == kind.media_type() {
                Ok(())
            } else {
                Err(format!("Su contenido es de otro tipo de documento, no {label}"))
            };
        }
    };
    if text.contains(main) { Ok(()) } else { Err(format!("Su contenido es de otro tipo de documento, no {label}")) }
}

/// Un XML con sus letras escritas por número (`&#69;`, `&#x45;`) como letras. Solo sirve para
/// buscar en él.
fn plain(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(i) = rest.find("&#") {
        out.push_str(&rest[..i]);
        let code = &rest[i + 2..];
        let end = code.bytes().take(12).position(|b| b == b';');
        let letter = end.and_then(|n| {
            let hex = code[..n].strip_prefix(['x', 'X']);
            hex.map_or_else(|| code[..n].parse().ok(), |h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32)
        });
        match (letter, end) {
            (Some(c), Some(n)) => {
                out.push(c);
                rest = &code[n + 1..];
            }
            _ => {
                out.push_str("&#");
                rest = code;
            }
        }
    }
    out + rest
}

// ---------------------------------------------------------------- textos

/// Bytes que Windows‑1252 no usa.
const UNUSED_1252: [u8; 5] = [0x81, 0x8D, 0x8F, 0x90, 0x9D];

/// Un texto en UTF‑8, o uno que cabe en Windows‑1252. No se afirma con qué codificación se
/// escribió ni se cambia un solo byte.
fn identify_text(kind: DocumentType, b: &[u8]) -> Result<Identified, String> {
    let save = match kind {
        DocumentType::Csv => "En Excel, guárdelo como «CSV UTF‑8 (delimitado por comas)»",
        DocumentType::Dxf => "Guárdelo de nuevo en UTF‑8 o como PDF",
        _ => "Guárdelo de nuevo en UTF‑8",
    };
    let neither = || format!("Su texto no está en UTF‑8 ni en Windows‑1252. {save}");
    if b.starts_with(b"AutoCAD Binary DXF") {
        return Err("Es un DXF binario y se admite el de texto. Guárdelo como DXF ASCII o como PDF".into());
    }
    if b.starts_with(b"\xff\xfe") || b.starts_with(b"\xfe\xff") {
        return Err(neither()); // UTF‑16
    }
    // El fin de archivo antiguo solo se admite al final.
    let body = b.strip_suffix(b"\x1a").unwrap_or(b);
    let control = |c: &u8| (*c < 0x20 && !matches!(c, b'\t' | b'\n' | b'\r' | 0x0C)) || *c == 0x7F;
    if let Some(c) = body.iter().find(|c| control(c)) {
        return Err(format!("No es un texto: trae el carácter de control {c:02X}"));
    }
    let utf8 = std::str::from_utf8(b).is_ok();
    if !utf8 && b.iter().any(|c| UNUSED_1252.contains(c)) {
        return Err(neither());
    }
    if kind == DocumentType::Dxf {
        check_dxf(body, utf8)?;
    }
    Ok(Identified { kind, unconfirmed: !utf8 })
}

/// Un DXF de texto va en pares de renglones: un código y su valor. Abre con una sección
/// (después de sus comentarios) y termina con su marca de fin.
fn check_dxf(body: &[u8], utf8: bool) -> Result<(), String> {
    let body = body.strip_prefix(b"\xef\xbb\xbf").unwrap_or(body);
    let line = |l: &[u8]| String::from_utf8_lossy(l).trim().to_string();
    let mut lines: Vec<String> = body.split(|c| *c == b'\n').map(line).collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    let bad = || Err("Su contenido no tiene la estructura de un DXF de texto".to_string());
    if lines.len() < 4 || !lines.len().is_multiple_of(2) {
        return bad();
    }
    let pairs: Vec<(&str, &str)> = lines.as_chunks().0.iter().map(|[a, b]| (a.as_str(), b.as_str())).collect();
    let first = pairs.iter().find(|(code, _)| *code != "999");
    if first != Some(&("0", "SECTION")) || pairs.last() != Some(&("0", "EOF")) {
        return bad();
    }
    let page = pairs.windows(2).find(|w| w[0] == ("9", "$DWGCODEPAGE")).map(|w| w[1].1.to_uppercase());
    match page {
        Some(p) if !utf8 && !["ANSI_1252", "1252", "DOS1252"].contains(&p.as_str()) => Err(format!(
            "Declara la codificación {p}, y se admiten UTF‑8 y Windows‑1252. Guárdelo de nuevo en UTF‑8 o como PDF"
        )),
        _ => Ok(()),
    }
}

/// Lo que se avisa de un texto que entró sin poder confirmar su codificación.
pub fn unconfirmed_notice(name: &str, kind: DocumentType) -> String {
    format!(
        "{name} se agregó tal como está. Su codificación parece Windows‑1252, pero un {} no lo dice con certeza",
        match kind {
            DocumentType::Csv => "CSV",
            DocumentType::Dxf => "DXF",
            _ => "texto",
        }
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    /// Un documento de Office u ODF con esas partes.
    pub(crate) fn package(parts: &[(&str, &str)]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in parts {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    fn types(main: &str) -> String {
        format!(
            "<Types><Override PartName=\"/x.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.{main}\"/></Types>"
        )
    }
    fn xlsx() -> String {
        types("spreadsheetml.sheet.main+xml")
    }

    fn heic(brands: &[u8]) -> Vec<u8> {
        let mut b = ((8 + brands.len()) as u32).to_be_bytes().to_vec();
        b.extend(b"ftyp");
        b.extend(brands);
        b.extend([0; 40]);
        b
    }

    #[test]
    fn a_document_is_recognized_by_its_content() {
        let mut bmp = b"BM\0\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0".to_vec();
        bmp.extend([0; 30]);
        for (name, bytes) in [
            ("a.pdf", b"%PDF-1.7\n".to_vec()),
            ("A.PDF", b"%PDF-1.4\n".to_vec()),
            ("a.png", b"\x89PNG\r\n\x1a\n....".to_vec()),
            ("a.jpeg", b"\xff\xd8\xff\xe0JFIF".to_vec()),
            ("a.gif", b"GIF89a..".to_vec()),
            ("a.webp", b"RIFF\0\0\0\0WEBPVP8 ".to_vec()),
            ("a.tif", b"II*\0\x08\0\0\0".to_vec()),
            ("a.bmp", bmp),
            ("a.heic", heic(b"heic\0\0\0\0mif1heic")),
            ("a.heic", heic(b"mif1\0\0\0\0mif1heic")),
            ("a.dwg", b"AC1032\0\0".to_vec()),
            ("a.dwg", b"AC1015\0\0".to_vec()),
            ("a.xlsx", package(&[("[Content_Types].xml", &xlsx()), ("xl/workbook.xml", "")])),
            ("a.docx", package(&[("[Content_Types].xml", &types("wordprocessingml.document.main+xml"))])),
            ("a.pptx", package(&[("[Content_Types].xml", &types("presentationml.presentation.main+xml"))])),
            ("a.odt", package(&[("mimetype", "application/vnd.oasis.opendocument.text")])),
            ("a.ods", package(&[("mimetype", "application/vnd.oasis.opendocument.spreadsheet")])),
            ("plano.final.pdf", b"%PDF-1.7".to_vec()),
        ] {
            let got = identify(name, &bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(Some(got.kind), DocumentType::from_name(name), "{name}");
            assert!(!got.unconfirmed);
        }
    }

    /// Con algo antes de su inicio, hasta donde los lectores lo buscan.
    #[test]
    fn a_pdf_may_carry_something_before_its_start() {
        let after = |n: usize| [vec![b'x'; n], b"%PDF-1.7\n".to_vec()].concat();
        for ok in [b"\xef\xbb\xbf%PDF-1.4".to_vec(), b"X-Aviso: 1\r\n%PDF-1.4".to_vec(), after(1019)] {
            assert_eq!(identify("a.pdf", &ok).map(|i| i.kind), Ok(DocumentType::Pdf));
        }
        let png = [&b"\x89PNG\r\n\x1a\n"[..], b"%PDF-1.4"].concat();
        for (name, bytes, why) in [
            ("a.pdf", after(1020), "no es un PDF"),
            ("a.pdf", b"MZ\x90%PDF-1.4".to_vec(), "no es un PDF"),
            ("a.pdf", png, "PNG"),
            ("a.png", after(3), "no es un PNG"),
        ] {
            assert!(identify(name, &bytes).unwrap_err().contains(why), "{name}");
        }
    }

    #[test]
    fn letters_written_by_number_are_read() {
        for (xml, text) in
            [("a&#69;b&#x46;&#X47;", "aEbFG"), ("&#;&#x;&#9999999999;&#", "&#;&#x;&#9999999999;&#"), ("&#ñ;x", "&#ñ;x")]
        {
            assert_eq!(plain(xml), text);
        }
    }

    #[test]
    fn a_disguised_document_is_rejected_with_its_reason() {
        let exe = b"MZ\x90\0\x03\0\0\0".to_vec();
        let with_macros = package(&[("[Content_Types].xml", &xlsx()), ("xl/vbaProject.bin", "x")]);
        let enabled = "<Types><Override ContentType=\"application/vnd.ms-excel.sheet.macroEnabled.main+xml\"/></Types>";
        let by_number = "<Types><Override ContentType=\"application/vnd.ms-word.document.macro&#69;nabled\"/></Types>";
        let in_hex = "<Types><Override ContentType=\"application/vnd.ms-office.vba&#x50;roject\"/></Types>";
        let sheet = [("[Content_Types].xml", &xlsx()[..]), ("xl/macrosheets/sheet1.xml", "")];
        for (name, bytes, why) in [
            ("a.xlsx", package(&sheet), "macros"),
            ("a.docx", package(&[("[Content_Types].xml", by_number)]), "macros"),
            ("a.docx", package(&[("[Content_Types].xml", in_hex)]), "macros"),
            ("a.pdf", exe.clone(), "no es un PDF"),
            ("plano.pdf.exe", b"%PDF-1.7".to_vec(), ".exe no se admiten"),
            ("a.pdf", b"\x89PNG\r\n\x1a\n".to_vec(), "su contenido es PNG"),
            ("a.xlsx", with_macros, "macros"),
            ("a.xlsx", package(&[("[Content_Types].xml", enabled)]), "macros"),
            ("a.xlsx", package(&[("hoja.txt", "hola")]), "archivo comprimido"),
            ("a.xlsx", package(&[("[Content_Types].xml", &types("wordprocessingml.document.main+xml"))]), "otro tipo"),
            (
                "a.odt",
                package(&[("mimetype", "application/vnd.oasis.opendocument.text"), ("Basic/x.xml", "")]),
                "macros",
            ),
            ("a.docx", b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1....".to_vec(), "contraseña"),
            ("a.docx", b"PK\x03\x04roto".to_vec(), "dañado"),
            ("a.heic", heic(b"avif\0\0\0\0avifmif1"), "no es un HEIC"),
            ("a.zip", package(&[("x", "")]), ".zip no se admiten"),
            ("ficha", b"%PDF-1.7".to_vec(), "no tiene extensión"),
            ("a.pdf", Vec::new(), "vacío"),
        ] {
            let e = identify(name, &bytes).unwrap_err();
            assert!(e.contains(why), "{name}: {e}");
        }
    }

    /// Un XLSX que dice medir más de 1 GB ya descomprimido no se descomprime ni entra.
    #[test]
    fn a_document_made_to_inflate_is_rejected_without_inflating_it() {
        let mut b = package(&[("[Content_Types].xml", &xlsx()), ("xl/worksheets/sheet1.xml", "0123456789")]);
        // El tamaño que declara la segunda parte en el directorio central.
        let at = b.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
        b[at + 24..at + 28].copy_from_slice(&0xF000_0000u32.to_le_bytes());
        assert!(identify("a.xlsx", &b).unwrap_err().contains("mucho más de lo que pesa"));
    }

    fn dxf(page: &str, text: &[u8]) -> Vec<u8> {
        let mut b = b"999\r\nhecho a mano\r\n0\r\nSECTION\r\n2\r\nHEADER\r\n9\r\n$DWGCODEPAGE\r\n3\r\n".to_vec();
        b.extend(page.as_bytes());
        b.extend(b"\r\n1\r\n");
        b.extend(text);
        b.extend(b"\r\n0\r\nENDSEC\r\n0\r\nEOF\r\n");
        b
    }

    /// CA‑10.
    #[test]
    fn a_text_is_utf8_or_fits_in_windows_1252() {
        let sure = |n: &str, b: &[u8]| assert!(!identify(n, b).unwrap().unconfirmed, "{n}");
        let doubt = |n: &str, b: &[u8]| assert!(identify(n, b).unwrap().unconfirmed, "{n}");
        let no = |n: &str, b: &[u8], why: &str| {
            let e = identify(n, b).unwrap_err();
            assert!(e.contains(why), "{n}: {e}");
        };
        sure("lista.csv", "clave,descripción\r\n1,Cañería\r\n".as_bytes());
        sure("lista.csv", b"\xef\xbb\xbfclave\r\n");
        sure("lista.txt", b"solo ASCII\x1a");
        doubt("lista.csv", b"clave,descripci\xf3n\r\n");
        // Página 850: «ó» es A2, que en Windows‑1252 es otra letra. No se puede notar.
        doubt("lista.csv", b"descripci\xa2n\r\n");
        no("lista.csv", b"descripci\x81n\r\n", "CSV UTF‑8");
        no("lista.csv", b"\xff\xfec\0l\0", "UTF‑8 ni en Windows‑1252");
        no("lista.csv", b"cla\0ve\r\n", "carácter de control 00");
        no("lista.txt", b"uno\x1ados", "carácter de control 1A");
        sure("plano.dxf", &dxf("ANSI_932", b"solo ASCII"));
        doubt("plano.dxf", &dxf("ANSI_1252", b"ca\xf1o"));
        no("plano.dxf", &dxf("ansi_932", b"ca\xf1o"), "ANSI_932");
        no("plano.dxf", b"AutoCAD Binary DXF\r\n\x1a\0\0", "binario");
        no("plano.dxf", b"hola\r\nmundo\r\n", "estructura");
        no("plano.dxf", b"0\r\nSECTION\r\n2\r\nHEADER\r\n0\r\nENDSEC\r\n", "estructura");
    }
}
