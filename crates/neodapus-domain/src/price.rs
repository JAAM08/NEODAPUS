//! Precio capturado e historial de precios (`docs/DISEÑO_M1.2.md` §5.3 y §8.1).
//!
//! El historial separa los **datos capturados** (lo que el usuario fija) de los
//! **parámetros vigentes** al registrar (su fotografía) y de los **resultados**
//! de ese momento. Solo se agregan registros; de uno existente solo cambia la
//! nota (RN‑18 a RN‑20).

use std::sync::Arc;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::check::check_number;
use crate::error::DomainError;
use crate::money::{MAX_INPUT_DECIMALS, Money, RoundingStrategy};
use crate::resource::ResourceId;

/// Versión del cálculo de los costos base y final. Se guarda en cada registro.
pub const CALC_VERSION: u32 = 1;

/// Datos capturados del precio de un recurso (RN‑16).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturedPrice {
    /// `C_N`: costo en moneda nacional.
    pub national: Option<Money>,
    /// `C_E`: costo en moneda extranjera.
    pub foreign: Option<Money>,
    pub date: NaiveDate,
}

impl CapturedPrice {
    pub fn check(&self) -> Result<(), DomainError> {
        for (field, v) in [("costo nacional", self.national), ("costo extranjero", self.foreign)] {
            if let Some(v) = v {
                check_number(field, v.0)?;
            }
        }
        if self.national.is_none() && self.foreign.is_none() {
            return Err(DomainError::InvalidValue { field: "precio", reason: "no tiene ningún costo".into() });
        }
        Ok(())
    }
}

/// De dónde salió la fórmula efectiva de una parte del costo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FormulaSource {
    /// Fórmula general de la naturaleza.
    General,
    /// Fórmula propia del recurso.
    Particular,
    /// Sin fórmula: la parte final es igual a la convertida.
    None,
}

impl FormulaSource {
    pub const ALL: [FormulaSource; 3] = [Self::General, Self::Particular, Self::None];
    pub fn key(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Particular => "particular",
            Self::None => "ninguna",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }
}

/// Partes capturadas ya convertidas a la moneda de la obra (`B_N` y `B_E`), sin
/// redondear. `None` = sin capturar: vale cero y su fórmula no se evalúa (RN‑14).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConvertedPrice {
    pub national: Option<Decimal>,
    pub foreign: Option<Decimal>,
}

/// Costos derivados de un precio con ciertos parámetros (RN‑15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostResult {
    /// Costo base `B`, en la moneda de la obra.
    pub base: Money,
    /// Costo final `F`, o el motivo por el que su fórmula falló.
    pub final_cost: Result<Money, String>,
}

/// Regla que calcula los costos de un precio. La de NEODAPUS vive en
/// `neodapus-calc` (`resource_cost`), que es quien interpreta las fórmulas; el
/// dominio la recibe para que ningún registro del historial se arme sin ella.
/// Es error solo si no hay costo base (sin él no hay nada que registrar).
pub type CostRule = fn(&PriceSnapshot, &CapturedPrice) -> Result<CostResult, DomainError>;

/// Con qué se calculan los costos: el redondeo de la obra y la regla.
#[derive(Clone, Copy, Debug)]
pub struct Costing {
    pub rounding: RoundingStrategy,
    pub rule: CostRule,
}

/// Fotografía de los parámetros con que se calculó un registro (RN‑18).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceSnapshot {
    pub currency_project: String,
    pub currency_national: String,
    pub currency_foreign: Option<String>,
    /// `TC_N` y `TC_E`: unidades de esa moneda por una de la obra.
    pub factor_national: Decimal,
    pub factor_foreign: Option<Decimal>,
    pub formula_national: String,
    pub formula_national_source: FormulaSource,
    pub formula_foreign: String,
    pub formula_foreign_source: FormulaSource,
    pub indices: [Option<Decimal>; 6],
    pub rounding: RoundingStrategy,
    pub calc_version: u32,
}

fn base_out_of_range() -> DomainError {
    DomainError::InvalidValue { field: "costo base", reason: "está fuera de rango al convertir".into() }
}

impl PriceSnapshot {
    /// `true` si ninguna parte lleva fórmula.
    pub fn is_plain(&self) -> bool {
        self.formula_national_source == FormulaSource::None && self.formula_foreign_source == FormulaSource::None
    }

