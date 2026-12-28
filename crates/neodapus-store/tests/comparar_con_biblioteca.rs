//! Comparar la obra con su biblioteca y pasar solo lo que se elige (`docs/PLAN_M1.2.6.md`,
//! paso 6; diseño §4.2). Qué cambió y qué debió quedar se calcula aparte, leyendo los
//! archivos con SQL ([`copia_aparte`]).

mod calculo_aparte;
mod copia_aparte;
mod copia_datos;

use std::collections::BTreeSet;

use copia_aparte::{Dump, From, Update, asks, differences, linked, no_price_from, verify_update};
use copia_datos::*;
use neodapus_app::Session;
use neodapus_app::command::Command;
use neodapus_app::compare::{self, Answers, Choice, Datum, Found, Row, conflicts, unanswered};
use neodapus_app::transfer::{MissingPart, Notice, Pick, command as copy};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteStore};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn from_of(o: &Origin) -> From {
    From::Library(o.name.to_string().trim_start_matches("la biblioteca «").trim_end_matches('»').to_string())
}

fn mxn(name: &str) -> Session {
    project(name, "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))))
}

fn material(code: &str, n: Decimal) -> Resource {
    Resource { price: Some(price(Some(n), None, 10)), ..res(K::Material, code, "m") }
}

/// Una biblioteca con esos recursos y una obra que ya los copió.
fn copied(d: &tempfile::TempDir, items: Vec<Resource>) -> (Origin, Session) {
    let mut lib = mxn("L");
    items.into_iter().for_each(|r| _ = add(&mut lib, r));
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "Maestra");
    let mut b = mxn("Obra");
    let picks: Vec<Pick> = o.catalog.resources.all().iter().map(|r| Pick::new(0, r.id)).collect();
    let cmd = copy(b.doc(), true, &[o.source()], &picks, true, now()).unwrap();
    b.execute(cmd).unwrap();
    b.save_as(&SqliteStore, &d.path().join("obra.neodapus")).unwrap();
    (o, b)
}

/// Edita la biblioteca como lo haría el usuario y la abre otra vez.
fn edit(o: &Origin, change: impl FnOnce(&mut Session)) -> Origin {
    let mut s = Session::open_library(&SqliteLibraryStore, &o.path).unwrap();
    change(&mut s);
    s.save_library(&SqliteLibraryStore).unwrap();
    open_library(&o.path)
}

fn set(s: &mut Session, code: &str, change: impl FnOnce(&mut Resource)) {
    let c = &s.doc().catalog.resources;
    let mut r = c.get(c.find_code(K::Material, code).unwrap()).unwrap().clone();
    change(&mut r);
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
}

fn rows(b: &Session, o: &Origin) -> Vec<Row> {
    compare::linked(b.doc(), &o.source())
}

fn changed(row: &Row) -> BTreeSet<String> {
    row.differences().iter().map(|d| d.datum.label().to_string()).collect()
}

fn choice(rows: &[Row], data: &[Datum]) -> Choice {
    rows.iter().map(|r| (r.target, data.iter().copied().collect())).collect()
}

fn update(b: &Session, o: &Origin, rows: &[Row], choice: &Choice, accepted: bool) -> Option<Command> {
    answered(b, o, rows, choice, &Answers::new(), accepted)
}

fn answered(b: &Session, o: &Origin, rows: &[Row], c: &Choice, a: &Answers, accepted: bool) -> Option<Command> {
    compare::command(b.doc(), &o.source(), rows, c, a, accepted, now())
}

fn block(row: &Row, datum: Datum) -> String {
    let d = row.differences().iter().find(|d| d.datum == datum).expect("sale en la comparación");
    d.blocked.clone().unwrap_or_default()
}

fn get(s: &Session, code: &str) -> Resource {
    let c = &s.doc().catalog.resources;
    c.get(c.find_code(K::Material, code).unwrap()).unwrap().clone()
}

