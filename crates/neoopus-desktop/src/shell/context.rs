//! Panel contextual inferior: detalle del renglón activo, matriz, generadores,
//! notas, validaciones y mensajes.

use egui::{Grid, RichText};
use neoopus_app::{Command, MessageLevel, Severity};
use neoopus_domain::{NodeField, NodeValue};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::state::ContextTab;
use crate::widgets::stage_badge;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    egui::Panel::bottom("context_panel")
        .resizable(true)
        .default_size(190.0)
        .size_range(90.0..=520.0)
        .frame(
            egui::Frame::new()
                .fill(pal.surface)
                .inner_margin(egui::Margin::same(6))
                .stroke(egui::Stroke::new(1.0, pal.border)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for t in ContextTab::ALL {
                    let mut label = t.label().to_string();
                    if t == ContextTab::Validation
                        && let Some(s) = &app.session
                        && !s.issues().is_empty()
                    {
                        label = format!("{label} ({})", s.issues().len());
                    }
                    if t == ContextTab::Messages && app.log.unread() > 0 && app.prefs.context_tab != t {
                        label = format!("{label} •");
                    }
                    if ui.selectable_label(app.prefs.context_tab == t, RichText::new(label).size(11.5)).clicked() {
                        app.prefs.context_tab = t;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Close, true, "Ocultar panel (F8)")
                        .clicked()
                    {
                        app.queue.push(Action::ToggleContext);
                    }
                });
            });
            ui.separator();
            match app.prefs.context_tab {
                ContextTab::Detail => detail(app, ui),
                ContextTab::Matrix => pending(
                    app,
                    ui,
                    neoopus_app::Stage::M1_3,
                    "Desglose de la matriz del concepto: insumos, cuadrillas, básicos, rendimiento y desperdicios.",
                ),
                ContextTab::Takeoff => pending(
                    app,
                    ui,
                    neoopus_app::Stage::M1_9,
                    "Números generadores del concepto: operaciones lineales, áreas, volúmenes y piezas.",
                ),
                ContextTab::Notes => notes(app, ui),
                ContextTab::Validation => validation(app, ui),
                ContextTab::Messages => messages(app, ui),
            }
        });
}

fn pending(app: &NeoApp, ui: &mut egui::Ui, stage: neoopus_app::Stage, what: &str) {
    let pal = app.palette;
    ui.horizontal(|ui| {
        stage_badge(ui, &pal, stage);
        ui.label(RichText::new(format!("Pendiente de {} · {}", stage.code(), stage.title())).color(pal.brand));
    });
    ui.label(RichText::new(what).color(pal.text_muted));
    if let Some(n) = app.views.budget.active.and_then(|id| app.session.as_ref()?.doc().budget.get(id)) {
        ui.label(RichText::new(format!("Renglón activo: {} {}", n.code, n.description)).small().color(pal.text_muted));
    }
}

fn detail(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(s) = app.session.as_ref() else { return };
    let Some(id) = app.views.budget.active else {
        ui.label(
            RichText::new("Seleccione un renglón de la hoja de presupuesto para ver su detalle.").color(pal.text_muted),
        );
        return;
    };
    let Some(n) = s.doc().budget.get(id) else { return };
    let info = &s.doc().info;
    let depth = s.doc().budget.depth(id);
    let t = s.totals();
    let r = info.rounding;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        Grid::new("detail_grid").num_columns(4).spacing([16.0, 3.0]).striped(false).show(ui, |ui| {
            let kind = if n.is_group() { info.level_label(depth).to_string() } else { "Concepto".to_string() };
            let k = |ui: &mut egui::Ui, s: &str| {
                ui.label(RichText::new(s).color(pal.text_muted));
            };
            k(ui, "Tipo");
            ui.label(kind);
            k(ui, "Clave");
            ui.label(RichText::new(&n.code).monospace());
            ui.end_row();
            k(ui, "Importe");
            ui.label(RichText::new(t.amount(id).format(r.amount_decimals)).strong());
            k(ui, "% del costo directo");
            ui.label(t.share_percent(id).map(|p| format!("{p} %")).unwrap_or_else(|| "—".into()));
            ui.end_row();
            if !n.is_group() {
                k(ui, "Unidad");
                ui.label(&n.unit);
                k(ui, "Cantidad");
                ui.label(n.quantity.format(r.quantity_decimals));
                ui.end_row();
                k(ui, "Precio unitario");
                ui.label(n.unit_price.format(r.unit_price_decimals));
                k(ui, "Origen del PU");
                ui.label(
                    RichText::new(format!("{} (sin matriz: llega en M1.3)", n.price_origin.label()))
                        .color(pal.text_muted),
                );
                ui.end_row();
            } else {
                k(ui, "Elementos");
                ui.label(format!("{}", n.children().len()));
                ui.end_row();
            }
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Descripción").color(pal.text_muted));
        ui.label(&n.description);
    });
}

