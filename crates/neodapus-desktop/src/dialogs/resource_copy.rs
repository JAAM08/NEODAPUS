//! Vista previa de una copia entre archivos (diseño §6.4 y §6.9; bitácora D‑150). Nada
//! cambia hasta confirmar, y entonces es un solo Ctrl+Z. Qué se puede y por qué lo dice
//! [`neodapus_app::transfer`].

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use egui::{Align, Key, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::Command;
use neodapus_app::carry::{self, Carry, DocumentTotals};
use neodapus_app::sources::Book;
use neodapus_app::transfer::{self, Import, Lost, MissingPart, Outcome, Pick, PreviewRow, Source};
use neodapus_domain::{CapturedPrice, Catalog, CostPart, CurrencySet, ResourceId, takes_supplier};

use super::carry::Asked;
use super::resource::{capitalized, modal};
use crate::app::NeoApp;
use crate::script::mark;
use crate::theme::Palette;
use crate::views::catalog_fields::ImportDialog;

const ROW_H: f32 = 22.0;

pub struct CopyDraft {
    pub books: Vec<Arc<Book>>,
    pub picks: Vec<Pick>,
    pub rows: Vec<PreviewRow>,
    /// Renglón que se ve con detalle.
    pub active: usize,
    /// En cuáles se aceptó que su fórmula con importe fijo se lea en otra moneda. Si después
    /// se marca otro, se vuelve a preguntar.
    pub accepted: BTreeSet<(usize, ResourceId)>,
    /// Qué se lleva de cada archivo además de la ficha. Empieza sin nada elegido.
    carry: Vec<Carry>,
    /// Se ven los campos en lugar del renglón elegido.
    show_fields: bool,
    /// La copia confirmada: falta leer y comprobar sus documentos.
    import: Option<Box<Import>>,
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
            carry: vec![Carry::default(); books.len()],
            show_fields: false,
            import: None,
            books,
            picks,
            rows: Vec::new(),
            active: 0,
            accepted: BTreeSet::new(),
            checking: false,
            note: None,
            already,
            scroll: false,
        };
        d.refresh(app);
        d
    }

    fn sources(&self) -> Vec<Source<'_>> {
        self.books.iter().zip(&self.carry).map(|(b, carry)| Source { carry, ..b.source() }).collect()
    }

    /// Lo que se eligió de los documentos y de los campos.
    fn asked(&mut self, app: &mut NeoApp, a: Asked) {
        match a {
            Asked::Documents(on) => self.carry.iter_mut().for_each(|c| c.documents = on),
            Asked::ShowFields(on) => self.show_fields = on,
            Asked::Choose { source, field, kind, to } => self.carry[source].choose(field, kind, to),
            Asked::Import(source) => {
                let Some(s) = app.session.as_ref() else { return };
                let reports = carry::field_report(&s.doc().catalog, &self.sources(), &self.rows);
                let missing = carry::missing_definitions(&reports, source);
                app.dialogs.fields.import = Some(ImportDialog::missing(&self.books[source].file.path, missing));
            }
        }
        self.note = None;
        self.refresh(app);
    }

    /// Los documentos marcados no caben en el archivo que recibe.
    fn too_big(&self, here: &Catalog) -> bool {
        self.carry.iter().any(|c| c.documents) && DocumentTotals::of(here, &self.rows).too_big().is_some()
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

    /// Los que llevan una fórmula con importe fijo a otra moneda.
    fn needs_consent(&self) -> BTreeSet<(usize, ResourceId)> {
        self.rows.iter().filter(|r| r.needs_consent()).map(|r| (r.pick.source, r.pick.id)).collect()
    }

    fn is_accepted(&self) -> bool {
        self.needs_consent().is_subset(&self.accepted)
    }

    /// En cuántos falta elegir qué pasa con la parte del costo que el origen no trae.
    pub fn unanswered(&self) -> usize {
        self.rows.iter().filter(|r| r.needs_answer()).count()
    }

    fn waiting(&self, app: &NeoApp) -> Vec<Waiting> {
        let Some(set) = app.session.as_ref().map(|s| &s.doc().catalog.currencies) else { return Vec::new() };
        let rows = self.rows.iter().filter(|r| r.needs_answer());
        rows.filter_map(|r| Some(Waiting::new(app, set, &r.code, r.lost.as_ref()?))).collect()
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
    let mut asked = None;
    let target = app.session.as_ref().map(|s| s.title().to_string()).unwrap_or_default();
    let title = format!("Copiar a «{target}»");
    let esc = modal(ctx, "copiar_recursos", &title, 1000.0_f32.min(screen.x - 40.0), |ui| {
        ui.add_enabled_ui(!d.checking, |ui| {
            let waiting = d.waiting(app);
            // La pregunta para todos ocupa dos renglones.
            let here = &app.session.as_ref().expect("verificado").doc().catalog;
            let reports = carry::field_report(here, &d.sources(), &d.rows);
            let totals = DocumentTotals::of(here, &d.rows);
            let too_big = d.too_big(here);
            let carried = totals.count > 0 || !reports.is_empty();
            d.show_fields &= !reports.is_empty();
            let less = [!waiting.is_empty(), carried, too_big].into_iter().filter(|x| *x).count() as f32 * 24.0;
            let height = (screen.y - 440.0 - less).clamp(80.0, 240.0);
            table(ui, app, &mut d, height, &mut change);
            ui.separator();
            detail_area(ui, "copia_detalle", (screen.y - 390.0).clamp(170.0, 230.0), 120.0, |ui| {
                if d.show_fields {
                    let names: Vec<&str> = d.books.iter().map(|b| b.file.doc.info.name.as_str()).collect();
                    asked = super::carry::fields(ui, &pal, "copia", here, &names, &reports);
                } else {
                    detail(ui, app, &d, &mut change);
                }
            });
            ui.separator();
            let marked = d.carry.iter().any(|c| c.documents);
            let line = super::carry::line(ui, &pal, "copia", Some((totals, marked)), &reports, d.show_fields);
            asked = line.or(asked);
            let fixed = d.needs_consent();
            let codes: Vec<&str> = d.rows.iter().filter(|r| r.needs_consent()).map(|r| r.code.as_str()).collect();
            consent(ui, "copia.acepto", &fixed, &mut d.accepted, &codes, "este archivo");
            if let Some(answer) = answer_all(ui, &pal, "copia", &waiting) {
                change = Some(Change::MissingForAll(answer));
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
                    let ready = copy + update > 0 && d.is_accepted() && d.unanswered() == 0 && !too_big;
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
    if let Some(a) = asked {
        d.asked(app, a);
    }
    match change {
        Some(Change::Include(i, on)) => d.change(app, i, |p| p.include = on),
        Some(Change::Price(i, on)) => d.change(app, i, |p| p.update_price = on),
        Some(Change::Supplier(i, s)) => d.change(app, i, |p| p.supplier = s),
        Some(Change::Missing(i, m)) => d.change(app, i, |p| p.missing = Some(m)),
        Some(Change::MissingForAll(m)) => {
            let waiting: Vec<usize> = (0..d.rows.len()).filter(|i| d.rows[*i].needs_answer()).collect();
            waiting.into_iter().for_each(|i| d.change(app, i, |p| p.missing = Some(m)));
        }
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
    let import = d.import.take();
    app.dialogs.copy = Some(d);
    if let Some(import) = import {
        read_documents(app, import);
    }
}

/// Rehace la vista previa: el archivo que recibe ganó campos.
pub fn again(app: &mut NeoApp) {
    if let Some(mut d) = app.dialogs.copy.take() {
        d.refresh(app);
        app.dialogs.copy = Some(d);
    }
}

/// Lee completos los documentos que se traen y, si todos están bien, copia. Con uno que no se
/// puede leer o está alterado no se copia nada.
fn read_documents(app: &mut NeoApp, mut import: Box<Import>) {
    app.run_task("Copiando los documentos", import.document_bytes(), move |control| {
        let read = import.prepare(control);
        let canceled = control.is_canceled();
        Box::new(move |app| {
            let Some(mut d) = app.dialogs.copy.take() else { return };
            let open = match read {
                Ok(()) => execute(app, &mut d, Command::ImportResources(import)),
                Err(_) if canceled => {
                    d.note = Some("Se canceló: no se copió nada.".into());
                    true
                }
                Err(why) => {
                    let what = "Desmarque «Traer sus documentos» para copiar sin ellos";
                    d.note = Some(format!("No se copió nada: {why}. {what}."));
                    true
                }
            };
            if open {
                app.dialogs.copy = Some(d);
            }
        })
    });
}

enum Change {
    Include(usize, bool),
    Price(usize, bool),
    Supplier(usize, Option<u64>),
    Missing(usize, MissingPart),
    /// Para todos los que faltan por contestar.
    MissingForAll(MissingPart),
}

/// Con los archivos revisados, copia. `false` si ya terminó y la ventana se cierra.
fn finish(app: &mut NeoApp, d: &mut CopyDraft) -> bool {
    let paths: Vec<PathBuf> = d.books.iter().map(|b| b.file.path.clone()).collect();
    if paths.iter().any(|p| app.books.is_reading(p)) {
        return true;
    }
    d.checking = false;
    let (mut changed, before) = (Vec::new(), d.picks.len());
    for (i, p) in paths.iter().enumerate() {
        match app.books.get(p) {
            Some(b) if Arc::ptr_eq(b, &d.books[i]) => {}
            Some(b) => {
                changed.push(format!("«{}»", b.file.doc.info.name));
                // Un recurso que ya no es el mismo no se copia porque tenga el mismo número.
                d.picks.retain(|p| p.source != i || d.books[i].is_same(p.id, b));
                if let Some(s) = app.session.as_ref() {
                    let here = &s.doc().catalog;
                    let (old, new) = (&d.books[i].file.doc.catalog, &b.file.doc.catalog);
                    d.carry[i].keep_same((old, here), (new, here));
                }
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
        d.accepted.clear();
        d.picks.iter_mut().for_each(|p| p.missing = None);
        d.refresh(app);
        let gone = match before - d.picks.len() {
            0 => String::new(),
            1 => " Se quitó 1 recurso que ya no está o que ahora es otro.".into(),
            n => format!(" Se quitaron {n} recursos que ya no están o que ahora son otros."),
        };
        d.note = Some(format!(
            "{} cambió mientras lo revisaba y no se copió nada.{gone} Esto es lo que dice ahora: revíselo otra vez.",
            changed.join(" y ")
        ));
        return true;
    }
    let Some(s) = app.session.as_ref() else { return false };
    let now = chrono::Utc::now();
    let Some(cmd) = transfer::command(s.doc(), !s.is_library(), &d.sources(), &d.picks, d.is_accepted(), now) else {
        d.note = Some("No hay nada que copiar.".into());
        return true;
    };
    match cmd {
        Command::ImportResources(i) if !i.documents_ready => {
            d.import = Some(i);
            true
        }
        cmd => execute(app, d, cmd),
    }
}

/// Copia. `false` si terminó y la ventana se cierra.
fn execute(app: &mut NeoApp, d: &mut CopyDraft, cmd: Command) -> bool {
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

/// El detalle del renglón elegido. Si no cabe, la barra se ve siempre: lo de abajo puede ser
/// una pregunta.
pub fn detail_area(ui: &mut egui::Ui, id: &str, height: f32, min: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        let shown = egui::ScrollArea::vertical().id_salt(id).max_height(height).show(ui, |ui| {
            ui.set_min_height(min);
            ui.set_min_width(ui.available_width());
            add(ui);
        });
        mark(ui.ctx(), id, shown.inner_rect);
    });
}

/// La casilla para aceptar las fórmulas con importe fijo de `fixed`, si hay.
pub fn consent<K: Ord + Clone>(
    ui: &mut egui::Ui,
    key: &str,
    fixed: &BTreeSet<K>,
    accepted: &mut BTreeSet<K>,
    codes: &[&str],
    to: &str,
) {
    if fixed.is_empty() {
        return;
    }
    let few: Vec<String> = codes.iter().take(6).map(|c| format!("«{c}»")).collect();
    let more = codes.len().checked_sub(few.len()).filter(|n| *n > 0).map(|n| format!(" y {n} más"));
    let which = format!("{}{}", few.join(", "), more.unwrap_or_default());
    let text = match fixed.len() {
        1 => format!("Entiendo que la fórmula con importe fijo de {which} se leerá en la moneda de {to}"),
        _ => format!("Entiendo que las fórmulas con importe fijo de {which} se leerán en la moneda de {to}"),
    };
    let mut on = fixed.is_subset(accepted);
    let r = ui.checkbox(&mut on, text).on_hover_text(codes.join(", "));
    mark(ui.ctx(), key, r.rect);
    if r.changed() {
        *accepted = if on { fixed.clone() } else { BTreeSet::new() };
    }
}

/// Un precio que se va a tomar y al que le falta una parte que aquí sí hay.
pub struct Asking<'a> {
    pub lost: &'a Lost,
    /// El precio del archivo que recibe y el que se toma.
    pub own: Option<CapturedPrice>,
    pub new: CapturedPrice,
    /// Las monedas del que recibe.
    pub set: &'a CurrencySet,
    /// Cómo se le dice al que recibe y al otro: «la obra», «la biblioteca».
    pub who: (&'a str, &'a str),
    pub answer: Option<MissingPart>,
}

/// Pregunta qué pasa con la parte del costo que el otro archivo no trae (D‑151). Dice qué
/// importe se actualiza, cuál se conservaría y cómo queda el precio completo.
pub fn missing_part(ui: &mut egui::Ui, app: &NeoApp, key: &str, a: &Asking<'_>) -> Option<MissingPart> {
    let (here, there) = a.who;
    // La parte que sí viene: de cuánto a cuánto cambia.
    let only = |p: Option<CapturedPrice>| {
        let p = p.map(|p| match a.lost.part {
            CostPart::Foreign => CapturedPrice { foreign: None, ..p },
            CostPart::National => CapturedPrice { national: None, ..p },
        });
        let p = p.filter(|p| p.national.or(p.foreign).is_some());
        p.map_or("nada".to_string(), |p| price_text(Some(&p), a.set, app))
    };
    // Y la que falta.
    let missing = a.own.map(|p| match a.lost.part {
        CostPart::Foreign => CapturedPrice { national: None, ..p },
        CostPart::National => CapturedPrice { foreign: None, ..p },
    });
    let amount = price_text(missing.as_ref(), a.set, app);
    let text = format!(
        "Se actualiza {} a {}. El costo de {here} tiene además {amount} y el de {there} no trae costo en {}: ¿qué pasa \
         con ese importe?",
        only(a.own),
        only(Some(a.new)),
        a.lost.code
    );
    let r = ui.label(RichText::new(text).color(app.palette.warn));
    mark(ui.ctx(), format!("{key}.pregunta"), r.rect);
    let mut chosen = None;
    for (m, k, label) in [
        (MissingPart::Keep, "conserva", format!("Conservar {amount}")),
        (MissingPart::Zero, "cero", format!("Dejar en cero {amount}")),
    ] {
        let joined = transfer::joined(a.own, a.new, Some(m));
        // Las dos partes llevan una sola fecha: la del precio que se toma.
        let (after, date) = (price_text(Some(&joined), a.set, app), joined.date.format("%d/%m/%Y"));
        let r = ui.radio(a.answer == Some(m), format!("{label}. El precio queda en {after}, con fecha {date}"));
        mark(ui.ctx(), format!("{key}.parte.{k}"), r.rect);
        if r.clicked() {
            chosen = Some(m);
        }
    }
    chosen
}

/// El proveedor de un recurso nuevo: el que tenía en su archivo, solo para verlo, y el que se
/// elige en `catalog`, que recibe (D‑150, decisión 5). Contesta si se cambió.
pub fn supplier_choice(
    ui: &mut egui::Ui,
    catalog: &Catalog,
    row: &PreviewRow,
    key: &str,
    here: &str,
) -> Option<Option<u64>> {
    let mut value = row.pick.supplier;
    ui.horizontal_wrapped(|ui| {
        ui.label(match &row.supplier {
            Some(s) => format!("Proveedor en su archivo: «{s}». {here} queda"),
            None => format!("Sin proveedor en su archivo. {here} queda"),
        });
        let shown = value.and_then(|s| catalog.suppliers.get(s)).map_or("Sin proveedor", |s| &s.name);
        let r = egui::ComboBox::from_id_salt((key, row.pick.source, row.pick.id))
            .selected_text(shown)
            .width(210.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut value, None, "Sin proveedor");
                for s in neodapus_app::suppliers::choices(catalog, None) {
                    let r = ui.selectable_value(&mut value, Some(s.id), &s.name);
                    mark(ui.ctx(), format!("{key}.proveedor.{}", s.name), r.rect);
                }
            });
        mark(ui.ctx(), format!("{key}.proveedor"), r.response.rect);
    });
    (value != row.pick.supplier).then_some(value)
}

/// Un importe por el que falta preguntar, con la clave de su recurso.
pub struct Waiting {
    code: String,
    amount: String,
    currency: String,
}

impl Waiting {
    pub fn new(app: &NeoApp, set: &CurrencySet, code: &str, lost: &Lost) -> Self {
        Self { code: code.into(), amount: lost_text(lost, set, app), currency: lost.code.clone() }
    }
}

/// El importe que se conservaría o quedaría en cero, en su moneda.
pub fn lost_text(lost: &Lost, set: &CurrencySet, app: &NeoApp) -> String {
    let some = |part| (lost.part == part).then_some(lost.amount);
    let p = CapturedPrice {
        national: some(CostPart::National),
        foreign: some(CostPart::Foreign),
        date: Default::default(),
    };
    price_text(Some(&p), set, app)
}

/// Lo que falta por contestar, con sus importes, y si son varios cómo contestarlo de una vez.
pub fn answer_all(ui: &mut egui::Ui, pal: &Palette, key: &str, waiting: &[Waiting]) -> Option<MissingPart> {
    let n = waiting.len();
    if n == 0 {
        return None;
    }
    let each: Vec<String> = waiting.iter().map(|w| format!("{} {}", w.code, w.amount)).collect();
    let few = each.iter().take(3).map(String::as_str).collect::<Vec<_>>().join(", ");
    let more = n.checked_sub(3).filter(|n| *n > 0).map(|n| format!(" y {n} más")).unwrap_or_default();
    let text = format!("Falta elegir qué pasa con el importe que el otro archivo no trae: {few}{more}.");
    let r = ui.add(egui::Label::new(RichText::new(text).color(pal.warn)).truncate()).on_hover_text(each.join("\n"));
    mark(ui.ctx(), format!("{key}.falta"), r.rect);
    if n == 1 {
        return None;
    }
    let mut chosen = None;
    let codes: BTreeSet<&str> = waiting.iter().map(|w| w.currency.as_str()).collect();
    let codes = codes.into_iter().collect::<Vec<_>>().join(" y ");
    ui.horizontal(|ui| {
        for (m, k, label) in [
            (MissingPart::Keep, "conserva", format!("Conservar los {n} importes en {codes}")),
            (MissingPart::Zero, "cero", format!("Dejar en cero los {n} importes en {codes}")),
        ] {
            let r = ui.small_button(label);
            mark(ui.ctx(), format!("{key}.todos.{k}"), r.rect);
            if r.clicked() {
                chosen = Some(m);
            }
        }
    });
    chosen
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
fn outcome_text(row: &PreviewRow, lost: Option<&str>, pal: &Palette) -> (String, egui::Color32) {
    match (&row.outcome, row.pick.include) {
        (Outcome::Refused(why), _) => (format!("No se copia: {}", why.join("; ")), pal.error),
        (_, false) => ("No, sin marcar".into(), pal.text_muted),
        (Outcome::Copy, true) => ("Se copia".into(), pal.text),
        (Outcome::Exists { .. }, true) if row.needs_answer() => {
            (format!("Falta elegir sobre {}", lost.unwrap_or("su costo")), pal.warn)
        }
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
                let date = match row.price {
                    Some(_) if source.undated.contains(&row.pick.id) => "sin fecha".into(),
                    p => p.map(|p| p.date.format("%d/%m/%Y").to_string()).unwrap_or_default(),
                };
                cell(&mut line, &mut |ui| text(ui, &date));
                cell(&mut line, &mut |ui| text(ui, &source.doc.info.name));
                cell(&mut line, &mut |ui| {
                    let set = app.session.as_ref().map(|s| &s.doc().catalog.currencies);
                    let lost = row.lost.as_ref().zip(set).map(|(l, set)| lost_text(l, set, app));
                    let (mut what, color) = outcome_text(row, lost.as_deref(), &pal);
                    if row.needs_consent() {
                        what.push_str(" · importe fijo");
                    }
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
                let undated = source.undated.contains(&row.pick.id);
                let mut line = |who: &str, description: &str, unit: &str, price: Option<&CapturedPrice>, set, dated| {
                    ui.label(who);
                    ui.scope(|ui| {
                        ui.set_width((screen - 620.0).clamp(160.0, 400.0));
                        ui.add(egui::Label::new(description).truncate()).on_hover_text(description);
                    });
                    ui.label(unit);
                    ui.label(RichText::new(price_text(price, set, app)).monospace());
                    ui.label(if dated || price.is_none() { date(price) } else { "sin fecha".into() });
                    ui.end_row();
                };
                line("El de aquí", &x.description, &x.unit, x.price.as_ref(), &c.currencies, true);
                let set = &source.doc.catalog.currencies;
                line("El de la fuente", &row.description, &row.unit, row.price.as_ref(), set, !undated);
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
            });
            // Aparte, para que se parta en renglones: junto a los botones ensancha la ventana.
            if let Some(why) = cannot_update {
                let text = RichText::new(format!("No se puede actualizar: {why}.")).color(pal.text_muted);
                let r = ui.add(egui::Label::new(text).wrap());
                mark(ui.ctx(), "copia.no_se_puede", r.rect);
            }
            if let (true, Some(lost), Some(new)) = (row.pick.update_price, &row.lost, row.price) {
                let who = (if app.in_library() { "la biblioteca" } else { "la obra" }, "la fuente");
                let (own, set, answer) = (x.price, &c.currencies, row.pick.missing);
                if let Some(m) = missing_part(ui, app, "copia", &Asking { lost, own, new, set, who, answer }) {
                    *change = Some(Change::Missing(i, m));
                }
            }
        }
        Outcome::Copy => {
            if takes_supplier(row.kind)
                && let Some(chosen) = supplier_choice(ui, c, row, "copia", "Aquí")
            {
                *change = Some(Change::Supplier(i, chosen));
            }
        }
    }
    for n in &row.notices {
        let color = if n.needs_consent() { pal.error } else { pal.warn };
        ui.label(RichText::new(format!("• {}", capitalized(&n.to_string()))).color(color));
    }
}
