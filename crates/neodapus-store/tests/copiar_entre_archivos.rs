//! Copiar recursos entre archivos (`docs/PLAN_M1.2.6.md`, §3, §8 y §9; bitácora D‑150).
//! Cada copia se comprueba leyendo los archivos con SQL ([`copia_aparte`]), sin usar la
//! función que copia.

mod calculo_aparte;
mod copia_aparte;
mod copia_datos;

use copia_aparte::{Asked, Dump, Expected, From, expected, verify};
use copia_datos::*;
use neodapus_app::command::Command;
use neodapus_app::transfer::{self, MissingPart, Notice, Outcome, Pick, PreviewRow};
use neodapus_app::{ProjectStore, Session};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteStore};
use rust_decimal_macros::dec;

fn from_of(o: &Origin) -> From {
    match &o.name {
        transfer::SourceName::Library { name, .. } => From::Library(name.clone()),
        transfer::SourceName::Project { name } => From::Project(name.clone()),
    }
}

fn asked(o: &Origin, p: &Pick) -> Asked {
    let r = o.catalog.resources.get(p.id).unwrap();
    Asked {
        kind: r.kind.key().into(),
        code: r.code.clone(),
        update: p.update_price,
        supplier: p.supplier,
        keep: p.missing == Some(MissingPart::Keep),
    }
}

fn command(s: &Session, o: &Origin, picks: &[Pick], accepted: bool) -> Option<Command> {
    transfer::command(s.doc(), true, &[o.source()], picks, accepted, now())
}

fn preview(s: &Session, o: &Origin, picks: &[Pick]) -> Vec<PreviewRow> {
    transfer::preview(s.doc(), &[o.source()], picks)
}

fn one(s: &Session, o: &Origin, code: &str) -> PreviewRow {
    preview(s, o, &[o.pick(code)]).remove(0)
}

fn refusal(s: &Session, o: &Origin, code: &str) -> String {
    let row = one(s, o, code);
    match row.outcome {
        Outcome::Refused(why) => why.join("; "),
        other => panic!("«{code}» no se rechazó: {other:?}"),
    }
}

/// Copia, guarda y compara con el segundo cálculo. Devuelve lo que se esperaba.
fn copy_and_check(s: &mut Session, o: &Origin, picks: &[Pick], what: &str) -> Vec<Expected> {
    let path = s.path().unwrap().to_path_buf();
    s.save(&SqliteStore).unwrap();
    let (source, before) = (Dump::read(&o.path), Dump::read(&path));
    let wanted: Vec<(Asked, Expected)> = picks
        .iter()
        .map(|p| {
            let a = asked(o, p);
            let e = expected(&source, &before, &a, is_tied, true);
            (a, e)
        })
        .collect();
    let acts = wanted.iter().any(|(_, e)| *e != Expected::Nothing);
    let cmd = command(s, o, picks, true);
    assert_eq!(cmd.is_some(), acts, "{what}: {wanted:?}");
    if let Some(c) = cmd {
        s.execute(c).unwrap_or_else(|e| panic!("{what}: {e}"));
    }
    s.save(&SqliteStore).unwrap();
    let after = Dump::read(&path);
    verify(&source, &before, &after, &wanted, &from_of(o), true, what);
    assert_eq!(Dump::read(&o.path), source, "{what}: el origen no cambia");
    assert!(SqliteStore.load(&path).unwrap() == *s.doc(), "{what}: el archivo no dice lo mismo");
    wanted.into_iter().map(|(_, e)| e).collect()
}

fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

