//! Vista previa del pegado de recursos: qué dato es cada columna y qué le va a pasar a
//! cada renglón, antes de tocar la obra.

use egui::{Align, Layout, RichText};
use egui_extras::{Column, TableBuilder};
use neodapus_app::resource_paste::{Outcome, Plan, PlanRow, Setup, Target, plan};
use neodapus_domain::{ResourceKind, ResourceList, ResourceSubkind};

use super::resource::{buttons, modal, today};
use crate::app::NeoApp;
use crate::icons::{self, Icon};
use crate::script::mark;
use crate::state::ListPlace;

const ROW_H: f32 = 20.0;
/// Rechazos que se detallan en Mensajes.
const LOGGED: usize = 20;

/// Pegado en curso, con su plan ya calculado.
pub struct PasteDraft {
    pub place: ListPlace,
    pub setup: Setup,
    pub plan: Plan,
    /// Con qué se calculó el plan; se rehace si cambia.
    done: Option<Setup>,
    only_rejected: bool,
}

impl PasteDraft {
    pub fn new(place: ListPlace, setup: Setup) -> Self {
        Self { place, setup, plan: Plan::default(), done: None, only_rejected: false }
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.paste.take() else { return };
    let Some(s) = app.session.as_ref() else { return };
    let pal = app.palette;
    let catalog = &s.doc().catalog;
    if d.done.as_ref() != Some(&d.setup) {
        d.plan = plan(catalog, &d.setup, chrono::Utc::now(), today());
        d.done = Some(d.setup.clone());
    }
    let error = d.setup.check().err();
    let mut answer = None;
    let width = (ctx.content_rect().width() - 120.0).clamp(640.0, 1040.0);
    let title = format!("Pegar en {}", d.place.list().label());
    let esc = modal(ctx, "pegar_recursos", &title, width, |ui| {
        options(ui, &pal, &mut d);
        ui.separator();
        table(ui, &pal, &mut d);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if let Some(e) = &error {
                let r = ui.colored_label(pal.error, e);
                mark(ui.ctx(), "pegar.motivo", r.rect);
                return;
            }
            let p = &d.plan;
            let parts = [
                (p.created(), "nuevo", "nuevos"),
                (p.updated(), "con cambios", "con cambios"),
                (p.same(), "sin cambio", "sin cambio"),
                (p.rejected(), "rechazado", "rechazados"),
            ];
            let text: Vec<String> =
                parts.iter().map(|(n, one, many)| format!("{n} {}", if *n == 1 { one } else { many })).collect();
            let r = ui.label(RichText::new(text.join(" · ")).strong());
            mark(ui.ctx(), "pegar.cuenta", r.rect);
            if p.rejected() > 0 {
                let r = ui.checkbox(&mut d.only_rejected, "Ver solo los rechazados");
                mark(ui.ctx(), "pegar.solo_rechazados", r.rect);
            }
        });
        let n = d.plan.created() + d.plan.updated();
        let label = if n == 1 { "Pegar 1 recurso".to_string() } else { format!("Pegar {n} recursos") };
        answer = buttons(ui, "pegar", &label, error.is_none() && n > 0);
    });
    match answer {
        Some(true) => apply(app, d),
        Some(false) => {}
        None if esc => {}
        None => app.dialogs.paste = Some(d),
    }
}

/// Lo que el usuario puede corregir además de las columnas.
fn options(ui: &mut egui::Ui, pal: &crate::theme::Palette, d: &mut PasteDraft) {
    ui.horizontal(|ui| {
        let r = ui.checkbox(&mut d.setup.header, "El primer renglón trae encabezados");
        mark(ui.ctx(), "pegar.encabezado", r.rect);
        if d.setup.by_position() && !d.setup.targets.is_empty() {
            let n = d.setup.body().len();
            let text =
                format!("Sin clave: actualiza {n} desde el recurso elegido hacia abajo, en el orden de la lista.");
            ui.label(RichText::new(text).color(pal.brand));
        }
    });
    if d.setup.list == ResourceList::All && !d.setup.by_position() && (d.plan.needs_kind || d.setup.kind.is_some()) {
        ui.horizontal(|ui| {
            ui.label("Naturaleza de los renglones que no la dicen");
            let shown = d.setup.kind.map_or("Elija una", |k| k.catalog_label());
            let r = egui::ComboBox::from_id_salt("naturaleza").selected_text(shown).show_ui(ui, |ui| {
                ui.selectable_value(&mut d.setup.kind, None, "Elija una");
                for k in ResourceKind::ALL {
                    let r = ui.selectable_value(&mut d.setup.kind, Some(k), k.catalog_label());
                    mark(ui.ctx(), format!("pegar.naturaleza.{}", k.key()), r.rect);
                }
            });
            mark(ui.ctx(), "pegar.naturaleza", r.response.rect);
        });
    }
    for kind in [ResourceKind::Equipment, ResourceKind::Subcontract] {
        if !d.plan.needs_subkind.contains(&kind) && !d.setup.subkinds.contains_key(&kind) {
            continue;
        }
        ui.horizontal(|ui| {
            ui.label(format!("Subtipo de los nuevos en {}", kind.catalog_label()));
            let mut v = d.setup.subkinds.get(&kind).copied();
            let shown = v.map_or("Elija uno", ResourceSubkind::label);
            let r = egui::ComboBox::from_id_salt(("subtipo", kind.key())).selected_text(shown).show_ui(ui, |ui| {
                for s in ResourceSubkind::ALL.into_iter().filter(|s| s.kind() == kind) {
                    let r = ui.selectable_value(&mut v, Some(s), s.label());
                    mark(ui.ctx(), format!("pegar.subtipo.{}", s.key()), r.rect);
                }
            });
            mark(ui.ctx(), format!("pegar.subtipo.de.{}", kind.key()), r.response.rect);
            if let Some(v) = v {
                d.setup.subkinds.insert(kind, v);
            }
        });
    }
    if !d.plan.missing.is_empty() {
        let list = &d.plan.missing;
        let mut names = list.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
        if list.len() > 6 {
            names += &format!(" y {} más", list.len() - 6);
        }
        let text = if list.len() == 1 {
            format!("Crear la familia que no existe: {names}")
        } else {
            format!("Crear las {} familias que no existen: {names}", list.len())
        };
        ui.horizontal(|ui| {
            let r = ui.checkbox(&mut d.setup.new_families, text);
            mark(ui.ctx(), "pegar.familias", r.rect);
        });
    }
}

