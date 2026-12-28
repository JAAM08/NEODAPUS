//! Guardado en sitio (`docs/DISEÑO_M1.2.md` §8.4.6 y §10, M1.2.1): claves
//! intercambiadas, lotes, fallos a la mitad y dos sesiones sobre un archivo.
//!
//! Después de cada guardado se compara el archivo **tabla por tabla** con uno
//! escrito completo desde cero con el mismo contenido.

use std::path::{Path, PathBuf};

use neodapus_app::{ProjectDocument, ProjectStore, SaveReport, SavedBase, Session};
use neodapus_domain::*;

use crate::SqliteStore;
use crate::catalog_schema::{verify_data, verify_schema};
use crate::catalog_write::compare_marks;
use crate::fault::testing::{Fault, arm, pending};
use crate::testkit::*;
use ResourceKind as K;

/// Archivo guardado y lo que se sabe de él.
struct File {
    _dir: tempfile::TempDir,
    path: PathBuf,
    base: SavedBase,
}

pub(crate) fn open(path: &Path) -> SavedBase {
    SavedBase { doc: SqliteStore.load(path).unwrap(), token: SqliteStore.save_token(path).unwrap() }
}

impl File {
    fn new(c: &Catalog) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("en sitio.neodapus");
        SqliteStore.save(&path, &project(c.clone())).unwrap();
        let base = open(&path);
        assert_eq!(base.doc.catalog, *c);
        Self { _dir: dir, path, base }
    }

    fn save(&mut self, doc: &ProjectDocument) -> SaveReport {
        let report = SqliteStore.save_changes(&self.path, Some(&self.base), doc).unwrap_or_else(|e| panic!("{e}"));
        check_file(&self.path, doc);
        // Los que siguen conservan su id y su uid.
        for r in self.base.doc.catalog.resources.all() {
            if let Some(n) = doc.catalog.resources.get(r.id) {
                assert_eq!(n.uid, r.uid);
            }
        }
        self.base = SavedBase { doc: doc.clone(), token: report.token.clone() };
        report
    }

    /// Cambia el catálogo, guarda en sitio y comprueba todo.
    fn edit(&mut self, f: impl FnOnce(&mut Catalog)) -> SaveReport {
        let mut doc = self.base.doc.clone();
        f(&mut doc.catalog);
        let r = self.save(&doc);
        assert!(r.incremental);
        r
    }
}

/// Tablas sin lo que distingue a un archivo de otro: su identidad y la versión del
/// programa que lo creó, que se conserva al guardar (lo comprueba
/// `a_file_remembers_the_version_that_created_it`).
fn content(path: &Path) -> Dump {
    let mut d = dump_file(path);
    let own = |row: &String| {
        ["file_uid", "save_token", "created_with"].iter().any(|k| row.starts_with(&format!("key=«{k}»")))
    };
    d.get_mut("app_meta").unwrap().retain(|row| !own(row));
    d
}

/// El archivo es válido, abre igual a `doc`, no tiene claves temporales y cada
/// tabla es idéntica a la de un archivo escrito de cero.
pub(crate) fn check_file(path: &Path, doc: &ProjectDocument) {
    let c = conn(path);
    verify_schema(&c, FileKind::Project).unwrap();
    verify_data(&c).unwrap();
    assert!(compare_marks(&c, &doc.catalog), "las marcas del archivo son las del dominio");
    let text = format!("{:?}", dump(&c));
    assert!(!text.contains(TEMP_CODE_MARK) && !text.contains("swap:"), "quedó algo temporal");
    drop(c);
    assert_eq!(SqliteStore.load(path).unwrap(), *doc);
    let dir = tempfile::tempdir().unwrap();
    let fresh = dir.path().join("completa.neodapus");
    SqliteStore.save(&fresh, &apart(doc)).unwrap();
    let (a, b) = (content(path), content(&fresh));
    for (table, rows) in &b {
        assert_eq!(&a[table], rows, "tabla {table}");
    }
    assert_eq!(a.len(), b.len());
}

/// Claves nuevas para varios recursos a la vez, como las deja una serie de
/// ediciones: cada uno pasa primero por una clave libre.
pub(crate) fn set_codes(c: &mut Catalog, codes: &[(ResourceId, &str)]) {
    for pass in 0..2 {
        for (i, (id, code)) in codes.iter().enumerate() {
            let mut r = c.resources.get(*id).unwrap().clone();
            r.code = if pass == 0 { format!("PASO {i}") } else { code.to_string() };
            c.replace_resource(r).unwrap();
        }
    }
}

