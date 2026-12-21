//! Presupuesto jerárquico: agrupadores (capítulos, partidas, subpartidas) y
//! conceptos.
//!
//! El presupuesto es un árbol ordenado. Los agrupadores pueden contener otros
//! agrupadores y conceptos; los conceptos son hojas. La etiqueta de cada nivel
//! (Capítulo, Partida…) depende de su profundidad y se configura en la obra.
//!
//! Todas las operaciones que cambian el árbol devuelven lo necesario para
//! revertirlas, de modo que la capa de servicios pueda implementar
//! deshacer/rehacer sin conocer los detalles internos.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::DomainError;
use crate::money::{MAX_ABS_VALUE, Money, Quantity};
use crate::sheet::{FieldId, FieldValue};

/// Identificador más alto permitido para elementos y recursos. Se deja un
/// margen bajo `i64::MAX` para que el siguiente identificador libre también
/// quepa en un entero con signo de SQLite.
pub const MAX_ID: u64 = i64::MAX as u64 - 1;

/// Comprueba que un identificador leído de almacenamiento sea válido.
pub fn check_id(what: &'static str, id: u64) -> Result<(), DomainError> {
    if (1..=MAX_ID).contains(&id) { Ok(()) } else { Err(DomainError::InvalidId { what, id }) }
}

/// Identificador estable de un elemento del presupuesto.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u64);

impl std::fmt::Display for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// Tipo de elemento del presupuesto.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NodeKind {
    /// Agrupador (capítulo, partida, subpartida según su nivel).
    Group,
    /// Concepto de obra con unidad, cantidad y precio unitario.
    Concept,
}

impl NodeKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Group => "agrupador",
            Self::Concept => "concepto",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        match k {
            "agrupador" => Some(Self::Group),
            "concepto" => Some(Self::Concept),
            _ => None,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Group => "agrupador",
            Self::Concept => "concepto",
        }
    }
}

/// De dónde sale el precio unitario de un concepto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PriceOrigin {
    /// Capturado a mano (no hay matriz). Es el único origen disponible en M1.0.
    #[default]
    Captured,
    /// Calculado a partir de su matriz de precio unitario (M1.3).
    Matrix,
}

impl PriceOrigin {
    pub fn key(self) -> &'static str {
        match self {
            Self::Captured => "capturado",
            Self::Matrix => "matriz",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        match k {
            "capturado" => Some(Self::Captured),
            "matriz" => Some(Self::Matrix),
            _ => None,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Captured => "Capturado",
            Self::Matrix => "Matriz",
        }
    }
}

/// Elemento del presupuesto.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetNode {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub kind: NodeKind,
    pub code: String,
    pub description: String,
    pub unit: String,
    /// Cantidad de un concepto. En un agrupador siempre es cero: su cantidad
    /// va en [`BudgetNode::group_quantity`].
    pub quantity: Quantity,
    /// Cantidad capturada de un agrupador (solo se usa si la obra permite
    /// cantidad en agrupadores). `None` = no capturada, cuenta como una
    /// unidad; `Some(0)` = cero explícito, su importe es cero (bitácora D-045).
    /// En un concepto siempre es `None`.
    #[serde(default)]
    pub group_quantity: Option<Quantity>,
    pub unit_price: Money,
    pub price_origin: PriceOrigin,
    pub notes: String,
    /// Valores de los campos personalizados capturables (los calculados no se guardan).
    #[serde(default)]
    pub extra: BTreeMap<FieldId, FieldValue>,
    children: Vec<NodeId>,
}

