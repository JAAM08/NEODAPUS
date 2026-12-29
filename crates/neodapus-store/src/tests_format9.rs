//! Cambio de formato de M1.2.8: obra 8 a 9 y biblioteca 3 a 4 (`docs/PLAN_M1.2.8.md` §6 y
//! §8.5, CM‑01 a CM‑06). Los archivos de `tests/datos` los escribió M1.2.7. La comparación es
//! con SQL directo sobre cada tabla ([`dump`]) y cada documento ([`documents`]), sin usar la
//! lectura del programa.

use std::path::{Path, PathBuf};
use std::process::{Child, Command as Process};

use neodapus_app::sources::SourceStore;
use neodapus_app::task::Control;
use neodapus_app::{ArchiveStore, Command, Session};
use neodapus_domain::*;
use rusqlite::Connection;

use crate::fault::testing::{Fault, READY, arm, settings};
use crate::testkit::*;
use crate::tests_catalog2::sample;
use crate::tests_documents::{attach, pdf};
use crate::tests_migration::user_version;
use crate::{SqliteLibraryStore, SqliteStore};

const KINDS: [FileKind; 2] = [FileKind::Project, FileKind::Library];
/// Lo que quita y agrega la edición de estas pruebas.
const NEW_NOTE: &str = "Nota nueva de M1.2.8";

/// Archivo de M1.2.7 de ese tipo, en una carpeta propia, y sus formatos anterior y nuevo.
pub(crate) fn previous(kind: FileKind) -> (tempfile::TempDir, PathBuf, [i32; 2]) {
    let (name, ext, versions) = match kind {
        FileKind::Project => ("esquema-8", "neodapus", [8, 9]),
        FileKind::Library => ("biblioteca-3", "neodapuslib", [3, 4]),
    };
    let (dir, path, _) = sample(name, ext);
    (dir, path, versions)
}

pub(crate) fn open(kind: FileKind, path: &Path) -> Session {
    match kind {
        FileKind::Project => Session::open(&SqliteStore, path),
        FileKind::Library => Session::open_library(&SqliteLibraryStore, path),
    }
    .unwrap_or_else(|e| panic!("{kind:?}: {e}"))
}

pub(crate) fn save(kind: FileKind, s: &mut Session) -> Result<(), String> {
    match kind {
        FileKind::Project => s.save(&SqliteStore).map(drop),
        FileKind::Library => s.save_library(&SqliteLibraryStore).map(drop),
    }
    .map_err(|e| e.to_string())
}

pub(crate) fn save_as(kind: FileKind, s: &mut Session, to: &Path) -> Result<(), String> {
    match kind {
        FileKind::Project => s.save_as(&SqliteStore, to),
        FileKind::Library => s.save_library_as(&SqliteLibraryStore, to),
    }
    .map_err(|e| e.to_string())
}

/// Los documentos leídos con SQL directo: ficha y contenido, byte por byte.
pub(crate) fn documents(path: &Path) -> Vec<(i64, Vec<rusqlite::types::Value>, Vec<u8>)> {
    let c = external(path);
    let mut q = c
        .prepare("SELECT a.*, b.data FROM attachment a JOIN attachment_blob b ON b.attachment_id = a.id ORDER BY a.id")
        .unwrap();
    let n = q.column_count();
    let rows = q.query_map([], |r| {
        let card = (0..n - 1).map(|i| r.get(i)).collect::<Result<Vec<_>, _>>()?;
        Ok((r.get(0)?, card, r.get(n - 1)?))
    });
    rows.unwrap().collect::<Result<_, _>>().unwrap()
}

/// Todo el archivo sin lo que cambia en cada guardado.
fn content(c: &Connection) -> Dump {
    let mut d = dump(c);
    without_v4(&mut d);
    d.get_mut("app_meta").unwrap().retain(|r| !r.contains("«save_token»") && !r.contains("«created_with»"));
    d
}

fn read(path: &Path) -> Dump {
    content(&external(path))
}

