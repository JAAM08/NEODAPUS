//! Filtros por columna de la hoja de presupuesto y de las listas de recursos.
//!
//! Cada filtro compara una columna con un valor. Un renglón pasa si cumple
//! todos los filtros; los agrupadores que contienen renglones que pasan se
//! muestran como contexto (igual que el filtro de texto).

use std::collections::HashSet;
use std::str::FromStr;

use neodapus_domain::text::{MatchOptions, find_all, fold};
use neodapus_domain::{
    Budget, BudgetNode, BuiltinColumn, ColumnKey, FieldFormat, FieldValue, Money, NodeId, Percent, Quantity,
    ResourceColumn, ResourceField, ResourceFieldKind, SheetSettings,
};
use rust_decimal::Decimal;

use crate::budget_ops::{VisibleRow, visible_rows};
use crate::error::AppError;

/// Condición de un filtro.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterOp {
    Contains,
    NotContains,
    Equals,
    NotEquals,
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    Empty,
    NotEmpty,
    // En las listas de recursos (manual, pág. 70).
    StartsWith,
    EndsWith,
    Between,
}

impl FilterOp {
    pub const ALL: [FilterOp; 10] = [
        Self::Contains,
        Self::NotContains,
        Self::Equals,
        Self::NotEquals,
        Self::Greater,
        Self::GreaterOrEqual,
        Self::Less,
        Self::LessOrEqual,
        Self::Empty,
        Self::NotEmpty,
    ];
    /// Las de las listas de recursos.
    pub const LISTS: [FilterOp; 13] = [
        Self::Contains,
        Self::NotContains,
        Self::StartsWith,
        Self::EndsWith,
        Self::Equals,
        Self::NotEquals,
        Self::Greater,
        Self::GreaterOrEqual,
        Self::Less,
        Self::LessOrEqual,
        Self::Between,
        Self::Empty,
        Self::NotEmpty,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Contains => "contiene",
            Self::NotContains => "no contiene",
            Self::Equals => "es igual a",
            Self::NotEquals => "es distinto de",
            Self::Greater => "mayor que",
            Self::GreaterOrEqual => "mayor o igual que",
            Self::Less => "menor que",
            Self::LessOrEqual => "menor o igual que",
            Self::Empty => "está vacío",
            Self::NotEmpty => "no está vacío",
            Self::StartsWith => "comienza con",
            Self::EndsWith => "acaba con",
            Self::Between => "está entre",
        }
    }
    /// En la hoja de presupuesto un cero cuenta como vacío; en los costos de un recurso es
    /// un valor (RN‑08a).
    pub fn sheet_label(self) -> &'static str {
        if self == Self::Empty { "está vacío (o es cero)" } else { self.label() }
    }
    pub fn needs_value(self) -> bool {
        !matches!(self, Self::Empty | Self::NotEmpty)
    }
    pub fn is_numeric_only(self) -> bool {
        matches!(self, Self::Greater | Self::GreaterOrEqual | Self::Less | Self::LessOrEqual | Self::Between)
    }
    pub fn is_text_only(self) -> bool {
        matches!(self, Self::Contains | Self::NotContains | Self::StartsWith | Self::EndsWith)
    }
}

/// Filtro sobre una columna de la hoja.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ColumnFilter {
    pub column: ColumnKey,
    pub op: FilterOp,
    pub value: String,
}

/// Filtro sobre una columna de una lista de recursos.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ListFilter {
    pub column: ResourceColumn,
    pub op: FilterOp,
    pub value: String,
    /// El límite superior de «está entre».
    pub second: String,
}

impl ListFilter {
    fn is_date(&self, field: Option<&ResourceField>) -> bool {
        matches!(self.column, ResourceColumn::Date | ResourceColumn::PriceDate)
            || field.is_some_and(|f| f.kind == ResourceFieldKind::Date)
    }

    fn is_number(&self, field: Option<&ResourceField>) -> bool {
        use ResourceColumn as C;
        if field.is_some_and(|f| f.kind.is_numeric()) {
            return true;
        }
        matches!(
            self.column,
            C::NationalCost | C::ForeignCost | C::BaseCost | C::FinalCost | C::Index(_) | C::Documents
        )
    }

