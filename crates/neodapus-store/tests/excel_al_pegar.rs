//! Lo que Excel puede cambiar o dejar mal al copiar una hoja (RN‑07f y RN‑07g, hallazgos M‑1 y
//! M‑2 de la auditoría general de M1.2): los avisos no cambian nada, y un renglón con un error
//! no entra ni a medias.

mod copia_datos;

use copia_datos::*;
use neodapus_app::excel::ERRORS;
use neodapus_app::resource_paste::{Outcome, Place, Plan, Setup, Target, plan};
use neodapus_app::resources::CellField;
use neodapus_app::{ProjectDocument, Session};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use rust_decimal_macros::dec;

fn work(codes: &[&str]) -> Session {
    let mut s = project("Obra", "MXN", ("MXN", dec!(1)), None);
    for (i, c) in codes.iter().enumerate() {
        let r = Resource {
            description: format!("Descripción de {c}"),
            price: Some(price(Some(rust_decimal::Decimal::from(10 * (i + 1))), None, 3)),
            ..res(K::Material, c, "pza")
        };
        add(&mut s, r);
    }
    s
}

fn read(s: &Session, text: &str) -> Setup {
    Setup::new(&s.doc().catalog, ResourceList::Kind(K::Material), text, Place::default()).unwrap()
}

fn preview(s: &Session, x: &Setup) -> Plan {
    assert_eq!(x.check(), Ok(()));
    plan(&s.doc().catalog, x, now(), chrono::NaiveDate::from_ymd_opt(2026, 12, 29).unwrap())
}

fn by_code<'a>(d: &'a ProjectDocument, code: &str) -> &'a Resource {
    d.catalog.resources.all().iter().find(|r| r.code == code).unwrap_or_else(|| panic!("{code}"))
}

fn why(p: &Plan, i: usize) -> &str {
    match &p.rows[i].outcome {
        Outcome::Reject(w) => w,
        other => panic!("{i}: {other:?}"),
    }
}

/// Los errores escritos aparte del programa, copiados de la ayuda de Microsoft (D‑196): si en el
/// programa falta uno, sobra o cambia una letra, la prueba falla.
const WRITTEN: &str = "
    #N/D #N/A #¿NOMBRE? #NAME? #¡NULO! #NULL! #¡NUM! #NUM! #¡REF! #REF! #¡VALOR! #VALUE! #¡DIV/0! #DIV/0!
    #OBTENIENDO_DATOS #GETTING_DATA #¡DESBORDAMIENTO! #DESBORDAMIENTO! #SPILL! #CALC! #¡CAMPO! #CAMPO! #FIELD!
    #CONECTAR! #CONNECT! #DESCONOCIDO! #UNKNOWN! #¡BLOQUEADO! #BLOCKED! #¡OCUPADO! #OCUPADO! #OCUPADO #BUSY!
    #PYTHON! #TIMEOUT!";

#[test]
fn the_list_of_errors_is_the_one_microsoft_writes() {
    let written: std::collections::BTreeSet<_> = WRITTEN.split_whitespace().collect();
    assert_eq!(ERRORS.into_iter().collect::<std::collections::BTreeSet<_>>(), written);
    assert_eq!((ERRORS.len(), written.len()), (35, 35));
}

/// Cada error que se reconoce, y las columnas angostas, en la descripción, la unidad y la clave:
/// el renglón completo queda fuera, se dice cuál, y los demás entran.
#[test]
fn a_row_with_an_excel_error_changes_nothing_and_the_others_go_in() {
    let hashes: Vec<String> = [4, 5, 8, 10, 25].map(|n| "#".repeat(n)).into();
    let all = WRITTEN.split_whitespace().map(str::to_string).chain(hashes);
    for bad in all.flat_map(|e| [e.clone(), format!(" {e} "), e.to_lowercase()]) {
        for (column, row) in [
            ("Descripción", format!("A\t{bad}\tkg\t99")),
            ("Unidad", format!("A\tOtra\t{bad}\t99")),
            ("Clave", format!("{bad}\tOtra\tkg\t99")),
        ] {
            let mut s = work(&["A", "B"]);
            let before = s.doc().clone();
            let text =
                format!("Clave\tDescripción\tUnidad\tCosto nacional MXN\nB\tBuena\tm\t77\n{row}\nC\tNueva\tm\t5");
            let p = preview(&s, &read(&s, &text));
            assert_eq!((p.updated(), p.created(), p.rejected()), (1, 1, 1), "{bad} en {column}");
            assert_eq!(p.rows[1].line, 3);
            let said = why(&p, 1);
            assert!(said.contains(&format!("«{column}»")) && said.contains(&format!("«{}»", bad.trim())), "{said}");
            assert!(p.rows[1].detail.is_empty() && p.rows[1].notes.is_empty());
            s.execute(p.command.unwrap()).unwrap();
            assert_eq!(by_code(s.doc(), "A"), by_code(&before, "A"), "{bad} en {column}: conserva todo");
            assert_eq!(s.doc().catalog.prices.of(by_code(&before, "A").id).unwrap().records().len(), 1);
            assert_eq!(by_code(s.doc(), "B").description, "Buena");
            assert_eq!(s.doc().catalog.resources.all().len(), 3);
            s.undo().unwrap();
            assert_eq!(s.doc().catalog.resources.all(), before.catalog.resources.all());
        }
    }
}

