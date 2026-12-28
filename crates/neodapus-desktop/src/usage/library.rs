//! Pasos de M1.2.6 de la prueba de uso: bibliotecas de recursos, con ratón y teclado.

use egui::{Key, Modifiers};
use neodapus_app::libraries::State;
use neodapus_app::{LibraryDocument, LibraryStore, ProjectStore, ViewId};
use neodapus_domain::ResourceKind;

use super::lists::{fits, undo_once};
use super::*;

pub(super) const STEPS: [(&str, Setup, Setup); 9] = [
    ("u221_biblioteca_crear", create, create_check),
    ("u222_biblioteca_abrir_para_editar", edit, edit_check),
    ("u223_biblioteca_alta_y_guardar", add, add_check),
    ("u224_biblioteca_datos", rename, rename_check),
    ("u225_biblioteca_copia_del_explorador", copied, copied_check),
    ("u226_biblioteca_usar_la_copia", use_copy, use_copy_check),
    ("u227_biblioteca_que_se_movio", moved, moved_check),
    ("u228_biblioteca_salir_sin_guardar", leave, leave_check),
    ("u229_biblioteca_a_960x600", small, small_check),
];

const NAME: &str = "Precios de prueba";

fn file(name: &str) -> PathBuf {
    paths().0.join(format!("{name}.{}", neodapus_app::LIBRARY_FILE_EXTENSION))
}

fn project() -> PathBuf {
    paths().0.join(ext("Con biblioteca"))
}

fn on_disk(app: &NeoApp, name: &str) -> Option<LibraryDocument> {
    LibraryStore::open(&app.libraries, &file(name)).ok().map(|o| o.doc)
}

fn registered(app: &NeoApp) -> Vec<PathBuf> {
    app.prefs.libraries.entries().iter().map(|e| e.path.clone()).collect()
}

fn create(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    app.prefs.default_dir = Some(paths().0);
    app.store.save(&project(), &neodapus_app::demo::demo_document()).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(project()));
    app.dispatch(ctx, Action::OpenView(ViewId::ReferenceLibrary));
    idle(app, 5);
    click(app, "bibliotecas.nueva");
    idle(app, 5);
    type_cell(app, NAME);
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 10);
}

fn create_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let own = app.session.as_ref().map(|s| s.doc().catalog.currencies.clone());
    check(
        c,
        "Crear biblioteca: queda registrada, es la activa y lleva las monedas de la obra",
        registered(app) == [file(NAME)]
            && app.prefs.libraries.active().is_some_and(|a| a.name == NAME)
            && on_disk(app, NAME).map(|d| d.catalog.currencies) == own,
    );
    check(
        c,
        "Crear biblioteca: la obra sigue abierta y sin cambios",
        !app.in_library() && !app.is_dirty() && app.session.as_ref().and_then(|s| s.path()) == Some(&project()),
    );
}

fn edit(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "bibliotecas.abrir.0");
    idle(app, 10);
}

fn edit_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let title = app.session.as_ref().map(|s| s.title().to_string());
    check(
        c,
        "Abrir para editar: se abre en lugar de la obra y al frente quedan sus catálogos",
        app.in_library() && title.as_deref() == Some(NAME) && app.active_view() == Some(ViewId::AllResources),
    );
    let drawn = |v: &str| crate::script::was_drawn(ctx, v);
    check(
        c,
        "Una biblioteca no enseña la hoja de presupuesto, sus versiones ni sus pestañas",
        drawn("vista.AllResources")
            && drawn("vista.Suppliers")
            && !drawn("vista.BudgetSheet")
            && !drawn("vista.BudgetVersions")
            && !drawn("panel.Desglose"),
    );
    check(c, "Las bibliotecas no se mezclan con las obras recientes", !app.prefs.recent.contains(&file(NAME)));
}

fn add(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(ResourceKind::Material)));
    idle(app, 5);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_field(app, "ficha.clave", "LIB-1");
    type_field(app, "ficha.descripcion", "Cable de la biblioteca");
    type_field(app, "ficha.unidad", "m");
    tab(app, "Precio");
    type_field(app, "ficha.nacional", "10.50");
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
    undo_once(app);
    push(app, key(Key::Y, ctrl()));
    idle(app, 5);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn add_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let saved = on_disk(app, NAME).and_then(|d| find_in(&container(d), ResourceKind::Material, "LIB-1"));
    check(
        c,
        "En la biblioteca: alta con la ficha, Ctrl+Z, Ctrl+Y y Ctrl+S dejan el recurso en su archivo",
        saved.is_some_and(|r| r.national_cost().0 == dec!(10.50)) && !app.is_dirty(),
    );
    let before = app.session.as_ref().map(|s| s.doc().clone());
    app.dispatch(ctx, Action::InsertConcept);
    app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    check(
        c,
        "En la biblioteca no se puede agregar un concepto ni abrir la hoja",
        app.session.as_ref().map(|s| s.doc().clone()) == before
            && app.dock.as_ref().is_some_and(|d| d.find_tab(&ViewId::BudgetSheet).is_none()),
    );
}

