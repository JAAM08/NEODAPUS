//! Operaciones de edición de la hoja de presupuesto expresadas como comandos.
//!
//! La interfaz solo decide *qué* pidió el usuario (sangrar, subir, pegar…);
//! aquí se decide *cómo* se traduce en comandos del dominio, y se prueba sin
//! interfaz gráfica.

use std::collections::{BTreeSet, HashSet};

use neodapus_domain::{Budget, BudgetNode, NodeId, NodeKind};

use crate::command::Command;
use crate::search::matches;

/// Renglón visible de la hoja de presupuesto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleRow {
    pub id: NodeId,
    pub depth: usize,
    pub kind: NodeKind,
    pub has_children: bool,
    /// El renglón coincide con el filtro (los ancestros se muestran como contexto).
    pub is_match: bool,
}

/// Renglones visibles según agrupadores contraídos y un filtro de texto.
/// Con filtro, se muestran las coincidencias y sus ancestros, ignorando el
/// contraído para que ninguna coincidencia quede oculta.
pub fn visible_rows(budget: &Budget, collapsed: &HashSet<NodeId>, filter: &str) -> Vec<VisibleRow> {
    let filter = filter.trim();
    let mut out = Vec::new();
    if filter.is_empty() {
        fn walk(b: &Budget, ids: &[NodeId], depth: usize, collapsed: &HashSet<NodeId>, out: &mut Vec<VisibleRow>) {
            for id in ids {
                let Some(n) = b.get(*id) else { continue };
                out.push(VisibleRow {
                    id: *id,
                    depth,
                    kind: n.kind,
                    has_children: !n.children().is_empty(),
                    is_match: true,
                });
                if n.is_group() && !collapsed.contains(id) {
                    walk(b, n.children(), depth + 1, collapsed, out);
                }
            }
        }
        walk(budget, budget.roots(), 0, collapsed, &mut out);
        return out;
    }
    let mut keep: HashSet<NodeId> = HashSet::new();
    let mut hits: HashSet<NodeId> = HashSet::new();
    for id in budget.preorder() {
        let n = budget.get(id).expect("preorden consistente");
        if matches(filter, &format!("{} {} {}", n.code, n.description, n.unit)) {
            hits.insert(id);
            let mut cur = Some(id);
            while let Some(c) = cur {
                if !keep.insert(c) {
                    break;
                }
                cur = budget.get(c).and_then(|x| x.parent);
            }
        }
    }
    for id in budget.preorder() {
        if keep.contains(&id) {
            let n = budget.get(id).expect("existe");
            out.push(VisibleRow {
                id,
                depth: budget.depth(id),
                kind: n.kind,
                has_children: !n.children().is_empty(),
                is_match: hits.contains(&id),
            });
        }
    }
    out
}

/// Quita de la selección los elementos cuyo ancestro también está seleccionado
/// y la ordena en preorden.
pub fn top_level(budget: &Budget, selection: &BTreeSet<NodeId>) -> Vec<NodeId> {
    budget
        .preorder()
        .into_iter()
        .filter(|id| selection.contains(id))
        .filter(|id| {
            let mut cur = budget.get(*id).and_then(|n| n.parent);
            while let Some(p) = cur {
                if selection.contains(&p) {
                    return false;
                }
                cur = budget.get(p).and_then(|n| n.parent);
            }
            true
        })
        .collect()
}

/// Dónde insertar un elemento nuevo respecto al elemento activo:
/// - sin activo: al final del presupuesto;
/// - activo agrupador: como último hijo del agrupador (`inside = true`) o
///   después de él como hermano;
/// - activo concepto: después de él, en su mismo agrupador.
pub fn insertion_point(budget: &Budget, active: Option<NodeId>, inside: bool) -> (Option<NodeId>, Option<usize>) {
    let Some(a) = active.and_then(|a| budget.get(a)) else {
        return (None, None);
    };
    if a.is_group() && inside {
        return (Some(a.id), None);
    }
    let idx = budget.index_in_parent(a.id).map(|i| i + 1);
    (a.parent, idx)
}

/// Comando para insertar un concepto nuevo. Un concepto no puede quedar en la
/// raíz si hay agrupadores; se coloca dentro del agrupador activo.
pub fn insert_concept(budget: &Budget, active: Option<NodeId>) -> Command {
    let inside = active.and_then(|a| budget.get(a)).is_some_and(|n| n.is_group());
    let (parent, index) = insertion_point(budget, active, inside);
    Command::Insert {
        parent,
        index,
        node: BudgetNode::concept("", "Concepto nuevo", "", Default::default(), Default::default()),
    }
}

/// Comando para insertar un agrupador nuevo como hermano del activo.
pub fn insert_group(budget: &Budget, active: Option<NodeId>) -> Command {
    let (parent, index) = insertion_point(budget, active, false);
    Command::Insert { parent, index, node: BudgetNode::group("", "Agrupador nuevo") }
}

