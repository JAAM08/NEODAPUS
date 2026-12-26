//! Segundo cálculo de las copias entre archivos, hecho aparte.
//!
//! No usa ni la función que copia ni los tipos del programa: lee los archivos con SQL, como
//! texto, y dice qué debió quedar en el destino según las reglas escritas (RN‑05, RN‑21,
//! RN‑28, RN‑30 a RN‑33, §6.9 y las decisiones de D‑150). Después compara cada renglón de cada
//! tabla: lo que se pidió cambió como debía y **todo lo demás quedó igual**.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rusqlite::{Connection, OpenFlags, types::ValueRef};

/// Un renglón de una tabla: columna y texto (`None` = NULL).
pub type Row = BTreeMap<String, Option<String>>;

/// Todas las tablas de un archivo, por su nombre y en orden.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dump(pub BTreeMap<String, Vec<Row>>);

fn col(row: &Row, name: &str) -> Option<String> {
    row.get(name).unwrap_or_else(|| panic!("no hay columna {name}")).clone()
}

fn text(row: &Row, name: &str) -> String {
    col(row, name).unwrap_or_default()
}

/// Minúsculas, sin acentos (la ñ es otra letra) y con un solo espacio: RN‑03, escrita aquí
/// letra por letra para lo que usan estas pruebas.
pub fn plain(s: &str) -> String {
    let mut out = String::new();
    for c in s.trim().chars() {
        let c = match c {
            'Á' | 'á' | 'À' | 'à' => 'a',
            'É' | 'é' => 'e',
            'Í' | 'í' => 'i',
            'Ó' | 'ó' => 'o',
            'Ú' | 'ú' | 'Ü' | 'ü' => 'u',
            'Ñ' => 'ñ',
            '\u{a0}' | '\t' => ' ',
            c if c.is_ascii() => c.to_ascii_lowercase(),
            c => c,
        };
        if c != ' ' || !out.ends_with(' ') {
            out.push(c);
        }
    }
    out
}

impl Dump {
    pub fn read(path: &Path) -> Self {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let mut names = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
            .unwrap();
        let names: Vec<String> = names.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        let mut out = BTreeMap::new();
        for name in names {
            let mut q = conn.prepare(&format!("SELECT * FROM {name} ORDER BY 1, 2")).unwrap();
            let columns: Vec<String> = q.column_names().map(str::to_string).collect();
            let mut rows = q.query([]).unwrap();
            let mut all = Vec::new();
            while let Some(r) = rows.next().unwrap() {
                let value = |i| match r.get_ref(i).unwrap() {
                    ValueRef::Null => None,
                    ValueRef::Integer(n) => Some(n.to_string()),
                    ValueRef::Real(x) => panic!("{name}: un número de punto flotante ({x})"),
                    ValueRef::Text(t) => Some(String::from_utf8(t.to_vec()).unwrap()),
                    ValueRef::Blob(b) => Some(format!("{b:?}")),
                };
                all.push(columns.iter().cloned().enumerate().map(|(i, c)| (c, value(i))).collect());
            }
            out.insert(name, all);
        }
        Self(out)
    }

    pub fn table(&self, name: &str) -> &[Row] {
        self.0.get(name).map_or(&[], Vec::as_slice)
    }

    pub fn meta(&self, key: &str) -> Option<String> {
        self.table("app_meta").iter().find(|r| text(r, "key") == key).map(|r| text(r, "value"))
    }

    /// El único renglón de una tabla para ese recurso.
    fn of(&self, table: &str, id: &str) -> Option<&Row> {
        self.table(table).iter().find(|r| text(r, "resource_id") == id)
    }

    fn currency(&self, role: &str) -> Option<&Row> {
        self.table("currency").iter().find(|r| text(r, "role") == role)
    }

    fn code(&self, role: &str) -> Option<String> {
        self.currency(role).map(|r| text(r, "code").trim().to_uppercase())
    }

