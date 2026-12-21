//! Catálogo de recursos (insumos) de la obra.
//!
//! En M1.0 solo se modela la ficha básica de cada recurso. La integración de
//! matrices, el salario real y el costo horario llegan en etapas posteriores.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::budget::{MAX_ID, check_id};
use crate::error::DomainError;
use crate::money::Money;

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

/// Ficha de un recurso del catálogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    pub id: ResourceId,
    pub kind: ResourceKind,
    pub code: String,
    pub description: String,
    pub unit: String,
    pub family: String,
    /// Costo vigente capturado (sin IVA). Para mano de obra es el salario
    /// base de la categoría; el salario real llega en M1.4.
    pub cost: Money,
    pub cost_date: Option<NaiveDate>,
}

impl Resource {
    /// El costo no puede ser negativo ni salir del rango que admite el programa.
    pub fn check_cost(&self) -> Result<(), DomainError> {
        let reason = if self.cost.is_negative() {
            "no puede ser negativo"
        } else if !self.cost.in_range() {
            "está fuera de rango"
        } else if !self.cost.fits_decimals() {
            "tiene más de 12 decimales"
        } else {
            return Ok(());
        };
        Err(DomainError::InvalidValue { field: "costo", reason: format!("{reason} en el recurso «{}»", self.code) })
    }
}

/// Catálogo de recursos de la obra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceCatalog {
    items: Vec<Resource>,
    next_id: u64,
}

// Igual que en `Budget`: el contador empieza en 1, nunca en 0.
impl Default for ResourceCatalog {
    fn default() -> Self {
        Self::new()
    }
}

impl ResourceCatalog {
    pub fn new() -> Self {
        Self { items: Vec::new(), next_id: 1 }
    }

    /// Reconstruye el catálogo desde almacenamiento. Rechaza identificadores
    /// fuera de rango o repetidos.
    pub fn from_items(items: Vec<Resource>) -> Result<Self, DomainError> {
        let mut seen = std::collections::BTreeSet::new();
        for r in &items {
            check_id("recurso", r.id.0)?;
            if !seen.insert(r.id) {
                return Err(DomainError::DuplicateResource(r.id));
            }
            r.check_cost()?;
        }
        // `check_id` garantiza que el máximo + 1 no se desborda.
        let next_id = items.iter().map(|r| r.id.0).max().unwrap_or(0) + 1;
        Ok(Self { items, next_id })
    }

    pub fn add(&mut self, mut r: Resource) -> Result<ResourceId, DomainError> {
        if self.next_id > MAX_ID {
            return Err(DomainError::IdsExhausted("recursos"));
        }
        r.check_cost()?;
        let id = ResourceId(self.next_id);
        self.next_id += 1;
        r.id = id;
        self.items.push(r);
        Ok(id)
    }

    pub fn get(&self, id: ResourceId) -> Option<&Resource> {
        self.items.iter().find(|r| r.id == id)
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn res(kind: ResourceKind, code: &str) -> Resource {
        Resource {
            id: ResourceId(0),
            kind,
            code: code.into(),
            description: String::new(),
            unit: "pza".into(),
            family: String::new(),
            cost: Money::ZERO,
            cost_date: None,
        }
    }

    #[test]
    fn ids_are_unique_and_survive_reload() {
        let mut c = ResourceCatalog::new();
        let a = c.add(res(ResourceKind::Material, "A")).unwrap();
        let b = c.add(res(ResourceKind::Labor, "B")).unwrap();
        assert_ne!(a, b);
        let mut reloaded = ResourceCatalog::from_items(c.all().to_vec()).unwrap();
        let d = reloaded.add(res(ResourceKind::Material, "D")).unwrap();
        assert!(d.0 > b.0);
        assert_eq!(reloaded.count_of(ResourceKind::Material), 2);
    }

    #[test]
    fn from_items_rejects_bad_ids() {
        let with_id = |id: u64| Resource { id: ResourceId(id), ..res(ResourceKind::Material, "A") };
        for id in [0, MAX_ID + 1, u64::MAX] {
            let err = ResourceCatalog::from_items(vec![with_id(id)]).unwrap_err();
            assert!(matches!(err, DomainError::InvalidId { .. }), "{id}: {err}");
        }
        let err = ResourceCatalog::from_items(vec![with_id(4), with_id(4)]).unwrap_err();
        assert_eq!(err, DomainError::DuplicateResource(ResourceId(4)));
        let negative = Resource { cost: Money(rust_decimal::Decimal::NEGATIVE_ONE), ..with_id(2) };
        assert!(ResourceCatalog::from_items(vec![negative]).unwrap_err().to_string().contains("negativo"));
        let mut full = ResourceCatalog::from_items(vec![with_id(MAX_ID)]).unwrap();
        assert_eq!(full.add(res(ResourceKind::Labor, "B")), Err(DomainError::IdsExhausted("recursos")));
    }

    #[test]
    fn kind_keys_roundtrip() {
        for k in ResourceKind::ALL {
            assert_eq!(ResourceKind::from_key(k.key()), Some(k));
        }
    }
}
