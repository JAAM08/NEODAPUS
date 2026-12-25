//! Lo que encontró la verificación de 6356476 (24/12/2026): R‑01, R‑02 y R‑03, y las variantes
//! que salen de la misma regla. Un importe solo entra cuando su columna y su moneda están
//! dichas: por el encabezado, por la celda elegida si lo pegado cabe exacto, por la copia que
//! se recuerda, o por el usuario en la vista previa. En lo demás se pregunta y no se pega nada
//! (bitácora D‑132). Lo esperado está escrito a mano.

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::ProjectDocument;
use neodapus_app::resource_paste::{Doubt, Place, Plan, Setup, Start, Target, plan};
use neodapus_app::resources::{CellField, ResourceForm};
use neodapus_domain::{ResourceColumn as C, *};

const MATERIALS: ResourceList = ResourceList::Kind(ResourceKind::Material);
const NATIONAL: Target = Target::Cell(CellField::National);
const FOREIGN: Target = Target::Cell(CellField::Foreign);

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
}
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}

/// Obra en pesos con dólares y seis materiales, MAT-001 a MAT-006, de 100 a 600 pesos.
fn site() -> ProjectDocument {
    let mut doc = ProjectDocument::default();
    doc.catalog.currencies.foreign = Some(Currency::described("USD", "0.05".parse().unwrap()));
    for i in 1..=6 {
        let mut f = ResourceForm::for_new(ResourceKind::Material, today());
        (f.code, f.description) = (format!("MAT-00{i}"), format!("Material {i}"));
        (f.unit, f.national) = ("pza".into(), format!("{i}00"));
        f.command(&doc.catalog, now(), today()).unwrap().unwrap().apply(&mut doc).unwrap();
    }
    doc
}

fn view() -> Vec<C> {
    ResourceColumns::initial(MATERIALS).into_iter().filter(|c| c.visible).map(|c| c.column).collect()
}

/// La vista previa al pegar con ese recurso y esa columna elegidos.
fn open(doc: &ProjectDocument, text: &str, at: Option<(usize, C)>) -> Setup {
    let view = view();
    let ids: Vec<ResourceId> = doc.catalog.resources.all().iter().map(|r| r.id).collect();
    let targets = at.map(|(i, _)| ids[i - 1..].to_vec()).unwrap_or_default();
    let to = Place { visible: &view, clicked: at.map(|(_, c)| c), targets, copied: None };
    Setup::new(&doc.catalog, MATERIALS, text, to).expect("trae renglones")
}

fn run(doc: &ProjectDocument, s: &Setup) -> Plan {
    plan(&doc.catalog, s, now(), today())
}

/// «descripción | nacional / extranjero» de cada material.
fn state(doc: &ProjectDocument) -> Vec<String> {
    let n = |m: Option<Money>| m.map_or("-".into(), |m| m.0.normalize().to_string());
    let one = |r: &Resource| {
        let p = r.price.map_or("- / -".into(), |p| format!("{} / {}", n(p.national), n(p.foreign)));
        format!("{} | {p}", r.description)
    };
    doc.catalog.resources.all().iter().map(one).collect()
}

/// Aplica lo que se pueda y dice cómo quedan los costos.
fn costs(doc: &ProjectDocument, s: &Setup) -> Vec<String> {
    let mut doc = doc.clone();
    if let Some(c) = run(&doc, s).command {
        c.apply(&mut doc).unwrap();
    }
    state(&doc).iter().map(|l| l.split(" | ").nth(1).unwrap().to_string()).collect()
}

/// No se puede pegar hasta contestar: el plan está vacío y se dice por qué.
fn stops(doc: &ProjectDocument, s: &Setup, text: &str) {
    let why = s.check();
    assert!(why.is_err(), "se deja pegar sin preguntar: {text:?} en {:?}", s.columns);
    let p = run(doc, s);
    assert!(p.command.is_none() && p.rows.is_empty(), "{text:?}");
}

// ---------------------------------------------------------------- R‑01 · la moneda no está en el primer renglón

const TITLES: [&str; 6] = [
    "LISTA DE PRECIOS 2026",
    "PRECIOS EN USD",
    "LISTA DE PRECIOS 2026\nPRECIOS EN USD, SIN IVA",
    "Proveedor:\tAcero del Bajío\n\nVigencia:\t31/12/2026",
    "Precios en dólares americanos",
    "\n\nLISTA\n",
];

