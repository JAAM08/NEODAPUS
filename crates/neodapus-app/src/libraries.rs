//! Bibliotecas registradas en este equipo y cuál es la activa (diseño §4.2 y §9.3). La lista
//! va con las preferencias del programa, no con la obra.
//!
//! Una biblioteca se reconoce por la identidad de su archivo, no por su ruta. Copiar el
//! archivo en el Explorador deja dos con la misma: entonces se enseñan los dos y decide el
//! usuario (D‑150). Nada aquí modifica un archivo.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::ports::{LibraryIdentity, LibraryStore};

/// Una biblioteca registrada.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub path: PathBuf,
    pub file_uid: String,
    /// El nombre que tenía la última vez que se vio, para mostrarlo aunque no se encuentre.
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Registry {
    entries: Vec<Entry>,
    active: Option<String>,
}

/// Lo que se puede decir de un archivo para distinguirlo de otro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    pub path: PathBuf,
    pub name: String,
    pub modified: Option<SystemTime>,
    pub resources: Option<usize>,
    /// Por qué no se puede leer, si es el caso.
    pub problem: Option<String>,
}

/// Dos archivos con la misma identidad: el registrado y el que se quiere registrar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collision {
    pub file_uid: String,
    pub known: Facts,
    pub other: Facts,
}

/// Resultado de registrar un archivo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Added {
    New(String),
    /// Ya estaba, con esa misma ruta.
    Already(String),
    /// No se registró nada: hay que elegir cuál de los dos es.
    Collision(Box<Collision>),
}

/// Cómo está hoy el archivo de una biblioteca registrada.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Ready(LibraryIdentity),
    /// No está en su ruta.
    Missing,
    /// En su ruta hay otra biblioteca.
    Replaced(LibraryIdentity),
    Unreadable(String),
}

impl Registry {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get(&self, file_uid: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.file_uid == file_uid)
    }

    /// Si se quitó de la lista, ninguna.
    pub fn active(&self) -> Option<&Entry> {
        self.active.as_deref().and_then(|uid| self.get(uid))
    }

    /// La que se usa por omisión al buscar y en el alta por clave. `None` = ninguna.
    pub fn set_active(&mut self, file_uid: Option<&str>) {
        self.active = file_uid.map(str::to_string);
    }

    /// Registra un archivo. La primera queda activa.
    pub fn add(&mut self, store: &dyn LibraryStore, path: &Path) -> Result<Added, String> {
        let id = store.identity(path).map_err(|e| e.0)?;
        if let Some(known) = self.get(&id.file_uid) {
            if same_file(&known.path, path) {
                return Ok(Added::Already(id.file_uid));
            }
            let collision = Collision { known: facts(store, known), other: facts_of(path, &id), file_uid: id.file_uid };
            return Ok(Added::Collision(Box::new(collision)));
        }
        self.entries.push(Entry { path: path.into(), file_uid: id.file_uid.clone(), name: id.info.name });
        if self.active().is_none() {
            self.active = Some(id.file_uid.clone());
        }
        Ok(Added::New(id.file_uid))
    }

    /// Deja registrado ese archivo para una biblioteca que ya estaba: porque se movió, o
    /// porque el usuario eligió entre dos copias. Debe tener la misma identidad; si no,
    /// nada cambia.
    pub fn relocate(&mut self, store: &dyn LibraryStore, file_uid: &str, path: &Path) -> Result<(), String> {
        let id = store.identity(path).map_err(|e| e.0)?;
        if id.file_uid != file_uid {
            return Err(format!("«{}» es otra biblioteca; regístrela aparte si quiere usarla", id.info.name));
        }
        let e =
            self.entries.iter_mut().find(|e| e.file_uid == file_uid).ok_or("esa biblioteca ya no está en la lista")?;
        (e.path, e.name) = (path.into(), id.info.name);
        Ok(())
    }

    /// La quita de la lista; su archivo no se toca.
    pub fn forget(&mut self, file_uid: &str) -> Option<Entry> {
        let i = self.entries.iter().position(|e| e.file_uid == file_uid)?;
        Some(self.entries.remove(i))
    }

    /// Apunta el nombre vigente de una biblioteca.
    pub fn rename(&mut self, file_uid: &str, name: &str) {
        for e in self.entries.iter_mut().filter(|e| e.file_uid == file_uid) {
            e.name = name.into();
        }
    }
}

/// Cómo está el archivo de una biblioteca registrada.
pub fn state(store: &dyn LibraryStore, e: &Entry) -> State {
    if !e.path.exists() {
        return State::Missing;
    }
    match store.identity(&e.path) {
        Ok(id) if id.file_uid == e.file_uid => State::Ready(id),
        Ok(id) => State::Replaced(id),
        Err(why) => State::Unreadable(why.0),
    }
}

fn facts_of(path: &Path, id: &LibraryIdentity) -> Facts {
    Facts {
        path: path.into(),
        name: id.info.name.clone(),
        modified: std::fs::metadata(path).and_then(|m| m.modified()).ok(),
        resources: Some(id.resources),
        problem: None,
    }
}

fn facts(store: &dyn LibraryStore, e: &Entry) -> Facts {
    let problem = match state(store, e) {
        State::Ready(id) => return facts_of(&e.path, &id),
        State::Missing => "no se encuentra en esa ruta".to_string(),
        State::Replaced(id) => format!("en esa ruta hay ahora otra biblioteca, «{}»", id.info.name),
        State::Unreadable(why) => why,
    };
    let modified = std::fs::metadata(&e.path).and_then(|m| m.modified()).ok();
    Facts { path: e.path.clone(), name: e.name.clone(), modified, resources: None, problem: Some(problem) }
}

/// `true` si las dos rutas son el mismo archivo, aunque estén escritas distinto.
pub fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}
