//! Dos sesiones sobre el mismo archivo (C31 y D-061): nada que una haya guardado
//! se pierde cuando la otra, que no lo conoce, guarda después.
//!
//! En cada caso la sesión A y la B abren la misma obra, B guarda y A intenta
//! guardar. Se comprueba que A recibe un conflicto, que el archivo queda igual
//! **byte por byte**, que conserva todo lo de B y que A conserva lo suyo.

use std::path::{Path, PathBuf};

use neodapus_app::{Command, LibraryDocument, ProjectDocument, ProjectStore, SavedBase, Session};
use neodapus_domain::*;
use rusqlite::Connection;

use crate::testkit::*;
use crate::tests_in_place::{check_file, edit, open, set_codes};
use crate::tests_m11::rich_document;
use crate::{SqliteLibraryStore, SqliteStore};
use ResourceKind as K;

type Change<'a> = &'a dyn Fn(&mut Catalog);
type DocChange<'a> = &'a dyn Fn(&mut ProjectDocument);
/// Nombre, lo que hace la otra sesión y lo que debe nombrar el conflicto.
type Case = (&'static str, Box<dyn Fn(&mut Catalog)>, &'static str);
type DocCase = (&'static str, Box<dyn Fn(&mut ProjectDocument)>, &'static str);
type LibraryCase = (Box<dyn Fn(&mut LibraryDocument)>, &'static str);

/// El resultado de una operación del catálogo que la prueba no necesita.
fn done<T>(_: T) {}

const FOREIGN: &str = "otra sesión modificó este archivo";

fn mat(c: &Catalog, code: &str) -> ResourceId {
    id_of(c, K::Material, code)
}

/// Obra con filas en todas las tablas y un recurso cuyo precio no coincide con
/// su historial: al abrirla, la sesión real ya trae una corrección sin guardar
/// (RN-19), que es un cambio de catálogo sin relación con los de las pruebas.
fn shared_file() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("compartida.neodapus");
    // Presupuesto con campos propios, versiones, divisiones y logotipo.
    let ProjectDocument { info, catalog, .. } = project(rich_catalog(FileKind::Project));
    let mut doc = ProjectDocument { catalog, ..rich_document() };
    doc.info.financial = info.financial;
    let labor = ResourceList::Kind(ResourceKind::Labor);
    let columns = ResourceColumns::initial(labor).into_iter().rev().collect();
    doc.resource_columns.set(labor, columns).unwrap();
    SqliteStore.save(&path, &doc).unwrap();
    tamper(&path, "UPDATE resource SET cost_national = '1.25' WHERE code = 'L-AUX'");
    (dir, path)
}

fn orphans(c: &Connection) -> i64 {
    let broken: i64 = c.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r.get(0)).unwrap();
    let blobs: i64 = c
        .query_row(
            "SELECT (SELECT count(*) FROM attachment WHERE id NOT IN (SELECT attachment_id FROM attachment_blob))
                  + (SELECT count(*) FROM attachment_blob WHERE attachment_id NOT IN (SELECT id FROM attachment))",
            [],
            |r| r.get(0),
        )
        .unwrap();
    broken + blobs
}

/// Como [`assert_doc_conflict`], con cambios del catálogo.
fn assert_conflict(case: &str, theirs: Change<'_>, mine: Change<'_>, what: &str) {
    assert_doc_conflict(case, &|d| theirs(&mut d.catalog), &|d| mine(&mut d.catalog), what);
}

/// B hace `theirs` y guarda; A hace `mine` e intenta guardar. `what` es lo que
/// debe nombrar el conflicto.
fn assert_doc_conflict(case: &str, theirs: DocChange<'_>, mine: DocChange<'_>, what: &str) {
    let (_dir, path) = shared_file();
    let (a, b) = (open(&path), open(&path));
    // Una sesión real, con un cambio propio en el presupuesto y otro en el catálogo.
    let mut session = Session::open(&SqliteStore, &path).unwrap();
    let id = session.doc().budget.roots()[0];
    let text = NodeValue::Text("De la sesión A".into());
    session.execute(Command::SetField { id, field: NodeField::Description, value: text }).unwrap();
    let unsaved = session.doc().clone();
    assert_ne!(unsaved.catalog, a.doc.catalog, "trae la corrección de precio sin guardar");

    let mut b_doc = b.doc.clone();
    theirs(&mut b_doc);
    assert_ne!(b_doc, b.doc, "{case}: B cambia algo");
    assert!(SqliteStore.save_changes(&path, Some(&b), &b_doc).unwrap().incremental, "{case}");
    let bytes = std::fs::read(&path).unwrap();

    let untouched = |who: &str, e: String| {
        assert!(e.contains(FOREIGN) && e.contains(what), "{case} ({who}): {e}");
        assert!(e.contains("Abra nuevamente el archivo") && e.contains("sin guardar"), "{case} ({who}): {e}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{case} ({who}): el archivo no cambia ni un byte");
    };
    // A, con su propio cambio.
    let mut a_doc = a.doc.clone();
    mine(&mut a_doc);
    assert_ne!(a_doc, a.doc, "{case}: A cambia algo");
    let kept = a_doc.clone();
    untouched("almacén", SqliteStore.save_changes(&path, Some(&a), &a_doc).unwrap_err().0);
    assert_eq!(a_doc, kept);
    // A, como la usa el programa: con Guardar y con «Guardar como» sobre su archivo.
    untouched("Guardar", session.save(&SqliteStore).unwrap_err().to_string());
    untouched("Guardar como", session.save_as(&SqliteStore, &path).unwrap_err().to_string());
    assert!(session.is_dirty(), "{case}: siguen los cambios sin guardar");
    assert_eq!(session.doc(), &unsaved);
    assert_eq!(session.path(), Some(path.as_path()));

    // Al reabrir está todo lo de B: relaciones, tablas y bytes de cada adjunto.
    check_file(&path, &b_doc);
    let c = conn(&path);
    assert_eq!(orphans(&c), 0, "{case}: sin registros huérfanos");
    for f in b_doc.catalog.attachments.all() {
        let sql = "SELECT data FROM attachment_blob WHERE attachment_id = ?1";
        let data: Vec<u8> = c.query_row(sql, [f.id as i64], |r| r.get(0)).unwrap();
        assert_eq!(data, f.data.read_all().unwrap(), "{case}: bytes de «{}»", f.file_name);
    }
    drop(c);

    // Lo de A no se pierde: se deshace, se rehace y se guarda con otro nombre.
    session.undo().unwrap();
    session.redo().unwrap();
    let copy = path.with_file_name("copia.neodapus");
    // Un documento que B quitó ya no está en ningún lado: se dice cuál es y no se guarda a
    // medias. Al quitarlo aquí también, sí.
    let mut gone: Vec<u64> = unsaved.catalog.attachments.all().iter().map(|a| a.id).collect();
    gone.retain(|id| b_doc.catalog.attachments.get(*id).is_none());
    let mut unsaved = unsaved;
    if !gone.is_empty() {
        let e = session.save_as(&SqliteStore, &copy).unwrap_err().to_string();
        assert!(e.contains("no se pudo leer el documento") && e.contains("otra sesión lo quitó"), "{e}");
        assert!(!copy.exists() && session.path() == Some(path.as_path()));
        session.execute(Command::RemoveAttachments { ids: gone }).unwrap();
        unsaved = session.doc().clone();
    }
    session.save_as(&SqliteStore, &copy).unwrap();
    check_file(&copy, &unsaved);
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "{case}: guardar la copia no toca el original");
    // Y al abrir de nuevo el archivo se puede seguir trabajando.
    let again = open(&path);
    let mut doc = again.doc.clone();
    edit(&mut doc.catalog, mat(&b_doc.catalog, "001"), |r| r.specs = "Después del conflicto".into());
    assert!(SqliteStore.save_changes(&path, Some(&again), &doc).unwrap().incremental);
    check_file(&path, &doc);
}

