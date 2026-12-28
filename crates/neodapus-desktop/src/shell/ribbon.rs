//! Cinta de tareas.
//!
//! Organización (tomada de la forma de trabajo de los programas de precios
//! unitarios mexicanos; apariencia propia):
//! - «Proyecto» abre un menú con los comandos de la obra (crear, abrir,
//!   respaldar, parámetros, salir…).
//! - Pestañas fijas: Inicio, Informes y Vista.
//! - Pestañas de la vista activa: «Principal» y «Herramientas». Su contenido
//!   cambia con la vista (hoja de presupuesto, catálogo, explosión…).
//!
//! Regla: un botón habilitado siempre hace lo que anuncia. Las funciones de
//! etapas futuras se ven deshabilitadas con la etapa en su ayuda.

use egui::RichText;
use neodapus_app::{Stage, ViewId};
use neodapus_domain::ResourceKind;
use serde::{Deserialize, Serialize};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::Icon;
use crate::theme::Palette;
use crate::widgets::{menu_future, menu_item, pending_tooltip, ribbon_button, ribbon_group, small_ribbon_button};

/// Entrada del menú Proyecto que abre los datos de la obra.
pub const PROJECT_PARAMS: &str = "Parámetros del proyecto";

/// Páginas de la cinta.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    Home,
    Reports,
    View,
    Principal,
    Tools,
}

impl Page {
    fn label(self) -> &'static str {
        match self {
            Self::Home => "Inicio",
            Self::Reports => "Informes",
            Self::View => "Vista",
            Self::Principal => "Principal",
            Self::Tools => "Herramientas",
        }
    }
    fn contextual(self) -> bool {
        matches!(self, Self::Principal | Self::Tools)
    }
}

/// Tipo de vista activa: decide el contenido de las pestañas contextuales.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewKind {
    Budget,
    Catalog,
    Explosion,
    Analysis,
    /// Proveedores, cotizaciones y comparativo.
    Purchasing,
    Other,
}

