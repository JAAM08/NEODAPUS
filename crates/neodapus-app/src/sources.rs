//! Buscar en varios archivos a la vez: la biblioteca activa, otras obras y la obra abierta
//! (manual OPUS, pág. 65; diseño §6.4).
//!
//! Los demás archivos se leen sin abrirlos para editar y sin cambiarlos. Un resultado se
//! reconoce por su archivo y su número interno: el mismo número es otro recurso en otro
//! archivo.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use neodapus_calc::CostTable;
use neodapus_domain::text::natural_cmp;
use neodapus_domain::{Catalog, Resource, ResourceColumn, ResourceId, norm_v1};

use crate::document::{LibraryDocument, ProjectDocument};
use crate::filters::{CellValue, ListFilter};
use crate::ports::{Peek, StoreFailure};
use crate::resource_list::{FamilyFilter, OldPrices, Placed, cell_value, compare, tie};
use crate::resource_search::{ResourceQuery, matching, words};
use crate::transfer::{Source, SourceName};

/// Un archivo leído para buscar en él y copiar de él.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFile {
    pub path: PathBuf,
    pub name: SourceName,
    /// Su catálogo y su redondeo; lo demás viene vacío.
    pub doc: ProjectDocument,
    /// `false` en una obra que no dice su moneda.
    pub has_currency: bool,
    /// Los que tienen un costo sin fecha: la que trae `doc` es la del día en que se leyó.
    pub undated: BTreeSet<ResourceId>,
    /// Cómo estaba el archivo al leerlo, ver [`SourceStore::mark`].
    pub mark: String,
}

impl SourceFile {
    pub fn of_library(path: &Path, file_uid: String, library: &LibraryDocument, mark: String) -> Self {
        let name = SourceName::Library { file_uid, name: library.info.name.clone() };
        Self {
            path: path.into(),
            name,
            doc: crate::session::container(library),
            has_currency: true,
            undated: BTreeSet::new(),
            mark,
        }
    }

    pub fn of_project(path: &Path, peek: Peek, mark: String) -> Self {
        let (has_currency, undated) = (peek.currencies().is_some(), peek.undated().clone());
        let mut doc = peek.into_doc();
        let name = SourceName::Project { name: doc.info.name.clone() };
        // La hoja y las versiones no se usan aquí y pueden ser enormes.
        doc = ProjectDocument { info: doc.info, catalog: doc.catalog, ..ProjectDocument::default() };
        Self { path: path.into(), name, doc, has_currency, undated, mark }
    }
}

/// Lectura de los archivos en que se busca, sean obras o bibliotecas.
pub trait SourceStore {
    /// Lo lee completo. Nunca lo modifica.
    fn read_source(&self, path: &Path) -> Result<SourceFile, StoreFailure>;
    /// Una marca que cambia si alguien lo guarda. No lee sus recursos.
    fn mark(&self, path: &Path) -> Result<String, StoreFailure>;
}

/// Un archivo leído, con sus costos ya calculados.
#[derive(Clone, Debug)]
pub struct Book {
    pub file: SourceFile,
    pub costs: CostTable,
}

impl Book {
    pub fn read(store: &dyn SourceStore, path: &Path) -> Result<Self, StoreFailure> {
        let file = store.read_source(path)?;
        let costs = CostTable::compute(&file.doc.catalog, file.doc.info.rounding.strategy);
        Ok(Self { file, costs })
    }

    /// Por qué el archivo no es el de esa biblioteca: en la ruta de una registrada puede haber
    /// ahora otra, y no se usa sin que el usuario lo decida (D‑150).
    pub fn check_library(&self, file_uid: &str) -> Result<(), String> {
        match &self.file.name {
            SourceName::Library { file_uid: is, .. } if is == file_uid => Ok(()),
            SourceName::Library { name, .. } => Err(format!(
                "en su lugar hay otra biblioteca, «{name}»; en Insumos › Biblioteca puede buscar la suya o registrar esa"
            )),
            SourceName::Project { name } => Err(format!("en su lugar hay una obra, «{name}»")),
        }
    }

    /// `true` si ese recurso sigue siendo el mismo en otra lectura del archivo. El número
    /// solo no basta: el archivo pudo cambiarse por otro.
    pub fn is_same(&self, id: ResourceId, now: &Self) -> bool {
        let get = |b: &'_ Self| b.file.doc.catalog.resources.get(id).cloned();
        // Una obra anterior a M1.2 no guarda identidades: se reconoce por su clave.
        get(self)
            .zip(get(now))
            .is_some_and(|(a, b)| a.uid == b.uid || (a.kind, norm_v1(&a.code)) == (b.kind, norm_v1(&b.code)))
    }

