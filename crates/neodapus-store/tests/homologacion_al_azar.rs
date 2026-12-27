//! Homologar, revertir, deshacer, rehacer, editar, guardar y abrir en cualquier orden, con
//! obras al azar. Lo que debió quedar lo dice un cálculo hecho aparte (`homologar_aparte`),
//! que lee el archivo con SQL y no usa nada del programa.

mod copia_datos;
mod homologar_aparte;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use copia_datos::*;
use homologar_aparte::{File, cell, faults, links, plain, spoil, text};
use neodapus_app::command::Command;
use neodapus_app::merge::{self, MergePreview};
use neodapus_app::usage::{ResourceUse, SimulatedUsage, UseSite};
use neodapus_app::{ProjectDocument, Session};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// La obra como quedaría en un archivo, sin guardar la sesión.
fn dump(doc: &ProjectDocument, dir: &Path) -> File {
    let path = dir.join("copia.neodapus");
    let _ = std::fs::remove_file(&path);
    Session::from_document(doc.clone(), None).save_as(&SqliteStore, &path).unwrap();
    File::read(&path)
}

/// Lo que se puede deshacer: a quién apunta cada quien, y la tabla de recursos entera.
type Shot = (BTreeMap<u64, u64>, Vec<homologar_aparte::Row>);
fn shot(f: &File) -> Shot {
    (links(f), f.table("resource").to_vec())
}

/// Un uso inventado: de quién era, en qué concepto y cuánto.
struct Use {
    owner: u64,
    node: u64,
    quantity: Decimal,
}

/// De quién es cada uso, contado aparte: se mueve al homologar y regresa al revertir, según
/// los registros del archivo.
fn holders(f: &File, uses: &[Use]) -> Vec<u64> {
    uses.iter()
        .map(|u| {
            let mut now = u.owner;
            for m in f.table("merge_record").iter().filter(|m| cell(m, "reverted_at").is_none()) {
                let own = |s: &&homologar_aparte::Row| {
                    cell(s, "merge_id") == cell(m, "id") && text(s, "source_id") == now.to_string()
                };
                let moved = f.table("merge_source").iter().find(own);
                let tag = format!("{{\"concepto\":{}}}", u.node);
                if moved.is_some_and(|s| text(s, "moved_uses").contains(&tag)) {
                    now = text(m, "target_id").parse().unwrap();
                }
            }
            now
        })
        .collect()
}

/// Importe de todos los usos con el costo final de quien los tiene hoy, contado aparte.
fn used_cost(f: &File, uses: &[Use]) -> Option<Decimal> {
    let held = holders(f, uses);
    uses.iter().zip(held).map(|(u, id)| Some(u.quantity * f.costs(f.resource(id))?.1.ok()?)).sum()
}

/// Si las reglas escritas permiten homologar, contado aparte: naturaleza, unidad, estados,
/// sin cadenas y la parte del precio que falte, aceptada.
fn allowed(f: &File, target: u64, source: u64, accepted: bool) -> bool {
    let (t, s) = (f.resource(target), f.resource(source));
    let points_here = f.table("resource").iter().any(|r| cell(r, "merged_into") == Some(source.to_string()));
    let lacks = |c| cell(s, c).is_some() && cell(t, c).is_none();
    target != source
        && text(t, "status") == "activo"
        && text(s, "status") != "homologado"
        && !points_here
        && text(t, "kind") == text(s, "kind")
        && plain(&text(t, "unit")) == plain(&text(s, "unit"))
        && (accepted || !(lacks("cost_national") || lacks("cost_foreign")))
}

