//! Medición de los campos personalizados (`--medir-campos <carpeta>`), como la pide la sección
//! 7 de `docs/PLAN_M1.2.8.md`: el programa de verdad, con su ventana, sobre una obra de 50 000
//! materiales y diez campos, dos de ellos calculados, todos a la vista.
//!
//! Mide desde que se pide cada cosa hasta que la ventana la enseña, y la pausa más larga al
//! deslizar. Falla si algo no termina o si lo que queda no es lo que debe. Los límites los
//! decide Antonio al ver estos tiempos.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use chrono::NaiveDate;
use neodapus_app::filters::{FilterOp, ListFilter};
use neodapus_app::resource_list::GroupBy;
use neodapus_app::{Command, ProjectDocument, ProjectStore, ViewId};
use neodapus_domain::fields::FieldEntry;
use neodapus_domain::{
    CapturedPrice, Catalog, FieldFormat, Money, PriceChange, ProjectInfo, Resource, ResourceColumn as Col,
    ResourceColumnSpec, ResourceField, ResourceFieldKind as F, ResourceId, ResourceKind, ResourceValue as V,
};
use rust_decimal::Decimal;

use crate::actions::Action;
use crate::app::NeoApp;
use crate::state::ListPlace;

const M: ResourceKind = ResourceKind::Material;
const LIST: ListPlace = ListPlace::Catalog(M);
const TOTAL: u64 = 50_000;
const TIMES: usize = 5;
/// Cuadros que se desliza la lista en cada vuelta.
const SLIDES: u64 = 60;

/// Los campos, por su número: 1 a 8 se capturan y 9 y 10 se calculan.
const NAMES: [&str; 10] =
    ["Norma", "Línea", "Merma", "Flete", "Largo", "Rendimiento", "Vence", "Aprobado", "Con merma", "Por metro"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Open,
    SortText,
    SortNumber,
    SortCalculated,
    FilterText,
    FilterDate,
    FilterCalculated,
    Group,
    Slide,
    Change,
    Undo,
    Save,
    ChangeAll,
    SaveAll,
    PriceAll,
    SavePrices,
}

impl Op {
    const ALL: [Self; 16] = [
        Self::Open,
        Self::SortText,
        Self::SortNumber,
        Self::SortCalculated,
        Self::FilterText,
        Self::FilterDate,
        Self::FilterCalculated,
        Self::Group,
        Self::Slide,
        Self::Change,
        Self::Undo,
        Self::Save,
        Self::ChangeAll,
        Self::SaveAll,
        Self::PriceAll,
        Self::SavePrices,
    ];
    /// Las que cambian los 50 000 van al final, una tras otra: cada vuelta le agrega 50 000
    /// precios al historial y haría más lento lo demás.
    const LAST: usize = 12;

    fn label(self) -> &'static str {
        match self {
            Self::Open => "abrir la obra",
            Self::SortText => "ordenar por un texto",
            Self::SortNumber => "ordenar por un número",
            Self::SortCalculated => "ordenar por un calculado",
            Self::FilterText => "filtrar por un texto",
            Self::FilterDate => "filtrar por una fecha",
            Self::FilterCalculated => "filtrar por un calculado",
            Self::Group => "agrupar por un campo",
            Self::Slide => "deslizar la lista: el cuadro más lento",
            Self::Change => "cambiar un valor que usa un calculado",
            Self::Undo => "deshacer ese cambio",
            Self::Save => "guardar un cambio",
            Self::ChangeAll => "cambiar un campo en los 50 000",
            Self::SaveAll => "guardar con ese campo cambiado en los 50 000",
            Self::PriceAll => "cambiar el precio de los 50 000",
            Self::SavePrices => "guardar con el precio cambiado en los 50 000",
        }
    }
}

struct Line {
    op: Op,
    took: f64,
    pause: f64,
}

