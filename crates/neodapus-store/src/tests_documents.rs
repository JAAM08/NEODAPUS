//! Documentos dentro de la obra y de la biblioteca (`docs/PLAN_M1.2.8.md` §3 y §8.4): se
//! guardan, se leen solo al pedirlos, se respaldan y se restauran byte por byte. Los archivos
//! se revisan con SQL directo ([`documents`] y [`dump_file`]), sin usar la lectura del programa.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use neodapus_app::attachments::{copy_to_open, export, plan_add, read_new, sha256_hex, verify, workspace};
use neodapus_app::library::{backup_many, backup_many_zip, backup_many_zip_watched, restore_zip, restore_zip_with};
use neodapus_app::task::Control;
use neodapus_app::{Command, LibraryDocument, Session};
use neodapus_domain::attachments::PIECE;
use neodapus_domain::*;
use rust_decimal_macros::dec;

use crate::fault::testing::{cancel_at, spoil_next, unreadable};
use crate::testkit::*;
use crate::tests_format9::{documents, open, save, save_as};
use crate::{SqliteLibraryStore, SqliteStore};
use FileKind::{Library, Project};

/// Un PDF de mentira de ese tamaño, distinto para cada semilla y sin partes repetidas.
pub(crate) fn pdf(seed: u64, len: usize) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    while out.len() < len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.extend_from_slice(&x.to_le_bytes());
    }
    out.truncate(len);
    out
}

pub(crate) fn extension(kind: FileKind) -> &'static str {
    if kind == Project { "neodapus" } else { "neodapuslib" }
}

/// Archivo nuevo con cuatro materiales con precio y un proveedor.
fn started(dir: &Path, kind: FileKind, name: &str) -> (Session, PathBuf) {
    let path = dir.join(format!("{name}.{}", extension(kind)));
    let mut c = Catalog::default();
    for i in 1..=4 {
        add(&mut c, res(i, ResourceKind::Material, &format!("M-{i}")));
    }
    c.suppliers.add(Supplier::new("Eléctrica del Bajío")).unwrap();
    let s = match kind {
        Project => {
            let mut s = Session::from_document(project(c), None);
            s.save_as(&SqliteStore, &path).unwrap();
            s
        }
        Library => {
            let info = LibraryInfo { name: name.into(), description: String::new() };
            Session::create_library(&SqliteLibraryStore, &path, &LibraryDocument { info, catalog: c }).unwrap()
        }
    };
    (s, path)
}

fn owner(s: &Session, code: &str) -> AttachmentOwner {
    AttachmentOwner::Resource(id_of(&s.doc().catalog, ResourceKind::Material, code))
}

/// Agrega un documento como lo hace el programa: lee el archivo elegido y lo comprueba.
pub(crate) fn attach(s: &mut Session, code: &str, name: &str, bytes: &[u8]) -> u64 {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(name);
    std::fs::write(&file, bytes).unwrap();
    let new = read_new(&file, &Control::new()).unwrap();
    let plan = plan_add(&s.doc().catalog, owner(s, code), &new, at(3), &Control::new()).unwrap();
    s.execute(Command::AddAttachments(vec![plan.attachment])).unwrap();
    s.doc().catalog.attachments.all().iter().map(|a| a.id).max().unwrap()
}

fn document(s: &Session, id: u64) -> &Attachment {
    s.doc().catalog.attachments.get(id).unwrap()
}

/// `true` si esos bytes están en algún lugar del archivo, aunque sea en su espacio libre.
fn contains(path: &Path, what: &[u8]) -> bool {
    std::fs::read(path).unwrap().windows(what.len()).any(|w| w == what)
}

fn files_in(dir: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(dir).unwrap().flatten().filter(|e| e.path().is_file());
    let mut out: Vec<String> = entries.map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    out.sort();
    out
}

pub(crate) fn check(s: &Session, id: u64, bytes: &[u8]) {
    let a = document(s, id);
    assert_eq!((a.data.size(), a.data.len()), (bytes.len() as u64, bytes.len() as u64));
    assert_eq!(a.hash, sha256_hex(bytes));
    verify(a, &Control::new()).unwrap();
    assert!(a.data.read_all().unwrap() == bytes, "{}: byte por byte", a.file_name);
}

/// Un documento de 25 MB se guarda, se respalda, se restaura y conserva su huella.
#[test]
fn documents_travel_whole_through_save_backup_and_restore() {
    let dir = tempfile::tempdir().unwrap();
    let docs = [
        ("M-1", "ficha.pdf", pdf(1, 25 * 1024 * 1024)),
        ("M-1", "Ω 日本.pdf", pdf(2, 1)),
        ("M-2", "Ficha técnica Ñandú.pdf", pdf(3, 300_001)),
    ];
    let docs = docs.map(|(c, n, b)| (c, n, if b.len() < 9 { b"%PDF-1.4".to_vec() } else { b }));
    let mut made = Vec::new();
    for kind in [Project, Library] {
        let (mut s, path) = started(dir.path(), kind, "completo");
        let ids: Vec<u64> = docs.iter().map(|(code, name, bytes)| attach(&mut s, code, name, bytes)).collect();
        save(kind, &mut s).unwrap();
        for (id, (_, _, bytes)) in ids.iter().zip(&docs) {
            check(&s, *id, bytes);
        }
        let raw = documents(&path);
        assert!(raw.iter().map(|(_, _, b)| b).eq(docs.iter().map(|(_, _, b)| b)), "leídos con SQL");
        let again = open(kind, &path);
        assert_eq!(again.doc(), s.doc());
        // Guardar otra cosa no los lee ni los escribe.
        let r = s.doc().catalog.resources.all()[0].clone();
        s.execute(Command::SetResource {
            resource: Box::new(Resource { description: "Otra".into(), ..r }),
            at: at(4),
            origin: PriceChange::Captured,
        })
        .unwrap();
        assert_eq!(s.save_job(None).unwrap().document_bytes(), 0);
        unreadable(Some((1, 0)));
        save(kind, &mut s).unwrap();
        unreadable(None);
        assert_eq!(documents(&path), raw);
        made.push((kind, path, raw, dump_file(&dir.path().join(format!("completo.{}", extension(kind))))));
    }
    let sources: Vec<PathBuf> = made.iter().map(|m| m.1.clone()).collect();
    let (zip, back) = (dir.path().join("respaldo.zip"), dir.path().join("restaurado"));
    std::fs::create_dir(&back).unwrap();
    let out = backup_many_zip(&SqliteStore, &sources, &zip);
    assert_eq!(out.zip.as_deref(), Some(zip.as_path()), "{:?}", out.outcomes);
    assert!(out.outcomes.iter().all(|o| o.result.is_ok() && o.notices.is_empty()));
    let restored = restore_zip(&SqliteStore, &zip, &back).unwrap();
    assert_eq!(files_in(&back), ["completo.neodapus", "completo.neodapuslib"]);
    // También en una carpeta, sin comprimir.
    let copies = backup_many(&SqliteStore, &sources, &back, "hoy");
    for (i, (kind, _, raw, tables)) in made.iter().enumerate() {
        for path in [restored[i].result.as_ref().unwrap(), copies[i].result.as_ref().unwrap()] {
            assert!(documents(path) == *raw, "{kind:?}: documentos");
            assert!(dump_file(path) == *tables, "{kind:?}: todas las tablas, también su identidad");
            let s = open(*kind, path);
            for (id, (_, _, bytes)) in (1..).zip(&docs) {
                check(&s, id, bytes);
            }
        }
    }
    // Restaurar otra vez no sustituye nada.
    let bytes = std::fs::read(back.join("completo.neodapuslib")).unwrap();
    let again = restore_zip(&SqliteStore, &zip, &back).unwrap();
    assert_eq!(again[1].result.as_ref().unwrap(), &back.join("completo (2).neodapuslib"));
    assert!(std::fs::read(back.join("completo.neodapuslib")).unwrap() == bytes);
}

