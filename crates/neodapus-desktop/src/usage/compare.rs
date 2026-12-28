//! Pasos de M1.2.6 de la prueba de uso: comparar con la biblioteca, actualizar la obra,
//! enviar a la biblioteca y lo que corrigió la primera revisión, con ratón y teclado.

use egui::Key;
use neodapus_app::Session;
use neodapus_app::ViewId;
use neodapus_domain::{CapturedPrice, Money, PriceChange, Resource};

use super::lists::{fits, undo_once};
use super::search::{M, day, doc, found_codes, library, press, project, put, resource, settle};
use super::*;
use crate::dialogs::resource_compare::{CompareDraft, Way};

pub(super) const STEPS: [(&str, Setup, Setup); 21] = [
    ("u249_otra_biblioteca_en_su_lugar", replaced, replaced_check),
    ("u250_f5_con_otra_biblioteca_en_su_lugar", replaced_search, replaced_search_check),
    ("u251_segunda_formula_con_importe_fijo", second_fixed, second_fixed_check),
    ("u252_precio_sin_la_otra_moneda", missing, missing_check),
    ("u253_conservar_la_otra_moneda", keep, keep_check),
    ("u254_comparar_con_la_biblioteca", open, open_check),
    ("u255_actualizar_solo_lo_marcado", update, update_check),
    ("u256_comparar_pregunta_por_los_dolares", ask, ask_check),
    ("u257_cancelar_la_comparacion", cancel, cancel_check),
    ("u258_la_biblioteca_cambio_al_comparar", changed, changed_check),
    ("u259_enviar_a_la_biblioteca", send, send_check),
    ("u260_enviado", sent, sent_check),
    ("u261_enviar_pregunta_por_los_dolares", send_missing, send_missing_check),
    ("u262_no_se_puede_guardar_en_la_biblioteca", locked, locked_check),
    ("u263_proponer_los_nuevos", propose, propose_check),
    ("u264_sin_bibliotecas", none, none_check),
    ("u265_comparacion_a_960x600", small, small_check),
    ("u266_con_otra_unidad_no_pasa_el_precio", other_unit, other_unit_check),
    ("u267_la_pregunta_se_ve_a_960x600", twelve, twelve_check),
    ("u268_cada_formula_se_acepta_aparte", each_formula, each_formula_check),
    ("u269_el_motivo_cabe_a_960x600", long_reason, long_reason_check),
];

fn draft(app: &NeoApp) -> Option<&CompareDraft> {
    app.dialogs.compare.as_ref()
}

/// Cambia la biblioteca como lo haría otra sesión.
fn edit_library(app: &NeoApp, change: impl FnOnce(&mut Session)) {
    let mut s = Session::open_library(&app.libraries, &library()).expect("biblioteca");
    change(&mut s);
    s.save_library(&app.libraries).expect("guardada");
}

fn change(s: &mut Session, code: &str, change: impl FnOnce(&mut Resource)) {
    let mut r = find_in(s.doc(), M, code).expect("recurso");
    change(&mut r);
    let at = chrono::Utc::now();
    s.execute(Command::SetResource { resource: Box::new(r), at, origin: PriceChange::Captured }).expect("cambio");
}

fn price(national: Decimal, foreign: Option<Decimal>, d: u32) -> Option<CapturedPrice> {
    Some(CapturedPrice { national: Some(Money(national)), foreign: foreign.map(Money), date: day(2026, 7, d) })
}

/// Lo enviado ya se escribió en la biblioteca, o no se pudo.
fn written(app: &NeoApp) -> bool {
    app.dialogs.compare.as_ref().is_none_or(|d| !d.is_writing())
}

fn shelf(app: &NeoApp, code: &str) -> Option<Resource> {
    let s = Session::open_library(&app.libraries, &library()).ok()?;
    find_in(s.doc(), M, code)
}

fn aside() -> PathBuf {
    paths().0.join("Aparte.neodapuslib")
}

