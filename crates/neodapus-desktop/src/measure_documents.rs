//! Medición de los documentos adjuntos (`--medir-documentos <carpeta>`), como la pide la
//! sección 7 de `docs/PLAN_M1.2.8.md`: el programa de verdad, con su ventana, sobre obras de
//! 500 recursos sin documentos, con 50 y con 300 MB, en pocos archivos grandes y en muchos
//! chicos. Los documentos son inventados y no se pueden comprimir, como un PDF escaneado.
//!
//! Mide cada operación completa, la pausa más larga de la ventana mientras corre, la memoria
//! más alta y lo que tarda en detenerse al cancelar. Falla si algo no termina, si un documento
//! no llega igual o si cancelar cambia un archivo. En la CI (`NEODAPUS_LIMITES=si`) también
//! falla si algo rebasa su límite; en otro equipo los tiempos solo se anotan.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use neodapus_app::attachments::{Hasher, check_all, sha256_hex};
use neodapus_app::library::{backup_many_zip_watched, restore_zip_with};
use neodapus_app::task::Control;
use neodapus_app::{Command, LibraryDocument, LibraryStore, ProjectDocument, ProjectStore};
use neodapus_domain::attachments::PIECE;
use neodapus_domain::{
    Attachment, AttachmentBlob, AttachmentOwner, CapturedPrice, Catalog, FileKind, HASH_ALGORITHM, LibraryInfo, Money,
    PriceChange, ProjectInfo, Resource, ResourceId, ResourceKind, RoundingStrategy, StoredContent,
};

use crate::actions::Action;
use crate::app::NeoApp;

const MB: usize = 1024 * 1024;
const TIMES: usize = 5;
const RESOURCES: u64 = 500;

/// Desde cuántos milisegundos un documento tarda más de lo normal.
const SLOW: f64 = 500.0;

/// Límites en milisegundos, y el de la memoria en MB, para lo peor de todas las cargas. Los
/// decidió Antonio el 28/12/2026 (D-179) y solo él los cambia.
const LIMITS: [(&str, f64); 8] = [
    ("abrir la obra", 2_000.0),
    ("agregar, abrir o guardar un documento de 25 MB", 10_000.0),
    ("guardar un cambio de texto", 500.0),
    ("«Guardar como», copiar a una biblioteca o restaurar", 15_000.0),
    ("respaldar en .zip", 30_000.0),
    ("pausa más larga de la ventana", 500.0),
    ("detener una tarea", 1_000.0),
    ("memoria más alta", 500.0),
];

/// Lo que llevan los documentos de una obra. El último, de 25 MB, se agrega en la medición.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Load {
    label: &'static str,
    /// Cuántos trae la obra antes de empezar y de cuánto.
    count: usize,
    each: usize,
}

const LOADS: [Load; 5] = [
    Load { label: "sin documentos", count: 0, each: 0 },
    Load { label: "50 MB en 2 grandes", count: 1, each: 25 * MB },
    Load { label: "50 MB en 51 archivos", count: 50, each: MB / 2 },
    Load { label: "300 MB en 12 grandes", count: 11, each: 25 * MB },
    Load { label: "300 MB en 551 archivos", count: 550, each: MB / 2 },
];

