//! Casos que la auditoría general de M1.2 (M1.2.9, paso 1) encontró bien y que ninguna prueba
//! guardaba. Los resultados esperados son los que escribió la auditoría.

mod revision_base;

use neodapus_app::attachments::{plan_add, read_new};
use neodapus_app::sources::{Book, SourceStore};
use neodapus_app::{merge, task::Control};
use neodapus_store::SqliteSourceStore;
use revision_base::*;
use std::collections::BTreeSet;

#[test]
fn a_document_without_owner_or_with_two_does_not_get_in_by_sql() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("10"), None);
    let p = o.proveedor("P");
    let file = o.dir.path().join("uno.txt");
    std::fs::write(&file, b"uno").unwrap();
    let new = read_new(&file, &Control::new()).unwrap();
    let a = plan_add(o.c(), AttachmentOwner::Resource(r), &new, ya(), &Control::new()).unwrap().attachment;
    o.haz(Command::AddAttachments(vec![a])).unwrap();
    o.guarda().unwrap();
    let db = outside(&o.ruta());
    let put = |id: u32, r: &str, p: &str| {
        db.execute_batch(&format!(
            "INSERT INTO attachment (id, resource_id, supplier_id, file_name, media_type, size_bytes, hash_algorithm, \
             hash, added) VALUES ({id}, {r}, {p}, 'x.txt', 'text/plain', 1, 'sha256', 'x', '2026-12-22T10:00:00Z')"
        ))
    };
    let (r, p) = (r.0.to_string(), p.to_string());
    for (r, p) in [("NULL", "NULL"), (r.as_str(), p.as_str())] {
        let e = put(90, r, p).unwrap_err().to_string();
        assert!(e.contains("CHECK"), "{e}");
    }
    put(91, "NULL", &p).expect("con uno solo sí entra: la prueba distingue");
}

#[test]
fn a_merge_is_reverted_only_once() {
    let mut o = Obra::nueva(false);
    let (a, b) = (o.recurso("A", "m", Some("10"), None), o.recurso("B", "m", Some("11"), None));
    let v = merge::preview(o.s.doc(), o.s.usage(), o.s.costs(), b, &[a], hoy()).unwrap();
    o.haz(v.command(&BTreeSet::from([a]), ya()).unwrap()).unwrap();
    for saved in [false, true] {
        if saved {
            o.guarda().unwrap();
        }
        let c = merge::revert_command(o.c(), a, ya()).unwrap();
        o.haz(c.clone()).unwrap();
        let before = o.s.doc().clone();
        assert!(o.haz(c).is_err(), "guardada: {saved}");
        assert_eq!(*o.s.doc(), before, "la segunda no cambia nada");
        assert!(merge::revert_command(o.c(), a, ya()).is_none());
        o.s.undo().unwrap();
    }
}

#[test]
fn a_source_that_disappears_is_noticed_and_not_created() {
    let mut o = Obra::nueva(false);
    o.recurso("A", "m", Some("10"), None);
    o.guarda().unwrap();
    let b = Book::read(&SqliteSourceStore, &o.ruta()).unwrap();
    std::fs::remove_file(o.ruta()).unwrap();
    assert_ne!(SqliteSourceStore.mark(&o.ruta()).ok(), Some(b.file.mark.clone()), "se nota que ya no es la misma");
    assert!(Book::read(&SqliteSourceStore, &o.ruta()).is_err() && !o.ruta().exists());
}
