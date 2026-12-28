//! Valores de campos personalizados y documentos que van de un archivo a otro
//! (`docs/PLAN_M1.2.8.md` §4.6; casos CT‑01 a CT‑07a, CA‑05a, CA‑05b, CA‑09 y CM‑02). Lo
//! esperado está escrito a mano y se lee del archivo guardado.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use neodapus_app::carry::{self, Carry, Fate, ValueFate};
use neodapus_app::compare::{self, Answers, Choice, Datum, Found};
use neodapus_app::send::{self, Item};
use neodapus_app::sources::{ALL_DATED, Book};
use neodapus_app::task::Control;
use neodapus_app::transfer::{self, Notice, Outcome, Pick, PreviewRow, Source, SourceName};
use neodapus_app::{Command, LibraryDocument, ProjectDocument, Session, catalog_fields};
use neodapus_domain::ResourceFieldKind as F;
use neodapus_domain::ResourceValue as V;
use neodapus_domain::*;
use rust_decimal_macros::dec;

use crate::fault::testing::unreadable;
use crate::testkit::*;
use crate::tests_documents::{attach, check, extension, pdf, replace_content};
use crate::tests_format9::{documents, open, previous, save};
use crate::tests_migration::user_version;
use crate::{SqliteLibraryStore, SqliteSourceStore, SqliteStore};
use FileKind::{Library, Project};

const MATERIAL: ResourceKind = ResourceKind::Material;

fn field(name: &str, kind: F) -> ResourceField {
    ResourceField::new(None, name, kind)
}
fn text(name: &str, length: i64) -> ResourceField {
    ResourceField { max_length: Some(length), ..field(name, F::Text) }
}
fn money_field(name: &str, code: &str) -> ResourceField {
    ResourceField { format: FieldFormat::Currency, currency: code.into(), ..field(name, F::Number) }
}
fn t(text: &str) -> V {
    V::Text(text.into())
}

/// Un archivo con esos campos y un material por cada lista de valores: (lugar del campo, valor).
struct Site {
    dir: tempfile::TempDir,
    kind: FileKind,
    path: PathBuf,
    s: Session,
    fields: Vec<u64>,
}

fn site(kind: FileKind, fields: &[ResourceField], resources: &[(&str, &[(usize, V)])]) -> Site {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("archivo.{}", extension(kind)));
    let mut c = Catalog::default();
    let ids: Vec<u64> = fields.iter().map(|f| c.fields.add(f.clone()).unwrap()).collect();
    for (i, (code, values)) in resources.iter().enumerate() {
        let values = values.iter().map(|(at, v)| (ids[*at], v.clone())).collect();
        add(&mut c, Resource { values, ..res(1 + i as u64, MATERIAL, code) });
    }
    let mut s = match kind {
        Project => {
            let mut s = Session::from_document(project(c), None);
            s.save_as(&SqliteStore, &path).unwrap();
            s
        }
        Library => {
            let info = LibraryInfo { name: "Maestra".into(), description: String::new() };
            Session::create_library(&SqliteLibraryStore, &path, &LibraryDocument { info, catalog: c }).unwrap()
        }
    };
    save(kind, &mut s).unwrap();
    Site { dir, kind, path, s, fields: ids }
}

impl Site {
    fn save(&mut self) {
        save(self.kind, &mut self.s).unwrap();
    }
    fn book(&self) -> Book {
        Book::read(&SqliteSourceStore, &self.path).unwrap()
    }
    fn doc(&self) -> &ProjectDocument {
        self.s.doc()
    }
    /// Los valores de un material como quedaron en el archivo, por el nombre de su campo.
    fn stored(&mut self, code: &str) -> BTreeMap<String, V> {
        self.save();
        let s = open(self.kind, &self.path);
        let c = &s.doc().catalog;
        let r = c.resources.get(id_of(c, MATERIAL, code)).unwrap();
        r.values.iter().map(|(id, v)| (c.fields.get(*id).unwrap().name.clone(), v.clone())).collect()
    }
    /// Copia esos materiales como lo hace la ventana: vista previa, documentos y comando.
    fn copy(&mut self, from: &Book, carry: &Carry, codes: &[&str]) -> (Vec<PreviewRow>, Result<(), String>) {
        let source = Source { carry, ..from.source() };
        let picks: Vec<Pick> = codes.iter().map(|c| Pick::new(0, id_of(source.catalog, MATERIAL, c))).collect();
        let rows = transfer::preview(self.doc(), &[source], &picks);
        let cmd = transfer::command(self.doc(), self.kind == Project, &[source], &picks, true, at(9)).unwrap();
        let Command::ImportResources(mut i) = cmd else { panic!("no es una copia") };
        let done = i.prepare(&Control::new());
        let done = done.and_then(|()| self.s.execute(Command::ImportResources(i)).map(drop).map_err(|e| e.to_string()));
        (rows, done)
    }
}

fn picked(pairs: &[(u64, u64)]) -> Carry {
    Carry { fields: pairs.iter().map(|(from, to)| ((*from, MATERIAL), *to)).collect(), ..Carry::default() }
}

