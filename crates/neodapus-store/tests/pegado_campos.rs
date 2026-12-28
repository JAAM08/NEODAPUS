//! Pegar valores de campos personalizados desde Excel (M1.2.8, sección 4.7): casos CE‑01 a
//! CE‑06, CE‑05a a CE‑05e y CT‑04a. Lo esperado está escrito a mano y se lee del archivo.

use std::path::PathBuf;

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_app::field_values::{edit_text, shown};
use neodapus_app::resource_paste::{Copied, Outcome, Place, Plan, Setup, Target, plan, to_tsv};
use neodapus_app::resources::{CellField, ResourceForm};
use neodapus_app::{Command, ProjectDocument, Session};
use neodapus_domain::{ResourceColumn as C, ResourceFieldKind as F, *};
use neodapus_store::SqliteStore;

const MATERIALS: ResourceList = ResourceList::Kind(ResourceKind::Material);
const MATERIAL: Option<ResourceKind> = Some(ResourceKind::Material);

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()
}
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_100_000, 0).unwrap()
}
fn number(name: &str) -> ResourceField {
    ResourceField::new(MATERIAL, name, F::Number)
}
fn percent(name: &str) -> ResourceField {
    ResourceField { format: FieldFormat::Percent, ..number(name) }
}
fn money(name: &str, code: &str) -> ResourceField {
    ResourceField { format: FieldFormat::Currency, currency: code.into(), ..number(name) }
}
fn date(name: &str) -> ResourceField {
    ResourceField::new(MATERIAL, name, F::Date)
}
fn text(name: &str) -> ResourceField {
    ResourceField::new(MATERIAL, name, F::Text)
}
fn to(id: u64) -> Target {
    Target::Cell(CellField::Field(id))
}

struct Site {
    _dir: tempfile::TempDir,
    path: PathBuf,
    s: Session,
    fields: Vec<u64>,
}

/// Obra con dólares, `n` materiales, M-01 en adelante, que cuestan 100, 200… y esos campos.
fn site(n: usize, fields: &[ResourceField]) -> Site {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obra.neodapus");
    let mut doc = ProjectDocument::default();
    doc.catalog.currencies.foreign = Some(Currency::described("USD", "0.05".parse().unwrap()));
    let mut s = Session::from_document(doc, None);
    for i in 1..=n {
        let mut f = ResourceForm::for_new(ResourceKind::Material, today());
        (f.code, f.description, f.unit) = (format!("M-{i:02}"), format!("Recurso {i}"), "pza".into());
        f.national = format!("{i}00");
        let c = f.command(&s.doc().catalog, now(), today()).unwrap();
        s.execute(c.unwrap()).unwrap();
    }
    for f in fields {
        s.execute(Command::AddCatalogField(Box::new(f.clone()))).unwrap();
    }
    s.save_as(&SqliteStore, &path).unwrap();
    let fields = s.doc().catalog.fields.all().iter().map(|f| f.id).collect();
    Site { _dir: dir, path, s, fields }
}

impl Site {
    fn catalog(&self) -> &Catalog {
        &self.s.doc().catalog
    }
    fn setup(&self, text: &str) -> Setup {
        let visible: Vec<C> =
            ResourceColumns::initial(MATERIALS).into_iter().filter(|c| c.visible).map(|c| c.column).collect();
        let place = Place { visible: &visible, clicked: None, targets: Vec::new(), copied: None };
        let mut s = Setup::new(self.catalog(), MATERIALS, text, place).unwrap();
        s.forget_answers();
        s
    }
    fn plan(&self, s: &Setup) -> Plan {
        plan(self.catalog(), s, now(), today())
    }
    /// Pega y dice qué pasó con cada renglón.
    fn paste(&mut self, s: &Setup) -> Vec<String> {
        assert_eq!(s.check(), Ok(()));
        let p = self.plan(s);
        assert_eq!(p.pending(), 0, "Pegar está apagado");
        if let Some(c) = p.command.clone() {
            self.s.execute(c).unwrap();
        }
        short(&p)
    }
    /// Los valores del campo n, tal como se capturan, de cada recurso por su clave.
    fn values(&self, n: usize) -> Vec<String> {
        values(self.catalog(), self.fields[n])
    }
    /// Guarda y comprueba que el archivo dice exactamente lo mismo.
    fn reopen(&mut self) {
        let doc = self.s.doc().clone();
        self.s.save(&SqliteStore).unwrap();
        let again = Session::open(&SqliteStore, &self.path).unwrap();
        assert_eq!(again.doc(), &doc);
    }
}

