//! Campos personalizados del catálogo (RN‑64 a RN‑68 y `docs/DISEÑO_M1.2.md` §5.12):
//! su definición, los nombres que se admiten, cuánto mide un texto y cuándo un valor pasa
//! de un campo a otro.
//!
//! Una definición mal formada que viene de otro programa no impide abrir el archivo: se
//! conserva como vino y [`ResourceField::problems`] dice qué tiene. Lo nuevo sí cumple todo.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, whole_second};
use crate::check::{check_text, is_invisible};
use crate::columns::ResourceColumn;
use crate::currency::{CostPart, MAX_FORMULA_CHARS, is_currency_code};
use crate::error::DomainError;
use crate::form::FormField;
use crate::norm::norm_v1;
use crate::resource::{Resource, ResourceId, ResourceKind, ResourceStatus, ResourceValue};
use crate::table::Entity;

/// Largo máximo del nombre de un campo.
pub const MAX_FIELD_NAME: usize = 80;
/// Longitud de un campo de texto nuevo, si no se cambia (manual, págs. 35 y 38).
pub const DEFAULT_TEXT_LENGTH: usize = 256;
/// La longitud más grande que se puede poner. También la de los campos de texto anteriores a
/// M1.2.8, que no guardaban ninguna.
pub const MAX_TEXT_LENGTH: usize = 2000;
/// Largo máximo de la descripción y del comentario de un campo.
pub const MAX_FIELD_DESCRIPTION: usize = 256;
pub const MAX_FIELD_COMMENT: usize = 2000;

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
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Texto",
            Self::Number => "Número",
            Self::Date => "Fecha",
            Self::Flag => "Sí/No",
            Self::Formula => "Calculado",
        }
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
    /// Los que llevan formato: un número o el resultado de una fórmula.
    pub fn is_numeric(self) -> bool {
        matches!(self, Self::Number | Self::Formula)
    }
}

/// Cómo se enseña un número (manual, págs. 35 y 38).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FieldFormat {
    #[default]
    Plain,
    /// Se guarda 12.5 y se ve 12.5%.
    Percent,
    /// Un importe en la moneda del campo. No se convierte nunca.
    Currency,
    /// Uno que este programa no conoce: se conserva como vino.
    Unknown(String),
}

impl FieldFormat {
    pub const ALL: [FieldFormat; 3] = [Self::Plain, Self::Percent, Self::Currency];
    /// Clave con que se guarda. Un campo que no es numérico no lleva formato.
    pub fn key(&self) -> &str {
        match self {
            Self::Plain => "",
            Self::Percent => "porcentaje",
            Self::Currency => "moneda",
            Self::Unknown(k) => k,
        }
    }
    pub fn from_key(k: &str) -> Self {
        Self::ALL.into_iter().find(|f| f.key() == k).unwrap_or_else(|| Self::Unknown(k.to_string()))
    }
    pub fn label(&self) -> &str {
        match self {
            Self::Plain => "Numérico",
            Self::Percent => "Porcentaje",
            Self::Currency => "Moneda",
            Self::Unknown(k) => k,
        }
    }
}

/// Campo personalizado del catálogo. Distinto de los de la hoja.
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
    pub description: String,
    pub comment: String,
    /// Longitud de un texto, en puntos de código. Se conserva tal como vino en el archivo.
    pub max_length: Option<i64>,
    pub format: FieldFormat,
    /// Código ISO 4217 del formato Moneda.
    pub currency: String,
}

impl Entity for ResourceField {
    const WHAT: &'static str = "campos del catálogo";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    /// Lo que se exige también a una definición guardada. Lo demás está en [`Self::problems`].
    fn check(&self) -> Result<(), DomainError> {
        if self.decimals > crate::money::MAX_INPUT_DECIMALS as u32 {
            return Err(DomainError::InvalidValue {
                field: "campo del catálogo",
                reason: "tiene demasiados decimales".into(),
            });
        }
        Ok(())
    }
}

impl ResourceField {
    /// Un campo nuevo, con los valores iniciales de su tipo.
    pub fn new(scope: Option<ResourceKind>, name: impl Into<String>, kind: ResourceFieldKind) -> Self {
        Self {
            id: 0,
            sort_index: 0,
            scope,
            name: name.into(),
            kind,
            decimals: if kind.is_numeric() { 2 } else { 0 },
            expression: String::new(),
            description: String::new(),
            comment: String::new(),
            max_length: (kind == ResourceFieldKind::Text).then_some(DEFAULT_TEXT_LENGTH as i64),
            format: FieldFormat::Plain,
            currency: String::new(),
        }
    }

