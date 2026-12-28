//! Pasos de M1.2.4 de la prueba de uso: listas de recursos, columnas, filtros, grupos y
//! familias, con ratón y teclado, sobre la obra de demostración.

use std::sync::Mutex;

use egui::{Key, Modifiers};
use neodapus_app::resource_list::{FamilyFilter, ListRow};
use neodapus_app::{ProjectStore, ViewId};
use neodapus_domain::{ResourceColumn as Col, ResourceKind, ResourceList};
use rust_decimal::Decimal;

use super::*;
use crate::state::ListPlace;

pub(super) const STEPS: [(&str, Setup, Setup); 59] = [
    ("u133_lista_orden_por_dos_columnas", sort_two, sort_two_check),
    ("u134_lista_filtro_por_columna", column_filter, column_filter_check),
    ("u135_lista_filtro_mal_escrito", wrong_filter, wrong_filter_check),
    ("u136_lista_buscar_y_quitar_filtros", quick_search, quick_search_check),
    ("u137_columnas_mostrar_ocultar", columns_show, columns_show_check),
    ("u138_columnas_mover_con_el_raton", columns_move, columns_move_check),
    ("u139_columnas_ancho_y_deshacer", columns_width, columns_width_check),
    ("u140_columnas_guardar_y_abrir", columns_saved, columns_saved_check),
    ("u141_agrupar_arrastrando_el_titulo", group_drag, group_drag_check),
    ("u142_agrupar_contraer", group_fold, group_fold_check),
    ("u143_familias_agregar", family_add, family_add_check),
    ("u144_familias_renombrar", family_rename, family_rename_check),
    ("u145_familias_arrastrar_un_recurso", family_drop, family_drop_check),
    ("u146_familias_cambiar_a_varios", family_many, family_many_check),
    ("u147_familias_fusionar", family_merge, family_merge_check),
    ("u148_familias_eliminar_y_deshacer", family_remove, family_remove_check),
    ("u149_copiar_en_la_misma_vista", copy_drag, copy_drag_check),
    ("u150_todos_editar_en_la_celda", edit_in_all, edit_in_all_check),
    ("u151_unidad_porcentual_en_la_celda", percent_cell, percent_cell_check),
    ("u152_buscador_palabras", search_words, search_words_check),
    ("u153_buscador_teclado_e_inactivos", search_keys, search_keys_check),
    ("u154_buscador_ir_a_varios", search_go, search_go_check),
    ("u155_copiar_con_encabezados", copy_out, copy_out_check),
    ("u156_pegar_vista_previa", paste_preview, paste_preview_check),
    ("u157_pegar_aplicar_y_deshacer", paste_apply, paste_apply_check),
    ("u158_pegar_en_todos_sin_naturaleza", paste_all, paste_all_check),
    ("u159_pegar_sin_clave", paste_costs, paste_costs_check),
    ("u160_unidad_sugerida", suggested_unit, suggested_unit_check),
    ("u161_pegado_guardar_y_abrir", paste_saved, paste_saved_check),
    ("u162_unidad_de_porcentual_a_ordinaria", percent_back, percent_back_check),
    ("u163_columnas_ajustar_y_restablecer", columns_fit, columns_fit_check),
    ("u164_lista_a_1366x768", small_list, small_list_check),
    ("u165_dos_grupos_a_1366x768", small_groups, small_groups_check),
    ("u166_columnas_a_1366x768", small_columns, small_columns_check),
    ("u167_familias_a_1366x768", small_families, small_families_check),
    ("u168_pegar_muchos_a_1366x768", small_paste, small_paste_check),
    ("u169_buscador_a_1366x768", small_search, small_search_check),
    ("u170_cinco_mil_recursos", many, many_check),
    ("u171_pegar_mil_renglones", paste_thousand, paste_thousand_check),
    ("u172_ficha_sin_familias", no_families, no_families_check),
    ("u173_pegar_con_un_renglon_vacio", paste_gap, paste_gap_check),
    ("u174_pegar_desde_la_celda_elegida", paste_anchor, paste_anchor_check),
    ("u175_pegar_encabezado_dudoso", paste_doubt, paste_doubt_check),
    ("u176_pegar_claves_que_son_numeros", paste_numbers, paste_numbers_check),
    ("u177_pegar_otra_moneda", paste_currency, paste_currency_check),
    ("u178_pegar_unidad_porcentual", paste_percent, paste_percent_check),
    ("u179_pegar_en_varios_elegidos", paste_chosen, paste_chosen_check),
    ("u180_copiar_y_pegar_en_otra_obra", paste_other, paste_other_check),
    ("u181_ordenar_textos_casi_iguales", sort_alike, sort_alike_check),
    ("u182_filtro_esta_entre", between, between_check),
    ("u183_familias_botones", family_buttons, family_buttons_check),
    ("u184_copiar_claves_de_treinta", copy_long, copy_long_check),
    ("u185_lo_que_oculta_el_filtro_no_se_toca", hidden_ones, hidden_ones_check),
    ("u186_pegar_costo_sin_moneda", paste_unnamed, paste_unnamed_check),
    ("u187_pegar_con_titulos_arriba", paste_titles, paste_titles_check),
    ("u188_pegar_columna_de_moneda", paste_mixed, paste_mixed_check),
    ("u189_pegar_sin_encabezado_y_con_clave", paste_headless, paste_headless_check),
    ("u190_pegar_titulo_no_reconocido", paste_stray, paste_stray_check),
    ("u191_pegar_claves_con_total_y_grupos", paste_totals, paste_totals_check),
];

const ALL: ListPlace = ListPlace::All;
const MATERIALS: ListPlace = ListPlace::Catalog(ResourceKind::Material);
const LIST: ResourceList = ResourceList::Kind(ResourceKind::Material);

/// Costo directo de la obra de demostración: nada de esta entrega lo mueve.
static COST: Mutex<Option<Decimal>> = Mutex::new(None);

fn same_cost(app: &NeoApp) -> bool {
    direct_cost(app).is_some() && direct_cost(app) == *COST.lock().expect("estado de la prueba")
}

fn lists_path() -> PathBuf {
    paths().0.join(ext("Listas"))
}

/// Claves a la vista, en su orden.
fn shown(app: &mut NeoApp, place: ListPlace) -> Vec<String> {
    let Some(s) = app.session.as_ref() else { return Vec::new() };
    let view = app.views.lists.get_mut(&place).map(|st| st.view(s, place.list())).unwrap_or_default();
    view.ids.iter().filter_map(|id| s.doc().catalog.resources.get(*id)).map(|r| r.code.clone()).collect()
}

fn codes(list: &[&str]) -> Vec<String> {
    list.iter().map(|x| x.to_string()).collect()
}

fn shift_click(app: &mut NeoApp, key: &str) {
    let modifiers = Modifiers::SHIFT;
    app.injected.push_back(Injected::Click { key: key.into(), tries: 120, seen: None, times: 1, modifiers });
    idle(app, 3);
}

pub(super) fn ctrl_click(app: &mut NeoApp, key: &str) {
    let modifiers = ctrl();
    app.injected.push_back(Injected::Click { key: key.into(), tries: 120, seen: None, times: 1, modifiers });
    idle(app, 3);
}

fn drag(app: &mut NeoApp, from: &str, to: &str) {
    idle(app, 5);
    app.injected.push_back(Injected::DragTo { from: from.into(), to: to.into() });
    idle(app, 8);
}

pub(super) fn undo_once(app: &mut NeoApp) {
    push(app, key(Key::Z, ctrl()));
    idle(app, 5);
}

fn columns_of(app: &NeoApp) -> Vec<neodapus_domain::ResourceColumnSpec> {
    app.session.as_ref().map(|s| s.doc().resource_columns.of(LIST)).unwrap_or_default()
}

fn visible(app: &NeoApp) -> Vec<Col> {
    columns_of(app).into_iter().filter(|c| c.visible).map(|c| c.column).collect()
}

