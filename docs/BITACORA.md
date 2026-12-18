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
| D-012 | 2026-12-18 | Nombre técnico provisional `neoopus` y extensión `.neoobra`, centralizados para cambiarlos fácilmente | Criterio propio, pendiente de decisión de Antonio |
| D-013 | 2026-12-18 | Tipos de licitación: licitación pública, invitación a cuando menos tres personas, adjudicación directa | LOPSRM (procedimientos de contratación) |
