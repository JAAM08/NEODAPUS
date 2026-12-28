//! Pasos de M1.2.8 de la prueba de uso: los campos y los documentos de un recurso al copiarlo
//! de otra obra, al enviarlo a una biblioteca, al compararlo y al homologarlo.

use neodapus_app::Session;
use neodapus_app::carry::listed;
use neodapus_app::transfer::Pick;
use neodapus_app::{LibraryDocument, field_values};
use neodapus_domain::{
    AttachmentOwner, Catalog, LibraryInfo, PriceChange, Resource, ResourceField, ResourceFieldKind as F, ResourceValue,
};

use super::lists::{fits, undo_once};
use super::merges::cables;
use super::search::{M, day, press, put, resource, settle};
use super::*;
use crate::dialogs::resource_compare::Way;
use crate::dialogs::resource_copy::CopyDraft;
use crate::views::documents::Question;

pub(super) const STEPS: [(&str, Setup, Setup); 13] = [
    ("u327_copiar_dice_que_campos_pasan", preview, preview_check),
    ("u328_importar_la_definicion_que_falta", import, import_check),
    ("u329_copiar_con_campos_y_documentos", copy, copy_check),
    ("u330_enviar_con_documentos", send, send_check),
    ("u331_comparar_campos_y_documentos", compare, compare_check),
    ("u332_homologar_dice_que_se_queda", merge, merge_check),
    ("u333_los_campos_al_copiar_a_960x600", small, small_check),
    ("u334_un_campo_solo_con_el_teclado", keys_field, keys_field_check),
    ("u335_documentos_solo_con_el_teclado", keys_documents, keys_documents_check),
    ("u336_clic_en_un_documento_y_supr", click_keys, click_keys_check),
    ("u337_supr_en_el_panel_de_documentos", panel_keys, panel_keys_check),
    ("u338_aceptar_dos_veces_con_la_descripcion_larga", accept_twice, accept_twice_check),
    ("u339_cerrar_la_ventana_con_la_descripcion_larga", close_window, close_window_check),
];

const CODE: &str = "INT-3";

fn other() -> PathBuf {
    paths().0.join(ext("Obra con campos"))
}

fn library() -> PathBuf {
    paths().0.join("Campos por enviar.neodapuslib")
}

fn pdf(text: &str) -> Vec<u8> {
    format!("%PDF-1.7\n{text}\n%%EOF\n").into_bytes()
}

fn attach(s: &mut Session, code: &str, name: &str, bytes: &[u8]) {
    use neodapus_app::attachments::{plan_add, read_new};
    let path = paths().0.join(name);
    std::fs::write(&path, bytes).expect("archivo de la prueba");
    let new = read_new(&path, &neodapus_app::task::Control::new()).expect("documento");
    let owner = AttachmentOwner::Resource(find_in(s.doc(), M, code).expect("recurso").id);
    let control = neodapus_app::task::Control::new();
    let plan = plan_add(&s.doc().catalog, owner, &new, chrono::Utc::now(), &control).expect("cabe");
    s.execute(Command::AddAttachments(vec![plan.attachment])).expect("agregado");
}

fn text(name: &str) -> ResourceField {
    ResourceField { max_length: Some(40), ..ResourceField::new(None, name, F::Text) }
}

/// La otra obra: un recurso con cuatro campos y dos documentos.
fn write_other(app: &NeoApp) {
    let mut s = Session::new_project(ProjectInfo { name: "Obra con campos".into(), ..Default::default() });
    for f in [text("Norma"), text("Año"), text("Color"), ResourceField::new(None, "Garantía", F::Number)] {
        s.execute(Command::AddCatalogField(Box::new(f))).expect("campo");
    }
    let ids: Vec<u64> = s.doc().catalog.fields.all().iter().map(|f| f.id).collect();
    let word = |t: &str| ResourceValue::Text(t.into());
    let values = [word("NMX-J-266"), word("2026"), word("Gris"), ResourceValue::Number(dec!(12))];
    let mut r = resource(CODE, "Interruptor termomagnético 3 polos", dec!(1250), day(2026, 6, 1));
    r.values = ids.into_iter().zip(values).collect();
    put(&mut s, r);
    attach(&mut s, CODE, "ficha del interruptor.pdf", &pdf("ficha"));
    attach(&mut s, CODE, "certificado.pdf", &pdf("certificado"));
    app.store.save(&other(), s.doc()).expect("obra de la prueba");
}

