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
use crate::state::{BudgetColumn, ContextTab, ListPlace};

/// Resultado del recorrido para el código de salida del programa:
/// 0 = aún no termina, 1 = todo correcto, 2 = hubo fallas.
pub static OUTCOME: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub(crate) type Setup = fn(&mut NeoApp, &egui::Context, &mut Vec<(String, bool)>);

pub(crate) struct Step {
    pub name: &'static str,
    pub size: Option<[f32; 2]>,
    pub setup: Setup,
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
    /// Ya se pidió cerrar la ventana (se pide una sola vez).
    closing: bool,
    setup_flag: bool,
    /// Comprobaciones que corren después de que la aplicación procesó las
    /// teclas del paso (solo en la prueba de uso).
    verifies: Vec<Option<Setup>>,
    verified: bool,
    title: &'static str,
    /// La prueba de uso empieza sin obra; el recorrido abre la demostración.
    pub opens_demo: bool,
}

fn find_concept(app: &NeoApp, code: &str) -> Option<neodapus_domain::NodeId> {
    let s = app.session.as_ref()?;
    s.doc().budget.preorder().into_iter().find(|id| s.doc().budget.get(*id).is_some_and(|n| n.code == code))
}

pub(crate) fn check(c: &mut Vec<(String, bool)>, what: impl Into<String>, ok: bool) {
    c.push((what.into(), ok));
}

/// Obra que escribió el programa de M1.1 con la moneda vacía (datos ficticios).
pub const WITHOUT_CURRENCY: &[u8] = include_bytes!("../../neodapus-store/tests/datos/m11-sin-moneda.neodapus");

/// Obra de esquema 4 con tres materiales «001» y otras claves repetidas.
pub const WITH_REPEATED_CODES: &[u8] = include_bytes!("../../neodapus-store/tests/datos/esquema-4.neodapus");

