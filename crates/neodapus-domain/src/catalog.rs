//! Catálogo completo de una obra o de una biblioteca de referencia: monedas,
//! fórmulas generales, familias, proveedores, recursos con su historial,
//! cotizaciones, homologaciones, campos personalizados y adjuntos
//! (`docs/DISEÑO_M1.2.md` §8.1).
//!
//! La obra y la biblioteca guardan las mismas entidades; por eso comparten este
//! tipo. Los comandos que lo modifican desde la interfaz llegan en M1.2.2 y
//! siguientes; aquí están los datos, sus invariantes y las operaciones que
//! tocan más de una entidad.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::budget::MAX_ID;
use crate::check::check_text;
use crate::currency::{CostFormulaSet, CostPart, CurrencyRole, CurrencySet};
use crate::error::DomainError;
use crate::family::{Family, FamilyTree};
use crate::form::{FormField, FormProblem};
use crate::money::RoundingStrategy;
use crate::norm::norm_v1;
use crate::price::{
    CALC_VERSION, CapturedPrice, CostResult, Costing, FormulaSource, PriceChange, PriceHistory, PriceRecord,
    PriceSnapshot, RecordedPrice,
};
use crate::purchasing::{Attachment, AttachmentOwner, Quote, QuoteLine, Supplier};
use crate::quotes::same_unit;
use crate::resource::{
    Resource, ResourceCatalog, ResourceId, ResourceKind, ResourceOrigin, ResourceStatus, ResourceSubkind, ResourceValue,
};
use crate::table::{Entity, Table};

/// Qué guarda un archivo de NEODAPUS (`app_meta.file_kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileKind {
    /// Obra (`.neodapus`).
    Project,
    /// Biblioteca de referencia (`.neodapuslib`).
    Library,
}

impl FileKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Library => "library",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        [Self::Project, Self::Library].into_iter().find(|f| f.key() == k)
    }
}

/// Nombre y descripción de una biblioteca.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryInfo {
    pub name: String,
    pub description: String,
}

/// Registro de una homologación: auditoría permanente (RN‑53, RN‑54).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeRecord {
    pub id: u64,
    pub target: ResourceId,
    pub merged_at: DateTime<Utc>,
    /// Fecha en que se revirtió; el registro se conserva.
    pub reverted_at: Option<DateTime<Utc>>,
    pub note: String,
    pub sources: Vec<MergeSource>,
}

/// Recurso sustituido en una homologación.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeSource {
    pub resource: ResourceId,
    /// Estado al que regresa si se revierte (activo o inactivo).
    pub previous_status: ResourceStatus,
    /// Usos movidos, en JSON; M1.3 define su forma.
    pub moved_uses: String,
}

impl Entity for MergeRecord {
    const WHAT: &'static str = "homologaciones";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    fn check(&self) -> Result<(), DomainError> {
        let fail = |reason: &str| Err(DomainError::InvalidValue { field: "homologación", reason: reason.into() });
        let ids: BTreeSet<_> = self.sources.iter().map(|s| s.resource).collect();
        if ids.is_empty() || ids.len() != self.sources.len() {
            return fail("debe tener al menos un origen y ninguno repetido");
        }
        if ids.contains(&self.target) {
            return fail("el destino no puede ser uno de los orígenes");
        }
        if self.sources.iter().any(|s| s.previous_status == ResourceStatus::Merged) {
            return fail("un origen ya homologado no se puede homologar otra vez");
        }
        Ok(())
    }
}

/// Tipo de un campo personalizado del catálogo (RN‑65).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceFieldKind {
    Text,
    Number,
    Date,
    Flag,
    Formula,
}

impl ResourceFieldKind {
    pub const ALL: [ResourceFieldKind; 5] = [Self::Text, Self::Number, Self::Date, Self::Flag, Self::Formula];
    pub fn key(self) -> &'static str {
        match self {
            Self::Text => "texto",
            Self::Number => "numero",
            Self::Date => "fecha",
            Self::Flag => "sino",
            Self::Formula => "formula",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == k)
    }
    /// `true` si el valor es de este tipo. Un campo calculado no guarda valores.
    pub fn accepts(self, v: &ResourceValue) -> bool {
        matches!(
            (self, v),
            (Self::Text, ResourceValue::Text(_))
                | (Self::Number, ResourceValue::Number(_))
                | (Self::Date, ResourceValue::Date(_))
                | (Self::Flag, ResourceValue::Flag(_))
        )
    }
}

/// Campo personalizado del catálogo (RN‑64 a RN‑66). Distinto de los de la hoja.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceField {
    pub id: u64,
    pub sort_index: u32,
    /// Naturaleza a la que aplica; `None` = todas.
    pub scope: Option<ResourceKind>,
    pub name: String,
    pub kind: ResourceFieldKind,
    pub decimals: u32,
    pub expression: String,
}

impl Entity for ResourceField {
    const WHAT: &'static str = "campos del catálogo";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    fn check(&self) -> Result<(), DomainError> {
        check_text("nombre del campo", &self.name, 1, 80)?;
        let fail =
            |reason: &str| Err(DomainError::InvalidValue { field: "campo del catálogo", reason: reason.into() });
        if self.decimals > crate::money::MAX_INPUT_DECIMALS as u32 {
            return fail("tiene demasiados decimales");
        }
        if (self.kind == ResourceFieldKind::Formula) == self.expression.trim().is_empty() {
            return fail("solo un campo calculado lleva fórmula, y la necesita");
        }
        Ok(())
    }
}

/// Historial de precios de todos los recursos, con su contador.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PriceBook {
    by_resource: BTreeMap<ResourceId, PriceHistory>,
    next_id: u64,
    /// Registros que tiene el archivo desde la última lectura o guardado, y los que
    /// tuvo y se borraron con su recurso. Deciden cómo se deshace (RN‑20, §8.7); no
    /// son contenido.
    #[serde(skip)]
    in_file: BTreeSet<u64>,
    #[serde(skip)]
    erased: BTreeSet<u64>,
    /// Unidad para la que se capturó el precio de hoy, si la del recurso cambió después
    /// sin tocarlo. Solo se sabe mientras la obra está abierta y solo sirve para deshacer
    /// ([`Catalog::keep_readings`]).
    #[serde(skip)]
    written_for: BTreeMap<ResourceId, String>,
}

/// Dos historiales son iguales si tienen lo mismo; lo que se sabe del archivo no cuenta.
impl PartialEq for PriceBook {
    fn eq(&self, o: &Self) -> bool {
        (&self.by_resource, self.next_id) == (&o.by_resource, o.next_id)
    }
}

impl Eq for PriceBook {}

impl Default for PriceBook {
    fn default() -> Self {
        Self {
            by_resource: BTreeMap::new(),
            next_id: 1,
            in_file: BTreeSet::new(),
            erased: BTreeSet::new(),
            written_for: BTreeMap::new(),
        }
    }
}

impl PriceBook {
    /// Reconstruye el historial; los registros llegan en orden de identificador.
    pub fn from_stored(records: Vec<PriceRecord>) -> Result<Self, DomainError> {
        let mut b = Self::default();
        for r in records {
            if r.id < b.next_id {
                return Err(DomainError::DuplicateId { what: "historial de precios", id: r.id });
            }
            b.next_id = r.id + 1;
            b.by_resource.entry(r.resource).or_default().push(r)?;
        }
        b.mark_saved();
        Ok(b)
    }

