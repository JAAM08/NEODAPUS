//! Garantías de SQLite sobre el catálogo, con SQL directo (`docs/DISEÑO_M1.2.md`
//! §8.4 y §10, M1.2.1): clave única, marcas heredadas, historia, reemplazos y
//! herramientas externas. Cada caso compara el archivo completo.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use neodapus_app::ProjectStore;
use neodapus_domain::{Catalog, FileKind, ResourceId, ResourceKind as K};
use rusqlite::Connection;

use crate::SqliteStore;
use crate::catalog_schema::{CATALOG_TABLES, tables_of, verify_data, verify_schema};
use crate::testkit::*;

fn saved(c: &Catalog) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("integridad.neodapus");
    SqliteStore.save(&path, &project(c.clone())).unwrap();
    (dir, path)
}

/// La sentencia falla con ese motivo y no cambia ni una fila.
fn refused(c: &Connection, sql: &str, why: &str) {
    let before = dump(c);
    match c.execute_batch(sql) {
        Ok(()) => panic!("se aceptó: {sql}"),
        Err(e) => assert!(e.to_string().contains(why), "{sql}\n  esperado: {why}\n  recibido: {e}"),
    }
    assert_eq!(dump(c), before, "{sql}");
}

/// Marcas del archivo: ids de los heredados.
fn marks(c: &Connection) -> BTreeSet<ResourceId> {
    c.prepare("SELECT id FROM resource WHERE legacy_dup = 1")
        .unwrap()
        .query_map([], |r| Ok(ResourceId(r.get::<_, i64>(0)? as u64)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// Después de cerrar y abrir, el archivo es válido y el catálogo es ese.
fn reopen(path: &Path) -> Catalog {
    let c = conn(path);
    verify_schema(&c, FileKind::Project).unwrap();
    verify_data(&c).unwrap();
    drop(c);
    SqliteStore.load(path).unwrap_or_else(|e| panic!("al reabrir: {e}")).catalog
}

fn insert(n: u64, kind: K, code: &str) -> String {
    format!(
        "INSERT INTO resource (id, uid, kind, code, code_norm, unit)
         VALUES ({}, '{}', '{}', '{code}', neodapus_norm('{code}'), 'pza')",
        700 + n,
        uid(700 + n),
        kind.key()
    )
}

const TAKEN: &str = "choca con uno existente";

#[test]
fn keys_are_unique_within_a_kind_by_domain_and_by_sql() {
    let mut c = Catalog::default();
    for (n, k) in [(1, K::Material), (2, K::Labor), (3, K::Equipment)] {
        add(&mut c, res(n, k, "001"));
    }
    add(&mut c, res(4, K::Material, "Ácido"));
    // Dominio: cada repetición se rechaza y no cambia nada.
    let before = c.clone();
    for (code, why) in [("001", "ya existe"), (" 001 ", "espacios"), ("acido", "ya existe"), ("ÁCIDO", "ya existe")] {
        let r = res(9, K::Material, code);
        let e = c.add_resource(r, at(0), Default::default()).unwrap_err().to_string();
        assert!(e.contains(why), "{code}: {e}");
    }
    assert_eq!(c, before);
    let (_dir, path) = saved(&c);
    {
        let db = conn(&path);
        // SQL: `001` en tres naturalezas ya está; en una cuarta también entra.
        db.execute_batch(&insert(1, K::Tool, "001")).unwrap();
        refused(&db, &insert(2, K::Material, "001"), TAKEN);
        refused(&db, &insert(2, K::Material, " 001 "), TAKEN);
        refused(&db, &insert(2, K::Material, "acido"), TAKEN);
        // El contador también se revisa al abrir: ningún id se reutiliza.
        db.execute_batch("UPDATE app_meta SET value = '702' WHERE key = 'next_resource_id'").unwrap();
    }
    let back = reopen(&path);
    assert_eq!(back.resources.len(), 5);
    assert_eq!(back.resources.find_code(K::Tool, "001"), Some(ResourceId(701)));
    let db = conn(&path);
    // El índice parcial, por sí solo, tampoco los deja: última barrera.
    db.execute_batch("DROP TRIGGER resource_no_collision_insert").unwrap();
    refused(&db, &insert(2, K::Material, "acido"), "UNIQUE constraint failed");
}

#[test]
fn inserts_with_a_false_norm_or_a_mark_are_refused() {
    let (_dir, path) = saved(&rich_catalog(FileKind::Project));
    let db = conn(&path);
    let with = |norm: &str, legacy: &str, code: &str| {
        format!(
            "INSERT INTO resource (id, uid, kind, code, code_norm, legacy_dup) VALUES (700, '{}', 'material',
             '{code}', {norm}, {legacy})",
            uid(700)
        )
    };
    refused(&db, &with("neodapus_norm('001')", "1", "001"), "neodapus:");
    refused(&db, &with("neodapus_norm('N-1')", "1", "N-1"), "no entra como repetición heredada");
    refused(&db, &with("neodapus_norm('001')", "0", "001"), TAKEN);
    refused(&db, &with("'otra'", "0", "001"), "code_norm no corresponde");
    refused(&db, &with("''", "0", "NUEVO"), "code_norm no corresponde");
    refused(&db, "UPDATE resource SET code_norm = 'x' WHERE code = 'L-MAT'", "code_norm no corresponde");
    refused(&db, "UPDATE resource SET code = 'X' WHERE code = 'L-MAT'", "code_norm no corresponde");
    refused(&db, "UPDATE resource SET legacy_dup = 1 WHERE code = 'L-MAT'", "heredada no se pone");
    refused(&db, &format!("UPDATE resource SET uid = '{}' WHERE code = 'L-MAT'", uid(999)), "uid no cambia");
    refused(&db, "UPDATE resource SET kind = 'mano_obra' WHERE code = '001' AND kind = 'material'", TAKEN);
    // Marcas con NULL (columna, CHECK y trigger).
    refused(&db, &with("neodapus_norm('N-1')", "NULL", "N-1"), "neodapus:");
    let (anchor, legacy) = ("code = 'Dúo-0' AND legacy_dup = 0", "code = 'dúo-0' AND legacy_dup = 1");
    let before = marks(&db);
    refused(&db, &format!("UPDATE resource SET legacy_dup = NULL WHERE {anchor}"), "heredada no se pone");
    refused(&db, &format!("UPDATE resource SET legacy_dup = NULL WHERE {legacy}"), "heredada no se pone");
    for v in ["2", "'x'", "-1", "0.5"] {
        refused(&db, &format!("UPDATE resource SET legacy_dup = {v} WHERE {legacy}"), "neodapus:");
    }
    // Conservar la marca con otra clave, o quitarla dejando la clave repetida.
    refused(
        &db,
        &format!("UPDATE resource SET code = 'LIBRE', code_norm = 'libre' WHERE {legacy}"),
        "deja de ser heredado",
    );
    refused(&db, &format!("UPDATE resource SET legacy_dup = 0 WHERE {legacy}"), TAKEN);
    assert_eq!(marks(&db), before);
    // Aun sin los triggers, la definición de la columna rechaza el NULL.
    crate::catalog_schema::drop_triggers(&db).unwrap();
    refused(&db, &format!("UPDATE resource SET legacy_dup = NULL WHERE {anchor}"), "NOT NULL constraint failed");
    refused(&db, &with("'n-1'", "NULL", "N-1"), "NOT NULL constraint failed");
    refused(&db, &with("'n-1'", "2", "N-1"), "CHECK constraint failed");
}

/// Qué le pasa al ancla de un grupo.
#[derive(Clone, Copy, Debug)]
enum Move {
    Delete,
    Rename,
    Convert,
}

#[test]
fn removing_the_anchor_promotes_the_lowest_id_in_sql_and_in_the_domain() {
    // Grupos de un ancla con uno, dos y tres heredados.
    for size in [2, 3, 4] {
        for how in [Move::Delete, Move::Rename, Move::Convert] {
            let start = with_legacy(&Catalog::default(), K::Material, &[size]);
            let ids: Vec<ResourceId> = start.resources.all().iter().map(|r| r.id).collect();
            // Dominio, guardando en sitio.
            let mut c = start.clone();
            let mut r = c.resources.get(ids[0]).unwrap().clone();
            match how {
                Move::Delete => {
                    c.remove_resource(ids[0]).unwrap();
                }
                Move::Rename => {
                    r.code = "LIBRE".into();
                    c.replace_resource(r).unwrap();
                }
                Move::Convert => {
                    r.kind = K::Labor;
                    r.code = "Dúo-0".into();
                    c.replace_resource(r).unwrap();
                }
            }
            let expected: BTreeSet<ResourceId> = ids[2..].iter().copied().collect();
            assert_eq!(c.resources.legacy_duplicates(), &expected, "{how:?} con {size}: dominio");
            let (_dir, path) = saved(&start);
            let token = SqliteStore.save_token(&path).unwrap();
            let base = neodapus_app::SavedBase { doc: project(start.clone()), token };
            SqliteStore.save_changes(&path, Some(&base), &project(c.clone())).unwrap();
            assert_eq!(marks(&conn(&path)), expected, "{how:?} con {size}: guardado");
            assert_eq!(reopen(&path), c);

            // SQL directo.
            let (_dir, path) = saved(&start);
            let id = ids[0].0;
            conn(&path)
                .execute_batch(&match how {
                    Move::Delete => format!("DELETE FROM resource WHERE id = {id}"),
                    Move::Rename => {
                        format!("UPDATE resource SET code = 'LIBRE', code_norm = 'libre' WHERE id = {id}")
                    }
                    Move::Convert => format!("UPDATE resource SET kind = 'mano_obra' WHERE id = {id}"),
                })
                .unwrap();
            assert_eq!(marks(&conn(&path)), expected, "{how:?} con {size}: SQL");
            assert_eq!(reopen(&path).resources, c.resources);
        }
    }
}

#[test]
fn renaming_a_legacy_duplicate_to_a_free_key_drops_its_mark() {
    let start = with_legacy(&Catalog::default(), K::Material, &[3]);
    let (_dir, path) = saved(&start);
    let last = start.resources.all()[2].id;
    let db = conn(&path);
    db.execute_batch(&format!(
        "UPDATE resource SET code = 'LIBRE', code_norm = 'libre', legacy_dup = 0 WHERE id = {}",
        last.0
    ))
    .unwrap();
    assert_eq!(marks(&db).len(), 1, "el resto del grupo queda igual");
    drop(db);
    let back = reopen(&path);
    assert_eq!(back.resources.find_code(K::Material, "libre"), Some(last));
    // Y ya no puede volver a la clave repetida.
    refused(
        &conn(&path),
        &format!("UPDATE resource SET code = 'Dúo-0', code_norm = 'duo-0' WHERE id = {}", last.0),
        TAKEN,
    );
}

#[test]
fn history_and_merges_are_not_changed_nor_deleted_by_sql() {
    let c = rich_catalog(FileKind::Project);
    let (_dir, path) = saved(&c);
    let db = conn(&path);
    let id = |code: &str| id_of(&c, K::Material, code).0;
    let file = id_of(&c, K::Equipment, "R-ADJUNTO").0;
    for col in ["cost_national", "base_cost", "final_cost", "recorded_at", "price_date", "factor_national"] {
        refused(
            &db,
            &format!("UPDATE price_record SET {col} = '1' WHERE id = 1"),
            "historial de precios no se modifica",
        );
    }
    for (sql, why) in [
        ("DELETE FROM price_record WHERE id = 1".to_string(), "historial de precios no se borra"),
        ("DELETE FROM price_record".into(), "historial de precios no se borra"),
        ("DELETE FROM merge_record".into(), "homologación no se borran"),
        ("DELETE FROM merge_source".into(), "homologación no se borran"),
        ("UPDATE merge_source SET prev_status = 'activo'".into(), "homologación no se modifican"),
        ("UPDATE merge_record SET target_id = 1 WHERE id = 1".into(), "solo se registra su reversión"),
        ("UPDATE merge_record SET reverted_at = NULL WHERE id = 2".into(), "solo se registra su reversión"),
        ("DELETE FROM quote_line WHERE id = 1".into(), "FOREIGN KEY constraint failed"),
        ("DELETE FROM quote WHERE id = 1".into(), "FOREIGN KEY constraint failed"),
        ("DELETE FROM supplier WHERE id = 2".into(), "FOREIGN KEY constraint failed"),
        ("DELETE FROM attachment_blob".into(), "solo se borran con él"),
        ("UPDATE attachment_blob SET data = x'00'".into(), "no se reemplazan"),
        ("UPDATE attachment SET supplier_id = 1 WHERE supplier_id = 2".into(), "no cambia de dueño"),
        // Recursos con historial, cotización, adjunto y homologaciones.
        (format!("DELETE FROM resource WHERE id = {}", id("R-Ácero 3/8\" (ñ)")), "historial de precios; se desactiva"),
        (format!("DELETE FROM resource WHERE id = {}", id("R-COTIZADO")), "se desactiva"),
        (format!("DELETE FROM resource WHERE id = {}", id("R-DESTINO")), "homologación; se desactiva"),
        (format!("DELETE FROM resource WHERE id = {}", id("R-HOMOLOGADO")), "recurso homologado; no se elimina"),
        (format!("DELETE FROM resource WHERE id = {}", id("R-REVERTIDO")), "homologación; se desactiva"),
        (format!("DELETE FROM resource WHERE id = {file}"), "se desactiva"),
    ] {
        refused(&db, &sql, why);
    }
    // Un recurso cuyo único impedimento es la cotización o el adjunto.
    let libre = id("L-MAT");
    db.execute_batch(&format!(
        "INSERT INTO quote_line (id, quote_id, resource_id, sort_index, quoted_unit, original_price, tax_mode)
         VALUES (50, 1, {libre}, 9, 'pza', '1', 'sin_iva')"
    ))
    .unwrap();
    refused(&db, &format!("DELETE FROM resource WHERE id = {libre}"), "renglones de cotización; se desactiva");
    db.execute_batch(&format!(
        "DELETE FROM quote_line WHERE id = 50;
         INSERT INTO attachment (id, resource_id, file_name, media_type, size_bytes, hash_algorithm, hash, added)
         VALUES (50, {libre}, 'a.pdf', 'application/pdf', 1, 'sha256', 'x', '2026-12-22T10:00:00Z');
         INSERT INTO attachment_blob VALUES (50, x'01')"
    ))
    .unwrap();
    refused(&db, &format!("DELETE FROM resource WHERE id = {libre}"), "documentos adjuntos; se desactiva");
    db.execute_batch("DELETE FROM attachment WHERE id = 50").unwrap();
    // La nota sí cambia, y marcar la reversión de una homologación vigente también.
    db.execute_batch("UPDATE price_record SET note = 'Nota corregida' WHERE id = 1").unwrap();
    drop(db);
    let mut expected = c.clone();
    let first = c.prices.all().find(|r| r.id == 1).unwrap().resource;
    expected.prices.set_note(first, 1, "Nota corregida").unwrap();
    assert_eq!(reopen(&path), expected);
}

#[test]
fn the_cascade_runs_when_the_parent_row_is_already_gone() {
    // §8.7: los triggers `price_record_no_delete` y `attachment_blob_no_delete`
    // dejan pasar la cascada porque la fila padre ya no existe. Un trigger
    // temporal anota lo que se ve en ese momento.
    let c = rich_catalog(FileKind::Project);
    let (_dir, path) = saved(&c);
    let db = conn(&path);
    db.execute_batch(
        "CREATE TEMP TABLE visto (tabla TEXT, padre INTEGER);
         CREATE TEMP TRIGGER t1 BEFORE DELETE ON main.price_record BEGIN
            INSERT INTO visto VALUES ('price_record', (SELECT count(*) FROM resource WHERE id = OLD.resource_id));
         END;
         CREATE TEMP TRIGGER t2 BEFORE DELETE ON main.attachment_blob BEGIN
            INSERT INTO visto VALUES ('attachment_blob', (SELECT count(*) FROM attachment WHERE id = OLD.attachment_id));
         END;",
    )
    .unwrap();
    let free: Vec<_> = c.resources.all().iter().filter(|r| r.code.starts_with("L-")).collect();
    assert_eq!(free.len(), 8, "uno por naturaleza");
    for r in &free {
        assert_eq!(db.execute("DELETE FROM resource WHERE id = ?1", [r.id.0 as i64]).unwrap(), 1, "{}", r.code);
        // Sus datos dependientes desaparecieron con él.
        for t in [
            "price_record",
            "resource_value",
            "resource_origin",
            "resource_material",
            "resource_labor",
            "resource_equipment",
            "resource_work",
        ] {
            let sql = format!("SELECT count(*) FROM {t} WHERE resource_id = ?1");
            let left: i64 = db.query_row(&sql, [r.id.0 as i64], |x| x.get(0)).unwrap();
            assert_eq!(left, 0, "{} en {t}", r.code);
        }
    }
    db.execute("DELETE FROM attachment WHERE quote_id IS NOT NULL", []).unwrap();
    let seen: Vec<(String, i64)> = db
        .prepare("SELECT tabla, padre FROM visto")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let records = free.iter().filter(|r| r.price.is_some()).count();
    assert_eq!(seen.iter().filter(|(t, _)| t == "price_record").count(), records);
    assert_eq!(seen.iter().filter(|(t, _)| t == "attachment_blob").count(), 1);
    assert!(seen.iter().all(|(_, parent)| *parent == 0), "la cascada corre después de borrar la fila padre: {seen:?}");
    drop(db);
    let back = reopen(&path);
    assert_eq!(back.resources.len(), c.resources.len() - 8);
    assert_eq!(back.attachments.len(), c.attachments.len() - 1);
}

/// Tabla, condición de la fila que se copia y columnas que cambian.
type Copy = (&'static str, String, Vec<(&'static str, String)>);

/// `INSERT` con reemplazo que copia una fila cambiando algunas columnas.
fn copy_row(c: &Connection, verb: &str, table: &str, row: &str, set: &[(&str, String)]) -> String {
    let cols: Vec<String> = c
        .prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let values: Vec<String> =
        cols.iter().map(|c| set.iter().find(|(n, _)| n == c).map_or_else(|| c.clone(), |(_, v)| v.clone())).collect();
    format!("{verb} INTO {table} ({}) SELECT {} FROM {table} WHERE {row}", cols.join(", "), values.join(", "))
}

#[test]
fn replace_never_substitutes_a_protected_row() {
    let c = rich_catalog(FileKind::Project);
    let (_dir, path) = saved(&c);
    let id = |kind, code: &str| id_of(&c, kind, code).0;
    // Víctimas: con historia, sin nada, y el ancla de un grupo heredado.
    let victims = [id(K::Material, "R-COTIZADO"), id(K::Material, "L-MAT"), id(K::Material, "Dúo-0")];
    let other = id(K::Material, "001");
    let s = |v: &str| v.to_string();
    let mut inserts: Vec<Copy> = Vec::new();
    let mut updates: Vec<(&str, String)> = Vec::new();
    for v in victims {
        let new_key = [("code", s("'Z-1'")), ("code_norm", s("'z-1'")), ("legacy_dup", s("0"))];
        let new_uid = ("uid", format!("'{}'", uid(800)));
        // Por id, por uid y por (naturaleza, clave), una a la vez.
        inserts.push(("resource", format!("id = {v}"), [new_key.to_vec(), vec![new_uid.clone()]].concat()));
        inserts.push(("resource", format!("id = {v}"), [new_key.to_vec(), vec![("id", s("800"))]].concat()));
        inserts.push(("resource", format!("id = {v}"), vec![("id", s("800")), new_uid]));
        updates.push(("resource", format!("id = {v} WHERE id = {other}")));
        updates.push(("resource", format!("uid = (SELECT uid FROM resource WHERE id = {v}) WHERE id = {other}")));
        updates.push((
            "resource",
            format!(
                "(code, code_norm) = (SELECT code, code_norm FROM resource WHERE id = {v}), legacy_dup = 0 WHERE id = {other}"
            ),
        ));
        updates.push(("resource", format!("legacy_dup = NULL WHERE id = {v}")));
    }
    inserts.push(("supplier", s("id = 1"), vec![("name", s("'Nuevo'")), ("name_norm", s("'nuevo'"))]));
    inserts.push(("supplier", s("id = 1"), vec![("id", s("800"))]));
    updates.push(("supplier", s("id = 1 WHERE id = 2")));
    updates.push(("supplier", s("name_norm = (SELECT name_norm FROM supplier WHERE id = 1) WHERE id = 2")));
    // Familia: raíz y subfamilia, por id y por nombre entre hermanos.
    for f in [1, 3] {
        inserts.push(("family", format!("id = {f}"), vec![("name", s("'Nueva'")), ("name_norm", s("'nueva'"))]));
        inserts.push(("family", format!("id = {f}"), vec![("id", s("800"))]));
    }
    updates.push(("family", s("id = 1 WHERE id = 2")));
    updates.push(("family", s("name_norm = 'acero' WHERE id = 2")));
    updates.push(("family", s("parent_id = 1 WHERE id = 4")));
    for (t, a, b) in [
        ("quote", 1, 2),
        ("quote_line", 1, 2),
        ("resource_field", 1, 2),
        ("attachment", 1, 2),
        ("price_record", 1, 2),
        ("merge_record", 1, 2),
    ] {
        inserts.push((t, format!("id = {a}"), vec![]));
        updates.push((t, format!("id = {a} WHERE id = {b}")));
    }
    inserts.push(("merge_source", s("merge_id = 1"), vec![]));
    updates.push((
        "merge_source",
        s("merge_id = 1, source_id = (SELECT source_id FROM merge_source WHERE merge_id = 1) WHERE merge_id = 2"),
    ));
    inserts.push(("attachment_blob", s("attachment_id = 1"), vec![]));
    updates.push(("attachment_blob", s("attachment_id = 1 WHERE attachment_id = 2")));

    // Ninguna tabla protegida se queda sin probar, con las dos sentencias.
    let protected: BTreeSet<&str> = CATALOG_TABLES.iter().filter(|t| t.is_protected()).map(|t| t.name).collect();
    assert_eq!(protected.len(), 11);
    assert_eq!(inserts.iter().map(|x| x.0).collect::<BTreeSet<_>>(), protected);
    assert_eq!(updates.iter().map(|x| x.0).collect::<BTreeSet<_>>(), protected);

    for recursive in [true, false] {
        let db = conn(&path);
        db.pragma_update(None, "recursive_triggers", recursive).unwrap();
        for (table, row, set) in &inserts {
            for verb in ["INSERT OR REPLACE", "REPLACE"] {
                refused(&db, &copy_row(&db, verb, table, row, set), "neodapus:");
            }
        }
        for (table, set) in &updates {
            refused(&db, &format!("UPDATE OR REPLACE {table} SET {set}"), "neodapus:");
        }
    }
    assert_eq!(reopen(&path), c, "la fila existente, su historial y sus referencias quedan iguales");
}

#[test]
fn a_tool_without_the_function_only_reads() {
    let c = rich_catalog(FileKind::Project);
    let (_dir, path) = saved(&c);
    let id = |code: &str| id_of(&c, K::Material, code).0;
    let legacy = c.resources.legacy_duplicates().first().unwrap().0;
    {
        let db = external(&path);
        // Lee todas las tablas, y con contenido.
        let all = dump(&db);
        for t in tables_of(FileKind::Project) {
            assert!(!all[t.name].is_empty(), "{} debe tener filas en esta prueba", t.name);
        }
        const NO_FUNCTION: &str = "no such function: neodapus_norm";
        for r in [id("L-MAT"), legacy, id("001")] {
            refused(&db, &format!("DELETE FROM resource WHERE id = {r}"), NO_FUNCTION);
        }
        for t in tables_of(FileKind::Project) {
            let name = t.name;
            let column: String = db
                .query_row(
                    &format!("SELECT name FROM pragma_table_info('{name}') ORDER BY cid DESC LIMIT 1"),
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            refused(&db, &format!("DELETE FROM {name}"), NO_FUNCTION);
            refused(&db, &format!("INSERT INTO {name} SELECT * FROM {name}"), NO_FUNCTION);
            refused(&db, &format!("UPDATE {name} SET {column} = {column}"), NO_FUNCTION);
        }
    }
    // Desde NEODAPUS, la eliminación autorizada funciona.
    let mut doc = c.clone();
    doc.remove_resource(ResourceId(id("L-MAT"))).unwrap();
    let base = neodapus_app::SavedBase { doc: project(c), token: SqliteStore.save_token(&path).unwrap() };
    assert!(SqliteStore.save_changes(&path, Some(&base), &project(doc.clone())).unwrap().incremental);
    assert_eq!(reopen(&path), doc);
}

#[test]
fn the_norm_function_only_takes_text() {
    let (_dir, path) = saved(&Catalog::default());
    let db = conn(&path);
    let v: String = db.query_row("SELECT neodapus_norm('  Ácido   Ñ ')", [], |r| r.get(0)).unwrap();
    assert_eq!(v, neodapus_domain::norm_v1("  Ácido   Ñ "));
    for bad in ["NULL", "1", "x'00'"] {
        assert!(db.query_row(&format!("SELECT neodapus_norm({bad})"), [], |r| r.get::<_, String>(0)).is_err());
    }
}
