//! Vista previa del pegado de recursos: qué dato es cada columna y qué le va a pasar a
//! cada renglón, antes de tocar la obra.

use egui::{Align, Layout, RichText};
use egui_extras::{Column, TableBuilder};
use neodapus_app::field_values::Ambiguity;
use neodapus_app::paste_columns::{Doubt, Start, Target};
use neodapus_app::resource_paste::{Outcome, Plan, PlanRow, Setup, date_in_words, plan};
use neodapus_app::resources::CellField;
use neodapus_domain::{CostPart, ResourceKind, ResourceList, ResourceSubkind};

use super::resource::{buttons, modal, today};
use crate::app::NeoApp;
use crate::icons::{self, Icon};
use crate::script::mark;
use crate::state::ListPlace;

const ROW_H: f32 = 20.0;
/// Rechazos que se detallan en Mensajes.
const LOGGED: usize = 20;

/// Pegado en curso, con su plan ya calculado.
pub struct PasteDraft {
    pub place: ListPlace,
    pub setup: Setup,
    pub plan: Plan,
    /// Con qué se calculó el plan; se rehace si cambia.
    done: Option<Setup>,
    only_rejected: bool,
}

impl PasteDraft {
    pub fn new(place: ListPlace, setup: Setup) -> Self {
        Self { place, setup, plan: Plan::default(), done: None, only_rejected: false }
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.paste.take() else { return };
    let Some(s) = app.session.as_ref() else { return };
    let pal = app.palette;
    let catalog = &s.doc().catalog;
    d.setup.forget_answers();
    if d.done.as_ref() != Some(&d.setup) {
        d.plan = plan(catalog, &d.setup, chrono::Utc::now(), today());
        d.done = Some(d.setup.clone());
    }
    let error = d.setup.check().err();
    let pending = d.plan.pending();
    let mut answer = None;
    let width = (ctx.content_rect().width() - 120.0).clamp(640.0, 1160.0);
    let title = format!("Pegar en {}", d.place.list().label());
    let esc = modal(ctx, "pegar_recursos", &title, width, |ui| {
        options(ui, &pal, &mut d);
        ui.separator();
        table(ui, &pal, &mut d);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if let Some(e) = &error {
                let r = ui.colored_label(pal.error, e);
                mark(ui.ctx(), "pegar.motivo", r.rect);
                return;
            }
            let p = &d.plan;
            let parts = [
                (p.created(), "nuevo", "nuevos"),
                (p.updated(), "con cambios", "con cambios"),
                (p.same(), "sin cambio", "sin cambio"),
                (p.rejected() - pending_rows(p), "rechazado", "rechazados"),
            ];
            let mut text: Vec<String> =
                parts.iter().map(|(n, one, many)| format!("{n} {}", if *n == 1 { one } else { many })).collect();
            match p.blank() {
                0 => {}
                1 => text.push("1 vacío, que guarda su lugar".into()),
                n => text.push(format!("{n} vacíos, que guardan su lugar")),
            }
            match p.skipped() {
                0 => {}
                1 => text.push("1 que no es un recurso y se salta".into()),
                n => text.push(format!("{n} que no son recursos y se saltan")),
            }
            let r = ui.label(RichText::new(text.join(" · ")).strong());
            mark(ui.ctx(), "pegar.cuenta", r.rect);
            if pending > 0 {
                let what = if pending == 1 {
                    "falta 1 valor por elegir"
                } else {
                    &format!("faltan {pending} valores por elegir")
                };
                let r = ui.colored_label(pal.warn, format!("· {what}, arriba"));
                mark(ui.ctx(), "pegar.faltan", r.rect);
            }
            if p.rejected() > 0 {
                let r = ui.checkbox(&mut d.only_rejected, "Ver solo los rechazados");
                mark(ui.ctx(), "pegar.solo_rechazados", r.rect);
            }
        });
        let n = d.plan.created() + d.plan.updated();
        let label = match d.plan.rejected() {
            0 if n == 1 => "Pegar 1 recurso".to_string(),
            0 => format!("Pegar {n} recursos"),
            out => format!("Pegar {n} de {}", n + out),
        };
        answer = buttons(ui, "pegar", &label, error.is_none() && pending == 0 && n > 0);
    });
    match answer {
        Some(true) => apply(app, d),
        Some(false) => {}
        None if esc => {}
        None => app.dialogs.paste = Some(d),
    }
}

