//! Diálogos de las listas de recursos: columnas, filtro por columna y cambio de familia
//! de varios recursos.

use egui::RichText;
use neodapus_app::filters::{FilterOp, ListFilter};
use neodapus_app::resource_list::operators;
use neodapus_app::{Command, families};
use neodapus_domain::{Catalog, MAX_COLUMN_WIDTH, MIN_RESOURCE_COLUMN, ResourceColumn, ResourceColumnSpec, ResourceId};

use super::resource::{buttons, capitalized, modal};
use crate::app::NeoApp;
use crate::icons::Icon;
use crate::script::mark;
use crate::state::ListPlace;
use crate::widgets::tool_button;

/// De qué son las condiciones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterOf {
    List(ListPlace),
    /// Los resultados del buscador.
    Search,
}

/// Filtro por columna en edición.
#[derive(Clone, Debug)]
pub struct FilterDraft {
    pub of: FilterOf,
    pub rows: Vec<ListFilter>,
    /// Basta con cumplir una condición (O).
    pub any: bool,
    pub error: Option<String>,
}

/// Columnas en edición.
#[derive(Clone, Debug)]
pub struct ColumnsDraft {
    pub place: ListPlace,
    pub columns: Vec<ResourceColumnSpec>,
    pub error: Option<String>,
}

/// Cambio de familia de varios recursos (manual, pág. 119).
#[derive(Clone, Debug)]
pub struct FamilyDraft {
    pub ids: Vec<ResourceId>,
    pub family: Option<u64>,
    pub subfamily: Option<u64>,
}

#[derive(Default)]
pub struct ListDialogs {
    pub filter: Option<FilterDraft>,
    pub columns: Option<ColumnsDraft>,
    pub family: Option<FamilyDraft>,
}

