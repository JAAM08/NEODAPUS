//! Pasos de M1.2.7 de la prueba de uso: «Matrices donde se usa» y «Depurar catálogo», con
//! ratón y teclado.

use egui::Key;
use neodapus_app::ViewId;
use neodapus_app::usage::{ResourceUse, SimulatedUsage, UseSite};
use neodapus_domain::{Money, NodeId, Quantity, Resource, ResourceId, ResourceStatus, VersionId};

use super::lists::{fits, undo_once};
use super::merges::{LIST, cables, id, untouched};
use super::search::{M, press, put};
use super::*;
use crate::dialogs::purge::Tab;

pub(super) const STEPS: [(&str, Setup, Setup); 9] = [
    ("u286_donde_se_usa_sin_usos", unused, unused_check),
    ("u287_donde_se_usa_con_usos", used, used_check),
    ("u288_donde_se_usa_subir_y_bajar", up, up_check),
    ("u297_donde_se_usa_a_1366x768", low, low_check),
    ("u298_donde_se_usa_a_960x600", lower, lower_check),
    ("u289_depurar_empieza_vacio", empty, empty_check),
    ("u290_depurar_confirmar", confirm, confirm_check),
    ("u291_depurar_y_deshacer", purge, purge_check),
    ("u292_depurar_a_960x600", small, small_check),
];

/// La obra de los cables, con el panel de usos abierto.
fn unused(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    app.injected.push_back(Injected::Call(cables));
    idle(app, 8);
    app.injected.push_back(Injected::Call(|app, ctx| {
        if !app.views.usage_panel {
            app.dispatch(ctx, Action::ToggleUsagePanel);
        }
    }));
    click(app, "celda.CAB-D.Code");
    idle(app, 5);
}

fn unused_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let drawn = |k| crate::script::was_drawn(ctx, k);
    check(c, "Donde se usa: sin usos lo dice, y dice lo que sí hay del recurso", {
        drawn("usos.ninguno") && drawn("usos.tiene") && !drawn("usos.renglon.0")
    });
}

/// CAB-D está en la matriz MZ-1, ésta en MZ-2, y CAB-D también en un concepto y una versión.
fn used(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, _| {
        let s = app.session.as_mut().expect("obra");
        let mut matrices = Vec::new();
        for code in ["MZ-1", "MZ-2"] {
            let uid = neodapus_app::ids::new_uid();
            put(s, Resource::new(uid, ResourceKind::Matrix, code, format!("Matriz {code}"), "pza"));
            matrices.push(s.doc().catalog.resources.find_code(ResourceKind::Matrix, code).expect("matriz"));
        }
        let cable = s.doc().catalog.resources.find_code(M, "CAB-D").expect("cable");
        let inside = |matrix: ResourceId, quantity| ResourceUse {
            quantity: Some(Quantity(quantity)),
            yield_: Some(dec!(8)),
            amount: Some(Money(dec!(1182.469120))),
            ..ResourceUse::at(UseSite::MatrixComponent { matrix })
        };
        let uses = vec![
            ResourceUse::at(UseSite::Version { version: VersionId(1) }),
            ResourceUse::at(UseSite::ConceptMatrix { node: NodeId(77) }),
            inside(matrices[0], dec!(20)),
        ];
        s.set_usage(std::sync::Arc::new(SimulatedUsage(
            [(cable, uses), (matrices[0], vec![inside(matrices[1], dec!(3))])].into(),
        )));
    }));
    idle(app, 5);
    click(app, "usos.renglon.1");
    idle(app, 5);
}

fn used_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let drawn = |k| crate::script::was_drawn(ctx, k);
    check(c, "Donde se usa (simulado): lista la matriz, el concepto y la versión", {
        drawn("usos.renglon.2") && !drawn("usos.ninguno")
    });
    let matrix = matches!(app.views.where_used.active, Some(UseSite::MatrixComponent { .. }));
    check(c, "Donde se usa (simulado): primero lo de la obra y al final la versión", matrix);
}

fn subject(app: &NeoApp) -> Option<String> {
    let id = app.views.where_used.subject()?;
    app.session.as_ref()?.doc().catalog.resources.get(id).map(|r| r.code.clone())
}

fn up(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "usos.subir");
    note_midway(app, |app| subject(app).as_deref() == Some("MZ-1"));
    click(app, "usos.renglon.0");
    click(app, "usos.subir");
    note_midway(app, |app| subject(app).as_deref() == Some("MZ-2") && app.views.where_used.path.len() == 2);
    drawn_midway!(app, "usos.ninguno");
    click(app, "usos.bajar");
    note_midway(app, |app| subject(app).as_deref() == Some("MZ-1"));
    click(app, "usos.bajar");
    note_midway(app, |app| subject(app).as_deref() == Some("CAB-D") && app.views.where_used.active.is_some());
    click(app, "usos.subir");
    // Elegir otro en la lista empieza de nuevo.
    click(app, "celda.CAB12.Code");
    note_midway(app, |app| subject(app).as_deref() == Some("CAB12") && app.views.where_used.path.is_empty());
    click(app, "celda.CAB-D.Code");
    // Con pausa: si no, para la ventana serían tres clics seguidos.
    idle(app, 20);
    double_click(app, "usos.renglon.1");
    idle(app, 5);
}

