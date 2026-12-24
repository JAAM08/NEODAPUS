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
use crate::money::{MAX_INPUT_DECIMALS, Money, RoundingStrategy, group_thousands};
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

    /// Moneda usual con su nombre, símbolo, abreviatura y fracción ya escritos.
    /// Otra moneda solo trae su código.
    pub fn described(code: impl Into<String>, factor: Decimal) -> Self {
        let c = Self::new(code, factor);
        match KNOWN.iter().find(|k| k.0 == c.code) {
            Some((_, name, symbol, abbreviation, fraction)) => Self {
                name: (*name).into(),
                symbol: (*symbol).into(),
                abbreviation: (*abbreviation).into(),
                fraction: (*fraction).into(),
                ..c
            },
            None => c,
        }
    }

    /// Importe con el símbolo de la moneda; sin símbolo capturado usa el usual y,
    /// si no lo hay, el código.
    pub fn format(&self, v: Money, decimals: u32, strategy: RoundingStrategy) -> String {
        let number = group_thousands(v.0, decimals, strategy);
        let symbol = if self.symbol.trim().is_empty() {
            Self::described(&self.code, self.factor).symbol
        } else {
            self.symbol.trim().to_string()
        };
        if symbol.is_empty() { format!("{number} {}", self.code) } else { format!("{symbol}{number}") }
    }

    /// Código en mayúsculas y textos sin espacios en los extremos.
    fn tidy(mut self) -> Self {
        self.code = self.code.trim().to_uppercase();
        for t in [&mut self.name, &mut self.symbol, &mut self.abbreviation, &mut self.fraction] {
            *t = t.trim().to_string();
        }
        self
    }
}

/// Código ISO 4217: tres letras mayúsculas.
fn check_code(code: &str) -> Result<(), DomainError> {
    if code.len() == 3 && code.bytes().all(|b| b.is_ascii_uppercase()) {
        return Ok(());
    }
    Err(DomainError::InvalidValue {
        field: "código de moneda",
        reason: format!("son tres letras, como MXN, USD o EUR («{code}»)"),
    })
}

/// Monedas vigentes de ISO 4217, sin metales, unidades de prueba ni «sin moneda».
/// Conserva las que dejaron de circular hace poco, porque una obra anterior puede
/// estar en ellas.
const ISO_4217: &str = "AED AFN ALL AMD ANG AOA ARS AUD AWG AZN BAM BBD BDT BGN BHD BIF BMD BND BOB BRL BSD BTN BWP \
    BYN BZD CAD CDF CHF CLF CLP CNY COP COU CRC CUP CVE CZK DJF DKK DOP DZD EGP ERN ETB EUR FJD FKP GBP GEL GHS GIP \
    GMD GNF GTQ GYD HKD HNL HTG HUF IDR ILS INR IQD IRR ISK JMD JOD JPY KES KGS KHR KMF KPW KRW KWD KYD KZT LAK LBP \
    LKR LRD LSL LYD MAD MDL MGA MKD MMK MNT MOP MRU MUR MVR MWK MXN MXV MYR MZN NAD NGN NIO NOK NPR NZD OMR PAB PEN \
    PGK PHP PKR PLN PYG QAR RON RSD RUB RWF SAR SBD SCR SDG SEK SGD SHP SLE SOS SRD SSP STN SVC SYP SZL THB TJS TMT \
    TND TOP TRY TTD TWD TZS UAH UGX USD UYU UZS VED VES VND VUV WST XAF XCD XCG XOF XPF YER ZAR ZMW ZWG";

/// `true` si es el código de una moneda de ISO 4217, en mayúsculas o minúsculas.
pub fn is_currency_code(code: &str) -> bool {
    ISO_4217.split_whitespace().any(|c| c.eq_ignore_ascii_case(code))
}

/// Primera moneda de una obra que no la dice, ya en mayúsculas y sin espacios. Es
/// más estricta que [`CurrencySet::check_form`]: después puede no haber forma de
/// corregirla (D-070), así que «MXM» no se acepta.
pub fn initial_currency_code(text: &str) -> Result<String, DomainError> {
    let code = text.trim().to_uppercase();
    check_code(&code)?;
    if is_currency_code(&code) {
        return Ok(code);
    }
    Err(DomainError::InvalidValue {
        field: "código de moneda", reason: format!("«{code}» no es una moneda vigente")
    })
}

