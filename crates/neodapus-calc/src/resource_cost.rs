//! Costo base y costo final de los recursos (`docs/DISEÑO_M1.2.md` §4.3).
//!
//! Orden fijo de RN‑15 [manual de OPUS, pág. 238]:
//!
//! 1. convertir cada parte a la moneda de la obra, **dividiendo** entre su
//!    factor (`B_N = C_N / TC_N`, `B_E = C_E / TC_E`), sin redondear;
//! 2. aplicar a cada parte su fórmula efectiva, en moneda de la obra;
//! 3. sumar: `B = B_N + B_E` y `F = F_N + F_E`;
//! 4. redondear una sola vez cada suma, a 12 decimales, con el criterio de la
//!    obra.
//!
//! Una parte sin capturar vale cero y su fórmula no se evalúa. Un error de una
//! fórmula deja sin costo final al recurso, con su motivo; nunca se sustituye por
//! otro valor (RN‑26).

use std::collections::{BTreeMap, HashMap};

use neodapus_domain::text::fold;
use neodapus_domain::{
    CapturedPrice, Catalog, ConvertedPrice, CostPart, CostResult, Costing, DomainError, FormulaSource, Money,
    PriceSnapshot, Resource, ResourceId, ResourceKind, RoundingStrategy,
};
use rust_decimal::Decimal;

use crate::formula::{Formula, FormulaError, Vocabulary};
use crate::resource_fields::{FieldFormulas, FieldOutcome};

/// Valor que puede leer una fórmula de costo (RN‑23).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CostVar {
    /// `costo`: la propia parte, ya convertida a la moneda de la obra.
    Cost,
    /// `costo_nacional`: la parte nacional ya convertida (solo en la extranjera).
    NationalCost,
    /// `indice1` a `indice6`, por su número.
    Index(u8),
}

pub type CostFormula = Formula<CostVar>;

/// Nombres que admite la fórmula de cada parte, como se escriben.
pub fn cost_words(part: CostPart) -> &'static [&'static str] {
    match part {
        CostPart::National => &["costo", "indice1", "indice2", "indice3"],
        CostPart::Foreign => &["costo", "costo_nacional", "indice4", "indice5", "indice6"],
    }
}

/// Vocabulario de la fórmula de una parte.
#[derive(Clone, Copy, Debug)]
struct CostWords(CostPart);

/// Nombres de resultados: leer uno haría depender el costo de sí mismo (RN‑24).
const RESULTS: [&str; 12] = [
    "costo_final",
    "costo_base",
    "final",
    "base",
    "final_nacional",
    "final_extranjera",
    "parte_final_nacional",
    "parte_final_extranjera",
    "formula_nacional",
    "formula_extranjera",
    "formula_general",
    "formula_particular",
];

/// `costo final` y `Costo_Final` son el mismo nombre.
fn plain(word: &str) -> String {
    fold(word).split_whitespace().collect::<Vec<_>>().join("_")
}

impl Vocabulary for CostWords {
    type Var = CostVar;

    fn word(&self, pos: usize, word: &str) -> Result<CostVar, FormulaError> {
        let w = plain(word);
        if RESULTS.contains(&w.as_str()) {
            return Err(FormulaError::Cycle { pos, name: word.to_string() });
        }
        let var = cost_words(self.0).iter().find(|x| **x == w).map(|x| match *x {
            "costo" => CostVar::Cost,
            "costo_nacional" => CostVar::NationalCost,
            index => CostVar::Index(index.as_bytes()[index.len() - 1] - b'0'),
        });
        var.ok_or_else(|| FormulaError::Unknown {
            pos,
            name: word.to_string(),
            allowed: match self.0 {
                CostPart::National => "la fórmula nacional usa costo, indice1, indice2 e indice3",
                CostPart::Foreign => "la fórmula extranjera usa costo, costo_nacional, indice4, indice5 e indice6",
            },
        })
    }

    /// Los campos personalizados no se admiten (RN‑65): se rechazan como nombre.
    fn field(&self, pos: usize, name: &str) -> Result<CostVar, FormulaError> {
        match self.word(pos, name) {
            Ok(_) => Err(FormulaError::Syntax { pos, msg: format!("escriba «{name}» sin corchetes") }),
            Err(e) => Err(e),
        }
    }