pub(crate) fn edit(c: &mut Catalog, id: ResourceId, f: impl FnOnce(&mut Resource)) {
    let mut r = c.resources.get(id).unwrap().clone();
    f(&mut r);
    c.replace_resource(r).unwrap();
}

#[test]
fn two_resources_swap_their_keys() {
    let c = rich_catalog(FileKind::Project);
    let mut f = File::new(&c);
    // Uno con historial, renglones y precio aplicado; el otro, homologado.
    let (a, b) = (id_of(&c, K::Material, "R-COTIZADO"), id_of(&c, K::Material, "R-HOMOLOGADO"));
    f.edit(|c| set_codes(c, &[(a, "R-HOMOLOGADO"), (b, "R-COTIZADO")]));
    assert_eq!(id_of(&f.base.doc.catalog, K::Material, "R-COTIZADO"), b);
    // Y de vuelta.
    f.edit(|c| set_codes(c, &[(a, "R-COTIZADO"), (b, "R-HOMOLOGADO")]));
    assert_eq!(f.base.doc.catalog, c);
}

#[test]
fn n_resources_rotate_their_keys() {
    for n in [3usize, 50] {
        let mut c = rich_catalog(FileKind::Project);
        for i in 0..n {
            let id = add(&mut c, res(2000 + i as u64, K::Material, &format!("ROT-{i:02}")));
            reprice(&mut c, id, price(&format!("{}.5", 200 + i)), PriceChange::Captured, None);
        }
        let ids: Vec<_> = (0..n).map(|i| id_of(&c, K::Material, &format!("ROT-{i:02}"))).collect();
        let mut f = File::new(&c);
        let codes: Vec<String> = (0..n).map(|i| format!("ROT-{:02}", (i + 1) % n)).collect();
        let pairs: Vec<_> = ids.iter().copied().zip(codes.iter().map(String::as_str)).collect();
        f.edit(|c| set_codes(c, &pairs));
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(id_of(&f.base.doc.catalog, K::Material, &format!("ROT-{:02}", (i + 1) % n)), *id);
        }
    }
}

#[test]
fn keys_of_a_legacy_duplicate_and_of_an_anchor_change() {
    let c = rich_catalog(FileKind::Project);
    let (_, group) = c.resources.duplicate_groups().into_iter().find(|(_, g)| g.len() == 4).unwrap();
    // Un heredado a clave libre; luego el ancla; luego el ancla nueva cambia de naturaleza.
    let mut f = File::new(&c);
    f.edit(|c| set_codes(c, &[(group[2], "LIBRE-1")]));
    assert_eq!(f.base.doc.catalog.resources.legacy_duplicates().len(), 4);
    f.edit(|c| set_codes(c, &[(group[0], "LIBRE-2")]));
    assert!(!f.base.doc.catalog.resources.is_legacy_duplicate(group[1]), "el de id menor es el ancla");
    f.edit(|c| edit(c, group[1], |r| (r.kind, r.code) = (K::Auxiliary, "DUO-1".into())));
    assert!(!f.base.doc.catalog.resources.is_legacy_duplicate(group[3]));
    // Heredado y ancla del otro grupo en el mismo guardado, y otro toma su clave.
    let (_, other) = f.base.doc.catalog.resources.duplicate_groups()[0].clone();
    f.edit(|c| {
        set_codes(c, &[(other[0], "LIBRE-3"), (other[2], "LIBRE-4")]);
        set_codes(c, &[(other[1], "LIBRE-5")]);
        set_codes(c, &[(other[2], "Dúo-0")]);
    });
    assert!(f.base.doc.catalog.resources.legacy_duplicates().is_empty());
    // Editar un heredado sin mover su clave conserva la marca.
    let mut f = File::new(&c);
    f.edit(|c| {
        c.set_price(group[3], price("55"), PriceMeta::new(PriceChange::Captured, at(3), rule())).map(drop).unwrap()
    });
    assert_eq!(f.base.doc.catalog.resources.legacy_duplicates(), c.resources.legacy_duplicates());
}

