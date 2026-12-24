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

use neodapus_domain::text::fold;
use neodapus_domain::{
    Budget, BudgetNode, CustomFieldKind, FieldId, FieldValue, Money, NodeId, NodeKind, Quantity, SheetSettings,
};

/// Encabezado que se escribe al copiar con encabezados.
pub const HEADER: &str = "Nivel\tClave\tDescripción\tUnidad\tCantidad\tP. unitario\tImporte\tTipo";

/// Nivel máximo que se acepta al pegar (protege de números absurdos).
const MAX_LEVEL: usize = 32;

/// Texto para una celda: sin tabuladores ni saltos de línea; uno que empieza con comilla
/// se escribe entre comillas (como Excel) para que al pegarlo no se pierdan.
pub fn clean(s: &str) -> String {
    let flat = s.replace(['\t', '\n', '\r'], " ");
    if flat.starts_with('"') { format!("\"{}\"", flat.replace('"', "\"\"")) } else { flat }
}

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
            // Un agrupador lleva su unidad y cantidad si las tiene; su precio
            // se calcula, así que va vacío. La columna «Tipo» dice qué es cada
            // renglón aunque un agrupador traiga cantidad.
            NodeKind::Group => {
                // Vacía = sin capturar; «0» = cero explícito (D-045).
                let qty = n.group_quantity.map(|q| q.0.to_string()).unwrap_or_default();
                format!(
                    "{level}\t{}\t{}\t{}\t{qty}\t\t{}\tagrupador",
                    clean(&n.code),
                    clean(&n.description),
                    clean(&n.unit),
                    amount(*id).0
                )
            }
            NodeKind::Concept => format!(
                "{level}\t{}\t{}\t{}\t{}\t{}\t{}\tconcepto",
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
    let owned = split_table(text);
    let lines: Vec<(usize, Vec<&str>)> =
        owned.iter().map(|(i, cells)| (*i, cells.iter().map(String::as_str).collect())).collect();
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
        // Con la columna «Tipo» (copiado desde NEODAPUS) el tipo es explícito;
        // sin ella, un renglón sin unidad, cantidad ni precio es agrupador.
        let declared = if with_level { fold(get(6).trim()) } else { String::new() };
        let is_group = match declared.as_str() {
            "agrupador" => true,
            "concepto" => false,
            _ => unit.is_empty() && qty.is_empty() && pu.is_empty(),
        };
        let node = if is_group {
            let mut g = BudgetNode::group(code, desc);
            if !qty.is_empty() {
                match qty.parse::<Quantity>() {
                    Ok(q) if !q.is_negative() => g.group_quantity = Some(q),
                    Ok(_) => {
                        out.rejected.push((line_no, "cantidad negativa".into()));
                        continue;
                    }
                    Err(e) => {
                        out.rejected.push((line_no, format!("cantidad no válida {e}")));
                        continue;
                    }
                }
            }
            g.unit = unit.to_string();
            g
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

/// A qué se asigna una columna del texto pegado en el asistente.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PasteTarget {
    Ignore,
    /// Nivel 1, 2, 3… (profundidad dentro de lo pegado).
    Level,
    /// «agrupador»/«concepto» (o A/C). Sin esta columna, un renglón sin
    /// unidad, cantidad ni precio es agrupador.
    Kind,
    Code,
    Description,
    Unit,
    Quantity,
    UnitPrice,
    Notes,
    Field(FieldId),
}

impl PasteTarget {
    pub fn label(self, sheet: &SheetSettings) -> String {
        match self {
            Self::Ignore => "(no usar)".into(),
            Self::Level => "Nivel".into(),
            Self::Kind => "Tipo".into(),
            Self::Code => "Clave".into(),
            Self::Description => "Descripción".into(),
            Self::Unit => "Unidad".into(),
            Self::Quantity => "Cantidad".into(),
            Self::UnitPrice => "P. unitario".into(),
            Self::Notes => "Notas".into(),
            Self::Field(id) => sheet.field(id).map_or_else(|| format!("{id}"), |f| f.name.clone()),
        }
    }

    /// Destinos posibles con la configuración de la obra (los campos
    /// calculados no se capturan).
    pub fn options(sheet: &SheetSettings) -> Vec<PasteTarget> {
        let mut v = vec![
            Self::Ignore,
            Self::Level,
            Self::Kind,
            Self::Code,
            Self::Description,
            Self::Unit,
            Self::Quantity,
            Self::UnitPrice,
            Self::Notes,
        ];
        v.extend(sheet.fields.iter().filter(|f| f.kind.is_capturable()).map(|f| Self::Field(f.id)));
        v
    }
}

/// Asignación de columnas para pegar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PasteMapping {
    pub columns: Vec<PasteTarget>,
    /// El primer renglón trae encabezados y no se pega.
    pub skip_header: bool,
}

