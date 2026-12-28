//! Medición de «Duplicados posibles» (`--medir-duplicados <carpeta>`), como la pide la
//! precisión 5 de `docs/PLAN_M1.2.7.md`: el programa de verdad, con su ventana y los cinco
//! criterios, sobre 50 000 recursos inventados que son siempre los mismos.
//!
//! Mide el tiempo total, la pausa más larga de la ventana mientras se mueve la lista y se
//! escribe, y lo que tarda Esc en detener la búsqueda. Falla si algo no termina, si cancelar
//! deja resultados o si cambian los datos. En la CI (`NEODAPUS_LIMITES=si`) también falla si
//! un tiempo rebasa su límite o si de algún caso no se pudo medir ninguna cancelación; en
//! otro equipo los tiempos solo se anotan.

use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers};
use neodapus_app::duplicates::Reason;
use neodapus_app::{ProjectStore, Session, ViewId};
use neodapus_domain::{ProjectInfo, Resource, ResourceCatalog, ResourceId, ResourceKind, ResourceOrigin};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::script::Injected;
use crate::state::ListPlace;
use crate::views::duplicates::Outcome;

const M: ResourceKind = ResourceKind::Material;
const TIMES: usize = 5;
/// Límites en milisegundos: buscar completo, la pausa de la ventana y detener con Esc. Los
/// decidió Antonio el 27/12/2026 (D‑164) y solo él los cambia.
const LIMITS: [(&str, f64); 3] =
    [("búsqueda completa", 10_000.0), ("pausa más larga mientras busca", 300.0), ("detener con Esc", 500.0)];
const PERCENTS: [u8; 3] = [70, 80, 100];
/// Cuánto se usa la lista sin buscar nada, para tener con qué comparar.
const IDLE: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Start,
    Middle,
    End,
}

impl Stage {
    fn label(self) -> &'static str {
        match self {
            Self::Start => "al principio",
            Self::Middle => "a la mitad",
            Self::End => "casi al final",
        }
    }
    /// Desde qué avance se cancela.
    fn at(self) -> f32 {
        match self {
            Self::Start => 0.0,
            Self::Middle => 0.5,
            Self::End => 0.9,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    /// Preparar y abrir la obra: `false` = común, `true` = difícil.
    Open(bool),
    /// Mover la lista y escribir sin buscar nada.
    Idle,
    /// Abrir «Homologar recursos», filtrar su lista y ver lo que cambiaría. No tiene límite.
    Homologate,
    /// Lo mismo con miles seleccionados, hasta 20 000. No tiene límite.
    Many,
    Full(u8),
    Cancel(u8, Stage),
}

struct Line {
    hard: bool,
    task: Task,
    /// Lo medido, en milisegundos, y la parte que se pide: el total o la espera de Esc.
    took: f64,
    /// La pausa más larga.
    pause: f64,
    note: String,
}

pub struct Measure {
    dir: PathBuf,
    tasks: VecDeque<Task>,
    hard: bool,
    now: Option<Now>,
    last: Instant,
    frames: u64,
    lines: Vec<Line>,
    problems: Vec<String>,
    /// La obra como se abrió: su catálogo, su archivo y su versión en memoria.
    before: Option<Before>,
    closing: bool,
}

struct Before {
    path: PathBuf,
    catalog: neodapus_domain::Catalog,
    bytes: Vec<u8>,
    revision: u64,
}

/// La tarea en curso.
struct Now {
    task: Task,
    /// Cuadros desde que empezó.
    frame: u64,
    begun: Instant,
    pause: Duration,
    esc: Option<Instant>,
    /// Hasta dónde iba cuando se presionó Esc.
    reached: f32,
    shown: bool,
}

/// Siempre los mismos números.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n
    }

    fn uid(&mut self) -> String {
        let mut hex = || format!("{:08x}", self.roll(usize::MAX >> 33) as u32);
        let t = format!("{}{}{}{}", hex(), hex(), hex(), hex());
        format!("{}-{}-4{}-8{}-{}", &t[..8], &t[8..12], &t[13..16], &t[17..20], &t[20..32])
    }
}

/// Dos recursos sembrados, y por cuál criterio.
type Seed = (Reason, ResourceId, ResourceId);

const TOTAL: usize = 50_000;
/// Repetidos que se siembran de cada criterio.
const SEEDS: usize = 40;

