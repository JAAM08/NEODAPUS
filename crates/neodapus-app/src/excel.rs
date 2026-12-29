//! Lo que Excel deja en una celda y no es un dato, y las claves que pudo cambiar (RN‑07f y
//! RN‑07g). Son protecciones propias de NEODAPUS [P]: solo avisan o rechazan, nunca corrigen.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use neodapus_domain::{Catalog, ResourceKind, norm_v1};

/// Los valores de error que se reconocen, en español y en inglés. Cada uno está escrito así
/// en la ayuda de Microsoft, leída el 29/12/2026 (las páginas, en la bitácora D‑196). Uno
/// nuevo se agrega solo si se comprueba ahí.
pub const ERRORS: [&str; 35] = [
    // Función TIPO.DE.ERROR / ERROR.TYPE.
    "#N/D",
    "#N/A",
    "#¿NOMBRE?",
    "#NAME?",
    "#¡NULO!",
    "#NULL!",
    "#¡NUM!",
    "#NUM!",
    "#¡REF!",
    "#REF!",
    "#¡VALOR!",
    "#VALUE!",
    "#¡DIV/0!",
    "#DIV/0!",
    "#OBTENIENDO_DATOS",
    "#GETTING_DATA",
    // Los de Excel moderno, cada uno en su página. Microsoft escribe algunos de varias maneras.
    "#¡DESBORDAMIENTO!",
    "#DESBORDAMIENTO!",
    "#SPILL!",
    "#CALC!",
    "#¡CAMPO!",
    "#CAMPO!",
    "#FIELD!",
    "#CONECTAR!",
    "#CONNECT!",
    "#DESCONOCIDO!",
    "#UNKNOWN!",
    "#¡BLOQUEADO!",
    "#BLOCKED!",
    "#¡OCUPADO!",
    "#OCUPADO!",
    "#OCUPADO",
    "#BUSY!",
    "#PYTHON!",
    "#TIMEOUT!",
];

/// Cuántos # seguidos ya son una columna angosta y no un texto.
const HASHES: usize = 4;

/// Por qué esa celda no trae un dato, si Excel dejó ahí un error. Cuenta la celda completa,
/// sin los espacios de afuera: dentro de un texto más largo no es un error.
pub fn error_in(cell: &str) -> Option<&'static str> {
    let text = cell.trim();
    if text.len() >= HASHES && text.bytes().all(|b| b == b'#') {
        return Some("en Excel el dato no cabía en la columna: ensánchela y vuelva a copiar");
    }
    if !text.starts_with('#') {
        return None;
    }
    let text = text.to_uppercase();
    ERRORS.contains(&text.as_str()).then_some("es un error de Excel y no un dato")
}

const MONTHS: [[&str; 4]; 12] = [
    ["ene", "enero", "jan", "january"],
    ["feb", "febrero", "feb", "february"],
    ["mar", "marzo", "mar", "march"],
    ["abr", "abril", "apr", "april"],
    ["may", "mayo", "may", "may"],
    ["jun", "junio", "jun", "june"],
    ["jul", "julio", "jul", "july"],
    ["ago", "agosto", "aug", "august"],
    ["sep", "septiembre", "sept", "september"],
    ["oct", "octubre", "oct", "october"],
    ["nov", "noviembre", "nov", "november"],
    ["dic", "diciembre", "dec", "december"],
];

fn month(text: &str) -> Option<u32> {
    let t = text.trim_end_matches('.').to_lowercase();
    MONTHS.iter().position(|m| m.contains(&t.as_str())).map(|i| i as u32 + 1)
}

/// Un número de una o dos cifras.
fn short(text: &str) -> Option<u32> {
    let ok = matches!(text.len(), 1 | 2) && text.bytes().all(|b| b.is_ascii_digit());
    text.parse().ok().filter(|_| ok)
}

fn year(text: &str) -> Option<i32> {
    let ok = text.len() == 4 && text.bytes().all(|b| b.is_ascii_digit());
    text.parse().ok().filter(|y| ok && (1900..=2099).contains(y))
}

fn is_day(day: u32, month: u32) -> bool {
    NaiveDate::from_ymd_opt(2024, month, day).is_some()
}

