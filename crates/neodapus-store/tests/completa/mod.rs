//! Una obra que trae de todo lo de M1.2 (`docs/PLAN_M1.2.9.md`, paso 2): tres monedas,
//! fórmulas, familias, proveedores, cotizaciones aplicadas, homologados, documentos, campos,
//! recursos ligados a una biblioteca y dos versiones congeladas. Y un cambio de cada
//! operación de `DISEÑO_M1.2.md` §9.2.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use neodapus_app::attachments::{plan_add, read_new, verify};
use neodapus_app::command::Command;
use neodapus_app::purge::{Marks, unused};
use neodapus_app::quotes::{OtherPart, preview_apply};
use neodapus_app::resource_paste::{Place, Setup, plan};
use neodapus_app::task::Control;
use neodapus_app::transfer::Pick;
use neodapus_app::{
    ProjectDocument, Session, catalog_fields, compare, demo, families, fields, merge, transfer, versions,
};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteStore};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use crate::copia_datos::{self as data, Origin, now};

pub fn today() -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(2026, 12, 29).unwrap()
}

/// Un PDF de mentira de ese tamaño, distinto para cada semilla.
pub fn pdf(seed: u64, len: usize) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    while out.len() < len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.extend_from_slice(&x.to_le_bytes());
    }
    out.truncate(len);
    out
}

/// El comando que agrega un documento, leído del disco como lo hace el programa.
pub fn document(s: &Session, owner: AttachmentOwner, name: &str, bytes: &[u8]) -> Command {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(name);
    std::fs::write(&file, bytes).unwrap();
    let new = read_new(&file, &Control::new()).unwrap();
    let plan = plan_add(&s.doc().catalog, owner, &new, now(), &Control::new()).unwrap();
    Command::AddAttachments(vec![plan.attachment])
}

pub fn quote(supplier: u64, currency: CostPart, date: chrono::NaiveDate) -> Quote {
    Quote {
        id: 0,
        supplier,
        folio: "C-1".into(),
        date,
        valid_until: None,
        currency,
        default_tax_mode: TaxMode::Without,
        default_tax_rate: None,
        voided: false,
        notes: String::new(),
    }
}

pub fn line(resource: ResourceId, price: Decimal, unit: &str, factor: Decimal, rate: Option<Decimal>) -> QuoteLine {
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
        net_price: None,
        comparable_price: None,
    }
}

pub struct World {
    pub s: Session,
    pub dir: tempfile::TempDir,
    pub library: Origin,
}

impl World {
    pub fn c(&self) -> &Catalog {
        &self.s.doc().catalog
    }
    pub fn id(&self, kind: K, code: &str) -> ResourceId {
        self.c().resources.find_code(kind, code).unwrap_or_else(|| panic!("falta «{code}»"))
    }
    pub fn mat(&self, code: &str) -> ResourceId {
        self.id(K::Material, code)
    }
    pub fn get(&self, id: ResourceId) -> &Resource {
        self.c().resources.get(id).unwrap()
    }
    pub fn field(&self, name: &str) -> &ResourceField {
        self.c().fields.all().iter().find(|f| f.name == name).unwrap_or_else(|| panic!("falta el campo «{name}»"))
    }
    pub fn supplier(&self, name: &str) -> &Supplier {
        self.c().suppliers.all().iter().find(|x| x.name == name).unwrap_or_else(|| panic!("falta «{name}»"))
    }
    /// La cotización con ese folio.
    pub fn quote(&self, folio: &str) -> u64 {
        self.c().quotes.all().iter().find(|q| q.folio == folio).unwrap_or_else(|| panic!("falta «{folio}»")).id
    }
    pub fn run(&mut self, c: Command) -> neodapus_app::command::Effect {
        let what = c.label();
        self.s.execute(c).unwrap_or_else(|e| panic!("{what}: {e}"))
    }
    pub fn apply(&self, line: u64) -> Command {
        let rows = preview_apply(self.s.doc(), &[(line, Some(OtherPart::Keep))], today());
        let items = rows.iter().filter_map(|r| r.item(true)).collect::<Vec<_>>();
        assert!(!items.is_empty(), "{rows:?}");
        Command::ApplyQuotes { items, today: today(), at: now() }
    }
    pub fn save(&mut self) {
        self.s.save(&SqliteStore).unwrap();
    }
    pub fn path(&self) -> &Path {
        self.s.path().unwrap()
    }

