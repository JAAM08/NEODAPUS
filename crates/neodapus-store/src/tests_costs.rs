//! Monedas y fórmulas de costo en el archivo (`docs/DISEÑO_M1.2.md` §10,
//! M1.2.2): el historial frente a los parámetros vigentes, siempre cerrando y
//! abriendo, y el guardado de monedas y fórmulas.

use std::path::Path;

use neodapus_app::command::ResourceFormulas;
use neodapus_app::{Command, ProjectDocument, ProjectStore, Session};
use neodapus_domain::*;

use crate::SqliteStore;
use crate::testkit::*;
use crate::tests_in_place::check_file;
use crate::tests_m11::rich_document;
use ResourceKind as K;

fn euros(tc_n: &str, tc_e: &str) -> CurrencySet {
    CurrencySet {
        project: Currency::described("EUR", "1".parse().unwrap()),
        national: Currency::described("MXN", tc_n.parse().unwrap()),
        foreign: Some(Currency::described("USD", tc_e.parse().unwrap())),
    }
}

/// Obra del ejemplo 2 de §4.3, con 1 000 MXN y 55 USD en `M1`, sin fórmulas.
fn example(path: &Path) -> ResourceId {
    let mut c = Catalog { currencies: euros("20", "1.10"), ..Catalog::default() };
    let both = CapturedPrice { foreign: Some(money("55")), ..price("1000") };
    let id = add(&mut c, Resource { price: Some(both), ..res(1, K::Material, "M1") });
    add(&mut c, res(2, K::Labor, "L1"));
    SqliteStore.save(path, &project(c)).unwrap();
    id
}

fn general(part: CostPart, expression: &str) -> Command {
    Command::SetCostFormula { kind: K::Material, part, expression: expression.into() }
}

fn own(id: ResourceId, national: &str, index4: &str) -> Command {
    let mut indices = [None; 6];
    indices[3] = Some(index4.parse().unwrap());
    let updated = Some(at(50));
    let f = ResourceFormulas { id, national: national.into(), foreign: String::new(), indices, updated };
    Command::SetResourceFormulas(Box::new(f))
}

fn currencies(tc_n: &str, tc_e: &str) -> Command {
    Command::SetCurrencies { set: Box::new(euros(tc_n, tc_e)), keep_amounts: false }
}

/// Abre la obra y comprueba que no trae avisos ni correcciones.
fn reopen(path: &Path) -> Session {
    let s = Session::open(&SqliteStore, path).unwrap();
    assert!(!s.is_dirty() && s.notices().is_empty(), "{:?}", s.notices());
    s
}

