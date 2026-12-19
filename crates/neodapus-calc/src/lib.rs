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
//! **No** contiene todavía análisis de precios unitarios, salario real (FSR),
//! costo horario, sobrecostos ni programación. Cada uno se incorporará como
//! módulo propio de este crate en su etapa (ver `docs/ROADMAP_M1.md`), y cada
//! fórmula citará su artículo del RLOPSRM o se marcará como criterio propio.

pub mod amounts;
pub mod custom;
pub mod formula;

pub use amounts::{BudgetTotals, concept_amount};
pub use custom::{CustomValues, check_formula, formula_problems};
pub use formula::{Formula, FormulaError};
