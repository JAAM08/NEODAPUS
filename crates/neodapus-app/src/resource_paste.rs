//! Copiar y pegar recursos con el portapapeles, compatible con hojas de cálculo (manual
//! OPUS, pág. 60).
//!
//! El manual pide que las columnas estén «aparejadas» a las de la vista y dice que sin la
//! clave solo se actualizan los datos. Lo demás es de NEODAPUS: antes de aplicar se arma
//! un [`Plan`] que dice, renglón por renglón, qué va a pasar y por qué, y cada renglón
//! pasa por la misma revisión que la ficha.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use neodapus_calc::CostTable;
use neodapus_domain::text::fold;
use neodapus_domain::{
    Catalog, CodeOwner, CostPart, CurrencySet, FieldFormat, FormField, Money, PercentBase, PriceChange, Resource,
    ResourceColumn as C, ResourceField, ResourceFieldKind, ResourceId, ResourceKind, ResourceList, ResourceStatus,
    ResourceSubkind, ResourceValue, norm_v1,
};

use crate::clipboard::{clean, is_blank, split_rows};
use crate::command::Command;
use crate::excel::{CodeHints, error_in};
use crate::field_values::{self, Ambiguity, CellReading, is_foreign_number, read_pasted};
use crate::filters::CellValue;
use crate::paste_columns::{
    CompoundMark, Heading, Layout, Order, Signal, amount_with_currency, currency_columns, is_currency_heading,
    is_number, is_supplier_heading, layout, mentioned, odd_rows, only_currency, read_compound, signals,
    speaks_of_money, stray_title, titles, words_of,
};
pub use crate::paste_columns::{Doubt, Start, Target, Words};
use crate::resource_list::cell_value;
use crate::resources::{CellField, DATE_FORMAT, ResourceForm, date_notice, find_family, parse_date};

/// Los recursos como texto tabulado, con esas columnas. Los costos van completos, sin
/// símbolo ni comas, para que la hoja de cálculo los lea como números; su encabezado dice
/// en qué moneda están.
pub fn to_tsv(catalog: &Catalog, costs: &CostTable, columns: &[C], ids: &[ResourceId], with_header: bool) -> String {
    let mut lines = Vec::with_capacity(ids.len() + 1);
    if with_header {
        lines.push(columns.iter().map(|c| heading(*c, catalog)).collect::<Vec<_>>().join("\t"));
    }
    for r in ids.iter().filter_map(|id| catalog.resources.get(*id)) {
        let field = |c: C| if let C::Field(id) = c { catalog.fields.get(id) } else { None };
        let cells = columns.iter().map(|c| match cell_value(catalog, costs, r, *c) {
            // Entre comillas, como Excel, para que los renglones de un texto largo se conserven.
            CellValue::Text(t) if (*c == C::Description || field(*c).is_some()) && t.contains(['\n', '\t']) => {
                format!("\"{}\"", t.replace("\r\n", "\n").replace('"', "\"\""))
            }
            // Con su signo, para que la hoja lo lea como porcentaje (M1.2.8, sección 4.3).
            CellValue::Number(n) if field(*c).is_some_and(|f| f.format == FieldFormat::Percent) => {
                format!("{}%", n.normalize())
            }
            CellValue::Text(t) => clean(&t),
            CellValue::Number(n) => n.normalize().to_string(),
            CellValue::Date(d) => d.format(DATE_FORMAT).to_string(),
            CellValue::None => String::new(),
        });
        lines.push(cells.collect::<Vec<_>>().join("\t"));
    }
    lines.join("\n")
}

/// La fecha como la escribe NEODAPUS o año-mes-día, que no se presta a confusión.
pub(crate) fn read_date(text: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").or_else(|_| parse_date(text))
}

/// El encabezado de una columna, con la moneda si es un costo o un campo de dinero.
pub fn heading(c: C, catalog: &Catalog) -> String {
    let set = &catalog.currencies;
    let code = match c {
        C::NationalCost => Some(&set.national),
        C::ForeignCost => set.foreign.as_ref(),
        C::BaseCost | C::FinalCost => Some(&set.project),
        _ => None,
    };
    code.map_or(c.name_in(catalog.fields.all()).into_owned(), |m| format!("{} {}", c.label(), m.code))
}

/// De dónde sale lo pegado y a dónde va.
#[derive(Clone, Debug, Default)]
pub struct Place<'a> {
    /// Las columnas de la vista, en su orden.
    pub visible: &'a [C],
    /// La última columna que se pulsó.
    pub clicked: Option<C>,
    /// Sin clave: los recursos a los que van los renglones, en orden.
    pub targets: Vec<ResourceId>,
    /// Con qué se copió, si es exactamente lo último que se copió en NEODAPUS.
    pub copied: Option<&'a Copied>,
}

/// A qué recursos van los renglones sin clave. Con uno elegido, desde él hacia abajo en el
/// orden de la lista (manual, pág. 60). Con varios, solo a los elegidos que se ven: lo que
/// sobre se rechaza en lugar de pasar a otros.
pub fn targets(view: &[ResourceId], selection: &BTreeSet<ResourceId>) -> Vec<ResourceId> {
    let chosen: Vec<ResourceId> = view.iter().copied().filter(|id| selection.contains(id)).collect();
    match chosen.as_slice() {
        [one] => view.iter().copied().skip_while(|id| id != one).collect(),
        _ => chosen,
    }
}

/// Lo último que se copió de una lista. Un texto sin encabezados no dice qué es cada
/// columna ni en qué moneda están los costos; esto sí.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copied {
    pub text: String,
    pub columns: Vec<C>,
    pub currencies: CurrencySet,
    /// Los campos personalizados del archivo de donde se copió: en otro, el mismo número es
    /// otro campo.
    pub fields: Vec<ResourceField>,
    pub with_header: bool,
}

impl Copied {
    /// `true` si ese texto es lo copiado; Windows cambia los saltos de renglón.
    fn is(&self, text: &str) -> bool {
        let lines = |t: &str| t.trim_end_matches(['\r', '\n']).replace("\r\n", "\n");
        lines(&self.text) == lines(text)
    }
}

/// La fecha de una celda con el mes en letra, para que «12/01/2026» no se preste a duda: en
/// NEODAPUS es día/mes/año.
pub fn date_in_words(text: &str) -> Option<String> {
    const MONTHS: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"];
    let d = read_date(text).ok()?;
    Some(format!("{} {} {}", d.day(), MONTHS[d.month0() as usize], d.year()))
}

/// Lo que el usuario ve y corrige antes de aplicar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setup {
    pub list: ResourceList,
    /// Todos los renglones, también los vacíos: un renglón vacío guarda su lugar.
    pub rows: Vec<(usize, Vec<String>)>,
    pub columns: Vec<Target>,
    /// Hay encabezados: en `head`, y ocupan `span` renglones. Lo de arriba son títulos.
    header: bool,
    head: usize,
    span: usize,
    /// Otro renglón de encabezados entre los datos: son dos tablas y no se pegan juntas.
    other: Option<usize>,
    start: Start,
    /// Lo que falta que el usuario responda.
    doubt: Option<Doubt>,
    /// Las columnas se propusieron por su orden, no por un encabezado.
    by_order: bool,
    /// Lo que se tomó por encabezado puede ser nada más el nombre de la lista: «PRECIOS EN USD».
    loose: bool,
    /// El usuario ya dijo que después del encabezado siguen los datos.
    settled: bool,
    /// Ya dijo que el renglón vacío bajo el encabezado guarda su lugar.
    gap_kept: bool,
    /// Los renglones que no parecen un recurso y ya se contestaron: `true` si se saltan.
    odd_answers: BTreeMap<usize, bool>,
    /// Naturaleza de los renglones que no la dicen; solo en «Todos». Nunca se supone.
    pub kind: Option<ResourceKind>,
    /// Subtipo de las altas que no lo traen.
    pub subkinds: BTreeMap<ResourceKind, ResourceSubkind>,
    /// Crear las familias que no existen.
    pub new_families: bool,
    /// Sin columna de clave: los recursos a los que van los renglones, en orden.
    pub targets: Vec<ResourceId>,
    visible: Vec<C>,
    clicked: Option<C>,
    copied: Option<Vec<Target>>,
    words: Words,
    /// El campo personalizado que puede ser una columna que se pregunta.
    offers: BTreeMap<usize, u64>,
    /// Cómo se lee cada valor que tiene dos lecturas, por columna y renglón: 0 o 1.
    choices: BTreeMap<(usize, usize), usize>,
    /// Columnas de las que ya se dijo que su «$» es la moneda del campo.
    signs: BTreeSet<usize>,
    /// Las columnas que el usuario ya revisó, cuando se propusieron por su orden.
    confirmed: Option<Vec<Target>>,
    /// Con qué destinos se contestó lo anterior: si uno cambia, su respuesta se borra.
    answered: Vec<Target>,
    /// Moneda que dice cada columna, por su encabezado o por la obra de donde se copió.
    sources: Vec<Option<String>>,
    /// Columnas que dicen la moneda de cada renglón, se usen o no.
    row_currency: Vec<usize>,
    /// La primera celda de cada renglón ya es la clave de un recurso.
    known: Vec<bool>,
    /// El renglón trae la clave de un recurso en su columna de claves.
    keyed: Vec<bool>,
    /// Columnas con claves que ya existen en la obra, diga lo que diga su título.
    codes: Vec<bool>,
    /// Columnas en las que al menos una celda es una clave de la obra.
    traces: Vec<bool>,
    /// Lo que conviene saber de las columnas propuestas.
    notes: Vec<String>,
    /// Columnas con datos que no caben en la vista desde la celda elegida.
    dropped: Vec<usize>,
    /// Columnas de importes que no dicen cuál costo son, o lo que lo pone en duda, con la
    /// frase con que se pregunta (D‑131, D‑132).
    unnamed: Vec<(usize, String)>,
    /// De las anteriores, las que van a un campo de dinero: no se pregunta cuál costo son.
    doubted: BTreeSet<usize>,
    /// Hay una columna de costos: la moneda dicha aparte puede hablar de ellos.
    priced: bool,
}