fn catalog(app: &NeoApp) -> &Catalog {
    &app.session.as_ref().expect("obra").doc().catalog
}

/// Los valores de un recurso, por el nombre de su campo.
fn values(c: &Catalog, code: &str) -> Vec<String> {
    let Some(r) = c.resources.all().iter().find(|r| r.code == code) else { return vec!["no está".into()] };
    let one = |f: &&ResourceField| Some(format!("{}={}", f.name, field_values::edit_text(f, r.values.get(&f.id)?)));
    c.fields_in_order().iter().filter_map(one).collect()
}

fn document_names(c: &Catalog, code: &str) -> Vec<String> {
    let id = c.resources.all().iter().find(|r| r.code == code).map(|r| r.id);
    id.map(|id| listed(c, id).into_iter().map(|d| d.0).collect()).unwrap_or_default()
}

/// Abre la vista previa para copiar el recurso de la otra obra.
fn open_copy(app: &mut NeoApp) {
    app.injected.push_back(Injected::Call(|app, ctx| app.books.ask(ctx, &other())));
    settle(app);
    app.injected.push_back(Injected::Call(|app, _| {
        let book = app.books.get(&other()).cloned().expect("se leyó");
        let id = book.file.doc.catalog.resources.all()[0].id;
        app.dialogs.copy = Some(CopyDraft::new(app, vec![book], vec![Pick::new(0, id)], 0));
    }));
    idle(app, 5);
}

fn preview(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    // El pegado del paso anterior se queda abierto para su captura.
    app.dialogs.paste = None;
    app.prefs.show_context = true;
    app.session = None;
    cables(app, ctx);
    idle(app, 8);
    app.injected.push_back(Injected::Call(|app, _| {
        write_other(app);
        for f in [text("Norma"), text("Ano"), ResourceField::new(None, "Color", F::Flag)] {
            app.execute(Command::AddCatalogField(Box::new(f)));
        }
    }));
    open_copy(app);
    drawn_midway!(app, "copia.documentos", "copia.campos");
    click(app, "copia.campos");
    idle(app, 5);
}

fn preview_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Copiar: se ven los documentos, sin marcar, y cuántos valores no pasan", midway());
    let keys = ["copia.destino.Año.material", "copia.motivo.Color.0", "copia.importar", "copia.aceptar"];
    check(c, "Copiar: campo por campo dice cuál no pasa, por qué, y deja elegir a dónde va", {
        fits(ctx, &keys) && app.dialogs.copy.is_some()
    });
}

fn import(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "copia.destino.Año.material");
    click(app, "copia.destino.a.Ano");
    idle(app, 3);
    click(app, "copia.importar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let only = |k: &str| crate::script::was_drawn(ctx, &format!("importar_campos.{k}"));
        let none = app.dialogs.fields.import.as_ref().is_some_and(|d| d.picked.is_empty());
        MIDWAY.lock().expect("estado").push(none && only("Garantía") && !only("Norma") && !only("Año"));
    }));
    click(app, "importar_campos.Garantía");
    click(app, "importar_campos.aceptar");
    idle(app, 5);
}

fn import_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Importar desde la copia: solo salen las que faltan, sin marcar", midway());
    check(c, "Importar desde la copia: crea el campo y regresa a la vista previa, ya con ese valor", {
        let row = app.dialogs.copy.as_ref().and_then(|d| d.rows.first());
        catalog(app).fields.all().iter().any(|f| f.name == "Garantía")
            && find(app, M, CODE).is_none()
            && !crate::script::was_drawn(ctx, "copia.importar")
            && row.is_some_and(|r| r.values.len() == 4 && r.values.iter().filter(|v| is_passing(v)).count() == 3)
    });
}

fn is_passing(v: &neodapus_app::carry::ValueFate) -> bool {
    matches!(v.fate, neodapus_app::carry::Fate::Passes(_))
}

