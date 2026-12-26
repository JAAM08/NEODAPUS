//! Buscador de recursos en los catálogos (manual OPUS, págs. 61 a 65; diseño §6.4).
//! Aquí, lo que se busca en un catálogo; [`crate::sources`] lo busca en varios archivos.

use neodapus_calc::CostTable;
use neodapus_domain::text::fold;
use neodapus_domain::{Catalog, Resource, ResourceColumn, ResourceId, ResourceKind, ResourceStatus, ResourceSubkind};

use crate::resource_list::{self, FamilyFilter};

/// Dónde se busca (pág. 65); la clave de usuario es de NEODAPUS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SearchField {
    #[default]
    Description,
    Code,
    CodeAndDescription,
    UserCode,
}

impl SearchField {
    /// En el orden de Alt+1 a Alt+4.
    pub const ALL: [SearchField; 4] = [Self::Description, Self::Code, Self::CodeAndDescription, Self::UserCode];

    pub fn label(self) -> &'static str {
        match self {
            Self::Description => "Descripción",
            Self::Code => "Clave",
            Self::CodeAndDescription => "Clave y descripción",
            Self::UserCode => "Clave de usuario",
        }
    }

    fn texts(self, r: &Resource) -> Vec<String> {
        match self {
            Self::Description => vec![fold(&r.description)],
            Self::Code => vec![fold(&r.code)],
            Self::CodeAndDescription => vec![fold(&r.code), fold(&r.description)],
            Self::UserCode => vec![fold(&r.user_code)],
        }
    }
}

/// Lo que se pide al buscador.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResourceQuery {
    pub text: String,
    pub field: SearchField,
    /// La primera palabra debe estar al inicio del campo (pág. 64). Con «al menos una
    /// palabra», el campo empieza con cualquiera de ellas.
    pub at_start: bool,
    /// Basta una de las palabras (pág. 65).
    pub any_word: bool,
    pub kind: Option<ResourceKind>,
    pub subkind: Option<ResourceSubkind>,
    pub family: FamilyFilter,
    /// Los inactivos solo salen si se piden (§4.5).
    pub inactive: bool,
}

impl ResourceQuery {
    fn accepts_text(&self, words: &[String], r: &Resource) -> bool {
        let texts = self.field.texts(r);
        let has = |w: &String| texts.iter().any(|t| t.contains(w.as_str()));
        let starts = |w: &String| texts.iter().any(|t| t.trim_start().starts_with(w.as_str()));
        match (words, self.any_word, self.at_start) {
            ([], ..) => true,
            (_, true, true) => words.iter().any(starts),
            (_, true, false) => words.iter().any(has),
            ([first, rest @ ..], false, true) => starts(first) && rest.iter().all(has),
            (_, false, false) => words.iter().all(has),
        }
    }
}

/// Los recursos que cumplen, sin ordenar.
pub(crate) fn matching<'a>(
    catalog: &'a Catalog,
    q: &ResourceQuery,
    words: &[String],
) -> impl Iterator<Item = &'a Resource> {
    catalog
        .resources
        .all()
        .iter()
        .filter(|r| match r.status {
            ResourceStatus::Active => true,
            ResourceStatus::Inactive => q.inactive,
            ResourceStatus::Merged => false,
        })
        .filter(|r| q.kind.is_none_or(|k| r.kind == k) && q.subkind.is_none_or(|s| r.subkind == Some(s)))
        .filter(|r| q.family.accepts(catalog, r.family))
        .filter(|r| q.accepts_text(words, r))
}

pub(crate) fn words(text: &str) -> Vec<String> {
    fold(text).split_whitespace().map(str::to_string).collect()
}

/// Recursos que cumplen, ordenados. Sin texto salen todos los que pasan los filtros. Un
/// homologado no sale nunca: se usa el que lo sustituye.
pub fn search(
    catalog: &Catalog,
    costs: &CostTable,
    q: &ResourceQuery,
    sort: &[(ResourceColumn, bool)],
) -> Vec<ResourceId> {
    let mut found: Vec<&Resource> = matching(catalog, q, &words(&q.text)).collect();
    resource_list::sort(catalog, costs, &mut found, sort);
    found.into_iter().map(|r| r.id).collect()
}

#[cfg(test)]
mod tests {
    use neodapus_domain::RoundingStrategy;

    use super::*;
    use crate::command::Command;

    /// La misma consulta escrita de otra forma: carácter por carácter y sin compartir nada.
    fn reference(catalog: &Catalog, q: &ResourceQuery) -> Vec<ResourceId> {
        let plain = |s: &str| -> String {
            let map = |c: char| match c {
                'á' => 'a',
                'é' => 'e',
                'í' => 'i',
                'ó' => 'o',
                'ú' | 'ü' => 'u',
                'ñ' => 'n',
                c => c,
            };
            s.to_lowercase().chars().map(map).collect()
        };
        let mut out = Vec::new();
        for r in catalog.resources.all() {
            if r.status == ResourceStatus::Merged || (r.status == ResourceStatus::Inactive && !q.inactive) {
                continue;
            }
            if (q.kind.is_some() && q.kind != Some(r.kind)) || (q.subkind.is_some() && q.subkind != r.subkind) {
                continue;
            }
            let own = r.family.and_then(|f| catalog.families.get(f));
            let in_family = match q.family {
                FamilyFilter::All => true,
                FamilyFilter::None => own.is_none(),
                FamilyFilter::Family(f) => own.is_some_and(|x| x.id == f || x.parent == Some(f)),
                FamilyFilter::OnlyFamily(f) | FamilyFilter::Subfamily(f) => own.is_some_and(|x| x.id == f),
            };
            if !in_family {
                continue;
            }
            let fields: Vec<String> = match q.field {
                SearchField::Description => vec![plain(&r.description)],
                SearchField::Code => vec![plain(&r.code)],
                SearchField::UserCode => vec![plain(&r.user_code)],
                SearchField::CodeAndDescription => vec![plain(&r.code), plain(&r.description)],
            };
            let text = plain(&q.text);
            let mut hits = Vec::new();
            for (i, w) in text.split(' ').filter(|w| !w.is_empty()).enumerate() {
                let position = fields.iter().filter_map(|f| f.find(w)).min();
                let needs_start = q.at_start && (i == 0 || q.any_word);
                hits.push(position.is_some_and(|p| p == 0 || !needs_start));
            }
            let ok = hits.is_empty()
                || if q.any_word { hits.contains(&true) } else { hits.iter().filter(|h| !**h).count() == 0 };
            if ok {
                out.push(r.id);
            }
        }
        out
    }

