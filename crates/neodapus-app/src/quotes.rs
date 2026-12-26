//! Cotizaciones (RN‑35 a RN‑42): la captura como texto, el comparativo y la aplicación
//! de un precio cotizado al catálogo.
//!
//! Regla de todo el módulo: solo se usa lo que está completo y dicho. Lo que falta o es
//! dudoso no se supone; se explica y se pregunta.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_calc::{cost_steps, line_matches, quoted_cost};
use neodapus_domain::{
    CapturedPrice, Catalog, CostPart, DomainError, Entity, Money, Percent, PriceChange, Quantity, Quote, QuoteLine,
    Resource, ResourceId, RoundingStrategy, TaxMode, check_validity, quotable, same_unit,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::command::Command;
use crate::document::ProjectDocument;
use crate::error::AppError;
use crate::resources::{DATE_FORMAT, date_notice, parse_date};
use crate::suppliers::reason;
use crate::validation::{Issue, Severity};

// ---------------------------------------------------------------- estado

/// Si una cotización cuenta el día de hoy (RN‑40).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuoteStatus {
    Current,
    Expired,
    /// Su fecha todavía no llega.
    Future,
    Voided,
}

impl QuoteStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Current => "Vigente",
            Self::Expired => "Vencida",
            Self::Future => "Futura",
            Self::Voided => "Anulada",
        }
    }
}

pub fn quote_status(q: &Quote, today: NaiveDate) -> QuoteStatus {
    if q.voided {
        QuoteStatus::Voided
    } else if q.valid_until.is_some_and(|v| v < today) {
        QuoteStatus::Expired
    } else if q.date > today {
        QuoteStatus::Future
    } else {
        QuoteStatus::Current
    }
}

/// Si un renglón tiene un precio que se pueda comparar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineState {
    Ready(Money),
    /// Incluye IVA y no dice la tasa (RN‑38).
    Incomplete,
    /// El precio guardado no corresponde a los datos del renglón.
    Mismatch,
    /// Lo que dice ya no corresponde a la unidad del recurso, o al precio del historial
    /// que salió de él. Solo pasa si el archivo se cambió con otro programa.
    Outdated,
}

impl LineState {
    pub fn why_not(self) -> Option<&'static str> {
        match self {
            Self::Ready(_) => None,
            Self::Incomplete => Some("incluye IVA y falta la tasa"),
            Self::Mismatch => Some("su precio comparable no corresponde a sus datos; vuelva a capturarlo"),
            Self::Outdated => {
                Some("ya no corresponde a la unidad del recurso o al precio que salió de él; captúrelo otra vez")
            }
        }
    }
}

pub fn line_state(l: &QuoteLine) -> LineState {
    match l.comparable_price {
        _ if !line_matches(l) => LineState::Mismatch,
        Some(p) => LineState::Ready(p),
        None => LineState::Incomplete,
    }
}

/// Renglones que ya no dicen lo mismo que cuando se capturaron, y por qué: el archivo se
/// cambió con otro programa, o con una versión que no tiene los candados (M1.2.4).
pub fn outdated_lines(catalog: &Catalog) -> BTreeMap<u64, String> {
    let mut out = BTreeMap::new();
    let code = |id| catalog.resources.get(id).map_or("?", |r| r.code.as_str());
    for x in catalog.prices.all() {
        let Some(l) = x.quote_line.and_then(|l| catalog.quote_lines.get(l)) else { continue };
        let (Some(q), Some(r)) = (catalog.quotes.get(l.quote), catalog.resources.get(l.resource)) else { continue };
        // El renglón no guarda la unidad que tenía el recurso: solo la dice el texto que el
        // programa escribió al aplicarlo.
        let noted = generated_for(&x.note, l, &quote_code(catalog, q.currency)).filter(|u| !same_unit(u, &r.unit));
        let same = x.resource == l.resource
            && x.captured().is_some_and(|p| {
                let part = match q.currency {
                    CostPart::National => p.national,
                    CostPart::Foreign => p.foreign,
                };
                p.date == q.date && part == l.comparable_price
            });
        if let Some(u) = noted {
            out.insert(l.id, format!("«{}» se cotizó por «{u}» y ahora es por «{}»", r.code, r.unit));
        } else if !same {
            out.insert(
                l.id,
                format!("el precio de «{}» en el historial no es el que dice su renglón", code(x.resource)),
            );
        }
    }
    for l in catalog.quote_lines.all().iter().filter(|l| l.unit_factor != Decimal::ONE) {
        if let Some(r) = catalog.resources.get(l.resource).filter(|r| same_unit(&r.unit, &l.quoted_unit)) {
            let n = number_text(l.unit_factor);
            let why = format!(
                "«{}» se cotizó con 1 {} de {n}, y el recurso ahora es por «{}»",
                r.code, l.quoted_unit, r.unit
            );
            out.entry(l.id).or_insert(why);
        }
    }
    out
}

/// [`line_state`] de un renglón dentro de su obra. `outdated` sale de [`outdated_lines`].
pub fn state_in(l: &QuoteLine, outdated: &BTreeMap<u64, String>) -> LineState {
    match line_state(l) {
        LineState::Ready(_) if outdated.contains_key(&l.id) => LineState::Outdated,
        s => s,
    }
}

/// Pone en un renglón su precio neto y su comparable. Un renglón cuyos datos no cambian
/// conserva los que tiene, aunque la obra haya cambiado su redondeo.
pub(crate) fn priced(catalog: &Catalog, l: QuoteLine, rounding: RoundingStrategy) -> Result<QuoteLine, AppError> {
    let data = |l: &QuoteLine| (l.original_price, l.tax_mode, l.tax_rate, l.unit_factor);
    if let Some(old) = catalog.quote_lines.get(l.id).filter(|o| data(o) == data(&l) && line_matches(o)) {
        return Ok(QuoteLine { net_price: old.net_price, comparable_price: old.comparable_price, ..l });
    }
    // Lo que no es un número admitido lo dice el dominio, no la división.
    QuoteLine { net_price: None, comparable_price: None, ..l.clone() }.check()?;
    let c = quoted_cost(l.original_price, l.tax_mode, l.tax_rate, l.unit_factor, rounding)
        .map_err(|e| AppError::Invalid(e.to_string()))?;
    Ok(QuoteLine { net_price: c.map(|c| c.net), comparable_price: c.map(|c| c.comparable), ..l })
}

// ---------------------------------------------------------------- captura del encabezado

fn date_text(d: NaiveDate) -> String {
    d.format(DATE_FORMAT).to_string()
}

fn number_text(v: Decimal) -> String {
    v.normalize().to_string()
}

/// La tasa que casi siempre quiso decir quien escribió «0.16», una fracción, o «1.16», el
/// factor por el que se multiplica: 16.
fn meant_rate(v: Decimal) -> Option<Decimal> {
    let one = Decimal::ONE;
    let part = if v > one && v < one + one { v - one } else { v };
    (part > Decimal::ZERO && part < one).then(|| part * Decimal::ONE_HUNDRED)
}