impl Setup {
    /// Propuesta para un texto. `None` si no trae nada.
    pub fn new(catalog: &Catalog, list: ResourceList, text: &str, place: Place<'_>) -> Option<Self> {
        let rows = split_rows(text);
        let head = rows.iter().position(|(_, r)| !is_blank(r))?;
        let exists = |code: &String| match list {
            ResourceList::Kind(k) => !code.is_empty() && !catalog.resources.with_code(k, code).is_empty(),
            ResourceList::All => {
                let any = |k| !catalog.resources.with_code(k, code).is_empty();
                !code.is_empty() && ResourceKind::ALL.into_iter().any(any)
            }
        };
        let known: Vec<bool> = rows.iter().map(|(_, r)| exists(&r[0])).collect();
        let width = rows.iter().map(|(_, r)| r.len()).max().unwrap_or(0);
        let codes = (0..width).map(|i| {
            let below = || rows[head + 1..].iter().filter_map(|(_, r)| r.get(i)).filter(|c| !c.is_empty());
            let n = below().filter(|c| exists(c)).count();
            n > 0 && n * 2 >= below().count()
        });
        let mut codes: Vec<bool> = codes.collect();
        // En un renglón solo, la clave está en él.
        let single = rows.len() == head + 1;
        for (i, c) in rows[head].1.iter().enumerate() {
            codes[i] |= single && exists(c);
        }
        // «1001.00» o «1,001»: la hoja le dio formato de número a la clave.
        let trace = |c: &String| {
            exists(c)
                || (is_number(c)
                    && c.replace(',', "")
                        .parse::<rust_decimal::Decimal>()
                        .is_ok_and(|n| exists(&n.normalize().to_string())))
        };
        let traces = (0..width).map(|i| rows.iter().filter_map(|(_, r)| r.get(i)).any(trace)).collect();
        let keyed = |r: &[String]| r.iter().zip(&codes).any(|(c, codes)| *codes && exists(c));
        let keyed: Vec<bool> = rows.iter().map(|(_, r)| keyed(r)).collect();
        let words = Words::new(catalog, list);
        let clicked = place.clicked.filter(|c| !place.targets.is_empty() && place.visible.contains(c));
        let copied = place.copied.filter(|c| c.is(text));
        let shape = match copied {
            Some(c) => Layout { head, span: 1, header: c.with_header, sure: true, other: None },
            None => layout(&rows, &words, clicked, &keyed),
        };
        let mut s = Self {
            list,
            rows,
            columns: Vec::new(),
            header: shape.header,
            head: shape.head,
            span: shape.span,
            other: shape.other,
            start: Start::Code,
            doubt: (!shape.sure).then_some(Doubt::Header),
            by_order: false,
            loose: false,
            settled: false,
            gap_kept: false,
            odd_answers: BTreeMap::new(),
            kind: None,
            subkinds: BTreeMap::new(),
            new_families: false,
            targets: place.targets,
            visible: place.visible.to_vec(),
            clicked,
            copied: copied.map(|c| c.columns.iter().map(|x| target_of(&words, c, *x)).collect()),
            words,
            offers: BTreeMap::new(),
            choices: BTreeMap::new(),
            signs: BTreeSet::new(),
            confirmed: None,
            answered: Vec::new(),
            sources: Vec::new(),
            row_currency: Vec::new(),
            known,
            keyed,
            codes,
            traces,
            notes: Vec::new(),
            dropped: Vec::new(),
            unnamed: Vec::new(),
            doubted: BTreeSet::new(),
            priced: false,
        };
        if let Some(from) = copied {
            // Sin encabezados, la moneda es la de la obra de donde se copió.
            let source = |c: &C| match c {
                C::NationalCost => Some(from.currencies.national.code.clone()),
                C::ForeignCost => from.currencies.foreign.as_ref().map(|f| f.code.clone()),
                C::Field(id) => {
                    let f = from.fields.iter().find(|f| f.id == *id && f.format == FieldFormat::Currency);
                    f.map(|f| f.currency.clone())
                }
                _ => None,
            };
            s.sources = from.columns.iter().map(source).collect();
        }
        s.propose(None);
        Some(s)
    }

    /// Propone las columnas con lo que ya se sabe. `start` es lo que eligió el usuario.
    fn propose(&mut self, start: Option<Start>) {
        self.notes.clear();
        self.dropped.clear();
        self.unnamed.clear();
        self.doubted.clear();
        self.offers.clear();
        let width = self.rows.iter().map(|(_, r)| r.len()).max().unwrap_or(0);
        let titles = titles(&self.rows, self.head, self.span, &self.words);
        let read: Vec<Option<Heading>> = titles.iter().map(|t| self.words.heading(t)).collect();
        if self.copied.is_none() {
            // Aunque el usuario diga que no es un encabezado, la moneda escrita ahí cuenta.
            self.sources = read
                .iter()
                .zip(&titles)
                .map(|(h, t)| {
                    if amount_with_currency(t) {
                        return None; // «US$ 45» es un importe, no el título de su columna
                    }
                    let own = h.as_ref().and_then(|h| h.currency.clone());
                    own.or_else(|| Some(mentioned(t, &self.words)).filter(|m| m.len() == 1)?.pop())
                })
                .collect();
        }
        let first = if self.header { self.head + self.span } else { 0 };
        self.row_currency = match self.copied {
            Some(_) => Vec::new(),
            None => {
                let named = if self.header { titles.as_slice() } else { &[] };
                currency_columns(&self.rows[first..], named, width, &self.words)
            }
        };
        self.priced = self.header && read.iter().flatten().any(Heading::is_cost);
        // Un título que no dice nada de las columnas: se salta y lo de abajo va sin encabezado.
        self.by_order = self.copied.is_none() && (!self.header || read.iter().all(Option::is_none));
        self.loose = self.copied.is_none() && read.iter().flatten().all(|h| h.vague);
        if self.by_order {
            self.without_heading(start, &titles);
        } else if self.header {
            self.with_heading(read, &titles);
        } else if let Some(columns) = &self.copied {
            // Copiado de una lista de NEODAPUS: cada columna es la que era.
            self.columns.clone_from(columns);
            self.columns.resize(width, Target::Ignore);
            if self.columns.contains(&Target::Unset) {
                let why = "Una columna es de un campo que aquí no existe igual: elija a cuál va, o no la use";
                self.notes.push(why.into());
            }
        }
        if self.copied.is_none() {
            self.doubt_currencies(&titles);
        }
        if self.header && self.head > self.top() {
            let (a, b) = (self.rows[self.top()].0, self.rows[self.head].0);
            let what = if b - a == 1 {
                format!("El renglón {a} está")
            } else {
                format!("Los renglones {a} a {} están", b - 1)
            };
            self.notes
                .push(format!("{what} arriba de los encabezados y no se pega{}", if b - a == 1 { "" } else { "n" }));
        }
        if self.doubt.is_none() && self.header && self.copied.is_none() && self.by_position() {
            // Sin clave, un renglón de más recorrería todos los importes.
            // Un vacío justo debajo puede ser una separación: tampoco se supone.
            let gap = !self.gap_kept && self.rows.get(first).is_some_and(|(_, r)| is_blank(r));
            let next = self.second().is_some_and(|i| stray_title(&self.rows, i, self.keyed[i]));
            if !self.settled && (gap || next) {
                self.doubt = Some(Doubt::Second);
            }
        }
    }

    /// Las columnas por su encabezado.
    fn with_heading(&mut self, read: Vec<Option<Heading>>, titles: &[String]) {
        let priced = read.iter().flatten().any(|h| h.target.part().is_some() || (h.ask.is_some() && !h.vague));
        let exact = read.iter().zip(titles).any(|(h, t)| {
            h.as_ref().is_some_and(|h| h.target == Target::Cell(CellField::Code)) && words_of(t) != ["id"]
        });
        let coded = read.iter().flatten().any(|h| h.target == Target::Cell(CellField::Code));
        self.columns.clear();
        for (i, h) in read.into_iter().enumerate() {
            let title = titles[i].split_whitespace().collect::<Vec<_>>().join(" ");
            let data = self.body().iter().any(|(_, r)| r.get(i).is_some_and(|c| !c.is_empty()));
            if self.row_currency.contains(&i) {
                self.columns.push(Target::Currency);
                continue;
            }
            // «ID» puede ser la clave o el número del renglón: 1, 2, 3 darían de alta recursos.
            let id = words_of(&title) == ["id"];
            if id && !self.codes[i] {
                if exact {
                    self.notes.push(format!("«{title}» no se usa: la clave viene en otra columna"));
                } else {
                    self.notes.push(format!("«{title}» no trae claves de la obra: diga si es la clave o no se usa"));
                }
                self.columns.push(if exact { Target::Ignore } else { Target::Unset });
                continue;
            }
            let Some(h) = h else {
                let name = if title.is_empty() { format!("La columna {}", i + 1) } else { format!("«{title}»") };
                if !coded && self.codes[i] {
                    // Sin clave los importes irían por posición; con ella, a su recurso.
                    self.notes.push(format!("{name} trae claves de la obra: diga si es la clave"));
                    self.columns.push(Target::Unset);
                    continue;
                }
                if data && is_supplier_heading(&title) {
                    self.notes.push(format!("{name} no se usa: pegar no cambia el proveedor"));
                } else if data {
                    self.notes.push(format!("{name} no se reconoce y no se usa"));
                }
                self.columns.push(Target::Ignore);
                continue;
            };
            // «Precio anterior» o «Importe» junto a «Precio» no estorban: no se usan y se dice.
            let aside = h.target == Target::Unset
                && h.own.is_none()
                && h.currency.is_none()
                && priced
                && (h.vague || h.ask.is_none());
            if let Some(f) = h.own {
                self.offers.insert(i, f);
            }
            if let Some(ask) = h.ask.filter(|_| data && !aside) {
                self.unnamed.push((i, format!("«{title}» {ask}")));
                self.columns.push(Target::Unset);
                continue;
            }
            if aside {
                self.notes.push(format!("«{title}» no se usa"));
            } else {
                self.notes.extend(h.note);
            }
            self.columns.push(if aside { Target::Ignore } else { h.target });
        }
    }

