//! Diálogo «Datos de la obra». Trabaja sobre una copia; al aceptar se aplica
//! como un solo comando (se puede deshacer).

use std::collections::HashMap;
use std::str::FromStr;

use chrono::NaiveDate;
use egui::RichText;
use neodapus_app::cost_ops::{CurrencyPreview, preview_currencies, reading};
use neodapus_app::{Command, ProjectDocument};
use neodapus_domain::{
    CostFormulaSet, Currency, CurrencySet, Party, Percent, ProjectInfo, Responsible, RoundingPolicy, RoundingStrategy,
    TenderKind, WorkType,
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

/// Lo que tiene una biblioteca: su nombre, su descripción y sus monedas.
const LIBRARY_TREE: [(&str, &[Section]); 2] =
    [("Datos", &[Section::Project]), ("Configuración", &[Section::Currencies])];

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
    /// Datos aceptados, como una sola acción.
    Accept(Box<Command>),
    Cancel,
}

/// Monedas en captura. Los factores se escriben como texto.
#[derive(Clone, Debug, PartialEq)]
struct CurrencyDraft {
    project: Currency,
    national: Currency,
    national_factor: String,
    has_foreign: bool,
    foreign: Currency,
    foreign_factor: String,
}

impl CurrencyDraft {
    fn new(set: &CurrencySet) -> Self {
        let foreign = set.foreign.clone();
        Self {
            project: set.project.clone(),
            national: set.national.clone(),
            national_factor: set.national.factor.to_string(),
            has_foreign: foreign.is_some(),
            foreign_factor: foreign.as_ref().map(|f| f.factor.to_string()).unwrap_or_default(),
            // Al activarla se propone el dólar, sin tipo de cambio: ese lo pone quien captura.
            foreign: foreign.unwrap_or_else(|| Currency::described("USD", Decimal::ONE)),
        }
    }

    /// `true` si esa moneda es la misma que la de la obra: su factor es 1 y no se edita.
    fn is_project(&self, c: &Currency) -> bool {
        c.code.trim().to_uppercase() == self.project.code.trim().to_uppercase()
    }

    /// Monedas capturadas, listas para comprobarse.
    fn build(&self) -> Result<CurrencySet, Vec<String>> {
        let mut errs = Vec::new();
        let mut with_factor = |c: &Currency, text: &str| {
            let factor = if self.is_project(c) {
                Decimal::ONE
            } else if text.trim().is_empty() {
                errs.push(format!("Factor de {}: falta capturarlo en Monedas.", c.code.trim()));
                Decimal::ONE
            } else {
                match neodapus_domain::Quantity::from_str(text) {
                    Ok(q) if q.0 > Decimal::ZERO => q.0,
                    Ok(_) => {
                        errs.push(format!("Factor de {}: debe ser mayor que cero.", c.code.trim()));
                        Decimal::ONE
                    }
                    Err(e) => {
                        errs.push(format!("Factor de {}: {}.", c.code.trim(), e.reason));
                        Decimal::ONE
                    }
                }
            };
            Currency { factor, ..c.clone() }
        };
        let national = with_factor(&self.national, &self.national_factor);
        let foreign = self.has_foreign.then(|| with_factor(&self.foreign, &self.foreign_factor));
        if !errs.is_empty() {
            return Err(errs);
        }
        Ok(CurrencySet { project: self.project.clone(), national, foreign }.tidy())
    }
}

const KEEP_AMOUNTS: &str = "hay importes que no se convierten y cambiarían de moneda; revíselos";

/// Efecto de las monedas en captura, o por qué no se pueden aplicar.
type CurrencyCheck = Result<CurrencyPreview, Vec<String>>;

