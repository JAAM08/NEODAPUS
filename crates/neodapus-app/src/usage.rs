//! Consulta de utilización de un recurso (`docs/DISEÑO_M1.2.md` §9.4).
//!
//! En M1.2 no hay usos reales: las matrices llegan con M1.3, que registrará su
//! fuente sobre las composiciones. Aquí está el contrato, la fuente vacía con que
//! trabaja el programa y una simulada que solo usan las pruebas y el recorrido
//! automático.
//!
//! Homologar mueve los usos de los sustituidos al que se queda. Cuáles se movieron se
//! escribe en el registro ([`encode_moved`]), y con eso se regresan. Una versión del
//! presupuesto no cambia nunca (D‑032): sus usos no se mueven.

use std::collections::BTreeMap;
use std::fmt;

use neodapus_domain::text::natural_cmp;
use neodapus_domain::{AttachmentOwner, Money, NodeId, Quantity, ResourceId, ResourceKind, VersionId};
use rust_decimal::Decimal;

use crate::document::ProjectDocument;

/// Dónde se usa un recurso.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum UseSite {
    /// Componente de una matriz o de otro compuesto.
    MatrixComponent { matrix: ResourceId },
    /// Matriz de un concepto del presupuesto.
    ConceptMatrix { node: NodeId },
    /// Guardado en una versión del presupuesto.
    Version { version: VersionId },
}

/// Referencia viva a un recurso (RN‑43).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceUse {
    pub site: UseSite,
    /// Cantidad del recurso en ese lugar.
    pub quantity: Option<Quantity>,
    /// Rendimiento.
    pub yield_: Option<Decimal>,
    /// Total del recurso en ese lugar.
    pub amount: Option<Money>,
    /// `true` si es de una versión y no de la obra de trabajo.
    pub historical: bool,
}

impl ResourceUse {
    pub fn at(site: UseSite) -> Self {
        let historical = matches!(site, UseSite::Version { .. });
        Self { site, quantity: None, yield_: None, amount: None, historical }
    }
}

/// Los lugares de donde se movieron usos, como se guardan en el registro.
pub fn encode_moved(sites: &[UseSite]) -> String {
    let one = |s: &UseSite| match s {
        UseSite::MatrixComponent { matrix } => format!("{{\"matriz\":{}}}", matrix.0),
        UseSite::ConceptMatrix { node } => format!("{{\"concepto\":{}}}", node.0),
        UseSite::Version { version } => format!("{{\"version\":{}}}", version.0),
    };
    format!("[{}]", sites.iter().map(one).collect::<Vec<_>>().join(","))
}

/// Lee lo que escribió [`encode_moved`]. Lo que no conoce lo deja fuera.
pub fn decode_moved(text: &str) -> Vec<UseSite> {
    let inner = text.trim().trim_start_matches('[').trim_end_matches(']');
    let one = |x: &str| {
        let (key, id) = x.trim().trim_start_matches('{').trim_end_matches('}').split_once(':')?;
        let id: u64 = id.trim().parse().ok()?;
        Some(match key.trim().trim_matches('"') {
            "matriz" => UseSite::MatrixComponent { matrix: ResourceId(id) },
            "concepto" => UseSite::ConceptMatrix { node: NodeId(id) },
            "version" => UseSite::Version { version: VersionId(id) },
            _ => return None,
        })
    };
    inner.split(',').filter_map(one).collect()
}

/// Un uso, con lo que se ve de él en «Matrices donde se usa» (diseño §6.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseRow {
    pub what: ResourceUse,
    /// Matriz, concepto o el nombre de la versión.
    pub place: String,
    /// Es un recurso compuesto: lleva «+» en la columna C.
    pub compound: bool,
    pub code: String,
    pub kind: String,
    pub description: String,
    pub unit: String,
}

