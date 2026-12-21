//! Prueba de uso (`neodapus --prueba-de-uso <carpeta>`).
//!
//! Hace con el programa lo que haría una persona y comprueba cada resultado:
//! crear una obra, capturar un concepto con el teclado (Insert, F2, Tab,
//! Enter, Ctrl+A), pegar desde el portapapeles del sistema un bloque copiado
//! de Excel, deshacer y rehacer con Ctrl+Z y Ctrl+Y, guardar con Ctrl+S,
//! cerrar, abrir y respaldar. Las teclas entran por la misma entrada de egui
//! que el teclado real (`raw_input_hook`), una por cuadro; el portapapeles es
//! el del sistema operativo (el que llena Excel). Los diálogos de archivo del
//! sistema no se pueden guiar, así que crear, abrir y respaldar usan la ruta
//! que el diálogo habría devuelto.
//!
//! En la CI corre con el ejecutable de Windows. Escribe `verificacion.txt` y
//! una captura por paso; termina con código 1 si algo falla.

use std::path::PathBuf;
use std::sync::Mutex;

use egui::{Event, Key, Modifiers};
use neodapus_app::{ProjectDocument, ProjectStore, ViewId};
use neodapus_domain::{ProjectInfo, RoundingPolicy};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use crate::actions::Action;
use crate::app::NeoApp;
use crate::screenshot::{Setup, Step, check};

type C = Vec<(String, bool)>;

/// Bloque como lo copia Excel: renglones con CRLF, un renglón final vacío y
/// una celda con salto de línea (Alt+Enter) entre comillas. Datos de ejemplo.
pub const EXCEL_BLOCK: &str = "CN-01\tSalida de contacto dúplex 120 V\tpza\t14\t469.05\r\n\
CN-02\t\"Salida de contacto dedicado 120 V\r\ncolor rojo\"\tpza\t5\t609.76\r\n\
C2-01\tSalida de contacto 220 V\tpza\t8\t691.06\r\n";

/// Costo directo esperado del bloque pegado: 6,566.70 + 3,048.80 + 5,528.48.
const PASTED_COST: Decimal = dec!(15143.98);

struct Paths {
    dir: PathBuf,
    project: PathBuf,
    backup: PathBuf,
}

/// Rutas y obra guardada, compartidas entre pasos.
static STATE: Mutex<Option<(Paths, Option<ProjectDocument>)>> = Mutex::new(None);

fn paths() -> (PathBuf, PathBuf, PathBuf) {
    let g = STATE.lock().expect("estado de la prueba");
    let (p, _) = g.as_ref().expect("rutas preparadas en el primer paso");
    (p.dir.clone(), p.project.clone(), p.backup.clone())
}

/// Pulsar y soltar una tecla, con las teclas modificadoras presionadas antes
/// y soltadas después, como en un teclado real.
fn key(key: Key, modifiers: Modifiers) -> [Option<Event>; 5] {
    let ev = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers };
    [
        Some(Event::ModifiersChanged(modifiers)),
        Some(ev(true)),
        Some(ev(false)),
        Some(Event::ModifiersChanged(Modifiers::NONE)),
        None,
    ]
}

fn ctrl() -> Modifiers {
    Modifiers { ctrl: true, command: true, ..Modifiers::NONE }
}

fn push(app: &mut NeoApp, events: impl IntoIterator<Item = Option<Event>>) {
    app.injected.extend(events);
}

fn idle(app: &mut NeoApp, frames: usize) {
    app.injected.extend(std::iter::repeat_n(None, frames));
}

/// Reemplaza el texto de la celda en edición: Ctrl+A y escribir.
fn type_cell(app: &mut NeoApp, text: &str) {
    idle(app, 3);
    push(app, key(Key::A, ctrl()));
    push(app, [Some(Event::Text(text.to_string())), None]);
}

fn concepts(app: &NeoApp) -> usize {
    app.session.as_ref().map(|s| s.doc().budget.concepts().len()).unwrap_or(0)
}

fn direct_cost(app: &NeoApp) -> Option<Decimal> {
    app.session.as_ref().map(|s| s.totals().direct_cost.0)
}

fn saved_doc() -> Option<ProjectDocument> {
    STATE.lock().ok()?.as_ref()?.1.clone()
}

