//! Comandos reversibles. Toda modificación de datos de una obra pasa por aquí.
//!
//! Aplicar un comando devuelve su inverso: el comando que deja el documento
//! como estaba. El historial guarda esos inversos para deshacer y rehacer.

use neodapus_domain::{BudgetNode, NodeField, NodeId, NodeValue, ProjectInfo, RemovedSubtree};
use serde::{Deserialize, Serialize};

use crate::document::ProjectDocument;
use crate::error::AppError;

/// Modificación de una obra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// Cambia un campo de un elemento del presupuesto.
    SetField { id: NodeId, field: NodeField, value: NodeValue },
    /// Inserta un elemento nuevo.
    Insert { parent: Option<NodeId>, index: Option<usize>, node: BudgetNode },
    /// Inserta varios elementos conservando su jerarquía. Cada elemento trae su
    /// profundidad relativa (0 = junto a `parent`); los de mayor profundidad
    /// quedan dentro del agrupador anterior. Lo usa el pegado.
    InsertTree { parent: Option<NodeId>, index: Option<usize>, nodes: Vec<(BudgetNode, usize)> },
    /// Elimina un elemento y todo lo que contiene.
    Remove { id: NodeId },
    /// Restaura un subárbol eliminado (inverso de `Remove`).
    Restore(RemovedSubtree),
    /// Mueve un elemento a otro agrupador o posición.
    Move { id: NodeId, parent: Option<NodeId>, index: usize },
    /// Reemplaza los datos generales de la obra.
    SetProjectInfo(Box<ProjectInfo>),
    /// Inverso de `SetProjectInfo`: restaura los datos anteriores sin volver a
    /// validarlos, para que deshacer funcione aunque la obra se haya abierto
    /// con datos incompletos.
    RestoreProjectInfo(Box<ProjectInfo>),
    /// Varios comandos que se deshacen como uno solo.
    Batch { label: String, commands: Vec<Command> },
}

/// Efecto visible de un comando, útil para que la interfaz ajuste la selección.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Effect {
    /// Elementos creados o restaurados.
    pub created: Vec<NodeId>,
    /// Elementos eliminados.
    pub removed: Vec<NodeId>,
}

impl Effect {
    fn merge(&mut self, other: Effect) {
        self.created.extend(other.created);
        self.removed.extend(other.removed);
    }
}

impl Command {
    /// Descripción breve para el historial y los mensajes.
    pub fn label(&self) -> String {
        match self {
            Command::SetField { field, .. } => format!("Editar {}", field.label().to_lowercase()),
            Command::Insert { node, .. } => {
                if node.is_group() {
                    "Insertar agrupador".into()
                } else {
                    "Insertar concepto".into()
                }
            }
            Command::InsertTree { nodes, .. } => format!("Pegar {} renglón(es)", nodes.len()),
            Command::Remove { .. } => "Eliminar".into(),
            Command::Restore(_) => "Restaurar".into(),
            Command::Move { .. } => "Mover".into(),
            Command::SetProjectInfo(_) | Command::RestoreProjectInfo(_) => "Modificar datos de la obra".into(),
            Command::Batch { label, .. } => label.clone(),
        }
    }

