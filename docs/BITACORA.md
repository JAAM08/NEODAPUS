# Bitácora de decisiones (evidencia de sala limpia)

Cada decisión anota su fuente: **artículo** (ley o reglamento), **manual**
(funcionalidad descrita en el manual OPUS 16, usada sólo como referencia
funcional), **folleto 27** (novedades públicas de OPUS 27), **experiencia**
(Antonio) o **criterio propio**.

| # | Fecha | Decisión | Fuente |
|---|-------|----------|--------|
| D-001 | 2026-12-18 | Workspace con cinco crates: dominio, cálculo, servicios, persistencia, escritorio | Criterio propio; especificación del proyecto |
| D-002 | 2026-12-18 | Una obra = un archivo SQLite; `application_id` propio; esquema versionado con migraciones | Especificación del proyecto |
| D-003 | 2026-12-18 | Importes, cantidades y porcentajes con `rust_decimal`; guardados como TEXTO | Especificación del proyecto |
| D-004 | 2026-12-18 | Toda modificación es un comando reversible; lotes atómicos | Criterio propio |
| D-005 | 2026-12-18 | Organización de ventana: cinta por tareas, explorador lateral (proyecto, vistas, reportes, paramétricas), área central, panel inferior del renglón activo, barra de estado con totales | Manual (organización); apariencia propia |
| D-006 | 2026-12-18 | Campos del concursante con RFC, CMIC y REPSE | Folleto 27 |
| D-007 | 2026-12-18 | Importe = round(round(cantidad) × round(PU)); subtotales suman importes redondeados | Criterio propio (pendiente de confirmar con el caso Mini Súper en M1.1) |
| D-008 | 2026-12-18 | Exportar informes también a Word; importar campos personalizados desde otra obra | Folleto 27 |
| D-009 | 2026-12-18 | Paleta propia: grafito, neutros, azul de ingeniería, violeta moderado | Indicación de Antonio (18/12/2026) |
| D-010 | 2026-12-18 | Íconos propios vectoriales dibujados en código; sin fuentes de símbolos ni recursos de terceros | Criterio propio |
| D-011 | 2026-12-18 | Las vistas no implementadas se abren y declaran su etapa; no muestran cifras simuladas; la barra de estado no muestra un total sin sobrecostos | Indicación de Antonio |
| D-012 | 2026-12-18 | Nombre técnico provisional `neoopus` y extensión `.neoobra`, centralizados para cambiarlos fácilmente (sustituida por D-016) | Criterio propio, pendiente de decisión de Antonio |
| D-013 | 2026-12-18 | Tipos de licitación: licitación pública, invitación a cuando menos tres personas, adjudicación directa | LOPSRM (procedimientos de contratación) |
| D-014 | 2026-12-18 | Disposición ajustada a las capturas de OPUS 27 que envió Antonio: explorador en árbol, hoja con # / Tipo / Partida y total en el encabezado de Importe, panel de desglose con fichas por tipo, pestañas verticales de reportes y paramétricos, cinta de Presupuesto agrupada como la pestaña principal. Solo organización; íconos, colores y textos propios | Capturas de Antonio (18/12/2026) |
| D-015 | 2026-12-18 | La explosión de insumos muestra en M1.0 los insumos del catálogo con su costo y deja vacíos cantidad, importe y porcentaje hasta que existan matrices (M1.3); el pie muestra el costo directo real | Indicación de Antonio (sin cifras inventadas) |
| D-016 | 2026-12-19 | Nombre del producto NEODAPUS; nombre técnico `neodapus` (crates `neodapus-*`, ejecutable `neodapus`); extensión de obra `.neodapus`; repositorio github.com/JAAM08/NEODAPUS. El logo dibujado sigue provisional | Decisión de Antonio (19/12/2026) |
| D-017 | 2026-12-19 | Segundo ajuste a capturas de OPUS 27: menú Proyecto desplegable, pestañas fijas Inicio/Informes/Vista y pestañas de la vista activa, diálogos de abrir y crear obra, parámetros en árbol, menú contextual con atajos, análisis de presupuesto, opciones de explosión, catálogo con «matrices donde se usa», explorador de reportes en árbol | Capturas de Antonio (19/12/2026) |
| D-018 | 2026-12-19 | «Crear obra» guarda el archivo de inmediato en la carpeta elegida (propuesta: carpeta personal\NEODAPUS) y, si se marca, abre los parámetros | Captura de Antonio; criterio propio |
| D-019 | 2026-12-19 | El portapapeles lleva una columna «Nivel» y el pegado inserta el árbol completo en un solo comando (`InsertTree`, atómico y reversible); copiar un agrupador copia su contenido; las hojas de cinco columnas siguen aceptándose (el agrupador recibe los conceptos que le siguen) | Hallazgo de revisión de Antonio (19/12/2026) |
| D-020 | 2026-12-19 | Lectura estricta de números por tipo: `$` solo en importes, `%` solo en porcentajes, separador de miles solo en grupos de tres; cualquier otro caso se rechaza con su motivo (en celdas, pegado y datos de la obra) | Hallazgo de revisión de Antonio (19/12/2026) |
| D-021 | 2026-12-19 | Al abrir una obra, una fecha, criterio de redondeo o tipo de licitación ilegible es un error descriptivo, nunca un valor vacío o por omisión | Hallazgo de revisión de Antonio (19/12/2026) |
| D-022 | 2026-12-19 | Navegación por teclado calculada con una función pura que no indexa con la hoja vacía; Ctrl+V también pega en una obra vacía. GitHub Actions con formato, compilación, Clippy y pruebas (Linux) y pruebas y ejecutable (Windows) | Hallazgos de revisión de Antonio (19/12/2026) |
| D-023 | 2026-12-19 | Al abrir una obra también son error: origen del PU desconocido, decimales fuera de 0 a 8 y posición negativa de un elemento. «Acerca de» ya no llama provisional al nombre (NEODAPUS está decidido); solo el logo y la paleta siguen en revisión | Hallazgos de revisión de Antonio (19/12/2026) |
| D-024 | 2026-12-19 | El recorrido automático de la interfaz termina con código 1 si alguna comprobación falla o no termina, y corre en la CI (Linux con pantalla virtual); sus capturas quedan como artefacto | Mejora sugerida por Antonio (19/12/2026) |
| D-025 | 2026-12-19 | Identificadores de elementos y recursos: al abrir deben ser enteros entre 1 y `i64::MAX − 1` (también el padre); al guardar se convierten con comprobación, sin `as`. Los contadores no pasan de ese máximo (error «se agotaron los identificadores») y `Default` empieza en 1. Faltar el registro del cliente o del concursante es error | Hallazgos de revisión de Antonio (19/12/2026) |
| D-026 | 2026-12-19 | Revisión general de estabilidad: importes, cantidades y porcentajes con valor absoluto menor a 10¹² y máximo 12 decimales al capturar; cantidad negativa, costo negativo, valores fuera de rango y posiciones salteadas son error al abrir; cálculo de importes con aritmética comprobada (un desbordamiento se reporta, no detiene el programa); datos de la obra validan IVA y anticipo entre 0 y 100 %, tipo de cambio mayor que cero y fechas del contrato; deshacer datos de la obra no vuelve a validar; abrir una obra es de solo lectura (migración en memoria) | Revisión pedida por Antonio (19/12/2026) |
