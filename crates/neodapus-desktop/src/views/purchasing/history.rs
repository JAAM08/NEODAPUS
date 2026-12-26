//! Historial de precios de un recurso (RN‑18 a RN‑20): la tabla que enseñan la ficha y el
//! panel inferior, y el diálogo de un registro, con los parámetros con que se calculó y su
//! nota. Lo único que se cambia de un registro es la nota.

use chrono::Local;
use egui::RichText;
use neodapus_app::quotes::{compare_with, exact_money, supplier_inactive};
use neodapus_app::{Command, ProjectDocument, ViewId};
use neodapus_domain::{
    CapturedPrice, FormulaSource, Money, PriceChange, PriceRecord, PriceSnapshot, ResourceId, RoundingStrategy,
    check_price_note,
};

use super::{Ask, Dialog, Footer, footer, note as observation};
use crate::actions::Action;
use crate::app::NeoApp;
use crate::dialogs::resource::{capitalized, today};
use crate::script::mark;
use crate::theme::Palette;

#[derive(Clone, Debug)]
pub struct HistoryDialog {
    resource: ResourceId,
    /// Su lugar en el historial del recurso.
    record: usize,
    pub note: String,
    start: String,
    pub discarding: bool,
    error: Option<String>,
    serial: u64,
}

impl HistoryDialog {
    pub fn is_touched(&self) -> bool {
        self.note.trim_end() != self.start.trim_end()
    }
}

pub fn origin_label(o: PriceChange) -> &'static str {
    use PriceChange as P;
    match o {
        P::Created => "Alta",
        P::Captured => "Captura",
        P::Quote => "Cotización",
        P::Library => "Biblioteca",
        P::Pasted => "Pegado",
        P::Bulk => "Edición masiva",
        P::Migration => "Obra anterior",
        P::Correction => "Corrección",
        P::Undo => "Deshacer",
        P::Removed => "Precio quitado",
    }
}

/// Lo capturado con todos sus decimales: dos precios distintos nunca se ven iguales
/// (F‑09).
fn captured_text(p: CapturedPrice, s: &PriceSnapshot, rounding: RoundingStrategy) -> String {
    let part = |m: Option<Money>, code: &str| m.map(|m| format!("{} {code}", exact_money(m, rounding)));
    let foreign = s.currency_foreign.as_deref().unwrap_or_default();
    let parts = [part(p.national, &s.currency_national), part(p.foreign, foreign)];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" + ")
}

/// El historial, del más nuevo al más viejo. Devuelve el registro que se pidió ver.
pub fn table(ui: &mut egui::Ui, doc: &ProjectDocument, id: ResourceId, pal: &Palette, key: &str) -> Option<usize> {
    let records = doc.catalog.prices.of(id).map_or(&[][..], |h| h.records());
    let rounding = doc.info.rounding;
    let mut open = None;
    egui::Grid::new((key, "historial")).num_columns(7).striped(true).spacing([14.0, 3.0]).show(ui, |ui| {
        for h in ["Registrado", "Fecha del precio", "Capturado", "Costo final", "Origen", "Nota", ""] {
            ui.label(RichText::new(h).small().strong().color(pal.text_muted));
        }
        ui.end_row();
        for (i, x) in records.iter().enumerate().rev() {
            let at = ui.label(x.recorded_at.with_timezone(&Local).format("%d/%m/%Y %H:%M").to_string());
            mark(ui.ctx(), format!("{key}.historial.{i}"), at.rect);
            match &x.price {
                Some(p) => {
                    ui.label(p.captured.date.format("%d/%m/%Y").to_string());
                    ui.label(captured_text(p.captured, &x.snapshot, rounding.strategy));
                    match &p.final_cost {
                        Ok(m) => {
                            let code = &x.snapshot.currency_project;
                            let short = m.format(rounding.unit_price_decimals, rounding.strategy);
                            let exact = exact_money(*m, rounding.strategy);
                            ui.label(format!("{short} {code}")).on_hover_text(format!("{exact} {code}"))
                        }
                        Err(e) => ui.label(RichText::new("Error").color(pal.error)).on_hover_text(e),
                    };
                }
                None => {
                    let had = x.previous.map(|p| captured_text(p, &x.snapshot, rounding.strategy));
                    ui.label("—");
                    ui.label(had.map_or("Sin precio".into(), |t| format!("Sin precio; tenía {t}")));
                    ui.label("—");
                }
            }
            ui.label(origin_label(x.origin));
            let line = x.note.lines().next().unwrap_or_default();
            let short: String = line.chars().take(48).collect();
            let cut = short.len() < x.note.trim_end().len();
            let r = ui.label(if cut { format!("{short}…") } else { short });
            if cut {
                r.on_hover_text(&x.note);
            }
            let r = ui.small_button("Ver").on_hover_text("Con qué se calculó, y su nota");
            mark(ui.ctx(), format!("{key}.historial.ver.{i}"), r.rect);
            if r.clicked() {
                open = Some(i);
            }
            ui.end_row();
        }
    });
    open
}