    /// `true` si el campo vale para un recurso de esa naturaleza (RN‑64).
    pub fn applies_to(&self, kind: ResourceKind) -> bool {
        self.scope.is_none_or(|k| k == kind)
    }

    /// «Todos los recursos» o el nombre de la naturaleza.
    pub fn scope_label(&self) -> &'static str {
        self.scope.map_or("Todos los recursos", ResourceKind::catalog_label)
    }

    /// El nombre con su moneda, si lleva: «Flete (USD)».
    pub fn title(&self) -> String {
        if self.format == FieldFormat::Currency && self.kind.is_numeric() {
            let code = if self.currency.is_empty() { "sin moneda" } else { &self.currency };
            format!("{} ({code})", self.name)
        } else {
            self.name.clone()
        }
    }

    /// La longitud de un campo de texto bien definido.
    pub fn text_length(&self) -> Option<usize> {
        let n = usize::try_from(self.max_length?).ok()?;
        (self.kind == ResourceFieldKind::Text && (1..=MAX_TEXT_LENGTH).contains(&n)).then_some(n)
    }

    /// Lo que está mal en la definición, sin contar si su fórmula se entiende (eso lo dice
    /// `neodapus-calc`). Vacío si se puede usar.
    pub fn problems(&self) -> Vec<String> {
        use ResourceFieldKind as K;
        let mut out = Vec::new();
        if let Err(e) = check_field_name(&self.name, self.scope) {
            out.push(e);
        }
        if self.kind == K::Text && self.text_length().is_none() {
            out.push(match self.max_length {
                Some(n) => format!("su longitud es {n} y va de 1 a {MAX_TEXT_LENGTH}"),
                None => "no dice su longitud".into(),
            });
        }
        match &self.format {
            FieldFormat::Plain => {}
            FieldFormat::Unknown(k) => out.push(format!("su formato «{k}» no se conoce")),
            f if !self.kind.is_numeric() => {
                out.push(format!("un campo de tipo {} no lleva formato {}", self.kind.label(), f.label()));
            }
            FieldFormat::Currency if self.currency.is_empty() => out.push("le falta la moneda".into()),
            FieldFormat::Currency if !is_currency_code(&self.currency) || self.currency.len() != 3 => {
                out.push(format!("«{}» no es el código de una moneda", self.currency));
            }
            _ => {}
        }
        if self.kind == K::Formula && self.expression.trim().is_empty() {
            out.push("es calculado y no tiene fórmula".into());
        }
        if self.kind != K::Formula && !self.expression.trim().is_empty() {
            out.push("tiene una fórmula y no es calculado".into());
        }
        out
    }

    /// Todo lo que debe cumplir una definición nueva o cambiada, además de su fórmula.
    pub fn check_new(&self) -> Result<(), DomainError> {
        self.check()?;
        let bad = |reason: String| Err(DomainError::InvalidValue { field: "campo del catálogo", reason });
        if let Some(p) = self.problems().into_iter().next() {
            return bad(format!("«{}»: {p}", self.name));
        }
        if self.format != FieldFormat::Currency && !self.currency.is_empty() {
            return bad(format!("«{}» lleva moneda y su formato no es Moneda", self.name));
        }
        check_text("descripción del campo", &self.description, 0, MAX_FIELD_DESCRIPTION)?;
        check_text("comentario del campo", &self.comment, 0, MAX_FIELD_COMMENT)?;
        check_text("fórmula del campo", &self.expression, 0, MAX_FORMULA_CHARS)?;
        Ok(())
    }

    /// Comprueba un valor que se quiere poner: su tipo y, si es un texto, que quepa y que se
    /// pueda contar. No sirve para revisar lo que ya estaba guardado.
    pub fn check_new_value(&self, v: &ResourceValue) -> Result<(), DomainError> {
        let bad = |reason: String| Err(DomainError::InvalidValue { field: "campo personalizado", reason });
        if let Some(p) = self.problems().into_iter().next() {
            return bad(format!("«{}» está mal definido y no admite valores nuevos: {p}", self.name));
        }
        if self.kind == ResourceFieldKind::Formula {
            return bad(format!("«{}» es calculado; su valor no se captura", self.name));
        }
        if !self.kind.accepts(v) {
            return bad(format!("«{}» es de tipo {}", self.name, self.kind.label()));
        }
        match v {
            ResourceValue::Text(t) if t.contains('\0') => {
                bad(format!("«{}»: el texto trae un carácter nulo", self.name))
            }
            ResourceValue::Text(t) => match self.text_excess(t) {
                Some((n, max)) => {
                    bad(format!("«{}»: el texto mide {n} y el campo admite {max}; no se recorta", self.name))
                }
                None if t.is_empty() => bad(format!("«{}»: el texto está vacío", self.name)),
                None => Ok(()),
            },
            ResourceValue::Number(n) if n.abs() >= crate::money::MAX_ABS_VALUE || !crate::money::fits_decimals(*n) => {
                bad(format!("«{}»: el número está fuera de rango ({n})", self.name))
            }
            _ => Ok(()),
        }
    }

    /// Lo que mide un texto y lo que el campo admite, si no cabe.
    pub fn text_excess(&self, text: &str) -> Option<(usize, usize)> {
        let (n, max) = (text_length(text), self.text_length()?);
        (n > max).then_some((n, max))
    }
}

