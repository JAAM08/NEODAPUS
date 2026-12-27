//! Pasos de M1.2.7 de la prueba de uso: los recursos homologados en las listas y en la
//! ficha, con ratón y teclado.

use egui::Key;
use neodapus_app::resource_list::StatusFilter;
use neodapus_app::{ProjectStore, Session, ViewId, merge};
use neodapus_domain::{ResourceColumn, ResourceId, ResourceOrigin};

use super::lists::{ctrl_click, fits, undo_once};
use super::search::{M, day, press, put, resource};
use super::*;
use crate::dialogs::merge::Step;

pub(super) const STEPS: [(&str, Setup, Setup); 16] = [
    ("u270_un_homologado_solo_sale_con_su_filtro", filter, filter_check),
    ("u271_ficha_de_un_homologado", form, form_check),
    ("u272_alta_con_la_clave_de_un_homologado", taken, taken_check),
    ("u273_duplicados_posibles", duplicates, duplicates_check),
    ("u274_duplicados_ajustar_el_parecido", percent, percent_check),
    ("u275_duplicados_con_otra_unidad", apart, apart_check),
    ("u276_duplicados_ver_en_su_catalogo", see, see_check),
    ("u277_homologar_los_seleccionados", chosen, chosen_check),
    ("u278_homologar_atras_y_cancelar", back, back_check),
    ("u279_homologar_marcando_en_la_lista", marked, marked_check),
    ("u280_homologar_falta_una_parte_del_precio", missing, missing_check),
    ("u281_homologar_la_obra_cambio_mientras_tanto", meanwhile, meanwhile_check),
    ("u282_revertir_homologacion", revert, revert_check),
    ("u283_homologar_desde_duplicados", from_group, from_group_check),
    ("u284_reemplazar_al_eliminar", replace, replace_check),
    ("u285_homologar_a_960x600", small, small_check),
];

const LIST: ListPlace = ListPlace::Catalog(M);

fn project() -> PathBuf {
    paths().0.join(ext("Homologar"))
}

/// Claves a la vista en Materiales.
fn shown(app: &mut NeoApp) -> Vec<String> {
    let Some(s) = app.session.as_ref() else { return Vec::new() };
    let view = app.views.lists.get_mut(&LIST).map(|st| st.view(s, LIST.list())).unwrap_or_default();
    view.ids.iter().filter_map(|id| s.doc().catalog.resources.get(*id)).map(|r| r.code.clone()).collect()
}

fn id(app: &NeoApp, code: &str) -> Option<ResourceId> {
    find(app, M, code).map(|r| r.id)
}

fn filter(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let mut s = Session::new_project(ProjectInfo { name: "Homologar".into(), ..Default::default() });
    for (code, text, cost) in [
        ("CAB-12", "Cable THW-LS calibre 12", dec!(14.20)),
        ("CAB12", "Cable THW-LS cal. 12 AWG", dec!(15.90)),
        ("TUB-13", "Tubo conduit 13 mm", dec!(22)),
    ] {
        put(&mut s, resource(code, text, cost, day(2026, 5, 1)));
    }
    let of = |code: &str| s.doc().catalog.resources.find_code(M, code).expect("recurso");
    let (target, source) = (of("CAB-12"), of("CAB12"));
    let v = merge::preview(s.doc(), s.usage(), s.costs(), target, &[source], day(2026, 6, 1)).expect("vista previa");
    s.execute(v.command(&Default::default(), chrono::Utc::now()).expect("homologable")).expect("homologado");
    app.store.save(&project(), s.doc()).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(project()));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    idle(app, 5);
    note_midway(app, |app| shown_now(app) == ["CAB-12", "TUB-13"]);
    click(app, "lista.estado");
    click(app, "lista.estado.3");
    idle(app, 5);
}

