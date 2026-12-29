//! «Depurar catálogo»: qué se puede eliminar, qué solo desactivar, y que nada se marque solo
//! (RN‑47; `docs/PLAN_M1.2.7.md`, sección 8).

mod copia_datos;

use std::collections::BTreeMap;
use std::sync::Arc;

use copia_datos::*;
use neodapus_app::command::Command;
use neodapus_app::merge;
use neodapus_app::purge::{Marks, Unused, unused};
use neodapus_app::resources::{Removal, removal_plan};
use neodapus_app::usage::{NoUsage, ResourceUse, SimulatedUsage, UseSite};
use neodapus_app::{ProjectDocument, Session};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal_macros::dec;

fn mat(code: &str) -> Resource {
    Resource { price: Some(price(Some(dec!(10)), None, 10)), ..res(K::Material, code, "m") }
}
fn status(s: &Session, id: ResourceId) -> Option<ResourceStatus> {
    s.doc().catalog.resources.get(id).map(|r| r.status)
}
fn reprice(s: &mut Session, id: ResourceId) {
    let r =
        Resource { price: Some(price(Some(dec!(11)), None, 40)), ..s.doc().catalog.resources.get(id).unwrap().clone() };
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
}
fn quote(s: &mut Session, id: ResourceId) {
    let supplier = supplier(s, &format!("Proveedor de {}", id.0));
    let quote = Quote {
        id: 0,
        supplier,
        folio: "C-1".into(),
        date: day(5),
        valid_until: None,
        currency: CostPart::National,
        default_tax_mode: TaxMode::Without,
        default_tax_rate: None,
        voided: false,
        notes: String::new(),
    };
    let line = QuoteLine {
        id: 0,
        quote: 0,
        resource: id,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: "m".into(),
        original_price: Money(dec!(9)),
        tax_mode: TaxMode::Without,
        tax_rate: None,
        unit_factor: dec!(1),
        net_price: None,
        comparable_price: None,
    };
    s.execute(Command::AddQuote { quote: Box::new(quote), lines: vec![line] }).unwrap();
}
fn attach(doc: &mut ProjectDocument, owner: AttachmentOwner) {
    let a = Attachment {
        id: 0,
        owner,
        file_name: "nota.txt".into(),
        media_type: "text/plain".into(),
        hash_algorithm: "sha256".into(),
        hash: "x".into(),
        added: now(),
        description: String::new(),
        data: AttachmentBlob::new(b"nota".to_vec()),
    };
    doc.catalog.attachments.add(a).unwrap();
}
fn list(s: &Session) -> Unused {
    unused(s.doc(), s.usage())
}
fn kept(u: &Unused) -> Vec<(ResourceId, String)> {
    u.kept.iter().map(|k| (k.id, k.reason())).collect()
}

