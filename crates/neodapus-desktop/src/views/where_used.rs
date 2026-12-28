//! «Matrices donde se usa» (manual, pág. 120; diseño §6.8): debajo de la lista, dónde se usa
//! el recurso elegido. «Subir» enseña dónde se usa la matriz elegida y «Bajar» regresa.
//!
//! Hasta M1.3 no hay matrices: solo las pruebas tienen usos, y aquí se dice lo que sí hay.

use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::ViewId;
use neodapus_app::usage::{self, UseRow, UseSite};
use neodapus_domain::{Resource, ResourceId};

use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::Icon;
use crate::script::mark;
use crate::state::ListPlace;
use crate::theme::Palette;
use crate::widgets::tool_button;

const ROW_H: f32 = 22.0;
/// Con las columnas como empiezan y la descripción en su mínimo.
const MIN_WIDTH: f32 = 880.0;
const COLUMNS: [&str; 10] =
    ["Dónde", "C", "Clave", "Tipo", "Descripción", "Unidad", "Cantidad", "Rendimiento", "Total", "De"];

/// Por dónde se ha subido.
#[derive(Clone, Debug, Default)]
pub struct WhereUsedState {
    /// El recurso elegido en la lista.
    from: Option<ResourceId>,
    /// Las matrices por las que se subió; la última es la que se ve.
    pub path: Vec<ResourceId>,
    /// Renglón elegido.
    pub active: Option<UseSite>,
}

impl WhereUsedState {
    /// De quién se ven los usos.
    pub fn subject(&self) -> Option<ResourceId> {
        self.path.last().copied().or(self.from)
    }

    /// Al elegir otro recurso en la lista se empieza de nuevo.
    fn follow(&mut self, id: Option<ResourceId>) {
        if self.from != id {
            *self = Self { from: id, ..Self::default() };
        }
    }

    fn up(&mut self) {
        if let Some(UseSite::MatrixComponent { matrix }) = self.active {
            self.path.push(matrix);
            self.active = None;
        }
    }

    fn down(&mut self) {
        // Al regresar queda elegida la matriz de la que se viene.
        self.active = self.path.pop().map(|matrix| UseSite::MatrixComponent { matrix });
    }
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui, place: ListPlace) {
    let pal = app.palette;
    let st = app.views.list(place);
    let id = st.active.filter(|a| st.selection.contains(a)).or(st.selection.first().copied());
    let NeoApp { session, views, queue, .. } = app;
    let Some(s) = session.as_ref() else { return };
    let doc = s.doc();
    let st = &mut views.where_used;
    st.follow(id);
    // Una matriz que se eliminó mientras tanto ya no se puede recorrer.
    st.path.retain(|id| doc.catalog.resources.get(*id).is_some());
    let subject = st.subject().and_then(|id| doc.catalog.resources.get(id));
    let rows = subject.map(|r| usage::rows(doc, s.usage(), r.id)).unwrap_or_default();
    if !rows.iter().any(|r| Some(r.what.site) == st.active) {
        st.active = None;
    }
    ui.separator();
    let matrix =
        matches!(st.active, Some(UseSite::MatrixComponent { matrix }) if doc.catalog.resources.get(matrix).is_some());
    let mut close = false;
    egui::Sides::new().shrink_left().truncate().show(
        ui,
        |ui| {
            let r = ui.label(RichText::new(title(subject)).strong());
            mark(ui.ctx(), "usos.titulo", r.rect);
        },
        |ui| {
            let r = tool_button(ui, &pal, Icon::Close, true, "Cerrar");
            mark(ui.ctx(), "usos.cerrar", r.rect);
            close = r.clicked();
            let r = tool_button(ui, &pal, Icon::Down, !st.path.is_empty(), "Bajar: regresar al anterior");
            mark(ui.ctx(), "usos.bajar", r.rect);
            if r.clicked() {
                st.down();
            }
            let r = tool_button(ui, &pal, Icon::Up, matrix, "Subir: dónde se usa la matriz elegida");
            mark(ui.ctx(), "usos.subir", r.rect);
            if r.clicked() {
                st.up();
            }
        },
    );
    match subject {
        None => drop(ui.label(RichText::new("Seleccione un recurso de la lista.").color(pal.text_muted))),
        Some(r) if rows.is_empty() => nothing(ui, &pal, doc, r),
        Some(_) => {
            let info = &doc.info.rounding;
            let set = &doc.catalog.currencies.project;
            let cells = |r: &UseRow| {
                let quantity = r.what.quantity.map(|q| q.format(info.quantity_decimals, info.strategy));
                let amount = r.what.amount.map(|m| set.format(m, info.amount_decimals, info.strategy));
                [
                    r.place.clone(),
                    if r.compound { "+".into() } else { String::new() },
                    r.code.clone(),
                    r.kind.clone(),
                    r.description.clone(),
                    r.unit.clone(),
                    quantity.unwrap_or_default(),
                    r.what.yield_.map(|y| y.normalize().to_string()).unwrap_or_default(),
                    amount.unwrap_or_default(),
                    if r.what.historical { "Versión" } else { "Obra de trabajo" }.into(),
                ]
            };
            table(ui, &pal, &rows, st, queue, &cells);
        }
    }
    if close {
        views.usage_panel = false;
    }
}