fn width(app: &NeoApp, c: Col) -> Option<u16> {
    columns_of(app).into_iter().find(|x| x.column == c).and_then(|x| x.width)
}

fn family_of(app: &NeoApp, code: &str) -> String {
    let id = material(app, code).and_then(|r| r.family);
    app.session.as_ref().map(|s| s.doc().catalog.families.label(id)).unwrap_or_default()
}

fn family_named(app: &NeoApp, parent: Option<&str>, name: &str) -> bool {
    let Some(tree) = app.session.as_ref().map(|s| &s.doc().catalog.families) else { return false };
    let parent = match parent {
        Some(p) => match tree.find(None, p) {
            Some(id) => Some(id),
            None => return false,
        },
        None => None,
    };
    tree.find(parent, name).is_some()
}

// ------------------------------ 133 a 136. orden, filtros y búsqueda

fn sort_two(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    app.store.save(&lists_path(), &neodapus_app::demo::demo_document()).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(lists_path()));
    app.prefs.show_context = false;
    *COST.lock().expect("estado de la prueba") = direct_cost(app);
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    click(app, "encabezado.unidad");
    shift_click(app, "encabezado.costo_final");
    shift_click(app, "encabezado.costo_final");
}

fn sort_two_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let sort = app.views.list(MATERIALS).query.sort.clone();
    check(
        c,
        "Orden: clic y Mayús+clic ordenan por unidad y, dentro, por costo final de mayor a menor",
        sort == [(Col::Unit, true), (Col::FinalCost, false)],
    );
    let r = |app: &NeoApp, code: &str| {
        let r = material(app, code).expect("material");
        let cost = app.session.as_ref().and_then(|s| s.costs().get(r.id)?.final_cost.clone().ok()).map(|m| m.0);
        (r.unit.to_lowercase(), cost.map(|x| -x))
    };
    let rows: Vec<_> = shown(app, MATERIALS).iter().map(|x| r(app, x)).collect();
    check(c, "Orden: los nueve materiales salen en ese orden", rows.len() == 9 && rows.is_sorted());
}

fn column_filter(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "encabezado.clave");
    click(app, "lista.por_columna");
    click(app, "filtro.0.condicion");
    click(app, "filtro.0.condicion.Contains");
    type_field(app, "filtro.0.valor", "de");
    click(app, "filtro.agregar");
    click(app, "filtro.1.condicion");
    click(app, "filtro.1.condicion.StartsWith");
    type_field(app, "filtro.1.valor", "cable");
    click(app, "filtro.alguna");
    click(app, "filtro.aceptar");
}

fn column_filter_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let want: Vec<String> = {
        let all = &app.session.as_ref().expect("obra").doc().catalog.resources;
        let mut v: Vec<_> = all
            .of_kind(ResourceKind::Material)
            .filter(|r| {
                let d = r.description.to_lowercase();
                d.contains("de") || d.starts_with("cable")
            })
            .map(|r| r.code.clone())
            .collect();
        v.sort();
        v
    };
    let got = shown(app, MATERIALS);
    check(
        c,
        "Filtro por columna: dos condiciones unidas con «alguna» enseñan los que cumplen una u otra",
        got == want && got.len() < 9 && got.contains(&"MAT-007".to_string()),
    );
    check(c, "Filtro: la lista ofrece quitarlo", crate::script::was_drawn(ctx, "lista.quitar_filtros"));
}

fn wrong_filter(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "lista.quitar_filtros");
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::FilterResources(Some(Col::FinalCost)))));
    idle(app, 5);
    click(app, "filtro.0.condicion");
    click(app, "filtro.0.condicion.Between");
    type_field(app, "filtro.0.valor", "cien");
    type_field(app, "filtro.0.segundo", "500");
    click(app, "filtro.aceptar");
}

fn wrong_filter_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let d = app.dialogs.lists.filter.as_ref();
    check(
        c,
        "Filtro: un número mal escrito no se aplica y dice por qué",
        d.is_some_and(|d| d.error.is_some()) && shown(app, MATERIALS).len() == 9,
    );
    type_field(app, "filtro.0.valor", "14.20");
    click(app, "filtro.aceptar");
}

fn quick_search(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Filtro «está entre»: 14.20 y 500, con los extremos",
        shown(app, MATERIALS) == codes(&["MAT-002", "MAT-003", "MAT-005", "MAT-006", "MAT-008"]),
    );
    click(app, "lista.quitar_filtros");
    type_field(app, "lista.buscar", "electrico");
}

fn quick_search_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let got = shown(app, MATERIALS);
    let ok = !got.is_empty() && got.iter().all(|x| family_of(app, x) == "Eléctrico");
    check(c, "Buscar en la vista: «electrico», sin acento, encuentra la familia Eléctrico", ok);
    check(c, "Filtrar y ordenar no cambian la obra", !app.is_dirty() && same_cost(app));
    click(app, "lista.quitar_filtros");
}

// ------------------------------ 137 a 140. columnas (S-04)

fn columns_show(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "cinta.Columnas");
    click(app, "columnas.indice1.visible");
    click(app, "columnas.fecha.visible");
    click(app, "columnas.indice1.subir");
    click(app, "columnas.aceptar");
}

fn columns_show_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let v = visible(app);
    check(
        c,
        "Columnas: se muestra Índice 1, se oculta Fecha y el cambio va con la obra",
        v.contains(&Col::Index(1)) && !v.contains(&Col::Date) && app.is_dirty(),
    );
}

fn columns_move(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    drag(app, "encabezado.unidad", "encabezado.descripcion");
}

fn columns_move_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let v = visible(app);
    let at = |x| v.iter().position(|c| *c == x);
    check(
        c,
        "Columnas: arrastrar el título de Unidad sobre Descripción la pone antes",
        at(Col::Unit).is_some_and(|i| at(Col::Description) == Some(i + 1)),
    );
}

fn columns_width(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 5);
    app.injected.push_back(Injected::Drag { key: "borde.familia".into(), by: egui::vec2(40.0, 0.0) });
    idle(app, 8);
}

fn columns_width_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let w = width(app, Col::Family);
    let wide = w.is_some_and(|w| w.abs_diff(Col::Family.default_width() + 40) <= 2);
    let only = columns_of(app).iter().all(|x| x.width.is_none() || x.column == Col::Family);
    check(c, "Columnas: arrastrar el borde de Familia la hace 40 puntos más ancha, y solo a ella", wide && only);
    undo_once(app);
    app.injected.push_back(Injected::Call(|app, _| {
        note(width(app, Col::Family).is_none());
    }));
    push(app, key(Key::Y, ctrl()));
    idle(app, 5);
}

fn columns_saved(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Columnas: Ctrl+Z regresa el ancho y Ctrl+Y lo repone", noted() && width(app, Col::Family).is_some());
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn columns_saved_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let before = columns_of(app);
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(lists_path()));
    check(
        c,
        "Columnas: guardar, cerrar y abrir las conserva con su orden y su ancho",
        before == columns_of(app) && width(app, Col::Family).is_some() && !app.is_dirty(),
    );
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
}

static NOTED: Mutex<bool> = Mutex::new(false);

pub(super) fn note(ok: bool) {
    *NOTED.lock().expect("estado de la prueba") = ok;
}

pub(super) fn noted() -> bool {
    std::mem::take(&mut *NOTED.lock().expect("estado de la prueba"))
}

// ------------------------------ 141 y 142. agrupar (págs. 66 y 67)

fn group_drag(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    drag(app, "encabezado.familia", "agrupar.area");
}

fn group_drag_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let s = app.session.as_ref().expect("obra");
    let view = app.views.lists.get_mut(&MATERIALS).expect("lista").view(s, LIST);
    let groups: Vec<_> = view
        .rows
        .iter()
        .filter_map(|r| match r {
            ListRow::Group { label, count, .. } => Some((label.clone(), *count)),
            ListRow::Item(_) => None,
        })
        .collect();
    let total: usize = groups.iter().map(|(_, n)| n).sum();
    check(
        c,
        "Agrupar: arrastrar el título de Familia arma un grupo por familia, con sus nueve materiales",
        groups.iter().any(|(l, n)| l == "Eléctrico" && *n == 3) && total == 9 && view.ids.len() == 9,
    );
}

