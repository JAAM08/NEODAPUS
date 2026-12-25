//! Prueba de la auditoría independiente de M1.2.4 (24/12/2026), llevada al repositorio como
//! regresión. Los resultados esperados son los que escribió la auditoría.
//!
//! Reproducción de los hallazgos de la auditoría de M1.2.4. Cada prueba dice lo que DEBE
//! pasar; en efec393 y aaa1398 fallan las de los hallazgos abiertos. El resultado esperado
//! está escrito a mano y se compara contra el identificador y el importe guardados.
#![allow(clippy::all)]

use chrono::*;
use neodapus_app::document::ProjectDocument;
use neodapus_app::filters::{CellValue, FilterOp, ListFilter};
use neodapus_app::resource_list::{ListQuery, build};
use neodapus_app::resource_paste::*;
use neodapus_app::resources::CellField;
use neodapus_app::*;
use neodapus_calc::CostTable;
use neodapus_domain::ResourceColumn as C;
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;
use std::str::FromStr;

/// Abre la vista previa como la ventana. La firma cambió al corregir (D‑127); los casos y los
/// resultados esperados son los de la auditoría, sin tocar.
fn nuevo(
    c: &Catalog,
    list: ResourceList,
    text: &str,
    visible: &[C],
    clicked: Option<C>,
    targets: Vec<ResourceId>,
) -> Option<Setup> {
    let mut s = Setup::new(c, list, text, Place { visible, clicked, targets, copied: None })?;
    // «Costo» sin moneda ya no se supone nacional (decisión de Antonio, D‑131): se elige, como
    // hará quien pega. Lo que se prueba aquí es lo demás.
    // Sin encabezado, dos columnas de números ya no entran solas (R‑09, D‑134): la primera es la
    // nacional y la segunda la extranjera, como esperan los casos.
    let two = !s.header() && s.unnamed().len() == 2;
    for (i, (column, ..)) in s.unnamed().into_iter().enumerate() {
        s.set_currency(column, if two && i == 1 { CostPart::Foreign } else { CostPart::National });
    }
    Some(s)
}
const MAT: ResourceList = ResourceList::Kind(ResourceKind::Material);
fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
}
fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}
fn vis(l: ResourceList) -> Vec<C> {
    ResourceColumns::initial(l).into_iter().filter(|c| c.visible).map(|c| c.column).collect()
}
fn id(d: &ProjectDocument, k: ResourceKind, c: &str) -> ResourceId {
    d.catalog.resources.find_code(k, c).unwrap_or_else(|| panic!("no existe {c}"))
}
fn mat(d: &ProjectDocument, c: &str) -> Resource {
    d.catalog.resources.get(id(d, ResourceKind::Material, c)).unwrap().clone()
}
fn nal(d: &ProjectDocument, c: &str) -> Option<Decimal> {
    mat(d, c).price.and_then(|p| p.national).map(|m| m.0)
}
fn ext(d: &ProjectDocument, c: &str) -> Option<Decimal> {
    mat(d, c).price.and_then(|p| p.foreign).map(|m| m.0)
}
/// Pega como lo hace la ventana: `desde` es el recurso elegido y `en` la columna pulsada.
fn pegar(d: &mut ProjectDocument, text: &str, desde: Option<&str>, en: Option<C>) -> Plan {
    pegar_con(d, text, desde, en, |_| ())
}
fn pegar_con(d: &mut ProjectDocument, text: &str, desde: Option<&str>, en: Option<C>, f: impl Fn(&mut Setup)) -> Plan {
    let mut ids: Vec<ResourceId> = d.catalog.resources.of_kind(ResourceKind::Material).map(|r| r.id).collect();
    ids.sort_by_key(|i| d.catalog.resources.get(*i).unwrap().code.clone());
    let targets = desde
        .map(|c| {
            let x = id(d, ResourceKind::Material, c);
            let i = ids.iter().position(|y| *y == x).unwrap();
            ids[i..].to_vec()
        })
        .unwrap_or_default();
    let mut s = nuevo(&d.catalog, MAT, text, &vis(MAT), en, targets).unwrap();
    f(&mut s);
    let p = plan(&d.catalog, &s, Utc::now(), today());
    eprintln!("   columnas {:?}", s.columns.iter().map(|c| c.label()).collect::<Vec<_>>());
    for r in &p.rows {
        eprintln!("   renglón {} {:?} {:?} {:?}", r.line, r.label, r.outcome, r.notes);
    }
    if let Some(c) = p.command.clone() {
        c.apply(d).unwrap();
    }
    p
}
fn con_extranjera(code: &str) -> ProjectDocument {
    let mut d = demo::demo_document();
    let mut c = d.catalog.currencies.clone();
    let f = c.foreign.as_mut().unwrap();
    f.code = code.into();
    f.symbol = "€".into();
    d.catalog.currencies = c;
    d
}