/// Monedas usuales: código, nombre, símbolo, abreviatura y fracción. Solo son
/// textos propuestos al capturar; se pueden cambiar.
const KNOWN: [(&str, &str, &str, &str, &str); 3] = [
    ("MXN", "Pesos", "$", "M.N.", "centavos"),
    ("USD", "Dólares", "US$", "USD", "centavos"),
    ("EUR", "Euros", "€", "EUR", "céntimos"),
];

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

    /// Si `new` pone otra moneda en ese papel: el código que tenía y el nuevo.
    /// Poner, quitar o escribir distinto el mismo código no es sustituir.
    pub fn replaced(&self, new: &Self, role: CurrencyRole) -> Option<(String, String)> {
        let code = |s: &Self| s.get(role).map(|c| c.code.trim().to_uppercase());
        let (old, new) = (code(self)?, code(new)?);
        (old != new).then_some((old, new))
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
        if let Some(f) = &self.foreign
            && f.code == self.national.code
            && f.factor != self.national.factor
        {
            return Err(DomainError::InvalidValue {
                field: "tipo de cambio",
                reason: format!("la nacional y la extranjera son la misma moneda ({}) con dos factores", f.code),
            });
        }
        Ok(())
    }

    /// Monedas listas para guardarse desde una captura: códigos en mayúsculas y
    /// factor 1 en la que sea la misma que la de la obra (RN‑14).
    pub fn tidy(self) -> Self {
        let project = Currency { factor: Decimal::ONE, ..self.project.tidy() };
        let fix = |c: Currency| {
            let c = c.tidy();
            if c.code == project.code { Currency { factor: Decimal::ONE, ..c } } else { c }
        };
        let (national, foreign) = (fix(self.national), self.foreign.map(fix));
        Self { project, national, foreign }
    }

    /// Reglas de una captura, además de las de [`Self::check`]: código ISO 4217
    /// (tres letras) en las monedas que cambian respecto a `previous` o se agregan,
    /// y textos de un largo razonable. El código que ya tenía una obra de M1.1 se
    /// respeta: puede que un documento no deje corregirlo, y lo demás tiene que
    /// poder cambiarse (D-071).
    pub fn check_form(&self, previous: &Self) -> Result<(), DomainError> {
        self.check()?;
        for role in CurrencyRole::ALL {
            let Some(c) = self.get(role) else { continue };
            let stays = previous.get(role).is_some() && previous.replaced(self, role).is_none();
            if !stays {
                check_code(&c.code)?;
            }
            check_text("nombre de la moneda", &c.name, 0, 60)?;
            check_text("símbolo de la moneda", &c.symbol, 0, 8)?;
            check_text("abreviatura de la moneda", &c.abbreviation, 0, 12)?;
            check_text("fracción de la moneda", &c.fraction, 0, 40)?;
        }
        Ok(())
    }

    /// Con el nombre, símbolo, abreviatura y fracción usuales de cada moneda.
    pub fn described(self) -> Self {
        let d = |c: Currency| Currency::described(c.code, c.factor);
        Self { project: d(self.project), national: d(self.national), foreign: self.foreign.map(d) }
    }

    /// Monedas que corresponden a los datos financieros de M1.0/M1.1: obra y
    /// nacional son la moneda base; la secundaria pasa a extranjera con el
    /// factor invertido (`1 / tipo de cambio`, a 12 decimales), porque antes se
    /// capturaba «moneda base por unidad» (DP‑18).
    ///
    /// El segundo valor es `false` si había moneda secundaria pero su tipo de
    /// cambio no se puede invertir; en ese caso el factor queda en 1.
    ///
    /// `None` si no dicen su moneda: aquí no se supone ninguna (D-072).
    pub fn from_financial(f: &FinancialSettings) -> Option<(Self, bool)> {
        let base = Some(f.currency.trim()).filter(|b| !b.is_empty())?;
        let mut set = Self {
            project: Currency::new(base, Decimal::ONE),
            national: Currency::new(base, Decimal::ONE),
            foreign: None,
        };
        let Some(second) = f.secondary_currency.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
            return Some((set, true));
        };
        if second == base {
            set.foreign = Some(Currency::new(second, Decimal::ONE));
            return Some((set, true));
        }
        let factor = Decimal::ONE
            .checked_div(f.exchange_rate)
            .map(|v| v.round_dp_with_strategy(MAX_INPUT_DECIMALS as u32, RoundingStrategy::HalfAwayFromZero.into()))
            .filter(|v| *v > Decimal::ZERO && check_number("tipo de cambio", *v).is_ok());
        set.foreign = Some(Currency::new(second, factor.unwrap_or(Decimal::ONE)));
        Some((set, factor.is_some()))
    }
}

