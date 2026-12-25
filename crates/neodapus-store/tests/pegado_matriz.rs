//! Matriz de casos del pegado de recursos que pidió Antonio (24/12/2026, §6): todas las
//! combinaciones de encabezado, clave, renglones y columnas vacíos, monedas, unidades,
//! recursos nuevos y existentes, columnas movidas u ocultas, y ninguno, uno o varios errores.
//!
//! Lo esperado se lleva en una hoja aparte (`Row`), sin usar las funciones del pegado. En
//! cada caso se revisa qué recurso recibió cada dato, qué campo cambió, el importe y su
//! moneda, qué renglones se rechazaron, el historial, guardar y abrir, deshacer y rehacer.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::resource_paste::{Doubt, Outcome, Place, Setup, Start, plan};
use neodapus_app::resources::ResourceForm;
use neodapus_app::{ProjectDocument, Session};
use neodapus_domain::{ResourceColumn as C, *};
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;

const MATERIALS: ResourceList = ResourceList::Kind(ResourceKind::Material);

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
}
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}
fn dec(s: &str) -> Decimal {
    s.parse().unwrap()
}

/// Lo que se espera de un recurso: descripción, unidad, pesos y dólares.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    description: String,
    unit: String,
    pesos: Option<Decimal>,
    dollars: Option<Decimal>,
}
type Sheet = BTreeMap<String, Row>;

/// Seis materiales, M-1 a M-6, que cuestan 100 a 600 pesos; la obra captura MXN y USD.
fn start() -> (Session, Sheet) {
    let mut doc = ProjectDocument::default();
    doc.catalog.currencies.foreign = Some(Currency::described("USD", dec("0.05")));
    let mut s = Session::from_document(doc, None);
    let mut sheet = Sheet::new();
    for i in 1..=6 {
        let mut f = ResourceForm::for_new(ResourceKind::Material, today());
        (f.code, f.description) = (format!("M-{i}"), format!("Material {i}"));
        (f.unit, f.national) = ("pza".into(), format!("{i}00"));
        let c = f.command(&s.doc().catalog, now(), today()).unwrap().unwrap();
        s.execute(c).unwrap();
        let pesos = Some(Decimal::from(i * 100));
        let row = Row { description: f.description, unit: f.unit, pesos, dollars: None };
        sheet.insert(format!("M-{i}"), row);
    }
    (s, sheet)
}

fn read(s: &Session) -> Sheet {
    let one = |r: &Resource| Row {
        description: r.description.clone(),
        unit: r.unit.clone(),
        pesos: r.price.and_then(|p| p.national).map(|m| m.0.normalize()),
        dollars: r.price.and_then(|p| p.foreign).map(|m| m.0.normalize()),
    };
    s.doc().catalog.resources.all().iter().map(|r| (r.code.clone(), one(r))).collect()
}

fn records(s: &Session) -> BTreeMap<String, Vec<PriceRecord>> {
    let c = &s.doc().catalog;
    let of = |r: &Resource| c.prices.of(r.id).map(|h| h.records().to_vec()).unwrap_or_default();
    c.resources.all().iter().map(|r| (r.code.clone(), of(r))).collect()
}