/// Dentro de un texto más largo es un texto, y en una columna que no se usa no importa.
#[test]
fn a_longer_text_and_an_unused_column_do_not_count() {
    let mut s = work(&["A", "B", "C", "D"]);
    let text = "Clave\tDescripción\tUnidad\tNotas\nA\tCable ####\tpza\t#N/D\nB\t#REF! en una descripción más larga\tpza\t####\n\
                C\t###\tpza\t#NAME?\nMAT-####-01\tNueva\tpza\t";
    let mut x = read(&s, text);
    x.columns[3] = Target::Ignore;
    // La nueva no trae costo: se le quita la clave para que solo cuente lo del error.
    let p = preview(&s, &x);
    let said: Vec<_> = p.rows.iter().map(|r| format!("{:?}", r.outcome)).collect();
    assert!(said.iter().all(|t| !t.contains("Excel")), "{said:?}");
    assert_eq!(p.updated(), 3);
    s.execute(p.command.unwrap()).unwrap();
    assert_eq!(by_code(s.doc(), "A").description, "Cable ####");
    assert_eq!(by_code(s.doc(), "B").description, "#REF! en una descripción más larga");
    assert_eq!(by_code(s.doc(), "C").description, "###");
    // La misma columna, usada: los que traen error ya no entran.
    let mut x = read(&s, text);
    x.columns[3] = Target::Cell(CellField::UserCode);
    let p = preview(&s, &x);
    assert!((0..3).all(|i| why(&p, i).contains("Excel")), "{:?}", p.rows);
}

/// Sin clave, los renglones van por su lugar: el que trae un error guarda el suyo.
#[test]
fn without_a_code_the_row_with_an_error_keeps_its_place() {
    let mut s = work(&["A", "B", "C"]);
    let targets = s.doc().catalog.resources.all().iter().map(|r| r.id).collect();
    let place = Place { visible: &[ResourceColumn::Unit], clicked: Some(ResourceColumn::Unit), targets, copied: None };
    let mut x = Setup::new(&s.doc().catalog, ResourceList::Kind(K::Material), "Unidad\nkg\n#N/D\nm", place).unwrap();
    x.columns[0] = Target::Cell(CellField::Unit);
    let p = preview(&s, &x);
    assert!(why(&p, 1).contains("«#N/D»"));
    s.execute(p.command.unwrap()).unwrap();
    let units: Vec<_> = s.doc().catalog.resources.all().iter().map(|r| r.unit.as_str()).collect();
    assert_eq!(units, ["kg", "pza", "m"]);
}

/// La clave que perdió sus ceros se avisa con la que se le parece. No se cambia ni se junta.
#[test]
fn a_code_that_excel_may_have_changed_is_told_and_never_touched() {
    let mut s = work(&["001", "3/8", "1.5"]);
    let text = "Clave\tDescripción\tUnidad\tCosto nacional MXN\n1\tUno\tpza\t5\n03-ago\tVarilla\tpza\t6\n77\tSin parecido\tpza\t7\n\
                001\tCompleta\tpza\t8";
    let p = preview(&s, &read(&s, text));
    assert_eq!((p.created(), p.updated(), p.rejected()), (3, 1, 0));
    let odd = p.odd_codes();
    assert_eq!(odd.len(), 2, "{odd:?}");
    assert!(odd[0].starts_with("Renglón 2: ") && odd[0].contains("«1»") && odd[0].contains("«001»"), "{odd:?}");
    assert!(odd[1].starts_with("Renglón 3: ") && odd[1].contains("«03-ago»") && odd[1].contains("«3/8»"), "{odd:?}");
    assert!(p.rows[2].notes.is_empty() && p.rows[3].notes.is_empty());
    let before = s.doc().clone();
    s.execute(p.command.unwrap()).unwrap();
    // Quien siguió recibe justo lo que pegó: «1» es otro recurso y «001» conserva su clave.
    let d = s.doc();
    assert_eq!((by_code(d, "1").description.as_str(), by_code(d, "001").description.as_str()), ("Uno", "Completa"));
    assert_eq!(by_code(d, "3/8"), by_code(&before, "3/8"));
    assert_eq!(by_code(d, "03-ago").description, "Varilla");
    assert_eq!(d.catalog.resources.all().len(), 6);
    assert!(d.catalog.merges.all().is_empty());
}

/// Si existen las dos, el precio va a la que llegó, y también se avisa: puede ser de la otra.
#[test]
fn both_codes_exist_and_it_is_told() {
    let s = work(&["1", "001"]);
    let p = preview(&s, &read(&s, "Clave\tCosto nacional MXN\n1\t25"));
    assert_eq!(p.rows[0].id, Some(by_code(s.doc(), "1").id));
    assert!(p.odd_codes()[0].contains("«001»"));
}
