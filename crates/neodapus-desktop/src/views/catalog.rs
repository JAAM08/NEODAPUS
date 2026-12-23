//! Catálogos de recursos: consulta, filtro, orden y selección múltiple, con los
//! costos capturados en su moneda y los derivados (base y final) en la de la obra.
//! La captura y edición llega en M1.2.3.

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::search::matches;
use neodapus_calc::CostTable;
use neodapus_domain::{Currency, CurrencySet, FamilyTree, Money, Resource, ResourceKind};

use crate::app::NeoApp;
use crate::state::CatalogColumn;
use crate::widgets::stage_badge;

/// Contenido de una celda de costo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CostCell {
    Amount(String),
    /// Sin dato: la parte no se capturó o el recurso no tiene precio.
    Empty,
    /// El costo sale de un análisis que todavía no existe.
    ToAnalyze,
    /// No se puede calcular, con su motivo.
    Error(String),
}

/// Celda de costo de un recurso. Los costos capturados van en su moneda; los
/// derivados, en la de la obra.
pub fn cost_cell(r: &Resource, costs: &CostTable, set: &CurrencySet, column: CatalogColumn, decimals: u32) -> CostCell {
    let amount = |c: &Currency, m: Money| CostCell::Amount(c.format(m, decimals));
    let analyzed = matches!(r.kind, ResourceKind::Equipment | ResourceKind::Auxiliary | ResourceKind::Matrix);
    let price = r.price.filter(|p| !(p.national.unwrap_or_default().is_zero() && p.foreign.is_none() && analyzed));
    let Some(price) = price else {
        return match column {
            CatalogColumn::ForeignCost => CostCell::Empty,
            _ if analyzed => CostCell::ToAnalyze,
            _ => CostCell::Empty,
        };
    };
    let derived = |v: Option<&Result<Money, String>>| match v {
        Some(Ok(m)) => amount(&set.project, *m),
        Some(Err(e)) => CostCell::Error(e.clone()),
        None => CostCell::Empty,
    };
    match column {
        CatalogColumn::NationalCost => price.national.map_or(CostCell::Empty, |m| amount(&set.national, m)),
        CatalogColumn::ForeignCost => match (price.foreign, &set.foreign) {
            (Some(m), Some(c)) => amount(c, m),
            _ => CostCell::Empty,
        },
        CatalogColumn::BaseCost => derived(costs.get(r.id).map(|c| &c.base)),
        _ => derived(costs.get(r.id).map(|c| &c.final_cost)),
    }
}

/// Dibuja una celda de costo a la derecha.
pub fn cost_ui(ui: &mut egui::Ui, pal: &crate::theme::Palette, cell: &CostCell) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| match cell {
        CostCell::Amount(t) => {
            ui.label(RichText::new(t).monospace().color(pal.text));
        }
        CostCell::Empty => {
            ui.label(RichText::new("—").monospace().color(pal.text_muted));
        }
        CostCell::ToAnalyze => {
            ui.label(RichText::new("por analizar").monospace().color(pal.text_muted));
        }
        CostCell::Error(e) => {
            ui.label(RichText::new("Error").strong().color(pal.error)).on_hover_text(e);
        }
    });
}

