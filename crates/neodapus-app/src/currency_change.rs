//! Qué pasa con los importes guardados cuando un papel (obra, nacional o
//! extranjera) cambia de moneda. Ninguno se convierte (D-066): los que el usuario
//! puede volver a capturar conservan su número y pasan a leerse en la moneda
//! nueva, solo si lo acepta; los que son un documento lo impiden (D-070).

use std::fmt;

use neodapus_calc::resource_cost::formulas_tied_to_the_currency;
use neodapus_domain::{Budget, CurrencyRole, CurrencySet, CustomFieldKind, Money, PriceOrigin, ResourceFieldKind};

use crate::document::ProjectDocument;

/// Qué clase de importe es.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AmountKind {
    /// Costo capturado en la ficha de un recurso.
    ResourceCost,
    /// Costo que tenía el recurso en la biblioteca de la que se copió.
    LibraryCopy,
    /// Precio unitario de la hoja, capturado a mano.
    CapturedUnitPrice,
    /// Precio unitario de la hoja, calculado con su matriz (M1.3). Está guardado:
    /// mientras no se recalcule, sigue siendo el de la moneda anterior.
    CalculatedUnitPrice,
    /// Precios unitarios de versiones sin congelar.
    VersionUnitPrice,
    /// Fórmulas de costo con un número en la moneda de la obra.
    CostFormula,
}

impl AmountKind {
    fn label(self) -> &'static str {
        match self {
            Self::ResourceCost => "costo(s) de recursos",
            Self::LibraryCopy => "costo(s) de la biblioteca guardados como referencia",
            Self::CapturedUnitPrice => "precio(s) unitario(s) del presupuesto",
            Self::CalculatedUnitPrice => "precio(s) unitario(s) del presupuesto calculados con su matriz",
            Self::VersionUnitPrice => "precio(s) unitario(s) de versiones guardadas",
            Self::CostFormula => "fórmula(s) de costo con mínimos, sumas o redondeos",
        }
    }
}

/// Importes que conservan su número y pasan a leerse en otra moneda.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptAmounts {
    pub kind: AmountKind,
    pub role: CurrencyRole,
    pub count: usize,
    pub from: String,
    pub to: String,
}

impl fmt::Display for KeptAmounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: de {} a {}", self.count, self.kind.label(), self.from, self.to)
    }
}

/// Efecto de poner otras monedas en los importes guardados.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CurrencyImpact {
    /// Motivos por los que no se puede.
    pub blocked: Vec<String>,
    /// Lo que se leería en otra moneda sin convertirse. Hace falta aceptarlo.
    pub kept: Vec<KeptAmounts>,
    /// Lo que el programa no puede saber si es dinero.
    pub notes: Vec<String>,
}

/// Cero es lo mismo en cualquier moneda.
fn is_amount(m: Option<Money>) -> bool {
    m.is_some_and(|m| !m.is_zero())
}

fn unit_prices(b: &Budget, origin: Option<PriceOrigin>) -> usize {
    b.ids()
        .filter_map(|id| b.get(id))
        .filter(|n| origin.is_none_or(|o| n.price_origin == o) && is_amount(Some(n.unit_price)))
        .count()
}

