//! Lo que se escribió y no se ha aplicado: la nota de un renglón, una fórmula general
//! y los Parámetros del proyecto. No está en la obra, así que «guardada» no lo incluye.
//! Antes de cerrar se pregunta si se aplica, se descarta o se cancela el cierre (N-02), y
//! lo mismo al pasar a otro renglón o a otra fórmula, que lo sustituiría (N-06).

use neodapus_app::Command;
use neodapus_calc::parse_cost_formula;
use neodapus_domain::{CostPart, NodeField, NodeId, NodeValue, ResourceKind};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::views::cost_formulas::part_label;

/// Nota en captura en el panel inferior.
#[derive(Clone, Debug)]
pub struct NoteDraft {
    pub id: NodeId,
    pub text: String,
    /// La nota que tenía el renglón al empezar.
    pub original: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Draft {
    Note { id: NodeId, text: String },
    Formula { kind: ResourceKind, part: CostPart, text: String },
    Params,
}

/// Qué se perdería con la acción que espera la respuesta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftScope {
    /// Todo: se cierra la obra o el programa.
    All,
    /// Solo la nota: se pasa a otro renglón.
    Note,
    /// Solo la fórmula: se abre otra o se cierra el editor.
    Formula,
}

impl DraftScope {
    fn has(self, d: &Draft) -> bool {
        match self {
            DraftScope::All => true,
            DraftScope::Note => matches!(d, Draft::Note { .. }),
            DraftScope::Formula => matches!(d, Draft::Formula { .. }),
        }
    }
}

/// Pregunta de los cambios sin aplicar, con la acción que espera la respuesta.
pub struct DraftsPrompt {
    pub action: Action,
    pub scope: DraftScope,
    /// Por qué no se pudo aplicar.
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftsAnswer {
    Apply,
    Discard,
    Cancel,
}

impl NeoApp {
    /// Lo escrito y no aplicado, esté o no a la vista.
    pub fn drafts(&self) -> Vec<Draft> {
        let Some(doc) = self.session.as_ref().map(|s| s.doc()) else { return Vec::new() };
        let mut out = Vec::new();
        if let Some(n) = &self.views.notes
            && let Some(node) = doc.budget.get(n.id)
            && n.text != node.notes
            && n.text != n.original
        {
            out.push(Draft::Note { id: n.id, text: n.text.clone() });
        }
        if self.dialogs.project.as_ref().is_some_and(|d| d.changed()) {
            out.push(Draft::Params);
        }
        let st = &self.views.cost_formulas;
        if let Some((kind, part)) = st.editing
            && st.text.trim() != doc.catalog.formulas.get(kind, part).unwrap_or_default()
            && st.text != st.original
        {
            out.push(Draft::Formula { kind, part, text: st.text.trim().to_string() });
        }
        out
    }

    pub fn drafts_in(&self, scope: DraftScope) -> Vec<Draft> {
        self.drafts().into_iter().filter(|d| scope.has(d)).collect()
    }

    pub fn draft_label(&self, d: &Draft) -> String {
        match d {
            Draft::Note { id, .. } => {
                let node = self.session.as_ref().and_then(|s| s.doc().budget.get(*id));
                let name = node.map(|n| format!("{} {}", n.code, n.description)).unwrap_or_default();
                let short: String = name.trim().chars().take(60).collect();
                format!("Nota de «{}»", short.trim_end())
            }
            Draft::Formula { kind, part, .. } => format!("{} de {}", part_label(*part), kind.catalog_label()),
            Draft::Params => "Parámetros del proyecto".into(),
        }
    }

    /// Los nombres de lo que falta aplicar, en una línea.
    pub fn drafts_text(&self) -> Option<String> {
        let names: Vec<String> = self.drafts().iter().map(|d| self.draft_label(d)).collect();
        (!names.is_empty()).then(|| names.join("; "))
    }

