//! Juego de íconos propio de NEODAPUS, dibujado con primitivas vectoriales.
//!
//! Son íconos de trazo uniforme (1.4 px a 18 px), originales y provisionales
//! hasta el diseño de identidad definitivo. No dependen de fuentes de
//! símbolos ni de recursos gráficos de terceros.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    New,
    Open,
    Save,
    SaveAs,
    Close,
    Undo,
    Redo,
    Search,
    AddRow,
    AddGroup,
    Delete,
    Up,
    Down,
    Indent,
    Outdent,
    Expand,
    Collapse,
    Copy,
    Paste,
    Columns,
    Check,
    Settings,
    Backup,
    Restore,
    Table,
    Matrix,
    Basic,
    People,
    Worker,
    Machine,
    Calendar,
    Gantt,
    Supply,
    CriticalPath,
    Percent,
    Report,
    Print,
    Pdf,
    Excel,
    Word,
    Chart,
    Ruler,
    Pencil,
    Currency,
    Refresh,
    Formula,
    Import,
    PanelLeft,
    PanelBottom,
    Theme,
    Keyboard,
    Messages,
    Info,
    Warning,
    Error,
    Brick,
    Wrench,
    Flask,
    Truck,
    Hammer,
    Family,
    Library,
    Broom,
    Equal,
    Building,
    Bank,
    Balance,
    Growth,
    Parametric,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Dot,
    Project,
    Filter,
    Cut,
    Help,
    Exit,
    Lock,
    Wrap,
    Levels,
    Folder,
    Grip,
    Paperclip,
}

/// Mapea coordenadas normalizadas (0..1) al rectángulo del ícono.
struct Pen<'a> {
    p: &'a Painter,
    r: Rect,
    s: Stroke,
    c: Color32,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.r.left() + x * self.r.width(), self.r.top() + y * self.r.height())
    }
    fn line(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|(x, y)| self.at(*x, *y)).collect();
        self.p.add(Shape::line(v, self.s));
    }
    fn closed(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|(x, y)| self.at(*x, *y)).collect();
        self.p.add(Shape::closed_line(v, self.s));
    }
    fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.p.rect_stroke(Rect::from_min_max(self.at(x0, y0), self.at(x1, y1)), 1.5, self.s, egui::StrokeKind::Middle);
    }
    fn fill(&self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.p.rect_filled(Rect::from_min_max(self.at(x0, y0), self.at(x1, y1)), 1.0, self.c);
    }
    fn circle(&self, x: f32, y: f32, r: f32) {
        self.p.circle_stroke(self.at(x, y), r * self.r.width(), self.s);
    }
    fn disc(&self, x: f32, y: f32, r: f32) {
        self.p.circle_filled(self.at(x, y), r * self.r.width(), self.c);
    }
    fn arc(&self, cx: f32, cy: f32, rad: f32, a0: f32, a1: f32) -> Vec<(f32, f32)> {
        let n = 14;
        (0..=n)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                (cx + rad * a.cos(), cy + rad * a.sin())
            })
            .collect()
    }
    fn text(&self, x: f32, y: f32, t: &str, size: f32) {
        self.p.text(
            self.at(x, y),
            egui::Align2::CENTER_CENTER,
            t,
            egui::FontId::proportional(size * self.r.height()),
            self.c,
        );
    }
    fn page(&self) {
        self.line(&[
            (0.62, 0.08),
            (0.2, 0.08),
            (0.2, 0.92),
            (0.8, 0.92),
            (0.8, 0.26),
            (0.62, 0.08),
            (0.62, 0.26),
            (0.8, 0.26),
        ]);
    }
    fn folder(&self) {
        self.closed(&[(0.08, 0.22), (0.4, 0.22), (0.48, 0.32), (0.92, 0.32), (0.92, 0.82), (0.08, 0.82)]);
    }
    fn arrow_head(&self, tip: (f32, f32), dir: (f32, f32), size: f32) {
        let (dx, dy) = dir;
        let len = (dx * dx + dy * dy).sqrt().max(1e-3);
        let (ux, uy) = (dx / len, dy / len);
        let (px, py) = (-uy, ux);
        let b = (tip.0 - ux * size, tip.1 - uy * size);
        self.line(&[
            (b.0 + px * size * 0.7, b.1 + py * size * 0.7),
            tip,
            (b.0 - px * size * 0.7, b.1 - py * size * 0.7),
        ]);
    }
}

