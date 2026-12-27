//! Barra de estado: estado de la obra, validaciones y totales.
//!
//! Se usa `Sides` para que, en ventanas angostas, el lado izquierdo (mensajes)
//! se recorte y los totales de la derecha siempre queden visibles.

use egui::RichText;
use neodapus_app::{MessageLevel, Severity};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::{Icon, icon};
use crate::widgets::status_chip;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    // Datos que se muestran (se leen antes de dibujar para no retener préstamos).
    let last = app.log.last().map(|m| {
        let color = match m.level {
            MessageLevel::Error => pal.error,
            MessageLevel::Warning => pal.warn,
            MessageLevel::Success => pal.ok,
            MessageLevel::Info => pal.text_muted,
        };
        (m.text.clone(), color)
    });
    struct Info {
        chip: (&'static str, egui::Color32, egui::Color32),
        errors: usize,
        warns: usize,
        /// Es una biblioteca: no tiene presupuesto ni totales.
        library: bool,
        counts: String,
        direct: String,
        file: Option<(String, String)>,
    }
    let pending = !app.drafts().is_empty();
    let info = app.session.as_ref().map(|s| {
        let chip = if s.doc().info.is_demo {
            ("DEMOSTRACIÓN · datos ficticios", pal.warn, pal.warn_soft)
        } else if s.is_dirty() {
            ("Cambios sin guardar", pal.warn, pal.warn_soft)
        } else if pending {
            ("Cambios sin aplicar", pal.warn, pal.warn_soft)
        } else {
            ("Guardado", pal.ok, pal.surface_alt)
        };
        let errors = s.issues().iter().filter(|i| i.severity == Severity::Error).count();
        let t = s.totals();
        Info {
            chip,
            errors,
            warns: s.issues().len() - errors,
            library: s.is_library(),
            counts: if s.is_library() {
                format!("{} recurso(s)", s.doc().catalog.resources.current().count())
            } else {
                format!("{} conceptos · {} agrupadores", t.concept_count, t.group_count)
            },
            direct: format!(
                "Costo directo {} {}",
                t.direct_cost.format(2, s.doc().info.rounding.strategy),
                s.doc().catalog.currencies.project.code
            ),
            file: s.path().map(|p| {
                (p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), p.display().to_string())
            }),
        }
    });
    let mut show_validation = false;
    let mut show_messages = false;

    egui::Panel::bottom("statusbar")
        .exact_size(24.0)
        .frame(egui::Frame::new().fill(pal.ribbon_bg).inner_margin(egui::Margin::symmetric(8, 2)).stroke(egui::Stroke::new(1.0, pal.border)))
        .show(ui, |ui| {
            egui::Sides::new().shrink_left().truncate().show(
                ui,
                |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    // Accesos fijos a los dos informes de la sesión.
                    for (label, tip, is_validation) in [
                        ("Auditoría", "Observaciones del presupuesto", true),
                        ("Bitácora", "Mensajes de la sesión", false),
                    ] {
                        let r = ui.add(
                            egui::Button::new(RichText::new(label).size(11.0).color(pal.text))
                                .fill(pal.surface)
                                .stroke(egui::Stroke::new(1.0, pal.border))
                                .corner_radius(2),
                        );
                        if r.on_hover_text(tip).clicked() {
                            if is_validation {
                                show_validation = true;
                            } else {
                                show_messages = true;
                            }
                        }
                    }
                    ui.separator();
                    match &info {
                        None => {
                            ui.label(RichText::new("Sin obra abierta").color(pal.text_muted));
                        }
                        Some(i) => {
                            crate::script::mark(ui.ctx(), format!("estado.{}", i.chip.0), ui.max_rect());
                            status_chip(ui, i.chip.0, i.chip.1, i.chip.2);
                            let (glyph, color, text) = if i.errors > 0 {
                                (Icon::Error, pal.error, format!("{} error(es) · {} aviso(s)", i.errors, i.warns))
                            } else if i.warns > 0 {
                                (Icon::Warning, pal.warn, format!("{} aviso(s)", i.warns))
                            } else {
                                (Icon::Check, pal.ok, "Sin observaciones".to_string())
                            };
                            icon(ui, glyph, 13.0, color);
                            if ui.add(egui::Button::new(RichText::new(text).color(color)).frame(false)).on_hover_text("Ver validaciones").clicked() {
                                show_validation = true;
                            }
                            ui.label(RichText::new(&i.counts).color(pal.text_muted));
                            match &i.file {
                                Some((name, full)) => {
                                    ui.label(RichText::new(format!("Archivo: {name}")).color(pal.text_muted))
                                        .on_hover_text(full);
                                }
                                None => {
                                    ui.label(RichText::new("Sin archivo").color(pal.text_muted));
                                }
                            }
                        }
                    }
                    if let Some((text, color)) = &last {
                        let r = ui.add(egui::Label::new(RichText::new(text).color(*color).size(11.0)).truncate().sense(egui::Sense::click()));
                        if r.on_hover_text(format!("{text}\nClic para ver todos los mensajes")).clicked() {
                            show_messages = true;
                        }
                    }
                },
                |ui| {
                    if let Some(i) = info.as_ref().filter(|i| !i.library) {
                        ui.label(RichText::new("Total: pendiente").color(pal.text_muted))
                            .on_hover_text("El precio de venta requiere sobrecostos (M1.6). No se muestra un total que todavía no existe.");
                        ui.separator();
                        ui.label(RichText::new("Sobrecostos: M1.6").color(pal.brand))
                            .on_hover_text("Indirectos, financiamiento, utilidad y cargos adicionales se implementan en M1.6.");
                        ui.separator();
                        ui.label(RichText::new(&i.direct).strong().color(pal.text))
                            .on_hover_text("Suma de importes de los conceptos (cantidad × PU capturado, con el redondeo de la obra).");
                    }
                },
            );
        });
    if show_validation {
        if app.session.is_some() {
            app.queue.push(Action::ShowValidation);
        } else {
            app.log.info("Abra una obra para ver su auditoría.");
        }
    }
    if show_messages {
        app.queue.push(if app.session.is_some() {
            Action::ShowMessages
        } else {
            Action::OpenView(neodapus_app::ViewId::Messages)
        });
    }
}
