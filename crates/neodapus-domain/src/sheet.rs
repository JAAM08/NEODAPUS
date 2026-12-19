//! Configuración de la hoja de presupuesto que se guarda con la obra:
//! columnas (orden, visibilidad y ancho), campos personalizados y calculados,
//! y estilos por nivel de agrupación.
//!
//! Esta configuración es de la obra, no del usuario: quien abre la obra en
//! otra computadora la ve igual.

use std::collections::HashSet;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::budget::{MAX_ID, NodeField};
use crate::error::DomainError;
use crate::money::{MAX_ABS_VALUE, RoundingPolicy};

/// Columnas propias del programa en la hoja de presupuesto.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BuiltinColumn {
    RowNumber,
    Kind,
    Code,
    Description,
    Unit,
    Quantity,
    UnitPrice,
    Amount,
    Share,
    Origin,
}

impl BuiltinColumn {
    pub const ALL: [BuiltinColumn; 10] = [
        Self::RowNumber,
        Self::Kind,
        Self::Code,
        Self::Description,
        Self::Unit,
        Self::Quantity,
        Self::UnitPrice,
        Self::Amount,
        Self::Share,
        Self::Origin,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::RowNumber => "#",
            Self::Kind => "Tipo",
            Self::Code => "Partida",
            Self::Description => "Concepto",
            Self::Unit => "Unidad",
            Self::Quantity => "Cantidad",
            Self::UnitPrice => "PU",
            Self::Amount => "Importe",
            Self::Share => "%",
            Self::Origin => "Origen del PU",
        }
    }

    /// Clave estable con que se guarda en el archivo.
    pub fn key(self) -> &'static str {
        match self {
            Self::RowNumber => "renglon",
            Self::Kind => "tipo",
            Self::Code => "clave",
            Self::Description => "descripcion",
            Self::Unit => "unidad",
            Self::Quantity => "cantidad",
            Self::UnitPrice => "precio",
            Self::Amount => "importe",
            Self::Share => "participacion",
            Self::Origin => "origen",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == k)
    }

    /// Campo editable que corresponde a la columna, si lo hay.
    pub fn field(self) -> Option<NodeField> {
        match self {
            Self::Code => Some(NodeField::Code),
            Self::Description => Some(NodeField::Description),
            Self::Unit => Some(NodeField::Unit),
            Self::Quantity => Some(NodeField::Quantity),
            Self::UnitPrice => Some(NodeField::UnitPrice),
            _ => None,
        }
    }

    /// Ancho inicial en puntos de pantalla.
    pub fn default_width(self) -> u16 {
        match self {
            Self::RowNumber => 34,
            Self::Kind => 128,
            Self::Code => 74,
            Self::Description => 400,
            Self::Unit => 50,
            Self::Quantity => 88,
            Self::UnitPrice => 100,
            Self::Amount => 128,
            Self::Share => 60,
            Self::Origin => 92,
        }
    }

    pub fn is_numeric(self) -> bool {
        matches!(self, Self::Quantity | Self::UnitPrice | Self::Amount | Self::Share | Self::RowNumber)
    }

    /// La descripción no se puede ocultar: es el ancla de la hoja.
    pub fn can_hide(self) -> bool {
        !matches!(self, Self::Description)
    }
}

/// Identificador de un campo personalizado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FieldId(pub u64);

impl std::fmt::Display for FieldId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "campo {}", self.0)
    }
}

/// Valor de un campo personalizado en un elemento del presupuesto.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldValue {
    Text(String),
    Number(Decimal),
}

impl FieldValue {
    pub fn kind_key(&self) -> &'static str {
        match self {
            Self::Text(_) => "texto",
            Self::Number(_) => "numero",
        }
    }
}

/// Tipo de un campo personalizado.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CustomFieldKind {
    /// Texto libre que se captura por renglón.
    Text,
    /// Número que se captura por renglón.
    Number { decimals: u32 },
    /// Número calculado con una fórmula sobre los demás campos. No se captura.
    Formula { expression: String, decimals: u32, sum_in_groups: bool },
}

