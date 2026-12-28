//! Lo que trajo M1.2.4, mezclado al azar en una misma obra: editar celdas, familias,
//! columnas, pegar, copiar, activar, eliminar, guardar, reabrir, deshacer y rehacer.
//!
//! Después de cada paso se compara con una lista llevada aparte, recurso por recurso: solo
//! cambia lo que se pidió. Ningún costo ni moneda cambia por reacomodar, buscar o guardar.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::command::Command;
use neodapus_app::filters::{FilterOp, ListFilter};
use neodapus_app::resource_list::{ListQuery, build};
use neodapus_app::resource_paste::{Place, Setup, plan};
use neodapus_app::resources::{CellField, duplicate, removal_plan, set_active, set_cell};
use neodapus_app::{AppError, Session, demo, families};
use neodapus_domain::{ResourceColumn as C, *};
use neodapus_store::SqliteStore;

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
}
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}

struct Rng(u64);
impl Rng {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % n.max(1)
    }
}

/// Lo que se cuida de cada recurso: clave, descripción, unidad, familia, costo y estado.
#[derive(Clone, Debug, PartialEq)]
struct Card {
    code: String,
    description: String,
    unit: String,
    family: Option<u64>,
    price: Option<(Option<Money>, Option<Money>)>,
    status: ResourceStatus,
}

type Cards = BTreeMap<ResourceId, Card>;

fn cards(s: &Session) -> Cards {
    let card = |r: &Resource| Card {
        code: r.code.clone(),
        description: r.description.clone(),
        unit: r.unit.clone(),
        family: r.family,
        price: r.price.map(|p| (p.national, p.foreign)),
        status: r.status,
    };
    s.doc().catalog.resources.all().iter().map(|r| (r.id, card(r))).collect()
}

/// Los que no están en `touched` tienen que quedar idénticos, y no puede faltar ni sobrar nadie.
fn only(before: &Cards, after: &Cards, touched: &[ResourceId], what: &str) {
    for (id, card) in before {
        if !touched.contains(id) {
            assert_eq!(after.get(id), Some(card), "{what}: cambió un recurso que no se tocó");
        }
    }
}