fn stays(rows: &[PreviewRow]) -> Vec<String> {
    let one = |n: &Notice| if let Notice::ValueStays { .. } = n { Some(n.to_string()) } else { None };
    rows.iter().flat_map(|r| r.notices.iter().filter_map(one)).collect()
}

fn values(pairs: &[(&str, V)]) -> BTreeMap<String, V> {
    pairs.iter().map(|(n, v)| (n.to_string(), v.clone())).collect()
}

/// CT‑01.
#[test]
fn a_name_with_another_letter_is_chosen_by_hand() {
    let n = |v: i64| V::Number(v.into());
    let year: [(usize, V); 1] = [(0, n(2026))];
    let from = site(Project, &[field("Año", F::Number)], &[("A", &year), ("B", &year), ("C", &year)]);
    for kind in [Project, Library] {
        let mut to = site(kind, &[field("Ano", F::Number)], &[]);
        let (rows, done) = to.copy(&from.book(), &Carry::default(), &["A"]);
        done.unwrap();
        assert_eq!(
            stays(&rows),
            ["«Año» no pasa: elija a qué campo va; se parece a «Ano», pero no es el mismo nombre"]
        );
        assert_eq!(to.stored("A"), values(&[]));
        to.s.undo().unwrap();
        let before = to.doc().clone();
        let carry = picked(&[(from.fields[0], to.fields[0])]);
        let (rows, done) = to.copy(&from.book(), &carry, &["A", "B", "C"]);
        done.unwrap();
        assert!(stays(&rows).is_empty());
        for code in ["A", "B", "C"] {
            assert_eq!(to.stored(code), values(&[("Ano", n(2026))]));
        }
        to.s.undo().unwrap();
        assert!(to.doc().catalog.resources.all() == before.catalog.resources.all(), "un solo Ctrl+Z");
    }
}

/// CT‑02.
#[test]
fn capitals_match_and_accents_do_not() {
    let from = site(Project, &[text("CALIBRE", 20), text("Límite", 20)], &[("A", &[(0, t("12")), (1, t("alto"))])]);
    let mut to = site(Project, &[text("Calibre", 20), text("Limite", 20)], &[]);
    let (rows, done) = to.copy(&from.book(), &Carry::default(), &["A"]);
    done.unwrap();
    let said = stays(&rows);
    assert!(said.len() == 1 && said[0].contains("«Límite» no pasa: elija a qué campo va"), "{said:?}");
    assert_eq!(to.stored("A"), values(&[("Calibre", t("12"))]));
}

/// CT‑02a: el otro archivo trae dos con el mismo nombre, uno general y uno de Materiales. Aquí
/// hay uno solo y no se sabe cuál de los dos es: se pregunta por los dos (D‑190).
#[test]
fn two_with_the_same_name_in_the_other_file_are_never_told_apart_by_order() {
    let mine = ResourceField { scope: Some(MATERIAL), ..text("calibre", 20) };
    let mut from = site(
        Project,
        &[text("Calibre", 20), text("Norma", 20)],
        &[("A", &[(0, t("12")), (1, t("NMX"))]), ("B", &[(0, t("14"))])],
    );
    let mut doc = from.doc().clone();
    let second = doc.catalog.fields.add(mine).unwrap();
    let mut all = doc.catalog.resources.all().to_vec();
    all[0].values.insert(second, t("10"));
    doc.catalog.resources = ResourceCatalog::from_stored(all, Default::default()).unwrap();
    from.s = Session::from_document(doc, None);
    from.s.save_as(&SqliteStore, &from.path).unwrap();
    let book = from.book();

    let mut to = site(Project, &[text("Calibre", 20), text("Norma", 20)], &[]);
    let (rows, done) = to.copy(&book, &Carry::default(), &["A", "B"]);
    done.unwrap();
    let said = stays(&rows);
    assert_eq!(said.len(), 3, "los dos de A y el de B, aunque B solo tenga uno: {said:?}");
    assert!(said.iter().all(|x| x.contains("elija a qué campo va: hay más de uno con ese nombre")), "{said:?}");
    assert_eq!(to.stored("A"), values(&[("Norma", t("NMX"))]));
    assert_eq!(to.stored("B"), values(&[]));
    to.s.undo().unwrap();
    let (rows, done) = to.copy(&book, &picked(&[(second, to.fields[0])]), &["A"]);
    done.unwrap();
    assert_eq!(stays(&rows).len(), 1);
    assert_eq!(to.stored("A"), values(&[("Calibre", t("10")), ("Norma", t("NMX"))]), "llega el elegido");
}