    /// Paso 1 de RN‑15: cada parte capturada, **dividida** entre su factor, sin
    /// redondear.
    pub fn convert(&self, price: &CapturedPrice) -> Result<ConvertedPrice, DomainError> {
        let part = |cost: Option<Money>, factor: Option<Decimal>| {
            let Some(cost) = cost else { return Ok(None) };
            let factor = factor.ok_or_else(|| DomainError::InvalidValue {
                field: "costo extranjero",
                reason: "no hay moneda extranjera definida".into(),
            })?;
            // Factor 1: el valor queda tal cual (dividir quitaría los ceros a la derecha).
            if factor == Decimal::ONE {
                return Ok(Some(cost.0));
            }
            cost.0.checked_div(factor).map(Some).ok_or_else(base_out_of_range)
        };
        Ok(ConvertedPrice {
            national: part(price.national, Some(self.factor_national))?,
            foreign: part(price.foreign, self.factor_foreign)?,
        })
    }

    /// Costo base: `B = B_N + B_E`, con un solo redondeo a 12 decimales (RN‑15).
    pub fn base_cost(&self, price: &CapturedPrice) -> Result<Money, DomainError> {
        let c = self.convert(price)?;
        let (national, foreign) = (c.national.unwrap_or_default(), c.foreign.unwrap_or_default());
        let total = national.checked_add(foreign).ok_or_else(base_out_of_range)?;
        self.round_sum(total).ok_or_else(base_out_of_range)
    }

    /// Paso 4 de RN‑15: redondeo único de una suma a 12 decimales con el criterio
    /// de la obra. `None` si queda fuera de rango.
    pub fn round_sum(&self, total: Decimal) -> Option<Money> {
        let m = Money(total).round(MAX_INPUT_DECIMALS as u32, self.rounding);
        m.in_range().then_some(m)
    }

    fn check(&self) -> Result<(), DomainError> {
        check_number("tipo de cambio nacional del registro", self.factor_national)?;
        for v in self.indices.iter().flatten().chain(&self.factor_foreign) {
            check_number("parámetro del registro de precio", *v)?;
        }
        if self.factor_national.is_zero() || self.factor_foreign.is_some_and(|f| f.is_zero()) {
            return Err(DomainError::InvalidValue {
                field: "tipo de cambio del registro",
                reason: "debe ser mayor que cero".into(),
            });
        }
        for (text, source) in [
            (&self.formula_national, self.formula_national_source),
            (&self.formula_foreign, self.formula_foreign_source),
        ] {
            if text.is_empty() != (source == FormulaSource::None) {
                return Err(DomainError::InvalidValue {
                    field: "fórmula del registro de precio",
                    reason: "el texto y su origen no corresponden".into(),
                });
            }
        }
        Ok(())
    }
}

/// Qué operación produjo un registro del historial.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PriceChange {
    Created,
    Captured,
    Quote,
    Library,
    Pasted,
    Bulk,
    Migration,
    Correction,
    Undo,
    /// Se quitó el precio (RN‑18).
    Removed,
}

impl PriceChange {
    pub const ALL: [PriceChange; 10] = [
        Self::Created,
        Self::Captured,
        Self::Quote,
        Self::Library,
        Self::Pasted,
        Self::Bulk,
        Self::Migration,
        Self::Correction,
        Self::Undo,
        Self::Removed,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Created => "alta",
            Self::Captured => "captura",
            Self::Quote => "cotizacion",
            Self::Library => "biblioteca",
            Self::Pasted => "pegado",
            Self::Bulk => "edicion_masiva",
            Self::Migration => "migracion",
            Self::Correction => "correccion",
            Self::Undo => "deshacer",
            Self::Removed => "eliminacion",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }
    /// `true` si un registro sin precio puede tener este origen: se quitó, al
    /// deshacer regresó a no tener, o la ficha ya no lo tenía al abrir.
    pub fn allows_no_price(self) -> bool {
        matches!(self, Self::Removed | Self::Undo | Self::Correction)
    }
}

/// Precio de un registro: lo capturado y lo que resultó en ese momento.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedPrice {
    pub captured: CapturedPrice,
    /// Costo base de ese momento.
    pub base_cost: Money,
    /// Costo final de ese momento, o el motivo por el que su fórmula falló.
    pub final_cost: Result<Money, String>,
}

