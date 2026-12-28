//! Homologar recursos: qué se puede, qué cambia y el comando que lo hace
//! (`docs/PLAN_M1.2.7.md`, secciones 1 y 4). Nada se homologa solo.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_calc::CostTable;
use neodapus_domain::text::fold;
use neodapus_domain::{
    AttachmentOwner, Catalog, CostPart, MergeItem, MergeRequest, Money, PriceChange, PriceRecord, Quantity, Resource,
    ResourceId, ResourceStatus, missing_parts,
};

use crate::attachments;
use crate::command::Command;
use crate::document::ProjectDocument;
use crate::duplicates::{self, Difference};
use crate::error::AppError;
use crate::usage::{ResourceUse, UsageSource, UseSite, decode_moved, encode_moved};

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

/// La nota que deja copiar un recurso o tomar su precio de otro archivo, aunque después se
/// le haya escrito algo antes o alrededor.
fn came_from_elsewhere(note: &str) -> bool {
    let note = fold(note);
    ["copiado de la biblioteca", "copiado de la obra", "precio de la biblioteca «", "precio de la obra «"]
        .iter()
        .any(|says| note.contains(says))
}

/// Por qué no se propone cuál se queda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoProposal {
    /// Dos o más tienen la fecha más reciente.
    Tie,
    /// Ninguno tiene una fecha que cuente, o ninguno puede quedarse.
    NoDate,
}

impl NoProposal {
    pub fn text(self) -> &'static str {
        match self {
            Self::Tie => "No se propone ninguno: hay empate en la fecha más reciente que se puede comprobar",
            Self::NoDate => "No se propone ninguno: no hay una fecha de precio que se pueda tomar como reciente",
        }
    }
}

/// El que se propone que se quede: el de precio más reciente entre los que pueden serlo y
/// cuya fecha cuenta (RN‑55). Si hay empate o ninguna cuenta, elige el usuario.
pub fn propose(c: &Catalog, ids: impl IntoIterator<Item = ResourceId>) -> Result<ResourceId, NoProposal> {
    let usable = ids
        .into_iter()
        .filter_map(|id| c.resources.get(id))
        .filter(|r| c.target_block(r).is_none() && date_proof(c, r).counts())
        .filter_map(|r| Some((r.cost_date()?, r.id)));
    let mut dates: Vec<_> = usable.collect();
    dates.sort();
    dates.dedup();
    match dates.as_slice() {
        [.., (a, _), (b, _)] if a == b => Err(NoProposal::Tie),
        [.., (_, id)] => Ok(*id),
        [] => Err(NoProposal::NoDate),
    }
}

/// Lo que no pasa al que se conserva y sigue en el sustituido: los valores de sus campos
/// personalizados y sus documentos, por su nombre (M1.2.8, decisión 24).
pub fn left_out(c: &Catalog, r: &Resource) -> Option<String> {
    let named = |names: Vec<String>| names.iter().map(|n| format!("«{n}»")).collect::<Vec<_>>().join(", ");
    let fields: Vec<String> =
        c.fields_in_order().iter().filter(|f| r.values.contains_key(&f.id)).map(|f| f.name.clone()).collect();
    let owner = AttachmentOwner::Resource(r.id);
    let documents: Vec<String> =
        attachments::of_owner(c, owner).map(|a| attachments::shown_name(&a.file_name)).collect();
    let mut parts = Vec::new();
    match fields.len() {
        0 => {}
        1 => parts.push(format!("el valor del campo {}", named(fields))),
        _ => parts.push(format!("los valores de los campos {}", named(fields))),
    }
    match documents.len() {
        0 => {}
        1 => parts.push(format!("el documento {}", named(documents))),
        n => parts.push(format!("{n} documentos: {}", named(documents))),
    }
    (!parts.is_empty()).then(|| format!("Se quedan en «{}» y ahí se consultan: {}.", r.code, parts.join(", y ")))
}