    /// La biblioteca de cuatro materiales, uno con documento y campo.
    fn library(dir: &Path) -> Origin {
        let mut l = data::project("L", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
        let conductors = data::family(&mut l, None, "Conductores");
        let copper = data::family(&mut l, Some(conductors), "Cobre");
        for (i, code) in ["BIB-1", "BIB-2", "BIB-3", "BIB-4"].into_iter().enumerate() {
            let p = data::price(Some(Decimal::from(20 + i as i64)), (i == 2).then_some(dec!(3)), 40);
            data::add(&mut l, Resource { price: Some(p), family: Some(copper), ..data::res(K::Material, code, "m") });
        }
        l.execute(Command::AddCatalogField(Box::new(ResourceField::new(None, "Calibre", ResourceFieldKind::Number))))
            .unwrap();
        let (id, field) = (l.doc().catalog.resources.all()[1].id, l.doc().catalog.fields.all()[0].id);
        let items = vec![FieldEntry { resource: id, field, value: Some(ResourceValue::Number(dec!(12))) }];
        l.execute(Command::SetCatalogValues { items, at: now() }).unwrap();
        let add = document(&l, AttachmentOwner::Resource(id), "ficha.pdf", &pdf(77, 9_000));
        l.execute(add).unwrap();
        data::as_library(&l, &dir.join("maestra.neodapuslib"), "Maestra")
    }

    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let library = Self::library(dir.path());
        let mut w = Self { s: Session::from_document(demo::demo_document(), None), dir, library };
        w.fill();
        let path = w.dir.path().join("obra.neodapus");
        w.s.save_as(&SqliteStore, &path).unwrap();
        // Se abre otra vez: lo que la armó no se puede deshacer.
        w.s = Session::open(&SqliteStore, &path).unwrap();
        w
    }