    /// «Familia» o «Familia › Subfamilia» de un recurso, normalizadas.
    fn family(&self, r: &Row) -> Option<(String, Option<String>)> {
        let find = |id: &str| self.table("family").iter().find(|f| text(f, "id") == id).expect("la familia existe");
        let f = find(&col(r, "family_id")?);
        let name = plain(&text(f, "name"));
        Some(match col(f, "parent_id") {
            Some(p) => (plain(&text(find(&p), "name")), Some(name)),
            None => (name, None),
        })
    }

    pub fn resource(&self, kind: &str, code: &str) -> Vec<&Row> {
        let same = |r: &&Row| text(r, "kind") == kind && plain(&text(r, "code")) == plain(code);
        self.table("resource").iter().filter(same).collect()
    }
}

/// Lo que se pidió para un recurso del origen.
#[derive(Clone, Debug)]
pub struct Asked {
    pub kind: String,
    pub code: String,
    /// Si la clave ya existe, tomar el precio.
    pub update: bool,
    /// Proveedor elegido en el destino, por su identificador allá.
    pub supplier: Option<u64>,
    /// La parte del costo que el origen no trae: se conserva o queda en cero.
    pub keep: bool,
}

/// Las tres columnas de un precio.
const PRICE: [&str; 3] = ["cost_national", "cost_foreign", "cost_date"];

/// Lo que debe quedar en cada columna del precio al tomar el de `r` para `x`: lo que trae el
/// origen y, donde no trae nada, lo de aquí o cero (D‑151).
fn price_after(r: &Row, x: &Row, keep: bool) -> [Option<String>; 3] {
    PRICE.map(|c| match (col(r, c), col(x, c)) {
        (Some(new), _) => Some(new),
        (None, Some(own)) if c != "cost_date" => Some(if keep { own } else { "0".into() }),
        _ => None,
    })
}

fn is_zero(v: &Option<String>) -> bool {
    v.as_ref().is_some_and(|v| v.chars().all(|c| c == '0' || c == '.'))
}

/// Un importe de aquí que se perdería y por el que hay que preguntar.
pub fn asks(r: &Row, x: &Row) -> bool {
    let lost = |c| col(r, c).is_none() && col(x, c).is_some() && !is_zero(&col(x, c));
    col(r, "cost_date").is_some() && (lost("cost_national") || lost("cost_foreign"))
}

/// De qué clase es el origen y cómo se llama.
#[derive(Clone, Debug)]
pub enum From {
    Library(String),
    Project(String),
}

/// Lo que debe pasar con un recurso pedido.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expected {
    New,
    Price,
    Nothing,
}

/// Qué debe pasar, por las reglas. `accepted`: se aceptaron las fórmulas con importe fijo.
pub fn expected(source: &Dump, target: &Dump, a: &Asked, tied: impl Fn(&str) -> bool, accepted: bool) -> Expected {
    let from = source.resource(&a.kind, &a.code);
    assert_eq!(from.len(), 1, "«{}» no es uno solo en el origen", a.code);
    let r = from[0];
    if text(r, "status") != "activo" {
        return Expected::Nothing;
    }
    // §6.9: cada parte en su moneda, o no se copia. Sin precio no hay nada que leer mal.
    let has = |c: &str| col(r, c).is_some();
    let priced = has("cost_national") || has("cost_foreign");
    let money = !priced
        || source.code("nacional") == target.code("nacional")
            && (!has("cost_foreign") || source.code("extranjera") == target.code("extranjera"));
    let here = target.resource(&a.kind, &a.code);
    if let Some(x) = here.first() {
        let same = price_after(r, x, a.keep) == PRICE.map(|c| col(x, c));
        // La unidad es la misma, aunque se escriba distinto (D‑154).
        let unit = plain(&text(x, "unit")) == plain(&text(r, "unit"));
        let free = unit && here.len() == 1 && col(x, "percent_base").is_none() && text(x, "status") != "homologado";
        return if a.update && money && priced && free && !same { Expected::Price } else { Expected::Nothing };
    }
    let fixed = source.code("obra") != target.code("obra")
        && ["formula_national", "formula_foreign"].iter().any(|c| tied(&text(r, c)));
    if money && (!fixed || accepted) { Expected::New } else { Expected::Nothing }
}

