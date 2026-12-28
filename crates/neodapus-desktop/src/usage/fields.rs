//! Pasos de M1.2.8 de la prueba de uso: campos personalizados de los catálogos, con ratón y
//! teclado. Definirlos, capturarlos, filtrarlos, cambiar varios, pegarlos e importarlos.

use egui::{Key, Modifiers};
use neodapus_app::paste_columns::Target;
use neodapus_app::resource_list::GroupBy;
use neodapus_app::resources::CellField;
use neodapus_app::{Session, field_values};
use neodapus_domain::{FieldFormat, ResourceColumn, ResourceField, ResourceFieldKind as F};

use super::lists::{fits, undo_once};
use super::merges::cables;
use super::search::{M, press};
use super::*;

pub(super) const STEPS: [(&str, Setup, Setup); 12] = [
    ("u315_definir_un_campo", define, define_check),
    ("u316_campo_calculado", calculated, calculated_check),
    ("u317_campos_en_la_ficha", form, form_check),
    ("u318_campos_en_la_lista", cell, cell_check),
    ("u319_filtrar_ordenar_y_agrupar", filter, filter_check),
    ("u320_un_campo_en_varios", batch, batch_check),
    ("u321_pegar_campos_desde_excel", paste, paste_check),
    ("u322_renombrar_un_campo_usado", rename, rename_check),
    ("u323_eliminar_un_campo", remove, remove_check),
    ("u324_importar_definiciones", import, import_check),
    ("u325_guardar_y_abrir_los_campos", reopen, reopen_check),
    ("u326_campos_a_960x600", small, small_check),
];

const LIST: ListPlace = ListPlace::Catalog(M);

fn catalog(app: &NeoApp) -> &neodapus_domain::Catalog {
    &app.session.as_ref().expect("obra").doc().catalog
}

fn field<'a>(app: &'a NeoApp, name: &str) -> Option<&'a ResourceField> {
    catalog(app).fields.all().iter().find(|f| f.name == name)
}

fn number_of(app: &NeoApp, name: &str) -> u64 {
    field(app, name).expect("el campo").id
}

/// El valor de un campo como se captura, o nada.
fn value(app: &NeoApp, code: &str, name: &str) -> String {
    let (Some(r), Some(f)) = (find(app, M, code), field(app, name)) else { return "?".into() };
    r.values.get(&f.id).map(|v| field_values::edit_text(f, v)).unwrap_or_default()
}

fn values(app: &NeoApp, name: &str) -> Vec<String> {
    ["CAB-12", "CAB12", "CAB-D", "CAB-R", "TUB-1", "TUB-2"].iter().map(|c| value(app, c, name)).collect()
}

fn cell_key(app: &NeoApp, code: &str, name: &str) -> String {
    format!("celda.{code}.{:?}", CellField::Field(number_of(app, name)))
}

fn seen(app: &NeoApp) -> Vec<String> {
    let s = app.session.as_ref().expect("obra");
    let q = &app.views.lists.get(&LIST).expect("lista").query;
    let v = neodapus_app::resource_list::build(&s.doc().catalog, s.costs(), LIST.list(), q, None);
    v.ids.iter().filter_map(|id| s.doc().catalog.resources.get(*id)).map(|r| r.code.clone()).collect()
}

fn said(app: &NeoApp, text: &str) -> bool {
    app.log.items().iter().rev().take(8).any(|e| e.text.contains(text))
}

/// Un campo de texto con toda la ventana. Antes, uno con un nombre reservado no entra.
fn define(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.prefs.show_context = true;
    app.session = None;
    cables(app, ctx);
    app.dispatch(ctx, Action::OpenView(ViewId::CustomFields));
    idle(app, 10);
    click(app, "campos.parte.catalogos");
    click(app, "campos.agregar");
    click(app, "campo.alcance");
    click(app, "campo.alcance.1");
    type_field(app, "campo.nombre", "Costo base");
    click(app, "campo.aceptar");
    note_midway(app, |app| catalog(app).fields.is_empty() && app.dialogs.fields.definition.is_some());
    type_field(app, "campo.nombre", "Norma");
    type_field(app, "campo.longitud", "40");
    type_field(app, "campo.descripcion", "Norma que cumple");
    click(app, "campo.aceptar");
    idle(app, 5);
}

