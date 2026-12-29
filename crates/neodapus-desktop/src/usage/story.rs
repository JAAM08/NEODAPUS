//! La historia completa de M1.2 en una sola obra, a 1366 × 768 (`docs/PLAN_M1.2.9.md`, paso 6): de una
//! lista **inventada**, con el formato que deja Excel, al respaldo .zip. Con ratón y teclado.

use std::collections::BTreeSet;

use neodapus_domain::{FieldFormat, ResourceField, ResourceFieldKind};

use super::lists::{ctrl_click, undo_once};
use super::search::{press, settle};
use super::*;

pub(super) const STEPS: [(&str, Setup, Setup); 11] = [
    ("u345_historia_pegar_la_lista", list, list_check),
    ("u346_historia_la_lista_en_la_obra", taken, taken_check),
    ("u347_historia_cotizar_con_iva", quote, quote_check),
    ("u348_historia_aplicar_la_cotizacion", apply, apply_check),
    ("u349_historia_documento_y_campo", details, details_check),
    ("u350_historia_enviar_a_la_biblioteca", send, send_check),
    ("u351_historia_homologar_y_depurar", merge, merge_check),
    ("u352_historia_deshacer_y_rehacer_todo", back, back_check),
    ("u353_historia_guardar_cerrar_y_abrir", reopen, reopen_check),
    ("u354_historia_traer_con_f5_a_otra_obra", other, other_check),
    ("u355_historia_respaldar_y_restaurar", backup, backup_check),
];

const M: ResourceKind = ResourceKind::Material;
const SHELF: &str = "Biblioteca de la historia";

fn project() -> PathBuf {
    paths().0.join("historia").join(ext("Historia completa"))
}

fn second() -> PathBuf {
    paths().0.join("historia").join(ext("Segunda obra"))
}

fn shelf() -> PathBuf {
    paths().0.join("historia").join(format!("{SHELF}.{}", neodapus_app::LIBRARY_FILE_EXTENSION))
}

