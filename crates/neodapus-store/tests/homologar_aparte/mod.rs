//! Segundo cálculo de las homologaciones, hecho aparte (precisión 4 de `PLAN_M1.2.7.md`).
//!
//! No usa ninguna función del programa: lee el archivo guardado con SQL, como texto, y hace
//! sus propias cuentas de costo base, costo final y costo directo a partir de lo que dice el
//! diseño (§4.3, RN‑15, RN‑22, RN‑23 y D-007). Después compara **todas** las tablas antes y
//! después: lo que no se permite cambiar tiene que quedar letra por letra igual.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rusqlite::{Connection, OpenFlags, types::ValueRef};
use rust_decimal::{Decimal, RoundingStrategy as Way};

pub type Row = BTreeMap<String, Option<String>>;

/// Un archivo guardado, como texto.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File(pub BTreeMap<String, Vec<Row>>);

pub fn cell(r: &Row, name: &str) -> Option<String> {
    r.get(name).unwrap_or_else(|| panic!("no hay columna {name}")).clone()
}
pub fn text(r: &Row, name: &str) -> String {
    cell(r, name).unwrap_or_default()
}
fn number(r: &Row, name: &str) -> Option<Decimal> {
    cell(r, name).map(|t| t.parse().unwrap_or_else(|_| panic!("{name}: «{t}» no es un número")))
}

/// Minúsculas, sin acentos y con un solo espacio: RN‑03, escrita aquí para lo que usan
/// estas pruebas.
pub fn plain(s: &str) -> String {
    let lower = s.to_lowercase();
    let bare: String = lower
        .chars()
        .map(|c| match c {
            'á' | 'à' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c => c,
        })
        .collect();
    bare.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl File {
    pub fn read(path: &Path) -> Self {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let sql = "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name";
        let names: Vec<String> =
            conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        let mut out = BTreeMap::new();
        for name in names {
            let mut q = conn.prepare(&format!("SELECT * FROM {name} ORDER BY 1, 2")).unwrap();
            let columns: Vec<String> = q.column_names().map(str::to_string).collect();
            let mut rows = q.query([]).unwrap();
            let mut all = Vec::new();
            while let Some(r) = rows.next().unwrap() {
                let one = |i| match r.get_ref(i).unwrap() {
                    ValueRef::Null => None,
                    ValueRef::Integer(n) => Some(n.to_string()),
                    ValueRef::Real(x) => panic!("{name}: número de punto flotante ({x})"),
                    ValueRef::Text(t) => Some(String::from_utf8(t.to_vec()).unwrap()),
                    ValueRef::Blob(b) => Some(format!("{b:?}")),
                };
                all.push(columns.iter().cloned().enumerate().map(|(i, c)| (c, one(i))).collect());
            }
            out.insert(name, all);
        }
        Self(out)
    }

    pub fn table(&self, name: &str) -> &[Row] {
        self.0.get(name).map_or(&[], Vec::as_slice)
    }

    pub fn resource(&self, id: u64) -> &Row {
        let id = Some(id.to_string());
        self.table("resource").iter().find(|r| r["id"] == id).expect("el recurso está en el archivo")
    }

    fn strategy(&self) -> Way {
        match self.table("project").first().map(|p| text(p, "rounding_strategy")).as_deref() {
            None | Some("half_away_from_zero") => Way::MidpointAwayFromZero,
            Some("half_even") => Way::MidpointNearestEven,
            Some("truncate") => Way::ToZero,
            Some(x) => panic!("criterio de redondeo «{x}»"),
        }
    }

    /// Costo base y costo final de un recurso, en la moneda de la obra. `None` si no tiene
    /// precio; el final es un error si su fórmula no se puede calcular.
    pub fn costs(&self, r: &Row) -> Option<(Decimal, Result<Decimal, String>)> {
        let factor = |role: &str| {
            let row = self.table("currency").iter().find(|c| text(c, "role") == role);
            row.and_then(|c| number(c, "factor"))
        };
        let (cn, ce) = (number(r, "cost_national"), number(r, "cost_foreign"));
        if cell(r, "cost_date").is_none() {
            assert_eq!((cn, ce), (None, None), "costo sin fecha");
            return None;
        }
        let bn = cn.map(|c| c / factor("nacional").expect("moneda nacional"));
        let be = ce.map(|c| c / factor("extranjera").expect("moneda extranjera"));
        let formula = |own: &str, part: &str| {
            let own = text(r, own);
            if !own.is_empty() {
                return own;
            }
            let general = self.table("cost_formula").iter();
            let mut general = general.filter(|f| text(f, "kind") == text(r, "kind") && text(f, "part") == part);
            general.next().map(|f| text(f, "expression")).unwrap_or_default()
        };
        let index = |i: u8| number(r, &format!("index{i}"));
        let run = |f: String, cost: Option<Decimal>, names: &[u8], foreign: bool| -> Result<Decimal, String> {
            let Some(cost) = cost else { return Ok(Decimal::ZERO) };
            if f.trim().is_empty() {
                return Ok(cost);
            }
            let look = |w: &str| match w {
                "costo" => Ok(cost),
                "costo_nacional" if foreign => Ok(bn.unwrap_or_default()),
                w => names
                    .iter()
                    .find(|i| w == format!("indice{i}"))
                    .ok_or(format!("«{w}» no existe"))
                    .and_then(|i| index(*i).ok_or(format!("indice{i} sin dato"))),
            };
            let v = Reader { left: tokens(&f)?, look: &look }.whole()?;
            if v < Decimal::ZERO { Err("negativo".into()) } else { Ok(v) }
        };
        let fin = run(formula("formula_national", "nacional"), bn, &[1, 2, 3], false)
            .and_then(|a| Ok(a + run(formula("formula_foreign", "extranjera"), be, &[4, 5, 6], true)?));
        let way = self.strategy();
        let round = |x: Decimal| x.round_dp_with_strategy(12, way);
        Some((round(bn.unwrap_or_default() + be.unwrap_or_default()), fin.map(round)))
    }

    /// Costo directo del presupuesto: cada concepto es cantidad por precio, redondeados
    /// antes de multiplicar, y el importe a centavos (D-007). Sin cantidades en agrupadores.
    pub fn direct_cost(&self) -> Decimal {
        let Some(p) = self.table("project").first() else { return Decimal::ZERO };
        assert_eq!(text(p, "group_quantities"), "0");
        let digits = |c: &str| text(p, c).parse::<u32>().unwrap();
        let (q, u, a) = (digits("quantity_decimals"), digits("unit_price_decimals"), digits("amount_decimals"));
        let way = self.strategy();
        let concepts = self.table("budget_node").iter().filter(|n| text(n, "kind") == "concepto");
        concepts
            .map(|n| {
                let quantity = number(n, "quantity").unwrap().round_dp_with_strategy(q, way);
                let price = number(n, "unit_price").unwrap().round_dp_with_strategy(u, way);
                (quantity * price).round_dp_with_strategy(a, way)
            })
            .sum()
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(Decimal),
    Word(String),
    Sign(char),
}

fn tokens(s: &str) -> Result<Vec<Token>, String> {
    let (mut out, c) = (Vec::new(), s.to_lowercase().chars().collect::<Vec<_>>());
    let mut i = 0;
    while i < c.len() {
        let start = i;
        if c[i].is_whitespace() {
            i += 1;
        } else if c[i].is_ascii_digit() || c[i] == '.' {
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                i += 1;
            }
            let t: String = c[start..i].iter().collect();
            out.push(Token::Number(t.parse().map_err(|_| format!("«{t}»"))?));
        } else if c[i].is_alphabetic() {
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            out.push(Token::Word(c[start..i].iter().collect()));
        } else {
            out.push(Token::Sign(c[i]));
            i += 1;
        }
    }
    out.reverse();
    Ok(out)
}

/// Lector de fórmulas propio: suma, resta, producto, división, paréntesis, `max` y `min`.
struct Reader<'a> {
    /// Al revés: el siguiente es el último.
    left: Vec<Token>,
    look: &'a dyn Fn(&str) -> Result<Decimal, String>,
}