/// Obra en pesos con dólares, ya guardada.
fn obra(d: &tempfile::TempDir, name: &str) -> Session {
    let mut s = project(name, "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
    s.save_as(&SqliteStore, &d.path().join(format!("{name}.neodapus"))).unwrap();
    s
}

fn material(code: &str, n: rust_decimal::Decimal) -> Resource {
    Resource { price: Some(price(Some(n), None, 10)), ..res(K::Material, code, "m") }
}

// ---------------------------------------------------------------- números internos

/// El mismo número interno es otra familia, otro proveedor y otro recurso en cada archivo.
#[test]
fn internal_numbers_do_not_travel() {
    let d = dir();
    let (mut a, mut b) = (obra(&d, "A"), obra(&d, "B"));
    let e = family(&mut a, None, "Eléctrico");
    let cable = family(&mut a, Some(e), "Cable");
    family(&mut b, None, "Plomería");
    let p = family(&mut b, None, "Acabados");
    family(&mut b, Some(p), "Cable");
    let theirs = supplier(&mut a, "Condumex");
    let ours = supplier(&mut b, "Aceros del Norte");
    let mut r = material("C-12", dec!(10));
    (r.family, r.supplier) = (Some(cable), Some(theirs));
    r.price = Some(price(Some(dec!(10)), Some(dec!(5)), 10));
    add(&mut a, r);
    add(&mut b, material("OTRO", dec!(1)));
    let o = as_project(&mut a, &d.path().join("a2.neodapus"));
    let row = one(&b, &o, "C-12");
    assert_eq!((row.supplier.as_deref(), &row.outcome), (Some("Condumex"), &Outcome::Copy));
    assert!(row.notices.contains(&Notice::NewFamily("Eléctrico › Cable".into())));
    assert_eq!(copy_and_check(&mut b, &o, &[o.pick("C-12")], "números"), [Expected::New]);
    let c = &b.doc().catalog;
    let x = c.resources.get(c.resources.find_code(K::Material, "c-12").unwrap()).unwrap();
    assert_eq!((c.families.label(x.family).as_str(), x.supplier), ("Eléctrico › Cable", None));
    // Eligiéndolo, el proveedor es el de aquí.
    b.undo().unwrap();
    let pick = Pick { supplier: Some(ours), ..o.pick("C-12") };
    copy_and_check(&mut b, &o, &[pick], "con proveedor");
    let c = &b.doc().catalog;
    assert_eq!(c.resources.all().last().unwrap().supplier, Some(ours));
}

/// Un proveedor escrito igual en los dos archivos no se asigna solo (decisión 5).
#[test]
fn a_supplier_with_the_same_name_is_never_guessed() {
    let d = dir();
    let (mut a, mut b) = (obra(&d, "A"), obra(&d, "B"));
    let s = supplier(&mut a, "Condumex");
    let same = supplier(&mut b, "Condumex");
    add(&mut a, Resource { supplier: Some(s), ..material("C-12", dec!(10)) });
    let o = as_project(&mut a, &d.path().join("a2.neodapus"));
    copy_and_check(&mut b, &o, &[o.pick("C-12")], "mismo nombre");
    assert_eq!(b.doc().catalog.resources.all()[0].supplier, None);
    b.undo().unwrap();
    // El elegido se desactiva o se elimina entre la vista previa y la confirmación.
    let pick = Pick { supplier: Some(same), ..o.pick("C-12") };
    let cmd = command(&b, &o, &[pick], true).unwrap();
    let off = Supplier { active: false, ..b.doc().catalog.suppliers.get(same).unwrap().clone() };
    b.execute(Command::SetSupplier(Box::new(off))).unwrap();
    let before = b.doc().clone();
    let e = b.execute(cmd.clone()).unwrap_err().to_string();
    assert!(e.contains("proveedor"), "{e}");
    assert_eq!(*b.doc(), before);
    b.execute(Command::RemoveSupplier { id: same }).unwrap();
    assert!(b.execute(cmd).is_err());
    // Donde la ficha no lleva proveedor, el elegido no se toma.
    add(&mut a, Resource { price: Some(price(Some(dec!(1)), None, 1)), ..res(K::Labor, "MO", "jor") });
    let o = as_project(&mut a, &d.path().join("a3.neodapus"));
    let s2 = supplier(&mut b, "X");
    let row = preview(&b, &o, &[Pick { supplier: Some(s2), ..o.pick("MO") }]).remove(0);
    assert!(matches!(row.outcome, Outcome::Refused(_)), "la vista previa lo dice: {:?}", row.outcome);
}

// ---------------------------------------------------------------- monedas

#[test]
fn costs_are_copied_in_their_currency_or_not_at_all() {
    let d = dir();
    let mut lib = project("L", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
    add(&mut lib, material("PESOS", dec!(10)));
    add(&mut lib, Resource { price: Some(price(None, Some(dec!(5)), 1)), ..res(K::Material, "DLS", "m") });
    add(&mut lib, Resource { is_compound: true, ..res(K::Auxiliary, "SIN", "m") });
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "L");
    let case = |name: &str, p: &str, n: (&str, _), f: Option<(&str, _)>| {
        let mut s = project(name, p, n, f);
        s.save_as(&SqliteStore, &d.path().join(format!("{name}.neodapus"))).unwrap();
        s
    };
    let all = [o.pick("PESOS"), o.pick("DLS"), o.pick("SIN")];
    use Expected::{New, Nothing};
    // Mismo dólar con otro tipo de cambio: el costo exacto, y se avisa el final.
    let mut s = case("tc", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.04))));
    let row = one(&s, &o, "DLS");
    assert!(
        row.notices.iter().any(|n| matches!(n, Notice::FinalCost { from: Ok(a), to: Ok(b), .. }
            if (a.0, b.0) == (dec!(100), dec!(125)))),
        "{:?}",
        row.notices
    );
    assert_eq!(copy_and_check(&mut s, &o, &all, "otro tipo de cambio"), [New, New, New]);
    // Sin moneda extranjera; extranjera distinta.
    let mut s = case("sin", "MXN", ("MXN", dec!(1)), None);
    assert!(refusal(&s, &o, "DLS").contains("no hay moneda extranjera"));
    assert_eq!(copy_and_check(&mut s, &o, &all, "sin extranjera"), [New, Nothing, New]);
    let mut s = case("eur", "MXN", ("MXN", dec!(1)), Some(("EUR", dec!(0.05))));
    assert!(refusal(&s, &o, "DLS").contains("USD") && refusal(&s, &o, "DLS").contains("EUR"));
    assert_eq!(copy_and_check(&mut s, &o, &all, "extranjera distinta"), [New, Nothing, New]);
    // Al revés: lo que allá es la nacional, aquí es la extranjera. No se convierte ni se cruza.
    let mut s = case("reves", "USD", ("USD", dec!(1)), Some(("MXN", dec!(20))));
    assert!(refusal(&s, &o, "PESOS").contains("moneda nacional"));
    assert_eq!(copy_and_check(&mut s, &o, &all, "al revés"), [Nothing, Nothing, New]);
    // Obra en dólares con nacional en pesos: los costos son los mismos números.
    let mut s = case("dls", "USD", ("MXN", dec!(20)), Some(("USD", dec!(1))));
    assert_eq!(copy_and_check(&mut s, &o, &all, "obra en dólares"), [New, New, New]);
    let c = &s.doc().catalog;
    assert_eq!(c.resources.all()[0].price, Some(price(Some(dec!(10)), None, 10)));
}