    fn joins(&self, first: &str, second: &str) -> bool {
        RESULTS.contains(&plain(&format!("{first} {second}")).as_str())
    }
}

/// Lee la fórmula de una parte y comprueba su vocabulario (RN‑24).
pub fn parse_cost_formula(part: CostPart, text: &str) -> Result<CostFormula, FormulaError> {
    CostFormula::parse_with(text, &CostWords(part))
}

/// Cálculo completo de un precio, paso por paso, para mostrarlo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostSteps {
    /// Paso 1: `B_N` y `B_E`.
    pub converted: ConvertedPrice,
    /// Paso 2: `F_N` y `F_E`; `None` si la parte está sin capturar.
    pub national: Option<Result<Decimal, String>>,
    pub foreign: Option<Result<Decimal, String>>,
    /// Pasos 3 y 4: `B` y `F`.
    pub result: CostResult,
}

/// Calcula un precio con los parámetros de su fotografía. Es error solo si no hay
/// costo base; un error de fórmula va dentro del resultado.
pub fn cost_steps(s: &PriceSnapshot, price: &CapturedPrice) -> Result<CostSteps, DomainError> {
    steps_with(s, price, &mut |part, text| parse_cost_formula(part, text))
}

/// Regla de cálculo que usa el dominio para el historial ([`neodapus_domain::CostRule`]).
pub fn resource_cost(s: &PriceSnapshot, price: &CapturedPrice) -> Result<CostResult, DomainError> {
    cost_steps(s, price).map(|x| x.result)
}

/// La regla de cálculo con el redondeo de la obra.
pub fn costing(rounding: RoundingStrategy) -> Costing {
    Costing { rounding, rule: resource_cost }
}

type ParseCost<'a> = &'a mut dyn FnMut(CostPart, &str) -> Result<CostFormula, FormulaError>;

fn steps_with(s: &PriceSnapshot, price: &CapturedPrice, parse: ParseCost<'_>) -> Result<CostSteps, DomainError> {
    let base = s.base_cost(price)?;
    let converted = s.convert(price)?;
    let mut part = |p: CostPart, cost: Option<Decimal>, text: &str, source: FormulaSource| {
        let cost = cost?;
        if source == FormulaSource::None {
            return Some(Ok(cost));
        }
        let value = parse(p, text).and_then(|f| {
            f.eval(&|v| match v {
                CostVar::Cost => Ok(cost),
                CostVar::NationalCost => Ok(converted.national.unwrap_or_default()),
                CostVar::Index(n) => s.indices[usize::from(*n) - 1]
                    .ok_or_else(|| FormulaError::Reference(format!("el índice {n} no está capturado"))),
            })
        });
        Some(match value {
            Ok(v) if v.is_zero() => Ok(Decimal::ZERO),
            Ok(v) if v.is_sign_negative() => Err(format!("{}: el resultado es negativo ({v})", describe(p, source))),
            Ok(v) => Ok(v),
            Err(e) => Err(format!("{}: {e}", describe(p, source))),
        })
    };
    let national = part(CostPart::National, converted.national, &s.formula_national, s.formula_national_source);
    let foreign = part(CostPart::Foreign, converted.foreign, &s.formula_foreign, s.formula_foreign_source);
    let failed: Vec<&str> =
        [&national, &foreign].into_iter().flatten().filter_map(|r| r.as_ref().err()).map(String::as_str).collect();
    let final_cost = if failed.is_empty() {
        let value = |r: &Option<Result<Decimal, String>>| r.clone().and_then(Result::ok).unwrap_or_default();
        value(&national)
            .checked_add(value(&foreign))
            .and_then(|total| s.round_sum(total))
            .ok_or_else(|| "el costo final está fuera de rango".to_string())
    } else {
        Err(failed.join("; "))
    };
    Ok(CostSteps { converted, national, foreign, result: CostResult { base, final_cost } })
}

/// «Fórmula nacional (general)».
fn describe(part: CostPart, source: FormulaSource) -> String {
    format!("fórmula {} ({})", part.key(), source.key())
}