/// Cuánto mide un texto: sus puntos de código Unicode, como `length()` de SQLite. No son
/// bytes ni lo que el ojo ve como una letra.
pub fn text_length(text: &str) -> usize {
    text.chars().count()
}

/// Un texto como se guarda: sin espacios en los extremos y con los saltos de línea de un
/// solo carácter. No cambia nada más: un acento separado se queda separado. La usan la
/// captura, el pegado, la importación y la copia entre archivos.
pub fn clean_text(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n").trim().to_string()
}

// ---------------------------------------------------------------- nombres

/// Datos y funciones del sistema que se escriben en una fórmula sin corchetes, más los dos
/// de las fórmulas de costo, que ahí quieren decir otra cosa.
pub const RESERVED_WORDS: [&str; 17] = [
    "costo_mn",
    "costo_me",
    "costo_base",
    "costo_final",
    "peso",
    "indice1",
    "indice2",
    "indice3",
    "indice4",
    "indice5",
    "indice6",
    "redondear",
    "abs",
    "min",
    "max",
    "costo",
    "costo_nacional",
];

/// Para comparar con lo reservado no cuentan mayúsculas, acentos, espacios ni guiones bajos.
fn bare(text: &str) -> String {
    norm_v1(text).chars().filter(|c| *c != ' ' && *c != '_').collect()
}

/// Datos fijos de la ficha que solo tiene una naturaleza.
fn own_data(kind: ResourceKind) -> &'static [FormField] {
    use FormField as F;
    match kind {
        ResourceKind::Material => &[F::Brand, F::Country],
        ResourceKind::Labor => &[F::ImssClass],
        ResourceKind::Equipment => {
            &[F::Owner, F::Brand, F::Model, F::Plates, F::Serial, F::Capacity, F::UsefulLife, F::HoursUsed]
        }
        ResourceKind::Subcontract => &[F::Scope],
        _ => &[],
    }
}

/// El dato fijo que ya se llama así en los recursos donde vale el campo (RN‑66).
fn fixed_datum(name: &str, scope: Option<ResourceKind>) -> Option<String> {
    let key = bare(name);
    let columns = ResourceColumn::ALL.into_iter().chain([ResourceColumn::ReplacedBy]).map(ResourceColumn::label);
    let common = [FormField::Subkind, FormField::Inegi, FormField::Specs, FormField::Formula(CostPart::National)];
    let common = common.into_iter().chain([FormField::Formula(CostPart::Foreign)]);
    let kinds = ResourceKind::ALL.into_iter().filter(|k| scope.is_none_or(|s| s == *k));
    let own = kinds.flat_map(|k| own_data(k).iter().copied());
    columns.chain(common.chain(own).map(FormField::label)).find(|l| bare(l) == key).map(str::to_string)
}

