//! Copiar y pegar recursos con el portapapeles, compatible con hojas de cálculo (manual
//! OPUS, pág. 60).
//!
//! El manual pide que las columnas estén «aparejadas» a las de la vista y dice que sin la
//! clave solo se actualizan los datos. Lo demás es de NEODAPUS: antes de aplicar se arma
//! un [`Plan`] que dice, renglón por renglón, qué va a pasar y por qué, y cada renglón
//! pasa por la misma revisión que la ficha.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_calc::CostTable;
use neodapus_domain::text::fold;
use neodapus_domain::{
    Catalog, FormField, PriceChange, Resource, ResourceColumn as C, ResourceId, ResourceKind, ResourceList,
    ResourceStatus, ResourceSubkind, norm_v1,
};

use crate::clipboard::{clean, split_table};
use crate::command::Command;
use crate::filters::CellValue;
use crate::resource_list::cell_value;
use crate::resources::{CellField, DATE_FORMAT, ResourceForm, date_notice, find_family, parse_date};

/// Los recursos como texto tabulado, con esas columnas. Los costos van completos, sin
/// símbolo ni comas, para que la hoja de cálculo los lea como números.
pub fn to_tsv(catalog: &Catalog, costs: &CostTable, columns: &[C], ids: &[ResourceId], with_header: bool) -> String {
    let mut lines = Vec::with_capacity(ids.len() + 1);
    if with_header {
        lines.push(columns.iter().map(|c| c.label()).collect::<Vec<_>>().join("\t"));
    }
    for r in ids.iter().filter_map(|id| catalog.resources.get(*id)) {
        let cells = columns.iter().map(|c| match cell_value(catalog, costs, r, *c) {
            CellValue::Text(t) => clean(&t),
            CellValue::Number(n) => n.normalize().to_string(),
            CellValue::Date(d) => d.format(DATE_FORMAT).to_string(),
            CellValue::None => String::new(),
        });
        lines.push(cells.collect::<Vec<_>>().join("\t"));
    }
    lines.join("\n")
}

/// A qué dato va una columna de lo pegado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    /// No se usa. También las que calcula NEODAPUS.
    Ignore,
    Kind,
    Subkind,
    /// Columna C: «+» compuesto y «H» costo horario.
    Compound,
    Cell(CellField),
}

impl Target {
    /// Los destinos que se ofrecen, en el orden de las columnas.
    pub fn options(list: ResourceList) -> Vec<Target> {
        let mut v = vec![Self::Ignore];
        if list == ResourceList::All {
            v.push(Self::Kind);
        }
        let with_subkind = match list {
            ResourceList::All => true,
            ResourceList::Kind(k) => ResourceSubkind::ALL.iter().any(|s| s.kind() == k),
        };
        if with_subkind {
            v.push(Self::Subkind);
        }
        if list != ResourceList::Kind(ResourceKind::Tool) {
            v.push(Self::Compound);
        }
        v.extend(C::ALL.into_iter().filter(|c| c.applies_to(list)).filter_map(CellField::from_column).map(Self::Cell));
        v
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ignore => "(no usar)",
            Self::Kind => C::Kind.label(),
            Self::Subkind => "Subtipo",
            Self::Compound => C::Compound.label(),
            Self::Cell(f) => {
                C::ALL.into_iter().find(|c| CellField::from_column(*c) == Some(f)).map_or("", |c| c.label())
            }
        }
    }

    /// El dato que dice un encabezado; `None` si no se reconoce. Acepta el nombre completo,
    /// el corto y los que son comunes en una hoja, con la moneda al final o sin ella.
    fn from_header(text: &str) -> Option<Self> {
        let full = fold(text.trim()).trim_end_matches('.').to_string();
        let code = text.split_whitespace().last().filter(|w| w.len() == 3 && w.bytes().all(|b| b.is_ascii_uppercase()));
        let short = match code {
            Some(w) if full.len() > w.len() => full[..full.len() - w.len()].trim_end().to_string(),
            _ => full.clone(),
        };
        for name in [full, short] {
            let known = C::ALL
                .into_iter()
                .find(|c| [c.label(), c.title()].iter().any(|t| fold(t).trim_end_matches('.') == name));
            if let Some(c) = known {
                return Some(match c {
                    C::Kind => Self::Kind,
                    C::Compound => Self::Compound,
                    c => CellField::from_column(c).map_or(Self::Ignore, Self::Cell),
                });
            }
            let cell = match name.as_str() {
                "codigo" | "id" => CellField::Code,
                "concepto" | "nombre" => CellField::Description,
                "u" | "u.m" | "um" => CellField::Unit,
                "costo" | "precio" | "p. unitario" | "precio unitario" | "costo unitario" | "salario"
                | "salario base" => CellField::National,
                "fecha de costo" | "fecha de precio" | "fecha del costo" => CellField::PriceDate,
                "tipo" | "tipo de recurso" | "tipo de insumo" => return Some(Self::Kind),
                "subtipo" => return Some(Self::Subkind),
                _ => continue,
            };
            return Some(Self::Cell(cell));
        }
        None
    }

    /// Qué clase de dato admite, para no poner un precio en la familia.
    fn takes(self) -> Shape {
        match self {
            Self::Cell(CellField::National | CellField::Foreign | CellField::Index(_)) => Shape::Number,
            Self::Cell(CellField::Date | CellField::PriceDate) => Shape::Date,
            // Una clave o una descripción pueden ser un número.
            Self::Cell(CellField::Code | CellField::UserCode | CellField::Description) => Shape::Any,
            _ => Shape::Text,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Any,
    Text,
    Number,
    Date,
}

fn is_number(s: &str) -> bool {
    s.parse::<neodapus_domain::Money>().is_ok() || s.parse::<neodapus_domain::Quantity>().is_ok()
}

/// De qué clase son los valores de una columna pegada; vacía admite cualquiera.
fn shape_of(rows: &[(usize, Vec<String>)], column: usize) -> Shape {
    let mut values = rows.iter().filter_map(|(_, r)| r.get(column)).filter(|c| !c.is_empty()).peekable();
    if values.peek().is_none() {
        return Shape::Any;
    }
    let values: Vec<&String> = values.collect();
    if values.iter().all(|v| is_number(v)) {
        Shape::Number
    } else if values.iter().all(|v| read_date(v).is_ok()) {
        Shape::Date
    } else {
        Shape::Text
    }
}

/// La fecha como la escribe NEODAPUS o año-mes-día, que no se presta a confusión.
fn read_date(text: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").or_else(|_| parse_date(text))
}

/// Lo que el usuario ve y corrige antes de aplicar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setup {
    pub list: ResourceList,
    pub rows: Vec<(usize, Vec<String>)>,
    pub columns: Vec<Target>,
    /// El primer renglón trae encabezados.
    pub header: bool,
    /// Naturaleza de los renglones que no la dicen; solo en «Todos». Nunca se supone.
    pub kind: Option<ResourceKind>,
    /// Subtipo de las altas que no lo traen.
    pub subkinds: BTreeMap<ResourceKind, ResourceSubkind>,
    /// Crear las familias que no existen.
    pub new_families: bool,
    /// Sin columna de clave: los recursos a los que van los renglones, en orden.
    pub targets: Vec<ResourceId>,
}