/// Los renglones que solo esperan a que se elija cómo se lee un valor.
fn pending_rows(p: &Plan) -> usize {
    let waits = |line: usize| p.choices.iter().any(|c| c.line == line && c.answer.is_none());
    let rejected = |r: &&PlanRow| matches!(r.outcome, Outcome::Reject(_));
    if p.pending() == 0 { 0 } else { p.rows.iter().filter(rejected).filter(|r| waits(r.line)).count() }
}

/// Una pregunta de dos respuestas. Mientras hay duda ninguna está marcada, y no se puede
/// pegar hasta elegir.
fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    question: RichText,
    current: Option<T>,
    options: [(T, &str, &str); 2],
) -> Option<T> {
    ui.horizontal(|ui| {
        ui.label(question);
        let mut picked = None;
        for (value, key, text) in options {
            let r = ui.radio(current == Some(value), text);
            mark(ui.ctx(), format!("pegar.{key}"), r.rect);
            if r.clicked() {
                picked = Some(value);
            }
        }
        picked
    })
    .inner
}

/// Lo que el usuario puede corregir además de las columnas.
fn options(ui: &mut egui::Ui, pal: &crate::theme::Palette, d: &mut PasteDraft) {
    let doubt = d.setup.doubt();
    if doubt == Some(Doubt::Header) {
        let question = RichText::new(format!("El renglón {}", d.setup.heading_line())).strong().color(pal.warn);
        let options =
            [(true, "son_encabezados", "es un título y no se pega"), (false, "son_datos", "trae datos y se pega")];
        if let Some(header) = choice(ui, question, None, options) {
            d.setup.set_header(header);
        }
    } else {
        ui.horizontal(|ui| {
            let mut header = d.setup.header();
            let r = ui.checkbox(&mut header, format!("El renglón {} trae encabezados", d.setup.heading_line()));
            mark(ui.ctx(), "pegar.encabezado", r.rect);
            if r.changed() {
                d.setup.set_header(header);
            }
            if d.setup.by_position() && !d.setup.targets.is_empty() {
                let text = "Sin clave: cada renglón va al recurso que dice la columna «A qué recurso va».";
                let r = ui.label(RichText::new(text).color(pal.brand));
                mark(ui.ctx(), "pegar.posicion", r.rect);
            }
        });
    }
    if let Some((line, text)) = d.setup.second_line().filter(|_| doubt == Some(Doubt::Second)) {
        let short: String = text.chars().take(40).collect();
        let what = if short.is_empty() { "vacío".to_string() } else { format!("«{short}»") };
        let question = RichText::new(format!("El renglón {line}, {what},")).strong().color(pal.warn);
        let data = if short.is_empty() { "guarda el lugar de un recurso" } else { "es un dato y se pega" };
        let options = [(true, "sigue_encabezado", "es parte del encabezado"), (false, "ya_es_dato", data)];
        if let Some(heading) = choice(ui, question, None, options) {
            d.setup.set_second(heading);
        }
    }
    if let Some(start) = d.setup.start().filter(|_| matches!(doubt, None | Some(Doubt::Start))) {
        let asked = doubt == Some(Doubt::Start);
        let question = RichText::new("La primera columna");
        let question = if asked { question.strong().color(pal.warn) } else { question };
        let here = format!("va en «{}», la que eligió", d.setup.clicked().map_or("", |c| c.label()));
        let options = [(Start::Clicked, "desde_celda", here.as_str()), (Start::Code, "desde_clave", "es la clave")];
        if let Some(s) = choice(ui, question, (!asked).then_some(start), options) {
            d.setup.set_start(s);
        }
    }
    // Una hoja ancha sin encabezado trae muchas: se recorren, sin que crezca la ventana.
    egui::ScrollArea::vertical().id_salt("pegar_costos").max_height(118.0).auto_shrink([false, true]).show(ui, |ui| {
        for (column, why, chosen) in d.setup.unnamed().into_iter().filter(|_| doubt.is_none()) {
            let words = d.setup.words().clone();
            let name = |f| words.label(Target::Cell(f));
            ui.horizontal(|ui| {
                let missing = d.setup.columns[column] == Target::Unset;
                let question = RichText::new(format!("{why}. Es"));
                ui.label(if missing { question.strong().color(pal.warn) } else { question });
                for (part, field, key) in [
                    (CostPart::National, CellField::National, "nacional"),
                    (CostPart::Foreign, CellField::Foreign, "extranjero"),
                ] {
                    if d.setup.asks_field(column) || (part == CostPart::Foreign && words.foreign.is_none()) {
                        continue;
                    }
                    let r = ui.radio(chosen == Some(part), name(field));
                    mark(ui.ctx(), format!("pegar.moneda.{column}.{key}"), r.rect);
                    if r.clicked() {
                        d.setup.set_currency(column, part);
                    }
                }
                if let Some(t) = d.setup.offer(column) {
                    let text = format!("el campo «{}»", words.label(t));
                    let r = ui.radio(d.setup.columns[column] == t, text);
                    mark(ui.ctx(), format!("pegar.moneda.{column}.campo"), r.rect);
                    if r.clicked() {
                        d.setup.columns[column] = t;
                    }
                }
                let r = ui.radio(d.setup.columns[column] == Target::Ignore, "no se usa");
                mark(ui.ctx(), format!("pegar.moneda.{column}.no_usar"), r.rect);
                if r.clicked() {
                    d.setup.columns[column] = Target::Ignore;
                }
            });
        }
    });
    odd_rows(ui, pal, d);
    if doubt.is_none() {
        fields(ui, pal, d);
    }
    let mut notes = d.setup.notes().to_vec();
    notes.extend(d.setup.date_notes());
    if !notes.is_empty() {
        let text = notes.iter().take(3).map(|n| format!("{n}.")).collect::<Vec<_>>().join(" ");
        let more = if notes.len() > 3 { format!(" Y {} avisos más.", notes.len() - 3) } else { String::new() };
        let r = ui.add(egui::Label::new(RichText::new(text + &more).small().color(pal.warn)).wrap());
        mark(ui.ctx(), "pegar.avisos", r.rect);
        if notes.len() > 3 {
            r.on_hover_text(notes.join("\n"));
        }
    }
    let odd = d.plan.odd_codes();
    if !odd.is_empty() {
        let what = if odd.len() == 1 {
            "Una clave pudo cambiar en Excel".to_string()
        } else {
            format!("{} claves pudieron cambiar en Excel", odd.len())
        };
        let more = if odd.len() > 2 { " Las demás, en su renglón." } else { "" };
        let text = format!("{what}. {}.{more}", odd.iter().take(2).cloned().collect::<Vec<_>>().join(". "));
        let r = ui.add(egui::Label::new(RichText::new(text).strong().color(pal.warn)).wrap());
        mark(ui.ctx(), "pegar.claves_dudosas", r.rect);
        if odd.len() > 2 {
            r.on_hover_text(odd.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
        }
    }
    let lost = d.plan.losing_cost();
    if lost > 0 {
        let what = if lost == 1 { "1 recurso pierde su costo" } else { &format!("{lost} recursos pierden su costo") };
        let text = format!("{what}: su unidad pasa a ser porcentual. El costo anterior queda en su historial.");
        let r = ui.label(RichText::new(text).strong().color(pal.warn));
        mark(ui.ctx(), "pegar.pierden_costo", r.rect);
    }
    if d.setup.list == ResourceList::All && !d.setup.by_position() && (d.plan.needs_kind || d.setup.kind.is_some()) {
        ui.horizontal(|ui| {
            ui.label("Naturaleza de los renglones que no la dicen");
            let shown = d.setup.kind.map_or("Elija una", |k| k.catalog_label());
            let r = egui::ComboBox::from_id_salt("naturaleza").selected_text(shown).show_ui(ui, |ui| {
                ui.selectable_value(&mut d.setup.kind, None, "Elija una");
                for k in ResourceKind::ALL {
                    let r = ui.selectable_value(&mut d.setup.kind, Some(k), k.catalog_label());
                    mark(ui.ctx(), format!("pegar.naturaleza.{}", k.key()), r.rect);
                }
            });
            mark(ui.ctx(), "pegar.naturaleza", r.response.rect);
        });
    }
    for kind in [ResourceKind::Equipment, ResourceKind::Subcontract] {
        if !d.plan.needs_subkind.contains(&kind) && !d.setup.subkinds.contains_key(&kind) {
            continue;
        }
        ui.horizontal(|ui| {
            ui.label(format!("Subtipo de los nuevos en {}", kind.catalog_label()));
            let mut v = d.setup.subkinds.get(&kind).copied();
            let shown = v.map_or("Elija uno", ResourceSubkind::label);
            let r = egui::ComboBox::from_id_salt(("subtipo", kind.key())).selected_text(shown).show_ui(ui, |ui| {
                for s in ResourceSubkind::ALL.into_iter().filter(|s| s.kind() == kind) {
                    let r = ui.selectable_value(&mut v, Some(s), s.label());
                    mark(ui.ctx(), format!("pegar.subtipo.{}", s.key()), r.rect);
                }
            });
            mark(ui.ctx(), format!("pegar.subtipo.de.{}", kind.key()), r.response.rect);
            if let Some(v) = v {
                d.setup.subkinds.insert(kind, v);
            }
        });
    }
    if !d.plan.missing.is_empty() {
        let list = &d.plan.missing;
        let mut names = list.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
        if list.len() > 6 {
            names += &format!(" y {} más", list.len() - 6);
        }
        let text = if list.len() == 1 {
            format!("Crear la familia que no existe: {names}")
        } else {
            format!("Crear las {} familias que no existen: {names}", list.len())
        };
        ui.horizontal(|ui| {
            let r = ui.checkbox(&mut d.setup.new_families, text);
            mark(ui.ctx(), "pegar.familias", r.rect);
        });
    }
}

/// Los renglones que parecen un total, un grupo o una nota: cada uno se contesta aparte.
fn odd_rows(ui: &mut egui::Ui, pal: &crate::theme::Palette, d: &mut PasteDraft) {
    let (odd, all) = d.setup.odd_lines();
    if odd.is_empty() || d.setup.doubt().is_some() || d.setup.columns.contains(&Target::Unset) {
        return;
    }
    if odd.len() > 1 {
        let question = RichText::new(format!("{} renglones parecen totales, grupos o notas. Todos", odd.len()));
        let options = [(true, "raros_saltar", "se saltan"), (false, "raros_datos", "son datos")];
        if let Some(skip) = choice(ui, question, all, options) {
            d.setup.set_skip_odd(skip);
        }
    }
    egui::ScrollArea::vertical().id_salt("pegar_raros").max_height(96.0).auto_shrink([false, true]).show(ui, |ui| {
        for (line, text) in odd {
            let short: String = text.chars().take(40).collect();
            let what = format!("El renglón {line}, «{short}», parece un total, un grupo o una nota:");
            let answer = d.setup.odd_answer(line);
            let question = RichText::new(what);
            let question = if answer.is_none() { question.strong().color(pal.warn) } else { question };
            let (skip, keep) = (format!("raro.{line}.saltar"), format!("raro.{line}.dato"));
            let options = [
                (true, skip.as_str(), "se salta"),
                (false, keep.as_str(), "es un dato y ocupa el lugar de un recurso"),
            ];
            if let Some(skip) = choice(ui, question, answer, options) {
                d.setup.set_skip_line(line, skip);
            }
        }
    });
}

/// Lo que se pregunta de los campos personalizados: el orden sin encabezados, el «$» que no
/// dice qué moneda es y los valores que se pueden leer de dos maneras.
fn fields(ui: &mut egui::Ui, pal: &crate::theme::Palette, d: &mut PasteDraft) {
    let color = |done: bool| if done { pal.text } else { pal.warn };
    if let Some(mut done) = d.setup.order_review() {
        let text = "Sin encabezados. Revisé a dónde va cada columna en los títulos de la tabla";
        let tint = color(done);
        let r = ui.checkbox(&mut done, RichText::new(text).color(tint));
        mark(ui.ctx(), "pegar.orden", r.rect);
        if r.changed() {
            d.setup.review_order(done);
        }
    }
    let signs = d.setup.bare_signs().into_iter().map(|(i, f, yes)| (i, f.name.clone(), f.currency.clone(), yes));
    for (column, name, currency, mut yes) in signs.collect::<Vec<_>>() {
        let text = format!("El «$» de «{name}» es {currency}, la moneda del campo");
        let tint = color(yes);
        let r = ui.checkbox(&mut yes, RichText::new(text).color(tint));
        mark(ui.ctx(), format!("pegar.signo.{column}"), r.rect);
        if r.changed() {
            d.setup.accept_sign(column, yes);
        }
    }
    let choices = &d.plan.choices;
    if choices.is_empty() {
        return;
    }
    let mut chosen: Vec<(usize, usize, usize)> = Vec::new();
    // Todos los que faltan de una columna, de una vez.
    let mut columns: Vec<(usize, Ambiguity)> = choices.iter().map(|c| (c.column, c.about)).collect();
    columns.sort_by_key(|c| c.0);
    columns.dedup_by_key(|c| c.0);
    for (column, about) in columns {
        let missing = || choices.iter().filter(move |c| c.column == column && c.answer.is_none());
        let n = missing().count();
        let name = d.setup.words().label(d.setup.columns[column]);
        let (what, all) = readings(about);
        ui.horizontal(|ui| {
            let text = match n {
                0 => format!("«{name}»: ya eligió {what}"),
                1 => format!("«{name}»: falta elegir 1. {}", why(about)),
                n => format!("«{name}»: faltan elegir {n}. {} Los que faltan", why(about)),
            };
            ui.label(RichText::new(text).color(color(n == 0)));
            for (reading, label) in all.into_iter().enumerate().filter(|_| n > 1) {
                let r = ui.button(label);
                mark(ui.ctx(), format!("pegar.todos.{column}.{reading}"), r.rect);
                if r.clicked() {
                    chosen.extend(missing().map(|c| (c.column, c.line, reading)));
                }
            }
        });
    }
    let height = ui.spacing().interact_size.y;
    let area = egui::ScrollArea::vertical().id_salt("pegar_lecturas").max_height(96.0).auto_shrink([false, true]);
    area.show_rows(ui, height, choices.len(), |ui, seen| {
        for c in &choices[seen] {
            let name = d.setup.words().label(d.setup.columns[c.column]);
            ui.horizontal(|ui| {
                let text = format!("Renglón {}, «{name}», «{}» es", c.line, c.text);
                ui.label(RichText::new(text).color(color(c.answer.is_some())));
                for (reading, option) in c.options.iter().enumerate() {
                    let r = ui.radio(c.answer == Some(reading), option);
                    mark(ui.ctx(), format!("pegar.lectura.{}.{}.{reading}", c.column, c.line), r.rect);
                    if r.clicked() {
                        chosen.push((c.column, c.line, reading));
                    }
                }
            });
        }
    });
    for (column, line, reading) in chosen {
        d.setup.set_choice(column, line, reading);
    }
}

/// Qué se elige, y cómo se llaman las dos lecturas al elegirlas todas.
fn readings(about: Ambiguity) -> (&'static str, [&'static str; 2]) {
    match about {
        Ambiguity::Date => ("sus fechas", ["son día/mes", "son mes/día"]),
        Ambiguity::Percent => ("sus porcentajes", ["ya son porcentajes", "son fracciones: multiplicar por 100"]),
    }
}

