//! Qué dato es cada columna de lo que se pega: encabezados, monedas y la celda donde empieza.
//!
//! La regla que cuida (bitácora D‑127): un importe nunca termina en un recurso, un dato o
//! una moneda distintos de los del original. Lo que no se puede saber no se supone: queda
//! como pregunta ([`Doubt`]) o como [`Target::Unset`], y no se aplica nada hasta que el
//! usuario responda.

use neodapus_domain::check::check_code;
use neodapus_domain::text::fold;
use neodapus_domain::{
    CostPart, CurrencySet, ResourceColumn as C, ResourceKind, ResourceList, ResourceStatus, ResourceSubkind,
    is_currency_code,
};

use crate::resource_paste::{kind_from_text, read_date, subkind_from_text};
use crate::resources::CellField;

/// Renglones con su número en lo pegado, desde 1.
pub type Rows = [(usize, Vec<String>)];

/// A qué dato va una columna de lo pegado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    /// Falta decirlo: hay algo en la columna que no se puede dar por hecho.
    Unset,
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
            Self::Unset => "Elija qué es",
            Self::Ignore => "(no usar)",
            Self::Kind => C::Kind.label(),
            Self::Subkind => "Subtipo",
            Self::Compound => C::Compound.label(),
            Self::Cell(f) => {
                C::ALL.into_iter().find(|c| CellField::from_column(*c) == Some(f)).map_or("", |c| c.label())
            }
        }
    }

    /// El nombre con su moneda: «Costo nacional MXN».
    pub fn label_in(self, set: &CurrencySet) -> String {
        match self.part().and_then(|p| code_of(set, p)) {
            Some(code) => format!("{} {code}", self.label()),
            None => self.label().to_string(),
        }
    }

    /// Qué parte del costo es, si lo es.
    pub fn part(self) -> Option<CostPart> {
        match self {
            Self::Cell(CellField::National) => Some(CostPart::National),
            Self::Cell(CellField::Foreign) => Some(CostPart::Foreign),
            _ => None,
        }
    }

    fn of_part(part: CostPart) -> Self {
        Self::Cell(match part {
            CostPart::National => CellField::National,
            CostPart::Foreign => CellField::Foreign,
        })
    }

    pub(crate) fn of_column(list: ResourceList, c: C) -> Self {
        match c {
            C::Kind if list == ResourceList::All => Self::Kind,
            C::Compound => Self::Compound,
            c => CellField::from_column(c).map_or(Self::Ignore, Self::Cell),
        }
    }

    /// `true` si dice algo que se puede cambiar en un recurso.
    pub(crate) fn is_data(self) -> bool {
        matches!(self, Self::Cell(_) | Self::Subkind | Self::Compound)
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

    /// `true` si ese texto es de los pocos que admite el dato. `None` si admite cualquiera.
    fn accepts(self, text: &str) -> Option<bool> {
        match self {
            Self::Kind => Some(kind_from_text(text).is_some()),
            Self::Subkind => Some(ResourceKind::ALL.into_iter().any(|k| subkind_from_text(k, text).is_some())),
            Self::Compound => Some(read_compound(text).is_some()),
            t => match t.takes() {
                Shape::Number => Some(is_number(text)),
                Shape::Date => Some(read_date(text).is_ok()),
                _ => None,
            },
        }
    }
}

/// Lo que dice una celda de la columna C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CompoundMark {
    Hourly,
    Yes,
    No,
}

pub(crate) fn read_compound(text: &str) -> Option<CompoundMark> {
    match fold(text.trim()).as_str() {
        "h" => Some(CompoundMark::Hourly),
        "+" | "x" | "si" | "compuesto" => Some(CompoundMark::Yes),
        "no" | "simple" => Some(CompoundMark::No),
        _ => None,
    }
}

fn code_of(set: &CurrencySet, part: CostPart) -> Option<&str> {
    match part {
        CostPart::National => Some(set.national.code.as_str()),
        CostPart::Foreign => set.foreign.as_ref().map(|c| c.code.as_str()),
    }
}

