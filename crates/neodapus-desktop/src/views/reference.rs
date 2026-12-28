//! «Biblioteca» (Insumos): las bibliotecas registradas en este equipo, cuál es la activa y
//! cómo está el archivo de cada una.

use egui::RichText;
use egui_extras::{Column, TableBuilder};
use neodapus_app::libraries::{self, State};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::script::mark;

const RESTORE_TIP: &str = "Deja en la carpeta que elija lo que trae el .zip, sin escribir encima de nada. Si ya está registrada otra copia de la misma biblioteca, se pregunta cuál usar";
const BACKUP_TIP: &str = "Guarda en un .zip el archivo completo, con sus documentos, y comprueba que abra. Puede llevar lo que quitó: para mandarla a alguien, use «Guardar como»";

/// Lo que se leyó de cada archivo. Se vuelve a leer al entrar a la vista, después de
/// cambiar algo o al pedirlo: no en cada cuadro.
#[derive(Clone, Debug, Default)]
pub struct ReferenceState {
    states: Option<Vec<(String, State)>>,
}

impl ReferenceState {
    pub fn forget(&mut self) {
        self.states = None;
    }
}

/// Nombre de la activa, para los encabezados.
pub fn active_text(app: &NeoApp) -> String {
    match app.prefs.libraries.active() {
        Some(e) => format!("Biblioteca activa: {}", e.name),
        None => "Sin biblioteca activa".into(),
    }
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let text = "Una biblioteca guarda sus recursos aparte de las obras. De la activa se toman los recursos al buscarlos con F5 y al dar de alta por clave.";
    ui.label(RichText::new(text).color(pal.text_muted));
    ui.horizontal(|ui| {
        for (key, label, tip, action) in [
            ("nueva", "Crear biblioteca…", "Un archivo nuevo, vacío", Action::NewLibrary),
            ("registrar", "Registrar una que ya existe…", "Elegir su archivo", Action::RegisterLibrary),
            ("restaurar", "Restaurar un respaldo .zip…", RESTORE_TIP, Action::RestoreZip),
        ] {
            let r = ui.button(label).on_hover_text(tip);
            mark(ui.ctx(), format!("bibliotecas.{key}"), r.rect);
            if r.clicked() {
                app.queue.push(action);
            }
        }
        if ui.button("Volver a revisar").on_hover_text("Leer otra vez los archivos").clicked() {
            app.views.reference.forget();
        }
    });
    let r =
        ui.checkbox(&mut app.prefs.propose_new, "Proponer enviar a la biblioteca activa cada recurso nuevo de la obra");
    mark(ui.ctx(), "bibliotecas.proponer", r.rect);
    r.on_hover_text("Al dar de alta un recurso se abre la ventana para enviarlo. Nada se envía sin confirmar");
    ui.separator();
    if app.prefs.libraries.entries().is_empty() {
        ui.label(RichText::new("No hay bibliotecas registradas en este equipo.").color(pal.text_muted));
        return;
    }
    if app.views.reference.states.is_none() {
        let entries = app.prefs.libraries.entries();
        let read = entries.iter().map(|e| (e.file_uid.clone(), libraries::state(&app.libraries, e))).collect();
        app.views.reference.states = Some(read);
    }
    let states = app.views.reference.states.clone().unwrap_or_default();
    let entries = app.prefs.libraries.entries().to_vec();
    let mut active = app.prefs.libraries.active().map(|e| e.file_uid.clone());
    let before = active.clone();
    let open = app.session.as_ref().and_then(|s| s.library_uid()).map(str::to_string);
    let mut forget = None;
    let queue = &mut app.queue;
    // Con poco ancho se encogen el nombre y la ruta, que se leen al pasar el ratón: los tres
    // botones de cada biblioteca siempre quedan a la vista.
    let narrow = ui.available_width() < 880.0;
    let [active_w, name_w, count_w, path_w] =
        if narrow { [44.0, 110.0, 62.0, 60.0] } else { [50.0, 190.0, 80.0, 180.0] };
    TableBuilder::new(ui)
        .id_salt(("bibliotecas", narrow))
        .striped(true)
        .column(Column::initial(active_w))
        .column(Column::initial(name_w).clip(true))
        .column(Column::initial(count_w))
        .column(Column::remainder().at_least(path_w).clip(true))
        .column(Column::initial(if narrow { 330.0 } else { 350.0 }))
        .header(22.0, |mut h| {
            for t in ["Activa", "Biblioteca", "Recursos", "Archivo", ""] {
                h.col(|ui| {
                    ui.strong(t);
                });
            }
        })
        .body(|mut body| {
            for (n, e) in entries.iter().enumerate() {
                let state = states.iter().find(|(uid, _)| *uid == e.file_uid).map(|(_, s)| s);
                let ready = matches!(state, Some(State::Ready(_)));
                body.row(24.0, |mut row| {
                    row.col(|ui| {
                        let r = ui.radio(active.as_ref() == Some(&e.file_uid), "");
                        mark(ui.ctx(), format!("bibliotecas.activa.{n}"), r.rect);
                        if r.on_hover_text("Usar esta biblioteca").clicked() {
                            active = Some(e.file_uid.clone());
                        }
                    });
                    row.col(|ui| {
                        let name = match state {
                            Some(State::Ready(id)) => &id.info.name,
                            _ => &e.name,
                        };
                        ui.add(egui::Label::new(name).truncate());
                    });
                    row.col(|ui| {
                        if let Some(State::Ready(id)) = state {
                            ui.label(id.resources.to_string());
                        }
                    });
                    row.col(|ui| {
                        let path = e.path.display().to_string();
                        let problem = match state {
                            Some(State::Missing) => Some("No se encuentra".to_string()),
                            Some(State::Replaced(id)) => Some(format!("Ahí hay otra, «{}»", id.info.name)),
                            Some(State::Unreadable(why)) => Some(format!("No se puede leer: {why}")),
                            _ => None,
                        };
                        match problem {
                            Some(p) => ui.colored_label(pal.warn, format!("{p} · {path}")),
                            None => ui.label(RichText::new(&path).small()),
                        }
                        .on_hover_text(path);
                    });
                    row.col(|ui| {
                        ui.horizontal(|ui| {
                            if ready {
                                let editing = open.as_ref() == Some(&e.file_uid);
                                let r = ui.add_enabled(!editing, egui::Button::new("Abrir para editar"));
                                mark(ui.ctx(), format!("bibliotecas.abrir.{n}"), r.rect);
                                let tip = "Se abre en lugar de la obra, con los mismos catálogos";
                                if r.on_hover_text(tip).on_disabled_hover_text("Es la que está abierta").clicked() {
                                    queue.push(Action::OpenPath(e.path.clone()));
                                }
                                let r = ui.button("Respaldar…").on_hover_text(BACKUP_TIP);
                                mark(ui.ctx(), format!("bibliotecas.respaldar.{n}"), r.rect);
                                if r.clicked() {
                                    queue.push(Action::BackupLibrary(e.file_uid.clone()));
                                }
                            } else {
                                let r = ui.button("Buscar archivo…");
                                mark(ui.ctx(), format!("bibliotecas.buscar.{n}"), r.rect);
                                if r.on_hover_text("Si la movió o le cambió el nombre").clicked() {
                                    queue.push(Action::LocateLibrary(e.file_uid.clone()));
                                }
                            }
                            let r = ui.button("Quitar de la lista").on_hover_text("El archivo no se borra");
                            mark(ui.ctx(), format!("bibliotecas.quitar.{n}"), r.rect);
                            if r.clicked() {
                                forget = Some(e.file_uid.clone());
                            }
                        });
                    });
                });
            }
        });
    if active != before {
        app.prefs.libraries.set_active(active.as_deref());
    }
    if active.is_some() && ui.button("No usar ninguna").clicked() {
        app.prefs.libraries.set_active(None);
    }
    if let Some(e) = forget.and_then(|uid| app.prefs.libraries.forget(&uid)) {
        app.log.info(format!("«{}» ya no está en la lista. Su archivo sigue en {}.", e.name, e.path.display()));
        app.views.reference.forget();
    }
}