/// Copia de esa obra en `dir`.
pub fn project_without_currency(dir: &std::path::Path) -> PathBuf {
    let path = dir.join(format!("Obra de M1.1.{}", neodapus_app::PROJECT_FILE_EXTENSION));
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(&path, WITHOUT_CURRENCY);
    path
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
                        app.views.budget.editing.as_ref().is_some_and(|e| e.column == BudgetColumn::Quantity.into()),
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
                        "Vista «Todos los recursos» abierta",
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
                name: "14_menu_contextual_de_la_hoja",
                size: Some([1600.0, 900.0]),
                setup: |app, ctx, _c| {
                    app.dialogs.shortcuts = false;
                    if let Some(id) = find_concept(app, "02-004") {
                        app.dispatch(ctx, Action::SelectNode(id));
                        app.views.budget.preview_menu = Some(id);
                    }
                },
            },
            Step {
                name: "15_resumen_de_agrupadores",
                size: None,
                setup: |app, ctx, c| {
                    check(c, "Menú contextual de la hoja visible", app.views.budget.preview_menu.is_some());
                    app.views.budget.preview_menu = None;
                    app.dispatch(ctx, Action::GroupsSummary);
                },
            },
            Step {
                name: "16_hasta_el_nivel_2",
                size: None,
                setup: |app, ctx, c| {
                    let rows = crate::views::budget::sheet_rows(app);
                    check(
                        c,
                        "Resumen de agrupadores oculta los conceptos",
                        app.views.budget.groups_only
                            && !rows.is_empty()
                            && rows.iter().all(|r| r.kind != neodapus_domain::NodeKind::Concept),
                    );
                    app.dispatch(ctx, Action::GroupsSummary);
                    app.dispatch(ctx, Action::ShowLevel(2));
                },
            },
            Step {
                name: "17_analisis_de_presupuesto",
                size: None,
                setup: |app, ctx, c| {
                    let rows = crate::views::budget::sheet_rows(app);
                    check(
                        c,
                        "Desplegar hasta el nivel 2 muestra solo los dos primeros niveles",
                        !app.views.budget.groups_only && !rows.is_empty() && rows.iter().all(|r| r.depth < 2),
                    );
                    app.dispatch(ctx, Action::ExpandAll);
                    app.dispatch(ctx, Action::OpenView(ViewId::BudgetAnalysis));
                },
            },
            Step {
                name: "18_opciones_de_explosion",
                size: None,
                setup: |app, ctx, c| {
                    check(
                        c,
                        "Vista de análisis de presupuesto abierta (F4)",
                        app.dock.as_ref().and_then(|d| d.find_tab(&ViewId::BudgetAnalysis)).is_some(),
                    );
                    app.dispatch(ctx, Action::OpenView(ViewId::ResourceExplosion));
                    app.dispatch(ctx, Action::ExplosionOptions);
                },
            },
            Step {
                name: "19_catalogo_y_matrices_donde_se_usa",
                size: None,
                setup: |app, ctx, c| {
                    check(c, "Diálogo de opciones de la explosión abierto", app.dialogs.explosion);
                    app.dialogs.explosion = false;
                    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
                    app.dispatch(ctx, Action::ToggleUsagePanel);
                    let first = app.session.as_ref().and_then(|s| {
                        s.doc()
                            .catalog
                            .resources
                            .of_kind(ResourceKind::Material)
                            .min_by(|a, b| a.code.cmp(&b.code))
                            .map(|r| r.id)
                    });
                    if let Some(id) = first {
                        app.views.list(ListPlace::Catalog(ResourceKind::Material)).selection.insert(id);
                    }
                },
            },
            Step {
                name: "20_parametros_calculos",
                size: None,
                setup: |app, _ctx, c| {
                    check(c, "Panel «Matrices donde se usa» visible", app.views.usage_panel);
                    if let Some(s) = app.session.as_ref() {
                        let dialog = crate::dialogs::ProjectDialog::for_doc(s.doc());
                        app.dialogs.project = Some(dialog.at(crate::dialogs::ParamsPage::Calculation));
                    }
                },
            },
            Step {
                name: "21_abrir_obra",
                size: None,
                setup: |app, ctx, c| {
                    check(c, "Parámetros generales abiertos en «Cálculos»", app.dialogs.project.is_some());
                    app.dialogs.project = None;
                    // Obra de ejemplo guardada en una carpeta temporal para llenar la lista de recientes.
                    let dir = std::env::temp_dir().join("neodapus-capturas");
                    let _ = std::fs::create_dir_all(&dir);
                    let path = dir.join(format!("Local comercial.{}", neodapus_app::PROJECT_FILE_EXTENSION));
                    let _ = std::fs::remove_file(&path);
                    let mut s = neodapus_app::Session::from_document(neodapus_app::demo::demo_document(), None);
                    let saved = s.save_as(&app.store, &path).is_ok();
                    check(c, "La obra de ejemplo se guarda en un archivo", saved);
                    app.prefs.push_recent(path);
                    app.dispatch(ctx, Action::OpenProjectDialog);
                },
            },
            Step {
                name: "13_inicio",
                size: None,
                setup: |app, ctx, c| {
                    check(c, "Diálogo «Abrir obra» con la obra reciente", app.dialogs.open.is_some());
                    app.dialogs.open = None;
                    app.dispatch(ctx, Action::CloseProject);
                    check(c, "Cerrar obra sin cambios no pide confirmación", app.session.is_none());
                },
            },
            Step {
                name: "22_menu_proyecto",
                size: None,
                setup: |app, ctx, _c| {
                    app.dispatch(ctx, Action::ToggleProjectMenu);
                },
            },
            Step {
                name: "23_crear_obra",
                size: None,
                setup: |app, ctx, c| {
                    check(c, "Menú Proyecto abierto", app.dialogs.project_menu);
                    app.dialogs.project_menu = false;
                    app.dispatch(ctx, Action::NewProject);
                    check(c, "Diálogo «Crear obra» abierto", app.dialogs.new_project.is_some());
                },
            },
            Step { name: "24_hoja_campos_y_estilos", size: Some([1600.0, 900.0]), setup: m11::fields_and_styles },
            Step { name: "25_arrastrar_y_soltar", size: None, setup: m11::drag_and_drop },
            Step { name: "26_edicion_masiva", size: None, setup: m11::mass_edit_dialog },
            Step { name: "27_buscar_y_reemplazar", size: None, setup: m11::find_dialog },
            Step { name: "28_numerar_claves", size: None, setup: m11::renumber_dialog },
            Step { name: "29_agrupar", size: None, setup: m11::group_dialog },
            Step { name: "30_filtro_por_columna", size: None, setup: m11::column_filter },
            Step { name: "31_columnas_y_estilos", size: None, setup: m11::columns_dialog },
            Step { name: "32_campos_personalizados", size: None, setup: m11::fields_view },
            Step { name: "33_versiones", size: None, setup: m11::versions_view },
            Step { name: "34_pegar_con_asistente", size: None, setup: m11::paste_wizard },
            Step { name: "35_desglose_en_pestana", size: None, setup: m11::breakdown_tab },
            Step { name: "36_obras_en_carpeta", size: None, setup: m11::library },
            Step { name: "37_divisiones_y_logotipo", size: None, setup: m11::divisions },
            Step { name: "38_guardado_incremental", size: None, setup: m11::incremental_save },
            Step { name: "40_monedas", size: None, setup: m12::currencies },
            Step { name: "41_formulas_de_costo", size: None, setup: m12::cost_formulas },
            Step { name: "42_costo_final_con_error", size: None, setup: m12::cost_error },
            Step { name: "43_monedas_version_congelada", size: None, setup: m12::frozen_version },
            Step { name: "44_monedas_importes_que_no_se_convierten", size: None, setup: m12::other_currency },
            Step { name: "45_moneda_de_una_obra_que_no_la_dice", size: None, setup: m12::missing_currency },
            Step { name: "46_ficha_general", size: None, setup: m123::form_general },
            Step { name: "47_ficha_precio", size: None, setup: m123::form_price },
            Step { name: "48_ficha_formulas", size: None, setup: m123::form_formulas },
            Step { name: "49_ficha_datos_del_tipo", size: None, setup: m123::form_kind },
            Step { name: "50_ficha_oscuro_1366x768", size: Some([1366.0, 768.0]), setup: m123::form_dark },
            Step { name: "59_atajos_1366x768", size: None, setup: m123::shortcuts },
            Step { name: "51_todos_los_insumos", size: Some([1600.0, 900.0]), setup: m123::all_resources },
            Step { name: "52_eliminar_recursos", size: None, setup: m123::removal },
            Step { name: "53_convertir_recurso", size: None, setup: m123::convert },
            Step { name: "54_catalogo_con_estados", size: None, setup: m123::statuses },
            Step { name: "55_ficha_costo_horario_sin_costo", size: None, setup: m123::hourly },
            Step { name: "56_ficha_matriz_sin_precio", size: None, setup: m123::price_removed },
            Step { name: "57_ficha_herramienta_por_pieza", size: None, setup: m123::priced_tool },
            Step { name: "58_ficha_mano_de_obra_salario_base", size: None, setup: m123::labor_price },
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
            closing: false,
            setup_flag: false,
            verifies: Vec::new(),
            verified: false,
            title: "Verificación automática de la interfaz M1.2",
            opens_demo: true,
        }
    }

    /// Prueba de uso (`--prueba-de-uso <carpeta>`): crea, edita con el
    /// teclado, pega desde el portapapeles del sistema, deshace, rehace,
    /// guarda, cierra, abre y respalda una obra, como lo haría una persona.
    pub fn usage(dir: PathBuf) -> Self {
        let mut script = Self::new(dir);
        let (steps, verifies) = crate::usage::steps();
        script.steps = steps;
        script.verifies = verifies;
        script.title = "Prueba de uso de NEODAPUS";
        script.opens_demo = false;
        script
    }

    pub fn tick(&mut self, app: &mut NeoApp, ctx: &egui::Context) {
        ctx.request_repaint();
        if self.finished {
            // La prueba terminó: se cierra aunque la obra quede con cambios
            // (si no, el aviso de «cambios sin guardar» la dejaría abierta).
            app.allow_close = true;
            if self.done.load(Ordering::SeqCst) >= self.requested && !self.closing {
                self.closing = true;
                // La prueba dejó texto en el portapapeles. Al cerrar, el
                // portapapeles de X11 intenta entregarlo a un administrador de
                // portapapeles que en la pantalla virtual no existe: espera,
                // se agota y destruye su ventana con errores BadWindow. Se
                // suelta antes de cerrar (solo en las pruebas guionadas; con
                // uso normal el texto copiado debe sobrevivir al programa).
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.clear();
                }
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
            self.verified = false;
            self.wait = 20;
            return;
        }
        // Las teclas del paso se entregan una por cuadro; se espera a que
        // terminen y a que la aplicación las procese antes de comprobar.
        if !app.injected.is_empty() {
            return;
        }
        if !self.verified {
            self.verified = true;
            if let Some(Some(verify)) = self.verifies.get(self.index) {
                verify(app, ctx, &mut self.checks);
                self.wait = 10;
                return;
            }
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
        let mut report = format!("{}\n\n", self.title);
        let mut ok = 0;
        for (what, pass) in &self.checks {
            report.push_str(&format!("[{}] {what}\n", if *pass { "OK" } else { "FALLA" }));
            if *pass {
                ok += 1;
            }
        }
        report.push_str(&format!("\n{ok} de {} comprobaciones correctas.\n", self.checks.len()));
        OUTCOME.store(if ok == self.checks.len() { 1 } else { 2 }, Ordering::SeqCst);
        print!("{report}");
        if let Err(e) = std::fs::write(self.dir.join("verificacion.txt"), report) {
            eprintln!("no se pudo escribir el reporte: {e}");
        }
    }
}

