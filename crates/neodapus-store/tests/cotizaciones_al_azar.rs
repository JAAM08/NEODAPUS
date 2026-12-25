//! Obras al azar con proveedores, cotizaciones, precios aplicados, unidades, monedas,
//! redondeos, guardar, abrir, deshacer y rehacer mezclados en cualquier orden.
//!
//! Después de cada paso: solo cambió el precio de los recursos que se tocaron, cada
//! precio comparable coincide con el segundo cálculo, la obra sigue siendo válida y se
//! puede guardar. Al final se deshace y se rehace todo, guardando entre medio: nunca se
//! atora.

mod calculo_aparte;

use std::collections::BTreeMap;

use calculo_aparte::{Round, check};
use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::command::Command;
use neodapus_app::quotes::*;
use neodapus_app::resources::{CellField, set_cell};
use neodapus_app::{ProjectStore, Session};
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;

struct Rng(u64);
impl Rng {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % n.max(1)
    }
    fn one<T: Copy>(&mut self, v: &[T]) -> Option<T> {
        (!v.is_empty()).then(|| v[self.pick(v.len())])
    }
}

fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_200_000, 0).unwrap()
}
fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 25).unwrap()
}

type Prices = BTreeMap<ResourceId, Option<CapturedPrice>>;

fn prices(s: &Session) -> Prices {
    s.doc().catalog.resources.all().iter().map(|r| (r.id, r.price)).collect()
}

fn text(d: Decimal) -> String {
    d.normalize().to_string()
}

/// Lo que siempre debe ser cierto.
fn invariants(s: &Session, what: &str) {
    let c = &s.doc().catalog;
    c.check().unwrap_or_else(|e| panic!("{what}: {e}"));
    for l in c.quote_lines.all() {
        let rate = l.tax_rate.map(text);
        match (l.tax_mode, &rate, l.net_price, l.comparable_price) {
            (TaxMode::Included, None, None, None) => {}
            (mode, _, Some(net), Some(comparable)) => {
                let rate = rate.as_deref().filter(|_| mode == TaxMode::Included);
                let (price, factor) = (text(l.original_price.0), text(l.unit_factor));
                let (net, comparable) = (text(net.0), text(comparable.0));
                let right = [Round::Commercial, Round::Even, Round::Cut]
                    .into_iter()
                    .any(|how| check(&price, rate, &factor, &net, &comparable, how));
                assert!(right, "{what}: {price} {rate:?} {factor} → {net} {comparable}");
            }
            other => panic!("{what}: renglón a medias {other:?}"),
        }
    }
    // Lo aplicado explica el precio: la parte de su moneda y la fecha son las del renglón.
    for x in c.prices.all() {
        let (Some(l), Some(p)) = (x.quote_line, x.captured()) else { continue };
        let l = c.quote_lines.get(l).unwrap();
        let q = c.quotes.get(l.quote).unwrap();
        let part = if q.currency == CostPart::National { p.national } else { p.foreign };
        assert_eq!((part, p.date, l.resource), (l.comparable_price, q.date, x.resource), "{what}: de dónde salió");
        assert!(x.note.contains("sin IVA"), "{what}: la nota");
    }
    // El último registro es el precio de la ficha.
    for r in c.resources.all() {
        let last = c.prices.of(r.id).and_then(|h| h.last()).and_then(PriceRecord::captured);
        assert_eq!(last, r.price, "{what}: «{}»", r.code);
    }
}

fn save(s: &mut Session, what: &str) {
    s.save(&SqliteStore).unwrap_or_else(|e| panic!("{what}: {e}"));
    let path = s.path().unwrap().to_path_buf();
    assert!(SqliteStore.load(&path).unwrap() == *s.doc(), "{what}: el archivo no dice lo mismo");
}