/// Lo mismo que [`shown`], sin cambiar nada.
fn shown_now(app: &NeoApp) -> Vec<String> {
    let Some(s) = app.session.as_ref() else { return Vec::new() };
    let q = app.views.lists.get(&LIST).map(|st| st.query.clone()).unwrap_or_default();
    let v = neodapus_app::resource_list::build(&s.doc().catalog, s.costs(), LIST.list(), &q, None);
    v.ids.iter().filter_map(|id| s.doc().catalog.resources.get(*id)).map(|r| r.code.clone()).collect()
}

fn filter_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Homologado: no sale en la lista normal", midway());
    check(c, "Homologado: sale solo con su filtro", shown(app) == ["CAB12"]);
    let column = format!("encabezado.{}", ResourceColumn::ReplacedBy.key());
    check(c, "Homologado: la columna dice cuál lo sustituye", crate::script::was_drawn(ctx, &column));
}

fn form(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    double_click(app, "celda.CAB12.Code");
    idle(app, 5);
}

fn form_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let own = app.dialogs.resource.form.as_ref().and_then(|d| d.form.id());
    check(
        c,
        "Homologado: su ficha se consulta y dice cuál lo sustituye",
        own == id(app, "CAB12") && crate::script::was_drawn(ctx, "ficha.ir_al_que_sustituye"),
    );
}

fn taken(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "ficha.ir_al_que_sustituye");
    idle(app, 5);
    note_midway(app, |app| {
        let st = app.views.lists.get(&LIST).expect("lista");
        let there = app.dialogs.resource.form.is_none() && st.active == id(app, "CAB-12");
        there && st.query.status == StatusFilter::All
    });
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|_, ctx| {
        let drawn = crate::script::was_drawn(ctx, "ficha.sustituye_a");
        MIDWAY.lock().expect("estado de la prueba").push(drawn);
    }));
    press(app, Key::Escape);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    push(app, [Some(Event::Text("CAB12".into()))]);
    idle(app, 8);
}

fn taken_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "De un homologado se llega al que lo sustituye, y su ficha dice a quién sustituye", midway());
    check(c, "Alta: con la clave de un homologado se ofrece ir al que lo sustituye", {
        let written = app.dialogs.resource.form.as_ref().is_some_and(|d| d.form.code == "CAB12");
        written && crate::script::was_drawn(ctx, "ficha.ir_al_recurso")
    });
    click(app, "ficha.ir_al_recurso");
    idle(app, 5);
}

/// Cuántos posibles y cuántos con otra unidad se encontraron.
fn groups(app: &NeoApp) -> Option<(usize, usize)> {
    app.views.duplicates.found.as_ref().map(|f| (f.groups.len(), f.apart.len()))
}

fn duplicates(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::CloseProject);
        let mut s = Session::new_project(ProjectInfo { name: "Duplicados".into(), ..Default::default() });
        let thw = "Cable de cobre suave con aislamiento THW-LS 75 grados 600 V";
        for (code, text, cost) in [
            ("CAB-10", format!("{thw} calibre 10 AWG"), dec!(21.40)),
            ("CAB-12", format!("{thw} calibre 12 AWG"), dec!(14.20)),
            ("EXT-1", "Extensión eléctrica de 10 A y 5 m".into(), dec!(180)),
            ("EXT-2", "Extensión eléctrica de 5 A y 10 m".into(), dec!(195)),
            ("THHN-1", "Cable desnudo THHN 90 grados".into(), dec!(12)),
            ("THHN-2", "Cable desnudo THWN 90 grados".into(), dec!(13)),
            ("TUB-1", "Tubo conduit galvanizado pared delgada 25 mm".into(), dec!(95)),
            ("TUB-2", "Tubo conduit galvanizado 25 mm".into(), dec!(97)),
        ] {
            put(&mut s, resource(code, &text, cost, day(2026, 5, 1)));
        }
        // Del mismo recurso de una biblioteca, con otra unidad.
        let origin = ResourceOrigin {
            library_file_uid: neodapus_app::ids::new_uid(),
            origin_uid: neodapus_app::ids::new_uid(),
            library_name: "Mi biblioteca".into(),
            copied_at: chrono::Utc::now(),
            copied_national: None,
            copied_foreign: None,
            copied_price_date: None,
        };
        for (code, text, unit) in [("CEM-S", "Cemento gris", "saco"), ("CEM-T", "Cemento a granel", "ton")] {
            let mut r = resource(code, text, dec!(230), day(2026, 5, 1));
            (r.unit, r.origin) = (unit.into(), Some(origin.clone()));
            put(&mut s, r);
        }
        let path = paths().0.join(ext("Duplicados"));
        app.store.save(&path, s.doc()).expect("obra de la prueba");
        app.dispatch(ctx, Action::OpenPath(path));
        app.dispatch(ctx, Action::OpenView(ViewId::Duplicates));
    }));
    idle(app, 30);
}

