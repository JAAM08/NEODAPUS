//! Campos calculados del catálogo de recursos (RN‑65 y `docs/DISEÑO_M1.2.md` §5.12).
//!
//! La regla que evita confusiones: una palabra **sin corchetes** solo puede ser un dato o
//! una función del sistema, y lo que va **entre corchetes** solo puede ser un campo. Cada
//! `[campo]` se liga al número interno de un solo campo; si no da uno y solo uno, es error y
//! nunca se elige.
//!
//! Un campo calculado no usa otro calculado y no entra a ningún costo. Sin un dato que usa
//! no hay resultado, y se dice cuál falta.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};

use neodapus_domain::fields::{RESERVED_WORDS, exact_name, similar_field};
use neodapus_domain::text::fold;
use neodapus_domain::{
    Catalog, CurrencySet, FieldFormat, Money, Resource, ResourceField, ResourceFieldKind, ResourceId, ResourceKind,
    ResourceValue, RoundingStrategy, norm_v1,
};
use rust_decimal::Decimal;

use crate::formula::{Formula, FormulaError, MAX_FORMULA_LEN, Vocabulary};
use crate::resource_cost::CostTable;

/// Valor que puede leer un campo calculado del catálogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldVar {
    /// `costo_mn`: el costo capturado, en la moneda nacional.
    National,
    /// `costo_me`: el costo capturado, en la moneda extranjera.
    Foreign,
    /// `costo_base` y `costo_final`, en la moneda de la obra.
    Base,
    Final,
    /// `peso`: kilos por unidad.
    Weight,
    /// `indice1` a `indice6`.
    Index(u8),
    /// Un campo, por su número interno.
    Field(u64),
}

pub type FieldFormula = Formula<FieldVar>;

/// Datos del sistema, como se escriben, con lo que son.
pub const FIELD_DATA: [(&str, &str); 11] = [
    ("costo_mn", "costo capturado, en la moneda nacional"),
    ("costo_me", "costo capturado, en la moneda extranjera"),
    ("costo_base", "costo base, en la moneda de la obra"),
    ("costo_final", "costo final, en la moneda de la obra"),
    ("peso", "kilos por unidad"),
    ("indice1", "índice 1 del recurso"),
    ("indice2", "índice 2 del recurso"),
    ("indice3", "índice 3 del recurso"),
    ("indice4", "índice 4 del recurso"),
    ("indice5", "índice 5 del recurso"),
    ("indice6", "índice 6 del recurso"),
];

fn system_datum(word: &str) -> Option<FieldVar> {
    Some(match fold(word).as_str() {
        "costo_mn" => FieldVar::National,
        "costo_me" => FieldVar::Foreign,
        "costo_base" => FieldVar::Base,
        "costo_final" => FieldVar::Final,
        "peso" => FieldVar::Weight,
        w => FieldVar::Index(w.strip_prefix("indice").and_then(|n| n.parse().ok()).filter(|n| (1..=6).contains(n))?),
    })
}

/// Como se compara un nombre con lo reservado ([`neodapus_domain::fields::check_field_name`]).
fn is_reserved(name: &str) -> bool {
    let bare = |t: &str| norm_v1(t).chars().filter(|c| *c != ' ' && *c != '_').collect::<String>();
    let key = bare(name);
    RESERVED_WORDS.into_iter().any(|w| bare(w) == key)
}

/// Vocabulario de un campo calculado: qué campos puede usar según su alcance.
struct FieldWords<'a> {
    fields: &'a [ResourceField],
    scope: Option<ResourceKind>,
    /// Dónde está cada referencia: el lugar del nombre entre los corchetes y su campo.
    found: RefCell<Vec<(usize, u64)>>,
}

impl<'a> FieldWords<'a> {
    fn new(fields: &'a [ResourceField], scope: Option<ResourceKind>) -> Self {
        Self { fields, scope, found: RefCell::default() }
    }

    /// Uno para «Todos» solo usa los de «Todos»; uno de una naturaleza, esos y los suyos.
    fn usable(&self) -> impl Iterator<Item = &'a ResourceField> {
        let scope = self.scope;
        self.fields.iter().filter(move |f| f.scope.is_none() || f.scope == scope)
    }
}