/// Recién copiado no hay nada que actualizar, y lo que no es de la biblioteca no sale.
#[test]
fn just_copied_there_is_nothing_to_update() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("A", dec!(10)), material("B", dec!(20))]);
    add(&mut b, material("PROPIO", dec!(5)));
    let all = rows(&b, &o);
    assert_eq!(all.len(), 2);
    assert!(all.iter().all(Row::is_equal), "{all:?}");
    assert!(update(&b, &o, &all, &choice(&all, &Datum::ALL), true).is_none());
}

/// Sale exactamente lo que cambió, solo cambia lo que se marca y Ctrl+Z lo regresa.
#[test]
fn only_what_is_chosen_changes() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("A", dec!(10)), material("B", dec!(20))]);
    let o = edit(&o, |s| {
        family(s, None, "Nueva");
        let f = s.doc().catalog.families.find(None, "Nueva");
        set(s, "A", |r| {
            r.price = Some(price(Some(dec!(12)), Some(dec!(3)), 40));
            r.description = "Otra descripción".into();
            r.family = f;
        });
    });
    let all = rows(&b, &o);
    assert_eq!(changed(&all[0]), ["Descripción", "Familia", "Precio"].map(String::from).into());
    assert!(all[1].is_equal());
    let before = b.doc().catalog.clone();
    // Sin marcar nada no hay comando.
    assert!(update(&b, &o, &all, &Choice::new(), true).is_none());
    b.execute(update(&b, &o, &all, &choice(&all, &[Datum::Price]), false).unwrap()).unwrap();
    let a = get(&b, "A");
    assert_eq!(a.price, Some(price(Some(dec!(12)), Some(dec!(3)), 40)));
    assert_eq!((a.description.as_str(), a.family), ("Descripción de A", None));
    let link = a.origin.unwrap();
    assert_eq!((link.copied_national, link.copied_foreign), (Some(Money(dec!(12))), Some(Money(dec!(3)))));
    // La siguiente comparación ya solo enseña lo que falta.
    assert_eq!(changed(&rows(&b, &o)[0]), ["Descripción", "Familia"].map(String::from).into());
    b.undo().unwrap();
    assert_eq!(b.doc().catalog.resources, before.resources);
    // Los registros son los mismos; un número ya usado no se repite.
    assert!(b.doc().catalog.prices.all().eq(before.prices.all()));
}

/// Pasar otros datos sin el precio no renueva la liga: el precio de referencia sigue siendo
/// el que se copió.
#[test]
fn without_the_price_the_link_stays() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("A", dec!(10))]);
    let o = edit(&o, |s| {
        set(s, "A", |r| (r.price, r.specs) = (Some(price(Some(dec!(12)), None, 40)), "Norma".into()));
    });
    let was = get(&b, "A").origin;
    let all = rows(&b, &o);
    b.execute(update(&b, &o, &all, &choice(&all, &[Datum::Specs]), false).unwrap()).unwrap();
    let a = get(&b, "A");
    assert_eq!((a.specs.as_str(), &a.origin), ("Norma", &was));
    assert_eq!(changed(&rows(&b, &o)[0]), ["Precio".to_string()].into());
}

/// Uno que se borró de la biblioteca, uno inactivo allá y uno de otra naturaleza.
#[test]
fn what_is_not_there_is_said() {
    let d = dir();
    let (o, b) = copied(&d, vec![material("A", dec!(10)), material("B", dec!(20)), material("C", dec!(20))]);
    let o = edit(&o, |s| {
        let id = |s: &Session, c| s.doc().catalog.resources.find_code(K::Material, c).unwrap();
        let (a, b, c) = (id(s, "A"), id(s, "B"), id(s, "C"));
        s.execute(Command::RemoveResource { id: a }).unwrap();
        s.execute(Command::SetResourceStatus { id: b, status: ResourceStatus::Inactive, at: now() }).unwrap();
        s.execute(Command::ConvertResource { id: c, kind: K::Auxiliary, subkind: None, at: now() }).unwrap();
    });
    let all = rows(&b, &o);
    assert_eq!(all[0].found, Found::Gone);
    assert!(all[1].notices.iter().any(|n| n.contains("inactivo")), "{:?}", all[1]);
    assert_eq!(all[2].found, Found::OtherKind(K::Auxiliary));
    assert!(update(&b, &o, &all, &choice(&all, &Datum::ALL), true).is_none());
}