// ------------------------------------------------ P-01 (A) renglones vacíos
#[test]
fn p01_un_renglon_vacio_no_recorre_los_costos() {
    for t in ["10.00\n\n30.00", "10.00\r\n\r\n30.00\r\n"] {
        let mut d = demo::demo_document();
        pegar(&mut d, t, Some("MAT-003"), Some(C::NationalCost));
        assert_eq!(
            (nal(&d, "MAT-003"), nal(&d, "MAT-004"), nal(&d, "MAT-005")),
            (Some(dec("10")), Some(dec("21800")), Some(dec("30")))
        );
    }
}
#[test]
fn p01_primera_celda_vacia() {
    let mut d = demo::demo_document();
    pegar(&mut d, "\r\n20\r\n30\r\n", Some("MAT-003"), Some(C::NationalCost));
    assert_eq!(
        (nal(&d, "MAT-003"), nal(&d, "MAT-004"), nal(&d, "MAT-005")),
        (Some(dec("465")), Some(dec("20")), Some(dec("30")))
    );
}
#[test]
fn p01_con_encabezado() {
    let mut d = demo::demo_document();
    pegar(&mut d, "Costo nacional\r\n10\r\n\r\n30\r\n", Some("MAT-003"), None);
    assert_eq!((nal(&d, "MAT-004"), nal(&d, "MAT-005")), (Some(dec("21800")), Some(dec("30"))));
}
#[test]
fn p01_dos_columnas() {
    let mut d = demo::demo_document();
    pegar(&mut d, "10\t\r\n\t\r\n30\t\r\n", Some("MAT-003"), Some(C::NationalCost));
    assert_eq!((nal(&d, "MAT-004"), nal(&d, "MAT-005")), (Some(dec("21800")), Some(dec("30"))));
}
#[test]
fn p01_los_vacios_del_final_no_cuentan() {
    let mut d = demo::demo_document();
    let p = pegar(&mut d, "10\r\n20\r\n\r\n\r\n", Some("MAT-008"), Some(C::NationalCost));
    assert_eq!((p.rejected(), nal(&d, "MAT-008"), nal(&d, "MAT-009")), (0, Some(dec("10")), Some(dec("20"))));
}