    /// Comprueba que los valores tengan sentido para la columna y la condición.
    /// `fields` son los campos personalizados del archivo.
    pub fn check(&self, fields: &[ResourceField]) -> Result<(), AppError> {
        let field = match self.column {
            ResourceColumn::Field(id) => fields.iter().find(|f| f.id == id),
            _ => None,
        };
        let percent = field.is_some_and(|f| f.format == FieldFormat::Percent);
        let values: &[&String] = match self.op {
            FilterOp::Between => &[&self.value, &self.second],
            op if op.needs_value() => &[&self.value],
            _ => &[],
        };
        for v in values {
            let v = v.trim();
            if v.is_empty() {
                return Err(AppError::Invalid(format!("escriba el valor para «{}»", self.op.label())));
            }
            if self.is_date(field) {
                crate::resources::parse_date(v).map_err(|e| AppError::Invalid(format!("«{v}»: {e}")))?;
            } else if self.is_number(field) && (read_number(v).is_none() || (v.contains('%') && !percent)) {
                return Err(AppError::Invalid(format!("«{v}» no es un número")));
            }
        }
        Ok(())
    }

    /// `true` si la celda cumple. `zero_is_empty`: en la hoja un cero cuenta como vacío;
    /// en los costos de un recurso es un valor (RN‑08a).
    pub fn matches(&self, cell: &CellValue, zero_is_empty: bool) -> bool {
        let empty = match cell {
            CellValue::None => true,
            CellValue::Text(t) => t.trim().is_empty(),
            CellValue::Number(n) => zero_is_empty && n.is_zero(),
            CellValue::Date(_) => false,
        };
        match (self.op, cell) {
            (FilterOp::Empty, _) => empty,
            (FilterOp::NotEmpty, _) => !empty,
            // El que no tiene el dato sí es distinto y sí es de los que no lo contienen, en
            // cualquier columna (decisión de Antonio, D‑128).
            (FilterOp::NotEquals | FilterOp::NotContains, CellValue::None) => true,
            (FilterOp::Between, CellValue::Number(n)) => {
                in_range(n, read_number(&self.value), read_number(&self.second))
            }
            (op, CellValue::Number(n)) => read_number(&self.value).is_some_and(|v| compares(op, n, &v)),
            (op, CellValue::Date(d)) => {
                let limit = |s: &str| crate::resources::parse_date(s.trim()).ok();
                if op == FilterOp::Between {
                    return in_range(d, limit(&self.value), limit(&self.second));
                }
                limit(&self.value).is_some_and(|v| compares(op, d, &v))
            }
            _ => compare_simple(self.op, &self.value, cell),
        }
    }
}

/// Un número, un importe con su signo de pesos o un porcentaje con el suyo.
fn read_number(text: &str) -> Option<Decimal> {
    let t = text.trim();
    if t.contains('%') {
        return Percent::from_str(t).map(|p| p.0).ok();
    }
    Money::from_str(t).map(|m| m.0).or_else(|_| Quantity::from_str(t).map(|q| q.0)).ok()
}

/// Entre los dos límites, incluidos; da igual en qué orden se escriban.
fn in_range<T: Ord>(v: &T, a: Option<T>, b: Option<T>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if ((&a).min(&b)..=(&a).max(&b)).contains(&v))
}

fn compares<T: Ord>(op: FilterOp, a: &T, b: &T) -> bool {
    match op {
        FilterOp::Equals => a == b,
        FilterOp::NotEquals => a != b,
        FilterOp::Greater => a > b,
        FilterOp::GreaterOrEqual => a >= b,
        FilterOp::Less => a < b,
        FilterOp::LessOrEqual => a <= b,
        _ => false,
    }
}

/// Valor de una celda para filtrar.
#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    Text(String),
    Number(Decimal),
    Date(chrono::NaiveDate),
    /// La columna no aplica al renglón (p. ej. la cantidad de un agrupador).
    None,
}

impl ColumnFilter {
    /// Comprueba que el valor tenga sentido para la condición.
    pub fn check(&self) -> Result<(), AppError> {
        if self.op.needs_value() && self.value.trim().is_empty() {
            return Err(AppError::Invalid(format!("escriba el valor para «{}»", self.op.label())));
        }
        if self.op.is_numeric_only() && Quantity::from_str(self.value.trim()).is_err() {
            return Err(AppError::Invalid(format!("«{}» no es un número", self.value.trim())));
        }
        Ok(())
    }

