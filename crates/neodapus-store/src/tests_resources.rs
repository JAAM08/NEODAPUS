//! Alta, edición, estados y eliminación de recursos en el archivo
//! (`docs/DISEÑO_M1.2.md` §10, M1.2.3): cada criterio con una obra de verdad,
//! guardando, cerrando y volviendo a abrir.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::NaiveDate;
use neodapus_app::resources::{CellField, Removal, ResourceForm, removal_plan, resource_issues, set_active, set_cell};
use neodapus_app::usage::{ResourceUse, SimulatedUsage, UseSite};
use neodapus_app::{AppError, Command, ProjectStore, Session};
use neodapus_domain::*;

use crate::SqliteStore;
use crate::testkit::*;
use crate::tests_in_place::check_file;
use crate::tests_migration::fixture;
use ResourceKind as K;

fn today() -> NaiveDate {
    day(22)
}

/// Obra nueva ya guardada.
fn new_file() -> (tempfile::TempDir, PathBuf, Session) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obra.neodapus");
    let mut d = project(Catalog::default());
    d.catalog.currencies.foreign = Some(Currency::described("USD", "0.05".parse().unwrap()));
    let mut s = Session::from_document(d, None);
    s.save_as(&SqliteStore, &path).unwrap();
    (dir, path, s)
}

/// Guarda, comprueba el archivo contra la sesión y lo vuelve a abrir.
fn reopen(s: &mut Session, path: &Path) -> Session {
    s.save(&SqliteStore).unwrap();
    check_file(path, s.doc());
    let r = Session::open(&SqliteStore, path).unwrap();
    assert_eq!(r.doc(), s.doc());
    assert!(!r.is_dirty() && r.notices().is_empty(), "{:?}", r.notices());
    r
}

fn form(kind: K, subkind: Option<ResourceSubkind>, code: &str) -> ResourceForm {
    let mut f = ResourceForm::for_new(kind, today());
    (f.code, f.description, f.unit, f.national) = (code.into(), format!("Recurso {code}"), "pza".into(), "10".into());
    f.subkind = subkind;
    f
}

fn material(code: &str) -> ResourceForm {
    form(K::Material, None, code)
}

fn accept(s: &mut Session, f: &ResourceForm) -> Result<ResourceId, String> {
    let c = f.command(&s.doc().catalog, at(3), today()).map_err(|p| format!("{p:?}"))?;
    let c = c.ok_or("sin cambios")?;
    s.execute(c).map(|e| e.resources[0]).map_err(|e| e.to_string())
}

fn cell(s: &mut Session, id: ResourceId, field: CellField, text: &str) -> Result<(), String> {
    let c = set_cell(&s.doc().catalog, id, field, text, at(4), today()).map_err(|e| e.to_string())?;
    s.execute(c.ok_or("sin cambios")?).map(done).map_err(|e| e.to_string())
}

/// El resultado de una operación que la prueba no necesita.
fn done<T>(_: T) {}

fn get(s: &Session, id: ResourceId) -> Option<&Resource> {
    s.doc().catalog.resources.get(id)
}

fn remove(s: &mut Session, ids: &[ResourceId]) -> Vec<Removal> {
    let plan = removal_plan(s.doc(), s.usage(), ids);
    if let Some(c) = plan.command(false, at(5)) {
        s.execute(c).unwrap();
    }
    plan.items.into_iter().map(|i| i.outcome).collect()
}

/// Llena todos los datos que tiene la ficha de esa naturaleza.
fn fill(f: &mut ResourceForm, n: usize) {
    let t = |s: &str| format!("{s} {n}");
    (f.user_code, f.national, f.foreign) = (t("ALT"), format!("{n}.250"), format!("0.{n}"));
    (f.date, f.price_date) = (format!("{:02}/11/2026", n % 28 + 1), format!("{:02}/12/2026", n % 28 + 1));
    f.formulas = [format!("costo * {n}"), format!("costo_nacional + costo * indice4 * {n}")];
    f.indices = [1, 2, 3, 4, 5, 6].map(|i| format!("{i}.{n}"));
    (f.weight, f.inegi, f.specs) = (format!("{n}.5"), t("INEGI"), format!("Línea 1\nLínea {n}"));
    match f.kind() {
        K::Material => (f.brand, f.country, f.provenance) = (t("Marca"), t("México"), Some(Provenance::Foreign)),
        K::Labor => f.imss_class = t("V"),
        K::Equipment => {
            (f.brand, f.country, f.model, f.plates) = (t("Marca"), t("Japón"), t("Modelo"), t("Placas"));
            (f.serial, f.capacity, f.useful_life, f.hours_used) = (t("Serie"), t("1 m³"), n.to_string(), "0".into());
            f.owner = t("Rentas");
            (f.ownership, f.provenance) = (Some(Ownership::RentToOwn), Some(Provenance::National));
        }
        K::Subcontract => f.scope = format!("Alcance\n{n}"),
        _ => {}
    }
}

fn kinds_and_subkinds() -> Vec<(K, Option<ResourceSubkind>)> {
    let mut out: Vec<_> = ResourceSubkind::ALL.map(|s| (s.kind(), Some(s))).to_vec();
    out.extend(K::ALL.into_iter().filter(|k| !matches!(k, K::Equipment | K::Subcontract)).map(|k| (k, None)));
    out
}

