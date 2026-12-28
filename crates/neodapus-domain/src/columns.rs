//! Columnas de las listas de recursos: los ocho catálogos y «Todos los recursos».
//! Cuáles se ven, en qué orden y con qué ancho se guarda con la obra, como en la hoja
//! de presupuesto (bitácora D‑114).

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::DomainError;
use crate::fields::ResourceField;
use crate::form::takes_supplier;
use crate::resource::{Resource, ResourceKind, ResourceSubkind};
use crate::sheet::MAX_COLUMN_WIDTH;

/// Ancho mínimo. La columna C es de un solo signo.
pub const MIN_RESOURCE_COLUMN: u16 = 20;

/// Columna de una lista de recursos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ResourceColumn {
    /// Estado y avisos del recurso.
    Status,
    /// Columna C del manual: compuesto, costo horario o nada (H‑10).
    Compound,
    Code,
    UserCode,
    Description,
    Unit,
    Kind,
    Family,
    Subfamily,
    /// Costos capturados, cada uno en su moneda.
    NationalCost,
    ForeignCost,
    /// Costos derivados, en la moneda de la obra.
    BaseCost,
    FinalCost,
    PriceDate,
    /// Fecha del recurso.
    Date,
    /// Proveedor de la ficha del recurso (H‑16). Va después de las fechas: entre las dos
    /// separaría columnas que se pegan juntas.
    Supplier,
    /// Índice 1 a 6 (A‑01).
    Index(u8),
    /// «Documentos adjuntos»: cuántos tiene [manual, pág. 121].
    Documents,
    /// Cuál sustituye a un homologado (M1.2.7). Sale sola con el filtro «Homologados»: no se
    /// configura ni se guarda en el archivo, así que no está en [`Self::ALL`].
    ReplacedBy,
    /// Un campo personalizado, por su número (M1.2.8). Qué campos hay lo dice el catálogo, así
    /// que tampoco está en [`Self::ALL`]: ver [`ResourceColumns::with_fields`].
    Field(u64),
}

impl ResourceColumn {
    pub const ALL: [ResourceColumn; 23] = [
        Self::Status,
        Self::Compound,
        Self::Code,
        Self::UserCode,
        Self::Description,
        Self::Unit,
        Self::Kind,
        Self::Family,
        Self::Subfamily,
        Self::NationalCost,
        Self::ForeignCost,
        Self::BaseCost,
        Self::FinalCost,
        Self::PriceDate,
        Self::Date,
        Self::Supplier,
        Self::Index(1),
        Self::Index(2),
        Self::Index(3),
        Self::Index(4),
        Self::Index(5),
        Self::Index(6),
        Self::Documents,
    ];