/// Los candados: unidad con cotizaciones, clave ocupada, monedas y costo obligatorio.
#[test]
fn what_cannot_change_says_why() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("A", dec!(10)), material("B", dec!(20)), material("C", dec!(5))]);
    let supplier = supplier(&mut b, "P");
    let quote = Quote {
        id: 0,
        supplier,
        date: day(5),
        valid_until: None,
        folio: String::new(),
        currency: CostPart::National,
        default_tax_mode: TaxMode::Without,
        default_tax_rate: None,
        voided: false,
        notes: String::new(),
    };
    let line = QuoteLine {
        id: 0,
        quote: 0,
        resource: get(&b, "A").id,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: "m".into(),
        original_price: Money(dec!(9)),
        tax_mode: TaxMode::Without,
        tax_rate: None,
        unit_factor: dec!(1),
        net_price: None,
        comparable_price: None,
    };
    b.execute(Command::AddQuote { quote: Box::new(quote), lines: vec![line] }).unwrap();
    add(&mut b, material("OCUPADA", dec!(1)));
    let o = edit(&o, |s| {
        set(s, "A", |r| r.unit = "pza".into());
        set(s, "B", |r| r.code = "ocupada".into());
        set(s, "C", |r| (r.is_compound, r.price) = (true, None));
    });
    let all = rows(&b, &o);
    assert!(block(&all[0], Datum::Unit).contains("de cotización"), "{:?}", all[0]);
    assert!(block(&all[1], Datum::Code).contains("ya existe"), "{:?}", all[1]);
    assert!(block(&all[2], Datum::Price).contains("no tiene precio"), "{:?}", all[2]);
    // Aunque se marque todo, lo que tiene candado no entra.
    let cmd = update(&b, &o, &all, &choice(&all, &Datum::ALL), true).unwrap();
    b.execute(cmd).unwrap();
    assert_eq!(get(&b, "A").unit, "m");
    let c = get(&b, "C");
    assert!(c.is_compound && c.price == Some(price(Some(dec!(5)), None, 10)));
    // Con la biblioteca en otra moneda, el precio no pasa; lo demás sí.
    let o = edit(&o, |s| {
        let mut set = s.doc().catalog.currencies.clone();
        set.foreign = Some(Currency::described("EUR", dec!(0.04)));
        s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }).unwrap();
        self::set(s, "A", |r| {
            (r.unit, r.price, r.specs) = ("m".into(), Some(price(Some(dec!(1)), Some(dec!(1)), 40)), "x".into());
        });
    });
    let all = rows(&b, &o);
    assert!(block(&all[0], Datum::Price).contains("EUR"), "{:?}", all[0]);
    assert_eq!(block(&all[0], Datum::Specs), "");
}

/// Los avisos no quitan ni ponen nada: precio en cero y precio más viejo (decisión 8).
#[test]
fn zero_and_older_prices_are_only_mentioned() {
    let d = dir();
    let (o, b) = copied(&d, vec![material("A", dec!(10)), material("B", dec!(20))]);
    let o = edit(&o, |s| {
        set(s, "A", |r| r.price = Some(price(Some(dec!(0)), None, 40)));
        set(s, "B", |r| r.price = Some(price(Some(dec!(19)), None, 2)));
    });
    let all = rows(&b, &o);
    let of = |i: usize| all[i].differences()[0].clone();
    assert!(of(0).notices.contains(&Notice::ZeroPrice) && of(0).blocked.is_none());
    assert!(matches!(of(1).notices[..], [Notice::OlderPrice { .. }]) && of(1).blocked.is_none());
}

/// Dos datos que no se admiten juntos se dicen antes de aplicar, y el comando los rechaza
/// completo.
#[test]
fn a_choice_that_does_not_hold_is_refused_whole() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("A", dec!(10)), material("B", dec!(20))]);
    let o = edit(&o, |s| {
        set(s, "A", |r| r.price = Some(price(Some(dec!(11)), None, 40)));
        set(s, "B", |r| (r.unit, r.percent_base, r.price) = ("(%)mo".into(), Some(PercentBase::Labor), None));
    });
    let all = rows(&b, &o);
    let source = o.source();
    let both: BTreeSet<Datum> = [Datum::Unit].into();
    assert!(!conflicts(b.doc(), &source, &all[1], &both, None).is_empty(), "porcentual y con costo");
    let mut wanted = choice(&all, &[Datum::Price]);
    wanted.insert(all[1].target, both);
    let before = b.doc().clone();
    assert!(b.execute(update(&b, &o, &all, &wanted, false).unwrap()).is_err());
    assert_eq!(*b.doc(), before, "no entró ni el que sí se podía");
}

