//! Proveedores, cotizaciones y aplicar un precio (RN‑34 a RN‑42): los casos que intentan
//! romperlo. Cada uno dice qué debe pasar; ninguno se conforma con que «funcione».

mod calculo_aparte;

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::command::Command;
use neodapus_app::quotes::*;
use neodapus_app::resources::{CellField, set_cell};
use neodapus_app::suppliers::{SupplierForm, SupplierRemoval, removal};
use neodapus_app::{ProjectStore, Session};
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

const NAT: CostPart = CostPart::National;
const EXT: CostPart = CostPart::Foreign;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}
fn today() -> NaiveDate {
    day(2026, 12, 25)
}
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_200_000, 0).unwrap()
}

/// Obra en pesos con dólares a 20, y una carpeta donde guardarla.
struct Work {
    s: Session,
    dir: tempfile::TempDir,
}

impl Work {
    fn new() -> Self {
        let mut s = Session::new_project(ProjectInfo { name: "Prueba".into(), ..ProjectInfo::default() });
        let set =
            CurrencySet { foreign: Some(Currency::described("USD", dec!(0.05))), ..s.doc().catalog.currencies.clone() };
        s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: false }).unwrap();
        Self { s, dir: tempfile::tempdir().unwrap() }
    }
    fn c(&self) -> &Catalog {
        &self.s.doc().catalog
    }
    fn run(&mut self, c: Command) -> Result<neodapus_app::Effect, String> {
        self.s.execute(c).map_err(|e| e.to_string())
    }
    fn resource(&mut self, code: &str, unit: &str, price: Option<(Option<Decimal>, Option<Decimal>)>) -> ResourceId {
        let mut r = Resource::new(neodapus_app::ids::new_uid(), ResourceKind::Material, code, "Cable", unit);
        let (n, f) = price.unwrap_or((Some(dec!(0)), None));
        r.price = Some(CapturedPrice { national: n.map(Money), foreign: f.map(Money), date: day(2026, 1, 1) });
        self.run(Command::AddResource { resource: Box::new(r), at: now() }).unwrap().resources[0]
    }
    fn supplier(&mut self, name: &str) -> u64 {
        self.run(Command::AddSupplier(Box::new(Supplier::new(name)))).unwrap().supplier.unwrap()
    }
    fn quote(&mut self, supplier: u64, date: NaiveDate, currency: CostPart) -> u64 {
        let q = quote(supplier, date, currency);
        self.run(Command::AddQuote { quote: Box::new(q), lines: vec![] }).unwrap().quote.unwrap()
    }
    fn line(&mut self, quote: u64, l: QuoteLine) -> u64 {
        self.run(Command::PutQuoteLines { quote, lines: vec![l] }).unwrap();
        self.c().lines_of(quote).last().unwrap().id
    }
    /// Lo que hace «Aplicar» después de ver la vista previa y aceptarla.
    fn apply(&mut self, picks: &[(u64, Option<OtherPart>)]) -> Result<neodapus_app::Effect, String> {
        let rows = preview_apply(self.s.doc(), picks, today());
        if let Some(why) = rows.iter().find_map(|r| r.problem.clone()) {
            return Err(why);
        }
        let items: Option<Vec<QuoteApply>> = rows.iter().map(|r| r.item(true)).collect();
        self.run(Command::ApplyQuotes { items: items.ok_or("falta contestar")?, today: today(), at: now() })
    }
    fn price(&self, id: ResourceId) -> (Option<Decimal>, Option<Decimal>, NaiveDate) {
        let p = self.c().resources.get(id).unwrap().price.unwrap();
        (p.national.map(|m| m.0), p.foreign.map(|m| m.0), p.date)
    }
    fn last(&self, id: ResourceId) -> &PriceRecord {
        self.c().prices.of(id).unwrap().last().unwrap()
    }
    fn records(&self, id: ResourceId) -> usize {
        self.c().prices.of(id).map_or(0, |h| h.records().len())
    }
    fn save(&mut self) {
        let path = self.dir.path().join("obra.neodapus");
        if self.s.path().is_none() {
            self.s.save_as(&SqliteStore, &path).unwrap();
        } else {
            self.s.save(&SqliteStore).unwrap();
        }
        assert_eq!(SqliteStore.load(&path).unwrap(), *self.s.doc(), "el archivo dice lo mismo que la pantalla");
    }
    fn undo(&mut self) -> neodapus_app::Effect {
        self.s.undo().unwrap().1
    }
    fn redo(&mut self) -> neodapus_app::Effect {
        self.s.redo().unwrap().1
    }
}

/// El catálogo es el mismo, salvo los contadores: un identificador usado no se repite.
fn same(a: &Catalog, b: &Catalog, what: &str) {
    assert_eq!(a.resources, b.resources, "{what}");
    assert!(a.prices.all().eq(b.prices.all()), "{what}: el historial");
    assert_eq!((&a.quotes, &a.quote_lines, &a.suppliers), (&b.quotes, &b.quote_lines, &b.suppliers), "{what}");
    assert_eq!((&a.currencies, &a.formulas), (&b.currencies, &b.formulas), "{what}");
}

fn quote(supplier: u64, date: NaiveDate, currency: CostPart) -> Quote {
    Quote {
        id: 0,
        supplier,
        date,
        valid_until: None,
        folio: "F-1".into(),
        currency,
        default_tax_mode: TaxMode::Without,
        default_tax_rate: None,
        voided: false,
        notes: String::new(),
    }
}

/// `rate`: `Some` = el precio incluye IVA con esa tasa.
fn line(resource: ResourceId, price: Decimal, unit: &str, factor: Decimal, rate: Option<Decimal>) -> QuoteLine {
    QuoteLine {
        id: 0,
        quote: 0,
        resource,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: unit.into(),
        original_price: Money(price),
        tax_mode: if rate.is_some() { TaxMode::Included } else { TaxMode::Without },
        tax_rate: rate,
        unit_factor: factor,
        // Lo que venga aquí no se usa: lo calcula el comando.
        net_price: Some(Money(dec!(1))),
        comparable_price: Some(Money(dec!(1))),
    }
}

// ---------------------------------------------------------------- cálculo y comparación

