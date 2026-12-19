//! Versiones del presupuesto: guardar, comparar y restaurar.

use std::collections::BTreeSet;

use chrono::NaiveDateTime;
use neodapus_calc::BudgetTotals;
use neodapus_domain::{BudgetVersion, Money, NodeId, VersionId, VersionKind};

use crate::command::Command;
use crate::document::ProjectDocument;
use crate::error::AppError;

/// Comando que guarda el presupuesto de trabajo como versión nueva.
pub fn snapshot(
    doc: &ProjectDocument,
    kind: VersionKind,
    name: &str,
    notes: &str,
    now: NaiveDateTime,
) -> Result<Command, AppError> {
    let v = BudgetVersion {
        id: VersionId(0),
        kind,
        name: name.trim().to_string(),
        created: now,
        notes: notes.trim().to_string(),
        frozen: false,
        rounding: doc.info.rounding,
        budget: {
            let mut b = doc.budget.clone();
            b.compact_next_id();
            b
        },
    };
    v.check_fields()?;
    Ok(Command::CreateVersion(Box::new(v)))
}

/// Comando que vuelve a la versión como presupuesto de trabajo. Las
/// versiones no cambian.
pub fn restore(doc: &ProjectDocument, id: VersionId) -> Result<Command, AppError> {
    let v = doc.versions.get(id).ok_or_else(|| AppError::Invalid("la versión no existe".into()))?;
    Ok(Command::ReplaceBudget(Box::new(v.budget.clone())))
}

/// Totales de una versión con su propio redondeo.
pub fn totals(v: &BudgetVersion) -> BudgetTotals {
    BudgetTotals::compute(&v.budget, &v.rounding)
}

/// Diferencias entre una versión y el presupuesto de trabajo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VersionDiff {
    pub version_direct_cost: Money,
    pub current_direct_cost: Money,
    /// Conceptos que solo están en el presupuesto de trabajo.
    pub added: Vec<NodeId>,
    /// Conceptos que solo están en la versión.
    pub removed: Vec<NodeId>,
    /// Conceptos con otra cantidad, precio, clave, descripción o unidad.
    pub changed: Vec<NodeId>,
}

/// Compara por identificador de elemento: una versión es una copia, así los
/// mismos conceptos conservan su identificador.
pub fn compare(doc: &ProjectDocument, current: &BudgetTotals, id: VersionId) -> Result<VersionDiff, AppError> {
    let v = doc.versions.get(id).ok_or_else(|| AppError::Invalid("la versión no existe".into()))?;
    let concepts =
        |b: &neodapus_domain::Budget| -> BTreeSet<NodeId> { b.concepts().into_iter().map(|n| n.id).collect() };
    let (old, new) = (concepts(&v.budget), concepts(&doc.budget));
    let changed = old
        .intersection(&new)
        .copied()
        .filter(|id| {
            let (a, b) = (v.budget.get(*id).expect("existe"), doc.budget.get(*id).expect("existe"));
            a.code != b.code
                || a.description != b.description
                || a.unit != b.unit
                || a.quantity != b.quantity
                || a.unit_price != b.unit_price
        })
        .collect();
    Ok(VersionDiff {
        version_direct_cost: totals(v).direct_cost,
        current_direct_cost: current.direct_cost,
        added: new.difference(&old).copied().collect(),
        removed: old.difference(&new).copied().collect(),
        changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::History;
    use neodapus_domain::{BudgetNode, NodeField, NodeValue, Quantity};
    use rust_decimal_macros::dec;

    #[test]
    fn snapshot_compare_and_restore() {
        let mut d = ProjectDocument::default();
        let g = d.budget.insert(None, None, BudgetNode::group("01", "g")).unwrap();
        let c = d
            .budget
            .insert(Some(g), None, BudgetNode::concept("a", "a", "m", Quantity(dec!(2)), Money(dec!(10))))
            .unwrap();
        let now = chrono::NaiveDate::from_ymd_opt(2027, 3, 1).unwrap().and_hms_opt(8, 30, 0).unwrap();
        let mut h = History::new();
        assert!(snapshot(&d, VersionKind::Tender, " ", "", now).is_err());
        h.execute(snapshot(&d, VersionKind::Tender, "Propuesta", "", now).unwrap(), &mut d).unwrap();
        let vid = d.versions.all()[0].id;
        h.execute(
            Command::SetField { id: c, field: NodeField::Quantity, value: NodeValue::Quantity(Quantity(dec!(3))) },
            &mut d,
        )
        .unwrap();
        let c2 = h
            .execute(
                Command::Insert {
                    parent: Some(g),
                    index: None,
                    node: BudgetNode::concept("b", "b", "m", Quantity(dec!(1)), Money(dec!(1))),
                },
                &mut d,
            )
            .unwrap()
            .created[0];
        let cur = BudgetTotals::compute(&d.budget, &d.info.rounding);
        let diff = compare(&d, &cur, vid).unwrap();
        assert_eq!(diff.version_direct_cost.0, dec!(20.00));
        assert_eq!(diff.current_direct_cost.0, dec!(31.00));
        assert_eq!((diff.added, diff.removed, diff.changed), (vec![c2], vec![], vec![c]));
        // Cambiar el redondeo de la obra no altera el importe de la versión.
        d.info.rounding.amount_decimals = 0;
        assert_eq!(totals(d.versions.get(vid).unwrap()).direct_cost.0, dec!(20.00));
        h.execute(restore(&d, vid).unwrap(), &mut d).unwrap();
        assert_eq!(d.budget.get(c).unwrap().quantity.0, dec!(2));
        assert!(d.budget.get(c2).is_none());
        h.undo(&mut d).unwrap();
        assert!(d.budget.get(c2).is_some());
    }
}