impl ViewKind {
    pub fn of(view: Option<ViewId>) -> Self {
        match view {
            Some(ViewId::BudgetSheet) => Self::Budget,
            Some(
                ViewId::Catalog(_)
                | ViewId::AllResources
                | ViewId::Families
                | ViewId::Duplicates
                | ViewId::CostFormulas
                | ViewId::ReferenceLibrary,
            ) => Self::Catalog,
            v if crate::views::purchasing::is_view(v) => Self::Purchasing,
            Some(ViewId::ResourceExplosion) => Self::Explosion,
            Some(ViewId::BudgetAnalysis) => Self::Analysis,
            _ => Self::Other,
        }
    }
    /// Nombre del grupo de pestañas contextuales.
    pub fn menu_title(self) -> &'static str {
        match self {
            Self::Budget => "Menú de la hoja",
            Self::Catalog => "Menú del catálogo",
            Self::Explosion => "Menú de la explosión",
            Self::Analysis => "Menú del análisis",
            Self::Purchasing => "Menú de compras",
            Self::Other => "Menú de la vista",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct RibbonMemory {
    page: Page,
    had_project: bool,
}

struct Ctx<'a> {
    pal: Palette,
    has: bool,
    /// Lo abierto es una biblioteca: sin hoja de presupuesto.
    library: bool,
    queue: &'a mut Vec<Action>,
}

impl Ctx<'_> {
    /// Botón que ejecuta una acción real.
    fn act(&mut self, ui: &mut egui::Ui, glyph: Icon, label: &str, action: Action, needs_project: bool, tip: &str) {
        let blocked = self.library
            && (action.is_for_the_sheet() || matches!(&action, Action::OpenView(v) if !v.works_in_library()));
        let enabled = (!needs_project || self.has) && !blocked;
        let tip = if blocked { "Es de una obra; lo abierto es una biblioteca" } else { tip };
        if ribbon_button(ui, &self.pal, glyph, label, enabled, tip).clicked() {
            self.queue.push(action);
        }
    }
    /// Botón pequeño (para columnas de tres).
    fn small(&mut self, ui: &mut egui::Ui, glyph: Icon, label: &str, action: Option<Action>, tip: &str) {
        let enabled = action.is_some() && self.has;
        let r = small_ribbon_button(ui, &self.pal, glyph, label, enabled, tip);
        crate::script::mark(ui.ctx(), format!("cinta.{label}"), r.rect);
        if r.clicked()
            && let Some(a) = action
        {
            self.queue.push(a);
        }
    }
    /// Botón que abre una vista (implementada o pendiente).
    fn view(&mut self, ui: &mut egui::Ui, glyph: Icon, label: &str, view: ViewId) {
        let info = view.info();
        let tip = if view.has_working_content() {
            format!("Abrir {}", info.title)
        } else {
            format!("Abrir {} (vista pendiente de {})", info.title, info.stage.code())
        };
        self.act(ui, glyph, label, Action::OpenView(view), view.needs_project(), &tip);
    }
    /// Botón de una función futura: visible pero deshabilitado.
    fn future(&mut self, ui: &mut egui::Ui, glyph: Icon, label: &str, stage: Stage, what: &str) {
        let _ = ribbon_button(ui, &self.pal, glyph, label, false, &pending_tooltip(stage, what));
    }
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let has = app.session.is_some();
    let kind = ViewKind::of(app.focused_view);
    let mem_id = egui::Id::unique("ribbon_memory");
    let mut mem = ui
        .ctx()
        .data_mut(|d| d.get_persisted::<RibbonMemory>(mem_id))
        .unwrap_or(RibbonMemory { page: Page::Home, had_project: false });
    // Al abrir una obra se muestra «Principal»; al cerrarla, «Inicio».
    if has != mem.had_project {
        mem.page = if has { Page::Principal } else { Page::Home };
        mem.had_project = has;
    }
    if !has && mem.page.contextual() {
        mem.page = Page::Home;
    }
    let collapsed = app.prefs.ribbon_collapsed;
    let mut menu_anchor = None;
    egui::Panel::top("ribbon")
        .frame(egui::Frame::new().fill(pal.ribbon_bg).inner_margin(egui::Margin {
            left: 6,
            right: 6,
            top: 2,
            bottom: 2,
        }))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                // «Proyecto»: botón con fondo de marca que abre el menú de la obra.
                let open = app.dialogs.project_menu;
                let r = ui.add(
                    egui::Button::new(RichText::new("Proyecto").size(12.5).strong().color(egui::Color32::WHITE))
                        .fill(if open { pal.brand.gamma_multiply(0.8) } else { pal.brand })
                        .corner_radius(2)
                        .min_size(egui::vec2(72.0, 22.0)),
                );
                crate::script::mark(ui.ctx(), "proyecto", r.rect);
                if r.clicked() {
                    app.queue.push(Action::ToggleProjectMenu);
                }
                menu_anchor = Some(r.rect.left_bottom());
                let mut pages = vec![Page::Home, Page::Reports, Page::View];
                if has {
                    pages.extend([Page::Principal, Page::Tools]);
                }
                for t in pages {
                    if t == Page::Principal {
                        ui.add_space(6.0);
                        ui.label(RichText::new(kind.menu_title()).size(10.5).color(pal.brand)).on_hover_text(
                            "Pestañas de la vista activa: cambian con la hoja o catálogo que esté al frente.",
                        );
                    }
                    let selected = t == mem.page && !collapsed;
                    let color = if selected {
                        pal.brand
                    } else if t.contextual() {
                        pal.brand.gamma_multiply(0.85)
                    } else {
                        pal.text
                    };
                    let text = RichText::new(t.label()).size(12.5).color(color);
                    let r = ui.add(
                        egui::Button::new(if selected { text.strong() } else { text })
                            .frame(false)
                            .min_size(egui::vec2(0.0, 22.0)),
                    );
                    if selected {
                        ui.painter().hline(r.rect.x_range(), r.rect.bottom(), egui::Stroke::new(2.0, pal.brand));
                    }
                    crate::script::mark(ui.ctx(), format!("cinta.{}", t.label()), r.rect);
                    if r.clicked() {
                        if collapsed {
                            app.prefs.ribbon_collapsed = false;
                        }
                        mem.page = t;
                    }
                    if r.double_clicked() {
                        app.queue.push(Action::ToggleRibbon);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let glyph = if collapsed { Icon::ChevronDown } else { Icon::ChevronUp };
                    if crate::widgets::tool_button(ui, &pal, glyph, true, "Contraer o expandir la cinta (Ctrl+F1)")
                        .clicked()
                    {
                        app.queue.push(Action::ToggleRibbon);
                    }
                });
            });
            if !app.prefs.ribbon_collapsed {
                ui.add_space(2.0);
                egui::ScrollArea::horizontal().id_salt("ribbon_scroll").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let wrap = app.prefs.wrap_rows;
                        let groups_only = app.views.budget.groups_only;
                        let library = app.session.as_ref().is_some_and(|s| s.is_library());
                        let mut c = Ctx { pal, has, library, queue: &mut app.queue };
                        match mem.page {
                            Page::Home => home(&mut c, ui),
                            Page::Reports => reports(&mut c, ui),
                            Page::View => view_page(&mut c, ui, kind),
                            Page::Principal => principal(&mut c, ui, kind, wrap, groups_only),
                            Page::Tools => tools(&mut c, ui, kind),
                        }
                    });
                });
            }
        });
    ui.ctx().data_mut(|d| d.insert_persisted(mem_id, mem));
    if app.dialogs.project_menu
        && let Some(anchor) = menu_anchor
    {
        project_menu(app, ui.ctx(), anchor);
    }
}