/// CT‑03 y CT‑05: otro tipo, otro formato u otra moneda no pasan ni elegidos a mano.
#[test]
fn another_type_format_or_currency_never_passes() {
    let percent = |name| ResourceField { format: FieldFormat::Percent, ..field(name, F::Number) };
    let from = site(
        Project,
        &[text("Calibre", 20), field("Merma", F::Number), money_field("Flete", "USD")],
        &[("A", &[(0, t("12")), (1, V::Number(dec!(12.5))), (2, V::Number(dec!(3)))])],
    );
    for by_hand in [false, true] {
        let mut to = site(Project, &[field("Calibre", F::Number), percent("Merma"), money_field("Flete", "MXN")], &[]);
        let carry = match by_hand {
            true => picked(&from.fields.iter().copied().zip(to.fields.iter().copied()).collect::<Vec<_>>()),
            false => Carry::default(),
        };
        let (rows, done) = to.copy(&from.book(), &carry, &["A"]);
        done.unwrap();
        let said = stays(&rows);
        assert_eq!(said.len(), 3, "{said:?}");
        assert!(said[0].contains("«Calibre»") && said[1].contains("«Merma»"), "{said:?}");
        assert!(said[2].contains("USD") && said[2].contains("MXN"), "{said:?}");
        assert_eq!(to.stored("A"), values(&[]));
    }
}

/// CT‑04, CT‑04a y CT‑04d: cabe completo o no pasa, y se dicen las dos medidas.
#[test]
fn a_text_that_does_not_fit_is_named_and_never_cut() {
    let long = |n: usize| t(&"ñ".repeat(n));
    for (length, fits, over) in [(50, 50, 60), (256, 256, 257), (2000, 2000, 2001)] {
        let mut from = site(Project, &[text("Norma", 2000)], &[("CABE", &[(0, long(fits))]), ("NO", &[(0, t("x"))])]);
        // Uno más largo que lo que admite el campo solo puede venir de otro programa.
        from.save();
        let raw = "ñ".repeat(over);
        tamper(&from.path, &format!("UPDATE resource_value SET value = '{raw}' WHERE value = 'x'"));
        let mut to = site(Library, &[text("Norma", length)], &[]);
        let (rows, done) = to.copy(&from.book(), &Carry::default(), &["CABE", "NO"]);
        done.unwrap();
        let said = stays(&rows);
        assert!(said.len() == 1 && said[0].contains(&over.to_string()) && said[0].contains(&length.to_string()));
        assert_eq!(to.stored("CABE"), values(&[("Norma", long(fits))]));
        assert_eq!(to.stored("NO"), values(&[]));
    }
}

/// CT‑06: copiar no crea campos; importar la definición es otra operación, con su Ctrl+Z.
#[test]
fn a_missing_definition_is_imported_apart() {
    let from = site(Library, &[text("Norma", 30)], &[("A", &[(0, t("NMX"))]), ("B", &[(0, t("NOM"))])]);
    let mut to = site(Project, &[], &[]);
    let book = from.book();
    let (rows, done) = to.copy(&book, &Carry::default(), &["A"]);
    done.unwrap();
    assert_eq!(stays(&rows), ["«Norma» no pasa: ese campo no existe aquí"]);
    assert!(to.doc().catalog.fields.is_empty());
    let source = [book.source()];
    let picks = [Pick::new(0, id_of(source[0].catalog, MATERIAL, "B"))];
    let rows = transfer::preview(to.doc(), &source, &picks);
    let report = carry::field_report(&to.doc().catalog, &source, &rows);
    assert_eq!((report.len(), report[0].passes, report[0].missing), (1, 0, true));
    let missing = carry::missing_definitions(&report, 0);
    assert_eq!(missing, BTreeSet::from([from.fields[0]]));
    let cmd = catalog_fields::import(&to.doc().catalog, source[0].catalog, &missing).unwrap();
    to.s.execute(cmd).unwrap();
    let (rows, done) = to.copy(&book, &Carry::default(), &["B"]);
    done.unwrap();
    assert!(stays(&rows).is_empty());
    let made = to.doc().catalog.fields.all()[0].clone();
    assert_eq!((made.name.as_str(), made.kind, made.max_length), ("Norma", F::Text, Some(30)));
    assert_eq!((to.stored("A"), to.stored("B")), (values(&[]), values(&[("Norma", t("NOM"))])));
    to.s.undo().unwrap();
    assert_eq!((to.doc().catalog.fields.all().len(), to.doc().catalog.resources.all().len()), (1, 1));
    to.s.undo().unwrap();
    assert!(to.doc().catalog.fields.is_empty());
}

/// Los campos de cada lado, los valores y cuáles pasan solos.
type Ten = (Vec<ResourceField>, Vec<ResourceField>, Vec<(usize, V)>, Vec<usize>);

/// Los diez de CT‑07, cada uno con su diferencia.
fn ten() -> Ten {
    let percent = |name| ResourceField { format: FieldFormat::Percent, ..field(name, F::Number) };
    let of = |f: ResourceField, kind| ResourceField { scope: Some(kind), ..f };
    let n = |v| V::Number(v);
    let rows = [
        (text("Norma", 20), text("NORMA", 10), t("NMX"), true),
        (text("Marca", 20), text("Marca", 3), t("Condumex"), false),
        (text("Año", 20), text("Ano", 20), t("2026"), false),
        (text("Color", 20), field("Color", F::Flag), t("rojo"), false),
        (field("Peso neto", F::Number), field("peso neto", F::Number), n(dec!(1.23456789)), true),
        (field("Merma", F::Number), percent("Merma"), n(dec!(12.5)), false),
        (money_field("Flete", "USD"), money_field("Flete", "MXN"), n(dec!(9)), false),
        (money_field("Maniobra", "MXN"), money_field("Maniobra", "MXN"), n(dec!(7.5)), true),
        (field("Revisado", F::Flag), field("Revisado", F::Flag), V::Flag(true), true),
        (field("Vence", F::Date), of(field("Vence", F::Date), ResourceKind::Tool), V::Date(day(5)), false),
    ];
    let passes = (0..10).filter(|i| rows[*i].3).collect();
    let (mut own, mut other, mut values) = (Vec::new(), Vec::new(), Vec::new());
    for (i, (a, b, v, _)) in rows.into_iter().enumerate() {
        own.push(a);
        other.push(b);
        values.push((i, v));
    }
    (own, other, values, passes)
}