impl Load {
    fn has_documents(&self) -> bool {
        self.count > 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Open,
    Add,
    SaveAdded,
    SaveSmall,
    Look,
    SaveAs,
    ToLibrary,
    Backup,
    Restore,
}

impl Op {
    fn label(self) -> &'static str {
        match self {
            Self::Open => "abrir la obra",
            Self::Add => "agregar un documento de 25 MB",
            Self::SaveAdded => "guardar con el documento nuevo",
            Self::SaveSmall => "guardar un cambio de texto",
            Self::Look => "abrir un documento de 25 MB",
            Self::SaveAs => "«Guardar como»",
            Self::ToLibrary => "copiar los documentos a una biblioteca",
            Self::Backup => "respaldar en .zip",
            Self::Restore => "restaurar el .zip",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// Escribe la obra de esa carga. No se mide.
    Prepare,
    /// Deja una copia nueva de la obra para esta vuelta. No se mide.
    Reset,
    Run(Op),
    /// La misma operación, cancelada a la mitad. Se mide lo que tarda en detenerse.
    Cancel(Op),
}

struct Line {
    load: &'static str,
    op: Op,
    canceled: bool,
    took: f64,
    pause: f64,
    /// MB al empezar y lo más alto que llegó.
    memory: (f64, f64),
    note: String,
}

/// Lo peor de cada cosa que tiene límite, en el orden de [`LIMITS`]. `NaN` si no se midió.
fn worst(lines: &[Line]) -> [f64; 8] {
    let max = |pick: &dyn Fn(&Line) -> Option<f64>| {
        lines.iter().filter_map(pick).filter(|x| !x.is_nan()).fold(f64::NAN, f64::max)
    };
    let whole = |ops: &[Op]| max(&|l| (!l.canceled && ops.contains(&l.op)).then_some(l.took));
    [
        whole(&[Op::Open]),
        whole(&[Op::Add, Op::Look, Op::SaveAdded]),
        whole(&[Op::SaveSmall]),
        whole(&[Op::SaveAs, Op::ToLibrary, Op::Restore]),
        whole(&[Op::Backup]),
        max(&|l| Some(l.pause)),
        max(&|l| l.canceled.then_some(l.took)),
        // 0 = no se pudo leer la memoria.
        max(&|l| Some(l.memory.1).filter(|m| *m > 0.0)),
    ]
}

/// El renglón de cada límite, y los que no se cumplen. Lo que no se midió tampoco cumple.
fn judge(lines: &[Line]) -> (String, Vec<String>) {
    let (mut out, mut over) = (String::from("\nLÍMITES\n"), Vec::new());
    for (i, ((what, limit), worst)) in LIMITS.into_iter().zip(worst(lines)).enumerate() {
        let unit = if i == 7 { "MB" } else { "ms" };
        let state = match worst {
            w if w.is_nan() => "SIN MEDIR",
            w if w <= limit => "cumple",
            _ => "LO REBASA",
        };
        let _ = writeln!(out, "  {what}: lo peor {worst:.0} {unit}, límite {limit:.0}: {state}");
        if state != "cumple" {
            over.push(format!("{what}: {worst:.0} {unit}; el límite es de {limit:.0}"));
        }
    }
    (out, over)
}

struct Now {
    step: Step,
    frame: u64,
    begun: Instant,
    pause: Duration,
    memory: u64,
    canceled: Option<Instant>,
    reached: f32,
    /// Los archivos que cancelar no debe cambiar.
    before: Vec<(PathBuf, Option<String>)>,
}

pub struct Measure {
    dir: PathBuf,
    steps: VecDeque<(Load, Step)>,
    now: Option<(Load, Now)>,
    last: Instant,
    frames: u64,
    lines: Vec<Line>,
    problems: Vec<String>,
    memory: Arc<Peak>,
    closing: bool,
}

/// La memoria más alta desde la última vez que se preguntó, vista cada dos milésimas.
struct Peak {
    top: AtomicU64,
    stop: AtomicBool,
}

impl Peak {
    fn watch() -> Arc<Self> {
        let peak = Arc::new(Self { top: AtomicU64::new(0), stop: AtomicBool::new(false) });
        let own = peak.clone();
        std::thread::spawn(move || {
            while !own.stop.load(Ordering::Relaxed) {
                own.top.fetch_max(resident(), Ordering::Relaxed);
                std::thread::sleep(Duration::from_millis(2));
            }
        });
        peak
    }