impl CustomFieldKind {
    pub fn key(&self) -> &'static str {
        match self {
            Self::Text => "texto",
            Self::Number { .. } => "numero",
            Self::Formula { .. } => "formula",
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            Self::Text => "Texto",
            Self::Number { .. } => "Número",
            Self::Formula { .. } => "Calculado (fórmula)",
        }
    }
    pub fn decimals(&self) -> u32 {
        match self {
            Self::Text => 0,
            Self::Number { decimals } | Self::Formula { decimals, .. } => *decimals,
        }
    }
    /// Admite captura en la hoja (texto o número).
    pub fn is_capturable(&self) -> bool {
        !matches!(self, Self::Formula { .. })
    }
    pub fn is_numeric(&self) -> bool {
        !matches!(self, Self::Text)
    }
}

/// Campo personalizado de la obra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomField {
    pub id: FieldId,
    pub name: String,
    pub kind: CustomFieldKind,
}

/// Nombres reservados: en una fórmula se refieren a columnas del programa.
pub const RESERVED_FIELD_NAMES: [&str; 3] = ["cantidad", "pu", "importe"];

impl CustomField {
    /// Comprueba el nombre y la configuración (la sintaxis de la fórmula la
    /// revisa el motor de cálculo).
    pub fn check(&self) -> Result<(), DomainError> {
        let bad = |reason: String| Err(DomainError::InvalidValue { field: "campo personalizado", reason });
        let name = self.name.trim();
        if name.is_empty() {
            return bad("el campo no tiene nombre".into());
        }
        if name.chars().count() > 40 {
            return bad(format!("el nombre «{name}» tiene más de 40 caracteres"));
        }
        if name.contains(['[', ']', '\t', '\n', '\r']) {
            return bad(format!("el nombre «{name}» no puede llevar corchetes, tabuladores ni saltos de renglón"));
        }
        if RESERVED_FIELD_NAMES.iter().any(|r| crate::text::fold(name) == *r) {
            return bad(format!("«{name}» es un nombre reservado para las columnas del programa"));
        }
        if self.kind.decimals() > RoundingPolicy::MAX_DECIMALS {
            return bad(format!("los decimales de «{name}» no pueden exceder {}", RoundingPolicy::MAX_DECIMALS));
        }
        if let CustomFieldKind::Formula { expression, .. } = &self.kind
            && expression.trim().is_empty()
        {
            return bad(format!("la fórmula de «{name}» está vacía"));
        }
        Ok(())
    }

    /// Comprueba que un valor corresponda al tipo del campo y esté en rango.
    pub fn check_value(&self, value: &FieldValue) -> Result<(), DomainError> {
        let bad = |reason: String| Err(DomainError::InvalidValue { field: "campo personalizado", reason });
        match (&self.kind, value) {
            (CustomFieldKind::Text, FieldValue::Text(t)) => {
                if t.chars().count() > 1000 {
                    return bad(format!("el texto de «{}» excede 1000 caracteres", self.name));
                }
                Ok(())
            }
            (CustomFieldKind::Number { .. }, FieldValue::Number(n)) => {
                if n.abs() >= MAX_ABS_VALUE {
                    return bad(format!("el valor de «{}» está fuera de rango", self.name));
                }
                Ok(())
            }
            (CustomFieldKind::Formula { .. }, _) => {
                bad(format!("«{}» es un campo calculado; su valor no se captura", self.name))
            }
            _ => bad(format!("tipo de dato incorrecto para «{}»", self.name)),
        }
    }
}

/// Columna de la hoja: propia del programa o de un campo personalizado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColumnKey {
    Builtin(BuiltinColumn),
    Custom(FieldId),
}

impl From<BuiltinColumn> for ColumnKey {
    fn from(b: BuiltinColumn) -> Self {
        Self::Builtin(b)
    }
}

impl ColumnKey {
    /// Clave con que se guarda: `p:<clave>` o `c:<id>`.
    pub fn storage_key(self) -> String {
        match self {
            Self::Builtin(b) => format!("p:{}", b.key()),
            Self::Custom(id) => format!("c:{}", id.0),
        }
    }
    pub fn from_storage_key(k: &str) -> Option<Self> {
        if let Some(b) = k.strip_prefix("p:") {
            return BuiltinColumn::from_key(b).map(Self::Builtin);
        }
        let id: u64 = k.strip_prefix("c:")?.parse().ok()?;
        Some(Self::Custom(FieldId(id)))
    }
}