fn duplicates_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let drawn = |key: &str| crate::script::was_drawn(ctx, key);
    check(c, "Duplicados: al abrir busca con 80 % y encuentra los dos grupos", {
        app.views.duplicates.percent == "80" && groups(app) == Some((2, 1))
    });
    check(c, "Duplicados: los calibres distintos salen con la medida resaltada", {
        drawn("duplicados.grupo.CAB-10") && drawn("duplicados.diferencia.Medidas") && drawn("duplicados.miembro.1")
    });
    check(c, "Duplicados: buscar no cambia la obra", app.session.as_ref().is_some_and(|s| !s.is_dirty()));
    push(app, key(Key::ArrowDown, Modifiers::NONE));
    idle(app, 5);
}

fn percent(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    note_midway(app, |app| app.views.duplicates.active == 1);
    for text in ["69", "101"] {
        click(app, "duplicados.parecido");
        type_cell(app, text);
        press(app, Key::Enter);
        idle(app, 5);
        app.injected.push_back(Injected::Call(|app, ctx| {
            let refused = crate::script::was_drawn(ctx, "duplicados.problema") && groups(app) == Some((2, 1));
            MIDWAY.lock().expect("estado de la prueba").push(refused);
        }));
    }
    click(app, "duplicados.parecido");
    type_cell(app, "70");
    press(app, Key::Enter);
    idle(app, 20);
}

fn percent_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Duplicados: las flechas cambian de grupo, y 69 y 101 no se admiten", midway());
    let tube = crate::script::was_drawn(ctx, "duplicados.grupo.TUB-1");
    check(c, "Duplicados: al 70 % sale también el tubo que no dice su pared", groups(app) == Some((3, 1)) && tube);
}

fn apart(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    // Cerrar y volver a abrir.
    app.injected.push_back(Injected::Call(|app, _| {
        let dock = app.dock.as_mut().expect("vistas");
        let tab = dock.find_tab(&ViewId::Duplicates).expect("abierta");
        dock.remove_tab(tab);
    }));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::Duplicates))));
    idle(app, 20);
    note_midway(app, |app| app.views.duplicates.percent == "80" && groups(app) == Some((2, 1)));
    click(app, "duplicados.otra_unidad");
    idle(app, 5);
}

fn apart_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Duplicados: al volver a abrir regresa a 80 %", midway());
    check(c, "Duplicados: los de otra unidad salen aparte", {
        app.views.duplicates.apart && crate::script::was_drawn(ctx, "duplicados.grupo.CEM-S")
    });
}

fn see(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "duplicados.ver.elegido");
    idle(app, 8);
}

fn see_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let there = app.views.lists.get(&LIST).is_some_and(|st| st.active == id(app, "CEM-T"));
    check(c, "Duplicados: de un grupo se llega al recurso en su catálogo", {
        there && app.active_view() == Some(ViewId::Catalog(M))
    });
}