    fn restart(&self) -> u64 {
        let now = resident();
        self.top.store(now, Ordering::Relaxed);
        now
    }
}

/// Memoria del proceso en este momento, en bytes. 0 = no se pudo leer.
#[cfg(target_os = "linux")]
fn resident() -> u64 {
    let pages = std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|t| t.split_whitespace().nth(1).and_then(|n| n.parse::<u64>().ok()));
    pages.unwrap_or_default() * 4096
}

#[cfg(not(target_os = "linux"))]
fn resident() -> u64 {
    memory_stats::memory_stats().map_or(0, |m| m.physical_mem as u64)
}

/// Una corrida corta, para ver que la medición funciona (`NEODAPUS_VUELTAS=1`), no sirve para
/// decidir límites: el informe dice cuántas vueltas fueron.
fn times() -> usize {
    std::env::var("NEODAPUS_VUELTAS").ok().and_then(|v| v.parse().ok()).unwrap_or(TIMES)
}

fn in_mb(bytes: u64) -> f64 {
    bytes as f64 / MB as f64
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// Un PDF inventado que no se puede comprimir, distinto para cada número. Se escribe por
/// partes, para que prepararlo no cuente en la memoria.
#[derive(Debug)]
struct Invented {
    seed: u64,
    len: usize,
}

impl StoredContent for Invented {
    fn copy_to(&self, out: &mut dyn std::io::Write) -> std::io::Result<u64> {
        let mut x = self.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut piece = b"%PDF-1.7\n".to_vec();
        let mut left = self.len;
        while left > 0 {
            while piece.len() < PIECE {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                piece.extend_from_slice(&x.to_le_bytes());
            }
            piece.truncate(left);
            out.write_all(&piece)?;
            left -= piece.len();
            piece.clear();
        }
        Ok(self.len as u64)
    }
}

fn document(seed: u64, owner: ResourceId, len: usize) -> std::io::Result<Attachment> {
    let content = Invented { seed, len };
    let mut hash = Hasher::default();
    content.copy_to(&mut hash)?;
    Ok(Attachment {
        id: 0,
        owner: AttachmentOwner::Resource(owner),
        file_name: format!("documento {seed}.pdf"),
        media_type: "application/pdf".into(),
        hash_algorithm: HASH_ALGORITHM.into(),
        hash: hash.finish(),
        added: neodapus_domain::whole_second(chrono::Utc::now()),
        description: String::new(),
        data: AttachmentBlob::stored(len as u64, len as u64, Arc::new(content)),
    })
}

fn catalog() -> Catalog {
    let mut c = Catalog::default();
    let at = chrono::Utc::now();
    for i in 1..=RESOURCES {
        let price = CapturedPrice { national: Some(Money(i.into())), foreign: None, date: at.date_naive() };
        let r = Resource {
            price: Some(price),
            ..Resource::new(
                neodapus_app::ids::new_uid(),
                ResourceKind::Material,
                format!("MAT-{i:04}"),
                format!("Material inventado {i}"),
                "pza",
            )
        };
        if let Err(e) = c.add_resource(r, at, neodapus_calc::costing(RoundingStrategy::default())) {
            eprintln!("recurso {i}: {e}");
        }
    }
    c
}

fn state(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|b| sha256_hex(&b))
}

impl Measure {
    pub fn new(dir: PathBuf) -> Self {
        let mut steps = VecDeque::new();
        for load in LOADS {
            steps.push_back((load, Step::Prepare));
            for _ in 0..times() {
                steps.push_back((load, Step::Reset));
                steps.push_back((load, Step::Run(Op::Open)));
                if load.has_documents() {
                    let ops = [Op::Add, Op::SaveAdded];
                    steps.extend(ops.into_iter().flat_map(|op| [Step::Cancel(op), Step::Run(op)]).map(|s| (load, s)));
                    steps.push_back((load, Step::Run(Op::Look)));
                }
                steps.push_back((load, Step::Run(Op::SaveSmall)));
                for op in [Op::SaveAs, Op::ToLibrary, Op::Backup, Op::Restore] {
                    if load.has_documents() {
                        steps.push_back((load, Step::Cancel(op)));
                    }
                    steps.push_back((load, Step::Run(op)));
                }
            }
        }
        let _ = std::fs::create_dir_all(&dir);
        Self {
            dir,
            steps,
            now: None,
            last: Instant::now(),
            frames: 0,
            lines: Vec::new(),
            problems: Vec::new(),
            memory: Peak::watch(),
            closing: false,
        }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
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
        let Some((load, mut now)) = self.now.take() else {
            let Some((load, step)) = self.steps.pop_front() else { return self.finish() };
            let now = Now {
                step,
                frame: 0,
                begun: at,
                pause: Duration::ZERO,
                memory: 0,
                canceled: None,
                reached: 0.0,
                before: Vec::new(),
            };
            self.now = Some((load, now));
            return;
        };
        now.frame += 1;
        let (op, cancel) = match now.step {
            Step::Prepare => return self.prepare(app, ctx, &load),
            Step::Reset => return self.reset(app, ctx, &load),
            Step::Run(op) => (op, false),
            Step::Cancel(op) => (op, true),
        };
        match now.frame {
            // Unos cuadros tranquilos para que no cuente lo de la tarea anterior.
            1..=4 => {}
            5 => {
                if cancel {
                    let watched = ["obra.neodapus", "otra.neodapus", "biblioteca.neodapuslib", "respaldo.zip"];
                    now.before = watched.map(|n| (self.file(n), state(&self.file(n)))).to_vec();
                } else {
                    self.clear_target(op);
                }
                now.memory = self.memory.restart();
                now.begun = Instant::now();
                self.last = now.begun;
                self.start(app, op);
            }
            _ => {
                now.pause = now.pause.max(gap);
                match &app.task {
                    Some(t) if cancel && now.canceled.is_none() => {
                        let p = t.control.progress().unwrap_or_default();
                        if p >= 0.4 {
                            (now.canceled, now.reached) = (Some(Instant::now()), p);
                            app.cancel_task();
                        }
                    }
                    Some(_) if now.begun.elapsed() > Duration::from_secs(300) => {
                        self.problems.push(format!("{}, {}: no terminó en 5 minutos", load.label, op.label()));
                        self.steps.clear();
                        return;
                    }
                    Some(_) => {}
                    None => return self.done(app, load, now, op),
                }
            }
        }
        self.now = Some((load, now));
    }

