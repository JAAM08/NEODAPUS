//! Versiones del presupuesto: guardar, comparar y restaurar.

use std::collections::BTreeSet;

use chrono::{NaiveDateTime, Timelike};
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
        // En segundos, como queda en el archivo: así la obra es igual a la leída.
        created: now.with_nanosecond(0).unwrap_or(now),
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
    let budget = Command::ReplaceBudget(Box::new(v.budget.clone()));
    if v.rounding == doc.info.rounding {
        return Ok(budget);
    }
    // La versión guarda los parámetros de cálculo con los que se calculó
    // (decimales, redondeo, cantidad en agrupadores): se restauran con el
    // presupuesto para que el costo directo sea el de la versión. Una sola
    // acción reversible.
    let mut info = doc.info.clone();
    info.rounding = v.rounding;
    Ok(Command::Batch {
        label: "Restaurar versión como presupuesto de trabajo".into(),
        commands: vec![budget, Command::SetProjectInfo(Box::new(info))],
    })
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
    /// Conceptos con otra cantidad, precio, clave, descripción o unidad, y
    /// agrupadores con otra clave, descripción, unidad o cantidad.
    pub changed: Vec<NodeId>,
}

/// Compara por identificador de elemento: una versión es una copia, así los
/// mismos conceptos conservan su identificador.
pub fn compare(doc: &ProjectDocument, current: &BudgetTotals, id: VersionId) -> Result<VersionDiff, AppError> {
    let v = doc.versions.get(id).ok_or_else(|| AppError::Invalid("la versión no existe".into()))?;
    let concepts =
        |b: &neodapus_domain::Budget| -> BTreeSet<NodeId> { b.concepts().into_iter().map(|n| n.id).collect() };
    let (old, new) = (concepts(&v.budget), concepts(&doc.budget));
    let differs = |a: &neodapus_domain::BudgetNode, b: &neodapus_domain::BudgetNode| {
        a.kind != b.kind
            || a.code != b.code
            || a.description != b.description
            || a.unit != b.unit
            || a.quantity != b.quantity
            || a.group_quantity != b.group_quantity
            || a.unit_price != b.unit_price
    };
    // Recorre el presupuesto actual en orden: un agrupador con otra cantidad
    // también cambia el costo directo (D-045).
    let changed = doc
        .budget
        .preorder()
        .into_iter()
        .filter(|id| match (v.budget.get(*id), doc.budget.get(*id)) {
            (Some(a), Some(b)) if a.is_group() == b.is_group() => differs(a, b),
            _ => false,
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
        // Restaurar también regresa los parámetros de cálculo de la versión.
        assert_eq!(d.info.rounding.amount_decimals, 2);
        assert_eq!(BudgetTotals::compute(&d.budget, &d.info.rounding).direct_cost.0, dec!(20.00));
        h.undo(&mut d).unwrap();
        assert!(d.budget.get(c2).is_some());
        assert_eq!(d.info.rounding.amount_decimals, 0, "un solo Ctrl+Z deshace presupuesto y parámetros");
    }

    #[test]
    fn group_quantity_states_survive_versions() {
        let mut d = ProjectDocument::default();
        d.info.rounding.group_quantities = true;
        let g = d.budget.insert(None, None, BudgetNode::group("01", "g")).unwrap();
        d.budget.insert(Some(g), None, BudgetNode::concept("a", "a", "m", Quantity(dec!(2)), Money(dec!(10)))).unwrap();
        let now = chrono::NaiveDate::from_ymd_opt(2027, 3, 1).unwrap().and_hms_opt(8, 30, 0).unwrap();
        let mut h = History::new();
        // Versión con el agrupador sin capturar (una unidad): $20.00.
        h.execute(snapshot(&d, VersionKind::Contract, "Contrato", "", now).unwrap(), &mut d).unwrap();
        let vid = d.versions.all()[0].id;
        // Cero explícito en el presupuesto de trabajo: $0.00 y el agrupador aparece modificado.
        h.execute(
            Command::SetField { id: g, field: NodeField::Quantity, value: NodeValue::Quantity(Quantity::ZERO) },
            &mut d,
        )
        .unwrap();
        let cur = BudgetTotals::compute(&d.budget, &d.info.rounding);
        let diff = compare(&d, &cur, vid).unwrap();
        assert_eq!((diff.version_direct_cost.0, diff.current_direct_cost.0), (dec!(20.00), dec!(0.00)));
        assert_eq!(diff.changed, vec![g]);
        assert_eq!(d.versions.get(vid).unwrap().budget.get(g).unwrap().group_quantity, None);
        // Restaurar regresa «sin capturar», no cero.
        h.execute(restore(&d, vid).unwrap(), &mut d).unwrap();
        assert_eq!(d.budget.get(g).unwrap().group_quantity, None);
        h.undo(&mut d).unwrap();
        assert_eq!(d.budget.get(g).unwrap().group_quantity, Some(Quantity::ZERO));
    }
}