fn container(d: LibraryDocument) -> ProjectDocument {
    ProjectDocument { catalog: d.catalog, ..ProjectDocument::default() }
}

fn rename(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    push(app, key(Key::P, ctrl()));
    idle(app, 5);
    click(app, "datos.Biblioteca");
    app.injected.push_back(Injected::Call(|app, _| {
        if let Some(d) = app.dialogs.project.as_mut() {
            d.set_name("Precios 2026");
        }
    }));
    click(app, "datos.aceptar");
    idle(app, 5);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn rename_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Datos de la biblioteca: el nombre nuevo queda en el archivo y en la lista",
        on_disk(app, NAME).is_some_and(|d| d.info.name == "Precios 2026")
            && app.prefs.libraries.active().is_some_and(|a| a.name == "Precios 2026"),
    );
}

/// Copia hecha en el Explorador: la misma identidad en dos archivos.
fn copied(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Copiar el archivo fuera del programa", std::fs::copy(file(NAME), file("Copia")).is_ok());
    app.dispatch(ctx, Action::OpenView(ViewId::ReferenceLibrary));
    crate::script::prepare_pick(file("Copia"));
    click(app, "bibliotecas.registrar");
    idle(app, 5);
    note_midway(app, |app| app.dialogs.library.collision.is_some() && registered(app) == [file(NAME)]);
    click(app, "identidad.cancelar");
    idle(app, 5);
    note_midway(app, |app| app.dialogs.library.collision.is_none() && registered(app) == [file(NAME)]);
    app.injected.push_back(Injected::Call(|_, _| crate::script::prepare_pick(file("Copia"))));
    click(app, "bibliotecas.registrar");
    idle(app, 5);
}

fn copied_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Dos archivos con la misma identidad: se enseñan los dos y cancelar no cambia nada", midway());
    let shown = app.dialogs.library.collision.as_ref();
    check(
        c,
        "La ventana dice la ruta, el nombre, la fecha y cuántos recursos tiene cada uno",
        shown.is_some_and(|x| {
            x.known.path == file(NAME)
                && x.other.path == file("Copia")
                && [&x.known, &x.other].iter().all(|f| f.modified.is_some() && f.resources == Some(1))
        }),
    );
}

fn use_copy(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "identidad.usar");
    idle(app, 5);
}

fn use_copy_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let same = std::fs::read(file(NAME)).ok() == std::fs::read(file("Copia")).ok();
    check(
        c,
        "Usar la que elegí: cambia el archivo registrado y ninguno se modifica",
        registered(app) == [file("Copia")] && same,
    );
}

fn moved(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Mover el archivo fuera del programa", std::fs::rename(file("Copia"), file("Movida")).is_ok());
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenView(ViewId::ReferenceLibrary));
    idle(app, 5);
    note_midway(app, |app| {
        let e = app.prefs.libraries.entries().first();
        e.is_some_and(|e| neodapus_app::libraries::state(&app.libraries, e) == State::Missing)
    });
    app.injected.push_back(Injected::Call(|_, _| crate::script::prepare_pick(file("Movida"))));
    click(app, "bibliotecas.buscar.0");
    idle(app, 5);
    note_midway(app, |app| registered(app) == [file("Copia")]);
    click(app, "identidad.usar");
    idle(app, 5);
}

fn moved_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Una biblioteca que se movió se avisa, y no cambia hasta confirmar cuál es", midway());
    check(
        c,
        "Al confirmarla, se puede abrir otra vez y sigue siendo la activa",
        registered(app) == [file("Movida")]
            && app.prefs.libraries.active().is_some()
            && crate::script::was_drawn(ctx, "bibliotecas.abrir.0"),
    );
}

fn leave(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "bibliotecas.abrir.0");
    idle(app, 5);
    app.dispatch(ctx, Action::OpenView(ViewId::ReferenceLibrary));
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::OpenView(ViewId::Families));
        let cmd = Command::AddFamily { parent: None, name: "Sin guardar".into() };
        app.execute(cmd);
        app.dispatch(ctx, Action::OpenPath(project()));
    }));
    idle(app, 5);
}

fn leave_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Abrir una obra con la biblioteca sin guardar pregunta primero",
        app.in_library() && app.is_dirty() && app.dialogs.confirm_open,
    );
    app.dialogs.confirm_open = false;
    app.confirm_discard = None;
    app.dispatch(ctx, Action::Save);
    check(
        c,
        "Y al guardar, el cambio queda en la biblioteca",
        on_disk(app, "Movida").is_some_and(|d| d.catalog.families.find(None, "Sin guardar").is_some()),
    );
    app.dispatch(ctx, Action::OpenPath(project()));
}

fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    app.dispatch(ctx, Action::OpenView(ViewId::ReferenceLibrary));
    idle(app, 20);
}

fn small_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "A 960 × 600 se alcanzan los botones de la vista Biblioteca",
        !app.in_library()
            && fits(
                ctx,
                &[
                    "bibliotecas.nueva",
                    "bibliotecas.registrar",
                    "bibliotecas.restaurar",
                    "bibliotecas.abrir.0",
                    "bibliotecas.respaldar.0",
                    "bibliotecas.quitar.0",
                ],
            ),
    );
}