#[test]
fn every_kind_and_subkind_is_created_edited_and_removed_and_stays_after_reopening() {
    let (_dir, path, mut s) = new_file();
    let mut ids = Vec::new();
    for (i, (kind, subkind)) in kinds_and_subkinds().into_iter().enumerate() {
        ids.push(accept(&mut s, &form(kind, subkind, &format!("R{i}"))).unwrap());
    }
    assert_eq!(ids.len(), 16);
    s = reopen(&mut s, &path);
    // Editar todos los datos de cada una.
    let expected: Vec<ResourceForm> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let mut f = ResourceForm::for_edit(get(&s, *id).unwrap());
            fill(&mut f, i + 1);
            accept(&mut s, &f).unwrap();
            f
        })
        .collect();
    s = reopen(&mut s, &path);
    for (id, f) in ids.iter().zip(&expected) {
        let r = get(&s, *id).unwrap();
        // Lo que se lee del archivo es lo que se escribió en la ficha.
        assert_eq!(f.read(today()).0, Resource { updated: f.read(today()).0.updated, ..r.clone() }, "{}", r.code);
        assert_eq!(s.doc().catalog.prices.of(*id).unwrap().records().len(), 2);
    }
    // Una copia sin historial de cada una sí se elimina.
    let mut free = Vec::new();
    for (i, (kind, subkind)) in kinds_and_subkinds().into_iter().enumerate() {
        let mut f = form(kind, subkind, &format!("L{i}"));
        fill(&mut f, i + 1);
        free.push(accept(&mut s, &f).unwrap());
    }
    s = reopen(&mut s, &path);
    let before = s.doc().catalog.resources.clone();
    assert!(remove(&mut s, &free).iter().all(|r| *r == Removal::Delete));
    let mut after = reopen(&mut s, &path);
    assert_eq!(after.doc().catalog.resources.len(), ids.len());
    // Con cambio de precio, se desactivan.
    assert!(remove(&mut after, &ids).iter().all(|r| *r == Removal::Deactivate(vec![RelatedInfo::PriceHistory])));
    let after = reopen(&mut after, &path);
    assert!(after.doc().catalog.resources.all().iter().all(|r| r.status == ResourceStatus::Inactive));
    // Deshacer la eliminación después de guardar: mismo id y uid, su historial con
    // registros nuevos.
    s.undo().unwrap();
    assert_eq!(s.doc().catalog.resources, before);
    for id in &free {
        let [h] = s.doc().catalog.prices.of(*id).unwrap().records() else { panic!("un registro inicial") };
        assert_eq!((h.origin, h.note.as_str()), (PriceChange::Created, "restaurado"));
    }
    s.save_as(&SqliteStore, &path.with_extension("otra.neodapus")).unwrap();
    check_file(&path.with_extension("otra.neodapus"), s.doc());
}

#[test]
fn the_same_code_lives_once_in_each_kind() {
    let (_dir, path, mut s) = new_file();
    let mat = accept(&mut s, &material("001")).unwrap();
    accept(&mut s, &form(K::Labor, None, "001")).unwrap();
    accept(&mut s, &form(K::Equipment, Some(ResourceSubkind::EquipmentRental), "001")).unwrap();
    let accent = accept(&mut s, &material("Ácido")).unwrap();
    let other = accept(&mut s, &material("002")).unwrap();
    s = reopen(&mut s, &path);
    let before = s.doc().clone();
    for code in ["001", " 001 ", "\u{A0}001", "acido", "ÁCIDO", "Acído"] {
        assert!(accept(&mut s, &material(code)).is_err(), "alta {code:?}");
        let mut f = ResourceForm::for_edit(get(&s, other).unwrap());
        f.code = code.into();
        assert!(accept(&mut s, &f).is_err(), "ficha {code:?}");
        assert!(cell(&mut s, other, CellField::Code, code).is_err(), "celda {code:?}");
        // Y el comando solo, sin pasar por ninguna pantalla.
        let raw = Resource { code: code.into(), ..get(&s, other).unwrap().clone() };
        let c = Command::SetResource { resource: Box::new(raw), at: at(1), origin: PriceChange::Captured };
        assert!(s.execute(c).is_err(), "comando {code:?}");
        let new = Resource { code: code.into(), ..res(99, K::Material, "x") };
        assert!(s.execute(Command::AddResource { resource: Box::new(new), at: at(1) }).is_err(), "{code:?}");
    }
    assert_eq!(s.doc(), &before);
    // Inactivo, su clave sigue ocupada.
    s.execute(set_active(&s.doc().catalog, &[mat, accent], false, at(6)).unwrap()).unwrap();
    s = reopen(&mut s, &path);
    assert!(accept(&mut s, &material("001")).is_err() && accept(&mut s, &material("acido")).is_err());
}