fn some_file(rng: &mut Rng) -> Session {
    let mut s = some_project(rng, "Obra");
    fill(rng, &mut s, 6);
    // Muchos de la misma naturaleza, con unidades que son la misma escritas distinto.
    for i in 0..14 {
        let mut r = some_resource(rng, &s);
        if r.kind == K::Tool || rng.maybe(3) {
            r = res(K::Material, "x", "m");
            r.price = rng.one(&[
                None,
                Some(price(Some(dec!(0)), None, 9)),
                Some(price(Some(dec!(12.5)), None, 40)),
                Some(price(Some(dec!(0.333333333333)), None, 41)),
            ]);
        }
        r.code = format!("H-{i}");
        r.set_unit(rng.one(&["m", "M", " m ", "kg", "m2"]));
        let _ = s.execute(Command::AddResource { resource: Box::new(r), at: now() });
    }
    for i in 0..4 {
        let quantity = Quantity(Decimal::new(rng.pick(90_000) as i64, 3));
        let price = Money(Decimal::new(rng.pick(90_000) as i64, 2));
        let node = BudgetNode::concept(format!("C-{i}"), "Concepto", "m", quantity, price);
        s.execute(Command::Insert { parent: None, index: None, node }).unwrap();
    }
    s
}

fn ids(s: &Session) -> Vec<ResourceId> {
    s.doc().catalog.resources.all().iter().map(|r| r.id).collect()
}

fn look(s: &Session, target: ResourceId, sources: &[ResourceId]) -> MergePreview {
    merge::preview(s.doc(), s.usage(), s.costs(), target, sources, day(300)).unwrap()
}

#[derive(Default, Debug)]
struct Seen {
    merged: usize,
    several: usize,
    refused: usize,
    reverted: usize,
    undone: usize,
    redone: usize,
    undone_saved: usize,
    reopened: usize,
    accepted: usize,
    effects: usize,
}

