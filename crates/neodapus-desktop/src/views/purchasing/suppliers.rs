//! Proveedores de la obra: la lista, su captura y su eliminación o desactivación
//! (RN‑43; diseño §7.8).

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::ViewId;
use neodapus_app::suppliers::{SupplierForm, SupplierRemoval, list, removal as removal_of};
use neodapus_domain::AttachmentOwner;

use super::{Ask, Dialog, Footer, about, arrows, cell, count, footer, header, note, others};
use crate::actions::Action;
use crate::app::NeoApp;
use crate::dialogs::resource::{buttons, capitalized, modal};
use crate::icons::Icon;
use crate::script::mark;
use crate::views::documents::button_text;
use crate::widgets::small_ribbon_button;

#[derive(Clone, Debug, Default)]
pub struct SuppliersState {
    pub text: String,
    pub inactive: bool,
    pub selected: Option<u64>,
    scroll: bool,
}

/// Quién pidió capturar un proveedor: al aceptar queda elegido ahí.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    List,
    Quote,
    Resource,
}

#[derive(Clone, Debug)]
pub struct SupplierDialog {
    pub form: SupplierForm,
    pub origin: Origin,
    pub discarding: bool,
    attempted: bool,
    focus: bool,
    error: Option<String>,
    serial: u64,
}

/// Abre la captura de un proveedor nuevo, o la de `id`.
pub fn open(app: &mut NeoApp, id: Option<u64>, origin: Origin) {
    let Some(s) = app.session.as_ref() else { return };
    let form = match id {
        None => SupplierForm::for_new(),
        Some(id) => match s.doc().catalog.suppliers.get(id) {
            Some(x) => SupplierForm::for_edit(x),
            None => return,
        },
    };
    let serial = app.views.purchasing.next_serial();
    app.views.purchasing.supplier =
        Some(SupplierDialog { form, origin, discarding: false, attempted: false, focus: true, error: None, serial });
}

