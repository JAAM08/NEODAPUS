//! Cinta de tareas: pestañas por tarea y grupos de botones.
//!
//! Regla: un botón habilitado siempre hace lo que anuncia. Los botones de
//! etapas futuras se muestran deshabilitados con la etapa en su ayuda; los que
//! abren una vista pendiente la abren y ésta lo declara.

use egui::RichText;
use neodapus_app::{RibbonTab, Stage, ViewId};
use neodapus_domain::ResourceKind;
use serde::{Deserialize, Serialize};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::Icon;
use crate::theme::Palette;
use crate::widgets::{pending_tooltip, ribbon_button, ribbon_group};

/// Pestaña activa de la cinta (se guarda en la memoria de egui).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ActiveTab(RibbonTab);

struct Ctx<'a> {
    pal: Palette,
    has: bool,
    queue: &'a mut Vec<Action>,
}

impl Ctx<'_> {
    /// Botón que ejecuta una acción real.
    fn act(&mut self, ui: &mut egui::Ui, glyph: Icon, label: &str, action: Action, needs_project: bool, tip: &str) {
        let enabled = !needs_project || self.has;
        if ribbon_button(ui, &self.pal, glyph, label, enabled, tip).clicked() {
            self.queue.push(action);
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
    let tab_id = egui::Id::unique("ribbon_tab");
    let mut active =
        ui.ctx().data_mut(|d| d.get_persisted::<ActiveTab>(tab_id)).map(|t| t.0).unwrap_or(RibbonTab::Budget);
    let collapsed = app.prefs.ribbon_collapsed;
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
                for t in RibbonTab::ALL {
                    let selected = t == active && !collapsed;
                    let text = RichText::new(t.label()).size(12.5).color(if selected { pal.brand } else { pal.text });
                    let r = ui.add(
                        egui::Button::new(if selected { text.strong() } else { text })
                            .frame(false)
                            .min_size(egui::vec2(0.0, 22.0)),
                    );
                    if selected {
                        let rect = r.rect;
                        ui.painter().hline(rect.x_range(), rect.bottom(), egui::Stroke::new(2.0, pal.brand));
                    }
                    if r.clicked() {
                        if collapsed {
                            app.prefs.ribbon_collapsed = false;
                        }
                        active = t;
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
                        let mut c = Ctx { pal, has: app.session.is_some(), queue: &mut app.queue };
                        groups(&mut c, ui, active);
                    });
                });
            }
        });
    ui.ctx().data_mut(|d| d.insert_persisted(tab_id, ActiveTab(active)));
}

