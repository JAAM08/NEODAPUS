//! Recorrido automático de la interfaz (`--screenshot <carpeta>`).
//!
//! Ejecuta acciones reales de la aplicación (las mismas que disparan los
//! botones), verifica su efecto, toma capturas de pantalla y escribe
//! `verificacion.txt` con el resultado de cada comprobación. Sirve como
//! prueba de humo de la interfaz y para documentar la etapa.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use neodapus_app::ViewId;
use neodapus_domain::ResourceKind;

use crate::actions::Action;
use crate::app::NeoApp;
use crate::state::{BudgetColumn, ContextTab};

type Setup = fn(&mut NeoApp, &egui::Context, &mut Vec<(String, bool)>);

struct Step {
    name: &'static str,
    size: Option<[f32; 2]>,
    setup: Setup,
}

pub struct ScreenshotScript {
    dir: PathBuf,
    steps: Vec<Step>,
    index: usize,
    wait: u32,
    captured: bool,
    requested: usize,
    done: Arc<AtomicUsize>,
    checks: Vec<(String, bool)>,
    finished: bool,
    setup_flag: bool,
}

fn find_concept(app: &NeoApp, code: &str) -> Option<neodapus_domain::NodeId> {
    let s = app.session.as_ref()?;
    s.doc().budget.preorder().into_iter().find(|id| s.doc().budget.get(*id).is_some_and(|n| n.code == code))
}

fn check(c: &mut Vec<(String, bool)>, what: impl Into<String>, ok: bool) {
    c.push((what.into(), ok));
}

