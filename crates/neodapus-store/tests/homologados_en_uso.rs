//! Los sustituidos en lo que ya existía: pegar, copiar, comparar, enviar, avisos y listas
//! (`docs/PLAN_M1.2.7.md`, sección 5 y precisión 3). Cada caso dice qué debe pasar.

mod copia_datos;

use std::collections::BTreeSet;

use chrono::NaiveDate;
use copia_datos::*;
use neodapus_app::command::Command;
use neodapus_app::compare::{self, Datum};
use neodapus_app::resource_list::{ListQuery, StatusFilter, build};
use neodapus_app::resource_paste::{Outcome as Pasted, Place, Setup, plan, to_tsv};
use neodapus_app::send::{self, Item};
use neodapus_app::sources::ALL_DATED;
use neodapus_app::transfer::{self, Outcome, Pick, Source, SourceName};
use neodapus_app::{Session, merge, validation};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteStore};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

const MATERIALS: ResourceList = ResourceList::Kind(K::Material);

fn mxn(name: &str) -> Session {
    project(name, "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))))
}
fn mat(code: &str, national: i64) -> Resource {
    Resource { price: Some(price(Some(Decimal::from(national)), None, 10)), ..res(K::Material, code, "m") }
}
fn merged(s: &mut Session, target: ResourceId, sources: &[ResourceId]) {
    let v = merge::preview(s.doc(), s.usage(), s.costs(), target, sources, day(300)).unwrap();
    s.execute(v.command(&BTreeSet::new(), now()).unwrap()).unwrap();
}
fn revert(s: &mut Session, id: ResourceId) {
    let c = merge::revert_command(&s.doc().catalog, id, now()).unwrap();
    s.execute(c).unwrap();
}
fn get(s: &Session, id: ResourceId) -> &Resource {
    s.doc().catalog.resources.get(id).unwrap()
}
fn national(s: &Session, id: ResourceId) -> Decimal {
    get(s, id).price.unwrap().national.unwrap().0
}
/// La misma obra con esas claves, como las traía una de M1.1.
fn legacy(s: &Session, codes: &[(ResourceId, &str)]) -> Session {
    let mut doc = s.doc().clone();
    let mut all = doc.catalog.resources.all().to_vec();
    for r in &mut all {
        if let Some((_, code)) = codes.iter().find(|(id, _)| *id == r.id) {
            r.code = code.to_string();
        }
    }
    let marks = legacy_duplicates(all.iter().map(|r| (r.id, r.kind, r.code.as_str())));
    doc.catalog.resources = ResourceCatalog::from_stored(all, marks).unwrap();
    Session::from_document(doc, None)
}
fn today() -> NaiveDate {
    day(359)
}

/// Pega en Materiales, aplica lo que se pueda y dice qué pasó con cada renglón.
fn paste(s: &mut Session, text: &str) -> Vec<String> {
    let visible: Vec<_> = ResourceColumns::initial(MATERIALS).iter().filter(|c| c.visible).map(|c| c.column).collect();
    let place = Place { visible: &visible, clicked: None, targets: vec![], copied: None };
    let setup = Setup::new(&s.doc().catalog, MATERIALS, text, place).unwrap();
    let p = plan(&s.doc().catalog, &setup, now(), today());
    if let Some(c) = p.command.clone() {
        s.execute(c).unwrap();
    }
    p.rows
        .iter()
        .filter_map(|r| match &r.outcome {
            Pasted::Create => Some("alta".into()),
            Pasted::Update(_) => Some("cambia".into()),
            Pasted::Reject(why) => Some(why.clone()),
            Pasted::Same => Some("igual".into()),
            _ => None,
        })
        .collect()
}

/// Decisión A: se rechaza, dice cuál es el vigente y los demás renglones entran.
#[test]
fn the_code_of_a_replaced_one_is_refused_and_says_who_stays() {
    let mut s = mxn("Obra");
    let [a, b, c] = [("A", 1), ("B", 2), ("C", 3)].map(|(x, n)| add(&mut s, mat(x, n)));
    merged(&mut s, b, &[a]);
    let got = paste(&mut s, "Clave\tCosto MXN\nA\t50\nC\t70\na\t51\nD\t5");
    assert_eq!(got[0], "«A» está homologado; el vigente es «B · Descripción de B»");
    assert_eq!(got[1], "cambia");
    assert_eq!((national(&s, a), national(&s, b), national(&s, c)), (dec!(1), dec!(2), dec!(70)));
    // Con el vigente inactivo y con otra clave.
    let r = Resource { code: "B-9".into(), ..get(&s, b).clone() };
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    s.execute(Command::SetResourceStatus { id: b, status: ResourceStatus::Inactive, at: now() }).unwrap();
    let before = s.doc().clone();
    let got = paste(&mut s, "Clave\tCosto MXN\nA\t50");
    assert_eq!(got, ["«A» está homologado; el vigente es «B-9 · Descripción de B», que está inactivo"]);
    assert_eq!(*s.doc(), before);
    // Al revertir, la clave vuelve a ser suya.
    revert(&mut s, a);
    assert_eq!(paste(&mut s, "Clave\tCosto MXN\nA\t50"), ["cambia"]);
    assert_eq!(national(&s, a), dec!(50));
}

/// Dictamen 1 del 27 de diciembre: la clave es también la del vigente y no hay duda.
#[test]
fn a_repeated_code_enters_the_one_that_stays() {
    let mut s = mxn("Obra");
    let [a, b, c, d] = ["1", "2", "3", "4"].map(|x| add(&mut s, mat(x, 1)));
    let s = legacy(&s, &[(a, "001"), (b, "001")]);
    for (t, x) in [(a, b), (b, a)] {
        let mut s = legacy(&s, &[]);
        assert_eq!(
            paste(&mut s, "Clave\tCosto MXN\n001\t9"),
            ["hay 2 recursos con esa clave en la obra; corrija la clave repetida"]
        );
        let warned = |s: &Session| validation::validate(s.doc()).iter().any(|i| i.message.contains("repetida"));
        assert!(warned(&s));
        merged(&mut s, t, &[x]);
        assert!(!warned(&s), "un sustituido ya no cuenta como repetido");
        assert!(!s.doc().catalog.repeats_code(get(&s, t)) && !s.doc().catalog.repeats_code(get(&s, x)));
        assert_eq!(paste(&mut s, "Clave\tCosto MXN\n001\t9"), ["cambia"]);
        assert_eq!((national(&s, t), national(&s, x)), (dec!(9), dec!(1)));
        // Traer su precio de otro archivo llega al mismo.
        let dir = tempfile::tempdir().unwrap();
        let mut o = mxn("Otra");
        add(&mut o, Resource { price: Some(price(Some(dec!(12)), None, 90)), ..mat("001", 1) });
        let o = as_project(&mut o, &dir.path().join("o.neodapus"));
        let mut pick = o.pick("001");
        pick.update_price = true;
        s.execute(transfer::command(s.doc(), false, &[o.source()], &[pick], true, now()).unwrap()).unwrap();
        assert_eq!((national(&s, t), national(&s, x)), (dec!(12), dec!(1)));
        while s.history().can_undo() && status(&s, x) == ResourceStatus::Merged {
            s.undo().unwrap();
        }
        assert!(warned(&s), "al deshacer, el aviso regresa");
    }
    // Tres «001»: uno en otro, y quedan dos o uno todavía activos.
    let mut three = legacy(&s, &[(c, "001")]);
    merged(&mut three, d, &[a]);
    let before = three.doc().clone();
    let got = paste(&mut three, "Clave\tCosto MXN\n001\t9");
    assert_eq!(
        got,
        ["esa clave puede ser de 3 recursos: «001 · Descripción de 2», «001 · Descripción de 3», \
        «4 · Descripción de 4»; no se elige ninguno"]
    );
    assert_eq!(*three.doc(), before);
    let mut two = legacy(&s, &[]);
    merged(&mut two, d, &[a]);
    let got = paste(&mut two, "Clave\tCosto MXN\n001\t9");
    assert!(got[0].starts_with("esa clave puede ser de 2 recursos: «001 · Descripción de 2», «4"), "{got:?}");
    // Copiar desde otra obra: tampoco se elige.
    let dir = tempfile::tempdir().unwrap();
    let mut o = mxn("Otra");
    add(&mut o, mat("001", 12));
    let o = as_project(&mut o, &dir.path().join("o.neodapus"));
    let row = transfer::preview(two.doc(), &[o.source()], &[o.pick("001")]).remove(0);
    let Outcome::Exists { cannot_update: Some(why), .. } = &row.outcome else { panic!("{:?}", row.outcome) };
    assert!(why.contains("aquí hay 2 con esa clave"), "{why}");
}

fn status(s: &Session, id: ResourceId) -> ResourceStatus {
    get(s, id).status
}

/// Pegar por posición sobre la lista de homologados tampoco los toca.
#[test]
fn pasting_by_position_on_a_replaced_one_is_refused() {
    let mut s = mxn("Obra");
    let [a, b] = [("A", 1), ("B", 2)].map(|(x, n)| add(&mut s, mat(x, n)));
    merged(&mut s, b, &[a]);
    let visible: Vec<_> = ResourceColumns::initial(MATERIALS).iter().filter(|c| c.visible).map(|c| c.column).collect();
    let place =
        Place { visible: &visible, clicked: Some(ResourceColumn::NationalCost), targets: vec![a, b], copied: None };
    let setup = Setup::new(&s.doc().catalog, MATERIALS, "50\n60", place).unwrap();
    let p = plan(&s.doc().catalog, &setup, now(), today());
    assert!(matches!(&p.rows[0].outcome, Pasted::Reject(w) if w.contains("el vigente es «B")), "{:?}", p.rows[0]);
    s.execute(p.command.unwrap()).unwrap();
    assert_eq!((national(&s, a), national(&s, b)), (dec!(1), dec!(60)));
}

/// La clave sigue ocupada (RN‑03), y el aviso dice quién la sustituye.
#[test]
fn nobody_takes_the_code_of_a_replaced_one() {
    let mut s = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, 1)));
    merged(&mut s, b, &[a]);
    let e = s.execute(Command::AddResource { resource: Box::new(mat("a", 9)), at: now() }).unwrap_err().to_string();
    assert!(e.contains("ya existe") && e.contains("está homologado: lo sustituye «B»"), "{e}");
    let r = Resource { code: "A".into(), ..get(&s, c).clone() };
    let e = s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured });
    assert!(e.unwrap_err().to_string().contains("lo sustituye «B»"));
    let form = {
        let mut f = neodapus_app::resources::ResourceForm::for_new(K::Material, today());
        f.code = "A".into();
        f.problems(&s.doc().catalog, today())
    };
    assert!(form.iter().any(|p| p.reason.contains("lo sustituye «B»")), "{form:?}");
    // Otro choque sigue diciendo lo de siempre.
    let e = s.execute(Command::AddResource { resource: Box::new(mat("c", 9)), at: now() }).unwrap_err().to_string();
    assert!(!e.contains("sustituye"), "{e}");
    // Copiar uno da una clave libre, que no es la de nadie.
    let cmd = neodapus_app::resources::duplicate(&s.doc().catalog, &[c], now()).unwrap();
    s.execute(cmd).unwrap();
}

