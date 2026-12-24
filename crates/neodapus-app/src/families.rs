//! Operaciones con familias (RN‑29 a RN‑33): cuántos recursos tiene cada una, y los
//! comandos que las eliminan, fusionan o asignan. Cada operación es un solo comando.

use chrono::{DateTime, Utc};
use neodapus_domain::{Catalog, Family, ResourceFamily, ResourceId};

use crate::command::Command;
use crate::error::AppError;

/// Cuántos recursos tiene cada familia.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FamilyCount {
    /// Directamente en ella.
    pub own: usize,
    /// Con los de sus subfamilias.
    pub all: usize,
}

/// Recursos de una familia, o los que no tienen ninguna si no se da.
pub fn count(catalog: &Catalog, id: Option<u64>) -> FamilyCount {
    let own = catalog.resources.all().iter().filter(|r| r.family == id).count();
    let below = id.map_or(0, |id| {
        let subs: Vec<u64> = catalog.families.all().iter().filter(|f| f.parent == Some(id)).map(|f| f.id).collect();
        catalog.resources.all().iter().filter(|r| r.family.is_some_and(|f| subs.contains(&f))).count()
    });
    FamilyCount { own, all: own + below }
}

fn get(catalog: &Catalog, id: u64) -> Result<&Family, AppError> {
    Ok(catalog.families.get(id).ok_or(neodapus_domain::DomainError::NotFound { what: "familias", id })?)
}

/// La familia y sus subfamilias.
fn branch(catalog: &Catalog, id: u64) -> Vec<u64> {
    let subs = catalog.families.all().iter().filter(|f| f.parent == Some(id)).map(|f| f.id);
    std::iter::once(id).chain(subs).collect()
}

/// Cambia la familia de esos recursos (manual, pág. 119). `None` si ya la tenían todos.
pub fn assign(catalog: &Catalog, ids: &[ResourceId], family: Option<u64>, now: DateTime<Utc>) -> Option<Command> {
    let items: Vec<ResourceFamily> = ids
        .iter()
        .filter(|id| catalog.resources.get(**id).is_some_and(|r| r.family != family))
        .map(|id| ResourceFamily { id: *id, family, updated: Some(now) })
        .collect();
    (!items.is_empty()).then_some(Command::SetFamilies { items })
}

fn move_all(catalog: &Catalog, from: &[u64], to: Option<u64>, now: DateTime<Utc>) -> Option<Command> {
    let ids: Vec<ResourceId> =
        catalog.resources.all().iter().filter(|r| r.family.is_some_and(|f| from.contains(&f))).map(|r| r.id).collect();
    assign(catalog, &ids, to, now)
}

/// Renombra una familia; todos sus recursos quedan con el nombre nuevo. `None` si no
/// cambia.
pub fn rename(catalog: &Catalog, id: u64, name: &str) -> Result<Option<Command>, AppError> {
    let f = get(catalog, id)?;
    let name = name.trim();
    if f.name == name {
        return Ok(None);
    }
    Ok(Some(Command::SetFamily(Box::new(Family { name: name.into(), ..f.clone() }))))
}

/// Elimina una familia con sus subfamilias (manual, pág. 116) y mueve sus recursos a
/// `to`, o a «Sin familia» (RN‑32). Ningún recurso se elimina.
pub fn remove(catalog: &Catalog, id: u64, to: Option<u64>, now: DateTime<Utc>) -> Result<Command, AppError> {
    let f = get(catalog, id)?;
    let gone = branch(catalog, id);
    if let Some(t) = to {
        get(catalog, t)?;
        if gone.contains(&t) {
            return Err(AppError::Invalid(format!("«{}» también se elimina; elija otra familia", f.name)));
        }
    }
    let mut commands: Vec<Command> = move_all(catalog, &gone, to, now).into_iter().collect();
    commands.extend(gone.iter().rev().map(|id| Command::RemoveFamily { id: *id }));
    let what = if f.parent.is_none() { "familia" } else { "subfamilia" };
    Ok(Command::Batch { label: format!("Eliminar {what} «{}»", f.name), commands })
}

