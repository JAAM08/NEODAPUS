//! Buscar en varios archivos a la vez: la biblioteca activa, otras obras y la obra abierta
//! (`docs/PLAN_M1.2.6.md`, paso 3; manual OPUS, págs. 61 a 65).

mod copia_datos;

use std::path::{Path, PathBuf};

use copia_datos::*;
use neodapus_app::command::Command;
use neodapus_app::filters::{FilterOp, ListFilter};
use neodapus_app::resource_list::OldPrices;
use neodapus_app::resource_search::{ResourceQuery, SearchField};
use neodapus_app::sources::{
    ALL_DATED, Book, FamilyChoice, Hit, Shelf, SortBy, SourceQuery, SourceStore, distinct, family_names,
    mixed_currencies, search, without_price,
};
use neodapus_app::transfer::{Notice, Outcome, Pick, SourceName, preview};
use neodapus_app::{ProjectStore, Session};
use neodapus_calc::CostTable;
use neodapus_domain::ResourceColumn as C;
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteSourceStore, SqliteStore};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

const FILES: &SqliteSourceStore = &SqliteSourceStore;

fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn mxn(name: &str) -> Session {
    project(name, "MXN", ("MXN", Decimal::ONE), Some(("USD", dec!(18))))
}

fn material(code: &str, cost: Decimal, on: u64) -> Resource {
    Resource { price: Some(price(Some(cost), None, on)), ..res(K::Material, code, "m") }
}

fn old_file(d: &tempfile::TempDir, name: &str) -> PathBuf {
    let p = d.path().join(name);
    std::fs::copy(Path::new("tests/datos").join(name), &p).unwrap();
    p
}