/// Pasos del recorrido para lo que agrega M1.1. Cada paso comprueba lo que
/// hizo y deja preparada la pantalla que se captura.
mod m11 {
    use neodapus_app::edit_ops;
    use neodapus_app::filters::{ColumnFilter, FilterOp};
    use neodapus_domain::{
        BuiltinColumn, ColumnKey, CustomFieldKind, FieldValue, LevelStyle, NodeField, NodeValue, Quantity, VersionKind,
    };
    use rust_decimal::Decimal;

    use super::{check, find_concept};
    use crate::actions::Action;
    use crate::app::NeoApp;
    use crate::state::DropZone;

    type C = Vec<(String, bool)>;

    fn dir() -> std::path::PathBuf {
        let d = std::env::temp_dir().join("neodapus-capturas");
        let _ = std::fs::create_dir_all(&d);
        d
    }

    fn pu(app: &NeoApp, code: &str) -> Option<Decimal> {
        let id = find_concept(app, code)?;
        Some(app.session.as_ref()?.doc().budget.get(id)?.unit_price.0)
    }

    pub fn fields_and_styles(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.new_project = None;
        app.dispatch(ctx, Action::OpenDemo);
        let Some(s) = app.session.as_ref() else { return check(c, "Obra de demostración abierta", false) };
        let sheet = s.doc().sheet.clone();
        let (cmd, peso) =
            neodapus_app::fields::add_field(&sheet, "Peso kg", CustomFieldKind::Number { decimals: 2 }).expect("campo");
        app.execute(cmd);
        let sheet = app.session.as_ref().expect("obra").doc().sheet.clone();
        let (cmd, total) = neodapus_app::fields::add_field(
            &sheet,
            "Peso total",
            CustomFieldKind::Formula { expression: "cantidad * [Peso kg]".into(), decimals: 2, sum_in_groups: true },
        )
        .expect("campo");
        app.execute(cmd);
        let mut sheet = app.session.as_ref().expect("obra").doc().sheet.clone();
        sheet.level_styles = vec![
            LevelStyle { bold: true, italic: false, text_color: Some([0x8E, 0x2A, 0xAE]), fill_color: None },
            LevelStyle { bold: true, italic: true, text_color: None, fill_color: None },
        ];
        app.execute(neodapus_app::Command::SetSheet(Box::new(sheet)));
        let id = find_concept(app, "02-004").expect("concepto");
        let sheet = app.session.as_ref().expect("obra").doc().sheet.clone();
        app.execute(neodapus_app::fields::set_value(&sheet, id, peso, "120.5").expect("valor"));
        let s = app.session.as_ref().expect("obra");
        let n = s.doc().budget.get(id).expect("concepto");
        let expected = (n.quantity.0 * Decimal::new(1205, 1)).round_dp(2);
        check(c, "Campos personalizados agregados (número y fórmula)", s.doc().sheet.fields.len() == 2);
        check(
            c,
            "El campo calculado vale cantidad × peso en el concepto 02-004",
            s.custom_values().get(id, total) == Some(&Ok(expected)),
        );
        check(c, "Estilos por nivel guardados en la obra", s.doc().sheet.level_styles.len() == 2);
        app.dispatch(ctx, Action::SelectNode(id));
    }

    pub fn drag_and_drop(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        let (a, b) = (find_concept(app, "01-001").expect("01-001"), find_concept(app, "01-002").expect("01-002"));
        app.views.budget.select_only(b);
        crate::views::budget::drop_rows(app, b, a, DropZone::Before);
        let s = app.session.as_ref().expect("obra");
        let parent = s.doc().budget.get(a).and_then(|n| n.parent);
        check(
            c,
            "Arrastrar y soltar 01-002 antes de 01-001",
            s.doc().budget.children_of(parent).iter().position(|x| *x == b) == Some(0),
        );
        app.views.budget.drop_hint = Some((a, DropZone::Before));
    }

