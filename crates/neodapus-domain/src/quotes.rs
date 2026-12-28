//! Proveedores y cotizaciones dentro del catálogo (RN‑34 a RN‑42): qué se puede
//! capturar, qué queda fijo cuando un precio ya se aplicó y cómo se deshace.
//!
//! Un renglón está **aplicado** si algún registro del historial de precios dice que
//! salió de él. Desde ese momento lo que dice no cambia, porque es la explicación de
//! ese precio; lo mismo la fecha, el proveedor y la moneda de su cotización.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::attachments::{Attachment, AttachmentOwner};
use crate::catalog::{Catalog, ResourceState};
use crate::check::{check_line, check_number, check_text};
use crate::currency::{CostPart, CurrencyRole};
use crate::error::DomainError;
use crate::form::MAX_NOTE_CHARS;
use crate::norm::norm_v1;
use crate::purchasing::{Quote, QuoteLine, Supplier, TaxMode};
use crate::resource::{Resource, ResourceId, ResourceStatus};
use crate::table::Entity;

/// Largo máximo de los datos de una línea de proveedores y cotizaciones.
pub const MAX_PURCHASING_CHARS: usize = 120;
/// Largo máximo de la descripción del proveedor en un renglón.
pub const MAX_SUPPLIER_DESCRIPTION: usize = 2000;
/// Largo máximo de la unidad cotizada.
pub const MAX_QUOTED_UNIT: usize = 30;

/// Una cotización completa en un momento: con esto se deshace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuoteState {
    pub id: u64,
    /// `None` si no existía.
    pub quote: Option<Quote>,
    pub lines: Vec<QuoteLine>,
    pub attachments: Vec<Attachment>,
    pub read_as: ReadAs,
}

/// En qué se leía una cotización: sin esto, al deshacer, sus números podrían acabar en
/// otra unidad o en otra moneda.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadAs {
    /// Código de su moneda.
    pub currency: Option<String>,
    /// Unidad de cada recurso cotizado.
    pub units: BTreeMap<ResourceId, String>,
}

/// Qué impide eliminar un proveedor (RN‑34).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SupplierUse {
    pub quotes: usize,
    /// Recursos que lo tienen como proveedor por omisión.
    pub resources: usize,
    pub attachments: usize,
}

impl SupplierUse {
    pub fn is_free(self) -> bool {
        self == Self::default()
    }

    /// «2 cotización(es), 1 recurso(s) asignado(s)».
    pub fn label(self) -> String {
        [
            (self.quotes, "cotización(es)"),
            (self.resources, "recurso(s) asignado(s)"),
            (self.attachments, "documento(s) adjunto(s)"),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, what)| format!("{n} {what}"))
        .collect::<Vec<_>>()
        .join(", ")
    }
}

fn invalid(field: &'static str, reason: impl Into<String>) -> DomainError {
    DomainError::InvalidValue { field, reason: reason.into() }
}

/// `true` si las dos unidades son la misma, aunque se escriban distinto («PZA» y «pza»).
pub fn same_unit(a: &str, b: &str) -> bool {
    norm_v1(a) == norm_v1(b)
}

/// Los dos códigos, si ya no son el mismo. Escribirlo distinto no cuenta.
fn other_code(was: &Option<String>, now: &Option<String>) -> Option<(String, String)> {
    let norm = |c: &Option<String>| c.as_ref().map(|c| c.trim().to_uppercase());
    let shown = |c: &Option<String>| c.clone().unwrap_or_else(|| "ninguna".into());
    (norm(was) != norm(now)).then(|| (shown(was), shown(now)))
}

impl QuoteLine {
    /// Lo que un renglón aplicado ya no puede cambiar: todo menos su lugar.
    fn same_offer(&self, o: &Self) -> bool {
        Self { sort_index: o.sort_index, ..self.clone() } == *o
    }
}

impl Catalog {
    // ------------------------------------------------ proveedores

