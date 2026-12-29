//! Prueba de uso (`neodapus --prueba-de-uso <carpeta>`).
//!
//! Hace con el programa lo que haría una persona y comprueba cada resultado:
//! crear una obra, capturar un concepto con el teclado (Insert, F2, Tab,
//! Enter, Ctrl+A), pegar desde el portapapeles del sistema un bloque copiado
//! de Excel, deshacer y rehacer con Ctrl+Z y Ctrl+Y, guardar con Ctrl+S,
//! cerrar, abrir y respaldar; importar parámetros de otra obra, respaldar
//! en un .zip y restaurarlo, enviar una obra a la papelera, y cambiar el tipo
//! de cambio y una fórmula de costo de los recursos. Las teclas entran por la misma entrada de egui
//! que el teclado real (`raw_input_hook`), una por cuadro; el portapapeles es
//! el del sistema operativo (el que llena Excel). Los diálogos de archivo del
//! sistema no se pueden guiar, así que crear, abrir y respaldar usan la ruta
//! que el diálogo habría devuelto.
//!
//! En la CI corre con el ejecutable de Windows. Escribe `verificacion.txt` y
//! una captura por paso; termina con código 1 si algo falla.

/// Anota si se dibujó eso.
macro_rules! drawn_midway {
    ($app:expr, $($key:literal),+) => {
        $app.injected.push_back(Injected::Call(|_, ctx| {
            let all = [$($key),+].iter().all(|k| crate::script::was_drawn(ctx, k));
            MIDWAY.lock().expect("estado de la prueba").push(all);
        }))
    };
}

mod alerts;
mod carry;
mod closing;
mod compare;
mod documents;
mod fields;
mod guide;
mod library;
mod lists;
mod merges;
mod purchases;
mod purge;
mod search;
mod story;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Mutex;

use egui::{Event, Key, Modifiers};
use neodapus_app::{Command, ProjectDocument, ProjectStore, ViewId};
use neodapus_domain::{
    CostPart, Money, NodeField, NodeValue, ProjectInfo, Quantity, ResourceKind, ResourceStatus, RoundingPolicy,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use crate::actions::Action;
use crate::app::NeoApp;
use crate::drafts::DraftScope;
use crate::screenshot::{Setup, Step, check};
use crate::script::Injected;
use crate::state::{ContextTab, ListPlace};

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
    app.injected.extend(events.into_iter().map(|e| e.map_or(Injected::Frame, Injected::Event)));
}

fn idle(app: &mut NeoApp, frames: usize) {
    app.injected.extend(std::iter::repeat_n(Injected::Frame, frames));
}

/// Clic real (ratón) en el control marcado con `key`, esperando a que se dibuje.
fn click(app: &mut NeoApp, key: &str) {
    app.injected.push_back(Injected::Click {
        key: key.to_string(),
        tries: 120,
        seen: None,
        times: 1,
        modifiers: Modifiers::NONE,
    });
    idle(app, 3);
}

/// Doble clic real: los dos clics caen en el mismo punto, aunque la pantalla cambie.
///
/// Antes deja pasar un momento: para egui, dos clics rápidos en cualquier lugar ya son uno
/// doble, y el clic que cerró la ventana anterior se juntaba con el primero de estos.
fn double_click(app: &mut NeoApp, key: &str) {
    app.injected.push_back(Injected::Call(|_, _| std::thread::sleep(std::time::Duration::from_millis(650))));
    idle(app, 2);
    app.injected.push_back(Injected::Click {
        key: key.to_string(),
        tries: 120,
        seen: None,
        times: 2,
        modifiers: Modifiers::NONE,
    });
    idle(app, 5);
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
    let mut list: Vec<(&'static str, Setup, Setup)> = vec![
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
        ("u11_importar_parametros", import_params, import_params_check),
        ("u12_respaldo_zip", zip_backup, zip_backup_check),
        ("u13_restaurar_zip", zip_restore, zip_restore_check),
        ("u14_restaurar_zip_danado", zip_restore_bad, zip_restore_bad_check),
        ("u15_eliminar_pide_confirmacion", delete_ask, delete_ask_check),
        ("u16_eliminar_cancelar", delete_cancel, delete_cancel_check),
        ("u17_eliminar_confirmar", delete_confirm, delete_confirm_check),
        ("u18_eliminar_protecciones", delete_refused, delete_refused_check),
        ("u19_permitir_cantidad_en_agrupadores", group_option, group_option_check),
        ("u20_agrupador_cantidad_cero", group_zero, group_zero_check),
        ("u21_agrupador_sin_capturar", group_clear, group_clear_check),
        ("u22_agrupador_con_cantidad", group_quantity, group_quantity_check),
        ("u23_deshacer_cantidad", group_undo, group_undo_check),
        ("u24_rehacer_cantidad", group_redo, group_redo_check),
        ("u25_subagrupador", nested_group, nested_group_check),
        ("u26_subagrupador_en_cero", nested_zero, nested_zero_check),
        ("u27_apagar_la_opcion", option_off, option_off_check),
        ("u28_deshacer_apagar", option_undo, option_undo_check),
        ("u29_guardar_cerrar_abrir", persist, persist_check),
        ("u30_monedas_vista_previa", currency_type, currency_type_check),
        ("u31_monedas_aceptar", currency_accept, currency_accept_check),
        ("u32_tipo_de_cambio_cero", currency_zero, currency_zero_check),
        ("u33_formula_de_costo", formula_type, formula_type_check),
        ("u34_formula_guardada", formula_save, formula_save_check),
        ("u35_formula_invalida", formula_bad, formula_bad_check),
        ("u36_deshacer_monedas_y_formula", costs_undo, costs_undo_check),
        ("u37_rehacer_monedas_y_formula", costs_redo, costs_redo_check),
        ("u38_guardar_cerrar_abrir_costos", costs_persist, costs_persist_check),
        ("u39_moneda_sin_aceptar", code_type, code_type_check),
        ("u40_moneda_aceptada", code_accept, code_accept_check),
        ("u41_deshacer_moneda", code_undo, code_undo_check),
        ("u42_obra_sin_moneda", unstated_open, unstated_open_check),
        ("u43_moneda_cancelar", unstated_cancel, unstated_cancel_check),
        ("u44_moneda_elegir_usd", unstated_usd, unstated_usd_check),
        ("u45_moneda_cerrar_sin_guardar", unstated_discard, unstated_discard_check),
        ("u46_moneda_otra_y_guardar", unstated_other, unstated_other_check),
        ("u47_moneda_no_se_pregunta_otra_vez", unstated_reopen, unstated_reopen_check),
        ("u48_ficha_pide_lo_que_falta", form_empty, form_empty_check),
        ("u49_ficha_alta", form_new, form_new_check),
        ("u50_ficha_clave_repetida", form_repeated, form_repeated_check),
        ("u51_todos_otra_naturaleza", form_other_kind, form_other_kind_check),
        ("u52_ficha_modificar", form_edit, form_edit_check),
        ("u53_ficha_descartar", form_discard, form_discard_check),
        ("u54_celdas", cells, cells_check),
        ("u55_celda_clave_repetida", cell_repeated, cell_repeated_check),
        ("u56_deshacer_y_rehacer_recursos", resources_undo, resources_undo_check),
        ("u57_guardar_cerrar_abrir_recursos", resources_persist, resources_persist_check),
        ("u58_eliminar_o_desactivar", removal, removal_check),
        ("u59_recurso_en_uso", removal_used, removal_used_check),
        ("u60_buscar_inactivos", search_inactive, search_inactive_check),
        ("u61_convertir", convert, convert_check),
        ("u62_repetido_heredado", inherited, inherited_check),
        ("u63_deshacer_con_otra_clave", inherited_undo, inherited_undo_check),
        ("u64_deshacer_con_otra_clave_listo", inherited_code, inherited_code_check),
        ("u65_costo_horario_sin_costo", hourly, hourly_check),
        ("u66_fecha_de_un_precio_que_no_hay", lone_date, lone_date_check),
        ("u67_quitar_un_precio", price_removal, price_removal_check),
        ("u68_eliminar_despues_de_quitar_el_precio", unpriced_removal, unpriced_removal_check),
        ("u69_deshacer_esa_eliminacion_guardada", unpriced_back, unpriced_back_check),
        ("u70_herramienta_por_pieza", priced_tool, priced_tool_check),
        ("u71_consultar_un_inactivo", inactive_form, inactive_form_check),
        ("u72_reactivar", reactivate, reactivate_check),
        ("u73_eliminar_un_inactivo", inactive_removal, inactive_removal_check),
        ("u74_inactivo_eliminado", inactive_removed, inactive_removed_check),
        ("u75_costo_cero_y_sin_costo", zero_cost, zero_cost_check),
        ("u76_unidad_porcentual_mal_escrita", wrong_percent, wrong_percent_check),
        ("u77_unidad_porcentual_corregida", right_percent, right_percent_check),
        ("u78_mismo_importe_con_otra_fecha", dated_prices, dated_prices_check),
        ("u79_otra_fecha_desactiva", dated_removal, dated_removal_check),
        ("u80_deshacer_en_la_celda", undo_in_cell, undo_in_cell_check),
        ("u81_deshacer_en_la_ficha", undo_in_form, undo_in_form_check),
        ("u82_deshacer_en_la_hoja", undo_in_sheet, undo_in_sheet_check),
        ("u83_guardar_con_celda_abierta", save_open_cell, save_open_cell_check),
        ("u84_guardar_con_celda_invalida", save_wrong_cell, save_wrong_cell_check),
        ("u85_cerrar_con_celda_abierta", close_with_cell, close_with_cell_check),
        ("u86_cerrar_con_ficha_a_medias", close_with_form, close_with_form_check),
        ("u87_seleccion_oculta", hidden_by_filter, hidden_by_filter_check),
        ("u88_alta_oculta_por_el_filtro", hidden_in_groups, hidden_in_groups_check),
        ("u89_atajos", shortcuts_open, shortcuts_open_check),
        ("u90_atajos_cerrados", shortcuts_escape, shortcuts_escape_check),
        ("u91_doble_clic_en_el_explorador_1", catalog_twice::<0>, catalog_twice_check::<0>),
        ("u92_doble_clic_en_el_explorador_2", catalog_twice::<1>, catalog_twice_check::<1>),
        ("u93_doble_clic_en_el_explorador_3", catalog_twice::<2>, catalog_twice_check::<2>),
        ("u94_doble_clic_en_el_explorador_4", catalog_twice::<3>, catalog_twice_check::<3>),
        ("u95_doble_clic_en_el_explorador_5", catalog_twice::<4>, catalog_twice_check::<4>),
        ("u96_doble_clic_en_el_explorador_6", catalog_twice::<5>, catalog_twice_check::<5>),
        ("u97_doble_clic_en_el_explorador_7", catalog_twice::<6>, catalog_twice_check::<6>),
        ("u98_doble_clic_en_el_explorador_8", catalog_twice::<7>, catalog_twice_check::<7>),
        ("u99_doble_clic_de_regreso", sheet_twice, sheet_twice_check),
        ("u100_columnas_en_un_catalogo", catalog_columns, catalog_columns_check),
        ("u101_columnas_en_la_hoja", |_, _, _| {}, sheet_columns_check),
        ("u102_deshacer_en_las_notas", undo_in_notes, undo_in_notes_check),
        ("u103_deshacer_en_las_formulas", undo_in_formulas, undo_in_formulas_check),
        ("u104_panel_a_1366x768", panel_small, panel_small_check),
        ("u105_panel_nota_con_el_raton", panel_note, panel_note_check),
        ("u106_panel_al_minimo", panel_lowest, panel_lowest_check),
        ("u107_borrador_ninguno", no_drafts, no_drafts_check),
        ("u108_borrador_nota_pregunta", draft_asks::<0>, draft_asks_check::<0>),
        ("u109_borrador_nota_cancelar_y_aplicar", draft_applies::<0>, draft_applies_check::<0>),
        ("u110_borrador_nota_descartar", draft_discards::<0>, draft_discards_check::<0>),
        ("u111_borrador_formula_pregunta", draft_asks::<1>, draft_asks_check::<1>),
        ("u112_borrador_formula_cancelar_y_aplicar", draft_applies::<1>, draft_applies_check::<1>),
        ("u113_borrador_formula_descartar", draft_discards::<1>, draft_discards_check::<1>),
        ("u114_borrador_parametros_pregunta", draft_asks::<2>, draft_asks_check::<2>),
        ("u115_borrador_parametros_cancelar_y_aplicar", draft_applies::<2>, draft_applies_check::<2>),
        ("u116_borrador_parametros_descartar", draft_discards::<2>, draft_discards_check::<2>),
        ("u117_borradores_guardar", drafts_save, drafts_save_check),
        ("u118_borradores_dato_invalido", drafts_invalid, drafts_invalid_check),
        ("u119_borradores_formula_invalida", drafts_bad_formula, drafts_bad_formula_check),
        ("u120_borradores_aplicar_todos", drafts_apply_all, drafts_apply_all_check),
        ("u121_borradores_descartar_y_arrepentirse", drafts_second_thoughts, drafts_second_thoughts_check),
        ("u122_doble_clic_en_descartar", twice::<0>, twice_check::<0>),
        ("u123_doble_clic_en_aplicar", twice::<1>, twice_check::<1>),
        ("u124_panel_sin_observaciones", panel_empty, panel_empty_check),
        ("u125_nota_al_pasar_a_otro_renglon", note_left, note_left_check),
        ("u126_nota_seguir_y_aplicar", note_kept_applied, note_kept_applied_check),
        ("u127_nota_con_el_teclado_y_descartar", note_dropped, note_dropped_check),
        ("u128_nota_sin_cambios", note_untouched, note_untouched_check),
        ("u129_formula_al_abrir_otra", formula_left, formula_left_check),
        ("u130_formula_invalida_al_abrir_otra", formula_wrong, formula_wrong_check),
        ("u131_formula_cerrar", formula_closed, formula_closed_check),
        ("u132_aviso_largo_en_mensajes", long_message, long_message_check),
    ];
    list.extend(lists::STEPS);
    list.extend(purchases::STEPS);
    list.extend(library::STEPS);
    list.extend(search::STEPS);
    list.extend(compare::STEPS);
    list.extend(merges::STEPS);
    list.extend(purge::STEPS);
    list.extend(alerts::STEPS);
    list.extend(documents::STEPS);
    list.extend(fields::STEPS);
    list.extend(carry::STEPS);
    list.extend(closing::STEPS);
    list.extend(story::STEPS);
    list.extend(guide::STEPS);
    // Para trabajar en un paso sin esperar los demás: el primero prepara las rutas. La CI no lo usa.
    if let Ok(from) = std::env::var("NEODAPUS_PASOS_DESDE") {
        let from = list.iter().position(|(n, ..)| n.starts_with(&from)).expect("paso de la prueba");
        list.drain(1..from.max(1));
    }
    let mut steps = Vec::new();
    let mut verifies = Vec::new();
    for (name, setup, verify) in list {
        // La historia completa va en la pantalla más común de una portátil.
        let size =
            if name.contains("_historia_") || name.contains("_guia_") { [1366.0, 768.0] } else { [1440.0, 860.0] };
        steps.push(Step { name, size: Some(size), setup });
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

// ------------------------------------------------- 11. importar parámetros

fn ext(name: &str) -> String {
    format!("{name}.{}", neodapus_app::PROJECT_FILE_EXTENSION)
}

/// Abre «Proyecto › Parámetros del proyecto» con el ratón.
fn open_params(app: &mut NeoApp) {
    click(app, "proyecto");
    click(app, "menu.Parámetros del proyecto");
}

// ------------------------------------------------ 11. importar parámetros

fn import_params(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (dir, _, _) = paths();
    // Otra obra con su propia configuración y un campo personalizado.
    let mut source = neodapus_app::demo::demo_document();
    source.info.name = "Obra fuente".into();
    source.info.financial.tax_rate = neodapus_domain::Percent(dec!(8));
    source.info.contractor.name = "Concursante de la obra fuente".into();
    let fid = source.sheet.allocate_field_id().expect("id de campo");
    source.sheet.fields.push(neodapus_domain::CustomField {
        id: fid,
        name: "Peso kg".into(),
        kind: neodapus_domain::CustomFieldKind::Number { decimals: 2 },
    });
    source.sheet.columns.push(neodapus_domain::ColumnSpec {
        key: neodapus_domain::ColumnKey::Custom(fid),
        visible: true,
        width: None,
    });
    let path = dir.join(ext("Obra fuente"));
    check(c, "Importar parámetros: obra fuente guardada", app.store.save(&path, &source).is_ok());
    // Proyecto › Parámetros del proyecto › «Importar parámetros…» (el archivo
    // que se elegiría en el selector) › «Aceptar», con clics del ratón.
    crate::script::prepare_pick(path);
    open_params(app);
    click(app, "datos.importar");
    click(app, "datos.aceptar");
}

fn import_params_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let state = |app: &NeoApp| {
        app.session.as_ref().map(|s| {
            let d = s.doc();
            (d.info.financial.tax_rate.0, d.sheet.field_by_name("Peso kg").is_some(), d.info.name.clone())
        })
    };
    check(c, "Importar parámetros: el diálogo se cerró con «Aceptar»", app.dialogs.project.is_none());
    check(
        c,
        "Importar parámetros: impuesto y campo personalizado llegan; el nombre de la obra no cambia",
        state(app) == Some((dec!(8), true, "Prueba de uso".to_string())),
    );
    check(c, "Importar parámetros: el costo directo no cambia", direct_cost(app) == Some(BASE_COST));
    app.dispatch(ctx, Action::Undo);
    let undone = state(app);
    app.dispatch(ctx, Action::Redo);
    check(
        c,
        "Importar parámetros: un solo Ctrl+Z deshace datos y campos",
        undone.is_some_and(|(tax, field, _)| tax != dec!(8) && !field),
    );
    check(
        c,
        "Importar parámetros: Ctrl+Y los regresa",
        state(app).is_some_and(|(tax, field, _)| tax == dec!(8) && field),
    );
}

// ------------------------------------------------- 12 a 14. respaldo .zip

fn zip_dirs() -> (PathBuf, PathBuf) {
    let (dir, _, _) = paths();
    (dir.join("respaldos zip"), dir.join("restauradas"))
}

fn zip_backup(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let (dir, _, _) = paths();
    let (dest, back) = zip_dirs();
    check(c, "Respaldo .zip: carpetas de la prueba", std::fs::create_dir_all(&dest).is_ok());
    let _ = std::fs::create_dir_all(&back);
    app.dispatch(ctx, Action::OpenView(ViewId::ProjectLibrary));
    let st = &mut app.views.library;
    st.folder = dir.display().to_string(); // lo que se escribe en «Carpeta»
    st.recursive = false;
    st.dest = dest.display().to_string(); // lo que se escribe en «Respaldar en»
    st.zip = false;
    st.selected.clear();
    // Buscar, marcar las dos obras, «En un solo .zip» y «Respaldar», con el ratón.
    click(app, "obras.buscar");
    click(app, &format!("obras.sel.{}", ext("Prueba de uso")));
    click(app, &format!("obras.sel.{}", ext("Prueba de uso respaldo")));
    click(app, "obras.zip");
    click(app, "obras.respaldar");
}

fn zip_backup_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let zip = app.views.library.last_zip.clone();
    check(c, "Respaldo .zip: se marcaron las dos obras y «En un solo .zip»", app.views.library.selected.len() == 2);
    check(
        c,
        "Respaldo .zip: dos obras en un archivo comprimido, comprobadas",
        zip.as_ref().is_some_and(|z| z.exists())
            && app.views.library.last_backup.len() == 2
            && app.views.library.last_backup.iter().all(|o| o.result.is_ok()),
    );
    let (dest, _) = zip_dirs();
    let only_zip = std::fs::read_dir(&dest).map(|it| it.count()).unwrap_or(0) == 1;
    check(c, "Respaldo .zip: en la carpeta solo queda el .zip", only_zip);
}

