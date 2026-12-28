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
pub(crate) fn rich_document() -> ProjectDocument {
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
    // Otro agrupador con cero explícito (los demás quedan sin capturar).
    let second = doc.budget.roots()[1];
    doc.budget.set_field(second, NodeField::Quantity, NodeValue::Quantity(Quantity::ZERO)).unwrap();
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
    assert_eq!(v, crate::migrations::latest_version(neodapus_domain::FileKind::Project));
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
    // La cantidad de un agrupador (cero explícito ↔ sin capturar) también se
    // guarda de forma incremental.
    let g = s.doc().budget.roots()[1];
    for value in [NodeValue::GroupQuantity(None), NodeValue::Quantity(Quantity::ZERO)] {
        s.execute(Command::SetField { id: g, field: NodeField::Quantity, value }).unwrap();
        s.save(&SqliteStore).unwrap();
        assert!(s.last_save().unwrap().incremental);
        assert_eq!(s.last_save().unwrap().rows_written, 1);
        assert_eq!(&reload(&path), s.doc());
    }
}

/// Hasta M1.1 el archivo cambiado por otra sesión se reescribía completo. Desde
/// la decisión de Antonio del 23/12/2026 (D-061), el guardado se rechaza.
#[test]
fn foreign_change_is_a_conflict() {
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
    let e = mine.save(&SqliteStore).unwrap_err().to_string();
    assert!(e.contains("otra sesión modificó este archivo"), "{e}");
    assert!(mine.is_dirty(), "conserva lo suyo sin guardar");
    assert_eq!(&reload(&path), other.doc(), "el archivo conserva lo de la otra sesión");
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
        let cmd = match rng.pick(11) {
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
            // Cantidad de agrupador: sin capturar, cero explícito o un valor.
            10 if !groups.is_empty() => Command::SetField {
                id: groups[rng.pick(groups.len())],
                field: NodeField::Quantity,
                value: match rng.pick(3) {
                    0 => NodeValue::GroupQuantity(None),
                    1 => NodeValue::Quantity(Quantity::ZERO),
                    _ => NodeValue::Quantity(Quantity(rust_decimal::Decimal::from(1 + rng.pick(9)))),
                },
            },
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
            assert_eq!(back.catalog, d.catalog, "recursos paso {step}");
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
    // Desde D-061 tampoco se reescribe: para la sesión, en su lugar hay otra obra.
    let e = SqliteStore.save_changes(&b, Some(&base), &rich_document()).unwrap_err().0;
    assert!(e.contains("otra sesión modificó este archivo"), "{e}");
    assert_eq!(reload(&b), demo_document());
    // Sin base (el usuario eligió sustituirlo) se escribe completo.
    let r = SqliteStore.save_changes(&b, None, &rich_document()).unwrap();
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

// ------------------------------------------------ respaldo .zip (D-044)

/// Contenido de una carpeta: nombre → bytes (incluye ocultos, como las
/// carpetas temporales que no deben quedar).
fn listing(dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| {
            let p = e.path();
            let bytes = if p.is_file() { std::fs::read(&p).unwrap() } else { b"<carpeta>".to_vec() };
            (e.file_name().to_string_lossy().into_owned(), bytes)
        })
        .collect()
}

fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
    use std::io::Write;
    let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let o = zip::write::SimpleFileOptions::default();
    for (name, bytes) in entries {
        z.start_file(*name, o).unwrap();
        z.write_all(bytes).unwrap();
    }
    z.finish().unwrap();
}

/// Carpeta de prueba con dos obras válidas de igual nombre en carpetas
/// distintas, y una dañada.
struct ZipCase {
    dir: tempfile::TempDir,
    a: std::path::PathBuf,
    b: std::path::PathBuf,
    bad: std::path::PathBuf,
    doc_a: ProjectDocument,
    doc_b: ProjectDocument,
}

fn zip_case() -> ZipCase {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("obra.neodapus");
    let sub = dir.path().join("otra");
    std::fs::create_dir(&sub).unwrap();
    let b = sub.join("Obra.neodapus");
    let bad = dir.path().join("dañada.neodapus");
    let doc_a = rich_document();
    let mut doc_b = demo_document();
    doc_b.info.name = "Otra obra".into();
    SqliteStore.save(&a, &doc_a).unwrap();
    SqliteStore.save(&b, &doc_b).unwrap();
    std::fs::write(&bad, b"no es sqlite").unwrap();
    ZipCase { dir, a, b, bad, doc_a, doc_b }
}