#[test]
fn r01_titles_above_the_header_do_not_hide_the_currency() {
    let doc = site();
    for title in TITLES {
        let text =
            format!("{title}\nClave\tDescripción\tUnidad\tCosto USD\nMAT-001\tUno\tpza\t45\nMAT-002\tDos\tpza\t46");
        let s = open(&doc, &text, None);
        assert_eq!((s.header(), s.doubt(), s.columns[3]), (true, None, FOREIGN), "{title:?}");
        assert_eq!(costs(&doc, &s)[..3], ["100 / 45", "200 / 46", "300 / -"], "{title:?}");
        assert_eq!(run(&doc, &s).rows.len(), 2, "{title:?}: los títulos no se pegan");
        // Con la celda de costo elegida, igual: manda el encabezado.
        let s = open(&doc, &text, Some((3, C::NationalCost)));
        assert_eq!(costs(&doc, &s)[..3], ["100 / 45", "200 / 46", "300 / -"], "{title:?}");
        // Una sola columna, sin clave.
        let s = open(&doc, &format!("{title}\nCosto USD\n45\n46"), Some((1, C::NationalCost)));
        assert_eq!(costs(&doc, &s)[..3], ["100 / 45", "200 / 46", "300 / -"], "{title:?}, una columna");
    }
}

/// Un título que nombra otra moneda pone en duda un costo que no la dice, o que dice otra.
#[test]
fn r01_a_title_in_dollars_stops_the_other_costs() {
    let doc = site();
    for title in ["PRECIOS EN USD", "Precios en dólares", "Cotización US$ 24/12/2026", "Moneda:\tDLLS", "Precios (€)"]
    {
        for cost in ["Costo", "Costo nacional", "Costo MXN", "Precio unitario M.N.", "P.U."] {
            let text = format!("{title}\nClave\tDescripción\tUnidad\t{cost}\nMAT-001\tUno\tpza\t45");
            let mut s = open(&doc, &text, None);
            stops(&doc, &s, &text);
            assert_eq!(s.unnamed().len(), 1, "{text:?}");
            // El usuario lo resuelve ahí mismo.
            s.set_currency(3, CostPart::National);
            assert_eq!(costs(&doc, &s)[0], "45 / -", "{text:?}");
        }
        // Sin encabezado, y con la celda del costo elegida.
        let text = format!("{title}\n45\n46");
        stops(&doc, &open(&doc, &text, Some((1, C::NationalCost))), &text);
    }
    // Lo mismo si la nota va al final.
    for text in ["45\n46\nPrecios en USD", "Costo MXN\n45\n46\n\nTodo en dólares"] {
        stops(&doc, &open(&doc, text, Some((1, C::NationalCost))), text);
    }
    // Un título en la misma moneda, o que solo repite las del encabezado, no estorba.
    for (title, cost) in [
        ("PRECIOS EN MXN", "Costo MXN\tCosto USD"),
        ("PRECIOS EN MXN Y USD", "Costo MXN\tCosto USD"),
        ("Precios en pesos y dólares", "Costo nacional MXN\tCosto extranjero USD"),
        ("LISTA DE GEL Y TOP COAT", "Costo MXN\tCosto USD"),
    ] {
        let s = open(&doc, &format!("{title}\nClave\t{cost}\nMAT-001\t45\t2"), None);
        assert_eq!((s.check(), costs(&doc, &s)[0].as_str()), (Ok(()), "45 / 2"), "{title}");
    }
}

#[test]
fn r01_a_header_in_two_rows_is_read_whole() {
    let doc = site();
    let rows = "MAT-001\tUno\tpza\t45\nMAT-002\tDos\tpza\t46";
    for (first, second, want) in [
        ("Clave\tDescripción\tUnidad\tCosto", "\t\t\tUSD", "100 / 45"),
        ("Clave\tDescripción\tUnidad\tCosto", "\t\t\t(dólares)", "100 / 45"),
        ("Clave\tDescripción\tUnidad\tCosto", "\t\t\tMXN", "45 / -"),
        ("Clave\tDescripción\tUnidad\tCosto", "\t\t\tnacional", "45 / -"),
        ("Clave\tDescripción\tUnidad\tPrecio", "\t\t\tunitario USD", "100 / 45"),
        ("\t\t\tCosto", "Clave\tDescripción\tUnidad\tUSD", "100 / 45"),
    ] {
        for title in ["", "LISTA 2026\n"] {
            let text = format!("{title}{first}\n{second}\n{rows}");
            let s = open(&doc, &text, None);
            assert_eq!((s.check(), run(&doc, &s).rows.len()), (Ok(()), 2), "{text:?}: {:?}", s.columns);
            assert_eq!(costs(&doc, &s)[0], want, "{text:?}");
        }
    }
    // «Costo» abarca dos columnas y abajo va la moneda de cada una.
    let s = open(&doc, "Clave\tUnidad\tCosto\t\n\t\tUSD\tMXN\nMAT-001\tpza\t45\t800", None);
    assert_eq!((s.check(), costs(&doc, &s)[0].as_str()), (Ok(()), "800 / 45"));
    // Una sola columna: la moneda no ocupa el lugar del primer recurso.
    let s = open(&doc, "Costo\nUSD\n45\n46", Some((1, C::NationalCost)));
    assert_eq!(costs(&doc, &s)[..3], ["100 / 45", "200 / 46", "300 / -"]);
    // Una moneda que no es de la obra, o un segundo renglón sin moneda, detienen.
    for second in ["EUR", "unitario", "sin IVA", "por pieza"] {
        for text in [format!("Costo\n{second}\n45\n46"), format!("Clave\tCosto\n\t{second}\nMAT-001\t45\nMAT-002\t46")]
        {
            stops(&doc, &open(&doc, &text, Some((1, C::NationalCost))), &text);
        }
    }
}

