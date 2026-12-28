//! Catálogo de recursos (insumos): ficha y unicidad de la clave.
//!
//! La clave es única **dentro de cada naturaleza**, comparada con [`norm_v1`]
//! (RN‑03). Las repeticiones que ya traía una obra de esquema 1 a 4 se
//! conservan marcadas como heredadas; no se pueden crear nuevas (RN‑04, RN‑05).
//! SQLite aplica las mismas reglas con triggers (`neodapus-store`).
//!
//! La composición de matrices, el salario real y el costo horario llegan en
//! etapas posteriores.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::budget::{MAX_ID, check_id};
use crate::check::{check_code, check_number, check_text};
use crate::currency::{CostPart, MAX_FORMULA_CHARS};
use crate::error::DomainError;
use crate::merge::MergeStanding;
use crate::money::Money;
use crate::norm::norm_v1;
use crate::price::CapturedPrice;

/// Identificador estable de un recurso dentro de una obra.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ResourceId(pub u64);

impl std::fmt::Display for ResourceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "R{}", self.0)
    }
}

/// Clasificación de recursos por su naturaleza (vocabulario del oficio).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ResourceKind {
    Material,
    Labor,
    Tool,
    Equipment,
    Auxiliary,
    Matrix,
    Freight,
    /// Trabajos (subcontratos, acarreos y destajos). La variante conserva su
    /// nombre de M1.0; la clave guardada es `trabajo` (DP‑3).
    Subcontract,
}

impl ResourceKind {
    pub const ALL: [ResourceKind; 8] = [
        Self::Material,
        Self::Labor,
        Self::Tool,
        Self::Equipment,
        Self::Auxiliary,
        Self::Matrix,
        Self::Freight,
        Self::Subcontract,
    ];

    /// Nombre del catálogo en plural, como se muestra al usuario.
    pub fn catalog_label(self) -> &'static str {
        match self {
            Self::Material => "Materiales",
            Self::Labor => "Mano de obra",
            Self::Tool => "Herramienta",
            Self::Equipment => "Equipo",
            Self::Auxiliary => "Auxiliares",
            Self::Matrix => "Matrices",
            Self::Freight => "Fletes",
            Self::Subcontract => "Trabajos",
        }
    }

    /// Nombre de un recurso de esa naturaleza, en singular.
    pub fn label(self) -> &'static str {
        match self {
            Self::Material => "Material",
            Self::Labor => "Mano de obra",
            Self::Tool => "Herramienta",
            Self::Equipment => "Equipo",
            Self::Auxiliary => "Auxiliar",
            Self::Matrix => "Matriz",
            Self::Freight => "Flete",
            Self::Subcontract => "Trabajo",
        }
    }

    /// Prefijo corto que se usa en claves y columnas.
    pub fn short(self) -> &'static str {
        match self {
            Self::Material => "MAT",
            Self::Labor => "MO",
            Self::Tool => "HER",
            Self::Equipment => "EQ",
            Self::Auxiliary => "AUX",
            Self::Matrix => "MTZ",
            Self::Freight => "FLE",
            Self::Subcontract => "TRA",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Material => "material",
            Self::Labor => "mano_obra",
            Self::Tool => "herramienta",
            Self::Equipment => "equipo",
            Self::Auxiliary => "auxiliar",
            Self::Matrix => "matriz",
            Self::Freight => "flete",
            Self::Subcontract => "trabajo",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }
}

/// Subtipo de un recurso; cada uno pertenece a una sola naturaleza.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ResourceSubkind {
    MaterialConsumable,
    MaterialPermanent,
    ToolStandard,
    ToolHand,
    ToolSafety,
    EquipmentHourly,
    EquipmentRental,
    WorkSubcontract,
    WorkHaulage,
    WorkPiecework,
}

impl ResourceSubkind {
    pub const ALL: [ResourceSubkind; 10] = [
        Self::MaterialConsumable,
        Self::MaterialPermanent,
        Self::ToolStandard,
        Self::ToolHand,
        Self::ToolSafety,
        Self::EquipmentHourly,
        Self::EquipmentRental,
        Self::WorkSubcontract,
        Self::WorkHaulage,
        Self::WorkPiecework,
    ];
    pub fn kind(self) -> ResourceKind {
        match self {
            Self::MaterialConsumable | Self::MaterialPermanent => ResourceKind::Material,
            Self::ToolStandard | Self::ToolHand | Self::ToolSafety => ResourceKind::Tool,
            Self::EquipmentHourly | Self::EquipmentRental => ResourceKind::Equipment,
            Self::WorkSubcontract | Self::WorkHaulage | Self::WorkPiecework => ResourceKind::Subcontract,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::MaterialConsumable => "De consumo",
            Self::MaterialPermanent => "De instalación permanente",
            Self::ToolStandard => "Estándar",
            Self::ToolHand => "Herramienta de mano",
            Self::ToolSafety => "Equipo de seguridad",
            Self::EquipmentHourly => "Costo horario",
            Self::EquipmentRental => "Renta",
            Self::WorkSubcontract => "Subcontrato",
            Self::WorkHaulage => "Acarreo",
            Self::WorkPiecework => "Destajo",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::MaterialConsumable => "consumo",
            Self::MaterialPermanent => "permanente",
            Self::ToolStandard => "estandar",
            Self::ToolHand => "herramienta_mano",
            Self::ToolSafety => "equipo_seguridad",
            Self::EquipmentHourly => "costo_horario",
            Self::EquipmentRental => "renta",
            Self::WorkSubcontract => "subcontrato",
            Self::WorkHaulage => "acarreo",
            Self::WorkPiecework => "destajo",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }
}

/// Base de un recurso porcentual (RN‑11). Su cálculo es de M1.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PercentBase {
    Labor,
    Materials,
    Equipment,
    Tools,
}

