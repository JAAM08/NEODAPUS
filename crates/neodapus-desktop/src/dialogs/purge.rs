//! «Depurar catálogo» (RN‑47; manual, págs. 40 y 117; `docs/PLAN_M1.2.7.md`, decisión 5).
//! Empieza sin nada marcado y no recuerda lo de otra vez. Qué se puede eliminar lo dice
//! [`neodapus_app::purge`].

use chrono::Utc;
use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::Session;
use neodapus_app::purge::{self, Marks, Unused};
use neodapus_app::resources::undo_warning;
use neodapus_domain::ResourceId;
use neodapus_domain::text::fold;

use super::merge::{keys, title_cell};
use super::resource::{capitalized, modal};
use crate::app::NeoApp;
use crate::script::mark;
use crate::theme::Palette;

const ROW_H: f32 = 22.0;

/// Qué lista se ve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    /// Los que se pueden eliminar.
    Free,
    /// Los que tienen información relacionada: solo se desactivan.
    Kept,
}

pub struct PurgeDialog {
    revision: u64,
    pub unused: Unused,
    pub marks: Marks,
    pub tab: Tab,
    filter: String,
    /// Los que se ven, en su orden. `None` si hay que volver a verlos.
    visible: Option<Vec<ResourceId>>,
    active: Option<ResourceId>,
    scroll: bool,
    /// Se está confirmando; `true` si ya se marcó que se revisaron.
    pub confirming: Option<bool>,
    pub note: Option<String>,
}

enum Asked {
    Toggle(ResourceId),
    MarkVisible,
    Clear,
    Confirm,
    Back,
    Purge,
    Cancel,
}

impl PurgeDialog {
    fn new(s: &Session) -> Self {
        Self {
            revision: s.revision(),
            unused: purge::unused(s.doc(), s.usage()),
            marks: Marks::default(),
            tab: Tab::Free,
            filter: String::new(),
            visible: None,
            active: None,
            scroll: false,
            confirming: None,
            note: None,
        }
    }

    /// La obra cambió con la ventana abierta: se vuelve a leer y hay que confirmar otra vez.
    fn changed(&mut self, s: &Session) {
        if self.revision == s.revision() {
            return;
        }
        self.revision = s.revision();
        self.unused = purge::unused(s.doc(), s.usage());
        self.marks.keep_valid(&self.unused);
        (self.visible, self.confirming) = (None, None);
        self.note = Some("La obra cambió mientras elegía. Revise lo marcado antes de seguir.".into());
    }

    fn see(&mut self, s: &Session) -> Vec<ResourceId> {
        let (unused, tab, wanted) = (&self.unused, self.tab, fold(self.filter.trim()));
        let get = |id: ResourceId| s.doc().catalog.resources.get(id);
        self.visible
            .get_or_insert_with(|| {
                let all: Vec<ResourceId> = match tab {
                    Tab::Free => unused.free.clone(),
                    Tab::Kept => unused.kept.iter().map(|k| k.id).collect(),
                };
                let has = |t: &str| fold(t).contains(&wanted);
                all.into_iter().filter(|id| get(*id).is_some_and(|r| has(&r.code) || has(&r.description))).collect()
            })
            .clone()
    }

    fn apply(&mut self, s: &Session, asked: Asked) {
        self.note = None;
        match asked {
            Asked::Toggle(id) => self.marks.set(&self.unused, id, !self.marks.holds(id)),
            Asked::MarkVisible => {
                let ids = self.see(s);
                self.marks.all(&self.unused, &ids);
            }
            Asked::Clear => self.marks.clear(),
            Asked::Confirm => self.confirming = Some(false),
            Asked::Back => self.confirming = None,
            Asked::Purge | Asked::Cancel => {}
        }
    }
}