    pub fn supplier_use(&self, id: u64) -> SupplierUse {
        SupplierUse {
            quotes: self.quotes.all().iter().filter(|q| q.supplier == id).count(),
            resources: self.resources.all().iter().filter(|r| r.supplier == Some(id)).count(),
            attachments: self.attachments.all().iter().filter(|a| a.owner == AttachmentOwner::Supplier(id)).count(),
        }
    }

    /// El otro proveedor que ya tiene ese nombre, sin distinguir mayúsculas ni acentos.
    pub fn supplier_named(&self, name: &str, except: u64) -> Option<&Supplier> {
        let norm = norm_v1(name);
        self.suppliers.all().iter().find(|s| s.id != except && s.name_norm() == norm)
    }

    /// Todo lo que impide guardar ese proveedor. Lo que ya venía así en el archivo y no
    /// se toca se respeta.
    pub fn supplier_problems(&self, s: &Supplier) -> Vec<DomainError> {
        let old = self.suppliers.get(s.id);
        let mut out = Vec::new();
        let mut test = |same: bool, r: Result<(), DomainError>| {
            if !(same && old.is_some()) {
                out.extend(r.err());
            }
        };
        let same = |f: fn(&Supplier) -> &str| old.is_some_and(|o| f(o) == f(s));
        test(same(|s| &s.name), check_line("nombre del proveedor", &s.name, 1, 200));
        type Text = fn(&Supplier) -> &str;
        let texts: [(&'static str, Text); 4] = [
            ("contacto", |s| &s.contact),
            ("teléfono", |s| &s.phone),
            ("correo", |s| &s.email),
            ("ciudad", |s| &s.city),
        ];
        for (field, text) in texts {
            test(same(text), check_line(field, text(s), 0, MAX_PURCHASING_CHARS));
        }
        test(same(|s| &s.notes), check_text("notas", &s.notes, 0, MAX_NOTE_CHARS));
        // La forma del RFC se comprueba siempre: también la exige la tabla.
        if check_line("nombre del proveedor", &s.name, 1, 200).is_ok() {
            out.extend(s.check().err());
        }
        if let Some(x) = self.supplier_named(&s.name, s.id).filter(|_| !s.name.trim().is_empty()) {
            out.push(invalid("nombre del proveedor", format!("ya existe «{}»", x.name)));
        }
        out
    }

    pub fn add_supplier(&mut self, s: Supplier) -> Result<u64, DomainError> {
        let s = Supplier { id: 0, ..s };
        self.supplier_problems(&s).into_iter().next().map_or(Ok(()), Err)?;
        self.suppliers.add(s)
    }

    pub fn set_supplier(&mut self, s: Supplier) -> Result<Supplier, DomainError> {
        if self.suppliers.get(s.id).is_none() {
            return Err(DomainError::NotFound { what: Supplier::WHAT, id: s.id });
        }
        self.supplier_problems(&s).into_iter().next().map_or(Ok(()), Err)?;
        self.suppliers.replace(s)
    }

    /// Elimina un proveedor sin cotizaciones, recursos ni documentos (RN‑34).
    pub fn remove_supplier(&mut self, id: u64) -> Result<Supplier, DomainError> {
        let s = self.suppliers.get(id).ok_or(DomainError::NotFound { what: Supplier::WHAT, id })?;
        let used = self.supplier_use(id);
        if !used.is_free() {
            return Err(DomainError::Protected(format!(
                "«{}» tiene {}; no se elimina, se desactiva",
                s.name,
                used.label()
            )));
        }
        self.suppliers.remove(id)
    }

    /// Regresa un proveedor a como estaba (deshacer y rehacer). Nunca se atora: si algo
    /// guardado todavía lo usa, se queda inactivo; si otro ocupó su nombre, conserva uno
    /// que esté libre. Devuelve lo que conviene decir.
    pub fn return_supplier(&mut self, id: u64, state: Option<Supplier>) -> Result<Option<String>, DomainError> {
        let Some(mut s) = state else {
            let used = self.supplier_use(id);
            if used.is_free() {
                if self.suppliers.get(id).is_some() {
                    self.suppliers.remove(id)?;
                }
                return Ok(None);
            }
            let s = self.suppliers.get(id).cloned().ok_or(DomainError::NotFound { what: Supplier::WHAT, id })?;
            let name = s.name.clone();
            self.suppliers.replace(Supplier { active: false, ..s })?;
            return Ok(Some(format!("El proveedor «{name}» quedó inactivo: todavía tiene {}.", used.label())));
        };
        let mut notice = None;
        if self.supplier_named(&s.name, id).is_some() {
            let wanted = s.name.clone();
            s.name = match self.suppliers.get(id) {
                Some(now) => now.name.clone(),
                None => self.free_supplier_name(&wanted),
            };
            notice = Some(format!("«{wanted}» ya es el nombre de otro proveedor; este se queda como «{}».", s.name));
        }
        self.suppliers.put_back(s)?;
        Ok(notice)
    }

    fn free_supplier_name(&self, name: &str) -> String {
        let short: String = name.chars().take(190).collect();
        (2..)
            .map(|n| format!("{short} ({n})"))
            .find(|n| self.supplier_named(n, 0).is_none())
            .expect("siempre hay un número libre")
    }

    // ------------------------------------------------ consultas

    /// Renglones de los que salió algún precio del historial.
    pub fn applied_lines(&self) -> BTreeSet<u64> {
        self.prices.all().filter_map(|r| r.quote_line).collect()
    }

    /// Renglones de una cotización, en su orden.
    pub fn lines_of(&self, quote: u64) -> Vec<&QuoteLine> {
        let mut v: Vec<&QuoteLine> = self.quote_lines.all().iter().filter(|l| l.quote == quote).collect();
        v.sort_by_key(|l| (l.sort_index, l.id));
        v
    }

    /// `true` si algún precio del historial salió de esa cotización.
    pub fn quote_is_applied(&self, quote: u64) -> bool {
        let applied = self.applied_lines();
        self.quote_lines.all().iter().any(|l| l.quote == quote && applied.contains(&l.id))
    }

    /// «Ferretería, 05/01/2027, folio F‑1»: cómo se nombra una cotización en los avisos.
    pub fn quote_label(&self, q: &Quote) -> String {
        let supplier = self.suppliers.get(q.supplier).map_or("proveedor desconocido", |s| s.name.as_str());
        let folio = if q.folio.trim().is_empty() { String::new() } else { format!(", folio {}", q.folio.trim()) };
        format!("{supplier}, {}{folio}", q.date.format("%d/%m/%Y"))
    }

    fn quote_of(&self, id: u64) -> Result<&Quote, DomainError> {
        self.quotes.get(id).ok_or(DomainError::NotFound { what: Quote::WHAT, id })
    }

    fn line_of(&self, id: u64) -> Result<&QuoteLine, DomainError> {
        self.quote_lines.get(id).ok_or(DomainError::NotFound { what: QuoteLine::WHAT, id })
    }

    pub fn quote_state(&self, id: u64) -> QuoteState {
        let quote = self.quotes.get(id).cloned();
        let lines: Vec<QuoteLine> = self.quote_lines.all().iter().filter(|l| l.quote == id).cloned().collect();
        let unit = |l: &QuoteLine| self.resources.get(l.resource).map(|r| (r.id, r.unit.clone()));
        QuoteState {
            id,
            read_as: ReadAs {
                currency: quote.as_ref().and_then(|q| self.money_of(q.currency)),
                units: lines.iter().filter_map(unit).collect(),
            },
            quote,
            lines,
            attachments: self
                .attachments
                .all()
                .iter()
                .filter(|a| a.owner == AttachmentOwner::Quote(id))
                .cloned()
                .collect(),
        }
    }

    // ------------------------------------------------ captura

    /// Todo lo que impide guardar ese encabezado. No cuenta lo que ya venía así y no
    /// se toca.
    pub fn quote_problems(&self, q: &Quote) -> Vec<DomainError> {
        let old = self.quotes.get(q.id);
        let mut out = Vec::new();
        if old.is_none_or(|o| o.supplier != q.supplier) {
            match self.suppliers.get(q.supplier) {
                None => out.push(invalid("proveedor", "elija uno")),
                Some(s) if !s.active => out.push(invalid("proveedor", format!("«{}» está inactivo", s.name))),
                Some(_) => {}
            }
        }
        let no_foreign = q.currency == CostPart::Foreign && self.currencies.foreign.is_none();
        if no_foreign && old.is_none_or(|o| o.currency != q.currency) {
            out.push(invalid("moneda de la cotización", "la obra no tiene moneda extranjera definida"));
        }
        if old.is_none_or(|o| (o.date, o.valid_until) != (q.date, q.valid_until)) {
            out.extend(check_validity(q).err());
        }
        if old.is_none_or(|o| o.folio != q.folio) {
            out.extend(check_line("folio", &q.folio, 0, MAX_PURCHASING_CHARS).err());
        }
        if old.is_none_or(|o| o.notes != q.notes) {
            out.extend(check_text("notas", &q.notes, 0, MAX_NOTE_CHARS).err());
        }
        out.extend(q.check().err());
        out
    }

    /// Todo lo que impide guardar ese renglón: lo que dice por sí solo y su recurso.
    pub fn quote_line_problems(&self, l: &QuoteLine) -> Vec<DomainError> {
        let old = self.quote_lines.get(l.id);
        let mut out = Vec::new();
        out.extend(check_text("descripción del proveedor", &l.supplier_description, 0, MAX_SUPPLIER_DESCRIPTION).err());
        out.extend(check_line("unidad cotizada", &l.quoted_unit, 1, MAX_QUOTED_UNIT).err());
        out.extend(check_number("precio cotizado", l.original_price.0).err());
        if l.tax_mode == TaxMode::Without && l.tax_rate.is_some() {
            out.push(invalid("tasa de IVA", "un precio sin IVA no lleva tasa"));
        }
        let r = self.resources.get(l.resource);
        match r {
            None => out.push(DomainError::NotFound { what: "recursos", id: l.resource.0 }),
            // Un recurso que se desactivó después de cotizarlo conserva su renglón.
            Some(r) if old.is_none_or(|o| o.resource != l.resource) => out.extend(quotable(r).err()),
            Some(_) => {}
        }
        if let Some(r) = r
            && same_unit(&r.unit, &l.quoted_unit)
            && l.unit_factor != rust_decimal::Decimal::ONE
            && !l.unit_factor.is_zero()
        {
            out.push(invalid(
                "equivalencia",
                format!("se cotiza por «{}», la misma unidad del recurso: la equivalencia es 1", l.quoted_unit.trim()),
            ));
        }
        out.extend(l.check().err());
        out
    }

    /// Hace `f` completo o nada.
    fn whole<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T, DomainError>) -> Result<T, DomainError> {
        let before = (self.quotes.clone(), self.quote_lines.clone(), self.attachments.clone());
        f(self).inspect_err(|_| (self.quotes, self.quote_lines, self.attachments) = before)
    }