    pub fn source(&self) -> Source<'_> {
        let f = &self.file;
        Source {
            name: &f.name,
            catalog: &f.doc.catalog,
            has_currency: f.has_currency,
            rounding: f.doc.info.rounding.strategy,
            undated: &f.undated,
            carry: &crate::carry::NOTHING,
        }
    }

    pub fn shelf(&self) -> Shelf<'_> {
        Shelf {
            catalog: &self.file.doc.catalog,
            costs: &self.costs,
            has_currency: self.file.has_currency,
            undated: &self.file.undated,
        }
    }
}

/// Un catálogo donde se busca, con sus costos.
#[derive(Clone, Copy)]
pub struct Shelf<'a> {
    pub catalog: &'a Catalog,
    pub costs: &'a CostTable,
    pub has_currency: bool,
    /// Los que tienen un costo sin fecha, ver [`SourceFile::undated`].
    pub undated: &'a BTreeSet<ResourceId>,
}

/// En una obra abierta todo precio tiene su fecha.
pub static ALL_DATED: BTreeSet<ResourceId> = BTreeSet::new();

impl Shelf<'_> {
    /// La fecha del precio, si su archivo la dice.
    pub fn price_date(&self, r: &Resource) -> Option<NaiveDate> {
        r.cost_date().filter(|_| !self.undated.contains(&r.id))
    }
}

/// Familia por su nombre: sus números cambian de un archivo a otro (RN‑33).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum FamilyChoice {
    #[default]
    All,
    None,
    /// Con lo de sus subfamilias.
    Family(String),
    Subfamily(String, String),
}

impl FamilyChoice {
    /// La misma familia en ese catálogo. `None` si no la tiene.
    fn within(&self, c: &Catalog) -> Option<FamilyFilter> {
        match self {
            Self::All => Some(FamilyFilter::All),
            Self::None => Some(FamilyFilter::None),
            Self::Family(f) => c.families.find(None, f).map(FamilyFilter::Family),
            Self::Subfamily(f, s) => c.families.find(Some(c.families.find(None, f)?), s).map(FamilyFilter::Subfamily),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::All => "Todas las familias".into(),
            Self::None => "Sin familia".into(),
            Self::Family(f) => f.clone(),
            Self::Subfamily(f, s) => format!("{f} › {s}"),
        }
    }
}

/// Las familias y subfamilias de todos los catálogos, cada una una vez, por nombre.
pub fn family_names(shelves: &[Shelf<'_>]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for c in shelves.iter().map(|s| s.catalog) {
        for f in c.families.children(None) {
            let at = out.iter().position(|(n, _)| norm_v1(n) == norm_v1(&f.name)).unwrap_or_else(|| {
                out.push((f.name.clone(), Vec::new()));
                out.len() - 1
            });
            for s in c.families.children(Some(f.id)) {
                if !out[at].1.iter().any(|n| norm_v1(n) == norm_v1(&s.name)) {
                    out[at].1.push(s.name.clone());
                }
            }
        }
    }
    out.sort_by(|a, b| natural_cmp(&a.0, &b.0));
    out.iter_mut().for_each(|(_, subs)| subs.sort_by(|a, b| natural_cmp(a, b)));
    out
}

/// Lo que se pide al buscar en varios archivos.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceQuery {
    /// Su `family` no se usa: manda la de aquí, que va por nombre.
    pub base: ResourceQuery,
    pub family: FamilyChoice,
    /// Solo los que no tienen un precio reciente. Los que no tienen precio van al final.
    pub old_prices: Option<OldPrices>,
    /// Condiciones por columna (diseño T27).
    pub filters: Vec<ListFilter>,
    /// Basta con cumplir una.
    pub any: bool,
}

/// Por qué se ordenan los resultados.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SortBy {
    Source,
    Column(ResourceColumn),
}

/// Un resultado: en qué catálogo de los buscados y cuál es ahí.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hit {
    pub source: usize,
    pub id: ResourceId,
}

