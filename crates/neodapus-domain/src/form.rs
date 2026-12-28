//! Reglas de la ficha de un recurso, en un solo lugar (RN‑02 a RN‑14).
//!
//! La ficha, la edición en celda, el alta, la conversión de tipo y cualquier
//! comando preguntan aquí, con [`Catalog::resource_problems`]: así ninguna ruta
//! admite lo que otra rechaza.
//!
//! Un recurso de una obra anterior puede traer datos que hoy no se admiten. Lo
//! que no se toca se respeta y se avisa; lo que cambia debe cumplir la regla
//! vigente (mismo criterio que D-071 para las monedas).

use std::fmt;

use crate::catalog::Catalog;
use crate::check::{check_code, check_line, check_number, check_paragraph, check_text};
use crate::currency::{CostPart, MAX_FORMULA_CHARS};
use crate::error::DomainError;
use crate::resource::{
    KindData, PercentBase, Resource, ResourceId, ResourceKind, ResourceStatus, ResourceSubkind, ResourceValue,
};

/// Dato de la ficha al que se refiere una observación.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FormField {
    Code,
    UserCode,
    Description,
    Unit,
    Subkind,
    Compound,
    Family,
    Supplier,
    Status,
    National,
    Foreign,
    /// Fecha del recurso.
    Date,
    /// Fecha del precio.
    PriceDate,
    Formula(CostPart),
    /// Índice 1 a 6.
    Index(u8),
    Weight,
    Inegi,
    Specs,
    Owner,
    Brand,
    Country,
    Model,
    Plates,
    Serial,
    Capacity,
    UsefulLife,
    HoursUsed,
    ImssClass,
    Scope,
    /// Campos personalizados del catálogo.
    Values,
    /// Uno de ellos, por su número.
    Value(u64),
}

impl FormField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Code => "clave",
            Self::UserCode => "clave de usuario",
            Self::Description => "descripción",
            Self::Unit => "unidad",
            Self::Subkind => "subtipo",
            Self::Compound => "compuesto",
            Self::Family => "familia",
            Self::Supplier => "proveedor",
            Self::Status => "estado",
            Self::National => "costo nacional",
            Self::Foreign => "costo extranjero",
            Self::Date => "fecha",
            Self::PriceDate => "fecha del precio",
            Self::Formula(CostPart::National) => "fórmula nacional",
            Self::Formula(CostPart::Foreign) => "fórmula extranjera",
            Self::Index(1) => "índice 1",
            Self::Index(2) => "índice 2",
            Self::Index(3) => "índice 3",
            Self::Index(4) => "índice 4",
            Self::Index(5) => "índice 5",
            Self::Index(_) => "índice 6",
            Self::Weight => "peso",
            Self::Inegi => "índice INEGI",
            Self::Specs => "especificaciones",
            Self::Owner => "propietario",
            Self::Brand => "marca",
            Self::Country => "país",
            Self::Model => "modelo",
            Self::Plates => "placas",
            Self::Serial => "número de serie",
            Self::Capacity => "capacidad",
            Self::UsefulLife => "vida útil",
            Self::HoursUsed => "horas de uso",
            Self::ImssClass => "clase de riesgo IMSS",
            Self::Scope => "alcance",
            Self::Values => "campos personalizados",
            Self::Value(_) => "campo personalizado",
        }
    }
}

/// Observación que impide aceptar un dato de la ficha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormProblem {
    pub field: FormField,
    pub reason: String,
}

impl fmt::Display for FormProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field.label(), self.reason)
    }
}

impl From<FormProblem> for DomainError {
    fn from(p: FormProblem) -> Self {
        Self::InvalidValue { field: p.field.label(), reason: p.reason }
    }
}

/// Largo máximo de los textos de una línea de los datos por naturaleza.
pub const MAX_LINE_CHARS: usize = 120;
/// Largo máximo de especificaciones y alcance.
pub const MAX_NOTE_CHARS: usize = 100_000;

/// `Ok` si esa nota se puede poner en un registro del historial de precios.
pub fn check_price_note(note: &str) -> Result<(), DomainError> {
    check_text("nota", note, 0, MAX_NOTE_CHARS)
}

/// `true` si la ficha de esa naturaleza lleva proveedor por omisión (Anexo B).
pub fn takes_supplier(kind: ResourceKind) -> bool {
    matches!(kind, ResourceKind::Material | ResourceKind::Equipment | ResourceKind::Subcontract)
}

impl Resource {
    /// `true` si su costo es obligatorio, en moneda nacional o en extranjera: los
    /// simples que no son porcentuales (Anexo B). Es una regla de NEODAPUS. El de un
    /// compuesto saldrá de su composición (M1.3) y el de un equipo de costo horario,
    /// de su análisis (M1.5): el manual solo pide capturarlo en la renta [pág. 78].
    pub fn needs_cost(&self) -> bool {
        !self.is_compound && self.percent_base.is_none() && self.subkind != Some(ResourceSubkind::EquipmentHourly)
    }

    /// `true` si es una herramienta con costo propio en lugar de un porcentaje. En el
    /// manual sus costos dicen «Sin efecto» y su unidad «generalmente será un (%)mo»
    /// [pág. 75]; admitirla también por pieza es una decisión de NEODAPUS.
    pub fn is_priced_tool(&self) -> bool {
        self.kind == ResourceKind::Tool && self.percent_base.is_none()
    }

    /// Pone la unidad como se escribe. `(%)mo`, `(%)m`, `(%)e` y `(%)he` son las
    /// unidades porcentuales: la unidad y su base cambian siempre juntas (RN‑11).
    pub fn set_unit(&mut self, text: &str) {
        self.percent_base = PercentBase::from_unit(text);
        self.unit = match self.percent_base {
            Some(b) => b.unit().to_string(),
            None => text.trim().to_string(),
        };
    }

