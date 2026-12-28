//! Campos personalizados de los catálogos (M1.2.8, sección 4): su lista en la vista Campos,
//! la ventana que los define, importar definiciones, cambiar un campo en varios recursos y lo
//! que enseña cada celda. Qué se admite lo dice [`neodapus_app::catalog_fields`].

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use egui::{Align, Layout, RichText};
use neodapus_app::catalog_fields::{
    BatchPlan, ChangePlan, assign, import, import_rows, plan_add, plan_change, removal,
};
use neodapus_app::{Command, LIBRARY_FILE_EXTENSION, PROJECT_FILE_EXTENSION, ProjectDocument, field_values};
use neodapus_calc::{CostTable, FieldOutcome, currency_warning, field_problems};
use neodapus_domain::fields::{
    MAX_FIELD_COMMENT, MAX_FIELD_DESCRIPTION, MAX_TEXT_LENGTH, clean_field_name, similar_field,
};
use neodapus_domain::{
    Catalog, FieldFormat, Resource, ResourceField, ResourceFieldKind as K, ResourceId, ResourceKind, ResourceValue,
};

use crate::app::NeoApp;
use crate::dialogs::resource::{buttons, capitalized, modal};
use crate::icons::Icon;
use crate::script::mark;
use crate::theme::Palette;
use crate::widgets::tool_button;

// ---------------------------------------------------------------- la celda

/// Lo que se ve de un campo en un recurso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldCell {
    /// No hay valor. En un calculado, con lo que falta.
    Empty(Option<String>),
    /// El valor, y lo que conviene saber de él.
    Shown(String, Option<String>),
    Error(String),
}

pub fn field_cell(doc: &ProjectDocument, costs: &CostTable, r: &Resource, id: u64) -> FieldCell {
    let c = &doc.catalog;
    let Some(f) = c.fields.get(id).filter(|f| f.applies_to(r.kind)) else { return FieldCell::Empty(None) };
    let rounding = doc.info.rounding.strategy;
    if let Some(v) = r.values.get(&id) {
        // Un texto de varios renglones se ve corrido; completo, en la ficha.
        let text = field_values::shown(f, v, rounding).replace('\n', " ");
        return FieldCell::Shown(text, value_note(f, v));
    }
    match costs.field(c, r, id) {
        Some(FieldOutcome::Value(n)) => FieldCell::Shown(field_values::shown_number(f, n, rounding), None),
        Some(FieldOutcome::Missing(what)) => FieldCell::Empty(Some(what)),
        Some(FieldOutcome::Error(e)) => FieldCell::Error(e),
        None => FieldCell::Empty(None),
    }
}

/// Un valor antiguo que no cabe, o de un campo mal definido, se conserva y se avisa.
fn value_note(f: &ResourceField, v: &ResourceValue) -> Option<String> {
    if let Some(p) = f.problems().first() {
        return Some(format!("El campo está mal definido: {p}. Este valor se conserva"));
    }
    match v {
        ResourceValue::Text(t) => {
            f.text_excess(t).map(|(n, max)| format!("Mide {n} y el campo admite {max}. Se conserva completo"))
        }
        _ => None,
    }
}

