//! Cotizaciones y precios aplicados cuando el guardado falla a la mitad y cuando dos
//! sesiones trabajan sobre el mismo archivo (`docs/DISEÑO_M1.2.md` §10, M1.2.5).

use std::path::PathBuf;

use neodapus_app::quotes::{QuoteApply, preview_apply};
use neodapus_app::{Command, Session};
use neodapus_domain::*;

use crate::SqliteStore;
use crate::fault::testing::{Fault, arm, pending};
use crate::testkit::*;
use crate::tests_in_place::check_file;

/// Una obra guardada con un recurso y dos cotizaciones suyas; de la primera ya se aplicó
/// el precio.
struct Work {
    _dir: tempfile::TempDir,
    path: PathBuf,
    s: Session,
    resource: ResourceId,
    applied: u64,
    free: u64,
}

fn quote(supplier: u64, folio: &str) -> Quote {
    Quote {
        id: 0,
        supplier,
        date: day(20),
        valid_until: None,
        folio: folio.into(),
        currency: CostPart::National,
        default_tax_mode: TaxMode::Without,
        default_tax_rate: None,
        voided: false,
        notes: String::new(),
    }
}

fn line(resource: ResourceId, price: &str) -> QuoteLine {
    QuoteLine {
        id: 0,
        quote: 0,
        resource,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: "caja".into(),
        original_price: money(price),
        tax_mode: TaxMode::Without,
        tax_rate: None,
        unit_factor: 100.into(),
        net_price: None,
        comparable_price: None,
    }
}

fn apply(s: &mut Session, quote: u64) {
    let picks: Vec<_> = s.doc().catalog.lines_of(quote).iter().map(|l| (l.id, None)).collect();
    let items: Vec<QuoteApply> =
        preview_apply(s.doc(), &picks, day(22)).iter().map(|r| r.item(true).expect("se puede aplicar")).collect();
    s.execute(Command::ApplyQuotes { items, today: day(22), at: at(5) }).unwrap();
}

fn work() -> Work {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obra.neodapus");
    let mut s = Session::from_document(project(Catalog::default()), None);
    let mut r = Resource::new(neodapus_app::ids::new_uid(), ResourceKind::Material, "CABLE", "Cable", "m");
    r.price = Some(CapturedPrice { national: Some(money("9.10")), foreign: None, date: day(1) });
    let resource = s.execute(Command::AddResource { resource: Box::new(r), at: at(1) }).unwrap().resources[0];
    let supplier = s.execute(Command::AddSupplier(Box::new(Supplier::new("Uno")))).unwrap().supplier.unwrap();
    let mut add = |folio, price| {
        let c = Command::AddQuote { quote: Box::new(quote(supplier, folio)), lines: vec![line(resource, price)] };
        s.execute(c).unwrap().quote.unwrap()
    };
    let (applied, free) = (add("F-1", "1000"), add("F-2", "1200"));
    apply(&mut s, applied);
    s.save_as(&SqliteStore, &path).unwrap();
    Work { _dir: dir, path, s, resource, applied, free }
}

type Step = fn(&mut Session, &Ids);

/// Lo que necesita un paso para saber sobre qué va.
#[derive(Clone, Copy)]
struct Ids {
    resource: ResourceId,
    applied: u64,
    free: u64,
}

const STEPS: [(&str, Step); 6] = [
    ("aplicar", |s, w| apply(s, w.free)),
    ("eliminar", |s, w| drop(s.execute(Command::RemoveQuote { id: w.free }).unwrap())),
    ("anular", |s, w| drop(s.execute(Command::VoidQuote { id: w.applied }).unwrap())),
    ("renglón", |s, w| {
        let id = s.doc().catalog.lines_of(w.free)[0].id;
        let lines = vec![QuoteLine { id, ..line(w.resource, "1300") }];
        s.execute(Command::PutQuoteLines { quote: w.free, lines }).unwrap();
    }),
    ("proveedor", |s, _| drop(s.execute(Command::AddSupplier(Box::new(Supplier::new("Dos")))).unwrap())),
    ("aplicar y deshacer", |s, w| {
        apply(s, w.free);
        s.undo().unwrap();
        s.execute(Command::RemoveQuote { id: w.free }).unwrap();
    }),
];

#[test]
fn a_save_that_fails_halfway_leaves_quotes_and_prices_as_they_were() {
    for (name, change) in STEPS {
        let mut w = work();
        let ids = Ids { resource: w.resource, applied: w.applied, free: w.free };
        change(&mut w.s, &ids);
        let (doc, bytes) = (w.s.doc().clone(), std::fs::read(&w.path).unwrap());
        for step in 1..=6 {
            arm(Fault::Error(step));
            let e = w.s.save(&SqliteStore).unwrap_err().to_string();
            assert!(e.contains("falla provocada") && !pending(), "{name}, paso {step}: {e}");
            assert_eq!(std::fs::read(&w.path).unwrap(), bytes, "{name}, paso {step}: ni un byte");
            assert_eq!((w.s.doc(), w.s.is_dirty()), (&doc, true), "{name}, paso {step}: lo escrito sigue ahí");
        }
        // Sin la falla se guarda, y lo guardado se abre igual.
        w.s.save(&SqliteStore).unwrap();
        check_file(&w.path, &doc);
        let mut again = Session::open(&SqliteStore, &w.path).unwrap();
        assert!(!again.is_dirty() && again.notices().is_empty(), "{name}: {:?}", again.notices());
        assert_eq!(again.doc(), &doc, "{name}");
        // Todo lo de esta sesión todavía se deshace y se guarda.
        while w.s.history().can_undo() {
            w.s.undo().unwrap();
            w.s.save(&SqliteStore).unwrap();
            check_file(&w.path, w.s.doc());
        }
        assert!(again.save(&SqliteStore).is_err() || again.doc() == w.s.doc(), "{name}: la otra sesión no pisa nada");
    }
}

#[test]
fn two_sessions_with_quotes_do_not_lose_each_others_work() {
    let w = work();
    let ids = Ids { resource: w.resource, applied: w.applied, free: w.free };
    let original = std::fs::read(&w.path).unwrap();
    for (theirs, their) in STEPS {
        for (mine, my) in STEPS {
            std::fs::write(&w.path, &original).unwrap();
            let mut a = Session::open(&SqliteStore, &w.path).unwrap();
            let mut b = Session::open(&SqliteStore, &w.path).unwrap();
            their(&mut b, &ids);
            b.save(&SqliteStore).unwrap();
            let bytes = std::fs::read(&w.path).unwrap();
            my(&mut a, &ids);
            let kept = a.doc().clone();
            let e = a.save(&SqliteStore).unwrap_err().to_string();
            assert!(e.contains("otra sesión modificó este archivo"), "{theirs} contra {mine}: {e}");
            assert_eq!(std::fs::read(&w.path).unwrap(), bytes, "{theirs} contra {mine}: el archivo no cambia");
            assert_eq!((a.doc(), a.is_dirty()), (&kept, true), "{theirs} contra {mine}: lo propio sigue");
            // Lo propio se puede guardar en otro archivo.
            let copy = w.path.with_extension("copia.neodapus");
            a.save_as(&SqliteStore, &copy).unwrap();
            check_file(&copy, a.doc());
        }
    }
}
