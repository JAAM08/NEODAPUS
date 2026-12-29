//! Configuración de columnas y campos personalizados de la hoja.
//!
//! Todas las funciones arman un comando; la validación completa (estructura y
//! fórmulas) se hace al aplicarlo, en un solo lugar.

use std::str::FromStr;

use neodapus_domain::text::fold;
use neodapus_domain::{
    ColumnKey, ColumnSpec, CustomField, CustomFieldKind, FieldId, FieldValue, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH,
    NodeId, Quantity, SheetSettings,
};

use crate::command::Command;
use crate::error::AppError;

/// Comando para agregar un campo nuevo; su columna queda visible al final.
pub fn add_field(sheet: &SheetSettings, name: &str, kind: CustomFieldKind) -> Result<(Command, FieldId), AppError> {
    let mut s = sheet.clone();
    let id = s.allocate_field_id()?;
    s.fields.push(CustomField { id, name: name.trim().to_string(), kind });
    s.columns.push(ColumnSpec { key: ColumnKey::Custom(id), visible: true, width: None });
    Ok((Command::SetSheet(Box::new(s)), id))
}

/// Comando para cambiar nombre o tipo de un campo.
pub fn update_field(
    sheet: &SheetSettings,
    id: FieldId,
    name: &str,
    kind: CustomFieldKind,
) -> Result<Command, AppError> {
    let mut s = sheet.clone();
    let old_name = {
        let f =
            s.fields.iter_mut().find(|f| f.id == id).ok_or_else(|| AppError::Invalid(format!("el {id} no existe")))?;
        let old = std::mem::replace(&mut f.name, name.trim().to_string());
        f.kind = kind;
        old
    };
    // Las fórmulas que usaban el nombre anterior se actualizan.
    if fold(old_name.trim()) != fold(name.trim()) {
        for f in &mut s.fields {
            if let CustomFieldKind::Formula { expression, .. } = &mut f.kind {
                *expression = with_new_name(expression, &old_name, name);
            }
        }
    }
    Ok(Command::SetSheet(Box::new(s)))
}

/// La fórmula con el nombre nuevo donde decía el anterior. Lee los corchetes como el lector de
/// fórmulas: los espacios junto a ellos no son parte del nombre (D‑195, decisión 5).
fn with_new_name(expression: &str, old: &str, new: &str) -> String {
    let old = fold(old.trim());
    let mut out = String::with_capacity(expression.len());
    let mut rest = expression;
    while let Some((before, (inside, after))) =
        rest.split_once('[').and_then(|(before, from)| Some((before, from.split_once(']')?)))
    {
        let name = if fold(inside.trim()) == old { new.trim() } else { inside };
        out.extend([before, "[", name, "]"]);
        rest = after;
    }
    out + rest
}

/// Interpreta lo que se captura en la celda de un campo. Vacío quita el valor.
pub fn parse_value(field: &CustomField, input: &str) -> Result<Option<FieldValue>, AppError> {
    let t = input.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let v = match field.kind {
        CustomFieldKind::Text => FieldValue::Text(t.to_string()),
        CustomFieldKind::Number { .. } => {
            let q = Quantity::from_str(t)
                .map_err(|e| AppError::Invalid(format!("«{}»: número no válido {e}", field.name)))?;
            FieldValue::Number(q.0)
        }
        CustomFieldKind::Formula { .. } => {
            return Err(AppError::Invalid(format!("«{}» se calcula con su fórmula", field.name)));
        }
    };
    field.check_value(&v)?;
    Ok(Some(v))
}

/// Comando para capturar el valor de un campo en un elemento.
pub fn set_value(sheet: &SheetSettings, node: NodeId, field: FieldId, input: &str) -> Result<Command, AppError> {
    let def = sheet.field(field).ok_or_else(|| AppError::Invalid(format!("el {field} no existe")))?;
    Ok(Command::SetExtra { id: node, field, value: parse_value(def, input)? })
}

/// Comando para cambiar el ancho de una columna (se guarda con la obra).
pub fn set_width(sheet: &SheetSettings, key: ColumnKey, width: f32) -> Option<Command> {
    if !width.is_finite() {
        return None;
    }
    let w = width.round().clamp(f32::from(MIN_COLUMN_WIDTH), f32::from(MAX_COLUMN_WIDTH)) as u16;
    let mut s = sheet.clone();
    let c = s.columns.iter_mut().find(|c| c.key == key)?;
    if c.width == Some(w) {
        return None;
    }
    c.width = Some(w);
    Some(Command::SetSheet(Box::new(s)))
}

/// Resultado de importar campos de otra obra.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ImportFields {
    pub command: Option<Command>,
    pub imported: Vec<String>,
    /// Campos que no se importaron, con el motivo.
    pub skipped: Vec<String>,
}

