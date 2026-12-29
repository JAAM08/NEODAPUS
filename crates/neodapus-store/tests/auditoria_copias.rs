//! Prueba de la auditoría independiente de M1.2.4 (24/12/2026), llevada al repositorio como
//! regresión. Los resultados esperados son los que escribió la auditoría.
//!
//! Copiar y pegar en la misma vista, con columnas ocultas y en cualquier orden, y otros
//! casos que no están en `hallazgos.rs`. Resultado esperado escrito aparte.
#![allow(clippy::all)]

use chrono::*;
use neodapus_app::resource_paste::*;
use neodapus_app::resources::CellField;
use neodapus_app::*;
use neodapus_calc::CostTable;
use neodapus_domain::ResourceColumn as C;
use neodapus_domain::*;

const MAT: ResourceList = ResourceList::Kind(ResourceKind::Material);
fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
}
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
    for (column, ..) in s.unnamed() {
        s.set_currency(column, CostPart::National);
    }
    Some(s)
}
struct R(u64);
impl R {
    fn n(&mut self, m: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % m as u64) as usize
    }
}

/// La copia de una vista, pegada en la misma vista, no cambia ningún dato: cada columna
/// vuelve a la suya. Con y sin encabezados.
#[test]
fn copia_en_la_misma_vista() {
    for header in [true, false] {
        let (mut bien, mut distinto, mut cambia, mut ej) = (0, 0, 0, vec![]);
        for seed in 1..=600u64 {
            let mut g = R(seed * 7919);
            let d = demo::demo_document();
            let costs = CostTable::compute(&d.catalog, d.info.rounding.strategy);
            let mut cols: Vec<C> =
                C::ALL.into_iter().filter(|c| c.applies_to(MAT) && (*c == C::Code || g.n(3) > 0)).collect();
            for i in (1..cols.len()).rev() {
                let j = g.n(i + 1);
                cols.swap(i, j);
            }
            let mut ids: Vec<_> = d.catalog.resources.of_kind(ResourceKind::Material).map(|r| r.id).collect();
            let a = g.n(ids.len());
            ids = ids[a..].to_vec();
            ids.truncate(1 + g.n(4));
            let t = to_tsv(&d.catalog, &costs, &cols, &ids, header);
            let clic = cols[g.n(cols.len())];
            let to = Place { visible: &cols, clicked: Some(clic), targets: ids.clone(), copied: None };
            let mut s = Setup::new(&d.catalog, MAT, &t, to).unwrap();
            // Sin encabezados se pregunta qué costo es cada columna de números (D‑132). Se
            // contesta la verdad, como quien acaba de copiarla de esta misma vista.
            if !s.unnamed().is_empty() {
                assert!(plan(&d.catalog, &s, Utc::now(), today()).command.is_none(), "{cols:?} desde {clic:?}");
            }
            for (i, ..) in s.unnamed() {
                s.columns[i] = CellField::from_column(cols[i]).map_or(Target::Ignore, Target::Cell);
            }
            let p = plan(&d.catalog, &s, Utc::now(), today());
            // Con datos: la columna pegada debe ser la misma o no usarse.
            let mal: Vec<String> = cols
                .iter()
                .enumerate()
                .filter_map(|(i, c)| {
                    let debe = match c {
                        C::Compound => Target::Compound,
                        c => CellField::from_column(*c).map_or(Target::Ignore, Target::Cell),
                    };
                    let hay = s.body().iter().any(|(_, r)| r.get(i).is_some_and(|x| !x.is_empty()));
                    (hay && s.columns[i] != debe && s.columns[i] != Target::Ignore)
                        .then(|| format!("{}→{}", c.label(), s.columns[i].label()))
                })
                .collect();
            if !mal.is_empty() {
                distinto += 1;
                if ej.len() < 8 {
                    ej.push((seed, mal));
                }
            } else {
                bien += 1;
            }
            if p.command.is_some() {
                cambia += 1;
            }
        }
        println!(
            "encabezado={header}: columnas en su sitio {bien}, alguna en otra {distinto}, planes con cambios {cambia}"
        );
        for e in ej {
            println!("   {e:?}");
        }
        assert!(cambia == 0 || !header, "con encabezados");
        assert_eq!(cambia, 0, "P-21: vistas de 600 donde pegar la propia copia sin encabezados cambia datos");
    }
}
/// En «Todos» la naturaleza va siempre; la misma clave en dos naturalezas no se confunde.
#[test]
fn todos_misma_clave_en_dos_naturalezas() {
    let mut d = demo::demo_document();
    let vis: Vec<C> =
        ResourceColumns::initial(ResourceList::All).into_iter().filter(|c| c.visible).map(|c| c.column).collect();
    let s = nuevo(
        &d.catalog,
        ResourceList::All,
        "Naturaleza\tClave\tDescripción\tUnidad\tCosto\nMaterial\tX-1\tUno\tpza\t10\nHerramienta\tX-1\tDos\tpza\t20",
        &vis,
        None,
        vec![],
    )
    .unwrap();
    let p = plan(&d.catalog, &s, Utc::now(), today());
    assert_eq!((p.created(), p.rejected()), (2, 0), "{:?}", p.rows);
    p.command.unwrap().apply(&mut d).unwrap();
    let s = nuevo(&d.catalog, ResourceList::All, "Naturaleza\tClave\tCosto\nHerramienta\tX-1\t99", &vis, None, vec![])
        .unwrap();
    plan(&d.catalog, &s, Utc::now(), today()).command.unwrap().apply(&mut d).unwrap();
    let v = |k| {
        d.catalog
            .resources
            .get(d.catalog.resources.find_code(k, "X-1").unwrap())
            .unwrap()
            .price
            .clone()
            .unwrap()
            .national
            .unwrap()
            .to_string()
    };
    assert_eq!((v(ResourceKind::Material).as_str(), v(ResourceKind::Tool).as_str()), ("$10.00", "$99.00"));
}
/// Más renglones que recursos, y celdas con tabulador, comillas y saltos de línea adentro.
#[test]
fn celdas_con_saltos_y_comillas() {
    let mut d = demo::demo_document();
    let vis: Vec<C> = ResourceColumns::initial(MAT).into_iter().filter(|c| c.visible).map(|c| c.column).collect();
    let t = "Clave\tDescripción\tUnidad\tCosto\r\nQ-1\t\"Tubo de 1/2\"\" cédula 40\r\nsegunda línea\"\tpza\t11\r\nQ-2\tTubo de 3/4\" sin comillas\tpza\t22\r\n\r\nQ-3\t\"con\ttabulador\"\tpza\t33\r\n";
    let s = nuevo(&d.catalog, MAT, t, &vis, None, vec![]).unwrap();
    let p = plan(&d.catalog, &s, Utc::now(), today());
    let p2 = p.rows.clone();
    for r in &p.rows {
        println!("{:?} {:?} {:?}", r.line, r.outcome, r.notes);
    }
    p.command.unwrap().apply(&mut d).unwrap();
    let r = |c: &str| {
        let r = d.catalog.resources.get(d.catalog.resources.find_code(ResourceKind::Material, c).unwrap()).unwrap();
        (r.description.clone(), r.price.clone().unwrap().national.unwrap().to_string())
    };
    println!("{:?} {:?} {:?}", r("Q-1"), r("Q-2"), "Q-3 rechazado");
    assert!(r("Q-1").0.starts_with("Tubo de 1/2\" cédula 40"));
    assert_eq!(r("Q-1").1, "$11.00");
    assert_eq!(r("Q-2"), ("Tubo de 3/4\" sin comillas".into(), "$22.00".into()));
    // El renglón vacío ahora guarda su lugar (P‑01): Q-3 se busca por su clave.
    let q3 = p2.iter().find(|r| r.label == "Q-3").unwrap();
    assert!(matches!(&q3.outcome, Outcome::Reject(_)), "un tabulador adentro se rechaza y se dice");
}

