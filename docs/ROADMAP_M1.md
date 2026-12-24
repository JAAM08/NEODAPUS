# Roadmap de M1 · Presupuesto programable

Cada etapa sigue el ciclo: análisis → diseño funcional y visual → arquitectura
→ implementación → pruebas → auditoría → cierre. **No se avanza a la siguiente
etapa sin aprobación de Antonio.** M2 (estimaciones y control de obra) empieza
cuando M1 se cierre.

| Etapa | Nombre | Estado |
|-------|--------|--------|
| M1.0 | Aplicación base | Aprobada (19/12/2026) |
| M1.1 | Obra y hoja de presupuesto | **APROBADA Y CERRADA** (21/12/2026) |
| M1.2 | Catálogos de recursos | En curso: M1.2.1 y M1.2.2 cerradas (23/12/2026); M1.2.3 por revisar |
| M1.3 | Matrices y análisis de precios unitarios | — |
| M1.4 | Mano de obra: salario real y cuadrillas | — |
| M1.5 | Maquinaria: costo horario | — |
| M1.6 | Sobrecostos | — |
| M1.7 | Programación | — |
| M1.8 | Informes | — |
| M1.9 | Herramientas de productividad | — |
| Cierre M1 | Caso real completo y auditoría | — |

## M1.0 · Aplicación base
**Alcance:** workspace Rust, arquitectura por capas, armazón de la ventana
(barra superior, cinta, explorador, área acoplable, panel contextual, barra de
estado), temas, componentes, registro de vistas, vistas pendientes, obra en
SQLite con migraciones, deshacer/rehacer, hoja de presupuesto con PU
capturado, catálogos de consulta, datos de la obra, respaldos, documentación.

**Criterios de aceptación:** compila; `fmt`, `check`, `test`, `clippy` sin
errores ni advertencias; la aplicación abre; navegación, paneles, vistas,
tablas y controles funcionan (recorrido automático `--screenshot`); probada
en 1600×900, 1366×768, 1280×720 y 1024×640.

**Falta para aprobar:** revisión de Antonio en Windows (ver README) y
revisión de la paleta, el logo y los íconos provisionales. El nombre quedó
decidido: NEODAPUS, técnico `neodapus`, extensión `.neodapus`.

## M1.1 · Obra y hoja de presupuesto
- Hoja: arrastrar y soltar, edición masiva (por %, sustituir texto),
  numeración y renumeración de claves, estilos por nivel, búsqueda y
  reemplazo, pegar con asistente de columnas.
- Versiones del presupuesto (concurso, contrato, actualización) con versión
  congelada (base para M2).
- Configuración de columnas: orden, anchos guardados con la obra, campos
  personalizados y calculados (fórmulas), importar campos desde otra obra.
- Datos de la obra: divisiones (dependencia), logotipos, búsqueda de obras en
  carpeta, respaldo de varias obras.
- Escritura incremental en SQLite (sólo lo que cambió).
- **Prueba de cierre:** capturar a mano el catálogo de 44 conceptos del Mini
  Súper Gas La Última Estación con cantidades y PU capturados; costo directo
  igual al del proyecto 400 ($408,430.61) al centavo.

**Estado (19/12/2026):** todo el alcance está hecho y verificado (ver
`docs/ENTREGA_M1.1.md`). Prueba de cierre (21/12/2026): se hizo con la
cotización final que mandó Antonio (47 conceptos, no 44) y cuadra al centavo;
queda provisional hasta tener el precio definitivo de la luminaria. Los datos
del cliente están fuera del repositorio (bitácora D-040). Cierre del plan
(21/12/2026): importar parámetros de otra obra, eliminar obra a la papelera,
respaldo en .zip y agrupadores con unidad y cantidad (D-041 a D-044).
Auditoría final (21/12/2026): cantidad de agrupador sin capturar ≠ cero
(esquema 4), restauración .zip en una sola operación, eliminar probado con su
confirmación, versiones que restauran sus parámetros de cálculo (D-045 a
D-049); CI en verde en Linux y Windows.

**APROBADA Y CERRADA (21/12/2026), bitácora D-050.** Código de cierre
`fdfe001`; CI 50851416294 con 4 de 4 trabajos en verde (158 pruebas en Linux
y en Windows, recorrido 62/62, prueba de uso 99/99, también con el ejecutable
Release de Windows). El precio de la luminaria IL-01 del Mini Súper sigue
provisional: es una actualización futura de los datos de aceptación y no
reabre M1.1 salvo que la prueba detecte un error de cálculo.

