//! Medición del buscador (`--medir-busqueda <carpeta>`), como la pide la sección 4 de
//! `docs/PLAN_M1.2.9.md`: el programa de verdad, con la ventana de F5 abierta, sobre una
//! biblioteca de 50 000 recursos con datos fáciles y otra con datos revueltos.
//!
//! Cuenta desde que se pide la búsqueda hasta que los resultados están listos para dibujarse,
//! con el orden incluido. Decide el peor de los 30 tiempos de cada caso, no el promedio, y se
//! guardan todos. El límite lo decidió Antonio y solo él lo cambia (D‑195).

use std::cmp::Ordering as Order;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Instant;

use chrono::NaiveDate;
use neodapus_app::sources::{Book, Hit, SortBy};
use neodapus_app::{LibraryDocument, ProjectDocument, Session};
use neodapus_domain::text::{natural_cmp, natural_reading};
use neodapus_domain::{
    CapturedPrice, Catalog, Currency, CurrencySet, LibraryInfo, Money, ProjectInfo, Resource, ResourceColumn as C,
    ResourceId, ResourceKind, ResourceStatus,
};
use rust_decimal::Decimal;

use crate::app::NeoApp;
use crate::dialogs::resource_search::{COLUMNS, From, Target};

const TOTAL: usize = 50_000;
const TIMES: usize = 30;
const LIMIT_MS: f64 = 200.0;
/// Lo que se busca en la descripción, con todas las palabras, y cuántos deben salir.
const TEXTS: [(&str, usize); 3] = [("cobre desnudo", 3_570), ("cobre obra", 10_712), ("para obra", TOTAL)];
const DATA: [&str; 2] = ["fáciles", "revueltos"];

fn times() -> usize {
    std::env::var("NEODAPUS_VUELTAS").ok().and_then(|v| v.parse().ok()).unwrap_or(TIMES)
}

fn column_name(by: SortBy) -> String {
    match by {
        SortBy::Source => "Fuente".into(),
        SortBy::Column(c) => c.label().to_string(),
    }
}

/// Un caso: qué datos, qué texto y qué columna.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Case {
    data: usize,
    text: usize,
    column: usize,
}

impl Case {
    fn all_of(data: usize) -> impl Iterator<Item = Self> {
        (0..TEXTS.len()).flat_map(move |text| (0..COLUMNS.len()).map(move |column| Self { data, text, column }))
    }

    fn label(self) -> String {
        let (text, count) = TEXTS[self.text];
        format!("datos {}, «{text}» ({count}), por {}", DATA[self.data], column_name(COLUMNS[self.column].0))
    }
}

/// Números al azar con semilla fija: los mismos en todos los equipos.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn one<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len())]
    }
}

const NAMES: [&str; 12] = [
    "Cable",
    "Tubo conduit",
    "Conector",
    "Interruptor termomagnético",
    "Poste",
    "Válvula",
    "Tornillería",
    "Señalización",
    "Lámina",
    "Ángulo",
    "Registro",
    "Ñandutí galvanizado",
];
const UNITS: [&str; 10] = ["m", "pza", "kg", "ROLLO", "m²", "m³", "lote", "jgo", "caja", "ton"];
const FAMILIES: [&str; 10] = [
    "Eléctrico",
    "Acero",
    "Acabados",
    "Plomería",
    "Herrería",
    "Ñoño",
    "Agregados",
    "Cancelería",
    "Señales",
    "Aire acondicionado",
];

