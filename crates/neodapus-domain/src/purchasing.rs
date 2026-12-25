//! Proveedores, cotizaciones y adjuntos del catálogo.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::check::{check_number, check_text};
use crate::currency::CostPart;
use crate::error::DomainError;
use crate::money::Money;
use crate::norm::norm_v1;
use crate::resource::ResourceId;
use crate::table::Entity;

/// Proveedor (RN‑34).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Supplier {
    pub id: u64,
    pub name: String,
    pub rfc: String,
    pub contact: String,
    pub phone: String,
    pub email: String,
    pub city: String,
    pub notes: String,
    pub active: bool,
}

impl Supplier {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: 0,
            name: name.into(),
            rfc: String::new(),
            contact: String::new(),
            phone: String::new(),
            email: String::new(),
            city: String::new(),
            notes: String::new(),
            active: true,
        }
    }

    pub fn name_norm(&self) -> String {
        norm_v1(&self.name)
    }
}

/// Forma de un RFC: 3 letras (persona moral) o 4 (persona física), fecha
/// `AAMMDD` y homoclave de 3 caracteres. Solo comprueba la forma.
pub fn rfc_has_valid_form(rfc: &str) -> bool {
    let c: Vec<char> = rfc.chars().collect();
    let letters = match c.len() {
        12 => 3,
        13 => 4,
        _ => return false,
    };
    let digits: String = c[letters..letters + 6].iter().collect();
    let month_day = |r: std::ops::Range<usize>| digits.get(r).and_then(|t| t.parse::<u32>().ok());
    c[..letters].iter().all(|x| x.is_ascii_uppercase() || matches!(x, 'Ñ' | '&'))
        && digits.bytes().all(|b| b.is_ascii_digit())
        && month_day(2..4).is_some_and(|m| (1..=12).contains(&m))
        && month_day(4..6).is_some_and(|d| (1..=31).contains(&d))
        && c[letters + 6..].iter().all(|x| x.is_ascii_uppercase() || x.is_ascii_digit())
}

impl Entity for Supplier {
    const WHAT: &'static str = "proveedores";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    fn check(&self) -> Result<(), DomainError> {
        check_text("nombre del proveedor", &self.name, 1, 200)?;
        if !self.rfc.is_empty() && !rfc_has_valid_form(&self.rfc) {
            return Err(DomainError::InvalidValue {
                field: "RFC del proveedor",
                reason: format!("«{}» no tiene la forma de un RFC", self.rfc),
            });
        }
        Ok(())
    }
}

/// Tratamiento del IVA en un precio cotizado (RN‑35, RN‑36).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaxMode {
    /// El precio no incluye IVA.
    Without,
    /// El precio incluye IVA.
    Included,
}

impl TaxMode {
    pub const ALL: [TaxMode; 2] = [Self::Without, Self::Included];
    pub fn key(self) -> &'static str {
        match self {
            Self::Without => "sin_iva",
            Self::Included => "con_iva",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }
}

/// RN‑36: de 0 a 100 %, máximo 4 decimales.
fn check_tax_rate(rate: Option<Decimal>) -> Result<(), DomainError> {
    let Some(r) = rate else { return Ok(()) };
    check_number("tasa de IVA", r)?;
    if r > Decimal::ONE_HUNDRED || r.scale() > 4 {
        return Err(DomainError::InvalidValue {
            field: "tasa de IVA",
            reason: format!("debe estar entre 0 y 100 % con máximo 4 decimales ({r})"),
        });
    }
    Ok(())
}

/// Cotización de un proveedor (RN‑35).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quote {
    pub id: u64,
    pub supplier: u64,
    pub date: NaiveDate,
    pub valid_until: Option<NaiveDate>,
    pub folio: String,
    /// Moneda de los precios: la nacional o la extranjera.
    pub currency: CostPart,
    pub default_tax_mode: TaxMode,
    /// Tasa en porcentaje; `None` = sin indicar (nunca se supone).
    pub default_tax_rate: Option<Decimal>,
    /// Anulada: queda visible, no se elimina (RN‑42).
    pub voided: bool,
    pub notes: String,
}

impl Entity for Quote {
    const WHAT: &'static str = "cotizaciones";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    fn check(&self) -> Result<(), DomainError> {
        check_tax_rate(self.default_tax_rate)
    }
}

/// Renglón de una cotización (RN‑36). `net_price` y `comparable_price` los calcula
/// `neodapus-calc` (`quote`); aquí solo se guardan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuoteLine {
    pub id: u64,
    pub quote: u64,
    pub resource: ResourceId,
    pub sort_index: u32,
    pub supplier_description: String,
    pub quoted_unit: String,
    /// Tal como lo dio el proveedor.
    pub original_price: Money,
    pub tax_mode: TaxMode,
    pub tax_rate: Option<Decimal>,
    /// Unidades del recurso que trae una unidad cotizada: 100 si la caja trae 100 m. El
    /// precio se **divide** entre él (RN‑37).
    pub unit_factor: Decimal,
    pub net_price: Option<Money>,
    pub comparable_price: Option<Money>,
}

impl QuoteLine {
    /// RN‑38: con IVA incluido y sin tasa no hay precio neto ni comparable.
    pub fn is_incomplete(&self) -> bool {
        self.tax_mode == TaxMode::Included && self.tax_rate.is_none()
    }
}

