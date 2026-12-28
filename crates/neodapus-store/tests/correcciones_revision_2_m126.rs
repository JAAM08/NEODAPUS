//! Lo que pidió la segunda revisión independiente de M1.2.6 (bitácora D‑157): C‑02, C‑04, C‑05
//! y los casos T‑8 a T‑16. C‑01 y C‑07 están en `precio_y_unidad.rs`.

mod copia_datos;

use std::collections::BTreeSet;

use copia_datos::*;
use neodapus_app::command::Command;
use neodapus_app::compare::{self, Answers, Choice, Datum, Row};
use neodapus_app::send::{self, Item};
use neodapus_app::sources::ALL_DATED;
use neodapus_app::task::Control;
use neodapus_app::transfer::{Codes, MissingPart, Pick, Source, SourceName, command as copy};
use neodapus_app::{ProjectDocument, Session};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::SqliteLibraryStore;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn mxn(name: &str) -> Session {
    project(name, "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))))
}

fn material(code: &str, n: Decimal) -> Resource {
    Resource { price: Some(price(Some(n), None, 10)), ..res(K::Material, code, "m") }
}

/// Una biblioteca con esos recursos y una obra que los copió.
fn copied(d: &tempfile::TempDir, items: Vec<Resource>) -> (Origin, Session) {
    let mut l = mxn("L");
    items.into_iter().for_each(|r| _ = add(&mut l, r));
    let o = as_library(&l, &d.path().join("l.neodapuslib"), "L");
    let mut b = mxn("Obra");
    let picks: Vec<Pick> = o.catalog.resources.all().iter().map(|r| Pick::new(0, r.id)).collect();
    b.execute(copy(b.doc(), true, &[o.source()], &picks, true, now()).unwrap()).unwrap();
    (o, b)
}

fn edit(o: &Origin, code: &str, change: impl FnOnce(&mut Resource)) -> Origin {
    let mut s = Session::open_library(&SqliteLibraryStore, &o.path).unwrap();
    set(&mut s, code, change);
    s.save_library(&SqliteLibraryStore).unwrap();
    open_library(&o.path)
}

fn set(s: &mut Session, code: &str, change: impl FnOnce(&mut Resource)) {
    let mut r = get(s.doc(), code);
    change(&mut r);
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
}

fn get(doc: &ProjectDocument, code: &str) -> Resource {
    doc.catalog.resources.all().iter().find(|r| r.code == code).unwrap().clone()
}

fn choice(rows: &[Row], data: &[Datum]) -> Choice {
    rows.iter().map(|r| (r.target, data.iter().copied().collect())).collect()
}

fn update(b: &Session, o: &Origin, rows: &[Row], data: &[Datum], accepted: bool) -> Box<compare::Update> {
    let c = compare::command(b.doc(), &o.source(), rows, &choice(rows, data), &Answers::new(), accepted, now());
    match c {
        Some(Command::UpdateResources(u)) => u,
        other => panic!("{other:?}"),
    }
}

/// El comando armado a mano se rechaza, dice por qué y no cambia nada.
fn refused(b: &mut Session, u: Box<compare::Update>, why: &str) {
    let before = b.doc().clone();
    let e = b.execute(Command::UpdateResources(u)).unwrap_err().to_string();
    assert!(e.contains(why), "{e}");
    assert_eq!(*b.doc(), before);
}

/// La obra abierta como origen de un envío.
fn sender<'a>(s: &'a Session, name: &'a SourceName) -> Source<'a> {
    let d = s.doc();
    Source {
        name,
        catalog: &d.catalog,
        has_currency: true,
        rounding: d.info.rounding.strategy,
        undated: &ALL_DATED,
        carry: &neodapus_app::carry::NOTHING,
    }
}

fn uid(o: &Origin) -> &str {
    let SourceName::Library { file_uid, .. } = &o.name else { panic!() };
    file_uid
}

fn container(o: &Origin) -> ProjectDocument {
    Session::open_library(&SqliteLibraryStore, &o.path).unwrap().doc().clone()
}

/// C‑02: 3 pesos y 3 dólares no son «sin diferencias».
#[test]
fn the_same_number_in_another_currency_is_a_difference() {
    let d = dir();
    let both = Resource { price: Some(price(None, Some(dec!(5)), 10)), ..material("EXT", dec!(1)) };
    let bare = Resource { is_compound: true, ..res(K::Material, "SIN", "m") };
    let (o, mut b) = copied(&d, vec![material("NAC", dec!(3)), both, bare]);
    assert!(compare::linked(b.doc(), &o.source()).iter().all(Row::is_equal));
    // Otra moneda extranjera: solo cambia el que tiene costo en ella.
    let mxn = |f| Currency::described("MXN", f);
    let foreign = |c: &str| Some(Currency::described(c, dec!(0.05)));
    let mut change = |project: Currency, national: Currency, f: Option<Currency>| {
        let set = Box::new(CurrencySet { project, national, foreign: f });
        b.execute(Command::SetCurrencies { set, keep_amounts: true }).unwrap();
        let rows = compare::linked(b.doc(), &o.source());
        let blocked = |r: &Row| {
            let d = r.differences();
            assert!(d.iter().all(|d| d.datum == Datum::Price) && r.available().count() == 0, "{r:?}");
            d.iter().any(|d| d.blocked.as_ref().is_some_and(|w| w.contains("moneda")))
        };
        rows.iter().map(blocked).collect::<Vec<_>>()
    };
    assert_eq!(change(mxn(dec!(1)), mxn(dec!(1)), foreign("EUR")), [false, true, false]);
    let usd = || Currency::described("USD", dec!(1));
    assert_eq!(change(usd(), usd(), foreign("EUR")), [true, true, false]);
}

/// C‑04: cada fórmula con importe fijo se acepta por separado.
#[test]
fn each_fixed_formula_is_accepted_apart() {
    let d = dir();
    let mut l = project("L", "USD", ("MXN", dec!(20)), Some(("USD", dec!(1))));
    let p = Some(price(Some(dec!(100)), Some(dec!(5)), 10));
    add(&mut l, Resource { price: p, ..material("X", dec!(1)) });
    let o = as_library(&l, &d.path().join("l.neodapuslib"), "L");
    let mut b = mxn("Obra");
    b.execute(copy(b.doc(), true, &[o.source()], &[o.pick("X")], false, now()).unwrap()).unwrap();
    let o = edit(&o, "X", |r| {
        (r.formula_national, r.formula_foreign) = ("max(costo, 60)".into(), "costo + 5".into());
    });
    let rows = compare::linked(b.doc(), &o.source());
    let (n, e) = (Datum::Formula(CostPart::National), Datum::Formula(CostPart::Foreign));
    let asked = |data: &[Datum]| compare::consents(&rows[0], &choice(&rows, data)).collect::<Vec<_>>();
    assert_eq!((asked(&[n]), asked(&[e]), asked(&[n, e]), asked(&[])), (vec![n], vec![e], vec![n, e], vec![]));
    // T‑11: también al aplicar se revisa la extranjera.
    let u = update(&b, &o, &rows, &[e], false);
    refused(&mut b, u, "costo + 5");
    let u = update(&b, &o, &rows, &[e], true);
    b.execute(Command::UpdateResources(u)).unwrap();
}

/// C‑05: si al escribir hay otra biblioteca en su lugar, no se toca.
#[test]
fn writing_checks_that_it_is_the_same_library() {
    let d = dir();
    let mut a = mxn("A");
    add(&mut a, material("X", dec!(1)));
    let mine = as_library(&a, &d.path().join("a.neodapuslib"), "Mía");
    let other = as_library(&a, &d.path().join("b.neodapuslib"), "Otra");
    let id = add(&mut a, material("NUEVO", dec!(5)));
    let name = SourceName::Project { name: "A".into() };
    let doc = container(&mine);
    let sent = send::review(&doc, uid(&mine), &sender(&a, &name), &[Pick::new(0, id)]);
    let commands = || send::commands(&doc, &sender(&a, &name), &sent, &Choice::new(), &Answers::new(), false, now());
    std::fs::copy(&other.path, &mine.path).unwrap();
    let before = std::fs::read(&mine.path).unwrap();
    let e =
        send::write(&SqliteLibraryStore, &mine.path, uid(&mine), commands(), &Control::new()).unwrap_err().to_string();
    assert!(e.contains("otra biblioteca"), "{e}");
    assert_eq!(std::fs::read(&mine.path).unwrap(), before);
    send::write(&SqliteLibraryStore, &mine.path, uid(&other), commands(), &Control::new()).unwrap();
}

/// T‑8, T‑9: el comando vuelve a revisar la moneda y la naturaleza.
#[test]
fn the_update_checks_currency_and_kind_again() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("X", dec!(3))]);
    let o = edit(&o, "X", |r| (r.price, r.specs) = (Some(price(Some(dec!(4)), None, 20)), "N".into()));
    let rows = compare::linked(b.doc(), &o.source());
    let mut u = update(&b, &o, &rows, &[Datum::Price], false);
    let eur = Codes { national: "EUR".into(), ..u.items[0].carried.codes.clone().unwrap() };
    u.items[0].carried.codes = Some(eur);
    refused(&mut b, u, "EUR");
    let mut u = update(&b, &o, &rows, &[Datum::Price], false);
    u.items[0].carried.codes = None;
    refused(&mut b, u, "moneda");
    let mut u = update(&b, &o, &rows, &[Datum::Specs], false);
    u.items[0].carried.resource.kind = K::Labor;
    refused(&mut b, u, "otra naturaleza");
}

