//! Llevada al repositorio como regresión; los casos y los resultados son los de la auditoría.
//! Quinta verificación: R-13, R-14 y el importe que cae en un costo que no es la celda elegida (R-15).
#![allow(clippy::all, unused)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
fn abre(d: &ProjectDocument, v: &[C], t: &str, en: Option<C>) -> Setup {
    Setup::new(&d.catalog, MAT, t, Place { visible: v, clicked: en, targets: mats(d), copied: None }).unwrap()
}
fn va(d: &ProjectDocument, s: &Setup) -> Option<ProjectDocument> {
    plan(&d.catalog, s, Utc::now(), hoy()).command.map(|c| {
        let mut x = d.clone();
        c.apply(&mut x).unwrap();
        x
    })
}
fn costos(d: &ProjectDocument, k: &[&str]) -> Vec<String> {
    k.iter().map(|c| costo(d, c)).collect()
}
const CORTA: [C; 4] = [C::Code, C::Description, C::NationalCost, C::ForeignCost];
/// Contestado «nacional», el renglón que dice otra moneda no entra, esté donde esté, y los demás sí.
#[test]
fn r13_otra_moneda_en_una_celda_que_se_usa() {
    let d = demo::demo_document();
    let mut mal = vec![];
    for mon in ["USD", "Dlls", "dólares", "US$", "EUR", "Dólares americanos"] {
        for (n, t) in [
            ("unidad", format!("Clave\tUnidad\tCosto nacional MXN\nMAT-002\t{mon}\t52\nMAT-004\tM.N.\t54")),
            (
                "unidad con grupo",
                format!("Clave\tUnidad\tCosto nacional\nMAT-002\t{mon}\t52\n\tOBRA CIVIL\t\nMAT-004\tM.N.\t54"),
            ),
            ("descripción", format!("Clave\tDescripción\tCosto MXN\nMAT-002\t{mon}\t52\nMAT-004\tMXN\t54")),
            ("familia", format!("Clave\tFamilia\tCosto MXN\nMAT-002\t{mon}\t52\n\tOBRA CIVIL\t\nMAT-004\tPesos\t54")),
            (
                "sin encabezado",
                format!("MAT-002\tm3\t{mon}\t52\nMAT-004\tton\tM.N.\t54\n\t\tOBRA CIVIL\t\nMAT-006\tm\tM.N.\t56"),
            ),
            ("sin encabezado, junto al costo", format!("MAT-002\t{mon}\t52\n\tOBRA CIVIL\t\nMAT-004\tMXN\t54")),
            ("precio con unidad", format!("Clave\tUnidad\tCosto MXN\nMAT-002\t{mon}/m3\t52\nMAT-004\tm3\t54")),
        ] {
            let mut s = abre(&d, &vis(MAT), &t, Some(C::Code));
            if let Some(x) = va(&d, &s) {
                if costo(&x, "MAT-002") != "420 / -" {
                    mal.push(format!("{n} {mon}: sin contestar, {}", costo(&x, "MAT-002")))
                }
            }
            for (i, ..) in s.unnamed() {
                s.set_currency(i, CostPart::National)
            }
            if let Some(x) = va(&d, &s) {
                let c = costos(&x, &["MAT-002", "MAT-004"]);
                if c[0] != "420 / -" {
                    mal.push(format!("{n} {mon}: contestado, {c:?}"))
                }
            }
        }
    }
    assert!(mal.is_empty(), "{} casos: {mal:#?}", mal.len());
}
/// Palabras de obra que también son nombres de moneda no estorban.
#[test]
fn r13_palabras_de_obra() {
    let d = demo::demo_document();
    let mut mal = vec![];
    for (u, x) in [
        ("libra", "Clavo de 4 pulgadas"),
        ("lb", "Clavo"),
        ("Lbs", "Soldadura"),
        ("pza", "Corona para cadena"),
        ("pza", "Marco de madera"),
        ("m2", "Piso real"),
        ("pza", "Peso para contrapeso"),
        ("lote", "Dólar decorativo"),
        ("m", "Franco"),
        ("m3", "Arena"),
    ] {
        let s = abre(
            &d,
            &vis(MAT),
            &format!("Clave\tDescripción\tUnidad\tCosto nacional MXN\nMAT-002\t{x}\t{u}\t52\nMAT-004\t{x}\t{u}\t54"),
            Some(C::Code),
        );
        match va(&d, &s) {
            Some(y) if costos(&y, &["MAT-002", "MAT-004"]) == ["52 / -", "54 / -"] => {}
            _ => mal.push(format!("{x} / {u}: {:?}", s.check().err())),
        }
    }
    for m in &mal {
        println!("ESTORBA · {m}");
    }
    assert!(mal.is_empty(), "{mal:#?}");
}
/// Aunque los grupos, títulos o notas sean más de la mitad, se preguntan; y contestar que se saltan deja cada importe en su recurso.
#[test]
fn r14_mas_grupos_que_datos() {
    let d = demo::demo_document();
    let mut mal = vec![];
    for (n, t, en, v) in [
        ("bajo el primer dato", "Varilla\t10\nMALLAS\nPINTURAS\nTUBOS\nMalla\t20", C::Description, &CORTA[..]),
        ("arriba", "Aceros del Bajío\nVigencia 15 días\nObra norte\nVarilla\t10\nMalla\t20", C::Description, &CORTA),
        ("alternados", "ACEROS\nVarilla\t10\nMALLAS\nPINTURAS\nMalla\t20\nTUBOS\nNOTAS", C::Description, &CORTA),
        (
            "con encabezado",
            "Descripción\tCosto MXN\nVarilla\t10\nMALLAS\t\nPINTURAS\t\nTUBOS\t\nMalla\t20",
            C::Description,
            &CORTA,
        ),
        (
            "en columna que no se usa",
            "Insumo\tCosto MXN\nVarilla\t10\nMALLAS\t\nPINTURAS\t\nTUBOS\t\nMalla\t20",
            C::NationalCost,
            &CORTA,
        ),
        (
            "mezclados",
            "Unidad\tCosto MXN\nton\t10\nOBRA CIVIL\t\nOBRA NEGRA\t\nACABADOS FINOS\t\nm3\t20",
            C::Unit,
            &vis(MAT)[..],
        ),
    ] {
        let s0 = abre(&d, v, t, Some(en));
        let sin = va(&d, &s0);
        if let Some(x) = &sin {
            if costos(x, &["MAT-001", "MAT-002"]) != ["10 / -", "20 / -"] {
                mal.push(format!(
                    "{n}: entra sin preguntar, {:?}",
                    costos(x, &["MAT-001", "MAT-002", "MAT-003", "MAT-004", "MAT-005"])
                ));
                continue;
            }
        }
        let mut s = s0;
        for _ in 0..6 {
            match s.doubt() {
                Some(Doubt::Header) => {
                    let h = t.starts_with("Desc") || t.starts_with("Ins") || t.starts_with("Uni");
                    s.set_header(h)
                }
                Some(Doubt::Second) => s.set_second(false),
                Some(Doubt::Start) => s.set_start(Start::Clicked),
                None => break,
            }
        }
        for (i, ..) in s.unnamed() {
            s.set_currency(i, CostPart::National)
        }
        s.set_skip_odd(true);
        match va(&d, &s) {
            Some(x) if costos(&x, &["MAT-001", "MAT-002"]) == ["10 / -", "20 / -"] => {}
            Some(x) => mal.push(format!(
                "{n}: contestado, {:?} raros {:?}",
                costos(&x, &["MAT-001", "MAT-002", "MAT-003", "MAT-004", "MAT-005"]),
                s.odd_lines().0.len()
            )),
            None => mal.push(format!("{n}: no deja pegar, {:?}", s.check())),
        }
    }
    assert!(mal.is_empty(), "{mal:#?}");
}
/// Los precios pendientes guardan su lugar si se contesta que son datos.
#[test]
fn r14_precios_pendientes() {
    let d = demo::demo_document();
    let mut s = abre(
        &d,
        &CORTA,
        "Descripción\tCosto MXN\nVarilla\t10\nMalla\t\nPintura\t\nTubo\t\nCable\t20",
        Some(C::Description),
    );
    if s.doubt() == Some(Doubt::Second) {
        s.set_second(false)
    }
    s.set_skip_odd(false);
    assert_eq!(
        costos(&va(&d, &s).unwrap(), &["MAT-001", "MAT-002", "MAT-003", "MAT-004", "MAT-005"]),
        ["10 / -", "420 / -", "465 / -", "21800 / -", "20 / -"]
    );
}
/// Un importe sin encabezado que cae en un costo que no fue la celda elegida se pregunta; en la celda elegida entra.
#[test]
fn r15_un_solo_importe() {
    let d = demo::demo_document();
    let mut mal = vec![];
    let v1 = [C::Status, C::Code, C::Description, C::Unit, C::NationalCost];
    let v2 = [C::Code, C::NationalCost];
    let v3 = [C::Code, C::Description, C::ForeignCost];
    for (n, v, t, en) in [
        (
            "copia con un costo",
            &v1[..],
            "Activo\tMAT-001\tCemento\tton\t11\nActivo\tMAT-002\tArena\tm3\t12",
            Some(C::Code),
        ),
        ("clave y costo", &v2, "MAT-001\t11\nMAT-002\t12", Some(C::Code)),
        ("clave y costo, sin celda", &v2, "MAT-001\t11\nMAT-002\t12", None),
        ("un renglón", &v2, "MAT-001\t11", Some(C::Code)),
        ("extranjero", &v3, "MAT-001\tCemento\t11\nMAT-002\tArena\t12", Some(C::Code)),
        ("desde la descripción", &CORTA, "Cemento\t11\nArena\t12", Some(C::Description)),
        ("desde la unidad", &v1, "ton\t11\nm3\t12", Some(C::Unit)),
        ("desde el nacional, vacío", &CORTA, "\t11\n\t12", Some(C::NationalCost)),
        ("con estado", &v1, "Activo\tMAT-001\tCemento\tton\t11", Some(C::Status)),
    ] {
        let s = abre(&d, v, t, en);
        if let Some(x) = va(&d, &s) {
            mal.push(format!("{n}: entra, {:?}", costos(&x, &["MAT-001", "MAT-002"])))
        }
        let mut s = s;
        if s.doubt() == Some(Doubt::Start) {
            s.set_start(if t.contains("MAT-") { Start::Code } else { Start::Clicked })
        }
        for (i, ..) in s.unnamed() {
            s.set_currency(i, CostPart::Foreign)
        }
        match va(&d, &s) {
            Some(x) if costo(&x, "MAT-001").ends_with("/ 11") => {}
            x => mal.push(format!("{n}: contestado extranjero, {:?} {:?}", x.map(|x| costo(&x, "MAT-001")), s.check())),
        }
    }
    for (en, q) in [(C::NationalCost, "11 / -"), (C::ForeignCost, "3950 / 11")] {
        let s = abre(&d, &CORTA, "11\n12", Some(en));
        match va(&d, &s) {
            Some(x) if costo(&x, "MAT-001") == q => {}
            x => mal.push(format!("importe suelto en {}: {:?}", en.label(), x.map(|x| costo(&x, "MAT-001")))),
        }
    }
    assert!(mal.is_empty(), "{mal:#?}");
}