/// Registro del historial de precios.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceRecord {
    pub id: u64,
    pub resource: ResourceId,
    /// `None`: desde este registro el recurso no tiene precio.
    pub price: Option<RecordedPrice>,
    pub previous: Option<CapturedPrice>,
    pub snapshot: PriceSnapshot,
    pub recorded_at: DateTime<Utc>,
    pub origin: PriceChange,
    /// Renglón de cotización aplicado.
    pub quote_line: Option<u64>,
    pub note: String,
}

impl PriceRecord {
    /// Los datos capturados con que quedó el recurso; `None` si quedó sin precio.
    pub fn captured(&self) -> Option<CapturedPrice> {
        self.price.as_ref().map(|p| p.captured)
    }

    pub fn check(&self) -> Result<(), DomainError> {
        crate::budget::check_id("historial de precios", self.id)?;
        if let Some(p) = &self.previous {
            p.check()?;
        }
        self.snapshot.check()?;
        let fail = |reason: &str| Err(DomainError::InvalidValue { field: "registro de precio", reason: reason.into() });
        let Some(price) = &self.price else {
            return match self.origin.allows_no_price() {
                false => fail("no tiene precio y su origen no lo admite"),
                true if self.quote_line.is_some() => fail("no tiene precio y dice de qué cotización salió"),
                true => Ok(()),
            };
        };
        if self.origin == PriceChange::Removed {
            return fail("dice que el precio se quitó y tiene uno");
        }
        price.captured.check()?;
        check_number("costo base del registro", price.base_cost.0)?;
        match &price.final_cost {
            Ok(v) => check_number("costo final del registro", v.0),
            Err(e) if e.trim().is_empty() => Err(DomainError::InvalidValue {
                field: "error del registro de precio",
                reason: "no dice el motivo".into(),
            }),
            Err(_) => Ok(()),
        }
    }
}

/// Historial de un recurso, en orden de identificador. Solo se agrega.
///
/// Guardar copia la obra para compararla después: así las copias comparten los registros y
/// solo se copian los del recurso que cambia (D‑190).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<PriceRecord>", into = "Vec<PriceRecord>")]
pub struct PriceHistory(Arc<Vec<PriceRecord>>);

impl From<Vec<PriceRecord>> for PriceHistory {
    fn from(records: Vec<PriceRecord>) -> Self {
        Self(Arc::new(records))
    }
}

impl From<PriceHistory> for Vec<PriceRecord> {
    fn from(h: PriceHistory) -> Self {
        Arc::unwrap_or_clone(h.0)
    }
}

impl PriceHistory {
    pub fn records(&self) -> &[PriceRecord] {
        &self.0
    }

    pub fn last(&self) -> Option<&PriceRecord> {
        self.0.last()
    }

    /// Agrega un registro al final. Su identificador debe ser mayor que los demás.
    pub fn push(&mut self, r: PriceRecord) -> Result<(), DomainError> {
        r.check()?;
        if let Some(last) = self.last()
            && (r.id <= last.id || r.resource != last.resource)
        {
            return Err(DomainError::InvalidId { what: "historial de precios", id: r.id });
        }
        Arc::make_mut(&mut self.0).push(r);
        Ok(())
    }

    /// Quita los registros finales que todavía no llegan al archivo (RN‑20).
    pub(crate) fn truncate(&mut self, len: usize) {
        Arc::make_mut(&mut self.0).truncate(len);
    }

    /// Lo único que se puede cambiar de un registro (RN‑20).
    pub fn set_note(&mut self, id: u64, note: &str) -> Result<(), DomainError> {
        let at = self.0.iter().position(|r| r.id == id);
        let at = at.ok_or(DomainError::NotFound { what: "historial de precios", id })?;
        Arc::make_mut(&mut self.0)[at].note = note.to_string();
        Ok(())
    }

    /// RN‑19: compara **solo los datos capturados** del último registro con los
    /// de la ficha, como valores decimales y fechas. Nunca mira los resultados.
    pub fn matches(&self, current: Option<&CapturedPrice>) -> bool {
        self.last().and_then(PriceRecord::captured).as_ref() == current
    }

