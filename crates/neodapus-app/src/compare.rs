//! Comparar los recursos de dos archivos y pasar de uno a otro solo los datos que se elijan:
//! de la biblioteca a la obra que los copió, y de la obra a la biblioteca (diseño §4.2 y
//! §6.9; bitácora D‑150).
//!
//! Nada se elige solo y lo que no se marca no cambia. Un aviso solo avisa.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use chrono::{DateTime, Utc};
use neodapus_calc::costing;
use neodapus_domain::fields::check_pass;
use neodapus_domain::{
    CapturedPrice, Catalog, CostPart, CurrencySet, FormField, KindData, MAX_INPUT_DECIMALS, PriceChange, PriceMeta,
    Resource, ResourceField, ResourceId, ResourceKind, ResourceOrigin, ResourceStatus, ResourceValue, RoundingPolicy,
    norm_v1, same_unit,
};
use serde::{Deserialize, Serialize};

use crate::carry::{self, CarriedValue, Fate, Matches, ValueFate};
use crate::command::{Command, Effect};
use crate::document::ProjectDocument;
use crate::error::AppError;
use crate::field_values;
use crate::resource_list::family_names;
use crate::transfer::{
    self, Carried, Codes, Lost, MissingPart, Notice, Source, SourceName, carried, currency_refusal, ensure_family,
    fixed_amounts, price_notices, whole,
};

/// Un dato de la ficha que se puede pasar por separado. El precio va entero: sus dos partes
/// y su fecha son un solo dato.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Datum {
    Price,
    Code,
    UserCode,
    Description,
    Unit,
    Subkind,
    Compound,
    Family,
    Date,
    Formula(CostPart),
    Indices,
    Data,
    Weight,
    Inegi,
    Specs,
    /// Un campo personalizado, por su número en el archivo que recibe.
    Field(u64),
    /// Un valor del otro archivo que no tiene a dónde ir, por su número allá: solo se dice.
    Stays(u64),
}

impl Datum {
    /// Los de la ficha. Los campos personalizados dependen de cada archivo.
    pub const ALL: [Self; 16] = [
        Self::Price,
        Self::Code,
        Self::UserCode,
        Self::Description,
        Self::Unit,
        Self::Subkind,
        Self::Compound,
        Self::Family,
        Self::Date,
        Self::Formula(CostPart::National),
        Self::Formula(CostPart::Foreign),
        Self::Indices,
        Self::Data,
        Self::Weight,
        Self::Inegi,
        Self::Specs,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Price => "Precio",
            Self::Code => "Clave",
            Self::UserCode => "Clave de usuario",
            Self::Description => "Descripción",
            Self::Unit => "Unidad",
            Self::Subkind => "Subtipo",
            Self::Compound => "Compuesto",
            Self::Family => "Familia",
            Self::Date => "Fecha del recurso",
            Self::Formula(CostPart::National) => "Fórmula nacional",
            Self::Formula(CostPart::Foreign) => "Fórmula extranjera",
            Self::Indices => "Índices",
            Self::Data => "Datos del tipo",
            Self::Weight => "Peso",
            Self::Inegi => "Índice INEGI",
            Self::Specs => "Especificaciones",
            Self::Field(_) | Self::Stays(_) => "Campo personalizado",
        }
    }

    /// De qué dato habla un problema de la ficha.
    fn of(field: FormField) -> Option<Self> {
        use FormField as F;
        Some(match field {
            F::National | F::Foreign | F::PriceDate => Self::Price,
            F::Code => Self::Code,
            F::UserCode => Self::UserCode,
            F::Description => Self::Description,
            F::Unit => Self::Unit,
            F::Subkind => Self::Subkind,
            F::Compound => Self::Compound,
            F::Family => Self::Family,
            F::Date => Self::Date,
            F::Formula(p) => Self::Formula(p),
            F::Index(_) => Self::Indices,
            F::Weight => Self::Weight,
            F::Inegi => Self::Inegi,
            F::Specs => Self::Specs,
            F::Value(id) => Self::Field(id),
            F::Supplier | F::Status | F::Values => return None,
            F::Owner
            | F::Brand
            | F::Country
            | F::Model
            | F::Plates
            | F::Serial
            | F::Capacity
            | F::UsefulLife
            | F::HoursUsed
            | F::ImssClass
            | F::Scope => Self::Data,
        })
    }

    /// Pasa el dato de una ficha a la otra. La familia no: va por su nombre. Los valores de
    /// `from` ya tienen los números de campo del que recibe ([`with_values`]).
    fn take(self, into: &mut Resource, from: &Resource) {
        match self {
            Self::Price => into.price = from.price,
            Self::Code => into.code = from.code.clone(),
            Self::UserCode => into.user_code = from.user_code.clone(),
            Self::Description => into.description = from.description.clone(),
            Self::Unit => (into.unit, into.percent_base) = (from.unit.clone(), from.percent_base),
            Self::Subkind => into.subkind = from.subkind,
            Self::Compound => into.is_compound = from.is_compound,
            Self::Family => {}
            Self::Date => into.date = from.date,
            Self::Formula(CostPart::National) => into.formula_national = from.formula_national.clone(),
            Self::Formula(CostPart::Foreign) => into.formula_foreign = from.formula_foreign.clone(),
            Self::Indices => into.indices = from.indices,
            Self::Data => into.data = from.data.clone(),
            Self::Weight => into.weight_kg = from.weight_kg,
            Self::Inegi => into.inegi_index = from.inegi_index.clone(),
            Self::Specs => into.specs = from.specs.clone(),
            Self::Field(id) => match from.values.get(&id) {
                Some(v) => drop(into.values.insert(id, v.clone())),
                None => drop(into.values.remove(&id)),
            },
            Self::Stays(_) => {}
        }
    }

    /// `true` si las dos fichas dicen lo mismo. La familia se compara aparte.
    fn same(self, a: &Resource, b: &Resource) -> bool {
        let mut x = a.clone();
        self.take(&mut x, b);
        x == *a
    }
}

