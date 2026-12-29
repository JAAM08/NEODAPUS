# Diseño de interfaz y experiencia de usuario: M1 (Presupuesto programable)

Versión del documento: M1.2.8, cerrada · 29 de diciembre de 2026 · producto NEODAPUS (antes neoøpus).
Primera versión: M1.0, 18 de diciembre de 2026.

Este documento define **todas** las pantallas de M1, aunque la mayoría se
implemente en etapas posteriores (ver `ROADMAP_M1.md`). Cada pantalla indica su
etapa con una insignia `[M1.x]`. Las capturas reales de lo ya construido están
en `docs/capturas/`: salen del programa, con la obra de demostración o de la prueba de uso, y
sus datos son ficticios. Hasta la 87 son de M1.2.4 y de la 88 a la 100, de M1.2.5, salvo la 39, 40, 41, 44, 45, 46, 47, 52, 58
y 59, que se conservan como quedaron en las entregas ya cerradas que las citan. Las de
`docs/capturas/prueba-de-uso` son de M1.1 a M1.2.3 y de M1.2.6 a M1.2.8.

## 0. Fuentes y criterio de sala limpia

| Fuente | Qué se tomó | Qué **no** se tomó |
|--------|-------------|--------------------|
| Manual OPUS Presupuesto Programable (OPUS 16, 2016, 260 p.) | Inventario de funciones, orden de trabajo, qué datos se capturan, qué vistas existen y cómo se relacionan | Textos, capturas, íconos, nombres de menús literales, formatos |
| Folleto público «Novedades OPUS 27» (ecosoft.com.mx) | Funciones **verificadas** en la versión 27 (ver tabla 0.1) | Imágenes, diseño gráfico, redacción |
| Conocimiento propio del oficio y RLOPSRM | Vocabulario del oficio (presupuesto, matriz, explosión de insumos…), reglas de cálculo | — |

La **organización** (dónde va cada panel, qué columnas tiene una tabla, la
lógica de pestañas por tarea) sigue la forma de trabajo a la que está
acostumbrado quien presupuesta en México. La **apariencia** (paleta, íconos,
tipografía, textos, marca) es propia. Los wireframes de este documento son
originales.

### 0.1 Funciones de OPUS 16 frente a lo verificado de OPUS 27

Sólo se encontró una fuente pública y oficial de la versión 27: el folleto de
novedades. No se localizaron manuales, ayudas ni videos oficiales de la 27 con
pantallas del Módulo 1. Por eso:

| Función | OPUS 16 (manual) | OPUS 27 (folleto) | Decisión para NEODAPUS |
|---------|------------------|-------------------|------------------------|
| Cinta de opciones por pestañas, barra de acceso rápido | Documentado | No mencionado (no hay evidencia de cambio) | Se adopta la organización por pestañas de tarea |
| Exploradores de vistas, reportes y matrices paramétricas | Documentado | No mencionado | Se adoptan como pestañas del explorador lateral |
| Parámetros del proyecto: cliente, concursante, licitación | Documentado | **Campos del concursante integrados: RFC, registros CMIC y REPSE, domicilio y contacto** | Se incluyen RFC, CMIC y REPSE en «Concursante» (ya implementado en M1.0) |
| Reportes a Excel | Documentado | — | M1.8 |
| Reportes en Word | No | **Nuevo: reporteador genera Word** | M1.8 incluye exportar a Word |
| Campos personalizados y columnas calculadas | Documentado | **Nuevo: importar campos personalizados desde otra obra** | M1.1 incluye importación desde otra obra |
| Inteligencia artificial (OPUS ai) | No | **Nuevo: abrir OPUS ai, importar conceptos analizados, enviar catálogo de referencia** | Equivalente propio: servidor MCP (por decidir su etapa); no se replica OPUS ai |
| Trabajo en red, servidor de datos, seguridad por usuarios | Documentado | No mencionado | Fuera de alcance (aplicación local, una obra = un archivo) |
| Estimaciones, Kanban, indicadores, contratos | — | Módulo 2 | Reservado para M2 |

Todo lo demás de este documento proviene del manual de 2016 y del criterio
propio; **no se afirma** que OPUS 27 se comporte igual.

## 1. Principios de diseño

1. **Densidad útil**: tablas de 21 px por renglón, tipografía de 12.5 px,
   paneles con márgenes de 6 px. Nada de tarjetas decorativas.
2. **El presupuesto siempre a la vista**: la hoja es la vista principal; la
   matriz, los generadores y las notas del renglón activo aparecen debajo sin
   salir de ella.
3. **Una acción, un lugar visible y un atajo**: cada operación frecuente está
   en la cinta, en el menú contextual y en el teclado.
4. **Honestidad del estado**: lo que no existe se muestra como pendiente con
   su etapa. Nunca se muestran cifras simuladas. La barra de estado no muestra
   un total que todavía no puede calcularse.
5. **Todo se puede deshacer** (Ctrl+Z) y los cambios sin guardar se avisan.
6. **Identidad sobria**: neutros, grafito y azul de ingeniería; violeta sólo
   para la marca y la pestaña activa.

## 2. Mapa de navegación

```
                               ┌──────────────┐
                 arranque ───▶ │    Inicio    │──── Nueva / Abrir / Demostración / Restaurar
                               └──────┬───────┘
                                      ▼
┌──────────────────────────────── Ventana principal ────────────────────────────────┐
│ Cinta: Proyecto │ Presupuesto │ Insumos │ Análisis │ Programación │ Sobrecostos │   │
│        Informes │ Herramientas                                                    │
│                                                                                   │
│  Explorador          Área de trabajo (pestañas acoplables)                        │
│  ├ Proyecto ───────▶ Hoja de presupuesto ◀──── Búsqueda global (Ctrl+F)           │
│  │  ├ árbol de       │   └ renglón activo ──▶ Panel contextual                   │
│  │  │ agrupadores ───┘        (Detalle · Matriz · Generadores · Notas ·           │
│  │  └ catálogos ──────▶ Catálogos (8)         Validación · Mensajes)              │
│  ├ Vistas ───────────▶ cualquier vista de M1 (registro de vistas)                 │
│  ├ Reportes ─────────▶ Informes [M1.8]                                            │
│  └ Paramétricas ─────▶ Matrices paramétricas [M1.9]                               │
│                                                                                   │
│  Diálogos: Obra nueva · Datos de la obra · Columnas · Confirmar cambios ·         │
│            Atajos · Acerca de · (futuros: búsqueda de recursos F5, generadores…)  │
└───────────────────────────────────────────────────────────────────────────────────┘
```

Relaciones principales entre vistas:

| Desde | Acción | Hacia |
|-------|--------|-------|
| Hoja de presupuesto | Seleccionar concepto | Panel contextual (Detalle, Matriz, Generadores, Notas) |
| Hoja de presupuesto | Doble clic en P. unitario de concepto con matriz [M1.3] | Editor de matriz |
| Editor de matriz [M1.3] | Doble clic en insumo | Catálogo del tipo de insumo, con el insumo seleccionado |
| Catálogo de mano de obra [M1.4] | «Salario real» | Hoja de FSR de la categoría |
| Catálogo de equipo [M1.5] | «Analizar» | Costo horario del equipo |
| Validación | Clic en observación | Renglón correspondiente en la hoja |
| Búsqueda global | Clic en resultado | Renglón en la hoja o catálogo correspondiente |
| Explorador · árbol | Clic en agrupador | Renglón del agrupador en la hoja (lo expande y selecciona) |
| Sobrecostos [M1.6] | Cambiar un porcentaje | Recalcula el pie de PU; la barra de estado muestra el nuevo total |
| Programa de obra [M1.7] | Seleccionar barra | Concepto en la hoja |

## 3. Ventana principal [M1.0 · implementada]