/// Aceptación del diseño: 3 proveedores y 10 recursos con unidades distintas, sin IVA y
/// con IVA al 16 % y al 8 %. Los precios esperados están escritos a mano.
#[test]
fn three_suppliers_and_ten_resources_to_the_cent() {
    let mut w = Work::new();
    let units = ["m", "kg", "pza", "m3", "l", "m2", "ton", "saco", "m", "pza"];
    let ids: Vec<ResourceId> = units.iter().enumerate().map(|(i, u)| w.resource(&format!("R{i}"), u, None)).collect();
    let [a, b, c] = ["Aceros A", "Bodega B", "Casa C"].map(|n| w.supplier(n));
    let q = [a, b, c].map(|s| w.quote(s, day(2026, 12, 1), NAT));
    let (t16, t8) = (Some(dec!(16)), Some(dec!(8)));
    // recurso: [(precio, unidad, equivalencia, IVA, comparable esperado); 3], menor
    type Offered<'a> = (Decimal, &'a str, Decimal, Option<Decimal>, Decimal);
    let table: [([Offered; 3], usize); 10] = [
        (
            [
                (dec!(1160), "caja", dec!(100), t16, dec!(10.00)),
                (dec!(9.80), "m", dec!(1), None, dec!(9.80)),
                (dec!(513), "rollo", dec!(50), t8, dec!(9.50)),
            ],
            2,
        ),
        (
            [
                (dec!(580), "bulto", dec!(25), t16, dec!(20.00)),
                (dec!(21.50), "kg", dec!(1), None, dec!(21.50)),
                (dec!(1080), "tambo", dec!(50), t8, dec!(20.00)),
            ],
            9,
        ),
        (
            [
                (dec!(116), "pza", dec!(1), t16, dec!(100.00)),
                (dec!(1150), "docena", dec!(12), None, dec!(95.833333333333)),
                (dec!(108), "pza", dec!(1), t8, dec!(100.00)),
            ],
            1,
        ),
        (
            [
                (dec!(2784), "camión", dec!(6), t16, dec!(400.00)),
                (dec!(410), "m3", dec!(1), None, dec!(410.00)),
                (dec!(3024), "viaje", dec!(7), t8, dec!(400.00)),
            ],
            9,
        ),
        (
            [
                (dec!(464), "cubeta", dec!(19), t16, dec!(21.052631578947)),
                (dec!(20.90), "l", dec!(1), None, dec!(20.90)),
                (dec!(4320), "tambo", dec!(200), t8, dec!(20.00)),
            ],
            2,
        ),
        (
            [
                (dec!(348), "caja", dec!(1.44), t16, dec!(208.333333333333)),
                (dec!(300), "caja", dec!(1.5), None, dec!(200.00)),
                (dec!(226.80), "m2", dec!(1), t8, dec!(210.00)),
            ],
            1,
        ),
        (
            [
                (dec!(23200), "ton", dec!(1), t16, dec!(20000.00)),
                (dec!(19.75), "kg", dec!(0.001), None, dec!(19750.00)),
                (dec!(21060), "ton", dec!(1), t8, dec!(19500.00)),
            ],
            2,
        ),
        (
            [
                (dec!(255.20), "saco", dec!(1), t16, dec!(220.00)),
                (dec!(215), "saco", dec!(1), None, dec!(215.00)),
                (dec!(9331.20), "tarima", dec!(40), t8, dec!(216.00)),
            ],
            1,
        ),
        (
            [
                (dec!(17.40), "m", dec!(1), t16, dec!(15.00)),
                (dec!(91.20), "tramo", dec!(6), None, dec!(15.20)),
                (dec!(100), "tramo", dec!(6), t8, dec!(15.432098765432)),
            ],
            0,
        ),
        (
            [
                (dec!(0.58), "pza", dec!(1), t16, dec!(0.50)),
                (dec!(48), "ciento", dec!(100), None, dec!(0.48)),
                (dec!(518.40), "millar", dec!(1000), t8, dec!(0.48)),
            ],
            9,
        ),
    ];
    let mut lines = [Vec::new(), Vec::new(), Vec::new()];
    for (row, (offers, _)) in table.iter().enumerate() {
        for (s, (price, unit, factor, rate, _)) in offers.iter().enumerate() {
            lines[s].push(line(ids[row], *price, unit, *factor, *rate));
        }
    }
    for (q, lines) in q.iter().zip(lines) {
        w.run(Command::PutQuoteLines { quote: *q, lines }).unwrap();
    }
    let cmp = compare(w.s.doc(), &ids, today());
    assert_eq!(cmp.suppliers, [a, b, c]);
    for (i, (row, (offers, best))) in cmp.rows.iter().zip(&table).enumerate() {
        assert_eq!((row.resource, row.offers.len(), row.mixed), (ids[i], 3, false));
        for (s, (.., expected)) in [a, b, c].iter().zip(offers) {
            let o = row.offers.iter().find(|o| o.supplier == *s).unwrap();
            assert_eq!(o.state, LineState::Ready(Money(*expected)), "renglón {i}");
        }
        let lowest: Vec<u64> =
            row.lowest.iter().map(|l| row.offers.iter().find(|o| o.line == *l).unwrap().supplier).collect();
        // 9 = empate: ninguno se elige solo.
        match (i, best) {
            (1 | 3, 9) => assert_eq!(lowest.len(), 2, "empate de A y C en {i}"),
            (_, 9) => assert_eq!(lowest.len(), 2, "empate de B y C en {i}"),
            (_, s) => assert_eq!(lowest, [[a, b, c][*s]], "el menor de {i}"),
        }
    }
    w.save();
}

/// RN‑38: incluye IVA y no dice la tasa. No se compara, no se aplica y nadie le pone una.
#[test]
fn a_line_without_its_rate_is_never_used() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", Some((Some(dec!(50)), None)));
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l = w.line(q, QuoteLine { tax_mode: TaxMode::Included, ..line(r, dec!(1), "m", dec!(1), None) });
    let stored = w.c().quote_lines.get(l).unwrap();
    assert_eq!((stored.tax_rate, stored.net_price, stored.comparable_price), (None, None, None));
    let cmp = compare(w.s.doc(), &[r], today());
    assert_eq!((cmp.rows[0].offers[0].state, cmp.rows[0].lowest.len()), (LineState::Incomplete, 0));
    assert!(cmp.rows[0].offers[0].why_not().unwrap().contains("falta la tasa"));
    let e = w.apply(&[(l, None)]).unwrap_err();
    assert!(e.contains("falta la tasa"), "{e}");
    assert!(w.s.issues().iter().any(|i| i.message.contains("1 renglón(es) incompletos")));
    // Ni saltándose la vista previa.
    let item = QuoteApply {
        line: l,
        other: None,
        before: w.c().resources.get(r).unwrap().price,
        after: CapturedPrice { national: Some(Money(dec!(1))), foreign: None, date: day(2026, 12, 1) },
        accepted: true,
        seen: String::new(),
    };
    assert!(w.run(Command::ApplyQuotes { items: vec![item], today: today(), at: now() }).is_err());
    assert_eq!(w.price(r).0, Some(dec!(50)));
}