/// Los límites que decidió Antonio, en milisegundos (D‑188 y D‑191). Solo él los cambia. El de
/// guardar con los 50 000 cambiados de una vez es aparte. Cambiarlos no tiene límite suyo.
fn limit(op: Op) -> Option<f64> {
    match op {
        Op::Open => Some(3_000.0),
        Op::Save => Some(2_000.0),
        Op::SaveAll | Op::SavePrices => Some(6_000.0),
        Op::ChangeAll | Op::PriceAll => None,
        _ => Some(500.0),
    }
}

/// El renglón de cada límite, y los que no se cumplen. Lo que no se midió tampoco cumple.
fn judge(lines: &[Line]) -> (String, Vec<String>) {
    let (mut out, mut over) = (String::from("\nLÍMITES\n"), Vec::new());
    for op in Op::ALL {
        let worst = lines.iter().filter(|l| l.op == op).map(|l| l.took.max(l.pause)).fold(f64::NAN, f64::max);
        let Some(limit) = limit(op) else {
            let _ = writeln!(out, "  {}: lo peor {worst:.0} ms, sin límite: solo se anota", op.label());
            continue;
        };
        let state = match worst {
            w if w.is_nan() => "SIN MEDIR",
            w if w <= limit => "cumple",
            _ => "LO REBASA",
        };
        let _ = writeln!(out, "  {}: lo peor {worst:.0} ms, límite {limit:.0}: {state}", op.label());
        if state != "cumple" {
            over.push(format!("{}: {worst:.0} ms; el límite es de {limit:.0}", op.label()));
        }
    }
    (out, over)
}

struct Now {
    op: Op,
    frame: u64,
    begun: Instant,
    pause: Duration,
    /// Cuántas veces se había calculado la lista al empezar.
    builds: usize,
}

pub struct Measure {
    dir: PathBuf,
    steps: VecDeque<Op>,
    now: Option<Now>,
    last: Instant,
    frames: u64,
    lines: Vec<Line>,
    problems: Vec<String>,
    closing: bool,
}