/// Las columnas de `resource` que son del archivo y no viajan.
const LOCAL: [&str; 9] =
    ["id", "uid", "family_id", "supplier_id", "legacy_dup", "merged_into", "created", "updated", "cost_origin"];
/// Las de la fila original de M1.0 que ya no se usan.
const OLD: [&str; 2] = ["family", "cost"];
const DATA: [&str; 4] = ["resource_material", "resource_labor", "resource_equipment", "resource_work"];

fn without(row: &Row, skip: &[&str]) -> Row {
    row.iter().filter(|(c, _)| !skip.contains(&c.as_str())).map(|(c, v)| (c.clone(), v.clone())).collect()
}

fn note_of(from: &From) -> String {
    match from {
        From::Library(name) => format!("Copiado de la biblioteca «{name}»"),
        From::Project(name) => format!("Copiado de la obra «{name}»"),
    }
}

/// Compara el destino antes y después con lo que debió pasar. `links`: el destino es una obra.
pub fn verify(
    source: &Dump,
    before: &Dump,
    after: &Dump,
    asked: &[(Asked, Expected)],
    from: &From,
    links: bool,
    what: &str,
) {
    let mut touched: BTreeSet<String> = BTreeSet::new();
    let mut families: BTreeSet<(String, Option<String>)> = BTreeSet::new();
    for (a, e) in asked {
        let r = source.resource(&a.kind, &a.code)[0];
        let sid = text(r, "id");
        let what = format!("{what}, «{}»", a.code);
        let now = after.resource(&a.kind, &a.code);
        let old = before.resource(&a.kind, &a.code);
        match e {
            Expected::Nothing => assert_eq!(now, old, "{what}: no debía cambiar"),
            Expected::New => {
                assert!(old.is_empty() && now.len() == 1, "{what}: debe entrar una sola vez");
                let x = now[0];
                let id = text(x, "id");
                touched.insert(id.clone());
                assert!(before.table("resource").iter().all(|r| text(r, "id") != id), "{what}: tomó un número en uso");
                assert_ne!(col(x, "uid"), col(r, "uid"), "{what}: es otro recurso, con su propia identidad");
                // Cada dato de la ficha, igual que en su archivo.
                let skip: Vec<&str> = LOCAL.into_iter().chain(OLD).collect();
                assert_eq!(without(x, &skip), without(r, &skip), "{what}: los datos");
                assert_eq!((text(x, "legacy_dup").as_str(), text(x, "status").as_str()), ("0", "activo"), "{what}");
                assert_eq!((col(x, "merged_into"), text(x, "cost_origin").as_str()), (None, "capturado"), "{what}");
                for t in DATA {
                    let row = |d: &Dump, id: &str| d.of(t, id).map(|r| without(r, &["resource_id"]));
                    assert_eq!(row(after, &id), row(source, &sid), "{what}: {t}");
                }
                // La familia por su nombre, el proveedor solo si se eligió.
                assert_eq!(after.family(x), source.family(r), "{what}: la familia");
                if let Some((f, sub)) = source.family(r) {
                    families.insert((f.clone(), None));
                    families.insert((f, sub));
                }
                let takes = ["material", "equipo", "trabajo"].contains(&a.kind.as_str());
                let chosen = a.supplier.filter(|_| takes).map(|s| s.to_string());
                assert_eq!(col(x, "supplier_id"), chosen, "{what}: el proveedor");
                // La liga, solo de una biblioteca a una obra.
                let link = after.of("resource_origin", &id);
                match (from, links) {
                    (From::Library(name), true) => {
                        let o = link.unwrap_or_else(|| panic!("{what}: falta la liga"));
                        check_link(source, r, o, name, &what);
                    }
                    _ => assert!(link.is_none(), "{what}: no lleva liga"),
                }
                // Un solo registro inicial, con las monedas y fórmulas de aquí.
                let records = records(after, &id);
                if col(r, "cost_date").is_none() {
                    assert!(records.is_empty(), "{what}: sin precio no hay registro");
                } else {
                    assert_eq!(records.len(), 1, "{what}: un registro inicial");
                    let note = if matches!(from, From::Library(_)) && links { String::new() } else { note_of(from) };
                    check_record(after, x, records[0], None, "alta", &note, &what);
                }
                for t in ["resource_value", "quote_line"] {
                    assert!(after.of(t, &id).is_none(), "{what}: {t} no se copia");
                }
                let mine = |a: &&Row| col(a, "resource_id").as_deref() == Some(&id);
                assert!(!after.table("attachment").iter().any(|a| mine(&a)), "{what}: los adjuntos no se copian");
            }
            Expected::Price => {
                let (x, o) = (now[0], old[0]);
                let id = text(x, "id");
                touched.insert(id.clone());
                assert_eq!(PRICE.map(|c| col(x, c)), price_after(r, o, a.keep), "{what}: el precio");
                let skip: Vec<&str> = PRICE.into_iter().chain(["updated"]).collect();
                assert_eq!(without(x, &skip), without(o, &skip), "{what}: solo cambia el precio");
                for t in DATA.into_iter().chain(["resource_value"]) {
                    assert_eq!(after.of(t, &id), before.of(t, &id), "{what}: {t}");
                }
                // La liga se renueva si ya era de ese mismo recurso; si no, queda como estaba.
                let (was, is) = (before.of("resource_origin", &id), after.of("resource_origin", &id));
                let same = |o: &Row| {
                    links
                        && Some(text(o, "library_file_uid")) == source.meta("file_uid")
                        && col(o, "origin_uid") == col(r, "uid")
                };
                match (from, was) {
                    (From::Library(name), Some(o)) if same(o) => {
                        check_link(source, r, is.expect("sigue ligado"), name, &what);
                    }
                    _ => assert_eq!(is, was, "{what}: la liga no era de ese recurso"),
                }
                let (had, has) = (records(before, &id), records(after, &id));
                assert_eq!(has.len(), had.len() + 1, "{what}: un registro más");
                assert_eq!(&has[..had.len()], &had[..], "{what}: el historial no se reescribe");
                let (origin, note) = match from {
                    From::Library(n) => ("biblioteca", format!("Precio de la biblioteca «{n}»")),
                    From::Project(n) => ("captura", format!("Precio de la obra «{n}»")),
                };
                check_record(after, x, has[had.len()], Some(o), origin, &note, &what);
            }
        }
    }
    everything_else(before, after, &touched, &families, what);
}

