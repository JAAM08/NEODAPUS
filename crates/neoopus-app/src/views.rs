//! Registro de vistas de M1 y su etapa de implementación.
//!
//! Cada pantalla de M1 tiene aquí su identificador, título, pestaña de la cinta
//! a la que pertenece, grupo del explorador de vistas y la etapa del
//! `docs/ROADMAP_M1.md` en la que se implementa. La interfaz usa este registro
//! para construir el explorador y para mostrar con claridad las vistas
//! pendientes, sin simular resultados.

use neoopus_domain::ResourceKind;
use serde::{Deserialize, Serialize};

/// Etapa del roadmap de M1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Stage {
    M1_0,
    M1_1,
    M1_2,
    M1_3,
    M1_4,
    M1_5,
    M1_6,
    M1_7,
    M1_8,
    M1_9,
}

impl Stage {
    /// Etapa vigente de esta compilación.
    pub const CURRENT: Stage = Stage::M1_0;

    pub fn code(self) -> &'static str {
        match self {
            Stage::M1_0 => "M1.0",
            Stage::M1_1 => "M1.1",
            Stage::M1_2 => "M1.2",
            Stage::M1_3 => "M1.3",
            Stage::M1_4 => "M1.4",
            Stage::M1_5 => "M1.5",
            Stage::M1_6 => "M1.6",
            Stage::M1_7 => "M1.7",
            Stage::M1_8 => "M1.8",
            Stage::M1_9 => "M1.9",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Stage::M1_0 => "Aplicación base",
            Stage::M1_1 => "Obra y hoja de presupuesto",
            Stage::M1_2 => "Catálogos de recursos",
            Stage::M1_3 => "Matrices y análisis de precios unitarios",
            Stage::M1_4 => "Mano de obra: salario real y cuadrillas",
            Stage::M1_5 => "Maquinaria: costo horario",
            Stage::M1_6 => "Sobrecostos",
            Stage::M1_7 => "Programación",
            Stage::M1_8 => "Informes",
            Stage::M1_9 => "Herramientas de productividad",
        }
    }

    pub fn is_available(self) -> bool {
        self <= Self::CURRENT
    }
}

/// Pestañas de la cinta de tareas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RibbonTab {
    Project,
    Budget,
    Resources,
    Analysis,
    Scheduling,
    Overhead,
    Reports,
    Tools,
}

impl RibbonTab {
    pub const ALL: [RibbonTab; 8] = [
        Self::Project,
        Self::Budget,
        Self::Resources,
        Self::Analysis,
        Self::Scheduling,
        Self::Overhead,
        Self::Reports,
        Self::Tools,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Project => "Proyecto",
            Self::Budget => "Presupuesto",
            Self::Resources => "Insumos",
            Self::Analysis => "Análisis",
            Self::Scheduling => "Programación",
            Self::Overhead => "Sobrecostos",
            Self::Reports => "Informes",
            Self::Tools => "Herramientas",
        }
    }
}

/// Identificador de una vista del área central.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ViewId {
    Start,
    BudgetSheet,
    Catalog(ResourceKind),
    Families,
    ResourceExplosion,
    MatrixEditor,
    LaborFactor,
    Crews,
    HourlyCost,
    PriceFooter,
    Indirects,
    Financing,
    Profit,
    AdditionalCharges,
    OverheadSummary,
    Calendar,
    Gantt,
    SupplyProgram,
    ReportViewer,
    ParametricMatrices,
    QuantityTakeoff,
    CadMeasure,
    TwoCurrencies,
    PriceUpdate,
    PriceAnalysis,
    CustomFields,
    ImportExport,
    Messages,
}

/// Grupo del explorador de vistas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExplorerGroup {
    Work,
    Catalogs,
    Analysis,
    Overhead,
    Scheduling,
    Reports,
    Productivity,
}

impl ExplorerGroup {
    pub const ALL: [ExplorerGroup; 7] = [
        Self::Work,
        Self::Catalogs,
        Self::Analysis,
        Self::Overhead,
        Self::Scheduling,
        Self::Reports,
        Self::Productivity,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Work => "Obra",
            Self::Catalogs => "Catálogos",
            Self::Analysis => "Análisis de precios",
            Self::Overhead => "Sobrecostos",
            Self::Scheduling => "Programación",
            Self::Reports => "Informes",
            Self::Productivity => "Productividad",
        }
    }
}

/// Descripción estática de una vista.
#[derive(Clone, Copy, Debug)]
pub struct ViewInfo {
    pub title: &'static str,
    pub tab: RibbonTab,
    pub group: ExplorerGroup,
    pub stage: Stage,
    /// Qué hará la vista cuando esté completa.
    pub purpose: &'static str,
}