fn times() -> usize {
    std::env::var("NEODAPUS_VUELTAS").ok().and_then(|v| v.parse().ok()).unwrap_or(TIMES)
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// El precio del recurso i, en centavos.
fn cents(i: u64) -> i64 {
    (i * 7_919 % 900_000 + 100) as i64
}

fn merma(i: u64) -> i64 {
    (i % 40) as i64
}

fn document() -> Result<ProjectDocument, String> {
    let mut c = Catalog::default();
    let own = |name: &str, kind| ResourceField::new(Some(M), name, kind);
    let calculated = |name: &str, text: &str| ResourceField { expression: text.into(), ..own(name, F::Formula) };
    for f in [
        own(NAMES[0], F::Text),
        own(NAMES[1], F::Text),
        ResourceField { format: FieldFormat::Percent, ..own(NAMES[2], F::Number) },
        ResourceField { format: FieldFormat::Currency, currency: "MXN".into(), ..own(NAMES[3], F::Number) },
        own(NAMES[4], F::Number),
        ResourceField::new(None, NAMES[5], F::Number),
        own(NAMES[6], F::Date),
        ResourceField::new(None, NAMES[7], F::Flag),
        calculated(NAMES[8], "costo_base * (1 + [Merma] / 100) + [Flete]"),
        calculated(NAMES[9], "redondear(costo_final / [Largo], 2)"),
    ] {
        c.add_field(f).map_err(|e| e.to_string())?;
    }
    let first = NaiveDate::from_ymd_opt(2026, 1, 1).expect("fecha");
    for i in 1..=TOTAL {
        let mut r = Resource::new(
            neodapus_app::ids::new_uid(),
            M,
            format!("MAT-{i:05}"),
            format!("Material de prueba número {i}, para medir la lista"),
            "pza",
        );
        let price = Money(Decimal::new(cents(i), 2));
        r.price = Some(CapturedPrice { national: Some(price), foreign: None, date: first });
        let number = |n: i64, d: u32| V::Number(Decimal::new(n, d));
        r.values = [
            V::Text(format!("NMX-J-{:03}", i * 31 % 997)),
            V::Text(["Norte", "Órbita", "Sigma", "ñandú"][i as usize % 4].into()),
            number(merma(i), 0),
            number((i * 13 % 5_000) as i64, 2),
            number((i % 90 + 10) as i64, 1),
            number((i * 17 % 1_000) as i64, 2),
            V::Date(first + chrono::Days::new(i * 7 % 700)),
            V::Flag(i.is_multiple_of(3)),
        ]
        .into_iter()
        .enumerate()
        .map(|(n, v)| (n as u64 + 1, v))
        .collect();
        c.resources.add(r).map_err(|e| e.to_string())?;
    }
    let mut doc = ProjectDocument {
        catalog: c,
        ..ProjectDocument::new(ProjectInfo { name: "Medición".into(), ..Default::default() })
    };
    let mut columns = doc.columns_of(LIST.list());
    for c in columns.iter_mut() {
        c.visible |= matches!(c.column, Col::Field(_));
    }
    // Los campos, junto a la clave: así se dibujan en cada cuadro.
    let (own, mut rest): (Vec<ResourceColumnSpec>, Vec<_>) =
        columns.into_iter().partition(|c| matches!(c.column, Col::Field(_)));
    let at = rest.iter().position(|c| c.column == Col::Code).map_or(0, |i| i + 1);
    rest.splice(at..at, own);
    let _ = doc.resource_columns.set(LIST.list(), rest);
    Ok(doc)
}

/// Lo que debe dar «Con merma» en el recurso i, con sus dos decimales, sin usar el código que
/// se mide.
fn with_merma(i: u64, merma: i64) -> Decimal {
    let base = Decimal::new(cents(i), 2);
    let flete = Decimal::new((i * 13 % 5_000) as i64, 2);
    (base + base * Decimal::from(merma) / Decimal::ONE_HUNDRED + flete)
        .round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
}

impl Measure {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        let mut problems = Vec::new();
        let made = document()
            .and_then(|d| neodapus_store::SqliteStore.save(&dir.join("obra.neodapus"), &d).map_err(|e| e.to_string()));
        let (each, last) = Op::ALL.split_at(Op::LAST);
        let turns = |ops: &[Op]| (0..times()).flat_map(|_| ops.to_vec()).collect::<Vec<_>>();
        let mut steps: VecDeque<Op> = turns(each).into_iter().chain(turns(last)).collect();
        if let Err(e) = made {
            problems.push(format!("no se preparó la obra: {e}"));
            steps.clear();
        }
        Self { dir, steps, now: None, last: Instant::now(), frames: 0, lines: Vec::new(), problems, closing: false }
    }

    /// Se llama al empezar cada cuadro.
    pub fn tick(&mut self, app: &mut NeoApp, ctx: &egui::Context) {
        ctx.request_repaint();
        let at = Instant::now();
        let gap = at.duration_since(self.last);
        self.last = at;
        self.frames += 1;
        if self.closing {
            app.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.frames < 20 {
            return;
        }
        let Some(mut now) = self.now.take() else {
            let Some(op) = self.steps.pop_front() else { return self.finish() };
            self.now = Some(Now { op, frame: 0, begun: at, pause: Duration::ZERO, builds: 0 });
            return;
        };
        now.frame += 1;
        match now.frame {
            // Unos cuadros tranquilos para que no cuente lo anterior.
            1..=4 => {}
            5 => {
                if now.op == Op::Open {
                    app.session = None;
                    app.dispatch(ctx, Action::CloseProject);
                    app.views.lists.remove(&LIST);
                }
                if now.op != Op::Slide {
                    let q = &mut app.views.list(LIST).query;
                    q.clear_filters();
                    q.group.clear();
                    q.sort = vec![(Col::Code, true)];
                }
            }
            6..=8 => {}
            9 => {
                now.begun = Instant::now();
                self.last = now.begun;
                now.builds = app.views.list(LIST).builds;
                self.start(app, ctx, now.op);
            }
            _ => {
                now.pause = now.pause.max(gap);
                if now.op == Op::Slide && now.frame < 9 + SLIDES {
                    // Doce renglones por cuadro, y a medio camino salta al final.
                    let n = now.frame - 9;
                    let to = if n < SLIDES / 2 { 1 + n * 12 } else { TOTAL - (SLIDES - n) * 12 };
                    app.views.list(LIST).scroll_to = Some(ResourceId(to));
                } else if now.begun.elapsed() > Duration::from_secs(120) {
                    self.problems.push(format!("{}: no terminó en 2 minutos", now.op.label()));
                    self.steps.clear();
                    return;
                } else if app.task.is_none() && app.session.is_some() {
                    // Abrir termina cuando se ve la lista, no la hoja del presupuesto.
                    if now.op == Op::Open && app.views.list(LIST).builds == 0 {
                        app.open_view(ViewId::Catalog(M));
                    } else if self.is_shown(app, &now) {
                        return self.done(app, now);
                    }
                }
            }
        }
        self.now = Some(now);
    }

    /// El cuadro que acaba de dibujarse ya enseña el resultado: la lista se calculó otra vez.
    /// Si no, se estaría midiendo un cuadro que no hizo el trabajo.
    fn is_shown(&self, app: &mut NeoApp, now: &Now) -> bool {
        let same = matches!(now.op, Op::Slide | Op::Save | Op::SaveAll | Op::SavePrices);
        let list = app.views.list(LIST);
        list.layout.is_some() && (same || list.builds > now.builds)
    }

    fn start(&mut self, app: &mut NeoApp, ctx: &egui::Context, op: Op) {
        let filter = |f: u64, op, value: &str| ListFilter {
            column: Col::Field(f),
            op,
            value: value.into(),
            second: String::new(),
        };
        let q = &mut app.views.list(LIST).query;
        match op {
            Op::Open => app.dispatch(ctx, Action::OpenPath(self.dir.join("obra.neodapus"))),
            Op::SortText => q.sort = vec![(Col::Field(1), true)],
            Op::SortNumber => q.sort = vec![(Col::Field(4), false)],
            Op::SortCalculated => q.sort = vec![(Col::Field(9), false)],
            Op::FilterText => q.filters = vec![filter(2, FilterOp::Contains, "orb")],
            Op::FilterDate => q.filters = vec![filter(7, FilterOp::Less, "01/01/2027")],
            Op::FilterCalculated => q.filters = vec![filter(9, FilterOp::Greater, "5000")],
            Op::Group => q.group = vec![GroupBy::Field(2)],
            Op::Slide => {}
            Op::Change => {
                let entry =
                    FieldEntry { resource: ResourceId(25_000), field: 3, value: Some(V::Number(Decimal::from(50))) };
                app.execute(Command::SetCatalogValues { items: vec![entry], at: chrono::Utc::now() });
            }
            Op::Undo => app.dispatch(ctx, Action::Undo),
            Op::Save | Op::SaveAll | Op::SavePrices => app.save_to(None),
            Op::ChangeAll => {
                let turn = self.turn(op);
                let one = |i| FieldEntry { resource: ResourceId(i), field: 5, value: Some(V::Number(length(i, turn))) };
                app.execute(Command::SetCatalogValues {
                    items: (1..=TOTAL).map(one).collect(),
                    at: chrono::Utc::now(),
                });
            }
            Op::PriceAll => {
                let Some(s) = app.session.as_ref() else { return };
                // El mismo importe con otra fecha es otro precio, y pasa por el historial.
                let (at, date) = (chrono::Utc::now(), dated(self.turn(op)));
                let one = |r: &Resource| {
                    let price = r.price.map(|p| CapturedPrice { date, ..p });
                    let resource = Box::new(Resource { price, ..r.clone() });
                    Command::SetResource { resource, at, origin: PriceChange::Captured }
                };
                let commands = s.doc().catalog.resources.all().iter().map(one).collect();
                app.execute(Command::Batch { label: "cambiar precios".into(), commands });
            }
        }
    }

    /// Cuántas veces se ha hecho ya esa operación.
    fn turn(&self, op: Op) -> u64 {
        self.lines.iter().filter(|l| l.op == op).count() as u64
    }

    fn done(&mut self, app: &mut NeoApp, now: Now) {
        let took = if now.op == Op::Slide { now.pause } else { now.begun.elapsed() };
        if let Err(e) = check(app, now.op, self.turn(now.op)) {
            self.problems.push(format!("{}: {e}", now.op.label()));
        }
        eprintln!("{}: {:.0} ms", now.op.label(), ms(took));
        self.lines.push(Line { op: now.op, took: ms(took), pause: ms(now.pause) });
    }

    fn finish(&mut self) {
        self.closing = true;
        let mut out = String::from("MEDICIÓN DE CAMPOS PERSONALIZADOS (docs/PLAN_M1.2.8.md, sección 7)\n\n");
        for (what, value) in crate::measure::machine() {
            let _ = writeln!(out, "{what}: {value}");
        }
        let _ =
            writeln!(out, "Obra: {TOTAL} materiales con diez campos, dos calculados. Cada caso, {} veces.", times());
        out.push_str("Tiempos en milisegundos, hasta que la ventana lo enseña.\n\n");
        let mut csv = String::from("operacion;vez;tiempo_ms;pausa_ms\n");
        for op in Op::ALL {
            let of: Vec<&Line> = self.lines.iter().filter(|l| l.op == op).collect();
            let all = of.iter().map(|l| format!("{:.0}", l.took)).collect::<Vec<_>>().join("  ");
            let worst = |pick: fn(&Line) -> f64| of.iter().map(|l| pick(l)).fold(0.0, f64::max);
            let _ = writeln!(
                out,
                "  {}\n    tiempo: {all}  peor: {:.0}; pausa peor: {:.0}",
                op.label(),
                worst(|l| l.took),
                worst(|l| l.pause)
            );
            for (i, l) in of.iter().enumerate() {
                let _ = writeln!(csv, "{};{};{:.2};{:.2}", op.label(), i + 1, l.took, l.pause);
            }
            if of.is_empty() {
                self.problems.push(format!("{}: no se midió", op.label()));
            }
        }
        let (text, over) = judge(&self.lines);
        out.push_str(&text);
        // Solo en la CI: en otro equipo los tiempos se anotan y nada más.
        if std::env::var("NEODAPUS_LIMITES").is_ok_and(|v| v == "si") {
            self.problems.extend(over);
        } else {
            out.push_str("  En este equipo solo se anotan.\n");
        }
        for p in &self.problems {
            let _ = writeln!(out, "\n[FALLA] {p}");
        }
        let ok = self.problems.is_empty();
        out.push_str(if ok {
            "\nLa medición terminó y cada resultado es el esperado.\n"
        } else {
            "\nLa medición no es válida: revise las fallas.\n"
        });
        crate::screenshot::OUTCOME.store(if ok { 1 } else { 2 }, Ordering::SeqCst);
        print!("{out}");
        for (name, text) in [("medicion.txt", &out), ("medicion.csv", &csv)] {
            if let Err(e) = std::fs::write(self.dir.join(name), text) {
                eprintln!("no se pudo escribir {name}: {e}");
            }
        }
        let _ = std::fs::remove_file(self.dir.join("obra.neodapus"));
    }
}

/// El «Largo» del recurso i después de cambiarlos todos por vez `turn` + 1.
fn length(i: u64, turn: u64) -> Decimal {
    Decimal::new((i % 90 + 11 + turn) as i64, 1)
}

/// La fecha de los precios después de cambiarlos todos por vez `turn` + 1.
fn dated(turn: u64) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 2, 1).expect("fecha") + chrono::Days::new(turn)
}