/// Un dato que no es igual en los dos archivos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub datum: Datum,
    /// Cómo se llama: el del dato, o el nombre del campo.
    pub label: String,
    /// Cómo está en el archivo que recibe.
    pub here: String,
    /// Cómo está en el otro.
    pub there: String,
    /// Por qué no se puede pasar, si es el caso.
    pub blocked: Option<String>,
    /// En el precio: la parte de aquí que el otro no trae. Hay que elegir qué pasa con ella.
    pub lost: Option<Lost>,
    pub notices: Vec<Notice>,
}

/// Qué se encontró del recurso en el otro archivo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// Vacío si todo es igual.
    Differences(Vec<Difference>),
    /// Ya no está.
    Gone,
    /// Allá es de otra naturaleza.
    OtherKind(ResourceKind),
}

/// Un recurso comparado con el suyo del otro archivo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// El del archivo que recibe.
    pub target: ResourceId,
    /// El del otro archivo.
    pub source: Option<ResourceId>,
    pub kind: ResourceKind,
    pub code: String,
    pub description: String,
    pub found: Found,
    /// Lo que conviene saber del recurso, además de sus datos.
    pub notices: Vec<String>,
    /// Qué pasa con cada valor de sus campos personalizados allá.
    pub values: Vec<ValueFate>,
}

impl Row {
    pub fn differences(&self) -> &[Difference] {
        match &self.found {
            Found::Differences(d) => d,
            _ => &[],
        }
    }

    /// Los datos que se pueden pasar.
    pub fn available(&self) -> impl Iterator<Item = Datum> {
        self.differences().iter().filter(|d| d.blocked.is_none()).map(|d| d.datum)
    }

    /// Los que se marcan de una vez. Si el precio no pasa porque es de otra unidad, la unidad
    /// tampoco: el precio que hay quedaría leído en ella. Se puede marcar a mano (D‑158).
    pub fn at_once(&self) -> impl Iterator<Item = Datum> {
        let of = |datum| self.differences().iter().find(|d| d.datum == datum);
        let stays = |d: &Difference| d.notices.iter().any(|n| matches!(n, Notice::PriceInOtherUnit { .. }));
        let apart = of(Datum::Price).is_some_and(|d| d.blocked.is_some()) && of(Datum::Unit).is_some_and(stays);
        self.available().filter(move |d| !(apart && *d == Datum::Unit))
    }

    /// La parte del costo por la que hay que preguntar si se pasa el precio.
    pub fn lost(&self) -> Option<&Lost> {
        self.differences().iter().filter(|d| d.blocked.is_none()).find_map(|d| d.lost.as_ref())
    }

    pub fn is_equal(&self) -> bool {
        matches!(&self.found, Found::Differences(d) if d.is_empty())
    }
}