/// El código escrito con otras mayúsculas o espacios es la misma moneda.
#[test]
fn a_currency_code_written_differently_is_the_same() {
    let d = dir();
    let mut a = obra(&d, "A");
    add(&mut a, material("X", dec!(1)));
    let mut o = as_project(&mut a, &d.path().join("a2.neodapus"));
    o.catalog.currencies.national.code = " mxn ".into();
    let b = obra(&d, "B");
    assert_eq!(one(&b, &o, "X").outcome, Outcome::Copy);
}

/// Una obra que no dice su moneda se encuentra, pero no se copia (decisión 7).
#[test]
fn a_project_without_currency_is_found_but_not_copied() {
    let d = dir();
    let mut a = obra(&d, "Vieja");
    add(&mut a, material("X", dec!(1)));
    add(&mut a, Resource { is_compound: true, ..res(K::Auxiliary, "SIN", "m") });
    let mut o = as_project(&mut a, &d.path().join("a2.neodapus"));
    o.has_currency = false;
    let mut b = obra(&d, "B");
    for code in ["X", "SIN"] {
        let why = refusal(&b, &o, code);
        assert!(why.contains("«Vieja» no dice en qué moneda") && why.contains("ábrala"), "{why}");
    }
    assert!(command(&b, &o, &[o.pick("X"), o.pick("SIN")], true).is_none());
    // Con la clave aquí, tampoco se toma su precio.
    add(&mut b, material("X", dec!(9)));
    let row = one(&b, &o, "X");
    assert!(matches!(&row.outcome, Outcome::Exists { cannot_update: Some(w), .. } if w.contains("moneda")));
    // El comando lo comprueba aunque alguien lo arme sin la vista previa.
    o.has_currency = true;
    let pick = Pick { update_price: true, ..o.pick("X") };
    let Some(Command::ImportResources(mut i)) = command(&b, &o, &[pick], true) else { panic!() };
    i.items[0].carried.codes = None;
    let before = b.doc().clone();
    assert!(b.execute(Command::ImportResources(i)).unwrap_err().to_string().contains("no dice en qué moneda"));
    assert_eq!(*b.doc(), before);
}

// ---------------------------------------------------------------- fórmulas

/// «Mínimo 60» entre obras de distinta moneda se confirma; la fórmula llega igual (decisión 6).
#[test]
fn a_fixed_amount_in_another_currency_needs_consent() {
    let d = dir();
    let mut lib = project("L", "MXN", ("MXN", dec!(1)), None);
    for (code, f) in [("MIN", "max(costo, 60)"), ("PROP", "costo * 1.1"), ("NADA", "")] {
        add(&mut lib, Resource { formula_national: f.into(), ..material(code, dec!(10)) });
    }
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "L");
    let all = [o.pick("MIN"), o.pick("PROP"), o.pick("NADA")];
    let mut same = obra(&d, "pesos");
    assert!(preview(&same, &o, &all).iter().all(|r| !r.needs_consent()));
    let cmd = command(&same, &o, &all, false).unwrap();
    same.execute(cmd).unwrap();
    let mut other = project("dolares", "USD", ("MXN", dec!(20)), None);
    other.save_as(&SqliteStore, &d.path().join("dolares.neodapus")).unwrap();
    let rows = preview(&other, &o, &all);
    assert_eq!(rows.iter().map(PreviewRow::needs_consent).collect::<Vec<_>>(), [true, false, false]);
    let before = other.doc().clone();
    let cmd = command(&other, &o, &all, false).unwrap();
    let e = other.execute(cmd).unwrap_err().to_string();
    assert!(e.contains("«MIN»") && e.contains("max(costo, 60)"), "{e}");
    assert_eq!(*other.doc(), before, "sin aceptar no entra nada, contadores incluidos");
    // Quitando la marca del que la tiene, los demás pasan sin preguntar.
    let some = [Pick { include: false, ..all[0] }, all[1], all[2]];
    let cmd = command(&other, &o, &some, false).unwrap();
    other.execute(cmd).unwrap();
    other.undo().unwrap();
    assert_eq!(copy_and_check(&mut other, &o, &all, "aceptada"), vec![Expected::New; 3]);
    assert_eq!(other.doc().catalog.resources.all()[0].formula_national, "max(costo, 60)");
}

/// Las generales son de cada archivo: manda la de la obra y se avisa (RN‑28).
#[test]
fn general_formulas_stay_in_their_file() {
    let d = dir();
    let mut lib = project("L", "MXN", ("MXN", dec!(1)), None);
    let general =
        |e: &str| Command::SetCostFormula { kind: K::Material, part: CostPart::National, expression: e.into() };
    lib.execute(general("costo * 2")).unwrap();
    add(&mut lib, material("X", dec!(10)));
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "L");
    let mut b = obra(&d, "B");
    b.execute(general("costo * 3")).unwrap();
    let row = one(&b, &o, "X");
    let texts: Vec<String> = row.notices.iter().map(ToString::to_string).collect();
    assert_eq!(texts, ["el costo final pasa de $20.00 MXN a $30.00 MXN"]);
    copy_and_check(&mut b, &o, &[o.pick("X")], "generales");
    let c = &b.doc().catalog;
    assert_eq!(b.costs().get(c.resources.all()[0].id).unwrap().final_cost.clone().unwrap().0, dec!(30));
}

// ---------------------------------------------------------------- claves