fn at(pos: usize, name: &str, why: impl std::fmt::Display) -> FormulaError {
    FormulaError::Reference(format!("«{name}», en la posición {pos}: {why}"))
}

impl Vocabulary for FieldWords<'_> {
    type Var = FieldVar;

    fn word(&self, pos: usize, word: &str) -> Result<FieldVar, FormulaError> {
        if let Some(v) = system_datum(word) {
            return Ok(v);
        }
        let key = exact_name(word);
        if ["costo", "costo_nacional"].contains(&fold(word).as_str()) {
            return Err(at(pos, word, "aquí se usa costo_mn, costo_me, costo_base o costo_final"));
        }
        if let Some(f) = self.fields.iter().find(|f| exact_name(&f.name) == key) {
            return Err(at(pos, word, format!("es un campo; escriba [{}]", f.name)));
        }
        Err(at(
            pos,
            word,
            "no es un dato del sistema. Los hay de costo (costo_mn, costo_me, costo_base, costo_final), \
             peso e indice1 a indice6; un campo va entre corchetes",
        ))
    }

    fn field(&self, start: usize, name: &str) -> Result<FieldVar, FormulaError> {
        use ResourceFieldKind as K;
        let pos = start + 1;
        let key = exact_name(name);
        let same: Vec<&ResourceField> = self.usable().filter(|f| exact_name(&f.name) == key).collect();
        if is_reserved(name) {
            let why = match same.first() {
                Some(f) => format!("el campo «{}» tiene un nombre reservado; renómbrelo para poder usarlo", f.name),
                None => "es del sistema y va sin corchetes".into(),
            };
            return Err(at(pos, name, why));
        }
        let field = match same.as_slice() {
            [one] => *one,
            [] => {
                let elsewhere = self.fields.iter().find(|f| exact_name(&f.name) == key);
                let why = match (elsewhere, similar_field(name, self.usable())) {
                    (Some(f), _) => {
                        let own = self.scope.map_or("todos los recursos", ResourceKind::catalog_label);
                        format!("ese campo solo existe en {}, y esta fórmula es para {own}", f.scope_label())
                    }
                    (None, Some(f)) => format!("no existe ese campo. ¿Quiso decir [{}]?", f.name),
                    (None, None) => "no existe ese campo".into(),
                };
                return Err(at(pos, name, why));
            }
            [first, ..] => {
                let n = same.len();
                let count = if n == 2 { "dos".to_string() } else { n.to_string() };
                let why = format!("hay {count} campos «{}» que valen aquí; renombre uno", first.name);
                return Err(at(pos, name, why));
            }
        };
        match field.kind {
            K::Number => {}
            K::Formula => return Err(at(pos, name, "es calculado, y un calculado no puede usar otro")),
            k => return Err(at(pos, name, format!("es de tipo {} y aquí solo entran números", k.label()))),
        }
        if let Some(p) = field.problems().first() {
            return Err(at(pos, name, format!("ese campo está mal definido ({p})")));
        }
        self.found.borrow_mut().push((start, field.id));
        Ok(FieldVar::Field(field.id))
    }
}

/// Lee la fórmula de un campo calculado con ese alcance y liga cada referencia.
pub fn parse_field_formula(
    fields: &[ResourceField],
    scope: Option<ResourceKind>,
    text: &str,
) -> Result<FieldFormula, FormulaError> {
    FieldFormula::parse_with(text, &FieldWords::new(fields, scope))
}

/// La misma fórmula con otro nombre para un campo: cambia solo las referencias ligadas a él,
/// por su posición. `None` si no lo usa. Es un error si no se entiende.
pub fn rename_reference(
    fields: &[ResourceField],
    scope: Option<ResourceKind>,
    text: &str,
    field: u64,
    new_name: &str,
) -> Result<Option<String>, FormulaError> {
    let words = FieldWords::new(fields, scope);
    FieldFormula::parse_with(text, &words)?;
    let places: Vec<usize> = words.found.borrow().iter().filter(|(_, f)| *f == field).map(|(p, _)| *p).collect();
    if places.is_empty() {
        return Ok(None);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut next = 0;
    for p in places {
        out.extend(&chars[next..p]);
        out.push_str(new_name);
        next = p + chars[p..].iter().position(|c| *c == ']').unwrap_or(0);
    }
    out.extend(&chars[next..]);
    Ok(Some(out))
}

/// Lo que da un campo calculado en un recurso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldOutcome {
    Value(Decimal),
    /// Falta un dato que la fórmula usa. Dice cuál.
    Missing(String),
    /// La fórmula o un dato tienen un error.
    Error(String),
}

