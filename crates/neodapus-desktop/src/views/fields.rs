//! La vista Campos (Herramientas › Campos): los de la hoja de presupuesto y, aparte, los de
//! los catálogos ([`super::catalog_fields`]). Una biblioteca solo tiene los segundos.

use egui::RichText;
use neodapus_app::{Command, ProjectStore};
use neodapus_domain::{CustomFieldKind, FieldId, RoundingPolicy};

use crate::app::NeoApp;
use crate::state::FieldDraft;

pub fn show(app: &mut NeoApp, ui: &mut egui::Ui) {
    if app.in_library() {
        return super::catalog_fields::list(app, ui);
    }
    ui.horizontal(|ui| {
        for (part, label, key) in [(false, "De la hoja", "hoja"), (true, "De los catálogos", "catalogos")] {
            let r = ui.selectable_value(&mut app.views.fields.of_catalogs, part, label);
            crate::script::mark(ui.ctx(), format!("campos.parte.{key}"), r.rect);
        }
    });
    ui.separator();
    if app.views.fields.of_catalogs {
        super::catalog_fields::list(app, ui);
    } else {
        sheet_fields(app, ui);
    }
}

fn sheet_fields(app: &mut NeoApp, ui: &mut egui::Ui) {
    let pal = app.palette;
    let Some(s) = app.session.as_ref() else { return };
    let sheet = s.doc().sheet.clone();
    ui.label(
        RichText::new(
            "Campos propios de la obra: se capturan por renglón (texto o número) o se calculan con una fórmula. \
             Cada campo agrega una columna a la hoja.",
        )
        .color(pal.text_muted),
    );
    ui.add_space(4.0);
    let mut edit: Option<FieldId> = None;
    let mut remove: Option<FieldId> = None;
    if sheet.fields.is_empty() {
        ui.label(RichText::new("La hoja no tiene campos personalizados.").color(pal.text_muted));
    } else {
        egui::Grid::new("fields_list").num_columns(4).striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
            ui.strong("Nombre");
            ui.strong("Tipo");
            ui.strong("Detalle");
            ui.strong("");
            ui.end_row();
            for f in &sheet.fields {
                ui.label(&f.name);
                ui.label(f.kind.label());
                ui.label(match &f.kind {
                    CustomFieldKind::Text => String::new(),
                    CustomFieldKind::Number { decimals } => format!("{decimals} decimales"),
                    CustomFieldKind::Formula { expression, decimals, sum_in_groups } => format!(
                        "= {expression} · {decimals} dec.{}",
                        if *sum_in_groups { " · suma en agrupadores" } else { "" }
                    ),
                });
                ui.horizontal(|ui| {
                    if ui.small_button("Modificar").clicked() {
                        edit = Some(f.id);
                    }
                    if ui.small_button("Eliminar").clicked() {
                        remove = Some(f.id);
                    }
                });
                ui.end_row();
            }
        });
    }
    if let Some(id) = edit
        && let Some(f) = sheet.field(id)
    {
        app.views.fields.draft = FieldDraft::from_field(f);
    }
    if let Some(id) = remove {
        let name = sheet.field(id).map(|f| f.name.clone()).unwrap_or_default();
        if app.execute(Command::RemoveField { id }).is_some() {
            app.log.success(format!("Campo «{name}» eliminado con sus valores. Ctrl+Z para deshacer."));
        }
    }
    ui.separator();
    let d = &mut app.views.fields.draft;
    ui.label(RichText::new(if d.editing.is_some() { "Modificar campo" } else { "Campo nuevo" }).strong());
    egui::Grid::new("field_form").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label("Nombre");
        ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(260.0).hint_text("p. ej. Peso kg"));
        ui.end_row();
        ui.label("Tipo");
        ui.horizontal(|ui| {
            ui.radio_value(&mut d.kind, 0, "Texto");
            ui.radio_value(&mut d.kind, 1, "Número");
            ui.radio_value(&mut d.kind, 2, "Calculado (fórmula)");
        });
        ui.end_row();
        if d.kind != 0 {
            ui.label("Decimales");
            ui.add(egui::DragValue::new(&mut d.decimals).range(0..=RoundingPolicy::MAX_DECIMALS));
            ui.end_row();
        }
        if d.kind == 2 {
            ui.label("Fórmula");
            ui.add(
                egui::TextEdit::singleline(&mut d.expression)
                    .desired_width(360.0)
                    .hint_text("cantidad * [Peso kg]")
                    .font(egui::TextStyle::Monospace),
            );
            ui.end_row();
            ui.label("");
            ui.checkbox(&mut d.sum_in_groups, "Sumar en los agrupadores");
            ui.end_row();
        }
    });
    if d.kind == 2 {
        ui.label(
            RichText::new(
                "Use cantidad, pu, importe y campos numéricos entre corchetes; + − × ÷, paréntesis y \
                 redondear(x, n), abs, min, max.",
            )
            .small()
            .color(pal.text_muted),
        );
        if !d.expression.trim().is_empty()
            && let Err(e) = neodapus_calc::check_formula(&sheet, &d.expression)
        {
            ui.colored_label(pal.error, e.to_string());
        }
    }
    let mut save = false;
    let mut clear = false;
    let mut import = false;
    ui.horizontal(|ui| {
        if ui.button(if d.editing.is_some() { "Guardar cambios" } else { "Agregar campo" }).clicked() {
            save = true;
        }
        if ui.button("Limpiar").clicked() {
            clear = true;
        }
        ui.separator();
        if ui.button("Importar campos de otra obra…").clicked() {
            import = true;
        }
    });
    if save {
        let d = app.views.fields.draft.clone();
        let cmd = match d.editing {
            None => neodapus_app::fields::add_field(&sheet, &d.name, d.kind()).map(|(c, _)| c),
            Some(id) => neodapus_app::fields::update_field(&sheet, id, &d.name, d.kind()),
        };
        match cmd {
            Ok(c) => {
                if app.execute(c).is_some() {
                    app.log.success(format!("Campo «{}» guardado.", d.name.trim()));
                    app.views.fields.draft = FieldDraft::default();
                }
            }
            Err(e) => app.log.error(e.to_string()),
        }
    }
    if clear {
        app.views.fields.draft = FieldDraft::default();
    }
    if import && let Some(path) = pick_project() {
        import_from(app, &path);
    }
    for line in &app.views.fields.import_report {
        ui.label(RichText::new(line).small().color(pal.text_muted));
    }
}

