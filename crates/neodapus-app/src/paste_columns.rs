//! Qué dato es cada columna de lo que se pega: encabezados, monedas y la celda donde empieza.
//!
//! La regla que cuida (bitácora D‑127): un importe nunca termina en un recurso, un dato o
//! una moneda distintos de los del original. Lo que no se puede saber no se supone: queda
//! como pregunta ([`Doubt`]) o como [`Target::Unset`], y no se aplica nada hasta que el
//! usuario responda.

use neodapus_domain::check::check_code;
use neodapus_domain::fields::exact_name;
use neodapus_domain::text::fold;
use neodapus_domain::{
    Catalog, CostPart, Currency, CurrencySet, FieldFormat, PercentBase, ResourceColumn as C, ResourceField,
    ResourceFieldKind, ResourceKind, ResourceList, ResourceStatus, ResourceSubkind, is_currency_code, norm_v1,
};

use crate::resource_paste::{kind_from_text, read_date, subkind_from_text};
use crate::resources::CellField;

/// Renglones con su número en lo pegado, desde 1.
pub type Rows = [(usize, Vec<String>)];

/// Lo que se reconoce en un encabezado: las monedas de la obra y los campos personalizados
/// que se ven en la lista donde se pega.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    set: CurrencySet,
    fields: Vec<ResourceField>,
}

impl std::ops::Deref for Words {
    type Target = CurrencySet;
    fn deref(&self) -> &CurrencySet {
        &self.set
    }
}