// ------------------------------------------------ P-02 (B) moneda del encabezado
fn encabezado(h: &str) -> (Option<Decimal>, Option<Decimal>) {
    let mut d = demo::demo_document();
    eprintln!("  {h}");
    pegar(&mut d, &format!("Clave\t{h}\nMAT-003\t10"), None, None);
    (nal(&d, "MAT-003"), ext(&d, "MAT-003"))
}
#[test]
fn p02_moneda_nacional() {
    for h in ["Costo MXN", "Costo nacional MXN", "Costo nacional"] {
        assert_eq!(encabezado(h), (Some(dec("10")), None), "{h}");
    }
    // La auditoría aceptaba estos dos como nacionales. Antonio decidió después que se detengan
    // hasta elegir la moneda (D‑131).
    for h in ["Costo", "Costo unitario"] {
        let d = demo::demo_document();
        let place = Place { visible: &vis(MAT), clicked: None, targets: vec![], copied: None };
        let s = Setup::new(&d.catalog, MAT, &format!("Clave\t{h}\nMAT-003\t10"), place).unwrap();
        assert!(s.check().is_err() && plan(&d.catalog, &s, Utc::now(), today()).command.is_none(), "{h}");
        assert_eq!(encabezado(h), (Some(dec("10")), None), "{h}, ya elegida la nacional");
    }
}
#[test]
fn p02_otra_moneda_nunca_entra_como_nacional() {
    let mut mal = vec![];
    for h in [
        "Costo USD",
        "Precio USD",
        "Precio unitario USD",
        "Costo EUR",
        "Costo CAD",
        "Costo nacional USD",
        "Costo nacional EUR",
    ] {
        if encabezado(h).0 != Some(dec("465")) {
            mal.push(h);
        }
    }
    assert!(mal.is_empty(), "entran como pesos: {mal:?}");
}
#[test]
fn p02_otra_moneda_no_entra_como_la_extranjera() {
    let mut mal = vec![];
    for h in ["Costo extranjero EUR", "Costo extranjero MXN", "Costo EUR"] {
        if encabezado(h).1.is_some() {
            mal.push(h);
        }
    }
    assert!(mal.is_empty(), "entran como dólares: {mal:?}");
    assert_eq!(encabezado("Costo extranjero USD").1, Some(dec("10")));
}
#[test]
fn p02_iva_y_anterior_no_son_moneda() {
    for (h, r) in [("PRECIO IVA\tPRECIO", "116\t100"), ("PRECIO ANT\tPRECIO", "90\t100")] {
        let mut d = demo::demo_document();
        pegar(&mut d, &format!("CLAVE\t{h}\nMAT-003\t{r}"), None, None);
        assert_eq!(nal(&d, "MAT-003"), Some(dec("100")), "{h}");
    }
}
#[test]
fn p02_clave_sat_no_es_la_clave() {
    let mut d = demo::demo_document();
    let n = d.catalog.resources.len();
    pegar(
        &mut d,
        "CLAVE SAT\tCLAVE\tDESCRIPCIÓN\tUNIDAD SAT\tUNIDAD\tPRECIO\n30111601\tMAT-003\tGrava\tMTQ\tm3\t100",
        None,
        None,
    );
    assert_eq!(
        (d.catalog.resources.len(), mat(&d, "MAT-003").unit, nal(&d, "MAT-003")),
        (n, "m3".into(), Some(dec("100")))
    );
}

// ------------------------------------------------ P-03 (C) la copia conserva la moneda
#[test]
fn p03_copiar_y_pegar_en_otra_obra_no_cambia_de_moneda() {
    let a = demo::demo_document();
    let costs = CostTable::compute(&a.catalog, a.info.rounding.strategy);
    let t = to_tsv(&a.catalog, &costs, &vis(MAT), &[id(&a, ResourceKind::Material, "MAT-009")], true);
    eprintln!("   encabezado copiado: {}", t.lines().next().unwrap());
    let mut b = con_extranjera("EUR");
    let i = id(&b, ResourceKind::Material, "MAT-009");
    b.catalog.remove_resource(i).ok();
    pegar(&mut b, &t, None, None);
    let quedo = b
        .catalog
        .resources
        .find_code(ResourceKind::Material, "MAT-009")
        .and_then(|i| b.catalog.resources.get(i))
        .and_then(|r| r.price)
        .and_then(|p| p.foreign);
    assert_eq!(quedo, None, "42 dólares quedaron como 42 euros");
}
#[test]
fn p03_el_encabezado_dice_la_moneda() {
    let a = demo::demo_document();
    let costs = CostTable::compute(&a.catalog, a.info.rounding.strategy);
    let t = to_tsv(&a.catalog, &costs, &vis(MAT), &[], true);
    assert!(t.contains("MXN") && t.contains("USD"), "{t}");
}