impl PercentBase {
    pub const ALL: [PercentBase; 4] = [Self::Labor, Self::Materials, Self::Equipment, Self::Tools];
    pub fn key(self) -> &'static str {
        match self {
            Self::Labor => "mo",
            Self::Materials => "m",
            Self::Equipment => "e",
            Self::Tools => "he",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Labor => "mano de obra",
            Self::Materials => "materiales",
            Self::Equipment => "equipo",
            Self::Tools => "herramienta",
        }
    }
    /// La unidad porcentual como se guarda y se muestra [manual, pág. 95].
    pub fn unit(self) -> &'static str {
        match self {
            Self::Labor => "(%)mo",
            Self::Materials => "(%)m",
            Self::Equipment => "(%)e",
            Self::Tools => "(%)he",
        }
    }
    /// `true` si la unidad lleva un signo de porcentaje, sea o no una de las cuatro.
    pub fn has_sign(text: &str) -> bool {
        text.contains(['%', '％', '﹪', '٪'])
    }
    /// Base de una unidad escrita a mano: `(%)mo`, `%mo` o `% MO`.
    pub fn from_unit(text: &str) -> Option<Self> {
        let t: String = text.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).collect();
        let key = t.strip_prefix("(%)").or_else(|| t.strip_prefix('%'))?;
        Self::from_key(key)
    }
}

/// Estado de un recurso (§4.5 del diseño).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceStatus {
    #[default]
    Active,
    Inactive,
    /// Homologado en otro recurso (`merged_into`).
    Merged,
}

impl ResourceStatus {
    pub const ALL: [ResourceStatus; 3] = [Self::Active, Self::Inactive, Self::Merged];
    pub fn key(self) -> &'static str {
        match self {
            Self::Active => "activo",
            Self::Inactive => "inactivo",
            Self::Merged => "homologado",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Activo",
            Self::Inactive => "Inactivo",
            Self::Merged => "Homologado",
        }
    }
}

/// De dónde sale el costo de un recurso (RN‑10).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CostOrigin {
    #[default]
    Captured,
    /// Suma de sus componentes (M1.3).
    Composition,
}

impl CostOrigin {
    pub fn key(self) -> &'static str {
        match self {
            Self::Captured => "capturado",
            Self::Composition => "composicion",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        [Self::Captured, Self::Composition].into_iter().find(|r| r.key() == k)
    }
}

/// Procedencia de un material o equipo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Provenance {
    National,
    Foreign,
}

impl Provenance {
    pub const ALL: [Provenance; 2] = [Self::National, Self::Foreign];
    pub fn label(self) -> &'static str {
        match self {
            Self::National => "Nacional",
            Self::Foreign => "Extranjero",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::National => "nacional",
            Self::Foreign => "extranjero",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        [Self::National, Self::Foreign].into_iter().find(|r| r.key() == k)
    }
}

/// Propiedad de un equipo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ownership {
    Owned,
    Rented,
    RentToOwn,
}

impl Ownership {
    pub const ALL: [Ownership; 3] = [Self::Owned, Self::Rented, Self::RentToOwn];
    pub fn label(self) -> &'static str {
        match self {
            Self::Owned => "Propio",
            Self::Rented => "Rentado",
            Self::RentToOwn => "Rentado a compra",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Owned => "propio",
            Self::Rented => "rentado",
            Self::RentToOwn => "rentado_compra",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        [Self::Owned, Self::Rented, Self::RentToOwn].into_iter().find(|r| r.key() == k)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialData {
    pub brand: String,
    pub country: String,
    pub origin: Option<Provenance>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaborData {
    pub imss_class: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentData {
    pub ownership: Option<Ownership>,
    pub origin: Option<Provenance>,
    /// Proveedor del equipo [manual, pág. 78], en texto libre.
    pub owner: String,
    pub brand: String,
    pub model: String,
    pub plates: String,
    pub serial: String,
    pub country: String,
    pub capacity: String,
    pub useful_life_hours: Option<Decimal>,
    pub hours_used: Option<Decimal>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkData {
    pub scope: String,
}

/// Datos particulares de la naturaleza. `None` = sin capturar (y siempre en
/// herramienta, auxiliar, matriz y flete, que no tienen tabla en M1.2).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum KindData {
    #[default]
    None,
    Material(MaterialData),
    Labor(LaborData),
    Equipment(Box<EquipmentData>),
    Work(WorkData),
}

impl KindData {
    pub fn kind(&self) -> Option<ResourceKind> {
        match self {
            Self::None => None,
            Self::Material(_) => Some(ResourceKind::Material),
            Self::Labor(_) => Some(ResourceKind::Labor),
            Self::Equipment(_) => Some(ResourceKind::Equipment),
            Self::Work(_) => Some(ResourceKind::Subcontract),
        }
    }
}

/// Valor de un campo personalizado del catálogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceValue {
    Text(String),
    Number(Decimal),
    Date(NaiveDate),
    Flag(bool),
}

/// Liga con la biblioteca de la que se copió el recurso (solo en la obra).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceOrigin {
    pub library_file_uid: String,
    pub origin_uid: String,
    pub library_name: String,
    pub copied_at: DateTime<Utc>,
    pub copied_national: Option<Money>,
    pub copied_foreign: Option<Money>,
    pub copied_price_date: Option<NaiveDate>,
}

/// El número de un uid ya revisado con [`is_uuid_v4`].
fn uid_number(uid: &str) -> u128 {
    uid.chars().filter_map(|c| c.to_digit(16)).fold(0, |n, d| n << 4 | u128::from(d))
}

/// `true` si es un UUID v4 en minúsculas con guiones, como lo guarda el programa.
pub fn is_uuid_v4(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => *c == b'-',
            14 => *c == b'4',
            19 => matches!(c, b'8' | b'9' | b'a' | b'b'),
            _ => matches!(c, b'0'..=b'9' | b'a'..=b'f'),
        })
}

/// Ficha de un recurso del catálogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    /// Identificador local del archivo; nunca se reutiliza.
    pub id: ResourceId,
    /// UUID v4 persistente; no cambia (RN‑01). Lo genera la capa de servicios.
    pub uid: String,
    pub kind: ResourceKind,
    pub code: String,
    /// Clave alterna, opcional y no única (RN‑06).
    pub user_code: String,
    pub description: String,
    pub unit: String,
    pub subkind: Option<ResourceSubkind>,
    pub is_compound: bool,
    pub percent_base: Option<PercentBase>,
    pub family: Option<u64>,
    /// Proveedor por omisión.
    pub supplier: Option<u64>,
    /// Fecha del recurso: de creación o actualización [manual, pág. 71]. La escribe el
    /// usuario y no es la de su precio, que va con él (`price`).
    pub date: Option<NaiveDate>,
    /// Precio vigente capturado (sin IVA). Para mano de obra es el salario base
    /// de la categoría; el salario real llega en M1.4. Se cambia con
    /// [`crate::catalog::Catalog::set_price`], que deja historial.
    pub price: Option<CapturedPrice>,
    pub cost_origin: CostOrigin,
    /// Fórmulas particulares; vacías = se usa la general de su naturaleza.
    pub formula_national: String,
    pub formula_foreign: String,
    /// Índices 1 a 6 [manual, págs. 72 y 238].
    pub indices: [Option<Decimal>; 6],
    pub weight_kg: Option<Decimal>,
    pub inegi_index: String,
    pub specs: String,
    pub status: ResourceStatus,
    pub merged_into: Option<ResourceId>,
    /// Alta y última modificación; `None` en recursos de obras anteriores.
    pub created: Option<DateTime<Utc>>,
    pub updated: Option<DateTime<Utc>>,
    pub data: KindData,
    /// Valores de los campos personalizados del catálogo, por campo.
    pub values: BTreeMap<u64, ResourceValue>,
    pub origin: Option<ResourceOrigin>,
}