/// Qué día y mes puede decir un texto que claramente es una fecha. `None` si no lo parece:
/// ante la duda no se dice nada. Una que Excel ya guardó como número no se puede reconocer.
///
/// Claras son: con año de cuatro cifras, con el mes en letra, o día/mes/año con diagonales.
/// «01-02-03» puede ser una clave por niveles y «MAR-26» la clave de un marco: no cuentan.
fn date_like(code: &str) -> Option<Vec<(u32, u32)>> {
    let code = code.trim();
    let slash = code.contains('/');
    let parts: Vec<&str> = code.split(if slash { '/' } else { '-' }).collect();
    let both = |a: u32, b: u32| -> Option<Vec<(u32, u32)>> {
        let v: Vec<_> = [(a, b), (b, a)].into_iter().filter(|(d, m)| is_day(*d, *m)).collect();
        (!v.is_empty()).then_some(v)
    };
    match parts[..] {
        // 3-ago, 03-Aug.
        [d, m] if short(d).is_some() && month(m).is_some() => {
            let (d, m) = (short(d)?, month(m)?);
            is_day(d, m).then(|| vec![(d, m)])
        }
        // mar-26, Mar-26 y mar-2026: así enseña Excel un mes con su año, nunca en mayúsculas.
        [m, y] if month(m).is_some() && m[1..].chars().all(|c| !c.is_uppercase()) => {
            let two = y.len() == 2 && short(y).is_some();
            (two || year(y).is_some()).then(Vec::new)
        }
        // 03-ago-26, 3-Aug-2026.
        [d, m, y] if month(m).is_some() => {
            let (d, m) = (short(d)?, month(m)?);
            ((short(y).is_some() || year(y).is_some()) && is_day(d, m)).then(|| vec![(d, m)])
        }
        // 2026-08-03 y 2026/08/03.
        [y, m, d] if year(y).is_some() => {
            let (d, m) = (short(d)?, short(m)?);
            is_day(d, m).then(|| vec![(d, m)])
        }
        // 03/08/2026, 03-08-2026 y 03/08/26.
        [a, b, y] if year(y).is_some() || (slash && y.len() == 2 && short(y).is_some()) => both(short(a)?, short(b)?),
        _ => None,
    }
}

/// Los días y meses que Excel leería en una clave como «3/8» o «MAR-1».
fn read_as_date(code: &str) -> Vec<(u32, u32)> {
    let parts: Vec<&str> = code.trim().split(['/', '-']).collect();
    let [a, b] = parts[..] else { return Vec::new() };
    let all = match (short(a), short(b), month(a), month(b)) {
        (Some(a), Some(b), ..) => vec![(a, b), (b, a)],
        (Some(d), _, _, Some(m)) | (_, Some(d), Some(m), _) => vec![(d, m)],
        _ => Vec::new(),
    };
    all.into_iter().filter(|(d, m)| is_day(*d, *m)).collect()
}

/// Un número como lo deja Excel: sin ceros de más a la izquierda. `None` si no es un número.
fn without_zeros(code: &str) -> Option<String> {
    let (whole, rest) = code.split_once('.').map_or((code, None), |(a, b)| (a, Some(b)));
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || rest.is_some_and(|r| !digits(r)) {
        return None;
    }
    let kept = whole.trim_start_matches('0');
    let kept = if kept.is_empty() { "0" } else { kept };
    Some(rest.map_or(kept.to_string(), |r| format!("{kept}.{r}")))
}

/// Las claves del catálogo que Excel habría cambiado, por lo que habría dejado en su lugar.
/// Solo sirve para avisar: «1» y «001» son claves distintas y ninguna se toma por la otra.
#[derive(Default)]
pub struct CodeHints {
    zeros: BTreeMap<(ResourceKind, String), Vec<String>>,
    dates: BTreeMap<(ResourceKind, (u32, u32)), Vec<String>>,
}

impl CodeHints {
    pub fn of(catalog: &Catalog) -> Self {
        let mut out = Self::default();
        for r in catalog.resources.all() {
            let norm = norm_v1(&r.code);
            if let Some(short) = without_zeros(&norm).filter(|s| *s != norm) {
                out.zeros.entry((r.kind, short)).or_default().push(r.code.clone());
            }
            for at in read_as_date(&norm) {
                let codes = out.dates.entry((r.kind, at)).or_default();
                if codes.last() != Some(&r.code) {
                    codes.push(r.code.clone());
                }
            }
        }
        out
    }

    /// Lo que conviene revisar de una clave que llegó, antes de aplicarla. Dice la que llegó y
    /// la que ya existe y se le parece.
    pub fn notice(&self, kind: ResourceKind, code: &str) -> Option<String> {
        let code = code.trim();
        let norm = norm_v1(code);
        let shown = |codes: &[String]| {
            let some = codes.iter().take(3).map(|c| format!("«{c}»")).collect::<Vec<_>>().join(", ");
            if codes.len() > 3 { format!("{some}…") } else { some }
        };
        if let Some(codes) = self.zeros.get(&(kind, norm.clone())) {
            let verb = if codes.len() == 1 { "existe" } else { "existen" };
            return Some(format!(
                "la clave llegó como «{code}» y ya {verb} {}: Excel quita los ceros de la izquierda. Son claves \
                 distintas; revise cuál es",
                shown(codes)
            ));
        }
        let mut alike: Vec<String> = Vec::new();
        for at in date_like(code)? {
            for c in self.dates.get(&(kind, at)).into_iter().flatten().filter(|c| norm_v1(c) != norm) {
                if !alike.contains(c) {
                    alike.push(c.clone());
                }
            }
        }
        let known = if alike.is_empty() { String::new() } else { format!(" y ya existe {}", shown(&alike)) };
        Some(format!(
            "la clave llegó como «{code}», que parece una fecha{known}: Excel cambia por fechas claves como «3/8». \
             Revise si es la que debe ser"
        ))
    }
}