    fn fill(&mut self) {
        let foreign = Some(Currency::described("USD", dec!(0.05)));
        let set = CurrencySet { foreign, ..self.c().currencies.clone() };
        self.run(Command::SetCurrencies { set: Box::new(set), keep_amounts: true });
        let formula =
            |part, expression: &str| Command::SetCostFormula { kind: K::Material, part, expression: expression.into() };
        self.run(formula(CostPart::National, "costo * indice1"));
        self.run(formula(CostPart::Foreign, "costo + 1"));
        for (parent, name) in [(None, "X-Eléctrico"), (Some("X-Eléctrico"), "Cable"), (None, "Vieja"), (None, "Vacía")]
        {
            let parent = parent.map(|p| self.c().families.find(None, p).unwrap());
            self.run(Command::AddFamily { parent, name: name.into() });
        }
        let old = self.c().families.find(None, "Vieja");
        let node = self.s.doc().budget.roots()[0];
        // Lo propio de estas pruebas, además de lo que trae la obra de demostración.
        for (code, unit, national, foreign) in [
            ("X-CABLE", "m", Some(dec!(10)), None),
            ("X-CABLE-B", "m", Some(dec!(11.5)), None),
            ("X-CABLE-C", "m", Some(dec!(12)), None),
            ("X-DOS", "pza", Some(dec!(100)), Some(dec!(5))),
            ("X-SOBRA", "pza", Some(dec!(7)), None),
            ("X-SOBRA-2", "pza", Some(dec!(8)), None),
            ("X-FICHA", "kg", Some(dec!(33.333333333333)), None),
            ("X-FUERA", "kg", Some(dec!(40)), None),
        ] {
            let mut r =
                Resource { price: Some(data::price(national, foreign, 20)), ..data::res(K::Material, code, unit) };
            r.indices[0] = Some(dec!(1.1));
            r.family = old.filter(|_| code.starts_with("X-CABLE"));
            data::add(&mut self.s, r);
        }
        for name in ["Proveedor A", "Proveedor B", "Sin nada"] {
            self.run(Command::AddSupplier(Box::new(Supplier::new(name))));
        }
        let (a, b) = (self.supplier("Proveedor A").id, self.supplier("Proveedor B").id);
        let (cable, dos) = (self.mat("X-CABLE"), self.mat("X-DOS"));
        // APLICADA ya dio precio; LIBRE no; POR-APLICAR espera.
        for (folio, supplier, part, lines) in [
            ("APLICADA", a, CostPart::National, vec![line(cable, dec!(1160), "caja", dec!(100), Some(dec!(16)))]),
            ("LIBRE", b, CostPart::National, vec![line(cable, dec!(9.8), "m", dec!(1), None)]),
            ("POR-APLICAR", a, CostPart::Foreign, vec![line(dos, dec!(6), "pza", dec!(1), None)]),
        ] {
            let q = Quote { folio: folio.into(), ..quote(supplier, part, today()) };
            self.run(Command::AddQuote { quote: Box::new(q), lines });
        }
        let applied = self.c().lines_of(self.quote("APLICADA"))[0].id;
        let apply = self.apply(applied);
        self.run(apply);
        for (name, kind, expression) in [
            ("Peso útil", ResourceFieldKind::Number, ""),
            ("Lote", ResourceFieldKind::Text, ""),
            ("Doble", ResourceFieldKind::Formula, "[Peso útil] * 2 + [ Peso útil ]"),
        ] {
            let f = ResourceField { expression: expression.into(), ..ResourceField::new(None, name, kind) };
            self.run(Command::AddCatalogField(Box::new(f)));
        }
        let (weight, brand) = (self.field("Peso útil").id, self.field("Lote").id);
        let ficha = self.mat("X-FICHA");
        let entry = |resource, field, v| FieldEntry { resource, field, value: Some(v) };
        let items = vec![
            entry(cable, weight, ResourceValue::Number(dec!(2.5))),
            entry(ficha, weight, ResourceValue::Number(dec!(7))),
            entry(ficha, brand, ResourceValue::Text("Ñandú «1/2\"»".into())),
        ];
        self.run(Command::SetCatalogValues { items, at: now() });
        for (owner, name, seed) in [
            (AttachmentOwner::Resource(ficha), "plano.pdf", 1),
            (AttachmentOwner::Quote(self.quote("LIBRE")), "cotización.pdf", 2),
            (AttachmentOwner::Supplier(a), "constancia.pdf", 3),
        ] {
            let add = document(&self.s, owner, name, &pdf(seed, 5_000 + seed as usize));
            self.run(add);
        }
        // X-CABLE-C ya está homologado en X-CABLE-B; BIB-1 ya se copió.
        let (kept, gone) = (self.mat("X-CABLE-B"), self.mat("X-CABLE-C"));
        let join = self.join(kept, &[gone]);
        self.run(join);
        let copy = self.copy(&["BIB-1"]);
        self.run(copy);
        // Campos de la hoja con valor, y dos versiones congeladas que los traen.
        let (add, field) = fields::add_field(&self.s.doc().sheet, "Zona", CustomFieldKind::Text).unwrap();
        self.run(add);
        let value = fields::set_value(&self.s.doc().sheet, node, field, "Planta alta").unwrap();
        self.run(value);
        for (kind, name) in [(VersionKind::Tender, "Concurso"), (VersionKind::Contract, "Contrato")] {
            let at = today().and_hms_opt(10, 0, 0).unwrap();
            let v = versions::snapshot(self.s.doc(), kind, name, "Con notas", at).unwrap();
            self.run(v);
            let id = self.s.doc().versions.all().last().unwrap().id;
            self.run(Command::FreezeVersion { id, frozen: true });
        }
    }