    /// Las columnas de una tabla sin encabezado, por la celda elegida o por la clave.
    fn without_heading(&mut self, start: Option<Start>, titles: &[String]) {
        let first = self.skipped();
        let order = Order {
            list: self.list,
            rows: &self.rows[first..],
            width: titles.len(),
            visible: &self.visible,
            clicked: self.clicked,
            known: &self.known[first..],
            codes: &self.codes,
            traces: &self.traces,
            currency: &self.row_currency,
        };
        let (guess, sure) = order.guess();
        let begin = start.unwrap_or(guess);
        let (mut columns, asked) = order.propose(begin);
        let mut notes = Vec::new();
        for (i, t) in columns.iter_mut().enumerate().filter(|_| self.header) {
            // El título que no se entendió está sobre los importes: puede decir qué son.
            let title = titles.get(i).filter(|c| !c.is_empty());
            if let Some(title) = title.filter(|_| t.part().is_some()) {
                self.unnamed.push((i, format!("«{title}» no dice qué costo es")));
                *t = Target::Unset;
            }
        }
        for t in columns.iter_mut() {
            if let Some(f) = self.words.field_of(*t).filter(|f| f.kind == ResourceFieldKind::Formula) {
                notes.push(format!("La columna de «{}» no se usa: ese campo se calcula", f.name));
                *t = Target::Ignore;
            }
        }
        if begin == Start::Clicked {
            self.dropped = order.overflow();
            if !self.dropped.is_empty() {
                let from = self.clicked.map_or("", C::label);
                let what = if self.dropped.len() == 1 {
                    "la última columna no cabe"
                } else {
                    "las últimas columnas no caben"
                };
                notes.push(format!("Lo pegado es más ancho que la vista a partir de «{from}»: {what} y no se usa"));
            }
        }
        for i in &asked {
            let why = "trae números y sin encabezado no se sabe qué son";
            self.unnamed.push((*i, format!("La columna {} {why}", i + 1)));
        }
        if !asked.is_empty() {
            notes.push("Si copia con encabezados, esta pregunta no hace falta".into());
        }
        // Empezando en la clave, lo que cae en el proveedor tampoco se usa, y se dice.
        let supplier = |c: C| self.visible.iter().position(|v| *v == c);
        if let (Start::Code, Some(code), Some(own)) = (begin, supplier(C::Code), supplier(C::Supplier))
            && let Some(i) = own.checked_sub(code)
            && columns.get(i) == Some(&Target::Ignore)
            && order.rows.iter().any(|(_, r)| r.get(i).is_some_and(|c| !c.is_empty()))
        {
            notes.push("La columna «Proveedor» no se usa: pegar no cambia el proveedor".into());
        }
        let at = self.clicked.and_then(|c| self.visible.iter().position(|v| *v == c));
        for (i, t) in columns.iter().enumerate() {
            let data = order.rows.iter().any(|(_, r)| r.get(i).is_some_and(|c| !c.is_empty()));
            if begin == Start::Clicked
                && *t == Target::Ignore
                && data
                && let Some(c) = at.and_then(|at| self.visible.get(at + i))
            {
                notes.push(format!("«{}» no se captura aquí: esa columna no se usa", c.label()));
            }
        }
        let known = |i: usize| self.unnamed.iter().any(|(k, _)| *k == i);
        if columns.iter().enumerate().any(|(i, t)| *t == Target::Unset && !known(i)) {
            notes.push(
                "Lo pegado no corresponde a las columnas de esta vista: péguelo con encabezados o diga qué es cada \
                 columna"
                    .into(),
            );
        }
        for (i, _) in columns.iter().enumerate().filter(|(i, t)| **t == Target::Unset && self.traces[*i]) {
            notes.push(format!("La columna {} trae claves de la obra: diga si es la clave o no se usa", i + 1));
        }
        if columns.contains(&Target::Cell(CellField::Foreign))
            && let Some(f) = &self.words.foreign
        {
            notes.push(format!("Sin encabezados no se sabe la moneda: el costo extranjero se toma en {}", f.code));
        }
        (self.columns, self.start) = (columns, begin);
        self.notes = notes;
        if self.doubt != Some(Doubt::Header) {
            self.doubt = (start.is_none() && !sure).then_some(Doubt::Start);
        }
    }

    /// Un costo ya reconocido, o un campo de dinero, se pregunta si algo más de lo pegado nombra
    /// otra moneda: un título, un importe escrito «US$ 45» o la columna «Moneda» (D‑132, D‑190).
    fn doubt_currencies(&mut self, titles: &[String]) {
        let body = self.skipped();
        let head = if self.by_order { body } else { self.head };
        let text = |t: &Target| matches!(t, Target::Cell(f) if t.part().is_none() && !matches!(f, CellField::Date | CellField::PriceDate));
        let text: Vec<bool> = self.columns.iter().map(text).collect();
        // Los importes de un campo de dinero se revisan con la moneda del campo.
        let money = |t: &Target| self.words.field_of(*t).is_some_and(|f| f.format == FieldFormat::Currency);
        let own = self.columns.iter().enumerate().filter(|(_, t)| money(t)).map(|(i, _)| i);
        let apart: Vec<usize> = self.row_currency.iter().copied().chain(own).collect();
        let mut found = signals(&self.rows, head, body, &apart, &text, &self.words);
        // Un título que no es de un costo también puede decirla: «Notas (precios en USD)».
        let priced = |k: usize| self.words.heading(&titles[k]).is_some_and(|h| h.is_cost());
        // «Flete (USD)» dice la moneda de su campo, no la de los costos.
        let own = |k: usize| {
            let t = self.words.heading(&titles[k]).map(|h| h.target);
            t.and_then(|t| self.words.field_of(t)).is_some_and(|f| f.format == FieldFormat::Currency)
        };
        let other = |k: usize| !priced(k) && !own(k) && !is_currency_heading(&titles[k]);
        for (_, t) in titles.iter().enumerate().filter(|(k, _)| !self.by_order && other(*k)) {
            for currency in mentioned(t, &self.words) {
                found.push(Signal { currency, place: format!("el encabezado dice «{t}»"), column: None });
            }
        }
        // Al preguntar qué costo es, se dice la otra moneda que nombra lo pegado (R‑07).
        let national = self.words.national.code.clone();
        for (i, why) in &mut self.unnamed {
            let of = |s: &&Signal| s.column.is_none_or(|c| c == *i);
            let foreign = |s: &&Signal| !s.currency.trim().eq_ignore_ascii_case(national.trim());
            let by_row = self.rows[body..].iter().find_map(|(line, r)| {
                let said = self.row_currency.iter().filter_map(|k| r.get(*k)).find(|c| {
                    only_currency(c, &self.words).is_some_and(|c| !c.trim().eq_ignore_ascii_case(national.trim()))
                });
                said.map(|c| format!("el renglón {line} dice «{c}» en su moneda"))
            });
            if let Some(place) = found.iter().filter(of).find(foreign).map(|s| s.place.clone()).or(by_row) {
                *why += &format!("; {place}");
            }
        }
        for i in 0..self.columns.len() {
            let Some(own) = self.currency_at(i, self.columns[i]) else { continue };
            let other = |code: &str| !code.trim().eq_ignore_ascii_case(own.trim());
            let declared = |code: &str| {
                let of = |(k, s): (usize, &Option<String>)| {
                    k != i && s.as_deref() == Some(code) && !self.by_order && priced(k)
                };
                self.sources.iter().enumerate().any(of)
            };
            let sign = found.iter().find(|s: &&Signal| {
                other(&s.currency) && s.column.is_none_or(|c| c == i) && (s.column.is_some() || !declared(&s.currency))
            });
            let row = self.rows[body..].iter().find_map(|(line, r)| {
                let amount = r.get(i).is_some_and(|c| !c.is_empty());
                let said = self
                    .row_currency
                    .iter()
                    .filter_map(|k| r.get(*k))
                    .find(|c| !c.is_empty() && only_currency(c, &self.words).is_none_or(|code| other(&code)));
                said.filter(|_| amount).map(|c| format!("el renglón {line} dice «{c}» en su moneda"))
            });
            let Some(why) = row.or_else(|| sign.map(|s| s.place.clone())) else { continue };
            let title = titles.get(i).filter(|t| !self.by_order && !t.is_empty());
            let name = title.map_or_else(
                || format!("En la columna {}, «{}»", i + 1, self.words.label(self.columns[i])),
                |t| format!("En «{t}»"),
            );
            if let Target::Cell(CellField::Field(f)) = self.columns[i] {
                self.offers.insert(i, f);
                self.doubted.insert(i);
            }
            self.unnamed.push((i, format!("{name} hay duda: {why}")));
            self.columns[i] = Target::Unset;
        }
        self.unnamed.sort();
    }

    /// La moneda en que entran los importes de una columna, si algo de la hoja la puede
    /// contradecir: la de su costo o la de su campo. No la de un campo cuyo título ya dice la
    /// suya junto a los costos, «Flete (USD)»: lo demás que diga la hoja habla de ellos.
    fn currency_at(&self, column: usize, t: Target) -> Option<String> {
        if let Some(part) = t.part() {
            return self.code_of(part);
        }
        let f = self.words.field_of(t).filter(|f| f.format == FieldFormat::Currency)?;
        let own = |code: &String| code.trim().eq_ignore_ascii_case(f.currency.trim());
        let apart = self.sources.get(column).is_some_and(|s| s.as_ref().is_some_and(own));
        (!(apart && (self.priced || self.copied.is_some()))).then(|| f.currency.clone())
    }