```
┌─[▣ NEODAPUS M1.0]│[nuevo][abrir][guardar][deshacer][rehacer]│ Obra activa · sin guardar ───[Buscar en la obra (Ctrl+F)][◧][⬓][◐]┐ ← barra superior (grafito)
├──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│ Proyecto  Presupuesto  Insumos  Análisis  Programación  Sobrecostos  Informes  Herramientas                        [⌃] │ ← pestañas de la cinta
│ ┌Insertar────────────┐┌Estructura─────────────────────────────┐┌Portapapeles┐┌Vista──────────────┐┌Análisis────────────┐ │
│ │[Agrup.][Conc.][Elim]││[Subir][Bajar][Sangrar][Desang][Exp][Con]││[Copiar][Pegar]││[Columnas][Validar][Buscar]││[Matriz][Gen.][Masiva]│ │ ← grupos (botones 64×50)
├───────────────┬──────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│[Proyecto]Vistas│ Hoja de presupuesto ✕ │ Materiales ✕ │ Programa de obra (Gantt) · M1.7 ✕                                 [✕]│ ← pestañas acoplables
│ Reportes Param.│ [Filtrar renglones…] 28 renglones · 1 seleccionado                  PU capturado · matrices en M1.3  │
│ OBRA           │ Clave │ Descripción                                  │Unidad│ Cantidad │ P. unitario │   Importe │ %   │
│ ⌂ Obra demo…   │ 01    │ ▾ PRELIMINARES                               │      │          │             │ $5,067.00 │1.08 │
│ PRESUPUESTO    │ 01-001│     Limpieza y despalme del terreno…         │ m2   │  180.000 │      $18.40 │ $3,312.00 │0.71 │
│ Hoja · $467,7… │ 02    │ ▾ CIMENTACIÓN                                │      │          │             │$94,286.35 │20.16│
│  01 PRELIM.    │ 02.01 │   ▾ Excavaciones y rellenos                  │      │          │             │$16,119.15 │3.45 │
│  02 CIMENT.    │ 02-001│       Excavación a mano en material tipo II… │ m3   │   42.600 │     $245.00 │$10,437.00 │2.23 │
│   02.01 …      │ …     │ …                                            │      │          │             │           │     │
│ CATÁLOGOS      ├──────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│ Materiales (8) │ [Detalle] Matriz  Generadores  Notas  Validación (1)  Mensajes •                                     [✕]│ ← panel contextual
│ Mano de obra…  │ Tipo  Concepto   Clave 02-004 │ Importe $47,726.00  % del CD 10.20 % │ Unidad m3  Cantidad 9.800 …      │
├────────────────┴──────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│ [Guardado] ⚠ 1 aviso · 18 conceptos · 10 agrupadores · último mensaje…   Costo directo $467,750.65 MXN │ Sobrecostos: M1.6 │ Total: pendiente │ ← barra de estado
└──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

### 3.1 Barra superior
| Elemento | Comportamiento |
|----------|----------------|
| Marca y versión | Marca dibujada (provisional) + nombre + etapa |
| Acceso rápido | Nueva, Abrir, Guardar, Deshacer, Rehacer. Deshacer/Rehacer muestran en su ayuda qué acción revierten; se deshabilitan sin historial |
| Obra activa | Nombre (ámbar si es demostración). Clic abre «Datos de la obra». Ayuda: ruta del archivo. Indicador «sin guardar» |
| Búsqueda global | Ctrl+F. Busca claves y descripciones en presupuesto y catálogos, sin distinguir mayúsculas ni acentos, varias palabras. Lista flotante de hasta 40 resultados; Esc cierra |
| Interruptores | Explorador (F7), panel contextual (F8), tema claro/oscuro |

### 3.2 Cinta de tareas
- Ocho pestañas; la activa se marca en violeta y se recuerda entre sesiones.
- Doble clic en una pestaña o Ctrl+F1 contrae la cinta (sólo pestañas).
- Botones de 64×50 px con ícono propio y texto de dos líneas; grupos con título.
- **Botón habilitado = acción real.** Funciones futuras: visibles,
  deshabilitadas, con ayuda «Disponible en M1.x · etapa».
- En ventanas angostas la cinta se desplaza horizontalmente (no se recorta).

Contenido por pestaña (✓ = funciona en M1.0; ◻ = abre vista pendiente; ✕ = deshabilitado hasta su etapa):

| Pestaña | Grupos y botones |
|---------|------------------|
| Proyecto | Obra: Nueva ✓, Abrir ✓, Guardar ✓, Guardar como (duplicar) ✓, Cerrar ✓ · Configuración: Datos de la obra ✓, Pie de PU ✕ M1.6 · Respaldos: Respaldar ✓, Restaurar ✓ · Demostración: Obra de ejemplo ✓ |
| Presupuesto | Insertar: Agrupador ✓, Concepto ✓, Eliminar ✓ · Estructura: Subir ✓, Bajar ✓, Sangrar ✓, Desangrar ✓, Expandir ✓, Contraer ✓ · Portapapeles: Copiar ✓, Pegar ✓ · Vista: Columnas ✓, Validar ✓, Buscar ✓ · Análisis: Asignar matriz ✕ M1.3, Generador ✕ M1.9, Edición masiva ✓ (M1.1) |
| Insumos | Catálogos: Materiales, Mano de obra, Herramienta, Equipo, Auxiliares, Matrices, Fletes, Trabajos ✓ (consulta) · Herramientas: Familias ◻, Depurar ✓, Homologar ✓, Duplicados posibles ✓, Explosión ◻ |
| Análisis | Matriz ◻, Básicos ✕ · Salario real ◻, Cuadrillas ◻ · Costo horario ◻ |
| Programación | Calendario ◻, Gantt ◻, Suministros ◻, Ruta crítica ✕ |
| Sobrecostos | Pie de PU ◻, Indirectos ◻, Financiamiento ◻, Utilidad ◻, Cargos adicionales ◻, Resumen ◻ |
| Informes | Explorador ◻, Vista previa ✕, PDF ✕, Excel ✕, Word ✕ |
| Herramientas | Productividad: Paramétricas ◻, Generadores ◻, Medir planos ◻, Dos monedas ◻, Actualizar precios ◻, Análisis gráfico ◻, Campos ◻, Importar ◻ · Entorno: Explorador ✓, Panel inferior ✓, Tema ✓, Restablecer distribución ✓, Mensajes ✓, Atajos ✓, Acerca de ✓ |

### 3.3 Explorador lateral (redimensionable 180–520 px, F7)
Pestañas:
1. **Proyecto** ✓: obra (clic → datos), «Hoja de presupuesto · costo directo»,
   árbol de agrupadores con sangría por nivel (clic → selecciona en la hoja;
   ayuda con el importe), catálogos con su número de recursos.
   Estado vacío: «No hay obra abierta» + Nueva / Abrir.
2. **Vistas** ✓ (explorador de vistas): todas las vistas de M1 agrupadas (Obra,
   Catálogos, Análisis de precios, Sobrecostos, Programación, Informes,
   Productividad) con insignia de etapa; ayuda con el propósito de cada una.
3. **Reportes** [M1.8]: lista de reportes previstos agrupados; hoy
   deshabilitados con su etapa.
4. **Paramétricas** [M1.9]: familias de matrices paramétricas.

### 3.4 Área de trabajo
- Pestañas acoplables (`egui_dock`): se reordenan, se dividen en paneles
  lado a lado y se desprenden como ventanas flotantes arrastrando la pestaña.
- Las vistas pendientes llevan la etapa en el título de su pestaña.
- Abrir una vista ya abierta la enfoca (no duplica).
- Sin pestañas: «No hay vistas abiertas. Ábralas desde la cinta o el explorador».
- La distribución se recuerda; «Restablecer» vuelve a la de fábrica.

### 3.5 Panel contextual (inferior, redimensionable 90–520 px, F8)
| Pestaña | Contenido | Etapa |
|---------|-----------|-------|
| Detalle | Tipo (nivel o concepto), clave, importe, % del costo directo, unidad, cantidad, PU, origen del PU, descripción completa | M1.0 ✓ |
| Matriz | Desglose de la matriz del concepto activo (ver §6.1) | M1.3 |
| Generadores | Números generadores del concepto (ver §10.2) | M1.9 |
| Notas | Texto libre del renglón; Aplicar/Descartar; se guarda con la obra; se deshace | M1.0 ✓ |
| Validación | Observaciones con ícono de severidad; clic lleva al renglón | M1.0 ✓ |
| Mensajes | Bitácora de la sesión con hora y tipo; Limpiar | M1.0 ✓ |

### 3.6 Barra de estado
Izquierda (se recorta primero en ventanas angostas): estado de la obra
(«Guardado» / «Cambios sin guardar» / «DEMOSTRACIÓN · datos ficticios»),
observaciones (clic → Validación), conteo de conceptos y agrupadores, último
mensaje (clic → Mensajes). Derecha (siempre visible): **Costo directo** con
moneda, **Sobrecostos** (hoy «M1.6»), **Total** (hoy «pendiente»; en M1.6:
precio de venta sin IVA y con IVA).

### 3.7 Adaptación a resoluciones
- Mínimo 960×600. Probado en 1600×900, 1366×768, 1280×720 y 1024×640
  (capturas en `docs/capturas/`).
- Paneles con tamaño mínimo y máximo; la hoja de presupuesto y los catálogos
  tienen desplazamiento horizontal debajo de su ancho mínimo; la cinta se
  desplaza; la barra de estado recorta primero lo menos importante.

### 3.8 Ajuste a las capturas de OPUS 27 de Antonio (18/12/2026)

Antonio envió capturas de OPUS 27 (presupuesto programable y explosión de
insumos) como referencia de **organización**. Se copió la disposición y el
flujo; los íconos, colores, textos y dibujos siguen siendo propios. Lo que no
existe todavía muestra su estructura con aviso de etapa y sin cifras.

| Elemento de la referencia | En NEODAPUS M1.0 | Estado |
|---|---|---|
| Explorador en árbol: obra → Propuesta / Insumos / Ejecución | Árbol: obra → Propuesta, Insumos (con conteos), Análisis, Herramientas, Ejecución (M2, atenuada) | ✓ |
| Hoja con columnas #, Tipo, Partida, Concepto, Unidad, Cantidad, PU, Importe, % | Mismas columnas; el total va en el encabezado «Importe»; conceptos en dos renglones; agrupadores con fondo, flecha y carpeta | ✓ |
| Panel inferior con fichas por tipo de insumo y subtotales | Fichas Todos, Materiales, Mano de obra, Herramienta, Equipo, Auxiliares, Matrices, Fletes, Trabajos; subtotales «—» y tabla vacía hasta M1.3 | estructura ✓, contenido M1.3 |
| Pestañas verticales «Explorador de reportes» y «Explorador de paramétricos» | Franja derecha con pestañas giradas; abren la lista de informes previstos (M1.8) y la explicación de paramétricas (M1.9) | estructura ✓ |
| Explosión de insumos agrupada por tipo con subtotal, %, y pie con importes | Grupos «Tipo: …» contraíbles; columnas Clave, Descripción, Unidad, Cantidad, Costo, Importe, Porcentaje; pie con costo directo real y lo demás pendiente | estructura ✓, cantidades M1.3 |
| Cinta principal: Portapapeles, Editar, Buscar, Filtrar, Agrupar, Cálculo, Mover | Pestaña Presupuesto: Portapapeles (Copiar, Copiar con encabezados, Pegar, Seleccionar todo), Editar (Agrupador, Concepto, Desglosar, Modificar, Eliminar, Deshacer), Buscar (En la obra, En vista), Filtrar (M1.1), Estructura (Arriba, Abajo, Sangrar, Desangrar, Expandir, Contraer), Cálculo (Recalcular, Validar, Columnas) | ✓ (Cortar y filtros por columna en M1.1) |
| Pestañas «Informe de auditoría / ejecución» abajo a la izquierda | La barra de estado lleva a Validación y Mensajes | equivalente |
| Botón «Desglosar en pestaña nueva», «Agrupar» de la hoja | No incluidos | M1.1 / M1.3 |

Wireframe de la ventana después del ajuste:

```
┌ NEODAPUS M1.0 │ obra                        [Buscar en la obra]  ◧ ▭ ◐ ┐
│ Proyecto  Presupuesto  Insumos  Análisis  Programación ...            │
│ [Portapapeles][Editar][Buscar][Filtrar][Estructura][Cálculo][Análisis]│
├────────────────┬──────────────────────────────────────────────────┬──┤
│ Explorador     │ Presupuesto ×  Explosión ×                        │R │
│ ▾ Obra         │ # │ Tipo        │Partida│ Concepto │U│Cant│PU│Imp │e │
│  ▾ Propuesta   │ 1 │▾▣ Capítulo  │ 01    │ PRELIM…  │ │    │  │ $  │p │
│    Presupuesto │ 2 │  ▤ Concepto │ 01-001│ texto en │m│ …  │… │ $  │o │
│    Análisis…   │   │             │       │ 2 líneas │ │    │  │    │r │
│  ▾ Insumos     ├──────────────────────────────────────────────────┤t │
│    Todos (n)   │ Desglose Generadores Notas Detalle Validación Msj │e │
│    Materiales  │ [Todos][Mat][MO][Herr][Eq][Aux][Matr][Flet][Trab] │s │
│  ▸ Análisis    │ Clave │ Descripción │ U │ Cant │ Rend │ CU │ Total  │P │
│  ▸ Ejecución   │ (vacío hasta M1.3)                                │a │
├────────────────┴──────────────────────────────────────────────────┴──┤
│ estado · avisos · conteos · mensaje        Costo directo · Total: pend│
└───────────────────────────────────────────────────────────────────────┘
```

Para seguir ajustando con nuevas capturas: el árbol sale de `ExplorerGroup`
y `ViewId::info()` (crate `neodapus-app`, `views.rs`); las columnas de la
hoja de `BudgetColumn` (`state.rs`); las fichas del desglose de
`shell/context.rs`; la cinta de `shell/ribbon.rs`. Cada cambio de
organización se anota en la bitácora.

### 3.9 Segundo ajuste a capturas de OPUS 27 (19/12/2026)

Antonio envió 14 capturas más (inicio sin obra, menú Proyecto, abrir y crear
obra, parámetros generales, menú contextual de la hoja, hojas apiladas,
análisis de presupuesto, opciones y vista de explosión, editor de matriz bajo
el concepto y catálogo con «matrices donde se usa»). Igual que en §3.8 se
copió la organización; íconos, colores y textos son propios.

| Elemento de la referencia | En NEODAPUS M1.0 | Estado |
|---|---|---|
| Menú «Proyecto» desplegable (crear, abrir, cerrar, copiar, respaldar y restaurar, eliminar, proteger, importar, exportar, imprimir, configuración, parámetros, ayuda, salir) | Botón «Proyecto» con la lista de comandos, íconos y atajos; lo que no existe aparece deshabilitado con su etapa | ✓ |
| Pestañas fijas Inicio, Informes, Vista y pestañas de la vista activa | Inicio (Proyecto, Herramientas, Sistema, Configuración del proyecto), Informes, Vista; «Principal» y «Herramientas» cambian según la vista (hoja, catálogo, explosión, análisis) | ✓ |
| Principal de la hoja: Ver, Portapapeles, Editar, Estructura, Buscar, Desplegar, Filtrar, Cálculo | Igual organización: Programación, Ajustar renglones a textos, Agregar elemento (concepto, agrupador, agrupador en siguiente nivel), Modificar, Desglosar, Primer nivel, Resumen de agrupadores, Todo, Nivel, Recalcular, Auditoría | ✓ (Cortar y filtros por columna en M1.1) |
| Diálogo «Abrir proyecto» con recientes, filtro por columna y ficha de información | «Abrir obra»: recientes con ubicación y último acceso, filtros, ficha leída del archivo (obra, descripción, cliente, concursante, tipo, costo directo, fecha de costos) y «Buscar en el equipo» | ✓ |
| Diálogo «Crear proyecto» con nombre, carpeta y casilla de abrir configuración | «Crear obra»: nombre, carpeta, casilla; la obra se guarda al crearla y abre sus parámetros | ✓ |
| Parámetros generales con árbol Datos / Configuración / Estimaciones | Mismo árbol; «Obra» con fichas Información general, Fechas, Información adicional; «Cálculos» con decimales y factores de ajuste | ✓ (lo que depende de etapas futuras, deshabilitado) |
| Menú contextual de la hoja con atajos | Mismos comandos y atajos (Insert, Ctrl+Mayús+A, Ctrl+Mayús+G, F2, Supr, Mayús+F2, F4, F9, F5) | ✓ |
| Hojas apiladas | El área central ya permite arrastrar una pestaña para dividirla en dos hojas | ✓ |
| Análisis de presupuesto por tipo de insumo y sobrecosto | Vista con todas las columnas; solo el PU total es real, el reparto muestra «—» | estructura ✓, reparto M1.3/M1.6 |
| Opciones de la explosión de insumos | Diálogo con alcance, nivel, tipos a incluir y opciones de la obra; hoy se aplica qué tipos aparecen | ✓ parcial |
| Editor de matriz bajo el concepto | Panel «Desglose» con fichas por tipo y columnas #, Clave, Descripción, Unidad, Cantidad, Rendimiento, Costo unitario, Total, Define rend. | estructura ✓, M1.3 |
| Catálogo con costo base en dos monedas y «Matrices donde se usa» | Columnas Clave, Descripción, Unidad, Costo nacional, Costo extranjero, Costo base, Costo final, Fecha, Familia; panel inferior de uso | estructura ✓, uso en M1.3 |
| Explorador de reportes en árbol con barra de íconos | Árbol de carpetas de formatos con casillas y barra de íconos | estructura ✓, M1.8 |
| Pestañas «Informe de auditoría / ejecución» y ubicación de la obra en la barra de estado | «Auditoría» y «Bitácora» abajo a la izquierda; nombre del archivo en la barra de estado | ✓ |

## 4. Proyectos

### 4.1 Inicio [M1.0 ✓]
```
┌ Inicio ─────────────────────────────────────────────────────────────────────┐
│ ▣ NEODAPUS · Presupuesto programable                                        │
│ Etapa M1.0: aplicación base…                                                │
│ COMENZAR                              │ ESTADO DEL DESARROLLO DE M1          │
│ [ Nueva obra…                     ]   │ [M1.0] Aplicación base               │
│ [ Abrir obra…                     ]   │ [M1.1] Obra y hoja de presupuesto    │
│ [ Abrir obra de demostración      ]   │ [M1.2] Catálogos de recursos         │
│ [ Restaurar respaldo…             ]   │ …                                    │
│ OBRAS RECIENTES                       │ [M1.9] Herramientas de productividad │
│ obra.neodapus · C:\Obras\…             │                                      │
└─────────────────────────────────────────────────────────────────────────────┘
```
Estados: sin recientes («Aún no hay obras recientes»); reciente que ya no
existe → deshabilitado con ayuda «El archivo ya no existe».

### 4.2 Obra nueva [M1.0 ✓]
Diálogo modal: Nombre* (foco inicial), Clave, Tipo de obra (Privada / Pública
federal (RLOPSRM) / Pública estatal), Ciudad, Estado. «Crear obra» sólo con
nombre. Enter crea, Esc cancela. La obra nueva no tiene archivo: el primer
Guardar pide la ubicación.

### 4.3 Abrir, guardar, guardar como, cerrar, duplicar [M1.0 ✓]
- Abrir: diálogo del sistema filtrado a `.neodapus`. Errores con causa: «no es
  una obra», «versión más reciente del programa», «valor decimal inválido en
  cantidad», «presupuesto inconsistente».
- Guardar (Ctrl+S); Guardar como (Ctrl+Mayús+S) también **duplica** la obra.
- Cerrar/abrir/nueva/salir con cambios → «Guardar / No guardar / Cancelar».
  Cerrar la ventana con cambios también pregunta.
- [M1.1] Buscar obras por nombre o cliente en una carpeta de trabajo.

### 4.4 Datos de la obra [M1.0 ✓ estructura completa]
```
┌ Datos de la obra ─────────────────────────────────────────────────── ✕ ┐
│ [Datos generales] │ Nombre*      [Obra de demostración…              ] │
│  Cliente          │ Clave        [DEMO-001     ]                        │
│  Concursante      │ Descripción  [                                    ] │
│  Responsables     │ Ubicación    [                                    ] │
│  Licitación       │ Ciudad [Irapuato     ]  Estado [Guanajuato     ]    │
│  Contrato         │ Tipo de obra [Privada ▾]                            │
│  Moneda e imptos. │ Fecha de costos [2026-12-01] Inicio [ ] Término [ ] │
│  Cálculo y redondeo│                                                    │
├───────────────────┴─────────────────────────────────────────────────────┤
│ Error: Fecha de inicio: use el formato AAAA-MM-DD.                       │
│ [Aceptar] [Cancelar]  Los cambios se aplican como una sola acción…       │
└──────────────────────────────────────────────────────────────────────────┘
```
| Sección | Campos |
|---------|--------|
| Datos generales | Nombre*, clave, descripción, ubicación, ciudad, estado, tipo de obra, fecha de costos, inicio, término |
| Cliente | Razón social, RFC, domicilio, ciudad, estado, CP, correo, teléfono, representante legal y cargo |
| Concursante | Lo anterior + **registro CMIC y REPSE** (verificado en OPUS 27) |
| Responsables | Tabla Función / Nombre / Cargo; agregar y quitar |
| Licitación | Procedimiento (no aplica, licitación pública, invitación a cuando menos tres, adjudicación directa), número, convocatoria, descripción, publicación, apertura |
| Contrato | Número, firma, inicio, término, % de anticipo (lo usará el financiamiento en M1.6) |
| Información financiera | Nombre y tasa del impuesto (IVA 16 %), indicador económico y tasa |
| Monedas (M1.2.2) | De la obra, nacional y extranjera: código, nombre, símbolo, abreviatura, fracción y factor; vista previa (§17) |
| Cálculo y redondeo | Decimales de cantidad, PU e importe (0–8), estrategia (comercial, bancario, truncar), etiquetas de niveles |
| [M1.1] Divisiones y logotipos | Dependencia → dirección → departamento para encabezados; logotipos de cliente y concursante |
| [M1.1] Campos personalizados | Ver §10.8 |

Validación al aceptar: fechas AAAA-MM-DD, números, término ≥ inicio, nombre
obligatorio, tipo de cambio > 0. Los errores se listan sin cerrar el diálogo.

### 4.5 Respaldar y restaurar [M1.0 ✓]
Respaldar copia (API de respaldo de SQLite) la última versión guardada a un
archivo con fecha y hora; avisa si hay cambios sin guardar. Restaurar pide el
respaldo y dónde guardar la obra restaurada, y la abre.
[M1.1 ✓] Respaldar varias obras a la vez, también en un solo .zip, y restaurar un .zip (Obras en carpeta).

## 5. Presupuesto

### 5.1 Hoja de presupuesto [M1.0 ✓ base; M1.1 completa]
Columnas (configurables con «Columnas»; la descripción no se oculta):

| Columna | Agrupador | Concepto | Editable | Alineación |
|---------|-----------|----------|----------|-----------|
| Clave | ✓ | ✓ | sí | izquierda, monoespaciada |
| Descripción | ✓ (negritas, fondo por nivel, triángulo de contraer) | ✓ (sangría por nivel) | sí | izquierda |
| Unidad | — | ✓ | sí | izquierda |
| Cantidad | — | ✓ | sí (≥ 0) | derecha |
| P. unitario | — | ✓ | sí si el origen es «Capturado»; con matriz se calcula | derecha |
| Importe | suma de hijos | cantidad × PU | no (se calcula) | derecha |
| % del total | ✓ | ✓ | no | derecha |
| Origen del PU (oculta por omisión) | — | Capturado / Matriz | no | — |
| [M1.1] Campos personalizados y calculados | | | según campo | |

Interacción:
- Clic selecciona; Ctrl+clic agrega o quita; Mayús+clic selecciona rango.
- Doble clic o F2 edita la celda; Enter en concepto edita la cantidad.
  En edición: Enter aplica, Esc cancela, Tab/Mayús+Tab pasa a la siguiente
  celda editable del renglón. Un valor inválido no se aplica: la celda se
  pinta en rojo y una ayuda explica el formato.
- ↑ ↓ Re Pág Av Pág Ctrl+Inicio Ctrl+Fin mueven el renglón activo (Mayús
  extiende); ← → contraen/expanden agrupadores.
- Insert inserta concepto (dentro del agrupador activo o después del concepto
  activo); Ctrl+G agrupador; Supr elimina la selección (un solo paso de
  deshacer); Alt+↑/↓ sube/baja; Alt+→ sangra dentro del agrupador anterior;
  Alt+← desangra.
- Ctrl+C copia como texto tabulado (Clave, Descripción, Unidad, Cantidad,
  P. unitario, Importe); Ctrl+V pega desde Excel (un renglón sin unidad,
  cantidad ni PU se toma como agrupador; renglones inválidos se informan).
- Filtro de la vista: muestra coincidencias y sus agrupadores como contexto
  (en gris).
- Menú contextual del renglón:
  ```
  Editar descripción          F2
  ─────────────────────────────
  Insertar concepto       Insert
  Insertar agrupador      Ctrl+G
  ─────────────────────────────
  Copiar                  Ctrl+C
  Pegar                   Ctrl+V
  Eliminar                  Supr
  ─────────────────────────────
  Mover ▸ Subir · Bajar · Sangrar · Desangrar
  Expandir todo / Contraer todo   (en agrupadores)
  ─────────────────────────────
  Asignar matriz…            [M1.3]
  Números generadores…       [M1.9]
  Desglose del precio unitario [M1.3]
  ─────────────────────────────
  Columnas…
  ```
- Estado vacío: «El presupuesto está vacío» + Insertar agrupador / Insertar
  concepto / Pegar desde Excel.
- Filtro sin resultados: «Ningún renglón coincide con el filtro».

Hecho en M1.1 (ver §16): arrastrar y soltar renglones, edición masiva,
numeración de claves, estilos por nivel, versiones del presupuesto, campos
personalizados y agrupadores con unidad y cantidad.

### 5.2 Desglose del concepto [M1.3]
Pestaña «Matriz» del panel contextual (ver §6.1) y ventana flotante con el
resumen del PU: costo directo por tipo de insumo, % de cada uno, rendimiento.

### 5.3 Relación concepto–matriz [M1.3]
Cada concepto puede tener su propia matriz o apuntar a una matriz del catálogo
(compartida). Al cambiar la matriz compartida se avisa cuántos conceptos la
usan. «Desasociar matriz» copia la matriz para el renglón.

## 6. Análisis de precios unitarios

### 6.1 Editor de matriz [M1.3]
```
┌ Matriz · 02-004 Zapata aislada de concreto f'c=250… ──────────── Unidad m3 ┐
│ Rendimiento [  1.000 ] m3/jornada   Cuadrilla [C-02 Albañilería ▾]          │
│ ┌Tipo┬Clave───┬Descripción──────────────────┬Unidad┬Cantidad┬Desp.%┬Costo──────┬Importe────┐ │
│ │MAT │MAT-001 │Cemento gris CPC 30R          │ton   │  0.3500│  3.00│  $3,950.00│     …     │ │
│ │MAT │MAT-002 │Arena de río cribada          │m3    │  0.5000│  5.00│    $420.00│     …     │ │
│ │AUX │AUX-002 │Concreto hecho en obra f'c=200│m3    │  1.0500│      │  (básico) │           │ │
│ │MO  │C-02    │Cuadrilla albañil + peón      │jor   │1/rend. │      │  (FSR)    │           │ │
│ │%MO │HER-001 │Herramienta menor             │%mo   │  3.00 %│      │           │           │ │
│ │EQ  │EQ-001  │Revolvedora de 1 saco         │hr    │  0.2500│      │(c. horario)│          │ │
│ └────┴────────┴──────────────────────────────┴──────┴────────┴──────┴───────────┴───────────┘ │
│ Subtotales: Materiales │ Mano de obra │ Herramienta │ Equipo │ Básicos   → Costo directo       │
│ [Insertar insumo F5] [Quitar] [Ir al recurso] [Usar básico] [Explosión]                        │
└─────────────────────────────────────────────────────────────────────────────────────────────────┘
```
(cifras ilustrativas del diseño; ninguna se calcula en M1.0)

- Columnas: Tipo, Clave, Descripción, Unidad, Cantidad (o 1/rendimiento),
  % desperdicio, Costo unitario, Importe; [opcional] Precio en moneda 2.
- Insertar insumo (F5): buscador de recursos con filtros por tipo y familia,
  vista previa del costo y multiselección.
- Básicos y matrices anidadas: un auxiliar se inserta como insumo y su costo
  sale de su propia matriz (profundidad ilimitada, sin ciclos).
- Recursos porcentuales: herramienta menor y equipo de seguridad como % de
  la mano de obra (RLOPSRM arts. 207 y 209).
- Validaciones: insumo sin costo, rendimiento cero, ciclo de básicos.

### 6.2 Explosión de insumos [M1.3]
Tabla: Tipo, Clave, Descripción, Unidad, Cantidad total, Costo, Importe, % del
CD; agrupada por tipo; filtro por partida; exportable. Doble clic → recurso.

### 6.3 Análisis gráfico y de rendimientos [M1.9]
Barras de composición del PU por tipo de insumo; comparación de rendimientos
entre conceptos semejantes.

## 7. Catálogos

> Lo que hay al terminar M1.2, en una vista. El detalle de cada parte está en §18 a §23, y las reglas en
> `DISEÑO_M1.2.md`. El plan original de esta sección, de M1.0, listaba columnas que no se construyeron porque son de otra
> etapa: desperdicio, salario real, valor de adquisición, vida económica, origen, destino y distancia (M1.3 a M1.5).

### 7.1 Vistas [M1.2 ✓]

En el explorador, dentro de **Insumos**:

| Vista | Para qué sirve | Detalle |
|---|---|---|
| Todos los recursos | Las ocho naturalezas en una lista, en grupos | §19.2 |
| Materiales, Mano de obra, Herramienta, Equipo, Auxiliares, Matrices, Fletes y Trabajos | Una lista por naturaleza | §19.1 |
| Familias y subfamilias | Dos niveles; se arrastran los recursos para cambiarlos | §19.5 |
| Duplicados posibles | Los que se parecen en su descripción | §22.2 |
| Fórmulas de costo | Una por naturaleza y moneda | §17 |
| Campos personalizados | Los de la hoja y los de los catálogos | §23.2 |
| Proveedores, Cotizaciones y Comparativo | De la cotización al precio | §20 |
| Biblioteca | Los archivos con recursos para otras obras | §21.1 |

### 7.2 La lista

Las columnas son las mismas en las nueve listas, con tres diferencias: Naturaleza solo sale en Todos; Compuesto no está en
Herramienta; Proveedor está en Todos, Materiales, Equipo y Trabajos.

| Columnas | Al empezar |
|---|---|
| Estado, Compuesto, Clave, Descripción, Unidad, Naturaleza, Familia y Subfamilia | A la vista |
| Costo nacional, Costo extranjero, Costo base, Costo final, Fecha del precio y Fecha | A la vista |
| Clave de usuario, Proveedor, Índices 1 a 6 y Documentos adjuntos | Ocultas |
| Una por cada campo personalizado de esa naturaleza | Oculta |
| Lo sustituye | Solo con el filtro Homologados |

Se eligen, se mueven y se ajustan, y así se guardan con la obra (§19.4). Se ordena por una o varias, se filtra por cualquiera
(§19.3) y se agrupa por naturaleza, familia, subfamilia, proveedor o un campo.

### 7.3 Lo que se puede hacer

| Qué | Dónde |
|---|---|
| Agregar, modificar, activar, desactivar, convertir y eliminar; editar en la celda | §18 y §19 |
| Copiar y pegar con Excel, con vista previa | §19.7. Desde M1.2.9 avisa de las claves que Excel pudo cambiar y rechaza sus errores (§24) |
| Buscar con F5 en la obra, en la biblioteca y en otras obras, y copiar | §21.2 y §21.3 |
| Actualizar desde la biblioteca y enviar a ella | §21.4 |
| Historial de precios y su nota | §20.5 |
| Homologar claves, revertir y depurar | §22.1 y §22.4 |
| Matrices donde se usa | §22.3. Sus usos reales llegan en M1.3 |
| Documentos y campos personalizados | §23 |

Insertar recursos en una matriz es de M1.3.

## 8. Mano de obra y maquinaria

### 8.1 Salario real (FSR/FASAR) [M1.4]
```
┌ Salario real · Categoría: Oficial albañil ─────────────────────────────────┐
│ PARÁMETROS DEL AÑO          │ DÍAS                  │ RESULTADO             │
│ UMA [      ] Sal. mín [    ]│ Calendario  365       │ Tp/Tl                 │
│ Clase de riesgo [V ▾]       │ Pagados (Tp) …        │ Ps (prestaciones)     │
│ Prima de riesgo [   %]      │ Laborados (Tl) …      │ Fsr = Ps·(Tp/Tl)+Tp/Tl│
│ INFONAVIT [5 %] SAR [2 %]   │ Domingos, festivos,   │ Salario real          │
│ CEAV (por tabla) …          │ vacaciones (12+), …   │ (RLOPSRM 190–191)     │
└──────────────────────────────────────────────────────────────────────────────┘
```
Hoja por categoría con: cuotas IMSS por rama (enfermedad y maternidad, IV,
guarderías, riesgo de trabajo), INFONAVIT, SAR, CEAV, días pagados y
laborados. Tablas anuales editables (salario mínimo, UMA). Cada renglón cita
su fundamento.

### 8.2 Cuadrillas [M1.4]
Tabla de cuadrillas; al seleccionar una: integrantes (categoría, cantidad,
salario real, importe) y costo por jornada.

### 8.3 Costo horario de equipo [M1.5]
Pestañas: Datos (valor, valor de rescate, vida económica, horas por año,
tasa de interés, seguro, mantenimiento) · Cargos fijos (depreciación,
inversión, seguros, mantenimiento) · Consumos (combustible, lubricantes,
llantas, piezas especiales) · Operación (operador: salario real / horas
efectivas) · Resumen (costo horario activo, en reserva, en espera; renta
diaria). Fundamento RLOPSRM arts. 194–206 y 210.

## 9. Sobrecostos [M1.6]

### 9.1 Pie de precios unitarios
Configuración de la cascada: CD → Indirectos → Financiamiento → Utilidad →
Cargos adicionales (RLOPSRM art. 185), con fórmulas personalizables (lista
ordenada de conceptos del pie, base y porcentaje). Vista previa con un PU de
ejemplo de la obra.

### 9.2 Costos indirectos
```
┌ Indirectos ──────────────────────────────────────────────────────────────┐
│ Rubro                                 │ Oficina central │ Oficina de campo│
│ I. Honorarios, sueldos y prestaciones │                 │                 │
│    Personal directivo …               │                 │                 │
│ II. Depreciación, mantenimiento…      │                 │                 │
│ … (rubros art. 211)                    │                 │                 │
│ Total                                 │                 │                 │
│ % sobre costo directo                 │                 │                 │
└──────────────────────────────────────────────────────────────────────────┘
```
Personal indirecto con meses y sueldo; totales y porcentaje.

### 9.3 Financiamiento
Programa de egresos (del programa de obra M1.7), anticipos (del contrato),
estimaciones mensuales, tasa (indicador + puntos); tabla mensual de saldo y
costo financiero; % resultante (art. 214).

### 9.4 Utilidad y cargos adicionales
Utilidad con ISR y PTU (art. 219); cargos adicionales que imponga la ley
(art. 220), aplicados después de la utilidad.

### 9.5 Resumen de sobrecostos
Factor de sobrecosto, precio de venta sin y con IVA, comparación con el costo
directo, y verificación de que la suma de importes de PU con sobrecosto
coincide con el total (tolerancia en centavos documentada).

## 10. Programación y productividad

### 10.1 Programación [M1.7]
- **Calendario**: días laborables por semana, festivos, interrupciones;
  fecha de inicio y término.
- **Programa de obra (Gantt)**: tabla a la izquierda (clave, descripción,
  duración, inicio, término, % avance programado) y barras a la derecha con
  escala por día/semana/mes; arrastrar barra para mover, extremo para cambiar
  duración; vínculos FC/CC/FF/CF con demora; ruta crítica resaltada; ocultar
  vínculos; reiniciar programación.
```
┌ Programa de obra ─────────────────────────────────────────────────────────────┐
│ Clave │ Descripción        │Dur.│ Inicio   │ Término  ║ ene  │ feb  │ mar     │
│ 01    │ PRELIMINARES       │  5 │11/01/2027│15/01/2027║█████ │      │         │
│ 02-001│ Excavación a mano  │  8 │18/01/2027│27/01/2027║  ████┼─▶    │         │
│ 02-004│ Zapata aislada     │ 10 │28/01/2027│10/02/2027║      │██████│         │
└───────────────────────────────────────────────────────────────────────────────┘
```
- **Programa de suministros**: materiales, mano de obra y equipo por periodo
  (distribución temporal según las barras).

### 10.2 Generadores y números generadores [M1.9]
Tabla por concepto: descripción, eje/tramo, operación (lineal, área, volumen,
piezas), largo, ancho, alto, piezas, parcial; total que alimenta la cantidad
del concepto (con opción de vincular o sólo copiar).

### 10.3 Medición sobre planos [M1.9]
Abrir DXF/PDF de plano, calibrar escala, medir longitudes, áreas y conteos, y
transferir a generadores.

### 10.4 Presupuesto en dos monedas [M1.9]
Recursos en moneda 2 con tipo de cambio de la obra; columnas de importe en
ambas monedas.

### 10.5 Actualización de precios y fechas [M1.9]
Actualizar costos de recursos desde otra obra, desde catálogo de referencia
o desde Excel; recorrer fechas del programa.

### 10.6 Matrices paramétricas [M1.9]
Elegir familia → ajustar parámetros (p. ej. resistencia, espesor) → generar
matriz → integrarla al presupuesto.

### 10.7 Importación y exportación [M1.9]
Excel/CSV con asistente de columnas; tabuladores públicos; exportación de
cualquier vista a Excel.

### 10.8 Campos personalizados y calculados [M1.1]
Por vista: agregar campos (texto, número, decimal, fecha, booleano, lista) y
columnas calculadas con fórmulas sobre otros campos; **importar desde otra
obra** (verificado en OPUS 27).

## 11. Informes [M1.8]
```
┌ Informes ──────────────────────────────────────────────────────────────────┐
│ EXPLORADOR          │ VISTA PREVIA (página carta/oficio, zoom)              │
│ Presupuesto         │ ┌──────────────────────────────┐                     │
│  · Catálogo de conc.│ │ [logo] Encabezado de la obra  │                     │
│  · Por partidas     │ │ Clave │ Descripción │ … │ Imp.│                     │
│ Análisis            │ │ …                              │                     │
│  · Matrices de PU   │ └──────────────────────────────┘                     │
│ …                   │ [PDF] [Excel] [Word] [Imprimir] [Encabezado…]        │
└─────────────────────────────────────────────────────────────────────────────┘
```
Reportes de sistema y de usuario; plantillas propias en Typst; encabezados y
pies de página asignables (con datos de la obra, divisiones, responsables y
logotipos); vista preliminar con configuración de página; salida a PDF,
Excel y **Word** (Word verificado en OPUS 27). Primeros tres formatos a
definir con Antonio.

## 12. Atajos de teclado

Vigentes en `main`. Los de los catálogos están en §18 y §19, y los de cotizaciones en §20; la lista completa del programa se abre con F1.

| Atajo | Acción |
|-------|--------|
| Ctrl+N / Ctrl+O | Nueva obra / Abrir |
| Ctrl+S / Ctrl+Mayús+S | Guardar / Guardar como |
| Ctrl+P | Datos de la obra |
| Ctrl+Z / Ctrl+Y o Ctrl+Mayús+Z | Deshacer / Rehacer |
| Ctrl+F | Búsqueda global |
| F5 | En un catálogo, el buscador de recursos (§21.2). En las demás vistas, la búsqueda global |
| Insert o Ctrl+Enter | Insertar concepto |
| Ctrl+G o Ctrl+Mayús+Insert | Insertar agrupador |
| Supr | Eliminar selección |
| F2 / Enter | Editar descripción / editar cantidad |
| Tab / Mayús+Tab | Siguiente / anterior celda en edición |
| Esc | Cancelar edición / quitar selección |
| ↑ ↓ Re Pág Av Pág Ctrl+Inicio Ctrl+Fin | Navegar renglones (Mayús extiende) |
| ← → | Contraer / expandir agrupador |
| Alt+↑ / Alt+↓ | Subir / bajar |
| Alt+→ / Alt+← | Sangrar / desangrar |
| Ctrl+C / Ctrl+X / Ctrl+V | Copiar / cortar / pegar renglones (formato Excel; otro formato abre el asistente) |
| Ctrl+H | Buscar y reemplazar |
| Ctrl+Mayús+J | Agrupar la selección |
| Ctrl+Mayús+F2 | Desglosar en pestaña nueva |
| Ctrl+A | Seleccionar todo lo visible |
| F7 / F8 | Explorador / panel contextual |
| Ctrl+F1 | Contraer la cinta |
| F1 | Abrir o cerrar la lista de atajos (también se cierra con Esc) |
| Previstos | F9 recalcular (M1.3) · Ctrl+E generadores (M1.9) |

## 13. Estados vacíos, errores y mensajes

| Situación | Comportamiento |
|-----------|----------------|
| Sin obra | Inicio; botones que requieren obra deshabilitados; explorador ofrece Nueva/Abrir |
| Presupuesto vacío | Estado vacío con acciones (§5.1) |
| Catálogo vacío | Mensaje con la etapa de captura |
| Filtro sin resultados | Mensaje en la vista |
| Valor inválido en celda | Celda roja + ayuda con formato; no se aplica |
| Error de dominio (p. ej. sangrar el primer renglón) | Mensaje informativo en barra de estado y bitácora; sin cambios |
| Error de archivo | Mensaje con causa; la obra abierta no se pierde |
| Cambios sin guardar | Confirmación Guardar / No guardar / Cancelar |
| Obra de demostración | Nombre en ámbar, insignia en barra de estado y aviso en catálogos |
| Vista pendiente | Título + insignia de etapa + «no calcula ni guarda datos» + propósito |

## 14. Identidad visual (provisional)

| Elemento | Claro | Oscuro | Uso |
|----------|-------|--------|-----|
| Barra superior (grafito) | #23272E | #16191D | marca, obra, acceso rápido |
| Fondo de ventana | #E9ECF0 | #1C1F24 | paneles |
| Superficie | #FFFFFF | #202429 | tablas y editores |
| Texto / secundario | #1F2328 / #5B6470 | #E3E6EA / #9AA3AE | — |
| Azul de ingeniería | #1F5FA8 | #5B9BE3 | foco, selección, íconos |
| Violeta (marca) | #6A4C9C | #A38BD6 | pestaña activa, etapa pendiente, clave de capítulo |
| Correcto / advertencia / error | #2E7D4F / #9A6200 / #B3261E | #5CB880 / #E0A83E / #EF6B62 | sólo estados |
| Renglones de agrupador | 3 tonos por nivel | 3 tonos | jerarquía |

Íconos: juego propio vectorial de trazo uniforme (`icons.rs`), dibujado en
código; no se usan fuentes de símbolos ni recursos de terceros. El logo y el
juego de íconos definitivo se diseñarán con Antonio.

## 15. Integración futura con M2

La cinta reservará una pestaña «Control» (estimaciones, avances, Kanban,
indicadores) que sólo aparece cuando el módulo M2 esté presente; la hoja de
presupuesto mostrará la versión de contrato congelada como base de M2. M1 no
cambia para ello.

## 16. Lo que agregó M1.1 (19/12/2026)

- **Hoja:** asa de arrastre en la columna Tipo (soltar arriba, abajo o en la
  mitad de un agrupador para meterlo), Cortar/Pegar, Agrupar, Edición masiva
  por porcentaje, Buscar y reemplazar, Numerar claves, filtros por columna
  (menú del encabezado o cinta «Filtrar · Por columna»; chips con «Quitar
  filtros»), estilos por nivel en los agrupadores.
- **Columnas y estilos** (cinta «Hoja · Columnas»): orden con flechas,
  visibilidad, ancho en puntos; el ancho también se guarda al arrastrar el
  borde del encabezado.
- **Campos personalizados** (vista propia): texto, número o calculado con
  fórmula; importar campos de otra obra.
- **Versiones del presupuesto** (vista propia): guardar de concurso, contrato
  o actualización; congelar, renombrar, comparar, restaurar y eliminar.
- **Desglose en pestaña** del concepto activo.
- **Obras en carpeta** (Inicio y Herramientas): búsqueda en carpeta y
  subcarpetas con filtro, abrir y respaldar varias obras.
- **Datos de la obra:** divisiones del cliente y logotipos del cliente y del
  concursante.

Capturas 24 a 38 en `docs/capturas`.

### 16.1 Cierre del plan de M1.1 (21/12/2026)

- **Datos de la obra:** «Importar parámetros…» de otra obra; «Abrir campos
  personalizados»; en Cálculos, «Permitir capturar unidad y cantidad en los
  agrupadores» (PU del agrupador = suma de sus hijos; importe = cantidad × PU).
  La cantidad vacía es «sin capturar» y cuenta como 1; «0.000» es cero
  capturado y da importe cero; borrar la celda la regresa a sin capturar. La
  ayuda de la celda dice en qué estado está.
- **Proyecto › Eliminar:** envía una obra cerrada a la papelera, con
  confirmación. La obra abierta, un archivo que no es obra o uno que no abre
  se rechazan antes de preguntar.
- **Obras en carpeta:** «En un solo .zip» y «Restaurar un respaldo .zip…».
  La restauración revisa todo el .zip, lo prueba en una carpeta temporal y
  solo al final deja las obras en el destino; si algo falla, el destino no
  cambia.

## 17. Lo que agregó M1.2.2 (23/12/2026)

- **Parámetros del proyecto › Configuración › Monedas:** reemplaza el campo «Tipo de cambio» (DP‑18).
  Cada moneda lleva código, nombre, símbolo, abreviatura, fracción y factor. El
  de una moneda igual a la de la obra es 1 y no se edita. Al cambiar un código se
  proponen los demás textos (pesos, dólares, euros) y se vacía el factor, porque
  valía para otro par. Debajo se lee al derecho («1 USD = 16 MXN») y, si algo
  cambió, el costo base de tres recursos antes y después. Si el cambio dejaría
  importes en otra moneda sin convertirlos, los enumera y pide marcar una casilla;
  la marca se borra si algo cambia. Con cotizaciones en esa moneda o una versión
  congelada, dice por qué no se puede (D-070).
- **Al abrir una obra de M1.1 sin moneda:** diálogo obligatorio «Moneda de la obra»
  antes de actualizarla. MXN sugerida, USD, EUR u otra; dice a cuántos importes se
  aplica y avisa si hay versiones congeladas. «Confirmar MXN» lleva el código en el
  botón y no responde a Enter; Esc o «Cancelar» dejan el archivo como estaba (D-072).
- **Insumos › Fórmulas de costo:** tabla por naturaleza y moneda; al elegir una
  celda se abre el editor con validación en vivo, a cuántos recursos llega y una
  prueba paso por paso con datos que se pueden cambiar sin tocar la ficha. Enter
  guarda; una fórmula inválida se queda en edición.
- **Catálogos:** costo nacional y extranjero en su moneda, costo base y final en
  la de la obra. Sin moneda extranjera, su columna no aparece. Un recurso cuya
  fórmula falla dice «Error», con el motivo al pasar el ratón y en Validación.
- **Todos los insumos y Explosión:** su columna de costo es el costo final.

Capturas 40 a 44 en `docs/capturas`.

## 18. Lo que agregó M1.2.3 (24/12/2026)

- **Ficha del recurso:** una ventana con General, Precio, Fórmulas e índices, Datos del
  tipo y Datos adicionales; Campos y Documentos se encendieron en M1.2.8 (§23). El motivo de
  un rechazo va debajo de su dato y su pestaña se marca en rojo. En un alta no se reclama
  lo que falta hasta pulsar Aceptar; una clave repetida sí se dice de inmediato, con un
  botón para ir al recurso que la tiene. Enter acepta, Ctrl+Enter acepta y abre otra, Esc
  cancela y, si hay algo escrito, pregunta.
- **Precio:** costos, fecha del precio, proveedor, el cálculo paso a paso y todos los
  registros del historial, del más reciente al más antiguo. Si se borra el costo donde no es obligatorio, avisa que el
  precio se quitará y que queda en el historial.
- **Dos fechas (D-078):** «Fecha» en General es la del recurso; «Fecha del precio» en
  Precio va con el costo. En el catálogo son dos columnas.
- **Herramienta (D-081):** con una unidad que no es porcentual, la ficha dice que lleva
  costo propio.
- **Celdas del catálogo:** F2 edita la descripción; Tab y Mayús+Tab pasan a la celda
  siguiente o anterior del renglón; Enter acepta; Esc cancela. Un valor rechazado se queda
  en la celda, con el motivo.
- **Selección:** clic, Ctrl+clic, Mayús+clic, flechas, Ctrl+A. Doble clic abre la ficha.
- **Columna «Est.»:** punto lleno = activo, hueco = inactivo; un triángulo avisa de clave
  repetida heredada, datos por corregir o fórmula con error. Filtro de estado junto al de
  texto.
- **Eliminar (Supr):** una sola confirmación con lo que pasa con cada recurso; el botón
  dice cuántos elimina y cuántos desactiva.
- **Todos los insumos:** Insert pregunta la naturaleza; mismas acciones, sin edición en
  celda.

| Acción | Atajo |
|---|---|
| Agregar recurso | Insert |
| Ficha | Mayús+F2 o doble clic |
| Editar en celda | F2 |
| Activar o desactivar | Ctrl+Mayús+D |
| Eliminar o desactivar | Supr |

Con los hallazgos de las auditorías (24/12/2026, bitácora D-102 a D-112):

- Supr, Ctrl+Mayús+D, F2 y la ficha solo alcanzan recursos que están a la vista. Los
  seleccionados que oculta el filtro o un grupo contraído se dejan fuera, con un aviso.
- Ctrl+S acepta primero la celda abierta. Si su valor no es válido, no guarda.
- La cinta mide lo mismo en todas las vistas, para que el Explorador no se mueva al
  abrir una: el doble clic abre la misma vista que un clic.
- Vista › Columnas estuvo apagado en los catálogos hasta M1.2.4 (§19).
- Cerrar con una nota, una fórmula general o los Parámetros sin aplicar pregunta si se
  aplican, se descartan o se cancela el cierre. Mientras tanto la barra de estado dice
  «Cambios sin aplicar».
- El contenido del panel inferior se desplaza dentro de su alto; sus pestañas se ven a
  1366 × 768 y con el panel al mínimo. El panel conserva su alto al cambiar de pestaña.
- Las preguntas al cerrar atienden sus botones medio segundo después de abrirse, para que un
  doble clic no conteste dos. Esc funciona desde el principio.

Capturas 46 a 59 en `docs/capturas`.

## 19. Lo que agregó M1.2.4 (cerrada el 25/12/2026)

Los ocho catálogos, «Todos los recursos» y la parte derecha de «Familias y subfamilias» son la
misma lista, con las mismas acciones. Los defectos vistos al tomar estas pantallas están en
`ENTREGA_M1.2.4.md`, §8.

### 19.1 La lista

![Catálogo de materiales](capturas/05_catalogo_materiales.png)

- **Barra:** buscar en todas las columnas o en una, en cualquier lugar o al inicio; naturaleza (en
  «Todos»), familia, subfamilia y estado; «Por columna…»; y el área «Agrupar». El contador dice
  cuántos se ven de cuántos.
- **Ordenar:** clic en el encabezado; Mayús+clic agrega otra columna al orden.
- **Columna C:** «+» compuesto; «H» costo horario, en equipo. **Est.:** punto lleno activo, hueco inactivo.
- **«por analizar»:** compuesto o costo horario sin precio. **«—»:** sin costo capturado.
- **F2** edita la última columna en la que se hizo clic, también en «Todos».

El menú de un recurso y el de un título tienen las mismas acciones que la cinta:

![Menú de un recurso](capturas/76_menu_de_un_recurso.png)
![Menú de un título](capturas/77_menu_de_un_titulo.png)

### 19.2 «Todos los recursos» y grupos

«Todos» se abre agrupado por naturaleza. Se arrastra el título de Familia, Subfamilia o Naturaleza al
área «Agrupar», o se elige con «Elegir…». Los grupos se combinan, se reordenan arrastrando, se
contraen y se quitan con su botón.

![Todos los recursos](capturas/05b_todos_los_insumos.png)
![Materiales por familia](capturas/67_agrupar_por_familia.png)
![Dos grupos, a 1366 × 768](capturas/60_todos_en_dos_grupos_1366x768.png)

### 19.3 Filtros por columna

Varias condiciones, que se cumplen todas (Y) o al menos una (O). Un valor mal escrito no se aplica y dice
por qué. «Quitar filtros» aparece en la barra mientras haya uno.

«Distinto de» y «no contiene» enseñan también los recursos que no tienen el dato. «Está vacío» es sin
capturar: un costo en cero no lo es.

![Filtro por columna](capturas/65_filtro_por_columna.png)
![Un valor mal escrito](capturas/66_filtro_mal_escrito.png)

### 19.4 Columnas

Cinta › Columnas: mostrar, ocultar, orden, ancho, ajustar al contenido y restablecer. También se arrastra
un título a otro lugar, o su borde para el ancho. Se guardan con la obra y se deshacen. La clave y la
descripción siempre se ven. Clave de usuario e índices 1 a 6 empiezan ocultos.

![Columnas](capturas/61_columnas_de_un_catalogo.png)

### 19.5 Familias y subfamilias

El árbol a la izquierda, con el número de recursos de cada rama; sus recursos, a la derecha. Un recurso
se arrastra a una rama para cambiarlo.

![Familias y subfamilias](capturas/62_familias_y_subfamilias.png)
![Agregar una subfamilia](capturas/68_familias_agregar.png)

Eliminar dice cuántos recursos tiene y pregunta a dónde pasan. Ninguno se elimina.

![Eliminar una familia](capturas/69_familias_eliminar_con_destino.png)

Ctrl+Mayús+F cambia la familia de los seleccionados y dice cuántos son. Sin familias en la obra, la ficha
dice cómo agregar la primera.

![Cambiar la familia de varios](capturas/70_cambiar_familia_a_varios.png)
![Ficha sin familias](capturas/79_ficha_sin_familias.png)

### 19.6 Buscador de recursos

Cinta › En catálogos, o el menú de un recurso. Alt+1 a Alt+4 cambian el campo, Intro busca, las flechas
mueven, Espacio marca y otro Intro lleva a los marcados en su catálogo. Esc cierra. Desde M1.2.6 se
abre también con F5 y busca en otras fuentes (§21.2).

![Buscador](capturas/63_buscador_de_recursos.png)

### 19.7 Copiar y pegar con Excel

Copiar toma los seleccionados con las columnas que se ven. «Copiar con encabezados» escribe la moneda de
cada costo: «Costo nacional MXN».

Pegar enseña primero qué va a pasar con cada renglón: **a qué recurso va**, qué dato cambia y cómo queda
(antes → después), o en rojo por qué se rechaza. Arriba de cada columna se corrige qué dato es. Una familia
que no existe solo se agrega si se marca la casilla.

![Vista previa](capturas/64_pegar_desde_excel.png)

En «Todos», un renglón sin naturaleza no entra hasta elegirla:

![Falta la naturaleza](capturas/74_pegar_en_todos_sin_naturaleza.png)

**Sin columna de clave,** el bloque empieza en la celda elegida y sigue el orden de las columnas. Con un
recurso elegido va hacia abajo; con varios, solo a esos. Un renglón vacío conserva su lugar:

![Pegar sin clave](capturas/75_pegar_sin_clave.png)

**Cuando hay duda, pregunta** y «Pegar» queda apagado hasta contestar: si el primer renglón es encabezado, o
si el bloque empieza en la clave o en la celda elegida.

![Se pregunta](capturas/81_pegar_se_pregunta.png)

**Una moneda que no es de la obra no entra,** ni eligiendo la columna a mano. Se dice el motivo:

![Otra moneda](capturas/82_pegar_otra_moneda.png)

**Si el encabezado no dice la moneda,** como «Costo» o «Precio», pregunta cuál es y no pega hasta elegirla:

![Falta la moneda](capturas/84_pegar_costo_sin_moneda.png)

**Sin encabezado, un número no dice qué es.** Pregunta por cada columna: uno de los dos costos, o no se usa:

![Números sin encabezado](capturas/85_pegar_sin_encabezado.png)

Una sola columna de importes en la celda elegida entra sin preguntar. Si algo de lo pegado es una clave de la
obra, pregunta si la primera columna es la clave.

**Sin clave, un total, un grupo o una nota** entre los datos ocuparía el lugar de un recurso. Cada uno se
contesta aparte: se salta o es un dato.

![Total y grupo](capturas/87_pegar_total_y_grupo.png)

**Con títulos arriba,** se enseñan y no se pegan. Si alguno nombra otra moneda, pregunta antes de seguir:

![Títulos arriba](capturas/86_pegar_titulo_con_moneda.png)

Si un renglón pasa de una unidad normal a una porcentual, se avisa que se le quita el costo:

![Se quita el costo](capturas/83_pegar_unidad_porcentual.png)

Las fechas se enseñan con el mes en letra, porque 12/01/2026 se lee como día/mes/año. Al terminar, Mensajes
dice cuántos entraron y qué renglones no, con el motivo. Un Ctrl+Z regresa todo.

![Mensajes del pegado](capturas/78_mensajes_del_pegado.png)

Para **copiar un recurso** dentro de su lista, se arrastra sobre otro renglón: la copia recibe la clave que sigue.

### 19.8 Unidad

En un alta con la unidad vacía, un botón sugiere la habitual: jor, (%)mo o hr. En la celda, cambiar entre
una unidad normal y una porcentual no toca el costo: ofrece abrir la ficha con la unidad ya escrita.

![Unidad sugerida](capturas/73_ficha_unidad_sugerida.png)
![Aviso en la celda](capturas/71_unidad_porcentual_aviso.png)
![La ficha, con la unidad escrita](capturas/72_ficha_unidad_ya_escrita.png)

### 19.9 Lo escrito sin aplicar

Pasar a otro renglón o a otra fórmula con algo escrito pregunta: aplicar, descartar o seguir escribiendo.

![Cambios sin aplicar](capturas/80_nota_al_pasar_a_otro_renglon.png)

### 19.10 Atajos nuevos

| Acción | Atajo |
|---|---|
| Copiar / copiar con encabezados | Ctrl+C / cinta |
| Pegar recursos, con vista previa | Ctrl+V |
| Cambiar la familia de los seleccionados | Ctrl+Mayús+F |
| Editar la última columna en la que se hizo clic | F2 |
| Ordenar por varias columnas | Mayús+clic en el encabezado |

Capturas 60 a 80 en `docs/capturas`.

## 20. Lo que agregó M1.2.5 (cerrada el 25/12/2026)

Proveedores, cotizaciones y comparativo están en Insumos, en el explorador, y en el grupo Compras de la
cinta. Todos los datos de las capturas son ficticios.

### 20.1 Proveedores

Una lista con su ficha: nombre, RFC, ciudad y contacto. Dice cuántas cotizaciones tiene cada uno, la última y
en cuántos recursos está asignado. No hay dos con el mismo nombre. Uno en uso se desactiva; uno libre se elimina.
Las cotizaciones de uno inactivo se conservan y se ven con su letrero en Cotizaciones, en el comparativo y en el historial.
Desde la ficha de un recurso también se agrega.

![Proveedores](capturas/88_proveedores.png)

### 20.2 Cotizaciones

Arriba las cotizaciones y abajo los renglones de la elegida. Cada una lleva proveedor, fecha, vigencia, folio,
moneda y si sus precios incluyen IVA. El IVA empieza sin marcar: hay que decirlo.

En los renglones se escribe el precio como viene en la cotización. Si se vende por caja, rollo o tramo, se dice
cuánto trae: «1 caja trae 100 m». A la derecha se ve en cuánto queda, sin IVA y por la unidad del recurso.

![Renglones de una cotización](capturas/89_renglones_de_una_cotizacion.png)

Lo que falta se dice en el renglón, y así no se compara ni se aplica. Una tasa como 0.16 se pregunta. Lo ya
aplicado se ve, pero no se cambia: se anula la cotización y se captura otra a partir de una copia.

![Cotizaciones a 1366 × 768](capturas/96_cotizaciones_1366x768.png)

### 20.3 Aplicar precios

Antes de tocar el catálogo se ve, por recurso, el precio de hoy y el que queda. Si el recurso ya tiene costo en
la otra moneda, pregunta si esa parte se queda o se quita. Pide aceptar aparte lo dudoso: una cotización vencida,
una más vieja que el precio de hoy, una que tiene otra más nueva o del mismo día del mismo proveedor, un precio en
cero, uno de un proveedor inactivo, uno diez veces mayor o menor, también si cambia de moneda, o uno con el que la fórmula del recurso da error.

![Vista previa al aplicar](capturas/90_aplicar_precios_vista_previa.png)

Cada aviso se lee completo, en los renglones que ocupe. En una pantalla chica ceden las demás columnas.

![El aviso completo a 1366 × 768](capturas/98_aviso_completo_1366x768.png)

Entran todos los precios o ninguno. Un Ctrl+Z los regresa.

### 20.4 Comparativo

Un renglón por recurso y una columna por proveedor, sin IVA y en la misma unidad. El precio más bajo va en verde y
un empate se dice; dos precios que se ven iguales empatan. Abajo está de dónde sale cada precio. Se elige y luego se aplica con la misma vista previa.

Si la cotización más nueva de un proveedor venció o está incompleta, la anterior se ve con un aviso. Si hay dos del
mismo proveedor y del mismo día, se marcan las dos. «Elegir los más bajos» no toma esos precios: se eligen a mano. Si
uno que ya había elegido el botón recibe después un aviso, al apretarlo otra vez lo suelta; lo elegido a mano se queda.

![Dos del mismo día](capturas/97_comparativo_con_aviso.png)

![Comparativo](capturas/91_comparativo_de_cotizaciones.png)

La cotización de un proveedor inactivo se ve, con «Inactivo:» en su columna, pero no cuenta ni la toma «Elegir los más
bajos». Con un clic en su precio, o con «Incluir…» abajo, el programa dice de qué proveedor es y pregunta. Al aceptar,
esa cotización cuenta en este comparativo y se puede elegir; el proveedor se sigue viendo inactivo. «No incluir» la deja
fuera otra vez. No se guarda con la obra: en otro comparativo, o al ver todos los cotizados, se pregunta de nuevo. Al
aplicarla se avisa otra vez.

![Incluir una cotización de un proveedor inactivo](capturas/99_incluir_proveedor_inactivo.png)

![Incluida, con el proveedor inactivo a la vista](capturas/100_proveedor_inactivo_incluido.png)

### 20.5 Historial

La pestaña Precios del panel enseña el historial del recurso elegido, y «Ver» abre un registro completo: tipo de
cambio, fórmulas, índices y redondeo de ese día, y la cuenta repetida con ellos. Solo la nota se puede cambiar.

![Un registro del historial](capturas/92_historial_un_registro.png)

La pestaña Cotizaciones enseña lo que se ha cotizado de ese recurso y permite aplicarlo desde ahí.

![Cotizaciones de un recurso](capturas/93_cotizaciones_en_el_panel.png)

### 20.6 En las listas

En Todos, Materiales, Equipo y Trabajos se filtra y se agrupa por proveedor. Su columna empieza oculta; se
enseña desde Columnas.

![Agrupado por proveedor](capturas/94_lista_agrupada_por_proveedor.png)

En «Precio reciente…» se escribe de cuántos días. Quedan los recursos con un precio más viejo, y los que no
tienen precio salen aparte.

![Sin precio reciente](capturas/95_sin_precio_reciente.png)

### 20.7 Atajos nuevos

| Acción | Atajo |
|---|---|
| Pasar al dato siguiente de un renglón | Tab |
| Pasar al precio del renglón de abajo | Intro |
| Aceptar una ventana de cotizaciones | Ctrl+Intro |
| Cerrar una lista abierta sin cerrar la ventana | Esc |

## 21. Lo que agregó M1.2.6 (cerrada el 26/12/2026)

### 21.1 Bibliotecas

Insumos › Biblioteca enseña las registradas, cuál es la activa, cuántos recursos tiene cada una y dónde está su archivo.
Desde ahí se crea, se registra o se abre para editar. Al editarla, la barra de título dice «Biblioteca» y su nombre, y el
explorador deja solo los insumos: no tiene hoja de presupuesto.

![Editar una biblioteca](capturas/prueba-de-uso/u224_biblioteca_datos.png)

Si se registra una copia de otra ya registrada, se ven los dos archivos con su ruta, su fecha y sus recursos. No cambia
nada hasta elegir.

![Dos archivos de la misma biblioteca](capturas/prueba-de-uso/u225_biblioteca_copia_del_explorador.png)

### 21.2 F5

En un catálogo, F5 abre el buscador. Arriba se elige dónde buscar: la biblioteca activa, otras obras y la abierta. La
columna «Fuente» dice de dónde es cada resultado. Con el foco en un campo de texto o en una ventana, F5 no hace nada
nuevo; en las demás vistas sigue siendo la búsqueda global.

![F5 en varias fuentes](capturas/prueba-de-uso/u233_buscar_en_varias_fuentes.png)

Un archivo que no se puede leer dice su motivo y los demás siguen saliendo. Si las fuentes tienen monedas distintas, o
alguna no dice la suya, se aclara que los costos se filtran por su número, sin convertir.

![Obra sin moneda y archivo dañado](capturas/prueba-de-uso/u245_obra_sin_moneda_y_archivo_danado.png)

El botón «Catálogo» de la caja de alta abre lo mismo. Al cancelar, la caja sigue con lo escrito.

![Botón «Catálogo»](capturas/prueba-de-uso/u241_boton_catalogo_en_el_alta.png)

### 21.3 Vista previa de la copia

Un renglón por recurso, con lo que va a pasar. Con uno elegido se ve el detalle: el proveedor de origen y el que se elige
aquí, la familia que se crearía y los avisos.

![Vista previa](capturas/prueba-de-uso/u235_vista_previa_de_la_copia.png)

Si la clave ya existe se comparan los dos, y se elige entre conservar el que está o actualizar solo su precio. Cuando el
otro archivo no trae una parte del costo que aquí sí hay, se pregunta qué pasa con ella, sin nada elegido:

![Falta una parte del costo](capturas/prueba-de-uso/u252_precio_sin_la_otra_moneda.png)

### 21.4 Comparar, actualizar y enviar

«Actualizar desde ella» y «Enviar a ella» usan la misma ventana: arriba los recursos, abajo sus datos distintos, con una
columna para la obra y otra para la biblioteca. Nada viene marcado. El botón dice cuántos cambian y dónde.

![Comparar con la biblioteca](capturas/prueba-de-uso/u254_comparar_con_la_biblioteca.png)

Lo que no se puede pasar sale apagado y con su motivo. Con otra unidad el precio se conserva, «Marcar todo» no cambia la
unidad y junto a ella se dice en qué quedaría el precio si se marca a mano:

![Otra unidad](capturas/prueba-de-uso/u266_con_otra_unidad_no_pasa_el_precio.png)

La pregunta por un importe va justo debajo del precio, y la lista dice en qué recursos falta contestarla y de cuánto. A
960 × 600 se ve sin bajar:

![La pregunta a 960 × 600](capturas/prueba-de-uso/u267_la_pregunta_se_ve_a_960x600.png)

### 21.5 Atajos nuevos

| Acción | Atajo |
|---|---|
| Buscar recursos en la biblioteca y otras obras, desde un catálogo | F5 |
| Marcar un resultado, o todos | Espacio, Ctrl+A |
| Copiar lo marcado | Intro, doble clic o arrastrarlo al catálogo |
| Cerrar sin cambiar nada | Esc |

## 22. Lo que agregó M1.2.7 (cerrada el 27/12/2026)

### 22.1 Homologar claves

Está en el menú del catálogo, grupo Herramientas, y con clic derecho en la lista. Es una ventana en dos pasos, como en
OPUS. Primero se marcan los recursos que son el mismo, de cualquier catálogo, con un filtro en cada columna.

![Marcar los que son el mismo](capturas/prueba-de-uso/u279_homologar_marcando_en_la_lista.png)

Si ya había dos o más seleccionados en la lista, se abre en el segundo paso. Ahí se elige cuál se conserva. Se propone
el del precio más reciente que se pueda comprobar. Si hay empate o ninguno se puede comprobar, no se propone y se dice
por qué; si hay otro posterior que no se tomó en cuenta, también se dice.

Cada renglón avisa lo suyo sin tener que elegirlo: un costo que quedaría en cero, la medida, el color o la marca
distinta, las cotizaciones que dejan de contar y la fecha sin comprobar. El resumen junto a «Terminar» los cuenta. Si la
descripción no cabe, se enseña desde lo distinto.

![Avisos en cada renglón](capturas/prueba-de-uso/u293_avisos_en_cada_renglon.png)

Con uno elegido se comparan los dos: precio completo, costo final y fecha. Los de otra naturaleza u otra unidad quedan
fuera, con su motivo. Si se perdería una parte del precio, se acepta en ese recurso con su casilla. El que no se acepta
queda fuera y los demás sí se homologan.

![Falta una parte del precio](capturas/prueba-de-uso/u280_homologar_falta_una_parte_del_precio.png)

A 960 × 600 la casilla queda a la vista, arriba de la comparación:

![Homologar a 960 × 600](capturas/prueba-de-uso/u285_homologar_a_960x600.png)

Los sustituidos salen solo con el filtro «Homologados», que agrega la columna «Lo sustituye». Su ficha se consulta y no
se cambia. Desde ahí, o con clic derecho, se revierte; la ventana enseña antes todo lo que regresa.

![Ficha de un homologado](capturas/prueba-de-uso/u271_ficha_de_un_homologado.png)

### 22.2 Duplicados posibles

Es una pestaña, para seguir trabajando mientras busca. Cada grupo dice por qué se juntó y resalta en qué son distintos.
El parecido va de 70 a 100 % y siempre abre en 80. Esc detiene la búsqueda y no deja nada a medias. «Homologar…» lleva
el grupo a la ventana anterior, sin ninguno marcado.

![Duplicados posibles](capturas/prueba-de-uso/u273_duplicados_posibles.png)

Los que coinciden y tienen otra unidad van aparte, con el motivo, y no se pueden homologar.

![Con otra unidad](capturas/prueba-de-uso/u275_duplicados_con_otra_unidad.png)

### 22.3 Matrices donde se usa

El panel va debajo de la lista. Dice el lugar, si es compuesto, clave, tipo, descripción, unidad, cantidad, rendimiento,
total y si es de la obra o de una versión. «Subir» lleva a la matriz elegida y «Bajar» regresa. La captura usa usos
inventados, que solo existen en las pruebas:

![Con usos inventados](capturas/prueba-de-uso/u287_donde_se_usa_con_usos.png)

Sin usos lo dice, y lista el historial, las cotizaciones, los documentos y la liga que haya:

![Sin usos](capturas/prueba-de-uso/u286_donde_se_usa_sin_usos.png)

La lista y los usos se reparten el espacio y se recorren por separado. En una pantalla de 1366 × 768, con el panel de abajo
abierto, se ven los dos; en la ventana más chica, de 960 × 600, no caben juntos y se recorren con la rueda o la barra:

![A 1366 × 768](capturas/prueba-de-uso/u297_donde_se_usa_a_1366x768.png)

### 22.4 Depurar catálogo

Se abre desde Herramientas y desde Validación. Tiene dos listas: los que se pueden eliminar y los que solo se pueden
desactivar, con su motivo. Las dos empiezan sin nada marcado.

![Depurar](capturas/prueba-de-uso/u289_depurar_empieza_vacio.png)

Antes de quitar algo dice cuáles son y pide confirmar que ya se revisaron. Todo junto se deshace con un Ctrl+Z.

![Confirmar](capturas/prueba-de-uso/u290_depurar_confirmar.png)

### 22.5 Teclas

| Acción | Tecla |
|---|---|
| Marcar el recurso donde está la barra, en Homologar y en Depurar | Espacio |
| Detener la búsqueda de duplicados | Esc |
| Cerrar cualquiera de estas ventanas sin cambiar nada | Esc |

## 23. Lo que agregó M1.2.8 (cerrada el 29/12/2026)

### 23.1 Documentos

La misma lista está en tres lugares: la pestaña «Documentos» de la ficha, el panel de abajo del catálogo y su propia
ventana, que se abre con doble clic en la columna «Documentos adjuntos». Proveedores y cotizaciones tienen su botón.

![Los documentos de un recurso](capturas/prueba-de-uso/u303_descripcion_de_un_documento.png)

Se agregan uno o varios. El que no se admite dice su motivo y no detiene a los demás. La columna empieza oculta, cuenta los
documentos de cada recurso y se puede filtrar.

![La columna de documentos](capturas/prueba-de-uso/u308_documentos_en_la_ficha.png)

Con doble clic se abre una copia de solo lectura. Si el equipo no tiene con qué abrirlo, se dice y se ofrece guardar una
copia. Guardar una copia nunca reemplaza un archivo sin preguntar.

Al quitar el documento de una cotización ya aplicada se nombran los recursos que tomaron su precio de ella. El precio no
cambia.

### 23.2 Campos personalizados de los catálogos

Están en la vista «Campos personalizados», parte «De los catálogos». Se dice para qué recursos es, su tipo y su formato. Los calculados usan los
costos, el peso, los índices y otros campos entre corchetes; «Insertar…» los escribe por usted.

Una fórmula mal escrita dice qué le falta y no deja aceptar:

![Campo calculado](capturas/prueba-de-uso/u316_campo_calculado.png)

Se capturan en la ficha, en la lista con F2 o en varios recursos a la vez. Cada campo tiene su columna: se ordena, se filtra
y se agrupa por ella.

![En la ficha](capturas/prueba-de-uso/u317_campos_en_la_ficha.png)

![En la lista](capturas/prueba-de-uso/u318_campos_en_la_lista.png)

Al pegar desde Excel, lo que se puede leer de dos maneras se pregunta: el orden de una fecha, el signo «$» y un número
pequeño en un porcentaje. No se pega nada mientras falte una respuesta.

![Pegar desde Excel](capturas/prueba-de-uso/u321_pegar_campos_desde_excel.png)

### 23.3 Entre archivos

Al copiar de otra obra o de la biblioteca, al enviar y al comparar, se dice campo por campo qué pasa y qué no, y por qué. El
que solo se parece no pasa hasta que se elige a cuál va. «Traer sus documentos» empieza siempre sin marcar.

![Qué campos pasan](capturas/prueba-de-uso/u327_copiar_dice_que_campos_pasan.png)

Comparar enseña las diferencias de los campos, sin marcar, y los documentos de cada lado, sin decir que sean los mismos.

![Comparar](capturas/prueba-de-uso/u331_comparar_campos_y_documentos.png)

Homologar nombra los valores y los documentos que se quedan en el sustituido.

![Homologar](capturas/prueba-de-uso/u332_homologar_dice_que_se_queda.png)

### 23.4 Tareas que tardan

Con más de 4 MB de documentos, guardar, abrir, respaldar y restaurar siguen en segundo plano, con su avance y «Cancelar».
Mientras tanto nada de lo abierto se puede cambiar. Con menos terminan en el momento.

### 23.5 Teclas

| Acción | Tecla |
|---|---|
| Agregar documentos al recurso seleccionado | Ctrl+Mayús+J |
| Llegar a la lista de documentos o a cualquier control de una ventana | Tab |
| Elegir un documento en la lista | Flechas |
| Abrir el documento elegido | Intro |
| Quitar el documento elegido, con su pregunta | Supr |
| Aplicar la descripción de un documento, o dejar la que tenía | Intro, o Esc |
| Capturar el campo de una celda y pasar a la siguiente | F2 y Tab |
| Detener una tarea que tarda | Esc |

### 23.6 Pantallas chicas

Las ventanas nuevas se comprueban a 1366 × 768 y a 960 × 600, con sus botones a la vista.

![Documentos a 960 × 600](capturas/prueba-de-uso/u314_documentos_a_960x600.png)

![Campos a 960 × 600](capturas/prueba-de-uso/u333_los_campos_al_copiar_a_960x600.png)

## 24. Lo que cambia en M1.2.9

Es la entrega que comprueba todo junto. En pantalla cambian cuatro cosas, todas protecciones propias de NEODAPUS [P] (D‑196 y D‑216 a D‑220):

- **Claves que Excel pudo cambiar.** Al pegar, arriba de la vista previa y en su renglón se dice cuál clave llegó sin sus
  ceros o parece una fecha, y a cuál se parece. No impide pegar.
- **Errores de Excel.** El renglón con «#N/D», «#¡REF!» u otro, o con la columna llena de «#», sale rechazado y dice en qué
  columna.
- **Una obra que ya no está en su lugar.** Ctrl+S lo dice en Mensajes, no crea otra y conserva los cambios.
- **«Guardar como» sobre un archivo de la misma obra.** Si otra sesión ya la cambió, no lo sustituye: lo dice en Mensajes y pide un
  nombre nuevo. Con la obra movida se puede elegir la movida, y se guarda en ella si nadie más la cambió. En los demás casos sigue
  igual: Windows pregunta y el archivo elegido se sustituye.
- **Un documento que otra sesión quitó.** El mensaje dice cuál es y que se quite también aquí para poder guardar lo demás.

![Aviso de claves](capturas/prueba-de-uso/u340_pegar_claves_que_cambio_excel.png)

![Errores de Excel](capturas/prueba-de-uso/u341_pegar_errores_de_excel.png)