pub fn field_ui(ui: &mut egui::Ui, pal: &Palette, cell: &FieldCell, right: bool, color: egui::Color32) {
    let layout = if right { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
    ui.with_layout(layout, |ui| match cell {
        FieldCell::Empty(None) => {}
        FieldCell::Empty(Some(why)) => {
            ui.label(RichText::new("—").color(pal.text_muted)).on_hover_text(why);
        }
        FieldCell::Error(why) => {
            ui.label(RichText::new("Error").color(pal.error)).on_hover_text(why);
        }
        FieldCell::Shown(text, note) => {
            if let Some(n) = note {
                crate::icons::icon(ui, Icon::Warning, 12.0, pal.warn).on_hover_text(n);
            }
            let text = RichText::new(text).color(color);
            let text = if right { text.monospace() } else { text };
            ui.add(egui::Label::new(text).truncate().selectable(false));
        }
    });
}

/// Captura de un valor en la ficha y en el cambio de varios. `text` es lo que se escribe.
/// Contesta la respuesta de su cuadro de texto, si lo tiene.
pub fn value_edit(
    ui: &mut egui::Ui,
    f: &ResourceField,
    key: &str,
    id: egui::Id,
    text: &mut String,
    color: Option<egui::Color32>,
) -> Option<egui::Response> {
    if f.kind == K::Flag {
        let shown = if text.is_empty() { "Sin dato" } else { text.as_str() }.to_string();
        let r = egui::ComboBox::from_id_salt((id, "si_no")).selected_text(shown).width(110.0).show_ui(ui, |ui| {
            for (i, (value, label)) in [("", "Sin dato"), ("Sí", "Sí"), ("No", "No")].into_iter().enumerate() {
                let r = ui.selectable_label(text == value, label);
                mark(ui.ctx(), format!("{key}.{i}"), r.rect);
                if r.clicked() {
                    *text = value.into();
                }
            }
        });
        mark(ui.ctx(), key, r.response.rect);
        return None;
    }
    let hint = match (f.kind, &f.format) {
        (K::Date, _) => "día/mes/año".to_string(),
        (K::Number, FieldFormat::Percent) => "12.5%".into(),
        (K::Number, FieldFormat::Currency) => f.currency.clone(),
        _ => String::new(),
    };
    let long = f.kind == K::Text && f.text_length().is_none_or(|n| n > 80);
    let edit = if long { egui::TextEdit::multiline(text).desired_rows(2) } else { egui::TextEdit::singleline(text) };
    let width = if f.kind == K::Text { 400.0 } else { 160.0 };
    let mut edit = edit.id(id).hint_text(hint).desired_width(width);
    if let Some(c) = color {
        edit = edit.text_color(c);
    }
    let r = ui.add(edit);
    mark(ui.ctx(), key, r.rect);
    Some(r)
}

// ---------------------------------------------------------------- estado

/// Un campo en edición.
#[derive(Clone, Debug)]
pub struct DefinitionDialog {
    /// Con identificador 0, uno nuevo.
    pub field: ResourceField,
    /// `false` mientras no se elija dónde vale: no se supone (sección 4.8).
    scope_chosen: bool,
    length: String,
    /// Se contestó que los valores que ya están quieren decir eso.
    confirmed: bool,
    attempted: bool,
    error: Option<String>,
    /// Lo que pasaría con lo escrito, para no revisarlo en cada cuadro.
    checked: Option<(ResourceField, Result<ChangePlan, String>)>,
    /// Dónde va el cursor de la fórmula después de insertar.
    cursor: Option<usize>,
}

impl DefinitionDialog {
    fn new(field: ResourceField, scope_chosen: bool) -> Self {
        let length = field.max_length.map(|n| n.to_string()).unwrap_or_default();
        Self {
            field,
            scope_chosen,
            length,
            confirmed: false,
            attempted: false,
            error: None,
            checked: None,
            cursor: None,
        }
    }

    pub fn for_new() -> Self {
        Self::new(ResourceField::new(None, "", K::Text), false)
    }

    pub fn for_edit(f: &ResourceField) -> Self {
        Self::new(f.clone(), true)
    }

    fn is_new(&self) -> bool {
        self.field.id == 0
    }

    /// El campo como quedaría.
    fn read(&self) -> Result<ResourceField, String> {
        let mut f = self.field.clone();
        if !self.scope_chosen {
            return Err("elija dónde vale el campo".into());
        }
        if f.kind == K::Text {
            let n = self.length.trim().parse::<i64>().ok().filter(|n| (1..=MAX_TEXT_LENGTH as i64).contains(n));
            f.max_length = Some(n.ok_or(format!("la longitud es un número de 1 a {MAX_TEXT_LENGTH}"))?);
        }
        Ok(f)
    }
}

/// Una biblioteca que recibe definiciones sin estar abierta.
#[derive(Clone, Debug)]
struct Receiver {
    uid: String,
    name: String,
}

/// Importar definiciones de otro archivo.
#[derive(Clone, Debug)]
pub struct ImportDialog {
    /// El otro archivo.
    path: PathBuf,
    /// La biblioteca de `path` es la que recibe, y las definiciones son de lo abierto.
    to: Option<Receiver>,
    /// Solo estos, los que faltan en una copia. `None` = todos.
    only: Option<BTreeSet<u64>>,
    pub picked: BTreeSet<u64>,
    error: Option<String>,
}

impl ImportDialog {
    fn new(path: &Path) -> Self {
        Self { path: path.into(), to: None, only: None, picked: BTreeSet::new(), error: None }
    }

    /// Los que faltan aquí para copiar de `path`, sin nada marcado.
    pub fn missing(path: &Path, only: BTreeSet<u64>) -> Self {
        Self { only: Some(only), ..Self::new(path) }
    }

    /// Los que faltan en esa biblioteca para enviarle.
    pub fn to_library(path: &Path, uid: &str, name: &str, only: BTreeSet<u64>) -> Self {
        Self { to: Some(Receiver { uid: uid.into(), name: name.into() }), ..Self::missing(path, only) }
    }
}

/// Poner el mismo valor en varios recursos.
#[derive(Clone, Debug)]
pub struct BatchDialog {
    ids: Vec<ResourceId>,
    field: Option<u64>,
    text: String,
    /// Quitar el valor en lugar de ponerlo.
    clear: bool,
    error: Option<String>,
}

/// Ventanas de los campos de catálogo. A lo más una abierta.
#[derive(Default)]
pub struct FieldDialogs {
    pub definition: Option<DefinitionDialog>,
    pub removal: Option<u64>,
    pub import: Option<ImportDialog>,
    pub batch: Option<BatchDialog>,
}

impl FieldDialogs {
    pub fn is_open(&self) -> bool {
        self.definition.is_some() || self.removal.is_some() || self.import.is_some() || self.batch.is_some()
    }
}

// ---------------------------------------------------------------- la lista de campos

/// La parte de los catálogos en la vista Campos.
pub fn list(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(s) = app.session.as_ref() else { return };
    let doc = s.doc();
    let catalog = &doc.catalog;
    let text = "Datos propios de los recursos: se capturan en la ficha o en la lista, o se calculan con una fórmula. \
                Cada campo agrega una columna a sus catálogos. No cambian ningún costo.";
    ui.label(RichText::new(text).color(pal.text_muted));
    ui.add_space(4.0);
    let mut open = None;
    let mut remove = None;
    let mut swap = None;
    ui.horizontal(|ui| {
        let r = ui.button("Agregar campo…");
        mark(ui.ctx(), "campos.agregar", r.rect);
        if r.clicked() {
            open = Some(DefinitionDialog::for_new());
        }
        let r = ui.button("Importar definiciones…");
        mark(ui.ctx(), "campos.importar", r.rect);
        if r.on_hover_text("Trae campos de otra obra o de una biblioteca, sin sus valores").clicked() {
            app.queue.push(crate::actions::Action::ImportFieldDefinitions);
        }
    });
    ui.add_space(4.0);
    let fields = catalog.fields_in_order();
    if fields.is_empty() {
        ui.label(RichText::new("Los catálogos no tienen campos personalizados.").color(pal.text_muted));
    }
    let problems = field_problems(catalog);
    let room = (ui.available_width() - 560.0).clamp(90.0, 420.0);
    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
        if fields.is_empty() {
            return;
        }
        egui::Grid::new("campos_de_catalogo").num_columns(5).striped(true).spacing([14.0, 5.0]).show(ui, |ui| {
            for t in ["Campo", "Alcance", "Tipo", "Detalle", ""] {
                ui.strong(t);
            }
            ui.end_row();
            let n = fields.len();
            for (i, f) in fields.iter().enumerate() {
                let why: Vec<&str> = problems.iter().filter(|(id, _)| *id == f.id).map(|(_, w)| w.as_str()).collect();
                let help = [&f.description, &f.comment].into_iter().filter(|t| !t.is_empty()).cloned();
                let help = help.collect::<Vec<_>>().join("\n");
                let r = ui.add(egui::Label::new(f.title().replace(char::is_control, " ")).sense(egui::Sense::click()));
                mark(ui.ctx(), format!("campos.{}", f.name), r.rect);
                if r.double_clicked() {
                    open = Some(DefinitionDialog::for_edit(f));
                }
                if !help.is_empty() {
                    r.on_hover_text(help);
                }
                let r = ui.label(f.scope_label());
                mark(ui.ctx(), format!("campos.{}.alcance", f.name), r.rect);
                ui.label(f.kind.label());
                ui.horizontal(|ui| {
                    if !why.is_empty() {
                        let r = ui.label(RichText::new("Error").strong().color(pal.error));
                        mark(ui.ctx(), format!("campos.{}.error", f.name), r.rect);
                        r.on_hover_text(why.iter().map(|w| capitalized(w)).collect::<Vec<_>>().join("\n"));
                    }
                    // Una fórmula larga no empuja los botones fuera de la vista.
                    let text = detail(f);
                    ui.scope(|ui| {
                        ui.set_max_width(room);
                        ui.add(egui::Label::new(&text).truncate()).on_hover_text(&text);
                    });
                    if why.is_empty()
                        && f.kind == K::Formula
                        && let Some(w) = currency_warning(catalog.fields.all(), &catalog.currencies, f)
                    {
                        crate::icons::icon(ui, Icon::Warning, 12.0, pal.warn).on_hover_text(capitalized(&w));
                    }
                });
                ui.horizontal(|ui| {
                    let r = ui.small_button("Modificar…");
                    mark(ui.ctx(), format!("campos.{}.modificar", f.name), r.rect);
                    if r.clicked() {
                        open = Some(DefinitionDialog::for_edit(f));
                    }
                    let r = ui.small_button("Eliminar…");
                    mark(ui.ctx(), format!("campos.{}.eliminar", f.name), r.rect);
                    if r.clicked() {
                        remove = Some(f.id);
                    }
                    let up = tool_button(ui, &pal, Icon::Up, i > 0, "Subir");
                    mark(ui.ctx(), format!("campos.{}.subir", f.name), up.rect);
                    if up.clicked() {
                        swap = Some((i, i - 1));
                    }
                    let down = tool_button(ui, &pal, Icon::Down, i + 1 < n, "Bajar");
                    mark(ui.ctx(), format!("campos.{}.bajar", f.name), down.rect);
                    if down.clicked() {
                        swap = Some((i, i + 1));
                    }
                });
                ui.end_row();
            }
        });
    });
    let order = swap.map(|(a, b)| {
        let mut ids: Vec<ResourceField> = fields.iter().map(|f| (*f).clone()).collect();
        ids.swap(a, b);
        // Los que cambian de lugar, renumerados: dos campos pueden venir con el mismo.
        let moved = ids.into_iter().enumerate().filter(|(i, f)| f.sort_index as usize != *i);
        moved
            .map(|(i, f)| Command::SetCatalogField {
                field: Box::new(ResourceField { sort_index: i as u32, ..f }),
                confirmed: false,
            })
            .collect::<Vec<_>>()
    });
    if let Some(d) = open {
        app.dialogs.fields.definition = Some(d);
    }
    if remove.is_some() {
        app.dialogs.fields.removal = remove;
    }
    if let Some(commands) = order.filter(|c| !c.is_empty()) {
        app.execute(Command::Batch { label: "Acomodar los campos".into(), commands });
    }
}