/// Sin clave, un renglón de texto bajo el encabezado puede ser parte de él o un dato malo.
#[test]
fn r01_the_row_under_the_header_is_asked() {
    let doc = site();
    let text = "Costo MXN\nsin IVA\n45\n46";
    let mut s = open(&doc, text, Some((1, C::NationalCost)));
    assert_eq!((s.doubt(), s.second_line()), (Some(Doubt::Second), Some((2, "sin IVA".into()))));
    stops(&doc, &s, text);
    let mut data = s.clone();
    s.set_second(true);
    // «Costo MXN sin IVA» no es un costo conocido: también se dice qué es.
    stops(&doc, &s, text);
    s.set_currency(0, CostPart::National);
    assert_eq!(costs(&doc, &s)[..3], ["45 / -", "46 / -", "300 / -"]);
    data.set_second(false);
    assert_eq!(costs(&doc, &data)[..3], ["100 / -", "45 / -", "46 / -"]);
    // Lo que se escribe donde falta un dato sí es un dato.
    let s = open(&doc, "Costo MXN\nN/A\n45", Some((1, C::NationalCost)));
    assert_eq!((s.doubt(), costs(&doc, &s)[..2].to_vec()), (None, vec!["100 / -".into(), "45 / -".to_string()]));
}

#[test]
fn r01_a_currency_column_rules_each_row() {
    let doc = site();
    let rows = "MAT-001\t45\tUSD\nMAT-002\t800\tMXN\nMAT-003\t46\tUSD";
    for title in ["Moneda", "Divisa", "MONEDA DEL COSTO", "Mon.", "Columna rara", ""] {
        for cost in ["Costo", "Costo MXN", "Costo nacional"] {
            let text = format!("Clave\t{cost}\t{title}\n{rows}");
            let mut s = open(&doc, &text, None);
            assert_eq!(s.columns[2], Target::Currency, "{text:?}");
            stops(&doc, &s, &text);
            // Elegida la nacional, solo entran los renglones en pesos; los demás dicen por qué.
            s.set_currency(1, CostPart::National);
            assert_eq!(costs(&doc, &s)[..3], ["100 / -", "800 / -", "300 / -"], "{text:?}");
            s.set_currency(1, CostPart::Foreign);
            assert_eq!(s.check().is_ok(), cost != "Costo MXN", "{text:?}");
            if s.check().is_ok() {
                assert_eq!(costs(&doc, &s)[..3], ["100 / 45", "200 / -", "300 / 46"], "{text:?}");
            }
            // «No usar» la columna de la moneda no la calla.
            s.set_currency(1, CostPart::National);
            s.columns[2] = Target::Ignore;
            assert_eq!(costs(&doc, &s)[..3], ["100 / -", "800 / -", "300 / -"], "{text:?}");
        }
    }
    // Sin encabezado: con clave, y sin clave con la celda del costo elegida.
    for (text, at) in
        [(rows, None), (rows, Some((1, C::Code))), ("45\tUSD\n800\tMXN\n46\tUSD", Some((1, C::NationalCost)))]
    {
        let mut s = open(&doc, text, at);
        stops(&doc, &s, text);
        let i = s.unnamed()[0].0;
        s.set_currency(i, CostPart::National);
        assert_eq!(costs(&doc, &s)[..3], ["100 / -", "800 / -", "300 / -"], "{text:?} {at:?}");
    }
    // Toda en la moneda del encabezado: entra sin preguntar. Escrita de otras maneras, igual.
    for money in ["USD", "usd", "Dólares", "US$", "Dlls."] {
        let s = open(&doc, &format!("Clave\tCosto USD\tMoneda\nMAT-001\t45\t{money}\nMAT-002\t46\t"), None);
        assert_eq!(
            (s.check(), costs(&doc, &s)[..2].to_vec()),
            (Ok(()), vec!["100 / 45".into(), "200 / 46".to_string()])
        );
    }
    for money in ["Pesos", "M.N.", "MXN", "Pesos mexicanos", "MXP"] {
        let s = open(&doc, &format!("Clave\tCosto MXN\tMoneda\nMAT-001\t45\t{money}"), None);
        assert_eq!((s.check(), costs(&doc, &s)[0].as_str()), (Ok(()), "45 / -"), "{money}");
    }
    // Lo que no se reconoce no se supone: ni «¿?» ni los dólares de otro país.
    for money in ["¿?", "varias", "Dólares canadienses", "Pesos colombianos", "EUR"] {
        let text = format!("Clave\tCosto MXN\tMoneda\nMAT-001\t45\t{money}");
        let mut s = open(&doc, &text, None);
        stops(&doc, &s, &text);
        for part in CostPart::ALL {
            s.set_currency(1, part);
            assert_eq!(costs(&doc, &s)[0], "100 / -", "{text:?}");
        }
    }
}