#[test]
fn parameters_change_the_result_but_never_the_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("historial.neodapus");
    let id = example(&path);

    // Registrar un precio: el segundo registro, con su fotografía.
    let mut doc = SqliteStore.load(&path).unwrap();
    doc.catalog.formulas.set(K::Material, CostPart::National, "max(costo, 60)").unwrap();
    let captured = CapturedPrice { national: Some(money("1200")), foreign: Some(money("55")), date: day(20) };
    reprice(&mut doc.catalog, id, captured, PriceChange::Captured, None);
    SqliteStore.save(&path, &doc).unwrap();
    let mut s = reopen(&path);
    let history = s.doc().catalog.prices.clone();
    let records = history.of(id).unwrap().records().to_vec();
    assert_eq!(records.len(), 2);
    // Alta: 1000/20 + 55/1.10. Captura: max(1200/20, 60) + 50.
    assert_eq!((records[0].base_cost, &records[0].final_cost), (money("100"), &Ok(money("100"))));
    assert_eq!((records[1].base_cost, &records[1].final_cost), (money("110"), &Ok(money("110"))));
    assert_eq!(records[1].snapshot.formula_national, "max(costo, 60)");

    let foreign = "redondear(costo * (1 + indice4), 0)";
    // (cambio, costo base, costo final) calculados a mano.
    let steps: Vec<(Command, &str, Result<&str, &str>)> = vec![
        (currencies("10", "1.10"), "170", Ok("170")), // max(120, 60) + 50
        (currencies("10", "2.20"), "145", Ok("145")), // 120 + 25
        (general(CostPart::National, "costo * 1.5"), "145", Ok("205")), // 180 + 25
        (general(CostPart::Foreign, foreign), "145", Err("el índice 4 no está capturado")),
        (own(id, "", "0.10"), "145", Ok("208")),          // 180 + redondear(27.5)
        (own(id, "costo + 1", "0.10"), "145", Ok("149")), // 121 + 28
        (own(id, "costo + 1", "0.30"), "145", Ok("154")), // 121 + redondear(32.5)
        (currencies("24", "1.10"), "100", Ok("116")),     // 51 + redondear(65)
    ];
    for (cmd, base, expected) in steps {
        let what = format!("{cmd:?}");
        s.execute(cmd).unwrap();
        s.save(&SqliteStore).unwrap();
        assert!(s.last_save().unwrap().incremental, "{what}");
        check_file(&path, s.doc());
        s = reopen(&path);
        let c = &s.doc().catalog;
        assert_eq!(c.resources.get(id).unwrap().price, Some(captured), "{what}: el precio es el registrado");
        assert_eq!(c.prices, history, "{what}: los registros siguen idénticos y son los mismos");
        assert!(c.prices.all().all(|r| r.origin != PriceChange::Correction), "{what}");
        let now = s.costs().get(id).unwrap();
        assert_eq!(now.base, Ok(money(base)), "{what}");
        match expected {
            Ok(v) => assert_eq!(now.final_cost, Ok(money(v)), "{what}"),
            Err(why) => assert!(now.final_cost.as_ref().unwrap_err().contains(why), "{what}"),
        }
    }
    // El siguiente precio sí toma los parámetros nuevos en su fotografía.
    let mut doc = s.doc().clone();
    reprice(&mut doc.catalog, id, CapturedPrice { date: day(21), ..captured }, PriceChange::Captured, None);
    let last = doc.catalog.prices.of(id).unwrap().last().unwrap();
    assert_eq!((last.snapshot.factor_national, &last.final_cost), ("24".parse().unwrap(), &Ok(money("116"))));
    assert_eq!(last.snapshot.formula_national_source, FormulaSource::Particular);
}

#[test]
fn a_sheet_that_differs_from_its_history_is_corrected_with_its_formula() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("corregir.neodapus");
    let id = example(&path);
    let mut doc = SqliteStore.load(&path).unwrap();
    doc.catalog.formulas.set(K::Material, CostPart::National, "costo * 2").unwrap();
    doc.catalog.formulas.set(K::Labor, CostPart::National, "costo * indice1").unwrap();
    SqliteStore.save(&path, &doc).unwrap();
    // Solo cambió la fórmula desde el último registro: no es una diferencia.
    reopen(&path);
    // Ahora la ficha sí difiere, en los dos recursos.
    tamper(&path, "UPDATE resource SET cost_national = '400'");
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    assert!(s.is_dirty() && s.notices().len() == 1, "{:?}", s.notices());
    let c = &s.doc().catalog;
    let last = c.prices.of(id).unwrap().last().unwrap();
    // 400/20 × 2 + 50; la ficha no cambia.
    assert_eq!((last.origin, &last.final_cost), (PriceChange::Correction, &Ok(money("90"))));
    assert_eq!((last.captured.national, last.previous.unwrap().national), (Some(money("400")), Some(money("1000"))));
    assert_eq!(c.resources.get(id).unwrap().price.unwrap().national, Some(money("400")));
    // Con error de fórmula también se registra, con el motivo.
    let labor = c.prices.of(id_of(c, K::Labor, "L1")).unwrap().last().unwrap();
    assert_eq!(labor.origin, PriceChange::Correction);
    assert!(labor.final_cost.as_ref().unwrap_err().contains("el índice 1 no está capturado"));
    let records = c.prices.len();
    s.save(&SqliteStore).unwrap();
    assert_eq!(reopen(&path).doc().catalog.prices.len(), records, "una sola vez");
}