fn new_dir(base: &Path, name: &str) -> std::path::PathBuf {
    let d = base.join(name);
    std::fs::create_dir(&d).unwrap();
    d
}

#[test]
fn zip_backup_of_several_projects_and_same_names_in_other_folders() {
    use neodapus_app::library::{backup_many_zip, restore_zip, zip_backup_path};
    let c = zip_case();
    let dest = new_dir(c.dir.path(), "respaldos");
    let zip = zip_backup_path(&dest, "2027-01-05 1030");
    let r = backup_many_zip(&SqliteStore, &[c.a.clone(), c.b.clone(), c.bad.clone()], &zip);
    assert_eq!(r.zip.as_deref(), Some(zip.as_path()));
    // «obra» y «Obra» chocan en Windows: la segunda se llama «(2)».
    let names: Vec<String> =
        r.outcomes.iter().filter_map(|o| o.result.as_ref().ok()).map(|p| p.display().to_string()).collect();
    assert_eq!(names, vec!["obra.neodapus".to_string(), "Obra (2).neodapus".to_string()]);
    assert!(r.outcomes[2].result.is_err(), "la obra dañada se reporta");
    assert_eq!(listing(&dest).len(), 1, "solo queda el .zip; las carpetas temporales se borran");
    assert_ne!(zip_backup_path(&dest, "2027-01-05 1030"), zip, "el mismo nombre no se sobrescribe");

    // Restaurar varias obras: vuelven idénticas.
    let back = new_dir(c.dir.path(), "restauradas");
    let restored = restore_zip(&SqliteStore, &zip, &back).unwrap();
    let docs: Vec<_> = restored.iter().map(|o| SqliteStore.load(o.result.as_ref().unwrap()).unwrap()).collect();
    assert_eq!(docs.len(), 2);
    assert!(docs.contains(&c.doc_a) && docs.contains(&c.doc_b));
    let first = listing(&back);
    // Restaurar dos veces no sobrescribe: llegan con «(2)» y lo anterior no cambia.
    let again = restore_zip(&SqliteStore, &zip, &back).unwrap();
    let after = listing(&back);
    assert_eq!(after.len(), 4, "{:?}", after.keys().collect::<Vec<_>>());
    for (name, bytes) in &first {
        assert_eq!(after.get(name), Some(bytes), "«{name}» no cambió");
    }
    // Los nombres nuevos son otros (en Windows «obra (2)» choca con «Obra (2)»
    // y queda «obra (3)»; lo que importa es que nada se reemplace).
    for o in &again {
        let name = o.result.as_ref().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        assert!(!first.contains_key(&name), "«{name}» ya existía");
        assert!(name.contains('('), "«{name}» lleva número");
    }
}

#[test]
fn zip_restore_into_a_folder_with_files_keeps_them() {
    use neodapus_app::library::{backup_many_zip, restore_zip};
    let c = zip_case();
    let zip = c.dir.path().join("r.zip");
    backup_many_zip(&SqliteStore, std::slice::from_ref(&c.a), &zip);
    let back = new_dir(c.dir.path(), "con archivos");
    std::fs::write(back.join("obra.neodapus"), b"mi archivo").unwrap();
    std::fs::write(back.join("notas.txt"), b"notas").unwrap();
    let r = restore_zip(&SqliteStore, &zip, &back).unwrap();
    assert_eq!(r[0].result.as_ref().unwrap(), &back.join("obra (2).neodapus"));
    assert_eq!(std::fs::read(back.join("obra.neodapus")).unwrap(), b"mi archivo");
    assert_eq!(std::fs::read(back.join("notas.txt")).unwrap(), b"notas");
    assert_eq!(listing(&back).len(), 3);
}