fn values(c: &Catalog, id: u64) -> Vec<String> {
    let f = c.fields.get(id).unwrap();
    let mut all: Vec<&Resource> = c.resources.all().iter().collect();
    all.sort_by(|a, b| a.code.cmp(&b.code));
    all.iter().map(|r| r.values.get(&id).map_or("-".into(), |v| edit_text(f, v).trim_end_matches('%').into())).collect()
}

fn short(p: &Plan) -> Vec<String> {
    let one = |r: &neodapus_app::resource_paste::PlanRow| match &r.outcome {
        Outcome::Create => "alta".to_string(),
        Outcome::Update(c) => c.join("+"),
        Outcome::Same => "igual".into(),
        Outcome::Blank => "vacío".into(),
        Outcome::Skip => "se salta".into(),
        Outcome::Reject(why) => format!("no: {why}"),
    };
    p.rows.iter().map(one).collect()
}

/// Una hoja con la clave y otra columna.
fn sheet(title: &str, cells: &[&str]) -> String {
    let rows = cells.iter().enumerate().map(|(i, c)| format!("M-{:02}\t{c}\n", i + 1));
    format!("Clave\t{title}\n{}", rows.collect::<String>())
}

/// CE‑07: sin columnas de campos se pega como en M1.2.7. Las dos fechas del recurso son
/// día/mes/año y no se pregunta nada (21F), también si hay un campo de fecha.
#[test]
fn the_dates_and_costs_of_a_resource_are_read_as_before() {
    let sheet = "Clave\tFecha\tFecha del precio\tCosto nacional MXN\nM-01\t01/02/2026\t01/02/2026\t$150.00\n\
                 M-02\t03/04/2026\t05/06/2026\t200\n";
    let run = |fields: &[ResourceField]| {
        let mut w = site(2, fields);
        let setup = w.setup(sheet);
        let said = w.paste(&setup);
        w.reopen();
        let of = |r: &Resource| {
            let p = r.price.unwrap();
            (r.code.clone(), r.date, p.date, p.national.map(|m| m.0), p.foreign)
        };
        let mut all: Vec<_> = w.catalog().resources.all().iter().map(of).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        assert!(w.catalog().resources.all().iter().all(|r| r.values.is_empty()));
        (said, all)
    };
    let day = |m: u32, d: u32| NaiveDate::from_ymd_opt(2026, m, d).unwrap();
    let plain = run(&[]);
    assert_eq!(plain.1[0], ("M-01".into(), Some(day(2, 1)), day(2, 1), Some("150".parse().unwrap()), None));
    assert_eq!(plain.1[1], ("M-02".into(), Some(day(4, 3)), day(6, 5), Some("200".parse().unwrap()), None));
    assert_eq!(run(&[date("Vence"), text("Norma"), money("Flete", "USD")]), plain);
}