#[test]
fn currencies_and_formulas_are_saved_in_place_and_undone_after_saving() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("monedas.neodapus");
    let mut c = Catalog::default();
    add(&mut c, res(1, K::Material, "M1"));
    SqliteStore.save(&path, &project(c)).unwrap();
    let mut s = reopen(&path);
    let start = s.doc().clone();
    let usd = Currency { name: "Dólar 'EE. UU.' ñ".into(), ..Currency::described("USD", "0.05".parse().unwrap()) };
    let with_usd = CurrencySet { foreign: Some(usd), ..CurrencySet::default() };
    let steps = [
        (Command::SetCurrencies { set: Box::new(with_usd), keep_amounts: false }, 1),
        (general(CostPart::Foreign, "costo_nacional + costo"), 1),
        (general(CostPart::Foreign, "costo"), 1),
        (general(CostPart::Foreign, ""), 1),
        (Command::SetCurrencies { set: Box::default(), keep_amounts: false }, 1),
    ];
    let count = steps.len();
    for (cmd, rows) in steps {
        let what = format!("{cmd:?}");
        s.execute(cmd).unwrap();
        s.save(&SqliteStore).unwrap();
        let report = s.last_save().unwrap();
        assert!(report.incremental && report.rows_written == rows, "{what}: {report:?}");
        check_file(&path, s.doc());
    }
    assert_eq!(s.doc(), &start);
    // Deshacer después de guardar, guardando cada paso: solo cambian los derivados.
    for _ in 0..count {
        s.undo().unwrap();
        s.save(&SqliteStore).unwrap();
        check_file(&path, s.doc());
        assert_eq!(s.doc().catalog.prices, start.catalog.prices);
    }
    assert_eq!(reopen(&path).doc(), &start);
}

#[test]
fn a_previous_project_keeps_its_costs_and_its_rate_can_be_corrected() {
    // Obra de M1.1 con moneda secundaria a 20 pesos por dólar.
    let dir = tempfile::tempdir().unwrap();
    let (new, old) = (dir.path().join("nueva.neodapus"), dir.path().join("m11.neodapus"));
    let mut c = Catalog::default();
    let id = add(&mut c, res(1, K::Material, "M1"));
    let mut doc = project(c);
    doc.info.financial.secondary_currency = Some("USD".into());
    doc.info.financial.exchange_rate = "20".parse().unwrap();
    SqliteStore.save(&new, &doc).unwrap();
    write_as_schema(&new, &old, 4);
    let mut s = Session::open(&SqliteStore, &old).unwrap();
    assert!(s.notices().iter().any(|n| n.contains("0.05 USD por 1 MXN")), "{:?}", s.notices());
    assert_eq!(s.costs().get(id).unwrap().final_cost, Ok(money("100")));
    let legacy = s.doc().info.financial.clone();
    let mut set = s.doc().catalog.currencies.clone();
    set.foreign.as_mut().unwrap().factor = "0.054054054054".parse().unwrap();
    s.execute(Command::SetCurrencies { set: Box::new(set.clone()), keep_amounts: false }).unwrap();
    s.save(&SqliteStore).unwrap();
    let s = reopen(&old);
    assert_eq!((&s.doc().catalog.currencies, &s.doc().info.financial), (&set, &legacy), "lo de M1.1 queda sin uso");
    assert_eq!(s.doc().catalog.prices.len(), 1);
}

/// C31 con los datos de esta entrega: dos sesiones que cambian monedas y fórmulas.
#[test]
fn two_sessions_changing_currencies_and_formulas_do_not_overwrite_each_other() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("compartida.neodapus");
    let id = example(&path);
    let changes = [
        currencies("25", "1.10"),
        general(CostPart::National, "costo * 2"),
        general(CostPart::Foreign, "costo * 3"),
        own(id, "costo + 1", "0.5"),
    ];
    for (i, theirs) in changes.iter().enumerate() {
        for (j, mine) in changes.iter().enumerate() {
            example(&path);
            let (mut a, mut b) = (reopen(&path), reopen(&path));
            b.execute(theirs.clone()).unwrap();
            b.save(&SqliteStore).unwrap();
            let bytes = std::fs::read(&path).unwrap();
            a.execute(mine.clone()).unwrap();
            let e = a.save(&SqliteStore).unwrap_err().to_string();
            assert!(e.contains("otra sesión modificó este archivo"), "{i} contra {j}: {e}");
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "{i} contra {j}: el archivo no cambia");
            assert!(a.is_dirty(), "{i} contra {j}: lo propio sigue sin guardar");
            assert_eq!(reopen(&path).doc(), b.doc(), "{i} contra {j}: queda lo de la otra sesión");
        }
    }
}