/// 50 000 recursos inventados con repetidos sembrados de los cinco criterios. En el
/// catálogo difícil casi todas las descripciones comparten palabras.
fn catalog(hard: bool) -> (ResourceCatalog, Vec<Seed>) {
    let mut d = Dice(if hard { 11 } else { 5 });
    let base = TOTAL - SEEDS * Reason::ALL.len();
    let mut all: Vec<Resource> = Vec::with_capacity(TOTAL);
    let library = d.uid();
    for i in 0..base {
        let (kind, text, unit) = if hard { (M, cable(i), "m") } else { common(i, &mut d) };
        let mut r = Resource::new(d.uid(), kind, format!("{}-{i:05}", kind.short()), text, unit);
        r.id = ResourceId(i as u64 + 1);
        r.user_code = format!("U-{i:05}");
        r.origin = Some(ResourceOrigin {
            library_file_uid: library.clone(),
            origin_uid: d.uid(),
            library_name: "Biblioteca inventada".into(),
            copied_at: chrono::DateTime::UNIX_EPOCH,
            copied_national: None,
            copied_foreign: None,
            copied_price_date: None,
        });
        all.push(r);
    }
    let (mut seeds, mut repeated) = (Vec::new(), BTreeSet::new());
    for (k, reason) in Reason::ALL.into_iter().enumerate() {
        for i in 0..SEEDS {
            let from = all[(i * Reason::ALL.len() + k) * (base / 200)].clone();
            let id = ResourceId(all.len() as u64 + 1);
            let text = format!("Repetido sembrado número {} de {}", id.0, k);
            let mut r = Resource::new(d.uid(), from.kind, format!("SEM-{}", id.0), text, from.unit.clone());
            r.id = id;
            match reason {
                Reason::Code => {
                    r.code = from.code.clone();
                    repeated.insert(id);
                }
                Reason::Origin => r.origin = from.origin.clone(),
                Reason::Description => r.description = from.description.to_uppercase(),
                Reason::UserCode => r.user_code = from.user_code.to_lowercase(),
                // Las mismas palabras en otro orden: parecidas aun al 100 %.
                Reason::Similar => {
                    let (a, b) = from.description.split_once(' ').unwrap_or((&from.description, ""));
                    r.description = format!("{b}, {a}");
                }
            }
            seeds.push((reason, from.id, id));
            all.push(r);
        }
    }
    (ResourceCatalog::from_stored(all, repeated).expect("catálogo inventado"), seeds)
}

/// Un cable distinto por número: todos comparten casi todas sus palabras.
pub(crate) fn cable(i: usize) -> String {
    const NAMES: [&str; 10] = ["THW", "THW-LS", "THHW", "THHW-LS", "THHN", "THWN", "THWN-2", "XHHW", "XHHW-2", "RHW"];
    const GAUGES: [&str; 14] = ["14", "12", "10", "8", "6", "4", "2", "1/0", "2/0", "3/0", "4/0", "250", "350", "500"];
    const COLORS: [&str; 8] = ["negro", "rojo", "azul", "blanco", "verde", "gris", "amarillo", "naranja"];
    const BRANDS: [&str; 10] =
        ["Alfa", "Beta", "Gama", "Delta", "Sigma", "Omega", "Norte", "Sur", "Oriente", "Poniente"];
    const LENGTHS: [&str; 5] = ["100", "150", "300", "500", "1000"];
    let mut n = i;
    let mut next = |size: usize| {
        let at = n % size;
        n /= size;
        at
    };
    let (g, c, b, l, k) = (next(14), next(8), next(10), next(5), next(10));
    format!(
        "Cable de cobre suave con aislamiento {} 75 grados 600 V calibre {} AWG color {} marca {} en rollo de {} m",
        NAMES[k], GAUGES[g], COLORS[c], BRANDS[b], LENGTHS[l]
    )
}