/// T‑12: una biblioteca guardada con otro nombre tiene los mismos recursos y otra identidad: su
/// liga no vale para ella, ni al comparar ni al enviar.
#[test]
fn the_link_of_another_library_does_not_count() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("X", dec!(3))]);
    let twin = Origin {
        path: o.path.clone(),
        name: SourceName::Library { file_uid: "00000000-0000-4000-a000-00000000000b".into(), name: "Copia".into() },
        catalog: o.catalog.clone(),
        ..open_library(&o.path)
    };
    assert_eq!(compare::linked(b.doc(), &o.source()).len(), 1);
    assert!(compare::linked(b.doc(), &twin.source()).is_empty());
    // Al enviar, la suya se reconoce aunque cambie de clave; la otra solo por la clave.
    set(&mut b, "X", |r| (r.code, r.specs) = ("X-2".into(), "N".into()));
    let name = SourceName::Project { name: "Obra".into() };
    let review = |uid: &str| {
        let picks = [Pick::new(0, get(b.doc(), "X-2").id)];
        send::review(&container(&o), uid, &sender(&b, &name), &picks).remove(0).item
    };
    assert!(matches!(review(uid(&o)), Item::There(_)));
    assert!(matches!(review(uid(&twin)), Item::New(_)));
}

/// T‑13: un homologado de la biblioteca no recibe lo que se envía.
#[test]
fn a_merged_one_of_the_library_does_not_receive() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("X", dec!(3)), material("Y", dec!(3))]);
    // Un cambio que, por su liga, sí podría pasar.
    set(&mut b, "X", |r| r.specs = "N".into());
    let mut doc = container(&o);
    let mut all = doc.catalog.resources.all().to_vec();
    (all[0].status, all[0].merged_into) = (ResourceStatus::Merged, Some(all[1].id));
    doc.catalog.resources = ResourceCatalog::from_stored(all, Default::default()).unwrap();
    let name = SourceName::Project { name: "Obra".into() };
    let picks = [Pick::new(0, get(b.doc(), "X").id)];
    let sent = send::review(&doc, uid(&o), &sender(&b, &name), &picks);
    let target = match &sent[0].item {
        Item::There(r) => {
            assert_eq!(r.available().filter(|d| *d != Datum::Price).count(), 0, "no se reconoce por su liga: {r:?}");
            Some(r.target)
        }
        _ => None,
    };
    let c = send::commands(&doc, &sender(&b, &name), &sent, &Choice::new(), &Answers::new(), false, now());
    assert!(c.is_empty(), "{target:?} {c:?}");
}

