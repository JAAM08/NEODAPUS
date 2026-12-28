//! Pasos de M1.2.8 de la prueba de uso: documentos adjuntos de recursos, proveedores y
//! cotizaciones, con ratón y teclado.

use std::path::Path;

use egui::{Key, Modifiers};
use neodapus_app::attachments::of_owner;
use neodapus_domain::{
    Attachment, AttachmentOwner, Quote, QuoteLine, ResourceColumn, ResourceStatus, Supplier, TaxMode,
};

use super::lists::{fits, undo_once};
use super::merges::cables;
use super::search::{M, day, press};
use super::*;
use crate::dialogs::resource::FormTab;
use crate::views::documents::Question;

pub(super) const STEPS: [(&str, Setup, Setup); 18] = [
    ("u300_adjuntar_con_el_teclado", attach, attach_check),
    ("u301_columna_y_filtro_de_documentos", column, column_check),
    ("u302_repetidos_y_no_admitidos", refused, refused_check),
    ("u303_descripcion_de_un_documento", describe, describe_check),
    ("u304_abrir_un_documento", open, open_check),
    ("u305_sin_programa_para_abrirlo", no_program, no_program_check),
    ("u306_guardar_una_copia_ocupada", occupied, occupied_check),
    ("u307_quitar_y_deshacer", remove, remove_check),
    ("u308_documentos_en_la_ficha", form, form_check),
    ("u309_homologado_solo_consulta", merged, merged_check),
    ("u310_documento_de_una_cotizacion_aplicada", quote, quote_check),
    ("u311_documento_de_un_proveedor", supplier, supplier_check),
    ("u312_guardar_cerrar_y_abrir", reopen, reopen_check),
    ("u313_respaldo_de_una_biblioteca", library, library_check),
    ("u314_documentos_a_960x600", small, small_check),
    ("u314b_teclado_mientras_se_guarda", busy, busy_check),
    ("u314c_teclas_de_la_ficha_con_una_tarea", held, held_check),
    ("u314d_la_descripcion_se_aplica_al_salir", left, left_check),
];

fn folder() -> PathBuf {
    paths().0.join("documentos")
}

fn pdf(text: &str) -> Vec<u8> {
    format!("%PDF-1.7\n{text}\n%%EOF\n").into_bytes()
}

/// Escribe un archivo de la prueba y lo deja listo para el selector.
fn prepare(name: &str, bytes: &[u8]) {
    let path = folder().join(name);
    std::fs::write(&path, bytes).expect("archivo de la prueba");
    crate::script::prepare_pick(path);
}

fn catalog(app: &NeoApp) -> &neodapus_domain::Catalog {
    &app.session.as_ref().expect("obra").doc().catalog
}

fn cable(app: &NeoApp, code: &str) -> AttachmentOwner {
    AttachmentOwner::Resource(find(app, M, code).expect("recurso").id)
}

fn docs(app: &NeoApp, owner: AttachmentOwner) -> Vec<Attachment> {
    of_owner(catalog(app), owner).cloned().collect()
}

fn names(app: &NeoApp, code: &str) -> Vec<String> {
    docs(app, cable(app, code)).into_iter().map(|a| a.file_name).collect()
}

fn said(app: &NeoApp, text: &str) -> bool {
    app.log.items().iter().rev().take(8).any(|e| e.text.contains(text))
}

fn column_ids(app: &NeoApp) -> Vec<String> {
    let s = app.session.as_ref().expect("obra");
    let place = ListPlace::Catalog(M);
    let q = &app.views.lists.get(&place).expect("lista").query;
    let v = neodapus_app::resource_list::build(&s.doc().catalog, s.costs(), place.list(), q, None);
    v.ids.iter().filter_map(|id| s.doc().catalog.resources.get(*id)).map(|r| r.code.clone()).collect()
}

/// Dos archivos de una vez, con Ctrl+Mayús+J sobre el recurso elegido.
fn attach(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    std::fs::create_dir_all(folder()).expect("carpeta de la prueba");
    app.injected.push_back(Injected::Call(|app, ctx| {
        // El catálogo grande de la prueba anterior no tiene archivo: al cerrarlo preguntaría.
        app.session = None;
        cables(app, ctx);
    }));
    idle(app, 8);
    click(app, "celda.CAB-D.Code");
    app.injected.push_back(Injected::Call(|_, _| {
        prepare("ficha técnica.pdf", &pdf("uno"));
        prepare("medidas.csv", "clave,largo\r\nCAB-D,100\r\n".as_bytes());
    }));
    push(app, key(Key::J, ctrl() | Modifiers::SHIFT));
    idle(app, 5);
}

