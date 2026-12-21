# Entrega de la etapa M1.0 · Aplicación base

Fecha: 18 de diciembre de 2026 · Estado: **lista para revisión de Antonio** (no se
avanzó a M1.1).

## 1. Estructura de carpetas creada
Proyecto creado desde cero en la carpeta compartida del proyecto,
`neodapus/` (la carpeta estaba vacía salvo los archivos de referencia). Git
local inicializado en la rama `main`, sin remoto.

```
neodapus/
├── Cargo.toml · Cargo.lock · rustfmt.toml · .gitignore · LICENSE (GPL-3.0) · README.md
├── docs/  ARCHITECTURE.md · UI_UX_M1.md · ROADMAP_M1.md · BITACORA.md · ENTREGA_M1.0.md · capturas/
└── crates/
    ├── neodapus-domain/   dominio y modelos
    ├── neodapus-calc/     motor de cálculo (M1.0: importes y totales)
    ├── neodapus-app/      servicios, comandos, deshacer/rehacer, validaciones, vistas
    ├── neodapus-store/    archivo de obra SQLite con migraciones
    └── neodapus-desktop/  aplicación egui → ejecutable `neodapus`
```
Nombre del producto NEODAPUS (antes neoøpus); nombre técnico `neodapus`; extensión de obra `.neodapus`.
Ambos están centralizados en `crates/neodapus-app/src/lib.rs`.

## 2. Arquitectura implementada
Ver `docs/ARCHITECTURE.md`. Resumen: dominio y cálculo puros (sin egui ni
SQLite, comprobado con `cargo tree`); servicios con puerto `ProjectStore`;
persistencia SQLite como adaptador; interfaz que sólo encola acciones y las
ejecuta un despachador único. Todo cambio es un comando reversible; dinero
con `rust_decimal` guardado como texto.

## 3. Documentación generada
`README.md`, `docs/ARCHITECTURE.md`, `docs/UI_UX_M1.md` (todas las pantallas
de M1 con wireframes), `docs/ROADMAP_M1.md`, `docs/BITACORA.md`.

## 4. Diseño de interfaz
Barra superior grafito (marca, acceso rápido, obra activa, búsqueda global),
cinta con 8 pestañas por tarea, explorador lateral con 4 pestañas (proyecto,
vistas, reportes, paramétricas), área central con pestañas acoplables y
flotantes, panel inferior del renglón activo (detalle, matriz, generadores,
notas, validación, mensajes) y barra de estado con costo directo. Paleta
propia clara y oscura; íconos propios dibujados en código.
Referencias: manual OPUS 16 para funciones y organización; folleto de
novedades de OPUS 27, la única fuente pública oficial de la versión 27
encontrada, para lo verificado de esa versión (tabla 0.1 de `UI_UX_M1.md`).

## 5. Capturas
`docs/capturas/` (14 archivos), generadas por el recorrido automático:
presupuesto claro y oscuro, edición en celda, concepto insertado, catálogo,
datos de la obra, vista pendiente, validaciones, explorador de vistas,
paneles ocultos 1280×720, compacto 1024×640, atajos, inicio.

## 6. Archivos principales
`crates/neodapus-desktop/src/app.rs` (estado y despachador),
`shell/*.rs` (armazón), `views/budget.rs` (hoja de presupuesto),
`crates/neodapus-app/src/{command,history,session,budget_ops,views}.rs`,
`crates/neodapus-domain/src/{budget,money,project}.rs`,
`crates/neodapus-store/src/{sqlite,migrations}.rs`.

## 7. Resultado de compilación y pruebas
| Comando | Resultado |
|---------|-----------|
| `cargo fmt --all -- --check` | sin diferencias |
| `cargo check --workspace` | correcto |
| `cargo test --workspace` | 59 pruebas, 0 fallas (dominio 18, cálculo 5, servicios 23, SQLite 7, escritorio 6) |
| `cargo clippy --workspace --all-targets` | sin advertencias |
| Recorrido automático de la interfaz | 19 de 19 comprobaciones correctas (`docs/capturas/verificacion.txt`) |

