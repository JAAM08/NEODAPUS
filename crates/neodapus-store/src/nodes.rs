//! Lectura y escritura de árboles de presupuesto (el de trabajo y los de las
//! versiones) y de los valores de campos personalizados.

use std::collections::BTreeMap;

use neodapus_app::StoreFailure;
use neodapus_domain::{Budget, BudgetNode, FieldId, FieldValue, Money, NodeId, NodeKind, PriceOrigin, Quantity};
use rusqlite::{Connection, Statement, params};

use crate::sqlite::{dec_from_sql, fail, id_from_sql, id_to_sql};

/// Dónde está guardado el árbol.
#[derive(Clone, Copy, Debug)]
pub enum Tree {
    Working,
    Version(i64),
}

impl Tree {
    fn nodes_select(self) -> &'static str {
        match self {
            Tree::Working => {
                "SELECT id, parent_id, sibling_index, kind, code, description, unit, quantity, unit_price,
                    price_origin, notes, quantity_set FROM budget_node WHERE ?1 IS NULL"
            }
            Tree::Version(_) => {
                "SELECT id, parent_id, sibling_index, kind, code, description, unit, quantity, unit_price,
                    price_origin, notes, quantity_set FROM version_node WHERE version_id = ?1"
            }
        }
    }
    fn values_select(self) -> &'static str {
        match self {
            Tree::Working => "SELECT node_id, field_id, kind, value FROM node_value WHERE ?1 IS NULL",
            Tree::Version(_) => "SELECT node_id, field_id, kind, value FROM version_node_value WHERE version_id = ?1",
        }
    }
    fn param(self) -> Option<i64> {
        match self {
            Tree::Working => None,
            Tree::Version(v) => Some(v),
        }
    }
    fn label(self) -> String {
        match self {
            Tree::Working => "el presupuesto".into(),
            Tree::Version(v) => format!("la versión {v}"),
        }
    }
}

pub(crate) fn value_to_sql(v: &FieldValue) -> (&'static str, String) {
    match v {
        FieldValue::Text(t) => ("texto", t.clone()),
        FieldValue::Number(n) => ("numero", n.to_string()),
    }
}

fn value_from_sql(kind: &str, value: String, what: &str) -> Result<FieldValue, StoreFailure> {
    match kind {
        "texto" => Ok(FieldValue::Text(value)),
        "numero" => Ok(FieldValue::Number(dec_from_sql(&value, what)?)),
        other => Err(StoreFailure(format!("tipo de valor desconocido «{other}» en {what}"))),
    }
}