fn define_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Campos: un nombre reservado no se acepta y la ventana queda abierta", midway());
    check(c, "Campos: el de texto se crea con su alcance, su longitud y su descripción", {
        field(app, "Norma").is_some_and(|f| {
            (f.scope, f.kind, f.max_length) == (Some(M), F::Text, Some(40)) && f.description == "Norma que cumple"
        }) && crate::script::was_drawn(ctx, "campos.Norma")
    });
}

/// Los demás, y uno calculado con «Insertar…».
fn calculated(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    idle(app, 15);
    let number = |name: &str| ResourceField::new(Some(M), name, F::Number);
    for f in [
        ResourceField { format: FieldFormat::Percent, ..number("Merma") },
        ResourceField { format: FieldFormat::Currency, currency: "USD".into(), ..number("Flete") },
        ResourceField::new(Some(M), "Vence", F::Date),
        ResourceField::new(None, "Aprobado", F::Flag),
    ] {
        app.execute(Command::AddCatalogField(Box::new(f)));
    }
    click(app, "campos.agregar");
    click(app, "campo.alcance");
    click(app, "campo.alcance.1");
    type_field(app, "campo.nombre", "Con merma");
    click(app, "campo.tipo.formula");
    click(app, "campo.formato.Moneda");
    type_field(app, "campo.moneda", "MXN");
    type_field(app, "campo.formula", "costo_base * (1 + ");
    click(app, "campo.insertar");
    click(app, "campo.insertar.[Merma]");
    idle(app, 3);
    push(app, [Some(Event::Text(" / 100".into())), None]);
    note_midway(app, |app| {
        let d = app.dialogs.fields.definition.as_ref().expect("la ventana");
        d.field.expression == "costo_base * (1 + [Merma] / 100"
    });
    click(app, "campo.aceptar");
    note_midway(app, |app| app.dialogs.fields.definition.is_some());
    push(app, [Some(Event::Text(")".into())), None]);
    idle(app, 3);
}

fn calculated_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let typed = app.dialogs.fields.definition.as_ref().map(|d| d.field.expression.clone());
    check(c, "Campos: «Insertar…» pone el nombre donde está el cursor, y una fórmula sin cerrar no se acepta", {
        midway() && typed.is_some_and(|t| t.starts_with("costo_base * (1 + [Merma] / 100"))
    });
    check(c, "Campos: la ventana de un calculado con todo lo suyo cabe en 1366 × 768", {
        fits(ctx, &["campo.alcance", "campo.nombre", "campo.formula", "campo.insertar", "campo.aceptar"])
    });
}

/// Se termina la fórmula y se captura en la ficha. Un dato que no se entiende la detiene.
fn form(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    idle(app, 15);
    type_field(app, "campo.formula", "costo_base * (1 + [Merma] / 100)");
    click(app, "campo.aceptar");
    idle(app, 5);
    note_midway(app, |app| field(app, "Con merma").is_some() && app.dialogs.fields.definition.is_none());
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    }));
    double_click(app, "celda.TUB-1.Code");
    click(app, "ficha.pestana.Campos");
    type_field(app, "ficha.campo.Norma", "NMX-J-534");
    type_field(app, "ficha.campo.Merma", "doce");
    type_field(app, "ficha.campo.Vence", "31/01/2027");
    click(app, "ficha.campo.Aprobado");
    click(app, "ficha.campo.Aprobado.1");
    click(app, "ficha.aceptar");
    note_midway(app, |app| app.dialogs.resource.form.is_some() && value(app, "TUB-1", "Norma").is_empty());
    type_field(app, "ficha.campo.Merma", "10%");
    click(app, "ficha.aceptar");
    idle(app, 5);
    double_click(app, "celda.TUB-1.Code");
    click(app, "ficha.pestana.Campos");
    idle(app, 8);
}

fn form_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Campos en la ficha: un porcentaje que no se entiende no deja aceptar ni guarda nada", midway());
    let got = ["Norma", "Merma", "Vence", "Aprobado", "Flete"].map(|n| value(app, "TUB-1", n));
    check(c, "Campos en la ficha: quedan los cuatro capturados y el vacío sigue vacío", {
        got == ["NMX-J-534", "10%", "31/01/2027", "Sí", ""]
    });
    check(c, "Campos en la ficha: caben en 1366 × 768 con sus botones", {
        fits(ctx, &["ficha.campo.Norma", "ficha.campo.Con merma", "ficha.aceptar"])
    });
    let s = app.session.as_ref().expect("obra");
    let (r, id) = (find(app, M, "TUB-1").expect("recurso"), number_of(app, "Con merma"));
    let total = s.costs().field(&s.doc().catalog, &r, id);
    let right = matches!(total, Some(neodapus_calc::FieldOutcome::Value(n)) if n == dec!(104.5));
    check(c, "Campos: el calculado da 95 más 10%, 104.50", right);
}

