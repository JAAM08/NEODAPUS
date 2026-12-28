//! Homologación de recursos: uno se queda y sustituye a los demás (RN‑50 a RN‑55 de
//! `docs/DISEÑO_M1.2.md`, `docs/PLAN_M1.2.7.md`).
//!
//! Aquí están el registro, las reglas que no dependen de la pantalla y cómo se regresa.
//! Ningún camino toma, convierte ni cambia un precio: solo cambian el estado de los
//! sustituidos, a quién apuntan, su hora de actualización y el registro.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::{Deref, DerefMut};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, whole_second};
use crate::currency::CostPart;
use crate::error::DomainError;
use crate::quotes::same_unit;
use crate::resource::{Resource, ResourceId, ResourceKind, ResourceStatus};
use crate::table::{Entity, Table};

/// Registro de una homologación: auditoría permanente (RN‑53, RN‑54).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeRecord {
    pub id: u64,
    pub target: ResourceId,
    pub merged_at: DateTime<Utc>,
    /// Fecha en que se revirtió; el registro se conserva.
    pub reverted_at: Option<DateTime<Utc>>,
    /// Con qué claves se hizo: se siguen viendo aunque después cambien.
    pub note: String,
    pub sources: Vec<MergeSource>,
}

/// Recurso sustituido en una homologación.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeSource {
    pub resource: ResourceId,
    /// Estado al que regresa si se revierte (activo o inactivo).
    pub previous_status: ResourceStatus,
    /// Usos movidos, en JSON.
    pub moved_uses: String,
}

impl Entity for MergeRecord {
    const WHAT: &'static str = "homologaciones";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    fn check(&self) -> Result<(), DomainError> {
        let fail = |reason: &str| Err(DomainError::InvalidValue { field: "homologación", reason: reason.into() });
        let ids: BTreeSet<_> = self.sources.iter().map(|s| s.resource).collect();
        if ids.is_empty() || ids.len() != self.sources.len() {
            return fail("debe tener al menos un origen y ninguno repetido");
        }
        if ids.contains(&self.target) {
            return fail("el destino no puede ser uno de los orígenes");
        }
        if self.sources.iter().any(|s| s.previous_status == ResourceStatus::Merged) {
            return fail("un origen ya homologado no se puede homologar otra vez");
        }
        Ok(())
    }
}

impl MergeRecord {
    /// `true` si no se ha revertido.
    pub fn is_live(&self) -> bool {
        self.reverted_at.is_none()
    }
}

/// Los registros de homologación, y cuáles tiene ya el archivo: lo guardado no se borra ni
/// se vuelve a abrir, solo se anota su reversión.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(from = "Table<MergeRecord>", into = "Table<MergeRecord>")]
pub struct MergeBook {
    table: Table<MergeRecord>,
    /// Los que están en el archivo, y si ahí ya están revertidos. No es contenido de la obra.
    in_file: BTreeMap<u64, bool>,
}

impl PartialEq for MergeBook {
    fn eq(&self, o: &Self) -> bool {
        self.table == o.table
    }
}
impl Eq for MergeBook {}

/// Lo leído de un archivo.
impl From<Table<MergeRecord>> for MergeBook {
    fn from(table: Table<MergeRecord>) -> Self {
        let mut b = Self { table, in_file: BTreeMap::new() };
        b.mark_saved();
        b
    }
}
impl From<MergeBook> for Table<MergeRecord> {
    fn from(b: MergeBook) -> Self {
        b.table
    }
}
impl Deref for MergeBook {
    type Target = Table<MergeRecord>;
    fn deref(&self) -> &Self::Target {
        &self.table
    }
}
impl DerefMut for MergeBook {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.table
    }
}

impl MergeBook {
    pub(crate) fn mark_saved(&mut self) {
        self.in_file = self.kept();
    }

    /// El archivo tiene ahora lo de `written`.
    pub(crate) fn mark_saved_as(&mut self, written: &Self) {
        self.in_file = written.kept();
    }

    /// Qué homologaciones hay y si ya se deshicieron.
    fn kept(&self) -> BTreeMap<u64, bool> {
        self.table.all().iter().map(|m| (m.id, !m.is_live())).collect()
    }

    /// La homologación vigente en la que se sustituyó un recurso.
    pub fn live_of_source(&self, id: ResourceId) -> Option<&MergeRecord> {
        self.table.all().iter().find(|m| m.is_live() && m.sources.iter().any(|s| s.resource == id))
    }

    /// Las homologaciones vigentes en las que un recurso se quedó.
    pub fn live_of_target(&self, id: ResourceId) -> impl Iterator<Item = &MergeRecord> {
        self.table.all().iter().filter(move |m| m.is_live() && m.target == id)
    }