fn outcome_ui(ui: &mut egui::Ui, pal: &crate::theme::Palette, r: &PlanRow) {
    let (icon, color, text) = match &r.outcome {
        Outcome::Create => (Icon::AddRow, pal.ok, "Nuevo".to_string()),
        Outcome::Update(c) => (Icon::Pencil, pal.accent, format!("Cambia {}", c.join(", ").to_lowercase())),
        Outcome::Same => (Icon::Equal, pal.text_muted, "Sin cambio".into()),
        Outcome::Reject(why) => (Icon::Close, pal.error, super::resource::capitalized(why)),
    };
    icons::icon(ui, icon, 11.0, color);
    let mut full = text;
    for n in &r.notes {
        full += &format!(" · {n}");
    }
    ui.add(egui::Label::new(RichText::new(&full).color(color)).truncate()).on_hover_text(full);
}

fn table(ui: &mut egui::Ui, pal: &crate::theme::Palette, d: &mut PasteDraft) {
    let options = Target::options(d.setup.list);
    let skip = usize::from(d.setup.header);
    let shown: Vec<usize> = (0..d.setup.body().len())
        .filter(|i| !d.only_rejected || d.plan.rows.get(*i).is_some_and(|r| matches!(r.outcome, Outcome::Reject(_))))
        .collect();
    let (rows, columns, plan) = (&d.setup.rows, &mut d.setup.columns, &d.plan);
    egui::ScrollArea::horizontal().id_salt("pegar_h").auto_shrink([false, true]).show(ui, |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt("pegar")
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .auto_shrink([false, false])
            .min_scrolled_height(280.0)
            .max_scroll_height(280.0)
            .column(Column::exact(36.0))
            .column(Column::initial(260.0).at_least(120.0).clip(true).resizable(true));
        for _ in 0..columns.len() {
            t = t.column(Column::initial(130.0).at_least(60.0).clip(true).resizable(true));
        }
        t.header(26.0, |mut h| {
            h.col(|ui| {
                ui.label(RichText::new("#").strong().color(pal.text_muted));
            });
            h.col(|ui| {
                ui.label(RichText::new("Qué va a pasar").strong().color(pal.text_muted));
            });
            for (i, c) in columns.iter_mut().enumerate() {
                h.col(|ui| {
                    let used = *c != Target::Ignore;
                    let text = RichText::new(c.label()).color(if used { pal.text } else { pal.text_muted });
                    let r = egui::ComboBox::from_id_salt(("destino", i))
                        .selected_text(text)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for o in &options {
                                let r = ui.selectable_value(c, *o, o.label());
                                mark(ui.ctx(), format!("pegar.columna.{i}.{}", o.label()), r.rect);
                            }
                        });
                    mark(ui.ctx(), format!("pegar.columna.{i}"), r.response.rect);
                });
            }
        })
        .body(|body| {
            body.rows(ROW_H, shown.len(), |mut row| {
                let i = shown[row.index()];
                let (line, cells) = &rows[i + skip];
                row.col(|ui| {
                    ui.label(RichText::new(line.to_string()).color(pal.text_muted));
                });
                row.col(|ui| {
                    if let Some(r) = plan.rows.get(i) {
                        outcome_ui(ui, pal, r);
                    }
                });
                for (k, c) in columns.iter().enumerate() {
                    row.col(|ui| {
                        let color = if *c == Target::Ignore { pal.text_muted } else { pal.text };
                        let text = cells.get(k).map_or("", String::as_str);
                        ui.add(egui::Label::new(RichText::new(text).color(color)).truncate());
                    });
                }
            });
        });
    });
}

fn apply(app: &mut NeoApp, d: PasteDraft) {
    let Some(cmd) = d.plan.command.clone() else { return };
    let label = cmd.label();
    let Some(effect) = app.execute(cmd) else { return };
    let mut text = format!("{label}. Ctrl+Z lo regresa completo.");
    if d.plan.same() > 0 {
        text += &format!(" {} sin cambio.", d.plan.same());
    }
    app.log.success(text);
    for (i, r) in d.plan.rows.iter().filter(|r| matches!(r.outcome, Outcome::Reject(_))).enumerate() {
        if i == LOGGED {
            app.log.warn(format!("Pegar: {} renglones más rechazados.", d.plan.rejected() - LOGGED));
            break;
        }
        if let Outcome::Reject(why) = &r.outcome {
            let what = if r.label.is_empty() { String::new() } else { format!(" «{}»", r.label) };
            app.log.warn(format!("Pegar: el renglón {}{what} no entró: {why}.", r.line));
        }
    }
    app.warn_if_hidden(&effect.resources);
}