impl Setup {
    /// Propuesta para un texto. `visible` son las columnas de la vista en su orden;
    /// `clicked`, la última que se pulsó, y `targets`, los recursos de la lista desde el
    /// elegido hacia abajo. `None` si el texto no trae nada.
    pub fn new(
        list: ResourceList,
        text: &str,
        visible: &[C],
        clicked: Option<C>,
        targets: Vec<ResourceId>,
    ) -> Option<Self> {
        let rows = split_table(text);
        let first = rows.first()?.1.clone();
        let width = rows.iter().map(|(_, r)| r.len()).max().unwrap_or(0);
        let named: Vec<Option<Target>> = first.iter().map(|c| Target::from_header(c)).collect();
        // Es un encabezado si se reconoce la mayoría y ninguna celda es un número.
        let known = named.iter().flatten().count();
        let header = known > 0 && known * 2 >= first.iter().filter(|c| !c.is_empty()).count();
        let header = header && !first.iter().any(|c| is_number(c));
        let columns = if header {
            let mut used = HashSet::new();
            (0..width)
                .map(|i| named.get(i).copied().flatten().filter(|t| *t == Target::Ignore || used.insert(*t)))
                .map(|t| t.unwrap_or(Target::Ignore))
                .collect()
        } else {
            by_order(list, &rows, width, visible, clicked, !targets.is_empty())
        };
        Some(Self { list, rows, columns, header, kind: None, subkinds: BTreeMap::new(), new_families: false, targets })
    }

    /// Los renglones de datos.
    pub fn body(&self) -> &[(usize, Vec<String>)] {
        self.rows.get(usize::from(self.header)..).unwrap_or_default()
    }

    /// `true` si los renglones van a los recursos elegidos, porque no traen clave.
    pub fn by_position(&self) -> bool {
        !self.columns.contains(&Target::Cell(CellField::Code))
    }

    /// Lo que impide usar esas columnas.
    pub fn check(&self) -> Result<(), String> {
        let mut seen = HashSet::new();
        for t in self.columns.iter().filter(|t| **t != Target::Ignore) {
            if !seen.insert(*t) {
                return Err(format!("Dos columnas son «{}»: deje una.", t.label()));
            }
        }
        if !seen.iter().any(|t| matches!(t, Target::Cell(_))) {
            return Err("Diga qué dato es al menos una columna.".into());
        }
        if self.by_position() && self.targets.is_empty() {
            return Err("Sin la clave se actualiza desde el recurso elegido hacia abajo, y no hay ninguno. \
                        Diga cuál columna es la clave, o cancele y elija un recurso."
                .into());
        }
        Ok(())
    }
}

/// Sin encabezados: las columnas de la vista, en su orden (pág. 60). Se salta la que no
/// puede recibir esos valores.
fn by_order(
    list: ResourceList,
    rows: &[(usize, Vec<String>)],
    width: usize,
    visible: &[C],
    clicked: Option<C>,
    has_target: bool,
) -> Vec<Target> {
    let target = |c: C| match c {
        C::Kind if list == ResourceList::All => Target::Kind,
        C::Compound => Target::Compound,
        c => CellField::from_column(c).map_or(Target::Ignore, Target::Cell),
    };
    let status = |s: &str| ResourceStatus::ALL.iter().any(|x| fold(x.label()) == fold(s));
    // Renglones copiados completos de esta misma vista: la primera columna es el estado.
    if width == visible.len() && visible.first() == Some(&C::Status) && rows.iter().all(|(_, r)| status(&r[0])) {
        return visible.iter().map(|c| target(*c)).collect();
    }
    let order: Vec<Target> = visible.iter().map(|c| target(*c)).filter(|t| *t != Target::Ignore).collect();
    let first = shape_of(rows, 0);
    // Una sola columna, o números sobre una columna de números, van donde se pulsó.
    let start = clicked
        .filter(|_| has_target)
        .map(target)
        .filter(|t| *t != Target::Ignore)
        .filter(|t| width == 1 || (t.takes() == first && first != Shape::Any && first != Shape::Text))
        .and_then(|t| order.iter().position(|x| *x == t))
        .unwrap_or_else(|| order.iter().position(|t| *t == Target::Cell(CellField::Code)).unwrap_or(0));
    let mut next = start;
    (0..width)
        .map(|i| {
            let shape = shape_of(rows, i);
            let fits = |t: &Target| t.takes() == Shape::Any || shape == Shape::Any || t.takes() == shape;
            match order.iter().enumerate().skip(next).find(|(_, t)| fits(t)) {
                Some((at, t)) => {
                    next = at + 1;
                    *t
                }
                None => Target::Ignore,
            }
        })
        .collect()
}

