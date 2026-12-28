//! Archivos al azar para probar las copias: obras y bibliotecas con monedas, familias,
//! proveedores, fórmulas y claves que se parecen, para que los números internos y los
//! nombres choquen.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::command::Command;
use neodapus_app::transfer::{Pick, Source, SourceName};
use neodapus_app::{LibraryDocument, ProjectDocument, ProjectStore, Session};
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteStore};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

pub struct Rng(pub u64);
impl Rng {
    pub fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % n.max(1)
    }
    pub fn one<T: Clone>(&mut self, v: &[T]) -> T {
        v[self.pick(v.len())].clone()
    }
    pub fn maybe(&mut self, one_in: usize) -> bool {
        self.pick(one_in) == 0
    }
}

pub fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_300_000, 0).unwrap()
}

pub fn day(n: u64) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + chrono::Days::new(n)
}

pub fn price(n: Option<Decimal>, e: Option<Decimal>, d: u64) -> CapturedPrice {
    CapturedPrice { national: n.map(Money), foreign: e.map(Money), date: day(d) }
}

pub fn res(kind: ResourceKind, code: &str, unit: &str) -> Resource {
    Resource::new(neodapus_app::ids::new_uid(), kind, code, format!("Descripción de {code}"), unit)
}

/// Obra con ese nombre y esas monedas (código y factor).
pub fn project(name: &str, project: &str, national: (&str, Decimal), foreign: Option<(&str, Decimal)>) -> Session {
    let mut info = ProjectInfo { name: name.into(), ..ProjectInfo::default() };
    info.financial.currency = project.into();
    let mut s = Session::new_project(info);
    let set = CurrencySet {
        project: Currency::described(project, Decimal::ONE),
        national: Currency::described(national.0, national.1),
        foreign: foreign.map(|(c, f)| Currency::described(c, f)),
    };
    s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }).unwrap();
    s
}

pub fn add(s: &mut Session, r: Resource) -> ResourceId {
    s.execute(Command::AddResource { resource: Box::new(r), at: now() }).unwrap().resources[0]
}

pub fn family(s: &mut Session, parent: Option<u64>, name: &str) -> u64 {
    if let Some(id) = s.doc().catalog.families.find(parent, name) {
        return id;
    }
    s.execute(Command::AddFamily { parent, name: name.into() }).unwrap();
    s.doc().catalog.families.find(parent, name).unwrap()
}

pub fn supplier(s: &mut Session, name: &str) -> u64 {
    s.execute(Command::AddSupplier(Box::new(Supplier::new(name)))).unwrap().supplier.unwrap()
}

/// Fórmulas de cada parte y si tienen un importe fijo.
pub const NATIONAL: [(&str, bool); 5] = [
    ("costo * 1.1", false),
    ("max(costo, 60)", true),
    ("costo + indice1", true),
    ("costo * indice2", false),
    ("", false),
];
pub const FOREIGN: [(&str, bool); 4] =
    [("costo * indice4", false), ("costo + 5", true), ("costo * 1.25", false), ("", false)];

pub fn is_tied(formula: &str) -> bool {
    NATIONAL.iter().chain(&FOREIGN).any(|(f, tied)| *f == formula && *tied)
}

const CODES: [&str; 14] = [
    "001",
    "002",
    "MAT-1",
    "mat-1",
    "Ácido",
    "acido",
    "ACERO 3/8",
    "acero  3/8",
    "MO-01",
    "EQ 7",
    "Peón",
    "PEON",
    "ñu",
    "NU",
];

fn cost(rng: &mut Rng) -> Decimal {
    match rng.pick(6) {
        0 => Decimal::ZERO,
        1 => dec!(10.00),
        2 => dec!(0.333333333333),
        _ => Decimal::new(1 + rng.pick(9_000_000) as i64, rng.pick(6) as u32),
    }
}

fn data(rng: &mut Rng, kind: ResourceKind) -> KindData {
    let word = |rng: &mut Rng| rng.one(&["", "Condumex", "México", "Área 1"]).to_string();
    if rng.maybe(3) {
        return KindData::None;
    }
    match kind {
        ResourceKind::Material => KindData::Material(MaterialData {
            brand: word(rng),
            country: word(rng),
            origin: rng.one(&[None, Some(Provenance::National), Some(Provenance::Foreign)]),
        }),
        ResourceKind::Labor => KindData::Labor(LaborData { imss_class: word(rng) }),
        ResourceKind::Equipment => KindData::Equipment(Box::new(EquipmentData {
            ownership: rng.one(&[None, Some(Ownership::Owned), Some(Ownership::RentToOwn)]),
            owner: word(rng),
            model: word(rng),
            serial: word(rng),
            useful_life_hours: rng.one(&[None, Some(dec!(12000))]),
            hours_used: rng.one(&[None, Some(dec!(15.5))]),
            ..EquipmentData::default()
        })),
        ResourceKind::Subcontract => KindData::Work(WorkData { scope: word(rng) }),
        _ => KindData::None,
    }
}

