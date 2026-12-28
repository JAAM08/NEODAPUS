//! Lo que acompaña a un recurso que se copia, se envía o se compara con otro archivo: sus
//! documentos y los valores de sus campos personalizados (`docs/PLAN_M1.2.8.md` §4.6 y
//! decisiones 4, 22 y 23). Qué pasa y por qué lo dice [`neodapus_app::carry`].

use egui::RichText;
use neodapus_app::carry::{self, DocumentTotals, FieldReport};
use neodapus_domain::attachments::size_text;
use neodapus_domain::{Catalog, ResourceId, ResourceKind};

use super::resource::capitalized;
use crate::script::mark;
use crate::theme::Palette;

/// Lo que se pidió en este cuadro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// «Traer sus documentos».
    Documents(bool),
    /// Ver los campos en lugar del renglón elegido.
    ShowFields(bool),
    /// A qué campo va uno de ese archivo, o ninguno.
    Choose { source: usize, field: u64, kind: ResourceKind, to: Option<u64> },
    /// Abrir «Importar definiciones…» con los que faltan de ese archivo.
    Import(usize),
}

/// El renglón con la casilla de los documentos y el botón de los campos.
pub fn line(
    ui: &mut egui::Ui,
    pal: &Palette,
    key: &str,
    documents: Option<(DocumentTotals, bool)>,
    reports: &[FieldReport],
    shown: bool,
) -> Option<Asked> {
    let documents = documents.filter(|(t, _)| t.count > 0);
    if documents.is_none() && reports.is_empty() {
        return None;
    }
    let mut asked = None;
    ui.horizontal(|ui| {
        if let Some((t, on)) = documents {
            let mut on = on;
            let what = if t.count == 1 { "1 documento".into() } else { format!("{} documentos", t.count) };
            let r = ui.checkbox(&mut on, format!("Traer sus documentos: {what}, {}", size_text(t.bytes)));
            mark(ui.ctx(), format!("{key}.documentos"), r.rect);
            let tip = "Copia los documentos de los recursos que entran como nuevos. No lleva los de su proveedor ni \
                       los de sus cotizaciones";
            if r.on_hover_text(tip).changed() {
                asked = Some(Asked::Documents(on));
            }
        }
        if !reports.is_empty() {
            let stays: usize = reports.iter().flat_map(|r| &r.stays).map(|(_, n)| n).sum();
            let passes: usize = reports.iter().map(|r| r.passes).sum();
            let count =
                |n: usize, one: &str, many: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {many}") };
            let text = match (passes, stays) {
                (p, 0) => format!("Campos: {}", count(p, "valor pasa", "valores pasan")),
                (0, s) => format!("Campos: {}", count(s, "valor no pasa", "valores no pasan")),
                (p, s) => {
                    format!("Campos: {} y {}", count(p, "valor pasa", "valores pasan"), count(s, "no pasa", "no pasan"))
                }
            };
            let text = RichText::new(text).color(if stays > 0 { pal.warn } else { pal.text });
            let r = ui.add(egui::Button::selectable(shown, text));
            mark(ui.ctx(), format!("{key}.campos"), r.rect);
            if r.on_hover_text("Ver campo por campo cuáles pasan, cuáles no y por qué").clicked() {
                asked = Some(Asked::ShowFields(!shown));
            }
        }
    });
    if let Some(why) = documents.filter(|(_, on)| *on).and_then(|(t, _)| t.too_big()) {
        let r = ui.label(RichText::new(format!("{}. Desmarque la casilla.", capitalized(&why))).color(pal.error));
        mark(ui.ctx(), format!("{key}.documentos.no_caben"), r.rect);
    }
    asked
}

