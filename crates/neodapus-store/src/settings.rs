//! Datos que agrega M1.1: configuración de la hoja, divisiones y logotipos
//! de la obra, y versiones del presupuesto. M1.2.4 agrega las columnas de las listas de
//! recursos.

use std::collections::BTreeMap;

use chrono::NaiveDateTime;
use neodapus_app::StoreFailure;
use neodapus_domain::{
    BudgetVersion, ColumnKey, ColumnSpec, CustomField, CustomFieldKind, Division, FieldId, ImageFormat, LevelStyle,
    Logo, ProjectInfo, ResourceColumn, ResourceColumnSpec, ResourceColumns, ResourceList, RoundingPolicy,
    RoundingStrategy, SheetSettings, VERSION_DATE_FORMAT, VersionId, VersionKind, VersionList, with_new_columns,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::nodes::{Tree, TreeWriter, read_tree};
use crate::sqlite::{fail, id_from_sql, id_to_sql};

fn idx(i: usize) -> rusqlite::Result<i64> {
    i64::try_from(i).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn color_to_sql(c: Option<[u8; 3]>) -> Option<String> {
    c.map(|[r, g, b]| format!("#{r:02X}{g:02X}{b:02X}"))
}

fn color_from_sql(s: Option<String>, what: &str) -> Result<Option<[u8; 3]>, StoreFailure> {
    let Some(s) = s else { return Ok(None) };
    let bad = || StoreFailure(format!("color inválido «{s}» en {what}; se esperaba #RRGGBB"));
    let hex = s.strip_prefix('#').ok_or_else(bad)?;
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(bad());
    }
    let p = |k: usize| u8::from_str_radix(&hex[k..k + 2], 16).map_err(|_| bad());
    Ok(Some([p(0)?, p(2)?, p(4)?]))
}

fn small_uint(v: i64, what: &str, max: u32) -> Result<u32, StoreFailure> {
    u32::try_from(v)
        .ok()
        .filter(|d| *d <= max)
        .ok_or_else(|| StoreFailure(format!("valor inválido en {what} ({v}); debe estar entre 0 y {max}")))
}

pub(crate) fn flag(v: i64, what: &str) -> Result<bool, StoreFailure> {
    match v {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(StoreFailure(format!("valor inválido en {what} ({v}); se esperaba 0 o 1"))),
    }
}

// ---------------------------------------------------------------- obra

/// Escribe divisiones y logotipos (las tablas deben estar vacías).
pub fn write_info_extra(tx: &Transaction<'_>, info: &ProjectInfo) -> rusqlite::Result<usize> {
    let mut rows = 0;
    for (i, d) in info.divisions.iter().enumerate() {
        rows += tx.execute(
            "INSERT INTO division (sort_index, label, value) VALUES (?1, ?2, ?3)",
            params![idx(i)?, d.label, d.value],
        )?;
    }
    for (role, logo) in [("cliente", &info.client_logo), ("concursante", &info.contractor_logo)] {
        if let Some(l) = logo {
            rows += tx.execute(
                "INSERT INTO logo (role, format, data) VALUES (?1, ?2, ?3)",
                params![role, l.format.key(), l.bytes],
            )?;
        }
    }
    Ok(rows)
}

pub fn read_info_extra(conn: &Connection, info: &mut ProjectInfo) -> Result<(), StoreFailure> {
    let ctx = "lectura de divisiones";
    let mut stmt = conn.prepare("SELECT label, value FROM division ORDER BY sort_index").map_err(fail(ctx))?;
    let rows = stmt.query_map([], |r| Ok(Division { label: r.get(0)?, value: r.get(1)? })).map_err(fail(ctx))?;
    for d in rows {
        info.divisions.push(d.map_err(fail(ctx))?);
    }
    for role in ["cliente", "concursante"] {
        let row: Option<(String, Vec<u8>)> = conn
            .query_row("SELECT format, data FROM logo WHERE role = ?1", [role], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()
            .map_err(fail("lectura de logotipos"))?;
        let logo = match row {
            None => None,
            Some((format, bytes)) => {
                let format = ImageFormat::from_key(&format)
                    .ok_or_else(|| StoreFailure(format!("formato de logotipo desconocido «{format}»")))?;
                Some(Logo { format, bytes })
            }
        };
        match role {
            "cliente" => info.client_logo = logo,
            _ => info.contractor_logo = logo,
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- hoja

/// Escribe la configuración de la hoja (las tablas deben estar vacías).
pub fn write_sheet(tx: &Transaction<'_>, sheet: &SheetSettings) -> rusqlite::Result<usize> {
    let mut rows = 0;
    for (i, f) in sheet.fields.iter().enumerate() {
        let (decimals, expression, sum) = match &f.kind {
            CustomFieldKind::Text => (0, String::new(), false),
            CustomFieldKind::Number { decimals } => (*decimals, String::new(), false),
            CustomFieldKind::Formula { expression, decimals, sum_in_groups } => {
                (*decimals, expression.clone(), *sum_in_groups)
            }
        };
        rows += tx.execute(
            "INSERT INTO custom_field (id, sort_index, name, kind, decimals, expression, sum_in_groups)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id_to_sql(f.id.0)?, idx(i)?, f.name, f.kind.key(), decimals, expression, sum],
        )?;
    }
    for (i, c) in sheet.columns.iter().enumerate() {
        rows += tx.execute(
            "INSERT INTO sheet_column (sort_index, key, visible, width) VALUES (?1, ?2, ?3, ?4)",
            params![idx(i)?, c.key.storage_key(), c.visible, c.width],
        )?;
    }
    for (i, s) in sheet.level_styles.iter().enumerate() {
        rows += tx.execute(
            "INSERT INTO level_style (depth, bold, italic, text_color, fill_color) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![idx(i)?, s.bold, s.italic, color_to_sql(s.text_color), color_to_sql(s.fill_color)],
        )?;
    }
    Ok(rows)
}

/// Lee la configuración de la hoja. Una obra de M1.0 (sin columnas
/// guardadas) recibe la configuración inicial.
pub fn read_sheet(conn: &Connection) -> Result<SheetSettings, StoreFailure> {
    let ctx = "lectura de la configuración de la hoja";
    let mut sheet = SheetSettings::default();
    let mut fields = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, name, kind, decimals, expression, sum_in_groups FROM custom_field ORDER BY sort_index")
            .map_err(fail(ctx))?;
        let mapped = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, i64>(5)?,
                ))
            })
            .map_err(fail(ctx))?;
        for m in mapped {
            let (id, name, kind, decimals, expression, sum) = m.map_err(fail(ctx))?;
            let what = format!("el campo «{name}»");
            let decimals = small_uint(decimals, &format!("los decimales de {what}"), RoundingPolicy::MAX_DECIMALS)?;
            let kind = match kind.as_str() {
                "texto" => CustomFieldKind::Text,
                "numero" => CustomFieldKind::Number { decimals },
                "formula" => CustomFieldKind::Formula {
                    expression,
                    decimals,
                    sum_in_groups: flag(sum, &format!("la suma por agrupador de {what}"))?,
                },
                other => return Err(StoreFailure(format!("tipo de campo desconocido «{other}» en {what}"))),
            };
            fields.push(CustomField { id: FieldId(id_from_sql(id, &what)?), name, kind });
        }
    }
    sheet.next_field_id = fields.iter().map(|f| f.id.0).max().map_or(1, |m| m + 1);
    sheet.fields = fields;
    let mut columns = Vec::new();
    {
        let mut stmt =
            conn.prepare("SELECT key, visible, width FROM sheet_column ORDER BY sort_index").map_err(fail(ctx))?;
        let mapped = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, Option<i64>>(2)?)))
            .map_err(fail(ctx))?;
        for m in mapped {
            let (key, visible, width) = m.map_err(fail(ctx))?;
            let k = ColumnKey::from_storage_key(&key)
                .ok_or_else(|| StoreFailure(format!("columna desconocida «{key}» en la hoja")))?;
            let width = width
                .map(|w| {
                    u16::try_from(w).map_err(|_| StoreFailure(format!("ancho inválido ({w}) en la columna «{key}»")))
                })
                .transpose()?;
            columns.push(ColumnSpec { key: k, visible: flag(visible, &format!("la columna «{key}»"))?, width });
        }
    }
    if !columns.is_empty() || !sheet.fields.is_empty() {
        sheet.columns = columns;
    }
    let mut styles = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT depth, bold, italic, text_color, fill_color FROM level_style ORDER BY depth")
            .map_err(fail(ctx))?;
        let mapped = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                ))
            })
            .map_err(fail(ctx))?;
        for (expected, m) in mapped.enumerate() {
            let (depth, bold, italic, text, fill) = m.map_err(fail(ctx))?;
            if usize::try_from(depth).ok() != Some(expected) {
                return Err(StoreFailure(format!("los estilos de nivel tienen un hueco en el nivel {}", expected + 1)));
            }
            let what = format!("el estilo del nivel {}", expected + 1);
            styles.push(LevelStyle {
                bold: flag(bold, &what)?,
                italic: flag(italic, &what)?,
                text_color: color_from_sql(text, &what)?,
                fill_color: color_from_sql(fill, &what)?,
            });
        }
    }
    if !styles.is_empty() {
        sheet.level_styles = styles;
    }
    neodapus_app::command::check_sheet(&sheet)
        .map_err(|e| StoreFailure(format!("configuración de la hoja inconsistente: {e}")))?;
    Ok(sheet)
}