/// Lee una tasa de IVA. Una de las de [`meant_rate`] es válida, pero casi siempre quiere
/// decir otra cosa: solo se acepta si ya se confirmó.
fn read_rate(text: &str, small_ok: bool) -> Result<Option<Decimal>, String> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let v = Percent::from_str(t).map_err(|e| format!("tasa de IVA: {}", e.reason))?.0;
    if v.is_sign_negative() && !v.is_zero() || v > Decimal::ONE_HUNDRED {
        return Err("tasa de IVA: debe estar entre 0 y 100 %".into());
    }
    if v.normalize().scale() > 4 {
        return Err("tasa de IVA: tiene más de 4 decimales".into());
    }
    if let Some(meant) = meant_rate(v).filter(|_| !small_ok) {
        let (v, meant) = (number_text(v), number_text(meant));
        return Err(format!("tasa de IVA: {t} quiere decir {v} %; si es {meant} %, escriba {meant}"));
    }
    Ok(Some(v.normalize()))
}

/// `true` si esa tasa es de las que se preguntan: 0.16 o 1.16.
pub fn is_small_rate(text: &str) -> bool {
    Percent::from_str(text.trim()).is_ok_and(|p| meant_rate(p.0).is_some())
}

/// Encabezado de una cotización en edición.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuoteForm {
    base: Option<Quote>,
    /// De cuál se copió, si es una copia.
    source: Option<u64>,
    pub supplier: Option<u64>,
    pub date: String,
    pub valid_until: String,
    pub folio: String,
    /// Sin elegir cuando la obra tiene dos monedas.
    pub currency: Option<CostPart>,
    /// Si los precios incluyen IVA. Empieza sin marcar.
    pub tax: Option<TaxMode>,
    pub rate: String,
    /// Se confirmó que una tasa como 0.16 o 1.16 % es la correcta.
    pub small_rate_ok: bool,
    pub notes: String,
}

impl QuoteForm {
    pub fn for_new(catalog: &Catalog, supplier: Option<u64>, today: NaiveDate) -> Self {
        let supplier = supplier.filter(|s| catalog.suppliers.get(*s).is_some_and(|s| s.active));
        Self {
            base: None,
            source: None,
            supplier,
            date: date_text(today),
            valid_until: String::new(),
            folio: String::new(),
            currency: catalog.currencies.foreign.is_none().then_some(CostPart::National),
            tax: None,
            rate: String::new(),
            small_rate_ok: false,
            notes: String::new(),
        }
    }

    pub fn for_edit(q: &Quote) -> Self {
        Self { base: Some(q.clone()), ..Self::from_quote(q) }
    }

    /// Una nueva con los datos de otra. Un proveedor inactivo no se copia.
    pub fn for_copy(catalog: &Catalog, q: &Quote) -> Self {
        let active = catalog.suppliers.get(q.supplier).is_some_and(|s| s.active);
        Self { supplier: active.then_some(q.supplier), source: Some(q.id), ..Self::from_quote(q) }
    }

    fn from_quote(q: &Quote) -> Self {
        let rate = q.default_tax_rate.map(number_text).unwrap_or_default();
        Self {
            base: None,
            source: None,
            supplier: Some(q.supplier),
            date: date_text(q.date),
            valid_until: q.valid_until.map(date_text).unwrap_or_default(),
            folio: q.folio.clone(),
            currency: Some(q.currency),
            tax: Some(q.default_tax_mode),
            small_rate_ok: is_small_rate(&rate),
            rate,
            notes: q.notes.clone(),
        }
    }

    /// Cotización que se edita.
    pub fn id(&self) -> Option<u64> {
        self.base.as_ref().map(|q| q.id)
    }

    pub fn is_touched(&self, start: &Self) -> bool {
        self != start
    }

    /// La cotización que resulta, o todo lo que falta o no se pudo leer.
    pub fn read(&self, catalog: &Catalog) -> Result<Quote, Vec<String>> {
        let mut bad = Vec::new();
        if self.supplier.is_none() {
            bad.push("proveedor: elija uno".to_string());
        }
        let mut date = |field: &str, text: &str| match parse_date(text) {
            Ok(d) => Some(d),
            Err(e) => {
                bad.push(format!("{field}: {e}"));
                None
            }
        };
        let day = date("fecha", &self.date);
        let until = if self.valid_until.trim().is_empty() { None } else { date("vigencia", &self.valid_until) };
        if self.currency.is_none() {
            bad.push("moneda: diga en cuál están los precios".to_string());
        }
        if self.tax.is_none() {
            bad.push("IVA: diga si los precios lo incluyen".to_string());
        }
        let rate = match self.tax {
            Some(TaxMode::Included) => read_rate(&self.rate, self.small_rate_ok).unwrap_or_else(|e| {
                bad.push(e);
                None
            }),
            _ => None,
        };
        let (Some(supplier), Some(date), Some(currency), Some(tax)) = (self.supplier, day, self.currency, self.tax)
        else {
            return Err(bad);
        };
        if !bad.is_empty() {
            return Err(bad);
        }
        let q = Quote {
            id: self.id().unwrap_or(0),
            supplier,
            date,
            valid_until: until,
            folio: self.folio.trim().to_string(),
            currency,
            default_tax_mode: tax,
            default_tax_rate: rate,
            voided: self.base.as_ref().is_some_and(|q| q.voided),
            notes: self.notes.trim_end().to_string(),
        };
        let p: Vec<String> = catalog.quote_problems(&q).iter().map(reason).collect();
        if p.is_empty() { Ok(q) } else { Err(p) }
    }

    /// Lo que conviene revisar antes de guardar y no lo impide.
    pub fn warnings(&self, catalog: &Catalog, today: NaiveDate) -> Vec<String> {
        let Ok(q) = self.read(catalog) else { return Vec::new() };
        let old = self.base.as_ref();
        let mut out = Vec::new();
        if old.is_none_or(|o| o.date != q.date)
            && let Some(why) = date_notice(q.date, today)
        {
            out.push(format!("la fecha ({}) {why}", date_text(q.date)));
        }
        if q.valid_until.is_some_and(|v| v < today) && old.is_none_or(|o| o.valid_until != q.valid_until) {
            out.push("la vigencia ya terminó: no contará para el precio más bajo".into());
        }
        if q.default_tax_mode == TaxMode::Included && q.default_tax_rate.is_none() {
            out.push("sin la tasa de IVA, sus renglones quedan incompletos y no se comparan ni se aplican".into());
        }
        let same = |x: &&Quote| {
            x.id != q.id && !x.voided && x.supplier == q.supplier && !q.folio.is_empty() && x.folio == q.folio
        };
        if let Some(x) = catalog.quotes.all().iter().find(same) {
            out.push(format!(
                "ya hay una cotización de ese proveedor con el folio {} ({})",
                x.folio,
                date_text(x.date)
            ));
        }
        out
    }

    /// Renglones cuyo importe se leería en otra moneda si se guarda este cambio.
    pub fn reinterpreted(&self, catalog: &Catalog) -> usize {
        let moved = |o: &Quote| self.currency.is_some_and(|c| c != o.currency);
        match (&self.base, self.source.and_then(|id| catalog.quotes.get(id))) {
            (Some(o), _) if moved(o) => catalog.lines_of(o.id).len(),
            (None, Some(o)) if moved(o) => copied_lines(catalog, o.id).0.len(),
            _ => 0,
        }
    }

    /// El comando que la deja así, con `lines` si es nueva; `None` si no cambió nada.
    pub fn command(
        &self,
        catalog: &Catalog,
        lines: Vec<QuoteLine>,
        keep_amounts: bool,
    ) -> Result<Option<Command>, Vec<String>> {
        let q = self.read(catalog)?;
        Ok(match &self.base {
            None => {
                // Sin decir de qué cotización vienen, sus precios se leen en la moneda de la nueva.
                let own = |l: QuoteLine| QuoteLine { quote: if keep_amounts { 0 } else { l.quote }, ..l };
                let lines = lines.into_iter().map(own).collect();
                Some(Command::AddQuote { quote: Box::new(q), lines })
            }
            Some(old) if *old == q => None,
            Some(_) => Some(Command::SetQuote { quote: Box::new(q), keep_amounts }),
        })
    }
}