pub fn steps() -> (Vec<Step>, Vec<Option<Setup>>) {
    let list: Vec<(&'static str, Setup, Setup)> = vec![
        ("u01_obra_nueva", create, create_check),
        ("u02_captura_con_teclado", type_concept, type_concept_check),
        ("u03_pegar_desde_excel", paste_excel, paste_excel_check),
        ("u04_deshacer_ctrl_z", undo, undo_check),
        ("u05_rehacer_ctrl_y", redo, redo_check),
        ("u06_guardar_ctrl_s", save, save_check),
        ("u07_cerrar", close, close_check),
        ("u08_abrir", open, open_check),
        ("u09_respaldar", backup, backup_check),
        ("u10_abrir_respaldo", open_backup, open_backup_check),
    ];
    let mut steps = Vec::new();
    let mut verifies = Vec::new();
    for (name, setup, verify) in list {
        steps.push(Step { name, size: Some([1440.0, 860.0]), setup });
        verifies.push(Some(verify));
    }
    (steps, verifies)
}

// ------------------------------------------------------------- 1. crear

fn create(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let dir = std::env::temp_dir().join("neodapus-prueba-de-uso");
    let _ = std::fs::remove_dir_all(&dir);
    let ok = std::fs::create_dir_all(&dir).is_ok();
    check(c, "Carpeta de trabajo de la prueba", ok);
    let project = dir.join(format!("Prueba de uso.{}", neodapus_app::PROJECT_FILE_EXTENSION));
    let backup = dir.join(format!("Prueba de uso respaldo.{}", neodapus_app::PROJECT_FILE_EXTENSION));
    *STATE.lock().expect("estado") = Some((Paths { dir, project: project.clone(), backup }, None));
    let info = ProjectInfo {
        name: "Prueba de uso".into(),
        rounding: RoundingPolicy { unit_price_decimals: 2, ..Default::default() },
        ..Default::default()
    };
    // Lo mismo que hace el botón «Crear» del diálogo «Crear obra».
    app.create_project(crate::dialogs::NewProjectRequest { info, path: project, show_params: false });
}

fn create_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (_, project, _) = paths();
    check(c, "Crear obra: la obra queda abierta y vacía", app.session.is_some() && concepts(app) == 0);
    check(c, "Crear obra: el archivo existe en disco y se puede abrir", app.store.load(&project).is_ok());
    check(
        c,
        "Crear obra: la hoja de presupuesto queda al frente",
        app.dock.as_ref().and_then(|d| d.find_tab(&ViewId::BudgetSheet)).is_some(),
    );
}

// ------------------------------------------------------ 2. teclado

fn type_concept(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 5);
    push(app, key(Key::Insert, Modifiers::NONE)); // agregar concepto
    idle(app, 5);
    push(app, key(Key::F2, Modifiers::NONE)); // editar descripción
    type_cell(app, "Salida para luminaria en plafón");
    push(app, key(Key::Tab, Modifiers::SHIFT)); // a la clave (columna anterior)
    type_cell(app, "IL-90");
    push(app, key(Key::Tab, Modifiers::NONE)); // regresa a la descripción
    idle(app, 3);
    push(app, key(Key::Tab, Modifiers::NONE)); // unidad
    type_cell(app, "sal");
    push(app, key(Key::Tab, Modifiers::NONE)); // cantidad
    type_cell(app, "12,5"); // mal escrito: debe rechazarse y seguir editando
    push(app, key(Key::Tab, Modifiers::NONE));
    type_cell(app, "12.5");
    push(app, key(Key::Tab, Modifiers::NONE)); // precio unitario
    type_cell(app, "$1,250.40");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn type_concept_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let n = app.session.as_ref().and_then(|s| s.doc().budget.concepts().first().map(|n| (*n).clone()));
    check(c, "Teclado: Insert agrega un concepto", concepts(app) == 1);
    let Some(n) = n else { return };
    check(c, "Teclado: F2 y escribir capturan la descripción", n.description == "Salida para luminaria en plafón");
    check(c, "Teclado: Mayús+Tab llega a la clave", n.code == "IL-90");
    check(c, "Teclado: Tab avanza a la unidad", n.unit == "sal");
    check(c, "Teclado: «12,5» se rechaza y «12.5» se acepta", n.quantity.0 == dec!(12.5));
    check(c, "Teclado: precio con $ y miles, Enter confirma", n.unit_price.0 == dec!(1250.40));
    check(c, "Teclado: importe 12.5 × $1,250.40 = $15,630.00", direct_cost(app) == Some(dec!(15630.00)));
    check(c, "Teclado: la edición terminó", app.views.budget.editing.is_none());
}

// ------------------------------------------------------ 3. pegar