/// CT‑07, de otra obra, de la biblioteca y hacia ella.
#[test]
fn copying_never_changes_a_definition() {
    let (own, other, all, passes) = ten();
    for (a, b) in [(Project, Project), (Library, Project), (Project, Library)] {
        let from = site(a, &own, &[("A", &all)]);
        let mut to = site(b, &other, &[]);
        let before = to.doc().catalog.fields.clone();
        let (rows, done) = to.copy(&from.book(), &Carry::default(), &["A"]);
        done.unwrap();
        assert_eq!(stays(&rows).len(), 10 - passes.len());
        assert!(to.doc().catalog.fields == before);
        let wanted: BTreeMap<String, V> = passes.iter().map(|i| (other[*i].name.clone(), all[*i].1.clone())).collect();
        assert_eq!(to.stored("A"), wanted);
        assert!(open(b, &to.path).doc().catalog.fields == before);
    }
}

/// Dos campos no van al mismo; elegir uno a mano no le quita su lugar al que coincide.
#[test]
fn two_fields_never_go_to_the_same_one() {
    let from = site(Project, &[text("Clase", 20), text("Norma", 20)], &[("A", &[(0, t("uno")), (1, t("dos"))])]);
    let mut to = site(Project, &[text("Norma", 20)], &[]);
    let carry = picked(&[(from.fields[0], to.fields[0])]);
    let (rows, done) = to.copy(&from.book(), &carry, &["A"]);
    done.unwrap();
    assert_eq!(rows[0].values[0].fate, Fate::Taken { to: to.fields[0], by: from.fields[1] });
    assert_eq!(stays(&rows), ["«Clase» no pasa: a «Norma» ya va «Norma»"]);
    assert_eq!(to.stored("A"), values(&[("Norma", t("dos"))]));
}

/// Con dos campos del mismo nombre, que solo trae un archivo anterior, no se elige uno.
#[test]
fn two_fields_with_the_same_name_are_never_guessed() {
    let from = site(Project, &[text("Calibre", 20)], &[("A", &[(0, t("12"))])]);
    let of = |scope| ResourceField { scope, ..text("Calibre", 20) };
    let mut to = site(Project, &[of(None), of(Some(MATERIAL))], &[]);
    let (rows, done) = to.copy(&from.book(), &Carry::default(), &["A"]);
    done.unwrap();
    assert_eq!(stays(&rows), ["«Calibre» no pasa: elija a qué campo va: hay más de uno con ese nombre"]);
    assert_eq!(to.stored("A"), values(&[]));
}

/// El comando vuelve a revisar: una definición que cambió después de la vista previa.
#[test]
fn a_definition_that_changed_meanwhile_stops_the_copy() {
    let from = site(Project, &[text("Norma", 20)], &[("A", &[(0, t("NMX"))])]);
    let mut to = site(Project, &[text("Norma", 20)], &[]);
    let (book, pick) = (from.book(), Pick::new(0, ResourceId(1)));
    let cmd = transfer::command(to.doc(), true, &[book.source()], &[pick], true, at(9)).unwrap();
    let new = ResourceField { comment: "otra".into(), ..to.doc().catalog.fields.all()[0].clone() };
    to.s.execute(Command::SetCatalogField { field: Box::new(new), confirmed: true }).unwrap();
    let e = to.s.execute(cmd).unwrap_err().to_string();
    assert!(e.contains("«Norma» cambió mientras se veía la copia"), "{e}");
    assert!(to.doc().catalog.resources.all().is_empty());
}

// ---------------------------------------------------------------- documentos

fn with_documents(carry: bool) -> Carry {
    Carry { documents: carry, ..Carry::default() }
}