#[test]
fn files_with_inherited_repetitions_do_not_accept_another_one() {
    for version in 1..=4 {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = fixture(dir.path(), version);
        let mut s = Session::open(&SqliteStore, &path).unwrap();
        let id = ResourceId;
        // Materiales: 22 «001», 23 « 001 » y 24 «001»; 25 «Ácido» y 26 «acido».
        for saved in [false, true] {
            let before = s.doc().clone();
            for code in ["001", " 001 ", "ACIDO", "ácido"] {
                assert!(accept(&mut s, &material(code)).is_err(), "esquema {version}: alta {code}");
                assert!(cell(&mut s, id(1), CellField::Code, code).is_err(), "esquema {version}: celda {code}");
                let mut f = ResourceForm::for_edit(get(&s, id(1)).unwrap());
                f.code = code.into();
                assert!(accept(&mut s, &f).is_err(), "esquema {version}: ficha {code}");
            }
            let c = |to| Command::ConvertResource { id: id(27), kind: to, subkind: None, at: at(1) };
            assert!(s.execute(c(K::Material)).is_err(), "esquema {version}: conversión");
            assert_eq!(s.doc(), &before);
            if saved {
                break;
            }
            // Los heredados se editan sin tocar su clave, y siguen marcados.
            cell(&mut s, id(23), CellField::Description, "Editado").unwrap();
            cell(&mut s, id(22), CellField::National, "99.5").unwrap();
            s.save(&SqliteStore).unwrap();
            check_file(&path, s.doc());
            s = Session::open(&SqliteStore, &path).unwrap();
            assert_eq!(s.doc().catalog.resources.legacy_duplicates().len(), 3);
        }
        // Lo que venía mal se avisa y no impide editar lo demás.
        let texts: Vec<_> = resource_issues(&s.doc().catalog).into_iter().map(|i| i.message).collect();
        // Sin clave, sin unidad, «%mo» con costo, y equipo y trabajos sin subtipo.
        assert_eq!(texts.len(), 5, "{texts:?}");
        cell(&mut s, id(30), CellField::Description, "Todavía sin clave").unwrap();
        cell(&mut s, id(30), CellField::Code, "YA-TIENE").unwrap();
        let mut f = ResourceForm::for_edit(get(&s, id(13)).unwrap());
        (f.unit, f.national) = ("(%)mo".into(), String::new());
        accept(&mut s, &f).unwrap();
        // Corregir los repetidos, uno renombrado, otro convertido y otro eliminado.
        cell(&mut s, id(23), CellField::Code, "001-B").unwrap();
        let c = Command::ConvertResource { id: id(24), kind: K::Tool, subkind: None, at: at(2) };
        s.execute(c).unwrap();
        assert_eq!(remove(&mut s, &[id(26)]), [Removal::Delete]);
        assert!(s.doc().catalog.resources.legacy_duplicates().is_empty());
        // Sin guardar, todo regresa: las marcas también.
        for _ in 0..3 {
            s.undo().unwrap();
        }
        assert_eq!(s.doc().catalog.resources.legacy_duplicates().len(), 3);
        for _ in 0..3 {
            s.redo().unwrap();
        }
        s = reopen(&mut s, &path);
        assert!(s.doc().catalog.resources.duplicate_groups().is_empty());
    }
}

#[test]
fn a_removal_that_the_file_protects_deactivates_and_a_use_blocks_it() {
    let (_dir, path, mut s) = new_file();
    let ids = ["LIBRE", "PRECIO", "COTIZADO", "ADJUNTO", "USADO"].map(|c| accept(&mut s, &material(c)).unwrap());
    cell(&mut s, ids[1], CellField::National, "11").unwrap();
    // Cotizaciones y adjuntos: sus pantallas son de otras entregas.
    let mut d = s.doc().clone();
    let c = &mut d.catalog;
    let supplier = c.suppliers.add(Supplier::new("Proveedor")).unwrap();
    let rich = rich_catalog(FileKind::Project);
    let quote = Quote { id: 0, supplier, ..rich.quotes.all()[0].clone() };
    let quote = c.quotes.add(quote).unwrap();
    c.quote_lines.add(QuoteLine { id: 0, quote, resource: ids[2], ..rich.quote_lines.all()[0].clone() }).unwrap();
    c.attachments.add(attachment(AttachmentOwner::Resource(ids[3]), "ficha.pdf", vec![1, 2, 3])).unwrap();
    let mut s = Session::from_document(d, None);
    s.save_as(&SqliteStore, &path).unwrap();
    let mut s = reopen(&mut s, &path);
    let uses = vec![ResourceUse::at(UseSite::MatrixComponent { matrix: ids[0] })];
    let usage = Arc::new(SimulatedUsage([(ids[4], uses.clone())].into()));
    s.set_usage(usage.clone());
    let info = |i| Removal::Deactivate(vec![i]);
    assert_eq!(
        remove(&mut s, &ids),
        [
            Removal::Delete,
            info(RelatedInfo::PriceHistory),
            info(RelatedInfo::Quotes),
            info(RelatedInfo::Attachments),
            Removal::Blocked(uses),
        ]
    );
    let mut s = reopen(&mut s, &path);
    let state = |s: &Session| ids.map(|i| get(s, i).map(|r| r.status));
    let off = Some(ResourceStatus::Inactive);
    assert_eq!(state(&s), [None, off, off, off, Some(ResourceStatus::Active)]);
    let c = &s.doc().catalog;
    assert_eq!((c.quote_lines.len(), c.attachments.len()), (1, 1), "su información se conserva");
    // El que está en uso ofrece desactivar.
    s.set_usage(usage);
    let plan = removal_plan(s.doc(), s.usage(), &ids[4..]);
    assert_eq!(plan.command(false, at(1)), None);
    s.execute(plan.command(true, at(1)).unwrap()).unwrap();
    let mut s = reopen(&mut s, &path);
    assert_eq!(state(&s)[4], off);
    // Reactivar.
    s.execute(set_active(&s.doc().catalog, &ids[1..], true, at(7)).unwrap()).unwrap();
    let s = reopen(&mut s, &path);
    assert_eq!(state(&s)[1..], [Some(ResourceStatus::Active); 4]);
}

