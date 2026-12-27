//! Familias y subfamilias (manual, págs. 116 y 117; diseño §7.5): el árbol con cuántos
//! recursos tiene cada una y, a la derecha, los recursos de la rama elegida. Se agregan,
//! renombran, fusionan y eliminan; un recurso cambia de familia al arrastrarlo al árbol.

use std::collections::HashMap;

use egui::{RichText, Sense, vec2};
use neodapus_app::resource_list::FamilyFilter;
use neodapus_app::{Command, families};
use neodapus_domain::{Catalog, MAX_FAMILY_CHARS};

use crate::app::NeoApp;
use crate::dialogs::resource::{buttons, capitalized, modal};
use crate::icons::{self, Icon};
use crate::script::mark;
use crate::state::{FamilyMove, FamilyNaming, FamilyTarget, ListPlace};
use crate::views::resource_list::DragResources;
use crate::widgets::small_ribbon_button;

/// Recursos que hay directamente en cada familia.
fn counts(catalog: &Catalog) -> HashMap<Option<u64>, usize> {
    let mut out = HashMap::new();
    for r in catalog.resources.current() {
        *out.entry(r.family).or_insert(0) += 1;
    }
    out
}

/// Lo que se pide desde el árbol.
enum Ask {
    Select(FamilyFilter),
    Drop(Vec<neodapus_domain::ResourceId>, Option<u64>),
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let width = (ui.available_width() * 0.28).clamp(230.0, 320.0);
    let height = ui.available_height();
    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(width, height), |ui| {
            ui.set_width(width);
            ui.vertical(|ui| tree(app, ui));
        });
        ui.separator();
        ui.allocate_ui(vec2(ui.available_width(), height), |ui| {
            ui.vertical(|ui| crate::views::resource_list::show(app, ui, ListPlace::Families));
        });
    });
}

/// La familia elegida en el árbol, si es una y sigue existiendo.
fn chosen(filter: FamilyFilter) -> Option<u64> {
    match filter {
        FamilyFilter::Family(id) | FamilyFilter::Subfamily(id) | FamilyFilter::OnlyFamily(id) => Some(id),
        _ => None,
    }
}

