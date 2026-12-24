//! Componentes reutilizables de la interfaz.

use egui::{Align, Color32, CornerRadius, Layout, Response, RichText, Sense, Stroke, Ui, Vec2};
use neodapus_app::{Stage, ViewId};

use crate::icons::{self, Icon};

use crate::theme::Palette;

/// El cuadro de texto `id` pasa a ser de otro dato: Ctrl+Z ya no regresa a lo que
/// se escribió para el anterior (F-01).
pub fn forget_undo(ctx: &egui::Context, id: egui::Id) {
    if let Some(mut state) = egui::text_edit::TextEditState::load(ctx, id) {
        state.clear_undoer();
        state.store(ctx, id);
    }
}

/// Botón de la cinta: ícono arriba y texto abajo, ancho fijo.
pub fn ribbon_button(ui: &mut Ui, pal: &Palette, glyph: Icon, label: &str, enabled: bool, tooltip: &str) -> Response {
    // El ancho crece con el texto para que ninguna palabra se corte.
    let text_w = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(11.0), pal.text).size().x;
    let size = Vec2::new((text_w + 6.0).max(46.0), 50.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    crate::script::mark(ui.ctx(), format!("cinta.{label}"), rect);
    if ui.is_rect_visible(rect) {
        let hovered = enabled && resp.hovered();
        if hovered {
            ui.painter().rect(
                rect,
                CornerRadius::same(3),
                pal.accent_soft,
                Stroke::new(1.0, pal.accent),
                egui::StrokeKind::Inside,
            );
        }
        let color = if enabled { pal.text } else { pal.text_muted.gamma_multiply(0.55) };
        let icon_color = if enabled { pal.accent } else { color };
        let icon_rect = egui::Rect::from_center_size(rect.center_top() + egui::vec2(0.0, 14.0), egui::vec2(20.0, 20.0));
        icons::paint(ui.painter(), icon_rect, glyph, icon_color);
        let galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(11.0), color);
        let text_pos = egui::pos2(rect.center().x - galley.size().x / 2.0, rect.top() + 28.0);
        ui.painter().galley(text_pos, galley, color);
    }
    resp.on_hover_text(tooltip)
}

/// Alto del contenido de un grupo de la cinta: cuatro botones pequeños en columna. Todos
/// los grupos lo ocupan, para que la cinta mida igual en todas las vistas: si cambiara de
/// alto al abrir una, el segundo clic de un doble clic caería en otro renglón (F-24).
const RIBBON_CONTENT_HEIGHT: f32 = 4.0 * 16.0 + 3.0;

/// Grupo de la cinta con su título abajo.
pub fn ribbon_group(ui: &mut Ui, pal: &Palette, title: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        let content = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            add(ui);
        });
        ui.add_space(1.0 + (RIBBON_CONTENT_HEIGHT - content.response.rect.height()).max(0.0));
        let w = ui.min_rect().width();
        ui.allocate_ui_with_layout(egui::vec2(w, 12.0), Layout::top_down(Align::Center), |ui| {
            ui.label(RichText::new(title).size(10.0).color(pal.text_muted));
        });
    });
    let sep_height = RIBBON_CONTENT_HEIGHT + 14.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(7.0, sep_height), Sense::hover());
    ui.painter().vline(rect.center().x, rect.y_range(), Stroke::new(1.0, pal.border));
}

/// Insignia con la etapa del roadmap en que se implementa una función.
pub fn stage_badge(ui: &mut Ui, pal: &Palette, stage: Stage) -> Response {
    let (fg, bg) = if stage.is_available() { (pal.ok, pal.surface_alt) } else { (pal.brand, pal.brand_soft) };
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::symmetric(4, 0))
        .show(ui, |ui| ui.label(RichText::new(stage.code()).size(10.0).color(fg)))
        .response
}

/// Texto de ayuda para controles de etapas futuras.
pub fn pending_tooltip(stage: Stage, what: &str) -> String {
    format!("{what}\nDisponible en {} · {}. Aún no implementado.", stage.code(), stage.title())
}