/// CE‑01, CE‑02 y CE‑03.
#[test]
fn an_ambiguous_date_is_chosen_before_pasting() {
    let mut w = site(3, &[date("Vence"), text("Nota")]);
    let sheet = "Clave\tVence\tNota\nM-01\t01/02/2026\ta\nM-02\t25/01/2026\tb\nM-03\t2026-03-04\tc\n";
    let mut s = w.setup(sheet);
    let p = w.plan(&s);
    assert_eq!((p.choices.len(), p.pending()), (1, 1), "la segunda no resuelve la primera");
    assert_eq!((p.choices[0].line, p.choices[0].answer), (2, None), "sin marcar");
    assert_eq!(p.choices[0].options, ["1 de febrero de 2026", "2 de enero de 2026"]);
    assert!(p.rows[0].notes.is_empty() && matches!(&p.rows[0].outcome, Outcome::Reject(w) if w.contains("falta")));

    // CE‑03: con la columna sin usar entra lo demás y ninguna fecha.
    let mut without = s.clone();
    without.columns[1] = Target::Ignore;
    without.forget_answers();
    assert_eq!(w.paste(&without), ["Nota", "Nota", "Nota"]);
    assert_eq!((w.values(0), w.values(1)), (vec!["-".to_string(); 3], ["a", "b", "c"].map(String::from).into()));
    w.s.undo().unwrap();

    // CE‑02: se ve el valor antes de aplicar y un solo Ctrl+Z quita las tres.
    s.set_choice(1, 2, 1);
    assert!(w.plan(&s).rows[0].detail.iter().any(|t| t.contains("02/01/2026")), "{:?}", w.plan(&s).rows[0].detail);
    w.paste(&s);
    assert_eq!(w.values(0), ["02/01/2026", "25/01/2026", "04/03/2026"]);
    w.reopen();
    w.s.undo().unwrap();
    assert_eq!(w.values(0), ["-"; 3]);

    // Al cambiar la columna de destino se borra lo elegido.
    s.columns[1] = Target::Ignore;
    s.forget_answers();
    s.columns[1] = to(w.fields[0]);
    s.forget_answers();
    assert_eq!(w.plan(&s).pending(), 1);
}

/// CE‑04: cuarenta ambiguas, todas de una vez y una a mano.
#[test]
fn many_dates_are_chosen_at_once_and_one_by_hand() {
    let mut w = site(44, &[date("Vence")]);
    let cell = |i: usize| match i {
        1..=40 => format!("{:02}/{:02}/2026", (i - 1) % 6 + 1, (i - 1) / 6 % 5 + 7),
        41 => "05/05/2026".into(),
        42 => "01/25/2026".into(),
        43 => "31/04/2026".into(),
        _ => "01/02/26".to_string(),
    };
    let cells: Vec<String> = (1..=44).map(cell).collect();
    let mut s = w.setup(&sheet("Vence", &cells.iter().map(String::as_str).collect::<Vec<_>>()));
    let p = w.plan(&s);
    assert_eq!((p.choices.len(), p.pending(), p.rejected()), (40, 40, 42));
    assert_eq!(s.date_notes().len(), 1, "31/04 dice día/mes y 01/25 dice mes/día");
    for c in &p.choices {
        s.set_choice(c.column, c.line, 1);
    }
    s.set_choice(1, 2, 0);
    let out = w.paste(&s);
    assert_eq!(out.iter().filter(|o| *o == "Vence").count(), 42);
    assert!(out[42].contains("31/04/2026") && out[43].contains("01/02/26"), "{:?}", &out[42..]);
    let v = w.values(0);
    assert_eq!(v[0], "01/07/2026", "la cambiada a mano, en día/mes");
    for (i, got) in v.iter().enumerate().take(40).skip(1) {
        let (a, b) = (&cells[i][..2], &cells[i][3..5]);
        assert_eq!(*got, format!("{b}/{a}/2026"), "renglón {}", i + 2);
    }
    assert_eq!(v[40..], ["05/05/2026", "25/01/2026", "-", "-"]);
    w.reopen();
    w.s.undo().unwrap();
    assert!(w.values(0).iter().all(|v| v == "-"));
}

/// Una columna con fechas de los dos órdenes lo dice.
#[test]
fn mixed_orders_in_a_column_are_warned() {
    let w = site(3, &[date("Vence")]);
    let s = w.setup(&sheet("Vence", &["25/01/2026", "01/25/2026", "01/02/2026"]));
    assert_eq!(s.date_notes(), ["En «Vence» unas fechas vienen en día/mes y otras en mes/día: revíselas"]);
}