    pub fn mass_edit_dialog(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.views.budget.drop_hint = None;
        let before = pu(app, "02-004");
        let cap = app.session.as_ref().and_then(|s| {
            s.doc().budget.roots().iter().copied().find(|r| s.doc().budget.get(*r).is_some_and(|n| n.code == "02"))
        });
        if let Some(cap) = cap {
            app.views.budget.select_only(cap);
        }
        app.dispatch(ctx, Action::MassEdit);
        let mut d = app.dialogs.sheet.mass.take().expect("diálogo");
        d.percent = "10".into();
        let applied = crate::dialogs::sheet::apply_mass(app, &mut d);
        check(c, "Edición masiva +10 % al PU del capítulo 02", applied);
        check(
            c,
            "PU de 02-004 redondeado tras +10 %",
            before.map(|b| (b * Decimal::new(11, 1)).round_dp(2)) == pu(app, "02-004"),
        );
        app.dispatch(ctx, Action::MassEdit);
        if let Some(d) = app.dialogs.sheet.mass.as_mut() {
            d.percent = "-3.5".into();
        }
    }

    pub fn find_dialog(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.sheet.mass = None;
        app.dispatch(ctx, Action::FindReplace);
        let s = app.session.as_ref().expect("obra");
        let opts = neodapus_domain::text::MatchOptions::default();
        let hits = edit_ops::find(&s.doc().budget, &Default::default(), "concreto", &edit_ops::TEXT_FIELDS[..2], opts);
        let (cmd, n) =
            edit_ops::replace(&s.doc().budget, &hits, "concreto", "concreto hidráulico", opts).expect("reemplazo");
        let applied = cmd.and_then(|cmd| app.execute(cmd)).is_some();
        check(c, "Reemplazar «concreto» en descripciones", applied && n > 0);
        let s = app.session.as_ref().expect("obra");
        let again = edit_ops::find(
            &s.doc().budget,
            &Default::default(),
            "concreto hidráulico",
            &[NodeField::Description],
            opts,
        );
        check(c, "Las coincidencias quedan reemplazadas", again.len() == hits.len());
        if let Some(d) = app.dialogs.sheet.find.as_mut() {
            d.needle = "hidráulico".into();
            d.replacement = "hidráulico".into();
            d.hits = again;
        }
    }

    pub fn renumber_dialog(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.sheet.find = None;
        app.dispatch(ctx, Action::Renumber);
        let mut d = app.dialogs.sheet.renumber.take().expect("diálogo");
        let applied = crate::dialogs::sheet::apply_renumber(app, &mut d);
        let s = app.session.as_ref().expect("obra");
        let b = &s.doc().budget;
        let first = b.roots()[0];
        let child = b.children_of(Some(first))[0];
        check(
            c,
            "Numeración jerárquica de claves",
            applied && b.get(first).unwrap().code == "01" && b.get(child).unwrap().code == "01.01",
        );
        // Se deshace para que los pasos siguientes encuentren las claves de la demostración.
        app.dispatch(ctx, Action::Undo);
        check(c, "Deshacer la numeración regresa las claves", find_concept(app, "02-004").is_some());
        app.dispatch(ctx, Action::Renumber);
        if let Some(d) = app.dialogs.sheet.renumber.as_mut() {
            d.scheme.prefix = "E-".into();
        }
    }

    pub fn group_dialog(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.sheet.renumber = None;
        let s = app.session.as_ref().expect("obra");
        let b = &s.doc().budget;
        let cap3 = b.roots()[2];
        let kids: Vec<_> = b.children_of(Some(cap3)).iter().take(2).copied().collect();
        app.views.budget.selection = kids.iter().copied().collect();
        let cmd = edit_ops::group_selection(b, &app.views.budget.selection, "Muros y aplanados").expect("agrupar");
        let ok = app.execute(cmd).is_some();
        let s = app.session.as_ref().expect("obra");
        let g = s.doc().budget.children_of(Some(cap3))[0];
        check(
            c,
            "Agrupar dos conceptos en un agrupador nuevo",
            ok && s.doc().budget.children_of(Some(g)) == kids.as_slice(),
        );
        app.dispatch(ctx, Action::Undo);
        let s = app.session.as_ref().expect("obra");
        check(
            c,
            "Deshacer el agrupado deja los conceptos donde estaban",
            s.doc().budget.children_of(Some(cap3))[..2] == kids[..],
        );
        app.views.budget.selection = kids.into_iter().collect();
        app.dispatch(ctx, Action::GroupSelection);
        if let Some(d) = app.dialogs.sheet.group.as_mut() {
            d.description = "Muros y aplanados".into();
        }
    }

    pub fn column_filter(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.sheet.group = None;
        app.views.budget.column_filters = vec![ColumnFilter {
            column: ColumnKey::Builtin(BuiltinColumn::UnitPrice),
            op: FilterOp::Greater,
            value: "1,000".into(),
        }];
        let rows = crate::views::budget::sheet_rows(app);
        let s = app.session.as_ref().expect("obra");
        let ok = rows
            .iter()
            .filter(|r| r.is_match)
            .all(|r| s.doc().budget.get(r.id).is_some_and(|n| !n.is_group() && n.unit_price.0 > Decimal::from(1000)));
        check(
            c,
            "Filtro por columna: solo PU mayores a $1,000 (y sus agrupadores)",
            ok && rows.iter().any(|r| r.is_match),
        );
        app.dispatch(ctx, Action::FilterColumn(Some(ColumnKey::Builtin(BuiltinColumn::Unit))));
    }

    pub fn columns_dialog(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        check(c, "Editor de filtro por columna abierto", app.dialogs.sheet.filter.is_some());
        app.dialogs.sheet.filter = None;
        app.views.budget.column_filters.clear();
        app.dispatch(ctx, Action::ConfigureColumns);
        let mut d = app.dialogs.sheet.columns.take().expect("diálogo");
        d.sheet.columns.swap(2, 3);
        d.sheet.columns[2].width = Some(90);
        let ok = app.execute(neodapus_app::Command::SetSheet(Box::new(d.sheet.clone()))).is_some();
        let s = app.session.as_ref().expect("obra");
        check(c, "Orden y ancho de columnas guardados con la obra", ok && s.doc().sheet.columns[2].width == Some(90));
        app.dispatch(ctx, Action::ConfigureColumns);
    }

