//! Copiar recursos entre archivos: de una biblioteca o de otra obra a la obra, y de la obra
//! a la biblioteca (`docs/DISEÑO_M1.2.md` §4.2, §6.4 y §6.9; bitácora D‑150).
//!
//! Los números internos (recurso, familia, proveedor, campo) solo valen dentro de su
//! archivo: el 3 de uno es otra cosa en el otro. Por eso hay una sola puerta, [`carried`],
//! que arma lo que viaja sin ninguno de ellos; la familia va por su nombre (RN‑33) y el
//! proveedor lo elige el usuario en el destino.
//!
//! Primero se arma una vista previa ([`preview`]) y con lo que se elija ahí, un solo comando
//! ([`command`]). El comando vuelve a comprobar todo: ninguna ruta copia lo que otra rechaza.

use std::collections::BTreeSet;
use std::fmt;

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_calc::{costing, is_tied_to_the_currency};
use neodapus_domain::{
    Attachment, AttachmentOwner, CapturedPrice, Catalog, CodeOwner, CostOrigin, CostPart, CurrencySet, DomainError,
    FileKind, Money, PriceChange, PriceMeta, Resource, ResourceId, ResourceKind, ResourceOrigin, ResourceStatus,
    RoundingStrategy, norm_v1, same_unit, takes_supplier,
};
use serde::{Deserialize, Serialize};

use crate::carry::{self, CarriedValue, Carry, Matches, ValueFate};
use crate::command::{Command, Effect};
use crate::document::ProjectDocument;
use crate::error::AppError;
use crate::task::Control;

/// Archivo del que se copia.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceName {
    /// Una biblioteca, con su identidad: la liga la recuerda.
    Library { file_uid: String, name: String },
    /// Otra obra. No deja liga: se anota en el historial de cuál vino (D‑150).
    Project { name: String },
}

impl fmt::Display for SourceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Library { name, .. } => write!(f, "la biblioteca «{name}»"),
            Self::Project { name } => write!(f, "la obra «{name}»"),
        }
    }
}

/// Un archivo abierto solo para leerlo.
#[derive(Clone, Copy, Debug)]
pub struct Source<'a> {
    pub name: &'a SourceName,
    pub catalog: &'a Catalog,
    /// `false` en una obra de M1.1 que no dice su moneda: `catalog.currencies` no es suya.
    pub has_currency: bool,
    /// Con qué se redondean sus costos para mostrarlos.
    pub rounding: RoundingStrategy,
    /// Los que tienen un costo sin fecha: la que trae el catálogo es la del día en que se
    /// leyó, ver [`crate::sources::SourceFile::undated`].
    pub undated: &'a BTreeSet<ResourceId>,
    /// Lo que se eligió llevar de él, además de la ficha.
    pub carry: &'a Carry,
}

/// Códigos de las monedas de un archivo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Codes {
    pub project: String,
    pub national: String,
    pub foreign: Option<String>,
}

impl Codes {
    pub fn of(set: &CurrencySet) -> Self {
        let code = |s: &str| s.trim().to_uppercase();
        Self {
            project: code(&set.project.code),
            national: code(&set.national.code),
            foreign: set.foreign.as_ref().map(|f| code(&f.code)),
        }
    }
}

/// Qué hacer con la parte del costo que aquí tiene importe y el otro archivo no trae. Lo
/// elige el usuario cada vez, sin nada marcado (D‑151).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MissingPart {
    /// Se queda como está y se suma al costo nuevo.
    Keep,
    /// Queda en cero.
    Zero,
}

/// La parte del costo de aquí que el otro archivo no trae.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lost {
    pub part: CostPart,
    pub amount: Money,
    /// Código de su moneda.
    pub code: String,
}

/// `None` si tomar ese precio no quita ningún importe. Uno en cero no cuenta.
pub fn lost(own: Option<CapturedPrice>, other: Option<CapturedPrice>, codes: &Codes) -> Option<Lost> {
    let (own, other) = (own?, other?);
    let one = |part, mine: Option<Money>, theirs: Option<Money>, code: Option<&String>| {
        let amount = mine.filter(|m| !m.is_zero() && theirs.is_none())?;
        Some(Lost { part, amount, code: code.cloned().unwrap_or_default() })
    };
    one(CostPart::Foreign, own.foreign, other.foreign, codes.foreign.as_ref())
        .or_else(|| one(CostPart::National, own.national, other.national, Some(&codes.national)))
}

/// El precio que queda al tomar el del otro archivo. No convierte nada. Un cero de aquí que
/// allá está vacío sigue en cero.
pub fn joined(own: Option<CapturedPrice>, other: CapturedPrice, answer: Option<MissingPart>) -> CapturedPrice {
    let Some(own) = own else { return other };
    let part = |mine: Option<Money>, theirs: Option<Money>| {
        theirs.or_else(|| mine.map(|m| if answer == Some(MissingPart::Keep) { m } else { Money::ZERO }))
    };
    CapturedPrice {
        national: part(own.national, other.national),
        foreign: part(own.foreign, other.foreign),
        date: other.date,
    }
}