/// Qué le pasa a un renglón.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Create,
    /// Los datos que cambian.
    Update(Vec<&'static str>),
    Same,
    Reject(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanRow {
    /// Número de renglón en lo pegado, desde 1.
    pub line: usize,
    pub kind: Option<ResourceKind>,
    /// Recurso al que va; vacío en un alta.
    pub id: Option<ResourceId>,
    pub label: String,
    pub outcome: Outcome,
    /// Lo que conviene saber y no lo impide.
    pub notes: Vec<String>,
}

/// Vista previa completa: lo que se ve es lo que se aplica.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub rows: Vec<PlanRow>,
    pub command: Option<Command>,
    /// Familias que no existen en la obra.
    pub missing: Vec<String>,
    /// Naturalezas con altas a las que les falta el subtipo.
    pub needs_subkind: BTreeSet<ResourceKind>,
    /// Hay renglones sin naturaleza.
    pub needs_kind: bool,
}

impl Plan {
    pub fn count(&self, f: impl Fn(&Outcome) -> bool) -> usize {
        self.rows.iter().filter(|r| f(&r.outcome)).count()
    }
    pub fn created(&self) -> usize {
        self.count(|o| *o == Outcome::Create)
    }
    pub fn updated(&self) -> usize {
        self.count(|o| matches!(o, Outcome::Update(_)))
    }
    pub fn same(&self) -> usize {
        self.count(|o| *o == Outcome::Same)
    }
    pub fn rejected(&self) -> usize {
        self.count(|o| matches!(o, Outcome::Reject(_)))
    }
}

pub fn kind_from_text(text: &str) -> Option<ResourceKind> {
    let t = fold(text.trim());
    ResourceKind::ALL.into_iter().find(|k| [k.label(), k.catalog_label(), k.key()].iter().any(|x| fold(x) == t))
}

fn subkind_from_text(kind: ResourceKind, text: &str) -> Option<ResourceSubkind> {
    let t = fold(text.trim());
    let mut of = ResourceSubkind::ALL.into_iter().filter(|s| s.kind() == kind);
    of.find(|s| fold(s.label()) == t || fold(s.key()) == t)
}

/// Familia que se escribe en un renglón, si no existe: `(familia, subfamilia)`.
fn missing_family(catalog: &Catalog, current: Option<u64>, family: &str, sub: &str) -> Option<(String, String)> {
    let (family, sub) = (family.trim(), sub.trim());
    let tree = &catalog.families;
    if family.is_empty() {
        // Solo la subfamilia: se crea dentro de la familia que ya tiene el recurso.
        let top = current.and_then(|id| tree.get(id)).map(|f| f.parent.unwrap_or(f.id));
        let top = top.filter(|t| !sub.is_empty() && tree.find(Some(*t), sub).is_none())?;
        return Some((tree.label(Some(top)), sub.to_string()));
    }
    // También se acepta «Familia › Subfamilia» o el nombre de una subfamilia que no se repite.
    if sub.is_empty() && find_family(catalog, family).is_ok() {
        return None;
    }
    match tree.find(None, family) {
        None => Some((family.to_string(), sub.to_string())),
        Some(f) if !sub.is_empty() && tree.find(Some(f), sub).is_none() => Some((family.to_string(), sub.to_string())),
        Some(_) => None,
    }
}

/// Arma la vista previa. No cambia la obra.
pub fn plan(catalog: &Catalog, s: &Setup, now: DateTime<Utc>, today: NaiveDate) -> Plan {
    let mut out = Plan::default();
    if s.check().is_err() {
        return out;
    }
    let mut commands = Vec::new();
    let mut families: BTreeMap<(String, String), (String, String)> = BTreeMap::new();
    // Primera pasada: qué familias faltan; si se piden, se crean en una copia y los
    // renglones ya las encuentran con el identificador que tendrán en la obra.
    let current_of = |cells: &[String], i: usize| -> Option<&Resource> {
        let kind = row_kind(s, cells).ok().flatten()?;
        let id = if s.by_position() { s.targets.get(i).copied() } else { find(catalog, s, kind, cells) };
        id.and_then(|id| catalog.resources.get(id))
    };
    for (i, (_, cells)) in s.body().iter().enumerate() {
        let get = |f| cell(s, cells, Target::Cell(f)).unwrap_or("");
        let (family, sub) = (get(CellField::Family), get(CellField::Subfamily));
        if family.trim().is_empty() && sub.trim().is_empty() {
            continue;
        }
        let current = if s.by_position() {
            s.targets.get(i).and_then(|id| catalog.resources.get(*id))
        } else {
            current_of(cells, i)
        };
        if let Some((f, sub)) = missing_family(catalog, current.and_then(|r| r.family), family, sub) {
            families.entry((norm_v1(&f), norm_v1(&sub))).or_insert((f, sub));
        }
    }
    let label = |(f, sub): &(String, String)| if sub.is_empty() { f.clone() } else { format!("{f} › {sub}") };
    out.missing = families.values().map(label).collect();
    let mut with_families = None;
    if s.new_families && !families.is_empty() {
        let mut c = catalog.clone();
        for (f, sub) in families.values() {
            let parent = match c.families.find(None, f) {
                Some(id) => Some(id),
                None => add_family(&mut c, None, f, &mut commands),
            };
            if !sub.is_empty() && parent.is_some() && c.families.find(parent, sub).is_none() {
                add_family(&mut c, parent, sub, &mut commands);
            }
        }
        with_families = Some(c);
    }
    let added = commands.len();
    let c = with_families.as_ref().unwrap_or(catalog);
    let mut seen: BTreeMap<(ResourceKind, String), usize> = BTreeMap::new();
    for (i, (line, cells)) in s.body().iter().enumerate() {
        let mut row = PlanRow {
            line: *line,
            kind: None,
            id: None,
            label: cell(s, cells, Target::Cell(CellField::Code)).unwrap_or("").to_string(),
            outcome: Outcome::Same,
            notes: Vec::new(),
        };
        match read_row(c, s, cells, i, &mut row, &mut seen, &mut out, now, today) {
            Ok(Some(cmd)) => commands.push(cmd),
            Ok(None) => {}
            Err(why) => row.outcome = Outcome::Reject(why),
        }
        out.rows.push(row);
    }
    let (new, changed) = (out.created(), out.updated());
    if new + changed > 0 {
        // Una familia que solo pedía un renglón rechazado no se crea.
        if added > 0 {
            drop_unused_families(c, catalog, &mut commands);
        }
        let label = match (new, changed) {
            (n, 0) => format!("Pegar {n} {}", if n == 1 { "recurso nuevo" } else { "recursos nuevos" }),
            (0, n) => format!("Pegar cambios en {n} {}", if n == 1 { "recurso" } else { "recursos" }),
            (a, b) => format!("Pegar {} recursos: {a} nuevos y {b} con cambios", a + b),
        };
        out.command = Some(Command::Batch { label, commands });
    }
    out
}

fn add_family(c: &mut Catalog, parent: Option<u64>, name: &str, commands: &mut Vec<Command>) -> Option<u64> {
    let id = c.families.add(parent, name).ok()?;
    commands.push(Command::AddFamily { parent, name: name.trim().to_string() });
    Some(id)
}

/// Quita del final las familias que nadie usó. Solo del final: quitar una de en medio
/// cambiaría el identificador de las que siguen.
fn drop_unused_families(with: &Catalog, before: &Catalog, commands: &mut Vec<Command>) {
    let used: BTreeSet<u64> = commands
        .iter()
        .filter_map(|c| match c {
            Command::AddResource { resource, .. } | Command::SetResource { resource, .. } => resource.family,
            _ => None,
        })
        .flat_map(|f| [Some(f), with.families.get(f).and_then(|x| x.parent)])
        .flatten()
        .collect();
    let new: Vec<u64> =
        with.families.all().iter().map(|f| f.id).filter(|id| before.families.get(*id).is_none()).collect();
    let extra = new.iter().rev().take_while(|id| !used.contains(id)).count();
    commands.drain(new.len() - extra..new.len());
}

/// Texto de un renglón para ese dato; `None` si la columna no viene.
fn cell<'a>(s: &Setup, cells: &'a [String], t: Target) -> Option<&'a str> {
    let i = s.columns.iter().position(|x| *x == t)?;
    Some(cells.get(i).map_or("", String::as_str))
}