    /// Nombre completo. El de un campo está en su definición: [`Self::name_in`].
    pub fn label(self) -> &'static str {
        match self {
            Self::Status => "Estado",
            Self::Compound => "Compuesto",
            Self::Code => "Clave",
            Self::UserCode => "Clave de usuario",
            Self::Description => "Descripción",
            Self::Unit => "Unidad",
            Self::Kind => "Naturaleza",
            Self::Family => "Familia",
            Self::Subfamily => "Subfamilia",
            Self::NationalCost => "Costo nacional",
            Self::ForeignCost => "Costo extranjero",
            Self::BaseCost => "Costo base",
            Self::FinalCost => "Costo final",
            Self::PriceDate => "Fecha del precio",
            Self::Supplier => "Proveedor",
            Self::Date => "Fecha",
            Self::Index(1) => "Índice 1",
            Self::Index(2) => "Índice 2",
            Self::Index(3) => "Índice 3",
            Self::Index(4) => "Índice 4",
            Self::Index(5) => "Índice 5",
            Self::Index(_) => "Índice 6",
            Self::Documents => "Documentos adjuntos",
            Self::ReplacedBy => "Lo sustituye",
            Self::Field(_) => "Campo personalizado",
        }
    }

    /// Título de la columna: el nombre, o su abreviatura si es muy angosta.
    pub fn title(self) -> &'static str {
        match self {
            Self::Status => "Est.",
            Self::Compound => "C",
            c => c.label(),
        }
    }

    /// El nombre completo, también el de un campo: «Flete (USD)».
    pub fn name_in(self, fields: &[ResourceField]) -> Cow<'static, str> {
        let field = |id| fields.iter().find(|f| f.id == id).map(ResourceField::title);
        match self {
            Self::Field(id) => field(id).map_or(Cow::Borrowed(self.label()), Cow::Owned),
            c => c.label().into(),
        }
    }

    /// Todas las que se pueden ver en una lista: las de siempre y las de sus campos.
    pub fn in_list(list: ResourceList, fields: &[ResourceField]) -> Vec<Self> {
        let mut own: Vec<&ResourceField> = fields.iter().filter(|f| list.shows(f)).collect();
        own.sort_by_key(|f| (f.sort_index, f.id));
        let fixed = Self::ALL.into_iter().filter(|c| c.applies_to(list));
        fixed.chain(own.into_iter().map(|f| Self::Field(f.id))).collect()
    }

    /// Clave con que se guarda.
    pub fn key(self) -> Cow<'static, str> {
        if let Self::Field(id) = self {
            return format!("{FIELD_KEY}{id}").into();
        }
        Cow::Borrowed(match self {
            Self::Status => "estado",
            Self::Compound => "compuesto",
            Self::Code => "clave",
            Self::UserCode => "clave_usuario",
            Self::Description => "descripcion",
            Self::Unit => "unidad",
            Self::Kind => "naturaleza",
            Self::Family => "familia",
            Self::Subfamily => "subfamilia",
            Self::NationalCost => "costo_nacional",
            Self::ForeignCost => "costo_extranjero",
            Self::BaseCost => "costo_base",
            Self::FinalCost => "costo_final",
            Self::PriceDate => "fecha_precio",
            Self::Supplier => "proveedor",
            Self::Date => "fecha",
            Self::Index(1) => "indice1",
            Self::Index(2) => "indice2",
            Self::Index(3) => "indice3",
            Self::Index(4) => "indice4",
            Self::Index(5) => "indice5",
            Self::Index(_) => "indice6",
            Self::Documents => "documentos",
            Self::ReplacedBy | Self::Field(_) => "lo_sustituye",
        })
    }

    pub fn from_key(k: &str) -> Option<Self> {
        if let Some(n) = k.strip_prefix(FIELD_KEY) {
            return n.parse().ok().filter(|n: &u64| n.to_string() == k[FIELD_KEY.len()..]).map(Self::Field);
        }
        Self::ALL.into_iter().find(|c| c.key() == k)
    }

    /// Sin la clave y la descripción no se sabe qué recurso es.
    pub fn can_hide(self) -> bool {
        !matches!(self, Self::Code | Self::Description)
    }

    /// Ancho inicial, en puntos.
    pub fn default_width(self) -> u16 {
        match self {
            Self::Status => 38,
            Self::Compound => 24,
            Self::Code => 90,
            Self::UserCode => 100,
            Self::Description => 220,
            Self::Unit => 56,
            Self::Kind => 96,
            Self::Family | Self::Subfamily => 104,
            Self::Supplier | Self::ReplacedBy => 150,
            Self::NationalCost | Self::ForeignCost => 124,
            Self::BaseCost | Self::FinalCost => 110,
            Self::PriceDate => 108,
            Self::Date => 80,
            Self::Index(_) => 64,
            Self::Documents => 140,
            Self::Field(_) => 120,
        }
    }

    /// Si esa lista tiene la columna: la naturaleza solo sirve en «Todos», la herramienta
    /// nunca es compuesta (RN‑08) y no todas las naturalezas llevan proveedor.
    pub fn applies_to(self, list: ResourceList) -> bool {
        match self {
            Self::Kind => list == ResourceList::All,
            Self::Compound => list != ResourceList::Kind(ResourceKind::Tool),
            Self::Supplier => match list {
                ResourceList::All => true,
                ResourceList::Kind(k) => takes_supplier(k),
            },
            _ => true,
        }
    }

    /// Los documentos empiezan ocultos, como en el manual (pág. 121: «será necesario mostrar
    /// la columna»). El proveedor empieza oculto: a la vista correría de lugar las columnas de quien ya
    /// pega renglones sin encabezado (bitácora D‑140).
    fn starts_visible(self) -> bool {
        !matches!(self, Self::UserCode | Self::Supplier | Self::Index(_) | Self::Documents)
    }
}