    /// Alta de una cotización con sus renglones.
    pub fn add_quote(&mut self, q: Quote, lines: Vec<QuoteLine>) -> Result<u64, DomainError> {
        let q = Quote { id: 0, voided: false, ..q };
        self.quote_problems(&q).into_iter().next().map_or(Ok(()), Err)?;
        self.whole(|c| {
            let id = c.quotes.add(q)?;
            c.put_quote_lines(id, lines.into_iter().map(|l| QuoteLine { id: 0, ..l }).collect())?;
            Ok(id)
        })
    }

    /// Cambia el encabezado. Con un renglón aplicado, o ya anulada, solo se corrigen
    /// folio, vigencia y notas. Cambiar su moneda no convierte los precios: solo se
    /// acepta con `keep_amounts`.
    pub fn set_quote(&mut self, q: Quote, keep_amounts: bool) -> Result<(), DomainError> {
        let old = self.quote_of(q.id)?;
        let what = |fixed: Quote| fixed != *old;
        let free = Quote { folio: old.folio.clone(), valid_until: old.valid_until, notes: old.notes.clone(), ..q };
        let (folio, valid_until, notes) = (q.folio, q.valid_until, q.notes);
        if free.voided != old.voided {
            return Err(DomainError::Protected("una cotización se anula con su propia orden".into()));
        }
        if old.voided && what(free.clone()) {
            return Err(DomainError::Protected(
                "la cotización está anulada; solo se corrigen su folio, su vigencia y sus notas".into(),
            ));
        }
        if what(free.clone()) && self.quote_is_applied(free.id) {
            return Err(DomainError::Protected(
                "ya se aplicó un precio de esta cotización: solo se corrigen su folio, su vigencia y sus notas; para lo demás anúlela y capture otra a partir de una copia"
                    .into(),
            ));
        }
        let lines = self.quote_lines.all().iter().filter(|l| l.quote == free.id).count();
        if free.currency != old.currency && lines > 0 && !keep_amounts {
            return Err(DomainError::Protected(format!(
                "cambiar la moneda no convierte los precios: {lines} renglón(es) se leerían en otra moneda"
            )));
        }
        let q = Quote { folio, valid_until, notes, ..free };
        self.quote_problems(&q).into_iter().next().map_or(Ok(()), Err)?;
        self.quotes.replace(q).map(drop)
    }

