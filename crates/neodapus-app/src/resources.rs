//! Recursos del catálogo: la ficha como texto, la edición en celda, la
//! eliminación segura y los avisos.
//!
//! Aquí se lee lo que escribe el usuario y se arma el comando. Las reglas están en
//! el dominio ([`Catalog::resource_problems`]); lo único que se agrega es leer las
//! fórmulas, que interpreta `neodapus-calc`. La ficha, las celdas y el comando
//! usan la misma función: [`problems`].

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use neodapus_domain::{
    CapturedPrice, Catalog, CostPart, EquipmentData, FormField, FormProblem, KindData, LaborData, MaterialData, Money,
    Ownership, PercentBase, PriceChange, Provenance, Quantity, RelatedInfo, Resource, ResourceColumn, ResourceField,
    ResourceFieldKind, ResourceId, ResourceKind, ResourceStatus, ResourceSubkind, WorkData, norm_v1,
};
use rust_decimal::Decimal;

use crate::command::Command;
use crate::document::ProjectDocument;
use crate::error::AppError;
use crate::field_values;
use crate::usage::{ResourceUse, UsageSource};
use crate::validation::{Issue, Severity};

/// Fecha como la escribe y la lee el usuario.
pub const DATE_FORMAT: &str = "%d/%m/%Y";

/// Unidades que propone la ficha; se puede escribir cualquier otra.
pub const COMMON_UNITS: [&str; 18] = [
    "pza", "m", "m2", "m3", "kg", "ton", "l", "hr", "jor", "lote", "sal", "viaje", "juego", "saco", "(%)mo", "(%)m",
    "(%)e", "(%)he",
];

/// La unidad que el manual da como habitual en un alta (H‑19): jornada en mano de obra
/// (pág. 73), porcentaje de mano de obra en herramienta (pág. 75) y hora en equipo
/// (pág. 77). De las demás no dice ninguna. Solo se sugiere: la escribe el usuario.
pub fn usual_unit(kind: ResourceKind) -> Option<&'static str> {
    match kind {
        ResourceKind::Labor => Some("jor"),
        ResourceKind::Tool => Some(PercentBase::Labor.unit()),
        ResourceKind::Equipment => Some("hr"),
        _ => None,
    }
}

/// `true` si esa unidad pasa el recurso de ordinario a porcentual o al revés. Cambia
/// también su costo, así que se confirma en la ficha y no en la celda (H‑12).
pub fn switches_percent(r: &Resource, unit: &str) -> bool {
    PercentBase::from_unit(unit).is_some() != r.percent_base.is_some()
}

/// Lo que impide aceptar esa ficha en la obra. Vacío = se puede guardar.
pub fn problems(catalog: &Catalog, r: &Resource) -> Vec<FormProblem> {
    let mut out = catalog.resource_problems(r);
    out.extend(formula_problems(catalog, r));
    out
}

/// Fórmulas particulares nuevas o cambiadas que no se pueden leer (RN‑24).
pub(crate) fn formula_problems(catalog: &Catalog, r: &Resource) -> Vec<FormProblem> {
    let mut out = Vec::new();
    let old = catalog.resources.get(r.id);
    for part in CostPart::ALL {
        let text = r.own_formula(part);
        // Una fórmula ilegible que ya venía en el archivo no estorba si no se toca.
        if text.is_none() || old.is_some_and(|o| o.own_formula(part) == text) {
            continue;
        }
        if let Err(e) = neodapus_calc::parse_cost_formula(part, text.unwrap_or_default()) {
            out.push(FormProblem { field: FormField::Formula(part), reason: e.to_string() });
        }
    }
    out
}

// ---------------------------------------------------------------- la ficha

/// Ficha en edición: todo lo que se escribe es texto hasta que se acepta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceForm {
    /// Ficha de la que parte; en un alta, una vacía con identificador 0.
    base: Resource,
    pub subkind: Option<ResourceSubkind>,
    pub code: String,
    pub user_code: String,
    pub description: String,
    pub unit: String,
    pub is_compound: bool,
    pub family: Option<u64>,
    pub supplier: Option<u64>,
    pub active: bool,
    /// Fecha del recurso: de creación o actualización.
    pub date: String,
    pub national: String,
    pub foreign: String,
    /// Fecha del precio; vacía = la de hoy si se captura un costo.
    pub price_date: String,
    /// Fórmulas particulares: nacional y extranjera.
    pub formulas: [String; 2],
    pub indices: [String; 6],
    pub weight: String,
    pub inegi: String,
    pub specs: String,
    pub owner: String,
    pub brand: String,
    pub country: String,
    pub provenance: Option<Provenance>,
    pub ownership: Option<Ownership>,
    pub model: String,
    pub plates: String,
    pub serial: String,
    pub capacity: String,
    pub useful_life: String,
    pub hours_used: String,
    pub imss_class: String,
    pub scope: String,
    /// Los campos personalizados que se escribieron, por su número. Los demás se quedan como
    /// están: ver [`Self::value_text`].
    values: BTreeMap<u64, String>,
}

fn number_text(v: Option<Decimal>) -> String {
    v.map(|v| v.normalize().to_string()).unwrap_or_default()
}

fn date_text(d: NaiveDate) -> String {
    d.format(DATE_FORMAT).to_string()
}

/// Lee una fecha `dd/mm/aaaa`, con año de cuatro cifras.
pub fn parse_date(text: &str) -> Result<NaiveDate, String> {
    let t = text.trim();
    let parts: Vec<&str> = t.split('/').collect();
    let digits =
        |s: &str, n: std::ops::RangeInclusive<usize>| n.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    let ok = parts.len() == 3 && digits(parts[0], 1..=2) && digits(parts[1], 1..=2) && digits(parts[2], 4..=4);
    ok.then(|| NaiveDate::parse_from_str(t, DATE_FORMAT).ok())
        .flatten()
        .ok_or_else(|| format!("«{t}» no es una fecha; escriba día/mes/año, por ejemplo 05/01/2027"))
}

impl ResourceForm {
    /// Alta: naturaleza elegida y, como fecha del recurso, la de hoy.
    pub fn for_new(kind: ResourceKind, today: NaiveDate) -> Self {
        let mut f = Self::for_edit(&Resource::new(crate::ids::new_uid(), kind, "", "", ""));
        // El subtipo obligatorio se elige; no se supone (Anexo B).
        f.subkind = None;
        f.date = date_text(today);
        f
    }

    pub fn for_edit(r: &Resource) -> Self {
        let p = r.price;
        let mut f = Self {
            subkind: r.subkind,
            code: r.code.clone(),
            user_code: r.user_code.clone(),
            description: r.description.clone(),
            unit: r.unit.clone(),
            is_compound: r.is_compound,
            family: r.family,
            supplier: r.supplier,
            active: r.status == ResourceStatus::Active,
            national: number_text(p.and_then(|p| p.national).map(|m| m.0)),
            foreign: number_text(p.and_then(|p| p.foreign).map(|m| m.0)),
            date: r.date.map(date_text).unwrap_or_default(),
            price_date: p.map(|p| date_text(p.date)).unwrap_or_default(),
            formulas: [r.formula_national.clone(), r.formula_foreign.clone()],
            indices: r.indices.map(number_text),
            weight: number_text(r.weight_kg),
            inegi: r.inegi_index.clone(),
            specs: r.specs.clone(),
            owner: String::new(),
            brand: String::new(),
            country: String::new(),
            provenance: None,
            ownership: None,
            model: String::new(),
            plates: String::new(),
            serial: String::new(),
            capacity: String::new(),
            useful_life: String::new(),
            hours_used: String::new(),
            imss_class: String::new(),
            scope: String::new(),
            values: BTreeMap::new(),
            base: r.clone(),
        };
        match &r.data {
            KindData::None => {}
            KindData::Material(m) => {
                (f.brand, f.country, f.provenance) = (m.brand.clone(), m.country.clone(), m.origin);
            }
            KindData::Labor(l) => f.imss_class = l.imss_class.clone(),
            KindData::Work(w) => f.scope = w.scope.clone(),
            KindData::Equipment(e) => {
                (f.ownership, f.provenance) = (e.ownership, e.origin);
                (f.owner, f.brand) = (e.owner.clone(), e.brand.clone());
                (f.country, f.model) = (e.country.clone(), e.model.clone());
                (f.plates, f.serial, f.capacity) = (e.plates.clone(), e.serial.clone(), e.capacity.clone());
                (f.useful_life, f.hours_used) = (number_text(e.useful_life_hours), number_text(e.hours_used));
            }
        }
        f
    }