fn zip_restore(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (_, back) = zip_dirs();
    let Some(zip) = app.views.library.last_zip.clone() else { return check(c, "Restaurar .zip: hay .zip", false) };
    // «Restaurar un respaldo .zip…»: el .zip y la carpeta que se elegirían.
    crate::script::prepare_pick(zip);
    crate::script::prepare_pick(back);
    click(app, "obras.restaurar_zip");
}

fn zip_restore_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (_, back) = zip_dirs();
    let saved = saved_doc();
    let files: Vec<PathBuf> =
        std::fs::read_dir(&back).map(|it| it.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    check(c, "Restaurar el .zip: llegan las dos obras", files.len() == 2);
    check(
        c,
        "Restaurar el .zip: las dos obras abren iguales a la guardada",
        !files.is_empty() && files.iter().all(|p| app.store.load(p).ok() == saved),
    );
}

fn zip_restore_bad(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    use std::io::Write;
    let (dir, _, project) = paths();
    let (_, back) = zip_dirs();
    // Un .zip con una obra buena y una entrada que intenta salir de la carpeta.
    let bad = dir.join("manipulado.zip");
    let bytes = std::fs::read(&project).unwrap_or_default();
    let made = std::fs::File::create(&bad).ok().and_then(|f| {
        let mut z = zip::ZipWriter::new(f);
        let o = zip::write::SimpleFileOptions::default();
        z.start_file(ext("buena"), o).ok()?;
        z.write_all(&bytes).ok()?;
        z.start_file(format!("../{}", ext("fuera")), o).ok()?;
        z.write_all(&bytes).ok()?;
        z.finish().ok()
    });
    check(c, "Restaurar .zip manipulado: archivo de prueba", made.is_some());
    crate::script::prepare_pick(bad);
    crate::script::prepare_pick(back);
    click(app, "obras.restaurar_zip");
}

fn zip_restore_bad_check(_app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (dir, _, _) = paths();
    let (_, back) = zip_dirs();
    let count = std::fs::read_dir(&back).map(|it| it.count()).unwrap_or(0);
    check(c, "Restaurar .zip manipulado: se rechaza sin dejar archivos a medias", count == 2);
    check(c, "Restaurar .zip manipulado: nada se escribe fuera de la carpeta", !dir.join(ext("fuera")).exists());
}

// ------------------------------------------------- 15 a 18. eliminar

fn to_delete() -> PathBuf {
    paths().0.join(ext("Para eliminar"))
}

/// Proyecto › Eliminar con el ratón; el selector entrega `path`.
fn ask_delete(app: &mut NeoApp, path: PathBuf) {
    crate::script::prepare_pick(path);
    click(app, "proyecto");
    click(app, "menu.Eliminar");
}

fn delete_ask(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let (_, project, _) = paths();
    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    let copy = to_delete();
    check(c, "Eliminar: copia de prueba", std::fs::copy(&project, &copy).is_ok());
    // Como si se hubiera abierto antes: está en las obras recientes.
    app.prefs.recent.insert(0, copy.clone());
    ask_delete(app, copy);
}

fn delete_ask_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Eliminar: aparece la confirmación con el archivo elegido",
        app.dialogs.delete_project.as_deref() == Some(to_delete().as_path()),
    );
}

fn delete_cancel(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "eliminar.cancelar");
}

fn delete_cancel_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (_, project, _) = paths();
    check(c, "Eliminar › Cancelar: se cierra la confirmación", app.dialogs.delete_project.is_none());
    let same = std::fs::read(to_delete()).ok() == std::fs::read(&project).ok();
    check(c, "Eliminar › Cancelar: la obra sigue intacta", to_delete().exists() && same);
    check(c, "Eliminar › Cancelar: sigue en las recientes", app.prefs.recent.contains(&to_delete()));
}

fn delete_confirm(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    ask_delete(app, to_delete());
    click(app, "eliminar.confirmar");
}

fn delete_confirm_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Eliminar › Enviar a la papelera: se cierra la confirmación", app.dialogs.delete_project.is_none());
    check(c, "Eliminar › Enviar a la papelera: el archivo ya no está en la carpeta", !to_delete().exists());
    check(c, "Eliminar: se quita de las obras recientes", !app.prefs.recent.contains(&to_delete()));
}

fn delete_refused(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (dir, _, backup) = paths();
    let txt = dir.join("no es obra.txt");
    let fake = dir.join(ext("no abre"));
    check(
        c,
        "Eliminar: archivos de prueba",
        std::fs::write(&txt, "texto").is_ok() && std::fs::write(&fake, "x").is_ok(),
    );
    // La obra abierta, un archivo que no es obra y uno .neodapus que no abre.
    for p in [backup, txt, fake] {
        ask_delete(app, p);
    }
}

fn delete_refused_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (dir, _, backup) = paths();
    check(c, "Eliminar: ninguna de las tres pide confirmación", app.dialogs.delete_project.is_none());
    check(c, "Eliminar: la obra abierta no se elimina", backup.exists());
    check(c, "Eliminar: un archivo que no es obra no se toca", dir.join("no es obra.txt").exists());
    check(c, "Eliminar: un .neodapus que no abre no se toca", dir.join(ext("no abre")).exists());
}

// --------------------------------------- 19 a 28. agrupadores con cantidad

const BASE_COST: Decimal = dec!(30773.98);
/// Costo directo sin «Salida de contacto 220 V» (8 × $691.06 = $5,528.48).
const WITHOUT_C2: Decimal = dec!(25245.50);

fn group_id(app: &NeoApp) -> Option<neodapus_domain::NodeId> {
    let s = app.session.as_ref()?;
    s.doc().budget.concepts().first().and_then(|n| n.parent)
}

fn sub_id(app: &NeoApp) -> Option<neodapus_domain::NodeId> {
    let s = app.session.as_ref()?;
    s.doc().budget.concepts().iter().find(|n| n.code == "C2-01").and_then(|n| n.parent)
}

fn node(app: &NeoApp, id: Option<neodapus_domain::NodeId>) -> Option<neodapus_domain::BudgetNode> {
    app.session.as_ref().and_then(|s| s.doc().budget.get(id?).cloned())
}

fn group_qty(app: &NeoApp, id: Option<neodapus_domain::NodeId>) -> Option<Option<Decimal>> {
    node(app, id).map(|n| n.group_quantity.map(|q| q.0))
}

/// Cantidad de los conceptos: no cambia nunca en estos pasos.
fn concept_quantities_intact(app: &NeoApp) -> bool {
    app.session.as_ref().is_some_and(|s| {
        s.doc().budget.concepts().iter().map(|n| n.quantity.0).sum::<Decimal>() == dec!(12.5) + dec!(27)
    })
}

/// Agrupa la selección con la cinta y el diálogo «Agrupar selección».
fn group_selection(app: &mut NeoApp, ctx: &egui::Context, ids: Vec<neodapus_domain::NodeId>, name: &str) {
    app.views.budget.selection = ids.into_iter().collect();
    app.dispatch(ctx, Action::GroupSelection);
    idle(app, 3);
    push(app, [Some(Event::Text(name.to_string())), None]);
    click(app, "agrupar.aceptar");
}

/// Captura `text` en la cantidad del agrupador con el teclado (F2, Ctrl+A,
/// escribir o borrar, Enter).
fn type_group_quantity(app: &mut NeoApp, id: Option<neodapus_domain::NodeId>, text: &str) {
    let Some(id) = id else { return };
    app.views.budget.select_only(id);
    crate::views::budget::start_edit(app, id, crate::state::BudgetColumn::Quantity);
    idle(app, 3);
    push(app, key(Key::A, ctrl()));
    if text.is_empty() {
        push(app, key(Key::Delete, Modifiers::NONE));
    } else {
        push(app, [Some(Event::Text(text.to_string())), None]);
    }
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 3);
}

/// Datos de la obra › Cálculos › casilla de cantidad en agrupadores › Aceptar.
fn toggle_option(app: &mut NeoApp) {
    open_params(app);
    click(app, "datos.Cálculos");
    click(app, "datos.cantidad_en_agrupadores");
    click(app, "datos.aceptar");
}

fn group_option(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    let all: Vec<_> =
        app.session.as_ref().map(|s| s.doc().budget.concepts().iter().map(|n| n.id).collect()).unwrap_or_default();
    check(c, "Agrupador: hay cuatro conceptos para agrupar", all.len() == 4);
    group_selection(app, ctx, all, "Instalación eléctrica");
    toggle_option(app);
}

fn group_option_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let g = group_id(app);
    check(
        c,
        "Agrupador: «Agrupar selección» mete los cuatro conceptos",
        g.is_some() && app.session.as_ref().is_some_and(|s| s.doc().budget.children_of(g).len() == 4),
    );
    let on = app.session.as_ref().is_some_and(|s| s.doc().info.rounding.group_quantities);
    check(c, "Agrupador: la casilla de Datos de la obra › Cálculos activa la opción", on);
    check(c, "Agrupador: un agrupador nuevo queda sin cantidad capturada", group_qty(app, g) == Some(None));
    check(c, "Agrupador: sin capturar cuenta como 1; el costo directo no cambia", direct_cost(app) == Some(BASE_COST));
    let editable =
        g.is_some_and(|g| crate::views::budget::is_editable(app, g, crate::state::BudgetColumn::Quantity.into()));
    check(c, "Agrupador: con la opción, su cantidad se puede capturar", editable);
    let pu = g.map(|g| crate::views::budget::cell_text(app, g, crate::state::BudgetColumn::UnitPrice.into()));
    check(c, "Agrupador: su PU es la suma de sus conceptos", pu.as_deref() == Some("$30,773.98"));
}

fn group_zero(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    type_group_quantity(app, group_id(app), "0");
}

fn group_zero_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let g = group_id(app);
    check(c, "Cantidad 0 capturada: queda como cero explícito", group_qty(app, g) == Some(Some(dec!(0))));
    check(
        c,
        "Cantidad 0 capturada: el importe del agrupador y el costo directo son cero",
        direct_cost(app) == Some(dec!(0)),
    );
    let pu = g.map(|g| crate::views::budget::cell_text(app, g, crate::state::BudgetColumn::UnitPrice.into()));
    check(c, "Cantidad 0 capturada: el PU sigue siendo la suma", pu.as_deref() == Some("$30,773.98"));
    let qty = g.map(|g| crate::views::budget::cell_text(app, g, crate::state::BudgetColumn::Quantity.into()));
    check(c, "Cantidad 0 capturada: la celda muestra 0.000", qty.as_deref() == Some("0.000"));
    check(c, "Cantidad 0 capturada: los conceptos conservan sus cantidades", concept_quantities_intact(app));
}

fn group_clear(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    type_group_quantity(app, group_id(app), "");
}

fn group_clear_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let g = group_id(app);
    check(c, "Borrar la cantidad: vuelve a «sin capturar»", group_qty(app, g) == Some(None));
    check(c, "Borrar la cantidad: cuenta como 1, costo directo $30,773.98", direct_cost(app) == Some(BASE_COST));
    let qty = g.map(|g| crate::views::budget::cell_text(app, g, crate::state::BudgetColumn::Quantity.into()));
    check(c, "Borrar la cantidad: la celda queda vacía", qty.as_deref() == Some(""));
}

