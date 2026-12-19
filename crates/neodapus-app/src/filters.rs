//! Filtros por columna de la hoja de presupuesto.
//!
//! Cada filtro compara una columna con un valor. Un renglón pasa si cumple
//! todos los filtros; los agrupadores que contienen renglones que pasan se
//! muestran como contexto (igual que el filtro de texto).

use std::collections::HashSet;
use std::str::FromStr;

use neodapus_domain::text::{MatchOptions, find_all};
use neodapus_domain::{Budget, BudgetNode, BuiltinColumn, ColumnKey, FieldValue, NodeId, Quantity, SheetSettings};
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
            Self::Empty => "está vacío (o es cero)",
            Self::NotEmpty => "no está vacío",
        }
    }
    pub fn needs_value(self) -> bool {
        !matches!(self, Self::Empty | Self::NotEmpty)
    }
    pub fn is_numeric_only(self) -> bool {
        matches!(self, Self::Greater | Self::GreaterOrEqual | Self::Less | Self::LessOrEqual)
    }
}

/// Filtro sobre una columna.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ColumnFilter {
    pub column: ColumnKey,
    pub op: FilterOp,
    pub value: String,
}

/// Valor de una celda para filtrar.
#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    Text(String),
    Number(Decimal),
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

    /// `true` si la celda cumple el filtro.
    pub fn matches(&self, cell: &CellValue) -> bool {
        let opts = MatchOptions::default();
        let wanted = self.value.trim();
        let number = Quantity::from_str(wanted).ok().map(|q| q.0);
        match (self.op, cell) {
            (FilterOp::Empty, CellValue::None) => true,
            (FilterOp::Empty, CellValue::Text(t)) => t.trim().is_empty(),
            (FilterOp::Empty, CellValue::Number(n)) => n.is_zero(),
            (FilterOp::NotEmpty, c) => !Self { op: FilterOp::Empty, ..self.clone() }.matches(c),
            (_, CellValue::None) => false,
            (FilterOp::Contains, CellValue::Text(t)) => !find_all(t, wanted, opts).is_empty(),
            (FilterOp::NotContains, CellValue::Text(t)) => find_all(t, wanted, opts).is_empty(),
            (FilterOp::Equals, CellValue::Text(t)) => {
                neodapus_domain::text::fold(t.trim()) == neodapus_domain::text::fold(wanted)
            }
            (FilterOp::NotEquals, CellValue::Text(t)) => {
                neodapus_domain::text::fold(t.trim()) != neodapus_domain::text::fold(wanted)
            }
            (FilterOp::Contains, CellValue::Number(n)) => n.normalize().to_string().contains(wanted),
            (FilterOp::NotContains, CellValue::Number(n)) => !n.normalize().to_string().contains(wanted),
            (op, CellValue::Number(n)) => match number {
                None => false,
                Some(v) => match op {
                    FilterOp::Equals => *n == v,
                    FilterOp::NotEquals => *n != v,
                    FilterOp::Greater => *n > v,
                    FilterOp::GreaterOrEqual => *n >= v,
                    FilterOp::Less => *n < v,
                    FilterOp::LessOrEqual => *n <= v,
                    _ => false,
                },
            },
            (_, CellValue::Text(_)) => false,
        }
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