impl ScreenshotScript {
    pub fn new(dir: PathBuf) -> Self {
        let steps = vec![
            Step {
                name: "01_presupuesto_claro_1600x900",
                size: Some([1600.0, 900.0]),
                setup: |app, _ctx, c| {
                    check(c, "La obra de demostración se abrió al iniciar", app.session.is_some());
                    if let Some(id) = find_concept(app, "02-004") {
                        app.queue.push(Action::SelectNode(id));
                    }
                    app.prefs.context_tab = ContextTab::Breakdown;
                },
            },
            Step {
                name: "02_presupuesto_oscuro",
                size: None,
                setup: |app, _ctx, c| {
                    check(
                        c,
                        "Selección del concepto 02-004 desde la navegación",
                        app.views.budget.active == find_concept(app, "02-004"),
                    );
                    app.queue.push(Action::ToggleTheme);
                },
            },
            Step {
                name: "03_edicion_en_celda",
                size: None,
                setup: |app, _ctx, c| {
                    check(c, "Cambio a tema oscuro", app.prefs.theme == crate::theme::ThemeMode::Dark);
                    app.queue.push(Action::ToggleTheme);
                    if let Some(id) = find_concept(app, "03-001") {
                        app.queue.push(Action::SelectNode(id));
                        crate::views::budget::start_edit(app, id, BudgetColumn::Quantity);
                    }
                },
            },
            Step {
                name: "04_concepto_insertado",
                size: None,
                setup: |app, _ctx, c| {
                    check(
                        c,
                        "Edición en celda abierta en la columna Cantidad",
                        app.views.budget.editing.as_ref().is_some_and(|e| e.column == BudgetColumn::Quantity),
                    );
                    app.views.budget.editing = None;
                    let before = app.session.as_ref().map(|s| s.doc().budget.len()).unwrap_or(0);
                    let ctx = egui::Context::default();
                    app.dispatch(&ctx, Action::InsertConcept);
                    let after = app.session.as_ref().map(|s| s.doc().budget.len()).unwrap_or(0);
                    check(c, "Insertar concepto agrega un renglón", after == before + 1);
                    check(c, "El concepto nuevo queda en edición", app.views.budget.editing.is_some());
                },
            },
            Step {
                name: "05_catalogo_materiales",
                size: None,
                setup: |app, ctx, c| {
                    app.views.budget.editing = None;
                    let before = app.session.as_ref().map(|s| s.doc().budget.len()).unwrap_or(0);
                    app.dispatch(ctx, Action::Undo);
                    let after = app.session.as_ref().map(|s| s.doc().budget.len()).unwrap_or(0);
                    check(c, "Deshacer retira el concepto insertado", after + 1 == before);
                    check(c, "Tras deshacer no quedan cambios pendientes", !app.is_dirty());
                    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
                },
            },
            Step {
                name: "05b_todos_los_insumos",
                size: None,
                setup: |app, ctx, c| {
                    check(
                        c,
                        "Vista de catálogo de materiales abierta",
                        app.dock.as_ref().and_then(|d| d.find_tab(&ViewId::Catalog(ResourceKind::Material))).is_some(),
                    );
                    app.dispatch(ctx, Action::OpenView(ViewId::AllResources));
                },
            },
            Step {
                name: "05c_explosion_de_insumos",
                size: None,
                setup: |app, ctx, c| {
                    check(
                        c,
                        "Vista «Todos los insumos» abierta",
                        app.dock.as_ref().and_then(|d| d.find_tab(&ViewId::AllResources)).is_some(),
                    );
                    app.dispatch(ctx, Action::OpenView(ViewId::ResourceExplosion));
                },
            },
            Step {
                name: "06_datos_de_la_obra",
                size: None,
                setup: |app, ctx, c| {
                    check(
                        c,
                        "Vista de explosión de insumos abierta",
                        app.dock.as_ref().and_then(|d| d.find_tab(&ViewId::ResourceExplosion)).is_some(),
                    );
                    app.dispatch(ctx, Action::ProjectParams);
                    check(c, "Diálogo de datos de la obra abierto", app.dialogs.project.is_some());
                },
            },
            Step {
                name: "07_vista_pendiente_gantt",
                size: None,
                setup: |app, ctx, _c| {
                    app.dialogs.project = None;
                    app.dispatch(ctx, Action::OpenView(ViewId::Gantt));
                },
            },
            Step {
                name: "08_validaciones",
                size: None,
                setup: |app, ctx, c| {
                    check(
                        c,
                        "Vista pendiente de Gantt abierta",
                        app.dock.as_ref().and_then(|d| d.find_tab(&ViewId::Gantt)).is_some(),
                    );
                    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
                    app.dispatch(ctx, Action::ShowValidation);
                    check(
                        c,
                        "Panel de validación visible",
                        app.prefs.show_context && app.prefs.context_tab == ContextTab::Validation,
                    );
                    let issues = app.session.as_ref().map(|s| s.issues().len()).unwrap_or(0);
                    check(c, "La validación detecta el concepto con cantidad en cero", issues >= 1);
                },
            },
            Step {
                name: "09_explorador_de_vistas_y_mensajes",
                size: None,
                setup: |app, ctx, _c| {
                    app.prefs.right_panel = Some(crate::state::RightPanel::Reports);
                    app.dispatch(ctx, Action::ShowMessages);
                },
            },
            Step {
                name: "10_paneles_ocultos_1280x720",
                size: Some([1280.0, 720.0]),
                setup: |app, ctx, _c| {
                    app.dispatch(ctx, Action::ToggleExplorer);
                    app.dispatch(ctx, Action::ToggleContext);
                    app.dispatch(ctx, Action::ToggleRibbon);
                },
            },
            Step {
                name: "11_compacto_1024x640",
                size: Some([1024.0, 640.0]),
                setup: |app, ctx, c| {
                    check(
                        c,
                        "Explorador, panel inferior y cinta se ocultan",
                        !app.prefs.show_explorer && !app.prefs.show_context && app.prefs.ribbon_collapsed,
                    );
                    let r = ctx.content_rect();
                    check(
                        c,
                        format!("Ventana redimensionada a 1280×720 (medido {:.0}×{:.0})", r.width(), r.height()),
                        (r.width() - 1280.0).abs() < 2.0,
                    );
                    app.dispatch(ctx, Action::ToggleExplorer);
                    app.dispatch(ctx, Action::ToggleContext);
                    app.dispatch(ctx, Action::ToggleRibbon);
                },
            },
            Step {
                name: "12_atajos_de_teclado",
                size: Some([1366.0, 768.0]),
                setup: |app, ctx, c| {
                    check(
                        c,
                        "Paneles recuperados",
                        app.prefs.show_explorer && app.prefs.show_context && !app.prefs.ribbon_collapsed,
                    );
                    let r = ctx.content_rect();
                    check(
                        c,
                        format!("Ventana compacta 1024×640 (medido {:.0}×{:.0})", r.width(), r.height()),
                        (r.width() - 1024.0).abs() < 2.0,
                    );
                    app.prefs.right_panel = None;
                    app.dispatch(ctx, Action::Shortcuts);
                    check(c, "Lista de atajos abierta (F1)", app.dialogs.shortcuts);
                },
            },
            Step {
                name: "13_inicio",
                size: None,
                setup: |app, ctx, c| {
                    app.dialogs.shortcuts = false;
                    app.dispatch(ctx, Action::CloseProject);
                    check(c, "Cerrar obra sin cambios no pide confirmación", app.session.is_none());
                },
            },
        ];
        Self {
            dir,
            steps,
            index: 0,
            wait: 25,
            captured: false,
            requested: 0,
            done: Arc::new(AtomicUsize::new(0)),
            checks: Vec::new(),
            finished: false,
            setup_flag: false,
        }
    }

