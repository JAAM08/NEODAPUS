//! Identidad visual de NEODAPUS: paleta propia (neutros, grafito y azul de
//! ingeniería con acento violeta moderado), tipografía y métricas compactas.
//!
//! La paleta es original y provisional hasta que se defina la identidad
//! definitiva (logo e iconos). Los colores de estado (correcto, advertencia,
//! error) se usan solo para estados, nunca como decoración.

use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Theme, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// Colores con nombre semántico. La interfaz nunca usa colores sueltos.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    /// Barra superior (grafito en ambos modos).
    pub titlebar_bg: Color32,
    pub titlebar_fg: Color32,
    pub titlebar_muted: Color32,
    /// Fondo general de la ventana y de los paneles.
    pub app_bg: Color32,
    /// Fondo de la cinta de tareas.
    pub ribbon_bg: Color32,
    /// Superficie de tablas y editores.
    pub surface: Color32,
    pub surface_alt: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    /// Azul de ingeniería: foco, selección, acciones principales.
    pub accent: Color32,
    pub accent_soft: Color32,
    /// Violeta: identidad (marca, pestaña activa). Uso moderado.
    pub brand: Color32,
    pub brand_soft: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub error: Color32,
    /// Renglones de agrupador por nivel (0, 1, 2+).
    pub group_rows: [Color32; 3],
    pub pending_bg: Color32,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            dark: false,
            titlebar_bg: Color32::from_rgb(0x23, 0x27, 0x2E),
            titlebar_fg: Color32::from_rgb(0xEC, 0xEE, 0xF1),
            titlebar_muted: Color32::from_rgb(0x9A, 0xA3, 0xAE),
            app_bg: Color32::from_rgb(0xE9, 0xEC, 0xF0),
            ribbon_bg: Color32::from_rgb(0xF6, 0xF7, 0xF9),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_alt: Color32::from_rgb(0xF4, 0xF6, 0xF8),
            text: Color32::from_rgb(0x1F, 0x23, 0x28),
            text_muted: Color32::from_rgb(0x5B, 0x64, 0x70),
            border: Color32::from_rgb(0xD3, 0xD8, 0xDE),
            border_strong: Color32::from_rgb(0xA9, 0xB1, 0xBB),
            accent: Color32::from_rgb(0x1F, 0x5F, 0xA8),
            accent_soft: Color32::from_rgb(0xD5, 0xE3, 0xF4),
            brand: Color32::from_rgb(0x6A, 0x4C, 0x9C),
            brand_soft: Color32::from_rgb(0xE9, 0xE3, 0xF3),
            ok: Color32::from_rgb(0x2E, 0x7D, 0x4F),
            warn: Color32::from_rgb(0x9A, 0x62, 0x00),
            warn_soft: Color32::from_rgb(0xFB, 0xF1, 0xDD),
            error: Color32::from_rgb(0xB3, 0x26, 0x1E),
            group_rows: [
                Color32::from_rgb(0xE4, 0xE9, 0xF0),
                Color32::from_rgb(0xEE, 0xF1, 0xF5),
                Color32::from_rgb(0xF5, 0xF7, 0xF9),
            ],
            pending_bg: Color32::from_rgb(0xF2, 0xF0, 0xF7),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            titlebar_bg: Color32::from_rgb(0x16, 0x19, 0x1D),
            titlebar_fg: Color32::from_rgb(0xE3, 0xE6, 0xEA),
            titlebar_muted: Color32::from_rgb(0x8A, 0x93, 0x9E),
            app_bg: Color32::from_rgb(0x1C, 0x1F, 0x24),
            ribbon_bg: Color32::from_rgb(0x23, 0x27, 0x2D),
            surface: Color32::from_rgb(0x20, 0x24, 0x29),
            surface_alt: Color32::from_rgb(0x26, 0x2A, 0x30),
            text: Color32::from_rgb(0xE3, 0xE6, 0xEA),
            text_muted: Color32::from_rgb(0x9A, 0xA3, 0xAE),
            border: Color32::from_rgb(0x37, 0x3D, 0x45),
            border_strong: Color32::from_rgb(0x55, 0x5D, 0x68),
            accent: Color32::from_rgb(0x5B, 0x9B, 0xE3),
            accent_soft: Color32::from_rgb(0x24, 0x3A, 0x55),
            brand: Color32::from_rgb(0xA3, 0x8B, 0xD6),
            brand_soft: Color32::from_rgb(0x34, 0x2C, 0x48),
            ok: Color32::from_rgb(0x5C, 0xB8, 0x80),
            warn: Color32::from_rgb(0xE0, 0xA8, 0x3E),
            warn_soft: Color32::from_rgb(0x3D, 0x33, 0x1E),
            error: Color32::from_rgb(0xEF, 0x6B, 0x62),
            group_rows: [
                Color32::from_rgb(0x2C, 0x33, 0x3D),
                Color32::from_rgb(0x28, 0x2D, 0x35),
                Color32::from_rgb(0x24, 0x28, 0x2F),
            ],
            pending_bg: Color32::from_rgb(0x29, 0x26, 0x33),
        }
    }

    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    pub fn group_row(&self, depth: usize) -> Color32 {
        self.group_rows[depth.min(2)]
    }
}

