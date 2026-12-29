//! Pasos de M1.2.9 de la prueba de uso: avisos de lo que Excel cambia, la obra que ya no está en su
//! lugar y Depurar en una biblioteca.

use super::*;

pub(super) const STEPS: [(&str, Setup, Setup); 5] = [
    ("u340_pegar_claves_que_cambio_excel", odd_codes, odd_codes_check),
    ("u341_pegar_errores_de_excel", errors, errors_check),
    ("u342_avisos_de_excel_a_960x600", small, small_check),
    ("u343_guardar_una_obra_movida", moved, moved_check),
    ("u344_depurar_en_una_biblioteca", purge, purge_check),
];

const M: neodapus_domain::ResourceKind = neodapus_domain::ResourceKind::Material;

fn said(app: &NeoApp, text: &str) -> bool {
    app.log.items().iter().rev().take(8).any(|e| e.text.contains(text))
}

fn codes(app: &NeoApp) -> Vec<String> {
    let Some(s) = app.session.as_ref() else { return Vec::new() };
    s.doc().catalog.resources.all().iter().map(|r| r.code.clone()).collect()
}

fn project() -> PathBuf {
    paths().0.join(ext("Avisos de Excel"))
}

fn paste(app: &mut NeoApp, text: &str) {
    push(app, [Some(Event::Paste(text.into())), None]);
    idle(app, 8);
}

/// Una obra con la clave «00125»; de la lista vuelve sin ceros, y otra con forma de fecha.
fn odd_codes(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let mut doc = neodapus_app::demo::demo_document();
    let mut r = doc.catalog.resources.all().iter().find(|r| r.code == "MAT-001").expect("recurso").clone();
    r.code = "00125".into();
    doc.catalog.replace_resource(r).expect("clave con ceros");
    app.store.save(&project(), &doc).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(project()));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    idle(app, 10);
    paste(app, "Clave\tDescripción\tUnidad\tCosto nacional\n125\tCemento\tpza\t10\n01/03/2026\tTubo\tm\t20");
}

fn odd_codes_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let odd = app.dialogs.paste.as_ref().map(|d| d.plan.odd_codes()).unwrap_or_default();
    check(
        c,
        "Pegar: avisa de la clave que perdió ceros y de la que parece fecha",
        odd.len() == 2 && odd[0].contains("00125") && crate::script::was_drawn(ctx, "pegar.claves_dudosas"),
    );
}

fn errors(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "pegar.aceptar");
    idle(app, 5);
    note_midway(app, |app| {
        let all = codes(app);
        ["00125", "125", "01/03/2026"].iter().all(|x| all.iter().any(|y| y == x))
    });
    let text = "Clave\tDescripción\tUnidad\tCosto nacional\nBIEN-1\tTubo\tm\t20\nMAL-1\t#¿NOMBRE?\tm\t10\n\
                MAL-2\tCable\tm\t#####\nBIEN-2\tVer #REF! del plano\tm\t30";
    paste(app, text);
}

fn errors_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Pegar: es solo un aviso, las claves entran como venían y no se juntan", midway());
    let n = app.dialogs.paste.as_ref().map(|d| (d.plan.created(), d.plan.rejected()));
    check(c, "Pegar: rechaza el renglón completo que trae un error de Excel y deja los demás", n == Some((2, 2)));
}

fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "pegar.aceptar");
    idle(app, 5);
    note_midway(app, |app| {
        let all = codes(app);
        let has = |x: &str| all.iter().any(|y| y == x);
        has("BIEN-1") && has("BIEN-2") && !has("MAL-1") && !has("MAL-2") && said(app, "#¿NOMBRE?") && said(app, "#####")
    });
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    app.prefs.show_context = false;
    idle(app, 15);
    paste(
        app,
        "Clave\tDescripción\tUnidad\tCosto nacional\n0125\tCemento\tpza\t10\n1-mar\tTubo\tm\t20\n2-abr\tX\tm\t#N/A",
    );
}

fn small_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Pegar: entran los buenos, ninguno con error, y Mensajes dice cuál error traían", midway());
    let keys = ["pegar.claves_dudosas", "pegar.aceptar", "pegar.cancelar"];
    check(c, "A 960 × 600 se ven el aviso de las claves y los botones", super::lists::fits(ctx, &keys));
}

/// El archivo cambia de nombre con la obra abierta; Ctrl+S no crea otro.
fn moved(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "pegar.cancelar");
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        let r =
            super::search::resource("NUEVO-1", "Recurso sin guardar", dec!(5), "2026-05-01".parse().expect("fecha"));
        app.execute(Command::AddResource { resource: Box::new(r), at: chrono::Utc::now() });
        std::fs::rename(project(), project().with_extension("otro")).expect("mover la obra");
    }));
    push(app, key(Key::S, ctrl()));
    idle(app, 8);
}

fn moved_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Obra movida: Ctrl+S dice que ya no está, no crea otra y conserva los cambios", {
        said(app, "el archivo ya no está")
            && !project().exists()
            && app.session.as_ref().is_some_and(|s| s.is_dirty())
            && codes(app).iter().any(|x| x == "NUEVO-1")
    });
    std::fs::rename(project().with_extension("otro"), project()).expect("regresar la obra");
    app.dispatch(ctx, Action::Save);
    idle(app, 5);
}

fn purge(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Obra movida: al regresarla a su lugar se guarda ahí", {
        app.session.as_ref().is_some_and(|s| !s.is_dirty())
            && app.store.load(&project()).is_ok_and(|d| d.catalog.resources.all().iter().any(|r| r.code == "NUEVO-1"))
    });
    let mut doc = neodapus_app::LibraryDocument::default();
    doc.info.name = "Para depurar".into();
    let path = paths().0.join(format!("Para depurar.{}", neodapus_app::LIBRARY_FILE_EXTENSION));
    app.create_library(&path, &doc);
    app.dispatch(ctx, Action::OpenPath(path));
    idle(app, 8);
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Purge)));
    idle(app, 5);
}

fn purge_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "En una biblioteca Depurar no se abre y dice por qué", {
        app.in_library() && app.dialogs.purge.is_none() && said(app, "lo que está abierto es una biblioteca")
    });
}
