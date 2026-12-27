//! Pasos de M1.2.7 de la prueba de uso, por la primera revisión independiente: lo que se
//! avisa en cada renglón al homologar, el que no se acepta y detener la búsqueda.

use egui::Key;
use neodapus_app::{ProjectStore, Session, ViewId};
use neodapus_domain::{Money, Resource, ResourceCatalog, ResourceId, ResourceOrigin};

use super::lists::{ctrl_click, undo_once};
use super::merges::{by, untouched};
use super::search::{M, day, put, resource};
use super::*;
use crate::views::duplicates::Outcome;

pub(super) const STEPS: [(&str, Setup, Setup); 4] = [
    ("u293_avisos_en_cada_renglon", each_row, each_row_check),
    ("u294_fecha_posterior_sin_comprobar", later, later_check),
    ("u295_el_que_no_se_acepta_queda_fuera", left_out, left_out_check),
    ("u296_detener_la_busqueda", stop, stop_check),
];

fn open(app: &mut NeoApp, ctx: &egui::Context, name: &str, all: Vec<Resource>) {
    app.dialogs.merge = None;
    app.dialogs.purge = None;
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let mut s = Session::new_project(ProjectInfo { name: name.into(), ..Default::default() });
    let money = |code: &str, f| neodapus_domain::Currency::described(code, f);
    let set = neodapus_domain::CurrencySet {
        project: money("MXN", dec!(1)),
        national: money("MXN", dec!(1)),
        foreign: Some(money("USD", dec!(0.05))),
    };
    s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }).expect("monedas");
    all.into_iter().for_each(|r| put(&mut s, r));
    let path = paths().0.join(ext(name));
    app.store.save(&path, s.doc()).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(path));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    idle(app, 10);
}

fn homologate(app: &mut NeoApp, codes: &[&str]) {
    click(app, &format!("celda.{}.Code", codes[0]));
    for c in &codes[1..] {
        ctrl_click(app, &format!("celda.{c}.Code"));
    }
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Homologate)));
    idle(app, 8);
}

/// Tres cables que solo cambian al final de su descripción; el más reciente está en $0.00.
fn each_row(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1366.0, 768.0)));
    let all = || {
        let text = |g: &str| format!("Cable de cobre suave con aislamiento THW-LS 75 grados 600 V calibre {g} AWG");
        vec![
            resource("CAB-0", &text("14"), dec!(0), day(2026, 6, 1)),
            resource("CAB-50", &text("12"), dec!(50), day(2026, 5, 1)),
            resource("CAB-60", &text("14"), dec!(60), day(2026, 4, 1)),
        ]
    };
    open(app, ctx, "Avisos", all());
    homologate(app, &["CAB-0", "CAB-50", "CAB-60"]);
}

fn each_row_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let told = |code: &str| {
        let d = app.dialogs.merge.as_ref()?;
        let id = super::merges::id(app, code)?;
        let all: Vec<&str> = d.notices(id).iter().map(|n| n.text.as_str()).collect();
        let drawn = (0..all.len()).all(|i| crate::script::was_drawn(ctx, &format!("homologar.aviso.{code}.{i}")));
        drawn.then(|| all.join(" | "))
    };
    check(c, "Homologar: el costo en cero se avisa en cada renglón, sin elegirlo", {
        ["CAB-50", "CAB-60"].iter().all(|x| told(x).is_some_and(|t| t.contains("quedaría en cero")))
    });
    check(c, "Homologar: el calibre distinto se dice en su renglón", {
        told("CAB-50").is_some_and(|t| t.contains("Medidas: calibre 12, y se conserva calibre 14"))
            && told("CAB-60").is_some_and(|t| !t.contains("Medidas"))
    });
}