    fn prepare(&mut self, app: &mut NeoApp, ctx: &egui::Context, load: &Load) {
        app.dispatch(ctx, Action::CloseProject);
        let mut c = catalog();
        for i in 0..load.count {
            let owner = ResourceId(1 + i as u64 % RESOURCES);
            let made = document(i as u64 + 1, owner, load.each).map_err(|e| e.to_string());
            if let Err(e) = made.and_then(|d| c.attachments.add(d).map_err(|e| e.to_string())) {
                self.problems.push(format!("no se preparó la obra: {e}"));
            }
        }
        let info = ProjectInfo { name: "Medición".into(), ..Default::default() };
        let doc = ProjectDocument { catalog: c, ..ProjectDocument::new(info) };
        let made = std::fs::File::create(self.file("nuevo.pdf"))
            .and_then(|mut f| Invented { seed: 9_999, len: 25 * MB }.copy_to(&mut f))
            .and_then(|_| std::fs::copy(self.file("nuevo.pdf"), self.file("testigo.pdf")))
            .map_err(|e| e.to_string())
            .and_then(|_| app.store.save(&self.file("base.neodapus"), &doc).map_err(|e| e.to_string()));
        if let Err(e) = made {
            self.problems.push(format!("no se preparó la obra: {e}"));
            self.steps.clear();
        }
    }

    /// Cada vuelta empieza con la misma obra y sin nada de la anterior.
    fn reset(&mut self, app: &mut NeoApp, ctx: &egui::Context, load: &Load) {
        app.session = None;
        app.dispatch(ctx, Action::CloseProject);
        for name in ["otra.neodapus", "respaldo.zip", "biblioteca.neodapuslib"] {
            let _ = std::fs::remove_file(self.file(name));
        }
        let _ = std::fs::remove_dir_all(self.file("restaurada"));
        let info = LibraryInfo { name: "Medición".into(), description: String::new() };
        let library = LibraryDocument { info, catalog: catalog() };
        let made = std::fs::copy(self.file("base.neodapus"), self.file("obra.neodapus"))
            .map_err(|e| e.to_string())
            .and_then(|_| std::fs::create_dir(self.file("restaurada")).map_err(|e| e.to_string()))
            .and_then(|()| {
                app.libraries.create(&self.file("biblioteca.neodapuslib"), &library).map_err(|e| e.to_string())
            });
        if let Err(e) = made {
            self.problems.push(format!("{}: no se preparó la vuelta: {e}", load.label));
            self.steps.clear();
        }
    }