/// Decisión 4: la obra no cambia, se dice cuál lo sustituye y no se ofrece el precio de X.
#[test]
fn a_library_that_replaced_it_does_not_offer_its_price() {
    let d = tempfile::tempdir().unwrap();
    let mut lib = mxn("L");
    for (code, n) in [("X", 1), ("Y", 2)] {
        add(&mut lib, mat(code, n));
    }
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "Maestra");
    let mut b = mxn("Obra");
    let picks = [o.pick("X")];
    b.execute(transfer::command(b.doc(), true, &[o.source()], &picks, true, now()).unwrap()).unwrap();
    // En la biblioteca cambia su precio y su descripción, y después se homologa.
    let mut l = Session::open_library(&SqliteLibraryStore, &o.path).unwrap();
    let (x, y) = (o.id("X"), o.id("Y"));
    let r = Resource { price: Some(price(Some(dec!(99)), None, 200)), specs: "otra".into(), ..get(&l, x).clone() };
    l.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    merged(&mut l, y, &[x]);
    l.save_library(&SqliteLibraryStore).unwrap();
    let o = open_library(&o.path);
    let before = b.doc().clone();
    let rows = compare::linked(b.doc(), &o.source());
    assert_eq!(rows[0].notices, ["en la biblioteca «Maestra» lo sustituye «Y»"]);
    let why = rows[0].differences().iter().find(|d| d.datum == Datum::Price).unwrap().blocked.clone().unwrap();
    assert_eq!(why, "en la biblioteca «Maestra» lo sustituye «Y»");
    assert!(rows[0].available().all(|d| d != Datum::Price) && rows[0].at_once().all(|d| d != Datum::Price));
    assert_eq!(*b.doc(), before);
    // Ni a la fuerza.
    let choice = [(rows[0].target, BTreeSet::from([Datum::Price]))].into();
    let none = compare::command(b.doc(), &o.source(), &rows, &choice, &Default::default(), true, now());
    assert!(none.is_none_or(|c| b.execute(c).is_err()));
    assert_eq!(*b.doc(), before);
    // Copiar X se rechaza y dice cuál; Y entra.
    let row = |code: &str| transfer::preview(b.doc(), &[o.source()], &[Pick::new(0, o.id(code))]).remove(0).outcome;
    let Outcome::Refused(why) = row("X") else { panic!("{:?}", row("X")) };
    assert_eq!(why[0], "está homologado en su archivo: lo sustituye «Y». Copie ese");
    assert_eq!(row("Y"), Outcome::Copy);
}