/// Otra biblioteca ocupa el archivo de la registrada mientras se revisa una copia: tiene otro
/// recurso con el mismo número interno.
fn replaced(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    app.dialogs.copy = None;
    app.dialogs.search = None;
    let other = paths().0.join("Otra.neodapuslib");
    std::fs::remove_file(&other).ok();
    let info = neodapus_domain::LibraryInfo { name: "Explosivos".into(), ..Default::default() };
    let currencies = neodapus_app::demo::demo_document().catalog.currencies;
    let catalog = neodapus_domain::Catalog { currencies, ..Default::default() };
    let empty = neodapus_app::LibraryDocument { info, catalog };
    let mut s = Session::create_library(&app.libraries, &other, &empty).expect("la otra biblioteca");
    for i in 0..6 {
        put(&mut s, resource(&format!("DINAMITA-{i}"), "Dinamita", dec!(1), day(2026, 6, 1)));
    }
    s.save_library(&app.libraries).expect("guardada");
    std::fs::copy(library(), aside()).expect("aparte");
    edit_library(app, |s| put(s, resource("CEMENTO-9", "Cemento de la maestra", dec!(9), day(2026, 6, 1))));
    std::fs::copy(library(), aside()).expect("aparte");
    check(c, "Preparar otra biblioteca", other.is_file() && aside().is_file());
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    app.search_in = Default::default();
    idle(app, 10);
    click(app, "renglon.material.MAT-003");
    press(app, Key::F5);
    settle(app);
    press(app, Key::Enter);
    double_click(app, "buscador.renglon.Maestra.material.CEMENTO-9");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|_, _| {
        std::fs::copy(paths().0.join("Otra.neodapuslib"), library()).expect("sustituida");
    }));
    click(app, "copia.aceptar");
    settle(app);
}

fn replaced_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let d = app.dialogs.copy.as_ref();
    check(
        c,
        "Si otra biblioteca ocupa el archivo de la registrada, no se copia nada y se dice cuál es",
        doc(app).is_some_and(|d| d.catalog.resources.all().iter().all(|r| !r.description.contains("Dinamita")))
            && d.is_some_and(|d| d.note.as_ref().is_some_and(|n| n.contains("Explosivos"))),
    );
}

fn replaced_search(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    note_midway(app, |app| {
        app.dialogs.search.as_ref().is_some_and(|d| d.marked.is_empty()) && found_codes(app).is_empty()
    });
    press(app, Key::Escape);
    press(app, Key::F5);
    settle(app);
    press(app, Key::Enter);
}

fn replaced_search_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Y lo que estaba marcado no pasa a ser otro recurso con el mismo número", midway());
    check(
        c,
        "F5 tampoco la usa: dice que en su lugar hay otra",
        found_codes(app).is_empty()
            && crate::script::was_drawn(ctx, "buscador.no_se_leyo")
            && app.books.problem(&library()).is_some_and(|p| p.contains("Explosivos")),
    );
    std::fs::copy(aside(), library()).expect("regresada");
}

/// Dos recursos con importe fijo: se acepta uno y después se marca el otro.
fn second_fixed(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dialogs.search = None;
    let path = paths().0.join(ext("Dos fijas"));
    let mut s = Session::new_project(ProjectInfo { name: "Dos fijas".into(), ..Default::default() });
    let mxn = |f: Decimal| neodapus_domain::Currency::described("MXN", f);
    let set = neodapus_domain::CurrencySet {
        project: neodapus_domain::Currency::described("USD", dec!(1)),
        national: mxn(dec!(20)),
        foreign: Some(neodapus_domain::Currency::described("USD", dec!(1))),
    };
    s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }).expect("monedas");
    for code in ["DOS-1", "DOS-2"] {
        let r = resource(code, "Con mínimo", dec!(100), day(2026, 6, 1));
        put(&mut s, Resource { formula_national: "max(costo, 60)".into(), ..r });
    }
    s.save_as(&app.store, &path).expect("obra con dos fórmulas");
    app.prefs.projects.push(path);
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    idle(app, 5);
    click(app, "renglon.material.MAT-003");
    press(app, Key::F5);
    settle(app);
    click(app, "buscador.otras_obras");
    click(app, "buscador.obra.Dos fijas");
    settle(app);
    press(app, Key::Escape);
    type_field(app, "buscador.texto", "mínimo");
    press(app, Key::Enter);
    click(app, "buscador.marca.DOS-1");
    click(app, "buscador.marca.DOS-2");
    click(app, "buscador.ir");
    idle(app, 5);
    click(app, "copia.marca.DOS-2");
    click(app, "copia.acepto");
    idle(app, 3);
    click(app, "copia.marca.DOS-2");
    idle(app, 3);
    click(app, "copia.aceptar");
    settle(app);
}

