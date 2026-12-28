//! Tareas que pueden tardar: guardar, «Guardar como», abrir, respaldar y restaurar archivos
//! con documentos. Corren en otro hilo, con su avance y con «Cancelar» hasta el momento del
//! cambio (`docs/PLAN_M1.2.8.md` §3.3). Mientras corre una, lo abierto no se puede tocar: la
//! ventana sigue viva y solo se puede esperar o cancelar.

use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::RichText;
use neodapus_app::task::Control;

use crate::app::NeoApp;

/// Lo que se hace al terminar, ya en la ventana.
pub type After = Box<dyn FnOnce(&mut NeoApp) + Send>;

/// Con menos bytes que estos una tarea se hace en el momento, sin otro hilo.
pub const LIGHT: u64 = 4 * 1024 * 1024;

/// Lo que se contesta a lo que llega con una tarea en curso.
pub const BUSY: &str = "Espere a que termine la tarea en curso.";

/// Lo que tarda en aparecer la ventana de avance: una tarea rápida no la enseña.
const DELAY: Duration = Duration::from_millis(300);

pub struct Task {
    pub title: String,
    pub control: Arc<Control>,
    answer: Arc<Mutex<Option<After>>>,
    worker: std::thread::JoinHandle<()>,
    started: Instant,
}

/// Cuánto pesan esos archivos juntos.
pub fn weight<'a>(paths: impl IntoIterator<Item = &'a Path>) -> u64 {
    paths.into_iter().filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len()).sum()
}

impl NeoApp {
    /// Corre `work` y después lo que devuelva. Con pocos `bytes` termina antes de regresar;
    /// si no, sigue en otro hilo y `self.task` lo dice.
    pub fn run_task(&mut self, title: &str, bytes: u64, work: impl FnOnce(&Control) -> After + Send + 'static) {
        if self.busy() {
            return;
        }
        let control = Arc::new(Control::new());
        if bytes < LIGHT {
            work(&control)(self);
            return;
        }
        let answer = Arc::new(Mutex::new(None));
        let (own, tell, ctx) = (control.clone(), answer.clone(), self.ctx.clone());
        let worker = std::thread::spawn(move || {
            let done = std::panic::catch_unwind(AssertUnwindSafe(|| work(&own)));
            let done = done.unwrap_or_else(|_| {
                Box::new(|app: &mut NeoApp| {
                    app.log.error("La tarea se detuvo por un error del programa. Revise el archivo antes de seguir.");
                })
            });
            if let Ok(mut a) = tell.lock() {
                *a = Some(done);
            }
            ctx.request_repaint();
        });
        self.task = Some(Task { title: title.into(), control, answer, worker, started: Instant::now() });
    }

    /// Si hay una tarea en curso, y lo dice. Todo lo que cambia lo abierto pregunta aquí: lo
    /// que se está guardando no lo tendría.
    pub fn busy(&mut self) -> bool {
        if self.task.is_some() {
            self.log.warn(BUSY);
        }
        self.task.is_some()
    }

    /// Se llama en cada cuadro: aplica el resultado de la tarea que terminó.
    pub fn poll_task(&mut self, ctx: &egui::Context) {
        let Some(t) = &self.task else { return };
        let done = t.answer.lock().ok().and_then(|mut a| a.take());
        if let Some(after) = done {
            if let Some(t) = self.task.take() {
                let _ = t.worker.join();
            }
            after(self);
            // Lo que esperaba a que se guardara: cerrar, abrir otra obra.
            if let Some(action) = self.after_save.take()
                && self.saved
            {
                self.confirm_then(ctx, action);
            }
        }
        ctx.request_repaint_after(Duration::from_millis(50));
    }

    /// Pide detener la tarea. Después del momento del cambio ya no se puede.
    pub fn cancel_task(&mut self) {
        if let Some(t) = &self.task {
            t.control.cancel();
        }
    }
}

/// Con una tarea en curso, el teclado y el portapapeles no llegan a ninguna vista ni diálogo:
/// la ventana de avance solo tapa el ratón. Esc pide detenerla.
pub fn hold_input(app: &mut NeoApp, ctx: &egui::Context) {
    use egui::Event as E;
    if app.task.is_none() {
        return;
    }
    let escape = ctx.input_mut(|i| {
        let escape = i.key_pressed(egui::Key::Escape);
        i.events.retain(|e| {
            !matches!(
                e,
                E::Copy | E::Cut | E::Paste(_) | E::Text(_) | E::Key { .. } | E::Ime(_) | E::AccessKitActionRequest(_)
            )
        });
        escape
    });
    if escape {
        app.cancel_task();
    }
}

/// La ventana de avance. Tapa lo demás desde el primer momento.
pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(t) = &app.task else { return };
    let (canceled, can_cancel) = (t.control.is_canceled(), t.control.can_cancel());
    let visible = t.started.elapsed() >= DELAY;
    let mut cancel = false;
    let frame = if visible { egui::Frame::popup(&ctx.global_style()) } else { egui::Frame::NONE };
    let shade = if visible { egui::Color32::from_black_alpha(80) } else { egui::Color32::TRANSPARENT };
    let modal = egui::Modal::new(egui::Id::unique("tarea_en_curso")).frame(frame).backdrop_color(shade);
    modal.show(ctx, |ui| {
        if !visible {
            return;
        }
        ui.set_width(380.0);
        ui.label(RichText::new(&t.title).strong());
        ui.add_space(4.0);
        match t.control.progress().filter(|_| !canceled) {
            Some(p) => ui.add(egui::ProgressBar::new(p).desired_width(360.0).show_percentage()),
            None => ui.add(egui::Spinner::new()),
        };
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let r = ui.add_enabled(can_cancel && !canceled, egui::Button::new("Cancelar"));
            crate::script::mark(ui.ctx(), "tarea.cancelar", r.rect);
            cancel = r.clicked();
            if canceled {
                ui.label("Deteniendo…");
            } else if !can_cancel {
                ui.label("Terminando: ya no se puede cancelar.");
            }
        });
    });
    if cancel {
        app.cancel_task();
    }
}
