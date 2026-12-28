//! Motor de fórmulas: campos calculados de la hoja y fórmulas de costo.
//!
//! El lector, el árbol y la evaluación son los mismos; cada uso declara qué
//! nombres admite con un [`Vocabulary`]. El de la hoja es [`SheetWords`] (el que
//! usa [`Formula::parse`]); el de los costos está en [`crate::resource_cost`].
//!
//! Sintaxis (criterio propio, bitácora D-031):
//!
//! - Números con punto decimal: `2`, `0.16`, `1250.5` (sin separador de miles).
//! - Nombres del vocabulario, sin distinguir mayúsculas ni acentos. En la hoja:
//!   `cantidad`, `pu`, `importe`.
//! - En la hoja, campos personalizados numéricos entre corchetes: `[Peso kg]`.
//! - Operadores `+ - * /`, paréntesis y signo menos.
//! - Funciones: `redondear(x, n)`, `abs(x)`, `min(a, b, …)`, `max(a, b, …)`.
//!
//! Se calcula con aritmética decimal exacta y operaciones comprobadas: una
//! división entre cero o un desbordamiento dan un error que la hoja muestra
//! en la celda, nunca un pánico ni un valor inventado.

use std::fmt;

use neodapus_domain::text::fold;
use rust_decimal::{Decimal, RoundingStrategy};

/// Columna del programa que puede usar una fórmula.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuiltinRef {
    Quantity,
    UnitPrice,
    Amount,
}

/// Valor al que hace referencia una fórmula.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ref {
    Builtin(BuiltinRef),
    /// Campo personalizado por nombre (tal como se escribió).
    Field(String),
}

/// Error al leer o calcular una fórmula.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FormulaError {
    #[error("error de sintaxis en la posición {pos}: {msg}")]
    Syntax { pos: usize, msg: String },
    #[error("división entre cero")]
    DivisionByZero,
    #[error("el resultado está fuera de rango")]
    Overflow,
    #[error("{0}")]
    Reference(String),
    /// Un nombre que este uso no tiene.
    #[error("referencia inexistente «{name}» en la posición {pos}: {allowed}")]
    Unknown { pos: usize, name: String, allowed: &'static str },
    /// Un nombre que es resultado de una fórmula.
    #[error(
        "ciclo en la posición {pos}: «{name}» es un resultado; una fórmula de costo solo lee costos ya convertidos e índices"
    )]
    Cycle { pos: usize, name: String },
    #[error("la función «{name}» espera {expected}")]
    Arity { name: String, expected: &'static str },
}

/// Nombres que admite una fórmula según dónde se usa.
pub trait Vocabulary {
    /// Valor al que apunta un nombre.
    type Var: Clone + fmt::Debug + PartialEq;
    /// Un nombre suelto. `pos` es su posición (desde 1), para el mensaje.
    fn word(&self, pos: usize, word: &str) -> Result<Self::Var, FormulaError>;
    /// Un nombre entre corchetes.
    fn field(&self, pos: usize, name: &str) -> Result<Self::Var, FormulaError>;
    /// `true` si las dos palabras seguidas son un solo nombre (`costo final`).
    fn joins(&self, _first: &str, _second: &str) -> bool {
        false
    }
}

/// Vocabulario de la hoja: `cantidad`, `pu`, `importe` y `[campo]`.
#[derive(Clone, Copy, Debug)]
pub struct SheetWords;

