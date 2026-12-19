//! Importes de conceptos y totales jerárquicos del presupuesto.
//!
//! Criterio propio (bitácora D-007): la cantidad y el precio unitario se
//! redondean a los decimales configurados antes de multiplicar, y el importe se
//! redondea a `amount_decimals`. El total de un agrupador es la suma de los
//! importes ya redondeados de sus hijos; así cada subtotal impreso cuadra con
//! la suma de sus renglones.

use std::collections::HashMap;

use neodapus_domain::{Budget, BudgetNode, Money, NodeId, NodeKind, RoundingPolicy};

/// Importe de un concepto con la política de redondeo de la obra.
pub fn concept_amount(node: &BudgetNode, policy: &RoundingPolicy) -> Money {
    if node.kind != NodeKind::Concept {
        return Money::ZERO;
    }
    let q = node.quantity.round(policy.quantity_decimals, policy.strategy);
    let pu = node.unit_price.round(policy.unit_price_decimals, policy.strategy);
    (pu * q).round(policy.amount_decimals, policy.strategy)
}

/// Importes calculados para todo el presupuesto.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BudgetTotals {
    amounts: HashMap<NodeId, Money>,
    /// Costo directo: suma de los importes de todos los conceptos.
    pub direct_cost: Money,
    pub concept_count: usize,
    pub group_count: usize,
}

impl BudgetTotals {
    /// Calcula importes de conceptos y totales de agrupadores.
    pub fn compute(budget: &Budget, policy: &RoundingPolicy) -> Self {
        let mut t = BudgetTotals::default();
        for root in budget.roots() {
            let amount = t.visit(budget, *root, policy);
            t.direct_cost += amount;
        }
        t
    }

    fn visit(&mut self, budget: &Budget, id: NodeId, policy: &RoundingPolicy) -> Money {
        let Some(node) = budget.get(id) else {
            return Money::ZERO;
        };
        let amount = match node.kind {
            NodeKind::Concept => {
                self.concept_count += 1;
                concept_amount(node, policy)
            }
            NodeKind::Group => {
                self.group_count += 1;
                let mut sum = Money::ZERO;
                for child in node.children() {
                    sum += self.visit(budget, *child, policy);
                }
                sum
            }
        };
        self.amounts.insert(id, amount);
        amount
    }

    /// Importe de un elemento (concepto o agrupador).
    pub fn amount(&self, id: NodeId) -> Money {
        self.amounts.get(&id).copied().unwrap_or(Money::ZERO)
    }

    /// Participación del elemento en el costo directo, en puntos porcentuales.
    pub fn share_percent(&self, id: NodeId) -> Option<rust_decimal::Decimal> {
        if self.direct_cost.is_zero() {
            return None;
        }
        Some((self.amount(id).0 / self.direct_cost.0 * rust_decimal::Decimal::ONE_HUNDRED).round_dp(2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_domain::{Quantity, RoundingStrategy};
    use rust_decimal_macros::dec;

    fn concept(q: rust_decimal::Decimal, pu: rust_decimal::Decimal) -> BudgetNode {
        BudgetNode::concept("c", "c", "m", Quantity(q), Money(pu))
    }

    #[test]
    fn amount_rounds_inputs_then_result() {
        let p = RoundingPolicy::default(); // 3 dec cantidad, 2 PU, 2 importe
        // 1.2345 → 1.235 ; 10.005 → 10.01 ; 1.235 × 10.01 = 12.36235 → 12.36
        assert_eq!(concept_amount(&concept(dec!(1.2345), dec!(10.005)), &p).0, dec!(12.36));
    }

    #[test]
    fn bankers_rounding_changes_result() {
        let p = RoundingPolicy { strategy: RoundingStrategy::HalfEven, ..Default::default() };
        // 2.5 × 1.00 = 2.50 ; PU 0.125 → 0.12 (par) ; 1 × 0.12
        assert_eq!(concept_amount(&concept(dec!(1), dec!(0.125)), &p).0, dec!(0.12));
    }

    #[test]
    fn no_binary_float_drift() {
        let p = RoundingPolicy::default();
        // 0.1 × 3 debe ser exactamente 0.30
        assert_eq!(concept_amount(&concept(dec!(3), dec!(0.1)), &p).0, dec!(0.30));
    }

    #[test]
    fn group_totals_are_sum_of_rounded_children() {
        let mut b = Budget::new();
        let g = b.insert(None, None, BudgetNode::group("01", "g")).unwrap();
        let sub = b.insert(Some(g), None, BudgetNode::group("01.1", "s")).unwrap();
        let a = b.insert(Some(sub), None, concept(dec!(1), dec!(0.333))).unwrap(); // 0.33
        let c = b.insert(Some(sub), None, concept(dec!(1), dec!(0.333))).unwrap(); // 0.33
        let d = b.insert(Some(g), None, concept(dec!(2), dec!(10))).unwrap(); // 20.00
        let g2 = b.insert(None, None, BudgetNode::group("02", "vacío")).unwrap();
        let t = BudgetTotals::compute(&b, &RoundingPolicy::default());
        assert_eq!(t.amount(a).0, dec!(0.33));
        assert_eq!(t.amount(c).0, dec!(0.33));
        assert_eq!(t.amount(sub).0, dec!(0.66));
        assert_eq!(t.amount(d).0, dec!(20.00));
        assert_eq!(t.amount(g).0, dec!(20.66));
        assert_eq!(t.amount(g2).0, dec!(0));
        assert_eq!(t.direct_cost.0, dec!(20.66));
        assert_eq!((t.concept_count, t.group_count), (3, 3));
        assert_eq!(t.share_percent(d), Some(dec!(96.81)));
    }

    #[test]
    fn empty_budget_has_no_share() {
        let t = BudgetTotals::compute(&Budget::new(), &RoundingPolicy::default());
        assert!(t.direct_cost.is_zero());
        assert_eq!(t.share_percent(NodeId(1)), None);
    }
}