impl ListDialogs {
    pub fn is_open(&self) -> bool {
        self.filter.is_some() || self.columns.is_some() || self.family.is_some()
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    if app.session.is_none() {
        app.dialogs.lists = ListDialogs::default();
        return;
    }
    filter(app, ctx);
    columns(app, ctx);
    family(app, ctx);
}

/// Una condición, como se lee.
pub fn filter_text(catalog: &Catalog, f: &ListFilter) -> String {
    let what = format!("{} {}", f.column.name_in(catalog.fields.all()), f.op.label());
    match f.op {
        FilterOp::Between => format!("{what} {} y {}", f.value.trim(), f.second.trim()),
        op if op.needs_value() => format!("{what} «{}»", f.value.trim()),
        _ => what,
    }
}

pub fn new_filter(catalog: &Catalog, column: ResourceColumn) -> ListFilter {
    ListFilter { column, op: operators(catalog, column)[0], value: String::new(), second: String::new() }
}

fn filter(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.lists.filter.take() else { return };
    let pal = app.palette;
    let list = match d.of {
        FilterOf::List(place) => place.list(),
        FilterOf::Search => neodapus_domain::ResourceList::All,
    };
    let empty = Catalog::default();
    // Los resultados del buscador vienen de varios archivos: sin campos personalizados.
    let catalog = match (d.of, app.session.as_ref()) {
        (FilterOf::List(_), Some(s)) => &s.doc().catalog,
        _ => &empty,
    };
    let fields = catalog.fields.all();
    let (mut answer, mut clear) = (None, false);
    let esc = modal(ctx, "filtro_columnas", "Filtrar por columna", 680.0, |ui| {
        let mut remove = None;
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            egui::Grid::new("condiciones").num_columns(4).spacing([8.0, 6.0]).show(ui, |ui| {
                for (i, f) in d.rows.iter_mut().enumerate() {
                    let before = f.column;
                    let r = egui::ComboBox::from_id_salt(("columna", i))
                        .selected_text(f.column.name_in(fields))
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            for (n, c) in ResourceColumn::in_list(list, fields).into_iter().enumerate() {
                                let r = ui.selectable_value(&mut f.column, c, c.name_in(fields));
                                mark(ui.ctx(), format!("filtro.{i}.columna.{n}"), r.rect);
                            }
                        });
                    mark(ui.ctx(), format!("filtro.{i}.columna"), r.response.rect);
                    let ops = operators(catalog, f.column);
                    if f.column != before && !ops.contains(&f.op) {
                        f.op = ops[0];
                    }
                    let r = egui::ComboBox::from_id_salt(("condicion", i))
                        .selected_text(f.op.label())
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            for op in ops {
                                let r = ui.selectable_value(&mut f.op, op, op.label());
                                mark(ui.ctx(), format!("filtro.{i}.condicion.{op:?}"), r.rect);
                            }
                        });
                    mark(ui.ctx(), format!("filtro.{i}.condicion"), r.response.rect);
                    ui.horizontal(|ui| {
                        let between = f.op == FilterOp::Between;
                        if f.op.needs_value() {
                            let width = if between { 100.0 } else { 224.0 };
                            // La cuadrícula solo da el ancho de antes: el cuadro lo pide exacto (V-02).
                            let r = ui.add_sized([width, 20.0], egui::TextEdit::singleline(&mut f.value));
                            mark(ui.ctx(), format!("filtro.{i}.valor"), r.rect);
                        }
                        if between {
                            ui.label("y");
                            let r = ui.add_sized([100.0, 20.0], egui::TextEdit::singleline(&mut f.second));
                            mark(ui.ctx(), format!("filtro.{i}.segundo"), r.rect);
                        }
                    });
                    if tool_button(ui, &pal, Icon::Close, true, "Quitar esta condición").clicked() {
                        remove = Some(i);
                    }
                    ui.end_row();
                }
            });
        });
        if let Some(i) = remove {
            d.rows.remove(i);
        }
        ui.horizontal(|ui| {
            let r = ui.small_button("Agregar condición");
            mark(ui.ctx(), "filtro.agregar", r.rect);
            if r.clicked() {
                d.rows.push(new_filter(catalog, ResourceColumn::Description));
            }
            let r = ui.small_button("Quitar todas");
            mark(ui.ctx(), "filtro.quitar", r.rect);
            clear = r.clicked();
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Se ven los recursos que cumplen");
            let r = ui.radio_value(&mut d.any, false, "todas (Y)");
            mark(ui.ctx(), "filtro.todas", r.rect);
            let r = ui.radio_value(&mut d.any, true, "al menos una (O)");
            mark(ui.ctx(), "filtro.alguna", r.rect);
        });
        let hint = "Las fechas se escriben día/mes/año. Los demás filtros se cumplen además de éstas.";
        ui.label(RichText::new(hint).small().color(pal.text_muted));
        if let Some(e) = &d.error {
            ui.colored_label(pal.error, e);
        }
        answer = buttons(ui, "filtro", "Aplicar", true);
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter)) && !egui::Popup::is_any_open(ui.ctx());
        if enter {
            answer = Some(true);
        }
    });
    if clear {
        d.rows.clear();
        answer = Some(true);
    }
    if d.of == FilterOf::Search && (answer.is_some() || esc) {
        // El buscador vuelve en este mismo cuadro: la tecla no es para él.
        for k in [egui::Key::Enter, egui::Key::Escape] {
            ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
        }
    }
    if answer == Some(true) {
        let bad =
            d.rows.iter().find_map(|f| f.check(fields).err().map(|e| format!("{}: {e}", f.column.name_in(fields))));
        if bad.is_none() {
            match (d.of, &mut app.dialogs.search) {
                (FilterOf::List(place), _) => {
                    let q = &mut app.views.list(place).query;
                    (q.filters, q.any) = (d.rows, d.any);
                }
                (FilterOf::Search, Some(s)) => s.set_filters(d.rows, d.any),
                (FilterOf::Search, None) => {}
            }
            return;
        }
        d.error = bad;
        answer = None;
    }
    if answer.is_none() && !esc {
        app.dialogs.lists.filter = Some(d);
    }
}