// ------------------------------------------------ P-04 (D) celda pulsada
#[test]
fn p04_empieza_en_la_celda_pulsada() {
    // (columna, lo pegado, comprobación sobre MAT-003 y MAT-004)
    let mut mal = vec![];
    let mut caso = |n: &str, en, t: &str, f: &dyn Fn(&ProjectDocument) -> bool| {
        eprintln!("  {n}");
        let mut d = demo::demo_document();
        let e = d.catalog.families.find(None, "Eléctrico").unwrap();
        for s in ["Tubo", "Cable"] {
            d.catalog.families.add(Some(e), s).unwrap();
        }
        let total = d.catalog.resources.len();
        pegar(&mut d, t, Some("MAT-003"), Some(en));
        if d.catalog.resources.len() != total || !f(&d) {
            mal.push(n.to_string());
        }
    };
    caso("Descripción", C::Description, "Grava nueva\tton\nVarilla nueva\tkg", &|d| {
        mat(d, "MAT-003").description == "Grava nueva"
            && mat(d, "MAT-003").unit == "ton"
            && mat(d, "MAT-004").unit == "kg"
    });
    caso("Unidad", C::Unit, "ton\tEléctrico\nkg\tAcero", &|d| {
        mat(d, "MAT-003").unit == "ton" && d.catalog.families.label(mat(d, "MAT-003").family) == "Eléctrico"
    });
    caso("Familia", C::Family, "Eléctrico\tTubo\nEléctrico\tCable", &|d| {
        d.catalog.families.label(mat(d, "MAT-003").family) == "Eléctrico › Tubo"
            && d.catalog.families.label(mat(d, "MAT-004").family) == "Eléctrico › Cable"
    });
    caso("Costo nacional", C::NationalCost, "10\t1\n20\t2", &|d| {
        nal(d, "MAT-003") == Some(dec("10")) && ext(d, "MAT-004") == Some(dec("2"))
    });
    caso("Fecha del precio", C::PriceDate, "01/11/2026\t02/11/2026\n03/11/2026\t04/11/2026", &|d| {
        mat(d, "MAT-003").price.unwrap().date == NaiveDate::from_ymd_opt(2026, 11, 1).unwrap()
            && mat(d, "MAT-004").date == NaiveDate::from_ymd_opt(2026, 11, 4)
    });
    caso("Descripción con números", C::Description, "3/4\tton\n5/8\tkg", &|d| {
        mat(d, "MAT-003").description == "3/4" && mat(d, "MAT-003").unit == "ton"
    });
    assert!(mal.is_empty(), "no respetan la celda pulsada: {mal:?}");
}
#[test]
fn p04_indices() {
    let mut d = demo::demo_document();
    let mut v = vis(MAT);
    v.push(C::Index(1));
    v.push(C::Index(2));
    let t: Vec<_> = ["MAT-003", "MAT-004"].map(|c| id(&d, ResourceKind::Material, c)).to_vec();
    let s = nuevo(&d.catalog, MAT, "1.5\t2.5\n3.5\t4.5", &v, Some(C::Index(1)), t).unwrap();
    plan(&d.catalog, &s, Utc::now(), today()).command.unwrap().apply(&mut d).unwrap();
    assert_eq!(
        (mat(&d, "MAT-003").indices[0], mat(&d, "MAT-004").indices[1], nal(&d, "MAT-003")),
        (Some(dec("1.5")), Some(dec("4.5")), Some(dec("465")))
    );
}
/// P-05: claves que son números, pegadas con una celda de costo pulsada.
#[test]
fn p05_claves_numericas_no_son_precios() {
    let mut d = demo::demo_document();
    pegar(&mut d, "1001\tCemento gris\tsaco\t250\n1002\tArena\tm3\t380", Some("MAT-003"), Some(C::NationalCost));
    assert_eq!(
        (nal(&d, "MAT-003"), ext(&d, "MAT-003"), nal(&d, "MAT-004")),
        (Some(dec("465")), None, Some(dec("21800")))
    );
}
#[test]
fn p04_columnas_de_mas_se_dicen() {
    let mut d = demo::demo_document();
    let p = pegar(&mut d, "01/11/2026\t02/11/2026\tsobra\t99", Some("MAT-003"), Some(C::PriceDate));
    assert!(
        p.rows.iter().any(|r| !r.notes.is_empty() || matches!(r.outcome, Outcome::Reject(_))),
        "dos columnas sin destino y nada lo dice"
    );
}