    /// Aplica lo pendiente. Primero lo revisa completo: si algo no es válido no aplica
    /// nada y dice cuál es.
    pub fn apply_drafts(&mut self, scope: DraftScope) -> Result<(), String> {
        let mut ready = Vec::new();
        for d in self.drafts_in(scope) {
            let label = self.draft_label(&d);
            let command = match &d {
                Draft::Note { id, text } => {
                    Ok(Command::SetField { id: *id, field: NodeField::Notes, value: NodeValue::Text(text.clone()) })
                }
                Draft::Formula { kind, part, text } => {
                    let check = if text.is_empty() { Ok(()) } else { parse_cost_formula(*part, text).map(|_| ()) };
                    check.map_err(|e| e.to_string()).map(|()| Command::SetCostFormula {
                        kind: *kind,
                        part: *part,
                        expression: text.clone(),
                    })
                }
                Draft::Params => match (self.dialogs.project.as_mut(), self.session.as_ref()) {
                    (Some(dialog), Some(s)) => dialog.try_accept(s.doc()),
                    _ => continue,
                },
            };
            ready.push((d, command.map_err(|e| format!("No se aplicó nada. {label}: {e}"))?, label));
        }
        for (n, (d, command, label)) in ready.into_iter().enumerate() {
            if self.execute(command).is_none() {
                return Err(not_applied(n, &label));
            }
            match d {
                Draft::Note { .. } => self.views.notes = None,
                Draft::Formula { .. } => self.views.cost_formulas.editing = None,
                Draft::Params => self.dialogs.project = None,
            }
        }
        Ok(())
    }

    /// Detiene la acción si con ella se perdería algo, y lo pregunta: primero lo que no
    /// se ha aplicado y después lo que no se ha guardado.
    pub fn asks_before_leaving(&mut self, action: Action) -> bool {
        if !self.drafts_discarded && !self.drafts().is_empty() {
            if self.dialogs.drafts.is_none() && self.confirm_discard.is_none() {
                self.dialogs.drafts = Some(DraftsPrompt { action, scope: DraftScope::All, error: None });
            }
            return true;
        }
        if self.would_lose_work() {
            if self.confirm_discard.is_none() {
                self.confirm_discard = Some(action);
                self.dialogs.confirm_open = true;
            }
            return true;
        }
        false
    }

    /// Antes de sustituir la nota o la fórmula que se escribe: si falta aplicarla, lo
    /// pregunta y no hace la acción todavía.
    pub fn asks_before_replacing(&mut self, scope: DraftScope, action: Action) -> bool {
        if self.drafts_in(scope).is_empty() {
            return false;
        }
        if self.dialogs.drafts.is_none() && self.confirm_discard.is_none() {
            self.dialogs.drafts = Some(DraftsPrompt { action, scope, error: None });
        }
        true
    }

    /// Olvida lo escrito en ese lugar.
    fn forget_drafts(&mut self, scope: DraftScope) {
        match scope {
            DraftScope::All => {}
            DraftScope::Note => self.views.notes = None,
            DraftScope::Formula => self.views.cost_formulas.editing = None,
        }
    }

    pub fn drafts_answered(&mut self, ctx: &egui::Context, answer: DraftsAnswer) {
        let Some(mut prompt) = self.dialogs.drafts.take() else { return };
        match answer {
            // Quedarse donde estaba: el renglón de la nota vuelve a ser el activo.
            DraftsAnswer::Cancel => match prompt.scope {
                DraftScope::All => {}
                DraftScope::Note => {
                    if let Some(id) = self.views.notes.as_ref().map(|n| n.id) {
                        self.views.budget.select_only(id);
                        self.views.budget.scroll_to = Some(id);
                    }
                }
                DraftScope::Formula => self.views.cost_formulas.request_focus = true,
            },
            DraftsAnswer::Apply => match self.apply_drafts(prompt.scope) {
                Ok(()) => self.dispatch(ctx, prompt.action),
                Err(e) => {
                    let what = if prompt.scope == DraftScope::All { "No se cerró. " } else { "" };
                    self.log.warn(format!("{what}{e}"));
                    prompt.error = Some(e);
                    self.dialogs.drafts = Some(prompt);
                }
            },
            DraftsAnswer::Discard if prompt.scope != DraftScope::All => {
                self.forget_drafts(prompt.scope);
                self.dispatch(ctx, prompt.action);
            }
            DraftsAnswer::Discard => {
                // Sigue escrito hasta que la acción ocurra: todavía se puede cancelar en
                // la pregunta de guardar.
                self.drafts_discarded = true;
                self.dispatch(ctx, prompt.action);
                self.drafts_discarded = self.confirm_discard.is_some();
            }
        }
    }
}

/// Lo que se dice cuando la obra rechaza uno, después de aplicar `done`.
fn not_applied(done: usize, label: &str) -> String {
    let rest = if done == 0 { "No se aplicó nada" } else { "Solo se aplicó una parte" };
    format!("{rest}. {label}: no se pudo aplicar; el motivo está en Mensajes.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notice_says_whether_something_was_applied() {
        assert_eq!(
            not_applied(0, "Nota de «A»"),
            "No se aplicó nada. Nota de «A»: no se pudo aplicar; el motivo está en Mensajes."
        );
        assert!(not_applied(1, "Nota de «A»").starts_with("Solo se aplicó una parte. Nota de «A»"));
    }
}