/// Con esto empieza la clave de la columna de un campo.
const FIELD_KEY: &str = "campo.";

/// Una lista de recursos: un catálogo o «Todos los recursos».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ResourceList {
    All,
    Kind(ResourceKind),
}

impl ResourceList {
    pub fn all() -> impl Iterator<Item = ResourceList> {
        std::iter::once(Self::All).chain(ResourceKind::ALL.into_iter().map(Self::Kind))
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::All => "todos",
            Self::Kind(k) => k.key(),
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        Self::all().find(|l| l.key() == k)
    }

    /// Si en esa lista se ve un campo personalizado.
    pub fn shows(self, f: &ResourceField) -> bool {
        match (self, f.scope) {
            (_, None) => true,
            (Self::All, Some(_)) => false,
            (Self::Kind(k), Some(s)) => k == s,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Todos los recursos",
            Self::Kind(k) => k.catalog_label(),
        }
    }
}

/// Columna de una lista con su visibilidad y ancho.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceColumnSpec {
    pub column: ResourceColumn,
    pub visible: bool,
    /// Ancho en puntos; `None` usa el inicial.
    pub width: Option<u16>,
}

/// Columnas de las nueve listas. Solo guarda las que el usuario cambió.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceColumns {
    lists: BTreeMap<ResourceList, Vec<ResourceColumnSpec>>,
}

impl ResourceColumns {
    /// Las columnas iniciales de una lista.
    pub fn initial(list: ResourceList) -> Vec<ResourceColumnSpec> {
        ResourceColumn::ALL
            .into_iter()
            .filter(|c| c.applies_to(list))
            .map(|column| ResourceColumnSpec { column, visible: column.starts_visible(), width: None })
            .collect()
    }

    /// Todas las columnas de una lista, visibles o no, en su orden.
    pub fn of(&self, list: ResourceList) -> Vec<ResourceColumnSpec> {
        self.lists.get(&list).cloned().unwrap_or_else(|| Self::initial(list))
    }

    /// Las de [`Self::of`] con las de los campos que valen en esa lista: en «Todos», los de
    /// todos los recursos; en un catálogo, esos y los suyos (RN‑64 y M1.2.8, detalle 20). La
    /// de un campo que ya no existe no sale, y la de uno nuevo va al final, a la vista.
    pub fn with_fields(&self, list: ResourceList, fields: &[&ResourceField]) -> Vec<ResourceColumnSpec> {
        let mut out = self.of(list);
        let shown = |f: &&&ResourceField| list.shows(f);
        out.retain(|c| match c.column {
            ResourceColumn::Field(id) => fields.iter().filter(shown).any(|f| f.id == id),
            _ => true,
        });
        for f in fields.iter().filter(shown) {
            let column = ResourceColumn::Field(f.id);
            if out.iter().all(|c| c.column != column) {
                out.push(ResourceColumnSpec { column, visible: true, width: None });
            }
        }
        out
    }

    /// Lo que se guarda: sin las columnas de los campos que ya no existen. Mientras el campo
    /// se pueda regresar con Ctrl+Z, su lugar y su ancho se conservan aquí.
    pub fn stored(&self, fields: &[ResourceField]) -> Self {
        let mut out = Self::default();
        for (list, columns) in &self.lists {
            let gone = |c: &ResourceColumnSpec| match c.column {
                ResourceColumn::Field(id) => fields.iter().all(|f| f.id != id),
                _ => false,
            };
            let kept: Vec<_> = columns.iter().filter(|c| !gone(c)).copied().collect();
            if kept != Self::initial(*list) {
                out.lists.insert(*list, kept);
            }
        }
        out
    }

