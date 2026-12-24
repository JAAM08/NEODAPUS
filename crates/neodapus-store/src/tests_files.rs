//! Tipos de archivo, verificaciones al abrir, ida y vuelta de cada tabla y
//! reglas sobre el código del almacén (`docs/DISEÑO_M1.2.md` §8.4.7 y §10,
//! M1.2.1).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use neodapus_app::{LibraryDocument, ProjectStore, Session};
use neodapus_domain::*;

use crate::catalog_schema::{CATALOG_TABLES, tables_of};
use crate::connection::check_pragmas;
use crate::testkit::*;
use crate::{OpenedLibrary, SqliteLibraryStore, SqliteStore};
use ResourceKind as K;

fn library() -> LibraryDocument {
    LibraryDocument {
        info: LibraryInfo { name: "Precios «2026»".into(), description: "Línea 1\nLínea 2 😀".into() },
        catalog: rich_catalog(FileKind::Library),
    }
}

fn save_library(path: &Path, base: Option<&OpenedLibrary>, doc: &LibraryDocument) -> bool {
    SqliteLibraryStore.save(path, base, doc).unwrap().incremental
}

#[test]
fn every_table_of_a_project_survives_with_its_limit_values() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("límites.neodapus");
    let doc = project(rich_catalog(FileKind::Project));
    SqliteStore.save(&path, &doc).unwrap();
    let tables = dump_file(&path);
    for t in tables_of(FileKind::Project) {
        assert!(!tables[t.name].is_empty(), "{} tiene filas", t.name);
    }
    let neodapus_app::Opening::Ready(opened) = SqliteStore.open(&path, None).unwrap() else {
        panic!("ya dice su moneda")
    };
    assert_eq!(opened.doc, doc);
    assert!(opened.notices.is_empty());
    // Cada valor límite llegó como se escribió, no solo igual al leerlo.
    let all = format!("{tables:?}");
    for text in ["999999999999.999999999999", "0.000000000001", "1900-01-01", "2026-12-22T10:00:07Z", "70000 bytes"] {
        assert!(all.contains(text), "{text}");
    }
    let r = opened.doc.catalog;
    assert_eq!((r.resources.next_id(), r.quotes.next_id()), (doc.catalog.resources.next_id(), MAX_ID + 1));
    // Y con el identificador más alto que admite el programa.
    let mut doc = project(r);
    let mut rows = doc.catalog.suppliers.all().to_vec();
    rows.push(Supplier { id: MAX_ID, ..Supplier::new("Último") });
    doc.catalog.suppliers = Table::from_stored(rows).unwrap();
    SqliteStore.save(&path, &doc).unwrap();
    assert_eq!(SqliteStore.load(&path).unwrap(), doc);
}