/// Lo que se le dice al usuario de la propuesta. Si otro tiene un precio de fecha posterior
/// que no se tomó en cuenta, lo dice, con el motivo.
pub fn proposal_text(
    c: &Catalog,
    ids: impl IntoIterator<Item = ResourceId>,
    found: Result<ResourceId, NoProposal>,
) -> String {
    let chosen = match found {
        Err(why) => return format!("{}. Elija usted cuál se conserva.", why.text()),
        Ok(id) => c.resources.get(id),
    };
    let Some((r, date)) = chosen.and_then(|r| Some((r, r.cost_date()?))) else { return String::new() };
    let day = |d: NaiveDate| d.format("%d/%m/%Y");
    let later: Vec<String> = ids
        .into_iter()
        .filter_map(|id| c.resources.get(id))
        .filter_map(|x| Some((x, x.cost_date().filter(|d| *d > date)?)))
        .map(|(x, d)| {
            let why = if c.target_block(x).is_some() { "pero no puede quedarse" } else { "sin comprobar" };
            format!("«{}» tiene otra posterior, {}, {why}", x.code, day(d))
        })
        .collect();
    if later.is_empty() {
        return format!("Se propone «{}», el de precio más reciente ({}). Puede elegir otro.", r.code, day(date));
    }
    let more = later.len().saturating_sub(2);
    let more = if more > 0 { format!(" y {more} más") } else { String::new() };
    format!(
        "Se propone «{}», el de precio más reciente entre los que se pueden tomar en cuenta ({}). {}{more}. Puede \
         elegir otro.",
        r.code,
        day(date),
        later[..later.len().min(2)].join("; ")
    )
}

/// Como [`propose`], sin el motivo.
pub fn proposed_target(c: &Catalog, ids: &[ResourceId]) -> Option<ResourceId> {
    propose(c, ids.iter().copied()).ok()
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

/// Quién contiene a quién entre unos recursos. Se lee una sola vez, para poder revisar miles
/// sin comparar todos contra todos.
struct Containment<'a> {
    doc: &'a ProjectDocument,
    /// De cada uno, los de la lista que lo contienen y los que contiene.
    around: BTreeMap<ResourceId, (BTreeSet<ResourceId>, BTreeSet<ResourceId>)>,
}

impl<'a> Containment<'a> {
    fn read(doc: &'a ProjectDocument, usage: &dyn UsageSource, ids: &BTreeSet<ResourceId>) -> Self {
        let mut around: BTreeMap<ResourceId, (BTreeSet<_>, BTreeSet<_>)> = BTreeMap::new();
        for id in ids {
            for outer in containers(doc, usage, *id).into_iter().filter(|x| ids.contains(x)) {
                around.entry(*id).or_default().0.insert(outer);
                around.entry(outer).or_default().1.insert(*id);
            }
        }
        Self { doc, around }
    }

    /// Por qué no se homologa con alguno de esos: uno contiene al otro y el costo daría
    /// vueltas sin fin.
    fn block(&self, id: ResourceId, with: impl Fn(ResourceId) -> bool) -> Option<String> {
        let (outer, inner) = self.around.get(&id)?;
        let code = |id| self.doc.catalog.resources.get(id).map_or_else(String::new, |r| r.code.clone());
        let says = |outer, inner| format!("«{}» contiene a «{}»; no se homologan entre sí", code(outer), code(inner));
        let found = |set: &BTreeSet<ResourceId>| set.iter().copied().find(|x| with(*x));
        found(outer).map(|x| says(x, id)).or_else(|| found(inner).map(|x| says(id, x)))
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
    /// En qué se distingue del que se queda: primero lo de aquel y después lo de este.
    pub differences: Vec<Difference>,
}

/// Algo que conviene ver de un renglón antes de terminar, sin tener que elegirlo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub text: String,
    /// Puede cambiar un importe o decir que no son el mismo.
    pub serious: bool,
}

/// Las diferencias que por sí solas dicen que podrían no ser el mismo recurso.
const SERIOUS: [&str; 9] = [
    "Aislamiento",
    "Aislamiento por confirmar",
    "Aislamiento que no se reconoce",
    "Pared",
    "Medidas",
    "Color",
    "Marca",
    "Modelo",
    "Compuesto",
];
/// Lo distinto en la descripción que no es una medida ni un dato conocido.
const WORDS: &str = "Otras palabras";