/// Cambio de A sin relación con lo que hace B.
fn unrelated(c: &mut Catalog) {
    let id = mat(c, "L-MAT");
    edit(c, id, |r| r.description = "Otra descripción".into());
}

fn new_quote(c: &mut Catalog) -> u64 {
    let q = Quote { id: 0, folio: "F-9".into(), voided: false, ..c.quotes.get(1).unwrap().clone() };
    // El contador de las cotizaciones de prueba está en su límite.
    let mut rows = c.quotes.all().to_vec();
    rows.push(Quote { id: 3, ..q });
    c.quotes = Table::from_stored(rows).unwrap();
    c.quotes.set_next_id(MAX_ID + 1).unwrap();
    let l = c.quote_lines.get(1).unwrap().clone();
    c.quote_lines.add(QuoteLine { quote: 3, resource: mat(c, "L-MAT"), ..l }).unwrap();
    3
}

pub(crate) fn pdf(owner: AttachmentOwner) -> Attachment {
    attachment(owner, "de la otra sesión.pdf", (0..=255u8).rev().cycle().take(40_000).collect())
}

#[test]
fn case_a_an_attachment_added_by_another_session_is_kept() {
    let theirs = |c: &mut Catalog| {
        let owner = AttachmentOwner::Resource(mat(c, "001"));
        c.attachments.add(pdf(owner)).unwrap();
    };
    assert_conflict("caso A", &theirs, &unrelated, "documentos adjuntos: 1 alta");
}

#[test]
fn case_b_a_quote_and_its_lines_added_by_another_session_are_kept() {
    let theirs = |c: &mut Catalog| done(new_quote(c));
    assert_conflict("caso B", &theirs, &unrelated, "cotizaciones: 1 alta; renglones de cotización: 1 alta");
}

#[test]
fn case_c_the_attachment_of_a_new_quote_is_kept_with_its_bytes() {
    let theirs = |c: &mut Catalog| {
        let q = new_quote(c);
        c.attachments.add(pdf(AttachmentOwner::Quote(q))).unwrap();
    };
    assert_conflict("caso C", &theirs, &unrelated, "documentos adjuntos: 1 alta");
}

#[test]
fn case_d_a_supplier_with_a_new_attachment_is_not_deleted() {
    // Un proveedor que A sí podría eliminar según lo que conoce: sin
    // cotizaciones, adjuntos ni recursos.
    let (_dir, path) = shared_file();
    let first = open(&path);
    let mut doc = first.doc.clone();
    let free = doc.catalog.suppliers.add(Supplier::new("Proveedor libre")).unwrap();
    SqliteStore.save_changes(&path, Some(&first), &doc).unwrap();
    let (a, b) = (open(&path), open(&path));
    let mut b_doc = b.doc.clone();
    b_doc.catalog.attachments.add(pdf(AttachmentOwner::Supplier(free))).unwrap();
    SqliteStore.save_changes(&path, Some(&b), &b_doc).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut a_doc = a.doc.clone();
    a_doc.catalog.suppliers.remove(free).unwrap();
    a_doc.catalog.check().unwrap();
    let e = SqliteStore.save_changes(&path, Some(&a), &a_doc).unwrap_err().0;
    assert!(e.contains(FOREIGN) && e.contains("documentos adjuntos: 1 alta"), "{e}");
    assert!(!e.contains("FOREIGN KEY"), "se detecta antes de intentar borrar: {e}");
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert!(a_doc.catalog.suppliers.get(free).is_none(), "A conserva su cambio");
    check_file(&path, &b_doc);
    assert_eq!(orphans(&conn(&path)), 0);

    // El mismo caso con un proveedor que ya tenía cotización y adjunto, y A
    // quitando también todo lo que conocía de él.
    let theirs = |c: &mut Catalog| {
        c.attachments.add(pdf(AttachmentOwner::Supplier(2))).unwrap();
    };
    let mine = |c: &mut Catalog| {
        c.quote_lines.remove(2).unwrap();
        c.quotes.remove(2).unwrap();
        c.attachments.remove(2).unwrap();
        c.suppliers.remove(2).unwrap();
        c.check().unwrap();
    };
    assert_conflict("caso D", &theirs, &mine, "documentos adjuntos: 1 alta");
}

