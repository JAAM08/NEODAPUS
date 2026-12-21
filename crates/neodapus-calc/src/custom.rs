//! Valores de los campos calculados (fórmulas) de la hoja.

use std::collections::HashMap;

use neodapus_domain::text::fold;
use neodapus_domain::{
    Budget, CustomField, CustomFieldKind, FieldId, FieldValue, NodeId, NodeKind, RoundingPolicy, SheetSettings,
};
use rust_decimal::Decimal;

use crate::amounts::BudgetTotals;
use crate::formula::{BuiltinRef, Formula, FormulaError, Ref};

/// Revisa las fórmulas de la hoja: sintaxis y que cada campo citado exista,
/// sea numérico y no sea otro campo calculado (así no hay ciclos).
/// Devuelve un mensaje por problema, con el nombre del campo.
pub fn formula_problems(sheet: &SheetSettings) -> Vec<String> {
    let mut out = Vec::new();
    for f in &sheet.fields {
        if let CustomFieldKind::Formula { expression, .. } = &f.kind
            && let Err(e) = check_formula(sheet, expression)
        {
            out.push(format!("«{}»: {e}", f.name));
        }
    }
    out
}

/// Comprueba una fórmula contra los campos de la hoja.
pub fn check_formula(sheet: &SheetSettings, expression: &str) -> Result<Formula, FormulaError> {
    let formula = Formula::parse(expression)?;
    for r in formula.references() {
        if let Ref::Field(name) = r {
            match sheet.field_by_name(&name) {
                None => return Err(FormulaError::Reference(format!("no existe el campo «{name}»"))),
                Some(cf) => match cf.kind {
                    CustomFieldKind::Text => {
                        return Err(FormulaError::Reference(format!("«{name}» es un campo de texto")));
                    }
                    CustomFieldKind::Formula { .. } => {
                        return Err(FormulaError::Reference(format!(
                            "«{name}» es un campo calculado; una fórmula solo puede usar campos capturados"
                        )));
                    }
                    CustomFieldKind::Number { .. } => {}
                },
            }
        }
    }
    Ok(formula)
}

/// Resultado de un campo calculado en un renglón.
pub type CellResult = Result<Decimal, String>;

/// Valores calculados de todos los campos con fórmula.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomValues {
    values: HashMap<(NodeId, FieldId), CellResult>,
}

impl CustomValues {
    pub fn get(&self, node: NodeId, field: FieldId) -> Option<&CellResult> {
        self.values.get(&(node, field))
    }

