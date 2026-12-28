//! Pegado de recursos de punta a punta: el texto tal como lo deja Excel, la vista previa,
//! aplicar, guardar, reabrir, deshacer y rehacer. Lo esperado está escrito a mano, recurso
//! por recurso; nada se calcula con el código que se prueba.
//!
//! La regla que cuida: un importe nunca termina en un recurso o una moneda distintos de los
//! del dato original (bitácora D-127).

use std::path::PathBuf;

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::resource_paste::{Copied, Doubt, Outcome, Place, Plan, Setup, Start, Target, plan, targets, to_tsv};
use neodapus_app::resources::{CellField, ResourceForm, duplicate, set_cell};
use neodapus_app::{AppError, ProjectDocument, Session};
use neodapus_domain::{ResourceColumn as C, *};
use neodapus_store::SqliteStore;
use rust_decimal::Decimal;

type K = ResourceKind;
const MATERIALS: ResourceList = ResourceList::Kind(K::Material);
const NATIONAL: Target = Target::Cell(CellField::National);
const FOREIGN: Target = Target::Cell(CellField::Foreign);
const CODE: Target = Target::Cell(CellField::Code);

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
}
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}
fn d(s: &str) -> Decimal {
    s.parse().unwrap()
}

/// Obra con dólares y seis materiales, M-1 a M-6, que cuestan 100 a 600 pesos.
struct Site {
    _dir: tempfile::TempDir,
    path: PathBuf,
    s: Session,
}

fn site() -> Site {
    site_with(Some("USD"))
}

fn site_with(foreign: Option<&str>) -> Site {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obra.neodapus");
    let mut doc = ProjectDocument::default();
    doc.catalog.currencies.foreign = foreign.map(|c| Currency::described(c, d("0.05")));
    let mut site = Site { _dir: dir, path: path.clone(), s: Session::from_document(doc, None) };
    for i in 1..=6 {
        site.add(K::Material, None, &format!("M-{i}"), "pza", &format!("{i}00"));
    }
    site.s.save_as(&SqliteStore, &path).unwrap();
    site
}

impl Site {
    fn add(&mut self, kind: K, sub: Option<ResourceSubkind>, code: &str, unit: &str, cost: &str) -> ResourceId {
        let mut f = ResourceForm::for_new(kind, today());
        (f.code, f.description, f.unit) = (code.into(), format!("Recurso {code}"), unit.into());
        (f.national, f.subkind) = (cost.into(), sub);
        let c = f.command(&self.s.doc().catalog, now(), today()).unwrap_or_else(|p| panic!("{code}: {p:?}"));
        self.s.execute(c.unwrap()).unwrap().resources[0]
    }
    fn catalog(&self) -> &Catalog {
        &self.s.doc().catalog
    }
    fn id(&self, code: &str) -> ResourceId {
        self.catalog().resources.all().iter().find(|r| r.code == code).unwrap_or_else(|| panic!("{code}")).id
    }
    fn get(&self, code: &str) -> &Resource {
        self.catalog().resources.get(self.id(code)).unwrap()
    }
    /// «nacional / extranjero» de cada material, por su clave.
    fn costs(&self) -> Vec<String> {
        (1..=6).map(|i| cost(self.get(&format!("M-{i}")))).collect()
    }
    fn records(&self, code: &str) -> Vec<PriceRecord> {
        self.catalog().prices.of(self.id(code)).map(|h| h.records().to_vec()).unwrap_or_default()
    }
    /// Los recursos de la lista por clave, desde `from` hacia abajo.
    fn below(&self, kind: K, from: &str) -> Vec<ResourceId> {
        let mut v: Vec<&Resource> = self.catalog().resources.of_kind(kind).collect();
        v.sort_by(|a, b| a.code.cmp(&b.code));
        v.iter().skip_while(|r| r.code != from).map(|r| r.id).collect()
    }
    /// La vista previa que se propone al pegar con ese recurso y esa columna elegidos.
    fn propose(&self, list: ResourceList, text: &str, at: Option<(&str, C)>) -> Setup {
        self.propose_with(list, text, at, &visible(list))
    }
    fn propose_with(&self, list: ResourceList, text: &str, at: Option<(&str, C)>, columns: &[C]) -> Setup {
        let kind = if let ResourceList::Kind(k) = list { k } else { K::Material };
        let targets = at.map(|(code, _)| self.below(kind, code)).unwrap_or_default();
        let place = Place { visible: columns, clicked: at.map(|(_, c)| c), targets, copied: None };
        Setup::new(self.catalog(), list, text, place).expect("trae renglones")
    }
    fn plan(&self, s: &Setup) -> Plan {
        plan(self.catalog(), s, now(), today())
    }
    /// Pega en Materiales y aplica lo que se pueda.
    fn paste(&mut self, text: &str, at: Option<(&str, C)>) -> Vec<String> {
        let s = self.propose(MATERIALS, text, at);
        self.apply(&s)
    }
    fn apply(&mut self, s: &Setup) -> Vec<String> {
        let p = self.plan(s);
        if let Some(c) = p.command.clone() {
            self.s.execute(c).unwrap();
        }
        short(&p)
    }
    /// Guarda, reabre y comprueba que el archivo dice lo mismo.
    fn reopen(&mut self) {
        let doc = self.s.doc().clone();
        self.s.save(&SqliteStore).unwrap();
        let again = Session::open(&SqliteStore, &self.path).unwrap();
        assert_eq!(again.doc(), &doc, "el archivo guarda exactamente lo que se ve");
        assert!(again.notices().is_empty(), "{:?}", again.notices());
    }
}

fn cost(r: &Resource) -> String {
    let n = |m: Option<Money>| m.map_or("-".into(), |m| m.0.normalize().to_string());
    r.price.map_or("- / -".into(), |p| format!("{} / {}", n(p.national), n(p.foreign)))
}

