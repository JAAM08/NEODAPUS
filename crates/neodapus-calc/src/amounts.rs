//! Importes de conceptos y totales jerárquicos del presupuesto.
//!
//! Criterio propio (bitácora D-007): la cantidad y el precio unitario se
//! redondean a los decimales configurados antes de multiplicar, y el importe se
//! redondea a `amount_decimals`. El total de un agrupador es la suma de los
//! importes ya redondeados de sus hijos; así cada subtotal impreso cuadra con
//! la suma de sus renglones.

use std::collections::HashMap;

use neodapus_domain::{Budget, BudgetNode, Money, NodeId, NodeKind, RoundingPolicy};

/// Importe de un concepto con la política de redondeo de la obra. Devuelve
/// `None` si el producto se sale del rango de `Decimal` (no ocurre con valores
/// dentro de los límites del dominio, pero nunca debe provocar un pánico).
pub fn concept_amount(node: &BudgetNode, policy: &RoundingPolicy) -> Option<Money> {
    if node.kind != NodeKind::Concept {
        return Some(Money::ZERO);
    }
    let q = node.quantity.round(policy.quantity_decimals, policy.strategy);
    let pu = node.unit_price.round(policy.unit_price_decimals, policy.strategy);
    let product = pu.0.checked_mul(q.0)?;
    Some(Money(product).round(policy.amount_decimals, policy.strategy))
}

/// Importes calculados para todo el presupuesto.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BudgetTotals {
    amounts: HashMap<NodeId, Money>,
    /// Precio unitario de cada agrupador: suma de los importes de sus hijos.
    group_prices: HashMap<NodeId, Money>,
    /// Cantidad (ya redondeada) por la que se multiplica un agrupador, cuando
    /// la obra permite cantidad en agrupadores y este tiene una capturada
    /// (cero incluido).
    group_multipliers: HashMap<NodeId, neodapus_domain::Quantity>,
    /// Producto de las cantidades de los agrupadores que contienen al
    /// elemento (solo cuando no es 1): su importe pesa eso en el costo directo.
    scales: HashMap<NodeId, rust_decimal::Decimal>,
    /// Costo directo: suma de los importes del primer nivel (con cantidad en
    /// agrupadores, ya multiplicados).
    pub direct_cost: Money,
    pub concept_count: usize,
    pub group_count: usize,
    /// Elementos cuyo importe no se pudo calcular por desbordamiento. Su
    /// importe se muestra en cero y la validación lo reporta como error.
    pub overflow: Vec<NodeId>,
}

impl BudgetTotals {
    /// Calcula importes de conceptos y totales de agrupadores.
    pub fn compute(budget: &Budget, policy: &RoundingPolicy) -> Self {
        let mut t = BudgetTotals::default();
        let mut total = Some(Money::ZERO);
        for root in budget.roots() {
            let amount = t.visit(budget, *root, policy, rust_decimal::Decimal::ONE);
            total = total.and_then(|s| amount.and_then(|a| s.0.checked_add(a.0)).map(Money));
        }
        match total {
            Some(m) => t.direct_cost = m,
            None => t.direct_cost = Money::ZERO,
        }
        t
    }

    /// Devuelve el importe del elemento, o `None` si se desbordó él o algo
    /// dentro de él.
    fn visit(
        &mut self,
        budget: &Budget,
        id: NodeId,
        policy: &RoundingPolicy,
        scale: rust_decimal::Decimal,
    ) -> Option<Money> {
        let Some(node) = budget.get(id) else {
            return Some(Money::ZERO);
        };
        if scale != rust_decimal::Decimal::ONE {
            self.scales.insert(id, scale);
        }
        let amount = match node.kind {
            NodeKind::Concept => {
                self.concept_count += 1;
                concept_amount(node, policy)
            }
            NodeKind::Group => {
                self.group_count += 1;
                // Cantidad capturada (también cero explícito); sin capturar
                // cuenta como una unidad, igual que con la opción apagada.
                let multiplier = node
                    .group_quantity
                    .filter(|_| policy.group_quantities)
                    .map(|q| q.round(policy.quantity_decimals, policy.strategy));
                // Si el producto se desborda, la participación de los hijos
                // queda sin escala (el importe del agrupador ya lo reporta).
                let child_scale = multiplier.and_then(|q| scale.checked_mul(q.0)).unwrap_or(scale);
                let mut sum = Some(Money::ZERO);
                for child in node.children() {
                    let child_amount = self.visit(budget, *child, policy, child_scale);
                    sum = sum.and_then(|s| child_amount.and_then(|c| s.0.checked_add(c.0)).map(Money));
                }
                if let Some(pu) = sum {
                    self.group_prices.insert(id, pu);
                }
                // Con cantidad: importe = cantidad × (suma de sus hijos), como
                // un renglón de concepto (bitácora D-041).
                if let Some(q) = multiplier {
                    self.group_multipliers.insert(id, q);
                    sum.and_then(|pu| pu.0.checked_mul(q.0))
                        .map(|p| Money(p).round(policy.amount_decimals, policy.strategy))
                } else {
                    sum
                }
            }
        };
        match amount {
            Some(a) => {
                self.amounts.insert(id, a);
            }
            None => self.overflow.push(id),
        }
        amount
    }