/// Comando para insertar un agrupador nuevo un nivel abajo: queda como último
/// hijo del agrupador activo. Si el activo es un concepto, se inserta dentro
/// de su agrupador (mismo efecto que un agrupador hermano del concepto).
pub fn insert_group_child(budget: &Budget, active: Option<NodeId>) -> Command {
    let inside = active.and_then(|a| budget.get(a)).is_some_and(|n| n.is_group());
    let (parent, index) = insertion_point(budget, active, inside);
    Command::Insert { parent, index, node: BudgetNode::group("", "Agrupador nuevo") }
}

/// Agrupadores que hay que contraer para mostrar solo los primeros `level`
/// niveles (1 = solo los agrupadores de la raíz).
pub fn collapsed_for_level(budget: &Budget, level: usize) -> HashSet<NodeId> {
    budget
        .preorder()
        .into_iter()
        .filter(|id| budget.get(*id).is_some_and(|n| n.is_group()) && budget.depth(*id) + 1 >= level.max(1))
        .collect()
}

/// Comando para eliminar la selección (un solo paso de deshacer).
pub fn delete(budget: &Budget, selection: &BTreeSet<NodeId>) -> Option<Command> {
    let ids = top_level(budget, selection);
    if ids.is_empty() {
        return None;
    }
    Some(Command::Batch {
        label: format!("Eliminar {} elemento(s)", ids.len()),
        commands: ids.into_iter().map(|id| Command::Remove { id }).collect(),
    })
}

/// Sube (`delta = -1`) o baja (`delta = 1`) un elemento entre sus hermanos.
pub fn shift(budget: &Budget, id: NodeId, delta: isize) -> Option<Command> {
    let n = budget.get(id)?;
    let idx = budget.index_in_parent(id)? as isize;
    let len = budget.children_of(n.parent).len() as isize;
    let target = idx + delta;
    if target < 0 || target >= len {
        return None;
    }
    Some(Command::Move { id, parent: n.parent, index: target as usize })
}

/// Sangrar: el elemento pasa a ser el último hijo del agrupador hermano anterior.
pub fn indent(budget: &Budget, id: NodeId) -> Option<Command> {
    let n = budget.get(id)?;
    let idx = budget.index_in_parent(id)?;
    if idx == 0 {
        return None;
    }
    let prev = budget.children_of(n.parent)[idx - 1];
    let prev_node = budget.get(prev)?;
    if !prev_node.is_group() {
        return None;
    }
    Some(Command::Move { id, parent: Some(prev), index: prev_node.children().len() })
}

/// Desangrar: el elemento sale de su agrupador y queda justo después de él.
pub fn outdent(budget: &Budget, id: NodeId) -> Option<Command> {
    let n = budget.get(id)?;
    let parent = n.parent?;
    let grand = budget.get(parent)?.parent;
    let pidx = budget.index_in_parent(parent)?;
    Some(Command::Move { id, parent: grand, index: pidx + 1 })
}