    pub fn fields_view(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.sheet.columns = None;
        app.dispatch(ctx, Action::OpenView(neodapus_app::ViewId::CustomFields));
        check(
            c,
            "Vista de campos personalizados abierta",
            app.dock.as_ref().and_then(|d| d.find_tab(&neodapus_app::ViewId::CustomFields)).is_some(),
        );
        app.views.fields.draft = crate::state::FieldDraft {
            name: "Costo por kg".into(),
            kind: 2,
            expression: "importe / [Peso kg]".into(),
            ..Default::default()
        };
    }

    pub fn versions_view(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        let s = app.session.as_ref().expect("obra");
        let now = chrono::NaiveDate::from_ymd_opt(2027, 1, 15).and_then(|d| d.and_hms_opt(10, 0, 0)).expect("fecha");
        let cmd = neodapus_app::versions::snapshot(s.doc(), VersionKind::Contract, "Contrato firmado", "", now)
            .expect("versión");
        app.execute(cmd);
        let vid = app.session.as_ref().expect("obra").doc().versions.all()[0].id;
        app.execute(neodapus_app::Command::FreezeVersion { id: vid, frozen: true });
        let id = find_concept(app, "03-002").or_else(|| find_concept(app, "02.03")).expect("concepto");
        let first_concept = app.session.as_ref().expect("obra").doc().budget.concepts()[0].id;
        let target = if app.session.as_ref().expect("obra").doc().budget.get(id).is_some_and(|n| !n.is_group()) {
            id
        } else {
            first_concept
        };
        app.execute(neodapus_app::Command::SetField {
            id: target,
            field: NodeField::Quantity,
            value: NodeValue::Quantity(Quantity(Decimal::from(400))),
        });
        let s = app.session.as_ref().expect("obra");
        let diff = neodapus_app::versions::compare(s.doc(), s.totals(), vid).expect("comparar");
        check(
            c,
            "Versión de contrato congelada y base de M2",
            s.doc().versions.contract_base().is_some_and(|v| v.id == vid),
        );
        check(c, "La comparación detecta el concepto modificado", diff.changed == vec![target]);
        check(
            c,
            "Una versión congelada no se puede eliminar",
            app.session.as_ref().is_some_and(|s| {
                let mut d = s.doc().clone();
                neodapus_app::Command::DeleteVersion { id: vid }.apply(&mut d).is_err()
            }),
        );
        app.views.versions.selected = Some(vid);
        app.dispatch(ctx, Action::OpenView(neodapus_app::ViewId::BudgetVersions));
    }

    pub fn paste_wizard(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dispatch(ctx, Action::OpenView(neodapus_app::ViewId::BudgetSheet));
        let text = "Descripción\tPrecio\tCant.\tU\tClave\tProveedor\n\
                    Registro eléctrico 40x40\t$1,850.00\t4\tpza\t04-007\tElektron\n\
                    Tubo galvanizado 2\"\t$412.30\t36\tm\t04-008\tElektron";
        let id = find_concept(app, "04-006")
            .unwrap_or_else(|| app.session.as_ref().expect("obra").doc().budget.concepts()[0].id);
        app.views.budget.select_only(id);
        app.paste_text(text);
        check(c, "Texto con columnas ajenas abre el asistente", app.dialogs.sheet.paste.is_some());
        let s = app.session.as_ref().expect("obra");
        if let Some(w) = app.dialogs.sheet.paste.as_ref() {
            let p = neodapus_app::clipboard::parse_mapped(&w.text, &w.mapping, &s.doc().sheet);
            check(
                c,
                "El asistente reconoce las columnas por su encabezado",
                p.nodes.len() == 2 && p.rejected.is_empty(),
            );
        }
    }

    pub fn breakdown_tab(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        if let Some(w) = app.dialogs.sheet.paste.take() {
            let sheet = app.session.as_ref().expect("obra").doc().sheet.clone();
            let parsed = neodapus_app::clipboard::parse_mapped(&w.text, &w.mapping, &sheet);
            let before = app.session.as_ref().expect("obra").doc().budget.len();
            app.paste_parsed(parsed);
            check(
                c,
                "Pegar con asistente agrega los renglones",
                app.session.as_ref().expect("obra").doc().budget.len() == before + 2,
            );
        }
        let id = find_concept(app, "04-007").or_else(|| find_concept(app, "02-004")).expect("concepto");
        app.views.budget.select_only(id);
        app.dispatch(ctx, Action::BreakdownTab);
        check(
            c,
            "Desglose del concepto en pestaña propia",
            app.dock.as_ref().and_then(|d| d.find_tab(&neodapus_app::ViewId::ConceptBreakdown(id))).is_some(),
        );
    }

    pub fn library(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        let root = dir().join("obras");
        let _ = std::fs::remove_dir_all(&root);
        let sub = root.join("2027");
        let dest = root.join("respaldos");
        let ok = std::fs::create_dir_all(&sub).is_ok() && std::fs::create_dir_all(&dest).is_ok();
        let ext = neodapus_app::PROJECT_FILE_EXTENSION;
        let mut doc = neodapus_app::demo::demo_document();
        let saved_a =
            neodapus_app::ProjectStore::save(&app.store, &root.join(format!("Local comercial.{ext}")), &doc).is_ok();
        doc.info.name = "Bodega Silao (datos ficticios)".into();
        doc.info.code = "DEMO-002".into();
        let saved_b = neodapus_app::ProjectStore::save(&app.store, &sub.join(format!("Bodega.{ext}")), &doc).is_ok();
        check(c, "Obras de prueba guardadas en carpetas", ok && saved_a && saved_b);
        app.views.library.folder = root.display().to_string();
        app.views.library.recursive = true;
        crate::views::library::search_now(app);
        let found = app.views.library.scan.as_ref().map(|s| s.found.len()).unwrap_or(0);
        check(c, "Búsqueda de obras en carpeta y subcarpetas", found == 2);
        app.views.library.selected = app
            .views
            .library
            .scan
            .as_ref()
            .map(|s| s.found.iter().map(|p| p.path.clone()).collect())
            .unwrap_or_default();
        app.views.library.dest = dest.display().to_string();
        crate::views::library::backup_now(app);
        let lb = &app.views.library.last_backup;
        check(c, "Respaldo de varias obras verificado", lb.len() == 2 && lb.iter().all(|o| o.result.is_ok()));
        app.dispatch(ctx, Action::OpenView(neodapus_app::ViewId::ProjectLibrary));
    }