fn group_fold(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "lista.grupo.Eléctrico");
}

fn group_fold_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let got = shown(app, MATERIALS);
    check(
        c,
        "Agrupar: contraer un grupo esconde solo los suyos",
        got.len() == 6 && got.iter().all(|x| family_of(app, x) != "Eléctrico"),
    );
    click(app, "lista.grupo.Eléctrico");
    click(app, "grupo.familia.quitar");
}

// ------------------------------ 143 a 148. familias

fn family_add(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "cinta.Familias");
    click(app, "familias.agregar");
    type_field(app, "familias.nombre", "Eléctrico BT");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    click(app, "familias.agregar_sub");
    type_field(app, "familias.nombre", "Conductores");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn family_add_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Familias: se agrega una familia y una subfamilia dentro de ella",
        app.active_view() == Some(ViewId::Families) && family_named(app, Some("Eléctrico BT"), "Conductores"),
    );
}

fn family_rename(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    // El nombre de otra familia se rechaza; con uno libre cambia en sus recursos.
    click(app, "familias.rama.Eléctrico");
    click(app, "familias.renombrar");
    type_field(app, "familias.nombre", "eléctrico bt");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        note(app.views.families.error.is_some() && family_of(app, "MAT-007") == "Eléctrico");
    }));
    type_field(app, "familias.nombre", "Instalación eléctrica");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn family_rename_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Familias: un nombre repetido, aun con otras mayúsculas, se rechaza y dice por qué", noted());
    check(
        c,
        "Familias: renombrar cambia el nombre en todos sus recursos",
        family_of(app, "MAT-007") == "Instalación eléctrica" && family_of(app, "MAT-006") == "Instalación eléctrica",
    );
}

fn family_drop(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "familias.rama.Agregados");
    drag(app, "renglon.material.MAT-002", "familias.rama.Eléctrico BT.Conductores");
}

fn family_drop_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let moved = family_of(app, "MAT-002");
    check(
        c,
        "Familias: arrastrar un recurso a una subfamilia lo clasifica ahí",
        moved.starts_with("Eléctrico BT") && moved.ends_with("Conductores") && family_of(app, "MAT-003") == "Agregados",
    );
    undo_once(app);
}

fn family_many(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Familias: Ctrl+Z regresa la familia anterior", family_of(app, "MAT-002") == "Agregados");
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    click(app, "celda.MAT-001.Code");
    shift_click(app, "celda.MAT-003.Code");
    push(app, key(Key::F, Modifiers { shift: true, ..ctrl() }));
    idle(app, 5);
    click(app, "familia.familias.Eléctrico BT");
    click(app, "familia.subfamilias.Conductores");
    click(app, "familia.aceptar");
}

fn family_many_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let all = ["MAT-001", "MAT-002", "MAT-003"].iter().all(|x| family_of(app, x).ends_with("Conductores"));
    check(c, "Ctrl+Mayús+F cambia la familia de los tres seleccionados", all && !app.dialogs.lists.is_open());
}

fn family_merge(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Families));
    idle(app, 5);
    click(app, "familias.rama.Acero");
    click(app, "familias.fusionar");
    click(app, "familias.destino");
    click(app, "familias.destino.Acabados");
    click(app, "familias.mover.aceptar");
}

fn family_merge_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Familias: fusionar Acero con Acabados pasa su varilla y quita Acero",
        family_of(app, "MAT-004") == "Acabados" && !family_named(app, None, "Acero"),
    );
}

fn family_remove(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    remember(app);
    click(app, "familias.rama.Eléctrico BT");
    click(app, "familias.eliminar");
    click(app, "familias.mover.aceptar");
    app.injected.push_back(Injected::Call(|app, _| {
        let free =
            ["MAT-001", "MAT-002", "MAT-003"].iter().all(|x| material(app, x).is_some_and(|r| r.family.is_none()));
        note(free && !family_named(app, None, "Eléctrico BT") && app.views.lists.len() > 1);
    }));
    undo_once(app);
}

fn family_remove_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Familias: eliminar una con recursos los deja sin familia y no elimina ninguno", noted());
    check(c, "Familias: Ctrl+Z regresa la familia, su subfamilia y sus recursos", as_remembered(app));
    check(c, "Las familias no mueven el costo directo", same_cost(app));
    app.views.list(ListPlace::Families).query.family = FamilyFilter::All;
}

// ------------------------------ 149 a 151. copiar, editar en «Todos» y unidad porcentual

fn copy_drag(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    click(app, "celda.MAT-006.Code");
    drag(app, "celda.MAT-007.Code", "celda.MAT-003.Code");
}

fn copy_drag_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let of = |x: &str| material(app, x).map(|r| (r.description, r.unit, r.price));
    check(
        c,
        "S-01: soltar un material sobre otro de la misma vista lo copia con la clave que sigue",
        of("MAT-010").is_some() && of("MAT-010") == of("MAT-007"),
    );
    undo_once(app);
}

fn edit_in_all(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "S-01: Ctrl+Z quita la copia", material(app, "MAT-010").is_none());
    app.dispatch(ctx, Action::OpenView(ViewId::AllResources));
    idle(app, 5);
    click(app, "celda.MAT-007.Description");
    push(app, key(Key::F2, Modifiers::NONE));
    type_cell(app, "Cable calibre 12, en rollo");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn edit_in_all_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "«Todos los recursos» se edita en la celda", described(app, "MAT-007") == "Cable calibre 12, en rollo");
}

fn percent_cell(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    idle(app, 5);
    remember(app);
    click(app, "celda.MAT-005.Unit");
    push(app, key(Key::F2, Modifiers::NONE));
    type_cell(app, "%m");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| note(app.dialogs.resource.unit.is_some() && as_remembered(app))));
    click(app, "unidad.aceptar");
}

fn percent_cell_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "H-12: una unidad porcentual en la celda no quita el costo: ofrece la ficha", noted());
    let d = app.dialogs.resource.form.as_ref();
    check(c, "H-12: la ficha se abre con la unidad ya escrita", d.is_some_and(|d| d.form.unit == "%m"));
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 5);
    click(app, "ficha.descartar");
}

// ------------------------------ 152 a 154. buscador (págs. 61 a 65)

fn found(app: &NeoApp) -> Vec<String> {
    let (Some(d), Some(s)) = (app.dialogs.search.as_ref(), app.session.as_ref()) else { return Vec::new() };
    let r = &s.doc().catalog.resources;
    d.found.iter().filter_map(|h| r.get(h.id)).map(|r| r.code.clone()).collect()
}

fn search_words(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::AllResources));
    idle(app, 5);
    click(app, "cinta.En catálogos");
    idle(app, 5);
    push(app, [Some(Event::Text("concreto electricista".into())), None]);
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    note_midway(app, |app| app.dialogs.search.is_some() && found(app).is_empty());
    click(app, "buscador.alguna");
}

fn search_words_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Buscador: con todas las palabras no sale nada, porque ningún recurso las tiene juntas", midway());
    let got = found(app);
    check(
        c,
        "Buscador: con «al menos una» salen los que tienen cualquiera, de varias naturalezas",
        got.contains(&"MO-003".to_string()) && got.contains(&"MAT-005".to_string()) && got.len() > 2,
    );
    click(app, "buscador.todas");
}

