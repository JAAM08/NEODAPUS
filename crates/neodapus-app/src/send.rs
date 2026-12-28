//! Enviar recursos de la obra a una biblioteca (diseño §4.2; `docs/PLAN_M1.2.6.md`, paso 7).
//!
//! Los que la biblioteca no tiene entran como nuevos; los que ya tiene se comparan y pasa
//! solo lo que se elige. La obra no cambia: ni siquiera se le pone la liga (D‑150).

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use chrono::{DateTime, Utc};
use neodapus_domain::{Resource, ResourceId};

use crate::carry::Matches;
use crate::command::Command;
use crate::compare::{self, Answers, Choice, Row};
use crate::document::ProjectDocument;
use crate::error::AppError;
use crate::ports::LibraryStore;
use crate::session::Session;
use crate::task::Control;
use crate::transfer::{self, Outcome, Pick, PreviewRow, Source};

/// Qué pasaría en la biblioteca con un recurso de la obra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// No está: entra como nuevo, o no puede entrar y dice por qué.
    New(PreviewRow),
    /// Ya está: estas son sus diferencias.
    There(Row),
    /// Otro de los elegidos ya es ese recurso de la biblioteca.
    Repeated { code: String, description: String, with: String },
}

/// Un recurso de la obra que se quiere enviar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub id: ResourceId,
    pub item: Item,
}

/// Compara con la biblioteca los recursos elegidos de la obra, en el mismo orden. `picks`
/// dice qué se hace con los nuevos.
pub fn review(library: &ProjectDocument, file_uid: &str, project: &Source<'_>, picks: &[Pick]) -> Vec<Sent> {
    let there = &library.catalog.resources;
    // También los homologados allá: se reconoce y se dice cuál lo sustituye.
    let by_uid: HashMap<&str, &Resource> = there.all().iter().map(|x| (x.uid.as_str(), x)).collect();
    // Los que se copiaron de esta biblioteca se reconocen por su liga, aunque aquí o allá
    // hayan cambiado de clave.
    let linked = |r: &Resource| {
        let o = r.origin.as_ref().filter(|o| o.library_file_uid == file_uid)?;
        by_uid.get(o.origin_uid.as_str()).copied()
    };
    let resource = |p: &Pick| project.catalog.resources.get(p.id);
    let rest: Vec<Pick> = picks.iter().filter(|p| resource(p).is_some_and(|r| linked(r).is_none())).copied().collect();
    let mut new = transfer::preview(library, &[*project], &rest).into_iter();
    let mut used: HashMap<ResourceId, String> = HashMap::new();
    let mut known = Matches::new();
    let mut out = Vec::with_capacity(picks.len());
    for pick in picks {
        let Some(r) = resource(pick) else { continue };
        let (x, identified) = match linked(r) {
            Some(x) => (x, true),
            None => {
                let row = new.next().expect("hay un renglón por cada uno");
                match &row.outcome {
                    Outcome::Exists { id, .. } => (there.get(*id).expect("está en la biblioteca"), false),
                    _ => {
                        out.push(Sent { id: r.id, item: Item::New(row) });
                        continue;
                    }
                }
            }
        };
        let item = match used.get(&x.id) {
            Some(with) => {
                Item::Repeated { code: r.code.clone(), description: r.description.clone(), with: with.clone() }
            }
            None => {
                used.insert(x.id, r.code.clone());
                Item::There(compare::pair_known(library, project, x, Some(r), identified, &mut known))
            }
        };
        out.push(Sent { id: r.id, item });
    }
    out
}

/// Bytes de documentos que llevan esos comandos.
pub fn document_bytes(commands: &[Command]) -> u64 {
    let of = |c: &Command| if let Command::ImportResources(i) = c { i.document_bytes() } else { 0 };
    commands.iter().map(of).sum()
}

/// Los comandos para la biblioteca. Vacío si no hay nada que enviar.
pub fn commands(
    library: &ProjectDocument,
    project: &Source<'_>,
    sent: &[Sent],
    choice: &Choice,
    answers: &Answers,
    fixed_amounts_accepted: bool,
    at: DateTime<Utc>,
) -> Vec<Command> {
    let rows: Vec<Row> =
        sent.iter().filter_map(|s| if let Item::There(r) = &s.item { Some(r.clone()) } else { None }).collect();
    let picks: Vec<Pick> =
        sent.iter().filter_map(|s| if let Item::New(r) = &s.item { Some(r.pick) } else { None }).collect();
    let update = compare::command(library, project, &rows, choice, answers, fixed_amounts_accepted, at);
    let import = transfer::command(library, false, &[*project], &picks, fixed_amounts_accepted, at);
    update.into_iter().chain(import).collect()
}

/// Aplica los comandos al archivo de la biblioteca y lo guarda una sola vez. Si algo falla,
/// si alguien la guardó mientras tanto o si en su lugar hay otra, el archivo queda como estaba.
/// Los documentos que se traen se leen y se comprueban antes.
pub fn write(
    store: &dyn LibraryStore,
    path: &Path,
    file_uid: &str,
    mut commands: Vec<Command>,
    control: &Control,
) -> Result<(), AppError> {
    for c in &mut commands {
        if let Command::ImportResources(i) = c {
            i.prepare(control).map_err(AppError::Invalid)?;
        }
    }
    let mut s = Session::open_library(store, path)?;
    if s.library_uid() != Some(file_uid) {
        return Err(AppError::Invalid("en su lugar hay otra biblioteca".into()));
    }
    for c in commands {
        s.execute(c)?;
    }
    s.save_job(None)?.run_library(store, control).map(drop)
}

/// Los recursos de la obra que conviene proponer a la biblioteca: los que siguen ahí y no
/// vinieron de una.
pub fn proposable(project: &ProjectDocument, ids: &BTreeSet<ResourceId>) -> Vec<ResourceId> {
    let all = &project.catalog.resources;
    ids.iter().copied().filter(|id| all.get(*id).is_some_and(|r| r.origin.is_none())).collect()
}
