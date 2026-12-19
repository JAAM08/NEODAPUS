//! Datos generales de una obra: identificación, cliente, concursante,
//! responsables, licitación y contrato, configuración financiera y de cálculo.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::money::{Percent, RoundingPolicy};

/// Tipo de obra. Determina el marco normativo que aplicará el motor
/// (obra privada: sobrecosto libre; pública: RLOPSRM o ley estatal).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkType {
    #[default]
    Private,
    PublicFederal,
    PublicState,
}

impl WorkType {
    pub const ALL: [WorkType; 3] = [Self::Private, Self::PublicFederal, Self::PublicState];
    pub fn label(self) -> &'static str {
        match self {
            Self::Private => "Privada",
            Self::PublicFederal => "Pública federal (RLOPSRM)",
            Self::PublicState => "Pública estatal",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Private => "privada",
            Self::PublicFederal => "publica_federal",
            Self::PublicState => "publica_estatal",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.key() == k)
    }
}

/// Procedimiento de contratación.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TenderKind {
    #[default]
    NotApplicable,
    PublicTender,
    RestrictedInvitation,
    DirectAward,
}

impl TenderKind {
    pub const ALL: [TenderKind; 4] =
        [Self::NotApplicable, Self::PublicTender, Self::RestrictedInvitation, Self::DirectAward];
    pub fn label(self) -> &'static str {
        match self {
            Self::NotApplicable => "No aplica",
            Self::PublicTender => "Licitación pública",
            Self::RestrictedInvitation => "Invitación a cuando menos tres personas",
            Self::DirectAward => "Adjudicación directa",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::NotApplicable => "no_aplica",
            Self::PublicTender => "licitacion_publica",
            Self::RestrictedInvitation => "invitacion_tres",
            Self::DirectAward => "adjudicacion_directa",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.key() == k)
    }
}

/// Persona moral o física que participa en la obra (cliente o concursante).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Party {
    pub name: String,
    pub rfc: String,
    pub address: String,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub email: String,
    pub phone: String,
    pub legal_representative: String,
    pub representative_position: String,
    /// Registro en la Cámara Mexicana de la Industria de la Construcción.
    pub cmic_registry: String,
    /// Registro de prestadoras de servicios especializados u obras especializadas.
    pub repse_registry: String,
}

/// Responsable de la obra (firma en reportes).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Responsible {
    pub role: String,
    pub name: String,
    pub position: String,
}

/// Datos de la licitación.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenderInfo {
    pub kind: TenderKind,
    pub number: String,
    pub call_number: String,
    pub description: String,
    pub publication_date: Option<NaiveDate>,
    pub opening_date: Option<NaiveDate>,
}

/// Datos del contrato.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractInfo {
    pub number: String,
    pub signing_date: Option<NaiveDate>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    /// Anticipo pactado (porcentaje). Lo usará el financiamiento en M1.6.
    pub advance_percent: Percent,
}

/// Configuración financiera de la obra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialSettings {
    /// Código ISO 4217 de la moneda base (MXN).
    pub currency: String,
    /// Moneda secundaria opcional para presupuestos en dos monedas (M1.9).
    pub secondary_currency: Option<String>,
    /// Tipo de cambio a la moneda secundaria (moneda base por unidad).
    pub exchange_rate: Decimal,
    pub tax_name: String,
    pub tax_rate: Percent,
    /// Indicador económico de referencia (p. ej. TIIE), para financiamiento.
    pub indicator_name: String,
    pub indicator_rate: Percent,
}

impl Default for FinancialSettings {
    fn default() -> Self {
        Self {
            currency: "MXN".into(),
            secondary_currency: None,
            exchange_rate: Decimal::ONE,
            tax_name: "IVA".into(),
            tax_rate: Percent(Decimal::from(16)),
            indicator_name: "TIIE 28 días".into(),
            indicator_rate: Percent::ZERO,
        }
    }
}

/// Datos generales de una obra. Hay uno por archivo de obra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub code: String,
    pub name: String,
    pub description: String,
    pub location: String,
    pub city: String,
    pub state: String,
    pub work_type: WorkType,
    /// Fecha a la que están referidos los costos.
    pub cost_date: Option<NaiveDate>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub client: Party,
    pub contractor: Party,
    pub responsibles: Vec<Responsible>,
    pub tender: TenderInfo,
    pub contract: ContractInfo,
    pub financial: FinancialSettings,
    pub rounding: RoundingPolicy,
    /// Etiquetas de los niveles de agrupación (nivel 0, 1, 2…).
    pub level_labels: Vec<String>,
    /// Marca de datos de demostración: la interfaz lo advierte siempre.
    pub is_demo: bool,
}

