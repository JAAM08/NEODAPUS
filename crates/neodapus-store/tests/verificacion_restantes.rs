//! Prueba de la verificación independiente de 6356476 (24/12/2026), llevada al repositorio como
//! regresión. Los casos y los resultados esperados son los que escribió la auditoría.
//!
//! Lo que todavía falla en 6356476 (R-01 a R-04), con el resultado que DEBE salir. En todos
//! vale que el pegado se detenga y pregunte: lo que no puede pasar es que el dato quede mal.
#![allow(clippy::all)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
fn tras(t: &str, desde: Option<&str>, en: Option<C>) -> ProjectDocument {
    println!("\n## {}", t.replace('\n', " ⏎ ").replace('\t', " | "));
    let mut d = demo::demo_document();
    let s = arma(&d, t, desde, en, None);
    pega(&mut d, &s);
    d
}
fn nacional(d: &ProjectDocument, c: &str) -> String {
    costo(d, c).split(" / ").next().unwrap().to_string()
}
/// R-01: la moneda escrita en cualquier parte de lo pegado se respeta. 45 dólares nunca son 45 pesos.
#[test]
fn r01_la_moneda_no_esta_en_el_primer_renglon() {
    let mut mal = vec![];
    for t in [
        "LISTA DE PRECIOS 2026\n\nClave\tDescripción\tUnidad\tCosto USD\nMAT-003\tGrava\tm3\t45",
        "LISTA DE PRECIOS 2026\t\t\t\nClave\tDescripción\tUnidad\tCosto USD\nMAT-003\tGrava\tm3\t45",
        "PRECIOS EN USD\t\t\t\nMAT-003\tGrava\tm3\t45",
        "Precios en dólares\t\nClave\tCosto\nMAT-003\t45",
        "Clave\tDescripción\tUnidad\tCosto\n\t\t\tUSD\nMAT-003\tGrava\tm3\t45",
        "Clave\tCosto nacional\tMoneda\nMAT-003\t45\tUSD\nMAT-004\t22000\tMXN",
        "Clave\tCosto MXN\tDivisa\nMAT-003\t45\tdólares",
        "MAT-003\tGrava\tm3\t45\tUSD\nMAT-004\tVarilla\tton\t46\tUSD",
        "MAT-003\tGrava\tm3\tUSD\t45",
    ] {
        if nacional(&tras(t, None, None), "MAT-003") == "45" {
            mal.push(t);
        }
    }
    assert!(mal.is_empty(), "dólares guardados como pesos en {}: {mal:#?}", mal.len());
}
/// R-02: con clave y sin encabezado, un importe no se acomoda en un dato que nadie dijo.
#[test]
fn r02_clave_sin_encabezado() {
    let mut mal = vec![];
    let ini = demo::demo_document();
    let desc = |d: &ProjectDocument, c: &str| d.catalog.resources.get(id(d, c).unwrap()).unwrap().description.clone();
    for (n, t, en) in [
        ("cantidad y precio", "MAT-003\tGrava de 3/4\"\tm3\t12.5\t480", None),
        ("cantidad, precio e importe", "MAT-003\tGrava de 3/4\"\tm3\t12.5\t480\t6000", Some(C::Code)),
        ("clave y precio, celda de costo", "MAT-003\t480\nMAT-004\t22500", Some(C::NationalCost)),
        ("clave y precio, celda de clave", "MAT-003\t480\nMAT-004\t22500", Some(C::Code)),
        ("clave de otra columna", "30111601\tGrava de 3/4\"\tm3\tAgregados\tMAT-003\t480", None),
        ("clave, unidad y precio", "MAT-003\tm3\t480", Some(C::Code)),
    ] {
        let d = tras(t, en.map(|_| "MAT-003"), en);
        let c = costo(&d, "MAT-003");
        if !(c == "465 / -" || c == "480 / -")
            || desc(&d, "MAT-003") != desc(&ini, "MAT-003")
            || d.catalog.resources.len() != ini.catalog.resources.len()
        {
            mal.push(format!(
                "{n}: costo {c}, descripción «{}», recursos {}",
                desc(&d, "MAT-003"),
                d.catalog.resources.len()
            ));
        }
    }
    assert!(mal.is_empty(), "{mal:#?}");
}
/// R-03: un título que no se reconoce, sobre importes, no ocupa el lugar de un recurso sin preguntar.
#[test]
fn r03_titulo_desconocido_sin_clave() {
    let mut mal = vec![];
    for (t, en) in [
        ("VALOR\n45\n46", C::NationalCost),
        ("USD\n45\n46", C::NationalCost),
        ("Dólares\n45\n46", C::NationalCost),
        ("Importe USD\n45\n46", C::NationalCost),
        ("Valor en dólares\n\n45\n46", C::NationalCost),
        ("P. LISTA\tP. NETO\n45\t1\n46\t2", C::NationalCost),
        ("Tarifa\n45\n46", C::ForeignCost),
        ("Actualizado\n01/11/2026\n02/11/2026", C::PriceDate),
    ] {
        let d = tras(t, Some("MAT-003"), Some(en));
        let ini = demo::demo_document();
        let r = |d: &ProjectDocument, c| d.catalog.resources.get(id(d, c).unwrap()).unwrap().price;
        if ["MAT-004", "MAT-005", "MAT-006"].iter().any(|c| r(&d, c) != r(&ini, c))
            && r(&d, "MAT-003") == r(&ini, "MAT-003")
        {
            mal.push(t);
        }
    }
    assert!(mal.is_empty(), "el primer dato quedó en el recurso siguiente en {}: {mal:#?}", mal.len());
}
/// R-04: si falta la tabla de columnas, la obra abre; después de acomodar columnas se debe poder guardar.
#[test]
fn r04_sin_tabla_de_columnas_se_guarda() {
    use neodapus_store::SqliteStore;
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("y.neodapus");
    SqliteStore.save(&p, &demo::demo_document()).unwrap();
    let k = rusqlite::Connection::open(&p).unwrap();
    k.execute_batch("DROP TABLE resource_column").unwrap();
    drop(k);
    let mut s = Session::open(&SqliteStore, &p).unwrap();
    let mut c = ResourceColumns::initial(MAT);
    c.reverse();
    s.execute(Command::SetResourceColumns { list: MAT, columns: c }).unwrap();
    s.save(&SqliteStore).map(|_| ()).unwrap();
}
/// Decisión de Antonio (24-dic, 15:30): «Costo» sin moneda detiene el pegado hasta elegirla.
#[test]
fn r05_costo_sin_moneda_se_detiene() {
    let mut mal = vec![];
    for h in ["Costo", "Precio", "PRECIO UNITARIO", "P.U.", "Costo unitario", "Salario base"] {
        if costo(&tras(&format!("Clave\t{h}\nMAT-003\t45"), None, None), "MAT-003") != "465 / -" {
            mal.push(h);
        }
    }
    assert!(mal.is_empty(), "se pegan sin elegir moneda: {mal:?}");
}