impl BudgetNode {
    /// Comprueba los valores numéricos del elemento: cantidad no negativa y
    /// cantidad y precio dentro del rango que admite el programa.
    pub fn check_values(&self) -> Result<(), DomainError> {
        let bad = |field: &'static str, reason: &str| {
            Err(DomainError::InvalidValue { field, reason: format!("{reason} en «{}»", self.label_for_error()) })
        };
        if self.quantity.is_negative() {
            return bad("Cantidad", "no puede ser negativa");
        }
        if !self.quantity.in_range() {
            return bad("Cantidad", "está fuera de rango");
        }
        match self.kind {
            NodeKind::Group if !self.quantity.is_zero() => {
                return bad("Cantidad", "un agrupador guarda su cantidad aparte");
            }
            NodeKind::Concept if self.group_quantity.is_some() => {
                return bad("Cantidad", "un concepto no lleva cantidad de agrupador");
            }
            _ => {}
        }
        if let Some(q) = self.group_quantity {
            if q.is_negative() {
                return bad("Cantidad", "no puede ser negativa");
            }
            if !q.in_range() {
                return bad("Cantidad", "está fuera de rango");
            }
            if !q.fits_decimals() {
                return bad("Cantidad", "tiene más de 12 decimales");
            }
        }
        if !self.unit_price.in_range() {
            return bad("P. unitario", "está fuera de rango");
        }
        if !self.quantity.fits_decimals() {
            return bad("Cantidad", "tiene más de 12 decimales");
        }
        if !self.unit_price.fits_decimals() {
            return bad("P. unitario", "tiene más de 12 decimales");
        }
        for v in self.extra.values() {
            check_extra(v).map_err(|reason| DomainError::InvalidValue {
                field: "campo personalizado",
                reason: format!("{reason} en «{}»", self.label_for_error()),
            })?;
        }
        Ok(())
    }

    fn label_for_error(&self) -> String {
        if self.code.trim().is_empty() { self.description.chars().take(40).collect() } else { self.code.clone() }
    }

    pub fn group(code: impl Into<String>, description: impl Into<String>) -> Self {
        Self::blank(NodeKind::Group, code, description)
    }

    pub fn concept(
        code: impl Into<String>,
        description: impl Into<String>,
        unit: impl Into<String>,
        quantity: Quantity,
        unit_price: Money,
    ) -> Self {
        let mut n = Self::blank(NodeKind::Concept, code, description);
        n.unit = unit.into();
        n.quantity = quantity;
        n.unit_price = unit_price;
        n
    }

    fn blank(kind: NodeKind, code: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            id: NodeId(0),
            parent: None,
            kind,
            code: code.into(),
            description: description.into(),
            unit: String::new(),
            quantity: Quantity::ZERO,
            group_quantity: None,
            unit_price: Money::ZERO,
            price_origin: PriceOrigin::Captured,
            notes: String::new(),
            extra: BTreeMap::new(),
            children: Vec::new(),
        }
    }

    pub fn children(&self) -> &[NodeId] {
        &self.children
    }

    pub fn is_group(&self) -> bool {
        self.kind == NodeKind::Group
    }
}

fn check_quantity(field: NodeField, q: Quantity) -> Result<(), DomainError> {
    let reason = if q.is_negative() {
        "no puede ser negativa"
    } else if !q.in_range() {
        "está fuera de rango"
    } else if !q.fits_decimals() {
        "tiene más de 12 decimales"
    } else {
        return Ok(());
    };
    Err(DomainError::InvalidValue { field: field.label(), reason: reason.into() })
}

/// Límite genérico de un valor personalizado (el tipo lo valida la obra).
fn check_extra(v: &FieldValue) -> Result<(), String> {
    match v {
        FieldValue::Number(n) if n.abs() >= MAX_ABS_VALUE => Err("valor fuera de rango".into()),
        FieldValue::Number(n) if !crate::money::fits_decimals(*n) => Err("valor con más de 12 decimales".into()),
        FieldValue::Text(t) if t.chars().count() > 1000 => Err("texto de más de 1000 caracteres".into()),
        _ => Ok(()),
    }
}

/// Campo editable de un elemento.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NodeField {
    Code,
    Description,
    Unit,
    Quantity,
    UnitPrice,
    Notes,
}

impl NodeField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Code => "Clave",
            Self::Description => "Descripción",
            Self::Unit => "Unidad",
            Self::Quantity => "Cantidad",
            Self::UnitPrice => "P. unitario",
            Self::Notes => "Notas",
        }
    }

    /// Indica si el campo aplica a un tipo de elemento.
    pub fn applies_to(self, kind: NodeKind) -> bool {
        match self {
            Self::Code | Self::Description | Self::Notes => true,
            // Unidad y cantidad de un agrupador se usan solo si la obra lo
            // permite (parámetro de cálculo); su precio unitario se calcula.
            Self::Unit | Self::Quantity => true,
            Self::UnitPrice => kind == NodeKind::Concept,
        }
    }
}

/// Valor de un campo editable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeValue {
    Text(String),
    Quantity(Quantity),
    /// Cantidad de un agrupador: `None` = no capturada.
    GroupQuantity(Option<Quantity>),
    Money(Money),
}

