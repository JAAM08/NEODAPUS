//! Versiones del presupuesto: copias fechadas del presupuesto de trabajo
//! (concurso, contrato, actualización).
//!
//! Una versión guarda el árbol completo y la política de redondeo con que se
//! calculó, para que sus importes no cambien aunque después se modifique la
//! obra. Una versión **congelada** ya no se puede renombrar ni eliminar; la
//! de contrato congelada es la base de las estimaciones de M2.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::budget::Budget;
use crate::error::DomainError;
use crate::money::RoundingPolicy;

/// Identificador de una versión.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct VersionId(pub u64);

/// Para qué se hizo la versión.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VersionKind {
    /// Propuesta presentada a concurso.
    #[default]
    Tender,
    /// Presupuesto contratado.
    Contract,
    /// Actualización posterior (cambios de cantidades, precios o conceptos).
    Update,
}

impl VersionKind {
    pub const ALL: [VersionKind; 3] = [Self::Tender, Self::Contract, Self::Update];
    pub fn label(self) -> &'static str {
        match self {
            Self::Tender => "Concurso",
            Self::Contract => "Contrato",
            Self::Update => "Actualización",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Tender => "concurso",
            Self::Contract => "contrato",
            Self::Update => "actualizacion",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.key() == k)
    }
}

/// Versión guardada del presupuesto.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetVersion {
    pub id: VersionId,
    pub kind: VersionKind,
    pub name: String,
    pub created: NaiveDateTime,
    pub notes: String,
    pub frozen: bool,
    /// Redondeo con que se calculan sus importes.
    pub rounding: RoundingPolicy,
    pub budget: Budget,
}

/// Formato con que se guarda la fecha de creación.
pub const VERSION_DATE_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

impl BudgetVersion {
    pub fn check(&self) -> Result<(), DomainError> {
        crate::budget::check_id("versión del presupuesto", self.id.0)?;
        self.check_fields()
    }

    /// Comprueba nombre y redondeo (sin el identificador, que se asigna al agregarla).
    pub fn check_fields(&self) -> Result<(), DomainError> {
        let bad = |reason: String| Err(DomainError::InvalidValue { field: "versión", reason });
        if self.name.trim().is_empty() {
            return bad("la versión no tiene nombre".into());
        }
        if self.name.chars().count() > 120 {
            return bad(format!("el nombre «{}» tiene más de 120 caracteres", self.name));
        }
        if !self.rounding.is_valid() {
            return bad(format!("los decimales de «{}» exceden {}", self.name, RoundingPolicy::MAX_DECIMALS));
        }
        Ok(())
    }
}

/// Lista de versiones de una obra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionList {
    items: Vec<BudgetVersion>,
    next_id: u64,
}

impl Default for VersionList {
    fn default() -> Self {
        Self::new()
    }
}

impl VersionList {
    pub fn new() -> Self {
        Self { items: Vec::new(), next_id: 1 }
    }

    pub fn all(&self) -> &[BudgetVersion] {
        &self.items
    }