/// Lo que se eligió pasar: qué datos de cada recurso del archivo que recibe.
pub type Choice = BTreeMap<ResourceId, BTreeSet<Datum>>;

/// Lo contestado de los precios cuya otra parte no viene, por recurso del archivo que
/// recibe.
pub type Answers = BTreeMap<ResourceId, MissingPart>;

/// Compara con esa biblioteca los recursos de la obra que llevan su liga.
pub fn linked(target: &ProjectDocument, source: &Source<'_>) -> Vec<Row> {
    let SourceName::Library { file_uid, .. } = source.name else { return Vec::new() };
    let there: HashMap<&str, &Resource> = source.catalog.resources.all().iter().map(|r| (r.uid.as_str(), r)).collect();
    let resources = target.catalog.resources.all().iter().filter(|r| r.status != ResourceStatus::Merged);
    let mine = |r: &&Resource| r.origin.as_ref().is_some_and(|o| o.library_file_uid == *file_uid);
    let mut known = Matches::new();
    resources
        .filter(mine)
        .map(|x| {
            let r = x.origin.as_ref().and_then(|o| there.get(o.origin_uid.as_str())).copied();
            pair_known(target, source, x, r, true, &mut known)
        })
        .collect()
}

/// Compara un recurso del archivo que recibe con uno del otro. Si solo coinciden por clave
/// (`identified` es `false`), lo único que se puede pasar es el precio (D‑150).
pub fn pair(
    target: &ProjectDocument,
    source: &Source<'_>,
    x: &Resource,
    r: Option<&Resource>,
    identified: bool,
) -> Row {
    pair_known(target, source, x, r, identified, &mut Matches::new())
}

/// Lo mismo, con los campos que ya se buscaron para otros recursos de la misma comparación.
pub(crate) fn pair_known(
    target: &ProjectDocument,
    source: &Source<'_>,
    x: &Resource,
    r: Option<&Resource>,
    identified: bool,
    known: &mut Matches,
) -> Row {
    let mut notices = Vec::new();
    let mut values = Vec::new();
    let found = match r {
        None => Found::Gone,
        Some(r) if r.kind != x.kind => Found::OtherKind(r.kind),
        Some(r) => {
            match r.status {
                ResourceStatus::Active => {}
                ResourceStatus::Inactive => notices.push(format!("está inactivo en {}", source.name)),
                ResourceStatus::Merged => notices.extend(replaced_there(source, r)),
            }
            if let Some(why) = replaced_here(target, source, x) {
                notices.push(why);
            }
            if x.status == ResourceStatus::Inactive {
                let here = if matches!(source.name, SourceName::Library { .. }) { "la obra" } else { "la biblioteca" };
                notices.push(format!("el de {here} está inactivo"));
            }
            values = carry::fates(&target.catalog, source, r, known);
            let mut all = differences(target, source, x, r, identified);
            // Un sustituido no se cambia mientras lo esté.
            let whole = replaced_here(target, source, x).or((!identified).then(|| ONLY_PRICE.to_string()));
            all.extend(
                field_differences(target, source, x, r, &values, known)
                    .into_iter()
                    .map(|d| Difference { blocked: whole.clone().or(d.blocked), ..d }),
            );
            Found::Differences(all)
        }
    };
    Row {
        target: x.id,
        source: r.map(|r| r.id),
        kind: x.kind,
        code: x.code.clone(),
        description: x.description.clone(),
        found,
        notices,
        values,
    }
}

const ONLY_PRICE: &str = "coinciden por la clave: solo se puede pasar el precio";

