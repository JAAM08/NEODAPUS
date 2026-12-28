//! Compras: proveedores, cotizaciones y comparativo (diseño §7.8 y §7.9). Aquí solo se
//! escribe y se muestra; qué se admite, cómo se calcula y qué cuenta para el precio más
//! bajo lo dicen [`neodapus_app::suppliers`] y [`neodapus_app::quotes`].

pub mod apply;
pub mod comparison;
pub mod history;
pub mod lines;
pub mod quotes;
pub mod suppliers;

use egui::{Align, Key, Layout, Modifiers, RichText};
use neodapus_app::ViewId;

use crate::app::NeoApp;
use crate::dialogs::resource::enter_pressed;
use crate::script::mark;
use crate::theme::Palette;
use crate::views::budget::{Nav, nav_target};

/// Lo que se puede pedir en estas vistas, con el ratón o con el teclado.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    AddSupplier,
    EditSupplier,
    RemoveSupplier,
    /// Ver las cotizaciones del proveedor elegido.
    QuotesOfSupplier,
    /// Documentos del proveedor elegido, o de la cotización elegida.
    SupplierDocuments,
    QuoteDocuments,
    AddQuote,
    EditQuote,
    /// Capturar o corregir los renglones de la cotización elegida.
    EditLines,
    CopyQuote,
    VoidQuote,
    RemoveQuote,
    RemoveLines,
    /// Aplicar los renglones marcados, o todos los de la cotización.
    ApplyQuote,
    /// Comparar los recursos elegidos en la lista abierta o en la cotización.
    Compare,
    /// Aplicar lo elegido en el comparativo.
    ApplyChosen,
    /// Aplicar ese renglón de cotización.
    ApplyLine(u64),
    /// Ver un registro del historial de un recurso.
    Record(neodapus_domain::ResourceId, usize),
}

/// Estado de las tres vistas y de su diálogo.
#[derive(Clone, Debug, Default)]
pub struct PurchasingState {
    pub suppliers: suppliers::SuppliersState,
    pub quotes: quotes::QuotesState,
    pub comparison: comparison::ComparisonState,
    /// Proveedor que se captura. Encima de cualquier otro diálogo: si se abrió desde una
    /// ficha o una cotización, vuelve a ella.
    pub supplier: Option<suppliers::SupplierDialog>,
    pub dialog: Option<Dialog>,
    /// Cada diálogo que se abre tiene su número: sus cuadros de texto no recuerdan lo
    /// que se escribió en el anterior.
    serial: u64,
}

#[derive(Clone, Debug)]
pub enum Dialog {
    RemoveSupplier(u64),
    Quote(Box<quotes::QuoteDialog>),
    Lines(Box<lines::LinesDialog>),
    /// Anular (`true`) o eliminar una cotización.
    EndQuote {
        id: u64,
        void: bool,
        error: Option<String>,
    },
    RemoveLines {
        quote: u64,
        ids: Vec<u64>,
        error: Option<String>,
    },
    Apply(apply::ApplyDialog),
    /// Incluir en el comparativo una cotización de un proveedor inactivo.
    Include(u64),
    History(Box<history::HistoryDialog>),
}

impl PurchasingState {
    pub fn is_open(&self) -> bool {
        self.supplier.is_some() || self.dialog.is_some()
    }

    fn next_serial(&mut self) -> u64 {
        self.serial += 1;
        self.serial
    }

    /// Al cerrar la ventana: si hay algo escrito sin guardar, hace la misma pregunta que
    /// Esc y contesta `true`.
    pub fn ask_before_losing(&mut self) -> bool {
        if let Some(d) = &mut self.supplier {
            d.discarding |= d.form.is_touched();
            if d.discarding {
                return true;
            }
        }
        match &mut self.dialog {
            Some(Dialog::Quote(d)) => {
                d.discarding |= d.is_touched();
                d.discarding
            }
            Some(Dialog::Lines(d)) => {
                d.discarding |= d.is_touched();
                d.discarding
            }
            Some(Dialog::History(d)) => {
                d.discarding |= d.is_touched();
                d.discarding
            }
            _ => false,
        }
    }
}

/// Las vistas de compras.
pub fn is_view(view: Option<ViewId>) -> bool {
    matches!(view, Some(ViewId::Suppliers | ViewId::Quotes | ViewId::QuoteComparison))
}