    /// Lo que la ficha no cumple por sí sola, sin mirar el resto del catálogo.
    pub fn form_problems(&self) -> Vec<FormProblem> {
        use FormField as F;
        let mut out = Vec::new();
        let mut add = |field: F, reason: String| out.push(FormProblem { field, reason });
        // Las comprobaciones de texto y número ya traen su motivo.
        let mut test = |field: F, r: Result<(), DomainError>| match r {
            Ok(()) => {}
            Err(DomainError::InvalidValue { reason, .. }) => add(field, reason),
            Err(e) => add(field, e.to_string()),
        };
        test(F::Code, check_code(&self.code));
        test(F::UserCode, check_line("", &self.user_code, 0, 30));
        test(F::Description, check_paragraph("", &self.description, 1, 2000));
        test(F::Unit, check_line("", &self.unit, 1, 12));
        test(F::Formula(CostPart::National), check_text("", &self.formula_national, 0, MAX_FORMULA_CHARS));
        test(F::Formula(CostPart::Foreign), check_text("", &self.formula_foreign, 0, MAX_FORMULA_CHARS));
        for (i, v) in self.indices.iter().enumerate() {
            test(F::Index(i as u8 + 1), v.map_or(Ok(()), |v| check_number("", v)));
        }
        if let Some(p) = &self.price {
            test(F::National, p.national.map_or(Ok(()), |v| check_number("", v.0)));
            test(F::Foreign, p.foreign.map_or(Ok(()), |v| check_number("", v.0)));
        }
        test(F::Weight, self.weight_kg.map_or(Ok(()), |v| check_number("", v)));
        test(F::Inegi, check_line("", &self.inegi_index, 0, 60));
        test(F::Specs, check_text("", &self.specs, 0, MAX_NOTE_CHARS));
        let mut line = |field, text: &str| test(field, check_line("", text, 0, MAX_LINE_CHARS));
        match &self.data {
            KindData::None => {}
            KindData::Material(m) => {
                line(F::Brand, &m.brand);
                line(F::Country, &m.country);
            }
            KindData::Labor(l) => line(F::ImssClass, &l.imss_class),
            KindData::Equipment(e) => {
                for (field, text) in [
                    (F::Owner, &e.owner),
                    (F::Brand, &e.brand),
                    (F::Model, &e.model),
                    (F::Plates, &e.plates),
                    (F::Serial, &e.serial),
                    (F::Country, &e.country),
                    (F::Capacity, &e.capacity),
                ] {
                    line(field, text);
                }
                test(F::UsefulLife, e.useful_life_hours.map_or(Ok(()), |v| check_number("", v)));
                test(F::HoursUsed, e.hours_used.map_or(Ok(()), |v| check_number("", v)));
            }
            KindData::Work(w) => test(F::Scope, check_text("", &w.scope, 0, MAX_NOTE_CHARS)),
        }
        match self.kind {
            ResourceKind::Equipment | ResourceKind::Subcontract if self.subkind.is_none() => {
                add(F::Subkind, "es obligatorio en equipo y en trabajos".into());
            }
            ResourceKind::Tool if self.is_compound => {
                add(F::Compound, "la herramienta nunca es compuesta".into());
            }
            ResourceKind::Matrix if !self.is_compound => add(F::Compound, "una matriz siempre es compuesta".into()),
            _ => {}
        }
        if self.supplier.is_some() && !takes_supplier(self.kind) {
            add(F::Supplier, format!("no aplica en {}", self.kind.catalog_label().to_lowercase()));
        }
        let written = PercentBase::from_unit(&self.unit);
        if self.percent_base.is_some() && self.is_compound {
            add(F::Unit, "un recurso compuesto no puede ser porcentual".into());
        } else if self.is_compound && PercentBase::has_sign(&self.unit) {
            // Aquí no se sugieren las cuatro unidades: un compuesto tampoco las admite.
            add(
                F::Unit,
                format!("«{}» lleva % y un recurso compuesto no puede ser porcentual; use una unidad sin %", self.unit),
            );
        } else if self.percent_base.is_some() && self.price.is_some() {
            add(F::National, "un recurso porcentual no tiene costo propio; déjelo vacío".into());
        } else if written != self.percent_base {
            add(
                F::Unit,
                match written {
                    Some(b) => format!("«{}» es una unidad porcentual: elija {} y quite el costo", self.unit, b.unit()),
                    None => "no corresponde a la base porcentual".into(),
                },
            );
        } else if let Some(b) = written.filter(|b| self.unit != b.unit()) {
            add(F::Unit, format!("«{}» se escribe {}", self.unit, b.unit()));
        } else if written.is_none() && PercentBase::has_sign(&self.unit) {
            // Regla de NEODAPUS: no se adivina la base ni se toma por unidad común.
            let known = PercentBase::ALL.map(|b| format!("{} ({})", b.unit(), b.label())).join(", ");
            add(F::Unit, format!("«{}» lleva % y no es una unidad porcentual; use una de estas: {known}", self.unit));
        }
        // Aparte de la unidad: sin una de las cuatro bases, el costo sigue siendo obligatorio.
        if written.is_none() && self.needs_cost() && self.price.is_none() {
            add(F::National, "capture el costo; puede ser cero".into());
        }
        out
    }

    /// `true` si el dato es el mismo en las dos fichas.
    fn same_field(&self, o: &Resource, field: FormField) -> bool {
        use FormField as F;
        let equipment = |r: &Resource| match &r.data {
            KindData::Equipment(e) => (**e).clone(),
            _ => Default::default(),
        };
        match field {
            F::Code => self.kind == o.kind && self.code == o.code,
            F::UserCode => self.user_code == o.user_code,
            F::Description => self.description == o.description,
            F::Unit => (&self.unit, self.percent_base, self.is_compound) == (&o.unit, o.percent_base, o.is_compound),
            F::Subkind => (self.kind, self.subkind) == (o.kind, o.subkind),
            F::Compound => (self.kind, self.is_compound) == (o.kind, o.is_compound),
            F::Family => self.family == o.family,
            F::Supplier => (self.kind, self.supplier) == (o.kind, o.supplier),
            F::Status => (self.status, self.merged_into) == (o.status, o.merged_into),
            F::Date => self.date == o.date,
            F::National | F::Foreign | F::PriceDate => {
                (self.price, self.needs_cost(), self.percent_base) == (o.price, o.needs_cost(), o.percent_base)
            }
            F::Formula(p) => self.own_formula(p) == o.own_formula(p),
            F::Index(i) => self.indices.get(usize::from(i) - 1) == o.indices.get(usize::from(i) - 1),
            F::Weight => self.weight_kg == o.weight_kg,
            F::Inegi => self.inegi_index == o.inegi_index,
            F::Specs => self.specs == o.specs,
            F::UsefulLife => equipment(self).useful_life_hours == equipment(o).useful_life_hours,
            F::HoursUsed => equipment(self).hours_used == equipment(o).hours_used,
            // Cada texto de los datos por naturaleza se compara por separado: un
            // motivo igual con el mismo texto es el mismo problema.
            F::Owner
            | F::Brand
            | F::Country
            | F::Model
            | F::Plates
            | F::Serial
            | F::Capacity
            | F::ImssClass
            | F::Scope => self.line(field) == o.line(field),
            F::Values => self.values == o.values && self.kind == o.kind,
            F::Value(id) => self.values.get(&id) == o.values.get(&id) && self.kind == o.kind,
        }
    }

