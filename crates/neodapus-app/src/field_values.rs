//! Lo que se escribe o se pega en un campo personalizado del catálogo, y cómo se enseña
//! (`docs/DISEÑO_M1.2.md` §5.12 y `docs/PLAN_M1.2.8.md`, secciones 4.2 a 4.7).
//!
//! La regla que cuida: lo que se puede leer de dos formas no se adivina. En lo pegado, una
//! fecha como 01/02/2026 y un porcentaje como 0.125 sin su signo quedan como
//! [`CellReading::Choose`] hasta que el usuario elija, celda por celda.

use chrono::{Datelike, NaiveDate};
use neodapus_domain::fields::clean_text;
use neodapus_domain::money::group_thousands;
use neodapus_domain::text::fold;
use neodapus_domain::{
    CurrencySet, FieldFormat, Percent, Quantity, ResourceField, ResourceFieldKind, ResourceValue, RoundingStrategy,
};
use rust_decimal::Decimal;

use crate::paste_columns::{only_currency, words_of};
use crate::resources::parse_date;

/// Una de las dos lecturas de una celda.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub value: ResourceValue,
    /// Como se enseña: «1 de febrero de 2026», «12.5%».
    pub text: String,
}

/// Qué duda tiene una celda.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ambiguity {
    /// Día/mes o mes/día.
    Date,
    /// Un porcentaje o una fracción de 1.
    Percent,
}

impl Ambiguity {
    /// Cómo se nombra cada una de las dos lecturas para toda la columna.
    pub fn options(self) -> [&'static str; 2] {
        match self {
            Self::Date => ["Son día/mes", "Son mes/día"],
            Self::Percent => ["Son porcentajes", "Son fracciones, multiplicar por 100"],
        }
    }
}

/// Lo que dice una celda pegada en un campo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CellReading {
    /// Vacía: no borra lo que había (D‑121).
    Empty,
    Value {
        value: ResourceValue,
        /// Algo que conviene ver antes de aceptar.
        note: Option<String>,
        /// Trae «$», que no dice de qué moneda es.
        bare_sign: bool,
    },
    /// Se puede leer de dos formas. La primera es día/mes, o el porcentaje tal cual.
    Choose {
        about: Ambiguity,
        options: [Reading; 2],
    },
    Invalid(String),
}

const MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// «1 de febrero de 2026».
pub fn long_date(d: NaiveDate) -> String {
    format!("{} de {} de {}", d.day(), MONTHS[d.month0() as usize], d.year())
}

/// Lee lo que el usuario escribe en la ficha o en la celda. Un porcentaje se entiende como
/// se escribe: 12.5 y 12.5% son lo mismo, y 0.125 es 0.125%. Vacío quita el valor.
pub fn read_typed(f: &ResourceField, set: &CurrencySet, text: &str) -> Result<Option<ResourceValue>, String> {
    let value = match read(f, set, text) {
        CellReading::Empty => return Ok(None),
        CellReading::Value { value, .. } => value,
        CellReading::Choose { options: [first, _], .. } => first.value,
        CellReading::Invalid(why) => return Err(why),
    };
    f.check_new_value(&value).map_err(|e| e.to_string())?;
    Ok(Some(value))
}

/// Lee una celda pegada. Lo que da ya cumple las reglas del campo.
pub fn read_pasted(f: &ResourceField, set: &CurrencySet, text: &str) -> CellReading {
    let reading = read(f, set, text);
    let checked = match &reading {
        CellReading::Value { value, .. } => f.check_new_value(value),
        CellReading::Choose { options, .. } => options.iter().try_for_each(|o| f.check_new_value(&o.value)),
        _ => return reading,
    };
    match checked {
        Ok(()) => reading,
        Err(e) => CellReading::Invalid(e.to_string()),
    }
}

fn plain(value: ResourceValue) -> CellReading {
    CellReading::Value { value, note: None, bare_sign: false }
}