fn walk(seed: u64, steps: usize, seen: &mut Seen) {
    let mut rng = Rng(seed);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obra.neodapus");
    let mut s = some_file(&mut rng);
    s.save_as(&SqliteStore, &path).unwrap();
    s = Session::open(&SqliteStore, &path).unwrap();
    let all = ids(&s);
    let uses: Vec<Use> = (1..=12)
        .map(|n| Use { owner: rng.one(&all).0, node: 1000 + n, quantity: Decimal::new(1 + rng.pick(9999) as i64, 2) })
        .collect();
    let mut sim = SimulatedUsage::default();
    for u in &uses {
        let site = UseSite::ConceptMatrix { node: NodeId(u.node) };
        let x = ResourceUse { quantity: Some(Quantity(u.quantity)), ..ResourceUse::at(site) };
        sim.0.entry(ResourceId(u.owner)).or_default().push(x);
    }
    let sim = Arc::new(sim);
    s.set_usage(sim.clone());

    // Fotografías de lo que se puede deshacer y de lo que se puede rehacer.
    let (mut back, mut ahead): (Vec<Shot>, Vec<Shot>) = (Vec::new(), Vec::new());
    let mut now_file = dump(s.doc(), dir.path());
    for step in 0..steps {
        let was = now_file.clone();
        let what = rng.pick(12);
        let at = format!("obra {seed}, paso {step}, acción {what}");
        let mut new_step = false;
        let mut touched = BTreeSet::new();
        match what {
            // Homologar, casi siempre algo que pueda proceder.
            0..=3 => {
                let target = rng.one(&all);
                let t = was.resource(target.0);
                let near: Vec<ResourceId> = all
                    .iter()
                    .copied()
                    .filter(|x| {
                        let r = was.resource(x.0);
                        *x != target
                            && text(r, "kind") == text(t, "kind")
                            && plain(&text(r, "unit")) == plain(&text(t, "unit"))
                    })
                    .collect();
                let pool = if near.is_empty() || rng.maybe(5) { &all } else { &near };
                let some: BTreeSet<ResourceId> =
                    (0..1 + rng.pick(4)).map(|_| rng.one(pool)).filter(|x| *x != target).collect();
                let some: Vec<ResourceId> = some.into_iter().collect();
                let view = look(&s, target, &some);
                let accepted: BTreeSet<ResourceId> = some.iter().copied().filter(|_| rng.maybe(2)).collect();
                // Cada uno, por separado, como dicen las reglas.
                let ready: BTreeSet<u64> = view.ready(&accepted).iter().map(|r| r.resource.id.0).collect();
                let should: BTreeSet<u64> =
                    some.iter().filter(|x| allowed(&was, target.0, x.0, accepted.contains(x))).map(|x| x.0).collect();
                assert_eq!(ready, should, "{at}");
                // Ver no es hacer: los pasos de deshacer son los mismos.
                assert_eq!(dump(s.doc(), dir.path()).table("resource"), was.table("resource"), "{at}");
                // El efecto de la vista previa, contra el de los archivos.
                let effect = view.effect(&accepted);
                match view.command(&accepted, now()) {
                    None => {
                        assert!(ready.is_empty(), "{at}");
                        seen.refused += 1;
                    }
                    Some(cmd) => {
                        // Quitar la aceptación hace que se rechace entero.
                        let needed = view.ready(&accepted).iter().any(|r| !r.missing.is_empty());
                        if needed {
                            let Command::MergeResources(m) = &cmd else { unreachable!() };
                            let mut m = m.clone();
                            m.sources.iter_mut().for_each(|x| x.missing_accepted = false);
                            let same = s.doc().clone();
                            assert!(s.execute(Command::MergeResources(m)).is_err(), "{at}");
                            assert_eq!(*s.doc(), same, "{at}");
                            seen.accepted += 1;
                        }
                        s.execute(cmd).unwrap_or_else(|e| panic!("{at}: {e}"));
                        new_step = true;
                        seen.merged += 1;
                        seen.several += usize::from(ready.len() > 1);
                        let after = dump(s.doc(), dir.path());
                        let mut expected = links(&was);
                        expected.extend(ready.iter().map(|x| (*x, target.0)));
                        assert_eq!(links(&after), expected, "{at}");
                        if let (Some(a), Some(b), Some(e)) = (used_cost(&was, &uses), used_cost(&after, &uses), effect)
                        {
                            assert_eq!(b - a, e.0, "{at}");
                            seen.effects += usize::from(!e.0.is_zero());
                        }
                        touched = ready;
                    }
                }
            }
            // Armado a mano, sin pasar por la vista previa.
            4 => {
                let (a, b) = (rng.one(&all), rng.one(&all));
                let get = |x| s.doc().catalog.resources.get(x).unwrap().clone();
                let item =
                    MergeItem { expected: get(a), missing_accepted: rng.maybe(2), moved_uses: "otra cosa".into() };
                let ok = allowed(&was, b.0, a.0, item.missing_accepted);
                let m = MergeRequest { target: get(b), sources: vec![item], at: now() };
                let same = s.doc().clone();
                let r = s.execute(Command::MergeResources(Box::new(m)));
                assert_eq!(r.is_ok(), ok, "{at}: {r:?}");
                if ok {
                    new_step = true;
                    seen.merged += 1;
                    touched = [a.0].into();
                } else {
                    assert_eq!(*s.doc(), same, "{at}");
                    seen.refused += 1;
                }
            }
            5 | 6 => {
                let live = links(&was);
                let Some((id, target)) = live.iter().nth(rng.pick(live.len())).map(|(a, b)| (*a, *b)) else { continue };
                let with = merge::reverts_with(&s.doc().catalog, ResourceId(id));
                let cmd = merge::revert_command(&s.doc().catalog, ResourceId(id), now()).unwrap();
                s.execute(cmd).unwrap();
                new_step = true;
                seen.reverted += 1;
                touched = with.iter().map(|x| x.0).chain([id]).collect();
                let after = links(&dump(s.doc(), dir.path()));
                let mut expected = live.clone();
                expected.retain(|x, _| !touched.contains(x));
                assert_eq!(after, expected, "{at}");
                assert!(touched.iter().all(|x| live[x] == target), "{at}");
            }
            7 | 8 => {
                let Some(then) = back.pop() else { continue };
                s.undo().unwrap_or_else(|e| panic!("{at}: {e}"));
                now_file = dump(s.doc(), dir.path());
                assert_eq!(shot(&now_file), then, "{at}: deshacer");
                ahead.push(shot(&was));
                seen.undone += 1;
                check_kept(&was, &now_file, &path, seen, &at);
                continue;
            }
            9 => {
                let Some(then) = ahead.pop() else { continue };
                s.redo().unwrap_or_else(|e| panic!("{at}: {e}"));
                now_file = dump(s.doc(), dir.path());
                let (new, old) = (shot(&now_file), then);
                assert_eq!(new, old, "{at}: rehacer");
                back.push(shot(&was));
                seen.redone += 1;
                check_kept(&was, &now_file, &path, seen, &at);
                continue;
            }
            // Editar otra cosa: precio, clave o estado.
            10 => {
                let id = rng.one(&all);
                let r = s.doc().catalog.resources.get(id).unwrap().clone();
                let cmd = match rng.pick(3) {
                    0 => Command::SetResource {
                        resource: Box::new(Resource {
                            price: r.price.map(|p| CapturedPrice { date: day(200 + step as u64), ..p }),
                            ..r
                        }),
                        at: now(),
                        origin: PriceChange::Captured,
                    },
                    1 => Command::SetResource {
                        resource: Box::new(Resource { code: format!("N-{step}"), ..r }),
                        at: now(),
                        origin: PriceChange::Captured,
                    },
                    _ => {
                        let status = rng.one(&[ResourceStatus::Active, ResourceStatus::Inactive]);
                        Command::SetResourceStatus { id, status, at: now() }
                    }
                };
                let same = s.doc().clone();
                let merged = text(was.resource(id.0), "status") == "homologado";
                let r = s.execute(cmd);
                assert!(!(merged && r.is_ok() && *s.doc() != same), "{at}: se editó un sustituido");
                now_file = dump(s.doc(), dir.path());
                if r.is_ok() {
                    back.push(shot(&was));
                    ahead.clear();
                }
                assert_eq!(links(&was), links(&now_file), "{at}");
                continue;
            }
            _ => {
                s.save(&SqliteStore).unwrap();
                let saved = File::read(&path);
                assert_eq!(faults(&was, &saved, &BTreeSet::new()), Vec::<String>::new(), "{at}: guardar");
                if rng.maybe(2) {
                    let doc = s.doc().clone();
                    s = Session::open(&SqliteStore, &path).unwrap();
                    assert_eq!(*s.doc(), doc, "{at}: abrir");
                    s.set_usage(sim.clone());
                    (back, ahead) = (Vec::new(), Vec::new());
                    seen.reopened += 1;
                }
            }
        }
        now_file = dump(s.doc(), dir.path());
        assert_eq!(faults(&was, &now_file, &touched), Vec::<String>::new(), "{at}");
        if new_step {
            back.push(shot(&was));
            ahead.clear();
        }
    }
    s.save(&SqliteStore).unwrap();
    let doc = s.doc().clone();
    assert_eq!(*Session::open(&SqliteStore, &path).unwrap().doc(), doc);
}