/// Un recurso como los de un catálogo de verdad: el producto, su medida, su marca y su modelo.
fn common(i: usize, d: &mut Dice) -> (ResourceKind, String, &'static str) {
    const THINGS: [&str; 40] = [
        "Tubo",
        "Codo",
        "Tee",
        "Cople",
        "Válvula",
        "Llave",
        "Interruptor",
        "Contacto",
        "Apagador",
        "Luminaria",
        "Tablero",
        "Cemento",
        "Varilla",
        "Alambre",
        "Block",
        "Tabique",
        "Azulejo",
        "Loseta",
        "Pintura",
        "Sellador",
        "Tornillo",
        "Taquete",
        "Ángulo",
        "Placa",
        "Perfil",
        "Lámina",
        "Malla",
        "Registro",
        "Tapa",
        "Bomba",
        "Tinaco",
        "Calentador",
        "Puerta",
        "Ventana",
        "Chapa",
        "Bisagra",
        "Vidrio",
        "Cable",
        "Charola",
        "Condulet",
    ];
    const MADE: [&str; 14] = [
        "galvanizado",
        "de cobre",
        "de PVC",
        "de acero",
        "de aluminio",
        "de bronce",
        "inoxidable",
        "cromado",
        "de hierro",
        "de polietileno",
        "esmaltado",
        "de concreto",
        "de fibra de vidrio",
        "de latón",
    ];
    const USES: [&str; 12] = [
        "para agua fría",
        "para agua caliente",
        "para gas",
        "para drenaje",
        "tipo industrial",
        "tipo residencial",
        "de uso pesado",
        "de uso ligero",
        "de línea económica",
        "con accesorios",
        "sin accesorios",
        "para intemperie",
    ];
    const SIZES: [&str; 12] =
        ["13 mm", "19 mm", "25 mm", "32 mm", "38 mm", "51 mm", "64 mm", "75 mm", "100 mm", "150 mm", "200 mm", "3 m"];
    const BRANDS: [&str; 16] = [
        "Alfa", "Beta", "Gama", "Delta", "Sigma", "Omega", "Norte", "Sur", "Oriente", "Poniente", "Cima", "Valle",
        "Prisma", "Atlas", "Faro", "Roca",
    ];
    // Seis de cada diez son materiales.
    let kind = if d.roll(10) < 6 { M } else { ResourceKind::ALL[d.roll(ResourceKind::ALL.len())] };
    let mut pick = |all: &[&'static str]| all[d.roll(all.len())];
    let (thing, made, uses, size, brand) = (pick(&THINGS), pick(&MADE), pick(&USES), pick(&SIZES), pick(&BRANDS));
    let unit = pick(&["pza", "m", "kg", "jgo"]);
    let model = d.roll(9000) + 1000;
    // Uno de cada tres dice el modelo con su número propio.
    let own = if i.is_multiple_of(3) { format!(" serie {i}") } else { String::new() };
    (kind, format!("{thing} {made} {uses} de {size} marca {brand} modelo {model}{own}"), unit)
}

/// Lo peor de cada cosa que tiene límite, en el orden de [`LIMITS`]. `NaN` si no se midió
/// ni una vez.
fn worst(lines: &[Line]) -> [f64; 3] {
    let max = |pick: &dyn Fn(&Line) -> Option<f64>| {
        lines.iter().filter_map(pick).filter(|x| !x.is_nan()).fold(f64::NAN, f64::max)
    };
    [
        max(&|l| matches!(l.task, Task::Full(_)).then_some(l.took)),
        max(&|l| matches!(l.task, Task::Full(_) | Task::Cancel(..)).then_some(l.pause)),
        max(&|l| matches!(l.task, Task::Cancel(..)).then_some(l.took)),
    ]
}

/// Los casos de los que no se midió ninguna cancelación: catálogo, parecido y momento. Una
/// que no se midió no cumple el límite.
fn unmeasured(lines: &[Line]) -> Vec<String> {
    let mut out = Vec::new();
    for hard in [false, true] {
        for p in PERCENTS {
            for s in [Stage::Start, Stage::Middle, Stage::End] {
                let task = Task::Cancel(p, s);
                if !lines.iter().any(|l| l.hard == hard && l.task == task && !l.took.is_nan()) {
                    let name = if hard { "difícil" } else { "común" };
                    out.push(format!("cancelar {} al {p} %, catálogo {name}", s.label()));
                }
            }
        }
    }
    out
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

impl Measure {
    pub fn new(dir: PathBuf) -> Self {
        let mut tasks = VecDeque::new();
        for hard in [false, true] {
            tasks.push_back(Task::Open(hard));
            tasks.extend([Task::Idle; TIMES]);
            tasks.extend([Task::Homologate; TIMES]);
            tasks.push_back(Task::Many);
            for p in PERCENTS {
                tasks.extend([Task::Full(p); TIMES]);
                for s in [Stage::Start, Stage::Middle, Stage::End] {
                    tasks.extend([Task::Cancel(p, s); TIMES]);
                }
            }
        }
        Self {
            dir,
            tasks,
            hard: false,
            now: None,
            last: Instant::now(),
            frames: 0,
            lines: Vec::new(),
            problems: Vec::new(),
            before: None,
            closing: false,
        }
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
            match self.tasks.pop_front() {
                Some(task) => {
                    self.now = Some(Now {
                        task,
                        frame: 0,
                        begun: at,
                        pause: Duration::ZERO,
                        esc: None,
                        reached: 0.0,
                        shown: false,
                    });
                }
                None => self.finish(),
            }
            return;
        };
        now.frame += 1;
        // El primer cuadro trae todavía lo de la tarea anterior.
        if now.frame > 1 {
            now.pause = now.pause.max(gap);
        }
        let done = match now.task {
            Task::Open(hard) => {
                // Una obra grande se abre en otro hilo: los cuadros cuentan desde que terminó.
                if app.task.is_some() {
                    now.frame = 2;
                }
                self.open(app, ctx, hard, now.frame)
            }
            Task::Idle => self.idle(app, ctx, &mut now),
            Task::Homologate => self.homologate(app, ctx, &mut now),
            Task::Many => self.many(app, ctx, &mut now),
            Task::Full(p) => self.full(app, ctx, &mut now, p),
            Task::Cancel(p, s) => self.cancel(app, ctx, &mut now, p, s),
        };
        if !done && now.begun.elapsed() > Duration::from_secs(300) {
            self.problems.push(format!("{:?} no terminó en 5 minutos", now.task));
            self.tasks.clear();
            return;
        }
        if !done {
            self.now = Some(now);
        }
    }

    fn open(&mut self, app: &mut NeoApp, ctx: &egui::Context, hard: bool, frame: u64) -> bool {
        self.hard = hard;
        let path = self.dir.join(format!("medicion.{}", neodapus_app::PROJECT_FILE_EXTENSION));
        match frame {
            1 => {
                app.dispatch(ctx, Action::CloseProject);
                let mut s = Session::new_project(ProjectInfo { name: "Medición".into(), ..Default::default() });
                let mut doc = s.doc().clone();
                doc.catalog.resources = catalog(hard).0;
                s = Session::from_document(doc, None);
                let _ = std::fs::remove_file(&path);
                if let Err(e) = app.store.save(&path, s.doc()) {
                    self.problems.push(format!("no se guardó la obra: {e}"));
                }
                app.dispatch(ctx, Action::OpenPath(path));
            }
            40 => {
                let bytes = std::fs::read(&path).unwrap_or_default();
                match app.session.as_ref() {
                    Some(s) if s.doc().catalog.resources.all().len() == TOTAL && !bytes.is_empty() => {
                        let catalog = s.doc().catalog.clone();
                        self.before = Some(Before { path, catalog, bytes, revision: s.revision() });
                    }
                    _ => {
                        self.problems.push("no se abrió la obra de la medición".into());
                        self.tasks.clear();
                    }
                }
                app.dispatch(ctx, Action::OpenView(ViewId::Duplicates));
                app.views.duplicates.stop();
                app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
            }
            _ => {}
        }
        frame >= 80 && app.views.duplicates.running.is_none()
    }

    /// Mueve la lista de Materiales y escribe en su buscador, un movimiento por cuadro.
    fn use_the_list(app: &mut NeoApp, frame: u64) {
        let event = |app: &mut NeoApp, e| app.injected.push_back(Injected::Event(e));
        if frame == 2 {
            app.injected.push_back(Injected::Click {
                key: "lista.buscar".into(),
                tries: 30,
                seen: None,
                times: 1,
                modifiers: Modifiers::NONE,
            });
        }
        if frame < 12 || !app.injected.is_empty() {
            return;
        }
        // Escribir y borrar en el buscador; entre una tecla y otra, la rueda del ratón.
        match frame % 24 {
            0 => event(app, Event::Text("a".into())),
            12 => {
                for pressed in [true, false] {
                    let key = Event::Key {
                        key: Key::Backspace,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    };
                    event(app, key);
                }
            }
            n => {
                if let Some(at) = app.views.list_area {
                    event(app, Event::PointerMoved(at.center()));
                }
                let down = if n < 18 { -120.0 } else { 90.0 };
                event(
                    app,
                    Event::MouseWheel {
                        source: egui::MouseWheelSource::Wheel,
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, down),
                        phase: egui::TouchPhase::Move,
                        modifiers: Modifiers::NONE,
                    },
                );
            }
        }
    }

    /// Deja la lista como estaba para la siguiente medida.
    fn leave_the_list(app: &mut NeoApp) {
        app.injected.clear();
        app.views.list(ListPlace::Catalog(M)).query.search.text.clear();
    }

    fn idle(&mut self, app: &mut NeoApp, ctx: &egui::Context, now: &mut Now) -> bool {
        if now.frame == 1 {
            app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
        }
        Self::use_the_list(app, now.frame);
        if now.begun.elapsed() < IDLE {
            return false;
        }
        Self::leave_the_list(app);
        self.lines.push(Line { hard: self.hard, task: now.task, took: 0.0, pause: ms(now.pause), note: String::new() });
        true
    }

    /// La ventana se abre y se cierra sin cambiar nada.
    fn homologate(&mut self, app: &mut NeoApp, ctx: &egui::Context, now: &mut Now) -> bool {
        let click = |app: &mut NeoApp, key: &str| {
            let modifiers = Modifiers::NONE;
            app.injected.push_back(Injected::Click { key: key.into(), tries: 30, seen: None, times: 1, modifiers });
        };
        match now.frame {
            1 => app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M))),
            10 => {
                now.pause = Duration::ZERO;
                app.open_merge(&[ResourceId(1)]);
            }
            15 => {
                click(app, "homologar.filtro.Descripción");
                for letter in ["a", "e"] {
                    app.injected.push_back(Injected::Event(Event::Text(letter.into())));
                    app.injected.extend([const { Injected::Frame }; 3]);
                }
            }
            40 => {
                if let Some(d) = app.dialogs.merge.as_mut() {
                    (2..=20).for_each(|id| d.draft.toggle(ResourceId(id)));
                }
                click(app, "homologar.siguiente");
            }
            60 => {
                let step = app.dialogs.merge.take().map(|d| (d.step, d.draft.items().len()));
                if step != Some((crate::dialogs::merge::Step::Keep, 20)) {
                    self.problems.push(format!("«Homologar recursos» no llegó a su segundo paso: {step:?}"));
                }
                app.injected.clear();
                self.unchanged(app);
                let pause = ms(now.pause);
                self.lines.push(Line { hard: self.hard, task: now.task, took: 0.0, pause, note: String::new() });
                return true;
            }
            _ => {}
        }
        false
    }

    fn many(&mut self, app: &mut NeoApp, ctx: &egui::Context, now: &mut Now) -> bool {
        match now.frame {
            1 => app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M))),
            10 => {
                now.pause = Duration::ZERO;
                let s = app.session.as_ref().expect("obra de la medición");
                let same = |r: &&Resource| r.kind == M && r.unit == "m";
                let all = s.doc().catalog.resources.all().iter().filter(same).map(|r| r.id).take(20_000);
                let ids: Vec<ResourceId> = all.collect();
                now.begun = Instant::now();
                app.open_merge(&ids);
                // Ninguno tiene precio, así que no se propone cuál se conserva: se elige uno.
                if let (Some(d), Some(s)) = (app.dialogs.merge.as_mut(), app.session.as_ref()) {
                    d.keep(s, ids[0]);
                }
                now.reached = ids.len() as f32;
            }
            20 => {
                let took = ms(now.pause);
                let rows = app.dialogs.merge.take().and_then(|d| Some(d.review?.rows.len()));
                if rows.is_none_or(|n| n + 1 != now.reached as usize) {
                    self.problems.push(format!("con miles seleccionados se revisaron {rows:?}"));
                }
                self.unchanged(app);
                let note = format!("{} seleccionados", now.reached);
                self.lines.push(Line { hard: self.hard, task: now.task, took, pause: ms(now.pause), note });
                return true;
            }
            _ => {}
        }
        false
    }

    fn full(&mut self, app: &mut NeoApp, ctx: &egui::Context, now: &mut Now, percent: u8) -> bool {
        if now.frame == 1 {
            app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
            return false;
        }
        if now.frame == 20 {
            app.views.duplicates.percent = percent.to_string();
            app.find_duplicates(ctx);
            now.begun = Instant::now();
            now.pause = Duration::ZERO;
        }
        Self::use_the_list(app, now.frame);
        if now.frame < 20 {
            return false;
        }
        if now.shown {
            // El cuadro en que se dibujaron los resultados ya se contó.
            let st = &app.views.duplicates;
            let took = if let Outcome::Done(t) = st.outcome { ms(t) } else { 0.0 };
            let groups = st.found.as_ref().map_or(0, |f| f.groups.len());
            let mut note = format!("{groups} grupos");
            match self.seeds_found(app) {
                Ok(n) => _ = write!(note, "; {n} sembrados encontrados"),
                Err(e) => self.problems.push(e),
            }
            self.unchanged(app);
            self.lines.push(Line { hard: self.hard, task: now.task, took, pause: ms(now.pause), note });
            return true;
        }
        match app.views.duplicates.outcome {
            Outcome::Done(_) => {
                Self::leave_the_list(app);
                app.dispatch(ctx, Action::OpenView(ViewId::Duplicates));
                now.shown = true;
            }
            Outcome::Stopped(_) => {
                self.problems.push(format!("la búsqueda al {percent} % se detuvo sola"));
                return true;
            }
            Outcome::None => {}
        }
        false
    }

    fn cancel(&mut self, app: &mut NeoApp, ctx: &egui::Context, now: &mut Now, percent: u8, stage: Stage) -> bool {
        match now.frame {
            1 => app.dispatch(ctx, Action::OpenView(ViewId::Duplicates)),
            2..=9 => {}
            10 => {
                app.views.duplicates.percent = percent.to_string();
                app.find_duplicates(ctx);
                now.begun = Instant::now();
                now.pause = Duration::ZERO;
            }
            _ => {
                let st = &app.views.duplicates;
                if now.esc.is_none()
                    && let Some(f) = st.fraction()
                    && f >= stage.at()
                {
                    let press = |pressed| Event::Key {
                        key: Key::Escape,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    };
                    (now.esc, now.reached) = (Some(Instant::now()), f);
                    app.injected.push_back(Injected::Event(press(true)));
                    app.injected.push_back(Injected::Event(press(false)));
                    return false;
                }
                let note = match (&st.outcome, now.esc) {
                    (Outcome::Stopped(at), Some(esc)) => {
                        let took = ms(at.saturating_duration_since(esc));
                        if st.found.is_some() || st.running.is_some() {
                            self.problems.push("después de cancelar quedaron resultados".into());
                        }
                        let note = format!("iba en {:.0} %", now.reached * 100.0);
                        Some((took, note))
                    }
                    // Terminó antes de que Esc llegara: esa vez no mide nada.
                    (Outcome::Done(_), _) => Some((f64::NAN, "terminó antes de cancelar".into())),
                    _ => None,
                };
                let Some((took, note)) = note else { return false };
                app.injected.clear();
                self.unchanged(app);
                self.lines.push(Line { hard: self.hard, task: now.task, took, pause: ms(now.pause), note });
                return true;
            }
        }
        false
    }

    /// Cuántos de los sembrados salieron juntos y con su motivo.
    fn seeds_found(&self, app: &NeoApp) -> Result<usize, String> {
        let found = app.views.duplicates.found.as_ref().ok_or("no hay resultados")?;
        let mut pairs: BTreeSet<(Reason, ResourceId)> = BTreeSet::new();
        for g in &found.groups {
            for m in &g.members {
                pairs.extend(g.reasons.iter().map(|r| (*r, *m)));
            }
        }
        let (_, seeds) = catalog(self.hard);
        let missing: Vec<&Seed> = seeds
            .iter()
            .filter(|(r, a, b)| !(pairs.contains(&(*r, *a)) || *r == Reason::Similar) || !pairs.contains(&(*r, *b)))
            .collect();
        if missing.is_empty() {
            Ok(seeds.len())
        } else {
            Err(format!("faltan sembrados: {:?}", &missing[..missing.len().min(5)]))
        }
    }

    /// Buscar o cancelar no cambia el catálogo, ni el archivo, ni agrega pasos a Ctrl+Z.
    fn unchanged(&mut self, app: &NeoApp) {
        let (Some(b), Some(s)) = (&self.before, app.session.as_ref()) else { return };
        let same = s.revision() == b.revision && s.doc().catalog == b.catalog && !s.is_dirty();
        if !same || std::fs::read(&b.path).ok().as_ref() != Some(&b.bytes) {
            self.problems.push("cambió el catálogo o el archivo".into());
        }
    }

    fn finish(&mut self) {
        self.closing = true;
        let mut out = String::from("MEDICIÓN DE DUPLICADOS POSIBLES (docs/PLAN_M1.2.7.md, precisión 5)\n\n");
        for (what, value) in machine() {
            let _ = writeln!(out, "{what}: {value}");
        }
        let _ = writeln!(out, "Recursos: {TOTAL} inventados, {} de ellos repetidos sembrados", SEEDS * 5);
        out.push_str("Tiempos en milisegundos.\n");
        let mut csv = String::from("catalogo;medida;parecido;vez;tiempo_ms;pausa_ms;nota\n");
        for hard in [false, true] {
            let name = if hard { "difícil" } else { "común" };
            let mut seen: Vec<Task> = Vec::new();
            for l in self.lines.iter().filter(|l| l.hard == hard) {
                if !seen.contains(&l.task) {
                    seen.push(l.task);
                }
            }
            let _ = writeln!(out, "\nCATÁLOGO {}", name.to_uppercase());
            for task in seen {
                let of: Vec<&Line> = self.lines.iter().filter(|l| l.hard == hard && l.task == task).collect();
                let (title, percent) = match task {
                    Task::Open(_) => continue,
                    Task::Idle => ("usar la lista sin buscar".to_string(), 0),
                    Task::Homologate => ("abrir «Homologar recursos» y filtrar".to_string(), 0),
                    Task::Many => ("abrir «Homologar recursos» con miles seleccionados".to_string(), 0),
                    Task::Full(p) => ("búsqueda completa".to_string(), p),
                    Task::Cancel(p, s) => (format!("cancelar {}", s.label()), p),
                };
                let head = if percent > 0 { format!("{title}, {percent} %") } else { title.clone() };
                let show = |pick: fn(&Line) -> f64| {
                    let all: Vec<f64> = of.iter().map(|l| pick(l)).collect();
                    let worst = all.iter().copied().filter(|x| !x.is_nan()).fold(f64::NAN, f64::max);
                    let one = |x: &f64| if x.is_nan() { "—".to_string() } else { format!("{x:.0}") };
                    format!("{}  peor: {}", all.iter().map(one).collect::<Vec<_>>().join("  "), one(&worst))
                };
                let _ = writeln!(out, "\n  {head}");
                if !matches!(task, Task::Idle | Task::Homologate | Task::Many) {
                    let _ = writeln!(out, "    tiempo:            {}", show(|l| l.took));
                }
                let _ = writeln!(out, "    pausa más larga:   {}", show(|l| l.pause));
                let notes: Vec<&str> = of.iter().map(|l| l.note.as_str()).filter(|n| !n.is_empty()).collect();
                if !notes.is_empty() {
                    let _ = writeln!(out, "    {}", notes.join(" | "));
                }
                for (i, l) in of.iter().enumerate() {
                    let _ = writeln!(csv, "{name};{title};{percent};{};{:.2};{:.2};{}", i + 1, l.took, l.pause, l.note);
                }
            }
        }
        let required = std::env::var("NEODAPUS_LIMITES").is_ok_and(|v| v == "si");
        out.push_str("\nLÍMITES\n");
        for ((what, limit), worst) in LIMITS.into_iter().zip(worst(&self.lines)) {
            let ok = worst <= limit;
            if worst.is_nan() {
                let _ = writeln!(out, "  {what}: SIN MEDIR, límite {limit:.0}");
            } else {
                let state = if ok { "cumple" } else { "LO REBASA" };
                let _ = writeln!(out, "  {what}: lo peor {worst:.0}, límite {limit:.0}: {state}");
            }
            if !ok && required {
                let how = if worst.is_nan() { "no se midió".into() } else { format!("{worst:.0} ms") };
                self.problems.push(format!("{what}: {how}; el límite es de {limit:.0} ms"));
            }
        }
        let missing = unmeasured(&self.lines);
        if !missing.is_empty() {
            let _ = writeln!(out, "  Sin ninguna cancelación medida: {}", missing.join("; "));
            if required {
                self.problems.push(format!("sin ninguna cancelación medida: {}", missing.join("; ")));
            }
        }
        if !required {
            out.push_str("  En este equipo solo se anotan.\n");
        }
        for p in &self.problems {
            let _ = writeln!(out, "\n[FALLA] {p}");
        }
        let ok = self.problems.is_empty();
        out.push_str(if ok {
            "\nLa medición terminó. Cancelar no dejó resultados, y el catálogo, el archivo y Ctrl+Z quedaron igual.\n"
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
        if let Some(b) = &self.before {
            let _ = std::fs::remove_file(&b.path);
        }
    }
}

/// En qué equipo se midió. Lo que el programa no puede leer lo agrega la receta de la CI.
pub fn machine() -> Vec<(&'static str, String)> {
    let var = |n: &str| std::env::var(n).ok().filter(|v| !v.is_empty());
    let line = |file: &str, start: &str| {
        let text = std::fs::read_to_string(file).ok()?;
        let l = text.lines().find(|l| l.starts_with(start))?;
        Some(l.split_once(':')?.1.trim().to_string())
    };
    let unknown = || "no se pudo leer".to_string();
    let cpu =
        var("NEODAPUS_PROCESADOR").or_else(|| line("/proc/cpuinfo", "model name")).or(var("PROCESSOR_IDENTIFIER"));
    let memory = var("NEODAPUS_MEMORIA").or_else(|| line("/proc/meminfo", "MemTotal"));
    let system = var("NEODAPUS_SISTEMA").unwrap_or_else(|| std::env::consts::OS.to_string());
    vec![
        ("Programa", format!("{} {}", neodapus_app::APP_DISPLAY_NAME, env!("CARGO_PKG_VERSION"))),
        ("Commit", var("GITHUB_SHA").unwrap_or_else(|| "sin anotar".into())),
        ("Optimizado", if cfg!(debug_assertions) { "no" } else { "sí" }.into()),
        ("Procesador", cpu.unwrap_or_else(unknown)),
        ("Núcleos", std::thread::available_parallelism().map_or_else(|_| unknown(), |n| n.to_string())),
        ("Memoria", memory.unwrap_or_else(unknown)),
        ("Sistema", system),
        ("Equipo de GitHub", var("NEODAPUS_EQUIPO").unwrap_or_else(|| "no".into())),
        ("Dibujo", var("NEODAPUS_DIBUJO").unwrap_or_else(|| "el del equipo".into())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_invented_catalogs_are_always_the_same() {
        for hard in [false, true] {
            let (a, b) = (catalog(hard), catalog(hard));
            assert_eq!(a.0, b.0);
            assert_eq!((a.0.all().len(), a.1.len()), (TOTAL, 200));
        }
        let line = |task, took, pause| Line { hard: false, task, took, pause, note: String::new() };
        let lines = [
            line(Task::Idle, 0.0, 9000.0),
            line(Task::Full(80), 700.0, 90.0),
            line(Task::Full(70), 900.0, 80.0),
            line(Task::Cancel(70, Stage::End), 60.0, 120.0),
            line(Task::Cancel(70, Stage::End), f64::NAN, 30.0),
        ];
        assert_eq!(worst(&lines), [900.0, 120.0, 60.0]);
        // Con Esc apagado ninguna cancelación se mide: no puede contar como cumplida.
        let off = |task| line(task, f64::NAN, 30.0);
        let cases =
            PERCENTS.iter().flat_map(|p| [Stage::Start, Stage::Middle, Stage::End].map(|s| Task::Cancel(*p, s)));
        let mut all: Vec<Line> = cases.clone().map(off).collect();
        assert!(worst(&all)[2].is_nan());
        assert_eq!(unmeasured(&all).len(), 18);
        all.extend(cases.clone().map(|t| line(t, 50.0, 30.0)));
        all.extend(cases.map(|t| Line { hard: true, ..line(t, 50.0, 30.0) }));
        assert_eq!(unmeasured(&all), Vec::<String>::new());
        all.retain(|l| !(l.hard && l.task == Task::Cancel(80, Stage::End)));
        assert_eq!(unmeasured(&all), ["cancelar casi al final al 80 %, catálogo difícil"]);
        let texts: BTreeSet<String> = (0..TOTAL).map(cable).collect();
        assert_eq!(texts.len(), TOTAL);
    }
}