/// Subárbol retirado del presupuesto, con lo necesario para restaurarlo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovedSubtree {
    pub parent: Option<NodeId>,
    pub index: usize,
    /// Elementos en preorden; el primero es la raíz del subárbol.
    pub nodes: Vec<BudgetNode>,
}

/// Presupuesto de la obra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    nodes: BTreeMap<NodeId, BudgetNode>,
    roots: Vec<NodeId>,
    next_id: u64,
}

// `Default` manual: un `derive` dejaría el contador en 0 y el primer
// elemento tendría identificador 0, que no es válido al abrir la obra.
impl Default for Budget {
    fn default() -> Self {
        Self::new()
    }
}

impl Budget {
    pub fn new() -> Self {
        Self { nodes: BTreeMap::new(), roots: Vec::new(), next_id: 1 }
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Siguiente identificador libre. Se guarda con la obra para que un
    /// identificador eliminado no se reutilice (las versiones se comparan por
    /// identificador).
    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    /// Asegura que el siguiente identificador sea al menos `n`.
    pub fn ensure_next_id(&mut self, n: u64) -> Result<(), DomainError> {
        if n == 0 || n > MAX_ID + 1 {
            return Err(DomainError::InvalidId { what: "contador de elementos", id: n });
        }
        self.next_id = self.next_id.max(n);
        Ok(())
    }

    /// Deja el contador justo después del identificador más alto (para copias
    /// de solo lectura, como las versiones).
    pub fn compact_next_id(&mut self) {
        self.next_id = self.nodes.keys().last().map_or(1, |k| k.0 + 1);
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn roots(&self) -> &[NodeId] {
        &self.roots
    }

    pub fn get(&self, id: NodeId) -> Option<&BudgetNode> {
        self.nodes.get(&id)
    }

    pub fn contains(&self, id: NodeId) -> bool {
        self.nodes.contains_key(&id)
    }

    /// Hijos de `parent` (o raíces si es `None`).
    pub fn children_of(&self, parent: Option<NodeId>) -> &[NodeId] {
        match parent {
            None => &self.roots,
            Some(p) => self.nodes.get(&p).map(|n| n.children.as_slice()).unwrap_or(&[]),
        }
    }

    /// Profundidad del elemento (0 = raíz).
    pub fn depth(&self, id: NodeId) -> usize {
        let mut d = 0;
        let mut cur = self.nodes.get(&id).and_then(|n| n.parent);
        while let Some(p) = cur {
            d += 1;
            cur = self.nodes.get(&p).and_then(|n| n.parent);
        }
        d
    }

    /// Posición del elemento entre sus hermanos.
    pub fn index_in_parent(&self, id: NodeId) -> Option<usize> {
        let parent = self.nodes.get(&id)?.parent;
        self.children_of(parent).iter().position(|c| *c == id)
    }

    /// Recorrido en preorden de todo el árbol.
    pub fn preorder(&self) -> Vec<NodeId> {
        let mut out = Vec::with_capacity(self.nodes.len());
        for r in &self.roots {
            self.collect_preorder(*r, &mut out);
        }
        out
    }

    /// Recorrido en preorden del subárbol con raíz `id` (incluye `id`).
    pub fn subtree(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        if self.nodes.contains_key(&id) {
            self.collect_preorder(id, &mut out);
        }
        out
    }

    fn collect_preorder(&self, id: NodeId, out: &mut Vec<NodeId>) {
        out.push(id);
        if let Some(n) = self.nodes.get(&id) {
            for c in &n.children {
                self.collect_preorder(*c, out);
            }
        }
    }

    /// `true` si `ancestor` es `id` o uno de sus ancestros.
    pub fn is_ancestor_or_self(&self, ancestor: NodeId, id: NodeId) -> bool {
        let mut cur = Some(id);
        while let Some(c) = cur {
            if c == ancestor {
                return true;
            }
            cur = self.nodes.get(&c).and_then(|n| n.parent);
        }
        false
    }

    /// Conceptos del árbol en preorden.
    pub fn concepts(&self) -> Vec<&BudgetNode> {
        self.preorder().into_iter().filter_map(|id| self.nodes.get(&id)).filter(|n| !n.is_group()).collect()
    }

    fn check_parent(&self, parent: Option<NodeId>) -> Result<(), DomainError> {
        if let Some(p) = parent {
            let node = self.nodes.get(&p).ok_or(DomainError::NodeNotFound(p))?;
            if !node.is_group() {
                return Err(DomainError::ConceptCannotHaveChildren);
            }
        }
        Ok(())
    }

    fn siblings_mut(&mut self, parent: Option<NodeId>) -> &mut Vec<NodeId> {
        match parent {
            None => &mut self.roots,
            Some(p) => &mut self.nodes.get_mut(&p).expect("padre verificado").children,
        }
    }

    /// Inserta un elemento nuevo bajo `parent` en `index` (o al final si es
    /// `None`). Devuelve su identificador.
    pub fn insert(
        &mut self,
        parent: Option<NodeId>,
        index: Option<usize>,
        mut node: BudgetNode,
    ) -> Result<NodeId, DomainError> {
        self.check_parent(parent)?;
        let len = self.children_of(parent).len();
        let index = index.unwrap_or(len);
        if index > len {
            return Err(DomainError::IndexOutOfRange { index, len });
        }
        if self.next_id > MAX_ID {
            return Err(DomainError::IdsExhausted("elementos del presupuesto"));
        }
        node.check_values()?;
        let id = NodeId(self.next_id);
        self.next_id += 1;
        node.id = id;
        node.parent = parent;
        node.children.clear();
        if node.kind == NodeKind::Group {
            // El precio de un agrupador siempre se calcula; su unidad y su
            // cantidad se conservan (pegar, deshacer, versiones).
            node.unit_price = Money::ZERO;
        }
        self.nodes.insert(id, node);
        self.siblings_mut(parent).insert(index, id);
        Ok(id)
    }

    /// Retira el subárbol con raíz `id`.
    pub fn remove_subtree(&mut self, id: NodeId) -> Result<RemovedSubtree, DomainError> {
        let node = self.nodes.get(&id).ok_or(DomainError::NodeNotFound(id))?;
        let parent = node.parent;
        let index = self.index_in_parent(id).ok_or(DomainError::NodeNotFound(id))?;
        let ids = self.subtree(id);
        self.siblings_mut(parent).remove(index);
        let nodes = ids.iter().filter_map(|i| self.nodes.remove(i)).collect();
        Ok(RemovedSubtree { parent, index, nodes })
    }

    /// Restaura un subárbol previamente retirado, con sus mismos identificadores.
    pub fn restore_subtree(&mut self, removed: RemovedSubtree) -> Result<(), DomainError> {
        self.check_parent(removed.parent)?;
        let len = self.children_of(removed.parent).len();
        if removed.index > len {
            return Err(DomainError::IndexOutOfRange { index: removed.index, len });
        }
        let Some(root) = removed.nodes.first() else {
            return Ok(());
        };
        let root_id = root.id;
        for n in &removed.nodes {
            check_id("elemento del presupuesto", n.id.0)?;
            if self.nodes.contains_key(&n.id) {
                return Err(DomainError::DuplicateNode(n.id));
            }
        }
        for n in removed.nodes {
            self.next_id = self.next_id.max(n.id.0 + 1);
            self.nodes.insert(n.id, n);
        }
        self.siblings_mut(removed.parent).insert(removed.index, root_id);
        Ok(())
    }

    /// Mueve un elemento a otro padre/posición. Devuelve la posición anterior.
    pub fn move_node(
        &mut self,
        id: NodeId,
        new_parent: Option<NodeId>,
        new_index: usize,
    ) -> Result<(Option<NodeId>, usize), DomainError> {
        let old_parent = self.nodes.get(&id).ok_or(DomainError::NodeNotFound(id))?.parent;
        self.check_parent(new_parent)?;
        if let Some(p) = new_parent
            && self.is_ancestor_or_self(id, p)
        {
            return Err(DomainError::CycleDetected);
        }
        let old_index = self.index_in_parent(id).ok_or(DomainError::NodeNotFound(id))?;
        self.siblings_mut(old_parent).remove(old_index);
        let len = self.children_of(new_parent).len();
        if new_index > len {
            // revertir antes de fallar
            self.siblings_mut(old_parent).insert(old_index, id);
            return Err(DomainError::IndexOutOfRange { index: new_index, len });
        }
        self.siblings_mut(new_parent).insert(new_index, id);
        self.nodes.get_mut(&id).expect("existe").parent = new_parent;
        Ok((old_parent, old_index))
    }

    /// Lee el valor actual de un campo.
    pub fn field(&self, id: NodeId, field: NodeField) -> Result<NodeValue, DomainError> {
        let n = self.nodes.get(&id).ok_or(DomainError::NodeNotFound(id))?;
        Ok(match field {
            NodeField::Code => NodeValue::Text(n.code.clone()),
            NodeField::Description => NodeValue::Text(n.description.clone()),
            NodeField::Unit => NodeValue::Text(n.unit.clone()),
            NodeField::Notes => NodeValue::Text(n.notes.clone()),
            NodeField::Quantity if n.is_group() => NodeValue::GroupQuantity(n.group_quantity),
            NodeField::Quantity => NodeValue::Quantity(n.quantity),
            NodeField::UnitPrice => NodeValue::Money(n.unit_price),
        })
    }

    /// Cambia un campo y devuelve el valor anterior.
    pub fn set_field(&mut self, id: NodeId, field: NodeField, value: NodeValue) -> Result<NodeValue, DomainError> {
        let n = self.nodes.get_mut(&id).ok_or(DomainError::NodeNotFound(id))?;
        if !field.applies_to(n.kind) {
            return Err(DomainError::FieldNotApplicable { field: field.label(), kind: n.kind.label() });
        }
        let mismatch = || DomainError::InvalidValue { field: field.label(), reason: "tipo de dato incorrecto".into() };
        let old = match (field, value) {
            (NodeField::Code, NodeValue::Text(t)) => NodeValue::Text(std::mem::replace(&mut n.code, t)),
            (NodeField::Description, NodeValue::Text(t)) => NodeValue::Text(std::mem::replace(&mut n.description, t)),
            (NodeField::Unit, NodeValue::Text(t)) => NodeValue::Text(std::mem::replace(&mut n.unit, t)),
            (NodeField::Notes, NodeValue::Text(t)) => NodeValue::Text(std::mem::replace(&mut n.notes, t)),
            (NodeField::Quantity, NodeValue::GroupQuantity(q)) if n.is_group() => {
                if let Some(q) = q {
                    check_quantity(field, q)?;
                }
                NodeValue::GroupQuantity(std::mem::replace(&mut n.group_quantity, q))
            }
            (NodeField::Quantity, NodeValue::Quantity(q)) if n.is_group() => {
                check_quantity(field, q)?;
                NodeValue::GroupQuantity(n.group_quantity.replace(q))
            }
            (NodeField::Quantity, NodeValue::Quantity(q)) => {
                if q.is_negative() {
                    return Err(DomainError::InvalidValue {
                        field: field.label(),
                        reason: "no puede ser negativa".into(),
                    });
                }
                if !q.in_range() {
                    return Err(DomainError::InvalidValue {
                        field: field.label(),
                        reason: "está fuera de rango".into(),
                    });
                }
                NodeValue::Quantity(std::mem::replace(&mut n.quantity, q))
            }
            (NodeField::UnitPrice, NodeValue::Money(m)) => {
                if !m.in_range() {
                    return Err(DomainError::InvalidValue {
                        field: field.label(),
                        reason: "está fuera de rango".into(),
                    });
                }
                if n.price_origin == PriceOrigin::Matrix {
                    return Err(DomainError::InvalidValue {
                        field: field.label(),
                        reason: "el precio sale de su matriz".into(),
                    });
                }
                NodeValue::Money(std::mem::replace(&mut n.unit_price, m))
            }
            _ => return Err(mismatch()),
        };
        Ok(old)
    }

    /// Cambia (o quita, con `None`) el valor de un campo personalizado.
    /// Devuelve el valor anterior.
    pub fn set_extra(
        &mut self,
        id: NodeId,
        field: FieldId,
        value: Option<FieldValue>,
    ) -> Result<Option<FieldValue>, DomainError> {
        let n = self.nodes.get_mut(&id).ok_or(DomainError::NodeNotFound(id))?;
        Ok(match value {
            Some(v) => {
                check_extra(&v).map_err(|reason| DomainError::InvalidValue { field: "campo personalizado", reason })?;
                n.extra.insert(field, v)
            }
            None => n.extra.remove(&field),
        })
    }

    /// Quita un campo personalizado de todos los elementos. Devuelve los valores
    /// que tenía cada uno (para deshacer).
    pub fn take_field(&mut self, field: FieldId) -> Vec<(NodeId, FieldValue)> {
        let mut out = Vec::new();
        for (id, n) in self.nodes.iter_mut() {
            if let Some(v) = n.extra.remove(&field) {
                out.push((*id, v));
            }
        }
        out
    }

    /// Ids de todos los elementos (en orden de identificador).
    pub fn ids(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.nodes.keys().copied()
    }

    /// Reconstruye el presupuesto desde almacenamiento. Cada renglón trae el
    /// elemento (con su padre) y su posición entre hermanos.
    pub fn from_rows(rows: Vec<(BudgetNode, usize)>) -> Result<Self, DomainError> {
        let mut b = Budget::new();
        let mut placement: BTreeMap<Option<NodeId>, Vec<(usize, NodeId)>> = BTreeMap::new();
        for (mut n, pos) in rows {
            check_id("elemento del presupuesto", n.id.0)?;
            if let Some(p) = n.parent {
                check_id("padre de elemento del presupuesto", p.0)?;
            }
            if b.nodes.contains_key(&n.id) {
                return Err(DomainError::DuplicateNode(n.id));
            }
            n.check_values()?;
            n.children.clear();
            b.next_id = b.next_id.max(n.id.0 + 1);
            placement.entry(n.parent).or_default().push((pos, n.id));
            b.nodes.insert(n.id, n);
        }
        for (parent, mut kids) in placement {
            kids.sort();
            // Las posiciones entre hermanos deben ser 0, 1, 2…: un hueco o una
            // repetición indica un archivo dañado.
            if kids.iter().enumerate().any(|(i, (pos, _))| *pos != i) {
                let whose = parent.map_or_else(|| "el primer nivel".to_string(), |p| format!("el agrupador {p}"));
                return Err(DomainError::InvalidValue {
                    field: "posición",
                    reason: format!("posiciones repetidas o salteadas en {whose}"),
                });
            }
            let ids: Vec<NodeId> = kids.into_iter().map(|(_, id)| id).collect();
            match parent {
                None => b.roots = ids,
                Some(p) => {
                    let node = b.nodes.get_mut(&p).ok_or(DomainError::NodeNotFound(p))?;
                    if !node.is_group() {
                        return Err(DomainError::ConceptCannotHaveChildren);
                    }
                    node.children = ids;
                }
            }
        }
        // Todo elemento debe ser alcanzable desde una raíz (sin ciclos).
        if b.preorder().len() != b.nodes.len() {
            return Err(DomainError::CycleDetected);
        }
        Ok(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn sample() -> (Budget, NodeId, NodeId, NodeId) {
        let mut b = Budget::new();
        let cap = b.insert(None, None, BudgetNode::group("01", "Preliminares")).unwrap();
        let c1 = b
            .insert(Some(cap), None, BudgetNode::concept("01.01", "Trazo", "m2", Quantity(dec!(10)), Money(dec!(5))))
            .unwrap();
        let c2 = b
            .insert(Some(cap), None, BudgetNode::concept("01.02", "Limpieza", "m2", Quantity(dec!(4)), Money(dec!(2))))
            .unwrap();
        (b, cap, c1, c2)
    }

    #[test]
    fn insert_builds_tree_in_order() {
        let (b, cap, c1, c2) = sample();
        assert_eq!(b.roots(), &[cap]);
        assert_eq!(b.children_of(Some(cap)), &[c1, c2]);
        assert_eq!(b.depth(c2), 1);
        assert_eq!(b.preorder(), vec![cap, c1, c2]);
    }

    #[test]
    fn concept_cannot_have_children() {
        let (mut b, _, c1, _) = sample();
        let err = b.insert(Some(c1), None, BudgetNode::group("x", "x")).unwrap_err();
        assert_eq!(err, DomainError::ConceptCannotHaveChildren);
    }

    #[test]
    fn remove_and_restore_subtree_is_identity() {
        let (mut b, cap, _, _) = sample();
        let before = b.clone();
        let removed = b.remove_subtree(cap).unwrap();
        assert!(b.is_empty());
        assert_eq!(removed.nodes.len(), 3);
        b.restore_subtree(removed).unwrap();
        assert_eq!(b, before);
    }

    #[test]
    fn set_field_validates_kind_and_sign() {
        let (mut b, cap, c1, _) = sample();
        // Un agrupador no tiene precio propio (se calcula), pero sí cantidad.
        assert!(b.set_field(cap, NodeField::UnitPrice, NodeValue::Money(Money(dec!(1)))).is_err());
        assert!(b.set_field(cap, NodeField::Quantity, NodeValue::Quantity(Quantity(dec!(2)))).is_ok());
        assert!(b.set_field(cap, NodeField::Quantity, NodeValue::Quantity(Quantity(dec!(-1)))).is_err());
        assert!(b.set_field(c1, NodeField::Quantity, NodeValue::Quantity(Quantity(dec!(-1)))).is_err());
        assert!(b.set_field(c1, NodeField::Unit, NodeValue::Money(Money::ZERO)).is_err());
        let old = b.set_field(c1, NodeField::Description, NodeValue::Text("Trazo y nivelación".into())).unwrap();
        assert_eq!(old, NodeValue::Text("Trazo".into()));
    }

    #[test]
    fn group_quantity_distinguishes_not_captured_from_zero() {
        let (mut b, cap, c1, _) = sample();
        // Un agrupador nuevo no tiene cantidad capturada.
        assert_eq!(b.field(cap, NodeField::Quantity).unwrap(), NodeValue::GroupQuantity(None));
        // Cero explícito es distinto de no capturada.
        let old = b.set_field(cap, NodeField::Quantity, NodeValue::Quantity(Quantity::ZERO)).unwrap();
        assert_eq!(old, NodeValue::GroupQuantity(None));
        assert_eq!(b.get(cap).unwrap().group_quantity, Some(Quantity::ZERO));
        assert!(b.get(cap).unwrap().quantity.is_zero(), "la cantidad de concepto no se usa");
        // Deshacer regresa a «no capturada».
        b.set_field(cap, NodeField::Quantity, old).unwrap();
        assert_eq!(b.get(cap).unwrap().group_quantity, None);
        // Un concepto no acepta cantidad de agrupador ni «sin capturar».
        assert!(b.set_field(c1, NodeField::Quantity, NodeValue::GroupQuantity(None)).is_err());
        assert!(b.set_field(cap, NodeField::Quantity, NodeValue::GroupQuantity(Some(Quantity(dec!(-1))))).is_err());
        // Invariantes al insertar o leer: agrupador sin cantidad de concepto,
        // concepto sin cantidad de agrupador.
        let mut g = BudgetNode::group("X", "x");
        g.quantity = Quantity(dec!(2));
        assert!(b.insert(None, None, g).is_err());
        let mut c = BudgetNode::concept("Y", "y", "m", Quantity(dec!(1)), Money(dec!(1)));
        c.group_quantity = Some(Quantity(dec!(1)));
        assert!(b.insert(None, None, c).is_err());
    }

    #[test]
    fn move_rejects_cycles_and_reorders() {
        let (mut b, cap, c1, c2) = sample();
        let sub = b.insert(Some(cap), Some(0), BudgetNode::group("01.A", "Sub")).unwrap();
        assert_eq!(b.move_node(cap, Some(sub), 0), Err(DomainError::CycleDetected));
        let (op, oi) = b.move_node(c2, Some(sub), 0).unwrap();
        assert_eq!((op, oi), (Some(cap), 2));
        assert_eq!(b.children_of(Some(sub)), &[c2]);
        assert_eq!(b.children_of(Some(cap)), &[sub, c1]);
        assert_eq!(b.depth(c2), 2);
    }

    #[test]
    fn from_rows_rebuilds_any_order() {
        let (b, _, _, _) = sample();
        let mut rows: Vec<(BudgetNode, usize)> =
            b.preorder().iter().map(|id| (b.get(*id).unwrap().clone(), b.index_in_parent(*id).unwrap())).collect();
        rows.reverse(); // hijos antes que el padre
        let rebuilt = Budget::from_rows(rows).unwrap();
        assert_eq!(rebuilt.preorder(), b.preorder());
        let mut next = rebuilt.clone();
        let id = next.insert(None, None, BudgetNode::group("02", "Otro")).unwrap();
        assert!(id.0 > 3);
    }

    #[test]
    fn from_rows_rejects_orphans() {
        let mut n = BudgetNode::group("x", "x");
        n.id = NodeId(5);
        n.parent = Some(NodeId(99));
        assert!(Budget::from_rows(vec![(n, 0)]).is_err());
    }

    #[test]
    fn from_rows_rejects_ids_out_of_range() {
        for (id, parent) in [(0, None), (MAX_ID + 1, None), (u64::MAX, None), (3, Some(0)), (3, Some(u64::MAX))] {
            let mut n = BudgetNode::group("x", "x");
            n.id = NodeId(id);
            n.parent = parent.map(NodeId);
            let err = Budget::from_rows(vec![(n, 0)]).unwrap_err();
            assert!(matches!(err, DomainError::InvalidId { .. }), "{id}/{parent:?}: {err}");
        }
    }

    #[test]
    fn from_rows_rejects_bad_values_and_positions() {
        let (b, _, _, _) = sample();
        let rows = || -> Vec<(BudgetNode, usize)> {
            b.preorder().iter().map(|id| (b.get(*id).unwrap().clone(), b.index_in_parent(*id).unwrap())).collect()
        };
        let concept_row = |r: &Vec<(BudgetNode, usize)>| r.iter().position(|(n, _)| !n.is_group()).unwrap();
        let mut r = rows();
        let k = concept_row(&r);
        r[k].0.quantity = Quantity(dec!(-1));
        assert!(Budget::from_rows(r).unwrap_err().to_string().contains("negativa"));
        let mut r = rows();
        r[k].0.unit_price = Money(crate::money::MAX_ABS_VALUE);
        assert!(Budget::from_rows(r).unwrap_err().to_string().contains("fuera de rango"));
        let mut r = rows();
        r[k].1 += 5;
        assert!(Budget::from_rows(r).unwrap_err().to_string().contains("salteadas"));
        // Valores límite válidos.
        let mut r = rows();
        r[k].0.unit_price = Money(crate::money::MAX_ABS_VALUE - dec!(0.01));
        assert!(Budget::from_rows(r).is_ok());
    }

    #[test]
    fn insert_and_set_field_reject_out_of_range() {
        let (mut b, cap, c1, _) = sample();
        let huge = Quantity(crate::money::MAX_ABS_VALUE);
        assert!(b.insert(Some(cap), None, BudgetNode::concept("x", "x", "m", huge, Money::ZERO)).is_err());
        assert!(b.set_field(c1, NodeField::Quantity, NodeValue::Quantity(huge)).is_err());
        assert!(b.set_field(c1, NodeField::UnitPrice, NodeValue::Money(Money(-crate::money::MAX_ABS_VALUE))).is_err());
    }

    #[test]
    fn default_budget_starts_ids_at_one() {
        let mut b = Budget::default();
        assert_eq!(b.insert(None, None, BudgetNode::group("x", "x")).unwrap(), NodeId(1));
        let mut c = crate::ResourceCatalog::default();
        let r = crate::Resource {
            id: crate::ResourceId(0),
            kind: crate::ResourceKind::Material,
            code: "A".into(),
            description: String::new(),
            unit: String::new(),
            family: String::new(),
            cost: crate::Money::ZERO,
            cost_date: None,
        };
        assert_eq!(c.add(r).unwrap(), crate::ResourceId(1));
    }

    #[test]
    fn more_than_12_decimals_are_rejected() {
        let ok = BudgetNode::concept("A", "a", "m", Quantity(dec!(1.123456789012)), Money(dec!(2.000000000000)));
        assert!(ok.check_values().is_ok());
        let q = BudgetNode::concept("A", "a", "m", Quantity(dec!(1.1234567890123)), Money(dec!(2)));
        assert!(q.check_values().unwrap_err().to_string().contains("12 decimales"));
        let p = BudgetNode::concept("A", "a", "m", Quantity(dec!(1)), Money(dec!(2.0000000000000)));
        assert!(p.check_values().unwrap_err().to_string().contains("12 decimales"));
    }

    #[test]
    fn extra_values_follow_the_node() {
        let (mut b, cap, c1, _) = sample();
        let f = FieldId(1);
        assert_eq!(b.set_extra(c1, f, Some(FieldValue::Number(dec!(3)))).unwrap(), None);
        assert!(b.set_extra(c1, f, Some(FieldValue::Number(MAX_ABS_VALUE))).is_err());
        let removed = b.remove_subtree(cap).unwrap();
        b.restore_subtree(removed).unwrap();
        assert_eq!(b.get(c1).unwrap().extra.get(&f), Some(&FieldValue::Number(dec!(3))));
        assert_eq!(b.take_field(f), vec![(c1, FieldValue::Number(dec!(3)))]);
        assert!(b.get(c1).unwrap().extra.is_empty());
    }

    #[test]
    fn insert_stops_when_ids_run_out() {
        let mut top = BudgetNode::group("x", "x");
        top.id = NodeId(MAX_ID);
        let mut b = Budget::from_rows(vec![(top, 0)]).unwrap();
        let err = b.insert(None, None, BudgetNode::group("y", "y")).unwrap_err();
        assert_eq!(err, DomainError::IdsExhausted("elementos del presupuesto"));
        assert_eq!(b.preorder().len(), 1);
    }
}