/// Uno capturado aquí y otro más nuevo que llegó de una biblioteca.
fn later(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let all = || {
        let mut far = resource("IMP", "Cable THW-LS calibre 12 importado", dec!(80), day(2026, 12, 20));
        far.origin = Some(ResourceOrigin {
            library_file_uid: neodapus_app::ids::new_uid(),
            origin_uid: neodapus_app::ids::new_uid(),
            library_name: "Mi biblioteca".into(),
            copied_at: chrono::Utc::now(),
            copied_national: Some(Money(dec!(80))),
            copied_foreign: None,
            copied_price_date: Some(day(2026, 12, 20)),
        });
        vec![
            resource("AQUI", "Cable THW-LS calibre 12", dec!(10), day(2026, 1, 15)),
            resource("BASE", "Cable THW-LS calibre 12 AWG", dec!(9), day(2026, 1, 10)),
            far,
        ]
    };
    open(app, ctx, "Fechas", all());
    homologate(app, &["AQUI", "BASE", "IMP"]);
}

fn later_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let d = app.dialogs.merge.as_ref();
    let far = super::merges::id(app, "IMP");
    check(c, "Homologar: si hay un precio más nuevo sin comprobar, la propuesta lo dice y su renglón también", {
        let told = d.zip(far).is_some_and(|(d, id)| d.notices(id).iter().any(|n| n.text.contains("sin comprobar")));
        let text = d.and_then(|d| d.proposal_text(app.session.as_ref()?.doc())).unwrap_or_default();
        told && text.contains("«IMP» tiene otra posterior, 20/12/2026, sin comprobar")
            && crate::script::was_drawn(ctx, "homologar.propuesta")
    });
}

/// Uno pierde dólares y no se acepta: el otro sí se homologa.
fn left_out(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let all = || {
        let mut usd = resource("USD-1", "Cable THW-LS calibre 12 importado", dec!(3), day(2026, 3, 1));
        usd.price.as_mut().expect("precio").foreign = Some(Money(dec!(2)));
        vec![
            resource("P1", "Cable THW-LS calibre 12", dec!(10), day(2026, 5, 1)),
            resource("P2", "Cable THW-LS calibre 12 AWG", dec!(9), day(2026, 4, 1)),
            usd,
        ]
    };
    open(app, ctx, "Fuera", all());
    homologate(app, &["P1", "P2", "USD-1"]);
    drawn_midway!(app, "homologar.resumen");
    click(app, "homologar.terminar");
    idle(app, 8);
}

fn left_out_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Homologar: el que no se acepta no se sustituye, los demás sí", {
        midway() && by(app, "P2").as_deref() == Some("P1") && by(app, "USD-1").is_none()
    });
    let said = app.log.items().iter().any(|e| e.text.contains("Quedó fuera «USD-1»"));
    check(c, "Homologar: al terminar dice cuál quedó fuera", said && app.dialogs.merge.is_none());
    undo_once(app);
    note_midway(app, |app| by(app, "P2").is_none() && untouched(app));
}

fn stopped(app: &NeoApp) -> bool {
    let st = &app.views.duplicates;
    matches!(st.outcome, Outcome::Stopped(_)) && st.found.is_none() && st.running.is_none()
}

/// Un catálogo grande, para alcanzar a detener la búsqueda con Esc y con su botón.
fn stop(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::Save);
        app.dispatch(ctx, Action::CloseProject);
        let mut doc = Session::new_project(ProjectInfo { name: "Muchos".into(), ..Default::default() }).doc().clone();
        let all = (0..20_000).map(|i| {
            let text = crate::measure::cable(i);
            Resource { id: ResourceId(i as u64 + 1), ..resource(&format!("M-{i:05}"), &text, dec!(1), day(2026, 5, 1)) }
        });
        doc.catalog.resources = ResourceCatalog::from_stored(all.collect(), Default::default()).expect("catálogo");
        app.session = Some(Session::from_document(doc, None));
        app.dispatch(ctx, Action::OpenView(ViewId::Duplicates));
        app.views.duplicates.percent = "70".into();
        app.find_duplicates(ctx);
    }));
    idle(app, 3);
    note_midway(app, |app| app.views.duplicates.running.is_some());
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 60);
    note_midway(app, stopped);
    click(app, "duplicados.buscar");
    idle(app, 3);
    note_midway(app, |app| app.views.duplicates.running.is_some());
    click(app, "duplicados.detener");
    idle(app, 60);
}

fn stop_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Duplicados: Esc detiene la búsqueda, y «Detener» también, sin dejar grupos", midway() && stopped(app));
}