impl Reader<'_> {
    fn whole(mut self) -> Result<Decimal, String> {
        let v = self.sum()?;
        if self.left.is_empty() { Ok(v) } else { Err("sobra texto".into()) }
    }
    fn takes(&mut self, sign: char) -> bool {
        let yes = self.left.last() == Some(&Token::Sign(sign));
        if yes {
            self.left.pop();
        }
        yes
    }
    fn sum(&mut self) -> Result<Decimal, String> {
        let mut v = self.product()?;
        loop {
            if self.takes('+') {
                v += self.product()?;
            } else if self.takes('-') {
                v -= self.product()?;
            } else {
                return Ok(v);
            }
        }
    }
    fn product(&mut self) -> Result<Decimal, String> {
        let mut v = self.value()?;
        loop {
            if self.takes('*') {
                v *= self.value()?;
            } else if self.takes('/') {
                v = v.checked_div(self.value()?).ok_or("entre cero")?;
            } else {
                return Ok(v);
            }
        }
    }
    fn value(&mut self) -> Result<Decimal, String> {
        match self.left.pop() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::Sign('-')) => Ok(-self.value()?),
            Some(Token::Sign('(')) => {
                let v = self.sum()?;
                if self.takes(')') { Ok(v) } else { Err("falta )".into()) }
            }
            Some(Token::Word(w)) if self.takes('(') => {
                let mut v = self.sum()?;
                while self.takes(',') {
                    let x = self.sum()?;
                    v = match w.as_str() {
                        "max" => v.max(x),
                        "min" => v.min(x),
                        _ => return Err(format!("función «{w}»")),
                    };
                }
                if self.takes(')') { Ok(v) } else { Err("falta )".into()) }
            }
            Some(Token::Word(w)) => (self.look)(&w),
            other => Err(format!("{other:?}")),
        }
    }
}