// ---------------------------------------------------------------- listas de recursos

/// Escribe las columnas de las listas que el usuario cambió (la tabla debe estar vacía).
pub fn write_resource_columns(tx: &Transaction<'_>, columns: &ResourceColumns) -> rusqlite::Result<usize> {
    let mut rows = 0;
    for (list, columns) in columns.changed() {
        for (i, c) in columns.iter().enumerate() {
            rows += tx.execute(
                "INSERT INTO resource_column (list, sort_index, key, visible, width) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![list.key(), idx(i)?, c.column.key(), c.visible, c.width],
            )?;
        }
    }
    Ok(rows)
}

/// Cambia lo guardado por esas columnas. Si la tabla falta o no tiene sus campos, que es de
/// lo que se avisa al abrir, se vuelve a crear como la hace la migración.
pub fn replace_resource_columns(tx: &Transaction<'_>, columns: &ResourceColumns) -> rusqlite::Result<usize> {
    let usable = tx.prepare("SELECT list, sort_index, key, visible, width FROM resource_column").is_ok();
    let mut rows = 0;
    if usable {
        rows += tx.execute("DELETE FROM resource_column", [])?;
    } else {
        tx.execute_batch("DROP TABLE IF EXISTS resource_column")?;
        tx.execute_batch(crate::migrations::RESOURCE_COLUMN_TABLE)?;
    }
    rows += write_resource_columns(tx, columns)?;
    Ok(rows)
}