fn attach_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Documentos: Ctrl+Mayús+J agrega los dos elegidos al recurso", {
        names(app, "CAB-D") == ["ficha técnica.pdf", "medidas.csv"] && app.is_dirty()
    });
}

/// La columna empieza oculta. Se muestra, se filtra y con doble clic abre la lista.
fn column(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|_, ctx| {
        MIDWAY.lock().expect("estado").push(!crate::script::was_drawn(ctx, "celda.CAB-D.Documentos"));
    }));
    app.injected.push_back(Injected::Call(|app, ctx| {
        let list = ListPlace::Catalog(M).list();
        let mut columns = app.session.as_ref().expect("obra").doc().resource_columns.of(list);
        // Junto a la clave, para que quepa a la vista.
        let from = columns.iter().position(|c| c.column == ResourceColumn::Documents).expect("columna");
        let mut documents = columns.remove(from);
        documents.visible = true;
        let code = columns.iter().position(|c| c.column == ResourceColumn::Code).expect("columna");
        columns.insert(code + 1, documents);
        app.execute(Command::SetResourceColumns { list, columns });
        app.dispatch(ctx, Action::FilterResources(Some(ResourceColumn::Documents)));
    }));
    idle(app, 5);
    click(app, "filtro.0.condicion");
    click(app, "filtro.0.condicion.Greater");
    type_field(app, "filtro.0.valor", "1");
    click(app, "filtro.aceptar");
    idle(app, 5);
    note_midway(app, |app| column_ids(app) == ["CAB-D"]);
    app.injected.push_back(Injected::Call(|app, _| {
        app.views.list(ListPlace::Catalog(M)).query.filters[0].op = neodapus_app::filters::FilterOp::Empty;
    }));
    note_midway(app, |app| {
        let ids = column_ids(app);
        ids.len() == 5 && !ids.contains(&"CAB-D".to_string())
    });
    app.injected.push_back(Injected::Call(|app, _| {
        app.views.list(ListPlace::Catalog(M)).query.clear_filters();
    }));
    idle(app, 5);
    // Las pruebas anteriores pueden dejar la lista recorrida a la derecha.
    app.injected.push_back(Injected::Call(|app, ctx| {
        super::purge::wheel(app, ctx, "celda.CAB-D.Description", egui::vec2(5_000.0, 0.0));
    }));
    idle(app, 40);
    double_click(app, "celda.CAB-D.Documentos");
    idle(app, 5);
}

fn column_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Documentos: la columna empieza oculta y se filtra por con y sin documentos", midway());
    let drawn = |k| crate::script::was_drawn(ctx, k);
    check(c, "Documentos: doble clic en su columna abre la lista con los dos", {
        app.dialogs.documents.window == Some(cable(app, "CAB-D"))
            && drawn("documentos.renglon.1")
            && !drawn("documentos.renglon.2")
            && app.dialogs.resource.form.is_none()
    });
}

/// El mismo con otro nombre, un programa con nombre de PDF, uno vacío y otro con el mismo
/// nombre y otro contenido.
fn refused(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|_, _| {
        prepare("copia.pdf", &pdf("uno"));
        prepare("programa.pdf", b"MZ esto no es un PDF");
        prepare("vacío.pdf", b"");
        std::fs::create_dir_all(folder().join("otra")).expect("carpeta");
        prepare("otra/ficha técnica.pdf", &pdf("dos"));
        prepare("gemelo.pdf", &pdf("dos"));
    }));
    click(app, "documentos.agregar");
    idle(app, 5);
}

fn refused_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Documentos: el repetido, el que no es PDF y el vacío no entran, y se dice por qué", {
        said(app, "copia.pdf no se agregó. Ya está aquí como «ficha técnica.pdf»")
            && said(app, "programa.pdf no se agregó")
            && said(app, "vacío.pdf no se agregó")
    });
    check(c, "Documentos: dos iguales elegidos juntos: solo entra el primero", {
        said(app, "gemelo.pdf no se agregó. Ya está aquí como «ficha técnica.pdf»")
    });
    check(c, "Documentos: el mismo nombre con otro contenido entra, con aviso", {
        names(app, "CAB-D") == ["ficha técnica.pdf", "medidas.csv", "ficha técnica.pdf"] && said(app, "Quedan los dos")
    });
}

fn described(app: &NeoApp) -> String {
    docs(app, cable(app, "CAB-D"))[0].description.clone()
}

