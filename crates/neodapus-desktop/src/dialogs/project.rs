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
use neodapus_domain::SheetSettings;

/// Páginas del diálogo, agrupadas como en el árbol de la izquierda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Project,
    Contractor,
    Client,
    Tender,
    Financial,
    Calculation,
    Explosion,
    Currencies,
    Machinery,
    Levels,
    Contract,
    Agreement,
    Signatures,
}

/// Grupos del árbol de páginas.
const TREE: [(&str, &[Section]); 3] = [
    ("Datos", &[Section::Project, Section::Contractor, Section::Client, Section::Tender]),
    (
        "Configuración",
        &[
            Section::Financial,
            Section::Calculation,
            Section::Explosion,
            Section::Currencies,
            Section::Machinery,
            Section::Levels,
        ],
    ),
    ("Estimaciones", &[Section::Contract, Section::Agreement, Section::Signatures]),
];

impl Section {
    fn label(self) -> &'static str {
        match self {
            Self::Project => "Obra",
            Self::Contractor => "Concursante",
            Self::Client => "Cliente",
            Self::Tender => "Licitación",
            Self::Financial => "Información financiera",
            Self::Calculation => "Cálculos",
            Self::Explosion => "Explosión y suministros",
            Self::Currencies => "Monedas",
            Self::Machinery => "Maquinaria y equipo",
            Self::Levels => "Niveles de agrupación",
            Self::Contract => "Datos del contrato",
            Self::Agreement => "Convenios",
            Self::Signatures => "Firmas",
        }
    }
}

/// Fichas de la página «Obra».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProjectTab {
    General,
    Dates,
    Extra,
}

pub enum Outcome {
    Open,
    /// Datos aceptados y, si se importaron parámetros, la hoja nueva.
    Accept(Box<ProjectInfo>, Option<Box<SheetSettings>>),
    Cancel,
}