/// La naturaleza del renglón: la de la vista, la que dice o la elegida para los que no.
fn row_kind(s: &Setup, cells: &[String]) -> Result<Option<ResourceKind>, String> {
    let written = cell(s, cells, Target::Kind).filter(|t| !t.trim().is_empty());
    let read = match written {
        Some(t) => Some(kind_from_text(t).ok_or_else(|| format!("«{t}» no es una naturaleza"))?),
        None => None,
    };
    match (s.list, read) {
        (ResourceList::Kind(k), Some(r)) if r != k => {
            Err(format!("es de {} y esta vista es de {}", r.catalog_label(), k.catalog_label()))
        }
        (ResourceList::Kind(k), _) => Ok(Some(k)),
        (ResourceList::All, r) => Ok(r.or(s.kind)),
    }
}

fn find(catalog: &Catalog, s: &Setup, kind: ResourceKind, cells: &[String]) -> Option<ResourceId> {
    let code = cell(s, cells, Target::Cell(CellField::Code))?.trim();
    if code.is_empty() { None } else { catalog.resources.find_code(kind, code) }
}

#[allow(clippy::too_many_arguments)]
fn read_row(
    catalog: &Catalog,
    s: &Setup,
    cells: &[String],
    index: usize,
    row: &mut PlanRow,
    seen: &mut BTreeMap<(ResourceKind, String), usize>,
    out: &mut Plan,
    now: DateTime<Utc>,
    today: NaiveDate,
) -> Result<Option<Command>, String> {
    let old: Option<&Resource>;
    let kind;
    if s.by_position() {
        let id = s.targets.get(index).ok_or("no hay más recursos en la lista a partir del elegido")?;
        let r = catalog.resources.get(*id).ok_or("el recurso ya no existe")?;
        (old, kind) = (Some(r), r.kind);
        row.label = r.code.clone();
    } else {
        let Some(k) = row_kind(s, cells)? else {
            out.needs_kind = true;
            return Err("falta la naturaleza: elíjala arriba".into());
        };
        kind = k;
        let code = cell(s, cells, Target::Cell(CellField::Code)).unwrap_or("").trim();
        if code.is_empty() {
            return Err("no trae clave".into());
        }
        row.kind = Some(kind);
        if let Some(first) = seen.get(&(kind, norm_v1(code))) {
            return Err(format!("la clave se repite; se usa el renglón {first}"));
        }
        seen.insert((kind, norm_v1(code)), row.line);
        old = catalog.resources.find_code(kind, code).and_then(|id| catalog.resources.get(id));
    }
    row.kind = Some(kind);
    row.id = old.map(|r| r.id);
    if old.is_some_and(|r| r.status == ResourceStatus::Merged) {
        return Err("está homologado en otro recurso".into());
    }
    let mut form = match old {
        Some(r) => ResourceForm::for_edit(r),
        None => ResourceForm::for_new(kind, today),
    };
    for (t, text) in s.columns.iter().zip(cells) {
        let (Target::Cell(field), false) = (*t, text.trim().is_empty()) else { continue };
        match field {
            CellField::Date | CellField::PriceDate => {
                // Año-mes-día se escribe como lo pide la ficha; lo demás lo revisa ella.
                let text = read_date(text).map_or_else(|_| text.clone(), |d| d.format(DATE_FORMAT).to_string());
                form.write(catalog, field, &text)?;
            }
            // La clave que ya tenía el recurso se queda como estaba escrita.
            CellField::Code if old.is_some() => {}
            CellField::Family | CellField::Subfamily => {}
            field => form.write(catalog, field, text)?,
        }
    }
    // Primero la familia y después la subfamilia, en cualquier orden que vengan.
    let mut unknown_family = None;
    for field in [CellField::Family, CellField::Subfamily] {
        if let Some(text) = cell(s, cells, Target::Cell(field)).filter(|t| !t.trim().is_empty())
            && let Err(why) = form.write(catalog, field, text)
        {
            unknown_family.get_or_insert(why);
        }
    }
    if let Some(why) = unknown_family {
        // No se rechaza por esto: conserva la que tenía o entra sin familia.
        form.family = old.and_then(|r| r.family);
        let kept = if form.family.is_some() { "conserva la que tenía" } else { "queda sin familia" };
        row.notes.push(format!("{why}; {kept}"));
    }
    match cell(s, cells, Target::Subkind).filter(|t| !t.trim().is_empty()) {
        Some(t) => {
            let read = subkind_from_text(kind, t);
            form.subkind = Some(read.ok_or_else(|| format!("«{t}» no es un subtipo de {}", kind.catalog_label()))?);
        }
        None if old.is_none() => form.subkind = s.subkinds.get(&kind).copied(),
        None => {}
    }
    if let Some(t) = cell(s, cells, Target::Compound).filter(|t| !t.trim().is_empty()) {
        match fold(t.trim()).as_str() {
            "h" if kind == ResourceKind::Equipment => form.subkind = Some(ResourceSubkind::EquipmentHourly),
            "+" | "x" | "si" | "compuesto" => form.is_compound = true,
            "no" | "simple" => form.is_compound = false,
            _ => return Err(format!("«{t}» no dice si es compuesto: use + o déjelo vacío")),
        }
    }
    let problems = form.problems(catalog, today);
    if !problems.is_empty() {
        if problems.iter().any(|p| p.field == FormField::Subkind) && form.subkind.is_none() {
            out.needs_subkind.insert(kind);
        }
        return Err(problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "));
    }
    let (new, _) = form.read(today);
    for (name, now, before) in [
        ("la fecha", new.date, old.and_then(|r| r.date)),
        ("la fecha del precio", new.price.map(|p| p.date), old.and_then(|r| r.price).map(|p| p.date)),
    ] {
        if let Some(d) = now.filter(|_| now != before)
            && let Some(why) = date_notice(d, today)
        {
            row.notes.push(format!("{name} {} {why}", d.format(DATE_FORMAT)));
        }
    }
    let Some(old) = old else {
        row.outcome = Outcome::Create;
        return Ok(Some(Command::AddResource { resource: Box::new(new), at: now }));
    };
    if old.status == ResourceStatus::Inactive {
        row.notes.push("está inactivo y así se queda".into());
    }
    let changed = changes(old, &new);
    if changed.is_empty() {
        return Ok(None);
    }
    row.outcome = Outcome::Update(changed);
    Ok(Some(Command::SetResource { resource: Box::new(new), at: now, origin: PriceChange::Pasted }))
}

/// Datos distintos, con el nombre de su columna.
fn changes(old: &Resource, new: &Resource) -> Vec<&'static str> {
    let price = |r: &Resource| r.price.map_or((None, None), |p| (p.national, p.foreign));
    let mut v = Vec::new();
    let mut add = |yes: bool, c: C| {
        if yes {
            v.push(c.label());
        }
    };
    add(old.user_code != new.user_code, C::UserCode);
    add(old.description != new.description, C::Description);
    add(old.unit != new.unit, C::Unit);
    add(old.family != new.family, C::Family);
    add(price(old).0 != price(new).0, C::NationalCost);
    add(price(old).1 != price(new).1, C::ForeignCost);
    add(old.price.map(|p| p.date) != new.price.map(|p| p.date), C::PriceDate);
    add(old.date != new.date, C::Date);
    for (i, (a, b)) in old.indices.iter().zip(&new.indices).enumerate() {
        add(a != b, C::Index(i as u8 + 1));
    }
    if old.subkind != new.subkind {
        v.push("Subtipo");
    }
    if old.is_compound != new.is_compound {
        v.push(C::Compound.label());
    }
    v
}

