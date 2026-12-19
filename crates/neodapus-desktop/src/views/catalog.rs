//! Catálogos de recursos. En M1.0: consulta, filtro, orden y selección
//! múltiple sobre los recursos de la obra. Captura y edición llegan en M1.2.

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::search::matches;
use neodapus_domain::{Resource, ResourceKind};

use crate::app::NeoApp;
use crate::state::CatalogColumn;
use crate::widgets::stage_badge;

/// Filtra y ordena recursos según el estado de la vista. Puro y probado.
pub fn rows<'a>(
    items: impl Iterator<Item = &'a Resource>,
    filter: &str,
    sort: CatalogColumn,
    ascending: bool,
) -> Vec<&'a Resource> {
    let mut v: Vec<&Resource> =
        items.filter(|r| matches(filter, &format!("{} {} {} {}", r.code, r.description, r.unit, r.family))).collect();
    v.sort_by(|a, b| {
        let o = match sort {
            CatalogColumn::Code => a.code.cmp(&b.code),
            CatalogColumn::Description => a.description.to_lowercase().cmp(&b.description.to_lowercase()),
            CatalogColumn::Unit => a.unit.cmp(&b.unit),
            CatalogColumn::Family => a.family.cmp(&b.family),
            CatalogColumn::Cost => a.cost.cmp(&b.cost),
            CatalogColumn::Date => a.cost_date.cmp(&b.cost_date),
        };
        let o = o.then_with(|| a.code.cmp(&b.code));
        if ascending { o } else { o.reverse() }
    });
    v
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui, kind: ResourceKind) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc();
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
    let list = rows(doc.resources.of_kind(kind), &st.filter, st.sort, st.ascending);
    if list.is_empty() {
        ui.add_space(12.0);
        ui.label(
            RichText::new(if doc.resources.count_of(kind) == 0 {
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
    let mut clicked: Option<(neodapus_domain::ResourceId, egui::Modifiers)> = None;
    let mut sort_click: Option<CatalogColumn> = None;
    egui::ScrollArea::horizontal().id_salt(("catalog_h", kind.key())).auto_shrink([false, false]).show(ui, |ui| {
        ui.set_min_width(720.0);
        TableBuilder::new(ui)
            .id_salt(("catalog", kind.key()))
            .striped(true)
            .resizable(true)
            .sense(Sense::click())
            .auto_shrink([false, false])
            .column(Column::initial(90.0))
            .column(Column::remainder().at_least(200.0).clip(true))
            .column(Column::initial(60.0))
            .column(Column::initial(120.0))
            .column(Column::initial(110.0))
            .column(Column::initial(100.0))
            .header(22.0, |mut h| {
                for c in CatalogColumn::ALL {
                    h.col(|ui| {
                        let arrow = if st.sort == c { if st.ascending { " (asc.)" } else { " (desc.)" } } else { "" };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("{}{arrow}", c.label())).strong().color(pal.text_muted),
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
                    row.col(|ui| {
                        ui.label(RichText::new(&r.code).monospace());
                    });
                    row.col(|ui| {
                        ui.add(egui::Label::new(&r.description).truncate().selectable(false));
                    });
                    row.col(|ui| {
                        ui.label(&r.unit);
                    });
                    row.col(|ui| {
                        ui.label(RichText::new(&r.family).color(pal.text_muted));
                    });
                    row.col(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let t = if r.cost.is_zero()
                                && matches!(
                                    kind,
                                    ResourceKind::Equipment | ResourceKind::Auxiliary | ResourceKind::Matrix
                                ) {
                                "por analizar".to_string()
                            } else {
                                r.cost.format(decimals)
                            };
                            ui.label(RichText::new(t).monospace());
                        });
                    });
                    row.col(|ui| {
                        ui.label(r.cost_date.map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default());
                    });
                    if row.response().clicked() {
                        clicked = Some((r.id, row.response().ctx.input(|i| i.modifiers)));
                    }
                });
            });
    });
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
        let mats: Vec<_> = rows(doc.resources.of_kind(ResourceKind::Material), "", CatalogColumn::Cost, false);
        assert!(mats.windows(2).all(|w| w[0].cost >= w[1].cost));
        let f = rows(doc.resources.of_kind(ResourceKind::Material), "electrico", CatalogColumn::Code, true);
        assert!(!f.is_empty() && f.iter().all(|r| r.family == "Eléctrico"));
        assert!(rows(doc.resources.of_kind(ResourceKind::Material), "zzz", CatalogColumn::Code, true).is_empty());
    }
}