/// Junta una familia con otra: sus recursos pasan a `to` y ella desaparece. Las
/// subfamilias con el mismo nombre se juntan; las demás cambian de familia (RN‑32).
pub fn merge(catalog: &Catalog, from: u64, to: u64, now: DateTime<Utc>) -> Result<Command, AppError> {
    let (a, b) = (get(catalog, from)?, get(catalog, to)?);
    let gone = branch(catalog, from);
    if gone.contains(&to) {
        return Err(AppError::Invalid(format!("«{}» no se fusiona con lo que tiene dentro", a.name)));
    }
    if gone.len() > 1 && b.parent.is_some() {
        return Err(AppError::Invalid(format!(
            "«{}» tiene subfamilias y «{}» es una subfamilia; solo hay dos niveles",
            a.name, b.name
        )));
    }
    let mut commands = Vec::new();
    for sub in &gone[1..] {
        let s = get(catalog, *sub)?;
        match catalog.families.find(Some(to), &s.name) {
            Some(same) => {
                commands.extend(move_all(catalog, &[*sub], Some(same), now));
                commands.push(Command::RemoveFamily { id: *sub });
            }
            // Solo cambia de lugar: se regresa como estaba, aunque su nombre sea más largo
            // que lo que hoy se puede capturar.
            None => commands.push(Command::ReturnFamily(Box::new(Family { parent: Some(to), ..s.clone() }))),
        }
    }
    commands.extend(move_all(catalog, &[from], Some(to), now));
    commands.push(Command::RemoveFamily { id: from });
    let label = |id| catalog.families.label(Some(id));
    Ok(Command::Batch { label: format!("Fusionar «{}» con «{}»", label(from), label(to)), commands })
}

