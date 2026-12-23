//! Importar parámetros de otra obra («Importar parámetros» en los datos de
//! la obra).
//!
//! Se copian los datos que no son de esta obra en particular: los del
//! concursante y sus responsables, la información financiera, los
//! decimales y el redondeo, y las etiquetas de los niveles de agrupación.
//! Del catálogo se traen las monedas con sus tipos de cambio y las fórmulas
//! generales de costo (`docs/DISEÑO_M1.2.md` §9.6), no los recursos.
//! De la hoja se traen los campos personalizados (con
//! [`crate::fields::import_fields`]) y los estilos por nivel. Lo propio de la
//! obra (nombre, cliente, fechas, licitación, contrato, divisiones) no se toca.

use neodapus_domain::{CostFormulaSet, CurrencySet, FinancialSettings, ProjectInfo, SheetSettings};

use crate::error::AppError;
use crate::fields::import_fields;
use crate::ports::Peek;

/// Lo que resulta de importar.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedParams {
    pub info: ProjectInfo,
    pub sheet: SheetSettings,
    /// `None` si la obra de origen no dice su moneda: se conservan las de esta.
    pub currencies: Option<CurrencySet>,
    pub formulas: CostFormulaSet,
    /// Campos personalizados que se agregaron.
    pub fields_imported: Vec<String>,
    /// Campos que no se trajeron, con el motivo.
    pub fields_skipped: Vec<String>,
}

pub fn import_parameters(info: &ProjectInfo, sheet: &SheetSettings, source: &Peek) -> Result<ImportedParams, AppError> {
    let src = source.info();
    let mut out = info.clone();
    out.contractor = src.contractor.clone();
    out.contractor_logo = src.contractor_logo.clone();
    out.responsibles = src.responsibles.clone();
    // La moneda y el tipo de cambio de M1.1 ya no se usan: cada obra conserva los suyos.
    out.financial = FinancialSettings {
        currency: info.financial.currency.clone(),
        secondary_currency: info.financial.secondary_currency.clone(),
        exchange_rate: info.financial.exchange_rate,
        ..src.financial.clone()
    };
    out.rounding = src.rounding;
    out.level_labels = src.level_labels.clone();
    let fields = import_fields(sheet, source.sheet())?;
    let mut new_sheet = match fields.command {
        Some(crate::command::Command::SetSheet(s)) => *s,
        _ => sheet.clone(),
    };
    if !source.sheet().level_styles.is_empty() {
        new_sheet.level_styles = source.sheet().level_styles.clone();
    }
    crate::command::check_sheet(&new_sheet)?;
    Ok(ImportedParams {
        info: out,
        sheet: new_sheet,
        currencies: source.currencies().cloned(),
        formulas: source.formulas().clone(),
        fields_imported: fields.imported,
        fields_skipped: fields.skipped,
    })
}

#[cfg(test)]
mod tests {
    use neodapus_domain::{CustomField, CustomFieldKind, LevelStyle, Percent, ProjectInfo, RoundingPolicy};
    use rust_decimal_macros::dec;

    use super::*;
    use crate::demo::demo_document;

    #[test]
    fn copies_parameters_but_not_the_project_itself() {
        let mut source = demo_document();
        source.info.contractor.name = "JADA Ingeniería Integral".into();
        source.info.financial.tax_rate = Percent(dec!(8));
        source.info.rounding = RoundingPolicy { unit_price_decimals: 4, ..Default::default() };
        source.info.level_labels = vec!["Frente".into(), "Capítulo".into()];
        let id = source.sheet.allocate_field_id().unwrap();
        source.sheet.fields.push(CustomField {
            id,
            name: "Peso".into(),
            kind: CustomFieldKind::Number { decimals: 2 },
        });
        source.sheet.columns.push(neodapus_domain::ColumnSpec {
            key: neodapus_domain::ColumnKey::Custom(id),
            visible: true,
            width: None,
        });
        source.sheet.level_styles = vec![LevelStyle { bold: true, ..Default::default() }];

        let target = ProjectInfo { name: "Obra nueva".into(), code: "N-1".into(), ..Default::default() };
        let r = import_parameters(&target, &SheetSettings::default(), &Peek::new(source.clone(), true)).unwrap();
        assert_eq!(r.info.name, "Obra nueva");
        assert_eq!(r.info.code, "N-1");
        assert_eq!(r.info.client, target.client, "el cliente es de esta obra");
        assert_eq!(r.info.contractor.name, "JADA Ingeniería Integral");
        assert_eq!(r.info.financial.tax_rate, Percent(dec!(8)));
        assert_eq!(r.info.rounding.unit_price_decimals, 4);
        assert_eq!(r.info.level_labels, vec!["Frente".to_string(), "Capítulo".to_string()]);
        assert_eq!(r.fields_imported, vec!["Peso".to_string()]);
        assert!(r.sheet.field_by_name("Peso").is_some());
        assert_eq!(r.sheet.level_styles.len(), 1);
        assert_eq!(
            (r.currencies.as_ref().unwrap(), &r.formulas),
            (&source.catalog.currencies, &source.catalog.formulas)
        );
        assert!(r.info.problems().is_empty(), "{:?}", r.info.problems());
        // Una obra que no dice su moneda no trae ninguna.
        let r = import_parameters(&target, &SheetSettings::default(), &Peek::new(source, false)).unwrap();
        assert_eq!((r.currencies, r.fields_imported.len()), (None, 1));
    }
}
