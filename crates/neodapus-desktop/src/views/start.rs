//! Pantalla de inicio: crear, abrir, obras recientes y demostración.

use egui::RichText;
use neodapus_app::{APP_DISPLAY_NAME, DEVELOPMENT_STAGE, Stage};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::widgets::{brand_mark, section};

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new().inner_margin(egui::Margin::same(20)).show(ui, |ui| {
            ui.horizontal(|ui| {
                brand_mark(ui, &pal);
                ui.heading(RichText::new(format!("{APP_DISPLAY_NAME} · Presupuesto programable")).color(pal.text));
            });
            ui.label(
                RichText::new(format!(
                    "Etapa {DEVELOPMENT_STAGE}: aplicación base. Presupuestos, precios unitarios y programa de obra para México."
                ))
                .color(pal.text_muted),
            );
            ui.add_space(12.0);
            ui.columns(2, |cols| {
                let ui = &mut cols[0];
                section(ui, &pal, "Comenzar");
                let b = |ui: &mut egui::Ui, t: &str, d: &str| {
                    ui.add(egui::Button::new(RichText::new(t).strong()).min_size(egui::vec2(260.0, 28.0))).on_hover_text(d).clicked()
                };
                if b(ui, "Nueva obra…", "Crear una obra nueva (Ctrl+N)") {
                    app.queue.push(Action::NewProject);
                }
                if b(ui, "Abrir obra…", "Abrir un archivo de obra (Ctrl+O)") {
                    app.queue.push(Action::OpenProjectDialog);
                }
                if b(ui, "Abrir obra de demostración", "Datos ficticios para conocer la interfaz") {
                    app.queue.push(Action::OpenDemo);
                }
                if b(ui, "Restaurar respaldo…", "Restaurar un respaldo como obra nueva") {
                    app.queue.push(Action::Restore);
                }
                ui.add_space(10.0);
                section(ui, &pal, "Obras recientes");
                let recent = app.prefs.recent.clone();
                if recent.is_empty() {
                    ui.label(RichText::new("Aún no hay obras recientes.").color(pal.text_muted));
                }
                for p in recent {
                    let exists = p.exists();
                    let name = p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                    let r = ui
                        .add_enabled(exists, egui::Button::new(format!("{name}  ·  {}", p.parent().map(|x| x.display().to_string()).unwrap_or_default())).frame(false))
                        .on_disabled_hover_text("El archivo ya no existe en esa ubicación");
                    if r.clicked() {
                        app.queue.push(Action::OpenPath(p.clone()));
                    }
                }

                let ui = &mut cols[1];
                section(ui, &pal, "Estado del desarrollo de M1");
                egui::Grid::new("stages").num_columns(2).spacing([10.0, 3.0]).show(ui, |ui| {
                    for st in [
                        Stage::M1_0,
                        Stage::M1_1,
                        Stage::M1_2,
                        Stage::M1_3,
                        Stage::M1_4,
                        Stage::M1_5,
                        Stage::M1_6,
                        Stage::M1_7,
                        Stage::M1_8,
                        Stage::M1_9,
                    ] {
                        crate::widgets::stage_badge(ui, &pal, st);
                        let color = if st.is_available() { pal.text } else { pal.text_muted };
                        ui.label(RichText::new(st.title()).color(color));
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Las vistas de etapas posteriores se pueden abrir para conocer su lugar en la aplicación; indican claramente que están pendientes y no muestran cálculos simulados.")
                        .small()
                        .color(pal.text_muted),
                );
            });
        });
    });
}
