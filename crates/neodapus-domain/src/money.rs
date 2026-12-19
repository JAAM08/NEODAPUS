//! Tipos de valor numéricos: dinero, cantidades y porcentajes.
//!
//! Todos envuelven [`Decimal`] para garantizar aritmética decimal exacta.
//! El redondeo es explícito y lo decide una [`RoundingPolicy`]; los tipos
//! nunca redondean por su cuenta.

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};
use std::str::FromStr;

use rust_decimal::{Decimal, RoundingStrategy as DecStrategy};
use serde::{Deserialize, Serialize};

macro_rules! decimal_newtype {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Decimal);

        impl $name {
            pub const ZERO: Self = Self(Decimal::ZERO);
            pub fn new(value: Decimal) -> Self { Self(value) }
            pub fn value(self) -> Decimal { self.0 }
            pub fn is_zero(self) -> bool { self.0.is_zero() }
            pub fn is_negative(self) -> bool { self.0.is_sign_negative() && !self.0.is_zero() }
            /// Redondea a `decimals` cifras con la estrategia indicada.
            pub fn round(self, decimals: u32, strategy: RoundingStrategy) -> Self {
                Self(self.0.round_dp_with_strategy(decimals, strategy.into()))
            }
        }

        impl FromStr for $name {
            type Err = rust_decimal::Error;
            /// Acepta separador de miles con coma (`1,234.50`) y espacios.
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let clean: String = s.chars().filter(|c| !matches!(c, ',' | ' ' | '$' | '%')).collect();
                Decimal::from_str(&clean).map(Self)
            }
        }

        impl Add for $name { type Output = Self; fn add(self, o: Self) -> Self { Self(self.0 + o.0) } }
        impl Sub for $name { type Output = Self; fn sub(self, o: Self) -> Self { Self(self.0 - o.0) } }
        impl Neg for $name { type Output = Self; fn neg(self) -> Self { Self(-self.0) } }
        impl AddAssign for $name { fn add_assign(&mut self, o: Self) { self.0 += o.0; } }
        impl Sum for $name { fn sum<I: Iterator<Item = Self>>(it: I) -> Self { it.fold(Self::ZERO, |a, b| a + b) } }
        impl From<Decimal> for $name { fn from(d: Decimal) -> Self { Self(d) } }
    };
}

decimal_newtype!(
    /// Importe en la moneda de la obra.
    Money
);
decimal_newtype!(
    /// Cantidad de obra o de recurso, en la unidad que corresponda.
    Quantity
);
decimal_newtype!(
    /// Porcentaje expresado en puntos (16 = 16 %).
    Percent
);

impl Mul<Quantity> for Money {
    type Output = Money;
    fn mul(self, q: Quantity) -> Money {
        Money(self.0 * q.0)
    }
}

impl Percent {
    /// Fracción decimal equivalente (16 % → 0.16).
    pub fn as_fraction(self) -> Decimal {
        self.0 / Decimal::ONE_HUNDRED
    }
}

impl Money {
    /// Aplica un porcentaje al importe, sin redondear.
    pub fn percent(self, p: Percent) -> Money {
        Money(self.0 * p.as_fraction())
    }

    /// Formato contable mexicano: `$1,234,567.89` con `decimals` cifras.
    pub fn format(self, decimals: u32) -> String {
        format!("${}", group_thousands(self.0, decimals))
    }
}

impl Quantity {
    pub fn format(self, decimals: u32) -> String {
        group_thousands(self.0, decimals)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format(2))
    }
}

/// Agrupa miles con coma y fija `decimals` cifras (redondeo a la par solo para mostrar).
pub fn group_thousands(value: Decimal, decimals: u32) -> String {
    let rounded = value.round_dp_with_strategy(decimals, DecStrategy::MidpointAwayFromZero);
    let negative = rounded.is_sign_negative() && !rounded.is_zero();
    let abs = rounded.abs();
    let text = format!("{abs:.prec$}", prec = decimals as usize);
    let (int_part, frac_part) = match text.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (text.clone(), None),
    };
    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (i, ch) in int_part.chars().enumerate() {
        if i > 0 && (int_part.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    out.push_str(&grouped);
    if let Some(f) = frac_part {
        out.push('.');
        out.push_str(&f);
    }
    out
}

/// Estrategia de redondeo configurable por obra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoundingStrategy {
    /// Redondeo comercial: 0.5 se aleja de cero (criterio usual en presupuestos).
    #[default]
    HalfAwayFromZero,
    /// Redondeo bancario: 0.5 va al par.
    HalfEven,
    /// Truncar: descarta las cifras sobrantes.
    Truncate,
}