#[test]
fn an_existing_code_is_never_repeated() {
    let d = dir();
    let mut a = obra(&d, "A");
    add(&mut a, Resource { description: "Otra cosa".into(), unit: "M".into(), ..material("acido", dec!(50)) });
    add(&mut a, Resource { price: Some(price(Some(dec!(7)), None, 1)), ..res(K::Labor, "Ácido", "jor") });
    let o = as_project(&mut a, &d.path().join("a2.neodapus"));
    let mut b = obra(&d, "B");
    let mine = add(&mut b, material("Ácido", dec!(40)));
    // En otra naturaleza es otra clave.
    assert_eq!(one(&b, &o, "Ácido").outcome, Outcome::Copy);
    // Conservar es lo que viene elegido: no hay nada que hacer.
    let row = one(&b, &o, "acido");
    assert_eq!(row.outcome, Outcome::Exists { id: mine, cannot_update: None });
    assert_eq!(copy_and_check(&mut b, &o, &[o.pick("acido")], "conservar"), [Expected::Nothing]);
    // Actualizar cambia el precio y nada más.
    let pick = Pick { update_price: true, ..o.pick("acido") };
    assert_eq!(copy_and_check(&mut b, &o, &[pick, o.pick("Ácido")], "actualizar"), [Expected::Price, Expected::New]);
    let x = b.doc().catalog.resources.get(mine).unwrap();
    assert_eq!((x.description.as_str(), x.unit.as_str()), ("Descripción de Ácido", "m"));
    assert_eq!(x.national_cost().0, dec!(50));
    // Con el mismo precio ya no hay qué actualizar.
    let row = preview(&b, &o, &[pick]).remove(0);
    assert!(matches!(&row.outcome, Outcome::Exists { cannot_update: Some(w), .. } if w.contains("mismo precio")));
    assert!(!row.acts());
}

/// Dos renglones con la misma clave en lo marcado: ninguno se elige solo.
#[test]
fn two_picks_with_the_same_code_do_not_both_enter() {
    let d = dir();
    let (mut a, mut a2) = (obra(&d, "A"), obra(&d, "A2"));
    add(&mut a, material("Peón", dec!(1)));
    add(&mut a2, material("PEON", dec!(2)));
    let (o, o2) = (as_project(&mut a, &d.path().join("1.neodapus")), as_project(&mut a2, &d.path().join("2.neodapus")));
    let mut b = obra(&d, "B");
    let sources = [o.source(), o2.source()];
    let picks = [o.pick("Peón"), Pick { source: 1, ..o2.pick("PEON") }];
    let rows = transfer::preview(b.doc(), &sources, &picks);
    assert_eq!(rows[0].outcome, Outcome::Copy);
    assert!(matches!(&rows[1].outcome, Outcome::Refused(w) if w[0].contains("ya va en esta copia")));
    // Al quitar la primera marca, la segunda queda libre.
    let other = [Pick { include: false, ..picks[0] }, picks[1]];
    assert_eq!(transfer::preview(b.doc(), &sources, &other)[1].outcome, Outcome::Copy);
    let cmd = transfer::command(b.doc(), true, &sources, &other, false, now()).unwrap();
    b.execute(cmd).unwrap();
    assert_eq!(b.doc().catalog.resources.all()[0].code, "PEON");
    // Con la clave ya aquí, dos precios para el mismo recurso tampoco pasan los dos.
    let both = [Pick { update_price: true, ..picks[0] }, Pick { update_price: true, ..picks[1] }];
    let rows = transfer::preview(b.doc(), &sources, &both);
    assert_eq!(rows.iter().filter(|r| r.acts()).count(), 1);
}

/// Con la clave repetida desde M1.1 no se adivina cuál es, y uno homologado no se toca.
#[test]
fn a_repeated_or_merged_code_is_not_guessed() {
    let d = dir();
    let mut a = obra(&d, "A");
    add(&mut a, material("X", dec!(5)));
    let o = as_project(&mut a, &d.path().join("a2.neodapus"));
    let mut b = obra(&d, "B");
    let id = |n| ResourceId(n);
    let stored = |n, code: &str| Resource { id: id(n), ..material(code, dec!(1)) };
    let mut doc = b.doc().clone();
    doc.catalog.resources = ResourceCatalog::from_stored(vec![stored(1, "X"), stored(2, "x")], [id(2)].into()).unwrap();
    doc.catalog.reconcile_prices(now(), neodapus_calc::costing(RoundingStrategy::default()));
    let twice = Session::from_document(doc.clone(), None);
    let row = one(&twice, &o, "X");
    assert!(matches!(&row.outcome, Outcome::Exists { cannot_update: Some(w), .. } if w.contains("aquí hay 2")));
    let merged = Resource { status: ResourceStatus::Merged, merged_into: Some(id(2)), ..stored(1, "X") };
    doc.catalog.resources = ResourceCatalog::from_stored(vec![merged, stored(2, "Y")], Default::default()).unwrap();
    b = Session::from_document(doc, None);
    let row = one(&b, &o, "X");
    assert!(matches!(&row.outcome, Outcome::Exists { cannot_update: Some(w), .. } if w.contains("homologado")));
}

// ---------------------------------------------------------------- estados y avisos

#[test]
fn inactive_and_merged_resources_do_not_travel() {
    let d = dir();
    let mut a = obra(&d, "A");
    let x = add(&mut a, material("X", dec!(5)));
    a.execute(Command::SetResourceStatus { id: x, status: ResourceStatus::Inactive, at: now() }).unwrap();
    let o = as_project(&mut a, &d.path().join("a2.neodapus"));
    let mut b = obra(&d, "B");
    assert!(refusal(&b, &o, "X").contains("inactivo"));
    add(&mut b, material("X", dec!(1)));
    let pick = Pick { update_price: true, ..o.pick("X") };
    assert_eq!(copy_and_check(&mut b, &o, &[pick], "inactivo"), [Expected::Nothing], "ni su precio");
}