fn why(about: Ambiguity) -> &'static str {
    match about {
        Ambiguity::Date => "El día y el mes se pueden confundir.",
        Ambiguity::Percent => "Sin el signo %, 0.16 puede ser 0.16% o 16%.",
    }
}

fn outcome_ui(ui: &mut egui::Ui, pal: &crate::theme::Palette, r: &PlanRow) {
    let changes = || {
        let lower = |t: &String| {
            let mut c = t.chars();
            c.next().map(|f| f.to_lowercase().chain(c).collect::<String>()).unwrap_or_default()
        };
        r.detail.iter().map(lower).collect::<Vec<_>>().join("; ")
    };
    let (icon, color, text) = match &r.outcome {
        Outcome::Create if r.detail.is_empty() => (Icon::AddRow, pal.ok, "Nuevo".to_string()),
        Outcome::Create => (Icon::AddRow, pal.ok, format!("Nuevo, con {}", changes())),
        Outcome::Update(_) => (Icon::Pencil, pal.accent, format!("Cambia {}", changes())),
        Outcome::Same => (Icon::Equal, pal.text_muted, "Sin cambio".into()),
        Outcome::Blank => (Icon::Equal, pal.text_muted, "Vacío: no cambia nada".into()),
        Outcome::Skip => (Icon::Equal, pal.text_muted, "No es un recurso: se salta".into()),
        Outcome::Reject(why) => (Icon::Close, pal.error, super::resource::capitalized(why)),
    };
    icons::icon(ui, icon, 11.0, color);
    let mut full = text;
    for n in &r.notes {
        full += &format!(" · {n}");
    }
    ui.add(egui::Label::new(RichText::new(&full).color(color)).truncate()).on_hover_text(full);
}