/// La moneda escrita junto al importe, en unos renglones sí y en otros no.
#[test]
fn a_currency_next_to_the_amount_is_not_dropped() {
    let doc = site();
    for cell in ["US$ 45", "45 USD", "USD 45.00", "$45.00 USD", "45 dólares", "€45", "45 EUR", "45 Dlls."] {
        for text in [format!("Clave\tCosto MXN\nMAT-001\t{cell}\nMAT-002\t46"), format!("{cell}\n46\n47")] {
            let mut s = open(&doc, &text, Some((1, C::NationalCost)));
            stops(&doc, &s, &text);
            let i = s.columns.iter().position(|t| *t == Target::Unset).expect("se pregunta");
            s.columns[i] = NATIONAL;
            assert_eq!(costs(&doc, &s)[..2], ["100 / -", "46 / -"], "{text:?}: el importe en otra moneda no entra");
        }
    }
    // En una descripción no es una señal.
    let s = open(&doc, "Clave\tDescripción\tCosto MXN\nMAT-001\tTarima euro 1200\t45", None);
    assert_eq!((s.check(), costs(&doc, &s)[0].as_str()), (Ok(()), "45 / -"));
    // «Costo dólares canadienses» no son los dólares de la obra.
    let text = "Clave\tCosto dólares canadienses\nMAT-001\t45";
    let mut s = open(&doc, text, None);
    stops(&doc, &s, text);
    for part in CostPart::ALL {
        s.set_currency(1, part);
        assert_eq!(costs(&doc, &s)[0], "100 / -");
    }
}

// ---------------------------------------------------------------- R‑02 · con clave y sin encabezado

#[test]
fn r02_without_header_no_amount_is_accommodated() {
    let doc = site();
    for (text, at) in [
        ("MAT-003\tGrava\tm3\t12.5\t480", None),
        ("MAT-003\tGrava\tm3\t12.5\t480", Some((3, C::Code))),
        ("MAT-003\tGrava\tm3\t12.5\t480", Some((3, C::NationalCost))),
        ("MAT-003\tGrava\tm3\t480", None),
        ("MAT-003\tGrava\tm3\t480", Some((3, C::Code))),
        ("MAT-003\t480", None),
        ("MAT-003\t480", Some((3, C::Code))),
        ("MAT-004\t10\nMAT-003\t20", Some((3, C::NationalCost))),
        ("MAT-004\t10\nMAT-003\t20", Some((3, C::ForeignCost))),
        ("MAT-004\t10\nMAT-003\t20", None),
        ("MAT-003\t12.5\t480", Some((3, C::Description))),
        ("N-1\tGrava\tm3\t12.5\t480", None),
        ("MAT-003\tGrava\tm3\tEléctrico\t12.5\t480", None),
        ("Grava\tm3\t12.5\t480", Some((3, C::Description))),
        ("Grava\t480", Some((3, C::Description))),
        ("m3\t480", Some((3, C::Unit))),
        ("480\t2026-12-01", Some((3, C::NationalCost))),
        ("MAT-003\tGrava\tm3\t\t\t480\t45", None),
    ] {
        let s = open(&doc, text, at);
        stops(&doc, &s, text);
        assert!(s.columns.iter().all(|t| t.part().is_none()), "{text:?} {at:?}: {:?}", s.columns);
        // Se conteste lo que se conteste, los números van a donde se dijo y a ningún otro lado.
        for (column, ..) in s.unnamed() {
            for part in CostPart::ALL {
                let mut s = s.clone();
                for t in s.columns.iter_mut().filter(|t| **t == Target::Unset) {
                    *t = Target::Ignore;
                }
                if s.doubt() == Some(Doubt::Start) {
                    continue;
                }
                s.set_currency(column, part);
                let mut after = doc.clone();
                if let Some(c) = run(&doc, &s).command {
                    c.apply(&mut after).unwrap();
                }
                for r in after.catalog.resources.all() {
                    let number = r.description.parse::<f64>().is_ok();
                    assert!(!number, "{text:?} {at:?}: el importe quedó en la descripción");
                    let p = r.price.unwrap_or(doc.catalog.resources.all()[0].price.unwrap());
                    let foreign = p.foreign.is_some();
                    assert!(!foreign || part == CostPart::Foreign, "{text:?} {at:?}: a dólares sin decirlo");
                }
            }
        }
    }
}