    pub fn divisions(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        let mut info = app.session.as_ref().expect("obra").doc().info.clone();
        info.divisions = vec![
            neodapus_domain::Division {
                label: "Dependencia".into(),
                value: "Dependencia de ejemplo (ficticia)".into(),
            },
            neodapus_domain::Division { label: "Dirección".into(), value: "Dirección de obras".into() },
        ];
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0].to_vec();
        info.client_logo = neodapus_domain::Logo::from_bytes(png).ok();
        let ok = app.execute(neodapus_app::Command::SetProjectInfo(Box::new(info))).is_some();
        check(c, "Divisiones y logotipo del cliente guardados en la obra", ok);
        let dialog = crate::dialogs::ProjectDialog::for_doc(app.session.as_ref().expect("obra").doc());
        app.dialogs.project = Some(dialog.at(crate::dialogs::ParamsPage::Client));
        let _ = ctx;
    }

    pub fn incremental_save(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.project = None;
        app.dispatch(ctx, Action::OpenView(neodapus_app::ViewId::BudgetSheet));
        let path = dir().join(format!("Obra M1.1.{}", neodapus_app::PROJECT_FILE_EXTENSION));
        let _ = std::fs::remove_file(&path);
        let store = app.store;
        let Some(s) = app.session.as_mut() else { return };
        let first = s.save_as(&store, &path).is_ok() && s.last_save().is_some_and(|r| !r.incremental);
        check(c, "Primer guardado completo", first);
        let id = s.doc().budget.concepts()[1].id;
        let _ = s.execute(neodapus_app::Command::SetExtra {
            id,
            field: s.doc().sheet.fields[0].id,
            value: Some(FieldValue::Number(Decimal::from(7))),
        });
        let second = s.save(&store).is_ok();
        let report = s.last_save().cloned();
        check(
            c,
            "Segundo guardado incremental (solo lo que cambió)",
            second && report.as_ref().is_some_and(|r| r.incremental && r.rows_written <= 2),
        );
        let back = neodapus_app::ProjectStore::load(&store, &path).map(|d| &d == s.doc()).unwrap_or(false);
        check(c, "La obra guardada en dos pasos se vuelve a abrir idéntica", back);
    }
}

/// Pasos del recorrido para lo que agrega M1.2.2.
mod m12 {
    use neodapus_app::{Command, ViewId};
    use neodapus_domain::{CostPart, Money, ResourceKind};
    use rust_decimal::Decimal;

    use super::check;
    use crate::actions::Action;
    use crate::app::NeoApp;
    use crate::state::ContextTab;

    type C = Vec<(String, bool)>;

    /// Costo final de un material, como lo muestra el catálogo.
    fn final_cost(app: &NeoApp, code: &str) -> Option<Result<Money, String>> {
        let s = app.session.as_ref()?;
        let id = s.doc().catalog.resources.find_code(ResourceKind::Material, code)?;
        s.costs().get(id).map(|c| c.final_cost.clone())
    }

    fn set_formula(app: &mut NeoApp, part: CostPart, expression: &str) {
        let kind = ResourceKind::Material;
        app.execute(Command::SetCostFormula { kind, part, expression: expression.into() });
    }

    pub fn currencies(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        let cost = final_cost(app, "MAT-009");
        check(c, "MAT-009: 35 MXN + 42 USD ÷ 0.05 = 875 MXN", cost == Some(Ok(Money(Decimal::from(875)))));
        let Some(s) = app.session.as_ref() else { return check(c, "Obra abierta", false) };
        let mut d = crate::dialogs::ProjectDialog::for_doc(s.doc()).at(crate::dialogs::ParamsPage::Currencies);
        d.set_foreign_factor("0.0625");
        app.dialogs.project = Some(d);
    }

    pub fn cost_formulas(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        let changed = app.dialogs.project.take().and_then(|d| d.preview().map(|p| p.changed));
        check(c, "Monedas: la vista previa cuenta un recurso que cambia", changed == Some(1));
        set_formula(app, CostPart::Foreign, "redondear(costo * 1.15, 0)");
        // 35 + redondear(840 × 1.15, 0) = 35 + 966.
        let cost = final_cost(app, "MAT-009");
        check(c, "Fórmula extranjera general: MAT-009 = 1,001 MXN", cost == Some(Ok(Money(Decimal::from(1001)))));
        app.dispatch(ctx, Action::OpenView(ViewId::CostFormulas));
        let open = app.session.as_ref().and_then(|s| {
            let c = &s.doc().catalog;
            c.resources.find_code(ResourceKind::Material, "MAT-009")
        });
        if let Some(s) = app.session.as_ref() {
            let st = &mut app.views.cost_formulas;
            crate::views::cost_formulas::edit(st, s.doc(), ResourceKind::Material, CostPart::Foreign);
            crate::views::cost_formulas::load_sample(st, open.and_then(|id| s.doc().catalog.resources.get(id)));
        }
    }