fn title(r: Option<&Resource>) -> String {
    r.map_or("Matrices donde se usa".into(), |r| format!("Matrices donde se usa {} · {}", r.code, r.description))
}

/// Sin usos: lo dice, y dice lo que sí hay de ese recurso.
fn nothing(ui: &mut egui::Ui, pal: &Palette, doc: &neodapus_app::ProjectDocument, r: &Resource) {
    let text = match doc.catalog.replacement_text(r) {
        Some(by) => format!("Está homologado: {by}. Sus usos son ahora de ese recurso."),
        None => "Sin usos registrados. Los usos en matrices se calculan a partir de M1.3.".into(),
    };
    let l = ui.label(text);
    mark(ui.ctx(), "usos.ninguno", l.rect);
    let has = usage::also_has(doc, r.id);
    if !has.is_empty() {
        let l = ui.label(RichText::new(format!("Tiene {}.", has.join(", "))).color(pal.text_muted));
        mark(ui.ctx(), "usos.tiene", l.rect);
    }
}

/// Las cantidades van a la derecha, también su título.
fn cell(ui: &mut egui::Ui, column: usize, text: egui::WidgetText) {
    let label = egui::Label::new(text).truncate();
    if (6..9).contains(&column) {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.add(label));
    } else {
        ui.add(label);
    }
}

fn table(
    ui: &mut egui::Ui,
    pal: &Palette,
    rows: &[UseRow],
    st: &mut WhereUsedState,
    queue: &mut Vec<Action>,
    cells: &dyn Fn(&UseRow) -> [String; COLUMNS.len()],
) {
    let ctx = ui.ctx().clone();
    let area = egui::ScrollArea::horizontal().id_salt("usos").auto_shrink([false, false]);
    let out = area.show(ui, |ui| {
        // En una ventana angosta se llega a Total y De con la barra de abajo.
        ui.set_min_width(MIN_WIDTH);
        ui.style_mut().interaction.selectable_labels = false;
        TableBuilder::new(ui)
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .sense(Sense::click())
            .auto_shrink([false, true])
            .min_scrolled_height(40.0)
            .column(Column::exact(66.0).clip(true))
            .column(Column::exact(20.0))
            .column(Column::initial(100.0).at_least(60.0).resizable(true).clip(true))
            .column(Column::initial(80.0).at_least(50.0).resizable(true).clip(true))
            .column(Column::remainder().at_least(120.0).clip(true))
            .column(Column::exact(56.0).clip(true))
            .column(Column::exact(80.0).clip(true))
            .column(Column::exact(80.0).clip(true))
            .column(Column::exact(90.0).clip(true))
            .column(Column::exact(100.0).clip(true))
            .header(20.0, |mut h| {
                for (n, t) in COLUMNS.into_iter().enumerate() {
                    let t = RichText::new(t).strong().size(11.5).color(pal.text_muted);
                    let (rect, _) = h.col(|ui| cell(ui, n, t.into()));
                    mark(&ctx, format!("usos.columna.{n}"), rect);
                }
            })
            .body(|body| {
                body.rows(ROW_H, rows.len(), |mut row| {
                    let i = row.index();
                    let r = &rows[i];
                    row.set_selected(Some(r.what.site) == st.active);
                    let (mut clicked, mut double) = (false, false);
                    for (n, t) in cells(r).into_iter().enumerate() {
                        let resp = row.col(|ui| cell(ui, n, t.into())).1;
                        clicked |= resp.clicked();
                        double |= resp.double_clicked();
                    }
                    let resp = row.response();
                    mark(&resp.ctx, format!("usos.renglon.{i}"), resp.rect);
                    if clicked || resp.clicked() {
                        st.active = Some(r.what.site);
                    }
                    if double || resp.double_clicked() {
                        queue.push(match r.what.site {
                            UseSite::MatrixComponent { matrix } => Action::SelectResource(matrix),
                            UseSite::ConceptMatrix { node } => Action::SelectNode(node),
                            UseSite::Version { .. } => Action::OpenView(ViewId::BudgetVersions),
                        });
                    }
                });
            });
    });
    mark(&ctx, "usos.tabla", out.inner_rect);
}