fn copy(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "copia.documentos");
    click(app, "copia.aceptar");
    settle(app);
    app.injected.push_back(Injected::Until(|app| app.task.is_none(), 500));
    idle(app, 5);
    note_midway(app, |app| {
        app.dialogs.copy.is_none()
            && values(catalog(app), CODE) == ["Norma=NMX-J-266", "Ano=2026", "Garantía=12"]
            && document_names(catalog(app), CODE) == ["ficha del interruptor.pdf", "certificado.pdf"]
    });
    undo_once(app);
    note_midway(app, |app| {
        find(app, M, CODE).is_none()
            && catalog(app).attachments.all().is_empty()
            && catalog(app).fields.all().len() == 4
    });
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::Redo);
        app.dispatch(ctx, Action::Save);
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
        app.show_resources(&[find(app, M, CODE).expect("recurso").id]);
    }));
    idle(app, 8);
}

fn copy_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Copiar con campos y documentos: llega lo elegido, y un solo Ctrl+Z quita la copia y no el campo",
        midway(),
    );
    check(c, "Copiar con documentos: los contenidos son los mismos y se guardan", {
        let saved = app.session.as_ref().is_some_and(|s| !s.is_dirty());
        let all = catalog(app).attachments.all();
        saved && all.len() == 2 && all[0].data.read_all().is_ok_and(|b| b == pdf("ficha"))
    });
}

/// Una biblioteca que solo tiene «Norma», y se le envía el recurso con sus documentos.
fn send(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        let mut own = Catalog::default();
        own.fields.add(text("Norma")).expect("campo");
        let info = LibraryInfo { name: "Campos".into(), description: String::new() };
        Session::create_library(&app.libraries, &library(), &LibraryDocument { info, catalog: own }).expect("creada");
        app.register_library(&library());
        let uid = app.prefs.libraries.entries().iter().find(|e| e.path == library()).map(|e| e.file_uid.clone());
        app.prefs.libraries.set_active(uid.as_deref());
        let id = find(app, M, CODE).expect("recurso").id;
        app.open_compare(ctx, Way::Send, Some(vec![id]));
    }));
    settle(app);
    drawn_midway!(app, "comparar.documentos", "comparar.campos");
    click(app, "comparar.campos");
    click(app, "comparar.importar");
    idle(app, 5);
    click(app, "importar_campos.Garantía");
    click(app, "importar_campos.aceptar");
    app.injected.push_back(Injected::Until(|app| app.task.is_none(), 500));
    settle(app);
    note_midway(app, |app| {
        let d = app.dialogs.compare.as_ref();
        let known = d.and_then(|d| d.book.as_ref()).map_or(0, |b| b.file.doc.catalog.fields.all().len());
        known == 2 && d.is_some_and(|d| d.counts() == (0, 1))
    });
    click(app, "comparar.documentos");
    click(app, "comparar.aceptar");
    settle(app);
    app.injected.push_back(Injected::Until(|app| app.task.is_none(), 500));
    idle(app, 5);
}

fn shelf(app: &NeoApp) -> Session {
    Session::open_library(&app.libraries, &library()).expect("biblioteca")
}

fn send_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Enviar: importa a la biblioteca la definición que falta, y la vista previa se rehace", midway());
    check(c, "Enviar con documentos: llegan los valores que caben y los dos documentos", {
        let s = shelf(app);
        let there = &s.doc().catalog;
        app.dialogs.compare.is_none()
            && values(there, CODE) == ["Norma=NMX-J-266", "Garantía=12"]
            && document_names(there, CODE).len() == 2
            && catalog(app).attachments.all().len() == 2
    });
}

/// La biblioteca cambia el valor de un campo de un recurso que la obra copió de ella.
fn compare(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let mut s = shelf(app);
        let mut r = Resource {
            uid: neodapus_app::ids::new_uid(),
            code: "INT-4".into(),
            ..s.doc().catalog.resources.all()[0].clone()
        };
        r.id = neodapus_domain::ResourceId(0);
        put(&mut s, r);
        s.save_library(&app.libraries).expect("guardada");
        app.books.ask(ctx, &library());
    }));
    settle(app);
    app.injected.push_back(Injected::Call(|app, _| {
        let book = app.books.get(&library()).cloned().expect("se leyó");
        let id = find_in(&book.file.doc, M, "INT-4").expect("recurso").id;
        app.dialogs.copy = Some(CopyDraft::new(app, vec![book], vec![Pick::new(0, id)], 0));
    }));
    idle(app, 5);
    click(app, "copia.aceptar");
    settle(app);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let mut s = shelf(app);
        let mut r = find_in(s.doc(), M, "INT-4").expect("recurso");
        let norma = s.doc().catalog.fields.all()[0].id;
        r.values.insert(norma, ResourceValue::Text("NMX-J-515".into()));
        let at = chrono::Utc::now();
        s.execute(Command::SetResource { resource: Box::new(r), at, origin: PriceChange::Captured }).expect("cambio");
        attach(&mut s, "INT-4", "ficha nueva.pdf", &pdf("nueva"));
        s.save_library(&app.libraries).expect("guardada");
        let id = find(app, M, "INT-4").expect("se copió").id;
        app.open_compare(ctx, Way::Update, Some(vec![id]));
    }));
    settle(app);
    note_midway(app, |app| app.dialogs.compare.as_ref().is_some_and(|d| d.counts() == (0, 0)));
    drawn_midway!(app, "comparar.dato.Campo «Norma»");
}