/// Al deshacer o rehacer, los registros que el archivo ya tenía siguen, y los revertidos
/// siguen revertidos.
fn check_kept(was: &File, after: &File, saved: &Path, seen: &mut Seen, at: &str) {
    let saved = File::read(saved);
    for m in saved.table("merge_record") {
        let y = after.table("merge_record").iter().find(|y| y["id"] == m["id"]);
        let y = y.unwrap_or_else(|| panic!("{at}: se perdió un registro guardado"));
        for c in ["target_id", "merged_at", "note"] {
            assert_eq!(cell(y, c), cell(m, c), "{at}");
        }
        if cell(m, "reverted_at").is_some() {
            assert_eq!(cell(y, "reverted_at"), cell(m, "reverted_at"), "{at}: se borró una reversión guardada");
        }
        let before = was.table("merge_record").iter().find(|y| y["id"] == m["id"]).unwrap();
        seen.undone_saved += usize::from(before != y);
    }
    links(after);
}

#[test]
fn any_order_leaves_what_a_separate_calculation_says() {
    let mut seen = Seen::default();
    // `NEODAPUS_VUELTAS=200` para una corrida larga.
    let rounds = std::env::var("NEODAPUS_VUELTAS").ok().and_then(|n| n.parse().ok()).unwrap_or(12);
    for seed in 0..rounds {
        walk(seed * 7919 + 1, 60, &mut seen);
    }
    println!("{seen:?}");
    let Seen { merged, several, refused, reverted, undone, redone, undone_saved, reopened, accepted, effects } = seen;
    for (n, what) in [
        (merged, "homologadas"),
        (several, "varios a la vez"),
        (refused, "rechazadas"),
        (reverted, "revertidas"),
        (undone, "deshechas"),
        (redone, "rehechas"),
        (undone_saved, "deshechas después de guardar"),
        (reopened, "abiertas otra vez"),
        (accepted, "aceptaciones"),
        (effects, "efectos en el costo"),
    ] {
        assert!(n >= 5, "casi no se probó: {what}, {n}");
    }
}

