//! Registro de vistas de M1 y su etapa de implementación.
//!
//! Cada pantalla de M1 tiene aquí su identificador, título, pestaña de la cinta
//! a la que pertenece, grupo del explorador de vistas y la etapa del
//! `docs/ROADMAP_M1.md` en la que se implementa. La interfaz usa este registro
//! para construir el explorador y para mostrar con claridad las vistas
//! pendientes, sin simular resultados.

use neodapus_domain::ResourceKind;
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
    /// Módulo 2 (estimaciones y control de obra). Fuera del alcance de M1.
    M2,
}

impl Stage {
    /// Etapa vigente de esta compilación.
    pub const CURRENT: Stage = Stage::M1_1;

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
            Stage::M2 => "M2",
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
            Stage::M2 => "Módulo 2: control de obra",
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
    BudgetAnalysis,
    /// Versiones guardadas del presupuesto (concurso, contrato, actualización).
    BudgetVersions,
    /// Desglose de un concepto en su propia pestaña.
    ConceptBreakdown(neodapus_domain::NodeId),
    /// Obras de una carpeta: búsqueda y respaldo de varias.
    ProjectLibrary,
    ConceptCatalog,
    AllResources,
    Catalog(ResourceKind),
    Families,
    /// Recursos que parecen el mismo (M1.2.7).
    Duplicates,
    /// Fórmulas generales de costo por naturaleza y moneda.
    CostFormulas,
    Suppliers,
    Quotes,
    /// Comparativo de cotizaciones.
    QuoteComparison,
    /// Bibliotecas de referencia registradas y cuál es la activa.
    ReferenceLibrary,
    ResourceExplosion,
    ResourceLoad,
    MatrixEditor,
    LaborFactor,
    Crews,
    HourlyCost,
    PriceFooter,
    Indirects,
    IndirectStaff,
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
    // Módulo 2: se muestran en el explorador como referencia, deshabilitadas.
    Estimates,
    EstimateAnalysis,
    OffCatalogConcepts,
    CostAdjustments,
}

/// Grupo (carpeta) del árbol del explorador de vistas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExplorerGroup {
    /// Propuesta: presupuesto y todo lo que se calcula sobre él.
    Proposal,
    /// Insumos: catálogos de recursos.
    Resources,
    /// Análisis: mano de obra, maquinaria y sobrecostos de detalle.
    Analysis,
    /// Herramientas de productividad e informes.
    Tools,
    /// Ejecución: reservado para M2.
    Execution,
}

impl ExplorerGroup {
    pub const ALL: [ExplorerGroup; 5] = [Self::Proposal, Self::Resources, Self::Analysis, Self::Tools, Self::Execution];
    pub fn label(self) -> &'static str {
        match self {
            Self::Proposal => "Propuesta",
            Self::Resources => "Insumos",
            Self::Analysis => "Análisis",
            Self::Tools => "Herramientas",
            Self::Execution => "Ejecución (M2)",
        }
    }
}

/// Descripción estática de una vista.
#[derive(Clone, Copy, Debug)]
pub struct ViewInfo {
    pub title: &'static str,
    pub tab: RibbonTab,
    /// Carpeta del explorador de vistas; `None` si la vista no aparece en el árbol.
    pub group: Option<ExplorerGroup>,
    pub stage: Stage,
    /// Qué hará la vista cuando esté completa.
    pub purpose: &'static str,
}

impl ViewId {
    /// Todas las vistas, en el orden del explorador.
    pub fn all() -> Vec<ViewId> {
        let mut v = vec![
            ViewId::Start,
            ViewId::Messages,
            // Propuesta
            ViewId::BudgetSheet,
            ViewId::BudgetAnalysis,
            ViewId::BudgetVersions,
            ViewId::ConceptCatalog,
            ViewId::Indirects,
            ViewId::IndirectStaff,
            ViewId::OverheadSummary,
            ViewId::ResourceExplosion,
            ViewId::SupplyProgram,
            ViewId::ResourceLoad,
            ViewId::Gantt,
            ViewId::Calendar,
            // Insumos
            ViewId::AllResources,
        ];
        v.extend(ResourceKind::ALL.iter().map(|k| ViewId::Catalog(*k)));
        v.extend([
            ViewId::Families,
            ViewId::Duplicates,
            ViewId::CostFormulas,
            ViewId::Suppliers,
            ViewId::Quotes,
            ViewId::QuoteComparison,
            ViewId::ReferenceLibrary,
            // Análisis
            ViewId::MatrixEditor,
            ViewId::LaborFactor,
            ViewId::Crews,
            ViewId::HourlyCost,
            ViewId::PriceFooter,
            ViewId::Financing,
            ViewId::Profit,
            ViewId::AdditionalCharges,
            // Herramientas
            ViewId::ReportViewer,
            ViewId::ParametricMatrices,
            ViewId::QuantityTakeoff,
            ViewId::CadMeasure,
            ViewId::TwoCurrencies,
            ViewId::PriceUpdate,
            ViewId::PriceAnalysis,
            ViewId::CustomFields,
            ViewId::ProjectLibrary,
            ViewId::ImportExport,
            // Ejecución (M2)
            ViewId::Estimates,
            ViewId::EstimateAnalysis,
            ViewId::OffCatalogConcepts,
            ViewId::CostAdjustments,
        ]);
        v
    }

