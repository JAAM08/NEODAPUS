//! Prueba de aceptación del presupuesto con un caso real.
//!
//! Los datos del caso son de un cliente y **no están en el repositorio**: la
//! prueba lee la carpeta que indica la variable `NEODAPUS_ACEPTACION`, con
//! `catalogo.tsv` (formato de copiar y pegar de NEODAPUS, con la columna
//! Importe esperada por concepto) y `esperado.txt` (`conceptos=`,
//! `costo_directo=`, `decimales_pu=`). Se corre a mano:
//!
//! ```text
//! NEODAPUS_ACEPTACION=/ruta/al/caso cargo test -p neodapus-store --test aceptacion_presupuesto -- --ignored --nocapture
//! ```
//!
//! Captura el catálogo con el mismo pegado que usa la hoja, comprueba cada
//! importe y el costo directo al centavo, guarda, vuelve a abrir y comprueba
//! que nada cambió.

use std::collections::HashMap;
use std::path::PathBuf;
use std::str::FromStr;

use neodapus_app::clipboard::{parse_tsv, split_table};
use neodapus_app::{ProjectStore, Session, budget_ops};
use neodapus_domain::{ProjectInfo, RoundingPolicy};
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;

fn case_dir() -> PathBuf {
    PathBuf::from(std::env::var("NEODAPUS_ACEPTACION").expect("indique la carpeta del caso en NEODAPUS_ACEPTACION"))
}

#[test]
#[ignore = "necesita los datos del caso (variable NEODAPUS_ACEPTACION); no están en el repositorio"]
fn presupuesto_real_cuadra_al_centavo() {
    let dir = case_dir();
    let text = std::fs::read_to_string(dir.join("catalogo.tsv")).expect("catalogo.tsv");
    let expected: HashMap<String, String> = std::fs::read_to_string(dir.join("esperado.txt"))
        .expect("esperado.txt")
        .lines()
        .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().to_string())))
        .collect();
    let want_concepts: usize = expected["conceptos"].parse().unwrap();
    let want_cost = Decimal::from_str(&expected["costo_directo"]).unwrap();
    let pu_decimals: u32 = expected["decimales_pu"].parse().unwrap();

    // Obra nueva con los decimales de PU del caso.
    let info = ProjectInfo {
        name: "Prueba de aceptación".into(),
        rounding: RoundingPolicy { unit_price_decimals: pu_decimals, ..Default::default() },
        ..Default::default()
    };
    let mut session = Session::new_project(info);

    // Captura: el mismo pegado de la hoja (Ctrl+V o «Pegar»).
    let parsed = parse_tsv(&text);
    assert!(parsed.rejected.is_empty(), "renglones rechazados: {:?}", parsed.rejected);
    let cmd = budget_ops::paste(&session.doc().budget, None, parsed.nodes).expect("hay renglones");
    session.execute(cmd).expect("el pegado se aplica");

    let doc = session.doc();
    assert_eq!(doc.budget.concepts().len(), want_concepts, "número de conceptos");

    // Cada importe calculado contra el importe esperado del catálogo.
    let wanted: HashMap<String, Decimal> = split_table(&text)
        .into_iter()
        .filter(|(_, c)| c.first().is_some_and(|n| n == "2"))
        .map(|(_, c)| (c[1].clone(), Decimal::from_str(&c[6]).unwrap()))
        .collect();
    let mut wrong = Vec::new();
    for n in doc.budget.concepts() {
        let got = session.totals().amount(n.id).0;
        if wanted.get(&n.code) != Some(&got) {
            wrong.push(format!("{}: calculado {got}, esperado {:?}", n.code, wanted.get(&n.code)));
        }
    }
    assert!(wrong.is_empty(), "importes distintos:\n{}", wrong.join("\n"));
    let cost = session.totals().direct_cost.0;
    println!("conceptos: {}  costo directo: {cost}  esperado: {want_cost}", doc.budget.concepts().len());
    assert_eq!(cost, want_cost, "costo directo");

    // Guardar, volver a abrir y comprobar que nada cambió.
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("aceptacion.neodapus");
    session.save_as(&SqliteStore, &path).expect("guardar");
    let reopened = Session::open(&SqliteStore, &path).expect("abrir");
    assert_eq!(reopened.doc(), session.doc());
    assert_eq!(reopened.totals().direct_cost.0, want_cost, "costo directo después de abrir");
    assert_eq!(SqliteStore.load(&path).unwrap().budget.concepts().len(), want_concepts);
}