    /// Cancelar pudo dejar el destino intacto; para medir completo se empieza sin él.
    fn clear_target(&self, op: Op) {
        if op == Op::SaveAs {
            let _ = std::fs::remove_file(self.file("otra.neodapus"));
        }
    }

    fn start(&mut self, app: &mut NeoApp, op: Op) {
        let (store, libraries) = (app.store, app.libraries);
        let obra = self.file("obra.neodapus");
        match op {
            Op::Open => app.dispatch(&app.ctx.clone(), Action::OpenPath(obra)),
            Op::Add => {
                app.add_documents(AttachmentOwner::Resource(ResourceId(RESOURCES)), vec![self.file("nuevo.pdf")])
            }
            Op::SaveAdded | Op::SaveSmall => {
                if op == Op::SaveSmall
                    && let Some(s) = app.session.as_ref()
                {
                    let r = s.doc().catalog.resources.all()[0].clone();
                    let resource = Box::new(Resource { description: format!("{} bis", r.description), ..r });
                    app.execute(Command::SetResource {
                        resource,
                        at: chrono::Utc::now(),
                        origin: PriceChange::Captured,
                    });
                }
                app.save_to(None);
            }
            Op::Look => {
                let id = app.session.as_ref().and_then(|s| s.doc().catalog.attachments.all().last().map(|a| a.id));
                app.prepare_document(id.unwrap_or_default(), |app, path| {
                    app.saved = std::fs::metadata(path).is_ok_and(|m| m.len() == 25 * MB as u64);
                });
            }
            Op::SaveAs => app.save_to(Some(&self.file("otra.neodapus"))),
            Op::ToLibrary => {
                let from = app.session.as_ref().map(|s| s.doc().catalog.attachments.clone()).unwrap_or_default();
                let to = self.file("biblioteca.neodapuslib");
                app.run_task("Copiando a la biblioteca…", u64::MAX, move |control| {
                    let r = to_library(&libraries, &from, &to, control);
                    Box::new(move |app| app.saved = r.map_err(|e| app.log.error(e)).is_ok())
                });
            }
            Op::Backup => {
                let zip = self.file("respaldo.zip");
                app.run_task("Respaldando…", u64::MAX, move |control| {
                    let r = backup_many_zip_watched(&store, &[obra], &zip, control);
                    Box::new(move |app| app.saved = r.zip.is_some())
                });
            }
            Op::Restore => {
                let (zip, to) = (self.file("respaldo.zip"), self.file("restaurada"));
                app.run_task("Restaurando…", u64::MAX, move |control| {
                    let r = restore_zip_with(&store, &zip, &to, Default::default(), control);
                    Box::new(move |app| app.saved = r.map_err(|e| app.log.error(e)).is_ok())
                });
            }
        }
    }

    fn done(&mut self, app: &mut NeoApp, load: Load, now: Now, op: Op) {
        let top = in_mb(self.memory.top.load(Ordering::Relaxed));
        let cancel = matches!(now.step, Step::Cancel(_));
        let what = format!("{}, {}", load.label, op.label());
        let mut note = String::new();
        let mut took = ms(now.canceled.unwrap_or(now.begun).elapsed());
        if cancel {
            match now.canceled {
                Some(_) => _ = write!(note, "iba en {:.0} %", now.reached * 100.0),
                None => (took, note) = (f64::NAN, "terminó antes de cancelar".into()),
            }
            let changed = now.before.iter().any(|(p, b)| state(p) != *b);
            // Si la cancelación llegó tarde, la tarea terminó: el cambio está completo.
            if changed && !app.saved {
                self.problems.push(format!("{what}: cancelar cambió un archivo"));
            }
            if app.saved {
                (took, note) = (f64::NAN, "terminó antes de detenerse".into());
            }
        } else if let Err(e) = self.check(app, &load, op) {
            self.problems.push(format!("{what}: {e}"));
            self.steps.clear();
        }
        if !cancel && matches!(op, Op::Add | Op::Look) && took > SLOW {
            note = self.disk().unwrap_or_else(|e| e.to_string());
            eprintln!("{what}: {took:.0} ms; en ese momento, el disco por su cuenta: {note}");
        }
        app.saved = false;
        // Lo que se restauró al cancelar tarde no debe estorbar a la vuelta completa.
        if op == Op::Restore {
            let _ = std::fs::remove_dir_all(self.file("restaurada"));
            let _ = std::fs::create_dir(self.file("restaurada"));
        }
        if cancel && op == Op::Backup {
            let _ = std::fs::remove_file(self.file("respaldo.zip"));
        }
        eprintln!("{what}{}: {took:.0} ms", if cancel { ", detener" } else { "" });
        self.lines.push(Line {
            load: load.label,
            op,
            canceled: cancel,
            took,
            pause: ms(now.pause),
            memory: (in_mb(now.memory), top),
            note,
        });
    }