#[test]
fn any_other_catalog_change_by_another_session_is_kept() {
    // Altas, cambios y bajas en cada tabla del catálogo.
    let cases: Vec<Case> = vec![
        (
            "recurso nuevo",
            Box::new(|c| done(add(c, res(8001, K::Material, "DE-B")))),
            "recursos: 1 alta; historial de precios: 1 alta",
        ),
        (
            "recurso cambiado",
            Box::new(|c| {
                let id = mat(c, "001");
                edit(c, id, |r| r.specs = "De B".into())
            }),
            "recursos: 1 cambio",
        ),
        (
            "claves intercambiadas",
            Box::new(|c| {
                let (a, b) = (mat(c, "001"), mat(c, "R-COTIZADO"));
                set_codes(c, &[(a, "R-COTIZADO"), (b, "001")])
            }),
            "recursos: 2 cambios",
        ),
        (
            "recurso eliminado",
            Box::new(|c| {
                let id = id_of(c, K::Labor, "001");
                done(c.remove_resource(id).unwrap())
            }),
            "recursos: 1 baja; historial de precios: 1 baja",
        ),
        (
            "precio nuevo",
            Box::new(|c| {
                let id = mat(c, "001");
                reprice(c, id, price("150"), PriceChange::Captured, None)
            }),
            "historial de precios: 1 alta",
        ),
        (
            "nota de un precio",
            Box::new(|c| {
                let id = mat(c, "001");
                let r = c.prices.of(id).unwrap().records()[0].id;
                c.prices.set_note(id, r, "De B").unwrap()
            }),
            "historial de precios: 1 cambio",
        ),
        ("familia nueva", Box::new(|c| done(c.families.add(None, "De B").unwrap())), "familias: 1 alta"),
        (
            "familia renombrada",
            Box::new(|c| {
                let f = c.families.get(1).unwrap().clone();
                done(c.families.update(Family { name: "De B".into(), ..f }).unwrap())
            }),
            "familias: 1 cambio",
        ),
        ("familia eliminada", Box::new(|c| done(c.families.remove(3).unwrap())), "familias: 1 baja"),
        ("proveedor nuevo", Box::new(|c| done(c.suppliers.add(Supplier::new("De B")).unwrap())), "proveedores: 1 alta"),
        (
            "proveedor cambiado",
            Box::new(|c| {
                let s = c.suppliers.get(1).unwrap().clone();
                done(c.suppliers.replace(Supplier { phone: "1".into(), ..s }).unwrap())
            }),
            "proveedores: 1 cambio",
        ),
        (
            "cotización anulada",
            Box::new(|c| {
                let q = c.quotes.get(1).unwrap().clone();
                done(c.quotes.replace(Quote { voided: true, ..q }).unwrap())
            }),
            "cotizaciones: 1 cambio",
        ),
        (
            "cotización eliminada",
            Box::new(|c| {
                c.quote_lines.remove(2).unwrap();
                done(c.quotes.remove(2).unwrap())
            }),
            "cotizaciones: 1 baja; renglones de cotización: 1 baja",
        ),
        (
            "renglón cambiado",
            Box::new(|c| {
                let l = c.quote_lines.get(2).unwrap().clone();
                done(c.quote_lines.replace(QuoteLine { original_price: money("9"), ..l }).unwrap())
            }),
            "renglones de cotización: 1 cambio",
        ),
        (
            "datos de un adjunto",
            Box::new(|c| {
                let a = c.attachments.get(1).unwrap().clone();
                done(c.attachments.replace(Attachment { description: "De B".into(), ..a }).unwrap())
            }),
            "documentos adjuntos: 1 cambio",
        ),
        (
            "adjunto sustituido por otro contenido",
            Box::new(|c| {
                let a = c.attachments.remove(1).unwrap();
                done(
                    c.attachments
                        .add(Attachment { hash: "otra".into(), data: AttachmentBlob::new(vec![9; 50]), ..a })
                        .unwrap(),
                )
            }),
            "documentos adjuntos: 1 alta, 1 baja",
        ),
        ("adjunto eliminado", Box::new(|c| done(c.attachments.remove(3).unwrap())), "documentos adjuntos: 1 baja"),
        ("homologación revertida", Box::new(|c| c.revert_merge(1, at(40)).unwrap()), "homologaciones: 1 cambio"),
        (
            "campo nuevo",
            Box::new(|c| {
                let f = c.fields.get(1).unwrap().clone();
                done(c.fields.add(ResourceField { name: "De B".into(), ..f }).unwrap())
            }),
            "campos del catálogo: 1 alta",
        ),
        (
            "tipo de cambio",
            Box::new(|c| c.currencies.foreign.as_mut().unwrap().factor = "0.06".parse().unwrap()),
            "monedas o fórmulas",
        ),
        (
            "fórmula general",
            Box::new(|c| done(c.formulas.set(K::Tool, CostPart::National, "costo").unwrap())),
            "monedas o fórmulas",
        ),
        // Alta y baja en la misma sesión: solo queda usado un identificador.
        (
            "identificador usado",
            Box::new(|c| {
                let id = c.suppliers.add(Supplier::new("X")).unwrap();
                done(c.suppliers.remove(id).unwrap())
            }),
            "identificadores del catálogo",
        ),
    ];
    for (name, theirs, what) in &cases {
        assert_conflict(name, theirs.as_ref(), &unrelated, what);
    }
}