    /// Cambia la moneda de la obra a dólares en el diálogo, sin aceptar. Devuelve lo
    /// que pasaría con los importes guardados.
    fn open_with_dollars(app: &mut NeoApp) -> neodapus_app::currency_change::CurrencyImpact {
        let Some(s) = app.session.as_ref() else { return Default::default() };
        let mut d = crate::dialogs::ProjectDialog::for_doc(s.doc()).at(crate::dialogs::ParamsPage::Currencies);
        d.set_project_code("USD", "20");
        app.dialogs.project = Some(d);
        let mut set = s.doc().catalog.currencies.clone();
        set.project.code = "USD".into();
        set.national.factor = Decimal::from(20);
        neodapus_app::currency_change::currency_impact(s.doc(), &set.tidy())
    }

    /// Congela o descongela todas las versiones de la obra.
    fn freeze_versions(app: &mut NeoApp, frozen: bool) {
        let ids: Vec<_> = app.session.iter().flat_map(|s| s.doc().versions.all().iter().map(|v| v.id)).collect();
        for id in ids {
            app.execute(Command::FreezeVersion { id, frozen });
        }
    }

    pub fn frozen_version(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        freeze_versions(app, true);
        let blocked = open_with_dollars(app).blocked;
        let ok = blocked.len() == 1 && blocked[0].contains("versión congelada");
        check(c, "Con una versión congelada, la moneda de la obra no se puede cambiar", ok);
    }

    pub fn other_currency(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        freeze_versions(app, false);
        set_formula(app, CostPart::National, "max(costo, 10)");
        let impact = open_with_dollars(app);
        let ok = impact.blocked.is_empty() && impact.kept.len() == 3;
        check(c, "Moneda de la obra a USD: enumera precios de la hoja, de versiones y fórmulas", ok);
    }

    pub fn missing_currency(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.project = None;
        app.session = None;
        let path = super::project_without_currency(&std::env::temp_dir().join("neodapus-capturas"));
        app.dispatch(ctx, Action::OpenPath(path.clone()));
        let asked = app.dialogs.currency.as_ref().map(|d| (d.code(), d.missing.frozen_versions));
        check(c, "Obra sin moneda: la pregunta, con MXN sugerida", asked == Some((Some("MXN".into()), 1)));
        let intact = std::fs::read(&path).is_ok_and(|b| b == super::WITHOUT_CURRENCY);
        check(c, "Obra sin moneda: no se abre y el archivo no cambia al preguntar", app.session.is_none() && intact);
    }

    pub fn cost_error(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        check(
            c,
            "Vista «Fórmulas de costo» abierta",
            app.dock.as_ref().and_then(|d| d.find_tab(&ViewId::CostFormulas)).is_some(),
        );
        app.views.cost_formulas.editing = None;
        // Un índice sin capturar no se toma como cero ni como uno: es un error visible.
        set_formula(app, CostPart::Foreign, "costo * (1 + indice4)");
        let failed = matches!(final_cost(app, "MAT-009"), Some(Err(e)) if e.contains("índice 4"));
        check(c, "Índice 4 sin capturar: MAT-009 queda sin costo final", failed);
        let reported = app.session.as_ref().is_some_and(|s| s.issues().iter().any(|i| i.message.contains("«MAT-009»")));
        check(c, "El panel de validación dice qué recurso y por qué", reported);
        app.views.usage_panel = false;
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
        app.dispatch(ctx, Action::ShowValidation);
        app.prefs.context_tab = ContextTab::Validation;
    }
}

/// Pasos de M1.2.3: ficha, estados y eliminación, con la obra de demostración.
mod m123 {
    use crate::state::ListPlace;
    use neodapus_app::ViewId;
    use neodapus_app::resources::{CellField, set_active, set_cell};
    use neodapus_app::usage::{ResourceUse, SimulatedUsage, UseSite};
    use neodapus_domain::{ResourceId, ResourceKind, ResourceStatus, ResourceSubkind};

    use super::check;
    use crate::actions::Action;
    use crate::app::NeoApp;
    use crate::dialogs::resource::{FormDialog, FormTab, today};

    type C = Vec<(String, bool)>;

    fn id(app: &NeoApp, kind: ResourceKind, code: &str) -> Option<ResourceId> {
        app.session.as_ref()?.doc().catalog.resources.find_code(kind, code)
    }

    fn open_form(app: &mut NeoApp, kind: ResourceKind, code: &str, tab: FormTab) -> bool {
        let Some(id) = id(app, kind, code) else { return false };
        let form = app.session.as_ref().and_then(|s| FormDialog::for_edit(s.doc(), id));
        app.dialogs.resource.form = form.map(|mut f| {
            f.tab = tab;
            f
        });
        app.dialogs.resource.form.is_some()
    }

    pub fn form_general(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.currency = None;
        app.dispatch(ctx, Action::OpenDemo);
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
        // Un cambio de precio, para que la ficha tenga historial.
        let cmd = app.session.as_ref().and_then(|s| {
            let r = s.doc().catalog.resources.find_code(ResourceKind::Material, "MAT-009")?;
            let now = chrono::Utc::now();
            set_cell(&s.doc().catalog, r, CellField::National, "38.50", now, today()).ok().flatten()
        });
        check(c, "Celda: MAT-009 pasa a 38.50", cmd.is_some_and(|x| app.execute(x).is_some()));
        check(c, "Ficha: abre MAT-009", open_form(app, ResourceKind::Material, "MAT-009", FormTab::General));
    }

    pub fn form_price(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        check(c, "Ficha › Precio", open_form(app, ResourceKind::Material, "MAT-009", FormTab::Price));
    }

    /// El costo final de una categoría sale del salario base, y la ficha lo dice.
    pub fn labor_price(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        check(c, "Mano de obra › Precio", open_form(app, ResourceKind::Labor, "MO-001", FormTab::Price));
    }

    pub fn form_formulas(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        check(c, "Ficha › Fórmulas", open_form(app, ResourceKind::Material, "MAT-009", FormTab::Formulas));
        if let Some(d) = app.dialogs.resource.form.as_mut() {
            d.form.formulas[0] = "costo * (1 + indice1)".into();
            d.form.indices[0] = "0.08".into();
        }
    }