    /// Importe de un elemento (concepto o agrupador).
    pub fn amount(&self, id: NodeId) -> Money {
        self.amounts.get(&id).copied().unwrap_or(Money::ZERO)
    }

    /// Precio unitario de un agrupador (la suma de los importes de sus hijos).
    pub fn group_price(&self, id: NodeId) -> Option<Money> {
        self.group_prices.get(&id).copied()
    }

    /// Cantidad por la que se multiplica el agrupador, si se multiplica.
    pub fn group_multiplier(&self, id: NodeId) -> Option<neodapus_domain::Quantity> {
        self.group_multipliers.get(&id).copied()
    }

    /// Participación del elemento en el costo directo, en puntos porcentuales.
    /// Dentro de agrupadores con cantidad cuenta su importe multiplicado por
    /// esas cantidades, para que los hijos sumen lo mismo que su agrupador.
    pub fn share_percent(&self, id: NodeId) -> Option<rust_decimal::Decimal> {
        if self.direct_cost.is_zero() {
            return None;
        }
        let scale = self.scales.get(&id).copied().unwrap_or(rust_decimal::Decimal::ONE);
        let weighted = self.amount(id).0.checked_mul(scale)?;
        let ratio = weighted.checked_div(self.direct_cost.0)?;
        Some(ratio.checked_mul(rust_decimal::Decimal::ONE_HUNDRED)?.round_dp(2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group_q(code: &str, q: rust_decimal::Decimal) -> BudgetNode {
        let mut g = BudgetNode::group(code, code);
        g.unit = "lote".into();
        g.group_quantity = Some(neodapus_domain::Quantity(q));
        g
    }

    #[test]
    fn group_quantity_multiplies_like_a_concept_row() {
        // Ejemplo del manual de referencia: Preliminares, lote, 2.00 × $99,711.76 = $199,423.52.
        let mut b = Budget::new();
        let g = b.insert(None, None, group_q("01", dec!(2))).unwrap();
        b.insert(Some(g), None, concept(dec!(1), dec!(99711.76))).unwrap();
        let on = RoundingPolicy { group_quantities: true, ..Default::default() };
        let t = BudgetTotals::compute(&b, &on);
        assert_eq!(t.group_price(g).unwrap().0, dec!(99711.76));
        assert_eq!(t.amount(g).0, dec!(199423.52));
        assert_eq!(t.direct_cost.0, dec!(199423.52));
        // Con la opción apagada la cantidad no se usa.
        let off = BudgetTotals::compute(&b, &RoundingPolicy::default());
        assert_eq!(off.amount(g).0, dec!(99711.76));
        assert!(off.group_multiplier(g).is_none());
    }

    #[test]
    fn nested_group_quantities_multiply_through_the_tree() {
        // Edificio × 3 { Departamento × 4 { concepto 10 × $1.50 = 15.00 }, concepto 1 × $5.00 }
        let mut b = Budget::new();
        let edificio = b.insert(None, None, group_q("E", dec!(3))).unwrap();
        let depto = b.insert(Some(edificio), None, group_q("D", dec!(4))).unwrap();
        let c1 = b.insert(Some(depto), None, concept(dec!(10), dec!(1.50))).unwrap();
        b.insert(Some(edificio), None, concept(dec!(1), dec!(5))).unwrap();
        // Un agrupador sin cantidad capturada cuenta como una unidad.
        let suelto = b.insert(None, None, BudgetNode::group("S", "sin cantidad")).unwrap();
        b.insert(Some(suelto), None, concept(dec!(2), dec!(0.333))).unwrap(); // 2 × 0.33 = 0.66
        let p = RoundingPolicy { group_quantities: true, ..Default::default() };
        let t = BudgetTotals::compute(&b, &p);
        assert_eq!(t.amount(c1).0, dec!(15.00), "los conceptos no cambian");
        assert_eq!(t.amount(depto).0, dec!(60.00)); // 4 × 15.00
        assert_eq!(t.group_price(edificio).unwrap().0, dec!(65.00)); // 60 + 5
        assert_eq!(t.amount(edificio).0, dec!(195.00)); // 3 × 65
        assert_eq!(t.amount(suelto).0, dec!(0.66));
        assert_eq!(t.direct_cost.0, dec!(195.66));
        assert_eq!(t.share_percent(edificio), Some(dec!(99.66)));
        // Los conceptos pesan con las cantidades de sus agrupadores:
        // c1 = 15.00 × 4 × 3 = 180.00 de 195.66.
        assert_eq!(t.share_percent(c1), Some(dec!(92.00)));
        assert_eq!(t.share_percent(depto), Some(dec!(92.00)));
    }

    #[test]
    fn not_captured_is_one_and_explicit_zero_is_zero() {
        // Antes (D-041) cero significaba «sin capturar»; ahora son dos estados.
        let mut b = Budget::new();
        let sin = b.insert(None, None, BudgetNode::group("A", "sin capturar")).unwrap();
        let a1 = b.insert(Some(sin), None, concept(dec!(2), dec!(10))).unwrap(); // 20.00
        let cero = b.insert(None, None, group_q("B", dec!(0))).unwrap();
        let b1 = b.insert(Some(cero), None, concept(dec!(3), dec!(10))).unwrap(); // 30.00
        let uno = b.insert(None, None, group_q("C", dec!(1))).unwrap();
        b.insert(Some(uno), None, concept(dec!(1), dec!(50))).unwrap(); // 50.00
        let on = RoundingPolicy { group_quantities: true, ..Default::default() };
        let t = BudgetTotals::compute(&b, &on);
        assert_eq!(t.amount(sin).0, dec!(20.00), "sin capturar = una unidad");
        assert!(t.group_multiplier(sin).is_none());
        assert_eq!(t.group_price(cero).unwrap().0, dec!(30.00), "el PU sigue siendo la suma");
        assert_eq!(t.amount(cero).0, dec!(0.00), "cero explícito = importe cero");
        assert_eq!(t.group_multiplier(cero).unwrap().0, dec!(0));
        assert_eq!(t.amount(uno).0, dec!(50.00));
        assert_eq!(t.amount(b1).0, dec!(30.00), "el concepto conserva su importe");
        assert_eq!(t.direct_cost.0, dec!(70.00));
        assert_eq!(t.share_percent(b1), Some(dec!(0.00)), "no pesa en el costo directo");
        assert_eq!(t.share_percent(a1), Some(dec!(28.57)));
        // Con la opción apagada, ninguna cantidad de agrupador se usa.
        let off = BudgetTotals::compute(&b, &RoundingPolicy::default());
        assert_eq!(off.direct_cost.0, dec!(100.00));
        assert!(off.group_multiplier(cero).is_none());
    }

    #[test]
    fn group_quantity_is_rounded_then_multiplied() {
        let mut b = Budget::new();
        let g = b.insert(None, None, group_q("G", dec!(1.2345))).unwrap(); // → 1.235 (3 dec)
        b.insert(Some(g), None, concept(dec!(1), dec!(10.01))).unwrap();
        let p = RoundingPolicy { group_quantities: true, ..Default::default() };
        let t = BudgetTotals::compute(&b, &p);
        // 1.235 × 10.01 = 12.36235 → 12.36
        assert_eq!(t.amount(g).0, dec!(12.36));
        assert_eq!(t.group_multiplier(g).unwrap().0, dec!(1.235));
    }
    use neodapus_domain::{Quantity, RoundingStrategy};
    use rust_decimal_macros::dec;

    fn concept(q: rust_decimal::Decimal, pu: rust_decimal::Decimal) -> BudgetNode {
        BudgetNode::concept("c", "c", "m", Quantity(q), Money(pu))
    }

    #[test]
    fn amount_rounds_inputs_then_result() {
        let p = RoundingPolicy::default(); // 3 dec cantidad, 2 PU, 2 importe
        // 1.2345 → 1.235 ; 10.005 → 10.01 ; 1.235 × 10.01 = 12.36235 → 12.36
        assert_eq!(concept_amount(&concept(dec!(1.2345), dec!(10.005)), &p).unwrap().0, dec!(12.36));
    }

    #[test]
    fn bankers_rounding_changes_result() {
        let p = RoundingPolicy { strategy: RoundingStrategy::HalfEven, ..Default::default() };
        // 2.5 × 1.00 = 2.50 ; PU 0.125 → 0.12 (par) ; 1 × 0.12
        assert_eq!(concept_amount(&concept(dec!(1), dec!(0.125)), &p).unwrap().0, dec!(0.12));
    }

    #[test]
    fn no_binary_float_drift() {
        let p = RoundingPolicy::default();
        // 0.1 × 3 debe ser exactamente 0.30
        assert_eq!(concept_amount(&concept(dec!(3), dec!(0.1)), &p).unwrap().0, dec!(0.30));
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
    fn overflow_is_reported_not_a_panic() {
        // El dominio impide estos valores; el cálculo igual debe resistirlos.
        let huge = BudgetNode::concept("c", "c", "m", Quantity(rust_decimal::Decimal::MAX), Money(dec!(2)));
        assert_eq!(concept_amount(&huge, &RoundingPolicy::default()), None);
        let mut b = Budget::new();
        let g = b.insert(None, None, BudgetNode::group("01", "g")).unwrap();
        let big = rust_decimal::Decimal::from(999_999_999_999_i64);
        let mut ids = Vec::new();
        for _ in 0..80_000 {
            ids.push(b.insert(Some(g), None, concept(big, big)).unwrap());
        }
        let t = BudgetTotals::compute(&b, &RoundingPolicy::default());
        assert!(t.overflow.contains(&g), "el agrupador debe marcarse");
        assert!(t.direct_cost.is_zero());
        assert!(!t.overflow.contains(&ids[0]));
        assert_eq!(t.share_percent(ids[0]), None);
    }

    #[test]
    fn empty_budget_has_no_share() {
        let t = BudgetTotals::compute(&Budget::new(), &RoundingPolicy::default());
        assert!(t.direct_cost.is_zero());
        assert_eq!(t.share_percent(NodeId(1)), None);
    }
}
