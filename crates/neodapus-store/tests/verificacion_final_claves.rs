//! Llevada al repositorio como regresión; los casos y los resultados son los de la auditoría.
//! Sexta verificación (87f0bd4). Dos columnas con claves de la obra: no se sabe cuál dice el recurso. Se detiene hasta decirlo; contestar la moneda no basta.
#![allow(clippy::all, unused)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
#[test]
fn r16_dos_columnas_de_claves() {
    let mut m = demo::demo_document();
    let ids = mats(&m);
    for (i, k) in [(4, "A1"), (5, "A2"), (6, "A3")] {
        let mut x = m.catalog.resources.get(ids[i]).unwrap().clone();
        x.code = k.into();
        m.catalog.replace_resource(x).unwrap();
    }
    let co = [C::Code, C::Description, C::NationalCost, C::ForeignCost];
    let mut mal = vec![];
    for (n, v, t) in [
        ("dos renglones", &vis(MAT)[..], "A1\tMAT-001\t45\nA2\tMAT-002\t46"),
        ("tres renglones", &co, "A1\tMAT-001\t45\nA2\tMAT-002\t46\nA3\tMAT-003\t47"),
        ("un renglón", &co, "A1\tMAT-001\t45"),
        ("con total", &co, "A1\tMAT-001\t45\nA2\tMAT-002\t46\n\tTOTAL\t91"),
        ("clave al final", &co, "A1\tCemento\t45\t\tMAT-001\nA2\tArena\t46\t\tMAT-002"),
    ] {
        for en in [C::Code, C::Description, C::NationalCost] {
            let mut s = Setup::new(
                &m.catalog,
                MAT,
                t,
                Place { visible: v, clicked: Some(en), targets: mats(&m), copied: None },
            )
            .unwrap();
            if s.doubt().is_some() {
                continue;
            }
            for (i, ..) in s.unnamed() {
                s.set_currency(i, CostPart::National)
            }
            s.set_skip_odd(true);
            if let Some(c) = plan(&m.catalog, &s, Utc::now(), hoy()).command {
                let mut x = m.clone();
                c.apply(&mut x).unwrap();
                mal.push(format!("{n}, desde {}: A1 {}, MAT-001 {}", en.label(), costo(&x, "A1"), costo(&x, "MAT-001")))
            }
        }
    }
    assert!(mal.is_empty(), "{mal:#?}");
}