/// T‑14: un precio sin fecha también lo dice en la comparación.
#[test]
fn an_undated_price_is_said_when_comparing() {
    let d = dir();
    let (o, b) = copied(&d, vec![material("X", dec!(3))]);
    let o = edit(&o, "X", |r| r.price = Some(price(Some(dec!(4)), None, 20)));
    let undated: BTreeSet<ResourceId> = [o.id("X")].into();
    let rows = compare::linked(b.doc(), &Source { undated: &undated, ..o.source() });
    let there = &rows[0].differences()[0].there;
    assert!(there.ends_with(", sin fecha") && !there.contains("2026"), "{there}");
    assert!(!compare::linked(b.doc(), &o.source())[0].differences()[0].there.contains("sin fecha"));
}

/// T‑15: dos precios que solo difieren en un decimal que no se ve se enseñan distintos.
#[test]
fn prices_that_look_the_same_are_shown_whole() {
    let d = dir();
    let (o, b) = copied(&d, vec![material("X", dec!(3.001))]);
    let o = edit(&o, "X", |r| r.price = Some(price(Some(dec!(3.002)), None, 10)));
    let rows = compare::linked(b.doc(), &o.source());
    let x = &rows[0].differences()[0];
    assert!(x.here.contains("3.001") && x.there.contains("3.002"), "{x:?}");
}