/// Renglones de una cotización para copiarlos a otra, y los recursos que ya no se pueden
/// cotizar y se quedan fuera. Dicen de cuál vienen: en una de otra moneda no entran sin
/// confirmarlo.
pub fn copied_lines(catalog: &Catalog, quote: u64) -> (Vec<QuoteLine>, Vec<String>) {
    let (mut lines, mut out) = (Vec::new(), Vec::new());
    for l in catalog.lines_of(quote) {
        match catalog.resources.get(l.resource) {
            Some(r) if quotable(r).is_ok() => lines.push(QuoteLine { id: 0, ..l.clone() }),
            Some(r) => out.push(r.code.clone()),
            None => {}
        }
    }
    (lines, out)
}

// ---------------------------------------------------------------- captura de renglones

/// Dato de un renglón al que se refiere una observación.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineField {
    Resource,
    Description,
    Price,
    Unit,
    Factor,
    Tax,
    Rate,
}

/// Renglón en edición: todo es texto hasta que se acepta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineForm {
    /// 0 en uno nuevo.
    pub id: u64,
    pub resource: ResourceId,
    sort_index: u32,
    pub description: String,
    pub price: String,
    /// Unidad en que cotizó el proveedor.
    pub unit: String,
    /// Cuántas unidades del recurso trae una cotizada.
    pub factor: String,
    pub tax: Option<TaxMode>,
    pub rate: String,
    pub small_rate_ok: bool,
}

impl LineForm {
    /// Un renglón nuevo: con el tratamiento de IVA de su cotización y la unidad del
    /// recurso.
    pub fn for_new(r: &Resource, q: &Quote) -> Self {
        let rate = q.default_tax_rate.map(number_text).unwrap_or_default();
        Self {
            id: 0,
            resource: r.id,
            sort_index: 0,
            description: String::new(),
            price: String::new(),
            unit: r.unit.clone(),
            factor: String::new(),
            tax: Some(q.default_tax_mode),
            small_rate_ok: is_small_rate(&rate),
            rate,
        }
    }

    pub fn for_edit(l: &QuoteLine) -> Self {
        let rate = l.tax_rate.map(number_text).unwrap_or_default();
        Self {
            id: l.id,
            resource: l.resource,
            sort_index: l.sort_index,
            description: l.supplier_description.clone(),
            price: number_text(l.original_price.0),
            unit: l.quoted_unit.clone(),
            factor: number_text(l.unit_factor),
            tax: Some(l.tax_mode),
            small_rate_ok: is_small_rate(&rate),
            rate,
        }
    }

    /// `true` si se cotiza en la misma unidad del recurso: entonces no hay equivalencia
    /// que escribir.
    pub fn same_unit(&self, catalog: &Catalog) -> bool {
        catalog.resources.get(self.resource).is_some_and(|r| same_unit(&r.unit, &self.unit))
    }

    /// El renglón que resulta, con sus precios, o todo lo que falta o no se pudo leer.
    pub fn read(&self, catalog: &Catalog, rounding: RoundingStrategy) -> Result<QuoteLine, Vec<(LineField, String)>> {
        use LineField as F;
        let mut bad: Vec<(LineField, String)> = Vec::new();
        let Some(r) = catalog.resources.get(self.resource) else {
            return Err(vec![(F::Resource, "el recurso ya no existe".into())]);
        };
        let price = match Money::from_str(&self.price) {
            _ if self.price.trim().is_empty() => Err("capture el precio que dio el proveedor".to_string()),
            Ok(m) if m.is_negative() => Err("no puede ser negativo".into()),
            Ok(m) => Ok(m),
            Err(e) => Err(e.reason.to_string()),
        };
        let price = price.map_err(|e| bad.push((F::Price, e))).ok();
        let unit = self.unit.trim();
        if unit.is_empty() {
            bad.push((F::Unit, "diga en qué unidad cotizó".into()));
        }
        let same = same_unit(&r.unit, unit);
        let factor = match Quantity::from_str(&self.factor) {
            // Con la misma unidad la equivalencia no se enseña, y lo que quedó escrito no cuenta.
            _ if same || (self.factor.trim().is_empty() && unit.is_empty()) => Ok(Decimal::ONE),
            _ if self.factor.trim().is_empty() => Err(format!("escriba cuántos {} trae 1 {unit}", r.unit)),
            Ok(q) if q.0 <= Decimal::ZERO => Err("debe ser mayor que cero".into()),
            Ok(q) => Ok(q.0.normalize()),
            Err(e) => Err(e.reason.to_string()),
        };
        let factor = factor.map_err(|e| bad.push((F::Factor, e))).ok();
        if self.tax.is_none() {
            bad.push((F::Tax, "diga si el precio incluye IVA".into()));
        }
        let rate = match self.tax {
            Some(TaxMode::Included) => {
                read_rate(&self.rate, self.small_rate_ok).map_err(|e| bad.push((F::Rate, e))).unwrap_or(None)
            }
            _ => None,
        };
        let (Some(price), Some(factor), Some(tax), true) = (price, factor, self.tax, bad.is_empty()) else {
            return Err(bad);
        };
        let l = QuoteLine {
            id: self.id,
            quote: catalog.quote_lines.get(self.id).map_or(0, |l| l.quote),
            resource: self.resource,
            sort_index: self.sort_index,
            supplier_description: self.description.trim().to_string(),
            quoted_unit: unit.to_string(),
            original_price: price,
            tax_mode: tax,
            tax_rate: rate,
            unit_factor: factor,
            net_price: None,
            comparable_price: None,
        };
        if let Some(e) = catalog.quote_line_problems(&l).into_iter().next() {
            let field = match &e {
                DomainError::InvalidValue { field: "descripción del proveedor", .. } => F::Description,
                DomainError::InvalidValue { field: "unidad cotizada", .. } => F::Unit,
                DomainError::InvalidValue { field: "precio cotizado", .. } => F::Price,
                DomainError::InvalidValue { field: "tasa de IVA", .. } => F::Rate,
                DomainError::InvalidValue { field: "recurso", .. } => F::Resource,
                _ => F::Factor,
            };
            return Err(vec![(field, reason(&e))]);
        }
        priced(catalog, l, rounding).map_err(|e| vec![(F::Factor, e.to_string())])
    }

    /// Cómo se entendió lo escrito, con los precios de esa moneda.
    pub fn summary(&self, catalog: &Catalog, currency: CostPart, rounding: RoundingStrategy) -> Option<String> {
        let l = self.read(catalog, rounding).ok()?;
        let r = catalog.resources.get(l.resource)?;
        Some(line_summary(&l, &r.unit, &quote_code(catalog, currency), rounding))
    }
}

/// Importe con los decimales que hagan falta para no esconder ninguno, mínimo dos.
pub fn exact_money(m: Money, rounding: RoundingStrategy) -> String {
    m.format(m.0.normalize().scale().max(2), rounding)
}

/// Cómo se capturó un renglón: «IVA incluido, 16 %», «sin IVA» o «IVA incluido, falta la
/// tasa».
pub fn tax_label(mode: TaxMode, rate: Option<Decimal>) -> String {
    match (mode, rate) {
        (TaxMode::Without, _) => "sin IVA".into(),
        (TaxMode::Included, Some(r)) => format!("IVA incluido, {} %", number_text(r)),
        (TaxMode::Included, None) => "IVA incluido, falta la tasa".into(),
    }
}