fn codes(shelves: &[Shelf<'_>], hits: &[Hit]) -> Vec<(usize, String)> {
    hits.iter().map(|h| (h.source, shelves[h.source].catalog.resources.get(h.id).unwrap().code.clone())).collect()
}

const BY_CODE: &[(SortBy, bool)] = &[(SortBy::Column(C::Code), true)];

fn text(words: &str) -> SourceQuery {
    SourceQuery { base: ResourceQuery { text: words.into(), ..Default::default() }, ..Default::default() }
}

/// Leer un archivo para buscar en él no lo cambia, ni deja otros al lado; tampoco el de una
/// versión anterior ni el que no dice su moneda.
#[test]
fn reading_a_source_never_changes_it() {
    let d = dir();
    let mut s = mxn("Casa");
    add(&mut s, material("A", dec!(10), 1));
    let (work, library) = (d.path().join("casa.neodapus"), d.path().join("b.neodapuslib"));
    s.save_as(&SqliteStore, &work).unwrap();
    as_library(&s, &library, "Precios");
    let mut all = vec![work.clone(), library.clone()];
    for n in 1..=7 {
        all.push(old_file(&d, &format!("esquema-{n}.neodapus")));
    }
    all.extend(
        ["biblioteca-1.neodapuslib", "biblioteca-2.neodapuslib", "m11-sin-moneda.neodapus"].map(|n| old_file(&d, n)),
    );
    let files = || std::fs::read_dir(d.path()).unwrap().count();
    let before: Vec<_> = all.iter().map(|p| std::fs::read(p).unwrap()).collect();
    let count = files();
    for (p, bytes) in all.iter().zip(&before) {
        let b = Book::read(FILES, p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let sin_moneda = p.ends_with("m11-sin-moneda.neodapus");
        assert_eq!(b.file.has_currency, !sin_moneda, "{}", p.display());
        assert_eq!(b.file.mark, FILES.mark(p).unwrap());
        assert_eq!(&std::fs::read(p).unwrap(), bytes, "{}", p.display());
    }
    assert_eq!(files(), count, "no deja archivos al lado");
    let name = |p: &Path| Book::read(FILES, p).unwrap().file.name;
    assert_eq!(name(&work), SourceName::Project { name: "Casa".into() });
    assert!(matches!(name(&library), SourceName::Library { name, .. } if name == "Precios"));
    // El tipo sale del contenido, no de la extensión.
    let renamed = d.path().join("parece obra.neodapus");
    std::fs::copy(&library, &renamed).unwrap();
    assert!(matches!(name(&renamed), SourceName::Library { .. }));
}

/// La hoja, las versiones y las notas de la obra no se cargan en el buscador.
#[test]
fn only_the_catalog_of_a_project_is_kept() {
    let d = dir();
    let p = old_file(&d, "esquema-7.neodapus");
    let whole = SqliteStore.peek(&p).unwrap();
    let b = Book::read(FILES, &p).unwrap();
    assert_eq!(&b.file.doc.catalog, whole.catalog());
    assert_eq!(b.file.doc.info, *whole.info());
    assert_eq!(b.file.doc.budget, Budget::default());
}

/// Un archivo que falta, dañado o que no es de aquí da su motivo y no se crea.
#[test]
fn a_bad_source_says_why() {
    let d = dir();
    let missing = d.path().join("no está.neodapus");
    assert!(Book::read(FILES, &missing).unwrap_err().0.contains("no existe el archivo"));
    assert!(!missing.exists());
    let damaged = d.path().join("dañada.neodapus");
    std::fs::write(&damaged, vec![7u8; 5000]).unwrap();
    let empty = d.path().join("vacía.neodapuslib");
    std::fs::write(&empty, "").unwrap();
    for p in [&damaged, &empty] {
        let before = std::fs::read(p).unwrap();
        assert!(!Book::read(FILES, p).unwrap_err().0.is_empty());
        assert_eq!(std::fs::read(p).unwrap(), before);
    }
    // De una versión más nueva: se rechaza con aviso claro.
    let newer = old_file(&d, "biblioteca-2.neodapuslib");
    let conn = rusqlite::Connection::open(&newer).unwrap();
    conn.pragma_update(None, "user_version", 99).unwrap();
    drop(conn);
    let e = Book::read(FILES, &newer).unwrap_err().0;
    assert!(e.contains("más nueva") || e.contains("más reciente") || e.contains("Actualice"), "{e}");
}

/// La marca cambia cuando alguien guarda, y solo entonces.
#[test]
fn the_mark_changes_only_when_it_is_saved() {
    let d = dir();
    let p = d.path().join("casa.neodapus");
    let mut s = mxn("Casa");
    s.save_as(&SqliteStore, &p).unwrap();
    let mark = FILES.mark(&p).unwrap();
    add(&mut s, material("A", dec!(10), 1));
    assert_eq!(FILES.mark(&p).unwrap(), mark);
    s.save(&SqliteStore).unwrap();
    assert_ne!(FILES.mark(&p).unwrap(), mark);
    // Una obra vieja no lleva marca: vale su fecha y su tamaño.
    let old = old_file(&d, "esquema-1.neodapus");
    let mark = FILES.mark(&old).unwrap();
    assert_eq!(FILES.mark(&old).unwrap(), mark);
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
    std::fs::File::options().write(true).open(&old).unwrap().set_modified(later).unwrap();
    assert_ne!(FILES.mark(&old).unwrap(), mark, "otra fecha");
    let mark = FILES.mark(&old).unwrap();
    Session::open(&SqliteStore, &old).unwrap().save(&SqliteStore).unwrap();
    assert_ne!(FILES.mark(&old).unwrap(), mark);
}

/// El mismo número interno es otro recurso en otro archivo.
#[test]
fn a_result_is_known_by_its_file_and_its_number() {
    let (mut a, mut b) = (mxn("A"), mxn("B"));
    let x = add(&mut a, material("CABLE-10", dec!(10), 1));
    let y = add(&mut b, material("CABLE-9", dec!(20), 1));
    assert_eq!(x, y);
    let shelves = [shelf(&a), shelf(&b)];
    let hits = search(&shelves, &text("cable"), &[]);
    assert_eq!(hits.len(), 2);
    assert_eq!(codes(&shelves, &search(&shelves, &text(""), BY_CODE)), [(1, "CABLE-9".into()), (0, "CABLE-10".into())]);
    // Por fuente, y los empates siempre igual.
    let by = |up| codes(&shelves, &search(&shelves, &text(""), &[(SortBy::Source, up)]));
    assert_eq!(by(true), [(0, "CABLE-10".into()), (1, "CABLE-9".into())]);
    assert_eq!(by(false), [(1, "CABLE-9".into()), (0, "CABLE-10".into())]);
    // Dentro de cada fuente, por clave, aunque se hayan dado de alta en otro orden.
    add(&mut a, material("CABLE-2", dec!(10), 1));
    let shelves = [shelf(&a), shelf(&b)];
    let hits = search(&shelves, &text(""), &[(SortBy::Source, true)]);
    assert_eq!(codes(&shelves, &hits), [(0, "CABLE-2".into()), (0, "CABLE-10".into()), (1, "CABLE-9".into())]);
}

/// Los importes de monedas distintas no se mezclan al ordenar.
#[test]
fn costs_of_different_currencies_are_not_mixed() {
    let mut pesos = mxn("Pesos");
    let mut dollars = project("Dólares", "USD", ("USD", Decimal::ONE), None);
    for (code, cost) in [("A", dec!(5)), ("B", dec!(300))] {
        add(&mut pesos, material(code, cost, 1));
        add(&mut dollars, material(&format!("{code}-USD"), cost + dec!(10), 1));
    }
    let shelves = [shelf(&dollars), shelf(&pesos)];
    let order = |up| {
        codes(&shelves, &search(&shelves, &text(""), &[(SortBy::Column(C::FinalCost), up)]))
            .into_iter()
            .map(|(_, c)| c)
            .collect::<Vec<_>>()
    };
    assert_eq!(order(true), ["A", "B", "A-USD", "B-USD"]);
    assert_eq!(order(false), ["B-USD", "A-USD", "B", "A"]);
}

/// Filtrar por costo compara números: US$60 y $200 MXN no se convierten, cada resultado
/// conserva su moneda y se avisa solo si los archivos elegidos tienen monedas distintas.
#[test]
fn a_cost_filter_compares_numbers_without_converting() {
    let mut pesos = mxn("Pesos");
    // Con el tipo de cambio puesto: 60 dólares serían más de 1000 pesos.
    let mut dollars = project("Dólares", "USD", ("MXN", dec!(20)), Some(("USD", Decimal::ONE)));
    let sixty = Some(price(None, Some(dec!(60)), 1));
    add(&mut dollars, Resource { price: sixty, ..material("SESENTA-USD", dec!(1), 1) });
    add(&mut pesos, material("DOSCIENTOS-MXN", dec!(200), 1));
    let shelves = [shelf(&dollars), shelf(&pesos)];
    let found = |op, value: &str, second: &str| {
        let filters = vec![ListFilter { column: C::FinalCost, op, value: value.into(), second: second.into() }];
        let hits = search(&shelves, &SourceQuery { filters, ..Default::default() }, BY_CODE);
        codes(&shelves, &hits).into_iter().map(|(_, c)| c).collect::<Vec<_>>()
    };
    assert_eq!(found(FilterOp::Greater, "100", ""), ["DOSCIENTOS-MXN"]);
    assert_eq!(found(FilterOp::Less, "100", ""), ["SESENTA-USD"]);
    assert_eq!(found(FilterOp::Between, "60", "200"), ["DOSCIENTOS-MXN", "SESENTA-USD"]);
    assert_eq!(found(FilterOp::Greater, "200", ""), [""; 0]);
    let code = |s: &Session| s.doc().catalog.currencies.project.code.clone();
    assert_eq!((code(&dollars), code(&pesos)), ("USD".into(), "MXN".into()));
    let other = mxn("Otra en pesos");
    let undeclared = Shelf { has_currency: false, ..shelf(&other) };
    assert!(mixed_currencies(&shelves));
    assert!(!mixed_currencies(&shelves[..1]) && !mixed_currencies(&[shelf(&pesos), shelf(&other)]));
    assert!(mixed_currencies(&[shelf(&pesos), undeclared]), "no se sabe en cuál está");
    assert!(mixed_currencies(&[undeclared, undeclared]), "ninguna lo dice: tampoco se sabe si es la misma");
    let euros = project("Euros", "MXN", ("MXN", Decimal::ONE), Some(("EUR", dec!(20))));
    let national = project("Sin extranjera", "MXN", ("MXN", Decimal::ONE), None);
    assert!(mixed_currencies(&[shelf(&pesos), shelf(&euros)]), "la extranjera es otra");
    assert!(!mixed_currencies(&[shelf(&pesos), shelf(&national)]), "no hay costos que comparar");
}

/// La familia se busca por su nombre, porque su número cambia de un archivo a otro.
#[test]
fn a_family_is_the_same_by_its_name() {
    let (mut a, mut b, mut c) = (mxn("A"), mxn("B"), mxn("C"));
    let electric = family(&mut a, None, "Eléctrico");
    let cable = family(&mut a, Some(electric), "Cable");
    family(&mut b, None, "Acabados");
    let other = family(&mut b, None, "ELECTRICO");
    assert_ne!(electric, other);
    add(&mut a, Resource { family: Some(cable), ..material("A1", dec!(1), 1) });
    add(&mut a, Resource { family: Some(electric), ..material("A2", dec!(1), 1) });
    add(&mut a, material("A3", dec!(1), 1));
    add(&mut b, Resource { family: Some(other), ..material("B1", dec!(1), 1) });
    add(&mut c, material("C1", dec!(1), 1));
    let shelves = [shelf(&a), shelf(&b), shelf(&c)];
    let of = |family| {
        let q = SourceQuery { family, ..Default::default() };
        codes(&shelves, &search(&shelves, &q, BY_CODE)).into_iter().map(|(_, c)| c).collect::<Vec<_>>()
    };
    assert_eq!(of(FamilyChoice::Family("electrico".into())), ["A1", "A2", "B1"]);
    assert_eq!(of(FamilyChoice::Subfamily("Eléctrico".into(), "cable".into())), ["A1"]);
    assert_eq!(of(FamilyChoice::None), ["A3", "C1"]);
    assert_eq!(of(FamilyChoice::Family("Otra".into())), Vec::<String>::new());
    let names = family_names(&shelves);
    assert_eq!(names, [("Acabados".into(), vec![]), ("Eléctrico".into(), vec!["Cable".to_string()])]);
}

/// Los inactivos solo salen si se piden, y los fusionados nunca.
#[test]
fn inactive_ones_are_asked_for() {
    let mut s = mxn("A");
    add(&mut s, material("A1", dec!(1), 1));
    let off = add(&mut s, material("A2", dec!(1), 1));
    s.execute(Command::SetResourceStatus { id: off, status: ResourceStatus::Inactive, at: now() }).unwrap();
    let mut q = text("");
    assert_eq!(search(&[shelf(&s)], &q, BY_CODE).len(), 1);
    q.base.inactive = true;
    assert_eq!(search(&[shelf(&s)], &q, BY_CODE).len(), 2);
}

/// «Precio de más de N días»: los que no tienen precio van aparte, al final.
#[test]
fn old_prices_and_those_without_price_apart() {
    let mut s = mxn("A");
    add(&mut s, Resource { is_compound: true, ..res(K::Material, "0-SIN", "m") });
    add(&mut s, material("1-VIEJO", dec!(1), 0));
    add(&mut s, material("2-JUSTO", dec!(1), 70));
    add(&mut s, material("3-HOY", dec!(1), 100));
    let q = SourceQuery { old_prices: Some(OldPrices { days: 30, today: day(100) }), ..Default::default() };
    let shelves = [shelf(&s)];
    for up in [true, false] {
        let hits = search(&shelves, &q, &[(SortBy::Column(C::Code), up)]);
        assert_eq!(codes(&shelves, &hits), [(0, "1-VIEJO".into()), (0, "0-SIN".into())]);
        assert_eq!(without_price(&shelves, &hits), (1, 0));
    }
}

/// Una obra de M1.1 con costos sin fecha: al leerla toman la del día (D‑054), pero esa fecha
/// no es de su archivo. No se enseña, no filtra y no ordena como si lo fuera, y al copiar se
/// avisa.
#[test]
fn a_price_without_date_is_not_shown_as_todays() {
    let d = dir();
    for n in 1..=4 {
        let p = old_file(&d, &format!("esquema-{n}.neodapus"));
        let ids: Vec<u64> = {
            let c = rusqlite::Connection::open(&p).unwrap();
            let mut s = c.prepare("SELECT id FROM resource WHERE cost_date IS NULL ORDER BY id").unwrap();
            s.query_map([], |r| r.get::<_, i64>(0).map(|v| v as u64)).unwrap().map(Result::unwrap).collect()
        };
        assert_eq!(ids.len(), 2, "esquema {n}");
        let b = Book::read(&SqliteSourceStore, &p).unwrap();
        let undated: Vec<u64> = b.file.undated.iter().map(|r| r.0).collect();
        assert_eq!(undated, ids, "esquema {n}");
        let shelves = [b.shelf()];
        let is_one = |h: &Hit| ids.contains(&h.id.0);
        // Aunque se piden los de más de cien años, no son recientes: no se sabe.
        let old = SourceQuery {
            old_prices: Some(OldPrices { days: 36_500, today: chrono::Local::now().date_naive() }),
            ..Default::default()
        };
        let hits = search(&shelves, &old, BY_CODE);
        assert_eq!(hits.iter().filter(|h| is_one(h)).count(), 2, "esquema {n}");
        assert_eq!(without_price(&shelves, &hits).1, 2);
        // Por fecha van con los que no la tienen, antes que cualquiera.
        let hits = search(&shelves, &SourceQuery::default(), &[(SortBy::Column(C::PriceDate), true)]);
        assert!(hits.iter().take(2).all(is_one), "esquema {n}");
        let mut s = mxn("Destino");
        let mut set = b.file.doc.catalog.currencies.clone();
        set.project = set.national.clone();
        s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }).unwrap();
        let picks: Vec<Pick> = hits.iter().map(|h| Pick::new(0, h.id)).collect();
        for row in preview(s.doc(), &[b.source()], &picks).iter().filter(|r| r.outcome == Outcome::Copy) {
            let said = row.notices.contains(&Notice::UndatedPrice);
            assert_eq!(said, ids.contains(&row.pick.id.0), "esquema {n}: {}", row.code);
        }
    }
}