/// F2 en la celda de un campo, y la columna junto a la clave.
fn cell(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    press(app, Key::Escape);
    app.injected.push_back(Injected::Call(|app, _| {
        let list = LIST.list();
        let mut columns = app.session.as_ref().expect("obra").doc().columns_of(list);
        let mut own = Vec::new();
        columns.retain(|c| {
            let field = matches!(c.column, ResourceColumn::Field(_));
            if field {
                own.push(neodapus_domain::ResourceColumnSpec { visible: true, ..*c });
            }
            !field
        });
        let code = columns.iter().position(|c| c.column == ResourceColumn::Code).expect("clave");
        columns.splice(code + 1..code + 1, own);
        app.execute(Command::SetResourceColumns { list, columns });
    }));
    idle(app, 8);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let key = cell_key(app, "TUB-2", "Merma");
        let at = crate::script::last_rect(ctx, &key).expect("la celda").center();
        app.injected.push_front(Injected::Frame);
        for pressed in [false, true] {
            app.injected.push_front(Injected::Event(Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }));
        }
        app.injected.push_front(Injected::Event(Event::PointerMoved(at)));
    }));
    idle(app, 5);
    press(app, Key::F2);
    type_cell(app, "5");
    press(app, Key::Enter);
    idle(app, 5);
}

fn cell_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Campos en la lista: F2 captura en la celda, y 5 en un porcentaje es 5%", {
        value(app, "TUB-2", "Merma") == "5%" && values(app, "Merma")[..4].iter().all(String::is_empty)
    });
    let drawn = |n| crate::script::was_drawn(ctx, &cell_key(app, "TUB-1", n));
    check(c, "Campos en la lista: cada campo tiene su columna", {
        ["Norma", "Merma", "Flete", "Vence", "Aprobado"].into_iter().all(drawn)
    });
}

fn filter(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        let column = ResourceColumn::Field(number_of(app, "Merma"));
        app.dispatch(ctx, Action::FilterResources(Some(column)));
    }));
    idle(app, 5);
    click(app, "filtro.0.condicion");
    click(app, "filtro.0.condicion.Less");
    type_field(app, "filtro.0.valor", "8%");
    click(app, "filtro.aceptar");
    idle(app, 5);
    note_midway(app, |app| seen(app) == ["TUB-2"]);
    app.injected.push_back(Injected::Call(|app, _| {
        let (merma, approved) = (number_of(app, "Merma"), number_of(app, "Aprobado"));
        let q = &mut app.views.list(LIST).query;
        q.clear_filters();
        q.sort_click(ResourceColumn::Field(merma), false);
        q.sort_click(ResourceColumn::Field(merma), false);
        q.group = vec![GroupBy::Field(approved)];
    }));
    idle(app, 5);
}

fn filter_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Campos: la merma menor de 8% deja solo el que la tiene, y el vacío no cuenta como cero", midway());
    let order = seen(app);
    check(c, "Campos: ordena de mayor a menor dentro de cada grupo de «Aprobado»", {
        order.first().is_some_and(|c| c == "TUB-1") && order.get(1).is_some_and(|c| c == "TUB-2") && order.len() == 6
    });
    let q = &mut app.views.list(LIST).query;
    q.group.clear();
    q.sort = vec![(ResourceColumn::Code, true)];
}

/// Un valor en los cuatro cables de una vez, con un solo Ctrl+Z.
fn batch(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.injected.push_back(Injected::Call(|app, ctx| {
        let ids: Vec<_> = ["CAB-12", "CAB12", "CAB-D", "CAB-R", "TUB-1"]
            .iter()
            .filter_map(|c| find(app, M, c))
            .map(|r| r.id)
            .collect();
        app.views.list(LIST).select_all(&ids);
        app.dispatch(ctx, Action::ChangeFieldOfSelection);
    }));
    idle(app, 5);
    click(app, "varios.campo");
    click(app, "varios.campo.Norma");
    type_field(app, "varios.valor", "NMX-J-010");
    click(app, "varios.aceptar");
    idle(app, 5);
    note_midway(app, |app| {
        values(app, "Norma") == ["NMX-J-010", "NMX-J-010", "NMX-J-010", "NMX-J-010", "NMX-J-010", ""]
    });
    undo_once(app);
    note_midway(app, |app| values(app, "Norma") == ["", "", "", "", "NMX-J-534", ""]);
    push(app, key(Key::Y, ctrl()));
    idle(app, 5);
}

