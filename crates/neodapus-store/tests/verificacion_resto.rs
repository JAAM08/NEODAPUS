//! Prueba de la verificación independiente de 6356476 (24/12/2026), llevada al repositorio como
//! regresión. Los casos y los resultados esperados son los que escribió la auditoría.
#![allow(clippy::all)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
use neodapus_app::filters::*;
use neodapus_app::resource_list::*;
use neodapus_domain::text::*;
use neodapus_store::SqliteStore;
use std::cmp::Ordering;
use std::collections::BTreeSet;
struct R(u64);
impl R {
    fn n(&mut self, m: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % m as u64) as usize
    }
}
fn nuevo(d: &mut ProjectDocument, i: usize, cod: &str, desc: &str) -> ResourceId {
    let mut r =
        Resource::new(format!("{:08x}-0000-4000-8000-{:012x}", i + 7000, i), ResourceKind::Material, cod, desc, "pza");
    r.price = d.catalog.resources.of_kind(ResourceKind::Material).find_map(|r| r.price);
    d.catalog.resources.add(r).unwrap()
}
/// P-15: la comparación es un orden total con textos raros, y ordenar por cualquier columna no se cierra ni pierde a nadie.
#[test]
fn p15_orden_total() {
    let p = [
        "a", "A", "á", "ñ", "Ñ", "n", "N", "0", "00", "1", "01", "10", "9", " ", "-", ".", "/", "\"", "é", "ü", "ß",
        "½", "²", "٣", "3", "😀", "e\u{301}", "\n", "n\u{303}",
    ];
    let mut g = R(9);
    let v: Vec<String> = (0..260).map(|_| (0..1 + g.n(6)).map(|_| p[g.n(p.len())]).collect()).collect();
    let f = natural_reading;
    let mut n = 0;
    for a in &v {
        assert_eq!(f(a, a), Ordering::Equal);
        for b in &v {
            assert_eq!(f(a, b), f(b, a).reverse(), "{a:?} {b:?}");
            assert_eq!(natural_cmp(a, b), natural_cmp(b, a).reverse());
            for c in &v {
                n += 1;
                if f(a, b) != Ordering::Greater && f(b, c) != Ordering::Greater {
                    assert_ne!(f(a, c), Ordering::Greater, "{a:?} {b:?} {c:?}");
                }
                if f(a, b).is_eq() && f(b, c).is_eq() {
                    assert!(f(a, c).is_eq())
                }
                if natural_cmp(a, b).is_le() && natural_cmp(b, c).is_le() {
                    assert!(natural_cmp(a, c).is_le())
                }
            }
        }
    }
    println!("{n} ternas");
    for sem in 0..40 {
        let mut g = R(sem + 77);
        let mut d = demo::demo_document();
        let k = 100 + g.n(400);
        for i in 0..k {
            let t: String = (0..1 + g.n(4)).map(|_| p[g.n(27)]).collect::<String>().replace('\n', " ");
            nuevo(&mut d, i, &format!("Z{}", i), &format!("T{t}"));
        }
        let c = CostTable::compute(&d.catalog, d.info.rounding.strategy);
        for col in C::ALL.into_iter().filter(|c| c.applies_to(MAT)) {
            let q = ListQuery { sort: vec![(col, g.n(2) == 0), (C::Unit, true)], ..Default::default() };
            let a = build(&d.catalog, &c, MAT, &q, None);
            let b = build(&d.catalog, &c, MAT, &q, None);
            assert_eq!(a.ids, b.ids);
            assert_eq!(
                a.ids.iter().collect::<BTreeSet<_>>().len(),
                d.catalog.resources.of_kind(ResourceKind::Material).count()
            );
        }
    }
}
/// P-16: claves del largo máximo, todas ocupadas alrededor; termina, no repite y no pasa de 30.
#[test]
fn p16_claves_largas() {
    for pre in [
        "TUBO-CONDUIT-PG-GALVANIZADO-",
        "999999999999999999999999999",
        "ÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑÑ-",
        "A",
        "9",
        "CLAVE CON ESPACIOS AL FINAL ",
    ] {
        let mut d = demo::demo_document();
        let mut ids = vec![];
        for i in 0..100 {
            let c: String = format!("{pre}{:02}", i).chars().take(30).collect();
            if d.catalog.resources.find_code(ResourceKind::Material, &c).is_none() {
                ids.push(nuevo(&mut d, i, &c, "x"));
            }
        }
        for _ in 0..3 {
            let (cmd, new) = match resources::duplicate(&d.catalog, &ids, Utc::now()) {
                Some(x) => (x, ids.len()),
                None => panic!("{pre}"),
            };
            let n = d.catalog.resources.len();
            cmd.apply(&mut d).unwrap();
            assert_eq!(d.catalog.resources.len(), n + new);
        }
        let mut v: Vec<String> =
            d.catalog.resources.of_kind(ResourceKind::Material).map(|r| norm_v1(&r.code)).collect();
        let n = v.len();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), n, "{pre}: claves repetidas");
        assert!(d.catalog.resources.all().iter().all(|r| r.code.chars().count() <= 30));
    }
}
/// P-14: pegados con familias nuevas, precios y guardados; deshacer todo y rehacer todo, y volver a deshacer.
#[test]
fn p14_ida_y_vuelta() {
    let (mut dif, mut avisos) = (0, 0);
    for sem in 1..=60u64 {
        let mut g = R(sem * 31);
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.neodapus");
        let mut s = Session::from_document(demo::demo_document(), None);
        s.save_as(&SqliteStore, &p).unwrap();
        let cero = s.doc().clone();
        let mut pasos = 0;
        for k in 0..12 {
            let t = match g.n(4) {
                0 => format!(
                    "Clave\tDescripción\tUnidad\tCosto nacional\tFamilia\tSubfamilia\nN-{}\tNuevo\tpza\t{}\tFam{}\tSub{}",
                    g.n(5),
                    10 + k,
                    g.n(4),
                    g.n(2)
                ),
                1 => format!("Clave\tCosto nacional\nN-{}\t{}", g.n(5), 100 + k),
                2 => format!("Clave\tFamilia\nMAT-00{}\tFam{}", 1 + g.n(9), g.n(4)),
                _ => format!("Clave\tUnidad\nMAT-00{}\t(%)mo", 1 + g.n(9)),
            };
            let mut x = arma(s.doc(), &t, None, None, None);
            x.new_families = true;
            if let Some(c) = plan(&s.doc().catalog, &x, Utc::now(), hoy()).command {
                s.execute(c).unwrap();
                pasos += 1;
            }
            if g.n(2) == 0 {
                s.save(&SqliteStore).unwrap();
            }
        }
        let fin = s.doc().clone();
        for i in 0..pasos {
            s.undo().unwrap_or_else(|e| panic!("sem {sem} deshacer {i}/{pasos}: {e}"));
        }
        let base = |d: &ProjectDocument| {
            d.catalog.resources.all().iter().filter(|r| !r.code.starts_with("N-")).cloned().collect::<Vec<_>>()
        };
        assert_eq!(base(s.doc()), base(&cero), "sem {sem}");
        if s.doc().catalog.families.all() != cero.catalog.families.all() {
            avisos += 1
        }
        for i in 0..pasos {
            s.redo().unwrap_or_else(|e| panic!("sem {sem} rehacer {i}/{pasos}: {e}"));
        }
        let sin = |d: &ProjectDocument| {
            d.catalog
                .resources
                .all()
                .iter()
                .map(|r| {
                    let mut r = r.clone();
                    r.updated = None;
                    r.created = None;
                    r
                })
                .collect::<Vec<_>>()
        };
        if sin(s.doc()) != sin(&fin) || s.doc().catalog.families.all() != fin.catalog.families.all() {
            dif += 1;
            if dif < 3 {
                for (a, b) in sin(s.doc()).iter().zip(sin(&fin)) {
                    if *a != b {
                        println!(
                            "sem {sem}: {} {:?} {:?} fam {:?} | fin {:?} {:?} {:?}",
                            a.code,
                            a.status,
                            a.price.map(|p| p.national),
                            a.family,
                            b.status,
                            b.price.map(|p| p.national),
                            b.family
                        )
                    }
                }
            }
        }
        s.save(&SqliteStore).unwrap();
        let o = Session::open(&SqliteStore, &p).unwrap();
        assert_eq!(sin(o.doc()), sin(s.doc()));
        for _ in 0..pasos {
            s.undo().unwrap();
        }
    }
    println!("familias que se quedan al deshacer: {avisos} de 60; rehacer distinto: {dif} de 60");
    assert_eq!(dif, 0);
}
/// P-10, P-11: cada condición de negación y vacío contra un cálculo aparte, columna por columna.
#[test]
fn p11_negaciones() {
    let mut d = demo::demo_document();
    let i = id(&d, "MAT-003").unwrap();
    let s = arma(&d, "Clave\tCosto nacional MXN\nMAT-003\t0", None, None, None);
    plan(&d.catalog, &s, Utc::now(), hoy()).command.unwrap().apply(&mut d).unwrap();
    let c = CostTable::compute(&d.catalog, d.info.rounding.strategy);
    let l = ResourceList::All;
    let ver = |col, op, v: &str| {
        build(
            &d.catalog,
            &c,
            l,
            &ListQuery {
                filters: vec![ListFilter { column: col, op, value: v.into(), second: String::new() }],
                ..Default::default()
            },
            None,
        )
        .ids
        .into_iter()
        .collect::<BTreeSet<_>>()
    };
    let todos: BTreeSet<_> = d.catalog.resources.all().iter().map(|r| r.id).collect();
    for (col, v) in [
        (C::NationalCost, "420"),
        (C::ForeignCost, "42"),
        (C::BaseCost, "420"),
        (C::FinalCost, "420"),
        (C::PriceDate, "01/12/2026"),
        (C::Date, "01/12/2026"),
        (C::Index(1), "1"),
        (C::Family, "Agregados"),
        (C::Subfamily, "x"),
        (C::UserCode, "x"),
        (C::Description, "Arena de río cribada"),
        (C::Unit, "m3"),
        (C::Code, "MAT-002"),
    ] {
        let ig = ver(col, FilterOp::Equals, v);
        assert_eq!(
            ver(col, FilterOp::NotEquals, v),
            todos.difference(&ig).copied().collect(),
            "{} distinto de",
            col.label()
        );
        if operators(&Catalog::default(), col).contains(&FilterOp::NotContains) {
            assert_eq!(
                ver(col, FilterOp::NotContains, v),
                todos.difference(&ver(col, FilterOp::Contains, v)).copied().collect(),
                "{} no contiene",
                col.label()
            );
        }
        assert_eq!(
            ver(col, FilterOp::NotEmpty, ""),
            todos.difference(&ver(col, FilterOp::Empty, "")).copied().collect(),
            "{} vacío",
            col.label()
        );
    }
    assert!(
        !ver(C::NationalCost, FilterOp::Empty, "").contains(&i)
            && ver(C::NationalCost, FilterOp::Equals, "0").contains(&i)
    );
    assert_eq!(FilterOp::Empty.label(), "está vacío");
}
/// C-01: con varios elegidos (separados y con un hueco), cada dato a su recurso y nadie más.
#[test]
fn c01_varios_elegidos() {
    let mut d = demo::demo_document();
    let v = mats(&d);
    let sel: BTreeSet<_> = [v[1], v[4], v[7]].into();
    let t = targets(&v, &sel);
    assert_eq!(t, [v[1], v[4], v[7]]);
    let antes = d.clone();
    let s = Setup::new(
        &d.catalog,
        MAT,
        "11\n\n33\n44\n",
        Place { visible: &vis(MAT), clicked: Some(C::NationalCost), targets: t, copied: None },
    )
    .unwrap();
    let p = plan(&d.catalog, &s, Utc::now(), hoy());
    assert_eq!((p.updated(), p.blank(), p.rejected()), (2, 1, 1));
    p.command.unwrap().apply(&mut d).unwrap();
    let camb: Vec<_> = d
        .catalog
        .resources
        .all()
        .iter()
        .zip(antes.catalog.resources.all())
        .filter(|(a, b)| a.price != b.price)
        .map(|(a, _)| a.code.clone())
        .collect();
    assert_eq!(camb, ["MAT-002", "MAT-008"]);
    assert_eq!(costo(&d, "MAT-008"), "33 / -");
    assert!(targets(&v[2..4], &sel).is_empty(), "elegidos que no se ven");
}
/// P-12, P-13, P-08, P-09, P-18 con datos distintos a los de antes.
#[test]
fn varios() {
    let mut d = demo::demo_document();
    let mut s = arma(
        &d,
        "Clave\tDescripción\tUnidad\tCosto MXN\tFamilia\tSubfamilia\nK-1\ta\tpza\tx\tMala\tUna\nK-1\ta\tpza\t\tMala2\t\nK-1\ta\tpza\t5\tBuena\tDos\nK-1\ta\tpza\t6\tMala3\t",
        None,
        None,
        None,
    );
    s.new_families = true;
    let p = plan(&d.catalog, &s, Utc::now(), hoy());
    assert_eq!((p.created(), p.rejected()), (1, 3));
    let u = p.command.unwrap().apply(&mut d).unwrap().0;
    assert_eq!(costo(&d, "K-1"), "5 / -");
    let f = &d.catalog.families;
    assert!(
        f.find(None, "Buena").is_some_and(|b| f.find(Some(b), "Dos").is_some())
            && ["Mala", "Mala2", "Mala3"].iter().all(|m| f.find(None, m).is_none())
    );
    u.apply(&mut d).unwrap();
    assert!(d.catalog.families.find(None, "Buena").is_none() && id(&d, "K-1").is_none());
    let ln = "Primera \"línea\"\nsegunda\tcon tab\n\ntercera";
    let mut r = d.catalog.resources.get(id(&d, "MAT-005").unwrap()).unwrap().clone();
    r.description = ln.replace('\t', " ");
    d.catalog.replace_resource(r).unwrap();
    let c = CostTable::compute(&d.catalog, d.info.rounding.strategy);
    for cr in [false, true] {
        let t = to_tsv(&d.catalog, &c, &vis(MAT), &mats(&d), true);
        let t = if cr { t.replace('\n', "\r\n") } else { t };
        let s = arma(&d, &t, None, None, None);
        let p = plan(&d.catalog, &s, Utc::now(), hoy());
        assert_eq!(
            (p.same(), p.updated(), p.rejected()),
            (9, 0, 0),
            "cr {cr} {:?}",
            p.rows.iter().map(|r| &r.detail).collect::<Vec<_>>()
        );
    }
    // porcentual por posición, junto con otra columna, y deshacer con historial
    let i = id(&d, "MAT-004").unwrap();
    let h = d.catalog.prices.of(i).map_or(0, |h| h.records().len());
    let antes = d.clone();
    let s = arma(&d, "(%)m\tAcero\n(%)mo\tEléctrico", Some("MAT-004"), Some(C::Unit), None);
    let p = plan(&d.catalog, &s, Utc::now(), hoy());
    assert_eq!((p.updated(), p.losing_cost()), (2, 2), "{:?}", p.rows);
    let u = p.command.unwrap().apply(&mut d).unwrap().0;
    assert_eq!((costo(&d, "MAT-004").as_str(), d.catalog.prices.of(i).unwrap().records().len()), ("sin costo", h + 1));
    u.apply(&mut d).unwrap();
    assert_eq!(d.catalog.resources.all(), antes.catalog.resources.all());
    assert_eq!(d.catalog.prices.of(i).unwrap().records(), antes.catalog.prices.of(i).unwrap().records());
    let s = arma(&d, "Clave\tCompuesto\nMAT-004\tno\nMAT-005\t+\nMAT-006\t", None, None, None);
    let p = plan(&d.catalog, &s, Utc::now(), hoy());
    assert_eq!((p.updated(), p.same()), (1, 2), "{:?}", p.rows);
}