impl ViewId {
    /// Todas las vistas de M1, en el orden del explorador.
    pub fn all() -> Vec<ViewId> {
        let mut v = vec![ViewId::Start, ViewId::BudgetSheet, ViewId::Messages];
        v.extend(ResourceKind::ALL.iter().map(|k| ViewId::Catalog(*k)));
        v.extend([
            ViewId::Families,
            ViewId::ResourceExplosion,
            ViewId::MatrixEditor,
            ViewId::LaborFactor,
            ViewId::Crews,
            ViewId::HourlyCost,
            ViewId::PriceFooter,
            ViewId::Indirects,
            ViewId::Financing,
            ViewId::Profit,
            ViewId::AdditionalCharges,
            ViewId::OverheadSummary,
            ViewId::Calendar,
            ViewId::Gantt,
            ViewId::SupplyProgram,
            ViewId::ReportViewer,
            ViewId::ParametricMatrices,
            ViewId::QuantityTakeoff,
            ViewId::CadMeasure,
            ViewId::TwoCurrencies,
            ViewId::PriceUpdate,
            ViewId::PriceAnalysis,
            ViewId::CustomFields,
            ViewId::ImportExport,
        ]);
        v
    }

    pub fn info(self) -> ViewInfo {
        use ExplorerGroup as G;
        use RibbonTab as T;
        let i = |title, tab, group, stage, purpose| ViewInfo { title, tab, group, stage, purpose };
        match self {
            ViewId::Start => i("Inicio", T::Project, G::Work, Stage::M1_0, "Crear, abrir y retomar obras recientes."),
            ViewId::BudgetSheet => i(
                "Hoja de presupuesto",
                T::Budget,
                G::Work,
                Stage::M1_0,
                "Árbol de capítulos, partidas y conceptos con cantidades, precios unitarios e importes. En M1.0 el precio unitario se captura; en M1.3 vendrá de su matriz.",
            ),
            ViewId::Messages => i(
                "Mensajes y auditoría",
                T::Tools,
                G::Work,
                Stage::M1_0,
                "Bitácora de acciones, avisos y errores de la sesión.",
            ),
            ViewId::Catalog(k) => ViewInfo {
                title: k.catalog_label(),
                tab: T::Resources,
                group: G::Catalogs,
                stage: Stage::M1_2,
                purpose: "Catálogo de recursos con familias, búsqueda e inserción, historial de precios y cotizaciones. En M1.0 solo consulta, filtro y orden de datos de demostración.",
            },
            ViewId::Families => i(
                "Familias y subfamilias",
                T::Resources,
                G::Catalogs,
                Stage::M1_2,
                "Clasificación jerárquica de recursos para filtrar, depurar y homologar.",
            ),
            ViewId::ResourceExplosion => i(
                "Explosión de insumos",
                T::Resources,
                G::Analysis,
                Stage::M1_3,
                "Total de cada insumo en toda la obra, a partir de matrices y cantidades.",
            ),
            ViewId::MatrixEditor => i(
                "Matriz de precio unitario",
                T::Analysis,
                G::Analysis,
                Stage::M1_3,
                "Análisis del concepto: rendimiento, insumos, cuadrillas, básicos anidados, desperdicios y recursos porcentuales.",
            ),
            ViewId::LaborFactor => i(
                "Salario real (FSR)",
                T::Analysis,
                G::Analysis,
                Stage::M1_4,
                "Factor de salario real por categoría: días pagados y laborados, prestaciones y cuotas (RLOPSRM arts. 190 y 191).",
            ),
            ViewId::Crews => i(
                "Cuadrillas",
                T::Analysis,
                G::Analysis,
                Stage::M1_4,
                "Integración de categorías por cuadrilla con su costo por jornada.",
            ),
            ViewId::HourlyCost => i(
                "Costo horario de equipo",
                T::Analysis,
                G::Analysis,
                Stage::M1_5,
                "Cargos fijos, consumos y operación; equipo en reserva, en espera y de renta (RLOPSRM arts. 194 a 206 y 210).",
            ),
            ViewId::PriceFooter => i(
                "Pie de precios unitarios",
                T::Overhead,
                G::Overhead,
                Stage::M1_6,
                "Configuración de la cascada costo directo → indirectos → financiamiento → utilidad → cargos adicionales.",
            ),
            ViewId::Indirects => i(
                "Costos indirectos",
                T::Overhead,
                G::Overhead,
                Stage::M1_6,
                "Oficina central y de campo por rubro, personal indirecto (RLOPSRM art. 211).",
            ),
            ViewId::Financing => i(
                "Financiamiento",
                T::Overhead,
                G::Overhead,
                Stage::M1_6,
                "Flujo de egresos, anticipos y estimaciones con su tasa (RLOPSRM art. 214).",
            ),
            ViewId::Profit => i(
                "Utilidad",
                T::Overhead,
                G::Overhead,
                Stage::M1_6,
                "Porcentaje de utilidad con ISR y PTU (RLOPSRM art. 219).",
            ),
            ViewId::AdditionalCharges => i(
                "Cargos adicionales",
                T::Overhead,
                G::Overhead,
                Stage::M1_6,
                "Cargos que impone la ley, aplicados después de la utilidad (RLOPSRM art. 220).",
            ),
            ViewId::OverheadSummary => i(
                "Resumen de sobrecostos",
                T::Overhead,
                G::Overhead,
                Stage::M1_6,
                "Revisión del factor de sobrecosto y del precio de venta.",
            ),
            ViewId::Calendar => i(
                "Calendario de obra",
                T::Scheduling,
                G::Scheduling,
                Stage::M1_7,
                "Días laborables, feriados, interrupciones y fechas de inicio y término.",
            ),
            ViewId::Gantt => i(
                "Programa de obra (Gantt)",
                T::Scheduling,
                G::Scheduling,
                Stage::M1_7,
                "Barras por concepto, duraciones, dependencias, vínculos y ruta crítica.",
            ),
            ViewId::SupplyProgram => i(
                "Programa de suministros",
                T::Scheduling,
                G::Scheduling,
                Stage::M1_7,
                "Distribución temporal de materiales, mano de obra y equipo.",
            ),
            ViewId::ReportViewer => i(
                "Informes",
                T::Reports,
                G::Reports,
                Stage::M1_8,
                "Explorador de reportes, plantillas, encabezados, vista preliminar e impresión a PDF, Excel y Word.",
            ),
            ViewId::ParametricMatrices => i(
                "Matrices paramétricas",
                T::Tools,
                G::Productivity,
                Stage::M1_9,
                "Generar matrices a partir de parámetros y agregarlas al presupuesto.",
            ),
            ViewId::QuantityTakeoff => i(
                "Números generadores",
                T::Tools,
                G::Productivity,
                Stage::M1_9,
                "Operaciones lineales, de áreas, volúmenes y piezas que alimentan la cantidad del concepto.",
            ),
            ViewId::CadMeasure => i(
                "Medición sobre planos",
                T::Tools,
                G::Productivity,
                Stage::M1_9,
                "Medir sobre DXF y transferir cantidades a generadores.",
            ),
            ViewId::TwoCurrencies => i(
                "Presupuesto en dos monedas",
                T::Tools,
                G::Productivity,
                Stage::M1_9,
                "Recursos en moneda extranjera con tipo de cambio de la obra.",
            ),
            ViewId::PriceUpdate => i(
                "Actualizar precios y fechas",
                T::Tools,
                G::Productivity,
                Stage::M1_9,
                "Actualizar costos desde otra obra o desde Excel y recorrer fechas.",
            ),
            ViewId::PriceAnalysis => i(
                "Análisis gráfico del PU",
                T::Tools,
                G::Productivity,
                Stage::M1_9,
                "Composición del precio unitario y análisis de rendimientos.",
            ),
            ViewId::CustomFields => i(
                "Campos personalizados",
                T::Tools,
                G::Productivity,
                Stage::M1_1,
                "Campos propios y columnas calculadas con fórmulas; importables desde otra obra.",
            ),
            ViewId::ImportExport => i(
                "Importar y exportar",
                T::Tools,
                G::Productivity,
                Stage::M1_9,
                "Intercambio con Excel y otros formatos.",
            ),
        }
    }

