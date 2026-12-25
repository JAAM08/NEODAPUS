//! Buscador de recursos en los catálogos de la obra (manual, págs. 61 a 65; diseño §6.4).
//! Lleva a lo encontrado; buscar en otras obras y traer de ahí es de M1.2.6.

use std::collections::BTreeSet;

use egui::{Align, Key, Layout, Modifiers, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use neodapus_app::ProjectDocument;
use neodapus_app::resource_list::FamilyFilter;
use neodapus_app::resource_search::{ResourceQuery, SearchField, search};
use neodapus_domain::{ResourceColumn as C, ResourceId, ResourceKind, ResourceStatus, ResourceSubkind};

use super::resource::modal;
use crate::actions::Action;
use crate::app::NeoApp;
use crate::icons::{self, Icon};
use crate::script::mark;
use crate::views::budget::{Nav, nav_target};
use crate::views::catalog::{cost_cell, cost_ui, status_ui};

const ROW_H: f32 = 22.0;
const COLUMNS: [(C, f32); 8] = [
    (C::Status, 40.0),
    (C::Code, 96.0),
    (C::Description, 0.0),
    (C::Unit, 56.0),
    (C::FinalCost, 110.0),
    (C::PriceDate, 88.0),
    (C::Family, 110.0),
    (C::Kind, 96.0),
];

/// Búsqueda en curso.
#[derive(Clone, Debug)]
pub struct ResourceSearchDraft {
    pub query: ResourceQuery,
    /// Lo último que se buscó, con sus resultados.
    pub searched: Option<ResourceQuery>,
    pub found: Vec<ResourceId>,
    pub active: Option<ResourceId>,
    pub marked: BTreeSet<ResourceId>,
    pub sort: Vec<(C, bool)>,
    /// Lo elegido va a los renglones de una cotización, no a su catálogo.
    pub for_quote: bool,
    request_focus: bool,
    scroll: bool,
}

impl ResourceSearchDraft {
    pub fn new(kind: Option<ResourceKind>) -> Self {
        Self {
            query: ResourceQuery { kind, ..ResourceQuery::default() },
            searched: None,
            found: Vec::new(),
            active: None,
            marked: BTreeSet::new(),
            sort: vec![(C::Code, true)],
            for_quote: false,
            request_focus: true,
            scroll: false,
        }
    }

    /// Para agregar renglones a la cotización que se captura.
    pub fn for_quote() -> Self {
        Self { for_quote: true, ..Self::new(None) }
    }

    fn run(&mut self, app: &NeoApp) {
        let Some(s) = app.session.as_ref() else { return };
        self.found = search(&s.doc().catalog, s.costs(), &self.query, &self.sort);
        self.searched = Some(self.query.clone());
        self.marked.retain(|id| self.found.contains(id));
        if self.active.is_none_or(|a| !self.found.contains(&a)) {
            self.active = self.found.first().copied();
        }
        self.scroll = true;
    }

    /// Los marcados o, si no hay, el seleccionado.
    fn chosen(&self) -> Vec<ResourceId> {
        if self.marked.is_empty() {
            self.active.into_iter().collect()
        } else {
            self.found.iter().copied().filter(|id| self.marked.contains(id)).collect()
        }
    }
}

pub fn show(app: &mut NeoApp, ctx: &egui::Context) {
    let Some(mut d) = app.dialogs.search.take() else { return };
    if app.session.is_none() {
        return;
    }
    let pal = app.palette;
    let field = egui::Id::unique("texto_del_buscador");
    let (mut run, mut go, mut close) = (false, false, false);
    keyboard(ctx, &mut d, field, &mut run, &mut go);
    let before = d.query.clone();
    let doc = app.session.as_ref().expect("verificado").doc();
    let title = if d.for_quote { "Agregar recursos a la cotización" } else { "Buscar en los catálogos de la obra" };
    let esc = modal(ctx, "buscador_de_recursos", title, 860.0, |ui| {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("campo").selected_text(d.query.field.label()).width(150.0).show_ui(ui, |ui| {
                for (i, f) in SearchField::ALL.into_iter().enumerate() {
                    let text = format!("{}  (Alt+{})", f.label(), i + 1);
                    ui.selectable_value(&mut d.query.field, f, text);
                }
            });
            let edit = egui::TextEdit::singleline(&mut d.query.text).id(field).hint_text("Palabras a buscar");
            let r = ui.add(edit.desired_width(440.0));
            mark(ui.ctx(), "buscador.texto", r.rect);
            if std::mem::take(&mut d.request_focus) {
                r.request_focus();
            }
            if crate::widgets::tool_button(ui, &pal, Icon::Close, !d.query.text.is_empty(), "Limpiar").clicked() {
                d.query.text.clear();
                d.request_focus = true;
            }
            let r = ui.button("Buscar");
            mark(ui.ctx(), "buscador.buscar", r.rect);
            run |= r.clicked();
        });
        options(ui, doc, &mut d.query);
        ui.separator();
        results(ui, app, doc, &mut d, &mut run, &mut go);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let text = match (&d.searched, d.found.len(), d.marked.len()) {
                (None, ..) => {
                    "Escriba y pulse Intro. Sin palabras salen todos los que cumplen los filtros.".to_string()
                }
                (_, 0, _) => "Ningún recurso cumple.".into(),
                (_, 1, 0) => "1 recurso.".into(),
                (_, n, 0) => format!("{n} recursos. Espacio marca y Ctrl+A marca todos."),
                (_, n, m) => format!("{n} recursos, {m} marcados."),
            };
            let r = ui.label(RichText::new(text).small().color(pal.text_muted));
            mark(ui.ctx(), "buscador.cuenta", r.rect);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = match (d.for_quote, d.marked.len()) {
                    (true, 0 | 1) => "Agregar renglón".to_string(),
                    (true, n) => format!("Agregar {n} renglones"),
                    (_, 0 | 1) => "Ir al recurso".into(),
                    _ => "Ir a los recursos".into(),
                };
                let r = ui.add_enabled(!d.chosen().is_empty(), egui::Button::new(RichText::new(label).strong()));
                mark(ui.ctx(), "buscador.ir", r.rect);
                let tip = match d.for_quote {
                    true => "A la cotización que está capturando (Intro)",
                    false => "Lo muestra y lo selecciona en su catálogo (Intro)",
                };
                go |= r.on_hover_text(tip).clicked();
                let r = ui.button("Cerrar");
                mark(ui.ctx(), "buscador.cerrar", r.rect);
                close = r.clicked();
            });
        });
    });
    // Un filtro se aplica al momento; el texto espera a Intro o al botón.
    let same_text = ResourceQuery { text: d.query.text.clone(), ..before.clone() };
    run |= d.searched.is_some() && d.query != same_text;
    if run {
        d.run(app);
        if !d.found.is_empty() {
            ctx.memory_mut(|m| m.surrender_focus(field));
        }
    }
    if go && !d.chosen().is_empty() {
        if d.for_quote {
            crate::views::purchasing::lines::add(app, &d.chosen());
            return;
        }
        app.queue.push(Action::ShowResources(d.chosen()));
        return;
    }
    if !esc && !close {
        app.dialogs.search = Some(d);
    }
}

