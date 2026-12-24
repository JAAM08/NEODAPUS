//! Diálogo «Abrir obra»: obras recientes con su ubicación y último acceso, y
//! una ficha con los datos de la obra seleccionada (leídos del archivo).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use egui::RichText;
use egui_extras::{Column, TableBuilder};
use neodapus_app::search::matches;
use neodapus_calc::BudgetTotals;

use crate::theme::Palette;

/// Datos de una obra que se muestran antes de abrirla.
#[derive(Clone, Debug)]
pub struct Summary {
    pub name: String,
    pub description: String,
    pub client: String,
    pub contractor: String,
    pub cost_date: String,
    pub direct_cost: String,
    pub work_type: String,
}

impl Summary {
    pub fn read(store: &dyn neodapus_app::ports::ProjectStore, path: &Path) -> Result<Self, String> {
        let peek = store.peek(path).map_err(|e| e.to_string())?;
        let info = peek.info();
        let total = BudgetTotals::compute(peek.budget(), &info.rounding).direct_cost.format(2, info.rounding.strategy);
        let currency = peek.currencies().map_or("(sin moneda definida)", |c| c.project.code.as_str());
        Ok(Self {
            name: info.name.clone(),
            description: info.description.clone(),
            client: info.client.name.clone(),
            contractor: info.contractor.name.clone(),
            cost_date: info.cost_date.map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default(),
            direct_cost: format!("{total} {currency}"),
            work_type: info.work_type.label().to_string(),
        })
    }
}

#[derive(Default)]
pub struct OpenDialog {
    pub selected: Option<PathBuf>,
    pub filter_name: String,
    pub filter_place: String,
    cache: HashMap<PathBuf, Result<Summary, String>>,
}

pub enum Outcome {
    Open,
    Accept(PathBuf),
    Browse,
    Cancel,
}

impl OpenDialog {
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        pal: &Palette,
        recent: &[PathBuf],
        access: &HashMap<PathBuf, String>,
        store: &dyn neodapus_app::ports::ProjectStore,
    ) -> Outcome {
        let mut outcome = Outcome::Open;
        let mut open = true;
        if self.selected.is_none() {
            self.selected = recent.iter().find(|p| p.exists()).cloned();
        }
        if let Some(sel) = self.selected.clone()
            && !self.cache.contains_key(&sel)
        {
            self.cache.insert(sel.clone(), Summary::read(store, &sel));
        }
        egui::Window::new("Abrir obra")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(720.0);
                crate::widgets::section(ui, pal, "Obras abiertas recientemente");
                let rows: Vec<&PathBuf> = recent
                    .iter()
                    .filter(|p| matches(&self.filter_name, &stem(p)) && matches(&self.filter_place, &folder(p)))
                    .collect();
                let mut double = None;
                ui.allocate_ui(egui::vec2(720.0, 190.0), |ui| {
                    TableBuilder::new(ui)
                        .id_salt("open_recent")
                        .striped(true)
                        .sense(egui::Sense::click())
                        .auto_shrink([false, false])
                        .column(Column::exact(190.0))
                        .column(Column::remainder().clip(true))
                        .column(Column::exact(120.0))
                        .header(46.0, |mut h| {
                            h.col(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new("Obra").strong());
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.filter_name)
                                            .hint_text("Filtrar")
                                            .desired_width(170.0),
                                    );
                                });
                            });
                            h.col(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new("Ubicación").strong());
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.filter_place)
                                            .hint_text("Filtrar")
                                            .desired_width(260.0),
                                    );
                                });
                            });
                            h.col(|ui| {
                                ui.label(RichText::new("Último acceso").strong());
                            });
                        })
                        .body(|body| {
                            body.rows(22.0, rows.len().max(1), |mut row| {
                                let Some(p) = rows.get(row.index()) else {
                                    row.col(|ui| {
                                        ui.label(RichText::new("Aún no hay obras recientes.").color(pal.text_muted));
                                    });
                                    row.col(|_| {});
                                    row.col(|_| {});
                                    return;
                                };
                                let exists = p.exists();
                                row.set_selected(self.selected.as_deref() == Some(p.as_path()));
                                let muted = |t: String| {
                                    if exists { RichText::new(t) } else { RichText::new(t).color(pal.text_muted) }
                                };
                                row.col(|ui| {
                                    ui.label(muted(stem(p)));
                                });
                                row.col(|ui| {
                                    let place =
                                        if exists { folder(p) } else { format!("{} (no se encuentra)", folder(p)) };
                                    ui.add(egui::Label::new(muted(place)).truncate());
                                });
                                row.col(|ui| {
                                    ui.label(muted(access.get(*p).cloned().unwrap_or_default()));
                                });
                                let r = row.response();
                                if r.clicked() && exists {
                                    self.selected = Some((*p).clone());
                                }
                                if r.double_clicked() && exists {
                                    double = Some((*p).clone());
                                }
                            });
                        });
                });
                if let Some(p) = double {
                    outcome = Outcome::Accept(p);
                }
                ui.add_space(4.0);
                crate::widgets::section(ui, pal, "Información de la obra");
                let info = self.selected.as_ref().and_then(|p| self.cache.get(p));
                egui::Grid::new("open_info").num_columns(4).spacing([10.0, 4.0]).min_col_width(70.0).show(ui, |ui| {
                    match info {
                        Some(Ok(s)) => {
                            let v = |ui: &mut egui::Ui, t: &str| {
                                let text = if t.is_empty() {
                                    RichText::new("—").color(pal.text_muted)
                                } else {
                                    RichText::new(t)
                                };
                                ui.add_sized([250.0, 18.0], egui::Label::new(text).truncate()).on_hover_text(t);
                            };
                            ui.label("Obra:");
                            v(ui, &s.name);
                            ui.label("Tipo:");
                            v(ui, &s.work_type);
                            ui.end_row();
                            ui.label("Descripción:");
                            v(ui, &s.description);
                            ui.label("Costo directo:");
                            v(ui, &s.direct_cost);
                            ui.end_row();
                            ui.label("Cliente:");
                            v(ui, &s.client);
                            ui.label("Fecha de costos:");
                            v(ui, &s.cost_date);
                            ui.end_row();
                            ui.label("Concursante:");
                            v(ui, &s.contractor);
                            ui.end_row();
                        }
                        Some(Err(e)) => {
                            ui.label(RichText::new(format!("No se pudo leer la obra: {e}")).color(pal.error));
                            ui.end_row();
                        }
                        None => {
                            ui.label(
                                RichText::new("Seleccione una obra de la lista o búsquela en su equipo.")
                                    .color(pal.text_muted),
                            );
                            ui.end_row();
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Buscar en el equipo…").clicked() {
                        outcome = Outcome::Browse;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Cancelar").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                            outcome = Outcome::Cancel;
                        }
                        let can = matches!(info, Some(Ok(_)));
                        if ui.add_enabled(can, egui::Button::new(RichText::new("Abrir").strong())).clicked()
                            && let Some(p) = self.selected.clone()
                        {
                            outcome = Outcome::Accept(p);
                        }
                    });
                });
            });
        if !open {
            return Outcome::Cancel;
        }
        outcome
    }
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

fn folder(p: &Path) -> String {
    p.parent().map(|s| s.display().to_string()).unwrap_or_default()
}
