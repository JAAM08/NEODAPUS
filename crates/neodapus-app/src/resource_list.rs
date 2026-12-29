//! Lo que enseña una lista de recursos: búsqueda, filtros, orden y grupos. Es puro: no
//! dibuja nada y no cambia la obra. Lo usan los ocho catálogos, «Todos los recursos» y
//! «Familias y subfamilias».

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{Datelike, NaiveDate};
use neodapus_calc::{CostTable, FieldOutcome};
#[cfg(test)]
use neodapus_domain::text::natural_reading;
use neodapus_domain::text::{fold, natural_cmp, natural_key};
use neodapus_domain::{
    AttachmentOwner, Catalog, Resource, ResourceColumn, ResourceField, ResourceFieldKind, ResourceId, ResourceKind,
    ResourceList, ResourceStatus, ResourceValue, compound_sign,
};

use crate::field_values;
use crate::filters::{CellValue, FilterOp, ListFilter};
use crate::search::matches;

/// Qué recursos se ven según su estado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StatusFilter {
    #[default]
    All,
    Active,
    Inactive,
    /// Los sustituidos: solo salen aquí (decisión 3 de M1.2.7).
    Merged,
}

impl StatusFilter {
    pub const ALL: [StatusFilter; 4] = [Self::All, Self::Active, Self::Inactive, Self::Merged];
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Activos e inactivos",
            Self::Active => "Solo activos",
            Self::Inactive => "Solo inactivos",
            Self::Merged => "Homologados",
        }
    }
    pub fn accepts(self, status: ResourceStatus) -> bool {
        match self {
            Self::All => status != ResourceStatus::Merged,
            Self::Active => status == ResourceStatus::Active,
            Self::Inactive => status == ResourceStatus::Inactive,
            Self::Merged => status == ResourceStatus::Merged,
        }
    }
}

/// Qué familia se ve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FamilyFilter {
    #[default]
    All,
    /// Los que no tienen familia.
    None,
    /// Una familia con sus subfamilias.
    Family(u64),
    /// Solo lo que está directamente en la familia, sin subfamilia.
    OnlyFamily(u64),
    Subfamily(u64),
}

impl FamilyFilter {
    pub fn accepts(self, catalog: &Catalog, family: Option<u64>) -> bool {
        match self {
            Self::All => true,
            Self::None => family.is_none(),
            Self::OnlyFamily(id) | Self::Subfamily(id) => family == Some(id),
            Self::Family(id) => {
                family == Some(id) || family.and_then(|f| catalog.families.get(f)).is_some_and(|f| f.parent == Some(id))
            }
        }
    }
}

/// De qué proveedor se ven los recursos: el de su ficha.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SupplierFilter {
    #[default]
    All,
    /// Los que no tienen proveedor.
    None,
    One(u64),
}

impl SupplierFilter {
    pub fn accepts(self, supplier: Option<u64>) -> bool {
        match self {
            Self::All => true,
            Self::None => supplier.is_none(),
            Self::One(id) => supplier == Some(id),
        }
    }
}

/// «Sin precio reciente» (§6.4): los precios de más de `days` días el día `today`. Los
/// recursos sin precio también se ven, aparte: no se sabe de cuándo son.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OldPrices {
    pub days: u32,
    pub today: NaiveDate,
}

impl OldPrices {
    /// `true` si el precio tiene más días; `None` si no hay precio. Uno con fecha de
    /// mañana es reciente.
    pub fn is_old(self, date: Option<NaiveDate>) -> Option<bool> {
        date.map(|d| (self.today - d).num_days() > i64::from(self.days))
    }

    /// Lee los días que se escriben. Vacío quita el filtro.
    pub fn read(text: &str, today: NaiveDate) -> Result<Option<Self>, String> {
        let text = text.trim();
        if text.is_empty() {
            return Ok(None);
        }
        match text.parse::<u32>() {
            Ok(days) if days <= MAX_DAYS => Ok(Some(Self { days, today })),
            _ => Err(format!("Escriba los días con un número entero, de 0 a {MAX_DAYS}")),
        }
    }

    pub fn label(self) -> String {
        format!("Precio de más de {} {}", self.days, if self.days == 1 { "día" } else { "días" })
    }
}

/// Cien años.
const MAX_DAYS: u32 = 36_500;

/// Búsqueda en la vista (manual, pág. 66): en todas las columnas de texto o en una, y al
/// inicio o en cualquier lugar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewSearch {
    pub text: String,
    pub column: Option<ResourceColumn>,
    pub at_start: bool,
}

/// Por qué se agrupa (manual, págs. 66 y 67).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GroupBy {
    Kind,
    Family,
    Subfamily,
    Supplier,
    /// Aparta los que no tienen precio al buscar precios viejos. No se elige: va con ese
    /// filtro.
    OldPrices,
    /// Un campo personalizado, por su número (manual, págs. 38 y 66).
    Field(u64),
}

impl GroupBy {
    const FIXED: [GroupBy; 4] = [Self::Kind, Self::Family, Self::Subfamily, Self::Supplier];

    /// Por lo que se puede agrupar en una lista, con sus campos personalizados.
    pub fn options(list: ResourceList, catalog: &Catalog) -> Vec<GroupBy> {
        let fields = catalog.fields_in_order().into_iter().filter(|f| list.shows(f)).map(|f| Self::Field(f.id));
        Self::FIXED.into_iter().filter(|g| g.applies_to(list)).chain(fields).collect()
    }

    pub fn column(self) -> ResourceColumn {
        match self {
            Self::Kind => ResourceColumn::Kind,
            Self::Family => ResourceColumn::Family,
            Self::Subfamily => ResourceColumn::Subfamily,
            Self::Supplier => ResourceColumn::Supplier,
            Self::OldPrices => ResourceColumn::PriceDate,
            Self::Field(id) => ResourceColumn::Field(id),
        }
    }
    pub fn from_column(c: ResourceColumn) -> Option<Self> {
        match c {
            ResourceColumn::Field(id) => Some(Self::Field(id)),
            c => Self::FIXED.into_iter().find(|g| g.column() == c),
        }
    }
    pub fn label(self, fields: &[ResourceField]) -> Cow<'static, str> {
        self.column().name_in(fields)
    }
    /// En un catálogo la naturaleza es siempre la misma, y no todos llevan proveedor.
    pub fn applies_to(self, list: ResourceList) -> bool {
        self.column().applies_to(list)
    }
}

/// Todo lo que decide qué se ve y en qué orden.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListQuery {
    pub search: ViewSearch,
    pub status: StatusFilter,
    /// Naturaleza (solo en listas con varias).
    pub kind: Option<ResourceKind>,
    pub family: FamilyFilter,
    pub supplier: SupplierFilter,
    /// Solo los que no tienen un precio reciente.
    pub old_prices: Option<OldPrices>,
    pub filters: Vec<ListFilter>,
    /// `true` si basta con cumplir uno de los filtros por columna (O).
    pub any: bool,
    /// Columnas por las que se ordena, la primera manda; `true` es ascendente.
    pub sort: Vec<(ResourceColumn, bool)>,
    pub group: Vec<GroupBy>,
    /// Grupos contraídos, por su camino.
    pub collapsed: BTreeSet<String>,
}