/// Los campos personalizados que no dicen lo mismo, en el orden de los del otro archivo.
fn field_differences(
    target: &ProjectDocument,
    source: &Source<'_>,
    x: &Resource,
    r: &Resource,
    fates: &[ValueFate],
    known: &mut Matches,
) -> Vec<Difference> {
    let (here, there) = (&target.catalog, source.catalog);
    let shown = |f: Option<&ResourceField>, v: Option<&ResourceValue>, exact: bool| match (f, v) {
        (Some(f), Some(v)) if exact => field_values::edit_text(f, v),
        (Some(f), Some(v)) => field_values::shown(f, v, target.info.rounding.strategy).replace('\n', " "),
        _ => "—".into(),
    };
    let one = |datum, field: Option<&ResourceField>, to: Option<u64>, blocked| {
        let (f, own) = (to.and_then(|id| here.fields.get(id)), to.and_then(|id| x.values.get(&id)));
        let theirs = field.and_then(|f| r.values.get(&f.id));
        let (mut a, mut b) = (shown(f, own, false), shown(field, theirs, false));
        if a == b {
            // Con sus decimales se leen iguales y no lo son: se enseñan completos.
            (a, b) = (shown(f, own, true), shown(field, theirs, true));
        }
        let label = f.or(field).map(|f| format!("Campo «{}»", f.title())).unwrap_or_default();
        Difference { datum, label, here: a, there: b, blocked, lost: None, notices: Vec::new() }
    };
    let mut out = Vec::new();
    for v in fates {
        let field = there.fields.get(v.field);
        match &v.fate {
            Fate::Passes(to) if x.values.get(to) == r.values.get(&v.field) => {}
            Fate::Passes(to) => out.push(one(Datum::Field(*to), field, Some(*to), None)),
            fate => {
                let to = if let Fate::Refused { to, .. } = fate { Some(*to) } else { None };
                out.push(one(Datum::Stays(v.field), field, to, v.why(here, there)));
            }
        }
    }
    // Los que allá están vacíos y aquí no.
    for f in there.fields_for(r.kind).into_iter().filter(|f| !r.values.contains_key(&f.id)) {
        let Some(to) = carry::target_of(here, source, f, r.kind, known).and_then(|id| here.fields.get(id)) else {
            continue;
        };
        let used = fates.iter().any(|v| v.fate == Fate::Passes(to.id));
        if let Some(v) = x.values.get(&to.id)
            && !used
            && check_pass(f, to, v).is_ok()
        {
            out.push(one(Datum::Field(to.id), Some(f), Some(to.id), None));
        }
    }
    out
}

/// La ficha del otro archivo con sus valores en los campos del que recibe.
fn with_values(r: &Resource, values: &[CarriedValue]) -> Resource {
    Resource { values: values.iter().map(|v| (v.to.id, v.value.clone())).collect(), ..r.clone() }
}

fn differences(
    target: &ProjectDocument,
    source: &Source<'_>,
    x: &Resource,
    r: &Resource,
    identified: bool,
) -> Vec<Difference> {
    let here = &target.catalog;
    let codes = Codes::of(&here.currencies);
    let theirs = carried(source, r);
    let decimals = target.info.rounding;
    let mut out = Vec::new();
    for datum in Datum::ALL {
        let same = match datum {
            Datum::Family => same_family(here, x, source.catalog, r),
            // El mismo número en otra moneda no es el mismo precio.
            Datum::Price => {
                x.price == r.price
                    && (r.price.is_none()
                        || currency_refusal(source.name, theirs.codes.as_ref(), &codes, r.price.as_ref()).is_none())
            }
            d => d.same(x, r),
        };
        if same {
            continue;
        }
        let mut notices = Vec::new();
        let lost = (datum == Datum::Price).then(|| transfer::lost(x.price, r.price, &codes)).flatten();
        let mut blocked = match datum {
            Datum::Price => {
                price_notices(x, source, r, &mut notices);
                price_block(target, x, r, source, &theirs, &codes)
            }
            Datum::Formula(_) => {
                if let Some(t) = &theirs.codes {
                    let own = Resource { formula_national: String::new(), formula_foreign: String::new(), ..r.clone() };
                    let mut only = own;
                    datum.take(&mut only, r);
                    for f in fixed_amounts(&only, t, &codes) {
                        notices.push(Notice::FixedAmount {
                            formula: f.into(),
                            from: t.project.clone(),
                            to: codes.project.clone(),
                        });
                    }
                }
                None
            }
            Datum::Unit if !same_unit(&x.unit, &r.unit) => {
                if let Some(p) = x.price.as_ref() {
                    let shown = |r: &Resource| if r.unit.trim().is_empty() { "ninguna".into() } else { r.unit.clone() };
                    let price = amounts_text(p, &here.currencies, &decimals);
                    notices.push(Notice::PriceInOtherUnit { price, was: shown(x), unit: shown(r) });
                }
                None
            }
            Datum::Family => {
                if let Some(name) = transfer::new_family(here, theirs.family.as_ref()) {
                    notices.push(Notice::NewFamily(name));
                }
                None
            }
            _ => None,
        };
        if !identified && datum != Datum::Price {
            blocked = Some(ONLY_PRICE.into());
        }
        // Lo que no se admitiría ni solo ni acompañado, como la unidad de un recurso con
        // cotizaciones o una clave que ya tiene otro.
        if blocked.is_none() {
            let mut one = x.clone();
            datum.take(&mut one, r);
            let own = crate::resources::problems(here, &one);
            blocked = own.into_iter().find(|p| Datum::of(p.field) == Some(datum)).map(|p| p.reason);
        }
        let (mut own, mut other) =
            (text(datum, x, here, &decimals, true), text(datum, r, source.catalog, &decimals, source.has_currency));
        if own == other && datum == Datum::Price {
            // Con los decimales de la obra se leen iguales y no lo son: se enseñan todos.
            let all = RoundingPolicy { unit_price_decimals: MAX_INPUT_DECIMALS as u32, ..decimals };
            own = text(datum, x, here, &all, true);
            other = text(datum, r, source.catalog, &all, source.has_currency);
        }
        if datum == Datum::Price && source.undated.contains(&r.id) {
            // La fecha que trae es la del día en que se leyó.
            other = other.rsplit_once(", ").map_or(other.clone(), |(p, _)| format!("{p}, sin fecha"));
        }
        // Un sustituido no se cambia mientras lo esté.
        if let Some(why) = replaced_here(target, source, x) {
            blocked = Some(why);
        }
        out.push(Difference { datum, label: datum.label().into(), here: own, there: other, blocked, lost, notices });
    }
    out
}