#[test]
fn both_sessions_changing_the_same_record_is_a_conflict() {
    let both = |text: &'static str| {
        move |c: &mut Catalog| {
            let id = mat(c, "001");
            edit(c, id, |r| r.description = text.into());
            let s = c.suppliers.get(1).unwrap().clone();
            c.suppliers.replace(Supplier { contact: text.into(), ..s }).unwrap();
            let a = c.attachments.get(1).unwrap().clone();
            c.attachments.replace(Attachment { file_name: format!("{text}.pdf"), ..a }).unwrap();
        }
    };
    assert_conflict("mismo registro", &both("De B"), &both("De A"), "recursos: 1 cambio");
    // Aunque A haya tomado el mismo identificador para otra cosa.
    let new = |n: u64, code: &'static str| move |c: &mut Catalog| done(add(c, res(n, K::Material, code)));
    assert_conflict("mismo identificador", &new(8101, "DE-B"), &new(8102, "DE-A"), "recursos: 1 alta");
}

/// Primer agrupador y su primer concepto.
fn first_concept(d: &ProjectDocument) -> (NodeId, NodeId) {
    let c = d.budget.concepts()[0];
    (c.parent.unwrap(), c.id)
}

fn new_concept(d: &mut ProjectDocument, index: Option<usize>) -> NodeId {
    let (group, _) = first_concept(d);
    let node = BudgetNode::concept("DE-B", "De B", "m", Quantity("2".parse().unwrap()), money("10"));
    d.budget.insert(Some(group), index, node).unwrap()
}

#[test]
fn any_change_outside_the_catalog_by_another_session_is_kept() {
    // Presupuesto, hoja, versiones y datos generales (D-061).
    let set = |field: NodeField, value: NodeValue| {
        move |d: &mut ProjectDocument| {
            let (_, id) = first_concept(d);
            done(d.budget.set_field(id, field, value.clone()).unwrap())
        }
    };
    let quantity = |v: &str| NodeValue::Quantity(Quantity(v.parse().unwrap()));
    let one_change = "elementos del presupuesto: 1 cambio)";
    let (sheet, info) = ("configuración de la hoja)", "datos generales de la obra)");
    let cases: Vec<DocCase> = vec![
        ("concepto nuevo", Box::new(|d| done(new_concept(d, None))), "elementos del presupuesto: 1 alta)"),
        ("concepto antes de los demás", Box::new(|d| done(new_concept(d, Some(0)))), "presupuesto: 1 alta)"),
        ("cantidad", Box::new(set(NodeField::Quantity, quantity("987.65"))), one_change),
        ("precio unitario", Box::new(set(NodeField::UnitPrice, NodeValue::Money(money("543.21")))), one_change),
        ("descripción", Box::new(set(NodeField::Description, NodeValue::Text("De B".into()))), one_change),
        ("notas", Box::new(set(NodeField::Notes, NodeValue::Text("De B".into()))), one_change),
        (
            "cantidad de un agrupador",
            Box::new(move |d| {
                let id = d.budget.roots()[0];
                done(d.budget.set_field(id, NodeField::Quantity, quantity("7")).unwrap())
            }),
            one_change,
        ),
        (
            "valor de un campo propio",
            Box::new(|d| {
                let (_, id) = first_concept(d);
                done(d.budget.set_extra(id, FieldId(1), Some(FieldValue::Number("99".parse().unwrap()))).unwrap())
            }),
            one_change,
        ),
        (
            "concepto eliminado",
            Box::new(|d| {
                let (_, id) = first_concept(d);
                done(d.budget.remove_subtree(id).unwrap())
            }),
            "elementos del presupuesto: 1 baja)",
        ),
        (
            "concepto en otro agrupador",
            Box::new(|d| {
                let (group, id) = first_concept(d);
                let other = *d.budget.roots().iter().find(|r| !d.budget.is_ancestor_or_self(**r, group)).unwrap();
                done(d.budget.move_node(id, Some(other), 0).unwrap())
            }),
            one_change,
        ),
        (
            "orden de los capítulos",
            Box::new(|d| {
                let id = d.budget.roots()[0];
                done(d.budget.move_node(id, None, 1).unwrap())
            }),
            "orden o identificadores del presupuesto)",
        ),
        (
            "identificador usado",
            Box::new(|d| {
                let id = new_concept(d, None);
                done(d.budget.remove_subtree(id).unwrap())
            }),
            "orden o identificadores del presupuesto)",
        ),
        ("ancho de una columna", Box::new(|d| d.sheet.columns[0].width = Some(77)), sheet),
        (
            "campo nuevo de la hoja",
            Box::new(|d| {
                let id = d.sheet.allocate_field_id().unwrap();
                d.sheet.fields.push(CustomField { id, name: "De B".into(), kind: CustomFieldKind::Text });
                d.sheet.columns.push(ColumnSpec { key: ColumnKey::Custom(id), visible: true, width: None });
            }),
            sheet,
        ),
        ("estilo de un nivel", Box::new(|d| d.sheet.level_styles[0].italic = true), sheet),
        (
            "versión nueva",
            Box::new(|d| {
                let v = BudgetVersion { name: "De B".into(), ..d.versions.all()[0].clone() };
                done(d.versions.add(v).unwrap())
            }),
            "versiones del presupuesto: 1 alta)",
        ),
        (
            "versión renombrada",
            Box::new(|d| {
                let id = d.versions.all()[0].id;
                done(d.versions.rename(id, "De B".into(), String::new()).unwrap())
            }),
            "versiones del presupuesto: 1 cambio)",
        ),
        (
            "versión eliminada",
            Box::new(|d| {
                let id = d.versions.all()[0].id;
                done(d.versions.remove(id).unwrap())
            }),
            "versiones del presupuesto: 1 baja)",
        ),
        (
            "columnas de un catálogo",
            Box::new(|d| {
                let list = ResourceList::Kind(ResourceKind::Material);
                let mut columns = d.resource_columns.of(list);
                columns[0].width = Some(50);
                done(d.resource_columns.set(list, columns).unwrap())
            }),
            "(columnas de los catálogos)",
        ),
        ("nombre de la obra", Box::new(|d| d.info.name = "De B".into()), info),
        ("cliente", Box::new(|d| d.info.client.phone = "1".into()), info),
        ("impuesto", Box::new(|d| d.info.financial.tax_rate = Percent("8".parse().unwrap())), info),
        ("redondeo", Box::new(|d| d.info.rounding.unit_price_decimals = 4), info),
        ("división", Box::new(|d| d.info.divisions[0].value = "De B".into()), info),
        ("logotipo", Box::new(|d| d.info.client_logo = None), info),
        (
            "presupuesto y catálogo",
            Box::new(|d| {
                new_concept(d, None);
                d.catalog.suppliers.add(Supplier::new("De B")).unwrap();
            }),
            "(proveedores: 1 alta; elementos del presupuesto: 1 alta)",
        ),
    ];
    // Lo de A: un cambio en el presupuesto y otro en el catálogo.
    let mine = |d: &mut ProjectDocument| {
        let id = *d.budget.roots().last().unwrap();
        d.budget.set_field(id, NodeField::Notes, NodeValue::Text("De A".into())).unwrap();
        unrelated(&mut d.catalog);
    };
    for (name, theirs, what) in &cases {
        assert_doc_conflict(name, theirs.as_ref(), &mine, what);
    }
    // Las dos cambian el mismo dato del mismo concepto.
    let price = |v: &str| set(NodeField::UnitPrice, NodeValue::Money(money(v)));
    assert_doc_conflict("mismo precio", &price("111"), &price("222"), one_change);
}

