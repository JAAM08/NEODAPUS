//! Lo que se lee en una descripción para saber si dos recursos se parecen: palabras,
//! aislamiento del cable, pared del tubo y medidas (`docs/DISEÑO_M1.2.md` §6.7 y
//! `docs/PLAN_M1.2.7.md`, decisión 1 y precisión 1). Son reglas propias de NEODAPUS [P].
//!
//! Solo sirve para proponer y para enseñar diferencias. Nada se convierte ni se homologa.

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use neodapus_domain::text::fold_char;

/// Palabras de enlace: no cuentan para el parecido.
const LINKS: [&str; 21] = [
    "a", "al", "con", "de", "del", "e", "el", "en", "la", "las", "lo", "los", "o", "para", "por", "u", "un", "una",
    "unas", "unos", "y",
];

/// Aislamientos que se reconocen por su nombre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Insulation {
    Thw,
    ThwLs,
    Thhw,
    ThhwLs,
    Thhn,
    Thwn,
    Thwn2,
    Xhhw,
    Xhhw2,
    Rhw,
}

impl Insulation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Thw => "THW",
            Self::ThwLs => "THW-LS",
            Self::Thhw => "THHW",
            Self::ThhwLs => "THHW-LS",
            Self::Thhn => "THHN",
            Self::Thwn => "THWN",
            Self::Thwn2 => "THWN-2",
            Self::Xhhw => "XHHW",
            Self::Xhhw2 => "XHHW-2",
            Self::Rhw => "RHW",
        }
    }

    /// El que se escribe como una sola palabra.
    fn from_word(word: &str) -> Option<Self> {
        Some(match word {
            "thw" => Self::Thw,
            "thwls" => Self::ThwLs,
            "thhw" => Self::Thhw,
            "thhwls" => Self::ThhwLs,
            "thhn" => Self::Thhn,
            "thwn" => Self::Thwn,
            "thwn2" => Self::Thwn2,
            "xhhw" => Self::Xhhw,
            "xhhw2" => Self::Xhhw2,
            "rhw" => Self::Rhw,
            _ => return None,
        })
    }
}

/// Pared del tubo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Wall {
    Thin,
    Thick,
}

impl Wall {
    pub fn label(self) -> &'static str {
        match self {
            Self::Thin => "pared delgada",
            Self::Thick => "pared gruesa",
        }
    }
}

/// Un pedazo de la descripción con su lugar en ella, en bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// Como se compara: minúsculas y sin acentos.
    pub text: String,
    pub at: Range<usize>,
}

/// Lo leído de una descripción.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    /// Todas las palabras, también las de enlace, en su orden.
    pub words: Vec<Piece>,
    pub insulation: BTreeSet<Insulation>,
    /// Escrituras parecidas a un aislamiento que no están en la lista, como «RHW-2», y las
    /// ambiguas, como «THWN 2»: se resaltan y no descartan.
    pub unclear: Vec<Unclear>,
    pub wall: BTreeSet<Wall>,
    pub measures: Vec<Measure>,
    pub colors: Vec<Piece>,
}

/// Una escritura que no dice con certeza cuál es el aislamiento.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unclear {
    /// Como está escrita.
    pub text: String,
    pub at: Range<usize>,
    /// «THWN 2» o «XHHW 2»: puede ser la terminación -2 o el calibre 2. Mientras no se
    /// sepa, el aislamiento no descarta nada.
    pub ambiguous: bool,
}

/// Una medida con su unidad: «10 A», «calibre 10», «2/0».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measure {
    pub text: String,
    pub at: Range<usize>,
}

/// Una palabra y lo que hay entre ella y la siguiente.
struct Token {
    piece: Piece,
    /// El texto que la separa de la siguiente palabra; vacío al final.
    gap: String,
}

/// Parte en palabras: letras y números. Una diagonal o un punto entre dos números son parte
/// de la palabra («2/0», «1.5»); entre letras separan («THHN/THWN-2»).
fn tokens(text: &str) -> Vec<Token> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    // Un acento escrito como carácter aparte no parte la palabra ni cuenta.
    let mark = |c: char| ('\u{0300}'..='\u{036F}').contains(&c);
    let digit = |i: usize| chars.get(i).is_some_and(|(_, c)| c.is_ascii_digit());
    let inside = |i: usize| {
        let c = chars[i].1;
        c.is_alphanumeric() || mark(c) || (matches!(c, '/' | '.') && i > 0 && digit(i - 1) && digit(i + 1))
    };
    let end = |i: usize| chars.get(i).map_or(text.len(), |(at, _)| *at);
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        if inside(i) {
            while i < chars.len() && inside(i) {
                i += 1;
            }
            let word: String = chars[start..i].iter().map(|(_, c)| *c).filter(|c| !mark(*c)).map(fold_char).collect();
            out.push(Token { piece: Piece { text: word, at: end(start)..end(i) }, gap: String::new() });
        } else {
            while i < chars.len() && !inside(i) {
                i += 1;
            }
            if let Some(last) = out.last_mut() {
                last.gap = text[end(start)..end(i)].to_string();
            }
        }
    }
    out
}

/// Lo que separa dos palabras, sin importar cuántos espacios seguidos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gap {
    None,
    Space,
    /// Guion pegado a las dos palabras: «THW-LS».
    Hyphen,
    /// « - », « -» y «- ».
    SpacedHyphen,
    LeftSpaceHyphen,
    RightSpaceHyphen,
    /// Una raya, un signo menos u otro trazo que no está autorizado como guion, pegado.
    Dash,
    /// Lo mismo, con espacios.
    SpacedDash,
    Other,
}

impl Gap {
    fn of(text: &str) -> Self {
        // Los guiones que pone un procesador de texto son el mismo guion.
        let hyphen = |c: char| matches!(c, '-' | '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{2013}');
        let dash = |c: char| {
            matches!(c, '\u{AD}' | '\u{2014}' | '\u{2015}' | '\u{2212}' | '\u{FE58}' | '\u{FE63}' | '\u{FF0D}')
        };
        if text.is_empty() {
            return Self::None;
        }
        if text.chars().all(char::is_whitespace) {
            return Self::Space;
        }
        if text.trim().chars().count() == 1 && text.trim().chars().all(dash) {
            return if text.trim() == text { Self::Dash } else { Self::SpacedDash };
        }
        if text.trim().chars().count() != 1 || !text.trim().chars().all(hyphen) {
            return Self::Other;
        }
        match (text.starts_with(char::is_whitespace), text.ends_with(char::is_whitespace)) {
            (false, false) => Self::Hyphen,
            (true, true) => Self::SpacedHyphen,
            (true, false) => Self::LeftSpaceHyphen,
            (false, true) => Self::RightSpaceHyphen,
        }
    }
}