impl Default for ListQuery {
    fn default() -> Self {
        Self {
            search: ViewSearch::default(),
            status: StatusFilter::All,
            kind: None,
            family: FamilyFilter::All,
            supplier: SupplierFilter::All,
            old_prices: None,
            filters: Vec::new(),
            any: false,
            sort: vec![(ResourceColumn::Code, true)],
            group: Vec::new(),
            collapsed: BTreeSet::new(),
        }
    }
}

impl ListQuery {
    /// La consulta inicial de una lista: «Todos» empieza agrupada por naturaleza.
    pub fn initial(list: ResourceList) -> Self {
        let group = if list == ResourceList::All { vec![GroupBy::Kind] } else { Vec::new() };
        Self { group, ..Self::default() }
    }

    /// Si algo oculta recursos.
    pub fn is_filtered(&self) -> bool {
        !self.search.text.trim().is_empty()
            || self.status != StatusFilter::All
            || self.kind.is_some()
            || self.family != FamilyFilter::All
            || self.supplier != SupplierFilter::All
            || self.old_prices.is_some()
            || !self.filters.is_empty()
    }

    /// Quita todo lo que oculta recursos; el orden y los grupos se quedan.
    pub fn clear_filters(&mut self) {
        self.search = ViewSearch::default();
        self.set_status(StatusFilter::All);
        self.kind = None;
        self.family = FamilyFilter::All;
        self.supplier = SupplierFilter::All;
        self.old_prices = None;
        self.filters.clear();
        self.any = false;
    }

    /// Cambia el estado que se ve. Al salir de los homologados, su columna ya no ordena.
    pub fn set_status(&mut self, status: StatusFilter) {
        self.status = status;
        if status != StatusFilter::Merged {
            self.sort.retain(|(c, _)| *c != ResourceColumn::ReplacedBy);
            if self.search.column == Some(ResourceColumn::ReplacedBy) {
                self.search.column = None;
            }
        }
        if self.sort.is_empty() {
            self.sort.push((ResourceColumn::Code, true));
        }
    }

    /// Quita lo que pregunta por un campo personalizado que ya no existe o no vale en esa
    /// lista: si no, seguiría ocultando recursos sin que se vea por qué.
    pub fn forget_missing_fields(&mut self, list: ResourceList, catalog: &Catalog) {
        let gone = |c: ResourceColumn| match c {
            ResourceColumn::Field(id) => !catalog.fields.get(id).is_some_and(|f| list.shows(f)),
            _ => false,
        };
        self.filters.retain(|f| !gone(f.column));
        self.group.retain(|g| !gone(g.column()));
        self.search.column = self.search.column.filter(|c| !gone(*c));
        if self.sort.iter().any(|(c, _)| gone(*c)) {
            self.sort.retain(|(c, _)| !gone(*c));
            if self.sort.is_empty() {
                self.sort.push((ResourceColumn::Code, true));
            }
        }
    }

    /// Clic en el título de una columna: la ordena; otro clic invierte. Con Mayús se
    /// agrega como criterio (manual, pág. 70).
    pub fn sort_click(&mut self, column: ResourceColumn, add: bool) {
        let at = self.sort.iter().position(|(c, _)| *c == column);
        match (at, add) {
            (Some(i), true) => self.sort[i].1 = !self.sort[i].1,
            (None, true) => self.sort.push((column, true)),
            (Some(_), false) if self.sort.len() == 1 => self.sort[0].1 = !self.sort[0].1,
            _ => self.sort = vec![(column, true)],
        }
    }
}

/// Renglón de la lista.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListRow {
    Group { depth: usize, by: GroupBy, label: String, path: String, count: usize, collapsed: bool },
    Item(ResourceId),
}

/// Lo que se ve.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListView {
    pub rows: Vec<ListRow>,
    /// Los recursos a la vista, sin los de grupos contraídos.
    pub ids: Vec<ResourceId>,
    /// Los que cumplen los filtros, también en grupos contraídos.
    pub matching: usize,
    /// Todos los de la lista, sin filtros.
    pub total: usize,
}

/// Valor de una columna para filtrar. Un costo capturado en cero es un valor (RN‑08a).
pub fn cell_value(catalog: &Catalog, costs: &CostTable, r: &Resource, column: ResourceColumn) -> CellValue {
    let text = |s: &str| CellValue::Text(s.to_string());
    let number = |v: Option<rust_decimal::Decimal>| v.map_or(CellValue::None, CellValue::Number);
    let date = |d: Option<NaiveDate>| d.map_or(CellValue::None, CellValue::Date);
    let derived =
        |last: bool| costs.get(r.id).and_then(|c| if last { c.final_cost.as_ref().ok() } else { c.base.as_ref().ok() });
    let (family, subfamily) = family_names(catalog, r.family);
    match column {
        ResourceColumn::Status => text(r.status.label()),
        ResourceColumn::Compound => text(compound_sign(r)),
        ResourceColumn::Code => text(&r.code),
        ResourceColumn::UserCode => text(&r.user_code),
        ResourceColumn::Description => text(&r.description),
        ResourceColumn::Unit => text(&r.unit),
        ResourceColumn::Kind => text(r.kind.label()),
        ResourceColumn::Family => text(family),
        ResourceColumn::Subfamily => text(subfamily),
        ResourceColumn::NationalCost => number(r.price.and_then(|p| p.national).map(|m| m.0)),
        ResourceColumn::ForeignCost => number(r.price.and_then(|p| p.foreign).map(|m| m.0)),
        ResourceColumn::BaseCost => number(derived(false).map(|m| m.0)),
        ResourceColumn::FinalCost => number(derived(true).map(|m| m.0)),
        ResourceColumn::PriceDate => date(r.cost_date()),
        ResourceColumn::Supplier => text(supplier_name(catalog, r.supplier)),
        ResourceColumn::Date => date(r.date),
        ResourceColumn::ReplacedBy => text(&replaced_by(catalog, r)),
        ResourceColumn::Documents => counted(document_count(catalog, r.id)),
        ResourceColumn::Index(n) => number(r.indices.get(usize::from(n).wrapping_sub(1)).copied().flatten()),
        ResourceColumn::Field(id) => match r.values.get(&id) {
            Some(ResourceValue::Text(t)) => text(t),
            Some(ResourceValue::Number(n)) => number(Some(*n)),
            Some(ResourceValue::Date(d)) => date(Some(*d)),
            Some(ResourceValue::Flag(b)) => text(if *b { "Sí" } else { "No" }),
            None => match costs.field(catalog, r, id) {
                Some(FieldOutcome::Value(n)) => number(Some(n)),
                _ => CellValue::None,
            },
        },
    }
}

/// Sin documentos no hay dato: «está vacío» son los que no tienen ninguno.
fn counted(n: usize) -> CellValue {
    if n == 0 { CellValue::None } else { CellValue::Number(n.into()) }
}