/// Por qué no hay nada que tomar de ese precio. Un cero escrito aquí no es lo mismo que no
/// tener esa parte: se queda en cero y se dice.
pub(crate) fn nothing_to_take(own: Option<CapturedPrice>, other: CapturedPrice, codes: &Codes) -> Option<String> {
    if own == Some(other) {
        return Some("ya tiene ese mismo precio".into());
    }
    let same = own == Some(joined(own, other, None)) && lost(own, Some(other), codes).is_none();
    let foreign = codes.foreign.as_deref().unwrap_or_default();
    let code = if other.foreign.is_none() { foreign } else { &codes.national };
    same.then(|| format!("el otro no trae costo en {code} y el que hay ya es cero: nada cambiaría"))
}

pub(crate) const UNANSWERED: &str =
    "falta elegir si la parte del costo que el otro archivo no trae se queda o queda en cero";

/// Un recurso elegido y qué hacer con él.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick {
    /// Lugar de su archivo en la lista de fuentes.
    pub source: usize,
    pub id: ResourceId,
    /// Sin marcar no se hace nada con él.
    pub include: bool,
    /// Si su clave ya existe: actualizar el precio del que hay. Si no, se conserva.
    pub update_price: bool,
    /// Proveedor del destino. `None` = queda sin proveedor.
    pub supplier: Option<u64>,
    /// Lo contestado sobre la parte del costo que el otro no trae, si se preguntó.
    pub missing: Option<MissingPart>,
}

impl Pick {
    pub fn new(source: usize, id: ResourceId) -> Self {
        Self { source, id, include: true, update_price: false, supplier: None, missing: None }
    }
}

/// Qué pasaría con un recurso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Entra como recurso nuevo.
    Copy,
    /// Su clave ya existe en esa naturaleza: se conserva el que hay o se actualiza su precio.
    Exists {
        id: ResourceId,
        /// Por qué no se puede actualizar el precio, si es el caso.
        cannot_update: Option<String>,
    },
    /// No se copia, con los motivos.
    Refused(Vec<String>),
}

/// Lo que conviene saber de un recurso antes de copiarlo. Nada de esto lo impide, salvo
/// [`Notice::FixedAmount`], que hay que aceptar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Su fórmula tiene un importe fijo y la moneda de la obra es otra (D‑150).
    FixedAmount { formula: String, from: String, to: String },
    /// El costo final no será el mismo: lo calculan las fórmulas generales y el tipo de
    /// cambio del destino (RN‑28).
    FinalCost { from: Result<Money, String>, from_code: String, to: Result<Money, String>, to_code: String },
    /// Se crea esa familia o subfamilia.
    NewFamily(String),
    /// Se copia su ficha, no sus componentes (M1.3).
    WithoutComposition,
    /// El valor de un campo personalizado que no pasa, y por qué (M1.2.8, sección 4.6).
    ValueStays { name: String, why: String },
    /// Sus documentos: cuántos, cuánto pesan y si se traen (M1.2.8, decisión 4).
    Documents { count: usize, bytes: u64, brought: bool },
    /// El mismo recurso de esa biblioteca ya se copió antes con otra clave.
    AlreadyCopied(String),
    /// No tiene precio y viene de otra obra: su historial no puede decir de cuál (RN‑21).
    NoRecord,
    /// El que ya existe está inactivo.
    ExistingInactive,
    /// El precio de origen es cero (D‑150: solo se avisa).
    ZeroPrice,
    /// El precio de origen es más viejo que el que ya se tiene.
    OlderPrice { there: NaiveDate, here: NaiveDate },
    /// Su archivo no dice de cuándo es el precio: queda con la fecha del día (D‑054).
    UndatedPrice,
    /// Si pasa la unidad, el precio que ya hay queda leído en ella (D‑158).
    PriceInOtherUnit { price: String, was: String, unit: String },
}

impl Notice {
    /// `true` si hay que aceptarlo para poder copiar.
    pub fn needs_consent(&self) -> bool {
        matches!(self, Self::FixedAmount { .. })
    }
}

impl fmt::Display for Notice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let cost = |c: &Result<Money, String>, code: &str| match c {
            Ok(m) => format!("{m} {code}"),
            Err(e) => format!("error ({e})"),
        };
        let date = |d: &NaiveDate| d.format(crate::resources::DATE_FORMAT);
        match self {
            Self::FixedAmount { formula, from, to } => write!(
                f,
                "su fórmula «{formula}» tiene un importe fijo pensado en {from} y se leerá en {to}: el costo puede cambiar"
            ),
            Self::FinalCost { from, from_code, to, to_code } => {
                write!(f, "el costo final pasa de {} a {}", cost(from, from_code), cost(to, to_code))
            }
            Self::NewFamily(name) => write!(f, "se crea «{name}»"),
            Self::WithoutComposition => f.write_str("se copia sin su composición, que llega en M1.3"),
            Self::ValueStays { name, why } => write!(f, "«{name}» no pasa: {why}"),
            Self::Documents { count, bytes, brought } => {
                let what = if *count == 1 { "su documento".into() } else { format!("sus {count} documentos") };
                let size = neodapus_domain::attachments::size_text(*bytes);
                write!(f, "{} {what} ({size})", if *brought { "se copia con" } else { "se copia sin" })
            }
            Self::AlreadyCopied(code) => write!(f, "ya se había copiado: aquí es «{code}»"),
            Self::NoRecord => f.write_str("no tiene precio: el historial no podrá decir de qué obra vino"),
            Self::ExistingInactive => f.write_str("el que ya existe está inactivo"),
            Self::ZeroPrice => f.write_str("el precio de origen es cero"),
            Self::OlderPrice { there, here } => {
                write!(f, "el precio de origen es más viejo: {} contra {}", date(there), date(here))
            }
            Self::UndatedPrice => {
                f.write_str("su archivo no dice de cuándo es el precio: quedaría con la fecha de hoy")
            }
            Self::PriceInOtherUnit { price, was, unit } => {
                write!(f, "si la cambia, su precio de {price} queda por {unit}; hoy es por {was}")
            }
        }
    }
}