/// Cambio pequeño y conocido: las notas de un proveedor.
fn edit(s: &mut Session) {
    let supplier = s.doc().catalog.suppliers.all()[0].clone();
    s.execute(Command::SetSupplier(Box::new(Supplier { notes: NEW_NOTE.into(), ..supplier }))).unwrap();
}

/// El contenido que debe quedar después de [`edit`].
fn edited(mut d: Dump) -> Dump {
    let rows = d.get_mut("supplier").unwrap();
    let row = rows.iter_mut().find(|r| r.contains("Ferretería Ficticia")).unwrap();
    let (from, to) = (row.find("notes=«").unwrap() + "notes=«".len(), row.rfind("DROP TABLE supplier; --»").unwrap());
    row.replace_range(from..to + "DROP TABLE supplier; --".len(), NEW_NOTE);
    rows.sort();
    d
}

fn files_in(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> =
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    out.sort();
    out
}

fn name(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

/// CM‑01 y CM‑02.
#[test]
fn files_of_m127_change_format_and_nothing_else() {
    for kind in KINDS {
        let (dir, path, [old, new]) = previous(kind);
        assert_eq!(user_version(&path), old);
        let (bytes, before, docs) = (std::fs::read(&path).unwrap(), read(&path), documents(&path));
        for t in crate::catalog_schema::tables_of(kind) {
            assert!(!before[t.name].is_empty(), "{kind:?}: el archivo de prueba tiene {}", t.name);
        }
        assert_eq!(docs.len(), 3, "documentos de los tres dueños");
        let mut s = open(kind, &path);
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "abrir no cambia el archivo");
        assert!(s.notices().is_empty(), "{:?}", s.notices());
        edit(&mut s);
        save(kind, &mut s).unwrap();
        assert_eq!(user_version(&path), new);
        assert!(s.last_save().is_none_or(|r| r.incremental), "se actualiza en su lugar");
        assert!(read(&path) == edited(before), "{kind:?}: solo cambió lo que se editó");
        assert_eq!(documents(&path), docs, "{kind:?}: documentos byte por byte");
        assert_eq!(files_in(dir.path()), [name(&path)]);
        // Lo mismo al volver a abrir, y el documento se lee a través del programa.
        let again = open(kind, &path);
        assert_eq!(again.doc(), s.doc());
        for (a, (_, _, data)) in again.doc().catalog.attachments.all().iter().zip(&docs) {
            assert_eq!(&a.data.read_all().unwrap(), data, "{}", a.file_name);
        }
        for f in again.doc().catalog.fields.all() {
            let text = (f.kind == ResourceFieldKind::Text).then_some(2000);
            assert_eq!((f.max_length, &f.format, f.currency.as_str()), (text, &FieldFormat::Plain, ""), "{}", f.name);
        }
    }
}

/// CM‑01a y CM‑01b: textos de 257 y de 2 001 puntos de código en un archivo de M1.2.7.
#[test]
fn long_texts_of_m127_are_kept_point_by_point() {
    for (n, warned) in [(257, false), (2001, true)] {
        let text: String = "áe\u{301}😀Ñ ".chars().cycle().take(n - 1).chain(['x']).collect();
        let (_dir, path, _) = previous(FileKind::Project);
        tamper(&path, &format!("UPDATE resource_value SET value = '{text}' WHERE field_id = 1"));
        let mut s = open(FileKind::Project, &path);
        for step in ["abrir", "guardar", "volver a abrir"] {
            match step {
                "guardar" => {
                    edit(&mut s);
                    save(FileKind::Project, &mut s).unwrap();
                }
                "volver a abrir" => s = open(FileKind::Project, &path),
                _ => {}
            }
            let c = &s.doc().catalog;
            assert_eq!(c.fields.get(1).unwrap().max_length, Some(2000), "{step}");
            let values: Vec<_> = c.values_of(1).map(|(_, v)| v.clone()).collect();
            assert_eq!(values, [ResourceValue::Text(text.clone())], "{step}: {n}");
            let warning = s.issues().iter().filter(|i| i.message.contains("mide 2001 y el campo admite 2000")).count();
            assert_eq!(warning, usize::from(warned), "{step}: {n}");
        }
        let stored: String =
            external(&path).query_row("SELECT value FROM resource_value WHERE field_id = 1", [], |r| r.get(0)).unwrap();
        assert_eq!(stored, text);
    }
}