impl PasteMapping {
    pub fn check(&self) -> Result<(), String> {
        let mut seen = HashSet::new();
        for c in &self.columns {
            if *c != PasteTarget::Ignore && !seen.insert(*c) {
                return Err("dos columnas tienen el mismo destino".into());
            }
        }
        if !seen.contains(&PasteTarget::Code) && !seen.contains(&PasteTarget::Description) {
            return Err("asigne al menos la columna de clave o la de descripción".into());
        }
        Ok(())
    }
}

/// Renglones no vacíos del texto, con su número (desde 1) y sus celdas.
pub fn split_table(text: &str) -> Vec<(usize, Vec<String>)> {
    let flat = |r: Vec<String>| r.into_iter().map(|c| c.replace('\n', " ")).collect();
    split_lines(text).into_iter().filter(|(_, r)| !is_blank(r)).map(|(i, r)| (i, flat(r))).collect()
}

/// Todos los renglones, también los vacíos, numerados como en la hoja de cálculo: una celda
/// con saltos de línea cuenta por uno. Solo se quitan los vacíos del final, que son el
/// salto con que termina lo copiado o celdas sin nada que pegar.
pub fn split_rows(text: &str) -> Vec<(usize, Vec<String>)> {
    let mut rows = split_lines(text);
    while rows.last().is_some_and(|(_, r)| is_blank(r)) {
        rows.pop();
    }
    rows.into_iter().enumerate().map(|(i, (_, r))| (i + 1, r)).collect()
}

/// `true` si ninguna celda trae nada.
pub fn is_blank(cells: &[String]) -> bool {
    cells.iter().all(String::is_empty)
}

/// Los renglones del texto con el número de su línea y sus celdas.
fn split_lines(text: &str) -> Vec<(usize, Vec<String>)> {
    let chars: Vec<char> = text.chars().collect();
    let mut rows = Vec::new();
    let mut i = 0;
    let mut line = 1;
    while i < chars.len() {
        let start_line = line;
        let mut cells = Vec::new();
        loop {
            let mut cell = String::new();
            match quoted_cell(&chars, i) {
                Some((value, next, breaks)) => {
                    cell = value;
                    i = next;
                    line += breaks;
                }
                None => {
                    while let Some(c) = chars.get(i).filter(|c| !matches!(c, '\t' | '\n' | '\r')) {
                        cell.push(*c);
                        i += 1;
                    }
                }
            }
            cells.push(cell.trim().to_string());
            match chars.get(i) {
                Some('\t') => i += 1,
                Some('\r') => {
                    i += 1;
                    if chars.get(i) == Some(&'\n') {
                        i += 1;
                    }
                    line += 1;
                    break;
                }
                Some('\n') => {
                    i += 1;
                    line += 1;
                    break;
                }
                _ => break,
            }
        }
        rows.push((start_line, cells));
    }
    rows
}

/// Celda entre comillas como la escribe Excel cuando el texto trae saltos de
/// línea o tabuladores: `"línea 1↵línea 2"`, con `""` para una comilla. Solo
/// cuenta si la comilla de cierre va seguida de tabulador, fin de renglón o
/// fin del texto; si no (por ejemplo `"Cople" 2`), la celda se lee tal cual.
/// Devuelve el texto con sus saltos de línea, la
/// posición siguiente y cuántos saltos de línea había dentro.
fn quoted_cell(chars: &[char], start: usize) -> Option<(String, usize, usize)> {
    if chars.get(start) != Some(&'"') {
        return None;
    }
    let mut value = String::new();
    let mut breaks = 0;
    let mut j = start + 1;
    loop {
        match chars.get(j)? {
            '"' if chars.get(j + 1) == Some(&'"') => {
                value.push('"');
                j += 2;
            }
            '"' => {
                j += 1;
                break;
            }
            '\r' => j += 1,
            '\n' => {
                breaks += 1;
                value.push('\n');
                j += 1;
            }
            c => {
                value.push(*c);
                j += 1;
            }
        }
    }
    match chars.get(j) {
        None | Some('\t' | '\n' | '\r') => Some((value, j, breaks)),
        _ => None,
    }
}