    /// Las listas que no están como al principio.
    pub fn changed(&self) -> impl Iterator<Item = (ResourceList, &[ResourceColumnSpec])> {
        self.lists.iter().map(|(l, c)| (*l, c.as_slice()))
    }

    /// Cambia las columnas de una lista. Devuelve las que tenía.
    pub fn set(
        &mut self,
        list: ResourceList,
        columns: Vec<ResourceColumnSpec>,
    ) -> Result<Vec<ResourceColumnSpec>, DomainError> {
        check_columns(list, &columns)?;
        let old = self.of(list);
        if columns == Self::initial(list) {
            self.lists.remove(&list);
        } else {
            self.lists.insert(list, columns);
        }
        Ok(old)
    }
}

/// Las columnas guardadas antes de que existieran la del proveedor (M1.2.4) y la de los
/// documentos (M1.2.8), con ellas al final y ocultas. Lo demás que falte sigue siendo un daño y se avisa.
pub fn with_new_columns(list: ResourceList, mut columns: Vec<ResourceColumnSpec>) -> Vec<ResourceColumnSpec> {
    for column in [ResourceColumn::Supplier, ResourceColumn::Documents] {
        if column.applies_to(list) && columns.iter().all(|c| c.column != column) {
            columns.push(ResourceColumnSpec { column, visible: false, width: None });
        }
    }
    columns
}

/// Comprueba las columnas de una lista: cada una, una vez; la clave y la descripción, a
/// la vista; anchos en rango.
pub fn check_columns(list: ResourceList, columns: &[ResourceColumnSpec]) -> Result<(), DomainError> {
    let bad = |reason: String| Err(DomainError::InvalidValue { field: "columnas de la lista", reason });
    let mut seen = HashSet::new();
    for c in columns {
        let name = c.column.label();
        if !c.column.applies_to(list) {
            return bad(format!("«{name}» no es una columna de {}", list.label()));
        }
        if !seen.insert(c.column) {
            return bad(format!("la columna «{name}» aparece dos veces"));
        }
        if !c.visible && !c.column.can_hide() {
            return bad(format!("la columna «{name}» no se puede ocultar"));
        }
        if let Some(w) = c.width
            && !(MIN_RESOURCE_COLUMN..=MAX_COLUMN_WIDTH).contains(&w)
        {
            return bad(format!("el ancho de «{name}» está fuera de rango ({w})"));
        }
    }
    match ResourceColumn::ALL.into_iter().find(|c| c.applies_to(list) && !seen.contains(c)) {
        Some(c) => bad(format!("falta la columna «{}»", c.label())),
        None => Ok(()),
    }
}