    /// Agrega renglones (`id` 0, al final) o cambia los que ya están, todos o ninguno.
    pub fn put_quote_lines(&mut self, quote: u64, lines: Vec<QuoteLine>) -> Result<Vec<u64>, DomainError> {
        if self.quote_of(quote)?.voided {
            return Err(DomainError::Protected("la cotización está anulada; sus renglones no cambian".into()));
        }
        let applied = self.applied_lines();
        // Los renglones copiados dicen de qué cotización vienen (D‑070).
        let into = self.quote_of(quote)?.currency;
        let other = |l: &&QuoteLine| {
            l.id == 0 && l.quote != quote && self.quotes.get(l.quote).is_some_and(|q| q.currency != into)
        };
        let moved = lines.iter().filter(other).count();
        if moved > 0 {
            return Err(DomainError::Protected(format!(
                "copiar no convierte los precios: {moved} renglón(es) se leerían en otra moneda"
            )));
        }
        self.whole(|c| {
            let mut ids = Vec::with_capacity(lines.len());
            for l in lines {
                let l = QuoteLine { quote, ..l };
                if l.id != 0 {
                    let old = c.line_of(l.id)?;
                    if old.quote != quote {
                        return Err(DomainError::NotFound { what: QuoteLine::WHAT, id: l.id });
                    }
                    if applied.contains(&l.id) && !l.same_offer(old) {
                        return Err(c.applied_line_error(old));
                    }
                }
                c.quote_line_problems(&l).into_iter().next().map_or(Ok(()), Err)?;
                ids.push(match l.id {
                    0 => {
                        let last = c.lines_of(quote).last().map_or(0, |x| x.sort_index.saturating_add(1));
                        c.quote_lines.add(QuoteLine { sort_index: last, ..l })?
                    }
                    id => {
                        c.quote_lines.replace(l)?;
                        id
                    }
                });
            }
            Ok(ids)
        })
    }