/// Vencidas, futuras, anuladas, en cero y las que el mismo proveedor ya sustituyó no son
/// «el más bajo», aunque su número sea menor.
#[test]
fn only_live_offers_can_be_the_lowest() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", Some((Some(dec!(50)), None)));
    let s: Vec<u64> = ["Vence", "Futura", "Cero", "Anulada", "Vieja", "Buena"].iter().map(|n| w.supplier(n)).collect();
    let put = |w: &mut Work, q: Quote, price| {
        let id = w.run(Command::AddQuote { quote: Box::new(q), lines: vec![] }).unwrap().quote.unwrap();
        (id, w.line(id, line(r, price, "m", dec!(1), None)))
    };
    let d = day(2026, 12, 1);
    put(&mut w, Quote { valid_until: Some(day(2026, 12, 24)), ..quote(s[0], d, NAT) }, dec!(1));
    put(&mut w, quote(s[1], day(2026, 12, 26), NAT), dec!(2));
    put(&mut w, quote(s[2], d, NAT), dec!(0));
    let (voided, _) = put(&mut w, quote(s[3], d, NAT), dec!(3));
    w.run(Command::VoidQuote { id: voided }).unwrap();
    put(&mut w, quote(s[4], day(2026, 11, 1), NAT), dec!(4));
    put(&mut w, quote(s[4], day(2026, 11, 2), NAT), dec!(60));
    let (_, good) = put(&mut w, Quote { valid_until: Some(today()), ..quote(s[5], d, NAT) }, dec!(40));
    let cmp = compare(w.s.doc(), &[r], today());
    let row = &cmp.rows[0];
    assert_eq!(row.lowest, [good], "la vigencia incluye su último día");
    assert_eq!(row.offers[0].line, good);
    let mut why: Vec<&str> = row.offers.iter().filter_map(Offer::why_not).collect();
    why.sort_unstable();
    assert_eq!(
        why,
        ["hay una más reciente del mismo proveedor", "precio en cero", "su fecha todavía no llega", "vencida"]
    );
    assert_eq!(row.change(&row.offers[0]), Some(dec!(-20)));
    assert!(!cmp.suppliers.contains(&s[3]), "una anulada no sale");
}

/// RN‑39: en monedas distintas se compara en la de la obra, con el tipo de cambio de hoy.
#[test]
fn offers_in_two_currencies_are_compared_in_the_project_one() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", Some((Some(dec!(50)), None)));
    let (a, b) = (w.supplier("Pesos"), w.supplier("Dólares"));
    let (qa, qb) = (w.quote(a, day(2026, 12, 1), NAT), w.quote(b, day(2026, 12, 1), EXT));
    let la = w.line(qa, line(r, dec!(39), "m", dec!(1), None));
    let lb = w.line(qb, line(r, dec!(2), "m", dec!(1), None));
    // 2 USD × 20 = 40 pesos.
    let cmp = compare(w.s.doc(), &[r], today());
    assert!(cmp.rows[0].mixed);
    assert_eq!(cmp.rows[0].lowest, [la]);
    // Con el dólar a 10, 20 pesos: gana la otra, y nada se guardó ni cambió.
    let mut set = w.c().currencies.clone();
    set.foreign.as_mut().unwrap().factor = dec!(0.1);
    w.run(Command::SetCurrencies { set: Box::new(set), keep_amounts: false }).unwrap();
    assert_eq!(compare(w.s.doc(), &[r], today()).rows[0].lowest, [lb]);
    assert_eq!(w.price(r).0, Some(dec!(50)));
}

// ---------------------------------------------------------------- aplicar

/// Un renglón aplicado deja el precio, su fecha, su origen, su nota y sus parámetros.
#[test]
fn applying_leaves_a_record_that_explains_the_price() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", Some((Some(dec!(12)), None)));
    let twin = w.resource("C2", "m", Some((Some(dec!(12)), None)));
    let s = w.supplier("Eléctrica");
    let q = w.quote(s, day(2026, 12, 20), NAT);
    let l = w.line(q, line(r, dec!(1160), "caja", dec!(100), Some(dec!(16))));
    let formula = Command::SetCostFormula { kind: ResourceKind::Material, part: NAT, expression: "costo * 1.1".into() };
    w.run(formula).unwrap();
    let before = w.s.doc().clone();
    let effect = w.apply(&[(l, None)]).unwrap();
    assert_eq!(effect.resources, [r]);
    assert_eq!(w.price(r), (Some(dec!(10)), None, day(2026, 12, 20)));
    let x = w.last(r);
    assert_eq!(
        (x.origin, x.quote_line, x.previous.unwrap().national),
        (PriceChange::Quote, Some(l), Some(Money(dec!(12))))
    );
    let p = x.price.as_ref().unwrap();
    assert_eq!((p.base_cost.0, p.final_cost.clone().unwrap().0), (dec!(10), dec!(11)));
    assert_eq!((x.snapshot.formula_national.as_str(), x.snapshot.factor_national), ("costo * 1.1", dec!(1)));
    for part in ["sin IVA", "Eléctrica", "20/12/2026", "F-1", "$1,160.00 MXN por caja", "16 %", "1 caja trae 100 m"] {
        assert!(x.note.contains(part), "«{part}» en la nota: {}", x.note);
    }
    // Lo demás no se movió: ni el gemelo con la misma descripción ni las cotizaciones.
    assert_eq!(w.price(twin).0, Some(dec!(12)));
    assert_eq!((&w.c().quotes, &w.c().quote_lines), (&before.catalog.quotes, &before.catalog.quote_lines));
    w.undo();
    same(w.c(), &before.catalog, "sin guardar, deshacer lo quita");
}

/// El precio llega al recurso del renglón por su identidad, aunque se cambie su clave,
/// se ordene la lista o haya otro con la misma descripción.
#[test]
fn the_price_reaches_the_resource_of_the_line() {
    let mut w = Work::new();
    let ids: Vec<ResourceId> = (0..5).map(|i| w.resource(&format!("K{i}"), "m", None)).collect();
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l = w.line(q, line(ids[2], dec!(7), "m", dec!(1), None));
    for (id, code) in [(ids[2], "Z"), (ids[3], "K2"), (ids[0], "A0")] {
        let c = set_cell(w.c(), id, CellField::Code, code, now(), today()).unwrap().unwrap();
        w.run(c).unwrap();
    }
    w.apply(&[(l, None)]).unwrap();
    let priced: Vec<_> = ids.iter().filter(|i| w.price(**i).0 == Some(dec!(7))).collect();
    assert_eq!(priced, [&ids[2]]);
}

/// Decisión 1: si el recurso ya tiene costo en la otra moneda, se pregunta; quitarla la
/// deja vacía, no en cero.
#[test]
fn the_other_part_of_the_cost_is_asked_and_removed_empty() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", Some((Some(dec!(100)), None)));
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), EXT);
    let l = w.line(q, line(r, dec!(5), "m", dec!(1), None));
    let formula = Command::SetCostFormula { kind: ResourceKind::Material, part: NAT, expression: "costo + 5".into() };
    w.run(formula).unwrap();
    let row = preview_apply(w.s.doc(), &[(l, None)], today()).remove(0);
    assert!(row.asks() && row.after.is_none() && row.item(true).is_none(), "sin respuesta marcada no hay qué aplicar");
    assert_eq!(row.other, Some(Money(dec!(100))));
    // Ni saltándose la pantalla.
    let after =
        CapturedPrice { national: Some(Money(dec!(100))), foreign: Some(Money(dec!(5))), date: day(2026, 12, 1) };
    let item = QuoteApply { line: l, other: None, before: row.before, after, accepted: true, seen: row.seen() };
    let e = w.run(Command::ApplyQuotes { items: vec![item], today: today(), at: now() }).unwrap_err();
    assert!(e.contains("diga si se queda o se quita"), "{e}");
    // Se queda: 100 + 5 (fórmula) + 5 × 20 = 205.
    w.apply(&[(l, Some(OtherPart::Keep))]).unwrap();
    assert_eq!(w.price(r), (Some(dec!(100)), Some(dec!(5)), day(2026, 12, 1)));
    assert_eq!(w.s.costs().get(r).unwrap().final_cost, Ok(Money(dec!(205))));
    w.undo();
    // Se quita: vacía. La fórmula «costo + 5» de la parte nacional no agrega nada: 100.
    w.apply(&[(l, Some(OtherPart::Clear))]).unwrap();
    assert_eq!(w.price(r), (None, Some(dec!(5)), day(2026, 12, 1)));
    assert_eq!(w.s.costs().get(r).unwrap().final_cost, Ok(Money(dec!(100))));
    // Un cero capturado también es costo de la otra parte: se pregunta igual.
    let z = w.resource("C2", "m", Some((Some(dec!(0)), None)));
    let lz = w.line(q, line(z, dec!(1), "m", dec!(1), None));
    assert!(preview_apply(w.s.doc(), &[(lz, None)], today())[0].asks());
}