enum Found {
    Known(Insulation),
    /// Parecida a una de la lista, pero no está en ella.
    Unlisted,
    Ambiguous,
}

/// Qué aislamiento dice el identificador que empieza en `i`, y cuántas palabras ocupa.
/// Primero el más específico; un pedazo de otro identificador no cuenta.
fn insulation_at(t: &[Token], i: usize) -> Option<(Found, usize)> {
    use Insulation as I;
    let base = I::from_word(&t[i].piece.text)?;
    let next = t.get(i + 1).map(|n| n.piece.text.as_str());
    let gap = Gap::of(&t[i].gap);
    // Un guion pegado antes lo hace parte de algo más largo.
    let joined_before = i > 0 && Gap::of(&t[i - 1].gap) == Gap::Hyphen;
    // Lo que quede unido por un guion después del último pedazo, también.
    let joined_after = |last: usize| t.get(last + 1).is_some() && Gap::of(&t[last].gap) == Gap::Hyphen;
    let known = |name, words: usize| {
        if joined_before || joined_after(i + words - 1) {
            (Found::Unlisted, words)
        } else {
            (Found::Known(name), words)
        }
    };
    Some(match (base, next) {
        (I::Thw, Some("ls")) => match gap {
            // Escrituras autorizadas una por una (decisión C, dictamen 6 y decisión final 3).
            Gap::Hyphen | Gap::Space | Gap::SpacedHyphen | Gap::LeftSpaceHyphen | Gap::RightSpaceHyphen => {
                known(I::ThwLs, 2)
            }
            _ => (Found::Unlisted, 2),
        },
        (I::Thhw, Some("ls")) => match gap {
            Gap::Hyphen | Gap::Space | Gap::SpacedHyphen => known(I::ThhwLs, 2),
            _ => (Found::Unlisted, 2),
        },
        (I::Thwn | I::Xhhw, Some("2")) if gap == Gap::Hyphen => {
            known(if base == I::Thwn { I::Thwn2 } else { I::Xhhw2 }, 2)
        }
        // Un 2 separado puede ser la terminación o el calibre (dictamen 2, decisión final 2).
        // «2/0» es otra palabra: un calibre completo.
        (I::Thwn | I::Xhhw, Some("2")) if !matches!(gap, Gap::Other | Gap::None | Gap::Dash) => (Found::Ambiguous, 2),
        // «THWN—2», con raya o signo menos: no es una escritura autorizada, y no se toma por THWN.
        (_, Some(n)) if n.starts_with('2') && gap == Gap::Dash => (Found::Unlisted, 2),
        // «THWN/2», «THWN.2» y «THWN_2», pegados, tampoco. «THWN/2/0» trae el calibre 2/0, que es otra palabra.
        (_, Some("2")) if matches!(t[i].gap.as_str(), "/" | "." | "_") => (Found::Unlisted, 2),
        // «THWN / 2», «THWN/ 2» y «THWN /2»: la misma duda que «THWN 2» (M1.2.8, decisión 9).
        (I::Thwn | I::Xhhw, Some("2")) if t[i].gap.trim() == "/" => (Found::Ambiguous, 2),
        // «THW - LSX» no es THW-LS, y tampoco se toma por THW.
        (I::Thw | I::Thhw, Some(n)) if n.starts_with("ls") && gap != Gap::Other => (Found::Unlisted, 2),
        // «RHW-2», «THW-X»: una variante que no está en la lista no se toma por la corta.
        (_, Some(_)) if gap == Gap::Hyphen => (Found::Unlisted, 2),
        _ => known(base, 1),
    })
}

const COLORS: [&str; 34] = [
    "amarilla",
    "amarillo",
    "azul",
    "beige",
    "blanca",
    "blanco",
    "cafe",
    "crema",
    "cromado",
    "cromada",
    "dorada",
    "dorado",
    "gris",
    "marfil",
    "morada",
    "morado",
    "naranja",
    "negra",
    "negro",
    "plateada",
    "plateado",
    "roja",
    "rojo",
    "rosa",
    "transparente",
    "verde",
    "violeta",
    "bronce",
    "arena",
    "hueso",
    "chocolate",
    "vino",
    "turquesa",
    "purpura",
];

/// Unidades que se leen junto a un número, y cómo se enseñan. No se convierten.
fn unit(word: &str) -> Option<&'static str> {
    Some(match word {
        "a" | "amp" | "amps" | "ampere" | "amperes" | "amperio" | "amperios" => "A",
        "ka" => "kA",
        "v" | "volt" | "volts" | "voltio" | "voltios" | "vca" | "vac" | "vcd" | "vdc" => "V",
        "kv" => "kV",
        "w" | "watt" | "watts" => "W",
        "kw" => "kW",
        "va" => "VA",
        "kva" => "kVA",
        "hp" => "HP",
        "hz" => "Hz",
        "mm" => "mm",
        "cm" => "cm",
        "m" | "mts" | "mt" | "metro" | "metros" => "m",
        "km" => "km",
        "mm2" | "mm²" => "mm²",
        "cm2" | "cm²" => "cm²",
        "m2" | "m²" => "m²",
        "m3" | "m³" => "m³",
        "g" | "gr" | "grs" => "g",
        "kg" | "kgs" => "kg",
        "ton" | "tons" | "tonelada" | "toneladas" => "t",
        "lb" | "lbs" => "lb",
        "l" | "lt" | "lts" | "litro" | "litros" => "L",
        "ml" => "ml",
        "gal" | "galon" | "galones" => "gal",
        "psi" => "psi",
        "pulg" | "pulgada" | "pulgadas" | "in" => "pulg",
        "ft" | "pie" | "pies" => "pies",
        "polo" | "polos" => "polos",
        "fase" | "fases" => "fases",
        "hilo" | "hilos" => "hilos",
        "grado" | "grados" => "grados",
        "kcmil" | "mcm" => "kcmil",
        "lm" | "lumen" | "lumenes" => "lm",
        "k" => "K",
        _ => return None,
    })
}

