//! Prueba de la auditoría independiente de M1.2.4 (24/12/2026), llevada al repositorio como
//! regresión. Los resultados esperados son los que escribió la auditoría.
//!
//! Filtros, orden, grupos, buscador, sesiones, referencias dañadas y costos, contra cálculos propios.
#![allow(clippy::all)]

#[path = "revision_base/mod.rs"]
mod base;
use chrono::*;
use neodapus_app::document::ProjectDocument;
use neodapus_app::filters::*;
use neodapus_app::resource_list::*;
use neodapus_app::resource_paste::{Place, Setup};
use neodapus_app::resource_search::*;
use neodapus_app::*;
use neodapus_calc::CostTable;
use neodapus_domain::ResourceColumn as C;
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;
use std::collections::BTreeSet;
/// Abre la vista previa como la ventana. La firma cambió al corregir (D‑127); los casos y los
/// resultados esperados son los de la auditoría, sin tocar.
fn nuevo(
    c: &Catalog,
    list: ResourceList,
    text: &str,
    visible: &[C],
    clicked: Option<C>,
    targets: Vec<ResourceId>,
) -> Option<Setup> {
    Setup::new(c, list, text, Place { visible, clicked, targets, copied: None })
}
struct R(u64);
impl R {
    fn n(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n.max(1)
    }
}
fn llano(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' | 'ö' => 'o',
            'ú' | 'ü' => 'u',
            c => c,
        })
        .collect()
}
fn obra(n: usize) -> ProjectDocument {
    let mut d = demo::demo_document();
    let mut r = R(3);
    let fam: Vec<u64> = d.catalog.families.all().iter().map(|f| f.id).collect();
    for i in 0..n {
        let k = [ResourceKind::Material, ResourceKind::Labor, ResourceKind::Freight][r.n(3)];
        let t =
            ["Cable THW", "cáble desnudo", "Ñandú de ñame", "Tubo 50% \"PG\"", "ÁNGULO 1/4\"", "Cemento_gris", "Nandu"]
                [r.n(7)];
        let mut x = Resource::new(
            format!("{:08x}-0000-4000-8000-{:012x}", i + 900, i),
            k,
            format!("{}-{i}", ["X", "x", "Ñ"][r.n(3)]),
            format!("{t} {i}"),
            ["pza", "m2", "M2"][r.n(3)],
        );
        x.user_code = ["", "u1", "U2"][r.n(3)].into();
        x.family = if r.n(3) == 0 { None } else { Some(fam[r.n(fam.len())]) };
        x.date = (r.n(3) > 0).then(|| NaiveDate::from_ymd_opt(2024 + r.n(3) as i32, 1 + r.n(12) as u32, 1).unwrap());
        if r.n(4) > 0 {
            x.price = Some(CapturedPrice {
                national: (r.n(4) > 0).then(|| Money(Decimal::from(r.n(6)))),
                foreign: Some(Money(Decimal::from(r.n(4)))),
                date: NaiveDate::from_ymd_opt(2025, 1 + r.n(12) as u32, 3).unwrap(),
            });
        }
        if r.n(5) == 0 {
            x.status = ResourceStatus::Inactive;
        }
        x.indices[1] = (r.n(2) == 0).then(|| Decimal::from(r.n(3)));
        d.catalog.resources.add(x).unwrap();
    }
    d
}
#[derive(Clone)]
enum V {
    T(String),
    N(Option<Decimal>),
    D(Option<NaiveDate>),
}
fn dato(d: &ProjectDocument, r: &Resource, c: C) -> V {
    let f = r.family.and_then(|i| d.catalog.families.get(i));
    let p = f.and_then(|f| f.parent).and_then(|i| d.catalog.families.get(i));
    match c {
        C::Code => V::T(r.code.clone()),
        C::Description => V::T(r.description.clone()),
        C::Unit => V::T(r.unit.clone()),
        C::UserCode => V::T(r.user_code.clone()),
        C::Family => V::T(p.or(f).map_or(String::new(), |f| f.name.clone())),
        C::Subfamily => V::T(if p.is_some() { f.unwrap().name.clone() } else { String::new() }),
        C::NationalCost => V::N(r.price.and_then(|p| p.national).map(|m| m.0)),
        C::ForeignCost => V::N(r.price.and_then(|p| p.foreign).map(|m| m.0)),
        C::Index(2) => V::N(r.indices[1]),
        C::Date => V::D(r.date),
        C::PriceDate => V::D(r.price.map(|p| p.date)),
        _ => unreachable!(),
    }
}
fn cumple(v: &V, op: FilterOp, a: &str, b: &str) -> bool {
    use FilterOp::*;
    let f = |x: &str| NaiveDate::parse_from_str(x, "%d/%m/%Y").unwrap();
    match v {
        V::T(t) => {
            let (t, a) = (llano(t), llano(a));
            match op {
                Contains => t.contains(&a),
                NotContains => !t.contains(&a),
                StartsWith => t.starts_with(&a),
                EndsWith => t.ends_with(&a),
                Equals => t == a,
                NotEquals => t != a,
                Empty => t.is_empty(),
                NotEmpty => !t.is_empty(),
                _ => unreachable!(),
            }
        }
        // Antonio, 24/12/2026 20:38 UTC: «Sí, mostrarlos». El que no tiene el dato es distinto.
        V::N(None) | V::D(None) => matches!(op, Empty | NotEquals | NotContains),
        V::N(Some(n)) => num(op, n, &a.parse().unwrap_or_default(), &b.parse().unwrap_or_default()),
        V::D(Some(n)) => {
            if matches!(op, Empty | NotEmpty) {
                op == NotEmpty
            } else {
                num(op, n, &f(a), &f(if b.is_empty() { a } else { b }))
            }
        }
    }
}
fn num<T: PartialOrd>(op: FilterOp, n: &T, a: &T, b: &T) -> bool {
    use FilterOp::*;
    match op {
        Empty => false,
        NotEmpty => true,
        Equals => n == a,
        NotEquals => n != a,
        Greater => n > a,
        GreaterOrEqual => n >= a,
        Less => n < a,
        LessOrEqual => n <= a,
        Between => (n >= a && n <= b) || (n >= b && n <= a),
        _ => unreachable!(),
    }
}
#[test]
fn filtros_y_o() {
    let d = obra(300);
    let costs = CostTable::compute(&d.catalog, d.info.rounding.strategy);
    let cols = [
        C::Code,
        C::Description,
        C::Unit,
        C::UserCode,
        C::Family,
        C::Subfamily,
        C::NationalCost,
        C::ForeignCost,
        C::Index(2),
        C::Date,
        C::PriceDate,
    ];
    let mut r = R(8);
    let mut vistos = 0;
    let foto = format!("{d:?}");
    for ronda in 0..6000 {
        let mut fs = vec![];
        for _ in 0..r.n(4) {
            let c = cols[r.n(cols.len())];
            let ops = operators(&d.catalog, c);
            let op = ops[r.n(ops.len())];
            let val = |r: &mut R| match c {
                C::NationalCost | C::ForeignCost | C::Index(_) => r.n(6).to_string(),
                C::Date | C::PriceDate => format!("{:02}/{:02}/{}", [1, 3][r.n(2)], 1 + r.n(12), 2024 + r.n(3)),
                C::Description => ["cable", "ñ", "n", "50%", "\"", "_", "ángulo", " 1"][r.n(8)].into(),
                C::Unit => ["m2", "PZA"][r.n(2)].into(),
                C::Family => ["Eléctrico", "acero", "o"][r.n(3)].into(),
                _ => ["x", "u1", "1", "Ñ-"][r.n(4)].into(),
            };
            let a = val(&mut r);
            let b = if op == FilterOp::Between { val(&mut r) } else { String::new() };
            let f = ListFilter { column: c, op, value: a, second: b };
            f.check(&[]).unwrap();
            fs.push(f);
        }
        let any = r.n(2) == 0;
        let mut q = ListQuery { filters: fs.clone(), any, ..Default::default() };
        q.sort = (0..r.n(3)).map(|_| (cols[r.n(cols.len())], r.n(2) == 0)).collect();
        if r.n(2) == 0 {
            q.group = vec![[GroupBy::Kind, GroupBy::Family, GroupBy::Subfamily][r.n(3)]];
        }
        let Ok(v) = std::panic::catch_unwind(|| build(&d.catalog, &costs, ResourceList::All, &q, None)) else {
            panic!("cierra: {:?}", q.sort)
        };
        let mios: BTreeSet<u64> = d
            .catalog
            .resources
            .all()
            .iter()
            .filter(|x| {
                let mut it = fs.iter().map(|f| cumple(&dato(&d, x, f.column), f.op, &f.value, &f.second));
                fs.is_empty() || if any { it.any(|b| b) } else { it.all(|b| b) }
            })
            .map(|x| x.id.0)
            .collect();
        let ve: BTreeSet<u64> = v.ids.iter().map(|i| i.0).collect();
        assert_eq!(ve, mios, "ronda {ronda} any={any} {fs:?}");
        vistos += ve.len();
        // orden: cada par vecino, dentro de su grupo, va en orden según los datos
        if q.group.is_empty()
            && let Some((c, asc)) = q.sort.first().copied()
        {
            for w in v.ids.windows(2) {
                let (x, y) = (d.catalog.resources.get(w[0]).unwrap(), d.catalog.resources.get(w[1]).unwrap());
                let o = match (dato(&d, x, c), dato(&d, y, c)) {
                    (V::N(a), V::N(b)) => a.cmp(&b),
                    (V::D(a), V::D(b)) => a.cmp(&b),
                    _ => continue,
                };
                assert!(
                    o == std::cmp::Ordering::Equal
                        || o == if asc { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater },
                    "orden"
                );
            }
        }
    }
    assert_eq!(foto, format!("{d:?}"));
    println!("6000 consultas, {vistos} renglones");
}
#[test]
fn buscador() {
    let d = obra(300);
    let costs = CostTable::compute(&d.catalog, d.info.rounding.strategy);
    let mut r = R(4);
    let mut n = 0;
    for _ in 0..6000 {
        let q = ResourceQuery {
            text: ["cable", "ñandú", "nandu", "50% pg", "\"", "tubo 1", "  ", "x-1", "u1 u2", "CÁBLE desnudo", "ñ"]
                [r.n(11)]
            .into(),
            field: SearchField::ALL[r.n(4)],
            at_start: r.n(2) == 0,
            any_word: r.n(2) == 0,
            kind: [None, Some(ResourceKind::Labor)][r.n(2)],
            subkind: None,
            family: FamilyFilter::All,
            inactive: r.n(2) == 0,
        };
        let pal: Vec<String> = llano(&q.text).split_whitespace().map(String::from).collect();
        let mios: BTreeSet<u64> = d
            .catalog
            .resources
            .all()
            .iter()
            .filter(|x| {
                (q.inactive || x.status == ResourceStatus::Active)
                    && x.status != ResourceStatus::Merged
                    && q.kind.is_none_or(|k| k == x.kind)
            })
            .filter(|x| {
                let t: Vec<String> = match q.field {
                    SearchField::Description => vec![llano(&x.description)],
                    SearchField::Code => vec![llano(&x.code)],
                    SearchField::CodeAndDescription => vec![llano(&x.code), llano(&x.description)],
                    SearchField::UserCode => vec![llano(&x.user_code)],
                };
                let tiene = |p: &String| t.iter().any(|y| y.contains(p.as_str()));
                let ini = |p: &String| t.iter().any(|y| y.starts_with(p.as_str()));
                pal.is_empty()
                    || match (q.any_word, q.at_start) {
                        (true, true) => pal.iter().any(ini),
                        (true, false) => pal.iter().any(tiene),
                        (false, true) => ini(&pal[0]) && pal[1..].iter().all(tiene),
                        (false, false) => pal.iter().all(tiene),
                    }
            })
            .map(|x| x.id.0)
            .collect();
        let ve: BTreeSet<u64> = search(&d.catalog, &costs, &q, &[(C::Code, true)]).iter().map(|i| i.0).collect();
        assert_eq!(ve, mios, "{q:?}");
        n += ve.len();
    }
    println!("6000 búsquedas, {n} resultados");
}
#[test]
fn dos_sesiones() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("d.neodapus");
    let mut s = Session::from_document(demo::demo_document(), None);
    s.save_as(&SqliteStore, &p).unwrap();
    let orig = std::fs::read(&p).unwrap();
    let l = ResourceList::Kind(ResourceKind::Material);
    let pega = |s: &Session| {
        let v = vec![C::Code];
        let x = nuevo(&s.doc().catalog, l, "Clave\tCosto nacional\nMAT-003\t7", &v, None, vec![]).unwrap();
        neodapus_app::resource_paste::plan(&s.doc().catalog, &x, Utc::now(), Utc::now().date_naive()).command.unwrap()
    };
    let cosas: Vec<(&str, Box<dyn Fn(&Session) -> Command>)> = vec![
        ("agregar familia", Box::new(|_| Command::AddFamily { parent: None, name: "Z".into() })),
        (
            "eliminar familia",
            Box::new(|s| {
                families::remove(
                    &s.doc().catalog,
                    s.doc().catalog.families.find(None, "Acero").unwrap(),
                    None,
                    Utc::now(),
                )
                .unwrap()
            }),
        ),
        (
            "columnas",
            Box::new(move |s| {
                let mut c = s.doc().resource_columns.of(l);
                c[0].visible = false;
                Command::SetResourceColumns { list: l, columns: c }
            }),
        ),
        ("pegar", Box::new(pega)),
        (
            "copiar",
            Box::new(|s| {
                resources::duplicate(&s.doc().catalog, &[s.doc().catalog.resources.all()[0].id], Utc::now()).unwrap()
            }),
        ),
    ];
    let mut n = 0;
    for (a, f) in &cosas {
        for (b, g) in &cosas {
            std::fs::write(&p, &orig).unwrap();
            let mut x = Session::open(&SqliteStore, &p).unwrap();
            let mut y = Session::open(&SqliteStore, &p).unwrap();
            let c = f(&x);
            x.execute(c).unwrap();
            let c = g(&y);
            y.execute(c).unwrap();
            x.save(&SqliteStore).unwrap();
            let bytes = std::fs::read(&p).unwrap();
            let mio = y.doc().clone();
            let e = y.save(&SqliteStore);
            assert!(e.is_err(), "{a} y luego {b}: se guardó encima");
            assert!(std::fs::read(&p).unwrap() == bytes && y.doc() == &mio && y.is_dirty());
            n += 1;
        }
    }
    println!("{n} choques rechazados sin cambiar el archivo");
}
#[test]
fn costo_pegado_con_formulas() {
    // MAT-005 = 14.20; fórmula general de materiales «costo * 1.1» y particular en MAT-006
    let mut d = demo::demo_document();
    let tc = d.catalog.currencies.foreign.as_ref().unwrap().factor;
    let mut s = Session::from_document(d.clone(), None);
    let f = |c: &str| d.catalog.resources.find_code(ResourceKind::Material, c).unwrap();
    let (a, b) = (f("MAT-005"), f("MAT-006"));
    let mut r = d.catalog.resources.get(b).unwrap().clone();
    r.formula_national = "costo * 2".into();
    d.catalog.replace_resource(r).unwrap();
    let _ = &mut s;
    let l = ResourceList::Kind(ResourceKind::Material);
    let x = nuevo(
        &d.catalog,
        l,
        "Clave\tCosto nacional\tCosto extranjero\nMAT-005\t100.333\t\nMAT-006\t10.005\t3",
        &[C::Code],
        None,
        vec![],
    )
    .unwrap();
    neodapus_app::resource_paste::plan(&d.catalog, &x, Utc::now(), Utc::now().date_naive())
        .command
        .unwrap()
        .apply(&mut d)
        .unwrap();
    let t = CostTable::compute(&d.catalog, d.info.rounding.strategy);
    let v = |i| {
        let c = t.get(i).unwrap();
        (c.base.clone().unwrap().0, c.final_cost.clone().unwrap().0)
    };
    assert_eq!(v(a), (Decimal::new(100333, 3), Decimal::new(100333, 3)));
    let e = Decimal::from(3) / tc;
    assert_eq!(v(b), (Decimal::new(10005, 3) + e, Decimal::new(20010, 3) + e));
}
#[test]
fn subfamilias_iguales_en_dos_familias() {
    let mut d = demo::demo_document();
    let c = &mut d.catalog.families;
    let (e, a) = (c.find(None, "Eléctrico").unwrap(), c.find(None, "Acero").unwrap());
    let (x, y) = (c.add(Some(e), "Varios").unwrap(), c.add(Some(a), "varios").unwrap());
    assert!(
        c.add(Some(e), "VARIOS").is_err()
            && c.add(None, "eléctrico ").is_err()
            && c.add(Some(x), "tercer nivel").is_err()
            && c.add(None, "  ").is_err()
            && c.add(None, &"x".repeat(81)).is_err()
    );
    let _ = y;
}
#[test]
fn familia_inexistente_en_el_archivo() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("f.neodapus");
    SqliteStore.save(&p, &demo::demo_document()).unwrap();
    let sql = "PRAGMA foreign_keys=OFF; UPDATE resource SET family_id=999 WHERE code='MAT-003';";
    // Sin las funciones del programa, SQLite no deja cambiar el recurso.
    let e = rusqlite::Connection::open(&p).unwrap().execute_batch(sql).unwrap_err().to_string();
    assert!(e.contains("neodapus_norm"), "{e}");
    SqliteStore.load(&p).unwrap();
    // Con ellas sí, y entonces la obra dañada no se abre.
    base::outside(&p).execute_batch(sql).unwrap();
    assert!(SqliteStore.load(&p).is_err());
}
