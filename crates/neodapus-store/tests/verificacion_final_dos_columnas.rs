//! Llevada al repositorio como regresión; los casos y los resultados son los de la auditoría.
//! Tercera verificación (81b82f3). Sin encabezado, dos columnas de números no dicen cuál es el costo ni en
//! qué moneda: cantidad y precio, clave y precio, precio e IVA. Se pregunta; nunca entran solas.
#![allow(clippy::all, unused)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
fn abre(d: &ProjectDocument, v: &[C], t: &str, en: C) -> Setup {
    Setup::new(&d.catalog, MAT, t, Place { visible: v, clicked: Some(en), targets: mats(d), copied: None }).unwrap()
}
/// R-09.
#[test]
fn r09_dos_columnas_de_numeros_se_preguntan() {
    let d = demo::demo_document();
    let mut mal = vec![];
    let (ini, media, corta) = (
        vis(MAT),
        vec![C::Code, C::Description, C::Unit, C::NationalCost, C::ForeignCost],
        vec![C::Code, C::Description, C::NationalCost, C::ForeignCost],
    );
    for (n, t, en, v) in [
        ("cantidad y precio", "2\t250.50\n4\t380", C::NationalCost, &ini),
        ("cantidad, precio e importe", "2\t250\t500\n4\t380\t1520", C::NationalCost, &ini),
        ("precio e IVA", "450\t72\n460\t73.60", C::NationalCost, &ini),
        ("precio y precio anterior", "450\t430\n460\t455", C::NationalCost, &ini),
        ("unidad, cantidad y precio", "ton\t2\t450\nm3\t4\t46", C::Unit, &media),
        ("descripción, cantidad y precio", "Cemento\t2\t450\nArena\t4\t46", C::Description, &corta),
        ("clave nueva y precio", "5010\t250\n5037\t380", C::NationalCost, &ini),
        ("clave nueva y precio, extranjero", "5010\t250\n5037\t380", C::ForeignCost, &ini),
        ("precio y clave nueva", "250\t5010\n380\t5037", C::NationalCost, &ini),
    ] {
        let s = abre(&d, v, t, en);
        let p = plan(&d.catalog, &s, Utc::now(), hoy());
        if let Some(c) = p.command {
            let mut x = d.clone();
            c.apply(&mut x).unwrap();
            mal.push(format!("{n}: MAT-001 {}", costo(&x, "MAT-001")))
        }
    }
    assert!(mal.is_empty(), "entran sin preguntar: {mal:#?}");
}
/// R-10: el grupo se pregunta aunque su texto esté en una columna que no se usa.
#[test]
fn r10_grupo_en_una_columna_que_no_se_usa() {
    let d = demo::demo_document();
    let s = abre(&d, &vis(MAT), "Insumo\tCosto MXN\nCemento\t10\nACEROS\t\nVarilla\t20", C::NationalCost);
    assert!(
        plan(&d.catalog, &s, Utc::now(), hoy()).command.is_none(),
        "«ACEROS» ocupa el lugar de MAT-002 sin preguntar"
    );
}
/// R-11: un renglón bueno sin unidad y un total se contestan por separado. En 81b82f3 había una
/// sola respuesta y ninguna servía; el resultado esperado es el de la auditoría.
#[test]
fn r11_una_respuesta_para_renglones_distintos() {
    let d = demo::demo_document();
    let t = "Unidad\tCosto MXN\nton\t10\n\t20\nm3\t30\nTOTAL\t60\npza\t40";
    let mut s = abre(&d, &vis(MAT), t, C::Unit);
    assert_eq!(s.odd_lines().0.len(), 2);
    s.set_skip_line(3, false);
    s.set_skip_line(5, true);
    let mut x = d.clone();
    plan(&d.catalog, &s, Utc::now(), hoy()).command.unwrap().apply(&mut x).unwrap();
    let r = ["MAT-001", "MAT-002", "MAT-003", "MAT-004"].map(|c| costo(&x, c));
    assert_eq!(r, ["10 / -", "20 / -", "30 / -", "40 / -"]);
}