fn step(s: &mut Session, rng: &mut Rng, n: usize) -> bool {
    let before = cards(s);
    let ids: Vec<ResourceId> = before.keys().copied().collect();
    let some: Vec<ResourceId> = (0..1 + rng.pick(4)).map(|_| ids[rng.pick(ids.len())]).collect();
    let one = some[0];
    let catalog = &s.doc().catalog;
    let fams: Vec<u64> = catalog.families.all().iter().map(|f| f.id).collect();
    let fam = |rng: &mut Rng| fams.get(rng.pick(fams.len() + 1)).copied();
    let direct = s.totals().direct_cost;
    match rng.pick(11) {
        // Una celda: solo ese recurso y solo ese dato.
        0 | 1 => {
            let amount = format!("{}.{:02}", 1 + rng.pick(5000), rng.pick(100));
            let (field, text) = match rng.pick(3) {
                0 => (CellField::Description, format!("Texto {n}")),
                1 => (CellField::National, amount.clone()),
                _ => (CellField::Foreign, amount.clone()),
            };
            let Ok(cmd) = set_cell(catalog, one, field, &text, now(), today()) else { return false };
            let Some(cmd) = cmd else { return false };
            s.execute(cmd).unwrap();
            let after = cards(s);
            only(&before, &after, &[one], "celda");
            let mut hope = before[&one].clone();
            let money = Some(Money(amount.parse().unwrap()));
            let (nat, ext) = hope.price.unwrap_or((None, None));
            match field {
                CellField::Description => hope.description = text,
                CellField::National => hope.price = Some((money, ext)),
                _ => hope.price = Some((nat, money)),
            }
            assert_eq!(after[&one], hope, "solo ese dato");
        }
        // Familias: solo cambia la familia de los que estaban ahí.
        2 => {
            let name = format!("Familia {}", rng.pick(12));
            let cmd = Command::AddFamily { parent: fam(rng), name };
            match s.execute(cmd) {
                Ok(_) => assert_eq!(cards(s), before),
                Err(AppError::Domain(_)) => return false,
                Err(e) => panic!("{e}"),
            }
        }
        3 => {
            let to = fam(rng);
            let Some(cmd) = families::assign(catalog, &some, to, now()) else { return false };
            s.execute(cmd).unwrap();
            let mut hope = before.clone();
            some.iter().for_each(|id| hope.get_mut(id).unwrap().family = to);
            assert_eq!(cards(s), hope, "cambiar la familia no toca nada más");
        }
        4 | 5 => {
            let (Some(x), Some(y)) = (fam(rng), fam(rng)) else { return false };
            let merging = rng.pick(2) == 0;
            let cmd = if merging {
                families::merge(catalog, x, y, now())
            } else {
                families::remove(catalog, x, Some(y), now())
            };
            let Ok(cmd) = cmd else { return false };
            let subs: Vec<u64> = catalog.families.children(Some(x)).iter().map(|f| f.id).collect();
            s.execute(cmd).unwrap();
            let after = cards(s);
            for (id, card) in &before {
                let inside = card.family.is_some_and(|f| f == x || subs.contains(&f));
                let mut now = after[id].clone();
                if inside {
                    let f = now.family.expect("nadie se queda sin familia");
                    let of = s.doc().catalog.families.get(f).expect("la familia existe");
                    assert!(f == y || of.parent == Some(y) || subs.contains(&f), "va a la elegida");
                    now.family = card.family;
                }
                assert_eq!(&now, card, "fusionar o eliminar una familia no toca nada más");
            }
            assert_eq!(after.len(), before.len(), "ningún recurso se pierde");
        }
        // Columnas: ningún recurso cambia.
        6 => {
            let list = ResourceList::all().nth(rng.pick(ResourceList::all().count())).unwrap();
            let mut columns = s.doc().resource_columns.of(list);
            let (a, b) = (rng.pick(columns.len()), rng.pick(columns.len()));
            columns.swap(a, b);
            if columns[a].column.can_hide() {
                columns[a].visible = !columns[a].visible;
            }
            if s.execute(Command::SetResourceColumns { list, columns }).is_err() {
                return false;
            }
            assert_eq!(cards(s), before, "las columnas no tocan los datos");
        }
        // Pegar por clave con un renglón vacío y uno malo en medio.
        7 | 8 => {
            let materials: Vec<&Resource> = catalog.resources.of_kind(ResourceKind::Material).collect();
            let (a, b) = (materials[rng.pick(materials.len())], materials[rng.pick(materials.len())]);
            if a.id == b.id || a.unit.starts_with("(%)") || b.unit.starts_with("(%)") {
                return false;
            }
            let (x, y) = (1 + rng.pick(900), 1 + rng.pick(900));
            let text = format!("Clave\tCosto MXN\n{}\t{x}\n\t\n{}\tN/A\n{}\t{y}.5\n", a.code, a.code, b.code);
            let columns: Vec<C> = ResourceColumn::ALL.into_iter().collect();
            let place = Place { visible: &columns, clicked: None, targets: vec![], copied: None };
            let set = Setup::new(catalog, ResourceList::Kind(ResourceKind::Material), &text, place).unwrap();
            assert_eq!(set.check(), Ok(()));
            let p = plan(catalog, &set, now(), today());
            assert_eq!(p.rejected(), 1, "solo el N/A");
            let (a, b) = (a.id, b.id);
            let Some(cmd) = p.command else { return false };
            s.execute(cmd).unwrap();
            let money = |t: String| Some(Money(t.parse().unwrap()));
            let mut hope = before.clone();
            for (id, m) in [(a, money(x.to_string())), (b, money(format!("{y}.5")))] {
                let c = hope.get_mut(&id).unwrap();
                c.price = Some((m, c.price.and_then(|p| p.1)));
            }
            assert_eq!(cards(s), hope, "cada importe en su recurso, en pesos");
        }
        // Copiar, activar y desactivar, eliminar: solo los elegidos.
        9 => {
            if rng.pick(3) == 0 {
                let Some(cmd) = duplicate(catalog, &some, now()) else { return false };
                let e = s.execute(cmd).unwrap();
                let after = cards(s);
                only(&before, &after, &[], "copiar");
                for id in &e.resources {
                    let c = &after[id];
                    assert!(before.values().any(|o| o.price == c.price && o.unit == c.unit && o.family == c.family));
                    let kind = |i: &ResourceId| s.doc().catalog.resources.get(*i).map(|r| r.kind);
                    assert!(before.iter().all(|(i, o)| o.code != c.code || kind(i) != kind(id)), "clave nueva");
                }
            } else {
                let on = rng.pick(2) == 0;
                let Some(cmd) = set_active(catalog, &some, on, now()) else { return false };
                s.execute(cmd).unwrap();
                let after = cards(s);
                only(&before, &after, &some, "activar");
                for id in &some {
                    let same = Card { status: before[id].status, ..after[id].clone() };
                    assert_eq!(same, before[id], "solo el estado");
                }
            }
        }
        _ => {
            let p = removal_plan(s.doc(), s.usage(), &some[..1]);
            let Some(cmd) = p.command(true, now()) else { return false };
            s.execute(cmd).unwrap();
            only(&before, &cards(s), &some[..1], "eliminar");
        }
    }
    s.doc().catalog.check().unwrap();
    assert_eq!(s.totals().direct_cost, direct, "los catálogos no mueven el costo directo en M1.2");
    true
}