/// Filtra y ordena recursos según el estado de la vista. Puro y probado.
pub fn rows<'a>(
    items: impl Iterator<Item = &'a Resource>,
    families: &FamilyTree,
    costs: &CostTable,
    filter: &str,
    sort: CatalogColumn,
    ascending: bool,
) -> Vec<&'a Resource> {
    let mut v: Vec<&Resource> = items
        .filter(|r| matches(filter, &format!("{} {} {} {}", r.code, r.description, r.unit, families.label(r.family))))
        .collect();
    let captured = |r: &Resource, foreign: bool| r.price.and_then(|p| if foreign { p.foreign } else { p.national });
    let derived = |r: &Resource, last: bool| {
        costs.get(r.id).map_or((1, None), |c| match if last { &c.final_cost } else { &c.base } {
            Ok(m) => (2, Some(*m)),
            Err(_) => (0, None),
        })
    };
    v.sort_by(|a, b| {
        let o = match sort {
            CatalogColumn::Code => a.code.cmp(&b.code),
            CatalogColumn::Description => a.description.to_lowercase().cmp(&b.description.to_lowercase()),
            CatalogColumn::Unit => a.unit.cmp(&b.unit),
            CatalogColumn::Family => families.label(a.family).cmp(&families.label(b.family)),
            // Lo que no tiene precio va antes que cualquier importe; lo que falla, antes que todo.
            CatalogColumn::NationalCost => captured(a, false).cmp(&captured(b, false)),
            CatalogColumn::ForeignCost => captured(a, true).cmp(&captured(b, true)),
            CatalogColumn::BaseCost => derived(a, false).cmp(&derived(b, false)),
            CatalogColumn::FinalCost => derived(a, true).cmp(&derived(b, true)),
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
                RichText::new("Consulta · la captura y edición de recursos llegan en M1.2.3").small().color(pal.brand),
            );
        });
    });
    if doc.info.is_demo {
        ui.label(RichText::new("Recursos de demostración: costos ficticios.").small().color(pal.warn));
    }
    let costs = session.costs();
    let list =
        rows(doc.catalog.resources.of_kind(kind), &doc.catalog.families, costs, &st.filter, st.sort, st.ascending);
    if list.is_empty() {
        ui.add_space(12.0);
        ui.label(
            RichText::new(if doc.catalog.resources.count_of(kind) == 0 {
                format!(
                    "El catálogo de {} está vacío. La captura de recursos llega en M1.2.3.",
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
    let set = &doc.catalog.currencies;
    // Sin moneda extranjera en la obra, su columna no se muestra.
    let columns: Vec<CatalogColumn> =
        CatalogColumn::ALL.into_iter().filter(|c| *c != CatalogColumn::ForeignCost || set.foreign.is_some()).collect();
    let mut clicked: Option<(neodapus_domain::ResourceId, egui::Modifiers)> = None;
    let mut sort_click: Option<CatalogColumn> = None;
    let usage = app.views.usage_panel;
    let total_h = ui.available_height();
    let table_h = if usage { (total_h * 0.5).max(120.0) } else { total_h };
    ui.allocate_ui(egui::vec2(ui.available_width(), table_h), |ui| {
        egui::ScrollArea::horizontal().id_salt(("catalog_h", kind.key())).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_min_width(1000.0);
            let mut table = TableBuilder::new(ui)
                .id_salt(("catalog", kind.key(), columns.len()))
                .striped(true)
                .resizable(true)
                .sense(Sense::click())
                .auto_shrink([false, false]);
            for c in &columns {
                table = table.column(match c {
                    CatalogColumn::Code => Column::initial(90.0),
                    CatalogColumn::Description => Column::remainder().at_least(200.0).clip(true),
                    CatalogColumn::Unit => Column::initial(60.0),
                    CatalogColumn::Date => Column::initial(80.0),
                    CatalogColumn::Family => Column::initial(110.0).clip(true),
                    _ => Column::initial(122.0),
                });
            }
            table
                .header(22.0, |mut h| {
                    for c in columns.iter().copied() {
                        h.col(|ui| {
                            let arrow =
                                if st.sort == c { if st.ascending { " (asc.)" } else { " (desc.)" } } else { "" };
                            let label = match c {
                                CatalogColumn::NationalCost => format!("{} {}", c.label(), set.national.code),
                                CatalogColumn::ForeignCost => {
                                    format!("{} {}", c.label(), set.foreign.as_ref().map_or("", |f| &f.code))
                                }
                                CatalogColumn::BaseCost | CatalogColumn::FinalCost => {
                                    format!("{} {}", c.label(), set.project.code)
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
                                .on_hover_text(match c {
                                    CatalogColumn::BaseCost => {
                                        "Costos capturados, convertidos a la moneda de la obra y sumados. Ordenar"
                                    }
                                    CatalogColumn::FinalCost if kind == ResourceKind::Labor => {
                                        "Costo base con sus fórmulas de costo. Todavía sin salario real (M1.4). Ordenar"
                                    }
                                    CatalogColumn::FinalCost if kind == ResourceKind::Equipment => {
                                        "Costo base con sus fórmulas de costo. Todavía sin costo horario (M1.5). Ordenar"
                                    }
                                    CatalogColumn::FinalCost => "Costo base con sus fórmulas de costo. Ordenar",
                                    _ => "Ordenar",
                                })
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
                        for c in columns.iter().copied() {
                            row.col(|ui| match c {
                                CatalogColumn::Code => {
                                    ui.label(RichText::new(&r.code).monospace());
                                }
                                CatalogColumn::Description => {
                                    ui.add(egui::Label::new(&r.description).truncate().selectable(false));
                                }
                                CatalogColumn::Unit => {
                                    ui.label(&r.unit);
                                }
                                CatalogColumn::Date => {
                                    ui.label(
                                        r.cost_date().map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default(),
                                    );
                                }
                                CatalogColumn::Family => {
                                    ui.label(RichText::new(doc.catalog.families.label(r.family)).color(pal.text_muted));
                                }
                                _ => cost_ui(ui, &pal, &cost_cell(r, costs, set, c, decimals)),
                            });
                        }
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

    fn own_formula(
        doc: &mut neodapus_app::ProjectDocument,
        id: neodapus_domain::ResourceId,
        national: &str,
        foreign: &str,
    ) {
        let (national, foreign) = (national.to_string(), foreign.to_string());
        let f = neodapus_app::command::ResourceFormulas { id, national, foreign, indices: [None; 6], updated: None };
        neodapus_app::Command::SetResourceFormulas(Box::new(f)).apply(doc).unwrap();
    }

    fn sorted(doc: &neodapus_app::ProjectDocument, filter: &str, sort: CatalogColumn, up: bool) -> Vec<String> {
        let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
        rows(doc.catalog.resources.of_kind(ResourceKind::Material), &doc.catalog.families, &costs, filter, sort, up)
            .iter()
            .map(|r| r.code.clone())
            .collect()
    }

    #[test]
    fn filter_and_sort_resources() {
        let mut doc = neodapus_app::demo::demo_document();
        let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
        let families = &doc.catalog.families;
        let mats = || doc.catalog.resources.of_kind(ResourceKind::Material);
        let v = rows(mats(), families, &costs, "", CatalogColumn::NationalCost, false);
        assert!(v.windows(2).all(|w| w[0].national_cost() >= w[1].national_cost()));
        let f = rows(mats(), families, &costs, "electrico", CatalogColumn::Code, true);
        assert!(!f.is_empty() && f.iter().all(|r| families.label(r.family) == "Eléctrico"));
        assert!(rows(mats(), families, &costs, "zzz", CatalogColumn::Code, true).is_empty());
        // Por costo final manda el convertido: 35 MXN + 42 USD = 875 y no 35 ni 42.
        let v = rows(mats(), families, &costs, "", CatalogColumn::FinalCost, true);
        let finals: Vec<_> = v.iter().map(|r| costs.get(r.id).unwrap().final_cost.clone().unwrap()).collect();
        assert!(finals.windows(2).all(|w| w[0] <= w[1]));
        assert!(v.first().unwrap().code != "MAT-009" && v.iter().any(|r| r.code == "MAT-009"));
        assert_eq!(sorted(&doc, "", CatalogColumn::ForeignCost, false)[0], "MAT-009");
        // Uno sin costo final queda junto a los demás errores, al principio.
        let id = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-003").unwrap();
        own_formula(&mut doc, id, "costo * indice1", "");
        assert_eq!(sorted(&doc, "", CatalogColumn::FinalCost, true)[0], "MAT-003");
    }

    #[test]
    fn cost_cells_show_each_currency_and_never_an_invented_amount() {
        let mut doc = neodapus_app::demo::demo_document();
        let find = |doc: &neodapus_app::ProjectDocument, kind, code: &str| {
            doc.catalog.resources.find_code(kind, code).unwrap()
        };
        let cells = |doc: &neodapus_app::ProjectDocument, id| {
            let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
            let r = doc.catalog.resources.get(id).unwrap();
            [CatalogColumn::NationalCost, CatalogColumn::ForeignCost, CatalogColumn::BaseCost, CatalogColumn::FinalCost]
                .map(|c| cost_cell(r, &costs, &doc.catalog.currencies, c, 2))
        };
        let amount = |t: &str| CostCell::Amount(t.into());
        let id = find(&doc, ResourceKind::Material, "MAT-009");
        assert_eq!(cells(&doc, id), [amount("$35.00"), amount("US$42.00"), amount("$875.00"), amount("$875.00")]);
        own_formula(&mut doc, id, "", "costo * indice4");
        let c = cells(&doc, id);
        assert_eq!(c[2], amount("$875.00"), "el costo base no depende de la fórmula");
        assert!(matches!(&c[3], CostCell::Error(e) if e.contains("índice 4")), "{c:?}");
        // Sin precio no hay importe, y un auxiliar sin analizar no enseña $0.00.
        for (kind, expected) in
            [(ResourceKind::Material, CostCell::Empty), (ResourceKind::Auxiliary, CostCell::ToAnalyze)]
        {
            let r = Resource::new("sin-precio", kind, "X", "X", "pza");
            let set = &doc.catalog.currencies;
            assert_eq!(cost_cell(&r, &CostTable::default(), set, CatalogColumn::FinalCost, 2), expected);
        }
    }
}