/// Las palabras entre las que un resumen dice el precio por unidad del recurso.
/// [`generated_for`] las busca solo en el texto que escribió el programa.
const QUEDA: &str = ": queda en ";
const WITHOUT_TAX: &str = " sin IVA";
/// Con lo que empieza la nota de un precio aplicado.
const APPLIED: &str = "Precio comparable sin IVA. Cotización de ";

/// «$1,160.00 USD por caja (IVA incluido, 16 %), 1 caja trae 100 m: queda en $10.00 USD por
/// m sin IVA». `code` es la moneda de su cotización.
pub fn line_summary(l: &QuoteLine, unit: &str, code: &str, rounding: RoundingStrategy) -> String {
    let left = format!(
        "{} {code} por {} ({})",
        exact_money(l.original_price, rounding),
        l.quoted_unit,
        tax_label(l.tax_mode, l.tax_rate)
    );
    let trae = if same_unit(unit, &l.quoted_unit) && l.unit_factor == Decimal::ONE {
        String::new()
    } else {
        format!(
            ", 1 {} trae {} {unit}",
            l.quoted_unit,
            Quantity(l.unit_factor).format(l.unit_factor.normalize().scale(), rounding)
        )
    };
    match line_state(l) {
        LineState::Ready(p) => {
            format!("{left}{trae}{QUEDA}{} {code} por {unit}{WITHOUT_TAX}", exact_money(p, rounding))
        }
        s => format!("{left}{trae}: {}", s.why_not().unwrap_or_default()),
    }
}

// ---------------------------------------------------------------- comparativo

/// El código de la moneda en que está una cotización.
pub fn quote_code(catalog: &Catalog, currency: CostPart) -> String {
    let (national, foreign) = catalog.currency_codes();
    match currency {
        CostPart::National => national,
        CostPart::Foreign => foreign.unwrap_or_default(),
    }
}

/// Un precio comparable en la moneda de la obra, con los tipos de cambio de hoy y sin
/// redondear.
fn in_project(catalog: &Catalog, p: Money, currency: CostPart) -> Option<Decimal> {
    let set = &catalog.currencies;
    let factor = match currency {
        CostPart::National => Some(set.national.factor),
        CostPart::Foreign => set.foreign.as_ref().map(|f| f.factor),
    };
    factor.and_then(|f| p.0.checked_div(f))
}

/// Diferencia de un precio contra el costo de hoy, en puntos porcentuales.
fn change(now: Option<Money>, price: Option<Decimal>) -> Option<Decimal> {
    let now = now.filter(|m| !m.is_zero())?.0;
    price?.checked_sub(now)?.checked_div(now)?.checked_mul(Decimal::ONE_HUNDRED)
}

fn base_today(doc: &ProjectDocument, r: &Resource) -> Option<Money> {
    let snapshot = doc.catalog.price_snapshot(r, doc.info.rounding.strategy);
    r.price.and_then(|p| snapshot.base_cost(&p).ok())
}

/// Diferencia de un renglón contra el costo de hoy de su recurso (§7.5), como en el
/// comparativo. `None` si no hay contra qué comparar.
pub fn line_change(doc: &ProjectDocument, q: &Quote, l: &QuoteLine, state: LineState) -> Option<Decimal> {
    let LineState::Ready(p) = state else { return None };
    let r = doc.catalog.resources.get(l.resource)?;
    change(base_today(doc, r), in_project(&doc.catalog, p, q.currency))
}

/// Qué otra cotización del mismo proveedor hace dudar de una oferta. Si la oferta cuenta,
/// no se elige sola: decide el usuario (RN‑40b). Al aplicar cualquiera, se avisa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// Tiene una más nueva que sí cuenta, de esa fecha.
    Replaced(NaiveDate),
    /// El mismo proveedor tiene una más nueva que no cuenta: su fecha y el motivo.
    Newer(NaiveDate, &'static str),
    /// El mismo proveedor tiene otra de la misma fecha para este recurso.
    SameDay,
}

impl Doubt {
    /// Lo que cabe junto al precio.
    pub fn short(&self) -> String {
        match self {
            Self::Replaced(_) => "hay una más nueva".into(),
            Self::Newer(_, why) => format!("hay una más nueva: {why}"),
            Self::SameDay => "hay otra del mismo día".into(),
        }
    }

    pub fn text(&self) -> String {
        match self {
            Self::Replaced(date) => format!("este proveedor tiene una más nueva, del {}", date_text(*date)),
            Self::Newer(date, why) => {
                format!("este proveedor tiene una más nueva, del {}, que no cuenta: {why}", date_text(*date))
            }
            Self::SameDay => "este proveedor tiene otra cotización de la misma fecha para este recurso".into(),
        }
    }
}

/// Lo que ofrece un renglón para un recurso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub line: u64,
    pub quote: u64,
    pub supplier: u64,
    pub date: NaiveDate,
    pub currency: CostPart,
    pub status: QuoteStatus,
    pub state: LineState,
    /// En la moneda de la obra, con los tipos de cambio vigentes y sin redondear.
    pub in_project: Option<Decimal>,
    /// Hay una más nueva del mismo proveedor que también cuenta.
    pub superseded: bool,
    /// Cuenta, pero no se elige sola.
    pub doubt: Option<Doubt>,
    /// Su proveedor está inactivo. Se ve, pero no cuenta si no se incluye (RN‑40c).
    pub inactive: bool,
    /// El usuario la incluyó en este comparativo. El proveedor sigue inactivo.
    pub included: bool,
}

impl Offer {
    /// «Cómo se calculó», y por qué no cuenta si no cuenta. El motivo se escribe tal cual (Q‑31).
    pub fn explained(&self, how: String) -> String {
        match self.why_not() {
            Some(why) => format!("{how}. No cuenta: {why}"),
            None => how,
        }
    }

    /// El precio en la moneda de la obra con las cifras que se enseñan. Dos que se ven
    /// iguales empatan, aunque el tipo de cambio escrito al revés los separe en la décima
    /// cifra (Q‑27). Solo sirve para comparar: lo que se aplica es el precio completo.
    pub fn shown(&self) -> Option<Decimal> {
        self.in_project.map(|v| v.round_dp(4))
    }

    /// `true` si entra al precio más bajo: vigente, completa, mayor que cero, la última de
    /// ese proveedor (RN‑38 a RN‑40) y de un proveedor activo o incluida a mano (RN‑40c).
    pub fn counts(&self) -> bool {
        self.is_live() && !self.superseded && !self.left_out()
    }

    /// Es de un proveedor inactivo y nadie la ha incluido en este comparativo.
    pub fn left_out(&self) -> bool {
        self.inactive && !self.included
    }

    /// Se puede elegir a mano: tiene un precio y no está fuera por su proveedor.
    pub fn can_pick(&self) -> bool {
        self.state.why_not().is_none() && !self.left_out()
    }

    /// Se puede incluir a mano.
    pub fn can_include(&self) -> bool {
        self.state.why_not().is_none() && self.left_out()
    }

    fn is_live(&self) -> bool {
        self.status == QuoteStatus::Current
            && matches!(self.state, LineState::Ready(p) if !p.is_zero())
            && self.in_project.is_some()
    }