/// Lo particular de cada tipo, en pocas palabras.
fn detail(f: &ResourceField) -> String {
    let decimals = format!("{} decimales", f.decimals);
    let format = match &f.format {
        FieldFormat::Plain => decimals,
        FieldFormat::Currency => format!("Moneda {} · {decimals}", f.currency),
        other => format!("{} · {decimals}", other.label()),
    };
    match f.kind {
        K::Text => f.max_length.map(|n| format!("Hasta {n} caracteres")).unwrap_or_default(),
        K::Number => format,
        K::Formula => format!("= {} · {format}", f.expression),
        K::Date | K::Flag => String::new(),
    }
}

// ---------------------------------------------------------------- ventanas

pub fn dialogs(app: &mut NeoApp, ctx: &egui::Context) {
    if app.session.is_none() {
        app.dialogs.fields = FieldDialogs::default();
        return;
    }
    definition(app, ctx);
    confirm_removal(app, ctx);
    importing(app, ctx);
    batch(app, ctx);
}

/// Lo que se puede escribir en una fórmula, con su descripción (sección 4.5.3).
const INSERTS: [(&str, &str); 10] = [
    ("costo_mn", "Costo nacional capturado"),
    ("costo_me", "Costo extranjero capturado"),
    ("costo_base", "Los costos convertidos a la moneda de la obra y sumados"),
    ("costo_final", "El costo base con sus fórmulas de costo"),
    ("peso", "Peso del recurso, en kg"),
    ("indice1", "Índice 1. También indice2 a indice6"),
    ("redondear(", "redondear(x, 2): a esos decimales"),
    ("abs(", "abs(x): sin signo"),
    ("min(", "min(a, b): el menor"),
    ("max(", "max(a, b): el mayor"),
];