/// Lo que sí está dicho entra sin preguntar: la celda elegida y un bloque que cabe exacto.
#[test]
fn r02_a_block_that_fits_from_the_chosen_cell_needs_no_question() {
    let doc = site();
    for (text, at, want) in [
        ("10\n20", (3, C::NationalCost), ["10 / -", "20 / -"]),
        ("1\n2", (3, C::ForeignCost), ["300 / 1", "400 / 2"]),
        ("$1,250.50\nN/A", (3, C::NationalCost), ["1250.5 / -", "400 / -"]),
    ] {
        let s = open(&doc, text, Some(at));
        assert_eq!((s.check(), s.unnamed().len()), (Ok(()), 0), "{text:?}: {:?}", s.columns);
        assert_eq!(costs(&doc, &s)[2..4], want, "{text:?}");
    }
    // Elegida la clave, un solo importe tampoco dice en qué moneda está (R‑15, D‑135).
    let text = "MAT-003\tGrava\tm3\t\t\t10\nMAT-004\tVarilla\tton\t\t\t20";
    let mut s = open(&doc, text, Some((1, C::Code)));
    stops(&doc, &s, text);
    s.set_currency(5, CostPart::National);
    assert_eq!(costs(&doc, &s)[2..4], ["10 / -", "20 / -"]);
    // Dos columnas de números pueden ser cantidad y precio: se dice qué es cada una y entran
    // igual (R‑09, D‑134).
    for (text, at, first) in [
        ("10\t1\n20\t2", (3, C::NationalCost), 0),
        ("MAT-003\tGrava\tm3\t\t\t10\t1\nMAT-004\tVarilla\tton\t\t\t20\t2", (1, C::Code), 5),
    ] {
        let mut s = open(&doc, text, Some(at));
        stops(&doc, &s, text);
        assert_eq!(s.unnamed().iter().map(|u| u.0).collect::<Vec<_>>(), [first, first + 1], "{text:?}");
        s.set_currency(first, CostPart::National);
        stops(&doc, &s, text);
        s.set_currency(first + 1, CostPart::Foreign);
        assert_eq!(costs(&doc, &s)[2..4], ["10 / 1", "20 / 2"], "{text:?}");
    }
}

// ---------------------------------------------------------------- R‑03 · un título no reconocido

#[test]
fn r03_an_unknown_title_never_takes_the_first_place() {
    let doc = site();
    for title in [
        "VALOR",
        "USD",
        "Dólares",
        "Importe USD",
        "Importe",
        "Monto",
        "P. LISTA",
        "Lista 2026",
        "Precio de venta",
        "Tarifa",
        "Oferta Acme",
        "DLLS",
        "€",
        "Cotización\nAcme",
        "US$",
        "$",
        "M.N.",
        "Total",
    ] {
        for (rows, at) in
            [("45\n46", (1, C::NationalCost)), ("45\t\n46\t", (1, C::NationalCost)), ("45\n46", (1, C::ForeignCost))]
        {
            let text = format!("{title}\n{rows}");
            let s = open(&doc, &text, Some(at));
            stops(&doc, &s, &text);
            // Contestado que es un título, el primer importe va al primer recurso, donde se diga.
            let mut s = s.clone();
            if s.doubt() == Some(Doubt::Header) {
                s.set_header(true);
            }
            if s.doubt() == Some(Doubt::Second) {
                stops(&doc, &s, &text);
                s.set_second(true);
            }
            if s.columns[0] != NATIONAL {
                s.set_currency(0, CostPart::National);
            }
            let dollars = ["USD", "Dólares", "Importe USD", "DLLS", "€", "US$"].contains(&title);
            if dollars {
                assert_eq!(costs(&doc, &s)[..2], ["100 / -", "200 / -"], "{text:?}: dólares como pesos");
            } else {
                assert_eq!(costs(&doc, &s)[..3], ["45 / -", "46 / -", "300 / -"], "{text:?}");
            }
        }
        // Con la clave, el título no reconocido tampoco entra ni pasa a otro campo.
        let title = title.replace('\n', " ");
        let text = format!("Clave\t{title}\nMAT-001\t45\nMAT-002\t46");
        let s = open(&doc, &text, None);
        stops(&doc, &s, &text);
    }
}

/// El nombre de la lista arriba de una tabla sin encabezados no es la descripción del primero.
#[test]
fn r03_a_name_over_a_table_without_header_is_asked() {
    let doc = site();
    let text = "LISTA DE PRECIOS\nTubo\tpza\nCable\tm";
    let mut s = open(&doc, text, Some((1, C::Description)));
    assert_eq!(s.doubt(), Some(Doubt::Header));
    stops(&doc, &s, text);
    s.set_header(true);
    let mut after = doc.clone();
    run(&doc, &s).command.unwrap().apply(&mut after).unwrap();
    assert_eq!(state(&after)[..3], ["Tubo | 100 / -", "Cable | 200 / -", "Material 3 | 300 / -"]);
}

// ---------------------------------------------------------------- «ID» no siempre es la clave