    /// Todos los registros donde aparece un recurso, el más reciente primero.
    pub fn of(&self, id: ResourceId) -> Vec<&MergeRecord> {
        let named = |m: &&MergeRecord| m.target == id || m.sources.iter().any(|s| s.resource == id);
        self.table.all().iter().rev().filter(named).collect()
    }
}

/// Uno de los que se sustituyen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeItem {
    /// Como estaba en la vista previa: si cambió, no se homologa.
    pub expected: Resource,
    /// Se aceptó que al que se queda le falta una parte del precio que este sí tiene.
    pub missing_accepted: bool,
    /// Usos que se mueven, en JSON.
    pub moved_uses: String,
}

/// Homologación por hacer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeRequest {
    /// El que se queda, como estaba en la vista previa.
    pub target: Resource,
    pub sources: Vec<MergeItem>,
    pub at: DateTime<Utc>,
}

/// Cómo estaban un registro y los recursos que nombra: con esto se deshace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeState {
    pub id: u64,
    /// `None` si no existía.
    pub record: Option<MergeRecord>,
    pub resources: Vec<MergeStanding>,
}

/// Estado de un recurso, sin su ficha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeStanding {
    pub id: ResourceId,
    pub status: ResourceStatus,
    pub merged_into: Option<ResourceId>,
    pub updated: Option<DateTime<Utc>>,
}

/// A qué recurso lleva una clave (precisión 3 del plan de M1.2.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodeOwner {
    /// Nadie la tiene.
    Free,
    /// Un solo recurso vigente. `own` si es también su propia clave; si no, es la de uno
    /// que sustituyó.
    One { id: ResourceId, own: bool },
    /// Varios posibles: no se elige ninguno.
    Several(Vec<ResourceId>),
}

fn refuse(why: String) -> DomainError {
    DomainError::Protected(why)
}

/// Las partes del precio que un sustituido tiene y el que se queda no. Un cero escrito es
/// una parte que existe (decisión 2).
pub fn missing_parts(target: &Resource, source: &Resource) -> Vec<CostPart> {
    let has = |r: &Resource, part| {
        r.price.is_some_and(|p| match part {
            CostPart::National => p.national.is_some(),
            CostPart::Foreign => p.foreign.is_some(),
        })
    };
    let all = [CostPart::National, CostPart::Foreign];
    all.into_iter().filter(|p| has(source, *p) && !has(target, *p)).collect()
}

impl Catalog {
    fn label_of(&self, id: ResourceId) -> String {
        self.resources.get(id).map_or_else(|| format!("#{}", id.0), |r| format!("«{}»", r.code))
    }

    /// A quiénes sustituye cada uno, para no recorrer el catálogo por cada recurso.
    pub fn replaced(&self) -> HashMap<ResourceId, Vec<ResourceId>> {
        let mut out: HashMap<ResourceId, Vec<ResourceId>> = HashMap::new();
        for r in self.resources.all() {
            if let Some(t) = r.merged_into {
                out.entry(t).or_default().push(r.id);
            }
        }
        out
    }

    /// Los recursos vigentemente sustituidos por este.
    pub fn replaced_by(&self, id: ResourceId) -> Vec<ResourceId> {
        self.resources.all().iter().filter(|r| r.merged_into == Some(id)).map(|r| r.id).collect()
    }

    /// Por qué un recurso no puede cambiar de unidad: otros están homologados en él, y con
    /// otra unidad sus usos se leerían mal (§8.6).
    pub(crate) fn merged_unit_block(&self, id: ResourceId) -> Option<String> {
        let list = self.replaced_by(id);
        let first = self.label_of(*list.first()?);
        let more = if list.len() > 1 { format!(" y {} más", list.len() - 1) } else { String::new() };
        Some(format!("sustituye a {first}{more}; revierta la homologación para cambiar la unidad"))
    }

    /// Por qué un recurso no puede ser el que se queda. `None` si puede.
    pub fn target_block(&self, r: &Resource) -> Option<String> {
        match r.status {
            ResourceStatus::Active => None,
            ResourceStatus::Inactive => {
                Some(format!("«{}» está inactivo y recibiría usos nuevos; reactívelo primero", r.code))
            }
            ResourceStatus::Merged => Some(self.merged_reason(r)),
        }
    }

    /// Por qué un recurso no se puede sustituir por ningún otro. `None` si puede.
    pub fn source_block(&self, r: &Resource) -> Option<String> {
        self.source_block_with(&self.replaced(), r)
    }