fn group_quantity(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    let Some(g) = group_id(app) else { return };
    app.views.budget.select_only(g);
    crate::views::budget::start_edit(app, g, crate::state::BudgetColumn::Unit);
    type_cell(app, "lote");
    push(app, key(Key::Tab, Modifiers::NONE)); // cantidad
    type_cell(app, "2");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn group_quantity_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let g = group_id(app);
    check(
        c,
        "Agrupador: unidad «lote» y cantidad 2 capturadas con el teclado",
        node(app, g).is_some_and(|n| n.unit == "lote" && n.group_quantity.map(|q| q.0) == Some(dec!(2))),
    );
    check(c, "Agrupador: importe = 2 × $30,773.98 = $61,547.96", direct_cost(app) == Some(dec!(2) * BASE_COST));
    check(c, "Agrupador: las cantidades de los conceptos no cambian", concept_quantities_intact(app));
    let shares: Option<Decimal> = app
        .session
        .as_ref()
        .and_then(|s| s.doc().budget.concepts().iter().map(|n| s.totals().share_percent(n.id)).sum());
    check(c, "Agrupador: el % de los conceptos suma 100 % con la cantidad del agrupador", shares == Some(dec!(100)));
}

fn group_undo(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 3);
    push(app, key(Key::Z, ctrl()));
    idle(app, 3);
}

fn group_undo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Ctrl+Z: regresa a «sin capturar» (no a cero)", group_qty(app, group_id(app)) == Some(None));
    check(c, "Ctrl+Z: costo directo $30,773.98", direct_cost(app) == Some(BASE_COST));
}

fn group_redo(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 3);
    push(app, key(Key::Y, ctrl()));
    idle(app, 3);
}

fn group_redo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Ctrl+Y: regresa la cantidad 2", group_qty(app, group_id(app)) == Some(Some(dec!(2))));
    check(c, "Ctrl+Y: costo directo $61,547.96", direct_cost(app) == Some(dec!(2) * BASE_COST));
}

fn nested_group(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let c2: Vec<_> = app
        .session
        .as_ref()
        .map(|s| s.doc().budget.concepts().iter().filter(|n| n.code == "C2-01").map(|n| n.id).collect())
        .unwrap_or_default();
    group_selection(app, ctx, c2, "Contactos 220 V");
}

fn nested_group_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let sub = sub_id(app);
    let parent = node(app, sub).and_then(|n| n.parent);
    check(c, "Subagrupador: «Contactos 220 V» queda dentro del agrupador", sub.is_some() && parent == group_id(app));
    check(c, "Subagrupador: sin capturar no cambia el costo directo", direct_cost(app) == Some(dec!(2) * BASE_COST));
}

fn nested_zero(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    type_group_quantity(app, sub_id(app), "0");
}

fn nested_zero_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Subagrupador en 0: cero explícito", group_qty(app, sub_id(app)) == Some(Some(dec!(0))));
    check(
        c,
        "Subagrupador en 0: 2 × ($30,773.98 − $5,528.48) = $50,491.00",
        direct_cost(app) == Some(dec!(2) * WITHOUT_C2),
    );
    let c2_amount = app
        .session
        .as_ref()
        .and_then(|s| s.doc().budget.concepts().iter().find(|n| n.code == "C2-01").map(|n| s.totals().amount(n.id).0));
    check(c, "Subagrupador en 0: el concepto conserva su importe ($5,528.48)", c2_amount == Some(dec!(5528.48)));
}

fn option_off(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    toggle_option(app);
}

fn option_off_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let off = app.session.as_ref().is_some_and(|s| !s.doc().info.rounding.group_quantities);
    check(c, "Apagar la opción: la casilla la desactiva", off);
    check(c, "Apagar la opción: ninguna cantidad de agrupador se usa; $30,773.98", direct_cost(app) == Some(BASE_COST));
    check(
        c,
        "Apagar la opción: las cantidades capturadas se conservan (2 y 0)",
        group_qty(app, group_id(app)) == Some(Some(dec!(2))) && group_qty(app, sub_id(app)) == Some(Some(dec!(0))),
    );
    let editable = group_id(app)
        .is_some_and(|g| crate::views::budget::is_editable(app, g, crate::state::BudgetColumn::Quantity.into()));
    check(c, "Apagar la opción: la cantidad del agrupador ya no se captura", !editable);
}

fn option_undo(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 3);
    push(app, key(Key::Z, ctrl()));
    idle(app, 3);
}

fn option_undo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let on = app.session.as_ref().is_some_and(|s| s.doc().info.rounding.group_quantities);
    check(c, "Ctrl+Z: la opción vuelve a estar activa", on);
    check(
        c,
        "Ctrl+Z: 2 × ($30,773.98 − $5,528.48 en cero) = $50,491.00",
        direct_cost(app) == Some(dec!(2) * WITHOUT_C2),
    );
}

fn persist(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 3);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn persist_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let (_, _, backup) = paths();
    check(c, "Ctrl+S: sin cambios pendientes", !app.is_dirty());
    let before = app.session.as_ref().map(|s| s.doc().clone());
    app.dispatch(ctx, Action::CloseProject);
    check(c, "Cerrar: no queda obra abierta", app.session.is_none());
    app.dispatch(ctx, Action::OpenPath(backup));
    let after = app.session.as_ref().map(|s| s.doc().clone());
    check(c, "Abrir otra vez: la obra vuelve idéntica", before.is_some() && after == before);
    check(
        c,
        "Abrir otra vez: agrupador con 2 y subagrupador con 0 explícito",
        group_qty(app, group_id(app)) == Some(Some(dec!(2))) && group_qty(app, sub_id(app)) == Some(Some(dec!(0))),
    );
    check(c, "Abrir otra vez: costo directo $50,491.00", direct_cost(app) == Some(dec!(2) * WITHOUT_C2));
}

// ------------------------- 30 a 38. monedas y fórmulas de costo (M1.2.2)

/// MAT-009 de la obra fuente: $35.00 + US$42.00.
const LAMP: &str = "MAT-009";

fn lamp(app: &NeoApp) -> Option<neodapus_domain::Resource> {
    let c = &app.session.as_ref()?.doc().catalog;
    c.resources.get(c.resources.find_code(ResourceKind::Material, LAMP)?).cloned()
}

/// Costo final de MAT-009, como lo muestra el catálogo.
fn lamp_cost(app: &NeoApp) -> Option<Decimal> {
    let costs = app.session.as_ref()?.costs();
    costs.get(lamp(app)?.id)?.final_cost.clone().ok().map(|m| m.0)
}

fn usd_factor(app: &NeoApp) -> Option<Decimal> {
    app.session.as_ref()?.doc().catalog.currencies.foreign.as_ref().map(|f| f.factor)
}

fn material_formula(app: &NeoApp) -> Option<String> {
    let f = &app.session.as_ref()?.doc().catalog.formulas;
    f.get(ResourceKind::Material, CostPart::National).map(str::to_string)
}

/// Precios capturados e historial, para comprobar que no cambian nunca.
fn captured(app: &NeoApp) -> Option<(Vec<Option<neodapus_domain::CapturedPrice>>, neodapus_domain::PriceBook)> {
    let c = &app.session.as_ref()?.doc().catalog;
    Some((c.resources.all().iter().map(|r| r.price).collect(), c.prices.clone()))
}

fn captured_is_intact(app: &NeoApp) -> bool {
    let source = app.store.load(&paths().0.join(ext("Obra fuente"))).ok();
    let original = source.map(|d| (d.catalog.resources.all().iter().map(|r| r.price).collect(), d.catalog.prices));
    original.is_some() && captured(app) == original
}

/// Hace clic en un campo y reemplaza su texto.
fn type_field(app: &mut NeoApp, key: &str, text: &str) {
    click(app, key);
    type_cell(app, text);
    idle(app, 3);
}

fn currency_type(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let (dir, _, _) = paths();
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(dir.join(ext("Obra fuente"))));
    open_params(app);
    click(app, "datos.Monedas");
    type_field(app, "datos.factor.extranjera", "0.0625");
}

fn currency_type_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Monedas: con 1 USD = 20 MXN, $35.00 + US$42.00 = $875.00", lamp_cost(app) == Some(dec!(875)));
    let seen = app.dialogs.project.as_ref().and_then(|d| d.preview()).cloned();
    let lamp_row = seen.as_ref().and_then(|p| p.samples.iter().find(|r| r.label.starts_with(LAMP)));
    check(
        c,
        "Monedas: la vista previa enseña $875.00 → $707.00 antes de aceptar",
        lamp_row.is_some_and(|r| {
            r.before == Ok(neodapus_domain::Money(dec!(875))) && r.after == Ok(neodapus_domain::Money(dec!(707)))
        }),
    );
    check(c, "Monedas: solo cambia el recurso con costo en USD", seen.is_some_and(|p| p.changed == 1));
    check(c, "Monedas: la obra no cambia mientras no se acepta", usd_factor(app) == Some(dec!(0.05)));
}

fn currency_accept(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "datos.aceptar");
    idle(app, 5);
}

fn currency_accept_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Monedas › Aceptar: factor 0.0625 (1 USD = 16 MXN)", usd_factor(app) == Some(dec!(0.0625)));
    check(c, "Monedas › Aceptar: 35 + 42 ÷ 0.0625 = $707.00", lamp_cost(app) == Some(dec!(707)));
    check(c, "Monedas › Aceptar: precios capturados e historial intactos", captured_is_intact(app));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
}

fn currency_zero(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    open_params(app);
    click(app, "datos.Monedas");
    type_field(app, "datos.factor.extranjera", "0");
    click(app, "datos.aceptar");
}

fn currency_zero_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Tipo de cambio 0: se rechaza y el diálogo sigue abierto", app.dialogs.project.is_some());
    check(c, "Tipo de cambio 0: la obra conserva el suyo", usd_factor(app) == Some(dec!(0.0625)));
}

fn formula_type(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "datos.cancelar");
    app.dispatch(ctx, Action::OpenView(ViewId::CostFormulas));
    click(app, "formulas.material.nacional");
    idle(app, 3);
    type_cell(app, "costo * 1.1");
    // Prueba con los datos de MAT-009, escritos a mano.
    type_field(app, "formulas.prueba.nacional", "35");
    type_field(app, "formulas.prueba.extranjero", "42");
}

fn formula_type_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Tipo de cambio 0 › Cancelar: se cierra el diálogo", app.dialogs.project.is_none());
    let st = &app.views.cost_formulas;
    let trial = app.session.as_ref().and_then(|s| {
        let r = crate::views::cost_formulas::compute(s.doc(), st, ResourceKind::Material, CostPart::National, &st.text);
        r.ok()?.1.result.final_cost.ok()
    });
    check(
        c,
        "Fórmula de costo: la prueba da 35 × 1.1 + 672 = $710.50 antes de guardar",
        trial.map(|m| m.0) == Some(dec!(710.5)),
    );
    check(
        c,
        "Fórmula de costo: escribir no la guarda",
        material_formula(app).is_none() && lamp_cost(app) == Some(dec!(707)),
    );
}

fn formula_save(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "formulas.texto");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn formula_save_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Fórmula de costo: Enter la guarda", material_formula(app).as_deref() == Some("costo * 1.1"));
    check(c, "Fórmula de costo: MAT-009 pasa a $710.50", lamp_cost(app) == Some(dec!(710.5)));
    check(c, "Fórmula de costo: precios capturados e historial intactos", captured_is_intact(app));
}

fn formula_bad(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    // El índice 4 es de la parte extranjera: en la nacional no existe.
    click(app, "formulas.material.nacional");
    idle(app, 3);
    type_cell(app, "costo * indice4");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn formula_bad_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Fórmula inválida: no se guarda y sigue en edición",
        material_formula(app).as_deref() == Some("costo * 1.1")
            && app.views.cost_formulas.editing.is_some()
            && app.views.cost_formulas.text == "costo * indice4",
    );
}

fn costs_undo(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.views.cost_formulas.editing = None;
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    idle(app, 5);
    push(app, key(Key::Z, ctrl()));
    idle(app, 3);
    push(app, key(Key::Z, ctrl()));
    idle(app, 3);
}

fn costs_undo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Ctrl+Z dos veces: sin fórmula, factor 0.05 y MAT-009 en $875.00",
        material_formula(app).is_none() && usd_factor(app) == Some(dec!(0.05)) && lamp_cost(app) == Some(dec!(875)),
    );
    check(c, "Ctrl+Z: la obra queda sin cambios pendientes", !app.is_dirty());
}

fn costs_redo(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    push(app, key(Key::Y, ctrl()));
    idle(app, 3);
    push(app, key(Key::Y, ctrl()));
    idle(app, 3);
}

fn costs_redo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Ctrl+Y dos veces: MAT-009 regresa a $710.50", lamp_cost(app) == Some(dec!(710.5)));
}

fn costs_persist(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 3);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn costs_persist_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let (dir, _, _) = paths();
    check(c, "Guardar monedas y fórmula: sin cambios pendientes", !app.is_dirty());
    let before = app.session.as_ref().map(|s| s.doc().clone());
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(dir.join(ext("Obra fuente"))));
    let after = app.session.as_ref().map(|s| s.doc().clone());
    check(c, "Abrir otra vez: monedas, fórmulas y precios idénticos", before.is_some() && after == before);
    check(c, "Abrir otra vez: MAT-009 en $710.50", lamp_cost(app) == Some(dec!(710.5)));
    app.dispatch(ctx, Action::OpenView(ViewId::CostFormulas));
}

// ------------- 39 a 41. cambiar el código de la moneda de la obra (D-070)

fn project_code(app: &NeoApp) -> Option<String> {
    Some(app.session.as_ref()?.doc().catalog.currencies.project.code.clone())
}

/// Precios unitarios de la hoja.
fn unit_prices(app: &NeoApp) -> Vec<Decimal> {
    app.session.as_ref().map(|s| s.doc().budget.concepts().iter().map(|n| n.unit_price.0).collect()).unwrap_or_default()
}

/// Importes y registros tal como están en el archivo recién guardado.
fn amounts_as_saved(app: &NeoApp) -> bool {
    let Ok(saved) = app.store.load(&paths().0.join(ext("Obra fuente"))) else { return false };
    let prices: Vec<_> = saved.budget.concepts().iter().map(|n| n.unit_price.0).collect();
    let captured_saved = (saved.catalog.resources.all().iter().map(|r| r.price).collect(), saved.catalog.prices);
    prices.len() == 18 && unit_prices(app) == prices && captured(app) == Some(captured_saved)
}

fn code_type(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    // La obra pasa de MXN a USD sin marcar la casilla.
    open_params(app);
    click(app, "datos.Monedas");
    type_field(app, "datos.moneda.obra", "USD");
    type_field(app, "datos.factor.nacional", "20");
    click(app, "datos.aceptar");
    idle(app, 5);
}

fn code_type_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let kept = app.dialogs.project.as_ref().and_then(|d| d.preview()).map(|p| p.kept.clone()).unwrap_or_default();
    check(
        c,
        "Moneda de la obra MXN → USD: avisa de los 18 precios unitarios que no se convierten",
        kept.iter().any(|k| k.count == 18 && k.from == "MXN" && k.to == "USD"),
    );
    check(
        c,
        "Moneda de la obra sin marcar la casilla: no se acepta y la obra no cambia",
        app.dialogs.project.is_some() && project_code(app).as_deref() == Some("MXN") && !app.is_dirty(),
    );
}

fn code_accept(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "datos.conservar_importes");
    click(app, "datos.aceptar");
    idle(app, 5);
}

fn code_accept_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Moneda de la obra con la casilla marcada: queda en USD",
        app.dialogs.project.is_none() && project_code(app).as_deref() == Some("USD"),
    );
    check(c, "Moneda de la obra: ningún precio unitario, costo ni registro cambió", amounts_as_saved(app));
}

fn code_undo(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    push(app, key(Key::Z, ctrl()));
    idle(app, 5);
}

fn code_undo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Ctrl+Z: la obra regresa a MXN, igual que en el archivo",
        project_code(app).as_deref() == Some("MXN") && amounts_as_saved(app) && !app.is_dirty(),
    );
}