/// Las columnas a la vista: las de fábrica, movidas, y con la descripción oculta.
const VIEWS: [&[C]; 3] = [
    &[C::Status, C::Code, C::Description, C::Unit, C::Family, C::NationalCost, C::ForeignCost],
    &[C::Code, C::Unit, C::ForeignCost, C::Subfamily, C::NationalCost, C::Description],
    &[C::Code, C::NationalCost, C::Family, C::Unit, C::ForeignCost],
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Unit {
    Same,
    Other,
    /// De unidad normal a porcentual, sin importe: pierde su costo.
    Percent,
    /// Lo mismo, pero con un importe: se rechaza.
    PercentWithCost,
}

#[derive(Clone, Copy, Debug)]
struct Case {
    header: Option<(&'static str, &'static str)>,
    with_code: bool,
    gaps: usize,
    view: usize,
    unit: Unit,
    errors: usize,
}

/// Pega un caso y revisa todo. Dice en qué terminó.
fn run(case: Case, base: &(Session, Sheet), store: Option<&std::path::Path>) -> &'static str {
    let label = format!("{case:?}");
    let mut s = Session::from_document(base.0.doc().clone(), None);
    let mut hope = base.1.clone();
    // El bloque trae las columnas de la vista, seguidas: con la clave o desde la que sigue.
    let view = VIEWS[case.view];
    let code_at = view.iter().position(|c| *c == C::Code).unwrap();
    let columns = &view[if case.with_code { code_at } else { code_at + 1 }..];
    let mut lines: Vec<String> = Vec::new();
    if let Some((national, foreign)) = case.header {
        let title = |c: &C| match c {
            C::NationalCost => national,
            C::ForeignCost => foreign,
            c => c.label(),
        };
        lines.push(columns.iter().map(title).collect::<Vec<_>>().join("\t"));
    }
    let skip = lines.len();
    let has = |c: C| columns.contains(&c);
    let (mut refused, mut priced) = (Vec::new(), Vec::new());
    let mut row_of = 0; // el lugar del renglón, con los vacíos incluidos
    for i in 0..4_usize {
        // Uno o dos renglones vacíos en medio: el dato que sigue conserva su recurso.
        if i == 2 {
            for _ in 0..case.gaps {
                lines.push("\t".repeat(columns.len() - 1));
                row_of += 1;
            }
        }
        // Con clave, el segundo y el cuarto son recursos nuevos.
        let new = case.with_code && i % 2 == 1;
        let code = match (new, case.with_code) {
            (true, _) => format!("N-{i}"),
            (_, true) => format!("M-{}", 5 - i),
            _ => format!("M-{}", row_of + 1),
        };
        let percent = i == 2 && matches!(case.unit, Unit::Percent | Unit::PercentWithCost);
        let unit = match (percent, case.unit) {
            (true, _) => "(%)mo",
            (_, Unit::Other) => "m",
            _ if new => "pza",
            _ => "",
        };
        let pesos = if percent && case.unit == Unit::Percent { String::new() } else { format!("{}1.5{i}", i + 1) };
        let dollars = if i == 0 { "7.25" } else { "" };
        let bad = case.errors > 0 && i == 1 || case.errors > 1 && i == 0;
        let description = if i == 3 {
            "Cosa nueva 3/4\"".to_string()
        } else if new {
            format!("Nuevo {i}")
        } else {
            String::new()
        };
        let cell = |c: &C| match c {
            C::Code => code.clone(),
            C::Description => description.clone(),
            C::Unit => unit.to_string(),
            C::NationalCost if bad => "N/A".to_string(),
            C::NationalCost => pesos.clone(),
            C::ForeignCost => dollars.to_string(),
            _ => String::new(), // familia y subfamilia: columnas enteras vacías
        };
        let text = columns.iter().map(cell).collect::<Vec<_>>().join("\t");
        lines.push(text);
        row_of += 1;
        let line = lines.len();
        // Se anota lo que debe pasar.
        let no_description = new && !has(C::Description);
        if bad || no_description || percent && case.unit == Unit::PercentWithCost {
            refused.push(line);
            continue;
        }
        let empty = Row { description: String::new(), unit: String::new(), pesos: None, dollars: None };
        let r = hope.entry(code.clone()).or_insert(empty);
        if has(C::Description) && !description.is_empty() {
            r.description = description.trim().to_string();
        }
        if !unit.is_empty() {
            r.unit = unit.into();
        }
        if percent {
            (r.pesos, r.dollars) = (None, None);
        } else {
            r.pesos = Some(dec(&pesos).normalize());
            if !dollars.is_empty() {
                r.dollars = Some(dec(dollars));
            }
        }
        priced.push(code);
    }
    let text = lines.join("\r\n") + "\r\n\r\n";
    // Se elige la celda de donde empieza el bloque y se contesta lo que pregunte.
    let catalog = &s.doc().catalog;
    let targets = catalog.resources.all().iter().map(|r| r.id).collect();
    // Con la clave se elige su celda: sin elegir ninguna, un importe sin encabezado se pregunta
    // (D‑132; lo prueba `pegado_recursos.rs`).
    let clicked = Some(columns[0]);
    let place = Place { visible: view, clicked, targets, copied: None };
    let mut set = Setup::new(catalog, MATERIALS, &text, place).unwrap();
    while let Some(doubt) = set.doubt() {
        assert!(plan(catalog, &set, now(), today()).command.is_none(), "{label}: con duda no se aplica");
        match doubt {
            Doubt::Header => set.set_header(case.header.is_some()),
            Doubt::Second => panic!("{label}: el encabezado es de un renglón"),
            Doubt::Start => set.set_start(if case.with_code { Start::Code } else { Start::Clicked }),
        }
    }
    assert_eq!(set.header(), case.header.is_some(), "{label}");
    // Un costo que no dice su moneda espera a que se elija (D‑131).
    if case.header.is_some_and(|(a, _)| a == "Costo") {
        assert!(set.check().is_err(), "{label}: sin moneda");
        assert!(plan(catalog, &set, now(), today()).command.is_none(), "{label}: sin moneda no se aplica");
        for (column, ..) in set.unnamed() {
            set.set_currency(column, CostPart::National);
        }
    }
    // Sin encabezado, dos columnas de números esperan a que se diga cuál costo es cada una
    // (R‑09, D‑134). La matriz contesta con la columna verdadera.
    if case.header.is_none() && !set.unnamed().is_empty() {
        assert!(plan(catalog, &set, now(), today()).command.is_none(), "{label}: con dos números no se aplica");
        for (column, ..) in set.unnamed() {
            match columns[column] {
                C::NationalCost => set.set_currency(column, CostPart::National),
                C::ForeignCost => set.set_currency(column, CostPart::Foreign),
                c => panic!("{label}: «{}» no es un costo", c.label()),
            }
        }
    }
    // Una moneda que no es de la obra detiene todo el pegado.
    if case.header.is_some_and(|(a, b)| a.contains("EUR") || b.contains("EUR")) {
        assert!(set.check().is_err(), "{label}: euros");
        assert!(plan(catalog, &set, now(), today()).command.is_none(), "{label}: euros");
        return "detenido por la moneda";
    }
    assert_eq!(set.check(), Ok(()), "{label}");
    let p = plan(catalog, &set, now(), today());
    let no: Vec<usize> = p.rows.iter().filter(|r| matches!(r.outcome, Outcome::Reject(_))).map(|r| r.line).collect();
    assert_eq!(no, refused, "{label}: rechazados\n{text}");
    assert_eq!(p.blank(), case.gaps, "{label}: vacíos");
    assert_eq!(p.rows.first().map(|r| r.line), Some(skip + 1), "{label}: numeración");
    let (before, past) = (s.doc().clone(), records(&s));
    let Some(command) = p.command else {
        assert!(priced.is_empty(), "{label}: hay renglones buenos");
        return "sin renglones buenos";
    };
    s.execute(command).unwrap();
    assert_eq!(read(&s), hope, "{label}: cada dato en su recurso y su moneda\n{text}");
    // Un registro nuevo por cada costo que cambió, con su origen; los demás, igual.
    for (code, list) in records(&s) {
        let old = past.get(&code).cloned().unwrap_or_default();
        let grown = usize::from(priced.contains(&code));
        assert_eq!(list.len(), old.len() + grown, "{label}: historial de {code}");
        assert_eq!(list[..old.len()], old[..], "{label}: lo anterior no se toca");
        if let Some(last) = list.last().filter(|_| grown == 1) {
            let of = |m: Option<Money>| m.map(|m| m.0.normalize());
            let now = last.price.as_ref().map(|p| (of(p.captured.national), of(p.captured.foreign)));
            assert_eq!(
                now.unwrap_or_default(),
                (hope[&code].pesos, hope[&code].dollars),
                "{label}: registro de {code}"
            );
            // Quitar un costo tiene su propio origen en el historial (decisión del 23/12/2026).
            let origin = match (past.contains_key(&code), last.price.is_some()) {
                (false, _) => PriceChange::Created,
                (true, true) => PriceChange::Pasted,
                (true, false) => PriceChange::Removed,
            };
            assert_eq!(last.origin, origin, "{label}: origen de {code}");
        }
    }
    let after = s.doc().clone();
    if let Some(path) = store {
        s.save_as(&SqliteStore, path).unwrap();
        assert_eq!(Session::open(&SqliteStore, path).unwrap().doc(), &after, "{label}: guardar y abrir");
        return "aplicado"; // deshacer algo ya guardado agrega un registro; se revisa sin guardar
    }
    let all = |d: &ProjectDocument| {
        let of = |r: &Resource| (r.clone(), d.catalog.prices.of(r.id).map(|h| h.records().to_vec()));
        d.catalog.resources.all().iter().map(of).collect::<Vec<_>>()
    };
    s.undo().unwrap();
    assert_eq!(all(s.doc()), all(&before), "{label}: deshacer");
    s.redo().unwrap();
    assert_eq!(all(s.doc()), all(&after), "{label}: rehacer");
    "aplicado"
}

