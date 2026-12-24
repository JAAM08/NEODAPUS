//! Prueba de la verificación independiente de 6356476 (24/12/2026), llevada al repositorio como
//! regresión. Los casos y los resultados esperados son los que escribió la auditoría.
#![allow(clippy::all)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
/// Copia real: NEODAPUS → hoja de cálculo → otra obra. Los importes conservan su moneda.
#[test]
fn ciclo() {
    let t = std::fs::read_to_string("tests/datos/regreso.tsv").unwrap();
    for eur in [false, true] {
        let mut d = demo::demo_document();
        if eur {
            let mut c = d.catalog.currencies.clone();
            let f = c.foreign.as_mut().unwrap();
            f.code = "EUR".into();
            f.symbol = "€".into();
            d.catalog.currencies = c;
        }
        let s = arma(&d, &t, None, None, None);
        println!("obra en EUR: {eur}");
        println!("aplicó {}", pega(&mut d, &s));
        let s = arma(&d, &t.replace("/26", "/2026"), None, None, None);
        let p = plan(&d.catalog, &s, Utc::now(), hoy());
        println!(
            "con año de cuatro: iguales {} cambios {} rechazos {} impide {:?}",
            p.same(),
            p.updated(),
            p.rejected(),
            s.check().err()
        );
    }
}
