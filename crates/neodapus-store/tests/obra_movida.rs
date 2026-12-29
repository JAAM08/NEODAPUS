//! Guardar una obra cuyo archivo ya no está donde se abrió (RN‑72a; hallazgo m‑5 de la
//! auditoría general de M1.2). Hasta M1.2.8 se escribía otra completa en el lugar anterior y
//! quedaban dos, la movida con lo viejo.

mod completa;
mod copia_datos;

use std::path::{Path, PathBuf};

use completa::*;
use copia_datos::{add, now, price, res};
use neodapus_app::command::Command;
use neodapus_app::{ProjectStore, Session};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal_macros::dec;

struct Opened {
    s: Session,
    path: PathBuf,
    bytes: Vec<u8>,
    dir: tempfile::TempDir,
}

/// Una obra guardada, abierta otra vez y con un cambio sin guardar.
fn opened() -> Opened {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Obra.neodapus");
    let mut s = copia_datos::project("Obra", "MXN", ("MXN", dec!(1)), None);
    add(&mut s, Resource { price: Some(price(Some(dec!(10)), None, 1)), ..res(K::Material, "A", "m") });
    s.save_as(&SqliteStore, &path).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    add(&mut s, Resource { price: Some(price(Some(dec!(11)), None, 1)), ..res(K::Material, "B", "m") });
    let bytes = std::fs::read(&path).unwrap();
    Opened { s, path, bytes, dir }
}

fn labor(code: &str) -> Resource {
    Resource { price: Some(price(Some(dec!(12)), None, 1)), ..res(K::Labor, code, "Jor") }
}

fn codes(path: &Path) -> Vec<String> {
    let s = Session::open(&SqliteStore, path).unwrap();
    s.doc().catalog.resources.all().iter().map(|r| r.code.clone()).collect()
}

fn files(dir: &Path) -> Vec<String> {
    let mut v: Vec<_> =
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    v.sort();
    v
}

/// Guarda, no se puede, y nada cambió: ni en el disco ni en lo que se tiene abierto.
fn refuses(o: &mut Opened) -> String {
    let (doc, list) = (o.s.doc().clone(), files(o.dir.path()));
    let why = o.s.save(&SqliteStore).unwrap_err().to_string();
    assert_eq!(files(o.dir.path()), list, "no se crea ningún archivo");
    assert!(o.s.is_dirty() && *o.s.doc() == doc, "los cambios siguen aquí");
    assert_eq!(o.s.path(), Some(o.path.as_path()));
    assert!(o.s.history().can_undo());
    why
}

#[test]
fn a_project_that_was_moved_renamed_or_deleted_is_not_created_again() {
    for case in ["otro nombre", "otra carpeta", "eliminada", "una carpeta con su nombre"] {
        let mut o = opened();
        let to = match case {
            "otro nombre" => o.dir.path().join("Obra final.neodapus"),
            "otra carpeta" => {
                std::fs::create_dir(o.dir.path().join("Respaldo")).unwrap();
                o.dir.path().join("Respaldo").join("Obra.neodapus")
            }
            _ => o.dir.path().join("papelera"),
        };
        std::fs::rename(&o.path, &to).unwrap();
        if case == "una carpeta con su nombre" {
            std::fs::create_dir(&o.path).unwrap();
        }
        for _ in 0..2 {
            let why = refuses(&mut o);
            assert!(why.contains("ya no está en") && why.contains("Obra.neodapus"), "{case}: {why}");
            assert!(
                why.contains("pudo moverse") && why.contains("«Guardar como» con un nombre nuevo"),
                "{case}: {why}"
            );
        }
        assert!(!o.path.is_file(), "{case}");
        assert_eq!(std::fs::read(&to).unwrap(), o.bytes, "{case}: la movida no se toca");

        // De vuelta en su lugar, se guarda como siempre.
        if o.path.is_dir() {
            std::fs::remove_dir(&o.path).unwrap();
        }
        std::fs::rename(&to, &o.path).unwrap();
        o.s.save(&SqliteStore).unwrap();
        assert!(!o.s.is_dirty());
        assert_eq!(codes(&o.path), ["A", "B"], "{case}");
    }
}