    pub fn join(&self, target: ResourceId, sources: &[ResourceId]) -> Command {
        let s = &self.s;
        let v = merge::preview(s.doc(), s.usage(), s.costs(), target, sources, today()).unwrap();
        v.command(&sources.iter().copied().collect(), now()).unwrap_or_else(|| panic!("{:?}", v.block))
    }
    pub fn copy(&self, codes: &[&str]) -> Command {
        let picks: Vec<Pick> = codes.iter().map(|c| self.library.pick(c)).collect();
        transfer::command(self.s.doc(), true, &[self.library.source()], &picks, true, now()).unwrap()
    }
    /// Cambia BIB-1 en la biblioteca y arma lo que lo trae a la obra.
    pub fn update(&self) -> Command {
        let mut l = Session::open_library(&SqliteLibraryStore, &self.library.path).unwrap();
        let old = l.doc().catalog.resources.get(self.library.id("BIB-1")).unwrap().clone();
        let new = Resource {
            description: "Otra descripción".into(),
            price: Some(data::price(Some(dec!(31)), None, 90)),
            ..old
        };
        l.execute(Command::SetResource { resource: Box::new(new), at: now(), origin: PriceChange::Captured }).unwrap();
        l.save_library(&SqliteLibraryStore).unwrap();
        let o = data::open_library(&self.library.path);
        let rows = compare::linked(self.s.doc(), &o.source());
        let data = compare::Datum::ALL.into_iter().collect::<BTreeSet<_>>();
        let choice = rows.iter().map(|r| (r.target, data.clone())).collect();
        compare::command(self.s.doc(), &o.source(), &rows, &choice, &compare::Answers::new(), true, now()).unwrap()
    }
    pub fn paste(&self, text: &str) -> Command {
        let columns: Vec<_> = ResourceColumn::ALL.into_iter().collect();
        let place = Place { visible: &columns, clicked: None, targets: vec![], copied: None };
        let set = Setup::new(self.c(), ResourceList::Kind(K::Material), text, place).unwrap();
        set.check().unwrap();
        plan(self.c(), &set, now(), today()).command.unwrap()
    }
    /// Cambia un recurso.
    pub fn change(&self, code: &str, f: impl FnOnce(&mut Resource)) -> Command {
        let mut r = self.get(self.mat(code)).clone();
        f(&mut r);
        Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }
    }
}

pub type Change = fn(&World) -> Command;

