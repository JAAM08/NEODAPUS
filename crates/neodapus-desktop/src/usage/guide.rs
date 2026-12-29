//! El recorrido de Antonio en Windows (`docs/RECORRIDO_M1.2.md`), en el orden de la hoja y con sus
//! mismos datos, en lo que no pide Excel ni ventanas del sistema: partes B, D y E. Las demás están
//! una por una en los pasos anteriores.

use neodapus_domain::{AttachmentOwner, Resource};

use super::lists::undo_once;
use super::search::{day, found_codes, press, put, resource, settle};
use super::*;

pub(super) const STEPS: [(&str, Setup, Setup); 13] = [
    ("u356_guia_proveedores_y_cotizar", quote, quote_check),
    ("u357_guia_comparar_y_aplicar", compare, compare_check),
    ("u358_guia_precio_dudoso", doubtful, doubtful_check),
    ("u359_guia_lo_aplicado_se_protege", locked, locked_check),
    ("u360_guia_historial_y_precio_reciente", history, history_check),
    ("u361_guia_enviar_cinco_con_documento", send, send_check),
    ("u362_guia_traer_los_cinco", bring, bring_check),
    ("u363_guia_actualizar_tres_distintos", update, update_check),
    ("u364_guia_repetidos", repeated, repeated_check),
    ("u365_guia_homologar", unite, unite_check),
    ("u366_guia_el_sustituido_y_su_clave", replaced, replaced_check),
    ("u367_guia_revertir", restore, restore_check),
    ("u368_guia_depurar", purge, purge_check),
];

const M: ResourceKind = ResourceKind::Material;
const CODE: &str = "MAT-007";
const SHELF: &str = "Biblioteca del recorrido";
const FIVE: [&str; 5] = ["R-1", "R-2", "R-3", "R-4", "R-5"];

fn dir() -> PathBuf {
    paths().0.join("guia")
}

fn catalog(app: &NeoApp) -> &neodapus_domain::Catalog {
    &app.session.as_ref().expect("obra").doc().catalog
}

fn cost(app: &NeoApp, code: &str) -> Option<Decimal> {
    find(app, M, code)?.price?.national.map(|m| m.0)
}

fn view(app: &mut NeoApp, ctx: &egui::Context, view: ViewId) {
    app.dispatch(ctx, Action::OpenView(view));
    idle(app, 8);
}

fn view_next(app: &mut NeoApp, view: ViewId) {
    static NEXT: Mutex<VecDeque<ViewId>> = Mutex::new(VecDeque::new());
    NEXT.lock().expect("estado de la prueba").push_back(view);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let view = NEXT.lock().expect("estado de la prueba").pop_front().expect("vista");
        app.dispatch(ctx, Action::OpenView(view));
    }));
    idle(app, 8);
}

fn enter(app: &mut NeoApp) {
    press(app, Key::Enter);
}

fn prepare(name: &str) {
    let path = dir().join(name);
    std::fs::write(&path, format!("%PDF-1.7\n{name}\n%%EOF\n")).expect("documento de la prueba");
    crate::script::prepare_pick(path);
}

/// Una cotización de un renglón, como se captura a mano: `tax`, con IVA del 16 %.
fn capture(app: &mut NeoApp, supplier: &str, folio: &str, tax: bool, line: &[&str]) {
    view_next(app, ViewId::Quotes);
    press(app, Key::Insert);
    click(app, "cotizacion.proveedor");
    click(app, &format!("cotizacion.proveedor.{supplier}"));
    type_field(app, "cotizacion.folio", folio);
    click(app, "cotizacion.moneda.nacional");
    if tax {
        click(app, "cotizacion.con_iva");
        type_field(app, "cotizacion.tasa", "16");
    } else {
        click(app, "cotizacion.sin_iva");
    }
    click(app, "cotizacion.aceptar");
    enter(app);
    click(app, "buscador.naturaleza");
    click(app, "buscador.naturaleza.material");
    click(app, &format!("buscador.marca.{CODE}"));
    click(app, "buscador.ir");
    for text in line {
        type_cell(app, text);
        idle(app, 2);
        press(app, Key::Tab);
    }
    push(app, key(Key::Enter, ctrl()));
    idle(app, 5);
}

