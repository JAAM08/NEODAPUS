//! Diálogos de las bibliotecas: crear una, y elegir entre dos archivos que tienen la misma
//! identidad (D‑150).

use std::path::{Path, PathBuf};

use egui::RichText;
use neodapus_app::libraries::{Collision, Facts};
use neodapus_app::{LIBRARY_FILE_EXTENSION, LibraryDocument};
use neodapus_domain::{Catalog, Currency, CurrencySet, LibraryInfo, initial_currency_code};
use rust_decimal::Decimal;

use crate::app::NeoApp;
use crate::script::mark;
use crate::theme::Palette;

pub struct NewLibraryDraft {
    pub name: String,
    pub description: String,
    pub folder: String,
    /// Monedas de la obra abierta, si hay.
    own: Option<CurrencySet>,
    use_own: bool,
    pub code: String,
}

pub enum Answer {
    Create(PathBuf, Box<LibraryDocument>),
    /// Usar ese archivo para una biblioteca registrada.
    Use {
        file_uid: String,
        path: PathBuf,
    },
}

#[derive(Default)]
pub struct LibraryDialogs {
    pub new: Option<NewLibraryDraft>,
    pub collision: Option<Collision>,
    /// Las que salieron de un respaldo y faltan de registrar: pueden preguntar, una por una.
    pub restored: Vec<PathBuf>,
    answer: Option<Answer>,
}

impl LibraryDialogs {
    pub fn is_open(&self) -> bool {
        self.new.is_some() || self.collision.is_some()
    }

    pub fn take(&mut self) -> Option<Answer> {
        self.answer.take()
    }
}

fn set_text(set: &CurrencySet) -> String {
    match &set.foreign {
        Some(f) => format!("{} y {}", set.national.code, f.code),
        None => set.national.code.clone(),
    }
}

impl NewLibraryDraft {
    pub fn new(folder: &Path, own: Option<CurrencySet>) -> Self {
        Self {
            name: String::new(),
            description: String::new(),
            folder: folder.display().to_string(),
            use_own: own.is_some(),
            code: own.as_ref().map_or_else(|| "MXN".into(), |s| s.project.code.clone()),
            own,
        }
    }

    /// El archivo y el contenido, o por qué todavía no se puede.
    pub fn build(&self) -> Result<(PathBuf, LibraryDocument), String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("Escriba el nombre de la biblioteca.".into());
        }
        if self.folder.trim().is_empty() {
            return Err("Elija la carpeta donde se guardará.".into());
        }
        let currencies = match &self.own {
            Some(set) if self.use_own => set.clone(),
            _ => {
                let code = initial_currency_code(&self.code).map_err(|e| format!("Moneda: {e}."))?;
                let one = Currency::described(&code, Decimal::ONE);
                CurrencySet { project: one.clone(), national: one, foreign: None }
            }
        };
        let path =
            Path::new(self.folder.trim()).join(format!("{}.{LIBRARY_FILE_EXTENSION}", super::safe_file_name(name)));
        if path.exists() {
            return Err(format!("Ya existe {}.", path.display()));
        }
        let info = LibraryInfo { name: name.into(), description: self.description.trim().into() };
        Ok((path, LibraryDocument { info, catalog: Catalog { currencies, ..Catalog::default() } }))
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    new_library(app, ctx);
    collision(app, ctx);
}

fn new_library(app: &mut NeoApp, ctx: &egui::Context) {
    let pal = app.palette;
    let Some(d) = app.dialogs.library.new.as_mut() else { return };
    let (mut close, mut accept) = (false, false);
    egui::Modal::new(egui::Id::unique("new_library")).show(ctx, |ui| {
        ui.set_width(540.0);
        ui.heading("Crear biblioteca de recursos");
        ui.add_space(4.0);
        egui::Grid::new("nl").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Nombre");
            let hint = "p. ej. Precios Bajío";
            let r = ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(380.0).hint_text(hint));
            mark(ui.ctx(), "biblioteca.nombre", r.rect);
            if ui.memory(|m| m.focused().is_none()) {
                r.request_focus();
            }
            ui.end_row();
            ui.label("Descripción");
            ui.add(egui::TextEdit::singleline(&mut d.description).desired_width(380.0));
            ui.end_row();
            ui.label("Monedas");
            ui.vertical(|ui| {
                if let Some(set) = &d.own {
                    let text = format!("Las de la obra abierta: {}", set_text(set));
                    ui.radio_value(&mut d.use_own, true, text);
                }
                ui.horizontal(|ui| {
                    if d.own.is_some() {
                        ui.radio_value(&mut d.use_own, false, "Solo una:");
                    }
                    let edit = egui::TextEdit::singleline(&mut d.code).desired_width(48.0).char_limit(3);
                    let r = ui.add_enabled(!d.use_own, edit);
                    mark(ui.ctx(), "biblioteca.moneda", r.rect);
                    if r.changed() {
                        d.code = d.code.to_uppercase();
                    }
                });
            });
            ui.end_row();
            ui.label("Crear en");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut d.folder).desired_width(340.0));
                let icon = crate::icons::Icon::Folder;
                if crate::widgets::tool_button(ui, &pal, icon, true, "Elegir carpeta").clicked()
                    && let Some(dir) =
                        crate::script::pick_folder(rfd::FileDialog::new().set_title("Carpeta de la biblioteca"))
                {
                    d.folder = dir.display().to_string();
                }
            });
            ui.end_row();
        });
        let note = "La lista de monedas y sus tipos de cambio se puede cambiar después, al abrir la biblioteca.";
        ui.label(RichText::new(note).small().color(pal.text_muted));
        let built = d.build();
        let (text, color) = match &built {
            Ok((path, _)) => (format!("Se guardará en {}", path.display()), pal.text_muted),
            Err(e) => (e.clone(), pal.warn),
        };
        ui.label(RichText::new(text).small().color(color));
        ui.add_space(6.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let r = ui.button("Cancelar");
            mark(ui.ctx(), "biblioteca.cancelar", r.rect);
            close = r.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape));
            let r = ui.add_enabled(built.is_ok(), egui::Button::new(RichText::new("Crear").strong()));
            mark(ui.ctx(), "biblioteca.crear", r.rect);
            accept = built.is_ok() && (r.clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)));
        });
    });
    if accept || close {
        let d = app.dialogs.library.new.take();
        if let Some(Ok((path, doc))) = d.filter(|_| accept).map(|d| d.build()) {
            app.dialogs.library.answer = Some(Answer::Create(path, Box::new(doc)));
        }
    }
}