/// Un nombre como se guarda: sin espacios en los extremos y con uno solo entre palabras. Lo
/// que no se admite no se quita: lo rechaza [`check_field_name`].
pub fn clean_field_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.trim().chars() {
        let space = c.is_whitespace() && !c.is_control() && !is_invisible(c);
        match (space, out.ends_with(' ')) {
            (true, true) => {}
            (true, false) => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

/// Reglas del nombre de un campo (RN‑66 y M1.2.8, detalle 10). Devuelve el motivo.
pub fn check_field_name(name: &str, scope: Option<ResourceKind>) -> Result<(), String> {
    let n = name.chars().count();
    if name.trim().is_empty() {
        return Err("le falta el nombre".into());
    }
    if n > MAX_FIELD_NAME {
        return Err(format!("su nombre mide {n} caracteres y se admiten {MAX_FIELD_NAME}"));
    }
    if let Some(c) = name.chars().find(|c| matches!(c, '[' | ']') || c.is_control() || is_invisible(*c)) {
        return Err(match c {
            '[' | ']' => "su nombre no puede llevar corchetes".into(),
            '\t' => "su nombre tiene un tabulador".into(),
            '\n' | '\r' => "su nombre tiene un salto de línea".into(),
            c => format!("su nombre tiene un carácter que no se admite (U+{:04X})", c as u32),
        });
    }
    if clean_field_name(name) != name {
        return Err("su nombre tiene espacios de más".into());
    }
    if !name.chars().any(char::is_alphanumeric) {
        return Err("su nombre necesita al menos una letra o un número".into());
    }
    let key = bare(name);
    if let Some(w) = RESERVED_WORDS.into_iter().find(|w| bare(w) == key) {
        return Err(format!("«{name}» es un nombre reservado: en las fórmulas, {w} es del sistema"));
    }
    if let Some(label) = fixed_datum(name, scope) {
        return Err(format!("«{name}» ya es un dato fijo de los recursos ({label})"));
    }
    Ok(())
}

/// Un nombre para reconocerlo en una fórmula o en otro archivo: no cuentan las mayúsculas ni
/// los espacios de los extremos; **sí** los acentos, la ñ y los espacios de en medio.
pub fn exact_name(name: &str) -> String {
    name.trim().chars().flat_map(char::to_lowercase).collect()
}

/// Dos campos que no caben juntos: el mismo nombre ([`norm_v1`]) y algún recurso en que
/// valen los dos (RN‑66 y M1.2.8, decisión 2).
pub fn names_clash(a: &ResourceField, b: &ResourceField) -> bool {
    let share = a.scope.is_none() || b.scope.is_none() || a.scope == b.scope;
    share && norm_v1(&a.name) == norm_v1(&b.name)
}

/// El campo con el nombre más parecido, para sugerirlo sin ponerlo.
pub fn similar_field<'a>(name: &str, fields: impl IntoIterator<Item = &'a ResourceField>) -> Option<&'a ResourceField> {
    let key = norm_v1(name);
    let plain = |s: &str| s.replace('ñ', "n");
    let near = |f: &ResourceField| {
        let other = norm_v1(&f.name);
        if other == key {
            return Some(0);
        }
        if plain(&other) == plain(&key) {
            return Some(1);
        }
        let d = distance(&plain(&key), &plain(&other));
        (d <= 1 + key.chars().count() / 5).then_some(1 + d)
    };
    fields.into_iter().filter_map(|f| near(f).map(|d| (d, f))).min_by_key(|(d, f)| (*d, f.id)).map(|(_, f)| f)
}

/// Letras que hay que cambiar, quitar o poner para pasar de un texto al otro.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let change = corner + usize::from(x != *y);
            corner = row[j + 1];
            row[j + 1] = change.min(corner + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

// ---------------------------------------------------------------- en el catálogo

/// Un texto guardado que no cabe en su campo. Se conserva completo y se avisa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlongText {
    pub resource: ResourceId,
    pub field: u64,
    pub length: usize,
    pub max: usize,
}

impl Catalog {
    /// Los campos que valen para una naturaleza, en su orden.
    pub fn fields_for(&self, kind: ResourceKind) -> Vec<&ResourceField> {
        self.fields_in_order().into_iter().filter(|f| f.applies_to(kind)).collect()
    }

    /// Todos los campos, en su orden.
    pub fn fields_in_order(&self) -> Vec<&ResourceField> {
        let mut out: Vec<&ResourceField> = self.fields.all().iter().collect();
        out.sort_by_key(|f| (f.sort_index, f.id));
        out
    }

    /// Los recursos que tienen un valor de ese campo, con cuál.
    pub fn values_of(&self, field: u64) -> impl Iterator<Item = (&Resource, &ResourceValue)> {
        self.resources.all().iter().filter_map(move |r| r.values.get(&field).map(|v| (r, v)))
    }

    /// Textos que miden más que la longitud de su campo. Solo llegan en un archivo que
    /// cambió otro programa.
    pub fn overlong_texts(&self) -> Vec<OverlongText> {
        let mut out = Vec::new();
        for r in self.resources.all() {
            for (id, v) in &r.values {
                if let ResourceValue::Text(t) = v
                    && let Some((length, max)) = self.fields.get(*id).and_then(|f| f.text_excess(t))
                {
                    out.push(OverlongText { resource: r.id, field: *id, length, max });
                }
            }
        }
        out
    }

    /// Pares de campos con el mismo nombre que valen para un mismo recurso: uno para
    /// «Todos» y otro para una naturaleza. Los admitía M1.2.7.
    pub fn clashing_fields(&self) -> Vec<(u64, u64)> {
        let all = self.fields.all();
        let pairs = all.iter().enumerate().flat_map(|(i, a)| all[i + 1..].iter().map(move |b| (a, b)));
        pairs.filter(|(a, b)| names_clash(a, b)).map(|(a, b)| (a.id, b.id)).collect()
    }
}