fn visible(list: ResourceList) -> Vec<C> {
    ResourceColumns::initial(list).into_iter().filter(|c| c.visible).map(|c| c.column).collect()
}

/// Qué va a pasar con cada renglón: «4: Costo nacional», «5: no: …».
fn short(p: &Plan) -> Vec<String> {
    let one = |r: &neodapus_app::resource_paste::PlanRow| match &r.outcome {
        Outcome::Create => format!("{}: alta", r.line),
        Outcome::Update(c) => format!("{}: {}", r.line, c.join("+")),
        Outcome::Same => format!("{}: igual", r.line),
        Outcome::Blank => format!("{}: vacío", r.line),
        Outcome::Skip => "se salta".into(),
        Outcome::Reject(why) => format!("{}: no: {why}", r.line),
    };
    p.rows.iter().map(one).collect()
}

const START: [&str; 6] = ["100 / -", "200 / -", "300 / -", "400 / -", "500 / -", "600 / -"];

// ---------------------------------------------------------------- A · filas vacías

#[test]
fn a_empty_cells_keep_their_place() {
    for (text, want) in [
        ("10.00\r\n\r\n30.00\r\n", ["10", "200", "30", "400", "500", "600"]),
        ("10.00\n \n30.00", ["10", "200", "30", "400", "500", "600"]),
        ("\r\n20.00\r\n30.00\r\n", ["100", "20", "30", "400", "500", "600"]),
        ("10\r\n\r\n\r\n\r\n50\r\n\r\n", ["10", "200", "300", "400", "50", "600"]),
        ("Costo nacional\r\n10\r\n\r\n30\r\n", ["10", "200", "30", "400", "500", "600"]),
        // Dos columnas; el segundo renglón no trae nada.
        ("10\t2026-12-01\r\n\t\r\n30\t2026-12-03\r\n", ["10", "200", "30", "400", "500", "600"]),
    ] {
        let mut w = site();
        let column = C::NationalCost;
        let columns: Vec<C> = [C::Code, C::Description, C::NationalCost, C::PriceDate].to_vec();
        let s = w.propose_with(MATERIALS, text, Some(("M-1", column)), &columns);
        w.apply(&s);
        assert_eq!(w.costs(), want.map(|n| format!("{n} / -")), "{text:?}");
    }
}

// ---------------------------------------------------------------- B · monedas

#[test]
fn b_a_foreign_header_never_lands_on_the_national_cost() {
    for (header, foreign, want) in [
        ("Costo MXN", Some("USD"), "7 / -"),
        // Sin moneda no se supone nada: se detiene (D‑131).
        ("Costo", Some("USD"), "100 / -"),
        ("Costo unitario", Some("USD"), "100 / -"),
        ("Costo", None, "100 / -"),
        ("Costo nacional MXN", Some("USD"), "7 / -"),
        ("Costo USD", Some("USD"), "100 / 7"),
        ("Precio USD", Some("USD"), "100 / 7"),
        ("P. Unitario USD", Some("USD"), "100 / 7"),
        ("Costo extranjero USD", Some("USD"), "100 / 7"),
        // Ninguna de estas monedas es de la obra: el importe no entra.
        ("Costo EUR", Some("USD"), "100 / -"),
        ("Costo extranjero EUR", Some("USD"), "100 / -"),
        ("Costo nacional USD", Some("USD"), "100 / -"),
        ("Costo USD", None, "100 / -"),
        ("Costo XYZ", Some("USD"), "100 / -"),
        // Tres letras al final que no son moneda tampoco se ignoran.
        ("PRECIO IVA", Some("USD"), "100 / -"),
        ("PRECIO ANT", Some("USD"), "100 / -"),
    ] {
        let mut w = site_with(foreign);
        w.paste(&format!("Clave\t{header}\nM-1\t7"), None);
        assert_eq!(cost(w.get("M-1")), want, "«{header}» en una obra con {foreign:?}");
    }
    // Una clave o una unidad del SAT no son la clave ni la unidad del recurso.
    let w = site();
    let s = w.propose(MATERIALS, "CLAVE\tCLAVE SAT\tUNIDAD SAT\tCOSTO\nM-1\t39121000\tH87\t7", None);
    assert_eq!(s.columns[1..3], [Target::Ignore, Target::Ignore]);
    let s = w.propose(MATERIALS, "CLAVE SAT\tCOSTO\n39121000\t7", None);
    assert_ne!(s.columns[0], CODE);
}

// ---------------------------------------------------------------- C · copiar con moneda

#[test]
fn c_what_is_copied_says_its_currency() {
    let mut a = site();
    let c = set_cell(a.catalog(), a.id("M-1"), CellField::Foreign, "9", now(), today()).unwrap().unwrap();
    a.s.execute(c).unwrap();
    let columns = [C::Code, C::NationalCost, C::ForeignCost, C::BaseCost, C::FinalCost];
    let text = to_tsv(a.catalog(), a.s.costs(), &columns, &[a.id("M-1")], true);
    let header = text.lines().next().unwrap();
    assert_eq!(header, "Clave\tCosto nacional MXN\tCosto extranjero USD\tCosto base MXN\tCosto final MXN");
    // En una obra con euros los dólares no entran como euros.
    let mut b = site_with(Some("EUR"));
    b.paste(&text, None);
    assert_eq!(cost(b.get("M-1")), "100 / -", "los dólares no son euros");
    // En una con dólares, sí.
    let mut b = site();
    b.paste(&text, None);
    assert_eq!(cost(b.get("M-1")), "100 / 9");
}

// ---------------------------------------------------------------- D · la celda elegida