/// Campos numéricos y de fecha se editan como texto y se validan al aceptar.
pub struct ProjectDialog {
    draft: ProjectInfo,
    /// Lo que tenía al abrirse, para saber si se capturó algo.
    opened: Box<(ProjectInfo, HashMap<&'static str, String>, CurrencyDraft)>,
    section: Section,
    project_tab: ProjectTab,
    text: HashMap<&'static str, String>,
    errors: Vec<String>,
    logo_error: Option<String>,
    /// Hoja con los campos y estilos traídos por «Importar parámetros»; se
    /// aplica al aceptar, en la misma acción que los datos.
    imported_sheet: Option<SheetSettings>,
    /// Fórmulas generales traídas de otra obra; se aplican al aceptar.
    imported_formulas: Option<CostFormulaSet>,
    /// Monedas de la obra y las que se están capturando.
    currencies: CurrencySet,
    money: CurrencyDraft,
    /// Última vista previa calculada y las monedas con que se calculó.
    preview: Option<(CurrencyDraft, CurrencyCheck)>,
    /// Monedas con las que se aceptó conservar los importes que no se convierten.
    /// Si después cambia algo, hay que aceptarlo otra vez.
    kept_for: Option<CurrencyDraft>,
    import_note: Option<String>,
    /// Se pidió elegir la obra de la que se importan parámetros.
    pub import_requested: bool,
    /// Se pidió abrir la vista de campos personalizados.
    pub fields_requested: bool,
    /// Los datos son de una biblioteca.
    library: bool,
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
        text.insert("levels", info.level_labels.join(", "));
        let currencies = CurrencySet::default().described();
        let money = CurrencyDraft::new(&currencies);
        Self {
            opened: Box::new((info.clone(), text.clone(), money.clone())),
            money,
            currencies,
            preview: None,
            kept_for: None,
            imported_formulas: None,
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
            library: false,
        }
    }

    pub fn in_library(mut self, library: bool) -> Self {
        self.library = library;
        self
    }

