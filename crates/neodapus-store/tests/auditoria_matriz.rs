//! Prueba de la auditoría independiente de M1.2.4 (24/12/2026), llevada al repositorio como
//! regresión. Los resultados esperados son los que escribió la auditoría.
//!
//! Matriz de pegado contra una hoja calculada aparte: para cada renglón se decide a mano qué
//! recurso recibe qué dato, sin usar las funciones del pegado, y se compara lo guardado.
#![allow(clippy::all)]

use chrono::*;
use neodapus_app::document::ProjectDocument;
use neodapus_app::resource_paste::*;
use neodapus_app::*;
use neodapus_domain::ResourceColumn as C;
use neodapus_domain::*;
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;
use std::collections::BTreeMap;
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
    Setup::new(c, list, text, Place { visible, clicked, targets, copied: None })
}
struct R(u64);
impl R {
    fn n(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n.max(1)
    }
}
#[derive(Clone, Debug, PartialEq)]
struct F {
    desc: String,
    uni: String,
    uc: String,
    fam: String,
    nal: Option<Decimal>,
    ext: Option<Decimal>,
    fp: Option<NaiveDate>,
    f: Option<NaiveDate>,
    i1: Option<Decimal>,
    i4: Option<Decimal>,
}
fn foto(d: &ProjectDocument) -> BTreeMap<String, F> {
    d.catalog
        .resources
        .of_kind(ResourceKind::Material)
        .map(|r| {
            (
                r.code.clone(),
                F {
                    desc: r.description.clone(),
                    uni: r.unit.clone(),
                    uc: r.user_code.clone(),
                    fam: d.catalog.families.label(r.family),
                    nal: r.price.and_then(|p| p.national).map(|m| m.0),
                    ext: r.price.and_then(|p| p.foreign).map(|m| m.0),
                    fp: r.price.map(|p| p.date),
                    f: r.date,
                    i1: r.indices[0],
                    i4: r.indices[3],
                },
            )
        })
        .collect()
}
fn hist(d: &ProjectDocument) -> BTreeMap<String, usize> {
    d.catalog
        .resources
        .of_kind(ResourceKind::Material)
        .map(|r| (r.code.clone(), d.catalog.prices.of(r.id).map_or(0, |h| h.records().len())))
        .collect()
}
const COLS: [(&str, C); 11] = [
    ("Descripción", C::Description),
    ("Unidad", C::Unit),
    ("Clave de usuario", C::UserCode),
    ("Familia", C::Family),
    ("Subfamilia", C::Subfamily),
    ("Costo nacional", C::NationalCost),
    ("Costo extranjero", C::ForeignCost),
    ("Fecha del precio", C::PriceDate),
    ("Fecha", C::Date),
    ("Índice 1", C::Index(1)),
    ("Índice 4", C::Index(4)),
];
/// Los registros del historial, sin el contador interno de identificadores.
fn reg(d: &ProjectDocument) -> String {
    d.catalog
        .resources
        .all()
        .iter()
        .map(|r| format!("{:?}\n", d.catalog.prices.of(r.id).map(|h| h.records().to_vec())))
        .collect()
}
#[test]
fn matriz() {
    let l = ResourceList::Kind(ResourceKind::Material);
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (mut casos, mut reng, mut altas, mut camb, mut iguales, mut rech, mut abiertos) = (0, 0, 0, 0, 0, 0, 0);
    for semilla in 0..4000u64 {
        let mut r = R(semilla * 2654435761 + 11);
        let mut d = demo::demo_document();
        let e = d.catalog.families.find(None, "Eléctrico").unwrap();
        for s in ["Tubo", "Cable"] {
            d.catalog.families.add(Some(e), s).unwrap();
        }
        let conclave = r.n(3) > 0;
        let mut cols: Vec<(&str, C)> = COLS.iter().copied().filter(|_| r.n(2) == 0).collect();
        if cols.is_empty() {
            cols.push(COLS[5]);
        }
        for i in (1..cols.len()).rev() {
            let j = r.n(i + 1);
            cols.swap(i, j);
        }
        if conclave {
            let at = r.n(cols.len() + 1);
            cols.insert(at, ("Clave", C::Code));
        }
        let mut cods: Vec<String> = foto(&d).keys().cloned().collect();
        let desde = r.n(cods.len());
        let destino: Vec<String> = cods[desde..].to_vec();
        for i in (1..cods.len()).rev() {
            let j = r.n(i + 1);
            cods.swap(i, j);
        }
        let mut esperado = foto(&d);
        let mut hesp = hist(&d);
        let antes = d.clone();
        let n = 1 + r.n(6);
        let nl = ["\n", "\r\n"][r.n(2)];
        let mut t = cols.iter().map(|c| c.0).collect::<Vec<_>>().join("\t") + nl;
        let (mut ea, mut ec, mut ei, mut er) = (0, 0, 0, 0);
        for k in 0..n {
            let nuevo = conclave && r.n(3) == 0;
            let cod = if nuevo {
                format!("NV-{k}")
            } else if conclave {
                cods[k % cods.len()].clone()
            } else {
                destino.get(k).cloned().unwrap_or_default()
            };
            let previo = esperado.get(&cod).cloned();
            let mut f = previo.clone().unwrap_or(F {
                desc: "".into(),
                uni: "".into(),
                uc: "".into(),
                fam: "".into(),
                nal: None,
                ext: None,
                fp: None,
                f: Some(hoy),
                i1: None,
                i4: None,
            });
            let mut malo = cod.is_empty();
            let mut celdas = vec![];
            let (mut famt, mut subt) = (None, None);
            let mut fpd = None;
            for (_, c) in &cols {
                let vacia = r.n(4) == 0;
                let num = |r: &mut R| {
                    let v = Decimal::new(1 + r.n(9_999_999) as i64, (r.n(5)) as u32);
                    let s = v.to_string();
                    let s = match r.n(4) {
                        0 => format!("${s}"),
                        1 => format!(" {s} "),
                        _ => s,
                    };
                    (v, s)
                };
                let txt = if *c == C::Code {
                    cod.clone()
                } else if vacia {
                    String::new()
                } else {
                    match c {
                        C::Description => {
                            let s = format!("Cosa \"{}\" 3/4\"", r.n(99));
                            f.desc = s.clone();
                            s
                        }
                        C::Unit => {
                            let s = ["pza", "m", "kg", "m2"][r.n(4)];
                            f.uni = s.into();
                            s.into()
                        }
                        C::UserCode => {
                            let s = format!("u{}", r.n(9));
                            f.uc = s.clone();
                            s
                        }
                        C::Family => {
                            let s = ["Eléctrico", "ACERO", "Agregados", "No hay"][r.n(4)];
                            famt = Some(s);
                            s.into()
                        }
                        C::Subfamily => {
                            let s = ["tubo", "Cable", "Nada"][r.n(3)];
                            subt = Some(s);
                            s.into()
                        }
                        C::NationalCost | C::ForeignCost => {
                            if r.n(9) == 0 {
                                malo = true;
                                ["N/A", "12,5", "US$4", "-3", "1.2.3"][r.n(5)].into()
                            } else {
                                let (v, s) = num(&mut r);
                                if *c == C::NationalCost {
                                    f.nal = Some(v)
                                } else {
                                    f.ext = Some(v)
                                }
                                s
                            }
                        }
                        C::Index(i) => {
                            let (v, s) = num(&mut r);
                            if s.contains('$') {
                                malo = true;
                            }
                            if *i == 1 {
                                f.i1 = Some(v)
                            } else {
                                f.i4 = Some(v)
                            }
                            s
                        }
                        C::PriceDate | C::Date => {
                            if r.n(9) == 0 {
                                malo = true;
                                "31/02/2026".into()
                            } else {
                                let x = NaiveDate::from_ymd_opt(2025, 1 + r.n(12) as u32, 1 + r.n(28) as u32).unwrap();
                                if *c == C::Date {
                                    f.f = Some(x)
                                } else {
                                    fpd = Some(x)
                                }
                                if r.n(2) == 0 {
                                    x.format("%d/%m/%Y").to_string()
                                } else {
                                    x.format("%Y-%m-%d").to_string()
                                }
                            }
                        }
                        _ => unreachable!(),
                    }
                };
                celdas.push(txt);
            }
            t += &celdas.join("\t");
            t += nl;
            reng += 1;
            // familia: la que existe manda; si no existe, conserva la que tenía
            let hay = |x: &str| {
                ["Eléctrico", "Acero", "Agregados"].into_iter().find(|y| y.to_lowercase() == x.to_lowercase())
            };
            let sub = |x: &str| ["Tubo", "Cable"].into_iter().find(|y| y.to_lowercase() == x.to_lowercase());
            let vieja = previo.as_ref().map_or(String::new(), |p| p.fam.clone());
            let mut partes: (String, String) =
                vieja.split_once(" › ").map_or((vieja.clone(), String::new()), |(a, b)| (a.into(), b.into()));
            let mut falla = false;
            if let Some(x) = famt {
                match hay(x) {
                    Some(y) => {
                        if y != partes.0 {
                            partes = (y.into(), String::new());
                        }
                    }
                    None => falla = true,
                }
            }
            if let Some(x) = subt {
                if partes.0 == "Eléctrico" || partes.0.is_empty() {
                    match sub(x) {
                        Some(y) => partes = ("Eléctrico".into(), y.into()),
                        None => falla = true,
                    }
                } else {
                    falla = true;
                }
            }
            f.fam = if falla {
                vieja
            } else if partes.1.is_empty() {
                partes.0
            } else {
                format!("{} › {}", partes.0, partes.1)
            };
            let camb_costo = previo.as_ref().map_or((None, None), |p| (p.nal, p.ext)) != (f.nal, f.ext);
            let hay_costo = f.nal.is_some() || f.ext.is_some();
            f.fp = if !hay_costo {
                None
            } else if let Some(x) = fpd {
                Some(x)
            } else if camb_costo || previo.is_none() {
                Some(hoy)
            } else {
                f.fp
            };
            // la fecha escrita igual a la que ya tenía, con costo nuevo: pasa a hoy (RN-17)
            if let (Some(x), Some(p)) = (fpd, previo.as_ref()) {
                if p.fp == Some(x) && camb_costo {
                    f.fp = Some(hoy);
                }
            }
            if previo.is_none() && (f.desc.is_empty() || f.uni.is_empty() || !hay_costo) {
                malo = true;
            }
            if malo {
                er += 1;
                continue;
            }
            match previo {
                None => {
                    ea += 1;
                    hesp.insert(cod.clone(), 1);
                    esperado.insert(cod, f);
                }
                Some(p) if p == f => ei += 1,
                Some(p) => {
                    ec += 1;
                    if (p.nal, p.ext, p.fp) != (f.nal, f.ext, f.fp) {
                        *hesp.get_mut(&cod).unwrap() += 1;
                    }
                    esperado.insert(cod, f);
                }
            }
        }
        if t.lines().skip(1).any(|l| l.split('\t').all(|c| c.trim().is_empty())) {
            continue;
        } // renglones vacíos: P-01, aparte
        let targets = if conclave {
            vec![]
        } else {
            destino.iter().map(|c| d.catalog.resources.find_code(ResourceKind::Material, c).unwrap()).collect()
        };
        let s = nuevo(&d.catalog, l, &t, &[C::Code, C::Description], None, targets).unwrap();
        if s.check().is_err() {
            continue;
        }
        casos += 1;
        let p = plan(&d.catalog, &s, Utc::now(), hoy);
        let ctx = format!("semilla {semilla}\n{t}\n{:?}", p.rows);
        assert_eq!((p.created(), p.updated(), p.same(), p.rejected()), (ea, ec, ei, er), "cuenta {ctx}");
        altas += ea;
        camb += ec;
        iguales += ei;
        rech += er;
        let mut des = None;
        if let Some(c) = p.command {
            des = Some(c.apply(&mut d).unwrap().0);
        }
        let ya = foto(&d);
        for (k, v) in &esperado {
            assert_eq!(ya.get(k), Some(v), "{k} {ctx}");
        }
        assert_eq!(ya.len(), esperado.len(), "{ctx}");
        assert_eq!(hist(&d), hesp, "historial {ctx}");
        if semilla % 20 == 0 {
            let q = dir.path().join("m.neodapus");
            let _ = std::fs::remove_file(&q);
            SqliteStore.save(&q, &d).unwrap();
            assert!(SqliteStore.load(&q).unwrap() == d);
            abiertos += 1;
        }
        if let Some(u) = des {
            let post = d.clone();
            let re = u.apply(&mut d).unwrap().0;
            assert!(
                d.catalog.resources.all() == antes.catalog.resources.all() && reg(&d) == reg(&antes),
                "deshacer {ctx}"
            );
            re.apply(&mut d).unwrap();
            assert!(
                d.catalog.resources.all() == post.catalog.resources.all() && reg(&d) == reg(&post),
                "rehacer {ctx}"
            );
        }
    }
    println!(
        "pegados {casos}, renglones {reng}: altas {altas}, cambios {camb}, iguales {iguales}, rechazos {rech}; guardados y abiertos {abiertos}"
    );
}