#[test]
fn d_a_block_without_code_starts_in_the_clicked_column() {
    let columns = visible(MATERIALS);
    let order = [
        (C::Description, Target::Cell(CellField::Description), "Nuevo\tm"),
        (C::Unit, Target::Cell(CellField::Unit), "m\tAgregados"),
        (C::Family, Target::Cell(CellField::Family), "Agregados\tArenas"),
        (C::Subfamily, Target::Cell(CellField::Subfamily), "Arenas\t12"),
        (C::NationalCost, NATIONAL, "12\t3"),
        (C::Date, Target::Cell(CellField::Date), "2026-12-01"),
    ];
    let w = site();
    for (clicked, target, text) in order {
        let s = w.propose_with(MATERIALS, text, Some(("M-1", clicked)), &columns);
        if text == "12\t3" {
            // Dos columnas de números: se pregunta cuál costo es cada una (R‑09, D‑134).
            assert_eq!((s.columns.as_slice(), s.unnamed().len()), ([Target::Unset; 2].as_slice(), 2));
            assert!(s.by_position());
            continue;
        }
        assert_eq!(s.columns[0], target, "{clicked:?}: {text:?}");
        assert!(s.by_position(), "{clicked:?}");
    }
    let s = w.propose_with(MATERIALS, "1\t2", Some(("M-1", C::Index(1))), &C::ALL);
    assert_eq!(s.columns, [1, 2].map(|i| Target::Cell(CellField::Index(i))));
}

#[test]
fn d_codes_that_are_numbers_are_never_a_cost() {
    let mut w = site();
    for (code, price) in [("1001", "5"), ("1002", "6")] {
        w.add(K::Material, None, code, "pza", price);
    }
    let before = w.s.doc().clone();
    w.paste("1001\tCemento\tton\t11\n1002\tArena\tm3\t12", Some(("M-1", C::NationalCost)));
    let bad: Vec<String> = w
        .catalog()
        .resources
        .all()
        .iter()
        .filter(|r| cost(r).starts_with("1001") || cost(r).starts_with("1002"))
        .map(|r| r.code.clone())
        .collect();
    assert!(bad.is_empty(), "la clave entró como costo en {bad:?}");
    for i in 1..=6 {
        let code = format!("M-{i}");
        let old = before.catalog.resources.get(w.id(&code)).unwrap();
        assert_eq!(cost(w.get(&code)), cost(old), "{code}");
    }
}

// ---------------------------------------------------------------- E · encabezados

#[test]
fn e_a_row_of_data_is_not_a_header() {
    let mut w = site();
    let s = w.propose(MATERIALS, "M-1\tUnidad\nM-2\tpza", None);
    assert!(!s.header(), "«M-1 / Unidad» es un recurso, no un encabezado");
    w.apply(&s);
    assert_eq!(w.get("M-1").description, "Unidad");
    assert_eq!(w.get("M-2").description, "pza");
}

// ---------------------------------------------------------------- F · una celda mala

#[test]
fn f_one_bad_cell_does_not_move_its_column() {
    let mut w = site();
    let got = w.paste("10.00\nN/A\n12.00", Some(("M-1", C::NationalCost)));
    assert_eq!(w.costs()[..3], ["10 / -", "200 / -", "12 / -"]);
    assert!(got[1].starts_with("2: no: "), "{got:?}");
    // Con más columnas y con clave, igual.
    let mut w = site();
    let mut s = w.propose(MATERIALS, "M-1\tUno\tpza\t10\nM-2\tDos\tpza\tN/A\nM-3\tTres\tpza\t30", None);
    // Sin encabezado se pregunta qué costo es (D‑132), con la celda mala o sin ella.
    assert_eq!((s.columns[3], s.unnamed().len()), (Target::Unset, 1), "se pregunta por la columna de números");
    s.set_currency(3, CostPart::National);
    w.apply(&s);
    assert_eq!(w.costs()[..3], ["10 / -", "200 / -", "30 / -"]);
    assert_eq!(w.get("M-2").description, "Recurso M-2", "un renglón rechazado no cambia nada");
}

// ---------------------------------------------------------------- G · Compuesto y Subtipo

#[test]
fn g_compound_or_subkind_alone_can_be_pasted() {
    let mut w = site();
    let mut s = w.propose(MATERIALS, "Compuesto\n+\n\n+", Some(("M-1", C::Code)));
    assert_eq!((s.header(), s.columns.as_slice()), (true, [Target::Compound].as_slice()));
    s.check().expect("Compuesto es un dato");
    w.apply(&s);
    let marks: Vec<bool> = (1..=4).map(|i| w.get(&format!("M-{i}")).is_compound).collect();
    assert_eq!(marks, [true, false, true, false]);
    let list = ResourceList::Kind(K::Equipment);
    let rent = Some(ResourceSubkind::EquipmentRental);
    for i in 1..=2 {
        w.add(K::Equipment, rent, &format!("E-{i}"), "hr", "10");
    }
    s = w.propose(list, "Subtipo\nCosto horario\nRenta", Some(("E-1", C::Code)));
    s.check().expect("Subtipo es un dato");
    w.apply(&s);
    assert_eq!(w.get("E-1").subkind, Some(ResourceSubkind::EquipmentHourly));
    assert_eq!(w.get("E-2").subkind, rent);
    assert_eq!(cost(w.get("E-1")), "10 / -", "cambiar el subtipo no toca el precio");
}

// ---------------------------------------------------------------- H · porcentuales

