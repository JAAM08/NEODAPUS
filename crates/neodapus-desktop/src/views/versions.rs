//! Versiones del presupuesto: lista, comparación con el presupuesto de
//! trabajo, congelar, restaurar y eliminar.

use egui::RichText;
use egui_extras::{Column, TableBuilder};
use neodapus_app::Command;
use neodapus_domain::{VERSION_DATE_FORMAT, VersionKind};

use crate::app::NeoApp;
use crate::state::VersionConfirm;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc();
    let current = session.totals().clone();
    ui.horizontal(|ui| {
        for k in VersionKind::ALL {
            if ui.button(format!("Guardar versión de {}", k.label().to_lowercase())).clicked() {
                app.dialogs.sheet.open_version(k);
            }
        }
    });
    ui.label(
        RichText::new(
            "Una versión es una copia fechada del presupuesto. Congelada ya no se modifica ni se elimina; \
             la de contrato congelada será la base de las estimaciones (Módulo 2).",
        )
        .small()
        .color(pal.text_muted),
    );
    ui.add_space(4.0);
    if doc.versions.is_empty() {
        ui.label(RichText::new("La obra no tiene versiones guardadas.").color(pal.text_muted));
        return;
    }
    let versions = doc.versions.all().to_vec();
    let base = doc.versions.contract_base().map(|v| v.id);
    let mut pick = None;
    let mut ask: Option<VersionConfirm> = None;
    let mut rename = None;
    TableBuilder::new(ui)
        .id_salt("versions_table")
        .striped(true)
        .sense(egui::Sense::click())
        .column(Column::initial(110.0))
        .column(Column::remainder().at_least(180.0))
        .column(Column::initial(130.0))
        .column(Column::initial(130.0))
        .column(Column::initial(90.0))
        .column(Column::initial(250.0))
        .max_scroll_height(220.0)
        .header(22.0, |mut h| {
            for t in ["Tipo", "Nombre", "Fecha", "Costo directo", "Estado", ""] {
                h.col(|ui| {
                    ui.strong(t);
                });
            }
        })
        .body(|mut body| {
            for v in &versions {
                body.row(22.0, |mut row| {
                    row.set_selected(app.views.versions.selected == Some(v.id));
                    row.col(|ui| {
                        ui.label(v.kind.label());
                    });
                    row.col(|ui| {
                        ui.label(&v.name).on_hover_text(&v.notes);
                    });
                    row.col(|ui| {
                        ui.label(v.created.format("%d/%m/%Y %H:%M").to_string());
                    });
                    row.col(|ui| {
                        let cost = neodapus_app::versions::totals(v).direct_cost.format(2, v.rounding.strategy);
                        ui.label(RichText::new(cost).monospace());
                    });
                    row.col(|ui| {
                        let txt = if base == Some(v.id) {
                            "Base de M2"
                        } else if v.frozen {
                            "Congelada"
                        } else {
                            "Abierta"
                        };
                        ui.label(RichText::new(txt).color(if v.frozen { pal.brand } else { pal.text_muted }));
                    });
                    row.col(|ui| {
                        if ui.small_button("Comparar").clicked() {
                            pick = Some(v.id);
                        }
                        if ui
                            .small_button("Restaurar")
                            .on_hover_text("Volver a esta versión como presupuesto de trabajo")
                            .clicked()
                        {
                            ask = Some(VersionConfirm::Restore(v.id));
                        }
                        if !v.frozen {
                            if ui.small_button("Congelar").clicked() {
                                ask = Some(VersionConfirm::Freeze(v.id));
                            }
                            if ui.small_button("Renombrar").clicked() {
                                rename = Some((v.id, v.name.clone(), v.notes.clone()));
                            }
                            if ui.small_button("Eliminar").clicked() {
                                ask = Some(VersionConfirm::Delete(v.id));
                            }
                        }
                    });
                    if row.response().clicked() {
                        pick = Some(v.id);
                    }
                });
            }
        });
    if let Some(id) = pick {
        app.views.versions.selected = Some(id);
    }
    if let Some(a) = ask {
        app.views.versions.confirm = Some(a);
    }
    if let Some(r) = rename {
        app.views.versions.rename = Some(r);
    }
    ui.separator();
    // Comparación de la versión elegida contra el presupuesto de trabajo.
    if let Some(id) = app.views.versions.selected
        && let Some(s) = app.session.as_ref()
        && let Ok(diff) = neodapus_app::versions::compare(s.doc(), &current, id)
    {
        let name = s.doc().versions.get(id).map(|v| v.name.clone()).unwrap_or_default();
        ui.label(RichText::new(format!("«{name}» contra el presupuesto de trabajo")).strong());
        // Cada costo con el criterio con que se calculó.
        let rule = s.doc().info.rounding.strategy;
        let version_rule = s.doc().versions.get(id).map_or(rule, |v| v.rounding.strategy);
        let delta = diff.current_direct_cost.0 - diff.version_direct_cost.0;
        egui::Grid::new("ver_diff").num_columns(2).spacing([16.0, 3.0]).show(ui, |ui| {
            ui.label("Costo directo de la versión");
            ui.label(RichText::new(diff.version_direct_cost.format(2, version_rule)).monospace());
            ui.end_row();
            ui.label("Costo directo de trabajo");
            ui.label(RichText::new(diff.current_direct_cost.format(2, rule)).monospace());
            ui.end_row();
            ui.label("Diferencia");
            ui.label(
                RichText::new(neodapus_domain::Money(delta).format(2, rule)).monospace().color(if delta.is_zero() {
                    pal.text
                } else {
                    pal.brand
                }),
            );
            ui.end_row();
            ui.label("Conceptos nuevos / quitados / modificados");
            ui.label(format!("{} / {} / {}", diff.added.len(), diff.removed.len(), diff.changed.len()));
            ui.end_row();
        });
        let b = &s.doc().budget;
        let mut go = None;
        ui.horizontal_wrapped(|ui| {
            for id in diff.changed.iter().chain(&diff.added).take(30) {
                if let Some(n) = b.get(*id)
                    && ui
                        .link(if n.code.is_empty() { n.description.chars().take(24).collect() } else { n.code.clone() })
                        .clicked()
                {
                    go = Some(*id);
                }
            }
        });
        if let Some(id) = go {
            app.queue.push(crate::actions::Action::SelectNode(id));
        }
    }
    confirm(app, ui.ctx());
    rename_dialog(app, ui.ctx());
}