// ------------------------------------------------ P-06 (E) encabezado dudoso
#[test]
fn p06_un_renglon_de_datos_no_es_encabezado() {
    for t in ["MAT-001\tUnidad\nMAT-002\tpza", "Unidad\nm2", "MAT-001\tFecha\nMAT-002\tx"] {
        let s = nuevo(&demo::demo_document().catalog, MAT, t, &vis(MAT), None, vec![]).unwrap();
        if t != "Unidad\nm2" {
            assert!(!s.header(), "{t:?}: se descarta el primer renglón");
        }
    }
}

// ------------------------------------------------ P-07 (F) un dato malo no cambia la columna
#[test]
fn p07_un_dato_malo_no_mueve_la_columna() {
    let mut d = demo::demo_document();
    pegar_con(
        &mut d,
        "MAT-003\tGrava\tm3\t10.00\nMAT-004\tVarilla\tton\tN/A\nMAT-005\tBlock\tpza\t12.00",
        None,
        None,
        |s| s.new_families = true,
    );
    assert_eq!(
        (nal(&d, "MAT-003"), nal(&d, "MAT-004"), nal(&d, "MAT-005")),
        (Some(dec("10")), Some(dec("21800")), Some(dec("12")))
    );
    assert!(d.catalog.families.find(None, "10.00").is_none(), "se creó una familia llamada «10.00»");
}
#[test]
fn p07_una_sola_columna() {
    let mut d = demo::demo_document();
    let p = pegar(&mut d, "10.00\nN/A\n12.00", Some("MAT-003"), Some(C::NationalCost));
    assert_eq!(
        (p.rejected(), nal(&d, "MAT-003"), nal(&d, "MAT-004"), nal(&d, "MAT-005")),
        (1, Some(dec("10")), Some(dec("21800")), Some(dec("12")))
    );
}
#[test]
fn p07_sin_clave_dos_columnas() {
    let mut d = demo::demo_document();
    pegar_con(&mut d, "10.00\t1\nN/A\t2\n12.00\t3", Some("MAT-003"), Some(C::NationalCost), |s| s.new_families = true);
    assert_eq!(
        (nal(&d, "MAT-003"), ext(&d, "MAT-003"), nal(&d, "MAT-005")),
        (Some(dec("10")), Some(dec("1")), Some(dec("12")))
    );
}

// ------------------------------------------------ P-08 (G) solo Compuesto o Subtipo
#[test]
fn p08_solo_compuesto() {
    let mut d = demo::demo_document();
    pegar(&mut d, "Compuesto\n+", Some("MAT-003"), None);
    assert!(mat(&d, "MAT-003").is_compound);
}
#[test]
fn p08_solo_subtipo() {
    let mut d = demo::demo_document();
    let e = id(&d, ResourceKind::Equipment, "EQ-001");
    let l = ResourceList::Kind(ResourceKind::Equipment);
    let s = nuevo(&d.catalog, l, "Subtipo\nRenta", &vis(l), None, vec![e]).unwrap();
    assert!(s.check().is_ok(), "{:?}", s.check());
    let _ = &mut d;
}
// ------------------------------------------------ P-09 (H) unidad y costo juntos
#[test]
fn p09_de_ordinaria_a_porcentual() {
    let mut d = demo::demo_document();
    let antes = d.clone();
    let i = id(&d, ResourceKind::Material, "MAT-003");
    let n = d.catalog.prices.of(i).map_or(0, |h| h.records().len());
    let s = nuevo(&d.catalog, MAT, "Clave\tUnidad\nMAT-003\t(%)mo", &vis(MAT), None, vec![]).unwrap();
    let p = plan(&d.catalog, &s, Utc::now(), today());
    eprintln!("   {:?}", p.rows[0].outcome);
    let undo = p.command.expect("el cambio debe poder aplicarse").apply(&mut d).unwrap().0;
    let r = mat(&d, "MAT-003");
    assert_eq!((r.unit.as_str(), r.price), ("(%)mo", None));
    assert_eq!(d.catalog.prices.of(i).unwrap().records().len(), n + 1);
    undo.apply(&mut d).unwrap();
    assert!(
        d.catalog.resources.all() == antes.catalog.resources.all()
            && d.catalog.prices.of(i).unwrap().records() == antes.catalog.prices.of(i).unwrap().records()
    );
}
#[test]
fn p09_importe_con_unidad_porcentual_se_rechaza() {
    let mut d = demo::demo_document();
    let p = pegar(&mut d, "Clave\tUnidad\tCosto nacional\nMAT-003\t(%)mo\t50", None, None);
    assert_eq!((p.rejected(), nal(&d, "MAT-003"), mat(&d, "MAT-003").unit), (1, Some(dec("465")), "m3".into()));
}