/// Lo que dice ser cada archivo lo decide su contenido.
#[test]
fn a_file_with_the_wrong_extension_is_named_in_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let (_, library) = started(dir.path(), Library, "precios");
    let wrong = dir.path().join("precios mal.neodapus");
    std::fs::copy(&library, &wrong).unwrap();
    // Al respaldar toma la extensión de lo que es.
    let zip = dir.path().join("r.zip");
    let out = backup_many_zip(&SqliteStore, std::slice::from_ref(&wrong), &zip);
    assert_eq!(out.outcomes[0].result.as_ref().unwrap(), Path::new("precios mal.neodapuslib"));
    // Un .zip hecho por otro programa con la extensión equivocada no se restaura.
    let mut w = zip::ZipWriter::new(std::fs::File::create(dir.path().join("mal.zip")).unwrap());
    w.start_file("precios.neodapus", zip::write::SimpleFileOptions::default()).unwrap();
    w.write_all(&std::fs::read(&library).unwrap()).unwrap();
    w.finish().unwrap();
    let before = files_in(dir.path());
    let e = restore_zip(&SqliteStore, &dir.path().join("mal.zip"), dir.path()).unwrap_err();
    assert!(e.contains("por su contenido es una biblioteca"), "{e}");
    assert_eq!(files_in(dir.path()), before);
}

/// Los cuatro niveles de la sección 3.1.
#[test]
fn a_removed_document_returns_with_undo_and_leaves_with_save_as() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, path) = started(dir.path(), kind, "quitado");
        let bytes = pdf(7, 400_000);
        let piece = &bytes[200_000..200_064];
        let id = attach(&mut s, "M-1", "plano.pdf", &bytes);
        save(kind, &mut s).unwrap();
        // 1. Quitado en pantalla.
        s.execute(Command::RemoveAttachments { ids: vec![id] }).unwrap();
        assert_eq!(documents(&path).len(), 1, "sigue en el archivo hasta guardar");
        s.undo().unwrap();
        check(&s, id, &bytes);
        s.redo().unwrap();
        // 2. Borrado lógico, y 3. espacio libre.
        save(kind, &mut s).unwrap();
        assert!(documents(&path).is_empty() && s.save_notices().is_empty());
        assert!(contains(&path, piece), "el contenido puede seguir en el espacio libre");
        let zip = dir.path().join("r.zip");
        let back = dir.path().join("restaurado");
        std::fs::create_dir(&back).unwrap();
        assert!(backup_many_zip(&SqliteStore, std::slice::from_ref(&path), &zip).zip.is_some());
        let restored = restore_zip(&SqliteStore, &zip, &back).unwrap().remove(0).result.unwrap();
        assert!(contains(&restored, piece), "un respaldo no limpia");
        // 4. «Guardar como»: el nuevo no lo lleva y el anterior queda como estaba.
        let (before, fresh) = (std::fs::read(&path).unwrap(), dir.path().join(format!("limpio.{}", extension(kind))));
        let mut other = open(kind, &path);
        save_as(kind, &mut other, &fresh).unwrap();
        assert!(!contains(&fresh, piece) && std::fs::read(&path).unwrap() == before);
        // Ctrl+Z todavía lo regresa, desde la copia privada de esta ventana, y al revés.
        s.undo().unwrap();
        check(&s, id, &bytes);
        save(kind, &mut s).unwrap();
        check(&open(kind, &path), id, &bytes);
        s.redo().unwrap();
        save(kind, &mut s).unwrap();
        assert!(documents(&path).is_empty());
        s.undo().unwrap();
        check(&s, id, &bytes);
        // Antes de que se agregara y otra vez después.
        s.undo().unwrap();
        assert!(s.doc().catalog.attachments.all().is_empty());
        s.redo().unwrap();
        save(kind, &mut s).unwrap();
        check(&open(kind, &path), id, &bytes);
    }
}

#[test]
fn an_unsaved_document_never_reaches_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let (mut s, path) = started(dir.path(), Project, "sin guardar");
    let before = std::fs::read(&path).unwrap();
    attach(&mut s, "M-1", "ficha.pdf", &pdf(4, 90_000));
    let kept = std::fs::read_dir(workspace().unwrap().path()).unwrap().flatten();
    let kept: Vec<_> = kept.filter(|e| e.metadata().is_ok_and(|m| m.len() == 90_000)).map(|e| e.path()).collect();
    assert!(!kept.is_empty());
    drop(s);
    assert!(kept.iter().all(|p| !p.exists()), "no queda copia temporal");
    assert!(std::fs::read(&path).unwrap() == before);
    assert!(open(Project, &path).doc().catalog.attachments.all().is_empty());
}