/// Los documentos del recurso llegan byte por byte, con su nombre y su descripción, y solo
/// los suyos. Sin marcar, se dice que se quedan.
#[test]
fn the_documents_of_a_resource_travel_only_if_asked() {
    let bytes = [pdf(31, 90_000), pdf(32, 400_001), pdf(33, 7_000)];
    for (a, b) in [(Project, Library), (Library, Project), (Project, Project)] {
        let mut from = site(a, &[], &[("A", &[]), ("B", &[])]);
        attach(&mut from.s, "A", "Ficha técnica Ñ.pdf", &bytes[0]);
        let id = attach(&mut from.s, "A", "dos.pdf", &bytes[1]);
        attach(&mut from.s, "B", "de otro.pdf", &bytes[2]);
        from.s.execute(Command::DescribeAttachment { id, text: "Certificado".into() }).unwrap();
        from.save();
        let raw = documents(&from.path);
        let mut to = site(b, &[], &[]);
        let book = from.book();
        let (rows, done) = to.copy(&book, &with_documents(false), &["A"]);
        done.unwrap();
        assert_eq!(rows[0].notices.last().unwrap().to_string(), "se copia sin sus 2 documentos (478.5 KB)");
        assert!(to.doc().catalog.attachments.all().is_empty());
        to.s.undo().unwrap();
        let (rows, done) = to.copy(&book, &with_documents(true), &["A"]);
        done.unwrap();
        assert!(rows[0].notices.last().unwrap().to_string().starts_with("se copia con sus 2 documentos"));
        to.save();
        // Lo que llegó no depende del otro archivo.
        drop(book);
        let made = documents(&to.path);
        assert_eq!(made.len(), 2);
        for ((_, card, data), (_, old, whole)) in made.iter().zip(&raw) {
            assert!(data == whole);
            // Dueño, nombre, tipo, tamaño, huella y descripción.
            assert_eq!((&card[4..9], &card[10]), (&old[4..9], &old[10]));
        }
        let s = open(b, &to.path);
        for (a, b) in s.doc().catalog.attachments.all().iter().zip(&bytes) {
            check(&s, a.id, b);
        }
        assert!(documents(&from.path) == raw);
        // Un solo Ctrl+Z quita el recurso y sus documentos.
        to.s.undo().unwrap();
        assert!(to.doc().catalog.attachments.all().is_empty() && to.doc().catalog.resources.all().is_empty());
        to.s.redo().unwrap();
        assert_eq!(to.doc().catalog.attachments.all().len(), 2);
    }
}

/// CA‑05a y CA‑05b: con uno alterado no se copia nada; sin marcar, sí. CA‑09: lo mismo con
/// uno que no se puede leer.
#[test]
fn a_damaged_document_stops_the_whole_copy() {
    let (good, bad) = (pdf(41, 60_000), pdf(42, 500_000));
    for b in [Project, Library] {
        for damage in ["más corto", "otros bytes", "ilegible"] {
            let mut from = site(Project, &[], &[("A", &[]), ("B", &[])]);
            attach(&mut from.s, "A", "bien.pdf", &good);
            let id = attach(&mut from.s, "B", "mal.pdf", &bad);
            from.save();
            let mut other = bad.clone();
            other[400_000] ^= 1;
            match damage {
                "más corto" => replace_content(&from.path, id, &bad[..450_000]),
                "otros bytes" => replace_content(&from.path, id, &other),
                _ => unreadable(Some((id as i64, 262_144))),
            }
            let raw = std::fs::read(&from.path).unwrap();
            let mut to = site(b, &[], &[]);
            let before = std::fs::read(&to.path).unwrap();
            let (_, done) = to.copy(&from.book(), &with_documents(true), &["A", "B"]);
            let e = done.unwrap_err();
            assert!(e.contains("«B»") && e.contains("mal.pdf"), "{damage}: {e}");
            assert!(to.doc().catalog.resources.all().is_empty() && !to.s.is_dirty());
            assert!(std::fs::read(&to.path).unwrap() == before);
            let (_, done) = to.copy(&from.book(), &with_documents(false), &["A", "B"]);
            done.unwrap();
            unreadable(None);
            to.save();
            assert_eq!((to.doc().catalog.resources.all().len(), documents(&to.path).len()), (2, 0));
            assert!(std::fs::read(&from.path).unwrap() == raw, "el origen no cambia");
        }
    }
}

/// Sin leer los documentos no se copia, y lo que ya existe no los recibe.
#[test]
fn unread_documents_are_refused() {
    let mut from = site(Project, &[], &[("A", &[])]);
    attach(&mut from.s, "A", "uno.pdf", &pdf(51, 9_000));
    from.save();
    let (book, carry) = (from.book(), with_documents(true));
    let source = Source { carry: &carry, ..book.source() };
    let pick = Pick::new(0, ResourceId(1));
    let mut to = site(Project, &[], &[]);
    let cmd = transfer::command(to.doc(), true, &[source], &[pick], true, at(9)).unwrap();
    assert!(to.s.execute(cmd.clone()).unwrap_err().to_string().contains("falta comprobar los documentos"));
    // Cancelar mientras se leen no deja nada.
    let Command::ImportResources(mut i) = cmd else { panic!() };
    let control = Control::new();
    control.cancel();
    assert!(i.prepare(&control).unwrap_err().contains("canceló") && !i.documents_ready);
    // Al actualizar un precio no se traen.
    let mut to = site(Project, &[], &[("A", &[])]);
    let changed = Resource { price: Some(price("7")), ..to.doc().catalog.resources.all()[0].clone() };
    let set = Command::SetResource { resource: Box::new(changed), at: at(4), origin: PriceChange::Captured };
    to.s.execute(set).unwrap();
    let pick = Pick { update_price: true, ..pick };
    let Some(Command::ImportResources(i)) = transfer::command(to.doc(), true, &[source], &[pick], true, at(9)) else {
        panic!()
    };
    assert!(i.documents_ready && i.items[0].documents.is_empty() && i.items[0].values.is_empty());
}

