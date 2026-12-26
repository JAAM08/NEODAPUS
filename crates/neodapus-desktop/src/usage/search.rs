//! Pasos de M1.2.6 de la prueba de uso: F5, buscar en varios archivos y copiar de ellos,
//! con ratón y teclado.

use egui::{Key, Modifiers};
use neodapus_app::transfer::Outcome;
use neodapus_app::{ProjectStore, Session, ViewId};
use neodapus_domain::{CapturedPrice, Resource, ResourceKind, ResourceStatus, Supplier};

use super::lists::{fits, undo_once};
use super::*;
use crate::dialogs::resource_search::{From, Target};

pub(super) const STEPS: [(&str, Setup, Setup); 18] = [
    ("u231_f5_en_un_catalogo", open_f5, open_f5_check),
    ("u232_f5_donde_no_debe", elsewhere, elsewhere_check),
    ("u233_buscar_en_varias_fuentes", several, several_check),
    ("u234_filtros_del_buscador", filters, filters_check),
    ("u235_vista_previa_de_la_copia", preview, preview_check),
    ("u236_copiar_de_la_biblioteca", copy, copy_check),
    ("u237_clave_que_ya_existe", exists, exists_check),
    ("u238_actualizar_su_precio", reprice, reprice_check),
    ("u239_la_biblioteca_cambio_mientras_tanto", changed, changed_check),
    ("u240_arrastrar_de_otra_obra", drag, drag_check),
    ("u241_boton_catalogo_en_el_alta", from_form, from_form_check),
    ("u242_agregar_desde_el_boton_catalogo", from_form_copy, from_form_copy_check),
    ("u243_clave_que_tiene_la_biblioteca", offered, offered_check),
    ("u244_formula_con_importe_fijo", fixed, fixed_check),
    ("u245_obra_sin_moneda_y_archivo_danado", unreadable, unreadable_check),
    ("u246_copiar_de_una_obra_sin_moneda", no_currency, no_currency_check),
    ("u247_copiar_a_una_biblioteca", into_library, into_library_check),
    ("u248_buscador_a_960x600", small, small_check),
];

pub(super) const M: ResourceKind = ResourceKind::Material;

pub(super) fn library() -> PathBuf {
    paths().0.join("Maestra.neodapuslib")
}

pub(super) fn project() -> PathBuf {
    paths().0.join(ext("Obra que recibe"))
}

pub(super) fn neighbor() -> PathBuf {
    paths().0.join(ext("Obra vecina"))
}

pub(super) fn day(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(y, m, d).expect("fecha")
}

pub(super) fn resource(code: &str, description: &str, cost: Decimal, date: chrono::NaiveDate) -> Resource {
    let mut r = Resource::new(neodapus_app::ids::new_uid(), M, code, description, "m");
    r.price = Some(CapturedPrice { national: Some(neodapus_domain::Money(cost)), foreign: None, date });
    r
}

pub(super) fn put(s: &mut Session, r: Resource) {
    s.execute(Command::AddResource { resource: Box::new(r), at: chrono::Utc::now() }).expect("recurso de la prueba");
}