    fn applied_line_error(&self, l: &QuoteLine) -> DomainError {
        DomainError::Protected(format!(
            "el renglón de «{}» ya se aplicó: es de donde salió un precio del historial y no cambia; anule la cotización y capture otra a partir de una copia",
            self.resources.get(l.resource).map_or("?", |r| r.code.as_str())
        ))
    }

    /// Quita renglones que no se han aplicado, todos o ninguno.
    pub fn remove_quote_lines(&mut self, quote: u64, ids: &[u64]) -> Result<(), DomainError> {
        if self.quote_of(quote)?.voided {
            return Err(DomainError::Protected("la cotización está anulada; sus renglones no cambian".into()));
        }
        let applied = self.applied_lines();
        self.whole(|c| {
            for id in ids {
                let l = c.line_of(*id)?;
                if l.quote != quote {
                    return Err(DomainError::NotFound { what: QuoteLine::WHAT, id: *id });
                }
                if applied.contains(id) {
                    return Err(c.applied_line_error(l));
                }
                c.quote_lines.remove(*id)?;
            }
            Ok(())
        })
    }

    /// Anula una cotización: queda a la vista y ya no cambia, no se compara ni se
    /// aplica (RN‑42). Los precios que ya salieron de ella no se quitan.
    pub fn void_quote(&mut self, id: u64) -> Result<(), DomainError> {
        let q = self.quote_of(id)?.clone();
        if q.voided {
            return Err(DomainError::Protected("la cotización ya está anulada".into()));
        }
        self.quotes.replace(Quote { voided: true, ..q }).map(drop)
    }