/// Con la vista previa abierta cambió algo: no se aplica lo que ya no es.
#[test]
fn a_preview_that_is_no_longer_true_applies_nothing() {
    type Change = Box<dyn Fn(&mut Work, ResourceId, u64, u64)>;
    let changes: Vec<(&str, Change)> = vec![
        (
            "precio del recurso",
            Box::new(|w, r, _, _| {
                let c = set_cell(w.c(), r, CellField::National, "77", now(), today()).unwrap().unwrap();
                w.run(c).unwrap();
            }),
        ),
        (
            "precio del renglón",
            Box::new(|w, _, q, l| {
                let l = QuoteLine { original_price: Money(dec!(1161)), ..w.c().quote_lines.get(l).unwrap().clone() };
                w.run(Command::PutQuoteLines { quote: q, lines: vec![l] }).unwrap();
            }),
        ),
        (
            "fecha de la cotización",
            Box::new(|w, _, q, _| {
                let q = Quote { date: day(2026, 12, 2), ..w.c().quotes.get(q).unwrap().clone() };
                w.run(Command::SetQuote { quote: Box::new(q), keep_amounts: false }).unwrap();
            }),
        ),
        (
            "renglón quitado",
            Box::new(|w, _, q, l| {
                w.run(Command::RemoveQuoteLines { quote: q, ids: vec![l] }).unwrap();
            }),
        ),
        (
            "anulada",
            Box::new(|w, _, q, _| {
                w.run(Command::VoidQuote { id: q }).unwrap();
            }),
        ),
        (
            "otra moneda",
            Box::new(|w, _, q, _| {
                let q = Quote { currency: EXT, ..w.c().quotes.get(q).unwrap().clone() };
                w.run(Command::SetQuote { quote: Box::new(q), keep_amounts: true }).unwrap();
            }),
        ),
    ];
    for (what, change) in changes {
        let mut w = Work::new();
        let r = w.resource("C1", "m", Some((Some(dec!(12)), None)));
        let s = w.supplier("Uno");
        let q = w.quote(s, day(2026, 12, 1), NAT);
        let l = w.line(q, line(r, dec!(1160), "caja", dec!(100), Some(dec!(16))));
        let seen = preview_apply(w.s.doc(), &[(l, None)], today())[0].item(true).unwrap();
        change(&mut w, r, q, l);
        let before = w.s.doc().clone();
        assert!(w.run(Command::ApplyQuotes { items: vec![seen], today: today(), at: now() }).is_err(), "{what}");
        assert_eq!(w.s.doc(), &before, "{what}: no cambia nada");
    }
}

/// Lo que se puede aplicar pero conviene ver antes no pasa sin aceptarlo.
#[test]
fn doubtful_prices_need_to_be_accepted() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", Some((Some(dec!(10)), None)));
    let s = w.supplier("Uno");
    let mut try_one = |q: Quote, price: Decimal, factor: Decimal, word: &str| {
        let q = w.run(Command::AddQuote { quote: Box::new(q), lines: vec![] }).unwrap().quote.unwrap();
        let unit = if factor == dec!(1) { "m" } else { "caja" };
        let l = w.line(q, line(r, price, unit, factor, None));
        let row = preview_apply(w.s.doc(), &[(l, None)], today()).remove(0);
        assert!(row.warnings.iter().any(|x| x.contains(word)), "{word}: {:?}", row.warnings);
        let e = w.run(Command::ApplyQuotes { items: vec![row.item(false).unwrap()], today: today(), at: now() });
        assert!(e.unwrap_err().contains("hace falta aceptarlo"), "{word}");
        assert_eq!(w.price(r).0, Some(dec!(10)));
        w.run(Command::ApplyQuotes { items: vec![row.item(true).unwrap()], today: today(), at: now() }).unwrap();
        w.undo();
    };
    let d = day(2026, 12, 1);
    try_one(Quote { valid_until: Some(day(2026, 12, 2)), ..quote(s, d, NAT) }, dec!(9), dec!(1), "venció");
    try_one(quote(s, day(2027, 1, 1), NAT), dec!(9), dec!(1), "todavía no llega");
    try_one(quote(s, day(2025, 1, 1), NAT), dec!(9), dec!(1), "más vieja");
    try_one(quote(s, d, NAT), dec!(0), dec!(1), "cero");
    // La equivalencia al revés: 1 caja trae 0.01 m en lugar de 100.
    try_one(quote(s, d, NAT), dec!(1000), dec!(0.01), "10000 veces más alto");
    try_one(quote(s, d, NAT), dec!(1000), dec!(1000), "10 veces más bajo");
}

/// Varios a la vez: un solo deshacer, y dos precios para el mismo recurso no pasan.
#[test]
fn several_prices_are_one_step_and_a_resource_takes_only_one() {
    let mut w = Work::new();
    let (r1, r2) = (w.resource("C1", "m", None), w.resource("C2", "m", None));
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l1 = w.line(q, line(r1, dec!(5), "m", dec!(1), None));
    let l2 = w.line(q, line(r2, dec!(6), "m", dec!(1), None));
    let l1b = w.line(q, line(r1, dec!(400), "caja", dec!(100), None));
    let before = w.s.doc().clone();
    assert!(w.apply(&[(l1, None), (l2, None), (l1b, None)]).unwrap_err().contains("elija uno"));
    assert_eq!(w.s.doc(), &before);
    let e = w.run(Command::ApplyQuotes { items: vec![], today: today(), at: now() }).unwrap_err();
    assert!(e.contains("no hay precios"));
    w.apply(&[(l1, None), (l2, None)]).unwrap();
    assert_eq!((w.price(r1).0, w.price(r2).0), (Some(dec!(5)), Some(dec!(6))));
    w.undo();
    same(w.c(), &before.catalog, "un solo deshacer");
    // El mismo precio con la misma fecha no agrega nada, y se dice.
    w.redo();
    let n = w.records(r1);
    let effect = w.apply(&[(l1, None)]).unwrap();
    assert!(effect.notices[0].contains("ya tenía ese precio") && effect.resources.is_empty());
    assert_eq!(w.records(r1), n);
}

// ---------------------------------------------------------------- candados