/// Dibuja el ícono en `rect` con el color dado.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let w = (rect.width() / 12.5).clamp(1.0, 2.2);
    let pen = Pen { p: painter, r: rect, s: Stroke::new(w, color), c: color };
    use std::f32::consts::PI;
    match icon {
        Icon::New => {
            pen.page();
            pen.line(&[(0.5, 0.48), (0.5, 0.76)]);
            pen.line(&[(0.36, 0.62), (0.64, 0.62)]);
        }
        Icon::Open => {
            pen.folder();
            pen.line(&[(0.08, 0.82), (0.22, 0.48), (0.98, 0.48), (0.92, 0.82)]);
        }
        Icon::Save | Icon::SaveAs => {
            pen.closed(&[(0.12, 0.12), (0.74, 0.12), (0.88, 0.26), (0.88, 0.88), (0.12, 0.88)]);
            pen.rect(0.3, 0.12, 0.66, 0.36);
            pen.rect(0.26, 0.56, 0.74, 0.88);
            if icon == Icon::SaveAs {
                pen.line(&[(0.62, 0.98), (0.98, 0.62)]);
            }
        }
        Icon::Close => {
            pen.line(&[(0.25, 0.25), (0.75, 0.75)]);
            pen.line(&[(0.75, 0.25), (0.25, 0.75)]);
        }
        Icon::Undo | Icon::Redo => {
            let pts = pen.arc(0.5, 0.56, 0.3, PI * 1.05, PI * 2.1);
            let pts: Vec<(f32, f32)> =
                if icon == Icon::Redo { pts.iter().map(|(x, y)| (1.0 - x, *y)).collect() } else { pts };
            pen.line(&pts);
            let start = pts[0];
            let dir = (0.0, 1.0);
            pen.arrow_head((start.0, start.1 + 0.02), dir, 0.16);
        }
        Icon::Search => {
            pen.circle(0.42, 0.42, 0.24);
            pen.line(&[(0.6, 0.6), (0.88, 0.88)]);
        }
        Icon::AddRow => {
            pen.rect(0.08, 0.2, 0.7, 0.42);
            pen.rect(0.08, 0.58, 0.7, 0.8);
            pen.line(&[(0.84, 0.56), (0.84, 0.86)]);
            pen.line(&[(0.7, 0.71), (0.98, 0.71)]);
        }
        Icon::AddGroup => {
            pen.folder();
            pen.line(&[(0.5, 0.44), (0.5, 0.72)]);
            pen.line(&[(0.36, 0.58), (0.64, 0.58)]);
        }
        Icon::Delete => {
            pen.line(&[(0.14, 0.24), (0.86, 0.24)]);
            pen.line(&[(0.38, 0.24), (0.4, 0.12), (0.6, 0.12), (0.62, 0.24)]);
            pen.closed(&[(0.22, 0.24), (0.28, 0.9), (0.72, 0.9), (0.78, 0.24)]);
            pen.line(&[(0.42, 0.4), (0.43, 0.76)]);
            pen.line(&[(0.58, 0.4), (0.57, 0.76)]);
        }
        Icon::Up | Icon::Down => {
            let (a, b) = if icon == Icon::Up { (0.84, 0.16) } else { (0.16, 0.84) };
            pen.line(&[(0.5, a), (0.5, b)]);
            pen.arrow_head((0.5, b), (0.0, b - a), 0.24);
        }
        Icon::Indent | Icon::Outdent => {
            for y in [0.18, 0.82] {
                pen.line(&[(0.1, y), (0.9, y)]);
            }
            pen.line(&[(0.5, 0.4), (0.9, 0.4)]);
            pen.line(&[(0.5, 0.6), (0.9, 0.6)]);
            if icon == Icon::Indent {
                pen.line(&[(0.08, 0.5), (0.36, 0.5)]);
                pen.arrow_head((0.36, 0.5), (1.0, 0.0), 0.12);
            } else {
                pen.line(&[(0.36, 0.5), (0.08, 0.5)]);
                pen.arrow_head((0.08, 0.5), (-1.0, 0.0), 0.12);
            }
        }
        Icon::Expand | Icon::Collapse => {
            pen.rect(0.14, 0.14, 0.86, 0.86);
            pen.line(&[(0.32, 0.5), (0.68, 0.5)]);
            if icon == Icon::Expand {
                pen.line(&[(0.5, 0.32), (0.5, 0.68)]);
            }
        }
        Icon::Copy => {
            pen.rect(0.3, 0.3, 0.88, 0.9);
            pen.line(&[(0.14, 0.7), (0.14, 0.1), (0.66, 0.1), (0.66, 0.2)]);
        }
        Icon::Paste => {
            pen.rect(0.16, 0.16, 0.84, 0.92);
            pen.rect(0.34, 0.08, 0.66, 0.24);
            pen.line(&[(0.32, 0.46), (0.68, 0.46)]);
            pen.line(&[(0.32, 0.64), (0.68, 0.64)]);
        }
        Icon::Columns => {
            pen.rect(0.1, 0.16, 0.9, 0.84);
            pen.line(&[(0.36, 0.16), (0.36, 0.84)]);
            pen.line(&[(0.63, 0.16), (0.63, 0.84)]);
            pen.line(&[(0.1, 0.34), (0.9, 0.34)]);
        }
        Icon::Check => pen.line(&[(0.14, 0.52), (0.4, 0.78), (0.88, 0.24)]),
        Icon::Settings => {
            pen.circle(0.5, 0.5, 0.18);
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                pen.line(&[(0.5 + 0.28 * a.cos(), 0.5 + 0.28 * a.sin()), (0.5 + 0.42 * a.cos(), 0.5 + 0.42 * a.sin())]);
            }
        }
        Icon::Backup => {
            pen.line(
                &pen.arc(0.5, 0.24, 0.34, 0.0, 2.0 * PI)
                    .iter()
                    .map(|(x, y)| (*x, 0.24 + (y - 0.24) * 0.35))
                    .collect::<Vec<_>>(),
            );
            pen.line(&[(0.16, 0.24), (0.16, 0.78)]);
            pen.line(&[(0.84, 0.24), (0.84, 0.78)]);
            pen.line(
                &pen.arc(0.5, 0.78, 0.34, 0.0, PI)
                    .iter()
                    .map(|(x, y)| (*x, 0.78 + (y - 0.78) * 0.35))
                    .collect::<Vec<_>>(),
            );
            pen.line(
                &pen.arc(0.5, 0.5, 0.34, 0.0, PI).iter().map(|(x, y)| (*x, 0.5 + (y - 0.5) * 0.35)).collect::<Vec<_>>(),
            );
        }
        Icon::Restore | Icon::Refresh => {
            let a = pen.arc(0.5, 0.5, 0.32, PI * 0.15, PI * 1.75);
            pen.line(&a);
            let end = *a.last().expect("arco");
            pen.arrow_head(end, (0.6, 0.1), 0.16);
        }
        Icon::Table => {
            pen.rect(0.1, 0.16, 0.9, 0.84);
            for y in [0.38, 0.6] {
                pen.line(&[(0.1, y), (0.9, y)]);
            }
            pen.line(&[(0.4, 0.16), (0.4, 0.84)]);
        }
        Icon::Matrix | Icon::Parametric => {
            pen.rect(0.12, 0.12, 0.88, 0.88);
            for t in [0.37, 0.63] {
                pen.line(&[(0.12, t), (0.88, t)]);
                pen.line(&[(t, 0.12), (t, 0.88)]);
            }
            pen.fill(0.12, 0.12, 0.37, 0.37);
            if icon == Icon::Parametric {
                pen.fill(0.63, 0.63, 0.88, 0.88);
            }
        }
        Icon::Basic => {
            pen.rect(0.1, 0.1, 0.9, 0.9);
            pen.rect(0.32, 0.32, 0.68, 0.68);
        }
        Icon::People | Icon::Worker => {
            pen.circle(0.36, 0.32, 0.13);
            pen.line(&pen.arc(0.36, 0.86, 0.26, PI, 2.0 * PI));
            if icon == Icon::People {
                pen.circle(0.7, 0.36, 0.11);
                pen.line(&pen.arc(0.72, 0.86, 0.2, PI * 1.1, 2.0 * PI));
            } else {
                pen.line(&[(0.18, 0.24), (0.54, 0.24)]);
            }
        }
        Icon::Machine => {
            pen.rect(0.1, 0.42, 0.64, 0.7);
            pen.line(&[(0.36, 0.42), (0.4, 0.2), (0.6, 0.2), (0.64, 0.42)]);
            pen.line(&[(0.64, 0.56), (0.9, 0.3), (0.94, 0.5)]);
            pen.circle(0.24, 0.8, 0.09);
            pen.circle(0.52, 0.8, 0.09);
        }
        Icon::Calendar => {
            pen.rect(0.12, 0.2, 0.88, 0.88);
            pen.line(&[(0.12, 0.4), (0.88, 0.4)]);
            pen.line(&[(0.32, 0.1), (0.32, 0.28)]);
            pen.line(&[(0.68, 0.1), (0.68, 0.28)]);
            pen.fill(0.56, 0.6, 0.72, 0.74);
        }
        Icon::Gantt => {
            pen.fill(0.1, 0.18, 0.5, 0.3);
            pen.fill(0.36, 0.44, 0.76, 0.56);
            pen.fill(0.56, 0.7, 0.92, 0.82);
            pen.line(&[(0.08, 0.08), (0.08, 0.92)]);
        }
        Icon::Supply => {
            pen.rect(0.08, 0.3, 0.6, 0.74);
            pen.closed(&[(0.6, 0.42), (0.8, 0.42), (0.92, 0.58), (0.92, 0.74), (0.6, 0.74)]);
            pen.circle(0.26, 0.82, 0.08);
            pen.circle(0.76, 0.82, 0.08);
        }
        Icon::Truck => {
            pen.rect(0.06, 0.26, 0.6, 0.7);
            pen.closed(&[(0.6, 0.38), (0.8, 0.38), (0.94, 0.54), (0.94, 0.7), (0.6, 0.7)]);
            pen.circle(0.24, 0.8, 0.09);
            pen.circle(0.76, 0.8, 0.09);
        }
        Icon::CriticalPath => {
            pen.circle(0.18, 0.5, 0.1);
            pen.circle(0.5, 0.24, 0.1);
            pen.circle(0.82, 0.5, 0.1);
            pen.line(&[(0.26, 0.44), (0.42, 0.3)]);
            pen.line(&[(0.58, 0.3), (0.74, 0.44)]);
            pen.line(&[(0.28, 0.5), (0.72, 0.5)]);
        }
        Icon::Percent => {
            pen.circle(0.3, 0.3, 0.11);
            pen.circle(0.7, 0.7, 0.11);
            pen.line(&[(0.78, 0.18), (0.22, 0.82)]);
        }
        Icon::Report | Icon::Pdf | Icon::Excel | Icon::Word => {
            pen.page();
            match icon {
                Icon::Pdf => pen.text(0.5, 0.62, "PDF", 0.26),
                Icon::Excel => pen.text(0.5, 0.62, "XLS", 0.26),
                Icon::Word => pen.text(0.5, 0.62, "DOC", 0.26),
                _ => {
                    for y in [0.46, 0.6, 0.74] {
                        pen.line(&[(0.32, y), (0.68, y)]);
                    }
                }
            }
        }
        Icon::Print => {
            pen.rect(0.28, 0.1, 0.72, 0.36);
            pen.rect(0.1, 0.36, 0.9, 0.7);
            pen.rect(0.28, 0.58, 0.72, 0.9);
        }
        Icon::Chart | Icon::Growth => {
            pen.line(&[(0.1, 0.1), (0.1, 0.9), (0.92, 0.9)]);
            if icon == Icon::Chart {
                pen.fill(0.22, 0.55, 0.34, 0.86);
                pen.fill(0.44, 0.35, 0.56, 0.86);
                pen.fill(0.66, 0.2, 0.78, 0.86);
            } else {
                pen.line(&[(0.18, 0.74), (0.42, 0.52), (0.58, 0.62), (0.88, 0.24)]);
                pen.arrow_head((0.88, 0.24), (1.0, -1.2), 0.14);
            }
        }
        Icon::Ruler => {
            pen.closed(&[(0.08, 0.66), (0.66, 0.08), (0.92, 0.34), (0.34, 0.92)]);
            for i in 1..5 {
                let t = i as f32 * 0.2;
                let (x, y) = (0.08 + 0.58 * t, 0.66 - 0.58 * t);
                pen.line(&[(x, y), (x + 0.1, y + 0.1)]);
            }
        }
        Icon::Pencil => {
            pen.closed(&[(0.14, 0.86), (0.2, 0.64), (0.7, 0.14), (0.86, 0.3), (0.36, 0.8)]);
            pen.line(&[(0.6, 0.24), (0.76, 0.4)]);
        }
        Icon::Currency => {
            pen.circle(0.5, 0.5, 0.4);
            pen.text(0.5, 0.52, "$", 0.56);
        }
        Icon::Formula => pen.text(0.5, 0.5, "fx", 0.62),
        Icon::Import => {
            pen.line(&[(0.32, 0.86), (0.32, 0.16)]);
            pen.arrow_head((0.32, 0.16), (0.0, -1.0), 0.16);
            pen.line(&[(0.68, 0.14), (0.68, 0.84)]);
            pen.arrow_head((0.68, 0.84), (0.0, 1.0), 0.16);
        }
        Icon::PanelLeft => {
            pen.rect(0.1, 0.16, 0.9, 0.84);
            pen.fill(0.1, 0.16, 0.36, 0.84);
        }
        Icon::PanelBottom => {
            pen.rect(0.1, 0.16, 0.9, 0.84);
            pen.fill(0.1, 0.6, 0.9, 0.84);
        }
        Icon::Theme => {
            pen.circle(0.5, 0.5, 0.36);
            let pts: Vec<Pos2> =
                pen.arc(0.5, 0.5, 0.36, -PI / 2.0, PI / 2.0).iter().map(|(x, y)| pen.at(*x, *y)).collect();
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Keyboard => {
            pen.rect(0.06, 0.26, 0.94, 0.76);
            for (x, y) in [(0.22, 0.42), (0.4, 0.42), (0.58, 0.42), (0.76, 0.42)] {
                pen.disc(x, y, 0.035);
            }
            pen.line(&[(0.26, 0.6), (0.74, 0.6)]);
        }
        Icon::Messages => {
            pen.closed(&[(0.1, 0.16), (0.9, 0.16), (0.9, 0.66), (0.44, 0.66), (0.26, 0.86), (0.28, 0.66), (0.1, 0.66)]);
        }
        Icon::Info => {
            pen.circle(0.5, 0.5, 0.4);
            pen.disc(0.5, 0.3, 0.05);
            pen.line(&[(0.5, 0.44), (0.5, 0.74)]);
        }
        Icon::Warning => {
            pen.closed(&[(0.5, 0.1), (0.92, 0.86), (0.08, 0.86)]);
            pen.line(&[(0.5, 0.38), (0.5, 0.62)]);
            pen.disc(0.5, 0.74, 0.04);
        }
        Icon::Error => {
            pen.circle(0.5, 0.5, 0.4);
            pen.line(&[(0.34, 0.34), (0.66, 0.66)]);
            pen.line(&[(0.66, 0.34), (0.34, 0.66)]);
        }
        Icon::Brick => {
            pen.rect(0.08, 0.2, 0.92, 0.8);
            pen.line(&[(0.08, 0.5), (0.92, 0.5)]);
            pen.line(&[(0.5, 0.2), (0.5, 0.5)]);
            pen.line(&[(0.3, 0.5), (0.3, 0.8)]);
            pen.line(&[(0.7, 0.5), (0.7, 0.8)]);
        }
        Icon::Wrench => {
            pen.line(&[(0.18, 0.82), (0.58, 0.42)]);
            pen.line(&pen.arc(0.68, 0.32, 0.2, PI * 0.75, PI * 2.25));
        }
        Icon::Flask => {
            pen.line(&[(0.38, 0.1), (0.62, 0.1)]);
            pen.closed(&[(0.42, 0.1), (0.42, 0.4), (0.16, 0.86), (0.84, 0.86), (0.58, 0.4), (0.58, 0.1)]);
            pen.line(&[(0.28, 0.66), (0.72, 0.66)]);
        }
        Icon::Hammer => {
            pen.closed(&[(0.18, 0.14), (0.72, 0.14), (0.72, 0.36), (0.18, 0.36)]);
            pen.line(&[(0.48, 0.36), (0.48, 0.9)]);
        }
        Icon::Family => {
            pen.rect(0.36, 0.08, 0.64, 0.3);
            pen.rect(0.08, 0.66, 0.36, 0.9);
            pen.rect(0.64, 0.66, 0.92, 0.9);
            pen.line(&[(0.5, 0.3), (0.5, 0.48), (0.22, 0.48), (0.22, 0.66)]);
            pen.line(&[(0.5, 0.48), (0.78, 0.48), (0.78, 0.66)]);
        }
        Icon::Broom => {
            pen.line(&[(0.78, 0.1), (0.48, 0.5)]);
            pen.closed(&[(0.42, 0.44), (0.58, 0.56), (0.42, 0.9), (0.12, 0.7)]);
        }
        Icon::Equal => {
            pen.line(&[(0.18, 0.38), (0.82, 0.38)]);
            pen.line(&[(0.18, 0.62), (0.82, 0.62)]);
        }
        Icon::Building => {
            pen.rect(0.2, 0.1, 0.8, 0.9);
            for y in [0.26, 0.44, 0.62] {
                pen.fill(0.32, y, 0.44, y + 0.08);
                pen.fill(0.56, y, 0.68, y + 0.08);
            }
            pen.line(&[(0.44, 0.9), (0.44, 0.76), (0.56, 0.76), (0.56, 0.9)]);
        }
        Icon::Bank => {
            pen.closed(&[(0.08, 0.32), (0.5, 0.1), (0.92, 0.32)]);
            for x in [0.22, 0.41, 0.59, 0.78] {
                pen.line(&[(x, 0.38), (x, 0.78)]);
            }
            pen.line(&[(0.08, 0.88), (0.92, 0.88)]);
        }
        // Lomos de libros en un estante.
        Icon::Paperclip => {
            pen.line(&[
                (0.72, 0.3),
                (0.4, 0.66),
                (0.3, 0.62),
                (0.3, 0.52),
                (0.62, 0.17),
                (0.8, 0.18),
                (0.86, 0.36),
                (0.46, 0.82),
                (0.26, 0.86),
                (0.13, 0.7),
                (0.16, 0.5),
                (0.48, 0.14),
            ]);
        }
        Icon::Library => {
            pen.rect(0.12, 0.16, 0.32, 0.86);
            pen.rect(0.32, 0.28, 0.5, 0.86);
            pen.closed(&[(0.56, 0.3), (0.72, 0.24), (0.92, 0.8), (0.76, 0.86)]);
        }
        Icon::Balance => {
            pen.line(&[(0.5, 0.12), (0.5, 0.88)]);
            pen.line(&[(0.3, 0.88), (0.7, 0.88)]);
            pen.line(&[(0.14, 0.24), (0.86, 0.24)]);
            pen.line(&[(0.14, 0.24), (0.04, 0.54), (0.24, 0.54), (0.14, 0.24)]);
            pen.line(&[(0.86, 0.24), (0.76, 0.54), (0.96, 0.54), (0.86, 0.24)]);
        }
        Icon::ChevronRight => pen.line(&[(0.36, 0.2), (0.66, 0.5), (0.36, 0.8)]),
        Icon::ChevronDown => pen.line(&[(0.2, 0.36), (0.5, 0.66), (0.8, 0.36)]),
        Icon::ChevronUp => pen.line(&[(0.2, 0.64), (0.5, 0.34), (0.8, 0.64)]),
        Icon::Dot => pen.disc(0.5, 0.5, 0.1),
        Icon::Project => {
            pen.closed(&[(0.1, 0.9), (0.1, 0.44), (0.5, 0.14), (0.9, 0.44), (0.9, 0.9)]);
            pen.rect(0.4, 0.6, 0.6, 0.9);
        }
        Icon::Filter => {
            pen.closed(&[(0.1, 0.16), (0.9, 0.16), (0.58, 0.52), (0.58, 0.86), (0.42, 0.76), (0.42, 0.52)]);
        }
        Icon::Cut => {
            pen.circle(0.28, 0.76, 0.14);
            pen.circle(0.72, 0.76, 0.14);
            pen.line(&[(0.36, 0.64), (0.78, 0.1)]);
            pen.line(&[(0.64, 0.64), (0.22, 0.1)]);
        }
        Icon::Help => {
            pen.circle(0.5, 0.5, 0.4);
            pen.text(0.5, 0.52, "?", 0.62);
        }
        Icon::Exit => {
            pen.line(&[(0.56, 0.12), (0.16, 0.12), (0.16, 0.88), (0.56, 0.88)]);
            pen.line(&[(0.4, 0.5), (0.92, 0.5)]);
            pen.arrow_head((0.92, 0.5), (1.0, 0.0), 0.16);
        }
        Icon::Lock => {
            pen.rect(0.2, 0.46, 0.8, 0.88);
            let pts = pen.arc(0.5, 0.46, 0.2, PI, PI * 2.0);
            pen.line(&pts);
        }
        Icon::Wrap => {
            pen.line(&[(0.1, 0.22), (0.9, 0.22)]);
            pen.line(&[(0.1, 0.5), (0.78, 0.5)]);
            let pts = pen.arc(0.78, 0.64, 0.14, -PI / 2.0, PI / 2.0);
            pen.line(&pts);
            pen.line(&[(0.78, 0.78), (0.5, 0.78)]);
            pen.arrow_head((0.5, 0.78), (-1.0, 0.0), 0.12);
            pen.line(&[(0.1, 0.78), (0.32, 0.78)]);
        }
        Icon::Levels => {
            pen.line(&[(0.1, 0.2), (0.5, 0.2)]);
            pen.line(&[(0.3, 0.45), (0.7, 0.45)]);
            pen.line(&[(0.5, 0.7), (0.9, 0.7)]);
            pen.line(&[(0.18, 0.2), (0.18, 0.45), (0.3, 0.45)]);
            pen.line(&[(0.38, 0.45), (0.38, 0.7), (0.5, 0.7)]);
        }
        Icon::Folder => pen.folder(),
        Icon::Grip => {
            // Asa de arrastre: dos columnas de tres puntos.
            let rad = (rect.width() * 0.07).max(1.0);
            for x in [0.38, 0.62] {
                for y in [0.25, 0.5, 0.75] {
                    painter.circle_filled(pen.at(x, y), rad, color);
                }
            }
        }
    }
    let _ = vec2;
}

