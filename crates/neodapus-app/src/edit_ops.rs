//! Ediciones de la hoja que abarcan varios renglones (M1.1): mover con
//! arrastrar y soltar o cortar y pegar, agrupar, edición masiva por
//! porcentaje, buscar y reemplazar texto, y numeración de claves.
//!
//! Cada función devuelve un comando (normalmente un lote) que se deshace en
//! un solo paso. Nada de esto depende de la interfaz.

use std::collections::BTreeSet;

use neodapus_domain::text::{MatchOptions, find_all, replace_all};
use neodapus_domain::{
    Budget, BudgetNode, Money, NodeField, NodeId, NodeValue, Percent, PriceOrigin, Quantity, RoundingPolicy,
};
use rust_decimal::Decimal;

use crate::budget_ops::top_level;
use crate::command::Command;
use crate::error::AppError;

/// Dónde se suelta lo que se arrastra (o se pega lo cortado).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropTarget {
    /// Antes del elemento, en su mismo agrupador.
    Before(NodeId),
    /// Después del elemento, en su mismo agrupador.
    After(NodeId),
    /// Al final del agrupador.
    Inside(NodeId),
    /// Al final del primer nivel.
    End,
}

/// Comando para mover la selección a `target`. Se mueven solo los elementos
/// de nivel superior de la selección (lo de adentro viaja con su agrupador),
/// conservando su orden. Devuelve `Ok(None)` si no hay nada que mover o la
/// posición final sería la misma.
pub fn move_nodes(
    budget: &Budget,
    selection: &BTreeSet<NodeId>,
    target: DropTarget,
) -> Result<Option<Command>, AppError> {
    let ids = top_level(budget, selection);
    if ids.is_empty() {
        return Ok(None);
    }
    let anchor = match target {
        DropTarget::Before(a) | DropTarget::After(a) | DropTarget::Inside(a) => Some(a),
        DropTarget::End => None,
    };
    if let Some(a) = anchor {
        let node = budget.get(a).ok_or_else(|| AppError::Invalid("el destino ya no existe".into()))?;
        if matches!(target, DropTarget::Inside(_)) && !node.is_group() {
            return Err(AppError::Invalid("un concepto no puede contener otros elementos".into()));
        }
        for id in &ids {
            // Soltar dentro de sí mismo o de algo que contiene.
            if budget.is_ancestor_or_self(*id, a) && !(*id == a && !matches!(target, DropTarget::Inside(_))) {
                return Err(AppError::Invalid("no se puede mover un agrupador dentro de sí mismo".into()));
            }
        }
    }
    let moving: BTreeSet<NodeId> = ids.iter().copied().collect();
    // Destino: padre y posición contada entre los hermanos que no se mueven.
    let static_children = |p: Option<NodeId>| -> Vec<NodeId> {
        budget.children_of(p).iter().copied().filter(|c| !moving.contains(c)).collect()
    };
    let (dest_parent, dest_index) = match target {
        DropTarget::End => (None, static_children(None).len()),
        DropTarget::Inside(g) => (Some(g), static_children(Some(g)).len()),
        DropTarget::Before(a) | DropTarget::After(a) => {
            let p = budget.get(a).and_then(|n| n.parent);
            match static_children(p).iter().position(|x| *x == a) {
                Some(i) => (p, if matches!(target, DropTarget::After(_)) { i + 1 } else { i }),
                // El ancla es uno de los que se mueven: el bloque queda donde estaba ella.
                None => {
                    let at = budget.index_in_parent(a).unwrap_or(0);
                    (p, budget.children_of(p)[..at].iter().filter(|c| !moving.contains(c)).count())
                }
            }
        }
    };
    // Dos pasos sobre una copia: primero todos salen al final del primer nivel
    // (así no estorban los índices del destino) y luego entran en orden.
    let mut sim = budget.clone();
    let mut commands = Vec::with_capacity(ids.len() * 2);
    for id in &ids {
        let end = sim.children_of(None).len() - usize::from(sim.get(*id).and_then(|n| n.parent).is_none());
        sim.move_node(*id, None, end)?;
        commands.push(Command::Move { id: *id, parent: None, index: end });
    }
    for (k, id) in ids.iter().enumerate() {
        sim.move_node(*id, dest_parent, dest_index + k)?;
        commands.push(Command::Move { id: *id, parent: dest_parent, index: dest_index + k });
    }
    let same = |a: &Budget, b: &Budget| {
        a.preorder() == b.preorder()
            && a.preorder().iter().all(|id| a.get(*id).map(|n| n.parent) == b.get(*id).map(|n| n.parent))
    };
    if same(&sim, budget) {
        return Ok(None);
    }
    Ok(Some(Command::Batch { label: format!("Mover {} elemento(s)", ids.len()), commands }))
}

