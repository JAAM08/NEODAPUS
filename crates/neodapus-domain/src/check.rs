//! Comprobaciones de texto y números que comparten las entidades del catálogo.

use rust_decimal::Decimal;

use crate::error::DomainError;
use crate::money::{MAX_ABS_VALUE, MAX_INPUT_DECIMALS, fits_decimals};

fn invalid(field: &'static str, reason: impl Into<String>) -> DomainError {
    DomainError::InvalidValue { field, reason: reason.into() }
}

/// RN‑13: no negativo, menor que 10¹² y con máximo 12 decimales.
pub fn check_number(field: &'static str, v: Decimal) -> Result<(), DomainError> {
    if v.is_sign_negative() && !v.is_zero() {
        return Err(invalid(field, format!("no puede ser negativo ({v})")));
    }
    if v.abs() >= MAX_ABS_VALUE {
        return Err(invalid(field, format!("está fuera de rango ({v})")));
    }
    if !fits_decimals(v) {
        return Err(invalid(field, format!("tiene más de {MAX_INPUT_DECIMALS} decimales ({v})")));
    }
    Ok(())
}

/// Largo en caracteres (sin contar espacios en los extremos) entre `min` y `max`.
pub fn check_text(field: &'static str, s: &str, min: usize, max: usize) -> Result<(), DomainError> {
    let n = s.trim().chars().count();
    if n < min {
        return Err(invalid(field, "falta capturar este dato"));
    }
    if s.chars().count() > max {
        return Err(invalid(field, format!("tiene más de {max} caracteres")));
    }
    Ok(())
}

/// Como [`check_text`], sin saltos de línea, tabuladores ni otros caracteres de
/// control: para los datos de una sola línea.
pub fn check_line(field: &'static str, s: &str, min: usize, max: usize) -> Result<(), DomainError> {
    check_text(field, s, min, max)?;
    match s.chars().find(|c| c.is_control()) {
        Some(c) => Err(invalid(field, format!("tiene un carácter que no se admite (U+{:04X})", c as u32))),
        None => Ok(()),
    }
}

/// Como [`check_line`], pero admite varios renglones: para la descripción (F‑23).
pub fn check_paragraph(field: &'static str, s: &str, min: usize, max: usize) -> Result<(), DomainError> {
    check_text(field, s, min, max)?;
    match s.chars().find(|c| c.is_control() && !matches!(c, '\n' | '\r')) {
        Some(c) => Err(invalid(field, format!("tiene un carácter que no se admite (U+{:04X})", c as u32))),
        None => Ok(()),
    }
}

/// `true` si el carácter no se ve o invierte el texto: puede esconder la extensión de un
/// archivo o hacer que dos nombres distintos se vean iguales. Incluye el uso privado, que no
/// tiene un dibujo definido.
pub fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{00AD}' | '\u{034F}' | '\u{061C}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}' | '\u{180B}'..='\u{180F}'
        | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{3164}' | '\u{E000}'..='\u{F8FF}'
        | '\u{FEFF}' | '\u{FFA0}' | '\u{FFF9}'..='\u{FFFB}' | '\u{E0000}'..='\u{E007F}' | '\u{F0000}'..='\u{10FFFF}')
}

/// `true` si el carácter no se admite en una clave (RN‑02): control, formato
/// invisible o uso privado.
fn forbidden_in_code(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}')
        || ('\u{E000}'..='\u{F8FF}').contains(&c)
}

/// RN‑02: clave de 1 a 30 caracteres, sin espacios en los extremos ni
/// caracteres de control, invisibles o de uso privado.
pub fn check_code(code: &str) -> Result<(), DomainError> {
    let n = code.chars().count();
    if n == 0 || code.trim().is_empty() {
        return Err(invalid("clave", "es obligatoria"));
    }
    if n > 30 {
        return Err(invalid("clave", "tiene más de 30 caracteres"));
    }
    if code.trim() != code {
        return Err(invalid("clave", "tiene espacios al inicio o al final"));
    }
    if let Some(c) = code.chars().find(|c| forbidden_in_code(*c)) {
        return Err(invalid("clave", format!("tiene un carácter que no se admite (U+{:04X})", c as u32)));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn a_description_may_have_several_lines_but_no_control_characters() {
        assert!(check_paragraph("descripción", "Cable THW\r\nen dos renglones", 1, 2000).is_ok());
        for bad in ["Cable\u{7}THW", "Cable\tTHW", "\u{0}x", ""] {
            assert!(check_paragraph("descripción", bad, 1, 2000).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn code_rules() {
        for ok in ["001", "MAT 1/2\"", "Año", "Á", &"x".repeat(30)] {
            assert!(check_code(ok).is_ok(), "{ok}");
        }
        for bad in [
            "",
            " ",
            " 001",
            "001 ",
            "0\n1",
            "0\t1",
            "0\u{0007}1",
            "0\u{200B}1",
            "0\u{202E}1",
            "0\u{2060}1",
            "\u{FEFF}01",
            "\u{E000}swap:x",
            "0\u{F8FF}",
            "\u{00A0}01",
            &"x".repeat(31),
        ] {
            assert!(check_code(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn number_rules() {
        for ok in [dec!(0), dec!(-0), dec!(999999999999.999999999999), dec!(0.000000000001)] {
            assert!(check_number("x", ok).is_ok(), "{ok}");
        }
        for bad in [dec!(-0.01), dec!(1000000000000), dec!(0.0000000000001)] {
            assert!(check_number("x", bad).is_err(), "{bad}");
        }
    }
}