/// «Guardar como» lo resuelve, en otro lugar o en el de antes, y sin tocar la movida.
#[test]
fn saving_elsewhere_solves_it() {
    for same_place in [false, true] {
        let mut o = opened();
        let moved = o.dir.path().join("movida.neodapus");
        std::fs::rename(&o.path, &moved).unwrap();
        refuses(&mut o);
        let to = if same_place { o.path.clone() } else { o.dir.path().join("nueva.neodapus") };
        o.s.save_as(&SqliteStore, &to).unwrap();
        assert_eq!((codes(&to), codes(&moved)), (vec!["A".into(), "B".into()], vec!["A".to_string()]));
        assert_eq!(std::fs::read(&moved).unwrap(), o.bytes);
        // Desde ahí se sigue trabajando como siempre.
        let r = o.s.doc().catalog.resources.all()[0].clone();
        o.s.execute(Command::SetResourceStatus { id: r.id, status: ResourceStatus::Inactive, at: now() }).unwrap();
        o.s.save(&SqliteStore).unwrap();
        assert!(!o.s.is_dirty());
    }
}

/// En su lugar apareció otra obra, u otra cosa: no se escribe encima.
#[test]
fn another_file_in_its_place_is_not_written_over() {
    let mut other = opened();
    add(&mut other.s, labor("OTRA"));
    other.s.save(&SqliteStore).unwrap();
    let another = std::fs::read(&other.path).unwrap();
    let empty: &[u8] = b"";
    for content in [another.as_slice(), b"esto no es una obra de NEODAPUS, son notas de alguien", empty] {
        let mut o = opened();
        let moved = o.dir.path().join("movida.neodapus");
        std::fs::rename(&o.path, &moved).unwrap();
        std::fs::write(&o.path, content).unwrap();
        refuses(&mut o);
        let own = o.path.clone();
        refuses_as(&mut o, &own);
        assert_eq!(std::fs::read(&o.path).unwrap(), content, "la que apareció queda igual");
        assert_eq!(std::fs::read(&moved).unwrap(), o.bytes);
    }
}

/// Abrir la movida es abrir una obra como cualquiera, y si otra sesión la cambió, se dice.
#[test]
fn the_moved_one_opens_with_the_usual_checks() {
    let mut o = opened();
    let moved = o.dir.path().join("movida.neodapus");
    std::fs::rename(&o.path, &moved).unwrap();
    refuses(&mut o);
    let (mut a, mut b) = (Session::open(&SqliteStore, &moved).unwrap(), Session::open(&SqliteStore, &moved).unwrap());
    add(&mut a, labor("C"));
    add(&mut b, labor("D"));
    a.save(&SqliteStore).unwrap();
    assert!(b.save(&SqliteStore).is_err(), "otra sesión la cambió");
    // Una sesión que la tenía abierta en el lugar de antes tampoco escribe sobre lo nuevo.
    std::fs::rename(&moved, &o.path).unwrap();
    assert!(o.s.save(&SqliteStore).is_err());
    assert_eq!(codes(&o.path), ["A", "C"]);
}

/// Con documentos, que se leen del archivo: tampoco se crea nada, y al regresarla se guarda.
#[test]
fn a_project_with_documents_and_versions_is_the_same() {
    let mut w = World::new();
    let id = w.mat("X-DOS");
    w.s.execute(Command::SetResourceStatus { id, status: ResourceStatus::Inactive, at: now() }).unwrap();
    let path = w.path().to_path_buf();
    let moved = path.with_file_name("movida.neodapus");
    std::fs::rename(&path, &moved).unwrap();
    assert!(w.s.save(&SqliteStore).unwrap_err().to_string().contains("ya no está en"));
    assert!(!path.exists() && w.s.is_dirty());
    std::fs::rename(&moved, &path).unwrap();
    save_and_check(&mut w.s, "de vuelta en su lugar");
}