/// Campos numéricos y de fecha se editan como texto y se validan al aceptar.
pub struct ProjectDialog {
    draft: ProjectInfo,
    section: Section,
    project_tab: ProjectTab,
    text: HashMap<&'static str, String>,
    errors: Vec<String>,
    logo_error: Option<String>,
    /// Hoja con los campos y estilos traídos por «Importar parámetros»; se
    /// aplica al aceptar, en la misma acción que los datos.
    imported_sheet: Option<SheetSettings>,
    import_note: Option<String>,
    /// Se pidió elegir la obra de la que se importan parámetros.
    pub import_requested: bool,
    /// Se pidió abrir la vista de campos personalizados.
    pub fields_requested: bool,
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
        Self {
            draft: info,
            section: Section::Project,
            project_tab: ProjectTab::General,
            text,
            errors: Vec::new(),
            logo_error: None,
            imported_sheet: None,
            import_note: None,
            import_requested: false,
            fields_requested: false,
        }
    }

    /// Importa los parámetros de `source` sobre lo capturado en el diálogo
    /// (sin aplicarlos todavía: se aplican al aceptar). `sheet` es la hoja
    /// actual de la obra.
    pub fn apply_import(
        &mut self,
        source: &neodapus_app::ProjectDocument,
        sheet: &SheetSettings,
    ) -> Result<(), String> {
        let current = self.build().map_err(|e| format!("corrija primero: {}", e.join("; ")))?;
        let base_sheet = self.imported_sheet.clone().unwrap_or_else(|| sheet.clone());
        let r = neodapus_app::params::import_parameters(&current, &base_sheet, source).map_err(|e| e.to_string())?;
        let section = self.section;
        let mut fresh = ProjectDialog::new(r.info).at(section);
        let mut note = format!("Parámetros importados de «{}».", source.info.name);
        if !r.fields_imported.is_empty() {
            note.push_str(&format!(" Campos nuevos: {}.", r.fields_imported.join(", ")));
        }
        if !r.fields_skipped.is_empty() {
            note.push_str(&format!(" No se trajeron: {}.", r.fields_skipped.join("; ")));
        }
        note.push_str(" Se aplican al aceptar.");
        fresh.imported_sheet = Some(r.sheet);
        fresh.import_note = Some(note);
        *self = fresh;
        Ok(())
    }

    /// Abre el diálogo directamente en una página.
    pub fn at(mut self, section: Section) -> Self {
        self.section = section;
        self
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
        // Porcentajes y tipo de cambio con la misma lectura estricta del resto del programa.
        let pct = |k: &str, label: &str, errs: &mut Vec<String>| -> Option<Decimal> {
            let s = self.text.get(k).map(|s| s.as_str()).unwrap_or("");
            Percent::from_str(s).map(|p| p.0).map_err(|e| errs.push(format!("{label}: {}.", e.reason))).ok()
        };
        let num = |k: &str, label: &str, errs: &mut Vec<String>| -> Option<Decimal> {
            let s = self.text.get(k).map(|s| s.as_str()).unwrap_or("");
            neodapus_domain::Quantity::from_str(s)
                .map(|q| q.0)
                .map_err(|e| errs.push(format!("{label}: {}.", e.reason)))
                .ok()
        };
        info.cost_date = date("cost_date", "Fecha de costos", &mut errs);
        info.start_date = date("start_date", "Fecha de inicio", &mut errs);
        info.end_date = date("end_date", "Fecha de término", &mut errs);
        info.tender.publication_date = date("tender_pub", "Publicación", &mut errs);
        info.tender.opening_date = date("tender_open", "Apertura", &mut errs);
        info.contract.signing_date = date("contract_sign", "Firma", &mut errs);
        info.contract.start_date = date("contract_start", "Inicio del contrato", &mut errs);
        info.contract.end_date = date("contract_end", "Término del contrato", &mut errs);
        if let Some(v) = pct("advance", "Anticipo", &mut errs) {
            info.contract.advance_percent = Percent(v);
        }
        if let Some(v) = pct("tax", "Tasa de impuesto", &mut errs) {
            info.financial.tax_rate = Percent(v);
        }
        if let Some(v) = pct("indicator", "Tasa del indicador", &mut errs) {
            info.financial.indicator_rate = Percent(v);
        }
        if let Some(v) = num("fx", "Tipo de cambio", &mut errs) {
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
        let title = format!("Parámetros generales de la obra [{}]", self.draft.name);
        egui::Window::new(title)
            .id(egui::Id::unique("project_params"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let body = egui::vec2(760.0, (ctx.content_rect().height() - 220.0).clamp(240.0, 430.0));
                ui.allocate_ui_with_layout(body, egui::Layout::left_to_right(egui::Align::Min), |ui| {
                    ui.set_min_size(body);
                    // Árbol de páginas.
                    ui.vertical(|ui| {
                        ui.set_width(190.0);
                        egui::ScrollArea::vertical().id_salt("pp_tree").max_height(body.y).show(ui, |ui| {
                            for (group, pages) in TREE {
                                egui::CollapsingHeader::new(RichText::new(group).strong())
                                    .id_salt(("pp_group", group))
                                    .default_open(true)
                                    .show(ui, |ui| {
                                        for s in pages.iter().copied() {
                                            let sel = self.section == s;
                                            let text =
                                                RichText::new(s.label()).color(if sel { pal.brand } else { pal.text });
                                            let r = ui.selectable_label(sel, text);
                                            crate::script::mark(ui.ctx(), format!("datos.{}", s.label()), r.rect);
                                            if r.clicked() {
                                                self.section = s;
                                            }
                                        }
                                    });
                            }
                        });
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.set_min_width(540.0);
                        crate::widgets::section(ui, pal, self.section.label());
                        egui::ScrollArea::vertical()
                            .id_salt("pp_body")
                            .max_height(body.y - 24.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.section_ui(ui, pal));
                    });
                });
                ui.separator();
                for e in &self.errors {
                    ui.label(RichText::new(format!("Error: {e}")).color(pal.error).small());
                }
                if let Some(n) = &self.import_note {
                    ui.label(RichText::new(n).small().color(pal.ok));
                }
                ui.horizontal(|ui| {
                    let import = ui.button("Importar parámetros…").on_hover_text(
                        "Copia de otra obra el concursante y sus responsables, la información financiera, \
                         los decimales y el redondeo, los niveles de agrupación, los campos personalizados \
                         y los estilos por nivel. Lo propio de esta obra no cambia.",
                    );
                    crate::script::mark(ui.ctx(), "datos.importar", import.rect);
                    if import.clicked() {
                        self.import_requested = true;
                    }
                    ui.label(
                        RichText::new("Se aplica como una sola acción y se puede deshacer.")
                            .small()
                            .color(pal.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let cancel = ui.button("Cancelar");
                        crate::script::mark(ui.ctx(), "datos.cancelar", cancel.rect);
                        if cancel.clicked() {
                            outcome = Outcome::Cancel;
                        }
                        let accept = ui.button(RichText::new("Aceptar").strong());
                        crate::script::mark(ui.ctx(), "datos.aceptar", accept.rect);
                        if accept.clicked() {
                            match self.build() {
                                Ok(info) => {
                                    outcome = Outcome::Accept(Box::new(info), self.imported_sheet.take().map(Box::new))
                                }
                                Err(e) => self.errors = e,
                            }
                        }
                    });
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

    /// Divisiones administrativas del cliente (aparecen en los encabezados de reportes).
    fn divisions(ui: &mut egui::Ui, pal: &Palette, list: &mut Vec<neodapus_domain::Division>) {
        let mut remove = None;
        for (i, d) in list.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add_sized([140.0, 20.0], egui::TextEdit::singleline(&mut d.label).hint_text("Nivel"));
                ui.add_sized([300.0, 20.0], egui::TextEdit::singleline(&mut d.value).hint_text("Nombre"));
                if ui.small_button("Quitar").clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            list.remove(i);
        }
        if list.len() < neodapus_domain::MAX_DIVISIONS && ui.small_button("Agregar división").clicked() {
            let label = neodapus_domain::DEFAULT_DIVISION_LABELS.get(list.len()).copied().unwrap_or("División");
            list.push(neodapus_domain::Division { label: label.into(), value: String::new() });
        }
        ui.label(
            RichText::new("De la más general a la más particular (dependencia, dirección, departamento…).")
                .small()
                .color(pal.text_muted),
        );
    }

    /// Logotipo guardado dentro de la obra.
    fn logo(ui: &mut egui::Ui, pal: &Palette, logo: &mut Option<neodapus_domain::Logo>, error: &mut Option<String>) {
        ui.horizontal(|ui| {
            match logo {
                Some(l) => {
                    let n = l.bytes.len();
                    let size = if n < 1024 { format!("{n} bytes") } else { format!("{} KB", n.div_ceil(1024)) };
                    ui.label(format!("{} · {size}", l.format.key().to_uppercase()));
                }
                None => {
                    ui.label(RichText::new("Sin logotipo").color(pal.text_muted));
                }
            }
            if ui.button("Elegir imagen…").clicked()
                && let Some(p) = rfd::FileDialog::new()
                    .set_title("Logotipo (PNG o JPEG, máximo 1 MB)")
                    .add_filter("Imagen", &["png", "jpg", "jpeg"])
                    .pick_file()
            {
                match std::fs::read(&p).map_err(|e| e.to_string()).and_then(neodapus_domain::Logo::from_bytes) {
                    Ok(l) => {
                        *logo = Some(l);
                        *error = None;
                    }
                    Err(e) => *error = Some(format!("No se pudo usar {}: {e}", p.display())),
                }
            }
            if logo.is_some() && ui.small_button("Quitar").clicked() {
                *logo = None;
            }
        });
        if let Some(e) = error {
            ui.colored_label(pal.error, e.as_str());
        }
    }

    fn pending(ui: &mut egui::Ui, pal: &Palette, stage: neodapus_app::Stage, text: &str) {
        ui.label(RichText::new(format!("{text} Disponible en {} · {}.", stage.code(), stage.title())).color(pal.brand));
    }

    fn section_ui(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        use neodapus_app::Stage;
        match self.section {
            Section::Project => {
                ui.horizontal(|ui| {
                    for (t, l) in [
                        (ProjectTab::General, "Información general"),
                        (ProjectTab::Dates, "Fechas"),
                        (ProjectTab::Extra, "Información adicional"),
                    ] {
                        ui.selectable_value(&mut self.project_tab, t, l);
                    }
                });
                ui.separator();
                match self.project_tab {
                    ProjectTab::General => {
                        egui::Grid::new("pg").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                            let d = &mut self.draft;
                            Self::field(ui, "Obra *", &mut d.name, 400.0);
                            ui.label("Descripción");
                            ui.add(egui::TextEdit::multiline(&mut d.description).desired_width(400.0).desired_rows(3));
                            ui.end_row();
                            ui.label("Domicilio");
                            ui.add(egui::TextEdit::multiline(&mut d.location).desired_width(400.0).desired_rows(2));
                            ui.end_row();
                            Self::field(ui, "Ciudad", &mut d.city, 240.0);
                            Self::field(ui, "Estado", &mut d.state, 240.0);
                        });
                    }
                    ProjectTab::Dates => {
                        egui::Grid::new("pg_dates").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                            self.text_field(ui, "Fecha de costos", "cost_date", "AAAA-MM-DD");
                            self.text_field(ui, "Fecha de inicio", "start_date", "AAAA-MM-DD");
                            self.text_field(ui, "Fecha de término", "end_date", "AAAA-MM-DD");
                        });
                        ui.label(
                            RichText::new("La fecha de costos es la referencia de los precios; inicio y término alimentan el programa de obra (M1.7).")
                                .small()
                                .color(pal.text_muted),
                        );
                    }
                    ProjectTab::Extra => {
                        egui::Grid::new("pg_extra").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                            let d = &mut self.draft;
                            Self::field(ui, "Clave", &mut d.code, 160.0);
                            ui.label("Tipo de obra");
                            egui::ComboBox::from_id_salt("pg_type").selected_text(d.work_type.label()).show_ui(
                                ui,
                                |ui| {
                                    for w in WorkType::ALL {
                                        ui.selectable_value(&mut d.work_type, w, w.label());
                                    }
                                },
                            );
                            ui.end_row();
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Campos personalizados de la obra:").color(pal.text_muted));
                            if ui.small_button("Abrir campos personalizados").clicked() {
                                self.fields_requested = true;
                            }
                        });
                    }
                }
                if self.draft.is_demo {
                    ui.label(
                        RichText::new("Esta es la obra de demostración: sus datos son ficticios.")
                            .color(pal.warn)
                            .small(),
                    );
                }
            }
            Section::Client => {
                Self::party(ui, "pc", &mut self.draft.client, false);
                ui.add_space(6.0);
                crate::widgets::section(ui, pal, "Divisiones (dependencia)");
                Self::divisions(ui, pal, &mut self.draft.divisions);
                ui.add_space(6.0);
                crate::widgets::section(ui, pal, "Logotipo del cliente");
                Self::logo(ui, pal, &mut self.draft.client_logo, &mut self.logo_error);
            }
            Section::Contractor => {
                ui.label(
                    RichText::new("Datos del concursante o contratista que elabora la propuesta.")
                        .small()
                        .color(pal.text_muted),
                );
                Self::party(ui, "pk", &mut self.draft.contractor, true);
                ui.add_space(6.0);
                crate::widgets::section(ui, pal, "Logotipo del concursante");
                Self::logo(ui, pal, &mut self.draft.contractor_logo, &mut self.logo_error);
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
                });
                ui.label(
                    RichText::new("La tasa del indicador se usa en el financiamiento (M1.6).")
                        .small()
                        .color(pal.text_muted),
                );
            }
            Section::Currencies => {
                egui::Grid::new("pmon").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    ui.label("Moneda de la obra");
                    ui.label(RichText::new(&self.draft.financial.currency).strong());
                    ui.end_row();
                    let mut has2 = self.draft.financial.secondary_currency.is_some();
                    ui.label("Segunda moneda");
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut has2, "Usar").changed() {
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
                Self::pending(ui, pal, Stage::M1_9, "Precios y reportes en dos monedas.");
            }
            Section::Calculation => {
                crate::widgets::section(ui, pal, "Parámetros generales");
                let r = ui.checkbox(
                    &mut self.draft.rounding.group_quantities,
                    "Permitir capturar unidad y cantidad en los agrupadores",
                );
                crate::script::mark(ui.ctx(), "datos.cantidad_en_agrupadores", r.rect);
                r.on_hover_text(
                    "El precio unitario del agrupador es la suma de sus hijos y su importe es \
                     cantidad × precio unitario, como un renglón de concepto. Las cantidades de \
                     los conceptos no cambian.",
                );
                ui.add_enabled(
                    false,
                    egui::Checkbox::new(&mut true, "Actualizar importes de conceptos y agrupadores al momento"),
                )
                .on_disabled_hover_text("Siempre activo en NEODAPUS.");
                crate::widgets::section(ui, pal, "Número de decimales");
                let r: &mut RoundingPolicy = &mut self.draft.rounding;
                egui::Grid::new("pcalc").num_columns(4).spacing([10.0, 5.0]).show(ui, |ui| {
                    ui.label("Cantidades");
                    ui.add(egui::DragValue::new(&mut r.quantity_decimals).range(0..=RoundingPolicy::MAX_DECIMALS));
                    ui.label("Cantidades en matrices");
                    ui.add_enabled(false, egui::DragValue::new(&mut 6u32))
                        .on_disabled_hover_text(crate::widgets::pending_tooltip(Stage::M1_3, "Decimales en matrices"));
                    ui.end_row();
                    ui.label("Precios unitarios");
                    ui.add(egui::DragValue::new(&mut r.unit_price_decimals).range(0..=RoundingPolicy::MAX_DECIMALS));
                    ui.label("Factores");
                    ui.add_enabled(false, egui::DragValue::new(&mut 6u32)).on_disabled_hover_text(
                        crate::widgets::pending_tooltip(Stage::M1_4, "Decimales de factores (FSR)"),
                    );
                    ui.end_row();
                    ui.label("Importes");
                    ui.add(egui::DragValue::new(&mut r.amount_decimals).range(0..=RoundingPolicy::MAX_DECIMALS));
                    ui.label("Factores de sobrecostos");
                    ui.add_enabled(false, egui::DragValue::new(&mut 4u32)).on_disabled_hover_text(
                        crate::widgets::pending_tooltip(Stage::M1_6, "Decimales de sobrecostos"),
                    );
                    ui.end_row();
                    ui.label("Redondeo");
                    egui::ComboBox::from_id_salt("pcalc_s").selected_text(r.strategy.label()).show_ui(ui, |ui| {
                        for s in RoundingStrategy::ALL {
                            ui.selectable_value(&mut r.strategy, s, s.label());
                        }
                    });
                    ui.end_row();
                });
                ui.label(
                    RichText::new("Importe = cantidad redondeada × PU redondeado, redondeado a los decimales de importe. Los subtotales suman importes ya redondeados.")
                        .small()
                        .color(pal.text_muted),
                );
                crate::widgets::section(ui, pal, "Factores de ajuste de costos");
                ui.add_enabled(
                    false,
                    egui::RadioButton::new(true, "Por presupuesto por ejecutar (LOPSRM, procedimiento I)"),
                );
                ui.add_enabled(
                    false,
                    egui::RadioButton::new(false, "Por explosión de insumos por ejecutar (LOPSRM, procedimiento II)"),
                );
                Self::pending(ui, pal, Stage::M2, "Ajuste de costos en control de obra.");
            }
            Section::Explosion => {
                ui.add_enabled(
                    false,
                    egui::Checkbox::new(&mut false, "Explotar los componentes de los costos horarios"),
                )
                .on_disabled_hover_text(crate::widgets::pending_tooltip(Stage::M1_5, "Explosión de costos horarios"));
                Self::pending(ui, pal, Stage::M1_3, "Opciones de explosión de insumos y programa de suministros.");
            }
            Section::Machinery => {
                Self::pending(
                    ui,
                    pal,
                    Stage::M1_5,
                    "Parámetros de costo horario: vida económica, tasa de interés, seguros y combustibles.",
                );
            }
            Section::Levels => {
                egui::Grid::new("plev").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    ui.label("Etiquetas de niveles");
                    let v = self.text.entry("levels").or_default();
                    ui.add(
                        egui::TextEdit::singleline(v).desired_width(320.0).hint_text("Capítulo, Partida, Subpartida"),
                    );
                    ui.end_row();
                });
                ui.label(
                    RichText::new("Nombre de cada nivel de agrupador en la hoja (columna Tipo), separados por coma.")
                        .small()
                        .color(pal.text_muted),
                );
            }
            Section::Agreement => {
                Self::pending(ui, pal, Stage::M2, "Convenios modificatorios del contrato.");
            }
            Section::Signatures => {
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
        // Separadores mal colocados ya no se aceptan en silencio.
        d.text.insert("tax", "1,6".into());
        assert!(d.build().unwrap_err().iter().any(|e| e.starts_with("Tasa de impuesto")));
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
