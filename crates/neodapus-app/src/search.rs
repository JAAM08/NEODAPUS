//! Búsqueda global en la obra (presupuesto y catálogos).

use neodapus_domain::{NodeId, ResourceId, ResourceKind};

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

/// Normaliza texto para comparar sin distinguir mayúsculas ni acentos.
pub fn normalize(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            other => other,
        })
        .collect()
}

/// `true` si todas las palabras de `query` aparecen en `haystack`.
pub fn matches(query: &str, haystack: &str) -> bool {
    let hay = normalize(haystack);
    normalize(query).split_whitespace().all(|w| hay.contains(w))
}

/// Busca en claves y descripciones. Devuelve como máximo `limit` resultados.
pub fn search(doc: &ProjectDocument, query: &str, limit: usize) -> Vec<SearchHit> {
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
    for r in doc.catalog.resources.all() {
        if matches(query, &format!("{} {}", r.code, r.description)) {
            out.push(SearchHit {
                target: HitTarget::Resource(r.kind, r.id),
                code: r.code.clone(),
                description: r.description.clone(),
                context: format!("Catálogo · {}", r.kind.catalog_label()),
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
    fn search_finds_nodes_and_resources() {
        let doc = crate::demo::demo_document();
        let hits = search(&doc, "cemento", 50);
        assert!(hits.iter().any(|h| matches!(h.target, HitTarget::Resource(..))));
        assert!(search(&doc, "   ", 10).is_empty());
        assert!(search(&doc, "01", 3).len() <= 3);
    }
}
