//! Búsqueda global en la obra (presupuesto y catálogos).

use neodapus_domain::{NodeId, ResourceId, ResourceKind, ResourceStatus};

use crate::document::ProjectDocument;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HitTarget {
    Node(NodeId),
    Resource(ResourceKind, ResourceId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchHit {
    pub target: HitTarget,
    pub code: String,
    pub description: String,
    pub context: String,
}

/// Normaliza texto para comparar sin distinguir mayúsculas ni acentos. Al escribir en un
/// buscador se hace con cada recurso, así que lo común no pasa por las tablas de Unicode.
pub fn normalize(s: &str) -> String {
    if s.is_ascii() {
        return s.to_ascii_lowercase();
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii() {
            out.push(c.to_ascii_lowercase());
            continue;
        }
        out.extend(c.to_lowercase().map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            other => other,
        }));
    }
    out
}

/// `true` si todas las palabras de `query` aparecen en `haystack`.
pub fn matches(query: &str, haystack: &str) -> bool {
    let hay = normalize(haystack);
    normalize(query).split_whitespace().all(|w| hay.contains(w))
}

/// Busca en claves y descripciones. Devuelve como máximo `limit` resultados. Los
/// recursos inactivos y homologados solo salen con `include_inactive` (§4.5).
pub fn search(doc: &ProjectDocument, query: &str, limit: usize, include_inactive: bool) -> Vec<SearchHit> {
    let mut out = Vec::new();
    if query.trim().is_empty() {
        return out;
    }
    for id in doc.budget.preorder() {
        let Some(n) = doc.budget.get(id) else { continue };
        if matches(query, &format!("{} {}", n.code, n.description)) {
            out.push(SearchHit {
                target: HitTarget::Node(id),
                code: n.code.clone(),
                description: n.description.clone(),
                context: if n.is_group() {
                    "Presupuesto · agrupador".into()
                } else {
                    "Presupuesto · concepto".into()
                },
            });
            if out.len() >= limit {
                return out;
            }
        }
    }
    let resources = doc.catalog.resources.all().iter();
    for r in resources.filter(|r| include_inactive || r.status == ResourceStatus::Active) {
        if matches(query, &format!("{} {} {}", r.code, r.user_code, r.description)) {
            out.push(SearchHit {
                target: HitTarget::Resource(r.kind, r.id),
                code: r.code.clone(),
                description: r.description.clone(),
                context: if r.status == ResourceStatus::Active {
                    format!("Catálogo · {}", r.kind.catalog_label())
                } else {
                    let by = doc.catalog.replacement_text(r).map(|t| format!(": {t}")).unwrap_or_default();
                    format!("Catálogo · {} · {}{by}", r.kind.catalog_label(), r.status.label().to_lowercase())
                },
            });
            if out.len() >= limit {
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accent_and_case_insensitive_multiword() {
        assert!(matches("excavacion MANO", "Excavación a mano en terreno"));
        assert!(!matches("excavación máquina", "Excavación a mano"));
    }

    #[test]
    fn the_quick_way_reads_the_same() {
        // Letra por letra, sin atajos.
        let slow = |s: &str| -> String {
            let plain = |c| match c {
                'á' | 'à' | 'ä' => 'a',
                'é' | 'è' | 'ë' => 'e',
                'í' | 'ì' | 'ï' => 'i',
                'ó' | 'ò' | 'ö' => 'o',
                'ú' | 'ù' | 'ü' => 'u',
                other => other,
            };
            s.chars().flat_map(char::to_lowercase).map(plain).collect()
        };
        let every: String = (0..=0x24F).filter_map(char::from_u32).collect();
        for t in ["", "CABLE thw-ls 12 AWG", "Tubo ÁÉÍÓÚ Ñandú Ü", "İstanbul ß ΣΑΣ", &every] {
            assert_eq!(normalize(t), slow(t), "{t}");
        }
    }

    #[test]
    fn search_finds_nodes_and_resources() {
        let doc = crate::demo::demo_document();
        let hits = search(&doc, "cemento", 50, false);
        assert!(hits.iter().any(|h| matches!(h.target, HitTarget::Resource(..))));
        // Un inactivo no sale por omisión; se puede pedir.
        let mut doc = doc;
        let id = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-001").unwrap();
        let mut r = doc.catalog.resources.get(id).unwrap().clone();
        (r.status, r.user_code) = (ResourceStatus::Inactive, "ALTERNA-9".into());
        doc.catalog.replace_resource(r).unwrap();
        let found = |all| {
            let hits = search(&doc, "alterna-9", 50, all);
            hits.iter().map(|h| (h.target.clone(), h.context.contains("inactivo"))).collect::<Vec<_>>()
        };
        assert_eq!(found(false), []);
        assert_eq!(found(true), [(HitTarget::Resource(ResourceKind::Material, id), true)]);
        assert!(search(&doc, "   ", 10, true).is_empty());
        assert!(search(&doc, "01", 3, false).len() <= 3);
    }
}