/// La descripción, con Intro; una de 257 y una con dos renglones se rechazan completas.
fn describe(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "documentos.renglon.0");
    click(app, "documentos.descripcion");
    type_cell(app, "Ficha del fabricante, revisión 3");
    press(app, Key::Enter);
    idle(app, 3);
    note_midway(app, |app| {
        described(app) == "Ficha del fabricante, revisión 3" && app.dialogs.documents.window.is_some()
    });
    click(app, "documentos.descripcion");
    type_cell(app, &"ñ".repeat(257));
    press(app, Key::Enter);
    idle(app, 3);
    note_midway(app, |app| described(app) == "Ficha del fabricante, revisión 3");
    drawn_midway!(app, "documentos.descripcion.error");
    click(app, "documentos.descripcion");
    push(app, key(Key::A, ctrl()));
    push(app, [Some(egui::Event::Paste("dos\nrenglones".into())), None]);
    press(app, Key::Enter);
    idle(app, 3);
    note_midway(app, |app| described(app) == "Ficha del fabricante, revisión 3");
    drawn_midway!(app, "documentos.descripcion.error");
    // Esc deja la que tenía y no cierra la ventana.
    click(app, "documentos.descripcion");
    press(app, Key::Escape);
    idle(app, 3);
}

fn describe_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Documentos: la descripción se guarda con Intro; 257 caracteres o dos renglones se rechazan completos", {
        midway()
    });
    check(c, "Documentos: Esc en la descripción regresa la anterior sin cerrar la ventana", {
        app.dialogs.documents.window.is_some() && !crate::script::was_drawn(ctx, "documentos.descripcion.error")
    });
}

static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Doble clic: se abre una copia de solo lectura, igual al documento.
fn open(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    crate::script::set_opener(Some(|p: &Path| {
        OPENED.lock().expect("estado").push(p.to_path_buf());
        Ok(())
    }));
    double_click(app, "documentos.renglon.0");
    idle(app, 8);
}

fn open_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let opened = std::mem::take(&mut *OPENED.lock().expect("estado"));
    check(c, "Documentos: doble clic abre una copia de solo lectura, igual byte por byte y con su nombre", {
        opened.len() == 1
            && opened[0].file_name().is_some_and(|n| n == "ficha técnica.pdf")
            && std::fs::read(&opened[0]).is_ok_and(|b| b == pdf("uno"))
            && std::fs::metadata(&opened[0]).is_ok_and(|m| m.permissions().readonly())
    });
    check(c, "Documentos: abrir uno no cambia la obra", {
        docs(app, cable(app, "CAB-D")).len() == 3 && app.dialogs.documents.question.is_none()
    });
}

fn out() -> PathBuf {
    folder().join("fuera").join("copia de la ficha.pdf")
}

/// El sistema no tiene con qué abrirlo: se dice y desde ahí se guarda una copia.
fn no_program(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    crate::script::set_opener(Some(|_: &Path| Err(std::io::Error::from_raw_os_error(1155))));
    std::fs::create_dir_all(folder().join("fuera")).expect("carpeta");
    click(app, "documentos.abrir");
    idle(app, 5);
    note_midway(app, |app| matches!(app.dialogs.documents.question, Some(Question::NotOpened { .. })));
    drawn_midway!(app, "documentos.no_abrio.motivo");
    app.injected.push_back(Injected::Call(|_, _| crate::script::prepare_pick(out())));
    click(app, "documentos.no_abrio.aceptar");
    idle(app, 5);
}

fn no_program_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Documentos: si no hay con qué abrirlo se dice, y ofrece guardar una copia", midway());
    check(c, "Documentos: la copia guardada es idéntica y no quedan temporales", {
        std::fs::read(out()).is_ok_and(|b| b == pdf("uno"))
            && std::fs::read_dir(folder().join("fuera")).is_ok_and(|d| d.count() == 1)
            && app.dialogs.documents.window.is_some()
    });
}

/// Ya hay un archivo ahí: se pregunta; que no, no cambia nada; que sí, se reemplaza.
fn occupied(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    std::fs::write(out(), b"lo que ya estaba").expect("archivo de la prueba");
    app.injected.push_back(Injected::Call(|_, _| crate::script::prepare_pick(out())));
    click(app, "documentos.copia");
    idle(app, 3);
    note_midway(
        app,
        |app| matches!(&app.dialogs.documents.question, Some(Question::Replace { to, .. }) if *to == out()),
    );
    click(app, "documentos.reemplazar.cancelar");
    idle(app, 3);
    note_midway(app, |app| {
        std::fs::read(out()).is_ok_and(|b| b == b"lo que ya estaba") && app.dialogs.documents.question.is_none()
    });
    app.injected.push_back(Injected::Call(|_, _| crate::script::prepare_pick(out())));
    click(app, "documentos.copia");
    click(app, "documentos.reemplazar.aceptar");
    idle(app, 5);
}