/// La biblioteca. Con `mixed`, las claves, descripciones, familias, unidades, naturalezas,
/// estados, costos y fechas van revueltos, como en un catálogo que creció con los años.
fn library(mixed: bool) -> Result<LibraryDocument, String> {
    let mxn = Currency::described("MXN", Decimal::ONE);
    let currencies = CurrencySet { project: mxn.clone(), national: mxn, foreign: None };
    let mut c = Catalog { currencies, ..Catalog::default() };
    let mut random = Random(0x0129_2026_1229);
    let mut families = Vec::new();
    if mixed {
        for f in FAMILIES {
            let id = c.families.add(None, f).map_err(|e| e.to_string())?;
            families.push(id);
            for s in ["De línea", "Especial", "Importado"] {
                families.push(c.families.add(Some(id), s).map_err(|e| e.to_string())?);
            }
        }
    }
    // Qué lugar le toca a cada uno: los primeros llevan las palabras que se buscan.
    let mut place: Vec<usize> = (0..TOTAL).collect();
    if mixed {
        (1..TOTAL).rev().for_each(|i| place.swap(i, random.below(i + 1)));
    }
    let first = NaiveDate::from_ymd_opt(2024, 1, 1).expect("fecha");
    for (i, at) in place.into_iter().enumerate() {
        let words = match at {
            n if n < TEXTS[0].1 => "de cobre desnudo",
            n if n < TEXTS[1].1 => "de cobre forrado",
            _ => "de aluminio",
        };
        let mut r = if mixed {
            let kind = [ResourceKind::Material, ResourceKind::Labor, ResourceKind::Equipment][random.below(8) / 6];
            let code = match at % 3 {
                0 => format!("{}-{at}", random.one(&["CAB", "cab", "Tub", "Ñ"])),
                1 => format!("{}{at:06}", random.one(&["3M-", "A.", "E/"])),
                _ => format!("{at}-{}", random.one(&["B", "rev 2", "X10"])),
            };
            let description = format!(
                "{} {words} de {} mm, marca {} {}, para obra {}",
                random.one(&NAMES),
                random.below(400),
                random.one(&["Órbita", "sigma", "ACME", "Línea 9"]),
                random.below(90),
                random.one(&["pública", "privada", "nueva", "en zona 10", "en zona 9"]),
            );
            let mut r = Resource::new(neodapus_app::ids::new_uid(), kind, code, description, random.one(&UNITS));
            r.family = (random.below(12) > 0).then(|| families[random.below(families.len())]);
            if random.below(20) == 0 {
                r.status = ResourceStatus::Inactive;
            }
            r
        } else {
            let description = format!("Cable {words} calibre {}, para obra", i % 14);
            let code = format!("M-{i:05}");
            Resource::new(neodapus_app::ids::new_uid(), ResourceKind::Material, code, description, "m")
        };
        let (cents, days) = if mixed { (random.below(9_000_000) as i64, random.below(900)) } else { (at as i64, 0) };
        let national = Some(Money(Decimal::new(cents, 2)));
        r.price = Some(CapturedPrice { national, foreign: None, date: first + chrono::Days::new(days as u64) });
        c.resources.add(r).map_err(|e| e.to_string())?;
    }
    let info = LibraryInfo { name: format!("Datos {}", DATA[usize::from(mixed)]), ..Default::default() };
    Ok(LibraryDocument { info, catalog: c })
}

/// Los que salieron van en el orden de esa columna y, si empatan, en el de su clave. Se
/// compara de dos en dos con lo que dice el archivo, sin usar el orden que se mide.
fn in_order(book: &Book, found: &[Hit], by: SortBy) -> Result<(), String> {
    let c = &book.file.doc.catalog;
    let get = |h: &Hit| c.resources.get(h.id).ok_or("un resultado no está en la biblioteca");
    for w in found.windows(2) {
        let (a, b) = (get(&w[0])?, get(&w[1])?);
        let cost = |r: &Resource| r.price.and_then(|p| p.national).map(|m| m.0);
        let read = |x: &str, y: &str| natural_reading(x, y);
        let o = match by {
            SortBy::Source => Order::Equal,
            SortBy::Column(C::Status) => a.status.key().cmp(b.status.key()),
            SortBy::Column(C::Code) => read(&a.code, &b.code),
            SortBy::Column(C::Description) => read(&a.description, &b.description),
            SortBy::Column(C::Unit) => read(&a.unit, &b.unit),
            SortBy::Column(C::FinalCost) => cost(a).cmp(&cost(b)),
            SortBy::Column(C::PriceDate) => a.cost_date().cmp(&b.cost_date()),
            SortBy::Column(C::Kind) => a.kind.cmp(&b.kind),
            SortBy::Column(C::Family) => match (a.family, b.family) {
                (Some(_), Some(_)) => {
                    let main = |r: &Resource| {
                        let f = r.family.and_then(|id| c.families.get(id));
                        f.and_then(|f| c.families.get(f.parent.unwrap_or(f.id))).map_or("", |f| f.name.as_str())
                    };
                    read(main(a), main(b))
                }
                (x, y) => x.is_some().cmp(&y.is_some()),
            },
            SortBy::Column(other) => return Err(format!("no se sabe revisar «{}»", other.label())),
        };
        let tied = || natural_cmp(&a.code, &b.code).then(a.kind.cmp(&b.kind)).then(a.id.0.cmp(&b.id.0));
        if o.then_with(tied) == Order::Greater {
            return Err(format!("«{}» quedó antes que «{}»", a.code, b.code));
        }
    }
    Ok(())
}