/// Las monedas en que se capturan costos: «MXN», o «MXN y USD».
fn codes(set: &CurrencySet) -> String {
    match &set.foreign {
        Some(f) => format!("{} y {}", set.national.code, f.code),
        None => set.national.code.clone(),
    }
}

// ---------------------------------------------------------------- encabezados

/// Lo que dice un encabezado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    pub target: Target,
    /// Moneda escrita en el encabezado, si trae una.
    pub currency: Option<String>,
    /// Por qué quedó sin asignar, o lo que conviene saber.
    pub note: Option<String>,
}

/// Un encabezado que habla de dinero, ya sin la moneda.
enum Cost {
    /// «Costo», «Precio unitario»: no dice cuál de los dos es.
    Plain,
    Part(CostPart),
    /// Costo base o final: los calcula NEODAPUS.
    Computed,
    /// Empieza como un costo y dice algo más: «Precio IVA», «Precio anterior».
    Other(String),
}

fn cost_name(words: &[&str]) -> Option<Cost> {
    let plain = |w: &str| {
        ["costo", "precio", "p unitario", "pu", "cu", "precio unitario", "costo unitario", "salario", "salario base"]
            .contains(&w)
    };
    let name = words.join(" ");
    Some(match name.as_str() {
        "costo nacional" | "precio nacional" => Cost::Part(CostPart::National),
        "costo extranjero" | "precio extranjero" => Cost::Part(CostPart::Foreign),
        "costo base" | "costo final" => Cost::Computed,
        n if plain(n) => Cost::Plain,
        _ => {
            let head = (1..words.len()).rev().find(|n| {
                let start = words[..*n].join(" ");
                plain(&start) || start == "costo nacional" || start == "costo extranjero"
            })?;
            Cost::Other(words[head..].join(" "))
        }
    })
}

/// La moneda que nombra una palabra. Los códigos de la obra valen aunque no sean de ISO.
fn currency_word(word: &str, set: &CurrencySet) -> Option<String> {
    let own = [Some(&set.national), set.foreign.as_ref(), Some(&set.project)];
    if let Some(c) = own.into_iter().flatten().find(|c| fold(c.code.trim()) == word) {
        return Some(c.code.clone());
    }
    match word {
        "mn" | "mxp" => Some("MXN".into()),
        "us$" | "dls" | "dlls" | "dolar" | "dolares" => Some("USD".into()),
        "€" | "euro" | "euros" => Some("EUR".into()),
        w if is_currency_code(w) => Some(w.to_uppercase()),
        _ => None,
    }
}