fn search_keys(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    // Se desactiva uno por fuera del buscador, para pedirlo después.
    app.injected.push_back(Injected::Call(|app, _| {
        let id = material(app, "MAT-002").map(|r| r.id);
        let s = app.session.as_ref().expect("obra");
        let cmd = neodapus_app::resources::set_active(
            &s.doc().catalog,
            id.as_slice(),
            false,
            chrono::DateTime::from_timestamp(1_798_000_000, 0).expect("fecha"),
        );
        app.execute(cmd.expect("comando"));
    }));
    push(app, key(Key::Num2, Modifiers::ALT));
    idle(app, 3);
    push(app, key(Key::A, ctrl()));
    push(app, [Some(Event::Text("mat-00".into())), None]);
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    note_midway(app, |app| found(app).len() == 8 && !found(app).contains(&"MAT-002".into()));
    click(app, "buscador.inactivos");
    idle(app, 5);
    push(app, key(Key::ArrowDown, Modifiers::NONE));
    push(app, key(Key::Space, Modifiers::NONE));
    push(app, key(Key::ArrowDown, Modifiers::NONE));
    push(app, key(Key::Space, Modifiers::NONE));
    idle(app, 5);
}

fn search_keys_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Buscador: Alt+2 busca en la clave y sin pedirlo no salen los inactivos", midway());
    let d = app.dialogs.search.as_ref();
    let marked: Vec<String> = d
        .map(|d| d.marked.iter().filter_map(|h| app.session.as_ref()?.doc().catalog.resources.get(h.id)).collect())
        .map(|v: Vec<_>| v.iter().map(|r| r.code.clone()).collect())
        .unwrap_or_default();
    check(
        c,
        "Buscador: «Incluir inactivos» los suma; las flechas y Espacio marcan el segundo y el tercero",
        found(app).len() == 9 && marked == codes(&["MAT-002", "MAT-003"]),
    );
}

fn search_go(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 10);
}

fn search_go_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let selected: Vec<String> = app
        .selected_resources()
        .iter()
        .filter_map(|id| app.session.as_ref()?.doc().catalog.resources.get(*id))
        .map(|r| r.code.clone())
        .collect();
    check(
        c,
        "Buscador: Intro lleva a Materiales con los marcados seleccionados",
        app.dialogs.search.is_none() && app.active_view() == Some(MATERIALS.view()) && selected.len() == 2,
    );
    undo_once(app);
}

// ------------------------------ 155 a 159. copiar y pegar (pág. 60)

/// Un pegado como el de Excel: encabezados, comas en los importes y una celda vacía.
const PASTED: &str = "Clave\tDescripción\tUnidad\tCosto nacional\tFamilia\r\n\
MAT-001\t\t\t4,100.00\t\r\n\
MAT-002\tArena de río cribada\tm3\t$420.00\t\r\n\
MAT-200\t\"Tornillo de 1/4\"\" x 1\"\"\"\tpza\t2.35\tTornillería\r\n\
MAT-201\tSin unidad\t\t5\t\r\n\
MAT-200\tRepetida\tpza\t9\t\r\n";

/// Los mismos recursos, familias e historial. Un identificador ya usado no se repite, así
/// que el siguiente número libre sí puede ser otro.
fn same_catalog(app: &NeoApp) -> bool {
    let g = BEFORE.lock().expect("estado de la prueba");
    let (Some(a), Some(b)) = (g.as_ref(), app.session.as_ref().map(|s| s.doc())) else { return false };
    let (a, b) = (&a.catalog, &b.catalog);
    a.resources.all() == b.resources.all()
        && a.families.all() == b.families.all()
        && a.prices.all().collect::<Vec<_>>() == b.prices.all().collect::<Vec<_>>()
}

fn paste(app: &mut NeoApp, text: &str) {
    push(app, [Some(Event::Paste(text.into())), None]);
    idle(app, 8);
}

/// Lo que quedó en el portapapeles en este cuadro.
fn copied(ctx: &egui::Context) -> Option<String> {
    ctx.output(|o| {
        o.commands.iter().rev().find_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
    })
}

fn copy_out(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    click(app, "celda.MAT-001.Code");
    shift_click(app, "celda.MAT-009.Code");
}

fn copy_out_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    app.dispatch(ctx, Action::CopyWithHeaders);
    let text = copied(ctx).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let head: Vec<&str> = lines.first().map(|l| l.split('\t').collect()).unwrap_or_default();
    let catalog = app.session.as_ref().map(|s| s.doc().catalog.clone()).unwrap_or_default();
    let title = |c: &neodapus_domain::ResourceColumn| neodapus_app::resource_paste::heading(*c, &catalog);
    let names: Vec<String> = visible(app).iter().map(title).collect();
    check(
        c,
        "Copiar con encabezados: van las columnas de la vista en su orden, con su moneda, y los nueve renglones",
        head == names
            && text.contains("Costo nacional MXN\tCosto extranjero USD")
            && lines.len() == 10
            && text.contains("\t21800\t"),
    );
    app.paste_resources(&text);
}

fn paste_preview(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    note_midway(app, |app| app.dialogs.paste.as_ref().is_some_and(|d| d.plan.same() == 9 && d.plan.command.is_none()));
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| remember(app)));
    paste(app, PASTED);
}

fn paste_preview_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Pegar lo mismo que se copió: los nueve quedan «sin cambio»", midway());
    let p = app
        .dialogs
        .paste
        .as_ref()
        .map(|d| (d.plan.created(), d.plan.updated(), d.plan.same(), d.plan.rejected(), d.plan.missing.clone()));
    check(
        c,
        "Pegar desde Excel: la vista previa cuenta 1 nuevo, 1 con cambios, 1 sin cambio y 2 rechazados",
        p == Some((1, 1, 1, 2, codes(&["Tornillería"]))) && as_remembered(app),
    );
}

fn paste_apply(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "pegar.familias");
    click(app, "pegar.aceptar");
    idle(app, 5);
}

fn paste_apply_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let price = |x: &str| national(app, ResourceKind::Material, x);
    check(
        c,
        "Pegar: entra lo que decía la vista previa, con su familia nueva",
        price("MAT-001") == Some(dec!(4100))
            && price("MAT-200") == Some(dec!(2.35))
            && described(app, "MAT-200") == "Tornillo de 1/4\" x 1\""
            && family_of(app, "MAT-200") == "Tornillería"
            && material(app, "MAT-201").is_none(),
    );
    check(c, "Pegar: una celda vacía no borra", described(app, "MAT-001").starts_with("Cemento"));
    let said = app.log.items().iter().rev().take(4).filter(|m| m.text.contains("no entró")).count();
    check(c, "Pegar: Mensajes dice los dos renglones que no entraron y por qué", said == 2);
    undo_once(app);
}

fn paste_all(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Pegar: un solo Ctrl+Z regresa todo, también la familia", same_catalog(app));
    app.dispatch(ctx, Action::OpenView(ViewId::AllResources));
    idle(app, 5);
    paste(app, "MO-050\tAyudante general\tjor\t450\nMO-051\tSoldador\tjor\t800");
    // Hay una celda elegida de antes y el bloque no cabe desde ella: se pregunta (D-127).
    note_midway(app, blocked);
    click(app, "pegar.desde_clave");
    // Sin encabezado, 450 y 800 no dicen qué son: también se pregunta (D-132).
    note_midway(app, blocked);
    click(app, "pegar.moneda.3.nacional");
    note_midway(app, |app| {
        app.dialogs.paste.as_ref().is_some_and(|d| d.plan.rejected() == 2 && d.plan.command.is_none())
    });
    click(app, "pegar.naturaleza");
    click(app, "pegar.naturaleza.mano_obra");
}

fn paste_all_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Pegar en «Todos»: sin naturaleza no se aplica ningún renglón", midway());
    check(
        c,
        "Pegar en «Todos»: al elegirla ya se pueden pegar los dos",
        app.dialogs.paste.as_ref().is_some_and(|d| d.plan.created() == 2),
    );
    click(app, "pegar.cancelar");
}

fn paste_costs(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    click(app, "celda.MAT-004.National");
    paste(app, "22000\n15\n19.5");
    click(app, "pegar.aceptar");
    idle(app, 5);
}