/// Aviso de vista pendiente: deja claro que no hay cálculos simulados.
pub fn pending_view(ui: &mut Ui, pal: &Palette, view: ViewId) {
    let info = view.info();
    egui::Frame::new().fill(pal.surface).inner_margin(egui::Margin::same(16)).show(ui, |ui| {
        ui.set_min_size(ui.available_size());
        ui.horizontal(|ui| {
            ui.heading(RichText::new(info.title).color(pal.text));
            stage_badge(ui, pal, info.stage);
        });
        ui.add_space(4.0);
        egui::Frame::new()
            .fill(pal.pending_bg)
            .stroke(Stroke::new(1.0, pal.brand_soft))
            .corner_radius(CornerRadius::same(3))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!(
                        "Pendiente de la etapa {} · {}. Esta vista todavía no calcula ni guarda datos.",
                        info.stage.code(),
                        info.stage.title()
                    ))
                    .color(pal.brand)
                    .strong(),
                );
                ui.add_space(2.0);
                ui.label(RichText::new(info.purpose).color(pal.text));
            });
        ui.add_space(8.0);
        ui.label(
            RichText::new("La distribución definitiva de esta vista está documentada en docs/UI_UX_M1.md.")
                .color(pal.text_muted)
                .small(),
        );
    });
}

/// Encabezado de sección compacto.
pub fn section(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.add_space(2.0);
    ui.label(RichText::new(text.to_uppercase()).size(10.5).color(pal.text_muted).strong());
}

/// Botón plano de barra (íconos de la barra superior y de herramientas).
pub fn tool_button(ui: &mut Ui, pal: &Palette, glyph: Icon, enabled: bool, tooltip: &str) -> Response {
    icons::icon_button(ui, glyph, 15.0, enabled, pal.text, pal.accent_soft, tooltip)
}

/// Botón de ícono para la barra superior (fondo grafito).
pub fn title_button(ui: &mut Ui, pal: &Palette, glyph: Icon, enabled: bool, tooltip: &str) -> Response {
    let hover = egui::Color32::from_white_alpha(28);
    icons::icon_button(ui, glyph, 15.0, enabled, pal.titlebar_fg, hover, tooltip)
}

/// Ícono pequeño seguido de texto, en una línea.
pub fn icon_text(ui: &mut Ui, glyph: Icon, color: Color32, text: impl Into<egui::WidgetText>) -> Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        icons::icon(ui, glyph, 13.0, color);
        ui.label(text);
    })
    .response
}

/// Pastilla de estado para la barra de estado.
pub fn status_chip(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| ui.label(RichText::new(text).size(11.0).color(fg)))
        .response
}

/// Logo de la aplicación (provisional, en revisión), dibujado en código; no es un recurso gráfico externo.
pub fn brand_mark(ui: &mut Ui, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(5), pal.brand);
    let c = rect.center();
    p.circle_stroke(c, 5.5, Stroke::new(1.8, Color32::WHITE));
    p.line_segment([c + egui::vec2(-6.0, 6.0), c + egui::vec2(6.0, -6.0)], Stroke::new(1.8, pal.accent_soft));
}

/// Botón pequeño de la cinta (ícono a la izquierda y texto), para apilar tres
/// en una columna como en los grupos compactos.
pub fn small_ribbon_button(
    ui: &mut Ui,
    pal: &Palette,
    glyph: Icon,
    label: &str,
    enabled: bool,
    tooltip: &str,
) -> Response {
    let font = egui::FontId::proportional(11.0);
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), pal.text).size().x;
    let size = Vec2::new(text_w + 26.0, 16.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    if ui.is_rect_visible(rect) {
        if enabled && resp.hovered() {
            ui.painter().rect(rect, CornerRadius::same(2), pal.accent_soft, Stroke::NONE, egui::StrokeKind::Inside);
        }
        let color = if enabled { pal.text } else { pal.text_muted.gamma_multiply(0.55) };
        let icon_color = if enabled { pal.accent } else { color };
        let ir = egui::Rect::from_center_size(rect.left_center() + egui::vec2(9.0, 0.0), egui::vec2(13.0, 13.0));
        icons::paint(ui.painter(), ir, glyph, icon_color);
        ui.painter().text(rect.left_center() + egui::vec2(20.0, 0.0), egui::Align2::LEFT_CENTER, label, font, color);
    }
    resp.on_hover_text(tooltip)
}