/// Hace un paso. Devuelve los recursos cuyo precio podía cambiar, o `None` si se rechazó.
fn step(s: &mut Session, rng: &mut Rng, n: usize) -> Option<Vec<ResourceId>> {
    let c = &s.doc().catalog;
    let resources: Vec<ResourceId> = c.resources.all().iter().map(|r| r.id).collect();
    let suppliers: Vec<u64> = c.suppliers.all().iter().map(|x| x.id).collect();
    let quotes: Vec<u64> = c.quotes.all().iter().map(|x| x.id).collect();
    let lines: Vec<u64> = c.quote_lines.all().iter().map(|x| x.id).collect();
    let mut touched = Vec::new();
    let number = |rng: &mut Rng| -> Decimal {
        let scale = rng.pick(5) as u32;
        Decimal::new(1 + rng.pick(500_000) as i64, scale)
    };
    let cmd = match rng.pick(26) {
        0 | 1 => Command::AddSupplier(Box::new(Supplier::new(["Alfa", "Beta", "Gama", "ALFA", "Delta"][rng.pick(5)]))),
        2 => {
            let old = c.suppliers.get(rng.one(&suppliers)?)?.clone();
            let name = ["Alfa", "Beta", "Gama", "Épsilon"][rng.pick(4)].to_string();
            Command::SetSupplier(Box::new(Supplier { name, active: rng.pick(3) > 0, ..old }))
        }
        3 => Command::RemoveSupplier { id: rng.one(&suppliers)? },
        4..=6 => {
            let base = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
            let quote = Quote {
                id: 0,
                supplier: rng.one(&suppliers)?,
                date: base + chrono::Days::new(rng.pick(60) as u64),
                valid_until: None,
                folio: format!("F{n}"),
                currency: CostPart::ALL[rng.pick(2)],
                default_tax_mode: TaxMode::ALL[rng.pick(2)],
                default_tax_rate: None,
                voided: false,
                notes: String::new(),
            };
            Command::AddQuote { quote: Box::new(quote), lines: vec![] }
        }
        7..=11 => {
            let quote = rng.one(&quotes)?;
            let old = rng.one(&lines).and_then(|l| c.quote_lines.get(l)).filter(|_| rng.pick(3) == 0);
            let resource = old.map_or(rng.one(&resources)?, |l| l.resource);
            let unit = c.resources.get(resource)?.unit.clone();
            let other = rng.pick(2) == 0;
            let tax_mode = TaxMode::ALL[rng.pick(2)];
            let rates = [None, Some(Decimal::from(16)), Some(Decimal::from(8)), Some(Decimal::new(105, 1))];
            let line = QuoteLine {
                id: old.map_or(0, |l| l.id),
                quote,
                resource,
                sort_index: old.map_or(0, |l| l.sort_index),
                supplier_description: String::new(),
                quoted_unit: if other { "caja".into() } else { unit },
                original_price: Money(number(rng)),
                tax_mode,
                tax_rate: rates[rng.pick(4)].filter(|_| tax_mode == TaxMode::Included),
                unit_factor: if other {
                    Decimal::new(1 + rng.pick(5000) as i64, rng.pick(3) as u32)
                } else {
                    Decimal::ONE
                },
                net_price: None,
                comparable_price: Some(Money(Decimal::from(rng.pick(9)))),
            };
            Command::PutQuoteLines { quote: old.map_or(quote, |l| l.quote), lines: vec![line] }
        }
        12 => {
            let l = c.quote_lines.get(rng.one(&lines)?)?;
            Command::RemoveQuoteLines { quote: l.quote, ids: vec![l.id] }
        }
        13 => Command::VoidQuote { id: rng.one(&quotes)? },
        14 => Command::RemoveQuote { id: rng.one(&quotes)? },
        15 => {
            let old = c.quotes.get(rng.one(&quotes)?)?.clone();
            let quote = match rng.pick(4) {
                0 => Quote { date: old.date + chrono::Days::new(1), ..old },
                1 => Quote { supplier: rng.one(&suppliers)?, ..old },
                2 => Quote { currency: CostPart::ALL[rng.pick(2)], ..old },
                _ => Quote { folio: format!("G{n}"), ..old },
            };
            Command::SetQuote { quote: Box::new(quote), keep_amounts: true }
        }
        16..=18 => {
            let mut picks: Vec<(u64, Option<OtherPart>)> = Vec::new();
            for _ in 0..1 + rng.pick(3) {
                let choice = [None, Some(OtherPart::Keep), Some(OtherPart::Clear)][rng.pick(3)];
                picks.push((rng.one(&lines)?, choice));
            }
            let rows = preview_apply(s.doc(), &picks, today());
            let items: Vec<QuoteApply> = rows.iter().filter_map(|r| r.item(rng.pick(8) > 0)).collect();
            touched.extend(rows.iter().map(|r| r.resource));
            Command::ApplyQuotes { items, today: today(), at: now() }
        }
        19 => {
            let id = rng.one(&resources)?;
            let field = [CellField::National, CellField::Foreign][rng.pick(2)];
            touched.push(id);
            set_cell(c, id, field, &text(number(rng)), now(), today()).ok()??
        }
        20 => {
            let (id, unit) = (rng.one(&resources)?, ["m", "M", "kg", "rollo"][rng.pick(4)]);
            set_cell(c, id, CellField::Unit, unit, now(), today()).ok()??
        }
        21 => {
            let mut set = c.currencies.clone();
            set.foreign = match rng.pick(3) {
                0 => None,
                1 => Some(Currency::described("USD", Decimal::new(5, 2))),
                _ => Some(Currency::described(["USD", "EUR"][rng.pick(2)], Decimal::new(4, 2))),
            };
            Command::SetCurrencies { set: Box::new(set), keep_amounts: true }
        }
        24 | 25 => {
            let id = rng.one(&resources)?;
            let records = c.prices.of(id)?.records();
            let record = rng.pick(records.len());
            // Se agrega a lo que dice, para seguir comprobando la nota de lo aplicado.
            Command::SetPriceNote { resource: id, record, note: format!("{} Nota {n} ", records[record].note) }
        }
        22 => {
            let id = rng.one(&resources)?;
            match rng.pick(3) {
                0 => Command::RemoveResource { id },
                1 => {
                    let r = Resource { supplier: rng.one(&suppliers), ..c.resources.get(id)?.clone() };
                    Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }
                }
                _ => {
                    let status = [ResourceStatus::Active, ResourceStatus::Inactive][rng.pick(2)];
                    Command::SetResourceStatus { id, status, at: now() }
                }
            }
        }
        _ if rng.pick(3) == 0 => {
            let mut info = s.doc().info.clone();
            info.rounding.strategy = RoundingStrategy::ALL[rng.pick(3)];
            Command::SetProjectInfo(Box::new(info))
        }
        _ => {
            let kind = [ResourceKind::Material, ResourceKind::Equipment][rng.pick(2)];
            let mut r = Resource::new(neodapus_app::ids::new_uid(), kind, format!("N{n}"), "Igual", "m");
            r.subkind = (kind == ResourceKind::Equipment).then_some(ResourceSubkind::EquipmentRental);
            r.price = Some(CapturedPrice { national: Some(Money(number(rng))), foreign: None, date: today() });
            Command::AddResource { resource: Box::new(r), at: now() }
        }
    };
    let label = cmd.label();
    let before = s.doc().clone();
    let old = prices(s);
    match s.execute(cmd) {
        Ok(_) => {
            let new = prices(s);
            for (id, p) in &old {
                if !touched.contains(id) && new.contains_key(id) {
                    assert_eq!(new[id], *p, "{label}: cambió un precio que no se tocó");
                }
            }
            Some(touched)
        }
        Err(_) => {
            assert!(before == *s.doc(), "{label}: un rechazo no cambia nada");
            None
        }
    }
}