// ------------------------------------------------------------------ Parte B

fn quote(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    app.prefs.show_context = false;
    std::fs::create_dir_all(dir()).expect("carpeta de la guía");
    let path = dir().join(ext("Cotizaciones"));
    app.store.save(&path, &neodapus_app::demo::demo_document()).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(path));
    view(app, ctx, ViewId::Suppliers);
    for name in ["Proveedor A", "Proveedor B", "proveedor a"] {
        press(app, Key::Insert);
        idle(app, 5);
        type_cell(app, name);
        enter(app);
    }
    note_midway(app, |app| catalog(app).suppliers.all().len() == 2 && app.views.purchasing.is_open());
    press(app, Key::Escape);
    click(app, "proveedor.descartar");
    capture(app, "Proveedor A", "A-1", true, &["1160", "caja", "100"]);
    click(app, "cotizaciones.renglon.Proveedor A.A-1");
    click(app, "cotizaciones.documentos");
    app.injected.push_back(Injected::Call(|_, _| prepare("cotización A.pdf")));
    click(app, "documentos.agregar");
    idle(app, 5);
    click(app, "documentos.cerrar");
    idle(app, 5);
}

fn quote_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 4: el proveedor repetido no entra y su ventana sigue abierta", midway());
    let all = catalog(app);
    check(c, "Guía 5: $1,160 por caja de 100 m con IVA queda en $10.00 por metro y MAT-007 sigue en $9.10", {
        all.quote_lines.all().iter().map(|l| l.comparable_price).collect::<Vec<_>>() == [Some(Money(dec!(10)))]
            && cost(app, CODE) == Some(dec!(9.10))
    });
    let own = |a: &&neodapus_domain::Attachment| matches!(a.owner, AttachmentOwner::Quote(_));
    check(c, "Guía 5: la cotización lleva su documento", all.attachments.all().iter().filter(own).count() == 1);
}

fn compare(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    capture(app, "Proveedor B", "B-1", false, &["9.80"]);
    view_next(app, ViewId::QuoteComparison);
    click(app, "comparativo.mas_bajos");
    click(app, "comparativo.aplicar");
    idle(app, 8);
}

fn compare_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 6: la vista previa espera y todavía no cambia el precio", {
        crate::script::was_drawn(ctx, "aplicar.aceptar") && cost(app, CODE) == Some(dec!(9.10))
    });
    click(app, "aplicar.aceptar");
    idle(app, 5);
    note_midway(app, |app| cost(app, CODE) == Some(dec!(9.80)));
    undo_once(app);
    note_midway(app, |app| cost(app, CODE) == Some(dec!(9.10)));
    push(app, key(Key::Y, ctrl()));
    idle(app, 5);
    note_midway(app, |app| cost(app, CODE) == Some(dec!(9.80)));
}

fn doubtful(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 6: se aplica la de B, Ctrl+Z regresa $9.10 y Ctrl+Y repite $9.80", midway());
    capture(app, "Proveedor B", "B-2", false, &["0.98"]);
    view_next(app, ViewId::QuoteComparison);
    click(app, "comparativo.ninguno");
    click(app, "comparativo.mas_bajos");
    note_midway(app, |app| app.views.purchasing.comparison.picks.lines().is_empty());
    click(app, &format!("comparativo.renglon.{CODE}"));
    click(app, "comparativo.elegir.0");
    note_midway(app, |app| {
        let picks = app.views.purchasing.comparison.picks.lines();
        let price = picks.values().next().and_then(|l| catalog(app).quote_lines.get(*l)).map(|l| l.original_price);
        price == Some(Money(dec!(0.98)))
    });
    click(app, "comparativo.aplicar");
    idle(app, 5);
    click(app, "aplicar.aceptar");
    idle(app, 5);
}

