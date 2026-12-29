//! El precio de un recurso que ya existe solo se toma si la unidad es la misma y si el otro
//! archivo trae un precio (decisión 13 de `docs/PLAN_M1.2.6.md`; bitácora D‑154 y D‑155). Vale
//! al copiar, al comparar, al enviar y en un comando armado a mano.

mod copia_datos;

use copia_datos::*;
use neodapus_app::command::Command;
use neodapus_app::compare::{self, Answers, Choice, Datum};
use neodapus_app::send::{self, Item};
use neodapus_app::transfer::{Outcome, Pick, command, preview};
use neodapus_app::{ProjectDocument, Session};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteStore};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn mxn(name: &str) -> Session {
    project(name, "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))))
}

fn both(n: Decimal, e: Decimal, on: u64) -> Option<CapturedPrice> {
    Some(price(Some(n), Some(e), on))
}

fn material(code: &str, unit: &str, p: Option<CapturedPrice>) -> Resource {
    Resource { price: p, ..res(K::Material, code, unit) }
}

fn get(doc: &ProjectDocument, code: &str) -> Resource {
    doc.catalog.resources.all().iter().find(|r| r.code == code).unwrap().clone()
}

/// En la obra, tres con precio en metros. En el otro archivo, el primero con la misma unidad
/// escrita distinto, el segundo por kilo y el tercero igual.
const UNITS: [(&str, &str); 3] = [("CABLE", " M "), ("CHAPA", "kg"), ("TUBO", "m")];

fn here() -> Session {
    let mut b = mxn("Obra");
    UNITS.iter().for_each(|(c, _)| _ = add(&mut b, material(c, "m", both(dec!(100), dec!(5), 10))));
    b
}

fn there() -> Session {
    let mut a = mxn("Otra");
    for (c, unit) in UNITS {
        add(&mut a, Resource { description: "Allá".into(), ..material(c, unit, both(dec!(90), dec!(4), 20)) });
    }
    a
}

/// Los de la misma unidad tienen el precio nuevo; el otro, el suyo completo. Nada más cambió.
fn only_the_same_unit_changed(before: &ProjectDocument, after: &ProjectDocument) {
    for (code, _) in UNITS {
        let (was, is) = (get(before, code), get(after, code));
        let wanted = if code == "CHAPA" { was.price } else { both(dec!(90), dec!(4), 20) };
        assert_eq!(is, Resource { price: wanted, updated: is.updated, ..was }, "{code}");
    }
}

fn says_both_units(why: &str) {
    assert!(why.contains("unidad") && why.contains("«m»") && why.contains("«kg»"), "{why}");
}

/// Copiar por lote: los compatibles se actualizan y el otro conserva su precio y dice por qué.
#[test]
fn copying_updates_only_those_with_the_same_unit() {
    let d = dir();
    let o = as_project(&mut there(), &d.path().join("a.neodapus"));
    let mut b = here();
    let picks: Vec<Pick> = UNITS.iter().map(|(c, _)| Pick { update_price: true, ..o.pick(c) }).collect();
    let rows = preview(b.doc(), &[o.source()], &picks);
    let why: Vec<_> = rows
        .iter()
        .map(|r| match &r.outcome {
            Outcome::Exists { cannot_update, .. } => cannot_update.clone(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!((&why[0], &why[2]), (&None, &None));
    says_both_units(why[1].as_deref().unwrap());
    assert!(!rows[1].acts() && !rows[1].needs_answer(), "ni forzándolo con la marca puesta");
    let before = b.doc().clone();
    b.execute(command(b.doc(), true, &[o.source()], &picks, false, now()).unwrap()).unwrap();
    only_the_same_unit_changed(&before, b.doc());
    b.undo().unwrap();
    assert_eq!(b.doc().catalog.resources, before.catalog.resources);
}

/// Comparar con la biblioteca de la que se copió: igual. «Marcar todo» no cambia la unidad de
/// uno cuyo precio no pasa; marcada a mano sí, y se dice en qué queda leído el precio.
#[test]
fn comparing_updates_only_those_with_the_same_unit() {
    let d = dir();
    let mut lib = mxn("L");
    UNITS.iter().for_each(|(c, _)| _ = add(&mut lib, material(c, "m", both(dec!(100), dec!(5), 10))));
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "L");
    let mut b = mxn("Obra");
    let picks: Vec<Pick> = UNITS.iter().map(|(c, _)| o.pick(c)).collect();
    b.execute(command(b.doc(), true, &[o.source()], &picks, false, now()).unwrap()).unwrap();
    let mut s = Session::open_library(&SqliteLibraryStore, &o.path).unwrap();
    for (code, unit) in UNITS {
        let r = Resource { unit: unit.trim().into(), price: both(dec!(90), dec!(4), 20), ..get(s.doc(), code) };
        s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    }
    s.save_library(&SqliteLibraryStore).unwrap();
    let o = open_library(&o.path);
    let rows = compare::linked(b.doc(), &o.source());
    let blocked = |i: usize| rows[i].differences().iter().find(|d| d.datum == Datum::Price).unwrap().blocked.clone();
    assert_eq!((blocked(0), blocked(2)), (None, None));
    says_both_units(&blocked(1).unwrap());
    let before = b.doc().clone();
    let run = |b: &mut Session, data: &[Datum]| {
        let choice: Choice = rows.iter().map(|r| (r.target, data.iter().copied().collect())).collect();
        let cmd = compare::command(b.doc(), &o.source(), &rows, &choice, &Answers::new(), false, now()).unwrap();
        b.execute(cmd).unwrap();
    };
    run(&mut b, &[Datum::Price]);
    let link = |doc: &ProjectDocument, c: &str| get(doc, c).origin.unwrap().copied_national;
    assert_eq!((link(b.doc(), "CABLE"), link(b.doc(), "CHAPA")), (Some(Money(dec!(90))), Some(Money(dec!(100)))));
    let without_link = |doc: &ProjectDocument| {
        let mut doc = doc.clone();
        let mut all = doc.catalog.resources.all().to_vec();
        all.iter_mut().for_each(|r| r.origin = None);
        doc.catalog.resources = ResourceCatalog::from_stored(all, Default::default()).unwrap();
        doc
    };
    only_the_same_unit_changed(&without_link(&before), &without_link(b.doc()));
    b.undo().unwrap();
    // De una vez: ni la unidad ni el precio de CHAPA.
    let all: Choice = rows.iter().map(|r| (r.target, r.at_once().collect())).collect();
    assert!(all[&rows[1].target].is_empty() && all[&rows[2].target].contains(&Datum::Price), "{all:?}");
    // «M» y «m» son la misma: esa sí se marca.
    assert_eq!(all[&rows[0].target], [Datum::Price, Datum::Unit].into(), "{all:?}");
    let cmd = compare::command(b.doc(), &o.source(), &rows, &all, &Answers::new(), false, now()).unwrap();
    b.execute(cmd).unwrap();
    let x = get(b.doc(), "CHAPA");
    assert_eq!((x.unit.as_str(), x.price), ("m", both(dec!(100), dec!(5), 10)));
    b.undo().unwrap();
    // A mano: antes dice cómo quedaría. «M» y «m» son la misma y no se dice nada.
    let said = |i: usize| {
        let unit = rows[i].differences().iter().find(|d| d.datum == Datum::Unit);
        unit.map(|d| d.notices.iter().map(ToString::to_string).collect::<Vec<_>>())
    };
    let text = "si la cambia, su precio de $100.00 MXN + US$5.00 USD queda por kg; hoy es por m";
    assert_eq!((said(0), said(1), said(2)), (Some(vec![]), Some(vec![text.to_string()]), None));
    run(&mut b, &[Datum::Price, Datum::Unit]);
    let x = get(b.doc(), "CHAPA");
    assert_eq!((x.unit.as_str(), x.price), ("kg", both(dec!(100), dec!(5), 10)));
    // Comparado otra vez, la unidad ya coincide y el precio se puede tomar.
    let again = compare::linked(b.doc(), &o.source());
    assert_eq!(again[1].at_once().collect::<Vec<_>>(), [Datum::Price]);
}

/// «Marcar todo» sí marca la unidad si el precio ya es el mismo; si es otro, no (T‑21 de la revisión
/// aparte de M1.2.6).
#[test]
fn marking_all_takes_a_unit_that_can_pass() {
    let d = dir();
    let of_here = [("IGUAL", both(dec!(100), dec!(5), 10)), ("OTRO", both(dec!(90), dec!(5), 10))];
    let mut lib = mxn("L");
    of_here.iter().for_each(|(c, _)| _ = add(&mut lib, material(c, "m", both(dec!(100), dec!(5), 10))));
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "L");
    let mut b = mxn("Obra");
    let picks: Vec<Pick> = of_here.iter().map(|(c, _)| o.pick(c)).collect();
    b.execute(command(b.doc(), true, &[o.source()], &picks, false, now()).unwrap()).unwrap();
    for (code, p) in of_here {
        let r = Resource { unit: "rollo".into(), price: p, ..get(b.doc(), code) };
        b.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    }
    let rows = compare::linked(b.doc(), &o.source());
    let marks: Vec<bool> = rows.iter().map(|r| r.at_once().any(|x| x == Datum::Unit)).collect();
    assert_eq!(marks, [true, false]);
}

/// Enviar a la biblioteca: los que ya tiene, igual.
#[test]
fn sending_updates_only_those_with_the_same_unit() {
    let d = dir();
    let o = as_project(&mut there(), &d.path().join("a.neodapus"));
    let l = as_library(&here(), &d.path().join("l.neodapuslib"), "L");
    let mut lib = Session::open_library(&SqliteLibraryStore, &l.path).unwrap();
    let picks: Vec<Pick> = UNITS.iter().map(|(c, _)| o.pick(c)).collect();
    let sent = send::review(lib.doc(), lib.library_uid().unwrap(), &o.source(), &picks);
    let choice: Choice = sent
        .iter()
        .map(|s| match &s.item {
            Item::There(r) => (r.target, Datum::ALL.into()),
            other => panic!("{other:?}"),
        })
        .collect();
    let Item::There(row) = &sent[1].item else { unreachable!() };
    assert_eq!(row.available().count(), 0, "{row:?}");
    says_both_units(row.differences()[0].blocked.as_deref().unwrap());
    assert!(row.at_once().next().is_none());
    let before = lib.doc().clone();
    for c in send::commands(lib.doc(), &o.source(), &sent, &choice, &Answers::new(), false, now()) {
        lib.execute(c).unwrap();
    }
    only_the_same_unit_changed(&before, lib.doc());
}

/// Un comando armado a mano tampoco pone el precio, ni se lleva a los demás a medias.
#[test]
fn a_command_made_by_hand_does_not_force_it() {
    let d = dir();
    let o = as_project(&mut there(), &d.path().join("a.neodapus"));
    let mut b = here();
    let picks: Vec<Pick> = ["CABLE", "TUBO"].iter().map(|c| Pick { update_price: true, ..o.pick(c) }).collect();
    let before = b.doc().clone();
    let Some(Command::ImportResources(mut i)) = command(b.doc(), true, &[o.source()], &picks, false, now()) else {
        panic!()
    };
    i.items[1].carried.resource.unit = "kg".into();
    says_both_units(&b.execute(Command::ImportResources(i)).unwrap_err().to_string());
    let rows: Vec<_> = ["CABLE", "TUBO"]
        .map(|c| compare::pair(b.doc(), &o.source(), &get(b.doc(), c), o.catalog.resources.get(o.pick(c).id), false))
        .into();
    let choice: Choice = rows.iter().map(|r| (r.target, [Datum::Price].into())).collect();
    let make = |b: &Session| match compare::command(b.doc(), &o.source(), &rows, &choice, &Answers::new(), false, now())
    {
        Some(Command::UpdateResources(u)) => u,
        other => panic!("{other:?}"),
    };
    let mut u = make(&b);
    u.items[1].carried.resource.unit = "kg".into();
    says_both_units(&b.execute(Command::UpdateResources(u)).unwrap_err().to_string());
    let mut u = make(&b);
    u.items[1].carried.resource.price = None;
    let e = b.execute(Command::UpdateResources(u)).unwrap_err().to_string();
    assert!(e.contains("no tiene precio"), "{e}");
    assert_eq!(*b.doc(), before, "todo o nada");
}

/// Si el otro archivo no trae ningún precio no hay nada que actualizar, tampoco donde el
/// costo no es obligatorio: compuestos, matrices y equipo de costo horario.
#[test]
fn without_a_price_there_the_one_here_stays() {
    let own = both(dec!(18500), dec!(420), 10);
    let kinds = [
        Resource { is_compound: true, ..res(K::Material, "COMP", "pza") },
        Resource { is_compound: true, ..res(K::Auxiliary, "MATRIZ", "m3") },
        Resource { subkind: Some(ResourceSubkind::EquipmentHourly), ..res(K::Equipment, "HORARIO", "hr") },
    ];
    let d = dir();
    let (mut full, mut empty) = (mxn("Con precio"), mxn("Sin precio"));
    for r in &kinds {
        assert!(!r.needs_cost(), "{}", r.code);
        add(&mut full, Resource { price: own, ..r.clone() });
        add(&mut empty, Resource { specs: "Norma".into(), ..r.clone() });
    }
    // Al comparar la obra con su biblioteca.
    let o = as_library(&full, &d.path().join("l.neodapuslib"), "L");
    let mut b = mxn("Obra");
    let picks: Vec<Pick> = kinds.iter().map(|r| o.pick(&r.code)).collect();
    b.execute(command(b.doc(), true, &[o.source()], &picks, false, now()).unwrap()).unwrap();
    let mut s = Session::open_library(&SqliteLibraryStore, &o.path).unwrap();
    for r in &kinds {
        let r = Resource { price: None, specs: "Norma".into(), ..get(s.doc(), &r.code) };
        s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    }
    s.save_library(&SqliteLibraryStore).unwrap();
    let o = open_library(&o.path);
    let rows = compare::linked(b.doc(), &o.source());
    for row in &rows {
        assert_eq!(row.available().collect::<Vec<_>>(), [Datum::Specs], "{row:?}");
        let d = row.differences().iter().find(|d| d.datum == Datum::Price).unwrap();
        assert!(d.blocked.as_ref().unwrap().contains("no tiene precio"), "{d:?}");
    }
    let all: Choice = rows.iter().map(|r| (r.target, Datum::ALL.into())).collect();
    let cmd = compare::command(b.doc(), &o.source(), &rows, &all, &Answers::new(), false, now()).unwrap();
    // Tampoco con un comando armado a mano.
    let Command::UpdateResources(mut forced) = cmd.clone() else { panic!("{cmd:?}") };
    forced.items.iter_mut().for_each(|i| _ = i.data.insert(Datum::Price));
    let before = b.doc().clone();
    let e = b.execute(Command::UpdateResources(forced)).unwrap_err().to_string();
    assert!(e.contains("no tiene precio") && *b.doc() == before, "{e}");
    b.execute(cmd).unwrap();
    // Al enviar a la biblioteca.
    let from = as_project(&mut empty, &d.path().join("vacia.neodapus"));
    let l = as_library(&full, &d.path().join("m.neodapuslib"), "M");
    let mut lib = Session::open_library(&SqliteLibraryStore, &l.path).unwrap();
    let picks: Vec<Pick> = kinds.iter().map(|r| from.pick(&r.code)).collect();
    let sent = send::review(lib.doc(), lib.library_uid().unwrap(), &from.source(), &picks);
    let all: Choice = sent
        .iter()
        .filter_map(|s| if let Item::There(r) = &s.item { Some((r.target, Datum::ALL.into())) } else { None })
        .collect();
    assert_eq!(all.len(), 3);
    for c in send::commands(lib.doc(), &from.source(), &sent, &all, &Answers::new(), false, now()) {
        lib.execute(c).unwrap();
    }
    for r in &kinds {
        assert_eq!((get(b.doc(), &r.code).price, get(lib.doc(), &r.code).price), (own, own), "{}", r.code);
        assert_eq!(get(b.doc(), &r.code).specs, "Norma", "lo demás sí pasa");
    }
    b.save_as(&SqliteStore, &d.path().join("b.neodapus")).unwrap();
}