/// Una obra con tres documentos, guardada: los dos primeros en M-1 y el tercero en M-2.
fn three(dir: &Path, kind: FileKind) -> (Session, PathBuf, [Vec<u8>; 3]) {
    let (mut s, path) = started(dir, kind, "tres");
    let bytes = [pdf(11, 60_000), pdf(12, 700_000), pdf(13, 5_000)];
    for ((code, name), b) in [("M-1", "uno.pdf"), ("M-1", "dos.pdf"), ("M-2", "tres.pdf")].into_iter().zip(&bytes) {
        attach(&mut s, code, name, b);
    }
    save(kind, &mut s).unwrap();
    (s, path, bytes)
}

pub(crate) fn replace_content(path: &Path, id: u64, data: &[u8]) {
    tamper(path, "CREATE TABLE aparte (d BLOB)");
    external(path).execute("INSERT INTO aparte VALUES (?1)", [data]).unwrap();
    tamper(
        path,
        &format!(
            "UPDATE attachment_blob SET data = (SELECT d FROM aparte) WHERE attachment_id = {id}; DROP TABLE aparte"
        ),
    );
}

/// CA‑03 y CA‑05, con CA‑05c y CA‑05d: alterados y de otro tamaño.
#[test]
fn altered_documents_are_named_and_never_opened() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (s, path, bytes) = three(dir.path(), kind);
        let total = s.totals().direct_cost;
        drop(s);
        // El primero con los mismos bytes menos uno cambiado; el segundo, más corto.
        let mut other = bytes[0].clone();
        other[30_000] ^= 1;
        replace_content(&path, 1, &other);
        replace_content(&path, 2, &bytes[1][..600_000]);
        let (file, raw) = (std::fs::read(&path).unwrap(), documents(&path));
        let mut s = open(kind, &path);
        // Al abrir solo se nota el de otro tamaño, con sus dos medidas y sin decir quién fue.
        let place = if kind == Project { "la obra" } else { "la biblioteca" };
        assert_eq!(
            s.notices(),
            [format!(
                "El tamaño de dos.pdf no coincide con el registrado (585.9 KB en vez de 683.6 KB). El documento no se \
                 abrirá. El resto de {place} permanece disponible (recurso «M-1»)."
            )]
        );
        let c = Control::new();
        let out = dir.path().join("copia.pdf");
        for (id, text) in [(1, "no coincide con su huella registrada"), (2, "no coincide con el registrado")] {
            let e = copy_to_open(document(&s, id), kind, &c).unwrap_err();
            assert!(e.contains(text) && e.contains("El documento no se abrirá"), "{e}");
            for word in ["falta", "daña", "programa"] {
                assert!(!e.contains(word), "{e}");
            }
            std::fs::write(&out, b"lo que ya estaba").unwrap();
            assert!(export(document(&s, id), kind, &out, true, &c).unwrap_err().contains(text));
            assert_eq!(std::fs::read(&out).unwrap(), b"lo que ya estaba");
            std::fs::remove_file(&out).unwrap();
            assert!(export(document(&s, id), kind, &out, false, &c).is_err());
            assert!(!out.exists());
        }
        assert_eq!(std::fs::read(copy_to_open(document(&s, 3), kind, &c).unwrap()).unwrap(), bytes[2]);
        export(document(&s, 3), kind, &out, false, &c).unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), bytes[2]);
        assert!(std::fs::read(&path).unwrap() == file, "abrir y copiar no cambia el archivo");
        // El respaldo se hace, los nombra y los lleva con los bytes que tienen.
        let (zip, back) = (dir.path().join("r.zip"), dir.path().join("restaurado"));
        std::fs::create_dir(&back).unwrap();
        let named = |n: &[String]| n.len() == 1 && n[0].contains("uno.pdf (recurso «M-1»), dos.pdf (recurso «M-1»)");
        let r = backup_many_zip(&SqliteStore, std::slice::from_ref(&path), &zip);
        assert!(r.zip.is_some() && named(&r.outcomes[0].notices), "{:?}", r.outcomes);
        let r = restore_zip(&SqliteStore, &zip, &back).unwrap();
        assert!(named(&r[0].notices), "{:?}", r[0].notices);
        assert!(documents(r[0].result.as_ref().unwrap()) == raw);
        let r = backup_many(&SqliteStore, std::slice::from_ref(&path), &back, "hoy");
        assert!(named(&r[0].notices) && documents(r[0].result.as_ref().unwrap()) == raw);
        // Se trabaja normal: un precio nuevo se guarda y los documentos no se tocan.
        let id = id_of(&s.doc().catalog, ResourceKind::Material, "M-3");
        let r = s.doc().catalog.resources.get(id).unwrap().clone();
        let r = Resource { price: Some(price("250.5")), ..r };
        s.execute(Command::SetResource { resource: Box::new(r), at: at(8), origin: PriceChange::Captured }).unwrap();
        save(kind, &mut s).unwrap();
        assert!(s.save_notices().is_empty() && documents(&path) == raw);
        // «Guardar como» también los lleva y los nombra.
        let fresh = dir.path().join(format!("otra.{}", extension(kind)));
        save_as(kind, &mut s, &fresh).unwrap();
        let n = s.save_notices();
        assert!(n.len() == 2 && n[0].contains("uno.pdf") && n[1].contains("dos.pdf"), "{n:?}");
        assert!(documents(&fresh) == raw, "bytes, huella, tamaño, nombre y fecha");
        let again = open(kind, &fresh);
        assert_eq!((again.totals().direct_cost, again.notices().len()), (total, 1));
        let r = again.doc().catalog.resources.get(id).unwrap();
        assert_eq!(r.price.unwrap().national, Some(Money(dec!(250.5))));
        // Se pueden quitar como cualquier otro, y Ctrl+Z los regresa como estaban.
        s.execute(Command::RemoveAttachments { ids: vec![1, 2] }).unwrap();
        save(kind, &mut s).unwrap();
        s.undo().unwrap();
        save(kind, &mut s).unwrap();
        assert!(documents(&fresh) == raw);
    }
}

