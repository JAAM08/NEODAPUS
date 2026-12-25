//! R‑06 a R‑08 y sus variantes: lo que se pega sin encabezado (bitácora D‑133). Con varias
//! columnas, un importe solo entra sin preguntar si se demuestra que la tabla no trae la clave
//! de sus renglones. Un total, un grupo, una nota, un vacío o una clave repetida no lo
//! demuestran. Lo esperado está escrito a mano.

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::ProjectDocument;
use neodapus_app::resource_paste::{Doubt, Outcome, Place, Plan, Setup, Start, Target, plan};
use neodapus_app::resources::{CellField, ResourceForm};
use neodapus_domain::{ResourceColumn as C, *};

const MATERIALS: ResourceList = ResourceList::Kind(ResourceKind::Material);
const NATIONAL: Target = Target::Cell(CellField::National);

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
}
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}

/// Ocho materiales: cuatro con clave de letras y cuatro con número, de 100 a 800 pesos.
const CODES: [&str; 8] = ["MAT-001", "MAT-002", "MAT-003", "CEMENTO", "1001", "1002", "1003", "20.05"];

fn site_in(national: &str, foreign: &str) -> ProjectDocument {
    let mut doc = ProjectDocument::default();
    doc.catalog.currencies.national = Currency::described(national, "1".parse().unwrap());
    doc.catalog.currencies.foreign = Some(Currency::described(foreign, "0.05".parse().unwrap()));
    for (i, code) in CODES.iter().enumerate() {
        let mut f = ResourceForm::for_new(ResourceKind::Material, today());
        (f.code, f.description) = (code.to_string(), format!("Material {}", i + 1));
        (f.unit, f.national) = ("pza".into(), format!("{}00", i + 1));
        f.command(&doc.catalog, now(), today()).unwrap().unwrap().apply(&mut doc).unwrap();
    }
    doc
}
fn site() -> ProjectDocument {
    site_in("MXN", "USD")
}

const FULL: [C; 7] = [C::Status, C::Code, C::Description, C::Unit, C::Subfamily, C::NationalCost, C::ForeignCost];
/// La descripción es la última: lo que siga ya no cabe.
const NARROW: [C; 3] = [C::Code, C::NationalCost, C::Description];

fn open(doc: &ProjectDocument, view: &[C], text: &str, at: C) -> Setup {
    let targets = doc.catalog.resources.all().iter().map(|r| r.id).collect();
    let to = Place { visible: view, clicked: Some(at), targets, copied: None };
    Setup::new(&doc.catalog, MATERIALS, text, to).expect("trae renglones")
}
fn run(doc: &ProjectDocument, s: &Setup) -> Plan {
    plan(&doc.catalog, s, now(), today())
}
/// «descripción | nacional / extranjero» de los ocho, después de aplicar lo que se pueda.
fn after(doc: &ProjectDocument, s: &Setup) -> Vec<String> {
    let mut doc = doc.clone();
    if let Some(c) = run(&doc, s).command {
        c.apply(&mut doc).unwrap();
    }
    let n = |m: Option<Money>| m.map_or("-".into(), |m| m.0.normalize().to_string());
    let one = |r: &Resource| {
        let p = r.price.map_or("- / -".into(), |p| format!("{} / {}", n(p.national), n(p.foreign)));
        format!("{} | {p}", r.description)
    };
    doc.catalog.resources.all().iter().map(one).collect()
}
fn costs(doc: &ProjectDocument, s: &Setup) -> Vec<String> {
    after(doc, s).iter().map(|l| l.split(" | ").nth(1).unwrap().to_string()).collect()
}
fn stops(doc: &ProjectDocument, s: &Setup, text: &str) {
    assert!(s.check().is_err(), "se deja pegar sin preguntar: {text:?} en {:?}", s.columns);
    let p = run(doc, s);
    assert!(p.command.is_none() && p.rows.is_empty(), "{text:?}");
}