fn batch_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Campos: un valor en cinco recursos es un solo cambio, y Ctrl+Z regresa el que ya tenía", {
        midway() && values(app, "Norma")[0] == "NMX-J-010"
    });
}

/// Una fecha y dos porcentajes que se pueden leer de dos maneras: Pegar no se enciende.
fn paste(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    idle(app, 15);
    click(app, "celda.CAB-12.Code");
    let text = "Clave\tVence\tMerma\tFlete\tNorma\r\nCAB-12\t01/02/2027\t0.05\t$12.50\tNMX\r\n\
                CAB12\t25/02/2027\t0.1\t3\tANCE\r\nCAB-D\t2027-03-04\t7%\tcaro\tUL\r\n";
    push(app, [Some(Event::Paste(text.into())), None]);
    idle(app, 8);
    click(app, "pegar.signo.3");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let d = app.dialogs.paste.as_ref().expect("la vista previa");
        let merma = Target::Cell(CellField::Field(number_of(app, "Merma")));
        let good = d.setup.columns[2] == merma && d.plan.pending() == 3 && d.setup.check().is_ok();
        let all = ["pegar.lectura.1.2.0", "pegar.todos.2.1", "pegar.faltan", "pegar.aceptar"];
        MIDWAY.lock().expect("estado").push(good && fits(ctx, &all));
    }));
    click(app, "pegar.aceptar");
    note_midway(app, |app| app.dialogs.paste.is_some() && value(app, "CAB-12", "Vence").is_empty());
    click(app, "pegar.todos.2.1");
    click(app, "pegar.lectura.1.2.0");
    idle(app, 5);
}

fn paste_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Pegar campos: con un valor sin elegir Pegar está apagado, y todo cabe en 1366 × 768", midway());
    let d = app.dialogs.paste.as_ref();
    check(c, "Pegar campos: elegido todo quedan 2 de 3, y el renglón malo dice por qué", {
        d.is_some_and(|d| {
            (d.plan.pending(), d.plan.updated(), d.plan.rejected()) == (0, 2, 1) && d.plan.choices.len() == 3
        })
    });
}

fn rename(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "pegar.aceptar");
    idle(app, 5);
    note_midway(app, |app| {
        values(app, "Vence")[..3] == ["01/02/2027", "25/02/2027", ""]
            && values(app, "Merma")[..3] == ["5%", "10%", ""]
            && values(app, "Flete")[..3] == ["12.5", "3", ""]
            && values(app, "Norma")[..3] == ["NMX", "ANCE", "NMX-J-010"]
    });
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::CustomFields))));
    idle(app, 5);
    click(app, "campos.Merma.modificar");
    type_field(app, "campo.nombre", "Desperdicio");
    note_midway(app, |app| app.dialogs.fields.definition.is_some());
    app.injected.push_back(Injected::Call(|_, ctx| {
        MIDWAY.lock().expect("estado").push(crate::script::was_drawn(ctx, "campo.corrige"));
    }));
    click(app, "campo.aceptar");
    idle(app, 5);
}

fn rename_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Pegar campos: entra lo que se eligió, el renglón rechazado no cambia nada", midway());
    check(c, "Campos: al renombrar se corrige la fórmula que lo usa y sus valores siguen", {
        field(app, "Con merma").is_some_and(|f| f.expression == "costo_base * (1 + [Desperdicio] / 100)")
            && values(app, "Desperdicio") == ["5%", "10%", "", "", "10%", "5%"]
    });
}

fn remove(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "campos.Desperdicio.eliminar");
    idle(app, 3);
    app.injected.push_back(Injected::Call(|_, ctx| {
        MIDWAY.lock().expect("estado").push(crate::script::was_drawn(ctx, "eliminar_campo.motivo"));
    }));
    click(app, "eliminar_campo.cancelar");
    click(app, "campos.Norma.eliminar");
    idle(app, 3);
    app.injected.push_back(Injected::Call(|_, ctx| {
        MIDWAY.lock().expect("estado").push(crate::script::was_drawn(ctx, "eliminar_campo.cuantos"));
    }));
    click(app, "eliminar_campo.aceptar");
    idle(app, 5);
    note_midway(app, |app| field(app, "Norma").is_none());
    undo_once(app);
}