fn read(f: &ResourceField, set: &CurrencySet, text: &str) -> CellReading {
    let t = text.trim();
    // Un nulo o un control no son un espacio: se leen como texto y se rechazan ahí.
    if t.is_empty() {
        return CellReading::Empty;
    }
    let number = |r: Result<Decimal, neodapus_domain::ParseNumberError>| match r {
        Ok(n) => plain(ResourceValue::Number(n)),
        Err(e) => CellReading::Invalid(e.to_string()),
    };
    match (f.kind, &f.format) {
        (ResourceFieldKind::Formula, _) => CellReading::Invalid(format!("«{}» es calculado", f.name)),
        (ResourceFieldKind::Text, _) => plain(ResourceValue::Text(clean_text(text))),
        (ResourceFieldKind::Flag, _) => match fold(t).as_str() {
            "si" | "s" | "verdadero" | "true" => plain(ResourceValue::Flag(true)),
            "no" | "n" | "falso" | "false" => plain(ResourceValue::Flag(false)),
            _ => CellReading::Invalid(format!("«{t}» no es Sí ni No")),
        },
        (ResourceFieldKind::Date, _) => read_date(t),
        (ResourceFieldKind::Number, FieldFormat::Percent) => read_percent(t),
        (ResourceFieldKind::Number, FieldFormat::Currency) => read_amount(f, set, t),
        (ResourceFieldKind::Number, _) => number(t.parse::<Quantity>().map(|q| q.0)),
    }
}

/// Una fecha con año de cuatro cifras. Si el día y el mes se pueden cambiar de lugar y dan
/// otra fecha, tiene dos lecturas.
fn read_date(t: &str) -> CellReading {
    if t.len() == 10
        && t.as_bytes()[4] == b'-'
        && let Ok(d) = NaiveDate::parse_from_str(t, "%Y-%m-%d")
    {
        return plain(ResourceValue::Date(d));
    }
    let day_first = parse_date(t).ok();
    let swapped = t.splitn(3, '/').collect::<Vec<_>>();
    let month_first = match swapped.as_slice() {
        [a, b, c] => parse_date(&format!("{b}/{a}/{c}")).ok(),
        _ => None,
    };
    let one = |d: NaiveDate, note: bool| CellReading::Value {
        value: ResourceValue::Date(d),
        note: note.then(|| format!("Se lee {}", long_date(d))),
        bare_sign: false,
    };
    match (day_first, month_first) {
        (Some(a), Some(b)) if a != b => CellReading::Choose {
            about: Ambiguity::Date,
            options: [a, b].map(|d| Reading { value: ResourceValue::Date(d), text: long_date(d) }),
        },
        (Some(d), _) => one(d, false),
        (None, Some(d)) => one(d, true),
        (None, None) => CellReading::Invalid(format!(
            "«{t}» no es una fecha que se pueda leer con seguridad; escriba día/mes/año con el año completo"
        )),
    }
}

/// Un porcentaje. Sin su signo y entre −1 y 1, sin contar el cero, puede ser una fracción:
/// Excel guarda 12.5% como 0.125.
fn read_percent(t: &str) -> CellReading {
    let n = match t.parse::<Percent>() {
        Ok(p) => p.0,
        Err(e) => return CellReading::Invalid(e.to_string()),
    };
    let value = |n: Decimal| ResourceValue::Number(n);
    if !t.contains('%') && !n.is_zero() && n.abs() <= Decimal::ONE {
        let as_percent = Reading { value: value(n), text: format!("{}%", n.normalize()) };
        let whole = (n * Decimal::ONE_HUNDRED).normalize();
        let as_fraction = Reading { value: value(whole), text: format!("{whole}%") };
        return CellReading::Choose { about: Ambiguity::Percent, options: [as_percent, as_fraction] };
    }
    let note = (n.abs() > Decimal::ONE_HUNDRED).then(|| format!("Es más de 100% ({}%)", n.normalize()));
    CellReading::Value { value: value(n), note, bare_sign: false }
}

