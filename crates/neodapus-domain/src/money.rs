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

/// Error al leer un número capturado por el usuario o pegado de una hoja.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseNumberError {
    pub input: String,
    pub reason: &'static str,
}

impl fmt::Display for ParseNumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "«{}»: {}", self.input, self.reason)
    }
}

impl std::error::Error for ParseNumberError {}

/// Valor absoluto máximo (exclusivo) que admite un importe, cantidad o
/// porcentaje: un billón (10¹²). Con este tope, cantidad × precio cabe con
/// holgura en el rango de `Decimal` y los cálculos no se desbordan.
pub const MAX_ABS_VALUE: Decimal = Decimal::from_parts(3_567_587_328, 232, 0, false, 0);

/// Máximo de cifras decimales que se aceptan al capturar un número y al abrir
/// una obra.
pub const MAX_INPUT_DECIMALS: usize = 12;

/// `true` si el número no pasa de [`MAX_INPUT_DECIMALS`] cifras decimales
/// (cuentan también los ceros a la derecha que trae el valor guardado).
pub fn fits_decimals(value: Decimal) -> bool {
    value.scale() as usize <= MAX_INPUT_DECIMALS
}

/// Símbolo que admite cada tipo numérico al leerlo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Symbol {
    /// `$` al inicio (importes).
    Currency,
    /// Ningún símbolo (cantidades).
    Plain,
    /// `%` al final (porcentajes).
    Percent,
}

/// Lee un número con validación estricta. Admite signo, separador de miles
/// con coma solo en grupos de tres (`1,234,567.50`) y el símbolo propio de
/// cada tipo (`$` en importes, `%` en porcentajes). Rechaza todo lo demás en
/// vez de descartarlo, para que una captura mal escrita no se convierta en
/// otro valor sin aviso.
fn parse_strict(input: &str, symbol: Symbol) -> Result<Decimal, ParseNumberError> {
    let err = |reason| ParseNumberError { input: input.to_string(), reason };
    let mut s = input.trim();
    if s.is_empty() {
        return Err(err("está vacío"));
    }
    if symbol == Symbol::Percent
        && let Some(rest) = s.strip_suffix('%')
    {
        s = rest.trim_end();
    }
    // Prefijo: un signo menos y, en importes, un signo de pesos, en cualquier orden.
    let mut negative = false;
    let mut currency = false;
    loop {
        if let Some(rest) = s.strip_prefix('-') {
            if negative {
                return Err(err("tiene más de un signo"));
            }
            negative = true;
            s = rest.trim_start();
        } else if let Some(rest) = s.strip_prefix('$') {
            if symbol != Symbol::Currency {
                return Err(err("el signo $ solo se admite en importes"));
            }
            if currency {
                return Err(err("tiene más de un signo $"));
            }
            currency = true;
            s = rest.trim_start();
        } else {
            break;
        }
    }
    if s.contains('%') {
        return Err(err(if symbol == Symbol::Percent {
            "el signo % va solo al final"
        } else {
            "el signo % solo se admite en porcentajes"
        }));
    }
    if s.contains('$') {
        return Err(err("el signo $ va solo al inicio"));
    }
    let (int_part, frac_part) = match s.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (s, None),
    };
    if let Some(f) = frac_part
        && (f.is_empty() || !f.chars().all(|c| c.is_ascii_digit()))
    {
        return Err(err("los decimales deben ser solo dígitos"));
    }
    if frac_part.is_some_and(|f| f.len() > MAX_INPUT_DECIMALS) {
        return Err(err("tiene más de 12 decimales"));
    }
    if int_part.is_empty() && frac_part.is_none() {
        return Err(err("no tiene dígitos"));
    }
    if int_part.contains(',') {
        let groups: Vec<&str> = int_part.split(',').collect();
        let first_ok = (1..=3).contains(&groups[0].len());
        let rest_ok = groups[1..].iter().all(|g| g.len() == 3);
        if !first_ok || !rest_ok || groups.iter().any(|g| !g.chars().all(|c| c.is_ascii_digit())) {
            return Err(err("el separador de miles debe separar grupos de tres dígitos (1,234.50)"));
        }
    } else if !int_part.chars().all(|c| c.is_ascii_digit()) {
        return Err(err("contiene caracteres que no son número"));
    }
    let digits: String = int_part.chars().filter(|c| *c != ',').collect();
    let text = match frac_part {
        Some(f) => format!("{}{}.{f}", if negative { "-" } else { "" }, if digits.is_empty() { "0" } else { &digits }),
        None => format!("{}{digits}", if negative { "-" } else { "" }),
    };
    let value = Decimal::from_str(&text).map_err(|_| err("está fuera del rango que se puede guardar"))?;
    if value.abs() >= MAX_ABS_VALUE {
        return Err(err("es demasiado grande (debe ser menor que 1,000,000,000,000)"));
    }
    Ok(value)
}