    /// El archivo tiene ahora los mismos registros que este historial.
    fn mark_saved(&mut self) {
        let now: BTreeSet<u64> = self.all().map(|r| r.id).collect();
        self.erased.extend(self.in_file.difference(&now));
        self.erased.retain(|id| !now.contains(id));
        self.in_file = now;
    }

    /// Si un registro que ya está en el archivo cita este renglón. Lo que se aplicó sin
    /// guardar todavía se puede quitar al deshacer; esto ya no.
    pub(crate) fn saved_from(&self, resource: ResourceId, line: u64) -> bool {
        let cites = |x: &PriceRecord| x.quote_line == Some(line) && self.in_file.contains(&x.id);
        self.of(resource).is_some_and(|h| h.records().iter().any(cites))
    }

    /// Unidad para la que se capturó el precio de un recurso, si no es la suya de hoy.
    pub(crate) fn written_for(&self, id: ResourceId) -> Option<String> {
        self.written_for.get(&id).cloned()
    }

    /// Anota para qué unidad es el precio de un recurso que cambia de `old` a `new`.
    fn note_unit(&mut self, old: Option<&Resource>, new: &Resource) {
        let Some(old) = old.filter(|o| new.price.is_some() && o.price == new.price) else {
            self.written_for.remove(&new.id);
            return;
        };
        let was = self.written_for.remove(&new.id).unwrap_or_else(|| old.unit.clone());
        self.set_written_for(new, Some(was));
    }

    fn set_written_for(&mut self, r: &Resource, unit: Option<String>) {
        match unit.filter(|u| r.price.is_some() && !same_unit(u, &r.unit)) {
            Some(u) => self.written_for.insert(r.id, u),
            None => self.written_for.remove(&r.id),
        };
    }

    /// Deja los primeros `len` registros de un recurso. Los que se quitan no deben
    /// estar en el archivo.
    fn rewind(&mut self, id: ResourceId, len: usize) {
        if let Some(h) = self.by_resource.get_mut(&id) {
            h.truncate(len);
            if h.records().is_empty() {
                self.by_resource.remove(&id);
            }
        }
    }

    /// Vuelve a poner un registro que se había quitado, con su mismo identificador
    /// si sigue siendo el último.
    fn put_back(&mut self, r: PriceRecord) -> Result<(), DomainError> {
        let last = self.of(r.resource).and_then(PriceHistory::last).map_or(0, |x| x.id);
        if r.id <= last || r.id >= self.next_id {
            return self.push(r).map(drop);
        }
        self.by_resource.entry(r.resource).or_default().push(r)
    }

    pub fn of(&self, id: ResourceId) -> Option<&PriceHistory> {
        self.by_resource.get(&id)
    }

    /// Todos los registros, por recurso y en orden.
    pub fn all(&self) -> impl Iterator<Item = &PriceRecord> {
        self.by_resource.values().flat_map(|h| h.records())
    }

    pub fn len(&self) -> usize {
        self.by_resource.values().map(|h| h.records().len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.by_resource.is_empty()
    }

    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    pub fn set_next_id(&mut self, n: u64) -> Result<(), DomainError> {
        if n < self.next_id || n > MAX_ID + 1 {
            return Err(DomainError::InvalidCounter { what: "historial de precios", value: n });
        }
        self.next_id = n;
        Ok(())
    }

    pub fn set_note(&mut self, resource: ResourceId, record: u64, note: &str) -> Result<(), DomainError> {
        self.by_resource
            .get_mut(&resource)
            .ok_or(DomainError::NotFound { what: "historial de precios", id: record })?
            .set_note(record, note)
    }

    fn push(&mut self, mut r: PriceRecord) -> Result<u64, DomainError> {
        if self.next_id > MAX_ID {
            return Err(DomainError::IdsExhausted("historial de precios"));
        }
        r.id = self.next_id;
        let id = r.id;
        self.by_resource.entry(r.resource).or_default().push(r)?;
        self.next_id += 1;
        Ok(id)
    }
}

/// Qué información impide eliminar un recurso (RN‑44).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RelatedInfo {
    PriceHistory,
    Quotes,
    Attachments,
    /// En algún registro de homologación, vigente o revertido.
    Merges,
}

impl RelatedInfo {
    pub fn label(self) -> &'static str {
        match self {
            Self::PriceHistory => "historial con más de un precio",
            Self::Quotes => "renglones de cotización",
            Self::Attachments => "documentos adjuntos",
            Self::Merges => "registros de homologación",
        }
    }
}

/// La familia de un recurso y cuándo se modificó.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceFamily {
    pub id: ResourceId,
    pub family: Option<u64>,
    pub updated: Option<DateTime<Utc>>,
}

/// Cómo estaba un recurso antes de un cambio: con esto se deshace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceState {
    pub id: ResourceId,
    /// `None` si no existía.
    pub resource: Option<Resource>,
    /// Su historial en ese momento.
    pub records: Vec<PriceRecord>,
    /// Repeticiones heredadas de todo el catálogo en ese momento.
    pub marks: BTreeSet<ResourceId>,
    /// Para qué unidad se capturó su precio, si no es la que tenía.
    pub written_for: Option<String>,
    /// Con qué monedas se leían sus costos: la nacional y la extranjera.
    pub currencies: (String, Option<String>),
}

/// Qué pasó al regresar un recurso a un estado anterior.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Returned {
    /// Quedó exactamente como estaba.
    Same,
    /// Quedó con los datos de antes; el historial, que ya está en el archivo,
    /// conserva lo que pasó y se le agregó un registro (RN‑20, §8.7).
    Recorded,
    /// Su alta no se pudo quitar porque ya tiene información en el archivo: quedó
    /// inactivo (RN‑45). Trae el motivo.
    Deactivated(String),
}

/// Catálogo de una obra o biblioteca.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub currencies: CurrencySet,
    pub formulas: CostFormulaSet,
    pub families: FamilyTree,
    pub suppliers: Table<Supplier>,
    pub resources: ResourceCatalog,
    pub prices: PriceBook,
    pub quotes: Table<Quote>,
    pub quote_lines: Table<QuoteLine>,
    pub merges: Table<MergeRecord>,
    pub fields: Table<ResourceField>,
    pub attachments: Table<Attachment>,
}

impl Catalog {
    // ------------------------------------------------ precios

    /// Parámetros vigentes para un recurso: monedas, factores, fórmula efectiva
    /// de cada parte e índices (RN‑18).
    pub fn price_snapshot(&self, r: &Resource, rounding: RoundingStrategy) -> PriceSnapshot {
        let effective = |part| match (r.own_formula(part), self.formulas.get(r.kind, part)) {
            (Some(f), _) => (f.to_string(), FormulaSource::Particular),
            (None, Some(f)) => (f.to_string(), FormulaSource::General),
            (None, None) => (String::new(), FormulaSource::None),
        };
        let (formula_national, formula_national_source) = effective(CostPart::National);
        let (formula_foreign, formula_foreign_source) = effective(CostPart::Foreign);
        let c = &self.currencies;
        PriceSnapshot {
            currency_project: c.project.code.clone(),
            currency_national: c.national.code.clone(),
            currency_foreign: c.foreign.as_ref().map(|f| f.code.clone()),
            factor_national: c.national.factor,
            factor_foreign: c.foreign.as_ref().map(|f| f.factor),
            formula_national,
            formula_national_source,
            formula_foreign,
            formula_foreign_source,
            indices: r.indices,
            rounding,
            calc_version: CALC_VERSION,
        }
    }