/// Renglón de la vista previa.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewRow {
    pub pick: Pick,
    pub kind: ResourceKind,
    pub code: String,
    pub description: String,
    pub unit: String,
    /// El proveedor que tiene en su archivo, solo para verlo.
    pub supplier: Option<String>,
    pub price: Option<CapturedPrice>,
    pub outcome: Outcome,
    /// La parte del costo que ya existe aquí y en el origen no viene: hay que elegir.
    pub lost: Option<Lost>,
    /// Con lo elegido, el precio quedaría como está.
    unchanged: bool,
    pub notices: Vec<Notice>,
    /// Qué pasa con cada valor de sus campos personalizados, si entra como nuevo.
    pub values: Vec<ValueFate>,
    /// Cuántos documentos tiene y cuánto pesan, se traigan o no.
    pub documents: (usize, u64),
}

impl PreviewRow {
    /// `true` si con lo elegido este renglón cambia el destino.
    pub fn acts(&self) -> bool {
        self.pick.include
            && match &self.outcome {
                Outcome::Copy => true,
                Outcome::Exists { cannot_update, .. } => {
                    self.pick.update_price && cannot_update.is_none() && !self.unchanged
                }
                Outcome::Refused(_) => false,
            }
    }

    /// `true` si falta elegir qué pasa con la parte que el origen no trae.
    pub fn needs_answer(&self) -> bool {
        self.acts() && self.lost.is_some() && self.pick.missing.is_none()
    }

    /// `true` si hay que aceptar algo para copiarlo.
    pub fn needs_consent(&self) -> bool {
        self.acts() && self.outcome == Outcome::Copy && self.notices.iter().any(Notice::needs_consent)
    }
}

/// Lo que viaja de un recurso: su ficha sin ningún número interno del otro archivo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Carried {
    pub from: SourceName,
    /// Las monedas en que están sus costos; `None` si su archivo no las dice.
    pub codes: Option<Codes>,
    /// Sin identificador, familia, proveedor, campos ni estado de su archivo.
    pub resource: Box<Resource>,
    /// Familia y subfamilia, por nombre.
    pub family: Option<(String, Option<String>)>,
}

/// La única función que saca un recurso de su archivo. Escribe cada dato de la ficha: si se
/// agrega uno, no compila hasta decidir si viaja.
pub fn carried(source: &Source<'_>, r: &Resource) -> Carried {
    let Resource {
        id: _,
        uid: _,
        kind,
        code,
        user_code,
        description,
        unit,
        subkind,
        is_compound,
        percent_base,
        family,
        supplier: _,
        date,
        price,
        cost_origin: _,
        formula_national,
        formula_foreign,
        indices,
        weight_kg,
        inegi_index,
        specs,
        status: _,
        merged_into: _,
        created: _,
        updated: _,
        data,
        values: _,
        origin: _,
    } = r;
    let tree = &source.catalog.families;
    let family = family.and_then(|f| tree.get(f)).map(|f| match f.parent.and_then(|p| tree.get(p)) {
        Some(p) => (p.name.clone(), Some(f.name.clone())),
        None => (f.name.clone(), None),
    });
    let resource = Resource {
        id: ResourceId(0),
        uid: crate::ids::new_uid(),
        kind: *kind,
        code: code.clone(),
        user_code: user_code.clone(),
        description: description.clone(),
        unit: unit.clone(),
        subkind: *subkind,
        is_compound: *is_compound,
        percent_base: *percent_base,
        family: None,
        supplier: None,
        date: *date,
        price: *price,
        // La composición no se copia hasta M1.3: llega el costo que tenía.
        cost_origin: CostOrigin::Captured,
        formula_national: formula_national.clone(),
        formula_foreign: formula_foreign.clone(),
        indices: *indices,
        weight_kg: *weight_kg,
        inegi_index: inegi_index.clone(),
        specs: specs.clone(),
        status: ResourceStatus::Active,
        merged_into: None,
        created: None,
        updated: None,
        data: data.clone(),
        values: Default::default(),
        origin: None,
    };
    let codes = source.has_currency.then(|| Codes::of(&source.catalog.currencies));
    Carried { from: source.name.clone(), codes, resource: Box::new(resource), family }
}

