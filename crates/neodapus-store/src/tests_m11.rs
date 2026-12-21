//! Pruebas de persistencia de M1.1: hoja configurable, divisiones, logotipos,
//! versiones, migración desde M1.0 y guardado incremental.

use std::path::Path;

use neodapus_app::demo::demo_document;
use neodapus_app::{Command, ProjectDocument, ProjectStore, SavedBase, Session};
use neodapus_domain::{
    BudgetNode, ColumnKey, ColumnSpec, CustomField, CustomFieldKind, Division, FieldId, FieldValue, LevelStyle, Logo,
    Money, NodeField, NodeId, NodeValue, Quantity, VersionKind,
};
use rusqlite::Connection;
use rust_decimal_macros::dec;

use crate::SqliteStore;

const PNG: [u8; 12] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];

/// Obra de demostración con todo lo que agrega M1.1.
fn rich_document() -> ProjectDocument {
    let mut doc = demo_document();
    doc.info.divisions = vec![
        Division { label: "Dependencia".into(), value: "Comité de Agua".into() },
        Division { label: "Dirección".into(), value: "Obras".into() },
    ];
    doc.info.client_logo = Some(Logo::from_bytes(PNG.to_vec()).unwrap());
    let s = &mut doc.sheet;
    let peso = s.allocate_field_id().unwrap();
    let marca = s.allocate_field_id().unwrap();
    let total = s.allocate_field_id().unwrap();
    s.fields.push(CustomField { id: peso, name: "Peso kg".into(), kind: CustomFieldKind::Number { decimals: 3 } });
    s.fields.push(CustomField { id: marca, name: "Marca".into(), kind: CustomFieldKind::Text });
    s.fields.push(CustomField {
        id: total,
        name: "Peso total".into(),
        kind: CustomFieldKind::Formula { expression: "cantidad * [Peso kg]".into(), decimals: 2, sum_in_groups: true },
    });
    for f in [peso, marca, total] {
        s.columns.push(ColumnSpec { key: ColumnKey::Custom(f), visible: true, width: Some(95) });
    }
    s.columns.swap(2, 3);
    s.columns[0].width = Some(40);
    s.level_styles = vec![
        LevelStyle {
            bold: true,
            italic: false,
            text_color: Some([0x8E, 0x2A, 0xAE]),
            fill_color: Some([240, 230, 245]),
        },
        LevelStyle { bold: false, italic: true, text_color: None, fill_color: None },
    ];
    let concepts: Vec<NodeId> = doc.budget.concepts().iter().map(|n| n.id).collect();
    doc.budget.set_extra(concepts[0], peso, Some(FieldValue::Number(dec!(12.5)))).unwrap();
    doc.budget.set_extra(concepts[1], marca, Some(FieldValue::Text("Condumex".into()))).unwrap();
    // Agrupador con unidad y cantidad (la versión de concurso la guarda así).
    doc.info.rounding.group_quantities = true;
    let first = doc.budget.roots()[0];
    doc.budget.set_field(first, NodeField::Unit, NodeValue::Text("lote".into())).unwrap();
    doc.budget.set_field(first, NodeField::Quantity, NodeValue::Quantity(Quantity(dec!(2)))).unwrap();
    let now = chrono::NaiveDate::from_ymd_opt(2027, 1, 4).unwrap().and_hms_opt(9, 15, 0).unwrap();
    let cmd = neodapus_app::versions::snapshot(&doc, VersionKind::Tender, "Propuesta", "entregada", now).unwrap();
    cmd.apply(&mut doc).unwrap();
    let cmd = neodapus_app::versions::snapshot(&doc, VersionKind::Contract, "Contrato", "", now).unwrap();
    cmd.apply(&mut doc).unwrap();
    let vid = doc.versions.all()[1].id;
    Command::FreezeVersion { id: vid, frozen: true }.apply(&mut doc).unwrap();
    doc
}

fn reload(path: &Path) -> ProjectDocument {
    SqliteStore.load(path).unwrap()
}