/// Un cambio de cada operación de §9.2, sobre la obra de [`World::new`].
pub const CHANGES: &[(&str, Change)] = &[
    ("agregar recurso", |_| Command::AddResource {
        resource: Box::new(Resource {
            price: Some(data::price(Some(dec!(3)), Some(dec!(1)), 50)),
            ..data::res(K::Labor, "X-NUEVO", "jor")
        }),
        at: now(),
    }),
    ("editar la ficha", |w| {
        w.change("X-CABLE", |r| (r.description, r.specs) = ("Otro texto".into(), "Dos\nrenglones".into()))
    }),
    ("cambiar la clave", |w| w.change("X-FICHA", |r| r.code = "X-OTRA".into())),
    ("cambiar el precio", |w| w.change("X-DOS", |r| r.price = Some(data::price(Some(dec!(99)), Some(dec!(4)), 200)))),
    ("quitar el precio", |w| Command::SetResource {
        resource: Box::new(Resource { price: None, is_compound: true, ..w.get(w.mat("X-DOS")).clone() }),
        at: now(),
        origin: PriceChange::Captured,
    }),
    ("convertir de tipo", |w| Command::ConvertResource {
        id: w.mat("X-FUERA"),
        kind: K::Equipment,
        subkind: Some(ResourceSubkind::EquipmentRental),
        at: now(),
    }),
    ("desactivar", |w| Command::SetResourceStatus {
        id: w.mat("X-CABLE"),
        status: ResourceStatus::Inactive,
        at: now(),
    }),
    ("eliminar", |w| Command::RemoveResource { id: w.mat("X-SOBRA") }),
    ("agregar familia", |_| Command::AddFamily { parent: None, name: "Hidráulico".into() }),
    ("renombrar familia", |w| {
        families::rename(w.c(), w.c().families.find(None, "Vieja").unwrap(), "Renombrada").unwrap().unwrap()
    }),
    ("eliminar familia", |w| {
        let find = |n| w.c().families.find(None, n);
        families::remove(w.c(), find("Vieja").unwrap(), find("X-Eléctrico"), now()).unwrap()
    }),
    ("juntar familias", |w| {
        let find = |n| w.c().families.find(None, n).unwrap();
        families::merge(w.c(), find("Vieja"), find("X-Eléctrico"), now()).unwrap()
    }),
    ("cambiar de familia", |w| {
        families::assign(w.c(), &[w.mat("X-DOS"), w.mat("X-CABLE")], w.c().families.find(None, "Vacía"), now()).unwrap()
    }),
    ("monedas", |w| {
        let foreign = Some(Currency::described("USD", dec!(0.0575)));
        Command::SetCurrencies {
            set: Box::new(CurrencySet { foreign, ..w.c().currencies.clone() }),
            keep_amounts: true,
        }
    }),
    ("fórmula de costo", |_| Command::SetCostFormula {
        kind: K::Material,
        part: CostPart::National,
        expression: "redondear(costo * indice1 * 1.05, 2)".into(),
    }),
    ("agregar proveedor", |_| Command::AddSupplier(Box::new(Supplier::new("Proveedor C")))),
    ("cambiar proveedor", |w| {
        Command::SetSupplier(Box::new(Supplier {
            active: false,
            city: "León".into(),
            ..w.supplier("Proveedor A").clone()
        }))
    }),
    ("eliminar proveedor", |w| Command::RemoveSupplier { id: w.supplier("Sin nada").id }),
    ("agregar cotización", |w| Command::AddQuote {
        quote: Box::new(Quote {
            folio: "NUEVA".into(),
            ..quote(w.supplier("Proveedor B").id, CostPart::National, today())
        }),
        lines: vec![
            line(w.mat("X-DOS"), dec!(95), "pza", dec!(1), None),
            line(w.mat("X-FICHA"), dec!(30), "kg", dec!(1), None),
        ],
    }),
    ("cambiar cotización", |w| {
        let q = w.c().quotes.get(w.quote("LIBRE")).unwrap().clone();
        Command::SetQuote {
            quote: Box::new(Quote { folio: "OTRO FOLIO".into(), notes: "Por teléfono".into(), ..q }),
            keep_amounts: true,
        }
    }),
    ("cambiar renglones", |w| {
        let q = w.quote("LIBRE");
        let l = w.c().lines_of(q)[0].clone();
        Command::PutQuoteLines {
            quote: q,
            lines: vec![
                QuoteLine { original_price: Money(dec!(9.1)), ..l },
                line(w.mat("X-DOS"), dec!(80), "pza", dec!(1), None),
            ],
        }
    }),
    ("quitar renglón", |w| {
        let q = w.quote("LIBRE");
        Command::RemoveQuoteLines { quote: q, ids: vec![w.c().lines_of(q)[0].id] }
    }),
    ("anular cotización", |w| Command::VoidQuote { id: w.quote("APLICADA") }),
    ("eliminar cotización con documento", |w| Command::RemoveQuote { id: w.quote("LIBRE") }),
    ("aplicar cotización", |w| w.apply(w.c().lines_of(w.quote("POR-APLICAR"))[0].id)),
    ("nota del historial", |w| {
        let id = w.mat("X-CABLE");
        Command::SetPriceNote {
            resource: id,
            record: w.c().prices.of(id).unwrap().records().len() - 1,
            note: "Nota nueva".into(),
        }
    }),
    ("homologar", |w| w.join(w.mat("X-CABLE-B"), &[w.mat("X-CABLE")])),
    ("revertir homologación", |w| merge::revert_command(w.c(), w.mat("X-CABLE-C"), now()).unwrap()),
    ("depurar", |w| {
        let all = unused(w.s.doc(), w.s.usage());
        let mut m = Marks::default();
        m.all(&all, &[w.mat("X-SOBRA"), w.mat("X-SOBRA-2")]);
        m.set(&all, w.mat("X-FICHA"), true);
        assert_eq!(m.counts(), (2, 1), "dos se eliminan y el que tiene documento se desactiva");
        m.command(now()).unwrap()
    }),
    ("copiar de la biblioteca", |w| w.copy(&["BIB-2", "BIB-3"])),
    ("actualizar desde la biblioteca", |w| w.update()),
    ("pegar", |w| {
        let _ = w;
        w.paste("Clave\tDescripción\tUnidad\tCosto MXN\nX-DOS\tPegado\tpza\t120.5\nX-PEGADO\tNuevo de Excel\tpza\t45\n")
    }),
    ("agregar campo", |_| {
        Command::AddCatalogField(Box::new(ResourceField::new(Some(K::Material), "Color", ResourceFieldKind::Text)))
    }),
    ("renombrar campo", |w| Command::SetCatalogField {
        field: Box::new(ResourceField { name: "Peso neto".into(), ..w.field("Peso útil").clone() }),
        confirmed: true,
    }),
    ("eliminar campo con valores", |w| Command::RemoveCatalogField { id: w.field("Lote").id }),
    ("valores de un campo", |w| {
        let ids = [w.mat("X-CABLE"), w.mat("X-FICHA"), w.mat("X-DOS")];
        let items =
            catalog_fields::assign(w.c(), &ids, w.field("Peso útil").id, Some(ResourceValue::Number(dec!(4)))).items;
        assert_eq!(items.len(), 3);
        Command::SetCatalogValues { items, at: now() }
    }),
    ("agregar documentos", |w| {
        // Dos a la vez y de dueños distintos: se deshacen juntos.
        let one =
            |code, name, seed| match document(&w.s, AttachmentOwner::Resource(w.mat(code)), name, &pdf(seed, 70_000)) {
                Command::AddAttachments(v) => v,
                _ => unreachable!(),
            };
        Command::AddAttachments([one("X-CABLE", "otro.pdf", 9), one("X-DOS", "dos.pdf", 10)].concat())
    }),
    ("quitar documentos", |w| {
        let ids: Vec<u64> = w.c().attachments.all().iter().map(|a| a.id).take(2).collect();
        assert_eq!(ids.len(), 2);
        Command::RemoveAttachments { ids }
    }),
    ("describir documento", |w| Command::DescribeAttachment {
        id: w.c().attachments.all()[0].id,
        text: "Plano firmado".into(),
    }),
    ("columnas de una lista", |w| {
        let list = ResourceList::Kind(K::Material);
        let mut columns = w.s.doc().resource_columns.of(list);
        let last = columns.len() - 1;
        columns.swap(1, last);
        let i = columns.iter().rposition(|c| c.column.can_hide()).unwrap();
        columns[i].visible = !columns[i].visible;
        Command::SetResourceColumns { list, columns }
    }),
];