fn paste_excel(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    // Lo que deja Excel en el portapapeles del sistema al copiar un rango.
    let copied = arboard::Clipboard::new().and_then(|mut cb| cb.set_text(EXCEL_BLOCK.to_string()));
    check(c, "Pegar: el portapapeles del sistema acepta el bloque de Excel", copied.is_ok());
    // El botón «Pegar» de la cinta lee el portapapeles del sistema.
    app.dispatch(ctx, Action::Paste);
}

fn paste_excel_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Pegar desde Excel: tres conceptos más", concepts(app) == 4);
    let desc = app
        .session
        .as_ref()
        .and_then(|s| s.doc().budget.concepts().iter().find(|n| n.code == "CN-02").map(|n| n.description.clone()));
    check(
        c,
        "Pegar desde Excel: la celda con salto de línea llega completa",
        desc.as_deref() == Some("Salida de contacto dedicado 120 V color rojo"),
    );
    check(c, "Pegar desde Excel: costo directo $30,773.98", direct_cost(app) == Some(dec!(15630.00) + PASTED_COST));
}

// ------------------------------------------------- 4 y 5. deshacer/rehacer

fn undo(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 3);
    push(app, key(Key::Z, ctrl()));
    idle(app, 3);
}

fn undo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Ctrl+Z deshace el pegado completo (un solo paso)", concepts(app) == 1);
    check(c, "Ctrl+Z: el costo directo regresa a $15,630.00", direct_cost(app) == Some(dec!(15630.00)));
}

fn redo(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 3);
    push(app, key(Key::Y, ctrl()));
    idle(app, 3);
}

fn redo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Ctrl+Y rehace el pegado", concepts(app) == 4);
    check(c, "Ctrl+Y: costo directo $30,773.98", direct_cost(app) == Some(dec!(15630.00) + PASTED_COST));
    check(c, "Hay cambios sin guardar (título con *)", app.is_dirty());
}

// ------------------------------------------------- 6 a 10. archivo

fn save(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 3);
    push(app, key(Key::S, ctrl()));
    idle(app, 3);
}

fn save_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (_, project, _) = paths();
    check(c, "Ctrl+S guarda: ya no hay cambios pendientes", !app.is_dirty());
    let on_disk = app.store.load(&project).ok();
    let same = match (&on_disk, &app.session) {
        (Some(d), Some(s)) => d == s.doc(),
        _ => false,
    };
    check(c, "Ctrl+S: lo guardado en disco es idéntico a lo que se ve", same);
    if let Ok(mut g) = STATE.lock()
        && let Some((_, doc)) = g.as_mut()
    {
        *doc = on_disk;
    }
}

fn close(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
}

fn close_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Cerrar: no queda obra abierta", app.session.is_none());
    check(
        c,
        "Cerrar: se muestra la pantalla de inicio",
        app.dock.as_ref().and_then(|d| d.find_tab(&ViewId::Start)).is_some(),
    );
}

fn open(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let (_, project, _) = paths();
    // Lo mismo que elegir la obra en «Abrir» o en las recientes.
    app.dispatch(ctx, Action::OpenPath(project));
}

fn open_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let saved = saved_doc();
    check(
        c,
        "Abrir: la obra vuelve idéntica a la guardada",
        saved.is_some() && app.session.as_ref().map(|s| s.doc()) == saved.as_ref(),
    );
    check(c, "Abrir: costo directo $30,773.98", direct_cost(app) == Some(dec!(15630.00) + PASTED_COST));
    check(c, "Abrir: sin cambios pendientes ni historial", !app.is_dirty());
}

fn backup(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (_, _, backup) = paths();
    // Lo que hace «Respaldar» después de elegir dónde guardar la copia.
    check(c, "Respaldar: se crea la copia", app.backup_to(&backup));
}

fn backup_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (_, _, backup) = paths();
    let saved = saved_doc();
    check(c, "Respaldar: la copia se abre igual a la obra", saved.is_some() && app.store.load(&backup).ok() == saved);
}

fn open_backup(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let (_, _, backup) = paths();
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(backup));
}

fn open_backup_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (dir, _, backup) = paths();
    check(
        c,
        "Abrir el respaldo: misma obra, mismo costo directo",
        app.session.as_ref().and_then(|s| s.path()) == Some(backup.as_path())
            && direct_cost(app) == Some(dec!(15630.00) + PASTED_COST),
    );
    check(c, "Archivos de la prueba en la carpeta temporal", dir.exists());
}