/// Fórmulas generales de costo: a lo más una por naturaleza y parte (RN‑22).
/// Aquí solo se guardan; su vocabulario y evaluación están en `neodapus-calc`.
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
    fn captured_currencies_are_tidied_and_validated() {
        let set =
            |code: &str, factor| CurrencySet { foreign: Some(Currency::new(code, factor)), ..CurrencySet::default() };
        let s = set(" usd ", dec!(0.05)).tidy();
        assert_eq!(s.foreign.as_ref().unwrap().code, "USD");
        s.check_form(&CurrencySet::default()).unwrap();
        // Misma moneda que la de la obra: factor 1, escriba lo que escriba.
        assert_eq!(set("mxn", dec!(7)).tidy().foreign.unwrap().factor, Decimal::ONE);
        for bad in ["", "US", "USDT", "U$D", "ÑÑÑ", "123"] {
            assert!(set(bad, dec!(0.05)).tidy().check_form(&CurrencySet::default()).is_err(), "{bad}");
        }
        // Las de M1.1 abren aunque el código no sea ISO.
        set("DOLARES", dec!(0.05)).check().unwrap();
        // Nacional y extranjera iguales, con dos factores: no se sabe cuál vale.
        let twice = CurrencySet {
            project: Currency::new("EUR", Decimal::ONE),
            national: Currency::new("USD", dec!(1.10)),
            foreign: Some(Currency::new("USD", dec!(1.20))),
        };
        assert!(twice.check().unwrap_err().to_string().contains("dos factores"));
        let long = CurrencySet { project: Currency { symbol: "x".repeat(9), ..s.project.clone() }, ..s };
        assert!(long.check_form(&long).is_err());
        // El código que ya estaba se respeta en su papel; en otro, es una captura.
        let old = set("DOLARES", dec!(0.05));
        set(" dolares ", dec!(0.06)).tidy().check_form(&old).unwrap();
        let moved = CurrencySet { national: Currency::new("DOLARES", dec!(0.05)), ..old.clone() };
        assert!(moved.check_form(&old).is_err());
    }

    #[test]
    fn amounts_show_the_symbol_of_their_currency() {
        let v = Money(dec!(1234.5));
        assert_eq!(Currency::new("MXN", Decimal::ONE).format(v, 2, RoundingStrategy::default()), "$1,234.50");
        assert_eq!(Currency::described("USD", dec!(0.05)).format(v, 2, RoundingStrategy::default()), "US$1,234.50");
        assert_eq!(Currency::new("CAD", dec!(0.07)).format(v, 2, RoundingStrategy::default()), "1,234.50 CAD");
        let own = Currency { symbol: "Dlls ".into(), ..Currency::new("USD", dec!(0.05)) };
        assert_eq!(own.format(v, 2, RoundingStrategy::default()), "Dlls1,234.50");
    }

    #[test]
    fn exchange_rate_of_previous_versions_is_inverted() {
        let mut f = FinancialSettings::default();
        assert_eq!(CurrencySet::from_financial(&f), Some((CurrencySet::default(), true)));
        f.secondary_currency = Some("USD".into());
        f.exchange_rate = dec!(18.5);
        let (s, ok) = CurrencySet::from_financial(&f).unwrap();
        assert!(ok);
        assert_eq!(s.foreign.as_ref().unwrap().factor, dec!(0.054054054054));
        s.check().unwrap();
        f.exchange_rate = Decimal::ZERO;
        let (s, ok) = CurrencySet::from_financial(&f).unwrap();
        assert!(!ok && s.foreign.unwrap().factor == Decimal::ONE);
        // Fuera de rango al invertir: tampoco se inventa un valor.
        f.exchange_rate = dec!(0.000000000001);
        assert!(!CurrencySet::from_financial(&f).unwrap().1);
        f.secondary_currency = Some("MXN".into());
        f.exchange_rate = dec!(3);
        let (s, ok) = CurrencySet::from_financial(&f).unwrap();
        assert!(ok && s.check().is_ok());
        // Sin moneda no se supone ninguna.
        for blank in ["", "  "] {
            f.currency = blank.into();
            assert_eq!(CurrencySet::from_financial(&f), None);
        }
        for (text, code) in [(" usd ", "USD"), ("Mxn", "MXN"), ("EUR", "EUR"), ("cad", "CAD")] {
            assert_eq!(initial_currency_code(text).unwrap(), code);
        }
        for bad in ["", "US", "PESOS", "U$D", "MXM", "XXX", "XTS", "XAU"] {
            assert!(initial_currency_code(bad).is_err(), "{bad}");
        }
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