Probado en Linux (Xvfb, OpenGL por software). **No se ejecutó en Windows**.

## 8. Funcionalidades realmente implementadas
- Nueva obra, abrir, guardar, guardar como (duplicar), cerrar, confirmar
  cambios sin guardar (también al cerrar la ventana), obras recientes.
- Archivo SQLite con identificador propio, versión de esquema y migraciones;
  rechaza archivos ajenos o de versiones más recientes; respaldar y restaurar.
- Datos de la obra: generales, cliente, concursante (RFC, CMIC, REPSE),
  responsables, licitación, contrato, moneda e impuestos, decimales y
  redondeo, etiquetas de niveles; validación al aceptar; se puede deshacer.
- Hoja de presupuesto: árbol de agrupadores y conceptos, contraer y
  expandir, edición en celda (clave, descripción, unidad, cantidad, PU
  capturado), insertar, eliminar, subir, bajar, sangrar, desangrar,
  selección simple, múltiple y por rango, navegación con teclado, filtro,
  copiar y pegar con Excel, menú contextual, columnas configurables,
  importes y totales por agrupador con la política de redondeo, % del total.
- Deshacer/rehacer ilimitado en la sesión con descripción de la acción.
- Validaciones (sin clave, sin unidad, cantidad o PU en cero, agrupador
  vacío, clave repetida) con navegación al renglón.
- Catálogos (8 tipos): consulta, filtro, orden por columna, selección.
- Búsqueda global en presupuesto y catálogos.
- Explorador de vistas con todas las vistas de M1 y su etapa.
- Pestañas acoplables, divisibles y flotantes; distribución recordada;
  restablecer distribución; tema claro/oscuro; ocultar explorador, panel y
  cinta; atajos de teclado; bitácora de mensajes.
- Obra de demostración marcada como ficticia.

## 9. Funcionalidades pendientes
Todo lo de M1.1 a M1.9 (ver `ROADMAP_M1.md`). En particular **no existen**:
matrices, FSR, costo horario, sobrecostos, programa de obra, generadores,
CAD, informes ni importaciones. Sus vistas se abren y lo declaran.
Limitaciones conocidas de M1.0:
- Al reducir mucho la ventana, la descripción conserva su ancho y las
  columnas de la derecha quedan accesibles con desplazamiento horizontal.
- Los íconos y la marca son provisionales.
- Los diálogos de archivo usan el diálogo nativo del sistema; no se probaron
  en Windows.

## 10. Instrucciones para ejecutar
Ver `README.md`. En Windows: instalar Rust (rustup), abrir PowerShell en la
carpeta `neodapus` y ejecutar `cargo run --release -p neodapus-desktop -- --demo`.

## 11. Recomendación para comenzar M1.1
1. Decidir nombre técnico y extensión de archivo (hoy `neodapus` y `.neodapus`).
2. Empezar por la prueba de cierre: capturar el catálogo de 44 conceptos del
   Mini Súper con sus PU capturados y comprobar el costo directo de
   $408,430.61 al centavo. Eso valida el criterio de redondeo (D-007) antes
   de construir matrices.
3. Después: versiones del presupuesto (base para M2), arrastrar y soltar,
   edición masiva, columnas con campos personalizados y escritura
   incremental en SQLite.

## Adenda (18/12/2026): ajuste a las capturas de OPUS 27

Después de la entrega, Antonio mandó capturas de OPUS 27 para acercar la
organización de la ventana. Cambios: explorador en árbol, hoja con columnas
#, Tipo y Partida y el total en el encabezado de Importe, panel inferior de
desglose con fichas por tipo de insumo, pestañas verticales de reportes y
paramétricos, vista «Todos los insumos», vista de explosión de insumos
agrupada por tipo (sin cantidades hasta M1.3) y cinta de Presupuesto
reagrupada. Detalle en UI_UX_M1.md §3.8 y bitácora D-014 y D-015.
Verificación: fmt y clippy limpios, 60 pruebas, recorrido de interfaz 21/21.
M1.1 sigue sin iniciar.

