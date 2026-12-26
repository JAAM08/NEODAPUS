//! Segundo cálculo de las cotizaciones, hecho aparte y con otro método.
//!
//! El programa divide con `Decimal`. Aquí no se divide: se toma el resultado del programa
//! y se comprueba **multiplicando** con enteros sin límite de cifras que es el único que
//! puede ser. Sale de la regla escrita (RN‑37), no del código: no usa `neodapus-calc` ni
//! `Decimal`; solo lee texto.
#![allow(dead_code)]

use std::cmp::Ordering;

/// Entero no negativo sin límite: cifras en base 10⁹, de la menos a la más alta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Big(Vec<u32>);

const BASE: u64 = 1_000_000_000;

impl Big {
    pub fn digits(text: &str) -> Self {
        assert!(!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()), "«{text}» no es un entero");
        let bytes = text.as_bytes();
        let parts = bytes.rchunks(9).map(|c| std::str::from_utf8(c).unwrap().parse().unwrap());
        Self(parts.collect()).tidy()
    }
    pub fn small(n: u64) -> Self {
        Self::digits(&n.to_string())
    }
    fn tidy(mut self) -> Self {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
        self
    }
    pub fn times(&self, o: &Self) -> Self {
        let mut out = vec![0_u64; self.0.len() + o.0.len() + 1];
        for (i, a) in self.0.iter().enumerate() {
            let mut carry = 0;
            for (j, b) in o.0.iter().enumerate() {
                let v = out[i + j] + u64::from(*a) * u64::from(*b) + carry;
                (out[i + j], carry) = (v % BASE, v / BASE);
            }
            let mut k = i + o.0.len();
            while carry > 0 {
                let v = out[k] + carry;
                (out[k], carry) = (v % BASE, v / BASE);
                k += 1;
            }
        }
        Self(out.into_iter().map(|v| v as u32).collect()).tidy()
    }
    pub fn plus(&self, o: &Self) -> Self {
        let mut out = Vec::new();
        let mut carry = 0;
        for i in 0..self.0.len().max(o.0.len()) + 1 {
            let at = |v: &Self| u64::from(v.0.get(i).copied().unwrap_or(0));
            let v = at(self) + at(o) + carry;
            out.push((v % BASE) as u32);
            carry = v / BASE;
        }
        Self(out).tidy()
    }
    pub fn compare(&self, o: &Self) -> Ordering {
        self.0.len().cmp(&o.0.len()).then_with(|| self.0.iter().rev().cmp(o.0.iter().rev()))
    }
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    pub fn is_even(&self) -> bool {
        self.0.first().is_none_or(|d| d % 2 == 0)
    }
}

fn power(n: usize) -> Big {
    Big::digits(&format!("1{}", "0".repeat(n)))
}

/// Una cantidad como fracción: «12.50» es 1250 / 10².
fn fraction(text: &str) -> (Big, Big) {
    let (i, d) = text.split_once('.').unwrap_or((text, ""));
    (Big::digits(&format!("{i}{d}")), power(d.len()))
}

/// Cómo se redondea a 12 decimales.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Round {
    Commercial,
    Even,
    Cut,
}

/// `true` si `result` es `n / d` redondeado una sola vez a 12 decimales.
fn is_rounded(n: &Big, d: &Big, result: &str, how: Round) -> bool {
    let (i, dec) = result.split_once('.').unwrap_or((result, ""));
    if dec.len() > 12 {
        return false;
    }
    // m = result × 10¹², entero. Se compara m·d con n·10¹².
    let m = Big::digits(&format!("{i}{dec:0<12}"));
    let (exact, md) = (n.times(&power(12)), m.times(d));
    let two = Big::small(2);
    let (low, high) = match how {
        // m ≤ x < m + 1
        Round::Cut => return md.compare(&exact).is_le() && exact.compare(&md.plus(d)).is_lt(),
        // 2m − 1 (≤ o <) 2x (< o ≤) 2m + 1, sin restar.
        _ => (exact.times(&two).plus(d).compare(&md.times(&two)), exact.times(&two).compare(&md.times(&two).plus(d))),
    };
    let tie_low = how == Round::Even && m.is_even() || how == Round::Commercial;
    let tie_high = how == Round::Even && m.is_even();
    (low.is_gt() || low.is_eq() && tie_low) && (high.is_lt() || high.is_eq() && tie_high)
}

/// Comprueba el neto y el comparable de un renglón. `rate`: la tasa si el precio incluye
/// IVA; `None` si no lo incluye. `factor`: cuántas unidades del recurso trae una cotizada.
pub fn check(price: &str, rate: Option<&str>, factor: &str, net: &str, comparable: &str, how: Round) -> bool {
    let ((pn, pd), (fnum, fd)) = (fraction(price), fraction(factor));
    // Con IVA: neto = precio / (1 + t/100) = precio · 100 / (100 + t).
    let (n, d) = match rate {
        None => (pn, pd),
        Some(t) => {
            let (tn, td) = fraction(t);
            let hundred = Big::small(100).times(&td);
            (pn.times(&hundred), pd.times(&hundred.plus(&tn)))
        }
    };
    is_rounded(&n, &d, net, how) && is_rounded(&n.times(&fd), &d.times(&fnum), comparable, how)
}

/// Quién es menor entre dos precios por unidad que están en monedas distintas:
/// a / ta contra b / tb, sin dividir.
pub fn cheaper(a: &str, ta: &str, b: &str, tb: &str) -> Ordering {
    let ((an, ad), (tan, tad), (bn, bd), (tbn, tbd)) = (fraction(a), fraction(ta), fraction(b), fraction(tb));
    let left = an.times(&tad).times(&bd).times(&tbn);
    let right = bn.times(&tbd).times(&ad).times(&tan);
    left.compare(&right)
}

/// `true` si `base` es la suma de las dos partes, cada una dividida entre su factor (RN‑15),
/// con un solo redondeo a 12 decimales. Una parte sin capturar es `None`.
pub fn base_cost(parts: [Option<(&str, &str)>; 2], base: &str, how: Round) -> bool {
    let (mut n, mut d) = (Big::small(0), Big::small(1));
    for (cost, factor) in parts.into_iter().flatten() {
        let ((cn, cd), (fnum, fd)) = (fraction(cost), fraction(factor));
        let (pn, pd) = (cn.times(&fd), cd.times(&fnum));
        (n, d) = (n.times(&pd).plus(&pn.times(&d)), d.times(&pd));
    }
    is_rounded(&n, &d, base, how)
}
