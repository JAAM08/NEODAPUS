//! Apoyos para las pruebas guionadas (`--prueba-de-uso`, `--screenshot`).
//!
//! - **Marcas:** los widgets que una prueba necesita pulsar anotan su
//!   rectángulo con un nombre; la prueba manda un clic real (movimiento,
//!   botón abajo, botón arriba) por la entrada de egui en ese lugar, como lo
//!   haría el ratón.
//! - **Selector de archivos:** los diálogos nativos del sistema no se pueden
//!   manejar desde la prueba; si la prueba dejó una ruta preparada, el
//!   selector la entrega en lugar de abrir el diálogo. Sin ruta preparada,
//!   se abre el diálogo de siempre.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Mutex;

use egui::{Context, Id, Rect};

fn marks_id() -> Id {
    Id::unique("neodapus_marcas_de_prueba")
}

/// Anota dónde quedó un widget en este cuadro.
pub fn mark(ctx: &Context, key: impl Into<String>, rect: Rect) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<HashMap<String, Rect>>(marks_id()).insert(key.into(), rect));
}

/// Rectángulo del widget en el último cuadro dibujado.
pub fn rect(ctx: &Context, key: &str) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<HashMap<String, Rect>>(marks_id()).and_then(|m| m.get(key).copied()))
}

/// Se llama al empezar cada cuadro: las marcas solo valen para lo que se dibuje.
/// Las del cuadro anterior se guardan aparte: una comprobación corre antes de dibujar.
pub fn clear_marks(ctx: &Context) {
    ctx.data_mut(|d| {
        let last = d.remove_temp::<HashMap<String, Rect>>(marks_id()).unwrap_or_default();
        d.insert_temp(marks_id().with("anterior"), last);
    });
}

/// Dónde se dibujó el widget en el cuadro anterior.
pub fn last_rect(ctx: &Context, key: &str) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<HashMap<String, Rect>>(marks_id().with("anterior"))?.get(key).copied())
}

/// Si el widget se dibujó en el cuadro anterior.
pub fn was_drawn(ctx: &Context, key: &str) -> bool {
    last_rect(ctx, key).is_some()
}

static PICKS: Mutex<VecDeque<PathBuf>> = Mutex::new(VecDeque::new());

/// Deja una ruta para el siguiente selector de archivo o carpeta.
pub fn prepare_pick(path: PathBuf) {
    if let Ok(mut q) = PICKS.lock() {
        q.push_back(path);
    }
}

fn scripted() -> Option<PathBuf> {
    PICKS.lock().ok()?.pop_front()
}

/// Selector de archivo: la ruta preparada por la prueba o el diálogo nativo.
pub fn pick_file(dialog: rfd::FileDialog) -> Option<PathBuf> {
    scripted().or_else(|| dialog.pick_file())
}

/// Dónde guardar: la ruta preparada por la prueba o el diálogo nativo.
pub fn save_file(dialog: rfd::FileDialog) -> Option<PathBuf> {
    scripted().or_else(|| dialog.save_file())
}

/// Selector de uno o varios archivos: las rutas preparadas por la prueba, todas, o el
/// diálogo nativo.
pub fn pick_files(dialog: rfd::FileDialog) -> Option<Vec<PathBuf>> {
    let ready: Vec<PathBuf> = std::iter::from_fn(scripted).collect();
    if ready.is_empty() { dialog.pick_files() } else { Some(ready) }
}

/// Lo que hace la prueba en lugar de abrir un documento con su programa.
pub type Opener = fn(&std::path::Path) -> std::io::Result<()>;

static OPENER: Mutex<Option<Opener>> = Mutex::new(None);

pub fn set_opener(f: Option<Opener>) {
    if let Ok(mut o) = OPENER.lock() {
        *o = f;
    }
}

/// Abre un archivo con el programa que el sistema tiene para su tipo. En Windows es la
/// función propia del sistema, sin línea de comandos (RN‑60): `open::that` no se usa, porque
/// pasa por PowerShell.
pub fn open_file(path: &std::path::Path) -> std::io::Result<()> {
    let scripted = OPENER.lock().ok().and_then(|o| *o);
    scripted.map_or_else(|| open::that_detached(path), |f| f(path))
}

/// Selector de carpeta: la ruta preparada por la prueba o el diálogo nativo.
pub fn pick_folder(dialog: rfd::FileDialog) -> Option<PathBuf> {
    scripted().or_else(|| dialog.pick_folder())
}