/// El peor de cada caso y los que no cumplen. Lo que no se midió completo tampoco cumple.
fn judge(all: &BTreeMap<Case, Vec<f64>>, wanted: usize) -> (Vec<(Case, f64)>, Vec<String>) {
    let (mut worst, mut over) = (Vec::new(), Vec::new());
    for case in (0..DATA.len()).flat_map(Case::all_of) {
        let of = all.get(&case).map_or(&[][..], Vec::as_slice);
        let max = of.iter().copied().fold(f64::NAN, f64::max);
        if of.len() < wanted {
            over.push(format!("{}: se midió {} de {wanted} veces", case.label(), of.len()));
        } else if max.is_nan() || max >= LIMIT_MS {
            over.push(format!("{}: {max:.1} ms; debe ser menor de {LIMIT_MS:.0}", case.label()));
        }
        worst.push((case, max));
    }
    (worst, over)
}

pub struct Measure {
    dir: PathBuf,
    /// Las bibliotecas que faltan de medir.
    left: Vec<usize>,
    now: Option<Turn>,
    times: BTreeMap<Case, Vec<f64>>,
    /// Lo que dio la primera vuelta de cada caso: las demás deben dar lo mismo.
    first: BTreeMap<Case, Vec<ResourceId>>,
    reads: Vec<String>,
    problems: Vec<String>,
    frames: u64,
    closing: bool,
}

/// La biblioteca que se está midiendo y los casos que le faltan.
struct Turn {
    data: usize,
    path: PathBuf,
    asked: Instant,
    cases: Vec<Case>,
    read: bool,
}