impl Resource {
    /// Ficha nueva con lo indispensable; lo demás queda sin capturar.
    pub fn new(
        uid: impl Into<String>,
        kind: ResourceKind,
        code: impl Into<String>,
        description: impl Into<String>,
        unit: impl Into<String>,
    ) -> Self {
        Self {
            id: ResourceId(0),
            uid: uid.into(),
            kind,
            code: code.into(),
            user_code: String::new(),
            description: description.into(),
            unit: unit.into(),
            subkind: match kind {
                ResourceKind::Equipment => Some(ResourceSubkind::EquipmentHourly),
                ResourceKind::Subcontract => Some(ResourceSubkind::WorkSubcontract),
                _ => None,
            },
            is_compound: kind == ResourceKind::Matrix,
            percent_base: None,
            family: None,
            supplier: None,
            date: None,
            price: None,
            cost_origin: CostOrigin::Captured,
            formula_national: String::new(),
            formula_foreign: String::new(),
            indices: [None; 6],
            weight_kg: None,
            inegi_index: String::new(),
            specs: String::new(),
            status: ResourceStatus::Active,
            merged_into: None,
            created: None,
            updated: None,
            data: KindData::None,
            values: BTreeMap::new(),
            origin: None,
        }
    }

    /// Clave normalizada (RN‑03).
    pub fn code_norm(&self) -> String {
        norm_v1(&self.code)
    }

    /// Costo en moneda nacional, o cero si no se ha capturado.
    pub fn national_cost(&self) -> Money {
        self.price.and_then(|p| p.national).unwrap_or(Money::ZERO)
    }

    pub fn cost_date(&self) -> Option<NaiveDate> {
        self.price.map(|p| p.date)
    }

    /// Fórmula particular de una parte, si tiene.
    pub fn own_formula(&self, part: CostPart) -> Option<&str> {
        let f = match part {
            CostPart::National => &self.formula_national,
            CostPart::Foreign => &self.formula_foreign,
        };
        (!f.is_empty()).then_some(f.as_str())
    }

    /// Reglas que cumple cualquier recurso guardado, también uno de una obra
    /// anterior: identidad, números y coherencia entre sus datos.
    pub fn check_stored(&self) -> Result<(), DomainError> {
        let label = if self.code.is_empty() { format!("#{}", self.id.0) } else { format!("«{}»", self.code) };
        let fail = |reason: String| Err(DomainError::InvalidResource { label: label.clone(), reason });
        if !is_uuid_v4(&self.uid) {
            return fail(format!("su uid no es válido («{}»)", self.uid));
        }
        let in_resource = |r: Result<(), DomainError>| match r {
            Err(DomainError::InvalidValue { field, reason }) => {
                Err(DomainError::InvalidValue { field, reason: format!("{reason} en el recurso {label}") })
            }
            other => other,
        };
        if let Some(p) = &self.price {
            in_resource(p.check())?;
        }
        for v in self.indices.iter().flatten() {
            in_resource(check_number("índice", *v))?;
        }
        if let Some(w) = self.weight_kg {
            in_resource(check_number("peso", w))?;
        }
        if let KindData::Equipment(e) = &self.data {
            for v in [e.useful_life_hours, e.hours_used].into_iter().flatten() {
                in_resource(check_number("horas del equipo", v))?;
            }
        }
        for v in self.values.values() {
            if let ResourceValue::Number(n) = v
                && (n.abs() >= crate::money::MAX_ABS_VALUE || !crate::money::fits_decimals(*n))
            {
                return fail(format!("un campo personalizado está fuera de rango ({n})"));
            }
        }
        if self.subkind.is_some_and(|s| s.kind() != self.kind) {
            return fail("su subtipo es de otra naturaleza".into());
        }
        if self.data.kind().is_some_and(|k| k != self.kind) {
            return fail("sus datos particulares son de otra naturaleza".into());
        }
        if (self.status == ResourceStatus::Merged) != self.merged_into.is_some() {
            return fail("su estado y el recurso que lo sustituye no corresponden".into());
        }
        if self.merged_into == Some(self.id) {
            return fail("está homologado en sí mismo".into());
        }
        if let Some(o) = &self.origin
            && !(is_uuid_v4(&o.library_file_uid) && is_uuid_v4(&o.origin_uid))
        {
            return fail("su liga con la biblioteca no es válida".into());
        }
        Ok(())
    }

    /// Reglas de la ficha para un alta o una edición (RN‑02, RN‑08 y RN‑11),
    /// además de las de [`Self::check_stored`]. Un recurso de una obra anterior
    /// puede no cumplirlas: abre igual y se corrige al editarlo.
    pub fn check(&self) -> Result<(), DomainError> {
        self.check_stored()?;
        self.check_form()
    }

    /// Solo las reglas de la ficha (sin las de identidad y números).
    pub fn check_form(&self) -> Result<(), DomainError> {
        check_code(&self.code)?;
        check_text("clave de usuario", &self.user_code, 0, 30)?;
        check_text("descripción", &self.description, 1, 2000)?;
        check_text("unidad", &self.unit, 1, 12)?;
        check_text("fórmula nacional", &self.formula_national, 0, MAX_FORMULA_CHARS)?;
        check_text("fórmula extranjera", &self.formula_foreign, 0, MAX_FORMULA_CHARS)?;
        let invalid = |field, reason: &str| Err(DomainError::InvalidValue { field, reason: reason.into() });
        match self.kind {
            ResourceKind::Equipment | ResourceKind::Subcontract if self.subkind.is_none() => {
                return invalid("subtipo", "es obligatorio en equipo y en trabajos");
            }
            ResourceKind::Tool if self.is_compound => return invalid("compuesto", "la herramienta nunca es compuesta"),
            ResourceKind::Matrix if !self.is_compound => {
                return invalid("compuesto", "una matriz siempre es compuesta");
            }
            _ => {}
        }
        if self.percent_base.is_some() {
            if self.is_compound {
                return invalid("unidad porcentual", "un recurso compuesto no puede ser porcentual");
            }
            if self.price.is_some() {
                return invalid("unidad porcentual", "un recurso porcentual no tiene costo propio");
            }
        }
        Ok(())
    }
}

