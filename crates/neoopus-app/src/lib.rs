//! # neoopus-app
//!
//! Capa de servicios y casos de uso. Orquesta el dominio y el motor de cálculo
//! sin conocer la interfaz gráfica ni la base de datos:
//!
//! - [`document::ProjectDocument`]: el contenido de una obra abierta.
//! - [`command::Command`]: toda modificación de datos es un comando reversible.
//! - [`history::History`]: deshacer/rehacer ilimitado en la sesión.
//! - [`session::Session`]: obra abierta + historial + totales + validaciones.
//! - [`ports::ProjectStore`]: contrato de persistencia que implementa
//!   `neoopus-store` (SQLite). El dominio no sabe que existe SQLite.
//! - [`views`]: registro de vistas de M1 y su etapa de implementación.
//! - [`validation`], [`clipboard`], [`search`], [`messages`], [`demo`].

pub mod budget_ops;
pub mod clipboard;
pub mod command;
pub mod demo;
pub mod document;
pub mod error;
pub mod history;
pub mod messages;
pub mod ports;
pub mod search;
pub mod session;
pub mod validation;
pub mod views;

pub use command::{Command, Effect};
pub use document::ProjectDocument;
pub use error::AppError;
pub use history::History;
pub use messages::{Message, MessageLevel, MessageLog};
pub use ports::{ProjectStore, StoreFailure};
pub use session::Session;
pub use validation::{Issue, Severity};
pub use views::{RibbonTab, Stage, ViewId};

/// Nombre que se muestra al usuario. Provisional: el nombre comercial no está
/// decidido. Cambiarlo aquí cambia todos los textos de la interfaz.
pub const APP_DISPLAY_NAME: &str = "neoøpus";
/// Nombre técnico provisional (crates, ejecutable, carpetas de configuración).
pub const APP_TECHNICAL_NAME: &str = "neoopus";
/// Extensión provisional de los archivos de obra (archivo SQLite).
pub const PROJECT_FILE_EXTENSION: &str = "neoobra";
/// Etapa de desarrollo de esta compilación.
pub const DEVELOPMENT_STAGE: &str = "M1.0";