    /// Arma un registro con la fotografía vigente y sus resultados; sin precio, el
    /// registro dice que se quitó y conserva el que había. Si la fórmula
    /// falla, el registro guarda el motivo en lugar del costo final (RN‑18, RN‑26).
    fn record(
        &self,
        r: &Resource,
        price: Option<CapturedPrice>,
        previous: Option<CapturedPrice>,
        meta: PriceMeta<'_>,
    ) -> Result<PriceRecord, DomainError> {
        let snapshot = self.price_snapshot(r, meta.costing.rounding);
        let result = |captured: CapturedPrice| -> Result<_, DomainError> {
            captured.check()?;
            let CostResult { base: base_cost, final_cost } = (meta.costing.rule)(&snapshot, &captured)?;
            Ok(RecordedPrice { captured, base_cost, final_cost })
        };
        let price = price.map(result).transpose()?;
        // Quitar el precio es su propia operación, venga de donde venga.
        let origin = if price.is_none() && !meta.origin.allows_no_price() { PriceChange::Removed } else { meta.origin };
        Ok(PriceRecord {
            id: 0,
            resource: r.id,
            price,
            previous,
            snapshot,
            recorded_at: whole_second(meta.at),
            origin,
            quote_line: meta.quote_line,
            note: meta.note.to_string(),
        })
    }

    /// Agrega un recurso con su registro inicial, si tiene precio (RN‑21).
    pub fn add_resource(
        &mut self,
        r: Resource,
        at: DateTime<Utc>,
        costing: Costing,
    ) -> Result<ResourceId, DomainError> {
        self.add_noted(r, at, costing, "")
    }

    fn add_noted(
        &mut self,
        mut r: Resource,
        at: DateTime<Utc>,
        costing: Costing,
        note: &str,
    ) -> Result<ResourceId, DomainError> {
        r.id = ResourceId(self.resources.next_id());
        r.created = Some(whole_second(r.created.unwrap_or(at)));
        r.updated = Some(whole_second(r.updated.unwrap_or(at)));
        self.check_links(&r)?;
        let meta = PriceMeta { note, ..PriceMeta::new(PriceChange::Created, at, costing) };
        let record = r.price.map(|p| self.record(&r, Some(p), None, meta)).transpose()?;
        let id = self.resources.add(r)?;
        if let Some(rec) = record {
            self.prices.push(rec)?;
        }
        Ok(id)
    }

    /// Cambia el precio capturado y agrega el registro (RN‑18). Devuelve el
    /// identificador del registro, o `None` si el precio no cambia.
    pub fn set_price(
        &mut self,
        id: ResourceId,
        price: CapturedPrice,
        meta: PriceMeta<'_>,
    ) -> Result<Option<u64>, DomainError> {
        let r = self.resources.get(id).ok_or(DomainError::NotFound { what: "recursos", id: id.0 })?;
        if r.price == Some(price) {
            return Ok(None);
        }
        let rec = self.record(r, Some(price), r.price, meta)?;
        let rec_id = self.prices.push(rec)?;
        self.resources.set_price(id, Some(price));
        Ok(Some(rec_id))
    }

    /// Alta desde la interfaz: comprueba la ficha completa y la agrega con su
    /// registro inicial. Es la única alta que usan los comandos;
    /// [`Self::add_resource`] solo exige lo indispensable.
    pub fn create_resource(
        &mut self,
        r: Resource,
        at: DateTime<Utc>,
        costing: Costing,
    ) -> Result<ResourceId, DomainError> {
        self.create_resource_noted(r, at, costing, "")
    }

    /// Como [`Self::create_resource`], con una nota en su registro inicial: de qué obra se
    /// copió. Sin precio no hay registro, y la nota no tiene dónde quedar (RN‑21).
    pub fn create_resource_noted(
        &mut self,
        mut r: Resource,
        at: DateTime<Utc>,
        costing: Costing,
        note: &str,
    ) -> Result<ResourceId, DomainError> {
        crate::form::check_price_note(note)?;
        r.id = ResourceId(self.resources.next_id());
        if r.status == ResourceStatus::Merged {
            return Err(FormProblem { field: FormField::Status, reason: "un alta no entra homologada".into() }.into());
        }
        if let Some(p) = self.resource_problems(&r).into_iter().next() {
            return Err(self.refuse(&r, p));
        }
        self.add_noted(r, at, costing, note)
    }

    /// Modifica una ficha, con su precio. Es la única regla de edición: la usan la
    /// ficha, las celdas, los estados y cualquier comando. Lo que identifica al
    /// recurso (naturaleza, `uid`, alta, liga de origen) no cambia por aquí. Un
    /// cambio de costo o de su fecha, o quitar el precio, agrega su registro, con la
    /// fotografía de las fórmulas e índices que quedan (RN‑18). Devuelve `false` si no hay nada que
    /// cambiar. Si falla, nada cambia.
    pub fn update_resource(&mut self, new: Resource, meta: PriceMeta<'_>) -> Result<bool, DomainError> {
        let origin = self.resources.get(new.id).and_then(|r| r.origin.clone());
        self.update_linked(new, origin, meta)
    }

    /// Como [`Self::update_resource`], y deja la liga como se da: actualizar un recurso
    /// desde su biblioteca cambia sus datos y con qué se comparará la próxima vez.
    pub fn update_linked(
        &mut self,
        new: Resource,
        origin: Option<ResourceOrigin>,
        meta: PriceMeta<'_>,
    ) -> Result<bool, DomainError> {
        let old = self.resources.get(new.id).ok_or(DomainError::NotFound { what: "recursos", id: new.id.0 })?;
        let fail = |field, reason: &str| Err(FormProblem { field, reason: reason.into() }.into());
        if old.status == ResourceStatus::Merged {
            return Err(DomainError::Protected(format!(
                "«{}» está homologado; no se edita mientras no se revierta la homologación",
                old.code
            )));
        }
        if new.status == ResourceStatus::Merged || new.merged_into.is_some() {
            return fail(FormField::Status, "homologar es una operación aparte");
        }
        if new.kind != old.kind {
            return Err(DomainError::InvalidValue {
                field: "naturaleza",
                reason: "no se cambia en la ficha; use «Convertir a…»".into(),
            });
        }
        let new = Resource {
            uid: old.uid.clone(),
            created: old.created,
            updated: old.updated,
            origin,
            cost_origin: old.cost_origin,
            ..new
        };
        if new == *old {
            return Ok(false);
        }
        self.replace_with_price(Resource { updated: Some(whole_second(meta.at)), ..new }, meta)
    }