## Adenda 2 (19/12/2026): segundo ajuste a capturas de OPUS 27

Con 14 capturas más de Antonio se reorganizaron la cinta (menú Proyecto,
Inicio, Informes, Vista y pestañas de la vista activa), los diálogos de abrir
y crear obra, los parámetros generales (árbol Datos, Configuración,
Estimaciones), el menú contextual de la hoja, y se agregaron el análisis de
presupuesto, las opciones de explosión, el catálogo con «matrices donde se
usa» y el explorador de reportes en árbol. Funciones nuevas que ya operan:
agrupador en siguiente nivel, desplegar por nivel, resumen de agrupadores,
ajustar renglones, recalcular (F9), configuración general y obras recientes
con último acceso. Detalle en UI_UX_M1.md §3.9 y bitácora D-017 y D-018.
Verificación: fmt y clippy limpios, 62 pruebas, recorrido de interfaz 32/32.
M1.1 sigue sin iniciar.

## Adenda 3 (19/12/2026): estabilización de M1.0

Se atendieron los cinco hallazgos de la revisión de Antonio:

1. **Pegado con jerarquía:** el texto copiado incluye «Nivel» y el pegado
   recrea el árbol en un solo paso que se deshace completo. Prueba de copiar
   y pegar un presupuesto de cuatro niveles, y de pegar una partida dentro de
   otro capítulo.
2. **Teclado con hoja vacía:** la función `keyboard()` ya no se llamaba con
   la hoja vacía (quien la llama salía antes), pero calculaba `rows.len() - 1`
   sin protección. Ahora el movimiento lo calcula `nav_target()`, que no
   indexa si no hay renglones; con pruebas. Además, Ctrl+V pega en una obra
   vacía.
3. **Números estrictos:** `Money`, `Quantity` y `Percent` tienen su propia
   lectura; se rechazan `50%` como importe, `1,2,3`, `12,34`, `1 234`, etc.
   También en los datos de la obra (impuesto, indicador, anticipo, tipo de
   cambio).
4. **Fechas al abrir:** una fecha guardada ilegible da un error con el campo y
   el valor. Lo mismo para criterio de redondeo y tipo de licitación
   desconocidos, que antes tomaban un valor por omisión.
5. **Integración continua:** `.github/workflows/ci.yml` (Linux y Windows).

Verificación: fmt y Clippy con advertencias como errores limpios, 71 pruebas,
recorrido de interfaz 32/32. M1.1 sigue sin iniciar.

## Adenda 4 (19/12/2026): segunda ronda de revisión

1. **Origen del PU al abrir:** aplicaba (`unwrap_or_default()`); un valor
   desconocido ahora es error con el elemento y el valor. Igual una posición
   negativa, que antes se ajustaba a 0 sin avisar.
2. **Decimales al abrir:** aplicaba; fuera de 0 a 8 es error con el campo.
3. **«Provisional» en Acerca de:** aplicaba, también en la ayuda de la versión
   en la barra superior. El logo, la paleta y los íconos siguen marcados como
   en revisión porque sí lo están.
4. **Recorrido visual en la CI:** el programa ahora sale con código de error
   si el recorrido falla, y la CI lo corre en Linux con pantalla virtual y
   guarda las capturas.

Verificación: fmt y Clippy limpios, 73 pruebas, recorrido de interfaz 32/32.

## Adenda 5 (19/12/2026): identificadores y partes de la obra

1. **Identificadores al abrir:** aplicaba (`as u64` en elementos, padres y
   recursos). Ahora un identificador cero, negativo o mayor que `i64::MAX − 1`
   es error con el elemento o recurso; el dominio repite la comprobación en
   `Budget::from_rows` y `ResourceCatalog::from_items` (que además rechaza
   recursos repetidos). Al guardar, la conversión a entero con signo se
   comprueba. Los contadores devuelven error en lugar de desbordarse. De paso:
   `Budget::default()` y `ResourceCatalog::default()` empezaban en 0; ahora
   empiezan en 1, como `new()` (la aplicación ya usaba `new()`).