    fn sample() -> crate::document::ProjectDocument {
        let mut doc = crate::demo::demo_document();
        let parent = doc.catalog.families.find(None, "Eléctrico").unwrap();
        let sub = Command::AddFamily { parent: Some(parent), name: "Conductores".into() };
        sub.apply(&mut doc).unwrap();
        let sub = doc.catalog.families.find(Some(parent), "Conductores").unwrap();
        let set = |doc: &mut crate::document::ProjectDocument, code: &str, f: &dyn Fn(&mut Resource)| {
            let id = doc.catalog.resources.find_code(ResourceKind::Material, code).unwrap();
            let mut r = doc.catalog.resources.get(id).unwrap().clone();
            f(&mut r);
            doc.catalog.replace_resource(r).unwrap();
        };
        set(&mut doc, "MAT-007", &|r| (r.family, r.user_code) = (Some(sub), "CABLE 12".into()));
        set(&mut doc, "MAT-002", &|r| r.status = ResourceStatus::Inactive);
        let by = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-004");
        set(&mut doc, "MAT-003", &|r| (r.status, r.merged_into) = (ResourceStatus::Merged, by));
        set(&mut doc, "MAT-001", &|r| {
            (r.subkind, r.user_code) = (Some(ResourceSubkind::MaterialConsumable), "cemento".into());
        });
        doc
    }

    #[test]
    fn every_combination_matches_the_reference_query() {
        let doc = sample();
        let c = &doc.catalog;
        let costs = CostTable::compute(c, RoundingStrategy::HalfAwayFromZero);
        let parent = c.families.find(None, "Eléctrico").unwrap();
        let families = [
            FamilyFilter::All,
            FamilyFilter::None,
            FamilyFilter::Family(parent),
            FamilyFilter::OnlyFamily(parent),
            FamilyFilter::Subfamily(c.families.find(Some(parent), "Conductores").unwrap()),
        ];
        let kinds = [None, Some(ResourceKind::Material), Some(ResourceKind::Labor), Some(ResourceKind::Matrix)];
        let subkinds = [None, Some(ResourceSubkind::MaterialConsumable), Some(ResourceSubkind::EquipmentHourly)];
        let texts = ["", "de", "CABLE 12", "electrico oficial", "mat-00 cable", "12 cable", "concreto  río", "zz de"];
        let (mut tried, mut found) = (0, 0);
        for text in texts {
            for field in SearchField::ALL {
                for (at_start, any_word) in [(false, false), (false, true), (true, false), (true, true)] {
                    for (kind, subkind) in kinds.iter().flat_map(|k| subkinds.iter().map(move |s| (*k, *s))) {
                        for (family, inactive) in families.iter().flat_map(|f| [(*f, false), (*f, true)]) {
                            let text = text.to_string();
                            let q = ResourceQuery { text, field, at_start, any_word, kind, subkind, family, inactive };
                            let mut got = search(c, &costs, &q, &[(ResourceColumn::Code, true)]);
                            let mut want = reference(c, &q);
                            got.sort_unstable();
                            want.sort_unstable();
                            assert_eq!(got, want, "{q:?}");
                            tried += 1;
                            found += usize::from(!got.is_empty());
                        }
                    }
                }
            }
        }
        assert_eq!(tried, 8 * 4 * 4 * 12 * 10);
        assert!(found > 500, "casi todas las consultas salieron vacías: {found}");
    }

    #[test]
    fn the_position_applies_to_the_first_word() {
        let doc = sample();
        let costs = CostTable::compute(&doc.catalog, RoundingStrategy::HalfAwayFromZero);
        let codes = |text: &str, at_start, any_word| -> Vec<String> {
            let q = ResourceQuery { text: text.into(), at_start, any_word, ..ResourceQuery::default() };
            let ids = search(&doc.catalog, &costs, &q, &[(ResourceColumn::Code, true)]);
            ids.iter().map(|id| doc.catalog.resources.get(*id).unwrap().code.clone()).collect()
        };
        assert_eq!(codes("cable 12", true, false), ["MAT-007"]);
        assert!(codes("12 cable", true, false).is_empty(), "la descripción no empieza con 12");
        assert_eq!(codes("calibre cable", false, false), ["MAT-007"]);
        let any = codes("oficial cable", true, true);
        assert!(any.contains(&"MAT-007".to_string()) && any.contains(&"MO-002".to_string()), "{any:?}");
        // Lo que no está activo solo sale si se pide, y un homologado nunca.
        let q = ResourceQuery { text: "MAT-00".into(), field: SearchField::Code, ..ResourceQuery::default() };
        let count = |inactive| search(&doc.catalog, &costs, &ResourceQuery { inactive, ..q.clone() }, &[]).len();
        assert_eq!((count(false), count(true)), (7, 8));
    }
}