impl NeoApp {
    /// Abre «Depurar catálogo», siempre sin nada marcado. En una biblioteca no se ofrece.
    pub fn open_purge(&mut self) {
        let Some(s) = self.session.as_ref() else { return };
        if s.is_library() {
            self.log.info("Depurar quita lo que no se usa en una obra, y lo que está abierto es una biblioteca.");
            return;
        }
        self.dialogs.purge = Some(PurgeDialog::new(s));
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.purge.take() else { return };
    let Some(s) = app.session.as_ref() else { return };
    let pal = app.palette;
    d.changed(s);
    let screen = ctx.content_rect().size();
    let mut asked = None;
    let esc = modal(ctx, "depurar", "Depurar catálogo", 900.0_f32.min(screen.x - 40.0), |ui| {
        if let Some(n) = &d.note {
            let r = ui.label(RichText::new(n).color(pal.warn));
            mark(ui.ctx(), "depurar.nota", r.rect);
        }
        if d.confirming.is_some() {
            confirm(ui, &pal, s, &mut d, &mut asked);
        } else {
            choose(ui, &pal, s, &mut d, screen.y, &mut asked);
        }
    });
    match asked {
        Some(Asked::Cancel) => return,
        Some(Asked::Purge) => {
            let Some(cmd) = d.marks.command(Utc::now()) else { return };
            let label = cmd.label();
            match app.try_execute(cmd) {
                Ok(_) => {
                    app.log.success(format!("{label}. Ctrl+Z para deshacer."));
                    return;
                }
                Err(e) => {
                    d.confirming = None;
                    d.note = Some(format!("No cambió nada: {}", capitalized(&e.to_string())));
                }
            }
        }
        Some(a) => d.apply(s, a),
        None if esc => return,
        None => {}
    }
    app.dialogs.purge = Some(d);
}

fn choose(ui: &mut egui::Ui, pal: &Palette, s: &Session, d: &mut PurgeDialog, screen: f32, asked: &mut Option<Asked>) {
    ui.label("Recursos que no se usan en esta obra. Marque los que quiera quitar; ninguno empieza marcado.");
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        for (tab, key, label, n) in [
            (Tab::Free, "eliminar", "Se pueden eliminar", d.unused.free.len()),
            (Tab::Kept, "desactivar", "Solo se pueden desactivar", d.unused.kept.len()),
        ] {
            let r = ui.selectable_label(d.tab == tab, format!("{label} ({n})"));
            mark(ui.ctx(), format!("depurar.lista.{key}"), r.rect);
            if r.clicked() && d.tab != tab {
                (d.tab, d.visible, d.active) = (tab, None, None);
            }
        }
        ui.separator();
        let edit = egui::TextEdit::singleline(&mut d.filter)
            .id(egui::Id::unique("depurar_filtro"))
            .hint_text("Clave o descripción")
            .desired_width(180.0);
        let r = ui.add(edit);
        mark(ui.ctx(), "depurar.filtro", r.rect);
        if r.changed() {
            d.visible = None;
        }
    });
    if d.tab == Tab::Kept {
        let mut text =
            "Tienen información relacionada, así que no se eliminan. Desactivados conservan todo y dejan de \
                        proponerse para usos nuevos."
                .to_string();
        if d.unused.inactive > 0 {
            text += &format!(" Otros {} ya están inactivos.", d.unused.inactive);
        }
        ui.label(RichText::new(text).small().color(pal.text_muted));
    }
    let rows = d.see(s);
    table(ui, pal, s, d, &rows, screen, asked);
    ui.separator();
    ui.horizontal(|ui| {
        if d.tab == Tab::Free {
            let filtered = !d.filter.trim().is_empty();
            let label = if filtered { format!("Marcar los {} a la vista", rows.len()) } else { "Marcar todos".into() };
            let r = ui.add_enabled(!rows.is_empty(), egui::Button::new(label));
            mark(ui.ctx(), "depurar.todos", r.rect);
            if r.clicked() {
                *asked = Some(Asked::MarkVisible);
            }
        }
        let some = d.marks.counts() != (0, 0);
        let r = ui.add_enabled(some, egui::Button::new("Quitar las marcas"));
        mark(ui.ctx(), "depurar.ninguno", r.rect);
        if r.clicked() {
            *asked = Some(Asked::Clear);
        }
        let r = ui.label(RichText::new(marked(d.marks.counts())).color(pal.text_muted));
        mark(ui.ctx(), "depurar.resumen", r.rect);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let r = ui.add_enabled(some, egui::Button::new(RichText::new("Continuar").strong()));
            mark(ui.ctx(), "depurar.continuar", r.rect);
            if r.clicked() {
                *asked = Some(Asked::Confirm);
            }
            cancel(ui, asked);
        });
    });
}