/// Repeticiones heredadas (RN‑04): por cada `(naturaleza, clave normalizada)`
/// con dos o más recursos, todos menos el de identificador menor. Solo la usa
/// la migración de una obra de esquema 1 a 4.
pub fn legacy_duplicates<'a>(
    items: impl IntoIterator<Item = (ResourceId, ResourceKind, &'a str)>,
) -> BTreeSet<ResourceId> {
    let mut groups: BTreeMap<(ResourceKind, String), BTreeSet<ResourceId>> = BTreeMap::new();
    for (id, kind, code) in items {
        groups.entry((kind, norm_v1(code))).or_default().insert(id);
    }
    groups.into_values().flat_map(|ids| ids.into_iter().skip(1)).collect()
}

/// Forma en que se guarda [`ResourceCatalog`] al serializarlo.
#[derive(Serialize, Deserialize)]
struct CatalogRows {
    items: Vec<Resource>,
    legacy: BTreeSet<ResourceId>,
    next_id: u64,
}

/// Recursos de una obra o biblioteca, en orden de identificador, con el índice
/// por `(naturaleza, clave normalizada)` que hace cumplir la unicidad.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(try_from = "CatalogRows", into = "CatalogRows")]
pub struct ResourceCatalog {
    items: Vec<Resource>,
    next_id: u64,
    /// Repeticiones heredadas. Solo entran al leer un archivo; después solo salen,
    /// salvo al deshacer un cambio que todavía no llega al archivo.
    legacy: BTreeSet<ResourceId>,
    /// Marcas que tiene el archivo desde la última lectura o guardado: las únicas
    /// que se pueden volver a poner (RN‑05). No es contenido de la obra.
    in_file: BTreeSet<ResourceId>,
    keys: BTreeMap<(ResourceKind, String), BTreeSet<ResourceId>>,
    /// Los uid que ya hay, para no recorrer todo el catálogo en cada alta.
    uids: HashSet<u128>,
}

/// Dos catálogos son iguales si tienen lo mismo; lo que se sabe del archivo no cuenta.
impl PartialEq for ResourceCatalog {
    fn eq(&self, o: &Self) -> bool {
        (&self.items, self.next_id, &self.legacy) == (&o.items, o.next_id, &o.legacy)
    }
}

impl Eq for ResourceCatalog {}

impl From<ResourceCatalog> for CatalogRows {
    fn from(c: ResourceCatalog) -> Self {
        Self { items: c.items, legacy: c.legacy, next_id: c.next_id }
    }
}

impl TryFrom<CatalogRows> for ResourceCatalog {
    type Error = DomainError;
    fn try_from(r: CatalogRows) -> Result<Self, DomainError> {
        let mut c = Self::from_stored(r.items, r.legacy)?;
        c.set_next_id(r.next_id)?;
        Ok(c)
    }
}

// Igual que en `Budget`: el contador empieza en 1, nunca en 0.
impl Default for ResourceCatalog {
    fn default() -> Self {
        Self::new()
    }
}

