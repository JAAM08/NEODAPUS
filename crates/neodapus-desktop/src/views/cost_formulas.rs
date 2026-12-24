//! Fórmulas generales de costo (Insumos › Fórmulas de costo): una por naturaleza
//! y parte del costo, con validación en vivo y una prueba que no guarda nada.

use std::str::FromStr;

use egui::{Key, RichText};
use neodapus_app::cost_ops::{formula_reach, try_formula};
use neodapus_app::{Command, ProjectDocument};
use neodapus_calc::{CostSteps, cost_words, parse_cost_formula};
use neodapus_domain::{CapturedPrice, CostPart, Currency, Money, PriceSnapshot, Quantity, ResourceKind};
use rust_decimal::Decimal;

use crate::actions::Action;
use crate::app::NeoApp;
use crate::script::mark;
use crate::state::CostFormulasState;
use crate::theme::Palette;

/// Abre el editor de una fórmula con la que tiene la obra.
pub fn edit(st: &mut CostFormulasState, doc: &ProjectDocument, kind: ResourceKind, part: CostPart) {
    let same_kind = st.editing.is_some_and(|(k, _)| k == kind);
    st.editing = Some((kind, part));
    st.text = doc.catalog.formulas.get(kind, part).unwrap_or_default().to_string();
    st.original = st.text.clone();
    (st.request_focus, st.fresh) = (true, true);
    if !same_kind {
        // La prueba empieza con el primer recurso de la naturaleza que tenga precio.
        let first =
            doc.catalog.resources.of_kind(kind).filter(|r| r.price.is_some()).min_by(|a, b| a.code.cmp(&b.code));
        load_sample(st, first);
    }
}

/// Toma de un recurso los datos de la prueba.
pub fn load_sample(st: &mut CostFormulasState, r: Option<&neodapus_domain::Resource>) {
    let text = |v: Option<Decimal>| v.map(|v| v.to_string()).unwrap_or_default();
    let price = r.and_then(|r| r.price);
    st.sample = r.map(|r| r.id);
    st.national = text(price.and_then(|p| p.national).map(|m| m.0));
    st.foreign = text(price.and_then(|p| p.foreign).map(|m| m.0));
    st.indices = std::array::from_fn(|i| text(r.and_then(|r| r.indices[i])));
}

pub fn part_label(part: CostPart) -> &'static str {
    match part {
        CostPart::National => "Fórmula nacional",
        CostPart::Foreign => "Fórmula extranjera",
    }
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let doc = session.doc();
    let st = &mut app.views.cost_formulas;
    let mut command: Option<(Command, String)> = None;
    let mut go = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.label(
            RichText::new(
                "Cada parte del costo se convierte a la moneda de la obra, después se le aplica su fórmula y al final \
                 se suman. La fórmula general vale para todos los recursos de su naturaleza que no tengan una propia; \
                 sin fórmula, el costo final es el costo base. Cambiarla recalcula los costos y no toca los precios \
                 capturados ni su historial.",
            )
            .color(pal.text_muted),
        );
        ui.add_space(6.0);
        go = table(ui, &pal, doc, session.costs(), st).map(Some);
        if let Some((kind, part)) = st.editing {
            ui.add_space(8.0);
            ui.separator();
            command = editor(ui, &pal, doc, st, kind, part, &mut go);
        }
    });
    // La aplicación pregunta antes si hay una fórmula escrita sin guardar (N-06).
    if let Some(target) = go {
        app.queue.push(Action::EditFormula(target));
    }
    if let Some((cmd, done)) = command
        && app.execute(cmd).is_some()
    {
        app.log.success(done);
        app.views.cost_formulas.editing = None;
    }
}

