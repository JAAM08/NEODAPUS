//! Monedas y fórmulas de costo: lo que la interfaz necesita antes de ejecutar un
//! comando (comprobar, comparar, vista previa) y los avisos de validación.

use std::collections::BTreeMap;

use neodapus_calc::{CostSteps, CostTable, cost_steps, resource_cost::general_formula_problems};
use neodapus_domain::{
    CapturedPrice, Catalog, CostFormulaSet, CostPart, Currency, CurrencySet, FormulaSource, Money, PriceSnapshot,
    Resource, ResourceId, ResourceKind,
};
use rust_decimal::Decimal;

use crate::command::Command;
use crate::currency_change::{CurrencyImpact, KeptAmounts, currency_impact};
use crate::document::ProjectDocument;
use crate::error::AppError;
use crate::validation::{Issue, Severity};

/// Recursos de muestra de la vista previa.
pub const PREVIEW_SAMPLES: usize = 3;

/// Un recurso antes y después del cambio de monedas. El costo base está en la
/// moneda de la obra (la de antes y la de después).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewRow {
    pub id: ResourceId,
    pub label: String,
    pub before: Result<Money, String>,
    pub after: Result<Money, String>,
}

/// Efecto de un cambio de monedas, sin aplicarlo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CurrencyPreview {
    pub samples: Vec<PreviewRow>,
    /// Recursos cuyo costo base cambia y total de recursos con precio.
    pub changed: usize,
    pub priced: usize,
    /// Importes que no se convierten y se leerían en otra moneda.
    pub kept: Vec<KeptAmounts>,
    /// Lo que conviene revisar a mano.
    pub notes: Vec<String>,
}

/// Comprueba unas monedas contra la obra y calcula su vista previa. `new` debe
/// venir ya ordenada ([`CurrencySet::tidy`]). Es error si no se podrían aplicar.
pub fn preview_currencies(doc: &ProjectDocument, new: &CurrencySet) -> Result<CurrencyPreview, AppError> {
    new.check_form(&doc.catalog.currencies)?;
    // Lo que solo hace falta aceptar no impide ver la vista previa.
    check_currency_change(doc, new, true)?;
    let rounding = doc.info.rounding.strategy;
    let mut after_catalog = doc.catalog.clone();
    after_catalog.set_currencies(new.clone())?;
    let (before, after) = (CostTable::compute(&doc.catalog, rounding), CostTable::compute(&after_catalog, rounding));
    let CurrencyImpact { kept, notes, .. } = currency_impact(doc, new);
    let mut out = CurrencyPreview { priced: before.len(), kept, notes, ..CurrencyPreview::default() };
    let (mut changed, mut same) = (Vec::new(), Vec::new());
    for r in doc.catalog.resources.all() {
        let (Some(b), Some(a)) = (before.get(r.id), after.get(r.id)) else { continue };
        let row = || PreviewRow {
            id: r.id,
            label: format!("{} · {}", r.code, r.description),
            before: b.base.clone(),
            after: a.base.clone(),
        };
        if a.base != b.base {
            out.changed += 1;
            // Primero los que cambian y, de esos, los que tienen costo en moneda extranjera.
            if r.price.is_some_and(|p| p.foreign.is_some()) {
                changed.insert(changed.iter().filter(|(f, _)| *f).count(), (true, row()));
            } else if changed.len() < PREVIEW_SAMPLES {
                changed.push((false, row()));
            }
            changed.truncate(PREVIEW_SAMPLES);
        } else if same.len() < PREVIEW_SAMPLES {
            same.push(row());
        }
    }
    out.samples = changed.into_iter().map(|(_, r)| r).chain(same).take(PREVIEW_SAMPLES).collect();
    Ok(out)
}