/// Dónde se usa un recurso, con los datos de cada lugar. Primero lo de la obra de trabajo.
pub fn rows(doc: &ProjectDocument, usage: &dyn UsageSource, id: ResourceId) -> Vec<UseRow> {
    let gone = || (String::new(), String::new(), "Ya no está en la obra".to_string(), String::new(), false);
    let one = |what: ResourceUse| {
        let (place, (code, kind, description, unit, compound)) = match what.site {
            UseSite::MatrixComponent { matrix } => {
                let m = doc.catalog.resources.get(matrix).map(|m| {
                    let compound = m.is_compound || m.kind == ResourceKind::Matrix;
                    (m.code.clone(), m.kind.label().into(), m.description.clone(), m.unit.clone(), compound)
                });
                ("Matriz".to_string(), m.unwrap_or_else(gone))
            }
            UseSite::ConceptMatrix { node } => {
                let n = doc.budget.get(node);
                let n = n.map(|n| (n.code.clone(), "Concepto".into(), n.description.clone(), n.unit.clone(), false));
                ("Concepto".to_string(), n.unwrap_or_else(gone))
            }
            UseSite::Version { version } => {
                let v = doc.versions.get(version);
                let v = v.map(|v| (String::new(), "Versión".into(), v.name.clone(), String::new(), false));
                ("Versión".to_string(), v.unwrap_or_else(gone))
            }
        };
        UseRow { what, place, compound, code, kind, description, unit }
    };
    let mut out: Vec<UseRow> = usage.uses(doc, id).into_iter().map(one).collect();
    out.sort_by(|a, b| {
        a.what
            .historical
            .cmp(&b.what.historical)
            .then_with(|| natural_cmp(&a.code, &b.code))
            .then(a.what.site.cmp(&b.what.site))
    });
    out
}

/// Lo que sí hay de un recurso aunque no se use: historial, cotizaciones, documentos y liga.
pub fn also_has(doc: &ProjectDocument, id: ResourceId) -> Vec<String> {
    let c = &doc.catalog;
    let count = |n: usize, one: &str, many: &str| match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        n => Some(format!("{n} {many}")),
    };
    let prices = c.prices.of(id).map_or(0, |h| h.records().len());
    let quotes = c.quote_lines.all().iter().filter(|l| l.resource == id).count();
    let files = c.attachments.all().iter().filter(|a| a.owner == AttachmentOwner::Resource(id)).count();
    let link = c.resources.get(id).and_then(|r| r.origin.as_ref());
    [
        count(prices, "registro en su historial de precios", "registros en su historial de precios"),
        count(quotes, "renglón de cotización", "renglones de cotización"),
        count(files, "documento adjunto", "documentos adjuntos"),
        link.map(|o| format!("liga con la biblioteca «{}»", o.library_name)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Quién sabe dónde se usa cada recurso.
pub trait UsageSource: fmt::Debug + Send + Sync {
    /// Los usos de un recurso como está la obra ahora: los de un sustituido ya son del que
    /// se quedó, y al revertir regresan.
    fn uses(&self, doc: &ProjectDocument, id: ResourceId) -> Vec<ResourceUse>;

    /// Los que se mueven si se homologa: los de la obra de trabajo.
    fn movable(&self, doc: &ProjectDocument, id: ResourceId) -> Vec<ResourceUse> {
        self.uses(doc, id).into_iter().filter(|u| !u.historical).collect()
    }
}

/// Sin usos: la fuente del programa hasta M1.3.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoUsage;

impl UsageSource for NoUsage {
    fn uses(&self, _: &ProjectDocument, _: ResourceId) -> Vec<ResourceUse> {
        Vec::new()
    }
}

/// Usos inventados para las pruebas y el recorrido automático. Dicen de qué recurso era
/// cada uno al principio; las homologaciones vigentes de la obra dicen de quién es ahora.
#[derive(Clone, Debug, Default)]
pub struct SimulatedUsage(pub BTreeMap<ResourceId, Vec<ResourceUse>>);

impl SimulatedUsage {
    /// A quién se movió un uso: sigue a las homologaciones vigentes, en el orden en que se
    /// hicieron.
    fn holder(doc: &ProjectDocument, first: ResourceId, site: UseSite) -> ResourceId {
        let live = doc.catalog.merges.all().iter().filter(|m| m.is_live());
        live.fold(first, |now, m| {
            let moved = m.sources.iter().any(|s| s.resource == now && decode_moved(&s.moved_uses).contains(&site));
            if moved { m.target } else { now }
        })
    }
}

impl UsageSource for SimulatedUsage {
    fn uses(&self, doc: &ProjectDocument, id: ResourceId) -> Vec<ResourceUse> {
        let all = self.0.iter().flat_map(|(first, list)| list.iter().map(move |u| (*first, u)));
        all.filter(|(first, u)| Self::holder(doc, *first, u.site) == id).map(|(_, u)| u.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moved_uses_are_read_as_written() {
        let sites = [
            UseSite::MatrixComponent { matrix: ResourceId(7) },
            UseSite::ConceptMatrix { node: NodeId(3) },
            UseSite::Version { version: VersionId(1) },
        ];
        assert_eq!(decode_moved(&encode_moved(&sites)), sites);
        assert_eq!(encode_moved(&[]), "[]");
        for odd in ["", "[]", "[{\"uso\": 1}]", "no es json", "[{\"matriz\":-1}]"] {
            assert_eq!(decode_moved(odd), [], "{odd}");
        }
    }
}