fn table(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    costs: &neodapus_calc::CostTable,
    st: &CostFormulasState,
) -> Option<(ResourceKind, CostPart)> {
    let c = &doc.catalog;
    let mut open = None;
    egui::Grid::new("cost_formulas").num_columns(5).striped(true).spacing([14.0, 5.0]).show(ui, |ui| {
        let foreign = c.currencies.foreign.as_ref().map_or("sin moneda definida", |f| f.code.as_str());
        for h in [
            "Naturaleza".to_string(),
            format!("Fórmula nacional ({})", c.currencies.national.code),
            format!("Fórmula extranjera ({foreign})"),
            "Con fórmula propia".to_string(),
            "Sin costo final".to_string(),
        ] {
            ui.label(RichText::new(h).strong().color(pal.text_muted));
        }
        ui.end_row();
        for kind in ResourceKind::ALL {
            ui.label(format!("{} ({})", kind.catalog_label(), c.resources.count_of(kind)));
            for part in CostPart::ALL {
                let formula = c.formulas.get(kind, part);
                let selected = st.editing == Some((kind, part));
                let text = match formula {
                    Some(f) => RichText::new(f).monospace().color(pal.text),
                    None => RichText::new("sin fórmula").color(pal.text_muted),
                };
                let r = ui
                    .add(egui::Button::new(text).truncate().selected(selected).min_size(egui::vec2(250.0, 20.0)))
                    .on_hover_text("Modificar esta fórmula");
                mark(ui.ctx(), format!("formulas.{}.{}", kind.key(), part.key()), r.rect);
                if r.clicked() {
                    open = Some((kind, part));
                }
            }
            let own: usize =
                c.resources.of_kind(kind).filter(|r| CostPart::ALL.iter().any(|p| r.own_formula(*p).is_some())).count();
            ui.label(if own == 0 { "—".to_string() } else { own.to_string() });
            let failed =
                c.resources.of_kind(kind).filter(|r| costs.get(r.id).is_some_and(|x| x.final_cost.is_err())).count();
            if failed == 0 {
                ui.label(RichText::new("—").color(pal.text_muted));
            } else {
                ui.label(RichText::new(failed.to_string()).strong().color(pal.error))
                    .on_hover_text("El motivo está en el panel de validación");
            }
            ui.end_row();
        }
    });
    open
}

/// Editor de una fórmula. Devuelve el comando y el mensaje si se guarda. «Cerrar» se pide
/// en `go`; Esc descarta lo escrito, como en una celda.
fn editor(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    st: &mut CostFormulasState,
    kind: ResourceKind,
    part: CostPart,
    go: &mut Option<Option<(ResourceKind, CostPart)>>,
) -> Option<(Command, String)> {
    let mut out = None;
    let current = doc.catalog.formulas.get(kind, part).unwrap_or_default().to_string();
    let title = ui.label(RichText::new(format!("{} · {}", kind.catalog_label(), part_label(part))).strong());
    if st.request_focus {
        // En una ventana baja el editor queda bajo la tabla: se trae a la vista.
        title.scroll_to_me(Some(egui::Align::TOP));
    }
    let mut save = false;
    let id = egui::Id::unique("cost_formula_text");
    if std::mem::take(&mut st.fresh) {
        crate::widgets::forget_undo(ui.ctx(), id);
    }
    let field = ui.horizontal(|ui| {
        let r = ui.add(
            egui::TextEdit::singleline(&mut st.text)
                .id(id)
                .desired_width(520.0)
                .hint_text("vacía = sin fórmula")
                .font(egui::TextStyle::Monospace),
        );
        mark(ui.ctx(), "formulas.texto", r.rect);
        if std::mem::take(&mut st.request_focus) {
            r.request_focus();
        }
        save = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        r
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Insertar:").small().color(pal.text_muted));
        for w in cost_words(part) {
            if ui.small_button(*w).on_hover_text(word_help(w)).clicked() {
                st.text.push_str(w);
                st.request_focus = true;
            }
        }
        ui.label(
            RichText::new(
                "+ − * / ( ) redondear(x, n) abs(x) min(a, b) max(a, b) · los números van en la moneda de la obra",
            )
            .small()
            .color(pal.text_muted),
        );
    });
    let text = st.text.trim().to_string();
    let problem = (!text.is_empty()).then(|| parse_cost_formula(part, &text).err()).flatten();
    match &problem {
        Some(e) => ui.colored_label(pal.error, e.to_string()),
        None if text.is_empty() => {
            ui.label(RichText::new("Sin fórmula: la parte final es igual a la convertida.").color(pal.text_muted))
        }
        None => ui.label(RichText::new("La fórmula es válida.").color(pal.ok)),
    };
    let (general, own) = formula_reach(&doc.catalog, kind, part);
    ui.label(
        RichText::new(match own {
            0 => format!("Se aplica a {general} recurso(s)."),
            _ => format!("Se aplica a {general} recurso(s); otros {own} usan su fórmula propia."),
        })
        .small()
        .color(pal.text_muted),
    );
    let valid = problem.is_none();
    let changed = text != current;
    ui.horizontal(|ui| {
        let r = ui.add_enabled(valid && changed, egui::Button::new(RichText::new("Guardar").strong()));
        mark(ui.ctx(), "formulas.guardar", r.rect);
        save |= r.clicked();
        let r = ui.add_enabled(!current.is_empty(), egui::Button::new("Quitar la fórmula"));
        mark(ui.ctx(), "formulas.quitar", r.rect);
        if r.clicked() {
            st.text.clear();
            let cmd = Command::SetCostFormula { kind, part, expression: String::new() };
            out = Some((cmd, format!("{} de {} quitada.", part_label(part), kind.catalog_label())));
        }
        let cancel = ui.button("Cerrar");
        mark(ui.ctx(), "formulas.cerrar", cancel.rect);
        if cancel.clicked() {
            *go = Some(None);
        }
        if field.inner.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
            st.editing = None;
        }
    });
    if save && valid && changed {
        let cmd = Command::SetCostFormula { kind, part, expression: text.clone() };
        out = Some((cmd, format!("{} de {} guardada.", part_label(part), kind.catalog_label())));
    } else if save && !valid {
        // Enter con una fórmula inválida: se queda en edición.
        st.request_focus = true;
    }
    ui.add_space(6.0);
    trial(ui, pal, doc, st, kind, part, &text);
    out
}