/// Lo que la obra dice hoy, sin lo que solo es registro de lo que pasó: las fechas de último
/// cambio, el historial y las homologaciones ya cerradas. Los documentos, por su contenido.
#[derive(Clone, Debug, PartialEq)]
pub struct Living {
    resources: Vec<Resource>,
    rest: Vec<String>,
    documents: BTreeMap<u64, (AttachmentOwner, String, String, String)>,
}

pub fn living(d: &ProjectDocument) -> Living {
    let c = &d.catalog;
    let merged = |r: &Resource| c.merges.live_of_source(r.id).map(|m| (m.target, r.id));
    Living {
        resources: c.resources.all().iter().map(|r| Resource { updated: None, ..r.clone() }).collect(),
        rest: vec![
            format!("{:?}", c.currencies),
            format!("{:?}", c.formulas),
            format!("{:?}", c.families.all()),
            format!("{:?}", c.suppliers.all()),
            format!("{:?}", c.quotes.all()),
            format!("{:?}", c.quote_lines.all()),
            format!("{:?}", c.fields.all()),
            format!("{:?}", c.resources.all().iter().filter_map(merged).collect::<Vec<_>>()),
            format!("{:?}", d.resource_columns),
            format!("{:?}", (&d.info, &d.budget, &d.sheet, &d.versions)),
        ],
        documents: c
            .attachments
            .all()
            .iter()
            .map(|a| (a.id, (a.owner, a.file_name.clone(), a.hash.clone(), a.description.clone())))
            .collect(),
    }
}

