//! Área central: pestañas acoplables (egui_dock) con las vistas abiertas.

use egui::RichText;
use egui_dock::{DockArea, Style, TabViewer};
use neodapus_app::ViewId;

use crate::app::{NeoApp, default_dock};

struct Viewer<'a> {
    app: &'a mut NeoApp,
}

impl TabViewer for Viewer<'_> {
    type Tab = ViewId;

    fn id(&mut self, tab: &mut ViewId) -> egui::Id {
        egui::Id::unique(("view", *tab))
    }

    fn title(&mut self, tab: &mut ViewId) -> egui::WidgetText {
        let info = tab.info();
        if let ViewId::ConceptBreakdown(id) = *tab {
            let code = self.app.session.as_ref().and_then(|s| s.doc().budget.get(id)).map(|n| n.code.clone());
            return format!("Desglose {}", code.filter(|c| !c.is_empty()).unwrap_or_else(|| id.to_string())).into();
        }
        if tab.has_working_content() || matches!(*tab, ViewId::ResourceExplosion | ViewId::BudgetAnalysis) {
            info.title.into()
        } else {
            format!("{} · {}", info.title, info.stage.code()).into()
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut ViewId) {
        let app = &mut *self.app;
        match *tab {
            ViewId::Start => crate::views::start::show(app, ui),
            ViewId::BudgetSheet if app.session.is_some() => crate::views::budget::show(app, ui),
            ViewId::Catalog(kind) if app.session.is_some() => {
                crate::views::catalog::show(app, ui, crate::state::ListPlace::Catalog(kind))
            }
            ViewId::BudgetAnalysis if app.session.is_some() => crate::views::analysis::show(app, ui),
            ViewId::AllResources if app.session.is_some() => {
                crate::views::catalog::show(app, ui, crate::state::ListPlace::All)
            }
            ViewId::Families if app.session.is_some() => crate::views::families::show(app, ui),
            ViewId::Duplicates if app.session.is_some() => crate::views::duplicates::show(app, ui),
            ViewId::ResourceExplosion if app.session.is_some() => crate::views::grouped::show(app, ui),
            ViewId::Messages => crate::views::messages::show(app, ui),
            ViewId::BudgetVersions if app.session.is_some() => crate::views::versions::show(app, ui),
            ViewId::ConceptBreakdown(id) if app.session.is_some() => crate::views::breakdown::show(app, ui, id),
            ViewId::CustomFields if app.session.is_some() => crate::views::fields::show(app, ui),
            ViewId::CostFormulas if app.session.is_some() => crate::views::cost_formulas::show(app, ui),
            ViewId::Suppliers if app.session.is_some() => crate::views::purchasing::suppliers::show(app, ui),
            ViewId::Quotes if app.session.is_some() => crate::views::purchasing::quotes::show(app, ui),
            ViewId::QuoteComparison if app.session.is_some() => crate::views::purchasing::comparison::show(app, ui),
            ViewId::ProjectLibrary => crate::views::library::show(app, ui),
            ViewId::ReferenceLibrary => crate::views::reference::show(app, ui),
            v if v.needs_project() && app.session.is_none() => {
                ui.label(RichText::new("Abra una obra para usar esta vista.").color(app.palette.text_muted));
            }
            v => crate::widgets::pending_view(ui, &app.palette, v),
        }
    }

    fn scroll_bars(&self, _tab: &ViewId) -> [bool; 2] {
        [false, false]
    }
}

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    app.focused_view = app.active_view();
    let mut dock = app.dock.take().unwrap_or_else(default_dock);
    egui::CentralPanel::default().frame(egui::Frame::new().fill(pal.app_bg).inner_margin(egui::Margin::same(2))).show(
        ui,
        |ui| {
            crate::script::mark(ui.ctx(), "vistas", ui.max_rect());
            if dock.iter_all_tabs().next().is_none() {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        RichText::new("No hay vistas abiertas. Ábralas desde la cinta o el explorador.")
                            .color(pal.text_muted),
                    );
                });
                return;
            }
            let mut style = Style::from_egui(ui.style().as_ref());
            style.tab_bar.bg_fill = pal.app_bg;
            style.tab.active.bg_fill = pal.surface;
            style.tab.active.text_color = pal.text;
            style.tab.focused.bg_fill = pal.surface;
            style.tab.focused.text_color = pal.brand;
            style.tab.inactive.text_color = pal.text_muted;
            style.tab.tab_body.bg_fill = pal.surface;
            DockArea::new(&mut dock)
                .id(egui::Id::unique("workspace_dock"))
                .style(style)
                .show_leaf_collapse_buttons(false)
                .show_inside(ui, &mut Viewer { app });
        },
    );
    // Cerrado el comparativo, lo que se incluyó a mano en él ya no vale (RN‑40c).
    if dock.find_tab(&ViewId::QuoteComparison).is_none() {
        app.views.purchasing.comparison.included.clear();
    }
    // Al volver a abrirla empieza con el parecido inicial, y lo que buscaba se detiene.
    if dock.find_tab(&ViewId::Duplicates).is_none() {
        app.views.duplicates = Default::default();
    }
    app.dock = Some(dock);
}