/// Menú Proyecto: comandos de la obra, en una columna con íconos.
fn project_menu(app: &mut NeoApp, ctx: &egui::Context, anchor: egui::Pos2) {
    let pal = app.palette;
    let has = app.session.is_some();
    let mut chosen: Option<Action> = None;
    let area = egui::Area::new(egui::Id::unique("project_menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(anchor + egui::vec2(0.0, 2.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(pal.surface).show(ui, |ui| {
                ui.set_width(290.0);
                let mut item = |ui: &mut egui::Ui, g: Icon, label: &str, keys: &str, a: Action, en: bool| {
                    if menu_item(ui, &pal, Some(g), label, keys, en) {
                        chosen = Some(a.clone());
                    }
                };
                item(ui, Icon::New, "Crear", "Ctrl+N", Action::NewProject, true);
                item(ui, Icon::Open, "Abrir", "Ctrl+O", Action::OpenProjectDialog, true);
                item(ui, Icon::Save, "Guardar", "Ctrl+S", Action::Save, has);
                item(ui, Icon::Close, "Cerrar", "", Action::CloseProject, has);
                ui.separator();
                item(ui, Icon::SaveAs, "Copiar proyecto", "Ctrl+Mayús+S", Action::SaveAs, has);
                ui.label(RichText::new("Respaldar y restaurar").size(11.0).color(pal.text_muted));
                item(ui, Icon::Backup, "    Respaldar", "", Action::Backup, has);
                item(ui, Icon::Restore, "    Restaurar", "", Action::Restore, true);
                item(ui, Icon::Delete, "Eliminar", "", Action::DeleteProjectFile, true);
                ui.separator();
                menu_future(ui, &pal, Some(Icon::Lock), "Proteger", Stage::M1_9, "Proteger la obra con contraseña");
                menu_future(ui, &pal, Some(Icon::People), "Usuarios y permisos", Stage::M2, "Permisos por usuario");
                ui.separator();
                menu_future(ui, &pal, Some(Icon::Import), "Importar", Stage::M1_9, "Importar de Excel u otras obras");
                menu_future(ui, &pal, Some(Icon::Excel), "Exportar", Stage::M1_8, "Exportar a Excel, PDF o Word");
                menu_future(ui, &pal, Some(Icon::Print), "Imprimir", Stage::M1_8, "Vista preliminar e impresión");
                ui.separator();
                item(ui, Icon::Settings, "Configuración general", "", Action::GeneralSettings, true);
                item(ui, Icon::Project, PROJECT_PARAMS, "Ctrl+P", Action::ProjectParams, has);
                item(ui, Icon::Table, "Obra de demostración", "", Action::OpenDemo, true);
                ui.separator();
                item(ui, Icon::Help, "Mostrar ayuda", "F1", Action::Shortcuts, true);
                item(ui, Icon::Info, "Acerca de", "", Action::About, true);
                item(ui, Icon::Exit, "Salir", "Alt+F4", Action::Exit, true);
            });
        });
    let clicked_outside = ctx.input(|i| i.pointer.any_pressed())
        && !area.response.contains_pointer()
        && ctx.pointer_interact_pos().is_some_and(|p| p.y > anchor.y || p.x > anchor.x + 300.0);
    if chosen.is_some() || clicked_outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.dialogs.project_menu = false;
    }
    if let Some(a) = chosen {
        app.queue.push(a);
    }
}