fn occupied_check(_app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Documentos: si ya hay un archivo pregunta antes, y al decir que no queda igual", midway());
    check(c, "Documentos: al aceptar, el archivo es idéntico al documento", {
        std::fs::read(out()).is_ok_and(|b| b == pdf("uno"))
    });
}

fn remove(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "documentos.renglon.1");
    click(app, "documentos.quitar");
    drawn_midway!(app, "documentos.quitar.aceptar");
    click(app, "documentos.quitar.cancelar");
    note_midway(app, |app| names(app, "CAB-D").len() == 3);
    click(app, "documentos.quitar");
    click(app, "documentos.quitar.aceptar");
    note_midway(app, |app| names(app, "CAB-D") == ["ficha técnica.pdf", "ficha técnica.pdf"]);
    click(app, "documentos.cerrar");
    undo_once(app);
}

fn remove_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Documentos: quitar pide confirmación y cancelar no quita nada", midway());
    let docs = docs(app, cable(app, "CAB-D"));
    check(c, "Documentos: Ctrl+Z regresa el documento quitado, con su contenido", {
        app.dialogs.documents.window.is_none()
            && docs
                .iter()
                .any(|a| a.file_name == "medidas.csv" && a.data.read_all().is_ok_and(|b| b.starts_with(b"clave,largo")))
    });
}

/// En la ficha: lo que se escribía en General sigue ahí después de quitar un documento.
fn form(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    double_click(app, "celda.CAB-D.Code");
    idle(app, 5);
    click(app, "ficha.descripcion");
    type_cell(app, "Cable cambiado en la ficha");
    click(app, "ficha.pestana.Documentos");
    click(app, "documentos.renglon.2");
    click(app, "documentos.quitar");
    click(app, "documentos.quitar.aceptar");
    idle(app, 5);
    note_midway(app, |app| {
        let f = app.dialogs.resource.form.as_ref();
        f.is_some_and(|f| f.tab == FormTab::Documents && f.form.description == "Cable cambiado en la ficha")
            && names(app, "CAB-D") == ["ficha técnica.pdf", "medidas.csv"]
    });
    app.injected.push_back(Injected::Call(|_, _| prepare("plano.pdf", &pdf("tres"))));
    click(app, "documentos.agregar");
    idle(app, 5);
    // Una descripción que no cabe detiene Aceptar, con lo escrito y el motivo a la vista.
    click(app, "documentos.renglon.2");
    click(app, "documentos.descripcion");
    type_cell(app, &"ñ".repeat(257));
    click(app, "ficha.aceptar");
    idle(app, 5);
    drawn_midway!(app, "documentos.descripcion.error");
    note_midway(app, |app| app.dialogs.resource.form.is_some());
    click(app, "documentos.descripcion");
    type_cell(app, "Plano de la caseta");
    click(app, "ficha.aceptar");
    idle(app, 5);
}

fn form_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Documentos en la ficha: quitar uno no pierde lo escrito, y una descripción que no cabe detiene Aceptar",
        midway(),
    );
    check(c, "Documentos en la ficha: se agregan ahí mismo y Aceptar guarda lo demás", {
        names(app, "CAB-D") == ["ficha técnica.pdf", "medidas.csv", "plano.pdf"]
            && find(app, M, "CAB-D").is_some_and(|r| r.description == "Cable cambiado en la ficha")
            && docs(app, cable(app, "CAB-D")).iter().any(|a| a.description == "Plano de la caseta")
    });
}

/// CAB-D se homologa en CAB-12: sus documentos se ven y se abren, y nada más.
fn merged(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    crate::script::set_opener(Some(|p: &Path| {
        OPENED.lock().expect("estado").push(p.to_path_buf());
        Ok(())
    }));
    app.injected.push_back(Injected::Call(|app, _| {
        let (from, into) = (find(app, M, "CAB-D").expect("recurso").id, find(app, M, "CAB-12").expect("recurso").id);
        let s = app.session.as_mut().expect("obra");
        let today = day(2026, 7, 1);
        let v =
            neodapus_app::merge::preview(s.doc(), s.usage(), s.costs(), into, &[from], today).expect("vista previa");
        // El importado también cuesta dólares: homologarlo se acepta aparte.
        let all = std::collections::BTreeSet::from([from]);
        s.execute(v.command(&all, chrono::Utc::now()).expect("homologable")).expect("homologado");
        let owner = AttachmentOwner::Resource(from);
        crate::views::documents::run(app, owner, crate::views::documents::Ask::Show);
    }));
    idle(app, 5);
    click(app, "documentos.renglon.0");
    // Apagados: no preguntan ni piden archivos.
    click(app, "documentos.quitar");
    click(app, "documentos.agregar");
    note_midway(app, |app| app.dialogs.documents.question.is_none());
    drawn_midway!(app, "documentos.solo_consulta");
    click(app, "documentos.abrir");
    idle(app, 5);
}