#[test]
fn a_library_is_created_read_and_saved_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("precios.neodapuslib");
    let doc = library();
    assert!(!save_library(&path, None, &doc));
    let opened = SqliteLibraryStore.open(&path).unwrap();
    assert_eq!(opened.doc, doc);
    assert!(is_uuid_v4(&opened.file_uid) && opened.notices.is_empty());
    let tables = dump_file(&path);
    for t in tables_of(FileKind::Library) {
        assert!(!tables[t.name].is_empty(), "{} tiene filas", t.name);
    }
    for t in ["project", "budget_node", "budget_version", "party", "responsible", "logo", "division", "resource_origin"]
    {
        assert!(!tables.contains_key(t), "una biblioteca no tiene {t}");
    }
    // En sitio: el mismo código que la obra.
    let mut changed = doc.clone();
    changed.info.name = "Otro nombre".into();
    let c = &mut changed.catalog;
    let (a, b) = (id_of(c, K::Material, "R-COTIZADO"), id_of(c, K::Material, "L-MAT"));
    for (id, code) in [(a, "PASO"), (b, "R-COTIZADO"), (a, "L-MAT")] {
        let r = c.resources.get(id).unwrap().clone();
        c.replace_resource(Resource { code: code.into(), ..r }).unwrap();
    }
    reprice(c, b, price("8.80"), PriceChange::Captured, None);
    assert!(save_library(&path, Some(&opened), &changed));
    let back = SqliteLibraryStore.open(&path).unwrap();
    assert_eq!(back.doc, changed);
    assert_eq!(back.file_uid, opened.file_uid, "sigue siendo el mismo archivo");
    assert!(!format!("{:?}", dump_file(&path)).contains("swap:"));
    // Otra copia es otro archivo.
    let copy = dir.path().join("copia.neodapuslib");
    save_library(&copy, None, &changed);
    assert_ne!(SqliteLibraryStore.open(&copy).unwrap().file_uid, opened.file_uid);
    // Lo que una biblioteca no admite.
    for (catalog, why) in [
        (with_legacy(&doc.catalog, K::Material, &[2]), "claves repetidas"),
        (
            {
                let mut c = doc.catalog.clone();
                let r = c.resources.get(b).unwrap().clone();
                let origin = ResourceOrigin {
                    library_file_uid: uid(1),
                    origin_uid: uid(2),
                    library_name: String::new(),
                    copied_at: at(0),
                    copied_national: None,
                    copied_foreign: None,
                    copied_price_date: None,
                };
                c.replace_resource(Resource { origin: Some(origin), ..r }).unwrap();
                c
            },
            "liga de origen",
        ),
    ] {
        let bad = LibraryDocument { catalog, ..doc.clone() };
        let e = SqliteLibraryStore.save(&copy, None, &bad).unwrap_err();
        assert!(e.0.contains(why), "{e}");
    }
}

#[test]
fn a_library_is_not_a_project_and_the_other_way_around() {
    let dir = tempfile::tempdir().unwrap();
    // Con la extensión cambiada: manda el contenido.
    let (lib, obra) = (dir.path().join("a.neodapus"), dir.path().join("b.neodapuslib"));
    save_library(&lib, None, &library());
    let doc = project(rich_catalog(FileKind::Project));
    SqliteStore.save(&obra, &doc).unwrap();
    let (lib_bytes, obra_bytes) = (std::fs::read(&lib).unwrap(), std::fs::read(&obra).unwrap());

    let is_library = "es una biblioteca de recursos";
    for e in [
        SqliteStore.load(&lib).unwrap_err(),
        SqliteStore.save(&lib, &doc).unwrap_err(),
        SqliteStore.backup(&lib, &dir.path().join("respaldo.neodapus")).unwrap_err(),
    ] {
        assert!(e.0.contains(is_library), "{e}");
        // F-06: no manda a un menú que no existe.
        assert!(e.0.contains("todavía no abre bibliotecas") && !e.0.contains('›'), "{e}");
    }
    for e in
        [SqliteLibraryStore.open(&obra).unwrap_err(), SqliteLibraryStore.save(&obra, None, &library()).unwrap_err()]
    {
        assert!(e.0.contains("es una obra (.neodapus), no es una biblioteca"), "{e}");
    }
    assert_eq!(std::fs::read(&lib).unwrap(), lib_bytes);
    assert_eq!(std::fs::read(&obra).unwrap(), obra_bytes);
    // Cada uno abre con el suyo, con aviso por la extensión.
    let s = Session::open(&SqliteStore, &obra).unwrap();
    assert!(s.notices().iter().any(|n| n.contains("extensión de biblioteca")), "{:?}", s.notices());
    assert_eq!(s.doc(), &doc);
    let l = SqliteLibraryStore.open(&lib).unwrap();
    assert!(l.notices.iter().any(|n| n.contains("extensión de obra")));
    // Ni lo uno ni lo otro: otra base de datos, y un tipo que no corresponde.
    let other = dir.path().join("otra.db");
    external(&other).execute_batch("CREATE TABLE t (x)").unwrap();
    assert!(SqliteStore.load(&other).unwrap_err().0.contains("no es una obra de NEODAPUS"));
    assert!(SqliteLibraryStore.open(&other).unwrap_err().0.contains("no es una biblioteca de NEODAPUS"));
    external(&obra).execute("UPDATE app_meta SET value = 'library' WHERE key = 'file_kind'", []).unwrap();
    assert!(SqliteStore.load(&obra).unwrap_err().0.contains("no corresponde a su contenido"));
    let next = crate::migrations::latest_version(FileKind::Library) + 1;
    external(&lib).pragma_update(None, "user_version", next).unwrap();
    assert!(
        SqliteLibraryStore.open(&lib).unwrap_err().0.contains("la biblioteca se guardó con una versión más reciente")
    );
}

