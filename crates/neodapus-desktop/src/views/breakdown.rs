//! Desglose de un concepto en su propia pestaña («Desglosar en pestaña nueva»).
//!
//! En M1.1 muestra los datos del concepto, sus campos personalizados y su
//! participación; la matriz de precio unitario se agrega en M1.3.

use egui::RichText;
use neodapus_domain::NodeId;

use crate::app::NeoApp;
use crate::views::budget::column_label;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui, id: NodeId) {
    let pal = app.palette;
    let Some(s) = app.session.as_ref() else { return };
    let doc = s.doc();
    let Some(n) = doc.budget.get(id) else {
        ui.label(RichText::new("El renglón ya no existe en el presupuesto.").color(pal.text_muted));
        return;
    };
    let r = doc.info.rounding;
    ui.heading(format!("{} {}", n.code, if n.is_group() { "(agrupador)" } else { "" }));
    ui.label(&n.description);
    ui.add_space(6.0);
    egui::Grid::new(("bd", id)).num_columns(2).spacing([16.0, 4.0]).striped(true).show(ui, |ui| {
        let mut row = |k: &str, v: String| {
            ui.label(RichText::new(k).color(pal.text_muted));
            ui.label(RichText::new(v).monospace());
            ui.end_row();
        };
        if !n.is_group() {
            row("Unidad", n.unit.clone());
            row("Cantidad", n.quantity.format(r.quantity_decimals, r.strategy));
            row("Precio unitario", n.unit_price.format(r.unit_price_decimals, r.strategy));
            row("Origen del PU", n.price_origin.label().into());
        }
        row("Importe", s.totals().amount(id).format(r.amount_decimals, r.strategy));
        row("Participación", s.totals().share_percent(id).map(|p| format!("{p:.2} %")).unwrap_or_default());
        let path: Vec<String> = {
            let mut v = Vec::new();
            let mut cur = n.parent;
            while let Some(p) = cur {
                if let Some(pn) = doc.budget.get(p) {
                    v.push(format!("{} {}", pn.code, pn.description));
                    cur = pn.parent;
                } else {
                    break;
                }
            }
            v.reverse();
            v
        };
        row("Ubicación", if path.is_empty() { "Primer nivel".into() } else { path.join(" › ") });
        for f in &doc.sheet.fields {
            let key = neodapus_domain::ColumnKey::Custom(f.id);
            let v = match (&f.kind, n.extra.get(&f.id)) {
                (neodapus_domain::CustomFieldKind::Formula { .. }, _) => match s.custom_values().get(id, f.id) {
                    Some(Ok(v)) => v.normalize().to_string(),
                    Some(Err(e)) => format!("#ERROR: {e}"),
                    None => String::new(),
                },
                (_, Some(neodapus_domain::FieldValue::Text(t))) => t.clone(),
                (_, Some(neodapus_domain::FieldValue::Number(v))) => v.normalize().to_string(),
                (_, None) => String::new(),
            };
            row(&column_label(&doc.sheet, key), v);
        }
    });
    if !n.notes.trim().is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new("Notas").strong());
        ui.label(&n.notes);
    }
    ui.add_space(8.0);
    crate::widgets::stage_badge(ui, &pal, neodapus_app::Stage::M1_3)
        .on_hover_text("La matriz de precio unitario del concepto se agrega en M1.3.");
    ui.label(RichText::new("Matriz del precio unitario: disponible en M1.3.").small().color(pal.text_muted));
    if ui.button("Ir al renglón en la hoja").clicked() {
        app.queue.push(crate::actions::Action::SelectNode(id));
    }
}