    /// Aplica el comando y devuelve `(inverso, efecto)`. Si falla, el
    /// documento queda sin cambios.
    pub fn apply(self, doc: &mut ProjectDocument) -> Result<(Command, Effect), AppError> {
        let budget = &mut doc.budget;
        Ok(match self {
            Command::SetField { id, field, value } => {
                let old = budget.set_field(id, field, value)?;
                (Command::SetField { id, field, value: old }, Effect::default())
            }
            Command::Insert { parent, index, node } => {
                let id = budget.insert(parent, index, node)?;
                (Command::Remove { id }, Effect { created: vec![id], removed: vec![] })
            }
            Command::InsertTree { parent, index, nodes } => {
                let count = nodes.len();
                // Pila de agrupadores abiertos: stack[d] es el padre de la profundidad d + 1.
                let mut stack: Vec<NodeId> = Vec::new();
                let mut tops: Vec<NodeId> = Vec::new();
                let mut created: Vec<NodeId> = Vec::new();
                let mut next_index = index;
                let mut failure: Option<AppError> = None;
                for (node, depth) in nodes {
                    if depth > stack.len() {
                        failure = Some(AppError::Invalid(format!(
                            "el renglón «{}» no tiene un agrupador que lo contenga",
                            node.description
                        )));
                        break;
                    }
                    stack.truncate(depth);
                    let is_group = node.is_group();
                    let result = if depth == 0 {
                        let r = budget.insert(parent, next_index, node);
                        next_index = next_index.map(|i| i + 1);
                        r
                    } else {
                        budget.insert(Some(stack[depth - 1]), None, node)
                    };
                    match result {
                        Ok(id) => {
                            if depth == 0 {
                                tops.push(id);
                            }
                            created.push(id);
                            if is_group {
                                stack.push(id);
                            }
                        }
                        Err(e) => {
                            failure = Some(e.into());
                            break;
                        }
                    }
                }
                if let Some(e) = failure {
                    // Atómico: se retira lo que alcanzó a insertarse.
                    for id in tops.into_iter().rev() {
                        let _ = budget.remove_subtree(id);
                    }
                    return Err(e);
                }
                let inverse = Command::Batch {
                    label: format!("Pegar {count} renglón(es)"),
                    commands: tops.into_iter().rev().map(|id| Command::Remove { id }).collect(),
                };
                (inverse, Effect { created, removed: vec![] })
            }
            Command::Remove { id } => {
                let removed = budget.remove_subtree(id)?;
                let ids = removed.nodes.iter().map(|n| n.id).collect();
                (Command::Restore(removed), Effect { created: vec![], removed: ids })
            }
            Command::Restore(subtree) => {
                let root = subtree.nodes.first().map(|n| n.id);
                let ids: Vec<NodeId> = subtree.nodes.iter().map(|n| n.id).collect();
                budget.restore_subtree(subtree)?;
                let root = root.ok_or_else(|| AppError::Invalid("subárbol vacío".into()))?;
                (Command::Remove { id: root }, Effect { created: ids, removed: vec![] })
            }
            Command::Move { id, parent, index } => {
                let (old_parent, old_index) = budget.move_node(id, parent, index)?;
                (Command::Move { id, parent: old_parent, index: old_index }, Effect::default())
            }
            Command::SetProjectInfo(info) => {
                let problems = info.problems();
                if !problems.is_empty() {
                    return Err(AppError::Invalid(problems.join(" ")));
                }
                let old = std::mem::replace(&mut doc.info, *info);
                (Command::RestoreProjectInfo(Box::new(old)), Effect::default())
            }
            Command::RestoreProjectInfo(info) => {
                let old = std::mem::replace(&mut doc.info, *info);
                (Command::RestoreProjectInfo(Box::new(old)), Effect::default())
            }
            Command::Batch { label, commands } => {
                let mut inverses = Vec::with_capacity(commands.len());
                let mut effect = Effect::default();
                for cmd in commands {
                    match cmd.apply(doc) {
                        Ok((inv, eff)) => {
                            inverses.push(inv);
                            effect.merge(eff);
                        }
                        Err(e) => {
                            // Revertir lo aplicado para que el lote sea atómico.
                            for inv in inverses.into_iter().rev() {
                                let _ = inv.apply(doc);
                            }
                            return Err(e);
                        }
                    }
                }
                inverses.reverse();
                (Command::Batch { label, commands: inverses }, effect)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_domain::{Money, Quantity};
    use rust_decimal_macros::dec;

    fn doc_with_group() -> (ProjectDocument, NodeId) {
        let mut d = ProjectDocument::default();
        let g = d.budget.insert(None, None, BudgetNode::group("01", "g")).unwrap();
        (d, g)
    }

    #[test]
    fn insert_then_inverse_restores_state() {
        let (mut d, g) = doc_with_group();
        let before = d.clone();
        let node = BudgetNode::concept("01.01", "c", "m", Quantity(dec!(1)), Money(dec!(1)));
        let (inv, eff) = Command::Insert { parent: Some(g), index: None, node }.apply(&mut d).unwrap();
        assert_eq!(eff.created.len(), 1);
        let (redo, _) = inv.apply(&mut d).unwrap();
        assert_eq!(d.budget.preorder(), before.budget.preorder());
        // Rehacer recupera el mismo identificador.
        let (_, eff2) = redo.apply(&mut d).unwrap();
        assert_eq!(eff2.created, eff.created);
    }

    #[test]
    fn failing_batch_is_atomic() {
        let (mut d, g) = doc_with_group();
        let before = d.clone();
        let batch = Command::Batch {
            label: "lote".into(),
            commands: vec![
                Command::SetField { id: g, field: NodeField::Description, value: NodeValue::Text("nuevo".into()) },
                Command::Remove { id: NodeId(999) },
            ],
        };
        assert!(batch.apply(&mut d).is_err());
        assert_eq!(d, before);
    }

    #[test]
    fn invalid_project_info_is_rejected() {
        let (mut d, _) = doc_with_group();
        let bad = ProjectInfo { name: String::new(), ..Default::default() };
        assert!(Command::SetProjectInfo(Box::new(bad)).apply(&mut d).is_err());
    }

    #[test]
    fn undo_restores_project_info_even_if_it_was_invalid() {
        // Obra abierta con datos que no pasan la validación (sin nombre).
        let (mut d, _) = doc_with_group();
        d.info.name.clear();
        let before = d.clone();
        let mut h = crate::history::History::new();
        let good = ProjectInfo { name: "Obra".into(), ..Default::default() };
        h.execute(Command::SetProjectInfo(Box::new(good)), &mut d).unwrap();
        assert_eq!(d.info.name, "Obra");
        h.undo(&mut d).unwrap();
        assert_eq!(d, before);
        h.redo(&mut d).unwrap();
        assert_eq!(d.info.name, "Obra");
    }
}