#[test]
fn h_from_ordinary_to_percentage_the_cost_leaves_on_the_record() {
    let mut w = site();
    let id = w.add(K::Tool, None, "H-1", "pza", "80");
    w.s.save(&SqliteStore).unwrap();
    let list = ResourceList::Kind(K::Tool);
    let before = w.s.doc().clone();
    let s = w.propose(list, "Clave\tUnidad\nH-1\t(%)mo", None);
    let p = w.plan(&s);
    assert_eq!((p.updated(), p.losing_cost()), (1, 1), "{:?}", short(&p));
    assert!(p.rows[0].notes.iter().any(|n| n.contains("quita") && n.contains("80")), "{:?}", p.rows[0].notes);
    assert_eq!(w.s.doc(), &before, "la vista previa no cambia nada");
    w.apply(&s);
    let r = w.get("H-1");
    assert_eq!((r.percent_base, r.price), (Some(PercentBase::Labor), None));
    let last = w.records("H-1").last().unwrap().clone();
    assert_eq!((last.price.is_none(), last.previous.unwrap().national), (true, Some(Money(d("80")))));
    w.reopen();
    w.s.undo().unwrap();
    assert_eq!(cost(w.catalog().resources.get(id).unwrap()), "80 / -");
    w.reopen();
    w.s.redo().unwrap();
    assert_eq!(w.get("H-1").price, None);
    // De regreso exige el costo; con un importe la porcentual se rechaza.
    let s = w.propose(list, "Clave\tUnidad\nH-1\tpza", None);
    assert!(short(&w.plan(&s))[0].contains("capture el costo"));
    let s = w.propose(list, "Clave\tUnidad\tCosto MXN\nH-1\t(%)m\t5", None);
    assert!(short(&w.plan(&s))[0].contains("no tiene costo propio"));
    let s = w.propose(list, "Clave\tUnidad\tCosto MXN\nH-1\tpza\t5", None);
    w.apply(&s);
    assert_eq!(cost(w.get("H-1")), "5 / -");
}

// ---------------------------------------------------------------- más hallazgos

/// Una clave que aparece primero en un renglón que no entra no deja fuera al que sí.
#[test]
fn a_rejected_row_does_not_reserve_the_code() {
    let mut w = site();
    let got = w.paste("Clave\tDescripción\tUnidad\tCosto MXN\nN-1\tMalo\tpza\tx\nN-1\tBueno\tpza\t8", None);
    assert!(got[0].starts_with("2: no: "), "{got:?}");
    assert_eq!(got[1], "3: alta");
    assert_eq!((w.get("N-1").description.as_str(), cost(w.get("N-1")).as_str()), ("Bueno", "8 / -"));
}

/// Pegar con una familia nueva, cambiar un precio y guardar: deshacer llega al principio.
#[test]
fn undo_goes_all_the_way_back_after_saving() {
    let mut w = site();
    let c = set_cell(w.catalog(), w.id("M-2"), CellField::Description, "Antes", now(), today()).unwrap().unwrap();
    w.s.execute(c).unwrap();
    let mut s =
        w.propose(MATERIALS, "Clave\tDescripción\tUnidad\tCosto MXN\tFamilia\nN-1\tNuevo\tpza\t8\tTornillería", None);
    s.new_families = true;
    w.apply(&s);
    let c = set_cell(w.catalog(), w.id("N-1"), CellField::National, "9", now(), today()).unwrap().unwrap();
    w.s.execute(c).unwrap();
    w.s.save(&SqliteStore).unwrap();
    for step in 0..3 {
        w.s.undo().unwrap_or_else(|e| panic!("paso {step}: {e}"));
    }
    assert_eq!(w.get("M-2").description, "Recurso M-2");
    w.reopen();
    for step in 0..3 {
        w.s.redo().unwrap_or_else(|e| panic!("rehacer {step}: {e}"));
    }
    assert_eq!(cost(w.get("N-1")), "9 / -");
    assert_eq!(w.catalog().families.label(w.get("N-1").family), "Tornillería");
    w.reopen();
}

/// Copiar recursos con claves de treinta letras casi iguales siempre termina.
#[test]
fn copying_long_codes_always_ends() {
    let mut w = site();
    let base = "ABCDEFGHIJKLMNOPQRSTUVWXYZ12";
    let ids: Vec<ResourceId> =
        ('A'..='N').map(|c| w.add(K::Material, None, &format!("{base}{c}X"), "pza", "1")).collect();
    let done = std::thread::Builder::new().stack_size(512 * 1024).spawn({
        let catalog = w.catalog().clone();
        move || duplicate(&catalog, &ids, now())
    });
    let command = done.unwrap().join().expect("termina").unwrap();
    let total = w.catalog().resources.len();
    w.s.execute(command).unwrap();
    assert_eq!(w.catalog().resources.len(), total + 14);
    assert!(w.catalog().resources.all().iter().all(|r| r.code.chars().count() <= 30));
}

/// Generador simple para combinaciones repetibles.
struct Rng(u64);
impl Rng {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % n
    }
}