/// Lo que dice una celda; una fecha se enseña además con el mes en letra.
fn cell_text(t: Target, text: &str) -> String {
    let dated = matches!(t, Target::Cell(CellField::Date | CellField::PriceDate));
    match dated.then(|| date_in_words(text)).flatten() {
        Some(words) => format!("{text} = {words}"),
        None => text.to_string(),
    }
}

fn table(ui: &mut egui::Ui, pal: &crate::theme::Palette, d: &mut PasteDraft) {
    let words = d.setup.words().clone();
    let options = words.options(d.setup.list);
    let skip = d.setup.skipped();
    // El encabezado y lo que tiene arriba también se enseñan: así se ve qué no se pega.
    let mut shown: Vec<usize> = (0..skip).filter(|i| d.setup.rows[*i].1.iter().any(|c| !c.is_empty())).collect();
    shown.extend((skip..d.setup.rows.len()).filter(|i| {
        !d.only_rejected || d.plan.rows.get(i - skip).is_some_and(|r| matches!(r.outcome, Outcome::Reject(_)))
    }));
    let (rows, columns, plan) = (&d.setup.rows, &mut d.setup.columns, &d.plan);
    egui::ScrollArea::horizontal().id_salt("pegar_h").auto_shrink([false, true]).show(ui, |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt("pegar")
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .auto_shrink([false, false])
            .min_scrolled_height(280.0)
            .max_scroll_height(280.0)
            .column(Column::exact(36.0))
            .column(Column::initial(200.0).at_least(90.0).clip(true).resizable(true))
            .column(Column::initial(290.0).at_least(120.0).clip(true).resizable(true));
        for _ in 0..columns.len() {
            t = t.column(Column::initial(150.0).at_least(60.0).clip(true).resizable(true));
        }
        t.header(26.0, |mut h| {
            for title in ["#", "A qué recurso va", "Qué va a pasar"] {
                h.col(|ui| {
                    ui.label(RichText::new(title).strong().color(pal.text_muted));
                });
            }
            for (i, c) in columns.iter_mut().enumerate() {
                h.col(|ui| {
                    let color = match *c {
                        Target::Unset => pal.error,
                        Target::Ignore => pal.text_muted,
                        _ => pal.text,
                    };
                    let r = egui::ComboBox::from_id_salt(("destino", i))
                        .selected_text(RichText::new(words.label(*c)).color(color))
                        .width(ui.available_width())
                        .height(560.0)
                        .show_ui(ui, |ui| {
                            mark(ui.ctx(), format!("pegar.columna.{i}.lista"), ui.clip_rect());
                            for o in &options {
                                let r = ui.selectable_value(c, *o, words.label(*o));
                                let key = match words.field_of(*o) {
                                    Some(f) => f.name.clone(),
                                    None => o.label().to_string(),
                                };
                                mark(ui.ctx(), format!("pegar.columna.{i}.{key}"), r.rect);
                            }
                        });
                    mark(ui.ctx(), format!("pegar.columna.{i}"), r.response.rect);
                });
            }
        })
        .body(|body| {
            body.rows(ROW_H, shown.len(), |mut row| {
                let i = shown[row.index()];
                let (line, cells) = &rows[i];
                let of_plan = i.checked_sub(skip).and_then(|i| plan.rows.get(i));
                row.col(|ui| {
                    ui.label(RichText::new(line.to_string()).color(pal.text_muted));
                });
                row.col(|ui| {
                    if let Some(r) = of_plan {
                        let color = if r.outcome == Outcome::Blank { pal.text_muted } else { pal.text };
                        let label = egui::Label::new(RichText::new(&r.target).color(color)).truncate();
                        let resp = ui.add(label).on_hover_text(&r.target);
                        mark(ui.ctx(), format!("pegar.recurso.{line}"), resp.rect);
                    }
                });
                row.col(|ui| match of_plan {
                    Some(r) => outcome_ui(ui, pal, r),
                    None if i < skip => {
                        ui.label(RichText::new("Encabezado o título: este renglón no se pega").color(pal.text_muted));
                    }
                    None => {}
                });
                for (k, c) in columns.iter().enumerate() {
                    row.col(|ui| {
                        let color = if *c == Target::Ignore || i < skip { pal.text_muted } else { pal.text };
                        let text = cell_text(*c, cells.get(k).map_or("", String::as_str));
                        ui.add(egui::Label::new(RichText::new(text).color(color)).truncate());
                    });
                }
            });
        });
    });
}