    /// Cambia la familia de varios recursos (RN‑31), todos o ninguno. No es una edición de
    /// la ficha: alcanza a los homologados y a los que traen algo por corregir de una obra
    /// anterior, porque si no su familia no se podría eliminar. Devuelve lo que tenían.
    pub fn set_families(&mut self, items: Vec<ResourceFamily>) -> Result<Vec<ResourceFamily>, DomainError> {
        let mut old = Vec::with_capacity(items.len());
        for x in &items {
            let missing = DomainError::NotFound { what: "recursos", id: x.id.0 };
            let r = self.resources.get(x.id).ok_or(missing)?;
            if let Some(f) = x.family.filter(|f| self.families.get(*f).is_none()) {
                return Err(DomainError::NotFound { what: "familias", id: f });
            }
            old.push(ResourceFamily { id: x.id, family: r.family, updated: r.updated });
        }
        for x in items {
            self.resources.set_family(x.id, x.family, x.updated.map(whole_second));
        }
        Ok(old)
    }

    /// Elimina una familia sin subfamilias ni recursos (RN‑32: antes se mueven).
    pub fn remove_family(&mut self, id: u64) -> Result<Family, DomainError> {
        let used = self.resources.all().iter().filter(|r| r.family == Some(id)).count();
        if used > 0 {
            let name = self.families.label(Some(id));
            return Err(DomainError::Protected(format!("«{name}» tiene {used} recurso(s); primero se mueven a otra")));
        }
        self.families.remove(id)
    }

    /// Convierte un recurso a otra naturaleza (RN‑09): sin información relacionada
    /// y con su clave libre allá. Los datos que no existen en el destino se pierden,
    /// ver [`Self::conversion_losses`].
    pub fn convert_resource(
        &mut self,
        id: ResourceId,
        kind: ResourceKind,
        subkind: Option<ResourceSubkind>,
        meta: PriceMeta<'_>,
    ) -> Result<(), DomainError> {
        let r = self.resources.get(id).ok_or(DomainError::NotFound { what: "recursos", id: id.0 })?;
        if r.kind == kind {
            return Err(DomainError::InvalidValue {
                field: "naturaleza",
                reason: format!("«{}» ya está en {}", r.code, kind.catalog_label()),
            });
        }
        if let Some(why) = self.conversion_block(r) {
            return Err(DomainError::Protected(why));
        }
        let new = Resource { updated: Some(whole_second(meta.at)), ..self.converted(r, kind, subkind) };
        self.replace_with_price(new, meta).map(drop)
    }

    /// Comprueba la ficha nueva, la pone y registra su precio si cambió.
    fn replace_with_price(&mut self, new: Resource, meta: PriceMeta<'_>) -> Result<bool, DomainError> {
        if let Some(p) = self.resource_problems(&new).into_iter().next() {
            return Err(self.refuse(&new, p));
        }
        let old = self.resources.get(new.id).and_then(|r| r.price);
        // Quitar el precio, donde la ficha no lo exige, también es un cambio (RN‑18).
        let record = if new.price != old {
            let rec = PriceRecord { id: self.prices.next_id, ..self.record(&new, new.price, old, meta)? };
            // Todo lo que puede fallar, antes de cambiar la ficha.
            rec.check()?;
            Some(rec)
        } else {
            None
        };
        self.prices.note_unit(self.resources.get(new.id), &new);
        self.resources.swap(new)?;
        if let Some(rec) = record {
            self.prices.push(rec)?;
        }
        Ok(true)
    }

    /// El error de una ficha rechazada; el de clave repetida dice con cuál choca.
    fn refuse(&self, r: &Resource, p: FormProblem) -> DomainError {
        match self.resources.occupant(r).filter(|_| p.field == FormField::Code) {
            Some(x) => DomainError::DuplicateCode {
                catalog: r.kind.catalog_label(),
                code: r.code.clone(),
                existing: self.resources.get(x).map(|x| x.code.clone()).unwrap_or_default(),
            },
            None => p.into(),
        }
    }

    /// Cómo está un recurso ahora (exista o no), para poder regresarlo.
    pub fn state_of(&self, id: ResourceId) -> ResourceState {
        ResourceState {
            id,
            resource: self.resources.get(id).cloned(),
            records: self.prices.of(id).map(|h| h.records().to_vec()).unwrap_or_default(),
            marks: self.resources.legacy_duplicates().clone(),
            written_for: self.prices.written_for.get(&id).cloned(),
            currencies: self.currency_codes(),
        }
    }

    /// El archivo tiene ahora lo mismo que este catálogo. Desde aquí, deshacer deja
    /// constancia en lugar de borrar lo que ya está guardado.
    pub fn mark_saved(&mut self) {
        self.resources.mark_saved();
        self.prices.mark_saved();
    }

    /// Regresa un recurso a un estado anterior (deshacer o rehacer).
    ///
    /// - Lo que no ha llegado al archivo se quita o se repone tal cual, marca de
    ///   repetición incluida.
    /// - Un registro de precio que ya está en el archivo se queda, y se agrega uno
    ///   `deshacer` con el precio que regresa (RN‑20).
    /// - Una eliminación ya guardada se deshace con el mismo id y `uid` y con su
    ///   historial completo, en registros nuevos con la nota «restaurado» (§8.7).
    /// - Un alta con información que el archivo protege no se puede quitar: queda
    ///   inactiva (RN‑45).
    ///
    /// Si falla, nada cambia.
    pub fn return_to(
        &mut self,
        state: ResourceState,
        at: DateTime<Utc>,
        costing: Costing,
    ) -> Result<Returned, DomainError> {
        let ResourceState { id, resource, records, marks, written_for, .. } = state;
        let Some(r) = resource else {
            return match self.remove_resource(id) {
                Ok(_) | Err(DomainError::NotFound { .. }) => Ok(Returned::Same),
                Err(DomainError::Protected(why)) => {
                    let r = self.resources.get(id).cloned().expect("está protegido, luego existe");
                    if r.status == ResourceStatus::Active {
                        self.resources.swap(Resource {
                            status: ResourceStatus::Inactive,
                            updated: Some(whole_second(at)),
                            ..r
                        })?;
                    }
                    Ok(Returned::Deactivated(why))
                }
                Err(e) => Err(e),
            };
        };
        let now = self.prices.of(id).map(|h| h.records().to_vec()).unwrap_or_default();
        let exists = self.resources.get(id).is_some();
        let common = now.iter().zip(&records).take_while(|(a, b)| a.id == b.id).count();
        let current = self.resources.get(id).and_then(|r| r.price);
        enum Plan {
            /// Quitar lo que sobra y reponer lo que falta.
            Exact,
            /// Conservar el historial y agregar esto.
            Append(Vec<PriceRecord>),
        }
        let kept = now[common..].iter().any(|x| self.prices.in_file.contains(&x.id));
        let gone = records[common..].iter().any(|x| self.prices.erased.contains(&x.id));
        let plan = if !exists && gone {
            Plan::Append(records.iter().map(restored).collect())
        } else if (kept || gone) && r.price != current {
            // Si el precio que regresa salió de una cotización, su registro lo sigue
            // diciendo: rehacer no puede perder de dónde salió (RN‑41).
            let source = records.last().filter(|x| r.price.is_some() && x.captured() == r.price).and_then(|x| {
                x.quote_line.filter(|l| self.quote_lines.get(*l).is_some()).map(|l| (l, x.note.as_str()))
            });
            let (quote_line, note) = source.map_or((None, ""), |(l, note)| (Some(l), note));
            let meta = PriceMeta { quote_line, note, ..PriceMeta::new(PriceChange::Undo, at, costing) };
            Plan::Append(vec![self.record(&r, r.price, current, meta)?])
        } else if kept || gone {
            Plan::Append(Vec::new())
        } else {
            Plan::Exact
        };
        if let Plan::Append(list) = &plan {
            for (x, id) in list.iter().zip(self.prices.next_id..) {
                PriceRecord { id, ..x.clone() }.check()?;
            }
        }
        // Sus familias, proveedor y campos siguen existiendo: cada paso se deshace en
        // el orden contrario al que se hizo.
        self.check_links(&r)?;
        // Un precio que ya no se puede leer en su moneda no regresa con el recurso
        // eliminado ([`Self::keep_readings`]): su historial dice que quedó sin él.
        let lost = records.last().and_then(PriceRecord::captured).filter(|_| !exists && r.price.is_none());
        let lost =
            lost.map(|p| self.record(&r, None, Some(p), PriceMeta::new(PriceChange::Undo, at, costing))).transpose()?;
        // Un registro que cita un renglón que no pudo regresar se queda sin la cita.
        let cited = |x: PriceRecord, c: &Self| PriceRecord {
            quote_line: x.quote_line.filter(|l| c.quote_lines.get(*l).is_some()),
            ..x
        };
        self.prices.set_written_for(&r, written_for);
        self.resources.put_back(r, &marks)?;
        let returned = match plan {
            Plan::Exact => {
                self.prices.rewind(id, common);
                for x in records.into_iter().skip(common) {
                    let x = cited(x, self);
                    self.prices.put_back(x)?;
                }
                Returned::Same
            }
            Plan::Append(list) => {
                for x in list {
                    let x = cited(x, self);
                    self.prices.push(x)?;
                }
                Returned::Recorded
            }
        };
        if let Some(x) = lost {
            self.prices.push(x)?;
        }
        Ok(returned)
    }