/// «Guardar como» no se puede, y nada cambió: ni en el disco ni en lo que se tiene abierto.
fn refuses_as(o: &mut Opened, to: &Path) -> String {
    let (doc, list, bytes) = (o.s.doc().clone(), files(o.dir.path()), std::fs::read(to).unwrap());
    let why = o.s.save_as(&SqliteStore, to).unwrap_err().to_string();
    assert_eq!((files(o.dir.path()), std::fs::read(to).unwrap()), (list, bytes));
    assert!(o.s.is_dirty() && *o.s.doc() == doc && o.s.history().can_undo(), "los cambios siguen aquí");
    assert_eq!(o.s.path(), Some(o.path.as_path()));
    why
}

/// La movió y la elige en «Guardar como»: es la misma obra y se guarda en su nuevo lugar.
#[test]
fn choosing_the_moved_one_saves_in_it() {
    let mut o = opened();
    let moved = o.dir.path().join("movida.neodapus");
    let mark = SqliteStore.save_token(&o.path).unwrap();
    std::fs::rename(&o.path, &moved).unwrap();
    o.s.save_as(&SqliteStore, &moved).unwrap();
    assert!(!o.s.is_dirty() && !o.path.exists());
    assert_eq!((codes(&moved), o.s.path()), (vec!["A".to_string(), "B".into()], Some(moved.as_path())));
    let file = |t: &str| t.split_once('/').unwrap().0.to_string();
    assert_eq!(file(&mark), file(&SqliteStore.save_token(&moved).unwrap()), "sigue siendo el mismo archivo");
    // Y desde ahí, como siempre.
    add(&mut o.s, labor("C"));
    o.s.save(&SqliteStore).unwrap();
    assert_eq!(codes(&moved), ["A", "B", "C"]);
}

/// Otra sesión ya guardó en la movida: no se escribe encima, y ninguna de las dos pierde nada.
#[test]
fn choosing_the_moved_one_respects_what_another_session_saved() {
    let mut o = opened();
    let older = o.bytes.clone();
    o.s.save(&SqliteStore).unwrap();
    add(&mut o.s, labor("MÍO"));
    let moved = o.dir.path().join("movida.neodapus");
    std::fs::rename(&o.path, &moved).unwrap();
    let mut other = Session::open(&SqliteStore, &moved).unwrap();
    add(&mut other, labor("AJENO"));
    other.save(&SqliteStore).unwrap();
    // También si donde estaba apareció otro archivo, o una copia vieja de la misma obra.
    for (appeared, says) in [
        (None, "recursos: 1 alta"),
        (Some(b"notas".to_vec()), "recursos: 1 alta"),
        (Some(older), "cambie esa copia de nombre"),
    ] {
        if let Some(bytes) = appeared {
            std::fs::write(&o.path, bytes).unwrap();
        }
        let why = refuses_as(&mut o, &moved);
        assert!(why.contains(says) && why.contains("misma obra") && why.contains("nombre nuevo"), "{why}");
        assert_eq!(codes(&moved), ["A", "B", "AJENO"]);
    }
    // Lo suyo se conserva con otro nombre.
    let own = o.dir.path().join("lo mío.neodapus");
    o.s.save_as(&SqliteStore, &own).unwrap();
    assert_eq!((codes(&own).join(" "), codes(&moved).join(" ")), ("A B MÍO".into(), "A B AJENO".into()));
}