fn compare_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Comparar: la diferencia del campo se ve sin marcar", midway());
    check(c, "Comparar: se ven los documentos de cada lado y se aclara que no se comparan", {
        fits(ctx, &["comparar.documentos.0", "comparar.documentos.1", "comparar.documentos.nota"])
    });
}

/// Al homologar uno con campos y documentos se dice qué se queda en él.
fn merge(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "comparar.dato.Campo «Norma»");
    click(app, "comparar.aceptar");
    settle(app);
    note_midway(app, |app| {
        app.dialogs.compare.is_none() && values(catalog(app), "INT-4").first().is_some_and(|v| v == "Norma=NMX-J-515")
    });
    app.injected.push_back(Injected::Call(|app, _| {
        let ids = [CODE, "INT-4"].map(|x| find(app, M, x).expect("recurso").id);
        app.open_merge(&ids);
    }));
    idle(app, 8);
    click(app, "homologar.conserva.INT-4");
    click(app, "homologar.renglon.INT-3");
    idle(app, 5);
}

fn merge_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Comparar: pasa solo el valor del campo que se marcó", midway());
    let r = find(app, M, CODE).expect("recurso");
    let text = neodapus_app::merge::left_out(catalog(app), &r).unwrap_or_default();
    check(c, "Homologar: dice qué valores y documentos se quedan en el sustituido", {
        crate::script::was_drawn(ctx, "homologar.se_quedan")
            && text.contains("«Garantía»")
            && text.contains("certificado.pdf")
    });
}

fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    click(app, "homologar.cancelar");
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    undo_all_fields(app);
    open_copy(app);
    click(app, "copia.campos");
    idle(app, 5);
}

/// Otra obra sin campos, para que ninguno pase.
fn undo_all_fields(app: &mut NeoApp) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.session = None;
        cables(app, ctx);
    }));
    idle(app, 10);
}

fn small_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let keys = ["copia.documentos", "copia.campos", "copia.importar", "copia.aceptar", "copia.cancelar"];
    check(c, "A 960 × 600 la copia enseña los campos, la casilla de los documentos y sus botones", {
        fits(ctx, &keys) && app.dialogs.copy.is_some()
    });
}

/// Presiona Tab hasta llegar al control marcado, como quien no usa el ratón.
fn tab_to(app: &mut NeoApp, target: &'static str) {
    static TARGETS: Mutex<VecDeque<(&'static str, u32)>> = Mutex::new(VecDeque::new());
    fn look(app: &mut NeoApp, ctx: &egui::Context) {
        let mut waiting = TARGETS.lock().expect("estado");
        let Some((target, left)) = waiting.pop_front() else { return };
        let at = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)).map(|r| r.rect.center());
        let there = crate::script::last_rect(ctx, target).zip(at).is_some_and(|(r, at)| r.contains(at));
        if there {
            return;
        }
        if left == 0 {
            tracing::warn!("prueba: con Tab no se llegó a «{target}»");
            return;
        }
        waiting.push_front((target, left - 1));
        app.injected.push_front(Injected::Call(look));
        for e in key(Key::Tab, Modifiers::NONE).into_iter().rev() {
            app.injected.push_front(e.map_or(Injected::Frame, Injected::Event));
        }
    }
    TARGETS.lock().expect("estado").push_back((target, 250));
    app.injected.push_back(Injected::Call(look));
}

fn write(app: &mut NeoApp, text: &str) {
    push(app, [Some(Event::Text(text.into())), None]);
}