#[test]
fn a_save_by_another_session_that_changes_nothing_is_not_a_conflict() {
    // La marca es otra, pero el contenido es el que la sesión conoce.
    let (_dir, path) = shared_file();
    let (a, b) = (open(&path), open(&path));
    SqliteStore.save_changes(&path, Some(&b), &b.doc).unwrap();
    assert_ne!(SqliteStore.save_token(&path).unwrap(), a.token);
    let mut a_doc = a.doc.clone();
    new_concept(&mut a_doc, None);
    unrelated(&mut a_doc.catalog);
    let gone = mat(&a_doc.catalog, "L-MAT");
    let r = SqliteStore.save_changes(&path, Some(&a), &a_doc).unwrap();
    assert!(r.incremental, "el contenido es el de la base: basta con escribir los cambios");
    check_file(&path, &a_doc);
    // Lo que A sí conocía se elimina porque A lo decidió.
    let a = SavedBase { doc: a_doc.clone(), token: r.token };
    a_doc.catalog.remove_resource(gone).unwrap();
    let (_, id) = first_concept(&a_doc);
    a_doc.budget.remove_subtree(id).unwrap();
    assert!(SqliteStore.save_changes(&path, Some(&a), &a_doc).unwrap().incremental);
    check_file(&path, &a_doc);
}

#[test]
fn a_version_created_in_the_session_is_the_one_in_the_file() {
    // La hora de la versión trae fracciones de segundo y el archivo no las
    // guarda: no debe parecer un cambio de otra sesión.
    let (_dir, path) = shared_file();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    let now = chrono::NaiveDate::from_ymd_opt(2027, 1, 4).unwrap().and_hms_nano_opt(9, 15, 0, 123_456_789).unwrap();
    let cmd = neodapus_app::versions::snapshot(s.doc(), VersionKind::Tender, "Hoy", "", now).unwrap();
    s.execute(cmd).unwrap();
    s.save(&SqliteStore).unwrap();
    assert_eq!(&SqliteStore.load(&path).unwrap(), s.doc());
    let b = open(&path);
    SqliteStore.save_changes(&path, Some(&b), &b.doc).unwrap();
    edit_budget(&mut s, "Después");
    s.save(&SqliteStore).unwrap();
    check_file(&path, s.doc());
}

/// Obra de un esquema anterior escrita por su propia versión.
fn legacy_file(version: i32) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("anterior.neodapus");
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/datos");
    std::fs::copy(data.join(format!("esquema-{version}.neodapus")), &path).unwrap();
    (dir, path)
}

fn edit_budget(s: &mut Session, text: &str) {
    let id = s.doc().budget.roots()[0];
    let value = NodeValue::Text(text.into());
    s.execute(Command::SetField { id, field: NodeField::Description, value }).unwrap();
}

#[test]
fn two_sessions_that_open_a_file_of_a_previous_schema_do_not_overwrite_each_other() {
    for version in 1..=4 {
        let (_dir, path) = legacy_file(version);
        let mut a = Session::open(&SqliteStore, &path).unwrap();
        // B la actualiza al guardar y luego agrega un adjunto.
        let mut b = Session::open(&SqliteStore, &path).unwrap();
        edit_budget(&mut b, "De B");
        b.save(&SqliteStore).unwrap();
        let base = open(&path);
        let mut doc = base.doc.clone();
        let owner = AttachmentOwner::Resource(mat(&doc.catalog, "MAT-001"));
        doc.catalog.attachments.add(pdf(owner)).unwrap();
        SqliteStore.save_changes(&path, Some(&base), &doc).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        // A tiene otros `uid` para los mismos recursos: no puede sustituirlos.
        edit_budget(&mut a, "De A");
        let e = a.save(&SqliteStore).unwrap_err().to_string();
        assert!(e.contains(FOREIGN), "esquema {version}: {e}");
        assert!(a.is_dirty());
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "esquema {version}");
        check_file(&path, &doc);
        assert_eq!(orphans(&conn(&path)), 0);
    }
}

