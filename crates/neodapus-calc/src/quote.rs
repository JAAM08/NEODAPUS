//! Precio sin IVA y precio comparable de un renglón de cotización (RN‑37, RN‑38).
//!
//! - **Neto** = precio original si no incluye IVA; si lo incluye,
//!   original × 100 / (100 + tasa).
//! - **Comparable** = neto / equivalencia, por unidad del recurso. La equivalencia son
//!   las unidades del recurso que trae una unidad cotizada: una caja de 100 m vale 100.
//!
//! Los dos salen del precio original y se redondean **una sola vez**, a 12 decimales y
//! con el criterio de la obra: el comparable no parte del neto ya redondeado.

use neodapus_domain::{MAX_INPUT_DECIMALS, Money, QuoteLine, RoundingStrategy, TaxMode};
use rust_decimal::Decimal;

/// Resultado de un renglón completo, en la moneda de su cotización.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuotedCost {
    pub net: Money,
    pub comparable: Money,
}

/// Por qué un renglón completo no da un precio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum QuoteError {
    #[error("la equivalencia debe ser mayor que cero")]
    Factor,
    #[error("con esa equivalencia el precio por unidad queda fuera de rango; revísela")]
    OutOfRange,
    #[error("con esa equivalencia el precio por unidad queda en cero; revísela")]
    Vanishes,
}

/// Calcula un renglón. `Ok(None)` si está incompleto: incluye IVA y no dice la tasa, que
/// nunca se supone.
pub fn quoted_cost(
    original: Money,
    mode: TaxMode,
    rate: Option<Decimal>,
    factor: Decimal,
    rounding: RoundingStrategy,
) -> Result<Option<QuotedCost>, QuoteError> {
    if factor <= Decimal::ZERO {
        return Err(QuoteError::Factor);
    }
    let net = match (mode, rate) {
        (TaxMode::Without, _) => original.0,
        (TaxMode::Included, None) => return Ok(None),
        (TaxMode::Included, Some(rate)) => {
            let hundred = Decimal::ONE_HUNDRED;
            original.0.checked_mul(hundred).and_then(|x| x.checked_div(hundred + rate)).ok_or(QuoteError::OutOfRange)?
        }
    };
    let round = |v: Decimal| {
        let m = Money(v).round(MAX_INPUT_DECIMALS as u32, rounding);
        if !m.in_range() {
            Err(QuoteError::OutOfRange)
        } else if m.is_zero() && !original.is_zero() {
            Err(QuoteError::Vanishes)
        } else {
            Ok(Money(m.0.normalize()))
        }
    };
    let comparable = net.checked_div(factor).ok_or(QuoteError::OutOfRange)?;
    Ok(Some(QuotedCost { net: round(net)?, comparable: round(comparable)? }))
}

/// `true` si los precios guardados en el renglón son los que le corresponden. La obra
/// pudo cambiar su redondeo después de capturarlo: vale el de cualquiera de los tres.
pub fn line_matches(l: &QuoteLine) -> bool {
    RoundingStrategy::ALL.into_iter().any(|r| {
        let stored = (l.net_price, l.comparable_price);
        match quoted_cost(l.original_price, l.tax_mode, l.tax_rate, l.unit_factor, r) {
            Ok(Some(c)) => stored == (Some(c.net), Some(c.comparable)),
            Ok(None) => stored == (None, None),
            Err(_) => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    const R: RoundingStrategy = RoundingStrategy::HalfAwayFromZero;

    fn cost(original: Decimal, rate: Option<Decimal>, factor: Decimal) -> Result<Option<QuotedCost>, QuoteError> {
        let mode = if rate.is_some() { TaxMode::Included } else { TaxMode::Without };
        quoted_cost(Money(original), mode, rate, factor, R)
    }

    /// El ejemplo del plan: tres proveedores del mismo cable.
    #[test]
    fn the_three_suppliers_of_the_plan() {
        for (original, rate, factor, net, comparable) in [
            (dec!(1160), Some(dec!(16)), dec!(100), dec!(1000), dec!(10)),
            (dec!(9.80), None, dec!(1), dec!(9.80), dec!(9.80)),
            (dec!(513), Some(dec!(8)), dec!(50), dec!(475), dec!(9.50)),
        ] {
            let c = cost(original, rate, factor).unwrap().unwrap();
            assert_eq!((c.net.0, c.comparable.0), (net, comparable));
        }
    }

    #[test]
    fn a_price_with_tax_and_no_rate_is_incomplete() {
        assert_eq!(quoted_cost(Money(dec!(116)), TaxMode::Included, None, dec!(1), R), Ok(None));
        let zero = quoted_cost(Money(dec!(116)), TaxMode::Included, Some(dec!(0)), dec!(1), R).unwrap().unwrap();
        assert_eq!(zero.net.0, dec!(116), "0 % es una tasa, no la falta de una");
    }

    /// Redondear el neto antes de dividir daría otra cifra final.
    #[test]
    fn the_comparable_is_rounded_once() {
        // 100 / 1.16 = 86.206896551724137931…; entre 0.001 pierde tres cifras si se redondea antes.
        let c = cost(dec!(100), Some(dec!(16)), dec!(0.001)).unwrap().unwrap();
        assert_eq!(c.net.0, dec!(86.206896551724));
        assert_eq!(c.comparable.0, dec!(86206.896551724138));
    }

    #[test]
    fn a_factor_that_breaks_the_price_is_refused() {
        assert_eq!(cost(dec!(1000), None, dec!(0)), Err(QuoteError::Factor));
        assert_eq!(cost(dec!(1000), None, dec!(-5)), Err(QuoteError::Factor));
        assert_eq!(cost(dec!(1000), None, dec!(0.000000001)), Err(QuoteError::OutOfRange));
        assert_eq!(cost(dec!(0.01), None, dec!(999999999999)), Err(QuoteError::Vanishes));
        assert_eq!(cost(dec!(0), None, dec!(100)).unwrap().unwrap().comparable.0, dec!(0), "un cero sí es cero");
        let top = dec!(999999999999.999999999999);
        assert_eq!(cost(top, None, dec!(1)).unwrap().unwrap().comparable.0, top);
        assert!(cost(top, Some(dec!(16)), dec!(1)).unwrap().is_some());
    }
}