fn merged_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let opened = std::mem::take(&mut *OPENED.lock().expect("estado"));
    check(c, "Documentos de un homologado: se abren, pero no se agregan ni se quitan, y se dice quién lo sustituye", {
        midway()
            && opened.len() == 1
            && find(app, M, "CAB-D").is_some_and(|r| r.status == ResourceStatus::Merged)
            && names(app, "CAB-D").len() == 3
    });
}

/// Una cotización de dos cables, aplicada, con su PDF.
fn quoted(app: &mut NeoApp) {
    let resources = ["CAB-12", "TUB-1"].map(|c| find(app, M, c).expect("recurso"));
    let supplier = app.execute(Command::AddSupplier(Box::new(Supplier::new("Eléctrica del Bajío"))));
    let quote = Quote {
        id: 0,
        supplier: supplier.and_then(|e| e.supplier).expect("proveedor"),
        date: day(2026, 12, 1),
        valid_until: None,
        folio: "EB-9".into(),
        currency: CostPart::National,
        default_tax_mode: TaxMode::Without,
        default_tax_rate: None,
        voided: false,
        notes: String::new(),
    };
    let lines = resources.iter().enumerate().map(|(i, r)| QuoteLine {
        id: 0,
        quote: 0,
        resource: r.id,
        sort_index: i as u32,
        supplier_description: String::new(),
        quoted_unit: r.unit.clone(),
        original_price: r.price.and_then(|p| p.national).expect("precio"),
        tax_mode: TaxMode::Without,
        tax_rate: None,
        unit_factor: Decimal::ONE,
        net_price: None,
        comparable_price: None,
    });
    let lines = lines.collect();
    app.execute(Command::AddQuote { quote: Box::new(quote), lines });
}

fn the_quote(app: &NeoApp) -> AttachmentOwner {
    AttachmentOwner::Quote(catalog(app).quotes.all().iter().find(|q| q.folio == "EB-9").expect("cotización").id)
}

/// Lo que quitar su documento no debe cambiar: precios, historial, cotizaciones y proveedores.
fn around(app: &NeoApp) -> String {
    let c = catalog(app);
    let prices: Vec<_> = c.resources.all().iter().map(|r| r.price).collect();
    let history: Vec<_> = c.prices.all().collect();
    format!("{prices:?}{history:?}{:?}{:?}{:?}", c.quotes.all(), c.quote_lines.all(), c.suppliers.all())
}

static AROUND: Mutex<Option<String>> = Mutex::new(None);

fn quote(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "documentos.cerrar");
    app.injected.push_back(Injected::Call(|app, ctx| {
        quoted(app);
        app.dispatch(ctx, Action::OpenView(ViewId::Quotes));
    }));
    idle(app, 8);
    click(app, "cotizaciones.renglon.Eléctrica del Bajío.EB-9");
    click(app, "cotizaciones.aplicar");
    idle(app, 5);
    click(app, "aplicar.aceptar");
    idle(app, 5);
    click(app, "cotizaciones.documentos");
    app.injected.push_back(Injected::Call(|_, _| prepare("cotización EB-9.pdf", &pdf("precios"))));
    click(app, "documentos.agregar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        *AROUND.lock().expect("estado") = Some(around(app));
    }));
    click(app, "documentos.renglon.0");
    click(app, "documentos.quitar");
    // CA‑07: la confirmación nombra los dos precios que respalda.
    drawn_midway!(app, "documentos.precio.0", "documentos.precio.1");
    click(app, "documentos.quitar.aceptar");
    idle(app, 5);
    note_midway(app, |app| {
        docs(app, the_quote(app)).is_empty() && AROUND.lock().expect("estado").as_deref() == Some(around(app).as_str())
    });
    click(app, "documentos.cerrar");
    undo_once(app);
}

fn quote_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let applied = catalog(app).prices.all().filter(|r| r.quote_line.is_some()).count();
    check(c, "Documento de una cotización aplicada: antes de quitarlo enseña los precios que respalda", {
        midway() && applied == 2
    });
    check(c, "Documento de una cotización: Ctrl+Z lo regresa y nada más cambia", {
        docs(app, the_quote(app)).len() == 1 && AROUND.lock().expect("estado").as_deref() == Some(around(app).as_str())
    });
}