pub fn when(t: Option<std::time::SystemTime>) -> String {
    t.map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%d/%m/%Y %H:%M").to_string())
        .unwrap_or_else(|| "sin fecha".into())
}

fn facts_ui(ui: &mut egui::Ui, pal: &Palette, title: &str, f: &Facts) {
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).strong());
        ui.label(format!("«{}»", f.name));
        ui.label(RichText::new(f.path.display().to_string()).monospace().small());
        match &f.problem {
            Some(p) => ui.colored_label(pal.warn, format!("No se puede usar: {p}.")),
            None => ui.label(format!("{} recurso(s) · guardada el {}", f.resources.unwrap_or(0), when(f.modified))),
        };
    });
}

fn collision(app: &mut NeoApp, ctx: &egui::Context) {
    let pal = app.palette;
    let Some(c) = &app.dialogs.library.collision else { return };
    // `Some(true)` = usar el otro archivo.
    let mut answer = None;
    egui::Modal::new(egui::Id::unique("library_collision")).show(ctx, |ui| {
        ui.set_width(600.0);
        ui.heading("Dos archivos son la misma biblioteca");
        ui.add_space(4.0);
        ui.label(if c.known.problem.is_some() {
            "Este archivo tiene la misma identidad que una biblioteca registrada que ya no se puede leer donde estaba. \
             Puede ser la misma, que se movió."
        } else {
            "Uno es copia del otro: hecha en el Explorador o salida de un respaldo. Solo puede quedar registrado uno: diga \
             cuál va a usar."
        });
        ui.add_space(4.0);
        facts_ui(ui, &pal, "La que está registrada", &c.known);
        facts_ui(ui, &pal, "La otra", &c.other);
        ui.add_space(4.0);
        let note = "Ningún archivo se modifica, se junta ni se borra. Si las dos deben existir por separado, abra una y use «Guardar como».";
        ui.label(RichText::new(note).small().color(pal.text_muted));
        ui.add_space(6.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Sin tecla Enter: se elige a propósito.
            let r = ui.button("Cancelar");
            mark(ui.ctx(), "identidad.cancelar", r.rect);
            if r.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                answer = Some(false);
            }
            let r = ui.button("Usar la otra");
            mark(ui.ctx(), "identidad.usar", r.rect);
            if r.clicked() {
                answer = Some(true);
            }
            if c.known.problem.is_none() {
                let r = ui.button("Dejar la registrada");
                mark(ui.ctx(), "identidad.dejar", r.rect);
                if r.clicked() {
                    answer = Some(false);
                }
            }
        });
    });
    if let Some(other) = answer
        && let Some(c) = app.dialogs.library.collision.take()
    {
        if other {
            app.dialogs.library.answer = Some(Answer::Use { file_uid: c.file_uid, path: c.other.path });
        } else {
            app.log.info("La lista de bibliotecas quedó como estaba.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_library_needs_a_name_a_folder_and_a_currency() {
        let dir = tempfile::tempdir().unwrap();
        let mut d = NewLibraryDraft::new(dir.path(), None);
        assert!(d.build().unwrap_err().contains("nombre"));
        d.name = " Precios: Bajío ".into();
        let (path, doc) = d.build().unwrap();
        assert_eq!(path.file_name().unwrap().to_str(), Some("Precios_ Bajío.neodapuslib"));
        assert_eq!((doc.info.name.as_str(), doc.catalog.currencies.project.code.as_str()), ("Precios: Bajío", "MXN"));
        std::fs::write(&path, "x").unwrap();
        assert!(d.build().unwrap_err().contains("Ya existe"));
        d.name = "Otra".into();
        for (code, ok) in [("", false), ("M", false), ("USD", true)] {
            d.code = code.into();
            assert_eq!(d.build().is_ok(), ok, "{code}");
        }
        d.folder = " ".into();
        assert!(d.build().unwrap_err().contains("carpeta"));
        // Con las monedas de la obra abierta, factores incluidos.
        let foreign = Some(Currency::described("USD", rust_decimal_macros::dec!(0.05)));
        let own = CurrencySet { foreign, ..CurrencySet::default() };
        let mut d = NewLibraryDraft::new(dir.path(), Some(own.clone()));
        d.name = "Dos".into();
        assert_eq!(d.build().unwrap().1.catalog.currencies, own);
    }
}