/// La liga con el recurso de una biblioteca; ninguna si viene de una obra (D‑150).
pub fn link(from: &SourceName, r: &Resource, at: DateTime<Utc>) -> Option<ResourceOrigin> {
    let SourceName::Library { file_uid, name } = from else { return None };
    Some(ResourceOrigin {
        library_file_uid: file_uid.clone(),
        origin_uid: r.uid.clone(),
        library_name: name.clone(),
        copied_at: neodapus_domain::whole_second(at),
        copied_national: r.price.and_then(|p| p.national),
        copied_foreign: r.price.and_then(|p| p.foreign),
        copied_price_date: r.price.map(|p| p.date),
    })
}

/// Por qué ese precio no se puede leer en el destino (§6.9). Las partes se copian por su
/// moneda, nunca se convierten.
pub fn currency_refusal(
    from: &SourceName,
    source: Option<&Codes>,
    target: &Codes,
    price: Option<&CapturedPrice>,
) -> Option<String> {
    let Some(source) = source else {
        return Some(format!(
            "{from} no dice en qué moneda están sus importes: ábrala y configure su moneda para copiar"
        ));
    };
    let price = price?;
    if source.national != target.national {
        return Some(format!(
            "la moneda nacional de su archivo es {} y aquí es {}; el costo no se convierte",
            source.national, target.national
        ));
    }
    price.foreign?;
    let theirs = source.foreign.as_deref().unwrap_or("otra moneda");
    match &target.foreign {
        None => Some(format!("tiene costo en {theirs} y aquí no hay moneda extranjera")),
        Some(ours) if ours != theirs => {
            Some(format!("tiene costo en {theirs} y la moneda extranjera de aquí es {ours}; el costo no se convierte"))
        }
        Some(_) => None,
    }
}

/// Fórmulas particulares que llegarían a decir otra cosa porque la moneda de la obra es
/// otra (D‑150).
pub(crate) fn fixed_amounts<'a>(r: &'a Resource, source: &Codes, target: &Codes) -> Vec<&'a str> {
    if source.project == target.project {
        return Vec::new();
    }
    let own = CostPart::ALL.into_iter().filter_map(|p| r.own_formula(p).map(|f| (p, f)));
    own.filter(|(p, f)| is_tied_to_the_currency(*p, f)).map(|(_, f)| f).collect()
}

fn final_cost(catalog: &Catalog, r: &Resource, rounding: RoundingStrategy) -> Option<Result<Money, String>> {
    let c = costing(rounding);
    let result = (c.rule)(&catalog.price_snapshot(r, rounding), r.price.as_ref()?);
    Some(result.map_err(|e| e.to_string()).and_then(|c| c.final_cost))
}

/// Por qué ese precio no cabe con los tipos de cambio de `target`, si es el caso.
pub(crate) fn out_of_range(target: &ProjectDocument, r: &Resource, price: Option<CapturedPrice>) -> Option<String> {
    let snapshot = target.catalog.price_snapshot(r, target.info.rounding.strategy);
    let e = snapshot.base_cost(&price?).err()?;
    Some(format!("con los tipos de cambio de este archivo su costo no se puede calcular: {e}"))
}

/// Las familias que habría que crear para `family`, como se verían.
pub(crate) fn new_family(catalog: &Catalog, family: Option<&(String, Option<String>)>) -> Option<String> {
    let (name, sub) = family?;
    let missing = crate::families::missing_names(catalog, name, sub.as_deref().unwrap_or(""));
    (!missing.is_empty()).then(|| match sub {
        Some(sub) => format!("{name} › {sub}"),
        None => name.clone(),
    })
}

