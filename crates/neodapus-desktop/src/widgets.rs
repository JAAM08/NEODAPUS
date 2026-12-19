//! Componentes reutilizables de la interfaz.

use egui::{Align, Color32, CornerRadius, Layout, Response, RichText, Sense, Stroke, Ui, Vec2};
use neodapus_app::{Stage, ViewId};

use crate::icons::{self, Icon};

use crate::theme::Palette;

/// Botón de la cinta: ícono arriba y texto abajo, ancho fijo.
pub fn ribbon_button(ui: &mut Ui, pal: &Palette, glyph: Icon, label: &str, enabled: bool, tooltip: &str) -> Response {
    // El ancho crece con el texto para que ninguna palabra se corte.
    let text_w = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(11.0), pal.text).size().x;
    let size = Vec2::new((text_w + 10.0).max(56.0), 50.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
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

/// Grupo de la cinta con su título abajo.
pub fn ribbon_group(ui: &mut Ui, pal: &Palette, title: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            add(ui);
        });
        ui.add_space(1.0);
        let w = ui.min_rect().width();
        ui.allocate_ui_with_layout(egui::vec2(w, 12.0), Layout::top_down(Align::Center), |ui| {
            ui.label(RichText::new(title).size(10.0).color(pal.text_muted));
        });
    });
    let sep_height = 64.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(9.0, sep_height), Sense::hover());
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

/// Marca provisional de la aplicación, dibujada (no es un recurso gráfico externo).
pub fn brand_mark(ui: &mut Ui, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(5), pal.brand);
    let c = rect.center();
    p.circle_stroke(c, 5.5, Stroke::new(1.8, Color32::WHITE));
    p.line_segment([c + egui::vec2(-6.0, 6.0), c + egui::vec2(6.0, -6.0)], Stroke::new(1.8, pal.accent_soft));
}