fn pick_project() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .set_title("Importar campos de otra obra")
        .add_filter("Obra de NEODAPUS", &[neodapus_app::PROJECT_FILE_EXTENSION])
        .pick_file()
}

/// Importa los campos de la obra en `path` (también lo usa el recorrido automático).
pub fn import_from(app: &mut NeoApp, path: &std::path::Path) {
    let Some(s) = app.session.as_ref() else { return };
    let target = s.doc().sheet.clone();
    let report = match app.store.peek(path) {
        Err(e) => vec![format!("No se pudo leer {}: {e}", path.display())],
        Ok(other) => match neodapus_app::fields::import_fields(&target, other.sheet()) {
            Err(e) => vec![e.to_string()],
            Ok(r) => {
                let mut lines = Vec::new();
                if let Some(cmd) = r.command
                    && app.execute(cmd).is_some()
                {
                    lines.push(format!("Importados: {}.", r.imported.join(", ")));
                } else if r.imported.is_empty() {
                    lines.push("No había campos nuevos que importar.".into());
                }
                lines.extend(r.skipped.into_iter().map(|s| format!("Omitido {s}.")));
                lines
            }
        },
    };
    for l in &report {
        app.log.info(format!("Importar campos: {l}"));
    }
    app.views.fields.import_report = report;
}