2. **Cliente o concursante faltante:** aplicaba (`unwrap_or_default()`). Ahora
   es error con la parte que falta.

Verificación: fmt y Clippy limpios, 79 pruebas, recorrido de interfaz 32/32.

## Adenda 6 (19/12/2026): revisión general de estabilidad

Revisión propia de todo M1.0 buscando valores por omisión silenciosos,
conversiones sin comprobar, pánicos posibles y datos que el programa aceptaba
al abrir pero no al capturar.

1. **Desbordamiento en importes:** cantidad × precio y las sumas usaban
   operadores que detienen el programa si se desbordan. Ahora el cálculo usa
   aritmética comprobada; un desbordamiento deja el importe en cero y aparece
   como error en la validación. Además se limita la captura (celdas, pegado y
   datos de la obra) a valores menores que un billón y a 12 decimales, con lo
   que el desbordamiento no ocurre en la práctica.
2. **Datos que solo se validaban al capturar:** al abrir ahora también son
   error una cantidad negativa, un costo de recurso negativo, valores fuera de
   rango y posiciones repetidas o salteadas entre hermanos. Insertar un
   elemento también valida sus valores.
3. **Datos de la obra:** se validan IVA y anticipo entre 0 y 100 %, tipo de
   cambio mayor que cero, indicador en rango y que el término del contrato no
   sea anterior a su inicio.
4. **Deshacer datos de la obra:** si la obra se abrió con datos que no pasan la
   validación (por ejemplo, sin nombre), deshacer un cambio fallaba porque
   volvía a validar los datos anteriores. El inverso ya no valida.
5. **Abrir no modifica el archivo:** abrir (y la vista previa del diálogo
   «Abrir obra») usaba modo de escritura y actualizaba el esquema en el
   archivo. Ahora abre en solo lectura, funciona con archivos de solo lectura y
   una actualización de esquema se hace en memoria hasta guardar. Si un
   guardado anterior se interrumpió, se abre en escritura solo para que SQLite
   lo deshaga.
6. **Teclado:** con una flecha mantenida, varias pulsaciones en el mismo
   cuadro avanzaban un solo renglón; ahora avanza uno por pulsación.

Revisado sin cambios: guardado (transacción única; no sobrescribe archivos
que no son obras), historial y punto guardado, lotes atómicos, índices de la
hoja y confirmación de cambios sin guardar al cerrar.

Verificación: fmt y Clippy limpios, 87 pruebas, recorrido de interfaz 32/32.

## Adenda 7 (21/12/2026): cierre de M1.0

Antonio pidió cerrar M1.0 con tres tareas antes de seguir.

1. **Integridad:** los 12 decimales se validan también al abrir (D-036) y
   hay prueba de recuperación de SQLite con un corte real a mitad del
   guardado, archivo dañado, archivo cortado y respaldo (D-037).
2. **Windows:** nueva prueba de uso del ejecutable (`--prueba-de-uso`):
   crear obra, capturar con el teclado, pegar desde el portapapeles un
   bloque como lo copia Excel, Ctrl+Z, Ctrl+Y, Ctrl+S, cerrar, abrir,
   respaldar y abrir el respaldo (32 comprobaciones). Corre en la CI con el
   .exe de Windows. Encontró y corrigió dos fallas: las celdas de Excel con
   varias líneas se partían (D-038) y Insert no hacía nada al abrir una obra
   hasta hacer clic en la hoja (D-039). Lo que sigue siendo manual: los
   diálogos de archivo de Windows y el pegado con Ctrl+V desde Excel abierto.
3. **Aceptación:** los 47 conceptos de la cotización final del Mini Súper
   cuadran al centavo con el costo directo esperado, con el precio de la
   luminaria todavía provisional (D-040). Los datos del cliente y sus
   cifras quedan fuera del repositorio.