/// Si la obra cambió con la comparación a la vista, no se aplica nada.
#[test]
fn a_comparison_that_is_no_longer_true_is_not_applied() {
    let d = dir();
    let (o, mut b) = copied(&d, vec![material("A", dec!(10))]);
    let o = edit(&o, |s| set(s, "A", |r| r.price = Some(price(Some(dec!(11)), None, 40))));
    let all = rows(&b, &o);
    let cmd = update(&b, &o, &all, &choice(&all, &[Datum::Price]), false).unwrap();
    set(&mut b, "A", |r| r.price = Some(price(Some(dec!(50)), None, 41)));
    assert!(b.execute(cmd).unwrap_err().to_string().contains("cambió mientras"));
    assert_eq!(get(&b, "A").price, Some(price(Some(dec!(50)), None, 41)));
}

/// Una fórmula con importe fijo entre obras de distinta moneda pide aceptarse (decisión 6).
#[test]
fn a_fixed_amount_needs_consent_here_too() {
    let d = dir();
    let mut lib = project("L", "USD", ("MXN", dec!(20)), Some(("USD", dec!(1))));
    add(&mut lib, material("A", dec!(100)));
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "Maestra");
    let mut b = mxn("Obra");
    b.execute(copy(b.doc(), true, &[o.source()], &[o.pick("A")], false, now()).unwrap()).unwrap();
    let o = edit(&o, |s| set(s, "A", |r| r.formula_national = "max(costo, 60)".into()));
    let all = rows(&b, &o);
    let data = [Datum::Formula(CostPart::National)];
    let wanted = choice(&all, &data);
    assert!(compare::needs_consent(&all, &wanted) && !compare::needs_consent(&all, &Choice::new()));
    assert!(b.execute(update(&b, &o, &all, &wanted, false).unwrap()).unwrap_err().to_string().contains("importe fijo"));
    b.execute(update(&b, &o, &all, &wanted, true).unwrap()).unwrap();
    assert_eq!(get(&b, "A").formula_national, "max(costo, 60)");
}

/// Una obra con 50 000 recursos de la biblioteca se compara, y se envía, sin detener la
/// ventana. El límite es amplio: lo que se busca es que no crezca con el cuadrado.
#[test]
fn fifty_thousand_are_compared_at_once() {
    let empty = || Catalog { currencies: mxn("x").doc().catalog.currencies.clone(), ..Default::default() };
    let resources = |change: &dyn Fn(&mut Resource)| {
        let all = (0..50_000u64).map(|i| {
            let mut r = material(&format!("M{i:05}"), dec!(1));
            (r.id, r.uid) = (ResourceId(i + 1), format!("00000000-0000-4000-8000-{i:012}"));
            change(&mut r);
            r
        });
        ResourceCatalog::from_stored(all.collect(), Default::default()).unwrap()
    };
    let c = Catalog { resources: resources(&|_| {}), ..empty() };
    let library = neodapus_app::transfer::SourceName::Library {
        file_uid: "00000000-0000-4000-a000-000000000001".into(),
        name: "L".into(),
    };
    let name = neodapus_app::transfer::SourceName::Project { name: "O".into() };
    let copied = |r: &mut Resource| {
        r.origin = neodapus_app::transfer::link(&library, r, now());
        (r.uid, r.description) = (format!("00000000-0000-4000-9000-{:012}", r.id.0), "Otra".into());
    };
    let o = Catalog { resources: resources(&copied), ..empty() };
    let source = |name, catalog| neodapus_app::transfer::Source {
        name,
        catalog,
        has_currency: true,
        rounding: Default::default(),
        undated: &neodapus_app::sources::ALL_DATED,
        carry: &neodapus_app::carry::NOTHING,
    };
    let doc = |catalog: &Catalog| neodapus_app::ProjectDocument { catalog: catalog.clone(), ..Default::default() };
    let (obra, lib) = (doc(&o), doc(&c));
    let start = std::time::Instant::now();
    let rows = compare::linked(&obra, &source(&library, &c));
    let compared = start.elapsed();
    assert!(rows.len() == 50_000 && rows.iter().all(|r| r.differences().len() == 1));
    let picks: Vec<Pick> = o.resources.all().iter().map(|r| Pick::new(0, r.id)).collect();
    let start = std::time::Instant::now();
    let sent = neodapus_app::send::review(&lib, "00000000-0000-4000-a000-000000000001", &source(&name, &o), &picks);
    let reviewed = start.elapsed();
    assert_eq!(sent.len(), 50_000);
    println!("comparar {compared:?}, revisar el envío {reviewed:?}");
    if !cfg!(debug_assertions) {
        assert!(compared.as_secs() < 5 && reviewed.as_secs() < 5, "{compared:?} {reviewed:?}");
    }
}