/// Los que no caben se dicen antes de leerlos.
#[test]
fn documents_that_do_not_fit_are_counted_first() {
    let with = |size: u64| {
        let mut c = Catalog::default();
        let id = add(&mut c, res(1, MATERIAL, "A"));
        for i in 0..size.div_ceil(20) {
            let a = attachment(AttachmentOwner::Resource(id), &format!("{i}.pdf"), Vec::new());
            let data = AttachmentBlob::new(vec![0; 20 << 20]);
            c.attachments.add(Attachment { data, ..a }).unwrap();
        }
        c
    };
    let (from, to) = (with(200), project(with(120)));
    let name = SourceName::Project { name: "Otra".into() };
    let source = Source {
        name: &name,
        catalog: &from,
        has_currency: true,
        rounding: RoundingStrategy::default(),
        undated: &ALL_DATED,
        carry: &carry::NOTHING,
    };
    let empty = project(Catalog::default());
    let rows = transfer::preview(&empty, &[source], &[Pick::new(0, ResourceId(1))]);
    let totals = |here: &ProjectDocument| carry::DocumentTotals::of(&here.catalog, &rows);
    assert_eq!((totals(&empty).count, totals(&empty).bytes, totals(&empty).too_big()), (10, 200 << 20, None));
    let why = totals(&to).too_big().unwrap();
    assert!(why.contains("320.0 MB") && why.contains("se pasa por 20.0 MB"), "{why}");
}

/// CM‑02: enviar a una biblioteca de M1.2.7 la pasa a su formato nuevo en el mismo guardado,
/// con el valor y el documento.
#[test]
fn sending_upgrades_an_older_library_in_one_step() {
    let mut from = site(Project, &[text("Norma nueva", 20)], &[("ENVIADO", &[(0, t("NMX"))])]);
    let bytes = pdf(61, 80_000);
    attach(&mut from.s, "ENVIADO", "ficha.pdf", &bytes);
    from.save();
    let (_dir, path, [old, new]) = previous(Library);
    let uid = open(Library, &path).library_uid().unwrap().to_string();
    let library = open(Library, &path).doc().clone();
    let name = SourceName::Project { name: "Obra".into() };
    let carry = with_documents(true);
    let catalog = &from.doc().catalog;
    let rounding = RoundingStrategy::default();
    let source = Source { name: &name, catalog, has_currency: true, rounding, undated: &ALL_DATED, carry: &carry };
    let picks = [Pick::new(0, id_of(catalog, MATERIAL, "ENVIADO"))];
    let sent = send::review(&library, &uid, &source, &picks);
    let Item::New(row) = &sent[0].item else { panic!("{sent:?}") };
    assert_eq!((&row.outcome, row.documents), (&Outcome::Copy, (1, 80_000)));
    let commands = || send::commands(&library, &source, &sent, &Choice::new(), &Answers::new(), true, at(9));
    assert_eq!(send::document_bytes(&commands()), 80_000);
    let before = std::fs::read(&path).unwrap();
    let canceled = Control::new();
    canceled.cancel();
    assert!(send::write(&SqliteLibraryStore, &path, &uid, commands(), &canceled).is_err());
    assert!(std::fs::read(&path).unwrap() == before && user_version(&path) == old);
    let had = documents(&path).len();
    send::write(&SqliteLibraryStore, &path, &uid, commands(), &Control::new()).unwrap();
    assert_eq!(user_version(&path), new);
    let s = open(Library, &path);
    let c = &s.doc().catalog;
    let id = id_of(c, MATERIAL, "ENVIADO");
    let a = c.attachments.all().iter().find(|a| a.owner == AttachmentOwner::Resource(id)).unwrap();
    check(&s, a.id, &bytes);
    assert_eq!((documents(&path).len(), s.library_uid()), (had + 1, Some(uid.as_str())));
}

// ---------------------------------------------------------------- comparar

