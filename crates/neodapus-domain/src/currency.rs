//! Las tres monedas del catálogo y las fórmulas generales de costo.
//!
//! El factor sigue la dirección de OPUS (manual, pág. 48): **unidades de esa
//! moneda que equivalen a una unidad de la moneda de la obra**. Para llevar un
//! costo a la moneda de la obra se divide entre el factor (RN‑14, RN‑15).

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::check::{check_number, check_text};
use crate::error::DomainError;
use crate::money::{MAX_INPUT_DECIMALS, RoundingStrategy};
use crate::project::FinancialSettings;
use crate::resource::ResourceKind;

/// Papel de una moneda en la obra o en la biblioteca.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CurrencyRole {
    /// Moneda en que se expresa la obra (factor 1).
    Project,
    National,
    Foreign,
}

impl CurrencyRole {
    pub const ALL: [CurrencyRole; 3] = [Self::Project, Self::National, Self::Foreign];
    pub fn key(self) -> &'static str {
        match self {
            Self::Project => "obra",
            Self::National => "nacional",
            Self::Foreign => "extranjera",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }
}

/// Parte del costo de un recurso (y moneda de una cotización).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CostPart {
    National,
    Foreign,
}

impl CostPart {
    pub const ALL: [CostPart; 2] = [Self::National, Self::Foreign];
    pub fn key(self) -> &'static str {
        match self {
            Self::National => "nacional",
            Self::Foreign => "extranjera",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }
}

/// Una moneda con su factor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Currency {
    /// Código ISO 4217.
    pub code: String,
    pub name: String,
    pub symbol: String,
    pub abbreviation: String,
    /// Nombre de la fracción, para los importes en letra.
    pub fraction: String,
    /// Unidades de esta moneda por **una** de la moneda de la obra.
    pub factor: Decimal,
}

impl Currency {
    pub fn new(code: impl Into<String>, factor: Decimal) -> Self {
        Self {
            code: code.into(),
            name: String::new(),
            symbol: String::new(),
            abbreviation: String::new(),
            fraction: String::new(),
            factor,
        }
    }
}

/// Monedas de la obra, nacional y, opcional, extranjera.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrencySet {
    pub project: Currency,
    pub national: Currency,
    pub foreign: Option<Currency>,
}

impl Default for CurrencySet {
    fn default() -> Self {
        Self {
            project: Currency::new("MXN", Decimal::ONE),
            national: Currency::new("MXN", Decimal::ONE),
            foreign: None,
        }
    }
}

impl CurrencySet {
    pub fn get(&self, role: CurrencyRole) -> Option<&Currency> {
        match role {
            CurrencyRole::Project => Some(&self.project),
            CurrencyRole::National => Some(&self.national),
            CurrencyRole::Foreign => self.foreign.as_ref(),
        }
    }

    /// Reglas de RN‑14.
    pub fn check(&self) -> Result<(), DomainError> {
        for role in CurrencyRole::ALL {
            let Some(c) = self.get(role) else { continue };
            // M1.1 no limita el largo del código: aquí tampoco se rechaza.
            check_text("código de moneda", &c.code, 1, usize::MAX)?;
            check_number("tipo de cambio", c.factor)?;
            let reason = if c.factor.is_zero() {
                Some("debe ser mayor que cero")
            } else if role == CurrencyRole::Project && c.factor != Decimal::ONE {
                Some("en la moneda de la obra siempre es 1")
            } else if c.code == self.project.code && c.factor != Decimal::ONE {
                Some("es 1 cuando la moneda es la misma que la de la obra")
            } else {
                None
            };
            if let Some(reason) = reason {
                return Err(DomainError::InvalidValue {
                    field: "tipo de cambio",
                    reason: format!("{reason} ({}: {})", c.code, c.factor),
                });
            }
        }
        Ok(())
    }

