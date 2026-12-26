//! Vista previa de una copia entre archivos (diseño §6.4 y §6.9; bitácora D‑150). Nada
//! cambia hasta confirmar, y entonces es un solo Ctrl+Z. Qué se puede y por qué lo dice
//! [`neodapus_app::transfer`].

use std::path::PathBuf;
use std::sync::Arc;

use egui::{Align, Key, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::sources::Book;
use neodapus_app::transfer::{self, Outcome, Pick, PreviewRow, Source};
use neodapus_domain::{CapturedPrice, CurrencySet, takes_supplier};

use super::resource::{capitalized, modal};
use crate::app::NeoApp;
use crate::script::mark;
use crate::theme::Palette;

const ROW_H: f32 = 22.0;

pub struct CopyDraft {
    pub books: Vec<Arc<Book>>,
    pub picks: Vec<Pick>,
    pub rows: Vec<PreviewRow>,
    /// Renglón que se ve con detalle.
    pub active: usize,
    /// Se aceptó que las fórmulas con importe fijo se lean en otra moneda.
    pub accepted: bool,
    /// Se confirmó y se está viendo si los archivos siguen igual.
    checking: bool,
    /// Lo que hay que saber antes de volver a confirmar.
    pub note: Option<String>,
    /// Elegidos que ya son de la obra: no hay nada que copiar.
    already: usize,
    scroll: bool,
}

impl CopyDraft {
    pub fn new(app: &NeoApp, books: Vec<Arc<Book>>, picks: Vec<Pick>, already: usize) -> Self {
        let mut d = Self {
            books,
            picks,
            rows: Vec::new(),
            active: 0,
            accepted: false,
            checking: false,
            note: None,
            already,
            scroll: false,
        };
        d.refresh(app);
        d
    }

    fn sources(&self) -> Vec<Source<'_>> {
        self.books.iter().map(|b| b.source()).collect()
    }

    fn refresh(&mut self, app: &NeoApp) {
        let Some(s) = app.session.as_ref() else { return };
        self.rows = transfer::preview(s.doc(), &self.sources(), &self.picks);
        self.active = self.active.min(self.rows.len().saturating_sub(1));
    }

    fn change(&mut self, app: &NeoApp, i: usize, change: impl FnOnce(&mut Pick)) {
        // Los renglones y lo elegido van en el mismo orden, salvo lo que ya no está.
        let pick = self.rows[i].pick;
        if let Some(p) = self.picks.iter_mut().find(|p| (p.source, p.id) == (pick.source, pick.id)) {
            change(p);
        }
        self.refresh(app);
    }

    /// Cuántos se copian, a cuántos se les actualiza el precio, cuántos se conservan y
    /// cuántos no se pueden copiar.
    pub fn counts(&self) -> (usize, usize, usize, usize) {
        let (mut copy, mut update, mut keep, mut no) = (0, 0, 0, 0);
        for r in &self.rows {
            match (&r.outcome, r.acts()) {
                (Outcome::Copy, true) => copy += 1,
                (Outcome::Exists { .. }, true) => update += 1,
                (Outcome::Exists { .. }, false) => keep += 1,
                (Outcome::Refused(_), _) => no += 1,
                (Outcome::Copy, false) => {}
            }
        }
        (copy, update, keep, no)
    }

    fn needs_consent(&self) -> usize {
        self.rows.iter().filter(|r| r.needs_consent()).count()
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.copy.take() else { return };
    if app.session.is_none() {
        return;
    }
    if d.checking && !finish(app, &mut d) {
        return;
    }
    let pal = app.palette;
    let screen = ctx.content_rect().size();
    let (mut answer, mut change): (Option<bool>, Option<Change>) = (None, None);
    let target = app.session.as_ref().map(|s| s.title().to_string()).unwrap_or_default();
    let title = format!("Copiar a «{target}»");
    let esc = modal(ctx, "copiar_recursos", &title, 1000.0_f32.min(screen.x - 40.0), |ui| {
        ui.add_enabled_ui(!d.checking, |ui| {
            let height = (screen.y - 400.0).clamp(90.0, 240.0);
            table(ui, app, &mut d, height, &mut change);
            ui.separator();
            egui::ScrollArea::vertical().id_salt("copia_detalle").max_height(170.0).show(ui, |ui| {
                ui.set_min_height(120.0);
                ui.set_min_width(ui.available_width());
                detail(ui, app, &d, &mut change);
            });
            ui.separator();
            let fixed = d.needs_consent();
            if fixed > 0 {
                let what = if fixed == 1 { "la fórmula" } else { "las fórmulas" };
                let text = format!("Entiendo que {what} con importe fijo se leerá en la moneda de este archivo");
                let r = ui.checkbox(
                    &mut d.accepted,
                    text.replace("fórmulas con importe fijo se leerá", "fórmulas con importe fijo se leerán"),
                );
                mark(ui.ctx(), "copia.acepto", r.rect);
            }
            if let Some(n) = &d.note {
                let r = ui.label(RichText::new(n).color(pal.warn));
                mark(ui.ctx(), "copia.nota", r.rect);
            }
            ui.horizontal(|ui| {
                let r = ui.label(RichText::new(summary(&d)).small().color(pal.text_muted));
                mark(ui.ctx(), "copia.resumen", r.rect);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (copy, update, ..) = d.counts();
                    let ready = copy + update > 0 && (fixed == 0 || d.accepted);
                    let here = if app.in_library() { "la biblioteca" } else { "la obra" };
                    let label = match (copy, update) {
                        (0, 0) => "Copiar".to_string(),
                        (c, 0) => format!("Copiar {c} a {here}"),
                        (0, u) => format!("Actualizar {u} de {here}"),
                        (c, u) => format!("Copiar {c} a {here} y actualizar {u}"),
                    };
                    let r = ui.add_enabled(ready, egui::Button::new(RichText::new(label).strong()));
                    mark(ui.ctx(), "copia.aceptar", r.rect);
                    if r.on_hover_text("Todo junto se deshace con un Ctrl+Z (Intro)").clicked() {
                        answer = Some(true);
                    }
                    let r = ui.button("Cancelar");
                    mark(ui.ctx(), "copia.cancelar", r.rect);
                    if r.on_hover_text("Regresa sin copiar nada (Esc)").clicked() {
                        answer = Some(false);
                    }
                    let free = ui.ctx().memory(|m| m.focused().is_none()) && !egui::Popup::is_any_open(ui.ctx());
                    if ready && free && ui.input(|i| i.key_pressed(Key::Enter)) {
                        answer = Some(true);
                    }
                });
            });
        });
    });
    match change {
        Some(Change::Include(i, on)) => d.change(app, i, |p| p.include = on),
        Some(Change::Price(i, on)) => d.change(app, i, |p| p.update_price = on),
        Some(Change::Supplier(i, s)) => d.change(app, i, |p| p.supplier = s),
        None => {}
    }
    if esc || answer == Some(false) {
        return;
    }
    if answer == Some(true) {
        // Antes de copiar se ve si alguien cambió los archivos mientras se revisaba.
        d.checking = true;
        d.note = None;
        for b in &d.books {
            app.books.ask(ctx, &b.file.path);
        }
    }
    app.dialogs.copy = Some(d);
}