fn visuals_for(p: &Palette) -> Visuals {
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.app_bg;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.surface;
    v.faint_bg_color = p.surface_alt;
    v.window_stroke = Stroke::new(1.0, p.border_strong);
    v.window_corner_radius = CornerRadius::same(4);
    v.menu_corner_radius = CornerRadius::same(3);
    v.window_shadow =
        Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(if p.dark { 110 } else { 45 }) };
    v.popup_shadow =
        Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(if p.dark { 100 } else { 35 }) };
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.warn;
    v.error_fg_color = p.error;
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.grid.striped = true;
    v.table.striped = true;
    let radius = CornerRadius::same(3);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = radius;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.inactive.weak_bg_fill = p.surface_alt;
    v.widgets.inactive.bg_fill = p.surface_alt;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.hovered.weak_bg_fill = p.accent_soft;
    v.widgets.hovered.bg_fill = p.accent_soft;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.active.weak_bg_fill = p.accent_soft;
    v.widgets.active.bg_fill = p.accent_soft;
    v.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.open.weak_bg_fill = p.accent_soft;
    v
}

/// Aplica la paleta y las métricas compactas a ambos temas de egui y activa el elegido.
pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
    for (theme, pal) in [(Theme::Light, Palette::light()), (Theme::Dark, Palette::dark())] {
        ctx.set_visuals_of(theme, visuals_for(&pal));
        ctx.style_mut_of(theme, |s| {
            s.spacing.item_spacing = egui::vec2(6.0, 4.0);
            s.spacing.button_padding = egui::vec2(6.0, 2.0);
            s.spacing.interact_size.y = 20.0;
            // Es el tope de alto de las listas que se despliegan; con los 400 de egui no caben
            // las 21 opciones de una columna al pegar (C‑04).
            s.spacing.default_area_size.y = 600.0;
            s.spacing.menu_margin = Margin::same(4);
            s.spacing.window_margin = Margin::same(10);
            s.text_styles = [
                (TextStyle::Small, FontId::new(10.5, FontFamily::Proportional)),
                (TextStyle::Body, FontId::new(12.5, FontFamily::Proportional)),
                (TextStyle::Button, FontId::new(12.5, FontFamily::Proportional)),
                (TextStyle::Heading, FontId::new(16.0, FontFamily::Proportional)),
                (TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace)),
            ]
            .into();
        });
    }
    ctx.set_theme(match mode {
        ThemeMode::Light => Theme::Light,
        ThemeMode::Dark => Theme::Dark,
    });
}