fn second_fixed_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Aceptada una fórmula con importe fijo, marcar otra vuelve a pedir que se acepte",
        app.dialogs.copy.as_ref().is_some_and(|d| d.counts().0 == 2)
            && find(app, M, "DOS-1").is_none()
            && find(app, M, "DOS-2").is_none(),
    );
    click(app, "copia.acepto");
    click(app, "copia.aceptar");
    settle(app);
}

/// En la obra el cable cuesta pesos y dólares; en la biblioteca, solo pesos.
fn missing(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    note_midway(app, |app| find(app, M, "DOS-1").is_some() && find(app, M, "DOS-2").is_some());
    app.injected.push_back(Injected::Call(|app, _| {
        edit_library(app, |s| change(s, "MAT-001", |r| r.price = price(dec!(90), None, 20)));
        let mut r = find(app, M, "MAT-001").expect("recurso");
        r.price = price(dec!(100), Some(dec!(5)), 1);
        let at = chrono::Utc::now();
        app.execute(Command::SetResource { resource: Box::new(r), at, origin: PriceChange::Captured });
        app.search_in = Default::default();
    }));
    idle(app, 5);
    click(app, "renglon.material.MAT-003");
    press(app, Key::F5);
    settle(app);
    press(app, Key::Enter);
    // Con más de 0.3 segundos, para que no cuente como tercer clic.
    app.injected.push_back(Injected::Call(|_, _| std::thread::sleep(std::time::Duration::from_millis(700))));
    double_click(app, "buscador.renglon.Maestra.material.MAT-001");
    idle(app, 5);
    click(app, "copia.actualizar");
    idle(app, 3);
    click(app, "copia.aceptar");
    press(app, Key::Enter);
    settle(app);
}

fn missing_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Aceptadas las dos, se copian", midway());
    let d = app.dialogs.copy.as_ref();
    check(
        c,
        "Actualizar un precio con dólares por uno que no los trae pregunta qué pasa con ellos, sin nada elegido",
        d.is_some_and(|d| d.unanswered() == 1 && d.rows[0].pick.missing.is_none())
            && crate::script::was_drawn(ctx, "copia.parte.conserva")
            && crate::script::was_drawn(ctx, "copia.parte.cero"),
    );
    check(
        c,
        "Y mientras no se contesta no cambia nada, ni con Intro",
        find(app, M, "MAT-001").is_some_and(|r| r.price == price(dec!(100), Some(dec!(5)), 1)),
    );
}

fn keep(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "copia.parte.conserva");
    idle(app, 3);
    click(app, "copia.aceptar");
    settle(app);
}

fn keep_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Conservar: quedan los pesos nuevos y los mismos dólares, sin convertir",
        find(app, M, "MAT-001").is_some_and(|r| r.price == price(dec!(90), Some(dec!(5)), 20)),
    );
    undo_once(app);
}

fn open(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    idle(app, 20);
    note_midway(app, |app| find(app, M, "MAT-001").is_some_and(|r| r.price == price(dec!(100), Some(dec!(5)), 1)));
    app.injected.push_back(Injected::Call(|app, _| {
        edit_library(app, |s| {
            change(s, "LIB-CABLE", |r| {
                (r.price, r.description) = (price(dec!(120), None, 15), "Cable con otro nombre".into())
            });
        });
    }));
    click(app, "cinta.Actualizar desde ella");
    settle(app);
}

