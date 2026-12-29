//! Comparación y reemplazo de texto sin distinguir mayúsculas ni acentos.
//!
//! Cada carácter se pliega a **un** carácter (minúscula sin acento), así las
//! posiciones del texto plegado coinciden con las del original y un reemplazo
//! puede hacerse sobre el texto original sin perder lo que no coincide.

use std::cmp::Ordering;

/// Pliega un carácter: minúscula y sin acento. Siempre devuelve un solo
/// carácter (si la minúscula tiene varios, se conserva el original).
pub fn fold_char(c: char) -> char {
    // Lo más común, sin buscar en las tablas de Unicode: se llama millones de veces.
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let mut lower = c.to_lowercase();
    let l = match (lower.next(), lower.next()) {
        (Some(l), None) => l,
        _ => c,
    };
    match l {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        other => other,
    }
}

/// Pliega un texto completo.
pub fn fold(s: &str) -> String {
    // El tamaño se sabe casi exacto: pedirlo de una vez evita crecer varias veces.
    let mut out = String::with_capacity(s.len());
    s.chars().for_each(|c| out.push(fold_char(c)));
    out
}

/// Compara como leería una persona: sin mayúsculas ni acentos, y MAT-2 antes que MAT-10
/// (F‑07). La ñ va después de la n. Dos textos distintos nunca son iguales.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    natural_reading(a, b).then_with(|| a.cmp(b))
}

/// Un texto que ordena igual que [`natural_reading`], para ordenar muchos sin leerlos en
/// cada comparación.
pub fn natural_key(text: &str) -> String {
    let text = text.trim();
    let mut chars = text.chars().map(fold_char).peekable();
    let mut out = String::with_capacity(text.len() + 8);
    while let Some(c) = chars.next() {
        match c {
            // Un número va después de su largo; frente a una letra cuenta como cifra.
            '0'..='9' => {
                out.push('0');
                let (start, mut digits) = (out.len(), 0);
                let mut digit = Some(c);
                while let Some(d) = digit {
                    // Los ceros de la izquierda no cuentan.
                    if digits > 0 || d != '0' {
                        out.push(d);
                        digits += 1;
                    }
                    digit = chars.next_if(char::is_ascii_digit);
                }
                out.insert(start, char::from_u32(digits + 1).unwrap_or(char::MAX));
            }
            'n' => out.push_str("n\u{0}"),
            'ñ' => out.push_str("n\u{1}"),
            c => out.push(c),
        }
    }
    out
}

/// El mismo orden, pero dos escrituras de lo mismo empatan: «Tubo 1», «tubo 1» y
/// «Tubo 01». Sirve para que decida el siguiente criterio.
pub fn natural_reading(a: &str, b: &str) -> Ordering {
    let (x, y) = (fold(a.trim()), fold(b.trim()));
    let (mut p, mut q) = (x.chars().peekable(), y.chars().peekable());
    let digits = |it: &mut std::iter::Peekable<std::str::Chars<'_>>| {
        let mut run = String::new();
        while let Some(c) = it.next_if(char::is_ascii_digit) {
            run.push(c);
        }
        run.trim_start_matches('0').to_string()
    };
    let letter = |c: char| if c == 'ñ' { ('n', 1) } else { (c, 0) };
    loop {
        let o = match (p.peek().copied(), q.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => Ordering::Less,
            (Some(_), None) => Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let (m, n) = (digits(&mut p), digits(&mut q));
                m.len().cmp(&n.len()).then_with(|| m.cmp(&n))
            }
            (Some(c), Some(d)) => {
                p.next();
                q.next();
                letter(c).cmp(&letter(d))
            }
        };
        if o != Ordering::Equal {
            return o;
        }
    }
}

/// Opciones de búsqueda.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MatchOptions {
    /// Distinguir mayúsculas y acentos.
    pub exact_case: bool,
    /// Solo palabras completas.
    pub whole_word: bool,
}

