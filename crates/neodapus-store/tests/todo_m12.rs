//! Todo lo de M1.2 mezclado al azar en una misma obra: fichas, precios, familias, monedas,
//! fórmulas, cotizaciones, biblioteca, homologar, depurar, documentos, campos y pegado, con
//! guardar, abrir, deshacer y rehacer (`docs/PLAN_M1.2.9.md`, paso 2, prueba 1).
//!
//! Después de cada paso: lo que no tenía que cambiar no cambió, el costo de cada recurso sale
//! igual en un segundo cálculo hecho con enteros ([`calculo_aparte`]), las versiones
//! congeladas y el costo directo son los del principio, y al guardar el archivo dice lo mismo.

mod calculo_aparte;
mod completa;
mod copia_datos;

use std::collections::{BTreeMap, BTreeSet};

use calculo_aparte::{Round, base_cost};
use completa::*;
use copia_datos::{Rng, now, price, res};
use neodapus_app::command::{Command, Effect};
use neodapus_app::purge::{Marks, unused};
use neodapus_app::quotes::{OtherPart, preview_apply};
use neodapus_app::resource_paste::{Place, Setup, plan};
use neodapus_app::transfer::{self, MissingPart, Pick};
use neodapus_app::{AppError, ProjectDocument, Session, catalog_fields, families, merge};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// Lo que se cuida de cada recurso, por separado, para saber qué parte tocó cada paso.
#[derive(Clone, Debug, PartialEq)]
struct Card {
    uid: String,
    code: String,
    text: (String, String),
    price: Option<CapturedPrice>,
    family: Option<u64>,
    state: (ResourceStatus, Option<ResourceId>),
    values: BTreeMap<u64, ResourceValue>,
}
type Cards = BTreeMap<ResourceId, Card>;

fn cards(d: &ProjectDocument) -> Cards {
    let one = |r: &Resource| Card {
        uid: r.uid.clone(),
        code: r.code.clone(),
        text: (r.description.clone(), r.unit.clone()),
        price: r.price,
        family: r.family,
        state: (r.status, r.merged_into),
        values: r.values.clone(),
    };
    d.catalog.resources.all().iter().map(|r| (r.id, one(r))).collect()
}

/// Qué parte de la ficha puede cambiar un paso, y de cuáles recursos. Lo demás se compara.
#[derive(Default)]
struct May {
    touched: Vec<ResourceId>,
    price: bool,
    text: bool,
    family: bool,
    state: bool,
    values: bool,
    /// Pueden aparecer o irse recursos; los que no son de `touched` siguen.
    come_and_go: bool,
}

impl May {
    fn check(&self, before: &Cards, after: &Cards, what: &str) {
        for (id, old) in before {
            let Some(new) = after.get(id) else {
                assert!(self.come_and_go && self.touched.contains(id), "{what}: desapareció «{}»", old.code);
                continue;
            };
            let mut hope = old.clone();
            if self.touched.contains(id) {
                let set = |on: bool, f: &mut dyn FnMut()| {
                    if on {
                        f();
                    }
                };
                set(self.price, &mut || hope.price = new.price);
                set(self.text, &mut || hope.text = new.text.clone());
                set(self.family, &mut || hope.family = new.family);
                set(self.state, &mut || hope.state = new.state);
                set(self.values, &mut || hope.values = new.values.clone());
            }
            assert_eq!(new, &hope, "{what}: cambió algo que no se pidió");
        }
        assert!(self.come_and_go || after.len() == before.len(), "{what}: aparecieron recursos");
    }
}

/// El costo base de cada recurso, contra el segundo cálculo, y su último registro.
fn recompute(s: &Session, what: &str) {
    let d = s.doc();
    let set = &d.catalog.currencies;
    let text = |m: Decimal| m.to_string();
    for r in d.catalog.resources.all() {
        let Some(p) = r.price else { continue };
        let cost = s.costs().get(r.id).unwrap_or_else(|| panic!("{what}: «{}» sin costo", r.code));
        let factor = set.foreign.as_ref().map(|c| text(c.factor));
        let (national, foreign) = (p.national.map(|m| text(m.0)), p.foreign.map(|m| text(m.0)));
        let own = text(set.national.factor);
        let parts = [national.as_deref().map(|n| (n, own.as_str())), foreign.as_deref().zip(factor.as_deref())];
        let base = cost.base.as_ref().unwrap_or_else(|e| panic!("{what}: «{}»: {e}", r.code)).0;
        assert!(base_cost(parts, &text(base), Round::Commercial), "{what}: «{}» {p:?} da {base}", r.code);
        let last = d.catalog.prices.of(r.id).and_then(|h| h.records().last()).unwrap();
        assert_eq!(last.captured(), Some(p), "{what}: «{}», su último registro", r.code);
    }
}