/// Espera a que termine lo que se lee en segundo plano.
pub(super) fn settle(app: &mut NeoApp) {
    idle(app, 2);
    app.injected.push_back(Injected::Call(|app, _| {
        for _ in 0..4000 {
            app.books.poll();
            if !app.books.is_busy() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        tracing::warn!("prueba: la lectura no terminó");
    }));
    idle(app, 5);
}

pub(super) fn press(app: &mut NeoApp, k: Key) {
    push(app, key(k, Modifiers::NONE));
    idle(app, 5);
}

fn found(app: &NeoApp) -> Vec<(String, String)> {
    let Some(d) = app.dialogs.search.as_ref() else { return Vec::new() };
    let own = app.session.as_ref().map(|s| s.doc());
    d.found
        .iter()
        .filter_map(|h| {
            let p = &d.places[h.source];
            let doc = p.book.as_ref().map(|b| &b.file.doc).or(own)?;
            Some((p.name.clone(), doc.catalog.resources.get(h.id)?.code.clone()))
        })
        .collect()
}

pub(super) fn found_codes(app: &NeoApp) -> Vec<String> {
    found(app).into_iter().map(|(_, c)| c).collect()
}

pub(super) fn doc(app: &NeoApp) -> Option<ProjectDocument> {
    app.session.as_ref().map(|s| s.doc().clone())
}

fn open_f5(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    app.prefs = crate::state::Prefs::default();
    let demo = neodapus_app::demo::demo_document();
    app.store.save(&project(), &demo).expect("obra de la prueba");
    // La vecina: otra obra con un recurso propio.
    let mut s = Session::new_project(ProjectInfo { name: "Obra vecina".into(), ..Default::default() });
    let set = Command::SetCurrencies { set: Box::new(demo.catalog.currencies.clone()), keep_amounts: true };
    s.execute(set).expect("monedas");
    put(&mut s, resource("VEC-1", "Tubo de la obra vecina", dec!(33), day(2026, 5, 1)));
    put(&mut s, resource("VEC-2", "Codo de la obra vecina", dec!(7), day(2026, 5, 1)));
    s.save_as(&app.store, &neighbor()).expect("obra vecina");
    // La biblioteca.
    let empty = neodapus_app::LibraryDocument {
        info: neodapus_domain::LibraryInfo { name: "Maestra".into(), ..Default::default() },
        catalog: neodapus_domain::Catalog { currencies: demo.catalog.currencies, ..Default::default() },
    };
    let mut s = Session::create_library(&app.libraries, &library(), &empty).expect("biblioteca de la prueba");
    s.execute(Command::AddFamily { parent: None, name: "Cableado".into() }).expect("familia");
    s.execute(Command::AddSupplier(Box::new(Supplier::new("Proveedor de la biblioteca")))).expect("proveedor");
    let c1 = &s.doc().catalog;
    let (family, supplier) = (c1.families.find(None, "Cableado"), c1.suppliers.all().first().map(|s| s.id));
    let cable = resource("LIB-CABLE", "Cable de la biblioteca maestra", dec!(12.50), day(2026, 6, 1));
    put(&mut s, Resource { family, supplier, ..cable });
    put(&mut s, resource("LIB-VIEJO", "Cable con precio de hace años", dec!(5), day(2020, 1, 1)));
    // En la misma unidad que el de la obra: con otra, su precio no pasa.
    let cement = resource("MAT-001", "Cemento de la biblioteca", dec!(4321), day(2026, 6, 1));
    put(&mut s, Resource { unit: "ton".into(), ..cement });
    let off = resource("LIB-BAJA", "Cable dado de baja", dec!(5), day(2026, 1, 1));
    put(&mut s, Resource { status: ResourceStatus::Inactive, ..off });
    s.save_library(&app.libraries).expect("biblioteca guardada");
    check(c, "Preparar la biblioteca y la otra obra", library().is_file() && neighbor().is_file());
    app.register_library(&library());
    app.dispatch(ctx, Action::OpenPath(neighbor()));
    app.dispatch(ctx, Action::OpenPath(project()));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    idle(app, 5);
    click(app, "renglon.material.MAT-003");
    press(app, Key::F5);
    settle(app);
    press(app, Key::Enter);
}

fn open_f5_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let d = app.dialogs.search.as_ref();
    check(
        c,
        "F5 en Materiales abre el buscador en esa naturaleza y en la biblioteca activa",
        d.is_some_and(|d| {
            let on: Vec<_> = d.places.iter().filter(|p| p.on).map(|p| p.from.clone()).collect();
            d.target == Target::Catalog
                && d.query.base.kind == Some(M)
                && matches!(on.as_slice(), [From::Library(p, _)] if *p == library())
        }),
    );
    check(
        c,
        "Salen los de la biblioteca con su fuente; el inactivo no, porque no se pidió",
        found(app) == ["LIB-CABLE", "LIB-VIEJO", "MAT-001"].map(|x| ("Maestra".to_string(), x.to_string())),
    );
}