enum Change {
    Include(usize, bool),
    Price(usize, bool),
    Supplier(usize, Option<u64>),
}

/// Con los archivos revisados, copia. `false` si ya terminó y la ventana se cierra.
fn finish(app: &mut NeoApp, d: &mut CopyDraft) -> bool {
    let paths: Vec<PathBuf> = d.books.iter().map(|b| b.file.path.clone()).collect();
    if paths.iter().any(|p| app.books.is_reading(p)) {
        return true;
    }
    d.checking = false;
    let mut changed = Vec::new();
    for (i, p) in paths.iter().enumerate() {
        match app.books.get(p) {
            Some(b) if Arc::ptr_eq(b, &d.books[i]) => {}
            Some(b) => {
                changed.push(format!("«{}»", b.file.doc.info.name));
                d.books[i] = b.clone();
            }
            None => {
                let why = app.books.problem(p).unwrap_or("no se encuentra");
                let name = &d.books[i].file.doc.info.name;
                d.note = Some(format!("No se copió nada: «{name}» ya no se puede leer: {why}."));
                return true;
            }
        }
    }
    if !changed.is_empty() {
        d.accepted = false;
        d.refresh(app);
        d.note = Some(format!(
            "{} cambió mientras lo revisaba y no se copió nada. Esto es lo que dice ahora: revíselo otra vez.",
            changed.join(" y ")
        ));
        return true;
    }
    let Some(s) = app.session.as_ref() else { return false };
    let now = chrono::Utc::now();
    let Some(cmd) = transfer::command(s.doc(), !s.is_library(), &d.sources(), &d.picks, d.accepted, now) else {
        d.note = Some("No hay nada que copiar.".into());
        return true;
    };
    let label = cmd.label();
    match app.try_execute(cmd) {
        Ok(effect) => {
            let (.., keep, no) = d.counts();
            let mut text = format!("{label}.");
            if keep > 0 {
                text.push_str(&format!(" {keep} que ya estaba(n) se conservó tal cual."));
            }
            if no > 0 {
                text.push_str(&format!(" {no} no se pudieron copiar."));
            }
            app.log.success(format!("{text} Ctrl+Z para deshacer."));
            if let Some(search) = app.dialogs.search.take() {
                app.close_search(&search);
            }
            app.dialogs.resource.form = None;
            app.show_copied(&effect.resources);
            false
        }
        Err(e) => {
            d.note = Some(format!("No se copió nada: {}", capitalized(&e.to_string())));
            true
        }
    }
}