/// CA‑04: una ficha sin contenido.
#[test]
fn a_document_without_content_stops_the_file_from_opening() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (s, path, bytes) = three(dir.path(), kind);
        drop(s);
        let good =
            backup_many(&SqliteStore, std::slice::from_ref(&path), dir.path(), "antes").remove(0).result.unwrap();
        tamper(&path, "DELETE FROM attachment_blob WHERE attachment_id = 2");
        let file = std::fs::read(&path).unwrap();
        for _ in 0..2 {
            let e = match kind {
                Project => Session::open(&SqliteStore, &path).err(),
                Library => Session::open_library(&SqliteLibraryStore, &path).err(),
            };
            let e = e.unwrap().to_string();
            assert!(e.contains("hay un documento sin su contenido. Abra un respaldo"), "{e}");
            assert!(std::fs::read(&path).unwrap() == file);
        }
        // Tampoco se respalda: no hay forma de comprobarlo.
        let zip = dir.path().join("r.zip");
        let r = backup_many_zip(&SqliteStore, std::slice::from_ref(&path), &zip);
        assert!(r.zip.is_none() && !zip.exists());
        check(&open(kind, &good), 2, &bytes[1]);
    }
}

/// CA‑06: el sistema da un error al leer un documento.
#[test]
fn a_read_error_only_stops_that_document() {
    let dir = tempfile::tempdir().unwrap();
    let (mut s, path, bytes) = three(dir.path(), Project);
    attach(&mut s, "M-3", "ilegible-ca06.pdf", &bytes[1]);
    save(Project, &mut s).unwrap();
    let file = std::fs::read(&path).unwrap();
    let c = Control::new();
    let revision = s.revision();
    unreadable(Some((4, 262_144)));
    for _ in 0..2 {
        let e = copy_to_open(document(&s, 4), Project, &c).unwrap_err();
        assert!(e.starts_with("No se pudo leer ilegible-ca06.pdf del archivo de la obra"), "{e}");
        assert!(e.contains("Revise que el disco siga conectado"));
        assert!(!e.contains("no coincide") && !e.contains("sin su contenido"), "{e}");
    }
    copy_to_open(document(&s, 1), Project, &c).unwrap();
    // No queda copia de lo que se alcanzó a leer.
    let copies = std::fs::read_dir(workspace().unwrap().path()).unwrap().flatten();
    assert!(copies.filter(|e| e.path().is_dir()).all(|e| !e.path().join("ilegible-ca06.pdf").exists()));
    unreadable(None);
    assert_eq!(std::fs::read(copy_to_open(document(&s, 4), Project, &c).unwrap()).unwrap(), bytes[1]);
    assert!(std::fs::read(&path).unwrap() == file);
    assert_eq!((s.revision(), s.is_dirty()), (revision, false));
}

/// CA‑08: «Guardar como» y respaldo con un documento que no se puede leer.
#[test]
fn nothing_is_left_when_a_document_cannot_be_read() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, path, _) = three(dir.path(), kind);
        let previous = dir.path().join("previo.zip");
        assert!(backup_many_zip(&SqliteStore, std::slice::from_ref(&path), &previous).zip.is_some());
        let taken = dir.path().join(format!("ocupado.{}", extension(kind)));
        std::fs::copy(&path, &taken).unwrap();
        tamper(&taken, "UPDATE supplier SET name = 'El otro archivo'");
        s.execute(Command::AddSupplier(Box::new(Supplier::new("Sin guardar")))).unwrap();
        let (doc, listing) = (s.doc().clone(), files_in(dir.path()));
        let states = || [&path, &taken, &previous].map(|p| std::fs::read(p).unwrap());
        let before = states();
        let (free, free_zip) = (dir.path().join(format!("libre.{}", extension(kind))), dir.path().join("libre.zip"));
        unreadable(Some((2, 350_000)));
        for target in [&taken, &free] {
            let e = save_as(kind, &mut s, target).unwrap_err();
            // Una biblioteca no sustituye a otro archivo, tampoco sin fallas.
            let why =
                if kind == Library && target == &taken { "ya hay un archivo" } else { "dos.pdf (recurso «M-1»)" };
            assert!(e.contains(why), "{e}");
        }
        for (zip, why) in [(&previous, "ya existe"), (&free_zip, "No se pudo leer dos.pdf")] {
            let r = backup_many_zip(&SqliteStore, std::slice::from_ref(&path), zip);
            assert!(r.zip.is_none() && r.outcomes[0].result.as_ref().unwrap_err().contains(why), "{:?}", r.outcomes);
        }
        let r = backup_many(&SqliteStore, std::slice::from_ref(&path), dir.path(), "hoy");
        assert!(r[0].result.as_ref().unwrap_err().contains("dos.pdf"), "{r:?}");
        let e = restore_zip(&SqliteStore, &previous, dir.path()).unwrap_err();
        assert!(e.contains("dos.pdf"), "{e}");
        assert!(states() == before, "{kind:?}: los tres archivos, byte por byte");
        assert_eq!(files_in(dir.path()), listing, "ni destinos ni temporales");
        let folders = std::fs::read_dir(dir.path()).unwrap().flatten().filter(|e| e.path().is_dir()).count();
        assert_eq!(folders, 0);
        assert_eq!((s.doc(), s.is_dirty(), s.path()), (&doc, true, Some(path.as_path())));
        unreadable(None);
        assert!(backup_many_zip(&SqliteStore, std::slice::from_ref(&path), &free_zip).zip.is_some());
        if kind == Project {
            save_as(kind, &mut s, &taken).unwrap();
        }
        save_as(kind, &mut s, &free).unwrap();
        let back = dir.path().join("restaurado");
        std::fs::create_dir(&back).unwrap();
        let r = restore_zip(&SqliteStore, &previous, &back).unwrap();
        assert!(documents(r[0].result.as_ref().unwrap()) == documents(&free));
    }
}

