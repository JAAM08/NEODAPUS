//! Lo que pidió la primera revisión independiente de M1.2.6 (bitácora D‑152): los hallazgos
//! menores y los casos que ninguna prueba miraba.

mod copia_datos;

use copia_datos::*;
use neodapus_app::command::Command;
use neodapus_app::transfer::{ImportAction, Notice, Outcome, Pick, PreviewRow, command, link, preview};
use neodapus_app::{LibraryDocument, LibraryStore, Session, compare};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteStore};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn mxn(name: &str) -> Session {
    project(name, "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))))
}

fn material(code: &str, n: Decimal) -> Resource {
    Resource { price: Some(price(Some(n), None, 10)), ..res(K::Material, code, "m") }
}

fn one(b: &Session, o: &Origin, code: &str) -> PreviewRow {
    preview(b.doc(), &[o.source()], &[o.pick(code)]).remove(0)
}

/// T‑1: una fórmula **extranjera** con importe fijo también pide aceptarse.
#[test]
fn a_fixed_amount_in_the_foreign_formula_needs_consent() {
    let d = dir();
    let mut a = project("A", "USD", ("MXN", dec!(20)), Some(("USD", dec!(1))));
    let both = Some(price(Some(dec!(10)), Some(dec!(5)), 10));
    add(&mut a, Resource { price: both, formula_foreign: "costo + 5".into(), ..material("EXT", dec!(1)) });
    add(&mut a, Resource { price: both, formula_foreign: "costo * 1.1".into(), ..material("PROP", dec!(1)) });
    let o = as_project(&mut a, &d.path().join("a.neodapus"));
    let mut b = mxn("B");
    assert!(one(&b, &o, "EXT").needs_consent() && !one(&b, &o, "PROP").needs_consent());
    let run =
        |b: &mut Session, ok| b.execute(command(b.doc(), true, &[o.source()], &[o.pick("EXT")], ok, now()).unwrap());
    let e = run(&mut b, false).unwrap_err().to_string();
    assert!(e.contains("«EXT»") && e.contains("costo + 5"), "{e}");
    run(&mut b, true).unwrap();
}

/// T‑2: si aquí su fórmula no se puede calcular, la vista previa lo dice.
#[test]
fn a_cost_that_fails_here_is_said() {
    let d = dir();
    let mut a = mxn("A");
    add(&mut a, material("X", dec!(10)));
    let o = as_project(&mut a, &d.path().join("a.neodapus"));
    let mut b = mxn("B");
    let expression = "costo / (costo - 10)".to_string();
    b.execute(Command::SetCostFormula { kind: K::Material, part: CostPart::National, expression }).unwrap();
    let row = one(&b, &o, "X");
    let fails = |n: &Notice| matches!(n, Notice::FinalCost { from: Ok(_), to: Err(_), .. });
    assert!(row.outcome == Outcome::Copy && row.notices.iter().any(fails), "{:?}", row.notices);
}

/// T‑3: dos precios del mismo día no son «más viejo».
#[test]
fn the_same_date_is_not_older() {
    let d = dir();
    let mut a = mxn("A");
    add(&mut a, material("X", dec!(10)));
    let o = as_project(&mut a, &d.path().join("a.neodapus"));
    let mut b = mxn("B");
    add(&mut b, material("X", dec!(12)));
    assert_eq!(one(&b, &o, "X").notices, []);
}

/// T‑4: un recurso con solo un documento adjunto también lo dice.
#[test]
fn an_attachment_alone_is_said() {
    let d = dir();
    let mut a = mxn("A");
    let id = add(&mut a, material("X", dec!(10)));
    let mut o = as_project(&mut a, &d.path().join("a.neodapus"));
    let file = Attachment {
        id: 0,
        owner: AttachmentOwner::Resource(id),
        file_name: "ficha.pdf".into(),
        media_type: "application/pdf".into(),
        hash_algorithm: "sha256".into(),
        hash: "x".into(),
        added: now(),
        description: String::new(),
        data: AttachmentBlob::new(vec![1, 2, 3]),
    };
    o.catalog.attachments.add(file).unwrap();
    let said = one(&mxn("B"), &o, "X").notices;
    assert_eq!(said, [Notice::Documents { count: 1, bytes: 3, brought: false }]);
}

/// T‑5: una familia con un nombre que aquí no cabe se rechaza desde la vista previa.
#[test]
fn a_family_name_that_does_not_fit_is_refused_in_the_preview() {
    let d = dir();
    let mut a = mxn("A");
    let f = family(&mut a, None, "Corta");
    add(&mut a, Resource { family: Some(f), ..material("X", dec!(10)) });
    let mut o = as_project(&mut a, &d.path().join("a.neodapus"));
    let mut items = o.catalog.families.all().to_vec();
    items[0].name = "N".repeat(MAX_FAMILY_CHARS + 1);
    o.catalog.families = FamilyTree::from_stored(items).unwrap();
    let Outcome::Refused(why) = one(&mxn("B"), &o, "X").outcome else { panic!("no se rechazó") };
    assert!(why.iter().any(|w| w.contains("familia")), "{why:?}");
}

/// T‑6: una biblioteca abierta rechaza una copia con liga al ejecutarla, no hasta guardar.
#[test]
fn an_open_library_refuses_a_copy_with_links() {
    let d = dir();
    let mut a = mxn("A");
    add(&mut a, material("X", dec!(10)));
    let from = as_library(&a, &d.path().join("a.neodapuslib"), "A");
    let empty = as_library(&mxn("B"), &d.path().join("b.neodapuslib"), "B");
    let mut lib = Session::open_library(&SqliteLibraryStore, &empty.path).unwrap();
    let cmd = command(lib.doc(), true, &[from.source()], &[from.pick("X")], false, now()).unwrap();
    assert!(lib.execute(cmd).unwrap_err().to_string().contains("liga"));
    assert!(lib.doc().catalog.resources.all().is_empty());
}

/// B‑06: si el archivo de la biblioteca abierta quedó vacío por fuera, guardar conserva su
/// identidad y las ligas la reconocen.
#[test]
fn an_emptied_library_keeps_its_identity_when_saved() {
    let d = dir();
    let p = d.path().join("l.neodapuslib");
    let info = LibraryInfo { name: "L".into(), description: String::new() };
    let doc = LibraryDocument {
        info,
        catalog: Catalog { currencies: mxn("x").doc().catalog.currencies.clone(), ..Default::default() },
    };
    let mut s = Session::create_library(&SqliteLibraryStore, &p, &doc).unwrap();
    add(&mut s, material("X", dec!(1)));
    let uid = s.library_uid().unwrap().to_string();
    std::fs::write(&p, b"").unwrap();
    s.save_library(&SqliteLibraryStore).unwrap();
    let id = LibraryStore::identity(&SqliteLibraryStore, &p).unwrap();
    assert_eq!((id.file_uid, id.resources), (uid, 1));
    add(&mut s, material("Y", dec!(1)));
    s.save_library(&SqliteLibraryStore).unwrap();
    assert_eq!(open_library(&p).catalog.resources.all().len(), 2);
}

/// B‑07: un costo que no cabe con el tipo de cambio de aquí se dice en la vista previa, con
/// su recurso, y los demás se copian.
#[test]
fn a_cost_out_of_range_is_refused_alone() {
    let d = dir();
    let mut a = mxn("A");
    let big = Some(price(None, Some(dec!(900000000)), 10));
    add(&mut a, Resource { price: big, ..material("GRANDE", dec!(1)) });
    add(&mut a, material("BIEN", dec!(1)));
    let o = as_project(&mut a, &d.path().join("a.neodapus"));
    let small = || project("B", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.0000001))));
    let mut b = small();
    assert!(matches!(&one(&b, &o, "GRANDE").outcome, Outcome::Refused(w) if w[0].contains("tipos de cambio")));
    let picks = [o.pick("GRANDE"), o.pick("BIEN")];
    b.execute(command(b.doc(), true, &[o.source()], &picks, true, now()).unwrap()).unwrap();
    assert_eq!(b.doc().catalog.resources.all().len(), 1);
    // Al actualizar uno que ya existe, y al comparar, igual.
    let mut b = small();
    let id = add(&mut b, material("GRANDE", dec!(3)));
    let row = one(&b, &o, "GRANDE");
    assert!(matches!(&row.outcome, Outcome::Exists { cannot_update: Some(w), .. } if w.contains("tipos de cambio")));
    let (x, r) = (b.doc().catalog.resources.get(id).unwrap(), &o.catalog.resources.all()[0]);
    let row = compare::pair(b.doc(), &o.source(), x, Some(r), false);
    assert_eq!(row.available().count(), 0, "{row:?}");
}