/// CE‑05: costos y tres campos a la vez, y un solo Ctrl+Z.
#[test]
fn fifty_rows_with_costs_and_three_fields() {
    let mut w = site(50, &[text("Norma"), percent("Merma"), date("Vence")]);
    let before = w.s.doc().clone();
    let mut sheet = "Clave\tCosto MXN\tNorma\tMerma\tVence\n".to_string();
    for i in 1..=50 {
        sheet += &format!("M-{i:02}\t{}.50\tNMX-{i}\t{i}.5%\t2026-{:02}-{:02}\n", 1000 + i, i % 12 + 1, i % 28 + 1);
    }
    let s = w.setup(&sheet);
    assert_eq!(w.plan(&s).updated(), 50);
    w.paste(&s);
    for (i, r) in w.catalog().resources.all().iter().enumerate().map(|(i, r)| (i + 1, r)) {
        assert_eq!(r.price.unwrap().national.unwrap().0.to_string(), format!("{}.50", 1000 + i));
        assert_eq!(r.values.len(), 3);
        assert_eq!(r.values[&w.fields[0]], ResourceValue::Text(format!("NMX-{i}")));
        assert_eq!(r.values[&w.fields[1]], ResourceValue::Number(format!("{i}.5").parse().unwrap()));
        let day = NaiveDate::from_ymd_opt(2026, i as u32 % 12 + 1, i as u32 % 28 + 1).unwrap();
        assert_eq!(r.values[&w.fields[2]], ResourceValue::Date(day));
    }
    w.s.undo().unwrap();
    let records = |c: &Catalog, id| c.prices.of(id).map(|h| h.records().to_vec());
    for r in before.catalog.resources.all() {
        assert_eq!(w.catalog().resources.get(r.id), Some(r), "costos y campos, de un solo Ctrl+Z");
        assert_eq!(records(w.catalog(), r.id), records(&before.catalog, r.id));
    }
    w.s.redo().unwrap();
    assert_eq!(w.values(0)[49], "NMX-50");
    w.reopen();
}

/// CE‑05a y CE‑05b.
#[test]
fn a_fraction_is_told_from_a_percentage() {
    let mut w = site(3, &[percent("Merma")]);
    let mut s = w.setup(&sheet("Merma", &["12.5", "0.125"]));
    let p = w.plan(&s);
    assert_eq!((p.choices.len(), p.pending()), (1, 1));
    assert_eq!(p.choices[0].options, ["0.125%", "12.5%"]);
    s.set_choice(1, 3, 1);
    w.paste(&s);
    assert_eq!(w.values(0), ["12.5", "12.5", "-"]);
    s.set_choice(1, 3, 0);
    w.paste(&s);
    assert_eq!(w.values(0), ["12.5", "0.125", "-"]);
    w.reopen();

    let s = w.setup(&sheet("Merma", &["12.5%", "0.125%", "125%"]));
    let p = w.plan(&s);
    assert!(p.choices.is_empty() && p.rows[2].notes.iter().any(|n| n.contains("100%")), "{:?}", p.rows[2]);
    w.paste(&s);
    assert_eq!(w.values(0), ["12.5", "0.125", "125"]);
    w.reopen();
}

/// CE‑05c y CE‑05e.
#[test]
fn a_mixed_column_asks_only_what_can_be_read_twice() {
    let mut w = site(7, &[percent("Merma")]);
    let was = w.setup(&sheet("Merma", &["7%", "7%", "7%", "7%", "7%", "7%", "7%"]));
    w.paste(&was);
    let before = w.values(0);
    let costs: Vec<_> = w.catalog().resources.all().iter().map(|r| r.price).collect();
    let mut s = w.setup(&sheet("Merma", &["12.5%", "0.5", "-0.25", "1", "0", "3", "abc"]));
    let lines = |p: &Plan| p.choices.iter().map(|c| c.line).collect::<Vec<_>>();
    assert_eq!(lines(&w.plan(&s)), [3, 4, 5]);
    s.set_choice(1, 3, 1);
    s.set_choice(1, 4, 0);
    // El botón de la columna llena solo lo que falta.
    let p = w.plan(&s);
    let missing: Vec<usize> = p.choices.iter().filter(|c| c.answer.is_none()).map(|c| c.line).collect();
    assert_eq!(missing, [5]);
    s.set_choice(1, 5, 1);
    let p = w.plan(&s);
    assert_eq!((p.updated(), p.rejected(), p.pending()), (6, 1, 0), "Pegar 6 de 7");
    assert!(short(&p)[6].contains("«Merma»") && short(&p)[6].contains("abc"), "{}", short(&p)[6]);
    w.paste(&s);
    let after = ["12.5", "50", "-0.25", "100", "0", "3", "7"];
    assert_eq!(w.values(0), after);

    w.s.undo().unwrap();
    assert_eq!(w.values(0), before);
    w.reopen();
    w.paste(&s);
    w.s.undo().unwrap();
    w.s.redo().unwrap();
    assert_eq!(w.values(0), after, "Ctrl+Y no vuelve a preguntar");
    w.reopen();
    assert_eq!(w.catalog().resources.all().iter().map(|r| r.price).collect::<Vec<_>>(), costs);
}