fn columns(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.lists.columns.take() else { return };
    let pal = app.palette;
    let list = d.place.list();
    let fields = app.session.as_ref().map(|s| s.doc().catalog.fields.clone()).unwrap_or_default();
    let names = fields.all();
    let library = app.in_library();
    let (mut answer, mut fit) = (None, false);
    let title = format!("Columnas de {}", list.label());
    let esc = modal(ctx, "columnas_lista", &title, 480.0, |ui| {
        let hint = if library {
            "En una biblioteca no se guardan: valen mientras esté abierta. La clave y la descripción siempre se ven."
        } else {
            "Se guardan con la obra: quien la abra las verá igual. La clave y la descripción siempre se ven."
        };
        ui.label(RichText::new(hint).small().color(pal.text_muted));
        let n = d.columns.len();
        let mut swap = None;
        // La lista se desplaza sola: los botones de abajo siempre quedan a la vista.
        let height = (ctx.content_rect().height() - 330.0).clamp(160.0, 460.0);
        egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
            egui::Grid::new("columnas").num_columns(5).striped(true).spacing([10.0, 3.0]).show(ui, |ui| {
                for t in ["Visible", "Columna", "Ancho", "", ""] {
                    ui.strong(t);
                }
                ui.end_row();
                for (i, c) in d.columns.iter_mut().enumerate() {
                    let key = c.column.key();
                    let r = ui.add_enabled(c.column.can_hide(), egui::Checkbox::without_text(&mut c.visible));
                    mark(ui.ctx(), format!("columnas.{key}.visible"), r.rect);
                    ui.label(c.column.name_in(names));
                    if c.column == ResourceColumn::Description {
                        ui.label(RichText::new("ocupa el resto").small().color(pal.text_muted));
                    } else {
                        let mut w = c.width.unwrap_or(c.column.default_width());
                        let drag = egui::DragValue::new(&mut w).range(MIN_RESOURCE_COLUMN..=MAX_COLUMN_WIDTH);
                        let r = ui.add(drag.suffix(" pt"));
                        mark(ui.ctx(), format!("columnas.{key}.ancho"), r.rect);
                        if r.changed() {
                            c.width = Some(w);
                        }
                    }
                    let r = tool_button(ui, &pal, Icon::Up, i > 0, "Subir");
                    mark(ui.ctx(), format!("columnas.{key}.subir"), r.rect);
                    if r.clicked() {
                        swap = Some((i, i - 1));
                    }
                    let r = tool_button(ui, &pal, Icon::Down, i + 1 < n, "Bajar");
                    mark(ui.ctx(), format!("columnas.{key}.bajar"), r.rect);
                    if r.clicked() {
                        swap = Some((i, i + 1));
                    }
                    ui.end_row();
                }
            });
        });
        if let Some((a, b)) = swap {
            d.columns.swap(a, b);
        }
        ui.horizontal(|ui| {
            let r = ui.small_button("Ajustar al contenido");
            mark(ui.ctx(), "columnas.ajustar", r.rect);
            fit = r.on_hover_text("El ancho que cabe el texto más largo de cada columna").clicked();
            let r = ui.small_button("Restablecer");
            mark(ui.ctx(), "columnas.restablecer", r.rect);
            if r.on_hover_text("Las columnas, el orden y los anchos iniciales").clicked() {
                d.columns = app.session.as_ref().map_or_else(Vec::new, |s| s.doc().initial_columns(list));
            }
        });
        if let Some(e) = &d.error {
            ui.colored_label(pal.error, e);
        }
        answer = buttons(ui, "columnas", "Aceptar", true);
    });
    if fit {
        let fitted = crate::views::resource_list::fitted(app, ctx, d.place, None);
        for c in d.columns.iter_mut() {
            if let Some(f) = fitted.iter().find(|f| f.column == c.column) {
                c.width = f.width;
            }
        }
    }
    if answer == Some(true) {
        let same = app.session.as_ref().is_some_and(|s| s.doc().columns_of(list) == d.columns);
        let cmd = Command::SetResourceColumns { list, columns: d.columns.clone() };
        match if same { Ok(None) } else { app.try_execute(cmd).map(Some) } {
            Ok(done) => {
                if done.is_some() {
                    app.log.success(format!("Columnas de {} actualizadas. Ctrl+Z para deshacer.", list.label()));
                }
                return;
            }
            Err(e) => d.error = Some(capitalized(&e.to_string())),
        }
        answer = None;
    }
    if answer.is_none() && !esc {
        app.dialogs.lists.columns = Some(d);
    }
}

