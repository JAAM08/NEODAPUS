//! Puertos hacia la infraestructura. La capa de servicios define el contrato;
//! los adaptadores (como `neodapus-store`) lo implementan.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use neodapus_domain::{
    Attachment, Budget, Catalog, CostFormulaSet, CurrencySet, FileKind, LibraryInfo, ProjectInfo, ResourceId,
    SheetSettings, StoredContent, VersionList,
};
use rust_decimal::Decimal;

use crate::document::{LibraryDocument, ProjectDocument};
use crate::task::{CANCELED_TEXT, Control};

/// Falla de un adaptador de almacenamiento, con mensaje legible.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct StoreFailure(pub String);

/// Estado del archivo tal como se leyó o se guardó por última vez: sirve de
/// base para guardar solo lo que cambió.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedBase {
    pub doc: ProjectDocument,
    /// Marca que el almacén escribe en cada guardado. Si la del archivo no
    /// coincide, otra sesión lo guardó: el almacén compara `doc` con lo que hay
    /// ahora y rechaza el guardado si es distinto. Vacía si el archivo se abrió sin
    /// marca (obras de M1.0).
    pub token: String,
}

/// Cómo se guardó una obra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveReport {
    /// `true` si solo se escribieron los cambios.
    pub incremental: bool,
    /// Renglones insertados, modificados o eliminados.
    pub rows_written: usize,
    pub token: String,
    /// Lo que conviene decir además de que se guardó.
    pub notices: Vec<String>,
}

/// Obra leída, con los avisos que dio al abrirla (por ejemplo, lo que cambió
/// al actualizar una obra de una versión anterior).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub doc: ProjectDocument,
    pub notices: Vec<String>,
    /// Marca de guardado que tenía el archivo cuando se leyó `doc`, tomada en
    /// la misma lectura.
    pub token: Option<String>,
}

/// Una obra de M1.1 que no dice en qué moneda están sus importes. El programa no
/// la supone: hay que preguntarla antes de actualizar la obra (D-072). Trae lo que
/// ayuda a contestar y a qué se aplicará la respuesta.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MissingCurrency {
    /// Nombre de la obra.
    pub project: String,
    /// Moneda secundaria de la obra y su tipo de cambio, si los tenía.
    pub secondary: Option<(String, Decimal)>,
    /// Precios unitarios de la hoja, distintos de cero.
    pub unit_prices: usize,
    /// Precios unitarios de las versiones guardadas, distintos de cero.
    pub version_prices: usize,
    /// Versiones congeladas que tienen algún precio.
    pub frozen_versions: usize,
    /// Recursos con costo.
    pub resource_costs: usize,
    /// Registros iniciales del historial que se van a crear, uno por recurso.
    pub first_records: usize,
}

/// Resultado de abrir una obra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opening {
    Ready(Box<Opened>),
    /// No se leyó: primero hay que decir su moneda.
    NeedsCurrency(Box<MissingCurrency>),
}

/// Obra leída para revisarla, buscarla o tomar algo de ella, sin abrirla. Si no
/// dice su moneda, [`Self::currencies`] no la inventa.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peek {
    doc: ProjectDocument,
    has_currency: bool,
    undated: BTreeSet<ResourceId>,
}

impl Peek {
    /// `has_currency` es `false` si las monedas de `doc` no son de la obra.
    pub fn new(doc: ProjectDocument, has_currency: bool) -> Self {
        Self { doc, has_currency, undated: BTreeSet::new() }
    }
    /// Los que en su archivo tienen un costo sin fecha: la que trae `doc` es la del día en
    /// que se leyó (D‑054), no un dato de la obra.
    pub fn with_undated(self, undated: BTreeSet<ResourceId>) -> Self {
        Self { undated, ..self }
    }
    pub fn undated(&self) -> &BTreeSet<ResourceId> {
        &self.undated
    }
    pub fn info(&self) -> &ProjectInfo {
        &self.doc.info
    }
    pub fn budget(&self) -> &Budget {
        &self.doc.budget
    }
    pub fn sheet(&self) -> &SheetSettings {
        &self.doc.sheet
    }
    pub fn versions(&self) -> &VersionList {
        &self.doc.versions
    }
    pub fn formulas(&self) -> &CostFormulaSet {
        &self.doc.catalog.formulas
    }
    /// Sus recursos, para buscarlos o copiarlos. Si la obra no dice su moneda, las del
    /// catálogo no son suyas: pregunte antes con [`Self::currencies`].
    pub fn catalog(&self) -> &Catalog {
        &self.doc.catalog
    }
    /// La obra leída. Pregunte antes con [`Self::currencies`] si dice su moneda.
    pub fn into_doc(self) -> ProjectDocument {
        self.doc
    }
    /// `None` si la obra no dice su moneda.
    pub fn currencies(&self) -> Option<&CurrencySet> {
        self.has_currency.then_some(&self.doc.catalog.currencies)
    }
}

