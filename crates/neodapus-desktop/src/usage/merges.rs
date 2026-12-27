//! Pasos de M1.2.7 de la prueba de uso: los recursos homologados en las listas y en la
//! ficha, con ratón y teclado.

use egui::Key;
use neodapus_app::resource_list::StatusFilter;
use neodapus_app::{ProjectStore, Session, ViewId, merge};
use neodapus_domain::{ResourceColumn, ResourceId};

use super::search::{M, day, press, put, resource};
use super::*;

pub(super) const STEPS: [(&str, Setup, Setup); 3] = [
    ("u270_un_homologado_solo_sale_con_su_filtro", filter, filter_check),
    ("u271_ficha_de_un_homologado", form, form_check),
    ("u272_alta_con_la_clave_de_un_homologado", taken, taken_check),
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