    /// Por qué no cuenta, para decirlo junto al precio.
    pub fn why_not(&self) -> Option<&'static str> {
        match (self.status, self.state) {
            (QuoteStatus::Voided, _) => Some("anulada"),
            (_, LineState::Incomplete) => Some("incompleta: falta la tasa de IVA"),
            (_, LineState::Mismatch) => Some("no cuadra: vuelva a capturarla"),
            (_, LineState::Outdated) => Some("ya no corresponde a la unidad o al historial"),
            (QuoteStatus::Expired, _) => Some("vencida"),
            (QuoteStatus::Future, _) => Some("su fecha todavía no llega"),
            (_, LineState::Ready(p)) if p.is_zero() => Some("precio en cero"),
            _ if self.in_project.is_none() => Some("no se puede convertir a la moneda de la obra"),
            _ if self.left_out() => Some("proveedor inactivo, sin incluir"),
            _ if self.superseded => Some("hay una más reciente del mismo proveedor"),
            _ => None,
        }
    }
}

/// Un recurso del comparativo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareRow {
    pub resource: ResourceId,
    /// Costo base que tiene hoy, en la moneda de la obra.
    pub current: Option<Money>,
    /// Por proveedor, la mejor primero: las que cuentan de menor a mayor y luego las
    /// demás, de la más nueva a la más vieja.
    pub offers: Vec<Offer>,
    /// Renglones con el precio más bajo. Más de uno es un empate. Vacío si alguno de
    /// ellos tiene una duda: entonces están en `to_decide`.
    pub lowest: Vec<u64>,
    /// Los del precio más bajo, si no se puede señalar sin que decida el usuario (RN‑40b).
    pub to_decide: Vec<u64>,
    /// Las ofertas están en monedas distintas (RN‑39).
    pub mixed: bool,
}

impl CompareRow {
    /// Diferencia de una oferta contra el costo de hoy, en puntos porcentuales.
    pub fn change(&self, o: &Offer) -> Option<Decimal> {
        change(self.current, o.in_project)
    }
}

/// El renglón de cotización elegido para cada recurso, y cuáles eligió el botón.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picks {
    lines: BTreeMap<ResourceId, u64>,
    by_button: BTreeSet<ResourceId>,
}

impl Picks {
    pub fn lines(&self) -> &BTreeMap<ResourceId, u64> {
        &self.lines
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Lo elige el usuario; si ya estaba elegido, lo quita.
    pub fn toggle(&mut self, resource: ResourceId, line: u64) {
        self.by_button.remove(&resource);
        if self.lines.get(&resource) == Some(&line) {
            self.lines.remove(&resource);
        } else {
            self.lines.insert(resource, line);
        }
    }

    /// Suelta los renglones que ya no salen en el comparativo y los de un proveedor que se
    /// desactivó. Devuelve cuántos de estos: hay que decirlo.
    pub fn keep_offered(&mut self, table: &Comparison) -> usize {
        let mut left_out = 0;
        self.lines.retain(|id, line| {
            let mut offers = table.rows.iter().filter(|r| r.resource == *id).flat_map(|r| &r.offers);
            let Some(o) = offers.find(|o| o.line == *line) else { return false };
            left_out += usize::from(o.left_out());
            !o.left_out()
        });
        self.by_button.retain(|id| self.lines.contains_key(id));
        left_out
    }

    /// «Elegir los más bajos» de los recursos que se ven. Suelta lo que el botón eligió
    /// antes y ya no es el más bajo sin duda; lo que eligió el usuario no se toca.
    /// Devuelve cuántos recursos le toca decidir.
    pub fn choose_lowest(&mut self, table: &Comparison, shown: &BTreeSet<ResourceId>) -> usize {
        let mut left = 0;
        for r in &table.rows {
            let mine = self.lines.contains_key(&r.resource) && !self.by_button.contains(&r.resource);
            let had = self.by_button.remove(&r.resource) && self.lines.remove(&r.resource).is_some();
            if mine || !(had || shown.contains(&r.resource)) {
                continue;
            }
            match r.lowest[..] {
                [one] => {
                    self.lines.insert(r.resource, one);
                    self.by_button.insert(r.resource);
                }
                _ => left += usize::from(had || r.lowest.len() > 1 || !r.to_decide.is_empty()),
            }
        }
        left
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    /// Proveedores con alguna oferta, por nombre.
    pub suppliers: Vec<u64>,
    pub rows: Vec<CompareRow>,
}

/// La otra cotización del mismo proveedor que hay que mirar antes de usar esta: una más
/// nueva, que cuente o no, u otra del mismo día. Las anuladas no están aquí: anular la
/// que sobra quita la duda.
fn rival(o: &Offer, offers: &[Offer]) -> Option<Doubt> {
    let others = || offers.iter().filter(|x| x.supplier == o.supplier && x.line != o.line);
    let newer =
        |live: bool| others().filter(|x| x.date > o.date && x.is_live() == live).max_by_key(|x| (x.date, x.line));
    if let Some(x) = newer(true) {
        return Some(Doubt::Replaced(x.date));
    }
    match newer(false).and_then(|x| Some((x.date, x.why_not()?))) {
        Some((date, why)) => Some(Doubt::Newer(date, why)),
        None => others().any(|x| x.date == o.date).then_some(Doubt::SameDay),
    }
}

/// Lo que se ofrece hoy para esos recursos, sin las anuladas.
fn offers_for(
    doc: &ProjectDocument,
    wanted: &BTreeSet<ResourceId>,
    today: NaiveDate,
    outdated: &BTreeMap<u64, String>,
    included: &BTreeSet<u64>,
) -> BTreeMap<ResourceId, Vec<Offer>> {
    let c = &doc.catalog;
    let mut by_resource: BTreeMap<ResourceId, Vec<Offer>> = BTreeMap::new();
    for l in c.quote_lines.all().iter().filter(|l| wanted.contains(&l.resource)) {
        let Some(q) = c.quotes.get(l.quote).filter(|q| !q.voided) else { continue };
        let state = state_in(l, outdated);
        let in_project = match state {
            LineState::Ready(p) => in_project(c, p, q.currency),
            _ => None,
        };
        by_resource.entry(l.resource).or_default().push(Offer {
            line: l.id,
            quote: q.id,
            supplier: q.supplier,
            date: q.date,
            currency: q.currency,
            status: quote_status(q, today),
            state,
            in_project,
            superseded: false,
            doubt: None,
            inactive: supplier_inactive(c, q),
            included: included.contains(&q.id),
        });
    }
    by_resource
}

/// `true` si el proveedor de esa cotización está inactivo hoy.
pub fn supplier_inactive(catalog: &Catalog, q: &Quote) -> bool {
    catalog.suppliers.get(q.supplier).is_some_and(|s| !s.active)
}

/// Compara lo que cotizó cada proveedor para esos recursos. Los que no tienen ninguna
/// cotización salen sin ofertas. Las anuladas no salen. Las de un proveedor inactivo salen
/// y no cuentan.
pub fn compare(doc: &ProjectDocument, ids: &[ResourceId], today: NaiveDate) -> Comparison {
    compare_with(doc, ids, today, &BTreeSet::new())
}

/// [`compare`], con las cotizaciones de proveedores inactivos que el usuario incluyó. No
/// cambia nada en la obra: `included` es del comparativo y no se guarda (RN‑40c).
pub fn compare_with(
    doc: &ProjectDocument,
    ids: &[ResourceId],
    today: NaiveDate,
    included: &BTreeSet<u64>,
) -> Comparison {
    let c = &doc.catalog;
    let mut by_resource = offers_for(doc, &ids.iter().copied().collect(), today, &outdated_lines(c), included);
    let mut suppliers = BTreeSet::new();
    let rows = ids
        .iter()
        .filter_map(|id| c.resources.get(*id))
        .map(|r| {
            let mut offers = by_resource.remove(&r.id).unwrap_or_default();
            // La última cotización de cada proveedor sustituye a las anteriores.
            let mut last: BTreeMap<u64, NaiveDate> = BTreeMap::new();
            for o in offers.iter().filter(|o| o.is_live()) {
                let d = last.entry(o.supplier).or_insert(o.date);
                *d = (*d).max(o.date);
            }
            for o in &mut offers {
                o.superseded = o.is_live() && last.get(&o.supplier).is_some_and(|d| *d > o.date);
                suppliers.insert(o.supplier);
            }
            let doubts: Vec<_> = offers.iter().map(|o| rival(o, &offers).filter(|_| o.counts())).collect();
            for (o, d) in offers.iter_mut().zip(doubts) {
                o.doubt = d;
            }
            offers.sort_by(|a, b| {
                let key = |o: &Offer| (!o.counts(), o.counts().then_some(o.in_project).flatten());
                key(a).cmp(&key(b)).then(b.date.cmp(&a.date)).then(b.line.cmp(&a.line))
            });
            let min = offers.iter().filter(|o| o.counts()).filter_map(Offer::shown).min();
            let best = || offers.iter().filter(|o| o.counts() && o.shown() == min);
            let sure = best().all(|o| o.doubt.is_none());
            let (lowest, to_decide) = match best().map(|o| o.line).collect() {
                lines if sure => (lines, Vec::new()),
                lines => (Vec::new(), lines),
            };
            let live: BTreeSet<_> = offers.iter().filter(|o| o.counts()).map(|o| o.currency.key()).collect();
            CompareRow { resource: r.id, current: base_today(doc, r), offers, lowest, to_decide, mixed: live.len() > 1 }
        })
        .collect();
    let mut suppliers: Vec<u64> = suppliers.into_iter().collect();
    let name = |id: &u64| c.suppliers.get(*id).map(|s| s.name.clone()).unwrap_or_default();
    suppliers.sort_by(|a, b| neodapus_domain::text::natural_cmp(&name(a), &name(b)));
    Comparison { suppliers, rows }
}

// ---------------------------------------------------------------- aplicar

/// Qué hacer con la parte del costo que está en la otra moneda (RN‑41).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OtherPart {
    /// Se queda y se suma, como hasta ahora.
    Keep,
    /// Se quita: queda vacía, no en cero.
    Clear,
}

/// Un precio cotizado que pasa al catálogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuoteApply {
    pub line: u64,
    /// Obligatorio si el recurso ya tiene costo en la otra moneda.
    pub other: Option<OtherPart>,
    /// Lo que se vio antes de aceptar: el precio que tenía y el que queda. Si ya no es
    /// eso, no se aplica.
    pub before: Option<CapturedPrice>,
    pub after: CapturedPrice,
    /// Se aceptaron los avisos (vencida, más vieja que el precio actual, en cero…).
    pub accepted: bool,
    /// Lo demás que decía la vista previa ([`ApplyRow::seen`]).
    pub seen: String,
}