/// Costos derivados de un recurso con la configuración vigente (RN‑16). No se
/// guardan: se recalculan al abrir y con cada cambio.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedCost {
    pub base: Result<Money, String>,
    pub final_cost: Result<Money, String>,
}

/// Costos derivados de todos los recursos con precio de un catálogo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CostTable {
    costs: BTreeMap<ResourceId, DerivedCost>,
    /// Los campos calculados se evalúan al pedirlos: su resultado depende del costo.
    fields: FieldFormulas,
}

impl CostTable {
    pub fn compute(catalog: &Catalog, rounding: RoundingStrategy) -> Self {
        // Cada fórmula distinta se lee una sola vez.
        let mut parsed: HashMap<(CostPart, String), Result<CostFormula, FormulaError>> = HashMap::new();
        let mut costs = BTreeMap::new();
        for r in catalog.resources.all() {
            let Some(price) = &r.price else { continue };
            let snapshot = catalog.price_snapshot(r, rounding);
            let steps = steps_with(&snapshot, price, &mut |part, text| {
                parsed.entry((part, text.to_string())).or_insert_with(|| parse_cost_formula(part, text)).clone()
            });
            let cost = match steps {
                Ok(s) => DerivedCost { base: Ok(s.result.base), final_cost: s.result.final_cost },
                Err(e) => DerivedCost { base: Err(e.to_string()), final_cost: Err(e.to_string()) },
            };
            costs.insert(r.id, cost);
        }
        Self { costs, fields: FieldFormulas::new(catalog, rounding) }
    }

    /// Con qué regla se redondeó.
    pub fn rounding(&self) -> RoundingStrategy {
        self.fields.rounding()
    }

    /// Lo que da un campo calculado en un recurso. `None` si el campo no es calculado o no
    /// vale para él.
    pub fn field(&self, catalog: &Catalog, r: &Resource, field: u64) -> Option<FieldOutcome> {
        self.fields.outcome(catalog, self, r, field)
    }

    /// `None` si el recurso no tiene precio.
    pub fn get(&self, id: ResourceId) -> Option<&DerivedCost> {
        self.costs.get(&id)
    }

    pub fn len(&self) -> usize {
        self.costs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.costs.is_empty()
    }

    /// Recursos sin costo final, con el motivo.
    pub fn errors(&self) -> impl Iterator<Item = (ResourceId, &str)> {
        self.costs.iter().filter_map(|(id, c)| c.final_cost.as_ref().err().map(|e| (*id, e.as_str())))
    }
}

/// `true` si una fórmula tiene algún número que está en la moneda de la obra, como el
/// mínimo de `max(costo, 60)`: con otra moneda diría otra cosa. Una que no se puede leer
/// también cuenta, porque no se sabe.
pub fn is_tied_to_the_currency(part: CostPart, text: &str) -> bool {
    let amount = |v: &CostVar| matches!(v, CostVar::Cost | CostVar::NationalCost);
    !text.trim().is_empty() && !parse_cost_formula(part, text).is_ok_and(|f| f.is_proportional(&amount))
}

/// Fórmulas generales y particulares que dependen de la moneda de la obra
/// ([`is_tied_to_the_currency`]).
pub fn formulas_tied_to_the_currency(catalog: &Catalog) -> usize {
    let own = catalog.resources.all().iter().flat_map(|r| CostPart::ALL.map(|p| (p, r.own_formula(p).unwrap_or(""))));
    let all = catalog.formulas.iter().map(|(_, p, e)| (p, e)).chain(own);
    all.filter(|(p, e)| is_tied_to_the_currency(*p, e)).count()
}