/// El valor de un campo en un recurso. `None` = sin capturar, que no es cero ni «No».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldEntry {
    pub resource: ResourceId,
    pub field: u64,
    pub value: Option<ResourceValue>,
}

/// Cómo estaban unos campos y unos valores antes de un cambio: con esto se deshace.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldState {
    /// `None` = el campo no existía.
    pub fields: Vec<(u64, Option<ResourceField>)>,
    pub values: Vec<FieldEntry>,
    /// Fecha de modificación de los recursos que cambiaron.
    pub updated: Vec<(ResourceId, Option<DateTime<Utc>>)>,
}

impl Catalog {
    /// Agrega un campo al final. Su fórmula la revisa `neodapus-calc`.
    pub fn add_field(&mut self, f: ResourceField) -> Result<u64, DomainError> {
        f.check_new()?;
        self.check_name_free(&f)?;
        self.fields.add(f)
    }

    /// Que ningún otro campo ocupe su nombre en los recursos donde vale.
    pub fn check_name_free(&self, f: &ResourceField) -> Result<(), DomainError> {
        match self.fields.all().iter().find(|x| x.id != f.id && names_clash(x, f)) {
            None => Ok(()),
            Some(x) => Err(DomainError::InvalidValue {
                field: "campo del catálogo",
                reason: format!("ya hay un campo «{}» en {}; no se repite", x.name, x.scope_label()),
            }),
        }
    }

    /// Quita un campo con sus valores (RN‑67), también los de recursos homologados.
    pub fn remove_field(&mut self, id: u64) -> Result<FieldState, DomainError> {
        let field = self.fields.remove(id)?;
        let items: Vec<ResourceId> = self.values_of(id).map(|(r, _)| r.id).collect();
        let values = items.into_iter().map(|r| self.swap_value(FieldEntry { resource: r, field: id, value: None }));
        Ok(FieldState { values: values.collect(), fields: vec![(id, Some(field))], updated: Vec::new() })
    }

    /// Pone o quita valores, todos o ninguno. Un valor igual al que ya está no cuenta.
    pub fn set_values(&mut self, items: Vec<FieldEntry>, at: DateTime<Utc>) -> Result<FieldState, DomainError> {
        let mut changes = Vec::with_capacity(items.len());
        for x in items {
            let missing = DomainError::NotFound { what: "recursos", id: x.resource.0 };
            let r = self.resources.get(x.resource).ok_or(missing)?;
            let f = self.fields.get(x.field).ok_or(DomainError::NotFound { what: ResourceField::WHAT, id: x.field })?;
            if r.values.get(&x.field) == x.value.as_ref() {
                continue;
            }
            if r.status == ResourceStatus::Merged {
                return Err(DomainError::Protected(format!(
                    "«{}» está homologado; sus campos solo se consultan",
                    r.code
                )));
            }
            if let Some(v) = &x.value {
                let bad = |e: DomainError| DomainError::InvalidResource {
                    label: format!("«{}»", r.code),
                    reason: match e {
                        DomainError::InvalidValue { reason, .. } => reason,
                        e => e.to_string(),
                    },
                };
                if !f.applies_to(r.kind) {
                    let reason = format!("el campo «{}» es de {}", f.name, f.scope_label());
                    return Err(DomainError::InvalidResource { label: format!("«{}»", r.code), reason });
                }
                f.check_new_value(v).map_err(bad)?;
            }
            changes.push(x);
        }
        let mut updated: Vec<(ResourceId, Option<DateTime<Utc>>)> = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for x in changes.iter().filter(|x| seen.insert(x.resource)) {
            updated.push((x.resource, self.resources.get(x.resource).and_then(|r| r.updated)));
        }
        let mut values: Vec<FieldEntry> = changes.into_iter().map(|x| self.swap_value(x)).collect();
        // Si una celda viene dos veces, al deshacer queda la primera.
        values.reverse();
        for (id, _) in &updated {
            self.resources.set_updated(*id, Some(whole_second(at)));
        }
        Ok(FieldState { values, updated, fields: Vec::new() })
    }

    fn swap_value(&mut self, x: FieldEntry) -> FieldEntry {
        FieldEntry { value: self.resources.swap_value(x.resource, x.field, x.value), ..x }
    }