/// Lo que un archivo alterado por fuera puede traer: o no abre, o se ve el error.
/// Nunca un costo inventado.
#[test]
fn a_tampered_factor_or_formula_never_gives_an_invented_cost() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("alterada.neodapus");
    let id = example(&path);
    let mut s = reopen(&path);
    s.execute(general(CostPart::National, "costo * 2")).unwrap();
    s.save(&SqliteStore).unwrap();
    let good = std::fs::read(&path).unwrap();
    for sql in [
        "UPDATE currency SET factor = '0' WHERE role = 'nacional'",
        "UPDATE currency SET factor = '-20' WHERE role = 'nacional'",
        "UPDATE currency SET factor = 'x' WHERE role = 'nacional'",
        "UPDATE currency SET factor = NULL WHERE role = 'nacional'",
        "UPDATE currency SET factor = '2' WHERE role = 'obra'",
        "DELETE FROM currency WHERE role = 'nacional'",
        "DELETE FROM currency WHERE role = 'extranjera'",
        "UPDATE cost_formula SET expression = NULL",
        "UPDATE cost_formula SET expression = ''",
        "UPDATE cost_formula SET part = 'otra'",
    ] {
        std::fs::write(&path, &good).unwrap();
        let written = conn(&path).execute_batch(&format!("PRAGMA ignore_check_constraints = ON; {sql}"));
        // Si SQLite la dejó pasar, la obra no abre.
        if written.is_ok() {
            assert!(SqliteStore.load(&path).is_err(), "{sql}");
        }
    }
    // Una fórmula que el programa no aceptaría abre con su error a la vista.
    for (bad, why) in [("costo final * 2", "ciclo"), ("precio * 2", "referencia inexistente"), ("costo *", "")] {
        std::fs::write(&path, &good).unwrap();
        conn(&path).execute("UPDATE cost_formula SET expression = ?1", [bad]).unwrap();
        let s = Session::open(&SqliteStore, &path).unwrap();
        let cost = s.costs().get(id).unwrap();
        assert_eq!(cost.base, Ok(money("100")), "{bad}: el costo base no depende de la fórmula");
        assert!(cost.final_cost.as_ref().unwrap_err().contains(why), "{bad}: {:?}", cost.final_cost);
        let errors = s.issues().iter().filter(|i| i.severity == neodapus_app::Severity::Error).count();
        assert_eq!(errors, 2, "{bad}: la fórmula general y el recurso: {:?}", s.issues());
    }
}