/// Comando para agrupar la selección en un agrupador nuevo. Los elementos de
/// nivel superior de la selección deben estar en el mismo agrupador; el nuevo
/// ocupa el lugar del primero.
pub fn group_selection(budget: &Budget, selection: &BTreeSet<NodeId>, description: &str) -> Result<Command, AppError> {
    let ids = top_level(budget, selection);
    let first = *ids.first().ok_or_else(|| AppError::Invalid("seleccione los renglones que desea agrupar".into()))?;
    let parent = budget.get(first).and_then(|n| n.parent);
    if ids.iter().any(|id| budget.get(*id).and_then(|n| n.parent) != parent) {
        return Err(AppError::Invalid(
            "para agrupar, los renglones deben estar en el mismo agrupador (seleccione hermanos)".into(),
        ));
    }
    let index = ids.iter().filter_map(|id| budget.index_in_parent(*id)).min().unwrap_or(0);
    let description = if description.trim().is_empty() { "Agrupador nuevo" } else { description.trim() };
    Ok(Command::Wrap { parent, index, group: Box::new(BudgetNode::group("", description)), members: ids })
}

/// Conceptos afectados por una selección: los seleccionados y los que están
/// dentro de agrupadores seleccionados. Sin selección, todo el presupuesto.
pub fn concepts_in(budget: &Budget, selection: &BTreeSet<NodeId>) -> Vec<NodeId> {
    let all = selection.is_empty();
    crate::clipboard::expand_selection(budget, |id| all || selection.contains(&id))
        .into_iter()
        .filter(|id| budget.get(*id).is_some_and(|n| !n.is_group()))
        .collect()
}

/// Campo numérico que admite edición masiva.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScaleField {
    Quantity,
    UnitPrice,
}

impl ScaleField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Quantity => "Cantidad",
            Self::UnitPrice => "Precio unitario",
        }
    }
}

/// Resultado de preparar una edición masiva.
#[derive(Debug, PartialEq, Eq)]
pub struct MassEdit {
    pub command: Option<Command>,
    /// Conceptos que cambian.
    pub changed: usize,
    /// Conceptos que se omitieron y por qué.
    pub skipped: Vec<String>,
}