#[cfg(test)]
mod tests {
    use neodapus_domain::Resource;

    use super::*;

    /// Cada error, en español e inglés: completo, con espacios afuera y en minúsculas.
    #[test]
    fn each_error_is_recognized_only_as_a_whole_cell() {
        for e in ERRORS {
            for cell in [e.to_string(), format!("  {e}\u{a0} "), e.to_lowercase()] {
                assert!(error_in(&cell).is_some(), "{cell}");
            }
            for cell in [format!("Cable {e}"), format!("{e} en una descripción"), format!("{e}{e}"), e[1..].to_string()]
            {
                assert!(error_in(&cell).is_none(), "{cell}");
            }
        }
        let unique: std::collections::BTreeSet<_> = ERRORS.iter().collect();
        assert_eq!(unique.len(), ERRORS.len());
    }

    #[test]
    fn four_or_more_hashes_alone_are_a_narrow_column() {
        for n in 4..=40 {
            assert!(error_in(&"#".repeat(n)).is_some_and(|w| w.contains("no cabía")), "{n}");
        }
        assert!(error_in(" ########  ").is_some());
        for ok in ["", "#", "##", "###", "Cable ####", "MAT-####-01", "#### pza", "## ##", "#1", "#hashtag", "#12 AWG"]
        {
            assert!(error_in(ok).is_none(), "{ok}");
        }
    }

    fn hints(codes: &[&str]) -> CodeHints {
        let mut c = Catalog::default();
        for code in codes {
            c.resources.add(Resource::new(crate::ids::new_uid(), ResourceKind::Material, *code, "x", "m")).unwrap();
        }
        CodeHints::of(&c)
    }

    #[test]
    fn a_code_that_lost_its_zeros_is_told_with_the_one_it_looks_like() {
        let h = hints(&["001", "1", "0", "000", "0.50", "02", "007-A", "15", "ABC"]);
        let of = |code: &str| h.notice(ResourceKind::Material, code);
        for (code, like) in [("1", "«001»"), (" 1 ", "«001»"), ("0", "«000»"), ("2", "«02»")] {
            let said = of(code).unwrap_or_else(|| panic!("{code}"));
            assert!(said.contains(like) && said.contains(&format!("«{}»", code.trim())), "{said}");
        }
        // La que llega completa, la que no se parece a ninguna y la que no es un número.
        for code in ["001", "15", "3", "100", "7-A", "007-A", "ABC", "0.50", ""] {
            assert_eq!(of(code), None, "{code}");
        }
        assert_eq!(h.notice(ResourceKind::Labor, "1"), None, "la clave es única en cada naturaleza");
    }

    #[test]
    fn a_code_written_as_a_date_is_told() {
        let h = hints(&["3/8", "MAR-1", "10-2"]);
        let of = |code: &str| h.notice(ResourceKind::Material, code);
        for (code, like) in [
            ("03-ago", "«3/8»"),
            ("08-mar", "«3/8»"),
            ("3-Aug", "«3/8»"),
            ("03/08/2026", "«3/8»"),
            ("08/03/26", "«3/8»"),
            ("2026-08-03", "«3/8»"),
            ("01-mar", "«MAR-1»"),
            ("1-mar-26", "«MAR-1»"),
            ("10-feb", "«10-2»"),
        ] {
            let said = of(code).unwrap_or_else(|| panic!("{code}"));
            assert!(said.contains(like) && said.contains(&format!("«{code}»")), "{code}: {said}");
        }
        for code in ["25-dic", "mar-26", "Mar-26", "mar-2026", "31/12/2025"] {
            assert!(of(code).is_some_and(|s| !s.contains("ya existe")), "{code}");
        }
        // No son claramente una fecha, o Excel no las deja así.
        for code in [
            "3/8",
            "MAR-1",
            "MAR-26",
            "10-2",
            "01-02-03",
            "1.2.3",
            "45872",
            "30-feb",
            "99/99/2026",
            "12-13-14",
            "MAT-001",
            "2026",
            "3-8-20",
            "1/2/3",
        ] {
            assert_eq!(of(code), None, "{code}");
        }
    }
}
