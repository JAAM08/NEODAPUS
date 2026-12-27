//! Homologar recursos: qué se puede, qué cambia y el comando que lo hace
//! (`docs/PLAN_M1.2.7.md`, secciones 1 y 4). Nada se homologa solo.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_calc::CostTable;
use neodapus_domain::{
    Catalog, CostPart, MergeItem, MergeRequest, Money, PriceChange, PriceRecord, Quantity, Resource, ResourceId,
    missing_parts,
};

use crate::command::Command;
use crate::document::ProjectDocument;
use crate::error::AppError;
use crate::usage::{ResourceUse, UsageSource, UseSite, encode_moved};

/// Qué se puede afirmar de la fecha de un precio (precisión 2 del plan y decisión F).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateProof {
    /// No tiene precio.
    NoPrice,
    /// Entró aquí, o ya venía escrita en la obra de M1.1. No es una comprobación: solo
    /// quiere decir que nada en el archivo dice otra cosa.
    Usable,
    /// La puso el programa al abrir una obra de M1.1 que no la traía (D‑054).
    AutoSet,
    /// Llegó de una biblioteca o de otra obra.
    Imported,
    /// El archivo no permite saber si la puso alguien.
    Unproven,
}

impl DateProof {
    /// `true` si cuenta para proponer cuál se queda (RN‑55).
    pub fn counts(self) -> bool {
        self == Self::Usable
    }

    /// Lo que se dice junto a la fecha. `None` si no hay nada que decir.
    pub fn note(self) -> Option<&'static str> {
        match self {
            Self::NoPrice | Self::Usable => None,
            Self::AutoSet => Some("fecha puesta por el programa al abrir la obra anterior"),
            Self::Imported => Some("fecha sin comprobar: llegó de otro archivo"),
            Self::Unproven => Some("fecha sin comprobar"),
        }
    }
}

/// Clasifica la fecha del precio vigente. Mira todos los registros con esa fecha: con uno
/// que no la compruebe, no cuenta. No cambia nada.
pub fn date_proof(c: &Catalog, r: &Resource) -> DateProof {
    let Some(date) = r.cost_date() else { return DateProof::NoPrice };
    let linked = r.origin.as_ref().is_some_and(|o| o.copied_price_date == Some(date));
    if linked {
        return DateProof::Imported;
    }
    let records = c.prices.of(r.id).map(|h| h.records()).unwrap_or_default();
    let same: Vec<DateProof> = records
        .iter()
        .filter(|x| x.captured().is_some_and(|p| p.date == date))
        .filter_map(|x| record_proof(r, x, date))
        .collect();
    let has = |p| same.contains(&p);
    match () {
        () if same.is_empty() || has(DateProof::Unproven) => DateProof::Unproven,
        () if has(DateProof::Imported) => DateProof::Imported,
        () if has(DateProof::AutoSet) => DateProof::AutoSet,
        () => DateProof::Usable,
    }
}

/// `None` si el registro no dice nada propio: al deshacer solo regresa un precio anterior.
fn record_proof(r: &Resource, x: &PriceRecord, date: NaiveDate) -> Option<DateProof> {
    Some(match x.origin {
        PriceChange::Undo | PriceChange::Removed => return None,
        PriceChange::Library => DateProof::Imported,
        PriceChange::Correction => DateProof::Unproven,
        PriceChange::Migration => {
            // La fecha era la del equipo y la hora se guarda en tiempo universal.
            let days = (x.recorded_at.date_naive() - date).num_days().abs();
            match (days > 1, r.date) {
                (true, _) => DateProof::Usable,
                (false, None) => DateProof::AutoSet,
                (false, Some(_)) => DateProof::Unproven,
            }
        }
        _ if came_from_elsewhere(&x.note) => DateProof::Imported,
        _ => DateProof::Usable,
    })
}

/// La nota que deja copiar un recurso o tomar su precio de otro archivo.
fn came_from_elsewhere(note: &str) -> bool {
    ["Copiado de", "Precio de"]
        .iter()
        .any(|how| ["la biblioteca «", "la obra «"].iter().any(|from| note.starts_with(&format!("{how} {from}"))))
}