/// Comando para pegar elementos interpretados del portapapeles, conservando
/// su jerarquía (profundidad relativa de cada uno).
pub fn paste(budget: &Budget, active: Option<NodeId>, nodes: Vec<(BudgetNode, usize)>) -> Option<Command> {
    if nodes.is_empty() {
        return None;
    }
    // Se pegan después del activo; si el activo es agrupador, dentro de él.
    let inside = active.and_then(|a| budget.get(a)).is_some_and(|n| n.is_group());
    let (parent, index) = insertion_point(budget, active, inside);
    Some(Command::InsertTree { parent, index, nodes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::ProjectDocument;
    use crate::history::History;
    use neodapus_domain::{Money, Quantity};

    fn doc() -> (ProjectDocument, NodeId, NodeId, NodeId, NodeId) {
        let mut d = ProjectDocument::default();
        let a = d.budget.insert(None, None, BudgetNode::group("01", "Preliminares")).unwrap();
        let c1 = d
            .budget
            .insert(Some(a), None, BudgetNode::concept("01.1", "Trazo", "m2", Quantity::ZERO, Money::ZERO))
            .unwrap();
        let c2 = d
            .budget
            .insert(Some(a), None, BudgetNode::concept("01.2", "Excavación", "m3", Quantity::ZERO, Money::ZERO))
            .unwrap();
        let b = d.budget.insert(None, None, BudgetNode::group("02", "Albañilería")).unwrap();
        (d, a, c1, c2, b)
    }

    #[test]
    fn collapse_and_filter() {
        let (d, a, c1, c2, b) = doc();
        let all = visible_rows(&d.budget, &HashSet::new(), "");
        assert_eq!(all.iter().map(|r| r.id).collect::<Vec<_>>(), vec![a, c1, c2, b]);
        let collapsed: HashSet<_> = [a].into();
        assert_eq!(visible_rows(&d.budget, &collapsed, "").len(), 2);
        let f = visible_rows(&d.budget, &collapsed, "excavacion");
        assert_eq!(f.iter().map(|r| r.id).collect::<Vec<_>>(), vec![a, c2]);
        assert!(!f[0].is_match && f[1].is_match);
    }

    #[test]
    fn indent_outdent_shift_roundtrip() {
        let (mut d, a, c1, c2, b) = doc();
        let mut h = History::new();
        // Bajar c1 → [c2, c1]
        h.execute(shift(&d.budget, c1, 1).unwrap(), &mut d).unwrap();
        assert_eq!(d.budget.children_of(Some(a)), &[c2, c1]);
        assert!(shift(&d.budget, c1, 1).is_none(), "ya es el último");
        // Desangrar c1 → queda después de a en la raíz
        h.execute(outdent(&d.budget, c1).unwrap(), &mut d).unwrap();
        assert_eq!(d.budget.roots(), &[a, c1, b]);
        // Sangrar c1 → vuelve a ser último hijo de a
        h.execute(indent(&d.budget, c1).unwrap(), &mut d).unwrap();
        assert_eq!(d.budget.children_of(Some(a)), &[c2, c1]);
        assert!(indent(&d.budget, c2).is_none(), "no hay hermano anterior");
        assert!(outdent(&d.budget, a).is_none(), "la raíz no se desangra");
        h.undo(&mut d).unwrap();
        h.undo(&mut d).unwrap();
        h.undo(&mut d).unwrap();
        assert_eq!(d.budget.children_of(Some(a)), &[c1, c2]);
    }

    #[test]
    fn insert_positions() {
        let (mut d, a, c1, _, b) = doc();
        let cmd = insert_concept(&d.budget, Some(c1));
        let id = cmd.apply(&mut d).unwrap().1.created[0];
        assert_eq!(d.budget.index_in_parent(id), Some(1));
        let id = insert_concept(&d.budget, Some(b)).apply(&mut d).unwrap().1.created[0];
        assert_eq!(d.budget.get(id).unwrap().parent, Some(b));
        let g = insert_group(&d.budget, Some(a)).apply(&mut d).unwrap().1.created[0];
        assert_eq!(d.budget.roots()[1], g);
        let g2 = insert_group(&d.budget, None).apply(&mut d).unwrap().1.created[0];
        assert_eq!(*d.budget.roots().last().unwrap(), g2);
    }

    #[test]
    fn delete_uses_top_level_only_and_undoes_in_one_step() {
        let (mut d, a, c1, _, _) = doc();
        let before = d.clone();
        let sel: BTreeSet<_> = [a, c1].into();
        assert_eq!(top_level(&d.budget, &sel), vec![a]);
        let mut h = History::new();
        h.execute(delete(&d.budget, &sel).unwrap(), &mut d).unwrap();
        assert_eq!(d.budget.len(), 1);
        h.undo(&mut d).unwrap();
        assert_eq!(d, before);
        assert!(delete(&d.budget, &BTreeSet::new()).is_none());
    }

    #[test]
    fn paste_inserts_in_order_after_active() {
        let (mut d, a, c1, c2, _) = doc();
        let nodes = vec![
            (BudgetNode::concept("X", "x", "m", Quantity::ZERO, Money::ZERO), 0),
            (BudgetNode::concept("Y", "y", "m", Quantity::ZERO, Money::ZERO), 0),
        ];
        let created = paste(&d.budget, Some(c1), nodes).unwrap().apply(&mut d).unwrap().1.created;
        assert_eq!(d.budget.children_of(Some(a)), &[c1, created[0], created[1], c2]);
    }

    #[test]
    fn group_child_and_levels() {
        let (mut d, a, c1, _c2, b) = doc();
        let created = insert_group_child(&d.budget, Some(a)).apply(&mut d).unwrap().1.created;
        let g = created[0];
        assert_eq!(d.budget.get(g).unwrap().parent, Some(a), "queda dentro del agrupador activo");
        assert_eq!(*d.budget.children_of(Some(a)).last().unwrap(), g);
        // Nivel 1: se contraen los agrupadores de la raíz; nivel 2: solo los del segundo nivel.
        let l1 = collapsed_for_level(&d.budget, 1);
        assert!(l1.contains(&a) && l1.contains(&b) && l1.contains(&g));
        let l2 = collapsed_for_level(&d.budget, 2);
        assert!(!l2.contains(&a) && l2.contains(&g));
        assert!(!l2.contains(&c1), "los conceptos nunca se contraen");
    }

    /// Estructura como (clave, clave del padre) en orden, para comparar presupuestos.
    fn shape(b: &Budget) -> Vec<(String, Option<String>)> {
        b.preorder()
            .into_iter()
            .map(|id| {
                let n = b.get(id).unwrap();
                (n.code.clone(), n.parent.and_then(|p| b.get(p)).map(|p| p.code.clone()))
            })
            .collect()
    }

    #[test]
    fn copy_and_paste_keeps_multilevel_hierarchy() {
        use crate::clipboard::{expand_selection, parse_tsv, to_tsv};
        // Presupuesto de tres niveles: capítulo > partida > subpartida > conceptos.
        let mut src = ProjectDocument::default();
        let b = &mut src.budget;
        let cap = b.insert(None, None, BudgetNode::group("01", "Cimentación")).unwrap();
        let par = b.insert(Some(cap), None, BudgetNode::group("01.01", "Zapatas")).unwrap();
        let sub = b.insert(Some(par), None, BudgetNode::group("01.01.01", "Aisladas")).unwrap();
        let q = Quantity(rust_decimal::Decimal::new(125, 1));
        let p = Money(rust_decimal::Decimal::new(48700, 2));
        b.insert(Some(sub), None, BudgetNode::concept("C1", "Zapata Z-1", "m3", q, p)).unwrap();
        b.insert(Some(sub), None, BudgetNode::concept("C2", "Zapata Z-2", "m3", q, p)).unwrap();
        b.insert(Some(par), None, BudgetNode::concept("C3", "Dado", "pza", q, p)).unwrap();
        b.insert(Some(cap), None, BudgetNode::concept("C4", "Plantilla", "m2", q, p)).unwrap();
        let cap2 = b.insert(None, None, BudgetNode::group("02", "Albañilería")).unwrap();
        b.insert(Some(cap2), None, BudgetNode::concept("C5", "Muro", "m2", q, p)).unwrap();

        // Se selecciona solo los dos capítulos: se copian con todo su contenido.
        let ids = expand_selection(&src.budget, |id| id == cap || id == cap2);
        assert_eq!(ids.len(), src.budget.len());
        let tsv = to_tsv(&src.budget, &ids, |_| Money::ZERO, true);
        let parsed = parse_tsv(&tsv);
        assert!(parsed.rejected.is_empty() && parsed.notes.is_empty(), "{parsed:?}");

        // Se pega en una obra vacía y queda idéntica en estructura y datos.
        let mut dst = ProjectDocument::default();
        let mut h = History::default();
        h.execute(paste(&dst.budget, None, parsed.nodes).unwrap(), &mut dst).unwrap();
        assert_eq!(shape(&dst.budget), shape(&src.budget));
        let c1 = dst.budget.preorder().into_iter().find(|id| dst.budget.get(*id).unwrap().code == "C1").unwrap();
        assert_eq!(dst.budget.get(c1).unwrap().quantity, q);
        assert_eq!(dst.budget.get(c1).unwrap().unit_price, p);

        // Deshacer deja la obra vacía y rehacer la recupera completa.
        h.undo(&mut dst).unwrap();
        assert!(dst.budget.is_empty());
        h.redo(&mut dst).unwrap();
        assert_eq!(shape(&dst.budget), shape(&src.budget));

        // Pegar una partida (con sus hijos) dentro de otro capítulo conserva su interior.
        let ids = expand_selection(&src.budget, |id| id == par);
        let parsed = parse_tsv(&to_tsv(&src.budget, &ids, |_| Money::ZERO, false));
        let mut d2 = src.clone();
        let created = paste(&d2.budget, Some(cap2), parsed.nodes).unwrap().apply(&mut d2).unwrap().1.created;
        let new_par = d2.budget.get(created[0]).unwrap();
        assert_eq!((new_par.code.as_str(), new_par.parent), ("01.01", Some(cap2)));
        assert_eq!(new_par.children().len(), 2, "la subpartida y el dado quedan dentro");
    }

    #[test]
    fn insert_tree_is_atomic_on_bad_structure() {
        let (mut d, _a, _c1, _c2, _b) = doc();
        let before = d.clone();
        // Un concepto no puede contener a otro: la profundidad 1 no tiene agrupador.
        let nodes = vec![
            (BudgetNode::concept("X", "x", "m", Quantity::ZERO, Money::ZERO), 0),
            (BudgetNode::concept("Y", "y", "m", Quantity::ZERO, Money::ZERO), 1),
        ];
        assert!(paste(&d.budget, None, nodes).unwrap().apply(&mut d).is_err());
        // Mismo contenido (solo avanza el contador interno de identificadores).
        assert_eq!(shape(&d.budget), shape(&before.budget));
        assert_eq!(d.budget.len(), before.budget.len());
    }
}