    /// `true` si la celda cumple el filtro. En la hoja un cero cuenta como vacío.
    pub fn matches(&self, cell: &CellValue) -> bool {
        let empty = match cell {
            CellValue::None => true,
            CellValue::Text(t) => t.trim().is_empty(),
            CellValue::Number(n) => n.is_zero(),
            CellValue::Date(_) => false,
        };
        match self.op {
            FilterOp::Empty => empty,
            FilterOp::NotEmpty => !empty,
            op => compare_simple(op, &self.value, cell),
        }
    }
}

/// Compara un texto o un número con un valor, sin distinguir mayúsculas ni acentos.
fn compare_simple(op: FilterOp, value: &str, cell: &CellValue) -> bool {
    let wanted = value.trim();
    match cell {
        CellValue::None | CellValue::Date(_) => false,
        CellValue::Text(t) => {
            let found = || !find_all(t, wanted, MatchOptions::default()).is_empty();
            let (t, w) = (fold(t.trim()), fold(wanted));
            match op {
                FilterOp::Contains => found(),
                FilterOp::NotContains => !found(),
                FilterOp::Equals => t == w,
                FilterOp::NotEquals => t != w,
                FilterOp::StartsWith => t.starts_with(&w),
                FilterOp::EndsWith => t.ends_with(&w),
                _ => false,
            }
        }
        CellValue::Number(n) => match op {
            FilterOp::Contains => n.normalize().to_string().contains(wanted),
            FilterOp::NotContains => !n.normalize().to_string().contains(wanted),
            _ => Quantity::from_str(wanted).is_ok_and(|v| compares(op, n, &v.0)),
        },
    }
}

/// Valor de la celda de una columna para un elemento. `amount` da el importe
/// calculado y `computed` el valor de los campos calculados.
pub fn cell_value(
    node: &BudgetNode,
    column: ColumnKey,
    sheet: &SheetSettings,
    amount: Decimal,
    computed: impl Fn(neodapus_domain::FieldId) -> Option<Decimal>,
) -> CellValue {
    let concept = !node.is_group();
    match column {
        ColumnKey::Builtin(b) => match b {
            BuiltinColumn::Code => CellValue::Text(node.code.clone()),
            BuiltinColumn::Description => CellValue::Text(node.description.clone()),
            BuiltinColumn::Unit if concept => CellValue::Text(node.unit.clone()),
            BuiltinColumn::Quantity if concept => CellValue::Number(node.quantity.0),
            BuiltinColumn::UnitPrice if concept => CellValue::Number(node.unit_price.0),
            BuiltinColumn::Amount => CellValue::Number(amount),
            BuiltinColumn::Origin if concept => CellValue::Text(node.price_origin.label().into()),
            BuiltinColumn::Kind => CellValue::Text(if concept { "concepto".into() } else { "agrupador".into() }),
            _ => CellValue::None,
        },
        ColumnKey::Custom(fid) => match sheet.field(fid) {
            Some(f) if f.kind.is_capturable() => match node.extra.get(&fid) {
                Some(FieldValue::Text(t)) => CellValue::Text(t.clone()),
                Some(FieldValue::Number(n)) => CellValue::Number(*n),
                None if f.kind.is_numeric() => CellValue::Number(Decimal::ZERO),
                None => CellValue::Text(String::new()),
            },
            Some(_) => computed(fid).map_or(CellValue::None, CellValue::Number),
            None => CellValue::None,
        },
    }
}