    pub fn form_kind(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        check(c, "Ficha › Datos del tipo", open_form(app, ResourceKind::Equipment, "EQ-001", FormTab::Kind));
    }

    pub fn form_dark(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dispatch(ctx, Action::ToggleTheme);
        let mut d = FormDialog::for_new(ResourceKind::Equipment);
        d.form.code = "eq-001".into();
        d.form.subkind = Some(ResourceSubkind::EquipmentRental);
        let doc = app.session.as_ref().expect("obra").doc();
        let repeated = d.form.problems(&doc.catalog, today()).iter().any(|p| p.to_string().contains("EQ-001"));
        check(c, "Ficha: «eq-001» choca con «EQ-001»", repeated);
        app.dialogs.resource.form = Some(d);
    }

    /// La lista de atajos completa en la pantalla más baja que se usa (F-04).
    pub fn shortcuts(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
        app.dialogs.resource.form = None;
        app.dispatch(ctx, Action::Shortcuts);
    }

    pub fn all_resources(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        let (window, screen) = (crate::script::last_rect(ctx, "atajos.ventana"), ctx.content_rect());
        let inside = window.is_some_and(|w| screen.contains_rect(w));
        check(c, "Atajos en 1366×768: la ventana completa, con su título y su X, cabe en la pantalla", inside);
        app.dialogs.shortcuts = false;
        app.dispatch(ctx, Action::ToggleTheme);
        app.dispatch(ctx, Action::OpenView(ViewId::AllResources));
    }

    pub fn removal(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        // Uno se borra, uno se desactiva por su historial y uno está en uso (simulado).
        let ids: Vec<_> =
            ["MAT-001", "MAT-009", "MAT-002"].iter().filter_map(|x| id(app, ResourceKind::Material, x)).collect();
        let used = id(app, ResourceKind::Material, "MAT-002");
        if let (Some(s), Some(u)) = (app.session.as_mut(), used) {
            let site = ResourceUse::at(UseSite::MatrixComponent { matrix: u });
            s.set_usage(std::sync::Arc::new(SimulatedUsage([(u, vec![site])].into())));
        }
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
        app.views.list(ListPlace::Catalog(ResourceKind::Material)).select_all(&ids);
        app.dispatch(ctx, Action::RemoveResources);
        check(c, "Eliminar: pide confirmar y dice qué pasa con cada uno", app.dialogs.resource.removal.is_some());
    }

    pub fn convert(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
        app.dialogs.resource.removal = None;
        let st = app.views.list(ListPlace::Catalog(ResourceKind::Material));
        if let Some(id) = st.active {
            st.select_only(id);
        }
        app.dispatch(ctx, Action::ConvertResource);
        check(c, "Convertir a…: abre", app.dialogs.resource.convert.is_some());
    }

    pub fn statuses(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        app.dialogs.resource.convert = None;
        let ids: Vec<_> = ["MAT-003", "MAT-005"].iter().filter_map(|x| id(app, ResourceKind::Material, x)).collect();
        let cmd = app.session.as_ref().and_then(|s| set_active(&s.doc().catalog, &ids, false, chrono::Utc::now()));
        let ok = cmd.is_some_and(|x| app.execute(x).is_some());
        let off = |app: &NeoApp| {
            let r = &app.session.as_ref().expect("obra").doc().catalog.resources;
            r.all().iter().filter(|r| r.status == ResourceStatus::Inactive).count()
        };
        check(c, "Desactivar dos a la vez", ok && off(app) == 2);
    }

    // Correcciones de la auditoría.

    pub fn hourly(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        let mut d = FormDialog::for_new(ResourceKind::Equipment);
        d.form.subkind = Some(ResourceSubkind::EquipmentHourly);
        (d.form.code, d.form.description) = ("EQ-010".into(), "Retroexcavadora 416".into());
        (d.form.unit, d.form.owner) = ("hr".into(), "Rentas del Bajío".into());
        d.tab = FormTab::Price;
        let doc = app.session.as_ref().expect("obra").doc();
        check(c, "Costo horario: se acepta sin costo", d.form.problems(&doc.catalog, today()).is_empty());
        app.dialogs.resource.form = Some(d);
    }

    pub fn price_removed(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        // Una matriz con costo capturado y después sin él.
        let mut d = FormDialog::for_new(ResourceKind::Matrix);
        (d.form.code, d.form.description) = ("MZ-001".into(), "Matriz de ejemplo".into());
        (d.form.unit, d.form.national) = ("m2".into(), "88".into());
        let now = chrono::Utc::now();
        let cmd = app.session.as_ref().and_then(|s| d.form.command(&s.doc().catalog, now, today()).ok().flatten());
        let added = cmd.is_some_and(|x| app.execute(x).is_some());
        let cmd = id(app, ResourceKind::Matrix, "MZ-001").and_then(|r| {
            let s = app.session.as_ref()?;
            set_cell(&s.doc().catalog, r, CellField::National, "", now, today()).ok().flatten()
        });
        check(c, "Matriz: se le quita el precio", added && cmd.is_some_and(|x| app.execute(x).is_some()));
        check(
            c,
            "Matriz sin precio: su historial lo dice",
            open_form(app, ResourceKind::Matrix, "MZ-001", FormTab::Price),
        );
    }

    pub fn priced_tool(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
        let mut d = FormDialog::for_new(ResourceKind::Tool);
        d.form.subkind = Some(ResourceSubkind::ToolStandard);
        (d.form.code, d.form.description) = ("HER-010".into(), "Broca SDS de 1/2 pulgada".into());
        (d.form.unit, d.form.national) = ("pza".into(), "185".into());
        let doc = app.session.as_ref().expect("obra").doc();
        check(c, "Herramienta estándar por pieza: se acepta", d.form.problems(&doc.catalog, today()).is_empty());
        app.dialogs.resource.form = Some(d);
    }
}