#[test]
fn zip_restore_rejects_bad_archives_without_leaving_files() {
    use neodapus_app::library::{ZipLimits, check_entry_name, restore_zip, restore_zip_with};
    let c = zip_case();
    let good = std::fs::read(&c.a).unwrap();
    let back = new_dir(c.dir.path(), "destino");
    std::fs::write(back.join("previo.txt"), b"x").unwrap();
    let before = listing(&back);
    let outside = listing(c.dir.path());
    type Case<'a> = (&'a str, Vec<(&'a str, &'a [u8])>, &'a str);
    let cases: Vec<Case> = vec![
        ("ruta relativa", vec![("ok.neodapus", &good), ("../../fuera.neodapus", &good)], "ruta"),
        ("carpeta", vec![("carpeta/dentro.neodapus", &good)], "ruta"),
        ("separador de Windows", vec![("..\\..\\fuera.neodapus", &good)], "ruta"),
        ("unidad de Windows", vec![("C:fuera.neodapus", &good)], "caracteres"),
        ("otro tipo de archivo", vec![("ok.neodapus", &good), ("léeme.txt", b"hola")], "no es una obra"),
        ("repetida", vec![("Obra.neodapus", &good), ("obra.NEODAPUS", &good)], "repetida"),
        // Error en una entrada posterior: la primera ya se había extraído.
        ("obra inválida al final", vec![("ok.neodapus", &good), ("mala.neodapus", b"no es sqlite")], "no abre"),
    ];
    for (what, entries, text) in cases {
        let zip = c.dir.path().join(format!("{what}.zip"));
        make_zip(&zip, &entries);
        let err = restore_zip(&SqliteStore, &zip, &back).unwrap_err();
        assert!(err.contains(text), "{what}: {err}");
        assert_eq!(listing(&back), before, "{what}: el destino queda como estaba");
        std::fs::remove_file(&zip).unwrap();
        assert_eq!(listing(c.dir.path()), outside, "{what}: nada se escribe fuera");
    }
    // Archivo que no es .zip, o .zip cortado.
    let junk = c.dir.path().join("x.zip");
    std::fs::write(&junk, b"PK no es zip").unwrap();
    assert!(restore_zip(&SqliteStore, &junk, &back).unwrap_err().contains("dañado"));
    make_zip(&junk, &[("ok.neodapus", &good)]);
    let bytes = std::fs::read(&junk).unwrap();
    std::fs::write(&junk, &bytes[..bytes.len() / 2]).unwrap();
    assert!(restore_zip(&SqliteStore, &junk, &back).unwrap_err().contains("dañad"));
    // Datos alterados dentro del .zip (el CRC no coincide).
    let mut z = bytes.clone();
    let pos = z.windows(11).position(|w| w == b"ok.neodapus").unwrap() + 11 + 40;
    z[pos] ^= 0xFF;
    std::fs::write(&junk, &z).unwrap();
    assert!(restore_zip(&SqliteStore, &junk, &back).is_err());
    assert_eq!(listing(&back), before);
    // Entrada demasiado grande (se cuentan los bytes reales).
    make_zip(&junk, &[("ok.neodapus", &good)]);
    let small = ZipLimits { entry_bytes: good.len() as u64 - 1, ..ZipLimits::default() };
    assert!(
        restore_zip_with(&SqliteStore, &junk, &back, small, &Default::default())
            .unwrap_err()
            .contains("demasiado grande")
    );
    let total = ZipLimits { total_bytes: good.len() as u64 + 10, ..ZipLimits::default() };
    make_zip(&junk, &[("a.neodapus", &good), ("b.neodapus", &good)]);
    assert!(restore_zip_with(&SqliteStore, &junk, &back, total, &Default::default()).unwrap_err().contains("suman"));
    let few = ZipLimits { entries: 1, ..ZipLimits::default() };
    assert!(restore_zip_with(&SqliteStore, &junk, &back, few, &Default::default()).unwrap_err().contains("más de 1"));
    assert_eq!(listing(&back), before);
    // El contrato de nombres, entrada por entrada.
    for ok in ["obra.neodapus", "Construcción 2027 (2).neodapus", ".oculta.NEODAPUS"] {
        assert!(check_entry_name(ok).is_ok(), "{ok}");
    }
    for bad in
        ["", "..", "a/b.neodapus", "a\\b.neodapus", "C:\\x.neodapus", "x.neodapus.txt", ".neodapus", "x?.neodapus"]
    {
        assert!(check_entry_name(bad).is_err(), "{bad}");
    }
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
    assert_eq!((g.unit.as_str(), g.group_quantity), ("lote", Some(Quantity(dec!(2)))));
    // Los tres estados vuelven igual, en el presupuesto y en las versiones.
    let states = |b: &neodapus_domain::Budget| -> Vec<Option<Quantity>> {
        b.roots().iter().map(|id| b.get(*id).unwrap().group_quantity).collect()
    };
    let expected = states(&doc.budget);
    assert_eq!(&expected[..2], &[Some(Quantity(dec!(2))), Some(Quantity::ZERO)]);
    assert!(expected[2..].iter().all(Option::is_none));
    assert_eq!(states(&back.budget), expected);
    for v in back.versions.all() {
        assert_eq!(states(&v.budget), expected, "versión «{}»", v.name);
    }
    assert!(back.versions.all()[0].rounding.group_quantities, "la versión guarda su parámetro");
    let cost = |d: &ProjectDocument| neodapus_calc::BudgetTotals::compute(&d.budget, &d.info.rounding).direct_cost;
    assert_eq!(cost(&back), cost(&doc));
    // Marca inválida, o un estado inconsistente, es un error al abrir.
    for (sql, text) in [
        ("UPDATE budget_node SET quantity_set = 2 WHERE kind = 'agrupador'", "cantidad capturada"),
        ("UPDATE budget_node SET quantity_set = 1 WHERE kind = 'concepto'", "marca de cantidad de agrupador"),
        ("UPDATE budget_node SET quantity = '5', quantity_set = 0 WHERE kind = 'agrupador'", "sin marca"),
        ("UPDATE version_node SET quantity_set = 3 WHERE kind = 'agrupador'", "cantidad capturada"),
    ] {
        SqliteStore.save(&path, &doc).unwrap();
        Connection::open(&path).unwrap().execute(sql, []).unwrap();
        let err = SqliteStore.load(&path).unwrap_err();
        assert!(err.0.contains(text), "{sql}: {err}");
    }
    for sql in ["UPDATE project SET group_quantities = 7", "UPDATE budget_version SET group_quantities = -1"] {
        SqliteStore.save(&path, &doc).unwrap();
        Connection::open(&path).unwrap().execute(sql, []).unwrap();
        let err = SqliteStore.load(&path).unwrap_err();
        assert!(err.0.contains("cantidad en agrupadores"), "{sql}: {err}");
    }
}