/// CA‑07: quitar el PDF de una cotización aplicada no toca nada más.
#[test]
fn removing_the_pdf_of_an_applied_quote_keeps_its_prices_and_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cotizada.neodapus");
    let mut s = Session::from_document(project(rich_catalog(Project)), None);
    s.save_as(&SqliteStore, &path).unwrap();
    let c = &s.doc().catalog;
    let a = c.attachments.all().iter().find(|a| matches!(a.owner, AttachmentOwner::Quote(_))).unwrap().clone();
    let line = c.quote_lines.all().iter().find(|l| AttachmentOwner::Quote(l.quote) == a.owner).unwrap();
    assert!(c.prices.all().any(|r| r.quote_line == Some(line.id)), "la cotización está aplicada");
    let content = |path: &Path| {
        let mut d = dump_file(path);
        let docs = [d.remove("attachment").unwrap(), d.remove("attachment_blob").unwrap()];
        d.get_mut("app_meta").unwrap().retain(|r| !r.contains("«save_token»"));
        (d, docs)
    };
    let (before, docs) = content(&path);
    s.execute(Command::RemoveAttachments { ids: vec![a.id] }).unwrap();
    s.save(&SqliteStore).unwrap();
    let (after, left) = content(&path);
    assert!(before == after, "precios, renglones, proveedor e historial idénticos");
    assert_eq!(left.map(|t| t.len()), docs.clone().map(|t| t.len() - 1));
    s.undo().unwrap();
    s.save(&SqliteStore).unwrap();
    assert!(content(&path) == (before, docs), "Ctrl+Z regresa el PDF y nada más");
}

/// Dos sesiones sobre el mismo archivo (D‑058).
#[test]
fn a_document_removed_by_another_session_is_noticed() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (mut mine, path, bytes) = three(dir.path(), kind);
        let mut theirs = open(kind, &path);
        theirs.execute(Command::RemoveAttachments { ids: vec![2] }).unwrap();
        save(kind, &mut theirs).unwrap();
        let file = std::fs::read(&path).unwrap();
        let e = copy_to_open(document(&mine, 2), kind, &Control::new()).unwrap_err();
        assert!(e.contains("quizá otra sesión lo quitó"), "{e}");
        check(&mine, 1, &bytes[0]);
        mine.execute(Command::AddSupplier(Box::new(Supplier::new("Nuevo")))).unwrap();
        let e = save(kind, &mut mine).unwrap_err();
        assert!(e.contains("otra sesión") && e.contains("(dos.pdf)") && e.contains("quítelos"), "{e}");
        let fresh = dir.path().join(format!("aparte.{}", extension(kind)));
        let e = save_as(kind, &mut mine, &fresh).unwrap_err();
        assert!(e.contains("dos.pdf") && e.contains("otra sesión"), "{e}");
        assert!(e.contains("Quite aquí (dos.pdf) y guarde otra vez"), "el mensaje dice la salida: {e}");
        assert!(!fresh.exists() && mine.is_dirty() && std::fs::read(&path).unwrap() == file);
        // Sin ese documento, lo demás se salva en otro archivo.
        mine.execute(Command::RemoveAttachments { ids: vec![2] }).unwrap();
        save_as(kind, &mut mine, &fresh).unwrap();
        check(&open(kind, &fresh), 1, &bytes[0]);
        assert!(std::fs::read(&path).unwrap() == file);
    }
}

/// Un contenido que cancela la tarea al leerlo por primera vez.
#[derive(Debug)]
struct Cancels(Arc<Control>, Vec<u8>);

impl StoredContent for Cancels {
    fn copy_to(&self, out: &mut dyn Write) -> std::io::Result<u64> {
        self.0.cancel();
        for piece in self.1.chunks(PIECE) {
            out.write_all(piece)?;
        }
        Ok(self.1.len() as u64)
    }
}

/// Cancelar a la mitad no deja nada; después del momento del cambio ya no se puede.
#[test]
fn canceling_leaves_everything_as_it_was() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, path, _) = three(dir.path(), kind);
        let control = Arc::new(Control::new());
        let bytes = pdf(20, 900_000);
        let content = Arc::new(Cancels(control.clone(), bytes.clone()));
        let mut a = attachment(owner(&s, "M-4"), "nuevo.pdf", bytes.clone());
        a.data = AttachmentBlob::stored(900_000, 900_000, content);
        s.execute(Command::AddAttachments(vec![a])).unwrap();
        let (file, listing) = (std::fs::read(&path).unwrap(), files_in(dir.path()));
        let run = |s: &Session, to: Option<&Path>, control: &Control| {
            let job = s.save_job(to).unwrap();
            match kind {
                Project => job.run_project(&SqliteStore, control),
                Library => job.run_library(&SqliteLibraryStore, control),
            }
        };
        let fresh = dir.path().join(format!("nueva.{}", extension(kind)));
        for to in [None, Some(fresh.as_path())] {
            // El mismo aviso de cancelar sirve para las dos: la tarea ya está cancelada.
            let e = run(&s, to, &control).unwrap_err().to_string();
            assert!(e.contains("se canceló"), "{e}");
            assert!(std::fs::read(&path).unwrap() == file && files_in(dir.path()) == listing);
            assert!(s.is_dirty());
        }
        // Otra tarea, sin cancelar: al terminar, cancelar ya no hace nada.
        let done = Control::new();
        let saved = run(&s, None, &done).unwrap();
        assert!(!done.can_cancel() && !done.cancel() && done.progress() == Some(1.0), "{:?}", done.progress());
        s.finish_save(saved);
        check(&open(kind, &path), 4, &bytes);
        // Respaldar y restaurar.
        let (zip, stopped) = (dir.path().join("r.zip"), Control::new());
        stopped.cancel();
        let listing = files_in(dir.path());
        let r = backup_many_zip_watched(&SqliteStore, std::slice::from_ref(&path), &zip, &stopped);
        assert!(r.zip.is_none() && r.outcomes[0].result.as_ref().unwrap_err().contains("se canceló"));
        assert_eq!(files_in(dir.path()), listing);
        let done = Control::new();
        assert!(backup_many_zip_watched(&SqliteStore, std::slice::from_ref(&path), &zip, &done).zip.is_some());
        assert!(!done.cancel());
        let back = dir.path().join("restaurado");
        std::fs::create_dir(&back).unwrap();
        let e = restore_zip_with(&SqliteStore, &zip, &back, Default::default(), &stopped).unwrap_err();
        assert!(e.contains("se canceló") && std::fs::read_dir(&back).unwrap().count() == 0, "{e}");
        let done = Control::new();
        restore_zip_with(&SqliteStore, &zip, &back, Default::default(), &done).unwrap();
        assert!(!done.cancel());
    }
}