/// La obra ya no está y se elige otro archivo que existe: no se sustituye.
#[test]
fn choosing_a_different_project_does_not_replace_it() {
    let another = opened();
    let empty: &[u8] = b"";
    for content in [another.bytes.as_slice(), b"notas de alguien, no una obra", empty] {
        let mut o = opened();
        let to = o.dir.path().join("Ajena.neodapus");
        std::fs::write(&to, content).unwrap();
        std::fs::rename(&o.path, o.dir.path().join("movida.neodapus")).unwrap();
        let why = refuses_as(&mut o, &to);
        assert!(why.contains("hay otro archivo, que no se sustituye") && why.contains("Ajena"), "{why}");
    }
}

/// Mientras la obra sigue en su lugar, «Guardar como» no cambia: sustituye al que se eligió.
#[test]
fn with_the_project_in_its_place_saving_as_is_the_same() {
    let another = opened();
    let mut o = opened();
    let to = o.dir.path().join("Ajena.neodapus");
    std::fs::write(&to, &another.bytes).unwrap();
    o.s.save_as(&SqliteStore, &to).unwrap();
    assert_eq!((codes(&to), codes(&o.path)), (vec!["A".to_string(), "B".into()], vec!["A".into()]));
}

/// La obra como estaba antes de su último guardado: un respaldo.
fn with_backup() -> (Opened, PathBuf) {
    let mut o = opened();
    let backup = o.dir.path().join("Obra-respaldo.neodapus");
    SqliteStore.backup(&o.path, &backup).unwrap();
    o.s.save(&SqliteStore).unwrap();
    add(&mut o.s, labor("MÍO"));
    (o, backup)
}

/// Tampoco cambia sobre un respaldo de la misma obra, si nadie más la ha guardado.
#[test]
fn with_the_project_in_its_place_its_backup_is_replaced() {
    let (mut o, backup) = with_backup();
    o.s.save_as(&SqliteStore, &backup).unwrap();
    assert_eq!((codes(&backup).join(" "), codes(&o.path).join(" ")), ("A B MÍO".into(), "A B".into()));
}

/// Si otra sesión ya la cambió, un respaldo suyo no se sustituye y se pide un nombre nuevo
/// (Antonio, 29/12/2026: «Sí, déjalo», D‑217). Otra obra sí, como siempre.
#[test]
fn with_the_project_changed_by_another_session_its_backup_is_kept() {
    for own_backup in [true, false] {
        let (mut o, backup) = with_backup();
        let mut other = Session::open(&SqliteStore, &o.path).unwrap();
        add(&mut other, labor("AJENO"));
        other.save(&SqliteStore).unwrap();
        let own = o.path.clone();
        let mut to = o.dir.path().join("nueva.neodapus");
        if own_backup {
            let why = refuses_as(&mut o, &backup);
            assert!(
                why.contains("cambió desde que se abrió") && why.contains("Guárdelos con un nombre nuevo"),
                "{why}"
            );
        } else {
            to = o.dir.path().join("Ajena.neodapus");
            std::fs::write(&to, &opened().bytes).unwrap();
        }
        o.s.save_as(&SqliteStore, &to).unwrap();
        assert_eq!((codes(&to).join(" "), codes(&own).join(" ")), ("A B MÍO".into(), "A B AJENO".into()));
        assert_eq!(codes(&backup), ["A"]);
    }
}