#[test]
fn every_combination_lands_where_it_says() {
    let base = start();
    let dir = tempfile::tempdir().unwrap();
    let headers = [
        None,
        Some(("Costo nacional MXN", "Costo extranjero USD")),
        Some(("Costo MXN", "Costo USD")),
        Some(("Costo", "Costo USD")),
        Some(("Costo EUR", "Costo extranjero USD")),
        Some(("Costo nacional MXN", "Costo extranjero EUR")),
    ];
    let (mut cases, mut ends) = (0, BTreeMap::new());
    for header in headers {
        for with_code in [true, false] {
            for gaps in 0..3 {
                for view in 0..VIEWS.len() {
                    for unit in [Unit::Same, Unit::Other, Unit::Percent, Unit::PercentWithCost] {
                        for errors in 0..3 {
                            let case = Case { header, with_code, gaps, view, unit, errors };
                            *ends.entry(run(case, &base, None)).or_insert(0) += 1;
                            // Uno de cada siete, además, se guarda y se vuelve a abrir.
                            if cases % 7 == 0 {
                                run(case, &base, Some(&dir.path().join(format!("{cases}.neodapus"))));
                            }
                            cases += 1;
                        }
                    }
                }
            }
        }
    }
    println!("{cases} casos: {ends:?}");
    assert_eq!((cases, ends["detenido por la moneda"]), (1296, 432));
    assert!(ends["aplicado"] > 800, "{ends:?}");
}