/// Importa los campos personalizados de otra obra que no existan (por nombre)
/// en ésta. Los valores no se copian (son de otros conceptos). Una fórmula se
/// importa solo si los campos que usa existen en el resultado.
pub fn import_fields(target: &SheetSettings, source: &SheetSettings) -> Result<ImportFields, AppError> {
    let mut s = target.clone();
    let mut out = ImportFields::default();
    let mut pending: Vec<&CustomField> = Vec::new();
    for f in &source.fields {
        if s.field_by_name(&f.name).is_some() {
            out.skipped.push(format!("«{}»: ya existe un campo con ese nombre", f.name));
        } else {
            pending.push(f);
        }
    }
    // Primero los capturables; luego las fórmulas cuyas referencias existan.
    for f in pending.iter().filter(|f| f.kind.is_capturable()) {
        let id = s.allocate_field_id()?;
        s.fields.push(CustomField { id, ..(*f).clone() });
        s.columns.push(ColumnSpec { key: ColumnKey::Custom(id), visible: true, width: source_width(source, f.id) });
        out.imported.push(f.name.clone());
    }
    for f in pending.iter().filter(|f| !f.kind.is_capturable()) {
        let CustomFieldKind::Formula { expression, .. } = &f.kind else { continue };
        if let Err(e) = neodapus_calc::check_formula(&s, expression) {
            out.skipped.push(format!("«{}»: {e}", f.name));
            continue;
        }
        let id = s.allocate_field_id()?;
        s.fields.push(CustomField { id, ..(*f).clone() });
        s.columns.push(ColumnSpec { key: ColumnKey::Custom(id), visible: true, width: source_width(source, f.id) });
        out.imported.push(f.name.clone());
    }
    if !out.imported.is_empty() {
        crate::command::check_sheet(&s)?;
        out.command = Some(Command::SetSheet(Box::new(s)));
    }
    Ok(out)
}

fn source_width(source: &SheetSettings, id: FieldId) -> Option<u16> {
    source.columns.iter().find(|c| c.key == ColumnKey::Custom(id)).and_then(|c| c.width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::ProjectDocument;
    use crate::history::History;
    use neodapus_domain::{BudgetNode, Money};
    use rust_decimal_macros::dec;

    #[test]
    fn add_capture_rename_and_formula_follow() {
        let mut d = ProjectDocument::default();
        let c =
            d.budget.insert(None, None, BudgetNode::concept("a", "a", "m", Quantity(dec!(2)), Money(dec!(3)))).unwrap();
        let mut h = History::new();
        let (cmd, peso) = add_field(&d.sheet, "Peso", CustomFieldKind::Number { decimals: 2 }).unwrap();
        h.execute(cmd, &mut d).unwrap();
        let (cmd, total) = add_field(
            &d.sheet,
            "Total",
            CustomFieldKind::Formula { expression: "[peso] * cantidad".into(), decimals: 2, sum_in_groups: true },
        )
        .unwrap();
        h.execute(cmd, &mut d).unwrap();
        h.execute(set_value(&d.sheet, c, peso, "1,250.5").unwrap(), &mut d).unwrap();
        assert_eq!(d.budget.get(c).unwrap().extra.get(&peso), Some(&FieldValue::Number(dec!(1250.5))));
        assert!(set_value(&d.sheet, c, peso, "diez").is_err());
        assert!(set_value(&d.sheet, c, total, "1").is_err(), "un campo calculado no se captura");
        // Renombrar actualiza la fórmula.
        h.execute(update_field(&d.sheet, peso, "Peso kg", CustomFieldKind::Number { decimals: 2 }).unwrap(), &mut d)
            .unwrap();
        let CustomFieldKind::Formula { expression, .. } = &d.sheet.field(total).unwrap().kind else { panic!() };
        assert_eq!(expression, "[Peso kg] * cantidad");
        // Nombre duplicado se rechaza al aplicar.
        let (dup, _) = add_field(&d.sheet, "TOTAL", CustomFieldKind::Text).unwrap();
        assert!(h.execute(dup, &mut d).is_err());
        // Vacío borra el valor.
        h.execute(set_value(&d.sheet, c, peso, "").unwrap(), &mut d).unwrap();
        assert!(d.budget.get(c).unwrap().extra.is_empty());
    }

    #[test]
    fn widths_are_clamped_and_saved() {
        let d = ProjectDocument::default();
        let key = d.sheet.columns[2].key;
        let Some(Command::SetSheet(s)) = set_width(&d.sheet, key, 5000.0) else { panic!() };
        assert_eq!(s.columns[2].width, Some(MAX_COLUMN_WIDTH));
        assert!(set_width(&d.sheet, key, f32::NAN).is_none());
    }

    #[test]
    fn import_skips_existing_and_broken_formulas() {
        let mut src = SheetSettings::default();
        for (name, kind) in [
            ("Peso", CustomFieldKind::Number { decimals: 2 }),
            ("Marca", CustomFieldKind::Text),
            ("Total", CustomFieldKind::Formula { expression: "[Peso]*2".into(), decimals: 2, sum_in_groups: false }),
        ] {
            let id = src.allocate_field_id().unwrap();
            src.fields.push(CustomField { id, name: name.into(), kind });
            src.columns.push(ColumnSpec { key: ColumnKey::Custom(id), visible: true, width: Some(90) });
        }
        let mut dst = SheetSettings::default();
        let id = dst.allocate_field_id().unwrap();
        dst.fields.push(CustomField { id, name: "marca".into(), kind: CustomFieldKind::Text });
        dst.columns.push(ColumnSpec { key: ColumnKey::Custom(id), visible: true, width: None });
        let r = import_fields(&dst, &src).unwrap();
        assert_eq!(r.imported, vec!["Peso", "Total"]);
        assert_eq!(r.skipped.len(), 1);
        let Some(Command::SetSheet(s)) = r.command else { panic!() };
        assert_eq!(s.fields.len(), 3);
        assert_eq!(s.columns.last().unwrap().width, Some(90));
        // Una fórmula cuyo campo no viene ni existe se omite.
        let mut only_formula = src.clone();
        only_formula.fields.retain(|f| f.name == "Total");
        only_formula.columns.retain(|c| match c.key {
            ColumnKey::Custom(id) => only_formula.fields.iter().any(|f| f.id == id),
            _ => true,
        });
        let r = import_fields(&SheetSettings::default(), &only_formula).unwrap();
        assert!(r.imported.is_empty() && r.command.is_none());
        assert_eq!(r.skipped.len(), 1);
    }
}