    pub fn get(&self, id: VersionId) -> Option<&BudgetVersion> {
        self.items.iter().find(|v| v.id == id)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Siguiente identificador libre (se guarda con la obra).
    pub fn next_id(&self) -> u64 {
        self.next_id.max(1)
    }

    /// Asegura que el siguiente identificador sea al menos `n`.
    pub fn ensure_next_id(&mut self, n: u64) -> Result<(), DomainError> {
        if n == 0 || n > crate::budget::MAX_ID + 1 {
            return Err(DomainError::InvalidId { what: "contador de versiones", id: n });
        }
        self.next_id = self.next_id.max(n);
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn position(&self, id: VersionId) -> Result<usize, DomainError> {
        self.items.iter().position(|v| v.id == id).ok_or_else(|| DomainError::InvalidValue {
            field: "versión",
            reason: format!("la versión {} no existe", id.0),
        })
    }

    /// Agrega una versión nueva al final (su `id` se asigna aquí).
    pub fn add(&mut self, mut v: BudgetVersion) -> Result<VersionId, DomainError> {
        if self.next_id > crate::budget::MAX_ID {
            return Err(DomainError::IdsExhausted("versiones del presupuesto"));
        }
        v.id = VersionId(self.next_id);
        v.check()?;
        self.next_id += 1;
        let id = v.id;
        self.items.push(v);
        Ok(id)
    }

    /// Restaura una versión retirada en su posición, con su mismo `id`.
    pub fn restore(&mut self, index: usize, v: BudgetVersion) -> Result<(), DomainError> {
        v.check()?;
        if self.items.iter().any(|x| x.id == v.id) {
            return Err(DomainError::InvalidValue {
                field: "versión",
                reason: format!("la versión {} ya existe", v.id.0),
            });
        }
        if index > self.items.len() {
            return Err(DomainError::IndexOutOfRange { index, len: self.items.len() });
        }
        self.next_id = self.next_id.max(v.id.0 + 1);
        self.items.insert(index, v);
        Ok(())
    }

    /// Retira una versión no congelada. Devuelve su posición y su contenido.
    pub fn remove(&mut self, id: VersionId) -> Result<(usize, BudgetVersion), DomainError> {
        let i = self.position(id)?;
        if self.items[i].frozen {
            return Err(DomainError::InvalidValue {
                field: "versión",
                reason: format!("«{}» está congelada y no se puede eliminar", self.items[i].name),
            });
        }
        Ok((i, self.items.remove(i)))
    }

    /// Cambia nombre y notas de una versión no congelada. Devuelve los anteriores.
    pub fn rename(&mut self, id: VersionId, name: String, notes: String) -> Result<(String, String), DomainError> {
        let i = self.position(id)?;
        let v = &mut self.items[i];
        if v.frozen {
            return Err(DomainError::InvalidValue {
                field: "versión",
                reason: format!("«{}» está congelada y no se puede modificar", v.name),
            });
        }
        let mut probe = v.clone();
        probe.name = name.clone();
        probe.check()?;
        Ok((std::mem::replace(&mut v.name, name), std::mem::replace(&mut v.notes, notes)))
    }

    /// Congela o descongela una versión. Descongelar solo lo usa deshacer en
    /// la misma sesión; la interfaz no lo ofrece.
    pub fn set_frozen(&mut self, id: VersionId, frozen: bool) -> Result<bool, DomainError> {
        let i = self.position(id)?;
        Ok(std::mem::replace(&mut self.items[i].frozen, frozen))
    }

    /// Reconstruye la lista desde almacenamiento.
    pub fn from_items(items: Vec<BudgetVersion>) -> Result<Self, DomainError> {
        let mut l = Self::new();
        for v in items {
            v.check()?;
            if l.items.iter().any(|x| x.id == v.id) {
                return Err(DomainError::InvalidValue {
                    field: "versión",
                    reason: format!("la versión {} está repetida", v.id.0),
                });
            }
            l.next_id = l.next_id.max(v.id.0 + 1);
            l.items.push(v);
        }
        Ok(l)
    }

    /// Versión de contrato congelada más reciente (base de M2).
    pub fn contract_base(&self) -> Option<&BudgetVersion> {
        self.items.iter().rev().find(|v| v.frozen && v.kind == VersionKind::Contract)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(name: &str) -> BudgetVersion {
        BudgetVersion {
            id: VersionId(0),
            kind: VersionKind::Tender,
            name: name.into(),
            created: chrono::NaiveDate::from_ymd_opt(2027, 1, 2).unwrap().and_hms_opt(10, 0, 0).unwrap(),
            notes: String::new(),
            frozen: false,
            rounding: RoundingPolicy::default(),
            budget: Budget::new(),
        }
    }

    #[test]
    fn frozen_versions_cannot_change() {
        let mut l = VersionList::new();
        let a = l.add(version("Concurso")).unwrap();
        assert_eq!(a, VersionId(1));
        l.set_frozen(a, true).unwrap();
        assert!(l.remove(a).is_err());
        assert!(l.rename(a, "x".into(), String::new()).is_err());
        l.set_frozen(a, false).unwrap();
        let (idx, v) = l.remove(a).unwrap();
        l.restore(idx, v).unwrap();
        assert_eq!(l.get(a).unwrap().name, "Concurso");
        assert_eq!(l.add(version("Otra")).unwrap(), VersionId(2));
    }

    #[test]
    fn invalid_versions_are_rejected() {
        let mut l = VersionList::new();
        assert!(l.add(version(" ")).is_err());
        let mut v = version("x");
        v.id = VersionId(0);
        assert!(VersionList::from_items(vec![v]).is_err());
        let mut a = version("a");
        a.id = VersionId(3);
        let b = a.clone();
        assert!(VersionList::from_items(vec![a.clone(), b]).is_err());
        let l = VersionList::from_items(vec![a]).unwrap();
        let mut l2 = l.clone();
        assert_eq!(l2.add(version("n")).unwrap(), VersionId(4));
    }

    #[test]
    fn contract_base_is_latest_frozen_contract() {
        let mut l = VersionList::new();
        let mut c1 = version("C1");
        c1.kind = VersionKind::Contract;
        let a = l.add(c1.clone()).unwrap();
        let b = l.add(c1).unwrap();
        assert!(l.contract_base().is_none());
        l.set_frozen(a, true).unwrap();
        assert_eq!(l.contract_base().unwrap().id, a);
        l.set_frozen(b, true).unwrap();
        assert_eq!(l.contract_base().unwrap().id, b);
    }
}