/// Los que solo coinciden por clave no se actualizan más que en su precio (decisión 4).
#[test]
fn by_code_only_the_price_can_pass() {
    let mut a = mxn("A");
    let mut b = mxn("B");
    add(&mut a, Resource { description: "Allá".into(), ..material("X", dec!(9)) });
    let id = add(&mut b, material("x", dec!(10)));
    let d = dir();
    let o = as_project(&mut a, &d.path().join("a.neodapus"));
    let there = o.catalog.resources.all()[0].clone();
    let row = compare::pair(b.doc(), &o.source(), b.doc().catalog.resources.get(id).unwrap(), Some(&there), false);
    assert_eq!(row.available().collect::<Vec<_>>(), [Datum::Price]);
    let cmd =
        update(&b, &o, std::slice::from_ref(&row), &choice(std::slice::from_ref(&row), &Datum::ALL), true).unwrap();
    b.execute(cmd).unwrap();
    let x = get(&b, "x");
    assert_eq!((x.description.as_str(), x.code.as_str()), ("Descripción de x", "x"));
    assert_eq!(x.price, Some(price(Some(dec!(9)), None, 10)));
}

/// Bibliotecas editadas al azar: la comparación dice lo mismo que el segundo cálculo, y al
/// aplicar una elección al azar cambia eso y nada más, también después de deshacer.
#[test]
fn random_updates_match_the_second_calculation() {
    let (mut seen, mut applied, mut refused, mut units) = (0, 0, 0, 0);
    for round in 0..90 {
        let mut rng = Rng(31_000 + round);
        let d = dir();
        let mut a = some_project(&mut rng, "Origen");
        fill(&mut rng, &mut a, 14);
        let mut o = as_library(&a, &d.path().join("o.neodapuslib"), "Maestra");
        let mut b = some_project(&mut rng, "Destino");
        fill(&mut rng, &mut b, 6);
        let picks: Vec<Pick> = o.catalog.resources.all().iter().map(|r| Pick::new(0, r.id)).collect();
        if let Some(cmd) = copy(b.doc(), true, &[o.source()], &picks, true, now()) {
            b.execute(cmd).unwrap();
        }
        let path = d.path().join("d.neodapus");
        b.save_as(&SqliteStore, &path).unwrap();
        for step in 0..3 {
            let what = format!("vuelta {round}, paso {step}");
            o = edit(&o, |s| scramble(&mut rng, s));
            if rng.maybe(3) {
                scramble(&mut rng, &mut b);
            }
            b.save(&SqliteStore).unwrap();
            let (source, before) = (Dump::read(&o.path), Dump::read(&path));
            let all = rows(&b, &o);
            let truth = linked(&source, &before);
            assert_eq!(all.len(), truth.len(), "{what}");
            for (row, (x, r)) in all.iter().zip(&truth) {
                let id = |r: &copia_aparte::Row| r["id"].clone().unwrap();
                assert_eq!(row.target.0.to_string(), id(x), "{what}");
                match (&row.found, r) {
                    (Found::Gone, None) => {}
                    (Found::OtherKind(k), Some(r)) => assert_eq!(Some(k.key()), r["kind"].as_deref(), "{what}"),
                    (Found::Differences(_), Some(r)) => {
                        assert_eq!(changed(row), differences(&source, &before, r, x), "{what}: {}", row.code);
                        seen += row.differences().len();
                    }
                    other => panic!("{what}: {other:?}"),
                }
            }
            // Una elección al azar; lo que no se sostiene junto se quita, como en la ventana.
            let src = o.source();
            let mut wanted = Choice::new();
            let mut answers = Answers::new();
            for (row, (x, r)) in all.iter().zip(&truth) {
                assert_eq!(
                    row.lost().is_some(),
                    r.is_some_and(|r| row.source.is_some() && free(row) && asks(r, x)),
                    "{what}: {}",
                    row.code
                );
                let refuses = r.is_some_and(|r| no_price_from(r, x));
                assert!(!(refuses && free(row)), "{what}: {}", row.code);
                units += usize::from(refuses && changed(row).contains("Precio"));
                if row.lost().is_some() {
                    answers.insert(row.target, if rng.maybe(2) { MissingPart::Keep } else { MissingPart::Zero });
                }
                let data: BTreeSet<Datum> = row.available().filter(|_| !rng.maybe(3)).collect();
                if conflicts(b.doc(), &src, row, &data, answers.get(&row.target).copied()).is_empty() {
                    wanted.insert(row.target, data);
                } else {
                    refused += 1;
                }
            }
            let Some(cmd) = answered(&b, &o, &all, &wanted, &answers, true) else { continue };
            b.execute(cmd).unwrap_or_else(|e| panic!("{what}: {e}"));
            applied += 1;
            b.doc().catalog.check().unwrap_or_else(|e| panic!("{what}: {e}"));
            if rng.maybe(2) {
                b.undo().unwrap();
                b.redo().unwrap();
            }
            b.save(&SqliteStore).unwrap();
            let asked: Vec<_> = all
                .iter()
                .filter_map(|row| {
                    let data = wanted.get(&row.target).filter(|d| !d.is_empty())?;
                    let names = data.iter().map(|d| d.label().to_string()).collect();
                    Some(Update {
                        id: row.target.0.to_string(),
                        from: row.source?.0.to_string(),
                        data: names,
                        keep: answers.get(&row.target) == Some(&MissingPart::Keep),
                    })
                })
                .collect();
            verify_update(&source, &before, &Dump::read(&path), &asked, &from_of(&o), &what);
            b = Session::open(&SqliteStore, &path).unwrap();
            assert!(b.notices().is_empty(), "{what}: {:?}", b.notices());
        }
    }
    assert!(seen > 1500 && applied > 150 && refused > 5, "{seen} diferencias, {applied} aplicadas, {refused} no");
    assert!(units > 100, "{units} de otra unidad o sin precio");
}

