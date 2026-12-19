//! Intercambio con el portapapeles en texto separado por tabuladores (TSV),
//! compatible con hojas de cálculo.
//!
//! Formato de columnas: `Clave, Descripción, Unidad, Cantidad, P. unitario`.
//! Un renglón sin unidad, cantidad ni precio se interpreta como agrupador.

use neodapus_domain::{Budget, BudgetNode, Money, NodeId, NodeKind, Quantity};

/// Encabezado que se escribe al copiar.
pub const HEADER: &str = "Clave\tDescripción\tUnidad\tCantidad\tP. unitario\tImporte";

/// Convierte los elementos indicados en TSV. `amount` da el importe de cada uno.
/// Con `with_header` se agrega el renglón de encabezados.
pub fn to_tsv(budget: &Budget, ids: &[NodeId], amount: impl Fn(NodeId) -> Money, with_header: bool) -> String {
    let mut lines: Vec<String> = Vec::with_capacity(ids.len() + 1);
    if with_header {
        lines.push(HEADER.to_string());
    }
    for id in ids {
        let Some(n) = budget.get(*id) else { continue };
        let mut out = String::new();
        let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        match n.kind {
            NodeKind::Group => {
                out.push_str(&format!("{}\t{}\t\t\t\t{}", clean(&n.code), clean(&n.description), amount(*id).0));
            }
            NodeKind::Concept => out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}",
                clean(&n.code),
                clean(&n.description),
                clean(&n.unit),
                n.quantity.0,
                n.unit_price.0,
                amount(*id).0
            )),
        }
        lines.push(out);
    }
    lines.join("\n")
}

/// Resultado de interpretar texto pegado.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ParsedPaste {
    pub nodes: Vec<BudgetNode>,
    /// Renglones que no se pudieron interpretar, con su número (desde 1) y motivo.
    pub rejected: Vec<(usize, String)>,
}

/// Interpreta texto TSV pegado desde una hoja de cálculo.
pub fn parse_tsv(text: &str) -> ParsedPaste {
    let mut out = ParsedPaste::default();
    for (i, line) in text.lines().enumerate() {
        let line_no = i + 1;
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').map(str::trim).collect();
        if i == 0 && cols.first().is_some_and(|c| c.eq_ignore_ascii_case("clave")) {
            continue; // encabezado
        }
        let get = |k: usize| cols.get(k).copied().unwrap_or("");
        let (code, desc, unit, qty, pu) = (get(0), get(1), get(2), get(3), get(4));
        if code.is_empty() && desc.is_empty() {
            out.rejected.push((line_no, "sin clave ni descripción".into()));
            continue;
        }
        if unit.is_empty() && qty.is_empty() && pu.is_empty() {
            out.nodes.push(BudgetNode::group(code, desc));
            continue;
        }
        let quantity = if qty.is_empty() { Ok(Quantity::ZERO) } else { qty.parse::<Quantity>() };
        let price = if pu.is_empty() { Ok(Money::ZERO) } else { pu.parse::<Money>() };
        match (quantity, price) {
            (Ok(q), Ok(p)) if !q.is_negative() => out.nodes.push(BudgetNode::concept(code, desc, unit, q, p)),
            (Ok(_), Ok(_)) => out.rejected.push((line_no, "cantidad negativa".into())),
            (Err(_), _) => out.rejected.push((line_no, format!("cantidad no numérica: «{qty}»"))),
            (_, Err(_)) => out.rejected.push((line_no, format!("precio no numérico: «{pu}»"))),
        }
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
        assert!(parsed.nodes[0].is_group());
        assert_eq!(parsed.nodes[0].description, "Cap uno");
        assert_eq!(parsed.nodes[1].quantity.0, dec!(12.5));
        assert_eq!(parsed.nodes[1].unit_price.0, dec!(350.10));
    }

    #[test]
    fn rejects_bad_numbers_and_accepts_excel_formats() {
        let p = parse_tsv("A\tx\tm\tdiez\t1\nB\ty\tm\t1,250.5\t$1,000.00\n\t\t\nC\tz\tm\t-1\t1");
        assert_eq!(p.nodes.len(), 1);
        assert_eq!(p.nodes[0].quantity.0, dec!(1250.5));
        assert_eq!(p.rejected.len(), 2, "el renglón vacío se ignora");
        assert_eq!(p.rejected[0].0, 1);
    }
}
