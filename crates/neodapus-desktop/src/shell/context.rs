//! Panel contextual inferior: detalle del renglón activo, matriz, generadores,
//! notas, validaciones y mensajes.

use egui::{Grid, RichText};
use neodapus_app::{Command, MessageLevel, Severity};
use neodapus_domain::{NodeField, NodeValue};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::drafts::{DraftScope, NoteDraft};
use crate::state::ContextTab;
use crate::widgets::stage_badge;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    // En pantallas bajas el panel no puede comerse la hoja: máximo 40 % del alto.
    let max_h = (ui.ctx().content_rect().height() * 0.4).clamp(120.0, 520.0);
    egui::Panel::bottom("context_panel")
        .resizable(true)
        .default_size(250.0_f32.min(max_h))
        .size_range(90.0..=max_h)
        .frame(
            egui::Frame::new()
                .fill(pal.surface)
                .inner_margin(egui::Margin::same(6))
                .stroke(egui::Stroke::new(1.0, pal.border)),
        )
        .show(ui, |ui| {
            let edge = egui::pos2(ui.max_rect().center().x, ui.max_rect().top() - 6.0);
            crate::script::mark(ui.ctx(), "panel.borde", egui::Rect::from_center_size(edge, egui::Vec2::ZERO));
            // Lo del concepto no existe en una biblioteca.
            let library = app.in_library();
            let shown = |t: &ContextTab| !library || !t.is_of_the_sheet();
            if !shown(&app.prefs.context_tab) {
                app.prefs.context_tab = ContextTab::Prices;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for t in ContextTab::ALL.into_iter().filter(shown) {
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
                    let r = ui.selectable_label(app.prefs.context_tab == t, RichText::new(label).size(11.5));
                    crate::script::mark(ui.ctx(), format!("panel.{}", t.label()), r.rect);
                    if r.clicked() {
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
            // El contenido se desplaza dentro de lo que queda del panel: si lo rebasara, el
            // panel crecería sobre el área de vistas y sus pestañas quedarían tapadas (N-03).
            let height = ui.available_height();
            crate::script::mark(ui.ctx(), "panel.contenido", ui.available_rect_before_wrap());
            match app.prefs.context_tab {
                ContextTab::Breakdown => scroll().show(ui, |ui| breakdown(app, ui, height)).inner,
                ContextTab::Detail => detail(app, ui),
                ContextTab::Takeoff => {
                    let what = "Números generadores del concepto: operaciones lineales, áreas, volúmenes y piezas.";
                    scroll().show(ui, |ui| pending(app, ui, neodapus_app::Stage::M1_9, what));
                }
                ContextTab::Notes => scroll().show(ui, |ui| notes(app, ui)).inner,
                ContextTab::Prices => {
                    scroll().show(ui, |ui| crate::views::purchasing::history::prices_tab(app, ui)).inner
                }
                ContextTab::Quotes => {
                    scroll().show(ui, |ui| crate::views::purchasing::history::quotes_tab(app, ui)).inner
                }
                ContextTab::Validation => validation(app, ui),
                ContextTab::Messages => messages(app, ui),
            }
            // Una pestaña con poco contenido no encoge el panel para las demás (N-10).
            ui.take_available_space();
        });
}

/// Desplazamiento vertical que cabe en cualquier alto.
fn scroll() -> egui::ScrollArea {
    egui::ScrollArea::vertical().auto_shrink([false, false]).min_scrolled_height(0.0)
}

fn pending(app: &NeoApp, ui: &mut egui::Ui, stage: neodapus_app::Stage, what: &str) {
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
    scroll().show(ui, |ui| {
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
            ui.label(RichText::new(t.amount(id).format(r.amount_decimals, r.strategy)).strong());
            k(ui, "% del costo directo");
            ui.label(t.share_percent(id).map(|p| format!("{p} %")).unwrap_or_else(|| "—".into()));
            ui.end_row();
            if !n.is_group() {
                k(ui, "Unidad");
                ui.label(&n.unit);
                k(ui, "Cantidad");
                ui.label(n.quantity.format(r.quantity_decimals, r.strategy));
                ui.end_row();
                k(ui, "Precio unitario");
                ui.label(n.unit_price.format(r.unit_price_decimals, r.strategy));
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
    // Con una nota escrita y sin aplicar, se pregunta antes de mostrar la de otro renglón
    // (N-06). Mientras tanto se sigue viendo la que se escribió.
    let written = app.views.notes.as_ref().map(|n| n.id).filter(|id| app.views.budget.active != Some(*id));
    let waiting = written.filter(|_| app.asks_before_replacing(DraftScope::Note, Action::LeaveNote));
    let Some(id) = waiting.or(app.views.budget.active) else {
        ui.label(RichText::new("Seleccione un renglón para capturar sus notas.").color(pal.text_muted));
        return;
    };
    let Some(current) = app.session.as_ref().and_then(|s| s.doc().budget.get(id)).map(|n| n.notes.clone()) else {
        return;
    };
    let text_id = egui::Id::unique("notas_del_renglon");
    // Otro renglón, o la nota cambió por fuera (deshacer) sin nada escrito aquí.
    if app.views.notes.as_ref().is_none_or(|n| n.id != id || (n.text == n.original && n.original != current)) {
        crate::widgets::forget_undo(ui.ctx(), text_id);
        app.views.notes = Some(NoteDraft { id, text: current.clone(), original: current.clone() });
    }
    let mut save = false;
    if let Some(NoteDraft { text: buf, .. }) = app.views.notes.as_mut() {
        let r = ui.add(
            egui::TextEdit::multiline(buf)
                .id(text_id)
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .hint_text("Notas del renglón (se guardan con la obra)"),
        );
        crate::script::mark(ui.ctx(), "notas.texto", r.rect);
        ui.horizontal(|ui| {
            let changed = *buf != current;
            let apply = ui.add_enabled(changed, egui::Button::new("Aplicar nota"));
            crate::script::mark(ui.ctx(), "notas.aplicar", apply.rect);
            if apply.clicked() {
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
    if save
        && let Some(n) = app.views.notes.clone()
        && app
            .execute(Command::SetField { id, field: NodeField::Notes, value: NodeValue::Text(n.text.clone()) })
            .is_some()
    {
        app.views.notes = Some(NoteDraft { original: n.text.clone(), ..n });
    }
}

fn validation(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(s) = app.session.as_ref() else { return };
    if !s.is_library() {
        let r = ui.small_button("Depurar catálogo…");
        crate::script::mark(ui.ctx(), "validacion.depurar", r.rect);
        if r.on_hover_text("Quitar los recursos que no se usan en la obra; usted marca cuáles").clicked() {
            app.queue.push(Action::Purge);
        }
    }
    if s.issues().is_empty() {
        crate::widgets::icon_text(
            ui,
            crate::icons::Icon::Check,
            pal.ok,
            RichText::new(if s.is_library() { "Sin observaciones." } else { "El presupuesto no tiene observaciones." })
                .color(pal.ok),
        );
        return;
    }
    let mut goto = None;
    scroll().show(ui, |ui| {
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
    scroll().stick_to_bottom(true).show(ui, |ui| {
        for m in app.log.items() {
            let c = match m.level {
                MessageLevel::Error => pal.error,
                MessageLevel::Warning => pal.warn,
                MessageLevel::Success => pal.ok,
                MessageLevel::Info => pal.text,
            };
            // Un aviso largo, como el de otra sesión, ocupa los renglones que necesite (F-08).
            ui.horizontal_top(|ui| {
                ui.label(RichText::new(m.at.format("%H:%M:%S").to_string()).monospace().color(pal.text_muted));
                ui.label(RichText::new(m.level.label()).small().color(c));
                let r = ui.add(egui::Label::new(RichText::new(&m.text).color(c)).wrap());
                crate::script::mark(ui.ctx(), "mensajes.ultimo", r.rect);
            });
        }
    });
}

/// Desglose del concepto activo: fichas por tipo de insumo con su subtotal y
/// la tabla de insumos de la matriz. En M1.0 no hay matrices: se muestra la
/// estructura sin cifras y el precio unitario capturado del concepto.
fn breakdown(app: &mut NeoApp, ui: &mut egui::Ui, height: f32) {
    use crate::icons::{self, Icon};
    use neodapus_domain::ResourceKind as K;
    let pal = app.palette;
    let Some(s) = app.session.as_ref() else { return };
    let node = app.views.budget.active.and_then(|id| s.doc().budget.get(id)).cloned();
    let rounding = s.doc().info.rounding;

    // Fichas por tipo de insumo.
    let tabs: [(Option<K>, &str, Icon); 9] = [
        (None, "Todos", Icon::Family),
        (Some(K::Material), "Materiales", Icon::Brick),
        (Some(K::Labor), "Mano de obra", Icon::Worker),
        (Some(K::Tool), "Herramienta", Icon::Wrench),
        (Some(K::Equipment), "Equipo", Icon::Machine),
        (Some(K::Auxiliary), "Auxiliares", Icon::Flask),
        (Some(K::Matrix), "Matrices", Icon::Matrix),
        (Some(K::Freight), "Fletes", Icon::Truck),
        (Some(K::Subcontract), "Trabajos", Icon::Hammer),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (kind, label, glyph) in tabs {
            let selected = app.views.breakdown_kind == kind;
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(78.0, 56.0), egui::Sense::click());
            if selected {
                ui.painter().rect(
                    rect,
                    3.0,
                    pal.accent_soft,
                    egui::Stroke::new(1.0, pal.accent),
                    egui::StrokeKind::Inside,
                );
            } else if resp.hovered() {
                ui.painter().rect_filled(rect, 3.0, pal.surface_alt);
            }
            let p = ui.painter();
            p.text(
                rect.center_top() + egui::vec2(0.0, 9.0),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(11.0),
                pal.text,
            );
            // Sin matriz no hay subtotal: se muestra «—», nunca un cero inventado.
            p.text(
                rect.center_top() + egui::vec2(0.0, 22.0),
                egui::Align2::CENTER_CENTER,
                "—",
                egui::FontId::proportional(11.0),
                pal.text_muted,
            );
            icons::paint(
                p,
                egui::Rect::from_center_size(rect.center_bottom() - egui::vec2(0.0, 13.0), egui::vec2(20.0, 20.0)),
                glyph,
                pal.accent,
            );
            if resp.on_hover_text(format!("{label}: subtotal disponible cuando exista la matriz (M1.3)")).clicked() {
                app.views.breakdown_kind = kind;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (g, tip) in [
                (Icon::Delete, "Quitar insumo de la matriz"),
                (Icon::AddRow, "Insertar insumo (F5)"),
                (Icon::Down, "Bajar insumo"),
                (Icon::Up, "Subir insumo"),
            ] {
                crate::widgets::tool_button(ui, &pal, g, false, &format!("{tip} · disponible en M1.3"));
            }
        });
    });

    // Concepto activo.
    let heading = match &node {
        Some(n) if !n.is_group() => format!(
            "{}  {} · PU capturado {} · sin matriz",
            n.code,
            n.description.chars().take(90).collect::<String>(),
            n.unit_price.format(rounding.unit_price_decimals, rounding.strategy)
        ),
        Some(n) => format!("{}  {} · los agrupadores no tienen matriz", n.code, n.description),
        None => "Seleccione un concepto del presupuesto para ver su desglose.".to_string(),
    };
    ui.label(RichText::new(heading).small().color(pal.text_muted));

    // Tabla de insumos de la matriz (estructura de M1.3, vacía en M1.0).
    use egui_extras::{Column, TableBuilder};
    let table = (height - ui.min_rect().height() - 30.0).max(40.0);
    TableBuilder::new(ui)
        .id_salt("breakdown_table")
        .min_scrolled_height(0.0)
        .max_scroll_height(table)
        .striped(true)
        .resizable(true)
        .auto_shrink([false, false])
        .column(Column::exact(28.0))
        .column(Column::initial(80.0))
        .column(Column::remainder().at_least(200.0))
        .column(Column::initial(60.0))
        .column(Column::initial(90.0))
        .column(Column::initial(90.0))
        .column(Column::initial(100.0))
        .column(Column::initial(100.0))
        .column(Column::initial(90.0))
        .header(22.0, |mut h| {
            for t in ["#", "Clave", "Descripción", "Unidad", "Cantidad", "Rendimiento", "Costo unitario", "Total", "Define rend."] {
                h.col(|ui| {
                    ui.label(RichText::new(t).strong().size(11.5).color(pal.text));
                });
            }
        })
        .body(|mut body| {
            body.row(26.0, |mut row| {
                row.col(|_ui| {});
                row.col(|_ui| {});
                row.col(|ui| {
                    ui.label(
                        RichText::new("Las matrices de precio unitario llegan en M1.3; aquí aparecerán sus insumos con cantidad, rendimiento y costo.")
                            .italics()
                            .color(pal.brand),
                    );
                });
                for _ in 0..6 {
                    row.col(|_ui| {});
                }
            });
        });
}