/// Lee un árbol con sus valores personalizados y lo valida.
pub fn read_tree(conn: &Connection, tree: Tree) -> Result<Budget, StoreFailure> {
    let ctx = format!("lectura de {}", tree.label());
    let mut values: BTreeMap<u64, BTreeMap<FieldId, FieldValue>> = BTreeMap::new();
    {
        let mut stmt = conn.prepare(tree.values_select()).map_err(fail(&ctx))?;
        let mapped = stmt
            .query_map([tree.param()], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
            })
            .map_err(fail(&ctx))?;
        for m in mapped {
            let (node, field, kind, value) = m.map_err(fail(&ctx))?;
            let node = id_from_sql(node, &format!("un valor personalizado de {}", tree.label()))?;
            let field = FieldId(id_from_sql(field, &format!("un valor personalizado de {}", tree.label()))?);
            let v = value_from_sql(&kind, value, &format!("el {field} del elemento #{node}"))?;
            values.entry(node).or_default().insert(field, v);
        }
    }
    let mut rows: Vec<(BudgetNode, usize)> = Vec::new();
    {
        let mut stmt = conn.prepare(tree.nodes_select()).map_err(fail(&ctx))?;
        let mapped = stmt
            .query_map([tree.param()], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    [r.get::<_, String>(4)?, r.get::<_, String>(5)?, r.get::<_, String>(6)?],
                    r.get::<_, String>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, String>(9)?,
                    r.get::<_, String>(10)?,
                    r.get::<_, i64>(11)?,
                ))
            })
            .map_err(fail(&ctx))?;
        for m in mapped {
            let (id, parent, idx, kind, [code, description, unit], qty, pu, origin, notes, qty_set) =
                m.map_err(fail(&ctx))?;
            let code_for_error = if code.is_empty() { format!("#{id}") } else { format!("«{code}»") };
            let kind = NodeKind::from_key(&kind)
                .ok_or_else(|| StoreFailure(format!("tipo de elemento desconocido «{kind}»")))?;
            let qty_set =
                crate::settings::flag(qty_set, &format!("la cantidad capturada del elemento {code_for_error}"))?;
            let mut node = match kind {
                NodeKind::Group => {
                    // Un agrupador guarda unidad y, si se capturó, su cantidad
                    // (se usan si la obra permite cantidad en agrupadores); su
                    // precio se calcula. Sin capturar, la cantidad guardada es 0.
                    let mut g = BudgetNode::group(code.clone(), description);
                    g.unit = unit;
                    let q = Quantity(dec_from_sql(&qty, "cantidad")?);
                    if qty_set {
                        g.group_quantity = Some(q);
                    } else if !q.is_zero() {
                        return Err(StoreFailure(format!(
                            "el agrupador {code_for_error} tiene cantidad sin marca de capturada"
                        )));
                    }
                    g
                }
                NodeKind::Concept if qty_set => {
                    return Err(StoreFailure(format!(
                        "el concepto {code_for_error} tiene marca de cantidad de agrupador"
                    )));
                }
                NodeKind::Concept => BudgetNode::concept(
                    code,
                    description,
                    unit,
                    Quantity(dec_from_sql(&qty, "cantidad")?),
                    Money(dec_from_sql(&pu, "precio unitario")?),
                ),
            };
            node.id = NodeId(id_from_sql(id, &format!("el elemento {code_for_error}"))?);
            node.parent = parent
                .map(|p| id_from_sql(p, &format!("el padre del elemento {code_for_error}")).map(NodeId))
                .transpose()?;
            node.price_origin = PriceOrigin::from_key(&origin).ok_or_else(|| {
                StoreFailure(format!(
                    "origen del precio unitario desconocido «{origin}» en el elemento {code_for_error}"
                ))
            })?;
            node.notes = notes;
            if let Some(v) = values.remove(&node.id.0) {
                node.extra = v;
            }
            let idx = usize::try_from(idx)
                .map_err(|_| StoreFailure(format!("posición inválida ({idx}) en el elemento {code_for_error}")))?;
            rows.push((node, idx));
        }
    }
    if let Some(orphan) = values.keys().next() {
        return Err(StoreFailure(format!(
            "hay valores personalizados del elemento #{orphan}, que no existe en {}",
            tree.label()
        )));
    }
    Budget::from_rows(rows).map_err(|e| StoreFailure(format!("{} es inconsistente: {e}", tree.label())))
}

/// Cantidad en la columna `quantity`: la del concepto, o la capturada del
/// agrupador (0 si no tiene; `quantity_set` dice si se capturó).
fn stored_quantity(n: &BudgetNode) -> String {
    match n.group_quantity {
        Some(q) => q.0.to_string(),
        None => n.quantity.0.to_string(),
    }
}

/// Sentencias preparadas para escribir un árbol.
pub struct TreeWriter<'c> {
    insert: Statement<'c>,
    update: Option<Statement<'c>>,
    delete: Option<Statement<'c>>,
    insert_value: Statement<'c>,
    delete_value: Option<Statement<'c>>,
    tree: Tree,
}