/// F5 dentro del buscador, en un texto, en una celda, en la ficha y en la hoja.
fn elsewhere(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::F5);
    note_midway(app, |app| app.dialogs.search.is_some() && found(app).len() == 3 && !app.focus_search);
    press(app, Key::Escape);
    note_midway(app, |app| app.dialogs.search.is_none());
    click(app, "lista.buscar");
    press(app, Key::F5);
    note_midway(app, |app| app.dialogs.search.is_none());
    press(app, Key::Escape);
    click(app, "renglon.material.MAT-003");
    press(app, Key::F2);
    note_midway(app, |app| app.views.lists.values().any(|l| l.editing.is_some()));
    press(app, Key::F5);
    note_midway(app, |app| app.dialogs.search.is_none() && app.views.lists.values().any(|l| l.editing.is_some()));
    press(app, Key::Escape);
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    press(app, Key::F5);
    note_midway(app, |app| app.dialogs.search.is_none() && app.dialogs.resource.form.is_some());
    press(app, Key::Escape);
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet))));
    idle(app, 5);
    press(app, Key::F5);
    note_midway(app, |app| app.dialogs.search.is_none());
}

fn elsewhere_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "F5 no hace nada dentro del buscador, en un texto, en una celda ni en la ficha", midway());
    let typing = ctx.memory(|m| m.focused().is_some());
    check(c, "F5 en la hoja sigue llevando a la búsqueda de la obra, como Ctrl+F", typing);
    press(app, Key::Escape);
}

fn several(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    idle(app, 5);
    click(app, "renglon.material.MAT-003");
    press(app, Key::F5);
    settle(app);
    click(app, "buscador.otras_obras");
    click(app, "buscador.obra.Obra vecina");
    settle(app);
    press(app, Key::Escape);
    note_midway(app, |app| app.dialogs.search.is_some());
    click(app, "buscador.fuente.propia");
    click(app, "buscador.buscar");
    idle(app, 5);
    click(app, "buscador.titulo.fuente");
    idle(app, 5);
}

fn several_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let f = found(app);
    let of = |n: &str| f.iter().filter(|(p, _)| p == n).count();
    check(
        c,
        "Se busca a la vez en la biblioteca, en otra obra y en la obra, y se ordena por fuente",
        midway()
            && (of("Maestra"), of("Obra vecina")) == (3, 2)
            && of("Esta obra") > 5
            && f.first().is_some_and(|x| x.0 == "Maestra")
            && f.last().is_some_and(|x| x.0 == "Obra vecina"),
    );
    let both = f.iter().filter(|(_, code)| code == "MAT-001").count();
    check(c, "La misma clave sale una vez por cada fuente que la tiene", both == 2);
}

fn filters(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "buscador.fuente.propia");
    type_field(app, "buscador.dias", "365");
    note_midway(app, |app| found_codes(app) == ["LIB-VIEJO"]);
    type_field(app, "buscador.dias", "x");
    note_midway(app, |app| found_codes(app) == ["LIB-VIEJO"]);
    click(app, "buscador.dias");
    push(app, key(Key::A, ctrl()));
    press(app, Key::Delete);
    note_midway(app, |app| found_codes(app).len() == 5);
    click(app, "buscador.familia");
    click(app, "buscador.familia.Cableado");
    note_midway(app, |app| found_codes(app) == ["LIB-CABLE"]);
    app.injected.push_back(Injected::Call(|app, _| {
        if let Some(d) = app.dialogs.search.as_mut() {
            d.query.family = Default::default();
        }
    }));
    click(app, "buscador.por_columna");
    idle(app, 5);
    note_midway(app, |app| app.dialogs.lists.filter.is_some());
    click(app, "filtro.0.condicion");
    click(app, "filtro.0.condicion.Greater");
    type_field(app, "filtro.0.valor", "30");
    click(app, "filtro.aceptar");
    idle(app, 5);
}

fn filters_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "«Precio de más de 365 días» deja solo el viejo, y un número mal escrito no cambia nada", midway());
    check(
        c,
        "Por columna: con costo final mayor que 30 quedan uno de la biblioteca y uno de la otra obra",
        found_codes(app) == ["MAT-001", "VEC-1"],
    );
}

fn preview(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, _| {
        app.execute(Command::AddSupplier(Box::new(Supplier::new("Proveedor de la obra"))));
        if let Some(d) = app.dialogs.search.as_mut() {
            d.set_filters(Vec::new(), false);
        }
    }));
    idle(app, 5);
    for code in ["LIB-CABLE", "LIB-VIEJO", "MAT-001"] {
        click(app, &format!("buscador.marca.{code}"));
    }
    click(app, "buscador.ir");
    idle(app, 5);
    click(app, "copia.renglon.LIB-CABLE");
    idle(app, 5);
}