#[test]
fn m11_data_roundtrips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rica.neodapus");
    let doc = rich_document();
    SqliteStore.save(&path, &doc).unwrap();
    let loaded = reload(&path);
    assert_eq!(loaded, doc);
    assert_eq!(loaded.versions.contract_base().unwrap().name, "Contrato");
}

/// Crea un archivo con el esquema 1 (M1.0) tal como lo escribía esa versión.
fn write_m10_file(path: &Path) {
    let conn = Connection::open(path).unwrap();
    conn.execute_batch(crate::migrations::MIGRATIONS[0].sql).unwrap();
    conn.pragma_update(None, "user_version", 1).unwrap();
    conn.pragma_update(None, "application_id", crate::APPLICATION_ID).unwrap();
    conn.execute_batch(
        "INSERT INTO project (id, name, work_type, currency, exchange_rate, tax_name, tax_rate, quantity_decimals,
            unit_price_decimals, amount_decimals, rounding_strategy, tender_kind)
         VALUES (1, 'Obra M1.0', 'privada', 'MXN', '1', 'IVA', '16', 2, 2, 2, 'half_away_from_zero', 'no_aplica');
         INSERT INTO party (role, name) VALUES ('cliente', 'C'), ('concursante', 'K');
         INSERT INTO budget_node (id, parent_id, sibling_index, kind, code, description, unit, quantity, unit_price)
         VALUES (1, NULL, 0, 'agrupador', '01', 'Cap', '', '0', '0'),
                (2, 1, 0, 'concepto', '01.01', 'Trazo', 'm2', '10', '5.5');",
    )
    .unwrap();
}

#[test]
fn m10_files_open_with_default_sheet_and_upgrade_on_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vieja.neodapus");
    write_m10_file(&path);
    let rounding: String =
        Connection::open(&path).unwrap().query_row("SELECT rounding_strategy FROM project", [], |r| r.get(0)).unwrap();
    assert!(neodapus_domain::RoundingStrategy::from_key(&rounding).is_some(), "clave de redondeo de prueba válida");
    let doc = reload(&path);
    assert_eq!(doc.sheet, neodapus_domain::SheetSettings::default());
    assert!(doc.versions.is_empty() && doc.info.divisions.is_empty());
    // Abrir no cambia el archivo.
    let v: i32 = Connection::open(&path).unwrap().query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(v, 1);
    // Al guardar se actualiza el esquema y no se pierde nada.
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    assert!(s.save(&SqliteStore).is_ok());
    assert!(!s.last_save().unwrap().incremental, "un archivo sin marca se reescribe completo");
    let v: i32 = Connection::open(&path).unwrap().query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(v, crate::migrations::latest_version());
    assert_eq!(reload(&path), doc);
}

#[test]
fn incremental_save_writes_only_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("inc.neodapus");
    SqliteStore.save(&path, &rich_document()).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let c = s.doc().budget.concepts()[3].id;
    s.execute(Command::SetField { id: c, field: NodeField::Quantity, value: NodeValue::Quantity(Quantity(dec!(7))) })
        .unwrap();
    s.save(&SqliteStore).unwrap();
    let r = s.last_save().unwrap();
    assert!(r.incremental);
    assert_eq!(r.rows_written, 1, "solo el renglón del concepto");
    assert_eq!(&reload(&path), s.doc());
    // Sin cambios no se escribe nada.
    s.save(&SqliteStore).unwrap();
    assert_eq!(s.last_save().unwrap().rows_written, 0);
}