/// Sin guardar en medio, deshacer todo regresa la obra exacta y rehacer la deja igual.
#[test]
fn everything_undoes_and_redoes_exactly() {
    let mut steps = 0;
    for round in 0..120_u64 {
        let mut rng = Rng(round * 7919 + 1);
        let mut s = Session::from_document(demo::demo_document(), None);
        let start = s.doc().clone();
        let done = (0..40).filter(|n| step(&mut s, &mut rng, *n)).count();
        let end = s.doc().clone();
        (0..done).for_each(|_| drop(s.undo().unwrap()));
        assert!(same(s.doc(), &start), "vuelta {round}: deshacer");
        (0..done).for_each(|_| drop(s.redo().unwrap()));
        assert!(same(s.doc(), &end), "vuelta {round}: rehacer");
        steps += done;
    }
    assert!(steps > 2_500, "{steps} pasos con efecto");
}

/// Los contadores internos de identificadores no regresan: así no se repite uno ya usado.
fn same(a: &neodapus_app::ProjectDocument, b: &neodapus_app::ProjectDocument) -> bool {
    a.catalog.resources.all() == b.catalog.resources.all()
        && a.catalog.families.all() == b.catalog.families.all()
        && a.catalog.resources.all().iter().all(|r| a.catalog.prices.of(r.id) == b.catalog.prices.of(r.id))
        && a.resource_columns == b.resource_columns
        && a.budget == b.budget
}

/// Guardando al azar: el archivo dice siempre lo mismo que la pantalla.
#[test]
fn everything_saves_and_opens_the_same() {
    let dir = tempfile::tempdir().unwrap();
    for round in 0..25_u64 {
        let mut rng = Rng(round * 104_729 + 3);
        let path = dir.path().join(format!("{round}.neodapus"));
        let mut s = Session::from_document(demo::demo_document(), None);
        s.save_as(&SqliteStore, &path).unwrap();
        for n in 0..40 {
            step(&mut s, &mut rng, n);
            if rng.pick(4) == 0 {
                let _ = s.undo();
            }
            if rng.pick(6) == 0 {
                s.save(&SqliteStore).unwrap();
                let again = Session::open(&SqliteStore, &path).unwrap();
                assert_eq!(again.doc(), s.doc(), "vuelta {round}, paso {n}");
                assert!(again.notices().is_empty());
                if rng.pick(2) == 0 {
                    s = again;
                }
            }
        }
    }
}

/// Buscar, filtrar, ordenar y agrupar solo leen: la obra queda idéntica y la lista enseña
/// cada recurso una vez como máximo.
#[test]
fn looking_changes_nothing() {
    let mut rng = Rng(77);
    let mut s = Session::from_document(demo::demo_document(), None);
    for n in 0..60 {
        step(&mut s, &mut rng, n);
    }
    let before = s.doc().clone();
    for _ in 0..3_000 {
        let list = ResourceList::all().nth(rng.pick(ResourceList::all().count())).unwrap();
        let mut q = ListQuery::initial(list);
        let column = |rng: &mut Rng| C::ALL.into_iter().nth(rng.pick(C::ALL.into_iter().count())).unwrap();
        for _ in 0..rng.pick(3) {
            let c = column(&mut rng);
            let ops = neodapus_app::resource_list::operators(&before.catalog, c);
            let op: FilterOp = ops[rng.pick(ops.len())];
            q.filters.push(ListFilter { column: c, op, value: "1".into(), second: "5000".into() });
        }
        q.any = rng.pick(2) == 0;
        q.sort = (0..rng.pick(3)).map(|_| (column(&mut rng), rng.pick(2) == 0)).collect();
        let v = build(&s.doc().catalog, s.costs(), list, &q, None);
        let mut ids = v.ids.clone();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), v.ids.len(), "ninguno sale dos veces");
    }
    assert_eq!(s.doc(), &before);
}
