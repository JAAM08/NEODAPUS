//! Intercambio con el portapapeles en texto separado por tabuladores (TSV),
//! compatible con hojas de cálculo.
//!
//! Formato que escribe NEODAPUS:
//! `Nivel, Clave, Descripción, Unidad, Cantidad, P. unitario, Importe`.
//! «Nivel» (1, 2, 3…) es la profundidad dentro de lo copiado: así, al pegar,
//! cada concepto vuelve a quedar dentro de su agrupador.
//!
//! También se acepta el formato de cinco columnas de una hoja cualquiera
//! (`Clave, Descripción, Unidad, Cantidad, P. unitario`). Como no trae nivel,
//! cada agrupador recibe los conceptos que le siguen.
//!
//! Un renglón sin unidad, cantidad ni precio se interpreta como agrupador.

use std::collections::HashSet;

use neodapus_domain::{Budget, BudgetNode, Money, NodeId, NodeKind, Quantity};

/// Encabezado que se escribe al copiar con encabezados.
pub const HEADER: &str = "Nivel\tClave\tDescripción\tUnidad\tCantidad\tP. unitario\tImporte";

/// Nivel máximo que se acepta al pegar (protege de números absurdos).
const MAX_LEVEL: usize = 32;

/// Convierte los elementos indicados (en orden del presupuesto) en TSV.
/// `amount` da el importe de cada uno. Con `with_header` se agrega el
/// renglón de encabezados. El nivel de cada renglón es 1 más el número de
/// ancestros suyos que también se copian.
pub fn to_tsv(budget: &Budget, ids: &[NodeId], amount: impl Fn(NodeId) -> Money, with_header: bool) -> String {
    let selected: HashSet<NodeId> = ids.iter().copied().collect();
    let mut lines: Vec<String> = Vec::with_capacity(ids.len() + 1);
    if with_header {
        lines.push(HEADER.to_string());
    }
    let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
    for id in ids {
        let Some(n) = budget.get(*id) else { continue };
        let mut level = 1;
        let mut cur = n.parent;
        while let Some(p) = cur {
            if selected.contains(&p) {
                level += 1;
            }
            cur = budget.get(p).and_then(|x| x.parent);
        }
        let line = match n.kind {
            NodeKind::Group => {
                format!("{level}\t{}\t{}\t\t\t\t{}", clean(&n.code), clean(&n.description), amount(*id).0)
            }
            NodeKind::Concept => format!(
                "{level}\t{}\t{}\t{}\t{}\t{}\t{}",
                clean(&n.code),
                clean(&n.description),
                clean(&n.unit),
                n.quantity.0,
                n.unit_price.0,
                amount(*id).0
            ),
        };
        lines.push(line);
    }
    lines.join("\n")
}

/// Ids a copiar a partir de una selección: lo seleccionado y todo lo que
/// contienen los agrupadores seleccionados, en orden del presupuesto.
pub fn expand_selection(budget: &Budget, is_selected: impl Fn(NodeId) -> bool) -> Vec<NodeId> {
    budget
        .preorder()
        .into_iter()
        .filter(|id| {
            let mut cur = Some(*id);
            while let Some(c) = cur {
                if is_selected(c) {
                    return true;
                }
                cur = budget.get(c).and_then(|n| n.parent);
            }
            false
        })
        .collect()
}

/// Resultado de interpretar texto pegado.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ParsedPaste {
    /// Elementos en orden, con su profundidad relativa (0 = primer nivel de lo pegado).
    pub nodes: Vec<(BudgetNode, usize)>,
    /// Renglones que no se pudieron interpretar, con su número (desde 1) y motivo.
    pub rejected: Vec<(usize, String)>,
    /// Ajustes hechos para conservar una estructura válida.
    pub notes: Vec<(usize, String)>,
}