/// Un importe en la moneda del campo. Otra moneda se rechaza: no se convierte.
fn read_amount(f: &ResourceField, set: &CurrencySet, t: &str) -> CellReading {
    let is_number = |c: char| c.is_ascii_digit() || ".,".contains(c);
    let (Some(start), Some(end)) = (t.find(is_number), t.rfind(is_number)) else {
        return CellReading::Invalid(format!("«{t}» no es un importe"));
    };
    let (before, digits, after) = (&t[..start], &t[start..=end], &t[end + 1..]);
    // El signo menos va una vez y antes del número: «-5», «-$5» o «$-5».
    let signs = before.matches('-').count();
    if signs > 1 || after.contains('-') {
        return CellReading::Invalid(format!("«{t}» no es un importe"));
    }
    let words = format!("{} {after}", before.replace('-', " "));
    // Junto al número solo va su moneda. «(1,250.00 MXN)» es un negativo de Excel: leerlo sin
    // sus paréntesis le quitaría el signo.
    if words.contains(['(', ')']) {
        return CellReading::Invalid(format!("«{t}» trae paréntesis; si es negativo, escríbalo con el signo menos"));
    }
    let sign = |c: char| c.is_alphabetic() || c.is_whitespace() || "$€£¥".contains(c);
    let unit = words.split_whitespace().any(|w| ["x", "por", "per", "cada", "c"].contains(&w.to_lowercase().as_str()));
    if unit || !words.chars().all(sign) {
        return CellReading::Invalid(format!("«{t}» no es un importe"));
    }
    let n = match digits.parse::<Quantity>() {
        Ok(q) if signs == 1 => -q.0,
        Ok(q) => q.0,
        Err(e) => return CellReading::Invalid(e.to_string()),
    };
    let bare_sign = words.trim() == "$";
    if !words.trim().is_empty() && !bare_sign {
        match only_currency(&words, set) {
            Some(c) if c.trim().eq_ignore_ascii_case(&f.currency) => {}
            Some(c) => {
                return CellReading::Invalid(format!(
                    "«{t}» está en {c} y el campo es de {}; no se convierte",
                    f.currency
                ));
            }
            None => return CellReading::Invalid(format!("«{t}» no es un importe")),
        }
    }
    CellReading::Value { value: ResourceValue::Number(n), note: None, bare_sign }
}

/// `true` si un número solo se puede leer con la configuración de otra región: «1.234,50» o
/// «12,5». Con uno así se detiene la columna completa, porque los demás también podrían
/// leerse mal.
pub fn is_foreign_number(text: &str) -> bool {
    let kept: String = text.chars().filter(|c| c.is_ascii_digit() || ".,".contains(*c)).collect();
    let letters = text.chars().any(char::is_alphabetic) && words_of(text).iter().any(|w| w.len() > 4);
    if letters || !kept.starts_with(|c: char| c.is_ascii_digit()) || text.contains('/') {
        return false;
    }
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    match kept.rsplit_once(',') {
        // «1.234,50»: el punto separa miles y la coma, decimales.
        Some((whole, cents)) if whole.contains('.') => {
            let mut groups = whole.split('.');
            groups.next().is_some_and(|g| digits(g) && g.len() <= 3)
                && groups.all(|g| digits(g) && g.len() == 3)
                && digits(cents)
        }
        // «12,5», «1234,50» y «0,125»: la coma no separa miles.
        Some((whole, cents)) => {
            digits(whole) && digits(cents) && (cents.len() != 3 || whole.len() > 3 || whole.starts_with('0'))
        }
        // «1.234.567»: más de un punto.
        None => {
            let groups: Vec<&str> = kept.split('.').collect();
            groups.len() > 2 && groups[1..].iter().all(|g| digits(g) && g.len() == 3)
        }
    }
}

/// El valor como se ve en la lista y en la ficha.
pub fn shown(f: &ResourceField, v: &ResourceValue, rounding: RoundingStrategy) -> String {
    match v {
        ResourceValue::Text(t) => t.clone(),
        ResourceValue::Flag(b) => if *b { "Sí" } else { "No" }.into(),
        ResourceValue::Date(d) => d.format("%d/%m/%Y").to_string(),
        ResourceValue::Number(n) => shown_number(f, *n, rounding),
    }
}

/// Un número o el resultado de un calculado, con su formato. La moneda siempre va con su
/// código, nunca con «$» solo.
pub fn shown_number(f: &ResourceField, n: Decimal, rounding: RoundingStrategy) -> String {
    let text = group_thousands(n, f.decimals, rounding);
    match &f.format {
        // Sin perder decimales: 12.125 en un campo de dos no se enseña como 12.13%.
        FieldFormat::Percent => {
            let exact = n.normalize();
            if exact.scale() > f.decimals { format!("{exact}%") } else { format!("{text}%") }
        }
        FieldFormat::Currency => format!("{text} {}", f.currency),
        _ => text,
    }
}

