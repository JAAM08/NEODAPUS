//! Utilidades de las pruebas de persistencia.

use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::Connection;
use rusqlite::types::ValueRef;

/// Conexión como la del programa: con la función y los dos pragmas.
pub(crate) fn conn(path: &Path) -> Connection {
    crate::connection::open_rw(path).unwrap()
}

/// Conexión como la de una herramienta externa: sin `neodapus_norm`.
pub(crate) fn external(path: &Path) -> Connection {
    Connection::open(path).unwrap()
}

/// Cambia datos como lo haría alguien que primero quita los triggers y luego
/// los vuelve a poner idénticos. Sin llaves foráneas, para simular daños.
pub(crate) fn tamper(path: &Path, sql: &str) {
    let c = conn(path);
    c.pragma_update(None, "foreign_keys", false).unwrap();
    let triggers: Vec<String> = c
        .prepare("SELECT sql FROM sqlite_master WHERE type = 'trigger'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    crate::catalog_schema::drop_triggers(&c).unwrap();
    c.execute_batch(sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
    for t in triggers {
        c.execute_batch(&t).unwrap();
    }
}

/// Contenido completo de una base de datos: tabla → renglones como texto.
pub(crate) type Dump = BTreeMap<String, Vec<String>>;

/// Todas las tablas con todos sus valores (los bytes, como su longitud y suma).
pub(crate) fn dump(c: &Connection) -> Dump {
    let tables: Vec<String> = c
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut out = Dump::new();
    for t in tables {
        let mut stmt = c.prepare(&format!("SELECT * FROM {t}")).unwrap();
        let names: Vec<String> = stmt.column_names().into_iter().map(String::from).collect();
        let mut rows = stmt.query([]).unwrap();
        let mut list = Vec::new();
        while let Some(r) = rows.next().unwrap() {
            let cells = names.iter().enumerate().map(|(i, n)| {
                let v = match r.get_ref(i).unwrap() {
                    ValueRef::Null => "NULL".to_string(),
                    ValueRef::Integer(v) => v.to_string(),
                    ValueRef::Real(v) => format!("real {v}"),
                    ValueRef::Text(v) => format!("«{}»", String::from_utf8_lossy(v)),
                    ValueRef::Blob(b) => {
                        format!("{} bytes, suma {}", b.len(), b.iter().map(|x| u64::from(*x)).sum::<u64>())
                    }
                };
                format!("{n}={v}")
            });
            list.push(cells.collect::<Vec<_>>().join(" "));
        }
        list.sort();
        out.insert(t, list);
    }
    out
}

pub(crate) fn dump_file(path: &Path) -> Dump {
    dump(&conn(path))
}

/// Escribe en `old` la obra de `new` con el esquema de una versión anterior:
/// aplica las migraciones publicadas hasta esa versión y copia las columnas que
/// ya existían.
pub(crate) fn write_as_schema(new: &Path, old: &Path, version: i32) {
    let c = external(old);
    for m in crate::migrations::MIGRATIONS.iter().filter(|m| m.version <= version) {
        c.execute_batch(m.sql).unwrap();
    }
    c.pragma_update(None, "user_version", version).unwrap();
    c.pragma_update(None, "application_id", crate::APPLICATION_ID).unwrap();
    c.execute("ATTACH DATABASE ?1 AS n", [new.to_str().unwrap()]).unwrap();
    let columns = |schema: &str, t: &str| -> Vec<String> {
        c.prepare(&format!("SELECT name FROM {schema}.pragma_table_info('{t}')"))
            .or_else(|_| c.prepare(&format!("SELECT name FROM pragma_table_info('{t}', '{schema}')")))
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let tables: Vec<String> = c
        .prepare("SELECT name FROM main.sqlite_master WHERE type = 'table'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    c.pragma_update(None, "foreign_keys", false).unwrap();
    for t in tables {
        let theirs = columns("n", &t);
        let common: Vec<String> = columns("main", &t).into_iter().filter(|x| theirs.contains(x)).collect();
        if t == "resource" {
            c.execute_batch(
                "INSERT INTO main.resource (id, kind, code, description, unit, family, cost, cost_date)
                 SELECT id, kind, code, description, unit,
                        IFNULL((SELECT name FROM n.family f WHERE f.id = r.family_id), ''),
                        IFNULL(cost_national, '0'), cost_date FROM n.resource r",
            )
            .unwrap();
        } else {
            let list = common.join(", ");
            c.execute_batch(&format!("INSERT INTO main.{t} ({list}) SELECT {list} FROM n.{t}")).unwrap();
        }
    }
    c.execute_batch("DELETE FROM main.app_meta WHERE key NOT IN ('created_with','format','save_token','next_node_id','next_field_id','next_version_id')").unwrap();
}