const NO_PRICE: &str = "el otro no tiene precio: no hay nada que actualizar y se conserva el que hay";

/// «En la biblioteca «Maestra» lo sustituye «Y»», si allá está homologado (decisión 4).
fn replaced_there(source: &Source<'_>, r: &Resource) -> Option<String> {
    source.catalog.replacement_text(r).map(|by| format!("en {} {by}", source.name))
}

/// Lo mismo, si el homologado es el del archivo que recibe.
fn replaced_here(target: &ProjectDocument, source: &Source<'_>, x: &Resource) -> Option<String> {
    let here = if matches!(source.name, SourceName::Library { .. }) { "la obra" } else { "la biblioteca" };
    target.catalog.replacement_text(x).map(|by| format!("en {here} {by}"))
}

/// Por qué el precio no se puede pasar.
fn price_block(
    target: &ProjectDocument,
    x: &Resource,
    r: &Resource,
    source: &Source<'_>,
    theirs: &Carried,
    codes: &Codes,
) -> Option<String> {
    // El precio de un sustituido no se ofrece: se copia el que lo sustituye.
    if let Some(why) = replaced_there(source, r) {
        return Some(why);
    }
    if let Some(why) = transfer::other_unit(x, source.name, r) {
        return Some(why);
    }
    // Uno vacío no quita el que hay, sea o no obligatorio (D‑155).
    let Some(price) = r.price else { return Some(NO_PRICE.into()) };
    currency_refusal(source.name, theirs.codes.as_ref(), codes, Some(&price))
        .or_else(|| transfer::nothing_to_take(x.price, price, codes))
        .or_else(|| transfer::out_of_range(target, x, Some(price)))
}

fn same_family(a: &Catalog, x: &Resource, b: &Catalog, r: &Resource) -> bool {
    let name = |c: &Catalog, r: &Resource| {
        let (f, s) = family_names(c, r.family);
        (norm_v1(f), norm_v1(s))
    };
    name(a, x) == name(b, r)
}