/// B‑09: el comando vuelve a comprobar que el precio es de ese recurso y la liga, de ese
/// archivo, aunque se arme a mano.
#[test]
fn a_command_made_by_hand_is_checked_too() {
    let d = dir();
    let (mut a, mut b) = (mxn("A"), mxn("B"));
    add(&mut a, material("X", dec!(90)));
    add(&mut b, material("X", dec!(100)));
    let other = add(&mut b, material("OTRO", dec!(7)));
    let o = as_project(&mut a, &d.path().join("a.neodapus"));
    let lib = as_library(&a, &d.path().join("a.neodapuslib"), "A");
    let pick = Pick { update_price: true, ..o.pick("X") };
    let make = |b: &Session| match command(b.doc(), true, &[o.source()], &[pick], false, now()) {
        Some(Command::ImportResources(i)) => i,
        other => panic!("{other:?}"),
    };
    let before = b.doc().clone();
    let mut wrong = make(&b);
    let expected = Box::new(b.doc().catalog.resources.get(other).unwrap().clone());
    wrong.items[0].action = ImportAction::SetPrice { expected, missing: None };
    let e = b.execute(Command::ImportResources(wrong)).unwrap_err().to_string();
    assert!(e.contains("no es el mismo recurso"), "{e}");
    let mut linked = make(&b);
    linked.items[0].link = link(&lib.name, &lib.catalog.resources.all()[0], now());
    let e = b.execute(Command::ImportResources(linked)).unwrap_err().to_string();
    assert!(e.contains("la liga"), "{e}");
    assert_eq!(*b.doc(), before);
}

