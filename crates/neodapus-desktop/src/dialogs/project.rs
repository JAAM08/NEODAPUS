//! Diálogo «Datos de la obra». Trabaja sobre una copia; al aceptar se aplica
//! como un solo comando (se puede deshacer).

use std::collections::HashMap;
use std::str::FromStr;

use chrono::NaiveDate;
use egui::RichText;
use neodapus_domain::{
    Party, Percent, ProjectInfo, Responsible, RoundingPolicy, RoundingStrategy, TenderKind, WorkType,
};
use rust_decimal::Decimal;

use crate::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    General,
    Client,
    Contractor,
    Responsibles,
    Tender,
    Contract,
    Financial,
    Calculation,
}

impl Section {
    const ALL: [Section; 8] = [
        Self::General,
        Self::Client,
        Self::Contractor,
        Self::Responsibles,
        Self::Tender,
        Self::Contract,
        Self::Financial,
        Self::Calculation,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::General => "Datos generales",
            Self::Client => "Cliente",
            Self::Contractor => "Concursante",
            Self::Responsibles => "Responsables",
            Self::Tender => "Licitación",
            Self::Contract => "Contrato",
            Self::Financial => "Moneda e impuestos",
            Self::Calculation => "Cálculo y redondeo",
        }
    }
}

pub enum Outcome {
    Open,
    Accept(Box<ProjectInfo>),
    Cancel,
}

/// Campos numéricos y de fecha se editan como texto y se validan al aceptar.
pub struct ProjectDialog {
    draft: ProjectInfo,
    section: Section,
    text: HashMap<&'static str, String>,
    errors: Vec<String>,
}

fn d2s(d: Option<NaiveDate>) -> String {
    d.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}

impl ProjectDialog {
    pub fn new(info: ProjectInfo) -> Self {
        let mut text = HashMap::new();
        text.insert("cost_date", d2s(info.cost_date));
        text.insert("start_date", d2s(info.start_date));
        text.insert("end_date", d2s(info.end_date));
        text.insert("tender_pub", d2s(info.tender.publication_date));
        text.insert("tender_open", d2s(info.tender.opening_date));
        text.insert("contract_sign", d2s(info.contract.signing_date));
        text.insert("contract_start", d2s(info.contract.start_date));
        text.insert("contract_end", d2s(info.contract.end_date));
        text.insert("advance", info.contract.advance_percent.0.to_string());
        text.insert("tax", info.financial.tax_rate.0.to_string());
        text.insert("indicator", info.financial.indicator_rate.0.to_string());
        text.insert("fx", info.financial.exchange_rate.to_string());
        text.insert("levels", info.level_labels.join(", "));
        Self { draft: info, section: Section::General, text, errors: Vec::new() }
    }

    /// Convierte los textos en valores; acumula errores legibles.
    pub fn build(&self) -> Result<ProjectInfo, Vec<String>> {
        let mut info = self.draft.clone();
        let mut errs = Vec::new();
        let date = |k: &str, label: &str, errs: &mut Vec<String>| -> Option<NaiveDate> {
            let s = self.text.get(k).map(|s| s.trim()).unwrap_or("");
            if s.is_empty() {
                return None;
            }
            NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .map_err(|_| errs.push(format!("{label}: use el formato AAAA-MM-DD.")))
                .ok()
        };
        let dec = |k: &str, label: &str, errs: &mut Vec<String>| -> Option<Decimal> {
            let s = self.text.get(k).map(|s| s.trim().replace(['%', ','], "")).unwrap_or_default();
            Decimal::from_str(&s).map_err(|_| errs.push(format!("{label}: número no válido."))).ok()
        };
        info.cost_date = date("cost_date", "Fecha de costos", &mut errs);
        info.start_date = date("start_date", "Fecha de inicio", &mut errs);
        info.end_date = date("end_date", "Fecha de término", &mut errs);
        info.tender.publication_date = date("tender_pub", "Publicación", &mut errs);
        info.tender.opening_date = date("tender_open", "Apertura", &mut errs);
        info.contract.signing_date = date("contract_sign", "Firma", &mut errs);
        info.contract.start_date = date("contract_start", "Inicio del contrato", &mut errs);
        info.contract.end_date = date("contract_end", "Término del contrato", &mut errs);
        if let Some(v) = dec("advance", "Anticipo", &mut errs) {
            info.contract.advance_percent = Percent(v);
        }
        if let Some(v) = dec("tax", "Tasa de impuesto", &mut errs) {
            info.financial.tax_rate = Percent(v);
        }
        if let Some(v) = dec("indicator", "Tasa del indicador", &mut errs) {
            info.financial.indicator_rate = Percent(v);
        }
        if let Some(v) = dec("fx", "Tipo de cambio", &mut errs) {
            if v <= Decimal::ZERO {
                errs.push("Tipo de cambio: debe ser mayor que cero.".into());
            }
            info.financial.exchange_rate = v;
        }
        let levels: Vec<String> = self
            .text
            .get("levels")
            .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
            .unwrap_or_default();
        if levels.is_empty() {
            errs.push("Niveles: escriba al menos una etiqueta.".into());
        } else {
            info.level_labels = levels;
        }
        if let (Some(a), Some(b)) = (info.contract.start_date, info.contract.end_date)
            && b < a
        {
            errs.push("El término del contrato es anterior a su inicio.".into());
        }
        errs.extend(info.problems());
        if errs.is_empty() { Ok(info) } else { Err(errs) }
    }