// ------------------- 42 a 47. obra de M1.1 que no dice su moneda (D-072)

fn unstated_path() -> PathBuf {
    paths().0.join(ext("Obra de M1.1"))
}

/// El archivo sigue siendo, byte por byte, el que escribió M1.1.
fn unstated_intact() -> bool {
    std::fs::read(unstated_path()).is_ok_and(|b| b == crate::screenshot::WITHOUT_CURRENCY)
}

/// La obra abierta es esa, con esta moneda, sus 18 precios y el mismo costo directo.
fn unstated_opened_in(app: &NeoApp, code: &str) -> bool {
    let Some(s) = app.session.as_ref() else { return false };
    let c = &s.doc().catalog;
    s.path() == Some(unstated_path().as_path())
        && (c.currencies.project.code.as_str(), c.currencies.national.code.as_str()) == (code, code)
        && c.prices.all().all(|r| r.snapshot.currency_project == code)
        && s.totals().direct_cost.0 == dec!(467750.65)
        && s.doc().versions.all().iter().all(|v| v.frozen && v.budget.concepts().len() == 18)
}

fn unstated_open(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    crate::screenshot::project_without_currency(&paths().0);
    app.dispatch(ctx, Action::OpenPath(unstated_path()));
    idle(app, 5);
}

fn unstated_open_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let code = app.dialogs.currency.as_ref().map(|d| d.code());
    check(c, "Obra sin moneda: la pregunta antes de abrir y sugiere MXN", code == Some(Some("MXN".into())));
    check(c, "Obra sin moneda: sigue abierta la obra anterior", project_code(app).as_deref() == Some("MXN"));
    check(c, "Obra sin moneda: preguntar no cambia el archivo", unstated_intact());
}

fn unstated_cancel(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "moneda.USD");
    click(app, "moneda.cancelar");
    idle(app, 5);
}

fn unstated_cancel_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let other = app.session.as_ref().is_some_and(|s| s.path() != Some(unstated_path().as_path()));
    check(c, "Moneda › Cancelar: no se abre y queda la obra anterior", app.dialogs.currency.is_none() && other);
    check(c, "Moneda › Cancelar: el archivo queda igual byte por byte", unstated_intact());
}

fn unstated_usd(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenPath(unstated_path()));
    idle(app, 5);
    click(app, "moneda.USD");
    click(app, "moneda.confirmar");
    idle(app, 5);
}

fn unstated_usd_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Moneda › USD: precios, versión congelada e historial en USD", unstated_opened_in(app, "USD"));
    check(c, "Moneda › USD: queda por guardar y el archivo no cambia", app.is_dirty() && unstated_intact());
}

fn unstated_discard(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
    idle(app, 5);
    click(app, "cambios.no_guardar");
    idle(app, 5);
}

fn unstated_discard_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Cerrar sin guardar: el archivo queda igual byte por byte", app.session.is_none() && unstated_intact());
    app.dispatch(ctx, Action::OpenPath(unstated_path()));
    check(c, "Cerrar sin guardar: al abrir vuelve a preguntar", app.dialogs.currency.is_some());
}

fn unstated_other(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "moneda.codigo");
    type_cell(app, "cad");
    click(app, "moneda.confirmar");
    idle(app, 5);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn unstated_other_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Moneda › Otra: se escribe CAD y la obra abre en CAD", unstated_opened_in(app, "CAD"));
    check(c, "Moneda › Otra: Ctrl+S la guarda", !app.is_dirty() && !unstated_intact());
}

fn unstated_reopen(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(unstated_path()));
    idle(app, 5);
}

fn unstated_reopen_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Obra ya guardada: abre en CAD sin volver a preguntar",
        app.dialogs.currency.is_none() && unstated_opened_in(app, "CAD") && !app.is_dirty(),
    );
    let mut set = app.session.as_ref().map(|s| s.doc().catalog.currencies.clone()).unwrap_or_default();
    (set.project.code, set.national.code) = ("MXN".into(), "MXN".into());
    let blocked = app
        .session
        .as_ref()
        .is_some_and(|s| !neodapus_app::currency_change::currency_impact(s.doc(), &set.tidy()).blocked.is_empty());
    check(c, "Obra ya guardada: la versión congelada protege su moneda (D-070)", blocked);
}

// ------------------------------ 48 a 63. ficha, estados y eliminación (M1.2.3)

fn resources_path() -> PathBuf {
    paths().0.join(ext("Recursos"))
}

/// Recurso por naturaleza y clave.
fn find(app: &NeoApp, kind: ResourceKind, code: &str) -> Option<neodapus_domain::Resource> {
    find_in(app.session.as_ref()?.doc(), kind, code)
}

fn find_in(doc: &ProjectDocument, kind: ResourceKind, code: &str) -> Option<neodapus_domain::Resource> {
    let c = &doc.catalog;
    c.resources.find_code(kind, code).and_then(|id| c.resources.get(id).cloned())
}

fn resource_count(app: &NeoApp) -> usize {
    app.session.as_ref().map_or(0, |s| s.doc().catalog.resources.len())
}

fn records(app: &NeoApp, id: neodapus_domain::ResourceId) -> usize {
    app.session.as_ref().and_then(|s| s.doc().catalog.prices.of(id)).map_or(0, |h| h.records().len())
}

fn national(app: &NeoApp, kind: ResourceKind, code: &str) -> Option<Decimal> {
    find(app, kind, code)?.price?.national.map(|m| m.0)
}

fn tab(app: &mut NeoApp, name: &str) {
    click(app, &format!("ficha.pestana.{name}"));
}

fn form_empty(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
    let info = ProjectInfo { name: "Recursos".into(), ..Default::default() };
    app.create_project(crate::dialogs::NewProjectRequest { info, path: resources_path(), show_params: false });
    check(c, "Recursos: obra nueva sin recursos", app.session.is_some() && resource_count(app) == 0);
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    idle(app, 5);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn form_empty_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let problems = app.dialogs.resource.form.as_ref().map(|d| {
        let doc = app.session.as_ref().expect("obra").doc();
        d.form.problems(&doc.catalog, crate::dialogs::resource::today()).len()
    });
    check(c, "Insert abre la ficha; Enter vacía no la acepta y señala 4 datos", problems == Some(4));
    check(c, "Ficha vacía: no se agregó nada", resource_count(app) == 0);
}

fn form_new(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    type_field(app, "ficha.clave", "001");
    type_field(app, "ficha.descripcion", "Cable THW-LS calibre 12 AWG");
    type_field(app, "ficha.unidad", "m");
    tab(app, "Precio");
    type_field(app, "ficha.nacional", "$1,018.40");
    // Aceptar y seguir con otra ficha.
    push(app, key(Key::Enter, ctrl()));
    idle(app, 5);
}

fn form_new_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Material, "001");
    check(
        c,
        "Alta con la ficha: material 001 en m a $1,018.40",
        national(app, ResourceKind::Material, "001") == Some(dec!(1018.40)),
    );
    check(
        c,
        "Alta con la ficha: fecha de hoy y un registro inicial",
        r.is_some_and(|r| r.cost_date() == Some(crate::dialogs::resource::today()) && records(app, r.id) == 1),
    );
    check(
        c,
        "Ctrl+Enter deja lista otra ficha vacía",
        app.dialogs.resource.form.as_ref().is_some_and(|d| d.form.is_new() && d.form.code.is_empty()),
    );
}

fn form_repeated(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    type_field(app, "ficha.clave", " 001 ");
    type_field(app, "ficha.descripcion", "Otro cable");
    type_field(app, "ficha.unidad", "m");
    tab(app, "Precio");
    type_field(app, "ficha.nacional", "10");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn form_repeated_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let d = app.dialogs.resource.form.as_ref();
    check(
        c,
        "Un segundo material « 001 » se rechaza y la ficha regresa a la clave",
        resource_count(app) == 1 && d.is_some_and(|d| d.tab == crate::dialogs::resource::FormTab::General),
    );
    click(app, "ficha.ir_al_recurso");
}

fn form_other_kind(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let active = app.views.lists.get(&ListPlace::Catalog(ResourceKind::Material)).and_then(|s| s.active);
    check(
        c,
        "«Ir al recurso que ya la tiene»: cierra el alta y selecciona el 001",
        !app.dialogs.resource.is_open() && active == find(app, ResourceKind::Material, "001").map(|r| r.id),
    );
    // Se captura otra vez, ahora con otra clave.
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_field(app, "ficha.descripcion", "Otro cable");
    type_field(app, "ficha.unidad", "m");
    tab(app, "Precio");
    type_field(app, "ficha.nacional", "10");
    tab(app, "General");
    // Después, mano de obra y equipo 001 desde «Todos».
    type_field(app, "ficha.clave", "002");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    click(app, "vista.AllResources");
    idle(app, 5);
    for (kind, description, unit, cost) in [
        (ResourceKind::Labor, "Oficial electricista", "jor", "650.50"),
        (ResourceKind::Equipment, "Rotomartillo", "h", "45"),
    ] {
        push(app, key(Key::Insert, Modifiers::NONE));
        click(app, &format!("naturaleza.{}", kind.key()));
        idle(app, 5);
        if kind == ResourceKind::Equipment {
            click(app, "ficha.subtipo");
            click(app, "ficha.subtipo.0");
        }
        type_field(app, "ficha.clave", "001");
        type_field(app, "ficha.descripcion", description);
        type_field(app, "ficha.unidad", unit);
        tab(app, "Precio");
        type_field(app, "ficha.nacional", cost);
        click(app, "ficha.aceptar");
        idle(app, 5);
    }
}

fn form_other_kind_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Con la clave 002 la ficha se acepta", national(app, ResourceKind::Material, "002") == Some(dec!(10)));
    let all = [ResourceKind::Material, ResourceKind::Labor, ResourceKind::Equipment].map(|k| find(app, k, "001"));
    check(
        c,
        "Material, mano de obra y equipo 001 conviven; se agregan desde «Todos»",
        resource_count(app) == 4 && all.iter().all(Option::is_some),
    );
}

fn form_edit(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "renglon.material.001");
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    type_field(app, "ficha.descripcion", "Cable THW-LS calibre 12 AWG, rollo de 100 m");
    tab(app, "Precio");
    type_field(app, "ficha.nacional", "1,050");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn form_edit_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Material, "001");
    check(
        c,
        "Ficha › Modificar: descripción y costo $1,050.00, con un registro nuevo en el historial",
        !app.dialogs.resource.is_open()
            && national(app, ResourceKind::Material, "001") == Some(dec!(1050))
            && r.is_some_and(|r| r.description.ends_with("100 m") && records(app, r.id) == 2),
    );
}

fn form_discard(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    type_field(app, "ficha.descripcion", "No debe quedar");
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 5);
}

fn form_discard_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Esc con datos sin guardar pregunta antes de descartar", app.dialogs.resource.form.is_some());
    let r = find(app, ResourceKind::Material, "001");
    check(c, "Esc: el recurso no cambia", r.is_some_and(|r| r.description.ends_with("100 m")));
}

/// Obra antes de una serie de cambios, para comparar.
static BEFORE: Mutex<Option<ProjectDocument>> = Mutex::new(None);

fn remember(app: &NeoApp) {
    *BEFORE.lock().expect("estado de la prueba") = app.session.as_ref().map(|s| s.doc().clone());
}

fn as_remembered(app: &NeoApp) -> bool {
    let g = BEFORE.lock().expect("estado de la prueba");
    g.is_some() && app.session.as_ref().map(|s| s.doc()) == g.as_ref()
}

/// Con Tab, de la celda de la unidad a la del costo nacional: en medio están la familia y
/// la subfamilia.
fn unit_to_cost(app: &mut NeoApp) {
    for _ in 0..3 {
        idle(app, 3);
        push(app, key(Key::Tab, Modifiers::NONE));
    }
    idle(app, 3);
}

fn cells(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "ficha.descartar");
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    click(app, "celda.001.Description");
    push(app, key(Key::F2, Modifiers::NONE));
    type_cell(app, "Cable calibre 12");
    push(app, key(Key::Tab, Modifiers::NONE));
    type_cell(app, "rollo");
    unit_to_cost(app);
    type_cell(app, "1100.25");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn cells_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Material, "001");
    check(
        c,
        "Celdas: F2, Tab y Enter capturan descripción, unidad y costo",
        national(app, ResourceKind::Material, "001") == Some(dec!(1100.25))
            && r.is_some_and(|r| r.description == "Cable calibre 12" && r.unit == "rollo" && records(app, r.id) == 3),
    );
    let st = app.views.lists.get(&ListPlace::Catalog(ResourceKind::Material));
    check(c, "Celdas: al terminar no queda ninguna en edición", st.is_some_and(|s| s.editing.is_none()));
}

fn cell_repeated(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    remember(app);
    click(app, "celda.002.Description");
    push(app, key(Key::F2, Modifiers::NONE));
    idle(app, 3);
    push(app, key(Key::Tab, Modifiers::SHIFT));
    type_cell(app, " 001 ");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn cell_repeated_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let e = app.views.lists.get(&ListPlace::Catalog(ResourceKind::Material)).and_then(|s| s.editing.as_ref());
    check(
        c,
        "Celda: la clave « 001 » repetida se rechaza y se queda en edición con el motivo",
        as_remembered(app) && e.is_some_and(|e| e.error.as_ref().is_some_and(|m| m.contains("001"))),
    );
}

fn resources_undo(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 3);
    // 4 altas, una modificación con la ficha y 3 celdas.
    for _ in 0..8 {
        push(app, key(Key::Z, ctrl()));
        idle(app, 1);
    }
    idle(app, 5);
}

fn resources_undo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let s = app.session.as_ref();
    let empty = s.is_some_and(|s| s.doc().catalog.prices.all().next().is_none() && !s.history().can_undo());
    check(c, "Ctrl+Z ocho veces: catálogo e historial vacíos otra vez", resource_count(app) == 0 && empty);
}

fn resources_persist(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    for _ in 0..8 {
        push(app, key(Key::Y, ctrl()));
        idle(app, 1);
    }
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn resources_persist_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Ctrl+Y ocho veces: todo vuelve igual", as_remembered(app));
    check(c, "Ctrl+S: los recursos se guardan", !app.is_dirty());
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(resources_path()));
    check(c, "Cerrar y abrir: los recursos vuelven iguales", as_remembered(app));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
}

fn removal(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "celda.001.Code");
    push(app, key(Key::A, ctrl()));
    push(app, key(Key::Delete, Modifiers::NONE));
    idle(app, 5);
    click(app, "eliminar_recursos.aceptar");
    idle(app, 5);
}

fn removal_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Eliminar: el 002, solo con su registro inicial, se borra",
        find(app, ResourceKind::Material, "002").is_none(),
    );
    let r = find(app, ResourceKind::Material, "001");
    check(
        c,
        "Eliminar: el 001, con cambios de precio, se desactiva y conserva su historial",
        r.is_some_and(|r| r.status == ResourceStatus::Inactive && records(app, r.id) == 3),
    );
}

fn removal_used(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    use neodapus_app::usage::{ResourceUse, SimulatedUsage, UseSite};
    let id = find(app, ResourceKind::Labor, "001").map(|r| r.id);
    if let (Some(s), Some(id)) = (app.session.as_mut(), id) {
        let site = ResourceUse::at(UseSite::MatrixComponent { matrix: id });
        s.set_usage(std::sync::Arc::new(SimulatedUsage([(id, vec![site])].into())));
    }
    remember(app);
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Labor)));
    click(app, "celda.001.Code");
    push(app, key(Key::Delete, Modifiers::NONE));
    idle(app, 5);
    // Bloqueado: el botón no hace nada mientras no se pida desactivar.
    click(app, "eliminar_recursos.aceptar");
    idle(app, 5);
}