/// Si el programa cambiara algo que no debe, el segundo cálculo lo tiene que encontrar.
#[test]
fn planted_errors_are_found() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = project("Obra", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
    let full = |code: &str, n: Decimal| {
        let mut r = res(K::Material, code, "m");
        r.price = Some(price(Some(n), Some(dec!(3)), 5));
        r.formula_national = "costo * indice1".into();
        r.indices[0] = Some(dec!(1.1));
        r.date = Some(day(1));
        r
    };
    let (a, b) = (add(&mut s, full("A", dec!(100))), add(&mut s, full("B", dec!(200))));
    add(&mut s, full("C", dec!(300)));
    let node = BudgetNode::concept("1", "Concepto", "m", Quantity(dec!(2)), Money(dec!(10)));
    s.execute(Command::Insert { parent: None, index: None, node }).unwrap();
    let before = dump(s.doc(), dir.path());
    let merge_ab = look(&s, b, &[a]).command(&BTreeSet::new(), now()).unwrap();
    s.execute(merge_ab).unwrap();
    let after = dump(s.doc(), dir.path());
    let own = BTreeSet::from([a.0]);
    assert_eq!(faults(&before, &after, &own), Vec::<String>::new());

    // Las cuentas a mano: 100 × 1.1 + 3 / 0.05, y 2 × 10.
    assert_eq!(after.costs(after.resource(a.0)), Some((dec!(160), Ok(dec!(170)))));
    assert_eq!(after.direct_cost(), dec!(20));

    let bad: Vec<(&str, &str, usize, &str, Option<&str>)> = vec![
        ("el precio del sustituido", "resource", 0, "cost_national", Some("200")),
        ("el precio del que se queda", "resource", 1, "cost_national", Some("100")),
        ("el precio de otro", "resource", 2, "cost_foreign", Some("4")),
        ("los mismos pesos escritos distinto", "resource", 1, "cost_national", Some("200.0")),
        ("una parte que se perdió", "resource", 0, "cost_foreign", None),
        ("una parte que se volvió cero", "resource", 0, "cost_foreign", Some("0")),
        ("la fecha del precio", "resource", 1, "cost_date", Some("2026-01-07")),
        ("la fecha del recurso", "resource", 1, "resource_date", None),
        ("la unidad", "resource", 0, "unit", Some("M")),
        ("la clave", "resource", 0, "code", Some("B")),
        ("la fórmula", "resource", 0, "formula_national", Some("costo")),
        ("un índice", "resource", 0, "index1", Some("1.2")),
        ("la identidad", "resource", 0, "uid", Some("otra")),
        ("el estado de otro", "resource", 2, "status", Some("inactivo")),
        ("el factor de la moneda", "currency", 0, "factor", Some("9")),
        ("el código de la moneda", "currency", 0, "code", Some("EUR")),
        ("un registro del historial", "price_record", 0, "final_cost", Some("1")),
        ("de quién es un registro", "price_record", 0, "resource_id", Some("2")),
        ("el precio del concepto", "budget_node", 0, "unit_price", Some("11")),
        ("la cantidad del concepto", "budget_node", 0, "quantity", Some("3")),
    ];
    for (what, table, row, column, value) in bad {
        assert_ne!(faults(&before, &spoil(&after, table, row, column, value), &own), Vec::<String>::new(), "{what}");
    }
    // Un renglón de menos en el historial, y un recurso de más.
    let mut less = after.clone();
    less.0.get_mut("price_record").unwrap().pop();
    assert_ne!(faults(&before, &less, &own), Vec::<String>::new());
    let mut more = after.clone();
    let copy = more.0["resource"][0].clone();
    more.0.get_mut("resource").unwrap().push(copy);
    assert_ne!(faults(&before, &more, &own), Vec::<String>::new());
    // Un registro anterior que se pierde o cambia.
    let mut lost = after.clone();
    lost.0.get_mut("merge_record").unwrap().clear();
    assert_ne!(faults(&after, &lost, &own), Vec::<String>::new());
    let other = spoil(&after, "merge_source", 0, "moved_uses", Some("[{}]"));
    assert_ne!(faults(&after, &other, &own), Vec::<String>::new());
    // Cancelar no toca a nadie: hasta la hora cuenta.
    assert_ne!(
        faults(&before, &spoil(&before, "resource", 0, "updated", None), &BTreeSet::new()),
        Vec::<String>::new()
    );
    assert_ne!(faults(&before, &after, &BTreeSet::new()), Vec::<String>::new());
    // Y los enlaces imposibles.
    let broken = |f: File| std::panic::catch_unwind(move || links(&f)).is_err();
    assert!(!broken(after.clone()));
    assert!(broken(spoil(&after, "resource", 1, "status", Some("homologado"))));
    assert!(broken(spoil(&after, "resource", 0, "merged_into", Some("3"))));
    assert!(broken(spoil(&after, "resource", 0, "unit", Some("kg"))));
    assert!(broken(spoil(&after, "resource", 0, "kind", Some("mano_de_obra"))));
    assert!(broken(spoil(&after, "merge_record", 0, "reverted_at", Some("2026-12-27T00:00:00Z"))));
}