/// Lee un encabezado con nombres exactos: el de la columna, su título corto y los comunes
/// en una hoja. `None` si no se reconoce.
pub fn read_heading(text: &str, set: &CurrencySet) -> Option<Heading> {
    let flat: String = fold(text)
        .chars()
        .filter(|c| *c != '.')
        .map(|c| if c.is_whitespace() || "()[]:;,-_/".contains(c) { ' ' } else { c })
        .collect();
    let words: Vec<&str> = flat.split(' ').filter(|w| !w.is_empty()).collect();
    let name = words.join(" ");
    if name.is_empty() {
        return None;
    }
    let sure = |target| Some(Heading { target, currency: None, note: None });
    let plain = |t: &str| fold(t).replace('.', "");
    let known = C::ALL.into_iter().find(|c| plain(c.label()) == name || plain(c.title()) == name);
    if let Some(c) = known.filter(|c| !matches!(c, C::NationalCost | C::ForeignCost)) {
        return sure(Target::of_column(ResourceList::All, c));
    }
    match name.as_str() {
        "codigo" | "id" => return sure(Target::Cell(CellField::Code)),
        "concepto" | "nombre" => return sure(Target::Cell(CellField::Description)),
        "u" | "um" => return sure(Target::Cell(CellField::Unit)),
        "fecha de costo" | "fecha de precio" | "fecha del costo" => {
            return sure(Target::Cell(CellField::PriceDate));
        }
        "tipo" | "tipo de recurso" | "tipo de insumo" => return sure(Target::Kind),
        "subtipo" => return sure(Target::Subkind),
        _ => {}
    }
    // Un costo: se aparta la moneda y lo que queda debe ser un nombre exacto.
    let found: Vec<String> = words.iter().filter_map(|w| currency_word(w, set)).collect();
    let rest: Vec<&str> =
        words.iter().copied().filter(|w| currency_word(w, set).is_none() && !["$", "en"].contains(w)).collect();
    let cost = cost_name(&rest)?;
    let shown = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let currency = found.first().cloned();
    let unset = |currency: Option<String>, why: String| {
        Some(Heading { target: Target::Unset, currency, note: Some(format!("«{shown}»: {why}")) })
    };
    if found.iter().any(|c| Some(c) != currency.as_ref()) {
        return unset(None, "nombra dos monedas; diga qué es la columna o déjela sin usar".into());
    }
    let part = match cost {
        Cost::Computed => return sure(Target::Ignore),
        Cost::Other(extra) => {
            let why = format!(
                "«{}» no es una moneda de la obra ({}) ni un costo conocido; diga qué es la columna o déjela sin usar",
                extra.to_uppercase(),
                codes(set)
            );
            return unset(currency, why);
        }
        Cost::Plain => None,
        Cost::Part(p) => Some(p),
    };
    let same = |p: CostPart| match (&currency, code_of(set, p)) {
        (Some(c), Some(own)) => c.trim().eq_ignore_ascii_case(own.trim()),
        _ => false,
    };
    if currency.is_none() {
        return match part {
            // Sin moneda extranjera en la obra, la ficha rechaza cada renglón con su motivo.
            Some(p) => sure(Target::of_part(p)),
            None => Some(Heading {
                target: Target::Cell(CellField::National),
                currency: None,
                note: Some(format!("«{shown}» no dice su moneda: se toma en {}, la nacional", set.national.code)),
            }),
        };
    }
    let options: Vec<CostPart> =
        CostPart::ALL.into_iter().filter(|p| same(*p) && part.is_none_or(|own| own == *p)).collect();
    if let [one] = options.as_slice() {
        return Some(Heading { target: Target::of_part(*one), currency, note: None });
    }
    let code = currency.clone().unwrap_or_default();
    let why = if options.len() > 1 {
        format!("{code} es la moneda nacional y también la extranjera de la obra; diga cuál de los dos costos es")
    } else if let Some(p) = part.filter(|_| CostPart::ALL.into_iter().any(same)) {
        let what = if p == CostPart::National { "nacional" } else { "extranjera" };
        format!("{code} no es la moneda {what} de la obra; corrija el encabezado o deje la columna sin usar")
    } else {
        format!(
            "la obra captura costos en {}, no en {code}; convierta los importes en la hoja o deje la columna sin usar",
            codes(set)
        )
    };
    unset(Some(code), why)
}

// ---------------------------------------------------------------- clase de los datos

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Any,
    Text,
    Number,
    Date,
}

pub(crate) fn is_number(s: &str) -> bool {
    s.parse::<neodapus_domain::Money>().is_ok() || s.parse::<neodapus_domain::Quantity>().is_ok()
}

/// Lo que se escribe donde falta un dato, o un error de la hoja de cálculo.
fn is_gap(s: &str) -> bool {
    s.starts_with('#') || ["-", "–", "—", "n/a", "na", "n/d", "nd", "s/c", "s/p", "?"].contains(&fold(s).as_str())
}

/// Las celdas con algo escrito de una columna.
fn values(rows: &Rows, column: usize) -> impl Iterator<Item = &str> {
    rows.iter().filter_map(move |(_, r)| r.get(column)).map(String::as_str).filter(|c| !c.is_empty())
}