/// CT‑07a: la diferencia se ve sin marcar, los documentos solo se listan y nada cambia.
#[test]
fn comparing_shows_fields_and_documents_without_deciding() {
    let mut lib = site(
        Library,
        &[text("Norma", 20), text("Clase", 20), text("Solo allá", 20), field("Peso neto", F::Number)],
        &[("A", &[(0, t("NMX")), (2, t("x")), (3, V::Number(dec!(2)))])],
    );
    let (same, one, two) = (pdf(71, 5_000), pdf(72, 5_000), pdf(73, 6_000));
    for (name, b) in [("igual.pdf", &same), ("ficha.pdf", &one), ("allá.pdf", &two)] {
        attach(&mut lib.s, "A", name, b);
    }
    lib.save();
    let mut own = site(Project, &[text("Norma", 20), text("Clase", 20), field("Peso neto", F::Number)], &[]);
    own.copy(&lib.book(), &Carry::default(), &["A"]).1.unwrap();
    let c = &own.doc().catalog;
    let mut r = c.resources.get(id_of(c, MATERIAL, "A")).unwrap().clone();
    r.values.insert(own.fields[0], t("NOM"));
    r.values.insert(own.fields[1], t("propia"));
    own.s.execute(Command::SetResource { resource: Box::new(r), at: at(4), origin: PriceChange::Captured }).unwrap();
    for (name, b) in [("igual.pdf", &same), ("ficha.pdf", &two), ("aquí.pdf", &one)] {
        attach(&mut own.s, "A", name, b);
    }
    own.save();
    let files = [std::fs::read(&own.path).unwrap(), std::fs::read(&lib.path).unwrap()];
    let book = lib.book();
    let source = book.source();
    let rows = compare::linked(own.doc(), &source);
    let Found::Differences(d) = &rows[0].found else { panic!("{rows:?}") };
    let said: Vec<_> = d.iter().map(|d| (d.label.as_str(), d.here.as_str(), d.there.as_str())).collect();
    assert_eq!(
        said,
        [("Campo «Norma»", "NOM", "NMX"), ("Campo «Solo allá»", "—", "x"), ("Campo «Clase»", "propia", "—")]
    );
    assert_eq!(d[1].blocked.as_deref(), Some("ese campo no existe aquí"));
    // Los documentos: tres y tres, sin decir que sean los mismos.
    let id = rows[0].target;
    let lists = [carry::listed(&own.doc().catalog, id), carry::listed(source.catalog, rows[0].source.unwrap())];
    let names = lists.map(|l| l.into_iter().map(|(n, _, size)| (n, size)).collect::<Vec<_>>());
    let n = |a: &str, s: u64| (a.to_string(), s);
    assert_eq!(names[0], [n("igual.pdf", 5_000), n("ficha.pdf", 6_000), n("aquí.pdf", 5_000)]);
    assert_eq!(names[1], [n("igual.pdf", 5_000), n("ficha.pdf", 5_000), n("allá.pdf", 6_000)]);
    // Sin nada elegido no hay qué cambiar.
    assert!(compare::command(own.doc(), &source, &rows, &Choice::new(), &Answers::new(), true, at(9)).is_none());
    assert!(files == [std::fs::read(&own.path).unwrap(), std::fs::read(&lib.path).unwrap()]);
    // Solo pasa lo elegido: el valor de allá, y vaciar el que allá no tiene.
    let data = |d: &[Datum]| Choice::from([(id, d.iter().copied().collect())]);
    let run = |own: &mut Site, d: &[Datum]| {
        let cmd =
            compare::command(own.doc(), &source, &rows, &data(d), &Answers::new(), true, at(9)).expect("cambia algo");
        own.s.execute(cmd).unwrap();
    };
    let weight = ("Peso neto", V::Number(dec!(2)));
    let (norma, clase) = (Datum::Field(own.fields[0]), Datum::Field(own.fields[1]));
    run(&mut own, &[norma]);
    assert_eq!(own.stored("A"), values(&[("Norma", t("NMX")), ("Clase", t("propia")), weight.clone()]));
    own.s.undo().unwrap();
    run(&mut own, &[norma, clase]);
    assert_eq!(own.stored("A"), values(&[("Norma", t("NMX")), weight.clone()]));
    own.s.undo().unwrap();
    assert_eq!(own.stored("A"), values(&[("Norma", t("NOM")), ("Clase", t("propia")), weight]));
    // Lo que no se puede pasar no pasa aunque se pida.
    let cmd = compare::command(own.doc(), &source, &rows, &data(&[Datum::Stays(3)]), &Answers::new(), true, at(9));
    assert!(cmd.is_none());
}

/// Elegido a mano, el campo se compara con el que se eligió.
#[test]
fn a_chosen_field_is_compared_with_the_chosen_one() {
    let lib = site(Library, &[text("Año", 20)], &[("A", &[(0, t("2026"))])]);
    let mut own = site(Project, &[text("Ano", 20)], &[]);
    let book = lib.book();
    own.copy(&book, &Carry::default(), &["A"]).1.unwrap();
    let one = |own: &Site, carry: &Carry| {
        let rows = compare::linked(own.doc(), &Source { carry, ..book.source() });
        let d = &rows[0].differences()[0];
        (d.datum, d.label.clone(), d.blocked.is_some(), rows[0].values.clone())
    };
    let (from, to) = (lib.fields[0], own.fields[0]);
    let asks = vec![ValueFate { field: from, fate: Fate::Choose { similar: Some(to) } }];
    assert_eq!(one(&own, &Carry::default()), (Datum::Stays(from), "Campo «Año»".into(), true, asks));
    let passes = vec![ValueFate { field: from, fate: Fate::Passes(to) }];
    assert_eq!(one(&own, &picked(&[(from, to)])), (Datum::Field(to), "Campo «Ano»".into(), false, passes));
}