/// CM‑03: una falla en cada paso del cambio de formato, y el disco lleno.
#[test]
fn a_failure_at_any_step_leaves_the_previous_format_whole() {
    for kind in KINDS {
        let (dir, path, [old, new]) = previous(kind);
        let (before, docs) = (read(&path), documents(&path));
        let mut s = open(kind, &path);
        edit(&mut s);
        for step in [20, 21, 22, 23, 24, 25, 26, 1, 4, 6, 30] {
            arm(Fault::Error(step));
            let e = save(kind, &mut s).unwrap_err();
            assert!(e.contains(&format!("paso {step}")), "{e}");
            assert_eq!((user_version(&path), read(&path) == before), (old, true), "{kind:?}, paso {step}");
            assert!(s.is_dirty() && documents(&path) == docs);
        }
        // Con el disco lleno: SQLite no puede hacer crecer el archivo.
        let bytes = std::fs::read(&path).unwrap();
        let owner = s.doc().catalog.resources.all()[0].id;
        let big = attachment(AttachmentOwner::Resource(owner), "grande.pdf", vec![7; 3_000_000]);
        s.execute(Command::AddAttachments(vec![big])).unwrap();
        settings("PRAGMA max_page_count = 1");
        let e = save(kind, &mut s).unwrap_err();
        settings("");
        assert!(e.contains("full"), "{e}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{kind:?}: idéntico byte por byte");
        assert!(s.is_dirty());
        assert_eq!(files_in(dir.path()), [name(&path)]);
        save(kind, &mut s).unwrap();
        assert_eq!((user_version(&path), documents(&path).len()), (new, 4));
    }
}

const ENV_FILE: &str = "NEODAPUS_FORMAT_FILE";
const ENV_STEP: &str = "NEODAPUS_FORMAT_STEP";
const ENV_WAIT: &str = "NEODAPUS_FORMAT_WAIT";
const ENV_LARGE: &str = "NEODAPUS_FORMAT_LARGE";
/// El documento con que se corta un guardado a la mitad, y a qué recurso se agrega.
const LARGE: (&str, u64, usize) = ("grande.pdf", 41, 24 * 1024 * 1024);
const OWNER: &str = "R-Ácero 3/8\" (ñ)";

fn kind_of(path: &Path) -> FileKind {
    crate::file_kind(path).unwrap().unwrap()
}

/// Lo que hace el proceso aparte de CM‑04: abre, edita y guarda, y se detiene o se termina
/// de golpe en el paso que le dicen.
///
/// Con [`ENV_LARGE`] guarda un documento grande, encima o en otro archivo, sin detenerse: lo
/// termina quien lo lanzó.
#[test]
#[ignore = "lo lanzan las pruebas de interrupción en un proceso aparte"]
fn interrupted_helper() {
    if let (Ok(file), Ok(to)) = (std::env::var(ENV_FILE), std::env::var(ENV_LARGE)) {
        let kind = kind_of(Path::new(&file));
        let mut s = open(kind, Path::new(&file));
        attach(&mut s, OWNER, LARGE.0, &pdf(LARGE.1, LARGE.2));
        std::fs::write(std::env::var(READY).unwrap(), b"").unwrap();
        let done = if to == file { save(kind, &mut s) } else { save_as(kind, &mut s, Path::new(&to)) };
        done.unwrap();
        return;
    }
    let (Ok(file), Ok(step)) = (std::env::var(ENV_FILE), std::env::var(ENV_STEP)) else { return };
    let (path, step) = (Path::new(&file), step.parse().unwrap());
    let kind = kind_of(path);
    let mut s = open(kind, path);
    edit(&mut s);
    // Memoria mínima: SQLite tiene que escribir en el disco antes de confirmar.
    settings("PRAGMA cache_size = 1");
    arm(if std::env::var(ENV_WAIT).is_ok() { Fault::Wait(step) } else { Fault::Abort(step) });
    let _ = save(kind, &mut s);
    unreachable!("la interrupción no ocurrió");
}