    fn line(&self, field: FormField) -> &str {
        use FormField as F;
        match (&self.data, field) {
            (KindData::Material(m), F::Brand) => &m.brand,
            (KindData::Material(m), F::Country) => &m.country,
            (KindData::Labor(l), F::ImssClass) => &l.imss_class,
            (KindData::Work(w), F::Scope) => &w.scope,
            (KindData::Equipment(e), F::Owner) => &e.owner,
            (KindData::Equipment(e), F::Brand) => &e.brand,
            (KindData::Equipment(e), F::Country) => &e.country,
            (KindData::Equipment(e), F::Model) => &e.model,
            (KindData::Equipment(e), F::Plates) => &e.plates,
            (KindData::Equipment(e), F::Serial) => &e.serial,
            (KindData::Equipment(e), F::Capacity) => &e.capacity,
            _ => "",
        }
    }
}

impl Catalog {
    /// Todo lo que impide aceptar esa ficha en el catálogo. `r` es un alta si su
    /// identificador no existe; si existe, no cuenta lo que ya venía mal y no se
    /// tocó.
    pub fn resource_problems(&self, r: &Resource) -> Vec<FormProblem> {
        let old = self.resources.get(r.id);
        let mut out: Vec<FormProblem> = Vec::new();
        let mut keep = |p: FormProblem, inherited: &[FormProblem]| {
            if !old.is_some_and(|o| inherited.contains(&p) && r.same_field(o, p.field)) {
                out.push(p);
            }
        };
        let before = old.map(Resource::form_problems).unwrap_or_default();
        for p in r.form_problems() {
            keep(p, &before);
        }
        let links = old.map(|o| self.link_problems(o)).unwrap_or_default();
        for p in self.link_problems(r) {
            keep(p, &links);
        }
        // Un valor que cambia cumple todo lo de su campo; el que ya estaba se respeta aunque
        // no quepa (M1.2.8, detalle 27).
        for (id, v) in r.values.iter().filter(|(id, v)| old.and_then(|o| o.values.get(*id)) != Some(*v)) {
            let Some(f) = self.fields.get(*id).filter(|f| f.applies_to(r.kind) && f.kind.accepts(v)) else { continue };
            if let Err(DomainError::InvalidValue { reason, .. }) = f.check_new_value(v) {
                out.push(FormProblem { field: FormField::Value(*id), reason });
            }
        }
        if let Some(why) = self.unit_block(r.id, &r.unit) {
            out.push(FormProblem { field: FormField::Unit, reason: why });
        }
        // Una clave ocupada nunca se hereda: la marca la lleva el catálogo.
        if let Some(x) = self.resources.occupant(r) {
            let by = self.resources.get(x).and_then(|x| self.replacement_text(x));
            let by = by.map(|t| format!("; está homologado: {t}")).unwrap_or_default();
            out.push(FormProblem {
                field: FormField::Code,
                reason: format!("«{}» ya existe en {} («{}»){by}", r.code, r.kind.catalog_label(), self.code_of(x)),
            });
        }
        out
    }

    fn code_of(&self, id: ResourceId) -> String {
        self.resources.get(id).map(|r| r.code.clone()).unwrap_or_default()
    }

    /// Referencias de una ficha a otras entidades y tipo de sus valores.
    pub(crate) fn link_problems(&self, r: &Resource) -> Vec<FormProblem> {
        use FormField as F;
        let mut out = Vec::new();
        let mut add = |field, reason: String| out.push(FormProblem { field, reason });
        if let Some(f) = r.family
            && self.families.get(f).is_none()
        {
            add(F::Family, format!("su familia ({f}) no existe"));
        }
        if let Some(s) = r.supplier
            && self.suppliers.get(s).is_none()
        {
            add(F::Supplier, format!("su proveedor ({s}) no existe"));
        }
        if let Some(t) = r.merged_into {
            match self.resources.get(t) {
                None => add(F::Status, format!("el recurso que lo sustituye ({t}) no existe")),
                Some(x) if x.kind != r.kind => {
                    add(F::Status, "el recurso que lo sustituye es de otra naturaleza".into());
                }
                _ => {}
            }
        }
        if r.price.is_some_and(|p| p.foreign.is_some()) && self.currencies.foreign.is_none() {
            add(F::Foreign, "tiene costo en moneda extranjera y no hay moneda extranjera definida".into());
        }
        for (id, v) in &r.values {
            match self.fields.get(*id) {
                None => add(F::Values, format!("tiene un valor del campo {id}, que no existe")),
                Some(f) if f.scope.is_some_and(|k| k != r.kind) => {
                    add(F::Values, format!("tiene un valor del campo «{}», que es de otra naturaleza", f.name));
                }
                Some(f) if !f.kind.accepts(v) => {
                    add(F::Values, format!("el valor del campo «{}» no es de su tipo", f.name));
                }
                Some(f) if matches!(v, ResourceValue::Number(n) if check_number("", n.abs()).is_err()) => {
                    add(F::Values, format!("el valor del campo «{}» está fuera de rango", f.name));
                }
                _ => {}
            }
        }
        out
    }