    /// Elimina una cotización sin renglones aplicados, con sus renglones y documentos
    /// (RN‑42).
    pub fn remove_quote(&mut self, id: u64) -> Result<(), DomainError> {
        let q = self.quote_of(id)?;
        if self.quote_is_applied(id) {
            return Err(DomainError::Protected(format!(
                "de la cotización de {} salió un precio del historial; no se elimina, se anula",
                self.quote_label(q)
            )));
        }
        self.whole(|c| c.erase_quote(id))
    }

    fn erase_quote(&mut self, id: u64) -> Result<(), DomainError> {
        let QuoteState { lines, attachments, .. } = self.quote_state(id);
        for a in attachments {
            self.attachments.remove(a.id)?;
        }
        for l in lines {
            self.quote_lines.remove(l.id)?;
        }
        self.quotes.remove(id).map(drop)
    }

    /// Regresa una cotización a como estaba (deshacer y rehacer). Nunca se atora: lo
    /// que el historial guardado ya cita se queda como está, y una que tendría que
    /// desaparecer se queda anulada. Lo que se capturó en una unidad o en una moneda solo
    /// regresa si hoy se lee en la misma (RN‑42b, D‑070). Devuelve lo que conviene decir.
    pub fn return_quote(&mut self, state: QuoteState) -> Result<Vec<String>, DomainError> {
        let QuoteState { id, quote, lines, attachments, read_as } = state;
        let applied = self.applied_lines();
        let now = self.quote_state(id);
        let kept: Vec<QuoteLine> = now.lines.iter().filter(|l| applied.contains(&l.id)).cloned().collect();
        self.whole(|c| {
            let Some(q) = quote else {
                let Some(current) = now.quote else { return Ok(Vec::new()) };
                if kept.is_empty() {
                    c.erase_quote(id)?;
                    return Ok(Vec::new());
                }
                for l in now.lines.iter().filter(|l| !applied.contains(&l.id)) {
                    c.quote_lines.remove(l.id)?;
                }
                let label = c.quote_label(&current);
                c.quotes.replace(Quote { voided: true, ..current })?;
                return Ok(vec![format!(
                    "La cotización de {label} se queda anulada: el historial guardado dice que un precio salió de ella."
                )]);
            };
            let label = c.quote_label(&q);
            let mut notices = Vec::new();
            let other_money = other_code(&read_as.currency, &c.money_of(q.currency));
            if let (Some((old, new)), None) = (&other_money, &now.quote) {
                return Ok(vec![format!(
                    "La cotización de {label} no regresa: sus precios están en {old} y la obra se queda en {new}."
                )]);
            }
            // Si el encabezado de hoy se queda, sus renglones también: los de antes se
            // escribieron para otro proveedor, otra fecha u otra moneda.
            let header = |q: &Quote| (q.date, q.supplier, q.currency);
            let fixed = now.quote.as_ref().filter(|n| {
                other_money.is_some() || (!kept.is_empty() && header(n) != header(&q))
            });
            let mut stays = fixed.is_some();
            let q = match fixed {
                Some(n) => Quote { date: n.date, supplier: n.supplier, currency: n.currency, ..q },
                None => q,
            };
            let fixed = stays;
            c.quotes.put_back(q)?;
            for l in now.lines.iter().filter(|l| !applied.contains(&l.id)) {
                if !lines.iter().any(|x| x.id == l.id) {
                    c.quote_lines.remove(l.id)?;
                }
            }
            for k in &kept {
                stays |= !lines.iter().any(|l| l.same_offer(k) && l.id == k.id);
            }
            for l in lines.into_iter().filter(|l| !kept.iter().any(|k| k.id == l.id)) {
                if fixed {
                    stays |= !now.lines.contains(&l);
                    continue;
                }
                let r = c.resources.get(l.resource);
                let unit = read_as.units.get(&l.resource);
                match (r, unit) {
                    (Some(r), Some(u)) if same_unit(u, &r.unit) => c.quote_lines.put_back(l)?,
                    (Some(r), Some(u)) => {
                        notices.push(format!(
                            "El renglón de «{}» no regresa a la cotización de {label}: se cotizó para «{u}» y el recurso se queda en «{}».",
                            r.code, r.unit
                        ));
                        None
                    }
                    _ => None,
                };
            }
            for a in attachments {
                c.attachments.put_back(a)?;
            }
            if stays {
                notices.push(format!(
                    "La cotización de {label} conserva lo que ya se aplicó: el historial guardado lo cita."
                ));
            }
            Ok(notices)
        })
    }