/// T‑16: si al conservar el precio queda igual, no hay comando ni se gasta un Ctrl+Z.
#[test]
fn keeping_the_same_price_is_not_a_change() {
    let d = dir();
    let p = Some(price(Some(dec!(3)), Some(dec!(5)), 10));
    let (o, b) = copied(&d, vec![Resource { price: p, ..material("X", dec!(1)) }]);
    let o = edit(&o, "X", |r| r.price = Some(price(Some(dec!(3)), None, 10)));
    let rows = compare::linked(b.doc(), &o.source());
    let run = |m| {
        let answers = Answers::from([(rows[0].target, m)]);
        compare::command(b.doc(), &o.source(), &rows, &choice(&rows, &[Datum::Price]), &answers, false, now())
    };
    assert!(run(MissingPart::Keep).is_none() && run(MissingPart::Zero).is_some());
}

/// T‑19: lo que se marca junto y dejaría un costo fuera de rango se dice antes de aplicar.
#[test]
fn a_cost_out_of_range_with_the_kept_part_is_said() {
    let d = dir();
    let max = dec!(999999999999);
    let own = Resource { price: Some(price(Some(max), Some(dec!(1)), 10)), ..material("X", dec!(1)) };
    let (o, mut b) = copied(&d, vec![Resource { price: Some(price(Some(dec!(1)), None, 10)), ..own.clone() }]);
    set(&mut b, "X", |r| r.price = Some(price(Some(dec!(1)), Some(dec!(1)), 10)));
    let set_big = |r: &mut Resource| r.price = Some(price(Some(max), None, 20));
    let o = edit(&o, "X", set_big);
    // Los dólares que se conservan, a un tipo de cambio de aquí muy alto.
    let currencies = CurrencySet {
        project: Currency::described("MXN", dec!(1)),
        national: Currency::described("MXN", dec!(1)),
        foreign: Some(Currency::described("USD", dec!(0.000000000002))),
    };
    b.execute(Command::SetCurrencies { set: Box::new(currencies), keep_amounts: true }).unwrap();
    let rows = compare::linked(b.doc(), &o.source());
    let why = |m| {
        let data: BTreeSet<Datum> = [Datum::Price].into();
        compare::conflicts(b.doc(), &o.source(), &rows[0], &data, Some(m))
    };
    assert!(why(MissingPart::Keep).iter().any(|w| w.contains("tipos de cambio")), "{:?}", why(MissingPart::Keep));
    assert!(why(MissingPart::Zero).is_empty(), "{:?}", why(MissingPart::Zero));
}

/// T‑20: al actualizar, la liga tiene que ser del archivo del que se toma.
#[test]
fn an_update_with_the_link_of_another_file_is_refused() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("X", dec!(3))]);
    let o = edit(&o, "X", |r| r.price = Some(price(Some(dec!(4)), None, 20)));
    let rows = compare::linked(b.doc(), &o.source());
    let mut u = update(&b, &o, &rows, &[Datum::Price], false);
    let link = u.items[0].link.as_mut().expect("se renueva con el precio");
    link.library_file_uid = "00000000-0000-4000-a000-00000000000b".into();
    refused(&mut b, u, "la liga no es del archivo");
}