fn doubtful_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 7: «Elegir los más bajos» no toma la dudosa, y a mano sí se puede elegir", midway());
    check(c, "Guía 7: al aplicarla avisa y no pasa sin aceptarlo", {
        crate::script::was_drawn(ctx, "aplicar.acepta.MAT-007") && cost(app, CODE) == Some(dec!(9.80))
    });
}

fn applied_line(app: &NeoApp) -> Option<neodapus_domain::QuoteLine> {
    let q = catalog(app).quotes.all().iter().find(|q| q.folio == "B-1")?.id;
    catalog(app).quote_lines.all().iter().find(|l| l.quote == q).cloned()
}

fn locked(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    view_next(app, ViewId::Quotes);
    click(app, "cotizaciones.renglon.Proveedor B.B-1");
    click(app, "cotizaciones.renglones");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        // El campo del precio está apagado: se intenta de todos modos.
        if crate::script::was_drawn(ctx, "renglones.precio.0") {
            type_field(app, "renglones.precio.0", "5");
        }
        push(app, key(Key::Enter, ctrl()));
        idle(app, 5);
    }));
    idle(app, 20);
    note_midway(app, |app| applied_line(app).map(|l| l.original_price) == Some(Money(dec!(9.80))));
}

fn locked_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 8: el precio de una cotización aplicada no cambia", midway());
    press(app, Key::Escape);
    click(app, "cotizaciones.eliminar");
    click(app, "cotizaciones.terminar.aceptar");
    note_midway(app, |app| applied_line(app).is_some());
    click(app, "cotizaciones.terminar.cancelar");
    click(app, "cotizaciones.anular");
    click(app, "cotizaciones.terminar.aceptar");
    idle(app, 5);
    note_midway(app, |app| {
        catalog(app).quotes.all().iter().any(|q| q.folio == "B-1" && q.voided) && cost(app, CODE) == Some(dec!(9.80))
    });
}

fn listed(app: &NeoApp) -> Vec<String> {
    let s = app.session.as_ref().expect("obra");
    let place = ListPlace::Catalog(M);
    let q = &app.views.lists.get(&place).expect("lista").query;
    let v = neodapus_app::resource_list::build(&s.doc().catalog, s.costs(), place.list(), q, None);
    v.ids.iter().filter_map(|id| s.doc().catalog.resources.get(*id)).map(|r| r.code.clone()).collect()
}

fn history(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 8: no se elimina, sí se anula, y MAT-007 sigue en $9.80", midway());
    app.prefs.show_context = true;
    view_next(app, ListPlace::Catalog(M).view());
    click(app, &format!("celda.{CODE}.Code"));
    click(app, "panel.Precios");
    click(app, "panel.historial.ver.0");
    type_field(app, "registro.nota", "Nota del recorrido");
    push(app, key(Key::Enter, ctrl()));
    idle(app, 5);
    click(app, "lista.precio_viejo");
    idle(app, 3);
    type_cell(app, "10");
    enter(app);
}

fn history_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let noted = find(app, M, CODE).and_then(|r| catalog(app).prices.of(r.id).cloned());
    check(c, "Guía 9: cambia solo la nota del registro", {
        noted.is_some_and(|h| h.records().iter().filter(|r| r.note == "Nota del recorrido").count() == 1)
            && cost(app, CODE) == Some(dec!(9.80))
    });
    let list = listed(app);
    check(c, "Guía 9: con Precio reciente de 10 días, MAT-007 no sale y otros sí", {
        !list.is_empty() && !list.contains(&CODE.to_string())
    });
    app.views.list(ListPlace::Catalog(M)).query.clear_filters();
    app.prefs.show_context = false;
}

// ------------------------------------------------------------------ Parte D