fn launch(path: &Path, step: u8, ready: Option<&Path>) -> Child {
    let mut p = Process::new(std::env::current_exe().unwrap());
    p.args(["--ignored", "--exact", "tests_format9::interrupted_helper", "--nocapture", "--test-threads=1"]);
    p.env(ENV_FILE, path).env(ENV_STEP, step.to_string());
    p.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    if let Some(r) = ready {
        p.env(ENV_WAIT, "1").env(READY, r);
    }
    p.spawn().unwrap()
}

fn journal_of(path: &Path) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push("-journal");
    PathBuf::from(p)
}

/// Tamaño y huella de la obra y de su diario, si existe.
fn state(path: &Path) -> Vec<Option<(usize, String)>> {
    let one = |p: PathBuf| std::fs::read(p).ok().map(|b| (b.len(), neodapus_app::attachments::sha256_hex(&b)));
    vec![one(path.to_path_buf()), one(journal_of(path))]
}

/// CM‑04. La segunda manera simula perder la energía con copias tomadas del mismo instante;
/// no equivale a un corte real, que puede perder escrituras que el disco no terminaba.
#[test]
fn an_interruption_leaves_one_format_or_the_other() {
    // Antes de escribir, columnas agregadas, a la mitad de los valores, todo escrito sin
    // confirmar, y justo después de confirmar.
    const MOMENTS: [u8; 5] = [20, 25, 4, 30, 32];
    for kind in KINDS {
        for step in MOMENTS {
            for simulated in [false, true] {
                let at = format!("{kind:?}, paso {step}, {}", if simulated { "copia" } else { "terminado" });
                let (dir, path, [old, new]) = previous(kind);
                let mode: String = external(&path).query_row("PRAGMA journal_mode", [], |r| r.get(0)).unwrap();
                assert_eq!(mode, "delete", "la prueba solo sirve con el diario de reversión");
                let (before, docs, bytes) = (read(&path), documents(&path), std::fs::read(&path).unwrap());
                let other = tempfile::tempdir().unwrap();
                let found = if simulated {
                    let ready = other.path().join("listo");
                    let mut child = launch(&path, step, Some(&ready));
                    let started = std::time::Instant::now();
                    while !ready.exists() {
                        assert!(child.try_wait().unwrap().is_none(), "{at}: el proceso terminó antes");
                        assert!(started.elapsed().as_secs() < 120, "{at}: el proceso no llegó");
                        std::thread::sleep(std::time::Duration::from_millis(20));
                    }
                    let copied = other.path().join(name(&path));
                    let noted = state(&path);
                    std::fs::copy(&path, &copied).unwrap();
                    if noted[1].is_some() {
                        std::fs::copy(journal_of(&path), journal_of(&copied)).unwrap();
                    }
                    let (after, copy) = (state(&path), state(&copied));
                    child.kill().unwrap();
                    child.wait().unwrap();
                    std::fs::remove_file(&ready).unwrap();
                    assert!(noted == after && noted == copy, "{at}: la captura es de un mismo instante");
                    copied
                } else {
                    assert!(!launch(&path, step, None).wait().unwrap().success(), "{at}");
                    path.clone()
                };
                // De verdad se interrumpió a medias: hay páginas nuevas y un diario caliente.
                if [4, 30].contains(&step) {
                    assert_ne!(std::fs::read(&found).unwrap(), bytes, "{at}: no alcanzó a escribir");
                    assert!(journal_of(&found).exists(), "{at}: no quedó el diario");
                }
                let mut s = open(kind, &found);
                let folder = found.parent().unwrap();
                assert_eq!(files_in(folder), [name(&found)], "{at}: ni diario ni temporales");
                let (version, whole) = if step == 32 { (new, edited(before.clone())) } else { (old, before.clone()) };
                assert_eq!(user_version(&found), version, "{at}");
                assert!(read(&found) == whole, "{at}: un estado íntegro");
                assert_eq!(documents(&found), docs, "{at}");
                // Guardar de nuevo lo termina.
                edit(&mut s);
                save(kind, &mut s).unwrap();
                assert_eq!(user_version(&found), new, "{at}");
                assert!(read(&found) == edited(before), "{at}");
                drop((dir, other));
            }
        }
    }
}