fn summary(d: &CopyDraft) -> String {
    if d.checking {
        return "Revisando que los archivos no hayan cambiado…".into();
    }
    let (copy, update, keep, no) = d.counts();
    let mut out = Vec::new();
    let mut say = |n: usize, one: &str, many: &str| {
        if n > 0 {
            out.push(if n == 1 { format!("1 {one}") } else { format!("{n} {many}") });
        }
    };
    say(copy, "se copia", "se copian");
    say(update, "cambia de precio", "cambian de precio");
    say(keep, "ya existe y se conserva", "ya existen y se conservan");
    say(no, "no se puede copiar", "no se pueden copiar");
    say(d.already, "ya es de aquí", "ya son de aquí");
    capitalized(&out.join(", "))
}

/// Los dos costos de un precio, cada uno en su moneda.
pub fn price_text(p: Option<&CapturedPrice>, set: &CurrencySet, app: &NeoApp) -> String {
    let Some(p) = p else { return "sin precio".into() };
    let Some(s) = app.session.as_ref() else { return String::new() };
    let r = s.doc().info.rounding;
    let show =
        |c: &neodapus_domain::Currency, m| format!("{} {}", c.format(m, r.unit_price_decimals, r.strategy), c.code);
    let national = p.national.map(|m| show(&set.national, m));
    let foreign = p.foreign.map(|m| match &set.foreign {
        Some(c) => show(c, m),
        None => m.to_string(),
    });
    national.into_iter().chain(foreign).collect::<Vec<_>>().join(" + ")
}

/// Qué pasa con un renglón, en pocas palabras.
fn outcome_text(row: &PreviewRow, pal: &Palette) -> (String, egui::Color32) {
    match (&row.outcome, row.pick.include) {
        (Outcome::Refused(why), _) => (format!("No se copia: {}", why.join("; ")), pal.error),
        (_, false) => ("No, sin marcar".into(), pal.text_muted),
        (Outcome::Copy, true) => ("Se copia".into(), pal.text),
        (Outcome::Exists { .. }, true) if row.acts() => ("Ya existe: cambia su precio".into(), pal.accent),
        (Outcome::Exists { .. }, true) => ("Ya existe: se conserva".into(), pal.text_muted),
    }
}