fn shelf_path() -> PathBuf {
    dir().join(format!("{SHELF}.{}", neodapus_app::LIBRARY_FILE_EXTENSION))
}

fn own_path(name: &str) -> PathBuf {
    dir().join(ext(name))
}

fn new_project(name: &str, codes: &[(&str, Decimal)]) -> neodapus_app::Session {
    let mut s = neodapus_app::Session::new_project(ProjectInfo { name: name.into(), ..Default::default() });
    let money = |code: &str, f| neodapus_domain::Currency::described(code, f);
    let set = neodapus_domain::CurrencySet {
        project: money("MXN", dec!(1)),
        national: money("MXN", dec!(1)),
        foreign: Some(money("USD", dec!(0.05))),
    };
    s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }).expect("monedas");
    for (code, cost) in codes {
        put(&mut s, resource(code, &format!("Material {code} del recorrido"), *cost, day(2026, 12, 1)));
    }
    s
}

fn send(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let own: Vec<_> = FIVE.iter().chain(&["R-6"]).zip([10, 20, 30, 40, 50, 60]).collect();
    let own: Vec<_> = own.into_iter().map(|(code, n)| (*code, Decimal::from(n))).collect();
    new_project("Obra A", &own).save_as(&app.store, &own_path("Obra A")).expect("obra A");
    new_project("Obra B", &[("OTRO", dec!(1))]).save_as(&app.store, &own_path("Obra B")).expect("obra B");
    app.prefs.default_dir = Some(dir());
    // Como en el equipo de Antonio, que no tiene ninguna.
    app.prefs.libraries.set_active(None);
    app.dispatch(ctx, Action::OpenPath(own_path("Obra A")));
    view(app, ctx, ViewId::ReferenceLibrary);
    click(app, "bibliotecas.nueva");
    idle(app, 5);
    type_cell(app, SHELF);
    enter(app);
    idle(app, 5);
    note_midway(app, |app| app.prefs.libraries.active().is_some_and(|e| e.name == SHELF));
    view_next(app, ListPlace::Catalog(M).view());
    click(app, "celda.R-1.Code");
    app.injected.push_back(Injected::Call(|_, _| prepare("ficha R-1.pdf")));
    push(app, key(Key::J, ctrl() | Modifiers::SHIFT));
    idle(app, 5);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        let ids: Vec<_> = FIVE.iter().filter_map(|x| find(app, M, x)).map(|r| r.id).collect();
        app.views.list(ListPlace::Catalog(M)).select_all(&ids);
    }));
    idle(app, 5);
    click(app, "cinta.Enviar a ella");
    settle(app);
    click(app, "comparar.documentos");
    idle(app, 5);
}

fn send_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 15: la primera biblioteca nace activa", midway());
    click(app, "comparar.aceptar");
    settle(app);
    app.injected.push_back(Injected::Until(|app| app.task.is_none(), 500));
    idle(app, 5);
    note_midway(app, |app| {
        let there = neodapus_app::Session::open_library(&app.libraries, &shelf_path()).ok();
        let whole = there.is_some_and(|s| {
            let c = &s.doc().catalog;
            FIVE.iter().all(|x| find_in(s.doc(), M, x).is_some())
                && (c.resources.all().len(), c.attachments.all().len()) == (5, 1)
        });
        whole && !app.is_dirty()
    });
}

fn search_five(app: &mut NeoApp) {
    click(app, "celda.OTRO.Code");
    press(app, Key::F5);
    settle(app);
    enter(app);
}

fn bring(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 15: entran los cinco con el documento, y la obra no cambia", midway());
    app.dispatch(ctx, Action::OpenPath(own_path("Obra B")));
    view(app, ctx, ListPlace::Catalog(M).view());
    search_five(app);
    note_midway(app, |app| found_codes(app) == FIVE);
    for code in FIVE {
        click(app, &format!("buscador.marca.{code}"));
    }
    click(app, "buscador.ir");
    idle(app, 8);
}