struct Run {
    w: World,
    rng: Rng,
    done: BTreeMap<&'static str, usize>,
    steps: usize,
}

impl Run {
    /// Un paso al azar. `false` si no había sobre qué o la regla lo impide.
    fn step(&mut self, n: usize) -> bool {
        let before = cards(self.w.s.doc());
        let c = self.w.c();
        let rng = &mut self.rng;
        let active: Vec<&Resource> =
            c.resources.all().iter().filter(|r| r.status == ResourceStatus::Active && r.kind == K::Material).collect();
        let simple: Vec<&Resource> =
            active.iter().copied().filter(|r| r.percent_base.is_none() && !r.is_compound).collect();
        let r = rng.one(&simple).clone();
        let amount = |rng: &mut Rng| Decimal::new(1 + rng.pick(900_000) as i64, rng.pick(5) as u32);
        let only = |ids: &[ResourceId]| May { touched: ids.to_vec(), ..May::default() };
        let (what, cmd, may): (&'static str, Option<Command>, May) = match rng.pick(22) {
            0 => {
                let (national, foreign) = (Some(amount(rng)), rng.maybe(2).then(|| amount(rng)));
                let new = Resource { price: Some(price(national, foreign, rng.pick(300) as u64)), ..r.clone() };
                let cmd = Command::SetResource { resource: Box::new(new), at: now(), origin: PriceChange::Captured };
                ("precio", Some(cmd), May { price: true, ..only(&[r.id]) })
            }
            1 => {
                let new = Resource { description: format!("Texto {n}"), ..r.clone() };
                let cmd = Command::SetResource { resource: Box::new(new), at: now(), origin: PriceChange::Captured };
                ("texto", Some(cmd), May { text: true, ..only(&[r.id]) })
            }
            2 => {
                let p = Some(price(Some(amount(rng)), None, 100));
                let new = Resource { price: p, ..res(K::Material, &format!("N-{n}"), &r.unit) };
                let cmd = Command::AddResource { resource: Box::new(new), at: now() };
                ("alta", Some(cmd), May { come_and_go: true, ..May::default() })
            }
            3 => {
                let to = rng.one(&[ResourceStatus::Active, ResourceStatus::Inactive]);
                let cmd = Command::SetResourceStatus { id: r.id, status: to, at: now() };
                ("estado", Some(cmd), May { state: true, ..only(&[r.id]) })
            }
            4 => {
                let all: Vec<Option<u64>> = c.families.all().iter().map(|f| Some(f.id)).chain([None]).collect();
                let cmd = families::assign(c, &[r.id], rng.one(&all), now());
                ("familia", cmd, May { family: true, ..only(&[r.id]) })
            }
            5 => {
                let all: Vec<u64> = c.families.all().iter().map(|f| f.id).collect();
                let (x, y) = (rng.one(&all), rng.one(&all));
                let cmd =
                    if rng.maybe(2) { families::merge(c, x, y, now()) } else { families::remove(c, x, Some(y), now()) };
                let ids: Vec<_> = before.keys().copied().collect();
                ("juntar familias", cmd.ok(), May { family: true, ..only(&ids) })
            }
            6 => ("agregar familia", Some(Command::AddFamily { parent: None, name: format!("F-{n}") }), May::default()),
            7 => {
                let factor = rng.one(&[dec!(0.05), dec!(0.0575), dec!(0.0333333), dec!(0.06)]);
                let set = CurrencySet { foreign: Some(Currency::described("USD", factor)), ..c.currencies.clone() };
                (
                    "tipo de cambio",
                    Some(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }),
                    May::default(),
                )
            }
            8 => {
                let expression = rng.one(&["", "costo * 1.16", "costo * indice1", "max(costo, 50)"]).to_string();
                let cmd = Command::SetCostFormula { kind: K::Material, part: CostPart::National, expression };
                ("fórmula", Some(cmd), May::default())
            }
            9 | 10 => {
                let suppliers: Vec<u64> = c.suppliers.all().iter().filter(|s| s.active).map(|s| s.id).collect();
                let part = rng.one(&[CostPart::National, CostPart::Foreign]);
                let q = Quote { folio: format!("AZ-{n}"), ..quote(rng.one(&suppliers), part, today()) };
                let rate = rng.maybe(2).then_some(dec!(16));
                let l = match rng.maybe(2) {
                    true => line(r.id, amount(rng), &r.unit, dec!(1), rate),
                    false => line(r.id, amount(rng), "caja", dec!(12), rate),
                };
                ("cotizar", Some(Command::AddQuote { quote: Box::new(q), lines: vec![l] }), May::default())
            }
            11 | 12 => {
                let lines: Vec<u64> = c.quote_lines.all().iter().map(|l| l.id).collect();
                let l = rng.one(&lines);
                let other = rng.one(&[OtherPart::Keep, OtherPart::Clear]);
                let rows = preview_apply(self.w.s.doc(), &[(l, Some(other))], today());
                let items: Vec<_> = rows.iter().filter_map(|x| x.item(true)).collect();
                let target = c.quote_lines.get(l).unwrap().resource;
                let cmd = (!items.is_empty()).then(|| Command::ApplyQuotes { items, today: today(), at: now() });
                ("aplicar", cmd, May { price: true, ..only(&[target]) })
            }
            13 => {
                let all: Vec<u64> = c.quotes.all().iter().map(|q| q.id).collect();
                let id = rng.one(&all);
                let cmd = if rng.maybe(2) { Command::VoidQuote { id } } else { Command::RemoveQuote { id } };
                ("anular o eliminar cotización", Some(cmd), May::default())
            }
            14 | 15 => {
                let same: Vec<ResourceId> = simple
                    .iter()
                    .filter(|x| x.id != r.id && same_unit(&x.unit, &r.unit))
                    .map(|x| x.id)
                    .take(2)
                    .collect();
                if same.is_empty() {
                    return false;
                }
                let s = &self.w.s;
                let v = merge::preview(s.doc(), s.usage(), s.costs(), r.id, &same, today()).unwrap();
                ("homologar", v.command(&same.iter().copied().collect(), now()), May { state: true, ..only(&same) })
            }
            16 => {
                let merged: Vec<ResourceId> =
                    before.iter().filter(|(_, c)| c.state.1.is_some()).map(|(id, _)| *id).collect();
                if merged.is_empty() {
                    return false;
                }
                let id = rng.one(&merged);
                // Al revertir regresan todos los que se sustituyeron junto con él.
                let back =
                    c.merges.live_of_source(id).map(|m| m.sources.iter().map(|s| s.resource).collect::<Vec<_>>());
                (
                    "revertir",
                    merge::revert_command(c, id, now()),
                    May { state: true, ..only(&back.unwrap_or_default()) },
                )
            }
            17 => {
                let all = unused(self.w.s.doc(), self.w.s.usage());
                let some: Vec<ResourceId> = all.free.iter().copied().filter(|_| rng.maybe(6)).take(2).collect();
                let mut m = Marks::default();
                m.all(&all, &some);
                ("depurar", m.command(now()), May { come_and_go: true, state: true, ..only(&some) })
            }
            18 => {
                let codes = ["BIB-1", "BIB-2", "BIB-3", "BIB-4"];
                let one = rng.one(&codes);
                let here = c.resources.find_code(K::Material, one);
                let pick = Pick { update_price: true, missing: Some(MissingPart::Keep), ..self.w.library.pick(one) };
                let cmd = transfer::command(self.w.s.doc(), true, &[self.w.library.source()], &[pick], true, now());
                (
                    "copiar de la biblioteca",
                    cmd,
                    May { come_and_go: true, price: true, ..only(&here.into_iter().collect::<Vec<_>>()) },
                )
            }
            19 => {
                let seed = 1_000 + n as u64;
                if rng.maybe(3) && !c.attachments.all().is_empty() {
                    let ids: Vec<u64> = c.attachments.all().iter().map(|a| a.id).collect();
                    ("quitar documento", Some(Command::RemoveAttachments { ids: vec![rng.one(&ids)] }), May::default())
                } else {
                    let cmd =
                        document(&self.w.s, AttachmentOwner::Resource(r.id), &format!("d{n}.pdf"), &pdf(seed, 900));
                    ("documento", Some(cmd), May::default())
                }
            }
            20 => {
                let Some(f) = c.fields.all().iter().find(|f| f.kind == ResourceFieldKind::Number) else { return false };
                if rng.maybe(4) {
                    let new = ResourceField { name: format!("Peso {n}"), ..f.clone() };
                    (
                        "renombrar campo",
                        Some(Command::SetCatalogField { field: Box::new(new), confirmed: true }),
                        May::default(),
                    )
                } else {
                    let value =
                        rng.one(&[None, Some(ResourceValue::Number(dec!(3.75))), Some(ResourceValue::Number(dec!(0)))]);
                    let items = catalog_fields::assign(c, &[r.id], f.id, value).items;
                    let cmd = (!items.is_empty()).then(|| Command::SetCatalogValues { items, at: now() });
                    ("valor de campo", cmd, May { values: true, ..only(&[r.id]) })
                }
            }
            _ => {
                let other = rng.one(&simple).clone();
                if other.id == r.id {
                    return false;
                }
                let (x, y) = (1 + rng.pick(900), 1 + rng.pick(900));
                let text = format!("Clave\tCosto MXN\n{}\t{x}\n\t\n{}\t{y}.5\n", r.code, other.code);
                let columns: Vec<_> = ResourceColumn::ALL.into_iter().collect();
                let place = Place { visible: &columns, clicked: None, targets: vec![], copied: None };
                let set = Setup::new(c, ResourceList::Kind(K::Material), &text, place).unwrap();
                set.check().unwrap();
                ("pegar", plan(c, &set, now(), today()).command, May { price: true, ..only(&[r.id, other.id]) })
            }
        };
        let Some(cmd) = cmd else { return false };
        let start = self.w.s.doc().clone();
        match self.w.s.execute(cmd) {
            Ok(e) if e.unchanged => return false,
            Ok(_) => {}
            Err(AppError::Domain(_) | AppError::Invalid(_)) => {
                assert!(*self.w.s.doc() == start, "{what}: un rechazo no cambia nada");
                return false;
            }
            Err(e) => panic!("{what}: {e}"),
        }
        may.check(&before, &cards(self.w.s.doc()), what);
        *self.done.entry(what).or_default() += 1;
        self.steps += 1;
        true
    }

    fn check(&self, fixed: &(BudgetPart, Money), what: &str) {
        let d = self.w.s.doc();
        d.catalog.check().unwrap_or_else(|e| panic!("{what}: {e}"));
        recompute(&self.w.s, what);
        assert_eq!(d.sheet, fixed.0.2, "{what}: cambiaron los campos de la hoja");
        assert!(d.versions == fixed.0.1, "{what}: cambió una versión");
        assert!(d.budget == fixed.0.0, "{what}: cambió la hoja");
        assert_eq!(self.w.s.totals().direct_cost, fixed.1, "{what}: cambió el costo directo");
    }
}