#[test]
fn a_previous_version_of_the_program_saving_meanwhile_is_noticed() {
    // La otra sesión es de una versión de M1.1: guarda sin subir el esquema.
    let (_dir, path) = legacy_file(4);
    let old_save = |sql: &str, token: &str| {
        external(&path)
            .execute_batch(&format!("{sql}; UPDATE app_meta SET value = '{token}' WHERE key = 'save_token'"))
            .unwrap()
    };
    let mut a = Session::open(&SqliteStore, &path).unwrap();
    edit_budget(&mut a, "De A");
    old_save("UPDATE resource SET cost = '1' WHERE id = 1", "otra-1");
    let bytes = std::fs::read(&path).unwrap();
    let e = a.save(&SqliteStore).unwrap_err().to_string();
    assert!(e.contains(FOREIGN) && a.is_dirty(), "{e}");
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "sigue en su esquema, sin cambios");
    // También si solo cambió el presupuesto.
    let mut a = Session::open(&SqliteStore, &path).unwrap();
    edit_budget(&mut a, "De A");
    old_save("UPDATE budget_node SET description = 'De B' WHERE id = 1", "otra-2");
    let bytes = std::fs::read(&path).unwrap();
    let e = a.save(&SqliteStore).unwrap_err().to_string();
    assert!(e.contains("elementos del presupuesto: 1 cambio") && a.is_dirty(), "{e}");
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    // Y si guardó sin cambiar nada, no hay conflicto.
    let mut a = Session::open(&SqliteStore, &path).unwrap();
    edit_budget(&mut a, "De A");
    old_save("UPDATE budget_node SET description = description", "otra-3");
    a.save(&SqliteStore).unwrap();
    check_file(&path, a.doc());
}

#[test]
fn a_file_replaced_by_another_project_is_not_overwritten() {
    let (_dir, path) = shared_file();
    let mut a = open(&path);
    a.doc = apart(&a.doc);
    // Otra obra guardada con el mismo nombre mientras A la tenía abierta.
    let mut other = project(Catalog::default());
    add(&mut other.catalog, res(8201, K::Material, "OTRA-OBRA"));
    SqliteStore.save(&path, &other).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut doc = a.doc.clone();
    unrelated(&mut doc.catalog);
    let e = SqliteStore.save_changes(&path, Some(&a), &doc).unwrap_err().0;
    assert!(e.contains(FOREIGN), "{e}");
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    // Aunque las dos obras tengan el mismo catálogo.
    let mut other = ProjectDocument { catalog: a.doc.catalog.clone(), ..project(Catalog::default()) };
    other.info.name = "Otra obra".into();
    SqliteStore.save(&path, &apart(&other)).unwrap();
    let e = SqliteStore.save_changes(&path, Some(&a), &doc).unwrap_err().0;
    assert!(e.contains(FOREIGN) && e.contains("datos generales"), "{e}");
    check_file(&path, &other);
    // Si el archivo ya no está, pudo moverse: no se crea otro (RN‑72a, D‑196). Hasta M1.2.8 sí.
    std::fs::remove_file(&path).unwrap();
    let e = SqliteStore.save_changes(&path, Some(&a), &doc).unwrap_err().0;
    assert!(e.contains("ya no está en") && !path.exists(), "{e}");
    // «Guardar como» ahí mismo sí lo escribe: alguien lo eligió.
    SqliteStore.save_changes(&path, None, &doc).unwrap();
    check_file(&path, &doc);
}

#[test]
fn the_token_of_an_open_file_belongs_to_what_was_read() {
    let (_dir, path) = shared_file();
    let neodapus_app::Opening::Ready(opened) = SqliteStore.open(&path, None).unwrap() else {
        panic!("ya dice su moneda")
    };
    assert_eq!(opened.token, SqliteStore.save_token(&path));
    // B guarda después de que A leyó y antes de que A guarde: la marca de A
    // sigue siendo la anterior, no la que tiene ahora el archivo.
    let b = open(&path);
    let mut doc = b.doc.clone();
    doc.catalog.suppliers.add(Supplier::new("De B")).unwrap();
    SqliteStore.save_changes(&path, Some(&b), &doc).unwrap();
    assert_ne!(opened.token, SqliteStore.save_token(&path));
    let a = SavedBase { doc: opened.doc.clone(), token: opened.token.unwrap() };
    assert!(SqliteStore.save_changes(&path, Some(&a), &opened.doc).unwrap_err().0.contains("proveedores: 1 alta"));
    // Mientras una conexión lee, otra no puede cambiar a la mitad lo que lee.
    let reading = crate::sqlite::open_checked(&path, FileKind::Project, &mut Default::default()).unwrap();
    let writer = conn(&path);
    writer.busy_timeout(std::time::Duration::from_millis(50)).unwrap();
    let e = writer.execute("UPDATE app_meta SET value = 'x' WHERE key = 'save_token'", []).unwrap_err();
    assert!(e.to_string().contains("locked"), "{e}");
    drop(reading);
    writer.execute("UPDATE app_meta SET value = 'x' WHERE key = 'save_token'", []).unwrap();
}