fn all_five(app: &NeoApp) -> bool {
    FIVE.iter().zip([10, 20, 30, 40, 50]).all(|(x, n)| cost(app, x) == Some(Decimal::from(n)))
}

fn bring_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 16: F5 enseña los cinco de la biblioteca", midway());
    click(app, "copia.aceptar");
    settle(app);
    note_midway(app, |app| all_five(app) && catalog(app).attachments.all().is_empty());
    undo_once(app);
    note_midway(app, |app| FIVE.iter().all(|x| find(app, M, x).is_none()));
    push(app, key(Key::Y, ctrl()));
    idle(app, 5);
    note_midway(app, all_five);
    // Guía 17: otra vez uno que ya está.
    search_five(app);
    click(app, "buscador.marca.R-1");
    click(app, "buscador.ir");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|_, ctx| {
        let offered = ["copia.conservar", "copia.actualizar"].iter().all(|k| crate::script::was_drawn(ctx, k));
        MIDWAY.lock().expect("estado de la prueba").push(offered);
    }));
    press(app, Key::Escape);
    press(app, Key::Escape);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn change(s: &mut neodapus_app::Session, code: &str, f: impl FnOnce(&mut Resource)) {
    let mut r = find_in(s.doc(), M, code).expect("recurso");
    f(&mut r);
    let origin = neodapus_domain::PriceChange::Captured;
    s.execute(Command::SetResource { resource: Box::new(r), at: chrono::Utc::now(), origin }).expect("cambio");
}

fn national(r: &mut Resource, n: Decimal) {
    r.price.as_mut().expect("precio").national = Some(Money(n));
}

/// El precio de R‑1; la unidad y el precio de R‑2; y R‑3, que aquí tiene dólares.
fn update(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 16 y 17: llegan con su precio y sin documento; Ctrl+Z, Ctrl+Y; y uno repetido se pregunta", {
        midway() && catalog(app).resources.all().iter().filter(|r| r.code == "R-1").count() == 1
    });
    let mut s = neodapus_app::Session::open_library(&app.libraries, &shelf_path()).expect("biblioteca");
    change(&mut s, "R-1", |r| national(r, dec!(11)));
    change(&mut s, "R-2", |r| {
        r.unit = "pza".into();
        national(r, dec!(22));
    });
    change(&mut s, "R-3", |r| national(r, dec!(33)));
    s.save_library(&app.libraries).expect("guardada");
    let mut own = find(app, M, "R-3").expect("R-3");
    own.price.as_mut().expect("precio").foreign = Some(Money(dec!(2)));
    let origin = neodapus_domain::PriceChange::Captured;
    app.execute(Command::SetResource { resource: Box::new(own), at: chrono::Utc::now(), origin });
    let compare = Injected::Call(|app, ctx| app.dispatch(ctx, Action::CompareWithLibrary { selected: false }));
    app.injected.push_back(compare);
    settle(app);
    press(app, Key::Escape);
    note_midway(app, |app| cost(app, "R-1") == Some(dec!(10)));
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::CompareWithLibrary { selected: false });
    }));
    settle(app);
    app.injected.push_back(Injected::Call(|_, ctx| {
        let seen = FIVE.map(|x| crate::script::was_drawn(ctx, &format!("comparar.renglon.{x}")));
        MIDWAY.lock().expect("estado de la prueba").push(seen == [true, true, true, false, false]);
    }));
    click(app, "comparar.todo");
    idle(app, 3);
    click(app, "comparar.aceptar");
    settle(app);
    // La pregunta sale en el detalle del tercero.
    click(app, "comparar.renglon.R-3");
    drawn_midway!(app, "comparar.parte.conserva");
    note_midway(app, |app| cost(app, "R-1") == Some(dec!(10)));
    click(app, "comparar.parte.conserva");
    idle(app, 3);
    click(app, "comparar.aceptar");
    settle(app);
}