/// Cuántos documentos tiene un recurso.
pub fn document_count(catalog: &Catalog, id: ResourceId) -> usize {
    crate::attachments::of_owner(catalog, AttachmentOwner::Resource(id)).count()
}

/// Cuántos tiene cada recurso, contados de una vez: ordenar o filtrar miles pregunta muchas
/// veces por cada uno.
fn document_counts(catalog: &Catalog) -> HashMap<ResourceId, usize> {
    let mut out = HashMap::new();
    for a in catalog.attachments.all() {
        if let AttachmentOwner::Resource(id) = a.owner {
            *out.entry(id).or_default() += 1;
        }
    }
    out
}

/// Clave y descripción del que sustituye a un homologado; vacío si no lo está.
pub fn replaced_by(catalog: &Catalog, r: &Resource) -> String {
    let by = r.merged_into.and_then(|id| catalog.resources.get(id));
    by.map(|t| format!("{} · {}", t.code, t.description)).unwrap_or_default()
}

/// Nombre del proveedor de un recurso; vacío si no tiene.
pub fn supplier_name(catalog: &Catalog, id: Option<u64>) -> &str {
    id.and_then(|id| catalog.suppliers.get(id)).map_or("", |s| &s.name)
}

/// Nombre de la familia y de la subfamilia de un recurso; vacíos si no tiene.
pub fn family_names(catalog: &Catalog, id: Option<u64>) -> (&str, &str) {
    let Some(f) = id.and_then(|id| catalog.families.get(id)) else { return ("", "") };
    match f.parent.and_then(|p| catalog.families.get(p)) {
        Some(p) => (&p.name, &f.name),
        None => (&f.name, ""),
    }
}

fn search_accepts(catalog: &Catalog, costs: &CostTable, list: ResourceList, r: &Resource, s: &ViewSearch) -> bool {
    let wanted = s.text.trim();
    if wanted.is_empty() {
        return true;
    }
    let starts = |t: &str| fold(t.trim_start()).starts_with(&fold(wanted));
    if let Some(c) = s.column {
        let shown = match cell_value(catalog, costs, r, c) {
            CellValue::Text(t) => t,
            CellValue::Number(n) => n.normalize().to_string(),
            CellValue::Date(d) => d.format("%d/%m/%Y").to_string(),
            CellValue::None => return false,
        };
        return if s.at_start { starts(&shown) } else { fold(&shown).contains(&fold(wanted)) };
    }
    let (family, subfamily) = family_names(catalog, r.family);
    let supplier = supplier_name(catalog, r.supplier);
    let mut fields = vec![r.code.as_str(), &r.user_code, &r.description, &r.unit, family, subfamily, supplier];
    fields.extend(r.values.iter().filter_map(|(id, v)| match v {
        ResourceValue::Text(t) if catalog.fields.get(*id).is_some_and(|f| list.shows(f)) => Some(t.as_str()),
        _ => None,
    }));
    if s.at_start { fields.iter().any(|t| starts(t)) } else { matches(wanted, &fields.join(" ")) }
}

/// Un recurso con el catálogo y los costos de su archivo.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) struct Placed<'a> {
    pub catalog: &'a Catalog,
    pub costs: &'a CostTable,
    pub resource: &'a Resource,
}

/// Un dato que falta va antes que cualquiera; uno que falla, antes que todos.
#[cfg(test)]
pub(crate) fn compare(x: Placed<'_>, y: Placed<'_>, column: ResourceColumn) -> Ordering {
    use ResourceColumn as C;
    let (a, b) = (x.resource, y.resource);
    match column {
        C::Kind => a.kind.cmp(&b.kind),
        C::Status => a.status.key().cmp(b.status.key()),
        C::BaseCost | C::FinalCost => {
            let value = |p: Placed<'_>| {
                p.costs.get(p.resource.id).map_or((1, None), |c| {
                    let v = if column == C::FinalCost { &c.final_cost } else { &c.base };
                    v.as_ref().map_or((0, None), |m| (2, Some(m.0)))
                })
            };
            value(x).cmp(&value(y))
        }
        _ => match (cell_value(x.catalog, x.costs, a, column), cell_value(y.catalog, y.costs, b, column)) {
            // Dos escrituras de lo mismo empatan: deciden los demás criterios.
            (CellValue::Text(x), CellValue::Text(y)) => natural_reading(&x, &y),
            (CellValue::Number(x), CellValue::Number(y)) => x.cmp(&y),
            (CellValue::Date(x), CellValue::Date(y)) => x.cmp(&y),
            (CellValue::None, CellValue::None) => Ordering::Equal,
            (CellValue::None, _) => Ordering::Less,
            (_, CellValue::None) => Ordering::Greater,
            _ => Ordering::Equal,
        },
    }
}

/// El orden entre dos que empatan: por clave.
#[cfg(test)]
pub(crate) fn tie(a: &Resource, b: &Resource) -> Ordering {
    natural_cmp(&a.code, &b.code).then(a.kind.cmp(&b.kind)).then(a.id.0.cmp(&b.id.0))
}

/// Lo que compara una columna, leído una vez por recurso y no en cada comparación. Ordena
/// igual que [`compare`]: sin dato, antes.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum SortKey {
    None,
    Kind(ResourceKind),
    Word(&'static str),
    Rank(u8, Option<rust_decimal::Decimal>),
    Count(usize),
    Number(rust_decimal::Decimal),
    Date(chrono::NaiveDate),
    Text(String),
}

/// Lee la llave de orden de los recursos de un archivo.
pub(crate) struct Keys<'a> {
    catalog: &'a Catalog,
    costs: &'a CostTable,
    /// Cuántos documentos tiene cada uno, si se ordena por eso.
    documents: Option<HashMap<ResourceId, usize>>,
}

impl<'a> Keys<'a> {
    pub fn new(catalog: &'a Catalog, costs: &'a CostTable, columns: impl IntoIterator<Item = ResourceColumn>) -> Self {
        let counts = columns.into_iter().any(|c| c == ResourceColumn::Documents);
        Self { catalog, costs, documents: counts.then(|| document_counts(catalog)) }
    }