fn definition(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.fields.definition.take() else { return };
    let pal = app.palette;
    let catalog = &app.session.as_ref().expect("verificado en dialogs").doc().catalog;
    let title = if d.is_new() { "Campo nuevo".to_string() } else { format!("Modificar «{}»", d.field.name) };
    let formula_id = egui::Id::unique("formula_de_campo");
    let mut answer = None;
    let read = d.read();
    // La revisión recorre los valores del campo: solo cuando algo cambia.
    let plan = match &read {
        Err(e) => Err(e.clone()),
        Ok(f) => match &d.checked {
            Some((was, plan)) if was == f => plan.clone(),
            _ => {
                let plan = if d.is_new() {
                    plan_add(catalog, f.clone()).map(|_| ChangePlan::default())
                } else {
                    plan_change(catalog, f.clone())
                };
                let plan = plan.map_err(|e| e.to_string());
                d.checked = Some((f.clone(), plan.clone()));
                d.confirmed = false;
                plan
            }
        },
    };
    let esc = modal(ctx, "definicion_de_campo", &title, 620.0, |ui| {
        let height = (ctx.content_rect().height() - 210.0).clamp(220.0, 520.0);
        egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
            egui::Grid::new("definicion").num_columns(2).spacing([12.0, 7.0]).min_col_width(96.0).show(ui, |ui| {
                scope_and_name(ui, &pal, catalog, &mut d);
                kind_and_format(ui, &mut d);
                if d.field.kind == K::Formula {
                    ui.label("Fórmula");
                    ui.vertical(|ui| formula(ui, &pal, catalog, &mut d, formula_id));
                    ui.end_row();
                }
                for (label, key, text, max) in [
                    ("Descripción", "descripcion", &mut d.field.description, MAX_FIELD_DESCRIPTION),
                    ("Comentario", "comentario", &mut d.field.comment, MAX_FIELD_COMMENT),
                ] {
                    ui.label(label);
                    let edit = egui::TextEdit::multiline(text).desired_rows(1).desired_width(440.0);
                    let r = ui.add(edit.hint_text("Opcional").char_limit(max));
                    mark(ui.ctx(), format!("campo.{key}"), r.rect);
                    ui.end_row();
                }
            });
        });
        ui.separator();
        let names = |ids: &[u64]| {
            let list = ids.iter().filter_map(|id| catalog.fields.get(*id)).map(|f| format!("«{}»", f.name));
            list.collect::<Vec<_>>().join(", ")
        };
        let mut waiting = false;
        match &plan {
            Err(e) if d.attempted || !d.is_new() || !d.field.name.is_empty() => {
                let r = ui.label(RichText::new(capitalized(e)).color(pal.error));
                mark(ui.ctx(), "campo.problema", r.rect);
            }
            Err(_) => {}
            Ok(p) => {
                if !p.rewritten.is_empty() {
                    let text = format!("Se corrige también la fórmula de {}.", names(&p.rewritten));
                    let r = ui.label(RichText::new(text).color(pal.text_muted));
                    mark(ui.ctx(), "campo.corrige", r.rect);
                }
                if !p.unreadable.is_empty() {
                    let text = format!("La fórmula de {} tiene un error y no se toca.", names(&p.unreadable));
                    ui.label(RichText::new(text).color(pal.warn));
                }
                if let Some(q) = &p.confirm {
                    ui.label(RichText::new(q).color(pal.warn));
                    let r = ui.checkbox(&mut d.confirmed, "Sí, así es");
                    mark(ui.ctx(), "campo.confirmar", r.rect);
                    waiting = !d.confirmed;
                }
                if let Ok(f) = &read
                    && let Some(w) = currency_warning(catalog.fields.all(), &catalog.currencies, f)
                {
                    let r = ui.label(RichText::new(capitalized(&w)).color(pal.warn));
                    mark(ui.ctx(), "campo.monedas", r.rect);
                }
            }
        }
        if let Some(e) = d.error.as_ref().filter(|_| plan.is_ok()) {
            ui.label(RichText::new(e).color(pal.error));
        }
        answer = buttons(ui, "campo", "Aceptar", !waiting);
    });
    match answer {
        None if !esc => app.dialogs.fields.definition = Some(d),
        Some(true) => {
            d.attempted = true;
            if let (Ok(f), Ok(_)) = (read, plan) {
                let (new, name) = (d.is_new(), clean_field_name(&f.name));
                let cmd = if new {
                    Command::AddCatalogField(Box::new(f))
                } else {
                    Command::SetCatalogField { field: Box::new(f), confirmed: d.confirmed }
                };
                match app.try_execute(cmd) {
                    Ok(effect) => {
                        if !effect.unchanged {
                            let what = if new { "agregado" } else { "cambiado" };
                            app.log.success(format!("Campo «{name}» {what}. Ctrl+Z para deshacer."));
                        }
                        return;
                    }
                    Err(e) => d.error = Some(capitalized(&e.to_string())),
                }
            }
            app.dialogs.fields.definition = Some(d);
        }
        _ => {}
    }
}