#[test]
fn foreign_change_forces_full_rewrite() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ajena.neodapus");
    SqliteStore.save(&path, &rich_document()).unwrap();
    let mut mine = Session::open(&SqliteStore, &path).unwrap();
    // Otra sesión guarda antes.
    let mut other = Session::open(&SqliteStore, &path).unwrap();
    let id = other.doc().budget.roots()[0];
    other
        .execute(Command::SetField { id, field: NodeField::Description, value: NodeValue::Text("de otro".into()) })
        .unwrap();
    other.save(&SqliteStore).unwrap();
    let c = mine.doc().budget.concepts()[0].id;
    mine.execute(Command::SetField { id: c, field: NodeField::Notes, value: NodeValue::Text("mía".into()) }).unwrap();
    mine.save(&SqliteStore).unwrap();
    assert!(!mine.last_save().unwrap().incremental, "la marca no coincide: se reescribe completo");
    assert_eq!(&reload(&path), mine.doc());
}

/// Generador pseudoaleatorio determinista (xorshift) para la prueba de propiedades.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

#[test]
fn incremental_save_matches_full_save_under_random_edits() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("azar.neodapus");
    SqliteStore.save(&path, &rich_document()).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let peso = FieldId(1);
    let marca = FieldId(2);
    for step in 0..300 {
        let ids: Vec<NodeId> = s.doc().budget.preorder();
        let groups: Vec<NodeId> = ids.iter().copied().filter(|i| s.doc().budget.get(*i).unwrap().is_group()).collect();
        let concepts: Vec<NodeId> =
            ids.iter().copied().filter(|i| !s.doc().budget.get(*i).unwrap().is_group()).collect();
        let cmd = match rng.pick(10) {
            0 if !groups.is_empty() => Command::Insert {
                parent: Some(groups[rng.pick(groups.len())]),
                index: Some(0),
                node: BudgetNode::concept(format!("N{step}"), "nuevo", "m", Quantity(dec!(1)), Money(dec!(2))),
            },
            1 if ids.len() > 3 => Command::Remove { id: ids[rng.pick(ids.len())] },
            2 if !concepts.is_empty() => Command::SetField {
                id: concepts[rng.pick(concepts.len())],
                field: NodeField::UnitPrice,
                value: NodeValue::Money(Money(rust_decimal::Decimal::from(rng.pick(1000)))),
            },
            3 if !concepts.is_empty() && !groups.is_empty() => {
                let id = concepts[rng.pick(concepts.len())];
                let g = groups[rng.pick(groups.len())];
                Command::Move { id, parent: Some(g), index: 0 }
            }
            4 if !concepts.is_empty() => Command::SetExtra {
                id: concepts[rng.pick(concepts.len())],
                field: peso,
                value: if rng.pick(3) == 0 {
                    None
                } else {
                    Some(FieldValue::Number(rust_decimal::Decimal::from(rng.pick(50))))
                },
            },
            5 if !ids.is_empty() => Command::SetExtra {
                id: ids[rng.pick(ids.len())],
                field: marca,
                value: Some(FieldValue::Text(format!("m{step}"))),
            },
            6 => {
                let mut info = s.doc().info.clone();
                info.city = format!("Ciudad {step}");
                Command::SetProjectInfo(Box::new(info))
            }
            7 => {
                let now = chrono::NaiveDate::from_ymd_opt(2027, 2, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
                neodapus_app::versions::snapshot(s.doc(), VersionKind::Update, &format!("v{step}"), "", now).unwrap()
            }
            8 => match s.doc().versions.all().iter().find(|v| !v.frozen) {
                Some(v) if rng.pick(2) == 0 => Command::DeleteVersion { id: v.id },
                Some(v) => Command::RenameVersion { id: v.id, name: format!("r{step}"), notes: "n".into() },
                None => continue,
            },
            9 => {
                let key = s.doc().sheet.columns[rng.pick(s.doc().sheet.columns.len())].key;
                match neodapus_app::fields::set_width(&s.doc().sheet, key, 60.0 + rng.pick(100) as f32) {
                    Some(c) => c,
                    None => continue,
                }
            }
            _ => continue,
        };
        if s.execute(cmd).is_err() {
            continue;
        }
        if rng.pick(4) == 0 {
            s.undo().unwrap();
        }
        if step % 7 == 0 {
            s.save(&SqliteStore).unwrap();
            assert!(s.last_save().unwrap().incremental, "paso {step}");
            let back = reload(&path);
            let d = s.doc();
            assert_eq!(back.info, d.info, "info paso {step}");
            assert_eq!(back.sheet, d.sheet, "hoja paso {step}");
            assert_eq!(back.resources, d.resources, "recursos paso {step}");
            for (a, b) in back.versions.all().iter().zip(d.versions.all()) {
                assert_eq!(
                    (a.id, &a.name, &a.notes, a.frozen),
                    (b.id, &b.name, &b.notes, b.frozen),
                    "versión paso {step}"
                );
                assert_eq!(a.budget, b.budget, "árbol de versión paso {step}");
            }
            assert_eq!(back.versions.len(), d.versions.len(), "versiones paso {step}");
            for id in d.budget.preorder() {
                assert_eq!(back.budget.get(id), d.budget.get(id), "elemento {id} paso {step}");
            }
            assert_eq!(back.budget.preorder(), d.budget.preorder(), "orden paso {step}");
            assert_eq!(&back, d, "paso {step}");
        }
    }
    s.save(&SqliteStore).unwrap();
    assert_eq!(&reload(&path), s.doc());
}