/// El que se propone que se quede: el de precio más reciente entre los que pueden serlo y
/// cuya fecha cuenta (RN‑55). `None` si hay empate o ninguna cuenta: elige el usuario.
pub fn proposed_target(c: &Catalog, ids: &[ResourceId]) -> Option<ResourceId> {
    let usable = ids
        .iter()
        .filter_map(|id| c.resources.get(*id))
        .filter(|r| c.target_block(r).is_none() && date_proof(c, r).counts())
        .filter_map(|r| Some((r.cost_date()?, r.id)));
    let mut dates: Vec<_> = usable.collect();
    dates.sort();
    dates.dedup();
    match dates.as_slice() {
        [.., (a, _), (b, _)] if a == b => None,
        [.., (_, id)] => Some(*id),
        [] => None,
    }
}

/// Los compuestos y matrices que contienen a un recurso, también a través de otros.
fn containers(doc: &ProjectDocument, usage: &dyn UsageSource, id: ResourceId) -> BTreeSet<ResourceId> {
    let (mut seen, mut next) = (BTreeSet::new(), VecDeque::from([id]));
    while let Some(x) = next.pop_front() {
        for u in usage.movable(doc, x) {
            if let UseSite::MatrixComponent { matrix } = u.site
                && seen.insert(matrix)
            {
                next.push_back(matrix);
            }
        }
    }
    seen
}

/// Por qué dos de esos recursos no se homologan: uno contiene al otro y el costo daría
/// vueltas sin fin.
fn containment(doc: &ProjectDocument, usage: &dyn UsageSource, a: ResourceId, b: ResourceId) -> Option<String> {
    let code = |id| doc.catalog.resources.get(id).map_or_else(String::new, |r| r.code.clone());
    let says = |outer, inner| Some(format!("«{}» contiene a «{}»; no se homologan entre sí", code(outer), code(inner)));
    if containers(doc, usage, a).contains(&b) {
        says(b, a)
    } else if containers(doc, usage, b).contains(&a) {
        says(a, b)
    } else {
        None
    }
}

/// Un uso que se mueve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovedUse {
    pub site: UseSite,
    pub quantity: Option<Quantity>,
    /// Importe de hoy y el que queda con el costo final del que se queda. `None` si no se
    /// puede calcular.
    pub before: Option<Money>,
    pub after: Option<Money>,
}

/// Un recurso por sustituir, en la vista previa.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeRow {
    pub resource: Resource,
    pub proof: DateProof,
    /// Por qué no se puede sustituir.
    pub block: Option<String>,
    /// Partes del precio que este tiene y el que se queda no: se aceptan una por una.
    pub missing: Vec<CostPart>,
    /// Partes que en el que se queda están escritas en cero y aquí no: solo se avisa.
    pub zeroed: Vec<CostPart>,
    pub uses: Vec<MovedUse>,
    /// Cotizaciones que hoy cuentan en el comparativo y dejarían de verse ahí.
    pub offers: usize,
}

/// Lo que pasaría al homologar. No cambia nada.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergePreview {
    pub target: Resource,
    pub proof: DateProof,
    /// Por qué ese no puede ser el que se queda.
    pub block: Option<String>,
    pub rows: Vec<MergeRow>,
}

pub fn preview(
    doc: &ProjectDocument,
    usage: &dyn UsageSource,
    costs: &CostTable,
    target: ResourceId,
    sources: &[ResourceId],
    today: NaiveDate,
) -> Option<MergePreview> {
    let c = &doc.catalog;
    let t = c.resources.get(target)?;
    let final_cost = |id| costs.get(id).and_then(|x| x.final_cost.as_ref().ok()).copied();
    let new_cost = final_cost(target);
    let offers = counting_offers(doc, sources, today);
    let part = |r: &Resource, p| r.price.and_then(|x| if p == CostPart::National { x.national } else { x.foreign });
    let rows = sources.iter().filter(|id| **id != target).filter_map(|id| c.resources.get(*id)).map(|r| {
        let block = Catalog::pair_block(t, r)
            .or_else(|| c.source_block(r))
            .or_else(|| containment(doc, usage, t.id, r.id))
            .or_else(|| {
                let others = sources.iter().filter(|x| **x != r.id && **x != target);
                others.into_iter().find_map(|x| containment(doc, usage, *x, r.id))
            });
        let zero = |p: &CostPart| part(t, *p).is_some_and(|m| m.is_zero()) && part(r, *p).is_some_and(|m| !m.is_zero());
        let moved = |u: ResourceUse| {
            let amount = |cost: Option<Money>| Some(Money(u.quantity?.0.checked_mul(cost?.0)?));
            let before = u.amount.or_else(|| amount(final_cost(r.id)));
            MovedUse { site: u.site, quantity: u.quantity, before, after: amount(new_cost) }
        };
        MergeRow {
            resource: r.clone(),
            proof: date_proof(c, r),
            block,
            missing: missing_parts(t, r),
            zeroed: [CostPart::National, CostPart::Foreign].into_iter().filter(zero).collect(),
            uses: usage.movable(doc, r.id).into_iter().map(moved).collect(),
            offers: offers.get(&r.id).copied().unwrap_or_default(),
        }
    });
    Some(MergePreview { target: t.clone(), proof: date_proof(c, t), block: c.target_block(t), rows: rows.collect() })
}