/// Entrada que la prueba entrega a la aplicación, un elemento por cuadro.
#[derive(Clone, Debug)]
pub enum Injected {
    /// Un cuadro sin eventos.
    Frame,
    Event(egui::Event),
    /// Un cuadro de un doble clic: para el programa pasan cuando mucho 0.04 segundos, así
    /// que en un equipo lento sigue siendo un doble clic.
    Quick(Option<egui::Event>),
    /// Pedir que se cierre la ventana, como con la X o Alt+F4.
    CloseWindow,
    /// Preparar o anotar algo entre un clic y otro.
    Call(fn(&mut crate::app::NeoApp, &Context)),
    /// Esperar a que algo termine, hasta tantos cuadros de 20 milésimas.
    Until(fn(&crate::app::NeoApp) -> bool, u32),
    /// Arrastrar con el ratón el control marcado.
    Drag {
        key: String,
        by: egui::Vec2,
    },
    /// Arrastrar con el ratón un control marcado y soltarlo sobre otro.
    DragTo {
        from: String,
        to: String,
    },
    /// Clic con el botón principal en el centro del widget marcado. Si el
    /// widget aún no se dibuja o se está moviendo (una lista que se desplaza),
    /// espera hasta `tries` cuadros. Con `times` 2 es un doble clic sin mover el ratón, con
    /// 0.2 segundos cuando mucho entre un clic y otro.
    Click {
        key: String,
        tries: u32,
        /// Dónde estaba en el cuadro anterior.
        seen: Option<egui::Rect>,
        times: u32,
        /// Teclas presionadas durante el clic.
        modifiers: egui::Modifiers,
    },
}

/// Convierte la entrada pendiente en eventos de este cuadro.
pub fn feed(queue: &mut VecDeque<Injected>, ctx: &Context, input: &mut egui::RawInput) -> bool {
    let Some(next) = queue.pop_front() else { return false };
    match next {
        Injected::Frame => {}
        Injected::Event(e) => input.events.push(e),
        Injected::Quick(e) => {
            let soon = ctx.input(|i| i.time) + 0.04;
            input.time = Some(input.time.map_or(soon, |now| now.min(soon)));
            input.events.extend(e);
        }
        Injected::Call(_) | Injected::Until(..) => unreachable!("la aplicación las atiende antes"),
        Injected::Drag { key, by } => {
            let Some(from) = rect(ctx, &key).map(|r| r.center()) else {
                tracing::warn!("prueba: no apareció el control «{key}»");
                return true;
            };
            let button = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            input.events.push(egui::Event::PointerMoved(from));
            queue.push_front(Injected::Event(button(from + by, false)));
            queue.push_front(Injected::Event(egui::Event::PointerMoved(from + by)));
            queue.push_front(Injected::Event(egui::Event::PointerMoved(from + by * 0.5)));
            queue.push_front(Injected::Event(button(from, true)));
            queue.push_front(Injected::Frame);
        }
        Injected::DragTo { from, to } => {
            let (Some(a), Some(b)) = (rect(ctx, &from), rect(ctx, &to)) else {
                tracing::warn!("prueba: no apareció el control «{from}» o «{to}»");
                return true;
            };
            queue.push_front(Injected::Drag { key: from, by: b.center() - a.center() });
        }
        Injected::CloseWindow => {
            let window = input.viewports.entry(input.viewport_id).or_default();
            window.events.push(egui::ViewportEvent::Close);
        }
        Injected::Click { key, tries, seen, times, modifiers } => match rect(ctx, &key) {
            Some(r) if tries > 0 && seen != Some(r) => {
                queue.push_front(Injected::Click { key, tries: tries - 1, seen: Some(r), times, modifiers });
            }
            Some(r) => {
                let pos = r.center();
                let button = |pressed| egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers,
                };
                input.events.push(egui::Event::PointerMoved(pos));
                if times == 1 {
                    (0..3).for_each(|_| queue.push_front(Injected::Frame));
                    queue.push_front(Injected::Event(egui::Event::ModifiersChanged(egui::Modifiers::NONE)));
                    queue.push_front(Injected::Event(button(false)));
                    queue.push_front(Injected::Event(button(true)));
                    queue.push_front(Injected::Event(egui::Event::ModifiersChanged(modifiers)));
                    return true;
                }
                // Entre un clic y otro la pantalla alcanza a cambiar.
                let one = [Some(button(true)), Some(button(false)), None, None, None];
                for e in std::iter::repeat_n(one, times as usize).flatten().collect::<Vec<_>>().into_iter().rev() {
                    queue.push_front(Injected::Quick(e));
                }
            }
            None if tries > 0 => {
                // Una pregunta tarda medio segundo en atender: se espera con reloj.
                std::thread::sleep(std::time::Duration::from_millis(8));
                queue.push_front(Injected::Click { key, tries: tries - 1, seen: None, times, modifiers });
            }
            None => tracing::warn!("prueba: no apareció el control «{key}»"),
        },
    }
    true
}