/// La versión que se anota es la que creó el archivo: guardar con otra no la cambia, y un
/// archivo nuevo lleva la de esta compilación (F‑13).
/// Lo que está en un índice solo se escribe si cambió (D‑190): cada dato, cambiado él solo,
/// llega al archivo, y los demás se quedan como estaban.
#[test]
fn each_datum_changed_alone_reaches_the_file() {
    let c = rich_catalog(FileKind::Project);
    let mut f = File::new(&c);
    let id = id_of(&c, K::Material, "L-MAT");
    let of = |f: &File| f.base.doc.catalog.resources.get(id).unwrap().clone();
    let supplier = Some(c.suppliers.all()[0].id);
    let family = c.families.all().first().map(|x| x.id);
    assert!(family.is_some());
    type Change = fn(&mut Resource, Option<u64>, Option<u64>);
    let changes: [Change; 10] = [
        |r, _, _| r.code = "l-mat".into(),
        |r, _, _| r.code = "L-MAT-2".into(),
        |r, family, _| r.family = if r.family == family { None } else { family },
        |r, _, supplier| r.supplier = if r.supplier == supplier { None } else { supplier },
        |r, _, _| r.status = ResourceStatus::Inactive,
        |r, _, _| r.description = "Otra descripción".into(),
        |r, _, _| r.weight_kg = Some("2.5".parse().unwrap()),
        // El mismo número con otros decimales también queda como se escribió.
        |r, _, _| (r.weight_kg, r.unit) = (Some("2.50".parse().unwrap()), "caja".into()),
        |r, _, _| r.indices[3] = Some("1.1".parse().unwrap()),
        |r, _, _| (r.specs, r.status) = ("Todo junto".into(), ResourceStatus::Active),
    ];
    for (i, change) in changes.into_iter().enumerate() {
        let before = of(&f);
        f.edit(|c| edit(c, id, |r| change(r, family, supplier)));
        assert_ne!(of(&f), before, "{i}");
        assert_eq!(open(&f.path).doc.catalog.resources.get(id), Some(&of(&f)), "{i}");
    }
}

#[test]
fn a_file_remembers_the_version_that_created_it() {
    let created = |path: &Path| -> String {
        conn(path).query_row("SELECT value FROM app_meta WHERE key = 'created_with'", [], |r| r.get(0)).unwrap()
    };
    let mut f = File::new(&rich_catalog(FileKind::Project));
    assert_eq!(created(&f.path), format!("neodapus {}", env!("CARGO_PKG_VERSION")));
    let stage = neodapus_app::DEVELOPMENT_STAGE.to_lowercase();
    assert_eq!(stage, "m1.2.8", "la versión se mueve en cada entrega");
    assert!(created(&f.path).ends_with(&stage), "la ventana y los archivos dicen la misma");
    conn(&f.path).execute("UPDATE app_meta SET value = 'neodapus 0.1.0-m1.1' WHERE key = 'created_with'", []).unwrap();
    f.edit(|c| {
        c.suppliers.add(Supplier::new("Uno más")).unwrap();
    });
    assert_eq!(created(&f.path), "neodapus 0.1.0-m1.1");
}

#[test]
fn resources_with_history_quotes_files_and_merges_are_updated_in_place() {
    let c = rich_catalog(FileKind::Project);
    let mut f = File::new(&c);
    let m = |code: &str| id_of(&c, K::Material, code);
    // Historial (con un renglón de cotización aplicado) y adjunto.
    f.edit(|c| {
        reprice(c, m("R-COTIZADO"), price("120"), PriceChange::Captured, None);
        edit(c, m("R-COTIZADO"), |r| r.description = "Descripción nueva".into());
        // El renglón 1 ya se aplicó y no cambia (RN‑42); el 2, sí.
        let l = c.quote_lines.get(2).unwrap().clone();
        c.quote_lines.replace(QuoteLine { quoted_unit: "saco".into(), ..l }).unwrap();
        c.prices.set_note(m("R-COTIZADO"), c.prices.of(m("R-COTIZADO")).unwrap().records()[0].id, "Nota").unwrap();
    });
    let file = id_of(&c, K::Equipment, "R-ADJUNTO");
    f.edit(|c| {
        set_codes(c, &[(file, "R-ADJUNTO-2")]);
        let a = c.attachments.get(1).unwrap().clone();
        c.attachments.replace(Attachment { file_name: "otro nombre.pdf".into(), ..a }).unwrap();
        c.attachments.add(attachment(AttachmentOwner::Resource(file), "segundo.pdf", vec![7; 9000])).unwrap();
    });
    // Destino y orígenes de homologaciones vigentes y revertidas.
    f.edit(|c| {
        set_codes(c, &[(m("R-DESTINO"), "R-REVERTIDO"), (m("R-REVERTIDO"), "R-DESTINO")]);
        edit(c, m("R-HOMOLOGADO"), |r| r.specs = "Notas nuevas".into());
    });
    // Revertir la vigente: el registro se conserva y el recurso vuelve a su estado.
    f.edit(|c| {
        edit(c, m("R-HOMOLOGADO"), |r| (r.status, r.merged_into) = (ResourceStatus::Active, None));
        let r = c.merges.get(1).unwrap().clone();
        c.merges.replace(MergeRecord { reverted_at: Some(at(20)), note: "Se revirtió".into(), ..r }).unwrap();
    });
    // Convertir de naturaleza cambia de tabla sus datos particulares.
    let free = m("L-MAT");
    f.edit(|c| {
        edit(c, free, |r| r.data = KindData::Material(MaterialData { brand: "X".into(), ..Default::default() }))
    });
    f.edit(|c| {
        edit(c, free, |r| {
            (r.kind, r.subkind) = (K::Equipment, Some(ResourceSubkind::EquipmentRental));
            r.data = KindData::Equipment(Box::default());
        })
    });
}