fn open_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Un Ctrl+Z regresa el precio completo", midway());
    let d = draft(app);
    check(
        c,
        "«Actualizar desde ella» enseña lo que cambió en los que vinieron de la biblioteca, sin nada marcado",
        d.is_some_and(|d| d.items.iter().any(|i| Some(i.id) == find(app, M, "LIB-CABLE").map(|r| r.id)))
            && d.is_some_and(|d| d.counts() == (0, 0))
            && crate::script::was_drawn(ctx, "comparar.dato.Precio")
            && crate::script::was_drawn(ctx, "comparar.dato.Descripción"),
    );
    check(
        c,
        "A 1366 × 768 se ven la lista, el detalle y los botones",
        fits(ctx, &["comparar.renglon.LIB-CABLE", "comparar.dato.Precio", "comparar.aceptar", "comparar.cancelar"]),
    );
}

fn update(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "comparar.dato.Precio");
    idle(app, 3);
    click(app, "comparar.aceptar");
    settle(app);
}

fn update_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let r = find(app, M, "LIB-CABLE");
    check(
        c,
        "Se actualiza solo lo marcado: el precio sí y la descripción no",
        r.as_ref().is_some_and(|r| {
            r.price == price(dec!(120), None, 15) && r.description == "Cable de la biblioteca maestra"
        }) && draft(app).is_none(),
    );
    check(
        c,
        "La liga recuerda el precio nuevo",
        r.and_then(|r| r.origin).is_some_and(|o| o.copied_national == Some(Money(dec!(120)))),
    );
    undo_once(app);
}

/// El de la obra tiene dólares y el de la biblioteca no.
fn ask(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    note_midway(app, |app| find(app, M, "LIB-CABLE").is_some_and(|r| r.national_cost().0 != dec!(120)));
    app.injected.push_back(Injected::Call(|app, _| {
        let mut r = find(app, M, "LIB-CABLE").expect("recurso");
        r.price = price(dec!(100), Some(dec!(5)), 1);
        let at = chrono::Utc::now();
        app.execute(Command::SetResource { resource: Box::new(r), at, origin: PriceChange::Captured });
    }));
    click(app, "renglon.material.LIB-CABLE");
    idle(app, 3);
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::CompareWithLibrary { selected: true })));
    settle(app);
    click(app, "comparar.precios");
    idle(app, 3);
    click(app, "comparar.aceptar");
    settle(app);
    note_midway(app, |app| {
        draft(app).is_some_and(|d| d.items.len() == 1)
            && find(app, M, "LIB-CABLE").is_some_and(|r| r.price == price(dec!(100), Some(dec!(5)), 1))
    });
    click(app, "comparar.parte.cero");
    idle(app, 3);
    click(app, "comparar.aceptar");
    settle(app);
}

fn ask_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Al comparar uno solo también pregunta por los dólares, y un Ctrl+Z regresó lo anterior", midway());
    check(
        c,
        "Quitar: los pesos nuevos y los dólares en cero",
        find(app, M, "LIB-CABLE").is_some_and(|r| r.price == price(dec!(120), Some(dec!(0)), 15)),
    );
}

fn cancel(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::CompareWithLibrary { selected: false });
    settle(app);
    click(app, "comparar.todo");
    idle(app, 3);
    note_midway(app, |app| draft(app).is_some_and(|d| d.counts().0 > 0));
    press(app, Key::Escape);
}

fn cancel_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "«Marcar todo» marca lo que se puede pasar", midway());
    check(
        c,
        "Esc cierra la comparación sin cambiar nada",
        draft(app).is_none()
            && find(app, M, "LIB-CABLE").is_some_and(|r| r.description == "Cable de la biblioteca maestra"),
    );
}