/// Cambios de columnas que haría cualquiera: ocultar una o mover una de las de fábrica.
/// Se copia sin encabezados (Ctrl+C) y se pega en la misma vista.
#[test]
fn copia_sin_encabezados_con_una_columna_movida() {
    let ini: Vec<C> = ResourceColumns::initial(MAT).into_iter().filter(|c| c.visible).map(|c| c.column).collect();
    let mut casos: Vec<(String, Vec<C>)> = vec![("de fábrica".into(), ini.clone())];
    for (i, c) in ini.iter().enumerate() {
        if *c != C::Code {
            let mut v = ini.clone();
            v.remove(i);
            casos.push((format!("sin {}", c.label()), v));
        }
        for j in 0..ini.len() {
            if i != j {
                let mut v = ini.clone();
                let x = v.remove(i);
                v.insert(j, x);
                casos.push((format!("{} en el lugar {}", c.label(), j + 1), v));
            }
        }
    }
    let (n, mut mal) = (casos.len(), vec![]);
    for (nombre, cols) in casos {
        let mut d = demo::demo_document();
        let costs = CostTable::compute(&d.catalog, d.info.rounding.strategy);
        let mut ids: Vec<_> = d.catalog.resources.of_kind(ResourceKind::Material).map(|r| r.id).collect();
        ids.sort_by_key(|i| d.catalog.resources.get(*i).unwrap().code.clone());
        let t = to_tsv(&d.catalog, &costs, &cols, &ids, false);
        let mut s = nuevo(&d.catalog, MAT, &t, &cols, Some(C::Code), ids.clone()).unwrap();
        // Sin encabezados se pregunta qué costo es cada número (D‑134); se contesta con la verdad.
        for (k, ..) in s.unnamed() {
            if cols[k] == C::ForeignCost {
                s.set_currency(k, CostPart::Foreign);
            }
        }
        let p = plan(&d.catalog, &s, Utc::now(), today());
        let antes: Vec<_> = ids
            .iter()
            .map(|i| {
                let r = d.catalog.resources.get(*i).unwrap();
                (r.code.clone(), r.price.clone(), r.unit.clone(), r.description.clone(), r.indices)
            })
            .collect();
        let (cr, up, rj) = (p.created(), p.updated(), p.rejected());
        if let Some(c) = p.command {
            c.apply(&mut d).unwrap();
        }
        let despues: Vec<_> = ids
            .iter()
            .map(|i| {
                let r = d.catalog.resources.get(*i).unwrap();
                (r.code.clone(), r.price.clone(), r.unit.clone(), r.description.clone(), r.indices)
            })
            .collect();
        if antes != despues || cr > 0 {
            mal.push(format!(
                "{nombre}: {cr} altas, {up} cambios, {rj} rechazos; {:?}",
                s.columns.iter().map(|c| c.label()).collect::<Vec<_>>()
            ));
        }
    }
    for m in &mal {
        println!("{m}");
    }
    assert!(mal.is_empty(), "{} de {n} vistas cambian datos al pegar su propia copia", mal.len());
}
fn vis0() -> Vec<C> {
    ResourceColumns::initial(MAT).into_iter().filter(|c| c.visible).map(|c| c.column).collect()
}
fn pega(d: &mut document::ProjectDocument, t: &str) -> Plan {
    let s = nuevo(&d.catalog, MAT, t, &vis0(), None, vec![]).unwrap();
    let p = plan(&d.catalog, &s, Utc::now(), today());
    for r in &p.rows {
        println!("   {} {:?} {:?}", r.line, r.outcome, r.notes);
    }
    if let Some(c) = p.command.clone() {
        c.apply(d).unwrap();
    }
    p
}
fn rec(d: &document::ProjectDocument, c: &str) -> Resource {
    d.catalog.resources.get(d.catalog.resources.find_code(ResourceKind::Material, c).unwrap()).unwrap().clone()
}
/// De porcentual a ordinaria: pide costo; con costo se acepta (H-12).
#[test]
fn de_porcentual_a_ordinaria() {
    let mut d = demo::demo_document();
    let p = pega(&mut d, "Clave\tDescripción\tUnidad\nP-1\tMermas\t(%)m");
    println!("alta porcentual: {:?}", p.rows[0].outcome);
    let p = pega(&mut d, "Clave\tUnidad\nP-1\tpza");
    assert_eq!(p.rejected(), 1, "sin costo debe rechazarse");
    assert_eq!(rec(&d, "P-1").unit, "(%)m");
    let p = pega(&mut d, "Clave\tUnidad\tCosto\nP-1\tpza\t0");
    assert_eq!(p.rejected(), 0);
    assert_eq!(
        (rec(&d, "P-1").unit.as_str(), rec(&d, "P-1").price.unwrap().national.unwrap().to_string().as_str()),
        ("pza", "$0.00")
    );
}
/// Un inactivo y un homologado no se cambian en silencio.
#[test]
fn inactivos_y_homologados() {
    let mut d = demo::demo_document();
    let mut r = rec(&d, "MAT-003");
    r.status = ResourceStatus::Inactive;
    d.catalog.replace_resource(r).unwrap();
    let a = rec(&d, "MAT-003");
    pega(&mut d, "Clave\tCosto\nMAT-003\t10");
    let b = rec(&d, "MAT-003");
    // El inactivo recibe el precio y así se queda.
    assert_eq!((a.price.unwrap().national, a.status), (Some(Money(465.into())), ResourceStatus::Inactive));
    assert_eq!((b.price.unwrap().national, b.status), (Some(Money(10.into())), ResourceStatus::Inactive));
    let id = rec(&d, "MAT-001").id;
    let mut r = rec(&d, "MAT-002");
    r.status = ResourceStatus::Merged;
    r.merged_into = Some(id);
    d.catalog.replace_resource(r).unwrap();
    // El homologado se rechaza, dice cuál es el vigente y no cambia nada.
    let before = d.clone();
    let p = pega(&mut d, "Clave\tCosto\nMAT-002\t10");
    assert_eq!((p.updated(), p.rejected(), d == before), (0, 1, true));
    let said = format!("{:?}", p.rows[0].outcome);
    assert!(said.contains("está homologado; el vigente es «MAT-001"), "{said}");
}
/// Compuesto y Subtipo junto con otros datos, en altas y en existentes.
#[test]
fn compuesto_y_subtipo_con_otros() {
    let mut d = demo::demo_document();
    let p = pega(
        &mut d,
        "Clave\tDescripción\tUnidad\tCosto\tCompuesto\tSubtipo\nS-1\tx\tpza\t5\t+\tDe consumo\nS-2\tx\tpza\t\t+\tDe instalación permanente\nS-3\tx\tpza\t1\t\tRenta\nS-4\tx\tpza\t\t\t",
    );
    assert_eq!((p.created(), p.rejected()), (2, 2));
    assert_eq!((rec(&d, "S-1").is_compound, rec(&d, "S-1").subkind), (true, Some(ResourceSubkind::MaterialConsumable)));
    let p = pega(&mut d, "Clave\tCompuesto\tDescripción\nMAT-003\t+\tGrava lavada");
    assert_eq!(p.updated(), 1);
    assert!(rec(&d, "MAT-003").is_compound);
}
/// «Distinto de» y «no contiene» con los que no tienen el dato, columna por columna.
#[test]
fn negaciones_y_vacios() {
    use neodapus_app::filters::*;
    use neodapus_app::resource_list::*;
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
    let count = |f: &dyn Fn(&Resource) -> bool| d.catalog.resources.all().iter().filter(|r| f(r)).count();
    let no_price = count(&|r| r.price.is_none());
    let no_foreign = count(&|r| r.price.as_ref().is_none_or(|p| p.foreign.is_none()));
    // Lo que no es texto solo ofrece «no contiene» sobre lo vacío: ahí quedan los que no tienen el dato.
    for (c, v, empty, without) in [
        (C::UserCode, "zz", n, n),
        (C::Family, "zz", 0, n),
        (C::Subfamily, "zz", n, n),
        (C::NationalCost, "999999", no_price, no_price),
        (C::ForeignCost, "999999", no_foreign, no_foreign),
        (C::BaseCost, "999999", no_price, no_price),
        (C::PriceDate, "01/01/2001", no_price, no_price),
        (C::Date, "01/01/2001", 0, 0),
        (C::Index(1), "999", n, n),
    ] {
        let seen = (ver(c, FilterOp::Empty, ""), ver(c, FilterOp::NotEquals, v), ver(c, FilterOp::NotContains, "zz"));
        // «Distinto de» muestra también los que no tienen el dato (P‑11).
        assert_eq!(seen, (empty, n, without), "{}", c.label());
    }
}
