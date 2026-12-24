//! Análisis de presupuesto: cada concepto con su precio unitario repartido por
//! tipo de insumo y por cargo de sobrecosto. En M1.0 solo existe el PU
//! capturado: el reparto se llena con las matrices (M1.3) y los sobrecostos
//! (M1.6); hasta entonces esas columnas muestran «—», sin cifras simuladas.

use egui::{Align, Layout, RichText};
use egui_extras::{Column, TableBuilder};
use neodapus_domain::NodeKind;

use crate::app::NeoApp;
use crate::widgets::stage_badge;

const SPLIT: [&str; 7] =
    ["Material", "Mano de obra", "Herramienta", "Equipo", "Auxiliar", "Subcontrato", "Costo directo"];
const OVERHEAD: [&str; 5] =
    ["Indirectos oficina", "Indirectos campo", "Financiamiento", "Utilidad", "Cargos adicionales"];

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc();
    let b = &doc.budget;
    let rounding = doc.info.rounding;
    let concepts: Vec<_> = b
        .preorder()
        .into_iter()
        .filter_map(|id| b.get(id))
        .filter(|n| n.kind == NodeKind::Concept)
        .filter(|n| neodapus_app::search::matches(&app.views.budget.filter, &format!("{} {}", n.code, n.description)))
        .collect();

    ui.horizontal(|ui| {
        ui.label(RichText::new("Análisis de presupuesto").strong());
        stage_badge(ui, &pal, neodapus_app::Stage::M1_3);
        ui.add(
            egui::TextEdit::singleline(&mut app.views.budget.filter)
                .hint_text("Filtrar conceptos")
                .desired_width(240.0),
        );
        ui.label(RichText::new(format!("{} concepto(s)", concepts.len())).color(pal.text_muted));
    });
    // Barra de agrupación: muestra cómo se podrá reagrupar el análisis.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Agrupar por:").small().color(pal.text_muted));
        for f in ["Agrupador", "Familia del concepto", "Matriz", "Familia de la matriz", "Clave de insumo"] {
            let _ = ui.add_enabled(false, egui::Button::new(RichText::new(f).small())).on_disabled_hover_text(
                crate::widgets::pending_tooltip(neodapus_app::Stage::M1_3, "Agrupar el análisis"),
            );
        }
    });
    egui::Frame::new().fill(pal.pending_bg).inner_margin(egui::Margin::symmetric(8, 4)).corner_radius(3).show(ui, |ui| {
        ui.label(
            RichText::new("El reparto del precio unitario por tipo de insumo llega con las matrices (M1.3) y el de sobrecostos con M1.6. Hoy solo el PU capturado es real.")
                .small()
                .color(pal.brand),
        );
    });
    egui::ScrollArea::horizontal().id_salt("analysis_h").auto_shrink([false, false]).show(ui, |ui| {
        let mut tb = TableBuilder::new(ui)
            .id_salt("budget_analysis")
            .striped(true)
            .resizable(true)
            .auto_shrink([false, false])
            .column(Column::initial(80.0))
            .column(Column::initial(300.0).clip(true));
        for _ in 0..(SPLIT.len() + OVERHEAD.len() + 1) {
            tb = tb.column(Column::initial(96.0).clip(true));
        }
        tb.header(34.0, |mut h| {
            let head = |ui: &mut egui::Ui, t: &str, color: egui::Color32| {
                ui.add(egui::Label::new(RichText::new(t).strong().size(11.0).color(color)).wrap());
            };
            h.col(|ui| head(ui, "Clave", pal.text));
            h.col(|ui| head(ui, "Concepto", pal.text));
            for t in SPLIT {
                h.col(|ui| head(ui, t, pal.text_muted));
            }
            for t in OVERHEAD {
                h.col(|ui| head(ui, t, pal.text_muted));
            }
            h.col(|ui| head(ui, "PU total", pal.text));
        })
        .body(|body| {
            body.rows(22.0, concepts.len(), |mut row| {
                let n = concepts[row.index()];
                row.col(|ui| {
                    ui.label(RichText::new(&n.code).monospace());
                });
                row.col(|ui| {
                    ui.add(egui::Label::new(&n.description).truncate());
                });
                for _ in 0..(SPLIT.len() + OVERHEAD.len()) {
                    row.col(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new("—").color(pal.text_muted));
                        });
                    });
                }
                row.col(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(n.unit_price.format(rounding.unit_price_decimals, rounding.strategy))
                                .monospace()
                                .strong(),
                        );
                    });
                });
            });
        });
    });
}
