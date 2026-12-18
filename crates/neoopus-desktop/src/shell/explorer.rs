//! Explorador lateral: árbol del proyecto, explorador de vistas, de reportes
//! y de matrices paramétricas.

use egui::RichText;
use neoopus_app::ViewId;
use neoopus_app::views::ExplorerGroup;
use neoopus_domain::NodeId;

use crate::actions::Action;
use crate::app::NeoApp;
use crate::state::ExplorerTab;
use crate::widgets::{section, stage_badge};

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    egui::Panel::left("explorer")
        .resizable(true)
        .default_size(270.0)
        .size_range(180.0..=520.0)
        .frame(
            egui::Frame::new()
                .fill(pal.surface)
                .inner_margin(egui::Margin::same(6))
                .stroke(egui::Stroke::new(1.0, pal.border)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for t in ExplorerTab::ALL {
                    if ui.selectable_label(app.prefs.explorer_tab == t, RichText::new(t.label()).size(11.5)).clicked() {
                        app.prefs.explorer_tab = t;
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match app.prefs.explorer_tab {
                ExplorerTab::Project => project_tree(app, ui),
                ExplorerTab::Views => views_list(app, ui),
                ExplorerTab::Reports => reports_list(app, ui),
                ExplorerTab::Parametric => parametric(app, ui),
            });
        });
}

fn project_tree(app: &mut NeoApp, ui: &mut egui::Ui) {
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
        return;
    };
    let doc = s.doc();
    let totals = s.totals();
    section(ui, &pal, "Obra");
    let r = ui
        .horizontal(|ui| {
            crate::icons::icon(ui, crate::icons::Icon::Project, 14.0, pal.brand);
            ui.add(egui::Button::new(RichText::new(&doc.info.name).strong().color(pal.text)).frame(false).truncate())
        })
        .inner;
    if r.on_hover_text("Datos de la obra (Ctrl+P)").clicked() {
        app.queue.push(Action::ProjectParams);
    }
    section(ui, &pal, "Presupuesto");
    if ui.selectable_label(false, format!("Hoja de presupuesto  ·  {}", totals.direct_cost.format(2))).clicked() {
        app.queue.push(Action::OpenView(ViewId::BudgetSheet));
    }
    let active = app.views.budget.active;
    let mut clicked: Option<NodeId> = None;
    for id in doc.budget.preorder() {
        let Some(n) = doc.budget.get(id) else { continue };
        if !n.is_group() {
            continue;
        }
        let depth = doc.budget.depth(id);
        ui.horizontal(|ui| {
            ui.add_space(8.0 + depth as f32 * 12.0);
            let selected = active == Some(id);
            let text = RichText::new(format!("{}  {}", n.code, n.description)).color(if depth == 0 {
                pal.text
            } else {
                pal.text_muted
            });
            let r = ui.add(egui::Button::new(text).frame(false).selected(selected).truncate());
            if r.on_hover_text(format!("{} · {}", n.description, totals.amount(id).format(2))).clicked() {
                clicked = Some(id);
            }
        });
    }
    if let Some(id) = clicked {
        app.queue.push(Action::SelectNode(id));
    }
    section(ui, &pal, "Catálogos");
    for k in neoopus_domain::ResourceKind::ALL {
        let n = doc.resources.count_of(k);
        if ui.selectable_label(false, format!("{}  ({n})", k.catalog_label())).clicked() {
            app.queue.push(Action::OpenView(ViewId::Catalog(k)));
        }
    }
}

fn views_list(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let has = app.session.is_some();
    for g in ExplorerGroup::ALL {
        egui::CollapsingHeader::new(RichText::new(g.label()).strong())
            .id_salt(("views_group", g.label()))
            .default_open(true)
            .show(ui, |ui| {
                for v in ViewId::of_group(g) {
                    let info = v.info();
                    ui.horizontal(|ui| {
                        let enabled = has || !v.needs_project();
                        let r = ui
                            .add_enabled(enabled, egui::Button::new(info.title).frame(false))
                            .on_hover_text(info.purpose);
                        if r.clicked() {
                            app.queue.push(Action::OpenView(v));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            stage_badge(ui, &pal, info.stage);
                        });
                    });
                }
            });
    }
}

/// Reportes previstos para M1.8. Se listan para que el usuario vea el
/// alcance; ninguno genera un documento todavía.
const PLANNED_REPORTS: &[(&str, &str)] = &[
    ("Presupuesto", "Catálogo de conceptos"),
    ("Presupuesto", "Presupuesto por partidas"),
    ("Presupuesto", "Resumen por partidas"),
    ("Análisis", "Matrices de precios unitarios"),
    ("Análisis", "Explosión de insumos"),
    ("Análisis", "Listado de insumos por tipo"),
    ("Mano de obra", "Factor de salario real"),
    ("Mano de obra", "Integración de cuadrillas"),
    ("Maquinaria", "Análisis de costo horario"),
    ("Sobrecostos", "Indirectos, financiamiento y utilidad"),
    ("Programa", "Programa de obra"),
    ("Programa", "Programas de suministros"),
];

fn reports_list(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    ui.label(
        RichText::new("Explorador de reportes · pendiente de M1.8. Ningún reporte se genera todavía.")
            .color(pal.brand)
            .small(),
    );
    ui.add_space(4.0);
    let mut last = "";
    for (group, name) in PLANNED_REPORTS {
        if *group != last {
            section(ui, &pal, group);
            last = group;
        }
        ui.add_enabled(false, egui::Button::new(*name).frame(false))
            .on_disabled_hover_text("Disponible en M1.8 · Informes");
    }
    ui.add_space(6.0);
    if ui.add_enabled(app.session.is_some(), egui::Button::new("Abrir vista de informes")).clicked() {
        app.queue.push(Action::OpenView(ViewId::ReportViewer));
    }
}

fn parametric(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    ui.label(RichText::new("Explorador de matrices paramétricas · pendiente de M1.9.").color(pal.brand).small());
    ui.label(
        RichText::new(
            "Aquí se elegirá una familia de matriz, se ajustarán sus parámetros y se integrará al presupuesto.",
        )
        .color(pal.text_muted)
        .small(),
    );
    if ui.add_enabled(app.session.is_some(), egui::Button::new("Abrir vista de matrices paramétricas")).clicked() {
        app.queue.push(Action::OpenView(ViewId::ParametricMatrices));
    }
}