    /// Regresa campos y valores a como estaban (deshacer o rehacer). Devuelve cómo estaban
    /// ahora y lo que no se pudo regresar: un recurso que ya está en el archivo se queda al
    /// deshacer su alta (RN‑45), y con él los campos en que tiene valor.
    pub fn return_fields(&mut self, state: FieldState) -> Result<(FieldState, Vec<String>), DomainError> {
        let (mut before, mut notices) = (FieldState::default(), Vec::new());
        // Primero existen los campos que vuelven; después se ponen los valores.
        for (id, f) in &state.fields {
            if let (Some(f), None) = (f, self.fields.get(*id)) {
                self.fields.put_back(f.clone())?;
                before.fields.push((*id, None));
            }
        }
        for x in state.values {
            if self.resources.get(x.resource).is_some() && self.fields.get(x.field).is_some() {
                before.values.push(self.swap_value(x));
            }
        }
        before.values.reverse();
        for (id, at) in state.updated {
            if let Some(r) = self.resources.get(id) {
                before.updated.push((id, r.updated));
                self.resources.set_updated(id, at);
            }
        }
        for (id, f) in state.fields {
            let Some(now) = self.fields.get(id).cloned() else { continue };
            let in_use = self.values_of(id).next().is_some();
            match f {
                Some(f) if f == now => {}
                Some(f) => {
                    let fits = self.values_of(id).all(|(r, v)| f.applies_to(r.kind) && f.kind.accepts(v));
                    if fits {
                        self.fields.replace(f)?;
                        before.fields.push((id, Some(now)));
                    } else {
                        notices
                            .push(format!("El campo «{}» no regresó: un recurso guardado tiene su valor.", now.name));
                    }
                }
                None if in_use => {
                    notices.push(format!("El campo «{}» se queda: un recurso guardado tiene su valor.", now.name));
                }
                None => {
                    self.fields.remove(id)?;
                    before.fields.push((id, Some(now)));
                }
            }
        }
        Ok((before, notices))
    }
}

// ---------------------------------------------------------------- de un campo a otro

/// A qué campo del destino va el valor de uno del origen (M1.2.8, detalle 22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldMatch {
    /// El nombre coincide sin duda y solo hay uno.
    Sure(u64),
    /// No es seguro: lo elige el usuario. Trae el que se parece, sin marcarlo.
    Choose { similar: Option<u64> },
    /// No hay ninguno que se le parezca.
    Missing,
}

/// Busca el campo del destino para el valor de `name` en un recurso de esa naturaleza. Uno
/// calculado no recibe valores, pero sí ocupa su nombre.
pub fn match_field(name: &str, kind: ResourceKind, target: &[ResourceField]) -> FieldMatch {
    let here = || target.iter().filter(|f| f.applies_to(kind));
    let key = exact_name(name);
    let same: Vec<&ResourceField> = here().filter(|f| exact_name(&f.name) == key).collect();
    match same.as_slice() {
        [one] => FieldMatch::Sure(one.id),
        [_, _, ..] => FieldMatch::Choose { similar: None },
        [] => match similar_field(name, here()) {
            Some(f) => FieldMatch::Choose { similar: Some(f.id) },
            None => FieldMatch::Missing,
        },
    }
}

/// Por qué un valor no pasa a un campo de otro archivo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoPass {
    /// La definición de alguno de los dos no se puede usar.
    Malformed,
    Kind {
        from: ResourceFieldKind,
        to: ResourceFieldKind,
    },
    Format {
        from: FieldFormat,
        to: FieldFormat,
    },
    Currency {
        from: String,
        to: String,
    },
    Length {
        length: usize,
        max: usize,
    },
}

impl std::fmt::Display for NoPass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Malformed => f.write_str("la definición del campo tiene un error"),
            Self::Kind { from, to } => write!(f, "es de tipo {} y aquí es {}", from.label(), to.label()),
            Self::Format { from, to } => write!(f, "su formato es {} y aquí es {}", from.label(), to.label()),
            Self::Currency { from, to } => write!(f, "está en {from} y aquí el campo es de {to}; no se convierte"),
            Self::Length { length, max } => write!(f, "mide {length} y aquí el campo admite {max}; no se recorta"),
        }
    }
}