    pub fn kind(&self) -> ResourceKind {
        self.base.kind
    }

    /// Ficha de la que parte.
    pub fn base(&self) -> &Resource {
        &self.base
    }

    /// Escribe el texto de una celda en su dato. Solo la familia puede fallar aquí; lo
    /// demás se revisa con la ficha completa.
    pub fn write(&mut self, catalog: &Catalog, field: CellField, text: &str) -> Result<(), String> {
        let value = text.to_string();
        match field {
            CellField::Code => self.code = value,
            CellField::Description => self.description = value,
            CellField::Unit => self.unit = value,
            CellField::UserCode => self.user_code = value,
            CellField::Family => self.family = family_for_cell(catalog, self.family, text)?,
            CellField::Subfamily => self.family = subfamily_for_cell(catalog, self.family, text)?,
            CellField::Index(n) => self.indices[usize::from(n) - 1] = value,
            CellField::National => self.national = value,
            CellField::Foreign => self.foreign = value,
            CellField::Date => self.date = value,
            CellField::PriceDate => self.price_date = value,
            CellField::Field(id) => {
                if let Some(f) = catalog.fields.get(id) {
                    self.set_value(f, value);
                }
            }
        }
        Ok(())
    }

    /// Lo que se ve al editar un campo personalizado: lo escrito, o su valor completo.
    pub fn value_text(&self, f: &ResourceField) -> String {
        let kept = || self.base.values.get(&f.id).map(|v| field_values::edit_text(f, v));
        self.values.get(&f.id).cloned().or_else(kept).unwrap_or_default()
    }

    /// Escribe un campo personalizado. Con el texto que ya tenía, no cuenta como cambio: así
    /// un valor antiguo que no cabe se queda como estaba (M1.2.8, detalle 27).
    pub fn set_value(&mut self, f: &ResourceField, text: String) {
        self.values.remove(&f.id);
        if text != self.value_text(f) {
            self.values.insert(f.id, text);
        }
    }

    /// La ficha completa que resulta de lo escrito, sin decir lo que no se pudo leer.
    pub(crate) fn resource(&self, catalog: &Catalog, today: NaiveDate) -> Resource {
        let (mut r, mut bad) = self.read(today);
        self.read_values(catalog, &mut r, &mut bad);
        r
    }

    /// La ficha con los campos personalizados que se escribieron, y los que no se admiten.
    fn read_values(&self, catalog: &Catalog, r: &mut Resource, bad: &mut Vec<FormProblem>) {
        for (id, text) in &self.values {
            let Some(f) = catalog.fields.get(*id) else { continue };
            match field_values::read_typed(f, &catalog.currencies, text) {
                Ok(Some(v)) => drop(r.values.insert(*id, v)),
                Ok(None) => drop(r.values.remove(id)),
                Err(reason) => bad.push(FormProblem { field: FormField::Value(*id), reason }),
            }
        }
    }

    pub fn is_new(&self) -> bool {
        self.base.id.0 == 0
    }

    /// Recurso que se edita.
    pub fn id(&self) -> Option<ResourceId> {
        (!self.is_new()).then_some(self.base.id)
    }

    /// `true` si hay algo escrito distinto de como empezó.
    pub fn is_touched(&self, today: NaiveDate) -> bool {
        let start = if self.is_new() {
            Self { base: self.base.clone(), ..Self::for_new(self.kind(), today) }
        } else {
            Self::for_edit(&self.base)
        };
        *self != start
    }

    /// `true` si el costo escrito no es el que tenía la ficha.
    fn cost_changed(&self, national: Option<Money>, foreign: Option<Money>) -> bool {
        (national, foreign) != self.base.price.map_or((None, None), |p| (p.national, p.foreign))
    }

    /// La ficha que resulta de lo escrito, y lo que no se pudo leer (ese dato se
    /// queda como estaba). Si el costo cambia y la fecha del precio no se tocó, es la
    /// de hoy (RN‑17). Una fecha de precio escrita sin costo se reclama: no se
    /// descarta ni se supone de quién es.
    pub fn read(&self, today: NaiveDate) -> (Resource, Vec<FormProblem>) {
        use FormField as F;
        let mut bad: Vec<FormProblem> = Vec::new();
        let mut r = self.base.clone();
        let mut number = |field, text: &str, old: Option<Decimal>| {
            let t = text.trim();
            if t.is_empty() {
                return None;
            }
            // Sin tocar se queda exactamente como estaba.
            if old.is_some() && number_text(old) == t {
                return old;
            }
            let v = if matches!(field, F::National | F::Foreign) {
                Money::from_str(t).map(|m| m.0)
            } else {
                Quantity::from_str(t).map(|q| q.0)
            };
            v.map(Some).unwrap_or_else(|e| {
                bad.push(FormProblem { field, reason: e.reason.to_string() });
                old
            })
        };
        r.subkind = self.subkind;
        r.code = self.code.trim().to_string();
        r.user_code = self.user_code.trim().to_string();
        r.description = self.description.trim().to_string();
        r.is_compound = self.is_compound;
        r.family = self.family;
        r.supplier = self.supplier;
        if self.base.status != ResourceStatus::Merged {
            r.status = if self.active { ResourceStatus::Active } else { ResourceStatus::Inactive };
        }
        for (i, text) in self.indices.iter().enumerate() {
            r.indices[i] = number(F::Index(i as u8 + 1), text, self.base.indices[i]);
        }
        r.weight_kg = number(F::Weight, &self.weight, self.base.weight_kg);
        r.inegi_index = self.inegi.trim().to_string();
        r.specs = self.specs.trim_end().to_string();
        [r.formula_national, r.formula_foreign] = self.formulas.clone().map(|f| f.trim().to_string());
        let line = |s: &str| s.trim().to_string();
        let old_equipment = match &self.base.data {
            KindData::Equipment(e) => (**e).clone(),
            _ => EquipmentData::default(),
        };
        r.data = match self.kind() {
            ResourceKind::Material => KindData::Material(MaterialData {
                brand: line(&self.brand),
                country: line(&self.country),
                origin: self.provenance,
            }),
            ResourceKind::Labor => KindData::Labor(LaborData { imss_class: line(&self.imss_class) }),
            ResourceKind::Equipment => KindData::Equipment(Box::new(EquipmentData {
                ownership: self.ownership,
                origin: self.provenance,
                owner: line(&self.owner),
                brand: line(&self.brand),
                model: line(&self.model),
                plates: line(&self.plates),
                serial: line(&self.serial),
                country: line(&self.country),
                capacity: line(&self.capacity),
                useful_life_hours: number(F::UsefulLife, &self.useful_life, old_equipment.useful_life_hours),
                hours_used: number(F::HoursUsed, &self.hours_used, old_equipment.hours_used),
            })),
            ResourceKind::Subcontract => KindData::Work(WorkData { scope: self.scope.trim_end().to_string() }),
            _ => KindData::None,
        };
        let empty = [
            KindData::Material(MaterialData::default()),
            KindData::Labor(LaborData::default()),
            KindData::Equipment(Box::default()),
            KindData::Work(WorkData::default()),
        ];
        // Sin nada capturado no hay datos particulares.
        if empty.contains(&r.data) && self.base.data == KindData::None {
            r.data = KindData::None;
        }
        let old = self.base.price;
        let national = number(F::National, &self.national, old.and_then(|p| p.national).map(|m| m.0)).map(Money);
        let foreign = number(F::Foreign, &self.foreign, old.and_then(|p| p.foreign).map(|m| m.0)).map(Money);
        if self.unit.trim() != self.base.unit {
            r.set_unit(&self.unit);
        }
        let written = self.price_date.trim();
        let untouched = written == old.map(|p| date_text(p.date)).unwrap_or_default();
        let mut read = |field, text: &str, old: Option<NaiveDate>| {
            parse_date(text).map(Some).unwrap_or_else(|reason| {
                bad.push(FormProblem { field, reason });
                old
            })
        };
        r.date = if self.date.trim().is_empty() { None } else { read(F::Date, &self.date, self.base.date) };
        let priced = national.is_some() || foreign.is_some();
        let date = if written.is_empty() || (untouched && self.cost_changed(national, foreign)) {
            Some(today)
        } else {
            read(F::PriceDate, written, old.map(|p| p.date))
        };
        r.price = priced.then(|| CapturedPrice { national, foreign, date: date.unwrap_or(today) });
        // Si lo que no se pudo leer es el costo o la fecha, basta con decir eso.
        let unread = bad.iter().any(|p| matches!(p.field, F::National | F::Foreign | F::PriceDate));
        if !priced && !untouched && !written.is_empty() && !unread {
            let reason = "es la fecha de un costo y no hay ninguno: capture el costo o bórrela".to_string();
            bad.push(FormProblem { field: F::PriceDate, reason });
        }
        (r, bad)
    }