    /// Lo que tarda el disco por su cuenta con 25 MB: escribir, esperar a que queden en el
    /// disco y leer otro archivo. Se anota junto a un documento que tardó de más, para
    /// distinguir si fue el programa o el equipo.
    fn disk(&self) -> std::io::Result<String> {
        let path = std::env::temp_dir().join("neodapus-testigo.bin");
        let bytes = std::fs::read(self.file("nuevo.pdf"))?;
        let a = Instant::now();
        let mut f = std::fs::File::create(&path)?;
        std::io::Write::write_all(&mut f, &bytes)?;
        let b = Instant::now();
        f.sync_all()?;
        let c = Instant::now();
        drop(f);
        std::fs::remove_file(&path)?;
        std::fs::read(self.file("testigo.pdf"))?;
        let d = Instant::now();
        Ok(format!("escribir {:.0}, esperar al disco {:.0}, leer otro {:.0}", ms(b - a), ms(c - b), ms(d - c)))
    }

    /// Comprueba lo que quedó, documento por documento. No cuenta en el tiempo.
    fn check(&self, app: &NeoApp, load: &Load, op: Op) -> Result<(), String> {
        let s = app.session.as_ref().ok_or("no hay obra abierta")?;
        let last = app.log.items().last().map(|e| e.text.clone()).unwrap_or_default();
        let own = s.doc().catalog.attachments.len();
        let extra = usize::from(load.has_documents());
        let whole = |c: &Catalog, place, n: usize| {
            let altered = check_all(c, place, &Control::new())?;
            if c.attachments.len() != n || !altered.is_empty() {
                return Err(format!("quedaron {} documentos de {n}; alterados: {altered:?}", c.attachments.len()));
            }
            Ok(())
        };
        let stored = |path: &Path| app.store.load(path).map(|d| d.catalog).map_err(|e| e.0);
        match op {
            Op::Open if own == load.count => Ok(()),
            Op::Add if own == load.count + 1 => Ok(()),
            Op::SaveAdded => whole(&stored(&self.file("obra.neodapus"))?, FileKind::Project, load.count + 1),
            Op::SaveSmall | Op::Look if app.saved => Ok(()),
            Op::SaveAs => whole(&stored(&self.file("otra.neodapus"))?, FileKind::Project, load.count + extra),
            Op::ToLibrary => {
                let l = LibraryStore::open(&app.libraries, &self.file("biblioteca.neodapuslib")).map_err(|e| e.0)?;
                whole(&l.doc.catalog, FileKind::Library, load.count + extra)
            }
            Op::Backup if app.saved => Ok(()),
            Op::Restore => {
                whole(&stored(&self.file("restaurada").join("obra.neodapus"))?, FileKind::Project, load.count + extra)
            }
            _ => Err(format!("no terminó bien ({own} documentos): {last}")),
        }
    }