#[test]
fn one_save_mixes_additions_changes_removals_and_swaps() {
    let c = rich_catalog(FileKind::Project);
    let mut f = File::new(&c);
    let m = |code: &str| id_of(&c, K::Material, code);
    f.edit(|c| {
        // Se elimina uno y su clave la ocupa un alta; dos se intercambian; un
        // alta es el destino de una homologación nueva.
        c.remove_resource(m("L-MAT")).unwrap();
        c.remove_resource(m("Dúo-1")).unwrap();
        let new = add(c, Resource { family: Some(1), ..res(3001, K::Material, "L-MAT") });
        reprice(c, new, price("9.99"), PriceChange::Captured, None);
        set_codes(c, &[(m("R-COTIZADO"), "001"), (m("001"), "R-COTIZADO")]);
        edit(c, m("R-REVERTIDO"), |r| (r.status, r.merged_into) = (ResourceStatus::Merged, Some(new)));
        c.merges
            .add(MergeRecord {
                id: 0,
                target: new,
                merged_at: at(30),
                reverted_at: None,
                note: String::new(),
                sources: vec![MergeSource {
                    resource: m("R-REVERTIDO"),
                    previous_status: ResourceStatus::Inactive,
                    moved_uses: "[]".into(),
                }],
            })
            .unwrap();
        // Familias y proveedores: intercambio de nombres, alta y baja.
        let [a, b] = [1, 2].map(|i| c.families.get(i).unwrap().clone());
        c.families.update(Family { name: "Paso".into(), ..a.clone() }).unwrap();
        c.families.update(Family { name: a.name.clone(), ..b.clone() }).unwrap();
        c.families.update(Family { name: b.name, ..a }).unwrap();
        c.families.remove(3).unwrap();
        c.families.add(Some(1), "Alambre").unwrap();
        let [a, b] = [1, 2].map(|i| c.suppliers.get(i).unwrap().clone());
        c.suppliers.replace(Supplier { name: "Paso".into(), ..a.clone() }).unwrap();
        c.suppliers.replace(Supplier { name: a.name.clone(), ..b.clone() }).unwrap();
        c.suppliers.replace(Supplier { name: b.name, ..a }).unwrap();
        // Cotización eliminada con sus renglones (RN‑42), campo eliminado con sus valores.
        c.quote_lines.remove(2).unwrap();
        c.quotes.remove(2).unwrap();
        for r in c.resources.all().to_vec() {
            if r.values.contains_key(&2) {
                edit(c, r.id, |r| drop(r.values.remove(&2)));
            }
        }
        c.fields.remove(2).unwrap();
        c.currencies.foreign.as_mut().unwrap().factor = "0.05".parse().unwrap();
        c.formulas.set(K::Freight, CostPart::Foreign, "").unwrap();
        c.formulas.set(K::Tool, CostPart::National, "costo").unwrap();
    });
    // Eliminar un proveedor y una familia que dejan de usarse en el mismo guardado.
    f.edit(|c| {
        let id = c.attachments.all().iter().find(|a| a.owner == AttachmentOwner::Supplier(2)).unwrap().id;
        c.attachments.remove(id).unwrap();
        c.suppliers.remove(2).unwrap();
        let r = c.resources.all().iter().find(|r| r.family == Some(4)).unwrap().id;
        edit(c, r, |r| r.family = None);
        c.families.remove(4).unwrap();
    });
    let rows = f.edit(|_| {}).rows_written;
    assert_eq!(rows, 0, "sin cambios no se escribe ningún renglón");
}

