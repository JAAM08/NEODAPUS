//! Los archivos en que se busca y de los que se copia, leídos en segundo plano para que la
//! ventana siga respondiendo (`docs/PLAN_M1.2.6.md`, paso 3). Nada de aquí los modifica.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use neodapus_app::sources::{Book, SourceStore};

type Answer = Result<Arc<Book>, String>;

#[derive(Default)]
struct Shelf {
    /// Lo último que se leyó bien.
    book: Option<Arc<Book>>,
    /// Por qué no se pudo leer la última vez.
    problem: Option<String>,
    reading: Option<Receiver<Answer>>,
}

#[derive(Default)]
pub struct Books {
    shelves: BTreeMap<PathBuf, Shelf>,
}

impl Books {
    /// Pide el archivo tal como está hoy. Si no cambió desde la última vez, sirve lo leído.
    pub fn ask(&mut self, ctx: &egui::Context, path: &Path) {
        let shelf = self.shelves.entry(path.to_path_buf()).or_default();
        if shelf.reading.is_some() {
            return;
        }
        let (send, receive) = channel();
        let (known, own, ctx) = (shelf.book.clone(), path.to_path_buf(), ctx.clone());
        std::thread::spawn(move || {
            // Si ya nadie espera la respuesta, se tira.
            let _ = send.send(read(&own, known));
            ctx.request_repaint();
        });
        shelf.reading = Some(receive);
    }

    /// Recoge lo que terminó de leerse.
    pub fn poll(&mut self) {
        for shelf in self.shelves.values_mut() {
            let Some(r) = &shelf.reading else { continue };
            let answer = match r.try_recv() {
                Ok(a) => a,
                Err(TryRecvError::Empty) => continue,
                Err(TryRecvError::Disconnected) => Err("la lectura se interrumpió".into()),
            };
            shelf.reading = None;
            match answer {
                Ok(b) => (shelf.book, shelf.problem) = (Some(b), None),
                // Lo que se había leído ya no vale: el archivo no está o cambió por otra cosa.
                Err(e) => (shelf.book, shelf.problem) = (None, Some(e)),
            }
        }
    }

    pub fn get(&self, path: &Path) -> Option<&Arc<Book>> {
        self.shelves.get(path)?.book.as_ref()
    }

    pub fn problem(&self, path: &Path) -> Option<&str> {
        self.shelves.get(path)?.problem.as_deref()
    }

    pub fn is_reading(&self, path: &Path) -> bool {
        self.shelves.get(path).is_some_and(|s| s.reading.is_some())
    }

    pub fn is_busy(&self) -> bool {
        self.shelves.values().any(|s| s.reading.is_some())
    }

    /// Suelta la memoria de los demás.
    pub fn keep(&mut self, paths: &BTreeSet<PathBuf>) {
        self.shelves.retain(|p, _| paths.contains(p));
    }
}

fn read(path: &Path, known: Option<Arc<Book>>) -> Answer {
    let store = neodapus_store::SqliteSourceStore;
    if let Some(b) = known
        && store.mark(path).map_err(|e| e.0)? == b.file.mark
    {
        return Ok(b);
    }
    Book::read(&store, path).map(Arc::new).map_err(|e| e.0)
}