    fn finish(&mut self) {
        self.closing = true;
        self.memory.stop.store(true, Ordering::Relaxed);
        let mut out = String::from("MEDICIÓN DE DOCUMENTOS ADJUNTOS (docs/PLAN_M1.2.8.md, sección 7)\n\n");
        for (what, value) in crate::measure::machine() {
            let _ = writeln!(out, "{what}: {value}");
        }
        let _ = writeln!(out, "Obra: {RESOURCES} recursos. Cada caso, {} veces.", times());
        out.push_str("Tiempos en milisegundos y memoria en MB. La memoria es la de todo el programa.\n");
        let mut csv =
            String::from("carga;operacion;cancelada;vez;tiempo_ms;pausa_ms;memoria_antes_mb;memoria_mb;nota\n");
        for load in LOADS {
            let _ = writeln!(out, "\n{}", load.label.to_uppercase());
            let mut seen: Vec<(Op, bool)> = Vec::new();
            for l in self.lines.iter().filter(|l| l.load == load.label) {
                if !seen.contains(&(l.op, l.canceled)) {
                    seen.push((l.op, l.canceled));
                }
            }
            seen.sort_by_key(|(_, canceled)| *canceled);
            for (op, canceled) in seen {
                let of: Vec<&Line> =
                    self.lines.iter().filter(|l| (l.load, l.op, l.canceled) == (load.label, op, canceled)).collect();
                let show = |pick: fn(&Line) -> f64| {
                    let all: Vec<f64> = of.iter().map(|l| pick(l)).collect();
                    let worst = all.iter().copied().filter(|x| !x.is_nan()).fold(f64::NAN, f64::max);
                    let one = |x: &f64| if x.is_nan() { "-".to_string() } else { format!("{x:.0}") };
                    format!("{}  peor: {}", all.iter().map(one).collect::<Vec<_>>().join("  "), one(&worst))
                };
                let head = if canceled { format!("detener: {}", op.label()) } else { op.label().to_string() };
                let _ = writeln!(out, "  {head}");
                let _ = writeln!(out, "    tiempo:   {}", show(|l| l.took));
                let _ = writeln!(out, "    pausa:    {}", show(|l| l.pause));
                let _ = writeln!(out, "    memoria:  {}", show(|l| l.memory.1));
                for (i, l) in of.iter().enumerate() {
                    let _ = writeln!(
                        csv,
                        "{};{};{canceled};{};{:.2};{:.2};{:.1};{:.1};{}",
                        l.load,
                        op.label(),
                        i + 1,
                        l.took,
                        l.pause,
                        l.memory.0,
                        l.memory.1,
                        l.note
                    );
                }
            }
        }
        for load in LOADS.iter().filter(|l| l.has_documents()) {
            for op in [Op::Add, Op::SaveAdded, Op::SaveAs, Op::ToLibrary, Op::Backup, Op::Restore] {
                let of = self.lines.iter().filter(|l| l.canceled && (l.load, l.op) == (load.label, op));
                if of.map(|l| l.took).all(f64::is_nan) {
                    self.problems.push(format!("{}, {}: no se midió ninguna cancelación", load.label, op.label()));
                }
            }
        }
        let (limits, over) = judge(&self.lines);
        out.push_str(&limits);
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
            "\nLa medición terminó. Los documentos llegaron iguales y cancelar no cambió ningún archivo.\n"
        } else {
            "\nLa medición no es válida: revise las fallas.\n"
        });
        crate::screenshot::OUTCOME.store(if ok { 1 } else { 2 }, Ordering::SeqCst);
        print!("{out}");
        for (name, text) in [("medicion.txt", &out), ("medicion.csv", &csv)] {
            if let Err(e) = std::fs::write(self.file(name), text) {
                eprintln!("no se pudo escribir {name}: {e}");
            }
        }
        for name in
            ["base.neodapus", "obra.neodapus", "otra.neodapus", "biblioteca.neodapuslib", "respaldo.zip", "nuevo.pdf"]
        {
            let _ = std::fs::remove_file(self.file(name));
        }
        let _ = std::fs::remove_dir_all(self.file("restaurada"));
    }
}