/// Los mismos errores, puestos al revertir y al cancelar: también se encuentran (precisión 4).
#[test]
fn planted_errors_are_found_when_reverting_and_cancelling() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = project("Obra", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
    let full = |code: &str| {
        let mut r = res(K::Material, code, "m");
        r.price = Some(price(Some(dec!(10)), Some(dec!(2)), 5));
        r.formula_national = "costo * 1.5".into();
        r
    };
    let (a, b) = (add(&mut s, full("A")), add(&mut s, full("B")));
    let first = dump(s.doc(), dir.path());
    s.execute(look(&s, b, &[a]).command(&BTreeSet::new(), now()).unwrap()).unwrap();
    let before = dump(s.doc(), dir.path());
    s.execute(merge::revert_command(&s.doc().catalog, a, now()).unwrap()).unwrap();
    let after = dump(s.doc(), dir.path());
    let own = BTreeSet::from([a.0]);
    assert_eq!(faults(&before, &after, &own), Vec::<String>::new());
    assert_eq!(faults(&first, &first, &BTreeSet::new()), Vec::<String>::new());
    for (base, good, own) in [(&before, &after, own), (&first, &first, BTreeSet::new())] {
        for (what, value) in [
            ("cost_national", Some("11")),
            ("cost_foreign", None),
            ("cost_date", Some("2026-02-02")),
            ("unit", Some("kg")),
            ("formula_national", Some("costo")),
        ] {
            for row in [0, 1] {
                let bad = spoil(good, "resource", row, what, value);
                assert_ne!(faults(base, &bad, &own), Vec::<String>::new(), "{what} {row}");
            }
        }
        let bad = spoil(good, "currency", 0, "code", Some("EUR"));
        assert_ne!(faults(base, &bad, &own), Vec::<String>::new());
    }
}
