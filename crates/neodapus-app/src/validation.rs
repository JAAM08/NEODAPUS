//! Validaciones del presupuesto. Detectan datos incompletos o sospechosos;
//! no bloquean la captura, solo informan.

use std::collections::HashMap;

use neodapus_domain::{NodeId, NodeKind};

use crate::document::ProjectDocument;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub severity: Severity,
    pub node: Option<NodeId>,
    pub message: String,
}

/// Revisa el documento y devuelve la lista de observaciones.
pub fn validate(doc: &ProjectDocument) -> Vec<Issue> {
    let mut out = Vec::new();
    for p in doc.info.problems() {
        out.push(Issue { severity: Severity::Error, node: None, message: p });
    }
    let mut codes: HashMap<String, Vec<NodeId>> = HashMap::new();
    for id in doc.budget.preorder() {
        let Some(n) = doc.budget.get(id) else { continue };
        let code = n.code.trim();
        let label = if code.is_empty() { n.description.chars().take(40).collect::<String>() } else { code.to_string() };
        if code.is_empty() {
            out.push(Issue {
                severity: Severity::Warning,
                node: Some(id),
                message: format!("«{label}» no tiene clave."),
            });
        } else {
            codes.entry(code.to_uppercase()).or_default().push(id);
        }
        if n.description.trim().is_empty() {
            out.push(Issue {
                severity: Severity::Warning,
                node: Some(id),
                message: format!("{label}: sin descripción."),
            });
        }
        match n.kind {
            NodeKind::Group => {
                if n.children().is_empty() {
                    out.push(Issue {
                        severity: Severity::Warning,
                        node: Some(id),
                        message: format!("{label}: agrupador vacío."),
                    });
                }
                match (n.group_quantity, doc.info.rounding.group_quantities) {
                    (Some(_), false) => out.push(Issue {
                        severity: Severity::Warning,
                        node: Some(id),
                        message: format!(
                            "{label}: tiene cantidad, pero la obra no permite cantidad en agrupadores; no se usa."
                        ),
                    }),
                    (Some(q), true) if q.is_zero() => out.push(Issue {
                        severity: Severity::Warning,
                        node: Some(id),
                        message: format!("{label}: cantidad del agrupador en cero; su importe es cero."),
                    }),
                    _ => {}
                }
            }
            NodeKind::Concept => {
                if n.unit.trim().is_empty() {
                    out.push(Issue {
                        severity: Severity::Warning,
                        node: Some(id),
                        message: format!("{label}: sin unidad."),
                    });
                }
                if n.quantity.is_zero() {
                    out.push(Issue {
                        severity: Severity::Warning,
                        node: Some(id),
                        message: format!("{label}: cantidad en cero."),
                    });
                }
                if n.unit_price.is_zero() {
                    out.push(Issue {
                        severity: Severity::Warning,
                        node: Some(id),
                        message: format!("{label}: precio unitario en cero."),
                    });
                }
            }
        }
    }
    let mut dups: Vec<(String, Vec<NodeId>)> = codes.into_iter().filter(|(_, v)| v.len() > 1).collect();
    dups.sort();
    for (code, ids) in dups {
        for id in ids {
            out.push(Issue {
                severity: Severity::Error, node: Some(id), message: format!("Clave «{code}» repetida.")
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_domain::{BudgetNode, Money, Quantity};
    use rust_decimal_macros::dec;

    #[test]
    fn detects_missing_data_and_duplicates() {
        let mut d = ProjectDocument::default();
        let g = d.budget.insert(None, None, BudgetNode::group("01", "Cap")).unwrap();
        d.budget.insert(Some(g), None, BudgetNode::concept("A", "x", "", Quantity::ZERO, Money(dec!(1)))).unwrap();
        d.budget.insert(Some(g), None, BudgetNode::concept("a", "y", "m", Quantity(dec!(1)), Money(dec!(1)))).unwrap();
        d.budget.insert(None, None, BudgetNode::group("02", "Vacío")).unwrap();
        let issues = validate(&d);
        let msgs: Vec<&str> = issues.iter().map(|i| i.message.as_str()).collect();
        assert!(msgs.iter().any(|m| m.contains("sin unidad")));
        assert!(msgs.iter().any(|m| m.contains("cantidad en cero")));
        assert!(msgs.iter().any(|m| m.contains("agrupador vacío")));
        assert_eq!(issues.iter().filter(|i| i.message.contains("repetida")).count(), 2);
    }

    #[test]
    fn clean_budget_has_no_issues() {
        let mut d = ProjectDocument::default();
        let g = d.budget.insert(None, None, BudgetNode::group("01", "Cap")).unwrap();
        d.budget
            .insert(Some(g), None, BudgetNode::concept("01.01", "x", "m", Quantity(dec!(1)), Money(dec!(1))))
            .unwrap();
        assert!(validate(&d).is_empty());
    }
}