/// Lo que cuesta llevar los documentos a una biblioteca: comprobarlos y guardarla. Las
/// ventanas de copiar y enviar llegan en el paso 7 y usan lo mismo.
fn to_library(
    store: &dyn LibraryStore,
    from: &neodapus_domain::Table<Attachment>,
    path: &Path,
    control: &Control,
) -> Result<(), String> {
    let bytes: u64 = from.all().iter().map(|a| a.data.len()).sum();
    control.expect(bytes * 2);
    let base = store.open(path).map_err(|e| e.0)?;
    let mut doc = base.doc.clone();
    for a in from.all() {
        neodapus_app::attachments::verify(a, control).map_err(|e| e.message(&a.file_name, FileKind::Project))?;
        let copy = Attachment { data: a.data.separate(), ..a.clone() };
        doc.catalog.attachments.add(copy).map_err(|e| e.to_string())?;
    }
    store.save_watched(path, &base, &doc, control).map(drop).map_err(|e| e.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Todos se cumplen justo en su límite; uno arriba, no, y solo ese; y lo que no se midió
    /// tampoco cumple.
    #[test]
    fn every_limit_is_enforced() {
        let line = |op, canceled, took, pause, memory| Line {
            load: "x",
            op,
            canceled,
            took,
            pause,
            memory: (0.0, memory),
            note: String::new(),
        };
        let all = |more: [f64; 8]| {
            let at = |i: usize| LIMITS[i].1 + more[i];
            vec![
                line(Op::Open, false, at(0), 1.0, 1.0),
                line(Op::Add, false, at(1), at(5), 1.0),
                line(Op::SaveSmall, false, at(2), 1.0, 1.0),
                line(Op::Restore, false, at(3), 1.0, at(7)),
                line(Op::Backup, false, at(4), 1.0, 1.0),
                line(Op::Backup, true, at(6), 1.0, 1.0),
            ]
        };
        assert_eq!(judge(&all([0.0; 8])).1, Vec::<String>::new());
        for i in 0..8 {
            let mut more = [0.0; 8];
            more[i] = 1.0;
            let over = judge(&all(more)).1;
            assert_eq!(over.len(), 1, "{over:?}");
            assert!(over[0].starts_with(LIMITS[i].0), "{over:?}");
        }
        for op in [Op::Look, Op::SaveAdded, Op::SaveAs, Op::ToLibrary] {
            let mut lines = all([0.0; 8]);
            lines.push(line(op, false, 15_001.0, 1.0, 1.0));
            assert_eq!(judge(&lines).1.len(), 1, "{op:?}");
        }
        assert_eq!(judge(&[]).1.len(), 8);
        let mut late = all([0.0; 8]);
        late[5].took = f64::NAN;
        assert!(judge(&late).1[0].starts_with("detener una tarea"));
    }

    #[test]
    fn every_case_is_measured_five_times() {
        let dir = tempfile::tempdir().unwrap();
        let m = Measure::new(dir.path().join("m"));
        m.memory.stop.store(true, Ordering::Relaxed);
        let count = |load: &Load, s: Step| m.steps.iter().filter(|(l, x)| l == load && *x == s).count();
        for load in &LOADS {
            for op in [Op::Open, Op::SaveSmall, Op::SaveAs, Op::ToLibrary, Op::Backup, Op::Restore] {
                assert_eq!(count(load, Step::Run(op)), TIMES, "{load:?} {op:?}");
            }
            let with = if load.has_documents() { TIMES } else { 0 };
            for op in [Op::Add, Op::SaveAdded, Op::SaveAs, Op::ToLibrary, Op::Backup, Op::Restore] {
                assert_eq!(count(load, Step::Cancel(op)), with, "{load:?} {op:?}");
            }
            assert_eq!(count(load, Step::Run(Op::Look)), with);
            let total = load.count * load.each + if load.has_documents() { 25 * MB } else { 0 };
            assert!([0, 50 * MB, 300 * MB].contains(&total), "{}", load.label);
        }
        let bytes = |seed, len| {
            let mut out = Vec::new();
            assert_eq!(Invented { seed, len }.copy_to(&mut out).unwrap(), len as u64);
            assert_eq!(out.len(), len);
            out
        };
        assert_ne!(bytes(1, 5000), bytes(2, 5000));
        assert_eq!(bytes(3, 700_001), bytes(3, 700_001));
        assert!(resident() > 0);
    }
}