/// Lee las columnas de las listas de recursos.
pub fn read_resource_columns(conn: &Connection) -> Result<ResourceColumns, StoreFailure> {
    let ctx = "lectura de las columnas de los catálogos";
    let mut lists: BTreeMap<ResourceList, Vec<ResourceColumnSpec>> = BTreeMap::new();
    let mut stmt = conn
        .prepare("SELECT list, key, visible, width FROM resource_column ORDER BY list, sort_index")
        .map_err(fail(ctx))?;
    let mapped = stmt
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, Option<i64>>(3)?))
        })
        .map_err(fail(ctx))?;
    for m in mapped {
        let (list, key, visible, width) = m.map_err(fail(ctx))?;
        let list = ResourceList::from_key(&list)
            .ok_or_else(|| StoreFailure(format!("columnas de una lista desconocida «{list}»")))?;
        let what = format!("la columna «{key}» de {}", list.label());
        let column = ResourceColumn::from_key(&key).ok_or_else(|| StoreFailure(format!("no se conoce {what}")))?;
        let width = width
            .map(|w| u16::try_from(w).map_err(|_| StoreFailure(format!("ancho inválido ({w}) en {what}"))))
            .transpose()?;
        lists.entry(list).or_default().push(ResourceColumnSpec { column, visible: flag(visible, &what)?, width });
    }
    let mut out = ResourceColumns::default();
    for (list, columns) in lists {
        let columns = with_new_columns(list, columns);
        out.set(list, columns).map_err(|e| StoreFailure(format!("columnas de {}: {e}", list.label())))?;
    }
    Ok(out)
}

// ---------------------------------------------------------------- versiones

