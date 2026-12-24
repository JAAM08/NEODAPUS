//! Prueba de la verificación independiente de 6356476 (24/12/2026), llevada al repositorio como
//! regresión. Los casos y los resultados esperados son los que escribió la auditoría.
//!
//! Verificación propia: tablas al azar como las que salen de una hoja de cálculo. Cada
//! importe lleva escrito aparte de qué recurso es, qué es (precio, cantidad, importe) y en
//! qué moneda está. Después de pegar, ningún importe puede estar en otro recurso, en otro
//! dato ni en otra moneda. Que el pegado se detenga o rechace es válido. Un texto sin encabezado
//! que cae en otro texto por el orden de la vista no se cuenta: es la regla del manual (pág. 60).
#![allow(clippy::all)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
use std::collections::BTreeMap;
struct R(u64);
impl R {
    fn n(&mut self, m: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % m as u64) as usize
    }
    fn de<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        let i = self.n(v.len());
        &v[i]
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    Clave,
    Desc,
    Unidad,
    Fam,
    Mxn,
    Usd,
    Eur,
    Cant,
    Otro,
    Moneda,
    Sat,
}
fn corre(
    titulo: bool,
    encab: bool,
    clave: bool,
    extras: bool,
    semillas: std::ops::RangeInclusive<u64>,
) -> (BTreeMap<&'static str, usize>, Vec<String>) {
    let mut c: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut ej = vec![];
    for sem in semillas {
        let mut g = R(sem.wrapping_mul(0x9E3779B97F4A7C15));
        let mut d = demo::demo_document();
        let todos = mats(&d);
        let cod = |i: ResourceId, d: &ProjectDocument| d.catalog.resources.get(i).unwrap().code.clone();
        let ini = g.n(5);
        let filas: Vec<ResourceId> = todos[ini..(ini + 2 + g.n(3)).min(todos.len())].to_vec();
        // columnas de la tabla
        let mut k = if clave { vec![K::Clave] } else { vec![] };
        if clave {
            for x in [K::Desc, K::Unidad, K::Fam] {
                if g.n(2) == 0 {
                    k.push(x)
                }
            }
        }
        if extras && g.n(2) == 0 {
            k.push(*g.de(&[K::Cant, K::Otro, K::Sat]))
        }
        k.push(*g.de(&[K::Mxn, K::Usd, K::Eur]));
        if g.n(3) == 0 {
            k.push(*g.de(&[K::Mxn, K::Usd, K::Eur]))
        }
        if k.iter().filter(|x| **x == K::Mxn).count() > 1 || k.iter().filter(|x| **x == K::Usd).count() > 1 {
            continue;
        }
        if extras && g.n(3) == 0 {
            k.push(*g.de(&[K::Cant, K::Otro, K::Moneda]))
        }
        if clave && g.n(4) == 0 {
            let n = k.len();
            let a = g.n(n);
            let b = g.n(n);
            k.swap(a, b)
        }
        let nom = |x: K, g: &mut R| -> String {
            let v: &[&str] = match x {
                K::Clave => &["Clave", "CLAVE", "Código", "Codigo"],
                K::Desc => &["Descripción", "DESCRIPCION", "Concepto", "Nombre"],
                K::Unidad => &["Unidad", "U.M.", "UNIDAD"],
                K::Fam => &["Familia"],
                K::Mxn => {
                    &["Costo MXN", "Costo nacional", "P.U. MXN", "Precio unitario M.N.", "Costo (MXN)", "PRECIO MXN"]
                }
                K::Usd => &[
                    "Costo USD",
                    "Precio USD",
                    "P.U. (USD)",
                    "Precio en dólares",
                    "Costo Dlls.",
                    "Costo extranjero USD",
                    "Importe unitario USD",
                    "USD",
                    "Valor USD",
                ],
                K::Eur => &["Costo EUR", "Precio €", "Costo nacional EUR", "Costo extranjero EUR", "EUR", "Tarifa EUR"],
                K::Cant => &["Cantidad", "Cant.", "Existencia"],
                K::Otro => &["PRECIO IVA", "Precio anterior", "Importe", "Descuento", "PRECIO ANT", "Costo 2025"],
                K::Moneda => &["Moneda", "MONEDA", "Divisa"],
                K::Sat => &["CLAVE SAT", "Clave proveedor"],
            };
            g.de(v).to_string()
        };
        let mut verdad: BTreeMap<String, (ResourceId, K)> = BTreeMap::new();
        let mut lin: Vec<Vec<String>> = vec![];
        if titulo {
            let t = *g.de(&[
                "LISTA DE PRECIOS",
                "Cotización 145",
                "Precios en dólares",
                "PRECIOS USD",
                "Proveedor: Aceros",
            ]);
            let mut f = vec![String::new(); k.len()];
            f[0] = t.into();
            lin.push(f);
            if g.n(2) == 0 {
                lin.push(vec![String::new(); k.len()])
            }
        }
        if encab {
            let h: Vec<String> = k.iter().map(|x| nom(*x, &mut g)).collect();
            lin.push(h)
        }
        let mut num = 1000 + sem as usize % 7;
        let mut pares = vec![];
        for r in &filas {
            if g.n(5) == 0 {
                if !clave {
                    pares.push(None)
                }
                lin.push(vec![String::new(); k.len()]);
                if clave {
                } else {
                    continue;
                }
            }
            let usd = g.n(2) == 0;
            pares.push(Some(*r));
            let f = k
                .iter()
                .map(|x| {
                    num += 7;
                    let t = format!("{}.{}", num, 11 + num % 80);
                    let base = |x: K, v: &mut BTreeMap<String, (ResourceId, K)>| {
                        v.insert(t.clone(), (*r, x));
                        t.clone()
                    };
                    match x {
                        K::Clave => cod(*r, &d),
                        K::Desc => d.catalog.resources.get(*r).unwrap().description.clone(),
                        K::Unidad => d.catalog.resources.get(*r).unwrap().unit.clone(),
                        K::Fam => d.catalog.families.label(d.catalog.resources.get(*r).unwrap().family),
                        K::Moneda => if usd { "USD" } else { "MXN" }.into(),
                        K::Sat => format!("3011{:04}", num),
                        y => {
                            let mut z = *y;
                            if k.contains(&K::Moneda) && matches!(y, K::Mxn | K::Usd | K::Eur) {
                                z = if usd { K::Usd } else { K::Mxn }
                            }
                            base(z, &mut verdad)
                        }
                    }
                })
                .collect();
            lin.push(f)
        }
        // sin clave: el renglón n va al n-ésimo recurso desde el elegido; con vacíos cuenta el lugar
        if !clave {
            for (i, p) in pares.iter().enumerate() {
                if let Some(r) = p {
                    let at = todos.iter().position(|x| x == &filas[0]).unwrap();
                    let Some(debe) = todos.get(at + i) else { continue };
                    for v in verdad.values_mut() {
                        if v.0 == *r && v.1 != K::Clave {
                            v.0 = ResourceId(1_000_000 + debe.0)
                        }
                    }
                }
            }
            for v in verdad.values_mut() {
                if v.0.0 > 1_000_000 {
                    v.0 = ResourceId(v.0.0 - 1_000_000)
                }
            }
        }
        let texto = lin.iter().map(|f| f.join("\t")).collect::<Vec<_>>().join("\r\n") + "\r\n";
        let clic = if clave {
            *g.de(&[None, Some(C::Code), Some(C::NationalCost), Some(C::Description)])
        } else {
            Some(match k[0] {
                K::Usd => C::ForeignCost,
                _ => C::NationalCost,
            })
        };
        // sin clave y sin encabezado la moneda la dice quien pulsa la celda: solo se prueba lo coherente
        if !clave && !encab && !titulo && k[0] != K::Mxn && k[0] != K::Usd {
            continue;
        }
        if !encab && k.contains(&K::Eur) {
            continue;
        }
        if !encab && !titulo && k.iter().any(|x| *x == K::Eur || *x == K::Usd) && clave && !k.contains(&K::Moneda) {
            continue;
        }
        let Some(s) = arma_si(&d, &texto, Some(&cod(filas[0], &d)), clic, None) else { continue };
        let p = plan(&d.catalog, &s, Utc::now(), hoy());
        let Some(cmd) = p.command.clone() else {
            *c.entry(if s.check().is_err() { "se detiene" } else { "nada que cambiar o todo rechazado" })
                .or_default() += 1;
            continue;
        };
        let antes = d.clone();
        cmd.apply(&mut d).unwrap();
        let mut mal: Option<(&'static str, String)> = None;
        for r in d.catalog.resources.all().iter() {
            let v = antes.catalog.resources.get(r.id);
            if v.is_some_and(|x| x.price == r.price && x.description == r.description && x.unit == r.unit) {
                continue;
            }
            if let Some(x) = v {
                for (a, b) in [(&x.description, &r.description), (&x.unit, &r.unit)] {
                    if a != b {
                        let imp = verdad.contains_key(b);
                        mal = Some((
                            if imp {
                                "importe en un texto"
                            } else if encab {
                                "texto en otro dato"
                            } else {
                                "texto por posición, sin encabezado"
                            },
                            format!("{a} → {b}"),
                        ))
                    }
                }
            }
            if let Some(p) = &r.price {
                for (m, debe, n) in [(p.national, K::Mxn, "nacional"), (p.foreign, K::Usd, "extranjero")] {
                    let Some(m) = m else { continue };
                    if let Some((rr, kk)) =
                        verdad.get(&m.0.normalize().to_string()).or_else(|| verdad.get(&format!("{}", m.0)))
                    {
                        if *rr != r.id {
                            mal = Some(("importe en otro recurso", format!("{} quedó en {}", m.0, r.code)))
                        } else if *kk != debe {
                            mal = Some((
                                if matches!(kk, K::Mxn | K::Usd | K::Eur) {
                                    "importe en otra moneda"
                                } else {
                                    "otro dato como costo"
                                },
                                format!("{:?} {} como {n}", kk, m.0),
                            ))
                        }
                    }
                }
            }
        }
        match mal {
            Some((q, det)) => {
                *c.entry(q).or_default() += 1;
                if ej.iter().filter(|e: &&String| e.contains(q)).count() < 3 {
                    ej.push(format!(
                        "[{q}] {det}\n      clic {clic:?} · columnas {:?}\n      {}",
                        s.columns.iter().map(|c| c.label()).collect::<Vec<_>>(),
                        texto.trim_end().replace("\r\n", "\n      ").replace('\t', " | ")
                    ))
                }
            }
            None => *c.entry("bien").or_default() += 1,
        }
    }
    (c, ej)
}
#[test]
fn ningun_importe_en_otro_lugar() {
    let mut total = 0;
    for (n, t, e, k, x) in [
        ("clave y encabezado", false, true, true, false),
        ("clave, encabezado y columnas de más", false, true, true, true),
        ("clave y encabezado con título arriba", true, true, true, true),
        ("clave sin encabezado", false, false, true, false),
        ("clave sin encabezado, columnas de más", false, false, true, true),
        ("sin clave, con encabezado", false, true, false, false),
        ("sin clave ni encabezado", false, false, false, false),
        ("sin clave, título arriba", true, false, false, false),
    ] {
        // Las mismas 4,000 semillas de la auditoría, repartidas para tardar menos. Con
        // NEODAPUS_RONDAS se corren más.
        let n_sem: u64 = std::env::var("NEODAPUS_RONDAS").ok().and_then(|v| v.parse().ok()).unwrap_or(4000);
        let (mut c, mut ej) = (BTreeMap::new(), vec![]);
        std::thread::scope(|h| {
            let partes: Vec<_> =
                (0..4).map(|i| h.spawn(move || corre(t, e, k, x, i * n_sem / 4 + 1..=(i + 1) * n_sem / 4))).collect();
            for p in partes {
                let (parte, mas) = p.join().unwrap();
                for (k, n) in parte {
                    *c.entry(k).or_insert(0) += n;
                }
                ej.extend(mas);
            }
        });
        println!("\n## {n}: {c:?}");
        for e in &ej {
            println!("   {e}")
        }
        total += c
            .iter()
            .filter(|(k, _)| {
                !matches!(
                    **k,
                    "bien" | "se detiene" | "nada que cambiar o todo rechazado" | "texto por posición, sin encabezado"
                )
            })
            .map(|(_, n)| n)
            .sum::<usize>();
    }
    assert_eq!(total, 0, "tablas que guardan un dato donde no va");
}
