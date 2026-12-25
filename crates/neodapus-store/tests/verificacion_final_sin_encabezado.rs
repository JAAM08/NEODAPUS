//! Prueba de la segunda verificación independiente, sobre 0c3f9af (24/12/2026), llevada al
//! repositorio como regresión. Los casos y los resultados esperados son los que escribió la
//! auditoría.
//!
//! Tercera vuelta: pegado sin encabezados. Tablas de 1 a 6 columnas con las claves de la obra (de
//! letras o numéricas) en cualquier columna, y renglones de total, grupo, nota, vacíos, claves
//! repetidas y claves nuevas, desde cada celda de tres vistas. Sin contestar nada, si la mayoría de los
//! renglones con importe dicen su clave, ningún importe puede quedar en otro recurso.
#![allow(clippy::all, unused)]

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
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    Clave,
    Desc,
    Unidad,
    Num,
    Texto,
    Partida,
}
fn obra(num: bool) -> ProjectDocument {
    let mut d = demo::demo_document();
    if num {
        let s = arma(
            &d,
            "Clave\tDescripción\tUnidad\tCosto MXN\n1001\tCable\tm\t200\n1002\tContacto\tpza\t90\n1003\tApagador\tpza\t70\n1004\tTapa\tpza\t12",
            None,
            None,
            None,
        );
        plan(&d.catalog, &s, Utc::now(), hoy()).command.unwrap().apply(&mut d).unwrap();
    }
    d
}
#[test]
fn sin_encabezado_y_con_claves() {
    let (dl, dn) = (obra(false), obra(true));
    let vistas = [
        vis(MAT),
        vec![C::Code, C::Description, C::NationalCost],
        vec![C::Code, C::Description, C::Unit, C::NationalCost, C::ForeignCost],
        vec![C::NationalCost, C::ForeignCost, C::Code, C::Description],
    ];
    let mut cuenta: BTreeMap<String, usize> = BTreeMap::new();
    let mut ej: BTreeMap<String, String> = BTreeMap::new();
    let mut n = 0;
    // Aquí, las que caben en unos segundos; con NEODAPUS_RONDAS se corren más.
    let rondas: u64 = std::env::var("NEODAPUS_RONDAS").ok().and_then(|v| v.parse().ok()).unwrap_or(6000);
    let desde: u64 = std::env::var("NEODAPUS_DESDE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    for sem in desde + 1..=desde + rondas {
        let mut g = R(sem.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        for _ in 0..3 {
            g.n(2);
        }
        let num = g.n(2) == 0;
        let mut d = if num { dn.clone() } else { dl.clone() };
        let ini = d.clone();
        let ids = mats(&d);
        let claves: Vec<String> =
            if num { vec!["1001", "1002", "1003", "1004"] } else { vec!["MAT-003", "MAT-005", "MAT-006", "MAT-008"] }
                .into_iter()
                .map(String::from)
                .collect();
        let mut k = vec![K::Clave];
        for x in [K::Desc, K::Unidad, K::Texto] {
            if g.n(3) == 0 {
                k.push(x)
            }
        }
        k.push(K::Num);
        if g.n(3) == 0 {
            k.push(K::Num)
        }
        if g.n(5) == 0 {
            k.insert(0, K::Partida)
        }
        if g.n(5) == 0 {
            let (a, b) = (g.n(k.len()), g.n(k.len()));
            k.swap(a, b)
        }
        let w = k.len();
        let at = k.iter().position(|x| *x == K::Clave).unwrap();
        let nf = 2 + g.n(3);
        let mut lin: Vec<Vec<String>> = vec![];
        let mut verdad: BTreeMap<String, String> = BTreeMap::new();
        let mut m = 5000 + g.n(50);
        let mut tipos = std::collections::BTreeSet::new();
        let raro = |g: &mut R,
                    lin: &mut Vec<Vec<String>>,
                    m: &mut usize,
                    tipos: &mut std::collections::BTreeSet<&'static str>| {
            let mut f = vec![String::new(); w];
            match g.n(5) {
                0 => {
                    tipos.insert("total");
                    f[0] = ["TOTAL GENERAL", "SUBTOTAL", "Total:", "SUMA", ""][g.n(5)].into();
                    *m += 7;
                    f[w - 1] = format!("{m}.5");
                }
                1 => {
                    tipos.insert("grupo");
                    f[g.n(w)] = ["ACEROS", "Obra civil", "MATERIAL ELÉCTRICO"][g.n(3)].into();
                }
                2 => {
                    tipos.insert("nota");
                    f[0] = ["Precios más IVA", "Nota: revisar", "*"][g.n(3)].into();
                }
                3 => {
                    tipos.insert("vacío");
                }
                _ => {
                    tipos.insert("clave nueva");
                    f[at] = if num { "1999" } else { "X-1" }.into();
                    *m += 7;
                    f[w - 1] = format!("{m}.5");
                }
            }
            lin.push(f)
        };
        for j in 0..nf {
            if g.n(4) == 0 {
                raro(&mut g, &mut lin, &mut m, &mut tipos)
            }
            let c = if j > 0 && g.n(6) == 0 {
                tipos.insert("repetida");
                &claves[j - 1]
            } else {
                &claves[j]
            };
            let r = d.catalog.resources.get(id(&d, c).unwrap()).unwrap();
            let f = k
                .iter()
                .map(|x| match x {
                    K::Clave => c.clone(),
                    K::Desc => r.description.clone(),
                    K::Unidad => r.unit.clone(),
                    K::Texto => "Acme".into(),
                    K::Partida => format!("{}", j + 1),
                    K::Num => {
                        m += 7;
                        let t = format!("{m}.5");
                        verdad.insert(t.clone(), c.clone());
                        t
                    }
                })
                .collect();
            lin.push(f)
        }
        if g.n(3) == 0 {
            raro(&mut g, &mut lin, &mut m, &mut tipos)
        }
        let v = &vistas[g.n(4)];
        let en = v[g.n(v.len())];
        let i = g.n(ids.len() - 2);
        let t = lin.iter().map(|f| f.join("\t")).collect::<Vec<_>>().join("\n");
        let Some(s) = Setup::new(
            &d.catalog,
            MAT,
            &t,
            Place { visible: v, clicked: Some(en), targets: ids[i..].to_vec(), copied: None },
        ) else {
            continue;
        };
        n += 1;
        let Some(cmd) = plan(&d.catalog, &s, Utc::now(), hoy()).command else { continue };
        cmd.apply(&mut d).unwrap();
        for r in d.catalog.resources.all() {
            let Some(v0) = ini.catalog.resources.get(r.id) else {
                *cuenta.entry("ALTA".into()).or_default() += 1;
                ej.entry("ALTA".into()).or_insert(format!("{t} · {en:?}"));
                continue;
            };
            if v0 == r {
                continue;
            }
            let mut q = None;
            if let Some(p) = r.price {
                for x in [p.national, p.foreign].into_iter().flatten() {
                    let x = x.0.normalize().to_string();
                    if verdad.get(&x).is_some_and(|c| *c != v0.code) {
                        q = Some("importe en otro recurso")
                    } else if claves.contains(&x)
                        || (x.len() == 1
                            && k.contains(&K::Partida)
                            && r.price != v0.price
                            && !s.columns.iter().any(|c| c.label() == "Clave"))
                    {
                        q = Some("clave o partida como costo")
                    }
                }
            }
            if claves.contains(&r.description) || claves.contains(&r.unit) {
                q = q.or(Some("clave en un texto"))
            }
            if verdad.contains_key(&r.description) || verdad.contains_key(&r.unit) {
                q = Some("importe en un texto")
            }
            if let Some(q) = q {
                let key = format!("{q} · {} · clave en col {}", if num { "numéricas" } else { "letras" }, at + 1);
                *cuenta.entry(key.clone()).or_default() += 1;
                let e = format!(
                    "{tipos:?} celda {en:?} vista {} {:?}\n      {}",
                    v.len(),
                    s.columns.iter().map(|c| c.label()).collect::<Vec<_>>(),
                    t.replace('\n', "\n      ").replace('\t', " | ")
                );
                let o = ej.entry(key).or_insert(e.clone());
                if e.len() < o.len() {
                    *o = e
                }
                break;
            }
        }
    }
    println!("{n} tablas");
    for (q, c) in &cuenta {
        println!("## {q}: {c}\n   {}", ej.get(q).unwrap())
    }
    assert!(cuenta.is_empty());
}