fn changed(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::CompareWithLibrary { selected: false });
    settle(app);
    click(app, "comparar.todo");
    app.injected.push_back(Injected::Call(|app, _| {
        edit_library(app, |s| change(s, "LIB-CABLE", |r| r.description = "Cambió otra vez".into()));
    }));
    click(app, "comparar.aceptar");
    settle(app);
}

fn changed_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Si la biblioteca cambió mientras se comparaba, no se pasa nada, se enseña lo nuevo y se quitan las marcas",
        draft(app).is_some_and(|d| d.note.as_ref().is_some_and(|n| n.contains("cambió")) && d.counts() == (0, 0))
            && find(app, M, "LIB-CABLE").is_some_and(|r| r.description == "Cable de la biblioteca maestra"),
    );
    press(app, Key::Escape);
}

fn send(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "renglon.material.MAT-002");
    app.injected.push_back(Injected::Call(|app, _| {
        let ids = ["MAT-002", "LIB-CABLE"].map(|x| find(app, M, x).expect("recurso").id);
        app.views.list(crate::state::ListPlace::Catalog(M)).select_all(&ids);
    }));
    idle(app, 3);
    click(app, "cinta.Enviar a ella");
    settle(app);
}

fn send_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "«Enviar a ella»: el nuevo viene marcado y el que ya está se compara sin nada marcado",
        draft(app).is_some_and(|d| d.items.len() == 2 && d.counts() == (0, 1)),
    );
    click(app, "comparar.aceptar");
    settle(app);
    app.injected.push_back(Injected::Until(written, 500));
    idle(app, 5);
}

fn sent(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    idle(app, 5);
}

fn sent_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let there = shelf(app, "MAT-002");
    let own = find(app, M, "MAT-002");
    check(
        c,
        "Llega a la biblioteca con su ficha y su precio, y sin liga",
        there.as_ref().zip(own.as_ref()).is_some_and(|(a, b)| {
            (&a.description, &a.unit, a.price) == (&b.description, &b.unit, b.price) && a.origin.is_none()
        }),
    );
    check(
        c,
        "Lo que no se marcó no cambió allá, y la obra tampoco",
        shelf(app, "LIB-CABLE").is_some_and(|r| r.description == "Cambió otra vez")
            && own.is_some_and(|r| r.origin.is_none())
            && draft(app).is_none(),
    );
}

/// En la biblioteca hay dólares y en la obra no.
fn send_missing(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        edit_library(app, |s| change(s, "MAT-002", |r| r.price = price(dec!(50), Some(dec!(7)), 1)));
        let mut r = find(app, M, "MAT-002").expect("recurso");
        r.price = price(dec!(60), None, 25);
        let (id, at) = (r.id, chrono::Utc::now());
        app.execute(Command::SetResource { resource: Box::new(r), at, origin: PriceChange::Captured });
        app.open_compare(ctx, Way::Send, Some(vec![id]));
    }));
    settle(app);
    click(app, "comparar.dato.Precio");
    idle(app, 3);
    click(app, "comparar.aceptar");
    settle(app);
    note_midway(app, |app| shelf(app, "MAT-002").is_some_and(|r| r.price == price(dec!(50), Some(dec!(7)), 1)));
    click(app, "comparar.parte.conserva");
    idle(app, 3);
    click(app, "comparar.aceptar");
    settle(app);
    idle(app, 5);
    app.injected.push_back(Injected::Until(written, 500));
    idle(app, 5);
}

fn send_missing_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    if let Some(why) = draft(app).and_then(|d| d.note.as_ref()) {
        tracing::warn!("prueba: no se envió: {why}");
    }
    check(c, "Al enviar también pregunta por los dólares de la biblioteca antes de escribir", midway());
    check(
        c,
        "Conservar deja los dólares que tenía la biblioteca con los pesos de la obra",
        shelf(app, "MAT-002").is_some_and(|r| r.price == price(dec!(60), Some(dec!(7)), 25)) && draft(app).is_none(),
    );
}