    /// Monedas que corresponden a los datos financieros de M1.0/M1.1: obra y
    /// nacional son la moneda base; la secundaria pasa a extranjera con el
    /// factor invertido (`1 / tipo de cambio`, a 12 decimales), porque antes se
    /// capturaba «moneda base por unidad» (DP‑18).
    ///
    /// El segundo valor es `false` si había moneda secundaria pero su tipo de
    /// cambio no se puede invertir; en ese caso el factor queda en 1.
    pub fn from_financial(f: &FinancialSettings) -> (Self, bool) {
        let base = f.currency.trim();
        let base = if base.is_empty() { "MXN" } else { base };
        let mut set = Self {
            project: Currency::new(base, Decimal::ONE),
            national: Currency::new(base, Decimal::ONE),
            foreign: None,
        };
        let Some(second) = f.secondary_currency.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
            return (set, true);
        };
        if second == base {
            set.foreign = Some(Currency::new(second, Decimal::ONE));
            return (set, true);
        }
        let factor = Decimal::ONE
            .checked_div(f.exchange_rate)
            .map(|v| v.round_dp_with_strategy(MAX_INPUT_DECIMALS as u32, RoundingStrategy::HalfAwayFromZero.into()))
            .filter(|v| *v > Decimal::ZERO && check_number("tipo de cambio", *v).is_ok());
        set.foreign = Some(Currency::new(second, factor.unwrap_or(Decimal::ONE)));
        (set, factor.is_some())
    }
}

/// Fórmulas generales de costo: a lo más una por naturaleza y parte (RN‑22).
/// Aquí solo se guardan; su vocabulario y evaluación son de M1.2.2.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostFormulaSet(BTreeMap<(ResourceKind, CostPart), String>);

impl CostFormulaSet {
    /// Fija la fórmula general; un texto vacío la quita. Devuelve la anterior.
    pub fn set(&mut self, kind: ResourceKind, part: CostPart, expression: &str) -> Result<Option<String>, DomainError> {
        let e = expression.trim();
        if e.is_empty() {
            return Ok(self.0.remove(&(kind, part)));
        }
        check_text("fórmula de costo", e, 1, MAX_FORMULA_CHARS)?;
        Ok(self.0.insert((kind, part), e.to_string()))
    }

    pub fn get(&self, kind: ResourceKind, part: CostPart) -> Option<&str> {
        self.0.get(&(kind, part)).map(String::as_str)
    }

    pub fn iter(&self) -> impl Iterator<Item = (ResourceKind, CostPart, &str)> {
        self.0.iter().map(|((k, p), e)| (*k, *p, e.as_str()))
    }
}

/// Largo máximo de una fórmula de costo.
pub const MAX_FORMULA_CHARS: usize = 500;

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn factors_are_validated() {
        let mut s = CurrencySet::default();
        s.check().unwrap();
        s.foreign = Some(Currency::new("USD", dec!(0.05)));
        s.check().unwrap();
        for bad in [dec!(0), dec!(-1), dec!(1000000000000), dec!(0.0000000000001)] {
            s.foreign = Some(Currency::new("USD", bad));
            assert!(s.check().is_err(), "{bad}");
        }
        s.foreign = Some(Currency::new("MXN", dec!(2)));
        assert!(s.check().unwrap_err().to_string().contains("misma"), "igual a la de la obra: factor 1");
        s.foreign = None;
        s.project.factor = dec!(2);
        assert!(s.check().is_err());
    }

    #[test]
    fn exchange_rate_of_previous_versions_is_inverted() {
        let mut f = FinancialSettings::default();
        assert_eq!(CurrencySet::from_financial(&f), (CurrencySet::default(), true));
        f.secondary_currency = Some("USD".into());
        f.exchange_rate = dec!(18.5);
        let (s, ok) = CurrencySet::from_financial(&f);
        assert!(ok);
        assert_eq!(s.foreign.as_ref().unwrap().factor, dec!(0.054054054054));
        s.check().unwrap();
        f.exchange_rate = Decimal::ZERO;
        let (s, ok) = CurrencySet::from_financial(&f);
        assert!(!ok && s.foreign.unwrap().factor == Decimal::ONE);
        // Fuera de rango al invertir: tampoco se inventa un valor.
        f.exchange_rate = dec!(0.000000000001);
        assert!(!CurrencySet::from_financial(&f).1);
        f.secondary_currency = Some("MXN".into());
        f.exchange_rate = dec!(3);
        let (s, ok) = CurrencySet::from_financial(&f);
        assert!(ok && s.check().is_ok());
    }

    #[test]
    fn general_formulas_are_one_per_kind_and_part() {
        let mut f = CostFormulaSet::default();
        assert_eq!(f.set(ResourceKind::Material, CostPart::National, " costo * 1.1 ").unwrap(), None);
        assert_eq!(f.get(ResourceKind::Material, CostPart::National), Some("costo * 1.1"));
        assert_eq!(f.set(ResourceKind::Material, CostPart::National, "").unwrap().as_deref(), Some("costo * 1.1"));
        assert_eq!(f, CostFormulaSet::default());
        assert!(f.set(ResourceKind::Labor, CostPart::Foreign, &"x".repeat(MAX_FORMULA_CHARS + 1)).is_err());
    }
}