type BudgetPart = (Budget, VersionList, SheetSettings);

/// Quién es cada recurso: id y `uid` van siempre juntos, y nunca se le dan a otro.
fn identities(seen: &mut BTreeMap<ResourceId, String>, s: &Session, what: &str) {
    for r in s.doc().catalog.resources.all() {
        let known = seen.entry(r.id).or_insert_with(|| r.uid.clone());
        assert_eq!(known, &r.uid, "{what}: el id {:?} cambió de recurso", r.id);
    }
}

/// Deshace. Si otro recurso ya guardado ocupa su clave, regresa con la que propone el programa,
/// como en la pantalla (RN‑05): es la única excepción a «todo se deshace».
fn undo(s: &mut Session, recoded: &mut BTreeSet<ResourceId>, what: &str) -> (String, Effect) {
    let mut codes = BTreeMap::new();
    loop {
        match s.undo_with(&codes) {
            Ok(e) => return e,
            Err(AppError::Domain(DomainError::CodeTaken { id, suggestion, .. })) => {
                assert!(codes.insert(id, suggestion).is_none(), "{what}: la clave propuesta tampoco sirve");
                recoded.insert(id);
            }
            Err(e) => panic!("{what}: {e}"),
        }
    }
}

fn run(seeds: std::ops::Range<u64>, steps: usize) {
    let mut done = BTreeMap::new();
    let (mut total, mut stayed) = (0, 0);
    for seed in seeds.clone() {
        let mut r = Run { w: World::new(), rng: Rng(seed * 7919 + 1), done: std::mem::take(&mut done), steps: 0 };
        let d = r.w.s.doc();
        let fixed = ((d.budget.clone(), d.versions.clone(), d.sheet.clone()), r.w.s.totals().direct_cost);
        let mut start = r.w.s.doc().clone();
        let mut recoded = BTreeSet::new();
        let mut seen = BTreeMap::new();
        for n in 0..steps {
            let what = format!("semilla {seed}, paso {n}");
            if !r.step(n) {
                continue;
            }
            r.check(&fixed, &what);
            identities(&mut seen, &r.w.s, &what);
            match r.rng.pick(9) {
                0 => save_and_check(&mut r.w.s, &what),
                1 => {
                    // Se deshace y se rehace, a veces con el archivo guardado en medio.
                    let here = living(r.w.s.doc());
                    let back = 1 + r.rng.pick(4);
                    let mut undone = 0;
                    while undone < back && r.w.s.history().can_undo() {
                        undo(&mut r.w.s, &mut recoded, &what);
                        r.check(&fixed, &what);
                        undone += 1;
                        if r.rng.maybe(2) {
                            save_and_check(&mut r.w.s, &format!("{what}, deshecho"));
                        }
                    }
                    for _ in 0..undone {
                        r.w.s.redo().unwrap_or_else(|e| panic!("{what}, rehacer: {e}"));
                        r.check(&fixed, &what);
                    }
                    same(&living(r.w.s.doc()), &here, &format!("{what}, rehecho"));
                }
                2 if r.rng.maybe(4) => {
                    // Cerrar y abrir: ya no se deshace nada de antes.
                    save_and_check(&mut r.w.s, &what);
                    let path = r.w.path().to_path_buf();
                    r.w.s = Session::open(&SqliteStore, &path).unwrap();
                    start = r.w.s.doc().clone();
                }
                _ => {}
            }
        }
        // Todo hacia atrás regresa la obra del principio, y todo hacia adelante la del final.
        let end = r.w.s.doc().clone();
        save_and_check(&mut r.w.s, &format!("semilla {seed}, fin"));
        let mut said = 0;
        recoded.clear();
        for (round, expected) in [&start, &end].into_iter().enumerate() {
            let what = format!("semilla {seed}, {}", ["todo deshecho", "todo rehecho"][round]);
            while if round == 0 { r.w.s.history().can_undo() } else { r.w.s.history().can_redo() } {
                let (label, e) = if round == 0 { undo(&mut r.w.s, &mut recoded, &what) } else { r.w.s.redo().unwrap() };
                said += e.notices.len();
                r.check(&fixed, &format!("{what}, «{label}»"));
                identities(&mut seen, &r.w.s, &what);
                if r.rng.maybe(8) {
                    save_and_check(&mut r.w.s, &format!("{what}, «{label}»"));
                }
            }
            // Lo que el archivo protege se queda, y siempre se dice.
            let (mut now, kept) = without_protected(r.w.s.doc(), expected);
            with_codes_of(&mut now, &std::mem::take(&mut recoded), expected);
            assert!(round == 0 || kept == 0, "{what}: sobra algo");
            assert!(kept == 0 || said > 0, "{what}: se quedaron {kept} sin decirlo");
            stayed += kept;
            same(&living(&now), &living(expected), &what);
            save_and_check(&mut r.w.s, &what);
        }
        total += r.steps;
        done = r.done;
    }
    if seeds.end - seeds.start == 1 {
        return;
    }
    println!("{total} pasos, {stayed} protegidos: {done:?}");
    assert!(done.len() >= 20 && done.values().all(|n| *n >= 3), "faltó mezclar: {done:?}");
}

#[test]
fn everything_mixed_1() {
    run(0..12, 60);
}
#[test]
fn everything_mixed_2() {
    run(500..512, 60);
}
/// Las que encontraron que deshacer se atoraba con dos familias del mismo nombre (D‑196).
#[test]
fn everything_mixed_with_families_that_stay() {
    for seed in [2034, 3015] {
        run(seed..seed + 1, 60);
    }
}
#[test]
fn everything_mixed_3() {
    run(900..903, 250);
}