    /// Sustituye la ficha. El precio no se cambia por aquí: deja historial con
    /// [`Self::set_price`].
    pub fn replace_resource(&mut self, r: Resource) -> Result<Resource, DomainError> {
        self.check_links(&r)?;
        if self.resources.get(r.id).is_some_and(|old| old.price != r.price) {
            return Err(DomainError::InvalidValue {
                field: "precio",
                reason: "un cambio de precio debe dejar historial".into(),
            });
        }
        // §8.6: un homologado y el que lo sustituye son de la misma naturaleza.
        if self.resources.get(r.id).is_some_and(|old| old.kind != r.kind)
            && let Some(x) = self.resources.all().iter().find(|x| x.merged_into == Some(r.id))
        {
            return Err(DomainError::Protected(format!(
                "«{}» no cambia de naturaleza: «{}» está homologado en él",
                r.code, x.code
            )));
        }
        self.resources.replace(r)
    }

    /// RN‑19: recursos cuyo último registro no coincide con los datos
    /// capturados de la ficha, o con precio y sin registros. Agrega un registro
    /// `correccion` a cada uno **sin cambiar el precio** y devuelve sus claves.
    /// Los que no se pueden registrar (les falta un costo obligatorio o su costo base
    /// queda fuera de rango) salen en la segunda lista.
    pub fn reconcile_prices(&mut self, at: DateTime<Utc>, costing: Costing) -> (Vec<String>, Vec<String>) {
        let empty = PriceHistory::default();
        let pending: Vec<ResourceId> = self
            .resources
            .all()
            .iter()
            .filter(|r| !self.prices.of(r.id).unwrap_or(&empty).matches(r.price.as_ref()))
            .map(|r| r.id)
            .collect();
        let (mut fixed, mut left) = (Vec::new(), Vec::new());
        for id in pending {
            let r = self.resources.get(id).expect("existe");
            let previous = self.prices.of(id).and_then(PriceHistory::last).and_then(PriceRecord::captured);
            let meta = PriceMeta::new(PriceChange::Correction, at, costing);
            // Si el costo es obligatorio y no está, lo que falta es el dato: solo se
            // avisa. Donde puede faltar, el registro dice que ya no hay precio.
            let absent = r.price.is_none() && r.needs_cost();
            let rec = (!absent).then(|| self.record(r, r.price, previous, meta).ok()).flatten();
            let code = r.code.clone();
            match rec.map(|x| self.prices.push(x)) {
                Some(Ok(_)) => fixed.push(code),
                _ => left.push(code),
            }
        }
        (fixed, left)
    }

    /// Motivos por los que no se pueden poner esas monedas: algo se quedaría sin la
    /// suya. Una cotización es lo que ofreció un proveedor y solo guarda si está
    /// en la nacional o en la extranjera; con otro código diría algo que nadie
    /// ofreció, igual que si se quitara su moneda. Vale también si está anulada o
    /// si el código anterior está mal escrito (D-070).
    pub fn currency_blocks(&self, new: &CurrencySet) -> Vec<String> {
        let mut out = Vec::new();
        let removed = new.foreign.is_none();
        if removed {
            let mut used = self.resources.all().iter().filter(|r| r.price.is_some_and(|p| p.foreign.is_some()));
            if let Some(r) = used.next() {
                out.push(format!(
                    "no se puede quitar la moneda extranjera: {} recurso(s) tienen costo en ella, como «{}»",
                    1 + used.count(),
                    r.code
                ));
            }
        }
        for (part, role) in [(CostPart::National, CurrencyRole::National), (CostPart::Foreign, CurrencyRole::Foreign)] {
            let quotes = self.quotes.all().iter().filter(|q| q.currency == part).count();
            if quotes == 0 {
                continue;
            }
            if removed && part == CostPart::Foreign {
                out.push(format!("no se puede quitar la moneda extranjera: {quotes} cotización(es) están en ella"));
            } else if let Some((old, new)) = self.currencies.replaced(new, role) {
                out.push(format!(
                    "no se puede cambiar la moneda {} de {old} a {new}: {quotes} cotización(es) están en {old}",
                    part.key()
                ));
            }
        }
        out
    }

    /// Los códigos de la moneda nacional y de la extranjera.
    pub fn currency_codes(&self) -> (String, Option<String>) {
        let c = &self.currencies;
        (c.national.code.clone(), c.foreign.as_ref().map(|f| f.code.clone()))
    }

    /// Los precios que `new` haría leer en otra moneda.
    pub fn prices_read_as(&self, new: &CurrencySet) -> BTreeMap<ResourceId, CapturedPrice> {
        let national = self.currencies.replaced(new, CurrencyRole::National).is_some();
        let foreign = self.currencies.replaced(new, CurrencyRole::Foreign).is_some();
        let read = |p: &CapturedPrice| national && p.national.is_some() || foreign && p.foreign.is_some();
        self.resources.all().iter().filter_map(|r| r.price.filter(read).map(|p| (r.id, p))).collect()
    }

    /// Regresa unas monedas que la obra ya tuvo (deshacer), sin volver a
    /// comprobarlas, y devuelve las que había.
    pub fn restore_currencies(&mut self, old: CurrencySet) -> CurrencySet {
        std::mem::replace(&mut self.currencies, old)
    }