fn preview_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let d = app.dialogs.copy.as_ref();
    check(
        c,
        "Antes de copiar se enseña qué pasaría: dos se copian y uno ya existe y se conserva",
        d.is_some_and(|d| d.counts() == (2, 0, 1, 0)),
    );
    check(
        c,
        "El proveedor de la biblioteca solo se enseña; aquí queda sin proveedor",
        d.is_some_and(|d| {
            let r = d.rows.iter().find(|r| r.code == "LIB-CABLE");
            r.is_some_and(|r| r.supplier.as_deref() == Some("Proveedor de la biblioteca") && r.pick.supplier.is_none())
        }),
    );
    check(c, "Nada cambió todavía en la obra", find(app, M, "LIB-CABLE").is_none());
}

fn copy(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    note_midway(app, |app| {
        app.dialogs.copy.is_none()
            && app.dialogs.search.as_ref().is_some_and(|d| d.marked.len() == 3)
            && find(app, M, "LIB-CABLE").is_none()
    });
    press(app, Key::Enter);
    click(app, "copia.renglon.LIB-CABLE");
    click(app, "copia.proveedor");
    click(app, "copia.proveedor.Proveedor de la obra");
    idle(app, 3);
    click(app, "copia.aceptar");
    settle(app);
}

fn copy_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Cancelar la vista previa regresa al buscador con lo marcado y sin cambiar la obra", midway());
    let cable = find(app, M, "LIB-CABLE");
    let catalog = doc(app).map(|d| d.catalog).unwrap_or_default();
    check(
        c,
        "El recurso llega con su precio, su familia por nombre, la liga y el proveedor elegido",
        cable.as_ref().is_some_and(|r| {
            let supplier = r.supplier.and_then(|s| catalog.suppliers.get(s)).map(|s| s.name.clone());
            r.national_cost().0 == dec!(12.50)
                && r.family.is_some()
                && r.family == catalog.families.find(None, "Cableado")
                && supplier.as_deref() == Some("Proveedor de la obra")
                && r.origin.as_ref().is_some_and(|o| o.library_name == "Maestra")
        }),
    );
    let selected = app.selected_resources().len();
    check(
        c,
        "El buscador se cierra y lo copiado queda seleccionado en Materiales",
        app.dialogs.search.is_none() && app.dialogs.copy.is_none() && selected == 2,
    );
    let mine = find(app, M, "MAT-001").map(|r| r.national_cost().0);
    check(c, "El que ya existía se conserva", mine == Some(dec!(3950)));
    undo_once(app);
}

fn exists(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    note_midway(app, |app| find(app, M, "LIB-CABLE").is_none() && find(app, M, "LIB-VIEJO").is_none());
    click(app, "renglon.material.MAT-003");
    press(app, Key::F5);
    settle(app);
    press(app, Key::Enter);
    double_click(app, "buscador.renglon.Maestra.material.MAT-001");
    idle(app, 5);
}

fn exists_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Un solo Ctrl+Z quita todo lo que se copió", midway());
    let d = app.dialogs.copy.as_ref();
    check(
        c,
        "Doble clic en uno que ya existe: se comparan los dos y viene elegido conservarlo",
        d.is_some_and(|d| matches!(d.rows[0].outcome, Outcome::Exists { .. }) && d.counts() == (0, 0, 1, 0)),
    );
    press(app, Key::Enter);
}

fn reprice(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    note_midway(app, |app| {
        app.dialogs.copy.is_some() && find(app, M, "MAT-001").is_some_and(|r| r.national_cost().0 == dec!(3950))
    });
    click(app, "copia.actualizar");
    idle(app, 3);
    click(app, "copia.aceptar");
    settle(app);
}

fn reprice_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Sin nada que hacer, Intro no hace nada", midway());
    let r = find(app, M, "MAT-001");
    check(
        c,
        "«Actualizar solo su precio» cambia el precio y nada más; no aparece otro con esa clave",
        r.as_ref().is_some_and(|r| {
            r.national_cost().0 == dec!(4321) && r.description.starts_with("Cemento gris") && r.unit == "ton"
        }) && doc(app).is_some_and(|d| d.catalog.resources.with_code(M, "MAT-001").len() == 1),
    );
    let last = r.and_then(|r| {
        doc(app)?.catalog.prices.of(r.id).and_then(|h| h.records().last().map(|x| (x.origin, x.note.clone())))
    });
    check(
        c,
        "El historial dice que ese precio vino de la biblioteca",
        last.is_some_and(|(o, n)| o == neodapus_domain::PriceChange::Library && n.contains("Maestra")),
    );
    undo_once(app);
}