#[test]
fn a_large_series_of_random_edits_always_matches_a_full_save() {
    // Generador congruencial con semilla fija: la prueba es repetible.
    let mut seed = 20_261_222u64;
    let mut next = move |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % n
    };
    let mut f = File::new(&rich_catalog(FileKind::Project));
    let mut uids = 5000;
    for round in 0..40 {
        let mut doc = f.base.doc.clone();
        let c = &mut doc.catalog;
        let mut done = 0;
        while done < 12 {
            let ids: Vec<_> = c.resources.all().iter().map(|r| r.id).collect();
            let (a, b) = (ids[next(ids.len())], ids[next(ids.len())]);
            let ok = match next(7) {
                0 => c.remove_resource(a).is_ok(),
                1 | 2 => {
                    uids += 1;
                    let kind = [K::Material, K::Labor, K::Auxiliary][next(3)];
                    let r = res(uids, kind, &format!("AZAR-{}", next(40)));
                    c.add_resource(r, at(0), rule()).is_ok()
                }
                3 => {
                    let (ca, cb) = (c.resources.get(a).unwrap().code.clone(), c.resources.get(b).unwrap().code.clone());
                    let mut r = c.resources.get(a).unwrap().clone();
                    r.code = "PASO".into();
                    let same = c.resources.get(a).unwrap().kind == c.resources.get(b).unwrap().kind;
                    if a != b && same && ca.trim() == ca && cb.trim() == cb && c.replace_resource(r).is_ok() {
                        let mut r = c.resources.get(b).unwrap().clone();
                        r.code = ca;
                        let moved = c.replace_resource(r).is_ok();
                        let mut r = c.resources.get(a).unwrap().clone();
                        r.code = if moved { cb } else { format!("AZAR-{uids}-{done}-{round}") };
                        c.replace_resource(r).is_ok()
                    } else {
                        false
                    }
                }
                4 => {
                    let p = price(&format!("{}.{:03}", next(5000), next(1000)));
                    c.set_price(a, p, PriceMeta::new(PriceChange::Captured, at(1), rule())).is_ok()
                }
                5 => {
                    let mut r = c.resources.get(a).unwrap().clone();
                    r.family = [None, Some(1), Some(2), Some(4)][next(4)];
                    r.supplier = [None, Some(1), Some(2)][next(3)];
                    r.values.insert(1, ResourceValue::Text(format!("ronda {round}")));
                    c.replace_resource(r).is_ok()
                }
                _ => {
                    let mut r = c.resources.get(a).unwrap().clone();
                    r.kind = [K::Material, K::Labor, K::Auxiliary][next(3)];
                    (r.subkind, r.data, r.is_compound) = (None, KindData::None, false);
                    r.values.remove(&4);
                    c.replace_resource(r).is_ok()
                }
            };
            done += usize::from(ok);
        }
        let _ = c;
        doc.catalog.check().unwrap();
        assert!(f.save(&doc).incremental, "ronda {round}");
    }
}

/// Lote que pasa por todos los pasos del guardado.
fn batch(c: &mut Catalog) {
    let m = |c: &Catalog, code: &str| id_of(c, K::Material, code);
    let (a, b, gone) = (m(c, "R-COTIZADO"), m(c, "R-DESTINO"), m(c, "L-MAT"));
    c.remove_resource(gone).unwrap();
    set_codes(c, &[(a, "R-DESTINO"), (b, "R-COTIZADO")]);
    let new = add(c, res(4001, K::Material, "ALTA"));
    reprice(c, new, price("7"), PriceChange::Captured, None);
    c.families.add(None, "Familia nueva").unwrap();
}