/// Un dato como se lee en su archivo.
fn text(datum: Datum, r: &Resource, c: &Catalog, rounding: &RoundingPolicy, has_currency: bool) -> String {
    let or = |s: &str, empty: &str| if s.trim().is_empty() { empty.to_string() } else { s.trim().to_string() };
    let number = |v: Option<rust_decimal::Decimal>| v.map_or("—".to_string(), |v| v.normalize().to_string());
    match datum {
        Datum::Price if !has_currency && r.price.is_some() => "sin moneda".into(),
        Datum::Price => price_text(r.price.as_ref(), &c.currencies, rounding),
        Datum::Code => r.code.clone(),
        Datum::UserCode => or(&r.user_code, "—"),
        Datum::Description => r.description.clone(),
        Datum::Unit => or(&r.unit, "—"),
        Datum::Subkind => r.subkind.map_or("sin especificar".into(), |s| s.label().to_string()),
        Datum::Compound => if r.is_compound { "sí" } else { "no" }.into(),
        Datum::Family => match family_names(c, r.family) {
            ("", _) => "sin familia".into(),
            (f, "") => f.to_string(),
            (f, s) => format!("{f} › {s}"),
        },
        Datum::Date => r.date.map_or("—".into(), |d| d.format("%d/%m/%Y").to_string()),
        Datum::Formula(CostPart::National) => or(&r.formula_national, "la general"),
        Datum::Formula(CostPart::Foreign) => or(&r.formula_foreign, "la general"),
        Datum::Indices => r.indices.iter().map(|i| number(*i)).collect::<Vec<_>>().join(" · "),
        Datum::Data => data_text(&r.data),
        Datum::Weight => number(r.weight_kg),
        Datum::Inegi => or(&r.inegi_index, "—"),
        Datum::Specs => or(&r.specs, "—"),
        // Los compara y los enseña `field_differences`.
        Datum::Field(_) | Datum::Stays(_) => String::new(),
    }
}

/// Los dos costos de un precio, cada uno en su moneda, y su fecha.
pub fn price_text(p: Option<&CapturedPrice>, set: &CurrencySet, r: &RoundingPolicy) -> String {
    let Some(p) = p else { return "sin precio".into() };
    format!("{}, {}", amounts_text(p, set, r), p.date.format("%d/%m/%Y"))
}

/// Los dos costos con todos sus decimales, para que dos precios distintos nunca se vean
/// iguales. «sin precio» no es lo mismo que cero.
pub fn exact_price(p: Option<&CapturedPrice>, set: &CurrencySet, r: &RoundingPolicy) -> String {
    let Some(p) = p else { return "sin precio".into() };
    let amount = |c: &neodapus_domain::Currency, m: neodapus_domain::Money| {
        format!("{} {}", c.format(m, m.0.normalize().scale().max(2), r.strategy), c.code)
    };
    let national = p.national.map(|m| amount(&set.national, m));
    let foreign = p.foreign.map(|m| set.foreign.as_ref().map_or(m.to_string(), |c| amount(c, m)));
    national.into_iter().chain(foreign).collect::<Vec<_>>().join(" + ")
}

fn amounts_text(p: &CapturedPrice, set: &CurrencySet, r: &RoundingPolicy) -> String {
    let amount =
        |c: &neodapus_domain::Currency, m| format!("{} {}", c.format(m, r.unit_price_decimals, r.strategy), c.code);
    let national = p.national.map(|m| amount(&set.national, m));
    let foreign = p.foreign.map(|m| set.foreign.as_ref().map_or(m.to_string(), |c| amount(c, m)));
    national.into_iter().chain(foreign).collect::<Vec<_>>().join(" + ")
}

fn data_text(data: &KindData) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut say = |label: &str, value: &str| {
        if !value.trim().is_empty() {
            out.push(format!("{label}: {}", value.trim()));
        }
    };
    let number = |v: Option<rust_decimal::Decimal>| v.map(|v| v.normalize().to_string()).unwrap_or_default();
    match data {
        KindData::None => {}
        KindData::Material(m) => {
            say("Marca", &m.brand);
            say("País", &m.country);
            say("Origen", m.origin.map_or("", |o| o.label()));
        }
        KindData::Labor(l) => say("Clase IMSS", &l.imss_class),
        KindData::Equipment(e) => {
            say("Propiedad", e.ownership.map_or("", |o| o.label()));
            say("Origen", e.origin.map_or("", |o| o.label()));
            say("Propietario", &e.owner);
            say("Marca", &e.brand);
            say("Modelo", &e.model);
            say("Placas", &e.plates);
            say("Serie", &e.serial);
            say("País", &e.country);
            say("Capacidad", &e.capacity);
            say("Vida útil", &number(e.useful_life_hours));
            say("Horas de uso", &number(e.hours_used));
        }
        KindData::Work(w) => say("Alcance", &w.scope),
    }
    if out.is_empty() { "sin capturar".into() } else { out.join(" · ") }
}

/// La ficha que quedaría. La familia no se toca aquí.
fn updated(x: &Resource, r: &Resource, data: &BTreeSet<Datum>, answer: Option<MissingPart>) -> Resource {
    let mut out = x.clone();
    data.iter().for_each(|d| d.take(&mut out, r));
    if data.contains(&Datum::Price) {
        out.price = r.price.map(|p| transfer::joined(x.price, p, answer));
    }
    out
}