/// El respaldo es idéntico a lo último que guardó esta sesión, y otra ya cambió la obra (auditoría
/// final de M1.2.9, D‑217). Compararlo solo con lo que esta sesión conoce no basta: la que cambió
/// es la obra en su lugar.
#[test]
fn a_backup_equal_to_the_last_save_is_kept_if_another_session_changed_the_project() {
    // 1 y 2. Una obra abierta en la primera sesión, con lo suyo guardado.
    let mut o = opened();
    o.s.save(&SqliteStore).unwrap();
    // 3. El respaldo, después: es lo que la primera sesión conoce.
    let backup = o.dir.path().join("Obra-respaldo.neodapus");
    SqliteStore.backup(&o.path, &backup).unwrap();
    assert_eq!(SqliteStore.save_token(&backup), SqliteStore.save_token(&o.path), "es el mismo guardado");
    let kept = std::fs::read(&backup).unwrap();
    // 4 y 5. La segunda sesión la abre, la cambia y la guarda.
    let mut second = Session::open(&SqliteStore, &o.path).unwrap();
    add(&mut second, labor("AJENO"));
    second.save(&SqliteStore).unwrap();
    let theirs = std::fs::read(&o.path).unwrap();
    // 6. La primera cambia algo y no lo guarda.
    add(&mut o.s, labor("MÍO"));
    // 7 y 8. «Guardar como» sobre el respaldo: no.
    let why = refuses_as(&mut o, &backup);
    // 9 y 10. El respaldo y la obra quedan byte por byte como estaban.
    assert_eq!(std::fs::read(&backup).unwrap(), kept);
    assert_eq!(std::fs::read(&o.path).unwrap(), theirs);
    assert_eq!((codes(&backup).join(" "), codes(&o.path).join(" ")), ("A B".into(), "A B AJENO".into()));
    // 11. Lo suyo sigue ahí, sin guardar, y se puede deshacer.
    let mine = |s: &Session| s.doc().catalog.resources.all().iter().any(|r| r.code == "MÍO");
    assert!(o.s.is_dirty() && mine(&o.s) && o.s.history().can_undo());
    o.s.undo().unwrap();
    assert!(!mine(&o.s));
    o.s.redo().unwrap();
    assert!(mine(&o.s) && o.s.is_dirty());
    // 12. Con un nombre nuevo sí, sin tocar ni la obra ni el respaldo.
    assert!(why.contains("con un nombre nuevo"), "{why}");
    let new = o.dir.path().join("lo mío.neodapus");
    o.s.save_as(&SqliteStore, &new).unwrap();
    assert_eq!((codes(&new).join(" "), o.s.path()), ("A B MÍO".into(), Some(new.as_path())));
    assert!(!o.s.is_dirty());
    assert_eq!((std::fs::read(&backup).unwrap(), std::fs::read(&o.path).unwrap()), (kept, theirs));
}

/// La movida, sin cambios, y en su lugar una copia vieja: se ve igual que una obra que otra sesión
/// cambió, así que se detiene. El mensaje dice la salida, y con ella se guarda en la movida.
#[test]
fn with_an_old_copy_in_its_place_the_moved_one_waits_until_the_copy_is_gone() {
    let (mut o, backup) = with_backup();
    let moved = o.dir.path().join("movida.neodapus");
    std::fs::rename(&o.path, &moved).unwrap();
    std::fs::rename(&backup, &o.path).unwrap();
    let why = refuses_as(&mut o, &moved);
    assert!(why.contains("cambie esa copia de nombre o de carpeta y vuelva a elegir la que movió"), "{why}");
    std::fs::rename(&o.path, &backup).unwrap();
    o.s.save_as(&SqliteStore, &moved).unwrap();
    assert_eq!((codes(&moved).join(" "), o.s.is_dirty()), ("A B MÍO".into(), false));
}