/// Rechaza un cambio de monedas que no se puede hacer, o uno que dejaría importes
/// en otra moneda sin que se haya aceptado. Lo comprueba el propio comando, así
/// que ningún camino (diálogo, importar parámetros) lo hace en silencio.
pub fn check_currency_change(doc: &ProjectDocument, new: &CurrencySet, keep_amounts: bool) -> Result<(), AppError> {
    let impact = currency_impact(doc, new);
    if !impact.blocked.is_empty() {
        return Err(AppError::Invalid(format!("{}.", capitalized(&impact.blocked.join("; ")))));
    }
    if impact.kept.is_empty() || keep_amounts {
        return Ok(());
    }
    let list = impact.kept.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ");
    Err(AppError::Invalid(format!("Hay importes que no se convierten y cambiarían de moneda: {list}.")))
}

fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Comandos que dejan en la obra esas monedas y fórmulas generales; ninguno si ya
/// son las que tiene. `keep_amounts`: ver [`Command::SetCurrencies`].
pub fn apply_settings(
    catalog: &Catalog,
    currencies: &CurrencySet,
    formulas: &CostFormulaSet,
    keep_amounts: bool,
) -> Vec<Command> {
    let mut out = Vec::new();
    if *currencies != catalog.currencies {
        out.push(Command::SetCurrencies { set: Box::new(currencies.clone()), keep_amounts });
    }
    for kind in ResourceKind::ALL {
        for part in CostPart::ALL {
            let new = formulas.get(kind, part);
            if new != catalog.formulas.get(kind, part) {
                let expression = new.unwrap_or_default().to_string();
                out.push(Command::SetCostFormula { kind, part, expression });
            }
        }
    }
    out
}

/// Recursos de una naturaleza a los que llega la fórmula general de una parte y
/// los que usan una propia.
pub fn formula_reach(catalog: &Catalog, kind: ResourceKind, part: CostPart) -> (usize, usize) {
    let own = catalog.resources.of_kind(kind).filter(|r| r.own_formula(part).is_some()).count();
    (catalog.resources.count_of(kind) - own, own)
}

/// Prueba una fórmula general sin guardarla: calcula un precio y unos índices con
/// las monedas de la obra, `text` en la parte indicada y la fórmula general vigente
/// en la otra. No toca ningún recurso.
pub fn try_formula(
    doc: &ProjectDocument,
    kind: ResourceKind,
    part: CostPart,
    text: &str,
    price: &CapturedPrice,
    indices: [Option<Decimal>; 6],
) -> Result<(PriceSnapshot, CostSteps), AppError> {
    price.check()?;
    let probe = Resource { indices, ..Resource::new(String::new(), kind, "prueba", "prueba", "pza") };
    let mut snapshot = doc.catalog.price_snapshot(&probe, doc.info.rounding.strategy);
    let text = text.trim();
    let source = if text.is_empty() { FormulaSource::None } else { FormulaSource::General };
    match part {
        CostPart::National => (snapshot.formula_national, snapshot.formula_national_source) = (text.into(), source),
        CostPart::Foreign => (snapshot.formula_foreign, snapshot.formula_foreign_source) = (text.into(), source),
    }
    let steps = cost_steps(&snapshot, price)?;
    Ok((snapshot, steps))
}

/// Cálculo paso a paso del costo de una ficha, esté o no guardada, con las monedas y
/// fórmulas vigentes. `None` si no tiene costo capturado.
pub fn breakdown(doc: &ProjectDocument, r: &Resource) -> Option<Result<(PriceSnapshot, CostSteps), String>> {
    let price = r.price?;
    let snapshot = doc.catalog.price_snapshot(r, doc.info.rounding.strategy);
    Some(cost_steps(&snapshot, &price).map(|steps| (snapshot, steps)).map_err(|e| e.to_string()))
}

/// Equivalencia para leer un factor al derecho: «1 USD = 20 MXN».
pub fn reading(c: &Currency, project: &Currency) -> Option<String> {
    let inverse = Decimal::ONE.checked_div(c.factor)?;
    Some(format!("1 {} = {} {}", c.code, inverse.round_dp(6).normalize(), project.code))
}