/// Abre un registro del historial.
pub fn open(app: &mut NeoApp, resource: ResourceId, record: usize) {
    let serial = app.views.purchasing.next_serial();
    let Some(x) = app.session.as_ref().and_then(|s| s.doc().catalog.prices.of(resource)?.records().get(record)) else {
        return;
    };
    let note = x.note.clone();
    let d = HistoryDialog { resource, record, start: note.clone(), note, discarding: false, error: None, serial };
    app.views.purchasing.dialog = Some(Dialog::History(Box::new(d)));
}

fn source_label(s: FormulaSource) -> &'static str {
    match s {
        FormulaSource::General => "general de la naturaleza",
        FormulaSource::Particular => "propia del recurso",
        FormulaSource::None => "sin fórmula",
    }
}

pub fn dialog(app: &mut NeoApp, ctx: &egui::Context, mut d: Box<HistoryDialog>) -> Option<Dialog> {
    let pal = app.palette;
    let doc = app.session.as_ref()?.doc();
    let c = &doc.catalog;
    let r = c.resources.get(d.resource)?;
    let x = c.prices.of(d.resource)?.records().get(d.record)?;
    let rounding = doc.info.rounding.strategy;
    let width = 640.0_f32.min(ctx.content_rect().width() - 40.0);
    let mut answer = None;
    egui::Modal::new(egui::Id::unique("registro_del_historial")).show(ctx, |ui| {
        ui.set_width(width);
        ui.heading(format!("Precio de {} en el historial", r.code));
        let at = x.recorded_at.with_timezone(&Local).format("%d/%m/%Y %H:%M");
        let text = format!("Registrado el {at} · {}", origin_label(x.origin));
        ui.label(RichText::new(text).small().color(pal.text_muted));
        ui.add_space(4.0);
        let height = (ctx.content_rect().height() - 300.0).clamp(140.0, 360.0);
        egui::ScrollArea::vertical().id_salt("registro").max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            parameters(ui, doc, x, &pal, rounding);
        });
        crate::widgets::section(ui, &pal, "Nota");
        ui.push_id(d.serial, |ui| {
            let edit =
                egui::TextEdit::multiline(&mut d.note).id_salt("nota").desired_rows(3).desired_width(width - 8.0);
            let r = ui.add(edit);
            mark(ui.ctx(), "registro.nota", r.rect);
        });
        let wrong = check_price_note(&d.note).err().map(|e| super::reason_of(&e));
        if let Some(e) = wrong.as_ref().or(d.error.as_ref()) {
            observation(ui, pal.error, e);
        }
        let text = "Del historial solo se cambia la nota: el precio, la fecha y lo demás quedan como se registraron.";
        ui.label(RichText::new(text).small().color(pal.text_muted));
        let f = Footer {
            key: "registro",
            accept: if d.is_touched() { "Guardar la nota" } else { "Aceptar" },
            blocked: wrong.is_some().then_some("Corrija la nota."),
            touched: d.is_touched(),
            enter: false,
        };
        answer = footer(ui, &pal, f, &mut d.discarding);
    });
    match answer {
        Some(false) => return None,
        Some(true) if !d.is_touched() => return None,
        Some(true) => {}
        None => return Some(Dialog::History(d)),
    }
    let cmd = Command::SetPriceNote { resource: d.resource, record: d.record, note: d.note.clone() };
    let code = r.code.clone();
    match app.try_execute(cmd) {
        Ok(_) => {
            app.log.success(format!("Nota del historial de «{code}» guardada. Ctrl+Z para deshacer."));
            None
        }
        Err(e) => {
            d.error = Some(capitalized(&e.to_string()));
            Some(Dialog::History(d))
        }
    }
}