    /// El código de la moneda de una parte del costo; `None` si la obra no la tiene.
    fn money_of(&self, part: CostPart) -> Option<String> {
        let (national, foreign) = self.currency_codes();
        match part {
            CostPart::National => Some(national),
            CostPart::Foreign => foreign,
        }
    }

    // ------------------------------------------------ lo que protegen las cotizaciones

    /// Renglones de cotización de un recurso, vigentes o anulados.
    pub fn quote_lines_of_resource(&self, id: ResourceId) -> usize {
        self.quote_lines.all().iter().filter(|l| l.resource == id).count()
    }

    /// Una cotización dice cuánto cuesta una unidad del recurso: con otra unidad diría
    /// algo que nadie ofreció. `None` si la unidad se puede cambiar. Cambiar solo la
    /// forma de escribirla sí se puede.
    pub fn unit_block(&self, id: ResourceId, unit: &str) -> Option<String> {
        let r = self.resources.get(id)?;
        if same_unit(&r.unit, unit) {
            return None;
        }
        if let Some(why) = self.merged_unit_block(id) {
            return Some(why);
        }
        let n = self.quote_lines_of_resource(id);
        (n > 0).then(|| {
            format!(
                "tiene {n} renglón(es) de cotización por «{}»; quítelos para cambiar la unidad (los ya aplicados no se quitan)",
                r.unit
            )
        })
    }