fn cancel(ui: &mut egui::Ui, asked: &mut Option<Asked>) {
    let r = ui.button("Cancelar");
    mark(ui.ctx(), "depurar.cancelar", r.rect);
    if r.on_hover_text("Cierra sin cambiar nada (Esc)").clicked() {
        *asked = Some(Asked::Cancel);
    }
}

fn marked((delete, off): (usize, usize)) -> String {
    match (delete, off) {
        (0, 0) => "Nada marcado".into(),
        (n, 0) => format!("Por eliminar: {n}"),
        (0, n) => format!("Por desactivar: {n}"),
        (a, b) => format!("Por eliminar: {a}. Por desactivar: {b}"),
    }
}

fn table(
    ui: &mut egui::Ui,
    pal: &Palette,
    s: &Session,
    d: &mut PurgeDialog,
    rows: &[ResourceId],
    screen: f32,
    asked: &mut Option<Asked>,
) {
    if rows.is_empty() {
        let text = if d.filter.trim().is_empty() { "No hay ninguno." } else { "Ninguno con ese filtro." };
        let r = ui.label(RichText::new(text).color(pal.text_muted));
        mark(ui.ctx(), "depurar.vacia", r.rect);
        return;
    }
    if keys(ui, rows, &mut d.active, &mut d.scroll) {
        *asked = d.active.map(Asked::Toggle);
    }
    let scroll = std::mem::take(&mut d.scroll).then(|| rows.iter().position(|id| Some(*id) == d.active)).flatten();
    let kept = d.tab == Tab::Kept;
    let mut picked = None;
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt(("depurar_lista", kept))
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .sense(Sense::click())
            .auto_shrink([false, true])
            .max_scroll_height((screen - 300.0).clamp(140.0, 420.0));
        if let Some(at) = scroll {
            t = t.scroll_to_row(at, None);
        }
        t = t
            .column(Column::exact(30.0))
            .column(Column::initial(120.0).at_least(70.0).resizable(true).clip(true))
            .column(Column::remainder().at_least(150.0).clip(true))
            .column(Column::initial(96.0).at_least(60.0).resizable(true).clip(true))
            .column(Column::initial(60.0).at_least(44.0).resizable(true).clip(true));
        let titles: &[&str] = if kept {
            t = t.column(Column::initial(270.0).at_least(120.0).resizable(true).clip(true));
            &["", "Clave", "Descripción", "Tipo", "Unidad", "Por qué no se elimina"]
        } else {
            t = t.column(Column::exact(66.0).clip(true));
            &["", "Clave", "Descripción", "Tipo", "Unidad", "Estado"]
        };
        t.header(20.0, |mut h| {
            for t in titles {
                h.col(|ui| title_cell(ui, pal, t));
            }
        })
        .body(|body| {
            body.rows(ROW_H, rows.len(), |mut row| {
                let id = rows[row.index()];
                let Some(r) = s.doc().catalog.resources.get(id) else { return };
                row.set_selected(Some(id) == d.active);
                row.col(|ui| {
                    let mut on = d.marks.holds(id);
                    let c = ui.add(egui::Checkbox::without_text(&mut on));
                    mark(ui.ctx(), format!("depurar.marca.{}", r.code), c.rect);
                    if c.changed() {
                        *asked = Some(Asked::Toggle(id));
                    }
                });
                let last = if kept {
                    d.unused.kept.iter().find(|k| k.id == id).map(|k| capitalized(&k.reason())).unwrap_or_default()
                } else {
                    r.status.label().into()
                };
                let mut clicked = false;
                for t in [r.code.as_str(), &r.description, r.kind.label(), &r.unit, &last] {
                    clicked |= row.col(|ui| drop(ui.add(egui::Label::new(t).truncate()))).1.clicked();
                }
                let resp = row.response();
                mark(&resp.ctx, format!("depurar.fila.{}", r.code), resp.rect);
                if clicked || resp.clicked() {
                    picked = Some(id);
                }
            });
        });
    });
    d.active = picked.or(d.active);
}