/// Precio en cero o más viejo: se dice y todo sigue marcado (decisión 8).
#[test]
fn zero_and_older_prices_are_only_mentioned() {
    let d = dir();
    let mut a = obra(&d, "A");
    add(&mut a, material("CERO", dec!(0)));
    add(&mut a, material("VIEJO", dec!(5)));
    let o = as_project(&mut a, &d.path().join("a2.neodapus"));
    let mut b = obra(&d, "B");
    for code in ["CERO", "VIEJO"] {
        add(&mut b, Resource { price: Some(price(Some(dec!(9)), None, 200)), ..material(code, dec!(9)) });
    }
    let picks = ["CERO", "VIEJO"].map(|c| Pick { update_price: true, ..o.pick(c) });
    let rows = preview(&b, &o, &picks);
    let older = Notice::OlderPrice { there: day(10), here: day(200) };
    assert_eq!(rows[0].notices, [Notice::ZeroPrice, older.clone()]);
    assert_eq!(rows[1].notices, [older]);
    assert!(rows.iter().all(|r| r.acts() && !r.needs_consent()));
    assert_eq!(copy_and_check(&mut b, &o, &picks, "avisos"), [Expected::Price, Expected::Price]);
}

#[test]
fn what_stays_behind_is_said() {
    let d = dir();
    let mut a = obra(&d, "A");
    let id = add(&mut a, Resource { is_compound: true, ..res(K::Auxiliary, "BASICO", "m3") });
    let mut o = as_project(&mut a, &d.path().join("a2.neodapus"));
    let field = ResourceField {
        id: 0,
        sort_index: 0,
        scope: None,
        name: "Color".into(),
        kind: ResourceFieldKind::Text,
        decimals: 0,
        expression: String::new(),
    };
    let f = o.catalog.fields.add(field).unwrap();
    let mut r = o.catalog.resources.get(id).unwrap().clone();
    r.values.insert(f, ResourceValue::Text("rojo".into()));
    o.catalog.resources = ResourceCatalog::from_stored(vec![r], Default::default()).unwrap();
    let b = obra(&d, "B");
    let row = one(&b, &o, "BASICO");
    assert_eq!(
        row.notices,
        [Notice::NoRecord, Notice::WithoutComposition, Notice::LeftBehind { documents: 0, fields: 1 }]
    );
    let Some(Command::ImportResources(i)) = command(&b, &o, &[o.pick("BASICO")], false) else { panic!() };
    assert!(i.items[0].carried.resource.values.is_empty());
}

/// Volver a copiar el mismo recurso de la biblioteca cuando aquí ya tiene otra clave.
#[test]
fn a_second_copy_of_the_same_library_resource_is_mentioned() {
    let d = dir();
    let mut lib = project("L", "MXN", ("MXN", dec!(1)), None);
    add(&mut lib, material("X", dec!(10)));
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "L");
    let mut b = obra(&d, "B");
    copy_and_check(&mut b, &o, &[o.pick("X")], "primera");
    let r = Resource { code: "MIO".into(), ..b.doc().catalog.resources.all()[0].clone() };
    b.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    let row = one(&b, &o, "X");
    assert_eq!((row.outcome, row.notices), (Outcome::Copy, vec![Notice::AlreadyCopied("MIO".into())]));
}

/// La liga dice qué precio se trajo: al traer otro se renueva, y deshacer la regresa.
#[test]
fn a_new_price_from_the_same_library_resource_renews_its_link() {
    let d = dir();
    let mut lib = project("L", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
    for code in ["A", "B"] {
        add(&mut lib, material(code, dec!(10)));
    }
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "L");
    let mut b = obra(&d, "Destino");
    // «B» ya estaba en la obra: no salió de la biblioteca.
    add(&mut b, material("B", dec!(7)));
    copy_and_check(&mut b, &o, &[o.pick("A")], "alta");
    let link = |s: &Session, code: &str| {
        let c = &s.doc().catalog.resources;
        c.get(c.find_code(K::Material, code).unwrap()).unwrap().origin.clone()
    };
    let first = link(&b, "A").unwrap();
    assert_eq!((first.copied_national, first.copied_foreign), (Some(Money(dec!(10))), None));
    let o = reprice_library(&o, |_| Some(price(Some(dec!(12)), Some(dec!(3)), 40)));
    let picks: Vec<Pick> = ["A", "B"].map(|c| Pick { update_price: true, ..o.pick(c) }).to_vec();
    assert_eq!(copy_and_check(&mut b, &o, &picks, "precio nuevo"), [Expected::Price, Expected::Price]);
    let second = link(&b, "A").unwrap();
    assert_eq!((second.copied_national, second.copied_foreign), (Some(Money(dec!(12))), Some(Money(dec!(3)))));
    assert_eq!((second.copied_price_date, &second.origin_uid), (Some(day(40)), &first.origin_uid));
    assert_eq!(link(&b, "B"), None, "traer su precio no lo vuelve copia");
    b.undo().unwrap();
    assert_eq!(link(&b, "A"), Some(first));
    b.redo().unwrap();
    assert_eq!(link(&b, "A"), Some(second.clone()));
    b.save(&SqliteStore).unwrap();
    let again = Session::open(&SqliteStore, b.path().unwrap()).unwrap();
    assert_eq!(link(&again, "A"), Some(second));
}

// ---------------------------------------------------------------- familias