    pub fn tick(&mut self, app: &mut NeoApp, ctx: &egui::Context) {
        ctx.request_repaint();
        if self.finished {
            if self.done.load(Ordering::SeqCst) >= self.requested {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        if self.captured {
            // Esperar a que se guarde la captura anterior antes de seguir.
            if self.done.load(Ordering::SeqCst) < self.requested {
                return;
            }
            self.captured = false;
            self.index += 1;
            if self.index >= self.steps.len() {
                self.finish();
                return;
            }
        }
        let step = &self.steps[self.index];
        if !self.captured && self.wait == 0 && !self.steps_setup_done() {
            if let Some([w, h]) = step.size {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
            }
            (step.setup)(app, ctx, &mut self.checks);
            self.mark_setup();
            self.wait = 20;
            return;
        }
        let path = self.dir.join(format!("{}.png", step.name));
        let done = self.done.clone();
        self.requested += 1;
        ctx.request_screenshot(move |img| {
            let [w, h] = img.resolution();
            let raw: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
            match image::RgbaImage::from_raw(w as u32, h as u32, raw) {
                Some(buf) => {
                    if let Err(e) = buf.save(&path) {
                        eprintln!("no se pudo guardar {}: {e}", path.display());
                    }
                }
                None => eprintln!("captura inválida {}", path.display()),
            }
            done.fetch_add(1, Ordering::SeqCst);
        });
        self.captured = true;
        self.setup_flag = false;
    }

    fn steps_setup_done(&self) -> bool {
        self.setup_flag
    }

    fn mark_setup(&mut self) {
        self.setup_flag = true;
    }

    fn finish(&mut self) {
        self.finished = true;
        let mut report = String::from("Verificación automática de la interfaz M1.0\n\n");
        let mut ok = 0;
        for (what, pass) in &self.checks {
            report.push_str(&format!("[{}] {what}\n", if *pass { "OK" } else { "FALLA" }));
            if *pass {
                ok += 1;
            }
        }
        report.push_str(&format!("\n{ok} de {} comprobaciones correctas.\n", self.checks.len()));
        print!("{report}");
        if let Err(e) = std::fs::write(self.dir.join("verificacion.txt"), report) {
            eprintln!("no se pudo escribir el reporte: {e}");
        }
    }
}