/// Diálogos de compras. El del proveedor va solo: lo que lo abrió espera.
pub fn dialogs(app: &mut NeoApp, ctx: &egui::Context) {
    if app.session.is_none() {
        app.views.purchasing = PurchasingState::default();
        return;
    }
    if app.views.purchasing.supplier.is_some() {
        suppliers::dialog(app, ctx);
        return;
    }
    // Mientras se buscan recursos para los renglones, la captura espera.
    if app.dialogs.search.is_some() {
        return;
    }
    let Some(d) = app.views.purchasing.dialog.take() else { return };
    let back = match d {
        Dialog::RemoveSupplier(id) => suppliers::removal(app, ctx, id),
        Dialog::Quote(d) => quotes::dialog(app, ctx, d),
        Dialog::Lines(d) => lines::dialog(app, ctx, d),
        Dialog::EndQuote { id, void, error } => quotes::end_dialog(app, ctx, id, void, error),
        Dialog::RemoveLines { quote, ids, error } => quotes::remove_lines_dialog(app, ctx, quote, ids, error),
        Dialog::Apply(d) => apply::dialog(app, ctx, d),
        Dialog::Include(quote) => comparison::include_dialog(app, ctx, quote),
        Dialog::History(d) => history::dialog(app, ctx, d),
    };
    // Al aceptar una cotización nueva se abren sus renglones: eso no se pisa.
    if back.is_some() {
        app.views.purchasing.dialog = back;
    }
}

/// El nombre de un proveedor donde se ve una cotización suya, y si está inactivo.
pub fn supplier_label(catalog: &neodapus_domain::Catalog, id: u64) -> String {
    catalog.suppliers.get(id).map_or(String::new(), |s| match s.active {
        true => s.name.clone(),
        false => format!("{} (inactivo)", s.name),
    })
}

/// Hace lo que se pidió.
pub fn run(app: &mut NeoApp, ask: Ask) {
    match ask {
        Ask::AddSupplier | Ask::EditSupplier | Ask::RemoveSupplier | Ask::QuotesOfSupplier | Ask::SupplierDocuments => {
            suppliers::run(app, ask)
        }
        Ask::Compare => comparison::open(app),
        Ask::ApplyChosen => comparison::apply_chosen(app),
        Ask::ApplyLine(line) => apply::open(app, vec![line]),
        Ask::Record(id, i) => history::open(app, id, i),
        ask => quotes::run(app, ask),
    }
}

/// Teclas de las tres vistas, las mismas que en los catálogos.
pub fn shortcuts(view: Option<ViewId>) -> Vec<(Modifiers, Key, Ask)> {
    let none = Modifiers::NONE;
    match view {
        Some(ViewId::Suppliers) => vec![
            (Modifiers::SHIFT, Key::F2, Ask::EditSupplier),
            (none, Key::F2, Ask::EditSupplier),
            (none, Key::Insert, Ask::AddSupplier),
            (none, Key::Delete, Ask::RemoveSupplier),
        ],
        Some(ViewId::Quotes) => vec![
            (Modifiers::SHIFT, Key::F2, Ask::EditQuote),
            (none, Key::F2, Ask::EditLines),
            (none, Key::Insert, Ask::AddQuote),
            (none, Key::Delete, Ask::RemoveQuote),
        ],
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------- piezas de los diálogos

/// Pie de un diálogo de captura.
struct Footer<'a> {
    /// Nombre de sus marcas.
    key: &'a str,
    accept: &'a str,
    /// Por qué no se puede aceptar todavía.
    blocked: Option<&'a str>,
    touched: bool,
    /// Intro acepta desde un cuadro de texto. En una cuadrícula solo Ctrl+Intro.
    enter: bool,
}

/// Cierra una lista desplegada en cuanto se elige algo de ella: con el teclado no se cierra
/// sola. Devuelve si se eligió, para regresar el cursor a su cuadro.
fn close_after(ui: &egui::Ui, chosen: bool) -> bool {
    if chosen {
        ui.close();
    }
    chosen
}

/// Botones, Intro y Esc. Con algo escrito, Esc y Cancelar preguntan antes de perderlo.
/// `Some(true)` = aceptar, `Some(false)` = cerrar.
fn footer(ui: &mut egui::Ui, pal: &Palette, f: Footer<'_>, discarding: &mut bool) -> Option<bool> {
    let mut answer = None;
    let mut leave = false;
    let key = f.key;
    ui.add_space(6.0);
    ui.separator();
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    if *discarding {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Hay datos sin guardar. ¿Descartarlos?").color(pal.warn));
            let r = ui.button("Descartar");
            mark(ui.ctx(), format!("{key}.descartar"), r.rect);
            if r.clicked() {
                answer = Some(false);
            }
            let r = ui.button("Seguir editando");
            mark(ui.ctx(), format!("{key}.seguir"), r.rect);
            if r.clicked() {
                *discarding = false;
            }
        });
    } else {
        ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
            let button = egui::Button::new(RichText::new(f.accept).strong());
            let r = ui.add_enabled(f.blocked.is_none(), button);
            mark(ui.ctx(), format!("{key}.aceptar"), r.rect);
            let r = r.on_hover_text(if f.enter { "Intro" } else { "Ctrl+Intro" });
            if r.clicked() {
                answer = Some(true);
            }
            let r = ui.button("Cancelar");
            mark(ui.ctx(), format!("{key}.cancelar"), r.rect);
            leave |= r.on_hover_text("Esc").clicked();
            if let Some(why) = f.blocked {
                ui.add(egui::Label::new(RichText::new(why).small().color(pal.text_muted)).truncate());
            }
        });
    }
    // La tecla que cierra una lista desplegada es de la lista: Esc no pregunta además por
    // descartar. Ctrl+Intro sobre una lista cerrada acepta en lugar de abrirla.
    let open = egui::Popup::is_any_open(ui.ctx());
    let was_open = ui.data(|d| d.get_temp::<bool>(egui::Id::unique("lista_abierta"))).unwrap_or_default();
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("lista_abierta"), open));
    let (enter, esc) = ui.input(|i| (enter_pressed(&i.events), i.key_pressed(Key::Escape)));
    if was_open || (open && !enter.is_some_and(|m| m.command)) {
        return answer;
    }
    if open {
        egui::Popup::close_all(ui.ctx());
    }
    let free = ui.ctx().memory(|m| m.focused().is_none());
    if let Some(m) = enter
        && !*discarding
        && f.blocked.is_none()
        && (m.command || (f.enter && free))
    {
        answer = Some(true);
    }
    if esc && *discarding {
        *discarding = false;
    } else if esc || leave {
        if f.touched {
            *discarding = true;
        } else {
            answer = Some(false);
        }
    }
    answer
}