#[test]
fn undo_works_the_same_before_and_after_saving_and_the_file_keeps_what_happened() {
    let (_dir, path, mut s) = new_file();
    let id = accept(&mut s, &material("A")).unwrap();
    s = reopen(&mut s, &path);
    let first = get(&s, id).unwrap().clone();
    // Precio: después de guardar, deshacer agrega un registro.
    cell(&mut s, id, CellField::National, "20").unwrap();
    s.save(&SqliteStore).unwrap();
    s.undo().unwrap();
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    let origins: Vec<_> = s.doc().catalog.prices.of(id).unwrap().records().iter().map(|r| r.origin).collect();
    assert_eq!(origins, [PriceChange::Created, PriceChange::Captured, PriceChange::Undo]);
    assert_eq!(get(&s, id), Some(&first));
    s.redo().unwrap();
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    assert_eq!(get(&s, id).unwrap().national_cost(), money("20"));
    // Conversión, guardada, deshecha y guardada.
    let b = accept(&mut s, &material("B")).unwrap();
    s.save(&SqliteStore).unwrap();
    let before = get(&s, b).unwrap().clone();
    s.execute(Command::ConvertResource { id: b, kind: K::Tool, subkind: None, at: at(8) }).unwrap();
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    s.undo().unwrap();
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    assert_eq!(get(&s, b), Some(&before));
    // Deshacer el alta: B no tiene historial y se quita; A sí tiene y queda inactivo.
    s.undo().unwrap();
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
    assert_eq!(get(&s, b), None);
    let (_dir2, path2, mut s) = new_file();
    let id = accept(&mut s, &material("A")).unwrap();
    cell(&mut s, id, CellField::National, "20").unwrap();
    s.save(&SqliteStore).unwrap();
    s.undo().unwrap();
    let (_, effect) = s.undo().unwrap();
    assert!(effect.notices[0].contains("quedó inactivo") && effect.notices[0].contains("historial"), "{effect:?}");
    assert_eq!(get(&s, id).unwrap().status, ResourceStatus::Inactive);
    let _ = reopen(&mut s, &path2);
    s.redo().unwrap();
    assert_eq!(get(&s, id).unwrap().status, ResourceStatus::Active);
    let _ = reopen(&mut s, &path2);
}

/// Compatibilidad con archivos heredados (D‑093): un 0.00 de una obra anterior se queda
/// como estaba al abrir, editar otros datos, guardar y reabrir. No pasa a vacío.
#[test]
fn an_inherited_zero_cost_stays_a_zero_when_opening_editing_and_saving() {
    let zeros = |s: &Session, when: &str| {
        for r in s.doc().catalog.resources.all() {
            let price = r.price.unwrap_or_else(|| panic!("{when}: {} se quedó sin costo", r.code));
            assert_eq!((price.national, price.foreign), (Some(Money::ZERO), None), "{when}: {}", r.code);
            let [h] = s.doc().catalog.prices.of(r.id).unwrap().records() else { panic!("{when}: {}", r.code) };
            assert_eq!((h.origin, h.captured()), (PriceChange::Migration, r.price), "{when}: {}", r.code);
            assert_eq!(s.costs().get(r.id).unwrap().final_cost, Ok(Money::ZERO), "{when}: {}", r.code);
        }
    };
    // El texto exacto del archivo, no solo su valor.
    let written = |path: &Path, column: &str| -> Vec<String> {
        let c = conn(path);
        let mut q = c.prepare(&format!("SELECT DISTINCT {column} FROM resource")).unwrap();
        q.query_map([], |r| r.get::<_, Option<String>>(0)).unwrap().map(|t| t.unwrap().unwrap_or_default()).collect()
    };
    for version in 1..=4 {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = fixture(dir.path(), version);
        conn(&path).execute("UPDATE resource SET cost = '0.00'", []).unwrap();
        // Las obras de prueba no traen matrices: una de sus filas pasa a serlo.
        conn(&path).execute("UPDATE resource SET kind = 'matriz' WHERE id = 1", []).unwrap();
        let mut s = Session::open(&SqliteStore, &path).unwrap();
        let all = s.doc().catalog.resources.all().to_vec();
        assert!(K::ALL.iter().all(|k| all.iter().any(|r| r.kind == *k)), "las ocho naturalezas");
        zeros(&s, "al abrir");
        assert_eq!(written(&path, "cost"), ["0.00"], "abrir no toca el archivo");
        // Se edita antes de guardar por primera vez y otra vez con el archivo ya actualizado.
        for turn in ["primera", "segunda"] {
            for r in &all {
                cell(&mut s, r.id, CellField::Description, &format!("{turn} edición")).unwrap();
                let mut f = ResourceForm::for_edit(get(&s, r.id).unwrap());
                assert_eq!(f.national, "0", "la ficha lo enseña");
                f.specs = format!("{turn} nota");
                accept(&mut s, &f).unwrap();
            }
            zeros(&s, "al editar");
            s = reopen(&mut s, &path);
            zeros(&s, "al reabrir");
            assert_eq!(written(&path, "cost_national"), ["0.00"], "esquema {version}: {turn}");
        }
        // Tampoco lo cambian desactivar, reactivar ni deshacer.
        let ids: Vec<_> = all.iter().map(|r| r.id).collect();
        for on in [false, true] {
            s.execute(set_active(&s.doc().catalog, &ids, on, at(6)).unwrap()).unwrap();
        }
        s.undo().unwrap();
        s = reopen(&mut s, &path);
        zeros(&s, "inactivos");
        assert_eq!(written(&path, "cost_national"), ["0.00"], "esquema {version}");
    }
}

#[test]
fn undoing_a_saved_rename_of_an_inherited_repetition_asks_for_another_code() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = fixture(dir.path(), 4);
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let id = ResourceId(22);
    cell(&mut s, id, CellField::Code, "NUEVA").unwrap();
    s.save(&SqliteStore).unwrap();
    let before = s.doc().clone();
    let Err(AppError::Domain(DomainError::CodeTaken { id: which, suggestion, .. })) = s.undo() else { panic!() };
    assert_eq!((which, suggestion.as_str(), s.doc()), (id, "001-2", &before));
    s.undo_with(&[(id, suggestion)].into()).unwrap();
    assert_eq!(get(&s, id).unwrap().code, "001-2");
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
}

