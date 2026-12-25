//! Vista previa de aplicar precios cotizados al catálogo (RN‑41): qué precio tenía cada
//! recurso y cuál queda, qué pasa con la parte del costo que está en la otra moneda y qué
//! conviene revisar. La cuenta se hace otra vez en cada cuadro, sobre la obra de ahora.

use std::collections::BTreeMap;

use chrono::Utc;
use egui::{Align, Layout, RichText};
use egui_extras::{Column, TableBuilder};
use neodapus_app::quotes::{ApplyRow, OtherPart, exact_money, preview_apply};
use neodapus_app::{Command, ProjectDocument};
use neodapus_domain::{CapturedPrice, CostPart, RoundingStrategy};

use super::quotes::code_of;
use super::{Dialog, Footer, cell, count, footer, header};
use crate::app::NeoApp;
use crate::dialogs::resource::{capitalized, today};
use crate::script::mark;

#[derive(Clone, Debug)]
pub struct ApplyDialog {
    /// Renglones por aplicar y qué hacer con la otra parte de su costo.
    picks: Vec<(u64, Option<OtherPart>)>,
    /// Avisos que ya se aceptaron, tal como se leyeron.
    accepted: BTreeMap<u64, Vec<String>>,
    error: Option<String>,
}

pub fn open(app: &mut NeoApp, lines: Vec<u64>) {
    if lines.is_empty() {
        app.log.info("No hay precios que aplicar.");
        return;
    }
    let picks = lines.into_iter().map(|l| (l, None)).collect();
    app.views.purchasing.dialog = Some(Dialog::Apply(ApplyDialog { picks, accepted: BTreeMap::new(), error: None }));
}

/// «$12.50 MXN + $3.00 USD por m», o «Sin precio».
fn price_text(doc: &ProjectDocument, p: Option<CapturedPrice>, unit: &str, rounding: RoundingStrategy) -> String {
    let Some(p) = p else { return "Sin precio".into() };
    let part = |m: Option<neodapus_domain::Money>, c: CostPart| {
        m.map(|m| format!("{} {}", exact_money(m, rounding), code_of(doc, c)))
    };
    let parts: Vec<_> =
        [part(p.national, CostPart::National), part(p.foreign, CostPart::Foreign)].into_iter().flatten().collect();
    if parts.is_empty() { "Sin precio".into() } else { format!("{} por {unit}", parts.join(" + ")) }
}