/// Matriz sin encabezados ni clave: columnas ocultas y en cualquier orden, cualquier celda
/// elegida, celdas y renglones vacíos, datos inválidos y columnas de más. Lo esperado se
/// decide aquí, celda por celda, como en una hoja de cálculo: la celda (r, c) va al recurso
/// que está r renglones abajo y a la columna que está c lugares a la derecha.
#[test]
fn a_block_without_code_lands_cell_by_cell() {
    let mut rng = Rng(24);
    let (mut asked, mut applied, mut kept) = (0, 0, 0);
    let base = site();
    for round in 0..3000 {
        let mut doc = base.s.doc().clone();
        let mut view: Vec<C> = C::ALL.into_iter().filter(|c| *c != C::Kind && rng.pick(4) > 0).collect();
        for c in [C::Code, C::Description] {
            if !view.contains(&c) {
                view.push(c);
            }
        }
        for i in (1..view.len()).rev() {
            view.swap(i, rng.pick(i + 1));
        }
        let at = rng.pick(view.len());
        let width = 1 + rng.pick(4);
        let span: Vec<Option<C>> = (0..width).map(|i| view.get(at + i).copied()).collect();
        if span.contains(&Some(C::Code)) {
            continue; // con la clave dentro no es un pegado sin clave
        }
        let from = rng.pick(4);
        let ids: Vec<ResourceId> = (1..=6).map(|i| base.id(&format!("M-{i}"))).collect();
        let place = ids[from..].to_vec();
        let mut lines = Vec::new();
        // Lo que debe quedar de cada recurso: (descripción, unidad, nacional, extranjero, índices, fecha)
        let mut want: Vec<Resource> = ids.iter().map(|id| doc.catalog.resources.get(*id).unwrap().clone()).collect();
        for r in 0..1 + rng.pick(5) {
            let blank = rng.pick(5) == 0;
            let mut new = want.get(from + r).cloned();
            let (mut bad, mut priced, mut cells) = (false, None, Vec::new());
            for c in &span {
                if blank || rng.pick(6) == 0 {
                    cells.push(String::new());
                    continue;
                }
                let wrong = rng.pick(9) == 0;
                let n = Decimal::new(1 + rng.pick(99_999) as i64, 2);
                let day = NaiveDate::from_ymd_opt(2026, 1 + rng.pick(12) as u32, 1 + rng.pick(28) as u32).unwrap();
                let numeric = matches!(c, Some(C::NationalCost | C::ForeignCost | C::Index(_)));
                let dated = matches!(c, Some(C::PriceDate | C::Date));
                let text = match c {
                    _ if wrong && (numeric || dated) => {
                        bad = true;
                        "N/A".to_string()
                    }
                    _ if numeric => n.to_string(),
                    _ if dated => day.format("%d/%m/%Y").to_string(),
                    Some(C::Unit) => "kg".into(),
                    Some(C::Compound) => "+".into(),
                    Some(C::BaseCost | C::FinalCost) => n.to_string(),
                    _ => format!("texto {}", rng.pick(50)),
                };
                if let Some(w) = new.as_mut().filter(|_| text != "N/A") {
                    let mut p = w.price.unwrap();
                    match c {
                        Some(C::Description) => w.description = text.clone(),
                        Some(C::Unit) => w.unit = text.clone(),
                        Some(C::UserCode) => w.user_code = text.clone(),
                        Some(C::Compound) => w.is_compound = true,
                        Some(C::NationalCost) => p.national = Some(Money(n)),
                        Some(C::ForeignCost) => p.foreign = Some(Money(n)),
                        Some(C::Index(i)) => w.indices[usize::from(*i) - 1] = Some(n),
                        Some(C::Date) => w.date = Some(day),
                        Some(C::PriceDate) => priced = Some(day),
                        _ => {} // familias que no existen, columnas calculadas y lo que no cabe
                    }
                    w.price = Some(p);
                }
                cells.push(text);
            }
            if let Some(mut w) = new.filter(|_| !bad) {
                let (mut p, old) = (w.price.unwrap(), want[from + r].price.unwrap());
                let changed = (p.national, p.foreign) != (old.national, old.foreign);
                p.date = match priced {
                    Some(x) if x != old.date => x,
                    _ if changed => today(),
                    _ => old.date,
                };
                w.price = Some(p);
                want[from + r] = w;
            }
            lines.push(cells.join("\t"));
        }
        if lines.iter().all(|l| l.trim().is_empty()) {
            continue;
        }
        let text = lines.join(["\n", "\r\n"][rng.pick(2)]);
        let to = Place { visible: &view, clicked: Some(view[at]), targets: place, copied: None };
        let s = Setup::new(&doc.catalog, MATERIALS, &text, to).unwrap();
        let context = format!("ronda {round}: {view:?} desde {:?}, M-{}\n{text}", view[at], from + 1);
        if s.doubt().is_some() || s.check().is_err() {
            assert!(plan(&doc.catalog, &s, now(), today()).command.is_none(), "{context}");
            asked += 1;
            continue;
        }
        let before = doc.clone();
        let p = plan(&doc.catalog, &s, now(), today());
        let undo = p.command.clone().map(|c| c.apply(&mut doc).unwrap().0);
        for (id, w) in ids.iter().zip(&want) {
            let r = doc.catalog.resources.get(*id).unwrap();
            let got = (&r.description, &r.unit, &r.user_code, r.price, r.indices, r.date, r.is_compound);
            let want = (&w.description, &w.unit, &w.user_code, w.price, w.indices, w.date, w.is_compound);
            assert_eq!(got, want, "{} {context}\n{:?}", r.code, short(&p));
        }
        assert_eq!(doc.catalog.resources.len(), before.catalog.resources.len(), "{context}");
        if let Some(undo) = undo {
            let after = doc.clone();
            let redo = undo.apply(&mut doc).unwrap().0;
            assert_eq!(doc.catalog.resources.all(), before.catalog.resources.all(), "{context}");
            redo.apply(&mut doc).unwrap();
            assert_eq!(doc.catalog.resources.all(), after.catalog.resources.all(), "{context}");
            applied += 1;
        } else {
            kept += 1;
        }
    }
    assert!(applied > 1000, "aplicados {applied}, sin cambio {kept}, con pregunta {asked}");
    println!("aplicados {applied}, sin cambio {kept}, con pregunta {asked}");
}