/// El precio sale en la comparación y se puede pasar.
fn free(row: &Row) -> bool {
    row.available().any(|d| d == Datum::Price)
}

/// La misma pregunta que al copiar (D‑151): conservar la parte que la biblioteca ya no trae o
/// dejarla en cero, y sin respuesta no cambia nada.
#[test]
fn a_part_the_library_lacks_is_asked_for() {
    let d = dir();
    let both = Resource { price: Some(price(Some(dec!(100)), Some(dec!(5)), 10)), ..material("A", dec!(1)) };
    let (o, mut b) = copied(&d, vec![both]);
    let o = edit(&o, |s| set(s, "A", |r| (r.price, r.specs) = (Some(price(Some(dec!(90)), None, 20)), "N".into())));
    let all = rows(&b, &o);
    let lost = all[0].lost().expect("hay que preguntar").clone();
    assert_eq!((lost.part, lost.amount, lost.code.as_str()), (CostPart::Foreign, Money(dec!(5)), "USD"));
    // Si el precio no se marca, no se pregunta.
    assert!(unanswered(&all, &choice(&all, &[Datum::Specs]), &Answers::new()).is_empty());
    let wanted = choice(&all, &[Datum::Price, Datum::Specs]);
    assert_eq!(unanswered(&all, &wanted, &Answers::new()).len(), 1);
    let before = b.doc().clone();
    let e = b.execute(update(&b, &o, &all, &wanted, false).unwrap()).unwrap_err().to_string();
    assert!(e.contains("falta elegir"), "{e}");
    assert_eq!(*b.doc(), before, "ni lo demás que se marcó");
    for (answer, f) in [(MissingPart::Keep, dec!(5)), (MissingPart::Zero, dec!(0))] {
        let answers = Answers::from([(all[0].target, answer)]);
        assert!(unanswered(&all, &wanted, &answers).is_empty());
        b.execute(answered(&b, &o, &all, &wanted, &answers, false).unwrap()).unwrap();
        assert_eq!(get(&b, "A").price, Some(price(Some(dec!(90)), Some(f), 20)));
        assert_eq!(get(&b, "A").specs, "N");
        // Se sigue viendo que aquí hay esa parte y allá no. En cero ya no hay nada que pasar.
        let again = rows(&b, &o);
        assert_eq!(changed(&again[0]), ["Precio".to_string()].into());
        assert_eq!(free(&again[0]), answer == MissingPart::Keep);
        if answer == MissingPart::Zero {
            assert!(block(&again[0], Datum::Price).contains("ya es cero"), "{:?}", again[0]);
        }
        b.undo().unwrap();
        assert_eq!(get(&b, "A").price, Some(price(Some(dec!(100)), Some(dec!(5)), 10)));
    }
}