/// Campo por campo: cuántos valores pasan, cuáles no y por qué, y a dónde van. `names` son
/// los archivos de donde vienen.
pub fn fields(
    ui: &mut egui::Ui,
    pal: &Palette,
    key: &str,
    here: &Catalog,
    names: &[&str],
    reports: &[FieldReport],
) -> Option<Asked> {
    let mut asked = None;
    ui.label(
        "Copiar valores no crea ni cambia campos. El que no coincide sin duda no pasa, salvo que usted elija a cuál va.",
    );
    for (source, name) in names.iter().enumerate() {
        let own: Vec<&FieldReport> = reports.iter().filter(|r| r.source == source).collect();
        if own.is_empty() {
            continue;
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("De «{name}»")).strong());
            if own.iter().any(|r| r.missing) {
                let r = ui.small_button("Importar definiciones…");
                mark(ui.ctx(), format!("{key}.importar"), r.rect);
                let tip = "Crea en el archivo que recibe los campos que falten y que usted elija. Es otra operación, \
                           con su propia confirmación";
                if r.on_hover_text(tip).clicked() {
                    asked = Some(Asked::Import(source));
                }
            }
        });
        let width = ui.available_width();
        egui::Grid::new((key, "campos", source)).num_columns(4).striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
            for h in ["Campo", "Pasan", "No pasan", "A qué campo va"] {
                ui.label(RichText::new(h).small().color(pal.text_muted));
            }
            ui.end_row();
            for r in own {
                let kind = r.kind.label();
                ui.vertical(|ui| {
                    ui.set_width((width * 0.24).max(150.0));
                    ui.add(egui::Label::new(&r.name).truncate()).on_hover_text(&r.name);
                    ui.label(RichText::new(kind).small().color(pal.text_muted));
                });
                ui.label(r.passes.to_string());
                ui.vertical(|ui| {
                    ui.set_width((width * 0.40).max(220.0));
                    let all: Vec<String> = r.stays.iter().map(|(why, n)| format!("{n}: {why}")).collect();
                    for (i, text) in all.iter().take(3).enumerate() {
                        let l = ui.add(egui::Label::new(RichText::new(text).color(pal.warn)).wrap());
                        mark(ui.ctx(), format!("{key}.motivo.{}.{i}", r.name), l.rect);
                    }
                    if all.len() > 3 {
                        let more = RichText::new(format!("y {} motivos más", all.len() - 3)).small();
                        ui.label(more).on_hover_text(all.join("\n"));
                    }
                });
                if let Some(to) = destination(ui, key, here, r) {
                    asked = Some(Asked::Choose { source, field: r.field, kind: r.kind, to });
                }
                ui.end_row();
            }
        });
    }
    asked
}

/// A qué campo va: si coincide solo se dice; si no, se elige.
fn destination(ui: &mut egui::Ui, key: &str, here: &Catalog, r: &FieldReport) -> Option<Option<u64>> {
    let title = |id: u64| here.fields.get(id).map(|f| f.title()).unwrap_or_default();
    if r.stays.is_empty() && r.chosen.is_none() {
        ui.label(r.to.map(title).unwrap_or_default());
        return None;
    }
    let choices = carry::choices(here, r.kind);
    if choices.is_empty() {
        ui.label("No hay campos para esa naturaleza");
        return None;
    }
    let mut value = r.chosen;
    let shown = match (r.chosen, r.to) {
        (Some(id), _) | (None, Some(id)) => title(id),
        _ if r.asks => "Elija a qué campo va".into(),
        _ => "Ninguno".into(),
    };
    let name = format!("{key}.destino.{}.{}", r.name, r.kind.key());
    let list = egui::ComboBox::from_id_salt(&name).selected_text(shown).width(190.0).show_ui(ui, |ui| {
        let none = ui.selectable_value(&mut value, None, "Sin elegir");
        mark(ui.ctx(), format!("{key}.destino.sin_elegir"), none.rect);
        for f in choices {
            let l = ui.selectable_value(&mut value, Some(f.id), format!("{} · {}", f.title(), f.kind.label()));
            mark(ui.ctx(), format!("{key}.destino.a.{}", f.name), l.rect);
        }
    });
    mark(ui.ctx(), name, list.response.rect);
    (value != r.chosen).then_some(value)
}

/// Los documentos que tiene cada lado, sin compararlos.
pub fn both_lists(ui: &mut egui::Ui, pal: &Palette, key: &str, sides: [(&str, &Catalog, Option<ResourceId>); 2]) {
    let lists = sides.map(|(title, c, id)| (title, id.map(|id| carry::listed(c, id)).unwrap_or_default()));
    if lists.iter().all(|(_, l)| l.is_empty()) {
        return;
    }
    ui.add_space(6.0);
    ui.label(RichText::new("Documentos").strong());
    ui.columns(2, |cols| {
        for (ui, (at, (title, list))) in cols.iter_mut().zip(lists.iter().enumerate()) {
            let count = match list.len() {
                0 => "ninguno".into(),
                1 => "1 documento".into(),
                n => format!("{n} documentos"),
            };
            let r = ui.add(egui::Label::new(RichText::new(format!("{title}: {count}")).small()).truncate());
            mark(ui.ctx(), format!("{key}.documentos.{at}"), r.rect);
            for (name, description, size) in list {
                let text = match description.replace('\n', " ") {
                    d if d.is_empty() => format!("{name} · {}", size_text(*size)),
                    d => format!("{name} · {} · {d}", size_text(*size)),
                };
                ui.add(egui::Label::new(&text).truncate()).on_hover_text(&text);
            }
        }
    });
    let text = "No se compara su contenido: el mismo nombre o la misma cantidad no quiere decir que sean los mismos.";
    let r = ui.label(RichText::new(text).small().color(pal.text_muted));
    mark(ui.ctx(), format!("{key}.documentos.nota"), r.rect);
}