    /// Como [`Self::source_block`], con lo que ya se leyó en [`Self::replaced`].
    pub fn source_block_with(&self, replaced: &HashMap<ResourceId, Vec<ResourceId>>, r: &Resource) -> Option<String> {
        if r.status == ResourceStatus::Merged {
            return Some(self.merged_reason(r));
        }
        let list = replaced.get(&r.id).map_or(&[][..], Vec::as_slice);
        let names: Vec<String> = list.iter().take(3).map(|id| self.label_of(*id)).collect();
        let more = if list.len() > 3 { "…" } else { "" };
        (!list.is_empty()).then(|| {
            let that = if list.len() == 1 { "esa homologación" } else { "esas homologaciones" };
            format!("«{}» sustituye a {}{more}. Primero revierta {that}", r.code, names.join(", "))
        })
    }

    /// Quién sustituye a un homologado, para decirlo: «lo sustituye «B»». `None` si no lo está.
    pub fn replacement_text(&self, r: &Resource) -> Option<String> {
        let t = self.resources.get(r.merged_into?)?;
        let off = if t.status == ResourceStatus::Inactive { ", que está inactivo" } else { "" };
        Some(format!("lo sustituye «{}»{off}", t.code))
    }

    /// Los que tienen la misma clave que otro vigente desde una obra anterior. Un sustituido
    /// ya no cuenta: su clave lleva al que se quedó.
    pub fn repeats_code(&self, r: &Resource) -> bool {
        let current = |id: ResourceId| self.resources.get(id).is_some_and(|x| x.status != ResourceStatus::Merged);
        current(r.id) && self.resources.same_code(r.id).into_iter().any(current)
    }

    fn merged_reason(&self, r: &Resource) -> String {
        let by = r.merged_into.map_or_else(String::new, |t| format!(" en {}", self.label_of(t)));
        format!("«{}» ya está homologado{by}", r.code)
    }

    /// Por qué dos recursos no son homologables entre sí: su naturaleza o su unidad (RN‑51).
    pub fn pair_block(target: &Resource, source: &Resource) -> Option<String> {
        if target.id == source.id {
            return Some(format!("«{}» no se homologa en sí mismo", source.code));
        }
        if target.kind != source.kind {
            return Some(format!(
                "«{}» es de {} y «{}» de {}: solo se homologan recursos de la misma naturaleza",
                source.code,
                source.kind.catalog_label(),
                target.code,
                target.kind.catalog_label()
            ));
        }
        (!same_unit(&target.unit, &source.unit)).then(|| {
            format!(
                "«{}» está en «{}» y «{}» en «{}»: las unidades son distintas y no se convierten",
                source.code, source.unit, target.code, target.unit
            )
        })
    }

    /// Homologa: el destino se queda y los demás quedan sustituidos (RN‑53). Todos o
    /// ninguno; si falla, nada cambia. Devuelve el registro nuevo.
    pub fn merge_resources(&mut self, m: &MergeRequest) -> Result<u64, DomainError> {
        let target = self.unchanged(&m.target)?;
        if let Some(why) = self.target_block(target) {
            return Err(refuse(why));
        }
        let mut sources = Vec::with_capacity(m.sources.len());
        let replaced = self.replaced();
        for x in &m.sources {
            let r = self.unchanged(&x.expected)?;
            if let Some(why) = Self::pair_block(target, r).or_else(|| self.source_block_with(&replaced, r)) {
                return Err(refuse(why));
            }
            if !x.missing_accepted && !missing_parts(target, r).is_empty() {
                return Err(refuse(format!(
                    "a «{}» le falta una parte del precio que «{}» sí tiene; hay que aceptarlo antes",
                    target.code, r.code
                )));
            }
            sources.push(MergeSource { resource: r.id, previous_status: r.status, moved_uses: x.moved_uses.clone() });
        }
        // En el orden en que se leen del archivo.
        sources.sort_by_key(|s| s.resource);
        let record = MergeRecord {
            id: 0,
            target: target.id,
            merged_at: whole_second(m.at),
            reverted_at: None,
            note: self.codes_note(target, &sources),
            sources,
        };
        let standing = |s: &MergeSource| MergeStanding {
            id: s.resource,
            status: ResourceStatus::Merged,
            merged_into: Some(record.target),
            updated: Some(record.merged_at),
        };
        let after: Vec<_> = record.sources.iter().map(standing).collect();
        let id = self.merges.add(record)?;
        self.set_standings(&after);
        Ok(id)
    }

