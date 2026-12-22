//! Normalización de claves y nombres del catálogo, versión 1 (`norm_v1`).
//!
//! Es una función pura y **fija**: no usa las tablas de Unicode de la biblioteca
//! estándar (cambian con el compilador) ni dependencias. El mismo texto da la
//! misma clave normalizada con cualquier versión del programa, y la usan el
//! dominio, la migración y la función SQL `neodapus_norm` (`docs/DISEÑO_M1.2.md`
//! §8.4.2). Cambiarla exige una migración que recalcule `code_norm`.

/// Versión del algoritmo; se guarda en `app_meta.code_norm_version`.
pub const CODE_NORM_VERSION: u32 = 1;

/// Primer carácter de las claves temporales del guardado (uso privado, RN‑02).
pub const TEMP_CODE_MARK: char = '\u{E000}';

/// Lista fija de espacios (propiedad White_Space de Unicode).
fn is_space(c: char) -> bool {
    matches!(c,
        '\u{0009}'..='\u{000D}' | '\u{0020}' | '\u{0085}' | '\u{00A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}'
        | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}')
}

/// Paso 1: formas de ancho completo a ASCII.
fn narrow(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{3000}' => ' ',
        _ => c,
    }
}

/// Desplaza un carácter dentro de su bloque (mayúscula a minúscula).
fn shift(c: char, by: u32) -> char {
    char::from_u32(c as u32 + by).unwrap_or(c)
}

/// Paso 4: minúsculas y letras con diacrítico a su letra base, en los bloques
/// Latín básico, Latín‑1 suplementario, Latín extendido A, griego y cirílico.
/// `Ñ` y `ñ` dan `ñ`. Lo que no está en la tabla queda igual.
fn fold(c: char, out: &mut String) {
    let one = match c {
        'A'..='Z' => shift(c, 0x20),
        // Expansiones a dos letras.
        'ß' => return out.push_str("ss"),
        'Æ' | 'æ' => return out.push_str("ae"),
        'Œ' | 'œ' => return out.push_str("oe"),
        // Latín‑1 suplementario y Latín extendido A.
        'Ñ' | 'ñ' => 'ñ',
        'À'..='Å' | 'à'..='å' | 'Ā'..='ą' => 'a',
        'Ç' | 'ç' | 'Ć'..='č' => 'c',
        'Ď'..='đ' => 'd',
        'È'..='Ë' | 'è'..='ë' | 'Ē'..='ě' => 'e',
        'Ĝ'..='ģ' => 'g',
        'Ĥ'..='ħ' => 'h',
        'Ì'..='Ï' | 'ì'..='ï' | 'Ĩ'..='İ' => 'i',
        'Ĵ' | 'ĵ' => 'j',
        'Ķ' | 'ķ' => 'k',
        'Ĺ'..='ł' => 'l',
        'Ń'..='ň' => 'n',
        'Ò'..='Ö' | 'Ø' | 'ò'..='ö' | 'ø' | 'Ō'..='ő' => 'o',
        'Ŕ'..='ř' => 'r',
        'Ś'..='š' => 's',
        'Ţ'..='ŧ' => 't',
        'Ù'..='Ü' | 'ù'..='ü' | 'Ũ'..='ų' => 'u',
        'Ŵ' | 'ŵ' => 'w',
        'Ý' | 'ý' | 'ÿ' | 'Ŷ'..='Ÿ' => 'y',
        'Ź'..='ž' => 'z',
        'Ð' => 'ð',
        'Þ' => 'þ',
        'Ĳ' => 'ĳ',
        'Ŋ' => 'ŋ',
        // Griego.
        'Ά' | 'ά' => 'α',
        'Έ' | 'έ' => 'ε',
        'Ή' | 'ή' => 'η',
        'Ί' | 'ί' | 'ΐ' | 'Ϊ' | 'ϊ' => 'ι',
        'Ό' | 'ό' => 'ο',
        'Ύ' | 'ύ' | 'ΰ' | 'Ϋ' | 'ϋ' => 'υ',
        'Ώ' | 'ώ' => 'ω',
        'Α'..='Ρ' | 'Σ'..='Ω' => shift(c, 0x20),
        'Ͱ' | 'Ͳ' | 'Ͷ' | 'Ϙ' | 'Ϛ' | 'Ϝ' | 'Ϟ' | 'Ϡ' | 'Ϣ' | 'Ϥ' | 'Ϧ' | 'Ϩ' | 'Ϫ' | 'Ϭ' | 'Ϯ' | 'Ϸ' | 'Ϻ' => {
            shift(c, 1)
        }
        'Ϳ' => 'ϳ',
        'Ϗ' => 'ϗ',
        'ϓ' | 'ϔ' => 'ϒ',
        'ϴ' => 'θ',
        'Ϲ' => 'ϲ',
        'Ͻ' => 'ͻ',
        'Ͼ' => 'ͼ',
        'Ͽ' => 'ͽ',
        // Cirílico.
        'Ѐ' | 'ѐ' | 'Ё' | 'ё' => 'е',
        'Ѓ' | 'ѓ' => 'г',
        'Ї' | 'ї' => 'і',
        'Ќ' | 'ќ' => 'к',
        'Ѝ' | 'ѝ' | 'Й' | 'й' => 'и',
        'Ў' | 'ў' => 'у',
        'А'..='Я' => shift(c, 0x20),
        'Ђ' | 'Є' | 'Ѕ' | 'І' | 'Ј' | 'Љ' | 'Њ' | 'Ћ' | 'Џ' => shift(c, 0x50),
        _ => c,
    };
    out.push(one);
}