/// Posiciones (en caracteres) donde aparece `needle` en `hay`, sin traslapes.
pub fn find_all(hay: &str, needle: &str, opts: MatchOptions) -> Vec<usize> {
    let h: Vec<char> = hay.chars().collect();
    let n: Vec<char> = needle.chars().collect();
    if n.is_empty() || n.len() > h.len() {
        return Vec::new();
    }
    let norm = |c: char| if opts.exact_case { c } else { fold_char(c) };
    let hn: Vec<char> = h.iter().map(|c| norm(*c)).collect();
    let nn: Vec<char> = n.iter().map(|c| norm(*c)).collect();
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = Vec::new();
    let mut i = 0;
    while i + nn.len() <= hn.len() {
        if hn[i..i + nn.len()] == nn[..] {
            let before_ok = i == 0 || !is_word(h[i - 1]);
            let after_ok = i + nn.len() == h.len() || !is_word(h[i + nn.len()]);
            if !opts.whole_word || (before_ok && after_ok) {
                out.push(i);
                i += nn.len();
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Reemplaza todas las apariciones. Devuelve el texto nuevo y cuántas hubo.
pub fn replace_all(hay: &str, needle: &str, replacement: &str, opts: MatchOptions) -> (String, usize) {
    let hits = find_all(hay, needle, opts);
    if hits.is_empty() {
        return (hay.to_string(), 0);
    }
    let h: Vec<char> = hay.chars().collect();
    let len = needle.chars().count();
    let mut out = String::with_capacity(hay.len());
    let mut i = 0;
    for start in &hits {
        out.extend(&h[i..*start]);
        push_matching_case(&mut out, replacement, h[*start], opts.exact_case);
        i = start + len;
    }
    out.extend(&h[i..]);
    (out, hits.len())
}

/// Sin distinguir mayúsculas, el reemplazo toma la mayúscula inicial del texto
/// encontrado: «Concreto» con «concreto hidráulico» da «Concreto hidráulico».
fn push_matching_case(out: &mut String, replacement: &str, first_found: char, exact_case: bool) {
    let mut chars = replacement.chars();
    match chars.next() {
        Some(c) if !exact_case && first_found.is_uppercase() && c.is_lowercase() => {
            out.extend(c.to_uppercase());
            out.push_str(chars.as_str());
        }
        _ => out.push_str(replacement),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_keeps_initial_capital() {
        let o = MatchOptions::default();
        assert_eq!(replace_all("Concreto y concreto", "concreto", "acero", o).0, "Acero y acero");
        let exact = MatchOptions { exact_case: true, ..o };
        assert_eq!(replace_all("Concreto y concreto", "concreto", "acero", exact).0, "Concreto y acero");
        assert_eq!(replace_all("CONCRETO", "concreto", "Acero", o).0, "Acero");
    }

    #[test]
    fn fold_keeps_length() {
        for s in ["Excavación", "ÁÉÍÓÚÜÑ", "İstanbul", "ß"] {
            assert_eq!(fold(s).chars().count(), s.chars().count(), "{s}");
        }
        assert_eq!(fold("Excavación"), "excavacion");
    }

    #[test]
    fn find_and_replace_respect_options() {
        let o = MatchOptions::default();
        assert_eq!(find_all("Tubo tubo TÚBO", "tubo", o), vec![0, 5, 10]);
        let exact = MatchOptions { exact_case: true, ..o };
        assert_eq!(find_all("Tubo tubo TÚBO", "tubo", exact), vec![5]);
        let word = MatchOptions { whole_word: true, ..o };
        assert_eq!(find_all("tubos tubo", "tubo", word), vec![6]);
        let (s, n) = replace_all("Cable THW cal. 10, cable thw", "thw", "THHW-LS", o);
        assert_eq!((s.as_str(), n), ("Cable THHW-LS cal. 10, cable THHW-LS", 2));
        assert_eq!(replace_all("aaa", "aa", "b", o), ("ba".to_string(), 1), "sin traslapes");
        assert_eq!(replace_all("abc", "", "x", o).1, 0);
    }

    #[test]
    fn the_key_orders_like_reading() {
        let bits = ["", "a", "n", "ñ", "Ñ", "z", "0", "1", "2", "10", "02", "-", " ", "/", "~", "MAT", "É"];
        let mut all = Vec::new();
        for a in bits {
            for b in bits {
                all.extend(["", "7", "x"].map(|c| format!("{a}{b}{c}")));
            }
        }
        for a in &all {
            for b in &all {
                assert_eq!(natural_key(a).cmp(&natural_key(b)), natural_reading(a, b), "«{a}» «{b}»");
            }
        }
    }
}
