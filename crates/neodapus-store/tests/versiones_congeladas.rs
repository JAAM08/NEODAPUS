//! Una versión congelada no cambia nunca, se haga lo que se haga con los catálogos
//! (`DISEÑO_M1.2.md` §15, criterio 5; `docs/PLAN_M1.2.9.md`, paso 2). Se compara lo que
//! guarda el archivo, leído con SQL, y no lo que dice el programa.

mod completa;
mod copia_datos;

use std::collections::BTreeMap;
use std::path::Path;

use completa::*;
use neodapus_app::command::Command;
use neodapus_app::{Session, fields, versions};
use neodapus_domain::*;

/// Todas las tablas de versiones, columna por columna.
fn stored(path: &Path) -> BTreeMap<&'static str, Vec<String>> {
    let db = rusqlite::Connection::open(path).unwrap();
    ["budget_version", "version_node", "version_node_value"]
        .into_iter()
        .map(|t| {
            let mut q = db.prepare(&format!("SELECT * FROM {t} ORDER BY 1, 2, 3")).unwrap();
            let n = q.column_count();
            let rows = q
                .query_map([], |r| Ok((0..n).map(|i| format!("{:?}|", r.get_ref(i).unwrap())).collect::<String>()))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            (t, rows)
        })
        .collect()
}

/// El costo directo de cada versión, con su propio redondeo.
fn costs(s: &Session) -> Vec<(VersionId, bool, Money)> {
    let all = s.doc().versions.all().iter();
    all.map(|v| (v.id, v.frozen, versions::totals(v).direct_cost)).collect()
}

#[test]
fn no_operation_on_the_catalogs_changes_a_frozen_version() {
    let reference = stored(World::new().path());
    assert!(reference.values().all(|rows| !rows.is_empty()), "la obra trae versiones con renglones y campos");
    assert_eq!(reference["budget_version"].len(), 2);
    for (what, change) in CHANGES {
        let mut w = World::new();
        let (file, value, direct) = (stored(w.path()), costs(&w.s), w.s.totals().direct_cost);
        assert!(value.iter().all(|v| v.1 && v.2.0 > rust_decimal::Decimal::ZERO));
        let c = change(&w);
        w.run(c);
        for step in ["hecho", "deshecho", "rehecho"] {
            match step {
                "deshecho" => drop(w.s.undo().unwrap()),
                "rehecho" => drop(w.s.redo().unwrap()),
                _ => {}
            }
            save_and_check(&mut w.s, what);
            assert_eq!(stored(w.path()), file, "{what}, {step}: cambió una versión congelada");
            assert_eq!(costs(&w.s), value, "{what}, {step}: cambió su costo");
            assert_eq!(w.s.totals().direct_cost, direct, "{what}, {step}: cambió el costo directo de la obra");
        }
    }
}

/// Lo que sí toca el presupuesto y los campos de la hoja tampoco las cambia, y no se dejan
/// renombrar ni eliminar.
#[test]
fn the_sheet_moves_on_and_the_frozen_version_stays() {
    let mut w = World::new();
    let file = stored(w.path());
    let id = w.s.doc().versions.all()[0].id;
    let before = w.s.doc().clone();
    assert!(w.s.execute(Command::DeleteVersion { id }).is_err());
    assert!(w.s.execute(Command::RenameVersion { id, name: "Otra".into(), notes: String::new() }).is_err());
    assert!(*w.s.doc() == before, "un rechazo no cambia nada");

    let field = w.s.doc().sheet.fields[0].clone();
    assert_eq!(field.name, "Zona");
    let root = w.s.doc().budget.roots()[0];
    let rename = fields::update_field(&w.s.doc().sheet, field.id, "Planta", field.kind.clone()).unwrap();
    let changes = [
        rename,
        fields::set_value(&w.s.doc().sheet, root, field.id, "Sótano").unwrap(),
        Command::Remove { id: root },
        versions::restore(w.s.doc(), id).unwrap(),
        Command::RemoveField { id: field.id },
    ];
    for c in changes {
        let what = c.label();
        w.run(c);
        save_and_check(&mut w.s, &what);
        assert_eq!(stored(w.path()), file, "{what}: cambió una versión congelada");
    }
    for _ in 0..5 {
        let (what, _) = w.s.undo().unwrap();
        save_and_check(&mut w.s, &what);
        assert_eq!(stored(w.path()), file, "deshacer {what}: cambió una versión congelada");
    }
}
