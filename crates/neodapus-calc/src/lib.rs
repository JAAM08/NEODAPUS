//! # neodapus-calc
//!
//! Motor de cálculo de NEODAPUS. Es una biblioteca pura: recibe datos del
//! dominio y devuelve resultados, sin interfaz, archivos ni base de datos.
//!
//! ## Alcance hasta M1.1
//!
//! Solo contiene la aritmética base que necesita la hoja de presupuesto:
//! importe de un concepto (cantidad × precio unitario capturado) con la
//! política de redondeo de la obra, la suma jerárquica por agrupador y, desde
//! M1.1, las fórmulas de los campos calculados de la hoja ([`formula`]).
//!
//! ## M1.2.2
//!
//! Costo base y costo final de los recursos en tres monedas, con las fórmulas de
//! costo ([`resource_cost`]). El motor de [`formula`] es el mismo de la hoja, con
//! otro vocabulario.
//!
//! ## M1.2.5
//!
//! Precio sin IVA y precio comparable de las cotizaciones ([`quote`]).
//!
//! ## M1.2.7
//!
//! Qué tanto se parecen dos descripciones, para proponer duplicados ([`similarity`]).
//!
//! ## M1.2.8
//!
//! Campos calculados del catálogo de recursos ([`resource_fields`]), con el mismo motor.
//!
//! **No** contiene todavía análisis de precios unitarios, salario real (FSR),
//! costo horario, sobrecostos ni programación. Cada uno se incorporará como
//! módulo propio de este crate en su etapa (ver `docs/ROADMAP_M1.md`), y cada
//! fórmula citará su artículo del RLOPSRM o se marcará como criterio propio.

pub mod amounts;
pub mod custom;
pub mod formula;
pub mod quote;
pub mod resource_cost;
pub mod resource_fields;
pub mod similarity;

pub use amounts::{BudgetTotals, concept_amount};
pub use custom::{CustomValues, check_formula, formula_problems};
pub use formula::{Formula, FormulaError};
pub use quote::{QuoteError, QuotedCost, line_matches, quoted_cost};
pub use resource_cost::{
    CostSteps, CostTable, DerivedCost, cost_steps, cost_words, costing, is_tied_to_the_currency, parse_cost_formula,
};
pub use resource_fields::{
    FieldOutcome, FieldTable, FieldUse, FieldVar, check_field_formula, currency_warning, field_problems, field_use,
    parse_field_formula, rename_reference,
};