pub fn write_version(tx: &Transaction<'_>, v: &BudgetVersion, sort_index: usize) -> rusqlite::Result<usize> {
    let r = &v.rounding;
    let id = id_to_sql(v.id.0)?;
    let mut rows = tx.execute(
        "INSERT INTO budget_version (id, sort_index, kind, name, created, notes, frozen, quantity_decimals,
            unit_price_decimals, amount_decimals, rounding_strategy)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            id,
            idx(sort_index)?,
            v.kind.key(),
            v.name,
            v.created.format(VERSION_DATE_FORMAT).to_string(),
            v.notes,
            v.frozen,
            r.quantity_decimals,
            r.unit_price_decimals,
            r.amount_decimals,
            r.strategy.key()
        ],
    )?;
    tx.execute("UPDATE budget_version SET group_quantities = ?1 WHERE id = ?2", params![r.group_quantities, id])?;
    let mut w = TreeWriter::new(tx, Tree::Version(id))?;
    rows += w.insert_all(&v.budget)?;
    Ok(rows)
}

pub fn delete_version(tx: &Transaction<'_>, id: VersionId) -> rusqlite::Result<usize> {
    let id = id_to_sql(id.0)?;
    Ok(tx.execute("DELETE FROM version_node_value WHERE version_id = ?1", [id])?
        + tx.execute("DELETE FROM version_node WHERE version_id = ?1", [id])?
        + tx.execute("DELETE FROM budget_version WHERE id = ?1", [id])?)
}

pub fn read_versions(conn: &Connection) -> Result<VersionList, StoreFailure> {
    let ctx = "lectura de versiones";
    let mut heads = Vec::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT id, kind, name, created, notes, frozen, quantity_decimals, unit_price_decimals,
                    amount_decimals, rounding_strategy, group_quantities FROM budget_version ORDER BY sort_index",
            )
            .map_err(fail(ctx))?;
        let mapped = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    [r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?],
                    [r.get::<_, i64>(5)?, r.get::<_, i64>(6)?, r.get::<_, i64>(7)?, r.get::<_, i64>(8)?],
                    r.get::<_, String>(9)?,
                    r.get::<_, i64>(10)?,
                ))
            })
            .map_err(fail(ctx))?;
        for m in mapped {
            heads.push(m.map_err(fail(ctx))?);
        }
    }
    let mut items = Vec::with_capacity(heads.len());
    for (id, [kind, name, created, notes], [frozen, qd, pd, ad], strategy, gq) in heads {
        let what = format!("la versión «{name}»");
        let max = RoundingPolicy::MAX_DECIMALS;
        items.push(BudgetVersion {
            id: VersionId(id_from_sql(id, &what)?),
            kind: VersionKind::from_key(&kind)
                .ok_or_else(|| StoreFailure(format!("tipo de versión desconocido «{kind}» en {what}")))?,
            created: NaiveDateTime::parse_from_str(&created, VERSION_DATE_FORMAT)
                .map_err(|_| StoreFailure(format!("fecha inválida «{created}» en {what}")))?,
            notes,
            frozen: flag(frozen, &what)?,
            rounding: RoundingPolicy {
                quantity_decimals: small_uint(qd, &format!("los decimales de cantidad de {what}"), max)?,
                unit_price_decimals: small_uint(pd, &format!("los decimales de precio de {what}"), max)?,
                amount_decimals: small_uint(ad, &format!("los decimales de importe de {what}"), max)?,
                strategy: RoundingStrategy::from_key(&strategy)
                    .ok_or_else(|| StoreFailure(format!("criterio de redondeo desconocido «{strategy}» en {what}")))?,
                group_quantities: flag(gq, &format!("la cantidad en agrupadores de {what}"))?,
            },
            budget: read_tree(conn, Tree::Version(id))?,
            name,
        });
    }
    VersionList::from_items(items).map_err(|e| StoreFailure(format!("versiones inconsistentes: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_roundtrip_and_reject_garbage() {
        assert_eq!(color_from_sql(color_to_sql(Some([0x8E, 0x2A, 0xAE])), "x").unwrap(), Some([0x8E, 0x2A, 0xAE]));
        assert_eq!(color_from_sql(None, "x").unwrap(), None);
        for bad in ["8E2AAE", "#8E2AA", "#GGGGGG", "#8E2AAE0"] {
            assert!(color_from_sql(Some(bad.into()), "x").is_err(), "{bad}");
        }
        assert!(flag(2, "x").is_err());
    }
}