/// Un renglón de la lista: clave, descripción, unidad, precio, tipo, subtipo, familia, subfamilia y
/// fecha, como los enseña Excel. Todo es inventado.
type Row = [&'static str; 9];

const GOOD: [Row; 14] = [
    ["CAB-010", "Cable THW-LS 10 AWG", "m", "$21.40", "Material", "", "Conductores", "Cobre", "04/12/2026"],
    ["CAB-012", "Cable THW-LS 12 AWG", "m", "$14.20", "Material", "", "Conductores", "Cobre", "04/12/2026"],
    ["CAB-012B", "Cable THW-LS 12 AWG", "m", "$14.90", "Material", "", "Conductores", "Cobre", "10/12/2026"],
    ["TUB-013", "Tubo conduit PVC 13 mm", "m", "$9.75", "Material", "", "Canalización", "", "04/12/2026"],
    ["TUB-019", "Tubo conduit PVC 19 mm, \"pesado\"", "m", "$12.30", "Material", "", "Canalización", "", "04/12/2026"],
    ["CAJ-001", "Caja registro\nde 10 × 10 cm", "pza", "$38.00", "Material", "", "Canalización", "", "04/12/2026"],
    ["TAB-008", "Tablero de 8 circuitos", "pza", "$1,250.50", "Material", "", "Tableros", "", "05/12/2026"],
    ["00125", "Tornillo de 1/4\" con taquete", "pza", "$2.35", "Material", "", "", "", ""],
    ["SOB-001", "Material que nadie usa", "pza", "$1.00", "Material", "", "", "", ""],
    ["MO-ELE", "Oficial electricista", "jor", "$780.00", "Mano de obra", "", "", "", "01/12/2026"],
    ["MO-AYU", "Ayudante de electricista", "jor", "$520.00", "Mano de obra", "", "", "", "01/12/2026"],
    ["HTA-001", "Dobladora de tubo", "pza", "$1,890.00", "Herramienta", "", "", "", ""],
    ["EQ-001", "Andamio tubular", "día", "$95.00", "Equipo", "Renta", "", "", ""],
    ["SUB-001", "Aplanado por contrato", "m2", "$185.00", "Trabajo", "Subcontrato", "", "", ""],
];

/// Los que no deben entrar: un equipo sin subtipo, un error de Excel y una columna angosta.
const BAD: [Row; 3] = [
    ["EQ-002", "Camión de 3 t", "día", "$2,100.00", "Equipo", "", "", "", ""],
    ["MAL-001", "Con el precio en error", "pza", "#N/D", "Material", "", "", "", ""],
    ["MAL-002", "Con la columna angosta", "pza", "$5.00", "Material", "", "", "", "########"],
];

/// La lista como la deja Excel en el portapapeles.
fn copied() -> String {
    let cell = |x: &&str| {
        if x.contains(['\n', '"']) { format!("\"{}\"", x.replace('"', "\"\"")) } else { x.to_string() }
    };
    let head =
        ["Código", "Descripción", "Unidad", "Precio", "Tipo", "Subtipo", "Familia", "Subfamilia", "Fecha del precio"];
    let rows = [&head].into_iter().chain(&GOOD[..7]).chain(&BAD).chain(&GOOD[7..]);
    rows.map(|r| r.iter().map(cell).collect::<Vec<_>>().join("\t") + "\r\n").collect()
}

fn kind_of(name: &str) -> ResourceKind {
    match name {
        "Material" => M,
        "Mano de obra" => ResourceKind::Labor,
        "Herramienta" => ResourceKind::Tool,
        "Equipo" => ResourceKind::Equipment,
        _ => ResourceKind::Subcontract,
    }
}

fn catalog(app: &NeoApp) -> &neodapus_domain::Catalog {
    &app.session.as_ref().expect("obra").doc().catalog
}

fn cost(app: &NeoApp, code: &str) -> Option<Decimal> {
    find(app, M, code)?.price?.national.map(|m| m.0)
}

/// Lo que se ve de cada recurso, sin su historial: un cambio ya guardado que se deshace agrega
/// ahí un registro (RN‑20), y es lo único que no regresa igual.
fn picture(app: &NeoApp) -> BTreeSet<String> {
    let c = catalog(app);
    let one = |r: &neodapus_domain::Resource| {
        let papers = c.attachments.all().iter().filter(|a| a.owner == neodapus_domain::AttachmentOwner::Resource(r.id));
        format!(
            "{:?} {} {} {} {:?} {:?} {:?} {:?} {:?} {:?}",
            r.kind,
            r.code,
            r.description,
            r.unit,
            r.price,
            c.families.label(r.family),
            r.status,
            r.merged_into,
            r.values,
            papers.map(|a| &a.file_name).collect::<Vec<_>>()
        )
    };
    c.resources.all().iter().map(one).collect()
}

/// Las tres veces que se retrata la obra: al entrar la lista, al terminar y todo deshecho.
static PICTURES: Mutex<Vec<BTreeSet<String>>> = Mutex::new(Vec::new());

fn take_picture(app: &NeoApp) {
    PICTURES.lock().expect("estado de la prueba").push(picture(app));
}

fn list(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    PICTURES.lock().expect("estado de la prueba").clear();
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    app.prefs.show_context = false;
    std::fs::create_dir_all(project().parent().expect("carpeta")).expect("carpeta de la historia");
    let info = ProjectInfo { name: "Historia completa".into(), ..Default::default() };
    app.create_project(crate::dialogs::NewProjectRequest { info, path: project(), show_params: false });
    idle(app, 15);
    push(app, [Some(Event::Paste(EXCEL_BLOCK.into())), None]);
    idle(app, 8);
    note_midway(app, |app| concepts(app) == 3 && direct_cost(app) == Some(PASTED_COST));
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::AllResources))));
    idle(app, 8);
    push(app, [Some(Event::Paste(copied())), None]);
    idle(app, 8);
    // «Precio» no dice su moneda: no se pega nada hasta elegirla (D‑131).
    note_midway(app, |app| app.dialogs.paste.as_ref().is_some_and(|d| d.setup.check().is_err()));
    click(app, "pegar.moneda.3.nacional");
    click(app, "pegar.familias");
    idle(app, 5);
}

fn list_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Historia: la hoja recibe sus conceptos y la lista pregunta la moneda de «Precio»", midway());
    let n = app.dialogs.paste.as_ref().map(|d| (d.plan.created(), d.plan.rejected()));
    check(c, "Historia: la vista previa cuenta 14 nuevos y 3 rechazados", n == Some((14, 3)));
}