/// Decisión 2a: lo aplicado no cambia, ni desde la pantalla ni desde otra parte del
/// programa, ni al guardar.
#[test]
fn an_applied_line_and_its_quote_do_not_change() {
    let mut w = Work::new();
    let (r, other) = (w.resource("C1", "m", None), w.resource("C2", "m", None));
    let (s, s2) = (w.supplier("Uno"), w.supplier("Dos"));
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l = w.line(q, line(r, dec!(1160), "caja", dec!(100), Some(dec!(16))));
    let free = w.line(q, line(other, dec!(3), "m", dec!(1), None));
    w.apply(&[(l, None)]).unwrap();
    let old = w.c().quote_lines.get(l).unwrap().clone();
    let bad_lines = [
        QuoteLine { original_price: Money(dec!(1161)), ..old.clone() },
        QuoteLine { tax_mode: TaxMode::Without, tax_rate: None, ..old.clone() },
        QuoteLine { tax_rate: Some(dec!(8)), ..old.clone() },
        QuoteLine { quoted_unit: "bulto".into(), ..old.clone() },
        QuoteLine { unit_factor: dec!(10), ..old.clone() },
        QuoteLine { resource: other, ..old.clone() },
        QuoteLine { supplier_description: "Otro".into(), ..old.clone() },
    ];
    let header = w.c().quotes.get(q).unwrap().clone();
    let bad_quotes = [
        Quote { date: day(2026, 12, 2), ..header.clone() },
        Quote { supplier: s2, ..header.clone() },
        Quote { currency: EXT, ..header.clone() },
        Quote { voided: true, ..header.clone() },
        Quote { default_tax_mode: TaxMode::Included, ..header.clone() },
    ];
    let before = w.s.doc().clone();
    for x in &bad_lines {
        let e = w.run(Command::PutQuoteLines { quote: q, lines: vec![x.clone()] }).unwrap_err();
        assert!(e.contains("ya se aplicó"), "{e}");
    }
    for x in &bad_quotes {
        assert!(w.run(Command::SetQuote { quote: Box::new(x.clone()), keep_amounts: true }).is_err());
    }
    assert!(w.run(Command::RemoveQuoteLines { quote: q, ids: vec![free, l] }).unwrap_err().contains("ya se aplicó"));
    assert!(w.run(Command::RemoveQuote { id: q }).unwrap_err().contains("se anula"));
    assert_eq!(w.s.doc(), &before);
    // Al guardar, aunque alguien lo cambie sin pasar por los comandos.
    w.save();
    let path = w.s.path().unwrap().to_path_buf();
    let base = neodapus_app::SavedBase { doc: w.s.doc().clone(), token: w.s.last_save().unwrap().token.clone() };
    let refuse = |f: &dyn Fn(&mut Catalog), what: &str| {
        let mut doc = base.doc.clone();
        f(&mut doc.catalog);
        let e = SqliteStore.save_changes(&path, Some(&base), &doc).unwrap_err().to_string();
        assert!(e.contains(what), "{e}");
        assert_eq!(SqliteStore.load(&path).unwrap(), base.doc, "el archivo no cambió");
    };
    for x in &bad_lines {
        let what = if x.resource == old.resource { "no se modifica" } else { "es de otro" };
        refuse(&|c| drop(c.quote_lines.replace(x.clone()).unwrap()), what);
    }
    for x in &bad_quotes[..3] {
        refuse(&|c| drop(c.quotes.replace(x.clone()).unwrap()), "no cambian");
    }
    refuse(
        &|c| {
            let r = Resource { unit: "rollo".into(), ..c.resources.get(other).unwrap().clone() };
            c.replace_resource(r).unwrap();
        },
        "su unidad no cambia",
    );
    refuse(
        &|c| {
            let l = c.quote_lines.get(free).unwrap().clone();
            c.quote_lines.replace(QuoteLine { comparable_price: Some(Money(dec!(2))), ..l }).unwrap();
        },
        "no corresponde",
    );
    refuse(
        &|c| {
            let q = c.quotes.get(q).unwrap().clone();
            c.quotes.replace(Quote { valid_until: Some(day(2020, 1, 1)), ..q }).unwrap();
        },
        "vigencia",
    );
    // Lo que sí se corrige.
    let ok = Quote { folio: "F-2".into(), valid_until: Some(day(2027, 1, 1)), notes: "x".into(), ..header };
    w.run(Command::SetQuote { quote: Box::new(ok), keep_amounts: false }).unwrap();
    let l2 = QuoteLine { original_price: Money(dec!(4)), ..w.c().quote_lines.get(free).unwrap().clone() };
    w.run(Command::PutQuoteLines { quote: q, lines: vec![l2] }).unwrap();
    w.save();
}

/// Decisión 2b: la unidad de un recurso cotizado no cambia, vigente o anulada la
/// cotización; escribirla distinto sí.
#[test]
fn the_unit_of_a_quoted_resource_does_not_change() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", None);
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l = w.line(q, line(r, dec!(5), "m", dec!(1), None));
    let unit = |w: &Work, u: &str| set_cell(w.c(), r, CellField::Unit, u, now(), today()).map_err(|e| e.to_string());
    assert!(unit(&w, "rollo").unwrap_err().contains("renglón(es) de cotización"));
    assert!(unit(&w, "(%)mo").is_err());
    let c = unit(&w, "M").unwrap().unwrap();
    w.run(c).unwrap();
    // Sin pasar por la celda.
    let sneaky = Resource { unit: "kg".into(), ..w.c().resources.get(r).unwrap().clone() };
    let c = Command::SetResource { resource: Box::new(sneaky), at: now(), origin: PriceChange::Captured };
    assert!(w.run(c.clone()).is_err());
    w.run(Command::VoidQuote { id: q }).unwrap();
    assert!(w.run(c.clone()).is_err(), "anulada también cuenta");
    w.undo();
    // Si la unidad estaba mal: se quita el renglón, se corrige y se vuelve a agregar.
    w.run(Command::RemoveQuoteLines { quote: q, ids: vec![l] }).unwrap();
    w.run(c).unwrap();
    assert_eq!(w.c().resources.get(r).unwrap().unit, "kg");
}

/// Una cotización anulada ya no cambia ni se aplica, y no quita los precios que dio.
#[test]
fn a_voided_quote_stays_as_it_was_and_keeps_its_prices() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", Some((Some(dec!(9)), None)));
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l = w.line(q, line(r, dec!(5), "m", dec!(1), None));
    w.apply(&[(l, None)]).unwrap();
    let e = w.run(Command::VoidQuote { id: q }).unwrap();
    assert!(e.notices[0].contains("«C1»"), "dice qué recursos conservan el precio: {:?}", e.notices);
    assert_eq!(w.price(r).0, Some(dec!(5)));
    assert!(w.run(Command::VoidQuote { id: q }).is_err());
    assert!(w.apply(&[(l, None)]).unwrap_err().contains("anulada"));
    for c in [
        Command::PutQuoteLines { quote: q, lines: vec![line(r, dec!(1), "m", dec!(1), None)] },
        Command::RemoveQuoteLines { quote: q, ids: vec![l] },
        Command::RemoveQuote { id: q },
    ] {
        assert!(w.run(c).is_err());
    }
    w.save();
    w.undo();
    assert!(!w.c().quotes.get(q).unwrap().voided);
    w.save();
}