    pub fn of(&self, r: &Resource, column: ResourceColumn) -> SortKey {
        use ResourceColumn as C;
        let (catalog, costs) = (self.catalog, self.costs);
        let calculated = |id| catalog.fields.get(id).is_some_and(|f| f.kind == ResourceFieldKind::Formula);
        match column {
            C::Kind => SortKey::Kind(r.kind),
            C::Status => SortKey::Word(r.status.key()),
            // Los textos largos, sin copiarlos antes.
            C::Code => SortKey::Text(natural_key(&r.code)),
            C::Description => SortKey::Text(natural_key(&r.description)),
            C::Unit => SortKey::Text(natural_key(&r.unit)),
            C::Documents => {
                SortKey::Count(self.documents.as_ref().and_then(|d| d.get(&r.id)).copied().unwrap_or_default())
            }
            C::BaseCost | C::FinalCost => costs.get(r.id).map_or(SortKey::Rank(1, None), |c| {
                let v = if column == C::FinalCost { &c.final_cost } else { &c.base };
                v.as_ref().map_or(SortKey::Rank(0, None), |m| SortKey::Rank(2, Some(m.0)))
            }),
            C::Field(id) if calculated(id) => match costs.field(catalog, r, id) {
                Some(FieldOutcome::Error(_)) => SortKey::Rank(0, None),
                Some(FieldOutcome::Value(n)) => SortKey::Rank(2, Some(n)),
                Some(FieldOutcome::Missing(_)) | None => SortKey::Rank(1, None),
            },
            _ => match cell_value(catalog, costs, r, column) {
                CellValue::None => SortKey::None,
                CellValue::Number(n) => SortKey::Number(n),
                CellValue::Date(d) => SortKey::Date(d),
                // Dos escrituras de lo mismo empatan: deciden los demás criterios.
                CellValue::Text(t) => SortKey::Text(natural_key(&t)),
            },
        }
    }
}

/// Ordena por varias columnas; los empates, por clave.
pub fn sort(catalog: &Catalog, costs: &CostTable, v: &mut [&Resource], by: &[(ResourceColumn, bool)]) {
    let keys = Keys::new(catalog, costs, by.iter().map(|(c, _)| *c));
    let mut keyed: Vec<(Vec<SortKey>, String, &Resource)> =
        v.iter().map(|r| (by.iter().map(|(c, _)| keys.of(r, *c)).collect(), natural_key(&r.code), *r)).collect();
    keyed.sort_by(|(a, code_a, x), (b, code_b, y)| {
        for (i, (_, ascending)) in by.iter().enumerate() {
            let o = a[i].cmp(&b[i]);
            if o != Ordering::Equal {
                return if *ascending { o } else { o.reverse() };
            }
        }
        // Lo mismo que [`tie`].
        let last = |r: &Resource| (r.kind, r.id.0);
        code_a.cmp(code_b).then_with(|| x.code.cmp(&y.code)).then_with(|| last(x).cmp(&last(y)))
    });
    for (place, (.., r)) in v.iter_mut().zip(keyed) {
        *place = r;
    }
}

/// Dónde va un grupo entre los demás: los que no tienen el dato, al final; un número o una
/// fecha, por su valor y no por cómo se escribe.
type GroupKey = (bool, Option<ResourceKind>, Option<rust_decimal::Decimal>, NaturalText);

/// El grupo de un recurso por un campo personalizado.
fn field_group(catalog: &Catalog, costs: &CostTable, r: &Resource, id: u64) -> GroupKey {
    let Some(f) = catalog.fields.get(id) else { return (true, None, None, NaturalText(String::new())) };
    let missing = |text: String| (true, None, None, NaturalText(text));
    let number = |n| (false, None, Some(n), NaturalText(field_values::shown_number(f, n, costs.rounding())));
    match (r.values.get(&id), costs.field(catalog, r, id)) {
        (Some(ResourceValue::Number(n)), _) => number(*n),
        (None, Some(FieldOutcome::Value(n))) => number(n),
        (Some(v), _) => {
            let at = if let ResourceValue::Date(d) = v { Some(d.num_days_from_ce().into()) } else { None };
            // Un texto de varios renglones se ve corrido, como en su celda.
            let text = field_values::shown(f, v, costs.rounding()).replace('\n', " ");
            (false, None, at, NaturalText(text))
        }
        (None, Some(FieldOutcome::Error(_))) => missing("Error".into()),
        (None, _) => missing(format!("Sin «{}»", f.name)),
    }
}

/// Nombre del grupo de un recurso y si es de los que no tienen el dato.
fn group_of(catalog: &Catalog, q: &ListQuery, r: &Resource, by: GroupBy, with_family: bool) -> (bool, String) {
    let (family, sub) = family_names(catalog, r.family);
    match by {
        // Tiene su propia función: necesita los costos.
        GroupBy::Field(_) => (true, String::new()),
        GroupBy::Kind => (false, r.kind.catalog_label().to_string()),
        GroupBy::Family if family.is_empty() => (true, "Sin familia".into()),
        GroupBy::Family => (false, family.to_string()),
        GroupBy::Subfamily if sub.is_empty() => (true, "Sin subfamilia".into()),
        // Si no se agrupa también por familia, se dice de cuál es: puede haber dos iguales.
        GroupBy::Subfamily if with_family => (false, sub.to_string()),
        GroupBy::Subfamily => (false, format!("{family} › {sub}")),
        GroupBy::Supplier => match supplier_name(catalog, r.supplier) {
            "" => (true, "Sin proveedor".into()),
            name => (false, name.to_string()),
        },
        GroupBy::OldPrices => match q.old_prices.and_then(|o| o.is_old(r.cost_date()).map(|old| (o, old))) {
            Some((o, true)) => (false, o.label()),
            // El que se está editando se queda a la vista aunque ya tenga precio.
            Some((_, false)) => (false, "Precio reciente".into()),
            None => (true, "Sin precio".into()),
        },
    }
}

/// Arma la lista. `keep` es un recurso que se queda a la vista aunque ya no cumpla los
/// filtros: el que se está editando.
pub fn build(
    catalog: &Catalog,
    costs: &CostTable,
    list: ResourceList,
    q: &ListQuery,
    keep: Option<ResourceId>,
) -> ListView {
    // Los homologados se cuentan y se ven aparte, con su filtro.
    let merged = q.status == StatusFilter::Merged;
    let items: Vec<&Resource> = catalog
        .resources
        .all()
        .iter()
        .filter(|r| (r.status == ResourceStatus::Merged) == merged || Some(r.id) == keep)
        .filter(|r| list == ResourceList::All || list == ResourceList::Kind(r.kind))
        .collect();
    let total = items.len();
    let documents = q.filters.iter().any(|f| f.column == ResourceColumn::Documents).then(|| document_counts(catalog));
    let passes = |r: &Resource| {
        let one = |f: &ListFilter| {
            let value = match &documents {
                Some(d) if f.column == ResourceColumn::Documents => counted(d.get(&r.id).copied().unwrap_or_default()),
                _ => cell_value(catalog, costs, r, f.column),
            };
            f.matches(&value, false)
        };
        q.status.accepts(r.status)
            && q.kind.is_none_or(|k| r.kind == k)
            && q.family.accepts(catalog, r.family)
            && q.supplier.accepts(r.supplier)
            && q.old_prices.is_none_or(|o| o.is_old(r.cost_date()) != Some(false))
            && search_accepts(catalog, costs, list, r, &q.search)
            && (q.filters.is_empty() || if q.any { q.filters.iter().any(one) } else { q.filters.iter().all(one) })
    };
    let mut v: Vec<&Resource> = items.into_iter().filter(|r| Some(r.id) == keep || passes(r)).collect();
    sort(catalog, costs, &mut v, &q.sort);
    let mut out = ListView { matching: v.len(), total, ..ListView::default() };
    // Los que no tienen precio, siempre aparte de los que lo tienen viejo.
    let mut group: Vec<GroupBy> = q.old_prices.map(|_| GroupBy::OldPrices).into_iter().collect();
    group.extend(q.group.iter().copied().filter(|g| g.applies_to(list)));
    push_groups((catalog, costs), q, &group, 0, "", v, &mut out);
    out
}