/// Renglones visibles con contraído, filtro de texto y filtros por columna.
/// `cell` da el valor de cada celda.
pub fn visible_rows_filtered(
    budget: &Budget,
    collapsed: &HashSet<NodeId>,
    text: &str,
    filters: &[ColumnFilter],
    cell: impl Fn(NodeId, ColumnKey) -> CellValue,
) -> Vec<VisibleRow> {
    if filters.is_empty() {
        return visible_rows(budget, collapsed, text);
    }
    // Primero el filtro de texto (sin contraer, para no perder coincidencias).
    let base = visible_rows(budget, &HashSet::new(), text);
    let text_hits: HashSet<NodeId> = base.iter().filter(|r| r.is_match).map(|r| r.id).collect();
    let mut keep = HashSet::new();
    let mut hits = HashSet::new();
    for id in budget.preorder() {
        if !text_hits.contains(&id) {
            continue;
        }
        if filters.iter().all(|f| f.matches(&cell(id, f.column))) {
            hits.insert(id);
            let mut cur = Some(id);
            while let Some(c) = cur {
                if !keep.insert(c) {
                    break;
                }
                cur = budget.get(c).and_then(|n| n.parent);
            }
        }
    }
    budget
        .preorder()
        .into_iter()
        .filter(|id| keep.contains(id))
        .map(|id| {
            let n = budget.get(id).expect("existe");
            VisibleRow {
                id,
                depth: budget.depth(id),
                kind: n.kind,
                has_children: !n.children().is_empty(),
                is_match: hits.contains(&id),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_domain::{Money, NodeKind};
    use rust_decimal_macros::dec;

    fn f(column: BuiltinColumn, op: FilterOp, value: &str) -> ColumnFilter {
        ColumnFilter { column: ColumnKey::Builtin(column), op, value: value.into() }
    }

    #[test]
    fn conditions() {
        let t = CellValue::Text("Tubo conduit 3/4\"".into());
        assert!(f(BuiltinColumn::Description, FilterOp::Contains, "CONDUIT").matches(&t));
        assert!(f(BuiltinColumn::Description, FilterOp::NotContains, "cable").matches(&t));
        let n = CellValue::Number(dec!(150));
        assert!(f(BuiltinColumn::UnitPrice, FilterOp::Greater, "100").matches(&n));
        assert!(!f(BuiltinColumn::UnitPrice, FilterOp::Less, "1,000").matches(&CellValue::Number(dec!(1000))));
        assert!(f(BuiltinColumn::Quantity, FilterOp::Empty, "").matches(&CellValue::Number(Decimal::ZERO)));
        assert!(f(BuiltinColumn::Unit, FilterOp::NotEmpty, "").matches(&CellValue::Text("m".into())));
        assert!(!f(BuiltinColumn::Unit, FilterOp::Equals, "m").matches(&CellValue::None));
        assert!(f(BuiltinColumn::Quantity, FilterOp::Greater, "x").check().is_err());
        assert!(f(BuiltinColumn::Code, FilterOp::Contains, " ").check().is_err());
    }

    /// El signo de por ciento solo vale en un campo que es un porcentaje.
    #[test]
    fn a_percent_sign_is_only_for_percentages() {
        let field = |id, format| ResourceField {
            id,
            format,
            ..ResourceField::new(None, format!("Campo {id}"), ResourceFieldKind::Number)
        };
        let fields = [field(1, FieldFormat::Percent), field(2, FieldFormat::Plain)];
        let check = |id, value: &str| {
            let column = ResourceColumn::Field(id);
            ListFilter { column, op: FilterOp::Greater, value: value.into(), second: String::new() }.check(&fields)
        };
        assert!(check(1, "12.5 %").is_ok() && check(1, "12.5").is_ok() && check(2, "12.5").is_ok());
        assert!(check(2, "12.5 %").is_err());
    }

    #[test]
    fn rows_keep_ancestors_as_context() {
        let mut b = Budget::new();
        let g = b.insert(None, None, BudgetNode::group("01", "Cap")).unwrap();
        let c1 =
            b.insert(Some(g), None, BudgetNode::concept("a", "x", "m", Quantity(dec!(1)), Money(dec!(50)))).unwrap();
        let _c2 =
            b.insert(Some(g), None, BudgetNode::concept("b", "y", "m", Quantity(dec!(1)), Money(dec!(500)))).unwrap();
        let sheet = SheetSettings::default();
        let filters = [f(BuiltinColumn::UnitPrice, FilterOp::Less, "100")];
        let rows = visible_rows_filtered(&b, &[g].into(), "", &filters, |id, col| {
            cell_value(b.get(id).unwrap(), col, &sheet, Decimal::ZERO, |_| None)
        });
        assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), vec![g, c1]);
        assert!(!rows[0].is_match && rows[1].is_match);
        assert_eq!(rows[0].kind, NodeKind::Group);
    }
}