#[test]
fn two_sessions_editing_resources_do_not_lose_each_others_work() {
    let (_dir, path, mut s) = new_file();
    let id = accept(&mut s, &material("A")).unwrap();
    s.save(&SqliteStore).unwrap();
    type Edit = fn(&mut Session, ResourceId);
    let theirs: [Edit; 5] = [
        |s, _| done(accept(s, &material("NUEVO")).unwrap()),
        |s, id| cell(s, id, CellField::National, "77").unwrap(),
        |s, id| s.execute(set_active(&s.doc().catalog, &[id], false, at(1)).unwrap()).map(done).unwrap(),
        |s, id| s.execute(Command::ConvertResource { id, kind: K::Labor, subkind: None, at: at(1) }).map(done).unwrap(),
        |s, id| done(remove(s, &[id])),
    ];
    let mine: [Edit; 2] =
        [|s, id| cell(s, id, CellField::Code, "MÍO").unwrap(), |s, _| done(accept(s, &material("nuevo")).unwrap())];
    let original = std::fs::read(&path).unwrap();
    for (i, their) in theirs.iter().enumerate() {
        for my in &mine {
            std::fs::write(&path, &original).unwrap();
            let mut a = Session::open(&SqliteStore, &path).unwrap();
            let mut b = Session::open(&SqliteStore, &path).unwrap();
            their(&mut b, id);
            b.save(&SqliteStore).unwrap();
            let bytes = std::fs::read(&path).unwrap();
            my(&mut a, id);
            let kept = a.doc().clone();
            let e = a.save(&SqliteStore).unwrap_err().to_string();
            assert!(e.contains("otra sesión modificó este archivo"), "caso {i}: {e}");
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "caso {i}: el archivo no cambia");
            assert_eq!((a.doc(), a.is_dirty()), (&kept, true), "caso {i}: lo propio sigue en la sesión");
            // Se puede deshacer y guardar en otro archivo.
            a.undo().unwrap();
            a.redo().unwrap();
            let copy = path.with_extension(format!("copia-{i}.neodapus"));
            a.save_as(&SqliteStore, &copy).unwrap();
            check_file(&copy, a.doc());
        }
    }
}

#[test]
fn a_project_whose_currency_is_written_as_pesos_keeps_its_costs_when_editing() {
    let (_dir, path, mut s) = new_file();
    let id = accept(&mut s, &material("A")).unwrap();
    let mut d = s.doc().clone();
    d.info.financial.currency = "PESOS".into();
    let set = &mut d.catalog.currencies;
    (set.project, set.national) = (Currency::described("PESOS", 1.into()), Currency::described("PESOS", 1.into()));
    let mut s = Session::from_document(d, None);
    s.save_as(&SqliteStore, &path).unwrap();
    let mut s = reopen(&mut s, &path);
    cell(&mut s, id, CellField::National, "12.50").unwrap();
    accept(&mut s, &material("B")).unwrap();
    let s = reopen(&mut s, &path);
    assert_eq!(s.doc().catalog.currencies.project.code, "PESOS");
    let last = s.doc().catalog.prices.of(id).unwrap().last().unwrap().clone();
    assert_eq!((last.snapshot.currency_project.as_str(), cost(&last).base_cost), ("PESOS", money("12.50")));
}

/// Generador determinista (xorshift) para la prueba de abajo.
struct Rng(u64);