/// Uno de cada caso: cada quien en su lista, con su motivo, y nada marcado.
#[test]
fn each_one_goes_to_its_list_and_nothing_is_marked() {
    let mut s = project("Obra", "MXN", ("MXN", dec!(1)), None);
    let ids = ["LIBRE", "INACTIVO", "PRECIOS", "COTIZADO", "ADJUNTO", "USADO", "VERSION", "A", "B", "X", "Y"]
        .map(|c| add(&mut s, mat(c)));
    let [free, off, prices, quoted, attached, used, version, a, b, x, y] = ids;
    s.execute(Command::SetResourceStatus { id: off, status: ResourceStatus::Inactive, at: now() }).unwrap();
    reprice(&mut s, prices);
    quote(&mut s, quoted);
    // A y B se homologaron y se revirtieron; X sigue homologado en Y.
    for (target, source) in [(b, a), (y, x)] {
        let v = merge::preview(s.doc(), s.usage(), s.costs(), target, &[source], day(200)).unwrap();
        s.execute(v.command(&Default::default(), now()).unwrap()).unwrap();
    }
    let back = merge::revert_command(&s.doc().catalog, a, now()).unwrap();
    s.execute(back).unwrap();
    let mut doc = s.doc().clone();
    attach(&mut doc, AttachmentOwner::Resource(attached));
    let supplier = doc.catalog.suppliers.all()[0].id;
    attach(&mut doc, AttachmentOwner::Supplier(supplier));
    let mut s = Session::from_document(doc, None);
    let at = |site| vec![ResourceUse::at(site)];
    let uses = [
        (used, at(UseSite::MatrixComponent { matrix: free })),
        (version, at(UseSite::Version { version: VersionId(1) })),
    ];
    s.set_usage(Arc::new(SimulatedUsage(uses.into())));
    let u = list(&s);
    assert_eq!(u.free, [off, free], "por clave: INACTIVO, LIBRE");
    let merges = "registros de homologación";
    assert_eq!(
        kept(&u),
        [
            (a, merges.into()),
            (attached, "documentos adjuntos".into()),
            (b, merges.into()),
            (quoted, "renglones de cotización".into()),
            (prices, "historial con más de un precio".into()),
            (y, merges.into()),
        ]
    );
    assert_eq!(u.inactive, 0);
    // Empieza vacía, también con usos, y así no hay nada que hacer.
    let mut m = Marks::default();
    assert_eq!((m.counts(), m.command(now())), ((0, 0), None));
    // «Marcar todos» toma solo los que se eliminan, aunque se le den todos.
    m.all(&u, &ids);
    assert_eq!(m.counts(), (2, 0));
    assert!(ids.iter().all(|id| m.holds(*id) == [free, off].contains(id)));
    // Ni a mano se marca uno que se usa o que está homologado.
    for id in [used, version, x] {
        m.set(&u, id, true);
        assert!(!m.holds(id));
    }
    m.set(&u, prices, true);
    m.set(&u, off, false);
    assert_eq!(m.counts(), (1, 1));
    let before = s.doc().clone();
    s.execute(m.command(now()).unwrap()).unwrap();
    assert_eq!((status(&s, free), status(&s, prices)), (None, Some(ResourceStatus::Inactive)));
    assert_eq!(s.doc().catalog.prices.of(prices), before.catalog.prices.of(prices), "conserva su historial");
    // El desactivado ya no se ofrece, pero se cuenta.
    let u = list(&s);
    assert_eq!((u.inactive, u.kept.iter().any(|k| k.id == prices)), (1, false));
    s.undo().unwrap();
    assert_eq!(s.doc().catalog.resources, before.catalog.resources);
    m.clear();
    assert_eq!(m.command(now()), None);
}

/// Deshacer antes y después de guardar regresa el mismo recurso; si su clave ya es de otro,
/// se rechaza.
#[test]
fn undoing_returns_the_same_resource() {
    let d = tempfile::tempdir().unwrap();
    for saved in [false, true] {
        let mut s = project("Obra", "MXN", ("MXN", dec!(1)), None);
        let [a, b] = ["A", "B"].map(|c| add(&mut s, mat(c)));
        let path = d.path().join(format!("{saved}.neodapus"));
        s.save_as(&SqliteStore, &path).unwrap();
        let before = s.doc().clone();
        let mut m = Marks::default();
        m.all(&list(&s), &[a, b]);
        let purge = m.command(now()).unwrap();
        assert_eq!(purge.label(), "Depurar 2 recurso(s)");
        s.execute(purge).unwrap();
        assert!(s.doc().catalog.resources.all().is_empty());
        if saved {
            s.save(&SqliteStore).unwrap();
        }
        s.undo().unwrap();
        let prices = |doc: &ProjectDocument| {
            [a, b].map(|id| {
                doc.catalog.prices.of(id).unwrap().records().iter().map(|r| r.price.clone()).collect::<Vec<_>>()
            })
        };
        assert_eq!(s.doc().catalog.resources.all(), before.catalog.resources.all());
        assert_eq!(prices(s.doc()), prices(&before));
        s.redo().unwrap();
        // Otro toma la clave B, y con historial: al deshacer su alta ya no se quita.
        let other = add(&mut s, mat("B"));
        reprice(&mut s, other);
        s.save(&SqliteStore).unwrap();
        s.undo().unwrap();
        s.undo().unwrap();
        // No regresa ninguno de los dos, y dice por qué. Con otra clave, los dos.
        let why = s.undo().unwrap_err().to_string();
        assert!(why.contains("la clave «B» ya la ocupa"), "{why}");
        assert_eq!([a, b, other].map(|id| status(&s, id).is_some()), [false, false, true]);
        s.undo_with(&BTreeMap::from([(b, "B-2".to_string())])).unwrap();
        assert_eq!([a, b, other].map(|id| status(&s, id).is_some()), [true, true, true]);
    }
}

