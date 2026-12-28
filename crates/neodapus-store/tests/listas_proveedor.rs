//! Columna, filtro y grupo por proveedor, y «sin precio reciente» (M1.2.5, H‑16 y §6.4):
//! al azar contra una consulta hecha aparte, y pegar con la columna a la vista.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Days, NaiveDate, Utc};
use neodapus_app::ProjectDocument;
use neodapus_app::resource_list::{
    GroupBy, ListQuery, ListRow, OldPrices, StatusFilter, SupplierFilter, build, cell_value, supplier_name,
};
use neodapus_app::resource_paste::{Copied, Place, Setup, Target, plan, to_tsv};
use neodapus_app::resources::CellField;
use neodapus_calc::CostTable;
use neodapus_domain::ResourceColumn as C;
use neodapus_domain::*;

const MATERIALS: ResourceList = ResourceList::Kind(ResourceKind::Material);

struct Rng(u64);
impl Rng {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % n
    }
}

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 25).unwrap()
}

fn costs(d: &ProjectDocument) -> CostTable {
    CostTable::compute(&d.catalog, RoundingStrategy::HalfAwayFromZero)
}

/// Lo que se sabe de cada recurso al armarlo, sin preguntarle al programa.
type Known = BTreeMap<ResourceId, (Option<&'static str>, Option<i64>)>;

const NAMES: [&str; 4] = ["Ferretería Ñu", "aceros 10", "Aceros 9", "Eléctrica Bajío"];

/// Trescientos materiales con proveedor y edad de precio al azar, o sin ellos.
fn site(rng: &mut Rng) -> (ProjectDocument, Known, Vec<u64>) {
    let mut d = ProjectDocument { catalog: Catalog::default(), ..neodapus_app::demo::demo_document() };
    d.catalog.currencies = neodapus_app::demo::demo_document().catalog.currencies;
    let ids: Vec<u64> = NAMES.iter().map(|n| d.catalog.add_supplier(Supplier::new(*n)).unwrap()).collect();
    let last = d.catalog.suppliers.get(ids[3]).unwrap().clone();
    d.catalog.set_supplier(Supplier { active: false, ..last }).unwrap();
    let mut known = Known::new();
    for i in 0..300 {
        let s = rng.pick(NAMES.len() + 1);
        // En los límites: 0, 29, 30, 31, 90 y 91 días, y uno con fecha de mañana.
        let age = [None, Some(0), Some(29), Some(30), Some(31), Some(90), Some(91), Some(-1), Some(4000)][rng.pick(9)];
        let price = age.map(|a: i64| CapturedPrice {
            national: Some(Money::new(rust_decimal::Decimal::from(10 + i))),
            foreign: None,
            date: if a < 0 { today() + Days::new(1) } else { today() - Days::new(a as u64) },
        });
        let mut r = Resource::new(
            format!("00000000-0000-4000-9000-{i:012x}"),
            ResourceKind::Material,
            format!("M-{i}"),
            "Material",
            "pza",
        );
        r.supplier = ids.get(s).copied();
        r.price = price;
        if rng.pick(5) == 0 {
            r.status = ResourceStatus::Inactive;
        }
        let id = d.catalog.add_resource(r, Utc::now(), neodapus_calc::costing(d.info.rounding.strategy)).unwrap();
        known.insert(id, (NAMES.get(s).copied(), age));
    }
    (d, known, ids)
}

#[test]
fn supplier_and_old_prices_match_a_separate_query() {
    let mut rng = Rng(25);
    let (d, known, ids) = site(&mut rng);
    let costs = costs(&d);
    let mut found = 0;
    for round in 0..600 {
        let supplier = [SupplierFilter::All, SupplierFilter::None, SupplierFilter::One(ids[rng.pick(4)])][rng.pick(3)];
        let days = [None, Some(0), Some(29), Some(30), Some(90), Some(36_500)][rng.pick(6)];
        let group = [&[][..], &[GroupBy::Supplier], &[GroupBy::Kind, GroupBy::Supplier]][rng.pick(3)].to_vec();
        let q = ListQuery {
            supplier,
            old_prices: days.map(|days| OldPrices { days, today: today() }),
            status: [StatusFilter::All, StatusFilter::Active][rng.pick(2)],
            sort: vec![([C::Supplier, C::Code, C::PriceDate][rng.pick(3)], rng.pick(2) == 0)],
            group: group.clone(),
            ..ListQuery::default()
        };
        let name = |id: &ResourceId| known[id].0;
        let wanted = |id: &ResourceId| {
            let (who, age) = known[id];
            let who = match supplier {
                SupplierFilter::All => true,
                SupplierFilter::None => who.is_none(),
                SupplierFilter::One(x) => who == Some(NAMES[ids.iter().position(|i| *i == x).unwrap()]),
            };
            let old = days.is_none_or(|n| age.is_none_or(|a| a > i64::from(n)));
            let active = d.catalog.resources.get(*id).unwrap().status == ResourceStatus::Active;
            who && old && (q.status == StatusFilter::All || active)
        };
        let expected: BTreeSet<ResourceId> = known.keys().filter(|id| wanted(id)).copied().collect();
        let v = build(&d.catalog, &costs, ResourceList::All, &q, None);
        let shown: BTreeSet<ResourceId> = v.ids.iter().copied().collect();
        assert_eq!((shown.len(), v.matching), (v.ids.len(), expected.len()), "vuelta {round}");
        assert_eq!(shown, expected, "vuelta {round}: {q:?}");
        found += shown.len();
        // Cada recurso queda bajo el título que le toca, y los sin precio, al final.
        let (mut top, mut supplier_title, mut without) = (String::new(), String::new(), false);
        for row in &v.rows {
            match row {
                ListRow::Group { by: GroupBy::OldPrices, label, depth, .. } => {
                    assert_eq!(*depth, 0);
                    assert!(!without, "«Sin precio» es el último");
                    without = label == "Sin precio";
                    top = label.clone();
                }
                ListRow::Group { by: GroupBy::Supplier, label, .. } => supplier_title = label.clone(),
                ListRow::Group { .. } => {}
                ListRow::Item(id) => {
                    if let Some(n) = days {
                        let title = if known[id].1.is_none() {
                            "Sin precio".into()
                        } else {
                            format!("Precio de más de {n} {}", if n == 1 { "día" } else { "días" })
                        };
                        assert_eq!(top, title);
                    }
                    if group.contains(&GroupBy::Supplier) {
                        assert_eq!(supplier_title, name(id).unwrap_or("Sin proveedor"));
                    }
                }
            }
        }
        // Ordenada por proveedor, en el orden en que los leería una persona.
        if q.sort[0].0 == C::Supplier && group.is_empty() && days.is_none() {
            let place = |id: &ResourceId| {
                ["", "Aceros 9", "aceros 10", "Eléctrica Bajío", "Ferretería Ñu"]
                    .iter()
                    .position(|n| *n == name(id).unwrap_or(""))
                    .unwrap()
            };
            let order: Vec<usize> = v.ids.iter().map(place).collect();
            let mut sorted = order.clone();
            sorted.sort_unstable();
            if !q.sort[0].1 {
                sorted.reverse();
            }
            assert_eq!(order, sorted, "vuelta {round}");
        }
    }
    assert!(found > 20_000, "{found}");
}

#[test]
fn the_days_are_a_whole_number_and_empty_removes_the_filter() {
    let read = |t: &str| OldPrices::read(t, today());
    assert_eq!(read("  "), Ok(None));
    assert_eq!(read(" 90 ").unwrap().unwrap().label(), "Precio de más de 90 días");
    assert_eq!(read("1").unwrap().unwrap().label(), "Precio de más de 1 día");
    for bad in ["-1", "1.5", "abc", "36501", "99999999999"] {
        assert!(read(bad).is_err(), "{bad}");
    }
    let mut q = ListQuery { supplier: SupplierFilter::None, ..ListQuery::default() };
    assert!(q.is_filtered());
    q.old_prices = read("90").unwrap();
    q.clear_filters();
    assert_eq!(q, ListQuery::default());
}

/// El recurso que se edita sigue a la vista cuando su precio ya es de hoy, y su título no
/// dice que sea viejo.
#[test]
fn the_edited_resource_does_not_vanish_when_its_price_is_updated() {
    let mut rng = Rng(3);
    let (d, known, _) = site(&mut rng);
    let recent = *known.iter().find(|(_, (_, age))| *age == Some(0)).unwrap().0;
    let old = Some(OldPrices { days: 30, today: today() });
    let q = ListQuery { old_prices: old, ..ListQuery::default() };
    let v = build(&d.catalog, &costs(&d), MATERIALS, &q, Some(recent));
    let at = v.rows.iter().position(|r| *r == ListRow::Item(recent)).unwrap();
    assert!(matches!(&v.rows[at - 1], ListRow::Group { label, count: 1, .. } if label == "Precio reciente"));
}

/// Con la columna Proveedor a la vista, pegar nunca lo cambia y lo dice; lo demás entra
/// en su lugar.
#[test]
fn pasting_with_the_supplier_column_in_sight_never_changes_it() {
    let mut rng = Rng(7);
    let (d, _, _) = site(&mut rng);
    let costs = costs(&d);
    let ids: Vec<ResourceId> = d.catalog.resources.all().iter().map(|r| r.id).collect();
    let suppliers = |d: &ProjectDocument| -> Vec<(ResourceId, String)> {
        let name = |r: &Resource| supplier_name(&d.catalog, r.supplier).to_string();
        d.catalog.resources.all().iter().map(|r| (r.id, name(r))).collect()
    };
    for round in 0..200 {
        // La columna en cualquier lugar, después de la clave.
        let mut view = vec![C::Code, C::Description, C::Unit, C::NationalCost, C::PriceDate];
        view.insert(1 + rng.pick(5), C::Supplier);
        let header = rng.pick(2) == 0;
        let few: Vec<ResourceId> =
            (0..5).map(|_| ids[rng.pick(ids.len())]).collect::<BTreeSet<_>>().into_iter().collect();
        let text = to_tsv(&d.catalog, &costs, &view, &few, header);
        // En la hoja se cambian los proveedores y las descripciones.
        let at = view.iter().position(|c| *c == C::Supplier).unwrap();
        let what = view.iter().position(|c| *c == C::Description).unwrap();
        let text: Vec<String> = text
            .lines()
            .enumerate()
            .map(|(i, l)| {
                let mut cells: Vec<String> = l.split('\t').map(str::to_string).collect();
                if i > 0 || !header {
                    cells[at] = "Otro proveedor".into();
                    cells[what] = format!("Nueva {i}");
                }
                cells.join("\t")
            })
            .collect();
        let text = text.join("\n");
        let copied = Copied {
            text: text.clone(),
            columns: view.clone(),
            currencies: d.catalog.currencies.clone(),
            fields: Vec::new(),
            with_header: header,
        };
        let place = Place { visible: &view, clicked: Some(C::Code), targets: few.clone(), copied: Some(&copied) };
        let s = Setup::new(&d.catalog, MATERIALS, &text, place).unwrap();
        assert_eq!(s.columns[at], Target::Ignore, "vuelta {round}: {:?}", s.columns);
        assert_eq!(s.columns[what], Target::Cell(CellField::Description));
        let mut after = d.clone();
        let p = plan(&d.catalog, &s, Utc::now(), today());
        p.command
            .clone()
            .unwrap_or_else(|| panic!("vuelta {round}: {:?} {:?}", s.check(), s.notes()))
            .apply(&mut after)
            .unwrap();
        assert_eq!(suppliers(&after), suppliers(&d), "vuelta {round}");
        for id in &few {
            let (a, b) = (after.catalog.resources.get(*id).unwrap(), d.catalog.resources.get(*id).unwrap());
            assert!(a.description.starts_with("Nueva") && (a.price, &a.unit) == (b.price, &b.unit), "vuelta {round}");
        }
        // Escrito por alguien más, sin lo que NEODAPUS recuerda de su copia, también lo dice.
        let place = Place { visible: &view, clicked: Some(C::Code), targets: few, copied: None };
        let s = Setup::new(&d.catalog, MATERIALS, &text, place).unwrap();
        assert!(s.notes().iter().any(|n| n.to_lowercase().contains("proveedor»")), "vuelta {round}: {:?}", s.notes());
    }
    // La columna se copia con su nombre y se busca en ella.
    let r = d.catalog.resources.all().iter().find(|r| r.supplier.is_some()).unwrap();
    let text = to_tsv(&d.catalog, &costs, &[C::Code, C::Supplier], &[r.id], true);
    let name = supplier_name(&d.catalog, r.supplier);
    assert_eq!(text, format!("Clave\tProveedor\n{}\t{name}", r.code));
    assert_eq!(cell_value(&d.catalog, &costs, r, C::Supplier), neodapus_app::filters::CellValue::Text(name.into()));
}