impl Rng {
    fn pick(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

#[test]
fn random_editing_undoing_and_saving_always_leaves_a_valid_file() {
    const CODES: [&str; 7] = ["001", " 001 ", "Dúo-0", "duo-0", "DÚO-1", "x", "X-2"];
    let (mut saves, mut taken, mut offs, mut removed) = (0, 0, 0, 0);
    for seed in 1..=12u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("azar.neodapus");
        let c = with_legacy(&Catalog::default(), K::Material, &[3, 2]);
        SqliteStore.save(&path, &project(c)).unwrap();
        let mut s = Session::open(&SqliteStore, &path).unwrap();
        for step in 0..120 {
            let ids: Vec<ResourceId> = s.doc().catalog.resources.all().iter().map(|r| r.id).collect();
            let id = ids.get(rng.pick(ids.len().max(1))).copied().unwrap_or(ResourceId(1));
            let kind = [K::Material, K::Labor, K::Tool, K::Matrix][rng.pick(4)];
            let code = CODES[rng.pick(CODES.len())];
            let before = s.doc().clone();
            // Ratos de editar y ratos de deshacer, con guardados entre medio.
            let op = if step / 10 % 3 == 2 { 8 + rng.pick(4) } else { rng.pick(14) };
            let failed = match op {
                0 | 1 => accept(&mut s, &form(kind, None, code)).is_err(),
                2 | 3 => cell(&mut s, id, CellField::Code, code).is_err(),
                // Costos escritos de varias formas, y quitarlo: en una matriz se puede.
                4 | 12 | 13 => {
                    let text = ["", "", "10", "10.00", "20", "0"][rng.pick(6)];
                    let had = get(&s, id).is_some_and(|r| r.price.is_some());
                    let r = cell(&mut s, id, CellField::National, text);
                    removed += usize::from(r.is_ok() && had && text.is_empty());
                    r.is_err()
                }
                5 => s.execute(Command::ConvertResource { id, kind, subkind: None, at: at(9) }).is_err(),
                6 => {
                    remove(&mut s, &[id]);
                    false
                }
                7 => {
                    let c = set_active(&s.doc().catalog, &[id], rng.pick(2) == 0, at(9));
                    c.is_some_and(|c| s.execute(c).is_err())
                }
                8 | 9 => match s.undo() {
                    Err(AppError::Domain(DomainError::CodeTaken { id, suggestion, .. })) => {
                        assert_eq!(s.doc(), &before);
                        s.undo_with(&[(id, suggestion)].into()).unwrap();
                        taken += 1;
                        false
                    }
                    Ok((_, e)) => {
                        offs += e.notices.len();
                        false
                    }
                    Err(e) => {
                        assert!(matches!(e, AppError::NothingToUndo), "semilla {seed}, paso {step}: {e}");
                        true
                    }
                },
                10 => match s.redo() {
                    Ok(_) => false,
                    Err(e) => {
                        assert!(matches!(e, AppError::NothingToRedo), "semilla {seed}, paso {step}: {e}");
                        true
                    }
                },
                _ => {
                    s.save(&SqliteStore).unwrap_or_else(|e| panic!("semilla {seed}, paso {step}: {e}"));
                    check_file(&path, s.doc());
                    saves += 1;
                    false
                }
            };
            if failed {
                assert_eq!(s.doc(), &before, "semilla {seed}, paso {step}: lo rechazado no cambia nada");
            }
            s.doc().catalog.check().unwrap();
            assert!(s.issues().iter().all(|i| !i.message.contains("historial")));
            let mut probe = s.doc().catalog.clone();
            assert_eq!(probe.reconcile_prices(at(1), rule()), (vec![], vec![]), "semilla {seed}, paso {step}");
        }
    }
    let counts = format!("guardados {saves}, claves {taken}, inactivos {offs}, precios quitados {removed}");
    assert!(saves > 60 && taken > 0 && offs > 0 && removed > 5, "{counts}");
}

/// Regla de NEODAPUS (RN‑49): desactivar es reversible y no pierde nada.
#[test]
fn deactivating_and_reactivating_loses_nothing_even_after_saving() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obra.neodapus");
    let mut s = Session::from_document(project(rich_catalog(FileKind::Project)), None);
    s.save_as(&SqliteStore, &path).unwrap();
    let original = s.doc().clone();
    let active: Vec<ResourceId> =
        original.catalog.resources.all().iter().filter(|r| r.status == ResourceStatus::Active).map(|r| r.id).collect();
    // El catálogo trae historial, cotizaciones, adjuntos, homologación, campos y fechas.
    assert!(active.len() > 10 && active.iter().any(|id| original.catalog.related_info(*id).len() > 1));
    // Lo único que puede cambiar es el estado y la hora del cambio.
    let same_but = |s: &Session, status: ResourceStatus| {
        let (now, was) = (&s.doc().catalog, &original.catalog);
        for (r, old) in now.resources.all().iter().zip(was.resources.all()) {
            let expected = if active.contains(&r.id) { status } else { old.status };
            assert_eq!(r.status, expected, "{}", r.code);
            assert_eq!(&Resource { status: old.status, updated: old.updated, ..r.clone() }, old);
        }
        assert_eq!(now.resources.len(), was.resources.len());
        assert_eq!((&now.prices, &now.quotes, &now.quote_lines), (&was.prices, &was.quotes, &was.quote_lines));
        assert_eq!((&now.attachments, &now.merges), (&was.attachments, &was.merges));
        assert_eq!((&now.families, &now.suppliers, &now.fields), (&was.families, &was.suppliers, &was.fields));
    };
    for _ in 0..2 {
        s.execute(set_active(&s.doc().catalog, &active, false, at(8)).unwrap()).unwrap();
        same_but(&s, ResourceStatus::Inactive);
        s = reopen(&mut s, &path);
        // Inactivo: la ficha se abre completa y el historial sigue entero.
        for id in &active {
            let r = s.doc().catalog.resources.get(*id).unwrap();
            // (La ficha quita los espacios de una clave heredada; esas no se comparan.)
            if r.code.trim() == r.code {
                assert_eq!(ResourceForm::for_edit(r).command(&s.doc().catalog, at(9), today()), Ok(None));
            }
            assert_eq!(s.doc().catalog.prices.of(*id), original.catalog.prices.of(*id));
        }
        s.execute(set_active(&s.doc().catalog, &active, true, at(9)).unwrap()).unwrap();
        s = reopen(&mut s, &path);
        same_but(&s, ResourceStatus::Active);
    }
}

#[test]
fn an_inactive_resource_is_deleted_only_without_uses_or_history_worth_keeping() {
    let (_dir, path, mut s) = new_file();
    let [one, two, used] = ["UN-PRECIO", "DOS-PRECIOS", "EN-USO"].map(|c| accept(&mut s, &material(c)).unwrap());
    let c = set_cell(&s.doc().catalog, two, CellField::National, "12", at(4), today()).unwrap().unwrap();
    s.execute(c).unwrap();
    s.execute(set_active(&s.doc().catalog, &[one, two, used], false, at(5)).unwrap()).unwrap();
    let mut s = reopen(&mut s, &path);
    let site = ResourceUse::at(UseSite::MatrixComponent { matrix: ResourceId(99) });
    s.set_usage(Arc::new(SimulatedUsage([(used, vec![site.clone()])].into())));
    let plan = removal_plan(s.doc(), s.usage(), &[one, two, used]);
    let outcomes: Vec<_> = plan.items.iter().map(|i| i.outcome.clone()).collect();
    assert_eq!(
        outcomes,
        [Removal::Delete, Removal::AlreadyInactive(vec![RelatedInfo::PriceHistory]), Removal::Blocked(vec![site])]
    );
    for id in [two, used] {
        assert!(s.execute(Command::RemoveResource { id }).is_err());
    }
    s.execute(plan.command(true, at(6)).unwrap()).unwrap();
    let back = reopen(&mut s, &path);
    let state = |id| back.doc().catalog.resources.get(id).map(|r| r.status);
    let off = Some(ResourceStatus::Inactive);
    assert_eq!([one, two, used].map(state), [None, off, off]);
}