/// Un cero escrito no es una parte que falta: ni aquí ni allá, tampoco los de M1.1.
#[test]
fn a_written_zero_is_not_a_missing_part() {
    let d = dir();
    let priced = |n, f| Resource { price: Some(price(n, f, 10)), ..res(K::Material, "A", "m") };
    let (n, five, zero) = (Some(dec!(100)), Some(dec!(5)), Some(dec!(0)));
    for (own, there, asks, after) in [
        // La biblioteca dice cero dólares: se toma ese cero, sin preguntar.
        ((n, five), (Some(dec!(90)), zero), false, Some((Some(dec!(90)), zero))),
        // Aquí hay un cero escrito y allá nada: el cero se queda y no hay qué preguntar.
        ((n, zero), (Some(dec!(90)), None), false, Some((Some(dec!(90)), zero))),
        ((n, zero), (n, None), false, None),
        // Aquí no hay parte en dólares y allá es cero: es una diferencia y se puede tomar.
        ((n, None), (n, zero), false, Some((n, zero))),
        // En la otra parte, igual.
        ((zero, five), (None, Some(dec!(4))), false, Some((zero, Some(dec!(4))))),
        ((n, five), (None, Some(dec!(4))), true, None),
    ] {
        let what = format!("{own:?} contra {there:?}");
        std::fs::remove_file(d.path().join("l.neodapuslib")).ok();
        std::fs::remove_file(d.path().join("obra.neodapus")).ok();
        let (o, mut b) = copied(&d, vec![priced(own.0, own.1)]);
        let o = edit(&o, |s| set(s, "A", |r| r.price = Some(price(there.0, there.1, 10))));
        let all = rows(&b, &o);
        assert_eq!(all[0].lost().is_some(), asks, "{what}");
        assert_eq!(changed(&all[0]), ["Precio".to_string()].into(), "{what}: se ve la diferencia");
        if asks {
            continue;
        }
        let cmd = update(&b, &o, &all, &choice(&all, &[Datum::Price]), false);
        assert_eq!(cmd.is_some(), after.is_some(), "{what}");
        if let (Some(c), Some((n, f))) = (cmd, after) {
            b.execute(c).unwrap();
            assert_eq!(get(&b, "A").price, Some(price(n, f, 10)), "{what}");
        }
    }
}