fn groups(c: &mut Ctx<'_>, ui: &mut egui::Ui, tab: RibbonTab) {
    let pal = c.pal;
    match tab {
        RibbonTab::Project => {
            ribbon_group(ui, &pal, "Obra", |ui| {
                c.act(ui, Icon::New, "Nueva", Action::NewProject, false, "Crear una obra nueva (Ctrl+N)");
                c.act(ui, Icon::Open, "Abrir", Action::OpenProjectDialog, false, "Abrir un archivo de obra (Ctrl+O)");
                c.act(ui, Icon::Save, "Guardar", Action::Save, true, "Guardar la obra (Ctrl+S)");
                c.act(
                    ui,
                    Icon::SaveAs,
                    "Guardar\ncomo",
                    Action::SaveAs,
                    true,
                    "Guardar en otro archivo; sirve para duplicar la obra (Ctrl+Mayús+S)",
                );
                c.act(ui, Icon::Close, "Cerrar", Action::CloseProject, true, "Cerrar la obra");
            });
            ribbon_group(ui, &pal, "Configuración", |ui| {
                c.act(
                    ui,
                    Icon::Settings,
                    "Datos de\nla obra",
                    Action::ProjectParams,
                    true,
                    "Datos generales, cliente, concursante, licitación, contrato, finanzas y redondeo (Ctrl+P)",
                );
                c.future(ui, Icon::Percent, "Pie de\nPU", Stage::M1_6, "Pie de precios unitarios");
            });
            ribbon_group(ui, &pal, "Respaldos", |ui| {
                c.act(
                    ui,
                    Icon::Backup,
                    "Respaldar",
                    Action::Backup,
                    true,
                    "Copiar la última versión guardada a un archivo de respaldo",
                );
                c.act(ui, Icon::Refresh, "Restaurar", Action::Restore, false, "Restaurar un respaldo como obra nueva");
            });
            ribbon_group(ui, &pal, "Demostración", |ui| {
                c.act(
                    ui,
                    Icon::Table,
                    "Obra de\nejemplo",
                    Action::OpenDemo,
                    false,
                    "Abrir la obra de demostración (datos ficticios)",
                );
            });
        }
        RibbonTab::Budget => {
            ribbon_group(ui, &pal, "Portapapeles", |ui| {
                c.act(ui, Icon::Copy, "Copiar", Action::Copy, true, "Copiar la selección como texto tabulado (Ctrl+C)");
                c.act(
                    ui,
                    Icon::Table,
                    "Copiar con\nencabezados",
                    Action::CopyWithHeaders,
                    true,
                    "Copiar la selección con el renglón de encabezados",
                );
                c.future(ui, Icon::Delete, "Cortar", Stage::M1_1, "Cortar y pegar renglones dentro de la hoja");
                c.act(
                    ui,
                    Icon::Paste,
                    "Pegar",
                    Action::Paste,
                    true,
                    "Pegar renglones desde Excel: Clave, Descripción, Unidad, Cantidad, P. unitario (Ctrl+V)",
                );
                c.act(
                    ui,
                    Icon::Check,
                    "Seleccionar\ntodo",
                    Action::SelectAll,
                    true,
                    "Seleccionar todos los renglones visibles (Ctrl+A)",
                );
            });
            ribbon_group(ui, &pal, "Editar", |ui| {
                c.act(
                    ui,
                    Icon::AddGroup,
                    "Agrupador",
                    Action::InsertGroup,
                    true,
                    "Agregar capítulo/partida después del renglón activo (Ctrl+G)",
                );
                c.act(ui, Icon::AddRow, "Concepto", Action::InsertConcept, true, "Agregar concepto (Insert)");
                c.act(
                    ui,
                    Icon::Matrix,
                    "Desglosar",
                    Action::ShowBreakdown,
                    true,
                    "Mostrar el desglose del concepto activo en el panel inferior",
                );
                c.act(ui, Icon::Pencil, "Modificar", Action::EditActive, true, "Editar el renglón activo (F2)");
                c.act(ui, Icon::Delete, "Eliminar", Action::Delete, true, "Eliminar la selección (Supr)");
                c.act(ui, Icon::Undo, "Deshacer", Action::Undo, true, "Deshacer el último cambio (Ctrl+Z)");
            });
            ribbon_group(ui, &pal, "Buscar", |ui| {
                c.act(
                    ui,
                    Icon::Search,
                    "En la obra",
                    Action::FocusSearch,
                    false,
                    "Buscar en presupuesto y catálogos (Ctrl+F)",
                );
                c.act(ui, Icon::Columns, "En vista", Action::FocusFilter, true, "Filtrar la hoja por texto");
            });
            ribbon_group(ui, &pal, "Filtrar", |ui| {
                c.future(ui, Icon::Columns, "Por\ncolumna", Stage::M1_1, "Filtrar por el valor de una columna");
                c.future(ui, Icon::Formula, "Editor", Stage::M1_1, "Filtros combinados con condiciones");
            });
            ribbon_group(ui, &pal, "Estructura", |ui| {
                c.act(ui, Icon::Up, "Arriba", Action::MoveUp, true, "Subir renglón (Alt+↑)");
                c.act(ui, Icon::Down, "Abajo", Action::MoveDown, true, "Bajar renglón (Alt+↓)");
                c.act(ui, Icon::Indent, "Sangrar", Action::Indent, true, "Mover dentro del agrupador anterior (Alt+→)");
                c.act(ui, Icon::Outdent, "Desangrar", Action::Outdent, true, "Sacar del agrupador (Alt+←)");
                c.act(ui, Icon::Expand, "Expandir", Action::ExpandAll, true, "Expandir todos los agrupadores");
                c.act(ui, Icon::Collapse, "Contraer", Action::CollapseAll, true, "Contraer todos los agrupadores");
            });
            ribbon_group(ui, &pal, "Cálculo", |ui| {
                c.act(
                    ui,
                    Icon::Refresh,
                    "Recalcular",
                    Action::Recalculate,
                    true,
                    "Recalcular importes y revisar observaciones",
                );
                c.act(ui, Icon::Warning, "Validar", Action::ShowValidation, true, "Ver observaciones del presupuesto");
                c.act(ui, Icon::Columns, "Columnas", Action::ConfigureColumns, true, "Elegir columnas visibles");
            });
            ribbon_group(ui, &pal, "Análisis", |ui| {
                c.future(ui, Icon::Ruler, "Generador", Stage::M1_9, "Números generadores del concepto");
                c.future(
                    ui,
                    Icon::Percent,
                    "Edición\nmasiva",
                    Stage::M1_1,
                    "Cambiar cantidades o precios de varios renglones a la vez",
                );
            });
        }
        RibbonTab::Resources => {
            ribbon_group(ui, &pal, "Catálogos", |ui| {
                for (k, g) in [
                    (ResourceKind::Material, Icon::Brick),
                    (ResourceKind::Labor, Icon::People),
                    (ResourceKind::Tool, Icon::Wrench),
                    (ResourceKind::Equipment, Icon::Machine),
                    (ResourceKind::Auxiliary, Icon::Flask),
                    (ResourceKind::Matrix, Icon::Matrix),
                    (ResourceKind::Freight, Icon::Truck),
                    (ResourceKind::Subcontract, Icon::Hammer),
                ] {
                    c.view(ui, g, k.catalog_label(), ViewId::Catalog(k));
                }
            });
            ribbon_group(ui, &pal, "Herramientas", |ui| {
                c.view(ui, Icon::Family, "Familias", ViewId::Families);
                c.future(ui, Icon::Broom, "Depurar", Stage::M1_2, "Eliminar recursos sin uso");
                c.future(ui, Icon::Equal, "Homologar", Stage::M1_2, "Homologar claves repetidas");
                c.view(ui, Icon::Chart, "Explosión", ViewId::ResourceExplosion);
            });
        }
        RibbonTab::Analysis => {
            ribbon_group(ui, &pal, "Precio unitario", |ui| {
                c.view(ui, Icon::Matrix, "Matriz", ViewId::MatrixEditor);
                c.future(ui, Icon::Basic, "Básicos", Stage::M1_3, "Matrices básicas reutilizables y anidadas");
            });
            ribbon_group(ui, &pal, "Mano de obra", |ui| {
                c.view(ui, Icon::People, "Salario\nreal", ViewId::LaborFactor);
                c.view(ui, Icon::Worker, "Cuadrillas", ViewId::Crews);
            });
            ribbon_group(ui, &pal, "Maquinaria", |ui| {
                c.view(ui, Icon::Machine, "Costo\nhorario", ViewId::HourlyCost);
            });
        }
        RibbonTab::Scheduling => {
            ribbon_group(ui, &pal, "Programa", |ui| {
                c.view(ui, Icon::Calendar, "Calendario", ViewId::Calendar);
                c.view(ui, Icon::Gantt, "Gantt", ViewId::Gantt);
                c.view(ui, Icon::Supply, "Suministros", ViewId::SupplyProgram);
                c.future(ui, Icon::CriticalPath, "Ruta\ncrítica", Stage::M1_7, "Calcular y resaltar la ruta crítica");
            });
        }
        RibbonTab::Overhead => {
            ribbon_group(ui, &pal, "Sobrecostos", |ui| {
                c.view(ui, Icon::Percent, "Pie de\nPU", ViewId::PriceFooter);
                c.view(ui, Icon::Building, "Indirectos", ViewId::Indirects);
                c.view(ui, Icon::Bank, "Financia-\nmiento", ViewId::Financing);
                c.view(ui, Icon::Growth, "Utilidad", ViewId::Profit);
                c.view(ui, Icon::Balance, "Cargos\nadicionales", ViewId::AdditionalCharges);
                c.view(ui, Icon::Check, "Resumen", ViewId::OverheadSummary);
            });
        }
        RibbonTab::Reports => {
            ribbon_group(ui, &pal, "Informes", |ui| {
                c.view(ui, Icon::Report, "Explorador", ViewId::ReportViewer);
                c.future(ui, Icon::Print, "Vista\nprevia", Stage::M1_8, "Vista preliminar e impresión");
                c.future(ui, Icon::Pdf, "PDF", Stage::M1_8, "Exportar a PDF (Typst)");
                c.future(ui, Icon::Excel, "Excel", Stage::M1_8, "Exportar a Excel");
                c.future(ui, Icon::Word, "Word", Stage::M1_8, "Exportar a Word");
            });
        }
        RibbonTab::Tools => {
            ribbon_group(ui, &pal, "Productividad", |ui| {
                c.view(ui, Icon::Parametric, "Paramé-\ntricas", ViewId::ParametricMatrices);
                c.view(ui, Icon::Ruler, "Generadores", ViewId::QuantityTakeoff);
                c.view(ui, Icon::Pencil, "Medir\nplanos", ViewId::CadMeasure);
                c.view(ui, Icon::Currency, "Dos\nmonedas", ViewId::TwoCurrencies);
                c.view(ui, Icon::Refresh, "Actualizar\nprecios", ViewId::PriceUpdate);
                c.view(ui, Icon::Chart, "Análisis\ngráfico", ViewId::PriceAnalysis);
                c.view(ui, Icon::Formula, "Campos", ViewId::CustomFields);
                c.view(ui, Icon::Import, "Importar", ViewId::ImportExport);
            });
            ribbon_group(ui, &pal, "Entorno", |ui| {
                c.act(
                    ui,
                    Icon::PanelLeft,
                    "Explorador",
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
                    "Mostrar u ocultar el panel contextual (F8)",
                );
                c.act(ui, Icon::Theme, "Tema", Action::ToggleTheme, false, "Tema claro u oscuro");
                c.act(
                    ui,
                    Icon::Restore,
                    "Restablecer",
                    Action::ResetLayout,
                    false,
                    "Restablecer la distribución de paneles y pestañas",
                );
                c.act(ui, Icon::Messages, "Mensajes", Action::ShowMessages, true, "Bitácora de la sesión");
                c.act(ui, Icon::Keyboard, "Atajos", Action::Shortcuts, false, "Lista de atajos de teclado (F1)");
                c.act(
                    ui,
                    Icon::Info,
                    "Acerca\nde",
                    Action::About,
                    false,
                    "Versión, licencia y criterios de sala limpia",
                );
            });
        }
    }
}