/// Crear un campo y capturarlo en la lista, sin tocar el ratón.
fn keys_field(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dialogs.copy = None;
    app.session = None;
    cables(app, ctx);
    low_screen(ctx);
    app.dispatch(ctx, Action::OpenView(ViewId::CustomFields));
    idle(app, 15);
    tab_to(app, "campos.parte.catalogos");
    press(app, Key::Space);
    tab_to(app, "campos.agregar");
    press(app, Key::Space);
    tab_to(app, "campo.alcance");
    press(app, Key::Space);
    tab_to(app, "campo.alcance.1");
    press(app, Key::Space);
    tab_to(app, "campo.nombre");
    write(app, "Garantía");
    tab_to(app, "campo.tipo.numero");
    press(app, Key::Space);
    tab_to(app, "campo.aceptar");
    press(app, Key::Space);
    note_midway(app, |app| {
        let f = catalog(app).fields.all();
        f.len() == 1 && f[0].name == "Garantía" && (f[0].scope, f[0].kind) == (Some(M), F::Number)
    });
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
        app.show_resources(&[find(app, M, "TUB-1").expect("recurso").id]);
    }));
    idle(app, 5);
    press(app, Key::F2);
    // Con Tab se pasa de una celda a otra; el campo es la última que se puede escribir.
    fn to_field(app: &mut NeoApp, _ctx: &egui::Context) {
        let Some(e) = &app.views.list(ListPlace::Catalog(M)).editing else { return };
        if !matches!(e.column, neodapus_domain::ResourceColumn::Field(_)) {
            app.injected.push_front(Injected::Call(to_field));
            for e in key(Key::Tab, Modifiers::NONE).into_iter().rev() {
                app.injected.push_front(e.map_or(Injected::Frame, Injected::Event));
            }
        }
    }
    app.injected.push_back(Injected::Call(to_field));
    type_cell(app, "24");
    press(app, Key::Enter);
    idle(app, 5);
}

fn keys_field_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Solo con el teclado se crea un campo: Tab, espacio y escribir", midway());
    check(c, "Solo con el teclado se captura en la lista: F2, Tab, escribir e Intro", {
        values(catalog(app), "TUB-1") == ["Garantía=24"]
    });
}

/// Agregar, elegir con las flechas, describir y quitar un documento, sin tocar el ratón.
fn keys_documents(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    crate::script::set_opener(Some(|p: &std::path::Path| {
        OPENED.lock().expect("estado").push(p.to_path_buf());
        Ok(())
    }));
    app.injected.push_back(Injected::Call(|_, _| {
        for name in ["uno.pdf", "dos.pdf"] {
            let path = paths().0.join(name);
            std::fs::write(&path, pdf(name)).expect("archivo de la prueba");
            crate::script::prepare_pick(path);
        }
    }));
    push(app, key(Key::J, ctrl() | Modifiers::SHIFT));
    idle(app, 5);
    note_midway(app, |app| document_names(catalog(app), "TUB-1").len() == 2);
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    tab_to(app, "ficha.pestana.Documentos");
    press(app, Key::Space);
    idle(app, 3);
    tab_to(app, "documentos.lista");
    press(app, Key::ArrowDown);
    note_midway(app, |app| chosen(app) == "dos.pdf");
    press(app, Key::Enter);
    idle(app, 5);
    tab_to(app, "documentos.descripcion");
    write(app, "Segunda hoja");
    press(app, Key::Enter);
    idle(app, 3);
    tab_to(app, "documentos.lista");
    press(app, Key::ArrowUp);
    note_midway(app, |app| chosen(app) == "uno.pdf");
    press(app, Key::Delete);
    idle(app, 5);
}

/// El documento elegido en la lista.
fn chosen(app: &NeoApp) -> String {
    let one = app.views.documents.selected.and_then(|id| catalog(app).attachments.get(id));
    one.map(|a| a.file_name.clone()).unwrap_or_default()
}