/// Qué pasaría con cada recurso elegido. `target` es el archivo que recibe y no cambia.
pub fn preview(target: &ProjectDocument, sources: &[Source<'_>], picks: &[Pick]) -> Vec<PreviewRow> {
    let mut taken: BTreeSet<(ResourceKind, String)> = BTreeSet::new();
    let mut rows = Vec::with_capacity(picks.len());
    let mut matches: Vec<Matches> = vec![Matches::new(); sources.len()];
    let weights: Vec<_> = sources.iter().map(|s| carry::weights(s.catalog)).collect();
    for pick in picks {
        let Some((source, r)) = sources.get(pick.source).and_then(|s| Some((s, s.catalog.resources.get(pick.id)?)))
        else {
            continue;
        };
        let documents = weights[pick.source].get(&r.id).copied().unwrap_or_default();
        let mut row = row(target, source, r, *pick, documents, &mut matches[pick.source]);
        if row.acts() && !taken.insert((row.kind, norm_v1(&row.code))) {
            // Ninguna se elige sola: se quita la otra marca y esta queda libre.
            row.outcome = Outcome::Refused(vec![format!("«{}» ya va en esta copia, desde otro renglón", row.code)]);
        }
        rows.push(row);
    }
    rows
}

fn row(
    target: &ProjectDocument,
    source: &Source<'_>,
    r: &Resource,
    pick: Pick,
    documents: (usize, u64),
    matches: &mut Matches,
) -> PreviewRow {
    let here = &target.catalog;
    let codes = Codes::of(&here.currencies);
    let carried = carried(source, r);
    let mut notices = Vec::new();
    let mut refused = Vec::new();
    match r.status {
        ResourceStatus::Active => {}
        ResourceStatus::Inactive => refused.push("está inactivo en su archivo".to_string()),
        ResourceStatus::Merged => {
            let by = source.catalog.replacement_text(r).unwrap_or_default();
            refused.push(format!("está homologado en su archivo: {by}. Copie ese"));
        }
    }
    let money = currency_refusal(source.name, carried.codes.as_ref(), &codes, r.price.as_ref());
    // A quién lleva la clave: la de un sustituido puede ser también la del que se quedó.
    let (exists, same) = match here.code_owner(r.kind, &r.code) {
        CodeOwner::Free => (None, 0),
        CodeOwner::One { id, own: true } => (Some(id), 1),
        CodeOwner::One { own: false, .. } => (here.resources.with_code(r.kind, &r.code).first().copied(), 1),
        CodeOwner::Several(ids) => (here.resources.find_code(r.kind, &r.code), ids.len()),
    };
    let (mut missing, mut unchanged) = (None, false);
    let mut values = Vec::new();
    let outcome = if let (Some(id), true) = (exists, refused.is_empty()) {
        let x = here.resources.get(id).expect("está en el catálogo");
        compare(x, source, r, &mut notices);
        missing = lost(x.price, r.price, &codes);
        unchanged = missing.is_some() && x.price == r.price.map(|p| joined(x.price, p, pick.missing));
        let too_big = || out_of_range(target, x, r.price.map(|p| joined(x.price, p, pick.missing)));
        Outcome::Exists {
            id,
            cannot_update: cannot_update(here, x, source.name, r, same, money, &codes).or_else(too_big),
        }
    } else {
        let candidate = Resource { supplier: pick.supplier, ..(*carried.resource).clone() };
        if money.is_none() {
            refused.extend(out_of_range(target, &candidate, r.price));
        }
        refused.extend(money);
        for p in crate::resources::problems(here, &candidate) {
            // La clave ya se revisó: aquí solo puede faltar porque está mal escrita.
            refused.push(p.to_string());
        }
        if let Some((name, sub)) = &carried.family {
            let long = |s: &str| s.trim().chars().count() > neodapus_domain::MAX_FAMILY_CHARS;
            if new_family(here, carried.family.as_ref()).is_some() && (long(name) || sub.as_deref().is_some_and(long)) {
                refused.push(format!("el nombre de su familia pasa de {} letras", neodapus_domain::MAX_FAMILY_CHARS));
            }
        }
        if refused.is_empty() {
            copy_notices(target, source, r, &carried, &codes, &mut notices);
            values = carry::fates(here, source, r, matches);
            notices.extend(values.iter().filter_map(|v| {
                let name = source.catalog.fields.get(v.field)?.title();
                Some(Notice::ValueStays { name, why: v.why(here, source.catalog)? })
            }));
            if documents.0 > 0 {
                let (count, bytes) = documents;
                notices.push(Notice::Documents { count, bytes, brought: source.carry.documents });
            }
            Outcome::Copy
        } else {
            Outcome::Refused(refused)
        }
    };
    PreviewRow {
        pick,
        kind: r.kind,
        code: r.code.clone(),
        description: r.description.clone(),
        unit: r.unit.clone(),
        supplier: r.supplier.and_then(|s| source.catalog.suppliers.get(s)).map(|s| s.name.clone()),
        price: r.price,
        outcome,
        lost: missing,
        unchanged,
        notices,
        values,
        documents,
    }
}

/// Lo que hay que saber del que ya existe (`x`) frente al de origen (`r`).
fn compare(x: &Resource, source: &Source<'_>, r: &Resource, notices: &mut Vec<Notice>) {
    if x.status == ResourceStatus::Inactive {
        notices.push(Notice::ExistingInactive);
    }
    price_notices(x, source, r, notices);
}

/// Lo que conviene saber antes de tomar el precio de `r` para `x`: solo se avisa (D‑150).
pub fn price_notices(x: &Resource, source: &Source<'_>, r: &Resource, notices: &mut Vec<Notice>) {
    let (here, Some(there)) = (x.price, r.price) else { return };
    if [there.national, there.foreign].into_iter().flatten().all(|m| m.is_zero()) {
        notices.push(Notice::ZeroPrice);
    }
    if source.undated.contains(&r.id) {
        notices.push(Notice::UndatedPrice);
    } else if let Some(here) = here.filter(|h| there.date < h.date) {
        notices.push(Notice::OlderPrice { there: there.date, here: here.date });
    }
}

/// Por qué el precio de uno no sirve para el otro: es de otra unidad, y nada se convierte
/// (D‑154). «PZA» y «pza» son la misma.
pub(crate) fn other_unit(own: &Resource, from: &SourceName, theirs: &Resource) -> Option<String> {
    let shown =
        |r: &Resource| if r.unit.trim().is_empty() { "sin unidad".into() } else { format!("en «{}»", r.unit) };
    (!same_unit(&own.unit, &theirs.unit)).then(|| {
        format!(
            "la unidad es distinta: el que se actualizaría está {} y el de {from}, {}. Los precios no son compatibles y \
             se conserva el que hay",
            shown(own),
            shown(theirs)
        )
    })
}

/// Por qué no se puede poner el precio de `r` en el que ya existe.
fn cannot_update(
    here: &Catalog,
    x: &Resource,
    from: &SourceName,
    r: &Resource,
    same: usize,
    money: Option<String>,
    codes: &Codes,
) -> Option<String> {
    if same > 1 {
        return Some(format!("aquí hay {same} con esa clave: actualice a mano el que corresponda"));
    }
    if let Some(by) = here.replacement_text(x) {
        return Some(format!("el que ya existe está homologado: {by}"));
    }
    if let Some(why) = other_unit(x, from, r) {
        return Some(why);
    }
    let Some(price) = r.price else { return Some("el de origen no tiene precio".into()) };
    if x.percent_base.is_some() {
        return Some("el que ya existe es porcentual y no lleva costo propio".into());
    }
    if money.is_some() {
        return money;
    }
    nothing_to_take(x.price, price, codes)
}

fn copy_notices(
    target: &ProjectDocument,
    source: &Source<'_>,
    r: &Resource,
    carried: &Carried,
    codes: &Codes,
    notices: &mut Vec<Notice>,
) {
    let here = &target.catalog;
    let theirs = carried.codes.as_ref().expect("sin moneda no se copia");
    for f in fixed_amounts(r, theirs, codes) {
        notices.push(Notice::FixedAmount {
            formula: f.into(),
            from: theirs.project.clone(),
            to: codes.project.clone(),
        });
    }
    if source.undated.contains(&r.id) {
        notices.push(Notice::UndatedPrice);
    }
    let from = final_cost(source.catalog, r, source.rounding);
    let to = final_cost(here, &carried.resource, target.info.rounding.strategy);
    if let (Some(from), Some(to)) = (from, to)
        && (theirs.project != codes.project || from != to)
    {
        let (from_code, to_code) = (theirs.project.clone(), codes.project.clone());
        notices.push(Notice::FinalCost { from, from_code, to, to_code });
    }
    if let SourceName::Library { file_uid, .. } = source.name {
        let mine =
            |x: &&Resource| x.origin.as_ref().is_some_and(|o| o.library_file_uid == *file_uid && o.origin_uid == r.uid);
        if let Some(x) = here.resources.all().iter().find(mine) {
            notices.push(Notice::AlreadyCopied(x.code.clone()));
        }
    } else if r.price.is_none() {
        notices.push(Notice::NoRecord);
    }
    notices.extend(new_family(here, carried.family.as_ref()).map(Notice::NewFamily));
    if r.is_compound {
        notices.push(Notice::WithoutComposition);
    }
    if r.price.is_some_and(|p| [p.national, p.foreign].into_iter().flatten().all(|m| m.is_zero())) {
        notices.push(Notice::ZeroPrice);
    }
}

// ---------------------------------------------------------------- el comando

/// Un recurso de una copia confirmada.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportItem {
    pub carried: Carried,
    /// Liga con la que queda; siempre vacía si viene de una obra o si recibe una biblioteca.
    pub link: Option<ResourceOrigin>,
    pub action: ImportAction,
    /// Los valores de campos personalizados que llegan, solo en uno nuevo.
    pub values: Vec<CarriedValue>,
    /// Los documentos que se traen, solo en uno nuevo y si se marcó.
    pub documents: Vec<Attachment>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImportAction {
    /// Alta, con ese proveedor del destino si se eligió uno.
    Create { supplier: Option<u64> },
    /// Precio nuevo para el que ya existe. `expected` es como se vio al confirmar.
    /// `missing`: lo contestado sobre la parte del costo que el otro no trae.
    SetPrice { expected: Box<Resource>, missing: Option<MissingPart> },
}

/// Copia confirmada: entra toda o no entra nada (RN‑71).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Import {
    pub items: Vec<ImportItem>,
    /// Se aceptó que las fórmulas con importes fijos se lean en otra moneda.
    pub fixed_amounts_accepted: bool,
    pub at: DateTime<Utc>,
    /// Los documentos ya se leyeron completos y se comprobaron ([`Self::prepare`]).
    pub documents_ready: bool,
}