fn supplier(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::Suppliers))));
    idle(app, 5);
    click(app, "proveedores.renglon.Eléctrica del Bajío");
    click(app, "proveedores.documentos");
    app.injected.push_back(Injected::Call(|_, _| prepare("constancia.pdf", &pdf("constancia"))));
    click(app, "documentos.agregar");
    idle(app, 5);
    click(app, "documentos.cerrar");
}

fn supplier_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let id = catalog(app).suppliers.all()[0].id;
    let own = docs(app, AttachmentOwner::Supplier(id));
    check(c, "Documentos de un proveedor: se agregan desde su lista", {
        own.len() == 1 && own[0].file_name == "constancia.pdf"
    });
}

type Doc = (AttachmentOwner, String, String, Vec<u8>);

static SAVED: Mutex<Vec<Doc>> = Mutex::new(Vec::new());

fn all_docs(app: &NeoApp) -> Vec<Doc> {
    let docs = catalog(app).attachments.all().iter();
    docs.map(|a| (a.owner, a.file_name.clone(), a.description.clone(), a.data.read_all().unwrap_or_default())).collect()
}

fn reopen(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        *SAVED.lock().expect("estado") = all_docs(app);
        app.dispatch(ctx, Action::Save);
        app.dispatch(ctx, Action::CloseProject);
        app.dispatch(ctx, Action::OpenPath(paths().0.join(ext("Cables"))));
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    }));
    idle(app, 8);
}

fn reopen_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let saved = std::mem::take(&mut *SAVED.lock().expect("estado"));
    check(c, "Documentos: después de guardar, cerrar y abrir están los cinco, byte por byte", {
        saved.len() == 5 && saved == all_docs(app) && !app.is_dirty()
    });
}

fn shelf() -> PathBuf {
    folder().join(format!("Fichas.{}", neodapus_app::LIBRARY_FILE_EXTENSION))
}

fn restored(name: &str) -> PathBuf {
    folder().join("restaurada").join(format!("{name}.{}", neodapus_app::LIBRARY_FILE_EXTENSION))
}

fn registered(app: &NeoApp, path: &Path) -> bool {
    app.prefs.libraries.entries().iter().any(|e| neodapus_app::libraries::same_file(&e.path, path))
}

/// Los bytes del documento del recurso de esa biblioteca.
fn shelf_doc(app: &NeoApp, path: &Path) -> Option<Vec<u8>> {
    let doc = neodapus_app::LibraryStore::open(&app.libraries, path).ok()?.doc;
    let [a] = doc.catalog.attachments.all() else { return None };
    a.data.read_all().ok()
}

/// Una biblioteca con un documento: se respalda, se restaura dos veces y se elige cuál usar.
fn library(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        let mut doc = neodapus_app::LibraryDocument::default();
        doc.info.name = "Fichas".into();
        doc.catalog.currencies = catalog(app).currencies.clone();
        app.create_library(&shelf(), &doc);
        app.dispatch(ctx, Action::OpenPath(shelf()));
    }));
    idle(app, 8);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let r = super::search::resource("LIB-1", "Cable con ficha", dec!(10.50), day(2026, 5, 1));
        app.execute(Command::AddResource { resource: Box::new(r), at: chrono::Utc::now() });
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
        app.show_resources(&[find(app, M, "LIB-1").expect("recurso").id]);
        prepare("ficha de biblioteca.pdf", &pdf("biblioteca"));
    }));
    idle(app, 5);
    push(app, key(Key::J, ctrl() | Modifiers::SHIFT));
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::OpenPath(paths().0.join(ext("Cables"))));
        app.dispatch(ctx, Action::OpenView(ViewId::ReferenceLibrary));
        let n = app.prefs.libraries.entries().iter().position(|e| e.name == "Fichas").expect("registrada");
        std::fs::create_dir_all(folder().join("restaurada")).expect("carpeta");
        crate::script::prepare_pick(folder().join("fichas.zip"));
        click(app, &format!("bibliotecas.respaldar.{n}"));
        restore_shelf(app);
        note_midway(app, |app| {
            let c = app.dialogs.library.collision.as_ref();
            c.is_some_and(|c| c.other.path == restored("Fichas")) && registered(app, &shelf())
        });
        click(app, "identidad.dejar");
        idle(app, 3);
        note_midway(app, |app| registered(app, &shelf()) && !registered(app, &restored("Fichas")));
        restore_shelf(app);
        click(app, "identidad.usar");
        idle(app, 3);
    }));
}