fn tree(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(session) = app.session.as_ref() else { return };
    let catalog = &session.doc().catalog;
    let families = &catalog.families;
    let own = counts(catalog);
    let of = |id: Option<u64>| own.get(&id).copied().unwrap_or(0);
    let mut filter = app.views.list(ListPlace::Families).query.family;
    if chosen(filter).is_some_and(|id| families.get(id).is_none()) {
        filter = FamilyFilter::All;
        app.views.list(ListPlace::Families).query.family = filter;
    }
    let current = chosen(filter).and_then(|id| families.get(id));
    let top = current.map(|f| f.parent.unwrap_or(f.id));
    let st = &mut app.views.families;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
        let button = |ui: &mut egui::Ui, g: Icon, key: &str, text: &str, enabled: bool, tip: &str| {
            let r = small_ribbon_button(ui, &pal, g, text, enabled, tip);
            mark(ui.ctx(), format!("familias.{key}"), r.rect);
            r.clicked() && enabled
        };
        let mut name = None;
        if button(ui, Icon::AddGroup, "agregar", "Familia", true, "Agregar una familia") {
            name = Some((FamilyTarget::New(None), String::new()));
        }
        if button(ui, Icon::AddRow, "agregar_sub", "Subfamilia", top.is_some(), "Agregar dentro de la familia elegida")
        {
            name = Some((FamilyTarget::New(top), String::new()));
        }
        // Lo que cambia la familia elegida va junto, en su propio renglón.
        ui.end_row();
        if button(
            ui,
            Icon::Pencil,
            "renombrar",
            "Renombrar",
            current.is_some(),
            "Cambia el nombre en todos sus recursos",
        ) && let Some(f) = current
        {
            name = Some((FamilyTarget::Rename(f.id), f.name.clone()));
        }
        if let Some((target, name)) = name {
            st.naming = Some(FamilyNaming { target, name, request_focus: true });
            st.error = None;
        }
        let others = families.all().len() > 1;
        if button(ui, Icon::Equal, "fusionar", "Fusionar…", current.is_some() && others, "Juntarla con otra familia")
        {
            st.merging = current.map(|f| FamilyMove { id: f.id, to: None });
            st.error = None;
        }
        let tip = "Pregunta a qué familia pasan sus recursos; ninguno se elimina";
        if button(ui, Icon::Delete, "eliminar", "Eliminar…", current.is_some(), tip) {
            st.removing = current.map(|f| FamilyMove { id: f.id, to: None });
            st.error = None;
        }
    });
    ui.separator();
    let mut ask = None;
    egui::ScrollArea::vertical().id_salt("arbol_familias").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        let mut line = |ui: &mut egui::Ui, depth: usize, name: &str, key: &str, n: usize, f: FamilyFilter| {
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
            mark(ui.ctx(), format!("familias.rama.{key}"), rect);
            let drop = f != FamilyFilter::All;
            let over = drop && resp.dnd_hover_payload::<DragResources>().is_some();
            let selected = filter == f;
            let fill = if over {
                Some(pal.accent_soft)
            } else if selected {
                Some(ui.visuals().selection.bg_fill)
            } else if resp.hovered() {
                Some(pal.surface_alt)
            } else {
                None
            };
            if let Some(c) = fill {
                ui.painter().rect_filled(rect, 3.0, c);
            }
            let x = rect.left() + 6.0 + depth as f32 * 18.0;
            let at = egui::Rect::from_center_size(egui::pos2(x + 6.0, rect.center().y), vec2(12.0, 12.0));
            let icon = if depth == 0 { Icon::Family } else { Icon::Dot };
            icons::paint(ui.painter(), at, icon, pal.text_muted);
            let font = egui::FontId::proportional(13.0);
            let y = rect.center().y;
            let muted = pal.text_muted;
            let r = ui.painter().text(
                egui::pos2(rect.right() - 8.0, y),
                egui::Align2::RIGHT_CENTER,
                n,
                font.clone(),
                muted,
            );
            // Un nombre largo se corta antes del número.
            let mut clip = rect;
            clip.max.x = r.left() - 6.0;
            let p = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
            p.text(egui::pos2(x + 17.0, y), egui::Align2::LEFT_CENTER, name, font, pal.text);
            if resp.clicked() {
                ask = Some(Ask::Select(f));
            }
            if drop && let Some(d) = resp.dnd_release_payload::<DragResources>() {
                ask = Some(Ask::Drop(d.0.clone(), chosen(f)));
            }
            resp.on_hover_text(format!("{name}: {n} {}", if n == 1 { "recurso" } else { "recursos" }));
        };
        line(ui, 0, "Todas las familias", "todas", catalog.resources.current().count(), FamilyFilter::All);
        line(ui, 0, "Sin familia", "ninguna", of(None), FamilyFilter::None);
        for f in families.children(None) {
            let subs = families.children(Some(f.id));
            let all = of(Some(f.id)) + subs.iter().map(|s| of(Some(s.id))).sum::<usize>();
            line(ui, 0, &f.name, &f.name, all, FamilyFilter::Family(f.id));
            for s in subs {
                let key = format!("{}.{}", f.name, s.name);
                line(ui, 1, &s.name, &key, of(Some(s.id)), FamilyFilter::Subfamily(s.id));
            }
        }
        if families.all().is_empty() {
            ui.add_space(8.0);
            let text = "La obra todavía no tiene familias. Agregue la primera con el botón Familia.";
            ui.label(RichText::new(text).color(pal.text_muted));
        }
    });
    match ask {
        Some(Ask::Select(f)) => {
            let st = app.views.list(ListPlace::Families);
            st.query.family = f;
            st.selection.clear();
        }
        Some(Ask::Drop(ids, to)) => app.assign_family(&ids, to),
        None => {}
    }
}

/// Diálogos de la vista: nombre, fusionar y eliminar.
pub fn dialogs(app: &mut NeoApp, ctx: &egui::Context) {
    if app.session.is_none() {
        app.views.families = Default::default();
        return;
    }
    naming(app, ctx);
    moving(app, ctx, false);
    moving(app, ctx, true);
}

