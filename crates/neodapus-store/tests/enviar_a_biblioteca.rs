//! Enviar recursos de la obra a una biblioteca (`docs/PLAN_M1.2.6.md`, paso 7; diseño §4.2).
//! Lo que debió quedar en cada archivo se revisa aparte, leyéndolos con SQL.

mod calculo_aparte;
mod copia_aparte;
mod copia_datos;

use std::collections::BTreeSet;
use std::path::Path;

use copia_aparte::{Asked, Dump, Expected, From, Update, expected, verify, verify_update};
use copia_datos::*;
use neodapus_app::Session;
use neodapus_app::command::Command;
use neodapus_app::compare::{Answers, Choice, Datum, Row, conflicts};
use neodapus_app::send::{self, Item, Sent};
use neodapus_app::sources::{ALL_DATED, Book};
use neodapus_app::task::Control;
use neodapus_app::transfer::{MissingPart, Outcome, Pick, Source, SourceName, command as copy};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteSourceStore, SqliteStore};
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

fn library(d: &tempfile::TempDir, items: Vec<Resource>) -> Origin {
    let mut lib = mxn("L");
    items.into_iter().for_each(|r| _ = add(&mut lib, r));
    as_library(&lib, &d.path().join("l.neodapuslib"), "Maestra")
}

fn uid(o: &Origin) -> &str {
    let SourceName::Library { file_uid, .. } = &o.name else { panic!("es una biblioteca") };
    file_uid
}

fn name(s: &Session) -> SourceName {
    SourceName::Project { name: s.doc().info.name.clone() }
}