/// RN‑30, RN‑31 y RN‑33: por nombre, la subfamilia dentro de su familia.
#[test]
fn families_are_found_by_name_and_created_once() {
    let d = dir();
    let mut a = obra(&d, "A");
    let e = family(&mut a, None, "ELECTRICO");
    let p = family(&mut a, None, "Plomería");
    let subs = [family(&mut a, Some(e), "cable"), family(&mut a, Some(p), "Cable"), family(&mut a, Some(p), "Tubo")];
    for (i, f) in [e, subs[0], subs[1], subs[2], p].into_iter().enumerate() {
        add(&mut a, Resource { family: Some(f), ..material(&format!("R{i}"), dec!(1)) });
    }
    let o = as_project(&mut a, &d.path().join("a2.neodapus"));
    let mut b = obra(&d, "B");
    let mine = family(&mut b, None, "Eléctrico");
    let cable = family(&mut b, Some(mine), "Cáble");
    let picks: Vec<Pick> = (0..5).map(|i| o.pick(&format!("R{i}"))).collect();
    copy_and_check(&mut b, &o, &picks, "familias");
    let c = &b.doc().catalog;
    let labels: Vec<String> = c.resources.all().iter().map(|r| c.families.label(r.family)).collect();
    assert_eq!(labels, ["Eléctrico", "Eléctrico › Cáble", "Plomería › Cable", "Plomería › Tubo", "Plomería"]);
    assert_eq!((c.resources.all()[1].family, c.families.all().len()), (Some(cable), 5));
    // Deshacer quita también las que se crearon, y rehacer las regresa con su número.
    let after = content(b.doc());
    b.undo().unwrap();
    assert_eq!(b.doc().catalog.families.all().len(), 2);
    b.redo().unwrap();
    assert_eq!(content(b.doc()).0, after.0);
    assert_eq!(content(b.doc()).1, after.1);
}

// ---------------------------------------------------------------- todo o nada

/// Si uno falla no entra ninguno, y no se gastan números ni un paso de deshacer (RN‑71).
#[test]
fn a_copy_enters_whole_or_not_at_all() {
    let d = dir();
    let mut a = obra(&d, "A");
    let f = family(&mut a, None, "Nueva");
    for i in 0..5 {
        add(&mut a, Resource { family: Some(f), ..material(&format!("R{i}"), dec!(1)) });
    }
    let o = as_project(&mut a, &d.path().join("a2.neodapus"));
    let mut b = obra(&d, "B");
    let mine = add(&mut b, material("R4", dec!(9)));
    let mut picks: Vec<Pick> = (0..5).map(|i| o.pick(&format!("R{i}"))).collect();
    picks[4].update_price = true;
    let cmd = command(&b, &o, &picks, false).unwrap();
    // El que se iba a actualizar cambia mientras tanto.
    let r = Resource { description: "Cambió".into(), ..b.doc().catalog.resources.get(mine).unwrap().clone() };
    b.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    let (before, steps) = (b.doc().clone(), b.history().undo_len());
    let e = b.execute(cmd).unwrap_err().to_string();
    assert!(e.contains("«R4»") && e.contains("revísela otra vez"), "{e}");
    assert_eq!((b.doc(), b.history().undo_len()), (&before, steps));
    // Aparece aquí una de las claves que iban a entrar.
    let cmd = command(&b, &o, &picks[..4], false).unwrap();
    add(&mut b, material("r3", dec!(9)));
    let before = b.doc().clone();
    assert!(b.execute(cmd).unwrap_err().to_string().contains("ya existe"));
    assert_eq!(*b.doc(), before);
    // Bien hecha, es un solo paso.
    let cmd = command(&b, &o, &picks, false).unwrap();
    let steps = b.history().undo_len();
    let e = b.execute(cmd).unwrap();
    assert_eq!((e.resources.len(), b.history().undo_len()), (4, steps + 1));
    assert_eq!(b.history().undo_label(), Some("Copiar 3 recurso(s) y actualizar 1 precio(s)"));
}

// ---------------------------------------------------------------- al azar