fn confirm(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(what) = app.views.versions.confirm else { return };
    let Some(s) = app.session.as_ref() else { return };
    let (title, body, id) = match what {
        VersionConfirm::Freeze(id) => (
            "Congelar versión",
            "Una versión congelada ya no se puede renombrar ni eliminar. Esto no se puede revertir después de guardar la obra.",
            id,
        ),
        VersionConfirm::Restore(id) => (
            "Restaurar versión",
            "El presupuesto de trabajo se reemplaza por esta versión. Ctrl+Z lo deshace mientras la obra siga abierta.",
            id,
        ),
        VersionConfirm::Delete(id) => ("Eliminar versión", "La versión se elimina. Ctrl+Z la recupera.", id),
    };
    let name = s.doc().versions.get(id).map(|v| v.name.clone()).unwrap_or_default();
    let mut answer = None;
    egui::Modal::new(egui::Id::unique("version_confirm")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading(title);
        ui.label(format!("«{name}»"));
        ui.label(body);
        ui.horizontal(|ui| {
            if ui.button("Sí").clicked() {
                answer = Some(true);
            }
            if ui.button("Cancelar").clicked() {
                answer = Some(false);
            }
        });
    });
    match answer {
        Some(true) => {
            app.views.versions.confirm = None;
            let cmd = match what {
                VersionConfirm::Freeze(id) => Some(Command::FreezeVersion { id, frozen: true }),
                VersionConfirm::Delete(id) => Some(Command::DeleteVersion { id }),
                VersionConfirm::Restore(id) => {
                    app.session.as_ref().and_then(|s| neodapus_app::versions::restore(s.doc(), id).ok())
                }
            };
            if let Some(cmd) = cmd {
                let label = cmd.label();
                if app.execute(cmd).is_some() {
                    app.log.success(label);
                }
            }
        }
        Some(false) => app.views.versions.confirm = None,
        None => {}
    }
}

fn rename_dialog(app: &mut NeoApp, ctx: &egui::Context) {
    let Some((id, mut name, mut notes)) = app.views.versions.rename.take() else { return };
    let mut keep = true;
    let mut accept = false;
    egui::Modal::new(egui::Id::unique("version_rename")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.heading("Renombrar versión");
        ui.add(egui::TextEdit::singleline(&mut name).desired_width(340.0));
        ui.add(egui::TextEdit::multiline(&mut notes).desired_rows(2).desired_width(340.0).hint_text("Notas"));
        ui.horizontal(|ui| {
            if ui.button("Aceptar").clicked() {
                accept = true;
            }
            if ui.button("Cancelar").clicked() {
                keep = false;
            }
        });
    });
    if accept && app.execute(Command::RenameVersion { id, name: name.clone(), notes: notes.clone() }).is_some() {
        keep = false;
    }
    if keep {
        app.views.versions.rename = Some((id, name, notes));
    }
    let _ = VERSION_DATE_FORMAT;
}