/// CE‑06, con encabezados que se parecen a otra cosa.
#[test]
fn misleading_headings_are_never_assumed() {
    let fields = [money("Precio", "USD"), number("Límite"), number("Calibre")];
    let mut w = site(2, &fields);
    let price = w.catalog().resources.all().iter().map(|r| r.price).collect::<Vec<_>>();
    let sheet = "Clave\tPrecio\tLimite\tCalibre\nM-01\t10\t4\t$5\nM-02\t20\t6\t$7\n";
    let mut s = w.setup(sheet);
    assert_eq!(s.columns[1..], [Target::Unset, Target::Unset, to(w.fields[2])]);
    assert_eq!(s.offer(1), Some(to(w.fields[0])), "«Precio» ofrece el campo junto a los costos");
    assert!(s.check().is_err() && w.plan(&s).command.is_none());
    s.columns[1] = to(w.fields[0]);
    s.columns[2] = to(w.fields[1]);
    s.forget_answers();
    let p = w.plan(&s);
    assert_eq!(p.rejected(), 2, "el calibre con «$» no es un número: {:?}", short(&p));
    s.columns[3] = Target::Ignore;
    s.forget_answers();
    w.paste(&s);
    assert_eq!((w.values(0), w.values(1)), (vec!["10".into(), "20".into()], vec!["4".into(), "6".into()]));
    assert_eq!(w.values(2), ["-", "-"]);
    assert_eq!(w.catalog().resources.all().iter().map(|r| r.price).collect::<Vec<_>>(), price);
    w.reopen();
}

/// CE‑06 sin encabezados: el orden de la vista solo sugiere.
#[test]
fn without_headings_the_order_has_to_be_confirmed() {
    let mut w = site(2, &[number("Calibre"), text("Norma")]);
    let visible = [C::Code, C::Field(w.fields[0]), C::Field(w.fields[1])];
    let targets: Vec<ResourceId> = w.catalog().resources.all().iter().map(|r| r.id).collect();
    let place = Place { visible: &visible, clicked: Some(C::Code), targets, copied: None };
    let mut s = Setup::new(w.catalog(), MATERIALS, "M-01\t12\tNMX\nM-02\t14\tANCE\n", place).unwrap();
    s.forget_answers();
    assert_eq!(s.columns[1..], [to(w.fields[0]), to(w.fields[1])]);
    assert_eq!(s.order_review(), Some(false));
    assert!(s.check().unwrap_err().contains("confírmelo"));
    s.review_order(true);
    assert_eq!(s.check(), Ok(()));
    // Si después se cambia un destino, hay que revisarlo otra vez.
    s.columns[2] = Target::Ignore;
    s.forget_answers();
    assert_eq!(s.order_review(), Some(false));
    s.review_order(true);
    w.paste(&s);
    assert_eq!((w.values(0), w.values(1)), (vec!["12".into(), "14".into()], vec!["-".into(), "-".into()]));
}

