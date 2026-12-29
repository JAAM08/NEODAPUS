//! Hallazgo C‑01 de M1.2.9: deshacer se atoraba si la familia que regresa se llama como otra
//! que se quedó porque la usa un recurso ya guardado (RN‑20, D‑196). Antes de corregirlo, cada
//! uno de estos casos se detenía con «ya existe» o «tercer nivel».

mod completa;
mod copia_datos;

use completa::*;
use copia_datos::{add, now, price, res};
use neodapus_app::command::Command;
use neodapus_app::families;
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use rust_decimal_macros::dec;

fn find(w: &World, parent: Option<u64>, name: &str) -> u64 {
    w.c().families.find(parent, name).unwrap_or_else(|| panic!("{name}"))
}

/// Un recurso nuevo en esa familia, con dos precios: ya guardado, no se puede eliminar.
fn protected(w: &mut World, code: &str, family: u64) -> ResourceId {
    let at = |n, d| Some(price(Some(n), None, d));
    let id = add(&mut w.s, Resource { family: Some(family), price: at(dec!(1), 1), ..res(K::Material, code, "m") });
    let r = Resource { price: at(dec!(2), 2), ..w.s.doc().catalog.resources.get(id).unwrap().clone() };
    w.s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    id
}

/// Guarda, deshace todo, revisa, y lo rehace y deshace otra vez, con guardados en medio.
fn goes_and_comes(mut w: World, start: &neodapus_app::ProjectDocument, kept: ResourceId, expected: &str) {
    let end = w.s.doc().clone();
    save_and_check(&mut w.s, "hecho");
    for round in 0..2 {
        let mut said = Vec::new();
        while w.s.history().can_undo() {
            said.extend(w.s.undo().unwrap_or_else(|e| panic!("se atoró: {e}")).1.notices);
            save_and_check(&mut w.s, "deshaciendo");
        }
        assert!(round > 0 || said.iter().any(|n| n.contains("regresó")), "{said:?}");
        let r = w.c().resources.get(kept).unwrap();
        assert_eq!(r.status, ResourceStatus::Inactive);
        assert_eq!(w.c().families.label(r.family), expected, "el que se quedó, en la familia que regresó");
        let (now, _) = without_protected(w.s.doc(), start);
        same(&living(&now), &living(start), &format!("vuelta {round}, todo deshecho"));
        while w.s.history().can_redo() {
            w.s.redo().unwrap_or_else(|e| panic!("rehacer se atoró: {e}"));
            save_and_check(&mut w.s, "rehaciendo");
        }
        same(&living(w.s.doc()), &living(&end), &format!("vuelta {round}, todo rehecho"));
    }
}

#[test]
fn one_was_removed_and_another_with_its_name_stayed() {
    let mut w = World::new();
    let start = w.s.doc().clone();
    let cmd = families::remove(w.c(), find(&w, None, "Vieja"), None, now()).unwrap();
    w.s.execute(cmd).unwrap();
    w.s.execute(Command::AddFamily { parent: None, name: "VIEJA".into() }).unwrap();
    let new = find(&w, None, "Vieja");
    let kept = protected(&mut w, "N-1", new);
    goes_and_comes(w, &start, kept, "Vieja");
}

/// Con subfamilias en las dos: las del mismo nombre también quedan en una sola.
#[test]
fn the_ones_inside_are_joined_too() {
    let mut w = World::new();
    let start = w.s.doc().clone();
    let old = find(&w, None, "X-Eléctrico");
    w.s.execute(families::rename(w.c(), old, "Otra").unwrap().unwrap()).unwrap();
    w.s.execute(Command::AddFamily { parent: None, name: "X-Eléctrico".into() }).unwrap();
    let new = find(&w, None, "X-Eléctrico");
    w.s.execute(Command::AddFamily { parent: Some(new), name: "cable".into() }).unwrap();
    let sub = find(&w, Some(new), "Cable");
    let kept = protected(&mut w, "N-1", sub);
    goes_and_comes(w, &start, kept, "X-Eléctrico › Cable");
}

/// Una subfamilia se volvió familia y se le puso otra dentro: al regresar no cabe.
#[test]
fn what_would_be_a_third_level_goes_to_the_one_that_returns() {
    let mut w = World::new();
    let start = w.s.doc().clone();
    let sub = find(&w, Some(find(&w, None, "X-Eléctrico")), "Cable");
    let up = Family { parent: None, ..w.c().families.get(sub).unwrap().clone() };
    w.s.execute(Command::SetFamily(Box::new(up))).unwrap();
    w.s.execute(Command::AddFamily { parent: Some(sub), name: "Desnudo".into() }).unwrap();
    let inside = find(&w, Some(sub), "Desnudo");
    let kept = protected(&mut w, "N-1", inside);
    goes_and_comes(w, &start, kept, "X-Eléctrico › Cable");
}