/// La confirmación reforzada: dice cuántos y cuáles son, también los que un filtro escondía,
/// y pide marcar que ya se revisaron.
fn confirm(ui: &mut egui::Ui, pal: &Palette, s: &Session, d: &mut PurgeDialog, asked: &mut Option<Asked>) {
    let catalog = &s.doc().catalog;
    let (delete, off) = d.marks.counts();
    let many = |n: usize, one: &str, more: &str| {
        if n == 1 { format!("{one} 1 recurso") } else { format!("{more} {n} recursos") }
    };
    let mut text = Vec::new();
    if delete > 0 {
        text.push(many(delete, "Se va a eliminar", "Se van a eliminar"));
    }
    if off > 0 {
        text.push(many(off, "Se va a desactivar", "Se van a desactivar"));
    }
    let r = ui.label(RichText::new(format!("{}.", text.join(". "))).strong());
    mark(ui.ctx(), "depurar.cuantos", r.rect);
    let names = |ui: &mut egui::Ui, title: &str, ids: Vec<ResourceId>| {
        if ids.is_empty() {
            return;
        }
        ui.label(RichText::new(title).strong().size(11.5).color(pal.text_muted));
        egui::ScrollArea::vertical().id_salt(title).max_height(110.0).auto_shrink([false, true]).show_rows(
            ui,
            16.0,
            ids.len(),
            |ui, rows| {
                for r in ids[rows].iter().filter_map(|id| catalog.resources.get(*id)) {
                    let l = ui.add(egui::Label::new(format!("{} · {}", r.code, r.description)).truncate());
                    mark(ui.ctx(), format!("depurar.nombre.{}", r.code), l.rect);
                }
            },
        );
    };
    ui.add_space(4.0);
    names(ui, "Se eliminan", d.marks.deleted().collect());
    names(ui, "Se desactivan", d.marks.deactivated().collect());
    ui.add_space(4.0);
    let warning =
        "Las matrices llegan en M1.3: el programa todavía no puede saber cuáles de estos recursos van a usar.";
    ui.label(RichText::new(warning).color(pal.warn));
    let repeated = d.marks.deleted().filter(|id| undo_warning(catalog, *id, None).is_some()).count();
    if repeated > 0 {
        let text = format!(
            "{repeated} con la clave repetida desde una obra anterior: si después de guardar deshace esto, se le pedirá \
             otra clave para ellos."
        );
        ui.label(RichText::new(text).color(pal.warn));
    }
    ui.add_space(4.0);
    let mut sure = d.confirming == Some(true);
    let r = ui.checkbox(&mut sure, "Ya los revisé y quiero quitarlos");
    mark(ui.ctx(), "depurar.seguro", r.rect);
    d.confirming = Some(sure);
    ui.label(RichText::new("Todo junto se deshace con un Ctrl+Z.").small().color(pal.text_muted));
    ui.add_space(8.0);
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        let r = ui.add_enabled(sure, egui::Button::new(RichText::new("Depurar").strong()));
        mark(ui.ctx(), "depurar.aceptar", r.rect);
        if r.clicked() {
            *asked = Some(Asked::Purge);
        }
        let r = ui.button("Atrás");
        mark(ui.ctx(), "depurar.atras", r.rect);
        if r.clicked() {
            *asked = Some(Asked::Back);
        }
        cancel(ui, asked);
    });
}