impl Measure {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        Self {
            dir,
            left: (0..DATA.len()).rev().collect(),
            now: None,
            times: BTreeMap::new(),
            first: BTreeMap::new(),
            reads: Vec::new(),
            problems: Vec::new(),
            frames: 0,
            closing: false,
        }
    }

    /// Se llama al empezar cada cuadro.
    pub fn tick(&mut self, app: &mut NeoApp, ctx: &egui::Context) {
        ctx.request_repaint();
        self.frames += 1;
        if self.closing {
            app.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.frames < 20 {
            return;
        }
        let Some(mut turn) = self.now.take() else {
            let Some(data) = self.left.pop() else { return self.finish() };
            match self.begin(app, ctx, data) {
                Ok(turn) => self.now = Some(turn),
                Err(e) => self.problems.push(format!("datos {}: {e}", DATA[data])),
            }
            return;
        };
        if !turn.read {
            let Some(book) = app.books.get(&turn.path) else {
                if app.books.problem(&turn.path).is_some() || turn.asked.elapsed().as_secs() > 120 {
                    self.problems.push(format!("datos {}: no se leyó la biblioteca", DATA[turn.data]));
                } else {
                    self.now = Some(turn);
                }
                return;
            };
            let count = book.file.doc.catalog.resources.all().len();
            let took = ms(turn.asked);
            self.reads.push(format!("datos {}: {count} recursos en {took:.0} ms", DATA[turn.data]));
            if count != TOTAL {
                self.problems.push(format!("la biblioteca trae {count} recursos y no {TOTAL}"));
            }
            turn.read = true;
            // Un cuadro más, para que la ventana la tome.
            self.now = Some(turn);
            return;
        }
        // Una búsqueda por cuadro; la ventana dibuja después sus resultados.
        if let Some(case) = turn.cases.pop() {
            if let Err(e) = self.one(app, &turn, case) {
                self.problems.push(format!("{}: {e}", case.label()));
                return;
            }
            self.now = Some(turn);
        } else {
            app.dialogs.search = None;
            let _ = std::fs::remove_file(&turn.path);
        }
    }

    fn begin(&mut self, app: &mut NeoApp, ctx: &egui::Context, data: usize) -> Result<Turn, String> {
        let path = self.dir.join(format!("biblioteca-{data}.neodapuslib"));
        let _ = std::fs::remove_file(&path);
        app.libraries.save(&path, None, &library(data == 1)?).map_err(|e| e.to_string())?;
        let info = ProjectInfo { name: "Medición".into(), ..Default::default() };
        app.session = Some(Session::from_document(ProjectDocument::new(info), None));
        app.register_library(&path);
        let entry = app.prefs.libraries.entries().iter().find(|e| e.path == path).ok_or("no se registró")?;
        let uid = entry.file_uid.clone();
        app.prefs.libraries.set_active(Some(&uid));
        let asked = Instant::now();
        app.open_search(ctx, None, Target::Catalog);
        // Las vueltas van intercaladas: si el equipo se ocupa un momento, no le toca a un solo caso.
        let cases = (0..times()).flat_map(|_| Case::all_of(data)).collect();
        Ok(Turn { data, path, asked, cases, read: false })
    }

    fn one(&mut self, app: &mut NeoApp, turn: &Turn, case: Case) -> Result<(), String> {
        let mut d = app.dialogs.search.take().ok_or("se cerró la ventana")?;
        let library = |f: &From| matches!(f, From::Library(p, _) if same(p, &turn.path));
        if !d.places.iter().all(|p| p.on == library(&p.from) && (!p.on || p.book.is_some())) {
            return Err("la ventana no busca solo en la biblioteca".into());
        }
        let by = COLUMNS[case.column].0;
        d.query.base.text = TEXTS[case.text].0.into();
        d.query.base.inactive = true;
        d.sort = vec![(by, true)];
        let asked = Instant::now();
        d.run(app);
        let took = ms(asked);
        let ids: Vec<ResourceId> = d.found.iter().map(|h| h.id).collect();
        let result = if d.found.len() != TEXTS[case.text].1 {
            Err(format!("salieron {} y deben ser {}", d.found.len(), TEXTS[case.text].1))
        } else if let Some(first) = self.first.get(&case) {
            (*first == ids).then_some(()).ok_or_else(|| "no dio lo mismo que la primera vez".to_string())
        } else {
            let book = d.places.iter().find_map(|p| p.book.as_ref()).ok_or("sin biblioteca")?;
            in_order(book, &d.found, by)
        };
        self.first.entry(case).or_insert(ids);
        self.times.entry(case).or_default().push(took);
        app.dialogs.search = Some(d);
        result
    }

    fn finish(&mut self) {
        self.closing = true;
        let mut out = String::from("MEDICIÓN DEL BUSCADOR (docs/PLAN_M1.2.9.md, sección 4)\n\n");
        for (what, value) in crate::measure::machine() {
            let _ = writeln!(out, "{what}: {value}");
        }
        let _ =
            writeln!(out, "Una biblioteca de {TOTAL} recursos. Cada caso, {} veces, con el orden incluido.", times());
        let _ = writeln!(out, "Cada tiempo está en medicion.csv.\n\nLEER LA BIBLIOTECA LA PRIMERA VEZ (sin límite)");
        self.reads.iter().for_each(|r| out.push_str(&format!("  {r}\n")));
        let (worst, over) = judge(&self.times, times());
        for (data, name) in DATA.iter().enumerate() {
            let _ = writeln!(out, "\nDATOS {}: normal / el peor, en ms", name.to_uppercase());
            for (column, (by, _)) in COLUMNS.iter().enumerate() {
                let cell = |text| {
                    let case = Case { data, text, column };
                    let mut of = self.times.get(&case).cloned().unwrap_or_default();
                    of.sort_by(f64::total_cmp);
                    let max = worst.iter().find(|(c, _)| *c == case).map_or(f64::NAN, |(_, w)| *w);
                    let mark = if max < LIMIT_MS { ' ' } else { '*' };
                    format!(
                        "{:>6}: {:>6.1} / {max:>6.1}{mark}",
                        TEXTS[text].1,
                        of.get(of.len() / 2).unwrap_or(&f64::NAN)
                    )
                };
                let cells: Vec<String> = (0..TEXTS.len()).map(cell).collect();
                let _ = writeln!(out, "  {:<17}{}", column_name(*by), cells.join("   "));
            }
        }
        let _ = writeln!(out, "\nLÍMITE: el peor de cada caso, menor de {LIMIT_MS:.0} ms. Con * los que no cumplen.");
        over.iter().for_each(|o| out.push_str(&format!("  {o}\n")));
        if over.is_empty() {
            out.push_str("  Todos cumplen.\n");
        }
        // Solo en la CI: en otro equipo los tiempos se anotan y nada más.
        if std::env::var("NEODAPUS_LIMITES").is_ok_and(|v| v == "si") {
            self.problems.extend(over);
        } else {
            out.push_str("  En este equipo solo se anotan.\n");
        }
        self.problems.iter().for_each(|p| out.push_str(&format!("\n[FALLA] {p}\n")));
        let ok = self.problems.is_empty();
        out.push_str(if ok {
            "\nLa medición terminó y cada resultado es el esperado.\n"
        } else {
            "\nLa medición tiene fallas: revíselas.\n"
        });
        crate::screenshot::OUTCOME.store(if ok { 1 } else { 2 }, Ordering::SeqCst);
        print!("{out}");
        let mut csv = String::from("datos;texto;resultados;orden;vez;tiempo_ms\n");
        for (case, of) in &self.times {
            let (text, count) = TEXTS[case.text];
            for (i, t) in of.iter().enumerate() {
                let by = column_name(COLUMNS[case.column].0);
                let _ = writeln!(csv, "{};{text};{count};{by};{};{t:.3}", DATA[case.data], i + 1);
            }
        }
        for (name, text) in [("medicion.txt", &out), ("medicion.csv", &csv)] {
            if let Err(e) = std::fs::write(self.dir.join(name), text) {
                eprintln!("no se pudo escribir {name}: {e}");
            }
        }
    }
}

fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

fn same(a: &Path, b: &Path) -> bool {
    neodapus_app::libraries::same_file(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada texto encuentra exactamente los que dice, y los datos son siempre los mismos.
    #[test]
    fn each_text_finds_what_it_says() {
        for mixed in [false, true] {
            let read = |d: &LibraryDocument| {
                let one = |r: &Resource| (r.code.clone(), r.description.clone(), r.price, r.family, r.status);
                d.catalog.resources.all().iter().map(one).collect::<Vec<_>>()
            };
            let made = library(mixed).unwrap();
            let all = read(&made);
            assert!(all == read(&library(mixed).unwrap()));
            for (text, count) in TEXTS {
                let has = |d: &str| text.split(' ').all(|w| d.to_lowercase().contains(w));
                assert_eq!(all.iter().filter(|x| has(&x.1)).count(), count, "{text}");
            }
        }
    }

    /// Decide el peor, sin quitar ninguno, y lo que falta por medir no cumple.
    #[test]
    fn the_worst_time_decides() {
        let mut all: BTreeMap<Case, Vec<f64>> =
            (0..DATA.len()).flat_map(Case::all_of).map(|c| (c, vec![20.0; 30])).collect();
        assert!(judge(&all, 30).1.is_empty());
        let case = Case { data: 1, text: 2, column: 3 };
        all.get_mut(&case).unwrap()[17] = 200.0;
        assert_eq!(judge(&all, 30).1.len(), 1, "200 exactos no son menos de 200");
        all.get_mut(&case).unwrap()[17] = 199.9;
        assert!(judge(&all, 30).1.is_empty());
        all.get_mut(&case).unwrap().pop();
        assert_eq!(judge(&all, 30).1.len(), 1);
    }
}