/// Los ceros que trae una obra de M1.1 son precios escritos: no se pierden ni se preguntan.
#[test]
fn zeros_from_m11_are_written_zeros() {
    let d = dir();
    let path = d.path().join("vieja.neodapus");
    std::fs::copy("tests/datos/esquema-4.neodapus", &path).unwrap();
    let old = neodapus_app::sources::Book::read(&neodapus_store::SqliteSourceStore, &path).unwrap();
    let zero = |r: &&Resource| {
        r.kind == K::Auxiliary
            && !r.code.is_empty()
            && r.price.is_some_and(|p| p.national == Some(Money::ZERO) && p.foreign.is_none())
    };
    let r = old.file.doc.catalog.resources.all().iter().find(zero).expect("la de M1.1 trae ceros").clone();
    // De ella a otro archivo: el cero se toma tal cual.
    let mut lib = project("L", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
    let id = add(
        &mut lib,
        Resource { price: Some(price(Some(dec!(8)), None, 1)), family: None, supplier: None, ..r.clone() },
    );
    let own = lib.doc().catalog.resources.get(id).unwrap().clone();
    let row = compare::pair(lib.doc(), &old.source(), &own, Some(&r), false);
    assert!(row.lost().is_none() && row.available().any(|d| d == Datum::Price), "{row:?}");
    // Y al revés: un precio que solo trae dólares no quita el cero nacional ni pregunta por él.
    let mut doc = old.file.doc.clone();
    doc.catalog.currencies = lib.doc().catalog.currencies.clone();
    let there = Resource { price: Some(price(None, Some(dec!(4)), 20)), ..own.clone() };
    let resource = Box::new(there.clone());
    lib.execute(Command::SetResource { resource, at: now(), origin: PriceChange::Captured }).unwrap();
    let there = lib.doc().catalog.resources.get(id).unwrap().clone();
    let name = neodapus_app::transfer::SourceName::Project { name: "Otra".into() };
    let source = neodapus_app::transfer::Source {
        name: &name,
        catalog: &lib.doc().catalog,
        has_currency: true,
        rounding: Default::default(),
        undated: &neodapus_app::sources::ALL_DATED,
        carry: &neodapus_app::carry::NOTHING,
    };
    let row = compare::pair(&doc, &source, &r, Some(&there), false);
    assert!(row.lost().is_none() && row.available().any(|d| d == Datum::Price), "{row:?}");
    let after = neodapus_app::transfer::joined(r.price, there.price.unwrap(), None);
    assert_eq!((after.national, after.foreign), (Some(Money::ZERO), Some(Money(dec!(4)))));
}

/// Cambia datos sueltos de algunos recursos, da de baja otros y elimina uno que otro.
fn scramble(rng: &mut Rng, s: &mut Session) {
    let ids: Vec<ResourceId> = s.doc().catalog.resources.all().iter().map(|r| r.id).collect();
    for id in ids {
        if rng.maybe(2) {
            continue;
        }
        let Some(mut r) = s.doc().catalog.resources.get(id).cloned() else { continue };
        let other = (0..40).map(|_| some_resource(rng, s)).find(|o| o.kind == r.kind);
        let Some(other) = other else { continue };
        for (i, _) in Datum::ALL.iter().enumerate() {
            if !rng.maybe(3) {
                continue;
            }
            match i {
                0 => r.price = other.price,
                1 => r.code = format!("{}-{}", other.code, rng.pick(50)),
                2 => r.user_code = other.user_code.clone(),
                3 => r.description = other.description.clone(),
                4 => (r.unit, r.percent_base) = (other.unit.clone(), other.percent_base),
                5 => r.subkind = other.subkind,
                6 => r.is_compound = other.is_compound,
                7 => r.family = other.family,
                8 => r.date = other.date,
                9 => r.formula_national = other.formula_national.clone(),
                10 => r.formula_foreign = other.formula_foreign.clone(),
                11 => r.indices = other.indices,
                12 => r.data = other.data.clone(),
                13 => r.weight_kg = other.weight_kg,
                14 => r.inegi_index = other.inegi_index.clone(),
                _ => r.specs = other.specs.clone(),
            }
        }
        // Lo que no se admite no entra: aquí no importa.
        let _ = s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured });
        if rng.maybe(12) {
            let _ = s.execute(Command::RemoveResource { id });
        } else if rng.maybe(9) {
            let _ = s.execute(Command::SetResourceStatus { id, status: ResourceStatus::Inactive, at: now() });
        }
    }
}
