//! Los valores de los campos personalizados y los documentos de un recurso que se copia a otro
//! archivo (`docs/PLAN_M1.2.8.md` §4.6 y decisión 4).
//!
//! Copiar nunca crea ni cambia un campo: un valor pasa solo si el campo de destino es seguro,
//! porque el nombre coincide sin duda o porque lo eligió el usuario, y si es del mismo tipo,
//! formato y moneda y el valor cabe completo. De lo que no pasa se dice cuál es y por qué.
//! Los documentos solo van si se marca, y uno alterado o que no se puede leer detiene todo.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use neodapus_domain::attachments::{MAX_ATTACHMENTS_TOTAL, size_text};
use neodapus_domain::fields::{FieldMatch, NoPass, check_pass, match_field, similar_field};
use neodapus_domain::{
    Attachment, AttachmentOwner, Catalog, FileKind, Resource, ResourceField, ResourceFieldKind, ResourceId,
    ResourceKind, ResourceValue,
};
use serde::{Deserialize, Serialize};

use crate::attachments::{self, shown_name};
use crate::task::Control;
use crate::transfer::{Outcome, PreviewRow, Source};

/// Lo que se eligió llevar de un archivo, además de la ficha. Empieza sin nada marcado.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Carry {
    /// «Traer sus documentos».
    pub documents: bool,
    /// A qué campo va cada uno, si lo eligió el usuario: el del origen y la naturaleza del
    /// recurso, y el del destino. Vale solo para esa copia.
    pub fields: BTreeMap<(u64, ResourceKind), u64>,
}

impl Carry {
    /// Quita lo elegido sobre un campo que ya no es el mismo: `old` y `new` son el catálogo
    /// de origen y el de destino, antes y después de leerlos otra vez.
    pub fn keep_same(&mut self, old: (&Catalog, &Catalog), new: (&Catalog, &Catalog)) {
        let same = |a: &Catalog, b: &Catalog, id| a.fields.get(id).is_some() && a.fields.get(id) == b.fields.get(id);
        self.fields.retain(|(from, _), to| same(old.0, new.0, *from) && same(old.1, new.1, *to));
    }

    /// Elige a qué campo va uno, o ninguno.
    pub fn choose(&mut self, field: u64, kind: ResourceKind, to: Option<u64>) {
        match to {
            Some(to) => drop(self.fields.insert((field, kind), to)),
            None => drop(self.fields.remove(&(field, kind))),
        }
    }
}

/// Nada elegido.
pub static NOTHING: Carry = Carry { documents: false, fields: BTreeMap::new() };

/// Un valor que pasa, con las dos definiciones como se vieron al confirmar.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarriedValue {
    pub from: ResourceField,
    pub to: ResourceField,
    pub value: ResourceValue,
}

/// Qué pasa con un valor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Llega a ese campo.
    Passes(u64),
    /// Aquí no hay un campo que se le parezca.
    Missing,
    /// No es seguro cuál es: hay que elegirlo. Trae el que se parece, sin marcarlo.
    Choose { similar: Option<u64> },
    /// Otro campo del mismo recurso ya va a ese.
    Taken { to: u64, by: u64 },
    /// Ese campo no lo admite tal como viene.
    Refused { to: u64, why: NoPass },
}

/// Un campo del origen con valor y qué pasa con él.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueFate {
    /// El del origen.
    pub field: u64,
    pub fate: Fate,
}

impl ValueFate {
    /// Por qué se queda, con palabras. `None` si pasa.
    pub fn why(&self, here: &Catalog, there: &Catalog) -> Option<String> {
        let name = |c: &Catalog, id: u64| c.fields.get(id).map(|f| f.name.clone()).unwrap_or_default();
        Some(match &self.fate {
            Fate::Passes(_) => return None,
            Fate::Missing => "ese campo no existe aquí".into(),
            Fate::Choose { similar: Some(s) } => {
                format!("elija a qué campo va; se parece a «{}», pero no es el mismo nombre", name(here, *s))
            }
            Fate::Choose { similar: None } => "elija a qué campo va: hay más de uno con ese nombre".into(),
            Fate::Taken { to, by } => format!("a «{}» ya va «{}»", name(here, *to), name(there, *by)),
            Fate::Refused { to, why } => format!("en «{}», {why}", name(here, *to)),
        })
    }
}