#[test]
fn the_catalog_schema_is_the_same_in_both_file_types() {
    let dir = tempfile::tempdir().unwrap();
    let (lib, obra) = (dir.path().join("a.neodapuslib"), dir.path().join("b.neodapus"));
    save_library(&lib, None, &library());
    SqliteStore.save(&obra, &project(Catalog::default())).unwrap();
    type Columns = BTreeMap<String, (String, bool, Option<String>, bool)>;
    let columns = |p: &Path, t: &str| -> Columns {
        external(p)
            .prepare(&format!("SELECT name, type, \"notnull\", dflt_value, pk FROM pragma_table_info('{t}')"))
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let objects = |p: &Path, t: &str| -> Vec<(String, Option<String>)> {
        external(p)
            .prepare(
                "SELECT name, sql FROM sqlite_master WHERE tbl_name = ?1 AND type IN ('index', 'trigger') ORDER BY 1",
            )
            .unwrap()
            .query_map([t], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let keys = |p: &Path, t: &str| -> BTreeSet<(String, String, String, String)> {
        external(p)
            .prepare(&format!("SELECT \"table\", \"from\", \"to\", on_delete FROM pragma_foreign_key_list('{t}')"))
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let mut compared = 0;
    for t in CATALOG_TABLES.iter().filter(|t| t.name != "resource_origin") {
        let (a, mut b) = (columns(&lib, t.name), columns(&obra, t.name));
        if t.name == "resource" {
            // Columnas de M1.0 que la obra conserva sin uso.
            assert!(b.remove("family").is_some() && b.remove("cost").is_some());
        }
        assert_eq!(a, b, "{}", t.name);
        let mut of_project = objects(&obra, t.name);
        // Índice no único de M1.0, que la obra también conserva.
        of_project.retain(|(name, _)| name != "resource_kind_code");
        assert_eq!(objects(&lib, t.name), of_project, "{}", t.name);
        assert_eq!(keys(&lib, t.name), keys(&obra, t.name), "{}", t.name);
        compared += 1;
    }
    assert_eq!(compared, 18);
}

#[test]
fn every_foreign_key_of_the_catalog_has_an_index() {
    // Sin índice, cada borrado recorre la tabla entera (3,000 de 10,000
    // recursos tardaban 14 s; con ellos, menos de 1 s). Un índice de expresión,
    // como el de nombres entre hermanos, no cuenta: SQLite no lo usa para buscar
    // por la columna. Por eso además se comprueba el plan de cada búsqueda.
    let dir = tempfile::tempdir().unwrap();
    let (obra, lib) = (dir.path().join("i.neodapus"), dir.path().join("i.neodapuslib"));
    SqliteStore.save(&obra, &project(Catalog::default())).unwrap();
    save_library(&lib, None, &LibraryDocument::default());
    for (path, kind, expected) in [(&obra, FileKind::Project, 23), (&lib, FileKind::Library, 22)] {
        let c = external(path);
        let first = |sql: String| -> BTreeSet<String> {
            c.prepare(&sql).unwrap().query_map([], |r| r.get(0)).unwrap().collect::<Result<_, _>>().unwrap()
        };
        let mut keys = 0;
        for t in tables_of(kind) {
            let t = t.name;
            let mut indexed = first(format!("SELECT name FROM pragma_table_info('{t}') WHERE pk = 1"));
            indexed.extend(first(format!(
                "SELECT x.name FROM pragma_index_list('{t}') l JOIN pragma_index_info(l.name) x
                  WHERE x.seqno = 0 AND x.name IS NOT NULL"
            )));
            for column in first(format!("SELECT \"from\" FROM pragma_foreign_key_list('{t}')")) {
                assert!(indexed.contains(&column), "{t}.{column} no tiene índice");
                // La misma búsqueda que hace SQLite al borrar la fila padre.
                let plan: Vec<String> = c
                    .prepare(&format!("EXPLAIN QUERY PLAN SELECT rowid FROM {t} WHERE {column} = ?1"))
                    .unwrap()
                    .query_map([1], |r| r.get("detail"))
                    .unwrap()
                    .collect::<Result<_, _>>()
                    .unwrap();
                let searches = plan.iter().all(|p| p.starts_with("SEARCH") && p.contains(&format!("({column}=?")));
                let by_rowid = plan.iter().all(|p| p.contains("INTEGER PRIMARY KEY (rowid=?)"));
                assert!(plan.len() == 1 && (searches || by_rowid), "{t}.{column}: {plan:?}");
                keys += 1;
            }
        }
        assert_eq!(keys, expected, "llaves foráneas revisadas");
    }
}

#[test]
fn deleting_a_family_uses_the_index_by_parent_and_names_stay_unique() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f.neodapus");
    SqliteStore.save(&path, &project(rich_catalog(FileKind::Project))).unwrap();
    let c = conn(&path);
    // El programa que SQLite ejecuta al borrar abre el índice nuevo.
    let root: i64 =
        c.query_row("SELECT rootpage FROM sqlite_master WHERE name = 'family_parent'", [], |r| r.get(0)).unwrap();
    let opened: Vec<i64> = c
        .prepare("EXPLAIN DELETE FROM family WHERE id = 1")
        .unwrap()
        .query_map([], |r| Ok((r.get::<_, String>("opcode")?, r.get::<_, i64>("p2")?)))
        .unwrap()
        .map(Result::unwrap)
        .filter(|(op, _)| op == "OpenRead")
        .map(|(_, page)| page)
        .collect();
    assert!(opened.contains(&root), "al borrar una familia se busca por family_parent: {opened:?}, {root}");
    // Las dos garantías conviven: nombres únicos entre hermanos y RESTRICT.
    let plain = external(&path);
    crate::catalog_schema::drop_triggers(&plain).unwrap();
    plain.pragma_update(None, "foreign_keys", true).unwrap();
    for (sql, why) in [
        ("INSERT INTO family (id, name, name_norm) VALUES (90, 'ACERO', 'acero')", "UNIQUE constraint failed"),
        ("INSERT INTO family (id, parent_id, name, name_norm) VALUES (90, 2, 'v', 'varilla')", "UNIQUE constraint"),
        ("DELETE FROM family WHERE id = 1", "FOREIGN KEY constraint failed"),
    ] {
        let e = plain.execute_batch(sql).unwrap_err().to_string();
        assert!(e.contains(why), "{sql}: {e}");
    }
}

#[test]
fn a_file_changed_outside_the_program_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("buena.neodapus");
    SqliteStore.save(&good, &project(rich_catalog(FileKind::Project))).unwrap();
    let names: Vec<(String, String)> = external(&good)
        .prepare(
            "SELECT type, name, tbl_name FROM sqlite_master WHERE type IN ('trigger', 'index') AND sql IS NOT NULL",
        )
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .filter(|(_, _, table)| CATALOG_TABLES.iter().any(|t| t.name == table))
        .map(|(ty, name, _)| (ty, name))
        .collect();
    assert!(names.len() > 70, "{} triggers e índices", names.len());
    let rejected = |change: &dyn Fn(&Path), why: &str| {
        let bad = dir.path().join("mala.neodapus");
        std::fs::copy(&good, &bad).unwrap();
        change(&bad);
        let bytes = std::fs::read(&bad).unwrap();
        let e = SqliteStore.load(&bad).unwrap_err();
        assert!(e.0.contains("el catálogo fue modificado fuera de NEODAPUS"), "{e}");
        assert!(e.0.contains("dañado") && e.0.contains("respaldo") && e.0.contains(why), "{why}: {e}");
        assert_eq!(std::fs::read(&bad).unwrap(), bytes, "no se repara en silencio");
    };
    // Sin cada uno de sus triggers e índices del catálogo.
    let mut missing = 0;
    for (ty, name) in &names {
        rejected(&|p| external(p).execute_batch(&format!("DROP {ty} {name}")).unwrap(), &format!("«{name}»"));
        missing += 1;
    }
    assert_eq!(missing, names.len());
    // Un trigger cambiado, uno ajeno, y una columna de más.
    rejected(
        &|p| {
            external(p)
                .execute_batch(
                    "DROP TRIGGER price_record_no_delete;
                     CREATE TRIGGER price_record_no_delete BEFORE DELETE ON price_record BEGIN SELECT 1; END",
                )
                .unwrap();
        },
        "«price_record_no_delete» no es el del programa",
    );
    rejected(
        &|p| external(p).execute_batch("CREATE TRIGGER x AFTER UPDATE ON project BEGIN SELECT 1; END").unwrap(),
        "trigger ajeno «x»",
    );
    rejected(&|p| external(p).execute_batch("ALTER TABLE supplier ADD COLUMN x").unwrap(), "«supplier» no es");
    // Datos incoherentes con el esquema intacto.
    let mark = TEMP_CODE_MARK;
    let temp = format!(
        "UPDATE resource SET code = '{mark}swap:x', code_norm = neodapus_norm('{mark}swap:x') WHERE code = 'L-MAT'"
    );
    for (sql, why) in [
        ("UPDATE resource SET code_norm = 'otra' WHERE code = 'L-MAT'", "forma normalizada"),
        ("UPDATE resource SET code = 'OTRA' WHERE code = 'L-MAT'", "forma normalizada"),
        (temp.as_str(), "clave temporal"),
        ("UPDATE resource SET legacy_dup = 1 WHERE code = 'L-MAT'", "sin su ancla"),
        ("UPDATE resource SET uid = 'corto' WHERE code = 'L-MAT'", "uid válido"),
        ("DELETE FROM attachment_blob WHERE attachment_id = 1", "sin sus bytes"),
        ("UPDATE attachment_blob SET data = x'00' WHERE attachment_id = 1", "con otro tamaño"),
    ] {
        rejected(&|p| tamper(p, sql), why);
    }
    // Sin tocar, abre.
    SqliteStore.load(&good).unwrap();
}

#[test]
fn unreadable_catalog_data_is_an_error_that_says_where() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("buena.neodapus");
    SqliteStore.save(&good, &project(rich_catalog(FileKind::Project))).unwrap();
    for (sql, why) in [
        ("UPDATE price_record SET base_cost = '1e3' WHERE id = 1", "historial"),
        ("UPDATE price_record SET price_date = '31/12/2026' WHERE id = 1", "historial"),
        ("UPDATE price_record SET recorded_at = 'ayer' WHERE id = 1", "historial"),
        ("UPDATE quote_line SET original_price = '-1' WHERE id = 1", "precio"),
        ("UPDATE quote_line SET unit_factor = '0' WHERE id = 1", "factor"),
        ("UPDATE currency SET factor = '0' WHERE role = 'extranjera'", "tipo de cambio"),
        ("UPDATE currency SET factor = '2' WHERE role = 'obra'", "tipo de cambio"),
        ("UPDATE resource SET subkind = 'otro' WHERE code = 'L-MAT'", "otro"),
        ("UPDATE resource SET family_id = 99 WHERE code = 'L-MAT'", "familia"),
        ("UPDATE resource SET supplier_id = 99 WHERE code = 'L-MAT'", "proveedor"),
        ("UPDATE resource SET index3 = 'abc' WHERE code = 'L-MAT'", "index3"),
        ("UPDATE resource_value SET value = 'x' WHERE field_id = 2", "valor"),
        ("UPDATE family SET parent_id = 3 WHERE id = 4", "nivel"),
        ("UPDATE supplier SET active = 7 WHERE id = 1", ""),
        ("UPDATE app_meta SET value = '1' WHERE key LIKE 'next_%resource%'", "contador"),
        ("UPDATE merge_source SET source_id = 9999 WHERE merge_id = 1", "9999"),
        ("UPDATE attachment SET resource_id = 9999 WHERE id = 1", "9999"),
    ] {
        let bad = dir.path().join("mala.neodapus");
        std::fs::copy(&good, &bad).unwrap();
        {
            let c = conn(&bad);
            c.pragma_update(None, "ignore_check_constraints", true).unwrap();
        }
        let ignoring = format!("PRAGMA ignore_check_constraints = ON; {sql}");
        tamper(&bad, &ignoring);
        let e = SqliteStore.load(&bad).map(|_| sql).unwrap_err();
        assert!(e.0.to_lowercase().contains(why), "{sql}\n  {e}");
    }
}

#[test]
fn both_pragmas_are_checked_on_every_connection() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.neodapus");
    SqliteStore.save(&path, &project(Catalog::default())).unwrap();
    check_pragmas(&conn(&path)).unwrap();
    for name in ["foreign_keys", "recursive_triggers"] {
        let c = conn(&path);
        c.pragma_update(None, name, false).unwrap();
        let e = check_pragmas(&c).unwrap_err();
        assert!(e.0.contains(name), "{e}");
    }
    // Una conexión sin preparar no pasa la comprobación.
    check_pragmas(&external(&path)).unwrap_err();
}