/// Si algo cambia con la ventana abierta, lo marcado que ya no aplica se suelta, y el comando
/// viejo no elimina nada.
#[test]
fn a_change_meanwhile_is_not_deleted() {
    let mut s = project("Obra", "MXN", ("MXN", dec!(1)), None);
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x)));
    let mut m = Marks::default();
    m.all(&list(&s), &[a, b, c]);
    let old = m.command(now()).unwrap();
    assert!(!m.keep_valid(&list(&s)));
    reprice(&mut s, b);
    let before = s.doc().clone();
    assert!(s.execute(old.clone()).is_err());
    assert_eq!(*s.doc(), before, "todo o nada");
    let u = list(&s);
    assert!(m.keep_valid(&u));
    assert_eq!((m.counts(), m.holds(b)), ((2, 0), false), "no pasa a desactivarse solo");
    // Ahora C se usa.
    let site = UseSite::ConceptMatrix { node: NodeId(1) };
    s.set_usage(Arc::new(SimulatedUsage([(c, vec![ResourceUse::at(site)])].into())));
    let why = s.execute(m.command(now()).unwrap()).unwrap_err().to_string();
    assert!(why.contains("«C» se usa"), "{why}");
    assert_eq!(*s.doc(), before);
    assert!(m.keep_valid(&list(&s)));
    s.execute(m.command(now()).unwrap()).unwrap();
    assert_eq!([a, b, c].map(|id| status(&s, id).is_some()), [false, true, true]);
}

/// Con obras al azar dice lo mismo que la eliminación de cada recurso.
#[test]
fn random_projects_agree_with_removing_one_by_one() {
    let mut rng = Rng(77);
    let mut seen = [0; 3];
    for round in 0..40 {
        let mut s = some_project(&mut rng, "Obra");
        fill(&mut rng, &mut s, 25);
        let ids: Vec<ResourceId> = s.doc().catalog.resources.all().iter().map(|r| r.id).collect();
        for id in &ids {
            if rng.maybe(6) && status(&s, *id) == Some(ResourceStatus::Active) {
                let _ = second_price(&mut s, *id);
            }
        }
        let mut sim: BTreeMap<ResourceId, Vec<ResourceUse>> = BTreeMap::new();
        for id in &ids {
            if rng.maybe(5) {
                sim.insert(*id, vec![ResourceUse::at(UseSite::ConceptMatrix { node: NodeId(1) })]);
            }
        }
        if round % 2 == 0 {
            s.set_usage(Arc::new(SimulatedUsage(sim)))
        } else {
            s.set_usage(Arc::new(NoUsage))
        }
        let u = list(&s);
        let plan = removal_plan(s.doc(), s.usage(), &ids);
        for i in &plan.items {
            let place = (u.free.contains(&i.id), u.kept.iter().find(|k| k.id == i.id).map(|k| k.why.clone()));
            let expected = match &i.outcome {
                Removal::Delete => (true, None),
                Removal::Deactivate(why) => (false, Some(why.clone())),
                _ => (false, None),
            };
            assert_eq!(place, expected, "{}", i.label);
            seen[if expected.0 {
                0
            } else if expected.1.is_some() {
                1
            } else {
                2
            }] += 1;
        }
        let mut m = Marks::default();
        m.all(&u, &ids);
        let Some(cmd) = m.command(now()) else { continue };
        s.execute(cmd).unwrap();
        assert!(list(&s).free.is_empty());
        assert_eq!(s.doc().catalog.resources.all().len(), ids.len() - u.free.len());
        s.doc().catalog.check().unwrap();
    }
    assert!(seen.iter().all(|n| *n > 20), "{seen:?}");
}

/// Le da un segundo precio; algunos no lo admiten.
fn second_price(s: &mut Session, id: ResourceId) -> Result<(), String> {
    let r =
        Resource { price: Some(price(Some(dec!(11)), None, 41)), ..s.doc().catalog.resources.get(id).unwrap().clone() };
    let cmd = Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured };
    s.execute(cmd).map(drop).map_err(|e| e.to_string())
}

