//! Prueba de aceptación con un catálogo real (`docs/DISEÑO_M1.2.md`, §11.3 y criterio 11 de §15).
//!
//! La lista es del usuario y **no está en el repositorio**: la prueba lee la carpeta que indica
//! `NEODAPUS_CATALOGO`. Se corre a mano, fuera de GitHub:
//!
//! ```text
//! NEODAPUS_CATALOGO=/carpeta cargo test -p neodapus-store --test aceptacion_catalogo -- --ignored --nocapture
//! ```
//!
//! En la carpeta, separados por tabuladores:
//!
//! - `cruda.txt`: la hoja tal como está, como la copia Excel.
//! - `preparada.txt`: la que se pega. Puede haber más listas en `mano_de_obra.txt`.
//! - `esperado.txt`: clave, tipo, descripción, unidad y costo de cada renglón, leídos del Excel con otro
//!   programa.
//! - `busquedas.txt`: palabras y las claves que deben salir, escritas antes.
//!
//! Con `NEODAPUS_CATALOGO_SALIDA` deja ahí la obra y la biblioteca con la lista.

mod copia_datos;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use copia_datos::*;
use neodapus_app::command::Command;
use neodapus_app::duplicates::{self, Progress};
use neodapus_app::merge;
use neodapus_app::quotes::preview_apply;
use neodapus_app::resource_paste::{Doubt, Outcome, Place, Plan, Setup, kind_from_text, plan};
use neodapus_app::resource_search::ResourceQuery;
use neodapus_app::sources::{ALL_DATED, Shelf, SortBy, SourceQuery, search};
use neodapus_app::{ProjectStore, Session, transfer};
use neodapus_calc::CostTable;
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn folder() -> PathBuf {
    PathBuf::from(std::env::var("NEODAPUS_CATALOGO").expect("indique la carpeta en NEODAPUS_CATALOGO"))
}