/// Fórmulas generales que no se pueden leer, con el motivo. Desde la interfaz no
/// se puede guardar una así; un archivo podría traerla.
pub fn general_formula_problems(catalog: &Catalog) -> Vec<(ResourceKind, CostPart, FormulaError)> {
    catalog
        .formulas
        .iter()
        .filter_map(|(kind, part, text)| parse_cost_formula(part, text).err().map(|e| (kind, part, e)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_domain::{CALC_VERSION, Currency, CurrencySet, Resource};
    use rust_decimal_macros::dec;

    #[test]
    fn a_formula_is_tied_to_the_currency_unless_it_is_proportional() {
        let mut c = Catalog::default();
        let mut tied = |part, text| {
            c.formulas = Default::default();
            c.formulas.set(ResourceKind::Material, part, text).unwrap();
            formulas_tied_to_the_currency(&c) == 1
        };
        for text in ["costo", "costo * 1.1", "costo * (1 + indice4) / 2", "costo + costo_nacional * 0.5"] {
            assert!(!tied(CostPart::Foreign, text), "{text}");
        }
        for text in ["-(-costo)", "max(costo, costo * indice1)", "costo * redondear(1.155, 2)", "abs(costo)"] {
            assert!(!tied(CostPart::National, text), "{text}");
        }
        for text in ["max(costo, 60)", "costo + 5", "costo + indice1", "redondear(costo, 0)", "100", "costo * costo"] {
            assert!(tied(CostPart::National, text), "{text}");
        }
        assert!(tied(CostPart::National, "precio * 2"), "si no se entiende, se revisa");
    }

    fn date() -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()
    }

    fn price(national: Option<Decimal>, foreign: Option<Decimal>) -> CapturedPrice {
        CapturedPrice { national: national.map(Money), foreign: foreign.map(Money), date: date() }
    }

    /// Obra en `project`, nacional MXN con `tc_n` y extranjera USD con `tc_e`; sin fórmulas.
    fn snapshot(project: &str, tc_n: Decimal, tc_e: Option<Decimal>) -> PriceSnapshot {
        PriceSnapshot {
            currency_project: project.into(),
            currency_national: "MXN".into(),
            currency_foreign: tc_e.map(|_| "USD".into()),
            factor_national: tc_n,
            factor_foreign: tc_e,
            formula_national: String::new(),
            formula_national_source: FormulaSource::None,
            formula_foreign: String::new(),
            formula_foreign_source: FormulaSource::None,
            indices: [None; 6],
            rounding: RoundingStrategy::HalfAwayFromZero,
            calc_version: CALC_VERSION,
        }
    }

    fn with(s: PriceSnapshot, national: &str, foreign: &str) -> PriceSnapshot {
        let source = |f: &str| if f.is_empty() { FormulaSource::None } else { FormulaSource::General };
        PriceSnapshot {
            formula_national: national.into(),
            formula_national_source: source(national),
            formula_foreign: foreign.into(),
            formula_foreign_source: source(foreign),
            ..s
        }
    }

    /// Obra en euros del ejemplo 2 de §4.3, con las fórmulas que se indiquen.
    fn euros(national: &str, foreign: &str) -> PriceSnapshot {
        with(snapshot("EUR", dec!(20), Some(dec!(1.10))), national, foreign)
    }

    fn finals(s: &PriceSnapshot, p: &CapturedPrice) -> Result<Decimal, String> {
        resource_cost(s, p).unwrap().final_cost.map(|m| m.0)
    }

    #[test]
    fn each_currency_setup_gives_the_result_worked_out_by_hand() {
        // (obra, TC_N, TC_E, C_N, C_E, costo base)
        let cases = [
            // Obra = nacional. 200/1 + 10/0.05 = 400. Multiplicar daría 200.5.
            ("MXN", dec!(1), Some(dec!(0.05)), Some(dec!(200)), Some(dec!(10)), dec!(400)),
            // Obra = extranjera. 1000/20 + 10/1 = 60. Multiplicar daría 20 010.
            ("USD", dec!(20), Some(dec!(1)), Some(dec!(1000)), Some(dec!(10)), dec!(60)),
            // Distinta de ambas. 1000/20 + 55/1.10 = 100. Multiplicar daría 20 060.5.
            ("EUR", dec!(20), Some(dec!(1.10)), Some(dec!(1000)), Some(dec!(55)), dec!(100)),
            // Sin moneda extranjera.
            ("MXN", dec!(1), None, Some(dec!(18.405)), None, dec!(18.405)),
            // Una sola parte capturada.
            ("EUR", dec!(20), Some(dec!(1.10)), None, Some(dec!(55)), dec!(50)),
            // Un solo redondeo: 1/3 + 1/3 = 0.666666666667, no 0.666666666666.
            ("EUR", dec!(3), Some(dec!(3)), Some(dec!(1)), Some(dec!(1)), dec!(0.666666666667)),
        ];
        for (project, tc_n, tc_e, c_n, c_e, base) in cases {
            let r = resource_cost(&snapshot(project, tc_n, tc_e), &price(c_n, c_e)).unwrap();
            assert_eq!(r.base.0, base, "{project}");
            assert_eq!(r.final_cost, Ok(r.base), "sin fórmulas, el final es el base (RN‑27)");
        }
        // Costo extranjero sin moneda extranjera: no hay costo base que registrar.
        let e = resource_cost(&snapshot("MXN", dec!(1), None), &price(Some(dec!(1)), Some(dec!(1)))).unwrap_err();
        assert!(e.to_string().contains("no hay moneda extranjera"), "{e}");
    }

    #[test]
    fn example_2_converts_first_and_then_applies_each_formula() {
        let mut s = euros("max(costo, 60)", "redondear(costo * (1 + indice4), 0)");
        s.indices[3] = Some(dec!(0.08));
        let p = price(Some(dec!(1000)), Some(dec!(55)));
        let steps = cost_steps(&s, &p).unwrap();
        assert_eq!(steps.converted, ConvertedPrice { national: Some(dec!(50)), foreign: Some(dec!(50)) });
        assert_eq!((steps.national, steps.foreign), (Some(Ok(dec!(60))), Some(Ok(dec!(54)))));
        assert_eq!(format!("{:.12}", steps.result.base.0), "100.000000000000");
        assert_eq!(format!("{:.12}", steps.result.final_cost.unwrap().0), "114.000000000000");

        // Contraste: aplicar la fórmula antes de convertir da otro número. Si alguien
        // cambia el orden, la comprobación de arriba falla.
        let eval = |part, text: &str, cost: Decimal| {
            let f = parse_cost_formula(part, text).unwrap();
            f.eval(&|v| Ok(if *v == CostVar::Cost { cost } else { dec!(0.08) })).unwrap()
        };
        let wrong = eval(CostPart::National, &s.formula_national, dec!(1000)) / dec!(20)
            + eval(CostPart::Foreign, &s.formula_foreign, dec!(55)) / dec!(1.10);
        assert_eq!(s.round_sum(wrong).unwrap().0, dec!(103.636363636364));
        // Con una fórmula lineal los dos órdenes coinciden: 1000 × 1.1 / 20 = 55.
        let linear = euros("costo * 1.1", "");
        assert_eq!(finals(&linear, &price(Some(dec!(1000)), None)), Ok(dec!(1000) * dec!(1.1) / dec!(20)));
    }

    #[test]
    fn each_part_reads_its_own_words_in_the_currency_of_the_project() {
        let both = price(Some(dec!(1000)), Some(dec!(55))); // B_N = 50, B_E = 50
        let cases = [
            // `costo_nacional` es B_N ya convertida, no 1 000 ni el resultado de la nacional.
            ("costo * 2", "costo + costo_nacional * 0.1", dec!(155)),
            // La constante está en euros: 50 + 7 y 50.
            ("costo + 7", "", dec!(107)),
            // Mayúsculas y acentos no importan.
            ("", "COSTO + Costo_Nacional + Índice5", dec!(153)),
            ("Costo * indice1 / indice2 - índice3", "", dec!(74.5)),
        ];
        for (n, f, expected) in cases {
            let mut s = euros(n, f);
            s.indices = [Some(dec!(1)), Some(dec!(2)), Some(dec!(0.5)), None, Some(dec!(3)), None];
            assert_eq!(finals(&s, &both), Ok(expected), "{n} | {f}");
        }
        // Una parte vacía vale cero y su fórmula no se evalúa, aunque diera error (RN‑14).
        let s = euros("costo + 5", "costo + costo_nacional");
        assert_eq!(finals(&s, &price(None, Some(dec!(55)))), Ok(dec!(50)));
        assert_eq!(finals(&euros("costo / 0", ""), &price(None, Some(dec!(55)))), Ok(dec!(50)));
        // Un cero capturado sí se evalúa.
        assert_eq!(finals(&euros("costo + 5", ""), &price(Some(dec!(0)), None)), Ok(dec!(5)));
    }

    #[test]
    fn failing_formulas_say_why_and_keep_the_base_cost() {
        let p = price(Some(dec!(1000)), Some(dec!(55)));
        let cases = [
            ("costo * indice2", "", "fórmula nacional (general): el índice 2 no está capturado"),
            ("", "min(costo, indice6)", "fórmula extranjera (general): el índice 6 no está capturado"),
            ("costo / (costo - 50)", "", "fórmula nacional (general): división entre cero"),
            ("costo - 51", "", "fórmula nacional (general): el resultado es negativo (-1)"),
            ("costo * 999999999999", "", "fórmula nacional (general): el resultado está fuera de rango"),
            ("max(costo, 999999999999)", "", "el costo final está fuera de rango"),
            ("costo * 2 +", "", "falta un valor al final"),
        ];
        for (n, f, why) in cases {
            let r = resource_cost(&euros(n, f), &p).unwrap();
            assert_eq!(r.base.0, dec!(100), "{n}{f}: el costo base no se pierde");
            let e = r.final_cost.unwrap_err();
            assert!(e.contains(why), "{e}");
        }
        // Si fallan las dos partes, se dicen los dos motivos.
        let e = finals(&euros("costo / 0", "costo - 60"), &p).unwrap_err();
        assert!(e.contains("nacional (general): división") && e.contains("extranjera (general): el resultado"), "{e}");
        // Un resultado de cero es válido y no lleva signo.
        assert_eq!(finals(&euros("-(costo - 50)", "costo * 0"), &p).unwrap().to_string(), "0");
    }

    #[test]
    fn formulas_are_checked_before_they_are_saved() {
        let error = |part, text| parse_cost_formula(part, text).unwrap_err();
        for w in cost_words(CostPart::National) {
            parse_cost_formula(CostPart::National, w).unwrap();
        }
        for w in cost_words(CostPart::Foreign) {
            parse_cost_formula(CostPart::Foreign, w).unwrap();
        }
        // Referencias inexistentes, también las de la otra parte y las de la hoja.
        for (part, text) in [
            (CostPart::National, "costo * indice4"),
            (CostPart::National, "costo + costo_nacional"),
            (CostPart::National, "costo + costo_extranjero"),
            (CostPart::National, "cantidad * 2"),
            (CostPart::National, "costo * indice7"),
            (CostPart::National, "costo * [Peso kg]"),
            (CostPart::Foreign, "costo * indice1"),
            (CostPart::Foreign, "importe"),
        ] {
            assert!(matches!(error(part, text), FormulaError::Unknown { .. }), "{text}");
        }
        let FormulaError::Unknown { pos, name, .. } = error(CostPart::National, "costo * precio") else { panic!() };
        assert_eq!((pos, name.as_str()), (9, "precio"));
        // Ciclos: leer un resultado, escrito como sea.
        for text in ["costo final", "costo * 2 + Costo  Final", "costo_final", "[costo base]", "formula_nacional"] {
            assert!(matches!(error(CostPart::Foreign, text), FormulaError::Cycle { .. }), "{text}");
        }
        // Nada de esto se ejecuta: solo es sintaxis inválida.
        for text in ["", "costo costo", "costo = 1", "costo; 1", "costo ** 2", "eval(costo)", "costo % 2", "1e3"] {
            assert!(parse_cost_formula(CostPart::National, text).is_err(), "{text}");
        }
        assert!(parse_cost_formula(CostPart::National, &"1+".repeat(400)).is_err());
    }

    #[test]
    fn the_sum_is_rounded_once_with_the_rule_of_the_project() {
        use RoundingStrategy as S;
        // 0.000000000003 / 2 = 1.5e-12 y 0.000000000005 / 2 = 2.5e-12.
        let cases = [
            (S::HalfAwayFromZero, dec!(0.000000000002), dec!(0.000000000003)),
            (S::HalfEven, dec!(0.000000000002), dec!(0.000000000002)),
            (S::Truncate, dec!(0.000000000001), dec!(0.000000000002)),
        ];
        for (rounding, a, b) in cases {
            let s = PriceSnapshot { rounding, ..with(snapshot("EUR", dec!(2), None), "costo", "") };
            for (cost, expected) in [(dec!(0.000000000003), a), (dec!(0.000000000005), b)] {
                let r = resource_cost(&s, &price(Some(cost), None)).unwrap();
                assert_eq!((r.base.0, r.final_cost.unwrap().0), (expected, expected), "{rounding:?}");
            }
        }
        // Las fórmulas reciben el valor sin redondear: (1/3) × 3 = 1, no 0.999999999999.
        let s = with(snapshot("EUR", dec!(3), None), "costo * 3000000", "");
        assert_eq!(finals(&s, &price(Some(dec!(1)), None)), Ok(dec!(1000000)));
    }

    #[test]
    fn the_base_cost_matches_an_integer_calculation() {
        // C = a/1000 y TC = b/1000, así que C/TC = a/b. La suma se redondea con
        // enteros de 128 bits, sin usar Decimal, y debe dar lo mismo.
        let mut seed = 20_261_223u64;
        let mut next = |n: u64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 20) % n + 1
        };
        for _ in 0..20_000 {
            let [a, b, c, d] = [next(9_999_999), next(99_999), next(9_999_999), next(99_999)];
            let thousandths = |v: u64| Decimal::new(v as i64, 3);
            let s = snapshot("EUR", thousandths(b), Some(thousandths(d)));
            let r = resource_cost(&s, &price(Some(thousandths(a)), Some(thousandths(c)))).unwrap();
            let [a, b, c, d] = [a, b, c, d].map(i128::from);
            let (n, m) = ((a * d + c * b) * 10i128.pow(12), b * d);
            let expected = Decimal::from_i128_with_scale((2 * n + m) / (2 * m), 12);
            assert_eq!(r.base.0, expected, "{a}/{b} + {c}/{d}");
        }
    }

    #[test]
    fn the_table_uses_the_own_formula_before_the_general_one() {
        let mut c = Catalog { currencies: CurrencySet::default(), ..Catalog::default() };
        c.currencies.foreign = Some(Currency::new("USD", dec!(0.05)));
        let now = chrono::DateTime::UNIX_EPOCH;
        let rounding = RoundingStrategy::default();
        let mut add = |n: u32, own: &str, kind, p| {
            let uid = format!("{n:08}-0000-4000-8000-000000000000");
            let r = Resource {
                formula_national: own.into(),
                price: p,
                ..Resource::new(uid, kind, format!("R{n}"), "x", "pza")
            };
            c.add_resource(r, now, costing(rounding)).unwrap()
        };
        let ten = Some(price(Some(dec!(10)), None));
        let general = add(1, "", ResourceKind::Material, ten);
        let own = add(2, "costo * 3", ResourceKind::Material, ten);
        let bad = add(3, "costo * indice1", ResourceKind::Material, ten);
        let labor = add(4, "", ResourceKind::Labor, ten);
        let unpriced = add(5, "costo * indice1", ResourceKind::Material, None);
        c.formulas.set(ResourceKind::Material, CostPart::National, "costo * 2").unwrap();
        let t = CostTable::compute(&c, rounding);
        let of = |id| t.get(id).unwrap().final_cost.clone().map(|m| m.0);
        assert_eq!((of(general), of(own), of(labor)), (Ok(dec!(20)), Ok(dec!(30)), Ok(dec!(10))));
        assert_eq!(t.get(bad).unwrap().base, Ok(Money(dec!(10))));
        let errors: Vec<_> = t.errors().collect();
        assert_eq!(errors, [(bad, "fórmula nacional (particular): el índice 1 no está capturado")]);
        assert!(t.get(unpriced).is_none(), "sin precio no hay costo que calcular");
        // El registro inicial guardó la fotografía y el motivo de ese momento.
        let rec = c.prices.of(bad).unwrap().last().unwrap();
        assert_eq!(
            rec.price.as_ref().unwrap().final_cost,
            Err("fórmula nacional (particular): el índice 1 no está capturado".into())
        );
        assert!(general_formula_problems(&c).is_empty());
        c.formulas.set(ResourceKind::Tool, CostPart::Foreign, "indice1").unwrap();
        assert_eq!(general_formula_problems(&c).len(), 1);
    }
}