/// Enviar a una biblioteca donde ese recurso ya fue sustituido: no se toca y se dice.
#[test]
fn sending_to_a_replaced_one_changes_nothing() {
    let d = tempfile::tempdir().unwrap();
    let mut lib = mxn("L");
    let (x, y) = (add(&mut lib, mat("X", 1)), add(&mut lib, mat("Y", 2)));
    let o = as_library(&lib, &d.path().join("l.neodapuslib"), "Maestra");
    let mut b = mxn("Obra");
    b.execute(transfer::command(b.doc(), true, &[o.source()], &[o.pick("X")], true, now()).unwrap()).unwrap();
    // El ligado, y otro que solo coincide por clave.
    let linked = b.doc().catalog.resources.find_code(K::Material, "X").unwrap();
    let r = Resource { price: Some(price(Some(dec!(77)), None, 250)), ..get(&b, linked).clone() };
    b.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    let mut loose = mxn("Suelta");
    add(&mut loose, mat("X", 55));
    let mut l = Session::open_library(&SqliteLibraryStore, &o.path).unwrap();
    merged(&mut l, y, &[x]);
    l.save_library(&SqliteLibraryStore).unwrap();
    let SourceName::Library { file_uid, .. } = &o.name else { panic!() };
    for s in [&b, &loose] {
        let name = SourceName::Project { name: s.doc().info.name.clone() };
        let src = Source {
            name: &name,
            catalog: &s.doc().catalog,
            has_currency: true,
            rounding: RoundingStrategy::default(),
            undated: &ALL_DATED,
            carry: &neodapus_app::carry::NOTHING,
        };
        let picks: Vec<Pick> = s.doc().catalog.resources.all().iter().map(|r| Pick::new(0, r.id)).collect();
        let sent = send::review(l.doc(), file_uid, &src, &picks);
        let Item::There(row) = &sent[0].item else { panic!("{sent:?}") };
        assert!(row.notices.contains(&"en la biblioteca lo sustituye «Y»".to_string()), "{:?}", row.notices);
        assert_eq!(row.available().count(), 0, "{:?}", row.differences());
        let all = Datum::ALL.into_iter().collect();
        let choice = [(row.target, all)].into();
        assert_eq!(send::commands(l.doc(), &src, &sent, &choice, &Default::default(), true, now()).len(), 0);
    }
}