/// El «$» no dice la moneda; el encabezado con su moneda sí. Un número de otra región detiene
/// la columna completa.
#[test]
fn a_bare_sign_is_confirmed_and_a_foreign_number_stops_the_column() {
    let mut w = site(2, &[money("Flete", "USD"), number("Largo")]);
    let mut s = w.setup(&sheet("Flete", &["$10", "20"]));
    assert!(s.check().unwrap_err().contains("«$»"));
    assert_eq!(s.bare_signs().len(), 1);
    s.accept_sign(1, true);
    w.paste(&s);
    assert_eq!(w.values(0), ["10", "20"]);
    let s = w.setup(&sheet("Flete (USD)", &["$11", "21"]));
    assert_eq!(s.columns[1], to(w.fields[0]));
    w.paste(&s);
    assert_eq!(w.values(0), ["11", "21"]);
    let s = w.setup(&sheet("Flete", &["11 MXN", "US$ 22"]));
    let p = w.plan(&s);
    assert_eq!((p.rejected(), p.updated()), (1, 1), "{:?}", short(&p));
    assert!(short(&p)[0].contains("MXN"));
    for bad in ["1.234,50", "12,5"] {
        let s = w.setup(&sheet("Largo", &["1,234.50", bad]));
        assert!(s.check().unwrap_err().contains(bad), "{:?}", s.check());
    }
}

/// CE‑05f: la moneda que dice la hoja fuera de la celda cuenta para un campo de dinero igual que
/// para un costo: en una columna «Moneda», en un título, en una nota o en el encabezado (D‑190).
#[test]
fn a_currency_said_elsewhere_in_the_sheet_stops_a_money_field() {
    let mut w = site(2, &[money("Flete", "MXN")]);
    let f = to(w.fields[0]);
    let by_row = "Clave\tFlete\tMoneda\nM-01\t1250\tUSD\nM-02\t10\tMXN\n";
    for (sheet, says) in [
        (by_row, "el renglón 2 dice «USD» en su moneda"),
        ("Clave\tMoneda\tFlete\nM-01\tdólares\t$1,250\nM-02\tMXN\t5\n", "«dólares» en su moneda"),
        ("Clave\tFlete\tMoneda\nM-01\t1250\tcualquiera\nM-02\t10\tMXN\n", "«cualquiera» en su moneda"),
        ("Precios en USD\n\nClave\tFlete\nM-01\t1250\nM-02\t10\n", "«Precios en USD»"),
        ("Clave\tFlete\tNotas\nM-01\t1250\tprecio en USD\nM-02\t10\t\n", "«precio en USD»"),
        ("Clave\tFlete\tNotas (precios en USD)\nM-01\t1250\t\nM-02\t10\t\n", "«Notas (precios en USD)»"),
    ] {
        let s = w.setup(sheet);
        let at = s.unnamed().first().unwrap_or_else(|| panic!("{sheet:?} entra solo")).0;
        assert_eq!(s.columns[at], Target::Unset, "{sheet:?}");
        assert_eq!((s.offer(at), s.asks_field(at)), (Some(f), true));
        let why = s.check().unwrap_err();
        assert!(why.contains(says) && why.contains("Diga arriba si es ese campo"), "{why}");
        assert!(w.plan(&s).command.is_none());
    }
    // Aunque se diga que sí es ese campo, el renglón que dice otra moneda no entra.
    let mut s = w.setup(by_row);
    s.columns[1] = f;
    s.forget_answers();
    let out = w.paste(&s);
    assert!(out[0].starts_with("no:") && out[0].contains("está en USD y «Flete» es en MXN"), "{}", out[0]);
    assert_eq!(w.values(0), ["-", "10"]);
    // Un encabezado en otra moneda no se puede llevar a ese campo ni a mano, con «$» o sin él.
    for title in ["Flete (USD)", "Flete USD", "Costo USD"] {
        for cell in ["1250", "$1,250.00"] {
            let mut s = w.setup(&sheet(title, &[cell, "10"]));
            assert_ne!(s.columns[1], f);
            s.columns[1] = f;
            s.forget_answers();
            if cell.starts_with('$') {
                assert_eq!(s.bare_signs().len(), 1, "el encabezado dice otra moneda: el «$» no es la del campo");
                s.accept_sign(1, true);
            }
            let why = s.check().unwrap_err();
            assert!(why.contains("Hay importes en USD y el campo «Flete» es en MXN"), "«{title}» {cell}: {why}");
        }
    }
    assert_eq!(w.values(0), ["-", "10"]);
}

