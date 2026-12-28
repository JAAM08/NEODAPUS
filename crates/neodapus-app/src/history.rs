//! Historial de deshacer/rehacer de la sesión.

use std::collections::BTreeMap;

use neodapus_domain::ResourceId;

use crate::command::{Command, Effect};
use crate::document::ProjectDocument;
use crate::error::AppError;

#[derive(Clone, Debug)]
struct Entry {
    label: String,
    inverse: Command,
    /// Solo cambió las columnas de una lista.
    columns: bool,
}

/// Pilas de deshacer y rehacer, con marca del punto guardado.
#[derive(Clone, Debug, Default)]
pub struct History {
    undo: Vec<Entry>,
    redo: Vec<Entry>,
    /// Profundidad de la pila de deshacer cuando se guardó. `None` si ese
    /// estado ya no es alcanzable.
    saved_depth: Option<usize>,
}

impl History {
    pub fn new() -> Self {
        Self { undo: Vec::new(), redo: Vec::new(), saved_depth: Some(0) }
    }

    /// Aplica un comando nuevo y lo registra.
    pub fn execute(&mut self, cmd: Command, doc: &mut ProjectDocument) -> Result<Effect, AppError> {
        let label = cmd.label();
        let columns = matches!(cmd, Command::SetResourceColumns { .. });
        let (inverse, effect) = cmd.apply(doc)?;
        // Sin cambios no se gasta un paso ni se pierde lo que se podía rehacer.
        if effect.unchanged {
            return Ok(effect);
        }
        if let Some(depth) = self.saved_depth
            && depth > self.undo.len()
        {
            self.saved_depth = None; // el estado guardado estaba en la pila de rehacer
        }
        self.redo.clear();
        self.undo.push(Entry { label, inverse, columns });
        Ok(effect)
    }

    pub fn undo(&mut self, doc: &mut ProjectDocument) -> Result<(String, Effect), AppError> {
        self.undo_with(doc, &BTreeMap::new())
    }

    /// Deshace dando otra clave a los recursos indicados (RN‑05).
    pub fn undo_with(
        &mut self,
        doc: &mut ProjectDocument,
        codes: &BTreeMap<ResourceId, String>,
    ) -> Result<(String, Effect), AppError> {
        let entry = self.undo.pop().ok_or(AppError::NothingToUndo)?;
        match entry.inverse.clone().with_codes(codes).and_then(|c| c.apply(doc)) {
            Ok((redo, effect)) => {
                self.redo.push(Entry { label: entry.label.clone(), inverse: redo, columns: entry.columns });
                Ok((entry.label, effect))
            }
            Err(e) => {
                self.undo.push(entry);
                Err(e)
            }
        }
    }

    pub fn redo(&mut self, doc: &mut ProjectDocument) -> Result<(String, Effect), AppError> {
        let entry = self.redo.pop().ok_or(AppError::NothingToRedo)?;
        match entry.inverse.clone().apply(doc) {
            Ok((undo, effect)) => {
                self.undo.push(Entry { label: entry.label.clone(), inverse: undo, columns: entry.columns });
                Ok((entry.label, effect))
            }
            Err(e) => {
                self.redo.push(entry);
                Err(e)
            }
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|e| e.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|e| e.label.as_str())
    }
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn mark_saved(&mut self) {
        self.saved_depth = Some(self.undo.len());
    }

    /// Lo guardado no es lo de ahora: queda pendiente hasta el siguiente guardado.
    pub fn mark_pending(&mut self) {
        self.saved_depth = None;
    }

    /// Como [`Self::is_dirty`], sin contar los cambios de columnas.
    pub(crate) fn is_dirty_beyond_columns(&self) -> bool {
        let Some(saved) = self.saved_depth else { return true };
        let now = self.undo.len();
        // Lo que separa lo guardado de lo actual: hecho después, o deshecho.
        let between = if saved <= now {
            &self.undo[saved..]
        } else {
            match self.redo.len().checked_sub(saved - now) {
                Some(from) => &self.redo[from..],
                None => return true,
            }
        };
        !between.iter().all(|e| e.columns)
    }

    pub fn is_dirty(&self) -> bool {
        self.saved_depth != Some(self.undo.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_domain::{BudgetNode, NodeField, NodeValue};

    #[test]
    fn undo_redo_and_dirty_tracking() {
        let mut doc = ProjectDocument::default();
        let mut h = History::new();
        assert!(!h.is_dirty());
        let eff = h
            .execute(Command::Insert { parent: None, index: None, node: BudgetNode::group("01", "a") }, &mut doc)
            .unwrap();
        let id = eff.created[0];
        h.execute(
            Command::SetField { id, field: NodeField::Description, value: NodeValue::Text("b".into()) },
            &mut doc,
        )
        .unwrap();
        assert!(h.is_dirty());
        h.mark_saved();
        assert!(!h.is_dirty());
        assert_eq!(h.undo_label(), Some("Editar descripción"));
        h.undo(&mut doc).unwrap();
        assert!(h.is_dirty());
        assert_eq!(doc.budget.get(id).unwrap().description, "a");
        h.redo(&mut doc).unwrap();
        assert!(!h.is_dirty(), "volver al punto guardado no deja cambios pendientes");
        assert_eq!(doc.budget.get(id).unwrap().description, "b");
        h.undo(&mut doc).unwrap();
        h.undo(&mut doc).unwrap();
        assert!(doc.budget.is_empty());
        assert!(matches!(h.undo(&mut doc), Err(AppError::NothingToUndo)));
        // Una acción nueva tras deshacer descarta el rehacer y el punto guardado.
        h.execute(Command::Insert { parent: None, index: None, node: BudgetNode::group("02", "c") }, &mut doc).unwrap();
        assert!(!h.can_redo());
        assert!(h.is_dirty());
        h.undo(&mut doc).unwrap();
        assert!(h.is_dirty(), "el estado guardado ya no es alcanzable");
    }

    #[test]
    fn failed_command_leaves_history_untouched() {
        let mut doc = ProjectDocument::default();
        let mut h = History::new();
        let r = h.execute(Command::Remove { id: neodapus_domain::NodeId(7) }, &mut doc);
        assert!(r.is_err());
        assert!(!h.can_undo());
        assert!(!h.is_dirty());
    }
}