fn records<'a>(d: &'a Dump, id: &str) -> Vec<&'a Row> {
    d.table("price_record").iter().filter(|r| text(r, "resource_id") == id).collect()
}

fn check_link(source: &Dump, r: &Row, o: &Row, name: &str, what: &str) {
    assert_eq!(col(o, "library_file_uid"), source.meta("file_uid"), "{what}: de qué biblioteca");
    assert_eq!(col(o, "origin_uid"), col(r, "uid"), "{what}: de qué recurso");
    assert_eq!(text(o, "library_name"), name, "{what}: el nombre");
    for (a, b) in [
        ("copied_cost_national", "cost_national"),
        ("copied_cost_foreign", "cost_foreign"),
        ("copied_price_date", "cost_date"),
    ] {
        assert_eq!(col(o, a), col(r, b), "{what}: {a}");
    }
}

/// Un registro del historial: lo que se capturó, con los parámetros del archivo que recibe.
fn check_record(d: &Dump, x: &Row, rec: &Row, previous: Option<&Row>, origin: &str, note: &str, what: &str) {
    for (a, b) in [("cost_national", "cost_national"), ("cost_foreign", "cost_foreign"), ("price_date", "cost_date")] {
        assert_eq!(col(rec, a), col(x, b), "{what}: el registro dice otro {a}");
        let prev = previous.and_then(|p| col(p, b));
        assert_eq!(col(rec, &format!("prev_{a}")), prev, "{what}: el precio anterior");
    }
    assert_eq!((text(rec, "origin").as_str(), text(rec, "note").as_str()), (origin, note), "{what}: de dónde salió");
    let factor = |role| d.currency(role).map(|r| text(r, "factor"));
    let raw = |role| d.currency(role).map(|r| text(r, "code"));
    assert_eq!(col(rec, "currency_obra"), raw("obra"), "{what}");
    assert_eq!(col(rec, "currency_national"), raw("nacional"), "{what}");
    assert_eq!(col(rec, "currency_foreign"), raw("extranjera"), "{what}");
    assert_eq!(col(rec, "factor_national"), factor("nacional"), "{what}");
    assert_eq!(col(rec, "factor_foreign"), factor("extranjera"), "{what}");
    // La fórmula propia del recurso o, si no tiene, la general de aquí (RN‑28).
    for part in ["national", "foreign"] {
        let key = if part == "national" { "nacional" } else { "extranjera" };
        let kind = text(x, "kind");
        let general = d.table("cost_formula").iter().find(|f| text(f, "kind") == kind && text(f, "part") == key);
        let own = text(x, &format!("formula_{part}"));
        let (formula, from) = match (own.is_empty(), general) {
            (false, _) => (own, "particular"),
            (true, Some(g)) => (text(g, "expression"), "general"),
            (true, None) => (String::new(), "ninguna"),
        };
        assert_eq!(text(rec, &format!("formula_{part}")), formula, "{what}: la fórmula");
        assert_eq!(text(rec, &format!("formula_{part}_source")), from, "{what}: de quién es la fórmula");
    }
    for i in 1..=6 {
        assert_eq!(col(rec, &format!("index{i}")), col(x, &format!("index{i}")), "{what}: índice {i}");
    }
    // El costo base, comprobado multiplicando.
    let (n, e) = (col(rec, "cost_national"), col(rec, "cost_foreign"));
    let (tn, te) = (text(rec, "factor_national"), text(rec, "factor_foreign"));
    let parts = [n.as_deref().map(|c| (c, tn.as_str())), e.as_deref().map(|c| (c, te.as_str()))];
    let base = text(rec, "base_cost");
    use super::calculo_aparte::{Round, base_cost};
    let right = [Round::Commercial, Round::Even, Round::Cut].into_iter().any(|how| base_cost(parts, &base, how));
    assert!(right, "{what}: el costo base {base} no sale de {parts:?}");
}