fn notes(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(id) = app.views.budget.active else {
        ui.label(RichText::new("Seleccione un renglón para capturar sus notas.").color(pal.text_muted));
        return;
    };
    let Some(current) = app.session.as_ref().and_then(|s| s.doc().budget.get(id)).map(|n| n.notes.clone()) else {
        return;
    };
    if app.views.notes.as_ref().is_none_or(|(nid, _)| *nid != id) {
        app.views.notes = Some((id, current.clone()));
    }
    let mut save = false;
    if let Some((_, buf)) = app.views.notes.as_mut() {
        ui.add(
            egui::TextEdit::multiline(buf)
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .hint_text("Notas del renglón (se guardan con la obra)"),
        );
        ui.horizontal(|ui| {
            let changed = *buf != current;
            if ui.add_enabled(changed, egui::Button::new("Aplicar nota")).clicked() {
                save = true;
            }
            if ui.add_enabled(changed, egui::Button::new("Descartar")).clicked() {
                *buf = current.clone();
            }
            if changed {
                ui.label(RichText::new("Nota modificada sin aplicar").small().color(pal.warn));
            }
        });
    }
    if save && let Some((nid, buf)) = app.views.notes.clone() {
        app.execute(Command::SetField { id: nid, field: NodeField::Notes, value: NodeValue::Text(buf) });
    }
}

fn validation(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(s) = app.session.as_ref() else { return };
    if s.issues().is_empty() {
        crate::widgets::icon_text(
            ui,
            crate::icons::Icon::Check,
            pal.ok,
            RichText::new("El presupuesto no tiene observaciones.").color(pal.ok),
        );
        return;
    }
    let mut goto = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for issue in s.issues() {
            let (g, c) = match issue.severity {
                Severity::Error => (crate::icons::Icon::Error, pal.error),
                Severity::Warning => (crate::icons::Icon::Warning, pal.warn),
            };
            let r = ui
                .horizontal(|ui| {
                    crate::icons::icon(ui, g, 13.0, c);
                    ui.add(egui::Button::new(RichText::new(&issue.message).color(c)).frame(false))
                })
                .inner;
            if let Some(id) = issue.node
                && r.on_hover_text("Ir al renglón").clicked()
            {
                goto = Some(id);
            }
        }
    });
    if let Some(id) = goto {
        app.queue.push(Action::SelectNode(id));
    }
}

fn messages(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    app.log.mark_read();
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{} mensaje(s) de la sesión", app.log.items().len())).color(pal.text_muted));
        if ui.small_button("Limpiar").clicked() {
            app.log.clear();
        }
    });
    egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
        for m in app.log.items() {
            let c = match m.level {
                MessageLevel::Error => pal.error,
                MessageLevel::Warning => pal.warn,
                MessageLevel::Success => pal.ok,
                MessageLevel::Info => pal.text,
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(m.at.format("%H:%M:%S").to_string()).monospace().color(pal.text_muted));
                ui.label(RichText::new(m.level.label()).small().color(c));
                ui.label(RichText::new(&m.text).color(c));
            });
        }
    });
}