pub fn run(app: &mut NeoApp, ask: Ask) {
    app.open_view(ViewId::Suppliers);
    let selected = app.views.purchasing.suppliers.selected;
    match (ask, selected) {
        (Ask::AddSupplier, _) => open(app, None, Origin::List),
        (_, None) => app.log.info("Seleccione un proveedor."),
        (Ask::EditSupplier, id) => open(app, id, Origin::List),
        (Ask::RemoveSupplier, Some(id)) => app.views.purchasing.dialog = Some(Dialog::RemoveSupplier(id)),
        (Ask::QuotesOfSupplier, id) => {
            app.views.purchasing.quotes.show_only(id);
            app.open_view(ViewId::Quotes);
        }
        (Ask::SupplierDocuments, Some(id)) => {
            app.dialogs.documents.window = Some(AttachmentOwner::Supplier(id));
        }
        _ => {}
    }
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let catalog = &session.doc().catalog;
    let st = &mut app.views.purchasing.suppliers;
    if st.selected.is_some_and(|id| catalog.suppliers.get(id).is_none()) {
        st.selected = None;
    }
    let rows = list(catalog, &st.text, st.inactive);
    let current = st.selected.and_then(|id| catalog.suppliers.get(id));
    let mut ask = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
        let mut button = |ui: &mut egui::Ui, g: Icon, key: &str, text: &str, on: bool, tip: &str, a: Ask| {
            let r = small_ribbon_button(ui, &pal, g, text, on, tip);
            mark(ui.ctx(), format!("proveedores.{key}"), r.rect);
            if r.clicked() && on {
                ask = Some(a);
            }
        };
        let one = current.is_some();
        button(ui, Icon::AddRow, "agregar", "Agregar", true, "Agregar un proveedor (Insert)", Ask::AddSupplier);
        button(ui, Icon::Pencil, "modificar", "Modificar", one, "Datos del proveedor (F2)", Ask::EditSupplier);
        let tip = "Eliminarlo, o desactivarlo si ya se usó (Supr)";
        button(ui, Icon::Delete, "eliminar", "Eliminar…", one, tip, Ask::RemoveSupplier);
        button(ui, Icon::Table, "cotizaciones", "Sus cotizaciones", one, "Ver las suyas", Ask::QuotesOfSupplier);
        let text = button_text(catalog, current.map(|s| AttachmentOwner::Supplier(s.id)));
        let tip = "Los del proveedor: constancia fiscal, catálogo, lista de precios…";
        button(ui, Icon::Paperclip, "documentos", &text, one, tip, Ask::SupplierDocuments);
        ui.separator();
        let r = ui.add(egui::TextEdit::singleline(&mut st.text).hint_text("Nombre, RFC, contacto o ciudad"));
        mark(ui.ctx(), "proveedores.texto", r.rect);
        let r = ui.checkbox(&mut st.inactive, "Ver inactivos");
        mark(ui.ctx(), "proveedores.inactivos", r.rect);
        ui.label(RichText::new(count(rows.len(), "proveedor", "proveedores")).small().color(pal.text_muted));
    });
    ui.add_space(2.0);
    if catalog.suppliers.all().is_empty() {
        ui.add_space(12.0);
        let text = "La obra todavía no tiene proveedores. Agregue el primero con «Agregar» o con Insert.";
        ui.label(RichText::new(text).color(pal.text_muted));
    } else if rows.is_empty() {
        ui.add_space(12.0);
        ui.label(RichText::new("Ningún proveedor cumple.").color(pal.text_muted));
    }
    let at = st.selected.and_then(|id| rows.iter().position(|r| r.id == id));
    let mut pick = None;
    let mut open_it = false;
    let scroll = std::mem::take(&mut st.scroll).then_some(at).flatten();
    if !rows.is_empty() {
        ui.scope(|ui| {
            ui.style_mut().interaction.selectable_labels = false;
            let mut t = TableBuilder::new(ui)
                .id_salt("proveedores")
                .striped(true)
                .sense(Sense::click())
                .cell_layout(Layout::left_to_right(Align::Center))
                .auto_shrink([false, false])
                .column(Column::remainder().at_least(190.0).clip(true))
                .column(Column::initial(112.0).clip(true).resizable(true))
                .column(Column::initial(120.0).clip(true).resizable(true))
                .column(Column::initial(150.0).clip(true).resizable(true))
                .column(Column::initial(110.0).clip(true).resizable(true))
                .column(Column::initial(90.0).clip(true).resizable(true))
                .column(Column::initial(90.0).clip(true).resizable(true))
                .column(Column::initial(80.0).clip(true).resizable(true))
                .column(Column::exact(64.0).clip(true));
            if let Some(i) = scroll {
                t = t.scroll_to_row(i, None);
            }
            t.header(20.0, |mut h| {
                let titles =
                    ["Nombre", "RFC", "Ciudad", "Contacto", "Teléfono", "Cotizaciones", "Última", "Recursos", "Estado"];
                header(&mut h, &pal, &titles);
            })
            .body(|body| {
                body.rows(22.0, rows.len(), |mut row| {
                    let x = &rows[row.index()];
                    let Some(s) = catalog.suppliers.get(x.id) else { return };
                    row.set_selected(st.selected == Some(x.id));
                    let color = if s.active { pal.text } else { pal.text_muted };
                    let last = x.last_quote.map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default();
                    let state = if s.active { "Activo" } else { "Inactivo" };
                    let texts = [
                        s.name.clone(),
                        s.rfc.clone(),
                        s.city.clone(),
                        s.contact.clone(),
                        s.phone.clone(),
                        x.quotes.to_string(),
                        last,
                        x.resources.to_string(),
                        state.to_string(),
                    ];
                    let mut at = egui::Rect::NOTHING;
                    for (i, t) in texts.into_iter().enumerate() {
                        let (rect, _) = row.col(|ui| cell(ui, t, color));
                        if i == 0 {
                            at = rect;
                        }
                    }
                    let r = row.response();
                    mark(&r.ctx, format!("proveedores.renglon.{}", s.name), at);
                    if r.clicked() || r.double_clicked() {
                        pick = Some(x.id);
                    }
                    open_it |= r.double_clicked();
                });
            });
        });
    }
    if let Some(i) = arrows(app, ui.ctx(), ViewId::Suppliers, rows.len(), at) {
        pick = rows.get(i).map(|r| r.id);
        app.views.purchasing.suppliers.scroll = true;
    }
    if pick.is_some() {
        app.views.purchasing.suppliers.selected = pick;
    }
    if open_it {
        ask = Some(Ask::EditSupplier);
    }
    if let Some(a) = ask {
        app.queue.push(Action::Purchasing(a));
    }
}