fn table(ui: &mut egui::Ui, app: &NeoApp, d: &mut CopyDraft, height: f32, change: &mut Option<Change>) {
    let pal = app.palette;
    let scroll = std::mem::take(&mut d.scroll);
    let step = |k: Key, by: isize, d: &mut CopyDraft| {
        if ui.ctx().memory(|m| m.focused().is_none())
            && !egui::Popup::is_any_open(ui.ctx())
            && ui.ctx().input_mut(|i| i.consume_key(egui::Modifiers::NONE, k))
        {
            d.active = d.active.saturating_add_signed(by).min(d.rows.len().saturating_sub(1));
            d.scroll = true;
        }
    };
    step(Key::ArrowDown, 1, d);
    step(Key::ArrowUp, -1, d);
    let narrow = ui.available_width() < 980.0;
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt("copia")
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .sense(Sense::click())
            .auto_shrink([false, true])
            .max_scroll_height(height);
        if scroll {
            t = t.scroll_to_row(d.active, None);
        }
        t = t
            .column(Column::exact(22.0))
            .column(Column::exact(90.0).clip(true))
            .column(Column::remainder().at_least(110.0).clip(true))
            .column(Column::exact(46.0).clip(true))
            .column(Column::exact(if narrow { 120.0 } else { 150.0 }).clip(true))
            .column(Column::exact(78.0).clip(true))
            .column(Column::exact(if narrow { 90.0 } else { 110.0 }).clip(true))
            .column(Column::exact(if narrow { 220.0 } else { 250.0 }).clip(true));
        t.header(20.0, |mut h| {
            for title in ["", "Clave", "Descripción", "Unidad", "Costo", "Fecha", "Fuente", "Qué pasa"] {
                h.col(|ui| drop(ui.label(RichText::new(title).strong().size(11.5).color(pal.text_muted))));
            }
        })
        .body(|body| {
            body.rows(ROW_H, d.rows.len(), |mut line| {
                let i = line.index();
                let row = &d.rows[i];
                line.set_selected(d.active == i);
                let source = &d.books[row.pick.source].file;
                let set = &source.doc.catalog.currencies;
                let refused = matches!(row.outcome, Outcome::Refused(_));
                let color = if refused { pal.text_muted } else { pal.text };
                let mut clicked = false;
                let mut cell = |line: &mut egui_extras::TableRow<'_, '_>, add: &mut dyn FnMut(&mut egui::Ui)| {
                    clicked |= line.col(|ui| add(ui)).1.clicked();
                };
                let text = |ui: &mut egui::Ui, s: &str| {
                    ui.add(egui::Label::new(RichText::new(s).color(color)).truncate());
                };
                cell(&mut line, &mut |ui| {
                    let mut on = row.pick.include && !refused;
                    let r = ui.add_enabled(!refused, egui::Checkbox::without_text(&mut on));
                    mark(ui.ctx(), format!("copia.marca.{}", row.code), r.rect);
                    if r.changed() {
                        *change = Some(Change::Include(i, on));
                    }
                });
                cell(&mut line, &mut |ui| text(ui, &row.code));
                cell(&mut line, &mut |ui| text(ui, &row.description));
                cell(&mut line, &mut |ui| text(ui, &row.unit));
                cell(&mut line, &mut |ui| {
                    let price = if source.has_currency {
                        price_text(row.price.as_ref(), set, app)
                    } else {
                        "sin moneda".into()
                    };
                    text(ui, &price)
                });
                let date = row.price.map(|p| p.date.format("%d/%m/%Y").to_string()).unwrap_or_default();
                cell(&mut line, &mut |ui| text(ui, &date));
                cell(&mut line, &mut |ui| text(ui, &source.doc.info.name));
                cell(&mut line, &mut |ui| {
                    let (mut what, color) = outcome_text(row, &pal);
                    if !row.notices.is_empty() && !refused {
                        let n = row.notices.len();
                        what.push_str(&format!(" · {n} aviso{}", if n == 1 { "" } else { "s" }));
                    }
                    ui.add(egui::Label::new(RichText::new(what).color(color)).truncate());
                });
                let r = line.response();
                mark(&r.ctx, format!("copia.renglon.{}", row.code), r.rect);
                if clicked || r.clicked() {
                    d.active = i;
                }
            });
        });
    });
}

