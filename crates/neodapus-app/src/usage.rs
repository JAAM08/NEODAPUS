//! Consulta de utilización de un recurso (`docs/DISEÑO_M1.2.md` §9.4).
//!
//! En M1.2 no hay usos reales: las matrices llegan con M1.3, que registrará su
//! fuente sobre las composiciones. Aquí está el contrato, la fuente vacía con que
//! trabaja el programa y una simulada que solo usan las pruebas y el recorrido
//! automático. Mover usos (reemplazar un recurso por otro) es de M1.2.7.

use std::collections::BTreeMap;
use std::fmt;

use neodapus_domain::{Money, NodeId, Quantity, ResourceId, VersionId};
use rust_decimal::Decimal;

use crate::document::ProjectDocument;

/// Dónde se usa un recurso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseSite {
    /// Componente de una matriz o de otro compuesto.
    MatrixComponent { matrix: ResourceId },
    /// Matriz de un concepto del presupuesto.
    ConceptMatrix { node: NodeId },
    /// Guardado en una versión del presupuesto.
    Version { version: VersionId },
}

/// Referencia viva a un recurso (RN‑43).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceUse {
    pub site: UseSite,
    /// Cantidad del recurso en ese lugar.
    pub quantity: Option<Quantity>,
    /// Rendimiento.
    pub yield_: Option<Decimal>,
    /// Total del recurso en ese lugar.
    pub amount: Option<Money>,
    /// `true` si es de una versión y no de la obra de trabajo.
    pub historical: bool,
}

impl ResourceUse {
    pub fn at(site: UseSite) -> Self {
        let historical = matches!(site, UseSite::Version { .. });
        Self { site, quantity: None, yield_: None, amount: None, historical }
    }
}

/// Quién sabe dónde se usa cada recurso.
pub trait UsageSource: fmt::Debug + Send + Sync {
    fn uses(&self, doc: &ProjectDocument, id: ResourceId) -> Vec<ResourceUse>;
}

/// Sin usos: la fuente del programa hasta M1.3.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoUsage;

impl UsageSource for NoUsage {
    fn uses(&self, _: &ProjectDocument, _: ResourceId) -> Vec<ResourceUse> {
        Vec::new()
    }
}

/// Usos inventados para las pruebas y el recorrido automático.
#[derive(Clone, Debug, Default)]
pub struct SimulatedUsage(pub BTreeMap<ResourceId, Vec<ResourceUse>>);

impl UsageSource for SimulatedUsage {
    fn uses(&self, _: &ProjectDocument, id: ResourceId) -> Vec<ResourceUse> {
        self.0.get(&id).cloned().unwrap_or_default()
    }
}