pub fn some_resource(rng: &mut Rng, s: &Session) -> Resource {
    let c = &s.doc().catalog;
    let kind = rng.one(&ResourceKind::ALL);
    let mut r = res(kind, rng.one(&CODES), rng.one(&["m", "pza", "kg", "Jor"]));
    r.description = rng.one(&["Cable calibre 12", "Tubo conduit", "Peón de albañil", "Renta de grúa"]).into();
    r.user_code = rng.one(&["", "U-1", "U-2"]).into();
    let subkinds: Vec<_> = ResourceSubkind::ALL.into_iter().filter(|x| x.kind() == kind).collect();
    if !subkinds.is_empty() && !rng.maybe(3) {
        r.subkind = Some(rng.one(&subkinds));
    }
    if kind != ResourceKind::Tool && rng.maybe(5) {
        r.is_compound = true;
    }
    let families: Vec<Option<u64>> = c.families.all().iter().map(|f| Some(f.id)).chain([None]).collect();
    r.family = rng.one(&families);
    if takes_supplier(kind) {
        let suppliers: Vec<Option<u64>> = c.suppliers.all().iter().map(|x| Some(x.id)).chain([None]).collect();
        r.supplier = rng.one(&suppliers);
    }
    r.date = rng.one(&[None, Some(day(3)), Some(day(80))]);
    if kind == ResourceKind::Tool && rng.maybe(2) {
        r.set_unit("(%)mo");
    } else {
        let foreign = c.currencies.foreign.is_some() && rng.maybe(3);
        let national = !foreign || rng.maybe(2);
        let p = CapturedPrice {
            national: national.then(|| Money(cost(rng))),
            foreign: foreign.then(|| Money(cost(rng))),
            date: day(rng.pick(300) as u64),
        };
        let without = !r.needs_cost() && rng.maybe(2);
        r.price = (!without).then_some(p);
    }
    if rng.maybe(3) {
        r.formula_national = rng.one(&NATIONAL).0.into();
        r.formula_foreign = rng.one(&FOREIGN).0.into();
    }
    for i in &mut r.indices {
        *i = rng.one(&[None, None, Some(dec!(1.05)), Some(dec!(12.5))]);
    }
    r.weight_kg = rng.one(&[None, Some(dec!(2.75))]);
    r.inegi_index = rng.one(&["", "3.1"]).into();
    r.specs = rng.one(&["", "Según norma\nsegunda línea"]).into();
    r.data = data(rng, kind);
    r
}

/// Llena una obra al azar. Los números internos de dos archivos distintos apuntan a cosas
/// distintas, porque las familias y los proveedores entran en otro orden.
pub fn fill(rng: &mut Rng, s: &mut Session, count: usize) {
    let mut names = ["Eléctrico", "ELECTRICO", "Plomería", "Acabados", "Herrería"].to_vec();
    for _ in 0..2 + rng.pick(3) {
        let name = names.remove(rng.pick(names.len()));
        let id = family(s, None, name);
        for sub in ["Cable", "cáble", "Tubo", "Varios"] {
            if rng.maybe(2) {
                family(s, Some(id), sub);
            }
        }
    }
    let mut names = ["Proveedor A", "PROVEEDOR A", "Ferretera Norte", "Aceros"].to_vec();
    for _ in 0..rng.pick(4) {
        let _ = s.execute(Command::AddSupplier(Box::new(Supplier::new(names.remove(rng.pick(names.len()))))));
    }
    for kind in ResourceKind::ALL {
        if rng.maybe(4) {
            let expression = rng.one(&NATIONAL).0.to_string();
            let _ = s.execute(Command::SetCostFormula { kind, part: CostPart::National, expression });
        }
        if rng.maybe(5) {
            let expression = rng.one(&FOREIGN).0.to_string();
            let _ = s.execute(Command::SetCostFormula { kind, part: CostPart::Foreign, expression });
        }
    }
    for _ in 0..count {
        let r = some_resource(rng, s);
        // Una clave repetida se rechaza: aquí no importa.
        let _ = s.execute(Command::AddResource { resource: Box::new(r), at: now() });
    }
    let ids: Vec<ResourceId> = s.doc().catalog.resources.all().iter().map(|r| r.id).collect();
    for id in ids {
        if rng.maybe(6) {
            s.execute(Command::SetResourceStatus { id, status: ResourceStatus::Inactive, at: now() }).unwrap();
        }
    }
}