#[test]
fn an_error_halfway_leaves_the_file_as_it_was() {
    let c = rich_catalog(FileKind::Project);
    let mut f = File::new(&c);
    let mut doc = f.base.doc.clone();
    batch(&mut doc.catalog);
    let (bytes, tables) = (std::fs::read(&f.path).unwrap(), dump_file(&f.path));
    for step in 1..=6 {
        arm(Fault::Error(step));
        let e = SqliteStore.save_changes(&f.path, Some(&f.base), &doc).unwrap_err();
        assert!(e.0.contains(&format!("falla provocada en el paso {step}")), "{e}");
        assert!(!pending());
        assert_eq!(dump_file(&f.path), tables, "paso {step}");
        assert_eq!(std::fs::read(&f.path).unwrap(), bytes, "paso {step}: ni un byte");
    }
    assert_eq!(SqliteStore.load(&f.path).unwrap().catalog, c);
    // Sin la falla, el mismo lote se guarda.
    f.save(&doc);
}

/// Lo mismo al guardar una biblioteca: ni un byte, y la sesión conserva lo suyo.
#[test]
fn an_error_halfway_leaves_the_library_as_it_was() {
    use neodapus_app::{LibraryDocument, LibraryStore};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.neodapuslib");
    let info = neodapus_domain::LibraryInfo { name: "A".into(), description: String::new() };
    let doc = LibraryDocument { info, catalog: rich_catalog(FileKind::Library) };
    let base = LibraryStore::create(&crate::SqliteLibraryStore, &path, &doc).unwrap();
    let mut new = doc.clone();
    batch(&mut new.catalog);
    let bytes = std::fs::read(&path).unwrap();
    for step in 1..=6 {
        arm(Fault::Error(step));
        let e = LibraryStore::save(&crate::SqliteLibraryStore, &path, &base, &new).unwrap_err();
        assert!(e.0.contains(&format!("falla provocada en el paso {step}")), "{e}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "paso {step}: ni un byte");
    }
    let mut s = Session::open_library(&crate::SqliteLibraryStore, &path).unwrap();
    s.execute(neodapus_app::Command::AddFamily { parent: None, name: "Otra".into() }).unwrap();
    let kept = s.doc().clone();
    arm(Fault::Error(4));
    s.save_library(&crate::SqliteLibraryStore).unwrap_err();
    assert!(s.is_dirty() && *s.doc() == kept);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    s.save_library(&crate::SqliteLibraryStore).unwrap();
    assert!(!s.is_dirty());
    // Y al crear una: si falla, no queda un archivo a medias.
    let other = dir.path().join("b.neodapuslib");
    let linked = LibraryDocument { catalog: rich_catalog(FileKind::Project), ..doc };
    let e = LibraryStore::create(&crate::SqliteLibraryStore, &other, &linked).err().unwrap();
    assert!(e.0.contains("liga de origen") && !other.exists(), "{e}");
}

#[test]
fn a_session_keeps_its_unsaved_changes_when_saving_fails() {
    // Una obra cuyo último registro no coincide con la ficha: abrirla agrega la
    // corrección (RN‑19), que queda sin guardar.
    let f = File::new(&rich_catalog(FileKind::Project));
    let id = id_of(&f.base.doc.catalog, K::Material, "R-COTIZADO");
    tamper(&f.path, &format!("UPDATE resource SET cost_national = '77.70' WHERE id = {}", id.0));
    let tables = dump_file(&f.path);
    let mut s = Session::open(&SqliteStore, &f.path).unwrap();
    assert!(s.is_dirty());
    assert!(s.notices().iter().any(|n| n.contains("1 recurso(s) no coincidía") && n.contains("R-COTIZADO")));
    let doc = s.doc().clone();
    let last = doc.catalog.prices.of(id).unwrap().last().unwrap().clone();
    assert_eq!((last.origin, cost(&last).captured.national), (PriceChange::Correction, Some(money("77.70"))));
    assert_eq!(last.previous.unwrap().national, Some(money("101.00")));
    for step in [2, 4] {
        arm(Fault::Error(step));
        s.save(&SqliteStore).unwrap_err();
        assert!(s.is_dirty(), "el documento sigue con cambios sin guardar");
        assert_eq!(s.doc(), &doc);
        assert_eq!(dump_file(&f.path), tables, "paso {step}");
    }
    s.save(&SqliteStore).unwrap();
    assert!(!s.is_dirty() && s.last_save().unwrap().incremental);
    check_file(&f.path, &doc);
    let again = Session::open(&SqliteStore, &f.path).unwrap();
    assert!(!again.is_dirty() && again.notices().is_empty());
}

#[test]
fn saving_refuses_a_file_whose_protections_were_removed_meanwhile() {
    let mut f = File::new(&rich_catalog(FileKind::Project));
    let mut doc = f.base.doc.clone();
    batch(&mut doc.catalog);
    let sql: String = {
        let c = conn(&f.path);
        let sql = c
            .query_row("SELECT sql FROM sqlite_master WHERE name = 'price_record_no_delete'", [], |r| r.get(0))
            .unwrap();
        c.execute_batch("DROP TRIGGER price_record_no_delete").unwrap();
        sql
    };
    let e = SqliteStore.save_changes(&f.path, Some(&f.base), &doc).unwrap_err();
    assert!(e.0.contains("falta el trigger «price_record_no_delete»"), "{e}");
    conn(&f.path).execute_batch(&sql).unwrap();
    f.save(&doc);
}

#[test]
fn a_document_that_rewrites_protected_data_is_not_saved() {
    let f = File::new(&rich_catalog(FileKind::Project));
    let before = dump_file(&f.path);
    let fails = |why: &str, change: &dyn Fn(&mut Catalog)| {
        let mut doc = f.base.doc.clone();
        change(&mut doc.catalog);
        let e = SqliteStore.save_changes(&f.path, Some(&f.base), &doc).unwrap_err();
        assert!(e.0.contains(why), "{e}");
        assert_eq!(dump_file(&f.path), before, "{why}");
    };
    fails("historial de precios", &|c| {
        let mut all: Vec<_> = c.prices.all().cloned().collect();
        all.sort_by_key(|r| r.id);
        all[0].price.as_mut().unwrap().base_cost = money("1");
        c.prices = PriceBook::from_stored(all).unwrap();
    });
    fails("homologación", &|c| drop(c.merges.remove(1).unwrap()));
    fails("homologación", &|c| {
        let m = c.merges.get(2).unwrap().clone();
        c.merges.replace(MergeRecord { reverted_at: None, ..m }).unwrap();
    });
    fails("no cambia de dueño ni de contenido", &|c| {
        let a = c.attachments.get(1).unwrap().clone();
        c.attachments.replace(Attachment { data: AttachmentBlob::new(vec![1]), ..a }).unwrap();
    });
    // Incoherente: el dominio no lo deja llegar al archivo.
    fails("proveedor (1) no existe", &|c| drop(c.suppliers.remove(1).unwrap()));
}

/// Tiempos con 10,000 recursos: `cargo test --release -p neodapus-store --lib --
/// --ignored measure_ten_thousand --nocapture`.
#[test]
#[ignore = "medición de tiempos, no comprobación"]
fn measure_ten_thousand_resources() {
    let mut c = rich_catalog(FileKind::Project);
    let t = std::time::Instant::now();
    let ids: Vec<_> = (0..10_000)
        .map(|i| add(&mut c, res(20_000 + i, [K::Material, K::Labor][i as usize % 2], &format!("M-{i:05}"))))
        .collect();
    eprintln!("alta en memoria de 10,000: {:?}", t.elapsed());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("grande.neodapus");
    let doc = project(c.clone());
    let time = |what: &str, f: &mut dyn FnMut()| {
        let t = std::time::Instant::now();
        f();
        eprintln!("{what}: {:?}", t.elapsed());
    };
    time("guardado completo", &mut || SqliteStore.save(&path, &doc).unwrap());
    time("abrir", &mut || drop(SqliteStore.load(&path).unwrap()));
    let mut base = open(&path);
    let mut save = |what: &str, doc: ProjectDocument| {
        let mut token = String::new();
        time(what, &mut || token = SqliteStore.save_changes(&path, Some(&base), &doc).unwrap().token);
        base = SavedBase { doc, token };
    };
    let mut d = doc.clone();
    reprice(&mut d.catalog, ids[0], price("5"), PriceChange::Captured, None);
    save("un precio", d.clone());
    let pairs: Vec<String> = (0..10_000).map(|i| format!("M-{:05}", (i + 2) % 10_000)).collect();
    let pairs: Vec<_> = ids.iter().copied().zip(pairs.iter().map(String::as_str)).collect();
    set_codes(&mut d.catalog, &pairs);
    save("rotar 10,000 claves", d.clone());
    for id in &ids[1..3001] {
        d.catalog.remove_resource(*id).unwrap();
    }
    save("eliminar 3,000", d.clone());
}