/// Terminar el programa a la mitad de escribir un documento de 24 MB, al guardar y con
/// «Guardar como», deja el archivo de antes o el nuevo, completo (`docs/PLAN_M1.2.9.md`,
/// paso 2; `DISEÑO_M1.2.md` §15, criterio 10). Se termina cuando lo escrito llega a una
/// parte del documento, así el corte cae de verdad a la mitad.
#[test]
fn killing_it_while_a_large_document_is_written_leaves_a_whole_file() {
    let large = pdf(LARGE.1, LARGE.2);
    for kind in KINDS {
        for elsewhere in [false, true] {
            let mut cut = 0;
            for tenth in [1, 4, 7, 9] {
                let at = format!("{kind:?}, {}, a {tenth} décimas", if elsewhere { "guardar como" } else { "guardar" });
                let (dir, path, _) = previous(kind);
                // Se parte de un archivo ya en el formato de hoy.
                let mut s = open(kind, &path);
                save(kind, &mut s).unwrap();
                drop(s);
                let other = tempfile::tempdir().unwrap();
                let to = if elsewhere { other.path().join(name(&path)) } else { path.clone() };
                let (bytes, before, docs) = (std::fs::read(&path).unwrap(), read(&path), documents(&path));
                // La carpeta privada del proceso también es de la prueba.
                let private = tempfile::tempdir().unwrap();
                let ready = private.path().join("listo");
                let mut child = Process::new(std::env::current_exe().unwrap())
                    .args(["--ignored", "--exact", "tests_format9::interrupted_helper", "--test-threads=1"])
                    .envs([(ENV_FILE, path.as_os_str()), (ENV_LARGE, to.as_os_str()), (READY, ready.as_os_str())])
                    .envs(["TMPDIR", "TMP", "TEMP"].map(|k| (k, private.path())))
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                    .unwrap();
                // Lo que ya se escribió en la carpeta de destino, con su diario o su temporal.
                let folder = to.parent().unwrap().to_path_buf();
                let written = || -> u64 {
                    let all = std::fs::read_dir(&folder).unwrap().flatten();
                    // Por su ruta: en Windows, lo que dice la carpeta no se actualiza mientras se escribe.
                    all.filter_map(|e| std::fs::metadata(e.path()).ok()).map(|m| m.len()).sum()
                };
                let limit = if elsewhere { 0 } else { bytes.len() } as u64 + (LARGE.2 / 10 * tenth) as u64;
                let started = std::time::Instant::now();
                while child.try_wait().unwrap().is_none() && !(ready.exists() && written() > limit) {
                    assert!(started.elapsed().as_secs() < 120, "{at}: no avanza");
                }
                let _ = child.kill();
                child.wait().unwrap();

                if elsewhere {
                    assert!(std::fs::read(&path).unwrap() == bytes, "{at}: el original no se toca");
                }
                if elsewhere && !to.exists() {
                    // El destino nunca aparece a medias. El temporal que quedó se borra solo la
                    // próxima vez que se abre el programa.
                    cut += 1;
                    let left = files_in(&folder);
                    assert!(left.iter().all(|n| n.starts_with(".neodapus-tmp-")), "{at}: {left:?}");
                    neodapus_app::attachments::Workspace::clean_leftovers(private.path());
                    assert_eq!(files_in(&folder), Vec::<String>::new(), "{at}: al volver a iniciar");
                    continue;
                }
                let found = open(kind, &to);
                let all = found.doc().catalog.attachments.all();
                for a in all {
                    neodapus_app::attachments::verify(a, &Control::new()).unwrap_or_else(|e| panic!("{at}: {e:?}"));
                }
                if all.len() == docs.len() {
                    cut += 1;
                    assert!(read(&to) == before && documents(&to) == docs, "{at}: es el de antes");
                } else {
                    let last = documents(&to).pop().unwrap();
                    assert!(all.len() == docs.len() + 1 && last.2 == large, "{at}: el nuevo, completo");
                }
                // Se sigue trabajando desde ahí.
                let mut s = found;
                edit(&mut s);
                save(kind, &mut s).unwrap();
                assert!(files_in(&folder).iter().all(|n| !n.ends_with("-journal")), "{at}: no queda el diario");
                drop(dir);
            }
            assert!(cut > 0, "{kind:?}: ningún corte cayó a la mitad");
            println!("{kind:?}, otro archivo {elsewhere}: {cut} de 4 a la mitad");
        }
    }
}