fn source<'a>(s: &'a Session, name: &'a SourceName) -> Source<'a> {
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

fn all(s: &Session) -> Vec<Pick> {
    s.doc().catalog.resources.all().iter().map(|r| Pick::new(0, r.id)).collect()
}

fn container(o: &Origin) -> neodapus_app::ProjectDocument {
    Session::open_library(&SqliteLibraryStore, &o.path).unwrap().doc().clone()
}

fn there(s: &Sent) -> &Row {
    let Item::There(r) = &s.item else { panic!("ya está en la biblioteca: {s:?}") };
    r
}

/// Envía todo lo que se puede de esos y contesta la biblioteca como quedó.
fn send_all(s: &Session, o: &Origin, picks: &[Pick], data: &[Datum]) -> Result<Origin, String> {
    let (doc, n) = (container(o), name(s));
    let src = source(s, &n);
    let sent = send::review(&doc, uid(o), &src, picks);
    let rows = sent.iter().filter_map(|s| if let Item::There(r) = &s.item { Some(r) } else { None });
    let choice: Choice = rows.map(|r| (r.target, data.iter().copied().collect())).collect();
    let commands = send::commands(&doc, &src, &sent, &choice, &Answers::new(), true, now());
    assert!(!commands.is_empty(), "hay algo que enviar");
    send::write(&SqliteLibraryStore, &o.path, uid(o), commands, &Control::new()).map_err(|e| e.to_string())?;
    Ok(open_library(&o.path))
}

fn asked_for(kind: &str, code: &str) -> Asked {
    Asked { kind: kind.into(), code: code.into(), update: false, supplier: None, keep: false }
}

/// Los que no están entran sin liga y con la nota de su obra; la obra no cambia.
#[test]
fn new_ones_enter_the_library_and_the_project_stays() {
    let d = dir();
    let o = library(&d, vec![material("YA", dec!(1))]);
    let mut s = mxn("Casa");
    add(&mut s, material("N1", dec!(10)));
    add(&mut s, material("N2", dec!(20)));
    let path = d.path().join("casa.neodapus");
    s.save_as(&SqliteStore, &path).unwrap();
    let (before, lib) = (Dump::read(&path), Dump::read(&o.path));
    let o = send_all(&s, &o, &all(&s), &[]).unwrap();
    assert!(!s.is_dirty());
    s.save(&SqliteStore).unwrap();
    let after = Dump::read(&path);
    for t in ["resource", "resource_origin", "price_record"] {
        assert_eq!(before.table(t), after.table(t), "{t} de la obra");
    }
    let new = ["N1", "N2"].map(|c| (asked_for("material", c), Expected::New));
    verify(&before, &lib, &Dump::read(&o.path), &new, &From::Project("Casa".into()), false, "enviar dos");
}

/// La clave repetida se compara y solo puede pasar su precio; nunca se duplica.
#[test]
fn an_existing_code_is_never_duplicated() {
    let d = dir();
    let o = library(&d, vec![Resource { description: "La de allá".into(), ..material("X", dec!(1)) }]);
    let mut s = mxn("Casa");
    add(&mut s, material("x", dec!(9)));
    let n = name(&s);
    let sent = send::review(&container(&o), uid(&o), &source(&s, &n), &all(&s));
    assert_eq!(there(&sent[0]).available().collect::<Vec<_>>(), [Datum::Price]);
    let o = send_all(&s, &o, &all(&s), &Datum::ALL).unwrap();
    let [x] = o.catalog.resources.all() else { panic!("sigue siendo uno") };
    assert_eq!((x.code.as_str(), x.description.as_str()), ("X", "La de allá"));
    assert_eq!(x.price, Some(price(Some(dec!(9)), None, 10)));
    assert_eq!(x.origin, None);
    let last = o.catalog.prices.of(x.id).unwrap().last().unwrap().clone();
    assert_eq!((last.origin.key(), last.note.as_str()), ("captura", "Precio de la obra «Casa»"));
}

/// Uno que vino de esta biblioteca se reconoce por su liga aunque haya cambiado de clave.
#[test]
fn a_linked_one_goes_back_to_its_own() {
    let d = dir();
    let o = library(&d, vec![material("A", dec!(1))]);
    let mut s = mxn("Casa");
    s.execute(copy(s.doc(), true, &[o.source()], &[o.pick("A")], false, now()).unwrap()).unwrap();
    let mut r = s.doc().catalog.resources.all()[0].clone();
    (r.code, r.description, r.price) = ("B".into(), "Corregida".into(), Some(price(Some(dec!(3)), None, 40)));
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    // Y otro de la obra que ahora usa la clave de allá: es el mismo recurso, no se elige dos veces.
    add(&mut s, material("A", dec!(7)));
    let n = name(&s);
    let sent = send::review(&container(&o), uid(&o), &source(&s, &n), &all(&s));
    let data: BTreeSet<Datum> = there(&sent[0]).available().collect();
    assert_eq!(data, [Datum::Price, Datum::Code, Datum::Description].into());
    assert!(matches!(&sent[1].item, Item::Repeated { with, .. } if with == "B"), "{:?}", sent[1]);
    let o = send_all(&s, &o, &all(&s), &Datum::ALL).unwrap();
    let [x] = o.catalog.resources.all() else { panic!("sigue siendo uno") };
    assert_eq!(
        (x.code.as_str(), x.description.as_str(), x.price),
        ("B", "Corregida", Some(price(Some(dec!(3)), None, 40)))
    );
}

/// De una clave repetida heredada entra una sola.
#[test]
fn legacy_repeated_codes_do_not_enter_twice() {
    let d = dir();
    let o = library(&d, vec![]);
    // En esta obra de M1.1 hay tres materiales con la clave 001.
    let path = d.path().join("vieja.neodapus");
    std::fs::copy("tests/datos/esquema-4.neodapus", &path).unwrap();
    let old = Book::read(&SqliteSourceStore, &path).unwrap();
    let c = &old.file.doc.catalog.resources;
    let picks: Vec<Pick> = c.with_code(K::Material, "001").iter().map(|id| Pick::new(0, *id)).collect();
    assert_eq!(picks.len(), 3);
    let mut doc = container(&o);
    // Con las mismas monedas para que solo cuente la clave.
    doc.catalog.currencies = old.file.doc.catalog.currencies.clone();
    let sent = send::review(&doc, uid(&o), &old.source(), &picks);
    let acts = sent.iter().filter(|s| matches!(&s.item, Item::New(r) if r.acts())).count();
    let refused = sent.iter().filter(|s| matches!(&s.item, Item::New(r) if matches!(r.outcome, Outcome::Refused(_))));
    assert_eq!((acts, refused.count()), (1, 2));
}

/// Si la biblioteca cambió después de compararla, no se escribe nada.
#[test]
fn a_library_that_changed_is_not_written() {
    let d = dir();
    let o = library(&d, vec![material("X", dec!(1))]);
    let mut s = mxn("Casa");
    add(&mut s, material("X", dec!(9)));
    add(&mut s, material("NUEVO", dec!(9)));
    let (doc, n) = (container(&o), name(&s));
    let src = source(&s, &n);
    let sent = send::review(&doc, uid(&o), &src, &all(&s));
    let choice: Choice = [(there(&sent[0]).target, [Datum::Price].into())].into();
    let commands = send::commands(&doc, &src, &sent, &choice, &Answers::new(), false, now());
    // Otra sesión la guarda en medio.
    let mut other = Session::open_library(&SqliteLibraryStore, &o.path).unwrap();
    let r = Resource { price: Some(price(Some(dec!(5)), None, 20)), ..other.doc().catalog.resources.all()[0].clone() };
    other.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    other.save_library(&SqliteLibraryStore).unwrap();
    let before = std::fs::read(&o.path).unwrap();
    let e = send::write(&SqliteLibraryStore, &o.path, uid(&o), commands, &Control::new()).unwrap_err().to_string();
    assert!(e.contains("cambió mientras"), "{e}");
    assert_eq!(std::fs::read(&o.path).unwrap(), before, "el archivo queda igual");
}

/// Un archivo que no se puede escribir, que ya no está o que se dañó: se dice y no cambia.
#[test]
fn a_library_that_cannot_be_written_stays_the_same() {
    let d = dir();
    let o = library(&d, vec![material("X", dec!(1))]);
    let mut s = mxn("Casa");
    add(&mut s, material("NUEVO", dec!(9)));
    let (doc, n) = (container(&o), name(&s));
    let src = source(&s, &n);
    let sent = send::review(&doc, uid(&o), &src, &all(&s));
    let go = |p: &Path| {
        send::write(
            &SqliteLibraryStore,
            p,
            uid(&o),
            send::commands(&doc, &src, &sent, &Choice::new(), &Answers::new(), false, now()),
            &Control::new(),
        )
    };
    let whole = std::fs::read(&o.path).unwrap();
    // Otra sesión la tiene tomada para escribir.
    let busy = rusqlite::Connection::open(&o.path).unwrap();
    busy.execute_batch("BEGIN IMMEDIATE").unwrap();
    assert!(go(&o.path).is_err());
    busy.execute_batch("ROLLBACK").unwrap();
    drop(busy);
    assert_eq!(std::fs::read(&o.path).unwrap(), whole);
    assert!(go(&d.path().join("no_existe.neodapuslib")).is_err());
    assert!(!d.path().join("no_existe.neodapuslib").exists());
    let damaged = d.path().join("d.neodapuslib");
    std::fs::write(&damaged, &whole[..whole.len() / 2]).unwrap();
    assert!(go(&damaged).is_err());
    assert_eq!(std::fs::read(&damaged).unwrap(), &whole[..whole.len() / 2]);
}

/// Monedas y fórmulas con importe fijo: las mismas reglas que al copiar.
#[test]
fn currency_rules_hold_when_sending() {
    let d = dir();
    let o = library(&d, vec![]);
    let mut s = project("Casa", "USD", ("MXN", dec!(20)), Some(("EUR", dec!(0.9))));
    add(&mut s, material("PESOS", dec!(100)));
    add(&mut s, Resource { price: Some(price(None, Some(dec!(5)), 10)), ..material("EUROS", dec!(1)) });
    add(&mut s, Resource { formula_national: "max(costo, 60)".into(), ..material("FIJA", dec!(100)) });
    let (doc, n) = (container(&o), name(&s));
    let src = source(&s, &n);
    let sent = send::review(&doc, uid(&o), &src, &all(&s));
    let new = |i: usize| if let Item::New(r) = &sent[i].item { r.clone() } else { panic!("{:?}", sent[i]) };
    assert_eq!(new(0).outcome, Outcome::Copy);
    assert!(matches!(new(1).outcome, Outcome::Refused(_)));
    assert!(new(2).needs_consent());
    let run = |accepted| {
        let c = send::commands(&doc, &src, &sent, &Choice::new(), &Answers::new(), accepted, now());
        send::write(&SqliteLibraryStore, &o.path, uid(&o), c, &Control::new())
    };
    assert!(run(false).unwrap_err().to_string().contains("importe fijo"));
    assert_eq!(open_library(&o.path).catalog.resources.all().len(), 0);
    run(true).unwrap();
    let mut codes: Vec<String> = open_library(&o.path).catalog.resources.all().iter().map(|r| r.code.clone()).collect();
    codes.sort();
    assert_eq!(codes, ["FIJA", "PESOS"]);
}

/// La misma pregunta que al copiar (D‑151), ahora para el importe de la biblioteca.
#[test]
fn a_part_the_project_lacks_is_asked_for() {
    let d = dir();
    for (answer, f) in [(MissingPart::Keep, dec!(5)), (MissingPart::Zero, dec!(0))] {
        let both = Resource { price: Some(price(Some(dec!(100)), Some(dec!(5)), 10)), ..material("X", dec!(1)) };
        std::fs::remove_file(d.path().join("l.neodapuslib")).ok();
        let o = library(&d, vec![both]);
        let mut s = mxn("Casa");
        add(&mut s, Resource { price: Some(price(Some(dec!(90)), None, 20)), ..material("X", dec!(1)) });
        let (doc, n) = (container(&o), name(&s));
        let src = source(&s, &n);
        let sent = send::review(&doc, uid(&o), &src, &all(&s));
        let row = there(&sent[0]);
        assert_eq!(row.lost().unwrap().code, "USD");
        let choice: Choice = [(row.target, [Datum::Price].into())].into();
        let go = |answers: &Answers| {
            send::write(
                &SqliteLibraryStore,
                &o.path,
                uid(&o),
                send::commands(&doc, &src, &sent, &choice, answers, true, now()),
                &Control::new(),
            )
        };
        let before = std::fs::read(&o.path).unwrap();
        assert!(go(&Answers::new()).unwrap_err().to_string().contains("falta elegir"));
        assert_eq!(std::fs::read(&o.path).unwrap(), before, "sin respuesta no se escribe");
        go(&[(row.target, answer)].into()).unwrap();
        let x = open_library(&o.path).catalog.resources.all()[0].clone();
        assert_eq!(x.price, Some(price(Some(dec!(90)), Some(f), 20)));
    }
}

/// Solo se proponen los que no vinieron de una biblioteca y siguen ahí.
#[test]
fn only_own_resources_are_proposed() {
    let d = dir();
    let o = library(&d, vec![material("A", dec!(1))]);
    let mut s = mxn("Casa");
    s.execute(copy(s.doc(), true, &[o.source()], &[o.pick("A")], false, now()).unwrap()).unwrap();
    let copied = s.doc().catalog.resources.all()[0].id;
    let own = add(&mut s, material("B", dec!(2)));
    let ids = [copied, own, ResourceId(999)].into();
    assert_eq!(send::proposable(s.doc(), &ids), [own]);
}

/// Obras y bibliotecas al azar: lo nuevo y lo actualizado quedan como dice el segundo
/// cálculo, y nada más cambia.
#[test]
fn random_sends_match_the_second_calculation() {
    let (mut created, mut updated) = (0, 0);
    for round in 0..120 {
        let mut rng = Rng(52_000 + round);
        let d = dir();
        let what = format!("vuelta {round}");
        let mut lib = some_project(&mut rng, "Origen");
        fill(&mut rng, &mut lib, 8);
        let o = as_library(&lib, &d.path().join("o.neodapuslib"), "Maestra");
        let mut s = some_project(&mut rng, "Obra al azar");
        fill(&mut rng, &mut s, 8);
        let picks: Vec<Pick> = o.catalog.resources.all().iter().map(|r| Pick::new(0, r.id)).collect();
        if let Some(cmd) = copy(s.doc(), true, &[o.source()], &picks, true, now()) {
            s.execute(cmd).unwrap();
        }
        // La obra sigue trabajando sus precios y descripciones.
        for r in s.doc().catalog.resources.all().to_vec() {
            if rng.maybe(2) {
                let other = some_resource(&mut rng, &s);
                let r = Resource {
                    price: if other.kind == r.kind { other.price } else { r.price },
                    description: other.description.clone(),
                    formula_national: other.formula_national.clone(),
                    ..r
                };
                let _ =
                    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured });
            }
        }
        let path = d.path().join("s.neodapus");
        s.save_as(&SqliteStore, &path).unwrap();
        let (src_dump, before) = (Dump::read(&path), Dump::read(&o.path));
        let (doc, n) = (container(&o), name(&s));
        let src = source(&s, &n);
        let mut picks = all(&s);
        picks.retain(|_| !rng.maybe(4));
        let sent = send::review(&doc, uid(&o), &src, &picks);
        assert_eq!(sent.len(), picks.len(), "{what}");
        let mut choice = Choice::new();
        let mut answers = Answers::new();
        let (mut asked, mut new) = (Vec::new(), Vec::new());
        for x in &sent {
            match &x.item {
                Item::There(row) => {
                    let data: BTreeSet<Datum> = row.available().filter(|_| !rng.maybe(3)).collect();
                    let answer = row.lost().map(|_| if rng.maybe(2) { MissingPart::Keep } else { MissingPart::Zero });
                    answers.extend(answer.map(|a| (row.target, a)));
                    if !data.is_empty() && conflicts(&doc, &src, row, &data, answer).is_empty() {
                        let names = data.iter().map(|d| d.label().to_string()).collect();
                        asked.push(Update {
                            id: row.target.0.to_string(),
                            from: x.id.0.to_string(),
                            data: names,
                            keep: answer == Some(MissingPart::Keep),
                        });
                        choice.insert(row.target, data);
                    }
                }
                Item::New(row) => {
                    let a = asked_for(row.kind.key(), &row.code);
                    let truth = expected(&src_dump, &before, &a, is_tied, true);
                    assert_eq!(row.acts(), truth == Expected::New, "{what}: «{}»", row.code);
                    if row.acts() {
                        new.push((a, truth));
                    }
                }
                Item::Repeated { .. } => {}
            }
        }
        let commands = send::commands(&doc, &src, &sent, &choice, &answers, true, now());
        if commands.is_empty() {
            continue;
        }
        // Primero uno y luego el otro, para revisar cada paso por separado.
        let from = From::Project("Obra al azar".into());
        let mut last = before;
        for c in commands {
            let is_update = matches!(c, Command::UpdateResources(_));
            send::write(&SqliteLibraryStore, &o.path, uid(&o), vec![c], &Control::new())
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            let now = Dump::read(&o.path);
            if is_update {
                verify_update(&src_dump, &last, &now, &asked, &from, &what);
                updated += asked.len();
            } else {
                verify(&src_dump, &last, &now, &new, &from, false, &what);
                created += new.len();
            }
            last = now;
        }
    }
    assert!(created > 200 && updated > 100, "{created} nuevos y {updated} actualizados");
}