/// Columna en la hoja con su visibilidad y ancho.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnSpec {
    pub key: ColumnKey,
    pub visible: bool,
    /// Ancho en puntos; `None` usa el ancho inicial.
    pub width: Option<u16>,
}

/// Límites del ancho de una columna.
pub const MIN_COLUMN_WIDTH: u16 = 30;
pub const MAX_COLUMN_WIDTH: u16 = 2000;

/// Estilo con que se dibujan los agrupadores de un nivel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelStyle {
    pub bold: bool,
    pub italic: bool,
    /// Color del texto (RGB). `None` usa el color del tema.
    pub text_color: Option<[u8; 3]>,
    /// Color de fondo del renglón (RGB). `None` usa el del tema.
    pub fill_color: Option<[u8; 3]>,
}

impl Default for LevelStyle {
    fn default() -> Self {
        Self { bold: true, italic: false, text_color: None, fill_color: None }
    }
}

/// Configuración completa de la hoja de presupuesto de una obra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetSettings {
    pub columns: Vec<ColumnSpec>,
    pub fields: Vec<CustomField>,
    /// Estilo por profundidad de agrupador (0 = primer nivel). Los niveles más
    /// profundos usan el último estilo.
    pub level_styles: Vec<LevelStyle>,
    /// Siguiente identificador libre para campos personalizados.
    pub next_field_id: u64,
}

impl Default for SheetSettings {
    fn default() -> Self {
        Self {
            columns: BuiltinColumn::ALL
                .into_iter()
                .map(|b| ColumnSpec { key: ColumnKey::Builtin(b), visible: b != BuiltinColumn::Origin, width: None })
                .collect(),
            fields: Vec::new(),
            level_styles: vec![LevelStyle::default()],
            next_field_id: 1,
        }
    }
}

impl SheetSettings {
    pub fn field(&self, id: FieldId) -> Option<&CustomField> {
        self.fields.iter().find(|f| f.id == id)
    }

    pub fn field_by_name(&self, name: &str) -> Option<&CustomField> {
        let n = crate::text::fold(name.trim());
        self.fields.iter().find(|f| crate::text::fold(f.name.trim()) == n)
    }

    /// Estilo de un nivel de agrupación.
    pub fn level_style(&self, depth: usize) -> LevelStyle {
        self.level_styles.get(depth).or(self.level_styles.last()).copied().unwrap_or_default()
    }

    /// Columnas visibles en orden.
    pub fn visible_columns(&self) -> Vec<ColumnSpec> {
        self.columns.iter().filter(|c| c.visible).copied().collect()
    }

    /// Reserva un identificador para un campo nuevo.
    pub fn allocate_field_id(&mut self) -> Result<FieldId, DomainError> {
        if self.next_field_id > MAX_ID {
            return Err(DomainError::IdsExhausted("campos personalizados"));
        }
        let id = FieldId(self.next_field_id);
        self.next_field_id += 1;
        Ok(id)
    }

