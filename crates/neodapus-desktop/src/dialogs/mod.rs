//! Ventanas de diálogo del armazón: obra nueva, datos de la obra, columnas,
//! confirmación de cambios sin guardar, atajos y «Acerca de».

mod project;

use egui::RichText;
use neodapus_app::{APP_DISPLAY_NAME, APP_TECHNICAL_NAME, DEVELOPMENT_STAGE, PROJECT_FILE_EXTENSION};
use neodapus_domain::{ProjectInfo, WorkType};

use crate::app::NeoApp;
use crate::state::BudgetColumn;

pub use project::ProjectDialog;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmAnswer {
    Save,
    Discard,
    Cancel,
}

#[derive(Default)]
pub struct Dialogs {
    new_project: Option<ProjectInfo>,
    new_project_result: Option<ProjectInfo>,
    pub project: Option<ProjectDialog>,
    project_result: Option<ProjectInfo>,
    pub columns: bool,
    pub about: bool,
    pub shortcuts: bool,
    pub confirm_open: bool,
    confirm_result: Option<ConfirmAnswer>,
}

impl Dialogs {
    pub fn open_new_project(&mut self) {
        self.new_project = Some(ProjectInfo { name: String::new(), ..Default::default() });
    }
    pub fn open_project_params(&mut self, info: ProjectInfo) {
        self.project = Some(ProjectDialog::new(info));
    }
    pub fn take_new_project(&mut self) -> Option<ProjectInfo> {
        self.new_project_result.take()
    }
    pub fn take_project_params(&mut self) -> Option<ProjectInfo> {
        self.project_result.take()
    }
    pub fn take_confirm(&mut self) -> Option<ConfirmAnswer> {
        self.confirm_result.take()
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    new_project(app, ctx);
    if let Some(mut dlg) = app.dialogs.project.take() {
        match dlg.show(ctx, &app.palette) {
            project::Outcome::Open => app.dialogs.project = Some(dlg),
            project::Outcome::Accept(info) => app.dialogs.project_result = Some(*info),
            project::Outcome::Cancel => {}
        }
    }
    columns(app, ctx);
    confirm(app, ctx);
    about(app, ctx);
    shortcuts(app, ctx);
}

fn new_project(app: &mut NeoApp, ctx: &egui::Context) {
    let pal = app.palette;
    let Some(draft) = app.dialogs.new_project.as_mut() else { return };
    let mut close = false;
    let mut accept = false;
    egui::Modal::new(egui::Id::unique("new_project")).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.heading("Nueva obra");
        ui.label(
            RichText::new("Los demás datos (cliente, licitación, finanzas) se capturan en «Datos de la obra».")
                .small()
                .color(pal.text_muted),
        );
        ui.add_space(6.0);
        egui::Grid::new("np").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Nombre *");
            let r = ui.add(
                egui::TextEdit::singleline(&mut draft.name)
                    .desired_width(300.0)
                    .hint_text("p. ej. Local comercial Irapuato"),
            );
            if r.gained_focus() || ui.memory(|m| m.focused().is_none()) {
                r.request_focus();
            }
            ui.end_row();
            ui.label("Clave");
            ui.add(egui::TextEdit::singleline(&mut draft.code).desired_width(160.0));
            ui.end_row();
            ui.label("Tipo de obra");
            egui::ComboBox::from_id_salt("np_type").selected_text(draft.work_type.label()).show_ui(ui, |ui| {
                for w in WorkType::ALL {
                    ui.selectable_value(&mut draft.work_type, w, w.label());
                }
            });
            ui.end_row();
            ui.label("Ciudad");
            ui.add(egui::TextEdit::singleline(&mut draft.city).desired_width(200.0));
            ui.end_row();
            ui.label("Estado");
            ui.add(egui::TextEdit::singleline(&mut draft.state).desired_width(200.0));
            ui.end_row();
        });
        ui.add_space(8.0);
        let valid = !draft.name.trim().is_empty();
        ui.horizontal(|ui| {
            if ui.add_enabled(valid, egui::Button::new("Crear obra")).clicked()
                || (valid && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                accept = true;
            }
            if ui.button("Cancelar").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
            if !valid {
                ui.label(RichText::new("El nombre es obligatorio.").small().color(pal.warn));
            }
        });
    });
    if accept {
        let mut info = app.dialogs.new_project.take().unwrap_or_default();
        info.name = info.name.trim().to_string();
        app.dialogs.new_project_result = Some(info);
    } else if close {
        app.dialogs.new_project = None;
    }
}