fn scope_and_name(ui: &mut egui::Ui, pal: &Palette, catalog: &Catalog, d: &mut DefinitionDialog) {
    ui.label("Alcance");
    let shown = if d.scope_chosen { d.field.scope_label() } else { "Elija dónde vale" };
    let r = egui::ComboBox::from_id_salt("campo_alcance").selected_text(shown).width(230.0).show_ui(ui, |ui| {
        for (i, scope) in std::iter::once(None).chain(ResourceKind::ALL.map(Some)).enumerate() {
            let label = scope.map_or("Todos los recursos", ResourceKind::catalog_label);
            let r = ui.selectable_label(d.scope_chosen && d.field.scope == scope, label);
            mark(ui.ctx(), format!("campo.alcance.{i}"), r.rect);
            if r.clicked() {
                (d.field.scope, d.scope_chosen) = (scope, true);
            }
        }
    });
    mark(ui.ctx(), "campo.alcance", r.response.rect);
    ui.end_row();
    ui.label("Nombre");
    ui.vertical(|ui| {
        let r = ui.add(egui::TextEdit::singleline(&mut d.field.name).desired_width(300.0).hint_text("p. ej. Calibre"));
        mark(ui.ctx(), "campo.nombre", r.rect);
        let clean = clean_field_name(&d.field.name);
        if clean != d.field.name && !clean.is_empty() {
            ui.label(RichText::new(format!("Se guarda «{clean}»")).small().color(pal.text_muted));
        }
        let others = catalog.fields.all().iter().filter(|f| f.id != d.field.id);
        if d.is_new()
            && clean.chars().count() > 2
            && let Some(f) = similar_field(&clean, others)
        {
            let text = format!("Ya hay uno parecido: «{}» ({})", f.name, f.scope_label());
            ui.label(RichText::new(text).small().color(pal.warn));
        }
    });
    ui.end_row();
}

fn kind_and_format(ui: &mut egui::Ui, d: &mut DefinitionDialog) {
    let f = &mut d.field;
    ui.label("Tipo");
    ui.horizontal(|ui| {
        for k in K::ALL {
            let r = ui.selectable_label(f.kind == k, k.label());
            mark(ui.ctx(), format!("campo.tipo.{}", k.key()), r.rect);
            if r.clicked() && f.kind != k {
                let was_numeric = f.kind.is_numeric();
                f.kind = k;
                if k == K::Text && d.length.trim().is_empty() {
                    d.length = neodapus_domain::fields::DEFAULT_TEXT_LENGTH.to_string();
                }
                if k.is_numeric() && !was_numeric {
                    f.decimals = 2;
                }
            }
        }
    });
    ui.end_row();
    if f.kind == K::Text {
        ui.label("Longitud");
        ui.horizontal(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut d.length).desired_width(60.0));
            mark(ui.ctx(), "campo.longitud", r.rect);
            ui.label(format!("caracteres, de 1 a {MAX_TEXT_LENGTH}"));
        });
        ui.end_row();
    }
    if !f.kind.is_numeric() {
        return;
    }
    ui.label("Formato");
    ui.horizontal(|ui| {
        if let FieldFormat::Unknown(k) = &f.format {
            let _ = ui.selectable_label(true, format!("«{k}» (no se conoce)"));
        }
        for x in FieldFormat::ALL {
            let r = ui.selectable_label(f.format == x, x.label());
            mark(ui.ctx(), format!("campo.formato.{}", x.label()), r.rect);
            if r.clicked() {
                f.format = x;
            }
        }
        if f.format == FieldFormat::Currency {
            let edit = egui::TextEdit::singleline(&mut f.currency).desired_width(48.0).char_limit(3);
            let r = ui.add(edit.hint_text("código"));
            mark(ui.ctx(), "campo.moneda", r.rect);
            if r.changed() {
                f.currency = f.currency.to_uppercase();
            }
            r.on_hover_text("Código de tres letras de la moneda, como MXN o USD. Los importes no se convierten");
        }
    });
    ui.end_row();
    ui.label("Decimales");
    let max = neodapus_domain::RoundingPolicy::MAX_DECIMALS;
    let r = ui.add(egui::DragValue::new(&mut f.decimals).range(0..=max));
    mark(ui.ctx(), "campo.decimales", r.rect);
    ui.end_row();
}

fn formula(ui: &mut egui::Ui, pal: &Palette, catalog: &Catalog, d: &mut DefinitionDialog, id: egui::Id) {
    let mut insert: Option<String> = None;
    ui.horizontal(|ui| {
        let edit = egui::TextEdit::singleline(&mut d.field.expression).id(id).desired_width(360.0);
        let r = ui.add(edit.hint_text("costo_base * [Merma] / 100").font(egui::TextStyle::Monospace));
        mark(ui.ctx(), "campo.formula", r.rect);
        let b = ui.button("Insertar…");
        mark(ui.ctx(), "campo.insertar", b.rect);
        egui::Popup::menu(&b).show(|ui| {
            ui.set_min_width(300.0);
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                let mut item = |ui: &mut egui::Ui, text: String, help: &str| {
                    let r = ui.button(RichText::new(&text).monospace());
                    mark(ui.ctx(), format!("campo.insertar.{text}"), r.rect);
                    if r.on_hover_text(help).clicked() {
                        insert = Some(text);
                        ui.close();
                    }
                };
                let scope = d.field.scope;
                for f in catalog.fields_in_order() {
                    let usable = f.id != d.field.id && f.kind == K::Number;
                    if usable && (f.scope.is_none() || f.scope == scope) {
                        let help = if f.description.is_empty() { f.scope_label() } else { &f.description };
                        item(ui, format!("[{}]", f.name), help);
                    }
                }
                ui.separator();
                for (text, help) in INSERTS {
                    item(ui, text.to_string(), help);
                }
            });
        });
    });
    if let Some(text) = insert {
        // Donde está el cursor; si no se ha usado, al final.
        let at =
            egui::TextEdit::load_state(ui.ctx(), id).and_then(|s| s.cursor.char_range()).map(|r| r.primary.index.0);
        let chars: Vec<char> = d.field.expression.chars().collect();
        let at = at.map_or(chars.len(), |i| i.min(chars.len()));
        let head: String = chars[..at].iter().collect();
        d.field.expression = format!("{head}{text}{}", chars[at..].iter().collect::<String>());
        d.cursor = Some(at + text.chars().count());
        ui.ctx().memory_mut(|m| m.request_focus(id));
    } else if let Some(at) = d.cursor.take() {
        let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(at))));
        state.store(ui.ctx(), id);
    }
    let hint = "Los datos del sistema van sin corchetes y sus campos, entre ellos. + − * / , paréntesis, redondear, \
                abs, min y max. Un campo sin moneda no cuenta al revisar las monedas.";
    ui.label(RichText::new(hint).small().color(pal.text_muted));
}

