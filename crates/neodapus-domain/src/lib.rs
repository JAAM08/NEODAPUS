//! # neodapus-domain
//!
//! Núcleo de dominio de NEODAPUS. Contiene las entidades de una obra (datos
//! generales, presupuesto jerárquico, catálogo de recursos), los tipos de valor
//! (dinero, cantidades, porcentajes) y las reglas de integridad que no dependen
//! de ninguna interfaz, archivo o base de datos.
//!
//! Reglas de este crate:
//! - No depende de `egui`, `rusqlite` ni de ningún otro adaptador.
//! - Los importes usan aritmética decimal exacta ([`rust_decimal::Decimal`]),
//!   nunca punto flotante binario.
//! - Los cálculos de ingeniería de costos viven en `neodapus-calc`; aquí solo se
//!   modelan los datos y sus invariantes.

pub mod budget;
pub mod error;
pub mod money;
pub mod project;
pub mod resource;

pub use budget::{
    Budget, BudgetNode, MAX_ID, NodeField, NodeId, NodeKind, NodeValue, PriceOrigin, RemovedSubtree, check_id,
};
pub use error::DomainError;
pub use money::{MAX_ABS_VALUE, Money, ParseNumberError, Percent, Quantity, RoundingPolicy, RoundingStrategy};
pub use project::{ContractInfo, FinancialSettings, Party, ProjectInfo, Responsible, TenderInfo, TenderKind, WorkType};
pub use resource::{Resource, ResourceCatalog, ResourceId, ResourceKind};