/// Lo que dice un título de los campos personalizados.
enum Own<'a> {
    /// Es ese campo, con la moneda que escribe el título.
    Sure(&'a ResourceField, Option<String>),
    /// Puede ser ese, y hay que decirlo: por qué se duda.
    Doubt(&'a ResourceField, String),
}

impl Words {
    pub fn new(catalog: &Catalog, list: ResourceList) -> Self {
        let fields = catalog.fields_in_order().into_iter().filter(|f| list.shows(f)).cloned().collect();
        Self { set: catalog.currencies.clone(), fields }
    }

    pub fn field(&self, id: u64) -> Option<&ResourceField> {
        self.fields.iter().find(|f| f.id == id)
    }

    /// El campo al que va una columna, si va a uno.
    pub fn field_of(&self, t: Target) -> Option<&ResourceField> {
        match t {
            Target::Cell(CellField::Field(id)) => self.field(id),
            _ => None,
        }
    }

    /// El nombre de un destino con su moneda: «Costo nacional MXN», «Flete (USD)».
    pub fn label(&self, t: Target) -> String {
        match (self.field_of(t), t.part().and_then(|p| code_of(&self.set, p))) {
            (Some(f), _) => f.title(),
            (None, Some(code)) => format!("{} {code}", t.label()),
            (None, None) => t.label().to_string(),
        }
    }

    /// Los destinos que se ofrecen. En un campo calculado no se pega.
    pub fn options(&self, list: ResourceList) -> Vec<Target> {
        let mut v = Target::options(list);
        let own = self.fields.iter().filter(|f| f.kind != ResourceFieldKind::Formula);
        v.extend(own.map(|f| Target::Cell(CellField::Field(f.id))));
        v
    }

    /// Un nombre coincide si es el mismo sin contar mayúsculas; un acento, la ñ o un espacio de
    /// más bastan para dudar (M1.2.8, sección 4.6).
    fn own(&self, title: &str) -> Option<Own<'_>> {
        let loose = |t: &str| norm_v1(t).split_whitespace().collect::<Vec<_>>().join(" ").replace('ñ', "n");
        let find = |name: &str| {
            let same: Vec<&ResourceField> =
                self.fields.iter().filter(|f| exact_name(&f.name) == exact_name(name)).collect();
            match same.as_slice() {
                [one] => Some(Own::Sure(one, None)),
                [first, _, ..] => Some(Own::Doubt(first, "hay dos campos con ese nombre".into())),
                [] => self
                    .fields
                    .iter()
                    .find(|f| loose(&f.name) == loose(name))
                    .map(|f| Own::Doubt(f, format!("se parece a su campo «{}» y no es el mismo nombre", f.name))),
            }
        };
        if let Some(o) = find(title) {
            return Some(o);
        }
        // «Flete (USD)», «Flete USD»: el nombre y su moneda.
        let t = title.trim();
        let (name, code) = match t.strip_suffix(')').and_then(|t| t.rsplit_once('(')) {
            Some(x) => x,
            None => t.rsplit_once(char::is_whitespace)?,
        };
        let code = only_currency(code, &self.set)?;
        match find(name)? {
            Own::Sure(f, _) if f.format == FieldFormat::Currency && f.currency == code => {
                Some(Own::Sure(f, Some(code)))
            }
            Own::Sure(f, _) if f.format == FieldFormat::Currency => {
                Some(Own::Doubt(f, format!("dice {code} y su campo «{}» es en {}", f.name, f.currency)))
            }
            Own::Sure(f, _) => Some(Own::Doubt(f, format!("dice {code} y su campo «{}» no lleva moneda", f.name))),
            doubt => Some(doubt),
        }
    }

    /// Lee un encabezado, sea de un dato del recurso o de un campo personalizado. Si puede ser
    /// de los dos, no se adivina (M1.2.8, sección 4.7, regla 4).
    pub(crate) fn heading(&self, text: &str) -> Option<Heading> {
        let base = read_heading(text, &self.set);
        let shown = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let (f, currency, doubt) = match self.own(text) {
            None => return base,
            Some(Own::Sure(f, currency)) => (f, currency, None),
            Some(Own::Doubt(f, why)) => (f, None, Some(why)),
        };
        if f.kind == ResourceFieldKind::Formula {
            // Un calculado no se captura: si el título también es de un dato, es de ese dato.
            return match (base, doubt) {
                (None, None) => {
                    let note = Some(format!("«{shown}» no se usa: ese campo se calcula"));
                    Some(Heading { note, ..Heading::sure(Target::Ignore) })
                }
                (base, _) => base,
            };
        }
        match (base, doubt) {
            (None, None) => Some(Heading { currency, ..Heading::sure(Target::Cell(CellField::Field(f.id))) }),
            (Some(h), None) if h.is_cost() => Some(Heading {
                target: Target::Unset,
                ask: Some("puede ser un costo del recurso o su campo personalizado"),
                vague: false,
                own: Some(f.id),
                ..h
            }),
            (Some(h), None) => {
                let note = format!("«{shown}» puede ser «{}» o su campo personalizado: elija cuál", h.target.label());
                Some(Heading { note: Some(note), own: Some(f.id), plain: true, ..Heading::sure(Target::Unset) })
            }
            (Some(h), Some(_)) => Some(h),
            (None, Some(why)) => {
                let note = Some(format!("«{shown}» {why}: elija qué es, o no la use"));
                Some(Heading { note, own: Some(f.id), plain: true, ..Heading::sure(Target::Unset) })
            }
        }
    }
}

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
    /// En qué moneda está el importe de cada renglón (D‑132).
    Currency,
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
        v.push(Self::Currency);
        v
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unset => "Elija qué es",
            Self::Ignore => "(no usar)",
            Self::Kind => C::Kind.label(),
            Self::Subkind => "Subtipo",
            Self::Compound => C::Compound.label(),
            Self::Currency => "Moneda del renglón",
            Self::Cell(CellField::Field(_)) => "Campo personalizado",
            Self::Cell(f) => {
                C::ALL.into_iter().find(|c| CellField::from_column(*c) == Some(f)).map_or("", |c| c.label())
            }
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

    pub(crate) fn of_part(part: CostPart) -> Self {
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
            // Lo que admite un campo personalizado se revisa celda por celda.
            Self::Cell(CellField::Field(_)) => Shape::Any,
            _ => Shape::Text,
        }
    }

    /// `true` si ese texto es de los pocos que admite el dato. `None` si admite cualquiera.
    fn accepts(self, text: &str) -> Option<bool> {
        match self {
            Self::Kind => Some(kind_from_text(text).is_some()),
            Self::Subkind => Some(ResourceKind::ALL.into_iter().any(|k| subkind_from_text(k, text).is_some())),
            Self::Compound => Some(read_compound(text).is_some()),
            // Un costo del que falta decir algo: los importes de abajo confirman el encabezado.
            Self::Unset => Some(is_amount(text)),
            t => match t.takes() {
                Shape::Number => Some(is_amount(text)),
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
    /// Lo que le falta decir para saber qué costo es: «no dice su moneda». Se pregunta en la
    /// vista previa (D‑131, D‑132).
    pub ask: Option<&'static str>,
    /// Habla de dinero, pero no dice que sea el costo por unidad: «Importe», «Valor», «USD».
    pub vague: bool,
    /// El campo personalizado que puede ser, cuando no es seguro.
    pub own: Option<u64>,
    /// Le falta decir qué es y no habla de un costo.
    pub plain: bool,
}

impl Heading {
    fn sure(target: Target) -> Self {
        Self { target, currency: None, note: None, ask: None, vague: false, own: None, plain: false }
    }

    /// Un encabezado de costo, se sepa o no cuál de los dos es.
    pub(crate) fn is_cost(&self) -> bool {
        self.target.part().is_some() || (self.target == Target::Unset && !self.plain)
    }

    /// Nombra un costo y nada más, con su moneda o sin ella: «Costo», «Precio USD».
    fn is_firm_cost(&self) -> bool {
        self.target.part().is_some() || (self.ask.is_some() && !self.vague)
    }
}

/// Un encabezado que habla de dinero, ya sin la moneda.
enum Cost {
    /// «Costo», «Precio unitario»: no dice cuál de los dos es.
    Plain,
    /// «Importe», «Valor», o nada más la moneda: puede no ser el costo por unidad.
    Vague,
    Part(CostPart),
    /// Costo base o final: los calcula NEODAPUS.
    Computed,
    /// Empieza como un costo y dice algo más: «Precio IVA», «Precio anterior».
    Other(String),
}

fn cost_name(words: &[&str]) -> Option<Cost> {
    let plain = |w: &str| {
        ["costo", "precio", "p unitario", "pu", "p u", "cu", "c u", "precio unitario", "costo unitario"].contains(&w)
            || ["salario", "salario base"].contains(&w)
    };
    let vague = |w: &str| {
        ["", "importe", "importes", "monto", "valor", "valor unitario", "tarifa", "total", "neto", "cotizacion"]
            .contains(&w)
            || ["precios", "costos", "precio total", "costo total", "importe total", "importe unitario"].contains(&w)
    };
    let name = words.join(" ");
    Some(match name.as_str() {
        "costo nacional" | "precio nacional" => Cost::Part(CostPart::National),
        "costo extranjero" | "precio extranjero" => Cost::Part(CostPart::Foreign),
        "costo base" | "costo final" => Cost::Computed,
        n if plain(n) => Cost::Plain,
        n if vague(n) => Cost::Vague,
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
    if ["mext", "divisas"].contains(&word) {
        // «Moneda extranjera» es la de la obra; si no tiene, es una que la obra no captura.
        return Some(set.foreign.as_ref().map_or("moneda extranjera".into(), |c| c.code.clone()));
    }
    named_currency(word).or_else(|| is_currency_code(word).then(|| word.to_uppercase()))
}

/// Las maneras usuales de escribir una moneda sin su código.
fn named_currency(word: &str) -> Option<String> {
    match word {
        "mn" | "mxp" => Some("MXN".into()),
        "us$" | "$us" | "u$s" | "usd$" | "us" | "dls" | "dll" | "dlls" | "dlrs" | "dolar" | "dolares" | "dollar"
        | "dollars" | "dlr" | "dol" | "dols" => Some("USD".into()),
        "€" | "euro" | "euros" => Some("EUR".into()),
        "£" => Some("GBP".into()),
        "¥" | "yen" | "yenes" => Some("JPY".into()),
        "yuan" | "yuanes" | "renminbi" | "rmb" => Some("CNY".into()),
        "quetzal" | "quetzales" => Some("GTQ".into()),
        "udi" | "udis" => Some("MXV".into()),
        _ => None,
    }
}

/// Las palabras de un texto, sin acentos, mayúsculas, puntos ni signos. Lo que se escribe
/// con dos palabras y es otra moneda queda en su código: «dólares canadienses» no son USD.
pub(crate) fn words_of(text: &str) -> Vec<String> {
    let flat: String = fold(text)
        .replace("m. n.", "mn")
        .replace("m. e.", "mext")
        .replace("moneda nacional", "mn")
        .chars()
        .filter(|c| *c != '.')
        .map(|c| if c.is_whitespace() || "()[]{}:;,-_/|«»\"'*=+".contains(c) { ' ' } else { c })
        .collect();
    // «M.E.» y «ME» son moneda extranjera; «me», en minúsculas, es una palabra.
    let foreign = text
        .split(|c: char| c.is_whitespace() || "()[]:;,/|".contains(c))
        .any(|t| t == "ME" || ["m.e.", "m.e"].contains(&t.to_lowercase().as_str()));
    let mut out: Vec<String> = Vec::new();
    for w in flat.split(' ').filter(|w| !w.is_empty()) {
        let of = |starts: &[(&str, &str)]| starts.iter().find(|(s, _)| w.starts_with(s)).map(|(_, c)| c.to_string());
        let other = match out.last().map(String::as_str) {
            Some("canadian") if w.starts_with("dollar") => Some("cad".into()),
            Some("australian") if w.starts_with("dollar") => Some("aud".into()),
            Some("libra" | "libras") => of(&[("esterlin", "gbp")]),
            Some("franco" | "francos") => of(&[("suizo", "chf")]),
            Some("moneda" | "divisa" | "divisas") => {
                of(&[("extranjer", "mext"), ("american", "usd"), ("estadounid", "usd"), ("canadiens", "cad")])
            }
            Some("dolar" | "dolares") => {
                of(&[("canadiens", "cad"), ("australian", "aud"), ("american", "usd"), ("estadounid", "usd")])
            }
            Some("peso" | "pesos") => of(&[
                ("mexican", "mxn"),
                ("mx", "mxn"),
                ("colombian", "cop"),
                ("chilen", "clp"),
                ("argentin", "ars"),
                ("cuban", "cup"),
                ("dominican", "dop"),
                ("uruguay", "uyu"),
                ("filipin", "php"),
            ]),
            _ => None,
        };
        match other {
            Some(code) => *out.last_mut().expect("hay una") = code,
            None if w == "me" && foreign => out.push("mext".into()),
            None => out.push(w.to_string()),
        }
    }
    out
}

/// «Pesos» es la moneda nacional solo si la obra la llama así; si no, no se sabe de dónde son.
fn pesos(set: &CurrencySet) -> String {
    let c = &set.national;
    let name =
        if c.name.trim().is_empty() { Currency::described(c.code.trim(), c.factor).name } else { c.name.clone() };
    if ["peso", "pesos", "pesos mexicanos", "peso mexicano"].contains(&fold(name.trim()).as_str()) {
        c.code.clone()
    } else {
        "pesos".into()
    }
}

/// Los códigos de ISO que se buscan en cualquier texto.
const USUAL: [&str; 21] = [
    "mxn", "usd", "eur", "cad", "gbp", "jpy", "cny", "chf", "brl", "cop", "clp", "ars", "gtq", "uyu", "dop", "aud",
    "cup", "php", "mxv", "krw", "inr",
];

/// Las monedas que nombra un texto cualquiera: «PRECIOS EN USD», «US$ 45», «45 dólares». De
/// ISO solo las usuales: en un título, «GEL» o «TOP» no son una moneda.
pub(crate) fn mentioned(text: &str, set: &CurrencySet) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in words_of(text) {
        let runs = word.split(|c: char| !(c.is_alphabetic() || "$€£¥".contains(c))).filter(|r| !r.is_empty());
        for run in runs {
            let bare = run.trim_matches('$');
            let own = [Some(&set.national), set.foreign.as_ref(), Some(&set.project)];
            let own = own.into_iter().flatten().any(|c| fold(c.code.trim()) == bare);
            let code = match (currency_word(run, set), bare) {
                (_, "peso" | "pesos") => Some(pesos(set)),
                (Some(c), _) if own || !is_currency_code(run) || USUAL.contains(&run) => Some(c),
                (None, b) if own || USUAL.contains(&b) => currency_word(b, set),
                _ => None,
            };
            if let Some(c) = code.filter(|c| !out.contains(c)) {
                out.push(c);
            }
        }
    }
    // «Libras» también es un peso: cuenta si el texto habla de dinero.
    let priced = speaks_of_money(text);
    for (name, code) in [("libras", "GBP"), ("francos", "CHF"), ("soles", "PEN")] {
        if priced && words_of(text).iter().any(|w| w == name) && !out.iter().any(|c| c == code) {
            out.push(code.into());
        }
    }
    out
}

pub(crate) fn speaks_of_money(text: &str) -> bool {
    let money = ["precio", "costo", "importe", "cotiza", "moneda", "tarifa", "cambio", "t.c"];
    money.iter().any(|w| fold(text).contains(w))
}

/// La moneda de una celda que no dice otra cosa: «USD», «M.N.», «Dólares», «MXN (pesos)».
pub(crate) fn only_currency(text: &str, set: &CurrencySet) -> Option<String> {
    let words = words_of(text);
    // «USD/m3», «USD x pza», «usd por pieza»: la moneda y por qué unidad.
    let bar = words_of(text.split('/').next().unwrap_or_default()).len();
    let per = words.iter().position(|w| ["x", "por", "per", "cada", "c"].contains(&w.as_str()));
    let end = per.unwrap_or(words.len()).min(bar);
    let (words, unit) = words.split_at(end);
    if unit.iter().any(|w| currency_word(w, set).is_some()) {
        return None; // «USD/MXN» es un tipo de cambio
    }
    let rest = |w: &&String| !["$", "en", "peso", "pesos"].contains(&w.as_str()) && currency_word(w, set).is_none();
    if words.is_empty() || words.iter().any(|w| rest(&w)) {
        return None;
    }
    let mut named: Vec<String> = words.iter().filter_map(|w| currency_word(w, set)).collect();
    if named.is_empty() && words.iter().any(|w| w.starts_with("peso")) {
        named.push(pesos(set));
    }
    named.dedup();
    if named.len() == 1 { named.pop() } else { None }
}

/// Encabezado de una columna que dice en qué moneda está cada renglón.
pub(crate) fn is_currency_heading(text: &str) -> bool {
    let name = words_of(text).join(" ");
    [
        "moneda",
        "monedas",
        "divisa",
        "mon",
        "divisas",
        "tipo de moneda",
        "moneda del costo",
        "moneda del precio",
        "moneda de costo",
    ]
    .contains(&name.as_str())
        || ["moneda de precio", "currency", "moneda costo", "moneda precio"].contains(&name.as_str())
}

/// El título de la columna del proveedor: pegar no lo cambia y se dice (D‑140).
pub(crate) fn is_supplier_heading(text: &str) -> bool {
    words_of(text).join(" ") == fold(C::Supplier.label())
}

/// Lee un encabezado con nombres exactos: el de la columna, su título corto y los comunes
/// en una hoja. `None` si no se reconoce.
pub fn read_heading(text: &str, set: &CurrencySet) -> Option<Heading> {
    let words = words_of(text);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let name = words.join(" ");
    if name.is_empty() {
        return None;
    }
    let sure = |target| Some(Heading::sure(target));
    let plain = |t: &str| fold(t).replace('.', "");
    let known = C::ALL.into_iter().find(|c| plain(c.label()) == name || plain(c.title()) == name);
    // «Proveedor» no cuenta como encabezado conocido: también se escribe arriba de la tabla,
    // con el nombre de la empresa. Pegar no lo usa ([`is_supplier_heading`]).
    if let Some(c) = known.filter(|c| !matches!(c, C::NationalCost | C::ForeignCost | C::Supplier)) {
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
        _ if is_currency_heading(text) => return sure(Target::Currency),
        _ => {}
    }
    // Un costo: se aparta la moneda y lo que queda debe ser un nombre exacto.
    let found: Vec<String> = words.iter().filter_map(|w| currency_word(w, set)).collect();
    let rest: Vec<&str> =
        words.iter().copied().filter(|w| currency_word(w, set).is_none() && !["$", "en"].contains(w)).collect();
    let cost = cost_name(&rest)?;
    if rest.is_empty() && found.is_empty() && !words.contains(&"$") {
        return None;
    }
    let shown = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let currency = found.first().cloned();
    let vague = matches!(cost, Cost::Vague);
    let unset = |currency: Option<String>, why: String| {
        let note = Some(format!("«{shown}»: {why}"));
        Some(Heading { currency, note, vague, ..Heading::sure(Target::Unset) })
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
        Cost::Plain | Cost::Vague => None,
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
            // Nunca se supone que es la nacional (decisión de Antonio, D‑131).
            None => {
                let ask = if vague { "no dice si es el costo por unidad ni su moneda" } else { "no dice su moneda" };
                Some(Heading { ask: Some(ask), vague, ..Heading::sure(Target::Unset) })
            }
        };
    }
    let options: Vec<CostPart> =
        CostPart::ALL.into_iter().filter(|p| same(*p) && part.is_none_or(|own| own == *p)).collect();
    if let [one] = options.as_slice() {
        if vague {
            let ask = Some("no dice si es el costo por unidad");
            return Some(Heading { currency, ask, vague, ..Heading::sure(Target::Unset) });
        }
        return Some(Heading { currency, ..Heading::sure(Target::of_part(*one)) });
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

/// Un importe, aunque traiga escrita su moneda.
fn is_amount(s: &str) -> bool {
    is_number(s) || amount_with_currency(s)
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
        if is_amount(v) {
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
    /// Si el renglón que sigue al encabezado todavía es parte de él.
    Second,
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
fn guess_header(rows: &Rows, set: &Words, clicked: Option<C>, known: bool) -> (bool, bool) {
    let Some((_, first)) = rows.first() else { return (false, true) };
    let cells: Vec<(usize, &str)> =
        first.iter().enumerate().filter(|(_, c)| !c.is_empty()).map(|(i, c)| (i, c.as_str())).collect();
    let read: Vec<Option<Heading>> = cells.iter().map(|(_, c)| set.heading(c)).collect();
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
    if cells.iter().any(|(_, c)| is_amount(c) || read_date(c).is_ok()) {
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
        let money = h.is_cost();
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
    /// Columnas en las que al menos una celda es una clave de la obra.
    pub traces: &'a [bool],
    /// Columnas que dicen la moneda de cada renglón.
    pub currency: &'a [usize],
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

    fn data(&self, column: usize) -> bool {
        values(self.rows, column).next().is_some()
    }

    /// Claves de la obra en una columna que no es la primera, y la primera no las explica.
    fn elsewhere(&self, i: usize) -> bool {
        let at = |v: &[bool], i: usize| v.get(i) == Some(&true);
        at(self.codes, i) || (at(self.traces, i) && !at(self.traces, 0))
    }

    fn only_keys(&self) -> bool {
        let n = values(self.rows, 0).count();
        n > 1 && self.rows.iter().zip(self.known).filter(|(_, k)| **k).count() == n
    }

    fn all_status(&self, column: usize) -> bool {
        let status = |s: &str| ResourceStatus::ALL.iter().any(|x| fold(x.label()) == fold(s));
        values(self.rows, column).all(status)
    }

    /// Si la columna `i` de lo pegado trae lo que lleva esa columna de la vista. Un número
    /// en la descripción solo se acepta si fue la celda elegida: ahí suele ser un precio.
    fn fits(&self, i: usize, c: C, chosen: bool) -> bool {
        let is = shape_of(self.rows, i);
        match c {
            // Las claves de la obra en otro lugar: los renglones son de esos recursos.
            c if i > 0 && c != C::Code && self.elsewhere(i) => false,
            // Puras claves, y varias, pegadas en un dato que no es la clave.
            c if self.width == 1 && c != C::Code && self.only_keys() => false,
            _ if is == Shape::Any => true,
            C::Status => self.all_status(i),
            C::Compound => values(self.rows, i).all(|v| read_compound(v).is_some()),
            C::Kind => values(self.rows, i).all(|v| kind_from_text(v).is_some()),
            C::BaseCost | C::FinalCost | C::Documents => is == Shape::Number,
            C::Description | C::UserCode if !chosen => is != Shape::Number,
            c => {
                let takes = Target::of_column(self.list, c).takes();
                takes == Shape::Any || takes == is
            }
        }
    }

    /// Las columnas de la vista desde `at`, seguidas y sin saltarse ninguna, como en una hoja
    /// de cálculo. Desde la primera en que los datos no corresponden ya no se sabe qué es
    /// cada una: quedan sin decir, y no se les busca otro lugar (§2.D del encargo; D‑132).
    fn from(&self, view: &[C], at: usize, chosen: Option<C>) -> Placed {
        let mut p = Placed { columns: Vec::new(), exact: true };
        for i in 0..self.width {
            if self.currency.contains(&i) {
                p.columns.push(Target::Currency);
                // Lo que sigue de la moneda ya no va emparejado con la vista.
                p.exact &= !(i + 1..self.width).any(|k| self.data(k));
                continue;
            }
            let lost = p.columns.contains(&Target::Unset);
            p.columns.push(match view.get(at + i) {
                _ if !self.data(i) => view.get(at + i).map_or(Target::Ignore, |c| Target::of_column(self.list, *c)),
                // Lo que no cabe también se revisa: si son las claves, los renglones son de ellas.
                None if !lost && !self.elsewhere(i) => {
                    p.exact = false;
                    Target::Ignore
                }
                Some(c) if !lost && self.fits(i, *c, i == 0 && chosen == Some(*c)) => Target::of_column(self.list, *c),
                _ => {
                    p.exact = false;
                    Target::Unset
                }
            });
        }
        p
    }

    /// Un renglón completo de esta misma vista: tantas columnas como copia, cada una con lo
    /// que puede decir, y algo que lo confirma: el estado, o claves de la obra en su lugar.
    fn whole_row(&self) -> Option<Placed> {
        let copied = self.copied();
        let marked = |c: C| copied.iter().position(|x| *x == c);
        let proven = marked(C::Status).is_some_and(|i| self.data(i))
            || marked(C::Code).is_some_and(|i| self.codes.get(i) == Some(&true));
        if self.width < 2 || self.width != copied.len() || !proven {
            return None;
        }
        Some(self.from(&copied, 0, None)).filter(|p| p.exact)
    }

    /// Las columnas si se empieza en la que se pulsó.
    fn at_clicked(&self) -> Placed {
        let at = self.clicked.and_then(|c| self.visible.iter().position(|v| *v == c)).unwrap_or(0);
        self.from(self.visible, at, self.clicked)
    }

    /// Las columnas si la primera es la clave.
    fn at_code(&self) -> Placed {
        if let Some(p) = self.whole_row() {
            return p;
        }
        let unknown = |width: usize| Placed {
            columns: (0..width).map(|i| if self.data(i) { Target::Unset } else { Target::Ignore }).collect(),
            exact: false,
        };
        if self.width > 1 && self.data(0) && self.all_status(0) {
            // Copiado sin encabezados de una vista con otras columnas: no se adivina.
            return unknown(self.width);
        }
        // En «Todos», una columna de puras naturalezas lo es en cualquier lugar.
        let kinds = (0..self.width).find(|i| {
            self.list == ResourceList::All
                && self.data(*i)
                && values(self.rows, *i).all(|v| kind_from_text(v).is_some())
        });
        let Some(kinds) = kinds else {
            return match self.visible.iter().position(|c| *c == C::Code) {
                Some(at) => self.from(self.visible, at, None),
                None => unknown(self.width),
            };
        };
        let rows: Vec<(usize, Vec<String>)> = self
            .rows
            .iter()
            .map(|(n, r)| (*n, r.iter().enumerate().filter(|(i, _)| *i != kinds).map(|(_, c)| c.clone()).collect()))
            .collect();
        let view: Vec<C> = self.visible.iter().copied().filter(|c| *c != C::Kind).collect();
        let currency: Vec<usize> =
            self.currency.iter().filter(|i| **i != kinds).map(|i| i - usize::from(*i > kinds)).collect();
        let without =
            |v: &[bool]| -> Vec<bool> { v.iter().enumerate().filter(|(i, _)| *i != kinds).map(|(_, c)| *c).collect() };
        let (codes, traces) = (without(self.codes), without(self.traces));
        let width = self.width - 1;
        let rest =
            Order { rows: &rows, width, visible: &view, currency: &currency, codes: &codes, traces: &traces, ..*self };
        let at = view.iter().position(|c| *c == C::Code);
        let mut p = at.map_or_else(|| unknown(width), |at| rest.from(&view, at, None));
        p.columns.insert(kinds, Target::Kind);
        p.exact = false;
        p
    }

    /// Las columnas propuestas, y las que traen números y nadie ha dicho qué son. Un importe
    /// solo queda propuesto si se eligió la celda donde empieza y lo pegado cabe exacto ahí
    /// (D‑132); en cualquier otro caso se pregunta. Si se eligió un
    /// costo y esa columna viene vacía, los importes de la siguiente también se preguntan.
    ///
    /// Elegida otra celda, un importe que cae después en un costo no dice en qué moneda está:
    /// puede ser copia de otra obra (D‑135).
    pub fn propose(&self, start: Start) -> (Vec<Target>, Vec<usize>) {
        let p = if start == Start::Code { self.at_code() } else { self.at_clicked() };
        let empty = !self.data(0) && matches!(self.clicked, Some(C::NationalCost | C::ForeignCost));
        // Dos columnas de números pueden ser cantidad y precio, o precio e IVA: caber exacto no
        // dice cuál es el costo ni en qué moneda está (R‑09).
        let number = |(i, t): (usize, &Target)| {
            shape_of(self.rows, i) == Shape::Number
                || (!matches!(t.takes(), Shape::Text | Shape::Any) && values(self.rows, i).any(is_amount))
        };
        let numbers = p.columns.iter().enumerate().filter(|(i, t)| number((*i, t))).count();
        let unclear = numbers > 1 && p.columns.iter().any(|t| t.part().is_some());
        let declared = p.exact && !empty && !unclear && (start == Start::Clicked || self.clicked == Some(C::Code));
        let mut columns = p.columns;
        let mut asked = Vec::new();
        for (i, t) in columns.iter_mut().enumerate() {
            let number = shape_of(self.rows, i) == Shape::Number;
            // Solo la celda elegida declara su costo, y es la primera columna.
            let declared = declared && (i == 0 || t.part().is_none());
            if number && (*t == Target::Unset || (!declared && t.takes() == Shape::Number)) {
                *t = Target::Unset;
                asked.push(i);
            } else if !declared && t.part().is_some() && self.data(i) && !values(self.rows, i).all(is_gap) {
                *t = Target::Unset;
            }
        }
        (columns, asked)
    }

    /// Las columnas con datos que quedan fuera de la vista si se empieza donde se pulsó.
    pub fn overflow(&self) -> Vec<usize> {
        let at = self.clicked.and_then(|c| self.visible.iter().position(|v| *v == c)).unwrap_or(0);
        let left = self.visible.len() - at;
        (left..self.width).filter(|i| self.data(*i)).collect()
    }

    /// Dónde empieza, y si es seguro. Con varias columnas, solo es seguro lo que se demuestra
    /// (D‑133): que la primera es la clave, porque todas existen y no caben en otra parte, o
    /// que no puede serlo, porque ninguna de sus celdas existe ni se escribe como una clave.
    /// Un total, un grupo, una nota, un vacío o una clave repetida no demuestran nada.
    pub fn guess(&self) -> (Start, bool) {
        if self.clicked.is_none_or(|c| c == C::Code) || self.whole_row().is_some() {
            return (Start::Code, true);
        }
        let first: Vec<&str> = values(self.rows, 0).filter(|v| !is_gap(v)).collect();
        if first.is_empty() || !(1..self.width).any(|i| self.data(i)) {
            return (Start::Clicked, true);
        }
        let here = self.at_clicked();
        if self.traces.first() == Some(&true) {
            let filled = |r: &[String]| r.iter().any(|c| !c.is_empty());
            let known = self.rows.iter().zip(self.known).filter(|((_, r), _)| filled(r)).all(|(_, k)| *k);
            return (Start::Code, known && !here.exact);
        }
        let numeric = first.iter().filter(|v| is_number(v)).count() * 2 > first.len();
        // Importes donde se eligió un importe: solo se duda si van numerados, 1001, 1002 o 1.01, 1.02.
        let amounts = numeric && here.columns[0].takes() == Shape::Number && here.exact;
        let doubt = if amounts { numbered(&first) } else { first.iter().any(|v| may_be_code(v, self.clicked)) };
        match doubt {
            true => (if numeric || here.exact { Start::Clicked } else { Start::Code }, false),
            false => (Start::Clicked, true),
        }
    }
}

/// Si los números van uno tras otro, o empiezan con cero, como una partida o una clave.
fn numbered(first: &[&str]) -> bool {
    let read: Vec<rust_decimal::Decimal> = first.iter().filter_map(|v| v.replace(',', "").parse().ok()).collect();
    let next = |w: &&[rust_decimal::Decimal]| {
        w[0].scale() == w[1].scale() && w[1] - w[0] == rust_decimal::Decimal::new(1, w[0].scale())
    };
    let steps = read.windows(2).filter(next).count();
    let zero = |v: &&str| v.len() > 1 && v.starts_with('0') && !v.starts_with("0.");
    (steps > 0 && steps * 2 + 1 >= read.len()) || first.iter().any(zero)
}

/// Si algo se puede leer como una clave, aunque también pueda ser un importe: «1001»,
/// «1.01», «MAT-001». Solo no lo es lo que lleva signo de moneda, o comas y centavos.
fn may_be_code(text: &str, clicked: Option<C>) -> bool {
    let money = text.contains('$') || amount_with_currency(text) || (text.contains(',') && text.contains('.'));
    let unit = clicked == Some(C::Unit)
        && text.chars().count() <= 3
        && text.trim_end_matches(['2', '3']).chars().all(char::is_alphabetic);
    let digit = text.chars().any(|c| c.is_ascii_digit());
    let fraction = text.contains('/') && text.chars().all(|c| c.is_ascii_digit() || c == '/');
    digit && !money && !unit && !fraction && check_code(text).is_ok() && !text.contains(' ') && read_date(text).is_err()
}

struct Placed {
    columns: Vec<Target>,
    /// Cada columna trae lo que lleva la de la vista, y ninguna queda fuera.
    exact: bool,
}

// ---------------------------------------------------------------- partes de la tabla

/// Qué renglones son títulos y encabezados, y cuáles son datos.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Layout {
    /// El renglón de los encabezados.
    pub head: usize,
    /// Cuántos renglones ocupa el encabezado: «Costo» y abajo «USD» son dos.
    pub span: usize,
    pub header: bool,
    /// `false` si hay que preguntar si ese renglón es un encabezado.
    pub sure: bool,
    /// Otro renglón de encabezados entre los datos: son dos tablas.
    pub other: Option<usize>,
}

/// Cuántos renglones con algo escrito se revisan buscando los encabezados.
const TITLES: usize = 15;

fn filled(r: &[String]) -> Vec<(usize, &str)> {
    r.iter().enumerate().filter(|(_, c)| !c.is_empty()).map(|(i, c)| (i, c.as_str())).collect()
}

fn like_code(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_digit()) && !s.contains(' ')
}

/// Lee la tabla de arriba abajo. `keyed`: el renglón trae la clave de un recurso.
pub(crate) fn layout(rows: &Rows, set: &Words, clicked: Option<C>, keyed: &[bool]) -> Layout {
    let full: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].1.iter().any(|c| !c.is_empty())).collect();
    let Some(top) = full.first().copied() else { return Layout::default() };
    let plain = |c: &str| !is_amount(c) && read_date(c).is_err();
    // Un renglón de puros nombres de columna.
    let titled = |i: usize| {
        let cells = filled(&rows[i].1);
        let read: Vec<Heading> = cells.iter().filter_map(|(_, c)| set.heading(c)).collect();
        let named = read.len();
        !keyed[i]
            && named >= 2
            // «Moneda: USD» habla de la lista, no nombra columnas.
            && read.iter().any(|h| !h.vague && h.target != Target::Currency)
            && named * 2 >= cells.len()
            && cells.iter().all(|(_, c)| plain(c))
            && (set.heading(cells[0].1).is_some() || !like_code(cells[0].1))
    };
    let guess = |i: usize| guess_header(&rows[i..], set, clicked, keyed[i]);
    // Arriba de un encabezado: el nombre de la lista, el proveedor, la fecha.
    let above = |i: usize| {
        let cells = filled(&rows[i].1);
        !keyed[i] && (cells.len() <= 2 || cells.len() * 3 <= rows[i].1.len().max(1))
    };
    let mut l = Layout { head: top, span: 1, header: false, sure: true, other: None };
    let found = if titled(top) {
        Some(top)
    } else {
        full.iter()
            .copied()
            .take(TITLES)
            .find(|i| titled(*i))
            .filter(|i| *i > top && full.iter().take_while(|j| *j < i).all(|j| above(*j)))
    };
    let firm = |i: usize| {
        let cells = filled(&rows[i].1);
        cells.iter().all(|(_, c)| plain(c))
            && cells.iter().any(|(k, c)| {
                set.heading(c).is_some_and(|h| h.is_firm_cost() || (h.is_cost() && !h.vague))
                    && shape_of(&rows[i + 1..], *k) == Shape::Number
            })
    };
    let text = |i: usize| filled(&rows[i].1).iter().all(|(_, c)| !is_amount(c) && !is_gap(c)) && above(i);
    // Un título y abajo el encabezado de una sola columna: «PRECIOS EN USD» y «Costo USD».
    let single = || {
        let names = |i: usize| filled(&rows[i].1).iter().any(|(_, c)| set.heading(c).is_some_and(|h| !h.vague));
        let i = full.iter().copied().take(TITLES).skip(1).find(|i| firm(*i) && !keyed[*i])?;
        full.iter().take_while(|j| **j < i).all(|j| text(*j) && !names(*j)).then_some(i)
    };
    if let Some(i) = found {
        let (header, sure) = guess(i);
        // Con títulos arriba y los nombres abajo no hay duda de cuál es el encabezado.
        (l.head, l.header, l.sure) = if i == top { (i, header, sure) } else { (i, true, true) };
    } else if let Some(i) = single() {
        (l.head, l.header, l.sure) = (i, true, true);
    } else {
        (l.header, l.sure) = guess(top);
        if !l.header && l.sure && stray_title(rows, top, keyed[top]) {
            l.sure = false;
        }
    }
    // «Costo» arriba y en el renglón de los nombres nada más la moneda.
    if let Some(up) = full.iter().copied().take_while(|i| *i < l.head).last().filter(|_| l.header) {
        let under = |k: usize| rows[l.head].1.get(k).map_or("", String::as_str);
        let cells = filled(&rows[up].1);
        let wide = |(k, c): &(usize, &str)| {
            set.heading(c).is_some_and(|h| h.is_firm_cost()) && !set.heading(under(*k)).is_some_and(|h| !h.vague)
        };
        if cells.iter().all(wide) {
            (l.span, l.head) = (l.head - up + 1, up);
        }
    }
    if l.header && l.span == 1 && second_row(rows, l.head, set, keyed) {
        l.span = full.iter().find(|i| **i > l.head).map_or(1, |i| i - l.head + 1);
    }
    let from = if l.header || !l.sure { l.head + l.span } else { top };
    l.other = full.iter().copied().find(|i| *i >= from && titled(*i));
    l
}

/// Un renglón de texto arriba de los datos que no se reconoce como encabezado y tampoco
/// parece un recurso: «VALOR DE LISTA» sobre los importes. Si se tomara por un dato
/// ocuparía el lugar del primer recurso y recorrería a los demás.
pub(crate) fn stray_title(rows: &Rows, at: usize, keyed: bool) -> bool {
    let cells = filled(&rows[at].1);
    let below = &rows[at + 1..];
    let plain = |c: &str| !is_amount(c) && read_date(c).is_err() && !is_gap(c);
    let Some((first, text)) = cells.first().copied() else { return false };
    let codes = values(below, 0).filter(|v| like_code(v)).count() * 2 > values(below, 0).count();
    if keyed || (first == 0 && cells.len() > 1 && like_code(text) && codes) {
        return false;
    }
    let over_numbers = cells.iter().any(|(i, c)| {
        let under = || values(below, *i).any(|v| is_amount(v) || read_date(v).is_ok());
        plain(c) && under() && !(*i == 0 && like_code(c))
    });
    let wide = below.iter().any(|(_, r)| filled(r).len() > 1);
    over_numbers || (cells.len() == 1 && plain(text) && !(like_code(text) && codes) && wide)
}

/// Renglones que no parecen un recurso: un total, un grupo o una nota entre los datos. Sin
/// clave cada renglón ocupa el lugar de un recurso, y uno de estos recorrería a los demás.
/// `used`: las columnas con datos, se peguen o no; `unit`: la de la unidad, que sí puede venir sola.
pub(crate) fn odd_rows(rows: &Rows, used: &[usize], unit: Option<usize>) -> Vec<usize> {
    const TOTALS: [&str; 8] = ["total", "totales", "subtotal", "subtotales", "suma", "sumas", "gran", "iva"];
    let full: Vec<(usize, Vec<(usize, &str)>)> =
        rows.iter().enumerate().map(|(i, (_, r))| (i, filled(r))).filter(|(_, c)| !c.is_empty()).collect();
    let wide = full.iter().filter(|(_, c)| c.len() > 1).count() * 2 >= full.len();
    // Un renglón de solo texto se pregunta aunque haya muchos: basta otro con texto e importe.
    let priced = full.iter().any(|(_, c)| c.len() > 1 && c.iter().any(|(_, c)| is_amount(c)));
    // Un importe solo es un total si todos los demás dicen qué son; si no, es un recurso del que
    // nada más se pega el costo.
    let multi = || full.iter().filter(|(_, c)| c.len() > 1);
    let texts = multi().count() > 1
        && used
            .iter()
            .any(|i| shape_of(rows, *i) == Shape::Text && multi().all(|(_, c)| c.iter().any(|(k, _)| k == i)));
    let total = |c: &str| {
        let w = words_of(c);
        let first = w.first().map_or("", String::as_str);
        w.len() <= 5
            && (TOTALS.contains(&first) && (first != "gran" || w.len() > 1 && w[1] == "total")
                || (first == "sub" && w.len() > 1 && w[1] == "total"))
    };
    let odd = |cells: &[(usize, &str)]| {
        let text = |c: &str| !is_amount(c) && read_date(c).is_err() && !is_gap(c);
        let unit =
            |(k, c): (usize, &str)| Some(k) == unit && (c.chars().count() <= 4 || PercentBase::from_unit(c).is_some());
        cells.iter().any(|(_, c)| total(c))
            || (used.len() > 1
                && cells.len() == 1
                && !unit(cells[0])
                && if text(cells[0].1) { wide || priced } else { wide && texts })
    };
    full.iter().filter(|(_, c)| odd(c)).map(|(i, _)| *i).collect()
}

/// Si el renglón que sigue al encabezado es su segunda parte: la moneda, «nacional».
fn second_row(rows: &Rows, head: usize, set: &Words, keyed: &[bool]) -> bool {
    let Some(at) = (head + 1..rows.len()).find(|i| !filled(&rows[*i].1).is_empty()) else { return false };
    let cells = filled(&rows[at].1);
    if keyed[at] || cells.iter().any(|(_, c)| is_amount(c) || read_date(c).is_ok() || is_gap(c)) {
        return false;
    }
    let titles = titles(rows, head, at - head + 1, set);
    let cost = |i: usize| set.heading(&titles[i]).is_some_and(|h| h.target.part().is_some() || h.ask.is_some());
    // La columna «Moneda» dice «USD» en cada renglón: eso es un dato.
    let data = |i: usize| rows[head].1.get(i).is_some_and(|t| is_currency_heading(t));
    let money = |(i, c): &(usize, &str)| {
        !data(*i) && (only_currency(c, set).is_some() || set.heading(c).is_some_and(|h| h.is_cost()) || cost(*i))
    };
    let over_amounts = |(i, _): &(usize, &str)| shape_of(&rows[at + 1..], *i) == Shape::Number;
    cells.iter().any(|x| money(x) && over_amounts(x)) && cells.iter().all(|x| money(x) || set.heading(x.1).is_some())
}

/// El título de cada columna, con los renglones del encabezado juntos. Un «Costo» que abarca
/// varias columnas vale para las de su derecha que solo dicen la moneda.
pub(crate) fn titles(rows: &Rows, head: usize, span: usize, set: &Words) -> Vec<String> {
    let width = rows.iter().map(|(_, r)| r.len()).max().unwrap_or(0);
    let cell = |r: usize, i: usize| rows.get(r).and_then(|(_, r)| r.get(i)).map_or("", String::as_str);
    let mut wide = String::new();
    (0..width)
        .map(|i| {
            let first = cell(head, i);
            let rest: Vec<&str> = (head + 1..head + span).map(|r| cell(r, i)).filter(|c| !c.is_empty()).collect();
            if !first.is_empty() {
                wide = if set.heading(first).is_some_and(|h| h.is_cost() && !h.vague) {
                    first.into()
                } else {
                    String::new()
                };
            }
            let first = if first.is_empty() && !rest.is_empty() { wide.as_str() } else { first };
            let whole = std::iter::once(first).chain(rest.iter().copied()).filter(|c| !c.is_empty());
            let whole = whole.collect::<Vec<_>>().join(" ");
            if rest.is_empty() || set.heading(&whole).is_some() {
                return whole;
            }
            // Dicen lo mismo o cosas que juntas no se entienden: la que se reconozca, si la
            // otra no habla de dinero.
            let known: Vec<&str> =
                std::iter::once(first).chain(rest.iter().copied()).filter(|c| set.heading(c).is_some()).collect();
            let money = known.iter().any(|c| set.heading(c).is_some_and(|h| h.is_cost()));
            match known.as_slice() {
                [one] if !money && mentioned(&whole, set).is_empty() => (*one).to_string(),
                _ => whole,
            }
        })
        .collect()
}

// ---------------------------------------------------------------- señales de otra moneda

/// Algo en lo pegado que nombra una moneda fuera del encabezado de los costos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Signal {
    pub currency: String,
    /// Dónde está: «el renglón 1 dice «PRECIOS EN USD»».
    pub place: String,
    /// La columna, si es un importe con su moneda: «US$ 45».
    pub column: Option<usize>,
}

/// Las columnas que dicen la moneda de cada renglón: por su título, o porque no traen otra
/// cosa.
pub(crate) fn currency_columns(body: &Rows, titles: &[String], width: usize, set: &Words) -> Vec<usize> {
    let only = |i: usize| {
        let mut v = values(body, i).filter(|c| !is_gap(c)).peekable();
        v.peek().is_some() && v.all(|c| only_currency(c, set).is_some() && !mentioned(c, set).is_empty())
    };
    let title = |i: usize| titles.get(i).map_or("", String::as_str);
    let known = |i: usize| set.heading(title(i)).is_some_and(|h| h.target.is_data() && !h.is_cost());
    (0..width).filter(|i| is_currency_heading(title(*i)) || (only(*i) && !known(*i))).collect()
}

/// Busca monedas en los títulos de arriba y en los datos.
/// `text`: columnas que ya se sabe que son un texto del recurso.
pub(crate) fn signals(
    rows: &Rows,
    head: usize,
    body: usize,
    currency: &[usize],
    text: &[bool],
    set: &CurrencySet,
) -> Vec<Signal> {
    let mut out: Vec<Signal> = Vec::new();
    let mut add = |code: String, place: String, column: Option<usize>| {
        if !out.iter().any(|s| s.currency == code && s.column == column) {
            out.push(Signal { currency: code, place, column });
        }
    };
    let short = |t: &str| {
        let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
        if t.chars().count() > 60 { t.chars().take(57).collect::<String>() + "…" } else { t }
    };
    for (i, (line, r)) in rows.iter().enumerate() {
        if (head..body).contains(&i) {
            continue; // el encabezado ya se leyó columna por columna
        }
        let cells = filled(r);
        for (k, c) in &cells {
            if currency.contains(k) && i >= body {
                continue;
            }
            let found = mentioned(c, set);
            if found.is_empty() {
                continue;
            }
            let amount = amount_with_currency(c);
            let speaks = || speaks_of_money(c) || only_currency(c, set).is_some();
            // En una descripción, «perfil euro» no es una moneda; en cualquier otra columna sí.
            if i < head || amount || cells.len() == 1 || text.get(*k) != Some(&true) || speaks() {
                for code in found {
                    add(code, format!("el renglón {line} dice «{}»", short(c)), amount.then_some(*k));
                }
            }
        }
    }
    out
}

/// «US$ 45.00», «45 USD»: un importe y nada más que su moneda.
pub(crate) fn amount_with_currency(text: &str) -> bool {
    if is_number(text) || text.contains('/') {
        return false;
    }
    let digit = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '-');
    let number: String = text.chars().filter(|c| digit(*c)).collect();
    let words: String = text.chars().map(|c| if digit(c) && c != '.' { ' ' } else { c }).collect();
    let words = words_of(&words);
    let currency = |w: &String| {
        let bare = w.trim_matches('$');
        bare.starts_with("peso") || USUAL.contains(&bare) || (!is_currency_code(w) && named_currency(w).is_some())
    };
    is_number(number.trim_matches(['.', ','])) && words.iter().all(|w| w == "$" || w == "en" || currency(w))
}