#[test]
fn two_sessions_on_a_library_do_not_lose_data_either() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("compartida.neodapuslib");
    let doc = LibraryDocument { info: LibraryInfo::default(), catalog: rich_catalog(FileKind::Library) };
    SqliteLibraryStore.save(&path, None, &doc).unwrap();
    let changes: Vec<LibraryCase> = vec![
        (
            Box::new(|d| done(d.catalog.attachments.add(pdf(AttachmentOwner::Supplier(1))).unwrap())),
            "documentos adjuntos: 1 alta",
        ),
        (Box::new(|d| done(new_quote(&mut d.catalog))), "cotizaciones: 1 alta"),
        (Box::new(|d| d.info.name = "De B".into()), "nombre o descripción"),
    ];
    for (theirs, what) in changes {
        let (a, b) = (SqliteLibraryStore.open(&path).unwrap(), SqliteLibraryStore.open(&path).unwrap());
        let mut b_doc = b.doc.clone();
        theirs(&mut b_doc);
        assert!(SqliteLibraryStore.save(&path, Some(&b), &b_doc).unwrap().incremental);
        let bytes = std::fs::read(&path).unwrap();
        let mut a_doc = a.doc.clone();
        unrelated(&mut a_doc.catalog);
        let e = SqliteLibraryStore.save(&path, Some(&a), &a_doc).unwrap_err().0;
        assert!(e.contains(FOREIGN) && e.contains(what), "{e}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(SqliteLibraryStore.open(&path).unwrap().doc, b_doc);
        assert_eq!(orphans(&conn(&path)), 0);
        // Vuelve a la original para el siguiente caso.
        std::fs::remove_file(&path).unwrap();
        let doc = LibraryDocument { catalog: rich_catalog(FileKind::Library), ..doc.clone() };
        SqliteLibraryStore.save(&path, None, &doc).unwrap();
    }
}

#[test]
fn a_session_saved_twice_keeps_knowing_what_it_wrote() {
    // Guardar varias veces seguidas en la misma sesión nunca da un conflicto.
    let (_dir, path) = shared_file();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    for i in 0..3 {
        edit_budget(&mut s, &format!("Cambio {i}"));
        s.save(&SqliteStore).unwrap();
        assert!(s.last_save().unwrap().incremental);
    }
    // «Guardar como» sobre su propio archivo, escrito de otra forma.
    edit_budget(&mut s, "Otra ruta");
    let own = path.parent().unwrap().join(".").join(path.file_name().unwrap());
    s.save_as(&SqliteStore, &own).unwrap();
    assert!(s.last_save().unwrap().incremental, "es el mismo archivo");
    let doc: ProjectDocument = s.doc().clone();
    check_file(&path, &doc);
}

/// Quita la marca de guardado sin tocar nada más.
const LOSE_TOKEN: &str = "DELETE FROM app_meta WHERE key = 'save_token'";

fn blobs(path: &Path) -> Vec<(i64, Vec<u8>)> {
    conn(path)
        .prepare("SELECT attachment_id, data FROM attachment_blob ORDER BY attachment_id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_library_without_its_token_is_not_an_empty_file() {
    // C32: B agrega una cotización con adjunto y guarda; después se pierde la marca.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sin marca.neodapuslib");
    let doc = LibraryDocument { info: LibraryInfo::default(), catalog: rich_catalog(FileKind::Library) };
    SqliteLibraryStore.save(&path, None, &doc).unwrap();
    let (a, b) = (SqliteLibraryStore.open(&path).unwrap(), SqliteLibraryStore.open(&path).unwrap());
    let mut b_doc = b.doc.clone();
    let q = new_quote(&mut b_doc.catalog);
    b_doc.catalog.attachments.add(pdf(AttachmentOwner::Quote(q))).unwrap();
    SqliteLibraryStore.save(&path, Some(&b), &b_doc).unwrap();
    // Sin la marca, y sin ella ni la identidad del archivo.
    for sql in [LOSE_TOKEN, "DELETE FROM app_meta WHERE key IN ('save_token', 'file_uid')"] {
        external(&path).execute_batch(sql).unwrap();
        let (bytes, files) = (std::fs::read(&path).unwrap(), blobs(&path));
        let mut a_doc = a.doc.clone();
        unrelated(&mut a_doc.catalog);
        let kept = a_doc.clone();
        let e = SqliteLibraryStore.save(&path, Some(&a), &a_doc).unwrap_err().0;
        assert!(e.contains(FOREIGN) && e.contains("cotizaciones: 1 alta"), "{e}");
        assert!(e.contains("documentos adjuntos: 1 alta"), "{e}");
        assert_eq!(a_doc, kept);
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "ni un byte");
        assert_eq!(blobs(&path), files);
        assert_eq!(files.len(), b_doc.catalog.attachments.all().len());
        assert_eq!(orphans(&conn(&path)), 0);
        if sql != LOSE_TOKEN {
            break;
        }
        // Se puede abrir de nuevo, como pide el mensaje, y trae todo lo de B. Al
        // guardar recupera su marca y sigue siendo el mismo archivo.
        let again = SqliteLibraryStore.open(&path).unwrap();
        assert_eq!((&again.doc, &again.file_uid), (&b_doc, &b.file_uid));
        assert!(SqliteLibraryStore.save(&path, Some(&again), &again.doc).unwrap().incremental);
        let fixed = SqliteLibraryStore.open(&path).unwrap();
        assert_eq!((&fixed.doc, &fixed.file_uid), (&b_doc, &b.file_uid));
        assert!(!fixed.token.ends_with('/'), "{}", fixed.token);
    }
}

