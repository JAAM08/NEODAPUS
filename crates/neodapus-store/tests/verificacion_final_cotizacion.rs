//! Prueba de la segunda verificación independiente, sobre 0c3f9af (24/12/2026), llevada al
//! repositorio como regresión. Los casos y los resultados esperados son los que escribió la
//! auditoría.
//!
//! Segunda verificación (0c3f9af): cotizaciones de proveedor al azar, más sucias que las de
//! `invariante.rs`: datos del proveedor arriba, encabezado de uno o dos renglones, partida, cantidad,
//! precio, importe, descuento, precio anterior, renglones de grupo, subtotales y notas al final.
//! Cada importe es único y lleva aparte su recurso, su moneda y qué es. Se prueba sin contestar y
//! contestando lo que se pregunta (esto último solo se enseña). Sin contestar, nunca puede quedar un importe en
//! otro lado. Un texto que cae en otro texto por posición no se cuenta: es la regla del manual (pág. 60).
#![allow(clippy::all, unused)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
use neodapus_app::paste_columns::*;
use std::collections::BTreeMap;
struct R(u64);
impl R {
    fn n(&mut self, m: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % m as u64) as usize
    }
    fn si(&mut self, m: usize) -> bool {
        self.n(m) == 0
    }
    fn de(&mut self, v: &[&str]) -> String {
        let i = self.n(v.len());
        v[i].to_string()
    }
}
#[derive(Clone, Copy, PartialEq, Debug, Eq, PartialOrd, Ord)]
enum K {
    Partida,
    Clave,
    Desc,
    Unidad,
    Cant,
    Mxn,
    Usd,
    Cad,
    PorMoneda,
    Importe,
    Desc100,
    Antes,
    Moneda,
    Marca,
    Tc,
}
fn prueba(contesta: bool, clave: bool, encab: bool) -> (BTreeMap<&'static str, usize>, Vec<String>) {
    let mut c = BTreeMap::new();
    let mut ej: Vec<String> = vec![];
    // Aquí, las que caben en unos segundos; con NEODAPUS_RONDAS se corren más.
    let rondas: u64 = std::env::var("NEODAPUS_RONDAS").ok().and_then(|v| v.parse().ok()).unwrap_or(1000);
    let desde: u64 = std::env::var("NEODAPUS_DESDE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    for sem in desde + 1..=desde + rondas {
        let mut g = R(sem.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xABCDEF);
        for _ in 0..3 {
            g.n(2);
        }
        let mut d = demo::demo_document();
        let todos = mats(&d);
        let rec = |i: ResourceId| d.catalog.resources.get(i).unwrap().clone();
        let mut k = vec![];
        if g.si(3) {
            k.push(K::Partida)
        }
        if clave {
            k.push(K::Clave)
        }
        if g.si(2) {
            k.push(K::Desc)
        }
        if g.si(2) {
            k.push(K::Unidad)
        }
        if g.si(4) {
            k.push(K::Marca)
        }
        if g.si(2) {
            k.push(K::Cant)
        }
        if g.si(5) {
            k.push(K::Antes)
        }
        let m = [K::Mxn, K::Usd, K::Cad, K::PorMoneda][g.n(4)];
        k.push(m);
        if m == K::PorMoneda {
            let at = k.len() - g.n(2);
            k.insert(at, K::Moneda)
        } else if g.si(4) {
            k.push(if m == K::Mxn { K::Usd } else { K::Mxn })
        }
        if g.si(5) {
            k.push(K::Desc100)
        }
        if g.si(2) {
            k.push(K::Importe)
        }
        if g.si(8) {
            k.push(K::Tc)
        }
        let dos = encab && g.si(3);
        let otra = match m {
            K::Usd => "USD",
            K::Cad => "CAD",
            _ => "",
        };
        let en_titulo = matches!(m, K::Usd | K::Cad) && g.si(3);
        let w = k.len();
        let vac = || vec![String::new(); w];
        let mut lin: Vec<(Vec<String>, bool)> = vec![];
        let arriba = encab && g.si(2) || en_titulo;
        if arriba {
            for _ in 0..1 + g.n(4) {
                let mut f = vac();
                f[0] = g.de(&[
                    "Aceros del Bajío",
                    "Cotización 1452",
                    "Fecha: 12/12/2026",
                    "Vigencia 15 días",
                    "At'n: compras",
                    "Lista de precios 2026",
                    "Condiciones: contado",
                ]);
                if g.si(4) && w > 1 {
                    f[w - 1] = g.de(&["12/12/2026", "Hoja 1", "COT-1452"])
                }
                lin.push((f, false));
            }
            if en_titulo {
                let mut f = vac();
                let at = g.n(w);
                f[at] = if otra == "USD" {
                    g.de(&[
                        "Precios en USD",
                        "PRECIOS EN DÓLARES",
                        "Cotización en dólares americanos",
                        "Todos los precios en US$ + IVA",
                        "Moneda: USD",
                        "Precios expresados en dlls.",
                    ])
                } else {
                    g.de(&["Precios en CAD", "Precios en dólares canadienses"])
                };
                lin.push((f, false));
            }
            if g.si(2) {
                lin.push((vac(), false))
            }
        }
        if encab {
            let mut a = vac();
            let mut b = vac();
            for (i, x) in k.iter().enumerate() {
                let money = |g: &mut R, cods: &[&str]| -> (String, String) {
                    let n = g.de(&["Costo", "Precio", "P.U.", "Precio unitario", "P. Unitario", "Costo unitario"]);
                    let m = g.de(cods);
                    if dos {
                        (n, m)
                    } else if en_titulo && g.si(2) {
                        (n, String::new())
                    } else {
                        (if g.si(2) { format!("{n} {m}") } else { format!("{n} ({m})") }, String::new())
                    }
                };
                let (x, y) = match x {
                    K::Partida => (g.de(&["No.", "Partida", "#", "Ítem"]), String::new()),
                    K::Clave => (g.de(&["Clave", "Código", "CLAVE"]), String::new()),
                    K::Desc => (g.de(&["Descripción", "Concepto"]), String::new()),
                    K::Unidad => (g.de(&["Unidad", "U.M."]), String::new()),
                    K::Cant => (g.de(&["Cantidad", "Cant.", "Pzas", "Volumen"]), String::new()),
                    K::Mxn => money(&mut g, &["MXN", "M.N.", "pesos mexicanos", "moneda nacional"]),
                    K::Usd => money(&mut g, &["USD", "dólares", "Dlls.", "US$"]),
                    K::Cad => money(&mut g, &["CAD", "dólares canadienses"]),
                    K::PorMoneda => (g.de(&["Costo", "Precio", "Precio unitario", "P.U."]), String::new()),
                    K::Importe => (g.de(&["Importe", "Total", "Monto", "Importe total"]), String::new()),
                    K::Desc100 => (g.de(&["Descuento", "% Desc.", "Desc. 1"]), String::new()),
                    K::Antes => (g.de(&["Precio anterior", "Precio de lista", "Precio 2025"]), String::new()),
                    K::Moneda => (g.de(&["Moneda", "Divisa", "Mon."]), String::new()),
                    K::Marca => (g.de(&["Marca", "Proveedor", "Modelo"]), String::new()),
                    K::Tc => (g.de(&["T.C.", "Tipo de cambio", "TC"]), String::new()),
                };
                a[i] = x;
                b[i] = y;
            }
            lin.push((a, false));
            if dos {
                lin.push((b, false))
            }
        }
        let ini = g.n(4);
        let nf = 2 + g.n(4);
        let mut num = 1000 + (sem as usize % 9) * 100;
        let mut verdad: BTreeMap<String, (ResourceId, K)> = BTreeMap::new();
        let mut lugar = ini;
        let cab = lin.len();
        for j in 0..nf {
            if g.si(6) {
                let mut f = vac();
                if g.si(2) {
                    f[g.n(w.min(3))] = g.de(&["ACEROS", "Materiales eléctricos", "OBRA CIVIL"])
                }
                lin.push((f, true));
                lugar += 1;
            }
            let Some(r) = todos.get(if clave { (ini + j * 2) % todos.len() } else { lugar }).copied() else { break };
            lugar += 1;
            let usd = g.si(2);
            let f = k
                .iter()
                .map(|x| {
                    num += 13;
                    let t = format!("{num}.{:02}", 11 + num % 80);
                    match x {
                        K::Partida => format!("{}", j + 1),
                        K::Clave => rec(r).code,
                        K::Desc => rec(r).description,
                        K::Unidad => rec(r).unit,
                        K::Marca => ["Acme", "Truper", "Genérico"][j % 3].into(),
                        K::Moneda => if usd {
                            ["USD", "Dlls", "dólares"][sem as usize % 3]
                        } else {
                            ["MXN", "M.N.", "pesos"][sem as usize % 3]
                        }
                        .into(),
                        K::Desc100 => format!("{}", 5 + j),
                        K::Tc => "18.45".into(),
                        y => {
                            let z = if *y == K::PorMoneda { if usd { K::Usd } else { K::Mxn } } else { *y };
                            verdad.insert(t.clone(), (r, z));
                            t
                        }
                    }
                })
                .collect();
            lin.push((f, true));
        }
        if g.si(3) && k.contains(&K::Importe) {
            let mut f = vac();
            num += 13;
            f[w.saturating_sub(2)] = g.de(&["Subtotal", "TOTAL", "SUMA"]);
            f[w - 1] = format!("{num}.55");
            verdad.insert(format!("{num}.55"), (ResourceId(0), K::Importe));
            lin.push((f, true));
        }
        if g.si(5) {
            let mut f = vac();
            f[0] = g.de(&["Precios más IVA", "L.A.B. obra", "Vigencia: 30 días"]);
            lin.push((vac(), true));
            lin.push((f, true));
        }
        // Sin encabezado ni título la moneda no la dice nadie: solo lo que de verdad es la celda elegida.
        if !encab && !en_titulo && (m == K::Cad || m == K::Usd) {
            continue;
        }
        let texto = lin.iter().map(|f| f.0.join("\t")).collect::<Vec<_>>().join("\r\n") + "\r\n";
        let prec = k.iter().position(|x| *x == m).unwrap();
        let clic = if clave {
            [None, Some(C::Code), Some(C::NationalCost), Some(C::Description), Some(C::ForeignCost)][g.n(5)]
        } else if encab {
            Some(C::NationalCost)
        } else {
            match k[0] {
                K::Mxn | K::PorMoneda => Some(C::NationalCost),
                K::Usd | K::Cad => Some(C::NationalCost),
                K::Desc => Some(C::Description),
                K::Unidad => Some(C::Unit),
                _ => continue,
            }
        };
        let _ = prec;
        // sin clave ni encabezado, cantidad y precio desde una celda: el orden de la vista manda (pág. 60)
        if !clave && !encab && !en_titulo {
            continue;
        }
        let desde = rec(todos[ini]).code;
        let Some(mut s) = arma_si(&d, &texto, Some(&desde), clic, None) else { continue };
        if contesta {
            for _ in 0..6 {
                let Some(q) = s.doubt() else { break };
                match q {
                    Doubt::Header => {
                        let n = s.heading_line() - 1;
                        s.set_header(!lin[n].1)
                    }
                    Doubt::Second => {
                        let n = s.second_line().unwrap().0 - 1;
                        s.set_second(!lin[n].1)
                    }
                    Doubt::Start => s.set_start(if k[0] == K::Clave { Start::Code } else { Start::Clicked }),
                }
            }
            for (i, ..) in s.unnamed() {
                match k.get(i) {
                    Some(K::Mxn | K::PorMoneda) => s.set_currency(i, CostPart::National),
                    Some(K::Usd) => s.set_currency(i, CostPart::Foreign),
                    _ => s.columns[i] = Target::Ignore,
                }
            }
            for i in 0..s.columns.len() {
                if s.columns[i] == Target::Unset {
                    s.columns[i] = match k.get(i) {
                        Some(K::Clave) => Target::Cell(neodapus_app::resources::CellField::Code),
                        Some(K::Moneda) => Target::Currency,
                        _ => Target::Ignore,
                    }
                }
            }
        }
        let p = plan(&d.catalog, &s, Utc::now(), hoy());
        let Some(cmd) = p.command.clone() else {
            *c.entry(if s.check().is_err() { "se detiene" } else { "nada que cambiar o todo rechazado" })
                .or_default() += 1;
            continue;
        };
        let antes = d.clone();
        cmd.apply(&mut d).unwrap();
        let mut mal: Option<(&'static str, String)> = None;
        let mut bien = 0;
        for r in d.catalog.resources.all() {
            let v = antes.catalog.resources.get(r.id);
            if v.is_none() {
                mal = Some(("alta que nadie pidió", format!("{} {:?}", r.code, r.description)))
            }
            if v.is_some_and(|x| x == r) {
                continue;
            }
            if let Some(x) = v {
                for (a, b) in [(&x.description, &r.description), (&x.unit, &r.unit)] {
                    if a != b {
                        mal = Some((
                            if verdad.contains_key(b) { "importe en un texto" } else { "texto cambiado" },
                            format!("{}: {a} → {b}", r.code),
                        ))
                    }
                }
            }
            if let Some(p) = &r.price {
                for (m, debe) in [(p.national, K::Mxn), (p.foreign, K::Usd)] {
                    let Some(m) = m else { continue };
                    let viejo = v
                        .and_then(|x| x.price)
                        .is_some_and(|x| if debe == K::Mxn { x.national == Some(m) } else { x.foreign == Some(m) });
                    if viejo {
                        continue;
                    }
                    match verdad.get(&format!("{:.2}", m.0)) {
                        Some((rr, _)) if *rr != r.id => {
                            mal = Some(("importe en otro recurso", format!("{} en {}", m.0, r.code)))
                        }
                        Some((_, kk)) if *kk != debe => {
                            mal = Some((
                                if matches!(kk, K::Mxn | K::Usd | K::Cad) {
                                    "importe en otra moneda"
                                } else {
                                    "otro dato como costo"
                                },
                                format!("{kk:?} {} como {debe:?}", m.0),
                            ))
                        }
                        Some(_) => bien += 1,
                        None => mal = Some(("otro número como costo", format!("{} en {}", m.0, r.code))),
                    }
                }
            }
        }
        match mal {
            Some((q, det)) => {
                *c.entry(q).or_default() += 1;
                if ej.iter().filter(|e| e.contains(q)).count() < 4 {
                    ej.push(format!(
                        "[{q}] sem {sem} {det}\n      clic {clic:?} · {:?} · {:?}\n      {}",
                        s.columns.iter().map(|c| c.label()).collect::<Vec<_>>(),
                        s.notes(),
                        texto.trim_end().replace("\r\n", "\n      ").replace('\t', " | ")
                    ))
                }
            }
            None => *c.entry(if bien > 0 { "bien" } else { "solo textos" }).or_default() += 1,
        }
    }
    (c, ej)
}
#[test]
fn cotizaciones() {
    let mut total = 0;
    for contesta in [false, true] {
        for (clave, encab) in [(true, true), (false, true), (true, false), (false, false)] {
            let (c, ej) = prueba(contesta, clave, encab);
            println!("\n## contesta {contesta} · clave {clave} · encabezado {encab}: {c:?}");
            for e in &ej {
                println!("   {e}")
            }
            if !contesta {
                total += c
                    .iter()
                    .filter(|(k, _)| {
                        !["bien", "se detiene", "nada que cambiar o todo rechazado", "solo textos", "texto cambiado"]
                            .contains(k)
                    })
                    .map(|x| x.1)
                    .sum::<usize>();
            }
        }
    }
    assert_eq!(total, 0);
}