fn paste_costs_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let all = ["MAT-004", "MAT-005", "MAT-006"].map(|x| national(app, ResourceKind::Material, x));
    check(
        c,
        "Pegar sin clave: tres costos van al elegido y a los dos que siguen",
        all == [Some(dec!(22000)), Some(dec!(15)), Some(dec!(19.5))],
    );
    let pasted = material(app, "MAT-004").and_then(|r| {
        let h = app.session.as_ref()?.doc().catalog.prices.of(r.id)?;
        Some(h.last()?.origin)
    });
    check(c, "Pegar: el historial dice «pegado»", pasted == Some(neodapus_domain::PriceChange::Pasted));
    check(c, "Pegar en catálogos no mueve el costo directo", same_cost(app));
}

// ------------------------------ 160. unidad habitual (H-19)

fn suggested_unit(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Labor)));
    idle(app, 5);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    note_midway(app, |app| app.dialogs.resource.form.as_ref().is_some_and(|d| d.form.unit.is_empty()));
    click(app, "ficha.unidad_sugerida");
}

fn suggested_unit_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "H-19: la unidad habitual solo se sugiere; el campo empieza vacío", midway());
    let d = app.dialogs.resource.form.as_ref();
    check(
        c,
        "H-19: al aceptarla queda «jor» y deja de sugerirse",
        d.is_some_and(|d| d.form.unit == "jor") && !crate::script::was_drawn(ctx, "ficha.unidad_sugerida"),
    );
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 5);
    click(app, "ficha.descartar");
}

// ------------------------------ 161 a 163. guardar, unidad al revés y ajustar columnas

fn paste_saved(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    paste(app, PASTED);
    click(app, "pegar.familias");
    click(app, "pegar.aceptar");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn paste_saved_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let saved = !app.is_dirty();
    remember(app);
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(lists_path()));
    check(
        c,
        "Pegar, guardar, cerrar y abrir: recursos, familias e historial vuelven iguales",
        saved && same_catalog(app) && family_of(app, "MAT-200") == "Tornillería",
    );
}

fn percent_back(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Tool)));
    idle(app, 5);
    click(app, "celda.HER-001.Unit");
    push(app, key(Key::F2, Modifiers::NONE));
    type_cell(app, "pza");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    click(app, "unidad.aceptar");
    idle(app, 5);
    tab(app, "Precio");
    type_field(app, "ficha.nacional", "85");
    click(app, "ficha.aceptar");
    idle(app, 5);
    note_midway(app, |app| {
        find(app, ResourceKind::Tool, "HER-001").is_some_and(|r| r.unit == "pza")
            && national(app, ResourceKind::Tool, "HER-001") == Some(dec!(85))
    });
    undo_once(app);
}

fn percent_back_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "H-12: de (%)mo a pza, la ficha pide el costo y guarda los dos datos juntos", midway());
    let r = find(app, ResourceKind::Tool, "HER-001");
    check(
        c,
        "H-12: Ctrl+Z regresa la unidad y la deja sin costo",
        r.is_some_and(|r| r.unit == "(%)mo" && r.price.is_none()),
    );
    check(c, "H-12: el costo directo no cambia", same_cost(app));
}

fn columns_fit(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    click(app, "cinta.Columnas");
    click(app, "columnas.ajustar");
    click(app, "columnas.aceptar");
    app.injected.push_back(Injected::Call(|app, _| {
        note(width(app, Col::Unit).is_some_and(|w| w < Col::NationalCost.default_width()));
    }));
    click(app, "cinta.Columnas");
    click(app, "columnas.restablecer");
    click(app, "columnas.aceptar");
}

fn columns_fit_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Columnas: «Ajustar al contenido» les pone un ancho a la medida", noted());
    let same = columns_of(app) == neodapus_domain::ResourceColumns::initial(LIST);
    check(c, "Columnas: «Restablecer» las deja como al principio", same);
}

// ------------------------------ 164 a 171. pantalla chica y 5 000 recursos

fn small_list(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    app.dispatch(ctx, Action::OpenView(ViewId::AllResources));
    idle(app, 20);
}

fn small_list_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let ok =
        fits(ctx, &["lista.buscar", "lista.por_columna", "agrupar.elegir", "lista.naturaleza", "encabezado.clave"]);
    check(c, "A 1366 × 768 la lista enseña su buscador, sus filtros y sus grupos", ok);
    check(c, "Nada de esto movió el costo directo", same_cost(app));
}

/// Los controles se ven completos en la ventana.
pub(super) fn fits(ctx: &egui::Context, keys: &[&str]) -> bool {
    let screen = ctx.content_rect();
    screen.width() <= 1366.0
        && screen.height() <= 768.0
        && keys.iter().all(|k| crate::script::last_rect(ctx, k).is_some_and(|r| screen.contains_rect(r)))
}

fn small_groups(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    use neodapus_app::resource_list::GroupBy;
    fn group(app: &mut NeoApp) -> Vec<GroupBy> {
        app.views.list(ALL).query.group.clone()
    }
    low_screen(ctx);
    idle(app, 20);
    app.injected.push_back(Injected::Call(|app, _| app.views.list(ALL).query.group.clear()));
    drag(app, "encabezado.naturaleza", "agrupar.area");
    drag(app, "encabezado.familia", "agrupar.area");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| note(group(app) == [GroupBy::Kind, GroupBy::Family])));
    drag(app, "grupo.familia", "grupo.naturaleza");
    idle(app, 5);
}

fn small_groups_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    use neodapus_app::resource_list::GroupBy;
    check(c, "Agrupar: dos títulos arrastrados arman grupos dentro de grupos", noted());
    let turned = app.views.list(ALL).query.group == [GroupBy::Family, GroupBy::Kind];
    check(c, "Agrupar: arrastrar uno sobre el otro cambia su orden", turned);
    let ok = fits(ctx, &["grupo.familia", "grupo.familia.quitar", "grupo.naturaleza", "grupo.naturaleza.quitar"]);
    check(c, "A 1366 × 768 los dos grupos y sus botones se ven completos", ok);
}

fn small_columns(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "grupo.familia.quitar");
    click(app, "grupo.naturaleza.quitar");
    low_screen(ctx);
    app.injected.push_back(Injected::Call(|app, _| note(app.views.list(ALL).query.group.is_empty())));
    idle(app, 20);
    click(app, "cinta.Columnas");
    idle(app, 5);
}

fn small_columns_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Agrupar: los dos grupos se quitan con su botón", noted());
    let ok = fits(ctx, &["columnas.restablecer", "columnas.ajustar", "columnas.aceptar", "columnas.cancelar"]);
    check(c, "A 1366 × 768 la ventana de columnas enseña todos sus botones", ok);
}

fn small_families(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "columnas.cancelar");
    low_screen(ctx);
    idle(app, 20);
    click(app, "cinta.Familias");
    idle(app, 5);
}

fn small_families_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let ok = fits(
        ctx,
        &[
            "familias.agregar",
            "familias.agregar_sub",
            "familias.renombrar",
            "familias.fusionar",
            "familias.eliminar",
            "encabezado.clave",
        ],
    );
    check(c, "A 1366 × 768 las familias y sus recursos caben juntos, con sus botones", ok);
}

fn small_paste(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    idle(app, 20);
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    let mut text = String::from("Clave\tDescripción\tUnidad\tCosto nacional\tFamilia\r\n");
    for i in 0..300 {
        text += &format!("P-{i:03}\tMaterial {i}\tpza\t{}\tFamilia {}\r\n", i + 1, i % 40);
    }
    paste(app, &text);
}

fn small_paste_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let counted = app.dialogs.paste.as_ref().is_some_and(|d| d.plan.created() == 300 && d.plan.missing.len() == 40);
    let ok = fits(ctx, &["pegar.cuenta", "pegar.encabezado", "pegar.familias", "pegar.aceptar", "pegar.cancelar"]);
    check(c, "A 1366 × 768 la vista previa de 300 renglones y 40 familias nuevas enseña sus botones", counted && ok);
}

fn small_search(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "pegar.cancelar");
    low_screen(ctx);
    idle(app, 20);
    click(app, "cinta.En catálogos");
    idle(app, 5);
}

