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
        let r = ui.button("Buscar");
        crate::script::mark(ui.ctx(), "obras.buscar", r.rect);
        if r.clicked() {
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
                        let r = ui.checkbox(&mut on, "");
                        let file = p.path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                        crate::script::mark(ui.ctx(), format!("obras.sel.{file}"), r.rect);
                        if r.changed() {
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
                        ui.label(RichText::new(p.direct_cost.format(2, p.rounding)).monospace());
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
        let r = ui.checkbox(&mut st.zip, "En un solo .zip");
        crate::script::mark(ui.ctx(), "obras.zip", r.rect);
        r.on_hover_text(
            "Guarda todas las obras seleccionadas en un archivo comprimido; se comprueba abriendo cada obra desde el .zip.",
        );
        let n = st.selected.len();
        let r =
            ui.add_enabled(n > 0 && !st.dest.trim().is_empty(), egui::Button::new(format!("Respaldar {n} obra(s)")));
        crate::script::mark(ui.ctx(), "obras.respaldar", r.rect);
        if r.clicked() {
            backup = true;
        }
    });
    if backup {
        backup_now(app);
    }
    let tip = "Extrae las obras y bibliotecas de un .zip a la carpeta que elija y comprueba que abran.";
    let r = ui.button("Restaurar un respaldo .zip…").on_hover_text(tip);
    crate::script::mark(ui.ctx(), "obras.restaurar_zip", r.rect);
    if r.clicked() {
        ask_restore_zip(app);
    }
    if let Some(z) = &app.views.library.last_zip {
        ui.label(RichText::new(format!("Respaldo comprimido: {}", z.display())).small().color(pal.ok));
    }
    for o in &app.views.library.last_backup {
        let (txt, color) = match &o.result {
            Ok(p) => (format!("Correcto: {}  en  {}", o.source.display(), p.display()), pal.ok),
            Err(e) => (format!("Falló {}: {e}", o.source.display()), pal.error),
        };
        ui.label(RichText::new(txt).small().color(color));
    }
}

/// Pide el `.zip` y la carpeta, y lo restaura.
pub fn ask_restore_zip(app: &mut NeoApp) {
    let zip = rfd::FileDialog::new().set_title("Respaldo .zip").add_filter("Respaldo comprimido", &["zip"]);
    let Some(zip) = crate::script::pick_file(zip) else { return };
    let dest = rfd::FileDialog::new().set_title("Carpeta donde dejar lo que trae el respaldo");
    let Some(dest) = crate::script::pick_folder(dest) else { return };
    restore_zip_now(app, &zip, &dest);
}

/// Extrae un respaldo `.zip` en `dest` (también lo usa la prueba de uso).
pub fn restore_zip_now(app: &mut NeoApp, zip: &std::path::Path, dest: &std::path::Path) {
    let (store, zip, dest) = (app.store, zip.to_path_buf(), dest.to_path_buf());
    app.run_task("Restaurando el respaldo…", crate::tasks::weight([zip.as_path()]), move |control| {
        let r = neodapus_app::library::restore_zip_with(&store, &zip, &dest, Default::default(), control);
        Box::new(move |app| match r {
            Ok(out) => {
                app.log.success(format!("{} archivo(s) restaurados en {}.", out.len(), dest.display()));
                out.iter().flat_map(|o| &o.notices).for_each(|n| app.log.warn(n.clone()));
                // Una biblioteca se reconoce por su identidad: si ya hay registrada otra copia de
                // la misma, se pregunta cuál usar.
                let libraries = out.iter().filter_map(|o| o.result.as_ref().ok());
                let libraries = libraries.filter(|p| {
                    p.extension().is_some_and(|e| e.eq_ignore_ascii_case(neodapus_app::LIBRARY_FILE_EXTENSION))
                });
                app.dialogs.library.restored = libraries.cloned().collect();
                app.views.library.last_zip = None;
                app.views.library.last_backup = out;
            }
            Err(e) => app.log.error(format!("No se pudo restaurar {}: {e}", zip.display())),
        })
    });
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
    let st = &app.views.library;
    let dest = PathBuf::from(st.dest.trim());
    let sources: Vec<PathBuf> = st.selected.iter().cloned().collect();
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M").to_string();
    if !dest.is_dir() {
        app.log.error(format!("«{}» no es una carpeta.", dest.display()));
        return;
    }
    let (store, zipped) = (app.store, st.zip);
    app.run_task("Respaldando…", crate::tasks::weight(sources.iter().map(PathBuf::as_path)), move |control| {
        use neodapus_app::library::{backup_many_watched, backup_many_zip_watched, zip_backup_path};
        let (out, zip) = if zipped {
            let r = backup_many_zip_watched(&store, &sources, &zip_backup_path(&dest, &stamp), control);
            (r.outcomes, r.zip)
        } else {
            (backup_many_watched(&store, &sources, &dest, &stamp, control), None)
        };
        Box::new(move |app| {
            let ok = out.iter().filter(|o| o.result.is_ok()).count();
            let bad = out.len() - ok;
            if bad == 0 {
                app.log.success(format!("{ok} archivo(s) respaldados en {}.", dest.display()));
            } else {
                app.log.warn(format!("{ok} archivo(s) respaldados; {bad} con error (vea Obras en carpeta)."));
            }
            out.iter().flat_map(|o| &o.notices).for_each(|n| app.log.warn(n.clone()));
            (app.views.library.last_backup, app.views.library.last_zip) = (out, zip);
        })
    });
}