/// Nada más cambió: ni otro recurso, ni su historial, ni la hoja, ni los parámetros.
fn everything_else(
    before: &Dump,
    after: &Dump,
    touched: &BTreeSet<String>,
    families: &BTreeSet<(String, Option<String>)>,
    what: &str,
) {
    let tables: BTreeSet<&String> = before.0.keys().chain(after.0.keys()).collect();
    for t in tables {
        let (a, b) = (before.table(t), after.table(t));
        match t.as_str() {
            // Marcas y contadores del guardado.
            "app_meta" | "sqlite_sequence" => {
                let stable = |d: &Dump| ["file_uid", "file_kind", "format"].map(|k| d.meta(k));
                assert_eq!(stable(before), stable(after), "{what}: la identidad del archivo");
            }
            "resource" => {
                let rest = |rows: &[Row]| -> Vec<Row> {
                    rows.iter().filter(|r| !touched.contains(&text(r, "id"))).cloned().collect()
                };
                assert_eq!(rest(a), rest(b), "{what}: cambió otro recurso");
            }
            "family" => {
                assert!(a.iter().all(|f| b.contains(f)), "{what}: cambió una familia que ya estaba");
                let name = |f: &Row| {
                    let own = plain(&text(f, "name"));
                    match col(f, "parent_id") {
                        None => (own, None),
                        Some(p) => {
                            let p = b.iter().find(|x| text(x, "id") == p).unwrap();
                            (plain(&text(p, "name")), Some(own))
                        }
                    }
                };
                let new: Vec<_> = b.iter().filter(|f| !a.contains(f)).map(name).collect();
                assert!(new.iter().all(|n| families.contains(n)), "{what}: se creó una familia de más: {new:?}");
                let all: Vec<_> = b.iter().map(name).collect();
                assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), all.len(), "{what}: familias repetidas");
            }
            _ if b.first().or(a.first()).is_some_and(|r| r.contains_key("resource_id")) && t != "attachment" => {
                let rest = |rows: &[Row]| -> Vec<Row> {
                    rows.iter().filter(|r| !touched.contains(&text(r, "resource_id"))).cloned().collect()
                };
                assert_eq!(rest(a), rest(b), "{what}: cambió {t} de otro recurso");
            }
            _ => assert_eq!(a, b, "{what}: cambió la tabla {t}"),
        }
    }
}