impl Import {
    /// Bytes de documentos que hay que leer antes de copiar.
    pub fn document_bytes(&self) -> u64 {
        self.items.iter().flat_map(|i| &i.documents).map(|a| a.data.len()).sum()
    }

    /// Lee y comprueba los documentos que se traen. Con uno alterado o que no se puede leer no
    /// se copia nada; el error dice cuál.
    pub fn prepare(&mut self, control: &Control) -> Result<(), String> {
        control.expect(self.document_bytes());
        let place = |from: &SourceName| match from {
            SourceName::Library { .. } => FileKind::Library,
            SourceName::Project { .. } => FileKind::Project,
        };
        for i in &mut self.items {
            carry::prepare(&i.carried.resource.code, &mut i.documents, place(&i.carried.from), control)?;
        }
        self.documents_ready = true;
        Ok(())
    }

    pub fn label(&self) -> String {
        let new = self.items.iter().filter(|i| matches!(i.action, ImportAction::Create { .. })).count();
        match (new, self.items.len() - new) {
            (n, 0) => format!("Copiar {n} recurso(s)"),
            (0, n) => format!("Actualizar {n} precio(s)"),
            (a, b) => format!("Copiar {a} recurso(s) y actualizar {b} precio(s)"),
        }
    }

    /// Alguno llega con la liga de una biblioteca.
    pub fn has_links(&self) -> bool {
        self.items.iter().any(|i| i.link.is_some())
    }
}