fn is_number(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit()) && word.chars().all(|c| c.is_ascii_digit() || matches!(c, '/' | '.'))
}

/// «10mm», «600v»: el número y la unidad en una sola palabra.
fn split_unit(word: &str) -> Option<(&str, &'static str)> {
    let at = word.find(|c: char| !(c.is_ascii_digit() || matches!(c, '/' | '.'))).filter(|at| *at > 0)?;
    Some((&word[..at], unit(&word[at..])?))
}

/// Calibres con diagonal que se escriben completos: «1/0» a «4/0».
fn is_aught(word: &str) -> bool {
    matches!(word, "1/0" | "2/0" | "3/0" | "4/0")
}

fn measures(text: &str, t: &[Token]) -> Vec<Measure> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < t.len() {
        let word = t[i].piece.text.as_str();
        let at = t[i].piece.at.clone();
        let next = t.get(i + 1).map(|n| (n.piece.text.as_str(), n.piece.at.end, Gap::of(&t[i].gap)));
        let mut push = |text: String, end: usize| out.push(Measure { text, at: at.start..end });
        // «calibre 10», «cal. 12», «calibre 10 AWG».
        if matches!(word, "calibre" | "cal")
            && let Some((n, end, _)) = next.filter(|(n, ..)| is_number(n))
        {
            push(format!("calibre {n}"), end);
            i += 2;
            continue;
        }
        if is_number(word) {
            // Las comillas de las pulgadas no son una palabra.
            let quote = text[at.end..].trim_start_matches(' ').chars().next();
            let mark = |c| text[at.end..].find(c).map_or(at.end, |p: usize| at.end + p + char::len_utf8(c));
            match (next, quote) {
                (_, Some(c @ ('"' | '”' | '″'))) => push(format!("{word} pulg"), mark(c)),
                (Some(("awg", end, _)), _) => {
                    push(format!("calibre {word}"), end);
                    i += 1;
                }
                (Some((n, end, Gap::Space | Gap::Hyphen)), _) if unit(n).is_some() => {
                    push(format!("{word} {}", unit(n).unwrap_or_default()), end);
                    i += 1;
                }
                (_, Some('°' | 'º')) => push(format!("{word} grados"), at.end),
                _ if is_aught(word) => push(format!("calibre {word}"), at.end),
                _ => {}
            }
        } else if let Some((n, u)) = split_unit(word) {
            push(format!("{n} {u}"), at.end);
        } else if let Some(n) = word.strip_suffix("awg").filter(|n| is_number(n)) {
            push(format!("calibre {n}"), at.end);
        }
        i += 1;
    }
    out
}

/// Lee una descripción.
pub fn read(text: &str) -> Reading {
    let t = tokens(text);
    let mut r = Reading { measures: measures(text, &t), ..Reading::default() };
    let mut i = 0;
    while i < t.len() {
        match insulation_at(&t, i) {
            Some((found, words)) => {
                let at = t[i].piece.at.start..t[i + words - 1].piece.at.end;
                let unclear = |ambiguous| Unclear { text: text[at.clone()].to_string(), at: at.clone(), ambiguous };
                match found {
                    Found::Known(x) => _ = r.insulation.insert(x),
                    Found::Unlisted => r.unclear.push(unclear(false)),
                    Found::Ambiguous => r.unclear.push(unclear(true)),
                }
                i += words;
            }
            None => i += 1,
        }
    }
    for (a, b) in t.iter().zip(t.iter().skip(1)) {
        if a.piece.text == "pared" && Gap::of(&a.gap) == Gap::Space {
            match b.piece.text.as_str() {
                "delgada" => _ = r.wall.insert(Wall::Thin),
                "gruesa" => _ = r.wall.insert(Wall::Thick),
                _ => {}
            }
        }
    }
    r.words = t.into_iter().map(|t| t.piece).collect();
    r.colors = r.words.iter().filter(|w| COLORS.contains(&w.text.as_str())).cloned().collect();
    r
}

impl Reading {
    /// Las palabras que cuentan para el parecido, sin repetir. Un aislamiento escrito en una
    /// sola palabra cuenta igual que con guion: «THWLS» y «THW-LS» son el mismo.
    pub fn counting(&self) -> BTreeSet<&str> {
        let parts = |w| match w {
            "thwls" => ["thw", "ls"],
            "thhwls" => ["thhw", "ls"],
            "thwn2" => ["thwn", "2"],
            "xhhw2" => ["xhhw", "2"],
            w => [w, w],
        };
        self.words.iter().flat_map(|w| parts(w.text.as_str())).filter(|w| LINKS.binary_search(w).is_err()).collect()
    }

    pub fn is_ambiguous(&self) -> bool {
        self.unclear.iter().any(|u| u.ambiguous)
    }

    /// `true` si se contradicen: los dos dicen su aislamiento, o su pared, y no comparten
    /// ninguno. Con una escritura ambigua el aislamiento no descarta.
    pub fn contradicts(&self, o: &Self) -> bool {
        let apart =
            !self.insulation.is_empty() && !o.insulation.is_empty() && self.insulation.is_disjoint(&o.insulation);
        (apart && !self.is_ambiguous() && !o.is_ambiguous())
            || (!self.wall.is_empty() && !o.wall.is_empty() && self.wall.is_disjoint(&o.wall))
    }
}

/// Parecido de dos descripciones: cuántas palabras comparten de cuántas hay entre las dos.
/// `None` si alguna no tiene palabras que cuenten.
pub fn shared(a: &Reading, b: &Reading) -> Option<(usize, usize)> {
    let (a, b) = (a.counting(), b.counting());
    let common = a.intersection(&b).count();
    (!a.is_empty() && !b.is_empty()).then_some((common, a.len() + b.len() - common))
}

