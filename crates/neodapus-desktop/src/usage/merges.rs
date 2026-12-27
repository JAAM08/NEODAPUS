//! Pasos de M1.2.7 de la prueba de uso: los recursos homologados en las listas y en la
//! ficha, con ratón y teclado.

use egui::Key;
use neodapus_app::resource_list::StatusFilter;
use neodapus_app::{ProjectStore, Session, ViewId, merge};
use neodapus_domain::{ResourceColumn, ResourceId, ResourceOrigin};

use super::search::{M, day, press, put, resource};
use super::*;

pub(super) const STEPS: [(&str, Setup, Setup); 7] = [
    ("u270_un_homologado_solo_sale_con_su_filtro", filter, filter_check),
    ("u271_ficha_de_un_homologado", form, form_check),
    ("u272_alta_con_la_clave_de_un_homologado", taken, taken_check),
    ("u273_duplicados_posibles", duplicates, duplicates_check),
    ("u274_duplicados_ajustar_el_parecido", percent, percent_check),
    ("u275_duplicados_con_otra_unidad", apart, apart_check),
    ("u276_duplicados_ver_en_su_catalogo", see, see_check),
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