impl Default for ProjectInfo {
    fn default() -> Self {
        Self {
            code: String::new(),
            name: "Obra sin nombre".into(),
            description: String::new(),
            location: String::new(),
            city: String::new(),
            state: "Guanajuato".into(),
            work_type: WorkType::Private,
            cost_date: None,
            start_date: None,
            end_date: None,
            client: Party::default(),
            contractor: Party::default(),
            responsibles: Vec::new(),
            tender: TenderInfo::default(),
            contract: ContractInfo::default(),
            financial: FinancialSettings::default(),
            rounding: RoundingPolicy::default(),
            level_labels: vec!["Capítulo".into(), "Partida".into(), "Subpartida".into()],
            is_demo: false,
        }
    }
}

impl ProjectInfo {
    /// Etiqueta del nivel de agrupación `depth` (los niveles más profundos
    /// reutilizan la última etiqueta).
    pub fn level_label(&self, depth: usize) -> &str {
        self.level_labels.get(depth).or_else(|| self.level_labels.last()).map(String::as_str).unwrap_or("Agrupador")
    }

    /// Valida reglas mínimas de integridad. Devuelve mensajes legibles.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.name.trim().is_empty() {
            out.push("La obra no tiene nombre.".into());
        }
        if !self.rounding.is_valid() {
            out.push(format!("Los decimales no pueden exceder {}.", RoundingPolicy::MAX_DECIMALS));
        }
        let f = &self.financial;
        let pct_ok = |p: Percent| !p.is_negative() && p.0 <= Decimal::ONE_HUNDRED;
        if !pct_ok(f.tax_rate) {
            out.push("La tasa de impuesto debe estar entre 0 % y 100 %.".into());
        }
        if !pct_ok(self.contract.advance_percent) {
            out.push("El anticipo debe estar entre 0 % y 100 %.".into());
        }
        if !f.indicator_rate.in_range() {
            out.push("El indicador económico está fuera de rango.".into());
        }
        if f.exchange_rate <= Decimal::ZERO || f.exchange_rate.abs() >= crate::money::MAX_ABS_VALUE {
            out.push("El tipo de cambio debe ser mayor que cero.".into());
        }
        if let (Some(a), Some(b)) = (self.start_date, self.end_date)
            && b < a
        {
            out.push("La fecha de término es anterior a la de inicio.".into());
        }
        if let (Some(a), Some(b)) = (self.contract.start_date, self.contract.end_date)
            && b < a
        {
            out.push("El término del contrato es anterior a su inicio.".into());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_labels_fallback_to_last() {
        let p = ProjectInfo::default();
        assert_eq!(p.level_label(0), "Capítulo");
        assert_eq!(p.level_label(5), "Subpartida");
    }

    #[test]
    fn problems_detects_bad_dates_and_name() {
        let mut p = ProjectInfo { name: "  ".into(), ..Default::default() };
        p.start_date = NaiveDate::from_ymd_opt(2027, 2, 1);
        p.end_date = NaiveDate::from_ymd_opt(2027, 1, 1);
        let probs = p.problems();
        assert_eq!(probs.len(), 2);
    }

    #[test]
    fn problems_detects_out_of_range_financial_data() {
        assert!(ProjectInfo { name: "Obra".into(), ..Default::default() }.problems().is_empty());
        let mut p = ProjectInfo { name: "Obra".into(), ..Default::default() };
        p.financial.tax_rate = Percent(Decimal::from(101));
        p.financial.exchange_rate = Decimal::ZERO;
        p.contract.advance_percent = Percent(Decimal::NEGATIVE_ONE);
        p.contract.start_date = NaiveDate::from_ymd_opt(2027, 2, 1);
        p.contract.end_date = NaiveDate::from_ymd_opt(2027, 1, 1);
        assert_eq!(p.problems().len(), 4, "{:?}", p.problems());
    }

    #[test]
    fn keys_roundtrip() {
        for w in WorkType::ALL {
            assert_eq!(WorkType::from_key(w.key()), Some(w));
        }
        for t in TenderKind::ALL {
            assert_eq!(TenderKind::from_key(t.key()), Some(t));
        }
    }
}
