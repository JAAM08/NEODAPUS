//! # neodapus-app
//!
//! Capa de servicios y casos de uso. Orquesta el dominio y el motor de cálculo
//! sin conocer la interfaz gráfica ni la base de datos:
//!
//! - [`document::ProjectDocument`]: el contenido de una obra abierta.
//! - [`command::Command`]: toda modificación de datos es un comando reversible.
//! - [`history::History`]: deshacer/rehacer ilimitado en la sesión.
//! - [`session::Session`]: obra abierta + historial + totales + validaciones.
//! - [`ports::ProjectStore`]: contrato de persistencia que implementa
//!   `neodapus-store` (SQLite). El dominio no sabe que existe SQLite.
//! - [`views`]: registro de vistas de M1 y su etapa de implementación.
//! - [`validation`], [`clipboard`], [`search`], [`messages`], [`demo`].

pub mod attachments;
pub mod budget_ops;
pub mod carry;
pub mod catalog_fields;
pub mod clipboard;
pub mod command;
pub mod compare;
pub mod cost_ops;
pub mod currency_change;
pub mod demo;
pub mod document;
pub mod document_type;
pub mod duplicates;
pub mod edit_ops;
pub mod error;
pub mod excel;
pub mod families;
pub mod field_values;
pub mod fields;
pub mod filters;
pub mod history;
pub mod ids;
pub mod libraries;
pub mod library;
pub mod merge;
pub mod messages;
pub mod params;
pub mod paste_columns;
pub mod ports;
pub mod purge;
pub mod quotes;
pub mod resource_list;
pub mod resource_paste;
pub mod resource_search;
pub mod resources;
pub mod search;
pub mod send;
pub mod session;
pub mod sources;
pub mod suppliers;
pub mod task;
pub mod transfer;
pub mod usage;
pub mod validation;
pub mod versions;
pub mod views;

pub use command::{Command, Effect};
pub use document::{LibraryDocument, ProjectDocument};
pub use error::AppError;
pub use history::History;
pub use messages::{Message, MessageLevel, MessageLog};
pub use ports::{
    ArchiveStore, LibraryIdentity, LibraryStore, MissingCurrency, Opened, OpenedLibrary, Opening, Peek, ProjectStore,
    SaveReport, SavedBase, StoreFailure,
};
pub use session::Session;
pub use validation::{Issue, Severity};
pub use views::{RibbonTab, Stage, ViewId};

/// Nombre que se muestra al usuario (decidido el 19/12/2026). Cambiarlo aquí
/// cambia todos los textos de la interfaz.
pub const APP_DISPLAY_NAME: &str = "NEODAPUS";
/// Nombre técnico (crates, ejecutable, carpetas de configuración).
pub const APP_TECHNICAL_NAME: &str = "neodapus";
/// Extensión de los archivos de obra (archivo SQLite).
pub const PROJECT_FILE_EXTENSION: &str = "neodapus";
/// Extensión de las bibliotecas de referencia (M1.2).
pub const LIBRARY_FILE_EXTENSION: &str = "neodapuslib";
/// Dónde se capturan las monedas de la obra, como lo dicen los menús.
pub const CURRENCIES_PATH: &str = "Proyecto › Parámetros del proyecto › Configuración › Monedas";
/// Etapa de desarrollo de esta compilación.
pub const DEVELOPMENT_STAGE: &str = "M1.2.9";