/// Lee «Familia» o «Familia › Subfamilia» y devuelve los nombres que hay que crear.
pub fn missing_names(catalog: &Catalog, family: &str, subfamily: &str) -> Vec<(Option<String>, String)> {
    let (family, subfamily) = (family.trim(), subfamily.trim());
    if family.is_empty() {
        return Vec::new();
    }
    let found = catalog.families.find(None, family);
    let mut out = Vec::new();
    if found.is_none() {
        out.push((None, family.to_string()));
    }
    if !subfamily.is_empty() && found.is_none_or(|f| catalog.families.find(Some(f), subfamily).is_none()) {
        out.push((Some(family.to_string()), subfamily.to_string()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::ProjectDocument;
    use crate::history::History;
    use neodapus_domain::{Resource, ResourceCatalog, ResourceKind, ResourceStatus};

    fn at() -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_100_000, 0).unwrap()
    }

    /// Eléctrico › (Cable, Tubo), Acabados › (Cable, Pintura) con un recurso en cada una.
    fn sample() -> (ProjectDocument, [u64; 6]) {
        let mut doc = ProjectDocument::default();
        let f = &mut doc.catalog.families;
        let e = f.add(None, "Eléctrico").unwrap();
        let a = f.add(None, "Acabados").unwrap();
        let ids = [
            e,
            a,
            f.add(Some(e), "Cable").unwrap(),
            f.add(Some(e), "Tubo").unwrap(),
            f.add(Some(a), "cáble").unwrap(),
            f.add(Some(a), "Pintura").unwrap(),
        ];
        for (i, family) in ids.iter().map(|f| Some(*f)).chain([None]).enumerate() {
            let kind = ResourceKind::ALL[i % 2];
            let mut r = Resource::new(crate::ids::new_uid(), kind, &format!("R{i}"), "x", "pza");
            r.family = family;
            doc.catalog.resources.add(r).unwrap();
        }
        (doc, ids)
    }

    fn families_of(doc: &ProjectDocument) -> Vec<String> {
        doc.catalog.resources.all().iter().map(|r| doc.catalog.families.label(r.family)).collect()
    }

    #[test]
    fn removing_a_family_moves_its_resources_and_undoes() {
        let (mut doc, [e, a, cable, ..]) = sample();
        assert_eq!(count(&doc.catalog, Some(e)), FamilyCount { own: 1, all: 3 });
        assert_eq!(count(&doc.catalog, None), FamilyCount { own: 1, all: 1 });
        let before = doc.clone();
        assert!(remove(&doc.catalog, e, Some(cable), at()).is_err(), "el destino también se elimina");
        assert!(Command::RemoveFamily { id: cable }.apply(&mut doc).is_err(), "con recursos no se elimina sola");
        for (to, label) in [(Some(a), "Acabados"), (None, "")] {
            let (undo, _) = remove(&doc.catalog, e, to, at()).unwrap().apply(&mut doc).unwrap();
            assert_eq!(doc.catalog.resources.len(), before.catalog.resources.len(), "ningún recurso se elimina");
            assert_eq!(doc.catalog.families.all().len(), 3);
            assert_eq!([0, 2, 3].map(|i| families_of(&doc)[i].clone()), [label; 3]);
            undo.apply(&mut doc).unwrap();
            assert_eq!(doc, before);
        }
    }

    #[test]
    fn merging_joins_subfamilies_with_the_same_name() {
        let (mut doc, [e, a, cable, tubo, _, pintura]) = sample();
        let before = doc.clone();
        let (undo, _) = merge(&doc.catalog, e, a, at()).unwrap().apply(&mut doc).unwrap();
        let expected = [
            "Acabados",
            "Acabados",
            "Acabados › cáble",
            "Acabados › Tubo",
            "Acabados › cáble",
            "Acabados › Pintura",
            "",
        ];
        assert_eq!(families_of(&doc), expected);
        assert_eq!(doc.catalog.families.get(tubo).unwrap().parent, Some(a), "conserva su identificador");
        undo.apply(&mut doc).unwrap();
        assert_eq!(doc, before);
        assert!(merge(&doc.catalog, e, cable, at()).is_err() && merge(&doc.catalog, e, e, at()).is_err());
        assert!(merge(&doc.catalog, e, pintura, at()).unwrap_err().to_string().contains("solo hay dos niveles"));
        merge(&doc.catalog, cable, pintura, at()).unwrap().apply(&mut doc).unwrap();
        assert_eq!(families_of(&doc)[2], "Acabados › Pintura");
    }

    /// Un recurso homologado o con datos heredados por corregir también cambia de familia.
    #[test]
    fn a_resource_that_cannot_be_edited_still_changes_family() {
        let (mut doc, [e, a, ..]) = sample();
        let mut r = Resource::new(crate::ids::new_uid(), ResourceKind::Equipment, "VIEJO", "", "");
        (r.family, r.status) = (Some(e), ResourceStatus::Merged);
        r.merged_into = Some(doc.catalog.resources.all()[0].id);
        r.id = ResourceId(doc.catalog.resources.next_id());
        let id = r.id;
        let items: Vec<Resource> = doc.catalog.resources.all().iter().cloned().chain([r]).collect();
        doc.catalog.resources = ResourceCatalog::from_stored(items, Default::default()).unwrap();
        let c = assign(&doc.catalog, &[id], Some(a), at()).unwrap();
        c.apply(&mut doc).unwrap();
        assert_eq!(doc.catalog.resources.get(id).unwrap().family, Some(a));
        assert!(assign(&doc.catalog, &[id], Some(a), at()).is_none(), "ya la tenía");
        let wrong = Command::SetFamilies { items: vec![ResourceFamily { id, family: Some(999), updated: None }] };
        assert!(wrong.apply(&mut doc).is_err());
    }

    /// Secuencias al azar: deshacer todo regresa a la obra de antes, y rehacer, a la de
    /// después. Los recursos nunca quedan sin familia por error.
    #[test]
    fn random_sequences_undo_and_redo_exactly() {
        let mut seed = 5_u64;
        let mut pick = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            ((seed >> 33) as usize) % n
        };
        for round in 0..60 {
            let (mut doc, _) = sample();
            let start = doc.clone();
            let mut h = History::new();
            let mut done = 0;
            for step in 0..40 {
                let ids: Vec<u64> = doc.catalog.families.all().iter().map(|f| f.id).collect();
                let some = |i: usize| ids.get(i % ids.len().max(1)).copied();
                let (x, y) = (some(pick(50)), some(pick(50)));
                let c = &doc.catalog;
                let cmd = match pick(5) {
                    0 => Some(Command::AddFamily { parent: x.filter(|_| step % 2 == 0), name: format!("F{step}") }),
                    1 => x.and_then(|x| rename(c, x, &format!("N{}", pick(6))).unwrap()),
                    2 => x.and_then(|x| remove(c, x, y, at()).ok()),
                    3 => x.zip(y).and_then(|(x, y)| merge(c, x, y, at()).ok()),
                    _ => {
                        let r: Vec<ResourceId> =
                            c.resources.all().iter().map(|r| r.id).filter(|_| pick(2) == 0).collect();
                        assign(c, &r, x, at())
                    }
                };
                if let Some(cmd) = cmd
                    && h.execute(cmd, &mut doc).is_ok()
                {
                    done += 1;
                }
                doc.catalog.check().unwrap_or_else(|e| panic!("vuelta {round}, paso {step}: {e}"));
            }
            let end = doc.clone();
            for _ in 0..done {
                h.undo(&mut doc).unwrap();
            }
            assert_eq!(doc.catalog.resources, start.catalog.resources);
            assert_eq!(doc.catalog.families.all(), start.catalog.families.all());
            for _ in 0..done {
                h.redo(&mut doc).unwrap();
            }
            assert_eq!(doc.catalog.resources, end.catalog.resources);
            assert_eq!(doc.catalog.families.all(), end.catalog.families.all(), "con los mismos identificadores");
        }
    }

    #[test]
    fn missing_names_lists_what_has_to_be_created() {
        let (doc, _) = sample();
        let m = |f, s| missing_names(&doc.catalog, f, s);
        assert!(m("ELECTRICO", " tubo ").is_empty() && m("", "x").is_empty());
        assert_eq!(m("Acabados", "Tubo"), [(Some("Acabados".into()), "Tubo".into())]);
        assert_eq!(m("Nueva", "Sub"), [(None, "Nueva".into()), (Some("Nueva".into()), "Sub".into())]);
    }
}