/// El valor como se escribe para editarlo: completo, sin separadores ni moneda.
pub fn edit_text(f: &ResourceField, v: &ResourceValue) -> String {
    match v {
        ResourceValue::Number(n) if f.format == FieldFormat::Percent => format!("{}%", n.normalize()),
        ResourceValue::Number(n) => n.normalize().to_string(),
        v => shown(f, v, RoundingStrategy::default()),
    }
}

/// El valor como sale hacia Excel. Un porcentaje lleva su signo, para que Excel no lo
/// multiplique por 100; un importe va sin símbolo y su moneda, en el encabezado.
pub fn excel_text(f: &ResourceField, v: &ResourceValue) -> String {
    edit_text(f, v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_domain::Currency;
    use rust_decimal_macros::dec;

    fn field(kind: ResourceFieldKind) -> ResourceField {
        ResourceField::new(None, "Dato", kind)
    }
    fn percent() -> ResourceField {
        ResourceField { format: FieldFormat::Percent, ..field(ResourceFieldKind::Number) }
    }
    fn money(code: &str) -> ResourceField {
        ResourceField { format: FieldFormat::Currency, currency: code.into(), ..field(ResourceFieldKind::Number) }
    }
    fn set() -> CurrencySet {
        CurrencySet { foreign: Some(Currency::described("USD", dec!(0.05))), ..CurrencySet::default() }
    }
    fn paste(f: &ResourceField, t: &str) -> CellReading {
        read_pasted(f, &set(), t)
    }
    fn number(r: CellReading) -> Decimal {
        match r {
            CellReading::Value { value: ResourceValue::Number(n), .. } => n,
            other => panic!("{other:?}"),
        }
    }
    fn day(y: i32, m: u32, d: u32) -> ResourceValue {
        ResourceValue::Date(NaiveDate::from_ymd_opt(y, m, d).unwrap())
    }

    /// CE‑05a a CE‑05c, una celda a la vez.
    #[test]
    fn a_percentage_without_its_sign_between_minus_one_and_one_is_asked() {
        let p = percent();
        for (t, n) in [
            ("12.5%", dec!(12.5)),
            ("12.5", dec!(12.5)),
            ("0.125%", dec!(0.125)),
            ("125%", dec!(125)),
            ("0", dec!(0)),
            ("0.00", dec!(0)),
            ("3", dec!(3)),
            ("1.01", dec!(1.01)),
            ("1%", dec!(1)),
            ("-12.5", dec!(-12.5)),
        ] {
            assert_eq!(number(paste(&p, t)), n, "{t}");
        }
        for (t, a, b) in [
            ("0.125", "0.125%", "12.5%"),
            ("0.5", "0.5%", "50%"),
            ("-0.25", "-0.25%", "-25%"),
            ("1", "1%", "100%"),
            ("-1", "-1%", "-100%"),
        ] {
            let CellReading::Choose { about: Ambiguity::Percent, options } = paste(&p, t) else { panic!("{t}") };
            assert_eq!([options[0].text.as_str(), options[1].text.as_str()], [a, b]);
        }
        assert!(matches!(paste(&p, "125%"), CellReading::Value { note: Some(_), .. }));
        assert!(matches!(paste(&p, "abc"), CellReading::Invalid(_)));
        // En la ficha se entiende como se escribe.
        assert_eq!(read_typed(&p, &set(), "0.125"), Ok(Some(ResourceValue::Number(dec!(0.125)))));
        assert!(matches!(paste(&field(ResourceFieldKind::Number), "12.5%"), CellReading::Invalid(_)));
    }

    /// CE‑01, CE‑04 y la tabla de fechas de la sección 4.7.
    #[test]
    fn a_date_with_two_readings_is_asked_and_one_with_none_is_rejected() {
        let f = field(ResourceFieldKind::Date);
        let CellReading::Choose { about: Ambiguity::Date, options } = paste(&f, "01/02/2026") else { panic!() };
        assert_eq!(options[0], Reading { value: day(2026, 2, 1), text: "1 de febrero de 2026".into() });
        assert_eq!(options[1], Reading { value: day(2026, 1, 2), text: "2 de enero de 2026".into() });
        for (t, d) in [
            ("2026-02-01", day(2026, 2, 1)),
            ("25/01/2026", day(2026, 1, 25)),
            ("01/25/2026", day(2026, 1, 25)),
            ("05/05/2026", day(2026, 5, 5)),
        ] {
            assert!(matches!(paste(&f, t), CellReading::Value { value, .. } if value == d), "{t}");
        }
        for t in ["31/04/2026", "01/02/26", "46054", "2026-2-1", "ayer", "01-02-2026", "29/02/2026"] {
            assert!(matches!(paste(&f, t), CellReading::Invalid(_)), "{t}");
        }
        assert_eq!(read_typed(&f, &set(), "01/02/2026"), Ok(Some(day(2026, 2, 1))), "en la ficha es día/mes/año");
    }

    #[test]
    fn an_amount_in_another_currency_never_enters() {
        let mxn = money("MXN");
        for (t, n) in [("1,250.50", dec!(1250.50)), ("1,250 MXN", dec!(1250)), ("MXN 5", dec!(5)), ("-$5", dec!(-5))] {
            assert_eq!(number(paste(&mxn, t)), n, "{t}");
        }
        let bad = ["1,250 USD", "US$ 45", "45 dólares", "€5", "5%", "5 kg", "$", "abc", "--5", "5-", "5 5"];
        // CE‑05g: un negativo de Excel entre paréntesis no pierde su signo; ni pasa lo que no es
        // la moneda, aunque la moneda venga junto.
        let around = [
            "(1,250.00 MXN)",
            "(MXN 1,250.00)",
            "($1,250.00)",
            "(1,250.00)",
            "MXN (1,250.00)",
            "($1,250.00 MXN)",
            "+5 MXN",
            "5 MXN/m",
            "MXN/5",
            "5 x MXN",
            "2x5 MXN",
            "5 MXN x pza",
            "5 MXN por pieza",
            "[5 MXN]",
            "~5 MXN",
            "5% MXN",
            "*5 MXN",
            "MXN 5!",
            "5 MXN?",
        ];
        for t in bad.into_iter().chain(around) {
            assert!(matches!(paste(&mxn, t), CellReading::Invalid(_)), "{t}");
        }
        assert_eq!(number(paste(&money("USD"), "US$ 45")), dec!(45));
        assert!(matches!(paste(&mxn, "$1,250"), CellReading::Value { bare_sign: true, .. }));
        assert!(matches!(paste(&mxn, "1,250"), CellReading::Value { bare_sign: false, .. }));
        assert!(matches!(paste(&field(ResourceFieldKind::Number), "$5"), CellReading::Invalid(_)));
    }

    #[test]
    fn numbers_of_another_region_are_recognized() {
        for t in ["1.234,50", "12,5", "1234,50", "1.234.567", "1.234,5", "12,5 MXN", "0,125"] {
            assert!(is_foreign_number(t), "{t}");
        }
        for t in ["1,234.50", "12.5", "1,234", "1,234,567", "1.234", "$1,250.00", "", "abc", "01/02/2026", "THHN, 90"] {
            assert!(!is_foreign_number(t), "{t}");
        }
    }

    #[test]
    fn empty_no_zero_and_nothing_are_different() {
        let set = set();
        let flag = field(ResourceFieldKind::Flag);
        assert_eq!(read_typed(&flag, &set, "No"), Ok(Some(ResourceValue::Flag(false))));
        assert_eq!(read_typed(&flag, &set, " sí "), Ok(Some(ResourceValue::Flag(true))));
        assert_eq!(read_typed(&flag, &set, " "), Ok(None));
        assert!(read_typed(&flag, &set, "quizá").is_err());
        assert_eq!(read_typed(&money("MXN"), &set, "0"), Ok(Some(ResourceValue::Number(dec!(0)))));
    }

    #[test]
    fn what_is_shown_always_says_its_unit() {
        let r = RoundingStrategy::default();
        let n = |x| ResourceValue::Number(x);
        assert_eq!(shown(&money("USD"), &n(dec!(1250)), r), "1,250.00 USD");
        assert_eq!(shown(&percent(), &n(dec!(12.5)), r), "12.50%");
        assert_eq!(shown(&percent(), &n(dec!(12.125)), r), "12.125%");
        assert_eq!(excel_text(&percent(), &n(dec!(12.5))), "12.5%");
        assert_eq!(excel_text(&money("USD"), &n(dec!(1250.50))), "1250.5");
        // Lo que sale regresa igual.
        assert_eq!(number(paste(&percent(), &excel_text(&percent(), &n(dec!(0.125))))), dec!(0.125));
    }
}