/// Una observación bajo su dato: por qué no se acepta, o qué conviene saber.
fn note(ui: &mut egui::Ui, color: egui::Color32, text: &str) {
    ui.label(RichText::new(crate::dialogs::resource::capitalized(text)).small().color(color));
}

/// El motivo de un error de captura.
fn reason_of(e: &neodapus_domain::DomainError) -> String {
    match e {
        neodapus_domain::DomainError::InvalidValue { reason, .. } => reason.clone(),
        e => e.to_string(),
    }
}

/// Las observaciones de un dato: las que empiezan con su nombre y dos puntos.
fn about<'a>(list: &'a [String], field: &str) -> Vec<&'a str> {
    list.iter()
        .filter_map(|p| p.strip_prefix(field).and_then(|p| p.strip_prefix(": ")).filter(|p| !p.is_empty()))
        .collect()
}

/// Las que no son de ninguno de esos datos.
fn others<'a>(list: &'a [String], fields: &[&str]) -> Vec<&'a str> {
    list.iter().map(String::as_str).filter(|p| !fields.iter().any(|f| p.starts_with(&format!("{f}: ")))).collect()
}

/// Flechas, Inicio, Fin, Re Pág y Av Pág sobre una lista de `len` renglones. Solo si la
/// vista tiene el teclado y nada más lo usa.
fn arrows(app: &NeoApp, ctx: &egui::Context, view: ViewId, len: usize, at: Option<usize>) -> Option<usize> {
    if app.focused_view != Some(view)
        || ctx.memory(|m| m.focused().is_some())
        || egui::Popup::is_any_open(ctx)
        || app.dialogs.covers_lists()
        || app.views.purchasing.is_open()
        || app.dialogs.drafts.is_some()
    {
        return None;
    }
    [
        (Key::ArrowDown, Nav::Down),
        (Key::ArrowUp, Nav::Up),
        (Key::Home, Nav::First),
        (Key::End, Nav::Last),
        (Key::PageDown, Nav::PageDown),
        (Key::PageUp, Nav::PageUp),
    ]
    .into_iter()
    .find(|(k, _)| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, *k)))
    .and_then(|(_, n)| nav_target(len, at, n))
}

/// Encabezado de una tabla. Un título que empieza con «>» va a la derecha, sobre números.
fn header(row: &mut egui_extras::TableRow<'_, '_>, pal: &Palette, titles: &[&str]) {
    for t in titles {
        row.col(|ui| {
            let text = RichText::new(t.trim_start_matches('>')).strong().size(11.5).color(pal.text_muted);
            let right = Layout::right_to_left(Align::Center);
            let layout = if t.starts_with('>') { right } else { Layout::left_to_right(Align::Center) };
            ui.with_layout(layout, |ui| ui.add(egui::Label::new(text).truncate()));
        });
    }
}

/// Texto de una celda, cortado si no cabe.
fn cell(ui: &mut egui::Ui, text: impl Into<String>, color: egui::Color32) {
    let text = text.into();
    ui.add(egui::Label::new(RichText::new(text).color(color)).truncate());
}

/// Número de una celda, a la derecha.
fn number(ui: &mut egui::Ui, text: impl Into<String>, color: egui::Color32) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.add(egui::Label::new(RichText::new(text.into()).monospace().color(color)).truncate());
    });
}

/// «3 renglones», «1 renglón».
fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_goes_with_its_field() {
        let list = ["fecha: no es válida".to_string(), "ya hay otra con ese folio".into(), "IVA: diga".into()];
        assert_eq!(about(&list, "fecha"), ["no es válida"]);
        assert_eq!(others(&list, &["fecha", "IVA"]), ["ya hay otra con ese folio"]);
    }
}