/// Comprueba que un valor pueda pasar tal cual: mismo tipo, mismo formato, misma moneda y
/// que quepa. Vale igual si el campo lo eligió el usuario.
pub fn check_pass(from: &ResourceField, to: &ResourceField, value: &ResourceValue) -> Result<(), NoPass> {
    if from.kind != to.kind || !to.kind.accepts(value) {
        return Err(NoPass::Kind { from: from.kind, to: to.kind });
    }
    if from.format != to.format {
        return Err(NoPass::Format { from: from.format.clone(), to: to.format.clone() });
    }
    if from.format == FieldFormat::Currency && from.currency != to.currency {
        return Err(NoPass::Currency { from: from.currency.clone(), to: to.currency.clone() });
    }
    if !to.problems().is_empty() {
        return Err(NoPass::Malformed);
    }
    match value {
        ResourceValue::Text(t) => match to.text_excess(t) {
            Some((length, max)) => Err(NoPass::Length { length, max }),
            None => Ok(()),
        },
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn field(name: &str, kind: ResourceFieldKind) -> ResourceField {
        ResourceField::new(None, name, kind)
    }

    /// La tabla de la sección 4.2 del plan de M1.2.8.
    #[test]
    fn a_text_measures_its_code_points() {
        for (t, n) in [("A", 1), ("ñ", 1), ("²", 1), ("é", 1), ("e\u{301}", 2), ("😀", 1), ("👍🏽", 2), ("👨‍👩‍👧", 5)]
        {
            assert_eq!(text_length(&clean_text(t)), n, "{t}");
        }
        assert_eq!((clean_text(" a\r\nb\rc \n"), text_length(&clean_text("a\r\nb"))), ("a\nb\nc".into(), 3));
        assert_eq!(clean_text("e\u{301} "), "e\u{301}", "un acento separado se queda separado");
    }

    /// CF‑01.
    #[test]
    fn reserved_and_fixed_names_are_rejected() {
        for n in ["costo_base", "Costo Final", "Índice 1", "Redondear", "Clave", "COSTO", "Costo nacional", "peso"] {
            let e = check_field_name(n, None).unwrap_err();
            assert!(e.contains("reservado") || e.contains("dato fijo"), "{n}: {e}");
        }
        assert!(check_field_name("Fecha del precio", None).is_err());
        // «Marca» es de materiales y equipo; en herramientas no hay ninguna.
        assert!(check_field_name("Marca", None).is_err());
        assert!(check_field_name("Marca", Some(ResourceKind::Material)).is_err());
        check_field_name("Marca", Some(ResourceKind::Tool)).unwrap();
        for n in ["Calibre", "Merma %", "A/B", "Precio", "Costo flete", "1.5 mm", "Norma (NOM)", "#", "°C", "Límite"]
        {
            assert_eq!(check_field_name(n, None).is_ok(), n != "#", "{n}");
        }
    }

    #[test]
    fn names_with_hidden_or_breaking_characters_are_rejected() {
        for n in ["a[b", "a]b", "a\tb", "a\nb", "a\u{0}b", "a\u{200B}b", "a\u{202E}b", " a", "a ", "a  b", "", " "] {
            assert!(check_field_name(n, None).is_err(), "{n:?}");
        }
        assert_eq!(clean_field_name("  Flete   a\u{A0}obra "), "Flete a obra");
        // Limpiar no esconde lo que no se admite.
        assert!(check_field_name(&clean_field_name("a\tb"), None).is_err());
        check_field_name(&"ñ".repeat(80), None).unwrap();
        assert!(check_field_name(&"ñ".repeat(81), None).is_err());
    }

    /// Decisión 2, CF‑03 y CF‑05.
    #[test]
    fn a_name_is_unique_where_both_fields_apply() {
        let f = |name: &str, scope| ResourceField { scope, ..field(name, ResourceFieldKind::Text) };
        let (mat, lab) = (Some(ResourceKind::Material), Some(ResourceKind::Labor));
        assert!(names_clash(&f("Calibre", None), &f("calibre", mat)));
        assert!(names_clash(&f("Límite", mat), &f("LIMITE", mat)));
        assert!(!names_clash(&f("Calibre", lab), &f("Calibre", mat)));
        assert!(!names_clash(&f("Año", None), &f("Ano", None)), "la ñ es otra letra");
    }

    /// CT‑04b y CF‑05a.
    #[test]
    fn a_malformed_definition_says_why() {
        let text = field("Norma", ResourceFieldKind::Text);
        assert_eq!((text.text_length(), text.problems()), (Some(256), vec![]));
        for n in [Some(0), Some(2001), Some(-1), None] {
            let bad = ResourceField { max_length: n, ..text.clone() };
            assert!(bad.problems().len() == 1 && bad.check_new().is_err() && bad.check().is_ok(), "{n:?}");
            assert!(bad.check_new_value(&ResourceValue::Text("x".into())).is_err());
        }
        let money = ResourceField { format: FieldFormat::Currency, ..field("Flete", ResourceFieldKind::Number) };
        assert_eq!(money.problems(), ["le falta la moneda"]);
        for (code, ok) in [("USD", true), ("XYZ", false), ("usd", true)] {
            assert_eq!(ResourceField { currency: code.into(), ..money.clone() }.problems().is_empty(), ok, "{code}");
        }
        assert!(!ResourceField { format: FieldFormat::Percent, ..text.clone() }.problems().is_empty());
        assert!(!ResourceField { format: FieldFormat::from_key("raro"), ..money }.problems().is_empty());
        assert_eq!(FieldFormat::from_key("raro").key(), "raro", "se conserva como vino");
    }

    /// CT‑04a y CT‑04b.
    #[test]
    fn a_new_text_that_does_not_fit_is_rejected_whole() {
        let f = field("Norma", ResourceFieldKind::Text);
        let text = |n: usize| ResourceValue::Text(format!("{}😀", "ñ".repeat(n - 1)));
        f.check_new_value(&text(256)).unwrap();
        let e = f.check_new_value(&text(257)).unwrap_err().to_string();
        assert!(e.contains("mide 257") && e.contains("admite 256"), "{e}");
        let big = ResourceField { max_length: Some(2000), ..f.clone() };
        assert!(big.check_new_value(&text(2000)).is_ok() && big.check_new_value(&text(2001)).is_err());
        assert!(f.check_new_value(&ResourceValue::Text("a\0b".into())).is_err());
        assert!(f.check_new_value(&ResourceValue::Number(dec!(1))).is_err());
        assert!(field("X", ResourceFieldKind::Formula).check_new_value(&ResourceValue::Number(dec!(1))).is_err());
    }

    /// CT‑01, CT‑02 y la tabla de la sección 4.6.
    #[test]
    fn a_value_finds_its_field_only_when_there_is_no_doubt() {
        let number = |id, name: &str, scope| ResourceField { id, scope, ..field(name, ResourceFieldKind::Number) };
        let m = ResourceKind::Material;
        let target = [number(1, "Calibre", None), number(2, "Ano", Some(m)), number(3, "Costo flete", None)];
        assert_eq!(match_field("CALIBRE", m, &target), FieldMatch::Sure(1));
        assert_eq!(match_field("Año", m, &target), FieldMatch::Choose { similar: Some(2) });
        assert_eq!(match_field("Costo  flete", m, &target), FieldMatch::Choose { similar: Some(3) });
        assert_eq!(match_field("Norma", m, &target), FieldMatch::Missing);
        assert_eq!(match_field("Ano", ResourceKind::Labor, &target), FieldMatch::Missing, "es de otra naturaleza");
        let two = [number(1, "Calibre", None), number(2, "calibre", Some(m))];
        assert_eq!(match_field("Calibre", m, &two), FieldMatch::Choose { similar: None });
        assert_eq!(match_field("Calibre", ResourceKind::Labor, &two), FieldMatch::Sure(1));
        let accent = [number(1, "Limite", None)];
        assert_eq!(match_field("Límite", m, &accent), FieldMatch::Choose { similar: Some(1) });
        assert_eq!(
            match_field("Li\u{301}mite", m, &[number(1, "Límite", None)]),
            FieldMatch::Choose { similar: Some(1) }
        );
    }

    /// CT‑03 a CT‑05.
    #[test]
    fn a_value_passes_only_with_the_same_type_format_currency_and_length() {
        use ResourceFieldKind as K;
        let text = |max| ResourceField { max_length: Some(max), ..field("a", K::Text) };
        let number = field("a", K::Number);
        let percent = ResourceField { format: FieldFormat::Percent, ..number.clone() };
        let money = |c: &str| ResourceField { format: FieldFormat::Currency, currency: c.into(), ..number.clone() };
        let (t, n) = (|n: usize| ResourceValue::Text("ñ".repeat(n)), ResourceValue::Number(dec!(12.5)));
        assert_eq!(check_pass(&text(60), &text(50), &t(50)), Ok(()));
        assert_eq!(check_pass(&text(60), &text(50), &t(60)), Err(NoPass::Length { length: 60, max: 50 }));
        assert!(matches!(check_pass(&text(60), &number, &t(2)), Err(NoPass::Kind { .. })));
        assert!(matches!(check_pass(&number, &percent, &n), Err(NoPass::Format { .. })));
        assert!(matches!(check_pass(&money("USD"), &money("MXN"), &n), Err(NoPass::Currency { .. })));
        assert_eq!(check_pass(&money("USD"), &money("USD"), &n), Ok(()));
        let formula = field("a", K::Formula);
        assert!(check_pass(&formula, &formula, &n).is_err(), "un calculado no recibe valores");
    }
}