fn keys_documents_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Solo con el teclado: Ctrl+Mayús+J agrega documentos y en la lista las flechas los eligen", midway());
    let id = find(app, M, "TUB-1").expect("recurso").id;
    let docs = listed(catalog(app), id);
    check(c, "Solo con el teclado: Intro abre el elegido y su descripción se escribe", {
        OPENED.lock().expect("estado").len() == 1
            && catalog(app)
                .attachments
                .all()
                .iter()
                .any(|a| a.file_name == "dos.pdf" && a.description == "Segunda hoja")
    });
    check(c, "Solo con el teclado: Supr pregunta antes de quitar", {
        docs.len() == 2 && matches!(app.dialogs.documents.question, Some(Question::Remove(_)))
    });
    crate::script::set_opener(None);
}

/// Con un clic las teclas ya son del documento, no de la ficha ni del recurso.
fn click_keys(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    idle(app, 3);
    note_midway(app, |app| app.dialogs.documents.question.is_none() && app.dialogs.resource.form.is_some());
    click(app, "documentos.renglon.1");
    press(app, Key::Delete);
    idle(app, 3);
}

fn asked(app: &NeoApp) -> String {
    let Some(Question::Remove(id)) = app.dialogs.documents.question else { return String::new() };
    catalog(app).attachments.get(id).map(|a| a.file_name.clone()).unwrap_or_default()
}

fn click_keys_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Esc cierra la pregunta y deja la ficha abierta", midway());
    check(c, "Clic en un documento de la ficha y Supr pregunta por ese documento", {
        asked(app) == "dos.pdf" && app.dialogs.resource.form.is_some()
    });
}

fn panel_keys(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    press(app, Key::Escape);
    idle(app, 3);
    app.injected.push_back(Injected::Call(|app, _| app.views.documents_panel = true));
    idle(app, 3);
    click(app, "celda.TUB-1.Code");
    click(app, "documentos.renglon.0");
    press(app, Key::Delete);
    idle(app, 3);
    note_midway(app, |app| asked(app) == "uno.pdf" && app.dialogs.resource.removal.is_none());
    press(app, Key::Escape);
    // De regreso en la lista de recursos, las teclas vuelven a ser de ella.
    click(app, "celda.TUB-1.Code");
    press(app, Key::Delete);
    idle(app, 3);
}

fn panel_keys_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Clic en un documento del panel y Supr pregunta por el documento, no por el recurso", midway());
    check(c, "Clic en el recurso y Supr pregunta por el recurso, no por el documento", {
        app.dialogs.resource.removal.is_some() && app.dialogs.documents.question.is_none()
    });
}

/// Una descripción que no cabe detiene la ficha las veces que se acepte.
fn accept_twice(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    idle(app, 3);
    app.injected.push_back(Injected::Call(|app, _| app.views.documents_panel = false));
    double_click(app, "celda.TUB-1.Code");
    idle(app, 5);
    click(app, "ficha.pestana.Documentos");
    idle(app, 3);
    click(app, "documentos.renglon.0");
    click(app, "documentos.descripcion");
    type_cell(app, &"x".repeat(300));
    idle(app, 2);
    for _ in 0..3 {
        click(app, "ficha.aceptar");
        idle(app, 5);
    }
    note_midway(app, |app| app.dialogs.resource.form.is_some());
}

fn accept_twice_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Aceptar otra vez con una descripción que no cabe no cierra la ficha", midway());
    let shown = crate::script::last_rect(ctx, "documentos.descripcion.error").is_some();
    check(c, "El aviso de la descripción que no cabe sigue a la vista", shown);
    let kept = catalog(app).attachments.all().iter().any(|a| a.file_name == "uno.pdf" && a.description.is_empty());
    check(c, "El documento conserva la descripción que tenía", kept);
    press(app, Key::Escape);
    press(app, Key::Escape);
}

/// «Cerrar» tampoco pierde lo escrito; Esc sí cierra.
fn close_window(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, _| {
        let id = find(app, M, "TUB-1").expect("recurso").id;
        app.dialogs.documents.window = Some(AttachmentOwner::Resource(id));
    }));
    idle(app, 5);
    click(app, "documentos.renglon.0");
    click(app, "documentos.descripcion");
    type_cell(app, &"x".repeat(300));
    idle(app, 2);
    click(app, "documentos.cerrar");
    click(app, "documentos.cerrar");
    note_midway(app, |app| app.dialogs.documents.window.is_some());
    press(app, Key::Escape);
    idle(app, 3);
}

fn close_window_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "«Cerrar» no pierde una descripción que no cabe y Esc sí cierra la ventana", {
        midway() && app.dialogs.documents.window.is_none()
    });
}

static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