/// Otra sesión tiene tomado el archivo.
fn locked(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        let id = find(app, M, "MAT-003").expect("recurso").id;
        app.open_compare(ctx, Way::Send, Some(vec![id]));
    }));
    settle(app);
    app.injected.push_back(Injected::Call(|_, _| {
        let path = library();
        let mut p = std::fs::metadata(&path).expect("biblioteca").permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&path, p).expect("solo lectura");
    }));
    click(app, "comparar.aceptar");
    settle(app);
    app.injected.push_back(Injected::Until(written, 500));
    idle(app, 8);
}

fn locked_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let path = library();
    let said = draft(app).is_some_and(|d| d.note.as_ref().is_some_and(|n| n.contains("No se envió nada")));
    // Con permisos de administrador el archivo se puede escribir igual.
    let wrote = draft(app).is_none() && shelf(app, "MAT-003").is_some();
    let mut p = std::fs::metadata(&path).expect("biblioteca").permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    p.set_readonly(false);
    std::fs::set_permissions(&path, p).expect("otra vez de escritura");
    check(
        c,
        "Si no se puede guardar en la biblioteca, se dice y queda como estaba",
        said && shelf(app, "MAT-003").is_none() || wrote,
    );
    app.dialogs.compare = None;
}

fn propose(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::ReferenceLibrary));
    idle(app, 5);
    note_midway(app, |app| !app.prefs.propose_new);
    click(app, "bibliotecas.proponer");
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
        let r = resource("NUEVO-9", "Dado de alta en la obra", dec!(9), day(2026, 7, 1));
        app.execute(Command::AddResource { resource: Box::new(r), at: chrono::Utc::now() });
    }));
    settle(app);
}

fn propose_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "«Proponer enviar cada recurso nuevo» viene apagada", midway());
    let new = find(app, M, "NUEVO-9").map(|r| r.id);
    check(
        c,
        "Encendida, un alta en la obra abre la ventana para enviarlo, y nada se envía sin confirmar",
        draft(app).is_some_and(|d| d.items.len() == 1 && Some(d.items[0].id) == new) && shelf(app, "NUEVO-9").is_none(),
    );
    press(app, Key::Escape);
}

fn none(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.prefs.propose_new = false;
    let uid = app.prefs.libraries.active().map(|e| e.file_uid.clone()).unwrap_or_default();
    app.prefs.libraries.forget(&uid);
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    app.dispatch(ctx, Action::CompareWithLibrary { selected: false });
    idle(app, 5);
}

fn none_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Sin bibliotecas registradas, comparar lleva a donde se registran",
        draft(app).is_none() && app.active_view() == Some(ViewId::ReferenceLibrary),
    );
    app.register_library(&library());
}

fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    edit_library(app, |s| change(s, "LIB-CABLE", |r| r.price = price(dec!(130), None, 28)));
    app.injected.push_back(Injected::Call(|app, ctx| {
        let mut r = find(app, M, "LIB-CABLE").expect("recurso");
        r.price = price(dec!(100), Some(dec!(5)), 1);
        let at = chrono::Utc::now();
        app.execute(Command::SetResource { resource: Box::new(r), at, origin: PriceChange::Captured });
        app.dispatch(ctx, Action::CompareWithLibrary { selected: false });
    }));
    settle(app);
    idle(app, 15);
    click(app, "comparar.precios");
    idle(app, 5);
}

fn small_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let keys = ["comparar.biblioteca", "comparar.renglon.LIB-CABLE", "comparar.dato.Precio"];
    let more = ["comparar.falta", "comparar.aceptar", "comparar.cancelar"];
    check(
        c,
        "A 960 × 600 la comparación enseña la lista, los datos y los botones",
        fits(ctx, &keys) && fits(ctx, &more),
    );
    app.dispatch(ctx, Action::Save);
    check(c, "La obra se guarda", project().is_file() && !app.is_dirty());
}

