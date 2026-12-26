//! Barra superior: identificación, obra activa, acceso rápido y búsqueda global.

use egui::{Align, Layout, RichText};
use neodapus_app::search::{HitTarget, search};
use neodapus_app::{APP_DISPLAY_NAME, DEVELOPMENT_STAGE};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::Icon;
use crate::widgets::brand_mark;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    egui::Panel::top("topbar")
        .exact_size(34.0)
        .frame(egui::Frame::new().fill(pal.titlebar_bg).inner_margin(egui::Margin::symmetric(8, 4)))
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.visuals_mut().override_text_color = Some(pal.titlebar_fg);
                brand_mark(ui, &pal);
                ui.label(RichText::new(APP_DISPLAY_NAME).strong().size(14.0).color(pal.titlebar_fg));
                ui.label(RichText::new(DEVELOPMENT_STAGE).size(10.0).color(pal.titlebar_muted)).on_hover_text(format!(
                    "Etapa de desarrollo {DEVELOPMENT_STAGE}. Número interno de versión: {}.",
                    env!("CARGO_PKG_VERSION")
                ));
                ui.separator();

                let has = app.has_project();
                let dirty = app.is_dirty();
                let (can_undo, can_redo, undo_l, redo_l) = app
                    .session
                    .as_ref()
                    .map(|s| {
                        let h = s.history();
                        (
                            h.can_undo(),
                            h.can_redo(),
                            h.undo_label().unwrap_or("").to_string(),
                            h.redo_label().unwrap_or("").to_string(),
                        )
                    })
                    .unwrap_or_default();
                let q = &mut app.queue;
                if tb(ui, &pal, Icon::New, true, "Nueva obra (Ctrl+N)") {
                    q.push(Action::NewProject);
                }
                if tb(ui, &pal, Icon::Open, true, "Abrir obra (Ctrl+O)") {
                    q.push(Action::OpenProjectDialog);
                }
                if tb(ui, &pal, Icon::Save, has, "Guardar (Ctrl+S)") {
                    q.push(Action::Save);
                }
                if tb(ui, &pal, Icon::Undo, can_undo, &format!("Deshacer {undo_l} (Ctrl+Z)")) {
                    q.push(Action::Undo);
                }
                if tb(ui, &pal, Icon::Redo, can_redo, &format!("Rehacer {redo_l} (Ctrl+Y)")) {
                    q.push(Action::Redo);
                }
                ui.separator();

                // Obra activa
                match app.session.as_ref() {
                    Some(s) => {
                        let library = s.is_library();
                        if library {
                            crate::widgets::status_chip(ui, "BIBLIOTECA", pal.warn, pal.warn_soft);
                        }
                        let mut text = RichText::new(s.title()).size(13.0);
                        if s.doc().info.is_demo {
                            text = text.color(egui::Color32::from_rgb(0xF0, 0xC8, 0x6A));
                        }
                        let r = ui.add(egui::Label::new(text).truncate().sense(egui::Sense::click()));
                        let path = s
                            .path()
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| "Sin archivo: use Guardar como".into());
                        crate::script::mark(ui.ctx(), "titulo.abierto", r.rect);
                        let what = if library { "de la biblioteca" } else { "de la obra" };
                        if r.on_hover_text(format!("{path}\nClic para editar los datos {what} (Ctrl+P)")).clicked() {
                            app.queue.push(Action::ProjectParams);
                        }
                        if dirty {
                            ui.label(RichText::new("· sin guardar").size(11.0).color(pal.titlebar_muted));
                        }
                    }
                    None => {
                        ui.label(RichText::new("Sin obra abierta").color(pal.titlebar_muted));
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tb(ui, &pal, Icon::Theme, true, "Cambiar tema claro/oscuro") {
                        app.queue.push(Action::ToggleTheme);
                    }
                    if tb(ui, &pal, Icon::PanelBottom, has, "Mostrar u ocultar panel contextual (F8)") {
                        app.queue.push(Action::ToggleContext);
                    }
                    if tb(ui, &pal, Icon::PanelLeft, true, "Mostrar u ocultar explorador (F7)") {
                        app.queue.push(Action::ToggleExplorer);
                    }
                    search_box(app, ui);
                });
            });
        });
}

fn tb(ui: &mut egui::Ui, pal: &crate::theme::Palette, glyph: Icon, enabled: bool, tip: &str) -> bool {
    crate::widgets::title_button(ui, pal, glyph, enabled, tip).clicked()
}

fn search_box(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let id = egui::Id::unique("global_search");
    let hint = if app.in_library() { "Buscar en la biblioteca (Ctrl+F)" } else { "Buscar en la obra (Ctrl+F)" };
    let edit = egui::TextEdit::singleline(&mut app.search_query)
        .id(id)
        .hint_text(RichText::new(hint).color(pal.titlebar_muted))
        .desired_width(240.0)
        .background_color(egui::Color32::from_white_alpha(18))
        .text_color(pal.titlebar_fg);
    let resp = ui.add_enabled(app.session.is_some(), edit);
    crate::icons::icon(ui, Icon::Search, 14.0, pal.titlebar_muted);
    if app.focus_search {
        resp.request_focus();
        app.focus_search = false;
    }
    if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.search_query.clear();
        resp.surrender_focus();
    }
    let Some(session) = app.session.as_ref() else { return };
    // Al marcar «Incluir inactivos» el cursor sale del cuadro; los resultados siguen.
    let results = egui::Id::unique("global_search_results");
    let over = ui
        .ctx()
        .memory(|m| m.area_rect(results))
        .is_some_and(|r| ui.input(|i| i.pointer.interact_pos().is_some_and(|p| r.contains(p))));
    if app.search_query.trim().is_empty() || !(resp.has_focus() || resp.lost_focus() || over) {
        return;
    }
    let hits = search(session.doc(), &app.search_query, 40, app.views.search_inactive);
    let rect = resp.rect;
    egui::Area::new(results)
        .order(egui::Order::Foreground)
        .fixed_pos(rect.left_bottom() + egui::vec2(-160.0, 4.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(420.0);
                if hits.is_empty() {
                    ui.label(RichText::new("Sin coincidencias en claves ni descripciones.").color(pal.text_muted));
                }
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for h in &hits {
                        let text = format!("{}  {}", h.code, h.description);
                        let r = ui
                            .add(egui::Button::new(RichText::new(text).color(pal.text)).frame(false).truncate())
                            .on_hover_text(&h.context);
                        if r.clicked() {
                            match h.target {
                                HitTarget::Node(id) => app.queue.push(Action::SelectNode(id)),
                                HitTarget::Resource(_, id) => app.queue.push(Action::SelectResource(id)),
                            }
                            app.search_query.clear();
                        }
                    }
                });
                let r = ui.checkbox(&mut app.views.search_inactive, "Incluir recursos inactivos");
                crate::script::mark(ui.ctx(), "buscar.inactivos", r.rect);
                ui.label(
                    RichText::new(format!("{} resultado(s) · Esc para cerrar", hits.len()))
                        .small()
                        .color(pal.text_muted),
                );
            });
        });
}