/// Comprueba lo que quedó a la vista con cuentas hechas aparte. No cuenta en el tiempo.
fn check(app: &mut NeoApp, op: Op, turn: u64) -> Result<(), String> {
    let s = app.session.as_ref().ok_or("no hay obra abierta")?;
    let doc = s.doc();
    let view = app.views.list(LIST).view(s, LIST.list());
    let ids: Vec<u64> = view.ids.iter().map(|id| id.0).collect();
    let all = || 1..=TOTAL;
    let sorted = |key: &dyn Fn(u64) -> Decimal| ids.windows(2).all(|w| key(w[0]) >= key(w[1]));
    let whole = ids.len() as u64 == TOTAL;
    let ok = match op {
        Op::Open => {
            let values: usize = doc.catalog.resources.all().iter().map(|r| r.values.len()).sum();
            whole && values as u64 == TOTAL * 8 && doc.catalog.fields.len() == 10
        }
        Op::SortText => whole && ids.windows(2).all(|w| w[0] * 31 % 997 <= w[1] * 31 % 997),
        Op::SortNumber => whole && sorted(&|i| Decimal::from(i * 13 % 5_000)),
        Op::SortCalculated => whole && sorted(&|i| with_merma(i, merma(i))),
        Op::FilterText => ids.len() == all().filter(|i| i % 4 == 1).count(),
        Op::FilterDate => ids.len() == all().filter(|i| i * 7 % 700 < 365).count(),
        Op::FilterCalculated => ids.len() == all().filter(|i| with_merma(*i, merma(*i)) > Decimal::from(5_000)).count(),
        Op::Group => whole && view.rows.len() as u64 == TOTAL + 4,
        Op::Slide => whole,
        Op::Save | Op::SaveAll | Op::SavePrices => whole && !s.is_dirty(),
        Op::ChangeAll => {
            let all = doc.catalog.resources.all();
            whole && all.iter().all(|r| r.values.get(&5) == Some(&V::Number(length(r.id.0, turn))))
        }
        Op::PriceAll => {
            let all = doc.catalog.resources.all();
            whole && all.iter().all(|r| r.price.is_some_and(|p| p.date == dated(turn)))
        }
        Op::Change | Op::Undo => {
            let r = doc.catalog.resources.get(ResourceId(25_000)).ok_or("no está el recurso")?;
            let expected = with_merma(25_000, if op == Op::Change { 50 } else { merma(25_000) });
            let got = s.costs().field(&doc.catalog, r, 9);
            matches!(got, Some(neodapus_calc::FieldOutcome::Value(n)) if n == expected)
        }
    };
    let last = app.log.items().last().map(|e| e.text.clone()).unwrap_or_default();
    if ok { Ok(()) } else { Err(format!("quedaron {} a la vista; {last}", ids.len())) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La obra de la medición se puede armar, y lo que espera de los calculados es lo que dan.
    #[test]
    fn the_measured_project_is_valid() {
        let doc = document().unwrap();
        assert_eq!((doc.catalog.fields.len(), doc.catalog.resources.len() as u64), (10, TOTAL));
        assert!(neodapus_calc::field_problems(&doc.catalog).is_empty());
        let costs = neodapus_calc::CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
        for i in [1, 777, 25_000, TOTAL] {
            let r = doc.catalog.resources.get(ResourceId(i)).unwrap();
            let got = costs.field(&doc.catalog, r, 9);
            assert_eq!(got, Some(neodapus_calc::FieldOutcome::Value(with_merma(i, merma(i)))), "{i}");
        }
    }

    /// Lo peor de cada operación contra su límite, también si solo la pausa lo rebasa.
    #[test]
    fn the_limits_of_antonio_are_required() {
        let at = |op, took, pause| Line { op, took, pause };
        let mut lines: Vec<Line> = Op::ALL.into_iter().map(|op| at(op, limit(op).unwrap_or(9_000.0), 1.0)).collect();
        assert_eq!(judge(&lines).1, Vec::<String>::new(), "justo en el límite cumple");
        lines.extend([at(Op::Open, 3_000.6, 1.0), at(Op::Save, 1.0, 2_001.0), at(Op::Slide, 501.0, 1.0)]);
        lines.push(at(Op::SavePrices, 6_000.6, 1.0));
        let over = judge(&lines).1;
        assert_eq!(over.len(), 4, "{over:?}");
        lines.retain(|l| l.op != Op::Group);
        assert_eq!(judge(&lines).1.len(), 5, "lo que no se midió no cumple");
    }
}
