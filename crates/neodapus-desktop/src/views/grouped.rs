//! «Explosión de insumos»: los insumos del catálogo agrupados por tipo (estructura de
//! M1.3, sin cantidades inventadas).

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::search::matches;
use neodapus_domain::{Catalog, Resource, ResourceColumn, ResourceKind};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::dialogs::resource::BASE_SALARY_ONLY;
use crate::icons::{self, Icon};
use crate::views::catalog::{CostCell, cost_cell, cost_ui};
use crate::widgets::stage_badge;

enum Row<'a> {
    Group { kind: ResourceKind, count: usize },
    Item(&'a Resource),
}

/// Renglones agrupados por tipo, respetando grupos contraídos y filtro.
fn build<'a>(
    catalog: &'a Catalog,
    filter: &str,
    collapsed: &std::collections::HashSet<ResourceKind>,
    kinds: &[ResourceKind],
) -> Vec<Row<'a>> {
    let mut out = Vec::new();
    for kind in kinds.iter().copied() {
        let mut list: Vec<&Resource> = catalog
            .resources
            .all()
            .iter()
            .filter(|r| r.kind == kind)
            .filter(|r| {
                let family = catalog.families.label(r.family);
                matches(filter, &format!("{} {} {} {family}", r.code, r.description, r.unit))
            })
            .collect();
        if list.is_empty() && !filter.trim().is_empty() {
            continue;
        }
        list.sort_by(|a, b| a.code.cmp(&b.code));
        out.push(Row::Group { kind, count: list.len() });
        if !collapsed.contains(&kind) {
            out.extend(list.into_iter().map(Row::Item));
        }
    }
    out
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc();
    let rounding = doc.info.rounding;
    let currencies = &doc.catalog.currencies;
    let direct_cost = session.totals().direct_cost.format(2, rounding.strategy);

    ui.horizontal(|ui| {
        ui.label(RichText::new("Explosión de insumos").strong());
        stage_badge(ui, &pal, neodapus_app::Stage::M1_3);
        ui.add(
            egui::TextEdit::singleline(&mut app.views.grouped_filter)
                .hint_text("Filtrar por clave, descripción, unidad o familia")
                .desired_width(280.0),
        );
        if ui.small_button("Expandir").clicked() {
            app.views.grouped_collapsed.clear();
        }
        if ui.small_button("Contraer").clicked() {
            app.views.grouped_collapsed = ResourceKind::ALL.into_iter().collect();
        }
        let excluded = ResourceKind::ALL.len() - app.views.explosion.include.len();
        let label =
            if excluded > 0 { format!("Opciones… ({excluded} tipo(s) excluidos)") } else { "Opciones…".into() };
        if ui.small_button(label).clicked() {
            app.queue.push(Action::ExplosionOptions);
        }
    });
    egui::Frame::new().fill(pal.pending_bg).inner_margin(egui::Margin::symmetric(8, 4)).corner_radius(3).show(ui, |ui| {
        ui.label(
            RichText::new("Pendiente de M1.3: la cantidad de cada insumo sale de las matrices × cantidades del presupuesto. Se muestran los insumos del catálogo con su costo; cantidad, importe y porcentaje quedan vacíos.")
                .small()
                .color(pal.brand),
        );
    });

    let kinds: Vec<ResourceKind> =
        ResourceKind::ALL.into_iter().filter(|k| app.views.explosion.include.contains(k)).collect();
    let rows = build(&doc.catalog, &app.views.grouped_filter, &app.views.grouped_collapsed, &kinds);
    let mut toggle: Option<ResourceKind> = None;
    let table_h = (ui.available_height() - 64.0).max(80.0);
    ui.allocate_ui(egui::vec2(ui.available_width(), table_h), |ui| {
        egui::ScrollArea::horizontal().id_salt("explosion_h").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_min_width(760.0);
            let cost = format!("Costo final {}", currencies.project.code);
            let cols = ["Clave", "Descripción", "Unidad", "Cantidad", &cost, "Importe", "Porcentaje"];
            // Un clic sobre un texto selecciona el renglón, no el texto.
            ui.style_mut().interaction.selectable_labels = false;
            let mut tb = TableBuilder::new(ui)
                .cell_layout(Layout::left_to_right(Align::Center))
                .id_salt("explosion")
                .striped(true)
                .resizable(true)
                .sense(Sense::click())
                .auto_shrink([false, false])
                .column(Column::initial(100.0))
                .column(Column::remainder().at_least(220.0).clip(true));
            for _ in 2..cols.len() {
                tb = tb.column(Column::initial(100.0).clip(true));
            }
            tb.header(22.0, |mut h| {
                for t in cols {
                    h.col(|ui| {
                        let r = ui.label(RichText::new(t).strong().size(11.5).color(pal.text));
                        if t == cost {
                            r.on_hover_text(format!(
                                "Costo base con sus fórmulas de costo. Mano de obra: {BASE_SALARY_ONLY}"
                            ));
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(22.0, rows.len(), |mut row| match &rows[row.index()] {
                    Row::Group { kind, count } => {
                        let collapsed = app.views.grouped_collapsed.contains(kind);
                        let mut clicked = false;
                        for i in 0..cols.len() {
                            let (_, resp) = row.col(|ui| {
                                let all = ui.max_rect().expand2(egui::vec2(4.0, 1.0));
                                ui.painter().rect_filled(all, 0.0, pal.group_row(0));
                                if i == 0 {
                                    ui.horizontal(|ui| {
                                        let icon = if collapsed { Icon::ChevronRight } else { Icon::ChevronDown };
                                        icons::icon(ui, icon, 10.0, pal.text_muted);
                                        ui.label(RichText::new("Tipo:").strong().color(pal.text));
                                    });
                                } else if i == 1 {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(kind.catalog_label()).strong().color(pal.text));
                                        ui.label(RichText::new(format!("· {count} insumo(s)")).color(pal.text_muted));
                                    });
                                } else if i == 5 {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(RichText::new("—").color(pal.text_muted))
                                            .on_hover_text("Subtotal disponible en M1.3");
                                    });
                                }
                            });
                            clicked |= resp.clicked();
                        }
                        if clicked {
                            toggle = Some(*kind);
                        }
                    }
                    Row::Item(r) => {
                        row.col(|ui| {
                            ui.label(RichText::new(&r.code).monospace().color(pal.text));
                        });
                        row.col(|ui| {
                            let text = RichText::new(&r.description).color(pal.text);
                            ui.add(egui::Label::new(text).truncate().selectable(false));
                        });
                        row.col(|ui| {
                            ui.label(RichText::new(&r.unit).color(pal.text));
                        });
                        let cost = cost_cell(r, session.costs(), currencies, ResourceColumn::FinalCost, &rounding);
                        for c in [&CostCell::Empty, &cost, &CostCell::Empty, &CostCell::Empty] {
                            row.col(|ui| cost_ui(ui, &pal, c, pal.text));
                        }
                    }
                });
            });
        });
    });
    if let Some(k) = toggle
        && !app.views.grouped_collapsed.remove(&k)
    {
        app.views.grouped_collapsed.insert(k);
    }
    ui.separator();
    egui::Grid::new("explosion_footer").num_columns(2).spacing([16.0, 2.0]).show(ui, |ui| {
        ui.label(RichText::new("Importe de la explosión:").color(pal.text_muted));
        ui.label(RichText::new("pendiente de M1.3").color(pal.brand));
        ui.end_row();
        ui.label(RichText::new("Importe a costo directo en presupuesto:").color(pal.text_muted));
        ui.label(RichText::new(&direct_cost).strong().monospace());
        ui.end_row();
        ui.label(RichText::new("Importe a precio unitario en presupuesto:").color(pal.text_muted));
        ui.label(RichText::new("pendiente de M1.6 (sobrecostos)").color(pal.brand));
        ui.end_row();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn groups_by_type_and_respects_collapse_and_filter() {
        let doc = neodapus_app::demo::demo_document();
        let catalog = &doc.catalog;
        let kinds = ResourceKind::ALL;
        let all = build(catalog, "", &HashSet::new(), &kinds);
        let groups = all.iter().filter(|r| matches!(r, Row::Group { .. })).count();
        assert_eq!(groups, ResourceKind::ALL.len());
        assert_eq!(all.len(), groups + catalog.resources.len());
        let collapsed: HashSet<_> = ResourceKind::ALL.into_iter().collect();
        assert_eq!(build(catalog, "", &collapsed, &kinds).len(), groups);
        let f = build(catalog, "cemento", &HashSet::new(), &kinds);
        assert_eq!(
            f.iter().filter(|r| matches!(r, Row::Group { .. })).count(),
            2,
            "solo los tipos con coincidencias (material y auxiliar)"
        );
        let only_mat = build(catalog, "", &HashSet::new(), &[ResourceKind::Material]);
        assert!(only_mat.iter().all(|r| match r {
            Row::Group { kind, .. } => *kind == ResourceKind::Material,
            Row::Item(x) => x.kind == ResourceKind::Material,
        }));
    }
}