fn home(c: &mut Ctx<'_>, ui: &mut egui::Ui) {
    let pal = c.pal;
    ribbon_group(ui, &pal, "Proyecto", |ui| {
        c.act(ui, Icon::Open, "Abrir", Action::OpenProjectDialog, false, "Abrir una obra (Ctrl+O)");
        c.act(ui, Icon::New, "Crear", Action::NewProject, false, "Crear una obra nueva (Ctrl+N)");
        c.act(ui, Icon::Save, "Guardar", Action::Save, true, "Guardar la obra (Ctrl+S)");
        c.act(ui, Icon::Close, "Cerrar", Action::CloseProject, true, "Cerrar la obra");
    });
    ribbon_group(ui, &pal, "Herramientas", |ui| {
        c.act(
            ui,
            Icon::SaveAs,
            "Copiar\nproyecto",
            Action::SaveAs,
            true,
            "Guardar una copia con otro nombre (Ctrl+Mayús+S)",
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            c.small(
                ui,
                Icon::Backup,
                "Respaldar",
                Some(Action::Backup),
                "Copiar la última versión guardada a un respaldo",
            );
            let had = c.has;
            c.has = true;
            c.small(ui, Icon::Restore, "Restaurar", Some(Action::Restore), "Restaurar un respaldo como obra nueva");
            c.has = had;
            c.small(
                ui,
                Icon::Import,
                "Importar",
                None,
                &pending_tooltip(Stage::M1_9, "Importar de Excel u otras obras"),
            );
        });
        c.view(ui, Icon::Folder, "Obras en\ncarpeta", ViewId::ProjectLibrary);
    });
    ribbon_group(ui, &pal, "Sistema", |ui| {
        c.act(
            ui,
            Icon::Settings,
            "Configuración\ngeneral",
            Action::GeneralSettings,
            false,
            "Preferencias de la aplicación",
        );
        c.act(
            ui,
            Icon::Table,
            "Obra de\nejemplo",
            Action::OpenDemo,
            false,
            "Abrir la obra de demostración (datos ficticios)",
        );
    });
    ribbon_group(ui, &pal, "Configuración del proyecto", |ui| {
        c.act(
            ui,
            Icon::Project,
            "Parámetros\ndel proyecto",
            Action::ProjectParams,
            true,
            "Datos, configuración y firmas de la obra (Ctrl+P)",
        );
        c.view(ui, Icon::Percent, "Pie de precios\nunitarios", ViewId::PriceFooter);
    });
}

fn reports(c: &mut Ctx<'_>, ui: &mut egui::Ui) {
    let pal = c.pal;
    ribbon_group(ui, &pal, "Informes", |ui| {
        c.view(ui, Icon::Report, "Explorador", ViewId::ReportViewer);
        c.future(ui, Icon::Print, "Vista\nprevia", Stage::M1_8, "Vista preliminar e impresión");
        c.future(ui, Icon::Pdf, "PDF", Stage::M1_8, "Exportar a PDF (Typst)");
        c.future(ui, Icon::Excel, "Excel", Stage::M1_8, "Exportar a Excel");
        c.future(ui, Icon::Word, "Word", Stage::M1_8, "Exportar a Word");
    });
}

fn view_page(c: &mut Ctx<'_>, ui: &mut egui::Ui, kind: ViewKind) {
    let pal = c.pal;
    ribbon_group(ui, &pal, "Paneles", |ui| {
        c.act(
            ui,
            Icon::PanelLeft,
            "Explorador\nde vistas",
            Action::ToggleExplorer,
            false,
            "Mostrar u ocultar el explorador (F7)",
        );
        c.act(
            ui,
            Icon::PanelBottom,
            "Panel\ninferior",
            Action::ToggleContext,
            true,
            "Mostrar u ocultar el panel inferior (F8)",
        );
        c.act(
            ui,
            Icon::Restore,
            "Restablecer",
            Action::ResetLayout,
            false,
            "Restablecer la distribución de paneles y pestañas",
        );
    });
    ribbon_group(ui, &pal, "Apariencia", |ui| {
        c.act(ui, Icon::Theme, "Tema", Action::ToggleTheme, false, "Tema claro u oscuro");
        // En una lista de recursos se configuran las suyas; en lo demás, las de la hoja (F-25).
        let tip = if kind == ViewKind::Catalog { "Columnas de esta lista" } else { "Columnas visibles de la hoja" };
        c.act(ui, Icon::Columns, "Columnas", Action::ConfigureColumns, true, tip);
    });
    ribbon_group(ui, &pal, "Ayuda", |ui| {
        c.act(ui, Icon::Messages, "Mensajes", Action::ShowMessages, false, "Bitácora de la sesión");
        c.act(ui, Icon::Keyboard, "Atajos", Action::Shortcuts, false, "Lista de atajos de teclado (F1)");
        c.act(ui, Icon::Info, "Acerca\nde", Action::About, false, "Versión, licencia y criterios de sala limpia");
    });
}