/// Por qué lo elegido de un recurso no se puede aplicar junto, por ejemplo una unidad en
/// porcentaje sin quitar el costo. Vacío si se puede.
pub fn conflicts(
    target: &ProjectDocument,
    source: &Source<'_>,
    row: &Row,
    data: &BTreeSet<Datum>,
    answer: Option<MissingPart>,
) -> Vec<String> {
    let here = &target.catalog;
    let (Some(x), Some(r)) = (here.resources.get(row.target), row.source.and_then(|s| source.catalog.resources.get(s)))
    else {
        return Vec::new();
    };
    let r = &with_values(r, &carry::values(source, here, r, &row.values));
    let after = updated(x, r, data, answer);
    let mut out: Vec<String> = crate::resources::problems(here, &after).iter().map(ToString::to_string).collect();
    if data.contains(&Datum::Price) {
        out.extend(transfer::out_of_range(target, &after, after.price));
    }
    out
}

/// Los datos elegidos de un recurso que llevan un importe fijo a otra moneda: cada fórmula
/// se acepta por separado.
pub fn consents<'a>(row: &'a Row, choice: &'a Choice) -> impl Iterator<Item = Datum> + 'a {
    let data = choice.get(&row.target);
    let chosen = row.differences().iter().filter(move |d| data.is_some_and(|c| c.contains(&d.datum)));
    chosen.filter(|d| d.notices.iter().any(Notice::needs_consent)).map(|d| d.datum)
}

/// `true` si lo elegido lleva una fórmula con importe fijo a otra moneda.
pub fn needs_consent(rows: &[Row], choice: &Choice) -> bool {
    rows.iter().any(|row| consents(row, choice).next().is_some())
}

/// Los renglones en los que falta contestar qué pasa con la parte que el otro no trae.
pub fn unanswered<'a>(rows: impl IntoIterator<Item = &'a Row>, choice: &Choice, answers: &Answers) -> Vec<&'a Row> {
    let asks = |r: &&Row| {
        let price = choice.get(&r.target).is_some_and(|d| d.contains(&Datum::Price));
        price && r.lost().is_some() && !answers.contains_key(&r.target)
    };
    rows.into_iter().filter(asks).collect()
}

/// Un recurso y los datos que se le van a cambiar.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateItem {
    /// Como se vio al confirmar.
    pub expected: Box<Resource>,
    pub carried: Carried,
    pub data: BTreeSet<Datum>,
    /// Lo contestado sobre la parte del costo que el otro no trae.
    pub missing: Option<MissingPart>,
    /// La liga renovada, si el precio que se pasa viene de su biblioteca.
    pub link: Option<ResourceOrigin>,
    /// Los valores de los campos elegidos. Uno elegido que no está aquí se vacía.
    pub values: Vec<CarriedValue>,
}

/// Actualización confirmada: entra toda o no entra nada (RN‑71).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Update {
    pub items: Vec<UpdateItem>,
    pub fixed_amounts_accepted: bool,
    pub at: DateTime<Utc>,
}

impl fmt::Display for Update {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let from = self.items.first().map(|i| i.carried.from.to_string()).unwrap_or_default();
        write!(f, "Actualizar {} recurso(s) desde {from}", self.items.len())
    }
}

/// El comando de lo elegido, o `None` si no hay nada que cambiar.
pub fn command(
    target: &ProjectDocument,
    source: &Source<'_>,
    rows: &[Row],
    choice: &Choice,
    answers: &Answers,
    fixed_amounts_accepted: bool,
    at: DateTime<Utc>,
) -> Option<Command> {
    let items: Vec<UpdateItem> = rows
        .iter()
        .filter_map(|row| {
            let mut data: BTreeSet<Datum> = {
                let chosen = choice.get(&row.target)?;
                row.available().filter(|d| chosen.contains(d)).collect()
            };
            let x = target.catalog.resources.get(row.target)?;
            let r = source.catalog.resources.get(row.source?)?;
            let values = carry::values(source, &target.catalog, r, &row.values);
            let missing = answers.get(&row.target).copied().filter(|_| row.lost().is_some());
            // Con la parte que se conserva puede quedar el precio que ya había.
            if missing.is_some() && updated(x, r, &data, missing).price == x.price {
                data.remove(&Datum::Price);
            }
            if data.is_empty() {
                return None;
            }
            let new = transfer::link(source.name, r, at);
            let link = new.filter(|n| {
                data.contains(&Datum::Price) && x.origin.as_ref().is_some_and(|o| transfer::same_link(o, n))
            });
            let values = values.into_iter().filter(|v| data.contains(&Datum::Field(v.to.id))).collect();
            let expected = Box::new(x.clone());
            Some(UpdateItem { expected, carried: carried(source, r), data, missing, link, values })
        })
        .collect();
    (!items.is_empty()).then(|| Command::UpdateResources(Box::new(Update { items, fixed_amounts_accepted, at })))
}