/// `true` si hay un diálogo de familias abierto.
pub fn is_open(app: &NeoApp) -> bool {
    let st = &app.views.families;
    st.naming.is_some() || st.removing.is_some() || st.merging.is_some()
}

fn naming(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.views.families.naming.take() else { return };
    let pal = app.palette;
    let catalog = &app.session.as_ref().expect("verificado en dialogs").doc().catalog;
    let (title, accept) = match d.target {
        FamilyTarget::New(None) => ("Agregar familia".to_string(), "Agregar"),
        FamilyTarget::New(p) => (format!("Agregar subfamilia de «{}»", catalog.families.label(p)), "Agregar"),
        FamilyTarget::Rename(id) => (format!("Renombrar «{}»", catalog.families.label(Some(id))), "Renombrar"),
    };
    let error = app.views.families.error.clone();
    let mut answer = None;
    let esc = modal(ctx, "nombre_familia", &title, 420.0, |ui| {
        ui.label("Nombre");
        let edit = egui::TextEdit::singleline(&mut d.name).char_limit(MAX_FAMILY_CHARS).desired_width(380.0);
        let r = ui.add(edit);
        mark(ui.ctx(), "familias.nombre", r.rect);
        if std::mem::take(&mut d.request_focus) {
            r.request_focus();
        }
        if let FamilyTarget::Rename(id) = d.target {
            let n = families::count(catalog, Some(id)).all;
            let text = format!("Cambia en {n} {}.", if n == 1 { "recurso" } else { "recursos" });
            ui.label(RichText::new(text).small().color(pal.text_muted));
        }
        if let Some(e) = &error {
            ui.colored_label(pal.error, e);
        }
        answer = buttons(ui, "familias.nombre", accept, !d.name.trim().is_empty());
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !d.name.trim().is_empty() {
            answer = Some(true);
        }
    });
    if answer == Some(true) {
        let cmd = match d.target {
            FamilyTarget::New(parent) => Ok(Some(Command::AddFamily { parent, name: d.name.clone() })),
            FamilyTarget::Rename(id) => families::rename(catalog, id, &d.name),
        };
        let label = cmd.as_ref().ok().and_then(|c| c.as_ref()).map(Command::label);
        match cmd.and_then(|c| c.map(|c| app.try_execute(c)).transpose()) {
            Ok(done) => {
                app.views.families.error = None;
                if done.is_none() {
                    return;
                }
                app.log.success(format!("{}. Ctrl+Z para deshacer.", label.unwrap_or_default()));
                // La nueva queda elegida.
                if let FamilyTarget::New(parent) = d.target
                    && let Some(id) = app.session.as_ref().and_then(|s| s.doc().catalog.families.find(parent, &d.name))
                {
                    let f = if parent.is_none() { FamilyFilter::Family(id) } else { FamilyFilter::Subfamily(id) };
                    app.views.list(ListPlace::Families).query.family = f;
                }
                return;
            }
            Err(e) => app.views.families.error = Some(capitalized(&e.to_string())),
        }
        answer = None;
    }
    if answer.is_none() && !esc {
        app.views.families.naming = Some(d);
    }
}

