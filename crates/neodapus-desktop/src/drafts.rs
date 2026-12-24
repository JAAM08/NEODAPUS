//! Lo que se escribió y no se ha aplicado: la nota de un renglón, una fórmula general
//! y los Parámetros del proyecto. No está en la obra, así que «guardada» no lo incluye.
//! Antes de cerrar se pregunta si se aplica, se descarta o se cancela el cierre (N-02).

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

/// Pregunta de los cambios sin aplicar, con la acción que espera la respuesta.
pub struct DraftsPrompt {
    pub action: Action,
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

    /// Aplica todo lo pendiente. Primero lo revisa completo: si algo no es válido no
    /// aplica nada y dice cuál es.
    pub fn apply_drafts(&mut self) -> Result<(), String> {
        let mut ready = Vec::new();
        for d in self.drafts() {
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
                let rest = if n == 0 { "No se aplicó nada" } else { "Solo se aplicó una parte" };
                return Err(format!("{rest}. {label}: no se pudo aplicar; el motivo está en Mensajes."));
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
                self.dialogs.drafts = Some(DraftsPrompt { action, error: None });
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

    pub fn drafts_answered(&mut self, ctx: &egui::Context, answer: DraftsAnswer) {
        let Some(mut prompt) = self.dialogs.drafts.take() else { return };
        match answer {
            DraftsAnswer::Cancel => {}
            DraftsAnswer::Apply => match self.apply_drafts() {
                Ok(()) => self.dispatch(ctx, prompt.action),
                Err(e) => {
                    self.log.warn(format!("No se cerró. {e}"));
                    prompt.error = Some(e);
                    self.dialogs.drafts = Some(prompt);
                }
            },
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