fn word_help(word: &str) -> String {
    match word {
        "costo" => "Esta parte del costo, ya convertida a la moneda de la obra".into(),
        "costo_nacional" => "La parte nacional, ya convertida a la moneda de la obra".into(),
        w => format!("Índice {} del recurso", w.trim_start_matches("indice")),
    }
}

/// Prueba con un recurso: sus datos se pueden cambiar aquí sin tocar la ficha.
fn trial(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    st: &mut CostFormulasState,
    kind: ResourceKind,
    part: CostPart,
    text: &str,
) {
    let c = &doc.catalog;
    crate::widgets::section(ui, pal, "Prueba (no guarda nada)");
    let label = |r: &neodapus_domain::Resource| {
        let d: String = r.description.chars().take(48).collect();
        format!("{} · {d}", r.code)
    };
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.label("Datos de");
        let current = st.sample.and_then(|id| c.resources.get(id)).map(label);
        egui::ComboBox::from_id_salt("formula_sample")
            .width(360.0)
            .selected_text(current.unwrap_or_else(|| "captura libre".into()))
            .show_ui(ui, |ui| {
                for r in c.resources.of_kind(kind).filter(|r| r.price.is_some()).take(200) {
                    if ui.selectable_label(st.sample == Some(r.id), label(r)).clicked() {
                        picked = Some(r.id);
                    }
                }
            });
    });
    if let Some(id) = picked {
        load_sample(st, c.resources.get(id));
    }
    if let Some(r) = st.sample.and_then(|id| c.resources.get(id))
        && r.own_formula(part).is_some()
    {
        ui.label(
            RichText::new("Este recurso usa su fórmula propia en esta parte; la prueba calcula con la general.")
                .small()
                .color(pal.warn),
        );
    }
    let mut edited = false;
    ui.horizontal(|ui| {
        let mut input = |ui: &mut egui::Ui, label: String, key: &str, v: &mut String, width: f32| {
            ui.label(label);
            let r = ui.add(egui::TextEdit::singleline(v).desired_width(width));
            edited |= r.changed();
            mark(ui.ctx(), format!("formulas.prueba.{key}"), r.rect);
        };
        input(ui, format!("Costo {}", c.currencies.national.code), "nacional", &mut st.national, 90.0);
        if let Some(f) = &c.currencies.foreign {
            input(ui, format!("Costo {}", f.code), "extranjero", &mut st.foreign, 90.0);
        }
        for (i, v) in st.indices.iter_mut().enumerate() {
            input(ui, format!("Í{}", i + 1), &format!("indice{}", i + 1), v, 46.0);
        }
    });
    if edited {
        // Con otros números ya no son los datos de ese recurso.
        st.sample = None;
    }
    match compute(doc, st, kind, part, text) {
        Err(e) => {
            ui.label(RichText::new(e).color(pal.text_muted));
        }
        Ok((s, steps)) => {
            breakdown(ui, pal, doc, &s, &steps, st);
            if kind == ResourceKind::Labor {
                ui.label(RichText::new(crate::dialogs::resource::BASE_SALARY_ONLY).small().color(pal.text_muted));
            }
        }
    }
}