fn apply(app: &mut NeoApp, d: PasteDraft) {
    let Some(cmd) = d.plan.command.clone() else { return };
    let label = cmd.label();
    let Some(effect) = app.execute(cmd) else { return };
    let mut text = format!("{label}. Ctrl+Z lo regresa completo.");
    if d.plan.same() > 0 {
        text += &format!(" {} sin cambio.", d.plan.same());
    }
    app.log.success(text);
    for (i, r) in d.plan.rows.iter().filter(|r| matches!(r.outcome, Outcome::Reject(_))).enumerate() {
        if i == LOGGED {
            app.log.warn(format!("Pegar: {} renglones más rechazados.", d.plan.rejected() - LOGGED));
            break;
        }
        if let Outcome::Reject(why) = &r.outcome {
            let what = if r.label.is_empty() { String::new() } else { format!(" «{}»", r.label) };
            app.log.warn(format!("Pegar: el renglón {}{what} no entró: {why}.", r.line));
        }
    }
    app.warn_if_hidden(&effect.resources);
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_app::resource_paste::Place;

    /// C‑04: la lista para decir qué es una columna enseña todas sus opciones a la vez, también
    /// en una pantalla de 1366 × 768. Antes las últimas quedaban fuera y no se podían elegir.
    #[test]
    fn the_list_of_a_column_shows_every_option() {
        let catalog = neodapus_app::demo::demo_document().catalog;
        let pal = crate::theme::Palette::light();
        for list in ResourceList::all() {
            for size in [egui::vec2(1366.0, 768.0), egui::vec2(1920.0, 1080.0)] {
                let place = Place { visible: &[], clicked: None, targets: Vec::new(), copied: None };
                let setup = Setup::new(&catalog, list, "Clave\tCosto EUR\nX-1\t7", place).unwrap();
                let mut d = PasteDraft::new(ListPlace::All, setup);
                let ctx = egui::Context::default();
                crate::theme::apply(&ctx, crate::theme::ThemeMode::Light);
                let mut time = 0.0;
                let mut frame = |events: Vec<egui::Event>| {
                    time += 0.1;
                    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
                    let input =
                        egui::RawInput { screen_rect: Some(screen), time: Some(time), events, ..Default::default() };
                    let mut out = ctx.run_ui(input, |ui| {
                        modal(ui.ctx(), "prueba", "Pegar", 1100.0, |ui| table(ui, &pal, &mut d));
                    });
                    out.textures_delta.clear();
                };
                (0..4).for_each(|_| frame(vec![]));
                let pos = crate::script::rect(&ctx, "pegar.columna.1").expect("se dibujó").center();
                let press = |pressed| egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                frame(vec![egui::Event::PointerMoved(pos)]);
                frame(vec![press(true)]);
                frame(vec![press(false)]);
                (0..6).for_each(|_| frame(vec![]));
                let seen = crate::script::rect(&ctx, "pegar.columna.1.lista").expect("la lista abrió");
                let seen = seen.intersect(ctx.content_rect()).expand(1.0);
                for o in Target::options(list) {
                    let r = crate::script::rect(&ctx, &format!("pegar.columna.1.{}", o.label())).expect("la opción");
                    assert!(seen.contains_rect(r), "{list:?} a {size}: «{}» queda fuera: {r} en {seen}", o.label());
                }
            }
        }
    }
}
