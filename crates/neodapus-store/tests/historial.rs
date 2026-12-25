//! Historial de precios (`docs/DISEÑO_M1.2.md` RN‑18 a RN‑20, M1.2.5): la nota de un
//! registro se cambia, se deshace y se conserva; lo demás no; y con lo que guarda cada
//! registro se vuelve a llegar a su costo.

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::quotes::{QuoteApply, preview_apply};
use neodapus_app::resources::{CellField, set_cell};
use neodapus_app::{Command, ProjectStore, Session};
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 22).unwrap()
}
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}

struct Work {
    s: Session,
    dir: tempfile::TempDir,
    id: ResourceId,
}

impl Work {
    fn new() -> Self {
        let mut s = Session::new_project(ProjectInfo::default());
        let mut r = Resource::new(neodapus_app::ids::new_uid(), ResourceKind::Material, "CABLE", "Cable", "m");
        r.price = Some(CapturedPrice { national: Some(Money(dec!(9.10))), foreign: None, date: today() });
        let id = s.execute(Command::AddResource { resource: Box::new(r), at: now() }).unwrap().resources[0];
        Self { s, dir: tempfile::tempdir().unwrap(), id }
    }
    fn records(&self) -> &[PriceRecord] {
        self.s.doc().catalog.prices.of(self.id).unwrap().records()
    }
    fn price(&mut self, text: &str) {
        let c = set_cell(&self.s.doc().catalog, self.id, CellField::National, text, now(), today()).unwrap().unwrap();
        self.s.execute(c).unwrap();
    }
    fn note(&mut self, record: usize, note: &str) -> Result<(), String> {
        let c = Command::SetPriceNote { resource: self.id, record, note: note.into() };
        self.s.execute(c).map(drop).map_err(|e| e.to_string())
    }
    fn save(&mut self) {
        let path = self.dir.path().join("obra.neodapus");
        match self.s.path() {
            None => self.s.save_as(&SqliteStore, &path).unwrap(),
            Some(_) => drop(self.s.save(&SqliteStore).unwrap()),
        }
        assert_eq!(SqliteStore.load(&path).unwrap(), *self.s.doc());
    }
}

fn notes(w: &Work) -> Vec<&str> {
    w.records().iter().map(|r| r.note.as_str()).collect()
}

#[test]
fn only_the_note_of_a_record_changes_and_it_is_kept() {
    let mut w = Work::new();
    w.price("10");
    w.price("11");
    w.save();
    let before = w.records().to_vec();
    // Cualquier registro, también el primero, y ya guardado.
    w.note(0, "Precio de lista\ndel proveedor  \n").unwrap();
    w.note(2, "Revisado").unwrap();
    assert_eq!(notes(&w), ["Precio de lista\ndel proveedor", "", "Revisado"]);
    let bare = |r: &[PriceRecord]| -> Vec<PriceRecord> {
        r.iter().map(|r| PriceRecord { note: String::new(), ..r.clone() }).collect()
    };
    assert_eq!(bare(w.records()), bare(&before), "precio, fecha, origen y parámetros quedan igual");
    let price = w.s.doc().catalog.resources.get(w.id).unwrap().price;
    assert_eq!(price.unwrap().national, Some(Money(dec!(11))));
    w.save();
    let again = Session::open(&SqliteStore, w.s.path().unwrap()).unwrap();
    assert_eq!(again.doc(), w.s.doc());
    assert!(!again.is_dirty());
    // Se deshace y se rehace, también después de guardar.
    w.s.undo().unwrap();
    assert_eq!(notes(&w), ["Precio de lista\ndel proveedor", "", ""]);
    w.save();
    w.s.undo().unwrap();
    assert_eq!(notes(&w), ["", "", ""]);
    w.s.redo().unwrap();
    w.s.redo().unwrap();
    assert_eq!(notes(&w), ["Precio de lista\ndel proveedor", "", "Revisado"]);
    w.save();
    // Se puede quitar.
    w.note(2, "").unwrap();
    assert_eq!(notes(&w)[2], "");
}

#[test]
fn a_note_that_does_not_fit_or_a_record_that_does_not_exist_is_refused() {
    let mut w = Work::new();
    let before = w.s.doc().clone();
    assert!(w.note(0, &"x".repeat(100_001)).unwrap_err().contains("100000"));
    assert!(w.note(1, "x").is_err());
    let nobody = Command::SetPriceNote { resource: ResourceId(99), record: 0, note: "x".into() };
    assert!(w.s.execute(nobody).is_err());
    assert_eq!(w.s.doc(), &before);
}