fn run(seeds: std::ops::Range<u64>, steps: usize) {
    let dir = tempfile::tempdir().unwrap();
    let (mut applied, mut stayed) = (0, 0);
    for seed in seeds {
        let mut rng = Rng(seed);
        let mut s = Session::new_project(ProjectInfo { name: "Azar".into(), ..ProjectInfo::default() });
        let path = dir.path().join(format!("{seed}.neodapus"));
        s.save_as(&SqliteStore, &path).unwrap();
        for n in 0..steps {
            let what = format!("semilla {seed}, paso {n}");
            match rng.pick(12) {
                0 => save(&mut s, &what),
                1 => {
                    for _ in 0..rng.pick(4) {
                        if s.history().can_undo() {
                            s.undo().unwrap_or_else(|e| panic!("{what}, deshacer: {e}"));
                            invariants(&s, &what);
                        }
                    }
                }
                2 if s.history().can_redo() => {
                    s.redo().unwrap_or_else(|e| panic!("{what}, rehacer: {e}"));
                }
                _ => {
                    step(&mut s, &mut rng, n);
                }
            }
            invariants(&s, &what);
        }
        save(&mut s, "fin");
        applied += s.doc().catalog.applied_lines().len();
        // Todo hacia atrás y todo hacia adelante, dos veces, guardando a veces.
        for round in 0..2 {
            while s.history().can_undo() {
                let (label, e) = s.undo().unwrap_or_else(|e| panic!("semilla {seed}, atrás {round}: {e}"));
                stayed += e.notices.len();
                invariants(&s, &label);
                if rng.pick(5) == 0 {
                    save(&mut s, &format!("semilla {seed}, deshacer «{label}»"));
                }
            }
            save(&mut s, &format!("semilla {seed}, todo deshecho"));
            while s.history().can_redo() {
                let (label, _) = s.redo().unwrap_or_else(|e| panic!("semilla {seed}, adelante {round}: {e}"));
                invariants(&s, &label);
                if rng.pick(5) == 0 {
                    save(&mut s, &format!("semilla {seed}, rehacer «{label}»"));
                }
            }
            save(&mut s, &format!("semilla {seed}, todo rehecho"));
        }
        // Se abre igual y sin correcciones.
        let again = Session::open(&SqliteStore, &path).unwrap();
        assert!(again.notices().is_empty() && *again.doc() == *s.doc(), "semilla {seed}: abre igual");
    }
    assert!(applied > 0 && stayed > 0, "la prueba tiene que aplicar ({applied}) y toparse con lo guardado ({stayed})");
}

#[test]
fn random_projects_1() {
    run(0..60, 60);
}
#[test]
fn random_projects_2() {
    run(1000..1060, 60);
}
#[test]
fn random_projects_3() {
    run(2000..2015, 250);
}