fn keyboard(ctx: &egui::Context, d: &mut ResourceSearchDraft, field: egui::Id, run: &mut bool, go: &mut bool) {
    for (i, k) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4].into_iter().enumerate() {
        if ctx.input_mut(|i| i.consume_key(Modifiers::ALT, k)) {
            d.query.field = SearchField::ALL[i];
            d.request_focus = true;
        }
    }
    if egui::Popup::is_any_open(ctx) {
        return;
    }
    let focused = ctx.memory(|m| m.focused());
    let typing = focused == Some(field);
    if focused.is_some() && !typing {
        return;
    }
    if ctx.input(|i| i.key_pressed(Key::Enter)) {
        if d.searched.as_ref() == Some(&d.query) {
            *go = true;
        } else {
            *run = true;
        }
    }
    let at = d.active.and_then(|a| d.found.iter().position(|x| *x == a));
    if typing {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) && !d.found.is_empty() {
            ctx.memory_mut(|m| m.surrender_focus(field));
        }
        return;
    }
    let mut step = |k: Key, m: Modifiers, nav: Nav| {
        if ctx.input_mut(|i| i.consume_key(m, k))
            && let Some(i) = nav_target(d.found.len(), at, nav)
        {
            d.active = Some(d.found[i]);
            d.scroll = true;
        }
    };
    step(Key::ArrowDown, Modifiers::NONE, Nav::Down);
    step(Key::ArrowUp, Modifiers::NONE, Nav::Up);
    step(Key::PageDown, Modifiers::NONE, Nav::PageDown);
    step(Key::PageUp, Modifiers::NONE, Nav::PageUp);
    step(Key::Home, Modifiers::NONE, Nav::First);
    step(Key::End, Modifiers::NONE, Nav::Last);
    if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::A)) {
        d.marked = d.found.iter().copied().collect();
    }
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space))
        && let Some(a) = d.active
        && !d.marked.remove(&a)
    {
        d.marked.insert(a);
    }
}