fn taken(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "pegar.aceptar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| take_picture(app)));
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

/// Cada renglón contra la lista, leída aparte del programa.
fn taken_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let same = |[code, text, unit, price, kind, _, family, sub, date]: &Row| {
        let Some(r) = find(app, kind_of(kind), code) else { return false };
        let price: Decimal = price.replace(['$', ','], "").parse().expect("precio de la lista");
        let label = catalog(app).families.label(r.family);
        let dated = date.is_empty() || {
            let own = r.price.as_ref().map(|p| p.date.format("%d/%m/%Y").to_string());
            own.as_deref() == Some(*date)
        };
        r.description.split_whitespace().eq(text.split_whitespace())
            && r.unit == *unit
            && r.price.as_ref().and_then(|p| p.national) == Some(Money(price))
            && label.contains(family)
            && label.contains(sub)
            && dated
    };
    let wrong: Vec<_> = GOOD.iter().filter(|r| !same(r)).map(|r| r[0]).collect();
    if !wrong.is_empty() {
        tracing::warn!("no llegaron igual: {wrong:?}");
    }
    check(c, "Historia: los 14 llegan con su clave, texto, unidad, precio, familia y fecha", wrong.is_empty());
    check(c, "Historia: no entra ninguno de los tres rechazados y todo queda guardado", {
        catalog(app).resources.all().len() == GOOD.len() && !app.is_dirty()
    });
}

fn enter(app: &mut NeoApp) {
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

/// Cable por caja de 100 m a $1,160 con IVA: $10.00 por metro.
fn quote(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    // En 1366 de ancho sus botones de la cinta quedan a la derecha: se entra como desde el explorador.
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::Suppliers))));
    idle(app, 8);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_cell(app, "Proveedor inventado");
    enter(app);
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::Quotes))));
    idle(app, 8);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    click(app, "cotizacion.proveedor");
    click(app, "cotizacion.proveedor.Proveedor inventado");
    type_field(app, "cotizacion.folio", "H-1");
    click(app, "cotizacion.moneda.nacional");
    click(app, "cotizacion.con_iva");
    type_field(app, "cotizacion.tasa", "16");
    click(app, "cotizacion.aceptar");
    enter(app);
    click(app, "buscador.naturaleza");
    click(app, "buscador.naturaleza.material");
    click(app, "buscador.marca.CAB-012");
    click(app, "buscador.ir");
    for text in ["1160", "caja", "100"] {
        type_cell(app, text);
        idle(app, 2);
        push(app, key(Key::Tab, Modifiers::NONE));
        idle(app, 2);
    }
    push(app, key(Key::Enter, ctrl()));
    idle(app, 5);
}

fn quote_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let line = catalog(app).quote_lines.all().first().and_then(|l| l.comparable_price);
    check(c, "Historia: la caja de 100 m a $1,160 con IVA queda en $10.00 por metro", line == Some(Money(dec!(10))));
    check(c, "Historia: cotizar no cambia el precio", cost(app, "CAB-012") == Some(dec!(14.20)));
}

fn apply(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "cotizaciones.aplicar");
    click(app, "aplicar.aceptar");
    idle(app, 5);
    note_midway(app, |app| cost(app, "CAB-012") == Some(dec!(10)));
    undo_once(app);
    note_midway(app, |app| cost(app, "CAB-012") == Some(dec!(14.20)));
    push(app, key(Key::Y, ctrl()));
    idle(app, 5);
}

fn apply_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Historia: aplicarla cambia el precio, Ctrl+Z lo regresa y Ctrl+Y lo repite", {
        midway() && cost(app, "CAB-012") == Some(dec!(10))
    });
    check(c, "Historia: el costo directo de la hoja no se mueve", direct_cost(app) == Some(PASTED_COST));
}