/// Otra sesión quitó los documentos y guardó. El respaldo idéntico, que los tiene, no se sustituye, y
/// con un nombre nuevo no se pueden leer: cada mensaje dice qué hacer, y haciéndolo se guarda.
#[test]
fn documents_removed_by_another_session_leave_a_way_out() {
    let mut w = World::new();
    w.s.save(&SqliteStore).unwrap();
    let path = w.path().to_path_buf();
    let (backup, new) = (path.with_file_name("respaldo.neodapus"), path.with_file_name("nueva.neodapus"));
    SqliteStore.backup(&path, &backup).unwrap();
    let kept = std::fs::read(&backup).unwrap();
    let all = |s: &Session| s.doc().catalog.attachments.all().iter().map(|a| a.id).collect::<Vec<_>>();
    let mut other = Session::open(&SqliteStore, &path).unwrap();
    other.execute(Command::RemoveAttachments { ids: all(&other) }).unwrap();
    other.save(&SqliteStore).unwrap();
    add(&mut w.s, labor("MÍO"));
    let save = |s: &mut Session, to: Option<&Path>| match to {
        None => s.save(&SqliteStore).map(drop),
        Some(to) => s.save_as(&SqliteStore, to),
    };
    for to in [None, Some(backup.as_path()), Some(new.as_path())] {
        let why = save(&mut w.s, to).unwrap_err().to_string();
        assert!(why.to_lowercase().contains("quít") || why.contains("Quite aquí"), "{to:?}: {why}");
        assert!(w.s.is_dirty() && !new.exists() && std::fs::read(&backup).unwrap() == kept);
    }
    // El último nombra todos los que faltan, no solo el primero.
    let why = save(&mut w.s, Some(&new)).unwrap_err().to_string();
    for a in w.s.doc().catalog.attachments.all() {
        assert!(why.contains(&a.file_name), "falta «{}» en: {why}", a.file_name);
    }
    w.s.execute(Command::RemoveAttachments { ids: all(&w.s) }).unwrap();
    w.s.save_as(&SqliteStore, &new).unwrap();
    assert!(codes(&new).contains(&"MÍO".to_string()) && !w.s.is_dirty());
}

/// La obra sigue ahí, otra sesión la cambió, y el sistema no la deja abrir: no se toma por movida.
#[test]
fn a_project_the_system_does_not_open_is_not_taken_as_moved() {
    let mut o = opened();
    o.s.save(&SqliteStore).unwrap();
    let backup = o.dir.path().join("Obra-respaldo.neodapus");
    SqliteStore.backup(&o.path, &backup).unwrap();
    let mut other = Session::open(&SqliteStore, &o.path).unwrap();
    add(&mut other, labor("AJENO"));
    other.save(&SqliteStore).unwrap();
    add(&mut o.s, labor("MÍO"));
    let blocked = block(&o.path);
    if std::fs::File::open(&o.path).is_ok() {
        // El administrador de Linux abre todo: aquí no hay cómo impedirlo.
        return;
    }
    let why = refuses_as(&mut o, &backup);
    assert!(why.contains("no se pudo leer") && why.contains("misma obra"), "{why}");
    unblock(&o.path, blocked);
    assert_eq!((codes(&backup).join(" "), codes(&o.path).join(" ")), ("A B".into(), "A B AJENO".into()));
}

/// Otro programa la tiene tomada solo para él, hasta que se suelte lo que devuelve.
#[cfg(windows)]
fn block(path: &Path) -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    Some(std::fs::OpenOptions::new().read(true).share_mode(0).open(path).unwrap())
}

/// Sin permiso de leerla.
#[cfg(unix)]
fn block(path: &Path) -> Option<std::fs::File> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).unwrap();
    None
}

/// Lo suelta y, donde se quitó el permiso, lo regresa.
fn unblock(path: &Path, held: Option<std::fs::File>) {
    drop(held);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    #[cfg(windows)]
    let _ = path;
}

/// Ni siquiera se puede saber qué hay en su lugar: tampoco se toma por movida.
#[cfg(unix)]
#[test]
fn a_project_whose_place_cannot_be_checked_is_not_taken_as_moved() {
    let mut o = opened();
    let backup = o.dir.path().join("Obra-respaldo.neodapus");
    SqliteStore.backup(&o.path, &backup).unwrap();
    std::fs::remove_file(&o.path).unwrap();
    // Un acceso directo a sí mismo: el sistema da un error que no es «no existe».
    std::os::unix::fs::symlink(&o.path, &o.path).unwrap();
    let why = refuses_as(&mut o, &backup);
    assert!(why.contains("no se pudo leer"), "{why}");
}