/// Los renglones que no son de un recurso, para una tabla de `n` columnas con la clave en `at`.
fn extras(n: usize, at: usize, code: &str) -> Vec<(&'static str, String)> {
    let row = |cells: &[(usize, &str)]| {
        let mut r = vec![""; n];
        for (i, c) in cells {
            r[*i] = c;
        }
        r.join("\t")
    };
    let amount = if at == 0 { n - 1 } else { 0 };
    vec![
        ("nada", String::new()),
        ("total", row(&[(at, "TOTAL GENERAL"), (amount, "630")])),
        ("subtotal en la otra", row(&[(at, "Subtotal"), (amount, "1,630.00")])),
        ("total sin nombre", row(&[(amount, "630")])),
        ("grupo en la clave", row(&[(at, "ACEROS")])),
        ("grupo en la otra", row(&[(amount, "ACEROS")])),
        ("nota", row(&[(0, "Precios más IVA")])),
        ("vacío", row(&[])),
        ("espacios", row(&[(at, "  ")])),
        ("guion", row(&[(at, "-"), (amount, "5")])),
        ("clave repetida", row(&[(at, code), (amount, "381")])),
        ("clave nueva", row(&[(at, "9999"), (amount, "77")])),
        ("clave con espacio", row(&[(at, "MAT 9"), (amount, "77")])),
    ]
}

/// Un renglón con esa clave y ese importe.
type Line = fn(&str, &str) -> String;