    pub fn show(&mut self, ctx: &egui::Context, pal: &Palette) -> Outcome {
        let mut outcome = Outcome::Open;
        let mut open = true;
        egui::Window::new("Datos de la obra")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let body = egui::vec2(700.0, (ctx.content_rect().height() - 220.0).clamp(220.0, 400.0));
                ui.allocate_ui_with_layout(body, egui::Layout::left_to_right(egui::Align::Min), |ui| {
                    ui.set_min_size(body);
                    ui.vertical(|ui| {
                        ui.set_width(170.0);
                        for s in Section::ALL {
                            if ui.selectable_label(self.section == s, s.label()).clicked() {
                                self.section = s;
                            }
                        }
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.set_min_width(500.0);
                        egui::ScrollArea::vertical()
                            .max_height(body.y)
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.section_ui(ui, pal));
                    });
                });
                ui.separator();
                for e in &self.errors {
                    ui.label(RichText::new(format!("Error: {e}")).color(pal.error).small());
                }
                ui.horizontal(|ui| {
                    if ui.button("Aceptar").clicked() {
                        match self.build() {
                            Ok(info) => outcome = Outcome::Accept(Box::new(info)),
                            Err(e) => self.errors = e,
                        }
                    }
                    if ui.button("Cancelar").clicked() {
                        outcome = Outcome::Cancel;
                    }
                    ui.label(
                        RichText::new("Los cambios se aplican como una sola acción y se pueden deshacer.")
                            .small()
                            .color(pal.text_muted),
                    );
                });
            });
        if !open {
            return Outcome::Cancel;
        }
        outcome
    }

    fn field(ui: &mut egui::Ui, label: &str, value: &mut String, width: f32) {
        ui.label(label);
        ui.add(egui::TextEdit::singleline(value).desired_width(width));
        ui.end_row();
    }

    fn text_field(&mut self, ui: &mut egui::Ui, label: &str, key: &'static str, hint: &str) {
        ui.label(label);
        let v = self.text.entry(key).or_default();
        ui.add(egui::TextEdit::singleline(v).desired_width(140.0).hint_text(hint));
        ui.end_row();
    }

    fn party(ui: &mut egui::Ui, id: &str, p: &mut Party, contractor: bool) {
        egui::Grid::new(id).num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
            Self::field(ui, "Razón social", &mut p.name, 340.0);
            Self::field(ui, "RFC", &mut p.rfc, 160.0);
            Self::field(ui, "Domicilio", &mut p.address, 340.0);
            Self::field(ui, "Ciudad", &mut p.city, 200.0);
            Self::field(ui, "Estado", &mut p.state, 200.0);
            Self::field(ui, "Código postal", &mut p.postal_code, 90.0);
            Self::field(ui, "Correo", &mut p.email, 240.0);
            Self::field(ui, "Teléfono", &mut p.phone, 160.0);
            Self::field(ui, "Representante legal", &mut p.legal_representative, 260.0);
            Self::field(ui, "Cargo", &mut p.representative_position, 200.0);
            if contractor {
                Self::field(ui, "Registro CMIC", &mut p.cmic_registry, 160.0);
                Self::field(ui, "Registro REPSE", &mut p.repse_registry, 160.0);
            }
        });
    }

    fn section_ui(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        match self.section {
            Section::General => {
                egui::Grid::new("pg").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    let d = &mut self.draft;
                    Self::field(ui, "Nombre *", &mut d.name, 340.0);
                    Self::field(ui, "Clave", &mut d.code, 160.0);
                    Self::field(ui, "Descripción", &mut d.description, 340.0);
                    Self::field(ui, "Ubicación", &mut d.location, 340.0);
                    Self::field(ui, "Ciudad", &mut d.city, 200.0);
                    Self::field(ui, "Estado", &mut d.state, 200.0);
                    ui.label("Tipo de obra");
                    egui::ComboBox::from_id_salt("pg_type").selected_text(d.work_type.label()).show_ui(ui, |ui| {
                        for w in WorkType::ALL {
                            ui.selectable_value(&mut d.work_type, w, w.label());
                        }
                    });
                    ui.end_row();
                });
                egui::Grid::new("pg_dates").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    self.text_field(ui, "Fecha de costos", "cost_date", "AAAA-MM-DD");
                    self.text_field(ui, "Fecha de inicio", "start_date", "AAAA-MM-DD");
                    self.text_field(ui, "Fecha de término", "end_date", "AAAA-MM-DD");
                });
                if self.draft.is_demo {
                    ui.label(
                        RichText::new("Esta es la obra de demostración: sus datos son ficticios.")
                            .color(pal.warn)
                            .small(),
                    );
                }
            }
            Section::Client => Self::party(ui, "pc", &mut self.draft.client, false),
            Section::Contractor => {
                ui.label(
                    RichText::new("Datos del concursante o contratista que elabora la propuesta.")
                        .small()
                        .color(pal.text_muted),
                );
                Self::party(ui, "pk", &mut self.draft.contractor, true);
            }
            Section::Responsibles => {
                ui.label(
                    RichText::new("Personas que firman los documentos (elaboró, revisó, autorizó…).")
                        .small()
                        .color(pal.text_muted),
                );
                let mut remove = None;
                egui::Grid::new("pr").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Función").strong());
                    ui.label(RichText::new("Nombre").strong());
                    ui.label(RichText::new("Cargo").strong());
                    ui.label("");
                    ui.end_row();
                    for (i, r) in self.draft.responsibles.iter_mut().enumerate() {
                        ui.add(egui::TextEdit::singleline(&mut r.role).desired_width(110.0));
                        ui.add(egui::TextEdit::singleline(&mut r.name).desired_width(180.0));
                        ui.add(egui::TextEdit::singleline(&mut r.position).desired_width(140.0));
                        if ui.small_button("Quitar").clicked() {
                            remove = Some(i);
                        }
                        ui.end_row();
                    }
                });
                if let Some(i) = remove {
                    self.draft.responsibles.remove(i);
                }
                if ui.button("Agregar responsable").clicked() {
                    self.draft.responsibles.push(Responsible::default());
                }
            }
            Section::Tender => {
                egui::Grid::new("pt").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    ui.label("Procedimiento");
                    let t = &mut self.draft.tender;
                    egui::ComboBox::from_id_salt("pt_kind").selected_text(t.kind.label()).show_ui(ui, |ui| {
                        for k in TenderKind::ALL {
                            ui.selectable_value(&mut t.kind, k, k.label());
                        }
                    });
                    ui.end_row();
                    Self::field(ui, "Número", &mut t.number, 240.0);
                    Self::field(ui, "Convocatoria", &mut t.call_number, 240.0);
                    Self::field(ui, "Descripción", &mut t.description, 340.0);
                });
                egui::Grid::new("pt_dates").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    self.text_field(ui, "Publicación", "tender_pub", "AAAA-MM-DD");
                    self.text_field(ui, "Apertura de propuestas", "tender_open", "AAAA-MM-DD");
                });
            }
            Section::Contract => {
                egui::Grid::new("pk2").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    Self::field(ui, "Número de contrato", &mut self.draft.contract.number, 240.0);
                });
                egui::Grid::new("pk_dates").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    self.text_field(ui, "Firma", "contract_sign", "AAAA-MM-DD");
                    self.text_field(ui, "Inicio", "contract_start", "AAAA-MM-DD");
                    self.text_field(ui, "Término", "contract_end", "AAAA-MM-DD");
                    self.text_field(ui, "Anticipo (%)", "advance", "0");
                });
                ui.label(RichText::new("El anticipo se usará en el cálculo de financiamiento (M1.6). Estimaciones y control de obra: M2.").small().color(pal.brand));
            }
            Section::Financial => {
                egui::Grid::new("pf").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    let f = &mut self.draft.financial;
                    Self::field(ui, "Moneda (ISO)", &mut f.currency, 60.0);
                    Self::field(ui, "Impuesto", &mut f.tax_name, 100.0);
                });
                egui::Grid::new("pf2").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    self.text_field(ui, "Tasa del impuesto (%)", "tax", "16");
                    ui.label("Indicador económico");
                    ui.add(egui::TextEdit::singleline(&mut self.draft.financial.indicator_name).desired_width(160.0));
                    ui.end_row();
                    self.text_field(ui, "Tasa del indicador (%)", "indicator", "0");
                    let mut has2 = self.draft.financial.secondary_currency.is_some();
                    ui.label("Segunda moneda");
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut has2, "").changed() {
                            self.draft.financial.secondary_currency = if has2 { Some("USD".into()) } else { None };
                        }
                        if let Some(c) = self.draft.financial.secondary_currency.as_mut() {
                            ui.add(egui::TextEdit::singleline(c).desired_width(60.0));
                        }
                    });
                    ui.end_row();
                    if self.draft.financial.secondary_currency.is_some() {
                        self.text_field(ui, "Tipo de cambio", "fx", "1");
                    }
                });
                ui.label(RichText::new("El presupuesto en dos monedas se completa en M1.9.").small().color(pal.brand));
            }
            Section::Calculation => {
                let r: &mut RoundingPolicy = &mut self.draft.rounding;
                egui::Grid::new("pcalc").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    ui.label("Decimales de cantidad");
                    ui.add(egui::DragValue::new(&mut r.quantity_decimals).range(0..=RoundingPolicy::MAX_DECIMALS));
                    ui.end_row();
                    ui.label("Decimales de precio unitario");
                    ui.add(egui::DragValue::new(&mut r.unit_price_decimals).range(0..=RoundingPolicy::MAX_DECIMALS));
                    ui.end_row();
                    ui.label("Decimales de importe");
                    ui.add(egui::DragValue::new(&mut r.amount_decimals).range(0..=RoundingPolicy::MAX_DECIMALS));
                    ui.end_row();
                    ui.label("Redondeo");
                    egui::ComboBox::from_id_salt("pcalc_s").selected_text(r.strategy.label()).show_ui(ui, |ui| {
                        for s in RoundingStrategy::ALL {
                            ui.selectable_value(&mut r.strategy, s, s.label());
                        }
                    });
                    ui.end_row();
                });
                ui.add_space(4.0);
                egui::Grid::new("pcalc2").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    ui.label("Etiquetas de niveles");
                    let v = self.text.entry("levels").or_default();
                    ui.add(
                        egui::TextEdit::singleline(v).desired_width(300.0).hint_text("Capítulo, Partida, Subpartida"),
                    );
                    ui.end_row();
                });
                ui.label(
                    RichText::new("Importe = cantidad redondeada × PU redondeado, redondeado a los decimales de importe. Los subtotales suman importes ya redondeados.")
                        .small()
                        .color(pal.text_muted),
                );
                ui.label(
                    RichText::new("Parámetros de FSR, costo horario y sobrecostos: M1.4 a M1.6.")
                        .small()
                        .color(pal.brand),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_validates_dates_and_numbers() {
        let mut d = ProjectDialog::new(ProjectInfo::default());
        d.text.insert("start_date", "2027-13-01".into());
        d.text.insert("tax", "dieciséis".into());
        let errs = d.build().unwrap_err();
        assert_eq!(errs.len(), 2);
        d.text.insert("start_date", "2027-01-10".into());
        d.text.insert("tax", "16%".into());
        d.text.insert("levels", "Capítulo, Partida".into());
        let info = d.build().unwrap();
        assert_eq!(info.start_date, NaiveDate::from_ymd_opt(2027, 1, 10));
        assert_eq!(info.financial.tax_rate.0, Decimal::from(16));
        assert_eq!(info.level_labels.len(), 2);
    }

    #[test]
    fn build_rejects_inverted_contract_dates_and_empty_name() {
        let mut d = ProjectDialog::new(ProjectInfo::default());
        d.draft.name = " ".into();
        d.text.insert("contract_start", "2027-02-01".into());
        d.text.insert("contract_end", "2027-01-01".into());
        let errs = d.build().unwrap_err();
        assert!(errs.iter().any(|e| e.contains("contrato")));
        assert!(errs.iter().any(|e| e.contains("nombre")));
    }
}