/// Una obra dañada no deja sin respaldo a las demás, y se dice cuál es.
#[test]
fn a_damaged_file_does_not_stop_the_zip_of_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let made = |name: &str| {
        let folder = dir.path().join(name);
        std::fs::create_dir(&folder).unwrap();
        let from = three(&folder, Project).1;
        let to = dir.path().join(format!("{name}.neodapus"));
        std::fs::copy(from, &to).unwrap();
        to
    };
    let (first, bad, last) = (made("primera"), made("mala"), made("ultima"));
    crate::testkit::conn(&bad).execute("UPDATE project SET exchange_rate = 'abc'", []).unwrap();
    let zip = dir.path().join("respaldo.zip");
    let out = backup_many_zip(&SqliteStore, &[first, bad, last], &zip);
    assert_eq!(out.outcomes.iter().map(|o| o.result.is_ok()).collect::<Vec<_>>(), [true, false, true]);
    assert!(out.outcomes[1].result.as_ref().unwrap_err().contains("mala.neodapus"));
    let back = dir.path().join("restaurado");
    std::fs::create_dir(&back).unwrap();
    assert!(restore_zip(&SqliteStore, &zip, &back).unwrap().iter().all(|o| o.result.is_ok()));
    assert_eq!(files_in(&back), ["primera.neodapus", "ultima.neodapus"]);
}

/// Si el archivo de la obra ya no está, se dice qué hacer; quitando sus documentos se salva.
#[test]
fn a_file_that_is_gone_says_what_to_do() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, path, _) = three(dir.path(), kind);
        std::fs::remove_file(&path).unwrap();
        let fresh = dir.path().join(format!("nueva.{}", extension(kind)));
        let e = save_as(kind, &mut s, &fresh).unwrap_err();
        assert!(e.contains("Regréselo a su lugar") && e.contains("quite sus documentos"), "{e}");
        let ids = s.doc().catalog.attachments.all().iter().map(|a| a.id).collect();
        s.execute(Command::RemoveAttachments { ids }).unwrap();
        save_as(kind, &mut s, &fresh).unwrap();
        assert!(fresh.exists() && !s.is_dirty());
    }
}

/// Lo que cambia mientras se guarda queda pendiente: ni se pierde ni se da por guardado.
#[test]
fn a_change_made_while_saving_is_still_pending() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, path, _) = three(dir.path(), kind);
        attach(&mut s, "M-4", "nuevo.pdf", &pdf(40, 80_000));
        let control = Control::new();
        let run = |s: &Session| {
            let job = s.save_job(None).unwrap();
            match kind {
                Project => job.run_project(&SqliteStore, &control).unwrap(),
                Library => job.run_library(&SqliteLibraryStore, &control).unwrap(),
            }
        };
        let written = run(&s);
        attach(&mut s, "M-4", "tarde.pdf", &pdf(41, 500));
        s.finish_save(written);
        assert!(s.is_dirty());
        let names = |s: &Session| s.doc().catalog.attachments.all().iter().map(|a| a.file_name.clone()).collect();
        let (mine, file): (Vec<_>, Vec<_>) = (names(&s), names(&open(kind, &path)));
        assert!(mine.contains(&"tarde.pdf".to_string()) && !file.contains(&"tarde.pdf".to_string()));
        // Deshacer lo tardío no lo da por guardado; el siguiente guardado escribe lo que falta.
        s.undo().unwrap();
        assert!(s.is_dirty());
        s.redo().unwrap();
        let written = run(&s);
        s.finish_save(written);
        assert!(!s.is_dirty());
        assert_eq!(names(&open(kind, &path)), mine);
        // Un cambio de precio tardío tampoco cuenta como escrito: al deshacerlo no deja registro.
        let id = id_of(&s.doc().catalog, ResourceKind::Material, "M-4");
        let before = s.doc().catalog.prices.all().count();
        let written = run(&s);
        let mut r = s.doc().catalog.resources.get(id).unwrap().clone();
        r.price = Some(price("987.65"));
        s.execute(Command::SetResource { resource: Box::new(r), at: at(5), origin: PriceChange::Captured }).unwrap();
        assert_eq!(s.doc().catalog.prices.all().count(), before + 1);
        s.finish_save(written);
        s.undo().unwrap();
        assert_eq!(s.doc().catalog.prices.all().count(), before);
    }
}

/// Cancelar justo antes del momento del cambio, y lo que se escribe distinto de lo leído.
#[test]
fn the_last_moment_and_a_bad_write_leave_the_files_alone() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, path, _) = three(dir.path(), kind);
        attach(&mut s, "M-4", "nuevo.pdf", &pdf(30, 80_000));
        let fresh = dir.path().join(format!("nueva.{}", extension(kind)));
        let (file, listing) = (std::fs::read(&path).unwrap(), files_in(dir.path()));
        for (to, step) in [(None, 30), (Some(fresh.as_path()), 31)] {
            let control = Arc::new(Control::new());
            cancel_at(step, &control);
            let job = s.save_job(to).unwrap();
            let e = match kind {
                Project => job.run_project(&SqliteStore, &control).err(),
                Library => job.run_library(&SqliteLibraryStore, &control).err(),
            };
            assert!(e.unwrap().to_string().contains("se canceló"), "paso {step}");
            assert!(std::fs::read(&path).unwrap() == file && files_in(dir.path()) == listing);
        }
        spoil_next();
        let e = save_as(kind, &mut s, &fresh).unwrap_err();
        assert!(e.contains("no quedó igual en el archivo nuevo"), "{e}");
        assert!(std::fs::read(&path).unwrap() == file && files_in(dir.path()) == listing);
    }
}

/// Después de «Guardar como», los documentos se leen del archivo nuevo.
#[test]
fn after_save_as_the_previous_file_is_not_needed() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, path, bytes) = three(dir.path(), kind);
        let fresh = dir.path().join(format!("nueva.{}", extension(kind)));
        save_as(kind, &mut s, &fresh).unwrap();
        std::fs::remove_file(&path).unwrap();
        for (id, b) in (1..).zip(&bytes) {
            check(&s, id, b);
        }
    }
}