impl Vocabulary for SheetWords {
    type Var = Ref;
    fn word(&self, pos: usize, word: &str) -> Result<Ref, FormulaError> {
        Ok(Ref::Builtin(match fold(word).as_str() {
            "cantidad" => BuiltinRef::Quantity,
            "pu" => BuiltinRef::UnitPrice,
            "importe" => BuiltinRef::Amount,
            _ => {
                return Err(FormulaError::Syntax {
                    pos,
                    msg: format!("«{word}» no es una columna; use cantidad, pu, importe o un campo entre corchetes"),
                });
            }
        }))
    }
    fn field(&self, _pos: usize, name: &str) -> Result<Ref, FormulaError> {
        Ok(Ref::Field(name.to_string()))
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Node<R> {
    Number(Decimal),
    Ref(R),
    Neg(Box<Node<R>>),
    Bin(Op, Box<Node<R>>, Box<Node<R>>),
    Call(Func, Vec<Node<R>>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Func {
    Round,
    Abs,
    Min,
    Max,
}

/// Fórmula ya interpretada, con las referencias de su vocabulario (por omisión,
/// el de la hoja).
#[derive(Clone, Debug, PartialEq)]
pub struct Formula<R = Ref> {
    root: Node<R>,
    source: String,
}

impl<R> fmt::Display for Formula<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.source)
    }
}

/// Profundidad máxima de anidación (evita desbordar la pila con fórmulas absurdas).
const MAX_DEPTH: usize = 64;
/// Longitud máxima de una fórmula.
pub const MAX_FORMULA_LEN: usize = 500;

struct Parser<'a, V> {
    chars: Vec<(usize, char)>,
    pos: usize,
    depth: usize,
    _src: &'a str,
    words: &'a V,
}

