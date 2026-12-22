//! Catálogos de recursos. En M1.0: consulta, filtro, orden y selección
//! múltiple sobre los recursos de la obra. Captura y edición llegan en M1.2.

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::search::matches;
use neodapus_domain::{FamilyTree, Resource, ResourceKind};

use crate::app::NeoApp;
use crate::state::CatalogColumn;
use crate::widgets::stage_badge;

/// Filtra y ordena recursos según el estado de la vista. Puro y probado.
pub fn rows<'a>(
    items: impl Iterator<Item = &'a Resource>,
    families: &FamilyTree,
    filter: &str,
    sort: CatalogColumn,
    ascending: bool,
) -> Vec<&'a Resource> {
    let mut v: Vec<&Resource> = items
        .filter(|r| matches(filter, &format!("{} {} {} {}", r.code, r.description, r.unit, families.label(r.family))))
        .collect();
    v.sort_by(|a, b| {
        let o = match sort {
            CatalogColumn::Code => a.code.cmp(&b.code),
            CatalogColumn::Description => a.description.to_lowercase().cmp(&b.description.to_lowercase()),
            CatalogColumn::Unit => a.unit.cmp(&b.unit),
            CatalogColumn::Family => families.label(a.family).cmp(&families.label(b.family)),
            CatalogColumn::Cost | CatalogColumn::SecondaryCost | CatalogColumn::UnitCost => {
                a.national_cost().cmp(&b.national_cost())
            }
            CatalogColumn::Date => a.cost_date().cmp(&b.cost_date()),
        };
        let o = o.then_with(|| a.code.cmp(&b.code));
        if ascending { o } else { o.reverse() }
    });
    v
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui, kind: ResourceKind) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc().clone();
    let st = app.views.catalogs.entry(kind).or_default();

    ui.horizontal(|ui| {
        ui.label(RichText::new(kind.catalog_label()).strong());
        stage_badge(ui, &pal, neodapus_app::Stage::M1_2);
        ui.add(
            egui::TextEdit::singleline(&mut st.filter)
                .hint_text("Filtrar por clave, descripción, unidad o familia")
                .desired_width(300.0),
        );
        if !st.filter.is_empty()
            && crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Close, true, "Quitar filtro").clicked()
        {
            st.filter.clear();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new("Consulta · la captura y edición de recursos llegan en M1.2").small().color(pal.brand),
            );
        });
    });
    if doc.info.is_demo {
        ui.label(RichText::new("Recursos de demostración: costos ficticios.").small().color(pal.warn));
    }
    let list = rows(doc.catalog.resources.of_kind(kind), &doc.catalog.families, &st.filter, st.sort, st.ascending);
    if list.is_empty() {
        ui.add_space(12.0);
        ui.label(
            RichText::new(if doc.catalog.resources.count_of(kind) == 0 {
                format!(
                    "El catálogo de {} está vacío. La captura e importación de recursos llega en M1.2.",
                    kind.catalog_label().to_lowercase()
                )
            } else {
                "Ningún recurso coincide con el filtro.".to_string()
            })
            .color(pal.text_muted),
        );
        return;
    }
    let decimals = doc.info.rounding.unit_price_decimals;
    let currency = doc.info.financial.currency.clone();
    let second = doc.info.financial.secondary_currency.clone();
    let mut clicked: Option<(neodapus_domain::ResourceId, egui::Modifiers)> = None;
    let mut sort_click: Option<CatalogColumn> = None;
    let usage = app.views.usage_panel;
    let total_h = ui.available_height();
    let table_h = if usage { (total_h * 0.5).max(120.0) } else { total_h };
    ui.allocate_ui(egui::vec2(ui.available_width(), table_h), |ui| {
        egui::ScrollArea::horizontal().id_salt(("catalog_h", kind.key())).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_min_width(860.0);
            TableBuilder::new(ui)
                .id_salt(("catalog", kind.key()))
                .striped(true)
                .resizable(true)
                .sense(Sense::click())
                .auto_shrink([false, false])
                .column(Column::initial(90.0))
                .column(Column::remainder().at_least(200.0).clip(true))
                .column(Column::initial(60.0))
                .column(Column::initial(100.0))
                .column(Column::initial(100.0))
                .column(Column::initial(100.0))
                .column(Column::initial(80.0))
                .column(Column::initial(110.0).clip(true))
                .header(22.0, |mut h| {
                    for c in CatalogColumn::ALL {
                        h.col(|ui| {
                            let arrow =
                                if st.sort == c { if st.ascending { " (asc.)" } else { " (desc.)" } } else { "" };
                            let label = match c {
                                CatalogColumn::Cost => format!("Costo base {currency}"),
                                CatalogColumn::SecondaryCost => {
                                    format!("Costo base {}", second.clone().unwrap_or_else(|| "2ª moneda".into()))
                                }
                                _ => c.label().to_string(),
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("{label}{arrow}")).strong().color(pal.text_muted),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text("Ordenar")
                                .clicked()
                            {
                                sort_click = Some(c);
                            }
                        });
                    }
                })
                .body(|body| {
                    body.rows(21.0, list.len(), |mut row| {
                        let r = list[row.index()];
                        row.set_selected(st.selection.contains(&r.id));
                        let cost_text = if r.national_cost().is_zero()
                            && matches!(kind, ResourceKind::Equipment | ResourceKind::Auxiliary | ResourceKind::Matrix)
                        {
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
                        row.col(|ui| {
                            ui.label(RichText::new(&r.code).monospace());
                        });
                        row.col(|ui| {
                            ui.add(egui::Label::new(&r.description).truncate().selectable(false));
                        });
                        row.col(|ui| {
                            ui.label(&r.unit);
                        });
                        row.col(|ui| right(ui, &cost_text, false));
                        row.col(|ui| right(ui, "—", true)).1.on_hover_text("Costo en segunda moneda: M1.9");
                        // Costo unitario: igual al costo base mientras no haya ajustes
                        // (salario real en M1.4, costo horario en M1.5).
                        let unit_pending = matches!(kind, ResourceKind::Labor | ResourceKind::Equipment);
                        row.col(|ui| right(ui, if unit_pending { "—" } else { &cost_text }, unit_pending));
                        row.col(|ui| {
                            ui.label(r.cost_date().map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default());
                        });
                        row.col(|ui| {
                            ui.label(RichText::new(doc.catalog.families.label(r.family)).color(pal.text_muted));
                        });
                        if row.response().clicked() {
                            clicked = Some((r.id, row.response().ctx.input(|i| i.modifiers)));
                        }
                    });
                });
        });
    });
    if usage {
        let selected =
            st.selection.iter().next().and_then(|id| doc.catalog.resources.all().iter().find(|r| r.id == *id));
        let title = match selected {
            Some(r) => format!("Matrices donde se usa {} · {}", r.code, r.description),
            None => "Matrices donde se usa (seleccione un insumo)".to_string(),
        };
        ui.separator();
        let mut close = false;
        egui::Sides::new().shrink_left().truncate().show(
            ui,
            |ui| {
                ui.label(RichText::new(title).strong());
            },
            |ui| {
                close = crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Close, true, "Cerrar").clicked();
                let _ = crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Down, false, "Siguiente (M1.3)");
                let _ = crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Up, false, "Anterior (M1.3)");
            },
        );
        egui::Grid::new(("usage", kind.key())).num_columns(8).striped(true).spacing([18.0, 4.0]).show(ui, |ui| {
            for h in ["#", "Clave", "Tipo", "Descripción", "Unidad", "Cantidad", "Rendimiento", "Total"] {
                ui.label(RichText::new(h).strong().color(pal.text_muted));
            }
            ui.end_row();
        });
        ui.label(
            RichText::new("Las matrices de precio unitario llegan en M1.3; aquí se listarán las que usan este insumo, con su cantidad y rendimiento.")
                .italics()
                .color(pal.brand),
        );
        if close {
            app.views.usage_panel = false;
        }
    }
    let st = app.views.catalogs.entry(kind).or_default();
    if let Some(c) = sort_click {
        if st.sort == c {
            st.ascending = !st.ascending;
        } else {
            st.sort = c;
            st.ascending = true;
        }
    }
    if let Some((id, m)) = clicked {
        if m.command {
            if !st.selection.remove(&id) {
                st.selection.insert(id);
            }
        } else {
            st.selection.clear();
            st.selection.insert(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_and_sort_resources() {
        let doc = neodapus_app::demo::demo_document();
        let families = &doc.catalog.families;
        let mats: Vec<_> =
            rows(doc.catalog.resources.of_kind(ResourceKind::Material), families, "", CatalogColumn::Cost, false);
        assert!(mats.windows(2).all(|w| w[0].national_cost() >= w[1].national_cost()));
        let f = rows(
            doc.catalog.resources.of_kind(ResourceKind::Material),
            families,
            "electrico",
            CatalogColumn::Code,
            true,
        );
        assert!(!f.is_empty() && f.iter().all(|r| families.label(r.family) == "Eléctrico"));
        assert!(
            rows(doc.catalog.resources.of_kind(ResourceKind::Material), families, "zzz", CatalogColumn::Code, true)
                .is_empty()
        );
    }
}