impl Entity for QuoteLine {
    const WHAT: &'static str = "renglones de cotización";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    fn check(&self) -> Result<(), DomainError> {
        check_number("precio cotizado", self.original_price.0)?;
        check_tax_rate(self.tax_rate)?;
        check_number("factor de unidad cotizada", self.unit_factor)?;
        for v in [self.net_price, self.comparable_price].into_iter().flatten() {
            check_number("precio comparable", v.0)?;
        }
        if self.unit_factor.is_zero() {
            return Err(DomainError::InvalidValue {
                field: "factor de unidad cotizada",
                reason: "debe ser mayor que cero".into(),
            });
        }
        if self.is_incomplete() && (self.net_price.is_some() || self.comparable_price.is_some()) {
            return Err(DomainError::InvalidValue {
                field: "precio comparable",
                reason: "un renglón con IVA y sin tasa no puede tenerlo".into(),
            });
        }
        Ok(())
    }
}

/// Dueño de un adjunto: exactamente uno, y no cambia (RN‑56).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AttachmentOwner {
    Resource(ResourceId),
    Supplier(u64),
    Quote(u64),
}

/// Contenido de un adjunto. Clonarlo no copia los bytes.
#[derive(Clone, Eq)]
pub struct AttachmentBlob(std::sync::Arc<Vec<u8>>);

impl AttachmentBlob {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(std::sync::Arc::new(bytes))
    }
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl PartialEq for AttachmentBlob {
    fn eq(&self, o: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &o.0) || self.0 == o.0
    }
}

impl std::fmt::Debug for AttachmentBlob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AttachmentBlob({} bytes)", self.0.len())
    }
}

impl Serialize for AttachmentBlob {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.as_slice().serialize(s)
    }
}

impl<'de> Deserialize<'de> for AttachmentBlob {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Vec::<u8>::deserialize(d).map(Self::new)
    }
}

/// Tamaño máximo de un adjunto: 25 MB (RN‑56).
pub const MAX_ATTACHMENT_BYTES: usize = 25 * 1024 * 1024;

/// Documento adjunto. La comprobación de tipo, nombre y hash al agregarlo es
/// del servicio de adjuntos (M1.2.8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: u64,
    pub owner: AttachmentOwner,
    pub file_name: String,
    pub media_type: String,
    pub hash_algorithm: String,
    pub hash: String,
    pub added: DateTime<Utc>,
    pub description: String,
    pub data: AttachmentBlob,
}

impl Entity for Attachment {
    const WHAT: &'static str = "documentos adjuntos";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    fn check(&self) -> Result<(), DomainError> {
        check_text("nombre del adjunto", &self.file_name, 1, 180)?;
        if self.data.bytes().len() > MAX_ATTACHMENT_BYTES {
            return Err(DomainError::InvalidValue {
                field: "adjunto",
                reason: format!("«{}» pesa más de 25 MB", self.file_name),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn rfc_form() {
        for ok in ["ABC010203XY9", "ÑAC&991231AA0", "XAXX010101000"] {
            assert!(rfc_has_valid_form(ok), "{ok}");
        }
        for bad in ["", "ABC", "abc010203XY9", "ABC011303XY9", "ABC010232XY9", "ABC01020AXY9", "ABCDE010203XY"] {
            assert!(!rfc_has_valid_form(bad), "{bad}");
        }
        let mut s = Supplier::new("Eléctrica del Centro");
        s.check().unwrap();
        assert_eq!(s.name_norm(), "electrica del centro");
        s.rfc = "X".into();
        assert!(s.check().is_err());
        assert!(Supplier::new("  ").check().is_err());
    }

    #[test]
    fn quote_line_rules() {
        let line = QuoteLine {
            id: 1,
            quote: 1,
            resource: ResourceId(1),
            sort_index: 0,
            supplier_description: String::new(),
            quoted_unit: "caja".into(),
            original_price: Money(dec!(116)),
            tax_mode: TaxMode::Included,
            tax_rate: Some(dec!(16)),
            unit_factor: dec!(0.01),
            net_price: Some(Money(dec!(100))),
            comparable_price: Some(Money(dec!(10000))),
        };
        line.check().unwrap();
        for rate in [dec!(0), dec!(100), dec!(8.1234)] {
            QuoteLine { tax_rate: Some(rate), ..line.clone() }.check().unwrap();
        }
        for rate in [dec!(100.0001), dec!(-1), dec!(16.12345)] {
            assert!(QuoteLine { tax_rate: Some(rate), ..line.clone() }.check().is_err(), "{rate}");
        }
        for f in [dec!(0), dec!(-2)] {
            assert!(QuoteLine { unit_factor: f, ..line.clone() }.check().is_err());
        }
        let no_rate = QuoteLine { tax_rate: None, ..line.clone() };
        assert!(no_rate.is_incomplete() && no_rate.check().is_err(), "incompleto no puede tener comparable");
        QuoteLine { net_price: None, comparable_price: None, ..no_rate }.check().unwrap();
        assert!(!QuoteLine { tax_mode: TaxMode::Without, tax_rate: None, ..line }.is_incomplete());
    }
}