const FIELDS: [&str; 7] =
    ["nombre del proveedor", "RFC del proveedor", "contacto", "teléfono", "correo", "ciudad", "notas"];

pub fn dialog(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.views.purchasing.supplier.take() else { return };
    let pal = app.palette;
    let catalog = &app.session.as_ref().expect("verificado en dialogs").doc().catalog;
    let problems = d.form.problems(catalog);
    let warnings = d.form.warnings(catalog);
    // En uno nuevo, lo que falta no se reclama hasta intentar aceptar.
    let shown: &[String] =
        if d.attempted || !d.form.is_new() || !d.form.name.trim().is_empty() { &problems } else { &[] };
    let title = if d.form.is_new() { "Agregar proveedor" } else { "Modificar proveedor" };
    let mut answer = None;
    let width = 520.0_f32.min(ctx.content_rect().width() - 40.0);
    let mut in_notes = false;
    egui::Modal::new(egui::Id::unique("proveedor")).show(ctx, |ui| {
        ui.set_width(width);
        ui.heading(title);
        ui.add_space(4.0);
        ui.push_id(d.serial, |ui| {
            egui::Grid::new("proveedor_datos").num_columns(2).spacing([14.0, 6.0]).show(ui, |ui| {
                let f = &mut d.form;
                let mut focus = std::mem::take(&mut d.focus);
                for (label, key, field, text) in [
                    ("Nombre", "nombre", 0, &mut f.name),
                    ("RFC", "rfc", 1, &mut f.rfc),
                    ("Contacto", "contacto", 2, &mut f.contact),
                    ("Teléfono", "telefono", 3, &mut f.phone),
                    ("Correo", "correo", 4, &mut f.email),
                    ("Ciudad", "ciudad", 5, &mut f.city),
                ] {
                    ui.label(label);
                    ui.vertical(|ui| {
                        let r = ui.add(egui::TextEdit::singleline(text).id_salt(key).desired_width(width - 130.0));
                        mark(ui.ctx(), format!("proveedor.{key}"), r.rect);
                        if std::mem::take(&mut focus) {
                            r.request_focus();
                        }
                        for p in about(shown, FIELDS[field]) {
                            note(ui, pal.error, p);
                        }
                    });
                    ui.end_row();
                }
                ui.label("Notas");
                ui.vertical(|ui| {
                    let r = ui.add(
                        egui::TextEdit::multiline(&mut f.notes)
                            .id_salt("notas")
                            .desired_rows(2)
                            .desired_width(width - 130.0),
                    );
                    in_notes = r.has_focus();
                    mark(ui.ctx(), "proveedor.notas", r.rect);
                    for p in about(shown, FIELDS[6]) {
                        note(ui, pal.error, p);
                    }
                });
                ui.end_row();
                if !f.is_new() {
                    ui.label("");
                    let r = ui.checkbox(&mut f.active, "Activo: se puede elegir en fichas y cotizaciones");
                    mark(ui.ctx(), "proveedor.activo", r.rect);
                    ui.end_row();
                }
            });
        });
        for p in others(shown, &FIELDS) {
            note(ui, pal.error, p);
        }
        for w in &warnings {
            note(ui, pal.warn, w);
        }
        if let Some(e) = &d.error {
            ui.colored_label(pal.error, e);
        }
        let f = Footer {
            key: "proveedor",
            accept: "Aceptar",
            blocked: None,
            touched: d.form.is_touched(),
            enter: !in_notes,
        };
        answer = footer(ui, &pal, f, &mut d.discarding);
    });
    if answer == Some(false) {
        return;
    }
    if answer == Some(true) {
        d.attempted = true;
        d.error = None;
        match d.form.command(catalog) {
            Err(_) => {}
            Ok(None) => return,
            Ok(Some(cmd)) => match app.try_execute(cmd) {
                Ok(effect) => {
                    let name = d.form.read().name;
                    let done = if d.form.is_new() { "agregado" } else { "modificado" };
                    app.log.success(format!("Proveedor «{name}» {done}. Ctrl+Z para deshacer."));
                    let id = effect.supplier;
                    let st = &mut app.views.purchasing;
                    st.suppliers.selected = id.or(st.suppliers.selected);
                    st.suppliers.scroll = true;
                    match (d.origin, &mut st.dialog, &mut app.dialogs.resource.form) {
                        (Origin::Quote, Some(Dialog::Quote(q)), _) => q.form.supplier = id,
                        (Origin::Resource, _, Some(f)) => f.form.supplier = id,
                        _ => {}
                    }
                    return;
                }
                Err(e) => d.error = Some(capitalized(&e.to_string())),
            },
        }
    }
    app.views.purchasing.supplier = Some(d);
}