/// Alguien guarda la biblioteca mientras se ve la vista previa.
fn changed(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::F5);
    settle(app);
    press(app, Key::Enter);
    double_click(app, "buscador.renglon.Maestra.material.LIB-CABLE");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        let mut s = Session::open_library(&app.libraries, &library()).expect("biblioteca");
        let r = find_in(s.doc(), M, "LIB-CABLE").expect("recurso");
        let price = r.price.map(|p| CapturedPrice { national: Some(neodapus_domain::Money(dec!(99))), ..p });
        let origin = neodapus_domain::PriceChange::Captured;
        let resource = Box::new(Resource { price, ..r });
        s.execute(Command::SetResource { resource, at: chrono::Utc::now(), origin }).expect("precio");
        s.save_library(&app.libraries).expect("guardada");
    }));
    click(app, "copia.aceptar");
    settle(app);
}

fn changed_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let d = app.dialogs.copy.as_ref();
    check(
        c,
        "La biblioteca cambió mientras se revisaba: no copia y enseña el precio nuevo",
        find(app, M, "LIB-CABLE").is_none()
            && d.is_some_and(|d| {
                d.note.as_ref().is_some_and(|n| n.contains("cambió"))
                    && d.rows[0].price.and_then(|p| p.national).map(|m| m.0) == Some(dec!(99))
            }),
    );
}

fn drag(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    press(app, Key::Escape);
    click(app, "renglon.material.MAT-003");
    press(app, Key::F5);
    settle(app);
    press(app, Key::Enter);
    app.injected.push_back(Injected::DragTo {
        from: "buscador.renglon.Obra vecina.material.VEC-1".into(),
        to: "renglon.material.MAT-002".into(),
    });
    idle(app, 10);
    note_midway(app, |app| app.dialogs.copy.as_ref().is_some_and(|d| d.counts() == (1, 0, 0, 0)));
    press(app, Key::Enter);
    settle(app);
}

fn drag_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Arrastrar un resultado a la lista enseña la misma vista previa", midway());
    let r = find(app, M, "VEC-1");
    let note = r
        .as_ref()
        .and_then(|r| doc(app)?.catalog.prices.of(r.id).and_then(|h| h.records().first().map(|x| x.note.clone())));
    check(
        c,
        "De otra obra llega sin liga, y su historial dice de cuál vino",
        r.is_some_and(|r| r.origin.is_none()) && note.is_some_and(|n| n.contains("Obra vecina")),
    );
}

fn from_form(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "renglon.material.MAT-003");
    press(app, Key::Insert);
    type_field(app, "ficha.descripcion", "Escrito antes de buscar");
    click(app, "ficha.catalogo");
    settle(app);
    note_midway(app, |app| {
        let d = app.dialogs.search.as_ref();
        d.is_some_and(|d| d.target == Target::Form && d.query.base.kind == Some(M))
    });
    press(app, Key::Escape);
}

fn from_form_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "En el alta, «Catálogo» abre el mismo buscador en esa naturaleza", midway());
    check(
        c,
        "Al cancelarlo, el alta sigue como estaba",
        app.dialogs.search.is_none()
            && app
                .dialogs
                .resource
                .form
                .as_ref()
                .is_some_and(|f| f.form.description == "Escrito antes de buscar" && f.form.code.is_empty()),
    );
}

fn from_form_copy(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "ficha.catalogo");
    settle(app);
    press(app, Key::Enter);
    double_click(app, "buscador.renglon.Maestra.material.LIB-VIEJO");
    idle(app, 5);
    click(app, "copia.aceptar");
    settle(app);
}

fn from_form_copy_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "«Agregar recurso» lo pasa a la vista y cierra el alta, sin crear el que estaba a medias",
        find(app, M, "LIB-VIEJO").is_some_and(|r| r.origin.is_some())
            && app.dialogs.resource.form.is_none()
            && app.dialogs.search.is_none()
            && doc(app).is_some_and(|d| d.catalog.resources.all().iter().all(|r| !r.description.contains("antes de"))),
    );
}