/// Vista previa de aplicar un renglón.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyRow {
    pub line: u64,
    pub resource: ResourceId,
    pub quote: u64,
    /// Proveedor, fecha y folio de la cotización.
    pub source: String,
    pub currency: CostPart,
    pub before: Option<CapturedPrice>,
    /// `None` mientras haya algo que lo impida o por contestar.
    pub after: Option<CapturedPrice>,
    /// Costo final en la moneda de la obra, antes y después.
    pub final_before: Option<Result<Money, String>>,
    pub final_after: Option<Result<Money, String>>,
    /// Costo que ya tiene en la otra moneda.
    pub other: Option<Money>,
    pub choice: Option<OtherPart>,
    /// Por qué no se puede aplicar.
    pub problem: Option<String>,
    /// Se puede, si se acepta.
    pub warnings: Vec<String>,
    /// Ya tiene ese precio con esa fecha: no se agrega nada al historial.
    pub unchanged: bool,
}

impl ApplyRow {
    /// Falta decir qué hacer con la otra parte del costo.
    pub fn asks(&self) -> bool {
        self.problem.is_none() && self.other.is_some() && self.choice.is_none()
    }

    pub fn item(&self, accepted: bool) -> Option<QuoteApply> {
        let after = self.after.filter(|_| self.problem.is_none())?;
        let seen = self.seen();
        Some(QuoteApply { line: self.line, other: self.choice, before: self.before, after, accepted, seen })
    }

    /// De quién es el precio, el costo final que daría y los avisos. Si al aceptar ya no es
    /// lo mismo (cambió el tipo de cambio, el proveedor o la vigencia), no se aplica.
    pub fn seen(&self) -> String {
        let cost = match &self.final_after {
            None => "-".into(),
            Some(Ok(m)) => m.0.normalize().to_string(),
            Some(Err(e)) => e.clone(),
        };
        format!("{} | {cost} | {}", self.source, self.warnings.join("; "))
    }
}

fn other_part(p: Option<CapturedPrice>, currency: CostPart) -> Option<Money> {
    p.and_then(|p| match currency {
        CostPart::National => p.foreign,
        CostPart::Foreign => p.national,
    })
}

/// Diferencia desde la que se pide revisar la equivalencia: diez veces más o menos.
const BIG_JUMP: Decimal = Decimal::TEN;

/// El aviso de que `new` es diez veces mayor o menor que `old`, o más. Un cero no se compara:
/// tiene su propio aviso.
fn jump(old: Decimal, new: Decimal, what: &str, review: &str) -> Option<String> {
    if old.is_zero() || new.is_zero() {
        return None;
    }
    let times = if new > old { new.checked_div(old) } else { old.checked_div(new) };
    times.is_none_or(|t| t >= BIG_JUMP).then(|| {
        let n = times.map_or("muchas".into(), |t| number_text(t.round_dp(1)));
        let how = if new > old { "más alto" } else { "más bajo" };
        format!("es {n} veces {how} que {what}; revise {review}")
    })
}

/// Qué pasaría al aplicar esos renglones hoy, uno por uno. No cambia nada. Es la misma
/// cuenta que hace el comando.
pub fn preview_apply(doc: &ProjectDocument, picks: &[(u64, Option<OtherPart>)], today: NaiveDate) -> Vec<ApplyRow> {
    let c = &doc.catalog;
    let mut times: BTreeMap<ResourceId, usize> = BTreeMap::new();
    for l in picks.iter().filter_map(|(l, _)| c.quote_lines.get(*l)) {
        *times.entry(l.resource).or_default() += 1;
    }
    let outdated = outdated_lines(c);
    let offers = offers_for(doc, &times.keys().copied().collect(), today, &outdated, &BTreeSet::new());
    picks
        .iter()
        .filter_map(|(id, choice)| {
            let l = c.quote_lines.get(*id)?;
            let (q, r) = (c.quotes.get(l.quote)?, c.resources.get(l.resource)?);
            let mut row = apply_row(doc, l, q, r, *choice, today, state_in(l, &outdated));
            // Se elija como se elija y desde donde se aplique (RN‑40b).
            let offers = offers.get(&l.resource).map_or(&[][..], Vec::as_slice);
            let doubt = offers.iter().find(|o| o.line == l.id).and_then(|o| rival(o, offers));
            row.warnings.extend(doubt.filter(|_| row.problem.is_none()).map(|d| d.text()));
            if times[&l.resource] > 1 {
                row.after = None;
                row.problem = Some(format!("hay {} precios para «{}»; elija uno", times[&l.resource], r.code));
            }
            Some(row)
        })
        .collect()
}