/// Eliminar o, si ya se usó, desactivar. Dice antes qué va a pasar y por qué.
pub fn removal(app: &mut NeoApp, ctx: &egui::Context, id: u64) -> Option<Dialog> {
    let catalog = &app.session.as_ref()?.doc().catalog;
    let name = catalog.suppliers.get(id)?.name.clone();
    let (what, cmd) = removal_of(catalog, id)?;
    let (title, text, accept) = match &what {
        SupplierRemoval::Delete => (
            format!("Eliminar «{name}»"),
            "No tiene cotizaciones, recursos ni adjuntos: se elimina.".into(),
            "Eliminar",
        ),
        SupplierRemoval::Deactivate(why) => (
            format!("Desactivar «{name}»"),
            format!(
                "No se puede eliminar porque {why}. Se desactiva: no se podrá elegir en fichas ni cotizaciones \
                 nuevas. Sus cotizaciones y el historial de precios quedan igual, pero en el comparativo solo cuentan \
                 si usted las incluye."
            ),
            "Desactivar",
        ),
        SupplierRemoval::Stays(why) => {
            (format!("«{name}» ya está inactivo"), format!("No se puede eliminar porque {why}."), "Aceptar")
        }
    };
    let mut answer = None;
    let esc = modal(ctx, "quitar_proveedor", &title, 460.0, |ui| {
        ui.label(text);
        answer = buttons(ui, "proveedores.quitar", accept, true);
    });
    match (answer, cmd) {
        (Some(true), Some(cmd)) => {
            if app.execute(cmd).is_some() {
                let done = if what == SupplierRemoval::Delete { "eliminado" } else { "desactivado" };
                app.log.success(format!("Proveedor «{name}» {done}. Ctrl+Z para deshacer."));
            }
            None
        }
        (Some(_), _) => None,
        (None, _) if esc => None,
        _ => Some(Dialog::RemoveSupplier(id)),
    }
}

/// Selector de proveedor con un botón para agregar uno sin salir de la captura. Con
/// `focus` recibe el cursor. Devuelve `true` si se pulsó el botón.
pub fn picker(
    ui: &mut egui::Ui,
    pal: &crate::theme::Palette,
    catalog: &neodapus_domain::Catalog,
    key: &str,
    value: &mut Option<u64>,
    none: &str,
    focus: bool,
) -> bool {
    let list = neodapus_app::suppliers::choices(catalog, *value);
    let mut add = false;
    ui.horizontal(|ui| {
        let current = value.and_then(|id| catalog.suppliers.get(id));
        let shown = current.map_or(none.to_string(), |s| match s.active {
            true => s.name.clone(),
            false => super::supplier_label(catalog, s.id),
        });
        let r = egui::ComboBox::from_id_salt(("selector_proveedor", key)).selected_text(shown).width(230.0).show_ui(
            ui,
            |ui| {
                let r = ui.selectable_value(value, None, none);
                mark(ui.ctx(), format!("{key}.ninguno"), r.rect);
                let mut chosen = r.clicked();
                for s in &list {
                    let r = ui.selectable_value(value, Some(s.id), &s.name);
                    mark(ui.ctx(), format!("{key}.{}", s.name), r.rect);
                    chosen |= r.clicked();
                }
                super::close_after(ui, chosen)
            },
        );
        mark(ui.ctx(), key, r.response.rect);
        if focus || r.inner == Some(true) {
            r.response.request_focus();
        }
        let r = ui.button("Agregar…").on_hover_text("Capturar un proveedor nuevo y dejarlo elegido aquí");
        mark(ui.ctx(), format!("{key}.agregar"), r.rect);
        add = r.clicked();
    });
    if list.is_empty() {
        let text = "La obra no tiene proveedores activos. Agregue uno aquí o en Insumos › Proveedores.";
        ui.label(RichText::new(text).small().color(pal.text_muted));
    }
    add
}
