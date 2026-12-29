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

pub mod attachments;
pub mod budget;
pub mod catalog;
pub mod check;
pub mod columns;
pub mod currency;
pub mod error;
pub mod family;
pub mod fields;
pub mod form;
pub mod merge;
pub mod money;
pub mod norm;
pub mod price;
pub mod project;
pub mod purchasing;
pub mod quotes;
pub mod resource;
pub mod sheet;
pub mod table;
pub mod text;
pub mod version;

pub use attachments::{
    ATTACHMENTS_WARNING, Attachment, AttachmentBlob, AttachmentOwner, HASH_ALGORITHM, MAX_ATTACHMENT_BYTES,
    MAX_ATTACHMENTS_TOTAL, StoredContent,
};
pub use budget::{
    Budget, BudgetNode, MAX_ID, NodeField, NodeId, NodeKind, NodeValue, PriceOrigin, RemovedSubtree, check_id,
};
pub use catalog::{
    Catalog, FamilyState, FileKind, LibraryInfo, PriceBook, PriceMeta, RelatedInfo, ResourceFamily, ResourceState,
    Returned, whole_second,
};
pub use columns::{
    MIN_RESOURCE_COLUMN, ResourceColumn, ResourceColumnSpec, ResourceColumns, ResourceList, check_columns,
    compound_sign, with_new_columns,
};
pub use currency::{
    CostFormulaSet, CostPart, Currency, CurrencyRole, CurrencySet, initial_currency_code, is_currency_code,
};
pub use error::DomainError;
pub use family::{Family, FamilyTree, MAX_FAMILY_CHARS};
pub use fields::{
    FieldEntry, FieldFormat, FieldMatch, FieldState, NoPass, OverlongText, ResourceField, ResourceFieldKind,
};
pub use form::{FormField, FormProblem, check_price_note, takes_supplier};
pub use merge::{
    CodeOwner, MergeBook, MergeItem, MergeRecord, MergeRequest, MergeSource, MergeStanding, MergeState, missing_parts,
};
pub use money::{
    MAX_ABS_VALUE, MAX_INPUT_DECIMALS, Money, ParseNumberError, Percent, Quantity, RoundingPolicy, RoundingStrategy,
    fits_decimals,
};
pub use norm::{CODE_NORM_VERSION, TEMP_CODE_MARK, norm_v1};
pub use price::{
    CALC_VERSION, CapturedPrice, ConvertedPrice, CostResult, CostRule, Costing, FormulaSource, PriceChange,
    PriceHistory, PriceRecord, PriceSnapshot, RecordedPrice,
};
pub use project::{
    ContractInfo, DEFAULT_DIVISION_LABELS, Division, FinancialSettings, ImageFormat, Logo, MAX_DIVISIONS,
    MAX_LOGO_BYTES, Party, ProjectInfo, Responsible, TenderInfo, TenderKind, WorkType,
};
pub use purchasing::{Quote, QuoteLine, Supplier, TaxMode};
pub use quotes::{QuoteState, ReadAs, SupplierUse, check_validity, quotable, same_unit};
pub use resource::{
    CostOrigin, EquipmentData, KindData, LaborData, MaterialData, Ownership, PercentBase, Provenance, Resource,
    ResourceCatalog, ResourceId, ResourceKind, ResourceOrigin, ResourceStatus, ResourceSubkind, ResourceValue,
    WorkData, is_uuid_v4, legacy_duplicates,
};
pub use sheet::{
    BuiltinColumn, ColumnKey, ColumnSpec, CustomField, CustomFieldKind, FieldId, FieldValue, LevelStyle,
    MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH, SheetSettings,
};
pub use table::{Entity, Table};
pub use version::{BudgetVersion, VERSION_DATE_FORMAT, VersionId, VersionKind, VersionList};