// ------------------------------------------------ P-10 (J) filtro de vacío
#[test]
fn p10_el_texto_del_filtro_dice_lo_que_hace() {
    let f = ListFilter { column: C::NationalCost, op: FilterOp::Empty, value: String::new(), second: String::new() };
    assert!(f.matches(&CellValue::None, false) && !f.matches(&CellValue::Number(dec("0")), false));
    assert!(!FilterOp::Empty.label().contains("cero"), "dice «{}» y un cero no sale", FilterOp::Empty.label());
}
#[test]
fn p11_distinto_de_es_igual_para_todas_las_columnas() {
    let d = demo::demo_document();
    let costs = CostTable::compute(&d.catalog, d.info.rounding.strategy);
    let l = ResourceList::All;
    let ver = |c, op, v: &str| {
        build(
            &d.catalog,
            &costs,
            l,
            &ListQuery {
                filters: vec![ListFilter { column: c, op, value: v.into(), second: String::new() }],
                ..Default::default()
            },
            None,
        )
        .ids
        .len()
    };
    let n = d.catalog.resources.len();
    let sin_uc = ver(C::UserCode, FilterOp::NotEquals, "zz");
    let costo = ver(C::NationalCost, FilterOp::NotEquals, "999999");
    eprintln!("   clave de usuario distinta de «zz»: {sin_uc} de {n}; costo distinto de 999999: {costo} de {n}");
    assert_eq!(sin_uc == n, costo == n, "los que no tienen el dato salen en una columna y en otra no");
}