#[test]
fn a_project_without_its_main_row_is_not_an_empty_file() {
    // C32: sin la fila `project`, el catálogo y el presupuesto siguen ahí.
    let (_dir, path) = shared_file();
    let (a, b) = (open(&path), open(&path));
    let mut b_doc = b.doc.clone();
    b_doc.catalog.attachments.add(pdf(AttachmentOwner::Supplier(1))).unwrap();
    SqliteStore.save_changes(&path, Some(&b), &b_doc).unwrap();
    let mut session = Session::open(&SqliteStore, &path).unwrap();
    edit_budget(&mut session, "De la sesión");
    for sql in ["DELETE FROM project", LOSE_TOKEN, "DELETE FROM budget_node; DELETE FROM node_value"] {
        tamper(&path, sql);
        let (bytes, files) = (std::fs::read(&path).unwrap(), blobs(&path));
        let mut a_doc = a.doc.clone();
        unrelated(&mut a_doc.catalog);
        let mut errors = vec![SqliteStore.save_changes(&path, Some(&a), &a_doc).unwrap_err().0];
        // Mientras la marca sea la suya, la sesión que guardó al último sabe qué hay.
        if sql != "DELETE FROM project" {
            errors.push(session.save(&SqliteStore).unwrap_err().to_string());
        }
        for e in errors {
            assert!(e.contains(FOREIGN) && e.contains("No se escribió nada"), "{sql}: {e}");
        }
        assert!(session.is_dirty());
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{sql}: ni un byte");
        assert_eq!(blobs(&path), files);
        assert_eq!(files.len(), b_doc.catalog.attachments.all().len());
    }
}

#[test]
fn a_project_that_only_lost_its_token_is_compared_and_recovers_it() {
    let (_dir, path) = shared_file();
    let (a, b) = (open(&path), open(&path));
    let mut b_doc = b.doc.clone();
    new_concept(&mut b_doc, None);
    SqliteStore.save_changes(&path, Some(&b), &b_doc).unwrap();
    external(&path).execute_batch(LOSE_TOKEN).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let e = SqliteStore.save_changes(&path, Some(&a), &a.doc).unwrap_err().0;
    assert!(e.contains(FOREIGN) && e.contains("elementos del presupuesto: 1 alta"), "{e}");
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    // Dos sesiones abren el archivo ya sin marca: tampoco se pierde nada.
    let (mut c, mut d) = (Session::open(&SqliteStore, &path).unwrap(), open(&path));
    d.doc.catalog.suppliers.add(Supplier::new("De D")).unwrap();
    let first = open(&path);
    SqliteStore.save_changes(&path, Some(&first), &d.doc).unwrap();
    external(&path).execute_batch(LOSE_TOKEN).unwrap();
    edit_budget(&mut c, "De C");
    let e = c.save(&SqliteStore).unwrap_err().to_string();
    assert!(e.contains("proveedores: 1 alta"), "{e}");
    // Quien conoce el contenido sí guarda, y el archivo recupera su marca.
    let mut c = Session::open(&SqliteStore, &path).unwrap();
    edit_budget(&mut c, "De C");
    c.save(&SqliteStore).unwrap();
    assert!(!SqliteStore.save_token(&path).unwrap().ends_with('/'));
    check_file(&path, c.doc());
}

#[test]
fn a_previous_schema_without_its_main_row_is_not_an_empty_file() {
    // Solo quedan los recursos: la migración no los descarta en silencio.
    for version in 1..=4 {
        let (_dir, path) = legacy_file(version);
        let mut a = Session::open(&SqliteStore, &path).unwrap();
        edit_budget(&mut a, "De A");
        let c = external(&path);
        c.pragma_update(None, "foreign_keys", false).unwrap();
        let tables: Vec<String> = c
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name <> 'resource'")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        for t in tables {
            c.execute(&format!("DELETE FROM {t}"), []).unwrap();
        }
        drop(c);
        let bytes = std::fs::read(&path).unwrap();
        let e = a.save(&SqliteStore).unwrap_err().to_string();
        assert!(e.contains("faltan los datos generales de la obra") && a.is_dirty(), "esquema {version}: {e}");
        assert!(SqliteStore.load(&path).unwrap_err().0.contains("faltan los datos generales"));
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "esquema {version}");
    }
}

#[test]
fn a_file_is_blank_only_when_no_table_has_rows() {
    // Con una sola tabla que conserve filas, la que sea, el archivo no está vacío.
    let (dir, project_path) = shared_file();
    let library_path = dir.path().join("b.neodapuslib");
    let doc = LibraryDocument { info: LibraryInfo::default(), catalog: rich_catalog(FileKind::Library) };
    SqliteLibraryStore.save(&library_path, None, &doc).unwrap();
    for path in [project_path, library_path] {
        let c = conn(&path);
        c.pragma_update(None, "foreign_keys", false).unwrap();
        crate::catalog_schema::drop_triggers(&c).unwrap();
        let tables: Vec<String> = c
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(tables.len() >= 12, "{tables:?}");
        for keep in &tables {
            c.execute_batch("BEGIN").unwrap();
            for t in tables.iter().filter(|t| *t != keep) {
                c.execute(&format!("DELETE FROM {t}"), []).unwrap();
            }
            let n: i64 = c.query_row(&format!("SELECT count(*) FROM {keep}"), [], |r| r.get(0)).unwrap();
            assert!(n > 0, "{keep}: la prueba necesita filas");
            assert!(!crate::conflict::is_blank(&c).unwrap(), "{keep}");
            c.execute(&format!("DELETE FROM {keep}"), []).unwrap();
            assert!(crate::conflict::is_blank(&c).unwrap());
            c.execute_batch("ROLLBACK").unwrap();
        }
    }
    // Uno de cero bytes, como el que deja una copia que falló, no es la obra que se abrió: tampoco
    // se escribe en él (RN‑72a, D‑216).
    let (dir, path) = shared_file();
    let a = open(&path);
    let zero = dir.path().join("cero.neodapus");
    std::fs::write(&zero, b"").unwrap();
    let why = SqliteStore.save_changes(&zero, Some(&a), &a.doc).unwrap_err().0;
    assert!(why.contains("ya no está en"), "{why}");
    assert_eq!(std::fs::metadata(&zero).unwrap().len(), 0);
}