pub fn dialog(app: &mut NeoApp, ctx: &egui::Context, mut d: ApplyDialog) -> Option<Dialog> {
    let pal = app.palette;
    let doc = app.session.as_ref()?.doc();
    let c = &doc.catalog;
    let rounding = doc.info.rounding;
    let day = today();
    let rows = preview_apply(doc, &d.picks, day);
    if rows.is_empty() {
        app.log.info("Esos renglones ya no existen.");
        return None;
    }
    // Un aviso nuevo vuelve a pedir que se acepte.
    d.accepted.retain(|line, seen| rows.iter().any(|r| r.line == *line && r.warnings == *seen));
    let ok = |r: &ApplyRow, d: &ApplyDialog| r.warnings.is_empty() || d.accepted.contains_key(&r.line);
    let asks = rows.iter().filter(|r| r.asks()).count();
    let screen = ctx.content_rect();
    let width = 1120.0_f32.min(screen.width() - 40.0);
    let (mut answer, mut drop_line) = (None, None);
    let mut no = false;
    egui::Modal::new(egui::Id::unique("aplicar_precios")).show(ctx, |ui| {
        ui.set_width(width);
        ui.heading("Aplicar precios cotizados");
        let text = "Pasa al catálogo el precio comparable sin IVA, con la fecha de su cotización. Queda en el historial \
                    de cada recurso y es un solo paso para deshacer.";
        ui.label(RichText::new(text).small().color(pal.text_muted));
        ui.add_space(4.0);
        if asks > 1 {
            ui.horizontal(|ui| {
                ui.label(format!("{asks} recursos ya tienen costo en la otra moneda:"));
                for (key, label, o) in
                    [("quedan", "Todos se quedan", OtherPart::Keep), ("quitan", "Todos se quitan", OtherPart::Clear)]
                {
                    let r = ui.button(label);
                    mark(ui.ctx(), format!("aplicar.todos_{key}"), r.rect);
                    if r.clicked() {
                        for r in rows.iter().filter(|r| r.asks()) {
                            d.picks.iter_mut().filter(|p| p.0 == r.line).for_each(|p| p.1 = Some(o));
                        }
                    }
                }
            });
        }
        let height = 330.0_f32.min(screen.height() - 260.0).max(120.0);
        let heights: Vec<f32> = rows
            .iter()
            .map(|r| {
                // Lo mismo que dibuja `review`: textos chicos y, aparte, los que llevan control.
                let open = r.problem.is_none();
                let small = usize::from(!open)
                    + usize::from(open && r.unchanged)
                    + usize::from(open && r.other.is_some())
                    + if open { r.warnings.len() } else { 0 };
                let tall = usize::from(open && r.other.is_some()) + usize::from(open && !r.warnings.is_empty());
                (small as f32 * 16.0 + tall as f32 * 22.0 + 8.0).max(42.0)
            })
            .collect();
        ui.push_id("aplicar", |ui| {
            TableBuilder::new(ui)
                .id_salt("vista_previa")
                .striped(true)
                .cell_layout(Layout::left_to_right(Align::Min))
                .auto_shrink([false, true])
                .min_scrolled_height(height)
                .max_scroll_height(height)
                .column(Column::exact(150.0).clip(true))
                .column(Column::exact(205.0).clip(true))
                .column(Column::exact(205.0).clip(true))
                .column(Column::exact(146.0).clip(true))
                .column(Column::remainder().at_least(180.0).clip(true))
                .column(Column::exact(28.0))
                .header(20.0, |mut h| {
                    let titles =
                        ["Recurso", "Precio de hoy", "Precio que queda", "Cotización", "Hay que revisar", ""];
                    header(&mut h, &pal, &titles);
                })
                .body(|body| {
                    body.heterogeneous_rows(heights.into_iter(), |mut row| {
                        let r = &rows[row.index()];
                        let (Some(x), Some(q)) = (c.resources.get(r.resource), c.quotes.get(r.quote)) else { return };
                        let cost = |v: &Option<Result<neodapus_domain::Money, String>>| match v {
                            None => "—".to_string(),
                            Some(Ok(m)) => {
                                format!("Costo final {}", m.format(rounding.unit_price_decimals, rounding.strategy))
                            }
                            Some(Err(_)) => "Costo final con error".into(),
                        };
                        let small = |ui: &mut egui::Ui, t: String| {
                            ui.add(egui::Label::new(RichText::new(t).small().color(pal.text_muted)).truncate());
                        };
                        row.col(|ui| {
                            ui.vertical(|ui| {
                                cell(ui, &x.code, pal.text);
                                small(ui, x.description.clone());
                            });
                        });
                        row.col(|ui| {
                            ui.vertical(|ui| {
                                cell(ui, price_text(doc, r.before, &x.unit, rounding.strategy), pal.text);
                                let date = r.before.map(|p| p.date.format("%d/%m/%Y").to_string());
                                small(ui, format!("{}{}", date.map(|d| d + " · ").unwrap_or_default(), cost(&r.final_before)));
                            });
                        });
                        row.col(|ui| {
                            ui.vertical(|ui| match r.after {
                                Some(p) => {
                                    ui.label(RichText::new(price_text(doc, Some(p), &x.unit, rounding.strategy)).strong());
                                    small(ui, format!("{} · {}", p.date.format("%d/%m/%Y"), cost(&r.final_after)));
                                }
                                None if r.asks() => cell(ui, "Falta contestar", pal.warn),
                                None => cell(ui, "No se aplica", pal.error),
                            });
                        });
                        row.col(|ui| {
                            ui.vertical(|ui| {
                                let name = c.suppliers.get(q.supplier).map_or("", |s| s.name.as_str());
                                cell(ui, name, pal.text);
                                small(ui, format!("{} {}", q.date.format("%d/%m/%Y"), q.folio));
                            });
                        });
                        row.col(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                review(ui, doc, r, &mut d, &pal, &x.code);
                            });
                        });
                        row.col(|ui| {
                            let tip = "No aplicar este";
                            let b = crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Close, true, tip);
                            mark(ui.ctx(), format!("aplicar.quitar.{}", x.code), b.rect);
                            if b.clicked() {
                                drop_line = Some(r.line);
                            }
                        });
                    });
                });
        });
        if let Some(e) = &d.error {
            ui.colored_label(pal.error, e);
        }
        let bad = rows.iter().filter(|r| r.problem.is_some()).count();
        let warned = rows.iter().filter(|r| r.problem.is_none() && !ok(r, &d)).count();
        let blocked = if bad > 0 {
            Some(format!("Quite {} que no se puede aplicar.", count(bad, "precio", "precios")))
        } else if asks > 0 {
            Some(format!("Falta contestar qué pasa con la otra moneda en {}.", count(asks, "recurso", "recursos")))
        } else if warned > 0 {
            Some(format!("Falta aceptar los avisos de {}.", count(warned, "recurso", "recursos")))
        } else {
            None
        };
        let accept = format!("Aplicar {}", count(rows.len(), "precio", "precios"));
        let f = Footer { key: "aplicar", accept: &accept, blocked: blocked.as_deref(), touched: false, enter: false };
        answer = footer(ui, &pal, f, &mut no);
    });
    if let Some(line) = drop_line {
        d.picks.retain(|p| p.0 != line);
        return (!d.picks.is_empty()).then_some(Dialog::Apply(d));
    }
    match answer {
        Some(false) => return None,
        Some(true) => {}
        None => return Some(Dialog::Apply(d)),
    }
    let items: Vec<_> = rows.iter().filter_map(|r| r.item(ok(r, &d))).collect();
    if items.len() != rows.len() {
        return Some(Dialog::Apply(d));
    }
    let changed = rows.iter().filter(|r| !r.unchanged).count();
    match app.try_execute(Command::ApplyQuotes { items, today: day, at: Utc::now() }) {
        Ok(_) => {
            if changed > 0 {
                let what =
                    if changed == 1 { "1 precio aplicado".to_string() } else { format!("{changed} precios aplicados") };
                app.log.success(format!("{what} al catálogo. Ctrl+Z para deshacer."));
            }
            app.views.purchasing.comparison.picks.clear();
            None
        }
        Err(e) => {
            d.error = Some(capitalized(&e.to_string()));
            Some(Dialog::Apply(d))
        }
    }
}