    /// `true` si el recurso ha tenido dos precios distintos o más (costos o fecha):
    /// eso es lo que protege el historial (RN‑44). Capturar un precio y quitarlo, o
    /// volver a poner el mismo, no cuenta como un cambio de precio. El trigger
    /// `resource_protect_delete` pregunta lo mismo.
    pub fn has_several_prices(&self) -> bool {
        let mut prices = self.0.iter().filter_map(PriceRecord::captured);
        let first = prices.next();
        prices.any(|p| Some(p) != first)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    pub(crate) fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn snapshot() -> PriceSnapshot {
        PriceSnapshot {
            currency_project: "EUR".into(),
            currency_national: "MXN".into(),
            currency_foreign: Some("USD".into()),
            factor_national: dec!(20),
            factor_foreign: Some(dec!(1.10)),
            formula_national: String::new(),
            formula_national_source: FormulaSource::None,
            formula_foreign: String::new(),
            formula_foreign_source: FormulaSource::None,
            indices: [None; 6],
            rounding: RoundingStrategy::HalfAwayFromZero,
            calc_version: CALC_VERSION,
        }
    }

    fn record(id: u64, national: Decimal, origin: PriceChange) -> PriceRecord {
        let captured = CapturedPrice { national: Some(Money(national)), foreign: None, date: date(2027, 1, 5) };
        PriceRecord {
            id,
            resource: ResourceId(1),
            price: Some(RecordedPrice {
                captured,
                base_cost: snapshot().base_cost(&captured).unwrap(),
                final_cost: Ok(Money(dec!(1))),
            }),
            previous: None,
            snapshot: snapshot(),
            recorded_at: DateTime::UNIX_EPOCH,
            origin,
            quote_line: None,
            note: String::new(),
        }
    }

    #[test]
    fn base_cost_divides_by_the_factor_and_rounds_once() {
        let p =
            CapturedPrice { national: Some(Money(dec!(1000))), foreign: Some(Money(dec!(55))), date: date(2027, 1, 1) };
        assert_eq!(snapshot().base_cost(&p).unwrap().0, dec!(100));
        // 1/3 + 1/3 = 0.666666666667 con un solo redondeo de la suma (no 0.666666666666).
        let s = PriceSnapshot { factor_national: dec!(3), factor_foreign: Some(dec!(3)), ..snapshot() };
        let one = Some(Money(dec!(1)));
        let p = CapturedPrice { national: one, foreign: one, date: p.date };
        assert_eq!(s.base_cost(&p).unwrap().0, dec!(0.666666666667));
        let s = PriceSnapshot { factor_foreign: None, ..snapshot() };
        assert!(s.base_cost(&p).is_err(), "costo extranjero sin moneda extranjera");
        let s = PriceSnapshot { factor_national: dec!(0.000000000001), ..snapshot() };
        assert!(s.base_cost(&p).is_err(), "fuera de rango");
    }

    #[test]
    fn history_only_grows_and_compares_captured_data() {
        let mut h = PriceHistory::default();
        assert!(h.matches(None) && !h.has_several_prices());
        h.push(record(3, dec!(10), PriceChange::Created)).unwrap();
        assert!(!h.has_several_prices());
        // Mismo valor con otra escritura: iguales. Los resultados no se comparan.
        let same = CapturedPrice { national: Some(Money(dec!(10.000))), foreign: None, date: date(2027, 1, 5) };
        assert!(h.matches(Some(&same)));
        for other in [
            CapturedPrice { national: Some(Money(dec!(10.01))), ..same },
            CapturedPrice { foreign: Some(Money::ZERO), ..same },
            CapturedPrice { date: date(2027, 1, 6), ..same },
        ] {
            assert!(!h.matches(Some(&other)));
        }
        assert!(!h.matches(None));
        assert!(h.push(record(3, dec!(11), PriceChange::Captured)).is_err(), "identificador repetido");
        h.push(record(4, dec!(11), PriceChange::Captured)).unwrap();
        assert!(h.has_several_prices());
        h.set_note(3, "revisado").unwrap();
        assert_eq!(h.records()[0].note, "revisado");
        assert!(h.set_note(9, "x").is_err());
        // Quitar el precio deja un registro sin él, que coincide con una ficha sin precio.
        h.push(PriceRecord { price: None, ..record(5, dec!(0), PriceChange::Removed) }).unwrap();
        assert!(h.matches(None) && !h.matches(Some(&same)) && h.has_several_prices());
    }

    /// La misma pregunta que contesta el archivo (D‑097): todos los decimales cuentan y
    /// la forma de escribir el número, no.
    #[test]
    fn prices_are_compared_with_all_their_decimals() {
        let several = |amounts: &[Decimal]| {
            let mut h = PriceHistory::default();
            for (i, a) in amounts.iter().enumerate() {
                h.push(record(i as u64 + 1, *a, PriceChange::Captured)).unwrap();
            }
            h.has_several_prices()
        };
        assert!(several(&[dec!(99999.123456789012), dec!(99999.123456789013)]));
        assert!(several(&[dec!(999999999999.000000000001), dec!(999999999999.000000000002)]));
        assert!(!several(&[dec!(10), dec!(10.0), dec!(10.00)]));
        assert!(!several(&[dec!(99999.123456789012)]));
    }

    /// Decisión de Antonio (D‑090): el mismo importe con otra fecha es otro precio.
    #[test]
    fn the_same_amount_on_another_date_is_another_price() {
        let price = |national, foreign, day| CapturedPrice { national, foreign, date: day };
        let (january, february) = (date(2026, 1, 1), date(2026, 2, 1));
        let (hundred, five) = (Some(Money(dec!(100.00))), Some(Money(dec!(5))));
        let several = |prices: &[Option<CapturedPrice>]| {
            let mut h = PriceHistory::default();
            for (i, p) in prices.iter().enumerate() {
                let origin = if p.is_some() { PriceChange::Captured } else { PriceChange::Removed };
                let r = record(i as u64 + 1, dec!(1), origin);
                let base = |p: &CapturedPrice| r.snapshot.base_cost(p).unwrap();
                let price = p.map(|captured| RecordedPrice {
                    base_cost: base(&captured),
                    captured,
                    ..r.price.clone().unwrap()
                });
                h.push(PriceRecord { price, ..r }).unwrap();
            }
            h.has_several_prices()
        };
        for (n, f) in [(hundred, None), (None, five), (hundred, five), (Some(Money::ZERO), None)] {
            let (first, later) = (Some(price(n, f, january)), Some(price(n, f, february)));
            assert!(several(&[first, later]), "{n:?} {f:?}");
            assert!(several(&[first, None, later]), "quitarlo entre uno y otro no lo oculta");
            assert!(several(&[first, later, first]), "volver a la primera fecha tampoco");
            assert!(!several(&[first]) && !several(&[first, None, first]) && !several(&[first, first]));
        }
        // El mismo número escrito con otros decimales, en la misma fecha, es el mismo precio.
        let written = |m| Some(price(Some(Money(m)), None, january));
        assert!(!several(&[written(dec!(100)), None, written(dec!(100.00))]));
    }

    #[test]
    fn invalid_records_are_rejected() {
        let ok = record(1, dec!(10), PriceChange::Created);
        ok.check().unwrap();
        assert!(PriceRecord { id: 0, ..ok.clone() }.check().is_err());
        let price = ok.price.clone().unwrap();
        let with = |p: RecordedPrice| PriceRecord { price: Some(p), ..ok.clone() }.check();
        assert!(with(RecordedPrice { final_cost: Err(" ".into()), ..price.clone() }).is_err());
        with(RecordedPrice { final_cost: Err("división entre cero".into()), ..price.clone() }).unwrap();
        let empty = CapturedPrice { national: None, ..price.captured };
        assert!(with(RecordedPrice { captured: empty, ..price }).is_err());
        // Solo quitar, deshacer o corregir dejan un registro sin precio; quitar, siempre.
        for origin in PriceChange::ALL {
            let r = PriceRecord { price: None, origin, ..ok.clone() };
            let allowed = matches!(origin, PriceChange::Removed | PriceChange::Undo | PriceChange::Correction);
            assert_eq!(r.check().is_ok(), allowed, "{origin:?}");
            assert_eq!(PriceRecord { origin, ..ok.clone() }.check().is_ok(), origin != PriceChange::Removed);
        }
        let s = PriceSnapshot { formula_national: "costo".into(), ..snapshot() };
        assert!(PriceRecord { snapshot: s, ..ok.clone() }.check().is_err(), "texto sin origen");
        let s = PriceSnapshot { factor_national: Decimal::ZERO, ..snapshot() };
        assert!(PriceRecord { snapshot: s, ..ok }.check().is_err());
    }

    #[test]
    fn keys_roundtrip() {
        for o in PriceChange::ALL {
            assert_eq!(PriceChange::from_key(o.key()), Some(o));
        }
        for s in FormulaSource::ALL {
            assert_eq!(FormulaSource::from_key(s.key()), Some(s));
        }
    }
}