fn details(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected
        .push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(ListPlace::Catalog(M).view()))));
    idle(app, 5);
    click(app, "celda.CAB-012.Code");
    app.injected.push_back(Injected::Call(|_, _| {
        let path = paths().0.join("historia").join("ficha inventada.pdf");
        std::fs::write(&path, b"%PDF-1.7\nhistoria\n%%EOF\n").expect("documento de la prueba");
        crate::script::prepare_pick(path);
    }));
    push(app, key(Key::J, ctrl() | Modifiers::SHIFT));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let merma = ResourceField::new(Some(M), "Merma", ResourceFieldKind::Number);
        app.execute(Command::AddCatalogField(Box::new(ResourceField { format: FieldFormat::Percent, ..merma })));
        let ids: Vec<_> = ["CAB-010", "CAB-012"].iter().filter_map(|x| find(app, M, x)).map(|r| r.id).collect();
        app.views.list(ListPlace::Catalog(M)).select_all(&ids);
        app.dispatch(ctx, Action::ChangeFieldOfSelection);
    }));
    idle(app, 5);
    click(app, "varios.campo");
    click(app, "varios.campo.Merma");
    type_field(app, "varios.valor", "12.5");
    click(app, "varios.aceptar");
    idle(app, 5);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn details_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let all = catalog(app);
    let merma = all.fields.all().first().map(|f| f.id);
    let has = |code: &str| {
        let v = find(app, M, code).zip(merma).and_then(|(r, f)| r.values.get(&f).cloned());
        matches!(v, Some(neodapus_domain::ResourceValue::Number(n)) if n == dec!(12.5))
    };
    check(c, "Historia: el documento queda en el cable y la merma de 12.5 en los dos elegidos", {
        all.attachments.all().len() == 1 && has("CAB-010") && has("CAB-012") && !has("TUB-013")
    });
}

fn send(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.prefs.default_dir = Some(paths().0.join("historia"));
    app.dispatch(ctx, Action::OpenView(ViewId::ReferenceLibrary));
    idle(app, 5);
    click(app, "bibliotecas.nueva");
    idle(app, 5);
    type_cell(app, SHELF);
    enter(app);
    idle(app, 5);
    // Solo la primera queda activa: si ya había otra, se elige esta.
    click(app, &format!("bibliotecas.activa.{}", app.prefs.libraries.entries().len()));
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::OpenView(ListPlace::Catalog(M).view()));
        let ids: Vec<_> =
            ["CAB-012", "TUB-019", "00125"].iter().filter_map(|x| find(app, M, x)).map(|r| r.id).collect();
        app.views.list(ListPlace::Catalog(M)).select_all(&ids);
    }));
    idle(app, 8);
    click(app, "cinta.Enviar a ella");
    settle(app);
    click(app, "comparar.documentos");
    click(app, "comparar.aceptar");
    settle(app);
    app.injected.push_back(Injected::Until(|app| app.task.is_none(), 500));
    idle(app, 5);
}

fn send_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let there = neodapus_app::Session::open_library(&app.libraries, &shelf()).ok();
    let same = there.as_ref().is_some_and(|s| {
        let all = &s.doc().catalog;
        let cable = find_in(s.doc(), M, "CAB-012");
        all.resources.all().len() == 3
            && all.attachments.all().len() == 1
            && cable.is_some_and(|r| r.national_cost() == Money(dec!(10)))
            && find_in(s.doc(), M, "00125").is_some()
    });
    check(c, "Historia: los tres llegan a la biblioteca con su precio, su clave y el documento", same);
    check(c, "Historia: enviar no cambia la obra", !app.is_dirty());
}

fn merge(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "celda.CAB-012.Code");
    ctrl_click(app, "celda.CAB-012B.Code");
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Homologate)));
    idle(app, 8);
    click(app, "homologar.conserva.CAB-012");
    idle(app, 5);
    click(app, "homologar.terminar");
    idle(app, 8);
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::Purge)));
    idle(app, 5);
    click(app, "depurar.marca.SOB-001");
    click(app, "depurar.continuar");
    click(app, "depurar.seguro");
    click(app, "depurar.aceptar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| take_picture(app)));
}

fn merge_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let kept = find(app, M, "CAB-012").map(|r| r.id);
    let old = catalog(app).resources.all().iter().find(|r| r.code == "CAB-012B").cloned();
    check(c, "Historia: el cable repetido queda homologado y el que se conserva sigue en $10.00", {
        kept.is_some() && old.is_some_and(|r| r.merged_into == kept) && cost(app, "CAB-012") == Some(dec!(10))
    });
    check(c, "Historia: Depurar quita solo el que nadie usa", {
        find(app, M, "SOB-001").is_none() && catalog(app).resources.all().len() == GOOD.len() - 1
    });
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

/// Con el archivo guardado, Ctrl+Z hasta quedar con la lista recién pegada, y Ctrl+Y hasta el final.
fn back(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    static STEPS: Mutex<usize> = Mutex::new(0);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let mut n = 0;
        let first = PICTURES.lock().expect("estado de la prueba")[0].clone();
        while picture(app) != first && n < 40 && app.session.as_ref().is_some_and(|s| s.history().can_undo()) {
            app.dispatch(ctx, Action::Undo);
            n += 1;
        }
        *STEPS.lock().expect("estado de la prueba") = n;
        take_picture(app);
        app.dispatch(ctx, Action::Save);
    }));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        for _ in 0..*STEPS.lock().expect("estado de la prueba") {
            app.dispatch(ctx, Action::Redo);
        }
    }));
    idle(app, 5);
}