/// En la ruta de una biblioteca registrada puede haber ahora otra: se reconoce por su
/// identidad, y un recurso por la suya, no por su número.
#[test]
fn another_library_in_its_place_is_noticed() {
    let d = dir();
    let make = |name: &str, code: &str| {
        let mut s = mxn(name);
        add(&mut s, material(code, dec!(1), 0));
        as_library(&s, &d.path().join(format!("{name}.neodapuslib")), name).path
    };
    let (own, other) = (make("Maestra", "CEMENTO"), make("Explosivos", "DINAMITA"));
    let read = |p: &Path| Book::read(FILES, p).unwrap();
    let before = read(&own);
    let SourceName::Library { file_uid, .. } = before.file.name.clone() else { panic!("es una biblioteca") };
    assert_eq!(before.check_library(&file_uid), Ok(()));
    let id = before.file.doc.catalog.resources.all()[0].id;
    assert!(before.is_same(id, &read(&own)));
    std::fs::copy(&other, &own).unwrap();
    let now = read(&own);
    let e = now.check_library(&file_uid).unwrap_err();
    assert!(e.contains("Explosivos"), "{e}");
    assert_eq!(now.file.doc.catalog.resources.all()[0].id, id, "el número es el mismo");
    assert!(!before.is_same(id, &now), "y el recurso no");
    // Una obra en su lugar tampoco es la biblioteca.
    let mut s = mxn("Obra");
    let p = d.path().join("obra.neodapus");
    s.save_as(&SqliteStore, &p).unwrap();
    assert!(read(&p).check_library(&file_uid).unwrap_err().contains("una obra"));
}