/// De qué clase es una columna. Manda la mayoría: una celda inválida se rechaza en su
/// renglón y no cambia a dónde va la columna. Vacía admite cualquiera.
fn shape_of(rows: &Rows, column: usize) -> Shape {
    let (mut all, mut numbers, mut dates, mut gaps) = (0, 0, 0, 0);
    for v in values(rows, column) {
        all += 1;
        if is_number(v) {
            numbers += 1;
        } else if read_date(v).is_ok() {
            dates += 1;
        } else if is_gap(v) {
            gaps += 1;
        }
    }
    let most = |n: usize| n > 0 && (n * 2 >= all || n + gaps == all);
    match (all - gaps, most(numbers), most(dates)) {
        (0, ..) => Shape::Any,
        (_, true, _) => Shape::Number,
        (_, _, true) => Shape::Date,
        _ => Shape::Text,
    }
}

// ---------------------------------------------------------------- propuestas

/// Lo que no se puede saber por lo pegado y se pregunta antes de aplicar nada.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Doubt {
    /// Si el primer renglón son encabezados o datos.
    Header,
    /// Si la primera columna es la clave o va donde se pulsó.
    Start,
}

/// Dónde empieza una tabla sin encabezados.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Start {
    /// La primera columna es la clave (manual, pág. 60: columnas aparejadas a la vista).
    Code,
    /// En la columna que se pulsó, y de ahí a la derecha, en el orden de la vista.
    Clicked,
}

/// Si el primer renglón es un encabezado, y si es seguro. `known`: trae la clave de un
/// recurso en su columna de claves.
pub(crate) fn guess_header(rows: &Rows, set: &CurrencySet, clicked: Option<C>, known: bool) -> (bool, bool) {
    let Some((_, first)) = rows.first() else { return (false, true) };
    let cells: Vec<(usize, &str)> =
        first.iter().enumerate().filter(|(_, c)| !c.is_empty()).map(|(i, c)| (i, c.as_str())).collect();
    let read: Vec<Option<Heading>> = cells.iter().map(|(_, c)| read_heading(c, set)).collect();
    let named = read.iter().flatten().count();
    let body = &rows[1..];
    if named == 0 {
        return (false, true);
    }
    if body.iter().all(|(_, r)| r.iter().all(String::is_empty)) {
        // Un renglón solo: si todo son nombres de columna no trae nada que pegar.
        return (named == cells.len() && cells.len() > 1, cells.len() == 1 || named < cells.len());
    }
    if known {
        return (false, true);
    }
    let starts = read[0].is_some();
    // Lo que delata a un renglón de datos: la clave de un recurso, o algo como «MAT-001».
    let code = |s: &str| s.chars().any(|c| c.is_ascii_digit()) && !s.contains(' ');
    if !starts && code(cells[0].1) {
        return (false, true);
    }
    if cells.iter().any(|(_, c)| is_number(c) || read_date(c).is_ok()) {
        let most = named * 2 > cells.len();
        return (most, !most);
    }
    // Los datos de abajo contradicen al encabezado: «Costo» sobre puros textos.
    let fits = |(i, h): (usize, &Option<Heading>)| {
        let Some(h) = h else { return true };
        let mut below = values(body, i).filter(|v| !is_gap(v)).filter_map(|v| h.target.accepts(v)).peekable();
        below.peek().is_none() || below.any(|ok| ok)
    };
    let fits = cells.iter().map(|(i, _)| *i).zip(&read).all(fits);
    if let ([(i, _)], Some(h)) = (cells.as_slice(), &read[0]) {
        // Una sola celda: «Unidad» sobre la columna Descripción puede ser una descripción.
        let here = clicked.map(|c| Target::of_column(ResourceList::All, c));
        let proven = || {
            let v: Vec<Option<bool>> = values(body, *i).map(|v| h.target.accepts(v)).collect();
            !v.is_empty() && v.iter().all(|x| *x == Some(true))
        };
        let money = h.target.part().is_some() || h.target == Target::Unset;
        return (true, fits && (here.is_none_or(|t| t == h.target) || money || proven()));
    }
    // «Costo» sobre puros números no es un dato más de la columna.
    let titles = |(i, h): (usize, &Option<Heading>)| {
        let Some(h) = h else { return false };
        let below: Vec<Option<bool>> = values(body, i).map(|v| h.target.accepts(v)).collect();
        !below.is_empty() && below.iter().all(|x| *x == Some(true))
    };
    let proven = cells.iter().map(|(i, _)| *i).zip(&read).any(titles);
    if named == cells.len() || (named >= 2 && named * 2 >= cells.len()) || proven {
        return (true, fits);
    }
    if starts || named * 2 >= cells.len() { (starts, false) } else { (false, true) }
}