/// Lo que hay que contestar o aceptar de un recurso.
fn review(
    ui: &mut egui::Ui,
    doc: &ProjectDocument,
    r: &ApplyRow,
    d: &mut ApplyDialog,
    pal: &crate::theme::Palette,
    code: &str,
) {
    let text = |ui: &mut egui::Ui, t: &str, color| {
        let t = capitalized(t);
        ui.add(egui::Label::new(RichText::new(&t).small().color(color)).truncate()).on_hover_text(t);
    };
    if let Some(why) = &r.problem {
        text(ui, why, pal.error);
        return;
    }
    if let Some(other) = r.other {
        let part = if r.currency == CostPart::National { CostPart::Foreign } else { CostPart::National };
        let has = format!("{} {}", exact_money(other, doc.info.rounding.strategy), code_of(doc, part));
        ui.label(RichText::new(format!("Ya tiene {has}. ¿Qué hace con esa parte?")).small());
        let Some(pick) = d.picks.iter_mut().find(|p| p.0 == r.line) else { return };
        ui.horizontal(|ui| {
            let x = ui.radio_value(&mut pick.1, Some(OtherPart::Keep), "Se queda y se suma");
            mark(ui.ctx(), format!("aplicar.queda.{code}"), x.rect);
            let x = ui.radio_value(&mut pick.1, Some(OtherPart::Clear), "Se quita");
            mark(ui.ctx(), format!("aplicar.quita.{code}"), x.rect);
        });
    }
    if r.unchanged {
        text(ui, "ya tiene ese precio con esa fecha: no cambia", pal.text_muted);
    }
    for w in &r.warnings {
        text(ui, w, pal.warn);
    }
    if !r.warnings.is_empty() {
        let mut on = d.accepted.contains_key(&r.line);
        let x = ui.checkbox(&mut on, "Aplicarlo así");
        mark(ui.ctx(), format!("aplicar.acepta.{code}"), x.rect);
        if x.changed() {
            if on {
                d.accepted.insert(r.line, r.warnings.clone());
            } else {
                d.accepted.remove(&r.line);
            }
        }
    }
}