/// CM‑05: mirar no cambia el archivo.
#[test]
fn looking_at_a_previous_file_does_not_change_it() {
    for kind in KINDS {
        let (dir, path, _) = previous(kind);
        let bytes = std::fs::read(&path).unwrap();
        let s = open(kind, &path);
        for a in s.doc().catalog.attachments.all() {
            neodapus_app::attachments::verify(a, &Control::new()).unwrap();
        }
        // F5 y la lista de obras de una carpeta.
        crate::SqliteSourceStore.read_source(&path).unwrap();
        crate::SqliteSourceStore.mark(&path).unwrap();
        neodapus_app::library::scan_folder(&SqliteStore, dir.path(), true, "").unwrap();
        ArchiveStore::check(&SqliteStore, &path, kind, &Control::new()).unwrap();
        drop(s);
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{kind:?}");
        assert_eq!(files_in(dir.path()), [name(&path)]);
    }
}

/// CM‑06: «Guardar como» termina completo o no deja nada.
#[test]
fn save_as_never_leaves_a_partial_file() {
    for kind in KINDS {
        let (dir, path, [old, new]) = previous(kind);
        let ext = path.extension().unwrap().to_str().unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let free = dir.path().join(format!("libre.{ext}"));
        let taken = dir.path().join(format!("ocupado.{ext}"));
        std::fs::copy(&path, &taken).unwrap();
        tamper(&taken, "UPDATE supplier SET notes = 'el otro archivo'");
        let other = std::fs::read(&taken).unwrap();
        let mut s = open(kind, &path);
        edit(&mut s);
        let doc = s.doc().clone();
        let listing = files_in(dir.path());
        // Una biblioteca nueva no sustituye a otro archivo (M1.2.6): se rechaza sin tocarlo.
        let targets = if kind == FileKind::Project { vec![&free, &taken] } else { vec![&free] };
        if kind == FileKind::Library {
            assert!(save_as(kind, &mut s, &taken).unwrap_err().contains("ya hay un archivo"));
        }
        for target in targets.iter().copied() {
            for step in [12, 30, 31] {
                arm(Fault::Error(step));
                let e = save_as(kind, &mut s, target).unwrap_err();
                assert!(e.contains(&format!("paso {step}")), "{e}");
                assert_eq!(files_in(dir.path()), listing, "{kind:?}, paso {step}");
            }
            settings("PRAGMA max_page_count = 60");
            let e = save_as(kind, &mut s, target).unwrap_err();
            settings("");
            assert!(e.contains("full"), "{e}");
            let control = Control::new();
            control.cancel();
            let job = s.save_job(Some(target)).unwrap();
            let e = match kind {
                FileKind::Project => job.run_project(&SqliteStore, &control).err(),
                FileKind::Library => job.run_library(&SqliteLibraryStore, &control).err(),
            };
            assert!(e.unwrap().to_string().contains("se canceló"));
            assert_eq!(files_in(dir.path()), listing);
            assert!(std::fs::read(&taken).unwrap() == other && std::fs::read(&path).unwrap() == bytes);
            assert_eq!((s.doc(), s.is_dirty(), s.path()), (&doc, true, Some(path.as_path())));
        }
        for target in targets {
            save_as(kind, &mut s, target).unwrap();
            assert_eq!(user_version(target), new);
            assert_eq!(open(kind, target).doc(), &doc);
        }
        assert_eq!((user_version(&path), std::fs::read(&path).unwrap() == bytes), (old, true));
        assert_eq!(open(kind, &path).doc().catalog.suppliers.len(), doc.catalog.suppliers.len());
    }
}