/// Aumenta o disminuye por porcentaje la cantidad o el precio unitario de los
/// conceptos de la selección: `nuevo = actual × (1 + p/100)`, redondeado a los
/// decimales de la obra. `percent` admite negativos (descuento) hasta −100 %.
pub fn scale(
    budget: &Budget,
    selection: &BTreeSet<NodeId>,
    field: ScaleField,
    percent: Percent,
    rounding: &RoundingPolicy,
) -> Result<MassEdit, AppError> {
    if percent.0 < -Decimal::ONE_HUNDRED {
        return Err(AppError::Invalid("el porcentaje no puede ser menor que −100 %".into()));
    }
    if percent.0.abs() > Decimal::from(10_000) {
        return Err(AppError::Invalid("el porcentaje debe estar entre −100 % y 10,000 %".into()));
    }
    let factor = Decimal::ONE + percent.as_fraction();
    let mut commands = Vec::new();
    let mut skipped = Vec::new();
    for id in concepts_in(budget, selection) {
        let n = budget.get(id).expect("existe");
        let label = if n.code.is_empty() { n.description.chars().take(30).collect() } else { n.code.clone() };
        let value = match field {
            ScaleField::Quantity => {
                let Some(v) = n.quantity.0.checked_mul(factor) else {
                    skipped.push(format!("{label}: el resultado se sale de rango"));
                    continue;
                };
                let q = Quantity(v).round(rounding.quantity_decimals, rounding.strategy);
                if !q.in_range() {
                    skipped.push(format!("{label}: el resultado se sale de rango"));
                    continue;
                }
                if q == n.quantity {
                    continue;
                }
                NodeValue::Quantity(q)
            }
            ScaleField::UnitPrice => {
                if n.price_origin == PriceOrigin::Matrix {
                    skipped.push(format!("{label}: su precio sale de la matriz"));
                    continue;
                }
                let Some(v) = n.unit_price.0.checked_mul(factor) else {
                    skipped.push(format!("{label}: el resultado se sale de rango"));
                    continue;
                };
                let m = Money(v).round(rounding.unit_price_decimals, rounding.strategy);
                if !m.in_range() {
                    skipped.push(format!("{label}: el resultado se sale de rango"));
                    continue;
                }
                if m == n.unit_price {
                    continue;
                }
                NodeValue::Money(m)
            }
        };
        let field = match field {
            ScaleField::Quantity => NodeField::Quantity,
            ScaleField::UnitPrice => NodeField::UnitPrice,
        };
        commands.push(Command::SetField { id, field, value });
    }
    let changed = commands.len();
    let command = (!commands.is_empty()).then(|| Command::Batch {
        label: format!("{} {} % en {changed} concepto(s)", field_label(field), percent.0.normalize()),
        commands,
    });
    Ok(MassEdit { command, changed, skipped })
}

fn field_label(f: ScaleField) -> &'static str {
    match f {
        ScaleField::Quantity => "Cantidad",
        ScaleField::UnitPrice => "PU",
    }
}

/// Campos de texto donde se busca y reemplaza.
pub const TEXT_FIELDS: [NodeField; 4] = [NodeField::Code, NodeField::Description, NodeField::Unit, NodeField::Notes];

/// Coincidencia de una búsqueda en la hoja.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    pub id: NodeId,
    pub field: NodeField,
    pub count: usize,
}

/// Busca `needle` en los campos indicados, en orden del presupuesto. Con
/// `scope` vacío busca en todo el presupuesto; si no, en lo seleccionado y lo
/// que contiene.
pub fn find(
    budget: &Budget,
    scope: &BTreeSet<NodeId>,
    needle: &str,
    fields: &[NodeField],
    opts: MatchOptions,
) -> Vec<Found> {
    if needle.is_empty() {
        return Vec::new();
    }
    let all = scope.is_empty();
    let mut out = Vec::new();
    for id in crate::clipboard::expand_selection(budget, |id| all || scope.contains(&id)) {
        let n = budget.get(id).expect("existe");
        for f in fields {
            if !f.applies_to(n.kind) {
                continue;
            }
            let text = match f {
                NodeField::Code => &n.code,
                NodeField::Description => &n.description,
                NodeField::Unit => &n.unit,
                NodeField::Notes => &n.notes,
                _ => continue,
            };
            let count = find_all(text, needle, opts).len();
            if count > 0 {
                out.push(Found { id, field: *f, count });
            }
        }
    }
    out
}

/// Comando que reemplaza `needle` por `replacement` en las coincidencias
/// dadas (todas o una). Devuelve el comando y cuántos reemplazos hace.
pub fn replace(
    budget: &Budget,
    hits: &[Found],
    needle: &str,
    replacement: &str,
    opts: MatchOptions,
) -> Result<(Option<Command>, usize), AppError> {
    if needle.is_empty() {
        return Err(AppError::Invalid("escriba el texto que desea buscar".into()));
    }
    let mut commands = Vec::new();
    let mut total = 0;
    for h in hits {
        let n = budget.get(h.id).ok_or_else(|| AppError::Invalid("un renglón ya no existe".into()))?;
        let text = match h.field {
            NodeField::Code => &n.code,
            NodeField::Description => &n.description,
            NodeField::Unit => &n.unit,
            NodeField::Notes => &n.notes,
            _ => continue,
        };
        let (new, count) = replace_all(text, needle, replacement, opts);
        if count == 0 || &new == text {
            continue;
        }
        let new = if matches!(h.field, NodeField::Code | NodeField::Unit) { new.trim().to_string() } else { new };
        total += count;
        commands.push(Command::SetField { id: h.id, field: h.field, value: NodeValue::Text(new) });
    }
    let command = (!commands.is_empty())
        .then(|| Command::Batch { label: format!("Reemplazar «{needle}» ({total})"), commands });
    Ok((command, total))
}