/// El comando de lo elegido, o `None` si no cambia nada. `links` es `false` si lo que recibe
/// es una biblioteca: sus recursos no llevan liga (§4.2).
pub fn command(
    target: &ProjectDocument,
    links: bool,
    sources: &[Source<'_>],
    picks: &[Pick],
    fixed_amounts_accepted: bool,
    at: DateTime<Utc>,
) -> Option<Command> {
    let rows = preview(target, sources, picks);
    let items: Vec<ImportItem> = rows
        .iter()
        .filter(|r| r.acts())
        .map(|row| {
            let source = &sources[row.pick.source];
            let r = source.catalog.resources.get(row.pick.id).expect("está en la vista previa");
            let action = match &row.outcome {
                Outcome::Exists { id, .. } => {
                    let x = target.catalog.resources.get(*id).expect("está en el catálogo");
                    ImportAction::SetPrice { expected: Box::new(x.clone()), missing: row.pick.missing }
                }
                _ => ImportAction::Create { supplier: row.pick.supplier.filter(|_| takes_supplier(r.kind)) },
            };
            let mut link = link(source.name, r, at).filter(|_| links);
            if let ImportAction::SetPrice { expected, .. } = &action {
                // Actualizar el precio de uno que ya estaba no lo vuelve copia de la
                // biblioteca; si ya era de ese mismo recurso, la liga se renueva.
                link = link.filter(|new| expected.origin.as_ref().is_some_and(|old| same_link(old, new)));
            }
            let new = matches!(action, ImportAction::Create { .. });
            let values = if new { carry::values(source, &target.catalog, r, &row.values) } else { Vec::new() };
            let documents =
                if new && source.carry.documents { carry::documents(source.catalog, r.id) } else { Vec::new() };
            ImportItem { carried: carried(source, r), link, action, values, documents }
        })
        .collect();
    let documents_ready = items.iter().all(|i| i.documents.is_empty());
    let import = Import { items, fixed_amounts_accepted, at, documents_ready };
    (!import.items.is_empty()).then(|| Command::ImportResources(Box::new(import)))
}

/// `true` si las dos ligas son con el mismo recurso de la misma biblioteca.
pub fn same_link(a: &ResourceOrigin, b: &ResourceOrigin) -> bool {
    (&a.library_file_uid, &a.origin_uid) == (&b.library_file_uid, &b.origin_uid)
}

/// La liga dice que viene de ese mismo archivo.
pub(crate) fn is_link_of(link: &ResourceOrigin, from: &SourceName) -> bool {
    matches!(from, SourceName::Library { file_uid, .. } if *file_uid == link.library_file_uid)
}

/// Un rechazo del catálogo, con el recurso del que habla.
pub(crate) fn named(code: &str, e: DomainError) -> AppError {
    let text = e.to_string();
    let label = format!("«{code}»");
    AppError::Invalid(if text.contains(&label) { text } else { format!("{label}: {text}") })
}

/// Aplica la copia. Si algo falla, el catálogo queda igual, contadores incluidos.
pub(crate) fn apply(doc: &mut ProjectDocument, import: Import) -> Result<(Command, Effect), AppError> {
    let label = import.label();
    whole(doc, label, |doc, inverses| apply_all(doc, import, inverses))
}

/// Todo o nada: `change` deja en su lista cómo regresar cada paso y contesta los recursos
/// que tocó.
pub(crate) fn whole(
    doc: &mut ProjectDocument,
    label: String,
    change: impl FnOnce(&mut ProjectDocument, &mut Vec<Command>) -> Result<Vec<ResourceId>, AppError>,
) -> Result<(Command, Effect), AppError> {
    let before = doc.catalog.clone();
    let mut commands = Vec::new();
    match change(doc, &mut commands) {
        Ok(resources) => {
            commands.reverse();
            Ok((Command::Batch { label, commands }, Effect { resources, ..Effect::default() }))
        }
        Err(e) => {
            doc.catalog = before;
            Err(e)
        }
    }
}

fn apply_all(
    doc: &mut ProjectDocument,
    import: Import,
    inverses: &mut Vec<Command>,
) -> Result<Vec<ResourceId>, AppError> {
    let Import { items, fixed_amounts_accepted, at, documents_ready } = import;
    if !documents_ready {
        return Err(AppError::Invalid("falta comprobar los documentos que se traen".into()));
    }
    let costing = costing(doc.info.rounding.strategy);
    let mut resources = Vec::new();
    for ImportItem { carried, link, action, values, documents } in items {
        let codes = Codes::of(&doc.catalog.currencies);
        let Carried { from, codes: theirs, resource, family } = carried;
        let fail = |why: String| Err(AppError::Invalid(format!("«{}»: {why}", resource.code)));
        if let Some(why) = currency_refusal(&from, theirs.as_ref(), &codes, resource.price.as_ref()) {
            return fail(why);
        }
        if link.as_ref().is_some_and(|l| !is_link_of(l, &from)) {
            return fail("la liga no es del archivo del que se copia".into());
        }
        match action {
            ImportAction::Create { supplier } => {
                if let Some(f) = theirs.as_ref().and_then(|t| fixed_amounts(&resource, t, &codes).first().copied())
                    && !fixed_amounts_accepted
                {
                    return fail(format!(
                        "su fórmula «{f}» tiene un importe fijo y la moneda de la obra es otra; hay que aceptarlo antes"
                    ));
                }
                if let Some(s) = supplier
                    && !doc.catalog.suppliers.get(s).is_some_and(|s| s.active)
                {
                    return fail("el proveedor elegido ya no está activo; vuelva a elegirlo".into());
                }
                let family = family.map(|f| ensure_family(doc, &f, inverses)).transpose()?;
                let values = carry::received(&doc.catalog, resource.kind, &values)
                    .map_err(|why| AppError::Invalid(format!("«{}»: {why}", resource.code)))?;
                let r = Resource { family, supplier, origin: link, values, ..*resource };
                if let Some(p) = crate::resources::formula_problems(&doc.catalog, &r).into_iter().next() {
                    return Err(AppError::Invalid(format!("«{}»: {p}", r.code)));
                }
                let note = match &from {
                    SourceName::Library { .. } if r.origin.is_some() => String::new(),
                    from => format!("Copiado de {from}"),
                };
                let state = doc.catalog.state_of(ResourceId(doc.catalog.resources.next_id()));
                let resource_code = r.code.clone();
                let id =
                    doc.catalog.create_resource_noted(r, at, costing, &note).map_err(|e| named(&resource_code, e))?;
                inverses.push(Command::ReturnResource(Box::new(state)));
                if !documents.is_empty() {
                    let owner = AttachmentOwner::Resource(id);
                    let added = neodapus_domain::whole_second(at);
                    let items = documents.into_iter().map(|a| Attachment { owner, added, ..a }).collect();
                    inverses.push(Command::ReturnAttachments(crate::attachments::add(&mut doc.catalog, items)?));
                }
                resources.push(id);
            }
            ImportAction::SetPrice { expected, missing } => {
                if !(values.is_empty() && documents.is_empty()) {
                    return fail("al actualizar un precio no se traen campos ni documentos".into());
                }
                let id = expected.id;
                if doc.catalog.resources.get(id) != Some(&*expected) {
                    return fail("cambió mientras se veía la comparación; revísela otra vez".into());
                }
                if (expected.kind, norm_v1(&expected.code)) != (resource.kind, norm_v1(&resource.code)) {
                    return fail(format!("no es el mismo recurso que «{}»", expected.code));
                }
                if let Some(why) = other_unit(&expected, &from, &resource) {
                    return fail(why);
                }
                let Some(price) = resource.price else { return fail("el de origen no tiene precio".into()) };
                if lost(expected.price, Some(price), &codes).is_some() && missing.is_none() {
                    return fail(UNANSWERED.into());
                }
                let origin = link.or_else(|| expected.origin.clone());
                let code = expected.code.clone();
                let r = Resource { price: Some(joined(expected.price, price, missing)), ..*expected };
                let note = format!("Precio de {from}");
                let change = match from {
                    SourceName::Library { .. } => PriceChange::Library,
                    SourceName::Project { .. } => PriceChange::Captured,
                };
                let state = doc.catalog.state_of(id);
                let meta = PriceMeta { note: &note, ..PriceMeta::new(change, at, costing) };
                doc.catalog.update_linked(r, origin, meta).map_err(|e| named(&code, e))?;
                inverses.push(Command::ReturnResource(Box::new(state)));
                resources.push(id);
            }
        }
    }
    Ok(resources)
}

/// La familia con ese nombre, o la que se crea si no hay (RN‑33).
pub(crate) fn ensure_family(
    doc: &mut ProjectDocument,
    (name, sub): &(String, Option<String>),
    inverses: &mut Vec<Command>,
) -> Result<u64, DomainError> {
    let mut find = |parent: Option<u64>, name: &str| -> Result<u64, DomainError> {
        let tree = &mut doc.catalog.families;
        if let Some(id) = tree.find(parent, name) {
            return Ok(id);
        }
        let id = tree.add(parent, name)?;
        inverses.push(Command::UndoFamily { id });
        Ok(id)
    };
    let family = find(None, name)?;
    sub.as_deref().map_or(Ok(family), |s| find(Some(family), s))
}