fn small_search_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let ok = fits(ctx, &["buscador.texto", "buscador.buscar", "buscador.naturaleza", "buscador.ir", "buscador.cerrar"]);
    check(c, "A 1366 × 768 el buscador enseña sus opciones y sus botones", ok);
}

fn many(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "buscador.cerrar");
    let mut doc = neodapus_app::demo::demo_document();
    let costing = neodapus_calc::costing(doc.info.rounding.strategy);
    for i in 0..5000 {
        let uid = format!("00000000-0000-4000-9000-{i:012x}");
        let mut r = neodapus_domain::Resource::new(
            uid,
            ResourceKind::Material,
            format!("Z-{i:04}"),
            format!("Material número {}", (i * 7919) % 5000),
            "pza",
        );
        r.price = Some(neodapus_domain::CapturedPrice {
            national: Some(neodapus_domain::Money(Decimal::from(i % 977))),
            foreign: None,
            date: chrono::NaiveDate::from_ymd_opt(2026, 12, 1).expect("fecha"),
        });
        doc.catalog.create_resource(r, chrono::Utc::now(), costing).expect("material");
    }
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let path = paths().0.join(ext("Muchos"));
    app.store.save(&path, &doc).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(path));
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 30);
    app.injected.push_back(Injected::Call(|app, _| {
        // Treinta cuadros después sigue siendo la misma lista.
        note(app.views.list(MATERIALS).builds == 1);
    }));
    type_field(app, "lista.buscar", "número 4999");
    click(app, "encabezado.costo_final");
    idle(app, 20);
}

fn many_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Con 5 000 materiales la lista se calcula una vez y no en cada cuadro", noted());
    let builds = app.views.list(MATERIALS).builds;
    let one = shown(app, MATERIALS).len() == 2;
    check(c, "Buscar y ordenar la vuelven a calcular solo cuando cambian", one && builds <= 4);
}

static STARTED: Mutex<Option<std::time::Instant>> = Mutex::new(None);

fn paste_thousand(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "lista.quitar_filtros");
    let mut text = String::from("Clave\tDescripción\tUnidad\tCosto nacional\n");
    for i in 0..1000 {
        // La mitad ya existe y cambia de costo; la otra mitad es nueva.
        let code = if i % 2 == 0 { format!("Z-{i:04}") } else { format!("P-{i:04}") };
        text += &format!("{code}\tPegado {i}\tpza\t{i}.75\n");
    }
    remember(app);
    app.injected.push_back(Injected::Call(|_, _| {
        *STARTED.lock().expect("estado de la prueba") = Some(std::time::Instant::now());
    }));
    paste(app, &text);
    click(app, "pegar.aceptar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        let took = STARTED.lock().expect("estado de la prueba").expect("empezó").elapsed();
        tracing::info!("mil renglones pegados sobre cinco mil: {} ms", took.as_millis());
        let kind = ResourceKind::Material;
        let total = app.session.as_ref().map_or(0, |s| s.doc().catalog.resources.count_of(kind));
        note(total == 5009 + 500 && national(app, kind, "Z-0998") == Some(dec!(998.75)));
    }));
    undo_once(app);
}

fn paste_thousand_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Pegar 1 000 renglones: 500 nuevos y 500 con cambios, contados", noted());
    check(c, "Pegar 1 000 renglones es un solo cambio: un Ctrl+Z los regresa", same_catalog(app));
}

fn no_families(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let path = paths().0.join(ext("Sin familias"));
    app.store.save(&path, &neodapus_app::ProjectDocument::default()).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(path));
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 10);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
}

fn no_families_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let ok = app.dialogs.resource.form.is_some() && crate::script::was_drawn(ctx, "ficha.sin_familias");
    check(c, "H-16: sin familias en la obra, la ficha dice cómo agregar la primera", ok);
    push(app, key(Key::Escape, Modifiers::NONE));
}

// ------------------------------ 173 a 184. auditoría de M1.2.4 (D-127)

/// La obra de demostración, recién abierta en Materiales.
fn fresh(app: &mut NeoApp, ctx: &egui::Context, name: &str) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let path = paths().0.join(ext(name));
    app.store.save(&path, &neodapus_app::demo::demo_document()).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(path));
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 10);
}

/// A qué recurso va cada renglón, según la vista previa.
fn going(app: &NeoApp) -> Vec<String> {
    let rows = app.dialogs.paste.as_ref().map(|d| d.plan.rows.clone()).unwrap_or_default();
    rows.iter().map(|r| r.target.split(" · ").next().unwrap_or("").to_string()).collect()
}

fn blocked(app: &NeoApp) -> bool {
    app.dialogs.paste.as_ref().is_some_and(|d| d.setup.check().is_err() && d.plan.command.is_none())
}

fn paste_gap(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "ficha.descartar");
    fresh(app, ctx, "Auditoría");
    app.injected.push_back(Injected::Call(|app, _| remember(app)));
    click(app, "celda.MAT-003.National");
    paste(app, "10.00\r\n\r\n30.00\r\n");
}

fn paste_gap_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let drawn = [1, 2, 3].iter().all(|i| crate::script::was_drawn(ctx, &format!("pegar.recurso.{i}")));
    check(
        c,
        "P-01 y V-01: la vista previa dice a qué recurso va cada renglón, y el vacío guarda su lugar",
        drawn && going(app) == codes(&["MAT-003", "MAT-004", "MAT-005"]),
    );
    click(app, "pegar.aceptar");
    idle(app, 5);
}

fn costs_of(app: &NeoApp, list: &[&str]) -> Vec<Option<Decimal>> {
    list.iter().map(|x| national(app, ResourceKind::Material, x)).collect()
}

fn paste_anchor(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let got = costs_of(app, &["MAT-003", "MAT-004", "MAT-005"]);
    check(
        c,
        "P-01: 30.00 llega a MAT-005 y MAT-004 no cambia",
        got == [Some(dec!(10)), Some(dec!(21800)), Some(dec!(30))],
    );
    undo_once(app);
    app.injected.push_back(Injected::Call(|app, _| note(same_catalog(app))));
    click(app, "celda.MAT-003.Description");
    paste(app, "Grava nueva\tton\nVarilla nueva\tkg");
    click(app, "pegar.aceptar");
    idle(app, 5);
}

fn paste_anchor_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "P-01: Ctrl+Z regresa recursos e historial iguales", noted());
    let unit = |x: &str| material(app, x).map(|r| r.unit).unwrap_or_default();
    check(
        c,
        "P-04: dos columnas sobre Descripción van a Descripción y Unidad",
        described(app, "MAT-003") == "Grava nueva" && unit("MAT-003") == "ton" && unit("MAT-004") == "kg",
    );
    undo_once(app);
}

fn paste_doubt(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "celda.MAT-003.Description");
    paste(app, "Unidad\nTubo");
    note_midway(app, |app| app.dialogs.paste.is_some() && blocked(app));
    click(app, "pegar.aceptar");
    note_midway(app, |app| app.dialogs.paste.is_some() && same_catalog(app));
    click(app, "pegar.son_datos");
}

fn paste_doubt_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "P-06: un encabezado dudoso se pregunta y no deja pegar hasta contestar", midway());
    let updated = app.dialogs.paste.as_ref().map(|d| (d.plan.updated(), d.setup.header()));
    check(c, "P-06: «son datos» conserva el primer renglón", updated == Some((2, false)));
    click(app, "pegar.cancelar");
}

fn paste_numbers(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "celda.MAT-003.National");
    paste(app, "1001\tCemento gris\tsaco\t250\n1002\tArena\tm3\t380");
}

fn paste_numbers_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let asked =
        crate::script::was_drawn(ctx, "pegar.desde_clave") && crate::script::was_drawn(ctx, "pegar.desde_celda");
    check(c, "P-05: claves que son números sobre un costo: se pregunta y no se puede pegar", asked && blocked(app));
    click(app, "pegar.cancelar");
}