/// Si la hoja dice la misma moneda del campo, nada se pregunta; y un campo que dice la suya
/// junto a los costos no se confunde con ellos.
#[test]
fn the_same_currency_elsewhere_in_the_sheet_asks_nothing() {
    let mut w = site(2, &[money("Flete", "MXN"), money("Ajuste", "USD")]);
    for sheet in [
        "Clave\tFlete\tMoneda\nM-01\t1250\tMXN\nM-02\t10\tpesos\n",
        "Precios en MXN\n\nClave\tFlete\nM-01\t1250\nM-02\t10\n",
        "Clave\tFlete\tUnidad\nM-01\t1250\tpza\nM-02\t10\tpza\n",
    ] {
        let s = w.setup(sheet);
        assert_eq!((s.columns[1], s.check()), (to(w.fields[0]), Ok(())), "{sheet:?}");
        w.paste(&s);
        assert_eq!(w.values(0), ["1250", "10"]);
        w.s.undo().unwrap();
    }
    let s = w.setup("Clave\tCosto nacional\tMoneda\tAjuste (USD)\nM-01\t7\tMXN\t3\nM-02\t8\tMXN\t4\n");
    assert_eq!((s.columns[3], s.check()), (to(w.fields[1]), Ok(())), "«Moneda» es la del costo");
    w.paste(&s);
    assert_eq!(w.values(1), ["3", "4"]);
}

/// CE‑05g: «(1,250.00 MXN)» es un negativo escrito como en Excel. Entrar como positivo sería
/// otro dato: se rechaza y dice cómo escribirlo.
#[test]
fn an_amount_in_parentheses_never_enters_as_positive() {
    let mut w = site(3, &[money("Ajuste", "MXN")]);
    let s = w.setup(&sheet("Ajuste (MXN)", &["(1,250.00 MXN)", "-1,250.00 MXN", "MXN (3)"]));
    let out = w.paste(&s);
    assert!(out[0].contains("«Ajuste»") && out[0].contains("escríbalo con el signo menos"), "{}", out[0]);
    assert!(out[2].starts_with("no:"), "{}", out[2]);
    assert_eq!(w.values(0), ["-", "-1250", "-"]);
}

/// CT‑04a por pegado, y una celda vacía no borra.
#[test]
fn a_text_that_does_not_fit_is_rejected_whole_and_a_blank_erases_nothing() {
    let mut w = site(3, &[text("Norma")]);
    let (fits, long) = ("ñ".repeat(256), "ñ".repeat(257));
    let s = w.setup(&sheet("Norma", &[&fits, &long, "a"]));
    let out = w.paste(&s);
    assert!(out[1].contains("257") && out[1].contains("256"), "{}", out[1]);
    assert_eq!(w.values(0), [fits.clone(), "-".into(), "a".into()]);
    let s = w.setup("Clave\tNorma\tUnidad\nM-01\t\tpza\nM-02\tb\tpza\nM-03\t\tpza\n");
    w.paste(&s);
    assert_eq!(w.values(0), [fits, "b".into(), "a".into()]);
    w.reopen();
}

/// Lo calculado no se pega, y dice por qué.
#[test]
fn a_calculated_field_is_never_a_destination() {
    let double =
        ResourceField { expression: "[Largo] * 2".into(), ..ResourceField::new(MATERIAL, "Doble", F::Formula) };
    let mut w = site(2, &[number("Largo"), double]);
    let s = w.setup("Clave\tLargo\tDoble\nM-01\t3\t99\nM-02\t4\t99\n");
    assert_eq!(s.columns[1..], [to(w.fields[0]), Target::Ignore]);
    assert!(s.notes().iter().any(|n| n.contains("«Doble»") && n.contains("calcula")), "{:?}", s.notes());
    assert!(!s.words().options(MATERIALS).contains(&to(w.fields[1])));
    w.paste(&s);
    assert_eq!(w.values(0), ["3", "4"]);
}