fn confirm_removal(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(id) = app.dialogs.fields.removal else { return };
    let pal = app.palette;
    let catalog = &app.session.as_ref().expect("verificado en dialogs").doc().catalog;
    let Some(name) = catalog.fields.get(id).map(|f| f.name.clone()) else {
        app.dialogs.fields.removal = None;
        return;
    };
    let plan = removal(catalog, id);
    let mut answer = None;
    let esc = modal(ctx, "eliminar_campo", &format!("Eliminar el campo «{name}»"), 460.0, |ui| match &plan {
        Err(e) => {
            let r = ui.label(RichText::new(capitalized(&e.to_string())).color(pal.warn));
            mark(ui.ctx(), "eliminar_campo.motivo", r.rect);
            ui.add_space(8.0);
            let r = ui.button("Cerrar");
            mark(ui.ctx(), "eliminar_campo.cancelar", r.rect);
            answer = r.clicked().then_some(false);
        }
        Ok(n) => {
            let text = match n {
                0 => "Ningún recurso tiene un valor en este campo.".to_string(),
                1 => "1 recurso tiene un valor en este campo. Se elimina con él.".into(),
                n => format!("{n} recursos tienen un valor en este campo. Se eliminan con él."),
            };
            let r = ui.label(text);
            mark(ui.ctx(), "eliminar_campo.cuantos", r.rect);
            ui.label(RichText::new("Ctrl+Z regresa el campo con todos sus valores.").color(pal.text_muted));
            answer = buttons(ui, "eliminar_campo", "Eliminar", true);
        }
    });
    if answer == Some(true) && app.execute(Command::RemoveCatalogField { id }).is_some() {
        app.log.success(format!("Campo «{name}» eliminado con sus valores. Ctrl+Z para deshacer."));
    }
    if answer.is_some() || esc {
        app.dialogs.fields.removal = None;
    }
}

// ---------------------------------------------------------------- importar

/// Pide el archivo del que se importan las definiciones.
pub fn ask_import(app: &mut NeoApp, ctx: &egui::Context) {
    let dialog = rfd::FileDialog::new()
        .set_title("Importar definiciones de campos")
        .add_filter("Obra o biblioteca de NEODAPUS", &[PROJECT_FILE_EXTENSION, LIBRARY_FILE_EXTENSION]);
    let Some(path) = crate::script::pick_file(dialog) else { return };
    let own = app.session.as_ref().and_then(|s| s.path());
    if own.is_some_and(|o| neodapus_app::libraries::same_file(o, &path)) {
        app.log.warn("Es el mismo archivo que tiene abierto; elija otro.");
        return;
    }
    app.books.ask(ctx, &path);
    app.dialogs.fields.import = Some(ImportDialog::new(&path));
}