/// Cambiar la moneda de una cotización con renglones no convierte sus importes: solo pasa
/// si se acepta.
#[test]
fn the_currency_of_a_quote_with_lines_changes_only_if_accepted() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", None);
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    w.line(q, line(r, dec!(5), "m", dec!(1), None));
    let usd = Quote { currency: EXT, ..w.c().quotes.get(q).unwrap().clone() };
    let set = |keep_amounts| Command::SetQuote { quote: Box::new(usd.clone()), keep_amounts };
    assert!(w.run(set(false)).unwrap_err().contains("no convierte"));
    w.run(set(true)).unwrap();
    // Y sin moneda extranjera en la obra no se puede capturar una en ella.
    let mut s = Session::new_project(ProjectInfo::default());
    let id = s.execute(Command::AddSupplier(Box::new(Supplier::new("X")))).unwrap().supplier.unwrap();
    let q = quote(id, day(2026, 12, 1), EXT);
    let e = s.execute(Command::AddQuote { quote: Box::new(q), lines: vec![] }).unwrap_err();
    assert!(e.to_string().contains("moneda extranjera"));
}

// ---------------------------------------------------------------- captura

#[test]
fn text_is_read_exactly_or_refused() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", None);
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let (q, r) = (w.c().quotes.get(q).unwrap().clone(), w.c().resources.get(r).unwrap().clone());
    let round = RoundingStrategy::default();
    let form = |price: &str, unit: &str, factor: &str| {
        let mut f = LineForm::for_new(&r, &q);
        (f.price, f.unit, f.factor) = (price.into(), unit.into(), factor.into());
        f
    };
    let price = |t: &str| form(t, "m", "").read(w.c(), round).map(|l| l.original_price.0);
    assert_eq!(price("1,250.50"), Ok(dec!(1250.50)));
    assert_eq!(price(" $ 1250.5 "), Ok(dec!(1250.5)));
    assert_eq!(price("0.123456789012"), Ok(dec!(0.123456789012)));
    for bad in ["", "1.250,50", "1,25", "12 50", "-5", "1.1234567890123", "5%", "MXN 5", "1000000000000", "abc", "1e3"]
    {
        assert!(price(bad).is_err(), "«{bad}»");
    }
    // La equivalencia: obligatoria si la unidad es otra, y nunca cero ni negativa.
    let factor = |u: &str, t: &str| form("10", u, t).read(w.c(), round).map(|l| l.unit_factor);
    assert_eq!(factor("m", ""), Ok(dec!(1)));
    assert_eq!(factor(" M ", "1"), Ok(dec!(1)));
    assert_eq!(factor("caja", "100"), Ok(dec!(100)));
    let ask = factor("caja", "").unwrap_err();
    assert_eq!(ask[0], (LineField::Factor, "escriba cuántos m trae 1 caja".to_string()));
    // En la misma unidad no se enseña, y lo que quedó escrito no cuenta (Q‑06).
    assert_eq!(factor("m", "100"), Ok(dec!(1)));
    for (u, t) in [("caja", "0"), ("caja", "-1"), ("caja", "1/2"), ("caja", "100 m"), ("", "")] {
        assert!(factor(u, t).is_err(), "«{u}» «{t}»");
    }
    // La tasa: 0.16 se pregunta; sin decir si lleva IVA no hay renglón.
    let rate = |t: &str, ok: bool| {
        let mut f = form("116", "m", "");
        (f.tax, f.rate, f.small_rate_ok) = (Some(TaxMode::Included), t.into(), ok);
        f.read(w.c(), round).map(|l| (l.tax_rate, l.comparable_price.map(|m| m.0)))
    };
    assert_eq!(rate("16", false), Ok((Some(dec!(16)), Some(dec!(100)))));
    assert_eq!(rate("16 %", false).unwrap().0, Some(dec!(16)));
    assert_eq!(rate("", false), Ok((None, None)), "sin tasa queda incompleto, no con una supuesta");
    assert!(rate("0.16", false).unwrap_err()[0].1.contains("si es 16 %, escriba 16"));
    assert_eq!(rate("0.16", true).unwrap().0, Some(dec!(0.16)));
    for bad in ["-16", "101", "16.12345", "dieciséis", "16,5"] {
        assert!(rate(bad, true).is_err(), "«{bad}»");
    }
    let mut unsaid = form("116", "m", "");
    unsaid.tax = None;
    assert_eq!(unsaid.read(w.c(), round).unwrap_err()[0].0, LineField::Tax);
    // El encabezado no trae marcado el IVA, ni la moneda si hay dos.
    let f = QuoteForm::for_new(w.c(), None, today());
    assert_eq!((f.tax, f.currency, f.supplier), (None, None, None));
    assert_eq!(f.read(w.c()).unwrap_err().len(), 3);
    let mut wrong = f;
    (wrong.supplier, wrong.currency, wrong.tax) = (Some(s), Some(NAT), Some(TaxMode::Without));
    (wrong.date, wrong.valid_until) = ("25/12/2026".into(), "24/12/2026".into());
    assert!(wrong.read(w.c()).unwrap_err()[0].contains("anterior a la fecha"));
}

/// Un comparable que alguien manda en el comando no se usa: siempre se calcula.
#[test]
fn a_comparable_given_by_hand_is_ignored() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", None);
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l = w.line(q, line(r, dec!(1160), "caja", dec!(100), Some(dec!(16))));
    let l = w.c().quote_lines.get(l).unwrap();
    assert_eq!((l.net_price, l.comparable_price), (Some(Money(dec!(1000))), Some(Money(dec!(10)))));
}

#[test]
fn what_cannot_be_quoted_is_refused() {
    let mut w = Work::new();
    let off = w.resource("OFF", "m", None);
    let mut tool = Resource::new(neodapus_app::ids::new_uid(), ResourceKind::Tool, "H1", "Herramienta", "(%)mo");
    tool.set_unit("(%)mo");
    let tool = w.run(Command::AddResource { resource: Box::new(tool), at: now() }).unwrap().resources[0];
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let kept = w.line(q, line(off, dec!(5), "m", dec!(1), None));
    w.run(Command::SetResourceStatus { id: off, status: ResourceStatus::Inactive, at: now() }).unwrap();
    for (r, unit, why) in [(off, "m", "inactivo"), (tool, "(%)mo", "porcentual"), (ResourceId(999), "m", "999")] {
        let c = Command::PutQuoteLines { quote: q, lines: vec![line(r, dec!(5), unit, dec!(1), None)] };
        let e = w.run(c).unwrap_err();
        assert!(e.contains(why), "{e}");
    }
    // El que ya estaba se corrige aunque el recurso se haya desactivado después.
    let l = QuoteLine { original_price: Money(dec!(6)), ..w.c().quote_lines.get(kept).unwrap().clone() };
    w.run(Command::PutQuoteLines { quote: q, lines: vec![l] }).unwrap();
    let off_supplier = Supplier { active: false, ..w.c().suppliers.get(s).unwrap().clone() };
    w.run(Command::SetSupplier(Box::new(off_supplier))).unwrap();
    let c = Command::AddQuote { quote: Box::new(quote(s, today(), NAT)), lines: vec![] };
    assert!(w.run(c).unwrap_err().contains("inactivo"));
}

// ---------------------------------------------------------------- proveedores