/// Renglón de menú con ícono, texto y atajo a la derecha. Devuelve `true` si
/// se eligió. Sirve para el menú Proyecto y el menú contextual de la hoja.
pub fn menu_item(ui: &mut Ui, pal: &Palette, glyph: Option<Icon>, label: &str, shortcut: &str, enabled: bool) -> bool {
    let font = egui::FontId::proportional(12.5);
    let small = egui::FontId::proportional(11.0);
    let width = ui.available_width().max(250.0);
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(width, 24.0), if enabled { Sense::click() } else { Sense::hover() });
    crate::script::mark(ui.ctx(), format!("menu.{}", label.trim()), rect);
    if ui.is_rect_visible(rect) {
        if enabled && resp.hovered() {
            ui.painter().rect(rect, CornerRadius::same(3), pal.accent_soft, Stroke::NONE, egui::StrokeKind::Inside);
        }
        let color = if enabled { pal.text } else { pal.text_muted.gamma_multiply(0.6) };
        if let Some(g) = glyph {
            let ir = egui::Rect::from_center_size(rect.left_center() + egui::vec2(14.0, 0.0), egui::vec2(15.0, 15.0));
            icons::paint(ui.painter(), ir, g, if enabled { pal.accent } else { color });
        }
        ui.painter().text(rect.left_center() + egui::vec2(32.0, 0.0), egui::Align2::LEFT_CENTER, label, font, color);
        if !shortcut.is_empty() {
            ui.painter().text(
                rect.right_center() - egui::vec2(8.0, 0.0),
                egui::Align2::RIGHT_CENTER,
                shortcut,
                small,
                pal.text_muted,
            );
        }
    }
    let clicked = enabled && resp.clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// Renglón de menú deshabilitado que indica la etapa en que llegará.
pub fn menu_future(ui: &mut Ui, pal: &Palette, glyph: Option<Icon>, label: &str, stage: Stage, what: &str) {
    let r = ui.scope(|ui| menu_item(ui, pal, glyph, label, stage.code(), false)).response;
    r.on_hover_text(pending_tooltip(stage, what));
}

#[cfg(test)]
mod tests {
    use egui::{Event, Key, Modifiers};

    /// F-01: un mismo cuadro de texto sirve a varios datos (celdas, notas, fórmulas). Al
    /// cambiar de dato, Ctrl+Z no regresa a lo que se escribió para el anterior.
    #[test]
    fn a_text_box_that_changes_owner_forgets_what_was_typed_before() {
        let id = egui::Id::unique("cuadro_compartido");
        for (forget, expected) in [(false, "del primero"), (true, "del segundo")] {
            let ctx = egui::Context::default();
            let mut time = 0.0;
            let mut frame = |text: &mut String, forget: bool, events: Vec<Event>| {
                time += 2.0;
                let input = egui::RawInput { time: Some(time), events, focused: true, ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| {
                    if forget {
                        super::forget_undo(ui.ctx(), id);
                    }
                    ui.add(egui::TextEdit::singleline(text).id(id)).request_focus();
                });
                out.textures_delta.clear();
            };
            let mut text = "del primero".to_string();
            frame(&mut text, false, vec![]);
            frame(&mut text, false, vec![Event::Text("!".into())]);
            frame(&mut text, false, vec![]);
            text = "del segundo".into();
            frame(&mut text, forget, vec![]);
            let key = Event::Key {
                key: Key::Z,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            };
            frame(&mut text, false, vec![key]);
            assert!(text.starts_with(expected), "{forget}: {text}");
        }
    }
}