fn importing(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.fields.import.take() else { return };
    let pal = app.palette;
    let book = app.books.get(&d.path).cloned();
    let problem = app.books.problem(&d.path).map(str::to_string);
    let own = &app.session.as_ref().expect("verificado en dialogs").doc().catalog;
    let mut answer = None;
    let esc = modal(ctx, "importar_campos", "Importar definiciones de campos", 640.0, |ui| {
        let file = d.path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
        let which = match &d.to {
            Some(l) => format!("De la obra a la biblioteca «{}»", l.name),
            None => format!("De {file}"),
        };
        ui.label(RichText::new(which).color(pal.text_muted));
        let Some(book) = &book else {
            match &problem {
                Some(e) => ui.label(RichText::new(format!("No se pudo leer: {e}")).color(pal.error)),
                None => ui.label("Leyendo el archivo…"),
            };
            answer = buttons(ui, "importar_campos", "Importar", false);
            return;
        };
        let other = &book.file.doc.catalog;
        let (catalog, from) = if d.to.is_some() { (other, own) } else { (own, other) };
        ui.label(match &d.to {
            Some(_) => "Crea en la biblioteca los campos que elija, sin sus valores, y la guarda. Los que ya existen no se cambian.",
            None => "Crea aquí los campos que elija, sin sus valores. Los que ya existen no se cambian.",
        });
        if from.fields.is_empty() {
            ui.label(RichText::new("Ese archivo no tiene campos en sus catálogos.").color(pal.text_muted));
        }
        let mut rows = import_rows(catalog, from, &d.picked);
        rows.retain(|r| d.only.as_ref().is_none_or(|o| o.contains(&r.field.id)));
        let height = (ctx.content_rect().height() - 280.0).clamp(120.0, 420.0);
        egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
            egui::Grid::new("definiciones").num_columns(4).striped(true).spacing([12.0, 5.0]).show(ui, |ui| {
                for r in &rows {
                    let f = &r.field;
                    let mut on = d.picked.contains(&f.id);
                    let c = ui.add_enabled(r.blocked.is_none() || on, egui::Checkbox::new(&mut on, f.title()));
                    mark(ui.ctx(), format!("importar_campos.{}", f.name), c.rect);
                    if c.changed() && !(if on { d.picked.insert(f.id) } else { d.picked.remove(&f.id) }) {
                        ctx.request_repaint();
                    }
                    ui.label(f.scope_label());
                    ui.label(f.kind.label());
                    ui.vertical(|ui| {
                        ui.label(detail(f));
                        if let Some(b) = &r.blocked {
                            ui.label(RichText::new(capitalized(b)).small().color(pal.warn));
                        }
                        if let Some(n) = &r.note {
                            ui.label(RichText::new(capitalized(n)).small().color(pal.warn));
                        }
                    });
                    ui.end_row();
                }
            });
        });
        if let Some(e) = &d.error {
            ui.label(RichText::new(e).color(pal.error));
        }
        let stuck = rows.iter().any(|r| r.blocked.is_some() && d.picked.contains(&r.field.id));
        answer = buttons(ui, "importar_campos", "Importar", !d.picked.is_empty() && !stuck);
    });
    match answer {
        None if !esc => app.dialogs.fields.import = Some(d),
        Some(true) => {
            let other = &book.as_ref().expect("el botón solo sirve con el archivo leído").file.doc.catalog;
            if d.to.is_some() {
                match import(other, own, &d.picked) {
                    Ok(cmd) => import_to_library(app, ctx, d, cmd),
                    Err(e) => {
                        d.error = Some(capitalized(&e.to_string()));
                        app.dialogs.fields.import = Some(d);
                    }
                }
                return;
            }
            let done = import(own, other, &d.picked).and_then(|cmd| {
                let label = cmd.label();
                app.try_execute(cmd).map(|_| label)
            });
            match done {
                Ok(label) => app.log.success(format!("{label}. Ctrl+Z para deshacer.")),
                Err(e) => {
                    d.error = Some(capitalized(&e.to_string()));
                    app.dialogs.fields.import = Some(d);
                }
            }
        }
        _ => {}
    }
}

/// Crea las definiciones en la biblioteca y la guarda. La obra no cambia.
fn import_to_library(app: &mut NeoApp, ctx: &egui::Context, mut d: ImportDialog, cmd: Command) {
    let Some(Receiver { uid, name }) = d.to.clone() else { return };
    let (store, path, label, ctx) = (app.libraries, d.path.clone(), cmd.label(), ctx.clone());
    app.run_task("Guardando en la biblioteca", crate::tasks::weight([path.as_path()]), move |control| {
        let done = neodapus_app::send::write(&store, &path, &uid, vec![cmd], control);
        Box::new(move |app| match done {
            Ok(()) => {
                app.log.success(format!("{label} en la biblioteca «{name}». La obra no cambió."));
                app.books.ask_library(&ctx, &path, &uid);
                app.views.reference.forget();
            }
            Err(e) => {
                d.error = Some(format!("No se importó nada: {e}"));
                app.dialogs.fields.import = Some(d);
            }
        })
    });
}

// ---------------------------------------------------------------- varios recursos

/// «Cambiar un campo…» en los recursos elegidos.
pub fn ask_batch(app: &mut NeoApp, ids: Vec<ResourceId>) {
    let Some(s) = app.session.as_ref() else { return };
    let c = &s.doc().catalog;
    if ids.is_empty() {
        app.log.info("Seleccione los recursos.");
        return;
    }
    if c.fields.all().iter().all(|f| f.kind == K::Formula) {
        app.log.info("No hay campos personalizados que capturar. Se agregan en Herramientas › Campos.");
        return;
    }
    app.dialogs.fields.batch = Some(BatchDialog { ids, field: None, text: String::new(), clear: false, error: None });
}