impl MergeRow {
    /// Lo que trae este frente al que se queda, lo más importante primero.
    pub fn notices(&self) -> Vec<Notice> {
        let mut out = Vec::new();
        let mut say = |serious, text: String| out.push(Notice { text, serious });
        let name = |p: &CostPart| if *p == CostPart::National { "nacional" } else { "extranjero" };
        for p in &self.missing {
            say(true, format!("El que se conserva no tiene costo {}", name(p)));
        }
        for p in &self.zeroed {
            say(true, format!("Su costo {} quedaría en cero", name(p)));
        }
        let shown = |d: &Difference| match (&d.b, &d.a) {
            (Some(b), Some(a)) if a == b => format!("{}: {b}, en los dos", d.label),
            (Some(b), Some(a)) => format!("{}: {b}, y se conserva {a}", d.label),
            (Some(b), None) => format!("{}: {b}, y el que se conserva no lo dice", d.label),
            (None, a) => format!("{}: no lo dice, y se conserva {}", d.label, a.as_deref().unwrap_or("—")),
        };
        for d in self.differences.iter().filter(|d| SERIOUS.contains(&d.label)) {
            say(true, shown(d));
        }
        if self.offers > 0 {
            let many = if self.offers == 1 { "cotización vigente deja" } else { "cotizaciones vigentes dejan" };
            say(true, format!("{} {many} de contar", self.offers));
        }
        if let Some(n) = self.proof.note() {
            let mut n = n.to_string();
            n[..1].make_ascii_uppercase();
            say(true, n);
        }
        for d in self.differences.iter().filter(|d| d.label == WORDS) {
            say(false, shown(d));
        }
        let rest: Vec<String> = self
            .differences
            .iter()
            .filter(|d| !SERIOUS.contains(&d.label) && d.label != WORDS)
            .map(|d| d.label.to_lowercase())
            .collect();
        if !rest.is_empty() {
            say(false, format!("También es distinto en: {}", rest.join(", ")));
        }
        out
    }

    /// Si se distingue en algo que podría decir que no es el mismo.
    pub fn differs(&self) -> bool {
        self.differences.iter().any(|d| SERIOUS.contains(&d.label) || d.label == WORDS)
    }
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
    let marked = sources.iter().copied().collect();
    preview_of(doc, usage, costs, target, sources, &marked, today)
}

/// La vista previa de una lista donde solo algunos están marcados: que uno contenga a otro
/// solo importa frente al que se queda y a los marcados.
fn preview_of(
    doc: &ProjectDocument,
    usage: &dyn UsageSource,
    costs: &CostTable,
    target: ResourceId,
    list: &[ResourceId],
    marked: &BTreeSet<ResourceId>,
    today: NaiveDate,
) -> Option<MergePreview> {
    let c = &doc.catalog;
    let t = c.resources.get(target)?;
    let final_cost = |id| costs.get(id).and_then(|x| x.final_cost.as_ref().ok()).copied();
    let new_cost = final_cost(target);
    let offers = counting_offers(doc, list, today);
    let part = |r: &Resource, p| r.price.and_then(|x| if p == CostPart::National { x.national } else { x.foreign });
    let replaced = c.replaced();
    let reading = neodapus_calc::similarity::read(&t.description);
    let within = Containment::read(doc, usage, &list.iter().copied().chain([target]).collect());
    let rows = list.iter().filter(|id| **id != target).filter_map(|id| c.resources.get(*id)).map(|r| {
        let block = Catalog::pair_block(t, r)
            .or_else(|| c.source_block_with(&replaced, r))
            .or_else(|| within.block(r.id, |x| x == t.id))
            .or_else(|| within.block(r.id, |x| marked.contains(&x)));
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
            differences: duplicates::compare_with(c, t, &reading, r).differences,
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

/// Lo que se va eligiendo al homologar: cuáles, quién se queda y qué se aceptó.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    /// Los que se están viendo, en su orden.
    items: Vec<ResourceId>,
    /// Los marcados para sustituirse.
    included: BTreeSet<ResourceId>,
    target: Option<ResourceId>,
    /// Los que se aceptaron aunque al que se queda le falte una parte del precio.
    accepted: BTreeSet<ResourceId>,
    /// Los que se quieren quitar («Reemplazar por otro recurso»): ninguno se queda.
    replacing: BTreeSet<ResourceId>,
}

/// Un recurso de la lista frente al que se queda.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftRow {
    pub included: bool,
    pub accepted: bool,
    pub merge: MergeRow,
}

impl DraftRow {
    /// Marcado, sin impedimento, y falta aceptar la parte del precio que se perdería.
    pub fn waits(&self) -> bool {
        self.included && self.merge.block.is_none() && !self.merge.missing.is_empty() && !self.accepted
    }

    /// Se sustituiría.
    pub fn acts(&self) -> bool {
        self.included && self.merge.block.is_none() && !self.waits()
    }
}

/// Lo elegido, visto con los datos de ahora.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    /// Solo con los marcados: lo que pasaría.
    pub preview: MergePreview,
    /// Todos los demás de la lista, marcados o no.
    pub rows: Vec<DraftRow>,
}