impl RoundingStrategy {
    pub const ALL: [RoundingStrategy; 3] = [Self::HalfAwayFromZero, Self::HalfEven, Self::Truncate];
    pub fn label(self) -> &'static str {
        match self {
            Self::HalfAwayFromZero => "Comercial (0.5 hacia arriba)",
            Self::HalfEven => "Bancario (0.5 al par)",
            Self::Truncate => "Truncar",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::HalfAwayFromZero => "half_away_from_zero",
            Self::HalfEven => "half_even",
            Self::Truncate => "truncate",
        }
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }
}

impl From<RoundingStrategy> for DecStrategy {
    fn from(s: RoundingStrategy) -> Self {
        match s {
            RoundingStrategy::HalfAwayFromZero => DecStrategy::MidpointAwayFromZero,
            RoundingStrategy::HalfEven => DecStrategy::MidpointNearestEven,
            RoundingStrategy::Truncate => DecStrategy::ToZero,
        }
    }
}

/// Política de decimales y redondeo de una obra.
///
/// Criterio propio (bitácora D-007): las cantidades y los precios unitarios
/// se redondean a sus decimales antes de multiplicar, y el importe resultante
/// se redondea a centavos. Así el reporte impreso cuadra renglón por renglón.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RoundingPolicy {
    pub quantity_decimals: u32,
    pub unit_price_decimals: u32,
    pub amount_decimals: u32,
    pub strategy: RoundingStrategy,
}

impl Default for RoundingPolicy {
    fn default() -> Self {
        Self {
            quantity_decimals: 3,
            unit_price_decimals: 2,
            amount_decimals: 2,
            strategy: RoundingStrategy::HalfAwayFromZero,
        }
    }
}

impl RoundingPolicy {
    /// Límite de decimales que acepta la configuración.
    pub const MAX_DECIMALS: u32 = 8;

    pub fn is_valid(&self) -> bool {
        [self.quantity_decimals, self.unit_price_decimals, self.amount_decimals]
            .iter()
            .all(|d| *d <= Self::MAX_DECIMALS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn money_times_quantity_is_exact() {
        let pu = Money(dec!(0.1));
        let q = Quantity(dec!(3));
        assert_eq!((pu * q).0, dec!(0.3));
    }

    #[test]
    fn parse_accepts_thousand_separators_and_currency() {
        assert_eq!("$1,234.50".parse::<Money>().unwrap().0, dec!(1234.50));
        assert_eq!("16 %".parse::<Percent>().unwrap().0, dec!(16));
        assert!("abc".parse::<Money>().is_err());
    }

    #[test]
    fn format_groups_thousands() {
        assert_eq!(Money(dec!(1234567.891)).format(2), "$1,234,567.89");
        assert_eq!(Money(dec!(-1000)).format(2), "$-1,000.00");
        assert_eq!(Quantity(dec!(12.5)).format(3), "12.500");
        assert_eq!(Money(dec!(999.995)).format(2), "$1,000.00");
        assert_eq!(group_thousands(dec!(100), 0), "100");
    }

    #[test]
    fn rounding_strategies() {
        let v = Money(dec!(2.345));
        assert_eq!(v.round(2, RoundingStrategy::HalfAwayFromZero).0, dec!(2.35));
        assert_eq!(v.round(2, RoundingStrategy::HalfEven).0, dec!(2.34));
        assert_eq!(v.round(2, RoundingStrategy::Truncate).0, dec!(2.34));
        assert_eq!(Money(dec!(-2.345)).round(2, RoundingStrategy::HalfAwayFromZero).0, dec!(-2.35));
    }

    #[test]
    fn strategy_keys_roundtrip() {
        for s in RoundingStrategy::ALL {
            assert_eq!(RoundingStrategy::from_key(s.key()), Some(s));
        }
    }

    #[test]
    fn percent_fraction() {
        assert_eq!(Money(dec!(100)).percent(Percent(dec!(16))).0, dec!(16));
    }
}