/// Condiciones por columna: todas o al menos una.
#[test]
fn column_conditions_narrow_the_results() {
    let mut s = mxn("A");
    for (code, cost) in [("A", dec!(5)), ("B", dec!(50)), ("C", dec!(500))] {
        add(&mut s, material(code, cost, 1));
    }
    let f = |column, op, value: &str| ListFilter { column, op, value: value.into(), second: String::new() };
    let mut q = SourceQuery {
        filters: vec![f(C::FinalCost, FilterOp::Greater, "10"), f(C::Code, FilterOp::Equals, "a")],
        ..Default::default()
    };
    let shelves = [shelf(&s)];
    assert_eq!(search(&shelves, &q, BY_CODE).len(), 0);
    q.any = true;
    assert_eq!(search(&shelves, &q, BY_CODE).len(), 3);
    q.filters.truncate(1);
    assert_eq!(codes(&shelves, &search(&shelves, &q, BY_CODE)), [(0, "B".into()), (0, "C".into())]);
}

#[test]
fn the_same_file_is_listed_once() {
    let d = dir();
    let p = d.path().join("a.neodapus");
    std::fs::write(&p, "x").unwrap();
    let other = d.path().join("dentro").join("..").join("a.neodapus");
    std::fs::create_dir(d.path().join("dentro")).unwrap();
    let gone = d.path().join("no.neodapus");
    assert_eq!(distinct([p.clone(), other, gone.clone(), p.clone(), gone.clone()]), [p, gone]);
}