/// Opciones de búsqueda (págs. 64 y 65) y filtros de NEODAPUS.
fn options(ui: &mut egui::Ui, doc: &ProjectDocument, q: &mut ResourceQuery) {
    ui.horizontal(|ui| {
        ui.label("La primera palabra debe estar");
        ui.radio_value(&mut q.at_start, false, "en cualquier lugar");
        let r = ui.radio_value(&mut q.at_start, true, "al inicio");
        mark(ui.ctx(), "buscador.al_inicio", r.rect);
        ui.add_space(16.0);
        ui.label("Debe contener");
        let r = ui.radio_value(&mut q.any_word, false, "todas las palabras");
        mark(ui.ctx(), "buscador.todas", r.rect);
        let r = ui.radio_value(&mut q.any_word, true, "al menos una");
        mark(ui.ctx(), "buscador.alguna", r.rect);
    });
    let tree = &doc.catalog.families;
    ui.horizontal(|ui| {
        let shown = q.kind.map_or("Todas las naturalezas", |k| k.catalog_label());
        let r = egui::ComboBox::from_id_salt("naturaleza").selected_text(shown).width(150.0).show_ui(ui, |ui| {
            let r = ui.selectable_value(&mut q.kind, None, "Todas las naturalezas");
            mark(ui.ctx(), "buscador.naturaleza.todas", r.rect);
            for k in ResourceKind::ALL {
                let r = ui.selectable_value(&mut q.kind, Some(k), k.catalog_label());
                mark(ui.ctx(), format!("buscador.naturaleza.{}", k.key()), r.rect);
            }
        });
        mark(ui.ctx(), "buscador.naturaleza", r.response.rect);
        let subkinds: Vec<_> =
            ResourceSubkind::ALL.into_iter().filter(|s| q.kind.is_none_or(|k| s.kind() == k)).collect();
        if q.subkind.is_some_and(|s| !subkinds.contains(&s)) {
            q.subkind = None;
        }
        if !subkinds.is_empty() {
            let name = |s: ResourceSubkind| {
                if q.kind.is_some() { s.label().to_string() } else { format!("{}: {}", s.kind().label(), s.label()) }
            };
            let shown = q.subkind.map_or("Todos los subtipos".to_string(), name);
            let mut chosen = q.subkind;
            egui::ComboBox::from_id_salt("subtipo").selected_text(shown).width(150.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut chosen, None, "Todos los subtipos");
                for s in subkinds {
                    ui.selectable_value(&mut chosen, Some(s), name(s));
                }
            });
            q.subkind = chosen;
        }
        let shown = match q.family {
            FamilyFilter::All => "Todas las familias".to_string(),
            FamilyFilter::None => "Sin familia".into(),
            FamilyFilter::Family(f) | FamilyFilter::OnlyFamily(f) | FamilyFilter::Subfamily(f) => tree.label(Some(f)),
        };
        egui::ComboBox::from_id_salt("familia").selected_text(shown).width(170.0).show_ui(ui, |ui| {
            ui.selectable_value(&mut q.family, FamilyFilter::All, "Todas las familias");
            ui.selectable_value(&mut q.family, FamilyFilter::None, "Sin familia");
            for f in tree.children(None) {
                ui.selectable_value(&mut q.family, FamilyFilter::Family(f.id), &f.name);
                for s in tree.children(Some(f.id)) {
                    ui.selectable_value(&mut q.family, FamilyFilter::Subfamily(s.id), format!("    {}", s.name));
                }
            }
        });
        let r = ui.checkbox(&mut q.inactive, "Incluir inactivos");
        mark(ui.ctx(), "buscador.inactivos", r.rect);
    });
}