/// De lo capturado al costo final, con la fotografía de ese momento.
fn parameters(ui: &mut egui::Ui, doc: &ProjectDocument, x: &PriceRecord, pal: &Palette, rounding: RoundingStrategy) {
    let s = &x.snapshot;
    let exact = |m: Money, code: &str| format!("{} {code}", exact_money(m, rounding));
    let row = |ui: &mut egui::Ui, key: &str, label: &str, value: String| {
        ui.label(RichText::new(label).color(pal.text_muted));
        let r = ui.add(egui::Label::new(value).wrap());
        mark(ui.ctx(), format!("registro.{key}"), r.rect);
        ui.end_row();
    };
    egui::Grid::new("registro_datos").num_columns(2).spacing([16.0, 4.0]).min_col_width(150.0).show(ui, |ui| {
        let before = x.previous.map_or("Sin precio".into(), |p| {
            format!("{}, del {}", captured_text(p, s, rounding), p.date.format("%d/%m/%Y"))
        });
        row(ui, "antes", "Precio anterior", before);
        let now = x.price.as_ref().map_or("Sin precio".into(), |p| {
            format!("{}, del {}", captured_text(p.captured, s, rounding), p.captured.date.format("%d/%m/%Y"))
        });
        row(ui, "capturado", "Precio capturado", now);
        if let Some(l) = x.quote_line.and_then(|l| doc.catalog.quote_lines.get(l))
            && let Some(q) = doc.catalog.quotes.get(l.quote)
        {
            let voided = if q.voided { " (anulada)" } else { "" };
            // Es como está hoy el proveedor; el registro no guarda ni cambia eso.
            let off = if supplier_inactive(&doc.catalog, q) { " · proveedor inactivo" } else { "" };
            row(ui, "cotizacion", "Salió de la cotización", format!("{}{voided}{off}", doc.catalog.quote_label(q)));
        }
        let one = |code: &str, factor: rust_decimal::Decimal| {
            format!("1 {} = {} {code}", s.currency_project, factor.normalize())
        };
        let mut coins = Vec::new();
        if s.currency_national != s.currency_project {
            coins.push(one(&s.currency_national, s.factor_national));
        }
        if let (Some(c), Some(f)) = (&s.currency_foreign, s.factor_foreign) {
            coins.push(one(c, f));
        }
        if coins.is_empty() {
            coins.push("Una sola moneda".into());
        }
        row(ui, "cambio", "Tipo de cambio", coins.join("; "));
        let formula = |text: &str, source| match source {
            FormulaSource::None => "Sin fórmula".to_string(),
            source => format!("{text} ({})", source_label(source)),
        };
        row(ui, "formula_nacional", "Fórmula nacional", formula(&s.formula_national, s.formula_national_source));
        if s.currency_foreign.is_some() {
            row(ui, "formula_extranjera", "Fórmula extranjera", formula(&s.formula_foreign, s.formula_foreign_source));
        }
        let indices: Vec<String> = s
            .indices
            .iter()
            .enumerate()
            .filter_map(|(i, v)| v.map(|v| format!("{} = {}", i + 1, v.normalize())))
            .collect();
        let indices = if indices.is_empty() { "Sin índices".into() } else { indices.join("; ") };
        row(ui, "indices", "Índices", indices);
        row(ui, "redondeo", "Redondeo", s.rounding.label().into());
        let Some(p) = &x.price else { return };
        // La cuenta otra vez, con esos datos: es la forma de comprobar el registro.
        let project = &s.currency_project;
        let steps = neodapus_calc::cost_steps(s, &p.captured);
        if let Ok(t) = &steps {
            let mut parts = Vec::new();
            for (name, base, last, source) in [
                ("nacional", t.converted.national, &t.national, s.formula_national_source),
                ("extranjera", t.converted.foreign, &t.foreign, s.formula_foreign_source),
            ] {
                let Some(b) = base else { continue };
                let end = match last {
                    Some(Ok(v)) => exact(Money(*v), project),
                    Some(Err(e)) => e.clone(),
                    None => continue,
                };
                let base = exact(Money(b), project);
                parts.push(match source {
                    FormulaSource::None => format!("Parte {name}: {base}"),
                    _ => format!("Parte {name}: {base} y, con su fórmula, {end}"),
                });
            }
            row(ui, "partes", "Cuenta", parts.join("\n"));
        }
        row(ui, "base", "Costo base", exact(p.base_cost, project));
        let last = match &p.final_cost {
            Ok(m) => exact(*m, project),
            Err(e) => format!("Con error: {e}"),
        };
        row(ui, "final", "Costo final", last);
        let same = steps.is_ok_and(|t| t.result.base == p.base_cost && t.result.final_cost == p.final_cost);
        let text = if same {
            "Con estos datos la cuenta vuelve a dar lo mismo."
        } else {
            "Con estos datos la cuenta de hoy da otra cosa: el registro conserva la de entonces."
        };
        ui.label("");
        let r = ui.label(RichText::new(text).small().color(if same { pal.text_muted } else { pal.warn }));
        mark(ui.ctx(), if same { "registro.cuadra" } else { "registro.no_cuadra" }, r.rect);
        ui.end_row();
    });
}