/// Persistencia de obras. Cada obra es un archivo independiente.
pub trait ProjectStore {
    /// Escribe la obra completa en `path` (crea el archivo si no existe).
    fn save(&self, path: &Path, doc: &ProjectDocument) -> Result<(), StoreFailure>;
    /// Lee una obra desde `path`, aplicando migraciones si es de una versión anterior.
    /// Falla si la obra no dice su moneda.
    fn load(&self, path: &Path) -> Result<ProjectDocument, StoreFailure>;
    /// Como [`Self::load`], pero también devuelve los avisos para el usuario, y si la
    /// obra no dice su moneda contesta [`Opening::NeedsCurrency`]. `currency` es la que
    /// eligió el usuario para esa obra; si el archivo ya dice la suya, falla.
    fn open(&self, path: &Path, currency: Option<&str>) -> Result<Opening, StoreFailure> {
        let _ = currency;
        let doc = self.load(path)?;
        Ok(Opening::Ready(Box::new(Opened { doc, notices: Vec::new(), token: self.save_token(path) })))
    }
    /// Lee una obra sin abrirla, ver [`Peek`].
    fn peek(&self, path: &Path) -> Result<Peek, StoreFailure> {
        Ok(Peek::new(self.load(path)?, true))
    }
    /// Copia consistente de un archivo de obra (respaldo).
    fn backup(&self, source: &Path, destination: &Path) -> Result<(), StoreFailure>;

    /// Guarda escribiendo solo lo que cambió respecto a `base`. Sin `base` el
    /// contenido sustituye al archivo que hubiera, por decisión del usuario. La
    /// implementación por omisión reescribe todo.
    fn save_changes(
        &self,
        path: &Path,
        base: Option<&SavedBase>,
        doc: &ProjectDocument,
    ) -> Result<SaveReport, StoreFailure> {
        let _ = base;
        self.save(path, doc)?;
        Ok(SaveReport { incremental: false, rows_written: 0, token: String::new(), notices: Vec::new() })
    }

    /// Como [`Self::save_watched`], sobre un archivo que se eligió en «Guardar como» y que es de
    /// la obra de `base`: la que se movió o una copia de ella (RN‑72a).
    fn save_chosen(
        &self,
        path: &Path,
        base: &SavedBase,
        doc: &ProjectDocument,
        control: &Control,
    ) -> Result<SaveReport, StoreFailure> {
        self.save_watched(path, Some(base), doc, control)
    }

    /// Escribe la obra completa en lugar de una copia de ella. La obra sigue en `own` y tenía la
    /// marca `token`: si al final ya tiene otra, no se escribe nada (D‑217).
    fn save_over_copy(
        &self,
        path: &Path,
        own: &Path,
        token: &str,
        doc: &ProjectDocument,
        control: &Control,
    ) -> Result<SaveReport, StoreFailure> {
        let _ = (own, token);
        self.save_watched(path, None, doc, control)
    }

    /// Ese documento, leído de la obra de `path`. Leerlo falla si no está ahí.
    fn document_in(&self, path: &Path, document: &Attachment) -> Option<Arc<dyn StoredContent>> {
        let _ = (path, document);
        None
    }

    /// Como [`Self::save_changes`], con avance y cancelación. Desde que devuelve el control
    /// marcado como hecho ya no se cancela; antes, cancelar no cambia ningún archivo.
    fn save_watched(
        &self,
        path: &Path,
        base: Option<&SavedBase>,
        doc: &ProjectDocument,
        control: &Control,
    ) -> Result<SaveReport, StoreFailure> {
        control.commit().map_err(|_| StoreFailure(CANCELED_TEXT.into()))?;
        self.save_changes(path, base, doc)
    }