/// Un costo que no dice su moneda detiene el pegado hasta elegirla (decisión de Antonio, D‑131).
#[test]
fn a_cost_without_currency_waits_for_it() {
    for title in [
        "Costo",
        "COSTO",
        "Precio",
        "P. Unitario",
        "P.U.",
        "PU",
        "CU",
        "Precio unitario",
        "Costo unitario",
        "Salario",
        "Salario base",
        "$ Costo",
    ] {
        for foreign in [Some("USD"), None] {
            let mut w = site_with(foreign);
            let mut s = w.propose(MATERIALS, &format!("Clave\t{title}\nM-1\t7\nM-2\t8"), None);
            assert_eq!((s.doubt(), s.columns[1], s.unnamed().len()), (None, Target::Unset, 1), "{title}");
            assert!(s.check().unwrap_err().contains("no dice su moneda"), "{title}: {:?}", s.check());
            assert_eq!(w.plan(&s).command, None, "{title}: nada se aplica sin elegir");
            let untouched = w.costs();
            assert_eq!(w.apply(&s).len(), w.plan(&s).rows.len());
            assert_eq!(w.costs(), untouched, "{title}");
            // Se elige y entra donde se dijo; se puede cambiar antes de aplicar.
            s.set_currency(1, CostPart::National);
            assert_eq!(s.check(), Ok(()), "{title}");
            if foreign.is_some() {
                s.set_currency(1, CostPart::Foreign);
                w.apply(&s);
                assert_eq!(w.costs()[..3], ["100 / 7", "200 / 8", "300 / -"], "{title}");
            } else {
                w.apply(&s);
                assert_eq!(w.costs()[..3], ["7 / -", "8 / -", "300 / -"], "{title}");
            }
            w.reopen();
            w.s.undo().unwrap();
            assert_eq!(w.costs(), untouched, "{title}: deshacer");
        }
    }
    let w = site();
    // Sin clave también se pregunta, y «no usar» es una respuesta.
    let mut s = w.propose(MATERIALS, "Costo\tUnidad\n7\tm", Some(("M-1", C::NationalCost)));
    assert!(s.check().is_err());
    s.columns[0] = Target::Ignore;
    assert_eq!(s.check(), Ok(()));
    // Dos costos sin moneda: hay que contestar los dos, y no pueden ser el mismo.
    let mut s = w.propose(MATERIALS, "Clave\tCosto\tPrecio\nM-1\t7\t8", None);
    s.set_currency(1, CostPart::National);
    assert!(s.check().unwrap_err().contains("«Precio»"));
    s.set_currency(2, CostPart::National);
    assert!(s.check().unwrap_err().contains("Dos columnas"));
    s.set_currency(2, CostPart::Foreign);
    assert_eq!(s.check(), Ok(()));
    // Una columna de costo vacía no pregunta nada.
    let s = w.propose(MATERIALS, "Clave\tUnidad\tCosto\nM-1\tm\t", None);
    assert!(s.unnamed().is_empty());
}

/// Un dato dudoso no se aplica: se pregunta, y cada respuesta hace lo que dice.
#[test]
fn what_cannot_be_known_is_asked() {
    let w = site();
    // Todo son nombres de columna y no hay clave conocida: puede ser un encabezado raro.
    let mut s = w.propose(MATERIALS, "Clave\tProveedor\nN-1\tAcme", None);
    assert_eq!((s.doubt(), w.plan(&s).rows.len()), (Some(Doubt::Header), 0));
    assert!(s.check().is_err());
    s.set_header(false);
    assert_eq!(w.plan(&s).rows.len(), 2);
    // «Unidad» sobre Descripción puede ser la descripción.
    let mut s = w.propose(MATERIALS, "Unidad\nTubo", Some(("M-1", C::Description)));
    assert_eq!(s.doubt(), Some(Doubt::Header));
    s.set_header(false);
    assert_eq!(s.columns, [Target::Cell(CellField::Description)]);
    assert_eq!(short(&w.plan(&s)), ["1: Descripción", "2: Descripción"]);
    s.set_header(true);
    assert_eq!(
        (s.columns.as_slice(), short(&w.plan(&s))),
        ([Target::Cell(CellField::Unit)].as_slice(), vec!["2: Unidad".to_string()])
    );
    // Claves que son números, y dos costos: no se sabe si «1001» es la clave o el importe.
    let mut w = site();
    w.add(K::Material, None, "1001", "pza", "5");
    let mut s = w.propose(MATERIALS, "1001\t5", Some(("M-1", C::NationalCost)));
    assert_eq!((s.doubt(), w.plan(&s).command), (Some(Doubt::Start), None));
    s.set_start(Start::Clicked);
    // Y aunque no sea la clave, dos columnas de números pueden ser cantidad y precio (D‑134).
    assert_eq!((s.unnamed().len(), w.plan(&s).command), (2, None));
    s.set_currency(0, CostPart::National);
    s.set_currency(1, CostPart::Foreign);
    assert_eq!(short(&w.plan(&s)), ["1: Costo nacional+Costo extranjero"]);
    s.set_start(Start::Code);
    assert_eq!(s.columns[0], CODE);
    // Claves nuevas que son números, sobre un costo: tampoco entran sin preguntar.
    let s = w.propose(MATERIALS, "2001\tCemento\tsaco\t250", Some(("M-1", C::NationalCost)));
    assert_eq!((s.doubt(), w.plan(&s).command), (Some(Doubt::Start), None));
}

/// Aunque el usuario elija a mano la columna, un importe no cambia de moneda.
#[test]
fn a_currency_cannot_be_forced_by_hand() {
    let w = site();
    for (header, target) in [("Costo EUR", NATIONAL), ("Costo EUR", FOREIGN), ("Costo USD", NATIONAL)] {
        for answer in [true, false] {
            let mut s = w.propose(MATERIALS, &format!("Clave\t{header}\nM-1\t7"), None);
            s.set_header(answer);
            s.columns = vec![CODE, target];
            let why = s.check().unwrap_err();
            assert!(why.contains("convierta los importes"), "{header}: {why}");
            assert!(w.plan(&s).command.is_none());
        }
    }
    let mut s = w.propose(MATERIALS, "Clave\tCosto EUR\nM-1\t7", None);
    s.columns[1] = Target::Ignore;
    assert!(w.plan(&s).command.is_none(), "sin otro dato no hay nada que pegar");
}