fn update_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 18: Esc no cambia nada, salen solo los tres y pregunta por los dólares antes de cambiar", midway());
    check(c, "Guía 18: pasa el precio del primero; del segundo, ni su precio ni su unidad", {
        let second = find(app, M, "R-2");
        cost(app, "R-1") == Some(dec!(11))
            && second.is_some_and(|r| r.unit == "m" && r.national_cost() == Money(dec!(20)))
    });
    let third = find(app, M, "R-3").and_then(|r| r.price);
    check(c, "Guía 18: el tercero queda con los pesos nuevos y conserva sus dólares", {
        third.is_some_and(|p| (p.national, p.foreign) == (Some(Money(dec!(33))), Some(Money(dec!(2)))))
    });
}

// ------------------------------------------------------------------ Parte E

fn repeated(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let mut s = new_project("Repetidos", &[("TUB-9", dec!(95))]);
    for (code, unit, cost) in
        [("REP-1", "m", dec!(10)), ("REP-2", "m", dec!(12)), ("REP-3", "rollo", dec!(900)), ("REP-4", "m", dec!(11))]
    {
        let mut r = Resource { unit: unit.into(), ..resource(code, "Cable de prueba 12 AWG", cost, day(2026, 12, 1)) };
        if code == "REP-4" {
            r.price.as_mut().expect("precio").foreign = Some(Money(dec!(1)));
        }
        put(&mut s, r);
    }
    // Uno con dos precios, que solo se desactiva.
    change(&mut s, "TUB-9", |r| national(r, dec!(99)));
    s.save_as(&app.store, &own_path("Repetidos")).expect("obra de repetidos");
    app.dispatch(ctx, Action::OpenPath(own_path("Repetidos")));
    view(app, ctx, ViewId::Duplicates);
    idle(app, 20);
    app.injected.push_back(Injected::Call(|_, ctx| {
        MIDWAY.lock().expect("estado de la prueba").push(crate::script::was_drawn(ctx, "duplicados.grupo.REP-1"));
    }));
    for text in ["70", "90"] {
        click(app, "duplicados.parecido");
        type_cell(app, text);
        enter(app);
        idle(app, 20);
    }
    app.injected.push_back(Injected::Call(|app, _| {
        let dock = app.dock.as_mut().expect("vistas");
        let tab = dock.find_tab(&ViewId::Duplicates).expect("abierta");
        dock.remove_tab(tab);
    }));
    idle(app, 5);
    view_next(app, ViewId::Duplicates);
    idle(app, 20);
}

fn repeated_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 20: salen los repetidos, y al abrirla otra vez regresa a 80 %", {
        midway() && app.views.duplicates.percent == "80"
    });
}

fn chosen(app: &mut NeoApp, codes: [&str; 2]) {
    click(app, &format!("celda.{}.Code", codes[0]));
    super::lists::ctrl_click(app, &format!("celda.{}.Code", codes[1]));
    click(app, "cinta.Homologar\nclaves");
    idle(app, 8);
}

fn by(app: &NeoApp, code: &str) -> Option<String> {
    let id = find(app, M, code)?.merged_into?;
    catalog(app).resources.get(id).map(|r| r.code.clone())
}

fn unite(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    view_next(app, ListPlace::Catalog(M).view());
    chosen(app, ["REP-1", "REP-2"]);
    click(app, "homologar.conserva.REP-1");
    click(app, "homologar.terminar");
    idle(app, 8);
    note_midway(app, |app| by(app, "REP-2").as_deref() == Some("REP-1"));
    chosen(app, ["REP-1", "REP-3"]);
    click(app, "homologar.conserva.REP-1");
    click(app, "homologar.terminar");
    note_midway(app, |app| app.dialogs.merge.is_some() && by(app, "REP-3").is_none());
    press(app, Key::Escape);
    chosen(app, ["REP-1", "REP-4"]);
    click(app, "homologar.conserva.REP-1");
    click(app, "homologar.terminar");
    idle(app, 5);
    note_midway(app, |app| app.dialogs.merge.is_some() && by(app, "REP-4").is_none());
}