/// Deshacer y rehacer un precio le da otro identificador a su registro: la nota sigue
/// siendo la del mismo precio.
#[test]
fn redoing_a_price_and_then_its_note_never_gets_stuck() {
    for save in [false, true] {
        let mut w = Work::new();
        w.price("10");
        w.note(1, "Precio de mostrador").unwrap();
        w.note(0, "El primero").unwrap();
        if save {
            w.save();
        }
        for _ in 0..3 {
            for _ in 0..3 {
                w.s.undo().unwrap();
            }
            for _ in 0..3 {
                w.s.redo().unwrap();
            }
            let price = w.s.doc().catalog.resources.get(w.id).unwrap().price.unwrap().national;
            assert_eq!(price, Some(Money(dec!(10))));
            assert_eq!(&notes(&w)[..2], ["El primero", "Precio de mostrador"], "guardado: {save}");
        }
        w.save();
    }
}

/// F‑09 y A‑02: dos precios que difieren en el último decimal son dos registros
/// distintos, y con los datos de cada registro se llega a su costo final.
#[test]
fn every_record_keeps_what_is_needed_to_reach_its_cost() {
    let mut w = Work::new();
    let currencies = |factor: Decimal, w: &Work| CurrencySet {
        foreign: Some(Currency::described("USD", factor)),
        ..w.s.doc().catalog.currencies.clone()
    };
    let formula = |text: &str| Command::SetCostFormula {
        kind: ResourceKind::Material,
        part: CostPart::National,
        expression: text.into(),
    };
    w.price("99.123456789012");
    w.price("99.123456789013");
    let last: Vec<_> = w.records().iter().filter_map(|r| r.captured()?.national).map(|m| m.0).collect();
    assert_eq!(last[1..], [dec!(99.123456789012), dec!(99.123456789013)]);
    w.s.execute(formula("costo * 1.03")).unwrap();
    w.price("50");
    let set = currencies(dec!(0.05), &w);
    w.s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: false }).unwrap();
    let cell = set_cell(&w.s.doc().catalog, w.id, CellField::Foreign, "2.5", now(), today()).unwrap().unwrap();
    w.s.execute(cell).unwrap();
    let set = currencies(dec!(0.0625), &w);
    w.s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: false }).unwrap();
    w.s.execute(formula("costo * 1.10")).unwrap();
    // Un precio aplicado de una cotización también.
    let supplier = w.s.execute(Command::AddSupplier(Box::new(Supplier::new("Uno")))).unwrap().supplier.unwrap();
    let quote = Quote {
        id: 0,
        supplier,
        date: today(),
        valid_until: None,
        folio: "F".into(),
        currency: CostPart::National,
        default_tax_mode: TaxMode::Included,
        default_tax_rate: Some(dec!(16)),
        voided: false,
        notes: String::new(),
    };
    let line = QuoteLine {
        id: 0,
        quote: 0,
        resource: w.id,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: "caja".into(),
        original_price: Money(dec!(1000)),
        tax_mode: TaxMode::Included,
        tax_rate: Some(dec!(16)),
        unit_factor: dec!(30),
        net_price: None,
        comparable_price: None,
    };
    let q = w.s.execute(Command::AddQuote { quote: Box::new(quote), lines: vec![line] }).unwrap().quote.unwrap();
    let l = w.s.doc().catalog.lines_of(q)[0].id;
    let rows = preview_apply(w.s.doc(), &[(l, Some(neodapus_app::quotes::OtherPart::Keep))], today());
    let items: Vec<QuoteApply> = rows.iter().map(|r| r.item(true).unwrap()).collect();
    w.s.execute(Command::ApplyQuotes { items, today: today(), at: now() }).unwrap();
    w.save();
    assert_eq!(w.records().len(), 6);
    let mut formulas = std::collections::BTreeSet::new();
    for (i, r) in w.records().iter().enumerate() {
        let p = r.price.as_ref().unwrap();
        let t = neodapus_calc::cost_steps(&r.snapshot, &p.captured).unwrap();
        assert_eq!((t.result.base, &t.result.final_cost), (p.base_cost, &p.final_cost), "registro {i}");
        formulas.insert(r.snapshot.formula_national.clone());
    }
    assert_eq!(formulas.len(), 3, "cada registro conserva la fórmula de su momento");
    // Escrito a mano: 50 × 1.03, y 50 × 1.03 + 2.5 ÷ 0.05.
    let last = |i: usize| w.records()[i].price.as_ref().unwrap().final_cost.clone().unwrap().0;
    assert_eq!((last(3), last(4)), (dec!(51.5), dec!(101.5)));
}