    /// Comprueba la configuración completa. Se usa al abrir la obra y antes de
    /// aceptar cambios.
    pub fn check(&self) -> Result<(), DomainError> {
        let bad = |reason: String| Err(DomainError::InvalidValue { field: "configuración de la hoja", reason });
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for f in &self.fields {
            crate::budget::check_id("campo personalizado", f.id.0)?;
            f.check()?;
            if f.id.0 >= self.next_field_id {
                return bad(format!("el campo «{}» tiene un identificador mayor que el contador", f.name));
            }
            if !ids.insert(f.id) {
                return bad(format!("el campo {} está repetido", f.id.0));
            }
            if !names.insert(crate::text::fold(f.name.trim())) {
                return bad(format!("hay dos campos llamados «{}»", f.name.trim()));
            }
        }
        let mut seen = HashSet::new();
        for c in &self.columns {
            if !seen.insert(c.key) {
                return bad(format!("la columna «{}» aparece dos veces", c.key.storage_key()));
            }
            if let ColumnKey::Custom(id) = c.key
                && !ids.contains(&id)
            {
                return bad(format!("la columna «{}» no corresponde a ningún campo", c.key.storage_key()));
            }
            if let Some(w) = c.width
                && !(MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(&w)
            {
                return bad(format!("ancho de columna fuera de rango ({w})"));
            }
            if c.key == ColumnKey::Builtin(BuiltinColumn::Description) && !c.visible {
                return bad("la columna Concepto no se puede ocultar".into());
            }
        }
        for b in BuiltinColumn::ALL {
            if !seen.contains(&ColumnKey::Builtin(b)) {
                return bad(format!("falta la columna «{}»", b.label()));
            }
        }
        for f in &self.fields {
            if !seen.contains(&ColumnKey::Custom(f.id)) {
                return bad(format!("el campo «{}» no tiene columna", f.name));
            }
        }
        if self.level_styles.is_empty() {
            return bad("no hay estilos de nivel".into());
        }
        if self.level_styles.len() > 32 {
            return bad("hay más de 32 estilos de nivel".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(id: u64, name: &str) -> CustomField {
        CustomField { id: FieldId(id), name: name.into(), kind: CustomFieldKind::Number { decimals: 2 } }
    }

    #[test]
    fn default_settings_are_valid() {
        let s = SheetSettings::default();
        s.check().unwrap();
        assert!(!s.visible_columns().iter().any(|c| c.key == ColumnKey::Builtin(BuiltinColumn::Origin)));
    }

    #[test]
    fn storage_keys_roundtrip() {
        for b in BuiltinColumn::ALL {
            assert_eq!(ColumnKey::from_storage_key(&ColumnKey::Builtin(b).storage_key()), Some(ColumnKey::Builtin(b)));
        }
        assert_eq!(ColumnKey::from_storage_key("c:7"), Some(ColumnKey::Custom(FieldId(7))));
        assert_eq!(ColumnKey::from_storage_key("c:x"), None);
        assert_eq!(ColumnKey::from_storage_key("p:nada"), None);
    }

    #[test]
    fn check_detects_inconsistencies() {
        let mut s = SheetSettings::default();
        s.fields.push(field(1, "Peso"));
        s.next_field_id = 2;
        assert!(s.check().is_err(), "campo sin columna");
        s.columns.push(ColumnSpec { key: ColumnKey::Custom(FieldId(1)), visible: true, width: Some(80) });
        s.check().unwrap();
        let mut dup = s.clone();
        dup.fields.push(field(1, "Otro"));
        assert!(dup.check().is_err());
        let mut same_name = s.clone();
        same_name.fields.push(field(2, "PESO"));
        same_name.next_field_id = 3;
        same_name.columns.push(ColumnSpec { key: ColumnKey::Custom(FieldId(2)), visible: true, width: None });
        assert!(same_name.check().unwrap_err().to_string().contains("dos campos"));
        let mut hidden = s.clone();
        hidden.columns.iter_mut().find(|c| c.key == ColumnKey::Builtin(BuiltinColumn::Description)).unwrap().visible =
            false;
        assert!(hidden.check().is_err());
        let mut narrow = s.clone();
        narrow.columns[0].width = Some(5);
        assert!(narrow.check().is_err());
        let mut missing = s.clone();
        missing.columns.remove(0);
        assert!(missing.check().is_err());
        let mut counter = s.clone();
        counter.next_field_id = 1;
        assert!(counter.check().is_err());
    }

    #[test]
    fn field_names_are_validated() {
        assert!(field(1, " ").check().is_err());
        assert!(field(1, "Cantidad").check().is_err(), "reservado");
        assert!(field(1, "a[b]").check().is_err());
        assert!(field(1, "Peso kg").check().is_ok());
        let f = field(1, "Peso");
        assert!(f.check_value(&FieldValue::Number(Decimal::ONE)).is_ok());
        assert!(f.check_value(&FieldValue::Text("x".into())).is_err());
        assert!(f.check_value(&FieldValue::Number(MAX_ABS_VALUE)).is_err());
        let calc = CustomField {
            id: FieldId(2),
            name: "Total".into(),
            kind: CustomFieldKind::Formula { expression: "cantidad*2".into(), decimals: 2, sum_in_groups: false },
        };
        assert!(calc.check_value(&FieldValue::Number(Decimal::ONE)).is_err());
    }

    #[test]
    fn level_style_falls_back_to_last() {
        let s = SheetSettings {
            level_styles: vec![LevelStyle::default(), LevelStyle { italic: true, ..Default::default() }],
            ..Default::default()
        };
        assert!(s.level_style(5).italic);
        assert!(!s.level_style(0).italic);
    }
}