/// Archivos al azar en los dos sentidos: lo que llega es lo que dice el segundo cálculo, y
/// deshacer, guardar, rehacer y abrir en cualquier orden no pierde nada.
#[test]
fn random_files_match_the_second_calculation() {
    let (mut new, mut priced, mut nothing) = (0, 0, 0);
    for round in 0..120 {
        let mut rng = Rng(9_000 + round);
        let d = dir();
        let mut a = some_project(&mut rng, "Origen");
        fill(&mut rng, &mut a, 14);
        let library = rng.maybe(2);
        let mut o = if library {
            as_library(&a, &d.path().join("o.neodapuslib"), "Mi biblioteca")
        } else {
            as_project(&mut a, &d.path().join("o.neodapus"))
        };
        let mut b = some_project(&mut rng, "Destino");
        fill(&mut rng, &mut b, 16);
        b.save_as(&SqliteStore, &d.path().join("d.neodapus")).unwrap();
        for step in 0..3 {
            let what = format!("vuelta {round}, paso {step}");
            let suppliers: Vec<u64> = b.doc().catalog.suppliers.all().iter().map(|s| s.id).collect();
            let mut picks = Vec::new();
            for r in o.catalog.resources.all() {
                if rng.maybe(3) {
                    continue;
                }
                let wanted = takes_supplier(r.kind) && !suppliers.is_empty() && rng.maybe(2);
                picks.push(Pick {
                    update_price: !rng.maybe(3),
                    missing: Some(if rng.maybe(2) { MissingPart::Keep } else { MissingPart::Zero }),
                    supplier: wanted.then(|| rng.one(&suppliers)),
                    ..Pick::new(0, r.id)
                });
            }
            let before = b.doc().clone();
            for e in copy_and_check(&mut b, &o, &picks, &what) {
                match e {
                    Expected::New => new += 1,
                    Expected::Price => priced += 1,
                    Expected::Nothing => nothing += 1,
                }
            }
            if before.catalog.resources == b.doc().catalog.resources {
                continue;
            }
            let after = content(b.doc());
            b.undo().unwrap_or_else(|e| panic!("{what}: deshacer: {e}"));
            // Ya se había guardado: los datos regresan y el historial conserva lo que pasó.
            let same = |s: &Session, r: &[Resource]| {
                let plain = |r: &Resource| Resource { updated: None, ..r.clone() };
                let now: Vec<Resource> = s.doc().catalog.resources.all().iter().map(plain).collect();
                now == r.iter().map(plain).collect::<Vec<_>>()
            };
            assert!(same(&b, before.catalog.resources.all()), "{what}: deshacer no regresó");
            assert_eq!(b.doc().catalog.families.all(), before.catalog.families.all(), "{what}");
            if rng.maybe(2) {
                b.save(&SqliteStore).unwrap();
            }
            b.redo().unwrap_or_else(|e| panic!("{what}: rehacer: {e}"));
            assert!(same(&b, &after.0), "{what}: rehacer no regresó");
            assert_eq!(b.doc().catalog.families.all(), after.1, "{what}");
            b.doc().catalog.check().unwrap_or_else(|e| panic!("{what}: {e}"));
            b.save(&SqliteStore).unwrap();
            let path = b.path().unwrap().to_path_buf();
            b = Session::open(&SqliteStore, &path).unwrap();
            assert!(b.notices().is_empty(), "{what}: {:?}", b.notices());
            // La biblioteca sigue su vida: lo ya copiado tiene precio nuevo allá.
            if library {
                o = reprice_library(&o, |r| {
                    let p = r.price.filter(|_| rng.maybe(2))?;
                    let more = |m: Money| Money(m.0 + dec!(1));
                    Some(CapturedPrice { national: p.national.map(more), foreign: p.foreign.map(more), date: day(301) })
                });
            }
        }
    }
    // Que de verdad pase de todo.
    assert!(new > 300 && priced > 60 && nothing > 100, "{new} nuevos, {priced} precios, {nothing} sin cambio");
}

/// Deshacer sin haber guardado deja el catálogo exactamente como estaba.
#[test]
fn undoing_before_saving_leaves_no_trace() {
    for round in 0..60 {
        let mut rng = Rng(77_000 + round);
        let d = dir();
        let mut a = some_project(&mut rng, "Origen");
        fill(&mut rng, &mut a, 12);
        let o = as_project(&mut a, &d.path().join("o.neodapus"));
        let mut b = some_project(&mut rng, "Destino");
        fill(&mut rng, &mut b, 6);
        let missing = Some(if rng.maybe(2) { MissingPart::Keep } else { MissingPart::Zero });
        b.save_as(&SqliteStore, &d.path().join("d.neodapus")).unwrap();
        let picks: Vec<Pick> = o
            .catalog
            .resources
            .all()
            .iter()
            .map(|r| Pick { update_price: true, missing, ..Pick::new(0, r.id) })
            .collect();
        let before = content(b.doc());
        let Some(cmd) = command(&b, &o, &picks, true) else { continue };
        b.execute(cmd).unwrap();
        let after = content(b.doc());
        for _ in 0..2 {
            b.undo().unwrap();
            assert_eq!(content(b.doc()), before, "vuelta {round}");
            assert!(!b.is_dirty(), "vuelta {round}: no queda nada por guardar");
            b.redo().unwrap();
            assert_eq!(content(b.doc()), after, "vuelta {round}");
        }
    }
}