/// Solo se comparan los que vinieron de esa biblioteca, y un homologado no sale.
#[test]
fn only_those_of_the_library_are_compared() {
    let d = dir();
    let mut a = mxn("A");
    let _ = ["X", "Y"].map(|c| add(&mut a, material(c, dec!(10))));
    let (l, m) =
        (as_library(&a, &d.path().join("l.neodapuslib"), "L"), as_library(&a, &d.path().join("m.neodapuslib"), "M"));
    let mut b = mxn("B");
    b.save_as(&SqliteStore, &d.path().join("b.neodapus")).unwrap();
    let copy = |b: &mut Session, o: &Origin, code| {
        b.execute(command(b.doc(), true, &[o.source()], &[o.pick(code)], false, now()).unwrap()).unwrap()
    };
    copy(&mut b, &l, "X");
    copy(&mut b, &m, "Y");
    let codes = |doc: &neodapus_app::ProjectDocument, o: &Origin| {
        compare::linked(doc, &o.source()).iter().map(|r| r.code.clone()).collect::<Vec<_>>()
    };
    assert_eq!((codes(b.doc(), &l), codes(b.doc(), &m)), (vec!["X".to_string()], vec!["Y".to_string()]));
    let mut doc = b.doc().clone();
    let mut all = doc.catalog.resources.all().to_vec();
    (all[0].status, all[0].merged_into) = (ResourceStatus::Merged, Some(all[1].id));
    doc.catalog.resources = ResourceCatalog::from_stored(all, Default::default()).unwrap();
    assert!(codes(&doc, &l).is_empty());
}