/// La obra de los pasos que siguen: dos cables iguales, uno con costo en dólares, uno por
/// rollo y dos tubos.
fn cables(app: &mut NeoApp, ctx: &egui::Context) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let mut s = Session::new_project(ProjectInfo { name: "Cables".into(), ..Default::default() });
    let money = |code: &str, f| neodapus_domain::Currency::described(code, f);
    let set = neodapus_domain::CurrencySet {
        project: money("MXN", dec!(1)),
        national: money("MXN", dec!(1)),
        foreign: Some(money("USD", dec!(0.05))),
    };
    s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }).expect("monedas");
    for (code, text, cost, month) in [
        ("CAB-12", "Cable THW-LS calibre 12", dec!(14.20), 3),
        ("CAB12", "Cable THW-LS cal. 12 AWG", dec!(15.90), 5),
        ("CAB-D", "Cable THW-LS 12 AWG importado", dec!(13.123456), 4),
        ("CAB-R", "Cable THW-LS 12 AWG en rollo", dec!(1420), 6),
        ("TUB-1", "Tubo conduit galvanizado pared delgada 25 mm", dec!(95), 5),
        ("TUB-2", "Tubo conduit metálico galvanizado pared delgada 25 mm", dec!(97), 5),
    ] {
        let mut r = resource(code, text, cost, day(2026, month, 1));
        if code == "CAB-D" {
            r.price.as_mut().expect("precio").foreign = Some(neodapus_domain::Money(dec!(2.30)));
        }
        if code == "CAB-R" {
            r.unit = "rollo".into();
        }
        put(&mut s, r);
    }
    let path = paths().0.join(ext("Cables"));
    app.store.save(&path, s.doc()).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(path));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
}

/// Quién sustituye a uno.
fn by(app: &NeoApp, code: &str) -> Option<String> {
    let s = app.session.as_ref()?;
    let r = find(app, M, code)?;
    s.doc().catalog.resources.get(r.merged_into?).map(|t| t.code.clone())
}

fn step(app: &NeoApp) -> Option<Step> {
    app.dialogs.merge.as_ref().map(|d| d.step)
}

/// Clave del que se va a conservar.
fn target(app: &NeoApp) -> Option<String> {
    let id = app.dialogs.merge.as_ref()?.draft.target()?;
    app.session.as_ref()?.doc().catalog.resources.get(id).map(|r| r.code.clone())
}

/// Nada cambió ni quedó algo que deshacer.
fn untouched(app: &NeoApp) -> bool {
    app.session.as_ref().is_some_and(|s| !s.is_dirty() && s.history().undo_len() == 0)
}

/// Anota si se dibujó eso.
macro_rules! drawn_midway {
    ($app:expr, $($key:literal),+) => {
        $app.injected.push_back(Injected::Call(|_, ctx| {
            let all = [$($key),+].iter().all(|k| crate::script::was_drawn(ctx, k));
            MIDWAY.lock().expect("estado de la prueba").push(all);
        }))
    };
}

/// Cuatro seleccionados en la lista: se pasa directo a elegir cuál se conserva.
fn chosen(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    cables(app, ctx);
    idle(app, 8);
    click(app, "celda.CAB-12.Code");
    for code in ["CAB12", "CAB-D", "CAB-R"] {
        ctrl_click(app, &format!("celda.{code}.Code"));
    }
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Homologate)));
    idle(app, 8);
    note_midway(app, |app| step(app) == Some(Step::Keep) && target(app).as_deref() == Some("CAB-R"));
    // El de rollo es el más reciente, pero no se junta con los de metro.
    click(app, "homologar.renglon.CAB12");
    drawn_midway!(app, "homologar.impedimento", "homologar.propuesta");
    click(app, "homologar.terminar");
    note_midway(app, |app| step(app) == Some(Step::Keep) && untouched(app));
    click(app, "homologar.conserva.CAB12");
    click(app, "homologar.renglon.CAB-12");
    idle(app, 5);
}