fn restore_shelf(app: &mut NeoApp) {
    app.injected.push_back(Injected::Call(|_, _| {
        crate::script::prepare_pick(folder().join("fichas.zip"));
        crate::script::prepare_pick(folder().join("restaurada"));
    }));
    click(app, "bibliotecas.restaurar");
    idle(app, 5);
}

fn library_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Respaldo de una biblioteca: al restaurarla se pregunta cuál usar y dejar la registrada no cambia nada",
        { midway() },
    );
    check(c, "Respaldo de una biblioteca: la segunda vez queda como «(2)», y al elegirla es la registrada", {
        registered(app, &restored("Fichas (2)")) && !registered(app, &shelf())
    });
    let whole = |p: &Path| shelf_doc(app, p) == Some(pdf("biblioteca"));
    check(c, "Respaldo de una biblioteca: la original y las dos restauradas traen su documento, byte por byte", {
        whole(&shelf()) && whole(&restored("Fichas")) && whole(&restored("Fichas (2)"))
    });
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
}

/// El panel de abajo y la ventana en la pantalla más chica.
fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    app.prefs.show_context = false;
    idle(app, 15);
    app.injected.push_back(Injected::Call(|app, ctx| {
        // El homologado solo sale con su filtro; el que se quedó también sirve.
        app.dispatch(ctx, Action::ToggleDocumentsPanel);
        app.show_resources(&[find(app, M, "TUB-1").expect("recurso").id]);
    }));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|_, _| prepare("tubo.pdf", &pdf("tubo"))));
    click(app, "documentos.agregar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|_, ctx| {
        let keys = ["celda.TUB-1.Code", "documentos.titulo", "documentos.agregar", "documentos.renglon.0"];
        MIDWAY.lock().expect("estado").push(fits(ctx, &keys));
    }));
    click(app, "documentos.cerrar_panel");
    note_midway(app, |app| !app.views.documents_panel);
    app.injected.push_back(Injected::Call(|app, _| {
        let owner = cable(app, "TUB-1");
        crate::views::documents::run(app, owner, crate::views::documents::Ask::Show);
    }));
    idle(app, 5);
    click(app, "documentos.renglon.0");
    idle(app, 5);
}

fn small_check(_app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "A 960 × 600 el panel de documentos se ve junto con la lista", midway());
    let keys = [
        "documentos.agregar",
        "documentos.abrir",
        "documentos.copia",
        "documentos.quitar",
        "documentos.renglon.0",
        "documentos.descripcion",
        "documentos.cerrar",
    ];
    check(c, "A 960 × 600 la ventana de documentos enseña la lista, la descripción y todos sus botones", {
        fits(ctx, &keys)
    });
    crate::script::set_opener(None);
}

/// Más de lo que se guarda en el momento: el guardado sigue en otro hilo.
const LONG: usize = 24_000_000;

fn slow() -> PathBuf {
    paths().0.join(ext("Guardado largo"))
}

fn idle_now(app: &NeoApp) -> bool {
    app.task.is_none()
}

/// Con el guardado en curso, lo que se teclea o se pega no entra en la obra (revisión 1).
fn busy(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.save_to(Some(&slow()));
        for n in 1..=4 {
            let mut bytes = pdf(&format!("plano grande {n}"));
            bytes.resize(LONG, b' ');
            prepare(&format!("plano grande {n}.pdf"), &bytes);
        }
        app.pick_documents(cable(app, "TUB-1"));
        app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
    }));
    app.injected.push_back(Injected::Until(idle_now, 500));
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dialogs.documents = Default::default();
        app.dispatch(ctx, Action::OpenView(ViewId::BudgetSheet));
        ctx.memory_mut(egui::Memory::stop_text_input);
    }));
    idle(app, 5);
    // Antes de guardar sí entra: así se sabe que estas teclas llegan a la hoja.
    push(app, [Some(Event::Paste(EXCEL_BLOCK.into())), None]);
    note_midway(app, |app| concepts(app) == 3 && names(app, "TUB-1").contains(&"plano grande 4.pdf".into()));
    push(app, key(Key::S, ctrl()));
    app.injected.push_back(Injected::Until(|app| app.task.is_some(), 100));
    push(app, [Some(Event::Paste(EXCEL_BLOCK.into())), None]);
    push(app, key(Key::Delete, Modifiers::NONE));
    push(app, key(Key::Z, ctrl()));
    note_midway(app, |app| app.task.is_some() && concepts(app) == 3);
    app.injected.push_back(Injected::Until(idle_now, 500));
    idle(app, 3);
}