/// `true` si el texto tiene la forma que entiende el pegado directo (con
/// encabezado de NEODAPUS, cinco columnas o nivel numérico). Si no, conviene
/// abrir el asistente de columnas.
pub fn is_native_format(text: &str) -> bool {
    let rows = split_table(text);
    let Some((_, first)) = rows.first() else { return true };
    let head = first.first().map(|s| fold(s)).unwrap_or_default();
    if head == "nivel" || head == "clave" {
        return true;
    }
    let widths: HashSet<usize> = rows.iter().map(|(_, c)| c.len()).collect();
    let numeric_first = rows
        .iter()
        .all(|(_, c)| c.first().is_some_and(|x| x.parse::<usize>().is_ok_and(|n| (1..=MAX_LEVEL).contains(&n))));
    widths.iter().all(|w| *w <= 5 && *w >= 2) || (numeric_first && widths.iter().all(|w| *w >= 6 && *w <= 8))
}

/// Propone una asignación a partir de los encabezados (si los hay) o del
/// formato de NEODAPUS.
pub fn guess_mapping(text: &str, sheet: &SheetSettings) -> PasteMapping {
    let rows = split_table(text);
    let width = rows.iter().map(|(_, c)| c.len()).max().unwrap_or(0);
    let first: Vec<String> = rows.first().map(|(_, c)| c.clone()).unwrap_or_default();
    let by_name = |h: &str| -> Option<PasteTarget> {
        let h = fold(h.trim());
        let t = match h.as_str() {
            "nivel" | "nivel de agrupacion" => PasteTarget::Level,
            "tipo" => PasteTarget::Kind,
            "clave" | "partida" | "codigo" | "concepto clave" | "id" => PasteTarget::Code,
            "descripcion" | "concepto" | "descripcion del concepto" => PasteTarget::Description,
            "unidad" | "u" | "ud" | "um" => PasteTarget::Unit,
            "cantidad" | "cant" | "cant." => PasteTarget::Quantity,
            "p. unitario" | "pu" | "p.u." | "precio unitario" | "precio" => PasteTarget::UnitPrice,
            "notas" | "nota" | "observaciones" => PasteTarget::Notes,
            _ => return sheet.field_by_name(&h).filter(|f| f.kind.is_capturable()).map(|f| PasteTarget::Field(f.id)),
        };
        Some(t)
    };
    let named: Vec<Option<PasteTarget>> = first.iter().map(|h| by_name(h)).collect();
    if named.iter().filter(|x| x.is_some()).count() >= 2 {
        let mut used = HashSet::new();
        let mut columns: Vec<PasteTarget> = named
            .into_iter()
            .map(|t| match t {
                Some(t) if used.insert(t) => t,
                _ => PasteTarget::Ignore,
            })
            .collect();
        columns.resize(width, PasteTarget::Ignore);
        return PasteMapping { columns, skip_header: true };
    }
    let order =
        [PasteTarget::Code, PasteTarget::Description, PasteTarget::Unit, PasteTarget::Quantity, PasteTarget::UnitPrice];
    let mut columns: Vec<PasteTarget> = order.iter().copied().take(width).collect();
    columns.resize(width, PasteTarget::Ignore);
    PasteMapping { columns, skip_header: false }
}