/// Los campos del destino que se pueden elegir para un recurso de esa naturaleza.
pub fn choices(here: &Catalog, kind: ResourceKind) -> Vec<&ResourceField> {
    here.fields_for(kind).into_iter().filter(|f| f.kind != ResourceFieldKind::Formula).collect()
}

/// A qué campo corresponde cada uno del origen, por naturaleza. Se busca una vez y vale para
/// todos los recursos de la misma copia.
pub type Matches = HashMap<(u64, ResourceKind), FieldMatch>;

/// El que eligió el usuario, si vale para ese recurso.
fn chosen(here: &Catalog, source: &Source<'_>, f: &ResourceField, kind: ResourceKind) -> Option<u64> {
    let to = here.fields.get(*source.carry.fields.get(&(f.id, kind))?)?;
    (to.applies_to(kind) && to.kind != ResourceFieldKind::Formula).then_some(to.id)
}

fn matched(
    here: &Catalog,
    source: &Source<'_>,
    f: &ResourceField,
    kind: ResourceKind,
    known: &mut Matches,
) -> FieldMatch {
    let calculated = |id| here.fields.get(id).is_some_and(|x| x.kind == ResourceFieldKind::Formula);
    let twice = || match_field(&f.name, kind, source.catalog.fields.all()) == FieldMatch::Choose { similar: None };
    *known.entry((f.id, kind)).or_insert_with(|| match match_field(&f.name, kind, here.fields.all()) {
        // El otro archivo trae dos con ese nombre: tampoco se sabe cuál es el de aquí (D‑190).
        FieldMatch::Sure(_) if twice() => FieldMatch::Choose { similar: None },
        // Uno calculado no se puede elegir: se sugiere otro o ninguno.
        FieldMatch::Choose { similar: Some(s) } if calculated(s) => similar_field(&f.name, choices(here, kind))
            .map_or(FieldMatch::Missing, |x| FieldMatch::Choose { similar: Some(x.id) }),
        m => m,
    })
}

/// A qué campo del destino corresponde ese, elegido o sin duda.
pub(crate) fn target_of(
    here: &Catalog,
    source: &Source<'_>,
    f: &ResourceField,
    kind: ResourceKind,
    known: &mut Matches,
) -> Option<u64> {
    chosen(here, source, f, kind).or_else(|| match matched(here, source, f, kind, known) {
        FieldMatch::Sure(id) => Some(id),
        _ => None,
    })
}

/// Qué pasa con cada valor de `r`, en el orden de sus campos.
pub fn fates(here: &Catalog, source: &Source<'_>, r: &Resource, known: &mut Matches) -> Vec<ValueFate> {
    if r.values.is_empty() {
        return Vec::new();
    }
    let there = source.catalog;
    let own: Vec<(&ResourceField, &ResourceValue)> =
        there.fields_in_order().into_iter().filter_map(|f| Some((f, r.values.get(&f.id)?))).collect();
    let mut taken: HashMap<u64, u64> = HashMap::new();
    let mut out: BTreeMap<usize, Fate> = BTreeMap::new();
    // Primero los que coinciden solos: elegir otro a mano no les quita su lugar.
    for by_hand in [false, true] {
        for (i, (f, v)) in own.iter().enumerate() {
            let picked = chosen(here, source, f, r.kind);
            if picked.is_some() != by_hand {
                continue;
            }
            let to = match (picked, matched(here, source, f, r.kind, known)) {
                (Some(to), _) | (None, FieldMatch::Sure(to)) => to,
                (None, FieldMatch::Choose { similar }) => {
                    out.insert(i, Fate::Choose { similar });
                    continue;
                }
                (None, FieldMatch::Missing) => {
                    out.insert(i, Fate::Missing);
                    continue;
                }
            };
            let target = here.fields.get(to).expect("está en el catálogo");
            let fate = match (check_pass(f, target, v), taken.get(&to)) {
                (Err(why), _) => Fate::Refused { to, why },
                (Ok(()), Some(by)) => Fate::Taken { to, by: *by },
                (Ok(()), None) => {
                    taken.insert(to, f.id);
                    Fate::Passes(to)
                }
            };
            out.insert(i, fate);
        }
    }
    out.into_iter().map(|(i, fate)| ValueFate { field: own[i].0.id, fate }).collect()
}