/// Reserva espacio y dibuja un ícono de `size` px.
pub fn icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect, icon, color);
    }
    resp
}

/// Botón con ícono, sin marco; resaltado al pasar el ratón.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    enabled: bool,
    color: Color32,
    hover_bg: Color32,
    tooltip: &str,
) -> egui::Response {
    let pad = 4.0;
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(size + 2.0 * pad, size + 2.0 * pad),
        if enabled { egui::Sense::click() } else { egui::Sense::hover() },
    );
    if ui.is_rect_visible(rect) {
        if enabled && resp.hovered() {
            ui.painter().rect_filled(rect, 3.0, hover_bg);
        }
        let c = if enabled { color } else { color.gamma_multiply(0.35) };
        paint(ui.painter(), rect.shrink(pad), icon, c);
    }
    resp.on_hover_text(tooltip)
}

/// Ícono propio de cada vista (árbol del explorador y pestañas).
pub fn view_icon(view: neodapus_app::ViewId) -> Icon {
    use neodapus_app::ViewId as V;
    use neodapus_domain::ResourceKind as K;
    match view {
        V::Start => Icon::Project,
        V::Messages => Icon::Messages,
        V::BudgetSheet => Icon::Table,
        V::BudgetAnalysis => Icon::Chart,
        V::BudgetVersions => Icon::Report,
        V::ConceptBreakdown(_) => Icon::Matrix,
        V::ProjectLibrary => Icon::Folder,
        V::ConceptCatalog => Icon::Columns,
        V::AllResources => Icon::Family,
        V::Catalog(K::Material) => Icon::Brick,
        V::Catalog(K::Labor) => Icon::Worker,
        V::Catalog(K::Tool) => Icon::Wrench,
        V::Catalog(K::Equipment) => Icon::Machine,
        V::Catalog(K::Auxiliary) => Icon::Flask,
        V::Catalog(K::Matrix) => Icon::Matrix,
        V::Catalog(K::Freight) => Icon::Truck,
        V::Catalog(K::Subcontract) => Icon::Hammer,
        V::ReferenceLibrary => Icon::Library,
        V::Families => Icon::Family,
        V::Duplicates => Icon::Equal,
        V::CostFormulas => Icon::Formula,
        V::Suppliers => Icon::Truck,
        V::Quotes => Icon::Report,
        V::QuoteComparison => Icon::Balance,
        V::ResourceExplosion => Icon::Import,
        V::ResourceLoad => Icon::Chart,
        V::MatrixEditor => Icon::Matrix,
        V::LaborFactor => Icon::People,
        V::Crews => Icon::Worker,
        V::HourlyCost => Icon::Machine,
        V::PriceFooter => Icon::Percent,
        V::Indirects => Icon::Building,
        V::IndirectStaff => Icon::People,
        V::Financing => Icon::Bank,
        V::Profit => Icon::Growth,
        V::AdditionalCharges => Icon::Balance,
        V::OverheadSummary => Icon::Percent,
        V::Calendar => Icon::Calendar,
        V::Gantt => Icon::Gantt,
        V::SupplyProgram => Icon::Supply,
        V::ReportViewer => Icon::Report,
        V::ParametricMatrices => Icon::Parametric,
        V::QuantityTakeoff => Icon::Ruler,
        V::CadMeasure => Icon::Pencil,
        V::TwoCurrencies => Icon::Currency,
        V::PriceUpdate => Icon::Refresh,
        V::PriceAnalysis => Icon::Chart,
        V::CustomFields => Icon::Formula,
        V::ImportExport => Icon::Import,
        V::Estimates => Icon::Report,
        V::EstimateAnalysis => Icon::Chart,
        V::OffCatalogConcepts => Icon::AddRow,
        V::CostAdjustments => Icon::Refresh,
    }
}