    /// Cambia las monedas y devuelve las anteriores. Solo cambian los costos
    /// derivados: ni los precios capturados ni su historial (RN‑16). Se rechaza si
    /// algo se quedaría sin su moneda o si un costo base ya no se podría expresar
    /// en la moneda de la obra; entonces nada cambia.
    pub fn set_currencies(&mut self, new: CurrencySet) -> Result<CurrencySet, DomainError> {
        new.check()?;
        let fail = |reason: String| Err(DomainError::InvalidValue { field: "monedas", reason });
        let blocks = self.currency_blocks(&new);
        if !blocks.is_empty() {
            return fail(blocks.join("; "));
        }
        let old = std::mem::replace(&mut self.currencies, new);
        let lost = self.resources.all().iter().find(|r| {
            let base = |p| self.price_snapshot(r, RoundingStrategy::default()).base_cost(&p);
            r.price.is_some_and(|p| base(p).is_err())
        });
        if let Some(r) = lost {
            let reason = format!("con esos tipos de cambio el costo base de «{}» queda fuera de rango", r.code);
            self.currencies = old;
            return fail(reason);
        }
        Ok(old)
    }

    // ------------------------------------------------ eliminación (RN‑44, RN‑45)

    /// Información relacionada que impide eliminar un recurso (RN‑44). El historial
    /// cuenta cuando el recurso ha tenido más de un precio. Los usos en matrices son
    /// de M1.3.
    pub fn related_info(&self, id: ResourceId) -> Vec<RelatedInfo> {
        let mut out = Vec::new();
        if self.prices.of(id).is_some_and(PriceHistory::has_several_prices) {
            out.push(RelatedInfo::PriceHistory);
        }
        if self.quote_lines.all().iter().any(|l| l.resource == id) {
            out.push(RelatedInfo::Quotes);
        }
        if self.attachments.all().iter().any(|a| a.owner == AttachmentOwner::Resource(id)) {
            out.push(RelatedInfo::Attachments);
        }
        let in_merge = |m: &MergeRecord| m.target == id || m.sources.iter().any(|s| s.resource == id);
        if self.merges.all().iter().any(in_merge) {
            out.push(RelatedInfo::Merges);
        }
        out
    }

    /// Elimina un recurso sin información relacionada, con su historial.
    /// En cualquier otro caso lo rechaza con el motivo: se desactiva.
    pub fn remove_resource(&mut self, id: ResourceId) -> Result<Resource, DomainError> {
        let r = self.resources.get(id).ok_or(DomainError::NotFound { what: "recursos", id: id.0 })?;
        if r.status == ResourceStatus::Merged {
            return Err(DomainError::Protected(format!("«{}» está homologado; no se elimina", r.code)));
        }
        let why = self.related_info(id);
        if !why.is_empty() {
            let list: Vec<_> = why.into_iter().map(RelatedInfo::label).collect();
            return Err(DomainError::Protected(format!(
                "«{}» tiene {}; no se elimina, se desactiva",
                r.code,
                list.join(", ")
            )));
        }
        let r = self.resources.remove(id)?;
        self.prices.by_resource.remove(&id);
        Ok(r)
    }

    // ------------------------------------------------ coherencia

    /// Referencias de una ficha a otras entidades y tipo de sus valores.
    fn check_links(&self, r: &Resource) -> Result<(), DomainError> {
        match self.link_problems(r).into_iter().next() {
            Some(p) => Err(DomainError::InvalidResource { label: format!("«{}»", r.code), reason: p.reason }),
            None => Ok(()),
        }
    }

    /// Comprueba las referencias entre entidades y las reglas que cruzan varias.
    /// Se usa al abrir y antes de guardar.
    pub fn check(&self) -> Result<(), DomainError> {
        self.currencies.check()?;
        let missing = |what, id| Err(DomainError::NotFound { what, id });
        let mut names = BTreeSet::new();
        for s in self.suppliers.all() {
            if !names.insert(s.name_norm()) {
                return Err(DomainError::InvalidValue {
                    field: "nombre del proveedor",
                    reason: format!("«{}» ya existe", s.name),
                });
            }
        }
        let mut fields = BTreeSet::new();
        for f in self.fields.all() {
            if !fields.insert((f.scope, norm_v1(&f.name))) {
                return Err(DomainError::InvalidValue {
                    field: "campo del catálogo",
                    reason: format!("«{}» está repetido", f.name),
                });
            }
        }
        for r in self.resources.all() {
            self.check_links(r)?;
        }
        for q in self.quotes.all() {
            if self.suppliers.get(q.supplier).is_none() {
                return missing(Supplier::WHAT, q.supplier);
            }
        }
        for l in self.quote_lines.all() {
            if self.quotes.get(l.quote).is_none() {
                return missing(Quote::WHAT, l.quote);
            }
            if self.resources.get(l.resource).is_none() {
                return missing("recursos", l.resource.0);
            }
        }
        for (id, h) in &self.prices.by_resource {
            if self.resources.get(*id).is_none() {
                return missing("recursos", id.0);
            }
            for l in h.records().iter().filter_map(|r| r.quote_line) {
                match self.quote_lines.get(l) {
                    None => return missing(QuoteLine::WHAT, l),
                    Some(x) if x.resource != *id => {
                        return Err(DomainError::InvalidValue {
                            field: "historial de precios",
                            reason: format!(
                                "un precio del recurso {id} dice que salió del renglón {l}, que es de otro"
                            ),
                        });
                    }
                    Some(_) => {}
                }
            }
        }
        for m in self.merges.all() {
            for id in m.sources.iter().map(|s| s.resource).chain([m.target]) {
                if self.resources.get(id).is_none() {
                    return missing("recursos", id.0);
                }
            }
        }
        for a in self.attachments.all() {
            match a.owner {
                AttachmentOwner::Resource(id) if self.resources.get(id).is_none() => return missing("recursos", id.0),
                AttachmentOwner::Supplier(id) if self.suppliers.get(id).is_none() => {
                    return missing(Supplier::WHAT, id);
                }
                AttachmentOwner::Quote(id) if self.quotes.get(id).is_none() => return missing(Quote::WHAT, id),
                _ => {}
            }
        }
        Ok(())
    }
}

/// Copia de un registro de un recurso eliminado, para reponerlo.
fn restored(x: &PriceRecord) -> PriceRecord {
    const NOTE: &str = "restaurado";
    let note = match x.note.as_str() {
        "" | NOTE => NOTE.to_string(),
        old => format!("{old} ({NOTE})"),
    };
    PriceRecord { note, ..x.clone() }
}

/// Fecha y hora sin fracciones de segundo, como se guarda en el archivo: así lo
/// que hay en memoria es igual a lo que se lee después.
pub fn whole_second(t: DateTime<Utc>) -> DateTime<Utc> {
    use chrono::SubsecRound;
    t.trunc_subsecs(0)
}

/// Datos que acompañan a un registro de precio.
#[derive(Clone, Copy, Debug)]
pub struct PriceMeta<'a> {
    pub origin: PriceChange,
    pub at: DateTime<Utc>,
    pub costing: Costing,
    pub quote_line: Option<u64>,
    pub note: &'a str,
}