    /// Si lo que se pregunta de una columna es de su campo de dinero y no de un costo.
    pub fn asks_field(&self, column: usize) -> bool {
        self.doubted.contains(&column)
    }

    fn code_of(&self, part: CostPart) -> Option<String> {
        match part {
            CostPart::National => Some(self.words.national.code.clone()),
            CostPart::Foreign => self.words.foreign.as_ref().map(|c| c.code.clone()),
        }
    }

    /// El primer renglón con algo escrito.
    fn top(&self) -> usize {
        self.rows.iter().position(|(_, r)| !is_blank(r)).unwrap_or(0)
    }

    /// El renglón que puede ser de encabezados.
    pub fn heading_line(&self) -> usize {
        self.rows.get(self.head).map_or(1, |(n, _)| *n)
    }

    /// El renglón que se pregunta después del encabezado: el que sigue, o el primero con algo
    /// escrito si ya se dijo que el vacío guarda su lugar.
    fn second(&self) -> Option<usize> {
        let first = self.head + self.span;
        (first..self.rows.len()).find(|i| !self.gap_kept || !is_blank(&self.rows[*i].1))
    }

    /// El número de ese renglón y lo que dice.
    pub fn second_line(&self) -> Option<(usize, String)> {
        let (n, r) = &self.rows[self.second()?];
        Some((*n, r.iter().filter(|c| !c.is_empty()).cloned().collect::<Vec<_>>().join(" · ")))
    }

    /// El usuario dice si ese renglón todavía es del encabezado o ya es un dato.
    pub fn set_second(&mut self, heading: bool) {
        self.doubt = None;
        if !heading && self.second().is_some_and(|i| is_blank(&self.rows[i].1)) {
            self.gap_kept = true;
            return self.propose(None);
        }
        self.settled = !heading;
        if let Some(i) = self.second().filter(|_| heading) {
            self.span = i - self.head + 1;
        }
        self.propose(None);
    }

    pub fn header(&self) -> bool {
        self.header
    }

    /// El usuario dice si el primer renglón trae encabezados. Se vuelven a proponer las
    /// columnas: las de un encabezado no sirven sin él.
    pub fn set_header(&mut self, header: bool) {
        (self.header, self.doubt, self.settled) = (header, None, false);
        self.gap_kept = false;
        self.odd_answers.clear();
        if self.copied.take().is_some() {
            self.sources.clear();
        }
        self.propose(None);
    }

    /// Dónde empieza una tabla sin encabezados. Solo hay de dónde elegir si trae varias
    /// columnas y hay una celda elegida.
    pub fn start(&self) -> Option<Start> {
        let choice = self.by_order
            && self.copied.is_none()
            && self.columns.len() > 1
            && self.clicked.is_some_and(|c| c != C::Code);
        choice.then_some(self.start)
    }

    pub fn set_start(&mut self, start: Start) {
        self.doubt = None;
        self.propose(Some(start));
    }

    /// Lo que falta que el usuario responda.
    pub fn doubt(&self) -> Option<Doubt> {
        self.doubt
    }

    /// La columna que se pulsó.
    pub fn clicked(&self) -> Option<C> {
        self.clicked
    }

    pub fn currencies(&self) -> &CurrencySet {
        &self.words
    }

    pub fn words(&self) -> &Words {
        &self.words
    }

    /// El campo personalizado que se ofrece en la pregunta de una columna.
    pub fn offer(&self, column: usize) -> Option<Target> {
        self.offers.get(&column).map(|id| Target::Cell(CellField::Field(*id)))
    }

    /// Borra lo contestado de las columnas a las que se les cambió el destino.
    pub fn forget_answers(&mut self) {
        if self.answered == self.columns {
            return;
        }
        let was = std::mem::replace(&mut self.answered, self.columns.clone());
        let same = |i: usize| was.get(i) == self.columns.get(i);
        self.choices.retain(|(column, _), _| same(*column));
        self.signs.retain(|column| same(*column));
    }

    /// Cómo se lee un valor que se puede leer de dos maneras.
    pub fn set_choice(&mut self, column: usize, line: usize, reading: usize) {
        self.choices.insert((column, line), reading);
    }

    /// Las columnas cuyo «$» no dice qué moneda es: ni el valor ni su encabezado la nombran.
    pub fn bare_signs(&self) -> Vec<(usize, &ResourceField, bool)> {
        let mut out = Vec::new();
        for (i, t) in self.columns.iter().enumerate() {
            let Some(f) = self.words.field_of(*t).filter(|f| f.format == FieldFormat::Currency) else { continue };
            let own = |code: &String| code.trim().eq_ignore_ascii_case(f.currency.trim());
            let stated = self.header && self.sources.get(i).is_some_and(|s| s.as_ref().is_some_and(own));
            let bare = |c: &str| {
                c.contains('$') && matches!(read_pasted(f, &self.words, c), CellReading::Value { bare_sign: true, .. })
            };
            if !stated && self.copied.is_none() && self.used_cells(i).any(|(_, c)| bare(c)) {
                out.push((i, f, self.signs.contains(&i)));
            }
        }
        out
    }

    pub fn accept_sign(&mut self, column: usize, yes: bool) {
        if yes {
            self.signs.insert(column);
        } else {
            self.signs.remove(&column);
        }
    }

    /// Si hay que revisar los destinos: sin encabezado, el orden de la vista solo sugiere
    /// (M1.2.8, sección 4.7, regla 3). `Some(true)` si ya se revisaron.
    pub fn order_review(&self) -> Option<bool> {
        let fields = self.columns.iter().any(|t| self.words.field_of(*t).is_some());
        (self.by_order && fields).then(|| self.confirmed.as_ref() == Some(&self.columns))
    }

    pub fn review_order(&mut self, done: bool) {
        self.confirmed = done.then(|| self.columns.clone());
    }

    /// Las celdas con algo escrito de una columna, con su renglón, sin los que se saltan.
    fn used_cells(&self, column: usize) -> impl Iterator<Item = (usize, &str)> {
        let skips = self.skips();
        let body = self.body().iter().enumerate().filter(move |(i, _)| !skips.contains(i));
        body.filter_map(move |(_, (line, r))| Some((*line, r.get(column)?.trim()))).filter(|(_, c)| !c.is_empty())
    }

    /// Un número escrito con la configuración de otra región detiene su columna completa.
    fn foreign_number(&self) -> Option<(&ResourceField, usize, &str)> {
        let numbers = self.columns.iter().enumerate().filter_map(|(i, t)| {
            self.words.field_of(*t).filter(|f| f.kind == ResourceFieldKind::Number).map(|f| (i, f))
        });
        numbers
            .into_iter()
            .find_map(|(i, f)| self.used_cells(i).find(|(_, c)| is_foreign_number(c)).map(|(line, c)| (f, line, c)))
    }

    /// Avisos de las fechas: si una columna mezcla día/mes y mes/día.
    pub fn date_notes(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (i, t) in self.columns.iter().enumerate() {
            let Some(f) = self.words.field_of(*t).filter(|f| f.kind == ResourceFieldKind::Date) else { continue };
            let (mut day, mut month) = (false, false);
            for (_, c) in self.used_cells(i) {
                let mut parts = c.splitn(3, '/').filter_map(|p| p.trim().parse::<u32>().ok());
                match (parts.next(), parts.next()) {
                    (Some(a), Some(b)) if a > 12 && b <= 12 => day = true,
                    (Some(a), Some(b)) if a <= 12 && b > 12 => month = true,
                    _ => {}
                }
            }
            if day && month {
                out.push(format!("En «{}» unas fechas vienen en día/mes y otras en mes/día: revíselas", f.name));
            }
        }
        out
    }

    /// Los importes de los que falta decir qué costo son: la columna, por qué se pregunta y lo
    /// que se eligió.
    pub fn unnamed(&self) -> Vec<(usize, String, Option<CostPart>)> {
        self.unnamed.iter().map(|(i, why)| (*i, why.clone(), self.columns[*i].part())).collect()
    }

    /// El usuario dice en qué costo, y por lo tanto en qué moneda, está una columna.
    pub fn set_currency(&mut self, column: usize, part: CostPart) {
        self.columns[column] = Target::of_part(part);
    }

    /// Lo que conviene saber de las columnas. Lo de una columna que el usuario ya cambió
    /// sigue siendo cierto de lo pegado.
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// Renglones que no son datos: los del encabezado y lo que tenga arriba.
    pub fn skipped(&self) -> usize {
        if self.header { self.head + self.span } else { 0 }
    }

    /// Los renglones de datos.
    pub fn body(&self) -> &[(usize, Vec<String>)] {
        self.rows.get(self.skipped()..).unwrap_or_default()
    }

    /// `true` si los renglones van a los recursos elegidos, porque no traen clave.
    pub fn by_position(&self) -> bool {
        !self.columns.contains(&Target::Cell(CellField::Code))
    }

    /// Los renglones de datos que no parecen un recurso, por su lugar en [`Self::body`]. Con
    /// clave no importan: se rechazan sin mover a los demás.
    fn odd(&self) -> Vec<usize> {
        if !self.by_position() || self.copied.is_some() {
            return Vec::new();
        }
        let filled = |i: &usize| self.body().iter().any(|(_, r)| r.get(*i).is_some_and(|c| !c.is_empty()));
        let unit = self.columns.iter().position(|t| *t == Target::Cell(CellField::Unit));
        odd_rows(self.body(), &(0..self.columns.len()).filter(filled).collect::<Vec<_>>(), unit)
    }