/// Revisa todos los importes guardados de la obra. `new` debe venir ordenada
/// ([`CurrencySet::tidy`]).
///
/// El historial de precios no aparece: cada registro guarda los códigos de su
/// momento (RN‑18) y se sigue leyendo en ellos.
pub fn currency_impact(doc: &ProjectDocument, new: &CurrencySet) -> CurrencyImpact {
    let catalog = &doc.catalog;
    let mut out = CurrencyImpact { blocked: catalog.currency_blocks(new), ..CurrencyImpact::default() };
    let replaced = |role| catalog.currencies.replaced(new, role);
    let mut kept = |kind, role, count: usize| {
        if let Some((from, to)) = replaced(role)
            && count > 0
        {
            out.kept.push(KeptAmounts { kind, role, count, from, to });
        }
    };
    let resources = catalog.resources.all();
    for (role, foreign) in [(CurrencyRole::National, false), (CurrencyRole::Foreign, true)] {
        let cost = |n, f| is_amount(if foreign { f } else { n });
        let n = resources.iter().filter(|r| r.price.is_some_and(|p| cost(p.national, p.foreign))).count();
        kept(AmountKind::ResourceCost, role, n);
        let copy = |o: &neodapus_domain::ResourceOrigin| cost(o.copied_national, o.copied_foreign);
        kept(AmountKind::LibraryCopy, role, resources.iter().filter(|r| r.origin.as_ref().is_some_and(copy)).count());
    }
    let obra = CurrencyRole::Project;
    kept(AmountKind::CapturedUnitPrice, obra, unit_prices(&doc.budget, Some(PriceOrigin::Captured)));
    kept(AmountKind::CalculatedUnitPrice, obra, unit_prices(&doc.budget, Some(PriceOrigin::Matrix)));
    let versions = |frozen| doc.versions.all().iter().filter(move |v| v.frozen == frozen);
    kept(AmountKind::VersionUnitPrice, obra, versions(false).map(|v| unit_prices(&v.budget, None)).sum());
    kept(AmountKind::CostFormula, obra, formulas_tied_to_the_currency(catalog));

    if let Some((from, to)) = replaced(obra) {
        // Una versión congelada es el presupuesto que se presentó o se contrató y no
        // guarda su moneda. Da igual cómo esté escrito el código anterior.
        let mut frozen = versions(true).filter(|v| unit_prices(&v.budget, None) > 0);
        if let Some(v) = frozen.next() {
            let more = match frozen.count() {
                0 => String::new(),
                n => format!(" y {n} más"),
            };
            out.blocked.push(format!(
                "no se puede cambiar la moneda de la obra de {from} a {to}: la versión congelada «{}»{more} tiene sus \
                 precios en {from}",
                v.name
            ));
        }
    }
    if CurrencyRole::ALL.into_iter().any(|r| replaced(r).is_some()) {
        let sheet = doc.sheet.fields.iter().filter(|f| !matches!(f.kind, CustomFieldKind::Text)).count();
        let numeric = |k| matches!(k, ResourceFieldKind::Number | ResourceFieldKind::Formula);
        let own = sheet + catalog.fields.all().iter().filter(|f| numeric(f.kind)).count();
        if own > 0 {
            out.notes.push(format!(
                "{own} campo(s) personalizado(s) con números: el programa no sabe si guardan dinero; revíselos."
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, Utc};
    use neodapus_calc::costing;
    use neodapus_domain::*;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::command::{Command, ResourceFormulas};
    use crate::cost_ops::preview_currencies;
    use crate::error::AppError;
    use crate::session::Session;

    fn currencies(project: &str, national: (&str, Decimal), foreign: (&str, Decimal)) -> CurrencySet {
        CurrencySet {
            project: Currency::described(project, dec!(1)),
            national: Currency::described(national.0, national.1),
            foreign: Some(Currency::described(foreign.0, foreign.1)),
        }
    }

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()
    }

    fn change(set: CurrencySet, keep_amounts: bool) -> Command {
        Command::SetCurrencies { set: Box::new(set), keep_amounts }
    }

    /// Obra en pesos con dólares y un importe de cada clase que se guarda.
    fn doc() -> ProjectDocument {
        let mut d = ProjectDocument::new(ProjectInfo::default());
        d.catalog.currencies = currencies("MXN", ("MXN", dec!(1)), ("USD", dec!(0.05)));
        let mut add = |code: &str, national: Option<Decimal>, foreign: Option<Decimal>, copied: Option<Decimal>| {
            let price = CapturedPrice { national: national.map(Money), foreign: foreign.map(Money), date: day() };
            let origin = copied.map(|v| ResourceOrigin {
                library_file_uid: crate::ids::new_uid(),
                origin_uid: crate::ids::new_uid(),
                library_name: "Biblioteca".into(),
                copied_at: Utc::now(),
                copied_national: Some(Money(v)),
                copied_foreign: None,
                copied_price_date: Some(day()),
            });
            let r = Resource {
                price: Some(price),
                origin,
                ..Resource::new(crate::ids::new_uid(), ResourceKind::Material, code, code, "pza")
            };
            d.catalog.add_resource(r, Utc::now(), costing(RoundingStrategy::default())).unwrap()
        };
        let own = add("M1", Some(dec!(100)), Some(dec!(5)), Some(dec!(90)));
        add("M2", Some(dec!(200)), None, None);
        add("M3", Some(dec!(0)), None, None); // cero: no cambia de sentido
        d.catalog.formulas.set(ResourceKind::Material, CostPart::National, "max(costo, 60)").unwrap();
        d.catalog.formulas.set(ResourceKind::Labor, CostPart::National, "costo * 1.1").unwrap(); // proporcional
        let f = ResourceFormulas {
            id: own,
            national: String::new(),
            foreign: "costo + 5".into(),
            indices: [None; 6],
            updated: None,
        };
        Command::SetResourceFormulas(Box::new(f)).apply(&mut d).unwrap();
        let g = d.budget.insert(None, None, BudgetNode::group("01", "Capítulo")).unwrap();
        for (code, pu, origin) in [
            ("C1", dec!(18.40), PriceOrigin::Captured),
            ("C2", dec!(9.75), PriceOrigin::Captured),
            ("C3", dec!(0), PriceOrigin::Captured),
            ("C4", dec!(33), PriceOrigin::Matrix),
        ] {
            let mut n = BudgetNode::concept(code, code, "m2", Quantity(dec!(1)), Money(pu));
            n.price_origin = origin;
            d.budget.insert(Some(g), None, n).unwrap();
        }
        version(&mut d, "Borrador", false);
        d
    }

    fn version(d: &mut ProjectDocument, name: &str, frozen: bool) {
        let now = day().and_hms_opt(8, 0, 0).unwrap();
        crate::versions::snapshot(d, VersionKind::Contract, name, "", now).unwrap().apply(d).unwrap();
        let id = d.versions.all().last().unwrap().id;
        Command::FreezeVersion { id, frozen }.apply(d).unwrap();
    }

    fn quote(d: &mut ProjectDocument, currency: CostPart) -> u64 {
        let supplier = d.catalog.suppliers.add(Supplier::new(format!("Proveedor {}", currency.key()))).unwrap();
        let q = Quote {
            id: 0,
            supplier,
            date: day(),
            valid_until: None,
            folio: "F-1".into(),
            currency,
            default_tax_mode: TaxMode::Included,
            default_tax_rate: Some(dec!(16)),
            voided: false,
            notes: String::new(),
        };
        let quote = d.catalog.quotes.add(q).unwrap();
        let line = QuoteLine {
            id: 0,
            quote,
            resource: d.catalog.resources.all()[0].id,
            sort_index: 0,
            supplier_description: String::new(),
            quoted_unit: "pza".into(),
            original_price: Money(dec!(116)),
            tax_mode: TaxMode::Included,
            tax_rate: Some(dec!(16)),
            unit_factor: dec!(1),
            net_price: Some(Money(dec!(100))),
            comparable_price: Some(Money(dec!(100))),
        };
        d.catalog.quote_lines.add(line).unwrap()
    }

    fn kept(d: &ProjectDocument, set: &CurrencySet) -> Vec<String> {
        let impact = currency_impact(d, set);
        assert!(impact.blocked.is_empty(), "{:?}", impact.blocked);
        impact.kept.iter().map(ToString::to_string).collect()
    }

    /// El cambio se rechaza por `why`, también si se aceptó conservar los importes,
    /// en la vista previa y en el comando, y la obra no cambia.
    fn assert_blocked(d: &ProjectDocument, set: &CurrencySet, why: &[&str]) {
        let mut errors = vec![preview_currencies(d, set).unwrap_err().to_string()];
        for keep in [false, true] {
            let mut copy = d.clone();
            errors.push(change(set.clone(), keep).apply(&mut copy).unwrap_err().to_string());
            assert_eq!(&copy, d);
        }
        for e in errors {
            assert!(why.iter().all(|w| e.contains(w)), "{e}");
        }
    }

    #[test]
    fn every_stored_amount_that_would_change_currency_is_counted() {
        let d = doc();
        // La obra pasa a euros; nacional y extranjera siguen siendo pesos y dólares.
        let obra = currencies("EUR", ("MXN", dec!(20)), ("USD", dec!(1.10)));
        assert_eq!(
            kept(&d, &obra),
            [
                "2 precio(s) unitario(s) del presupuesto: de MXN a EUR",
                "1 precio(s) unitario(s) del presupuesto calculados con su matriz: de MXN a EUR",
                "3 precio(s) unitario(s) de versiones guardadas: de MXN a EUR",
                "2 fórmula(s) de costo con mínimos, sumas o redondeos: de MXN a EUR",
            ]
        );
        // Solo la nacional: los precios de la hoja están en la de la obra y no cambian.
        let national = currencies("MXN", ("CAD", dec!(0.07)), ("USD", dec!(0.05)));
        assert_eq!(
            kept(&d, &national),
            [
                "2 costo(s) de recursos: de MXN a CAD",
                "1 costo(s) de la biblioteca guardados como referencia: de MXN a CAD"
            ]
        );
        let foreign = currencies("MXN", ("MXN", dec!(1)), ("EUR", dec!(0.045)));
        assert_eq!(kept(&d, &foreign), ["1 costo(s) de recursos: de USD a EUR"]);
        // Todo en otra moneda, con todos los factores en 1: los números de la hoja,
        // las fichas y las versiones cambian de sentido aunque ningún total se mueva.
        let all = currencies("USD", ("USD", dec!(1)), ("USD", dec!(1)));
        assert_eq!(kept(&d, &all).len(), 6);
        // Cambiar solo factores o nombres, o escribir distinto el mismo código, no es
        // cambiar de moneda.
        let mut same = currencies("MXN", ("MXN", dec!(1)), ("USD", dec!(0.0625)));
        same.project.name = "Peso mexicano".into();
        assert!(kept(&d, &same).is_empty());
        let mut lower = d.clone();
        lower.catalog.currencies.project.code = " mxn ".into();
        assert!(kept(&lower, &same).is_empty());
    }

    #[test]
    fn numbers_that_may_be_money_are_mentioned() {
        let mut d = doc();
        let obra = currencies("EUR", ("MXN", dec!(20)), ("USD", dec!(1.10)));
        assert!(currency_impact(&d, &obra).notes.is_empty());
        let (cmd, _) =
            crate::fields::add_field(&d.sheet, "Costo de renta", CustomFieldKind::Number { decimals: 2 }).unwrap();
        cmd.apply(&mut d).unwrap();
        let (cmd, _) = crate::fields::add_field(&d.sheet, "Color", CustomFieldKind::Text).unwrap();
        cmd.apply(&mut d).unwrap();
        let impact = currency_impact(&d, &obra);
        assert!(impact.notes.len() == 1 && impact.notes[0].starts_with("1 campo"), "{:?}", impact.notes);
        assert!(currency_impact(&d, &d.catalog.currencies).notes.is_empty());
    }

    #[test]
    fn amounts_change_currency_only_if_it_is_accepted_and_no_number_moves() {
        let d = doc();
        let new = currencies("EUR", ("MXN", dec!(20)), ("USD", dec!(1.10)));
        let mut s = Session::from_document(d.clone(), None);
        let e = s.execute(change(new.clone(), false)).unwrap_err();
        assert!(matches!(e, AppError::Invalid(_)));
        let e = e.to_string();
        assert!(e.contains("no se convierten") && e.contains("2 precio(s) unitario(s)"), "{e}");
        // Tampoco dentro de otra acción: todo o nada.
        let batch = Command::Batch {
            label: "Importar parámetros".into(),
            commands: vec![Command::SetProjectInfo(Box::default()), change(new.clone(), false)],
        };
        assert!(s.execute(batch).is_err());
        assert_eq!(s.doc(), &d);
        assert!(!s.history().can_undo());
        // Aceptado: cambian las monedas y nada más, ni un número ni un registro.
        s.execute(change(new.clone(), true)).unwrap();
        let mut expected = d.clone();
        expected.catalog.currencies = new;
        assert_eq!(s.doc(), &expected);
        // El historial sigue diciendo en qué moneda se capturó cada precio.
        assert!(s.doc().catalog.prices.all().all(|r| r.snapshot.currency_project == "MXN"));
        s.undo().unwrap();
        assert_eq!(s.doc(), &d);
        s.redo().unwrap();
        assert_eq!(s.doc(), &expected);
    }

    #[test]
    fn a_quote_never_changes_its_currency() {
        for (part, set) in [
            (CostPart::Foreign, currencies("MXN", ("MXN", dec!(1)), ("EUR", dec!(0.045)))),
            (CostPart::National, currencies("MXN", ("CAD", dec!(0.07)), ("USD", dec!(0.05)))),
        ] {
            let mut d = doc();
            let line = quote(&mut d, part);
            assert_blocked(&d, &set, &[&format!("moneda {}", part.key()), "1 cotización(es)"]);
            // Anulada sigue siendo lo que ofreció el proveedor.
            let mut voided = d.clone();
            let q = voided.catalog.quotes.all()[0].clone();
            voided.catalog.quotes.replace(Quote { voided: true, ..q }).unwrap();
            assert_blocked(&voided, &set, &["1 cotización(es)"]);
            // Cambiar los factores, la moneda de la obra o la otra moneda sí se puede.
            let other = match part {
                CostPart::Foreign => currencies("EUR", ("CAD", dec!(1.6)), ("USD", dec!(1.10))),
                CostPart::National => currencies("USD", ("MXN", dec!(20)), ("EUR", dec!(0.9))),
            };
            let before = d.catalog.quote_lines.get(line).unwrap().clone();
            change(other, true).apply(&mut d).unwrap();
            let l = d.catalog.quote_lines.get(line).unwrap();
            assert_eq!(l, &before, "precio original, neto y comparable");
            assert_eq!(d.catalog.quotes.all()[0].currency, part);
        }
    }

    #[test]
    fn a_frozen_version_keeps_the_currency_of_the_project() {
        let mut d = doc();
        let eur = currencies("EUR", ("MXN", dec!(20)), ("USD", dec!(1.10)));
        version(&mut d, "Contrato", true);
        assert_blocked(&d, &eur, &["la versión congelada «Contrato» tiene", "MXN"]);
        version(&mut d, "Convenio", true);
        assert_blocked(&d, &eur, &["«Contrato» y 1 más"]);
        // Los factores y las otras monedas no le afectan: su presupuesto está en la de la obra.
        change(currencies("MXN", ("CAD", dec!(0.07)), ("EUR", dec!(0.045))), true).apply(&mut d).unwrap();
        // Todas las razones juntas.
        quote(&mut d, CostPart::Foreign);
        assert_blocked(&d, &eur, &["congelada", "1 cotización(es)"]);

        // Una sin precios no dice nada en ninguna moneda.
        let mut empty = ProjectDocument::new(ProjectInfo::default());
        version(&mut empty, "Catálogo sin precios", true);
        let usd = CurrencySet { project: Currency::described("USD", dec!(1)), ..CurrencySet::default() };
        let usd = CurrencySet { national: Currency::described("USD", dec!(1)), ..usd };
        change(usd, false).apply(&mut empty).unwrap();
    }

    /// La obra de las pruebas con un código de M1.1 que no es de tres letras.
    fn pesos() -> ProjectDocument {
        let mut d = doc();
        for c in [&mut d.catalog.currencies.project, &mut d.catalog.currencies.national] {
            c.code = "PESOS".into();
        }
        d
    }

    /// Un código mal escrito no abre una excepción: los documentos impiden cambiarlo.
    #[test]
    fn a_malformed_code_does_not_open_a_way_around_the_protected_documents() {
        let mxn = currencies("MXN", ("MXN", dec!(1)), ("USD", dec!(0.05)));
        // Cotización nacional, vigente y anulada.
        let mut d = pesos();
        quote(&mut d, CostPart::National);
        assert_blocked(&d, &mxn, &["moneda nacional de PESOS a MXN", "1 cotización(es) están en PESOS"]);
        let q = d.catalog.quotes.all()[0].clone();
        d.catalog.quotes.replace(Quote { voided: true, ..q }).unwrap();
        assert_blocked(&d, &mxn, &["1 cotización(es) están en PESOS"]);
        // Cotización extranjera con un código igual de mal escrito.
        let mut d = doc();
        d.catalog.currencies.foreign.as_mut().unwrap().code = "DÓLAR".into();
        quote(&mut d, CostPart::Foreign);
        assert_blocked(&d, &mxn, &["moneda extranjera de DÓLAR a USD", "1 cotización(es) están en DÓLAR"]);
        // Versión congelada con precios.
        let mut d = pesos();
        version(&mut d, "Contrato", true);
        assert_blocked(&d, &mxn, &["de PESOS a MXN", "la versión congelada «Contrato» tiene sus precios en PESOS"]);
        // Los dos motivos juntos.
        quote(&mut d, CostPart::National);
        assert_blocked(&d, &mxn, &["cotización", "congelada"]);
    }

    /// Que un código mal escrito no se pueda corregir no congela lo demás: los factores
    /// y las otras monedas se cambian, y ningún documento cambia de moneda.
    #[test]
    fn a_malformed_code_that_stays_does_not_stop_the_other_changes() {
        for with_foreign in [true, false] {
            let mut d = pesos();
            if !with_foreign {
                let mut empty = pesos();
                empty.catalog.currencies.foreign = None;
                (d.catalog, d.sheet) =
                    (Catalog { currencies: empty.catalog.currencies, ..Catalog::default() }, empty.sheet);
                let r = Resource::new(crate::ids::new_uid(), ResourceKind::Material, "M1", "M1", "pza");
                d.catalog.add_resource(r, Utc::now(), costing(RoundingStrategy::default())).unwrap();
            }
            version(&mut d, "Contrato", true);
            quote(&mut d, CostPart::National);
            // Otro tipo de cambio, o una moneda extranjera que no tenía.
            let mut new = d.catalog.currencies.clone();
            new.foreign = Some(Currency::described("USD", dec!(0.0625)));
            assert!(kept(&d, &new).is_empty());
            preview_currencies(&d, &new).unwrap();
            let before = d.clone();
            let (inverse, _) = change(new.clone(), false).apply(&mut d).unwrap();
            assert_eq!(d.catalog.currencies.foreign, new.foreign);
            assert_eq!(d.catalog.currencies.project.code, "PESOS");
            assert_eq!(
                (&d.catalog.quotes, &d.catalog.quote_lines),
                (&before.catalog.quotes, &before.catalog.quote_lines)
            );
            assert_eq!((&d.versions, &d.budget), (&before.versions, &before.budget));
            // El código de los documentos sigue sin poder cambiar.
            let mxn = currencies("MXN", ("MXN", dec!(1)), ("USD", dec!(0.0625)));
            assert_blocked(&d, &mxn, &["1 cotización(es) están en PESOS", "congelada"]);
            // Uno que se agrega o cambia sí tiene que ser de tres letras.
            for bad in ["DOLAR", "PESOS", "US"] {
                let mut wrong = new.clone();
                wrong.foreign = Some(Currency::described(bad, dec!(1)));
                let mut copy = d.clone();
                let e = change(wrong, true).apply(&mut copy).unwrap_err().to_string();
                assert!(e.contains("tres letras"), "{bad}: {e}");
                assert_eq!(copy, d);
            }
            inverse.apply(&mut d).unwrap();
            assert_eq!(d, before);
        }
    }

    /// Sin cotizaciones en esa moneda ni versiones congeladas con precios, el código
    /// se puede corregir, con la casilla.
    #[test]
    fn a_code_of_a_previous_version_that_names_no_currency_can_be_corrected() {
        let mut d = pesos();
        let mxn = currencies("MXN", ("MXN", dec!(1)), ("USD", dec!(0.05)));
        assert!(kept(&d, &mxn).iter().any(|k| k.ends_with("de PESOS a MXN")));
        assert!(change(mxn.clone(), false).apply(&mut d).is_err());
        change(mxn, true).apply(&mut d).unwrap();
    }
}
