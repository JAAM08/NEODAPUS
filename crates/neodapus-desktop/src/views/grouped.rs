//! Vistas de recursos agrupadas por tipo: «Todos los insumos» (consulta, M1.0)
//! y «Explosión de insumos» (estructura de M1.3, sin cantidades inventadas).

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::search::matches;
use neodapus_domain::{Catalog, Resource, ResourceKind};

use crate::app::NeoApp;
use crate::icons::{self, Icon};
use crate::widgets::stage_badge;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    AllResources,
    Explosion,
}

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

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui, mode: Mode) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc();
    let decimals = doc.info.rounding.unit_price_decimals;
    let direct_cost = session.totals().direct_cost.format(2);

    ui.horizontal(|ui| {
        let (title, stage) = match mode {
            Mode::AllResources => ("Todos los insumos", neodapus_app::Stage::M1_2),
            Mode::Explosion => ("Explosión de insumos", neodapus_app::Stage::M1_3),
        };
        ui.label(RichText::new(title).strong());
        stage_badge(ui, &pal, stage);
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
        if mode == Mode::Explosion {
            let excluded = ResourceKind::ALL.len() - app.views.explosion.include.len();
            let label =
                if excluded > 0 { format!("Opciones… ({excluded} tipo(s) excluidos)") } else { "Opciones…".into() };
            if ui.small_button(label).clicked() {
                app.queue.push(crate::actions::Action::ExplosionOptions);
            }
        }
    });
    if mode == Mode::Explosion {
        egui::Frame::new().fill(pal.pending_bg).inner_margin(egui::Margin::symmetric(8, 4)).corner_radius(3).show(ui, |ui| {
            ui.label(
                RichText::new("Pendiente de M1.3: la cantidad de cada insumo sale de las matrices × cantidades del presupuesto. Se muestran los insumos del catálogo con su costo; cantidad, importe y porcentaje quedan vacíos.")
                    .small()
                    .color(pal.brand),
            );
        });
    } else if doc.info.is_demo {
        ui.label(RichText::new("Recursos de demostración: costos ficticios.").small().color(pal.warn));
    }

    let kinds: Vec<ResourceKind> = match mode {
        Mode::AllResources => ResourceKind::ALL.to_vec(),
        Mode::Explosion => ResourceKind::ALL.into_iter().filter(|k| app.views.explosion.include.contains(k)).collect(),
    };
    let rows = build(&doc.catalog, &app.views.grouped_filter, &app.views.grouped_collapsed, &kinds);
    let mut toggle: Option<ResourceKind> = None;
    let footer_h = if mode == Mode::Explosion { 64.0 } else { 0.0 };
    let table_h = (ui.available_height() - footer_h).max(80.0);
    ui.allocate_ui(egui::vec2(ui.available_width(), table_h), |ui| {
        egui::ScrollArea::horizontal().id_salt(("grouped_h", mode as u8)).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_min_width(760.0);
            let cols: &[&str] = match mode {
                Mode::AllResources => &["Clave", "Descripción", "Unidad", "Familia", "Costo", "Fecha de costo"],
                Mode::Explosion => &["Clave", "Descripción", "Unidad", "Cantidad", "Costo", "Importe", "Porcentaje"],
            };
            let mut tb = TableBuilder::new(ui)
                .id_salt(("grouped", mode as u8))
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
                        ui.label(RichText::new(*t).strong().size(11.5).color(pal.text));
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
                                ui.painter().rect_filled(
                                    ui.max_rect().expand2(egui::vec2(4.0, 1.0)),
                                    0.0,
                                    pal.group_row(0),
                                );
                                if i == 0 {
                                    ui.horizontal(|ui| {
                                        icons::icon(
                                            ui,
                                            if collapsed { Icon::ChevronRight } else { Icon::ChevronDown },
                                            10.0,
                                            pal.text_muted,
                                        );
                                        ui.label(RichText::new("Tipo:").strong().color(pal.text));
                                    });
                                } else if i == 1 {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(kind.catalog_label()).strong().color(pal.text));
                                        ui.label(RichText::new(format!("· {count} insumo(s)")).color(pal.text_muted));
                                    });
                                } else if mode == Mode::Explosion && i == 5 {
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
                            ui.label(RichText::new(&r.code).monospace());
                        });
                        row.col(|ui| {
                            ui.add(egui::Label::new(&r.description).truncate().selectable(false));
                        });
                        row.col(|ui| {
                            ui.label(&r.unit);
                        });
                        let cost = if r.national_cost().is_zero()
                            && matches!(
                                r.kind,
                                ResourceKind::Equipment | ResourceKind::Auxiliary | ResourceKind::Matrix
                            ) {
                            "por analizar".to_string()
                        } else {
                            r.national_cost().format(decimals)
                        };
                        let right = |ui: &mut egui::Ui, t: &str, muted: bool| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(t).monospace().color(if muted {
                                    pal.text_muted
                                } else {
                                    pal.text
                                }));
                            });
                        };
                        match mode {
                            Mode::AllResources => {
                                row.col(|ui| {
                                    ui.label(RichText::new(doc.catalog.families.label(r.family)).color(pal.text_muted));
                                });
                                row.col(|ui| right(ui, &cost, false));
                                row.col(|ui| {
                                    ui.label(
                                        r.cost_date().map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default(),
                                    );
                                });
                            }
                            Mode::Explosion => {
                                row.col(|ui| right(ui, "—", true));
                                row.col(|ui| right(ui, &cost, false));
                                row.col(|ui| right(ui, "—", true));
                                row.col(|ui| right(ui, "—", true));
                            }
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
    if mode == Mode::Explosion {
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