fn removal_used_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let open = app.dialogs.resource.removal.is_some();
    check(c, "Eliminar uno en uso (simulado): se bloquea y ofrece desactivarlo", open && as_remembered(app));
    click(app, "eliminar.desactivar_usados");
    click(app, "eliminar_recursos.aceptar");
}

fn search_inactive(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Equipment)));
    push(app, key(Key::F, ctrl()));
    idle(app, 3);
    push(app, [Some(Event::Text("calibre".into())), None]);
    idle(app, 5);
}

fn search_inactive_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Labor, "001");
    check(c, "Desactivar uno en uso: queda inactivo", r.is_some_and(|r| r.status == ResourceStatus::Inactive));
    let hits = |app: &NeoApp| {
        let s = app.session.as_ref().expect("obra");
        neodapus_app::search::search(s.doc(), &app.search_query, 40, app.views.search_inactive).len()
    };
    check(c, "Buscar: un inactivo no sale por omisión", app.search_query == "calibre" && hits(app) == 0);
    click(app, "buscar.inactivos");
    idle(app, 5);
}

fn convert(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let s = app.session.as_ref().expect("obra");
    let hits = neodapus_app::search::search(s.doc(), &app.search_query, 40, app.views.search_inactive).len();
    check(c, "Buscar: con «Incluir recursos inactivos» sí sale", app.views.search_inactive && hits == 1);
    app.search_query.clear();
    app.views.search_inactive = false;
    remember(app);
    app.queue.push(Action::SelectResource(find(app, ResourceKind::Equipment, "001").expect("equipo").id));
    app.queue.push(Action::ConvertResource);
    idle(app, 5);
    click(app, "convertir.naturaleza");
    click(app, "convertir.material");
    idle(app, 5);
    // El material 001 ya existe: no se convierte.
    click(app, "convertir.aceptar");
    idle(app, 5);
}

fn convert_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let open = app.dialogs.resource.convert.is_some();
    check(c, "Convertir a material con el 001 ocupado: se rechaza", open && as_remembered(app));
    click(app, "convertir.naturaleza");
    click(app, "convertir.herramienta");
    click(app, "convertir.aceptar");
    idle(app, 5);
}

fn inherited_path() -> PathBuf {
    paths().0.join(ext("Obra con claves repetidas"))
}

fn inherited(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Tool, "001");
    check(c, "Convertir a herramienta: misma clave y conserva su precio", r.is_some_and(|r| r.price.is_some()));
    app.dispatch(ctx, Action::Save);
    // Obra de una versión anterior con tres materiales 001.
    let written = std::fs::write(inherited_path(), crate::screenshot::WITH_REPEATED_CODES);
    check(c, "Repetidos: se prepara la obra anterior", written.is_ok());
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(inherited_path()));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    remember(app);
    idle(app, 5);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_field(app, "ficha.clave", "001");
    type_field(app, "ficha.descripcion", "Otro 001");
    type_field(app, "ficha.unidad", "pza");
    tab(app, "Precio");
    type_field(app, "ficha.nacional", "1");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn repeated(app: &NeoApp) -> usize {
    app.session.as_ref().map_or(0, |s| s.doc().catalog.resources.legacy_duplicates().len())
}

fn inherited_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let open = app.dialogs.resource.form.is_some();
    check(
        c,
        "Obra con 001 repetidos: abre, los marca y no admite otro 001",
        open && repeated(app) == 3 && as_remembered(app),
    );
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 3);
    click(app, "ficha.descartar");
}

fn inherited_undo(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    // Corregir la clave de uno repetido: avisa que ya no volverá a ser 001.
    click(app, "celda.001.Description");
    push(app, key(Key::F2, Modifiers::NONE));
    idle(app, 3);
    push(app, key(Key::Tab, Modifiers::SHIFT));
    type_cell(app, "001-B");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    click(app, "confirmar_celda.aceptar");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
    push(app, key(Key::Z, ctrl()));
    idle(app, 5);
}

fn inherited_undo_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Repetido corregido y guardado: queda como 001-B", find(app, ResourceKind::Material, "001-B").is_some());
    let asks = app.dialogs.resource.undo_code.as_ref().is_some_and(|d| !d.code.is_empty() && d.code != "001");
    check(c, "Deshacer después de guardar: pide otra clave porque 001 sigue ocupada", asks);
}

fn inherited_code(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    type_field(app, "deshacer.clave", "001-C");
    click(app, "deshacer.aceptar");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn inherited_code_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let ok = find(app, ResourceKind::Material, "001-C").is_some()
        && find(app, ResourceKind::Material, "001-B").is_none()
        && !app.dialogs.resource.is_open();
    check(c, "Deshacer con otra clave: regresa como 001-C y se guarda", ok && !app.is_dirty());
}

// ------------------------------ 65 a 70. correcciones de la auditoría de M1.2.3

fn day(y: i32, m: u32, d: u32) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::from_ymd_opt(y, m, d)
}

/// Llena los datos generales de la ficha abierta.
fn type_general(app: &mut NeoApp, code: &str, description: &str, unit: &str) {
    type_field(app, "ficha.clave", code);
    type_field(app, "ficha.descripcion", description);
    type_field(app, "ficha.unidad", unit);
}

fn hourly(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(resources_path()));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Equipment)));
    idle(app, 5);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    click(app, "ficha.subtipo");
    click(app, "ficha.subtipo.0");
    type_general(app, "EH-1", "Retroexcavadora", "h");
    type_field(app, "ficha.fecha", "05/01/2026");
    tab(app, "Datos del tipo");
    type_field(app, "ficha.propietario", "Rentas del Bajío");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn hourly_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Equipment, "EH-1");
    check(
        c,
        "Costo horario: se da de alta sin costo, sin historial y con su propia fecha",
        r.as_ref().is_some_and(|r| r.price.is_none() && r.date == day(2026, 1, 5) && records(app, r.id) == 0),
    );
    let owner = r.is_some_and(|r| match &r.data {
        neodapus_domain::KindData::Equipment(e) => e.owner == "Rentas del Bajío",
        _ => false,
    });
    check(c, "Equipo: se captura su propietario", owner);
}

fn lone_date(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Matrix)));
    idle(app, 5);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_general(app, "MZ-1", "Matriz de prueba", "m2");
    tab(app, "Precio");
    type_field(app, "ficha.fecha_precio", "06/01/2026");
    tab(app, "General");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn lone_date_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let d = app.dialogs.resource.form.as_ref();
    let said = d.is_some_and(|d| {
        let doc = app.session.as_ref().expect("obra").doc();
        let p = d.form.problems(&doc.catalog, crate::dialogs::resource::today());
        d.tab == crate::dialogs::resource::FormTab::Price && p.len() == 1 && p[0].reason.contains("capture el costo")
    });
    check(c, "Fecha de precio sin costo: no se descarta, la ficha pide el costo y lo señala", said);
    check(c, "Fecha de precio sin costo: no se agregó nada", find(app, ResourceKind::Matrix, "MZ-1").is_none());
    type_field(app, "ficha.nacional", "88");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn price_removal(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Matrix, "MZ-1");
    check(
        c,
        "Con el costo, la matriz guarda las dos fechas por separado",
        r.is_some_and(|r| {
            r.cost_date() == day(2026, 1, 6) && r.date == Some(crate::dialogs::resource::today()) && r.price.is_some()
        }),
    );
    // F2 edita la celda del último clic.
    click(app, "celda.MZ-1.National");
    push(app, key(Key::F2, Modifiers::NONE));
    idle(app, 3);
    push(app, key(Key::A, ctrl()));
    push(app, key(Key::Delete, Modifiers::NONE));
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn price_removal_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Matrix, "MZ-1");
    let history = r.as_ref().and_then(|r| app.session.as_ref()?.doc().catalog.prices.of(r.id)).cloned();
    let last = history.as_ref().and_then(|h| h.last());
    let ok = last.is_some_and(|x| {
        x.origin == neodapus_domain::PriceChange::Removed
            && x.captured().is_none()
            && x.previous
                .is_some_and(|p| p.national.is_some_and(|m| m.0 == dec!(88)) && Some(p.date) == day(2026, 1, 6))
    });
    check(
        c,
        "Quitar el precio en la celda: se acepta y el historial dice cuál tenía",
        r.is_some_and(|r| r.price.is_none() && records(app, r.id) == 2) && ok,
    );
    check(c, "Quitar el precio: se guarda", !app.is_dirty());
    remember(app);
}

fn unpriced_removal(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "celda.MZ-1.Code");
    push(app, key(Key::Delete, Modifiers::NONE));
    idle(app, 5);
    click(app, "eliminar_recursos.aceptar");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn unpriced_removal_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Capturar un precio y quitarlo no impide eliminar: la matriz se borra y se guarda",
        find(app, ResourceKind::Matrix, "MZ-1").is_none() && !app.is_dirty(),
    );
}

fn unpriced_back(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    push(app, key(Key::Z, ctrl()));
    idle(app, 5);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn unpriced_back_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let before = BEFORE.lock().expect("estado de la prueba").clone();
    let same = app.session.as_ref().zip(before).is_some_and(|(s, b)| s.doc().catalog.resources == b.catalog.resources);
    let r = find(app, ResourceKind::Matrix, "MZ-1");
    check(
        c,
        "Deshacer la eliminación guardada: vuelve igual y con sus dos registros",
        same && r.is_some_and(|r| records(app, r.id) == 2) && !app.is_dirty(),
    );
}

fn priced_tool(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Tool)));
    idle(app, 5);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    click(app, "ficha.subtipo");
    click(app, "ficha.subtipo.0");
    type_general(app, "HE-1", "Broca SDS de 1/2 pulgada", "pza");
    tab(app, "Precio");
    type_field(app, "ficha.nacional", "185");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn priced_tool_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Tool, "HE-1");
    check(
        c,
        "Herramienta con factor Estándar, por pieza y con su costo",
        r.is_some_and(|r| r.subkind == Some(neodapus_domain::ResourceSubkind::ToolStandard) && r.is_priced_tool())
            && national(app, ResourceKind::Tool, "HE-1") == Some(dec!(185)),
    );
    remember(app);
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(resources_path()));
    check(c, "Cerrar y abrir: todo lo corregido vuelve igual", as_remembered(app) && !app.is_dirty());
}

// ------------------------------ 71 a 73. recursos desactivados (RN‑49)

/// Diez precios al material 001, que ya está inactivo, y su ficha en Precio.
fn inactive_form(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let id = find(app, ResourceKind::Material, "001").expect("material").id;
    if let Some(s) = app.session.as_mut() {
        for n in 1..=10 {
            let cell = neodapus_app::resources::CellField::National;
            let (now, today) = (chrono::Utc::now(), crate::dialogs::resource::today());
            let c = neodapus_app::resources::set_cell(&s.doc().catalog, id, cell, &format!("20{n:02}"), now, today);
            let _ = c.ok().flatten().map(|c| s.execute(c));
        }
    }
    remember(app);
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    idle(app, 5);
    click(app, "celda.001.Code");
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    tab(app, "Precio");
    idle(app, 3);
}

fn inactive_form_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let r = find(app, ResourceKind::Material, "001").expect("material");
    let total = records(app, r.id);
    let shown = (0..total).filter(|i| crate::script::was_drawn(ctx, &format!("ficha.historial.{i}"))).count();
    check(
        c,
        "Inactivo: su ficha se abre para consulta",
        app.dialogs.resource.form.is_some() && r.status == ResourceStatus::Inactive,
    );
    check(c, "Inactivo: la ficha enseña todos los registros de su historial", total == 13 && shown == total);
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 5);
    // Pedir eliminarlo no hace nada: ya está inactivo y su historial se conserva.
    click(app, "celda.001.Code");
    push(app, key(Key::Delete, Modifiers::NONE));
    idle(app, 5);
    click(app, "eliminar_recursos.aceptar");
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 5);
}

fn reactivate(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Eliminar un inactivo con varios precios: se conserva igual", as_remembered(app));
    click(app, "celda.001.Code");
    push(app, key(Key::D, Modifiers { shift: true, ..ctrl() }));
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn reactivate_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(resources_path()));
    let before = BEFORE.lock().expect("estado de la prueba").clone().expect("obra");
    let old = find_in(&before, ResourceKind::Material, "001").expect("material");
    let now = find(app, ResourceKind::Material, "001").expect("material");
    let catalog = &app.session.as_ref().expect("obra").doc().catalog;
    let same = neodapus_domain::Resource { status: old.status, updated: old.updated, ..now.clone() } == old;
    check(
        c,
        "Reactivar, guardar y volver a abrir: activo, con la misma ficha y el mismo historial",
        now.status == ResourceStatus::Active && same && catalog.prices.of(now.id) == before.catalog.prices.of(old.id),
    );
}

fn inactive_removal(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Tool)));
    idle(app, 5);
    click(app, "celda.HE-1.Code");
    push(app, key(Key::D, Modifiers { shift: true, ..ctrl() }));
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn inactive_removal_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let off = find(app, ResourceKind::Tool, "HE-1").is_some_and(|r| r.status == ResourceStatus::Inactive);
    check(c, "Desactivar con el teclado una herramienta de un solo precio", off && !app.is_dirty());
    // Sigue seleccionada.
    push(app, key(Key::Delete, Modifiers::NONE));
    idle(app, 5);
    click(app, "eliminar_recursos.aceptar");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn inactive_removed(_app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {}

fn inactive_removed_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(resources_path()));
    check(
        c,
        "Inactiva, sin usos y con un solo precio: se elimina de verdad y no vuelve al reabrir",
        app.session.is_some() && find(app, ResourceKind::Tool, "HE-1").is_none(),
    );
}

// ------------------------------ 75 a 77. costo cero y unidades porcentuales (P-01, P-02)

fn new_priced(app: &mut NeoApp, code: &str, unit: &str, cost: &str) {
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_general(app, code, "Prueba", unit);
    if !cost.is_empty() {
        tab(app, "Precio");
        type_field(app, "ficha.nacional", cost);
    }
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

/// Lo que dice la vista en la columna de costo final.
fn final_cell(app: &NeoApp, kind: ResourceKind, code: &str) -> Option<crate::views::catalog::CostCell> {
    let (r, s) = (find(app, kind, code)?, app.session.as_ref()?);
    let column = neodapus_domain::ResourceColumn::FinalCost;
    Some(crate::views::catalog::cost_cell(&r, s.costs(), &s.doc().catalog.currencies, column, &s.doc().info.rounding))
}

fn zero_cost(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Auxiliary)));
    idle(app, 5);
    for (code, cost) in [("AX-CERO", "0"), ("AX-DIEZ", "10")] {
        new_priced(app, code, "m3", cost);
    }
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn zero_cost_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    use crate::views::catalog::CostCell;
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(resources_path()));
    let cell = |code: &str| final_cell(app, ResourceKind::Auxiliary, code);
    let amount = |t: &str| Some(CostCell::Amount(t.into()));
    check(
        c,
        "Costo cero capturado: se ve $0.00, también al reabrir",
        cell("AX-CERO") == amount("$0.00") && cell("AX-DIEZ") == amount("$10.00"),
    );
    let missing = final_cell(app, ResourceKind::Equipment, "EH-1");
    check(c, "Costo sin capturar: no se ve como cero", missing == Some(CostCell::ToAnalyze));
    app.dispatch(ctx, Action::OpenView(ViewId::AllResources));
}

fn wrong_percent(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Tool)));
    idle(app, 5);
    new_priced(app, "HP-1", "(%)mat", "");
}

fn wrong_percent_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let open = app.dialogs.resource.form.is_some() && find(app, ResourceKind::Tool, "HP-1").is_none();
    check(c, "Unidad «(%)mat»: la ficha no la acepta como unidad común", open);
    type_field(app, "ficha.unidad", "% M");
    push(app, key(Key::Enter, Modifiers::NONE));
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn right_percent(_app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {}

fn right_percent_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(resources_path()));
    let r = find(app, ResourceKind::Tool, "HP-1");
    let ok = r.is_some_and(|r| {
        r.unit == "(%)m" && r.percent_base == Some(neodapus_domain::PercentBase::Materials) && r.price.is_none()
    });
    check(c, "Unidad «% M»: se guarda como (%)m, sobre materiales y sin costo", ok);
}