/// D-070: un cambio de código aceptado no mueve ningún importe del archivo, y las
/// cotizaciones y versiones congeladas lo impiden también después de abrir.
#[test]
fn an_accepted_change_of_currency_code_leaves_every_stored_amount_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("codigo.neodapus");
    let mut doc = ProjectDocument { catalog: rich_catalog(FileKind::Project), ..rich_document() };
    let quotes = doc.catalog.quotes.len();
    assert!(quotes == 2 && doc.versions.all().iter().any(|v| !v.budget.concepts().is_empty()));
    let old = doc.catalog.currencies.clone();
    // Las dos cotizaciones, una en cada moneda, impiden sustituir la nacional y la extranjera.
    let code = |role: CurrencyRole| {
        let mut new = old.clone();
        let c = match role {
            CurrencyRole::Project => &mut new.project,
            CurrencyRole::National => &mut new.national,
            CurrencyRole::Foreign => new.foreign.as_mut().unwrap(),
        };
        c.code = "CAD".into();
        if role == CurrencyRole::National {
            new.national.factor = "0.07".parse().unwrap();
        }
        if role == CurrencyRole::Project && new.national.factor == 1.into() {
            new.national.factor = "13.5".parse().unwrap();
        }
        Command::SetCurrencies { set: Box::new(new), keep_amounts: true }
    };
    for v in doc.versions.all().iter().map(|v| v.id).collect::<Vec<_>>() {
        doc.versions.set_frozen(v, false).unwrap();
    }
    SqliteStore.save(&path, &doc).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    for role in [CurrencyRole::National, CurrencyRole::Foreign] {
        let e = s.execute(code(role)).unwrap_err().to_string();
        assert!(e.contains("1 cotización(es)"), "{e}");
    }
    let before = tables(&path);
    s.execute(code(CurrencyRole::Project)).unwrap();
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    let after = tables(&path);
    for (table, rows) in &before {
        match table.as_str() {
            "currency" => assert_ne!(rows, &after[table]),
            "app_meta" => {}
            _ => assert_eq!(rows, &after[table], "{table} queda idéntica"),
        }
    }
    // Una versión congelada con precios en la moneda anterior lo impide.
    let mut doc = SqliteStore.load(&path).unwrap();
    let id = doc.versions.all().iter().find(|v| !v.budget.concepts().is_empty()).unwrap().id;
    doc.versions.set_frozen(id, true).unwrap();
    SqliteStore.save(&path, &doc).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let back = Command::SetCurrencies { set: Box::new(old), keep_amounts: true };
    assert!(s.execute(back).unwrap_err().to_string().contains("versión congelada"));
}

/// Una obra de M1.1 con un código que no es de tres letras, desde su archivo: con un
/// documento protegido no se puede cambiar; sin él sí, con la casilla.
#[test]
fn an_old_file_with_a_malformed_code_protects_its_documents_too() {
    let dir = tempfile::tempdir().unwrap();
    let pesos_to_mxn = |s: &Session| {
        let old = &s.doc().catalog.currencies;
        assert_eq!((old.project.code.as_str(), old.national.code.as_str()), ("PESOS", "PESOS"));
        let set = CurrencySet {
            project: Currency::described("MXN", 1.into()),
            national: Currency::described("MXN", 1.into()),
            foreign: old.foreign.clone(),
        };
        Command::SetCurrencies { set: Box::new(set), keep_amounts: true }
    };
    // Versión congelada con precios, en un archivo de esquema 4.
    let mut doc = rich_document();
    doc.info.financial.currency = "PESOS".into();
    doc.info.financial.secondary_currency = None;
    for v in doc.versions.all().iter().map(|v| v.id).collect::<Vec<_>>() {
        doc.versions.set_frozen(v, true).unwrap();
    }
    for frozen in [true, false] {
        if !frozen {
            for v in doc.versions.all().iter().map(|v| v.id).collect::<Vec<_>>() {
                doc.versions.set_frozen(v, false).unwrap();
            }
        }
        let (new, old) =
            (dir.path().join(format!("n{frozen}.neodapus")), dir.path().join(format!("v{frozen}.neodapus")));
        SqliteStore.save(&new, &doc).unwrap();
        write_as_schema(&new, &old, 4);
        let mut s = Session::open(&SqliteStore, &old).unwrap();
        let before = s.doc().clone();
        let result = s.execute(pesos_to_mxn(&s));
        if frozen {
            let e = result.unwrap_err().to_string();
            assert!(e.contains("versión congelada") && e.contains("PESOS"), "{e}");
            assert_eq!(s.doc(), &before);
        } else {
            result.unwrap();
        }
    }
    // Cotización nacional, en un archivo ya actualizado.
    let path = dir.path().join("cotizacion.neodapus");
    let mut doc = project(rich_catalog(FileKind::Project));
    for c in [&mut doc.catalog.currencies.project, &mut doc.catalog.currencies.national] {
        *c = Currency::described("PESOS", 1.into());
    }
    SqliteStore.save(&path, &doc).unwrap();
    let mut s = reopen(&path);
    let before = s.doc().clone();
    let e = s.execute(pesos_to_mxn(&s)).unwrap_err().to_string();
    assert!(e.contains("1 cotización(es) están en PESOS"), "{e}");
    assert_eq!(s.doc(), &before);
}