fn batch(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.fields.batch.take() else { return };
    let pal = app.palette;
    let catalog = &app.session.as_ref().expect("verificado en dialogs").doc().catalog;
    let kinds: BTreeSet<ResourceKind> =
        d.ids.iter().filter_map(|id| catalog.resources.get(*id)).map(|r| r.kind).collect();
    let fields: Vec<&ResourceField> = catalog
        .fields_in_order()
        .into_iter()
        .filter(|f| f.kind != K::Formula && kinds.iter().any(|k| f.applies_to(*k)))
        .collect();
    let field = d.field.and_then(|id| fields.iter().find(|f| f.id == id)).copied();
    let mut answer = None;
    let mut value: Result<Option<ResourceValue>, String> = Ok(None);
    let mut plan = BatchPlan::default();
    let title = match d.ids.len() {
        1 => "Cambiar un campo de 1 recurso".into(),
        n => format!("Cambiar un campo de {n} recursos"),
    };
    let esc = modal(ctx, "campo_en_varios", &title, 560.0, |ui| {
        ui.horizontal(|ui| {
            ui.label("Campo");
            let shown = field.map_or("Elija uno".to_string(), ResourceField::title);
            let r =
                egui::ComboBox::from_id_salt("campo_de_varios").selected_text(shown).width(240.0).show_ui(ui, |ui| {
                    for f in &fields {
                        let r = ui.selectable_label(d.field == Some(f.id), f.title());
                        mark(ui.ctx(), format!("varios.campo.{}", f.name), r.rect);
                        if r.clicked() && d.field != Some(f.id) {
                            (d.field, d.text) = (Some(f.id), String::new());
                        }
                    }
                });
            mark(ui.ctx(), "varios.campo", r.response.rect);
        });
        if let Some(f) = field {
            ui.horizontal(|ui| {
                let r = ui.radio_value(&mut d.clear, false, "Poner este valor");
                mark(ui.ctx(), "varios.poner", r.rect);
                let r = ui.radio_value(&mut d.clear, true, "Quitar el valor");
                mark(ui.ctx(), "varios.quitar", r.rect);
            });
            if !d.clear {
                value_edit(ui, f, "varios.valor", egui::Id::unique(("varios", f.id)), &mut d.text, None);
                value = match field_values::read_typed(f, &catalog.currencies, &d.text) {
                    Ok(None) => Err(String::new()),
                    v => v,
                };
            }
            match &value {
                Err(e) if !e.is_empty() => {
                    let r = ui.label(RichText::new(capitalized(e)).color(pal.error));
                    mark(ui.ctx(), "varios.problema", r.rect);
                }
                Err(_) => {}
                Ok(v) => {
                    plan = assign(catalog, &d.ids, f.id, v.clone());
                    for line in batch_lines(catalog, &plan) {
                        let r = ui.label(RichText::new(line).color(pal.text_muted));
                        mark(ui.ctx(), "varios.resumen", r.rect);
                    }
                }
            }
        }
        if let Some(e) = &d.error {
            ui.label(RichText::new(e).color(pal.error));
        }
        answer = buttons(ui, "varios", "Cambiar", !plan.items.is_empty());
    });
    match answer {
        None if !esc => app.dialogs.fields.batch = Some(d),
        Some(true) => {
            let lines = batch_lines(catalog, &plan);
            let cmd = Command::SetCatalogValues { items: plan.items, at: chrono::Utc::now() };
            match app.try_execute(cmd) {
                Ok(_) => app.log.success(format!("{} Ctrl+Z para deshacer.", lines.join(" "))),
                Err(e) => {
                    d.error = Some(capitalized(&e.to_string()));
                    app.dialogs.fields.batch = Some(d);
                }
            }
        }
        _ => {}
    }
}

/// Cuántos cambian y cuáles no, con su motivo.
fn batch_lines(catalog: &Catalog, p: &BatchPlan) -> Vec<String> {
    let count = |n: usize| if n == 1 { "1 recurso".to_string() } else { format!("{n} recursos") };
    let mut out = vec![format!("Cambia en {}.", count(p.items.len()))];
    if p.same > 0 {
        out.push(format!("{} ya lo tenía así.", capitalize_count(p.same)));
    }
    if p.elsewhere > 0 {
        out.push(format!("El campo no vale en {} de otra naturaleza.", count(p.elsewhere)));
    }
    if !p.merged.is_empty() {
        let who = p.merged.iter().take(3).filter_map(|id| catalog.resources.get(*id));
        let who: Vec<String> = who
            .map(|r| match catalog.replacement_text(r) {
                Some(t) => format!("«{}» ({t})", r.code),
                None => format!("«{}»", r.code),
            })
            .collect();
        let more = if p.merged.len() > 3 { format!(" y {} más", p.merged.len() - 3) } else { String::new() };
        out.push(format!("Se saltan los homologados, que solo se consultan: {}{more}.", who.join(", ")));
    }
    out
}

fn capitalize_count(n: usize) -> String {
    if n == 1 { "1".into() } else { n.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CF‑05a y sección 4.2: un valor que no cabe se ve completo y con su aviso.
    #[test]
    fn a_stored_value_is_shown_even_when_its_field_is_wrong() {
        let mut doc = neodapus_app::demo::demo_document();
        let c = &mut doc.catalog;
        let long =
            c.add_field(ResourceField { max_length: Some(3), ..ResourceField::new(None, "Norma", K::Text) }).unwrap();
        let bad = c.add_field(ResourceField::new(None, "Uso", K::Text)).unwrap();
        let twice = c
            .add_field(ResourceField { expression: "peso * 2".into(), ..ResourceField::new(None, "Doble", K::Formula) })
            .unwrap();
        // Como lo dejaría otro programa: aquí no se puede definir así.
        let damaged = |f: &ResourceField| ResourceField {
            max_length: if f.id == bad { Some(0) } else { f.max_length },
            ..f.clone()
        };
        c.fields = neodapus_domain::Table::from_stored(c.fields.all().iter().map(damaged).collect()).unwrap();
        let broken = c
            .add_field(ResourceField { expression: "peso * (".into(), ..ResourceField::new(None, "Roto", K::Formula) })
            .unwrap();
        let costs = CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
        let mut r = doc.catalog.resources.all()[0].clone();
        r.weight_kg = None;
        r.values.insert(long, ResourceValue::Text("ab\ncd".into()));
        r.values.insert(bad, ResourceValue::Text("tierra".into()));
        let cell = |r: &Resource, id| field_cell(&doc, &costs, r, id);
        let FieldCell::Shown(text, Some(note)) = cell(&r, long) else { panic!() };
        assert_eq!(text, "ab cd");
        assert!(note.contains("Mide 5") && note.contains("admite 3"));
        assert!(matches!(cell(&r, bad), FieldCell::Shown(t, Some(n)) if t == "tierra" && n.contains("mal definido")));
        assert_eq!(cell(&r, twice), FieldCell::Empty(Some("Falta el peso".into())));
        r.weight_kg = Some("1.5".parse().unwrap());
        assert_eq!(cell(&r, twice), FieldCell::Shown("3.00".into(), None));
        assert!(matches!(cell(&r, broken), FieldCell::Error(_)));
        r.values.clear();
        assert_eq!(cell(&r, long), FieldCell::Empty(None));
    }
}