fn chosen_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Homologar: se propone el de precio más reciente, y con otra unidad no deja terminar", midway());
    check(c, "Homologar: al elegir otro se comparan los dos, con sus usos", {
        target(app).as_deref() == Some("CAB12") && crate::script::was_drawn(ctx, "homologar.usos")
    });
}

fn back(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "homologar.atras");
    note_midway(app, |app| step(app) == Some(Step::Mark) && target(app).is_none());
    drawn_midway!(app, "homologar.marca.CAB-12", "homologar.marca.TUB-1");
    click(app, "homologar.siguiente");
    note_midway(app, |app| step(app) == Some(Step::Keep));
    press(app, Key::Escape);
    note_midway(app, |app| app.dialogs.merge.is_none() && untouched(app));
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Homologate)));
    idle(app, 8);
    click(app, "homologar.cancelar");
    idle(app, 3);
}

fn back_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Homologar: Atrás regresa a la lista con las marcas, y Esc cierra", midway());
    check(c, "Homologar: cancelar en cualquier punto no cambia nada ni deja qué deshacer", {
        app.dialogs.merge.is_none() && untouched(app) && by(app, "CAB-12").is_none()
    });
}

/// Con uno solo se marcan los demás en la lista, con sus filtros y con el teclado.
fn marked(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "celda.CAB-12.Code");
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Homologate)));
    idle(app, 8);
    click(app, "homologar.siguiente");
    note_midway(app, |app| step(app) == Some(Step::Mark));
    click(app, "homologar.filtro.Descripción");
    type_cell(app, "CÁL. 12");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|_, ctx| {
        let seen = |k| crate::script::was_drawn(ctx, k);
        let ok = seen("homologar.marca.CAB12") && !seen("homologar.marca.TUB-1");
        MIDWAY.lock().expect("estado de la prueba").push(ok);
    }));
    click(app, "homologar.fila.CAB12");
    press(app, Key::Space);
}

fn marked_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Homologar: con uno solo se marca el otro en la lista, filtrando sin acentos", {
        midway() && app.dialogs.merge.as_ref().is_some_and(|d| d.draft.items().len() == 2)
    });
}

/// Al que se conserva le falta el costo en dólares del otro.
fn missing(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "homologar.siguiente");
    note_midway(app, |app| step(app) == Some(Step::Keep) && target(app).as_deref() == Some("CAB12"));
    click(app, "homologar.conserva.CAB-12");
    click(app, "homologar.terminar");
    idle(app, 8);
    note_midway(app, |app| {
        let there = app.views.lists.get(&LIST).is_some_and(|st| st.active == id(app, "CAB-12"));
        there && by(app, "CAB12").as_deref() == Some("CAB-12") && app.dialogs.merge.is_none()
    });
    undo_once(app);
    note_midway(app, |app| by(app, "CAB12").is_none() && untouched(app));
    click(app, "celda.CAB12.Code");
    ctrl_click(app, "celda.CAB-D.Code");
    ctrl_click(app, "celda.CAB-12.Code");
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Homologate)));
    idle(app, 8);
    click(app, "homologar.renglon.CAB-D");
    click(app, "homologar.terminar");
    note_midway(app, |app| step(app) == Some(Step::Keep) && untouched(app));
}

fn missing_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Homologar: queda a la vista el que se eligió, y un Ctrl+Z lo deshace", midway());
    check(c, "Homologar: sin aceptar el costo que se pierde no termina", {
        step(app) == Some(Step::Keep) && crate::script::was_drawn(ctx, "homologar.acepto")
    });
}