/// Una columna «ID» con 1, 2, 3 es el número del renglón: no da de alta recursos sin preguntar.
#[test]
fn an_id_column_is_the_code_only_if_it_brings_codes() {
    let doc = site();
    for title in ["ID", "Id.", "id"] {
        let text = format!("{title}\tDescripción\tUnidad\tCosto MXN\n1\tClavo\tkg\t45\n2\tAlambre\tkg\t46");
        let mut s = open(&doc, &text, None);
        stops(&doc, &s, &text);
        assert!(s.notes().iter().any(|n| n.contains("no trae claves de la obra")), "{:?}", s.notes());
        // Si el usuario dice que sí es la clave, son dos altas.
        s.columns[0] = Target::Cell(CellField::Code);
        assert_eq!((s.check(), run(&doc, &s).created()), (Ok(()), 2));
        // Con claves de la obra no hay duda.
        let s = open(&doc, &format!("{title}\tCosto MXN\nMAT-001\t45\nMAT-002\t46"), None);
        assert_eq!((s.check(), costs(&doc, &s)[..2].to_vec()), (Ok(()), vec!["45 / -".into(), "46 / -".to_string()]));
        // Y con la clave en otra columna, el número no se usa.
        let s = open(&doc, &format!("{title}\tClave\tCosto MXN\n1\tMAT-001\t45\n2\tMAT-002\t46"), None);
        assert_eq!((s.check(), costs(&doc, &s)[..2].to_vec()), (Ok(()), vec!["45 / -".into(), "46 / -".to_string()]));
    }
}

// ---------------------------------------------------------------- dos tablas juntas

/// Un segundo encabezado puede cambiar el orden o la moneda de las columnas.
#[test]
fn two_tables_are_not_pasted_as_one() {
    let doc = site();
    for text in [
        "Clave\tCosto MXN\nMAT-001\t45\nClave\tCosto USD\nMAT-002\t46",
        "Clave\tCosto nacional\tCosto extranjero\nMAT-001\t45\t2\nClave\tCosto extranjero\tCosto nacional\nMAT-002\t3\t46",
        "MAT-001\tUno\tpza\nClave\tDescripción\tUnidad\nMAT-002\tDos\tpza",
    ] {
        let s = open(&doc, text, None);
        stops(&doc, &s, text);
        assert!(s.check().unwrap_err().contains("otro encabezado"), "{text:?}: {:?}", s.check());
    }
}

// ---------------------------------------------------------------- tablas armadas al azar

/// Generador simple para combinaciones repetibles.
struct Rng(u64);
impl Rng {
    fn n(&mut self, max: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % max
    }
    fn pick<'a>(&mut self, options: &[&'a str]) -> &'a str {
        options[self.n(options.len())]
    }
}

/// Qué es de verdad cada columna de la tabla armada.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Col {
    Code,
    Description,
    Unit,
    /// Un número que no es un costo.
    Quantity,
    Price(&'static str),
    /// Cada renglón en su moneda, que dice otra columna o el propio importe.
    Mixed,
    Currency,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Line {
    /// Título, encabezado o nota.
    Words,
    Data(usize),
    Blank,
}

const PLAIN: [&str; 5] = ["Costo", "Precio", "P. Unitario", "COSTO UNITARIO", "P.U."];
const UNKNOWN: [&str; 6] = ["VALOR", "Importe", "P. LISTA", "Oferta", "Monto", "Neto"];

fn named(rng: &mut Rng, currency: &str) -> &'static str {
    let of: &[&'static str] = match currency {
        "MXN" => &["MXN", "M.N.", "(MXN)", "mxn"],
        "USD" => &["USD", "(USD)", "US$", "dólares", "DLLS", "en dólares"],
        _ => &["EUR", "€", "euros", "(EUR)"],
    };
    of[rng.n(of.len())]
}

/// Tablas como las que mandan los proveedores, armadas al azar, de las que se sabe qué es cada
/// importe. Pegadas sin contestar nada, ningún importe queda en otro recurso, otro campo u
/// otra moneda. Contestando la verdad, tampoco, y lo que es de la obra sí entra.
#[test]
fn no_random_table_moves_an_amount() {
    // Aquí, las que caben en unos segundos; con NEODAPUS_RONDAS se corren más.
    let number = |name: &str, or| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (from, rounds): (u64, u64) = (number("NEODAPUS_DESDE", 0), number("NEODAPUS_RONDAS", 8_000));
    let mut sum = [0; 4];
    std::thread::scope(|scope| {
        let part = rounds / 4;
        let parts: Vec<_> =
            (0..4).map(|i| scope.spawn(move || random_tables(from + i * part..from + (i + 1) * part))).collect();
        for p in parts {
            let got = p.join().expect("sin fallas");
            (0..4).for_each(|i| sum[i] += got[i]);
        }
    });
    let [direct, asked, answered, stopped] = sum;
    println!("{direct} sin preguntar, {asked} con pregunta: {answered} entraron ya contestadas, {stopped} detenidas");
    let least = rounds as usize / 10;
    assert!(direct > least && answered > least, "{direct} {asked} {answered} {stopped}");
}