/// CA‑02a: nombres peligrosos puestos con otro programa.
#[test]
fn a_dangerous_name_in_the_file_is_not_used() {
    let dir = tempfile::tempdir().unwrap();
    let (s, path, bytes) = three(dir.path(), Project);
    drop(s);
    let names = [
        "fi\u{7}cha.pdf",
        "ficha\u{202E}fdp.exe",
        "fi\u{200B}cha.pdf",
        "CON.pdf",
        "ficha.pdf.",
        "ficha.pdf ",
        "..\\ficha.pdf",
        "C:/ficha.pdf",
        "ficha.exe",
    ];
    for name in names {
        tamper(&path, &format!("UPDATE attachment SET file_name = '{name}' WHERE id = 1"));
        let s = open(Project, &path);
        assert_eq!(document(&s, 1).file_name, name, "no se corrige solo");
        let e = copy_to_open(document(&s, 1), Project, &Control::new()).unwrap_err();
        assert!(e.contains("no se puede usar"), "{name:?}: {e}");
        assert!(!e.chars().any(|c| c.is_control() || "\u{202E}\u{200B}".contains(c)), "{e:?}");
        let out = dir.path().join("copia.pdf");
        assert!(export(document(&s, 1), Project, &out, false, &Control::new()).is_err() && !out.exists());
        check(&s, 2, &bytes[1]);
    }
}

// ---------------------------------------------------------------- campos en el archivo

fn formula(name: &str, scope: Option<ResourceKind>, expression: &str) -> ResourceField {
    ResourceField { expression: expression.into(), ..ResourceField::new(scope, name, ResourceFieldKind::Formula) }
}

fn number(name: &str, scope: Option<ResourceKind>) -> ResourceField {
    ResourceField::new(scope, name, ResourceFieldKind::Number)
}

fn add_field(s: &mut Session, f: ResourceField) -> Result<u64, String> {
    s.execute(Command::AddCatalogField(Box::new(f))).map_err(|e| e.to_string())?;
    Ok(s.doc().catalog.fields.all().iter().map(|f| f.id).max().unwrap())
}

fn set(s: &mut Session, code: &str, field: u64, value: ResourceValue) -> Result<(), String> {
    let resource = id_of(&s.doc().catalog, ResourceKind::Material, code);
    let items = vec![FieldEntry { resource, field, value: Some(value) }];
    s.execute(Command::SetCatalogValues { items, at: at(4) }).map(drop).map_err(|e| e.to_string())
}

/// Lo que da un campo en un recurso, calculado por el programa.
fn outcome(s: &Session, code: &str, field: u64) -> neodapus_calc::FieldOutcome {
    let c = &s.doc().catalog;
    let table = neodapus_calc::FieldTable::compute(c, s.costs(), s.doc().info.rounding.strategy);
    table.get(id_of(c, ResourceKind::Material, code), field).unwrap().clone()
}

fn issue(s: &Session, parts: &[&str]) -> usize {
    s.issues().iter().filter(|i| parts.iter().all(|p| i.message.contains(p))).count()
}

/// CF‑02: un dato y un campo con el mismo nombre.
#[test]
fn a_field_named_like_a_datum_is_never_used_in_its_place() {
    let dir = tempfile::tempdir().unwrap();
    let (mut s, path) = started(dir.path(), Project, "peso");
    let id = add_field(&mut s, number("otro", None)).unwrap();
    set(&mut s, "M-1", id, ResourceValue::Number(dec!(5))).unwrap();
    let m1 = id_of(&s.doc().catalog, ResourceKind::Material, "M-1");
    let r = Resource { weight_kg: Some(dec!(2)), ..s.doc().catalog.resources.get(m1).unwrap().clone() };
    s.execute(Command::SetResource { resource: Box::new(r), at: at(4), origin: PriceChange::Captured }).unwrap();
    save(Project, &mut s).unwrap();
    tamper(&path, "UPDATE resource_field SET name = 'peso'");
    let mut s = open(Project, &path);
    assert_eq!(issue(&s, &["«peso»", "Todos"]), 1, "{:?}", s.issues());
    let total = add_field(&mut s, formula("Uno", None, "peso")).unwrap();
    assert_eq!(outcome(&s, "M-1", total), neodapus_calc::FieldOutcome::Value(dec!(2)));
    let e = add_field(&mut s, formula("Dos", None, "[peso]")).unwrap_err();
    assert!(e.contains("peso"), "{e}");
    save(Project, &mut s).unwrap();
    let again = open(Project, &path);
    let kept = |sql: &str| external(&path).query_row(sql, [], |r| r.get::<_, String>(0)).unwrap();
    assert_eq!(kept("SELECT value FROM resource_value"), "5");
    assert_eq!(outcome(&again, "M-1", total), neodapus_calc::FieldOutcome::Value(dec!(2)));
    s.undo().unwrap();
    assert_eq!(s.doc().catalog.fields.len(), 1);
}

/// CF‑05: dos campos que se llaman igual, en una obra de M1.2.7.
#[test]
fn an_ambiguous_reference_is_never_guessed() {
    let (_dir, path, _) = crate::tests_format9::previous(Project);
    // «Merma» es para todos y «Local», de Materiales: se vuelven «Calibre» y «calibre».
    tamper(
        &path,
        "UPDATE resource_field SET name = 'Calibre', expression = '' WHERE name = 'Merma';
         UPDATE resource_field SET name = 'calibre', kind = 'numero' WHERE name = 'Local';
         DELETE FROM resource_field WHERE name = 'Total';
         UPDATE resource_value SET value = '1' WHERE field_id = (SELECT id FROM resource_field WHERE name = 'Calibre');
         UPDATE resource_value SET value = '2' WHERE field_id = (SELECT id FROM resource_field WHERE name = 'calibre');",
    );
    let mut s = open(Project, &path);
    let find = |s: &Session, n: &str| s.doc().catalog.fields.all().iter().find(|f| f.name == n).unwrap().clone();
    let (all, own) = (find(&s, "Calibre"), find(&s, "calibre"));
    assert_eq!(issue(&s, &["Calibre", "calibre", "se llaman igual"]), 1, "{:?}", s.issues());
    let e = add_field(&mut s, formula("X", Some(ResourceKind::Material), "[Calibre] * 10")).unwrap_err();
    assert!(e.contains("Calibre") && !e.contains("«X» ya"), "{e}");
    let renamed = ResourceField { name: "Calibre propio".into(), ..own.clone() };
    s.execute(Command::SetCatalogField { field: Box::new(renamed), confirmed: false }).unwrap();
    let x = add_field(&mut s, formula("X", Some(ResourceKind::Material), "[Calibre] * 10")).unwrap();
    let code = "R-Ácero 3/8\" (ñ)";
    assert_eq!(outcome(&s, code, x), neodapus_calc::FieldOutcome::Value(dec!(10)));
    save(Project, &mut s).unwrap();
    let again = open(Project, &path);
    assert_eq!(outcome(&again, code, x), neodapus_calc::FieldOutcome::Value(dec!(10)));
    let value = |id: u64| again.doc().catalog.values_of(id).find(|(r, _)| r.code == code).unwrap().1.clone();
    assert_eq!([value(all.id), value(own.id)], [dec!(1), dec!(2)].map(ResourceValue::Number));
    s.undo().unwrap();
    assert!(s.doc().catalog.fields.get(x).is_none());
    s.undo().unwrap();
    assert_eq!(find(&s, "calibre"), own);
}