/// R‑06: con la clave en cualquier columna, quepa o no en la vista, y con cualquier renglón de
/// más en cualquier lugar, no se pega por posición sin preguntar.
#[test]
fn r06_the_codes_of_the_site_are_never_pasted_by_position() {
    let doc = site();
    let mut tried = 0;
    for codes in
        [["1002", "1003"], ["MAT-002", "MAT-003"], ["CEMENTO", "MAT-003"], ["1002", "MAT-003"], ["20.05", "1001"]]
    {
        let layouts: [(usize, usize, Line); 5] = [
            (2, 0, |c, a| format!("{c}\t{a}")),
            (3, 0, |c, a| format!("{c}\t{a}\t7")),
            (2, 1, |c, a| format!("{a}\t{c}")),
            (3, 1, |c, a| format!("{a}\t{c}\tpza")),
            (3, 2, |c, a| format!("{a}\t\t{c}")),
        ];
        for (n, at, line) in layouts {
            for (name, extra) in extras(n, at, codes[1]) {
                for place in 0..3 {
                    let mut lines = vec![line(codes[0], "250"), line(codes[1], "380.50")];
                    if name != "nada" {
                        lines.insert(place, extra.clone());
                    }
                    let text = lines.join("\n");
                    for view in [FULL.as_slice(), &NARROW] {
                        for c in view.iter().copied().filter(|c| *c != C::Code) {
                            let s = open(&doc, view, &text, c);
                            let got = after(&doc, &s);
                            // MAT-001 no está en lo pegado: no puede cambiar.
                            assert_eq!(got[0], "Material 1 | 100 / -", "{name}, celda {c:?}: {text:?}");
                            let codes: Vec<&str> = CODES.to_vec();
                            for (i, line) in got.iter().enumerate().filter(|(i, _)| !text.contains(codes[*i])) {
                                assert!(
                                    line.starts_with(&format!("Material {} | {}00 /", i + 1, i + 1)),
                                    "{text:?}: {line}"
                                );
                            }
                            tried += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(tried > 7000, "{tried}");
}

/// Contestada la pregunta, cada importe va al recurso de su clave.
#[test]
fn r06_once_answered_each_amount_goes_to_its_code() {
    let doc = site();
    for (text, at) in [
        ("1002\t250\n1003\t380\nTOTAL GENERAL\t630", C::NationalCost),
        ("1002\t250\n1003\t380\n\t630", C::ForeignCost),
        ("ACEROS\t\n1002\t250\nCOBRE\t\n1003\t380", C::NationalCost),
        ("1002\t250\n\n1003\t380\n1003\t999", C::NationalCost),
    ] {
        let mut s = open(&doc, &FULL, text, at);
        stops(&doc, &s, text);
        if s.doubt() == Some(Doubt::Header) {
            s.set_header(false);
        }
        assert_eq!(s.doubt(), Some(Doubt::Start), "{text:?}");
        s.set_start(Start::Code);
        s.columns = vec![Target::Cell(CellField::Code), NATIONAL];
        let want = ["100 / -", "200 / -", "300 / -", "400 / -", "500 / -", "250 / -", "380 / -", "800 / -"];
        assert_eq!(costs(&doc, &s), want, "{text:?}");
    }
}

/// La hoja le dio formato de número a la clave, o la clave no existe pero va numerada.
#[test]
fn r06_codes_written_as_numbers_are_asked() {
    let doc = site();
    for text in [
        "1,002\t250\n1,003\t380",
        "1002.00\t250\n1003.00\t380",
        "1,002.00\t250\n9,000.00\t380",
        "5001\t250\n5002\t380",
        "1.01\t250\n1.02\t380\n2.01\t40",
        "01\t250\n05\t380",
        "7\t250\n8\t380\nTOTAL\t630",
    ] {
        for at in [C::NationalCost, C::ForeignCost] {
            stops(&doc, &open(&doc, &FULL, text, at), text);
        }
    }
    // Claves de letras que no existen, desde una celda de texto que las aceptaría.
    for text in ["X-1\t250\nX-2\t380", "X-1\t250\nTOTAL\t380", "Tubo\t250\nX-2\t380"] {
        stops(&doc, &open(&doc, &FULL, text, C::Subfamily), text);
    }
}

/// Lo que se demuestra seguro no pregunta de más.
#[test]
fn r06_plain_blocks_are_still_pasted_at_once() {
    let doc = site();
    for (text, at, want) in [
        ("45\n46", C::NationalCost, ["45 / -", "46 / -", "300 / -"]),
        ("45\n\n46", C::NationalCost, ["45 / -", "200 / -", "46 / -"]),
        ("45\nN/A\n46", C::NationalCost, ["45 / -", "200 / -", "46 / -"]),
        ("1001", C::NationalCost, ["1001 / -", "200 / -", "300 / -"]),
        ("m3\tTubo\nm2\tTubo", C::Unit, ["100 / -", "200 / -", "300 / -"]),
    ] {
        let mut doc = doc.clone();
        let f = doc.catalog.families.add(None, "Acero").unwrap();
        doc.catalog.families.add(Some(f), "Tubo").unwrap();
        let s = open(&doc, &FULL, text, at);
        assert_eq!((s.check(), s.doubt()), (Ok(()), None), "{text:?} {:?}", s.columns);
        assert_eq!(costs(&doc, &s)[..3], want, "{text:?}");
    }
}

/// R‑09: dos columnas de números no dicen cuál es el costo ni en qué moneda está. Se pregunta
/// aunque quepan exactas, y cada respuesta hace lo que dice.
#[test]
fn r09_two_columns_of_numbers_are_asked() {
    let doc = site();
    let short = [C::Code, C::Description, C::Unit, C::NationalCost, C::ForeignCost];
    for (text, view, at) in [
        ("2\t250.50\n4\t380", FULL.as_slice(), C::NationalCost),
        ("2\t250.50\n4\t380", &FULL, C::ForeignCost), // la segunda ya no cabe
        ("$1,250.00\t$9.00\n$90.50\t$8.00", &FULL, C::NationalCost),
        ("450\t72\t522\n460\t73.60\t533.60", &FULL, C::NationalCost),
        ("450\tpendiente\n460\tpendiente\n470\t12", &FULL, C::NationalCost),
        ("ton\t2\t450\nm3\t4\t46", &short, C::Unit),
        ("Cemento\tton\t2\t450\nArena\tm3\t4\t46", &short, C::Description),
        ("MAT-002\tArena\tm3\t2\t450\nMAT-003\tGrava\tm3\t4\t46", &short, C::Code),
        ("250\t5010\n380\t5037", &FULL, C::NationalCost),
        ("250\t\n\t5037", &FULL, C::NationalCost),
    ] {
        stops(&doc, &open(&doc, view, text, at), text);
    }
    // Cantidad y precio: la cantidad no se usa y el precio va a donde se diga.
    let mut s = open(&doc, &FULL, "2\t250.50\n4\t380", C::NationalCost);
    s.columns[0] = Target::Ignore;
    s.set_currency(1, CostPart::National);
    assert_eq!(costs(&doc, &s)[..3], ["250.5 / -", "380 / -", "300 / -"]);
}

/// R‑11: cada renglón raro se contesta aparte. R‑10: también si su texto está en una columna que
/// no se usa.
#[test]
fn r10_r11_each_odd_row_has_its_own_answer() {
    let doc = site();
    let text = "Unidad\tCosto MXN\nton\t10\n\t20\nm3\t30\nTOTAL\t60\npza\t40";
    let mut s = open(&doc, &FULL, text, C::Unit);
    assert_eq!(s.odd_lines(), (vec![(3, "20".into()), (5, "TOTAL · 60".into())], None));
    s.set_skip_line(3, false);
    stops(&doc, &s, text);
    s.set_skip_line(5, true);
    assert_eq!((s.odd_answer(3), s.odd_answer(5), s.odd_lines().1), (Some(false), Some(true), None));
    assert_eq!(costs(&doc, &s)[..5], ["10 / -", "20 / -", "30 / -", "40 / -", "500 / -"]);
    for text in ["Insumo\tCosto MXN\nCemento\t10\nACEROS\t\nVarilla\t20", "Costo MXN\tNotas\n10\ta\n\tACEROS\n20\tb"] {
        let mut s = open(&doc, &FULL, text, C::NationalCost);
        stops(&doc, &s, text);
        s.set_skip_odd(true);
        assert_eq!(costs(&doc, &s)[..3], ["10 / -", "20 / -", "300 / -"], "{text:?}");
    }
}

/// R‑13: contestado «nacional», no entra el renglón que nombra otra moneda en cualquier celda;
/// los demás sí.
#[test]
fn r13_a_row_that_names_another_currency_never_enters_as_pesos() {
    let doc = site();
    for (cell, title) in [
        ("Dlls", "Unidad"),
        ("USD/m3", "Unidad"),
        ("dólares", "Familia"),
        ("EUR", "Descripción"),
        ("Precio en dólares", "Descripción"),
        ("pagar en euros", "Notas"),
        ("M.E.", "Clave de usuario"),
    ] {
        let text = format!("Clave\t{title}\tCosto nacional\nMAT-001\t{cell}\t45\nMAT-002\t\t46");
        let mut s = open(&doc, &FULL, &text, C::Code);
        stops(&doc, &s, &text);
        s.set_currency(2, CostPart::National);
        assert_eq!(costs(&doc, &s)[..2], ["100 / -", "46 / -"], "{text:?}");
    }
    // Un tipo de cambio nombra las dos; una palabra de obra, ninguna.
    for cell in ["Perfil euro", "Marco real", "MXN", "$"] {
        let text = format!("Clave\tDescripción\tCosto nacional\nMAT-001\t{cell}\t45");
        assert_eq!(costs(&doc, &open(&doc, &FULL, &text, C::Code))[0], "45 / -", "{text:?}");
    }
}

/// R‑14: los títulos se preguntan aunque sean más que los datos, con encabezado o sin él.
#[test]
fn r14_many_titles_are_asked_too() {
    let doc = site();
    let view = [C::Code, C::Description, C::NationalCost];
    let rows = |titles: usize| {
        let titles: String = (0..titles).map(|i| format!("TÍTULO {i}\t\n")).collect();
        (format!("Varilla\t10\n{titles}Malla\t20"), format!("{titles}Varilla\t10\nMalla\t20"))
    };
    for n in 1..=5 {
        let (middle, above) = rows(n);
        for (text, body) in [
            (middle.clone(), true),
            (above.clone(), true),
            (format!("Descripción\tCosto MXN\n{middle}"), false),
            (format!("Descripción\tCosto MXN\n{above}"), false),
        ] {
            let mut s = open(&doc, &view, &text, C::Description);
            stops(&doc, &s, &text);
            for _ in 0..3 {
                match s.doubt() {
                    Some(Doubt::Header) => s.set_header(!body),
                    Some(Doubt::Second) => s.set_second(false),
                    Some(Doubt::Start) => s.set_start(Start::Clicked),
                    None => break,
                }
            }
            for (i, ..) in s.unnamed() {
                s.set_currency(i, CostPart::National);
            }
            stops(&doc, &s, &text);
            assert_eq!(s.odd_lines().0.len(), n, "{text:?}");
            s.set_skip_odd(true);
            assert_eq!(
                after(&doc, &s)[..3],
                ["Varilla | 10 / -", "Malla | 20 / -", "Material 3 | 300 / -"],
                "{text:?}"
            );
        }
    }
}

/// R‑15: un importe entra solo en la celda de costo que se eligió; si cae en otro, se pregunta.
#[test]
fn r15_only_the_chosen_cost_cell_says_its_currency() {
    let doc = site();
    let short = [C::Status, C::Code, C::Description, C::Unit, C::NationalCost];
    for (text, at) in [
        ("Activo\tMAT-001\tCemento\tton\t11", C::Code),
        ("Activo\tMAT-001\tCemento\tton\t11", C::Status),
        ("MAT-001\tCemento\tton\t11", C::Code),
        ("Cemento\tton\t11", C::Description),
        ("ton\t11", C::Unit),
    ] {
        let mut s = open(&doc, &short, text, at);
        stops(&doc, &s, text);
        if s.doubt() == Some(Doubt::Start) {
            s.set_start(if text.contains("MAT-") { Start::Code } else { Start::Clicked });
        }
        // «Cemento» es también una clave de la obra: además se pregunta qué es cada columna (R‑16).
        if text.contains("MAT-") {
            let from = short.len() - s.columns.len();
            for (i, c) in short[from..].iter().enumerate().filter(|(_, c)| **c != C::NationalCost) {
                s.columns[i] = match c {
                    C::Code => Target::Cell(CellField::Code),
                    C::Description => Target::Cell(CellField::Description),
                    C::Unit => Target::Cell(CellField::Unit),
                    _ => Target::Ignore,
                };
            }
        }
        let column = s.columns.len() - 1;
        s.set_currency(column, CostPart::Foreign);
        assert_eq!(costs(&doc, &s)[0], "100 / 11", "{text:?} {at:?} {:?} {:?}", s.check(), s.columns);
    }
    for (at, want) in [(C::NationalCost, "11 / -"), (C::ForeignCost, "100 / 11")] {
        assert_eq!(costs(&doc, &open(&doc, &FULL, "11\n12", at))[0], want);
        assert_eq!(costs(&doc, &open(&doc, &FULL, "Costo MXN\n11", at))[0], "11 / -", "manda el encabezado");
    }
}

/// Sin clave, un grupo, una nota o un total entre los datos ocuparía el lugar de un recurso.
#[test]
fn rows_that_are_not_a_resource_are_asked_and_skipped() {
    let doc = site();
    let view = [C::Code, C::Description, C::Unit, C::NationalCost];
    let base = ["Grava\tm3\t45", "Arena\tm3\t46", "Varilla\tkg\t20"];
    for (extra, at) in [
        ("ACEROS\t\t", 1),
        ("ACEROS\t\t", 2),
        ("TOTAL\t\t111", 3),
        ("\tSubtotal\t91", 2),
        ("\t\t91", 2),
        ("Gran total\t\t111", 3),
        ("Precios más IVA\t\t", 3),
        ("IVA 16%\t\t17", 3),
    ] {
        for header in ["", "Descripción\tUnidad\tCosto MXN\n"] {
            let mut lines = base.to_vec();
            lines.insert(at, extra);
            let text = format!("{header}{}", lines.join("\n"));
            let mut s = open(&doc, &view, &text, C::Description);
            stops(&doc, &s, &text);
            for (i, ..) in s.unnamed() {
                s.set_currency(i, CostPart::National);
                stops(&doc, &s, &text);
            }
            let line = at + 1 + usize::from(!header.is_empty());
            assert_eq!(s.odd_lines().0.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [line], "{text:?}");
            s.set_skip_odd(true);
            let got = after(&doc, &s);
            assert_eq!(got[..3], ["Grava | 45 / -", "Arena | 46 / -", "Varilla | 20 / -"], "{text:?}");
            assert_eq!(got[3], "Material 4 | 400 / -", "{text:?}");
            let p = run(&doc, &s);
            assert_eq!((p.skipped(), p.updated()), (1, 3), "{text:?}");
            assert_eq!(p.rows.iter().find(|r| r.outcome == Outcome::Skip).unwrap().line, line);
            // Si el usuario dice que es un dato, guarda su lugar.
            if at < 3 {
                s.set_skip_odd(false);
                assert_eq!(after(&doc, &s)[3], "Varilla | 20 / -", "{text:?}");
            }
        }
    }
    // Un costo vacío y el otro no: no se supone que el importe es del segundo.
    stops(&doc, &open(&doc, &FULL, "\t45\n\t46", C::NationalCost), "vacía");
    // Un total debajo de una sola columna de importes.
    let mut s = open(&doc, &view, "45\n46\nTOTAL\n91", C::NationalCost);
    assert_eq!(s.odd_lines().0.len(), 1);
    s.set_skip_odd(true);
    assert_eq!(s.odd_lines().1, Some(true));
}

/// Un renglón vacío justo bajo el encabezado, sin clave: se pregunta, y ninguna respuesta
/// recorre un importe sin que el usuario lo diga.
#[test]
fn a_blank_row_under_the_header_is_asked() {
    let doc = site();
    for text in ["Costo MXN\n\n45\n46", "Costo nacional\t\n\t\n45\t\n46\t"] {
        let s = open(&doc, &FULL, text, C::NationalCost);
        stops(&doc, &s, text);
        assert_eq!((s.doubt(), s.second_line()), (Some(Doubt::Second), Some((2, String::new()))), "{text:?}");
        let mut own = s.clone();
        own.set_second(false);
        assert_eq!(costs(&doc, &own)[..3], ["100 / -", "45 / -", "46 / -"], "{text:?}");
        let mut part = s;
        part.set_second(true);
        assert_eq!(costs(&doc, &part)[..3], ["45 / -", "46 / -", "300 / -"], "{text:?}");
    }
    // Con clave no hay lugar que guardar, y un vacío en medio no se pregunta (A).
    for text in ["Clave\tCosto MXN\n\nMAT-001\t45", "Costo MXN\n45\n\n46"] {
        assert_eq!(open(&doc, &FULL, text, C::NationalCost).check(), Ok(()), "{text:?}");
    }
}

/// R‑07: la pregunta dice dónde está la otra moneda, y un renglón que la dice no entra como
/// pesos aunque se conteste «nacional».
#[test]
fn r07_the_question_names_the_other_currency() {
    let doc = site();
    for (text, place) in [
        ("PRECIOS EN USD\nClave\tCosto\nMAT-003\t45", "«PRECIOS EN USD»"),
        ("Clave\tCosto\nMAT-003\t45\n\nPrecios en dólares más IVA", "«Precios en dólares más IVA»"),
        ("Clave\tCosto\tNotas\nMAT-003\t45\tdólares c/u", "«dólares c/u»"),
        ("Clave\tPrecio\tMoneda\nMAT-003\t45\tEUR", "«EUR»"),
    ] {
        let s = open(&doc, &FULL, text, C::NationalCost);
        stops(&doc, &s, text);
        let asked = s.unnamed().into_iter().map(|u| u.1).collect::<String>();
        assert!(asked.contains(place), "{text:?}: {asked}");
    }
    let text = "MAT-001\tdólares\t45\n\tACEROS\t\nMAT-002\tpesos\t46\nMAT-003\tUSD/pza\t47";
    let mut s = open(&doc, &FULL, text, C::Code);
    stops(&doc, &s, text);
    s.columns = vec![Target::Cell(CellField::Code), Target::Ignore, NATIONAL];
    assert_eq!(costs(&doc, &s)[..3], ["100 / -", "46 / -", "300 / -"]);
}

/// R‑08: otras maneras de escribir una moneda, y palabras que se le parecen y no lo son.
#[test]
fn r08_other_ways_to_write_a_currency() {
    let doc = site();
    let foreign = ["dollars", "US dollars", "moneda extranjera", "M.E.", "(ME)", "divisas", "yuanes", "yenes"];
    let foreign = foreign.into_iter().chain(["libras", "libras esterlinas", "moneda americana", "canadian dollars"]);
    for m in foreign.chain(["francos suizos", "UDIS", "$US", "dlr"]) {
        for cost in ["Costo nacional", "Costo MXN"] {
            let text = format!("Precios en {m}\nClave\t{cost}\nMAT-001\t45");
            stops(&doc, &open(&doc, &FULL, &text, C::Code), &text);
        }
    }
    for m in ["USD/m3", "USD x pza", "usd por pieza", "EUR/pza", "dólares c/u", "ME", "divisas"] {
        let text = format!("Clave\tCosto nacional\t\nMAT-001\t45\t{m}\nMAT-002\t46\t{m}");
        stops(&doc, &open(&doc, &FULL, &text, C::Code), &text);
    }
    // El encabezado que lo dice va a la moneda extranjera de la obra.
    let s = open(&doc, &FULL, "Clave\tCosto moneda extranjera\nMAT-001\t45", C::Code);
    assert_eq!(costs(&doc, &s)[0], "100 / 45");
    for text in [
        "Clave\tDescripción\tCosto MXN\nMAT-001\tPerfil euro, no me sirve\t45",
        "Clave\tUnidad\tCosto MXN\nMAT-001\tlibras\t45",
        "Clave\tPeso en libras\tCosto MXN\nMAT-001\t3\t45",
        "Clave\tDivisa\tCosto MXN\nMAT-001\tMXN\t45",
        "Clave\tCosto MXN\tMoneda\nMAT-001\t45\tMXN/pza",
    ] {
        let s = open(&doc, &FULL, text, C::Code);
        assert_eq!((s.check(), costs(&doc, &s)[0].as_str()), (Ok(()), "45 / -"), "{text:?} {:?}", s.unnamed());
    }
}

/// En una obra que no captura en pesos, «pesos» no es su moneda nacional.
#[test]
fn pesos_are_not_the_national_currency_of_every_site() {
    let doc = site_in("USD", "EUR");
    for text in [
        "Clave\tCosto pesos\nMAT-001\t45",
        "Clave\tCosto MXN\nMAT-001\t45",
        "Clave\tCosto M.N.\nMAT-001\t45",
        "Precios en pesos\nClave\tCosto nacional\nMAT-001\t45",
        "Clave\tCosto nacional\tMoneda\nMAT-001\t45\tpesos",
        "Clave\tCosto nacional\t\nMAT-001\t45\tpesos",
    ] {
        let s = open(&doc, &FULL, text, C::Code);
        assert_eq!(costs(&doc, &s)[0], "100 / -", "{text:?}");
        stops(&doc, &s, text);
    }
    let s = open(&doc, &FULL, "Clave\tCosto USD\nMAT-001\t45", C::Code);
    assert_eq!(costs(&doc, &s)[0], "45 / -");
}