/// Cuántas entraron sin preguntar, con pregunta, ya contestadas y detenidas por su moneda.
fn random_tables(rounds: std::ops::Range<u64>) -> [usize; 4] {
    let base = site();
    let codes: Vec<String> = base.catalog.resources.all().iter().map(|r| r.code.clone()).collect();
    let (mut direct, mut asked, mut answered, mut stopped) = (0, 0, 0, 0);
    for round in rounds {
        let mut rng = Rng(round * 2_654_435_761 + 11);
        let first = rng.n(4);
        let count = 2 + rng.n(3);
        let place: Vec<usize> = (first..codes.len()).take(count).collect();
        // Columnas: con clave o sin ella, y uno o dos costos.
        let with_code = rng.n(2) == 0;
        let header = rng.n(4) > 0;
        let clicked = match rng.n(4) {
            0 if with_code => None,
            0 | 1 => Some(C::NationalCost),
            2 => Some(C::ForeignCost),
            _ if with_code => Some(C::Code),
            _ => Some(C::Description),
        };
        let mut columns: Vec<Col> = Vec::new();
        let unsaid = ["MXN", "USD", "EUR"][rng.n(3)];
        match rng.n(4) {
            0 => columns.extend([Col::Price("MXN"), Col::Price("USD")]),
            1 => columns.extend([Col::Mixed, Col::Currency]),
            2 => columns.push(Col::Mixed),
            _ => columns.push(Col::Price(unsaid)),
        }
        if !header && clicked.is_some() {
            // La celda elegida dice qué es: se supone que quien pega eligió la buena.
            columns = match clicked {
                Some(C::ForeignCost) => vec![Col::Price("USD")],
                Some(C::NationalCost) => vec![Col::Price("MXN"), Col::Price("USD")][..1 + rng.n(2)].to_vec(),
                _ => columns,
            };
        } else if rng.n(3) == 0 {
            columns.push(Col::Quantity);
        }
        if rng.n(2) == 0 {
            columns.push(Col::Unit);
        }
        if rng.n(2) == 0 || clicked == Some(C::Description) {
            columns.push(Col::Description);
        }
        if header {
            for i in (1..columns.len()).rev() {
                columns.swap(i, rng.n(i + 1));
            }
        } else if clicked != Some(C::NationalCost) && clicked != Some(C::ForeignCost) {
            columns.reverse();
        }
        if with_code {
            let at = if header { rng.n(columns.len() + 1) } else { 0 };
            columns.insert(at, Col::Code);
        }
        // La moneda se dice en un lugar, o en ninguno y entonces debe preguntarse.
        let (mut lines, mut kinds): (Vec<String>, Vec<Line>) = (Vec::new(), Vec::new());
        let single = match columns.iter().filter(|c| matches!(c, Col::Price(_))).count() {
            1 => columns.contains(&Col::Price(unsaid)).then_some(unsaid),
            _ => None,
        };
        for _ in 0..rng.n(3) {
            let title = match (rng.n(3), single) {
                (0, Some(m)) => format!("PRECIOS EN {}", named(&mut rng, m)),
                (0, None) => "PRECIOS EN USD Y MXN".to_string(),
                (1, _) => rng.pick(&["LISTA DE PRECIOS 2026", "Acero del Bajío SA", "Cotización 114"]).to_string(),
                _ => String::new(),
            };
            kinds.push(if title.is_empty() { Line::Blank } else { Line::Words });
            lines.push(title);
        }
        if !header && !kinds.contains(&Line::Words) {
            // Un renglón vacío sin nada arriba guarda su lugar: aquí no hay ninguno.
            (lines, kinds) = (Vec::new(), Vec::new());
        }
        let titles = lines.len();
        if header {
            let (mut one, mut two) = (Vec::new(), Vec::new());
            for c in &columns {
                let (a, b): (String, String) = match c {
                    Col::Code => (rng.pick(&["Clave", "CÓDIGO", "ID"]).into(), String::new()),
                    Col::Description => (rng.pick(&["Descripción", "Concepto"]).into(), String::new()),
                    Col::Unit => (rng.pick(&["Unidad", "U.", "U.M."]).into(), String::new()),
                    Col::Quantity => (rng.pick(&["Cantidad", "Existencia", "Peso kg"]).into(), String::new()),
                    Col::Currency => (rng.pick(&["Moneda", "Divisa", "", "Tipo"]).into(), String::new()),
                    Col::Mixed => (rng.pick(&PLAIN).into(), String::new()),
                    Col::Price(m) => match rng.n(5) {
                        0 => (rng.pick(&PLAIN).into(), named(&mut rng, m).into()),
                        1 => (rng.pick(&UNKNOWN).into(), String::new()),
                        2 => (rng.pick(&PLAIN).into(), String::new()),
                        3 => (named(&mut rng, m).into(), String::new()),
                        _ => (format!("{} {}", rng.pick(&PLAIN), named(&mut rng, m)), String::new()),
                    },
                };
                one.push(a);
                two.push(b);
            }
            for row in [one, two] {
                if row.iter().any(|c| !c.is_empty()) {
                    lines.push(row.join("\t"));
                    kinds.push(Line::Words);
                }
            }
        }
        // Los datos. Cada importe es único: dice de qué recurso y de qué moneda es.
        let mut truth: Vec<(String, usize, Option<&str>)> = Vec::new();
        for (i, r) in place.iter().enumerate() {
            let own = ["MXN", "USD", "EUR"][rng.n(3)];
            let mut cells = Vec::new();
            let marked = !columns.contains(&Col::Currency);
            for (k, c) in columns.iter().enumerate() {
                let number = format!("{}.{}{}", 1000 + i * 10 + k, rng.n(9), 1 + rng.n(9));
                cells.push(match c {
                    Col::Code => codes[*r].clone(),
                    Col::Description => format!("Cosa {i}"),
                    Col::Unit => rng.pick(&["pza", "m", "kg", "m3"]).to_string(),
                    Col::Currency => named(&mut rng, own).to_string(),
                    Col::Quantity => {
                        truth.push((number.clone(), *r, None));
                        number
                    }
                    Col::Price(m) => {
                        truth.push((number.clone(), *r, Some(m)));
                        number
                    }
                    Col::Mixed => {
                        truth.push((number.clone(), *r, Some(own)));
                        if marked { format!("{number} {}", named(&mut rng, own)) } else { number }
                    }
                });
            }
            lines.push(cells.join("\t"));
            kinds.push(Line::Data(*r));
        }
        if rng.n(6) == 0 && single.is_some() {
            lines.push(String::new());
            kinds.push(Line::Blank);
            lines.push(format!("Precios en {}", named(&mut rng, unsaid)));
            kinds.push(Line::Words);
        }
        let text = lines.join("\n");
        let context = format!("ronda {round}, celda {clicked:?} de {}\n{text}", codes[first]);
        let mut s = open(&base, &text, clicked.map(|c| (first + 1, c)));
        let right = |s: &Setup, context: &str| -> usize {
            let mut doc = base.clone();
            if let Some(c) = run(&base, s).command {
                c.apply(&mut doc).unwrap();
            }
            let mut landed = 0;
            for (i, (new, old)) in doc.catalog.resources.all().iter().zip(base.catalog.resources.all()).enumerate() {
                for t in [&new.description, &new.unit, &new.user_code] {
                    let moved = truth.iter().any(|(n, ..)| t.contains(n.as_str()));
                    assert!(!moved, "{context}\n{t}: importe como texto\n{:?}", s.columns);
                }
                assert!(new.indices.iter().all(Option::is_none), "{context}: importe como índice");
                let of = |r: &Resource, p: CostPart| {
                    r.price.and_then(|x| if p == CostPart::National { x.national } else { x.foreign })
                };
                for (part, code) in [(CostPart::National, "MXN"), (CostPart::Foreign, "USD")] {
                    let Some(m) = of(new, part).filter(|m| Some(*m) != of(old, part)) else { continue };
                    let at = truth.iter().find(|(n, ..)| n.parse::<Money>().unwrap() == m).expect("salió de la tabla");
                    let got = format!("{} quedó en {} como {code}", m.0, codes[i]);
                    assert_eq!((at.1, at.2), (i, Some(code)), "{context}\n{got}\n{:?}", s.columns);
                    landed += 1;
                }
            }
            assert_eq!(doc.catalog.resources.len(), base.catalog.resources.len(), "{context}: altas de más");
            landed
        };
        if s.check().is_ok() {
            direct += usize::from(right(&s, &context) > 0);
            continue;
        }
        assert!(run(&base, &s).command.is_none(), "{context}");
        asked += 1;
        // Se contesta la verdad, pregunta por pregunta.
        for _ in 0..8 {
            let words = |line: usize| line <= titles || kinds.get(line - 1) == Some(&Line::Words);
            match s.doubt() {
                Some(Doubt::Header) => s.set_header(words(s.heading_line())),
                Some(Doubt::Second) => s.set_second(words(s.second_line().unwrap().0)),
                Some(Doubt::Start) => s.set_start(if with_code { Start::Code } else { Start::Clicked }),
                None => break,
            }
        }
        assert_eq!(s.doubt(), None, "{context}: pregunta sin fin");
        for (i, c) in columns.iter().enumerate().take(s.columns.len()) {
            let cost = |m: &str| match m {
                "MXN" => NATIONAL,
                "USD" => FOREIGN,
                _ => Target::Ignore,
            };
            if s.columns[i] != Target::Unset && !s.unnamed().iter().any(|(k, ..)| *k == i) {
                continue;
            }
            s.columns[i] = match c {
                Col::Code => Target::Cell(CellField::Code),
                Col::Description => Target::Cell(CellField::Description),
                Col::Unit => Target::Cell(CellField::Unit),
                Col::Quantity => Target::Ignore,
                Col::Currency => Target::Currency,
                Col::Price(m) => cost(m),
                Col::Mixed => NATIONAL,
            };
        }
        match s.check() {
            Ok(()) => answered += usize::from(right(&s, &context) > 0),
            Err(_) => stopped += 1,
        }
    }
    [direct, asked, answered, stopped]
}