impl<'c> TreeWriter<'c> {
    pub fn new(conn: &'c Connection, tree: Tree) -> rusqlite::Result<Self> {
        Ok(match tree {
            Tree::Working => Self {
                insert: conn.prepare(
                    "INSERT INTO budget_node (id, parent_id, sibling_index, kind, code, description, unit, quantity,
                        unit_price, price_origin, notes, quantity_set)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                )?,
                update: Some(conn.prepare(
                    "UPDATE budget_node SET parent_id = ?2, sibling_index = ?3, kind = ?4, code = ?5, description = ?6,
                        unit = ?7, quantity = ?8, unit_price = ?9, price_origin = ?10, notes = ?11,
                        quantity_set = ?12 WHERE id = ?1",
                )?),
                delete: Some(conn.prepare("DELETE FROM budget_node WHERE id = ?1")?),
                insert_value: conn.prepare(
                    "INSERT OR REPLACE INTO node_value (node_id, field_id, kind, value) VALUES (?1, ?2, ?3, ?4)",
                )?,
                delete_value: Some(conn.prepare("DELETE FROM node_value WHERE node_id = ?1 AND field_id = ?2")?),
                tree,
            },
            Tree::Version(_) => Self {
                insert: conn.prepare(
                    "INSERT INTO version_node (version_id, id, parent_id, sibling_index, kind, code, description,
                        unit, quantity, unit_price, price_origin, notes, quantity_set)
                     VALUES (?13, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                )?,
                update: None,
                delete: None,
                insert_value: conn.prepare(
                    "INSERT INTO version_node_value (version_id, node_id, field_id, kind, value)
                     VALUES (?5, ?1, ?2, ?3, ?4)",
                )?,
                delete_value: None,
                tree,
            },
        })
    }

    fn row_params(n: &BudgetNode, index: usize) -> rusqlite::Result<(i64, Option<i64>, i64)> {
        Ok((
            id_to_sql(n.id.0)?,
            n.parent.map(|p| id_to_sql(p.0)).transpose()?,
            i64::try_from(index).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?,
        ))
    }

    pub fn insert(&mut self, n: &BudgetNode, index: usize) -> rusqlite::Result<usize> {
        let (id, parent, idx) = Self::row_params(n, index)?;
        let p = (
            id,
            parent,
            idx,
            n.kind.key(),
            &n.code,
            &n.description,
            &n.unit,
            stored_quantity(n),
            n.unit_price.0.to_string(),
            n.price_origin.key(),
            &n.notes,
            i64::from(n.group_quantity.is_some()),
        );
        match self.tree {
            Tree::Working => {
                self.insert.execute(params![p.0, p.1, p.2, p.3, p.4, p.5, p.6, p.7, p.8, p.9, p.10, p.11])?
            }
            Tree::Version(v) => {
                self.insert.execute(params![p.0, p.1, p.2, p.3, p.4, p.5, p.6, p.7, p.8, p.9, p.10, p.11, v])?
            }
        };
        let mut rows = 1;
        for (f, v) in &n.extra {
            rows += self.set_value(n.id, *f, v)?;
        }
        Ok(rows)
    }

    pub fn update(&mut self, n: &BudgetNode, index: usize) -> rusqlite::Result<usize> {
        let (id, parent, idx) = Self::row_params(n, index)?;
        let stmt = self.update.as_mut().expect("solo el presupuesto de trabajo se actualiza");
        stmt.execute(params![
            id,
            parent,
            idx,
            n.kind.key(),
            n.code,
            n.description,
            n.unit,
            stored_quantity(n),
            n.unit_price.0.to_string(),
            n.price_origin.key(),
            n.notes,
            i64::from(n.group_quantity.is_some())
        ])
    }

    pub fn delete(&mut self, id: NodeId) -> rusqlite::Result<usize> {
        self.delete.as_mut().expect("solo el presupuesto de trabajo se borra por elemento").execute([id_to_sql(id.0)?])
    }

    pub fn set_value(&mut self, node: NodeId, field: FieldId, v: &FieldValue) -> rusqlite::Result<usize> {
        let (kind, value) = value_to_sql(v);
        match self.tree {
            Tree::Working => self.insert_value.execute(params![id_to_sql(node.0)?, id_to_sql(field.0)?, kind, value]),
            Tree::Version(ver) => {
                self.insert_value.execute(params![id_to_sql(node.0)?, id_to_sql(field.0)?, kind, value, ver])
            }
        }
    }

    pub fn delete_value(&mut self, node: NodeId, field: FieldId) -> rusqlite::Result<usize> {
        self.delete_value
            .as_mut()
            .expect("solo el presupuesto de trabajo")
            .execute(params![id_to_sql(node.0)?, id_to_sql(field.0)?])
    }

    /// Escribe el árbol completo (en preorden, así cada padre existe antes que sus hijos).
    pub fn insert_all(&mut self, budget: &Budget) -> rusqlite::Result<usize> {
        let mut rows = 0;
        for id in budget.preorder() {
            let n = budget.get(id).expect("preorden consistente");
            rows += self.insert(n, budget.index_in_parent(id).unwrap_or(0))?;
        }
        Ok(rows)
    }
}