/// Vacío allá, el campo que solo se parece no propone vaciar el de aquí. El elegido sí.
#[test]
fn an_empty_one_that_only_looks_alike_never_clears_mine() {
    let lib = site(Library, &[text("Año", 20)], &[("A", &[])]);
    let mut own = site(Project, &[text("Ano", 20)], &[]);
    let book = lib.book();
    own.copy(&book, &Carry::default(), &["A"]).1.unwrap();
    let c = &own.doc().catalog;
    let mut r = c.resources.get(id_of(c, MATERIAL, "A")).unwrap().clone();
    r.values.insert(own.fields[0], t("2026"));
    own.s.execute(Command::SetResource { resource: Box::new(r), at: at(4), origin: PriceChange::Captured }).unwrap();
    let found = |carry: &Carry| {
        let rows = compare::linked(own.doc(), &Source { carry, ..book.source() });
        rows[0].differences().iter().map(|d| (d.datum, d.there.clone())).collect::<Vec<_>>()
    };
    assert_eq!(found(&Carry::default()), []);
    let to = own.fields[0];
    assert_eq!(found(&picked(&[(lib.fields[0], to)])), [(Datum::Field(to), "—".to_string())]);
}

/// Lo elegido se olvida si el campo ya no es el mismo al leer otra vez el archivo.
#[test]
fn a_choice_is_forgotten_when_its_field_changes() {
    let with = |names: &[&str]| {
        let mut c = Catalog::default();
        names.iter().for_each(|n| _ = c.fields.add(text(n, 20)).unwrap());
        c
    };
    let (old, new, own) = (with(&["Uno", "Dos"]), with(&["Uno", "Otro"]), with(&["A", "B"]));
    let mut carry = picked(&[(1, 1), (2, 2)]);
    carry.keep_same((&old, &own), (&new, &own));
    assert_eq!(carry, picked(&[(1, 1)]));
    carry.keep_same((&new, &own), (&new, &with(&["C"])));
    assert_eq!(carry, Carry::default());
}

/// Un archivo que ya no está cuando se leen sus documentos: no se copia nada.
#[test]
fn a_file_that_is_gone_stops_the_copy() {
    let mut from = site(Project, &[], &[("A", &[])]);
    attach(&mut from.s, "A", "uno.pdf", &pdf(81, 9_000));
    from.save();
    let book = from.book();
    let path: &Path = &from.path;
    std::fs::rename(path, from.dir.path().join("otro lugar")).unwrap();
    let mut to = site(Project, &[], &[]);
    let (_, done) = to.copy(&book, &with_documents(true), &["A"]);
    assert!(done.unwrap_err().contains("uno.pdf"));
    assert!(to.doc().catalog.resources.all().is_empty() && !path.exists());
}

/// Si solo coinciden por la clave, un campo se ve distinto y no se puede pasar.
#[test]
fn a_match_by_code_does_not_pass_fields() {
    let own = site(Project, &[text("Norma", 20)], &[("A", &[(0, t("NOM"))])]);
    // Otra identidad con la misma clave.
    let mut lib = site(Library, &[text("Norma", 20)], &[("B", &[]), ("A", &[(0, t("NMX"))])]);
    lib.save();
    let name = SourceName::Project { name: "Obra".into() };
    let source = Source {
        name: &name,
        catalog: &own.doc().catalog,
        has_currency: true,
        rounding: RoundingStrategy::default(),
        undated: &ALL_DATED,
        carry: &carry::NOTHING,
    };
    let sent = send::review(lib.doc(), lib.s.library_uid().unwrap(), &source, &[Pick::new(0, ResourceId(1))]);
    let Item::There(row) = &sent[0].item else { panic!("{sent:?}") };
    let d = row.differences().iter().find(|d| d.datum == Datum::Field(lib.fields[0])).unwrap();
    assert_eq!((d.here.as_str(), d.there.as_str()), ("NMX", "NOM"));
    assert_eq!(d.blocked.as_deref(), Some("coinciden por la clave: solo se puede pasar el precio"));
    let choice = Choice::from([(row.target, BTreeSet::from([d.datum]))]);
    assert!(send::commands(lib.doc(), &source, &sent, &choice, &Answers::new(), true, at(9)).is_empty());
}

/// Decisión 24: al homologar se nombran los valores y los documentos que no pasan.
#[test]
fn what_stays_in_the_replaced_one_is_named() {
    let left = neodapus_app::merge::left_out;
    let mut s = site(
        Project,
        &[text("Norma", 20), text("Color", 20)],
        &[("A", &[(0, t("NMX")), (1, t("gris"))]), ("B", &[(1, t("azul"))]), ("C", &[])],
    );
    attach(&mut s.s, "A", "uno.pdf", &pdf(91, 900));
    attach(&mut s.s, "A", "dos.pdf", &pdf(92, 900));
    attach(&mut s.s, "B", "tres.pdf", &pdf(93, 900));
    let c = &s.doc().catalog;
    let of = |code: &str| left(c, c.resources.get(id_of(c, MATERIAL, code)).unwrap());
    let a = "Se quedan en «A» y ahí se consultan: los valores de los campos «Norma», «Color», y 2 documentos: \
             «uno.pdf», «dos.pdf».";
    let b = "Se quedan en «B» y ahí se consultan: el valor del campo «Color», y el documento «tres.pdf».";
    assert_eq!((of("A").as_deref(), of("B").as_deref(), of("C")), (Some(a), Some(b), None));
}