/// Copiar 200 recursos deja 200 ligas y no cambia la biblioteca; cambiarla o borrarla no
/// cambia la obra (criterios del diseño, §10).
#[test]
fn two_hundred_copies_leave_two_hundred_links() {
    let d = dir();
    let mut lib = project("L", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
    for i in 0..200 {
        add(&mut lib, material(&format!("M{i:03}"), rust_decimal::Decimal::new(100 + i, 2)));
    }
    let path = d.path().join("l.neodapuslib");
    let o = as_library(&lib, &path, "L");
    let mut b = obra(&d, "B");
    let picks: Vec<Pick> = o.catalog.resources.all().iter().map(|r| Pick::new(0, r.id)).collect();
    assert_eq!(copy_and_check(&mut b, &o, &picks, "doscientos"), vec![Expected::New; 200]);
    assert_eq!(b.doc().catalog.resources.all().iter().filter(|r| r.origin.is_some()).count(), 200);
    let saved = Dump::read(b.path().unwrap());
    let opened = SqliteLibraryStore.open(&path).unwrap();
    let mut doc = opened.doc.clone();
    let id = doc.catalog.resources.all()[0].id;
    let costing = neodapus_calc::costing(RoundingStrategy::default());
    let meta = PriceMeta::new(PriceChange::Captured, now(), costing);
    doc.catalog.set_price(id, price(Some(dec!(999)), None, 50), meta).unwrap();
    SqliteLibraryStore.save(&path, Some(&opened), &doc).unwrap();
    let totals = b.costs().clone();
    std::fs::remove_file(&path).unwrap();
    let b = Session::open(&SqliteStore, b.path().unwrap()).unwrap();
    assert_eq!(Dump::read(b.path().unwrap()), saved);
    assert!(b.costs() == &totals && b.notices().is_empty(), "abre y calcula igual sin la biblioteca");
}

/// Decisión de Antonio (D‑151): si aquí hay costo en una moneda y el origen no lo trae, se
/// pregunta si se queda o queda en cero; sin respuesta no cambia nada, y nada se convierte.
#[test]
fn a_part_the_other_file_lacks_is_asked_for() {
    let d = dir();
    let both = |n, f, on| Resource { price: Some(price(n, f, on)), ..res(K::Material, "X", "m") };
    for (own, other, kept, zero) in [
        ((Some(dec!(100)), Some(dec!(5))), (Some(dec!(90)), None), (dec!(90), dec!(5)), (dec!(90), dec!(0))),
        ((Some(dec!(100)), Some(dec!(5))), (None, Some(dec!(4))), (dec!(100), dec!(4)), (dec!(0), dec!(4))),
    ] {
        let mut a = project("A", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
        add(&mut a, both(other.0, other.1, 20));
        let o = as_project(&mut a, &d.path().join("a.neodapus"));
        std::fs::remove_file(d.path().join("B.neodapus")).ok();
        let mut b = obra(&d, "B");
        let id = add(&mut b, both(own.0, own.1, 10));
        let pick = Pick { update_price: true, ..o.pick("X") };
        let row = &preview(&b, &o, &[pick])[0];
        let lost = row.lost.clone().expect("hay que preguntar");
        assert_eq!(lost.code, if other.1.is_none() { "USD" } else { "MXN" });
        assert!(row.needs_answer());
        // Sin marcar «actualizar» no hay nada que preguntar.
        assert!(!preview(&b, &o, &[o.pick("X")])[0].needs_answer());
        let before = b.doc().clone();
        let e = b.execute(command(&b, &o, &[pick], true).unwrap()).unwrap_err().to_string();
        assert!(e.contains("falta elegir"), "{e}");
        assert_eq!(*b.doc(), before, "sin respuesta no cambia nada");
        for (answer, (n, f)) in [(MissingPart::Keep, kept), (MissingPart::Zero, zero)] {
            let picks = [Pick { missing: Some(answer), ..pick }];
            copy_and_check(&mut b, &o, &picks, &format!("{answer:?}"));
            let r = b.doc().catalog.resources.get(id).unwrap();
            assert_eq!(r.price, Some(price(Some(n), Some(f), 20)), "{answer:?}");
            b.undo().unwrap();
            assert_eq!(b.doc().catalog.resources.get(id).unwrap().price, Some(price(own.0, own.1, 10)));
        }
    }
}

/// Solo se pregunta cuando algo se perdería: ni con un cero, ni si las dos partes vienen, ni
/// si aquí no la había.
#[test]
fn nothing_is_asked_when_nothing_is_lost() {
    let d = dir();
    let both = |n, f| Resource { price: Some(price(n, f, 10)), ..res(K::Material, "X", "m") };
    for (own, other, left) in [
        ((Some(dec!(100)), None), (Some(dec!(90)), None), (Some(dec!(90)), None)),
        ((Some(dec!(100)), Some(dec!(0))), (Some(dec!(90)), None), (Some(dec!(90)), Some(dec!(0)))),
        ((Some(dec!(100)), Some(dec!(5))), (Some(dec!(90)), Some(dec!(4))), (Some(dec!(90)), Some(dec!(4)))),
        ((Some(dec!(100)), None), (Some(dec!(90)), Some(dec!(4))), (Some(dec!(90)), Some(dec!(4)))),
    ] {
        let mut a = project("A", "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))));
        add(&mut a, both(other.0, other.1));
        let o = as_project(&mut a, &d.path().join("a.neodapus"));
        std::fs::remove_file(d.path().join("B.neodapus")).ok();
        let mut b = obra(&d, "B");
        let id = add(&mut b, both(own.0, own.1));
        let pick = Pick { update_price: true, ..o.pick("X") };
        assert!(preview(&b, &o, &[pick])[0].lost.is_none(), "{own:?} {other:?}");
        copy_and_check(&mut b, &o, &[pick], "sin preguntar");
        assert_eq!(b.doc().catalog.resources.get(id).unwrap().price, Some(price(left.0, left.1, 10)));
        // Ya tiene ese precio, aunque uno diga cero y el otro nada.
        assert!(command(&b, &o, &[pick], true).is_none());
    }
}

/// Copiar 50 000 recursos de una vez no crece con el cuadrado. El límite es amplio.
#[test]
fn fifty_thousand_are_copied_at_once() {
    let all = (0..50_000u64).map(|i| {
        let mut r = material(&format!("M{i:05}"), dec!(1));
        (r.id, r.uid) = (ResourceId(i + 1), format!("00000000-0000-4000-8000-{i:012}"));
        r
    });
    let resources = ResourceCatalog::from_stored(all.collect(), Default::default()).unwrap();
    let mut b = project("B", "MXN", ("MXN", dec!(1)), None);
    let catalog = Catalog { resources, currencies: b.doc().catalog.currencies.clone(), ..Default::default() };
    let file_uid = "00000000-0000-4000-a000-000000000001".into();
    let name = neodapus_app::transfer::SourceName::Library { file_uid, name: "L".into() };
    let source = neodapus_app::transfer::Source {
        name: &name,
        catalog: &catalog,
        has_currency: true,
        rounding: Default::default(),
        undated: &neodapus_app::sources::ALL_DATED,
    };
    let picks: Vec<Pick> = catalog.resources.all().iter().map(|r| Pick::new(0, r.id)).collect();
    let start = std::time::Instant::now();
    b.execute(transfer::command(b.doc(), true, &[source], &picks, false, now()).unwrap()).unwrap();
    let copied = start.elapsed();
    assert_eq!(b.doc().catalog.resources.all().len(), 50_000);
    b.undo().unwrap();
    assert!(b.doc().catalog.resources.all().is_empty());
    println!("copiar {copied:?}");
    if !cfg!(debug_assertions) {
        assert!(copied.as_secs() < 5, "{copied:?}");
    }
}