// ---------------------------------------------------------------- el código

/// Archivos del almacén que no son pruebas, sin sus módulos `#[cfg(test)]`.
fn sources() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap() {
        let path = e.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if name.starts_with("test") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let code = text.split("#[cfg(test)]\nmod tests {").next().unwrap().to_string();
        out.push((name, code));
    }
    assert!(out.len() >= 12, "{} archivos", out.len());
    out
}

/// Tablas a las que una sentencia puede sustituirles una fila.
fn replaced_tables(code: &str) -> Vec<String> {
    let code = code.to_uppercase();
    let words: Vec<&str> = code.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).collect();
    let mut out = Vec::new();
    let mut last_insert = "";
    for (i, w) in words.iter().enumerate() {
        let next = |k: usize| words.get(i + k).copied().unwrap_or("");
        match (*w, next(1), next(2)) {
            ("INSERT", "INTO", t) => last_insert = t,
            // INSERT OR REPLACE INTO t, y las otras variantes de OR.
            ("INSERT", "OR", _) => {
                last_insert = next(4);
                out.push(next(4).to_lowercase());
            }
            ("REPLACE", "INTO", t) => out.push(t.to_lowercase()),
            ("UPDATE", "OR", _) => out.push(next(3).to_lowercase()),
            ("ON", "CONFLICT", _) => out.push(last_insert.to_lowercase()),
            _ => {}
        }
    }
    out
}