fn unite_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 21: une REP-2, no une REP-3 y con REP-4 pide aceptar el dólar", {
        midway() && crate::script::was_drawn(ctx, "homologar.acepto")
    });
    click(app, "homologar.acepto");
    click(app, "homologar.terminar");
    idle(app, 8);
    note_midway(app, |app| by(app, "REP-4").as_deref() == Some("REP-1") && listed(app) == ["REP-1", "REP-3", "TUB-9"]);
}

fn replaced(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 21: en la lista solo queda el que se conserva", midway());
    chosen(app, ["REP-1", "TUB-9"]);
    click(app, "homologar.conserva.TUB-9");
    click(app, "homologar.terminar");
    idle(app, 5);
    note_midway(app, |app| by(app, "REP-1").is_none());
    press(app, Key::Escape);
    push(app, [Some(Event::Paste("Clave\tCosto nacional MXN\r\nREP-2\t50\r\n".into())), None]);
    idle(app, 8);
}

fn replaced_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 22: el que ya sustituye a otros no se homologa sin revertir", midway());
    let p = app.dialogs.paste.as_ref().map(|d| (d.plan.rejected(), format!("{:?}", d.plan.rows[0].outcome)));
    check(c, "Guía 23: la clave del sustituido se rechaza y dice cuál es el vigente", {
        p.is_some_and(|(n, why)| n == 1 && why.contains("REP-1"))
    });
}

fn restore(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::Save);
        app.dispatch(ctx, Action::CloseProject);
        app.dispatch(ctx, Action::OpenPath(own_path("Repetidos")));
    }));
    idle(app, 8);
    view_next(app, ListPlace::Catalog(M).view());
    click(app, "lista.estado");
    click(app, "lista.estado.3");
    idle(app, 5);
    note_midway(app, |app| listed(app) == ["REP-2", "REP-4"]);
    double_click(app, "celda.REP-2.Code");
    click(app, "ficha.revertir");
    click(app, "revertir_homologacion.aceptar");
    idle(app, 8);
    note_midway(app, |app| {
        by(app, "REP-2").is_none() && (cost(app, "REP-1"), cost(app, "REP-2")) == (Some(dec!(10)), Some(dec!(12)))
    });
}

fn restore_check(_app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 24: guardada, cerrada y abierta, revertir deja a los dos como antes", midway());
}

fn purge(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.views.list(ListPlace::Catalog(M)).query.clear_filters();
    click(app, "cinta.Depurar");
    idle(app, 5);
    click(app, "depurar.todos");
    click(app, "depurar.cancelar");
    note_midway(app, |app| app.dialogs.purge.is_none() && find(app, M, "REP-3").is_some());
    click(app, "cinta.Depurar");
    idle(app, 5);
    click(app, "depurar.lista.desactivar");
    click(app, "depurar.marca.TUB-9");
    click(app, "depurar.lista.eliminar");
    click(app, "depurar.marca.REP-3");
    click(app, "depurar.continuar");
    click(app, "depurar.seguro");
    click(app, "depurar.aceptar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        let off = neodapus_domain::ResourceStatus::Inactive;
        let done = find(app, M, "REP-3").is_none() && find(app, M, "TUB-9").is_some_and(|r| r.status == off);
        MIDWAY.lock().expect("estado de la prueba").push(done);
    }));
    undo_once(app);
}

fn purge_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Guía 25: cancelar no cambia nada, quita uno, desactiva otro y Ctrl+Z regresa los dos", {
        let on = |r: Resource| r.status == neodapus_domain::ResourceStatus::Active;
        midway() && find(app, M, "REP-3").is_some_and(on) && find(app, M, "TUB-9").is_some_and(on)
    });
}