/// Busca en cada catálogo y junta los resultados, ordenados.
pub fn search(shelves: &[Shelf<'_>], q: &SourceQuery, sort: &[(SortBy, bool)]) -> Vec<Hit> {
    let words = words(&q.base.text);
    let mut found: Vec<(usize, &Resource)> = Vec::new();
    for (n, shelf) in shelves.iter().enumerate() {
        let Some(family) = q.family.within(shelf.catalog) else { continue };
        let base = ResourceQuery { family, ..q.base.clone() };
        let passes = |r: &Resource| {
            let one = |f: &ListFilter| {
                let value = match f.column {
                    ResourceColumn::PriceDate => shelf.price_date(r).map_or(CellValue::None, CellValue::Date),
                    c => cell_value(shelf.catalog, shelf.costs, r, c),
                };
                f.matches(&value, false)
            };
            q.old_prices.is_none_or(|o| o.is_old(shelf.price_date(r)) != Some(false))
                && (q.filters.is_empty() || if q.any { q.filters.iter().any(one) } else { q.filters.iter().all(one) })
        };
        found.extend(matching(shelf.catalog, &base, &words).filter(|r| passes(r)).map(|r| (n, r)));
    }
    let place = |(n, resource): (usize, _)| Placed { catalog: shelves[n].catalog, costs: shelves[n].costs, resource };
    found.sort_by(|x, y| {
        // Los que no tienen precio, o no dicen su fecha, aparte: no se sabe de cuándo son.
        let missing = |x: &(usize, &Resource)| q.old_prices.is_some() && shelves[x.0].price_date(x.1).is_none();
        let mut o = missing(x).cmp(&missing(y));
        for (by, ascending) in sort {
            if o != Ordering::Equal {
                return o;
            }
            o = match by {
                SortBy::Source => x.0.cmp(&y.0),
                SortBy::Column(ResourceColumn::PriceDate) => {
                    shelves[x.0].price_date(x.1).cmp(&shelves[y.0].price_date(y.1))
                }
                SortBy::Column(c) => currency(&shelves[x.0], *c)
                    .cmp(&currency(&shelves[y.0], *c))
                    .then_with(|| compare(place(*x), place(*y), *c)),
            };
            o = if *ascending { o } else { o.reverse() };
        }
        o.then_with(|| tie(x.1, y.1)).then(x.0.cmp(&y.0))
    });
    found.into_iter().map(|(source, r)| Hit { source, id: r.id }).collect()
}

/// Los importes de monedas distintas no se comparan entre sí: primero van los de una y
/// después los de otra.
fn currency(s: &Shelf<'_>, column: ResourceColumn) -> Option<String> {
    let set = &s.catalog.currencies;
    let code = match column {
        ResourceColumn::NationalCost => &set.national.code,
        ResourceColumn::ForeignCost => &set.foreign.as_ref()?.code,
        ResourceColumn::BaseCost | ResourceColumn::FinalCost => &set.project.code,
        _ => return None,
    };
    s.has_currency.then(|| code.trim().to_uppercase())
}

/// Lo que se dice al filtrar por costo en archivos de distinta moneda (D‑156).
pub const MIXED_CURRENCIES: &str = "Los costos se filtran por su valor numérico. No se realizan conversiones entre \
                                    monedas. Los importes de distintas monedas no son directamente comparables";

/// `true` si algún costo de esos archivos está en otra moneda que el de otro, o si alguno no
/// dice en cuál está.
pub fn mixed_currencies(shelves: &[Shelf<'_>]) -> bool {
    use ResourceColumn as C;
    let differs = |column| {
        let codes = shelves.iter().filter(|s| column != C::ForeignCost || s.catalog.currencies.foreign.is_some());
        codes.map(|s| currency(s, column)).collect::<BTreeSet<_>>().len() > 1
    };
    let undeclared = shelves.len() > 1 && shelves.iter().any(|s| !s.has_currency);
    undeclared || [C::FinalCost, C::NationalCost, C::ForeignCost].into_iter().any(differs)
}

/// Cuántos de los resultados no tienen precio y cuántos tienen uno sin fecha.
pub fn without_price(shelves: &[Shelf<'_>], hits: &[Hit]) -> (usize, usize) {
    let no_price = |h: &&Hit| shelves[h.source].catalog.resources.get(h.id).is_none_or(|r| r.price.is_none());
    let no_date = |h: &&Hit| shelves[h.source].undated.contains(&h.id);
    (hits.iter().filter(no_price).count(), hits.iter().filter(no_date).count())
}

/// Junta rutas que son el mismo archivo.
pub fn distinct(paths: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut seen = BTreeSet::new();
    paths.into_iter().filter(|p| seen.insert(p.canonicalize().unwrap_or_else(|_| p.clone()))).collect()
}