fn clipboard(c: &mut Ctx<'_>, ui: &mut egui::Ui, budget: bool) {
    let pal = c.pal;
    ribbon_group(ui, &pal, "Portapapeles", |ui| {
        if budget {
            c.act(ui, Icon::Copy, "Copiar", Action::Copy, true, "Copiar la selección como texto tabulado (Ctrl+C)");
            c.act(
                ui,
                Icon::Table,
                "Copiar con\nencabezados",
                Action::CopyWithHeaders,
                true,
                "Copiar la selección con encabezados",
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                c.small(ui, Icon::Cut, "Cortar", Some(Action::Cut), "Cortar renglones para moverlos al pegar (Ctrl+X)");
                c.small(ui, Icon::Paste, "Pegar", Some(Action::Paste), "Pegar renglones desde Excel (Ctrl+V)");
                c.small(
                    ui,
                    Icon::Import,
                    "Pegar con asistente",
                    Some(Action::PasteWizard),
                    "Pegar indicando qué es cada columna del texto copiado",
                );
                c.small(ui, Icon::Check, "Seleccionar todo", Some(Action::SelectAll), "Seleccionar todo (Ctrl+A)");
            });
        } else {
            c.act(ui, Icon::Copy, "Copiar", Action::Copy, true, "Copiar los recursos seleccionados (Ctrl+C)");
            let tip = "Copiar los recursos seleccionados con los títulos de las columnas";
            c.act(ui, Icon::Table, "Copiar con\nencabezados", Action::CopyWithHeaders, true, tip);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                // En OPUS también está apagado en los catálogos (manual, pág. 60).
                c.small(ui, Icon::Cut, "Cortar", None, "Los recursos no se cortan: se copian o se eliminan");
                c.small(ui, Icon::Paste, "Pegar", Some(Action::Paste), "Pegar desde Excel, con vista previa (Ctrl+V)");
            });
        }
    });
}