    pub fn info(self) -> ViewInfo {
        use ExplorerGroup as G;
        use RibbonTab as T;
        let i =
            |title, tab, group: Option<ExplorerGroup>, stage, purpose| ViewInfo { title, tab, group, stage, purpose };
        let p = Some(G::Proposal);
        let a = Some(G::Analysis);
        let t = Some(G::Tools);
        let e = Some(G::Execution);
        match self {
            ViewId::Start => i("Inicio", T::Project, None, Stage::M1_0, "Crear, abrir y retomar obras recientes."),
            ViewId::BudgetVersions => i(
                "Versiones del presupuesto",
                T::Budget,
                p,
                Stage::M1_1,
                "Copias fechadas del presupuesto (concurso, contrato, actualización); la de contrato congelada es la base de M2.",
            ),
            ViewId::ConceptBreakdown(_) => i(
                "Desglose del concepto",
                T::Budget,
                None,
                Stage::M1_1,
                "Datos del concepto en su propia pestaña; su matriz llega en M1.3.",
            ),
            ViewId::ProjectLibrary => i(
                "Obras en carpeta",
                T::Project,
                t,
                Stage::M1_1,
                "Buscar obras en una carpeta, abrirlas y respaldar varias a la vez.",
            ),
            ViewId::ReferenceLibrary => i(
                "Biblioteca",
                T::Resources,
                Some(G::Resources),
                Stage::M1_2,
                "Bibliotecas de recursos propias: crear, registrar, elegir la activa y abrirlas para editarlas.",
            ),
            ViewId::Messages => i(
                "Mensajes y auditoría",
                T::Tools,
                None,
                Stage::M1_0,
                "Bitácora de acciones, avisos y errores de la sesión.",
            ),
            ViewId::BudgetSheet => i(
                "Presupuesto",
                T::Budget,
                p,
                Stage::M1_0,
                "Capítulos, partidas y conceptos con cantidades, precios unitarios e importes; abajo, el desglose del concepto seleccionado. Hoy el precio unitario se captura; en M1.3 vendrá de su matriz.",
            ),
            ViewId::BudgetAnalysis => i(
                "Análisis de presupuesto",
                T::Analysis,
                p,
                Stage::M1_3,
                "Resumen del presupuesto por tipo de insumo y por partida, con su participación en el costo directo.",
            ),
            ViewId::ConceptCatalog => i(
                "Conceptos",
                T::Analysis,
                p,
                Stage::M1_3,
                "Catálogo de conceptos con matriz, reutilizables en otras obras.",
            ),
            ViewId::Indirects => i(
                "Cálculo de indirectos",
                T::Overhead,
                p,
                Stage::M1_6,
                "Oficina central y de campo por rubro (RLOPSRM art. 211).",
            ),
            ViewId::IndirectStaff => i(
                "Personal en indirectos",
                T::Overhead,
                p,
                Stage::M1_6,
                "Plantilla de personal indirecto con meses y sueldos.",
            ),
            ViewId::OverheadSummary => i(
                "Cálculo de sobrecostos",
                T::Overhead,
                p,
                Stage::M1_6,
                "Factor de sobrecosto y precio de venta: indirectos, financiamiento, utilidad y cargos adicionales.",
            ),
            ViewId::ResourceExplosion => i(
                "Explosión de insumos",
                T::Resources,
                p,
                Stage::M1_3,
                "Total de cada insumo en toda la obra, agrupado por tipo, a partir de matrices y cantidades.",
            ),
            ViewId::SupplyProgram => i(
                "Programa de suministros",
                T::Scheduling,
                p,
                Stage::M1_7,
                "Distribución temporal de materiales, mano de obra y equipo.",
            ),
            ViewId::ResourceLoad => i(
                "Carga de recursos",
                T::Scheduling,
                p,
                Stage::M1_7,
                "Recursos requeridos por periodo según el programa de obra.",
            ),
            ViewId::Gantt => i(
                "Programa de obra (Gantt)",
                T::Scheduling,
                p,
                Stage::M1_7,
                "Barras por concepto, duraciones, dependencias, vínculos y ruta crítica.",
            ),
            ViewId::Calendar => i(
                "Calendario de obra",
                T::Scheduling,
                p,
                Stage::M1_7,
                "Días laborables, feriados, interrupciones y fechas de inicio y término.",
            ),
            ViewId::AllResources => ViewInfo {
                title: "Todos los recursos",
                tab: T::Resources,
                group: Some(G::Resources),
                stage: Stage::M1_2,
                purpose: "Los recursos de las ocho naturalezas en una lista: agregar, editar en la ficha o en la celda, desactivar, eliminar, ordenar, filtrar y agrupar.",
            },
            ViewId::Catalog(k) => ViewInfo {
                title: k.catalog_label(),
                tab: T::Resources,
                group: Some(G::Resources),
                stage: Stage::M1_2,
                purpose: "Recursos de esta naturaleza: agregar, editar en la ficha o en la celda, desactivar, eliminar, filtrar y ordenar. La ficha muestra el historial de precios.",
            },
            ViewId::Families => i(
                "Familias y subfamilias",
                T::Resources,
                Some(G::Resources),
                Stage::M1_2,
                "Clasificación de los recursos en dos niveles: agregar, renombrar, fusionar y eliminar familias, y arrastrar recursos a otra.",
            ),
            ViewId::Duplicates => i(
                "Duplicados posibles",
                T::Resources,
                Some(G::Resources),
                Stage::M1_2,
                "Recursos de la misma naturaleza que parecen el mismo, por qué se juntan y en qué se distinguen. No cambia nada.",
            ),
            ViewId::CostFormulas => i(
                "Fórmulas de costo",
                T::Resources,
                Some(G::Resources),
                Stage::M1_2,
                "Fórmula general de cada naturaleza para la parte nacional y la extranjera del costo, con prueba sobre un recurso.",
            ),
            ViewId::Suppliers => i(
                "Proveedores",
                T::Resources,
                Some(G::Resources),
                Stage::M1_2,
                "Los proveedores de la obra, con sus datos, cuántas cotizaciones tienen y en cuántos recursos son el proveedor por omisión.",
            ),
            ViewId::Quotes => i(
                "Cotizaciones",
                T::Resources,
                Some(G::Resources),
                Stage::M1_2,
                "Lo que cotizó cada proveedor: moneda, IVA, vigencia y precio de cada recurso en su unidad. Desde aquí se copian, se anulan y se aplican sus precios al catálogo.",
            ),
            ViewId::QuoteComparison => i(
                "Comparativo de cotizaciones",
                T::Resources,
                Some(G::Resources),
                Stage::M1_2,
                "El precio de cada proveedor para cada recurso, sin IVA y en la moneda de la obra. Señala el más bajo y aplica el que se elija.",
            ),
            ViewId::MatrixEditor => i(
                "Matriz de precio unitario",
                T::Analysis,
                a,
                Stage::M1_3,
                "Análisis del concepto: rendimiento, insumos, cuadrillas, básicos anidados, desperdicios y recursos porcentuales.",
            ),
            ViewId::LaborFactor => i(
                "Salario real (FSR)",
                T::Analysis,
                a,
                Stage::M1_4,
                "Factor de salario real por categoría: días pagados y laborados, prestaciones y cuotas (RLOPSRM arts. 190 y 191).",
            ),
            ViewId::Crews => i(
                "Cuadrillas",
                T::Analysis,
                a,
                Stage::M1_4,
                "Integración de categorías por cuadrilla con su costo por jornada.",
            ),
            ViewId::HourlyCost => i(
                "Costo horario de equipo",
                T::Analysis,
                a,
                Stage::M1_5,
                "Cargos fijos, consumos y operación; equipo en reserva, en espera y de renta (RLOPSRM arts. 194 a 206 y 210).",
            ),
            ViewId::PriceFooter => i(
                "Pie de precios unitarios",
                T::Overhead,
                a,
                Stage::M1_6,
                "Configuración de la cascada costo directo → indirectos → financiamiento → utilidad → cargos adicionales.",
            ),
            ViewId::Financing => i(
                "Financiamiento",
                T::Overhead,
                a,
                Stage::M1_6,
                "Flujo de egresos, anticipos y estimaciones con su tasa (RLOPSRM art. 214).",
            ),
            ViewId::Profit => {
                i("Utilidad", T::Overhead, a, Stage::M1_6, "Porcentaje de utilidad con ISR y PTU (RLOPSRM art. 219).")
            }
            ViewId::AdditionalCharges => i(
                "Cargos adicionales",
                T::Overhead,
                a,
                Stage::M1_6,
                "Cargos que impone la ley, aplicados después de la utilidad (RLOPSRM art. 220).",
            ),
            ViewId::ReportViewer => i(
                "Informes",
                T::Reports,
                t,
                Stage::M1_8,
                "Explorador de reportes, plantillas, encabezados, vista preliminar e impresión a PDF, Excel y Word.",
            ),
            ViewId::ParametricMatrices => i(
                "Matrices paramétricas",
                T::Tools,
                t,
                Stage::M1_9,
                "Generar matrices a partir de parámetros y agregarlas al presupuesto.",
            ),
            ViewId::QuantityTakeoff => i(
                "Números generadores",
                T::Tools,
                t,
                Stage::M1_9,
                "Operaciones lineales, de áreas, volúmenes y piezas que alimentan la cantidad del concepto.",
            ),
            ViewId::CadMeasure => i(
                "Medición sobre planos",
                T::Tools,
                t,
                Stage::M1_9,
                "Medir sobre DXF y transferir cantidades a generadores.",
            ),
            ViewId::TwoCurrencies => i(
                "Presupuesto en dos monedas",
                T::Tools,
                t,
                Stage::M1_9,
                "Recursos en moneda extranjera con tipo de cambio de la obra.",
            ),
            ViewId::PriceUpdate => i(
                "Actualizar precios y fechas",
                T::Tools,
                t,
                Stage::M1_9,
                "Actualizar costos desde otra obra o desde Excel y recorrer fechas.",
            ),
            ViewId::PriceAnalysis => i(
                "Análisis gráfico del PU",
                T::Tools,
                t,
                Stage::M1_9,
                "Composición del precio unitario y análisis de rendimientos.",
            ),
            ViewId::CustomFields => i(
                "Campos personalizados",
                T::Tools,
                t,
                Stage::M1_1,
                "Campos propios y columnas calculadas con fórmulas; importables desde otra obra.",
            ),
            ViewId::ImportExport => {
                i("Importar y exportar", T::Tools, t, Stage::M1_9, "Intercambio con Excel y otros formatos.")
            }
            ViewId::Estimates => {
                i("Estimaciones", T::Tools, e, Stage::M2, "Estimaciones de obra ejecutada. Pertenece al Módulo 2.")
            }
            ViewId::EstimateAnalysis => i(
                "Análisis de estimaciones",
                T::Tools,
                e,
                Stage::M2,
                "Acumulados, amortización de anticipo y retenciones. Pertenece al Módulo 2.",
            ),
            ViewId::OffCatalogConcepts => i(
                "Conceptos fuera de catálogo",
                T::Tools,
                e,
                Stage::M2,
                "Conceptos extraordinarios durante la ejecución. Pertenece al Módulo 2.",
            ),
            ViewId::CostAdjustments => i(
                "Ajustes de costos",
                T::Tools,
                e,
                Stage::M2,
                "Ajuste de costos con índices oficiales. Pertenece al Módulo 2.",
            ),
        }
    }