/// El renglón elegido con todo lo que hay que saber de él.
fn detail(ui: &mut egui::Ui, app: &NeoApp, d: &CopyDraft, change: &mut Option<Change>) {
    let pal = app.palette;
    let Some(row) = d.rows.get(d.active) else { return };
    let i = d.active;
    let Some(doc) = app.session.as_ref().map(|s| s.doc()) else { return };
    let c = &doc.catalog;
    let source = &d.books[row.pick.source].file;
    ui.label(RichText::new(format!("{} · {} · {}", row.kind.label(), row.code, row.description)).strong());
    match &row.outcome {
        Outcome::Refused(why) => {
            for w in why {
                ui.label(RichText::new(capitalized(w)).color(pal.error));
            }
        }
        Outcome::Exists { id, cannot_update } => {
            let Some(x) = c.resources.get(*id) else { return };
            ui.label(
                "Esa clave ya existe aquí en la misma naturaleza. No se crea otra: elija qué hacer con el que hay.",
            );
            let screen = ui.ctx().content_rect().width();
            egui::Grid::new("copia_compara").num_columns(5).spacing([14.0, 3.0]).show(ui, |ui| {
                for h in ["", "Descripción", "Unidad", "Costo", "Fecha del precio"] {
                    ui.label(RichText::new(h).small().color(pal.text_muted));
                }
                ui.end_row();
                let date =
                    |p: Option<&CapturedPrice>| p.map(|p| p.date.format("%d/%m/%Y").to_string()).unwrap_or_default();
                let mut line = |who: &str, description: &str, unit: &str, price: Option<&CapturedPrice>, set| {
                    ui.label(who);
                    ui.scope(|ui| {
                        ui.set_width((screen - 620.0).clamp(160.0, 400.0));
                        ui.add(egui::Label::new(description).truncate()).on_hover_text(description);
                    });
                    ui.label(unit);
                    ui.label(RichText::new(price_text(price, set, app)).monospace());
                    ui.label(date(price));
                    ui.end_row();
                };
                line("El de aquí", &x.description, &x.unit, x.price.as_ref(), &c.currencies);
                let set = &source.doc.catalog.currencies;
                line("El de la fuente", &row.description, &row.unit, row.price.as_ref(), set);
            });
            ui.horizontal(|ui| {
                let update = row.pick.update_price && cannot_update.is_none();
                let r = ui.radio(!update, "Conservar el que ya está, sin cambios");
                mark(ui.ctx(), "copia.conservar", r.rect);
                if r.clicked() {
                    *change = Some(Change::Price(i, false));
                }
                let r = ui
                    .add_enabled(cannot_update.is_none(), egui::RadioButton::new(update, "Actualizar solo su precio"));
                mark(ui.ctx(), "copia.actualizar", r.rect);
                if r.clicked() {
                    *change = Some(Change::Price(i, true));
                }
                if let Some(why) = cannot_update {
                    ui.label(RichText::new(format!("No se puede: {why}.")).small().color(pal.text_muted));
                }
            });
        }
        Outcome::Copy => {
            if takes_supplier(row.kind) {
                ui.horizontal(|ui| {
                    let theirs = match &row.supplier {
                        Some(s) => format!("Proveedor en su archivo: «{s}». Aquí queda"),
                        None => "Sin proveedor en su archivo. Aquí queda".into(),
                    };
                    ui.label(theirs);
                    let shown = row.pick.supplier.and_then(|s| c.suppliers.get(s)).map_or("Sin proveedor", |s| &s.name);
                    let mut value = row.pick.supplier;
                    let r = egui::ComboBox::from_id_salt(("copia_proveedor", i))
                        .selected_text(shown)
                        .width(210.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut value, None, "Sin proveedor");
                            for s in neodapus_app::suppliers::choices(c, None) {
                                let r = ui.selectable_value(&mut value, Some(s.id), &s.name);
                                mark(ui.ctx(), format!("copia.proveedor.{}", s.name), r.rect);
                            }
                        });
                    mark(ui.ctx(), "copia.proveedor", r.response.rect);
                    if value != row.pick.supplier {
                        *change = Some(Change::Supplier(i, value));
                    }
                });
            }
        }
    }
    for n in &row.notices {
        let color = if n.needs_consent() { pal.error } else { pal.warn };
        ui.label(RichText::new(format!("• {}", capitalized(&n.to_string()))).color(color));
    }
}