fn apply_row(
    doc: &ProjectDocument,
    l: &QuoteLine,
    q: &Quote,
    r: &Resource,
    choice: Option<OtherPart>,
    today: NaiveDate,
    state: LineState,
) -> ApplyRow {
    let c = &doc.catalog;
    let other = other_part(r.price, q.currency);
    let mut row = ApplyRow {
        line: l.id,
        resource: r.id,
        quote: q.id,
        source: c.quote_label(q),
        currency: q.currency,
        before: r.price,
        after: None,
        final_before: None,
        final_after: None,
        other,
        choice: choice.filter(|_| other.is_some()),
        problem: None,
        warnings: Vec::new(),
        unchanged: false,
    };
    let final_cost = |price: Option<CapturedPrice>| {
        let snapshot = c.price_snapshot(r, doc.info.rounding.strategy);
        price.map(|p| cost_steps(&snapshot, &p).map_err(|e| e.to_string()).and_then(|s| s.result.final_cost))
    };
    row.final_before = final_cost(r.price);
    let price = match state {
        LineState::Ready(p) => p,
        s => {
            row.problem = Some(format!("el renglón {}", s.why_not().unwrap_or_default()));
            return row;
        }
    };
    let status = quote_status(q, today);
    row.problem = if status == QuoteStatus::Voided {
        Some("la cotización está anulada".into())
    } else if q.currency == CostPart::Foreign && c.currencies.foreign.is_none() {
        Some("la obra no tiene moneda extranjera definida".into())
    } else if r.status == neodapus_domain::ResourceStatus::Merged {
        Some(format!("«{}» está homologado; no se le cambia el precio", r.code))
    } else if r.percent_base.is_some() {
        Some(format!("«{}» es porcentual y no tiene costo propio", r.code))
    } else {
        None
    };
    if row.problem.is_some() {
        return row;
    }
    // Desde donde se aplique: el proveedor sigue inactivo aunque se haya incluido (RN‑40c).
    if let Some(s) = c.suppliers.get(q.supplier).filter(|s| !s.active) {
        row.warnings.push(format!("el proveedor «{}» está inactivo", s.name));
    }
    match status {
        QuoteStatus::Expired => {
            row.warnings.push(format!("la cotización venció el {}", q.valid_until.map(date_text).unwrap_or_default()))
        }
        QuoteStatus::Future => {
            row.warnings.push(format!("la fecha de la cotización ({}) todavía no llega", date_text(q.date)))
        }
        _ => {}
    }
    if price.is_zero() {
        row.warnings.push("el precio cotizado es cero".into());
    }
    if r.status == neodapus_domain::ResourceStatus::Inactive {
        row.warnings.push(format!("«{}» está inactivo", r.code));
    }
    let same = |p: CapturedPrice| match q.currency {
        CostPart::National => p.national,
        CostPart::Foreign => p.foreign,
    };
    let mut jumped = false;
    if let Some(p) = r.price {
        if p.date > q.date {
            row.warnings.push(format!(
                "es más vieja que el precio actual: {} contra {}",
                date_text(q.date),
                date_text(p.date)
            ));
        }
        let review = "la unidad y la equivalencia";
        let part = same(p).and_then(|old| jump(old.0, price.0, "el precio actual", review));
        jumped = part.is_some();
        row.warnings.extend(part);
    }
    if other.is_some() && row.choice.is_none() {
        return row;
    }
    let kept = other.filter(|_| row.choice == Some(OtherPart::Keep));
    let (national, foreign) = match q.currency {
        CostPart::National => (Some(price), kept),
        CostPart::Foreign => (kept, Some(price)),
    };
    let after = CapturedPrice { national, foreign, date: q.date };
    row.final_after = final_cost(Some(after));
    let snapshot = c.price_snapshot(r, doc.info.rounding.strategy);
    let base = match snapshot.base_cost(&after) {
        Ok(b) => b,
        Err(e) => {
            row.problem = Some(e.to_string());
            return row;
        }
    };
    // El costo completo en la moneda de la obra: un precio en pesos capturado en dólares no
    // tiene contra qué compararse en su propia parte (Q‑25). Un solo aviso por el mismo salto.
    if !jumped && let Some(Ok(old)) = r.price.map(|p| snapshot.base_cost(&p)) {
        let review = "la moneda de la cotización, la unidad y la equivalencia";
        row.warnings.extend(jump(old.0, base.0, "el costo actual en la moneda de la obra", review));
    }
    // La fórmula del recurso no admite el precio nuevo (Q‑26).
    if let Some(Err(e)) = &row.final_after
        && !matches!(row.final_before, Some(Err(_)))
    {
        row.warnings.push(format!("el costo final queda con error: {e}"));
    }
    row.unchanged = r.price == Some(after);
    row.after = Some(after);
    row
}

/// La nota que queda en el historial: que es el precio sin IVA y de dónde salió (RN‑41).
fn applied_note(catalog: &Catalog, l: &QuoteLine, q: &Quote, unit: &str, rounding: RoundingStrategy) -> String {
    format!(
        "{APPLIED}{}. {}",
        catalog.quote_label(q),
        line_summary(l, unit, &quote_code(catalog, q.currency), rounding)
    )
}

/// La unidad del recurso para la que el programa escribió esa nota con [`applied_note`].
///
/// La nota es texto del usuario y nunca es un dato: aquí solo sirve de comprobante si es,
/// letra por letra, la que se generó con los datos guardados de ese renglón (precio, unidad
/// cotizada, IVA, equivalencia y moneda). El nombre del proveedor no se compara, porque se
/// puede corregir después. A una nota escrita o cambiada a mano no se le lee nada (Q‑21).
fn generated_for<'a>(note: &'a str, l: &QuoteLine, code: &str) -> Option<&'a str> {
    // Un resumen lleva todas las cifras: el criterio de redondeo no lo cambia.
    let rounding = RoundingStrategy::default();
    let said = note.strip_prefix(APPLIED)?.strip_suffix(WITHOUT_TAX)?;
    let price = match line_state(l) {
        LineState::Ready(p) => format!("{QUEDA}{} {code} por ", exact_money(p, rounding)),
        _ => return None,
    };
    let (_, unit) = said.rsplit_once(&price)?;
    note.ends_with(&format!(". {}", line_summary(l, unit, code, rounding))).then_some(unit)
}

/// Cómo se deshace lo aplicado, los recursos que cambiaron y lo que hay que decir.
pub(crate) type Applied = (Vec<Command>, Vec<ResourceId>, Vec<String>);