/// Movida, y se elige un respaldo viejo: no se sustituye, y no se afirma que otra sesión lo cambió.
#[test]
fn choosing_an_old_backup_of_the_moved_one_says_what_it_is() {
    let (mut o, backup) = with_backup();
    std::fs::rename(&o.path, o.dir.path().join("movida.neodapus")).unwrap();
    let why = refuses_as(&mut o, &backup);
    assert!(why.contains("ser una copia anterior") && !why.contains("otra sesión modificó"), "{why}");
    assert_eq!(codes(&backup), ["A"]);
}

/// Si en el lugar de la movida quedó una copia vieja de ella, el programa la toma por la obra:
/// otra obra que se elija se sustituye, como cuando está en su lugar (RN‑72a).
#[test]
fn with_an_old_copy_in_its_place_another_project_is_replaced() {
    let (mut o, backup) = with_backup();
    std::fs::rename(&o.path, o.dir.path().join("movida.neodapus")).unwrap();
    std::fs::rename(&backup, &o.path).unwrap();
    let to = o.dir.path().join("Ajena.neodapus");
    std::fs::write(&to, &opened().bytes).unwrap();
    o.s.save_as(&SqliteStore, &to).unwrap();
    assert_eq!(codes(&to).join(" "), "A B MÍO");
}

/// De un esquema sin identidad, en su lugar y ya guardada por otra sesión: no se reconoce, y el
/// mensaje no dice que ya no está.
#[test]
fn an_older_project_another_session_saved_is_not_called_missing() {
    for k in 1..=4 {
        let mut o = opened();
        std::fs::copy(format!("tests/datos/esquema-{k}.neodapus"), &o.path).unwrap();
        o.s = Session::open(&SqliteStore, &o.path).unwrap();
        add(&mut o.s, labor("MÍO"));
        let mut other = Session::open(&SqliteStore, &o.path).unwrap();
        add(&mut other, labor("AJENO"));
        other.save(&SqliteStore).unwrap();
        let to = o.dir.path().join("Ajena.neodapus");
        std::fs::write(&to, &o.bytes).unwrap();
        let why = refuses_as(&mut o, &to);
        assert!(why.contains("ya no se puede reconocer") && !why.contains("ya no está en"), "esquema {k}: {why}");
    }
}

/// Lo mismo con un respaldo de una obra de esquema 1 a 4 que otra sesión ya guardó en el de hoy.
#[test]
fn the_backup_of_an_older_project_another_session_saved_is_kept() {
    for k in 1..=4 {
        let mut o = opened();
        let backup = o.dir.path().join("Obra-respaldo.neodapus");
        std::fs::copy(format!("tests/datos/esquema-{k}.neodapus"), &o.path).unwrap();
        std::fs::copy(&o.path, &backup).unwrap();
        o.s = Session::open(&SqliteStore, &o.path).unwrap();
        add(&mut o.s, labor("MÍO"));
        let mut other = Session::open(&SqliteStore, &o.path).unwrap();
        add(&mut other, labor("AJENO"));
        other.save(&SqliteStore).unwrap();
        let why = refuses_as(&mut o, &backup);
        assert!(why.contains("ya no se puede reconocer") && why.contains("nombre nuevo"), "esquema {k}: {why}");
        assert!(codes(&o.path).contains(&"AJENO".to_string()));
        // Con la obra como estaba, el respaldo sí se sustituye.
        std::fs::copy(&backup, &o.path).unwrap();
        o.s.save_as(&SqliteStore, &backup).unwrap();
        assert!(codes(&backup).contains(&"MÍO".to_string()), "esquema {k}");
    }
}