/// Aplica la actualización. Si algo falla, el catálogo queda igual, contadores incluidos.
pub(crate) fn apply(doc: &mut ProjectDocument, update: Update) -> Result<(Command, Effect), AppError> {
    let label = update.to_string();
    whole(doc, label, |doc, inverses| {
        let Update { items, fixed_amounts_accepted, at } = update;
        let costing = costing(doc.info.rounding.strategy);
        let mut resources = Vec::new();
        for UpdateItem { expected, carried, data, missing, link, values } in items {
            let id = expected.id;
            let codes = Codes::of(&doc.catalog.currencies);
            let fail = |why: String| Err(AppError::Invalid(format!("«{}»: {why}", expected.code)));
            if doc.catalog.resources.get(id) != Some(&*expected) {
                return fail("cambió mientras se veía la comparación; revísela otra vez".into());
            }
            let Carried { from, codes: theirs, resource, family } = carried;
            if link.as_ref().is_some_and(|l| !transfer::is_link_of(l, &from)) {
                return fail("la liga no es del archivo del que se toma".into());
            }
            if resource.kind != expected.kind {
                return fail("en el otro archivo es de otra naturaleza".into());
            }
            if data.contains(&Datum::Price) {
                if let Some(why) = transfer::other_unit(&expected, &from, &resource) {
                    return fail(why);
                }
                if let Some(why) = currency_refusal(&from, theirs.as_ref(), &codes, resource.price.as_ref()) {
                    return fail(why);
                }
                if resource.price.is_none() {
                    return fail(NO_PRICE.into());
                }
                if transfer::lost(expected.price, resource.price, &codes).is_some() && missing.is_none() {
                    return fail(transfer::UNANSWERED.into());
                }
            }
            if data.iter().any(|d| matches!(d, Datum::Field(id) if doc.catalog.fields.get(*id).is_none())) {
                return fail("un campo ya no existe aquí; revise la comparación otra vez".into());
            }
            let values = match carry::received(&doc.catalog, expected.kind, &values) {
                Ok(v) => v,
                Err(why) => return fail(why),
            };
            let resource = Resource { values, ..*resource };
            let mut r = updated(&expected, &resource, &data, missing);
            // Una fórmula que ya estaba aquí no se revisa: no viene del otro archivo.
            let mut brought = Resource { formula_national: String::new(), formula_foreign: String::new(), ..r.clone() };
            data.iter().filter(|d| matches!(d, Datum::Formula(_))).for_each(|d| d.take(&mut brought, &resource));
            if let Some(f) = theirs.as_ref().and_then(|t| fixed_amounts(&brought, t, &codes).first().copied())
                && !fixed_amounts_accepted
            {
                return fail(format!(
                    "su fórmula «{f}» tiene un importe fijo pensado en otra moneda; hay que aceptarlo antes"
                ));
            }
            if data.contains(&Datum::Family) {
                r.family = family.map(|f| ensure_family(doc, &f, inverses)).transpose()?;
            }
            if let Some(p) = crate::resources::formula_problems(&doc.catalog, &r).into_iter().next() {
                return Err(AppError::Invalid(format!("«{}»: {p}", r.code)));
            }
            let (change, note) = match from {
                SourceName::Library { .. } => (PriceChange::Library, format!("Precio de {from}")),
                SourceName::Project { .. } => (PriceChange::Captured, format!("Precio de {from}")),
            };
            let state = doc.catalog.state_of(id);
            let origin = link.or_else(|| expected.origin.clone());
            let meta = PriceMeta { note: &note, ..PriceMeta::new(change, at, costing) };
            doc.catalog.update_linked(r, origin, meta).map_err(|e| transfer::named(&expected.code, e))?;
            inverses.push(Command::ReturnResource(Box::new(state)));
            resources.push(id);
        }
        Ok(resources)
    })
}