    /// Datos que se pierden al convertir un recurso a otra naturaleza (RN‑09).
    pub fn conversion_losses(&self, r: &Resource, kind: ResourceKind) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(s) = r.subkind {
            out.push(format!("subtipo «{}»", s.label()));
        }
        if r.data != KindData::None {
            out.push(format!("datos propios de {}", r.kind.catalog_label().to_lowercase()));
        }
        if r.supplier.is_some() && !takes_supplier(kind) {
            out.push("proveedor por omisión".into());
        }
        if r.is_compound && kind == ResourceKind::Tool {
            out.push("marca de compuesto".into());
        }
        let foreign = |id: &u64| self.fields.get(*id).is_some_and(|f| f.scope.is_some_and(|k| k != kind));
        let lost: Vec<String> = r
            .values
            .keys()
            .filter(|id| foreign(id))
            .filter_map(|id| self.fields.get(*id).map(|f| format!("«{}»", f.name)))
            .collect();
        if !lost.is_empty() {
            out.push(format!("campos {}", lost.join(", ")));
        }
        out
    }

    /// La misma ficha en otra naturaleza, sin los datos que allá no existen.
    pub fn converted(&self, r: &Resource, kind: ResourceKind, subkind: Option<ResourceSubkind>) -> Resource {
        let mut n = Resource { kind, subkind, data: KindData::None, ..r.clone() };
        if !takes_supplier(kind) {
            n.supplier = None;
        }
        n.is_compound = match kind {
            ResourceKind::Tool => false,
            ResourceKind::Matrix => true,
            _ => n.is_compound,
        };
        n.values.retain(|id, _| self.fields.get(*id).is_none_or(|f| f.scope.is_none_or(|k| k == kind)));
        n
    }

    /// Por qué no se puede convertir ese recurso, si es el caso (RN‑09). Los usos
    /// los revisa la capa de servicios.
    pub fn conversion_block(&self, r: &Resource) -> Option<String> {
        if r.status == ResourceStatus::Merged {
            return Some(format!("«{}» está homologado; no se convierte", r.code));
        }
        let why = self.related_info(r.id);
        (!why.is_empty()).then(|| {
            let list: Vec<_> = why.into_iter().map(|w| w.label()).collect();
            format!("«{}» tiene {}; no se convierte", r.code, list.join(", "))
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rust_decimal_macros::dec;

    use super::*;
    use crate::catalog::tests::{NOW, R, price};
    use crate::catalog::{PriceMeta, RelatedInfo, ResourceState, Returned};
    use crate::currency::Currency;
    use crate::money::Money;
    use crate::price::{CapturedPrice, PriceChange};
    use crate::purchasing::Supplier;
    use crate::resource::tests::{res, uid};
    use crate::resource::{EquipmentData, MaterialData, ResourceCatalog, ResourceSubkind, WorkData};
    use FormField as F;
    use ResourceKind as K;

    const CAPTURE: PriceMeta<'static> = PriceMeta { origin: PriceChange::Captured, ..META };
    const META: PriceMeta<'static> =
        PriceMeta { origin: PriceChange::Captured, at: NOW, costing: R, quote_line: None, note: "" };

    fn full(n: u64, kind: K, code: &str) -> Resource {
        Resource { price: Some(price(dec!(10))), ..res(n, kind, code) }
    }

    fn fields(p: &[FormProblem]) -> Vec<FormField> {
        p.iter().map(|p| p.field).collect()
    }

    fn get(c: &Catalog, id: ResourceId) -> Resource {
        c.resources.get(id).unwrap().clone()
    }

    /// Catálogo leído de un archivo con esas fichas y esas marcas.
    fn stored(items: Vec<Resource>, marks: &[u64]) -> Catalog {
        let marks = marks.iter().map(|m| ResourceId(*m)).collect::<BTreeSet<_>>();
        Catalog { resources: ResourceCatalog::from_stored(items, marks).unwrap(), ..Catalog::default() }
    }

    fn with_id(n: u64, r: Resource) -> Resource {
        Resource { id: ResourceId(n), ..r }
    }

    #[test]
    fn every_kind_and_subkind_is_created_with_its_initial_record() {
        let mut c = Catalog::default();
        let mut n = 0;
        for kind in K::ALL {
            let subkinds: Vec<Option<ResourceSubkind>> = ResourceSubkind::ALL
                .into_iter()
                .filter(|s| s.kind() == kind)
                .map(Some)
                .chain((!matches!(kind, K::Equipment | K::Subcontract)).then_some(None))
                .collect();
            for (i, subkind) in subkinds.into_iter().enumerate() {
                n += 1;
                // Las mismas claves en cada naturaleza: 001, 002…
                let r = Resource { subkind, ..full(n, kind, &format!("{:03}", i + 1)) };
                let id = c.create_resource(r, NOW, R).unwrap();
                let h = c.prices.of(id).unwrap();
                assert!(!h.has_several_prices() && h.records().len() == 1);
            }
        }
        assert_eq!(n, 16, "8 naturalezas y sus 10 subtipos");
        c.check().unwrap();
    }

    #[test]
    fn a_taken_code_is_refused_in_every_route() {
        let mut c = Catalog::default();
        let a = c.create_resource(full(1, K::Material, "Cañería-1"), NOW, R).unwrap();
        let b = c.create_resource(full(2, K::Material, "002"), NOW, R).unwrap();
        let l = c.create_resource(full(3, K::Labor, "Cañería-1"), NOW, R).unwrap();
        let before = c.clone();
        for code in ["Cañería-1", " cañería-1 ", "CAÑERIA-1", "Canería-1"] {
            let e = c.create_resource(full(9, K::Material, code), NOW, R);
            if code == "Canería-1" {
                // La «ñ» es otra letra (RN‑03): es otra clave.
                e.unwrap();
                c = before.clone();
                continue;
            }
            assert!(matches!(e, Err(DomainError::DuplicateCode { .. })), "{code}: {e:?}");
            let e = c.update_resource(Resource { code: code.into(), ..get(&c, b) }, CAPTURE);
            assert!(matches!(e, Err(DomainError::DuplicateCode { .. })), "{code}: {e:?}");
            let p = c.resource_problems(&Resource { code: code.into(), ..get(&c, b) });
            assert!(p.iter().all(|p| p.field == F::Code), "{p:?}");
            assert!(p.last().unwrap().reason.contains("ya existe en Materiales"), "{p:?}");
        }
        let e = c.convert_resource(l, K::Material, None, CAPTURE);
        assert!(matches!(e, Err(DomainError::DuplicateCode { .. })), "{e:?}");
        // Su propia clave escrita distinto sí se acepta.
        assert!(c.update_resource(Resource { code: "CAÑERÍA-1".into(), ..get(&c, a) }, CAPTURE).unwrap());
        assert_eq!(c.resources.free_code(K::Material, "002"), "002-2");
        assert_eq!(c.resources.free_code(K::Material, &"x".repeat(30)).chars().count(), 30);
    }

    #[test]
    fn inherited_duplicates_can_be_edited_but_never_joined() {
        let items = vec![
            with_id(1, full(1, K::Material, "001")),
            with_id(2, full(2, K::Material, " 001 ")),
            with_id(3, full(3, K::Material, "003")),
        ];
        let mut c = stored(items, &[2]);
        // El repetido se edita sin tocar su clave, y sigue marcado.
        c.update_resource(Resource { description: "Otra".into(), ..get(&c, ResourceId(2)) }, CAPTURE).unwrap();
        assert!(c.resources.is_legacy_duplicate(ResourceId(2)));
        // Nadie más entra al grupo.
        let before = c.clone();
        assert!(c.update_resource(Resource { code: "001".into(), ..get(&c, ResourceId(3)) }, CAPTURE).is_err());
        assert!(c.create_resource(full(9, K::Material, " 001"), NOW, R).is_err());
        assert_eq!(c, before);
        // Uno sale; al querer regresar a mano, ya no entra.
        c.update_resource(Resource { code: "001-B".into(), ..get(&c, ResourceId(2)) }, CAPTURE).unwrap();
        assert!(c.resources.legacy_duplicates().is_empty());
        assert!(c.update_resource(Resource { code: " 001 ".into(), ..get(&c, ResourceId(2)) }, CAPTURE).is_err());
    }

    #[test]
    fn cost_and_percent_units_follow_one_rule() {
        let c = Catalog::default();
        let r = res(1, K::Tool, "HM");
        assert_eq!(fields(&c.resource_problems(&r)), [F::National], "un simple necesita costo");
        assert!(c.resource_problems(&Resource { is_compound: true, ..res(1, K::Material, "C") }).is_empty());
        for (text, base) in [("(%)mo", "(%)mo"), (" % MO ", "(%)mo"), ("%he", "(%)he"), ("(%) M", "(%)m")] {
            let mut p = r.clone();
            p.set_unit(text);
            assert_eq!((p.unit.as_str(), p.percent_base.is_some()), (base, true));
            assert!(c.resource_problems(&p).is_empty(), "{text}");
            p.price = Some(price(dec!(1)));
            assert_eq!(fields(&c.resource_problems(&p)), [F::National], "un porcentual no lleva costo");
        }
        let mut p = full(1, K::Tool, "HM");
        p.set_unit(" pza ");
        assert_eq!((p.unit.as_str(), p.percent_base), ("pza", None));
        // La unidad porcentual puesta sin su base (un archivo de otra versión).
        let bad = Resource { unit: "%mo".into(), ..full(1, K::Tool, "HM") };
        assert_eq!(fields(&c.resource_problems(&bad)), [F::Unit]);
        let zero = Resource { price: Some(price(dec!(0))), ..r };
        assert!(c.resource_problems(&zero).is_empty(), "cero es un costo capturado");
    }

    /// P‑02: una unidad con signo de porcentaje es una de las cuatro, escrita en su
    /// forma canónica, o no se acepta. Nunca pasa como unidad ordinaria.
    #[test]
    fn a_unit_with_a_percent_sign_is_one_of_the_four_or_is_refused() {
        let c = Catalog::default();
        for base in PercentBase::ALL {
            let key = base.key();
            for text in [
                format!("(%){key}"),
                format!("%{key}"),
                format!("  ( % ) {}  ", key.to_uppercase()),
                format!("% {key}"),
                format!("(%)\u{a0}{key}"),
            ] {
                let mut r = res(1, K::Tool, "P");
                r.set_unit(&text);
                assert_eq!((r.unit.as_str(), r.percent_base), (base.unit(), Some(base)), "{text:?}");
                assert!(c.resource_problems(&r).is_empty(), "{text:?}");
            }
        }
        let wrong = [
            "%", "(%)", "(%)mat", "3%mo", "(3%)mo", "(%)h", "(%)eq", "(%)m.o.", "(%)mo.", "mo%", "%(mo)", "((%)mo",
            "(%mo", "％mo", "(﹪)m", "٪e", "100%", "(%)mo/m",
        ];
        for text in wrong {
            // Con o sin costo propio, y en cualquier naturaleza.
            for (kind, cost) in [(K::Tool, true), (K::Tool, false), (K::Material, true), (K::Matrix, true)] {
                let mut r = full(1, kind, "P");
                r.price = r.price.filter(|_| cost);
                r.set_unit(text);
                assert_eq!((r.unit.as_str(), r.percent_base), (text, None), "se queda como se escribió");
                let p = c.resource_problems(&r);
                let said = p.iter().find(|p| p.field == F::Unit).unwrap_or_else(|| panic!("{text} pasó: {p:?}"));
                // Un compuesto no admite ninguna de las cuatro: el aviso no las sugiere.
                let named =
                    PercentBase::ALL.iter().filter(|b| said.reason.contains(&format!("{} (", b.unit()))).count();
                assert_eq!(named, if r.is_compound { 0 } else { 4 }, "{}", said.reason);
                assert_eq!(said.reason.contains("use una unidad sin %"), r.is_compound, "{}", said.reason);
            }
        }
        // Tampoco si la escritura es de las que se reconocen y viene de un archivo anterior.
        let old = Resource { unit: "%mo".into(), ..full(1, K::Matrix, "P") };
        let p = c.resource_problems(&old);
        assert!(fields(&p) == [F::Unit] && p[0].reason.contains("use una unidad sin %"), "{p:?}");
        // Las unidades comunes no cambian.
        for text in ["pza", "m", "mo", "e", "he", "m2", "hr", "jor", "m³/h"] {
            let mut r = full(1, K::Material, "P");
            r.set_unit(text);
            assert!(r.unit == text && r.percent_base.is_none() && c.resource_problems(&r).is_empty(), "{text}");
        }
        // Reconocida, pero guardada con otra forma: también se señala.
        let mut r = res(1, K::Tool, "P");
        (r.unit, r.percent_base) = ("%mo".into(), Some(PercentBase::Labor));
        assert_eq!(fields(&c.resource_problems(&r)), [F::Unit]);
    }

    /// Fichas que pueden quedarse sin precio, ya con uno: compuesto, matriz, equipo de
    /// costo horario y herramienta que pasa a porcentual.
    fn may_lose_their_price() -> Vec<(Resource, Resource)> {
        let hourly = Some(ResourceSubkind::EquipmentHourly);
        let mut percent = Resource { price: None, ..full(4, K::Tool, "4") };
        percent.set_unit("(%)mo");
        let same = |r: Resource| (r.clone(), Resource { price: None, ..r });
        vec![
            same(Resource { is_compound: true, ..full(1, K::Material, "1") }),
            same(full(2, K::Matrix, "2")),
            same(Resource { subkind: hourly, ..full(3, K::Equipment, "3") }),
            (full(4, K::Tool, "4"), percent),
        ]
    }

    #[test]
    fn removing_a_price_leaves_its_record_and_the_one_it_had() {
        for (with, without) in may_lose_their_price() {
            let mut c = Catalog::default();
            let id = c.create_resource(with, NOW, R).unwrap();
            let old = get(&c, id);
            let new = Resource { id, uid: old.uid, ..without };
            assert!(c.update_resource(new, CAPTURE).unwrap());
            let h = c.prices.of(id).unwrap();
            let last = h.last().unwrap();
            assert_eq!((h.records().len(), get(&c, id).price), (2, None));
            assert_eq!((last.origin, last.captured(), last.previous), (PriceChange::Removed, None, old.price));
            assert_eq!(last.recorded_at, NOW, "con su fecha y hora");
            assert_eq!(c.reconcile_prices(NOW, R), (vec![], vec![]));
            c.check().unwrap();
        }
        // Donde el costo es obligatorio sigue sin poderse quitar, y nada cambia.
        for r in [full(1, K::Material, "A"), full(2, K::Labor, "A"), full(3, K::Freight, "A")] {
            let mut c = Catalog::default();
            let id = c.create_resource(r, NOW, R).unwrap();
            let before = c.clone();
            let e = c.update_resource(Resource { price: None, ..get(&c, id) }, CAPTURE).unwrap_err();
            assert!(e.to_string().contains("puede ser cero"), "{e}");
            assert_eq!(c, before);
        }
    }

    #[test]
    fn only_the_hourly_equipment_is_created_without_a_cost() {
        let c = Catalog::default();
        for (subkind, expected) in
            [(ResourceSubkind::EquipmentHourly, vec![]), (ResourceSubkind::EquipmentRental, vec![F::National])]
        {
            let r = Resource { subkind: Some(subkind), ..res(1, K::Equipment, "EQ") };
            assert_eq!(fields(&c.resource_problems(&r)), expected, "{subkind:?}");
            // Capturarlo sigue siendo posible.
            assert!(c.resource_problems(&Resource { price: Some(price(dec!(1))), ..r }).is_empty());
        }
        // Pasar de costo horario a renta sin costo: la renta lo necesita.
        let mut c = c;
        let hourly = Resource { subkind: Some(ResourceSubkind::EquipmentHourly), ..res(1, K::Equipment, "EQ") };
        let id = c.create_resource(hourly, NOW, R).unwrap();
        assert!(c.prices.of(id).is_none(), "sin precio no hay registro");
        let rental = Resource { subkind: Some(ResourceSubkind::EquipmentRental), ..get(&c, id) };
        assert_eq!(fields(&c.resource_problems(&rental)), [F::National]);
        assert!(c.convert_resource(id, K::Material, None, CAPTURE).is_err(), "un material también");
        // Vale con el costo en la moneda extranjera.
        c.currencies.foreign = Some(Currency::new("USD", dec!(0.05)));
        let p = CapturedPrice { national: None, foreign: Some(Money(dec!(3))), ..price(dec!(0)) };
        c.update_resource(Resource { price: Some(p), ..rental }, CAPTURE).unwrap();
    }

    #[test]
    fn the_history_protects_when_there_has_been_more_than_one_price() {
        let at = |m, d| CapturedPrice { date: crate::price::tests::date(2027, 1, d), ..price(m) };
        let (ten, twelve) = (Some(at(dec!(10), 5)), Some(at(dec!(12), 5)));
        // Precios por los que pasa una matriz, el primero en el alta, y si queda protegida.
        let cases: [(&[Option<CapturedPrice>], bool); 9] = [
            (&[None], false),
            (&[ten], false),
            (&[None, ten], false),
            (&[ten, None], false),
            (&[None, ten, None], false),
            (&[ten, None, Some(at(dec!(10.00), 5))], false),
            (&[ten, twelve], true),
            (&[ten, None, twelve], true),
            (&[ten, Some(at(dec!(10), 6))], true),
        ];
        for (prices, protected) in cases {
            let mut c = Catalog::default();
            let r = Resource { price: prices[0], ..res(1, K::Matrix, "M") };
            let id = c.create_resource(r, NOW, R).unwrap();
            for p in &prices[1..] {
                c.update_resource(Resource { price: *p, ..get(&c, id) }, CAPTURE).unwrap();
            }
            let expected: &[RelatedInfo] = if protected { &[RelatedInfo::PriceHistory] } else { &[] };
            assert_eq!(c.related_info(id), expected, "{prices:?}");
            assert_eq!(c.remove_resource(id).is_err(), protected, "{prices:?}");
        }
    }

    #[test]
    fn undoing_a_price_removal_or_the_removal_of_the_resource_keeps_the_history() {
        let mut c = Catalog::default();
        let id = c.create_resource(full(1, K::Matrix, "M"), NOW, R).unwrap();
        let priced = c.state_of(id);
        c.update_resource(Resource { price: None, ..get(&c, id) }, CAPTURE).unwrap();
        let unpriced = c.state_of(id);
        // Sin guardar no queda rastro.
        assert_eq!(back(&mut c, &priced), Returned::Same);
        assert_eq!(back(&mut c, &unpriced), Returned::Same);
        assert_eq!(c.state_of(id), unpriced);
        c.mark_saved();
        // Guardado: cada regreso agrega su registro, también el que deja sin precio.
        assert_eq!(back(&mut c, &priced), Returned::Recorded);
        c.mark_saved();
        assert_eq!(back(&mut c, &unpriced), Returned::Recorded);
        let origins = |c: &Catalog| -> Vec<_> {
            c.prices.of(id).unwrap().records().iter().map(|r| (r.origin, r.captured().is_some())).collect()
        };
        use PriceChange as P;
        let expected = [(P::Created, true), (P::Removed, false), (P::Undo, true), (P::Undo, false)];
        assert_eq!(origins(&c), expected);
        // Eliminarlo, guardar y deshacer: vuelve con todo su historial.
        c.mark_saved();
        let s = c.state_of(id);
        c.remove_resource(id).unwrap();
        c.mark_saved();
        assert_eq!(back(&mut c, &s), Returned::Recorded);
        assert_eq!(origins(&c), expected);
        let now = c.state_of(id);
        assert!(now.records[0].id > s.records[3].id && now.records.iter().all(|r| r.note == "restaurado"));
        assert_eq!(now.resource, s.resource);
        assert_eq!(c.reconcile_prices(NOW, R), (vec![], vec![]));
    }

    #[test]
    fn a_price_lost_without_a_record_is_registered_when_opening() {
        // Hasta 5080561, pasar a porcentual dejaba el historial con el último precio.
        let mut c = Catalog::default();
        let id = c.create_resource(full(1, K::Tool, "H"), NOW, R).unwrap();
        let mut r = get(&c, id);
        r.set_unit("%mo");
        r.price = None;
        c.resources.replace(r).unwrap();
        assert_eq!(c.reconcile_prices(NOW, R), (vec!["H".into()], vec![]));
        let last = c.prices.of(id).unwrap().last().unwrap();
        assert_eq!((last.origin, last.captured()), (PriceChange::Correction, None));
        assert_eq!(last.previous, Some(price(dec!(10))));
        assert_eq!(c.reconcile_prices(NOW, R), (vec![], vec![]), "una sola vez");
        // Donde el costo es obligatorio, su falta se avisa y no se da por buena.
        let mut c = Catalog::default();
        let id = c.create_resource(full(1, K::Material, "M"), NOW, R).unwrap();
        c.resources.replace(Resource { price: None, ..get(&c, id) }).unwrap();
        assert_eq!(c.reconcile_prices(NOW, R), (vec![], vec!["M".into()]));
    }

    #[test]
    fn each_wrong_datum_is_reported_in_its_field() {
        let c = Catalog::default();
        let long = "x".repeat(121);
        let ok = full(1, K::Material, "A");
        let cases: Vec<(Resource, Vec<FormField>)> = vec![
            (Resource { code: "  ".into(), ..ok.clone() }, vec![F::Code]),
            (Resource { code: "x".repeat(31), ..ok.clone() }, vec![F::Code]),
            (Resource { description: " ".into(), unit: String::new(), ..ok.clone() }, vec![F::Description, F::Unit]),
            (Resource { unit: "metro cuadrado".into(), ..ok.clone() }, vec![F::Unit]),
            (Resource { unit: "m\n2".into(), ..ok.clone() }, vec![F::Unit]),
            (Resource { description: "Cable\u{7}THW".into(), ..ok.clone() }, vec![F::Description]),
            (Resource { description: "Cable\tTHW".into(), ..ok.clone() }, vec![F::Description]),
            (Resource { indices: [None, Some(dec!(-1)), None, None, None, None], ..ok.clone() }, vec![F::Index(2)]),
            (Resource { weight_kg: Some(dec!(-1)), ..ok.clone() }, vec![F::Weight]),
            (
                Resource {
                    data: KindData::Material(MaterialData { brand: long.clone(), ..Default::default() }),
                    ..ok.clone()
                },
                vec![F::Brand],
            ),
            (Resource { subkind: None, ..full(1, K::Equipment, "A") }, vec![F::Subkind]),
            (Resource { is_compound: true, ..full(1, K::Tool, "A") }, vec![F::Compound]),
            (Resource { is_compound: false, ..full(1, K::Matrix, "A") }, vec![F::Compound]),
            (Resource { family: Some(9), ..ok.clone() }, vec![F::Family]),
            (Resource { supplier: Some(9), ..ok.clone() }, vec![F::Supplier]),
            (Resource { supplier: Some(9), ..full(1, K::Labor, "A") }, vec![F::Supplier, F::Supplier]),
            (
                Resource {
                    price: Some(CapturedPrice { foreign: Some(Money(dec!(1))), ..price(dec!(1)) }),
                    ..ok.clone()
                },
                vec![F::Foreign],
            ),
            (Resource { price: Some(price(dec!(-1))), ..ok.clone() }, vec![F::National]),
        ];
        for (r, expected) in cases {
            let p = c.resource_problems(&r);
            assert_eq!(fields(&p), expected, "{p:?}");
            assert!(p.iter().all(|p| !p.reason.is_empty()));
            assert!(Catalog::default().create_resource(r, NOW, R).is_err());
        }
        let e = EquipmentData { serial: long, hours_used: Some(dec!(-1)), ..Default::default() };
        let r = Resource { data: KindData::Equipment(Box::new(e)), ..full(1, K::Equipment, "A") };
        assert_eq!(fields(&c.resource_problems(&r)), [F::Serial, F::HoursUsed]);
    }

    #[test]
    fn what_came_wrong_from_an_old_project_does_not_block_other_changes() {
        // Sin costo, sin unidad y con clave vacía, como podía quedar en M1.0.
        let old = with_id(1, Resource { unit: String::new(), code: String::new(), ..res(1, K::Material, "") });
        let mut c = stored(vec![old], &[]);
        let id = ResourceId(1);
        assert!(c.resource_problems(&get(&c, id)).is_empty(), "nada tocado, nada que reclamar");
        c.update_resource(Resource { description: "Corregida".into(), ..get(&c, id) }, CAPTURE).unwrap();
        // Lo que se toca sí cumple la regla vigente.
        let e = c.update_resource(Resource { code: "x".repeat(31), ..get(&c, id) }, CAPTURE);
        assert!(e.is_err());
        let e = c.update_resource(Resource { unit: "metro cuadrado".into(), ..get(&c, id) }, CAPTURE);
        assert!(e.is_err());
        c.update_resource(Resource { price: Some(price(dec!(5))), unit: "m".into(), ..get(&c, id) }, CAPTURE).unwrap();
        // Y una vez corregido, no vuelve a estar mal.
        assert!(c.update_resource(Resource { price: None, ..get(&c, id) }, CAPTURE).is_err());
        assert!(c.update_resource(Resource { unit: String::new(), ..get(&c, id) }, CAPTURE).is_err());
    }

    #[test]
    fn an_edit_changes_everything_or_nothing_and_records_the_price_with_the_new_formulas() {
        let mut c = Catalog::default();
        let id = c.create_resource(full(1, K::Material, "A"), NOW, R).unwrap();
        assert!(!c.update_resource(get(&c, id), CAPTURE).unwrap(), "sin cambios");
        let new = Resource { formula_national: "costo * 2".into(), price: Some(price(dec!(12))), ..get(&c, id) };
        assert!(c.update_resource(new, CAPTURE).unwrap());
        let last = c.prices.of(id).unwrap().last().unwrap().clone();
        assert_eq!((last.origin, last.previous), (PriceChange::Captured, Some(price(dec!(10)))));
        assert_eq!(last.snapshot.formula_national, "costo * 2", "la fotografía es de las fórmulas que quedan");
        // Lo que identifica al recurso no se cambia por la ficha.
        let r = Resource { uid: uid(77), created: None, description: "Otra".into(), ..get(&c, id) };
        c.update_resource(r, CAPTURE).unwrap();
        assert_eq!((get(&c, id).uid, get(&c, id).created.is_some()), (uid(1), true));
        let before = c.clone();
        let base = get(&c, id);
        for bad in [
            Resource { kind: K::Labor, ..base.clone() },
            Resource { price: None, ..base.clone() },
            Resource { status: ResourceStatus::Merged, merged_into: Some(ResourceId(1)), ..base.clone() },
            Resource { price: Some(price(dec!(20))), code: String::new(), ..base.clone() },
        ] {
            assert!(c.update_resource(bad, CAPTURE).is_err());
            assert_eq!(c, before);
        }
        // Pasa a porcentual: se queda sin costo y conserva su historial.
        let mut p = Resource { price: None, ..base };
        p.set_unit("%mo");
        c.update_resource(p, CAPTURE).unwrap();
        let last = c.prices.of(id).unwrap().last().unwrap().clone();
        assert_eq!((get(&c, id).price, c.prices.of(id).unwrap().records().len()), (None, 3));
        assert_eq!((last.origin, last.captured(), last.previous), (PriceChange::Removed, None, Some(price(dec!(12)))));
        assert_eq!(c.reconcile_prices(NOW, R), (vec![], vec![]));
    }

    #[test]
    fn conversion_drops_only_what_the_target_cannot_have() {
        let mut c = Catalog::default();
        let s = c.suppliers.add(Supplier::new("Uno")).unwrap();
        let data = KindData::Material(MaterialData { brand: "M".into(), ..Default::default() });
        let r = Resource {
            subkind: Some(ResourceSubkind::MaterialConsumable),
            supplier: Some(s),
            data,
            specs: "NOM".into(),
            ..full(1, K::Material, "001")
        };
        let id = c.create_resource(r, NOW, R).unwrap();
        assert_eq!(
            c.conversion_losses(&get(&c, id), K::Tool),
            ["subtipo «De consumo»", "datos propios de materiales", "proveedor por omisión"]
        );
        assert!(c.convert_resource(id, K::Equipment, None, CAPTURE).is_err(), "equipo necesita subtipo");
        assert!(c.convert_resource(id, K::Material, None, CAPTURE).is_err());
        c.convert_resource(id, K::Tool, None, CAPTURE).unwrap();
        let t = get(&c, id);
        assert_eq!((t.kind, t.subkind, t.supplier, &t.data), (K::Tool, None, None, &KindData::None));
        assert_eq!((t.specs.as_str(), t.price, t.uid), ("NOM", Some(price(dec!(10))), uid(1)));
        assert_eq!(c.prices.of(id).unwrap().records().len(), 1, "convertir no es un cambio de precio");
        c.convert_resource(id, K::Subcontract, Some(ResourceSubkind::WorkPiecework), CAPTURE).unwrap();
        let w = Resource { data: KindData::Work(WorkData { scope: "x".into() }), ..get(&c, id) };
        c.update_resource(w, CAPTURE).unwrap();
        // Con información relacionada ya no se convierte.
        c.set_price(id, price(dec!(11)), CAPTURE).unwrap();
        let e = c.convert_resource(id, K::Freight, None, CAPTURE).unwrap_err().to_string();
        assert!(e.contains("historial con más de un precio"), "{e}");
    }

    /// Regresa y comprueba que rehacer (regresar a lo que había) también funciona.
    fn back(c: &mut Catalog, s: &ResourceState) -> Returned {
        let r = c.return_to(s.clone(), NOW, R).unwrap();
        c.check().unwrap();
        r
    }

    #[test]
    fn undo_before_saving_leaves_no_trace() {
        let mut c = Catalog::default();
        let id = ResourceId(1);
        let s0 = c.state_of(id);
        c.create_resource(full(1, K::Material, "A"), NOW, R).unwrap();
        let s1 = c.state_of(id);
        let new = Resource { price: Some(price(dec!(12))), code: "B".into(), ..get(&c, id) };
        c.update_resource(new, CAPTURE).unwrap();
        let s2 = c.state_of(id);
        for s in [&s1, &s0, &s1, &s2, &s1] {
            assert_eq!(back(&mut c, s), Returned::Same);
            assert_eq!(&c.state_of(id), s, "mismo recurso y mismos registros");
        }
        // Eliminar y deshacer.
        c.remove_resource(id).unwrap();
        assert_eq!(back(&mut c, &s1), Returned::Same);
        assert_eq!(c.state_of(id), s1);
    }

    #[test]
    fn undo_after_saving_adds_to_the_history_and_never_erases_it() {
        let mut c = Catalog::default();
        let id = ResourceId(1);
        let s0 = c.state_of(id);
        c.create_resource(full(1, K::Material, "A"), NOW, R).unwrap();
        let s1 = c.state_of(id);
        c.update_resource(Resource { price: Some(price(dec!(12))), ..get(&c, id) }, CAPTURE).unwrap();
        let s2 = c.state_of(id);
        c.mark_saved();
        assert_eq!(back(&mut c, &s1), Returned::Recorded);
        let h = c.prices.of(id).unwrap().records();
        assert_eq!((h.len(), h[2].origin, h[2].captured()), (3, PriceChange::Undo, Some(price(dec!(10)))));
        assert_eq!(h[2].previous, Some(price(dec!(12))));
        // Rehacer quita el registro que no llegó al archivo.
        assert_eq!(back(&mut c, &s2), Returned::Same);
        assert_eq!(c.state_of(id), s2);
        // Deshacer el alta: ya tiene historial guardado, queda inactivo.
        back(&mut c, &s1);
        c.mark_saved();
        assert!(matches!(back(&mut c, &s0), Returned::Deactivated(why) if why.contains("historial")));
        assert_eq!(get(&c, id).status, ResourceStatus::Inactive);
        assert_eq!(c.reconcile_prices(NOW, R), (vec![], vec![]));
    }

    #[test]
    fn undoing_a_saved_removal_restores_the_resource_with_its_history() {
        let mut c = Catalog::default();
        let id = c.create_resource(full(1, K::Material, "A"), NOW, R).unwrap();
        let s1 = c.state_of(id);
        c.mark_saved();
        c.remove_resource(id).unwrap();
        c.mark_saved();
        assert_eq!(back(&mut c, &s1), Returned::Recorded);
        let h = c.prices.of(id).unwrap().records().to_vec();
        assert_eq!((h.len(), h[0].origin, h[0].note.as_str()), (1, PriceChange::Created, "restaurado"));
        assert!(h[0].id > s1.records[0].id, "un registro que estuvo en el archivo no se reutiliza");
        assert_eq!(get(&c, id).uid, uid(1));
        assert_eq!((h[0].recorded_at, h[0].captured()), (s1.records[0].recorded_at, s1.records[0].captured()));
    }

    #[test]
    fn an_inherited_repetition_returns_only_while_the_file_still_has_it() {
        let open =
            || stored(vec![with_id(1, full(1, K::Material, "001")), with_id(2, full(2, K::Material, "001"))], &[2]);
        let (one, two) = (ResourceId(1), ResourceId(2));
        // Sin guardar: renombrar el ancla o el marcado, convertir y borrar regresan.
        for id in [one, two] {
            for change in 0..3 {
                let mut c = open();
                let before = c.clone();
                let s = c.state_of(id);
                match change {
                    0 => drop(c.update_resource(Resource { code: "X".into(), ..get(&c, id) }, CAPTURE).unwrap()),
                    1 => c.convert_resource(id, K::Tool, None, CAPTURE).unwrap(),
                    _ => drop(c.remove_resource(id).unwrap()),
                }
                assert!(c.resources.legacy_duplicates().is_empty(), "el que queda deja de estar repetido");
                let redo = c.state_of(id);
                back(&mut c, &s);
                assert_eq!(c.resources, before.resources, "recurso {id}, cambio {change}");
                back(&mut c, &redo);
                assert!(c.resources.legacy_duplicates().is_empty());
            }
        }
        // Guardado: la marca ya no está en el archivo y no se puede volver a poner.
        for id in [one, two] {
            let mut c = open();
            let s = c.state_of(id);
            c.update_resource(Resource { code: "X".into(), ..get(&c, id) }, CAPTURE).unwrap();
            c.mark_saved();
            let before = c.clone();
            match c.return_to(s.clone(), NOW, R) {
                Err(DomainError::CodeTaken { suggestion, id: x, .. }) => {
                    assert_eq!((suggestion.as_str(), x), ("001-2", id));
                }
                other => panic!("{other:?}"),
            }
            assert_eq!(c, before, "si no se puede, nada cambia");
            // Con otra clave sí regresa.
            let r = Resource { code: "001-2".into(), ..s.resource.clone().unwrap() };
            back(&mut c, &ResourceState { resource: Some(r), ..s });
            assert_eq!(get(&c, id).code, "001-2");
        }
    }

    #[test]
    fn a_failed_change_with_currencies_moves_nothing() {
        let mut c = Catalog::default();
        c.currencies.foreign = Some(Currency::new("USD", dec!(0.000000000001)));
        let id = c.create_resource(full(1, K::Material, "A"), NOW, R).unwrap();
        let before = c.clone();
        let p = CapturedPrice { foreign: Some(Money(dec!(999999999999))), ..price(dec!(1)) };
        assert!(c.update_resource(Resource { price: Some(p), ..get(&c, id) }, CAPTURE).is_err(), "fuera de rango");
        assert_eq!(c, before);
    }
}