/// Interpreta texto TSV pegado desde una hoja de cálculo o desde NEODAPUS.
pub fn parse_tsv(text: &str) -> ParsedPaste {
    let mut out = ParsedPaste::default();
    let lines: Vec<(usize, Vec<&str>)> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| (i + 1, l.split('\t').map(str::trim).collect()))
        .collect();
    let mut start = 0;
    let mut with_level = None;
    if let Some((_, first)) = lines.first() {
        let head = first.first().copied().unwrap_or("");
        if head.eq_ignore_ascii_case("nivel") {
            with_level = Some(true);
            start = 1;
        } else if head.eq_ignore_ascii_case("clave") {
            with_level = Some(false);
            start = 1;
        }
    }
    let body = &lines[start..];
    // Sin encabezado: hay nivel si todos los renglones traen 6 o más columnas
    // y la primera es un número entero pequeño.
    let with_level = with_level.unwrap_or_else(|| {
        !body.is_empty()
            && body
                .iter()
                .all(|(_, c)| c.len() >= 6 && c[0].parse::<usize>().is_ok_and(|n| (1..=MAX_LEVEL).contains(&n)))
    });

    // Ruta desde el primer nivel hasta el último elemento aceptado: `true` si
    // es agrupador. Todos menos el último son agrupadores (son sus ancestros).
    let mut path: Vec<bool> = Vec::new();
    for (line_no, cols) in body {
        let line_no = *line_no;
        let off = usize::from(with_level);
        let get = |k: usize| cols.get(k + off).copied().unwrap_or("");
        let (code, desc, unit, qty, pu) = (get(0), get(1), get(2), get(3), get(4));
        if code.is_empty() && desc.is_empty() {
            out.rejected.push((line_no, "sin clave ni descripción".into()));
            continue;
        }
        let node = if unit.is_empty() && qty.is_empty() && pu.is_empty() {
            BudgetNode::group(code, desc)
        } else {
            let quantity = if qty.is_empty() { Ok(Quantity::ZERO) } else { qty.parse::<Quantity>() };
            let price = if pu.is_empty() { Ok(Money::ZERO) } else { pu.parse::<Money>() };
            match (quantity, price) {
                (Ok(q), Ok(p)) if !q.is_negative() => BudgetNode::concept(code, desc, unit, q, p),
                (Ok(_), Ok(_)) => {
                    out.rejected.push((line_no, "cantidad negativa".into()));
                    continue;
                }
                (Err(e), _) => {
                    out.rejected.push((line_no, format!("cantidad no válida {e}")));
                    continue;
                }
                (_, Err(e)) => {
                    out.rejected.push((line_no, format!("precio no válido {e}")));
                    continue;
                }
            }
        };
        // Profundidad pedida.
        let wanted = if with_level {
            match cols[0].parse::<usize>() {
                Ok(n) if (1..=MAX_LEVEL).contains(&n) => n - 1,
                _ => {
                    out.rejected.push((line_no, format!("nivel no válido «{}»", cols[0])));
                    continue;
                }
            }
        } else if node.is_group() {
            0
        } else {
            // Formato sin nivel: el concepto entra en el último agrupador.
            usize::MAX
        };
        // Lo más profundo posible: dentro del último elemento si es agrupador,
        // o junto a él si es concepto (un concepto no tiene hijos).
        let max_allowed = match path.last() {
            None => 0,
            Some(true) => path.len(),
            Some(false) => path.len() - 1,
        };
        let depth = wanted.min(max_allowed);
        if wanted != usize::MAX && depth != wanted {
            out.notes.push((line_no, format!("nivel {} ajustado a {}", wanted + 1, depth + 1)));
        }
        path.truncate(depth);
        path.push(node.is_group());
        out.nodes.push((node, depth));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn roundtrip_copy_paste() {
        let mut b = Budget::new();
        let g = b.insert(None, None, BudgetNode::group("01", "Cap\tuno")).unwrap();
        let c = b
            .insert(
                Some(g),
                None,
                BudgetNode::concept("01.01", "Muro", "m2", Quantity(dec!(12.5)), Money(dec!(350.10))),
            )
            .unwrap();
        let tsv = to_tsv(&b, &[g, c], |_| Money(dec!(1)), true);
        assert_eq!(to_tsv(&b, &[g, c], |_| Money(dec!(1)), false).lines().count(), 2);
        let parsed = parse_tsv(&tsv);
        assert!(parsed.rejected.is_empty());
        assert_eq!(parsed.nodes.len(), 2);
        assert!(parsed.nodes[0].0.is_group());
        assert_eq!(parsed.nodes[0].0.description, "Cap uno");
        assert_eq!((parsed.nodes[0].1, parsed.nodes[1].1), (0, 1), "el concepto queda dentro del agrupador");
        assert_eq!(parsed.nodes[1].0.quantity.0, dec!(12.5));
        assert_eq!(parsed.nodes[1].0.unit_price.0, dec!(350.10));
    }

    #[test]
    fn rejects_bad_numbers_and_accepts_excel_formats() {
        let p = parse_tsv("A\tx\tm\tdiez\t1\nB\ty\tm\t1,250.5\t$1,000.00\n\t\t\nC\tz\tm\t-1\t1");
        assert_eq!(p.nodes.len(), 1);
        assert_eq!(p.nodes[0].0.quantity.0, dec!(1250.5));
        assert_eq!(p.rejected.len(), 2, "el renglón vacío se ignora");
        assert_eq!(p.rejected[0].0, 1);
    }

    #[test]
    fn plain_spreadsheet_groups_take_following_concepts() {
        // Cinco columnas, sin nivel: cada agrupador recibe los conceptos que le siguen.
        let p = parse_tsv("01\tPreliminares\n01.1\tTrazo\tm2\t10\t5\n02\tCimentación\n02.1\tExcavación\tm3\t3\t200");
        let depths: Vec<usize> = p.nodes.iter().map(|(_, d)| *d).collect();
        assert_eq!(depths, vec![0, 1, 0, 1]);
    }

    #[test]
    fn invalid_levels_are_adjusted_or_rejected() {
        // El primer renglón no puede empezar en nivel 3; un concepto no puede tener hijos.
        let p = parse_tsv("3\tA\tGrupo\t\t\t\t0\n2\tA.1\tConcepto\tm\t1\t1\t1\n3\tA.1.1\tHijo de concepto\tm\t1\t1\t1");
        let depths: Vec<usize> = p.nodes.iter().map(|(_, d)| *d).collect();
        assert_eq!(depths, vec![0, 1, 1]);
        assert_eq!(p.notes.len(), 2);
        let bad = parse_tsv("Nivel\tClave\tDescripción\tUnidad\tCantidad\tP. unitario\nx\tA\tGrupo\t\t\t");
        assert_eq!(bad.rejected.len(), 1);
    }
}