fn paste_currency(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    paste(app, "Clave\tCosto EUR\nMAT-003\t7");
    note_midway(app, blocked);
    // Aunque se elija a mano, un importe en euros no entra como pesos.
    click(app, "pegar.columna.1");
    click(app, "pegar.columna.1.Costo nacional");
}

fn paste_currency_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "P-02: «Costo EUR» no es de la obra y no deja pegar", midway());
    let why = app.dialogs.paste.as_ref().and_then(|d| d.setup.check().err()).unwrap_or_default();
    let chosen = app.dialogs.paste.as_ref().and_then(|d| d.setup.columns.get(1).copied());
    let national = Some(neodapus_app::resource_paste::Target::Cell(neodapus_app::resources::CellField::National));
    let said = crate::script::was_drawn(ctx, "pegar.motivo") && why.contains("EUR") && chosen == national;
    check(c, "P-02: elegir «Costo nacional» a mano tampoco lo cambia de moneda, y dice por qué", said && blocked(app));
    click(app, "pegar.cancelar");
}

fn paste_percent(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    paste(app, "Clave\tUnidad\nMAT-003\t(%)mo");
    note_midway(app, |app| app.dialogs.paste.as_ref().is_some_and(|d| d.plan.losing_cost() == 1));
    click(app, "pegar.cancelar");
    note_midway(app, |app| app.dialogs.paste.is_none() && same_catalog(app));
    paste(app, "Clave\tUnidad\nMAT-003\t(%)mo");
}

fn paste_percent_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let warned = crate::script::was_drawn(ctx, "pegar.pierden_costo");
    check(
        c,
        "H-12 al pegar: la vista previa avisa que se quita el costo, y cancelar no cambia nada",
        midway() && warned,
    );
    click(app, "pegar.aceptar");
    idle(app, 5);
}

fn paste_chosen(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let r = material(app, "MAT-003");
    let last = r.as_ref().and_then(|r| {
        let h = app.session.as_ref()?.doc().catalog.prices.of(r.id)?;
        Some((h.last()?.price.is_none(), h.last()?.previous?.national.map(|m| m.0)))
    });
    check(
        c,
        "H-12 al pegar: queda sin costo y el historial guarda el que tenía",
        r.is_some_and(|r| r.price.is_none() && r.unit == "(%)mo") && last == Some((true, Some(dec!(465)))),
    );
    undo_once(app);
    app.injected.push_back(Injected::Call(|app, _| note(same_catalog(app))));
    click(app, "celda.MAT-002.National");
    ctrl_click(app, "celda.MAT-005.National");
    paste(app, "20\n50\n60");
}

fn paste_chosen_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "H-12 al pegar: Ctrl+Z regresa el costo y su historial", noted());
    let rejected = app.dialogs.paste.as_ref().map(|d| d.plan.rejected());
    check(
        c,
        "Con dos recursos elegidos van a esos dos y lo que sobra se rechaza",
        going(app) == codes(&["MAT-002", "MAT-005", ""]) && rejected == Some(1),
    );
    click(app, "pegar.cancelar");
}

fn paste_other(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "celda.MAT-009.Code");
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Copy)));
    idle(app, 5);
    let _ = ctx;
}

fn paste_other_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let text = app.copied.as_ref().map(|c| c.text.clone()).unwrap_or_default();
    app.dispatch(ctx, Action::CloseProject);
    let mut doc = neodapus_app::demo::demo_document();
    let id = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-009").expect("MAT-009");
    doc.catalog.remove_resource(id).expect("sin usos");
    doc.catalog.currencies.foreign = Some(neodapus_domain::Currency::described("EUR", dec!(0.045)));
    let path = paths().0.join(ext("Con euros"));
    app.store.save(&path, &doc).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(path));
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    app.paste_resources(&text);
    let why = app.dialogs.paste.as_ref().and_then(|d| d.setup.check().err()).unwrap_or_default();
    check(
        c,
        "P-03: 42 dólares copiados sin encabezados no entran como euros en otra obra",
        text.contains("42") && why.contains("USD") && why.contains("EUR"),
    );
    app.dialogs.paste = None;
}

fn sort_alike(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    fresh(app, ctx, "Textos parecidos");
    let names = ["Tubo 1", "tubo 1", "Tubo 01", "tubo 01"];
    let mut text = String::from("Clave\tDescripción\tUnidad\tCosto MXN\n");
    for i in 0..200usize {
        text += &format!("T-{i:03}\t{}\tpza\t{i}\n", names[(i * 7919 + i / 3) % 4]);
    }
    paste(app, &text);
    click(app, "pegar.aceptar");
    idle(app, 5);
    click(app, "encabezado.descripcion");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| note(shown(app, MATERIALS).len() == 209)));
    click(app, "encabezado.descripcion");
    idle(app, 5);
}

fn sort_alike_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let all = shown(app, MATERIALS).len() == 209;
    check(c, "P-15: ordenar 200 textos casi iguales no cierra el programa y enseña todos", noted() && all);
}

fn between(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let mut f = crate::dialogs::lists::new_filter(&Default::default(), Col::NationalCost);
    f.op = neodapus_app::filters::FilterOp::Between;
    app.dialogs.lists.filter = Some(crate::dialogs::lists::FilterDraft {
        of: crate::dialogs::lists::FilterOf::List(MATERIALS),
        rows: vec![f],
        any: false,
        error: None,
    });
    idle(app, 5);
    let _ = ctx;
}

fn between_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let right = |k: &str| crate::script::last_rect(ctx, k).map(|r| r.right());
    let bottom = |k: &str| crate::script::last_rect(ctx, k).map(|r| r.bottom());
    let wide = crate::script::last_rect(ctx, "filtro.0.segundo").is_some_and(|r| r.width() >= 90.0);
    let whole = wide && right("filtro.0.segundo").zip(right("filtro.aceptar")).is_some_and(|(a, b)| a < b);
    check(c, "V-02: el segundo valor de «está entre» se ve completo", whole);
    let above = bottom("filtro.quitar").zip(bottom("filtro.aceptar")).is_some_and(|(a, b)| a < b);
    check(c, "V-03: «Quitar todas» va junto a «Agregar condición»", above);
    click(app, "filtro.cancelar");
}

fn family_buttons(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Families));
    idle(app, 10);
}

fn family_buttons_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let y: Vec<Option<i32>> = ["renombrar", "fusionar", "eliminar"]
        .iter()
        .map(|k| crate::script::last_rect(ctx, &format!("familias.{k}")).map(|r| r.top() as i32))
        .collect();
    check(
        c,
        "V-05: Renombrar, Fusionar y Eliminar van en el mismo renglón",
        y[0].is_some() && y[0] == y[1] && y[1] == y[2],
    );
}

fn copy_long(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    let mut text = String::from("Clave\tDescripción\tUnidad\tCosto MXN\n");
    for i in 88..100 {
        text += &format!("TUBO-CONDUIT-PG-GALVANIZADO-{i}\tTubo {i}\tm\t1\n");
    }
    paste(app, &text);
    click(app, "pegar.aceptar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        let c = &app.session.as_ref().expect("obra").doc().catalog;
        let long = |r: &&neodapus_domain::Resource| r.code.starts_with("TUBO-CONDUIT");
        let ids: Vec<_> = c.resources.all().iter().filter(long).map(|r| r.id).collect();
        let total = c.resources.len();
        app.copy_resources_here(&ids);
        note(app.session.as_ref().is_some_and(|s| s.doc().catalog.resources.len() == total + 12));
    }));
    idle(app, 5);
}

fn copy_long_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "P-16: copiar doce claves de treinta letras termina y no cierra el programa", noted());
    app.dispatch(ctx, Action::Save);
}