fn shelf(s: &Session) -> Shelf<'_> {
    Shelf { catalog: &s.doc().catalog, costs: s.costs(), has_currency: true, undated: &ALL_DATED }
}

/// La misma búsqueda escrita de otra forma, recurso por recurso y sin orden.
fn by_hand(shelves: &[Shelf<'_>], q: &SourceQuery) -> Vec<Hit> {
    let plain = |s: &str| -> String {
        let map = |c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            c => c,
        };
        s.to_lowercase().chars().map(map).collect()
    };
    let mut out = Vec::new();
    for (source, s) in shelves.iter().enumerate() {
        for r in s.catalog.resources.all() {
            let own = r.family.map(|f| s.catalog.families.get(f).unwrap());
            let parent = own.and_then(|f| f.parent).map(|p| s.catalog.families.get(p).unwrap());
            let (top, sub) = match (own, parent) {
                (Some(o), Some(p)) => (Some(plain(&p.name)), Some(plain(&o.name))),
                (Some(o), None) => (Some(plain(&o.name)), None),
                _ => (None, None),
            };
            let family = match &q.family {
                FamilyChoice::All => true,
                FamilyChoice::None => top.is_none(),
                FamilyChoice::Family(f) => top == Some(plain(f)),
                FamilyChoice::Subfamily(f, x) => top == Some(plain(f)) && sub == Some(plain(x)),
            };
            let price = match (&q.old_prices, r.price) {
                (Some(o), Some(p)) => p.date < o.today - chrono::Days::new(u64::from(o.days)),
                _ => true,
            };
            let words = plain(&q.base.text);
            let has = words.split_whitespace().all(|w| plain(&r.description).contains(w));
            let alive = r.status == ResourceStatus::Active || (q.base.inactive && r.status == ResourceStatus::Inactive);
            if alive && family && price && has && q.base.kind.is_none_or(|k| k == r.kind) {
                out.push(Hit { source, id: r.id });
            }
        }
    }
    out
}