/// Lo que al deshacer se queda porque el archivo lo protege: cotizaciones y recursos agregados
/// después que ya son parte del historial. Regresan anuladas o inactivos (RN‑42 y RN‑45), y la
/// familia de uno que se quedó también se queda (RN‑20).
/// Los quita de `now` para poder comparar lo demás, y dice cuántos eran.
pub fn without_protected(now: &ProjectDocument, then: &ProjectDocument) -> (ProjectDocument, usize) {
    let (mut d, old) = (now.clone(), &then.catalog);
    let quotes: Vec<u64> =
        d.catalog.quotes.all().iter().map(|q| q.id).filter(|id| old.quotes.get(*id).is_none()).collect();
    assert!(quotes.iter().all(|id| d.catalog.quotes.get(*id).unwrap().voided), "se queda anulada");
    let extra = |r: &&Resource| old.resources.get(r.id).is_none();
    let resources: Vec<Resource> = d.catalog.resources.all().iter().filter(extra).cloned().collect();
    assert!(resources.iter().all(|r| r.status != ResourceStatus::Active), "se queda inactivo");
    let lines: Vec<QuoteLine> = d.catalog.quote_lines.all().to_vec();
    let items = |keep: &dyn Fn(&QuoteLine) -> bool| lines.iter().filter(|l| keep(l)).cloned().collect::<Vec<_>>();
    d.catalog.quote_lines = Table::from_stored(items(&|l| !quotes.contains(&l.quote))).unwrap();
    let kept = d.catalog.quotes.all().iter().filter(|q| !quotes.contains(&q.id)).cloned().collect();
    d.catalog.quotes = Table::from_stored(kept).unwrap();
    let gone: BTreeSet<ResourceId> = resources.iter().map(|r| r.id).collect();
    let kept = d.catalog.resources.all().iter().filter(|r| !gone.contains(&r.id)).cloned().collect();
    d.catalog.resources = ResourceCatalog::from_stored(kept, Default::default()).unwrap();
    let used: BTreeSet<u64> = resources.iter().filter_map(|r| r.family).collect();
    let parent = |id: u64| now.catalog.families.get(id).and_then(|f| f.parent);
    let spare =
        |f: &&Family| old.families.get(f.id).is_none() && used.iter().any(|u| *u == f.id || parent(*u) == Some(f.id));
    let spare: BTreeSet<u64> = now.catalog.families.all().iter().filter(spare).map(|f| f.id).collect();
    let kept = now.catalog.families.all().iter().filter(|f| !spare.contains(&f.id)).cloned().collect();
    d.catalog.families = FamilyTree::from_stored(kept).unwrap();
    (d, quotes.len() + resources.len() + spare.len())
}

/// La obra con las claves de `then` en esos recursos: los que al deshacer regresaron con otra.
pub fn with_codes_of(d: &mut ProjectDocument, ids: &BTreeSet<ResourceId>, then: &ProjectDocument) {
    let old = |r: &Resource| then.catalog.resources.get(r.id).filter(|_| ids.contains(&r.id)).map(|r| r.code.clone());
    let all =
        d.catalog.resources.all().iter().map(|r| Resource { code: old(r).unwrap_or(r.code.clone()), ..r.clone() });
    d.catalog.resources = ResourceCatalog::from_stored(all.collect(), Default::default()).unwrap();
}

/// Compara y dice qué es distinto.
pub fn same(a: &Living, b: &Living, what: &str) {
    for r in &a.resources {
        let other = b.resources.iter().find(|x| x.id == r.id);
        assert_eq!(Some(r), other, "{what}");
    }
    assert_eq!(a.resources.len(), b.resources.len(), "{what}");
    for (x, y) in a.rest.iter().zip(&b.rest) {
        assert_eq!(x, y, "{what}");
    }
    assert_eq!(a.documents, b.documents, "{what}");
}

