//! Familias y subfamilias: dos niveles, compartidas por las ocho naturalezas
//! (RN‑29 a RN‑33).

use serde::{Deserialize, Serialize};

use crate::check::check_text;
use crate::error::DomainError;
use crate::norm::norm_v1;
use crate::table::{Entity, Table};

/// Familia (`parent` vacío) o subfamilia.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Family {
    pub id: u64,
    pub parent: Option<u64>,
    pub name: String,
    pub sort_index: u32,
}

impl Family {
    pub fn name_norm(&self) -> String {
        norm_v1(&self.name)
    }
}

impl Entity for Family {
    const WHAT: &'static str = "familias";
    fn raw_id(&self) -> u64 {
        self.id
    }
    fn set_raw_id(&mut self, id: u64) {
        self.id = id;
    }
    // El largo de RN‑30 se exige al capturar (`FamilyTree::add`): una obra
    // anterior puede traer un texto más largo y debe abrir igual.
    fn check(&self) -> Result<(), DomainError> {
        check_text("nombre de la familia", &self.name, 1, usize::MAX)
    }
}

/// Catálogo de familias.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyTree(pub(crate) Table<Family>);

/// Largo máximo del nombre de una familia (RN‑30).
pub const MAX_FAMILY_CHARS: usize = 80;

impl FamilyTree {
    /// Reconstruye el catálogo: dos niveles y nombres únicos entre hermanos.
    pub fn from_stored(items: Vec<Family>) -> Result<Self, DomainError> {
        let tree = Self(Table::from_stored(items)?);
        for f in tree.all() {
            tree.check_place(f)?;
        }
        Ok(tree)
    }

    fn check_place(&self, f: &Family) -> Result<(), DomainError> {
        if let Some(p) = f.parent {
            let parent = self.get(p).ok_or(DomainError::NotFound { what: Family::WHAT, id: p })?;
            if parent.parent.is_some() || p == f.id || self.all().iter().any(|x| x.parent == Some(f.id) && f.id != 0) {
                return Err(DomainError::InvalidValue {
                    field: "familia",
                    reason: format!("«{}» quedaría en un tercer nivel; solo hay familias y subfamilias", f.name),
                });
            }
        }
        let norm = f.name_norm();
        if self.all().iter().any(|x| x.id != f.id && x.parent == f.parent && x.name_norm() == norm) {
            return Err(DomainError::InvalidValue { field: "familia", reason: format!("«{}» ya existe", f.name) });
        }
        Ok(())
    }

    pub fn add(&mut self, parent: Option<u64>, name: &str) -> Result<u64, DomainError> {
        check_text("nombre de la familia", name, 1, MAX_FAMILY_CHARS)?;
        let sort_index = self.all().iter().filter(|f| f.parent == parent).count() as u32;
        let f = Family { id: 0, parent, name: name.trim().to_string(), sort_index };
        self.check_place(&f)?;
        self.0.add(f)
    }

    /// Cambia nombre, lugar u orden de una familia existente.
    pub fn update(&mut self, f: Family) -> Result<Family, DomainError> {
        check_text("nombre de la familia", &f.name, 1, MAX_FAMILY_CHARS)?;
        self.check_place(&f)?;
        self.0.replace(f)
    }

    /// Deja una familia como estaba (deshacer), sin exigir el largo de una captura: puede
    /// venir de una obra anterior. Devuelve la que hubiera con ese identificador.
    pub fn put_back(&mut self, f: Family) -> Result<Option<Family>, DomainError> {
        self.check_place(&f)?;
        self.0.put_back(f)
    }

    /// Subfamilias de una familia, o las familias si no se da ninguna, en orden alfabético.
    pub fn children(&self, parent: Option<u64>) -> Vec<&Family> {
        let mut v: Vec<&Family> = self.all().iter().filter(|f| f.parent == parent).collect();
        v.sort_by(|a, b| crate::text::natural_cmp(&a.name, &b.name));
        v
    }

    /// La hermana con ese nombre, sin distinguir mayúsculas ni acentos.
    pub fn find(&self, parent: Option<u64>, name: &str) -> Option<u64> {
        let norm = norm_v1(name);
        self.all().iter().find(|f| f.parent == parent && f.name_norm() == norm).map(|f| f.id)
    }

    pub fn remove(&mut self, id: u64) -> Result<Family, DomainError> {
        if self.all().iter().any(|f| f.parent == Some(id)) {
            return Err(DomainError::InvalidValue { field: "familia", reason: "tiene subfamilias".into() });
        }
        self.0.remove(id)
    }

    pub fn get(&self, id: u64) -> Option<&Family> {
        self.0.get(id)
    }

    pub fn all(&self) -> &[Family] {
        self.0.all()
    }

    pub fn next_id(&self) -> u64 {
        self.0.next_id()
    }

    pub fn set_next_id(&mut self, n: u64) -> Result<(), DomainError> {
        self.0.set_next_id(n)
    }

    /// Nombre para mostrar: la familia, o «Familia › Subfamilia».
    pub fn label(&self, id: Option<u64>) -> String {
        let Some(f) = id.and_then(|id| self.get(id)) else { return String::new() };
        match f.parent.and_then(|p| self.get(p)) {
            Some(p) => format!("{} › {}", p.name, f.name),
            None => f.name.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_levels_and_unique_names_between_siblings() {
        let mut t = FamilyTree::default();
        let a = t.add(None, "Eléctrico").unwrap();
        let b = t.add(None, "Acabados").unwrap();
        let sa = t.add(Some(a), "Cable").unwrap();
        t.add(Some(b), "CABLE").unwrap();
        assert!(t.add(None, " ELECTRICO ").is_err(), "repetida entre hermanos");
        assert!(t.add(Some(a), "cáble").is_err());
        assert!(t.add(Some(sa), "THW").is_err(), "tercer nivel");
        assert!(t.add(Some(99), "x").is_err());
        assert!(t.add(None, &"x".repeat(81)).is_err() && t.add(None, " ").is_err());
        assert_eq!(t.label(Some(sa)), "Eléctrico › Cable");
        assert_eq!((t.label(Some(a)).as_str(), t.label(None).as_str()), ("Eléctrico", ""));
        // Una familia con subfamilias no puede volverse subfamilia ni eliminarse.
        assert!(t.update(Family { parent: Some(b), ..t.get(a).unwrap().clone() }).is_err());
        assert!(t.remove(a).is_err());
        t.remove(sa).unwrap();
        t.remove(a).unwrap();
        assert!(t.add(None, "Nueva").unwrap() > sa, "los identificadores no se reutilizan");
        let stored = t.all().to_vec();
        assert_eq!(FamilyTree::from_stored(stored.clone()).unwrap().all(), t.all());
        let mut bad = stored;
        bad[0].parent = Some(500);
        assert!(FamilyTree::from_stored(bad).is_err());
    }
}