/// CA‑11a, por pegado: un homologado no cambia y se dice quién lo reemplaza.
#[test]
fn a_merged_resource_rejects_its_values() {
    let mut w = site(2, &[text("Norma")]);
    let mut doc = w.s.doc().clone();
    let mut all = doc.catalog.resources.all().to_vec();
    (all[1].status, all[1].merged_into) = (ResourceStatus::Merged, Some(all[0].id));
    doc.catalog.resources = ResourceCatalog::from_stored(all, Default::default()).unwrap();
    w.s = Session::from_document(doc, None);
    let s = w.setup(&sheet("Norma", &["x", "y"]));
    let out = short(&w.plan(&s));
    assert_eq!(out[0], "Norma");
    assert!(out[1].starts_with("no:") && out[1].contains("M-01"), "{}", out[1]);
}

/// Lo que se copia regresa igual en la misma obra y llega bien a otra, donde el mismo número
/// es otro campo.
#[test]
fn what_is_copied_goes_to_the_field_with_the_same_name() {
    let mut from = site(2, &[text("Norma"), percent("Merma"), money("Flete", "USD"), date("Vence")]);
    let s = from.setup(
        "Clave\tNorma\tMerma\tFlete (USD)\tVence\nM-01\t\"dos\nrenglones\"\t0.5%\t10.25\t2026-02-01\nM-02\tb\t150%\t3\t2026-01-25\n",
    );
    from.paste(&s);
    assert_eq!(from.values(0), ["dos\nrenglones", "b"]);
    let columns: Vec<C> = std::iter::once(C::Code).chain(from.fields.iter().map(|f| C::Field(*f))).collect();
    let ids: Vec<ResourceId> = from.catalog().resources.all().iter().map(|r| r.id).collect();
    for with_header in [true, false] {
        let costs = neodapus_calc::CostTable::compute(from.catalog(), RoundingStrategy::HalfAwayFromZero);
        let tsv = to_tsv(from.catalog(), &costs, &columns, &ids, with_header);
        let copied = Copied {
            text: tsv.clone(),
            columns: columns.clone(),
            currencies: from.catalog().currencies.clone(),
            fields: from.catalog().fields.all().to_vec(),
            with_header,
        };
        let mut other = site(2, &[date("Vence"), money("Flete", "MXN"), text("Norma"), percent("Merma")]);
        for (c, same) in [(from.catalog().clone(), true), (other.catalog().clone(), false)] {
            let c = &c;
            let place = Place { visible: &columns, clicked: None, targets: Vec::new(), copied: Some(&copied) };
            let mut s = Setup::new(c, MATERIALS, &tsv, place).unwrap();
            s.forget_answers();
            if same {
                assert_eq!(s.check(), Ok(()));
                let p = plan(c, &s, now(), today());
                assert_eq!((p.same(), p.choices.len()), (2, 0), "{:?}", short(&p));
                continue;
            }
            assert_eq!(s.columns[3], Target::Unset, "el flete de allá es en pesos: {:?}", s.columns);
            assert!(s.check().is_err());
            s.columns[3] = Target::Ignore;
            s.forget_answers();
            let p = plan(c, &s, now(), today());
            assert_eq!((p.updated(), p.pending()), (2, 0), "{:?}", short(&p));
            other.s.execute(p.command.unwrap()).unwrap();
            break;
        }
        assert_eq!(other.values(0), ["01/02/2026", "25/01/2026"]);
        assert_eq!(other.values(1), ["-", "-"]);
        assert_eq!(other.values(2), ["dos\nrenglones", "b"]);
        assert_eq!(other.values(3), ["0.5", "150"]);
        other.reopen();
        let f = other.catalog().fields.get(other.fields[3]).unwrap();
        let v = &other.catalog().resources.all()[0].values[&other.fields[3]];
        assert_eq!(shown(f, v, RoundingStrategy::HalfAwayFromZero), "0.50%");
    }
}
