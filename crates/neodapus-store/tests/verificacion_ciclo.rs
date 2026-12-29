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
        // Con el año de dos cifras no se sabe si el primer renglón es título: se pregunta y no pega nada.
        let before = d.clone();
        assert!(!pega(&mut d, &s) && d == before);
        let doubt = s.check().unwrap_err();
        assert!(doubt.contains("puede ser un título o un dato"), "{doubt}");
        let s = arma(&d, &t.replace("/26", "/2026"), None, None, None);
        let p = plan(&d.catalog, &s, Utc::now(), hoy());
        // Con el de cuatro, la copia regresa igual. En la obra en euros la columna en dólares no se
        // adivina: falta decir qué es.
        let (same, stop) = if eur { (0, Some("Falta decir qué es una columna")) } else { (9, None) };
        assert_eq!((p.same(), p.updated(), p.rejected(), p.created()), (same, 0, 0, 0), "euros: {eur}");
        assert_eq!(p.command.is_some(), false);
        match (s.check().err(), stop) {
            (None, None) => {}
            (Some(said), Some(stop)) if said.contains(stop) => {}
            other => panic!("{other:?}"),
        }
    }
}