fn offered(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    // Desde «Todos»: primero la naturaleza, y «Catálogo» busca en todas.
    app.dispatch(ctx, Action::OpenView(ViewId::AllResources));
    idle(app, 5);
    click(app, "renglon.material.MAT-003");
    press(app, Key::Insert);
    click(app, "naturaleza.material");
    settle(app);
    click(app, "ficha.catalogo");
    settle(app);
    note_midway(app, |app| app.dialogs.search.as_ref().is_some_and(|d| d.query.base.kind.is_none()));
    press(app, Key::Escape);
    type_field(app, "ficha.clave", "lib-cable");
    idle(app, 5);
    click(app, "ficha.copiar_de_la_biblioteca");
    idle(app, 5);
    note_midway(app, |app| app.dialogs.copy.as_ref().is_some_and(|d| d.counts() == (1, 0, 0, 0)));
    click(app, "copia.aceptar");
    settle(app);
}

fn offered_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Desde «Todos», «Catálogo» busca en todas las naturalezas", midway());
    check(
        c,
        "Al escribir una clave que tiene la biblioteca se ofrece copiarla, y se copia ligada",
        find(app, M, "LIB-CABLE").is_some_and(|r| r.origin.is_some() && r.national_cost().0 == dec!(99))
            && app.dialogs.resource.form.is_none()
            && app.active_view() == Some(ViewId::AllResources),
    );
}

/// Un archivo en dólares con una fórmula de importe fijo.
fn fixed(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let path = paths().0.join(ext("En dolares"));
    let mut s = Session::new_project(ProjectInfo { name: "En dólares".into(), ..Default::default() });
    let mxn = |f: Decimal| neodapus_domain::Currency::described("MXN", f);
    let set = neodapus_domain::CurrencySet {
        project: neodapus_domain::Currency::described("USD", dec!(1)),
        national: mxn(dec!(20)),
        foreign: Some(neodapus_domain::Currency::described("USD", dec!(1))),
    };
    let ok = s.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }).is_ok();
    let mut r = resource("FIJO-1", "Con mínimo de 60", dec!(100), day(2026, 6, 1));
    r.formula_national = "max(costo, 60)".into();
    put(&mut s, r);
    s.save_as(&app.store, &path).expect("obra en dólares");
    check(c, "Preparar una obra en dólares con una fórmula de importe fijo", ok);
    crate::script::prepare_pick(path);
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)))));
    idle(app, 5);
    click(app, "renglon.material.MAT-003");
    press(app, Key::F5);
    settle(app);
    click(app, "buscador.otras_obras");
    click(app, "buscador.otra_obra");
    settle(app);
    click(app, "buscador.buscar");
    // Con más de 0.3 segundos, para que no cuente como tercer clic.
    app.injected.push_back(Injected::Call(|_, _| std::thread::sleep(std::time::Duration::from_millis(700))));
    idle(app, 5);
    double_click(app, "buscador.renglon.En dólares.material.FIJO-1");
    idle(app, 5);
    press(app, Key::Enter);
    note_midway(app, |app| app.dialogs.copy.is_some() && find(app, M, "FIJO-1").is_none());
    click(app, "copia.aceptar");
    settle(app);
    note_midway(app, |app| app.dialogs.copy.is_some() && find(app, M, "FIJO-1").is_none());
    click(app, "copia.acepto");
    idle(app, 3);
}

fn fixed_check(_app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Una fórmula con importe fijo en otra moneda no se copia hasta aceptarlo", midway());
}

fn unreadable(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "copia.aceptar");
    settle(app);
    let bad = paths().0.join(ext("Danada"));
    std::fs::write(&bad, [7u8; 4000]).expect("archivo dañado");
    crate::script::prepare_pick(bad);
    // Una obra de M1.1 que nunca dijo su moneda.
    let old = paths().0.join(ext("Sin moneda"));
    let bytes: &[u8] = include_bytes!("../../../neodapus-store/tests/datos/m11-sin-moneda.neodapus");
    std::fs::write(&old, bytes).expect("obra sin moneda");
    app.prefs.projects.push(old);
    click(app, "renglon.material.MAT-003");
    press(app, Key::F5);
    settle(app);
    click(app, "buscador.otras_obras");
    click(app, "buscador.otra_obra");
    settle(app);
    click(app, "buscador.otras_obras");
    click(app, "buscador.obra.Sin moneda");
    settle(app);
    press(app, Key::Escape);
    click(app, "buscador.buscar");
    idle(app, 5);
}