fn principal(c: &mut Ctx<'_>, ui: &mut egui::Ui, kind: ViewKind, wrap: bool, groups_only: bool) {
    let pal = c.pal;
    match kind {
        ViewKind::Budget | ViewKind::Other => {
            ribbon_group(ui, &pal, "Ver", |ui| {
                c.view(ui, Icon::Gantt, "Programación", ViewId::Gantt);
                let tip = if wrap { "Conceptos en un renglón" } else { "Conceptos en dos renglones" };
                c.act(ui, Icon::Wrap, "Ajustar renglones\na textos", Action::ToggleWrapRows, true, tip);
            });
            clipboard(c, ui, true);
            ribbon_group(ui, &pal, "Editar", |ui| {
                // «Agregar elemento» despliega sus variantes.
                let add = ribbon_button(
                    ui,
                    &pal,
                    Icon::AddGroup,
                    "Agregar\nelemento",
                    c.has,
                    "Agregar un concepto o un agrupador",
                );
                egui::Popup::menu(&add).show(|ui| {
                    ui.set_min_width(300.0);
                    if menu_item(ui, &pal, Some(Icon::AddRow), "Concepto", "Insert", c.has) {
                        c.queue.push(Action::InsertConcept);
                    }
                    if menu_item(ui, &pal, Some(Icon::AddGroup), "Agrupador", "Ctrl+Mayús+A", c.has) {
                        c.queue.push(Action::InsertGroup);
                    }
                    if menu_item(ui, &pal, Some(Icon::Indent), "Agrupador en siguiente nivel", "Ctrl+Mayús+G", c.has) {
                        c.queue.push(Action::InsertGroupChild);
                    }
                });
                c.act(ui, Icon::Pencil, "Modificar", Action::EditActive, true, "Editar el renglón activo (F2)");
                c.act(
                    ui,
                    Icon::Matrix,
                    "Desglosar",
                    Action::ShowBreakdown,
                    true,
                    "Desglose del concepto en el panel inferior (Mayús+F2)",
                );
                c.act(
                    ui,
                    Icon::Matrix,
                    "Desglosar en\npestaña nueva",
                    Action::BreakdownTab,
                    true,
                    "Abrir el desglose del renglón activo en su propia pestaña (Ctrl+Mayús+F2)",
                );
                c.act(ui, Icon::Delete, "Eliminar", Action::Delete, true, "Eliminar la selección (Supr)");
                c.act(ui, Icon::Undo, "Deshacer", Action::Undo, true, "Deshacer el último cambio (Ctrl+Z)");
            });
            ribbon_group(ui, &pal, "Estructura", |ui| {
                egui::Grid::new("rb_struct").num_columns(2).spacing([2.0, 2.0]).show(ui, |ui| {
                    for (i, (g, a, tip)) in [
                        (Icon::Up, Action::MoveUp, "Subir renglón (Alt+flecha arriba)"),
                        (Icon::Indent, Action::Indent, "Sangrar: dentro del agrupador anterior (Alt+flecha derecha)"),
                        (Icon::Down, Action::MoveDown, "Bajar renglón (Alt+flecha abajo)"),
                        (Icon::Outdent, Action::Outdent, "Desangrar: sacar del agrupador (Alt+flecha izquierda)"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if crate::widgets::tool_button(ui, &pal, g, c.has, tip).clicked() {
                            c.queue.push(a);
                        }
                        if i % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
            });
            ribbon_group(ui, &pal, "Edición masiva", |ui| {
                c.act(
                    ui,
                    Icon::AddGroup,
                    "Agrupar",
                    Action::GroupSelection,
                    true,
                    "Poner la selección dentro de un agrupador nuevo (Ctrl+Mayús+J)",
                );
                c.act(
                    ui,
                    Icon::Percent,
                    "Por\nporcentaje",
                    Action::MassEdit,
                    true,
                    "Cambiar cantidades o precios en %",
                );
                c.act(ui, Icon::Levels, "Numerar\nclaves", Action::Renumber, true, "Numerar o renumerar las claves");
            });
            ribbon_group(ui, &pal, "Buscar", |ui| {
                c.act(
                    ui,
                    Icon::Search,
                    "En catálogos",
                    Action::FocusSearch,
                    false,
                    "Buscar en presupuesto y catálogos (F5 o Ctrl+F)",
                );
                c.act(
                    ui,
                    Icon::Pencil,
                    "Buscar y\nreemplazar",
                    Action::FindReplace,
                    true,
                    "Buscar y reemplazar texto en claves, descripciones, unidades y notas (Ctrl+H)",
                );
            });
            ribbon_group(ui, &pal, "Desplegar", |ui| {
                c.act(
                    ui,
                    Icon::Collapse,
                    "Primer\nnivel",
                    Action::ShowLevel(1),
                    true,
                    "Mostrar solo los agrupadores principales",
                );
                let tip = if groups_only {
                    "Volver a mostrar los conceptos"
                } else {
                    "Ocultar los conceptos y ver solo agrupadores"
                };
                c.act(ui, Icon::Levels, "Resumen de\nagrupadores", Action::GroupsSummary, true, tip);
                c.act(ui, Icon::Expand, "Todo", Action::ExpandAll, true, "Expandir todos los agrupadores");
                let lvl =
                    ribbon_button(ui, &pal, Icon::Levels, "Nivel", c.has, "Mostrar agrupadores hasta el nivel elegido");
                egui::Popup::menu(&lvl).show(|ui| {
                    for n in 1..=4 {
                        if menu_item(ui, &pal, Some(Icon::Levels), &format!("Hasta el nivel {n}"), "", c.has) {
                            c.queue.push(Action::ShowLevel(n));
                        }
                    }
                    if menu_item(ui, &pal, Some(Icon::Collapse), "Contraer todo", "", c.has) {
                        c.queue.push(Action::CollapseAll);
                    }
                });
            });
            ribbon_group(ui, &pal, "Filtrar", |ui| {
                c.act(ui, Icon::Filter, "Global", Action::FocusFilter, true, "Filtrar todos los renglones por texto");
                c.act(
                    ui,
                    Icon::Filter,
                    "Por columna",
                    Action::FilterColumn(None),
                    true,
                    "Filtrar por el valor de una columna; los filtros se combinan",
                );
                c.act(
                    ui,
                    Icon::Close,
                    "Quitar\nfiltros",
                    Action::ClearColumnFilters,
                    true,
                    "Quitar los filtros por columna",
                );
            });
            ribbon_group(ui, &pal, "Hoja", |ui| {
                c.act(
                    ui,
                    Icon::Columns,
                    "Columnas",
                    Action::ConfigureColumns,
                    true,
                    "Orden, anchos y estilos por nivel",
                );
                c.view(ui, Icon::Formula, "Campos", ViewId::CustomFields);
                c.view(ui, Icon::Report, "Versiones", ViewId::BudgetVersions);
            });
            ribbon_group(ui, &pal, "Cálculo", |ui| {
                c.act(
                    ui,
                    Icon::Refresh,
                    "Recalcular",
                    Action::Recalculate,
                    true,
                    "Recalcular importes y revisar observaciones (F9)",
                );
                c.act(ui, Icon::Warning, "Auditoría", Action::ShowValidation, true, "Observaciones del presupuesto");
            });
        }
        ViewKind::Catalog => {
            clipboard(c, ui, false);
            ribbon_group(ui, &pal, "Editar", |ui| {
                c.act(ui, Icon::AddRow, "Agregar", Action::AddResource, true, "Agregar un recurso (Insert)");
                c.act(ui, Icon::Pencil, "Modificar", Action::EditResource, true, "Ficha del recurso (Mayús+F2)");
                let tip = "Eliminar, o desactivar si tiene historial, cotizaciones o adjuntos (Supr)";
                c.act(ui, Icon::Delete, "Eliminar", Action::RemoveResources, true, tip);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let tip = "Desactivar la selección, o reactivarla si está inactiva (Ctrl+Mayús+D)";
                    c.small(ui, Icon::Check, "Activo / inactivo", Some(Action::ToggleResourceActive), tip);
                    let tip = "Pasar el recurso a otra naturaleza, si no tiene información relacionada";
                    c.small(ui, Icon::Refresh, "Convertir a…", Some(Action::ConvertResource), tip);
                    let tip = "Familia y subfamilia de los recursos seleccionados (Ctrl+Mayús+F)";
                    c.small(ui, Icon::Family, "Cambiar familia", Some(Action::ChangeFamily), tip);
                });
            });
            ribbon_group(ui, &pal, "Buscar", |ui| {
                c.act(
                    ui,
                    Icon::Search,
                    "En catálogos",
                    Action::SearchResources,
                    true,
                    "Buscar recursos en la biblioteca, en otras obras y en la obra, y copiarlos aquí (F5)",
                );
            });
            ribbon_group(ui, &pal, "Biblioteca", |ui| {
                c.view(ui, Icon::Library, "Biblioteca", ViewId::ReferenceLibrary);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let all = Action::CompareWithLibrary { selected: false };
                    let tip =
                        "Ver qué cambió en la biblioteca en los recursos que se copiaron de ella, y tomar lo que elija";
                    c.small(ui, Icon::Refresh, "Actualizar desde ella", Some(all), tip);
                    let tip = "Enviar a la biblioteca los recursos seleccionados";
                    c.small(ui, Icon::Check, "Enviar a ella", Some(Action::SendToLibrary), tip);
                });
            });
            ribbon_group(ui, &pal, "Filtrar", |ui| {
                let tip = "Condiciones sobre las columnas de la lista";
                c.act(ui, Icon::Filter, "Por columna", Action::FilterResources(None), true, tip);
            });
            ribbon_group(ui, &pal, "Lista", |ui| {
                c.act(ui, Icon::Columns, "Columnas", Action::ConfigureColumns, true, "Orden, visibilidad y anchos");
            });
            ribbon_group(ui, &pal, "Herramientas", |ui| {
                c.act(
                    ui,
                    Icon::Matrix,
                    "Matrices donde\nse usa",
                    Action::ToggleUsagePanel,
                    true,
                    "Mostrar u ocultar las matrices que usan el recurso seleccionado",
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let add = Action::Documents(None, crate::views::documents::Ask::Add);
                    let tip = "Agregarle documentos al recurso seleccionado (Ctrl+Mayús+J)";
                    c.small(ui, Icon::Paperclip, "Adjuntar…", Some(add), tip);
                    let tip = "Mostrar u ocultar los documentos del recurso seleccionado";
                    c.small(ui, Icon::Folder, "Documentos", Some(Action::ToggleDocumentsPanel), tip);
                });
                c.view(ui, Icon::Family, "Familias", ViewId::Families);
                c.view(ui, Icon::Formula, "Fórmulas\nde costo", ViewId::CostFormulas);
                c.view(ui, Icon::Equal, "Duplicados\nposibles", ViewId::Duplicates);
                // Una biblioteca no tiene hoja con qué comparar (RN‑47).
                let tip = if c.library {
                    "Depurar quita lo que no se usa en una obra; aquí está abierta una biblioteca"
                } else {
                    "Quitar los recursos que no se usan en la obra; usted marca cuáles"
                };
                c.act(ui, Icon::Broom, "Depurar", Action::Purge, !c.library, tip);
                let tip = "Juntar en un solo recurso los que son el mismo, eligiendo cuál se conserva";
                c.act(ui, Icon::Equal, "Homologar\nclaves", Action::Homologate, true, tip);
            });
            purchases(c, ui);
        }
        ViewKind::Purchasing => {
            purchases(c, ui);
            ribbon_group(ui, &pal, "Editar", |ui| {
                c.act(ui, Icon::Undo, "Deshacer", Action::Undo, true, "Deshacer el último cambio (Ctrl+Z)");
                c.act(ui, Icon::Redo, "Rehacer", Action::Redo, true, "Rehacer (Ctrl+Y)");
            });
            ribbon_group(ui, &pal, "Recursos", |ui| {
                c.view(ui, Icon::Family, "Todos los\nrecursos", ViewId::AllResources);
                let tip = "Buscar recursos en la biblioteca, en otras obras y en la obra";
                c.act(ui, Icon::Search, "En catálogos", Action::SearchResources, true, tip);
            });
        }
        ViewKind::Explosion => {
            ribbon_group(ui, &pal, "Explosión", |ui| {
                c.act(
                    ui,
                    Icon::Settings,
                    "Opciones",
                    Action::ExplosionOptions,
                    true,
                    "Qué insumos y hasta qué nivel explotar",
                );
                c.view(ui, Icon::Supply, "Programa de\nsuministros", ViewId::SupplyProgram);
            });
            ribbon_group(ui, &pal, "Buscar", |ui| {
                c.act(
                    ui,
                    Icon::Search,
                    "En catálogos",
                    Action::FocusSearch,
                    false,
                    "Buscar en presupuesto y catálogos (F5)",
                );
            });
        }
        ViewKind::Analysis => {
            ribbon_group(ui, &pal, "Análisis", |ui| {
                c.act(ui, Icon::Refresh, "Recalcular", Action::Recalculate, true, "Recalcular importes (F9)");
                c.view(ui, Icon::Table, "Hoja de\npresupuesto", ViewId::BudgetSheet);
            });
        }
    }
}