    fn page_label(&self, s: Section) -> &'static str {
        if self.library && s == Section::Project { "Biblioteca" } else { s.label() }
    }

    /// Diálogo con los datos y las monedas de una obra abierta.
    pub fn for_doc(doc: &ProjectDocument) -> Self {
        let currencies = doc.catalog.currencies.clone();
        let mut dialog = Self::new(doc.info.clone());
        dialog.money = CurrencyDraft::new(&currencies);
        dialog.opened.2 = dialog.money.clone();
        dialog.currencies = currencies;
        dialog
    }

    /// Monedas que se aplicarían. `None` = no cambiaron, así que no se exige nada a
    /// las que ya traía una obra anterior.
    fn build_currencies(&self) -> Result<Option<CurrencySet>, Vec<String>> {
        if self.money == CurrencyDraft::new(&self.currencies) {
            return Ok(None);
        }
        self.money.build().map(|set| (set != self.currencies).then_some(set))
    }

    /// Lo que cambiarían las monedas en captura, contra la obra. Solo se calcula
    /// otra vez cuando algo cambia.
    fn check_currencies(&mut self, doc: &ProjectDocument) -> CurrencyCheck {
        if let Some((money, check)) = &self.preview
            && *money == self.money
        {
            return check.clone();
        }
        let check = self.money.build().and_then(|set| preview_currencies(doc, &set).map_err(|e| vec![e.to_string()]));
        self.preview = Some((self.money.clone(), check.clone()));
        check
    }

    /// Escribe el nombre (recorrido de la interfaz).
    pub fn set_name(&mut self, name: &str) {
        self.draft.name = name.to_string();
    }

    /// Escribe el tipo de cambio de la moneda extranjera (recorrido de la interfaz).
    pub fn set_foreign_factor(&mut self, text: &str) {
        self.money.foreign_factor = text.to_string();
    }

    /// Escribe otro código para la moneda de la obra y el factor de la nacional
    /// (recorrido de la interfaz).
    pub fn set_project_code(&mut self, code: &str, national_factor: &str) {
        self.money.project = Currency::described(code, Decimal::ONE);
        self.money.national_factor = national_factor.to_string();
    }

    /// Vista previa que se está mostrando en Monedas (la usa la prueba de uso).
    pub fn preview(&self) -> Option<&CurrencyPreview> {
        self.preview.as_ref().filter(|(m, _)| *m == self.money).and_then(|(_, c)| c.as_ref().ok())
    }

    /// Si se capturó algo desde que se abrió.
    pub fn changed(&self) -> bool {
        let (draft, text, money) = &*self.opened;
        let same = |k: &'static str| self.text.get(k).map_or("", |s| s) == text.get(k).map_or("", |s| s);
        self.draft != *draft
            || !self.text.keys().chain(text.keys()).all(|k| same(k))
            || self.money != *money
            || self.imported_sheet.is_some()
            || self.imported_formulas.is_some()
    }

    /// Lo mismo que «Aceptar». Si algo no es válido, lo deja señalado en el diálogo.
    pub fn try_accept(&mut self, doc: &ProjectDocument) -> Result<Command, String> {
        self.accept(doc).map_err(|e| {
            self.errors = e;
            self.errors.join(" ")
        })
    }

    /// Todo lo aceptado como un solo comando.
    fn accept(&mut self, doc: &ProjectDocument) -> Result<Command, Vec<String>> {
        let (info, currencies) = match (self.build(), self.build_currencies()) {
            (Ok(i), Ok(c)) => (i, c),
            (i, c) => return Err([i.err(), c.err()].into_iter().flatten().flatten().collect()),
        };
        let mut keep_amounts = false;
        if currencies.is_some() {
            let kept = self.check_currencies(doc)?.kept;
            keep_amounts = self.kept_for.as_ref() == Some(&self.money);
            if !kept.is_empty() && !keep_amounts {
                // También llega aquí un cambio traído de otra obra que no se ha visto.
                self.section = Section::Currencies;
                return Err(vec![format!("Monedas: {KEEP_AMOUNTS} y marque la casilla para aceptarlo.")]);
            }
        }
        let imported = self.imported_sheet.is_some();
        let mut commands = vec![Command::SetProjectInfo(Box::new(info))];
        commands.extend(self.imported_sheet.clone().map(|s| Command::SetSheet(Box::new(s))));
        commands.extend(neodapus_app::cost_ops::apply_settings(
            &doc.catalog,
            currencies.as_ref().unwrap_or(&doc.catalog.currencies),
            self.imported_formulas.as_ref().unwrap_or(&doc.catalog.formulas),
            keep_amounts,
        ));
        if commands.len() == 1 && !self.library {
            return Ok(commands.remove(0));
        }
        let label = match (imported, self.library) {
            (true, _) => "Importar parámetros",
            (_, true) => "Modificar datos de la biblioteca",
            _ => "Modificar datos de la obra",
        };
        Ok(Command::Batch { label: label.into(), commands })
    }

    /// Importa los parámetros de `source` sobre lo capturado en el diálogo
    /// (sin aplicarlos todavía: se aplican al aceptar). `sheet` es la hoja
    /// actual de la obra.
    pub fn apply_import(&mut self, source: &neodapus_app::Peek, sheet: &SheetSettings) -> Result<(), String> {
        let current = self.build().map_err(|e| format!("corrija primero: {}", e.join("; ")))?;
        let base_sheet = self.imported_sheet.clone().unwrap_or_else(|| sheet.clone());
        let r = neodapus_app::params::import_parameters(&current, &base_sheet, source).map_err(|e| e.to_string())?;
        let section = self.section;
        let mut fresh = ProjectDialog::new(r.info).at(section);
        fresh.currencies = self.currencies.clone();
        fresh.money = r.currencies.as_ref().map_or_else(|| self.money.clone(), CurrencyDraft::new);
        fresh.imported_formulas = Some(r.formulas);
        let mut note = format!("Parámetros importados de «{}».", source.info().name);
        if r.currencies.is_none() {
            note.push_str(" Esa obra no dice su moneda: se conservan las monedas de esta.");
        }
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
        // Porcentajes con la misma lectura estricta del resto del programa.
        let pct = |k: &str, label: &str, errs: &mut Vec<String>| -> Option<Decimal> {
            let s = self.text.get(k).map(|s| s.as_str()).unwrap_or("");
            Percent::from_str(s).map(|p| p.0).map_err(|e| errs.push(format!("{label}: {}.", e.reason))).ok()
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
        // El tipo de cambio de M1.1 ya no se usa ni se captura (DP‑18): si el que
        // traía la obra es inválido, no impide aceptar lo demás.
        if info.financial.exchange_rate <= Decimal::ZERO {
            info.financial.exchange_rate = Decimal::ONE;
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

    pub fn show(&mut self, ctx: &egui::Context, pal: &Palette, doc: &ProjectDocument) -> Outcome {
        let mut outcome = Outcome::Open;
        let mut open = true;
        let what = if self.library { "Datos de la biblioteca" } else { "Parámetros generales de la obra" };
        let title = format!("{what} [{}]", self.draft.name);
        let tree: &[_] = if self.library { &LIBRARY_TREE } else { &TREE };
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
                            for (group, pages) in tree.iter().copied() {
                                egui::CollapsingHeader::new(RichText::new(group).strong())
                                    .id_salt(("pp_group", group))
                                    .default_open(true)
                                    .show(ui, |ui| {
                                        for s in pages.iter().copied() {
                                            let sel = self.section == s;
                                            let text = RichText::new(self.page_label(s)).color(if sel {
                                                pal.brand
                                            } else {
                                                pal.text
                                            });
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
                        crate::widgets::section(ui, pal, self.page_label(self.section));
                        egui::ScrollArea::vertical()
                            .id_salt("pp_body")
                            .max_height(body.y - 24.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.section_ui(ui, pal, doc));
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
                    let import = ui.add_enabled(!self.library, egui::Button::new("Importar parámetros…"));
                    let import = import.on_disabled_hover_text("Es para una obra").on_hover_text(
                        "Copia de otra obra el concursante y sus responsables, la información financiera, \
                         las monedas y sus tipos de cambio, las fórmulas generales de costo, los decimales y \
                         el redondeo, los niveles de agrupación, los campos personalizados y los estilos por \
                         nivel. Lo propio de esta obra no cambia.",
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
                            match self.accept(doc) {
                                Ok(cmd) => outcome = Outcome::Accept(Box::new(cmd)),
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
        let r = ui.add(egui::TextEdit::singleline(v).desired_width(140.0).hint_text(hint));
        crate::script::mark(ui.ctx(), format!("datos.campo.{key}"), r.rect);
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

    /// Página «Monedas» (`docs/DISEÑO_M1.2.md` §7.4).
    fn currencies_ui(&mut self, ui: &mut egui::Ui, pal: &Palette, doc: &ProjectDocument) {
        let saved = CurrencyDraft::new(&self.currencies);
        let mut changed_code = [false; 3];
        egui::Grid::new("pmon").num_columns(7).spacing([8.0, 5.0]).show(ui, |ui| {
            for h in ["", "Código", "Nombre", "Símbolo", "Abrev.", "Fracción", "Factor"] {
                ui.label(RichText::new(h).strong().color(pal.text_muted));
            }
            ui.end_row();
            let fixed = |ui: &mut egui::Ui, text: &str| ui.label(RichText::new(text).color(pal.text_muted));
            let m = &mut self.money;
            let own = if self.library { "Principal" } else { "De la obra" };
            changed_code[0] = currency_row(ui, own, "obra", &mut m.project);
            fixed(ui, "1 (fijo)");
            ui.end_row();
            changed_code[1] = currency_row(ui, "Nacional", "nacional", &mut m.national);
            if m.is_project(&m.national) {
                fixed(ui, "1 (= obra)");
            } else {
                factor_field(ui, "nacional", &mut m.national_factor);
            }
            ui.end_row();
            if m.has_foreign {
                changed_code[2] = currency_row(ui, "Extranjera", "extranjera", &mut m.foreign);
                if m.is_project(&m.foreign) {
                    fixed(ui, "1 (= obra)");
                } else {
                    factor_field(ui, "extranjera", &mut m.foreign_factor);
                }
                ui.end_row();
            }
        });
        let m = &mut self.money;
        // Un tipo de cambio vale para un par de monedas: si una cambia, el capturado
        // ya no aplica y se pide otro. Al regresar a la moneda guardada, regresa.
        let same = |a: &Currency, b: &Currency| a.code.trim().eq_ignore_ascii_case(b.code.trim());
        if changed_code[0] || changed_code[1] {
            let back = same(&m.project, &saved.project) && same(&m.national, &saved.national);
            m.national_factor = if back { saved.national_factor.clone() } else { String::new() };
        }
        if changed_code[0] || changed_code[2] {
            let back = saved.has_foreign && same(&m.project, &saved.project) && same(&m.foreign, &saved.foreign);
            m.foreign_factor = if back { saved.foreign_factor.clone() } else { String::new() };
        }
        let r = ui.checkbox(&mut m.has_foreign, "Usar moneda extranjera");
        crate::script::mark(ui.ctx(), "datos.moneda_extranjera", r.rect);
        let code = self.money.project.code.trim().to_uppercase();
        ui.label(
            RichText::new(format!(
                "El factor es cuántas unidades de esa moneda equivalen a 1 {code}: el tipo de cambio al revés de \
                 como se acostumbra. Costo base = nacional ÷ su factor + extranjero ÷ su factor.",
            ))
            .small()
            .color(pal.text_muted),
        );
        if let Ok(set) = self.money.build() {
            let readings: Vec<String> = [Some(&set.national), set.foreign.as_ref()]
                .into_iter()
                .flatten()
                .filter(|c| c.code != set.project.code)
                .filter_map(|c| reading(c, &set.project))
                .collect();
            if !readings.is_empty() {
                ui.label(RichText::new(format!("Es decir: {}.", readings.join(" · "))).strong());
            }
        }
        if self.money == saved {
            return;
        }
        ui.add_space(4.0);
        crate::widgets::section(ui, pal, "Vista previa del costo base");
        match self.check_currencies(doc) {
            Err(e) => {
                for e in e {
                    ui.colored_label(pal.error, e);
                }
            }
            Ok(p) => {
                let after = self.money.build().map(|s| s.project).unwrap_or_else(|_| self.money.project.clone());
                preview_ui(ui, pal, &p, &self.currencies.project, &after, &doc.info.rounding);
                if !p.kept.is_empty() {
                    ui.add_space(4.0);
                    ui.colored_label(pal.warn, "Estos importes conservan su número y cambian de moneda:");
                    for k in &p.kept {
                        ui.label(format!("• {k}"));
                    }
                    let mut accepted = self.kept_for.as_ref() == Some(&self.money);
                    let text = "Entiendo que no se convierten y se leerán en la moneda nueva";
                    let r = ui.checkbox(&mut accepted, text);
                    crate::script::mark(ui.ctx(), "datos.conservar_importes", r.rect);
                    self.kept_for = accepted.then(|| self.money.clone());
                }
                for n in &p.notes {
                    ui.label(RichText::new(n).small().color(pal.text_muted));
                }
            }
        }
    }

    fn pending(ui: &mut egui::Ui, pal: &Palette, stage: neodapus_app::Stage, text: &str) {
        ui.label(RichText::new(format!("{text} Disponible en {} · {}.", stage.code(), stage.title())).color(pal.brand));
    }

    fn section_ui(&mut self, ui: &mut egui::Ui, pal: &Palette, doc: &ProjectDocument) {
        use neodapus_app::Stage;
        match self.section {
            Section::Project if self.library => {
                egui::Grid::new("plib").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                    Self::field(ui, "Nombre *", &mut self.draft.name, 400.0);
                    ui.label("Descripción");
                    let text = egui::TextEdit::multiline(&mut self.draft.description);
                    ui.add(text.desired_width(400.0).desired_rows(3));
                    ui.end_row();
                });
            }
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
                    ui.label("Moneda de la obra");
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&self.money.project.code).strong());
                        ui.label(RichText::new("Se cambia en Monedas.").small().color(pal.text_muted));
                    });
                    ui.end_row();
                    Self::field(ui, "Impuesto", &mut self.draft.financial.tax_name, 100.0);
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
                self.currencies_ui(ui, pal, doc);
                ui.add_space(6.0);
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

/// Textos de una moneda. Devuelve `true` si cambió su código; entonces, si los
/// demás textos eran los usuales, se ponen los de la nueva.
fn currency_row(ui: &mut egui::Ui, label: &str, key: &str, c: &mut Currency) -> bool {
    ui.label(label);
    let before = c.clone();
    let r = ui.add_sized([44.0, 20.0], egui::TextEdit::singleline(&mut c.code).char_limit(3));
    crate::script::mark(ui.ctx(), format!("datos.moneda.{key}"), r.rect);
    let texts = |c: &Currency| [&c.name, &c.symbol, &c.abbreviation, &c.fraction].map(Clone::clone);
    if c.code != before.code {
        c.code = c.code.to_uppercase();
        let usual = Currency::described(before.code.trim(), before.factor);
        if texts(&before) == texts(&usual) || texts(&before).iter().all(String::is_empty) {
            *c = Currency::described(c.code.clone(), c.factor);
        }
    }
    let usual = Currency::described(c.code.trim(), c.factor);
    for (value, hint, width) in [
        (&mut c.name, &usual.name, 110.0),
        (&mut c.symbol, &usual.symbol, 40.0),
        (&mut c.abbreviation, &usual.abbreviation, 44.0),
        (&mut c.fraction, &usual.fraction, 74.0),
    ] {
        ui.add_sized([width, 20.0], egui::TextEdit::singleline(value).hint_text(hint.as_str()));
    }
    c.code != before.code
}

fn factor_field(ui: &mut egui::Ui, key: &str, v: &mut String) {
    let r = ui.add_sized([104.0, 20.0], egui::TextEdit::singleline(v).hint_text("capturar"));
    crate::script::mark(ui.ctx(), format!("datos.factor.{key}"), r.rect);
}

/// Recursos de muestra con su costo base antes y después.
fn preview_ui(
    ui: &mut egui::Ui,
    pal: &Palette,
    p: &CurrencyPreview,
    old: &Currency,
    new: &Currency,
    rounding: &RoundingPolicy,
) {
    if p.priced == 0 {
        ui.label(RichText::new("La obra todavía no tiene recursos con precio.").color(pal.text_muted));
        return;
    }
    let cost = |ui: &mut egui::Ui, c: &Currency, v: &Result<neodapus_domain::Money, String>| match v {
        Ok(m) => ui.label(RichText::new(c.format(*m, rounding.unit_price_decimals, rounding.strategy)).monospace()),
        Err(e) => ui.colored_label(pal.error, "Error").on_hover_text(e),
    };
    egui::Grid::new("pmon_preview").num_columns(3).striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
        for h in ["Recurso".to_string(), format!("Antes ({})", old.code), format!("Después ({})", new.code)] {
            ui.label(RichText::new(h).strong().color(pal.text_muted));
        }
        ui.end_row();
        for r in &p.samples {
            let short: String = r.label.chars().take(42).collect();
            let cut = if short.len() < r.label.len() { "…" } else { "" };
            ui.label(format!("{short}{cut}")).on_hover_text(&r.label);
            cost(ui, old, &r.before);
            cost(ui, new, &r.after);
            ui.end_row();
        }
    });
    ui.label(
        RichText::new(format!(
            "Cambia el costo base de {} de {} recurso(s) con precio. Los precios capturados y su historial no cambian.",
            p.changed, p.priced
        ))
        .small()
        .color(pal.text_muted),
    );
}

#[cfg(test)]
mod tests {
    use neodapus_app::Peek;

    use super::*;

    /// F-06: la ruta que dicen los avisos es la que tienen los menús.
    #[test]
    fn the_path_to_the_currencies_is_the_one_in_the_menus() {
        let (group, sections) = TREE[1];
        assert!(sections.contains(&Section::Currencies));
        let path = [
            neodapus_app::RibbonTab::Project.label(),
            crate::shell::ribbon::PROJECT_PARAMS,
            group,
            Section::Currencies.label(),
        ];
        assert_eq!(neodapus_app::CURRENCIES_PATH, path.join(" › "));
    }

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

    fn demo() -> ProjectDocument {
        neodapus_app::demo::demo_document()
    }

    #[test]
    fn accepting_without_touching_the_currencies_does_not_change_them() {
        let mut doc = demo();
        // Una obra de M1.1 puede traer un código que hoy no se aceptaría y un tipo de cambio inválido.
        doc.catalog.currencies.foreign.as_mut().unwrap().code = "DLS".into();
        doc.catalog.currencies.project.code = "pesos".into();
        doc.catalog.currencies.national.code = "pesos".into();
        doc.info.financial.exchange_rate = Decimal::ZERO;
        let mut d = ProjectDialog::for_doc(&doc);
        d.draft.city = "Salamanca".into();
        let cmd = d.accept(&doc).unwrap();
        assert!(matches!(cmd, Command::SetProjectInfo(_)));
        let currencies = doc.catalog.currencies.clone();
        cmd.apply(&mut doc).unwrap();
        assert_eq!((doc.info.city.as_str(), doc.catalog.currencies), ("Salamanca", currencies));
    }

    #[test]
    fn currencies_are_captured_checked_and_undone_with_the_rest() {
        let mut doc = demo();
        let before = doc.clone();
        let mut d = ProjectDialog::for_doc(&doc);
        // Obra en euros: hace falta el tipo de cambio de las dos monedas.
        d.money.project = Currency::described("EUR", Decimal::ONE);
        d.money.national_factor = String::new();
        d.money.foreign_factor = "1,10".into();
        let e = d.accept(&doc).unwrap_err();
        assert!(e.len() == 2 && e[0].contains("MXN: falta") && e[1].contains("USD"), "{e:?}");
        for (bad, why) in [("0", "mayor que cero"), ("-20", "mayor que cero"), ("0.1234567890123", "12 decimales")] {
            (d.money.national_factor, d.money.foreign_factor) = (bad.into(), "1.10".into());
            let e = d.accept(&doc).unwrap_err();
            assert!(e[0].contains(why), "{e:?}");
        }
        d.money.national_factor = "20".into();
        d.draft.city = "Salamanca".into();
        // Los precios de la hoja no se convierten: hay que aceptarlo, y otra vez si algo cambia.
        assert!(d.accept(&doc).unwrap_err()[0].contains("no se convierten"));
        d.kept_for = Some(d.money.clone());
        d.money.national_factor = "21".into();
        assert!(d.accept(&doc).unwrap_err()[0].contains("no se convierten"));
        d.money.national_factor = "20".into();
        let (inverse, _) = d.accept(&doc).unwrap().apply(&mut doc).unwrap();
        let c = &doc.catalog.currencies;
        assert_eq!((c.project.code.as_str(), c.project.symbol.as_str()), ("EUR", "€"));
        assert_eq!(c.foreign.as_ref().unwrap().factor.to_string(), "1.10");
        assert_eq!(doc.info.city, "Salamanca");
        inverse.apply(&mut doc).unwrap();
        assert_eq!(doc, before, "un solo deshacer regresa datos y monedas");
        // Quitar la extranjera con un costo en ella se rechaza en el diálogo, sin cerrarlo.
        let mut d = ProjectDialog::for_doc(&doc);
        d.money.has_foreign = false;
        assert!(d.accept(&doc).unwrap_err()[0].contains("MAT-009"));
    }

    #[test]
    fn importing_another_currency_does_not_change_the_prices_silently() {
        let source = {
            let mut s = ProjectDocument::new(ProjectInfo { name: "Fuente".into(), ..ProjectInfo::default() });
            s.catalog.currencies.project = Currency::described("USD", Decimal::ONE);
            s.catalog.currencies.national = Currency::described("MXN", Decimal::from(20));
            s.catalog.currencies.foreign = Some(Currency::described("USD", Decimal::ONE));
            s
        };
        let mut doc = demo();
        let prices = |d: &ProjectDocument| d.budget.concepts().iter().map(|n| n.unit_price).collect::<Vec<_>>();
        let before = prices(&doc);
        let mut d = ProjectDialog::for_doc(&doc).at(Section::Project);
        d.apply_import(&Peek::new(source.clone(), true), &doc.sheet).unwrap();
        let e = d.accept(&doc).unwrap_err();
        assert!(e[0].contains("no se convierten"), "{e:?}");
        assert!(d.section == Section::Currencies, "lleva a donde se ve qué cambiaría");
        assert!(d.preview().unwrap().kept.iter().any(|k| k.count == 18 && k.from == "MXN" && k.to == "USD"));
        d.kept_for = Some(d.money.clone());
        d.accept(&doc).unwrap().apply(&mut doc).unwrap();
        assert_eq!(doc.catalog.currencies.project.code, "USD");
        assert_eq!(prices(&doc), before);
    }

    #[test]
    fn a_frozen_version_with_a_malformed_code_stops_the_dialog_and_the_import() {
        let mut doc = demo();
        for c in [&mut doc.catalog.currencies.project, &mut doc.catalog.currencies.national] {
            c.code = "PESOS".into();
        }
        let now = chrono::NaiveDate::from_ymd_opt(2027, 1, 5).unwrap().and_hms_opt(8, 0, 0).unwrap();
        let kind = neodapus_domain::VersionKind::Contract;
        neodapus_app::versions::snapshot(&doc, kind, "Contrato", "", now).unwrap().apply(&mut doc).unwrap();
        let id = doc.versions.all()[0].id;
        Command::FreezeVersion { id, frozen: true }.apply(&mut doc).unwrap();
        // El tipo de cambio del dólar sí se cambia, y sin casilla: nada cambia de moneda.
        let mut rate = ProjectDialog::for_doc(&doc);
        rate.money.foreign_factor = "0.0625".into();
        let mut copy = doc.clone();
        rate.accept(&doc).unwrap().apply(&mut copy).unwrap();
        assert_eq!(copy.catalog.currencies.foreign.unwrap().factor.to_string(), "0.0625");
        assert_eq!((copy.catalog.currencies.project.code.as_str(), &copy.versions), ("PESOS", &doc.versions));
        // Escribiendo el código y con la casilla marcada.
        let mut typed = ProjectDialog::for_doc(&doc);
        typed.money.project = Currency::described("MXN", Decimal::ONE);
        typed.money.national = Currency::described("MXN", Decimal::ONE);
        // Importando las monedas de otra obra.
        let mut imported = ProjectDialog::for_doc(&doc);
        imported.apply_import(&Peek::new(demo(), true), &doc.sheet).unwrap();
        for mut d in [typed, imported] {
            d.kept_for = Some(d.money.clone());
            let e = d.accept(&doc).unwrap_err();
            assert!(e[0].contains("«Contrato» tiene sus precios en PESOS"), "{e:?}");
        }
    }

    #[test]
    fn importing_from_a_project_without_a_currency_keeps_the_ones_of_this_project() {
        let mut source = demo();
        source.info.rounding.unit_price_decimals = 4;
        let mut doc = ProjectDocument::new(ProjectInfo::default());
        doc.catalog.currencies.foreign = Some(Currency::described("EUR", Decimal::new(5, 2)));
        let before = doc.catalog.currencies.clone();
        let mut d = ProjectDialog::for_doc(&doc);
        d.apply_import(&Peek::new(source, false), &doc.sheet).unwrap();
        assert!(d.import_note.as_ref().unwrap().contains("no dice su moneda"));
        d.accept(&doc).unwrap().apply(&mut doc).unwrap();
        assert_eq!(doc.catalog.currencies, before);
        assert_eq!(doc.info.rounding.unit_price_decimals, 4);
    }

    #[test]
    fn imported_currencies_and_formulas_are_applied_on_accept() {
        use neodapus_domain::{CostPart, ResourceKind};
        let mut source = demo();
        source.catalog.currencies.foreign.as_mut().unwrap().factor = "0.04".parse().unwrap();
        source.catalog.formulas.set(ResourceKind::Material, CostPart::Foreign, "costo * 1.05").unwrap();
        let mut doc = ProjectDocument::new(ProjectInfo::default());
        let before = doc.clone();
        let mut d = ProjectDialog::for_doc(&doc);
        d.apply_import(&Peek::new(source.clone(), true), &doc.sheet).unwrap();
        let (inverse, _) = d.accept(&doc).unwrap().apply(&mut doc).unwrap();
        assert_eq!(doc.catalog.currencies, source.catalog.currencies);
        assert_eq!(doc.catalog.formulas, source.catalog.formulas);
        assert_eq!(doc.catalog.resources.len(), 0, "los recursos no se importan");
        inverse.apply(&mut doc).unwrap();
        assert_eq!(doc, before);
    }
}