fn up_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Donde se usa (simulado): se sube a la matriz que la contiene y se baja de regreso", midway());
    check(c, "Donde se usa (simulado): con doble clic se llega a la matriz en su catálogo", {
        app.active_view() == Some(ViewId::Catalog(ResourceKind::Matrix))
    });
}

/// Con el panel de abajo abierto, en una pantalla chica.
fn low(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_at(app, ctx, 1366.0, 768.0);
}

/// En la ventana más chica no caben las dos: se recorren juntas con la rueda del ratón.
fn lower(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_at(app, ctx, 960.0, 600.0);
    app.injected.push_back(Injected::Call(|_, ctx| {
        MIDWAY.lock().expect("estado de la prueba").push(unseen(ctx, &["celda.CAB-D.Code"]).is_empty());
    }));
    app.injected.push_back(Injected::Call(|app, ctx| wheel(app, ctx, "lista.cuenta", egui::vec2(0.0, -400.0))));
    idle(app, 40);
    // Tampoco cabe todo el ancho: se llega a la última columna.
    app.injected.push_back(Injected::Call(|app, ctx| {
        MIDWAY.lock().expect("estado de la prueba").push(unseen(ctx, &USES).is_empty() && !last_columns(ctx));
        wheel(app, ctx, "usos.columna.2", egui::vec2(-900.0, 0.0));
    }));
    idle(app, 40);
}

/// Mueve la rueda con el ratón sobre un control.
pub fn wheel(app: &mut NeoApp, ctx: &egui::Context, key: &str, delta: egui::Vec2) {
    let at = crate::script::last_rect(ctx, key).expect("el control").center();
    app.injected.push_front(Injected::Event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    }));
    app.injected.push_front(Injected::Event(egui::Event::PointerMoved(at)));
}

/// Si se ven completas Total y De.
fn last_columns(ctx: &egui::Context) -> bool {
    let rect = |k: &str| crate::script::last_rect(ctx, k);
    let Some(table) = rect("usos.tabla") else { return false };
    ["usos.columna.8", "usos.columna.9"]
        .iter()
        .all(|k| rect(k).is_some_and(|r| r.left() >= table.left() && r.right() <= table.right() + 1.0))
}

fn low_at(app: &mut NeoApp, ctx: &egui::Context, x: f32, y: f32) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(x, y)));
    app.prefs.show_context = true;
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    idle(app, 20);
    click(app, "celda.CAB-D.Code");
    idle(app, 20);
}

/// Lo que no se ve completo arriba del panel de abajo.
fn unseen<'a>(ctx: &egui::Context, keys: &[&'a str]) -> Vec<&'a str> {
    let rect = |k: &str| crate::script::last_rect(ctx, k);
    let bottom = rect("panel.borde").map_or(0.0, |r| r.top());
    // Debajo de las pestañas.
    let top = 175.0;
    let seen = |k: &&str| rect(k).is_some_and(|r| r.top() >= top && r.bottom() <= bottom);
    keys.iter().copied().filter(|k| !seen(k)).collect()
}

const USES: [&str; 5] = ["usos.titulo", "usos.subir", "usos.bajar", "usos.cerrar", "usos.renglon.0"];

fn low_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let missing = unseen(ctx, &[&["celda.CAB-D.Code", "usos.renglon.1"], &USES[..]].concat());
    check(
        c,
        "Donde se usa: a 1366 × 768, con el panel de abajo abierto, se ven la lista y todos sus usos",
        missing.is_empty() && last_columns(ctx),
    );
}

fn lower_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Donde se usa: a 960 × 600, con el panel de abajo abierto, se llega a sus usos con la rueda", midway());
    check(c, "Donde se usa: a 960 × 600 se llega a las columnas Total y De", last_columns(ctx));
}