/// Las fórmulas de los campos calculados, ya leídas. El resultado de cada recurso se calcula
/// al pedirlo: con 50 000 recursos solo cuestan los que se ven, se filtran o se ordenan.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldFormulas {
    rounding: RoundingStrategy,
    formulas: HashMap<u64, Result<FieldFormula, String>>,
}

impl FieldFormulas {
    pub fn new(catalog: &Catalog, rounding: RoundingStrategy) -> Self {
        let all = catalog.fields.all();
        let own = all.iter().filter(|f| f.kind == ResourceFieldKind::Formula);
        Self { rounding, formulas: own.map(|f| (f.id, usable_formula(all, f))).collect() }
    }

    pub(crate) fn rounding(&self) -> RoundingStrategy {
        self.rounding
    }

    pub(crate) fn outcome(
        &self,
        catalog: &Catalog,
        costs: &CostTable,
        r: &Resource,
        field: u64,
    ) -> Option<FieldOutcome> {
        let formula = self.formulas.get(&field)?;
        let f = catalog.fields.get(field).filter(|f| f.applies_to(r.kind))?;
        Some(match formula {
            Err(e) => FieldOutcome::Error(e.clone()),
            Ok(x) => evaluate(x, f, r, catalog, costs, self.rounding),
        })
    }
}

/// Valores de los campos calculados de todos los recursos.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldTable {
    values: HashMap<(ResourceId, u64), FieldOutcome>,
}

impl FieldTable {
    pub fn compute(catalog: &Catalog, costs: &CostTable, rounding: RoundingStrategy) -> Self {
        let mut values = HashMap::new();
        for f in catalog.fields.all().iter().filter(|f| f.kind == ResourceFieldKind::Formula) {
            let formula = usable_formula(catalog.fields.all(), f);
            for r in catalog.resources.all().iter().filter(|r| f.applies_to(r.kind)) {
                let out = match &formula {
                    Err(e) => FieldOutcome::Error(e.clone()),
                    Ok(x) => evaluate(x, f, r, catalog, costs, rounding),
                };
                values.insert((r.id, f.id), out);
            }
        }
        Self { values }
    }

    /// `None` si el campo no es calculado o no vale para el recurso.
    pub fn get(&self, resource: ResourceId, field: u64) -> Option<&FieldOutcome> {
        self.values.get(&(resource, field))
    }
}

/// La fórmula de un campo bien definido, o por qué no se puede usar.
fn usable_formula(fields: &[ResourceField], f: &ResourceField) -> Result<FieldFormula, String> {
    if let Some(p) = f.problems().into_iter().next() {
        return Err(p);
    }
    parse_field_formula(fields, f.scope, &f.expression).map_err(|e| e.to_string())
}