#[test]
fn base_from_another_file_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.neodapus");
    let b = dir.path().join("b.neodapus");
    SqliteStore.save(&a, &rich_document()).unwrap();
    SqliteStore.save(&b, &demo_document()).unwrap();
    let token = SqliteStore.save_token(&a).unwrap();
    let base = SavedBase { doc: rich_document(), token };
    let r = SqliteStore.save_changes(&b, Some(&base), &rich_document()).unwrap();
    assert!(!r.incremental);
    assert_eq!(reload(&b), rich_document());
}

fn corrupt(sql: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mal.neodapus");
    SqliteStore.save(&path, &rich_document()).unwrap();
    Connection::open(&path).unwrap().execute_batch(sql).unwrap();
    SqliteStore.load(&path).unwrap_err().0
}

#[test]
fn corrupted_m11_data_gives_clear_errors() {
    let e = corrupt("PRAGMA foreign_keys = OFF; INSERT INTO node_value VALUES (999, 1, 'numero', '1');");
    assert!(e.contains("#999"), "{e}");
    let e = corrupt("UPDATE node_value SET kind = 'texto' WHERE field_id = 1;");
    assert!(e.contains("tipo de dato") || e.contains("Peso"), "{e}");
    let e = corrupt("INSERT INTO node_value SELECT node_id, 3, 'numero', '1' FROM node_value LIMIT 1;");
    assert!(e.contains("calculado"), "{e}");
    let e = corrupt("UPDATE level_style SET text_color = 'morado' WHERE depth = 0;");
    assert!(e.contains("color"), "{e}");
    let e = corrupt("UPDATE sheet_column SET key = 'p:inventada' WHERE sort_index = 0;");
    assert!(e.contains("columna desconocida"), "{e}");
    let e = corrupt("DELETE FROM sheet_column WHERE key = 'c:1';");
    assert!(e.contains("no tiene columna"), "{e}");
    let e = corrupt("UPDATE custom_field SET expression = '[Nada] * 2' WHERE kind = 'formula';");
    assert!(e.contains("no existe el campo"), "{e}");
    let e = corrupt("UPDATE budget_version SET created = 'ayer';");
    assert!(e.contains("fecha inválida"), "{e}");
    let e = corrupt("UPDATE budget_version SET frozen = 5;");
    assert!(e.contains("0 o 1"), "{e}");
    let e = corrupt("UPDATE version_node SET quantity = 'x' WHERE kind = 'concepto';");
    assert!(e.contains("cantidad"), "{e}");
    let e = corrupt("UPDATE logo SET data = X'00';");
    assert!(e.contains("logotipo"), "{e}");
    let e = corrupt("UPDATE division SET label = '';");
    assert!(e.contains("división"), "{e}");
    let e = corrupt("UPDATE sheet_column SET width = 5 WHERE sort_index = 0;");
    assert!(e.contains("ancho"), "{e}");
}

