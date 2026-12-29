//! Cada operación de `DISEÑO_M1.2.md` §9.2: se guarda, se abre, se deshace y se rehace, con
//! el archivo guardado entre un paso y otro (`docs/PLAN_M1.2.9.md`, anexo B; §15, criterio 10).

mod completa;
mod copia_datos;

use completa::*;
use neodapus_app::{ProjectDocument, Session};
use neodapus_domain::{PriceRecord, ResourceId};

fn uids(s: &Session) -> Vec<(ResourceId, String)> {
    s.doc().catalog.resources.all().iter().map(|r| (r.id, r.uid.clone())).collect()
}

fn there_and_back(what: &str, change: Change) {
    let mut w = World::new();
    let (start, before, own) = (w.s.doc().clone(), living(w.s.doc()), uids(&w.s));
    let c = change(&w);
    w.run(c);
    let (end, after, new) = (w.s.doc().clone(), living(w.s.doc()), uids(&w.s));
    assert!(end != start, "{what}: no cambió nada");
    // Si no se agregó ningún registro, el historial tiene que ser el mismo, nota por nota. Los
    // de un recurso que regresó traen otro número y la nota «restaurado» (§8.7).
    let history = |s: &Session, d: &ProjectDocument, what: &str| {
        let (now, then) = (&s.doc().catalog.prices, &d.catalog.prices);
        assert!(now.len() >= then.len(), "{what}: se perdió historial");
        if now.len() == then.len() {
            let own = |r: &PriceRecord| (r.resource, r.recorded_at, r.id);
            let (mut a, mut b): (Vec<_>, Vec<_>) = (now.all().collect(), then.all().collect());
            a.sort_by_key(|r| own(r));
            b.sort_by_key(|r| own(r));
            for (x, y) in a.into_iter().zip(b) {
                let same = PriceRecord { id: y.id, note: y.note.clone(), ..x.clone() };
                assert_eq!(if x.note == "restaurado" { &same } else { x }, y, "{what}: cambió el historial");
            }
        }
    };
    save_and_check(&mut w.s, what);
    for round in 1..=2 {
        w.s.undo().unwrap_or_else(|e| panic!("{what}, deshacer {round}: {e}"));
        same(&living(w.s.doc()), &before, &format!("{what}, deshacer {round}"));
        history(&w.s, &start, what);
        assert_eq!(uids(&w.s), own, "{what}: id y uid al deshacer");
        save_and_check(&mut w.s, &format!("{what}, deshecho {round}"));
        w.s.redo().unwrap_or_else(|e| panic!("{what}, rehacer {round}: {e}"));
        same(&living(w.s.doc()), &after, &format!("{what}, rehacer {round}"));
        history(&w.s, &end, what);
        assert_eq!(uids(&w.s), new, "{what}: id y uid al rehacer");
        save_and_check(&mut w.s, &format!("{what}, rehecho {round}"));
    }
}

/// Una operación a la vez, siempre desde la misma obra. Se corren todas y se dicen todas las
/// que fallan.
#[test]
fn every_operation_undoes_and_redoes_with_the_file_saved_in_between() {
    let failed: Vec<&str> = CHANGES
        .iter()
        .filter(|(what, change)| std::panic::catch_unwind(|| there_and_back(what, *change)).is_err())
        .map(|(what, _)| *what)
        .collect();
    assert!(failed.is_empty(), "de {} operaciones, fallan: {failed:?}", CHANGES.len());
}