fn unreadable_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let r = find(app, M, "FIJO-1");
    check(
        c,
        "Aceptado, llega con la fórmula tal cual y sin convertir su costo",
        r.is_some_and(|r| r.formula_national == "max(costo, 60)" && r.national_cost().0 == dec!(100)),
    );
    check(
        c,
        "Con una obra que no dice su moneda entre las fuentes, se aclara que los costos no se convierten",
        crate::script::was_drawn(ctx, "buscador.nota_moneda"),
    );
    let kept = std::fs::read(paths().0.join(ext("Danada"))).ok() == Some(vec![7u8; 4000]);
    check(
        c,
        "Un archivo dañado dice su motivo, no se toca y las demás fuentes siguen saliendo",
        crate::script::was_drawn(ctx, "buscador.no_se_leyo") && found(app).len() >= 5 && kept,
    );
}

fn no_currency(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, _| {
        // Uno con precio y con una clave que la obra no tiene.
        let Some(d) = app.dialogs.search.as_mut() else { return };
        let hit = d.found.iter().copied().find(|h| {
            let b = d.places[h.source].book.as_ref().filter(|b| !b.file.has_currency);
            b.and_then(|b| b.file.doc.catalog.resources.get(h.id)).is_some_and(|r| r.price.is_some())
        });
        d.marked.clear();
        d.active = hit;
    }));
    click(app, "buscador.ir");
    idle(app, 5);
}

fn no_currency_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let d = app.dialogs.copy.as_ref();
    check(
        c,
        "Una obra que no dice su moneda se puede buscar, pero para copiar pide abrirla y configurarla",
        d.is_some_and(|d| {
            d.counts().0 == 0
                && match &d.rows[0].outcome {
                    Outcome::Refused(why) => why.iter().any(|w| w.contains("moneda")),
                    Outcome::Exists { cannot_update, .. } => {
                        cannot_update.as_ref().is_some_and(|w| w.contains("moneda"))
                    }
                    Outcome::Copy => false,
                }
        }),
    );
}

fn into_library(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dialogs.copy = None;
    app.dialogs.search = None;
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::OpenPath(library()));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    app.search_in = Default::default();
    idle(app, 5);
    click(app, "renglon.material.LIB-CABLE");
    press(app, Key::F5);
    settle(app);
    note_midway(app, |app| {
        let d = app.dialogs.search.as_ref();
        d.is_some_and(|d| d.places.iter().all(|p| !matches!(p.from, From::Library(..))))
    });
    click(app, "buscador.otras_obras");
    click(app, "buscador.obra.Obra vecina");
    settle(app);
    press(app, Key::Escape);
    click(app, "buscador.buscar");
    // Con más de 0.3 segundos, para que no cuente como tercer clic.
    app.injected.push_back(Injected::Call(|_, _| std::thread::sleep(std::time::Duration::from_millis(700))));
    idle(app, 5);
    double_click(app, "buscador.renglon.Obra vecina.material.VEC-2");
    idle(app, 5);
    click(app, "copia.aceptar");
    settle(app);
}

fn into_library_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Editando la biblioteca, ella misma no sale como otra fuente", midway());
    check(
        c,
        "Y desde ahí también se puede copiar de una obra, sin liga",
        app.in_library() && find(app, M, "VEC-2").is_some_and(|r| r.origin.is_none()),
    );
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::OpenPath(project()));
}

fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    app.dispatch(ctx, Action::SearchResources);
    settle(app);
    idle(app, 15);
    press(app, Key::Enter);
    app.injected.push_back(Injected::Call(|_, ctx| {
        let keys = ["buscador.texto", "buscador.buscar", "buscador.por_columna", "buscador.ir", "buscador.cerrar"];
        MIDWAY.lock().expect("estado de la prueba").push(fits(ctx, &keys));
    }));
    double_click(app, "buscador.renglon.Maestra.material.VEC-2");
    idle(app, 5);
}

fn small_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "A 960 × 600 el buscador enseña sus opciones y sus botones", midway());
    check(
        c,
        "A 960 × 600 la vista previa enseña el detalle y sus botones",
        fits(ctx, &["copia.renglon.VEC-2", "copia.proveedor", "copia.aceptar", "copia.cancelar"]),
    );
}