#[test]
fn deleted_ids_are_not_reused_after_reopening() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ids.neodapus");
    SqliteStore.save(&path, &rich_document()).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let last = *s.doc().budget.preorder().iter().max().unwrap();
    s.execute(Command::Remove { id: last }).unwrap();
    s.save(&SqliteStore).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let root = s.doc().budget.roots()[0];
    let created = s
        .execute(Command::Insert { parent: Some(root), index: None, node: BudgetNode::group("x", "x") })
        .unwrap()
        .created[0];
    assert!(created.0 > last.0, "{created} debe ser mayor que {last}");
    let e = corrupt("UPDATE app_meta SET value = '1' WHERE key = 'next_node_id';");
    assert!(e.contains("contador"), "{e}");
    let e = corrupt("UPDATE app_meta SET value = 'muchos' WHERE key = 'next_field_id';");
    assert!(e.contains("contador"), "{e}");
}

#[test]
fn folder_scan_and_multi_backup() {
    use neodapus_app::library::{backup_many, scan_folder};
    let dir = tempfile::tempdir().unwrap();
    let sub = dir.path().join("2027");
    std::fs::create_dir(&sub).unwrap();
    SqliteStore.save(&dir.path().join("a.neodapus"), &rich_document()).unwrap();
    let mut other = demo_document();
    other.info.name = "Bodega Silao".into();
    SqliteStore.save(&sub.join("b.neodapus"), &other).unwrap();
    std::fs::write(sub.join("dañada.neodapus"), b"no es sqlite").unwrap();
    std::fs::write(dir.path().join("notas.txt"), b"x").unwrap();

    let flat = scan_folder(&SqliteStore, dir.path(), false, "").unwrap();
    assert_eq!(flat.found.len(), 1);
    let deep = scan_folder(&SqliteStore, dir.path(), true, "").unwrap();
    assert_eq!((deep.found.len(), deep.unreadable.len()), (2, 1));
    let silao = scan_folder(&SqliteStore, dir.path(), true, "silao").unwrap();
    assert_eq!(silao.found.len(), 1);
    assert_eq!(silao.found[0].name, "Bodega Silao");
    assert!(scan_folder(&SqliteStore, &dir.path().join("no-existe"), true, "").is_err());

    let dest = dir.path().join("respaldos");
    std::fs::create_dir(&dest).unwrap();
    let sources: Vec<_> = deep.found.iter().map(|p| p.path.clone()).chain([sub.join("dañada.neodapus")]).collect();
    let out = backup_many(&SqliteStore, &sources, &dest, "2027-01-05");
    assert_eq!(out.iter().filter(|o| o.result.is_ok()).count(), 2);
    assert!(out[2].result.is_err());
    // Un segundo respaldo con la misma marca no sobrescribe el primero.
    let again = backup_many(&SqliteStore, &sources[..1], &dest, "2027-01-05");
    let p = again[0].result.as_ref().unwrap();
    assert!(p.to_string_lossy().contains("(2)"), "{}", p.display());
    assert_eq!(std::fs::read_dir(&dest).unwrap().count(), 3, "la copia fallida no deja archivo");
}