/// Un documento que se quitó regresa con Ctrl+Z después de guardar, también en la movida.
#[test]
fn a_removed_document_comes_back_after_saving_in_the_moved_one() {
    for moved in [false, true] {
        let mut w = World::new();
        let a = w.c().attachments.all()[0].clone();
        let bytes = a.data.read_all().unwrap();
        w.s.execute(Command::RemoveAttachments { ids: vec![a.id] }).unwrap();
        let mut path = w.path().to_path_buf();
        if moved {
            let to = path.with_file_name("movida.neodapus");
            std::fs::rename(&path, &to).unwrap();
            w.s.save_as(&SqliteStore, &to).unwrap();
            path = to;
        } else {
            w.s.save(&SqliteStore).unwrap();
        }
        assert!(w.s.save_notices().is_empty(), "movida {moved}: {:?}", w.s.save_notices());
        w.s.undo().unwrap();
        let back = w.c().attachments.get(a.id).unwrap().data.read_all().unwrap();
        assert_eq!(back, bytes, "movida {moved}");
        save_and_check(&mut w.s, "con el documento de regreso");
        assert_eq!(w.path(), path);
    }
}

/// Con documentos que siguen en el archivo: se guarda en la movida y se leen de ahí.
#[test]
fn choosing_the_moved_one_keeps_its_documents() {
    let mut w = World::new();
    let id = w.mat("X-DOS");
    w.s.execute(Command::SetResourceStatus { id, status: ResourceStatus::Inactive, at: now() }).unwrap();
    let path = w.path().to_path_buf();
    let moved = path.with_file_name("movida.neodapus");
    let before: Vec<_> = w.c().attachments.all().iter().map(|a| a.data.read_all().unwrap()).collect();
    assert!(!before.is_empty());
    std::fs::rename(&path, &moved).unwrap();
    // El mensaje no ofrece un nombre nuevo, porque no serviría.
    let why = w.s.save(&SqliteStore).unwrap_err().to_string();
    assert!(why.contains("Con un nombre nuevo no se puede") && why.contains("elíjalo en «Guardar como»"), "{why}");
    // En uno nuevo no se puede: los documentos están en el que se movió, y se dice.
    let why = w.s.save_as(&SqliteStore, &path.with_file_name("nueva.neodapus")).unwrap_err().to_string();
    assert!(why.contains("ya no está el archivo") && why.contains("si lo movió"), "{why}");
    assert!(w.s.is_dirty() && !path.with_file_name("nueva.neodapus").exists());
    w.s.save_as(&SqliteStore, &moved).unwrap();
    let after: Vec<_> = w.c().attachments.all().iter().map(|a| a.data.read_all().unwrap()).collect();
    assert_eq!(after, before);
    save_and_check(&mut w.s, "en su nuevo lugar");
}

/// Las de esquemas anteriores, que no traen la identidad del archivo: igual.
#[test]
fn a_moved_project_of_an_older_schema_is_recognized() {
    for k in 1..=8 {
        let dir = tempfile::tempdir().unwrap();
        let (path, moved) = (dir.path().join("Obra.neodapus"), dir.path().join("movida.neodapus"));
        let other = dir.path().join("Ajena.neodapus");
        std::fs::copy(format!("tests/datos/esquema-{k}.neodapus"), &path).unwrap();
        std::fs::copy(format!("tests/datos/esquema-{}.neodapus", if k == 4 { 3 } else { 4 }), &other).unwrap();
        let mut s = Session::open(&SqliteStore, &path).unwrap();
        add(&mut s, labor("NUEVA"));
        let mut second = Session::open(&SqliteStore, &path).unwrap();
        std::fs::rename(&path, &moved).unwrap();
        assert!(s.save_as(&SqliteStore, &other).is_err(), "esquema {k}: otra obra");
        s.save_as(&SqliteStore, &moved).unwrap_or_else(|e| panic!("esquema {k}: {e}"));
        assert!(codes(&moved).contains(&"NUEVA".to_string()));
        // La que la tenía abierta desde antes ya no puede escribir encima.
        add(&mut second, labor("TARDE"));
        assert!(second.save_as(&SqliteStore, &moved).is_err(), "esquema {k}: otra sesión ya la guardó");
        assert!(codes(&moved).contains(&"NUEVA".to_string()), "esquema {k}");
    }
}