/// Monedas al azar, casi siempre compatibles.
pub fn some_project(rng: &mut Rng, name: &str) -> Session {
    let main = rng.one(&["MXN", "MXN", "MXN", "USD"]);
    let national = rng.one(&["MXN", "MXN", "MXN", "MXN", "MXN", "MXN", "EUR"]);
    let foreign = rng.one(&[None, Some("USD"), Some("USD"), Some("EUR")]).filter(|f| *f != national);
    let factor = |rng: &mut Rng, code: &str| {
        if code == main { Decimal::ONE } else { rng.one(&[dec!(0.05), dec!(17.35), dec!(0.0575), dec!(3)]) }
    };
    let n = factor(rng, national);
    let f = foreign.map(|c| (c, factor(rng, c)));
    project(name, main, (national, n), f)
}

/// Un archivo de origen ya guardado, con lo que se lee de él.
pub struct Origin {
    pub path: PathBuf,
    pub name: SourceName,
    pub catalog: Catalog,
    pub rounding: RoundingStrategy,
    pub has_currency: bool,
}

impl Origin {
    pub fn source(&self) -> Source<'_> {
        Source {
            name: &self.name,
            catalog: &self.catalog,
            has_currency: self.has_currency,
            rounding: self.rounding,
            undated: &neodapus_app::sources::ALL_DATED,
            carry: &neodapus_app::carry::NOTHING,
        }
    }

    pub fn id(&self, code: &str) -> ResourceId {
        let all = self.catalog.resources.all();
        all.iter().find(|r| r.code == code).unwrap_or_else(|| panic!("no hay «{code}»")).id
    }

    pub fn pick(&self, code: &str) -> Pick {
        Pick::new(0, self.id(code))
    }
}

/// Guarda el catálogo de `s` como biblioteca y la abre.
pub fn as_library(s: &Session, path: &Path, name: &str) -> Origin {
    let mut catalog = s.doc().catalog.clone();
    // En una biblioteca nada lleva liga.
    let items = catalog.resources.all().iter().map(|r| Resource { origin: None, ..r.clone() }).collect();
    catalog.resources = ResourceCatalog::from_stored(items, Default::default()).unwrap();
    let doc = LibraryDocument { info: LibraryInfo { name: name.into(), description: String::new() }, catalog };
    SqliteLibraryStore.save(path, None, &doc).unwrap();
    open_library(path)
}

pub fn open_library(path: &Path) -> Origin {
    let o = SqliteLibraryStore.open(path).unwrap();
    Origin {
        path: path.into(),
        name: SourceName::Library { file_uid: o.file_uid, name: o.doc.info.name },
        catalog: o.doc.catalog,
        rounding: RoundingStrategy::default(),
        has_currency: true,
    }
}

/// Cambia el precio de algunos recursos de la biblioteca, como al editarla, y la abre otra vez.
pub fn reprice_library(o: &Origin, mut change: impl FnMut(&Resource) -> Option<CapturedPrice>) -> Origin {
    let mut s = Session::open_library(&SqliteLibraryStore, &o.path).unwrap();
    let new: Vec<Resource> =
        s.doc().catalog.resources.all().iter().filter(|r| r.status == ResourceStatus::Active).cloned().collect();
    for r in new {
        let Some(price) = change(&r) else { continue };
        let resource = Box::new(Resource { price: Some(price), ..r });
        s.execute(Command::SetResource { resource, at: now(), origin: PriceChange::Captured }).unwrap();
    }
    s.save_library(&SqliteLibraryStore).unwrap();
    open_library(&o.path)
}

/// Guarda la obra y la abre como origen.
pub fn as_project(s: &mut Session, path: &Path) -> Origin {
    s.save_as(&SqliteStore, path).unwrap();
    open_project(path)
}

pub fn open_project(path: &Path) -> Origin {
    let p = SqliteStore.peek(path).unwrap();
    Origin {
        path: path.into(),
        name: SourceName::Project { name: p.info().name.clone() },
        has_currency: p.currencies().is_some(),
        rounding: p.info().rounding.strategy,
        catalog: p.catalog().clone(),
    }
}

/// Lo que importa de un catálogo para saber si regresó a como estaba.
pub fn content(d: &ProjectDocument) -> (Vec<Resource>, Vec<Family>, Vec<PriceRecord>) {
    let c = &d.catalog;
    (c.resources.all().to_vec(), c.families.all().to_vec(), c.prices.all().cloned().collect())
}