/// Opciones de numeración de claves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberingScheme {
    /// Texto antes de la clave del primer nivel (p. ej. «E-»).
    pub prefix: String,
    /// Separador entre niveles.
    pub separator: String,
    /// Dígitos por nivel (con ceros a la izquierda); los niveles más profundos
    /// usan el último valor.
    pub digits: Vec<usize>,
    /// Número inicial de cada nivel.
    pub start: u64,
    /// Incluir la clave del agrupador padre (`01.02.003`); si no, solo el número propio.
    pub hierarchical: bool,
    /// Numerar también los conceptos (si no, solo los agrupadores).
    pub include_concepts: bool,
    /// Numerar agrupadores y conceptos con contadores separados.
    pub separate_counters: bool,
}

impl Default for NumberingScheme {
    fn default() -> Self {
        Self {
            prefix: String::new(),
            separator: ".".into(),
            digits: vec![2, 2, 3],
            start: 1,
            hierarchical: true,
            include_concepts: true,
            separate_counters: false,
        }
    }
}

impl NumberingScheme {
    pub fn check(&self) -> Result<(), AppError> {
        if self.digits.is_empty() || self.digits.iter().any(|d| *d == 0 || *d > 9) {
            return Err(AppError::Invalid("los dígitos por nivel deben estar entre 1 y 9".into()));
        }
        if self.separator.chars().count() > 3 || self.prefix.chars().count() > 10 {
            return Err(AppError::Invalid("el separador admite 3 caracteres y el prefijo 10".into()));
        }
        if self.separator.contains(['\t', '\n']) || self.prefix.contains(['\t', '\n']) {
            return Err(AppError::Invalid("el separador y el prefijo no admiten tabuladores".into()));
        }
        if self.start > 1_000_000 {
            return Err(AppError::Invalid("el número inicial debe ser menor que un millón".into()));
        }
        Ok(())
    }

    fn width(&self, depth: usize) -> usize {
        *self.digits.get(depth).or(self.digits.last()).unwrap_or(&2)
    }
}