/// CF‑05a, CT‑04c y CT‑04d: definiciones mal formadas y textos antiguos que no caben.
#[test]
fn malformed_fields_and_long_texts_are_kept_and_named() {
    for kind in [Project, Library] {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, path) = started(dir.path(), kind, "campos");
        let text = |name: &str, max| ResourceField {
            max_length: Some(max),
            ..ResourceField::new(None, name, ResourceFieldKind::Text)
        };
        add_field(&mut s, number("Calibre", None)).unwrap();
        let a = add_field(&mut s, formula("A", None, "[Calibre] * 2")).unwrap();
        let b = add_field(&mut s, number("Largo", None)).unwrap();
        let c = add_field(&mut s, text("C", 40)).unwrap();
        let money = ResourceField { format: FieldFormat::Currency, currency: "MXN".into(), ..number("D", None) };
        let d = add_field(&mut s, money).unwrap();
        let (sound, long, top) = (
            add_field(&mut s, text("Sano", 30)).unwrap(),
            add_field(&mut s, text("Medio", 256)).unwrap(),
            add_field(&mut s, text("Tope", 2000)).unwrap(),
        );
        set(&mut s, "M-1", b, ResourceValue::Number(dec!(3.5))).unwrap();
        set(&mut s, "M-1", d, ResourceValue::Number(dec!(9.99))).unwrap();
        for f in [c, sound, long, top] {
            set(&mut s, "M-1", f, ResourceValue::Text("corto".into())).unwrap();
        }
        save(kind, &mut s).unwrap();
        let old: Vec<String> =
            [257, 2001].map(|n| "áe\u{301}😀Ñ ".chars().cycle().take(n - 1).chain(['x']).collect()).to_vec();
        tamper(
            &path,
            &format!(
                "UPDATE resource_field SET expression = '[Calibre] * (' WHERE id = {a};
                 UPDATE resource_field SET name = 'Lar' || char(9) || 'go' WHERE id = {b};
                 UPDATE resource_field SET max_length = 0 WHERE id = {c};
                 UPDATE resource_field SET currency = '' WHERE id = {d};
                 UPDATE resource_value SET value = '{}' WHERE field_id = {long};
                 UPDATE resource_value SET value = '{}' WHERE field_id = {top};",
                old[0], old[1]
            ),
        );
        let raw = |path: &Path| {
            let d = dump_file(path);
            (d["resource_field"].clone(), d["resource_value"].clone())
        };
        let (file, before) = (std::fs::read(&path).unwrap(), raw(&path));
        let mut s = open(kind, &path);
        assert!(std::fs::read(&path).unwrap() == file);
        let errors: Vec<_> = neodapus_calc::field_problems(&s.doc().catalog).into_iter().map(|(id, _)| id).collect();
        assert_eq!(errors, [a, b, c, d], "cada uno con su motivo, y solo ellos");
        assert_eq!(issue(&s, &["Campo «"]), 4, "{:?}", s.issues());
        assert_eq!(issue(&s, &["«Medio»", "mide 257 y el campo admite 256"]), 1);
        assert_eq!(issue(&s, &["«Tope»", "mide 2001 y el campo admite 2000"]), 1);
        // En el mal definido no se captura; en el sano sí. Uno de 258 no entra; uno de 100 sí.
        let word = |n: usize| ResourceValue::Text("x".repeat(n));
        assert!(set(&mut s, "M-2", c, word(5)).unwrap_err().contains("mal definido"));
        set(&mut s, "M-2", sound, word(5)).unwrap();
        s.undo().unwrap();
        assert!(set(&mut s, "M-1", long, word(258)).is_err());
        set(&mut s, "M-1", long, word(100)).unwrap();
        assert_eq!(issue(&s, &["«Medio»", "mide"]), 0);
        s.undo().unwrap();
        // El nombre se corrige, y Ctrl+Z lo regresa como venía.
        let fields = s.doc().catalog.fields.clone();
        let fixed = ResourceField { name: "Largo".into(), ..fields.get(b).unwrap().clone() };
        s.execute(Command::SetCatalogField { field: Box::new(fixed), confirmed: false }).unwrap();
        assert_eq!(neodapus_calc::field_problems(&s.doc().catalog).len(), 3);
        s.undo().unwrap();
        assert_eq!(s.doc().catalog.fields, fields);
        // Guardar otra cosa, «Guardar como» y respaldar los conservan punto por punto.
        s.execute(Command::AddSupplier(Box::new(Supplier::new("Nuevo")))).unwrap();
        save(kind, &mut s).unwrap();
        let fresh = dir.path().join(format!("otra.{}", extension(kind)));
        save_as(kind, &mut s, &fresh).unwrap();
        let back = backup_many(&SqliteStore, std::slice::from_ref(&path), dir.path(), "hoy").remove(0).result.unwrap();
        for p in [&path, &fresh, &back] {
            assert!(raw(p) == before, "{kind:?}: {}", p.display());
            assert_eq!(neodapus_calc::field_problems(&open(kind, p).doc().catalog).len(), 4);
        }
    }
}
