//! Costado derecho: pestañas verticales que abren el explorador de reportes y
//! el de matrices paramétricas (ambos de etapas posteriores).

use egui::{Align2, FontId, RichText, Sense, Stroke};
use neodapus_app::ViewId;

use crate::actions::Action;
use crate::app::NeoApp;
use crate::state::RightPanel;

const STRIP_W: f32 = 22.0;

/// Reportes previstos para M1.8. Ninguno genera un documento todavía.
const PLANNED_REPORTS: &[(&str, &str)] = &[
    ("Presupuesto", "Catálogo de conceptos"),
    ("Presupuesto", "Presupuesto por partidas"),
    ("Presupuesto", "Resumen por partidas"),
    ("Análisis", "Matrices de precios unitarios"),
    ("Análisis", "Explosión de insumos"),
    ("Análisis", "Listado de insumos por tipo"),
    ("Mano de obra", "Factor de salario real"),
    ("Mano de obra", "Integración de cuadrillas"),
    ("Maquinaria", "Análisis de costo horario"),
    ("Sobrecostos", "Indirectos, financiamiento y utilidad"),
    ("Programa", "Programa de obra"),
    ("Programa", "Programas de suministros"),
];

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    // Tira de pestañas verticales, siempre visible.
    egui::Panel::right("side_strip")
        .exact_size(STRIP_W)
        .resizable(false)
        .frame(egui::Frame::new().fill(pal.app_bg))
        .show(ui, |ui| {
            ui.add_space(4.0);
            for p in RightPanel::ALL {
                let galley = ui.painter().layout_no_wrap(p.label().to_string(), FontId::proportional(11.5), pal.text);
                let len = galley.size().x + 16.0;
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(STRIP_W, len), Sense::click());
                let active = app.prefs.right_panel == Some(p);
                let bg = if active {
                    pal.surface
                } else if resp.hovered() {
                    pal.accent_soft
                } else {
                    pal.ribbon_bg
                };
                ui.painter().rect(
                    rect.shrink2(egui::vec2(1.0, 1.0)),
                    2.0,
                    bg,
                    Stroke::new(1.0, pal.border),
                    egui::StrokeKind::Inside,
                );
                let color = if active { pal.brand } else { pal.text };
                let galley = ui.painter().layout_no_wrap(p.label().to_string(), FontId::proportional(11.5), color);
                // Texto girado 90°: se lee de arriba hacia abajo.
                let pos = egui::pos2(rect.center().x + galley.size().y / 2.0, rect.top() + 8.0);
                ui.painter()
                    .add(egui::epaint::TextShape::new(pos, galley, color).with_angle(std::f32::consts::FRAC_PI_2));
                if resp.on_hover_text(p.label()).clicked() {
                    app.prefs.right_panel = if active { None } else { Some(p) };
                }
                ui.add_space(4.0);
            }
            let _ = Align2::CENTER_CENTER;
        });

    let Some(panel) = app.prefs.right_panel else { return };
    egui::Panel::right("side_panel")
        .resizable(true)
        .default_size(230.0)
        .size_range(180.0..=420.0)
        .frame(egui::Frame::new().fill(pal.surface).inner_margin(egui::Margin::same(8)).stroke(Stroke::new(1.0, pal.border)))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(panel.label()).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Close, true, "Cerrar").clicked() {
                        app.prefs.right_panel = None;
                    }
                });
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match panel {
                RightPanel::Reports => {
                    // Barra de iconos: vista previa, imprimir, exportar, configurar.
                    ui.horizontal(|ui| {
                        for (g, tip) in [
                            (crate::icons::Icon::Search, "Vista previa"),
                            (crate::icons::Icon::Print, "Imprimir"),
                            (crate::icons::Icon::Pdf, "Exportar a PDF"),
                            (crate::icons::Icon::Excel, "Exportar a Excel"),
                            (crate::icons::Icon::Settings, "Configurar formato"),
                        ] {
                            let _ = crate::widgets::tool_button(
                                ui,
                                &pal,
                                g,
                                false,
                                &crate::widgets::pending_tooltip(neodapus_app::Stage::M1_8, tip),
                            );
                        }
                    });
                    ui.label(RichText::new("Pendiente de M1.8 · Informes. Ningún reporte se genera todavía.").color(pal.brand).small());
                    ui.separator();
                    // Árbol de carpetas de formatos con casillas, como se elegirán para imprimir en lote.
                    let mut groups: Vec<&str> = Vec::new();
                    for (g, _) in PLANNED_REPORTS {
                        if !groups.contains(g) {
                            groups.push(g);
                        }
                    }
                    egui::CollapsingHeader::new(RichText::new("Formatos de NEODAPUS").strong())
                        .id_salt("reports_root")
                        .default_open(true)
                        .show(ui, |ui| {
                            for g in groups {
                                egui::CollapsingHeader::new(g).id_salt(("reports_group", g)).default_open(g == "Presupuesto").show(
                                    ui,
                                    |ui| {
                                        for (_, name) in PLANNED_REPORTS.iter().filter(|(gg, _)| *gg == g) {
                                            ui.add_enabled(false, egui::Checkbox::new(&mut false, *name))
                                                .on_disabled_hover_text("Disponible en M1.8 · Informes");
                                        }
                                    },
                                );
                            }
                            egui::CollapsingHeader::new("Mis formatos").id_salt("reports_custom").show(ui, |ui| {
                                ui.label(RichText::new("Formatos propios: M1.8").small().color(pal.text_muted));
                            });
                        });
                    ui.add_space(6.0);
                    if ui.add_enabled(app.session.is_some(), egui::Button::new("Abrir vista de informes")).clicked() {
                        app.queue.push(Action::OpenView(ViewId::ReportViewer));
                    }
                }
                RightPanel::Parametric => {
                    ui.label(RichText::new("Pendiente de M1.9 · Productividad.").color(pal.brand).small());
                    ui.label(
                        RichText::new("Aquí se elegirá una familia de matriz, se ajustarán sus parámetros y se integrará al presupuesto.")
                            .color(pal.text_muted)
                            .small(),
                    );
                    if ui.add_enabled(app.session.is_some(), egui::Button::new("Abrir matrices paramétricas")).clicked() {
                        app.queue.push(Action::OpenView(ViewId::ParametricMatrices));
                    }
                }
            });
        });
}
