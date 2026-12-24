//! Prueba de la verificación independiente de 6356476 (24/12/2026), llevada al repositorio como
//! regresión. Los casos y los resultados esperados son los que escribió la auditoría.
#![allow(clippy::all)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
use neodapus_store::SqliteStore;
/// C-02: claves repetidas que ya traía una obra de M1.1.
#[test]
fn c02() {
    let dir = tempfile::tempdir().unwrap();
    let mut n = 0;
    for k in 1..=4 {
        let p = dir.path().join("x.neodapus");
        std::fs::copy(format!("tests/datos/esquema-{k}.neodapus"), &p).unwrap();
        let s = Session::open(&SqliteStore, &p).unwrap();
        let mut d = s.doc().clone();
        let mut m: std::collections::BTreeMap<(ResourceKind, String), Vec<ResourceId>> = Default::default();
        for r in d.catalog.resources.all() {
            m.entry((r.kind, norm_v1(&r.code))).or_default().push(r.id)
        }
        for ((kind, _), ids) in m.iter().filter(|(_, v)| v.len() > 1) {
            n += 1;
            let code = d.catalog.resources.get(ids[0]).unwrap().code.clone();
            let antes = d.clone();
            let l = ResourceList::Kind(*kind);
            let s = Setup::new(
                &d.catalog,
                l,
                &format!("Clave\tCosto nacional MXN\n{code}\t77"),
                Place { visible: &vis(l), clicked: None, targets: vec![], copied: None },
            )
            .unwrap();
            let p = plan(&d.catalog, &s, Utc::now(), hoy());
            println!("esquema {k} {code:?} ×{}: {:?}", ids.len(), p.rows[0].outcome);
            assert_eq!((p.rejected(), p.command.is_none()), (1, true));
            // por posición sí se puede, y solo cambia el elegido
            if d.catalog.resources.get(ids[1]).unwrap().percent_base.is_none() {
                let s = Setup::new(
                    &d.catalog,
                    l,
                    "77",
                    Place { visible: &vis(l), clicked: Some(C::NationalCost), targets: vec![ids[1]], copied: None },
                )
                .unwrap();
                let p = plan(&d.catalog, &s, Utc::now(), hoy());
                println!("   por posición {:?}", p.rows[0].outcome);
                if let Some(c) = p.command {
                    c.apply(&mut d).unwrap();
                    let c: Vec<_> = d
                        .catalog
                        .resources
                        .all()
                        .iter()
                        .zip(antes.catalog.resources.all())
                        .filter(|(a, b)| a != b)
                        .map(|(a, _)| a.id)
                        .collect();
                    assert_eq!(c, [ids[1]]);
                }
            }
        }
    }
    println!("{n} casos");
    assert!(n > 0);
}