    /// Todas las observaciones que impiden aceptar.
    pub fn problems(&self, catalog: &Catalog, today: NaiveDate) -> Vec<FormProblem> {
        let (mut r, mut out) = self.read(today);
        self.read_values(catalog, &mut r, &mut out);
        // De un dato que no se pudo leer solo se dice eso.
        let unread: Vec<FormField> = out.iter().map(|p| p.field).collect();
        out.extend(problems(catalog, &r).into_iter().filter(|p| !unread.contains(&p.field)));
        out
    }

    /// Lo que conviene saber antes de aceptar y no lo impide.
    pub fn warnings(&self, catalog: &Catalog, today: NaiveDate) -> Vec<(FormField, String)> {
        let (r, _) = self.read(today);
        let mut out = Vec::new();
        let dates = [
            (FormField::Date, r.date, self.base.date),
            (FormField::PriceDate, r.price.map(|p| p.date), self.base.price.map(|p| p.date)),
        ];
        for (field, now, before) in dates {
            if let Some(d) = now.filter(|_| now != before)
                && let Some(why) = date_notice(d, today)
            {
                let name = if field == FormField::Date { "la fecha del recurso" } else { "la fecha del precio" };
                out.push((field, format!("{name} ({}) {why}", date_text(d))));
            }
        }
        if let Some(w) = self.id().and_then(|id| undo_warning(catalog, id, Some((r.kind, &r.code)))) {
            out.push((FormField::Code, w));
        }
        out
    }

    /// El comando que deja la obra con esta ficha; `None` si no cambió nada.
    pub fn command(
        &self,
        catalog: &Catalog,
        now: DateTime<Utc>,
        today: NaiveDate,
    ) -> Result<Option<Command>, Vec<FormProblem>> {
        let p = self.problems(catalog, today);
        if !p.is_empty() {
            return Err(p);
        }
        let r = self.resource(catalog, today);
        Ok(if self.is_new() {
            Some(Command::AddResource { resource: Box::new(r), at: now })
        } else if r == self.base {
            None
        } else {
            Some(Command::SetResource { resource: Box::new(r), at: now, origin: PriceChange::Captured })
        })
    }
}

// ---------------------------------------------------------------- celdas

/// Datos que se editan en la vista sin abrir la ficha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CellField {
    Code,
    Description,
    Unit,
    UserCode,
    Family,
    Subfamily,
    National,
    Foreign,
    Date,
    PriceDate,
    /// Índice 1 a 6 (A‑01).
    Index(u8),
    /// Un campo personalizado, por su número (M1.2.8).
    Field(u64),
}

impl CellField {
    /// El dato que se captura en esa columna de este archivo. Un campo calculado no.
    pub fn editable(catalog: &Catalog, c: ResourceColumn) -> Option<Self> {
        let captured = |id| catalog.fields.get(id).is_some_and(|f| f.kind != ResourceFieldKind::Formula);
        Self::from_column(c).filter(|f| !matches!(f, Self::Field(id) if !captured(*id)))
    }

    /// El dato que se captura en esa columna; `None` si solo se consulta.
    pub fn from_column(c: ResourceColumn) -> Option<Self> {
        use ResourceColumn as C;
        Some(match c {
            C::Code => Self::Code,
            C::UserCode => Self::UserCode,
            C::Description => Self::Description,
            C::Unit => Self::Unit,
            C::Family => Self::Family,
            C::Subfamily => Self::Subfamily,
            C::NationalCost => Self::National,
            C::ForeignCost => Self::Foreign,
            C::PriceDate => Self::PriceDate,
            C::Date => Self::Date,
            C::Index(n) => Self::Index(n),
            C::Field(id) => Self::Field(id),
            C::Status
            | C::Compound
            | C::Kind
            | C::Supplier
            | C::BaseCost
            | C::FinalCost
            | C::Documents
            | C::ReplacedBy => {
                return None;
            }
        })
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Code => "clave",
            Self::Description => "descripción",
            Self::Unit => "unidad",
            Self::UserCode => "clave de usuario",
            Self::Family => "familia",
            Self::Subfamily => "subfamilia",
            Self::Index(_) => "índice",
            Self::National => "costo nacional",
            Self::Foreign => "costo extranjero",
            Self::Date => "fecha",
            Self::PriceDate => "fecha del precio",
            Self::Field(_) => "campo personalizado",
        }
    }
}

/// Texto con que empieza la edición de una celda.
pub fn cell_text(catalog: &Catalog, r: &Resource, field: CellField) -> String {
    let f = ResourceForm::for_edit(r);
    match field {
        CellField::Code => f.code,
        CellField::Description => f.description,
        CellField::Unit => f.unit,
        CellField::UserCode => f.user_code,
        CellField::Family => crate::resource_list::family_names(catalog, r.family).0.to_string(),
        CellField::Subfamily => crate::resource_list::family_names(catalog, r.family).1.to_string(),
        CellField::Index(n) => f.indices[usize::from(n) - 1].clone(),
        CellField::National => f.national,
        CellField::Foreign => f.foreign,
        CellField::Date => f.date,
        CellField::PriceDate => f.price_date,
        CellField::Field(id) => catalog.fields.get(id).map(|x| f.value_text(x)).unwrap_or_default(),
    }
}

/// Familia que corresponde a un texto: «Familia», «Subfamilia» si es la única con
/// ese nombre, o la etiqueta completa. Vacío = sin familia.
pub fn find_family(catalog: &Catalog, text: &str) -> Result<Option<u64>, String> {
    let wanted = norm_v1(text);
    if wanted.is_empty() {
        return Ok(None);
    }
    let all = catalog.families.all();
    let exact = all.iter().find(|f| norm_v1(&catalog.families.label(Some(f.id))) == wanted);
    if let Some(f) = exact {
        return Ok(Some(f.id));
    }
    let same: Vec<u64> = all.iter().filter(|f| f.name_norm() == wanted).map(|f| f.id).collect();
    match same.as_slice() {
        [one] => Ok(Some(*one)),
        [] => Err(format!("la familia «{}» no existe en la obra", text.trim())),
        _ => Err(format!("hay varias «{}»; escríbala con su familia", text.trim())),
    }
}

/// La familia que queda al escribir en la columna Familia. Escribir la que ya tenía no
/// quita su subfamilia.
fn family_for_cell(catalog: &Catalog, current: Option<u64>, text: &str) -> Result<Option<u64>, String> {
    let (family, _) = crate::resource_list::family_names(catalog, current);
    if !text.trim().is_empty() && norm_v1(text) == norm_v1(family) {
        return Ok(current);
    }
    match catalog.families.find(None, text) {
        Some(f) => Ok(Some(f)),
        None => find_family(catalog, text),
    }
}

/// La familia que queda al escribir en la columna Subfamilia: una de las de su familia,
/// o la única con ese nombre si no tiene. Vacía, se queda solo con la familia.
fn subfamily_for_cell(catalog: &Catalog, current: Option<u64>, text: &str) -> Result<Option<u64>, String> {
    let now = current.and_then(|id| catalog.families.get(id));
    let family = now.map(|f| f.parent.unwrap_or(f.id));
    let wanted = norm_v1(text);
    if wanted.is_empty() {
        return Ok(family);
    }
    if let Some(f) = family {
        return catalog
            .families
            .find(Some(f), text)
            .map(Some)
            .ok_or_else(|| format!("«{}» no tiene la subfamilia «{}»", catalog.families.label(Some(f)), text.trim()));
    }
    let same: Vec<u64> =
        catalog.families.all().iter().filter(|f| f.parent.is_some() && f.name_norm() == wanted).map(|f| f.id).collect();
    match same.as_slice() {
        [one] => Ok(Some(*one)),
        [] => Err(format!("la subfamilia «{}» no existe en la obra", text.trim())),
        _ => Err(format!("hay varias «{}»; escriba primero la familia", text.trim())),
    }
}