/// Lee los datos de la prueba y calcula. Un campo vacío es «sin capturar».
pub fn compute(
    doc: &ProjectDocument,
    st: &CostFormulasState,
    kind: ResourceKind,
    part: CostPart,
    text: &str,
) -> Result<(PriceSnapshot, CostSteps), String> {
    let read = |what: &str, v: &str| -> Result<Option<Decimal>, String> {
        if v.trim().is_empty() {
            return Ok(None);
        }
        let n = Quantity::from_str(v).map_err(|e| format!("{what}: {}", e.reason))?.0;
        if n.is_sign_negative() && !n.is_zero() { Err(format!("{what}: no puede ser negativo")) } else { Ok(Some(n)) }
    };
    let mut indices = [None; 6];
    for (i, v) in st.indices.iter().enumerate() {
        indices[i] = read(&format!("índice {}", i + 1), v)?;
    }
    let price = CapturedPrice {
        national: read("costo nacional", &st.national)?.map(Money),
        foreign: read("costo extranjero", &st.foreign)?.map(Money),
        date: chrono::NaiveDate::default(),
    };
    if price.national.is_none() && price.foreign.is_none() {
        return Err("Escriba un costo para probar la fórmula.".into());
    }
    try_formula(doc, kind, part, text, &price, indices).map_err(|e| e.to_string())
}

/// Tabla con cada paso del cálculo.
fn breakdown(
    ui: &mut egui::Ui,
    pal: &Palette,
    doc: &ProjectDocument,
    s: &PriceSnapshot,
    steps: &CostSteps,
    st: &CostFormulasState,
) {
    let set = &doc.catalog.currencies;
    let decimals = doc.info.rounding.unit_price_decimals.max(4);
    let show = |c: &Currency, v: Decimal| c.format(Money(v), decimals, doc.info.rounding.strategy);
    ui.horizontal(|ui| {
        ui.label(format!("Costo base: {}", show(&set.project, steps.result.base.0)));
        ui.separator();
        match &steps.result.final_cost {
            Ok(v) => ui.label(RichText::new(format!("Costo final: {}", show(&set.project, v.0))).strong()),
            Err(_) => ui.colored_label(pal.error, "Costo final: error"),
        };
    });
    egui::Grid::new("formula_steps").num_columns(5).striped(true).spacing([16.0, 4.0]).show(ui, |ui| {
        for h in ["Parte", "Capturado ÷ factor", "En moneda de la obra", "Fórmula", "Parte final"] {
            ui.label(RichText::new(h).strong().color(pal.text_muted));
        }
        ui.end_row();
        let rows = [
            (
                "Nacional",
                &st.national,
                Some(s.factor_national),
                steps.converted.national,
                &s.formula_national,
                &steps.national,
            ),
            ("Extranjera", &st.foreign, s.factor_foreign, steps.converted.foreign, &s.formula_foreign, &steps.foreign),
        ];
        for (name, captured, factor, converted, formula, result) in rows {
            let Some(converted) = converted else { continue };
            ui.label(name);
            ui.label(RichText::new(format!("{} ÷ {}", captured.trim(), factor.unwrap_or_default())).monospace());
            ui.label(RichText::new(show(&set.project, converted)).monospace());
            ui.label(RichText::new(if formula.is_empty() { "sin fórmula" } else { formula.as_str() }).monospace());
            match result {
                Some(Ok(v)) => ui.label(RichText::new(show(&set.project, *v)).monospace()),
                Some(Err(e)) => ui.colored_label(pal.error, e.as_str()),
                None => ui.label("—"),
            };
            ui.end_row();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn the_trial_reads_strict_numbers_and_leaves_the_project_alone() {
        let doc = neodapus_app::demo::demo_document();
        let before = doc.clone();
        let mut st = CostFormulasState::default();
        edit(&mut st, &doc, ResourceKind::Material, CostPart::Foreign);
        assert_eq!((st.text.as_str(), st.national.as_str(), st.foreign.as_str()), ("", "3950.00", ""));
        let id = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-009").unwrap();
        load_sample(&mut st, doc.catalog.resources.get(id));
        let run = |st: &CostFormulasState, text| {
            compute(&doc, st, ResourceKind::Material, CostPart::Foreign, text).map(|(_, s)| s.result.final_cost)
        };
        // 35 + (42 / 0.05) × 1.1.
        assert_eq!(run(&st, "costo * 1.1").unwrap(), Ok(Money(dec!(959))));
        st.indices[3] = "0.5".into();
        assert_eq!(run(&st, "costo * indice4").unwrap(), Ok(Money(dec!(455))));
        st.indices[3] = "0,5".into();
        assert!(run(&st, "costo").unwrap_err().starts_with("índice 4"));
        st.indices[3] = "-1".into();
        assert!(run(&st, "costo").unwrap_err().contains("negativo"));
        st.indices[3].clear();
        (st.national, st.foreign) = (String::new(), " ".into());
        assert!(run(&st, "costo").unwrap_err().contains("Escriba un costo"));
        assert_eq!(doc, before);
    }
}
