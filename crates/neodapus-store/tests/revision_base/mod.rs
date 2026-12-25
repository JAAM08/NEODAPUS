//! Ayudas de las pruebas de la revisión aparte de M1.2.5, escritas sin partir de las otras.
#![allow(dead_code)]
pub use chrono::{DateTime, NaiveDate, Utc};
pub use neodapus_app::command::{Command, Effect};
pub use neodapus_app::quotes::*;
pub use neodapus_app::resources::{CellField, set_cell};
pub use neodapus_app::{ProjectStore, Session};
pub use neodapus_domain::*;
pub use neodapus_store::SqliteStore;
pub use rust_decimal::Decimal;
pub use std::str::FromStr;

pub const NAT: CostPart = CostPart::National;
pub const EXT: CostPart = CostPart::Foreign;

pub fn d(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}
pub fn f(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, day).unwrap()
}
pub fn hoy() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()
}
pub fn ya() -> DateTime<Utc> {
    DateTime::from_timestamp(1_797_000_000, 0).unwrap()
}

pub struct Obra {
    pub s: Session,
    pub dir: tempfile::TempDir,
}

impl Obra {
    /// En pesos; `usd` = con dólares a 20 (factor 0.05).
    pub fn nueva(usd: bool) -> Self {
        let s = Session::new_project(ProjectInfo { name: "Revisión".into(), ..ProjectInfo::default() });
        let mut o = Self { s, dir: tempfile::tempdir().unwrap() };
        if usd {
            o.moneda(Some(("USD", "0.05"))).unwrap();
        }
        o
    }
    pub fn c(&self) -> &Catalog {
        &self.s.doc().catalog
    }
    pub fn haz(&mut self, c: Command) -> Result<Effect, String> {
        self.s.execute(c).map_err(|e| e.to_string())
    }
    pub fn moneda(&mut self, x: Option<(&str, &str)>) -> Result<Effect, String> {
        let set = CurrencySet { foreign: x.map(|(c, t)| Currency::described(c, d(t))), ..self.c().currencies.clone() };
        self.haz(Command::SetCurrencies { set: Box::new(set), keep_amounts: true })
    }
    pub fn recurso(&mut self, clave: &str, unidad: &str, nac: Option<&str>, ext: Option<&str>) -> ResourceId {
        let mut r = Resource::new(neodapus_app::ids::new_uid(), ResourceKind::Material, clave, "Algo", unidad);
        r.price =
            Some(CapturedPrice { national: nac.map(|x| Money(d(x))), foreign: ext.map(|x| Money(d(x))), date: f(1) });
        self.haz(Command::AddResource { resource: Box::new(r), at: ya() }).unwrap().resources[0]
    }
    pub fn unidad(&mut self, r: ResourceId, u: &str) -> Result<Effect, String> {
        let c = set_cell(self.c(), r, CellField::Unit, u, ya(), hoy()).map_err(|e| format!("{e:?}"))?;
        self.haz(c.expect("cambia"))
    }
    pub fn costo(&mut self, r: ResourceId, campo: CellField, x: &str) -> Result<Effect, String> {
        let c = set_cell(self.c(), r, campo, x, ya(), hoy()).map_err(|e| format!("{e:?}"))?;
        self.haz(c.expect("cambia"))
    }
    pub fn proveedor(&mut self, n: &str) -> u64 {
        self.haz(Command::AddSupplier(Box::new(Supplier::new(n)))).unwrap().supplier.unwrap()
    }
    pub fn cotiza(&mut self, s: u64, fecha: NaiveDate, m: CostPart, l: Vec<QuoteLine>) -> u64 {
        let q = Quote {
            id: 0,
            supplier: s,
            date: fecha,
            valid_until: None,
            folio: String::new(),
            currency: m,
            default_tax_mode: TaxMode::Without,
            default_tax_rate: None,
            voided: false,
            notes: String::new(),
        };
        self.haz(Command::AddQuote { quote: Box::new(q), lines: l }).unwrap().quote.unwrap()
    }
    pub fn renglon1(&self, q: u64) -> u64 {
        self.c().lines_of(q)[0].id
    }
    pub fn aplica(&mut self, l: u64, o: Option<OtherPart>) -> Result<Effect, String> {
        let rows = preview_apply(self.s.doc(), &[(l, o)], hoy());
        let items: Vec<_> = rows.iter().filter_map(|r| r.item(true)).collect();
        if items.is_empty() {
            return Err(rows.first().and_then(|r| r.problem.clone()).unwrap_or("falta contestar".into()));
        }
        self.haz(Command::ApplyQuotes { items, today: hoy(), at: ya() })
    }
    pub fn precio(&self, r: ResourceId) -> (Option<Decimal>, Option<Decimal>) {
        let p = self.c().resources.get(r).unwrap().price;
        (p.and_then(|p| p.national).map(|m| m.0), p.and_then(|p| p.foreign).map(|m| m.0))
    }
    pub fn u(&self, r: ResourceId) -> String {
        self.c().resources.get(r).unwrap().unit.clone()
    }
    pub fn ruta(&self) -> std::path::PathBuf {
        self.dir.path().join("obra.neodapus")
    }
    pub fn guarda(&mut self) -> Result<(), String> {
        let p = self.ruta();
        if self.s.path().is_none() {
            self.s.save_as(&SqliteStore, &p).map_err(|e| e.to_string())
        } else {
            self.s.save(&SqliteStore).map(drop).map_err(|e| e.to_string())
        }
    }
    /// Guarda, cierra y vuelve a abrir: ya no se deshace nada de antes.
    pub fn guarda_y_abre(&mut self) {
        self.guarda().unwrap();
        self.s = Session::open(&SqliteStore, &self.ruta()).unwrap();
    }
    pub fn deshaz_todo(&mut self) -> Vec<String> {
        let mut dicho = Vec::new();
        while self.s.history().can_undo() {
            let (que, e) = self.s.undo().unwrap_or_else(|e| panic!("se atoró: {e}"));
            dicho.extend(e.notices.into_iter().map(|n| format!("{que}: {n}")));
        }
        dicho
    }
    pub fn rehaz_todo(&mut self) -> Vec<String> {
        let mut dicho = Vec::new();
        while self.s.history().can_redo() {
            let (que, e) = self.s.redo().unwrap_or_else(|e| panic!("se atoró: {e}"));
            dicho.extend(e.notices.into_iter().map(|n| format!("{que}: {n}")));
        }
        dicho
    }
}

pub fn renglon(r: ResourceId, precio: &str, unidad: &str, trae: &str, iva: Option<&str>) -> QuoteLine {
    QuoteLine {
        id: 0,
        quote: 0,
        resource: r,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: unidad.into(),
        original_price: Money(d(precio)),
        tax_mode: if iva.is_some() { TaxMode::Included } else { TaxMode::Without },
        tax_rate: iva.map(d),
        unit_factor: d(trae),
        net_price: None,
        comparable_price: None,
    }
}

/// Una conexión ajena al programa, con la función que usan sus índices.
pub fn outside(p: &std::path::Path) -> rusqlite::Connection {
    let db = rusqlite::Connection::open(p).unwrap();
    db.create_scalar_function("neodapus_norm", 1, rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC, |c| {
        Ok(norm_v1(&c.get::<String>(0)?))
    })
    .unwrap();
    db
}