    pub fn title(self) -> &'static str {
        self.info().title
    }

    /// `true` si la vista ya tiene funcionalidad (total o parcial) en esta compilación.
    pub fn has_working_content(self) -> bool {
        matches!(self, ViewId::Start | ViewId::BudgetSheet | ViewId::Messages | ViewId::Catalog(_))
    }

    /// Vistas que requieren una obra abierta.
    pub fn needs_project(self) -> bool {
        !matches!(self, ViewId::Start | ViewId::Messages)
    }

    pub fn of_tab(tab: RibbonTab) -> Vec<ViewId> {
        Self::all().into_iter().filter(|v| v.info().tab == tab).collect()
    }

    pub fn of_group(group: ExplorerGroup) -> Vec<ViewId> {
        Self::all().into_iter().filter(|v| v.info().group == group).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_view_is_unique_and_classified() {
        let all = ViewId::all();
        let set: HashSet<_> = all.iter().collect();
        assert_eq!(set.len(), all.len());
        let grouped: usize = ExplorerGroup::ALL.iter().map(|g| ViewId::of_group(*g).len()).sum();
        assert_eq!(grouped, all.len());
        for v in &all {
            assert!(!v.info().title.is_empty());
            assert!(!v.info().purpose.is_empty());
        }
    }

    #[test]
    fn only_m1_0_views_claim_to_work() {
        for v in ViewId::all() {
            if v.has_working_content() && !matches!(v, ViewId::Catalog(_)) {
                assert_eq!(v.info().stage, Stage::M1_0, "{v:?}");
            }
        }
        assert!(!ViewId::Gantt.has_working_content());
        assert!(Stage::M1_0.is_available());
        assert!(!Stage::M1_3.is_available());
    }

    #[test]
    fn every_ribbon_tab_has_views() {
        for t in RibbonTab::ALL {
            assert!(!ViewId::of_tab(t).is_empty(), "{t:?}");
        }
    }
}
