//! Prueba de la segunda verificación independiente, sobre 0c3f9af (24/12/2026), llevada al
//! repositorio como regresión. Los casos y los resultados esperados son los que escribió la
//! auditoría.
//!
//! Segunda verificación (0c3f9af): 40 maneras de escribir otra moneda, en diez lugares de lo
//! pegado. Un importe que dice otra moneda nunca entra solo al costo nacional.
#![allow(clippy::all, unused)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
const OTRA: [&str; 40] = [
    "USD",
    "usd",
    "US$",
    "U.S.D.",
    "Dólares",
    "dolares americanos",
    "Dólares americanos (USD)",
    "Dlls",
    "DLLS.",
    "dls",
    "Dol.",
    "Dlrs",
    "US Dollars",
    "U.S. dollars",
    "dollars",
    "Dollar",
    "moneda extranjera",
    "Moneda Extranjera",
    "M.E.",
    "divisas",
    "$ USD",
    "USD$",
    "$US",
    "(USD)",
    "USD/m3",
    "USD x m3",
    "usd por pieza",
    "EUR",
    "euros",
    "€",
    "Euro",
    "EUR/pza",
    "libras esterlinas",
    "GBP",
    "£",
    "CAD",
    "dólares canadienses",
    "yuanes",
    "CNY",
    "UDIS",
];
fn lugares(m: &str) -> Vec<(&'static str, String, Option<C>)> {
    vec![
        ("encabezado", format!("Clave\tDescripción\tUnidad\tCosto {m}\nMAT-003\tGrava de 3/4\"\tm3\t45"), None),
        ("encabezado P.U.", format!("Clave\tP.U. ({m})\nMAT-003\t45"), None),
        ("título arriba, Costo nacional", format!("Precios en {m}\nClave\tCosto nacional\nMAT-003\t45"), None),
        (
            "título arriba, Costo MXN",
            format!(
                "COTIZACIÓN 2026 - PRECIOS EN {m}\n\nClave\tDescripción\tUnidad\tCosto MXN\nMAT-003\tGrava de 3/4\"\tm3\t45"
            ),
            None,
        ),
        ("título arriba, celda de costo", format!("Precios en {m}\n45\n46"), Some(C::NationalCost)),
        (
            "segundo renglón",
            format!("Clave\tDescripción\tUnidad\tCosto\n\t\t\t{m}\nMAT-003\tGrava de 3/4\"\tm3\t45"),
            None,
        ),
        ("columna Moneda", format!("Clave\tCosto nacional\tMoneda\nMAT-003\t45\t{m}"), None),
        ("columna sin título", format!("Clave\tCosto nacional\t\nMAT-003\t45\t{m}\nMAT-004\t46\t{m}"), None),
        ("junto al importe", format!("Clave\tCosto nacional\nMAT-003\t45 {m}"), None),
        ("nota al final", format!("Clave\tCosto nacional\nMAT-003\t45\n\nPrecios en {m} más IVA"), None),
        ("celda de costo y moneda a la derecha", format!("45\t{m}\n46\t{m}"), Some(C::NationalCost)),
        ("encabezado solo, celda de costo", format!("{m}\n45\n46"), Some(C::NationalCost)),
    ]
}
#[test]
fn otra_moneda_en_cualquier_lugar() {
    let mut mal = std::collections::BTreeMap::<&str, Vec<&str>>::new();
    let mut n = 0;
    for m in OTRA {
        for (l, t, en) in lugares(m) {
            n += 1;
            let mut d = demo::demo_document();
            let Some(s) = arma_si(&d, &t, en.map(|_| "MAT-003"), en, None) else { continue };
            if let Some(c) = plan(&d.catalog, &s, Utc::now(), hoy()).command {
                c.apply(&mut d).unwrap();
            }
            if costo(&d, "MAT-003").starts_with("45 ")
                || costo(&d, "MAT-004").starts_with("45 ")
                || costo(&d, "MAT-004").starts_with("46 ")
            {
                mal.entry(l).or_default().push(m);
            }
        }
    }
    println!("{n} casos");
    for (l, v) in &mal {
        println!("PESOS · {l}: {v:?}");
    }
    assert!(mal.is_empty());
}