/// Los recursos que regresan traen su id, su `uid` y sus referencias, y el archivo no tiene
/// una sola llave suelta. Se revisa con otra conexión, sin el programa.
pub fn check_file(path: &Path, what: &str) {
    let db = rusqlite::Connection::open(path).unwrap();
    let loose: i64 = db.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r.get(0)).unwrap();
    assert_eq!(loose, 0, "{what}: referencias sueltas");
    let ok: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
    assert_eq!(ok, "ok", "{what}");
}

type Rows = Vec<Vec<(String, String)>>;

/// Todas las tablas del archivo, leídas con SQL y no con el programa.
fn tables(path: &Path) -> BTreeMap<String, Rows> {
    use rusqlite::types::Value;
    let db = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let text = |col: &str, t: String| match t.parse::<Decimal>() {
        // 1.5 y 1.50 son el mismo número.
        Ok(n) if ["cost_n", "cost_f", "index", "weight"].iter().any(|c| col.starts_with(c)) => {
            n.normalize().to_string()
        }
        _ => t,
    };
    let sql = "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
               AND name NOT IN ('app_meta', 'resource_column')";
    let mut names = db.prepare(sql).unwrap();
    let names: Vec<String> = names.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    let rows = |name: &String| -> Rows {
        let mut q = db.prepare(&format!("SELECT * FROM \"{name}\"")).unwrap();
        let cols: Vec<String> = q.column_names().map(String::from).collect();
        let one = |r: &rusqlite::Row<'_>| {
            let cell = |i: usize| match r.get::<_, Value>(i).unwrap() {
                Value::Text(t) => text(&cols[i], t),
                Value::Blob(b) => format!("{} bytes, {}", b.len(), digest(&b)),
                other => format!("{other:?}"),
            };
            Ok((0..cols.len()).map(|i| (cols[i].clone(), cell(i))).collect::<Vec<_>>())
        };
        let mut all: Rows = q.query_map([], one).unwrap().map(Result::unwrap).collect();
        all.sort();
        all
    };
    names.iter().map(|n| (n.clone(), rows(n))).collect()
}

fn digest(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, x| (h ^ u64::from(*x)).wrapping_mul(0x100_0000_01b3))
}

/// Guardar solo lo que cambió deja lo mismo que escribir la obra completa en otro archivo.
/// Viene de la revisión aparte de M1.2.8, y aquí se compara con todas las tablas.
fn as_a_full_write(mut s: Session, path: &Path, what: &str) {
    let dir = tempfile::tempdir().unwrap();
    let full = dir.path().join("completa.neodapus");
    s.save_as(&SqliteStore, &full).unwrap();
    let (kept, whole) = (tables(path), tables(&full));
    assert!(kept.keys().eq(whole.keys()) && kept.len() > 20, "{what}: {:?}", kept.keys());
    for (name, rows) in &kept {
        let extra: Vec<_> = rows.iter().filter(|r| !whole[name].contains(r)).take(1).collect();
        let lost: Vec<_> = whole[name].iter().filter(|r| !rows.contains(r)).take(1).collect();
        assert!(*rows == whole[name], "{what}: tabla {name}: de más {extra:?}; de menos {lost:?}");
    }
}

/// Guarda; el archivo dice lo mismo que la pantalla y abre igual, sin correcciones.
pub fn save_and_check(s: &mut Session, what: &str) {
    s.save(&SqliteStore).unwrap_or_else(|e| panic!("{what}: {e}"));
    let path = s.path().unwrap().to_path_buf();
    let again = Session::open(&SqliteStore, &path).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(again.doc() == s.doc(), "{what}: el archivo no dice lo mismo");
    assert!(again.notices().is_empty(), "{what}: {:?}", again.notices());
    for a in again.doc().catalog.attachments.all() {
        verify(a, &Control::new()).unwrap_or_else(|e| panic!("{what}, {}: {e:?}", a.file_name));
    }
    again.doc().catalog.check().unwrap_or_else(|e| panic!("{what}: {e}"));
    check_file(&path, what);
    as_a_full_write(again, &path, what);
}