/// `true` si `common` de `union` es al menos `percent`. Sin redondear.
pub fn reaches(common: usize, union: usize, percent: u8) -> bool {
    common * 100 >= usize::from(percent) * union
}

/// Lo de una [`Reading`] que hace falta para compararla con muchas: sus palabras como
/// números, de la menos a la más repetida, y lo que descarta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Discards {
    /// Un bit por aislamiento reconocido; cero si no dice, o si hay una escritura ambigua.
    insulation: u16,
    wall: u8,
}

impl Discards {
    fn of(r: &Reading) -> Self {
        let bits = |n: &BTreeSet<Insulation>| n.iter().fold(0, |b, i| b | 1 << *i as u16);
        Self {
            insulation: if r.is_ambiguous() { 0 } else { bits(&r.insulation) },
            wall: r.wall.iter().fold(0, |b, w| b | 1 << *w as u8),
        }
    }

    fn contradicts(self, o: Self) -> bool {
        (self.insulation != 0 && o.insulation != 0 && self.insulation & o.insulation == 0)
            || (self.wall != 0 && o.wall != 0 && self.wall & o.wall == 0)
    }
}

/// Descripciones listas para buscar cuáles se parecen.
pub struct Corpus {
    words: Vec<Vec<u32>>,
    discards: Vec<Discards>,
    /// Un bit por cada palabra; dos palabras pueden compartir el suyo.
    marks: Vec<u64>,
}

/// Las descripciones que tienen una palabra, juntas las del mismo largo que la llevan en el
/// mismo sitio: de todas ellas se sabe a la vez si alcanzarían el porcentaje.
struct Run {
    size: usize,
    at: usize,
    /// Cuál es y sus marcas, en orden.
    items: Vec<(u32, u64)>,
}

/// Cuántas palabras han de compartir dos descripciones que suman `both` para llegar al
/// porcentaje; es [`reaches`] despejada.
fn least(both: usize, percent: u8) -> usize {
    (both * usize::from(percent)).div_ceil(100 + usize::from(percent))
}