#[test]
fn suppliers_have_one_name_and_a_tidy_rfc() {
    let mut w = Work::new();
    let mut f = SupplierForm::for_new();
    assert!(!f.problems(w.c()).is_empty(), "el nombre es obligatorio");
    (f.name, f.rfc) = ("  Eléctrica del Centro ".into(), "abc-010203-xy9".into());
    let c = f.command(w.c()).unwrap().unwrap();
    let id = w.run(c).unwrap().supplier.unwrap();
    let s = w.c().suppliers.get(id).unwrap();
    assert_eq!((s.name.as_str(), s.rfc.as_str()), ("Eléctrica del Centro", "ABC010203XY9"));
    let mut again = SupplierForm::for_new();
    again.name = "ELECTRICA DEL  CENTRO".into();
    assert!(again.problems(w.c())[0].contains("ya existe «Eléctrica del Centro»"));
    assert!(w.run(Command::AddSupplier(Box::new(Supplier::new("electrica del centro")))).is_err());
    (again.name, again.rfc) = ("Otra".into(), "ABC".into());
    assert!(again.problems(w.c())[0].contains("RFC"));
    again.rfc = "ABC010203XY9".into();
    assert!(again.problems(w.c()).is_empty() && again.warnings(w.c())[0].contains("mismo RFC"));
    assert_eq!(SupplierForm::for_edit(w.c().suppliers.get(id).unwrap()).command(w.c()), Ok(None));
}

/// RN‑34: con cotizaciones, recursos asignados o documentos se desactiva; si no, se
/// elimina.
#[test]
fn a_supplier_in_use_is_deactivated_and_a_free_one_removed() {
    let mut w = Work::new();
    let [free, quoted, assigned] = ["Libre", "Cotizó", "Asignado"].map(|n| w.supplier(n));
    w.quote(quoted, day(2026, 12, 1), NAT);
    let r = w.resource("C1", "m", None);
    let r = Resource { supplier: Some(assigned), ..w.c().resources.get(r).unwrap().clone() };
    w.run(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    w.save();
    for (id, why) in [(quoted, "1 cotización(es)"), (assigned, "1 recurso(s) asignado(s)")] {
        assert!(w.run(Command::RemoveSupplier { id }).unwrap_err().contains(why));
        let (what, c) = removal(w.c(), id).unwrap();
        assert_eq!(what, SupplierRemoval::Deactivate(why.into()));
        w.run(c.unwrap()).unwrap();
        assert!(!w.c().suppliers.get(id).unwrap().active);
        assert_eq!(removal(w.c(), id).unwrap(), (SupplierRemoval::Stays(why.into()), None));
    }
    let (what, c) = removal(w.c(), free).unwrap();
    assert_eq!(what, SupplierRemoval::Delete);
    w.run(c.unwrap()).unwrap();
    w.save();
    w.undo();
    assert_eq!(w.c().suppliers.get(free).unwrap().name, "Libre", "regresa con su identificador");
    w.save();
}

// ---------------------------------------------------------------- deshacer

/// Deshacer después de guardar agrega «deshacer»; rehacer conserva de dónde salió.
#[test]
fn redo_after_saving_still_says_where_the_price_came_from() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", Some((Some(dec!(12)), None)));
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l = w.line(q, line(r, dec!(5), "m", dec!(1), None));
    w.apply(&[(l, None)]).unwrap();
    let note = w.last(r).note.clone();
    w.save();
    w.undo();
    assert_eq!((w.last(r).origin, w.last(r).quote_line, w.price(r).0), (PriceChange::Undo, None, Some(dec!(12))));
    assert!(w.last(r).note.is_empty());
    w.save();
    w.redo();
    assert_eq!((w.last(r).origin, w.last(r).quote_line), (PriceChange::Undo, Some(l)));
    assert_eq!((w.last(r).note.as_str(), w.price(r).0), (note.as_str(), Some(dec!(5))));
    assert_eq!(still_priced_by(w.c(), q), [r]);
    w.save();
    assert_eq!(w.records(r), 4, "alta, cotización, deshacer y rehacer");
}

/// Cotización capturada, aplicada y guardada: deshacer todo no se atora. Lo que el
/// historial cita se queda, anulado, y se dice.
#[test]
fn undoing_everything_after_saving_never_gets_stuck() {
    let mut w = Work::new();
    w.save();
    let r = w.resource("C1", "m", Some((Some(dec!(12)), None)));
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l = w.line(q, line(r, dec!(4), "m", dec!(1), None));
    let l2 = QuoteLine { original_price: Money(dec!(5)), ..w.c().quote_lines.get(l).unwrap().clone() };
    w.run(Command::PutQuoteLines { quote: q, lines: vec![l2] }).unwrap();
    let header = Quote { date: day(2026, 12, 3), ..w.c().quotes.get(q).unwrap().clone() };
    w.run(Command::SetQuote { quote: Box::new(header), keep_amounts: false }).unwrap();
    w.apply(&[(l, None)]).unwrap();
    w.save();
    let end = w.s.doc().clone();
    let mut said = Vec::new();
    while w.s.history().can_undo() {
        said.extend(w.undo().notices);
        w.save();
    }
    let kept = w.c().quotes.get(q).unwrap();
    assert!(kept.voided && kept.date == day(2026, 12, 3), "el historial dice 03/12: la cotización también");
    assert_eq!(w.c().quote_lines.get(l).unwrap().original_price, Money(dec!(5)));
    assert_eq!(w.c().resources.get(r).unwrap().status, ResourceStatus::Inactive);
    assert!(!w.c().suppliers.get(s).unwrap().active);
    assert!(w.c().currencies.foreign.is_none(), "nada quedó en dólares: la moneda sí se quita");
    for word in ["se queda anulada", "conserva lo que ya se aplicó", "quedó inactivo"] {
        assert!(said.iter().any(|n| n.contains(word)), "«{word}» en {said:?}");
    }
    while w.s.history().can_redo() {
        w.redo();
        w.save();
    }
    let c = w.c();
    assert_eq!(
        (&c.quotes, &c.quote_lines, &c.suppliers),
        (&end.catalog.quotes, &end.catalog.quote_lines, &end.catalog.suppliers)
    );
    assert_eq!((w.price(r).0, w.last(r).quote_line), (Some(dec!(5)), Some(l)));
}