/// Aviso sobre una fecha que se puede guardar pero conviene revisar (F‑10).
pub fn date_notice(d: NaiveDate, today: NaiveDate) -> Option<&'static str> {
    if d.year() < 1900 {
        Some("es anterior a 1900; revise el año")
    } else if d > today {
        Some("todavía no llega")
    } else {
        None
    }
}

/// Edita una celda con las mismas reglas que la ficha. `None` si no cambia nada.
pub fn set_cell(
    catalog: &Catalog,
    id: ResourceId,
    field: CellField,
    text: &str,
    now: DateTime<Utc>,
    today: NaiveDate,
) -> Result<Option<Command>, AppError> {
    let r = catalog.resources.get(id).ok_or(neodapus_domain::DomainError::NotFound { what: "recursos", id: id.0 })?;
    let mut f = ResourceForm::for_edit(r);
    f.write(catalog, field, text).map_err(AppError::Invalid)?;
    f.command(catalog, now, today).map_err(|p| {
        let list: Vec<String> = p.iter().map(ToString::to_string).collect();
        AppError::Invalid(format!("{}.", list.join("; ")))
    })
}

// ---------------------------------------------------------------- estados y eliminación

/// Clave consecutiva libre: «MAT-003» da la primera libre desde «MAT-004»; una clave sin
/// número al final, «CEMENTO», da «CEMENTO-2». `taken` son otras que ya se van a usar.
pub fn consecutive_code(
    catalog: &Catalog,
    kind: ResourceKind,
    code: &str,
    taken: &BTreeSet<(ResourceKind, String)>,
) -> String {
    let free = |c: &str| catalog.resources.find_code(kind, c).is_none() && !taken.contains(&(kind, norm_v1(c)));
    let head = code.trim().trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &code.trim()[head.len()..];
    if let Ok(n) = digits.parse::<u64>()
        && n < u64::MAX / 2
    {
        let next = (n + 1..).map(|n| format!("{head}{n:0width$}", width = digits.len())).find(|c| free(c));
        if let Some(c) = next.filter(|c| c.chars().count() <= 30) {
            return c;
        }
    }
    catalog.resources.free_code_where(kind, code, free)
}

/// Copia recursos dentro de su catálogo, con clave consecutiva (manual, pág. 253). Cada
/// copia es un recurso nuevo: su historial empieza con el precio que copia.
pub fn duplicate(catalog: &Catalog, ids: &[ResourceId], now: DateTime<Utc>) -> Option<Command> {
    let mut taken = BTreeSet::new();
    let mut commands = Vec::new();
    for r in ids.iter().filter_map(|id| catalog.resources.get(*id)).filter(|r| r.status != ResourceStatus::Merged) {
        let code = consecutive_code(catalog, r.kind, &r.code, &taken);
        taken.insert((r.kind, norm_v1(&code)));
        let copy = Resource {
            code,
            uid: crate::ids::new_uid(),
            origin: None,
            created: None,
            updated: None,
            status: ResourceStatus::Active,
            ..r.clone()
        };
        commands.push(Command::AddResource { resource: Box::new(copy), at: now });
    }
    batch("Copiar", commands)
}

/// Comando que activa o desactiva esos recursos. Los homologados y los que ya
/// están así no cambian; `None` si no queda ninguno.
pub fn set_active(catalog: &Catalog, ids: &[ResourceId], active: bool, now: DateTime<Utc>) -> Option<Command> {
    let status = if active { ResourceStatus::Active } else { ResourceStatus::Inactive };
    let commands: Vec<Command> = ids
        .iter()
        .filter_map(|id| catalog.resources.get(*id))
        .filter(|r| r.status != status && r.status != ResourceStatus::Merged)
        .map(|r| Command::SetResourceStatus { id: r.id, status, at: now })
        .collect();
    let verb = if active { "Reactivar" } else { "Desactivar" };
    batch(verb, commands)
}

fn batch(verb: &str, mut commands: Vec<Command>) -> Option<Command> {
    match commands.len() {
        0 => None,
        1 => commands.pop(),
        n => Some(Command::Batch { label: format!("{verb} {n} recursos"), commands }),
    }
}

/// Qué le pasa a un recurso cuando se pide eliminarlo (RN‑45).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Removal {
    Delete,
    Deactivate(Vec<RelatedInfo>),
    /// Tiene información relacionada y ya está inactivo: no hay nada que hacer.
    AlreadyInactive(Vec<RelatedInfo>),
    Blocked(Vec<ResourceUse>),
    Merged,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovalItem {
    pub id: ResourceId,
    pub label: String,
    pub active: bool,
    pub outcome: Removal,
    /// Aviso de RN‑05: después de guardar no se podrá deshacer igual.
    pub warning: Option<String>,
}

impl RemovalItem {
    /// Qué pasa y por qué, en una línea.
    pub fn reason(&self) -> String {
        let list = |why: &[RelatedInfo]| why.iter().map(|w| w.label()).collect::<Vec<_>>().join(", ");
        match &self.outcome {
            Removal::Delete => "Se elimina: no tiene usos ni información relacionada.".into(),
            Removal::Deactivate(why) => format!("Se desactiva: tiene {}.", list(why)),
            Removal::AlreadyInactive(why) => format!("Se queda inactivo: tiene {}.", list(why)),
            Removal::Blocked(uses) => format!("No se elimina: se usa en {} lugar(es).", uses.len()),
            Removal::Merged => "No se elimina: está homologado en otro recurso.".into(),
        }
    }
}

/// Vista previa de una eliminación, recurso por recurso (RN‑46).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemovalPlan {
    pub items: Vec<RemovalItem>,
}

pub fn removal_plan(doc: &ProjectDocument, usage: &dyn UsageSource, ids: &[ResourceId]) -> RemovalPlan {
    let c = &doc.catalog;
    let items = ids.iter().filter_map(|id| c.resources.get(*id)).map(|r| {
        let (uses, why) = (usage.uses(doc, r.id), c.related_info(r.id));
        let active = r.status == ResourceStatus::Active;
        let outcome = if r.status == ResourceStatus::Merged {
            Removal::Merged
        } else if !uses.is_empty() {
            Removal::Blocked(uses)
        } else if why.is_empty() {
            Removal::Delete
        } else if active {
            Removal::Deactivate(why)
        } else {
            Removal::AlreadyInactive(why)
        };
        let warning = (outcome == Removal::Delete).then(|| undo_warning(c, r.id, None)).flatten();
        RemovalItem { id: r.id, label: format!("{} · {}", r.code, r.description), active, outcome, warning }
    });
    RemovalPlan { items: items.collect() }
}

impl RemovalPlan {
    pub fn count(&self, f: impl Fn(&Removal) -> bool) -> usize {
        self.items.iter().filter(|i| f(&i.outcome)).count()
    }

    /// Los que están en uso: los únicos que hace falta reemplazar por otro.
    pub fn blocked(&self) -> Vec<ResourceId> {
        self.items.iter().filter(|i| matches!(i.outcome, Removal::Blocked(_))).map(|i| i.id).collect()
    }

    /// «Se eliminan 3, se desactivan 5, se bloquean 2.»
    pub fn summary(&self) -> String {
        let one = |n: usize, one: &str, many: &str| match n {
            0 => None,
            1 => Some(format!("{one} 1")),
            n => Some(format!("{many} {n}")),
        };
        let parts: Vec<String> = [
            one(self.count(|r| *r == Removal::Delete), "se elimina", "se eliminan"),
            one(self.count(|r| matches!(r, Removal::Deactivate(_))), "se desactiva", "se desactivan"),
            one(self.count(|r| matches!(r, Removal::Blocked(_))), "se bloquea", "se bloquean"),
            one(
                self.count(|r| matches!(r, Removal::Merged | Removal::AlreadyInactive(_))),
                "se queda como está",
                "se quedan como están",
            ),
        ]
        .into_iter()
        .flatten()
        .collect();
        let s = parts.join(", ");
        let mut c = s.chars();
        c.next().map(|f| f.to_uppercase().chain(c).chain(['.']).collect()).unwrap_or_default()
    }