    /// Lo que se pregunta de esos renglones: su número y lo que dicen. Lo segundo es la respuesta
    /// si todos tienen la misma.
    pub fn odd_lines(&self) -> (Vec<(usize, String)>, Option<bool>) {
        let text = |i: usize| {
            let (n, r) = &self.body()[i];
            (*n, r.iter().filter(|c| !c.is_empty()).cloned().collect::<Vec<_>>().join(" · "))
        };
        let lines: Vec<(usize, String)> = self.odd().into_iter().map(text).collect();
        let first = lines.first().and_then(|(n, _)| self.odd_answer(*n));
        let same = lines.iter().all(|(n, _)| self.odd_answer(*n) == first);
        (lines, first.filter(|_| same))
    }

    /// Lo que se contestó de un renglón, por su número: `true` si se salta.
    pub fn odd_answer(&self, line: usize) -> Option<bool> {
        self.odd_answers.get(&line).copied()
    }

    /// El usuario dice si ese renglón se salta o es un dato que guarda su lugar (R‑11).
    pub fn set_skip_line(&mut self, line: usize, skip: bool) {
        self.odd_answers.insert(line, skip);
    }

    /// La misma respuesta para todos.
    pub fn set_skip_odd(&mut self, skip: bool) {
        for (line, _) in self.odd_lines().0 {
            self.set_skip_line(line, skip);
        }
    }

    /// Los renglones que se saltan, por su lugar en [`Self::body`].
    fn skips(&self) -> Vec<usize> {
        self.odd().into_iter().filter(|i| self.odd_answer(self.body()[*i].0) == Some(true)).collect()
    }

    /// Lo que impide usar esas columnas.
    pub fn check(&self) -> Result<(), String> {
        match self.doubt {
            Some(Doubt::Header) => {
                let line = self.heading_line();
                return Err(format!("El renglón {line} puede ser un título o un dato: dígalo arriba para seguir."));
            }
            Some(Doubt::Start) => {
                return Err(
                    "La primera columna puede ser la clave o el dato que eligió: dígalo arriba para seguir.".into()
                );
            }
            Some(Doubt::Second) => {
                let line = self.second_line().map_or(0, |(n, _)| n);
                return Err(format!(
                    "El renglón {line} puede ser del encabezado o un dato: dígalo arriba para seguir."
                ));
            }
            None => {}
        }
        if let Some(i) = self.other {
            return Err(format!(
                "El renglón {} parece otro encabezado: son dos tablas. Pegue cada una por separado.",
                self.rows[i].0
            ));
        }
        if let Some((i, why)) = self.unnamed.iter().find(|(i, _)| self.columns[*i] == Target::Unset) {
            let ask = if self.asks_field(*i) { "Diga arriba si es ese campo" } else { "Elija arriba qué costo es" };
            return Err(format!("{why}. {ask} para seguir."));
        }
        if self.columns.contains(&Target::Unset) {
            return Err("Falta decir qué es una columna: elíjalo en su título, o «(no usar)».".into());
        }
        if let Some((f, line, text)) = self.foreign_number() {
            return Err(format!(
                "En «{}», el renglón {line} dice «{text}», escrito como en otra región: los demás también podrían \
                 leerse mal. Corrija la columna en Excel o déjela en «(no usar)».",
                f.name
            ));
        }
        if let Some((_, f, _)) = self.bare_signs().into_iter().find(|(.., said)| !said) {
            return Err(format!("El «$» de «{}» no dice qué moneda es: confírmelo arriba.", f.name));
        }
        if self.order_review() == Some(false) {
            return Err("Sin encabezados, el orden solo sugiere a dónde va cada columna: revíselo y confírmelo \
                        arriba."
                .into());
        }
        let mut seen = HashSet::new();
        for t in self.columns.iter().filter(|t| **t != Target::Ignore) {
            if !seen.insert(*t) {
                return Err(format!("Dos columnas son «{}»: deje una.", self.words.label(*t)));
            }
        }
        for (t, source) in self.columns.iter().zip(&self.sources) {
            let Some(from) = source else { continue };
            if let Some(f) = self.words.field_of(*t).filter(|f| f.format == FieldFormat::Currency)
                && !f.currency.trim().eq_ignore_ascii_case(from.trim())
            {
                return Err(format!(
                    "Hay importes en {from} y el campo «{}» es en {}: convierta los importes en la hoja o no use esa columna.",
                    f.name, f.currency
                ));
            }
            let Some(part) = t.part() else { continue };
            let own = match part {
                CostPart::National => Some(&self.words.national),
                CostPart::Foreign => self.words.foreign.as_ref(),
            };
            if own.is_none_or(|c| !c.code.trim().eq_ignore_ascii_case(from.trim())) {
                let own = own.map_or("ninguna moneda".into(), |c| c.code.clone());
                return Err(format!(
                    "Hay importes en {from} y «{}» es en {own}: convierta los importes en la hoja o no use esa columna.",
                    t.label()
                ));
            }
        }
        if !seen.iter().any(|t| t.is_data()) {
            return Err(
                match self.clicked.filter(|c| self.by_order && Target::of_column(self.list, *c) == Target::Ignore) {
                    Some(c) => format!("«{}» no se captura en la lista. Elija la celda de otra columna.", c.label()),
                    None => "Diga qué dato es al menos una columna.".into(),
                },
            );
        }
        if self.by_position() && self.targets.is_empty() {
            return Err("Sin la clave se actualiza desde el recurso elegido hacia abajo, y no hay ninguno. \
                        Diga cuál columna es la clave, o cancele y elija un recurso."
                .into());
        }
        if let Some((line, text)) = self.odd_lines().0.iter().find(|(n, _)| self.odd_answer(*n).is_none()) {
            return Err(format!(
                "El renglón {line}, «{text}», parece un total, un grupo o una nota: diga arriba si se salta."
            ));
        }
        Ok(())
    }
}

/// Qué le pasa a un renglón.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Create,
    /// Los datos que cambian.
    Update(Vec<Cow<'static, str>>),
    Same,
    /// No trae nada que pegar; guarda su lugar.
    Blank,
    /// Un total, un grupo o una nota: no es de ningún recurso.
    Skip,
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
    /// A qué recurso va: clave y descripción.
    pub target: String,
    pub outcome: Outcome,
    /// Cada cambio con lo que había y lo que queda: «Costo nacional: de 100 MXN a 10 MXN».
    pub detail: Vec<String>,
    /// Lo que conviene saber y no lo impide.
    pub notes: Vec<String>,
    /// Pierde su costo porque su unidad pasa a ser porcentual (H‑12).
    pub loses_cost: bool,
    /// Su clave pudo cambiarla Excel: lo que se avisa, que también está en `notes` (RN‑07f).
    pub odd_code: Option<String>,
}

/// Vista previa completa: lo que se ve es lo que se aplica.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub rows: Vec<PlanRow>,
    pub command: Option<Command>,
    /// Familias que no existen en la obra y pide algún renglón que sí entra.
    pub missing: Vec<String>,
    /// Naturalezas con altas a las que les falta el subtipo.
    pub needs_subkind: BTreeSet<ResourceKind>,
    /// Hay renglones sin naturaleza.
    pub needs_kind: bool,
    /// Los valores que se pueden leer de dos maneras, con lo que se contestó.
    pub choices: Vec<CellChoice>,
}

/// Una fecha o un porcentaje que se puede leer de dos maneras: no se adivina (M1.2.8,
/// secciones 4.3 y 4.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellChoice {
    pub line: usize,
    pub column: usize,
    /// Lo que llegó.
    pub text: String,
    pub about: Ambiguity,
    /// Las dos lecturas, como se ven.
    pub options: [String; 2],
    pub answer: Option<usize>,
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
    pub fn blank(&self) -> usize {
        self.count(|o| *o == Outcome::Blank)
    }
    pub fn skipped(&self) -> usize {
        self.count(|o| *o == Outcome::Skip)
    }
    pub fn rejected(&self) -> usize {
        self.count(|o| matches!(o, Outcome::Reject(_)))
    }
    /// Cuántos valores faltan de elegir: mientras haya uno no se pega nada.
    pub fn pending(&self) -> usize {
        self.choices.iter().filter(|c| c.answer.is_none()).count()
    }
    /// Los avisos de las claves que Excel pudo cambiar, con su renglón.
    pub fn odd_codes(&self) -> Vec<String> {
        let one = |r: &PlanRow| Some(format!("Renglón {}: {}", r.line, r.odd_code.as_ref()?));
        self.rows.iter().filter(|r| !matches!(r.outcome, Outcome::Reject(_))).filter_map(one).collect()
    }
    /// Cuántos pierden su costo al volverse porcentuales.
    pub fn losing_cost(&self) -> usize {
        self.rows.iter().filter(|r| r.loses_cost).count()
    }
}

pub fn kind_from_text(text: &str) -> Option<ResourceKind> {
    let t = fold(text.trim());
    ResourceKind::ALL.into_iter().find(|k| [k.label(), k.catalog_label(), k.key()].iter().any(|x| fold(x) == t))
}