impl Review {
    /// Los marcados que no se van a sustituir: tienen un impedimento o no se aceptó lo que se
    /// pierde de su precio. Los demás sí se homologan (decisión 2).
    pub fn left_out(&self) -> Vec<&DraftRow> {
        self.rows.iter().filter(|r| r.included && !r.acts()).collect()
    }
}

impl Draft {
    /// `marked`: si ya los eligió el usuario. Los de «Duplicados posibles» empiezan sin
    /// marcar: que se parezcan no quiere decir que sean el mismo.
    pub fn new(ids: impl IntoIterator<Item = ResourceId>, marked: bool) -> Self {
        let mut seen = BTreeSet::new();
        let items: Vec<ResourceId> = ids.into_iter().filter(|id| seen.insert(*id)).collect();
        let included = if marked { items.iter().copied().collect() } else { BTreeSet::new() };
        Self { items, included, ..Self::default() }
    }

    /// Para reemplazar estos por otro.
    pub fn replacing(ids: &[ResourceId]) -> Self {
        Self { replacing: ids.iter().copied().collect(), ..Self::new(ids.iter().copied(), true) }
    }

    pub fn items(&self) -> &[ResourceId] {
        &self.items
    }

    pub fn target(&self) -> Option<ResourceId> {
        self.target
    }

    /// Marcado para sustituirse.
    pub fn is_included(&self, id: ResourceId) -> bool {
        self.included.contains(&id)
    }

    /// Es uno de los que se quieren reemplazar.
    pub fn is_replaced(&self, id: ResourceId) -> bool {
        self.replacing.contains(&id)
    }

    pub fn is_replacing(&self) -> bool {
        !self.replacing.is_empty()
    }

    pub fn holds(&self, id: ResourceId) -> bool {
        self.items.contains(&id)
    }

    /// Lo agrega ya marcado, o lo quita. Los que se quieren reemplazar no se quitan.
    pub fn toggle(&mut self, id: ResourceId) {
        if let Some(at) = self.items.iter().position(|x| *x == id) {
            if self.replacing.contains(&id) {
                return;
            }
            self.items.remove(at);
            self.included.remove(&id);
            self.accepted.remove(&id);
            if self.target == Some(id) {
                self.choose(None);
            }
        } else {
            self.items.push(id);
            self.included.insert(id);
        }
    }

    /// Marca o desmarca uno para sustituirse. Al desmarcarlo se olvida lo aceptado.
    pub fn include(&mut self, id: ResourceId, on: bool) {
        if on && self.items.contains(&id) {
            self.included.insert(id);
        } else {
            self.included.remove(&id);
            self.accepted.remove(&id);
        }
    }

    pub fn accept(&mut self, id: ResourceId, on: bool) {
        if on {
            self.accepted.insert(id)
        } else {
            self.accepted.remove(&id)
        };
    }

    /// Por qué ese no puede quedarse. `None` si puede.
    pub fn target_block(&self, c: &Catalog, id: ResourceId) -> Option<String> {
        let r = c.resources.get(id)?;
        if self.replacing.contains(&id) {
            return Some(format!("«{}» es el que se va a reemplazar", r.code));
        }
        c.target_block(r)
    }

    /// Elige cuál se queda. Lo aceptado era frente a otro, así que se olvida.
    pub fn choose(&mut self, id: Option<ResourceId>) {
        if self.target != id {
            self.accepted.clear();
        }
        self.target = id;
    }

    /// Propone cuál se queda entre los que pueden. Al reemplazar uno por otro, es el otro.
    pub fn propose(&mut self, c: &Catalog) -> Result<ResourceId, NoProposal> {
        let can: Vec<ResourceId> =
            self.items.iter().copied().filter(|id| self.target_block(c, *id).is_none()).collect();
        let found = match can.as_slice() {
            [only] if self.is_replacing() => Ok(*only),
            _ => propose(c, can),
        };
        self.choose(found.ok());
        found
    }

    /// Quita los que ya no están en el catálogo. `true` si quitó alguno.
    pub fn prune(&mut self, c: &Catalog) -> bool {
        let before = self.items.len();
        self.items.retain(|id| c.resources.get(*id).is_some());
        let items = &self.items;
        self.included.retain(|id| items.contains(id));
        self.accepted.retain(|id| items.contains(id));
        self.replacing.retain(|id| items.contains(id));
        if self.target.is_some_and(|t| !items.contains(&t)) {
            self.choose(None);
        }
        before != self.items.len()
    }