/// Los valores que pasan, listos para viajar.
pub fn values(source: &Source<'_>, here: &Catalog, r: &Resource, fates: &[ValueFate]) -> Vec<CarriedValue> {
    let one = |f: &ValueFate| {
        let Fate::Passes(to) = f.fate else { return None };
        Some(CarriedValue {
            from: source.catalog.fields.get(f.field)?.clone(),
            to: here.fields.get(to)?.clone(),
            value: r.values.get(&f.field)?.clone(),
        })
    };
    fates.iter().filter_map(one).collect()
}

/// Los valores para la ficha del destino. Vuelve a comprobar todo: ninguna ruta mete uno que
/// la vista previa no dejaría pasar.
pub(crate) fn received(
    here: &Catalog,
    kind: ResourceKind,
    values: &[CarriedValue],
) -> Result<BTreeMap<u64, ResourceValue>, String> {
    let mut out = BTreeMap::new();
    for v in values {
        let name = &v.from.name;
        if here.fields.get(v.to.id) != Some(&v.to) {
            return Err(format!("el campo «{}» cambió mientras se veía la copia; revísela otra vez", v.to.name));
        }
        if !v.to.applies_to(kind) {
            return Err(format!("«{name}» no pasa: el campo «{}» no vale para ese recurso", v.to.name));
        }
        check_pass(&v.from, &v.to, &v.value).map_err(|why| format!("«{name}» no pasa: en «{}», {why}", v.to.name))?;
        if out.insert(v.to.id, v.value.clone()).is_some() {
            return Err(format!("dos valores van al campo «{}»", v.to.name));
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- el resumen de una copia

/// Qué pasa con los valores de un campo, en todos los recursos que se copian.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldReport {
    /// Lugar de su archivo en la lista de fuentes.
    pub source: usize,
    pub field: u64,
    pub name: String,
    pub kind: ResourceKind,
    /// A dónde van los que pasan.
    pub to: Option<u64>,
    /// El que eligió el usuario.
    pub chosen: Option<u64>,
    pub passes: usize,
    /// Los que se quedan, por motivo, con cuántos recursos.
    pub stays: Vec<(String, usize)>,
    /// Aquí no existe: se puede importar su definición.
    pub missing: bool,
    /// Falta que el usuario diga a cuál va.
    pub asks: bool,
}

/// El resumen de los campos con valor de lo que se copia como nuevo.
pub fn field_report(here: &Catalog, sources: &[Source<'_>], rows: &[PreviewRow]) -> Vec<FieldReport> {
    let copied = rows.iter().filter(|r| r.acts() && r.outcome == Outcome::Copy);
    report(here, sources, copied.map(|r| (r.pick.source, r.kind, r.values.as_slice())))
}

/// Lo mismo, de cualquier lista de recursos: el lugar de su archivo, su naturaleza y qué pasa
/// con sus valores.
pub fn report<'a>(
    here: &Catalog,
    sources: &[Source<'_>],
    resources: impl IntoIterator<Item = (usize, ResourceKind, &'a [ValueFate])>,
) -> Vec<FieldReport> {
    let mut out: BTreeMap<(usize, ResourceKind, usize), FieldReport> = BTreeMap::new();
    let order: Vec<HashMap<u64, usize>> = sources
        .iter()
        .map(|s| s.catalog.fields_in_order().iter().enumerate().map(|(i, f)| (f.id, i)).collect())
        .collect();
    for (at, kind, values) in resources {
        let source = &sources[at];
        for v in values {
            let Some(f) = source.catalog.fields.get(v.field) else { continue };
            let key = (at, kind, order[at].get(&f.id).copied().unwrap_or_default());
            let e = out.entry(key).or_insert_with(|| FieldReport {
                source: at,
                field: f.id,
                name: f.title(),
                kind,
                to: None,
                chosen: source.carry.fields.get(&(f.id, kind)).copied(),
                passes: 0,
                stays: Vec::new(),
                missing: false,
                asks: false,
            });
            match &v.fate {
                Fate::Passes(to) => (e.to, e.passes) = (Some(*to), e.passes + 1),
                fate => {
                    e.missing |= *fate == Fate::Missing;
                    e.asks |= matches!(fate, Fate::Choose { .. });
                    let why = v.why(here, source.catalog).unwrap_or_default();
                    match e.stays.iter_mut().find(|(w, _)| *w == why) {
                        Some((_, n)) => *n += 1,
                        None => e.stays.push((why, 1)),
                    }
                }
            }
        }
    }
    out.into_values().collect()
}

// ---------------------------------------------------------------- documentos

/// Los documentos de lo que se copia como nuevo, se traigan o no.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DocumentTotals {
    pub count: usize,
    pub bytes: u64,
    /// Cuántos ya hay en el archivo que recibe.
    pub here: u64,
}

impl DocumentTotals {
    pub fn of(here: &Catalog, rows: &[PreviewRow]) -> Self {
        let copied = rows.iter().filter(|r| r.acts() && r.outcome == Outcome::Copy);
        let (count, bytes) = copied.fold((0, 0), |(n, b), r| (n + r.documents.0, b + r.documents.1));
        Self { count, bytes, here: attachments::total_size(here) }
    }

    /// Por qué no caben, si es el caso.
    pub fn too_big(&self) -> Option<String> {
        let sum = self.here + self.bytes;
        (sum > MAX_ATTACHMENTS_TOTAL).then(|| {
            format!(
                "con esos documentos el archivo tendría {} y caben 300 MB: se pasa por {}",
                size_text(sum),
                size_text(sum - MAX_ATTACHMENTS_TOTAL)
            )
        })
    }
}

/// Cuántos documentos tiene cada recurso y cuánto pesan.
pub fn weights(c: &Catalog) -> HashMap<ResourceId, (usize, u64)> {
    let mut out: HashMap<ResourceId, (usize, u64)> = HashMap::new();
    for a in c.attachments.all() {
        if let AttachmentOwner::Resource(id) = a.owner {
            let e = out.entry(id).or_default();
            *e = (e.0 + 1, e.1 + a.data.len());
        }
    }
    out
}

/// Los documentos de un recurso como van a viajar: con su nombre, su descripción y su
/// contenido, sin nada de su archivo. Falta comprobarlos con [`prepare`].
pub(crate) fn documents(c: &Catalog, id: ResourceId) -> Vec<Attachment> {
    let own = attachments::of_owner(c, AttachmentOwner::Resource(id));
    own.map(|a| Attachment { id: 0, data: a.data.separate(), ..a.clone() }).collect()
}

/// Lee completos los documentos que se traen, comprueba que sean los que se guardaron y los
/// deja en la carpeta privada. Si uno no se puede leer o está alterado, no se copia nada: el
/// error es el mensaje.
pub(crate) fn prepare(
    code: &str,
    documents: &mut [Attachment],
    place: FileKind,
    control: &Control,
) -> Result<(), String> {
    for a in documents {
        attachments::take_in(a, place, control).map_err(|why| format!("en «{code}»: {why}"))?;
    }
    Ok(())
}

/// Lo que se ve de los documentos de un recurso al comparar: nombre, descripción y tamaño.
pub fn listed(c: &Catalog, id: ResourceId) -> Vec<(String, String, u64)> {
    let own = attachments::of_owner(c, AttachmentOwner::Resource(id));
    own.map(|a| (shown_name(&a.file_name), a.description.clone(), a.data.len())).collect()
}

/// Los campos del origen que aquí no existen, para ofrecer importarlos.
pub fn missing_definitions(report: &[FieldReport], source: usize) -> BTreeSet<u64> {
    report.iter().filter(|r| r.source == source && r.missing).map(|r| r.field).collect()
}