// ------------------------------ 78 y 79. el mismo importe con otra fecha (D‑090)

/// Abre la ficha de una matriz y escribe su costo y su fecha; vacío los borra.
fn reprice(app: &mut NeoApp, code: &str, cost: &str, date: &str) {
    click(app, &format!("celda.{code}.Code"));
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    tab(app, "Precio");
    for (field, text) in [("ficha.nacional", cost), ("ficha.fecha_precio", date)] {
        type_field(app, field, text);
        if text.is_empty() {
            push(app, key(Key::Delete, Modifiers::NONE));
        }
    }
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn dated_prices(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Matrix)));
    idle(app, 5);
    for code in ["FE-OTRA", "FE-MISMA"] {
        push(app, key(Key::Insert, Modifiers::NONE));
        idle(app, 5);
        type_general(app, code, "Prueba", "m2");
        tab(app, "Precio");
        type_field(app, "ficha.nacional", "100");
        type_field(app, "ficha.fecha_precio", "01/01/2026");
        push(app, key(Key::Enter, Modifiers::NONE));
        idle(app, 5);
    }
    reprice(app, "FE-OTRA", "100", "01/02/2026");
    reprice(app, "FE-MISMA", "", "");
    reprice(app, "FE-MISMA", "100", "01/01/2026");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

/// Costos y fechas de los registros de una matriz.
fn dated(app: &NeoApp, code: &str) -> Vec<Option<(Decimal, chrono::NaiveDate)>> {
    let r = find(app, ResourceKind::Matrix, code);
    let history = r.and_then(|r| app.session.as_ref()?.doc().catalog.prices.of(r.id).cloned());
    let captured =
        |x: &neodapus_domain::PriceRecord| x.captured().map(|p| (p.national.map_or(Decimal::ZERO, |m| m.0), p.date));
    history.map(|h| h.records().iter().map(captured).collect()).unwrap_or_default()
}

fn dated_prices_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let on = |m| Some((dec!(100), day(2026, m, 1).expect("fecha")));
    check(
        c,
        "Cambiar solo la fecha del precio en la ficha agrega un registro; quitarlo y reponerlo igual, dos",
        dated(app, "FE-OTRA") == [on(1), on(2)] && dated(app, "FE-MISMA") == [on(1), None, on(1)] && !app.is_dirty(),
    );
    for code in ["FE-OTRA", "FE-MISMA"] {
        click(app, &format!("celda.{code}.Code"));
        push(app, key(Key::Delete, Modifiers::NONE));
        idle(app, 5);
        click(app, "eliminar_recursos.aceptar");
        idle(app, 5);
    }
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn dated_removal(_app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {}

fn dated_removal_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(resources_path()));
    let other = find(app, ResourceKind::Matrix, "FE-OTRA");
    check(
        c,
        "Eliminar con el mismo importe y otra fecha: se desactiva y conserva sus dos registros, también al reabrir",
        other.is_some_and(|r| r.status == ResourceStatus::Inactive) && dated(app, "FE-OTRA").len() == 2,
    );
    check(
        c,
        "Eliminar con el mismo importe y la misma fecha: se elimina de verdad",
        app.session.is_some() && find(app, ResourceKind::Matrix, "FE-MISMA").is_none(),
    );
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Matrix)));
}

// ------------------------------ 80 a 90. correcciones de la auditoría a fondo (F-01 a F-04)

fn material(app: &NeoApp, code: &str) -> Option<neodapus_domain::Resource> {
    find(app, ResourceKind::Material, code)
}

fn described(app: &NeoApp, code: &str) -> String {
    material(app, code).map(|r| r.description).unwrap_or_default()
}

/// Lo que hay en el archivo, sin pasar por la obra abierta.
fn on_disk(app: &NeoApp) -> ProjectDocument {
    app.store.load(&resources_path()).expect("la obra de la prueba se puede leer")
}

fn concept_names(d: &ProjectDocument) -> Vec<String> {
    d.budget.concepts().iter().map(|n| n.description.clone()).collect()
}

/// F2 sobre un material y escribir en su descripción, sin aceptar.
fn describe_in_cell(app: &mut NeoApp, code: &str, text: &str) {
    click(app, &format!("celda.{code}.Description"));
    push(app, key(Key::F2, Modifiers::NONE));
    type_cell(app, text);
}

fn undo_in_cell(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    idle(app, 5);
    for (code, description) in [("FA-1", "Banco"), ("FA-2", "Arena")] {
        push(app, key(Key::Insert, Modifiers::NONE));
        idle(app, 5);
        type_general(app, code, description, "pza");
        tab(app, "Precio");
        type_field(app, "ficha.nacional", "10");
        push(app, key(Key::Enter, Modifiers::NONE));
        idle(app, 5);
    }
    describe_in_cell(app, "FA-1", "Banco de madera");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    // En otro recurso, Ctrl+Z dentro de la celda y Enter.
    click(app, "celda.FA-2.Description");
    push(app, key(Key::F2, Modifiers::NONE));
    idle(app, 5);
    push(app, key(Key::Z, ctrl()));
    idle(app, 3);
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn undo_in_cell_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let both = (described(app, "FA-1"), described(app, "FA-2"));
    check(
        c,
        "F-01: Ctrl+Z en la celda de un recurso no trae el texto de otro",
        both == ("Banco de madera".into(), "Arena".into()),
    );
}

fn undo_in_form(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    for (code, text) in [("FA-1", Some("Banco de pino")), ("FA-2", None)] {
        click(app, &format!("celda.{code}.Code"));
        push(app, key(Key::F2, Modifiers::SHIFT));
        idle(app, 5);
        match text {
            Some(t) => type_field(app, "ficha.descripcion", t),
            None => {
                click(app, "ficha.descripcion");
                push(app, key(Key::Z, ctrl()));
                idle(app, 3);
            }
        }
        click(app, "ficha.aceptar");
        idle(app, 5);
    }
}

fn undo_in_form_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let both = (described(app, "FA-1"), described(app, "FA-2"));
    check(
        c,
        "F-01: Ctrl+Z en la ficha de un recurso no trae el texto de otra",
        both == ("Banco de pino".into(), "Arena".into()) && !app.dialogs.resource.is_open(),
    );
}

fn undo_in_sheet(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    idle(app, 5);
    for text in ["Primero", "Segundo"] {
        push(app, key(Key::Insert, Modifiers::NONE));
        idle(app, 5);
        type_cell(app, text);
        push(app, key(Key::Enter, Modifiers::NONE));
        idle(app, 5);
    }
    // Se corrige el segundo y después el primero, con Ctrl+Z dentro de su celda.
    push(app, key(Key::F2, Modifiers::NONE));
    type_cell(app, "Segundo corregido");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    push(app, key(Key::ArrowUp, Modifiers::NONE));
    push(app, key(Key::F2, Modifiers::NONE));
    idle(app, 5);
    push(app, key(Key::Z, ctrl()));
    idle(app, 3);
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn undo_in_sheet_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let names = app.session.as_ref().map(|s| concept_names(s.doc())).unwrap_or_default();
    check(
        c,
        "F-01: Ctrl+Z en la celda de un concepto no trae el texto de otro",
        names == ["Primero", "Segundo corregido"],
    );
    // Guardar con una celda de la hoja abierta.
    push(app, key(Key::F2, Modifiers::NONE));
    type_cell(app, "Primero, sin Enter");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn save_open_cell(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "F-02: Ctrl+S con una celda de la hoja abierta guarda lo escrito",
        concept_names(&on_disk(app)).contains(&"Primero, sin Enter".to_string())
            && app.views.budget.editing.is_none()
            && !app.is_dirty(),
    );
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    idle(app, 5);
    describe_in_cell(app, "FA-1", "Banco, sin Enter");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn save_open_cell_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let d = on_disk(app);
    check(
        c,
        "F-02: Ctrl+S con una celda del catálogo abierta guarda lo escrito",
        find_in(&d, ResourceKind::Material, "FA-1").is_some_and(|r| r.description == "Banco, sin Enter")
            && !app.is_dirty(),
    );
    *BEFORE.lock().expect("estado de la prueba") = Some(d);
}

fn save_wrong_cell(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    describe_in_cell(app, "FA-1", "Banco, con costo malo");
    push(app, key(Key::Tab, Modifiers::NONE)); // unidad
    unit_to_cost(app);
    type_cell(app, "12,5");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn save_wrong_cell_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let before = BEFORE.lock().expect("estado de la prueba").clone();
    let st = app.views.lists.get(&ListPlace::Catalog(ResourceKind::Material));
    let open = st.and_then(|s| s.editing.as_ref()).is_some_and(|e| e.buffer == "12,5" && e.error.is_some());
    check(c, "F-02: con un costo mal escrito no se guarda nada y la celda queda abierta", {
        before.as_ref().is_some_and(|b| b.catalog == on_disk(app).catalog) && open && app.is_dirty()
    });
    let said = app.log.items().iter().rev().take(3).any(|m| m.text.starts_with("No se guardó"));
    check(c, "F-02: el mensaje dice que no se guardó", said);
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 3);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn close_with_cell(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "F-02: al cancelar la celda ya se puede guardar", !app.is_dirty());
    describe_in_cell(app, "FA-1", "Banco, al cerrar");
    app.injected.push_back(Injected::CloseWindow);
    idle(app, 5);
}

fn close_with_cell_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "F-02: cerrar la ventana con una celda abierta pregunta y no pierde lo escrito",
        app.dialogs.confirm_open && app.is_dirty() && described(app, "FA-1") == "Banco, al cerrar",
    );
    push(app, key(Key::Escape, Modifiers::NONE)); // Cancelar
    idle(app, 3);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn close_with_form(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "celda.FA-1.Code");
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    type_field(app, "ficha.descripcion", "Solo en la ficha");
    app.injected.push_back(Injected::CloseWindow);
    idle(app, 5);
}

fn close_with_form_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let asks = app.dialogs.resource.form.as_ref().is_some_and(|f| f.asks_to_discard());
    check(
        c,
        "F-02: cerrar la ventana con la ficha a medias hace la pregunta de la ficha",
        asks && !app.dialogs.confirm_open && described(app, "FA-1") == "Banco, al cerrar",
    );
    click(app, "ficha.descartar");
    idle(app, 3);
}

/// Selecciona materiales y filtra la lista, como al escribir en el filtro.
fn select_and_filter(app: &mut NeoApp, codes: &[&str], filter: &str) {
    let ids: Vec<_> = codes.iter().filter_map(|x| material(app, x)).map(|r| r.id).collect();
    let st = app.views.list(ListPlace::Catalog(ResourceKind::Material));
    st.select_all(&ids);
    st.query.search.text = filter.into();
}

fn hidden_by_filter(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    remember(app);
    select_and_filter(app, &["FA-1"], "FA-2");
    idle(app, 3);
    push(app, key(Key::D, Modifiers { shift: true, ..ctrl() }));
    push(app, key(Key::Delete, Modifiers::NONE));
    push(app, key(Key::F2, Modifiers::SHIFT));
    push(app, key(Key::F2, Modifiers::NONE));
    idle(app, 5);
}

fn hidden_by_filter_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let editing = app.views.lists.get(&ListPlace::Catalog(ResourceKind::Material)).is_some_and(|s| s.editing.is_some());
    check(
        c,
        "F-03: desactivar, eliminar, abrir la ficha y editar no alcanzan un recurso que el filtro oculta",
        as_remembered(app) && !app.dialogs.resource.is_open() && !editing,
    );
    // Uno a la vista y otro oculto: solo cambia el que se ve.
    select_and_filter(app, &["FA-1", "FA-2"], "FA-2");
    push(app, key(Key::D, Modifiers { shift: true, ..ctrl() }));
    idle(app, 5);
}

fn hidden_in_groups(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let status = |app: &NeoApp, x: &str| material(app, x).map(|r| r.status);
    check(
        c,
        "F-03: con uno oculto y otro a la vista solo cambia el que se ve",
        status(app, "FA-1") == Some(ResourceStatus::Active) && status(app, "FA-2") == Some(ResourceStatus::Inactive),
    );
    // Un alta que no cumple el filtro.
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_general(app, "FB-1", "Cemento", "kg");
    tab(app, "Precio");
    type_field(app, "ficha.nacional", "5");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn hidden_in_groups_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let said = app.log.items().iter().rev().take(3).any(|m| m.text.contains("«FB-1» se agregó"));
    check(c, "F-03: un alta que el filtro oculta se avisa", said && material(app, "FB-1").is_some());
    app.views.list(ListPlace::Catalog(ResourceKind::Material)).query.search.text.clear();
    // En «Todos», con el grupo contraído.
    let id = material(app, "FA-1").map(|r| r.id);
    app.dispatch(ctx, Action::OpenView(ViewId::AllResources));
    app.views.list(ListPlace::All).select_all(id.as_slice());
    let q = &mut app.views.list(ListPlace::All).query;
    q.collapsed.insert(format!("\u{1f}Kind:{}", ResourceKind::Material.catalog_label()));
    remember(app);
    idle(app, 3);
    push(app, key(Key::D, Modifiers { shift: true, ..ctrl() }));
    push(app, key(Key::Delete, Modifiers::NONE));
    idle(app, 5);
}

fn shortcuts_open(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "F-03: en «Todos los recursos» tampoco se alcanza lo que está en un grupo contraído",
        as_remembered(app) && !app.dialogs.resource.is_open(),
    );
    app.views.list(ListPlace::All).query.collapsed.clear();
    push(app, key(Key::F1, Modifiers::NONE));
    idle(app, 5);
}

fn shortcuts_open_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "F-04: F1 abre la lista de atajos", app.dialogs.shortcuts);
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 3);
}

fn shortcuts_escape(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "F-04: Esc la cierra", !app.dialogs.shortcuts);
    push(app, key(Key::F1, Modifiers::NONE));
    idle(app, 5);
    push(app, key(Key::F1, Modifiers::NONE));
    idle(app, 5);
}

fn shortcuts_escape_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "F-04: F1 otra vez también la cierra", !app.dialogs.shortcuts);
}

// ------------------------------ 91 a 100. comparación con las funciones del manual (F-24, F-25)

fn open_views(app: &NeoApp) -> Vec<ViewId> {
    app.dock.as_ref().map(|d| d.iter_all_tabs().map(|(_, v)| *v).collect()).unwrap_or_default()
}

/// Desde la hoja, doble clic en un catálogo del Explorador, como en OPUS (págs. 30 y 71).
fn catalog_twice<const N: usize>(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    if let Some(d) = app.dock.as_mut() {
        d.retain_tabs(|v| *v == ViewId::BudgetSheet);
    }
    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    idle(app, 5);
    double_click(app, &format!("vista.{:?}", ViewId::Catalog(ResourceKind::ALL[N])));
}

fn catalog_twice_check<const N: usize>(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let view = ViewId::Catalog(ResourceKind::ALL[N]);
    check(
        c,
        format!("F-24: el doble clic en «{}» abre ese catálogo y ningún otro", view.title()),
        app.active_view() == Some(view) && open_views(app) == [ViewId::BudgetSheet, view],
    );
}

fn sheet_twice(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    double_click(app, "vista.BudgetSheet");
}

fn sheet_twice_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "F-24: de regreso, el doble clic en la hoja la abre y no contrae su grupo",
        app.active_view() == Some(ViewId::BudgetSheet) && crate::script::was_drawn(ctx, "vista.BudgetSheet"),
    );
}