/// Archivos al azar: la búsqueda y la hecha a mano dan lo mismo, y el orden no depende del
/// orden en que se piden los archivos.
#[test]
fn random_searches_match_the_one_by_hand() {
    let mut found = 0;
    for seed in 1..=60 {
        let mut rng = Rng(seed);
        let files: Vec<Session> = (0..1 + rng.pick(3))
            .map(|n| {
                let mut s = some_project(&mut rng, &format!("Obra {n}"));
                fill(&mut rng, &mut s, 25);
                for id in s.doc().catalog.resources.all().iter().map(|r| r.id).collect::<Vec<_>>() {
                    if rng.maybe(6) {
                        let _ =
                            s.execute(Command::SetResourceStatus { id, status: ResourceStatus::Inactive, at: now() });
                    }
                }
                s
            })
            .collect();
        let shelves: Vec<Shelf<'_>> = files.iter().map(shelf).collect();
        for _ in 0..20 {
            let q = SourceQuery {
                base: ResourceQuery {
                    text: rng.one(&["", "de", "CABLE", "de alba", "grua renta", "zzz"]).into(),
                    field: SearchField::Description,
                    kind: rng.one(&[None, None, Some(K::Material), Some(K::Labor)]),
                    inactive: rng.maybe(2),
                    ..Default::default()
                },
                family: rng.one(&[
                    FamilyChoice::All,
                    FamilyChoice::All,
                    FamilyChoice::None,
                    FamilyChoice::Family("ELECTRICO".into()),
                    FamilyChoice::Subfamily("eléctrico".into(), "CABLE".into()),
                ]),
                old_prices: rng.one(&[None, None, Some(OldPrices { days: 40, today: day(90) })]),
                ..Default::default()
            };
            let sort = rng.one(&[
                vec![],
                vec![(SortBy::Source, false)],
                vec![(SortBy::Column(C::FinalCost), true)],
                vec![(SortBy::Column(C::Family), false), (SortBy::Column(C::PriceDate), true)],
            ]);
            let hits = search(&shelves, &q, &sort);
            let (mut a, mut b) = (hits.clone(), by_hand(&shelves, &q));
            a.sort();
            b.sort();
            assert_eq!(a, b, "semilla {seed}: {q:?}");
            found += hits.len();
        }
    }
    assert!(found > 2000, "{found}");
}