// ---------------------------------------------------------------- comparar

/// Cada dato que se puede pasar por separado, con las columnas en que se guarda. La familia
/// y los datos del tipo van aparte.
const PARTS: [(&str, &[&str]); 14] = [
    ("Precio", &PRICE),
    ("Clave", &["code", "code_norm"]),
    ("Clave de usuario", &["user_code"]),
    ("Descripción", &["description"]),
    ("Unidad", &["unit", "percent_base"]),
    ("Subtipo", &["subkind"]),
    ("Compuesto", &["is_compound"]),
    ("Fecha del recurso", &["resource_date"]),
    ("Fórmula nacional", &["formula_national"]),
    ("Fórmula extranjera", &["formula_foreign"]),
    ("Índices", &["index1", "index2", "index3", "index4", "index5", "index6"]),
    ("Peso", &["weight_kg"]),
    ("Índice INEGI", &["inegi_index"]),
    ("Especificaciones", &["specs"]),
];

fn kind_data(d: &Dump, id: &str) -> Vec<Option<Row>> {
    DATA.iter().map(|t| d.of(t, id).map(|r| without(r, &["resource_id"]))).collect()
}

/// Los datos en que difieren un recurso del destino y uno del origen, por sus nombres.
pub fn differences(source: &Dump, target: &Dump, r: &Row, x: &Row) -> BTreeSet<String> {
    let same = |c: &[&str]| c.iter().all(|c| col(r, c) == col(x, c));
    let columns = PARTS.iter().filter(|(_, c)| !same(c)).map(|(n, _)| *n);
    let mut out: BTreeSet<String> = columns.map(str::to_string).collect();
    // El mismo número en otra moneda es otro precio.
    let other = |c: &str, role| col(r, c).is_some() && source.code(role) != target.code(role);
    let priced = col(r, "cost_date").is_some();
    if priced && source.code("nacional") != target.code("nacional") || other("cost_foreign", "extranjera") {
        out.insert("Precio".into());
    }
    if source.family(r) != target.family(x) {
        out.insert("Familia".into());
    }
    if kind_data(source, &text(r, "id")) != kind_data(target, &text(x, "id")) {
        out.insert("Datos del tipo".into());
    }
    out
}

/// Recursos del destino ligados a esa biblioteca, con el de allá si todavía está.
pub fn linked<'a>(source: &'a Dump, target: &'a Dump) -> Vec<(&'a Row, Option<&'a Row>)> {
    let uid = source.meta("file_uid");
    let mine = target.table("resource_origin").iter().filter(|o| Some(text(o, "library_file_uid")) == uid);
    let find = |d: &'a Dump, c: &str, v: &str| d.table("resource").iter().find(|r| text(r, c) == v);
    let mut out: Vec<_> = mine
        .map(|o| (find(target, "id", &text(o, "resource_id")).unwrap(), find(source, "uid", &text(o, "origin_uid"))))
        .filter(|(x, _)| text(x, "status") != "homologado")
        .collect();
    out.sort_by_key(|(x, _)| text(x, "id").parse::<u64>().unwrap());
    out
}

