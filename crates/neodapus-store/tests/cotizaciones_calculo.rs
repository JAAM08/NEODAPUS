//! El cálculo de las cotizaciones contra el segundo cálculo (`calculo_aparte`), con miles
//! de renglones al azar y con los casos límite.

mod calculo_aparte;

use calculo_aparte::{Round, check};
use neodapus_calc::{QuoteError, quoted_cost};
use neodapus_domain::{Money, RoundingStrategy, TaxMode};
use rust_decimal::Decimal;

struct Rng(u64);
impl Rng {
    fn pick(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n.max(1)
    }
    /// Un número con hasta `int` cifras enteras y `dec` decimales, mayor que cero.
    fn number(&mut self, int: u64, dec: u64) -> String {
        let (i, d) = (self.pick(int) + 1, self.pick(dec + 1));
        let mut digits = |n: u64| (0..n).map(|_| char::from(b'0' + self.pick(10) as u8)).collect::<String>();
        let (whole, part) = (digits(i), digits(d));
        let whole = whole.trim_start_matches('0');
        let text = format!("{}{}{part}", if whole.is_empty() { "0" } else { whole }, if d > 0 { "." } else { "" });
        if text.bytes().all(|b| matches!(b, b'0' | b'.')) { "1".into() } else { text }
    }
}

const WAYS: [(RoundingStrategy, Round); 3] = [
    (RoundingStrategy::HalfAwayFromZero, Round::Commercial),
    (RoundingStrategy::HalfEven, Round::Even),
    (RoundingStrategy::Truncate, Round::Cut),
];

/// Lo que da el programa, o el motivo por el que no da nada.
fn program(
    price: &str,
    rate: Option<&str>,
    factor: &str,
    rounding: RoundingStrategy,
) -> Result<(String, String), QuoteError> {
    let d = |s: &str| s.parse::<Decimal>().unwrap();
    let mode = if rate.is_some() { TaxMode::Included } else { TaxMode::Without };
    let c = quoted_cost(Money(d(price)), mode, rate.map(d), d(factor), rounding)?.expect("completo");
    Ok((c.net.0.to_string(), c.comparable.0.to_string()))
}

/// Precios, tasas y equivalencias como las que da un proveedor, y más raras.
#[test]
fn thousands_of_random_lines_match_the_second_calculation() {
    let mut rng = Rng(20_261_225);
    let (mut good, mut refused) = (0, 0);
    for n in 0..30_000 {
        let price = rng.number(9, 6);
        let rate = match rng.pick(5) {
            0 => None,
            1 => Some("16".to_string()),
            2 => Some("8".to_string()),
            3 => Some("0".to_string()),
            _ => Some(format!("{}.{:04}", rng.pick(100), rng.pick(10_000))),
        };
        let factor = rng.number(6, 6);
        let (rounding, how) = WAYS[n % 3];
        match program(&price, rate.as_deref(), &factor, rounding) {
            Ok((net, comparable)) => {
                good += 1;
                assert!(
                    check(&price, rate.as_deref(), &factor, &net, &comparable, how),
                    "{price} con {rate:?} entre {factor}: {net} y {comparable} ({how:?})"
                );
            }
            Err(_) => refused += 1,
        }
    }
    assert!(good > 29_000, "{good} buenos y {refused} rechazados: la prueba tiene que calcular");
}

/// El segundo cálculo no acepta cualquier cosa: detecta un error en la última cifra, la
/// equivalencia al revés, el IVA de más o de menos y un redondeo intermedio.
#[test]
fn the_second_calculation_notices_deliberate_errors() {
    let c = Round::Commercial;
    assert!(check("1160.00", Some("16"), "100", "1000", "10", c));
    assert!(!check("1160.00", Some("16"), "100", "1000", "100000", c), "al revés");
    assert!(!check("1160.00", Some("16"), "0.01", "1000", "10", c), "la equivalencia al revés");
    assert!(!check("1160.00", None, "100", "1000", "10", c), "sin IVA no se quita nada");
    assert!(!check("1160.00", Some("16"), "100", "1160", "11.60", c), "IVA adentro");
    assert!(!check("1160.00", Some("16"), "100", "974.4", "9.744", c), "restar 16 % no es quitar el IVA");
    assert!(!check("1160.00", Some("0.16"), "100", "1000", "10", c), "0.16 es 0.16 %");
    assert!(check("100", Some("16"), "0.001", "86.206896551724", "86206.896551724138", c));
    assert!(!check("100", Some("16"), "0.001", "86.206896551724", "86206.896551724", c), "dos redondeos");
    // Un empate exacto: 0.0000000000005 sube, va al par o se corta.
    for (how, up) in [(Round::Commercial, true), (Round::Even, false), (Round::Cut, false)] {
        assert_eq!(check("0.000000000001", None, "2", "0.000000000001", "0.000000000001", how), up, "{how:?}");
        assert_eq!(check("0.000000000001", None, "2", "0.000000000001", "0", how), !up, "{how:?}");
    }
    assert!(check("0.000000000003", None, "2", "0.000000000003", "0.000000000002", Round::Even));
}

#[test]
fn ties_and_limits() {
    for (rounding, how) in WAYS {
        for (price, rate, factor) in [
            ("1", None, "3"),
            ("2", None, "3"),
            ("0.000000000003", None, "2"),
            ("0.000000000005", None, "2"),
            ("999999999999.999999999999", None, "1"),
            ("999999999999.999999999999", Some("16"), "7"),
            ("999999999999.999999999999", Some("100"), "999999999999.999999999999"),
            ("0.000000000001", Some("0"), "1"),
            ("1", None, "0.000001"),
            ("123456.789012345678", Some("8.1234"), "3.141592653589"),
        ] {
            let (net, comparable) = program(price, rate, factor, rounding).unwrap();
            assert!(
                check(price, rate, factor, &net, &comparable, how),
                "{price} {rate:?} {factor}: {net} {comparable}"
            );
        }
        assert_eq!(program("1000000", None, "0.000001", rounding), Err(QuoteError::OutOfRange), "un billón ya no cabe");
        assert_eq!(program("0.01", None, "999999999999", rounding), Err(QuoteError::Vanishes));
        assert_eq!(program("5", None, "0", rounding), Err(QuoteError::Factor));
    }
}