    /// Las claves con que se hace la homologación.
    fn codes_note(&self, target: &Resource, sources: &[MergeSource]) -> String {
        let codes: Vec<String> = sources.iter().map(|s| self.label_of(s.resource)).collect();
        format!("Claves al homologar: {} en «{}»", codes.join(", "), target.code)
    }

    fn unchanged(&self, expected: &Resource) -> Result<&Resource, DomainError> {
        match self.resources.get(expected.id) {
            Some(r) if r == expected => Ok(r),
            Some(_) => Err(refuse(format!("«{}» cambió mientras se veía; revíselo otra vez", expected.code))),
            None => Err(refuse(format!("«{}» ya no existe; revíselo otra vez", expected.code))),
        }
    }

    /// Revierte una homologación completa: cada sustituido regresa a como estaba y el
    /// registro se queda con su fecha (RN‑54).
    pub fn revert_merge(&mut self, id: u64, at: DateTime<Utc>) -> Result<(), DomainError> {
        let m = self.merges.get(id).ok_or(DomainError::NotFound { what: MergeRecord::WHAT, id })?.clone();
        if !m.is_live() {
            return Err(refuse("esa homologación ya se revirtió".into()));
        }
        for s in &m.sources {
            let ok = self.resources.get(s.resource).is_some_and(|r| r.merged_into == Some(m.target));
            if !ok {
                let code = self.label_of(s.resource);
                return Err(refuse(format!(
                    "{code} ya no está homologado como dice el registro; no se puede revertir"
                )));
            }
        }
        let at = whole_second(at);
        let after: Vec<_> = m.sources.iter().map(|s| released(s, Some(at))).collect();
        self.merges.replace(MergeRecord { reverted_at: Some(at), ..m })?;
        self.set_standings(&after);
        Ok(())
    }

    /// Cómo están ahora un registro (exista o no) y esos recursos.
    pub fn merge_state(&self, id: u64, resources: impl IntoIterator<Item = ResourceId>) -> MergeState {
        let standing = |id| {
            self.resources.get(id).map(|r| MergeStanding {
                id,
                status: r.status,
                merged_into: r.merged_into,
                updated: r.updated,
            })
        };
        MergeState {
            id,
            record: self.merges.get(id).cloned(),
            resources: resources.into_iter().filter_map(standing).collect(),
        }
    }

    /// Regresa un registro y sus recursos a un estado anterior (deshacer o rehacer), y dice
    /// cómo volver y lo que conviene avisar.
    ///
    /// - Lo que no ha llegado al archivo se quita o se repone tal cual.
    /// - Una homologación guardada no se quita: se revierte y su registro se conserva.
    /// - Una reversión guardada no se borra: se hace una homologación nueva, con su propio
    ///   registro (RN‑54).
    /// - Si ya no son de la misma naturaleza y unidad, porque algo guardado cita la de
    ///   ahora, no se homologan otra vez y se avisa: los pasos anteriores siguen disponibles.
    ///
    /// Si falla, nada cambia.
    pub fn return_merge(
        &mut self,
        state: MergeState,
        at: DateTime<Utc>,
    ) -> Result<(MergeState, Option<String>), DomainError> {
        let MergeState { id, record, resources } = state;
        let ids: Vec<ResourceId> = resources.iter().map(|x| x.id).collect();
        let replaced = self.replaced();
        for x in &resources {
            if let Some(why) = self.standing_misfit(&replaced, x)? {
                let now = self.merge_state(id, ids);
                return Ok((now, Some(format!("No se homologaron otra vez: {why}."))));
            }
        }
        // Al soltarlos, el registro que cuenta es el vigente: si se deshizo una reversión que
        // ya estaba guardada, es uno nuevo y no el primero.
        let releases = resources.iter().all(|x| x.merged_into.is_none());
        let live = ids.iter().find_map(|x| self.merges.live_of_source(*x)).map(|m| m.id);
        let (id, record) = match live {
            Some(now) if releases && now != id => (now, None),
            _ => (id, record),
        };
        let before = self.merge_state(id, ids.iter().copied());
        let at = whole_second(at);
        let saved = self.merges.in_file.get(&id).copied();
        let kept = "su registro ya estaba guardado y se conserva".to_string();
        let (inverse, notice) = match (record, saved) {
            // Quitar una que el archivo ya tiene: queda revertida.
            (None, Some(_)) => {
                let now = self.merges.get(id).cloned().ok_or(DomainError::NotFound { what: MergeRecord::WHAT, id })?;
                let notice = now.is_live().then(|| format!("La homologación se revirtió; {kept}."));
                let reverted_at = now.reverted_at.or(Some(at));
                self.merges.replace(MergeRecord { reverted_at, ..now })?;
                (before, notice)
            }
            (None, None) => {
                if self.merges.get(id).is_some() {
                    self.merges.remove(id)?;
                }
                (before, None)
            }
            // Volver a abrir una que el archivo ya tiene revertida: es una nueva.
            (Some(m), Some(true)) if m.is_live() => {
                let new = self.merges.add(MergeRecord { merged_at: at, ..m })?;
                let before = MergeState { id: new, record: None, resources: before.resources };
                (before, Some("Se homologó otra vez, con un registro nuevo: la reversión ya estaba guardada.".into()))
            }
            (Some(m), _) => {
                self.merges.put_back(m)?;
                (before, None)
            }
        };
        self.set_standings(&resources);
        Ok((inverse, notice))
    }