fn text(name: &str) -> String {
    std::fs::read_to_string(folder().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn today() -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(2026, 12, 29).unwrap()
}

/// La vista previa en «Todos los recursos», contestando que los costos son nacionales.
fn preview(s: &Session, text: &str) -> (Setup, Plan) {
    let mut x = Setup::new(&s.doc().catalog, ResourceList::All, text, Place::default()).expect("trae renglones");
    if x.doubt() == Some(Doubt::Header) {
        x.set_header(true);
    }
    for (column, _, _) in x.unnamed() {
        x.set_currency(column, CostPart::National);
    }
    let p = plan(&s.doc().catalog, &x, now(), today());
    (x, p)
}

type Row = (K, String, String, String, Option<Decimal>);

/// Clave → naturaleza, clave, descripción, unidad y costo, leídos sin usar el pegado.
fn expected() -> BTreeMap<String, Row> {
    let read = |l: &str| {
        let c: Vec<&str> = l.trim_end_matches('\r').split('\t').collect();
        let kind = kind_from_text(c[1]).unwrap_or_else(|| panic!("tipo «{}»", c[1]));
        let cost = (!c[4].is_empty()).then(|| c[4].parse().expect("costo"));
        (c[0].to_string(), (kind, c[0].into(), c[2].into(), c[3].into(), cost))
    };
    text("esperado.txt").lines().map(read).collect()
}

fn in_catalog(c: &Catalog) -> BTreeMap<String, Row> {
    let one = |r: &Resource| {
        let cost = r.price.and_then(|p| p.national).map(|m| m.0);
        (r.code.clone(), (r.kind, r.code.clone(), r.description.clone(), r.unit.clone(), cost))
    };
    c.resources.all().iter().map(one).collect()
}

/// Dice solo los renglones distintos.
fn same(got: &BTreeMap<String, Row>, want: &BTreeMap<String, Row>, what: &str) {
    let all: BTreeSet<_> = got.keys().chain(want.keys()).collect();
    let bad: Vec<_> =
        all.into_iter().filter(|k| got.get(*k) != want.get(*k)).map(|k| (got.get(k), want.get(k))).collect();
    assert!(bad.is_empty(), "{what}: {bad:#?}");
}

fn id(s: &Session, code: &str) -> ResourceId {
    s.doc().catalog.resources.all().iter().find(|r| r.code == code).unwrap_or_else(|| panic!("{code}")).id
}

#[test]
#[ignore = "necesita la lista del usuario (variable NEODAPUS_CATALOGO); no está en el repositorio"]
fn el_catalogo_real_entra_completo_y_llega_igual_a_los_tres_archivos() {
    let dir = tempfile::tempdir().unwrap();
    let want = expected();
    let mut s = project("Catálogo real", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));

    // 1. Tal como está: nada entra mal ni se pierde sin decir por qué.
    let (x, p) = preview(&s, &text("cruda.txt"));
    assert_eq!(x.check(), Ok(()));
    let mut why: BTreeMap<String, usize> = BTreeMap::new();
    for r in &p.rows {
        if let Outcome::Reject(w) = &r.outcome {
            *why.entry(w.clone()).or_default() += 1;
        }
    }
    println!("tal como está: entran {}, se rechazan {}, por: {why:#?}", p.created(), p.rejected());
    assert_eq!(p.created() + p.rejected() + p.blank(), p.rows.len());

    // 2. Preparada: cada renglón contra el Excel, leído por otro camino.
    let (x, p) = preview(&s, &text("preparada.txt"));
    assert_eq!(x.check(), Ok(()));
    let bad: Vec<_> = p.rows.iter().filter(|r| r.outcome != Outcome::Create).collect();
    assert!(bad.is_empty(), "{bad:#?}");
    assert!(p.rows.iter().all(|r| r.notes.is_empty()), "ningún aviso");
    s.execute(p.command.expect("hay qué pegar")).unwrap();
    same(&in_catalog(&s.doc().catalog), &want, "contra el Excel");
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    want.values().for_each(|r| *kinds.entry(r.0.key()).or_default() += 1);
    println!("entran {}: {kinds:?}", want.len());

    // 3. Pegarla otra vez no cambia nada.
    let (_, again) = preview(&s, &text("preparada.txt"));
    assert_eq!((again.same(), again.command.is_none()), (want.len(), true));

    // 4. La mano de obra.
    if folder().join("mano_de_obra.txt").exists() {
        let (_, p) = preview(&s, &text("mano_de_obra.txt"));
        println!("mano de obra: entran {}, se rechazan {}", p.created(), p.rejected());
        assert_eq!(p.rejected(), 0);
        s.execute(p.command.unwrap()).unwrap();
    }
    let real = in_catalog(&s.doc().catalog);
    let path = dir.path().join("obra.neodapus");
    s.save_as(&SqliteStore, &path).unwrap();
    s = Session::open(&SqliteStore, &path).unwrap();
    same(&in_catalog(&s.doc().catalog), &real, "guardada y abierta");
    let clean = s.doc().clone();

    // 5. A una biblioteca y de ahí a otra obra.
    let library = as_library(&s, &dir.path().join("biblioteca.neodapuslib"), "Lista real");
    same(&in_catalog(&library.catalog), &real, "en la biblioteca");
    let mut other = project("Otra obra", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
    let picks: Vec<_> = library.catalog.resources.all().iter().map(|r| library.pick(&r.code)).collect();
    let copy = transfer::command(other.doc(), true, &[library.source()], &picks, true, now()).expect("hay qué copiar");
    other.execute(copy).unwrap();
    let second = dir.path().join("otra.neodapus");
    other.save_as(&SqliteStore, &second).unwrap();
    same(&in_catalog(&SqliteStore.load(&second).unwrap().catalog), &real, "en la otra obra");

    // 6. Las búsquedas, contra lo escrito antes.
    let costs = CostTable::compute(&library.catalog, RoundingStrategy::default());
    let shelf = Shelf { catalog: &library.catalog, costs: &costs, has_currency: true, undated: &ALL_DATED };
    for line in text("busquedas.txt").lines() {
        let (words, codes) = line.split_once('\t').expect("palabras y claves");
        let query = ResourceQuery { text: words.into(), ..Default::default() };
        let hits = search(
            &[shelf],
            &SourceQuery { base: query, ..Default::default() },
            &[(SortBy::Column(ResourceColumn::Code), true)],
        );
        let found: Vec<_> = hits.iter().map(|h| library.catalog.resources.get(h.id).unwrap().code.clone()).collect();
        let codes: Vec<_> = codes.split(',').filter(|c| !c.is_empty()).map(String::from).collect();
        println!("buscar «{words}»: {}", found.len());
        assert_eq!(found, codes, "«{words}»");
    }

    // 7. Los que se parecen: solo se enseñan; los confirma el usuario.
    let found = duplicates::find(duplicates::items(&s.doc().catalog), 80, &Progress::default()).unwrap();
    for g in &found.groups {
        let c = &s.doc().catalog;
        println!("se parecen: {:?}", g.members.iter().map(|m| &c.resources.get(*m).unwrap().code).collect::<Vec<_>>());
    }

    // 8. Lo que la lista no trae, inventado: una cotización con IVA, dólares, familias y un repetido.
    let first = want.values().find(|r| r.0 == K::Material).unwrap().clone();
    let target = id(&s, &first.1);
    let twin = Resource {
        description: first.2.clone(),
        price: Some(price(Some(dec!(1)), Some(dec!(2)), 3)),
        ..res(K::Material, "INVENTADO-1", &first.3)
    };
    let twin = add(&mut s, twin);
    let group = family(&mut s, None, "Inventada");
    let moved = ResourceFamily { id: target, family: Some(group), updated: Some(now()) };
    s.execute(Command::SetFamilies { items: vec![moved] }).unwrap();
    let supplier = supplier(&mut s, "Proveedor inventado");
    let quote = Quote {
        id: 0,
        supplier,
        date: today(),
        valid_until: None,
        folio: "I-1".into(),
        currency: CostPart::National,
        default_tax_mode: TaxMode::Included,
        default_tax_rate: Some(dec!(16)),
        voided: false,
        notes: String::new(),
    };
    let line = QuoteLine {
        id: 0,
        quote: 0,
        resource: target,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: "caja".into(),
        original_price: Money(dec!(1160)),
        tax_mode: TaxMode::Included,
        tax_rate: Some(dec!(16)),
        unit_factor: dec!(100),
        net_price: None,
        comparable_price: None,
    };
    s.execute(Command::AddQuote { quote: Box::new(quote), lines: vec![line] }).unwrap();
    let line = s.doc().catalog.quote_lines.all()[0].id;
    let items: Vec<_> = preview_apply(s.doc(), &[(line, None)], today()).iter().filter_map(|r| r.item(true)).collect();
    s.execute(Command::ApplyQuotes { items, today: today(), at: now() }).unwrap();
    let national = |s: &Session| s.doc().catalog.resources.get(target).unwrap().price.unwrap().national;
    assert_eq!(national(&s), Some(Money(dec!(10))), "1,160 con IVA por caja de 100");
    let before = content(s.doc());
    let v = merge::preview(s.doc(), s.usage(), s.costs(), target, &[twin], today()).unwrap();
    s.execute(v.command(&BTreeSet::from([twin]), now()).unwrap()).unwrap();
    s.save(&SqliteStore).unwrap();
    let back = merge::revert_command(&s.doc().catalog, twin, now()).unwrap();
    s.execute(back).unwrap();
    assert_eq!(content(s.doc()).0, before.0, "homologar y revertir, con el archivo guardado");
    s.save(&SqliteStore).unwrap();
    let last = Session::open(&SqliteStore, &path).unwrap();
    let mut rest = in_catalog(&last.doc().catalog);
    rest.remove("INVENTADO-1");
    let mut untouched = real.clone();
    untouched.get_mut(&first.1).unwrap().4 = Some(dec!(10));
    same(&rest, &untouched, "de la lista solo cambió el que se cotizó");

    if let Ok(out) = std::env::var("NEODAPUS_CATALOGO_SALIDA") {
        let out = PathBuf::from(out);
        SqliteStore.save(&out.join("Catálogo real.neodapus"), &clean).unwrap();
        std::fs::copy(&library.path, out.join("Lista real.neodapuslib")).unwrap();
    }
}