/// Pasa los precios al catálogo, todos o ninguno. Vuelve a hacer la cuenta de la vista
/// previa: si algo cambió desde que se vio, no aplica nada y lo dice.
pub(crate) fn apply(
    doc: &mut ProjectDocument,
    items: Vec<QuoteApply>,
    today: NaiveDate,
    at: DateTime<Utc>,
) -> Result<Applied, AppError> {
    let invalid = |m: String| AppError::Invalid(m);
    if items.is_empty() {
        return Err(invalid("no hay precios que aplicar".into()));
    }
    let picks: Vec<(u64, Option<OtherPart>)> = items.iter().map(|i| (i.line, i.other)).collect();
    let rows = preview_apply(doc, &picks, today);
    let rounding = doc.info.rounding.strategy;
    if rows.len() != items.len() {
        return Err(invalid("un renglón ya no existe; vuelva a abrir la vista previa".into()));
    }
    let code = |doc: &ProjectDocument, id| doc.catalog.resources.get(id).map(|r| r.code.clone()).unwrap_or_default();
    for (row, item) in rows.iter().zip(&items) {
        let code = code(doc, row.resource);
        if let Some(why) = &row.problem {
            return Err(invalid(format!("«{code}»: {why}")));
        }
        if row.asks() {
            return Err(invalid(format!("«{code}» ya tiene costo en la otra moneda: diga si se queda o se quita")));
        }
        if (row.before, row.after) != (item.before, Some(item.after)) || row.seen() != item.seen {
            return Err(invalid(format!(
                "«{code}», su cotización o los tipos de cambio cambiaron desde que se abrió la vista previa; revísela otra vez"
            )));
        }
        if !row.warnings.is_empty() && !item.accepted {
            return Err(invalid(format!("«{code}»: {}; hace falta aceptarlo", row.warnings.join("; "))));
        }
    }
    let (mut undo, mut touched, mut notices) = (Vec::new(), Vec::new(), Vec::new());
    for row in rows {
        let r = doc.catalog.resources.get(row.resource).cloned().expect("sale en la vista previa");
        if row.unchanged {
            notices.push(format!("«{}» ya tenía ese precio con esa fecha; no cambió.", r.code));
            continue;
        }
        let l = doc.catalog.quote_lines.get(row.line).expect("sale en la vista previa");
        let q = doc.catalog.quotes.get(row.quote).expect("sale en la vista previa");
        let note = applied_note(&doc.catalog, l, q, &r.unit, rounding);
        let r = Resource { price: row.after, ..r };
        match crate::command::set_resource_from(doc, r, PriceChange::Quote, at, Some(row.line), &note) {
            Ok(inverse) => {
                undo.push(inverse);
                touched.push(row.resource);
            }
            Err(e) => {
                for c in undo.into_iter().rev() {
                    let _ = c.apply(doc);
                }
                return Err(e);
            }
        }
    }
    undo.reverse();
    Ok((undo, touched, notices))
}

/// Recursos cuyo precio de hoy salió de esa cotización: al anularla lo conservan.
pub fn still_priced_by(catalog: &Catalog, quote: u64) -> Vec<ResourceId> {
    let lines: BTreeSet<u64> = catalog.lines_of(quote).iter().map(|l| l.id).collect();
    let from_here = |r: &&Resource| {
        r.price.is_some()
            && catalog
                .prices
                .of(r.id)
                .and_then(|h| h.last())
                .is_some_and(|x| x.captured() == r.price && x.quote_line.is_some_and(|l| lines.contains(&l)))
    };
    catalog.resources.all().iter().filter(from_here).map(|r| r.id).collect()
}

// ---------------------------------------------------------------- revisión

/// Lo que conviene corregir en las cotizaciones de una obra.
pub fn quote_issues(catalog: &Catalog) -> Vec<Issue> {
    let mut out = Vec::new();
    let mut add = |severity, message| out.push(Issue { severity, node: None, message });
    let outdated = outdated_lines(catalog);
    let mut lines: BTreeMap<u64, (usize, usize, Vec<&str>)> = BTreeMap::new();
    for l in catalog.quote_lines.all() {
        let n = lines.entry(l.quote).or_default();
        match state_in(l, &outdated) {
            LineState::Incomplete => n.0 += 1,
            LineState::Mismatch => n.1 += 1,
            LineState::Outdated => n.2.push(&outdated[&l.id]),
            LineState::Ready(_) => {}
        }
    }
    for q in catalog.quotes.all().iter().filter(|q| !q.voided) {
        let label = catalog.quote_label(q);
        let (incomplete, wrong, outdated) = lines.remove(&q.id).unwrap_or_default();
        if let Some(first) = outdated.first() {
            let more = if outdated.len() > 1 { format!(" y {} más", outdated.len() - 1) } else { String::new() };
            add(
                Severity::Error,
                format!(
                    "Cotización de {label}: {first}{more}. No se compara ni se aplica; anúlela y capture otra. El archivo se cambió con otro programa o con una versión anterior."
                ),
            );
        }
        if wrong > 0 {
            add(
                Severity::Error,
                format!(
                    "Cotización de {label}: {wrong} renglón(es) con un precio que no corresponde a sus datos; no se comparan ni se aplican."
                ),
            );
        }
        if incomplete > 0 {
            add(
                Severity::Warning,
                format!("Cotización de {label}: {incomplete} renglón(es) incompletos, falta la tasa de IVA."),
            );
        }
        if check_validity(q).is_err() {
            add(Severity::Warning, format!("Cotización de {label}: la vigencia es anterior a su fecha."));
        }
        if q.currency == CostPart::Foreign && catalog.currencies.foreign.is_none() {
            add(Severity::Error, format!("Cotización de {label}: está en moneda extranjera y la obra no tiene."));
        }
    }
    out
}

/// Última revisión antes de escribir en el archivo: lo que un precio guardado cita no
/// cambió, un recurso cotizado conserva su unidad y lo nuevo cuadra. `base` es lo que
/// tiene el archivo.
pub fn check_saved(base: &Catalog, doc: &Catalog) -> Result<(), String> {
    let applied = base.applied_lines();
    for id in &applied {
        let (Some(o), Some(n)) = (base.quote_lines.get(*id), doc.quote_lines.get(*id)) else {
            return Err("falta un renglón de cotización del que salió un precio del historial".into());
        };
        let code = base.resources.get(o.resource).map_or("?", |r| r.code.as_str());
        if (QuoteLine { sort_index: n.sort_index, ..o.clone() }) != *n {
            return Err(format!("el renglón de cotización de «{code}» ya se aplicó y no se modifica"));
        }
        let (Some(a), Some(b)) = (base.quotes.get(o.quote), doc.quotes.get(o.quote)) else {
            return Err(format!("falta la cotización de la que salió un precio de «{code}»"));
        };
        if (a.date, a.supplier, a.currency) != (b.date, b.supplier, b.currency) {
            return Err(format!(
                "de la cotización de {} ya salió un precio: su fecha, proveedor y moneda no cambian",
                base.quote_label(a)
            ));
        }
    }
    for l in doc.quote_lines.all() {
        let old = base.quote_lines.get(l.id);
        if old == Some(l) {
            if let (Some(a), Some(b)) = (base.resources.get(l.resource), doc.resources.get(l.resource))
                && !same_unit(&a.unit, &b.unit)
            {
                return Err(format!("«{}» tiene cotizaciones por «{}»; su unidad no cambia", b.code, a.unit));
            }
            continue;
        }
        if line_state(l) == LineState::Mismatch {
            let code = doc.resources.get(l.resource).map_or("?", |r| r.code.as_str());
            return Err(format!("el precio comparable de «{code}» no corresponde a los datos de su renglón"));
        }
    }
    // La que ya venía mal en el archivo se avisa, pero no impide guardar lo demás.
    let dates = |q: &Quote| (q.date, q.valid_until);
    for q in doc.quotes.all().iter().filter(|q| base.quotes.get(q.id).is_none_or(|o| dates(o) != dates(q))) {
        check_validity(q).map_err(|e| format!("cotización de {}: {e}", doc.quote_label(q)))?;
    }
    Ok(())
}