    /// Al deshacer, la unidad o la moneda pueden quedarse porque algo guardado las cita.
    /// Un precio que se escribió para otra unidad o en otra moneda no regresa entonces: el
    /// recurso conserva la unidad y el precio de hoy, juntos. Ajusta el estado al que se
    /// regresa y devuelve lo que conviene decir.
    pub fn keep_readings(&self, state: &mut ResourceState) -> Option<String> {
        let id = state.id;
        let r = state.resource.as_mut()?;
        let (national, foreign) = (Some(state.currencies.0.clone()), state.currencies.1.clone());
        let other_money = r.price.and_then(|p| {
            let read =
                |has: bool, was: &Option<String>, part| has.then(|| other_code(was, &self.money_of(part))).flatten();
            read(p.national.is_some(), &national, CostPart::National)
                .or_else(|| read(p.foreign.is_some(), &foreign, CostPart::Foreign))
        });
        let Some(now) = self.resources.get(id) else {
            let (old, new) = other_money?;
            r.price = None;
            return Some(format!(
                "«{}» regresa sin su precio: está en {old} y la obra se queda en {new}. Captúrelo otra vez.",
                r.code
            ));
        };
        let unit_stays = self.unit_block(id, &r.unit).is_some();
        // Ya no podrá regresar a la unidad de ese precio: hay un renglón que no se quita,
        // porque el historial guardado lo cita. Lo aplicado sin guardar sí se quita.
        let written_for = state.written_for.as_ref().unwrap_or(&r.unit);
        let other_unit = r.price.is_some()
            && !same_unit(written_for, &now.unit)
            && self.quote_lines.all().iter().any(|l| l.resource == id && self.prices.saved_from(id, l.id));
        if !unit_stays && !other_unit && other_money.is_none() {
            return None;
        }
        let why = match &other_money {
            Some((old, new)) => format!("el de antes está en {old} y la obra se queda en {new}"),
            None => format!("el de antes es por «{written_for}»"),
        };
        let price_stays = r.price != now.price;
        let written_for = self.prices.written_for(id);
        (r.unit, r.price) = (now.unit.clone(), now.price);
        (r.percent_base, r.is_compound) = (now.percent_base, now.is_compound);
        state.records = self.prices.of(id).map(|h| h.records().to_vec()).unwrap_or_default();
        state.written_for = written_for;
        match (unit_stays, price_stays) {
            (true, false) => {
                Some(format!("«{}» conserva la unidad «{}»: tiene cotizaciones guardadas en ella.", now.code, now.unit))
            }
            (true, true) => Some(format!(
                "«{}» conserva la unidad «{}» y su precio: tiene cotizaciones guardadas en ella.",
                now.code, now.unit
            )),
            (false, true) => Some(format!("«{}» conserva su precio de hoy: {why}.", now.code)),
            (false, false) => None,
        }
    }

    /// Motivo por el que las monedas no pueden regresar a esas al deshacer: algo que ya
    /// está guardado se leería en otra o se quedaría sin la suya. `read` son los precios
    /// que ese paso hizo leer en otra moneda: otros se capturaron ya en la de hoy.
    pub fn currencies_stay(
        &self,
        back: &crate::currency::CurrencySet,
        read: &BTreeMap<ResourceId, crate::price::CapturedPrice>,
    ) -> Option<String> {
        let mut blocks = self.currency_blocks(back);
        let new = self.prices_read_as(back).into_iter().find(|(id, p)| read.get(id) != Some(p));
        if let Some(r) = new.and_then(|(id, _)| self.resources.get(id)) {
            blocks.push(format!("el precio de «{}» se queda y está en ellas", r.code));
        }
        let code = |r| self.currencies.get(r).map(|c| c.code.clone());
        let now: Vec<String> = CurrencyRole::ALL.into_iter().filter_map(code).collect();
        (!blocks.is_empty())
            .then(|| format!("Las monedas se quedan como están ({}): {}.", now.join(", "), blocks.join("; ")))
    }
}

/// RN‑40: la vigencia no termina antes de la fecha de la cotización.
pub fn check_validity(q: &Quote) -> Result<(), DomainError> {
    match q.valid_until {
        Some(v) if v < q.date => Err(invalid("vigencia", "es anterior a la fecha de la cotización")),
        _ => Ok(()),
    }
}

/// `Ok` si ese recurso se puede agregar a una cotización.
pub fn quotable(r: &Resource) -> Result<(), DomainError> {
    let fail = |why: &str| Err(invalid("recurso", format!("«{}» {why}", r.code)));
    match r.status {
        ResourceStatus::Active if r.percent_base.is_some() => {
            fail("es porcentual y no tiene costo propio; no se cotiza")
        }
        ResourceStatus::Active => Ok(()),
        ResourceStatus::Inactive => fail("está inactivo; reactívelo para cotizarlo"),
        ResourceStatus::Merged => fail("está homologado; cotice el recurso que lo sustituye"),
    }
}
