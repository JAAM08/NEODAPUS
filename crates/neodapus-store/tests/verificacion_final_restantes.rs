//! Prueba de la segunda verificación independiente, sobre 0c3f9af (24/12/2026), llevada al
//! repositorio como regresión. Los casos y los resultados esperados son los que escribió la
//! auditoría.
//!
//! Lo que todavía falla en 0c3f9af, con el resultado que DEBE salir. Que se detenga siempre vale.
#![allow(clippy::all, unused)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
fn abre(d: &ProjectDocument, v: &[C], t: &str, desde: &str, en: C) -> Setup {
    let ids = mats(d);
    let i = ids.iter().position(|x| Some(*x) == id(d, desde)).unwrap();
    Setup::new(&d.catalog, MAT, t, Place { visible: v, clicked: Some(en), targets: ids[i..].to_vec(), copied: None })
        .unwrap()
}
fn con_numericas() -> ProjectDocument {
    let mut d = demo::demo_document();
    let mut s = arma(
        &d,
        "Clave\tDescripción\tUnidad\tCosto MXN\n1001\tCable\tm\t200\n1002\tContacto\tpza\t90",
        None,
        None,
        None,
    );
    s.new_families = false;
    assert!(pega(&mut d, &s));
    d
}
/// R-06: la primera columna trae claves de la obra. Un renglón de total, de grupo, una nota o una clave
/// repetida no cambian eso: se pregunta igual que con la tabla limpia, y no se pega por posición.
#[test]
fn r06_claves_de_la_obra_con_un_renglon_distinto() {
    let mut mal = vec![];
    let toda = vis(MAT);
    let corta = vec![C::Code, C::Description, C::NationalCost];
    let restos = [
        ("total", "TOTAL GENERAL\t630"),
        ("total sin rótulo", "\t630"),
        ("grupo", "\tACEROS"),
        ("nota", "Precios más IVA"),
        ("clave repetida", "@\t380"),
    ];
    for (nombre, v, en, a, b) in [
        ("numéricas, celda de costo nacional", &toda, C::NationalCost, "1001", "1002"),
        ("numéricas, celda de costo extranjero", &toda, C::ForeignCost, "1001", "1002"),
        ("de letras, celda de subfamilia", &toda, C::Subfamily, "MAT-003", "MAT-005"),
        ("de letras, vista corta, celda de descripción", &corta, C::Description, "MAT-003", "MAT-005"),
    ] {
        for (r, texto) in [("limpia", "")].into_iter().chain(restos) {
            let mut d = con_numericas();
            let antes = d.clone();
            let t = format!("{a}\t250\n{b}\t380\n{}", texto.replace('@', b));
            let s = abre(&d, v, t.trim_end_matches('\n'), "MAT-001", en);
            if let Some(c) = plan(&d.catalog, &s, Utc::now(), hoy()).command {
                c.apply(&mut d).unwrap();
            }
            let x = |d: &ProjectDocument, c: &str| d.catalog.resources.get(id(d, c).unwrap()).unwrap().clone();
            if ["MAT-001", "MAT-002"].iter().any(|c| x(&d, c) != x(&antes, c)) {
                mal.push(format!("{nombre} + {r}: MAT-001 {} ", costo(&d, "MAT-001")));
            }
        }
    }
    assert!(mal.is_empty(), "se pegó por posición sin preguntar en {}: {mal:#?}", mal.len());
}
/// R-07: si lo pegado nombra otra moneda, la pregunta del costo lo dice. Hoy solo dice «no dice su moneda».
#[test]
fn r07_la_pregunta_dice_la_otra_moneda() {
    let mut mal = vec![];
    for t in [
        "PRECIOS EN USD\t\nClave\tCosto\nMAT-003\t45",
        "Clave\tCosto\nMAT-003\t45\n\nPrecios en dólares más IVA\t",
        "Clave\tCosto\n\tunitario\n\tUSD\nMAT-003\t45",
        "MAT-003\tdólares\t45\n\tACEROS\t\nMAT-004\tpesos\t46",
        "MAT-003\t45 USD\nMAT-004\t46 USD",
    ] {
        let d = demo::demo_document();
        let s = arma(&d, t, Some("MAT-003"), Some(C::Code), None);
        let q: String = s.unnamed().iter().map(|u| u.1.clone()).collect();
        println!("{q:?} {:?}", s.notes());
        let f = q.to_lowercase();
        if !(f.contains("usd") || f.contains("dólar")) {
            mal.push((t, q));
        }
    }
    assert!(mal.is_empty(), "{mal:#?}");
}
/// R-08: monedas escritas de otra manera, arriba o al lado de un encabezado que dice pesos.
#[test]
fn r08_monedas_que_no_se_reconocen() {
    let mut mal = vec![];
    for m in ["dollars", "US dollars", "moneda extranjera", "M.E.", "yuanes", "libras esterlinas"] {
        let mut d = demo::demo_document();
        let s = arma(&d, &format!("Precios en {m}\t\nClave\tCosto nacional\nMAT-003\t45"), None, None, None);
        pega(&mut d, &s);
        if costo(&d, "MAT-003").starts_with("45 ") {
            mal.push(m)
        }
    }
    for m in ["USD/m3", "USD x pza", "EUR/pza"] {
        let mut d = demo::demo_document();
        let s = arma(&d, &format!("Clave\tCosto nacional\t\nMAT-003\t45\t{m}\nMAT-004\t46\t{m}"), None, None, None);
        pega(&mut d, &s);
        if costo(&d, "MAT-003").starts_with("45 ") {
            mal.push(m)
        }
    }
    assert!(mal.is_empty(), "{mal:?}");
}