fn columns(app: &mut NeoApp, ctx: &egui::Context) {
    if !app.dialogs.columns {
        return;
    }
    let mut open = true;
    egui::Window::new("Columnas de la hoja de presupuesto")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Marque las columnas visibles. El orden y el ancho se ajustan en la hoja.")
                    .small()
                    .color(app.palette.text_muted),
            );
            for c in BudgetColumn::ALL {
                let mut visible = !app.prefs.hidden_columns.contains(&c);
                if ui.add_enabled(c.can_hide(), egui::Checkbox::new(&mut visible, c.label())).changed() {
                    if visible {
                        app.prefs.hidden_columns.remove(&c);
                    } else {
                        app.prefs.hidden_columns.insert(c);
                    }
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Restablecer").clicked() {
                    app.prefs.hidden_columns = crate::state::Prefs::default().hidden_columns;
                }
                ui.label(RichText::new("Campos personalizados y calculados: M1.1").small().color(app.palette.brand));
            });
        });
    app.dialogs.columns = open;
}

fn confirm(app: &mut NeoApp, ctx: &egui::Context) {
    if !app.dialogs.confirm_open {
        return;
    }
    let name = app.session.as_ref().map(|s| s.title().to_string()).unwrap_or_default();
    let mut answer = None;
    egui::Modal::new(egui::Id::unique("confirm_discard")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading("Cambios sin guardar");
        ui.label(format!("La obra «{name}» tiene cambios sin guardar. ¿Desea guardarlos antes de continuar?"));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Guardar").clicked() {
                answer = Some(ConfirmAnswer::Save);
            }
            if ui.button("No guardar").clicked() {
                answer = Some(ConfirmAnswer::Discard);
            }
            if ui.button("Cancelar").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                answer = Some(ConfirmAnswer::Cancel);
            }
        });
    });
    if let Some(a) = answer {
        app.dialogs.confirm_open = false;
        app.dialogs.confirm_result = Some(a);
    }
}

fn about(app: &mut NeoApp, ctx: &egui::Context) {
    if !app.dialogs.about {
        return;
    }
    let pal = app.palette;
    let mut open = true;
    egui::Window::new(format!("Acerca de {APP_DISPLAY_NAME}")).open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.label(RichText::new(format!("{APP_DISPLAY_NAME} · etapa {DEVELOPMENT_STAGE} · versión {}", env!("CARGO_PKG_VERSION"))).strong());
        ui.label(format!(
            "Nombre comercial y nombre técnico («{APP_TECHNICAL_NAME}») provisionales. Archivo de obra: SQLite con extensión .{PROJECT_FILE_EXTENSION}."
        ));
        ui.add_space(4.0);
        ui.label("Licencia GPL-3.0-or-later. JADIT — JADA Ingeniería Integral.");
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Desarrollo de sala limpia: toma como referencia funcional la forma de trabajo de los programas de presupuestos usados en México, \
                 sin copiar su código, íconos, imágenes, textos ni formatos. Identidad visual propia.",
            )
            .small()
            .color(pal.text_muted),
        );
    });
    app.dialogs.about = open;
}

pub const SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+N", "Nueva obra"),
    ("Ctrl+O", "Abrir obra"),
    ("Ctrl+S", "Guardar"),
    ("Ctrl+Mayús+S", "Guardar como"),
    ("Ctrl+P", "Datos de la obra"),
    ("Ctrl+Z", "Deshacer"),
    ("Ctrl+Y · Ctrl+Mayús+Z", "Rehacer"),
    ("Ctrl+F", "Buscar en la obra"),
    ("Insert · Ctrl+Enter", "Insertar concepto"),
    ("Ctrl+G · Ctrl+Mayús+Insert", "Insertar agrupador"),
    ("Supr", "Eliminar selección"),
    ("F2", "Editar descripción"),
    ("Enter", "Editar cantidad (en concepto) / aplicar edición"),
    ("Tab · Mayús+Tab", "Siguiente / anterior celda en edición"),
    ("Esc", "Cancelar edición / quitar selección"),
    ("↑ ↓ · Re Pág · Av Pág", "Moverse entre renglones (Mayús extiende la selección)"),
    ("← →", "Contraer / expandir agrupador"),
    ("Alt+↑ · Alt+↓", "Subir / bajar renglón"),
    ("Alt+→ · Alt+←", "Sangrar / desangrar"),
    ("Ctrl+C · Ctrl+V", "Copiar / pegar renglones (formato Excel)"),
    ("Ctrl+A", "Seleccionar todo"),
    ("F7 · F8", "Mostrar u ocultar explorador / panel inferior"),
    ("Ctrl+F1", "Contraer o expandir la cinta"),
    ("F1", "Esta lista"),
];

fn shortcuts(app: &mut NeoApp, ctx: &egui::Context) {
    if !app.dialogs.shortcuts {
        return;
    }
    let mut open = true;
    egui::Window::new("Atajos de teclado")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            egui::Grid::new("shortcuts").num_columns(2).striped(true).spacing([16.0, 3.0]).show(ui, |ui| {
                for (k, d) in SHORTCUTS {
                    ui.label(RichText::new(*k).monospace());
                    ui.label(*d);
                    ui.end_row();
                }
            });
        });
    app.dialogs.shortcuts = open;
}