fn busy_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let opened = neodapus_app::ProjectStore::open(&app.store, &slow(), None);
    let written = match opened {
        Ok(neodapus_app::Opening::Ready(o)) => Some(o.doc.budget),
        _ => None,
    };
    let own = app.session.as_ref().expect("obra").doc();
    check(c, "Guardar con documentos grandes: lo que se pega, borra o deshace mientras tanto no entra en la obra", {
        midway() && idle_now(app) && concepts(app) == 3
    });
    check(c, "Guardar con documentos grandes: el archivo tiene lo mismo que la pantalla y no quedan cambios", {
        !app.is_dirty() && written.is_some_and(|w| w == own.budget)
    });
}

/// Una tarea que no termina hasta que se cancela.
fn endless(app: &mut NeoApp) {
    app.injected.push_back(Injected::Call(|app, _| {
        app.run_task("Una tarea larga…", u64::MAX, |control| {
            while !control.is_canceled() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Box::new(|_| ())
        });
    }));
    idle(app, 3);
}

fn the_form(app: &NeoApp) -> Option<(FormTab, &str, bool)> {
    app.dialogs.resource.form.as_ref().map(|f| (f.tab, f.form.description.as_str(), f.is_discarding()))
}

/// La ficha de TUB-1 en Documentos, con otra descripción sin aceptar.
fn changed_form(app: &mut NeoApp) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
        app.show_resources(&[find(app, M, "TUB-1").expect("recurso").id]);
    }));
    idle(app, 5);
    double_click(app, "celda.TUB-1.Code");
    idle(app, 5);
    click(app, "ficha.descripcion");
    type_cell(app, "Sin aceptar");
    click(app, "ficha.pestana.Documentos");
    idle(app, 3);
}

/// Con una tarea en curso, Intro no acepta la ficha de abajo y Esc solo cancela la tarea.
fn held(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    changed_form(app);
    endless(app);
    let same = |app: &NeoApp| the_form(app) == Some((FormTab::Documents, "Sin aceptar", false));
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 3);
    note_midway(app, |app| app.task.is_some());
    note_midway(app, same);
    push(app, key(Key::Escape, Modifiers::NONE));
    app.injected.push_back(Injected::Until(idle_now, 200));
    idle(app, 3);
    note_midway(app, same);
    // Ya sin tarea, Esc es de la ficha.
    press(app, Key::Escape);
    idle(app, 2);
    note_midway(app, |app| the_form(app).is_some_and(|(.., asking)| asking));
    press(app, Key::Escape);
    idle(app, 2);
}

fn held_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Una tarea en curso: Intro no acepta la ficha de abajo y Esc solo cancela la tarea", {
        midway() && idle_now(app) && find(app, M, "TUB-1").is_some_and(|r| r.description != "Sin aceptar")
    });
}

fn told_of(app: &NeoApp, n: usize) -> String {
    docs(app, cable(app, "TUB-1")).get(n).map(|a| a.description.clone()).unwrap_or_default()
}

fn write_description(app: &mut NeoApp, row: usize, text: &str) {
    click(app, &format!("documentos.renglon.{row}"));
    click(app, "documentos.descripcion");
    type_cell(app, text);
    idle(app, 2);
}

/// La descripción escrita se aplica al elegir otro documento, al presionar un botón, al
/// cambiar de pestaña y al aceptar la ficha.
fn left(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    write_description(app, 0, "Al elegir otro");
    write_description(app, 1, "Al agregar");
    app.injected.push_back(Injected::Call(|_, _| prepare("otro tubo.pdf", &pdf("otro tubo"))));
    click(app, "documentos.agregar");
    idle(app, 5);
    note_midway(app, |app| names(app, "TUB-1").contains(&"otro tubo.pdf".into()));
    write_description(app, 2, "Al cambiar de pestaña");
    click(app, "ficha.pestana.General");
    idle(app, 3);
    note_midway(app, |app| told_of(app, 2) == "Al cambiar de pestaña");
    click(app, "ficha.pestana.Documentos");
    write_description(app, 3, "Al aceptar");
    click(app, "ficha.aceptar");
    idle(app, 3);
}

fn left_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(
        c,
        "Descripción de un documento: se aplica al elegir otro, al agregar, al cambiar de pestaña y al aceptar",
        {
            midway()
                && the_form(app).is_none()
                && ["Al elegir otro", "Al agregar", "Al cambiar de pestaña", "Al aceptar"]
                    .iter()
                    .enumerate()
                    .all(|(n, t)| told_of(app, n) == *t)
        },
    );
}
