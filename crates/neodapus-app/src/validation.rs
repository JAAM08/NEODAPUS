//! Validaciones del presupuesto. Detectan datos incompletos o sospechosos;
//! no bloquean la captura, solo informan.

use std::collections::HashMap;

use neodapus_calc::field_problems;
use neodapus_domain::{Catalog, NodeId, NodeKind, Resource, ResourceStatus};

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
    // Repeticiones heredadas de obras anteriores (RN‑04): se avisan, no bloquean.
    let resources = &doc.catalog.resources;
    for (kind, ids) in resources.duplicate_groups() {
        // Un sustituido ya no cuenta como repetido.
        let current = |r: &&Resource| r.status != ResourceStatus::Merged;
        let list: Vec<_> = ids.iter().filter_map(|id| resources.get(*id)).filter(current).collect();
        if list.len() < 2 {
            continue;
        }
        let (code, descriptions) = (
            list.first().map(|r| r.code.trim()).unwrap_or_default(),
            list.iter().take(5).map(|r| format!("«{}»", r.description.chars().take(40).collect::<String>())),
        );
        let label = if code.is_empty() { "sin clave".to_string() } else { format!("«{code}»") };
        out.push(Issue {
            severity: Severity::Warning,
            node: None,
            message: format!(
                "{}: clave {label} repetida en {} recursos que ya venían así en la obra ({}).",
                kind.catalog_label(),
                list.len(),
                descriptions.collect::<Vec<_>>().join(", ")
            ),
        });
    }
    out
}

/// Campos mal definidos y textos que no caben: solo llegan en un archivo que cambió otro
/// programa. Se conservan como vienen y se avisa.
pub(crate) fn field_issues(c: &Catalog) -> Vec<Issue> {
    let mut out = Vec::new();
    let mut add = |severity, message| out.push(Issue { severity, node: None, message });
    let title = |id| c.fields.get(id).map(|f| format!("«{}» ({})", f.name.trim(), f.scope_label())).unwrap_or_default();
    for (id, why) in field_problems(c) {
        add(Severity::Error, format!("Campo {}: {why}.", title(id)));
    }
    for (a, b) in c.clashing_fields() {
        add(
            Severity::Warning,
            format!("Los campos {} y {} se llaman igual; las fórmulas no pueden citarlos.", title(a), title(b)),
        );
    }
    for x in c.overlong_texts() {
        let Some(r) = c.resources.get(x.resource) else { continue };
        add(
            Severity::Warning,
            format!(
                "«{}» ({}), campo {}: el texto mide {} y el campo admite {}. Se conserva completo.",
                r.code,
                r.kind.label(),
                title(x.field),
                x.length,
                x.max
            ),
        );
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
    fn inherited_duplicate_codes_are_one_warning_per_group() {
        use neodapus_domain::{Resource, ResourceCatalog, ResourceId, ResourceKind as K};
        let mut d = ProjectDocument::default();
        let res = |id: u64, kind, code: &str| Resource {
            id: ResourceId(id),
            ..Resource::new(crate::ids::new_uid(), kind, code, format!("Recurso {id}"), "pza")
        };
        let items = vec![
            res(1, K::Material, "001"),
            res(2, K::Material, " 001 "),
            res(3, K::Labor, "001"),
            res(4, K::Tool, "x"),
        ];
        d.catalog.resources = ResourceCatalog::from_stored(items, [ResourceId(2)].into()).unwrap();
        let issues = validate(&d);
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0].severity, Severity::Warning);
        assert!(issues[0].message.contains("Materiales") && issues[0].message.contains("2 recursos"));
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