/// Signo de la columna C (H‑10): en equipo, «H» costo horario, «+» compuesto y nada
/// para la renta [manual, pág. 77]; en los demás, «+» compuesto [págs. 73, 79, 81, 83 y
/// 85]. En materiales es decisión propia: su ficha admite compuestos.
pub fn compound_sign(r: &Resource) -> &'static str {
    if r.subkind == Some(ResourceSubkind::EquipmentHourly) {
        "H"
    } else if r.is_compound {
        "+"
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_list_starts_with_valid_columns_and_keys_roundtrip() {
        for list in ResourceList::all() {
            check_columns(list, &ResourceColumns::initial(list)).unwrap();
            assert_eq!(ResourceList::from_key(list.key()), Some(list));
        }
        for c in ResourceColumn::ALL {
            assert_eq!(ResourceColumn::from_key(&c.key()), Some(c));
        }
        assert_eq!((ResourceColumn::from_key("nada"), ResourceList::from_key("nada")), (None, None));
        let has = |list, c| ResourceColumns::initial(list).iter().any(|x| x.column == c);
        assert!(!has(ResourceList::Kind(ResourceKind::Tool), ResourceColumn::Compound));
        assert!(has(ResourceList::Kind(ResourceKind::Material), ResourceColumn::Compound));
        assert!(has(ResourceList::All, ResourceColumn::Kind));
        // Los índices empiezan apagados (A‑01).
        let labor = ResourceColumns::initial(ResourceList::Kind(ResourceKind::Labor));
        assert!(labor.iter().filter(|c| matches!(c.column, ResourceColumn::Index(_))).all(|c| !c.visible));
    }

    #[test]
    fn only_what_differs_from_the_initial_columns_is_kept() {
        let list = ResourceList::Kind(ResourceKind::Material);
        let mut c = ResourceColumns::default();
        let mut columns = c.of(list);
        columns.reverse();
        columns[0].visible = true;
        c.set(list, columns.clone()).unwrap();
        assert_eq!((c.of(list), c.changed().count()), (columns, 1));
        c.set(list, ResourceColumns::initial(list)).unwrap();
        assert_eq!(c, ResourceColumns::default());
    }

    /// La columna de un campo que ya no existe no se guarda, pero aquí conserva su lugar.
    #[test]
    fn the_column_of_a_removed_field_is_not_stored() {
        let list = ResourceList::Kind(ResourceKind::Material);
        let mut own = ResourceColumns::initial(list);
        own.insert(1, ResourceColumnSpec { column: ResourceColumn::Field(7), visible: true, width: Some(90) });
        let mut c = ResourceColumns::default();
        c.set(list, own.clone()).unwrap();
        let field = ResourceField { id: 7, ..ResourceField::new(None, "Norma", crate::ResourceFieldKind::Text) };
        assert_eq!(c.stored(&[field]).of(list), own);
        assert_eq!(c.stored(&[]), ResourceColumns::default());
        assert_eq!(c.of(list), own);
    }

    #[test]
    fn wrong_columns_are_refused() {
        let list = ResourceList::Kind(ResourceKind::Tool);
        let with = |f: &dyn Fn(&mut Vec<ResourceColumnSpec>)| {
            let mut c = ResourceColumns::initial(list);
            f(&mut c);
            check_columns(list, &c).unwrap_err().to_string()
        };
        let code = ResourceColumns::initial(list).iter().position(|c| c.column == ResourceColumn::Code).unwrap();
        assert!(with(&|c| c[code].visible = false).contains("no se puede ocultar"));
        assert!(with(&|c| c[1] = c[0]).contains("dos veces"));
        assert!(with(&|c| c.truncate(c.len() - 1)).contains("falta la columna «Documentos adjuntos»"));
        assert!(with(&|c| c[0].width = Some(9999)).contains("fuera de rango"));
        assert!(with(&|c| c[0].column = ResourceColumn::Compound).contains("no es una columna de"));
    }

    /// Un archivo de antes trae las suyas en su orden; las nuevas se agregan al final, ocultas.
    #[test]
    fn older_columns_get_the_new_ones_hidden_at_the_end() {
        for list in ResourceList::all() {
            let mut old = ResourceColumns::initial(list);
            old.retain(|c| !matches!(c.column, ResourceColumn::Supplier | ResourceColumn::Documents));
            old.reverse();
            let full = with_new_columns(list, old.clone());
            assert_eq!(full[..old.len()], old[..]);
            let new = [ResourceColumn::Supplier, ResourceColumn::Documents].into_iter().filter(|c| c.applies_to(list));
            let added: Vec<_> = full[old.len()..].iter().map(|c| (c.column, c.visible)).collect();
            assert_eq!(added, new.map(|c| (c, false)).collect::<Vec<_>>());
            check_columns(list, &full).unwrap();
            assert_eq!(with_new_columns(list, full.clone()), full, "no se agregan dos veces");
        }
        let hidden =
            |l| ResourceColumns::initial(l).iter().any(|c| c.column == ResourceColumn::Documents && !c.visible);
        assert!(ResourceList::all().into_iter().all(hidden), "empieza oculta (pág. 121)");
    }
}