fn results(
    ui: &mut egui::Ui,
    app: &NeoApp,
    doc: &ProjectDocument,
    d: &mut ResourceSearchDraft,
    run: &mut bool,
    go: &mut bool,
) {
    let pal = app.palette;
    let costs = app.session.as_ref().expect("verificado").costs();
    let row = std::mem::take(&mut d.scroll).then(|| d.found.iter().position(|x| Some(*x) == d.active)).flatten();
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut t = TableBuilder::new(ui)
            .id_salt("resultados")
            .cell_layout(Layout::left_to_right(Align::Center))
            .striped(true)
            .sense(Sense::click())
            .auto_shrink([false, false])
            .min_scrolled_height(300.0)
            .max_scroll_height(300.0);
        if let Some(i) = row {
            t = t.scroll_to_row(i, None);
        }
        for (c, w) in COLUMNS {
            t = t.column(match c {
                C::Description => Column::remainder().at_least(180.0).clip(true),
                _ => Column::exact(w).clip(true),
            });
        }
        t.header(20.0, |mut h| {
            for (c, _) in COLUMNS {
                let (_, r) = h.col(|ui| {
                    ui.label(RichText::new(c.title()).strong().size(11.5).color(pal.text_muted));
                    if let Some((_, up)) = d.sort.iter().find(|(s, _)| *s == c) {
                        let icon = if *up { Icon::ChevronUp } else { Icon::ChevronDown };
                        icons::icon(ui, icon, 9.0, pal.accent);
                    }
                });
                mark(&r.ctx, format!("buscador.titulo.{}", c.key()), r.rect);
                if r.clicked() {
                    let up = d.sort.first().is_none_or(|(s, up)| *s != c || !up);
                    d.sort = vec![(c, up)];
                    *run |= d.searched.is_some();
                }
            }
        })
        .body(|body| {
            body.rows(ROW_H, d.found.len(), |mut row| {
                let id = d.found[row.index()];
                let Some(r) = doc.catalog.resources.get(id) else { return };
                row.set_selected(d.active == Some(id));
                let marked = d.marked.contains(&id);
                let color = if r.status == ResourceStatus::Active { pal.text } else { pal.text_muted };
                let mut toggled = false;
                for (c, _) in COLUMNS {
                    let (_, resp) = row.col(|ui| {
                        let text = |ui: &mut egui::Ui, s: &str| {
                            ui.add(egui::Label::new(RichText::new(s).color(color)).truncate());
                        };
                        match c {
                            C::Status => {
                                let mut on = marked;
                                let r2 = ui.checkbox(&mut on, "");
                                mark(ui.ctx(), format!("buscador.marca.{}", r.code), r2.rect);
                                toggled = r2.changed();
                                status_ui(ui, &pal, r, doc, costs);
                            }
                            C::FinalCost => {
                                let set = &doc.catalog.currencies;
                                cost_ui(ui, &pal, &cost_cell(r, costs, set, c, &doc.info.rounding), color)
                            }
                            C::Family => text(ui, &doc.catalog.families.label(r.family)),
                            c => text(ui, &crate::views::resource_list::shown_text(doc, costs, r, c)),
                        }
                    });
                    if resp.clicked() {
                        d.active = Some(id);
                    }
                    if resp.double_clicked() {
                        d.marked.clear();
                        *go = true;
                    }
                }
                let resp = row.response();
                mark(&resp.ctx, format!("buscador.renglon.{}.{}", r.kind.key(), r.code), resp.rect);
                if toggled && !d.marked.remove(&id) {
                    d.marked.insert(id);
                }
            });
        });
    });
}