/// D‑090: cambiar solo la fecha del precio basta para que se desactive en lugar de
/// eliminarse; volver a poner el mismo precio en la misma fecha, no.
#[test]
fn the_same_amount_on_another_date_deactivates_instead_of_deleting() {
    let (_dir, path, mut s) = new_file();
    let [other, same] = ["OTRA-FECHA", "MISMA-FECHA"].map(|code| {
        let mut f = form(K::Matrix, None, code);
        (f.national, f.price_date) = ("100.00".into(), "01/01/2026".into());
        accept(&mut s, &f).unwrap()
    });
    let mut s = reopen(&mut s, &path);
    cell(&mut s, other, CellField::PriceDate, "01/02/2026").unwrap();
    let mut edit = |national: &str, date: &str| {
        let mut f = ResourceForm::for_edit(get(&s, same).unwrap());
        (f.national, f.price_date) = (national.into(), date.into());
        accept(&mut s, &f).unwrap();
        s = reopen(&mut s, &path);
    };
    edit("", "");
    edit("100", "01/01/2026");
    let before = s.doc().catalog.prices.clone();
    let count = |id| before.of(id).unwrap().records().len();
    assert_eq!((count(other), count(same)), (2, 3));
    assert_eq!(remove(&mut s, &[other, same]), [Removal::Deactivate(vec![RelatedInfo::PriceHistory]), Removal::Delete]);
    let mut s = reopen(&mut s, &path);
    assert_eq!(get(&s, other).map(|r| r.status), Some(ResourceStatus::Inactive));
    assert_eq!(get(&s, same), None);
    let dates: Vec<_> = before.of(other).unwrap().records().iter().map(|r| r.captured().unwrap()).collect();
    assert!(dates[0].national == dates[1].national && dates[0].date != dates[1].date);
    assert_eq!(s.doc().catalog.prices.of(other), before.of(other), "conserva los dos registros");
    // Inactivo sigue sin poderse eliminar, y vuelve igual.
    assert!(s.execute(Command::RemoveResource { id: other }).is_err());
    s.execute(set_active(&s.doc().catalog, &[other], true, at(9)).unwrap()).unwrap();
    let s = reopen(&mut s, &path);
    assert_eq!(get(&s, other).unwrap().status, ResourceStatus::Active);
    assert_eq!(s.doc().catalog.prices.of(other), before.of(other));
}

/// P‑01: sin costo, costo cero y otro costo son tres cosas distintas en el archivo,
/// en el historial y al deshacer, en las ocho naturalezas.
#[test]
fn a_captured_zero_stays_apart_from_a_missing_cost_in_the_file_and_its_history() {
    let (_dir, path, mut s) = new_file();
    let mut ids = Vec::new();
    for kind in K::ALL {
        for (suffix, cost) in [("VACIO", ""), ("CERO", "0"), ("DIEZ", "10")] {
            let subkind = match kind {
                K::Equipment => Some(ResourceSubkind::EquipmentHourly),
                K::Subcontract => Some(ResourceSubkind::WorkPiecework),
                _ => None,
            };
            let mut f = form(kind, subkind, suffix);
            f.national = cost.into();
            f.is_compound = kind != K::Tool;
            if kind == K::Tool && cost.is_empty() {
                f.unit = "(%)mo".into();
            }
            // «costo + 5» no inventa un costo donde no se capturó; sobre cero da 5.
            f.formulas[0] = "costo + 5".into();
            ids.push((accept(&mut s, &f).unwrap_or_else(|e| panic!("{kind:?} {suffix}: {e}")), cost));
        }
    }
    let check = |s: &Session| {
        for (id, cost) in &ids {
            let (c, costs) = (&s.doc().catalog, s.costs());
            let r = c.resources.get(*id).unwrap();
            let expected = (!cost.is_empty()).then(|| money(cost));
            assert_eq!(r.price.map(|p| p.national.unwrap()), expected, "{} {:?}", r.code, r.kind);
            assert_eq!(c.prices.of(*id).map_or(0, |h| h.records().len()), usize::from(expected.is_some()));
            let last = costs.get(*id).map(|d| d.final_cost.clone().unwrap().0);
            assert_eq!(last, expected.map(|m| m.0 + money("5").0), "{} {:?}", r.code, r.kind);
        }
    };
    check(&s);
    let mut s = reopen(&mut s, &path);
    check(&s);
    // De vacío a cero y de cero a vacío: cada paso queda en el historial.
    let matrix = id_of(&s.doc().catalog, K::Matrix, "VACIO");
    for (text, records) in [("0", 1), ("", 2), ("0.00", 3)] {
        let c = set_cell(&s.doc().catalog, matrix, CellField::National, text, at(6), today()).unwrap().unwrap();
        s.execute(c).unwrap();
        s = reopen(&mut s, &path);
        let (r, h) = (s.doc().catalog.resources.get(matrix).unwrap(), s.doc().catalog.prices.of(matrix).unwrap());
        assert_eq!((r.price.is_some(), h.records().len()), (!text.is_empty(), records));
        assert_eq!(h.last().unwrap().captured(), r.price);
    }
    // Quitar y volver a poner el mismo cero es un solo precio: se puede eliminar.
    assert!(s.doc().catalog.related_info(matrix).is_empty());
}