fn family(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.lists.family.take() else { return };
    let pal = app.palette;
    let doc = app.session.as_ref().expect("verificado en show").doc();
    let tree = &doc.catalog.families;
    let n = d.ids.len();
    let title =
        if n == 1 { "Cambiar la familia de 1 recurso".into() } else { format!("Cambiar la familia de {n} recursos") };
    let (mut answer, mut go) = (None, false);
    let esc = modal(ctx, "cambiar_familia", &title, 520.0, |ui| {
        if n == 1
            && let Some(r) = doc.catalog.resources.get(d.ids[0])
        {
            ui.add(egui::Label::new(format!("{} · {}", r.code, r.description)).truncate());
        }
        if tree.all().is_empty() {
            ui.label("La obra todavía no tiene familias.");
        } else {
            ui.columns(2, |cols| {
                let side = |ui: &mut egui::Ui, id: &str, title: &str, value: &mut Option<u64>, none: &str, of| {
                    ui.strong(title);
                    egui::ScrollArea::vertical().id_salt(id).max_height(260.0).auto_shrink([false, false]).show(
                        ui,
                        |ui| {
                            let r = ui.selectable_label(value.is_none(), none);
                            mark(ui.ctx(), format!("familia.{id}.ninguna"), r.rect);
                            if r.clicked() {
                                *value = None;
                            }
                            let list = match of {
                                Some(None) => tree.children(None),
                                Some(Some(f)) => tree.children(Some(f)),
                                None => Vec::new(),
                            };
                            for f in list {
                                let r = ui.selectable_label(*value == Some(f.id), &f.name);
                                mark(ui.ctx(), format!("familia.{id}.{}", f.name), r.rect);
                                if r.clicked() {
                                    *value = Some(f.id);
                                }
                            }
                        },
                    );
                };
                let before = d.family;
                side(&mut cols[0], "familias", "Familia", &mut d.family, "Sin familia", Some(None));
                if d.family != before {
                    d.subfamily = None;
                }
                let of = d.family.map(Some);
                side(&mut cols[1], "subfamilias", "Subfamilia", &mut d.subfamily, "Sin subfamilia", of);
            });
        }
        let r = ui.small_button("Administrar familias…");
        mark(ui.ctx(), "familia.administrar", r.rect);
        go = r.on_hover_text("Abre Familias y subfamilias, para agregar o renombrar").clicked();
        let hint = "Solo cambia la clasificación: ningún costo se mueve.";
        ui.label(RichText::new(hint).small().color(pal.text_muted));
        answer = buttons(ui, "familia", "Cambiar", !tree.all().is_empty());
    });
    if go {
        app.queue.push(crate::actions::Action::OpenView(neodapus_app::ViewId::Families));
        return;
    }
    match answer {
        Some(true) => app.assign_family(&d.ids, d.subfamily.or(d.family)),
        Some(false) => {}
        None if esc => {}
        None => app.dialogs.lists.family = Some(d),
    }
}

/// La familia que ya comparten esos recursos, para abrir el cambio con ella elegida.
pub fn common_family(app: &NeoApp, ids: &[ResourceId]) -> (Option<u64>, Option<u64>) {
    let Some(s) = app.session.as_ref() else { return (None, None) };
    let c = &s.doc().catalog;
    let mut all = ids.iter().filter_map(|id| c.resources.get(*id)).map(|r| r.family);
    let Some(first) = all.next() else { return (None, None) };
    if all.any(|f| f != first) {
        return (None, None);
    }
    match first.and_then(|id| c.families.get(id)) {
        Some(f) if f.parent.is_some() => (f.parent, Some(f.id)),
        Some(f) => (Some(f.id), None),
        None => (None, None),
    }
}

impl NeoApp {
    /// Cambia la familia de esos recursos en un solo comando.
    pub fn assign_family(&mut self, ids: &[ResourceId], family: Option<u64>) {
        let Some(s) = self.session.as_ref() else { return };
        let c = &s.doc().catalog;
        let name = if family.is_none() { "Sin familia".to_string() } else { c.families.label(family) };
        match families::assign(c, ids, family, chrono::Utc::now()) {
            Some(cmd) => {
                let n = if let Command::SetFamilies { items } = &cmd { items.len() } else { 0 };
                if self.execute(cmd).is_some() {
                    let what =
                        if n == 1 { "1 recurso ahora está".into() } else { format!("{n} recursos ahora están") };
                    self.log.success(format!("{what} en «{name}». Ctrl+Z para deshacer."));
                }
            }
            None => self.log.info(format!("Ya estaban en «{name}».")),
        }
    }
}
