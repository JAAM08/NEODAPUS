//! Explorador de vistas (panel izquierdo): árbol con la obra como raíz y
//! carpetas Propuesta, Insumos, Análisis, Herramientas y Ejecución (M2).
//! Cada nodo abre su vista; la vista activa se resalta.

use egui::RichText;
use neodapus_app::ViewId;
use neodapus_app::views::ExplorerGroup;

use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::{self, Icon};
use crate::widgets::stage_badge;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    egui::Panel::left("explorer")
        .resizable(true)
        .default_size(240.0)
        .size_range(170.0..=480.0)
        .frame(
            egui::Frame::new()
                .fill(pal.surface)
                .inner_margin(egui::Margin::same(0))
                .stroke(egui::Stroke::new(1.0, pal.border)),
        )
        .show(ui, |ui| {
            // Encabezado del panel.
            egui::Frame::new().fill(pal.ribbon_bg).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Explorador de vistas").strong().color(pal.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::widgets::tool_button(ui, &pal, Icon::Close, true, "Ocultar explorador (F7)").clicked()
                        {
                            app.queue.push(Action::ToggleExplorer);
                        }
                    });
                });
            });
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::new().inner_margin(egui::Margin::same(6)).show(ui, |ui| tree(app, ui));
            });
        });
}

fn tree(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(s) = app.session.as_ref() else {
        ui.label(RichText::new("No hay obra abierta.").color(pal.text_muted));
        ui.add_space(4.0);
        if ui.button("Nueva obra…").clicked() {
            app.queue.push(Action::NewProject);
        }
        if ui.button("Abrir obra…").clicked() {
            app.queue.push(Action::OpenProjectDialog);
        }
        if ui.button("Biblioteca de recursos…").clicked() {
            app.queue.push(Action::OpenView(ViewId::ReferenceLibrary));
        }
        return;
    };
    let library = s.is_library();
    let name = if library { format!("Biblioteca {}", s.title()) } else { s.title().to_string() };
    let current = |k| s.doc().catalog.resources.current().filter(|r| r.kind == k).count();
    let counts: Vec<(neodapus_domain::ResourceKind, usize)> =
        neodapus_domain::ResourceKind::ALL.iter().map(|k| (*k, current(*k))).collect();
    let total_resources: usize = counts.iter().map(|(_, n)| n).sum();
    let active = app.focused_view;
    let mut open: Option<ViewId> = None;

    // El nombre largo de la obra no debe ensanchar el panel: se acorta y el
    // nombre completo queda en la ayuda del renglón.
    let short: String = if name.chars().count() > 30 {
        format!("{}…", name.chars().take(29).collect::<String>().trim_end())
    } else {
        name.clone()
    };
    let root = egui::CollapsingHeader::new(RichText::new(&short).strong().color(pal.text))
        .id_salt("explorer_root")
        .default_open(true)
        .icon(chevron)
        .show(ui, |ui| {
            // Una biblioteca solo tiene sus catálogos.
            for g in ExplorerGroup::ALL.into_iter().filter(|g| !library || *g == ExplorerGroup::Resources) {
                let label = RichText::new(g.label()).color(if g == ExplorerGroup::Execution {
                    pal.text_muted
                } else {
                    pal.text
                });
                egui::CollapsingHeader::new(label)
                    .id_salt(("explorer_group", g.label()))
                    .default_open(g != ExplorerGroup::Tools)
                    .icon(chevron)
                    .show(ui, |ui| {
                        for v in ViewId::of_group(g).into_iter().filter(|v| !library || v.works_in_library()) {
                            let info = v.info();
                            let enabled = !v.is_other_module();
                            let mut title = info.title.to_string();
                            if v == ViewId::AllResources {
                                title = format!("Todos ({total_resources})");
                            } else if let ViewId::Catalog(k) = v {
                                let n = counts.iter().find(|(kk, _)| *kk == k).map(|(_, n)| *n).unwrap_or(0);
                                title = format!("{title} ({n})");
                            }
                            let selected = active == Some(v);
                            let r = ui
                                .horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    let c = if !enabled {
                                        pal.text_muted.gamma_multiply(0.6)
                                    } else if selected {
                                        pal.accent
                                    } else {
                                        pal.accent.gamma_multiply(0.85)
                                    };
                                    icons::icon(ui, icons::view_icon(v), 14.0, c);
                                    let text =
                                        RichText::new(title).color(if enabled { pal.text } else { pal.text_muted });
                                    let r = ui.add_enabled(
                                        enabled,
                                        egui::Button::new(if selected { text.strong() } else { text })
                                            .frame(false)
                                            .selected(selected)
                                            .truncate(),
                                    );
                                    if !v.has_working_content() {
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            stage_badge(ui, &pal, info.stage);
                                        });
                                    }
                                    r
                                })
                                .inner;
                            let r = r.on_hover_text(info.purpose).on_disabled_hover_text(info.purpose);
                            crate::script::mark(&r.ctx, format!("vista.{v:?}"), r.rect);
                            if r.clicked() {
                                open = Some(v);
                            }
                        }
                    });
            }
        });
    if root
        .header_response
        .on_hover_text(format!("{name}\nClic derecho o Ctrl+P: datos de la obra"))
        .secondary_clicked()
    {
        app.queue.push(Action::ProjectParams);
    }
    if let Some(v) = open {
        app.queue.push(Action::OpenView(v));
    }
}

/// Triángulo del árbol dibujado con el juego de íconos propio.
fn chevron(ui: &mut egui::Ui, openness: f32, resp: &egui::Response) {
    let rect = egui::Rect::from_center_size(resp.rect.center(), egui::vec2(10.0, 10.0));
    let icon = if openness > 0.5 { Icon::ChevronDown } else { Icon::ChevronRight };
    icons::paint(ui.painter(), rect, icon, ui.visuals().widgets.inactive.fg_stroke.color);
}