/// Interpreta texto pegado con una asignación de columnas.
pub fn parse_mapped(text: &str, mapping: &PasteMapping, sheet: &SheetSettings) -> ParsedPaste {
    let mut out = ParsedPaste::default();
    if let Err(e) = mapping.check() {
        out.rejected.push((0, e));
        return out;
    }
    let rows = split_table(text);
    let has = |t: PasteTarget| mapping.columns.contains(&t);
    let with_level = has(PasteTarget::Level);
    let mut path: Vec<bool> = Vec::new();
    for (line_no, cells) in rows.into_iter().skip(usize::from(mapping.skip_header)) {
        let get = |t: PasteTarget| -> &str {
            mapping.columns.iter().position(|c| *c == t).and_then(|i| cells.get(i)).map(String::as_str).unwrap_or("")
        };
        let (code, desc, unit, qty, pu) = (
            get(PasteTarget::Code),
            get(PasteTarget::Description),
            get(PasteTarget::Unit),
            get(PasteTarget::Quantity),
            get(PasteTarget::UnitPrice),
        );
        if code.is_empty() && desc.is_empty() {
            out.rejected.push((line_no, "sin clave ni descripción".into()));
            continue;
        }
        let kind_text = fold(get(PasteTarget::Kind));
        let is_group = match kind_text.as_str() {
            "agrupador" | "a" | "capitulo" | "partida" | "grupo" => true,
            "concepto" | "c" => false,
            "" => unit.is_empty() && qty.is_empty() && pu.is_empty(),
            other => {
                out.rejected.push((line_no, format!("tipo desconocido «{other}» (use agrupador o concepto)")));
                continue;
            }
        };
        let mut node = if is_group {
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
        node.notes = get(PasteTarget::Notes).to_string();
        let mut bad_field = None;
        for (i, t) in mapping.columns.iter().enumerate() {
            let PasteTarget::Field(fid) = t else { continue };
            let raw = cells.get(i).map(String::as_str).unwrap_or("").trim();
            if raw.is_empty() {
                continue;
            }
            let Some(def) = sheet.field(*fid) else { continue };
            let value = match def.kind {
                CustomFieldKind::Text => FieldValue::Text(raw.to_string()),
                CustomFieldKind::Number { .. } => match raw.parse::<Quantity>() {
                    Ok(q) => FieldValue::Number(q.0),
                    Err(e) => {
                        bad_field = Some(format!("«{}» no válido {e}", def.name));
                        break;
                    }
                },
                CustomFieldKind::Formula { .. } => continue,
            };
            if let Err(e) = def.check_value(&value) {
                bad_field = Some(e.to_string());
                break;
            }
            node.extra.insert(*fid, value);
        }
        if let Some(e) = bad_field {
            out.rejected.push((line_no, e));
            continue;
        }
        let wanted = if with_level {
            match get(PasteTarget::Level).parse::<usize>() {
                Ok(n) if (1..=MAX_LEVEL).contains(&n) => n - 1,
                _ => {
                    out.rejected.push((line_no, format!("nivel no válido «{}»", get(PasteTarget::Level))));
                    continue;
                }
            }
        } else if node.is_group() {
            0
        } else {
            usize::MAX
        };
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
    fn group_unit_and_quantity_survive_copy_and_paste() {
        let mut b = Budget::default();
        let mut g = BudgetNode::group("01", "Casa tipo");
        g.unit = "casa".into();
        g.group_quantity = Some(Quantity(dec!(20)));
        let g = b.insert(None, None, g).unwrap();
        // Un agrupador con cero explícito y otro sin capturar.
        let mut z = BudgetNode::group("02", "Cero");
        z.group_quantity = Some(Quantity::ZERO);
        let z = b.insert(None, None, z).unwrap();
        let n = b.insert(None, None, BudgetNode::group("03", "Sin capturar")).unwrap();
        let c = b
            .insert(Some(g), None, BudgetNode::concept("01.1", "Muro", "m2", Quantity(dec!(3)), Money(dec!(10))))
            .unwrap();
        // Un concepto sin unidad, cantidad ni precio sigue siendo concepto.
        let e =
            b.insert(Some(g), None, BudgetNode::concept("01.2", "Pendiente", "", Quantity::ZERO, Money::ZERO)).unwrap();
        let tsv = to_tsv(&b, &[g, c, e, z, n], |_| Money::ZERO, true);
        let p = parse_tsv(&tsv);
        assert!(p.rejected.is_empty(), "{:?}", p.rejected);
        let kinds: Vec<(bool, &str, Option<rust_decimal::Decimal>, rust_decimal::Decimal)> = p
            .nodes
            .iter()
            .map(|(n, _)| (n.is_group(), n.unit.as_str(), n.group_quantity.map(|q| q.0), n.quantity.0))
            .collect();
        assert_eq!(
            kinds,
            vec![
                (true, "casa", Some(dec!(20)), dec!(0)),
                (false, "m2", None, dec!(3)),
                (false, "", None, dec!(0)),
                (true, "", Some(dec!(0)), dec!(0)),
                (true, "", None, dec!(0)),
            ]
        );
        assert!(is_native_format(&tsv));
    }

    #[test]
    fn excel_quoted_cells_and_line_endings() {
        // Como lo copia Excel: CRLF, celda con salto de línea entre comillas y
        // comillas dobladas, renglón final vacío.
        let text = "A-1\t\"Tubo conduit\r\nde 3/4\"\"\"\tm\t10\t88.56\r\nA-2\tCople 3/4\"\tpza\t2\t10.07\r\n";
        let rows = split_table(text);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].1[1], "Tubo conduit de 3/4\"");
        assert_eq!(rows[1].0, 3, "el número de renglón cuenta el salto de línea dentro de la celda");
        assert_eq!(rows[1].1[1], "Cople 3/4\"");
        let p = parse_tsv(text);
        assert_eq!(p.nodes.len(), 2, "{:?}", p.rejected);
        // Comillas que no encierran la celda completa se leen tal cual.
        assert_eq!(split_table("\"Cople\" 2\tx")[0].1[0], "\"Cople\" 2");
        assert_eq!(split_table("\"sin cierre\tx")[0].1[0], "\"sin cierre");
        // Un texto que empieza con comilla sobrevive copiar y pegar.
        let mut b = Budget::default();
        let c = b
            .insert(None, None, BudgetNode::concept("Q", "\"Especial\"", "pza", Quantity(dec!(1)), Money(dec!(1))))
            .unwrap();
        let tsv = to_tsv(&b, &[c], |_| Money(dec!(1)), false);
        assert_eq!(parse_tsv(&tsv).nodes[0].0.description, "\"Especial\"");
    }

    #[test]
    fn wizard_maps_arbitrary_columns() {
        use neodapus_domain::{ColumnKey, ColumnSpec, CustomField};
        let mut sheet = SheetSettings::default();
        let fid = sheet.allocate_field_id().unwrap();
        sheet.fields.push(CustomField { id: fid, name: "Peso".into(), kind: CustomFieldKind::Number { decimals: 2 } });
        sheet.columns.push(ColumnSpec { key: ColumnKey::Custom(fid), visible: true, width: None });
        // Hoja ajena: descripción primero, precio antes de la cantidad, columna extra.
        let text = "Concepto\tPrecio unitario\tCant.\tU\tPartida\tPeso\tProveedor\n\
                    Preliminares\t\t\t\t01\t\tx\n\
                    Trazo\t$5.50\t1,200\tm2\t01.01\t2.5\tElektron";
        assert!(!is_native_format(text));
        let m = guess_mapping(text, &sheet);
        assert!(m.skip_header);
        assert_eq!(
            m.columns,
            vec![
                PasteTarget::Description,
                PasteTarget::UnitPrice,
                PasteTarget::Quantity,
                PasteTarget::Unit,
                PasteTarget::Code,
                PasteTarget::Field(fid),
                PasteTarget::Ignore
            ]
        );
        let p = parse_mapped(text, &m, &sheet);
        assert!(p.rejected.is_empty(), "{:?}", p.rejected);
        assert_eq!(p.nodes.len(), 2);
        assert!(p.nodes[0].0.is_group());
        let c = &p.nodes[1].0;
        assert_eq!((c.code.as_str(), c.quantity.0, c.unit_price.0), ("01.01", dec!(1200), dec!(5.50)));
        assert_eq!(c.extra.get(&fid), Some(&FieldValue::Number(dec!(2.5))));
        assert_eq!(p.nodes[1].1, 1);
        // Asignación inválida.
        let bad = PasteMapping { columns: vec![PasteTarget::Code, PasteTarget::Code], skip_header: false };
        assert_eq!(parse_mapped("a\tb", &bad, &sheet).rejected.len(), 1);
        // Número inválido en campo personalizado: se rechaza el renglón.
        let p = parse_mapped("Concepto\tPeso\nTrazo\tdiez", &guess_mapping("Concepto\tPeso\tU", &sheet), &sheet);
        assert_eq!(p.rejected.len(), 1);
        assert!(is_native_format("01\tPreliminares\n01.1\tTrazo\tm2\t10\t5"));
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