/// Comando que numera (o renumera) las claves. Con `scope` vacío numera todo
/// el presupuesto; si no, los agrupadores seleccionados y su contenido (la
/// clave del agrupador seleccionado se conserva y sirve de raíz).
pub fn renumber(
    budget: &Budget,
    scope: &BTreeSet<NodeId>,
    scheme: &NumberingScheme,
) -> Result<Option<Command>, AppError> {
    scheme.check()?;
    let mut commands = Vec::new();
    let visit = |parent_code: &str, parent: Option<NodeId>, depth: usize, cmds: &mut Vec<Command>| {
        fn walk(
            b: &Budget,
            s: &NumberingScheme,
            parent_code: &str,
            parent: Option<NodeId>,
            depth: usize,
            out: &mut Vec<Command>,
        ) {
            let (mut n_all, mut n_groups, mut n_concepts) = (s.start, s.start, s.start);
            for id in b.children_of(parent) {
                let node = b.get(*id).expect("existe");
                let numbered = node.is_group() || s.include_concepts;
                let counter = if s.separate_counters {
                    if node.is_group() { &mut n_groups } else { &mut n_concepts }
                } else {
                    &mut n_all
                };
                let own = format!("{:0width$}", *counter, width = s.width(depth));
                if numbered {
                    *counter += 1;
                }
                let code = if !numbered {
                    node.code.clone()
                } else if parent_code.is_empty() {
                    format!("{}{own}", s.prefix)
                } else if s.hierarchical {
                    format!("{parent_code}{}{own}", s.separator)
                } else {
                    own
                };
                if numbered && code != node.code {
                    out.push(Command::SetField {
                        id: *id,
                        field: NodeField::Code,
                        value: NodeValue::Text(code.clone()),
                    });
                }
                if node.is_group() {
                    walk(b, s, &code, Some(*id), depth + 1, out);
                }
            }
        }
        walk(budget, scheme, parent_code, parent, depth, cmds);
    };
    if scope.is_empty() {
        visit("", None, 0, &mut commands);
    } else {
        let roots = top_level(budget, scope);
        for id in roots {
            let n = budget.get(id).expect("existe");
            if n.is_group() {
                let code = n.code.clone();
                visit(&code, Some(id), budget.depth(id) + 1, &mut commands);
            }
        }
    }
    Ok((!commands.is_empty())
        .then(|| Command::Batch { label: format!("Numerar {} clave(s)", commands.len()), commands }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::ProjectDocument;
    use crate::history::History;
    use rust_decimal_macros::dec;

    /// [01 Prelim [c1, c2], 02 Albañilería [g21 [c3], c4], c5? no: c5 en 02]
    fn doc() -> (ProjectDocument, Vec<NodeId>) {
        let mut d = ProjectDocument::default();
        let b = &mut d.budget;
        let q = |v| Quantity(Decimal::from(v));
        let a = b.insert(None, None, BudgetNode::group("A", "Preliminares")).unwrap();
        let c1 = b.insert(Some(a), None, BudgetNode::concept("x1", "Trazo", "m2", q(10), Money(dec!(5.50)))).unwrap();
        let c2 = b.insert(Some(a), None, BudgetNode::concept("x2", "Limpieza", "m2", q(4), Money(dec!(2)))).unwrap();
        let g = b.insert(None, None, BudgetNode::group("B", "Albañilería")).unwrap();
        let g2 = b.insert(Some(g), None, BudgetNode::group("B1", "Muros")).unwrap();
        let c3 = b
            .insert(Some(g2), None, BudgetNode::concept("x3", "Muro de tabique", "m2", q(3), Money(dec!(300))))
            .unwrap();
        let c4 = b.insert(Some(g), None, BudgetNode::concept("x4", "Castillo", "m", q(7), Money(dec!(150)))).unwrap();
        (d, vec![a, c1, c2, g, g2, c3, c4])
    }

    fn codes(d: &ProjectDocument) -> Vec<String> {
        d.budget.preorder().into_iter().map(|id| d.budget.get(id).unwrap().code.clone()).collect()
    }

    fn apply(d: &mut ProjectDocument, h: &mut History, cmd: Command) {
        h.execute(cmd, d).unwrap();
    }

    #[test]
    fn drag_and_drop_moves_in_order_and_undoes() {
        let (mut d, ids) = doc();
        let (a, c1, c2, g, g2, c3, c4) = (ids[0], ids[1], ids[2], ids[3], ids[4], ids[5], ids[6]);
        let before = d.clone();
        let mut h = History::new();
        // Llevar c1 y c4 (de agrupadores distintos) antes de c3.
        let sel: BTreeSet<_> = [c4, c1].into();
        let cmd = move_nodes(&d.budget, &sel, DropTarget::Before(c3)).unwrap().unwrap();
        apply(&mut d, &mut h, cmd);
        assert_eq!(d.budget.children_of(Some(g2)), &[c1, c4, c3]);
        assert_eq!(d.budget.children_of(Some(a)), &[c2]);
        assert_eq!(d.budget.children_of(Some(g)), &[g2]);
        h.undo(&mut d).unwrap();
        assert_eq!(d, before);
        // Mover dentro del mismo agrupador hacia abajo.
        let cmd = move_nodes(&d.budget, &[c1].into(), DropTarget::After(c2)).unwrap().unwrap();
        apply(&mut d, &mut h, cmd);
        assert_eq!(d.budget.children_of(Some(a)), &[c2, c1]);
        // Soltar donde ya está no genera comando.
        assert!(move_nodes(&d.budget, &[c1].into(), DropTarget::After(c2)).unwrap().is_none());
        // Soltar un agrupador dentro de su propio contenido se rechaza.
        assert!(move_nodes(&d.budget, &[g].into(), DropTarget::Inside(g2)).is_err());
        assert!(move_nodes(&d.budget, &[g].into(), DropTarget::Before(c3)).is_err());
        // Dentro de un concepto no se puede.
        assert!(move_nodes(&d.budget, &[c2].into(), DropTarget::Inside(c3)).is_err());
        // Al final del primer nivel.
        let cmd = move_nodes(&d.budget, &[a].into(), DropTarget::End).unwrap().unwrap();
        apply(&mut d, &mut h, cmd);
        assert_eq!(d.budget.roots(), &[g, a]);
        // Mover un bloque contiguo una posición hacia arriba.
        let cmd = move_nodes(&d.budget, &[g, a].into(), DropTarget::Before(g)).unwrap();
        assert!(cmd.is_none(), "el bloque ya está en ese lugar");
    }

    #[test]
    fn drag_and_drop_many_positions_property() {
        // Prueba exhaustiva pequeña: cualquier selección de hermanos de la raíz
        // soltada antes o después de cualquier otro deja el orden esperado.
        let mut d = ProjectDocument::default();
        let ids: Vec<NodeId> =
            (0..5).map(|i| d.budget.insert(None, None, BudgetNode::group(format!("{i}"), "g")).unwrap()).collect();
        for mask in 1u32..32 {
            let sel: Vec<NodeId> =
                ids.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, x)| *x).collect();
            for anchor in &ids {
                for after in [false, true] {
                    let target = if after { DropTarget::After(*anchor) } else { DropTarget::Before(*anchor) };
                    let set: BTreeSet<_> = sel.iter().copied().collect();
                    // Orden esperado: los no movidos, con los movidos insertados junto al ancla.
                    let rest: Vec<NodeId> = ids.iter().copied().filter(|x| !set.contains(x)).collect();
                    let expected: Vec<NodeId> = if set.contains(anchor) {
                        let pos = ids.iter().position(|x| x == anchor).unwrap();
                        let before = ids[..pos].iter().filter(|x| !set.contains(x)).count();
                        let mut e = rest.clone();
                        for (k, s) in sel.iter().enumerate() {
                            e.insert(before + k, *s);
                        }
                        e
                    } else {
                        let pos = rest.iter().position(|x| x == anchor).unwrap() + usize::from(after);
                        let mut e = rest.clone();
                        for (k, s) in sel.iter().enumerate() {
                            e.insert(pos + k, *s);
                        }
                        e
                    };
                    let mut dd = d.clone();
                    if let Some(cmd) = move_nodes(&dd.budget, &set, target).unwrap() {
                        cmd.apply(&mut dd).unwrap();
                    }
                    assert_eq!(dd.budget.roots(), expected.as_slice(), "mask {mask} ancla {anchor} después {after}");
                }
            }
        }
    }

    #[test]
    fn group_selection_requires_siblings() {
        let (mut d, ids) = doc();
        let (a, c1, c2, g) = (ids[0], ids[1], ids[2], ids[3]);
        assert!(group_selection(&d.budget, &[c1, ids[6]].into(), "x").is_err());
        let mut h = History::new();
        let cmd = group_selection(&d.budget, &[c2, c1].into(), "Trazos").unwrap();
        apply(&mut d, &mut h, cmd);
        let newg = d.budget.children_of(Some(a))[0];
        assert_eq!(d.budget.get(newg).unwrap().description, "Trazos");
        assert_eq!(d.budget.children_of(Some(newg)), &[c1, c2]);
        // Agrupar dos capítulos de la raíz.
        let cmd = group_selection(&d.budget, &[a, g].into(), "").unwrap();
        apply(&mut d, &mut h, cmd);
        assert_eq!(d.budget.roots().len(), 1);
        h.undo(&mut d).unwrap();
        h.undo(&mut d).unwrap();
        assert_eq!(d.budget.children_of(Some(a)), &[c1, c2]);
    }

    #[test]
    fn scale_rounds_and_skips() {
        let (mut d, ids) = doc();
        let mut r = RoundingPolicy::default();
        r.unit_price_decimals = 2;
        // +10 % al PU de todo el presupuesto.
        let edit = scale(&d.budget, &BTreeSet::new(), ScaleField::UnitPrice, Percent(dec!(10)), &r).unwrap();
        assert_eq!(edit.changed, 4);
        edit.command.unwrap().apply(&mut d).unwrap();
        assert_eq!(d.budget.get(ids[1]).unwrap().unit_price.0, dec!(6.05));
        // −100 % deja en cero; menos de −100 % se rechaza.
        assert!(scale(&d.budget, &BTreeSet::new(), ScaleField::Quantity, Percent(dec!(-101)), &r).is_err());
        let edit = scale(&d.budget, &[ids[0]].into(), ScaleField::Quantity, Percent(dec!(-100)), &r).unwrap();
        assert_eq!(edit.changed, 2, "solo el capítulo seleccionado");
        // Un PU que sale de matriz no se toca.
        let mut d2 = d.clone();
        let mut n = d2.budget.get(ids[6]).unwrap().clone();
        n.price_origin = PriceOrigin::Matrix;
        let removed = d2.budget.remove_subtree(ids[6]).unwrap();
        let mut removed = removed;
        removed.nodes[0] = n;
        d2.budget.restore_subtree(removed).unwrap();
        let edit = scale(&d2.budget, &[ids[6]].into(), ScaleField::UnitPrice, Percent(dec!(5)), &r).unwrap();
        assert_eq!((edit.changed, edit.skipped.len()), (0, 1));
        assert!(edit.command.is_none());
    }

    #[test]
    fn find_and_replace() {
        let (mut d, ids) = doc();
        let o = MatchOptions::default();
        let hits = find(&d.budget, &BTreeSet::new(), "m2", &TEXT_FIELDS, o);
        assert_eq!(hits.len(), 3);
        let (cmd, n) = replace(&d.budget, &hits, "m2", "M2", o).unwrap();
        assert_eq!(n, 3);
        let mut h = History::new();
        apply(&mut d, &mut h, cmd.unwrap());
        assert_eq!(d.budget.get(ids[1]).unwrap().unit, "M2");
        // Solo un renglón.
        let one = find(&d.budget, &BTreeSet::new(), "muro", &[NodeField::Description], o);
        assert_eq!(one.len(), 2, "agrupador Muros y concepto Muro de tabique");
        let (cmd, _) = replace(&d.budget, &one[1..], "muro", "Pared", o).unwrap();
        apply(&mut d, &mut h, cmd.unwrap());
        assert_eq!(d.budget.get(ids[5]).unwrap().description, "Pared de tabique");
        assert_eq!(d.budget.get(ids[4]).unwrap().description, "Muros");
        h.undo(&mut d).unwrap();
        h.undo(&mut d).unwrap();
        assert_eq!(d.budget.get(ids[1]).unwrap().unit, "m2");
        assert!(replace(&d.budget, &hits, "", "x", o).is_err());
    }

    #[test]
    fn renumber_hierarchical_and_flat() {
        let (mut d, ids) = doc();
        let cmd = renumber(&d.budget, &BTreeSet::new(), &NumberingScheme::default()).unwrap().unwrap();
        cmd.apply(&mut d).unwrap();
        assert_eq!(codes(&d), vec!["01", "01.01", "01.02", "02", "02.01", "02.01.001", "02.02"]);
        // Segunda vez: nada cambia.
        assert!(renumber(&d.budget, &BTreeSet::new(), &NumberingScheme::default()).unwrap().is_none());
        // Contadores separados y prefijo.
        let s = NumberingScheme { prefix: "E-".into(), separate_counters: true, digits: vec![1], ..Default::default() };
        renumber(&d.budget, &BTreeSet::new(), &s).unwrap().unwrap().apply(&mut d).unwrap();
        assert_eq!(codes(&d), vec!["E-1", "E-1.1", "E-1.2", "E-2", "E-2.1", "E-2.1.1", "E-2.1"]);
        // No jerárquico, solo agrupadores, en el alcance de un capítulo.
        let s = NumberingScheme { hierarchical: false, include_concepts: false, digits: vec![3], ..Default::default() };
        renumber(&d.budget, &[ids[3]].into(), &s).unwrap().unwrap().apply(&mut d).unwrap();
        assert_eq!(d.budget.get(ids[4]).unwrap().code, "001");
        assert_eq!(d.budget.get(ids[6]).unwrap().code, "E-2.1", "los conceptos no se tocan");
        assert!(
            renumber(&d.budget, &BTreeSet::new(), &NumberingScheme { digits: vec![0], ..Default::default() }).is_err()
        );
    }
}