/// Copiado sin encabezados en una obra con dólares y pegado en una con euros, sin pasar por
/// Excel: se recuerda la moneda.
#[test]
fn a_copy_without_headers_remembers_its_currencies() {
    let mut a = site();
    let c = set_cell(a.catalog(), a.id("M-1"), CellField::Foreign, "9", now(), today()).unwrap().unwrap();
    a.s.execute(c).unwrap();
    let columns = visible(MATERIALS);
    let text = to_tsv(a.catalog(), a.s.costs(), &columns, &[a.id("M-1")], false);
    let currencies = a.catalog().currencies.clone();
    let copied =
        Copied { text: text.clone(), columns: columns.clone(), currencies, fields: Vec::new(), with_header: false };
    let b = site_with(Some("EUR"));
    let open = |w: &Site, text: &str| {
        let to = Place { visible: &columns, clicked: None, targets: Vec::new(), copied: Some(&copied) };
        Setup::new(w.catalog(), MATERIALS, text, to).unwrap()
    };
    assert!(open(&b, &text).check().unwrap_err().contains("Hay importes en USD"));
    // En la obra de donde salió no cambia nada, con los saltos de Windows también.
    assert_eq!(short(&a.plan(&open(&a, &format!("{}\r\n", text.replace('\n', "\r\n"))))), ["1: igual"]);
}

/// R‑05: lo que se recuerda vale solo para ese texto. Uno distinto, aunque sea por una cifra o
/// por el orden, no dice qué es cada columna y se pregunta.
#[test]
fn what_is_remembered_only_counts_for_that_text() {
    let w = site();
    let columns = [C::Code, C::Description, C::Unit, C::NationalCost];
    let ids = [w.id("M-1"), w.id("M-2")];
    let text = to_tsv(w.catalog(), w.s.costs(), &columns, &ids, false);
    let currencies = w.catalog().currencies.clone();
    let copied =
        Copied { text: text.clone(), columns: columns.to_vec(), currencies, fields: Vec::new(), with_header: false };
    let open = |text: &str| {
        let view = visible(MATERIALS);
        let to = Place { visible: &view, clicked: None, targets: Vec::new(), copied: Some(&copied) };
        Setup::new(w.catalog(), MATERIALS, text, to).unwrap()
    };
    let s = open(&text);
    assert_eq!(
        (s.check(), s.columns[3], short(&w.plan(&s))),
        (Ok(()), NATIONAL, ["1: igual", "2: igual"].map(String::from).to_vec())
    );
    let lines: Vec<&str> = text.lines().collect();
    for other in [
        text.replace("200", "201"),
        lines[0].to_string(),
        format!("{}\n{}", lines[1], lines[0]),
        format!("{text}\nM-3\tRecurso M-3\tpza\t9"),
        text.replace("pza", "m"),
        "M-1\t45".to_string(),
    ] {
        let s = open(&other);
        assert!(s.check().is_err() && w.plan(&s).command.is_none(), "{other:?} se tomó por la copia: {:?}", s.columns);
    }
    // Uno con encabezados se lee por ellos, no por lo que se copió antes.
    let s = open("Clave\tCosto extranjero USD\nM-1\t9");
    assert_eq!((s.check(), s.columns.as_slice()), (Ok(()), [CODE, FOREIGN].as_slice()));
}

/// R‑05: el aviso cuenta a los que pierden su costo, y solo a ellos.
#[test]
fn the_notice_counts_the_ones_that_lose_their_cost() {
    let w = site();
    for (text, want) in [
        ("Clave\tUnidad\nM-1\t(%)mo\nM-2\t(%)m\nM-3\tkg\nM-4\t", 2),
        ("Clave\tUnidad\nM-1\tkg\nM-2\tpza", 0),
        // Uno se rechaza porque además trae un costo, y otro es nuevo y no tenía.
        ("Clave\tUnidad\tCosto MXN\nM-1\t(%)mo\t5\nM-2\t(%)mo\t", 1),
        ("Clave\tDescripción\tUnidad\nN-1\tMermas\t(%)m", 0),
    ] {
        let p = w.plan(&w.propose(MATERIALS, text, None));
        assert_eq!(p.losing_cost(), want, "{text:?}: {:?}", short(&p));
    }
}

/// Con varios recursos elegidos van a ellos y solo a ellos; con uno, de ahí hacia abajo.
#[test]
fn the_selection_decides_the_resources() {
    let w = site();
    let ids: Vec<ResourceId> = (1..=6).map(|i| w.id(&format!("M-{i}"))).collect();
    let pick = |n: &[usize]| targets(&ids, &n.iter().map(|i| ids[i - 1]).collect());
    assert_eq!(pick(&[3]), ids[2..]);
    assert_eq!(pick(&[2, 5]), [ids[1], ids[4]]);
    assert!(pick(&[]).is_empty());
    let hidden = [ids[0], ids[3]];
    assert_eq!(targets(&hidden, &ids.iter().copied().collect()), hidden, "lo que oculta un filtro no recibe nada");
    let to =
        Place { visible: &visible(MATERIALS), clicked: Some(C::NationalCost), targets: pick(&[2, 5]), copied: None };
    let s = Setup::new(w.catalog(), MATERIALS, "20\n50\n60", to).unwrap();
    let mut w = w;
    let got = w.apply(&s);
    assert_eq!(w.costs(), ["100 / -", "20 / -", "300 / -", "400 / -", "50 / -", "600 / -"]);
    assert!(got[2].starts_with("3: no: "), "{got:?}");
}

/// Una clave repetida desde M1.1 no dice de cuál es el importe.
#[test]
fn a_code_repeated_since_m11_is_not_guessed() {
    let mut w = site();
    let mut items = w.catalog().resources.all().to_vec();
    let copy = Resource { id: ResourceId(50), uid: neodapus_app::ids::new_uid(), ..items[0].clone() };
    items.push(copy);
    let marks = legacy_duplicates(items.iter().map(|r| (r.id, r.kind, r.code.as_str())));
    let mut doc = w.s.doc().clone();
    doc.catalog.resources = ResourceCatalog::from_stored(items, marks).unwrap();
    w.s = Session::from_document(doc, None);
    let got = w.paste("Clave\tCosto MXN\nM-1\t7\nM-2\t8", None);
    assert!(got[0].contains("hay 2 recursos con esa clave"), "{got:?}");
    assert_eq!(got[1], "3: Costo nacional");
    assert!(w.catalog().resources.all().iter().filter(|r| r.code == "M-1").all(|r| cost(r) == "100 / -"));
}