/// Un archivo de esquema 3 (antes de distinguir cero de «sin capturar») se
/// abre con el mismo costo directo: 0 queda como «sin capturar» y lo demás
/// como capturado.
#[test]
fn schema_3_files_keep_their_direct_cost() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("esquema3.neodapus");
    let mut doc = rich_document();
    // En el esquema 3 no existía el cero explícito: se quita del documento.
    let second = doc.budget.roots()[1];
    doc.budget.set_field(second, NodeField::Quantity, NodeValue::GroupQuantity(None)).unwrap();
    // Como lo dejaba la versión anterior: sin la columna y con user_version 3.
    let current = dir.path().join("actual.neodapus");
    SqliteStore.save(&current, &doc).unwrap();
    crate::testkit::write_as_schema(&current, &path, 3);
    let back = reload(&path);
    let cost = |d: &ProjectDocument| neodapus_calc::BudgetTotals::compute(&d.budget, &d.info.rounding).direct_cost;
    assert_eq!(cost(&back), cost(&doc), "la migración no cambia el costo directo");
    let first = back.budget.roots()[0];
    assert_eq!(back.budget.get(first).unwrap().group_quantity, Some(Quantity(dec!(2))));
    assert!(back.budget.roots()[1..].iter().all(|id| back.budget.get(*id).unwrap().group_quantity.is_none()));
    for v in back.versions.all() {
        assert_eq!(v.budget.get(first).unwrap().group_quantity, Some(Quantity(dec!(2))));
        assert_eq!(neodapus_calc::BudgetTotals::compute(&v.budget, &v.rounding).direct_cost, cost(&doc));
    }
    // Abrir es de solo lectura: el archivo sigue en el esquema 3 hasta guardar.
    let v: i32 = Connection::open(&path).unwrap().query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(v, 3);
    SqliteStore.save(&path, &back).unwrap();
    assert_eq!(reload(&path).budget, back.budget);
}