/// Lo que hace falta para proponer columnas sin encabezado.
pub(crate) struct Order<'a> {
    pub list: ResourceList,
    pub rows: &'a Rows,
    pub width: usize,
    /// Las columnas de la vista, en su orden.
    pub visible: &'a [C],
    /// La columna que se pulsó, si hay un recurso elegido.
    pub clicked: Option<C>,
    /// La primera celda ya es la clave de un recurso, renglón por renglón.
    pub known: &'a [bool],
    /// Columnas en las que la mayoría son claves de la obra.
    pub codes: &'a [bool],
}

impl Order<'_> {
    /// Las columnas con que copia esta vista: en «Todos» siempre va la naturaleza.
    fn copied(&self) -> Vec<C> {
        let mut v = self.visible.to_vec();
        if self.list == ResourceList::All && !v.contains(&C::Kind) {
            v.push(C::Kind);
        }
        v
    }

    /// Renglones copiados completos de esta misma vista: tantas columnas como copia, cada
    /// una con lo que esa columna puede decir, y algo que lo confirma: el estado, o claves
    /// de la obra en el lugar de la clave.
    fn is_whole_row(&self) -> bool {
        let copied = self.copied();
        let status = |s: &str| ResourceStatus::ALL.iter().any(|x| fold(x.label()) == fold(s));
        let fits = |(i, c): (usize, &C)| match c {
            C::Status => values(self.rows, i).all(status),
            C::Compound => values(self.rows, i).all(|v| read_compound(v).is_some()),
            C::Kind => values(self.rows, i).all(|v| kind_from_text(v).is_some()),
            C::BaseCost | C::FinalCost => matches!(shape_of(self.rows, i), Shape::Number | Shape::Any),
            c => {
                let (takes, is) = (Target::of_column(self.list, *c).takes(), shape_of(self.rows, i));
                takes == Shape::Any || is == Shape::Any || takes == is
            }
        };
        let marked = |c: C| copied.iter().position(|x| *x == c);
        let proven = marked(C::Status).is_some_and(|i| values(self.rows, i).next().is_some())
            || marked(C::Code).is_some_and(|i| self.codes.get(i) == Some(&true));
        self.width > 1 && self.width == copied.len() && proven && copied.iter().enumerate().all(fits)
    }

    fn starts_with_status(&self) -> bool {
        let status = |s: &str| ResourceStatus::ALL.iter().any(|x| fold(x.label()) == fold(s));
        self.width > 1 && values(self.rows, 0).next().is_some() && values(self.rows, 0).all(status)
    }

    /// Desde la columna pulsada y en el orden de la vista, sin saltarse ninguna, como en
    /// una hoja de cálculo. Lo que no se captura o no cabe no se usa.
    pub fn clicked_columns(&self) -> Vec<Target> {
        let at = self.clicked.and_then(|c| self.visible.iter().position(|v| *v == c));
        (0..self.width)
            .map(|i| at.and_then(|at| self.visible.get(at + i)))
            .map(|c| c.map_or(Target::Ignore, |c| Target::of_column(self.list, *c)))
            .collect()
    }

    /// Las columnas con datos que quedan fuera de la vista si se empieza donde se pulsó.
    pub fn overflow(&self) -> Vec<usize> {
        let at = self.clicked.and_then(|c| self.visible.iter().position(|v| *v == c)).unwrap_or(0);
        let left = self.visible.len() - at;
        (left..self.width).filter(|i| values(self.rows, *i).next().is_some()).collect()
    }

    /// Desde la clave, en el orden de la vista. Se salta la que no puede recibir esos
    /// valores: en «clave, descripción, unidad, precio» el precio no cae en Familia.
    pub fn code_columns(&self) -> Vec<Target> {
        if self.is_whole_row() {
            return self.copied().iter().map(|c| Target::of_column(self.list, *c)).collect();
        }
        if self.starts_with_status() {
            // Copiado sin encabezados de una vista con otras columnas: no se adivina.
            return (0..self.width)
                .map(|i| if values(self.rows, i).next().is_some() { Target::Unset } else { Target::Ignore })
                .collect();
        }
        // En «Todos», una columna de puras naturalezas lo es en cualquier lugar.
        let kinds = (1..self.width).find(|i| {
            self.list == ResourceList::All
                && values(self.rows, *i).next().is_some()
                && values(self.rows, *i).all(|v| kind_from_text(v).is_some())
        });
        let order: Vec<Target> = self
            .visible
            .iter()
            .map(|c| Target::of_column(self.list, *c))
            .filter(|t| *t != Target::Ignore && (kinds.is_none() || *t != Target::Kind))
            .collect();
        let mut next = order.iter().position(|t| *t == Target::Cell(CellField::Code)).unwrap_or(0);
        (0..self.width)
            .map(|i| {
                if kinds == Some(i) {
                    return Target::Kind;
                }
                let shape = shape_of(self.rows, i);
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

    /// La primera columna que se saltó otra de la vista para llegar a su lugar.
    pub fn skipped(&self, columns: &[Target]) -> Option<usize> {
        let at = |t: &Target| self.visible.iter().position(|c| Target::of_column(self.list, *c) == *t);
        let gap = |w: &[Target]| match (at(&w[0]), at(&w[1])) {
            (Some(a), Some(b)) if w[1] != Target::Ignore && b > a => {
                self.visible[a + 1..b].iter().any(|c| Target::of_column(self.list, *c) != Target::Ignore)
            }
            _ => false,
        };
        (!self.is_whole_row()).then(|| columns.windows(2).position(gap).map(|i| i + 1)).flatten()
    }

    /// Dónde empieza, y si es seguro.
    pub fn guess(&self) -> (Start, bool) {
        if self.clicked.is_none_or(|c| c == C::Code) || self.is_whole_row() {
            return (Start::Code, true);
        }
        if self.width == 1 {
            return (Start::Clicked, true);
        }
        let first: Vec<&str> = values(self.rows, 0).collect();
        let filled = |r: &[String]| r.iter().any(|c| !c.is_empty());
        let gaps = self.rows.iter().any(|(_, r)| filled(r) && r[0].is_empty());
        let mut seen = std::collections::BTreeSet::new();
        let code = |v: &str| check_code(v).is_ok() && !v.contains(' ') && read_date(v).is_err();
        if first.is_empty() || gaps || !first.iter().all(|v| code(v) && seen.insert(fold(v))) {
            return (Start::Clicked, true);
        }
        let known = self.rows.iter().zip(self.known).filter(|((_, r), _)| filled(r)).all(|(_, k)| *k);
        let numeric = first.iter().all(|v| is_number(v));
        // Un importe con centavos, signo o comas no es una clave.
        if numeric && !known && first.iter().any(|v| v.contains(['.', '$', ','])) {
            return (Start::Clicked, true);
        }
        let columns = self.clicked_columns();
        let fits = self.overflow().is_empty()
            && columns.iter().enumerate().all(|(i, t)| {
                let shape = shape_of(self.rows, i);
                *t == Target::Ignore || t.takes() == Shape::Any || shape == Shape::Any || t.takes() == shape
            });
        if known {
            return (Start::Code, !fits);
        }
        if numeric {
            let cost = columns[0].takes() == Shape::Number;
            return (Start::Clicked, fits && cost);
        }
        // Cabe donde se pulsó, o no parece una clave: manda la celda elegida.
        if fits || !first.iter().any(|v| v.chars().any(|c| c.is_ascii_digit())) {
            return (Start::Clicked, true);
        }
        (Start::Code, false)
    }
}