macro_rules! decimal_newtype {
    ($(#[$m:meta])* $name:ident, $symbol:expr) => {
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
            /// `true` si el valor está dentro del rango que admite el programa
            /// (valor absoluto menor que [`MAX_ABS_VALUE`]).
            pub fn in_range(self) -> bool { self.0.abs() < MAX_ABS_VALUE }
            /// `true` si no pasa de [`MAX_INPUT_DECIMALS`] cifras decimales.
            pub fn fits_decimals(self) -> bool { fits_decimals(self.0) }
            /// Redondea a `decimals` cifras con la estrategia indicada.
            pub fn round(self, decimals: u32, strategy: RoundingStrategy) -> Self {
                Self(self.0.round_dp_with_strategy(decimals, strategy.into()))
            }
        }

        impl FromStr for $name {
            type Err = ParseNumberError;
            /// Lectura estricta; ver [`parse_strict`].
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                parse_strict(s, $symbol).map(Self)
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
    Money,
    Symbol::Currency
);
decimal_newtype!(
    /// Cantidad de obra o de recurso, en la unidad que corresponda.
    Quantity,
    Symbol::Plain
);
decimal_newtype!(
    /// Porcentaje expresado en puntos (16 = 16 %).
    Percent,
    Symbol::Percent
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

    /// Formato contable mexicano: `$1,234,567.89` con `decimals` cifras y el criterio de
    /// redondeo de la obra, para que lo que se ve sea lo que se calcula (RN‑15).
    pub fn format(self, decimals: u32, strategy: RoundingStrategy) -> String {
        format!("${}", group_thousands(self.0, decimals, strategy))
    }
}

impl Quantity {
    pub fn format(self, decimals: u32, strategy: RoundingStrategy) -> String {
        group_thousands(self.0, decimals, strategy)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format(2, RoundingStrategy::default()))
    }
}

/// Agrupa miles con coma y fija `decimals` cifras con ese criterio de redondeo.
pub fn group_thousands(value: Decimal, decimals: u32, strategy: RoundingStrategy) -> String {
    let rounded = value.round_dp_with_strategy(decimals, strategy.into());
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
    /// «Permitir la captura de unidad y cantidad en los agrupadores»: un
    /// agrupador con cantidad calcula su importe como un renglón de concepto,
    /// con precio unitario = suma de los importes de sus hijos (bitácora
    /// D-041). Va aquí porque es un parámetro de cálculo: viaja con las
    /// versiones del presupuesto y con «Importar parámetros».
    #[serde(default)]
    pub group_quantities: bool,
}

impl Default for RoundingPolicy {
    fn default() -> Self {
        Self {
            quantity_decimals: 3,
            unit_price_decimals: 2,
            amount_decimals: 2,
            strategy: RoundingStrategy::HalfAwayFromZero,
            group_quantities: false,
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
    fn parse_limits_size_and_decimals() {
        assert_eq!(MAX_ABS_VALUE, Decimal::from(1_000_000_000_000_i64));
        assert!("999,999,999,999.99".parse::<Money>().is_ok());
        assert!("-999999999999.999".parse::<Quantity>().is_ok());
        let e = "1,000,000,000,000".parse::<Money>().unwrap_err();
        assert!(e.reason.contains("demasiado grande"), "{e}");
        assert!("-1000000000000".parse::<Quantity>().is_err());
        assert!("99999999999999999999999999999999".parse::<Quantity>().is_err());
        assert!("0.123456789012".parse::<Quantity>().is_ok());
        let e = "0.1234567890123".parse::<Quantity>().unwrap_err();
        assert!(e.reason.contains("12 decimales"), "{e}");
        assert!(Money(MAX_ABS_VALUE - Decimal::ONE).in_range() && !Money(-MAX_ABS_VALUE).in_range());
    }

    #[test]
    fn parse_is_strict_per_type() {
        // Formatos válidos, incluidos los que produce el propio programa.
        assert_eq!("1,234,567.891".parse::<Quantity>().unwrap().0, dec!(1234567.891));
        assert_eq!("-$5".parse::<Money>().unwrap().0, dec!(-5));
        assert_eq!("$-1,000.00".parse::<Money>().unwrap().0, dec!(-1000.00));
        assert_eq!(
            Money(dec!(-1234.5)).format(2, RoundingStrategy::default()).parse::<Money>().unwrap().0,
            dec!(-1234.50)
        );
        assert_eq!(" 16 % ".parse::<Percent>().unwrap().0, dec!(16));
        assert_eq!("0.5".parse::<Quantity>().unwrap().0, dec!(0.5));
        assert_eq!(".5".parse::<Quantity>().unwrap().0, dec!(0.5));
        // Símbolos en el tipo equivocado.
        assert!("50%".parse::<Money>().is_err(), "un porcentaje no es un importe");
        assert!("50%".parse::<Quantity>().is_err());
        assert!("$5".parse::<Quantity>().is_err());
        assert!("$5".parse::<Percent>().is_err());
        // Separadores mal colocados y basura.
        for bad in
            ["1,2,3", "12,34", "1,2345", ",123", "1 234", "1.2.3", "5.", "--5", "$$5", "5$", "abc", "1e3", "", "  "]
        {
            assert!(bad.parse::<Money>().is_err(), "debió rechazar «{bad}»");
        }
        let e = "1,2,3".parse::<Money>().unwrap_err();
        assert!(e.to_string().contains("grupos de tres"), "{e}");
    }

    #[test]
    fn format_groups_thousands() {
        let usual = RoundingStrategy::default();
        assert_eq!(Money(dec!(1234567.891)).format(2, usual), "$1,234,567.89");
        assert_eq!(Money(dec!(-1000)).format(2, usual), "$-1,000.00");
        assert_eq!(Quantity(dec!(12.5)).format(3, usual), "12.500");
        assert_eq!(Money(dec!(999.995)).format(2, usual), "$1,000.00");
        assert_eq!(group_thousands(dec!(100), 0, usual), "100");
    }

    /// F-05: lo que se ve sigue el criterio de la obra, igual que lo que se calcula.
    #[test]
    fn the_format_follows_the_rounding_rule_of_the_project() {
        use RoundingStrategy::{HalfAwayFromZero, HalfEven, Truncate};
        for (value, rule, shown) in [
            (dec!(10.129), HalfAwayFromZero, "$10.13"),
            (dec!(10.129), HalfEven, "$10.13"),
            (dec!(10.129), Truncate, "$10.12"),
            (dec!(10.125), HalfAwayFromZero, "$10.13"),
            (dec!(10.125), HalfEven, "$10.12"),
            (dec!(10.125), Truncate, "$10.12"),
            (dec!(-0.009), Truncate, "$0.00"),
            (dec!(1999.999), Truncate, "$1,999.99"),
        ] {
            let m = Money(value);
            assert_eq!(m.format(2, rule), shown, "{value} {rule:?}");
            assert_eq!(m.round(2, rule).format(2, HalfAwayFromZero), shown, "lo mismo que el cálculo");
        }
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