/// TUB-1 cotizado no: con dos precios. CAB12 inactivo. CAB-D y MZ-1 se usan.
fn empty(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::ToggleUsagePanel);
        let mut r = find(app, M, "TUB-1").expect("recurso").clone();
        r.price.as_mut().expect("precio").national = Some(Money(dec!(99)));
        let (at, origin) = (chrono::Utc::now(), neodapus_domain::PriceChange::Captured);
        app.execute(Command::SetResource { resource: Box::new(r), at, origin }).expect("cambio");
        let id = find(app, M, "CAB12").expect("recurso").id;
        app.execute(Command::SetResourceStatus { id, status: ResourceStatus::Inactive, at }).expect("cambio");
        app.dispatch(ctx, Action::Save);
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
        app.dispatch(ctx, Action::Purge);
    }));
    idle(app, 5);
    click(app, "depurar.continuar");
    note_midway(app, |app| app.dialogs.purge.as_ref().is_some_and(|d| d.confirming.is_none()));
    click(app, "depurar.todos");
    note_midway(app, |app| app.dialogs.purge.as_ref().is_some_and(|d| d.marks.counts() == (5, 0)));
    // Cancelar y volver a abrir: no recuerda lo marcado.
    press(app, Key::Escape);
    note_midway(app, |app| app.dialogs.purge.is_none() && find(app, M, "TUB-2").is_some());
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Purge)));
    idle(app, 5);
}

fn empty_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let drawn = |k| crate::script::was_drawn(ctx, k);
    check(c, "Depurar: sin marcar no continúa, marca todos los que se eliminan y Esc no cambia nada", midway());
    let d = app.dialogs.purge.as_ref();
    check(c, "Depurar: cada vez empieza sin nada marcado, y no lista los que se usan", {
        d.is_some_and(|d| d.marks.counts() == (0, 0) && d.unused.free.len() == 5 && d.unused.kept.len() == 1)
            && drawn("depurar.marca.CAB12")
            && !drawn("depurar.marca.CAB-D")
            && !drawn("depurar.marca.TUB-1")
    });
}

fn confirm(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "depurar.filtro");
    type_cell(app, "CAB");
    idle(app, 5);
    click(app, "depurar.todos");
    note_midway(app, |app| app.dialogs.purge.as_ref().is_some_and(|d| d.marks.counts() == (3, 0)));
    click(app, "depurar.fila.CAB-R");
    press(app, Key::Space);
    note_midway(app, |app| app.dialogs.purge.as_ref().is_some_and(|d| d.marks.counts() == (2, 0)));
    click(app, "depurar.filtro");
    push(app, key(Key::A, ctrl()));
    press(app, Key::Delete);
    click(app, "depurar.lista.desactivar");
    note_midway(app, |app| app.dialogs.purge.as_ref().is_some_and(|d| d.tab == Tab::Kept));
    click(app, "depurar.marca.TUB-1");
    click(app, "depurar.continuar");
    click(app, "depurar.aceptar");
    idle(app, 5);
}

fn confirm_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Depurar: con filtro marca solo los que se ven, y con la barra se desmarca uno", midway());
    let d = app.dialogs.purge.as_ref();
    check(c, "Depurar: pide confirmar que se revisaron antes de quitar algo", {
        d.is_some_and(|d| d.marks.counts() == (2, 1) && d.confirming == Some(false))
            && crate::script::was_drawn(ctx, "depurar.cuantos")
            && find(app, M, "CAB12").is_some()
    });
}

fn purge(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "depurar.seguro");
    click(app, "depurar.aceptar");
    idle(app, 5);
    note_midway(app, |app| {
        let gone = ["CAB-12", "CAB12"].iter().all(|x| find(app, M, x).is_none());
        let off = find(app, M, "TUB-1").is_some_and(|r| r.status == ResourceStatus::Inactive);
        gone && off && find(app, M, "CAB-R").is_some() && app.dialogs.purge.is_none()
    });
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Save)));
    undo_once(app);
    idle(app, 5);
}

fn purge_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Depurar: elimina lo marcado, desactiva el que tiene historial y deja lo demás", midway());
    check(c, "Depurar: después de guardar, un Ctrl+Z regresa todo", {
        ["CAB-12", "CAB12"].iter().all(|x| id(app, x).is_some())
            && find(app, M, "TUB-1").is_some_and(|r| r.status == ResourceStatus::Active)
    });
}

fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    idle(app, 15);
    // También se abre desde Validación.
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::ShowValidation)));
    idle(app, 5);
    click(app, "validacion.depurar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|_, ctx| {
        let keys = ["depurar.lista.desactivar", "depurar.todos", "depurar.continuar", "depurar.cancelar"];
        MIDWAY.lock().expect("estado de la prueba").push(fits(ctx, &keys));
    }));
    click(app, "depurar.todos");
    click(app, "depurar.continuar");
    idle(app, 5);
}

fn small_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let fit = midway() && fits(ctx, &["depurar.cuantos", "depurar.seguro", "depurar.aceptar", "depurar.cancelar"]);
    check(c, "A 960 × 600 Depurar enseña sus dos listas, la confirmación y sus botones", fit);
    // La lista y la obra quedan como estaban.
    let list = app.views.lists.contains_key(&LIST);
    check(c, "Depurar: abrirlo y marcar no cambia la obra", list && !untouched(app) && app.dialogs.purge.is_some());
}
