//! Diálogo «Moneda de la obra»: una obra de M1.1 que no dice su moneda no se abre
//! hasta que el usuario la elige (D-072). Se pregunta antes de actualizarla, así que
//! cancelar deja el archivo como estaba.

use std::path::PathBuf;

use egui::RichText;
use neodapus_app::MissingCurrency;
use neodapus_domain::initial_currency_code;

use crate::app::NeoApp;

/// Las que se ofrecen; la primera es la sugerida.
const OFFERED: [(&str, &str); 3] = [("MXN", "Peso mexicano"), ("USD", "Dólar estadounidense"), ("EUR", "Euro")];

pub struct CurrencyDialog {
    pub path: PathBuf,
    pub missing: MissingCurrency,
    /// Índice en [`OFFERED`]; `None` = otra, la de `other`.
    choice: Option<usize>,
    other: String,
}

impl CurrencyDialog {
    pub fn new(path: PathBuf, missing: MissingCurrency) -> Self {
        Self { path, missing, choice: Some(0), other: String::new() }
    }

    /// Moneda elegida; `None` si el código escrito no es válido.
    pub fn code(&self) -> Option<String> {
        match self.choice {
            Some(i) => Some(OFFERED[i].0.to_string()),
            None => initial_currency_code(&self.other).ok(),
        }
    }

    /// A qué se aplica la elección.
    fn reach(&self) -> [(&'static str, usize); 4] {
        let m = &self.missing;
        [
            ("Precios unitarios del presupuesto", m.unit_prices),
            ("Precios de versiones guardadas, incluidas las congeladas", m.version_prices),
            ("Costos de los recursos", m.resource_costs),
            ("Registros iniciales del historial de precios", m.first_records),
        ]
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    let pal = app.palette;
    let Some(dlg) = app.dialogs.currency.as_mut() else { return };
    let mut answer = None;
    egui::Modal::new(egui::Id::unique("moneda_de_la_obra")).show(ctx, |ui| {
        ui.set_width(500.0);
        ui.heading("Moneda de la obra");
        let file = dlg.path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
        ui.label(RichText::new(format!("{} · {file}", dlg.missing.project)).small().color(pal.text_muted));
        ui.add_space(6.0);
        ui.label(
            "Esta obra no tiene una moneda definida. Seleccione la moneda en la que están expresados sus importes.",
        );
        if let Some((code, rate)) = &dlg.missing.secondary {
            ui.label(
                RichText::new(format!(
                    "Como referencia, tenía {code} de moneda secundaria, con tipo de cambio {rate}."
                ))
                .small()
                .color(pal.text_muted),
            );
        }
        ui.add_space(4.0);
        for (i, (code, name)) in OFFERED.iter().enumerate() {
            let hint = if i == 0 { " (sugerida)" } else { "" };
            let r = ui.radio_value(&mut dlg.choice, Some(i), format!("{code} · {name}{hint}"));
            crate::script::mark(ui.ctx(), format!("moneda.{code}"), r.rect);
        }
        ui.horizontal(|ui| {
            let r = ui.radio_value(&mut dlg.choice, None, "Otra, con su código de tres letras:");
            crate::script::mark(ui.ctx(), "moneda.otra", r.rect);
            let r = ui.add(egui::TextEdit::singleline(&mut dlg.other).desired_width(48.0).char_limit(3));
            crate::script::mark(ui.ctx(), "moneda.codigo", r.rect);
            if r.gained_focus() {
                dlg.choice = None;
            }
            if r.changed() {
                dlg.other = dlg.other.to_uppercase();
            }
        });
        crate::widgets::section(ui, &pal, "La selección se aplicará a");
        egui::Grid::new("moneda_alcance").num_columns(2).spacing([16.0, 3.0]).show(ui, |ui| {
            for (what, n) in dlg.reach() {
                ui.label(what);
                ui.label(RichText::new(n.to_string()).monospace());
                ui.end_row();
            }
        });
        ui.label("Los valores numéricos no se modificarán. Solo se establecerá la moneda con la que se interpretan.");
        if dlg.missing.frozen_versions > 0 {
            ui.label(
                RichText::new(format!(
                    "Revise bien la moneda: hay {} versión(es) congelada(s) con precios y, una vez guardada la obra, \
                     ya no se podrá cambiar.",
                    dlg.missing.frozen_versions
                ))
                .color(pal.warn),
            );
        }
        ui.add_space(8.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Sin tecla Enter: la elección se confirma a propósito.
            let code = dlg.code();
            let text = code.as_ref().map_or_else(|| "Confirmar".to_string(), |c| format!("Confirmar {c}"));
            let ok = ui
                .add_enabled(code.is_some(), egui::Button::new(RichText::new(text).strong()))
                .on_disabled_hover_text("Escriba el código ISO 4217 de la moneda, como CAD.");
            crate::script::mark(ui.ctx(), "moneda.confirmar", ok.rect);
            if ok.clicked() {
                answer = Some(code);
            }
            let cancel = ui.button("Cancelar");
            crate::script::mark(ui.ctx(), "moneda.cancelar", cancel.rect);
            if cancel.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                answer = Some(None);
            }
        });
    });
    if let Some(code) = answer
        && let Some(dlg) = app.dialogs.currency.take()
    {
        app.currency_answered(dlg.path, code);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_mxn_and_needs_a_valid_code_for_another() {
        let mut d = CurrencyDialog::new("obra.neodapus".into(), MissingCurrency::default());
        assert_eq!(d.code().as_deref(), Some("MXN"));
        d.choice = Some(1);
        assert_eq!(d.code().as_deref(), Some("USD"));
        d.choice = None;
        for (text, code) in [("", None), ("CA", None), ("C4D", None), ("CAX", None), ("cad", Some("CAD"))] {
            d.other = text.into();
            assert_eq!(d.code().as_deref(), code, "{text}");
        }
    }
}