/// La biblioteca vende el cable por kilo y la obra lo tiene en metros.
fn other_unit(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dialogs.compare = None;
    low_screen(ctx);
    edit_library(app, |s| change(s, "LIB-CABLE", |r| (r.unit, r.price) = ("kg".into(), price(dec!(140), None, 29))));
    app.dispatch(ctx, Action::CompareWithLibrary { selected: false });
    settle(app);
    idle(app, 15);
    click(app, "comparar.renglon.LIB-CABLE");
    click(app, "comparar.precios");
    click(app, "comparar.dato.Precio");
    click(app, "comparar.todo");
    idle(app, 5);
}

fn other_unit_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    use neodapus_app::compare::Datum;
    let own = find(app, M, "LIB-CABLE");
    let why = draft(app).and_then(|d| {
        let id = own.as_ref()?.id;
        let neodapus_app::send::Item::There(row) = &d.items.iter().find(|i| i.id == id)?.item else { return None };
        let marked = d.choice.get(&row.target).is_some_and(|x| x.contains(&Datum::Price));
        let price = row.differences().iter().find(|x| x.datum == Datum::Price)?;
        (!marked).then(|| price.blocked.clone())?
    });
    check(
        c,
        "Con otra unidad el precio no se puede marcar, ni con «Marcar los precios», y se dicen las dos unidades",
        why.is_some_and(|w| w.contains("«m»") && w.contains("«kg»") && w.contains("no son compatibles")),
    );
    let unit = draft(app).is_some_and(|d| d.choice.values().any(|x| x.contains(&Datum::Unit)));
    let some = draft(app).is_some_and(|d| d.choice.values().any(|x| x.contains(&Datum::Description)));
    check(
        c,
        "«Marcar todo» marca lo demás y no cambia la unidad; junto a ella se dice en qué quedaría el precio",
        some && !unit && crate::script::was_drawn(ctx, "comparar.nota.Unidad"),
    );
    check(
        c,
        "Y el recurso de la obra conserva sus pesos y sus dólares",
        own.is_some_and(|r| r.unit == "m" && r.price == price(dec!(100), Some(dec!(5)), 1)),
    );
}

const MOTORS: &str = "Precios unitarios de motores del Bajío 2026 (copia)";

/// Doce motores en pesos y dólares. Su biblioteca, en dólares, ya no trae los dólares y cambió
/// sus fórmulas por otras con importe fijo.
fn twelve(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    use neodapus_app::transfer::{Pick, command};
    use neodapus_domain::Currency;
    app.dialogs.compare = None;
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    let path = paths().0.join("Motores.neodapuslib");
    std::fs::remove_file(&path).ok();
    let currencies = neodapus_domain::CurrencySet {
        project: Currency::described("USD", dec!(1)),
        national: Currency::described("MXN", dec!(20)),
        foreign: Some(Currency::described("USD", dec!(1))),
    };
    let info = neodapus_domain::LibraryInfo { name: MOTORS.into(), ..Default::default() };
    let catalog = neodapus_domain::Catalog { currencies, ..Default::default() };
    let empty = neodapus_app::LibraryDocument { info, catalog };
    let mut s = Session::create_library(&app.libraries, &path, &empty).expect("biblioteca de motores");
    let codes: Vec<String> = (0..12).map(|i| format!("MOTOR-{i:02}")).collect();
    for code in &codes {
        let mut r = resource(code, "Motor trifásico jaula de ardilla de 7.5 HP, 220/440 V", dec!(1), day(2026, 6, 1));
        r.price = price(dec!(123456.78), Some(dec!(98765.43)), 1);
        put(&mut s, r);
    }
    s.save_library(&app.libraries).expect("guardada");
    let book = neodapus_app::sources::Book::read(&neodapus_store::SqliteSourceStore, &path).expect("leída");
    let picks: Vec<Pick> = book.file.doc.catalog.resources.all().iter().map(|r| Pick::new(0, r.id)).collect();
    let all = doc(app).and_then(|d| command(&d, true, &[book.source()], &picks, true, chrono::Utc::now()));
    app.execute(all.expect("doce motores"));
    for code in &codes {
        change(&mut s, code, |r| {
            r.price = price(dec!(120000), None, 9);
            (r.formula_national, r.formula_foreign) = ("max(costo, 60)".into(), "costo + 5".into());
        });
    }
    s.save_library(&app.libraries).expect("guardada otra vez");
    app.register_library(&path);
    let uid = s.library_uid().map(str::to_string);
    app.prefs.libraries.set_active(uid.as_deref());
    app.dispatch(ctx, Action::CompareWithLibrary { selected: false });
    settle(app);
    idle(app, 15);
    click(app, "comparar.precios");
    idle(app, 5);
}