/// Lo que impide tomar el precio de `r`, sin contar las monedas: que no traiga ninguno o que
/// sea de otra unidad (D‑154 y D‑155).
pub fn no_price_from(r: &Row, x: &Row) -> bool {
    col(r, "cost_date").is_none() || plain(&text(x, "unit")) != plain(&text(r, "unit"))
}

/// Lo que se pide para un recurso que ya está en el destino.
pub struct Update {
    /// Su número en el destino y en el origen.
    pub id: String,
    pub from: String,
    /// Nombres de los datos que se pasan.
    pub data: BTreeSet<String>,
    pub keep: bool,
}

/// Compara el destino antes y después de pasar esos datos a esos recursos: cambió eso y nada
/// más.
pub fn verify_update(source: &Dump, before: &Dump, after: &Dump, asked: &[Update], from: &From, what: &str) {
    let row = |d: &Dump, id: &str| d.table("resource").iter().find(|r| text(r, "id") == id).cloned().unwrap();
    let mut touched = BTreeSet::new();
    let mut families = BTreeSet::new();
    for Update { id, from: sid, data, keep } in asked {
        let (r, old, x) = (row(source, sid), row(before, id), row(after, id));
        let what = format!("{what}, «{}»", text(&old, "code"));
        touched.insert(id.clone());
        let mut skip = vec!["updated", "family_id"];
        let priced = data.contains("Precio") && col(&r, "cost_date").is_some();
        for (name, columns) in PARTS {
            skip.extend(columns);
            if name == "Precio" && priced {
                assert_eq!(PRICE.map(|c| col(&x, c)), price_after(&r, &old, *keep), "{what}: el precio");
                continue;
            }
            for c in columns {
                let wanted = if data.contains(name) { &r } else { &old };
                assert_eq!(col(&x, c), col(wanted, c), "{what}: {c}");
            }
        }
        assert_eq!(without(&x, &skip), without(&old, &skip), "{what}: lo que no se elige");
        if data.contains("Familia") {
            assert_eq!(after.family(&x), source.family(&r), "{what}: la familia");
            if let Some((f, sub)) = source.family(&r) {
                families.insert((f.clone(), None));
                families.insert((f, sub));
            }
        } else {
            assert_eq!(col(&x, "family_id"), col(&old, "family_id"), "{what}: la familia no se eligió");
        }
        let wanted = if data.contains("Datos del tipo") { kind_data(source, sid) } else { kind_data(before, id) };
        assert_eq!(kind_data(after, id), wanted, "{what}: los datos del tipo");
        assert_eq!(after.of("resource_value", id), before.of("resource_value", id), "{what}");
        // La liga cambia solo si se tomó el precio: dice con cuál se comparará.
        let price = data.contains("Precio") && PRICE.iter().any(|c| col(&x, c) != col(&old, c));
        let (was, is) = (before.of("resource_origin", id), after.of("resource_origin", id));
        match from {
            From::Library(name) if price && was.is_some_and(|o| col(o, "origin_uid") == col(&r, "uid")) => {
                check_link(source, &r, is.expect("sigue ligado"), name, &what);
            }
            _ => assert_eq!(is, was, "{what}: la liga"),
        }
        let (had, has) = (records(before, id), records(after, id));
        assert_eq!(&has[..had.len()], &had[..], "{what}: el historial no se reescribe");
        if price {
            let (origin, note) = match from {
                From::Library(n) => ("biblioteca", format!("Precio de la biblioteca «{n}»")),
                From::Project(n) => ("captura", format!("Precio de la obra «{n}»")),
            };
            assert_eq!(has.len(), had.len() + 1, "{what}: un registro más");
            if col(&r, "cost_date").is_some() {
                check_record(after, &x, has[had.len()], Some(&old), origin, &note, &what);
            }
        } else {
            assert_eq!(has.len(), had.len(), "{what}: sin precio nuevo no hay registro");
        }
    }
    everything_else(before, after, &touched, &families, what);
}