fn meanwhile(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "homologar.acepto");
    click(app, "homologar.terminar");
    idle(app, 8);
    note_midway(app, |app| ["CAB-12", "CAB-D"].iter().all(|x| by(app, x).as_deref() == Some("CAB12")));
    undo_once(app);
    click(app, "celda.TUB-1.Code");
    ctrl_click(app, "celda.TUB-2.Code");
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Homologate)));
    idle(app, 8);
    // Tienen la misma fecha: no se propone ninguno.
    note_midway(app, |app| step(app) == Some(Step::Keep) && target(app).is_none());
    click(app, "homologar.conserva.TUB-1");
    app.injected.push_back(Injected::Call(|app, _| {
        let mut r = find(app, M, "TUB-2").expect("recurso").clone();
        r.price.as_mut().expect("precio").national = Some(neodapus_domain::Money(dec!(120)));
        let at = chrono::Utc::now();
        let origin = neodapus_domain::PriceChange::Captured;
        app.execute(Command::SetResource { resource: Box::new(r), at, origin }).expect("cambio");
    }));
    idle(app, 5);
}

fn meanwhile_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Homologar: aceptado, se juntan los tres; con la misma fecha no se propone ninguno", midway());
    let d = app.dialogs.merge.as_ref();
    let fresh = d.and_then(|d| d.review.as_ref()).is_some_and(|r| {
        r.preview.rows[0].resource.price.and_then(|p| p.national) == Some(neodapus_domain::Money(dec!(120)))
    });
    check(c, "Homologar: si la obra cambia con la ventana abierta, avisa y enseña el dato nuevo", {
        fresh && crate::script::was_drawn(ctx, "homologar.nota")
    });
    click(app, "homologar.terminar");
    idle(app, 5);
}

/// Se revierte desde la ficha del que se quedó, después de guardar.
fn revert(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    note_midway(app, |app| by(app, "TUB-2").as_deref() == Some("TUB-1"));
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::Save);
        app.dispatch(ctx, Action::OpenPath(paths().0.join(ext("Cables"))));
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    }));
    idle(app, 8);
    double_click(app, "celda.TUB-1.Code");
    idle(app, 5);
    click(app, "ficha.revertir.0");
    idle(app, 5);
    drawn_midway!(app, "revertir.TUB-2");
    press(app, Key::Escape);
    note_midway(app, |app| app.dialogs.revert.is_none() && by(app, "TUB-2").is_some());
    double_click(app, "celda.TUB-1.Code");
    idle(app, 5);
    click(app, "ficha.revertir.0");
    idle(app, 5);
    click(app, "revertir_homologacion.aceptar");
    idle(app, 8);
}

fn revert_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Revertir: se pide desde la ficha, y Esc lo deja como estaba", midway());
    let kept = app.session.as_ref().is_some_and(|s| {
        let all = s.doc().catalog.merges.all();
        all.len() == 1 && all[0].reverted_at.is_some()
    });
    let there = app.views.lists.get(&LIST).is_some_and(|st| st.active == id(app, "TUB-2"));
    check(c, "Revertir: después de guardar regresa el recurso y se conserva el registro", {
        by(app, "TUB-2").is_none() && kept && there
    });
}

/// Los de un grupo de duplicados empiezan sin marcar.
fn from_group(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Duplicates));
    idle(app, 30);
    click(app, "duplicados.grupo.TUB-1");
    idle(app, 3);
    click(app, "duplicados.homologar");
    idle(app, 5);
    note_midway(app, |app| {
        let marks = app.dialogs.merge.as_ref().map(|d| d.review.as_ref().map_or(0, |r| r.preview.rows.len()));
        step(app) == Some(Step::Keep) && marks == Some(0)
    });
    click(app, "homologar.terminar");
    note_midway(app, |app| step(app) == Some(Step::Keep));
    click(app, "homologar.conserva.TUB-2");
    click(app, "homologar.sustituye.TUB-1");
    click(app, "homologar.terminar");
    idle(app, 8);
}