fn evaluate(
    formula: &FieldFormula,
    field: &ResourceField,
    r: &Resource,
    catalog: &Catalog,
    costs: &CostTable,
    rounding: RoundingStrategy,
) -> FieldOutcome {
    // Primero se junta todo lo que falta: así el aviso no obliga a ir de uno en uno.
    let mut data: HashMap<FieldVar, Decimal> = HashMap::new();
    let mut missing: Vec<String> = Vec::new();
    for v in formula.references() {
        let captured = |m: Option<Money>| m.map(|m| Ok(m.0));
        let derived = |cost: Option<&Result<Money, String>>| cost.map(|c| c.clone().map(|m| m.0));
        let cost = costs.get(r.id);
        let (name, value): (String, Option<Result<Decimal, String>>) = match v {
            FieldVar::National => ("el costo nacional".into(), captured(r.price.and_then(|p| p.national))),
            FieldVar::Foreign => ("el costo extranjero".into(), captured(r.price.and_then(|p| p.foreign))),
            FieldVar::Base => ("el costo".into(), derived(cost.map(|c| &c.base))),
            FieldVar::Final => ("el costo".into(), derived(cost.map(|c| &c.final_cost))),
            FieldVar::Weight => ("el peso".into(), r.weight_kg.map(Ok)),
            FieldVar::Index(n) => (format!("el índice {n}"), r.indices[usize::from(n) - 1].map(Ok)),
            FieldVar::Field(id) => {
                let name = catalog.fields.get(id).map(|f| f.name.clone()).unwrap_or_default();
                let value = match r.values.get(&id) {
                    Some(ResourceValue::Number(n)) => Some(Ok(*n)),
                    Some(_) => Some(Err(format!("el valor de «{name}» no es un número"))),
                    None => None,
                };
                (format!("«{name}»"), value)
            }
        };
        match value {
            Some(Ok(d)) => {
                data.insert(v, d);
            }
            Some(Err(e)) => return FieldOutcome::Error(e),
            None if !missing.contains(&name) => missing.push(name),
            None => {}
        }
    }
    if !missing.is_empty() {
        let last = missing.pop().unwrap_or_default();
        let list = if missing.is_empty() { last } else { format!("{} y {last}", missing.join(", ")) };
        return FieldOutcome::Missing(format!("Falta {list}"));
    }
    let lookup = |v: &FieldVar| {
        data.get(v).copied().ok_or_else(|| FormulaError::Reference("falta un dato de la fórmula".into()))
    };
    match formula.eval(&lookup) {
        Ok(v) => FieldOutcome::Value(Money(v).round(field.decimals, rounding).0),
        Err(e) => FieldOutcome::Error(e.to_string()),
    }
}

/// Lo que está mal en las definiciones del catálogo: cada campo, con su motivo. Un texto
/// más largo que su límite no está aquí: es un valor, no una definición.
pub fn field_problems(catalog: &Catalog) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    for f in catalog.fields_in_order() {
        let problems = f.problems();
        let sound = problems.is_empty();
        out.extend(problems.into_iter().map(|p| (f.id, p)));
        if sound
            && f.kind == ResourceFieldKind::Formula
            && let Err(e) = parse_field_formula(catalog.fields.all(), f.scope, &f.expression)
        {
            out.push((f.id, e.to_string()));
        }
    }
    out
}

/// Los campos calculados que usan un campo, por su número. Los que no se entienden no se
/// pueden revisar y van aparte.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldUse {
    pub used_by: Vec<u64>,
    pub unreadable: Vec<u64>,
}

pub fn field_use(catalog: &Catalog, field: u64) -> FieldUse {
    let mut out = FieldUse::default();
    for f in catalog.fields_in_order().into_iter().filter(|f| f.kind == ResourceFieldKind::Formula) {
        match parse_field_formula(catalog.fields.all(), f.scope, &f.expression) {
            Ok(x) if x.references().contains(&FieldVar::Field(field)) => out.used_by.push(f.id),
            Ok(_) => {}
            Err(_) => out.unreadable.push(f.id),
        }
    }
    out
}

/// Aviso si un campo calculado junta importes de monedas distintas, o si su resultado dice
/// otra. No se convierte nada ni se impide: la fórmula puede traer su propio factor.
pub fn currency_warning(fields: &[ResourceField], set: &CurrencySet, f: &ResourceField) -> Option<String> {
    let formula = parse_field_formula(fields, f.scope, &f.expression).ok()?;
    let mut codes: BTreeSet<String> = BTreeSet::new();
    for v in formula.references() {
        let code = match v {
            FieldVar::National => Some(set.national.code.clone()),
            FieldVar::Foreign => set.foreign.as_ref().map(|c| c.code.clone()),
            FieldVar::Base | FieldVar::Final => Some(set.project.code.clone()),
            FieldVar::Field(id) => {
                fields.iter().find(|x| x.id == id && x.format == FieldFormat::Currency).map(|x| x.currency.clone())
            }
            FieldVar::Weight | FieldVar::Index(_) => None,
        };
        codes.extend(code);
    }
    let list = |c: &BTreeSet<String>| c.iter().cloned().collect::<Vec<_>>().join(" y ");
    if codes.len() > 1 {
        return Some(format!("la fórmula junta importes en {} y no se convierten", list(&codes)));
    }
    let own = (f.format == FieldFormat::Currency).then_some(&f.currency)?;
    let other = codes.iter().next().filter(|c| *c != own)?;
    Some(format!("el resultado dice {own} y la fórmula usa importes en {other}; no se convierten"))
}