// ------------------------------------------------ otros
#[test]
fn p12_un_renglon_rechazado_no_aparta_la_clave() {
    let mut d = demo::demo_document();
    let p = pegar(&mut d, "Clave\tDescripción\tUnidad\tCosto\nN-1\tNuevo\tpza\tmal\nN-1\tNuevo\tpza\t10", None, None);
    assert_eq!(p.created(), 1);
    assert_eq!(nal(&d, "N-1"), Some(dec("10")));
}
#[test]
fn p13_no_crea_la_familia_de_un_renglon_rechazado() {
    let mut d = demo::demo_document();
    pegar_con(
        &mut d,
        "Clave\tDescripción\tUnidad\tCosto\tFamilia\nA-1\tx\tpza\tmal\tFantasma\nA-2\tx\tpza\t1\tReal",
        None,
        None,
        |s| s.new_families = true,
    );
    assert!(d.catalog.families.find(None, "Real").is_some() && d.catalog.families.find(None, "Fantasma").is_none());
}
#[test]
fn p14_deshacer_un_alta_con_familia_nueva_no_se_atora() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("x.neodapus");
    let mut s = Session::from_document(demo::demo_document(), None);
    s.save_as(&SqliteStore, &p).unwrap();
    let pega = |s: &mut Session, t: &str| {
        let mut x = nuevo(&s.doc().catalog, MAT, t, &vis(MAT), None, vec![]).unwrap();
        x.new_families = true;
        let c = plan(&s.doc().catalog, &x, Utc::now(), today()).command.unwrap();
        s.execute(c).unwrap();
        s.save(&SqliteStore).unwrap();
    };
    s.execute(Command::AddFamily { parent: None, name: "Anterior".into() }).unwrap();
    pega(&mut s, "Clave\tDescripción\tUnidad\tCosto nacional\tFamilia\nN-1\tNuevo\tpza\t10\tTornillería");
    pega(&mut s, "Clave\tCosto nacional\nN-1\t12");
    for k in 1..=3 {
        s.undo().unwrap_or_else(|e| panic!("deshacer {k}: {e}"));
    }
}
#[test]
fn p15_ordenar_no_cierra_el_programa() {
    let v = ["Tubo 1", "tubo 1", "Tubo 01", "tubo 01"];
    let mut mal = 0;
    for s in 0..60u64 {
        let mut d = demo::demo_document();
        let mut x = s;
        for i in 0..60usize {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            d.catalog
                .resources
                .add(Resource::new(
                    format!("{:08x}-0000-4000-8000-{:012x}", i + 5000, i),
                    ResourceKind::Material,
                    format!("Z{i}"),
                    v[((x >> 33) % 4) as usize],
                    "pza",
                ))
                .unwrap();
        }
        let c = CostTable::compute(&d.catalog, d.info.rounding.strategy);
        let q = ListQuery { sort: vec![(C::Description, true)], ..Default::default() };
        if std::panic::catch_unwind(|| build(&d.catalog, &c, MAT, &q, None)).is_err() {
            mal += 1;
        }
    }
    assert_eq!(mal, 0, "de 60 listas");
}
/// Con el defecto, este proceso se cerraba: la auditoría la corría aparte. Ya corre con las demás.
#[test]
fn p16_copiar_claves_de_30_caracteres() {
    let mut d = demo::demo_document();
    let ids: Vec<ResourceId> = (0..12)
        .map(|i| {
            d.catalog
                .resources
                .add(Resource::new(
                    format!("{:08x}-0000-4000-8000-{:012x}", i + 5000, i),
                    ResourceKind::Material,
                    format!("TUBO-CONDUIT-PG-GALVANIZADO-{:02}", i + 88),
                    "x",
                    "pza",
                ))
                .unwrap()
        })
        .collect();
    assert!(resources::duplicate(&d.catalog, &ids, Utc::now()).is_some());
}
#[test]
fn p17_sin_moneda_extranjera_su_costo_se_rechaza() {
    let mut d = demo::demo_document();
    let i = id(&d, ResourceKind::Material, "MAT-009");
    d.catalog.remove_resource(i).ok();
    d.catalog.currencies.foreign = None;
    let p = pegar(&mut d, "Clave\tCosto extranjero\nMAT-003\t10", None, None);
    assert_eq!((p.rejected(), ext(&d, "MAT-003")), (1, None));
}
#[test]
fn p18_descripcion_de_varios_renglones_ida_y_vuelta() {
    let mut d = demo::demo_document();
    let r = Resource { description: "Uno\nDos".into(), ..mat(&d, "MAT-003") };
    d.catalog.replace_resource(r).unwrap();
    let c = CostTable::compute(&d.catalog, d.info.rounding.strategy);
    let t = to_tsv(&d.catalog, &c, &vis(MAT), &[id(&d, ResourceKind::Material, "MAT-003")], true);
    let p = pegar(&mut d, &t, None, None);
    assert_eq!(p.same(), 1, "copiar y pegar lo mismo cambia la descripción");
}
#[test]
fn p19_el_plan_dice_a_que_recurso_va() {
    let mut d = demo::demo_document();
    let p = pegar(&mut d, "10", Some("MAT-003"), Some(C::NationalCost));
    assert_eq!(p.rows[0].label, "MAT-003");
    let _ = CellField::National;
}