/// Proveedores, cotizaciones y comparativo.
fn purchases(c: &mut Ctx<'_>, ui: &mut egui::Ui) {
    let pal = c.pal;
    ribbon_group(ui, &pal, "Compras", |ui| {
        c.view(ui, Icon::Truck, "Proveedores", ViewId::Suppliers);
        c.view(ui, Icon::Report, "Cotizaciones", ViewId::Quotes);
        let tip = "Comparar lo cotizado para los recursos seleccionados, o para todos los que tienen cotización";
        let ask = Action::Purchasing(crate::views::purchasing::Ask::Compare);
        c.act(ui, Icon::Balance, "Comparativo", ask, true, tip);
    });
}

fn tools(c: &mut Ctx<'_>, ui: &mut egui::Ui, _kind: ViewKind) {
    let pal = c.pal;
    ribbon_group(ui, &pal, "Insumos", |ui| {
        for (k, g) in [
            (ResourceKind::Material, Icon::Brick),
            (ResourceKind::Labor, Icon::People),
            (ResourceKind::Equipment, Icon::Machine),
            (ResourceKind::Auxiliary, Icon::Flask),
        ] {
            c.view(ui, g, k.catalog_label(), ViewId::Catalog(k));
        }
        c.view(ui, Icon::Library, "Biblioteca", ViewId::ReferenceLibrary);
        c.view(ui, Icon::Chart, "Explosión", ViewId::ResourceExplosion);
    });
    ribbon_group(ui, &pal, "Análisis", |ui| {
        c.view(ui, Icon::Table, "Análisis de\npresupuesto", ViewId::BudgetAnalysis);
        c.view(ui, Icon::Matrix, "Matriz", ViewId::MatrixEditor);
        c.future(ui, Icon::Basic, "Básicos", Stage::M1_3, "Matrices básicas reutilizables y anidadas");
        c.view(ui, Icon::People, "Salario\nreal", ViewId::LaborFactor);
        c.view(ui, Icon::Machine, "Costo\nhorario", ViewId::HourlyCost);
    });
    ribbon_group(ui, &pal, "Programación", |ui| {
        c.view(ui, Icon::Calendar, "Calendario", ViewId::Calendar);
        c.view(ui, Icon::Gantt, "Gantt", ViewId::Gantt);
        c.future(ui, Icon::CriticalPath, "Ruta\ncrítica", Stage::M1_7, "Calcular y resaltar la ruta crítica");
    });
    ribbon_group(ui, &pal, "Sobrecostos", |ui| {
        c.view(ui, Icon::Building, "Indirectos", ViewId::Indirects);
        c.view(ui, Icon::Bank, "Financia-\nmiento", ViewId::Financing);
        c.view(ui, Icon::Growth, "Utilidad", ViewId::Profit);
        c.view(ui, Icon::Check, "Resumen", ViewId::OverheadSummary);
    });
    ribbon_group(ui, &pal, "Productividad", |ui| {
        c.view(ui, Icon::Parametric, "Paramé-\ntricas", ViewId::ParametricMatrices);
        c.view(ui, Icon::Ruler, "Generadores", ViewId::QuantityTakeoff);
        c.view(ui, Icon::Currency, "Dos\nmonedas", ViewId::TwoCurrencies);
        c.view(ui, Icon::Refresh, "Actualizar\nprecios", ViewId::PriceUpdate);
        c.view(ui, Icon::Formula, "Campos", ViewId::CustomFields);
        c.act(ui, Icon::Percent, "Edición\nmasiva", Action::MassEdit, true, "Cambiar cantidades o precios en %");
        c.view(ui, Icon::Folder, "Obras en\ncarpeta", ViewId::ProjectLibrary);
    });
}