fn catalog_columns(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    idle(app, 5);
    click(app, "cinta.Vista");
    click(app, "cinta.Columnas");
}

fn catalog_columns_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "F-25: en un catálogo, Vista › Columnas abre las del catálogo y no las de la hoja",
        app.dialogs.sheet.columns.is_none()
            && app.dialogs.lists.columns.take().is_some_and(|d| d.place == ListPlace::Catalog(ResourceKind::Material)),
    );
    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    idle(app, 5);
    click(app, "cinta.Columnas");
}

fn sheet_columns_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "F-25: en la hoja, Vista › Columnas sigue funcionando", app.dialogs.sheet.columns.take().is_some());
    click(app, "cinta.Principal");
}

// ------------------------------ 102 y 103. los otros dos lugares de F-01 (N-04)

fn undo_in_notes(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    app.prefs.show_context = true;
    app.prefs.context_tab = ContextTab::Notes;
    let concepts: Vec<_> =
        app.session.as_ref().map(|s| s.doc().budget.concepts().iter().map(|n| n.id).collect()).unwrap_or_default();
    app.views.budget.select_only(concepts[0]);
    idle(app, 5);
    type_field(app, "notas.texto", "Nota del primero");
    // Un segundo quieto: es cuando el cuadro de texto guarda lo escrito para deshacer.
    app.injected.push_back(Injected::Call(|_, _| std::thread::sleep(std::time::Duration::from_millis(1100))));
    idle(app, 5);
    click(app, "notas.aplicar");
}

fn undo_in_notes_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let concepts: Vec<_> = app
        .session
        .as_ref()
        .map(|s| s.doc().budget.concepts().iter().map(|n| (n.id, n.notes.clone())).collect())
        .unwrap_or_default();
    check(c, "Notas: la nota del primer concepto se aplica", concepts[0].1 == "Nota del primero");
    app.views.budget.select_only(concepts[1].0);
    idle(app, 5);
    click(app, "notas.texto");
    push(app, key(Key::Z, ctrl()));
    idle(app, 5);
}

fn undo_in_formulas(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let second = app.views.notes.as_ref().map(|n| n.text.clone());
    check(c, "F-01: Ctrl+Z en la nota de un renglón no trae la de otro", second.as_deref() == Some(""));
    app.dispatch(ctx, Action::OpenView(ViewId::CostFormulas));
    idle(app, 5);
    click(app, "formulas.material.nacional");
    type_field(app, "formulas.texto", "costo * 2");
    click(app, "formulas.guardar");
    click(app, "formulas.material.extranjera");
    click(app, "formulas.texto");
    push(app, key(Key::Z, ctrl()));
    idle(app, 5);
}

fn undo_in_formulas_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let saved = app.session.as_ref().is_some_and(|s| {
        s.doc().catalog.formulas.get(ResourceKind::Material, CostPart::National).is_some_and(|f| f == "costo * 2")
    });
    let st = &app.views.cost_formulas;
    let foreign = st.editing == Some((ResourceKind::Material, CostPart::Foreign));
    check(c, "F-01: Ctrl+Z en una fórmula general no trae la de otra", saved && foreign && st.text.is_empty());
    app.views.cost_formulas.editing = None;
}

// ------------------------------ 104 a 106. panel inferior en pantallas bajas (N-03)

/// Por cada pestaña del panel: si el clic la abrió y si las seis se veían antes (con
/// «Desglose», la más alta) y después (con ella abierta).
static REACHED: Mutex<Vec<(ContextTab, bool, bool)>> = Mutex::new(Vec::new());

fn click_panel_tabs(app: &mut NeoApp) {
    REACHED.lock().expect("estado de la prueba").clear();
    for t in ContextTab::ALL {
        app.injected.push_back(Injected::Call(|app, _| app.prefs.context_tab = ContextTab::Breakdown));
        idle(app, 15);
        app.injected.push_back(Injected::Call(|_, ctx| {
            let mut g = REACHED.lock().expect("estado de la prueba");
            let t = ContextTab::ALL[g.len()];
            g.push((t, false, panel_tabs_in_view(ctx)));
        }));
        click(app, &format!("panel.{}", t.label()));
        idle(app, 15);
        app.injected.push_back(Injected::Call(|app, ctx| {
            let mut g = REACHED.lock().expect("estado de la prueba");
            let last = g.last_mut().expect("anotada antes del clic");
            last.1 = app.prefs.context_tab == last.0;
            last.2 &= panel_tabs_in_view(ctx);
        }));
    }
}

/// Comprueba que cada pestaña se vio y se abrió con el clic.
fn check_panel_tabs(c: &mut C, when: &str) {
    let g = REACHED.lock().expect("estado de la prueba");
    let all = g.len() == ContextTab::ALL.len();
    check(c, format!("N-03: {when} las seis pestañas del panel se ven completas"), all && g.iter().all(|t| t.2));
    check(c, format!("N-03: {when} cada pestaña se abre con un clic"), all && g.iter().all(|t| t.1));
}

/// Un control del panel, completo: dentro de la ventana y sin que el área de vistas, que
/// se dibuja después, lo tape.
fn in_view(ctx: &egui::Context, key: &str) -> bool {
    let at = |key: &str| crate::script::last_rect(ctx, key);
    let free = |r: egui::Rect| at("vistas").is_some_and(|v| v.bottom() <= r.top() + 0.5);
    at(key).is_some_and(|r| ctx.content_rect().contains_rect(r) && free(r))
}

fn panel_tabs_in_view(ctx: &egui::Context) -> bool {
    ContextTab::ALL.iter().all(|t| in_view(ctx, &format!("panel.{}", t.label())))
}

fn low_screen(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1366.0, 768.0)));
}

fn panel_small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    app.prefs.show_context = true;
    app.prefs.context_tab = ContextTab::Breakdown;
    idle(app, 20);
    click_panel_tabs(app);
}

fn panel_small_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let size = ctx.content_rect().size();
    check(c, "Panel inferior: la ventana mide 1366 × 768", (size - egui::vec2(1366.0, 768.0)).length() < 2.0);
    check_panel_tabs(c, "a 1366 × 768");
    app.prefs.context_tab = ContextTab::Breakdown;
    idle(app, 5);
}

fn panel_note(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    idle(app, 20);
    let first = app.session.as_ref().and_then(|s| s.doc().budget.concepts().first().map(|n| n.id));
    app.views.budget.select_only(first.expect("la obra tiene conceptos"));
    click(app, "panel.Notas");
    type_field(app, "notas.texto", "Nota escrita a 1366 × 768");
    click(app, "notas.aplicar");
}

fn panel_note_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let note = app.session.as_ref().and_then(|s| s.doc().budget.concepts().first().map(|n| n.notes.clone()));
    let button = in_view(ctx, "notas.aplicar") && in_view(ctx, "notas.texto") && panel_tabs_in_view(ctx);
    check(
        c,
        "N-03: a 1366 × 768 se abre Notas, se escribe y se aplica con el ratón",
        note.as_deref() == Some("Nota escrita a 1366 × 768") && button,
    );
}

/// Arrastrar el borde del panel hasta abajo: ni así se tapan las pestañas.
fn panel_lowest(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    app.prefs.context_tab = ContextTab::Breakdown;
    idle(app, 20);
    app.injected.push_back(Injected::Drag { key: "panel.borde".into(), by: egui::vec2(0.0, 400.0) });
    idle(app, 10);
    click_panel_tabs(app);
}

fn panel_lowest_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check_panel_tabs(c, "con el panel al mínimo");
    app.prefs.context_tab = ContextTab::Breakdown;
}

// ------------------------------ 107 a 121. cerrar con cambios sin aplicar (N-02)

/// Los tres lugares: la nota de un renglón, una fórmula general y Parámetros.
const DRAFTS: [&str; 3] = ["Nota de «Primero, sin Enter»", "Fórmula nacional de Materiales", "Parámetros del proyecto"];

fn reopen_resources(app: &mut NeoApp, ctx: &egui::Context) {
    if app.session.is_none() {
        app.dispatch(ctx, Action::OpenPath(resources_path()));
        idle(app, 5);
    }
}

fn first_concept(app: &NeoApp) -> Option<neodapus_domain::NodeId> {
    app.session.as_ref()?.doc().budget.concepts().first().map(|n| n.id)
}

/// Escribe en el lugar `n` sin aplicarlo, con el ratón y el teclado.
fn write_draft(app: &mut NeoApp, ctx: &egui::Context, n: usize, text: &str) {
    match n {
        0 => {
            app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
            app.views.budget.select_only(first_concept(app).expect("la obra tiene conceptos"));
            idle(app, 10);
            click(app, "panel.Notas");
            type_field(app, "notas.texto", text);
        }
        1 => {
            app.injected.push_back(Injected::Call(|app, ctx| {
                app.dispatch(ctx, Action::OpenView(ViewId::CostFormulas));
            }));
            idle(app, 5);
            click(app, "formulas.material.nacional");
            type_field(app, "formulas.texto", text);
        }
        _ => {
            open_params(app);
            click(app, "datos.Información financiera");
            type_field(app, "datos.campo.tax", text);
        }
    }
}

/// Lo que hay de cada lugar en una obra.
fn applied(d: &ProjectDocument, n: usize) -> String {
    match n {
        0 => d.budget.concepts().first().map(|n| n.notes.clone()).unwrap_or_default(),
        1 => d.catalog.formulas.get(ResourceKind::Material, CostPart::National).unwrap_or_default().to_string(),
        _ => d.info.financial.tax_rate.0.to_string(),
    }
}

fn applied_now(app: &NeoApp, n: usize) -> String {
    app.session.as_ref().map(|s| applied(s.doc(), n)).unwrap_or_default()
}

fn close_window(app: &mut NeoApp) {
    app.injected.push_back(Injected::CloseWindow);
    idle(app, 5);
}

fn close_project(app: &mut NeoApp) {
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::CloseProject)));
    idle(app, 5);
}

fn pending(app: &NeoApp) -> Vec<String> {
    app.drafts().iter().map(|d| app.draft_label(d)).collect()
}

/// Con el editor de fórmulas y Parámetros abiertos sin cambiar nada no hay qué preguntar.
fn no_drafts(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::CostFormulas));
    app.prefs.context_tab = ContextTab::Notes;
    click(app, "formulas.material.nacional");
    open_params(app);
    for section in [
        "Concursante",
        "Cliente",
        "Licitación",
        "Información financiera",
        "Cálculos",
        "Explosión y suministros",
        "Monedas",
        "Maquinaria y equipo",
        "Niveles de agrupación",
        "Datos del contrato",
        "Convenios",
        "Firmas",
        "Obra",
    ] {
        click(app, &format!("datos.{section}"));
    }
}

fn no_drafts_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let open = app.dialogs.project.is_some() && app.views.cost_formulas.editing.is_some();
    check(c, "N-02: ver una nota, una fórmula y Parámetros sin cambiarlos no cuenta como pendiente", {
        open && app.drafts().is_empty()
    });
    click(app, "datos.cancelar");
    push(app, key(Key::S, ctrl()));
}

const FIRST: [&str; 3] = ["Nota aplicada al cerrar", "costo * 3", "8"];

fn draft_asks<const N: usize>(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    reopen_resources(app, ctx);
    write_draft(app, ctx, N, FIRST[N]);
    close_window(app);
}

fn draft_asks_check<const N: usize>(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        format!("N-02: cerrar NEODAPUS con «{}» sin aplicar pregunta y dice qué es", DRAFTS[N]),
        app.dialogs.drafts.is_some() && pending(app) == [DRAFTS[N]] && !app.is_dirty(),
    );
}

fn draft_applies<const N: usize>(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "borradores.cancelar");
    app.injected.push_back(Injected::Call(|app, _| {
        let kept = app.session.is_some() && app.dialogs.drafts.is_none() && app.drafts().len() == 1;
        *CANCELLED.lock().expect("estado de la prueba") = kept;
    }));
    // Otra vez, y ahora se aplica; como la obra cambió, se pregunta si se guarda.
    close_project(app);
    click(app, "borradores.aplicar");
    click(app, "cambios.guardar");
}

static CANCELLED: Mutex<bool> = Mutex::new(false);

fn draft_applies_check<const N: usize>(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let kept = *CANCELLED.lock().expect("estado de la prueba");
    check(c, format!("N-02: «{}»: Cancelar deja todo abierto y lo escrito en su lugar", DRAFTS[N]), kept);
    check(
        c,
        format!("N-02: «{}»: Aplicar y Guardar lo dejan en el archivo", DRAFTS[N]),
        app.session.is_none() && applied(&on_disk(app), N) == FIRST[N],
    );
}

fn draft_discards<const N: usize>(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    reopen_resources(app, ctx);
    write_draft(app, ctx, N, ["Nota que se descarta", "costo * 4", "11"][N]);
    close_project(app);
    click(app, "borradores.descartar");
}

fn draft_discards_check<const N: usize>(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        format!("N-02: «{}»: Descartar cierra y el archivo queda como estaba", DRAFTS[N]),
        app.session.is_none() && app.dialogs.project.is_none() && applied(&on_disk(app), N) == FIRST[N],
    );
}

const SECOND: [&str; 3] = ["Segunda nota", "costo * 5", "12"];

/// Ctrl+S con los tres lugares sin aplicar.
fn drafts_save(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    reopen_resources(app, ctx);
    for (n, text) in SECOND.iter().enumerate() {
        write_draft(app, ctx, n, text);
    }
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn drafts_save_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let last = app.log.last().cloned();
    let warned = last.is_some_and(|m| {
        m.level == neodapus_app::MessageLevel::Warning
            && DRAFTS.iter().all(|d| m.text.contains(d))
            && m.text.starts_with("Guardada, pero falta aplicar: Nota de")
    });
    check(c, "N-02: Ctrl+S con cambios sin aplicar empieza por lo que falta y nombra los tres", warned);
    check(
        c,
        "N-02: después de guardar los tres siguen escritos y la barra dice «Cambios sin aplicar»",
        pending(app).len() == 3 && !app.is_dirty() && crate::script::was_drawn(ctx, "estado.Cambios sin aplicar"),
    );
}

/// Un dato que no es válido en Parámetros.
fn drafts_invalid(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    type_field(app, "datos.campo.tax", "doce");
    close_window(app);
    click(app, "borradores.aplicar");
}

fn nothing_applied(app: &NeoApp) -> bool {
    (0..3).all(|n| applied_now(app, n) == FIRST[n]) && pending(app).len() == 3 && !app.is_dirty()
}

fn prompt_error(app: &NeoApp) -> String {
    app.dialogs.drafts.as_ref().and_then(|d| d.error.clone()).unwrap_or_default()
}

fn drafts_invalid_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let e = prompt_error(app);
    check(
        c,
        "N-02: con un dato inválido en Parámetros no se cierra, no se aplica nada y dice cuál es",
        e.starts_with(&format!("No se aplicó nada. {}", DRAFTS[2]))
            && e.contains("Tasa de impuesto")
            && nothing_applied(app),
    );
}

/// Una fórmula inválida, con la nota y Parámetros bien.
fn drafts_bad_formula(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "borradores.cancelar");
    type_field(app, "datos.campo.tax", SECOND[2]);
    app.injected.push_back(Injected::Call(|app, _| app.views.cost_formulas.text = "costo * indice4".into()));
    close_window(app);
    click(app, "borradores.aplicar");
}

fn drafts_bad_formula_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "N-02: con una fórmula inválida no se cierra, no se aplica nada y dice cuál es",
        prompt_error(app).starts_with(&format!("No se aplicó nada. {}", DRAFTS[1])) && nothing_applied(app),
    );
}

fn drafts_apply_all(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "borradores.cancelar");
    app.injected.push_back(Injected::Call(|app, _| app.views.cost_formulas.text = SECOND[1].into()));
    close_window(app);
    click(app, "borradores.aplicar");
}

