//! Obras en carpeta: buscar obras, abrirlas y respaldar varias a la vez.

use std::path::PathBuf;

use egui::RichText;
use egui_extras::{Column, TableBuilder};

use crate::actions::Action;
use crate::app::NeoApp;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    if app.views.library.folder.is_empty() {
        let dir = app.prefs.default_dir.clone().unwrap_or_else(crate::app::default_projects_dir);
        app.views.library.folder = dir.display().to_string();
    }
    let mut search = false;
    ui.horizontal(|ui| {
        let st = &mut app.views.library;
        ui.label("Carpeta");
        ui.add(egui::TextEdit::singleline(&mut st.folder).desired_width(380.0));
        if crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Folder, true, "Elegir carpeta").clicked()
            && let Some(d) = rfd::FileDialog::new().set_title("Carpeta de obras").pick_folder()
        {
            st.folder = d.display().to_string();
            search = true;
        }
        ui.checkbox(&mut st.recursive, "Incluir subcarpetas");
        ui.add(
            egui::TextEdit::singleline(&mut st.query)
                .hint_text("Filtrar por nombre, clave, cliente…")
                .desired_width(220.0),
        );
        if ui.button("Buscar").clicked() {
            search = true;
        }
    });
    if search {
        search_now(app);
    }
    let st = &app.views.library;
    if let Some(e) = &st.error {
        ui.colored_label(pal.error, e);
    }
    let Some(scan) = st.scan.clone() else {
        ui.label(RichText::new("Elija una carpeta y pulse Buscar.").color(pal.text_muted));
        return;
    };
    ui.label(format!(
        "{} obra(s) encontradas{}{}.",
        scan.found.len(),
        if scan.unreadable.is_empty() {
            String::new()
        } else {
            format!(", {} archivo(s) que no se pudieron leer", scan.unreadable.len())
        },
        if scan.truncated {
            format!(" (se revisaron las primeras {})", neodapus_app::library::MAX_SCAN_FILES)
        } else {
            String::new()
        }
    ));
    let mut open: Option<PathBuf> = None;
    let mut toggle: Option<PathBuf> = None;
    TableBuilder::new(ui)
        .id_salt("library_table")
        .striped(true)
        .column(Column::initial(30.0))
        .column(Column::initial(90.0))
        .column(Column::remainder().at_least(200.0))
        .column(Column::initial(160.0))
        .column(Column::initial(120.0))
        .column(Column::initial(70.0))
        .column(Column::initial(70.0))
        .max_scroll_height(320.0)
        .header(22.0, |mut h| {
            for t in ["", "Clave", "Obra", "Cliente", "Costo directo", "Versiones", ""] {
                h.col(|ui| {
                    ui.strong(t);
                });
            }
        })
        .body(|mut body| {
            for p in &scan.found {
                body.row(22.0, |mut row| {
                    row.col(|ui| {
                        let mut on = app.views.library.selected.contains(&p.path);
                        if ui.checkbox(&mut on, "").changed() {
                            toggle = Some(p.path.clone());
                        }
                    });
                    row.col(|ui| {
                        ui.label(&p.code);
                    });
                    row.col(|ui| {
                        let name = if p.is_demo { format!("{} (demostración)", p.name) } else { p.name.clone() };
                        ui.label(name).on_hover_text(p.path.display().to_string());
                    });
                    row.col(|ui| {
                        ui.label(&p.client);
                    });
                    row.col(|ui| {
                        ui.label(RichText::new(p.direct_cost.format(2)).monospace());
                    });
                    row.col(|ui| {
                        ui.label(p.versions.to_string());
                    });
                    row.col(|ui| {
                        if ui.small_button("Abrir").clicked() {
                            open = Some(p.path.clone());
                        }
                    });
                });
            }
        });
    if let Some(p) = toggle {
        let sel = &mut app.views.library.selected;
        if !sel.remove(&p) {
            sel.insert(p);
        }
    }
    if let Some(p) = open {
        app.queue.push(Action::OpenPath(p));
    }
    for u in scan.unreadable.iter().take(5) {
        ui.label(RichText::new(format!("No se pudo leer {}: {}", u.path.display(), u.reason)).small().color(pal.warn));
    }
    ui.separator();
    let mut backup = false;
    ui.horizontal(|ui| {
        let st = &mut app.views.library;
        if ui.small_button("Seleccionar todas").clicked() {
            st.selected = scan.found.iter().map(|p| p.path.clone()).collect();
        }
        if ui.small_button("Ninguna").clicked() {
            st.selected.clear();
        }
        ui.label("Respaldar en");
        ui.add(egui::TextEdit::singleline(&mut st.dest).desired_width(300.0).hint_text("carpeta de respaldos"));
        if crate::widgets::tool_button(ui, &pal, crate::icons::Icon::Folder, true, "Elegir carpeta").clicked()
            && let Some(d) = rfd::FileDialog::new().set_title("Carpeta de respaldos").pick_folder()
        {
            st.dest = d.display().to_string();
        }
        let n = st.selected.len();
        if ui
            .add_enabled(n > 0 && !st.dest.trim().is_empty(), egui::Button::new(format!("Respaldar {n} obra(s)")))
            .clicked()
        {
            backup = true;
        }
    });
    if backup {
        backup_now(app);
    }
    for o in &app.views.library.last_backup {
        let (txt, color) = match &o.result {
            Ok(p) => (format!("Respaldada: {}  en  {}", o.source.display(), p.display()), pal.ok),
            Err(e) => (format!("Falló {}: {e}", o.source.display()), pal.error),
        };
        ui.label(RichText::new(txt).small().color(color));
    }
}

/// Busca con los datos del formulario (también lo usa el recorrido automático).
pub fn search_now(app: &mut NeoApp) {
    let st = &mut app.views.library;
    let dir = PathBuf::from(st.folder.trim());
    match neodapus_app::library::scan_folder(&app.store, &dir, st.recursive, &st.query) {
        Ok(scan) => {
            st.error = None;
            st.selected.retain(|p| scan.found.iter().any(|f| &f.path == p));
            st.scan = Some(scan);
        }
        Err(e) => {
            st.error = Some(e);
            st.scan = None;
        }
    }
}

/// Respalda las obras seleccionadas en la carpeta de destino.
pub fn backup_now(app: &mut NeoApp) {
    let st = &mut app.views.library;
    let dest = PathBuf::from(st.dest.trim());
    let sources: Vec<PathBuf> = st.selected.iter().cloned().collect();
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M").to_string();
    st.last_backup = neodapus_app::library::backup_many(&app.store, &sources, &dest, &stamp);
    let ok = st.last_backup.iter().filter(|o| o.result.is_ok()).count();
    let bad = st.last_backup.len() - ok;
    if bad == 0 {
        app.log.success(format!("{ok} obra(s) respaldadas en {}.", dest.display()));
    } else {
        app.log.warn(format!("{ok} obra(s) respaldadas; {bad} con error (vea Obras en carpeta)."));
    }
}