/// Una obra de M1.1 sin moneda no toma MXN en silencio: abre con un aviso que dice
/// qué quedó en esa moneda, y ningún número cambia.
#[test]
fn an_old_project_without_a_currency_opens_with_a_warning() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = rich_document();
    doc.info.financial.secondary_currency = None;
    let prices = |b: &Budget| b.concepts().iter().map(|n| n.unit_price).collect::<Vec<_>>();
    let priced = |b: &Budget| prices(b).iter().filter(|p| !p.is_zero()).count();
    let ids: Vec<_> = doc.versions.all().iter().map(|v| v.id).collect();
    doc.versions.set_frozen(ids[0], true).unwrap();
    for (i, code) in ["", "  ", "MXN"].into_iter().enumerate() {
        doc.info.financial.currency = code.into();
        let (new, old) = (dir.path().join(format!("n{i}.neodapus")), dir.path().join(format!("v{i}.neodapus")));
        SqliteStore.save(&new, &doc).unwrap();
        write_as_schema(&new, &old, 4);
        let mut s = Session::open(&SqliteStore, &old).unwrap();
        let notices: Vec<_> =
            s.notices().iter().filter(|n| n.contains("moneda: se tomó") || n.starts_with("En MXN")).cloned().collect();
        let after = s.doc();
        assert_eq!(after.catalog.currencies.project.code, "MXN");
        assert_eq!(prices(&after.budget), prices(&doc.budget));
        for (a, b) in after.versions.all().iter().zip(doc.versions.all()) {
            assert_eq!((prices(&a.budget), a.frozen), (prices(&b.budget), b.frozen));
        }
        if code == "MXN" {
            assert!(notices.is_empty(), "{notices:?}");
            continue;
        }
        let [detail, n] = &notices[..] else { panic!("faltan avisos: {:?}", s.notices()) };
        let (sheet, versions) =
            (priced(&doc.budget), doc.versions.all().iter().map(|v| priced(&v.budget)).sum::<usize>());
        let frozen = doc.versions.all().iter().filter(|v| v.frozen && priced(&v.budget) > 0).count();
        assert!(sheet > 0 && versions > 0 && frozen > 0);
        assert!(detail.contains(&format!("{sheet} precio(s) unitario(s) del presupuesto")), "{detail}");
        assert!(detail.contains(&format!("{versions} de versiones guardadas")), "{detail}");
        assert!(n.contains("La obra no tenía moneda: se tomó MXN"), "{n}");
        assert!(
            n.contains(&format!("{frozen} versión(es) congelada(s) con precios")) && n.contains("sin guardar"),
            "{n}"
        );
        // Es el que se queda en la barra de estado; los dos se ven en Validación, y al
        // guardar y abrir ya no se repiten.
        assert_eq!(s.notices().last(), Some(n));
        assert!(notices.iter().all(|n| s.issues().iter().any(|i| &i.message == n)));
        s.save(&SqliteStore).unwrap();
        reopen(&old);
    }
}

/// Contenido de cada tabla del archivo, como texto.
fn tables(path: &Path) -> std::collections::BTreeMap<String, Vec<String>> {
    let c = conn(path);
    let list = |sql: &str, f: &dyn Fn(&rusqlite::Row<'_>) -> String| -> Vec<String> {
        let mut st = c.prepare(sql).unwrap();
        st.query_map([], |r| Ok(f(r))).unwrap().map(Result::unwrap).collect()
    };
    let names = list("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name", &|r| r.get(0).unwrap());
    let row = |r: &rusqlite::Row<'_>| {
        (0..r.as_ref().column_count()).map(|i| format!("{:?}|", r.get_ref(i).unwrap())).collect::<String>()
    };
    names.into_iter().map(|n| (n.clone(), list(&format!("SELECT * FROM \"{n}\" ORDER BY rowid"), &row))).collect()
}
