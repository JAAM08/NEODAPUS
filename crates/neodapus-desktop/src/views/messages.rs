//! Vista de mensajes y auditoría de la sesión.

use egui::RichText;
use egui_extras::{Column, TableBuilder};
use neodapus_app::MessageLevel;

use crate::app::NeoApp;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    app.log.mark_read();
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{} mensaje(s)", app.log.items().len())).color(pal.text_muted));
        if ui.button("Limpiar").clicked() {
            app.log.clear();
        }
    });
    let items = app.log.items().to_vec();
    TableBuilder::new(ui)
        .id_salt("messages_table")
        .striped(true)
        .resizable(true)
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .column(Column::exact(70.0))
        .column(Column::exact(90.0))
        .column(Column::remainder())
        .header(20.0, |mut h| {
            for t in ["Hora", "Tipo", "Mensaje"] {
                h.col(|ui| {
                    ui.label(RichText::new(t).strong().color(pal.text_muted));
                });
            }
        })
        .body(|body| {
            body.rows(20.0, items.len(), |mut row| {
                let m = &items[row.index()];
                let c = match m.level {
                    MessageLevel::Error => pal.error,
                    MessageLevel::Warning => pal.warn,
                    MessageLevel::Success => pal.ok,
                    MessageLevel::Info => pal.text,
                };
                row.col(|ui| {
                    ui.label(RichText::new(m.at.format("%H:%M:%S").to_string()).monospace());
                });
                row.col(|ui| {
                    ui.label(RichText::new(m.level.label()).color(c));
                });
                row.col(|ui| {
                    ui.add(egui::Label::new(RichText::new(&m.text).color(c)).truncate());
                });
            });
        });
}