/// P-22: qué daños de la tabla de columnas dejan abrir, que el archivo no cambie, que se pueda
/// guardar después sin perder nada, y que ningún otro daño quede escondido.
#[test]
fn p22_tabla_de_columnas() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("x.neodapus");
    let mut doc = demo::demo_document();
    let mut c = ResourceColumns::initial(MAT);
    c.reverse();
    doc.resource_columns.set(MAT, c).ok();
    SqliteStore.save(&p, &doc).unwrap();
    let bueno = std::fs::read(&p).unwrap();
    let q = rusqlite::Connection::open(&p).unwrap();
    println!(
        "columnas guardadas {}",
        q.query_row("select count(*) from resource_column", [], |r| r.get::<_, i64>(0)).unwrap()
    );
    let trg: Vec<String> = q
        .prepare(
            "select name from sqlite_master where type='trigger' and (tbl_name='resource' or tbl_name='price_record')",
        )
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(|x| x.unwrap())
        .collect();
    drop(q);
    for (n, sql, abre) in [
        (
            "clave desconocida",
            "PRAGMA ignore_check_constraints=1; UPDATE resource_column SET key='zz' WHERE sort_index=2",
            true,
        ),
        ("lista desconocida", "UPDATE resource_column SET list='zz'", true),
        ("faltan renglones", "DELETE FROM resource_column WHERE sort_index=3", true),
        ("ancho negativo", "PRAGMA ignore_check_constraints=1; UPDATE resource_column SET width=-5", true),
        ("texto en el ancho", "PRAGMA ignore_check_constraints=1; UPDATE resource_column SET width='a'", true),
        ("sin la tabla", "DROP TABLE resource_column", true),
        ("otra forma de tabla", "DROP TABLE resource_column; CREATE TABLE resource_column (x TEXT)", true),
        ("vacía", "DELETE FROM resource_column", true),
    ] {
        std::fs::write(&p, &bueno).unwrap();
        let k = rusqlite::Connection::open(&p).unwrap();
        if let Err(e) = k.execute_batch(sql) {
            println!("{n}: SQLite no deja: {e}");
            continue;
        }
        drop(k);
        let b = std::fs::read(&p).unwrap();
        match Session::open(&SqliteStore, &p) {
            Err(e) => {
                println!("{n}: NO ABRE {e}");
                assert!(!abre)
            }
            Ok(mut s) => {
                println!("{n}: abre, avisos {}", s.notices().len());
                assert_eq!(std::fs::read(&p).unwrap(), b, "{n}");
                assert_eq!((s.doc().catalog.clone(), &s.doc().budget), (doc.catalog.clone(), &doc.budget));
                // guardar otro cambio, sin tocar columnas
                s.execute(Command::AddFamily { parent: None, name: "Otra".into() }).unwrap();
                match s.save(&SqliteStore) {
                    Ok(_) => {
                        let o = Session::open(&SqliteStore, &p).unwrap();
                        println!("   guardar otro cambio: bien; al reabrir avisos {}", o.notices().len());
                        assert_eq!(o.doc().catalog, s.doc().catalog)
                    }
                    Err(e) => println!(
                        "   guardar otro cambio: ERROR {e}; el archivo queda igual: {}",
                        std::fs::read(&p).unwrap() == b
                    ),
                }
                let copia = dir.path().join("copia.neodapus");
                println!(
                    "   guardar como: {:?}",
                    s.save_as(&SqliteStore, &copia).map(|_| ()).map_err(|e| e.to_string())
                );
            }
        }
    }
    // junto con otro daño, no abre
    for t in trg.iter().take(6) {
        std::fs::write(&p, &bueno).unwrap();
        let k = rusqlite::Connection::open(&p).unwrap();
        k.execute_batch(&format!("DROP TRIGGER {t}; UPDATE resource_column SET list='zz'")).unwrap();
        drop(k);
        assert!(Session::open(&SqliteStore, &p).is_err(), "sin {t}");
    }
    for sql in [
        "PRAGMA foreign_keys=0; PRAGMA ignore_check_constraints=1; UPDATE resource_column SET list='zz'; UPDATE budget_node SET quantity='x' WHERE quantity IS NOT NULL",
        "UPDATE resource_column SET list='zz'; DROP TABLE price_record",
        "UPDATE resource_column SET list='zz'; UPDATE project SET name=''",
    ] {
        std::fs::write(&p, &bueno).unwrap();
        let k = rusqlite::Connection::open(&p).unwrap();
        if let Err(e) = k.execute_batch(sql) {
            println!("SQLite no deja: {e}");
            continue;
        }
        drop(k);
        println!("{}: {}", sql.split(';').next_back().unwrap(), Session::open(&SqliteStore, &p).is_err());
    }
}
#[test]
fn p22_acomodar_y_guardar() {
    let dir = tempfile::tempdir().unwrap();
    for sql in [
        "DROP TABLE resource_column",
        "UPDATE resource_column SET list='zz'",
        "DROP TABLE resource_column; CREATE TABLE resource_column (x TEXT)",
    ] {
        let p = dir.path().join("y.neodapus");
        let _ = std::fs::remove_file(&p);
        let mut doc = demo::demo_document();
        let mut c = ResourceColumns::initial(MAT);
        c.reverse();
        doc.resource_columns.set(MAT, c.clone()).ok();
        SqliteStore.save(&p, &doc).unwrap();
        let k = rusqlite::Connection::open(&p).unwrap();
        k.execute_batch(sql).unwrap();
        drop(k);
        let b = std::fs::read(&p).unwrap();
        let mut s = Session::open(&SqliteStore, &p).unwrap();
        s.execute(Command::SetResourceColumns { list: MAT, columns: c }).unwrap();
        let r = s.save(&SqliteStore).map(|_| ()).map_err(|e| e.to_string());
        // Se repara al guardar: reabre sin avisos y con las columnas como se acomodaron.
        assert_eq!((&r, std::fs::read(&p).unwrap() == b), (&Ok(()), false), "{sql}");
        let again = Session::open(&SqliteStore, &p).unwrap();
        assert_eq!((again.notices().len(), again.doc() == s.doc()), (0, true), "{sql}");
    }
}