/// Lo que enseña «Matrices donde se usa»: de cada lugar, sus datos; primero lo de la obra.
#[test]
fn each_use_says_where_it_is() {
    use neodapus_app::usage::{also_has, rows};
    let mut s = project("Obra", "MXN", ("MXN", dec!(1)), None);
    let id = add(&mut s, mat("CAB"));
    let matrix = |code: &str| Resource { price: None, ..res(K::Matrix, code, "pza") };
    let [m10, m9] = ["M10", "M9"].map(|c| add(&mut s, matrix(c)));
    let compound = add(&mut s, Resource { is_compound: true, price: None, ..res(K::Auxiliary, "M1", "m3") });
    let cmd = neodapus_app::budget_ops::insert_concept(&s.doc().budget, None);
    let node = s.execute(cmd).unwrap().created[0];
    let n = s.doc().budget.get(node).unwrap().clone();
    // Cada lugar con sus números, distintos entre sí; el de la versión no los sabe todos.
    let one = |site, quantity, yield_, amount| ResourceUse {
        quantity: Some(Quantity(quantity)),
        yield_: Some(yield_),
        amount: Some(Money(amount)),
        ..ResourceUse::at(site)
    };
    let uses = vec![
        ResourceUse {
            quantity: Some(Quantity(dec!(9))),
            ..ResourceUse::at(UseSite::Version { version: VersionId(9) })
        },
        one(UseSite::MatrixComponent { matrix: m10 }, dec!(4), dec!(0.25), dec!(40)),
        one(UseSite::MatrixComponent { matrix: m9 }, dec!(0.125), dec!(8), dec!(1.25)),
        one(UseSite::MatrixComponent { matrix: compound }, dec!(3), dec!(0.333333333333), dec!(30)),
        one(UseSite::ConceptMatrix { node }, dec!(1), dec!(1), dec!(10.01)),
    ];
    s.set_usage(Arc::new(SimulatedUsage([(id, uses)].into())));
    let all = rows(s.doc(), s.usage(), id);
    let seen: Vec<_> = all
        .iter()
        .map(|r| (r.place.as_str(), r.code.as_str(), r.kind.as_str(), r.compound, r.what.historical))
        .collect();
    let concept = ("Concepto", n.code.as_str(), "Concepto", false, false);
    let mut expected = vec![
        ("Matriz", "M1", K::Auxiliary.label(), true, false),
        ("Matriz", "M9", "Matriz", true, false),
        ("Matriz", "M10", "Matriz", true, false),
        ("Versión", "", "", false, true),
    ];
    let at = seen.iter().position(|x| *x == concept).expect("el concepto");
    expected.insert(at, concept);
    assert_eq!(seen, expected);
    // La versión 9 no existe: lo dice en lugar de quedarse en blanco.
    assert_eq!(all.last().unwrap().description, "Ya no está en la obra");
    // La cantidad, el rendimiento y el total son los de cada lugar (pág. 120 del manual).
    let numbers = |place: UseSite| {
        let u = &all.iter().find(|r| r.what.site == place).unwrap().what;
        (u.quantity.map(|q| q.0), u.yield_, u.amount.map(|m| m.0))
    };
    let numbered = |q, y, a| (Some(q), Some(y), Some(a));
    let of = |matrix| numbers(UseSite::MatrixComponent { matrix });
    assert_eq!(of(m9), numbered(dec!(0.125), dec!(8), dec!(1.25)));
    assert_eq!(of(m10), numbered(dec!(4), dec!(0.25), dec!(40)));
    assert_eq!(of(compound), numbered(dec!(3), dec!(0.333333333333), dec!(30)));
    assert_eq!(numbers(UseSite::ConceptMatrix { node }), numbered(dec!(1), dec!(1), dec!(10.01)));
    let version = numbers(UseSite::Version { version: VersionId(9) });
    assert_eq!(version, (Some(dec!(9)), None, None), "lo que no se sabe no se inventa");
    // Lo que sí hay aunque no se use.
    assert_eq!(also_has(s.doc(), id), ["1 registro en su historial de precios"]);
    quote(&mut s, id);
    reprice(&mut s, id);
    let mut doc = s.doc().clone();
    attach(&mut doc, AttachmentOwner::Resource(id));
    assert_eq!(
        also_has(&doc, id),
        ["2 registros en su historial de precios", "1 renglón de cotización", "1 documento adjunto"]
    );
    assert!(also_has(&doc, m9).is_empty());
    let mut linked = mat("LIGA");
    linked.origin = Some(ResourceOrigin {
        library_file_uid: neodapus_app::ids::new_uid(),
        origin_uid: neodapus_app::ids::new_uid(),
        library_name: "Eléctrica".into(),
        copied_at: chrono::DateTime::UNIX_EPOCH,
        copied_national: None,
        copied_foreign: None,
        copied_price_date: None,
    });
    let linked = add(&mut s, linked);
    assert_eq!(
        also_has(s.doc(), linked),
        ["1 registro en su historial de precios", "liga con la biblioteca «Eléctrica»"]
    );
}
