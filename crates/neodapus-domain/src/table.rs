//! Lista de entidades con identificador propio, ordenada por identificador, y
//! su contador (un identificador eliminado no se reutiliza).

use serde::{Deserialize, Serialize};

use crate::budget::{MAX_ID, check_id};
use crate::error::DomainError;

/// Entidad del catálogo con identificador entero.
pub trait Entity {
    /// Nombre en plural, para los mensajes.
    const WHAT: &'static str;
    fn raw_id(&self) -> u64;
    fn set_raw_id(&mut self, id: u64);
    /// Reglas que se cumplen siempre, también en un archivo ya guardado.
    fn check(&self) -> Result<(), DomainError>;
}

/// Entidades ordenadas por identificador.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table<T> {
    items: Vec<T>,
    next_id: u64,
}

impl<T> Default for Table<T> {
    fn default() -> Self {
        Self { items: Vec::new(), next_id: 1 }
    }
}

impl<T: Entity> Table<T> {
    /// Reconstruye la lista desde almacenamiento.
    pub fn from_stored(mut items: Vec<T>) -> Result<Self, DomainError> {
        items.sort_by_key(Entity::raw_id);
        for (i, x) in items.iter().enumerate() {
            check_id(T::WHAT, x.raw_id())?;
            if i > 0 && items[i - 1].raw_id() == x.raw_id() {
                return Err(DomainError::DuplicateId { what: T::WHAT, id: x.raw_id() });
            }
            x.check()?;
        }
        let next_id = items.last().map_or(0, Entity::raw_id) + 1;
        Ok(Self { items, next_id })
    }

    /// Agrega una entidad con identificador nuevo y lo devuelve.
    pub fn add(&mut self, mut item: T) -> Result<u64, DomainError> {
        if self.next_id > MAX_ID {
            return Err(DomainError::IdsExhausted(T::WHAT));
        }
        item.check()?;
        let id = self.next_id;
        item.set_raw_id(id);
        self.next_id += 1;
        self.items.push(item);
        Ok(id)
    }

    /// Sustituye una entidad existente (mismo identificador). Devuelve la anterior.
    pub fn replace(&mut self, item: T) -> Result<T, DomainError> {
        item.check()?;
        let id = item.raw_id();
        let i = self.position(id).ok_or(DomainError::NotFound { what: T::WHAT, id })?;
        Ok(std::mem::replace(&mut self.items[i], item))
    }

    /// Deja una entidad como estaba (deshacer), con su identificador de siempre. Devuelve
    /// la que hubiera en su lugar.
    pub fn put_back(&mut self, item: T) -> Result<Option<T>, DomainError> {
        let id = item.raw_id();
        check_id(T::WHAT, id)?;
        item.check()?;
        match self.items.binary_search_by_key(&id, Entity::raw_id) {
            Ok(i) => Ok(Some(std::mem::replace(&mut self.items[i], item))),
            Err(i) => {
                self.items.insert(i, item);
                self.next_id = self.next_id.max(id + 1);
                Ok(None)
            }
        }
    }

    pub fn remove(&mut self, id: u64) -> Result<T, DomainError> {
        let i = self.position(id).ok_or(DomainError::NotFound { what: T::WHAT, id })?;
        Ok(self.items.remove(i))
    }

    fn position(&self, id: u64) -> Option<usize> {
        self.items.binary_search_by_key(&id, Entity::raw_id).ok()
    }

    pub fn get(&self, id: u64) -> Option<&T> {
        self.position(id).map(|i| &self.items[i])
    }

    pub fn all(&self) -> &[T] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    /// Fija el contador leído del archivo. No puede ser menor que un
    /// identificador en uso.
    pub fn set_next_id(&mut self, n: u64) -> Result<(), DomainError> {
        if n < self.next_id || n > MAX_ID + 1 {
            return Err(DomainError::InvalidCounter { what: T::WHAT, value: n });
        }
        self.next_id = n;
        Ok(())
    }
}