pub(crate) fn subkind_from_text(kind: ResourceKind, text: &str) -> Option<ResourceSubkind> {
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

type FamilyName = (String, String);

/// Arma la vista previa. No cambia la obra.
pub fn plan(catalog: &Catalog, s: &Setup, now: DateTime<Utc>, today: NaiveDate) -> Plan {
    if s.check().is_err() {
        return Plan::default();
    }
    // Qué familia que no existe pide cada renglón.
    let slots = slots(s);
    let ask = |(slot, (_, cells)): (&Option<usize>, &(usize, Vec<String>))| asked_family(catalog, s, (*slot)?, cells);
    let asked: Vec<Option<FamilyName>> = slots.iter().zip(s.body()).map(ask).collect();
    let key = |(f, sub): &FamilyName| (norm_v1(f), norm_v1(sub));
    let mut names: BTreeMap<FamilyName, FamilyName> = BTreeMap::new();
    for n in asked.iter().flatten() {
        names.entry(key(n)).or_insert_with(|| n.clone());
    }
    let mut out = attempt(catalog, s, &names, now, today);
    // La que solo pedía un renglón que no entra no se ofrece ni se crea.
    let used: BTreeSet<FamilyName> = asked
        .iter()
        .zip(&out.rows)
        .filter(|(_, r)| !matches!(r.outcome, Outcome::Reject(_) | Outcome::Blank | Outcome::Skip))
        .filter_map(|(n, _)| n.as_ref().map(key))
        .collect();
    if names.len() != used.len() {
        names.retain(|k, _| used.contains(k));
        if s.new_families {
            out = attempt(catalog, s, &names, now, today);
        }
    }
    let label = |(f, sub): &FamilyName| if sub.is_empty() { f.clone() } else { format!("{f} › {sub}") };
    out.missing = names.values().map(label).collect();
    out
}

/// El lugar de cada renglón entre los recursos; `None` si se salta.
fn slots(s: &Setup) -> Vec<Option<usize>> {
    let skips = s.skips();
    let mut next = 0..;
    (0..s.body().len()).map(|i| if skips.contains(&i) { None } else { next.next() }).collect()
}

fn asked_family(catalog: &Catalog, s: &Setup, index: usize, cells: &[String]) -> Option<FamilyName> {
    let get = |f| cell(s, cells, Target::Cell(f)).unwrap_or("");
    let (family, sub) = (get(CellField::Family), get(CellField::Subfamily));
    if family.trim().is_empty() && sub.trim().is_empty() {
        return None;
    }
    let id = if s.by_position() {
        s.targets.get(index).copied()
    } else {
        row_kind(s, cells).ok().flatten().and_then(|kind| find(catalog, s, kind, cells))
    };
    let current = id.and_then(|id| catalog.resources.get(id)).and_then(|r| r.family);
    missing_family(catalog, current, family, sub)
}

/// La vista previa si se crean esas familias. Se crean en una copia, y así los renglones ya
/// las encuentran con el identificador que tendrán en la obra.
fn attempt(
    catalog: &Catalog,
    s: &Setup,
    families: &BTreeMap<FamilyName, FamilyName>,
    now: DateTime<Utc>,
    today: NaiveDate,
) -> Plan {
    let mut out = Plan::default();
    let mut commands = Vec::new();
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
    let c = with_families.as_ref().unwrap_or(catalog);
    let mut seen: BTreeMap<(ResourceKind, String), usize> = BTreeMap::new();
    let hints = if s.by_position() { CodeHints::default() } else { CodeHints::of(catalog) };
    for (slot, (line, cells)) in slots(s).into_iter().zip(s.body()) {
        let mut row = PlanRow {
            line: *line,
            kind: None,
            id: None,
            label: cell(s, cells, Target::Cell(CellField::Code)).unwrap_or("").to_string(),
            target: String::new(),
            outcome: Outcome::Same,
            detail: Vec::new(),
            notes: Vec::new(),
            loses_cost: false,
            odd_code: None,
        };
        let Some(i) = slot else {
            row.outcome = Outcome::Skip;
            out.rows.push(row);
            continue;
        };
        // Solo la descripción lleva varios renglones; en lo demás son un espacio.
        let cells: Vec<String> = s.columns.iter().zip(cells).map(|(t, x)| one_line(*t, x)).collect();
        let read = match excel_error(s, &cells) {
            // Antes de leer nada: el renglón no entra ni a medias (RN‑07g).
            Some(why) => Err(why),
            None => read_row(c, s, &cells, i, &mut row, &seen, &mut out, now, today),
        };
        match read {
            Ok(cmd) => {
                // La clave se aparta solo si el renglón entra: uno con errores no deja
                // fuera al que sí viene bien (D‑127).
                if !s.by_position()
                    && row.outcome != Outcome::Blank
                    && let Some(kind) = row.kind
                {
                    seen.insert((kind, norm_v1(&row.label)), row.line);
                    row.odd_code = hints.notice(kind, &row.label);
                    row.notes.splice(0..0, row.odd_code.clone());
                }
                commands.extend(cmd);
            }
            Err(why) => {
                (row.outcome, row.loses_cost) = (Outcome::Reject(why), false);
                row.detail.clear();
                row.notes.clear();
            }
        }
        out.rows.push(row);
    }
    let (new, changed) = (out.created(), out.updated());
    if new + changed > 0 {
        let label = match (new, changed) {
            (n, 0) => format!("Pegar {n} {}", if n == 1 { "recurso nuevo" } else { "recursos nuevos" }),
            (0, n) => format!("Pegar cambios en {n} {}", if n == 1 { "recurso" } else { "recursos" }),
            (a, b) => {
                format!("Pegar {} recursos: {a} {} y {b} con cambios", a + b, if a == 1 { "nuevo" } else { "nuevos" })
            }
        };
        out.command = Some(Command::Batch { label, commands });
    }
    out
}

/// La primera celda que se va a usar y trae un error de Excel, con su columna y lo que llegó.
fn excel_error(s: &Setup, cells: &[String]) -> Option<String> {
    let used = s.columns.iter().zip(cells).filter(|(t, _)| **t != Target::Ignore);
    used.into_iter().find_map(|(t, text)| {
        let why = error_in(text)?;
        Some(format!("en «{}» llegó «{}», {why}; no se pega nada de este renglón", s.words.label(*t), text.trim()))
    })
}

fn one_line(t: Target, text: &str) -> String {
    if matches!(t, Target::Cell(CellField::Description | CellField::Field(_))) {
        text.to_string()
    } else {
        text.replace('\n', " ")
    }
}

fn add_family(c: &mut Catalog, parent: Option<u64>, name: &str, commands: &mut Vec<Command>) -> Option<u64> {
    let id = c.families.add(parent, name).ok()?;
    commands.push(Command::AddFamily { parent, name: name.trim().to_string() });
    Some(id)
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

/// Por qué no entra el renglón de un sustituido, y cuál es el vigente.
fn replaced(catalog: &Catalog, id: ResourceId, by: ResourceId) -> String {
    let name = catalog.resources.get(by).map(name_of).unwrap_or_default();
    let off = catalog.resources.get(by).is_some_and(|r| r.status == ResourceStatus::Inactive);
    let own = catalog.resources.get(id).map(|r| r.code.clone()).unwrap_or_default();
    format!("«{own}» está homologado; el vigente es «{name}»{}", if off { ", que está inactivo" } else { "" })
}

/// Una clave repetida desde M1.1 que no dice de cuál es el dato: no se adivina.
fn ambiguous(catalog: &Catalog, kind: ResourceKind, code: &str, ids: &[ResourceId]) -> String {
    let same = catalog.resources.with_code(kind, code);
    if same.iter().all(|id| catalog.resources.get(*id).is_some_and(|r| r.merged_into.is_none())) {
        return format!("hay {} recursos con esa clave en la obra; corrija la clave repetida", same.len());
    }
    let names: Vec<String> =
        ids.iter().take(3).filter_map(|id| catalog.resources.get(*id)).map(|r| format!("«{}»", name_of(r))).collect();
    let more = if ids.len() > 3 { "…" } else { "" };
    format!("esa clave puede ser de {} recursos: {}{more}; no se elige ninguno", ids.len(), names.join(", "))
}

fn find(catalog: &Catalog, s: &Setup, kind: ResourceKind, cells: &[String]) -> Option<ResourceId> {
    let code = cell(s, cells, Target::Cell(CellField::Code))?.trim();
    match catalog.code_owner(kind, code) {
        CodeOwner::One { id, own: true } if !code.is_empty() => Some(id),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn read_row(
    catalog: &Catalog,
    s: &Setup,
    cells: &[String],
    index: usize,
    row: &mut PlanRow,
    seen: &BTreeMap<(ResourceKind, String), usize>,
    out: &mut Plan,
    now: DateTime<Utc>,
    today: NaiveDate,
) -> Result<Option<Command>, String> {
    let written = |t: Target| cell(s, cells, t).filter(|x| !x.trim().is_empty());
    let position = s.by_position();
    // Sin nada en las columnas que se usan no hay nada que hacer, pero el renglón cuenta:
    // el que sigue va al recurso que sigue (manual, pág. 60: «de forma posicional»).
    if s.columns.iter().zip(cells).all(|(t, c)| *t == Target::Ignore || c.is_empty())
        || (position && !s.columns.iter().zip(cells).any(|(t, c)| t.is_data() && !c.is_empty()))
    {
        row.outcome = Outcome::Blank;
        if let Some(r) = s.targets.get(index).filter(|_| position).and_then(|id| catalog.resources.get(*id)) {
            (row.id, row.target) = (Some(r.id), name_of(r));
        }
        return Ok(None);
    }
    for i in s.dropped.iter().filter(|i| s.columns.get(**i) == Some(&Target::Ignore)) {
        if let Some(t) = cells.get(*i).filter(|t| !t.is_empty()) {
            row.notes.push(format!("«{t}» no cabe en la vista y no se usa"));
        }
    }
    check_currency(s, cells, row)?;
    let old: Option<&Resource>;
    let kind;
    if position {
        let id = s.targets.get(index).ok_or("no hay más recursos a partir del elegido, o entre los elegidos")?;
        let r = catalog.resources.get(*id).ok_or("el recurso ya no existe")?;
        (old, kind) = (Some(r), r.kind);
        row.label = r.code.clone();
        if let Some(t) = written(Target::Kind) {
            let k = kind_from_text(t).ok_or_else(|| format!("«{t}» no es una naturaleza"))?;
            if k != kind {
                return Err(format!("dice {} y «{}» es de {}", k.label(), r.code, kind.catalog_label()));
            }
        }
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
        old = match catalog.code_owner(kind, code) {
            CodeOwner::Free => None,
            // Con las repetidas de M1.1, la de un sustituido puede ser también la del que se
            // quedó: entra a él por su propia clave (dictamen 1 de M1.2.7).
            CodeOwner::One { id, own: true } => catalog.resources.get(id),
            // Se rechaza y se dice cuál es; nunca se cambia de recurso solo (decisión A).
            CodeOwner::One { id, own: false } => {
                return Err(replaced(catalog, catalog.resources.with_code(kind, code)[0], id));
            }
            CodeOwner::Several(ids) => return Err(ambiguous(catalog, kind, code, &ids)),
        };
    }
    row.kind = Some(kind);
    row.id = old.map(|r| r.id);
    row.target = old.map(name_of).unwrap_or_default();
    if let Some((id, by)) = old.and_then(|r| Some((r.id, r.merged_into?))) {
        return Err(replaced(catalog, id, by));
    }
    let mut form = match old {
        Some(r) => ResourceForm::for_edit(r),
        None => ResourceForm::for_new(kind, today),
    };
    // H‑12: una unidad porcentual no lleva costo propio. El que tenía se quita, queda en su
    // historial y la vista previa lo dice; uno que venga en el renglón se contradice.
    let to_percent = written(Target::Cell(CellField::Unit)).and_then(PercentBase::from_unit);
    if let (Some(base), Some(r)) = (to_percent, old.filter(|r| r.percent_base.is_none())) {
        if let Some(t) = [CellField::National, CellField::Foreign].into_iter().find_map(|f| written(Target::Cell(f))) {
            return Err(format!("trae un costo ({t}) y {} no lleva costo propio", base.unit()));
        }
        if let Some(p) = r.price {
            (form.national, form.foreign, form.price_date) = Default::default();
            let was = [(p.national, CostPart::National), (p.foreign, CostPart::Foreign)];
            let was: Vec<String> =
                was.into_iter().filter_map(|(m, part)| m.map(|m| amount(&catalog.currencies, m, part))).collect();
            row.loses_cost = true;
            row.notes.push(format!(
                "se quita su costo de {}, porque {} no lleva costo propio; queda en su historial",
                was.join(" y "),
                base.unit()
            ));
        }
    }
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
            CellField::Family | CellField::Subfamily | CellField::Field(_) => {}
            field => form.write(catalog, field, text)?,
        }
    }
    write_fields(s, cells, row, &mut form, out)?;
    // Primero la familia y después la subfamilia, en cualquier orden que vengan.
    let mut unknown_family = None;
    for field in [CellField::Family, CellField::Subfamily] {
        if let Some(text) = written(Target::Cell(field))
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
    match written(Target::Subkind) {
        Some(t) => {
            let read = subkind_from_text(kind, t);
            form.subkind = Some(read.ok_or_else(|| format!("«{t}» no es un subtipo de {}", kind.catalog_label()))?);
        }
        None if old.is_none() => form.subkind = s.subkinds.get(&kind).copied(),
        None => {}
    }
    if let Some(t) = written(Target::Compound) {
        match read_compound(t) {
            Some(CompoundMark::Hourly) if kind == ResourceKind::Equipment => {
                if written(Target::Subkind).is_some() && form.subkind != Some(ResourceSubkind::EquipmentHourly) {
                    return Err("la columna C dice H, costo horario, y el subtipo dice otra cosa".into());
                }
                form.subkind = Some(ResourceSubkind::EquipmentHourly);
            }
            Some(CompoundMark::Yes) => form.is_compound = true,
            Some(CompoundMark::No) => form.is_compound = false,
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
    let new = form.resource(catalog, today);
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
        (row.outcome, row.target) = (Outcome::Create, name_of(&new));
        for (v, part) in [
            (new.price.and_then(|p| p.national), CostPart::National),
            (new.price.and_then(|p| p.foreign), CostPart::Foreign),
        ] {
            if let Some(m) = v {
                row.detail.push(format!("{}: {}", part_label(part), amount(&catalog.currencies, m, part)));
            }
        }
        for (f, v) in catalog.fields_for(kind).into_iter().filter_map(|f| Some((f, new.values.get(&f.id)?))) {
            row.detail.push(format!("«{}»: {}", f.name, exact(f, v)));
        }
        return Ok(Some(Command::AddResource { resource: Box::new(new), at: now }));
    };
    if old.status == ResourceStatus::Inactive {
        row.notes.push("está inactivo y así se queda".into());
    }
    let changed = changes(catalog, old, &new);
    if changed.is_empty() {
        return Ok(None);
    }
    let line = |(name, was, is): &(Cow<'static, str>, String, String)| match name {
        // El nombre de un campo, como se escribió.
        Cow::Owned(name) => format!("«{name}»: de {was} a {is}"),
        Cow::Borrowed(name) => format!("{name}: de {was} a {is}"),
    };
    row.detail = changed.iter().map(line).collect();
    row.outcome = Outcome::Update(changed.into_iter().map(|(name, ..)| name).collect());
    Ok(Some(Command::SetResource { resource: Box::new(new), at: now, origin: PriceChange::Pasted }))
}

/// Los campos personalizados del renglón, revisados como en la ficha (M1.2.8, sección 4.7).
fn write_fields(
    s: &Setup,
    cells: &[String],
    row: &mut PlanRow,
    form: &mut ResourceForm,
    out: &mut Plan,
) -> Result<(), String> {
    let mut waiting = None;
    for (i, (t, text)) in s.columns.iter().zip(cells).enumerate() {
        let Some(f) = s.words.field_of(*t) else { continue };
        let value = match read_pasted(f, &s.words, text) {
            CellReading::Empty => continue,
            CellReading::Invalid(why) if why.contains(&format!("«{}»", f.name)) => return Err(why),
            CellReading::Invalid(why) => return Err(format!("«{}»: {why}", f.name)),
            CellReading::Value { value, note, .. } => {
                row.notes.extend(note.map(|n| format!("«{}»: {n}", f.name)));
                value
            }
            CellReading::Choose { about, options } => {
                // Lo que se copió de NEODAPUS está en día/mes y con su signo: no hay duda.
                let own = s.copied.is_some().then_some(0);
                let answer = own.or_else(|| s.choices.get(&(i, row.line)).copied());
                if own.is_none() {
                    out.choices.push(CellChoice {
                        line: row.line,
                        column: i,
                        text: text.trim().to_string(),
                        about,
                        options: options.clone().map(|o| o.text),
                        answer,
                    });
                }
                let Some(o) = answer.and_then(|a| options.into_iter().nth(a)) else {
                    waiting.get_or_insert(format!("falta elegir cómo se lee «{}» en «{}»", text.trim(), f.name));
                    continue;
                };
                o.value
            }
        };
        form.set_value(f, field_values::edit_text(f, &value));
    }
    waiting.map_or(Ok(()), Err)
}

/// Un valor tal como se va a guardar, con su moneda o su signo.
fn exact(f: &ResourceField, v: &ResourceValue) -> String {
    let text = field_values::edit_text(f, v).replace('\n', " ");
    match (v, &f.format) {
        (ResourceValue::Number(_), FieldFormat::Currency) => format!("{text} {}", f.currency),
        _ => text,
    }
}

/// A dónde va una columna copiada en NEODAPUS. Un campo personalizado va al que se llama igual
/// y es igual; en otro archivo su número no dice nada.
fn target_of(words: &Words, from: &Copied, c: C) -> Target {
    let C::Field(id) = c else { return Target::of_column(ResourceList::All, c) };
    let Some(f) = from.fields.iter().find(|f| f.id == id) else { return Target::Ignore };
    if f.kind == ResourceFieldKind::Formula {
        return Target::Ignore;
    }
    match words.heading(&f.title()).map(|h| h.target) {
        Some(t) if words.field_of(t).is_some_and(|x| (x.kind, &x.format) == (f.kind, &f.format)) => t,
        _ => Target::Unset,
    }
}

/// La moneda que dice el propio renglón debe ser la de la columna de su importe.
fn check_currency(s: &Setup, cells: &[String], row: &mut PlanRow) -> Result<(), String> {
    // Cualquier otra celda del renglón que nombra otra moneda habla de su importe, se use o no
    // (R‑13). En un texto del recurso, «perfil euro» no: ahí debe ser la moneda y nada más, o
    // hablar de precios.
    let label = |t: Target| s.words.field_of(t).map_or(t.label().to_string(), |f| f.name.clone());
    for (i, (t, text)) in s.columns.iter().zip(cells).enumerate() {
        let Some(own) = s.currency_at(i, *t).filter(|_| !text.is_empty()) else { continue };
        let same = |code: &String| code.trim().eq_ignore_ascii_case(own.trim());
        let money = |t: &Target| s.words.field_of(*t).is_some_and(|f| f.format == FieldFormat::Currency);
        let others = s.columns.iter().zip(cells);
        for (at, c) in others.filter(|(at, _)| at.part().is_none() && **at != Target::Currency && !money(at)) {
            let named = mentioned(c, &s.words);
            let speaks = !matches!(at, Target::Cell(_)) || only_currency(c, &s.words).is_some() || speaks_of_money(c);
            // «USD/MXN 18.50» nombra también la suya: es un tipo de cambio.
            if let Some(code) = named.first().filter(|_| speaks && !named.iter().any(same)) {
                return Err(format!("dice «{c}», que es {code}, y «{}» es en {own}", label(*t)));
            }
        }
    }
    if s.row_currency.is_empty() && !s.columns.contains(&Target::Currency) {
        return Ok(());
    }
    let marked = s.columns.iter().enumerate().filter(|(_, t)| **t == Target::Currency).map(|(i, _)| i);
    let of_row: BTreeSet<usize> = s.row_currency.iter().copied().chain(marked).collect();
    for (i, (t, text)) in s.columns.iter().zip(cells).enumerate() {
        let Some(own) = s.currency_at(i, *t).filter(|_| !text.is_empty()) else { continue };
        let said: Vec<&String> = of_row.iter().filter_map(|i| cells.get(*i)).filter(|c| !c.is_empty()).collect();
        if said.is_empty() {
            row.notes.push(format!("no dice su moneda; se toma en {own}, la de la columna"));
        }
        for c in said {
            match only_currency(c, &s.words) {
                Some(code) if code.trim().eq_ignore_ascii_case(own.trim()) => {}
                Some(code) => return Err(format!("está en {code} y «{}» es en {own}", label(*t))),
                None => return Err(format!("su moneda dice «{c}», que no se reconoce")),
            }
        }
    }
    Ok(())
}

fn name_of(r: &Resource) -> String {
    format!("{} · {}", r.code, r.description)
}

fn part_label(part: CostPart) -> &'static str {
    match part {
        CostPart::National => C::NationalCost.label(),
        CostPart::Foreign => C::ForeignCost.label(),
    }
}

/// Un importe tal como se guarda, con su moneda.
fn amount(set: &CurrencySet, m: Money, part: CostPart) -> String {
    let code = match part {
        CostPart::National => Some(&set.national),
        CostPart::Foreign => set.foreign.as_ref(),
    };
    format!("{} {}", m.0.normalize(), code.map_or("", |c| c.code.as_str())).trim_end().to_string()
}

/// Datos distintos: el nombre de su columna, lo que había y lo que queda.
fn changes(catalog: &Catalog, old: &Resource, new: &Resource) -> Vec<(Cow<'static, str>, String, String)> {
    let mut v = Vec::new();
    for f in catalog.fields_for(old.kind).into_iter().filter(|f| old.values.get(&f.id) != new.values.get(&f.id)) {
        let show = |r: &Resource| r.values.get(&f.id).map_or("(vacío)".into(), |v| exact(f, v));
        v.push((Cow::Owned(f.name.clone()), show(old), show(new)));
    }
    let own = v.len();
    let mut add = |name: &'static str, was: String, is: String, differs: bool| {
        if differs {
            let or = |t: String| if t.is_empty() { "(vacío)".to_string() } else { t };
            v.push((Cow::Borrowed(name), or(was), or(is)));
        }
    };
    let mut text = |c: C, was: &str, is: &str| add(c.label(), was.into(), is.into(), was != is);
    text(C::UserCode, &old.user_code, &new.user_code);
    text(C::Description, &old.description, &new.description);
    text(C::Unit, &old.unit, &new.unit);
    let family = |r: &Resource| catalog.families.label(r.family);
    add(C::Family.label(), family(old), family(new), old.family != new.family);
    for part in CostPart::ALL {
        let of = |r: &Resource| r.price.and_then(|p| if part == CostPart::National { p.national } else { p.foreign });
        let show = |r: &Resource| of(r).map(|m| amount(&catalog.currencies, m, part)).unwrap_or_default();
        add(part_label(part), show(old), show(new), of(old) != of(new));
    }
    let day =
        |d: Option<NaiveDate>| d.and_then(|d| date_in_words(&d.format("%Y-%m-%d").to_string())).unwrap_or_default();
    for (c, was, is) in
        [(C::PriceDate, old.price.map(|p| p.date), new.price.map(|p| p.date)), (C::Date, old.date, new.date)]
    {
        add(c.label(), day(was), day(is), was != is);
    }
    for (i, (a, b)) in old.indices.iter().zip(&new.indices).enumerate() {
        let show = |n: &Option<rust_decimal::Decimal>| n.map(|n| n.normalize().to_string()).unwrap_or_default();
        add(C::Index(i as u8 + 1).label(), show(a), show(b), a != b);
    }
    let sub = |r: &Resource| r.subkind.map_or("", ResourceSubkind::label).to_string();
    add(Target::Subkind.label(), sub(old), sub(new), old.subkind != new.subkind);
    let yes = |r: &Resource| if r.is_compound { "sí" } else { "no" }.to_string();
    add(C::Compound.label(), yes(old), yes(new), old.is_compound != new.is_compound);
    // Primero los datos del recurso y al final sus campos.
    v.rotate_left(own);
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
        place(&crate::demo::demo_document(), list, text, &visible(list), None, Vec::new()).unwrap()
    }

    fn place(
        doc: &ProjectDocument,
        list: ResourceList,
        text: &str,
        visible: &[C],
        clicked: Option<C>,
        targets: Vec<ResourceId>,
    ) -> Option<Setup> {
        Setup::new(&doc.catalog, list, text, Place { visible, clicked, targets, copied: None })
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
            Outcome::Blank => "vacío".into(),
            Outcome::Skip => "se salta".into(),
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
            let copied = Copied {
                text: text.clone(),
                columns: columns.clone(),
                currencies: doc.catalog.currencies.clone(),
                fields: Vec::new(),
                with_header: header,
            };
            let to = Place { visible: &columns, clicked: None, targets: Vec::new(), copied: Some(&copied) };
            let s = Setup::new(&doc.catalog, ResourceList::All, &text, to).unwrap();
            assert_eq!(s.header(), header);
            let p = run(&doc, &s);
            assert_eq!((p.rows.len(), p.same()), (ids.len(), ids.len()), "{:?}", short(&p));
            assert!(p.command.is_none());
        }
        // Los mismos renglones sin encabezado, si ya no se recuerda que se copiaron de aquí, no
        // dicen qué costo es cada importe: se pregunta, salvo que se elija la celda de la clave.
        let text = to_tsv(&doc.catalog, &costs, &columns, &ids, false);
        let s = place(&doc, ResourceList::All, &text, &columns, None, Vec::new()).unwrap();
        assert!(s.check().is_err() && run(&doc, &s).command.is_none(), "{:?}", s.columns);
        let s = place(&doc, ResourceList::All, &text, &columns, Some(C::Code), ids.clone()).unwrap();
        // Tampoco basta esa celda: el estado dice qué columna es cada una, no en qué moneda está,
        // y la copia puede ser de otra obra (R‑12). Contestado, regresa igual.
        assert!(s.check().is_err() && run(&doc, &s).command.is_none(), "{:?}", s.columns);
        assert!(s.notes().iter().any(|n| n.contains("copia con encabezados")), "{:?}", s.notes());
        let mut s = s;
        for (i, ..) in s.unnamed() {
            s.columns[i] = Target::of_column(ResourceList::All, columns[i]);
        }
        assert_eq!((s.check(), run(&doc, &s).same()), (Ok(()), ids.len()));
        // En una obra vacía entran todos iguales, salvo el subtipo, que se elige.
        let mut other = ProjectDocument { catalog: Catalog::default(), ..crate::demo::demo_document() };
        other.catalog.currencies = doc.catalog.currencies.clone();
        let text = to_tsv(&doc.catalog, &costs, &columns, &ids, true);
        let mut s = place(&doc, ResourceList::All, &text, &columns, None, Vec::new()).unwrap();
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
        assert!(s.header());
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
        let start = doc.clone();
        let new = |text: &str, clicked| {
            place(&start, MATERIALS, text, &visible(MATERIALS), clicked, targets.clone()).unwrap()
        };
        // Una columna de números sobre el costo: va al costo desde el elegido.
        let s = new("15.5\n19\n20", Some(C::NationalCost));
        assert_eq!(s.columns, [Target::Cell(CellField::National)]);
        assert!(s.by_position());
        let p = run(&doc, &s);
        assert_eq!(p.updated(), 2);
        assert_eq!(short(&p)[2], "no: no hay más recursos a partir del elegido, o entre los elegidos");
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
        // Clave, descripción, unidad y precio, como suele venir. Antes el precio se saltaba
        // Familia y Subfamilia y entraba como costo nacional; así 12.5 piezas entraban como
        // pesos y el precio como dólares (R‑02). Ahora se pregunta qué es (D‑132).
        let s = setup(MATERIALS, "A-1\tTubo\tm\t18.30\nA-2\tCople\tpza\t$2.10");
        assert_eq!((s.header(), cells(&s)), (false, vec![c(F::Code), c(F::Description), c(F::Unit), Target::Unset]));
        assert!(s.unnamed().len() == 1 && s.check().unwrap_err().contains("La columna 4 trae números"));
        // Aunque caiga justo en su lugar: sin una celda elegida nadie ha dicho que lo sea.
        let text = "A-1\tTubo\tm\tEléctrico\tTubería\t18.30";
        let s = setup(MATERIALS, text);
        assert_eq!(cells(&s)[3..], [c(F::Family), c(F::Subfamily), Target::Unset]);
        let doc = crate::demo::demo_document();
        let (view, all) = (visible(MATERIALS), doc.catalog.resources.all().iter().map(|r| r.id).collect());
        // Tampoco si se eligió la celda de la clave: puede ser copia de una obra en otra moneda
        // (R‑15, D‑135).
        let mut s = place(&doc, MATERIALS, text, &view, Some(C::Code), all).unwrap();
        assert_eq!((cells(&s)[5], s.unnamed().len()), (Target::Unset, 1));
        s.set_currency(5, CostPart::National);
        assert_eq!((cells(&s)[5], s.check()), (c(F::National), Ok(())));
        let s = setup(MATERIALS, "CÓDIGO\tconcepto\tU.M.\tP. Unitario\tProveedor\nA-1\tTubo\tm\t1\tAcme");
        assert!(s.header());
        // «P. Unitario» no dice su moneda: se elige antes de pegar (D‑131).
        assert_eq!(cells(&s), [c(F::Code), c(F::Description), c(F::Unit), Target::Unset, Target::Ignore]);
        assert!(s.unnamed() == [(3, "«P. Unitario» no dice su moneda".to_string(), None)] && s.check().is_err());
        // Lo que calcula el programa se reconoce y no se usa.
        let s = setup(MATERIALS, "Clave\tCosto base MXN\tCosto final MXN\nA-1\t1\t2");
        assert_eq!(cells(&s), [c(F::Code), Target::Ignore, Target::Ignore]);
        assert!(
            place(&crate::demo::demo_document(), MATERIALS, " \n\t\n", &visible(MATERIALS), None, Vec::new()).is_none()
        );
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