    /// Como [`Self::backup`], con avance y cancelación.
    fn backup_watched(&self, source: &Path, destination: &Path, control: &Control) -> Result<(), StoreFailure> {
        control.check().map_err(|_| StoreFailure(CANCELED_TEXT.into()))?;
        self.backup(source, destination)
    }

    /// Marca de guardado del archivo (si el almacén la maneja).
    fn save_token(&self, path: &Path) -> Option<String> {
        let _ = path;
        None
    }
}

/// Biblioteca leída, con su identidad, su marca de guardado y los avisos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedLibrary {
    pub doc: LibraryDocument,
    /// UUID del archivo; con él la obra recuerda de dónde copió un recurso.
    pub file_uid: String,
    pub token: String,
    pub notices: Vec<String>,
}

/// Quién es una biblioteca, sin leer sus recursos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryIdentity {
    pub file_uid: String,
    pub info: LibraryInfo,
    /// Marca del último guardado: si cambia, alguien la guardó.
    pub token: String,
    pub resources: usize,
}

/// Persistencia de bibliotecas de referencia (`.neodapuslib`).
pub trait LibraryStore {
    /// La lee completa. No la modifica, tampoco si es de un esquema anterior.
    fn open(&self, path: &Path) -> Result<OpenedLibrary, StoreFailure>;
    /// Su identidad. Rechaza lo mismo que [`Self::open`] por tipo y versión, pero no revisa
    /// su contenido.
    fn identity(&self, path: &Path) -> Result<LibraryIdentity, StoreFailure>;
    /// Crea una vacía. Falla si ya hay un archivo con ese nombre.
    fn create(&self, path: &Path, doc: &LibraryDocument) -> Result<OpenedLibrary, StoreFailure> {
        self.create_watched(path, doc, &Control::new())
    }
    /// Guarda lo que cambió respecto a `base`, todo o nada (RN‑72). Falla si otra sesión la
    /// cambió después de leer `base` o si el archivo ya no está.
    fn save(&self, path: &Path, base: &OpenedLibrary, doc: &LibraryDocument) -> Result<OpenedLibrary, StoreFailure> {
        self.save_watched(path, base, doc, &Control::new())
    }
    /// Como [`Self::save`], con avance y cancelación. Los avisos quedan en lo que devuelve.
    fn save_watched(
        &self,
        path: &Path,
        base: &OpenedLibrary,
        doc: &LibraryDocument,
        control: &Control,
    ) -> Result<OpenedLibrary, StoreFailure>;
    /// Como [`Self::create`], con avance y cancelación.
    fn create_watched(
        &self,
        path: &Path,
        doc: &LibraryDocument,
        control: &Control,
    ) -> Result<OpenedLibrary, StoreFailure>;
    /// Copia consistente del archivo de una biblioteca (respaldo). Es la misma biblioteca.
    fn backup(&self, source: &Path, destination: &Path, control: &Control) -> Result<(), StoreFailure>;
}

/// Archivos completos, para respaldarlos y restaurarlos. Lo que un archivo es lo dice su
/// contenido, no su extensión (RN‑69).
pub trait ArchiveStore {
    /// `None` si no es de NEODAPUS o está vacío.
    fn kind(&self, path: &Path) -> Result<Option<FileKind>, StoreFailure>;
    /// Copia consistente, página por página. Conserva la identidad del archivo.
    fn copy(&self, source: &Path, to: &Path, kind: FileKind, control: &Control) -> Result<(), StoreFailure>;
    /// Lo abre completo, con el contenido de sus documentos. Devuelve los que están
    /// alterados, que no impiden respaldar (RN‑57); es un error si uno no se puede leer.
    fn check(&self, path: &Path, kind: FileKind, control: &Control) -> Result<Vec<String>, StoreFailure>;
    /// Pone un archivo terminado en su lugar, en un solo paso. Si ahí quedó un guardado a
    /// medias, no deja nada suyo que dañe al que llega. Sin `replace` no sustituye a ninguno.
    fn place(&self, from: &Path, to: &Path, replace: bool) -> std::io::Result<()>;
}