fn remove_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Campos: el que usa una fórmula no se elimina y se dice cuál; el otro dice cuántos valores tiene", {
        midway()
    });
    check(c, "Campos: Ctrl+Z regresa el campo eliminado con todos sus valores", {
        values(app, "Norma") == ["NMX", "ANCE", "NMX-J-010", "NMX-J-010", "NMX-J-010", ""]
    });
}

/// De una biblioteca: uno choca con el de aquí y el otro entra.
fn import(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    let path = paths().0.join("Campos.neodapuslib");
    let mut from = neodapus_app::LibraryDocument {
        info: neodapus_domain::LibraryInfo { name: "Campos".into(), ..Default::default() },
        catalog: Default::default(),
    };
    for (name, kind) in [("norma", F::Text), ("Garantía", F::Number)] {
        from.catalog.add_field(ResourceField::new(Some(M), name, kind)).expect("campo de la prueba");
    }
    Session::create_library(&app.libraries, &path, &from).expect("biblioteca de la prueba");
    crate::script::prepare_pick(path);
    click(app, "campos.importar");
    idle(app, 40);
    app.injected.push_back(Injected::Call(|_, ctx| {
        MIDWAY.lock().expect("estado").push(crate::script::was_drawn(ctx, "importar_campos.norma"));
    }));
    click(app, "importar_campos.norma");
    note_midway(app, |app| app.dialogs.fields.import.as_ref().is_some_and(|d| d.picked.is_empty()));
    click(app, "importar_campos.Garantía");
    click(app, "importar_campos.aceptar");
    idle(app, 5);
}

fn import_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Importar definiciones: la que ya existe no se puede elegir", midway());
    check(c, "Importar definiciones: entra la otra, sin valores", {
        field(app, "Garantía").is_some_and(|f| f.kind == F::Number)
            && values(app, "Garantía").iter().all(String::is_empty)
            && said(app, "Ctrl+Z")
    });
}

fn reopen(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let before = app.session.as_ref().map(|s| s.doc().clone());
    STATE.lock().expect("estado").as_mut().expect("rutas").1 = before;
    let path = app.session.as_ref().and_then(|s| s.path()).map(std::path::Path::to_path_buf).expect("obra guardada");
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(path));
    app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
    idle(app, 8);
}

fn reopen_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let same = app.session.as_ref().zip(saved_doc()).is_some_and(|(s, was)| s.doc() == &was);
    check(c, "Campos: al guardar y abrir siguen los campos, los valores y las columnas", same);
}

/// La definición, la ficha y el pegado en la pantalla más chica.
fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(960.0, 600.0)));
    app.prefs.show_context = false;
    app.dispatch(ctx, Action::OpenView(ViewId::CustomFields));
    idle(app, 15);
    click(app, "campos.parte.catalogos");
    click(app, "campos.Con merma.modificar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|_, ctx| {
        let keys = ["campo.alcance", "campo.nombre", "campo.formula", "campo.aceptar", "campo.cancelar"];
        MIDWAY.lock().expect("estado").push(fits(ctx, &keys));
    }));
    click(app, "campo.cancelar");
    app.injected.push_back(Injected::Call(|app, ctx| {
        app.dispatch(ctx, Action::OpenView(ViewId::Catalog(M)));
        app.show_resources(&[find(app, M, "CAB-12").expect("recurso").id]);
    }));
    idle(app, 5);
    click(app, "celda.CAB-12.Code");
    let text = "Clave\tVence\tDesperdicio\r\nCAB-12\t01/02/2027\t0.05\r\nCAB12\t03/02/2027\t0.1\r\n";
    push(app, [Some(Event::Paste(text.into())), None]);
    idle(app, 8);
}

fn small_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "A 960 × 600 la ventana de un campo enseña lo suyo y sus botones", midway());
    let keys = ["pegar.todos.1.0", "pegar.todos.2.1", "pegar.lectura.1.2.0", "pegar.aceptar", "pegar.cancelar"];
    check(c, "A 960 × 600 al pegar campos se alcanzan las preguntas y los botones", {
        fits(ctx, &keys) && app.dialogs.paste.as_ref().is_some_and(|d| d.plan.pending() == 4)
    });
}