/// Eliminar o fusionar: los dos dicen cuántos recursos se mueven y a dónde.
fn moving(app: &mut NeoApp, ctx: &egui::Context, merge: bool) {
    let st = &mut app.views.families;
    let Some(mut d) = (if merge { st.merging.take() } else { st.removing.take() }) else { return };
    let pal = app.palette;
    let catalog = &app.session.as_ref().expect("verificado en dialogs").doc().catalog;
    let tree = &catalog.families;
    if tree.get(d.id).is_none() {
        return;
    }
    let subs = tree.children(Some(d.id)).len();
    let n = families::count(catalog, Some(d.id)).all;
    let resources = |n: usize| format!("{n} {}", if n == 1 { "recurso" } else { "recursos" });
    // A dónde pueden ir: ni a ella ni a lo que tiene dentro; una familia con subfamilias
    // no se fusiona con una subfamilia, porque solo hay dos niveles.
    let mut targets: Vec<(u64, String)> = Vec::new();
    for top in tree.children(None) {
        if top.id == d.id {
            continue;
        }
        targets.push((top.id, top.name.clone()));
        if !merge || subs == 0 {
            targets.extend(
                tree.children(Some(top.id))
                    .into_iter()
                    .filter(|s| s.id != d.id)
                    .map(|s| (s.id, tree.label(Some(s.id)))),
            );
        }
    }
    let (verb, name) = (if merge { "Fusionar" } else { "Eliminar" }, tree.label(Some(d.id)));
    let error = app.views.families.error.clone();
    let mut answer = None;
    let id = if merge { "fusionar_familia" } else { "eliminar_familia" };
    let esc = modal(ctx, id, &format!("{verb} «{name}»"), 460.0, |ui| {
        let mut has = Vec::new();
        if subs > 0 {
            has.push(format!("{subs} {}", if subs == 1 { "subfamilia" } else { "subfamilias" }));
        }
        has.push(resources(n));
        ui.label(format!("Tiene {}.", has.join(" y ")));
        let ask = merge || n > 0;
        if ask {
            ui.add_space(4.0);
            ui.label(if merge { "Juntarla con:" } else { "Sus recursos pasan a:" });
            let none = if merge { "Elija una" } else { "Sin familia" };
            let shown = d.to.and_then(|t| targets.iter().find(|(id, _)| *id == t)).map_or(none, |(_, l)| l);
            let r = egui::ComboBox::from_id_salt("destino").selected_text(shown).width(340.0).show_ui(ui, |ui| {
                if !merge {
                    let r = ui.selectable_value(&mut d.to, None, none);
                    mark(ui.ctx(), "familias.destino.ninguna", r.rect);
                }
                for (id, label) in &targets {
                    let r = ui.selectable_value(&mut d.to, Some(*id), label);
                    mark(ui.ctx(), format!("familias.destino.{label}"), r.rect);
                }
            });
            mark(ui.ctx(), "familias.destino", r.response.rect);
        }
        let hint = match (merge, subs) {
            (true, 0) => "Sus recursos pasan a la otra y ésta desaparece.",
            (true, _) => {
                "Sus recursos pasan a la otra y ésta desaparece. Las subfamilias con el mismo nombre se juntan; \
                 las demás cambian de familia."
            }
            (false, 0) => "Ningún recurso se elimina.",
            (false, _) => "También se eliminan sus subfamilias. Ningún recurso se elimina.",
        };
        ui.label(RichText::new(hint).small().color(pal.text_muted));
        if let Some(e) = &error {
            ui.colored_label(pal.error, e);
        }
        let accept = match (merge, n) {
            (true, _) => "Fusionar".to_string(),
            (false, 0) => "Eliminar".to_string(),
            (false, _) => format!("Eliminar y mover {}", resources(n)),
        };
        answer = buttons(ui, "familias.mover", &accept, !merge || d.to.is_some());
    });
    if answer == Some(true) {
        let now = chrono::Utc::now();
        let cmd = match d.to {
            Some(to) if merge => families::merge(catalog, d.id, to, now),
            _ => families::remove(catalog, d.id, d.to, now),
        };
        match cmd.and_then(|c| {
            let label = c.label();
            app.try_execute(c).map(|_| label)
        }) {
            Ok(label) => {
                app.views.families.error = None;
                let to = match d.to {
                    Some(t) => {
                        app.session.as_ref().map(|s| s.doc().catalog.families.label(Some(t))).unwrap_or_default()
                    }
                    None => "Sin familia".into(),
                };
                let moved = if n > 0 { format!(" {} en «{to}».", resources(n)) } else { String::new() };
                app.log.success(format!("{label}.{moved} Ctrl+Z para deshacer."));
                if let Some(t) = d.to {
                    let sub = app
                        .session
                        .as_ref()
                        .and_then(|s| s.doc().catalog.families.get(t).map(|f| f.parent.is_some()))
                        .unwrap_or(false);
                    app.views.list(ListPlace::Families).query.family =
                        if sub { FamilyFilter::Subfamily(t) } else { FamilyFilter::Family(t) };
                }
                return;
            }
            Err(e) => app.views.families.error = Some(capitalized(&e.to_string())),
        }
        answer = None;
    }
    if answer.is_none() && !esc {
        let st = &mut app.views.families;
        *(if merge { &mut st.merging } else { &mut st.removing }) = Some(d);
    }
}