    pub fn title(self) -> &'static str {
        self.info().title
    }

    /// `true` si la vista ya tiene funcionalidad (total o parcial) en esta compilación.
    pub fn has_working_content(self) -> bool {
        matches!(
            self,
            ViewId::Start
                | ViewId::BudgetSheet
                | ViewId::Messages
                | ViewId::Catalog(_)
                | ViewId::AllResources
                | ViewId::Families
                | ViewId::Duplicates
                | ViewId::BudgetVersions
                | ViewId::ConceptBreakdown(_)
                | ViewId::ProjectLibrary
                | ViewId::CustomFields
                | ViewId::CostFormulas
                | ViewId::Suppliers
                | ViewId::Quotes
                | ViewId::QuoteComparison
                | ViewId::ReferenceLibrary
        )
    }

    /// Vistas de M2: visibles en el explorador, pero no se abren desde M1.
    pub fn is_other_module(self) -> bool {
        self.info().stage == Stage::M2
    }

    /// Vistas que requieren una obra abierta.
    pub fn needs_project(self) -> bool {
        !matches!(self, ViewId::Start | ViewId::Messages | ViewId::ProjectLibrary | ViewId::ReferenceLibrary)
    }

    /// Vistas que se usan cuando lo abierto es una biblioteca: sus catálogos y las que no
    /// son de una obra. La biblioteca no tiene hoja de presupuesto (D‑150).
    pub fn works_in_library(self) -> bool {
        !self.needs_project()
            || matches!(
                self,
                ViewId::Catalog(_)
                    | ViewId::CustomFields
                    | ViewId::AllResources
                    | ViewId::Families
                    | ViewId::Duplicates
                    | ViewId::CostFormulas
                    | ViewId::Suppliers
                    | ViewId::Quotes
                    | ViewId::QuoteComparison
            )
    }

    pub fn of_tab(tab: RibbonTab) -> Vec<ViewId> {
        Self::all().into_iter().filter(|v| v.info().tab == tab).collect()
    }

    pub fn of_group(group: ExplorerGroup) -> Vec<ViewId> {
        Self::all().into_iter().filter(|v| v.info().group == Some(group)).collect()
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
        let ungrouped = all.iter().filter(|v| v.info().group.is_none()).count();
        assert_eq!(grouped + ungrouped, all.len());
        assert_eq!(ungrouped, 2, "solo Inicio y Mensajes quedan fuera del árbol");
        for v in &all {
            assert!(!v.info().title.is_empty());
            assert!(!v.info().purpose.is_empty());
        }
    }

    /// Hallazgo N-01: la ayuda dice qué hace hoy la vista. Una etapa solo se nombra para
    /// decir qué falta, así que nunca es una que ya terminó.
    #[test]
    fn the_help_of_a_view_never_names_a_finished_stage() {
        for v in ViewId::all() {
            for finished in [Stage::M1_0, Stage::M1_1] {
                assert!(!v.info().purpose.contains(finished.code()), "{v:?}: {}", v.info().purpose);
            }
        }
    }

    #[test]
    fn only_available_views_claim_to_work() {
        for v in ViewId::all() {
            // Las de M1.2 que ya tienen contenido parcial; su etapa sigue en curso.
            let partial = matches!(
                v,
                ViewId::Catalog(_)
                    | ViewId::AllResources
                    | ViewId::Families
                    | ViewId::Duplicates
                    | ViewId::CostFormulas
                    | ViewId::Suppliers
                    | ViewId::Quotes
                    | ViewId::QuoteComparison
                    | ViewId::ReferenceLibrary
            );
            if v.has_working_content() && !partial {
                assert!(v.info().stage.is_available(), "{v:?}");
            }
            if v.is_other_module() {
                assert!(!v.has_working_content());
                assert_eq!(v.info().group, Some(ExplorerGroup::Execution));
            }
        }
        assert!(!ViewId::Gantt.has_working_content());
        assert!(Stage::M1_0.is_available() && Stage::M1_1.is_available());
        assert!(!Stage::M1_3.is_available());
        assert!(!Stage::M2.is_available());
    }

    #[test]
    fn a_library_only_has_its_catalogs() {
        for v in ViewId::all().into_iter().filter(|v| v.needs_project() && v.works_in_library()) {
            // Y sus campos personalizados, que viajan con ella.
            let own = v == ViewId::CustomFields || v.info().group == Some(ExplorerGroup::Resources);
            assert!(own, "{v:?}");
            assert!(v.has_working_content(), "{v:?}");
        }
        assert!(!ViewId::BudgetSheet.works_in_library() && !ViewId::BudgetVersions.works_in_library());
    }

    #[test]
    fn every_ribbon_tab_has_views() {
        for t in RibbonTab::ALL {
            assert!(!ViewId::of_tab(t).is_empty(), "{t:?}");
        }
    }
}
