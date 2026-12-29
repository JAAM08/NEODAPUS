//! Guardar una obra cuyo archivo ya no está donde se abrió (RN‑72a; hallazgo m‑5 de la
//! auditoría general de M1.2). Hasta M1.2.8 se escribía otra completa en el lugar anterior y
//! quedaban dos, la movida con lo viejo.

mod completa;
mod copia_datos;

use std::path::{Path, PathBuf};

use completa::*;
use copia_datos::{add, now, price, res};
use neodapus_app::Session;
use neodapus_app::command::Command;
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
            assert!(why.contains("pudo moverse") && why.contains("Guardar como"), "{case}: {why}");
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
    for content in [another.as_slice(), b"esto no es una obra de NEODAPUS, son notas de alguien"] {
        let mut o = opened();
        let moved = o.dir.path().join("movida.neodapus");
        std::fs::rename(&o.path, &moved).unwrap();
        std::fs::write(&o.path, content).unwrap();
        refuses(&mut o);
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