#[test]
fn the_store_never_replaces_rows_of_protected_tables() {
    // El buscador reconoce cada forma.
    for bad in [
        "INSERT OR REPLACE INTO resource (id)",
        "replace into Resource values",
        "UPDATE OR REPLACE resource SET",
        "INSERT INTO resource (id) VALUES (?1)\n   ON CONFLICT (id) DO UPDATE SET x = 1",
        "INSERT OR IGNORE INTO resource",
    ] {
        assert!(replaced_tables(bad).contains(&"resource".to_string()), "{bad}");
    }
    let protected: BTreeSet<&str> = CATALOG_TABLES.iter().filter(|t| t.is_protected()).map(|t| t.name).collect();
    let mut found = BTreeSet::new();
    for (name, code) in sources() {
        let code: String = code.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        for t in replaced_tables(&code) {
            assert!(!protected.contains(t.as_str()), "{name}: se sustituyen filas de «{t}»");
            found.insert(t);
        }
        assert!(!code.to_uppercase().contains("ON CONFLICT REPLACE"), "{name}: restricción con REPLACE");
    }
    // Lo que sí usa la forma, en tablas puramente dependientes.
    assert!(found.contains("resource_value") && found.contains("app_meta"), "{found:?}");
}

#[test]
fn connections_are_opened_in_one_place() {
    for (name, code) in sources() {
        let opens = code.contains("Connection::open");
        assert_eq!(opens, name == "connection.rs", "{name}: las conexiones se abren en connection.rs");
    }
}