/// Con 50 000 recursos en dos archivos, cada búsqueda queda muy por debajo de un parpadeo
/// largo (diseño §6.4). El margen es amplio: el equipo de las pruebas es lento.
#[test]
fn fifty_thousand_are_searched_at_once() {
    let mut c = Catalog { currencies: mxn("A").doc().catalog.currencies.clone(), ..Default::default() };
    let all: Vec<Resource> = (0..25_000)
        .map(|n| {
            let mut r = material(&format!("M-{n}"), Decimal::from(n % 997), n % 300);
            r.id = ResourceId(n + 1);
            r.description = format!("Cable de cobre calibre {} tipo {}", n % 14, n % 7);
            r
        })
        .collect();
    c.resources = ResourceCatalog::from_stored(all, Default::default()).unwrap();
    let costs = CostTable::compute(&c, RoundingStrategy::default());
    let shelf = Shelf { catalog: &c, costs: &costs, has_currency: true, undated: &ALL_DATED };
    let start = std::time::Instant::now();
    let hits = search(&[shelf, shelf], &text("cobre tipo"), &[(SortBy::Column(C::FinalCost), true)]);
    let took = start.elapsed();
    assert_eq!(hits.len(), 50_000);
    println!("50 000 resultados en {took:?}");
    assert!(took.as_secs_f32() < 2.0, "{took:?}");
}