/// La copia es un recurso nuevo y queda activa, aunque el original esté inactivo; el
/// original sigue como estaba (P‑23).
#[test]
fn the_copy_of_an_inactive_resource_is_active() {
    let mut w = site();
    let id = w.id("M-6");
    w.s.execute(neodapus_app::resources::set_active(w.catalog(), &[id], false, now()).unwrap()).unwrap();
    let c = duplicate(w.catalog(), &[id], now()).unwrap();
    w.s.execute(c).unwrap();
    assert_eq!(w.get("M-6").status, ResourceStatus::Inactive);
    assert_eq!((w.get("M-7").status, cost(w.get("M-7")).as_str()), (ResourceStatus::Active, "600 / -"));
    w.reopen();
}

/// Cambios al azar con guardados en medio: deshacer siempre llega al principio y rehacer
/// regresa al final, sin atorarse.
#[test]
fn undo_never_gets_stuck() {
    use neodapus_app::Command;
    let mut rng = Rng(7);
    for round in 0..150 {
        let mut w = site();
        let start = w.s.doc().budget.clone();
        let steps = 4 + rng.pick(8);
        let mut done = 0;
        for i in 0..steps {
            let ids: Vec<ResourceId> = w.catalog().resources.all().iter().map(|r| r.id).collect();
            let id = ids[rng.pick(ids.len())];
            let family = w.catalog().families.all().first().map(|f| f.id);
            let command = match rng.pick(8) {
                0 => {
                    let text = format!("Clave\tDescripción\tUnidad\tCosto MXN\tFamilia\nN-{i}\tx\tpza\t8\tFam {i}");
                    let mut s = w.propose(MATERIALS, &text, None);
                    s.new_families = true;
                    w.plan(&s).command
                }
                1 => set_cell(w.catalog(), id, CellField::National, &format!("{}", 1000 + i), now(), today()).unwrap(),
                2 => duplicate(w.catalog(), &[id], now()),
                3 => Some(Command::AddFamily { parent: family.filter(|_| i % 2 == 0), name: format!("Suelta {i}") }),
                4 => family.and_then(|f| neodapus_app::families::remove(w.catalog(), f, None, now()).ok()),
                5 => neodapus_app::resources::set_active(w.catalog(), &[id], i % 2 == 0, now()),
                6 => Some(Command::RemoveResource { id }),
                _ => set_cell(w.catalog(), id, CellField::Description, &format!("d{i}"), now(), today()).unwrap(),
            };
            if let Some(c) = command {
                done += usize::from(w.s.execute(c).is_ok());
            }
            if rng.pick(2) == 0 {
                w.s.save(&SqliteStore).unwrap();
            }
        }
        let end: Vec<(String, String)> = state(&w);
        let mut renamed = false;
        for k in 0..done {
            match w.s.undo() {
                Ok(_) => {}
                // Regla aprobada (RN‑05): si otro recurso guardado ya tomó la clave, se
                // regresa con otra que se pregunta. No se atora.
                Err(AppError::Domain(DomainError::CodeTaken { id, suggestion, .. })) => {
                    w.s.undo_with(&[(id, suggestion)].into()).unwrap_or_else(|e| panic!("ronda {round}: {e}"));
                    renamed = true;
                }
                Err(e) => panic!("ronda {round}, deshacer {k} de {done}: {e}"),
            }
        }
        assert_eq!(w.s.doc().budget, start);
        if renamed {
            w.reopen();
            continue;
        }
        for i in 1..=6 {
            let code = format!("M-{i}");
            assert_eq!(
                (w.get(&code).description.clone(), cost(w.get(&code))),
                (format!("Recurso {code}"), format!("{i}00 / -"))
            );
        }
        w.reopen();
        for k in 0..done {
            w.s.redo().unwrap_or_else(|e| panic!("ronda {round}, rehacer {k} de {done}: {e}"));
        }
        assert_eq!(state(&w), end, "ronda {round}");
        w.reopen();
    }
}

fn state(w: &Site) -> Vec<(String, String)> {
    let one = |r: &Resource| {
        let family = w.catalog().families.label(r.family);
        (r.code.clone(), format!("{} {} {:?} {family}", r.description, cost(r), r.status))
    };
    w.catalog().resources.all().iter().map(one).collect()
}

/// Importes: miles, signo, precisión máxima y lo que no se acepta.
#[test]
fn amounts_are_read_exactly_or_not_at_all() {
    for (text, want) in [
        ("$1,234.50", Some("1234.5")),
        ("0", Some("0")),
        ("0.123456789012", Some("0.123456789012")),
        (" 7 ", Some("7")),
        ("1.234,56", None),
        ("12,5", None),
        ("-3", None),
        ("US$4", None),
        ("7 USD", None),
        ("1.5E+03", None),
        ("0.1234567890123", None),
        ("#¡REF!", None),
        ("1000000000000", None),
    ] {
        let mut w = site();
        let got = w.paste(&format!("Clave\tCosto MXN\nM-1\t{text}"), None);
        let want = want.map_or("100 / -".to_string(), |n| format!("{n} / -"));
        assert_eq!(cost(w.get("M-1")), want, "{text:?}: {got:?}");
    }
}

#[test]
fn nothing_changes_until_it_is_applied() {
    let w = site();
    assert_eq!(w.costs(), START);
    assert_eq!(FOREIGN.label(), "Costo extranjero");
}