#[cfg(test)]
mod tests {
    use neodapus_domain::RoundingStrategy;

    use super::*;
    use crate::document::ProjectDocument;

    const MATERIALS: ResourceList = ResourceList::Kind(ResourceKind::Material);

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
    }

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_000_000, 0).unwrap()
    }

    fn visible(list: ResourceList) -> Vec<C> {
        let all = neodapus_domain::ResourceColumns::initial(list);
        all.into_iter().filter(|c| c.visible).map(|c| c.column).collect()
    }

    fn setup(list: ResourceList, text: &str) -> Setup {
        Setup::new(list, text, &visible(list), None, Vec::new()).unwrap()
    }

    fn run(doc: &ProjectDocument, s: &Setup) -> Plan {
        plan(&doc.catalog, s, now(), today())
    }

    /// Qué pasó con cada renglón, corto.
    fn short(p: &Plan) -> Vec<String> {
        let one = |r: &PlanRow| match &r.outcome {
            Outcome::Create => "alta".to_string(),
            Outcome::Update(c) => c.join("+"),
            Outcome::Same => "igual".into(),
            Outcome::Reject(why) => format!("no: {why}"),
        };
        p.rows.iter().map(one).collect()
    }

    fn get<'a>(doc: &'a ProjectDocument, kind: ResourceKind, code: &str) -> &'a Resource {
        doc.catalog.resources.get(doc.catalog.resources.find_code(kind, code).unwrap()).unwrap()
    }

    fn apply(doc: &mut ProjectDocument, p: &Plan) -> Command {
        p.command.clone().unwrap().apply(doc).unwrap().0
    }

    #[test]
    fn what_is_copied_comes_back_the_same() {
        let doc = crate::demo::demo_document();
        let costs = CostTable::compute(&doc.catalog, RoundingStrategy::HalfAwayFromZero);
        let ids: Vec<ResourceId> = doc.catalog.resources.all().iter().map(|r| r.id).collect();
        let columns: Vec<C> = C::ALL.to_vec();
        for header in [true, false] {
            let text = to_tsv(&doc.catalog, &costs, &columns, &ids, header);
            let s = Setup::new(ResourceList::All, &text, &columns, None, Vec::new()).unwrap();
            assert_eq!(s.header, header);
            let p = run(&doc, &s);
            assert_eq!((p.rows.len(), p.same()), (ids.len(), ids.len()), "{:?}", short(&p));
            assert!(p.command.is_none());
        }
        // En una obra vacía entran todos iguales, salvo el subtipo, que se elige.
        let mut other = ProjectDocument { catalog: Catalog::default(), ..crate::demo::demo_document() };
        other.catalog.currencies = doc.catalog.currencies.clone();
        let text = to_tsv(&doc.catalog, &costs, &columns, &ids, true);
        let mut s = Setup::new(ResourceList::All, &text, &columns, None, Vec::new()).unwrap();
        s.new_families = true;
        let p = run(&other, &s);
        let need = BTreeSet::from([ResourceKind::Subcontract]);
        assert_eq!(p.needs_subkind, need, "{:?}", short(&p));
        s.subkinds = [(ResourceKind::Subcontract, ResourceSubkind::WorkPiecework)].into();
        let p = run(&other, &s);
        assert_eq!((p.created(), p.rejected()), (ids.len(), 0), "{:?}", short(&p));
        let empty = other.clone();
        let undo = apply(&mut other, &p);
        for r in doc.catalog.resources.all() {
            let n = get(&other, r.kind, &r.code);
            let label = |d: &ProjectDocument, r: &Resource| d.catalog.families.label(r.family);
            assert_eq!(
                (&n.description, &n.unit, n.price, n.is_compound),
                (&r.description, &r.unit, r.price, r.is_compound)
            );
            assert_eq!((n.indices, label(&other, n)), (r.indices, label(&doc, r)), "{}", r.code);
            let history = other.catalog.prices.of(n.id).map_or(0, |h| h.records().len());
            assert_eq!(history, usize::from(r.price.is_some()), "{}: el alta deja un registro", r.code);
        }
        undo.apply(&mut other).unwrap();
        assert_eq!(other.catalog.resources.all(), empty.catalog.resources.all());
        assert_eq!(other.catalog.families.all(), empty.catalog.families.all());
    }

    #[test]
    fn every_row_says_what_will_happen_and_why() {
        let mut doc = crate::demo::demo_document();
        let off = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-008").unwrap();
        let r = Resource { status: ResourceStatus::Inactive, ..doc.catalog.resources.get(off).unwrap().clone() };
        doc.catalog.replace_resource(r).unwrap();
        let text = "Clave\tDescripción\tUnidad\tCosto nacional MXN\tFamilia\tFecha del precio\r\n\
            MAT-001\t\t\t4,000.00\t\t\r\n\
            mat-002\tArena de río cribada\tm3\t$420.00\tAgregados\t\r\n\
            MAT-100\tCemento blanco\tsaco\t310.5\tCementantes\t2026-12-01\r\n\
            MAT-100\tOtra vez\tsaco\t1\t\t\r\n\
            MAT-101\tMerma\t(%)mo\t5\t\t\r\n\
            \tSin clave\tpza\t1\t\t\r\n\
            MAT-102\t\tpza\t1\t\t\r\n\
            MAT-103\tCosto malo\tpza\t12,5\t\t\r\n\
            MAT-104\tFamilia nueva\tpza\t9\tTornillería\t01/12/1899\r\n\
            MAT-008\tPintura vinílica, cubeta\t\t\t\t\r\n";
        let s = setup(MATERIALS, text);
        assert!(s.header);
        let p = run(&doc, &s);
        let got = short(&p);
        assert_eq!(got[0], "Costo nacional+Fecha del precio", "la fecha pasa a hoy (RN-17)");
        assert_eq!(got[1], "igual", "ni otra escritura de la clave ni las celdas vacías cambian nada");
        assert_eq!(got[2], "alta");
        assert_eq!(got[3], "no: la clave se repite; se usa el renglón 4");
        assert!(got[4].starts_with("no: "), "{}", got[4]);
        assert_eq!(got[5], "no: no trae clave");
        assert!(got[6].starts_with("no: ") && got[6].contains("descripción"), "{}", got[6]);
        assert!(got[7].starts_with("no: ") && got[7].contains("costo"), "{}", got[7]);
        assert_eq!(got[8], "alta");
        assert_eq!(got[9], "Descripción");
        assert_eq!((p.created(), p.updated(), p.same(), p.rejected()), (2, 2, 1, 5));
        assert_eq!(p.missing, ["Tornillería"]);
        assert!(p.rows[8].notes.iter().any(|n| n.contains("queda sin familia")), "{:?}", p.rows[8].notes);
        assert!(p.rows[8].notes.iter().any(|n| n.contains("1900")), "{:?}", p.rows[8].notes);
        assert_eq!(p.rows[9].notes, ["está inactivo y así se queda"]);
        let before = doc.clone();
        let undo = apply(&mut doc, &p);
        let one = get(&doc, ResourceKind::Material, "MAT-001");
        assert_eq!(one.description, get(&before, ResourceKind::Material, "MAT-001").description);
        let last = doc.catalog.prices.of(one.id).unwrap().last().unwrap().clone();
        assert_eq!(last.origin, PriceChange::Pasted);
        let new = get(&doc, ResourceKind::Material, "MAT-100");
        assert_eq!(doc.catalog.prices.of(new.id).unwrap().last().unwrap().origin, PriceChange::Created);
        let same = get(&doc, ResourceKind::Material, "MAT-002");
        assert_eq!(doc.catalog.prices.of(same.id), before.catalog.prices.of(same.id), "sin cambio, sin registro");
        assert_eq!(get(&doc, ResourceKind::Material, "MAT-008").status, ResourceStatus::Inactive);
        assert_eq!(get(&doc, ResourceKind::Material, "MAT-104").family, None);
        undo.apply(&mut doc).unwrap();
        assert_eq!(doc.catalog.resources.all(), before.catalog.resources.all());
        // La familia nueva solo se crea si se pide.
        let p = run(&before, &Setup { new_families: true, ..s });
        let mut other = before.clone();
        let undo = apply(&mut other, &p);
        let f = get(&other, ResourceKind::Material, "MAT-104").family;
        assert_eq!(other.catalog.families.label(f), "Tornillería");
        undo.apply(&mut other).unwrap();
        assert_eq!(other.catalog.families.all(), before.catalog.families.all());
    }

    /// Criterio de aceptación: en «Todos» un renglón sin naturaleza no se aplica hasta
    /// elegirla, aunque su clave exista en una sola.
    #[test]
    fn in_all_a_row_without_kind_waits_for_it() {
        let doc = crate::demo::demo_document();
        let text = "Naturaleza\tClave\tDescripción\tUnidad\nMano de obra\tMO-001\tPeón general\tjor\n\
                    \tMAT-001\tCemento\tton\nCosas\tX-1\tAlgo\tpza";
        let mut s = setup(ResourceList::All, text);
        let p = run(&doc, &s);
        assert_eq!(
            short(&p),
            ["Descripción", "no: falta la naturaleza: elíjala arriba", "no: «Cosas» no es una naturaleza"]
        );
        assert!(p.needs_kind);
        s.kind = Some(ResourceKind::Material);
        assert_eq!(short(&run(&doc, &s))[1], "Descripción");
        // En la vista de otra naturaleza no entra.
        let p = run(&doc, &setup(MATERIALS, text));
        assert!(short(&p)[0].contains("es de Mano de obra"), "{:?}", short(&p));
        // Equipo sin subtipo: se pide.
        let mut s = setup(ResourceList::Kind(ResourceKind::Equipment), "EQ-9\tGrúa\thr");
        let p = run(&doc, &s);
        assert!(p.needs_subkind.contains(&ResourceKind::Equipment) && p.rejected() == 1);
        s.subkinds.insert(ResourceKind::Equipment, ResourceSubkind::EquipmentRental);
        let p = run(&doc, &s);
        // La renta no es costo horario: también necesita su costo.
        assert!(!short(&p)[0].contains("subtipo"), "{:?}", short(&p));
    }

    #[test]
    fn without_code_the_rows_go_to_the_chosen_resources() {
        let mut doc = crate::demo::demo_document();
        let of = |doc: &ProjectDocument, n: &str| doc.catalog.resources.find_code(ResourceKind::Material, n).unwrap();
        let targets = vec![of(&doc, "MAT-005"), of(&doc, "MAT-006")];
        let new =
            |text: &str, clicked| Setup::new(MATERIALS, text, &visible(MATERIALS), clicked, targets.clone()).unwrap();
        // Una columna de números sobre el costo: va al costo desde el elegido.
        let s = new("15.5\n19\n20", Some(C::NationalCost));
        assert_eq!(s.columns, [Target::Cell(CellField::National)]);
        assert!(s.by_position());
        let p = run(&doc, &s);
        assert_eq!(p.updated(), 2);
        assert_eq!(short(&p)[2], "no: no hay más recursos en la lista a partir del elegido");
        apply(&mut doc, &p);
        let price = |doc: &ProjectDocument, c| get(doc, ResourceKind::Material, c).price.unwrap().national.unwrap().0;
        assert_eq!(price(&doc, "MAT-005"), rust_decimal_macros::dec!(15.5));
        assert_eq!(price(&doc, "MAT-006"), rust_decimal_macros::dec!(19));
        // Con encabezado y sin clave, igual; sin recurso elegido se explica.
        let s = new("Unidad\nm", None);
        assert_eq!(short(&run(&doc, &s)), ["Unidad"]);
        let s = Setup { targets: Vec::new(), ..s };
        assert!(s.check().unwrap_err().contains("elija un recurso"));
        assert!(run(&doc, &s).rows.is_empty());
        // Una tabla que empieza con la clave no se toma por la columna pulsada.
        let s = new("MAT-900\tNuevo\tpza\t12", Some(C::Description));
        assert_eq!(s.columns[0], Target::Cell(CellField::Code));
    }

    #[test]
    fn columns_are_recognized_by_header_or_by_order() {
        use CellField as F;
        let cells = |s: &Setup| s.columns.clone();
        let c = Target::Cell;
        // Clave, descripción, unidad y precio, como suele venir: el precio no cae en Familia.
        let s = setup(MATERIALS, "A-1\tTubo\tm\t18.30\nA-2\tCople\tpza\t$2.10");
        assert_eq!((s.header, cells(&s)), (false, vec![c(F::Code), c(F::Description), c(F::Unit), c(F::National)]));
        let s = setup(MATERIALS, "A-1\tTubo\tm\tEléctrico\tTubería\t18.30\t\t01/12/2026");
        assert_eq!(cells(&s)[3..6], [c(F::Family), c(F::Subfamily), c(F::National)]);
        assert_eq!(cells(&s)[7], c(F::PriceDate));
        let s = setup(MATERIALS, "CÓDIGO\tconcepto\tU.M.\tP. Unitario\tProveedor\nA-1\tTubo\tm\t1\tAcme");
        assert!(s.header);
        assert_eq!(cells(&s), [c(F::Code), c(F::Description), c(F::Unit), c(F::National), Target::Ignore]);
        // Lo que calcula el programa se reconoce y no se usa.
        let s = setup(MATERIALS, "Clave\tCosto base MXN\tCosto final MXN\nA-1\t1\t2");
        assert_eq!(cells(&s), [c(F::Code), Target::Ignore, Target::Ignore]);
        assert!(Setup::new(MATERIALS, " \n\t\n", &visible(MATERIALS), None, Vec::new()).is_none());
        let mut s = setup(MATERIALS, "A-1\tTubo");
        s.columns = vec![c(F::Code), c(F::Code)];
        assert!(s.check().unwrap_err().contains("Dos columnas"));
        for list in ResourceList::all() {
            let options = Target::options(list);
            assert!(options.iter().skip(1).all(|t| !t.label().is_empty()), "{list:?}");
            assert_eq!(options.contains(&Target::Kind), list == ResourceList::All);
        }
    }

    #[test]
    fn a_thousand_rows_are_one_command_with_an_exact_count() {
        let mut doc = crate::demo::demo_document();
        let mut text = String::from("Clave\tDescripción\tUnidad\tCosto nacional\n");
        let (mut new, mut changed, mut same, mut bad) = (0, 0, 0, 0);
        for i in 0..1000 {
            text += &match i % 10 {
                0 if i / 10 < 5 => {
                    changed += 1;
                    format!("MAT-00{}\t\t\t{}\n", i / 10 + 1, 1000 + i)
                }
                0 if i / 10 < 9 => {
                    same += 1;
                    format!("MAT-00{}\t\t\t\n", i / 10 + 1)
                }
                3 => {
                    bad += 1;
                    format!("N-{i:04}\tSin unidad\t\t1\n")
                }
                7 => {
                    bad += 1;
                    format!("N-{i:04}\tCosto mal escrito\tpza\t1.2.3\n")
                }
                _ => {
                    new += 1;
                    format!("N-{i:04}\tMaterial {i}\tpza\t{}.25\n", i)
                }
            };
        }
        let before = doc.clone();
        let start = std::time::Instant::now();
        let p = run(&doc, &setup(MATERIALS, &text));
        assert_eq!((p.created(), p.updated(), p.same(), p.rejected()), (new, changed, same, bad));
        assert_eq!(new + changed + same + bad, 1000);
        let total = doc.catalog.resources.len();
        let undo = apply(&mut doc, &p);
        assert_eq!(doc.catalog.resources.len(), total + new);
        assert_eq!(doc.catalog.prices.len(), before.catalog.prices.len() + new + changed);
        undo.apply(&mut doc).unwrap();
        assert_eq!(doc.catalog.resources.all(), before.catalog.resources.all());
        assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    }
}