## M1.2 · Catálogos de recursos
Captura, edición y eliminación segura en los 8 catálogos; familias y
subfamilias; búsqueda e inserción (F5); historial de precios y cotizaciones
por proveedor; depurar y homologar; «matrices donde se usa»; adjuntar
archivos; campos personalizados. Prueba: catálogo real de JADA.

Diseño aprobado el 22/12/2026 (`DISEÑO_M1.2.md`, rev. 2.4). Nueve entregas en
orden, cada una con la revisión de Antonio antes de la siguiente:

| Entrega | Estado |
|---|---|
| M1.2.1 Modelo de datos, migraciones y tipos de archivo | **APROBADA Y CERRADA** (23/12/2026), `c494625` (`ENTREGA_M1.2.1.md`) |
| M1.2.2 Tres monedas y fórmulas de costo | **APROBADA Y CERRADA** (23/12/2026), `89bf675` (`ENTREGA_M1.2.2.md`) |
| M1.2.3 Ficha, alta, edición, estados y eliminación segura | Probada en Linux y Windows; falta la aprobación definitiva (`ENTREGA_M1.2.3.md`) |
| M1.2.4 a M1.2.9 | Sin iniciar |

## M1.3 · Matrices y análisis de precios unitarios
Motor `calc::matrix`: matrices por concepto y compartidas, básicos y
anidados (sin ciclos), rendimientos, desperdicios, recursos porcentuales
(arts. 207 y 209), relación concepto–matriz, desglose y explosión de
insumos, recálculo en cascada. Prueba: matrices del Mini Súper al centavo. Un
recurso inactivo no se puede agregar a una matriz (diseño de M1.2, RN‑49).
Antes de cambiar la ficha de matriz hace falta la captura de OPUS que aclare la
pág. 82 (diseño de M1.2, §3.3; D‑095). Incluye la cantidad por expresión en
materiales (manual, pág. 72; D‑096).

## M1.4 · Mano de obra
Motor `calc::labor`: FSR con días pagados y laborados, IMSS por clase de
riesgo, INFONAVIT, SAR, CEAV, tablas anuales (salario mínimo, UMA);
cuadrillas. Prueba: oficial con salario nominal $600, clase V, días 2026,
contra Excel revisado por Antonio.

## M1.5 · Maquinaria
Motor `calc::equipment`: cargos fijos, consumos, operación, reserva, espera
y renta (arts. 194–206 y 210). Incluye el dato Año del equipo, pospuesto de M1.2.3
(D‑094). Prueba: ejemplo resuelto con el Reglamento.

## M1.6 · Sobrecostos
Motor `calc::overhead`: pie de PU configurable, indirectos de oficina
central y campo, personal indirecto, financiamiento con anticipos y
estimaciones, utilidad, cargos adicionales; total en barra de estado.
Prueba: indirectos $23,800, financiamiento 0 %, utilidad 8 % sobre CD
$408,430.61 → subtotal $466,809.06 antes de IVA.

## M1.7 · Programación
Calendario, Gantt con barras editables, dependencias, ruta crítica,
programas de suministros. Alimenta el financiamiento de M1.6.

## M1.8 · Informes
Crate `neodapus-reports`: Typst (PDF), `rust_xlsxwriter` (Excel), Word;
explorador, plantillas, encabezados y pies, vista preliminar. Primeros tres
formatos por definir con Antonio.

## M1.9 · Productividad
Generadores, medición sobre planos, dos monedas, actualización de precios
y fechas, matrices paramétricas, análisis gráfico y de rendimientos,
importación/exportación (`calamine`).

## Cierre de M1
Presupuesto real completo del Mini Súper (44 conceptos) al centavo, con
reportes; auditoría de sala limpia (bitácora); decisión sobre el servidor
MCP (crate `neodapus-mcp`, SDK `rmcp`).

## Dependencias futuras verificadas (18/12/2026)

Se comprobó con `cargo check` que estas versiones compilan junto con las del
workspace (egui 0.38.1, rusqlite 0.44, rust_decimal 1.43). Se agregarán al
workspace en su etapa para no cargar dependencias sin uso:

| Crate | Versión | Etapa |
|-------|---------|-------|
| `typst` + `typst-pdf` | 0.15.1 | M1.8 |
| `rust_xlsxwriter` | 0.106.0 | M1.8 |
| `calamine` | 0.40.0 | M1.9 |
| `rmcp` | 3.16.0 | por decidir |