fn push_groups(
    (catalog, costs): (&Catalog, &CostTable),
    q: &ListQuery,
    group: &[GroupBy],
    depth: usize,
    path: &str,
    items: Vec<&Resource>,
    out: &mut ListView,
) {
    let Some((by, rest)) = group.split_first() else {
        out.ids.extend(items.iter().map(|r| r.id));
        out.rows.extend(items.iter().map(|r| ListRow::Item(r.id)));
        return;
    };
    let with_family = path.split('\u{1f}').any(|p| p.starts_with("Family:"));
    // Se ordenan por nombre; las naturalezas, en su orden de siempre; lo que no tiene, al final.
    let mut groups: BTreeMap<GroupKey, Vec<&Resource>> = BTreeMap::new();
    for r in items {
        let key = if let GroupBy::Field(id) = by {
            field_group(catalog, costs, r, *id)
        } else {
            let (missing, name) = group_of(catalog, q, r, *by, with_family);
            (missing, (*by == GroupBy::Kind).then_some(r.kind), None, NaturalText(name))
        };
        groups.entry(key).or_default().push(r);
    }
    for ((_, _, _, NaturalText(label)), items) in groups {
        let path = format!("{path}\u{1f}{by:?}:{label}");
        let collapsed = q.collapsed.contains(&path);
        out.rows.push(ListRow::Group { depth, by: *by, label, path: path.clone(), count: items.len(), collapsed });
        if !collapsed {
            push_groups((catalog, costs), q, rest, depth + 1, &path, items, out);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NaturalText(String);

impl Ord for NaturalText {
    fn cmp(&self, other: &Self) -> Ordering {
        natural_cmp(&self.0, &other.0)
    }
}

impl PartialOrd for NaturalText {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Condiciones que tienen sentido en una columna de recursos.
pub fn operators(catalog: &Catalog, column: ResourceColumn) -> Vec<FilterOp> {
    use ResourceColumn as C;
    let field = |id| catalog.fields.get(id).map(|f| f.kind);
    let numeric =
        matches!(column, C::Field(id) if field(id).is_some_and(|k| k.is_numeric() || k == ResourceFieldKind::Date));
    let numeric = numeric
        || matches!(
            column,
            C::NationalCost
                | C::ForeignCost
                | C::BaseCost
                | C::FinalCost
                | C::PriceDate
                | C::Date
                | C::Index(_)
                | C::Documents
        );
    FilterOp::LISTS.into_iter().filter(|op| if numeric { !op.is_text_only() } else { !op.is_numeric_only() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::ProjectDocument;
    use neodapus_domain::{CapturedPrice, Money};
    use rust_decimal::Decimal;

    /// Un catálogo con un texto, un calculado que falla y un material que tiene los dos.
    fn with_fields() -> (Catalog, u64, u64) {
        let mut c = Catalog::default();
        let add = |c: &mut Catalog, f| c.fields.add(f).unwrap();
        let text = add(&mut c, ResourceField::new(None, "Norma", ResourceFieldKind::Text));
        let half = ResourceField::new(None, "Mitad", ResourceFieldKind::Formula);
        let half = add(&mut c, ResourceField { expression: "1 / (peso - peso)".into(), ..half });
        let mut r = Resource::new(crate::ids::new_uid(), ResourceKind::Material, "M1", "Cable", "m");
        r.weight_kg = Some(Decimal::ONE);
        r.values.insert(text, ResourceValue::Text("NMX-J-010".into()));
        c.resources.add(r).unwrap();
        (c, text, half)
    }

    /// Lo que pregunta por un campo que ya no existe deja de aplicarse.
    #[test]
    fn a_removed_field_stops_filtering() {
        let (mut c, text, _) = with_fields();
        let column = ResourceColumn::Field(text);
        let mut q = ListQuery {
            filters: vec![ListFilter { column, op: FilterOp::Empty, value: String::new(), second: String::new() }],
            sort: vec![(column, false)],
            ..ListQuery::default()
        };
        q.search.column = Some(column);
        let before = q.clone();
        q.forget_missing_fields(ResourceList::All, &c);
        assert_eq!(q, before);
        c.fields.remove(text).unwrap();
        q.forget_missing_fields(ResourceList::All, &c);
        assert!(q.filters.is_empty() && q.search.column.is_none());
        assert_eq!(q.sort, [(ResourceColumn::Code, true)]);
    }

    /// La búsqueda general también lee los textos de los campos.
    #[test]
    fn the_search_reads_the_text_fields() {
        let (c, ..) = with_fields();
        let costs = CostTable::compute(&c, Default::default());
        let r = &c.resources.all()[0];
        let finds = |text: &str| {
            let s = ViewSearch { text: text.into(), ..ViewSearch::default() };
            search_accepts(&c, &costs, ResourceList::All, r, &s)
        };
        assert!(finds("nmx-j") && finds("cable") && !finds("otra"));
    }

    /// Un calculado con error hace su propio grupo: no es lo mismo que no tener el dato.
    #[test]
    fn an_error_is_its_own_group() {
        let (c, _, half) = with_fields();
        let costs = CostTable::compute(&c, Default::default());
        let key = field_group(&c, &costs, &c.resources.all()[0], half);
        assert_eq!((key.0, key.3.0.as_str()), (true, "Error"));
    }

    /// Generador simple para combinaciones repetibles.
    struct Rng(u64);
    impl Rng {
        fn pick(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 33) as usize) % n
        }
        fn of<T: Copy>(&mut self, v: &[T]) -> T {
            v[self.pick(v.len())]
        }
    }

    fn many(n: usize) -> ProjectDocument {
        let mut doc = crate::demo::demo_document();
        let c = &mut doc.catalog;
        let mut families = vec![None];
        for f in ["Ménsulas", "Barnices", "perfil 10", "Perfil 2"] {
            let id = c.families.add(None, f).unwrap();
            families.push(Some(id));
            families.push(Some(c.families.add(Some(id), "Cable").unwrap()));
        }
        let mut rng = Rng(7);
        for i in 0..n {
            let kind = rng.of(&ResourceKind::ALL);
            let name = rng.of(&["Cable THW", "cáble desnudo", "Ñandú", "Tubo", "ÁNGULO", "Cemento gris"]);
            let mut r = Resource::new(crate::ids::new_uid(), kind, format!("X-{i}"), format!("{name} {i}"), "pza");
            r.user_code = if rng.pick(3) == 0 { format!("u{}", rng.pick(50)) } else { String::new() };
            r.family = rng.of(&families);
            r.is_compound = kind == ResourceKind::Matrix || (kind != ResourceKind::Tool && rng.pick(4) == 0);
            r.indices[0] = (rng.pick(2) == 0).then(|| Decimal::from(rng.pick(5)));
            r.date = NaiveDate::from_ymd_opt(2020 + rng.pick(8) as i32, 1 + rng.pick(12) as u32, 5);
            if rng.pick(5) == 0 {
                r.status = ResourceStatus::Inactive;
            }
            if rng.pick(3) > 0 {
                let national = Some(Money(Decimal::new(rng.pick(9000) as i64, 2)));
                r.price = Some(CapturedPrice { national, foreign: None, date: r.date.unwrap() });
            }
            // Algunos, sustituidos por otro de su naturaleza.
            let same = |x: &&Resource| x.kind == kind && x.status != ResourceStatus::Merged;
            let by = c.resources.all().iter().find(same).map(|x| x.id);
            if let (Some(by), 0) = (by, rng.pick(7)) {
                (r.status, r.merged_into) = (ResourceStatus::Merged, Some(by));
            }
            c.resources.add(r).unwrap();
        }
        doc
    }

    fn costs(doc: &ProjectDocument) -> CostTable {
        CostTable::compute(&doc.catalog, doc.info.rounding.strategy)
    }

    /// La lista coincide con una consulta hecha aparte, sin usar el mismo código, en
    /// miles de combinaciones de búsqueda, filtros, orden y grupos.
    #[test]
    fn the_list_matches_a_reference_query() {
        let doc = many(400);
        let (c, costs) = (&doc.catalog, costs(&doc));
        let plain = |s: &str| -> String {
            s.to_lowercase().replace('á', "a").replace('é', "e").replace('í', "i").replace('ó', "o").replace('ú', "u")
        };
        let mut rng = Rng(99);
        let families: Vec<u64> = c.families.all().iter().map(|f| f.id).collect();
        let mut found = 0;
        for round in 0..1500 {
            let list = rng.of(&[ResourceList::All, ResourceList::Kind(ResourceKind::Material)]);
            let mut q = ListQuery::initial(list);
            q.search.text = rng.of(&["", "", "cable", "CÁBLE 1", "x-1", "u3", "zzz"]).into();
            q.search.column = rng.of(&[None, None, Some(ResourceColumn::Description), Some(ResourceColumn::Code)]);
            q.search.at_start = rng.pick(2) == 0;
            q.status = rng.of(&StatusFilter::ALL);
            q.kind = rng.of(&[None, None, Some(ResourceKind::Material)]);
            let id = rng.of(&families);
            let family_filters = [FamilyFilter::All, FamilyFilter::None, FamilyFilter::Family(id)];
            q.family = rng.of(&family_filters);
            let (low, high) = (rng.pick(40) as i64, 20 + rng.pick(60) as i64);
            if rng.pick(3) == 0 {
                q.filters = vec![
                    ListFilter {
                        column: ResourceColumn::NationalCost,
                        op: FilterOp::Between,
                        value: low.to_string(),
                        second: high.to_string(),
                    },
                    ListFilter {
                        column: ResourceColumn::Description,
                        op: FilterOp::StartsWith,
                        value: "angulo".into(),
                        second: String::new(),
                    },
                ];
                q.any = rng.pick(2) == 0;
            }
            q.group = rng.of(&[&[][..], &[GroupBy::Family], &[GroupBy::Subfamily, GroupBy::Kind]]).to_vec();
            let got = build(c, &costs, list, &q, None);

            let words = plain(&q.search.text);
            let expected: BTreeSet<ResourceId> = c
                .resources
                .all()
                .iter()
                .filter(|r| list == ResourceList::All || r.kind == ResourceKind::Material)
                .filter(|r| q.kind != Some(ResourceKind::Material) || r.kind == ResourceKind::Material)
                .filter(|r| match q.status {
                    StatusFilter::All => r.status != ResourceStatus::Merged,
                    StatusFilter::Merged => r.status == ResourceStatus::Merged,
                    StatusFilter::Active => r.status == ResourceStatus::Active,
                    StatusFilter::Inactive => r.status == ResourceStatus::Inactive,
                })
                .filter(|r| {
                    let label = c.families.label(r.family);
                    let top = c.families.label(Some(id));
                    match q.family {
                        FamilyFilter::None => label.is_empty(),
                        FamilyFilter::Family(_) => label == top || label.starts_with(&format!("{top} › ")),
                        _ => true,
                    }
                })
                .filter(|r| {
                    let family = c.families.label(r.family);
                    let mut fields: Vec<&str> = match q.search.column {
                        Some(ResourceColumn::Code) => vec![&r.code],
                        Some(_) => vec![&r.description],
                        None => vec![&r.code, &r.user_code, &r.description, &r.unit],
                    };
                    if q.search.column.is_none() {
                        fields.extend(family.split(" › "));
                    }
                    if words.is_empty() {
                        true
                    } else if q.search.at_start {
                        fields.iter().any(|f| plain(f).starts_with(&words))
                    } else if q.search.column.is_some() {
                        plain(fields[0]).contains(&words)
                    } else {
                        words.split(' ').all(|w| fields.iter().any(|f| plain(f).contains(w)))
                    }
                })
                .filter(|r| {
                    let (a, b) = (Decimal::from(low.min(high)), Decimal::from(low.max(high)));
                    let cost = r.price.and_then(|p| p.national).is_some_and(|m| m.0 >= a && m.0 <= b);
                    let name = plain(&r.description).starts_with("angulo");
                    q.filters.is_empty() || if q.any { cost || name } else { cost && name }
                })
                .map(|r| r.id)
                .collect();
            let shown: BTreeSet<ResourceId> = got.ids.iter().copied().collect();
            assert_eq!(shown, expected, "vuelta {round}: {q:?}");
            assert_eq!((shown.len(), got.matching), (got.ids.len(), expected.len()));
            found += expected.len();
            let merged = |r: &&Resource| (r.status == ResourceStatus::Merged) == (q.status == StatusFilter::Merged);
            let in_list = |r: &&Resource| list == ResourceList::All || r.kind == ResourceKind::Material;
            assert_eq!(got.total, c.resources.all().iter().filter(merged).filter(in_list).count());
            // Los grupos cuentan lo suyo y los de afuera suman lo de todos.
            let first: usize = got
                .rows
                .iter()
                .filter_map(|r| if let ListRow::Group { depth: 0, count, .. } = r { Some(*count) } else { None })
                .sum();
            assert!(q.group.is_empty() || first == expected.len());
        }
        assert!(found > 10_000, "las combinaciones encuentran recursos: {found}");
    }

    /// F‑07 y el orden por varias columnas.
    #[test]
    fn order_ignores_case_and_accents_and_reads_numbers() {
        let sorted = |mut v: Vec<&'static str>| {
            v.sort_by(|a, b| natural_cmp(a, b));
            v
        };
        assert_eq!(
            sorted(vec!["MAT-10", "mat-2", "MAT-1", "MAT-02A", "MAT"]),
            ["MAT", "MAT-1", "mat-2", "MAT-02A", "MAT-10"]
        );
        assert_eq!(
            sorted(vec!["Zinc", "árbol", "Ñandú", "nuez", "Oro", "Arbusto"]),
            ["árbol", "Arbusto", "nuez", "Ñandú", "Oro", "Zinc"]
        );
        assert_eq!(natural_cmp("99999999999999999999999", "100000000000000000000000"), Ordering::Less);
        // Es un orden: ni se contradice ni da por iguales dos textos distintos.
        let all = ["", "a", "A", "á", "a1", "a01", "a10", "b", "ñ", "n", "1", "01", "10", "2", "-"];
        for a in all {
            for b in all {
                assert_eq!(natural_cmp(a, b), natural_cmp(b, a).reverse());
                assert_eq!(natural_cmp(a, b) == Ordering::Equal, a == b);
                for c in all {
                    if natural_cmp(a, b).is_le() && natural_cmp(b, c).is_le() {
                        assert!(natural_cmp(a, c).is_le(), "{a} {b} {c}");
                    }
                }
            }
        }

        let doc = many(200);
        let costs = costs(&doc);
        let mut q = ListQuery::default();
        q.sort_click(ResourceColumn::Unit, false);
        q.sort_click(ResourceColumn::Date, true);
        q.sort_click(ResourceColumn::Date, true);
        q.sort_click(ResourceColumn::FinalCost, true);
        assert_eq!(
            q.sort,
            [(ResourceColumn::Unit, true), (ResourceColumn::Date, false), (ResourceColumn::FinalCost, true)]
        );
        let v = build(&doc.catalog, &costs, ResourceList::All, &q, None);
        let get = |id: &ResourceId| doc.catalog.resources.get(*id).unwrap();
        for w in v.ids.windows(2) {
            let (a, b) = (get(&w[0]), get(&w[1]));
            if fold(&a.unit) == fold(&b.unit) {
                assert!(a.date >= b.date, "la fecha, descendente dentro de la misma unidad");
            }
        }
        q.sort_click(ResourceColumn::Code, false);
        q.sort_click(ResourceColumn::Code, false);
        assert_eq!(q.sort, [(ResourceColumn::Code, false)]);
    }

    /// Leer cada dato una vez ordena igual que compararlos de dos en dos, en cada columna.
    #[test]
    fn sorting_with_keys_is_the_same_as_comparing() {
        let mut doc = many(400);
        let c = &mut doc.catalog;
        let kinds = [ResourceFieldKind::Text, ResourceFieldKind::Number, ResourceFieldKind::Date];
        let fields = kinds.map(|k| c.fields.add(ResourceField::new(None, format!("{k:?}"), k)).unwrap());
        let mut rng = Rng(11);
        let mut items: Vec<Resource> = c.resources.all().to_vec();
        for r in &mut items {
            let text = rng.of(&["Tubo 2", "tubo 10", "TUBO 02", "Ñu", "nu", "núm. 7", " norte", "7b", "07B", ""]);
            for (id, v) in fields.into_iter().zip([
                ResourceValue::Text(text.into()),
                ResourceValue::Number(Decimal::new(rng.pick(40) as i64 - 20, rng.pick(3) as u32)),
                ResourceValue::Date(NaiveDate::from_ymd_opt(2026, 1 + rng.pick(12) as u32, 3).unwrap()),
            ]) {
                if rng.pick(4) > 0 {
                    r.values.insert(id, v);
                }
            }
        }
        c.resources = neodapus_domain::ResourceCatalog::from_stored(items, Default::default()).unwrap();
        let c = &doc.catalog;
        let costs = CostTable::compute(c, Default::default());
        let place = |resource| Placed { catalog: c, costs: &costs, resource };
        let mut columns: Vec<ResourceColumn> = ResourceColumn::ALL.to_vec();
        columns.retain(|c| *c != ResourceColumn::Documents);
        columns.extend(fields.map(ResourceColumn::Field));
        for (i, first) in columns.iter().enumerate() {
            let by = [(*first, i % 2 == 0), (rng.of(&columns), i % 3 == 0)];
            let mut wanted: Vec<&Resource> = c.resources.all().iter().collect();
            let mut got = wanted.clone();
            wanted.sort_by(|a, b| {
                let one = |(column, up): &(ResourceColumn, bool)| {
                    let o = compare(place(a), place(b), *column);
                    if *up { o } else { o.reverse() }
                };
                one(&by[0]).then_with(|| one(&by[1])).then_with(|| tie(a, b))
            });
            sort(c, &costs, &mut got, &by);
            let ids = |v: &[&Resource]| v.iter().map(|r| r.id).collect::<Vec<_>>();
            assert_eq!(ids(&got), ids(&wanted), "{by:?}");
        }
    }

    /// El filtro de los homologados trae su columna: ordena, y al salir se olvida.
    #[test]
    fn the_replaced_ones_are_ordered_by_who_replaces_them() {
        let doc = many(300);
        let costs = costs(&doc);
        let mut q = ListQuery::default();
        q.set_status(StatusFilter::Merged);
        assert!(q.is_filtered());
        q.sort_click(ResourceColumn::ReplacedBy, false);
        let v = build(&doc.catalog, &costs, ResourceList::All, &q, None);
        let by = |id: &ResourceId| replaced_by(&doc.catalog, doc.catalog.resources.get(*id).unwrap());
        assert!(v.ids.len() > 20 && v.ids.iter().all(|id| by(id).contains(" · ")));
        assert!(v.ids.windows(2).all(|w| natural_reading(&by(&w[0]), &by(&w[1])).is_le()));
        q.set_status(StatusFilter::All);
        assert_eq!(q.sort, [(ResourceColumn::Code, true)]);
        assert!(!q.is_filtered());
        q.set_status(StatusFilter::Merged);
        q.clear_filters();
        assert_eq!(q.status, StatusFilter::All);
        // No se configura ni se guarda: el archivo no cambia de formato.
        assert!(!ResourceColumn::ALL.contains(&ResourceColumn::ReplacedBy));
        assert_eq!(ResourceColumn::from_key(&ResourceColumn::ReplacedBy.key()), None);
    }

    #[test]
    fn groups_nest_collapse_and_keep_what_has_no_family_last() {
        let doc = many(300);
        let costs = costs(&doc);
        let mut q = ListQuery { group: vec![GroupBy::Family, GroupBy::Subfamily], ..ListQuery::default() };
        let v = build(&doc.catalog, &costs, ResourceList::All, &q, None);
        let top: Vec<&str> = v
            .rows
            .iter()
            .filter_map(|r| if let ListRow::Group { depth: 0, label, .. } = r { Some(label.as_str()) } else { None })
            .collect();
        assert_eq!(top.last(), Some(&"Sin familia"));
        let at = |n: &str| top.iter().position(|t| *t == n).unwrap();
        assert!(at("Perfil 2") < at("perfil 10"), "{top:?}");
        let path = v
            .rows
            .iter()
            .find_map(|r| match r {
                ListRow::Group { depth: 0, path, count, .. } => Some((path.clone(), *count)),
                _ => None,
            })
            .unwrap();
        q.collapsed.insert(path.0);
        let w = build(&doc.catalog, &costs, ResourceList::All, &q, None);
        assert_eq!((w.matching, w.ids.len()), (v.matching, v.ids.len() - path.1), "contraer no quita de la cuenta");
        // Sin agrupar por familia, dos subfamilias iguales no se confunden.
        q.group = vec![GroupBy::Subfamily];
        let w = build(&doc.catalog, &costs, ResourceList::All, &q, None);
        let cables = w.rows.iter().filter(
            |r| matches!(r, ListRow::Group { label, .. } if label.ends_with("› Cable") && label != "Eléctrico › Cable"),
        );
        assert_eq!(cables.count(), 4);
        // En un catálogo no se agrupa por naturaleza.
        q.group = vec![GroupBy::Kind];
        let w = build(&doc.catalog, &costs, ResourceList::Kind(ResourceKind::Material), &q, None);
        assert_eq!(w.rows.len(), w.ids.len());
    }

    #[test]
    fn a_resource_being_edited_stays_and_a_zero_cost_is_not_empty() {
        let mut doc = many(20);
        let id = doc.catalog.resources.of_kind(ResourceKind::Material).next().unwrap().id;
        let mut r = doc.catalog.resources.get(id).unwrap().clone();
        let zero = CapturedPrice {
            national: Some(Money(Decimal::ZERO)),
            foreign: None,
            date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        };
        r.price = Some(zero);
        let f = |op, value: &str| ListFilter {
            column: ResourceColumn::NationalCost,
            op,
            value: value.into(),
            second: String::new(),
        };
        let costs = costs(&doc);
        let cell = cell_value(&doc.catalog, &costs, &r, ResourceColumn::NationalCost);
        assert!(!f(FilterOp::Empty, "").matches(&cell, false) && f(FilterOp::Equals, "0").matches(&cell, false));
        r.price = None;
        let cell = cell_value(&doc.catalog, &costs, &r, ResourceColumn::NationalCost);
        assert!(f(FilterOp::Empty, "").matches(&cell, false) && !f(FilterOp::Less, "5").matches(&cell, false));
        let list = ResourceList::Kind(ResourceKind::Material);
        let mut q = ListQuery::default();
        q.search.text = "nada se llama así".into();
        assert!(build(&doc.catalog, &costs, list, &q, None).ids.is_empty());
        assert_eq!(build(&doc.catalog, &costs, list, &q, Some(id)).ids, [id]);
        assert!(q.is_filtered());
        q.clear_filters();
        assert!(!q.is_filtered());
        doc.catalog.families.add(None, "x").unwrap();
    }

    #[test]
    fn filters_check_their_values() {
        let f = |column, op, a: &str, b: &str| ListFilter { column, op, value: a.into(), second: b.into() }.check(&[]);
        use FilterOp as O;
        use ResourceColumn as C;
        assert!(f(C::Code, O::StartsWith, "MAT", "").is_ok());
        assert!(f(C::Code, O::StartsWith, " ", "").is_err() && f(C::Code, O::Empty, "", "").is_ok());
        assert!(
            f(C::FinalCost, O::Greater, "$1,250.00", "").is_ok() && f(C::FinalCost, O::Greater, "caro", "").is_err()
        );
        assert!(f(C::FinalCost, O::Between, "1", "").is_err() && f(C::FinalCost, O::Between, "9", "1").is_ok());
        assert!(f(C::Date, O::Less, "01/02/2026", "").is_ok() && f(C::Date, O::Less, "2026", "").is_err());
        let catalog = Catalog::default();
        assert!(!operators(&catalog, C::Date).contains(&O::Contains));
        assert!(!operators(&catalog, C::Code).contains(&O::Between));
    }

    /// La columna «Documentos adjuntos» cuenta los propios, ordena como número, y «está
    /// vacío» son los que no tienen ninguno (pág. 121).
    #[test]
    fn the_documents_column_counts_sorts_and_filters() {
        let mut doc = many(30);
        let ids: Vec<ResourceId> = doc.catalog.resources.all().iter().map(|r| r.id).collect();
        let document = |owner, n: usize| {
            let bytes = format!("%PDF-{n}").into_bytes();
            let hash = crate::attachments::sha256_hex(&bytes);
            neodapus_domain::Attachment {
                id: 0,
                owner,
                file_name: format!("{n}.pdf"),
                media_type: "application/pdf".into(),
                hash_algorithm: "sha256".into(),
                hash,
                added: chrono::DateTime::from_timestamp(0, 0).unwrap(),
                description: String::new(),
                data: neodapus_domain::AttachmentBlob::new(bytes),
            }
        };
        let with = [(ids[3], 11), (ids[7], 2), (ids[9], 1)];
        for (id, count) in with {
            for n in 0..count {
                doc.catalog.attachments.add(document(AttachmentOwner::Resource(id), n)).unwrap();
            }
        }
        // El de un proveedor con el mismo número no se cuenta.
        doc.catalog.attachments.add(document(AttachmentOwner::Supplier(ids[7].0), 99)).unwrap();
        let costs = costs(&doc);
        let shown = |op: Option<(FilterOp, &str)>, sort: Option<bool>| {
            let mut q = ListQuery::initial(ResourceList::All);
            (q.status, q.group) = (StatusFilter::All, vec![]);
            let filter = |(op, value): (FilterOp, &str)| ListFilter {
                column: ResourceColumn::Documents,
                op,
                value: value.into(),
                second: String::new(),
            };
            q.filters = op.map(filter).into_iter().collect();
            if let Some(ascending) = sort {
                q.sort = vec![(ResourceColumn::Documents, ascending)];
            }
            build(&doc.catalog, &costs, ResourceList::All, &q, None).ids
        };
        let live = |id: &ResourceId| doc.catalog.resources.get(*id).unwrap().status != ResourceStatus::Merged;
        let of = |ids: &[ResourceId]| ids.iter().copied().filter(live).collect::<Vec<_>>();
        assert_eq!(document_count(&doc.catalog, ids[3]), 11);
        // Once va después de dos: es un número, no un texto.
        let few_first = of(&[ids[9], ids[7], ids[3]]);
        assert_eq!(few_first.len(), 3, "los tres siguen vigentes");
        let order = |ascending| {
            let all = shown(None, Some(ascending));
            all.into_iter().filter(|id| few_first.contains(id)).collect::<Vec<_>>()
        };
        assert_eq!(order(true), few_first);
        assert_eq!(order(false), few_first.iter().rev().copied().collect::<Vec<_>>());
        let set = |v: Vec<ResourceId>| v.into_iter().collect::<BTreeSet<_>>();
        assert_eq!(set(shown(Some((FilterOp::NotEmpty, "")), None)), set(few_first.clone()));
        assert_eq!(shown(Some((FilterOp::Greater, "2")), None), [ids[3]]);
        assert_eq!(shown(Some((FilterOp::Equals, "2")), None), [ids[7]]);
        let empty = set(shown(Some((FilterOp::Empty, "")), None));
        assert_eq!(empty.len(), of(&ids).len() - 3);
        assert!(few_first.iter().all(|id| !empty.contains(id)));
    }
}