/// Lo que cambió entre dos archivos y no debía. Homologar, revertir, deshacer y rehacer solo
/// pueden cambiar el estado, a quién apunta y la hora de actualización de `touched`, y los
/// registros de homologación. Cancelar no puede cambiar nada: `touched` vacío.
pub fn faults(before: &File, after: &File, touched: &BTreeSet<u64>) -> Vec<String> {
    let mut out = Vec::new();
    let names: BTreeSet<_> = before.0.keys().chain(after.0.keys()).collect();
    for name in names {
        match name.as_str() {
            "merge_record" | "merge_source" if !touched.is_empty() => {
                // Lo ya escrito se conserva: a un registro solo se le anota su reversión.
                for x in before.table(name) {
                    let key = |r: &Row| match name.as_str() {
                        "merge_record" => (cell(r, "id"), None),
                        _ => (cell(r, "merge_id"), cell(r, "source_id")),
                    };
                    let Some(y) = after.table(name).iter().find(|y| key(y) == key(x)) else {
                        out.push(format!("{name}: se perdió {:?}", key(x)));
                        continue;
                    };
                    for (column, was) in x {
                        let marked = column == "reverted_at" && was.is_none();
                        if !marked && y.get(column) != Some(was) {
                            out.push(format!("{name}.{column}: {was:?} → {:?}", y.get(column)));
                        }
                    }
                }
                continue;
            }
            "app_meta" => {
                let keys = |f: &File| -> BTreeMap<String, Option<String>> {
                    f.table(name).iter().map(|r| (text(r, "key"), cell(r, "value"))).collect()
                };
                let (a, b) = (keys(before), keys(after));
                // Las copias que hacen las pruebas son otro archivo, con su propia identidad.
                let volatile = ["save_token", "file_uid", "next_merge_id"];
                for k in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                    if a.get(k) != b.get(k) && !volatile.contains(&k.as_str()) {
                        out.push(format!("app_meta {k}: {:?} → {:?}", a.get(k), b.get(k)));
                    }
                }
                continue;
            }
            _ => {}
        }
        let (a, b) = (before.table(name), after.table(name));
        if a.len() != b.len() {
            out.push(format!("{name}: {} renglones → {}", a.len(), b.len()));
            continue;
        }
        for (x, y) in a.iter().zip(b) {
            for (column, was) in x {
                let own = name == "resource" && touched.iter().any(|t| x["id"] == Some(t.to_string()));
                let free = own && ["status", "merged_into", "updated"].contains(&column.as_str());
                if !free && y.get(column) != Some(was) {
                    out.push(format!("{name}.{column}: {was:?} → {:?}", y.get(column)));
                }
            }
        }
    }
    // Y las cuentas, hechas otra vez con cada archivo.
    for (x, y) in before.table("resource").iter().zip(after.table("resource")) {
        if before.costs(x) != after.costs(y) {
            out.push(format!("costo de «{}»: {:?} → {:?}", text(x, "code"), before.costs(x), after.costs(y)));
        }
    }
    if before.direct_cost() != after.direct_cost() {
        out.push(format!("costo directo: {} → {}", before.direct_cost(), after.direct_cost()));
    }
    out
}

/// Cambia un dato de un archivo leído, como lo haría un programa equivocado.
pub fn spoil(f: &File, table: &str, row: usize, column: &str, value: Option<&str>) -> File {
    let mut f = f.clone();
    let cell = f.0.get_mut(table).unwrap()[row].get_mut(column).unwrap_or_else(|| panic!("{table}.{column}"));
    assert_ne!(cell.as_deref(), value, "{table}.{column}: el error no cambia nada");
    *cell = value.map(str::to_string);
    f
}

/// Quién sustituye a quién según el archivo, y que no haya cadenas ni unidades o
/// naturalezas mezcladas.
pub fn links(f: &File) -> BTreeMap<u64, u64> {
    let id = |t: Option<String>| t.map(|x| x.parse::<u64>().unwrap());
    let mut out = BTreeMap::new();
    for r in f.table("resource") {
        let (own, to) = (id(cell(r, "id")).unwrap(), id(cell(r, "merged_into")));
        assert_eq!(text(r, "status") == "homologado", to.is_some(), "estado y destino de {own}");
        let Some(to) = to else { continue };
        let t = f.resource(to);
        assert_ne!(text(t, "status"), "homologado", "cadena: {own} → {to}");
        assert_eq!(text(t, "kind"), text(r, "kind"));
        assert_eq!(plain(&text(t, "unit")), plain(&text(r, "unit")), "{own} → {to}");
        out.insert(own, to);
    }
    // Cada sustituido está en un registro vigente, y solo en uno.
    let mut live = BTreeMap::new();
    for m in f.table("merge_record").iter().filter(|m| m["reverted_at"].is_none()) {
        for s in f.table("merge_source").iter().filter(|s| s["merge_id"] == m["id"]) {
            let twice = live.insert(id(cell(s, "source_id")).unwrap(), id(cell(m, "target_id")).unwrap());
            assert_eq!(twice, None, "dos registros vigentes del mismo sustituido");
        }
    }
    assert_eq!(live, out, "los registros vigentes y los estados no dicen lo mismo");
    out
}