#[test]
fn zip_backup_of_several_projects_roundtrips() {
    use neodapus_app::library::{backup_many_zip, extract_zip, restore_zip, zip_backup_path};
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("obra.neodapus");
    let sub = dir.path().join("otra");
    std::fs::create_dir(&sub).unwrap();
    // Dos obras con el mismo nombre de archivo en carpetas distintas.
    let b = sub.join("obra.neodapus");
    let bad = dir.path().join("dañada.neodapus");
    let doc_a = rich_document();
    let mut doc_b = demo_document();
    doc_b.info.name = "Otra obra".into();
    SqliteStore.save(&a, &doc_a).unwrap();
    SqliteStore.save(&b, &doc_b).unwrap();
    std::fs::write(&bad, b"no es sqlite").unwrap();

    let dest = dir.path().join("respaldos");
    std::fs::create_dir(&dest).unwrap();
    let zip = zip_backup_path(&dest, "2027-01-05 1030");
    let r = backup_many_zip(&SqliteStore, &[a.clone(), b.clone(), bad.clone()], &zip);
    assert_eq!(r.zip.as_deref(), Some(zip.as_path()));
    assert_eq!(r.outcomes.iter().filter(|o| o.result.is_ok()).count(), 2);
    assert!(r.outcomes[2].result.is_err(), "la obra dañada se reporta");
    assert_eq!(std::fs::read_dir(&dest).unwrap().count(), 1, "solo queda el .zip; las carpetas temporales se borran");
    // El mismo nombre no se sobrescribe.
    assert_ne!(zip_backup_path(&dest, "2027-01-05 1030"), zip);

    // Restaurar: las dos obras vuelven idénticas, sin chocar de nombre.
    let back = dir.path().join("restauradas");
    std::fs::create_dir(&back).unwrap();
    let restored = restore_zip(&SqliteStore, &zip, &back).unwrap();
    assert_eq!(restored.len(), 2);
    let docs: Vec<_> = restored.iter().map(|o| SqliteStore.load(o.result.as_ref().unwrap()).unwrap()).collect();
    assert!(docs.contains(&doc_a) && docs.contains(&doc_b));
    // Restaurar otra vez en la misma carpeta no sobrescribe.
    assert_eq!(restore_zip(&SqliteStore, &zip, &back).unwrap().len(), 2);
    assert_eq!(std::fs::read_dir(&back).unwrap().count(), 4);

    // Un .zip ajeno o dañado da un error claro.
    let junk = dir.path().join("x.zip");
    std::fs::write(&junk, b"PK no es zip").unwrap();
    assert!(extract_zip(&junk, &back).unwrap_err().contains("dañado"));
}

#[test]
fn zip_entries_cannot_escape_the_destination() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("a.neodapus");
    SqliteStore.save(&src, &demo_document()).unwrap();
    let bytes = std::fs::read(&src).unwrap();
    let zip_path = dir.path().join("malicioso.zip");
    let mut z = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
    let o = zip::write::SimpleFileOptions::default();
    for name in ["../../fuera.neodapus", "carpeta/dentro.neodapus", "léeme.txt"] {
        z.start_file(name, o).unwrap();
        z.write_all(&bytes).unwrap();
    }
    z.finish().unwrap();
    let dest = dir.path().join("destino");
    std::fs::create_dir(&dest).unwrap();
    let out = neodapus_app::library::extract_zip(&zip_path, &dest).unwrap();
    let names: Vec<String> = out.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, vec!["fuera.neodapus".to_string(), "dentro.neodapus".to_string()]);
    assert!(out.iter().all(|p| p.parent() == Some(dest.as_path())));
    assert!(!dir.path().join("fuera.neodapus").exists());
}

#[test]
fn group_quantities_roundtrip_and_bad_flag_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("agrupadores.neodapus");
    let doc = rich_document();
    SqliteStore.save(&path, &doc).unwrap();
    let back = reload(&path);
    let first = back.budget.roots()[0];
    let g = back.budget.get(first).unwrap();
    assert!(back.info.rounding.group_quantities);
    assert_eq!((g.unit.as_str(), g.quantity.0), ("lote", dec!(2)));
    assert!(back.versions.all()[0].rounding.group_quantities, "la versión guarda su parámetro");
    for sql in ["UPDATE project SET group_quantities = 7", "UPDATE budget_version SET group_quantities = -1"] {
        SqliteStore.save(&path, &doc).unwrap();
        Connection::open(&path).unwrap().execute(sql, []).unwrap();
        let err = SqliteStore.load(&path).unwrap_err();
        assert!(err.0.contains("cantidad en agrupadores"), "{sql}: {err}");
    }
}