/// Clave normalizada, versión 1: sin distinguir mayúsculas ni acentos (la ñ es
/// otra letra), sin espacios al inicio ni al final, con las rachas de espacios
/// reducidas a uno y el ancho completo llevado a su forma normal.
pub fn norm_v1(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().map(narrow).peekable();
    let mut pending_space = false;
    while let Some(mut c) = chars.next() {
        // Paso 2: n + tilde combinante es una sola letra, «ñ».
        if matches!(c, 'n' | 'N') && chars.peek() == Some(&'\u{0303}') {
            chars.next();
            c = 'ñ';
        }
        // Paso 3: los demás acentos escritos como carácter aparte se quitan.
        if ('\u{0300}'..='\u{036F}').contains(&c) {
            continue;
        }
        // Paso 5: espacios.
        if is_space(c) {
            pending_space = !out.is_empty();
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        fold(c, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_examples() {
        for (text, norm) in [
            ("Ácido", "acido"),
            ("acido", "acido"),
            ("ACIDO", "acido"),
            (" 001 ", "001"),
            ("TUBO  PVC", "tubo pvc"),
            ("TUBO\u{00A0}PVC", "tubo pvc"),
            ("Año", "año"),
            ("Ano", "ano"),
            ("ＡＢ１", "ab1"),
            // Acento y tilde escritos como carácter aparte.
            ("A\u{0301}cido", "acido"),
            ("An\u{0303}o", "año"),
            ("AN\u{0303}O", "año"),
            ("ｎ\u{0303}", "ñ"),
            ("Straße", "strasse"),
            ("Ænima Œuvre", "aenima oeuvre"),
            ("ΆΝΟΔΟΣ", "ανοδοσ"),
            ("ЁЖ Й", "еж и"),
            ("", ""),
            ("  \t\u{3000} ", ""),
            // Fuera de los bloques de la tabla, igual.
            ("m² µ ½ ﬁ Ạ", "m² µ ½ ﬁ Ạ"),
            ("Ø 1/2\"", "o 1/2\""),
        ] {
            assert_eq!(norm_v1(text), norm, "«{text}»");
        }
        assert_ne!(norm_v1("Año"), norm_v1("Ano"));
    }

    /// Los bloques que cubre la tabla.
    fn covered() -> impl Iterator<Item = char> {
        [0x20..=0x7Eu32, 0xA0..=0x17F, 0x370..=0x3FF, 0x400..=0x45F].into_iter().flatten().filter_map(char::from_u32)
    }

    #[test]
    fn normalizing_twice_changes_nothing() {
        for c in covered().chain(TEMP_CODE_MARK..='\u{E010}') {
            let once = norm_v1(&c.to_string());
            assert_eq!(norm_v1(&once), once, "U+{:04X}", c as u32);
        }
    }

    #[test]
    fn upper_and_lower_case_agree_in_every_covered_block() {
        for c in covered() {
            let lower: Vec<char> = c.to_lowercase().collect();
            // İ se vuelve «i» + punto combinante: también da lo mismo.
            let lower: String = lower.into_iter().collect();
            assert_eq!(norm_v1(&c.to_string()), norm_v1(&lower), "U+{:04X}", c as u32);
        }
    }

    #[test]
    fn temporary_codes_are_never_equal_to_user_codes() {
        let temp = format!("{TEMP_CODE_MARK}swap:00000000-0000-4000-8000-000000000001");
        assert_eq!(norm_v1(&temp), temp, "la clave temporal ya está normalizada");
    }
}