fn counting_offers(doc: &ProjectDocument, ids: &[ResourceId], today: NaiveDate) -> BTreeMap<ResourceId, usize> {
    let table = crate::quotes::compare(doc, ids, today);
    table.rows.iter().map(|r| (r.resource, r.offers.iter().filter(|o| o.counts()).count())).collect()
}

impl MergePreview {
    /// Los que se sustituirían: sin impedimento y, si al que se queda le falta una parte del
    /// precio, aceptados uno por uno.
    pub fn ready(&self, accepted: &BTreeSet<ResourceId>) -> Vec<&MergeRow> {
        let ok = |r: &&MergeRow| r.block.is_none() && (r.missing.is_empty() || accepted.contains(&r.resource.id));
        if self.block.is_some() { Vec::new() } else { self.rows.iter().filter(ok).collect() }
    }

    /// Los que esperan que se acepte lo que falta.
    pub fn waiting(&self, accepted: &BTreeSet<ResourceId>) -> usize {
        let waits = |r: &&MergeRow| r.block.is_none() && !r.missing.is_empty() && !accepted.contains(&r.resource.id);
        self.rows.iter().filter(waits).count()
    }

    /// Cuánto cambia el costo directo de los usos que se mueven. `None` si alguno no se
    /// puede calcular.
    pub fn effect(&self, accepted: &BTreeSet<ResourceId>) -> Option<Money> {
        let uses = self.ready(accepted).into_iter().flat_map(|r| &r.uses);
        uses.map(|u| Some(u.after?.0 - u.before?.0)).sum::<Option<_>>().map(Money)
    }

    /// El comando, con los que están listos. `None` si no hay ninguno.
    pub fn command(&self, accepted: &BTreeSet<ResourceId>, at: DateTime<Utc>) -> Option<Command> {
        let sources: Vec<MergeItem> = self
            .ready(accepted)
            .into_iter()
            .map(|r| MergeItem {
                expected: r.resource.clone(),
                missing_accepted: accepted.contains(&r.resource.id),
                // La sesión pone los usos de ese momento.
                moved_uses: String::new(),
            })
            .collect();
        (!sources.is_empty())
            .then(|| Command::MergeResources(Box::new(MergeRequest { target: self.target.clone(), sources, at })))
    }
}

/// Antes de homologar: comprueba que ninguno contenga a otro y escribe en el comando los
/// usos que se mueven, los diga quien los diga.
pub(crate) fn with_uses(cmd: Command, doc: &ProjectDocument, usage: &dyn UsageSource) -> Result<Command, AppError> {
    match cmd {
        Command::Batch { label, commands } => {
            let commands = commands.into_iter().map(|c| with_uses(c, doc, usage)).collect::<Result<_, _>>()?;
            Ok(Command::Batch { label, commands })
        }
        Command::MergeResources(mut m) => {
            let ids: Vec<ResourceId> = m.sources.iter().map(|s| s.expected.id).chain([m.target.id]).collect();
            for (i, a) in ids.iter().enumerate() {
                if let Some(why) = ids[i + 1..].iter().find_map(|b| containment(doc, usage, *a, *b)) {
                    return Err(AppError::Invalid(why));
                }
            }
            for s in &mut m.sources {
                let sites: Vec<UseSite> = usage.movable(doc, s.expected.id).iter().map(|u| u.site).collect();
                s.moved_uses = encode_moved(&sites);
            }
            Ok(Command::MergeResources(m))
        }
        other => Ok(other),
    }
}

/// Cómo revertir: la homologación vigente en la que se sustituyó un recurso.
pub fn revert_command(c: &Catalog, id: ResourceId, at: DateTime<Utc>) -> Option<Command> {
    c.merges.live_of_source(id).map(|m| Command::RevertMerge { id: m.id, at })
}

/// Los demás que regresan al revertir la homologación de un recurso: se revierte completa.
pub fn reverts_with(c: &Catalog, id: ResourceId) -> Vec<ResourceId> {
    let sources = c.merges.live_of_source(id).into_iter().flat_map(|m| m.sources.iter().map(|s| s.resource));
    sources.filter(|x| *x != id).collect()
}