impl Corpus {
    pub fn new<'a>(readings: impl Iterator<Item = &'a Reading> + Clone) -> Self {
        let mut count: HashMap<&str, u32> = HashMap::new();
        for r in readings.clone() {
            for w in r.counting() {
                *count.entry(w).or_default() += 1;
            }
        }
        let mut order: Vec<(u32, &str)> = count.into_iter().map(|(w, n)| (n, w)).collect();
        order.sort_unstable();
        let number: HashMap<&str, u32> = order.iter().zip(0..).map(|((_, w), i)| (*w, i)).collect();
        let words = |r: &Reading| {
            let mut w: Vec<u32> = r.counting().iter().map(|w| number[w]).collect();
            w.sort_unstable();
            w
        };
        let words: Vec<Vec<u32>> = readings.clone().map(words).collect();
        let marks = words.iter().map(|w| w.iter().fold(0, |all, w| all | 1 << (w % 64))).collect();
        Self { words, discards: readings.map(Discards::of).collect(), marks }
    }

    /// Junta cada descripción con las que se le parecen al menos `percent`.
    ///
    /// La primera de cada grupo es con la que se comparan las demás. En un grupo no hay dos
    /// que se contradigan: si una descripción no dice su aislamiento, las que dicen uno y las
    /// que dicen otro salen en grupos distintos. Toda la que tenga una parecida sale en algún
    /// grupo. Una que ya salió solo encabeza otro con las que falten por salir, para no
    /// repetir los mismos grupos; [`Self::near`] da todas las de una.
    ///
    /// `go_on` recibe cuántas van y dice si se sigue. `None` si se detuvo.
    pub fn groups(&self, percent: u8, mut go_on: impl FnMut(usize) -> bool) -> Option<Vec<Vec<usize>>> {
        let n = self.words.len();
        // Dos descripciones que llegan al porcentaje comparten una de sus primeras palabras,
        // que son las menos repetidas.
        let first = |size: usize| size - (size * usize::from(percent)).div_ceil(100) + 1;
        let total = self.words.iter().flatten().max().map_or(0, |w| *w as usize + 1);
        let mut index: Vec<Vec<Run>> = Vec::new();
        index.resize_with(total, Vec::new);
        for (i, words) in self.words.iter().enumerate().filter(|(_, w)| !w.is_empty()) {
            if i % 256 == 0 && !go_on(0) {
                return None;
            }
            for (at, w) in words[..first(words.len())].iter().enumerate() {
                let runs = &mut index[*w as usize];
                let own = (i as u32, self.marks[i]);
                match runs.iter_mut().find(|r| (r.size, r.at) == (words.len(), at)) {
                    Some(run) => run.items.push(own),
                    None => runs.push(Run { size: words.len(), at, items: vec![own] }),
                }
            }
        }
        let mut placed = vec![false; n];
        let mut seen = vec![u32::MAX; n];
        let mut out = Vec::new();
        for (i, words) in self.words.iter().enumerate() {
            if !go_on(i) {
                return None;
            }
            if words.is_empty() {
                continue;
            }
            let mut like: Vec<usize> = Vec::new();
            for (at, w) in words[..first(words.len())].iter().enumerate() {
                for run in &index[*w as usize] {
                    let both = words.len() + run.size;
                    let least = least(both, percent);
                    let most = (words.len() - at).min(run.size - run.at);
                    if most < least {
                        continue;
                    }
                    // Con las anteriores ya se comparó.
                    let past = run.items.partition_point(|(j, _)| *j as usize <= i);
                    for (j, marks) in &run.items[past..] {
                        // Cada marca que no comparten es al menos una palabra que tampoco.
                        let j = *j as usize;
                        if (marks ^ self.marks[i]).count_ones() as usize > both - 2 * least
                            || (placed[i] && placed[j])
                            || seen[j] == i as u32
                        {
                            continue;
                        }
                        seen[j] = i as u32;
                        if !self.discards[i].contradicts(self.discards[j]) && self.reach(i, j, percent) {
                            like.push(j);
                        }
                    }
                }
            }
            like.sort_unstable();
            for group in self.apart(i, &like) {
                group.iter().for_each(|j| placed[*j] = true);
                out.push(group);
            }
        }
        Some(out)
    }

    fn reach(&self, a: usize, b: usize, percent: u8) -> bool {
        let (c, u) = self.shared(a, b);
        reaches(c, u, percent)
    }

    /// Como [`shared`], entre dos de aquí.
    fn shared(&self, a: usize, b: usize) -> (usize, usize) {
        let (a, b) = (&self.words[a], &self.words[b]);
        let (mut i, mut j, mut common) = (0, 0, 0);
        while i < a.len() && j < b.len() {
            match a[i].cmp(&b[j]) {
                Ordering::Less => i += 1,
                Ordering::Greater => j += 1,
                Ordering::Equal => (i, j, common) = (i + 1, j + 1, common + 1),
            }
        }
        (common, a.len() + b.len() - common)
    }

    /// Reparte las parecidas a `leader` para que en ningún grupo haya dos que se contradigan.
    fn apart(&self, leader: usize, like: &[usize]) -> Vec<Vec<usize>> {
        let mut out: Vec<(Vec<Discards>, Vec<usize>)> = Vec::new();
        for j in like {
            let own = self.discards[*j];
            let place = out.iter().position(|(all, _)| !all.iter().any(|d| d.contradicts(own)));
            let place = place.unwrap_or_else(|| {
                out.push((Vec::new(), vec![leader]));
                out.len() - 1
            });
            let (all, group) = &mut out[place];
            if !all.contains(&own) {
                all.push(own);
            }
            group.push(*j);
        }
        out.into_iter().map(|(_, g)| g).collect()
    }

    /// Todas las que se parecen a una, en su orden.
    pub fn near(&self, i: usize, percent: u8) -> Vec<usize> {
        let same = |j: &usize| *j != i && !self.words[*j].is_empty() && !self.words[i].is_empty();
        let like = |j: &usize| !self.discards[i].contradicts(self.discards[*j]) && self.reach(i, *j, percent);
        (0..self.words.len()).filter(same).filter(like).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Insulation as I;
    use super::*;

    fn names(text: &str) -> Vec<Insulation> {
        read(text).insulation.into_iter().collect()
    }

    fn unclear(text: &str) -> Vec<(String, bool)> {
        read(text).unclear.into_iter().map(|u| (u.text, u.ambiguous)).collect()
    }

    fn proposed(a: &str, b: &str, percent: u8) -> bool {
        let (a, b) = (read(a), read(b));
        shared(&a, &b).is_some_and(|(c, u)| reaches(c, u, percent)) && !a.contradicts(&b)
    }

    #[test]
    fn the_link_words_are_in_order() {
        assert!(LINKS.windows(2).all(|w| w[0] < w[1]));
    }

    /// Los nueve casos de la decisión 1, con el 80 %.
    #[test]
    fn the_nine_approved_cases() {
        let percent = |a: &str, b: &str| {
            let (c, u) = shared(&read(a), &read(b)).unwrap();
            (c as f64 / u as f64 * 100.0).round() as u32
        };
        let thw = "Cable de cobre suave con aislamiento THW-LS 75 grados 600 V calibre 10 AWG";
        let qo = "Interruptor termomagnético tipo QO 1 polo 20 A 120/240 V 10 kA Square D";
        let thhn = "Cable de cobre suave con aislamiento THHN 90 grados 600 V calibre 10 AWG";
        let tube = "Tubo conduit galvanizado pared delgada 25 mm con cople, tramo de 3 m";
        let black = "Cable THW-LS calibre 10 AWG color negro marca Condumex";
        for (a, b, shown, yes) in [
            (thw, thw.replace("10 AWG", "12 AWG"), 86, true),
            (qo, qo.replace("20 A", "30 A"), 86, true),
            ("Extensión eléctrica de 10 A y 5 m", "Extensión eléctrica de 5 A y 10 m".into(), 100, true),
            (thhn, thhn.replace("THHN", "THWN"), 85, false),
            (thhn, thhn.replace("THHN ", ""), 92, true),
            (tube, tube.replace("delgada", "gruesa"), 83, false),
            (tube, tube.replace("pared delgada ", ""), 82, true),
            ("Cemento gris CPC 30R saco 50 kg", "Cemento gris CPC-30R en saco de 50 kg".into(), 100, true),
            (black, black.replace("negro", "rojo"), 82, true),
        ] {
            assert_eq!(percent(a, &b), shown, "{a} | {b}");
            assert_eq!(proposed(a, &b, 80), yes, "{a} | {b}");
            assert_eq!(proposed(&b, a, 80), yes, "al revés: {a} | {b}");
        }
        // El mismo cable con el aislamiento escrito de otra forma es la misma descripción.
        for w in ["THW LS", "THWLS", "THW - LS"] {
            assert_eq!(percent(thw, &thw.replace("THW-LS", w)), 100, "{w}");
        }
        // Lo que no llega se queda fuera.
        assert!(!proposed("Clavo de 2\"", "Clavo de 2 pulgadas", 80));
    }

    #[test]
    fn each_authorized_writing_is_its_insulation() {
        for (name, writings) in [
            (I::ThwLs, &["THW-LS", "THW LS", "THWLS", "THW - LS", "THW -LS", "THW- LS", "thw-ls", "Thw  Ls"][..]),
            (I::ThhwLs, &["THHW-LS", "THHW LS", "THHWLS", "THHW - LS"]),
            (I::Thwn2, &["THWN-2", "THWN2"]),
            (I::Xhhw2, &["XHHW-2", "XHHW2"]),
            // Con el guion largo de Word, autorizadas el 27/12/2026 a las 16:30 y 16:32.
            (I::ThwLs, &["THW – LS", "THW–LS", "THW –LS", "THW– LS"]),
            (I::ThhwLs, &["THHW–LS", "THHW – LS"]),
            (I::Thwn2, &["THWN–2"]),
            (I::Xhhw2, &["XHHW–2"]),
            // Los guiones U+2010, U+2011 y U+2012, autorizados el 27/12/2026 a las 19:29.
            (I::ThwLs, &["THW\u{2010}LS", "THW\u{2011}LS", "THW\u{2012}LS", "THW \u{2011} LS"]),
            (I::ThhwLs, &["THHW\u{2010}LS", "THHW\u{2011}LS", "THHW\u{2012}LS"]),
            (I::Thwn2, &["THWN\u{2010}2", "THWN\u{2011}2", "THWN\u{2012}2"]),
            (I::Xhhw2, &["XHHW\u{2010}2", "XHHW\u{2011}2", "XHHW\u{2012}2"]),
            (I::Thw, &["THW"]),
            (I::Thhw, &["THHW"]),
            (I::Thhn, &["THHN"]),
            (I::Thwn, &["THWN"]),
            (I::Xhhw, &["XHHW"]),
            (I::Rhw, &["RHW", "(RHW)", "RHW,"]),
        ] {
            for w in writings {
                for text in [w.to_string(), format!("Cable {w} calibre 10"), format!("calibre 10 {w}")] {
                    assert_eq!(names(&text), [name], "{text}");
                    assert_eq!(unclear(&text), [], "{text}");
                }
            }
        }
        // Son distintos entre sí, en cualquiera de sus escrituras.
        for w in ["THW-LS", "THW - LS", "THW -LS", "THW- LS", "THW LS", "THWLS", "THW – LS", "THW–LS"] {
            for other in ["THW", "THHW", "THHW - LS", "THHW-LS", "THHN"] {
                assert!(read(w).contradicts(&read(other)), "{w} | {other}");
            }
            assert!(!read(w).contradicts(&read("THW-LS")));
        }
        // Lo que no se autorizó con guion corto tampoco vale con el largo, ni la raya «—».
        for w in ["THHW –LS", "THHW– LS", "THW — LS", "THW—LS", "THW – LSX"] {
            assert_eq!((names(w), unclear(w).len()), (vec![], 1), "{w}");
        }
    }

    /// Una diagonal, un punto o un guion bajo antes del 2 no es una escritura autorizada: el
    /// aislamiento no se toma por la mitad (revisión de ChatGPT de `9e251df`).
    #[test]
    fn a_two_after_a_slash_is_not_half_recognized() {
        for w in ["THWN/2", "THWN.2", "THWN_2", "XHHW/2", "thwn/2"] {
            for text in [w.to_string(), format!("{w} AWG"), format!("Cable {w} AWG rojo"), format!("calibre 10 {w}")] {
                assert_eq!((names(&text), unclear(&text)), (vec![], vec![(w.to_string(), false)]), "{text}");
                for other in ["THWN", "THWN-2", "XHHW", "XHHW-2", "THHN", "THW-LS"] {
                    assert!(!read(&text).contradicts(&read(other)), "{text} | {other}");
                    assert!(!read(other).contradicts(&read(&text)), "{other} | {text}");
                }
            }
        }
        // No se propone solo por eso: el parecido se sigue pidiendo igual.
        assert!(proposed("Cable THWN/2 rojo", "Cable THWN-2 rojo", 80));
        assert!(!proposed("Cable THWN/2 rojo", "Tubo conduit THWN-2", 80));
        // Lo autorizado y lo ambiguo siguen igual.
        for (w, own) in [
            ("THWN", I::Thwn),
            ("THWN-2", I::Thwn2),
            ("THW - LS", I::ThwLs),
            ("THW LS", I::ThwLs),
            ("THHW - LS", I::ThhwLs),
            ("XHHW 2/0", I::Xhhw),
        ] {
            assert_eq!((names(w), unclear(w)), (vec![own], vec![]), "{w}");
        }
        assert!(read("THHW - LS").contradicts(&read("THW - LS")));
        for w in ["THWN 2 AWG", "XHHW 2"] {
            let r = read(w);
            assert!(r.insulation.is_empty() && r.is_ambiguous(), "{w}");
        }
        assert_eq!(read("XHHW 2/0").measures[0].text, "calibre 2/0");
        // Una diagonal entre dos aislamientos los separa, y la de un calibre es del calibre.
        assert_eq!(names("THHN/THWN-2"), [I::Thhn, I::Thwn2]);
        assert_eq!(names("THW/THWN"), [I::Thw, I::Thwn]);
        for (w, size) in [("THWN 1/0", "calibre 1/0"), ("THWN/2/0", "calibre 2/0"), ("THWN/1/0", "calibre 1/0")] {
            assert_eq!((names(w), read(w).measures[0].text.as_str()), (vec![I::Thwn], size), "{w}");
        }
        assert_eq!((names("THHN/THWN/2"), unclear("THHN/THWN/2").len()), (vec![I::Thhn], 1));
    }

    /// Una raya o un signo menos no valen como guion: se resaltan y no descartan (precisión 1).
    #[test]
    fn a_dash_that_is_not_authorized_never_discards() {
        for dash in ['—', '\u{2015}', '\u{2212}', '\u{FF0D}', '\u{FE63}', '\u{FE58}', '\u{AD}'] {
            for (base, end) in
                [("THWN", "2"), ("XHHW", "2"), ("RHW", "2"), ("THW", "LS"), ("THHW", "LS"), ("THWN", "2/0")]
            {
                let w = format!("{base}{dash}{end}");
                let text = format!("Cable {w} rojo");
                assert_eq!((names(&text), unclear(&text)), (vec![], vec![(w.clone(), false)]), "{w}");
                for other in ["THWN-2", "XHHW-2", "THWN", "THHN", "THW-LS"] {
                    assert!(!read(&text).contradicts(&read(other)), "{w} | {other}");
                }
            }
            // Con espacios, el 2 puede ser el calibre: es la misma duda que «THWN - 2».
            for base in ["THWN", "XHHW"] {
                let w = format!("{base} {dash} 2");
                assert_eq!((names(&w), unclear(&w)), (vec![], vec![(w.clone(), true)]), "{w}");
            }
            // Como puntuación entre palabras no cambia el aislamiento.
            assert_eq!(names(&format!("Cable THWN{dash}rojo")), [Insulation::Thwn]);
        }
    }

    #[test]
    fn what_is_not_in_the_list_is_only_pointed_out() {
        for w in [
            "RHW-2",
            "THHW -LS",
            "THHW- LS",
            "THW - LSX",
            "THW-LSX",
            "THWN-2/0",
            "XHHW-2/0",
            "THW_LS",
            "X-THW",
            "THW-LS-X",
            "THWN-2-X",
        ] {
            let r = read(&format!("Cable {w} de cobre"));
            assert!(r.insulation.is_empty(), "{w}: {:?}", r.insulation);
            assert_eq!(r.unclear.len(), 1, "{w}");
            assert!(!r.is_ambiguous());
            for other in ["THW", "THHW", "THW-LS", "THHW-LS", "RHW", "THWN", "THHN"] {
                assert!(!r.contradicts(&read(other)), "{w} no descarta {other}");
            }
        }
        for w in ["THWLSX", "XTHWLS", "THWNN", "ATHW", "THW2", "DRHW"] {
            let r = read(&format!("Cable {w} de cobre"));
            assert!(r.insulation.is_empty() && r.unclear.is_empty(), "{w}: {r:?}");
        }
        // El 2/0 con guion se resalta como calibre.
        assert_eq!(read("THWN-2/0").measures[0].text, "calibre 2/0");
    }

    #[test]
    fn a_separate_two_is_ambiguous_and_two_aught_is_a_gauge() {
        for w in ["THWN 2 AWG", "XHHW 2", "THWN  2", "xhhw 2 awg", "THWN - 2"] {
            let r = read(w);
            assert!(r.insulation.is_empty() && r.is_ambiguous(), "{w}: {r:?}");
            for other in ["THWN", "THWN-2", "XHHW", "XHHW-2", "THHN", "THW-LS"] {
                assert!(!r.contradicts(&read(other)) && !read(other).contradicts(&r), "{w} | {other}");
            }
        }
        // Con otro reconocido al lado tampoco descarta.
        let r = read("Cable THHN/THWN 2 AWG");
        assert_eq!((r.insulation.len(), r.is_ambiguous()), (1, true));
        assert!(!r.contradicts(&read("Cable THW-LS")) && !read("Cable THW-LS").contradicts(&r));
        for (w, own, other) in [("THWN 2/0", I::Thwn, "THWN-2"), ("XHHW 2/0", I::Xhhw, "XHHW-2")] {
            let r = read(w);
            assert_eq!(names(w), [own]);
            assert!(!r.is_ambiguous() && r.contradicts(&read(other)) && !r.contradicts(&read(own.label())));
            assert_eq!(r.measures[0].text, "calibre 2/0");
        }
        assert_eq!(names("THWN calibre 2"), [I::Thwn]);
        assert_eq!(names("THWN-2 2/0"), [I::Thwn2]);
        assert_eq!(names("THWN-2 calibre 2"), [I::Thwn2]);
    }

    /// M1.2.8, decisión 9: con espacios junto a la diagonal, el 2 tampoco dice qué es.
    #[test]
    fn a_two_after_a_spaced_slash_is_ambiguous() {
        for base in ["THWN", "XHHW"] {
            for w in ["/ 2", "/2", "/  2", " /2 AWG", " / 2", " / 2 rojo"].map(|s| format!("{base}{s}")) {
                if w.ends_with("/2") && !w.contains(' ') {
                    continue; // pegada: es D‑171
                }
                let r = read(&w);
                assert!(r.insulation.is_empty() && r.is_ambiguous(), "{w}: {r:?}");
                for other in ["THWN", "THWN-2", "XHHW", "XHHW-2", "THHN", "THW-LS"] {
                    assert!(!r.contradicts(&read(other)) && !read(other).contradicts(&r), "{w} | {other}");
                }
            }
        }
        // Un calibre completo y dos aislamientos siguen igual.
        assert_eq!((names("THWN / 2/0"), read("THWN / 2/0").measures[0].text.as_str()), (vec![I::Thwn], "calibre 2/0"));
        assert!(read("THWN / 2/0").contradicts(&read("THWN-2")));
        assert_eq!(names("THHN / THWN-2"), [I::Thhn, I::Thwn2]);
        assert_eq!(names("THWN / 12"), [I::Thwn]);
        assert_eq!(names("THHN / 2"), [I::Thhn], "THHN no tiene la terminación -2");
    }

    /// Decisión B: solo descarta si no comparten ninguno.
    #[test]
    fn several_insulations() {
        assert_eq!(names("THW-LS/THHW-LS"), [I::ThwLs, I::ThhwLs]);
        assert_eq!(names("THHN / THWN-2"), [I::Thhn, I::Thwn2]);
        assert_eq!(names("THHW-LS THW-LS THHW-LS"), [I::ThwLs, I::ThhwLs]);
        for (a, b, apart) in [
            ("THW-LS/THHW-LS", "THW-LS", false),
            ("THHW-LS/THW-LS", "THHN", true),
            ("THHN/THWN-2", "THWN-2", false),
            ("THHN/THWN-2", "THWN", true),
            ("THHN/RHW-2", "THHN", false),
            ("THHN/RHW-2", "RHW", true),
            ("THHN", "sin decirlo", false),
        ] {
            assert_eq!(read(a).contradicts(&read(b)), apart, "{a} | {b}");
            assert_eq!(read(b).contradicts(&read(a)), apart, "{b} | {a}");
        }
        for (a, b, apart) in [
            ("Tubo pared delgada", "Tubo PARED GRUESA", true),
            ("Tubo pared delgada", "Tubo", false),
            ("Tubo pared gruesa y pared delgada", "Tubo pared delgada", false),
            ("Pared de tabique", "Tubo pared delgada", false),
        ] {
            assert_eq!(read(a).contradicts(&read(b)), apart, "{a} | {b}");
        }
    }

    #[test]
    fn measures_keep_their_unit_and_nothing_is_converted() {
        let m = |t: &str| read(t).measures.into_iter().map(|m| m.text).collect::<Vec<_>>();
        assert_eq!(m("Extensión de 10 A y 5 m"), ["10 A", "5 m"]);
        assert_eq!(m("Extensión de 5 A y 10 m"), ["5 A", "10 m"]);
        assert_eq!(m("Cable cal. 12 AWG 600V 75°C"), ["calibre 12", "600 V", "75 grados"]);
        assert_eq!(m("Cable 10 AWG, 2/0 y 250 kcmil"), ["calibre 10", "calibre 2/0", "250 kcmil"]);
        assert_eq!(m("QO 1 polo 20 A 120/240 V 10 kA"), ["1 polos", "20 A", "120/240 V", "10 kA"]);
        assert_eq!(m("Clavo de 2\" y varilla 3/8 pulg"), ["2 pulg", "3/8 pulg"]);
        assert_eq!(m("Fusible 20 A"), ["20 A"]);
        assert_eq!(m("Tubo 20 mm"), ["20 mm"]);
        assert_eq!(m("Modelo 30R, serie 5"), Vec::<String>::new());
        // El lugar es el del texto original, también con acentos.
        let t = "Extensión de 10 A";
        let r = read(t);
        assert_eq!(&t[r.measures[0].at.clone()], "10 A");
        assert_eq!(&t[r.words[0].at.clone()], "Extensión");
        let t = "Cable color cafe\u{301} THW - LS x";
        assert_eq!(read(t).words[2].text, "cafe");
        assert_eq!(read(t).colors.len(), 1);
    }

    #[test]
    fn the_percent_is_exact() {
        assert!(reaches(4, 5, 80) && !reaches(79, 99, 80) && reaches(80, 100, 80));
        assert!(reaches(7, 10, 70) && !reaches(69, 100, 70));
        assert!(reaches(9, 9, 100) && !reaches(99, 100, 100));
        assert_eq!(shared(&read("de la"), &read("cable")), None);
        // Un texto vacío o sin letras no se parece a nada.
        assert_eq!(shared(&read("..."), &read("...")), None);
    }

    /// El buscador rápido contra comparar todas con todas.
    #[test]
    fn the_groups_agree_with_comparing_every_pair() {
        // Generador fijo: siempre las mismas descripciones.
        let mut seed = 7_u64;
        let mut pick = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % n
        };
        let bits = [
            "cable",
            "de",
            "cobre",
            "THW-LS",
            "THHN",
            "THWN 2",
            "RHW-2",
            "XHHW",
            "calibre",
            "10",
            "12",
            "negro",
            "rojo",
            "pared delgada",
            "pared gruesa",
            "600 V",
            "tubo",
            "con",
            "galvanizado",
            "25 mm",
            "Condumex",
            "THHN/THWN-2",
        ];
        for round in 0..20 {
            // La mitad tiene una parte igual y un poco distinto, para que muchas se parezcan.
            let texts: Vec<String> = (0..70)
                .map(|i| {
                    let (same, n) = if i % 2 == 0 { ("tubo cobre suave liso 38 mm ", 3) } else { ("", 9) };
                    let mut own: Vec<String> = (0..pick(n + 1)).map(|_| bits[pick(bits.len())].into()).collect();
                    // Más de 64 palabras distintas, para que varias lleven la misma marca.
                    own.extend((0..pick(3)).map(|_| format!("pieza{}", pick(150))));
                    format!("{same}{}", own.join(" "))
                })
                .collect();
            let r: Vec<Reading> = texts.iter().map(|t| read(t)).collect();
            let corpus = Corpus::new(r.iter());
            let alike = |a: usize, b: usize, p| {
                shared(&r[a], &r[b]).is_some_and(|(c, u)| reaches(c, u, p)) && !r[a].contradicts(&r[b])
            };
            for percent in [70, 80, 93, 100] {
                let groups = corpus.groups(percent, |_| true).unwrap();
                assert_eq!(groups, one_by_one(&corpus, |a, b| alike(a, b, percent)));
                for g in &groups {
                    assert!(g.len() > 1 && g.windows(2).all(|w| w[0] < w[1]), "{g:?}");
                    for (k, a) in g.iter().enumerate() {
                        assert!(k == 0 || alike(g[0], *a, percent), "vuelta {round}: {} | {}", texts[g[0]], texts[*a]);
                        assert!(g.iter().all(|b| !r[*a].contradicts(&r[*b])));
                    }
                }
                for (a, text) in texts.iter().enumerate() {
                    let all: Vec<usize> = (0..r.len()).filter(|b| *b != a && alike(a, *b, percent)).collect();
                    assert_eq!(corpus.near(a, percent), all, "{}", text);
                    // Nadie que tenga una parecida se queda sin salir.
                    assert_eq!(!all.is_empty(), groups.iter().any(|g| g.contains(&a)), "{}", text);
                }
            }
        }
    }

    /// Los mismos grupos, comparando cada una con todas las que le siguen.
    fn one_by_one(corpus: &Corpus, alike: impl Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
        let (n, mut placed, mut out) = (corpus.words.len(), BTreeSet::new(), Vec::new());
        for a in 0..n {
            let like: Vec<usize> =
                (a + 1..n).filter(|b| alike(a, *b) && !(placed.contains(&a) && placed.contains(b))).collect();
            let groups = corpus.apart(a, &like);
            placed.extend(groups.iter().flatten().copied());
            out.extend(groups);
        }
        out
    }

    #[test]
    fn the_least_shared_words_are_the_first_that_reach() {
        for percent in 1..=100 {
            for both in 1..300 {
                let first = (0..=both).find(|c| reaches(*c, both - c, percent)).unwrap();
                assert_eq!(least(both, percent), first, "{both} palabras al {percent} %");
            }
        }
    }

    #[test]
    fn it_stops_when_asked() {
        let r = vec![read("cable de cobre calibre 10"); 600];
        let c = Corpus::new(r.iter());
        assert_eq!(c.groups(80, |_| true).unwrap().len(), 1);
        for stop in [0, 1, 300, 599] {
            assert_eq!(c.groups(80, |i| i < stop), None);
        }
        assert_eq!(Corpus::new([].iter()).groups(80, |_| true), Some(vec![]));
    }

    #[test]
    fn what_does_not_say_its_insulation_goes_with_each_one_apart() {
        let r = ["cobre 600 V calibre 10 AWG suave cable", "THHN", "THWN", "THHN", "THWN 2"].map(|x| {
            read(
                &format!("cable de cobre suave 600 V calibre 10 AWG {x}")
                    .replace(" cobre 600 V calibre 10 AWG suave cable", ""),
            )
        });
        let groups = Corpus::new(r.iter()).groups(75, |_| true).unwrap();
        assert_eq!(groups, [vec![0, 1, 3, 4], vec![0, 2]]);
    }
}