    /// Un solo comando con lo que se puede hacer. `blocked_too`: también desactiva
    /// los que están en uso, que no se pueden eliminar.
    pub fn command(&self, blocked_too: bool, now: DateTime<Utc>) -> Option<Command> {
        let commands: Vec<Command> = self
            .items
            .iter()
            .filter_map(|i| match &i.outcome {
                Removal::Delete => Some(Command::RemoveResource { id: i.id }),
                Removal::Deactivate(_) => Some(Removal::off(i.id, now)),
                Removal::Blocked(_) if blocked_too && i.active => Some(Removal::off(i.id, now)),
                _ => None,
            })
            .collect();
        batch("Eliminar o desactivar", commands)
    }
}

impl Removal {
    fn off(id: ResourceId, at: DateTime<Utc>) -> Command {
        Command::SetResourceStatus { id, status: ResourceStatus::Inactive, at }
    }
}

/// Aviso previo de RN‑05: si el recurso comparte su clave con otro desde una obra
/// anterior y ahora la deja (`new` = naturaleza y clave que tendrá; `None` = se
/// elimina), después de guardar ya no podrá regresar a esa clave.
pub fn undo_warning(catalog: &Catalog, id: ResourceId, new: Option<(ResourceKind, &str)>) -> Option<String> {
    let r = catalog.resources.get(id)?;
    let others = catalog.resources.same_code(id).len();
    if others == 0 || new.is_some_and(|(k, c)| k == r.kind && norm_v1(c) == r.code_norm()) {
        return None;
    }
    Some(format!(
        "la clave «{}» está repetida en la obra desde antes; después de guardar, deshacer este cambio pedirá otra clave",
        r.code
    ))
}

// ---------------------------------------------------------------- avisos