    /// Que ese estado siga siendo posible: el que sustituye existe y no hay una cadena. Si
    /// solo cambió su naturaleza o su unidad, contesta por qué ya no se juntan.
    fn standing_misfit(
        &self,
        replaced: &HashMap<ResourceId, Vec<ResourceId>>,
        x: &MergeStanding,
    ) -> Result<Option<String>, DomainError> {
        let r = self.resources.get(x.id).ok_or(DomainError::NotFound { what: "recursos", id: x.id.0 })?;
        let Some(t) = x.merged_into else { return Ok(None) };
        let target = self.resources.get(t).ok_or(DomainError::NotFound { what: "recursos", id: t.0 })?;
        if target.status == ResourceStatus::Merged {
            return Err(refuse(self.merged_reason(target)));
        }
        if r.status != ResourceStatus::Merged
            && let Some(why) = self.source_block_with(replaced, r)
        {
            return Err(refuse(why));
        }
        Ok(Self::pair_block(target, r))
    }

    fn set_standings(&mut self, list: &[MergeStanding]) {
        for x in list {
            self.resources.set_standing(x);
        }
    }

    /// A quién lleva una clave: cada sustituido se cambia por el que lo sustituyó. No se
    /// guarda; al revertir deja de llevar.
    pub fn code_owner(&self, kind: ResourceKind, code: &str) -> CodeOwner {
        let holders = self.resources.with_code(kind, code);
        let current = |id: &ResourceId| self.resources.get(*id).and_then(|r| r.merged_into).unwrap_or(*id);
        let owners: BTreeSet<ResourceId> = holders.iter().map(current).collect();
        match owners.len() {
            0 => CodeOwner::Free,
            1 => {
                let id = *owners.first().expect("hay uno");
                CodeOwner::One { id, own: holders.contains(&id) }
            }
            _ => CodeOwner::Several(owners.into_iter().collect()),
        }
    }

    /// Cada sustituido apunta a un recurso de su naturaleza y unidad que no está, a su vez,
    /// homologado (§8.6), y su registro vigente dice lo mismo: sin él no se podría revertir
    /// (RN‑54). Un archivo que no cumple no se abre.
    pub(crate) fn check_merges(&self) -> Result<(), DomainError> {
        let bad = |reason: String| Err(DomainError::InvalidValue { field: "homologación", reason });
        let mut recorded: HashMap<ResourceId, ResourceId> = HashMap::new();
        for m in self.merges.all().iter().filter(|m| m.is_live()) {
            for s in &m.sources {
                let same = self.resources.get(s.resource).is_some_and(|r| r.merged_into == Some(m.target));
                let (code, target) = (self.label_of(s.resource), self.label_of(m.target));
                if !same {
                    return bad(format!("el registro dice que {code} está homologado en {target}, y el recurso no"));
                }
                if recorded.insert(s.resource, m.target).is_some() {
                    return bad(format!("{code} tiene dos registros vigentes de su homologación en {target}"));
                }
            }
        }
        for r in self.resources.all() {
            let Some(t) = r.merged_into.and_then(|t| self.resources.get(t)) else { continue };
            let why = match t.status {
                ResourceStatus::Merged => Some(format!(
                    "«{}» está homologado en «{}», que a su vez está homologado: no se admiten cadenas",
                    r.code, t.code
                )),
                _ if !recorded.contains_key(&r.id) => Some(format!(
                    "«{}» está homologado en «{}» y no hay un registro vigente que lo diga",
                    r.code, t.code
                )),
                _ => Self::pair_block(t, r),
            };
            if let Some(why) = why {
                return bad(why);
            }
        }
        Ok(())
    }
}

/// Un sustituido que deja de serlo.
fn released(s: &MergeSource, updated: Option<DateTime<Utc>>) -> MergeStanding {
    MergeStanding { id: s.resource, status: s.previous_status, merged_into: None, updated }
}