fn drafts_apply_all_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "N-02: Aplicar deja los tres en la obra y después pregunta si se guarda",
        (0..3).all(|n| applied_now(app, n) == SECOND[n])
            && app.drafts().is_empty()
            && app.dialogs.confirm_open
            && app.is_dirty(),
    );
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 3);
}

/// Descartar y, en la pregunta de guardar, cancelar: lo escrito sigue ahí.
fn drafts_second_thoughts(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    write_draft(app, ctx, 0, "Nota que casi se pierde");
    close_window(app);
    click(app, "borradores.descartar");
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 3);
}

fn drafts_second_thoughts_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "N-02: descartar y luego cancelar el cierre conserva lo escrito",
        app.session.is_some() && pending(app) == [DRAFTS[0]] && !app.drafts_discarded && !app.dialogs.confirm_open,
    );
}

// ------------------------------ 122 y 123. doble clic en la pregunta (N-11)

const TWICE: [(&str, &str); 2] = [("Descartar", "borradores.descartar"), ("Aplicar", "borradores.aplicar")];

/// Con un cambio sin guardar y una nota sin aplicar, doble clic en la primera pregunta: el
/// segundo cae sobre la de guardar, que aparece en el mismo lugar.
fn twice<const N: usize>(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    reopen_resources(app, ctx);
    let id = first_concept(app).expect("la obra tiene conceptos");
    let unit = NodeValue::Text(["m", "kg"][N].into());
    app.execute(Command::SetField { id, field: NodeField::Unit, value: unit });
    write_draft(app, ctx, 0, ["Nota con doble clic", "Otra nota con doble clic"][N]);
    // Cerrar la obra pasa por la misma pregunta que cerrar NEODAPUS.
    close_project(app);
    double_click(app, TWICE[N].1);
    app.injected.push_back(Injected::Call(|app, _| {
        let asks = app.session.is_some() && app.dialogs.confirm_open && app.is_dirty();
        *CANCELLED.lock().expect("estado de la prueba") = asks;
    }));
    click(app, "cambios.cancelar");
}

fn twice_check<const N: usize>(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let asks = *CANCELLED.lock().expect("estado de la prueba");
    check(c, format!("N-11: doble clic en «{}» no contesta también la pregunta de guardar", TWICE[N].0), asks);
    let open = app.session.is_some() && app.is_dirty() && !app.dialogs.confirm_open;
    check(c, format!("N-11: después de «{}» se puede cancelar y no se perdió nada", TWICE[N].0), {
        open && app.drafts().len() == 1 - N
    });
}

// ------------------------------ 124. el panel no se encoge (N-10)

/// Seis órdenes para recorrer las pestañas. Cada una queda alguna vez antes de Notas.
const ORDERS: [[usize; 6]; 6] = [
    [0, 1, 2, 3, 4, 5],
    [5, 4, 3, 2, 1, 0],
    [4, 3, 1, 0, 5, 2],
    [1, 3, 4, 5, 0, 2],
    [2, 3, 5, 1, 4, 0],
    [0, 3, 2, 5, 4, 1],
];

/// Los altos del panel que se vieron y, por cada orden, si la nota se escribió y aplicó.
static HEIGHTS: Mutex<Vec<f32>> = Mutex::new(Vec::new());
static NOTED: Mutex<Vec<bool>> = Mutex::new(Vec::new());

fn note_text(n: usize) -> String {
    format!("Nota después del recorrido {}", n + 1)
}

/// Obra sin observaciones y sin renglón seleccionado: Validación y Detalle casi vacías.
fn panel_empty(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    app.session = None;
    let project = paths().0.join(format!("Sin observaciones.{}", neodapus_app::PROJECT_FILE_EXTENSION));
    let info = ProjectInfo { name: "Sin observaciones".into(), ..Default::default() };
    app.create_project(crate::dialogs::NewProjectRequest { info, path: project, show_params: false });
    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    app.prefs.show_context = true;
    app.prefs.context_tab = ContextTab::Breakdown;
    push(app, key(Key::Insert, Modifiers::NONE));
    app.injected.push_back(Injected::Call(|app, _| {
        let id = first_concept(app).expect("recién insertado");
        for (field, value) in [
            (NodeField::Code, NodeValue::Text("C-1".into())),
            (NodeField::Description, NodeValue::Text("Concepto completo".into())),
            (NodeField::Unit, NodeValue::Text("pza".into())),
            (NodeField::Quantity, NodeValue::Quantity(Quantity(dec!(2)))),
            (NodeField::UnitPrice, NodeValue::Money(Money(dec!(10)))),
        ] {
            app.execute(Command::SetField { id, field, value });
        }
        HEIGHTS.lock().expect("estado de la prueba").clear();
        NOTED.lock().expect("estado de la prueba").clear();
    }));
    idle(app, 20);
    // El paso 106 dejó el panel en su alto mínimo.
    app.injected.push_back(Injected::Drag { key: "panel.borde".into(), by: egui::vec2(0.0, -150.0) });
    idle(app, 10);
    for (n, order) in ORDERS.iter().enumerate() {
        app.injected.push_back(Injected::Call(|app, _| {
            app.views.budget.selection.clear();
            app.views.budget.active = None;
        }));
        for t in order {
            click(app, &format!("panel.{}", ContextTab::ALL[*t].label()));
            idle(app, 5);
            app.injected.push_back(Injected::Call(|_, ctx| {
                let height = crate::script::last_rect(ctx, "panel.contenido").map_or(0.0, |r| r.height());
                HEIGHTS.lock().expect("estado de la prueba").push(height);
            }));
        }
        app.injected.push_back(Injected::Call(|app, _| {
            let id = first_concept(app).expect("la obra tiene un concepto");
            app.views.budget.select_only(id);
        }));
        click(app, "panel.Notas");
        type_field(app, "notas.texto", &note_text(n));
        click(app, "notas.aplicar");
        app.injected.push_back(Injected::Call(|app, ctx| {
            let mut g = NOTED.lock().expect("estado de la prueba");
            let panel = crate::script::last_rect(ctx, "panel.contenido");
            let inside = |key| panel.zip(crate::script::last_rect(ctx, key)).is_some_and(|(p, r)| p.contains_rect(r));
            let ok = inside("notas.texto") && inside("notas.aplicar") && applied_now(app, 0) == note_text(g.len());
            g.push(ok);
        }));
    }
}

fn panel_empty_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let clean = app.session.as_ref().is_some_and(|s| s.issues().is_empty());
    check(c, "Panel inferior: la obra de esta prueba no tiene observaciones", clean);
    let h = HEIGHTS.lock().expect("estado de la prueba");
    let same = h.len() == 36 && h[0] > 100.0 && h.iter().all(|v| (v - h[0]).abs() < 1.0);
    check(c, "N-10: el panel conserva su alto al recorrer las seis pestañas en seis órdenes", same);
    if !same {
        tracing::warn!("alto del panel en cada pestaña: {h:?}");
    }
    let n = NOTED.lock().expect("estado de la prueba");
    check(
        c,
        "N-10: después de cada recorrido Notas muestra su botón y la nota se aplica con el ratón",
        n.len() == ORDERS.len() && n.iter().all(|ok| *ok),
    );
}

// ------------------------------ 125 a 131. pasar a otro renglón o a otra fórmula (N-06)

/// Los dos primeros conceptos: identificador y nota.
fn two_notes(app: &NeoApp) -> [(neodapus_domain::NodeId, String); 2] {
    let list = app.session.as_ref().map(|s| s.doc().budget.concepts()).unwrap_or_default();
    [0, 1].map(|n| (list[n].id, list[n].notes.clone()))
}

fn click_concept(app: &mut NeoApp, n: usize) {
    let key = format!("hoja.{}", two_notes(app)[n].0.0);
    click(app, &key);
    idle(app, 5);
}

/// Lo que se ve en Notas: de qué renglón es y qué dice.
fn shown_note(app: &NeoApp) -> Option<(neodapus_domain::NodeId, String)> {
    app.views.notes.as_ref().map(|n| (n.id, n.text.clone()))
}

fn asks_only(app: &NeoApp, scope: DraftScope, name: &str) -> bool {
    let names: Vec<_> = app.drafts_in(scope).iter().map(|d| app.draft_label(d)).collect();
    app.dialogs.drafts.as_ref().is_some_and(|p| p.scope == scope && p.error.is_none()) && names == [name]
}

/// Una condición anotada a mitad de un paso.
static MIDWAY: Mutex<Vec<bool>> = Mutex::new(Vec::new());

type Condition = fn(&NeoApp) -> bool;

fn note_midway(app: &mut NeoApp, f: Condition) {
    static CHECKS: Mutex<VecDeque<Condition>> = Mutex::new(VecDeque::new());
    CHECKS.lock().expect("estado de la prueba").push_back(f);
    app.injected.push_back(Injected::Call(|app, _| {
        let f = CHECKS.lock().expect("estado de la prueba").pop_front().expect("anotada antes");
        MIDWAY.lock().expect("estado de la prueba").push(f(app));
    }));
}

/// Todas las anotadas desde la última vez.
fn midway() -> bool {
    let list = std::mem::take(&mut *MIDWAY.lock().expect("estado de la prueba"));
    !list.is_empty() && list.iter().all(|ok| *ok)
}

fn note_left(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    app.session = None;
    reopen_resources(app, ctx);
    app.prefs.show_context = true;
    write_draft(app, ctx, 0, "Nota al pasar a otro renglón");
    click_concept(app, 1);
}

fn note_left_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let [first, _] = two_notes(app);
    check(
        c,
        "N-06: con una nota sin aplicar, el clic en otro renglón pregunta y no la sustituye",
        asks_only(app, DraftScope::Note, DRAFTS[0])
            && shown_note(app) == Some((first.0, "Nota al pasar a otro renglón".into()))
            && first.1 != "Nota al pasar a otro renglón",
    );
}

fn note_kept_applied(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    click(app, "borradores.cancelar");
    idle(app, 5);
    note_midway(app, |app| {
        let [first, _] = two_notes(app);
        app.dialogs.drafts.is_none()
            && app.views.budget.active == Some(first.0)
            && shown_note(app) == Some((first.0, "Nota al pasar a otro renglón".into()))
    });
    click_concept(app, 1);
    click(app, "borradores.aplicar");
    idle(app, 5);
}

fn note_kept_applied_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "N-06: «Seguir escribiendo» regresa a su renglón con lo escrito", midway());
    let [first, second] = two_notes(app);
    check(
        c,
        "N-06: «Aplicar» la deja en su renglón y muestra la del otro",
        first.1 == "Nota al pasar a otro renglón"
            && app.views.budget.active == Some(second.0)
            && shown_note(app) == Some((second.0, second.1.clone()))
            && second.1 != first.1,
    );
}

/// Con el teclado: salir del cuadro, bajar un renglón, Esc para quedarse; después, descartar.
fn note_dropped(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    write_draft(app, ctx, 0, "Nota que se descarta al pasar");
    push(app, key(Key::Escape, Modifiers::NONE));
    push(app, key(Key::ArrowDown, Modifiers::NONE));
    idle(app, 5);
    note_midway(app, |app| asks_only(app, DraftScope::Note, DRAFTS[0]));
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 5);
    note_midway(app, |app| app.dialogs.drafts.is_none() && app.views.budget.active == Some(two_notes(app)[0].0));
    click_concept(app, 1);
    click(app, "borradores.descartar");
    idle(app, 5);
}

fn note_dropped_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "N-06: con el teclado también pregunta, y Esc se queda en su renglón", midway());
    let [first, second] = two_notes(app);
    check(
        c,
        "N-06: «Descartar» conserva la nota que tenía y muestra la del otro renglón",
        first.1 == "Nota al pasar a otro renglón" && shown_note(app) == Some((second.0, second.1)),
    );
}

fn note_untouched(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    click_concept(app, 0);
    click(app, "notas.texto");
    click_concept(app, 1);
}

fn note_untouched_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let [_, second] = two_notes(app);
    check(
        c,
        "N-06: sin nada escrito, pasar a otro renglón no pregunta",
        app.dialogs.drafts.is_none() && shown_note(app) == Some((second.0, second.1)),
    );
}

const NATIONAL: (ResourceKind, CostPart) = (ResourceKind::Material, CostPart::National);
const FOREIGN: (ResourceKind, CostPart) = (ResourceKind::Material, CostPart::Foreign);

fn formula_left(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    // Sin el panel inferior, la tabla de fórmulas y su editor se ven a la vez.
    app.prefs.show_context = false;
    write_draft(app, ctx, 1, "costo * 6");
    click(app, "formulas.material.extranjera");
    note_midway(app, |app| {
        asks_only(app, DraftScope::Formula, DRAFTS[1]) && app.views.cost_formulas.editing == Some(NATIONAL)
    });
    click(app, "borradores.cancelar");
    note_midway(app, |app| {
        let st = &app.views.cost_formulas;
        app.dialogs.drafts.is_none() && st.editing == Some(NATIONAL) && st.text == "costo * 6"
    });
    click(app, "formulas.material.extranjera");
    click(app, "borradores.aplicar");
    idle(app, 5);
}

fn formula_left_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "N-06: con una fórmula sin guardar, abrir otra pregunta, y se puede seguir escribiendo", midway());
    let st = &app.views.cost_formulas;
    check(
        c,
        "N-06: «Aplicar» guarda la fórmula y abre la otra",
        applied_now(app, 1) == "costo * 6" && st.editing == Some(FOREIGN) && st.text.is_empty(),
    );
}

fn formula_wrong(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    // Sin el panel inferior, la tabla de fórmulas y su editor se ven a la vez.
    app.prefs.show_context = false;
    write_draft(app, ctx, 1, "costo * indice4");
    click(app, "formulas.material.extranjera");
    click(app, "borradores.aplicar");
    note_midway(app, |app| {
        prompt_error(app).starts_with(&format!("No se aplicó nada. {}", DRAFTS[1]))
            && app.views.cost_formulas.editing == Some(NATIONAL)
            && applied_now(app, 1) == "costo * 6"
    });
    click(app, "borradores.descartar");
    idle(app, 5);
}

fn formula_wrong_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "N-06: una fórmula inválida no se aplica, no se pierde y dice por qué", midway());
    check(
        c,
        "N-06: «Descartar» conserva la fórmula que tenía y abre la otra",
        applied_now(app, 1) == "costo * 6" && app.views.cost_formulas.editing == Some(FOREIGN),
    );
}

fn formula_closed(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    // Sin el panel inferior, la tabla de fórmulas y su editor se ven a la vez.
    app.prefs.show_context = false;
    write_draft(app, ctx, 1, "costo * 7");
    click(app, "formulas.cerrar");
    note_midway(app, |app| asks_only(app, DraftScope::Formula, DRAFTS[1]));
    click(app, "borradores.descartar");
    idle(app, 5);
}

fn formula_closed_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let closed = app.views.cost_formulas.editing.is_none() && applied_now(app, 1) == "costo * 6";
    check(c, "N-06: «Cerrar» con una fórmula escrita también pregunta", midway() && closed);
}

// ------------------------------ 132. un aviso largo se lee completo (F-08)

fn long_message(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    app.prefs.show_context = true;
    app.prefs.context_tab = ContextTab::Messages;
    app.log.clear();
    app.log.warn("Guardado: otra sesión modificó este archivo y esta sesión no conoce esos cambios. ".repeat(6));
    idle(app, 20);
}

fn long_message_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let fits = in_view(ctx, "mensajes.ultimo")
        && crate::script::last_rect(ctx, "mensajes.ultimo").is_some_and(|r| r.height() > 30.0);
    check(c, "F-08: a 1366 × 768 un aviso largo ocupa varios renglones y se lee completo", fits);
    app.log.clear();
    app.prefs.context_tab = ContextTab::Breakdown;
}