impl PriceMeta<'_> {
    pub fn new(origin: PriceChange, at: DateTime<Utc>, costing: Costing) -> Self {
        Self { origin, at, costing, quote_line: None, note: "" }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::currency::Currency;
    use crate::money::Money;
    use crate::price::tests::date;
    use crate::purchasing::{AttachmentBlob, TaxMode};
    use crate::resource::tests::{res, uid};
    use rust_decimal_macros::dec;

    pub(crate) const NOW: DateTime<Utc> = DateTime::UNIX_EPOCH;
    /// Regla de prueba: el costo final de una fórmula es un error con su texto. La
    /// de verdad está en `neodapus-calc`, que este crate no puede usar.
    pub(crate) const R: Costing = Costing { rounding: RoundingStrategy::HalfAwayFromZero, rule };

    fn rule(s: &PriceSnapshot, p: &CapturedPrice) -> Result<CostResult, DomainError> {
        let base = s.base_cost(p)?;
        let failed = || format!("sin evaluar: {}{}", s.formula_national, s.formula_foreign);
        Ok(CostResult { base, final_cost: if s.is_plain() { Ok(base) } else { Err(failed()) } })
    }

    pub(crate) fn price(v: rust_decimal::Decimal) -> CapturedPrice {
        CapturedPrice { national: Some(Money(v)), foreign: None, date: date(2027, 1, 5) }
    }

    /// El precio de un registro que lo tiene.
    pub(crate) fn cost(r: &PriceRecord) -> &RecordedPrice {
        r.price.as_ref().expect("el registro tiene precio")
    }

    fn with_two() -> (Catalog, ResourceId, ResourceId) {
        let mut c = Catalog::default();
        let a = Resource { price: Some(price(dec!(10))), ..res(1, ResourceKind::Material, "A") };
        let a = c.add_resource(a, NOW, R).unwrap();
        let b = c.add_resource(res(2, ResourceKind::Material, "B"), NOW, R).unwrap();
        c.check().unwrap();
        (c, a, b)
    }

    #[test]
    fn price_changes_leave_history() {
        let (mut c, a, b) = with_two();
        assert_eq!(c.prices.of(a).unwrap().records()[0].origin, PriceChange::Created);
        assert!(c.prices.of(b).is_none(), "sin precio no hay registro");
        let meta = PriceMeta::new(PriceChange::Captured, NOW, R);
        assert_eq!(c.set_price(a, price(dec!(10.0)), meta).unwrap(), None, "mismo valor: no cambia");
        c.set_price(a, price(dec!(12)), meta).unwrap().unwrap();
        let h = c.prices.of(a).unwrap();
        assert_eq!(h.records().len(), 2);
        assert_eq!(h.last().unwrap().previous, Some(price(dec!(10))));
        assert_eq!(cost(h.last().unwrap()).base_cost.0, dec!(12));
        assert!(h.matches(c.resources.get(a).unwrap().price.as_ref()));
        // La ficha no cambia de precio sin historial.
        let r = Resource { price: Some(price(dec!(1))), ..c.resources.get(a).unwrap().clone() };
        assert!(c.replace_resource(r).is_err());
        // Costo extranjero sin moneda extranjera; y con ella, se divide.
        let foreign = CapturedPrice { foreign: Some(Money(dec!(10))), ..price(dec!(200)) };
        assert!(c.set_price(a, foreign, meta).is_err());
        c.currencies.foreign = Some(Currency::new("USD", dec!(0.05)));
        c.set_price(a, foreign, meta).unwrap();
        assert_eq!(cost(c.prices.of(a).unwrap().last().unwrap()).base_cost.0, dec!(400));
    }

    #[test]
    fn times_are_kept_in_whole_seconds_as_in_the_file() {
        let at = DateTime::from_timestamp(1_800_000_000, 987_654_321).unwrap();
        let mut c = Catalog::default();
        let r = Resource { price: Some(price(dec!(10))), ..res(1, ResourceKind::Material, "A") };
        let id = c.add_resource(r, at, R).unwrap();
        let whole = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        let r = c.resources.get(id).unwrap();
        assert_eq!((r.created, r.updated), (Some(whole), Some(whole)));
        assert_eq!(c.prices.of(id).unwrap().records()[0].recorded_at, whole);
    }

    #[test]
    fn the_target_of_a_merge_does_not_change_its_kind() {
        let (mut c, a, b) = with_two();
        let merged =
            Resource { status: ResourceStatus::Merged, merged_into: Some(a), ..c.resources.get(b).unwrap().clone() };
        c.replace_resource(merged).unwrap();
        let before = c.clone();
        let labor = Resource { kind: ResourceKind::Labor, ..c.resources.get(a).unwrap().clone() };
        let e = c.replace_resource(labor).unwrap_err().to_string();
        assert!(e.contains("«B» está homologado en él"), "{e}");
        assert_eq!(c, before);
        c.check().unwrap();
    }

    #[test]
    fn a_record_keeps_the_formula_and_the_result_of_its_rule() {
        let (mut c, a, _) = with_two();
        c.formulas.set(ResourceKind::Material, CostPart::National, "costo * 2").unwrap();
        let snap = c.price_snapshot(c.resources.get(a).unwrap(), R.rounding);
        assert_eq!(
            (snap.formula_national.as_str(), snap.formula_national_source),
            ("costo * 2", FormulaSource::General)
        );
        // Con error de fórmula el precio sí se registra, con el motivo (RN‑26).
        c.set_price(a, price(dec!(12)), PriceMeta::new(PriceChange::Captured, NOW, R)).unwrap().unwrap();
        let last = c.prices.of(a).unwrap().last().unwrap();
        assert_eq!(
            (cost(last).base_cost.0, &cost(last).final_cost),
            (dec!(12), &Err("sin evaluar: costo * 2".to_string()))
        );
        assert_eq!(last.snapshot, snap);
        assert_eq!(c.resources.get(a).unwrap().price, Some(price(dec!(12))), "el costo capturado queda intacto");
        // Sin costo base no hay registro ni cambio.
        let foreign = CapturedPrice { foreign: Some(Money(dec!(1))), ..price(dec!(12)) };
        let before = c.clone();
        assert!(c.set_price(a, foreign, PriceMeta::new(PriceChange::Captured, NOW, R)).is_err());
        assert_eq!(c, before);
    }

    #[test]
    fn currencies_change_without_touching_prices_or_history() {
        let (mut c, a, _) = with_two();
        let usd = CurrencySet { foreign: Some(Currency::new("USD", dec!(0.05))), ..CurrencySet::default() };
        assert_eq!(c.set_currencies(usd.clone()).unwrap(), CurrencySet::default());
        let both = CapturedPrice { foreign: Some(Money(dec!(5))), ..price(dec!(10)) };
        c.set_price(a, both, PriceMeta::new(PriceChange::Captured, NOW, R)).unwrap();
        let before = c.clone();
        // Factor cero o negativo, sin la moneda en uso y fuera de rango: rechazados sin cambiar nada.
        let euro = |n, f| CurrencySet {
            project: Currency::new("EUR", rust_decimal::Decimal::ONE),
            national: Currency::new("MXN", n),
            foreign: Some(Currency::new("USD", f)),
        };
        let bad = [
            (euro(dec!(0), dec!(1)), "mayor que cero"),
            (euro(dec!(20), dec!(-1)), "negativo"),
            (CurrencySet::default(), "1 recurso(s) tienen costo en ella, como «A»"),
            (euro(dec!(0.000000000001), dec!(1)), "costo base de «A» queda fuera de rango"),
        ];
        for (set, why) in bad {
            let e = c.set_currencies(set).unwrap_err().to_string();
            assert!(e.contains(why), "{e}");
            assert_eq!(c, before);
        }
        c.set_currencies(euro(dec!(20), dec!(1.10))).unwrap();
        assert_eq!((&c.resources, &c.prices), (&before.resources, &before.prices));
        c.check().unwrap();
        // Una cotización en moneda extranjera también la necesita.
        let mut c = Catalog { currencies: usd, ..Catalog::default() };
        let s = c.suppliers.add(Supplier::new("P")).unwrap();
        let quote = Quote {
            id: 0,
            supplier: s,
            date: date(2027, 1, 1),
            valid_until: None,
            folio: String::new(),
            currency: CostPart::Foreign,
            default_tax_mode: TaxMode::Without,
            default_tax_rate: None,
            voided: false,
            notes: String::new(),
        };
        c.quotes.add(quote).unwrap();
        assert!(c.set_currencies(CurrencySet::default()).unwrap_err().to_string().contains("1 cotización(es)"));
    }

    #[test]
    fn mismatched_price_gets_a_correction_without_changing_it() {
        let (mut c, a, b) = with_two();
        assert_eq!(c.reconcile_prices(NOW, R), (vec![], vec![]), "todo coincide");
        c.resources.set_price(a, Some(price(dec!(99))));
        c.resources.set_price(b, Some(price(dec!(5))));
        let (fixed, left) = c.reconcile_prices(NOW, R);
        assert_eq!((fixed, left), (vec!["A".to_string(), "B".to_string()], vec![]));
        let last = c.prices.of(a).unwrap().last().unwrap();
        assert_eq!(
            (last.origin, last.captured(), last.previous),
            (PriceChange::Correction, Some(price(dec!(99))), Some(price(dec!(10))))
        );
        assert_eq!(c.resources.get(a).unwrap().price, Some(price(dec!(99))), "el precio no cambia");
        assert_eq!(c.reconcile_prices(NOW, R), (vec![], vec![]), "una sola vez");
        // Con otro factor los resultados viejos difieren y eso no es un error (RN‑19).
        c.currencies.national = Currency::new("USD", dec!(2));
        assert_eq!(c.reconcile_prices(NOW, R), (vec![], vec![]));
    }

    #[test]
    fn related_information_prevents_deletion() {
        let (base, a, b) = with_two();
        // Solo el registro inicial: se elimina con él.
        let mut c = base.clone();
        c.remove_resource(a).unwrap();
        assert!(c.prices.is_empty() && c.resources.len() == 1);
        c.check().unwrap();
        // Con cambio de precio.
        let mut c = base.clone();
        c.set_price(a, price(dec!(12)), PriceMeta::new(PriceChange::Captured, NOW, R)).unwrap();
        assert_eq!(c.related_info(a), [RelatedInfo::PriceHistory]);
        assert!(c.remove_resource(a).unwrap_err().to_string().contains("se desactiva"));
        // Con cotización.
        let mut c = base.clone();
        let s = c.suppliers.add(Supplier::new("P")).unwrap();
        let q = c
            .quotes
            .add(Quote {
                id: 0,
                supplier: s,
                date: date(2027, 1, 1),
                valid_until: None,
                folio: String::new(),
                currency: CostPart::National,
                default_tax_mode: TaxMode::Without,
                default_tax_rate: None,
                voided: false,
                notes: String::new(),
            })
            .unwrap();
        c.quote_lines
            .add(QuoteLine {
                id: 0,
                quote: q,
                resource: a,
                sort_index: 0,
                supplier_description: String::new(),
                quoted_unit: "pza".into(),
                original_price: Money(dec!(1)),
                tax_mode: TaxMode::Without,
                tax_rate: None,
                unit_factor: dec!(1),
                net_price: None,
                comparable_price: None,
            })
            .unwrap();
        assert_eq!(c.related_info(a), [RelatedInfo::Quotes]);
        assert!(c.remove_resource(a).is_err());
        // Con adjunto.
        let mut c = base.clone();
        c.attachments
            .add(Attachment {
                id: 0,
                owner: AttachmentOwner::Resource(a),
                file_name: "ficha.pdf".into(),
                media_type: "application/pdf".into(),
                hash_algorithm: "sha256".into(),
                hash: "x".into(),
                added: NOW,
                description: String::new(),
                data: AttachmentBlob::new(vec![1, 2, 3]),
            })
            .unwrap();
        assert_eq!(c.related_info(a), [RelatedInfo::Attachments]);
        assert!(c.remove_resource(a).is_err());
        // En una homologación, aunque esté revertida: destino y origen.
        let mut c = base;
        c.merges
            .add(MergeRecord {
                id: 0,
                target: a,
                merged_at: NOW,
                reverted_at: Some(NOW),
                note: String::new(),
                sources: vec![MergeSource {
                    resource: b,
                    previous_status: ResourceStatus::Active,
                    moved_uses: "[]".into(),
                }],
            })
            .unwrap();
        for id in [a, b] {
            assert_eq!(c.related_info(id), [RelatedInfo::Merges]);
            assert!(c.remove_resource(id).is_err());
        }
        let r =
            Resource { status: ResourceStatus::Merged, merged_into: Some(a), ..c.resources.get(b).unwrap().clone() };
        c.replace_resource(r).unwrap();
        assert!(c.remove_resource(b).unwrap_err().to_string().contains("homologado"));
    }

    #[test]
    fn broken_references_are_detected() {
        let (base, a, _) = with_two();
        let change = |f: &dyn Fn(&mut Resource)| {
            let mut c = base.clone();
            let mut r = c.resources.get(a).unwrap().clone();
            f(&mut r);
            c.resources.replace(r).unwrap();
            c.check()
        };
        assert!(change(&|r| r.family = Some(9)).is_err());
        assert!(change(&|r| r.supplier = Some(9)).is_err());
        assert!(
            change(&|r| {
                r.values.insert(9, ResourceValue::Flag(true));
            })
            .is_err()
        );
        assert!(
            change(&|r| {
                r.status = ResourceStatus::Merged;
                r.merged_into = Some(ResourceId(99));
            })
            .is_err()
        );
        let mut c = base.clone();
        let field = ResourceField {
            id: 0,
            sort_index: 0,
            scope: Some(ResourceKind::Material),
            name: "Calibre".into(),
            kind: ResourceFieldKind::Number,
            decimals: 0,
            expression: String::new(),
        };
        let f = c.fields.add(field.clone()).unwrap();
        let mut r = c.resources.get(a).unwrap().clone();
        r.values.insert(f, ResourceValue::Text("12".into()));
        assert!(c.replace_resource(r.clone()).is_err(), "tipo equivocado");
        r.values.insert(f, ResourceValue::Number(dec!(12)));
        c.replace_resource(r).unwrap();
        c.check().unwrap();
        let labor =
            Resource { values: [(f, ResourceValue::Number(dec!(1)))].into(), ..res(3, ResourceKind::Labor, "MO") };
        assert!(c.add_resource(labor, NOW, R).is_err(), "campo de otra naturaleza");
        c.fields.add(ResourceField { name: "CALIBRE".into(), ..field.clone() }).unwrap();
        assert!(c.check().is_err(), "nombre repetido en el mismo alcance");
        assert!(c.fields.add(ResourceField { kind: ResourceFieldKind::Formula, ..field }).is_err());
        let mut c = base;
        c.suppliers.add(Supplier::new("Uno")).unwrap();
        c.suppliers.add(Supplier::new("UNO")).unwrap();
        assert!(c.check().is_err());
        assert_eq!(uid(1).len(), 36);
    }
}