    /// Calcula todos los campos con fórmula. Los conceptos usan su cantidad y
    /// precio redondeados y su importe; los agrupadores suman a sus hijos si el
    /// campo lo pide.
    pub fn compute(budget: &Budget, sheet: &SheetSettings, totals: &BudgetTotals, policy: &RoundingPolicy) -> Self {
        let mut out = Self::default();
        for field in &sheet.fields {
            let CustomFieldKind::Formula { expression, decimals, sum_in_groups } = &field.kind else { continue };
            let formula = check_formula(sheet, expression).map_err(|e| e.to_string());
            for root in budget.roots() {
                out.visit(budget, sheet, totals, policy, field, &formula, *decimals, *sum_in_groups, *root);
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn visit(
        &mut self,
        budget: &Budget,
        sheet: &SheetSettings,
        totals: &BudgetTotals,
        policy: &RoundingPolicy,
        field: &CustomField,
        formula: &Result<Formula, String>,
        decimals: u32,
        sum_in_groups: bool,
        id: NodeId,
    ) -> Option<CellResult> {
        let node = budget.get(id)?;
        let result = match node.kind {
            NodeKind::Concept => {
                let r = match formula {
                    Err(e) => Err(e.clone()),
                    Ok(f) => f
                        .eval(&|r| match r {
                            Ref::Builtin(BuiltinRef::Quantity) => {
                                Ok(node.quantity.round(policy.quantity_decimals, policy.strategy).0)
                            }
                            Ref::Builtin(BuiltinRef::UnitPrice) => {
                                Ok(node.unit_price.round(policy.unit_price_decimals, policy.strategy).0)
                            }
                            Ref::Builtin(BuiltinRef::Amount) => Ok(totals.amount(id).0),
                            Ref::Field(name) => {
                                let cf = sheet
                                    .field_by_name(name)
                                    .ok_or_else(|| FormulaError::Reference(format!("no existe el campo «{name}»")))?;
                                match node.extra.get(&cf.id) {
                                    Some(FieldValue::Number(n)) => Ok(*n),
                                    None => Ok(Decimal::ZERO),
                                    Some(FieldValue::Text(_)) => {
                                        Err(FormulaError::Reference(format!("«{name}» tiene texto en este renglón")))
                                    }
                                }
                            }
                        })
                        .map_err(|e| e.to_string()),
                };
                Some(r.map(|v| round(v, decimals, policy)))
            }
            NodeKind::Group => {
                let mut sum: Option<CellResult> = Some(Ok(Decimal::ZERO));
                for child in node.children() {
                    let child_value =
                        self.visit(budget, sheet, totals, policy, field, formula, decimals, sum_in_groups, *child);
                    if let (Some(Ok(acc)), Some(Ok(v))) = (&sum, &child_value) {
                        sum = Some(acc.checked_add(*v).ok_or_else(|| FormulaError::Overflow.to_string()));
                    } else if matches!(child_value, Some(Err(_))) {
                        sum = Some(Err("hay un error en un renglón de este agrupador".into()));
                    }
                }
                // Un agrupador con cantidad multiplica también sus campos
                // sumados (p. ej. «Peso total» de una casa tipo × 20).
                let sum = match (sum, totals.group_multiplier(id)) {
                    (Some(Ok(v)), Some(q)) => Some(
                        v.checked_mul(q.0)
                            .map(|x| round(x, decimals, policy))
                            .ok_or_else(|| FormulaError::Overflow.to_string()),
                    ),
                    (s, _) => s,
                };
                if sum_in_groups { sum } else { None }
            }
        };
        if let Some(r) = &result
            && (node.kind == NodeKind::Concept || sum_in_groups)
        {
            self.values.insert((id, field.id), r.clone());
        }
        result
    }
}

fn round(v: Decimal, decimals: u32, policy: &RoundingPolicy) -> Decimal {
    neodapus_domain::Money(v).round(decimals, policy.strategy).0
}

/// Comparación de nombres sin mayúsculas ni acentos (para la interfaz).
pub fn same_name(a: &str, b: &str) -> bool {
    fold(a.trim()) == fold(b.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_domain::{BudgetNode, ColumnKey, ColumnSpec, Money, Quantity};
    use rust_decimal_macros::dec;

    fn sheet_with(fields: Vec<CustomField>) -> SheetSettings {
        let mut s = SheetSettings::default();
        for f in &fields {
            s.columns.push(ColumnSpec { key: ColumnKey::Custom(f.id), visible: true, width: None });
        }
        s.next_field_id = fields.iter().map(|f| f.id.0).max().unwrap_or(0) + 1;
        s.fields = fields;
        s.check().unwrap();
        s
    }

    fn peso() -> CustomField {
        CustomField { id: FieldId(1), name: "Peso kg".into(), kind: CustomFieldKind::Number { decimals: 3 } }
    }
    fn total_peso(sum: bool) -> CustomField {
        CustomField {
            id: FieldId(2),
            name: "Peso total".into(),
            kind: CustomFieldKind::Formula {
                expression: "cantidad * [peso kg]".into(),
                decimals: 2,
                sum_in_groups: sum,
            },
        }
    }

    #[test]
    fn formulas_compute_per_concept_and_sum_in_groups() {
        let sheet = sheet_with(vec![peso(), total_peso(true)]);
        let mut b = Budget::new();
        let g = b.insert(None, None, BudgetNode::group("01", "g")).unwrap();
        let c1 =
            b.insert(Some(g), None, BudgetNode::concept("a", "a", "m", Quantity(dec!(10)), Money(dec!(1)))).unwrap();
        let c2 =
            b.insert(Some(g), None, BudgetNode::concept("b", "b", "m", Quantity(dec!(3)), Money(dec!(1)))).unwrap();
        b.set_extra(c1, FieldId(1), Some(FieldValue::Number(dec!(1.234)))).unwrap();
        let policy = RoundingPolicy::default();
        let totals = BudgetTotals::compute(&b, &policy);
        let v = CustomValues::compute(&b, &sheet, &totals, &policy);
        assert_eq!(v.get(c1, FieldId(2)), Some(&Ok(dec!(12.34))));
        assert_eq!(v.get(c2, FieldId(2)), Some(&Ok(dec!(0))), "sin valor cuenta como cero");
        assert_eq!(v.get(g, FieldId(2)), Some(&Ok(dec!(12.34))));
        let no_sum = sheet_with(vec![peso(), total_peso(false)]);
        assert_eq!(CustomValues::compute(&b, &no_sum, &totals, &policy).get(g, FieldId(2)), None);
    }

    #[test]
    fn summed_formulas_follow_the_group_quantity() {
        let sheet = sheet_with(vec![peso(), total_peso(true)]);
        let mut b = Budget::new();
        let g = b.insert(None, None, BudgetNode::group("01", "g")).unwrap();
        let c =
            b.insert(Some(g), None, BudgetNode::concept("a", "a", "m", Quantity(dec!(10)), Money(dec!(1)))).unwrap();
        b.set_extra(c, FieldId(1), Some(FieldValue::Number(dec!(2)))).unwrap(); // 10 × 2 = 20
        let on = RoundingPolicy { group_quantities: true, ..Default::default() };
        let at = |b: &Budget, p: &RoundingPolicy| {
            let t = BudgetTotals::compute(b, p);
            let v = CustomValues::compute(b, &sheet, &t, p);
            (v.get(g, FieldId(2)).cloned(), v.get(c, FieldId(2)).cloned())
        };
        // Sin capturar: una unidad.
        assert_eq!(at(&b, &on), (Some(Ok(dec!(20))), Some(Ok(dec!(20)))));
        // Cero explícito: el agrupador suma cero; el concepto conserva su valor.
        b.set_field(g, neodapus_domain::NodeField::Quantity, neodapus_domain::NodeValue::Quantity(Quantity::ZERO))
            .unwrap();
        assert_eq!(at(&b, &on), (Some(Ok(dec!(0))), Some(Ok(dec!(20)))));
        b.set_field(g, neodapus_domain::NodeField::Quantity, neodapus_domain::NodeValue::Quantity(Quantity(dec!(3))))
            .unwrap();
        assert_eq!(at(&b, &on), (Some(Ok(dec!(60))), Some(Ok(dec!(20)))));
        // Con la opción apagada no se multiplica.
        assert_eq!(at(&b, &RoundingPolicy::default()).0, Some(Ok(dec!(20))));
    }

    #[test]
    fn problems_are_reported_by_field() {
        let mut bad = total_peso(true);
        bad.kind =
            CustomFieldKind::Formula { expression: "[Peso total] * 2".into(), decimals: 2, sum_in_groups: false };
        let sheet = sheet_with(vec![peso(), bad]);
        let p = formula_problems(&sheet);
        assert_eq!(p.len(), 1);
        assert!(p[0].contains("campo calculado"), "{p:?}");
        let mut b = Budget::new();
        let c = b.insert(None, None, BudgetNode::concept("a", "a", "m", Quantity(dec!(1)), Money(dec!(1)))).unwrap();
        let policy = RoundingPolicy::default();
        let v = CustomValues::compute(&b, &sheet, &BudgetTotals::compute(&b, &policy), &policy);
        assert!(v.get(c, FieldId(2)).unwrap().is_err());
    }
}