// ---------------------------------------------------------------- panel inferior

/// El recurso de la vista en que se está: el elegido en una lista o en el comparativo.
fn current(app: &NeoApp) -> Option<ResourceId> {
    let view = app.focused_view?;
    let id = match view {
        ViewId::QuoteComparison => app.views.purchasing.comparison.active,
        view => {
            let st = app.views.lists.get(&crate::state::ListPlace::of(view)?)?;
            st.active.or(st.selection.first().copied())
        }
    }?;
    app.session.as_ref()?.doc().catalog.resources.get(id).map(|r| r.id)
}

fn title(ui: &mut egui::Ui, app: &NeoApp) -> Option<ResourceId> {
    let pal = app.palette;
    let Some(id) = current(app) else {
        let text = "Seleccione un recurso en su catálogo o en el comparativo.";
        ui.label(RichText::new(text).color(pal.text_muted));
        return None;
    };
    let r = app.session.as_ref()?.doc().catalog.resources.get(id)?;
    ui.add(egui::Label::new(RichText::new(format!("{} · {}", r.code, r.description)).strong()).truncate());
    Some(id)
}

/// Pestaña «Precios»: el historial del recurso elegido.
pub fn prices_tab(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(id) = title(ui, app) else { return };
    let Some(doc) = app.session.as_ref().map(|s| s.doc()) else { return };
    if doc.catalog.prices.of(id).is_none_or(|h| h.records().is_empty()) {
        ui.label(RichText::new("No tiene precios registrados.").color(pal.text_muted));
        return;
    }
    if let Some(i) = table(ui, doc, id, &pal, "panel") {
        app.queue.push(Action::Purchasing(Ask::Record(id, i)));
    }
}

/// Pestaña «Cotizaciones»: todo lo que se ha cotizado del recurso elegido.
pub fn quotes_tab(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(id) = title(ui, app) else { return };
    let Some(doc) = app.session.as_ref().map(|s| s.doc()) else { return };
    // Debajo del comparativo dice lo mismo que él. En otra vista no hay nada incluido a mano.
    let none = Default::default();
    let included = match app.focused_view {
        Some(ViewId::QuoteComparison) => &app.views.purchasing.comparison.included,
        _ => &none,
    };
    let result = compare_with(doc, &[id], today(), included);
    let Some(row) = result.rows.first() else { return };
    if row.offers.is_empty() {
        let text = "Nadie lo ha cotizado. Capture una cotización en Insumos › Cotizaciones.";
        ui.label(RichText::new(text).color(pal.text_muted));
        return;
    }
    let mut pick = None;
    super::comparison::offers(ui, doc, row, None, &pal, "panel.cotizado", &mut pick);
    if let Some(line) = pick.map(|p| p.line) {
        app.queue.push(Action::Purchasing(Ask::ApplyLine(line)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F‑09: dos precios que difieren en el último decimal no se ven iguales.
    #[test]
    fn two_different_prices_never_look_the_same() {
        let c = neodapus_domain::Catalog::default();
        let uid = "00000000-0000-4000-9000-000000000001";
        let r = neodapus_domain::Resource::new(uid, neodapus_domain::ResourceKind::Material, "A", "A", "m");
        let s = c.price_snapshot(&r, RoundingStrategy::HalfAwayFromZero);
        let text = |v: &str| {
            let national = Some(v.parse::<Money>().expect("importe"));
            let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).expect("fecha");
            captured_text(CapturedPrice { national, foreign: None, date }, &s, RoundingStrategy::HalfAwayFromZero)
        };
        assert_ne!(text("99.123456789012"), text("99.123456789013"));
        assert_eq!(text("1234.5"), "$1,234.50 MXN");
    }
}