impl ResourceCatalog {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            next_id: 1,
            legacy: BTreeSet::new(),
            in_file: BTreeSet::new(),
            keys: BTreeMap::new(),
            uids: HashSet::new(),
        }
    }

    /// Reconstruye el catálogo desde almacenamiento, con las marcas de
    /// repetición heredada tal como están en el archivo. Rechaza
    /// identificadores o uid inválidos o repetidos, una repetición sin marca y
    /// una marca sin ancla.
    pub fn from_stored(mut items: Vec<Resource>, legacy: BTreeSet<ResourceId>) -> Result<Self, DomainError> {
        items.sort_by_key(|r| r.id);
        let mut keys: BTreeMap<(ResourceKind, String), BTreeSet<ResourceId>> = BTreeMap::new();
        let mut uids = HashSet::with_capacity(items.len());
        for (i, r) in items.iter().enumerate() {
            check_id("recurso", r.id.0)?;
            if i > 0 && items[i - 1].id == r.id {
                return Err(DomainError::DuplicateResource(r.id));
            }
            r.check_stored()?;
            if !uids.insert(uid_number(&r.uid)) {
                return Err(DomainError::InvalidResource {
                    label: format!("«{}»", r.code),
                    reason: "su uid ya lo tiene otro recurso".into(),
                });
            }
            keys.entry((r.kind, r.code_norm())).or_default().insert(r.id);
        }
        for ((kind, _), ids) in &keys {
            let anchors: Vec<_> = ids.iter().filter(|id| !legacy.contains(id)).collect();
            if anchors.len() != 1 {
                let r = items.iter().find(|r| ids.contains(&r.id)).expect("el grupo no está vacío");
                return Err(DomainError::InvalidResource {
                    label: format!("«{}» ({})", r.code, kind.catalog_label()),
                    reason: "tiene marcas de repetición heredada incoherentes".into(),
                });
            }
        }
        if let Some(id) = legacy.iter().find(|id| items.binary_search_by_key(id, |r| &r.id).is_err()) {
            return Err(DomainError::NotFound { what: "recursos", id: id.0 });
        }
        // `check_id` garantiza que el máximo + 1 no se desborda.
        let next_id = items.last().map_or(0, |r| r.id.0) + 1;
        Ok(Self { items, next_id, in_file: legacy.clone(), legacy, keys, uids })
    }

    /// Recurso que ya ocupa esa clave en esa naturaleza. Cuentan todos los
    /// estados (activo, inactivo y homologado).
    pub fn find_code(&self, kind: ResourceKind, code: &str) -> Option<ResourceId> {
        self.keys.get(&(kind, norm_v1(code))).and_then(|ids| ids.iter().find(|id| !self.legacy.contains(id)).copied())
    }

    /// Todos los que tienen esa clave en su naturaleza. Más de uno solo en una obra de
    /// M1.1 que ya traía la repetición.
    pub fn with_code(&self, kind: ResourceKind, code: &str) -> Vec<ResourceId> {
        self.keys.get(&(kind, norm_v1(code))).map(|ids| ids.iter().copied().collect()).unwrap_or_default()
    }

    /// Otro recurso que impide que `r` tenga su clave. Una repetición heredada
    /// que no cambia de clave ni de naturaleza la conserva (RN‑05).
    pub fn occupant(&self, r: &Resource) -> Option<ResourceId> {
        if self.get(r.id).is_some_and(|old| old.kind == r.kind && old.code_norm() == r.code_norm()) {
            return None;
        }
        self.find_code(r.kind, &r.code).filter(|id| *id != r.id)
    }

    fn check_free(&self, r: &Resource) -> Result<(), DomainError> {
        match self.find_code(r.kind, &r.code) {
            Some(id) if id != r.id => Err(DomainError::DuplicateCode {
                catalog: r.kind.catalog_label(),
                code: r.code.clone(),
                existing: self.get(id).map(|x| x.code.clone()).unwrap_or_default(),
            }),
            _ => Ok(()),
        }
    }

    /// Recursos que comparten la clave de `id` en su naturaleza, sin contarlo.
    pub fn same_code(&self, id: ResourceId) -> Vec<ResourceId> {
        let Some(r) = self.get(id) else { return Vec::new() };
        let ids = self.keys.get(&(r.kind, r.code_norm()));
        ids.map(|ids| ids.iter().copied().filter(|x| *x != id).collect()).unwrap_or_default()
    }

    /// Clave libre parecida a `code`: «001-2», «001-3»…
    pub fn free_code(&self, kind: ResourceKind, code: &str) -> String {
        self.free_code_where(kind, code, |_| true)
    }

    /// Como [`Self::free_code`], y que además cumpla `ok`: claves que otra parte de la
    /// misma operación ya va a usar.
    pub fn free_code_where(&self, kind: ResourceKind, code: &str, ok: impl Fn(&str) -> bool) -> String {
        let clean: String = code.trim().chars().filter(|c| check_code(&c.to_string()).is_ok() || *c == ' ').collect();
        let base = if clean.trim().is_empty() { kind.short().to_string() } else { clean };
        (2u64..)
            .map(|n| {
                let end = format!("-{n}");
                let head: String = base.chars().take(30 - end.len()).collect();
                format!("{}{end}", head.trim())
            })
            .find(|c| self.find_code(kind, c).is_none() && ok(c))
            .expect("siempre queda una libre")
    }

    /// El archivo tiene ahora lo mismo que este catálogo.
    pub(crate) fn mark_saved(&mut self) {
        self.in_file = self.legacy.clone();
    }

    /// El archivo tiene ahora lo de `written`.
    pub(crate) fn mark_saved_as(&mut self, written: &Self) {
        self.in_file = written.legacy.clone();
    }

    fn check_uid_free(&self, r: &Resource) -> Result<(), DomainError> {
        if self.uids.contains(&uid_number(&r.uid)) {
            return Err(DomainError::InvalidResource {
                label: format!("«{}»", r.code),
                reason: "su uid ya lo tiene otro recurso".into(),
            });
        }
        Ok(())
    }

    /// Agrega un recurso con identificador nuevo. Siempre entra sin marca, así
    /// que choca con cualquier recurso que tenga su clave.
    pub fn add(&mut self, mut r: Resource) -> Result<ResourceId, DomainError> {
        if self.next_id > MAX_ID {
            return Err(DomainError::IdsExhausted("recursos"));
        }
        r.id = ResourceId(self.next_id);
        r.check()?;
        self.check_uid_free(&r)?;
        self.check_free(&r)?;
        let id = r.id;
        self.next_id += 1;
        self.enter(r);
        Ok(id)
    }

    /// Vuelve a poner un recurso eliminado, con su mismo identificador y `uid`.
    /// Se rechaza si su clave ya está ocupada (RN‑05).
    pub fn restore(&mut self, r: Resource) -> Result<(), DomainError> {
        check_id("recurso", r.id.0)?;
        if r.id.0 >= self.next_id || self.get(r.id).is_some() {
            return Err(DomainError::DuplicateResource(r.id));
        }
        r.check_stored()?;
        self.check_uid_free(&r)?;
        self.check_free(&r)?;
        self.enter(r);
        Ok(())
    }

    /// Sustituye la ficha de un recurso (mismo identificador y `uid`) y
    /// devuelve la anterior. Si cambia de clave o de naturaleza deja de ser
    /// heredado, y si era el ancla de un grupo la ocupa el heredado de
    /// identificador menor (RN‑05). Si falla, nada cambia.
    pub fn replace(&mut self, r: Resource) -> Result<Resource, DomainError> {
        r.check()?;
        self.swap(r)
    }

    /// Como [`Self::replace`], para una ficha que ya pasó por
    /// [`crate::catalog::Catalog::resource_problems`], que sí distingue lo que
    /// venía mal en una obra anterior.
    pub(crate) fn swap(&mut self, r: Resource) -> Result<Resource, DomainError> {
        let i = self.position(r.id).ok_or(DomainError::NotFound { what: "recursos", id: r.id.0 })?;
        r.check_stored()?;
        let old = &self.items[i];
        if old.uid != r.uid {
            return Err(DomainError::InvalidResource {
                label: format!("«{}»", old.code),
                reason: "el uid de un recurso no cambia".into(),
            });
        }
        let same_key = old.kind == r.kind && old.code_norm() == r.code_norm();
        if same_key {
            return Ok(std::mem::replace(&mut self.items[i], r));
        }
        self.check_free(&r)?;
        let old = self.leave(i);
        self.enter(r);
        Ok(old)
    }

    /// Quita un recurso. Qué se puede eliminar lo decide
    /// [`crate::catalog::Catalog::remove_resource`] (RN‑45).
    pub(crate) fn remove(&mut self, id: ResourceId) -> Result<Resource, DomainError> {
        let i = self.position(id).ok_or(DomainError::NotFound { what: "recursos", id: id.0 })?;
        Ok(self.leave(i))
    }

    /// Deja un recurso como estaba (deshacer), con las marcas de repetición que
    /// había entonces: `marks` son las de todo el catálogo en ese momento. Una
    /// marca solo regresa si el archivo todavía la tiene; si ya se guardó sin
    /// ella, la clave está ocupada y se rechaza con una clave libre como propuesta
    /// (RN‑05). Devuelve la ficha que había. Si falla, nada cambia.
    pub(crate) fn put_back(
        &mut self,
        r: Resource,
        marks: &BTreeSet<ResourceId>,
    ) -> Result<Option<Resource>, DomainError> {
        check_id("recurso", r.id.0)?;
        r.check_stored()?;
        let at = self.position(r.id);
        if at.is_none() {
            if r.id.0 >= self.next_id {
                return Err(DomainError::InvalidId { what: "recursos", id: r.id.0 });
            }
            self.check_uid_free(&r)?;
        }
        let key = (r.kind, r.code_norm());
        // Si su clave no cambia, su grupo tampoco: las marcas se quedan.
        if let Some(i) = at.filter(|i| (self.items[*i].kind, self.items[*i].code_norm()) == key) {
            self.uids.remove(&uid_number(&self.items[i].uid));
            self.uids.insert(uid_number(&r.uid));
            return Ok(Some(std::mem::replace(&mut self.items[i], r)));
        }
        let before = self.legacy.clone();
        let old = at.map(|i| self.leave(i));
        let mut group = self.keys.get(&key).cloned().unwrap_or_default();
        // Quien ocupa hoy la clave sin marca: a lo más uno.
        let anchor = group.iter().find(|id| !self.legacy.contains(id)).copied();
        group.insert(r.id);
        let mut marked: BTreeSet<ResourceId> = group.intersection(marks).copied().collect();
        if marked.len() == group.len() {
            // El ancla de entonces ya no está con ellos: sigue la de hoy, y quien
            // está solo con su clave no repite a nadie.
            marked.remove(&anchor.unwrap_or(r.id));
        }
        let known = |id: &ResourceId| self.legacy.contains(id) || self.in_file.contains(id);
        if marked.len() + 1 == group.len() && marked.iter().all(known) {
            for id in &group {
                self.legacy.remove(id);
            }
            self.legacy.extend(marked);
            self.enter(r);
            return Ok(old);
        }
        let other = group.iter().find(|id| **id != r.id && !self.legacy.contains(id)).copied();
        let error = DomainError::CodeTaken {
            id: r.id,
            catalog: r.kind.catalog_label(),
            code: r.code.clone(),
            existing: other
                .and_then(|id| self.get(id))
                .map(|x| x.description.chars().take(60).collect())
                .unwrap_or_default(),
            suggestion: self.free_code(r.kind, &r.code),
        };
        if let Some(old) = old {
            self.enter(old);
        }
        self.legacy = before;
        Err(error)
    }

    fn enter(&mut self, r: Resource) {
        self.uids.insert(uid_number(&r.uid));
        self.keys.entry((r.kind, r.code_norm())).or_default().insert(r.id);
        let at = self.items.partition_point(|x| x.id < r.id);
        self.items.insert(at, r);
    }

    /// Saca un recurso de su grupo y promueve el ancla si hace falta.
    fn leave(&mut self, i: usize) -> Resource {
        let r = self.items.remove(i);
        self.uids.remove(&uid_number(&r.uid));
        let key = (r.kind, r.code_norm());
        let was_anchor = !self.legacy.remove(&r.id);
        if let Some(ids) = self.keys.get_mut(&key) {
            ids.remove(&r.id);
            match ids.first() {
                None => {
                    self.keys.remove(&key);
                }
                // Los que quedan son todos heredados: el de id menor es el ancla.
                Some(first) if was_anchor => {
                    self.legacy.remove(first);
                }
                Some(_) => {}
            }
        }
        r
    }

    fn position(&self, id: ResourceId) -> Option<usize> {
        self.items.binary_search_by_key(&id, |r| r.id).ok()
    }

    pub fn get(&self, id: ResourceId) -> Option<&Resource> {
        self.position(id).map(|i| &self.items[i])
    }

    /// Cambia el precio capturado; el historial lo lleva `Catalog`.
    pub(crate) fn set_price(&mut self, id: ResourceId, price: Option<CapturedPrice>) {
        if let Some(i) = self.position(id) {
            self.items[i].price = price;
        }
    }

    /// Cambia la familia; que exista lo comprueba `Catalog`.
    pub(crate) fn set_family(&mut self, id: ResourceId, family: Option<u64>, updated: Option<DateTime<Utc>>) {
        if let Some(i) = self.position(id) {
            (self.items[i].family, self.items[i].updated) = (family, updated);
        }
    }

    pub(crate) fn set_updated(&mut self, id: ResourceId, updated: Option<DateTime<Utc>>) {
        if let Some(i) = self.position(id) {
            self.items[i].updated = updated;
        }
    }

    /// Pone o quita el valor de un campo y devuelve el que tenía; las reglas las comprueba
    /// `Catalog`.
    pub(crate) fn swap_value(
        &mut self,
        id: ResourceId,
        field: u64,
        value: Option<ResourceValue>,
    ) -> Option<ResourceValue> {
        let i = self.position(id)?;
        let r = &mut self.items[i];
        match value {
            Some(v) => r.values.insert(field, v),
            None => r.values.remove(&field),
        }
    }

    /// Cambia el estado de homologación; las reglas las comprueba `Catalog`.
    pub(crate) fn set_standing(&mut self, x: &MergeStanding) {
        if let Some(i) = self.position(x.id) {
            let r = &mut self.items[i];
            (r.status, r.merged_into, r.updated) = (x.status, x.merged_into, x.updated);
        }
    }

    /// `true` si es una repetición heredada (RN‑04).
    pub fn is_legacy_duplicate(&self, id: ResourceId) -> bool {
        self.legacy.contains(&id)
    }

    /// Repeticiones heredadas de todo el catálogo.
    pub fn legacy_duplicates(&self) -> &BTreeSet<ResourceId> {
        &self.legacy
    }

    /// Grupos con clave repetida: naturaleza e identificadores, el ancla primero.
    pub fn duplicate_groups(&self) -> Vec<(ResourceKind, Vec<ResourceId>)> {
        let mut out = Vec::new();
        for ((kind, _), ids) in self.keys.iter().filter(|(_, ids)| ids.len() > 1) {
            let mut v: Vec<ResourceId> = ids.iter().copied().collect();
            v.sort_by_key(|id| (self.legacy.contains(id), *id));
            out.push((*kind, v));
        }
        out
    }

    /// Los que no están homologados: los que salen en las listas.
    pub fn current(&self) -> impl Iterator<Item = &Resource> {
        self.items.iter().filter(|r| r.status != ResourceStatus::Merged)
    }

    pub fn all(&self) -> &[Resource] {
        &self.items
    }

    pub fn of_kind(&self, kind: ResourceKind) -> impl Iterator<Item = &Resource> {
        self.items.iter().filter(move |r| r.kind == kind)
    }

    pub fn count_of(&self, kind: ResourceKind) -> usize {
        self.of_kind(kind).count()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    /// Fija el contador leído del archivo.
    pub fn set_next_id(&mut self, n: u64) -> Result<(), DomainError> {
        if n < self.next_id || n > MAX_ID + 1 {
            return Err(DomainError::InvalidCounter { what: "recursos", value: n });
        }
        self.next_id = n;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// `uid` determinista para pruebas.
    pub(crate) fn uid(n: u64) -> String {
        format!("00000000-0000-4000-8000-{n:012x}")
    }

    pub(crate) fn res(n: u64, kind: ResourceKind, code: &str) -> Resource {
        Resource::new(uid(n), kind, code, "Recurso de prueba", "pza")
    }

    use ResourceKind::{Equipment, Labor, Material};

    #[test]
    fn ids_are_unique_and_survive_reload() {
        let mut c = ResourceCatalog::new();
        let a = c.add(res(1, Material, "A")).unwrap();
        let b = c.add(res(2, Labor, "B")).unwrap();
        assert_ne!(a, b);
        let mut reloaded = ResourceCatalog::from_stored(c.all().to_vec(), BTreeSet::new()).unwrap();
        let d = reloaded.add(res(3, Material, "D")).unwrap();
        assert!(d.0 > b.0);
        assert_eq!(reloaded.count_of(Material), 2);
        // Un identificador eliminado no se reutiliza.
        reloaded.remove(d).unwrap();
        assert!(reloaded.add(res(4, Material, "D")).unwrap() > d);
    }

    #[test]
    fn from_stored_rejects_bad_rows() {
        let with_id = |id: u64| Resource { id: ResourceId(id), ..res(id % 1000, Material, "A") };
        let load = |v: Vec<Resource>| ResourceCatalog::from_stored(v, BTreeSet::new());
        for id in [0, MAX_ID + 1, u64::MAX] {
            let err = load(vec![with_id(id)]).unwrap_err();
            assert!(matches!(err, DomainError::InvalidId { .. }), "{id}: {err}");
        }
        assert_eq!(load(vec![with_id(4), with_id(4)]).unwrap_err(), DomainError::DuplicateResource(ResourceId(4)));
        let price = |v| {
            Some(CapturedPrice {
                national: Some(Money(v)),
                foreign: None,
                date: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            })
        };
        let negative = Resource { price: price(Decimal::NEGATIVE_ONE), ..with_id(2) };
        assert!(load(vec![negative]).unwrap_err().to_string().contains("negativo"));
        for bad in ["", "x", "00000000-0000-1000-8000-000000000001", "00000000-0000-4000-8000-00000000000G"] {
            assert!(load(vec![Resource { uid: bad.into(), ..with_id(2) }]).is_err(), "{bad}");
        }
        let same_uid = Resource { uid: uid(1), code: "B".into(), ..with_id(2) };
        assert!(load(vec![with_id(1), same_uid]).unwrap_err().to_string().contains("uid"));
        // Repetido sin marca, y marca sin ancla.
        assert!(load(vec![with_id(1), with_id(2)]).is_err());
        assert!(ResourceCatalog::from_stored(vec![with_id(2)], [ResourceId(2)].into()).is_err());
        assert!(ResourceCatalog::from_stored(vec![with_id(2)], [ResourceId(7)].into()).is_err());
        let mut full = load(vec![with_id(MAX_ID)]).unwrap();
        assert_eq!(full.add(res(1, Labor, "B")), Err(DomainError::IdsExhausted("recursos")));
    }

    #[test]
    fn kind_keys_roundtrip() {
        for k in ResourceKind::ALL {
            assert_eq!(ResourceKind::from_key(k.key()), Some(k));
        }
        for k in ResourceSubkind::ALL {
            assert_eq!(ResourceSubkind::from_key(k.key()), Some(k));
        }
    }

    #[test]
    fn code_is_unique_within_each_kind() {
        let mut c = ResourceCatalog::new();
        for (i, k) in [Material, Labor, Equipment].into_iter().enumerate() {
            c.add(res(i as u64 + 1, k, "001")).unwrap_or_else(|e| panic!("{k:?}: {e}"));
        }
        let before = c.clone();
        let e = c.add(res(9, Material, "001")).unwrap_err();
        assert!(matches!(e, DomainError::DuplicateCode { .. }), "{e}");
        assert!(c.add(res(9, Material, " 001 ")).is_err());
        c.add(res(4, Material, "Ácido")).unwrap();
        for same in ["acido", "ACIDO", "A\u{301}cido"] {
            assert!(c.add(res(9, Material, same)).is_err(), "{same}");
        }
        c.add(res(5, Material, "Año")).unwrap();
        c.add(res(6, Material, "Ano")).unwrap();
        assert!(c.replace(Resource { code: "001".into(), ..c.get(ResourceId(4)).unwrap().clone() }).is_err());
        // Un inactivo también ocupa su clave.
        let first = Resource { status: ResourceStatus::Inactive, ..c.get(ResourceId(1)).unwrap().clone() };
        c.replace(first).unwrap();
        assert!(c.add(res(9, Material, "001")).is_err());
        assert_eq!(before.len(), 3);
    }

    /// Grupo «001» de materiales con ancla 1 y heredados 2 a `n`, más otros.
    fn with_legacy(n: u64) -> ResourceCatalog {
        let mut items: Vec<Resource> =
            (1..=n).map(|i| Resource { id: ResourceId(i), ..res(i, Material, "001") }).collect();
        items.push(Resource { id: ResourceId(50), ..res(50, Labor, "001") });
        let marks = legacy_duplicates(items.iter().map(|r| (r.id, r.kind, r.code.as_str())));
        assert_eq!(marks, (2..=n).map(ResourceId).collect());
        ResourceCatalog::from_stored(items, marks).unwrap()
    }

    fn marks(c: &ResourceCatalog) -> Vec<u64> {
        c.legacy_duplicates().iter().map(|i| i.0).collect()
    }

    #[test]
    fn inherited_duplicates_open_but_never_grow() {
        let mut c = with_legacy(3);
        assert!(c.add(res(60, Material, "001")).is_err(), "no se admite una cuarta");
        // Editar otra cosa, o escribir la misma clave con otra forma, conserva la marca.
        let edit = |c: &ResourceCatalog, id: u64, code: &str| Resource {
            code: code.into(),
            description: "Otra".into(),
            ..c.get(ResourceId(id)).unwrap().clone()
        };
        c.replace(edit(&c, 2, "００１")).unwrap();
        assert_eq!(marks(&c), [2, 3]);
        // Renombrar un heredado a una clave libre quita la marca y no regresa.
        c.replace(edit(&c, 2, "002")).unwrap();
        assert_eq!(marks(&c), [3]);
        let before = c.clone();
        assert!(c.replace(edit(&c, 2, "001")).is_err());
        assert_eq!(c, before, "un cambio rechazado no toca nada");
        assert_eq!(c.duplicate_groups(), vec![(Material, vec![ResourceId(1), ResourceId(3)])]);
    }

    #[test]
    fn anchor_is_promoted_when_it_leaves_its_group() {
        for n in [3, 4] {
            // Eliminar, renombrar o cambiar de naturaleza el ancla.
            type Op = fn(&mut ResourceCatalog, ResourceId);
            let ops: [(&str, Op); 3] = [
                ("eliminar", |c, id| {
                    c.remove(id).unwrap();
                }),
                ("renombrar", |c, id| {
                    c.replace(Resource { code: format!("X{}", id.0), ..c.get(id).unwrap().clone() }).unwrap();
                }),
                ("convertir", |c, id| {
                    let r = Resource {
                        kind: ResourceKind::Freight,
                        code: format!("F{}", id.0),
                        ..c.get(id).unwrap().clone()
                    };
                    c.replace(r).unwrap();
                }),
            ];
            for (what, op) in ops {
                let mut c = with_legacy(n);
                for anchor in 1..=n {
                    assert_eq!(c.find_code(Material, "001"), Some(ResourceId(anchor)), "{what} {n}");
                    op(&mut c, ResourceId(anchor));
                    assert_eq!(marks(&c), (anchor + 2..=n).collect::<Vec<_>>(), "{what} {n}: después de {anchor}");
                }
                // El grupo dejó de existir: la clave queda libre y vuelve a ser única.
                assert!(c.duplicate_groups().is_empty());
                c.add(res(70, Material, "001")).unwrap();
                assert!(c.add(res(71, Material, "001")).is_err());
            }
        }
    }

    #[test]
    fn restoring_a_deleted_resource_keeps_its_identity() {
        let mut c = with_legacy(3);
        let gone = c.remove(ResourceId(1)).unwrap();
        assert!(c.restore(gone.clone()).is_err(), "volvería a repetir la clave");
        c.restore(Resource { code: "libre".into(), ..gone.clone() }).unwrap();
        assert_eq!(c.get(ResourceId(1)).unwrap().uid, gone.uid);
        assert!(c.restore(gone).is_err(), "ya existe");
    }

    #[test]
    fn form_rules() {
        let ok = res(1, Material, "A");
        ok.check().unwrap();
        let bad = [
            ("sin descripción", Resource { description: " ".into(), ..ok.clone() }),
            ("sin unidad", Resource { unit: "".into(), ..ok.clone() }),
            ("unidad larga", Resource { unit: "x".repeat(13), ..ok.clone() }),
            ("descripción larga", Resource { description: "x".repeat(2001), ..ok.clone() }),
            ("subtipo ajeno", Resource { subkind: Some(ResourceSubkind::ToolHand), ..ok.clone() }),
            ("datos ajenos", Resource { data: KindData::Labor(LaborData::default()), ..ok.clone() }),
            ("equipo sin tipo", Resource { subkind: None, ..res(1, Equipment, "A") }),
            ("trabajo sin tipo", Resource { subkind: None, ..res(1, ResourceKind::Subcontract, "A") }),
            ("herramienta compuesta", Resource { is_compound: true, ..res(1, ResourceKind::Tool, "A") }),
            ("matriz simple", Resource { is_compound: false, ..res(1, ResourceKind::Matrix, "A") }),
            (
                "porcentual compuesto",
                Resource { is_compound: true, percent_base: Some(PercentBase::Labor), ..ok.clone() },
            ),
            ("homologado sin destino", Resource { status: ResourceStatus::Merged, ..ok.clone() }),
            ("destino sin homologar", Resource { merged_into: Some(ResourceId(2)), ..ok.clone() }),
            ("índice negativo", Resource { indices: [Some(Decimal::NEGATIVE_ONE); 6], ..ok.clone() }),
        ];
        for (what, r) in bad {
            assert!(r.check().is_err(), "{what}");
        }
        for (i, k) in ResourceKind::ALL.into_iter().enumerate() {
            res(i as u64, k, "A").check().unwrap_or_else(|e| panic!("{k:?}: {e}"));
        }
        Resource { percent_base: Some(PercentBase::Labor), unit: "(%)mo".into(), ..res(1, ResourceKind::Tool, "H") }
            .check()
            .unwrap();
    }

    #[test]
    fn random_edits_keep_one_anchor_per_key() {
        // Secuencias deterministas de altas, renombres y bajas: después de cada
        // paso el catálogo se puede reconstruir desde sus renglones y marcas.
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        let mut c = with_legacy(12);
        for step in 0..2000 {
            let ids: Vec<ResourceId> = c.all().iter().map(|r| r.id).collect();
            let code = format!("{:03}", next(8));
            let kind = [Material, Labor][next(2) as usize];
            match next(4) {
                0 => {
                    let _ = c.add(res(1000 + step, kind, &code));
                }
                1 if ids.len() > 4 => {
                    c.remove(ids[next(ids.len() as u64) as usize]).unwrap();
                }
                _ if !ids.is_empty() => {
                    let r = c.get(ids[next(ids.len() as u64) as usize]).unwrap().clone();
                    let _ = c.replace(Resource { kind, code, ..r });
                }
                _ => {}
            }
            let mut again = ResourceCatalog::from_stored(c.all().to_vec(), c.legacy_duplicates().clone())
                .unwrap_or_else(|e| panic!("paso {step}: {e}"));
            again.set_next_id(c.next_id()).unwrap();
            assert_eq!(again, c, "paso {step}");
        }
    }
}