/// Comprueba la fórmula de un campo calculado que se va a guardar.
pub fn check_field_formula(fields: &[ResourceField], f: &ResourceField) -> Result<FieldFormula, FormulaError> {
    if f.expression.chars().count() > MAX_FORMULA_LEN {
        let msg = format!("mide {} caracteres y se admiten {MAX_FORMULA_LEN}", f.expression.chars().count());
        return Err(FormulaError::Reference(format!("la fórmula de «{}» {msg}", f.name)));
    }
    parse_field_formula(fields, f.scope, &f.expression)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource_cost::costing;
    use chrono::{NaiveDate, TimeZone, Utc};
    use neodapus_domain::{CapturedPrice, Currency};
    use rust_decimal_macros::dec;

    const MAT: Option<ResourceKind> = Some(ResourceKind::Material);

    fn number(id: u64, name: &str, scope: Option<ResourceKind>) -> ResourceField {
        ResourceField { id, ..ResourceField::new(scope, name, ResourceFieldKind::Number) }
    }
    fn formula(name: &str, scope: Option<ResourceKind>, text: &str) -> ResourceField {
        ResourceField { expression: text.into(), ..ResourceField::new(scope, name, ResourceFieldKind::Formula) }
    }

    /// Un material de 1 500 con peso 2 y los campos dados, con su valor.
    fn catalog(fields: &[(ResourceField, Option<Decimal>)]) -> (Catalog, ResourceId) {
        let mut c = Catalog::default();
        let mut r = Resource::new("0b1f9d3e-6c1a-4a53-9a34-5f1d6c1f0001", ResourceKind::Material, "A", "Cable", "m");
        for (f, v) in fields {
            let id = c.fields.add(f.clone()).unwrap();
            r.values.extend(v.map(|v| (id, ResourceValue::Number(v))));
        }
        r.weight_kg = Some(dec!(2));
        r.price = Some(CapturedPrice {
            national: Some(Money(dec!(1500))),
            foreign: None,
            date: NaiveDate::from_ymd_opt(2026, 12, 28).unwrap(),
        });
        let at = Utc.with_ymd_and_hms(2026, 12, 28, 12, 0, 0).unwrap();
        let id = c.add_resource(r, at, costing(RoundingStrategy::default())).unwrap();
        (c, id)
    }

    fn value(c: &Catalog, r: ResourceId, scope: Option<ResourceKind>, text: &str) -> FieldOutcome {
        let mut c = c.clone();
        let f = c.fields.add(formula("Resultado", scope, text)).unwrap();
        let costs = CostTable::compute(&c, RoundingStrategy::default());
        FieldTable::compute(&c, &costs, RoundingStrategy::default()).get(r, f).unwrap().clone()
    }

    fn rejected(c: &Catalog, scope: Option<ResourceKind>, text: &str) -> String {
        parse_field_formula(c.fields.all(), scope, text).unwrap_err().to_string()
    }

    #[test]
    fn system_data_and_fields_never_mix() {
        let (c, r) =
            catalog(&[(number(0, "Flete a obra", None), Some(dec!(3))), (number(0, "Merma %", MAT), Some(dec!(12.5)))]);
        assert_eq!(value(&c, r, MAT, "costo_final / peso"), FieldOutcome::Value(dec!(750.00)));
        assert_eq!(value(&c, r, MAT, "Costo_Base * [Merma %] / 100"), FieldOutcome::Value(dec!(187.50)));
        assert_eq!(value(&c, r, MAT, "redondear([ flete A OBRA ] * 2, 0) + costo_mn"), FieldOutcome::Value(dec!(1506)));
        assert!(rejected(&c, MAT, "[costo_base] * 2").contains("sin corchetes"));
        assert!(rejected(&c, MAT, "costo * 2").contains("costo_mn"));
    }

    /// CF‑02: un campo que se llama «peso» nunca se confunde con el peso.
    #[test]
    fn a_field_called_like_a_system_datum_is_never_read_as_it() {
        let (c, r) = catalog(&[(number(0, "peso", MAT), Some(dec!(5)))]);
        assert_eq!(value(&c, r, MAT, "peso"), FieldOutcome::Value(dec!(2)));
        assert!(rejected(&c, MAT, "[peso]").contains("renómbrelo"));
        assert!(field_problems(&c)[0].1.contains("reservado"));
    }

    /// Un campo de otra naturaleza no tiene resultado en ese recurso.
    #[test]
    fn a_calculated_field_of_another_kind_says_nothing() {
        let (mut c, r) = catalog(&[]);
        let own = c.fields.add(formula("Propio", MAT, "peso * 2")).unwrap();
        let other = c.fields.add(formula("Ajeno", Some(ResourceKind::Tool), "peso * 2")).unwrap();
        let costs = CostTable::compute(&c, RoundingStrategy::default());
        let get = |f| costs.field(&c, c.resources.get(r).unwrap(), f);
        assert_eq!((get(own), get(other)), (Some(FieldOutcome::Value(dec!(4))), None));
    }

    /// CF‑03.
    #[test]
    fn accents_and_the_n_with_tilde_count() {
        let (c, r) = catalog(&[
            (number(0, "Límite", None), Some(dec!(10))),
            (number(0, "Año", None), Some(dec!(20))),
            (number(0, "Ano", None), Some(dec!(5))),
        ]);
        assert_eq!(value(&c, r, None, "[Límite] + [Año] - [Ano]"), FieldOutcome::Value(dec!(25)));
        let e = rejected(&c, None, "[Limite]");
        assert!(e.contains("[Límite]") && e.contains("posición 2"), "{e}");
    }

    /// CF‑04.
    #[test]
    fn a_reference_that_does_not_exist_says_its_name_and_place() {
        let (c, _) = catalog(&[(number(0, "Calibre", MAT), None)]);
        for (scope, text, name, pos, tip) in [
            (MAT, "[Calibr] * 2", "Calibr", 2, "[Calibre]"),
            (MAT, "Calibre * 2", "Calibre", 1, "escriba [Calibre]"),
            (MAT, "2 + costo_total", "costo_total", 5, "no es un dato del sistema"),
            (None, "[Calibre]", "Calibre", 2, "solo existe en Materiales"),
        ] {
            let e = rejected(&c, scope, text);
            assert!(e.contains(&format!("«{name}», en la posición {pos}")) && e.contains(tip), "{text}: {e}");
        }
    }

    /// CF‑05: con dos «Calibre» no se elige ninguno.
    #[test]
    fn an_ambiguous_reference_is_never_resolved() {
        let (mut c, r) =
            catalog(&[(number(0, "Calibre", None), Some(dec!(1))), (number(0, "calibre", MAT), Some(dec!(2)))]);
        assert!(rejected(&c, MAT, "[Calibre] * 10").contains("hay dos campos"));
        assert!(matches!(value(&c, r, MAT, "[Calibre] * 10"), FieldOutcome::Error(e) if e.contains("dos campos")));
        assert_eq!(c.clashing_fields(), [(1, 2)]);
        c.fields.replace(number(1, "Calibre general", None)).unwrap();
        assert_eq!(value(&c, r, MAT, "[Calibre] * 10"), FieldOutcome::Value(dec!(20)));
        assert!(c.clashing_fields().is_empty());
    }

    #[test]
    fn a_calculated_field_uses_numbers_only_and_no_other_calculated() {
        let text = ResourceField::new(None, "Norma", ResourceFieldKind::Text);
        let (mut c, _) = catalog(&[(text, None)]);
        c.fields.add(formula("Doble", None, "peso * 2")).unwrap();
        assert!(rejected(&c, None, "[Norma]").contains("solo entran números"));
        assert!(rejected(&c, None, "[Doble] + 1").contains("calculado"));
    }

    /// Decisión 3: sin un dato no hay resultado, y se dice cuál.
    #[test]
    fn a_missing_datum_is_named_and_never_counts_as_zero() {
        let (c, r) = catalog(&[(number(0, "Flete", None), None)]);
        for (text, what) in [
            ("costo_final / peso + indice1", "Falta el índice 1"),
            ("costo_me", "Falta el costo extranjero"),
            ("[Flete] + indice2 + [Flete]", "Falta «Flete» y el índice 2"),
            ("min(peso, [Flete])", "Falta «Flete»"),
        ] {
            assert_eq!(value(&c, r, None, text), FieldOutcome::Missing(what.into()), "{text}");
        }
        assert!(matches!(value(&c, r, None, "peso / 0"), FieldOutcome::Error(e) if e.contains("cero")));
        let mut without = c.clone();
        without.resources.replace(Resource { price: None, ..c.resources.get(r).unwrap().clone() }).unwrap();
        assert_eq!(value(&without, r, None, "costo_final / peso"), FieldOutcome::Missing("Falta el costo".into()));
        let failing = Resource { formula_national: "costo / 0".into(), ..c.resources.get(r).unwrap().clone() };
        let mut bad = c.clone();
        bad.resources.replace(failing).unwrap();
        assert!(matches!(value(&bad, r, None, "costo_final / peso"), FieldOutcome::Error(_)));
        assert_eq!(value(&bad, r, None, "costo_base / peso"), FieldOutcome::Value(dec!(750)));
    }

    /// CF‑06: solo cambian las referencias ligadas a ese campo.
    #[test]
    fn renaming_touches_only_the_linked_references() {
        let fields = [number(1, "Flete", None), number(2, "Flete extra", None), number(3, "Fletes", None)];
        let to = |t: &str| rename_reference(&fields, None, t, 1, "Acarreo").unwrap();
        assert_eq!(to("[Flete]*2").unwrap(), "[Acarreo]*2");
        assert_eq!(to("[ flete ] + [Flete extra]").unwrap(), "[Acarreo] + [Flete extra]");
        assert_eq!(to("[Fletes] - [Flete]").unwrap(), "[Fletes] - [Acarreo]");
        assert_eq!(to(" ( [FLETE] + [Flete] ) * [Flete]").unwrap(), " ( [Acarreo] + [Acarreo] ) * [Acarreo]");
        assert_eq!(to("[Fletes] * 2"), None);
        assert!(rename_reference(&fields, None, "[Flete] * (", 1, "Acarreo").is_err());
    }

    #[test]
    fn a_formula_that_mixes_currencies_warns_and_converts_nothing() {
        let money = |id, name: &str, code: &str| ResourceField {
            format: FieldFormat::Currency,
            currency: code.into(),
            ..number(id, name, None)
        };
        let fields = [money(1, "Flete", "USD"), number(2, "Piezas", None)];
        let set = CurrencySet { foreign: Some(Currency::new("USD", dec!(0.05))), ..CurrencySet::default() };
        let warn = |text: &str, code: &str| {
            let f = formula("X", None, text);
            let f = if code.is_empty() {
                f
            } else {
                ResourceField { format: FieldFormat::Currency, currency: code.into(), ..f }
            };
            currency_warning(&fields, &set, &f)
        };
        assert!(warn("[Flete] + costo_mn", "MXN").unwrap().contains("MXN y USD"));
        assert!(warn("[Flete] * 2", "MXN").unwrap().contains("dice MXN"));
        assert_eq!(warn("[Flete] + costo_me", "USD"), None);
        assert_eq!(warn("[Piezas] * peso", "USD"), None, "sin moneda no cuenta");
        assert!(warn("costo_final + costo_me", "").is_some());
    }

    /// CF‑05a (a): la fórmula se conserva y sale como error.
    #[test]
    fn a_formula_that_cannot_be_read_is_reported_and_kept() {
        let (mut c, r) = catalog(&[(number(0, "Calibre", None), Some(dec!(1)))]);
        let id = c.fields.add(formula("Mala", None, "[Calibre] * (")).unwrap();
        c.check().unwrap();
        assert_eq!(field_problems(&c).iter().map(|(f, _)| *f).collect::<Vec<_>>(), [id]);
        assert_eq!(field_use(&c, 1), FieldUse { used_by: vec![], unreadable: vec![id] });
        let costs = CostTable::default();
        let t = FieldTable::compute(&c, &costs, RoundingStrategy::default());
        assert!(matches!(t.get(r, id), Some(FieldOutcome::Error(_))));
    }
}
