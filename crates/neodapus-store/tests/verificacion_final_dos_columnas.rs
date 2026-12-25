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
/// R-11: un renglón bueno sin unidad y un total se contestan por separado, en cualquier orden, y falta una respuesta no deja pegar.
#[test]
fn r11_cada_renglon_con_su_respuesta() {
    let d = demo::demo_document();
    for orden in [[3, 5], [5, 3]] {
        let mut s = abre(&d, &vis(MAT), "Unidad\tCosto MXN\nton\t10\n\t20\nm3\t30\nTOTAL\t60\npza\t40", C::Unit);
        assert_eq!(s.odd_lines().0.iter().map(|x| x.0).collect::<Vec<_>>(), [3, 5]);
        s.set_skip_line(orden[0], orden[0] == 5);
        assert!(plan(&d.catalog, &s, Utc::now(), hoy()).command.is_none());
        s.set_skip_line(orden[1], orden[1] == 5);
        let mut x = d.clone();
        plan(&d.catalog, &s, Utc::now(), hoy()).command.unwrap().apply(&mut x).unwrap();
        assert_eq!(
            ["MAT-001", "MAT-002", "MAT-003", "MAT-004"].map(|c| costo(&x, c)),
            ["10 / -", "20 / -", "30 / -", "40 / -"]
        );
    }
}
/// R-12: «Copiar» no pone encabezados. Si la obra de origen usa otra moneda y NEODAPUS ya no recuerda la copia (otra ventana abierta, o se cerró y se volvió a abrir), los renglones completos entran desde la celda de la clave como si fueran de la moneda de esta obra.
#[test]
fn r12_copia_de_otra_obra_con_otra_moneda() {
    let mut mal = vec![];
    for (nac, ext) in [("USD", Some("MXN")), ("MXN", Some("EUR")), ("USD", None)] {
        let mut o = demo::demo_document();
        let mut set = o.catalog.currencies.clone();
        set.national = Currency::described(nac, set.national.factor);
        set.foreign = ext.map(|e| Currency::described(e, set.national.factor));
        o.catalog.currencies = set;
        let v = vis(MAT);
        let i = v.iter().position(|c| *c == C::NationalCost).unwrap();
        let ids = mats(&o)[..3].to_vec();
        let t =
            to_tsv(&o.catalog, &CostTable::compute(&o.catalog, RoundingStrategy::HalfAwayFromZero), &v, &ids, false);
        let t = t
            .lines()
            .map(|l| {
                let mut c: Vec<&str> = l.split('\t').collect();
                (c[i], c[i + 1]) = ("11", if ext.is_some() { "71" } else { "" });
                c.join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let mut d = demo::demo_document();
        let s = abre(&d, &v, &t, C::Code);
        if let Some(c) = plan(&d.catalog, &s, Utc::now(), hoy()).command {
            c.apply(&mut d).unwrap();
            mal.push(format!("11 {nac} y 71 {ext:?} quedan en MAT-001 como {} (MXN / USD)", costo(&d, "MAT-001")))
        }
    }
    assert!(mal.is_empty(), "entran sin preguntar: {mal:#?}");
}