    /// Con lo aceptado olvidado: los datos cambiaron y hay que revisar otra vez.
    pub fn forget_accepted(&mut self) {
        self.accepted.clear();
    }

    pub fn review(
        &self,
        doc: &ProjectDocument,
        usage: &dyn UsageSource,
        costs: &CostTable,
        today: NaiveDate,
    ) -> Option<Review> {
        let target = self.target?;
        let marked: BTreeSet<ResourceId> = self.included.iter().copied().filter(|id| *id != target).collect();
        let all = preview_of(doc, usage, costs, target, &self.items, &marked, today)?;
        let main = all.rows.iter().filter(|r| marked.contains(&r.resource.id)).cloned().collect();
        let rows = all.rows.iter().map(|r| {
            let id = r.resource.id;
            DraftRow { included: marked.contains(&id), accepted: self.accepted.contains(&id), merge: r.clone() }
        });
        let rows = rows.collect();
        Some(Review { rows, preview: MergePreview { rows: main, ..all } })
    }

    /// El comando de lo revisado. `None` si no hay nada que hacer. El que no se acepta no se
    /// sustituye; los demás sí (decisión 2).
    pub fn command(&self, review: &Review, at: DateTime<Utc>) -> Option<Command> {
        let blocked = self.target.is_none_or(|t| self.replacing.contains(&t));
        if blocked { None } else { review.preview.command(&self.accepted, at) }
    }

    /// Cuánto cambiaría el costo directo.
    pub fn effect(&self, review: &Review) -> Option<Money> {
        review.preview.effect(&self.accepted)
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
            let within = Containment::read(doc, usage, &ids.iter().copied().collect());
            if let Some(why) = ids.iter().find_map(|id| within.block(*id, |_| true)) {
                return Err(AppError::Invalid(why));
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

/// Un recurso que regresa al revertir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevertRow {
    pub resource: Resource,
    /// Cómo queda: como estaba antes de homologarse.
    pub back_to: ResourceStatus,
    /// Los usos que regresan a él: su importe con el que se quedó y el que tendrían otra vez.
    pub uses: Vec<MovedUse>,
}

/// Lo que pasaría al revertir. No cambia nada.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevertPreview {
    pub id: u64,
    pub merged_at: DateTime<Utc>,
    /// El que se quedó; sigue como está.
    pub target: Resource,
    /// Todos los de esa homologación: se revierte completa (RN‑54).
    pub rows: Vec<RevertRow>,
}

impl RevertPreview {
    /// Cuánto cambia el costo directo. `None` si algún uso no se puede calcular.
    pub fn effect(&self) -> Option<Money> {
        let uses = self.rows.iter().flat_map(|r| &r.uses);
        uses.map(|u| Some(u.after?.0 - u.before?.0)).sum::<Option<_>>().map(Money)
    }
}

/// La vista previa de revertir la homologación en la que se sustituyó `id`.
pub fn revert_preview(
    doc: &ProjectDocument,
    usage: &dyn UsageSource,
    costs: &CostTable,
    id: ResourceId,
) -> Option<RevertPreview> {
    let c = &doc.catalog;
    let m = c.merges.live_of_source(id)?;
    let target = c.resources.get(m.target)?.clone();
    let final_cost = |id| costs.get(id).and_then(|x| x.final_cost.as_ref().ok()).copied();
    let now = usage.movable(doc, m.target);
    let rows = m.sources.iter().filter_map(|s| {
        let sites = decode_moved(&s.moved_uses);
        let back = |u: &ResourceUse| {
            let amount = |cost: Option<Money>| Some(Money(u.quantity?.0.checked_mul(cost?.0)?));
            let before = u.amount.or_else(|| amount(final_cost(m.target)));
            MovedUse { site: u.site, quantity: u.quantity, before, after: amount(final_cost(s.resource)) }
        };
        Some(RevertRow {
            resource: c.resources.get(s.resource)?.clone(),
            back_to: s.previous_status,
            uses: now.iter().filter(|u| sites.contains(&u.site)).map(back).collect(),
        })
    });
    Some(RevertPreview { id: m.id, merged_at: m.merged_at, target, rows: rows.collect() })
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
