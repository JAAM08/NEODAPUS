//! Guardado incremental: escribe solo lo que cambió entre el documento que se
//! leyó (o guardó) por última vez y el actual.
//!
//! Orden dentro de la transacción, para respetar las llaves foráneas:
//! 1. elementos nuevos en preorden (el padre antes que el hijo);
//! 2. elementos modificados;
//! 3. valores personalizados;
//! 4. elementos eliminados en preorden inverso (el hijo antes que el padre).

use std::collections::{BTreeMap, BTreeSet};

use neodapus_app::ProjectDocument;
use neodapus_domain::{Budget, BudgetNode, NodeId, VersionId};
use rusqlite::{Transaction, params};

use crate::nodes::{Tree, TreeWriter};
use crate::settings::{delete_version, write_info_extra, write_sheet, write_version};
use crate::sqlite::{SqliteStore, id_to_sql};

/// Renglón de un elemento sin sus valores personalizados ni sus hijos.
fn same_row(a: &BudgetNode, ai: usize, b: &BudgetNode, bi: usize) -> bool {
    ai == bi
        && a.parent == b.parent
        && a.kind == b.kind
        && a.code == b.code
        && a.description == b.description
        && a.unit == b.unit
        && a.quantity == b.quantity
        && a.group_quantity == b.group_quantity
        && a.unit_price == b.unit_price
        && a.price_origin == b.price_origin
        && a.notes == b.notes
}

fn index_of(b: &Budget) -> BTreeMap<NodeId, usize> {
    b.preorder().into_iter().map(|id| (id, b.index_in_parent(id).unwrap_or(0))).collect()
}

/// Escribe las diferencias del presupuesto de trabajo. Devuelve los renglones tocados.
pub fn write_budget_changes(tx: &Transaction<'_>, base: &Budget, doc: &Budget) -> rusqlite::Result<usize> {
    let (old_idx, new_idx) = (index_of(base), index_of(doc));
    let mut w = TreeWriter::new(tx, Tree::Working)?;
    let mut rows = 0;
    // 1. Nuevos, en preorden.
    for id in doc.preorder() {
        if !old_idx.contains_key(&id) {
            rows += w.insert(doc.get(id).expect("existe"), new_idx[&id])?;
        }
    }
    // 2 y 3. Modificados y valores personalizados de los que ya existían.
    for (id, ni) in &new_idx {
        let Some(oi) = old_idx.get(id) else { continue };
        let (a, b) = (base.get(*id).expect("existe"), doc.get(*id).expect("existe"));
        if !same_row(a, *oi, b, *ni) {
            rows += w.update(b, *ni)?;
        }
        if a.extra != b.extra {
            for (f, v) in &b.extra {
                if a.extra.get(f) != Some(v) {
                    rows += w.set_value(*id, *f, v)?;
                }
            }
            for f in a.extra.keys() {
                if !b.extra.contains_key(f) {
                    rows += w.delete_value(*id, *f)?;
                }
            }
        }
    }
    // 4. Eliminados, hijos antes que padres.
    for id in base.preorder().into_iter().rev() {
        if !new_idx.contains_key(&id) {
            let n = base.get(id).expect("existe");
            for f in n.extra.keys() {
                rows += w.delete_value(id, *f)?;
            }
            rows += w.delete(id)?;
        }
    }
    Ok(rows)
}

/// Escribe todas las diferencias entre `base` y `doc`.
pub fn write_changes(tx: &Transaction<'_>, base: &ProjectDocument, doc: &ProjectDocument) -> rusqlite::Result<usize> {
    let mut rows = 0;
    if base.info != doc.info {
        // Tablas pequeñas: se reescriben completas.
        for t in ["division", "logo", "responsible", "level_label", "party", "project"] {
            rows += tx.execute(&format!("DELETE FROM {t}"), [])?;
        }
        rows += SqliteStore::write_info(tx, &doc.info)?;
        rows += write_info_extra(tx, &doc.info)?;
    }
    if base.sheet != doc.sheet {
        for t in ["custom_field", "sheet_column", "level_style"] {
            rows += tx.execute(&format!("DELETE FROM {t}"), [])?;
        }
        rows += write_sheet(tx, &doc.sheet)?;
    }
    rows += write_budget_changes(tx, &base.budget, &doc.budget)?;
    if base.budget.next_id() != doc.budget.next_id()
        || base.sheet.next_field_id != doc.sheet.next_field_id
        || base.versions.next_id() != doc.versions.next_id()
    {
        SqliteStore::write_counters(tx, doc)?;
    }
    if base.resources != doc.resources {
        let old: BTreeMap<_, _> = base.resources.all().iter().map(|r| (r.id, r)).collect();
        let new: BTreeMap<_, _> = doc.resources.all().iter().map(|r| (r.id, r)).collect();
        for (id, r) in &new {
            if old.get(id) != Some(r) {
                rows += tx.execute("DELETE FROM resource WHERE id = ?1", [id_to_sql(id.0)?])?;
                rows += SqliteStore::insert_resource(tx, r)?;
            }
        }
        for id in old.keys() {
            if !new.contains_key(id) {
                rows += tx.execute("DELETE FROM resource WHERE id = ?1", [id_to_sql(id.0)?])?;
            }
        }
    }
    if base.versions != doc.versions {
        let old: BTreeMap<VersionId, _> = base.versions.all().iter().map(|v| (v.id, v)).collect();
        let new_ids: BTreeSet<VersionId> = doc.versions.all().iter().map(|v| v.id).collect();
        for id in old.keys() {
            if !new_ids.contains(id) {
                rows += delete_version(tx, *id)?;
            }
        }
        for (i, v) in doc.versions.all().iter().enumerate() {
            match old.get(&v.id) {
                None => rows += write_version(tx, v, i)?,
                Some(o) if o.budget != v.budget || o.rounding != v.rounding || o.created != v.created => {
                    rows += delete_version(tx, v.id)?;
                    rows += write_version(tx, v, i)?;
                }
                Some(o) => {
                    let old_pos = base.versions.all().iter().position(|x| x.id == v.id);
                    if o.name != v.name
                        || o.notes != v.notes
                        || o.frozen != v.frozen
                        || o.kind != v.kind
                        || old_pos != Some(i)
                    {
                        rows += tx.execute(
                            "UPDATE budget_version SET sort_index = ?2, kind = ?3, name = ?4, notes = ?5, frozen = ?6
                             WHERE id = ?1",
                            params![id_to_sql(v.id.0)?, i as i64, v.kind.key(), v.name, v.notes, v.frozen],
                        )?;
                    }
                }
            }
        }
    }
    Ok(rows)
}