/// Observaciones de los costos: un renglón por naturaleza y motivo, con las
/// primeras claves (RN‑26).
pub fn cost_issues(doc: &ProjectDocument, costs: &CostTable) -> Vec<Issue> {
    let catalog = &doc.catalog;
    let issue = |severity, message| Issue { severity, node: None, message };
    let mut out: Vec<Issue> = general_formula_problems(catalog)
        .into_iter()
        .map(|(kind, part, e)| {
            issue(Severity::Error, format!("Fórmula {} general de {}: {e}.", part.key(), kind.catalog_label()))
        })
        .collect();
    let mut groups: BTreeMap<(ResourceKind, &str), Vec<&str>> = BTreeMap::new();
    for (id, why) in costs.errors() {
        if let Some(r) = catalog.resources.get(id) {
            groups.entry((r.kind, why)).or_default().push(r.code.as_str());
        }
    }
    for ((kind, why), codes) in groups {
        let list = codes.iter().take(5).map(|c| format!("«{c}»")).collect::<Vec<_>>().join(", ");
        let more = if codes.len() > 5 { "…" } else { "" };
        out.push(issue(
            Severity::Error,
            format!("{}: {} recurso(s) sin costo final ({list}{more}): {why}.", kind.catalog_label(), codes.len()),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use neodapus_calc::costing;
    use neodapus_domain::{PriceChange, PriceMeta, ProjectInfo, RoundingStrategy};
    use rust_decimal_macros::dec;

    use super::*;
    use crate::command::ResourceFormulas;
    use crate::session::Session;

    fn price(national: Option<Decimal>, foreign: Option<Decimal>) -> Option<CapturedPrice> {
        let date = chrono::NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
        Some(CapturedPrice { national: national.map(Money), foreign: foreign.map(Money), date })
    }

    fn set(project: &str, national: (&str, Decimal), foreign: Option<(&str, Decimal)>) -> CurrencySet {
        CurrencySet {
            project: Currency::new(project, dec!(1)),
            national: Currency::new(national.0, national.1),
            foreign: foreign.map(|(c, f)| Currency::new(c, f)),
        }
    }

    /// Obra en euros del ejemplo 2 del diseño: M1 con las dos partes, M2 solo
    /// nacional, L1 mano de obra y T1 sin precio.
    fn doc() -> (ProjectDocument, Vec<ResourceId>) {
        let mut d = ProjectDocument::new(ProjectInfo::default());
        d.catalog.currencies = set("EUR", ("MXN", dec!(20)), Some(("USD", dec!(1.10))));
        let rows = [
            (ResourceKind::Material, "M1", price(Some(dec!(1000)), Some(dec!(55)))),
            (ResourceKind::Material, "M2", price(Some(dec!(200)), None)),
            (ResourceKind::Labor, "L1", price(Some(dec!(640)), None)),
            (ResourceKind::Tool, "T1", None),
        ];
        let costing = costing(RoundingStrategy::default());
        let ids = rows.map(|(kind, code, price)| {
            let r = Resource { price, ..Resource::new(crate::ids::new_uid(), kind, code, code, "pza") };
            d.catalog.add_resource(r, chrono::Utc::now(), costing).unwrap()
        });
        (d, ids.to_vec())
    }

    fn finals(s: &Session, id: ResourceId) -> Result<Decimal, String> {
        s.costs().get(id).unwrap().final_cost.clone().map(|m| m.0)
    }

    #[test]
    fn every_change_recalculates_and_undoes_without_touching_prices_or_history() {
        let (d, ids) = doc();
        let mut s = Session::from_document(d, None);
        let start = s.doc().clone();
        let (resources, prices) = (start.catalog.resources.clone(), start.catalog.prices.clone());
        assert_eq!(finals(&s, ids[0]), Ok(dec!(100)));
        let formula = |part, expression: &str| Command::SetCostFormula {
            kind: ResourceKind::Material,
            part,
            expression: expression.into(),
        };
        let own = |indices, national: &str| {
            let (foreign, updated) = (String::new(), None);
            let f = ResourceFormulas { id: ids[0], national: national.into(), foreign, indices, updated };
            Command::SetResourceFormulas(Box::new(f))
        };
        let mut index4 = [None; 6];
        index4[3] = Some(dec!(0.08));
        let mut states = vec![s.doc().clone()];
        // El ejemplo 2 paso por paso, y después cada parámetro por separado.
        let steps = [
            (formula(CostPart::National, " max(costo, 60) "), Ok(dec!(110))),
            (
                formula(CostPart::Foreign, "redondear(costo * (1 + indice4), 0)"),
                Err("fórmula extranjera (general): el índice 4 no está capturado".to_string()),
            ),
            (own(index4, ""), Ok(dec!(114))),
            // TC_N = 10: B_N = 100 y max(100, 60) = 100.
            (
                Command::SetCurrencies {
                    set: Box::new(set("EUR", ("MXN", dec!(10)), Some(("USD", dec!(1.10))))),
                    keep_amounts: false,
                },
                Ok(dec!(154)),
            ),
            // TC_E = 2.2: B_E = 25 y redondear(27, 0) = 27.
            (
                Command::SetCurrencies {
                    set: Box::new(set("EUR", ("MXN", dec!(10)), Some(("USD", dec!(2.2))))),
                    keep_amounts: false,
                },
                Ok(dec!(127)),
            ),
            // La particular sustituye a la general: 100 × 2 + 27.
            (own(index4, "costo * 2"), Ok(dec!(227))),
            (formula(CostPart::National, ""), Ok(dec!(227))),
        ];
        for (cmd, expected) in steps {
            let label = cmd.label();
            s.execute(cmd).unwrap();
            assert_eq!(finals(&s, ids[0]), expected, "{label}");
            assert_eq!(s.doc().catalog.prices, prices, "{label}: el historial no cambia");
            for (now, before) in s.doc().catalog.resources.all().iter().zip(resources.all()) {
                assert_eq!(now.price, before.price, "{label}: el precio capturado no cambia");
            }
            states.push(s.doc().clone());
        }
        assert_eq!(finals(&s, ids[1]), Ok(dec!(20)), "M2 ya no tiene fórmula general: 200 / 10");
        assert_eq!(finals(&s, ids[2]), Ok(dec!(64)), "la mano de obra nunca tuvo fórmula");
        for state in states.iter().rev().skip(1) {
            s.undo().unwrap();
            assert_eq!(s.doc(), state);
        }
        assert_eq!((s.doc(), finals(&s, ids[0])), (&start, Ok(dec!(100))));
        for state in states.iter().skip(1) {
            s.redo().unwrap();
            assert_eq!(s.doc(), state);
        }
        assert_eq!(finals(&s, ids[0]), Ok(dec!(227)));
    }

    #[test]
    fn invalid_changes_are_rejected_and_nothing_moves() {
        let (d, ids) = doc();
        let mut s = Session::from_document(d, None);
        let before = s.doc().clone();
        let material =
            |part, e: &str| Command::SetCostFormula { kind: ResourceKind::Material, part, expression: e.into() };
        let own = |id, national: &str, index| {
            let mut indices = [None; 6];
            indices[0] = index;
            let (foreign, updated) = (String::new(), None);
            Command::SetResourceFormulas(Box::new(ResourceFormulas {
                id,
                national: national.into(),
                foreign,
                indices,
                updated,
            }))
        };
        let money = |s| Command::SetCurrencies { set: Box::new(s), keep_amounts: false };
        let cases = [
            (material(CostPart::National, "costo * indice4"), "referencia inexistente «indice4»"),
            (material(CostPart::Foreign, "costo final * 2"), "ciclo"),
            (material(CostPart::National, "costo *"), "falta un valor"),
            (own(ids[0], "precio", None), "referencia inexistente «precio»"),
            (own(ids[0], "", Some(dec!(-1))), "no puede ser negativo"),
            (own(ResourceId(99), "", None), "99"),
            (money(set("EUR", ("MXN", dec!(0)), Some(("USD", dec!(1))))), "mayor que cero"),
            (money(set("EUR", ("MXN", dec!(-20)), Some(("USD", dec!(1))))), "negativo"),
            (money(set("EUR", ("MXN", dec!(1000000000000)), Some(("USD", dec!(1))))), "fuera de rango"),
            (money(set("EUR", ("MXN", dec!(0.0000000000001)), Some(("USD", dec!(1))))), "12 decimales"),
            (money(set("EUR", ("PESOS", dec!(20)), Some(("USD", dec!(1))))), "tres letras"),
            (money(set("EUR", ("MXN", dec!(20)), None)), "como «M1»"),
        ];
        for (cmd, why) in cases {
            let e = s.execute(cmd).unwrap_err().to_string();
            assert!(e.contains(why), "{e}");
            assert_eq!(s.doc(), &before);
        }
        assert!(!s.history().can_undo());
        // Un recurso homologado no se edita.
        let mut d = before.clone();
        let mut r = d.catalog.resources.get(ids[1]).unwrap().clone();
        (r.status, r.merged_into) = (neodapus_domain::ResourceStatus::Merged, Some(ids[0]));
        d.catalog.replace_resource(r).unwrap();
        let e = own(ids[1], "costo", None).apply(&mut d).unwrap_err().to_string();
        assert!(e.contains("homologado"), "{e}");
    }

    #[test]
    fn errors_are_listed_once_per_kind_and_reason() {
        let (mut d, _) = doc();
        assert!(cost_issues(&d, &CostTable::compute(&d.catalog, d.info.rounding.strategy)).is_empty());
        d.catalog.formulas.set(ResourceKind::Material, CostPart::National, "costo * indice1").unwrap();
        // Una fórmula ilegible que solo podría traer un archivo.
        d.catalog.formulas.set(ResourceKind::Tool, CostPart::National, "precio").unwrap();
        let s = Session::from_document(d, None);
        let list: Vec<_> = s.issues().iter().map(|i| (i.severity, i.message.as_str())).collect();
        assert_eq!(list.len(), 3, "{list:?}");
        let (first, list) = list.split_first().unwrap();
        assert_eq!(
            (first.0, first.1.contains("«T1»): costo nacional")),
            (Severity::Warning, true),
            "T1 no tiene costo"
        );
        assert!(list.iter().all(|(s, _)| *s == Severity::Error));
        assert!(list[0].1.starts_with("Fórmula nacional general de Herramienta: referencia inexistente «precio»"));
        assert_eq!(
            list[1].1,
            "Materiales: 2 recurso(s) sin costo final («M1», «M2»): fórmula nacional (general): el índice 1 no está capturado."
        );
    }

    #[test]
    fn preview_shows_what_would_change() {
        let (d, ids) = doc();
        // Solo cambia TC_E: M1 pasa de 50 + 50 a 50 + 25.
        let new = set("EUR", ("MXN", dec!(20)), Some(("USD", dec!(2.20))));
        let p = preview_currencies(&d, &new).unwrap();
        assert_eq!((p.changed, p.priced, p.kept.len(), p.notes.len()), (1, 3, 0, 0));
        assert_eq!(p.samples.iter().map(|r| r.id).collect::<Vec<_>>(), ids[..3]);
        assert_eq!((&p.samples[0].before, &p.samples[0].after), (&Ok(Money(dec!(100))), &Ok(Money(dec!(75)))));
        assert_eq!(p.samples[1].before, p.samples[1].after);
        // Otro código: el número capturado no se convierte y se avisa.
        let p = preview_currencies(&d, &set("EUR", ("MXN", dec!(20)), Some(("CAD", dec!(1.10))))).unwrap();
        assert_eq!(p.changed, 0);
        let kept: Vec<String> = p.kept.iter().map(ToString::to_string).collect();
        assert_eq!(kept, ["1 costo(s) de recursos: de USD a CAD"]);
        assert!(preview_currencies(&d, &set("EUR", ("MXN", dec!(20)), None)).is_err());
        assert_eq!(reading(&new.national, &new.project).unwrap(), "1 MXN = 0.05 EUR");
    }

    #[test]
    fn settings_are_applied_only_where_they_differ() {
        let (mut d, _) = doc();
        let (currencies, formulas) = (d.catalog.currencies.clone(), d.catalog.formulas.clone());
        assert!(apply_settings(&d.catalog, &currencies, &formulas, false).is_empty());
        d.catalog.formulas.set(ResourceKind::Freight, CostPart::National, "costo * 2").unwrap();
        let mut new = CostFormulaSet::default();
        new.set(ResourceKind::Material, CostPart::Foreign, "costo * 1.05").unwrap();
        let cmds = apply_settings(
            &d.catalog,
            &CurrencySet { project: Currency::described("EUR", dec!(1)), ..currencies },
            &new,
            false,
        );
        assert_eq!(cmds.len(), 3, "monedas, quitar la de fletes y poner la de materiales");
        Command::Batch { label: "x".into(), commands: cmds }.apply(&mut d).unwrap();
        assert_eq!(d.catalog.formulas, new);
        assert_eq!(formula_reach(&d.catalog, ResourceKind::Material, CostPart::National), (2, 0));
    }

    #[test]
    fn a_formula_can_be_tried_before_saving_it() {
        let (mut d, _) = doc();
        d.catalog.formulas.set(ResourceKind::Material, CostPart::National, "max(costo, 60)").unwrap();
        let before = d.clone();
        let p = price(Some(dec!(1000)), Some(dec!(55))).unwrap();
        let mut indices = [None; 6];
        indices[3] = Some(dec!(0.08));
        let text = "redondear(costo * (1 + indice4), 0)";
        let run = |text, indices| {
            let (_, steps) = try_formula(&d, ResourceKind::Material, CostPart::Foreign, text, &p, indices)?;
            Ok::<_, AppError>(steps.result.final_cost.map(|m| m.0))
        };
        assert_eq!(run(text, indices).unwrap(), Ok(dec!(114)));
        assert_eq!(run("", indices).unwrap(), Ok(dec!(110)), "sin fórmula: 60 + 50");
        assert!(run(text, [None; 6]).unwrap().unwrap_err().contains("índice 4"));
        let empty = CapturedPrice { national: None, foreign: None, ..p };
        assert!(try_formula(&d, ResourceKind::Material, CostPart::Foreign, text, &empty, indices).is_err());
        assert_eq!(d, before);
    }

    #[test]
    fn a_price_with_a_failing_formula_is_registered_with_the_reason() {
        let (mut d, ids) = doc();
        d.catalog.formulas.set(ResourceKind::Labor, CostPart::National, "costo / indice3").unwrap();
        let meta = PriceMeta::new(PriceChange::Captured, chrono::Utc::now(), costing(d.info.rounding.strategy));
        d.catalog.set_price(ids[2], price(Some(dec!(700)), None).unwrap(), meta).unwrap().unwrap();
        let last = d.catalog.prices.of(ids[2]).unwrap().last().unwrap();
        let price = last.price.as_ref().unwrap();
        assert_eq!(price.base_cost, Money(dec!(35)));
        assert_eq!(price.final_cost, Err("fórmula nacional (general): el índice 3 no está capturado".into()));
        assert_eq!(last.snapshot.factor_national, dec!(20));
    }
}