/// Decisión 3: un sustituido solo sale con su filtro, con cuál lo sustituyó.
#[test]
fn a_replaced_one_is_seen_only_with_its_filter() {
    let mut s = mxn("Obra");
    let [a, b, _c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, 1)));
    merged(&mut s, b, &[a]);
    let list = |s: &Session, status| {
        let mut q = ListQuery::default();
        q.set_status(status);
        let v = build(&s.doc().catalog, s.costs(), MATERIALS, &q, None);
        (v.ids.contains(&a), v.ids.len(), v.total)
    };
    assert_eq!(list(&s, StatusFilter::All), (false, 2, 2));
    assert_eq!(list(&s, StatusFilter::Active), (false, 2, 2));
    assert_eq!(list(&s, StatusFilter::Inactive), (false, 0, 2));
    assert_eq!(list(&s, StatusFilter::Merged), (true, 1, 1));
    use ResourceColumn as C;
    let text = to_tsv(&s.doc().catalog, s.costs(), &[C::Code, C::ReplacedBy], &[a], true);
    assert_eq!(text, "Clave\tLo sustituye\nA\tB · Descripción de B");
    // Ese texto pegado de vuelta no convierte la columna en un dato.
    let before = s.doc().clone();
    let got = paste(&mut s, &text);
    assert!(got.iter().all(|t| t.contains("está homologado")), "{got:?}");
    assert_eq!(*s.doc(), before);
    // En la búsqueda general solo sale si se piden los que no están activos.
    let find = |all| neodapus_app::search::search(s.doc(), "Descripción de A", 40, all);
    assert_eq!(find(false).len(), 0);
    assert_eq!(find(true)[0].context, "Catálogo · Materiales · homologado: lo sustituye «B»");
    // Guardar y abrir no cambia las columnas de nadie.
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("o.neodapus");
    s.save_as(&SqliteStore, &p).unwrap();
    assert_eq!(*Session::open(&SqliteStore, &p).unwrap().doc(), *s.doc());
    revert(&mut s, a);
    assert_eq!((list(&s, StatusFilter::All), list(&s, StatusFilter::Merged)), ((true, 3, 3), (false, 0, 0)));
}
