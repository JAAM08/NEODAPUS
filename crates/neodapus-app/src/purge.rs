//! «Depurar catálogo» (RN‑47; `docs/PLAN_M1.2.7.md`, decisión 5): qué recursos no se usan,
//! cuáles se pueden eliminar y cuáles solo desactivar. Nunca marca nada por su cuenta.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use neodapus_domain::text::natural_key;
use neodapus_domain::{AttachmentOwner, PriceHistory, RelatedInfo, ResourceId, ResourceKind, ResourceStatus};

use crate::command::Command;
use crate::document::ProjectDocument;
use crate::usage::UsageSource;

/// Uno que no se usa y tiene información relacionada: no se elimina.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub id: ResourceId,
    pub why: Vec<RelatedInfo>,
}

impl Kept {
    pub fn reason(&self) -> String {
        self.why.iter().map(|w| w.label()).collect::<Vec<_>>().join(", ")
    }
}

/// Los que no se usan, por catálogo y clave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unused {
    /// Sin información relacionada: se pueden eliminar.
    pub free: Vec<ResourceId>,
    /// Con información relacionada: solo se pueden desactivar. No salen los que ya lo están.
    pub kept: Vec<Kept>,
    /// Con información relacionada y ya inactivos: no hay nada que hacer con ellos.
    pub inactive: usize,
}

/// Lo que se puede depurar ahora. Los que se usan y los homologados no salen.
pub fn unused(doc: &ProjectDocument, usage: &dyn UsageSource) -> Unused {
    let c = &doc.catalog;
    // Lo mismo que `Catalog::related_info`, sin recorrer las cotizaciones por cada recurso.
    let mut why: BTreeMap<ResourceId, Vec<RelatedInfo>> = BTreeMap::new();
    let several = |id: &ResourceId| c.prices.of(*id).is_some_and(PriceHistory::has_several_prices);
    let priced = c.resources.all().iter().map(|r| r.id).filter(several);
    let quoted = c.quote_lines.all().iter().map(|l| l.resource);
    let attached = c.attachments.all().iter().filter_map(|a| match a.owner {
        AttachmentOwner::Resource(id) => Some(id),
        _ => None,
    });
    let merged =
        c.merges.all().iter().flat_map(|m| m.sources.iter().map(|s| s.resource).chain(std::iter::once(m.target)));
    let mut note = |ids: &mut dyn Iterator<Item = ResourceId>, info: RelatedInfo| {
        for id in ids.collect::<BTreeSet<_>>() {
            why.entry(id).or_default().push(info);
        }
    };
    note(&mut priced.into_iter(), RelatedInfo::PriceHistory);
    note(&mut quoted.into_iter(), RelatedInfo::Quotes);
    note(&mut attached.into_iter(), RelatedInfo::Attachments);
    note(&mut merged.into_iter(), RelatedInfo::Merges);

    let place = |k: ResourceKind| ResourceKind::ALL.iter().position(|x| *x == k);
    let mut all: Vec<_> = c.resources.all().iter().filter(|r| r.status != ResourceStatus::Merged).collect();
    all.sort_by_cached_key(|r| (place(r.kind), natural_key(&r.code), r.id));
    let mut out = Unused::default();
    for r in all.into_iter().filter(|r| usage.uses(doc, r.id).is_empty()) {
        match why.remove(&r.id) {
            None => out.free.push(r.id),
            Some(why) if r.status == ResourceStatus::Active => out.kept.push(Kept { id: r.id, why }),
            Some(_) => out.inactive += 1,
        }
    }
    out
}

/// Lo que se va marcando. Empieza vacío siempre.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    delete: BTreeSet<ResourceId>,
    deactivate: BTreeSet<ResourceId>,
}

impl Marks {
    pub fn holds(&self, id: ResourceId) -> bool {
        self.delete.contains(&id) || self.deactivate.contains(&id)
    }

    /// Marca o desmarca uno, para lo que se puede hacer con él. Los demás no se marcan.
    pub fn set(&mut self, all: &Unused, id: ResourceId, on: bool) {
        self.delete.remove(&id);
        self.deactivate.remove(&id);
        if on && all.free.contains(&id) {
            self.delete.insert(id);
        } else if on && all.kept.iter().any(|k| k.id == id) {
            self.deactivate.insert(id);
        }
    }

    /// Marca para eliminar los de `ids` que se pueden eliminar. Los que solo se desactivan
    /// se marcan uno por uno.
    pub fn all(&mut self, all: &Unused, ids: &[ResourceId]) {
        let free: BTreeSet<ResourceId> = all.free.iter().copied().collect();
        self.delete.extend(ids.iter().copied().filter(|id| free.contains(id)));
    }

    /// Los marcados para eliminar.
    pub fn deleted(&self) -> impl Iterator<Item = ResourceId> {
        self.delete.iter().copied()
    }

    /// Los marcados para desactivar.
    pub fn deactivated(&self) -> impl Iterator<Item = ResourceId> {
        self.deactivate.iter().copied()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Cuántos se eliminan y cuántos se desactivan.
    pub fn counts(&self) -> (usize, usize) {
        (self.delete.len(), self.deactivate.len())
    }

    /// Suelta lo marcado que ya no se puede hacer igual. `true` si soltó algo.
    pub fn keep_valid(&mut self, all: &Unused) -> bool {
        let before = self.counts();
        let free: BTreeSet<ResourceId> = all.free.iter().copied().collect();
        let kept: BTreeSet<ResourceId> = all.kept.iter().map(|k| k.id).collect();
        self.delete.retain(|id| free.contains(id));
        self.deactivate.retain(|id| kept.contains(id));
        before != self.counts()
    }

    /// Todo lo marcado en un solo paso de deshacer. `None` si no hay nada marcado.
    pub fn command(&self, at: DateTime<Utc>) -> Option<Command> {
        // Del último al primero: al catálogo le cuesta menos, y se nota con miles.
        let delete = self.delete.iter().rev().map(|id| Command::RemoveResource { id: *id });
        let status = ResourceStatus::Inactive;
        let off = self.deactivate.iter().map(|id| Command::SetResourceStatus { id: *id, status, at });
        let commands: Vec<Command> = delete.chain(off).collect();
        (!commands.is_empty())
            .then(|| Command::Batch { label: format!("Depurar {} recurso(s)", commands.len()), commands })
    }
}