fn back_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let all = PICTURES.lock().expect("estado de la prueba").clone();
    check(c, "Historia: Ctrl+Z regresa hasta la lista recién pegada, con el archivo guardado", all[0] == all[2]);
    check(c, "Historia: Ctrl+Y deja otra vez todo como estaba", picture(app) == all[1] && all[1] != all[0]);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        let doc = app.session.as_ref().map(|s| s.doc().clone());
        STATE.lock().expect("estado").as_mut().expect("rutas").1 = doc;
    }));
}

fn reopen(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(project()));
    app.dispatch(ctx, Action::OpenView(ListPlace::Catalog(M).view()));
    idle(app, 8);
}

fn reopen_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let same = saved_doc().is_some_and(|was| app.session.as_ref().is_some_and(|s| s.doc() == &was));
    check(c, "Historia: guardada, cerrada y abierta, la obra es idéntica", same);
}

/// Otra obra trae el cable de la biblioteca, sin su documento.
fn other(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let info = ProjectInfo { name: "Segunda obra".into(), ..Default::default() };
    app.create_project(crate::dialogs::NewProjectRequest { info, path: second(), show_params: false });
    app.dispatch(ctx, Action::OpenView(ListPlace::Catalog(M).view()));
    idle(app, 10);
    press(app, Key::F5);
    settle(app);
    press(app, Key::Enter);
    click(app, "buscador.marca.CAB-012");
    click(app, "buscador.ir");
    idle(app, 5);
    click(app, "copia.aceptar");
    settle(app);
    push(app, key(Key::S, ctrl()));
    idle(app, 5);
}

fn other_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let cable = find(app, M, "CAB-012");
    check(c, "Historia: F5 lo trae de la biblioteca con su precio y su familia, sin el documento", {
        cable.is_some_and(|r| {
            r.national_cost() == Money(dec!(10))
                && catalog(app).families.label(r.family).contains("Cobre")
                && r.origin.is_some_and(|o| o.library_name == SHELF)
        }) && catalog(app).attachments.all().is_empty()
            && !app.is_dirty()
    });
}

fn backup(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let dir = paths().0.join("historia");
    let (dest, back) = (dir.join("respaldo"), dir.join("restaurada"));
    for d in [&dest, &back] {
        std::fs::create_dir_all(d).expect("carpeta de la prueba");
    }
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenView(ViewId::ProjectLibrary));
    let st = &mut app.views.library;
    (st.folder, st.dest) = (dir.display().to_string(), dest.display().to_string());
    (st.recursive, st.zip) = (false, false);
    st.selected.clear();
    click(app, "obras.buscar");
    for name in ["Historia completa", "Segunda obra"] {
        click(app, &format!("obras.sel.{}", ext(name)));
    }
    click(app, "obras.zip");
    click(app, "obras.respaldar");
    app.injected.push_back(Injected::Until(|app| app.task.is_none(), 500));
    app.injected.push_back(Injected::Call(|app, _| {
        crate::script::prepare_pick(app.views.library.last_zip.clone().expect("hay .zip"));
        crate::script::prepare_pick(paths().0.join("historia").join("restaurada"));
    }));
    click(app, "obras.restaurar_zip");
    app.injected.push_back(Injected::Until(|app| app.task.is_none(), 500));
    idle(app, 5);
}

fn backup_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let back = paths().0.join("historia").join("restaurada");
    let doc = app.store.load(&back.join(ext("Historia completa"))).ok();
    check(c, "Historia: del .zip sale la obra completa, idéntica a la guardada", {
        doc.is_some() && doc == saved_doc() && back.join(ext("Segunda obra")).exists()
    });
    // El documento también, byte por byte.
    let paper = neodapus_app::Session::open(&app.store, &back.join(ext("Historia completa"))).ok().and_then(|s| {
        let a = s.doc().catalog.attachments.all().first()?.clone();
        neodapus_app::attachments::verify(&a, &neodapus_app::task::Control::new()).ok()
    });
    check(c, "Historia: el documento restaurado pasa su huella", paper.is_some());
}