/// Se dibujó completo dentro del detalle, sin tener que bajar.
fn in_detail(ctx: &egui::Context, keys: &[&str]) -> bool {
    let Some(area) = crate::script::last_rect(ctx, "comparar_detalle") else { return false };
    keys.iter()
        .all(|k| crate::script::last_rect(ctx, k).is_some_and(|r| area.top() <= r.top() && r.bottom() <= area.bottom()))
}

fn twelve_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let answers = ["comparar.dato.Precio", "comparar.pregunta", "comparar.parte.conserva", "comparar.parte.cero"];
    check(
        c,
        "A 960 × 600 la pregunta por los dólares y sus dos respuestas se ven junto al precio, sin bajar",
        in_detail(ctx, &answers) && draft(app).is_some_and(|d| d.counts() == (12, 0) && d.answers.is_empty()),
    );
    check(
        c,
        "Se ven también los importes que faltan, cómo contestarlos juntos y los botones",
        fits(ctx, &["comparar.falta", "comparar.todos.conserva", "comparar.todos.cero", "comparar.aceptar"]),
    );
}

fn each_formula(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    idle(app, 15);
    click(app, "comparar.nada");
    click(app, "comparar.dato.Fórmula nacional");
    idle(app, 3);
    click(app, "comparar.acepto");
    idle(app, 3);
    note_midway(app, |app| draft(app).is_some_and(|d| d.accepted.len() == 1));
    click(app, "comparar.dato.Fórmula extranjera");
    idle(app, 3);
    click(app, "comparar.aceptar");
    settle(app);
}

fn each_formula_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Aceptar la fórmula nacional vale solo para ella", midway());
    let same = (0..12).all(|i| find(app, M, &format!("MOTOR-{i:02}")).is_some_and(|r| r.formula_foreign.is_empty()));
    check(
        c,
        "Marcar después la extranjera vuelve a pedirlo, y mientras tanto no cambia nada",
        same && draft(app).is_some(),
    );
    app.dialogs.compare = None;
    app.dispatch(ctx, Action::Save);
}

/// Copiar uno que ya existe con otra unidad, desde una biblioteca de nombre largo.
fn long_reason(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    let mut s = Session::open_library(&app.libraries, &paths().0.join("Motores.neodapuslib")).expect("motores");
    change(&mut s, "MOTOR-00", |r| r.unit = "juego de 12".into());
    s.save_library(&app.libraries).expect("guardada");
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    app.search_in = Default::default();
    idle(app, 15);
    click(app, "renglon.material.DOS-1");
    press(app, Key::F5);
    settle(app);
    press(app, Key::Enter);
    // Con más de 0.3 segundos, para que no cuente como tercer clic.
    app.injected.push_back(Injected::Call(|_, _| std::thread::sleep(std::time::Duration::from_millis(700))));
    double_click(app, &format!("buscador.renglon.{MOTORS}.material.MOTOR-00"));
    idle(app, 8);
}

fn long_reason_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let keys = ["copia.no_se_puede", "copia.actualizar", "copia.cancelar", "copia.aceptar"];
    check(
        c,
        "A 960 × 600, al copiar se leen completos el motivo de la unidad y los botones",
        app.dialogs.copy.is_some() && fits(ctx, &keys),
    );
}