impl<V: Vocabulary> Parser<'_, V> {
    fn err<T>(&self, msg: impl Into<String>) -> Result<T, FormulaError> {
        let pos = self.chars.get(self.pos).map(|(i, _)| *i).unwrap_or(self._src.chars().count());
        Err(FormulaError::Syntax { pos: pos + 1, msg: msg.into() })
    }
    fn skip_ws(&mut self) {
        while self.chars.get(self.pos).is_some_and(|(_, c)| c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn peek(&mut self) -> Option<char> {
        self.skip_ws();
        self.chars.get(self.pos).map(|(_, c)| *c)
    }
    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn enter(&mut self) -> Result<(), FormulaError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH { self.err("la fórmula tiene demasiados niveles de paréntesis") } else { Ok(()) }
    }

    fn expr(&mut self) -> Result<Node<V::Var>, FormulaError> {
        self.enter()?;
        let mut left = self.term()?;
        loop {
            let op = if self.eat('+') {
                Op::Add
            } else if self.eat('-') {
                Op::Sub
            } else {
                break;
            };
            let right = self.term()?;
            left = Node::Bin(op, Box::new(left), Box::new(right));
        }
        self.depth -= 1;
        Ok(left)
    }

    fn term(&mut self) -> Result<Node<V::Var>, FormulaError> {
        let mut left = self.factor()?;
        loop {
            let op = if self.eat('*') {
                Op::Mul
            } else if self.eat('/') {
                Op::Div
            } else {
                break;
            };
            let right = self.factor()?;
            left = Node::Bin(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn factor(&mut self) -> Result<Node<V::Var>, FormulaError> {
        if self.eat('-') {
            self.enter()?;
            let inner = self.factor()?;
            self.depth -= 1;
            return Ok(Node::Neg(Box::new(inner)));
        }
        if self.eat('+') {
            return self.factor();
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Node<V::Var>, FormulaError> {
        match self.peek() {
            None => self.err("falta un valor al final"),
            Some('(') => {
                self.pos += 1;
                let e = self.expr()?;
                if !self.eat(')') {
                    return self.err("falta cerrar un paréntesis");
                }
                Ok(e)
            }
            Some('[') => {
                self.pos += 1;
                let start = self.pos;
                while self.chars.get(self.pos).is_some_and(|(_, c)| *c != ']') {
                    self.pos += 1;
                }
                if self.pos >= self.chars.len() {
                    self.pos = start;
                    return self.err("falta cerrar el corchete del nombre del campo");
                }
                let name: String = self.chars[start..self.pos].iter().map(|(_, c)| *c).collect();
                self.pos += 1;
                let name = name.trim().to_string();
                if name.is_empty() {
                    return self.err("el nombre del campo entre corchetes está vacío");
                }
                self.words.field(start, &name).map(Node::Ref)
            }
            Some(c) if c.is_ascii_digit() || c == '.' => self.number(),
            Some(c) if c.is_alphabetic() => {
                let start = self.pos;
                while self.chars.get(self.pos).is_some_and(|(_, c)| c.is_alphanumeric() || *c == '_') {
                    self.pos += 1;
                }
                let word: String = self.chars[start..self.pos].iter().map(|(_, c)| *c).collect();
                let w = fold(&word);
                if self.peek() == Some('(') {
                    let func = match w.as_str() {
                        "redondear" => Func::Round,
                        "abs" => Func::Abs,
                        "min" => Func::Min,
                        "max" => Func::Max,
                        _ => {
                            self.pos = start;
                            return self.err(format!("función desconocida «{word}»"));
                        }
                    };
                    self.pos += 1;
                    let mut args = Vec::new();
                    if !self.eat(')') {
                        loop {
                            args.push(self.expr()?);
                            if self.eat(')') {
                                break;
                            }
                            if !self.eat(',') {
                                return self.err("se esperaba una coma o un paréntesis de cierre");
                            }
                        }
                    }
                    let ok = match func {
                        Func::Round => args.len() == 2,
                        Func::Abs => args.len() == 1,
                        Func::Min | Func::Max => !args.is_empty(),
                    };
                    if !ok {
                        let expected = match func {
                            Func::Round => "dos argumentos: redondear(valor, decimales)",
                            Func::Abs => "un argumento",
                            _ => "al menos un argumento",
                        };
                        return Err(FormulaError::Arity { name: word, expected });
                    }
                    return Ok(Node::Call(func, args));
                }
                let word = self.second_word(&word).unwrap_or(word);
                self.words.word(start + 1, &word).map(Node::Ref)
            }
            Some(c) => self.err(format!("carácter inesperado «{c}»")),
        }
    }

    /// Si lo que sigue forma un solo nombre con `first`, lo consume y devuelve los dos.
    fn second_word(&mut self, first: &str) -> Option<String> {
        self.skip_ws();
        let next: String =
            self.chars[self.pos..].iter().map(|(_, c)| *c).take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        if next.is_empty() || !self.words.joins(first, &next) {
            return None;
        }
        self.pos += next.chars().count();
        Some(format!("{first} {next}"))
    }

    fn number(&mut self) -> Result<Node<V::Var>, FormulaError> {
        let start = self.pos;
        while self.chars.get(self.pos).is_some_and(|(_, c)| c.is_ascii_digit() || *c == '.') {
            self.pos += 1;
        }
        let text: String = self.chars[start..self.pos].iter().map(|(_, c)| *c).collect();
        if text.matches('.').count() > 1 || text == "." || text.ends_with('.') {
            self.pos = start;
            return self.err(format!("número mal escrito «{text}»"));
        }
        if text.split('.').nth(1).is_some_and(|f| f.len() > 12) {
            self.pos = start;
            return self.err("un número tiene más de 12 decimales");
        }
        match text.parse::<Decimal>() {
            Ok(d) if d < neodapus_domain::MAX_ABS_VALUE => Ok(Node::Number(d)),
            _ => {
                self.pos = start;
                self.err(format!("número fuera de rango «{text}»"))
            }
        }
    }
}

impl Formula {
    /// Lee una fórmula de la hoja.
    pub fn parse(text: &str) -> Result<Self, FormulaError> {
        Self::parse_with(text, &SheetWords)
    }
}

impl<R: Clone + PartialEq> Formula<R> {
    /// Lee una fórmula con el vocabulario de su uso.
    pub fn parse_with<V: Vocabulary<Var = R>>(text: &str, words: &V) -> Result<Self, FormulaError> {
        if text.chars().count() > MAX_FORMULA_LEN {
            return Err(FormulaError::Syntax { pos: MAX_FORMULA_LEN, msg: "la fórmula es demasiado larga".into() });
        }
        let mut p = Parser { chars: text.chars().enumerate().collect(), pos: 0, depth: 0, _src: text, words };
        if p.peek().is_none() {
            return p.err("la fórmula está vacía");
        }
        let root = p.expr()?;
        if p.peek().is_some() {
            return p.err("sobra texto después de la fórmula");
        }
        Ok(Self { root, source: text.trim().to_string() })
    }

    /// `true` si las dos hacen la misma operación con los mismos valores, aunque se
    /// escriban de otra manera.
    pub fn same_operation(&self, other: &Self) -> bool {
        self.root == other.root
    }

    /// Valores que usa la fórmula, sin repetir.
    pub fn references(&self) -> Vec<R> {
        fn walk<R: Clone + PartialEq>(n: &Node<R>, out: &mut Vec<R>) {
            match n {
                Node::Number(_) => {}
                Node::Ref(r) => {
                    if !out.contains(r) {
                        out.push(r.clone());
                    }
                }
                Node::Neg(a) => walk(a, out),
                Node::Bin(_, a, b) => {
                    walk(a, out);
                    walk(b, out);
                }
                Node::Call(_, args) => args.iter().for_each(|a| walk(a, out)),
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut out);
        out
    }

    /// `true` si el resultado crece en la misma proporción que los importes que lee,
    /// así que la fórmula dice lo mismo en cualquier moneda (`costo * 1.1`). Un
    /// número sumado, comparado o redondeado con un importe la ata a su moneda
    /// (`max(costo, 60)`). `is_amount` dice qué referencias son importes.
    pub fn is_proportional(&self, is_amount: &dyn Fn(&R) -> bool) -> bool {
        // Grado en la moneda de cada parte: 1 un importe, 0 un número suelto.
        fn degree<R>(n: &Node<R>, is_amount: &dyn Fn(&R) -> bool) -> Option<i32> {
            match n {
                Node::Number(_) => Some(0),
                Node::Ref(r) => Some(i32::from(is_amount(r))),
                Node::Neg(a) => degree(a, is_amount),
                Node::Bin(op, a, b) => {
                    let (a, b) = (degree(a, is_amount)?, degree(b, is_amount)?);
                    match op {
                        Op::Mul => Some(a + b),
                        Op::Div => Some(a - b),
                        Op::Add | Op::Sub => (a == b).then_some(a),
                    }
                }
                Node::Call(Func::Round, args) => args.iter().all(|a| degree(a, is_amount) == Some(0)).then_some(0),
                Node::Call(_, args) => {
                    let first = degree(args.first()?, is_amount)?;
                    args.iter().all(|a| degree(a, is_amount) == Some(first)).then_some(first)
                }
            }
        }
        degree(&self.root, is_amount) == Some(1)
    }

    /// Calcula la fórmula. `resolve` da el valor de cada referencia.
    pub fn eval(&self, resolve: &dyn Fn(&R) -> Result<Decimal, FormulaError>) -> Result<Decimal, FormulaError> {
        fn ev<R>(n: &Node<R>, r: &dyn Fn(&R) -> Result<Decimal, FormulaError>) -> Result<Decimal, FormulaError> {
            let v = match n {
                Node::Number(d) => *d,
                Node::Ref(x) => r(x)?,
                Node::Neg(a) => -ev(a, r)?,
                Node::Bin(op, a, b) => {
                    let (a, b) = (ev(a, r)?, ev(b, r)?);
                    match op {
                        Op::Add => a.checked_add(b).ok_or(FormulaError::Overflow)?,
                        Op::Sub => a.checked_sub(b).ok_or(FormulaError::Overflow)?,
                        Op::Mul => a.checked_mul(b).ok_or(FormulaError::Overflow)?,
                        Op::Div => {
                            if b.is_zero() {
                                return Err(FormulaError::DivisionByZero);
                            }
                            a.checked_div(b).ok_or(FormulaError::Overflow)?
                        }
                    }
                }
                Node::Call(f, args) => {
                    let vals = args.iter().map(|a| ev(a, r)).collect::<Result<Vec<_>, _>>()?;
                    match f {
                        Func::Abs => vals[0].abs(),
                        Func::Min => vals.iter().copied().fold(vals[0], Decimal::min),
                        Func::Max => vals.iter().copied().fold(vals[0], Decimal::max),
                        Func::Round => {
                            let n = vals[1];
                            if n.fract() != Decimal::ZERO || n < Decimal::ZERO || n > Decimal::from(12) {
                                return Err(FormulaError::Reference(
                                    "los decimales de redondear deben ser un entero entre 0 y 12".into(),
                                ));
                            }
                            let dp = u32::try_from(n.mantissa() / 10i128.pow(n.scale())).unwrap_or(0);
                            vals[0].round_dp_with_strategy(dp, RoundingStrategy::MidpointAwayFromZero)
                        }
                    }
                }
            };
            if v.abs() >= neodapus_domain::MAX_ABS_VALUE {
                return Err(FormulaError::Overflow);
            }
            Ok(v)
        }
        ev(&self.root, resolve)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn eval(text: &str) -> Result<Decimal, FormulaError> {
        Formula::parse(text)?.eval(&|r| match r {
            Ref::Builtin(BuiltinRef::Quantity) => Ok(dec!(12.5)),
            Ref::Builtin(BuiltinRef::UnitPrice) => Ok(dec!(80)),
            Ref::Builtin(BuiltinRef::Amount) => Ok(dec!(1000)),
            Ref::Field(n) if fold(n) == "peso kg" => Ok(dec!(2.5)),
            Ref::Field(n) => Err(FormulaError::Reference(format!("no existe el campo «{n}»"))),
        })
    }

    #[test]
    fn arithmetic_and_precedence() {
        assert_eq!(eval("1 + 2 * 3").unwrap(), dec!(7));
        assert_eq!(eval("(1 + 2) * 3").unwrap(), dec!(9));
        assert_eq!(eval("-cantidad + 1").unwrap(), dec!(-11.5));
        assert_eq!(eval("Cantidad * [Peso kg]").unwrap(), dec!(31.25));
        assert_eq!(eval("importe / cantidad").unwrap(), dec!(80));
        assert_eq!(eval("redondear(10 / 3, 2)").unwrap(), dec!(3.33));
        assert_eq!(eval("max(1, pu, 3) - min(4, 2)").unwrap(), dec!(78));
        assert_eq!(eval("abs(-2.5)").unwrap(), dec!(2.5));
    }

    #[test]
    fn errors_are_values_not_panics() {
        assert_eq!(eval("1 / (pu - 80)"), Err(FormulaError::DivisionByZero));
        assert_eq!(eval("999999999999 * 999999999999"), Err(FormulaError::Overflow));
        assert!(matches!(eval("[Otro]"), Err(FormulaError::Reference(_))));
        assert!(matches!(eval("redondear(1, 2.5)"), Err(FormulaError::Reference(_))));
    }

    #[test]
    fn syntax_errors_point_to_the_problem() {
        for bad in ["", "1 +", "(1", "[Peso", "precio * 2", "1..2", "2 3", "foo(1)", "redondear(1)", "1 $ 2", "[]"] {
            assert!(Formula::parse(bad).is_err(), "{bad}");
        }
        let FormulaError::Syntax { pos, .. } = Formula::parse("cantidad * precio").unwrap_err() else { panic!() };
        assert_eq!(pos, 12);
        let deep = "(".repeat(200) + "1" + &")".repeat(200);
        assert!(Formula::parse(&deep).is_err());
        assert!(Formula::parse(&"1+".repeat(400)).is_err());
    }

    #[test]
    fn references_are_listed_once() {
        let f = Formula::parse("cantidad * [Peso kg] + cantidad").unwrap();
        assert_eq!(f.references(), vec![Ref::Builtin(BuiltinRef::Quantity), Ref::Field("Peso kg".into())]);
    }
}