/// Lo que se queda no puede dejar sin sentido lo que se deshace después: la moneda, la
/// unidad y el nombre de un proveedor.
#[test]
fn what_stays_keeps_its_currency_its_unit_and_its_name() {
    let mut s = Session::new_project(ProjectInfo { name: "P".into(), ..ProjectInfo::default() });
    let dir = tempfile::tempdir().unwrap();
    s.save_as(&SqliteStore, &dir.path().join("obra.neodapus")).unwrap();
    let mut w = Work { s, dir };
    let r = w.resource("C1", "rollo", Some((Some(dec!(12)), None)));
    // Unidad corregida, dólares agregados, y un nombre que se libera y lo ocupa otro.
    let c = set_cell(w.c(), r, CellField::Unit, "m", now(), today()).unwrap().unwrap();
    w.run(c).unwrap();
    let set = CurrencySet { foreign: Some(Currency::described("USD", dec!(0.05))), ..w.c().currencies.clone() };
    w.run(Command::SetCurrencies { set: Box::new(set), keep_amounts: false }).unwrap();
    let (a, gone) = (w.supplier("Alfa"), w.supplier("Beta"));
    let renamed = Supplier { name: "Gama".into(), ..w.c().suppliers.get(a).unwrap().clone() };
    w.run(Command::SetSupplier(Box::new(renamed))).unwrap();
    w.run(Command::RemoveSupplier { id: gone }).unwrap();
    let (alfa, beta) = (w.supplier("ALFA"), w.supplier("Beta"));
    for s in [alfa, beta] {
        let q = w.quote(s, day(2026, 12, 1), EXT);
        let l = w.line(q, line(r, dec!(1) + Decimal::from(s), "m", dec!(1), None));
        w.apply(&[(l, Some(OtherPart::Clear))]).or_else(|_| w.apply(&[(l, None)])).unwrap();
    }
    w.save();
    let mut said = Vec::new();
    while w.s.history().can_undo() {
        said.extend(w.undo().notices);
        w.c().check().unwrap();
        w.save();
    }
    let c = w.c();
    assert_eq!(c.resources.get(r).unwrap().unit, "m", "se cotizó por metro");
    assert_eq!(c.currencies.foreign.as_ref().map(|f| f.code.as_str()), Some("USD"));
    let names: Vec<_> = c.suppliers.all().iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["ALFA", "Beta"]);
    for word in ["conserva la unidad «m»", "Las monedas se quedan", "ya es el nombre de otro proveedor"] {
        assert!(said.iter().any(|n| n.contains(word)), "«{word}» en {said:?}");
    }
    while w.s.history().can_redo() {
        w.redo();
        w.c().check().unwrap();
        w.save();
    }
}

/// RN‑42: sin renglones aplicados se elimina con todo, y regresa con todo.
#[test]
fn an_unapplied_quote_is_removed_with_its_files_and_returns_whole() {
    let mut w = Work::new();
    let r = w.resource("C1", "m", None);
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    for p in [1, 2, 3] {
        w.line(q, line(r, Decimal::from(p), "m", dec!(1), None));
    }
    // Los documentos se agregan en M1.2.8; aquí se ponen a mano.
    let mut doc = w.s.doc().clone();
    let file = Attachment {
        id: 0,
        owner: AttachmentOwner::Quote(q),
        file_name: "cotización.pdf".into(),
        media_type: "application/pdf".into(),
        hash_algorithm: "sha256".into(),
        hash: "x".into(),
        added: now(),
        description: String::new(),
        data: AttachmentBlob::new(vec![7; 5000]),
    };
    doc.catalog.attachments.add(file).unwrap();
    let path = w.dir.path().join("con documento.neodapus");
    SqliteStore.save(&path, &doc).unwrap();
    w.s = Session::open(&SqliteStore, &path).unwrap();
    let before = w.s.doc().clone();
    w.run(Command::RemoveQuote { id: q }).unwrap();
    assert!(w.c().quotes.is_empty() && w.c().quote_lines.is_empty() && w.c().attachments.is_empty());
    w.s.save(&SqliteStore).unwrap();
    assert_eq!(SqliteStore.load(&path).unwrap(), *w.s.doc());
    w.undo();
    assert_eq!((&w.c().quotes, &w.c().quote_lines), (&before.catalog.quotes, &before.catalog.quote_lines));
    assert_eq!(w.c().attachments, before.catalog.attachments);
    w.s.save(&SqliteStore).unwrap();
    assert_eq!(SqliteStore.load(&path).unwrap(), *w.s.doc());
}

/// Un precio ligado al renglón de otro recurso es un archivo dañado: se rechaza.
#[test]
fn a_price_linked_to_the_line_of_another_resource_is_refused() {
    let mut w = Work::new();
    let (r, other) = (w.resource("C1", "m", None), w.resource("C2", "m", None));
    let s = w.supplier("Uno");
    let q = w.quote(s, day(2026, 12, 1), NAT);
    let l = w.line(q, line(r, dec!(5), "m", dec!(1), None));
    let mut c = w.c().clone();
    let meta = PriceMeta {
        quote_line: Some(l),
        ..PriceMeta::new(PriceChange::Quote, now(), neodapus_calc::costing(RoundingStrategy::default()))
    };
    let price = CapturedPrice { national: Some(Money(dec!(5))), foreign: None, date: today() };
    c.set_price(other, price, meta).unwrap();
    assert!(c.check().unwrap_err().to_string().contains("es de otro"));
}

/// CA‑07: quitar el documento de una cotización con precios aplicados. Antes se enseñan los
/// que respalda; después, nada más cambia, tampoco en el archivo.
#[test]
fn removing_the_document_of_an_applied_quote_changes_nothing_else() {
    use neodapus_app::attachments::{AppliedFrom, applied_prices, plan_add, read_new, sha256_hex};
    let mut w = Work::new();
    let (a, b) = (w.resource("A", "m", None), w.resource("B", "m", None));
    let other = w.resource("C", "m", None);
    let s = w.supplier("Aceros");
    let (q, r) = (w.quote(s, day(2026, 12, 1), NAT), w.quote(s, day(2026, 12, 2), EXT));
    let one = w.line(q, line(a, dec!(1234.5678), "m", dec!(1), None));
    let two = w.line(q, line(b, dec!(20), "m", dec!(1), None));
    // Cotizado y sin aplicar: no se enseña. Y uno aplicado desde otra cotización tampoco.
    w.line(q, line(other, dec!(7), "m", dec!(1), None));
    let third = w.line(r, line(other, dec!(3.5), "m", dec!(1), None));
    let file = w.dir.path().join("cotización.pdf");
    std::fs::write(&file, b"%PDF-1.7 precios").unwrap();
    let control = neodapus_app::task::Control::new();
    let new = read_new(&file, &control).unwrap();
    let owner = AttachmentOwner::Quote(q);
    let x = plan_add(w.c(), owner, &new, now(), &control).unwrap();
    w.run(Command::AddAttachments(vec![x.attachment])).unwrap();
    assert_eq!(applied_prices(w.c(), q), [], "sin aplicar no respalda ningún precio");
    w.apply(&[(one, None), (two, None)]).unwrap();
    w.apply(&[(third, Some(OtherPart::Clear))]).unwrap();
    let said = |code: &str, price: &str| AppliedFrom { code: code.into(), price: price.into(), at: now() };
    assert_eq!(applied_prices(w.c(), q), [said("A", "$1,234.5678 MXN"), said("B", "$20.00 MXN")]);
    assert_eq!(applied_prices(w.c(), r), [said("C", "$3.50 USD")]);
    w.save();
    let before = w.s.doc().catalog.clone();
    let id = before.attachments.all()[0].id;
    w.run(Command::RemoveAttachments { ids: vec![id] }).unwrap();
    assert!(w.c().attachments.all().is_empty());
    same(&before, w.c(), "al quitarlo");
    w.save();
    w.undo();
    assert_eq!(w.c().attachments, before.attachments);
    let back = w.c().attachments.all()[0].data.read_all().unwrap();
    assert_eq!(sha256_hex(&back), before.attachments.all()[0].hash);
    same(&before, w.c(), "al deshacer");
    w.save();
}