/// P‑02: las cuatro unidades porcentuales por captura, celda y ficha, en el archivo.
#[test]
fn percent_units_are_saved_and_read_in_their_canonical_form() {
    let (_dir, path, mut s) = new_file();
    let written = [("(%)mo", "%MO"), ("(%)m", " ( % ) m "), ("(%)e", "% e"), ("(%)he", "(%) HE")];
    let mut ids = Vec::new();
    for (i, (unit, text)) in written.iter().enumerate() {
        // Uno desde el alta; otro nace por pieza y pasa a porcentual en la ficha.
        let mut f = form(K::Tool, None, &format!("A{i}"));
        (f.unit, f.national) = (text.to_string(), String::new());
        ids.push((accept(&mut s, &f).unwrap(), *unit));
        let id = accept(&mut s, &form(K::Material, None, &format!("B{i}"))).unwrap();
        let mut f = ResourceForm::for_edit(s.doc().catalog.resources.get(id).unwrap());
        (f.unit, f.national) = (text.to_string(), String::new());
        accept(&mut s, &f).unwrap();
        ids.push((id, *unit));
    }
    let mut s = reopen(&mut s, &path);
    let raw = conn(&path);
    for (id, unit) in &ids {
        let r = s.doc().catalog.resources.get(*id).unwrap();
        assert_eq!((r.unit.as_str(), r.percent_base.map(PercentBase::unit), r.price), (*unit, Some(*unit), None));
        let row: (String, String) = raw
            .query_row("SELECT unit, percent_base FROM resource WHERE id = ?1", [id.0 as i64], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!((row.0.as_str(), format!("(%){}", row.1)), (*unit, unit.to_string()));
        assert!(!s.costs().get(*id).is_some_and(|_| true), "sin costo propio");
    }
    // En la celda: otra base se acepta; una mal escrita, no, y no cambia nada.
    let id = ids[0].0;
    let c = set_cell(&s.doc().catalog, id, CellField::Unit, "%he", at(6), today()).unwrap().unwrap();
    s.execute(c).unwrap();
    let before = s.doc().clone();
    for text in ["(%)mat", "3%mo", "%"] {
        let e = set_cell(&s.doc().catalog, id, CellField::Unit, text, at(7), today()).unwrap_err().to_string();
        assert!(e.contains("no es una unidad porcentual") && e.contains("(%)he"), "{e}");
        let mut f = material("MAL");
        f.unit = text.into();
        assert!(accept(&mut s, &f).unwrap_err().contains("no es una unidad porcentual"));
    }
    assert_eq!(s.doc(), &before);
    let s = reopen(&mut s, &path);
    assert_eq!(s.doc().catalog.resources.get(id).unwrap().unit, "(%)he");
    assert!(s.issues().is_empty(), "{:?}", s.issues());
}

/// P‑02: una obra que ya guarda una unidad mal escrita abre igual, lo avisa y no la
/// convierte; se corrige cuando el usuario lo decide.
#[test]
fn a_file_with_a_misspelled_percent_unit_opens_unchanged_and_says_so() {
    let (_dir, path, mut s) = new_file();
    let ids = ["(%)mat", "%mo", "3%mo"].map(|unit| (accept(&mut s, &material(unit)).unwrap(), unit));
    s.save(&SqliteStore).unwrap();
    // Como lo escribía una versión anterior del programa.
    for (id, unit) in ids {
        conn(&path).execute("UPDATE resource SET unit = ?2 WHERE id = ?1", (id.0 as i64, unit)).unwrap();
    }
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let warned = |s: &Session| s.issues().iter().filter(|i| i.message.contains("por corregir")).count();
    assert_eq!(warned(&s), 3);
    for (id, unit) in ids {
        // Editar otro dato, en la celda o en la ficha, no toca la unidad ni el costo.
        let c = set_cell(&s.doc().catalog, id, CellField::Description, "Otra", at(6), today()).unwrap().unwrap();
        s.execute(c).unwrap();
        let mut f = ResourceForm::for_edit(s.doc().catalog.resources.get(id).unwrap());
        f.specs = "nota".into();
        accept(&mut s, &f).unwrap();
        // Tampoco deja quitar un costo obligatorio con el pretexto de la unidad. («%mo» sí:
        // es (%)mo, y quitar el costo es el primer paso para corregirla.)
        let e = set_cell(&s.doc().catalog, id, CellField::National, "", at(6), today());
        assert_eq!(e.is_err(), unit != "%mo", "{unit}");
        let r = s.doc().catalog.resources.get(id).unwrap();
        assert_eq!((r.unit.as_str(), r.percent_base, r.national_cost()), (unit, None, money("10")));
        // Ni marcarlo como compuesto ni convertirlo a matriz, que tampoco llevan %.
        let mut f = ResourceForm::for_edit(r);
        f.is_compound = true;
        assert!(accept(&mut s, &f).unwrap_err().contains("use una unidad sin %"), "{unit}");
        let to_matrix = Command::ConvertResource { id, kind: K::Matrix, subkind: None, at: at(6) };
        assert!(s.execute(to_matrix).unwrap_err().to_string().contains("use una unidad sin %"), "{unit}");
    }
    let mut s = reopen_with_notices(&mut s, &path);
    assert_eq!(warned(&s), 3);
    // Con la unidad corregida sí se convierte.
    let c = set_cell(&s.doc().catalog, ids[2].0, CellField::Unit, "m2", at(7), today()).unwrap().unwrap();
    s.execute(c).unwrap();
    s.execute(Command::ConvertResource { id: ids[2].0, kind: K::Matrix, subkind: None, at: at(7) }).unwrap();
    s.undo().unwrap();
    s.undo().unwrap();
    assert_eq!(warned(&s), 3);
    // Corregirla quita el costo a la vista y lo deja en el historial.
    let id = ids[0].0;
    let mut f = ResourceForm::for_edit(s.doc().catalog.resources.get(id).unwrap());
    (f.unit, f.national) = ("(%)m".into(), String::new());
    accept(&mut s, &f).unwrap();
    assert_eq!(s.doc().catalog.prices.of(id).unwrap().last().unwrap().origin, PriceChange::Removed);
    assert_eq!(warned(&reopen_with_notices(&mut s, &path)), 2);
}

fn reopen_with_notices(s: &mut Session, path: &Path) -> Session {
    s.save(&SqliteStore).unwrap();
    check_file(path, s.doc());
    let r = Session::open(&SqliteStore, path).unwrap();
    assert_eq!(r.doc(), s.doc());
    r
}