fn from_group_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Duplicados: al homologar un grupo ninguno empieza marcado", midway());
    check(c, "Duplicados: homologado el grupo, se sigue en esa vista y ya no se ofrece otra vez", {
        by(app, "TUB-1").as_deref() == Some("TUB-2")
            && app.active_view() == Some(ViewId::Duplicates)
            && crate::script::was_drawn(ctx, "duplicados.cambio")
    });
    click(app, "duplicados.homologar");
    idle(app, 5);
}

/// Uno en uso se quiere eliminar: se reemplaza por otro.
fn replace(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    use neodapus_app::usage::{ResourceUse, SimulatedUsage, UseSite};
    note_midway(app, |app| app.dialogs.merge.is_none());
    let used = id(app, "CAB-12").expect("recurso");
    if let Some(s) = app.session.as_mut() {
        let site = UseSite::ConceptMatrix { node: neodapus_domain::NodeId(1) };
        let quantity = Some(neodapus_domain::Quantity(dec!(100)));
        let uses = vec![ResourceUse { quantity, ..ResourceUse::at(site) }];
        s.set_usage(std::sync::Arc::new(SimulatedUsage([(used, uses)].into())));
    }
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    idle(app, 5);
    click(app, "celda.CAB-12.Code");
    push(app, key(Key::Delete, Modifiers::NONE));
    idle(app, 5);
    click(app, "eliminar.reemplazar");
    idle(app, 5);
    // El que se reemplaza no se desmarca, y solo se elige uno.
    click(app, "homologar.marca.CAB-12");
    click(app, "homologar.marca.TUB-2");
    click(app, "homologar.marca.CAB12");
    note_midway(app, |app| app.dialogs.merge.as_ref().is_some_and(|d| d.draft.items().len() == 2));
    click(app, "homologar.siguiente");
    note_midway(app, |app| target(app).as_deref() == Some("CAB12"));
    // De 100 × 14.20 a 100 × 15.90.
    note_midway(app, |app| {
        let d = app.dialogs.merge.as_ref();
        d.and_then(|d| d.draft.effect(d.review.as_ref()?)) == Some(neodapus_domain::Money(dec!(170)))
    });
    idle(app, 5);
}

fn replace_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Eliminar uno en uso (simulado): se reemplaza por otro y dice cuánto cambia el costo", midway());
    click(app, "homologar.terminar");
    idle(app, 8);
}

fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    note_midway(app, |app| {
        let s = app.session.as_ref().expect("obra");
        let uses = |code| id(app, code).map_or(0, |id| s.usage().uses(s.doc(), id).len());
        let there = app.views.lists.get(&LIST).is_some_and(|st| st.active == id(app, "CAB12"));
        there && by(app, "CAB-12").as_deref() == Some("CAB12") && (uses("CAB-12"), uses("CAB12")) == (0, 1)
    });
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    idle(app, 15);
    click(app, "celda.CAB12.Code");
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Homologate)));
    idle(app, 8);
    app.injected.push_back(Injected::Call(|_, ctx| {
        let keys = ["homologar.marca.CAB-D", "homologar.solo_marcados", "homologar.siguiente", "homologar.cancelar"];
        MIDWAY.lock().expect("estado de la prueba").push(fits(ctx, &keys));
    }));
    click(app, "homologar.marca.CAB-D");
    click(app, "homologar.siguiente");
    idle(app, 5);
}

fn small_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Reemplazado: su uso pasa al que se conserva; a 960 × 600 caben la lista y sus botones", midway());
    let blocked = app.dialogs.merge.as_ref().and_then(|d| d.review.as_ref()).is_some_and(|r| r.preview.rows.len() == 1);
    check(c, "A 960 × 600 la vista previa enseña el detalle y sus botones", {
        let keys = ["homologar.renglon.CAB-D", "homologar_detalle", "homologar.resumen", "homologar.terminar"];
        blocked && fits(ctx, &keys) && fits(ctx, &["homologar.atras", "homologar.cancelar"])
    });
}