/// Cinco elegidos y un filtro que solo deja ver uno de ellos y otro que no lo está.
fn hidden_ones(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    fresh(app, ctx, "Ocultos");
    click(app, "celda.MAT-001.Code");
    shift_click(app, "celda.MAT-005.Code");
    app.injected.push_back(Injected::Call(|app, _| {
        let of = |code: &str| {
            let mut f = crate::dialogs::lists::new_filter(&Default::default(), Col::Code);
            (f.op, f.value) = (neodapus_app::filters::FilterOp::Equals, code.into());
            f
        };
        let st = app.views.lists.get_mut(&MATERIALS).expect("lista abierta");
        (st.query.filters, st.query.any) = (vec![of("MAT-004"), of("MAT-006")], true);
        note(st.selection.len() == 5);
    }));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let five = noted();
        app.dispatch(ctx, Action::Copy);
        let text = app.copied.as_ref().map(|c| c.text.clone()).unwrap_or_default();
        let copied = text.lines().count() == 1 && text.contains("MAT-004");
        app.dispatch(ctx, Action::ChangeFamily);
        let family = app.dialogs.lists.family.take().is_some_and(|d| d.ids.len() == 1);
        app.dispatch(ctx, Action::RemoveResources);
        let removal = app.dialogs.resource.removal.take().is_some_and(|d| d.ids.len() == 1);
        note(five && copied && family && removal);
    }));
    drag(app, "renglon.material.MAT-004", "renglon.material.MAT-006");
    idle(app, 5);
}

fn hidden_ones_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let catalog = app.session.as_ref().map(|s| s.doc().catalog.clone());
    let one = catalog.is_some_and(|c| c.resources.of_kind(ResourceKind::Material).count() == 10);
    check(
        c,
        "Copiar, cambiar de familia, eliminar y arrastrar solo toman lo que se ve, no lo que oculta el filtro",
        noted() && one,
    );
    app.dispatch(ctx, Action::Save);
}

fn paste_unnamed(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    fresh(app, ctx, "Sin moneda");
    paste(app, "Clave\tCosto\nMAT-003\t7");
    note_midway(app, |app| {
        blocked(app) && app.dialogs.paste.as_ref().is_some_and(|d| d.setup.check().unwrap_err().contains("moneda"))
    });
    // Con Intro tampoco se aplica: falta elegir.
    push(app, key(Key::Enter, Modifiers::NONE));
    app.injected.push_back(Injected::Call(|app, _| note(app.dialogs.paste.is_some())));
    click(app, "pegar.moneda.1.extranjero");
    click(app, "pegar.aceptar");
    idle(app, 5);
}

fn paste_unnamed_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "D-131: «Costo» sin moneda no deja pegar hasta elegirla, tampoco con Intro", midway() && noted());
    let price = material(app, "MAT-003").and_then(|r| r.price);
    let right =
        price.is_some_and(|p| p.foreign.map(|m| m.0) == Some(dec!(7)) && p.national.map(|m| m.0) == Some(dec!(465)));
    check(c, "D-131: al elegir la extranjera, los 7 van a ese costo y el nacional no cambia", right);
    app.dispatch(ctx, Action::Save);
}

// ------------------------------ 187 a 190. verificación de 6356476 (D-132)

fn both(app: &NeoApp, code: &str) -> (Option<Decimal>, Option<Decimal>) {
    let p = material(app, code).and_then(|r| r.price);
    (p.and_then(|p| p.national).map(|m| m.0), p.and_then(|p| p.foreign).map(|m| m.0))
}

fn paste_titles(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    fresh(app, ctx, "Con títulos");
    app.injected.push_back(Injected::Call(|app, _| remember(app)));
    // El título dice dólares y la columna es la nacional: se pregunta.
    paste(app, "PRECIOS EN USD\nClave\tCosto nacional\nMAT-003\t45");
    note_midway(app, blocked);
    click(app, "pegar.cancelar");
    paste(app, "LISTA DE PRECIOS 2026\n\nClave\tDescripción\tUnidad\tCosto\n\t\t\tUSD\nMAT-003\t\t\t45");
    note_midway(app, |app| going(app) == codes(&["MAT-003"]) && same_catalog(app));
    click(app, "pegar.aceptar");
    idle(app, 5);
}

fn paste_titles_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "R-01: un título en dólares sobre el costo nacional no deja pegar; los títulos no se pegan", midway());
    let right = both(app, "MAT-003") == (Some(dec!(465)), Some(dec!(45)));
    check(c, "R-01: con el encabezado en dos renglones, 45 dólares van al costo extranjero", right);
    undo_once(app);
}

fn paste_mixed(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    paste(app, "Clave\tCosto\tMoneda\nMAT-003\t45\tUSD\nMAT-004\t22000\tMXN");
    note_midway(app, blocked);
    click(app, "pegar.moneda.1.nacional");
}

fn paste_mixed_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "R-01: con una columna «Moneda» no se pega hasta decir qué costo es", midway());
    let counts = app.dialogs.paste.as_ref().map(|d| (d.plan.updated(), d.plan.rejected()));
    check(c, "R-01: el renglón en USD no entra al costo nacional, y dice por qué", counts == Some((1, 1)));
    click(app, "pegar.cancelar");
}

fn paste_headless(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, _| remember(app)));
    click(app, "celda.MAT-003.National");
    paste(app, "MAT-004\t10\nMAT-003\t20");
    note_midway(app, |app| blocked(app) && same_catalog(app));
    click(app, "pegar.cancelar");
    paste(app, "MAT-003\tGrava\tm3\t12.5\t480");
    note_midway(app, |app| blocked(app) && same_catalog(app));
    click(app, "pegar.moneda.3.no_usar");
    click(app, "pegar.moneda.4.nacional");
}

fn paste_headless_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "R-02: con clave y sin encabezado, los números no se acomodan solos", midway());
    let ready = app.dialogs.paste.as_ref().is_some_and(|d| d.setup.check().is_ok() && d.plan.updated() == 1);
    check(c, "R-02: dicho que 12.5 no se usa y 480 es el nacional, ya se puede pegar", ready);
    click(app, "pegar.aceptar");
    idle(app, 5);
}

fn paste_stray(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let right = both(app, "MAT-003") == (Some(dec!(480)), None) && both(app, "MAT-004").0 == Some(dec!(21800));
    check(c, "R-02: 480 queda en el costo nacional de MAT-003, y nada más cambia de precio", right);
    undo_once(app);
    click(app, "celda.MAT-003.National");
    paste(app, "VALOR DE LISTA\n45\n46");
    note_midway(app, blocked);
    click(app, "pegar.son_encabezados");
    note_midway(app, blocked);
    click(app, "pegar.moneda.0.nacional");
}

fn paste_stray_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "R-03: un título que no se reconoce se pregunta y no deja pegar", midway());
    let right = going(app) == codes(&["MAT-003", "MAT-004"]);
    check(c, "R-03: el título no ocupa el lugar de MAT-003: 45 va a él y 46 al que sigue", right);
    click(app, "pegar.aceptar");
    idle(app, 5);
    app.dispatch(ctx, Action::Save);
}

fn paste_totals(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, _| remember(app)));
    // Claves de la obra y un total: desde una celda de texto se pregunta qué es la primera columna.
    click(app, "celda.MAT-003.Unit");
    paste(app, "MAT-005\t10\nMAT-006\t20\nTOTAL GENERAL\t30");
    note_midway(app, |app| blocked(app) && same_catalog(app));
    click(app, "pegar.cancelar");
    // Un grupo en medio ocuparía el lugar de un recurso.
    click(app, "celda.MAT-003.Unit");
    paste(app, "Unidad\tCosto MXN\nton\t51\nACEROS\t\nkg\t52");
    note_midway(app, |app| blocked(app) && same_catalog(app));
    click(app, "pegar.raro.3.saltar");
}

fn paste_totals_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "R-06: claves con un total, o un grupo entre los datos, no se pegan sin preguntar", midway());
    let plan = app.dialogs.paste.as_ref().map(|d| (d.setup.check().is_ok(), d.plan.skipped(), d.plan.updated()));
    check(c, "R-06: dicho que el grupo se salta, los dos datos van a los dos recursos", plan == Some((true, 1, 2)));
    app.dialogs.paste = None;
}