/// Recursos con datos que ya no se admiten y venían de una obra anterior: un
/// renglón por naturaleza y motivo, con las primeras claves.
pub fn resource_issues(catalog: &Catalog) -> Vec<Issue> {
    let mut groups: BTreeMap<(ResourceKind, String), Vec<String>> = BTreeMap::new();
    for r in catalog.resources.all().iter().filter(|r| r.status != ResourceStatus::Merged) {
        for p in r.form_problems() {
            // Sin clave, se reconoce por su descripción.
            let blank = r.code.trim().is_empty();
            let name = if blank { r.description.chars().take(40).collect() } else { r.code.clone() };
            groups.entry((r.kind, p.to_string())).or_default().push(name);
        }
    }
    let line = |((kind, why), codes): ((ResourceKind, String), Vec<String>)| {
        let list = codes.iter().take(5).map(|c| format!("«{c}»")).collect::<Vec<_>>().join(", ");
        let more = if codes.len() > 5 { "…" } else { "" };
        Issue {
            severity: Severity::Warning,
            node: None,
            message: format!(
                "{}: {} recurso(s) por corregir ({list}{more}): {why}.",
                kind.catalog_label(),
                codes.len()
            ),
        }
    };
    groups.into_iter().map(line).collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use neodapus_domain::{
        Attachment, AttachmentBlob, AttachmentOwner, Currency, DomainError, ProjectInfo, Quote, QuoteLine,
        ResourceCatalog, Supplier, TaxMode,
    };
    use rust_decimal_macros::dec;

    use super::*;
    use crate::session::Session;
    use crate::usage::{NoUsage, SimulatedUsage, UseSite};
    use CellField as Cell;
    use FormField as F;
    use ResourceKind as K;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 2, 10).unwrap()
    }

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_802_000_000, 0).unwrap()
    }

    fn form(kind: K, code: &str) -> ResourceForm {
        let mut f = ResourceForm::for_new(kind, today());
        (f.code, f.description, f.unit, f.national) =
            (code.into(), format!("Recurso {code}"), "pza".into(), "10".into());
        f.subkind = ResourceSubkind::ALL.into_iter().find(|s| s.kind() == kind);
        f
    }

    fn add(s: &mut Session, f: &ResourceForm) -> Result<ResourceId, String> {
        let cmd = f.command(&s.doc().catalog, now(), today()).map_err(|p| format!("{p:?}"))?.expect("alta");
        s.execute(cmd).map(|e| e.resources[0]).map_err(|e| e.to_string())
    }

    fn edit(s: &mut Session, id: ResourceId, change: impl Fn(&mut ResourceForm)) -> Result<(), String> {
        let mut f = ResourceForm::for_edit(get(s, id));
        change(&mut f);
        match f.command(&s.doc().catalog, now(), today()) {
            Err(p) => Err(p.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")),
            Ok(Some(c)) => s.execute(c).map(drop).map_err(|e| e.to_string()),
            Ok(None) => Ok(()),
        }
    }

    fn cell(s: &mut Session, id: ResourceId, field: Cell, text: &str) -> Result<bool, String> {
        match set_cell(&s.doc().catalog, id, field, text, now(), today()).map_err(|e| e.to_string())? {
            Some(c) => s.execute(c).map(|_| true).map_err(|e| e.to_string()),
            None => Ok(false),
        }
    }

    fn get(s: &Session, id: ResourceId) -> &Resource {
        s.doc().catalog.resources.get(id).unwrap()
    }

    fn records(s: &Session, id: ResourceId) -> usize {
        s.doc().catalog.prices.of(id).map_or(0, |h| h.records().len())
    }

    fn session() -> Session {
        Session::new_project(ProjectInfo::default())
    }

    fn fields(p: &[FormProblem]) -> Vec<FormField> {
        p.iter().map(|p| p.field).collect()
    }

    #[test]
    fn dates_are_read_strictly() {
        assert_eq!(parse_date(" 5/1/2027 "), Ok(NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()));
        for bad in ["", "31/02/2027", "5/1/27", "2027-01-05", "5/1/2027 x", "05-01-2027", "+5/1/2027", "5/1/02027"] {
            assert!(parse_date(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn opening_and_accepting_without_changes_changes_nothing() {
        let mut d = crate::demo::demo_document();
        // Valores con ceros a la derecha, datos de equipo vacíos y fórmulas.
        let id = d.catalog.resources.find_code(K::Equipment, "EQ-001").unwrap();
        let mut r = d.catalog.resources.get(id).unwrap().clone();
        r.data = KindData::Equipment(Box::default());
        r.weight_kg = Some(dec!(12.500));
        r.formula_national = "costo * 1.10".into();
        d.catalog.replace_resource(r).unwrap();
        for r in d.catalog.resources.all() {
            let f = ResourceForm::for_edit(r);
            assert_eq!(f.command(&d.catalog, now(), today()), Ok(None), "{}", r.code);
            assert!(!f.is_touched(today()));
        }
        assert!(!ResourceForm::for_new(K::Labor, today()).is_touched(today()));
    }

    #[test]
    fn what_cannot_be_read_is_reported_beside_its_field() {
        let c = Catalog::default();
        let mut f = form(K::Equipment, "");
        f.national = "12,34".into();
        f.indices[2] = "abc".into();
        f.weight = "-1".into();
        f.useful_life = "mil".into();
        f.date = "31/02/2027".into();
        f.price_date = "32/01/2027".into();
        f.formulas[0] = "precio * 2".into();
        f.formulas[1] = "costo *".into();
        let p = f.problems(&c, today());
        let mut got = fields(&p);
        got.sort();
        let mut expected = vec![
            F::Code,
            F::National,
            F::Date,
            F::PriceDate,
            F::Index(3),
            F::Weight,
            F::UsefulLife,
            F::Formula(CostPart::National),
            F::Formula(CostPart::Foreign),
        ];
        expected.sort();
        assert_eq!(got, expected, "{p:?}");
        assert!(f.command(&c, now(), today()).is_err());
        let blank = ResourceForm::for_new(K::Equipment, today());
        assert_eq!(
            fields(&blank.problems(&c, today())),
            [F::Code, F::Description, F::Unit, F::Subkind, F::National],
            "lo obligatorio de una ficha vacía"
        );
        assert_eq!((blank.date.as_str(), blank.price_date.as_str()), ("10/02/2027", ""));
    }

    #[test]
    fn a_new_cost_takes_todays_date_unless_the_user_writes_one() {
        let mut s = session();
        let mut f = form(K::Material, "A");
        f.price_date = "05/01/2027".into();
        let id = add(&mut s, &f).unwrap();
        cell(&mut s, id, Cell::National, "12.5").unwrap();
        assert_eq!(get(&s, id).price.unwrap().date, today());
        edit(&mut s, id, |f| (f.national, f.price_date) = ("13".into(), "06/01/2027".into())).unwrap();
        assert_eq!(get(&s, id).price.unwrap().date, NaiveDate::from_ymd_opt(2027, 1, 6).unwrap());
        // Solo la fecha: también es un dato capturado y deja registro (RN‑18).
        assert!(cell(&mut s, id, Cell::PriceDate, "07/01/2027").unwrap());
        assert_eq!(records(&s, id), 4);
        assert!(!cell(&mut s, id, Cell::National, " 13.00 ").unwrap(), "el mismo valor no es un cambio");
        // Una fecha futura se admite con aviso (RN‑17).
        let mut f = ResourceForm::for_edit(get(&s, id));
        assert!(f.warnings(&s.doc().catalog, today()).is_empty());
        f.price_date = "11/02/2027".into();
        assert_eq!(f.warnings(&s.doc().catalog, today())[0].0, F::PriceDate);
        assert!(f.problems(&s.doc().catalog, today()).is_empty());
    }

    #[test]
    fn the_date_of_the_resource_and_the_one_of_its_price_are_two_data() {
        let mut s = session();
        let day = |d| NaiveDate::from_ymd_opt(2027, 1, d);
        // Sin costo: la del recurso se guarda, la del precio se reclama.
        let mut f = form(K::Matrix, "M");
        (f.national, f.date) = (String::new(), "05/01/2027".into());
        let id = add(&mut s, &f).unwrap();
        assert_eq!((get(&s, id).date, get(&s, id).price), (day(5), None));
        f.code = "M2".into();
        f.price_date = "06/01/2027".into();
        let p = f.problems(&s.doc().catalog, today());
        assert_eq!(fields(&p), [F::PriceDate]);
        assert!(p[0].reason.contains("capture el costo o bórrela"), "{}", p[0].reason);
        f.price_date = "ayer".into();
        assert_eq!(fields(&f.problems(&s.doc().catalog, today())), [F::PriceDate], "una sola observación");
        assert!(cell(&mut s, id, Cell::PriceDate, "06/01/2027").unwrap_err().contains("no hay ninguno"));
        // Con costo, cada una por su lado; cambiar una no toca la otra ni el historial.
        cell(&mut s, id, Cell::National, "10").unwrap();
        assert_eq!((get(&s, id).date, get(&s, id).cost_date()), (day(5), Some(today())));
        cell(&mut s, id, Cell::Date, "07/01/2027").unwrap();
        assert_eq!((get(&s, id).date, get(&s, id).cost_date(), records(&s, id)), (day(7), Some(today()), 1));
        cell(&mut s, id, Cell::PriceDate, "08/01/2027").unwrap();
        assert_eq!((get(&s, id).date, get(&s, id).cost_date(), records(&s, id)), (day(7), day(8), 2));
        // Quitar el costo se lleva su fecha, que queda en el historial; la del recurso sigue.
        cell(&mut s, id, Cell::National, "").unwrap();
        let last = s.doc().catalog.prices.of(id).unwrap().last().unwrap().clone();
        assert_eq!((get(&s, id).date, get(&s, id).cost_date()), (day(7), None));
        assert_eq!((last.origin, last.previous.map(|p| p.date)), (PriceChange::Removed, day(8)));
        // Quitar el costo y cambiar a la vez su fecha es una contradicción: se dice.
        cell(&mut s, id, Cell::National, "10").unwrap();
        let e = edit(&mut s, id, |f| (f.national, f.price_date) = (String::new(), "09/01/2027".into()));
        assert!(e.unwrap_err().contains("fecha del precio"));
        // La del recurso se puede dejar vacía.
        cell(&mut s, id, Cell::Date, " ").unwrap();
        assert_eq!(get(&s, id).date, None);
    }

    #[test]
    fn a_repeated_code_is_refused_in_the_form_the_cell_the_rename_and_the_conversion() {
        let mut s = session();
        let a = add(&mut s, &form(K::Material, "001")).unwrap();
        let labor = add(&mut s, &form(K::Labor, "001")).unwrap();
        let equipment = add(&mut s, &form(K::Equipment, "001")).unwrap();
        let b = add(&mut s, &form(K::Material, "Baño-2")).unwrap();
        let c = add(&mut s, &form(K::Material, "003")).unwrap();
        let before = s.doc().clone();
        for (id, code) in [(b, "001"), (b, " 001 "), (c, "báño-2"), (c, " BAÑO-2")] {
            assert!(add(&mut s, &form(K::Material, code)).unwrap_err().contains("ya existe"), "alta {code}");
            assert!(edit(&mut s, id, |f| f.code = code.into()).unwrap_err().contains("ya existe"), "ficha {code}");
            assert!(cell(&mut s, id, Cell::Code, code).unwrap_err().contains("ya existe"), "celda {code}");
        }
        for id in [labor, equipment] {
            let e = s.execute(Command::ConvertResource { id, kind: K::Material, subkind: None, at: now() });
            assert!(e.is_err(), "conversión");
        }
        assert_eq!(s.doc(), &before, "nada de eso cambió la obra");
        assert_eq!(s.doc().catalog.resources.len(), 5);
        // La misma clave escrita distinto en el mismo recurso sí se acepta.
        cell(&mut s, b, Cell::Code, "BAÑO-2").unwrap();
        assert_eq!(get(&s, a).code, "001");
    }

    #[test]
    fn cells_follow_the_rules_of_the_form() {
        let mut s = session();
        let id = add(&mut s, &form(K::Material, "A")).unwrap();
        let mut d = s.doc().clone();
        let f = d.catalog.families.add(None, "Eléctrico").unwrap();
        let sub = d.catalog.families.add(Some(f), "Cables").unwrap();
        let other = d.catalog.families.add(None, "Otros").unwrap();
        d.catalog.families.add(Some(other), "Varios").unwrap();
        d.catalog.families.add(Some(f), "Varios").unwrap();
        d.catalog.currencies.foreign = Some(Currency::new("USD", dec!(0.05)));
        let mut s = Session::from_document(d, None);
        assert!(cell(&mut s, id, Cell::Family, "electrico").unwrap());
        assert_eq!(get(&s, id).family, Some(f));
        assert!(cell(&mut s, id, Cell::Family, "cables").unwrap());
        assert_eq!(get(&s, id).family, Some(sub));
        let texts = [Cell::Family, Cell::Subfamily].map(|c| cell_text(&s.doc().catalog, get(&s, id), c));
        assert_eq!(texts, ["Eléctrico", "Cables"]);
        assert!(!cell(&mut s, id, Cell::Family, "ELECTRICO").unwrap(), "la misma familia no quita la subfamilia");
        assert!(!cell(&mut s, id, Cell::Family, "Eléctrico › Cables").unwrap());
        assert!(cell(&mut s, id, Cell::Subfamily, "").unwrap());
        assert_eq!(get(&s, id).family, Some(f), "sin subfamilia se queda con la familia");
        assert!(cell(&mut s, id, Cell::Subfamily, "varios").unwrap(), "la de su familia, aunque haya otra igual");
        assert!(s.doc().catalog.families.label(get(&s, id).family) == "Eléctrico › Varios");
        assert!(cell(&mut s, id, Cell::Subfamily, "nueva").unwrap_err().contains("no tiene la subfamilia"));
        assert!(cell(&mut s, id, Cell::Family, "varios").unwrap_err().contains("hay varias"));
        assert!(cell(&mut s, id, Cell::Family, "nueva").unwrap_err().contains("no existe"));
        assert!(cell(&mut s, id, Cell::Family, " ").unwrap());
        assert_eq!(get(&s, id).family, None);
        assert!(cell(&mut s, id, Cell::Subfamily, "varios").unwrap_err().contains("escriba primero la familia"));
        assert!(cell(&mut s, id, Cell::Subfamily, "cables").unwrap());
        assert_eq!(get(&s, id).family, Some(sub));
        // Índices y clave de usuario (A-01).
        assert!(cell(&mut s, id, Cell::Index(3), "1.25").unwrap() && cell(&mut s, id, Cell::UserCode, "u-7").unwrap());
        assert_eq!((get(&s, id).indices[2], get(&s, id).user_code.as_str()), (Some(dec!(1.25)), "u-7"));
        assert_eq!(cell_text(&s.doc().catalog, get(&s, id), Cell::Index(3)), "1.25");
        assert!(cell(&mut s, id, Cell::Index(6), "-1").is_err());
        s.undo().unwrap();
        s.undo().unwrap();
        assert_eq!((get(&s, id).indices[2], get(&s, id).user_code.as_str()), (None, ""));
        for (field, text) in [
            (Cell::Code, ""),
            (Cell::Description, "  "),
            (Cell::Unit, ""),
            (Cell::Unit, "metro cuadrado"),
            (Cell::National, ""),
            (Cell::National, "-1"),
            (Cell::National, "1.1.1"),
            (Cell::Foreign, "x"),
            (Cell::Date, "hoy"),
            (Cell::PriceDate, "hoy"),
            (Cell::Unit, "%mo"),
        ] {
            let before = s.doc().clone();
            assert!(cell(&mut s, id, field, text).is_err(), "{field:?} {text:?}");
            assert_eq!(s.doc(), &before);
        }
        cell(&mut s, id, Cell::Foreign, "42").unwrap();
        assert_eq!(get(&s, id).price.unwrap().foreign, Some(Money(dec!(42))));
        cell(&mut s, id, Cell::National, "").unwrap();
        assert_eq!(get(&s, id).price.unwrap().national, None, "queda el costo extranjero");
        assert!(cell(&mut s, id, Cell::Foreign, "").is_err(), "no se queda sin ningún costo");
    }

    #[test]
    fn dates_out_of_place_are_noticed_and_accepted() {
        let s = session();
        let mut f = form(K::Material, "A");
        let of = |f: &ResourceForm| -> Vec<String> {
            f.warnings(&s.doc().catalog, today()).into_iter().map(|(_, w)| w).collect()
        };
        assert!(of(&f).is_empty());
        f.date = "24/12/0206".into();
        f.price_date = "01/01/2099".into();
        let w = of(&f);
        assert!(w[0].contains("la fecha del recurso (24/12/0206) es anterior a 1900"), "{w:?}");
        assert!(w[1].contains("la fecha del precio (01/01/2099) todavía no llega"), "{w:?}");
        assert!(f.command(&s.doc().catalog, now(), today()).is_ok(), "avisa, no rechaza");
    }

    #[test]
    fn a_copy_takes_the_next_code_and_starts_its_own_history() {
        let mut s = session();
        let a = add(&mut s, &form(K::Material, "MAT-009")).unwrap();
        add(&mut s, &form(K::Material, "MAT-010")).unwrap();
        let b = add(&mut s, &form(K::Material, "CEMENTO")).unwrap();
        let labor = add(&mut s, &form(K::Labor, "MAT-009")).unwrap();
        cell(&mut s, a, Cell::National, "77").unwrap();
        let before = s.doc().clone();
        let c = duplicate(&s.doc().catalog, &[a, a, b, labor], now()).unwrap();
        let ids = s.execute(c).unwrap().resources;
        let codes: Vec<_> = ids.iter().map(|id| get(&s, *id).code.clone()).collect();
        assert_eq!(codes, ["MAT-011", "MAT-012", "CEMENTO-2", "MAT-010"]);
        let copy = get(&s, ids[0]);
        assert_eq!(copy.price, get(&s, a).price);
        assert_ne!(copy.uid, get(&s, a).uid);
        let history = |id| s.doc().catalog.prices.of(id).unwrap().records().len();
        assert_eq!((history(a), history(ids[0])), (2, 1));
        s.undo().unwrap();
        assert_eq!(s.doc().catalog.resources.all(), before.catalog.resources.all());
        assert_eq!(consecutive_code(&s.doc().catalog, K::Material, "9", &BTreeSet::new()), "10");
        assert_eq!(consecutive_code(&s.doc().catalog, K::Material, "A99", &BTreeSet::new()), "A100");
    }

    #[test]
    fn usual_units_are_the_three_of_the_manual() {
        let all: Vec<_> = K::ALL.into_iter().filter_map(|k| usual_unit(k).map(|u| (k, u))).collect();
        assert_eq!(all, [(K::Labor, "jor"), (K::Tool, "(%)mo"), (K::Equipment, "hr")]);
        let r = Resource::new(crate::ids::new_uid(), K::Material, "A", "x", "pza");
        assert!(switches_percent(&r, "%mo") && !switches_percent(&r, "m2"));
    }

    fn quote(supplier: u64) -> Quote {
        Quote {
            id: 0,
            supplier,
            date: today(),
            valid_until: None,
            folio: String::new(),
            currency: CostPart::National,
            default_tax_mode: TaxMode::Without,
            default_tax_rate: None,
            voided: false,
            notes: String::new(),
        }
    }

    fn quote_line(quote: u64, resource: ResourceId) -> QuoteLine {
        QuoteLine {
            id: 0,
            quote,
            resource,
            sort_index: 0,
            supplier_description: String::new(),
            quoted_unit: "pza".into(),
            original_price: Money(dec!(9)),
            tax_mode: TaxMode::Without,
            tax_rate: None,
            unit_factor: dec!(1),
            net_price: None,
            comparable_price: None,
        }
    }

    fn attachment(resource: ResourceId) -> Attachment {
        Attachment {
            id: 0,
            owner: AttachmentOwner::Resource(resource),
            file_name: "nota.txt".into(),
            media_type: "text/plain".into(),
            hash_algorithm: "sha256".into(),
            hash: "x".into(),
            added: now(),
            description: String::new(),
            data: AttachmentBlob::new(b"nota".to_vec()),
        }
    }

    /// Obra con un recurso eliminable, uno con cambio de precio, uno con cotización,
    /// uno con adjunto y uno con uso simulado.
    fn five() -> (Session, [ResourceId; 5]) {
        let mut s = session();
        let ids = ["libre", "precio", "cotizado", "adjunto", "usado"]
            .map(|code| add(&mut s, &form(K::Material, code)).unwrap());
        cell(&mut s, ids[1], Cell::National, "11").unwrap();
        let mut d = s.doc().clone();
        let c = &mut d.catalog;
        let supplier = c.suppliers.add(Supplier::new("Proveedor")).unwrap();
        let quote = c.quotes.add(quote(supplier)).unwrap();
        c.quote_lines.add(quote_line(quote, ids[2])).unwrap();
        c.attachments.add(attachment(ids[3])).unwrap();
        c.check().unwrap();
        let mut s = Session::from_document(d, None);
        let uses = vec![ResourceUse::at(UseSite::MatrixComponent { matrix: ids[0] })];
        s.set_usage(Arc::new(SimulatedUsage([(ids[4], uses)].into())));
        (s, ids)
    }

    #[test]
    fn a_mixed_removal_deletes_deactivates_and_blocks_in_one_command() {
        let (mut s, ids) = five();
        let plan = removal_plan(s.doc(), s.usage(), &ids);
        assert_eq!(plan.summary(), "Se elimina 1, se desactivan 3, se bloquea 1.");
        assert_eq!(
            plan.items.iter().map(|i| &i.outcome).collect::<Vec<_>>()[..4],
            [
                &Removal::Delete,
                &Removal::Deactivate(vec![RelatedInfo::PriceHistory]),
                &Removal::Deactivate(vec![RelatedInfo::Quotes]),
                &Removal::Deactivate(vec![RelatedInfo::Attachments]),
            ]
        );
        assert!(plan.items[4].reason().contains("se usa en 1 lugar"));
        let before = s.doc().catalog.clone();
        s.execute(plan.command(false, now()).unwrap()).unwrap();
        let state = |s: &Session, i: usize| s.doc().catalog.resources.get(ids[i]).map(|r| r.status);
        let off = Some(ResourceStatus::Inactive);
        assert_eq!([0, 1, 2, 3, 4].map(|i| state(&s, i)), [None, off, off, off, Some(ResourceStatus::Active)]);
        s.undo().unwrap();
        assert_eq!(s.doc().catalog.resources, before.resources);
        assert_eq!(s.doc().catalog.prices, before.prices);
        s.redo().unwrap();
        assert_eq!(state(&s, 0), None);
        // Los que ya están inactivos se quedan; el usado se puede desactivar.
        let plan = removal_plan(s.doc(), s.usage(), &ids[1..]);
        assert_eq!(plan.summary(), "Se bloquea 1, se quedan como están 3.");
        assert_eq!(plan.command(false, now()), None);
        s.execute(plan.command(true, now()).unwrap()).unwrap();
        assert_eq!(state(&s, 4), off);
    }

    #[test]
    fn a_resource_in_use_is_neither_removed_nor_converted_by_any_command() {
        let (mut s, ids) = five();
        let used = ids[4];
        let before = s.doc().clone();
        for cmd in [
            Command::RemoveResource { id: used },
            Command::ConvertResource { id: used, kind: K::Tool, subkind: None, at: now() },
            Command::Batch {
                label: "x".into(),
                commands: vec![Command::RemoveResource { id: ids[0] }, Command::RemoveResource { id: used }],
            },
        ] {
            let e = s.execute(cmd).unwrap_err().to_string();
            assert!(e.contains("se usa en 1 lugar"), "{e}");
            assert_eq!(s.doc(), &before);
        }
        s.set_usage(Arc::new(NoUsage));
        s.execute(Command::RemoveResource { id: used }).unwrap();
    }

    #[test]
    fn states_change_nothing_but_the_state() {
        let (mut s, ids) = five();
        let (costs, prices) = (s.costs().clone(), s.doc().catalog.prices.clone());
        s.execute(set_active(&s.doc().catalog, &ids, false, now()).unwrap()).unwrap();
        assert!(ids.iter().all(|id| get(&s, *id).status == ResourceStatus::Inactive));
        assert_eq!(set_active(&s.doc().catalog, &ids, false, now()), None, "ya están inactivos");
        assert_eq!((s.costs(), &s.doc().catalog.prices), (&costs, &prices), "RN‑49");
        assert_eq!(s.history().undo_label(), Some("Desactivar 5 recursos"));
        // Un inactivo se edita y su clave sigue ocupada.
        cell(&mut s, ids[0], Cell::Description, "Otra").unwrap();
        assert!(add(&mut s, &form(K::Material, "LIBRE")).is_err());
        s.execute(set_active(&s.doc().catalog, &ids[..1], true, now()).unwrap()).unwrap();
        assert_eq!(get(&s, ids[0]).status, ResourceStatus::Active);
        for _ in 0..3 {
            s.undo().unwrap();
        }
        assert!(ids.iter().all(|id| get(&s, *id).status == ResourceStatus::Active));
    }

    #[test]
    fn everything_undoes_and_redoes_step_by_step() {
        let mut s = session();
        let id = add(&mut s, &form(K::Material, "A")).unwrap();
        let mut states = vec![s.doc().catalog.clone()];
        let mut step = |s: &mut Session, f: &dyn Fn(&mut Session)| {
            f(s);
            states.push(s.doc().catalog.clone());
        };
        step(&mut s, &|s| cell(s, id, Cell::Code, "B").map(drop).unwrap());
        step(&mut s, &|s| cell(s, id, Cell::National, "20").map(drop).unwrap());
        step(&mut s, &|s| {
            edit(s, id, |f| {
                (f.formulas[0], f.indices[0], f.weight) = ("costo * indice1".into(), "2".into(), "3".into());
                (f.brand, f.subkind) = ("Marca".into(), Some(ResourceSubkind::MaterialPermanent));
            })
            .unwrap();
        });
        assert_eq!(s.costs().get(id).unwrap().final_cost, Ok(Money(dec!(40))));
        step(&mut s, &|s| {
            let c = set_active(&s.doc().catalog, &[id], false, now()).unwrap();
            s.execute(c).unwrap();
        });
        let same = |a: &Catalog, b: &Catalog| {
            (&a.resources, a.prices.all().collect::<Vec<_>>()) == (&b.resources, b.prices.all().collect())
        };
        for state in states.iter().rev().skip(1) {
            s.undo().unwrap();
            assert!(same(&s.doc().catalog, state));
        }
        s.undo().unwrap();
        assert!(s.doc().catalog.resources.is_empty() && s.doc().catalog.prices.is_empty());
        for state in &states {
            s.redo().unwrap();
            assert!(same(&s.doc().catalog, state));
        }
    }

    #[test]
    fn undoing_after_saving_can_ask_for_another_code() {
        let mut d = ProjectDocument::default();
        let r = |n: u64| Resource {
            id: ResourceId(n),
            price: Some(CapturedPrice { national: Some(Money(dec!(1))), foreign: None, date: today() }),
            ..Resource::new(crate::ids::new_uid(), K::Material, "001", format!("Recurso {n}"), "pza")
        };
        let (one, two) = (ResourceId(1), ResourceId(2));
        d.catalog.resources = ResourceCatalog::from_stored(vec![r(1), r(2)], [two].into()).unwrap();
        let mut s = Session::from_document(d, None);
        let f = ResourceForm { code: "002".into(), ..ResourceForm::for_edit(get(&s, one)) };
        assert!(f.warnings(&s.doc().catalog, today())[0].1.contains("pedirá otra clave"), "se avisa antes");
        let plan = removal_plan(s.doc(), s.usage(), &[one]);
        assert!(plan.items[0].warning.is_some());
        cell(&mut s, one, Cell::Code, "002").unwrap();
        s.undo().unwrap();
        assert!(s.doc().catalog.resources.is_legacy_duplicate(two), "sin guardar regresa la marca");
        s.redo().unwrap();
        // Lo que hace la sesión al guardar.
        let mut d = s.doc().clone();
        d.catalog.mark_saved();
        let mut h = s.history().clone();
        let Err(AppError::Domain(DomainError::CodeTaken { suggestion, .. })) = h.undo(&mut d) else { panic!() };
        assert!(h.can_undo(), "un deshacer rechazado se puede volver a intentar");
        assert!(h.undo_with(&mut d, &[(one, " ".into())].into()).is_err());
        assert!(h.undo_with(&mut d, &[(one, "001".into())].into()).is_err());
        h.undo_with(&mut d, &[(one, suggestion.clone())].into()).unwrap();
        assert_eq!(d.catalog.resources.get(one).unwrap().code, suggestion);
        h.redo(&mut d).unwrap();
        assert_eq!(d.catalog.resources.get(one).unwrap().code, "002");
    }

    #[test]
    fn inherited_problems_are_listed_and_do_not_block_other_edits() {
        let mut d = ProjectDocument::default();
        let old = Resource {
            id: ResourceId(1),
            unit: "%mo".into(),
            formula_national: "precio * 2".into(),
            price: Some(CapturedPrice { national: Some(Money(dec!(3))), foreign: None, date: today() }),
            ..Resource::new(crate::ids::new_uid(), K::Tool, "HM", "Herramienta menor", "%mo")
        };
        d.catalog.resources = ResourceCatalog::from_stored(vec![old], Default::default()).unwrap();
        let mut s = Session::from_document(d, None);
        let count = |s: &Session| s.issues().iter().filter(|i| i.message.contains("por corregir")).count();
        assert_eq!(count(&s), 1);
        let id = ResourceId(1);
        cell(&mut s, id, Cell::Description, "Herramienta").unwrap();
        // Al corregir la unidad se corrige completa: sin costo.
        assert!(cell(&mut s, id, Cell::Unit, "(%)mo").is_err());
        edit(&mut s, id, |f| (f.unit, f.national) = ("(%) MO".into(), String::new())).unwrap();
        assert_eq!((count(&s), get(&s, id).unit.as_str()), (0, "(%)mo"));
        assert!(edit(&mut s, id, |f| f.formulas[0] = "precio * 3".into()).is_err(), "una fórmula nueva sí se revisa");
    }

    /// A‑01: la celda de un índice acepta lo mismo que la ficha, recalcula y se deshace.
    #[test]
    fn an_index_cell_recalculates_the_final_cost() {
        let mut doc = crate::demo::demo_document();
        let id = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-005").unwrap();
        let (now, today) = (Utc::now(), NaiveDate::from_ymd_opt(2026, 12, 24).unwrap());
        let f = crate::command::ResourceFormulas {
            id,
            national: "costo * indice2".into(),
            foreign: String::new(),
            indices: [None; 6],
            updated: None,
        };
        Command::SetResourceFormulas(Box::new(f)).apply(&mut doc).unwrap();
        let last = |doc: &ProjectDocument| {
            let t = neodapus_calc::CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
            t.get(id).unwrap().final_cost.clone().ok().map(|m| m.0)
        };
        assert_eq!(last(&doc), None, "falta el índice");
        let before = doc.clone();
        let c = set_cell(&doc.catalog, id, CellField::Index(2), "1.5", now, today).unwrap().unwrap();
        let (undo, _) = c.apply(&mut doc).unwrap();
        assert_eq!(last(&doc), Some(rust_decimal_macros::dec!(21.30)));
        assert!(set_cell(&doc.catalog, id, CellField::Index(2), "uno", now, today).is_err());
        undo.apply(&mut doc).unwrap();
        assert_eq!(doc.catalog.resources.all(), before.catalog.resources.all());
    }
}
