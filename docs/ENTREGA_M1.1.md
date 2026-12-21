# Entrega M1.1 · Obra y hoja de presupuesto (19/12/2026)

## 1. Resultado

Todo el alcance de M1.1 del roadmap está hecho, más lo que quedó de M1.0
(Desglosar en pestaña nueva, Agrupar, Cortar y filtros por columna).
La prueba de cierre se hizo el 21/12/2026 con la cotización final del Mini
Súper que mandó Antonio (47 conceptos; ver `ENTREGA_M1.0.md`, adenda 7, y
bitácora D-040): cuadra al centavo, con el precio de la luminaria todavía
provisional.

## 2. Funcionalidades implementadas

| Área | Qué hace | Dónde |
|------|----------|-------|
| Arrastrar y soltar | Asa en la columna Tipo; mueve el renglón o toda la selección (aun no contigua) antes, después o dentro de un agrupador; deshacer regresa a la posición exacta | `app::edit_ops::move_nodes` |
| Cortar / Pegar | Ctrl+X marca la selección; pegar la mueve | `views/budget.rs`, `app.rs` |
| Agrupar | Mete la selección en un agrupador nuevo, en el lugar del primero | `edit_ops::group_selection`, comandos `Wrap`/`Unwrap` |
| Edición masiva | ±% sobre cantidad o PU (−100 % a +10 000 %), redondeo de la obra; PU de matriz omitidos | `edit_ops::scale` |
| Buscar y reemplazar | Clave, descripción, unidad, notas; sin acentos ni mayúsculas, palabra completa, solo en la selección; respeta la mayúscula inicial | `domain::text`, `edit_ops::find/replace` |
| Numerar claves | Jerárquica (01, 01.01, 01.01.001), prefijo, separador, dígitos por nivel, contadores separados, solo en selección | `edit_ops::renumber` |
| Filtros por columna | 10 condiciones (contiene, igual, mayor, entre…) que se suman | `app::filters` |
| Estilos por nivel | Negritas, cursiva, color de texto y fondo por nivel de agrupador | `domain::sheet::LevelStyle` |
| Columnas | Orden, visibilidad y ancho guardados con la obra | `domain::sheet::SheetSettings` |
| Campos personalizados | Texto, número o calculado con fórmula; importar de otra obra | `calc::formula`, `calc::custom`, `app::fields` |
| Pegar con asistente | Texto de otro formato: el usuario dice qué es cada columna (reconoce encabezados comunes) | `app::clipboard::guess_mapping/parse_mapped` |
| Versiones | Concurso, contrato, actualización; congelar; comparar; restaurar | `domain::version`, `app::versions` |
| Desglose en pestaña | Ficha del concepto en su propia pestaña | `views/breakdown.rs` |
| Datos de la obra | Divisiones del cliente (hasta 6) y logotipos PNG/JPEG | `domain::project` |
| Obras en carpeta | Búsqueda en carpeta y subcarpetas, abrir, respaldo de varias obras verificado | `app::library` |
| Guardado incremental | Solo escribe lo que cambió; completo si el archivo cambió por fuera | `store::incremental` |

Decisiones nuevas en la bitácora: D-027 a D-035.

## 3. Compilación y pruebas

- `cargo fmt --all -- --check`: limpio.
- `cargo clippy --workspace --all-targets -- -D warnings`: sin advertencias.
- `cargo test --workspace`: 136 pruebas, todas pasan (dominio 40, cálculo 12,
  servicios 47, persistencia 25, escritorio 12). Destacan: la propiedad de
  arrastrar y soltar en todas las combinaciones de un árbol pequeño, y 300
  cambios al azar guardados de forma incremental comparados con un guardado
  completo.
- Recorrido automático de la interfaz: **62 de 62** comprobaciones (pasos
  24 a 38 nuevos). Capturas en `docs/capturas`.

## 4. Lo que no se pudo verificar

- **Prueba de cierre:** cuadra; queda provisional hasta tener el precio definitivo de la luminaria.
- **Windows:** comprobado después en la CI (ver «Cierre y aprobación»).
- El arrastre con el ratón se verificó llamando a la misma función que usa la
  interfaz al soltar; el gesto en sí no se puede simular en el recorrido.

## 5. Para empezar M1.2

Catálogos de recursos (captura y edición en los 8 catálogos, familias,
historial de precios, «matrices donde se usa»). La hoja ya tiene la
infraestructura de columnas y campos que M1.2 reutiliza en los catálogos.

## Adenda · Cierre del plan (21/12/2026)

Quedaban cinco puntos del plan marcados «M1.1» en la interfaz. Ya funcionan:

| Punto | Dónde | Pruebas |
|-------|-------|---------|
| Importar parámetros de otra obra | Datos de la obra › «Importar parámetros…» | `app::params`; prueba de uso u11 |
| Campos personalizados desde Datos de la obra | botón «Abrir campos personalizados» | recorrido |
| Eliminar obra | Proyecto › Eliminar (a la papelera) | prueba de uso u13 |
| Respaldo de varias obras en .zip y restaurar | Obras en carpeta | `store::tests_m11` (ida y vuelta; nombres que intentan salir de la carpeta); prueba de uso u12 |
| Agrupadores con unidad y cantidad | Datos de la obra › Cálculos | cálculo (2 × $99,711.76 = $199,423.52, anidados, redondeo), sesión (deshacer/rehacer y apagar la opción), % que suma 100, archivo (migración 3), copiar/pegar; prueba de uso u14 y u15 |

Resultados: `cargo test --workspace` 152 pruebas; prueba de uso 56 de 56;
recorrido 62 de 62; prueba del Mini Súper al centavo. Bitácora D-041 a D-044.

## Adenda · Auditoría final (21/12/2026)

Pedida por Antonio antes de autorizar M1.2. Commit de partida: `fb0dcbb`.
Estados: **CORREGIDO** (había un defecto y quedó arreglado con prueba),
**VERIFICADO** (se ejecutó y pasó), **PENDIENTE** (falta algo).

### Defectos encontrados y correcciones

| # | Defecto | Corrección | Prueba |
|---|---------|------------|--------|
| 1 | La cantidad 0 de un agrupador significaba «sin capturar»: un cero capturado no daba importe cero | Estado propio `group_quantity: Option` (D-045); esquema 4 | dominio, cálculo, campos calculados, versiones, sesión, archivo, copiar/pegar, prueba de uso u19–u29 |
| 2 | Restaurar un .zip extraía directo al destino: una entrada mala posterior dejaba obras a medias; se ignoraban entradas fuera del contrato | Revisión completa, carpeta temporal, comprobación y colocación al final, sin sobrescribir (D-046) | 10 casos en `store::tests_m11`; prueba de uso u13 y u14 |
| 3 | El respaldo .zip escribía el archivo en el destino antes de comprobarlo; «obra» y «Obra» de carpetas distintas chocaban en Windows | Se arma y comprueba en temporal; nombres sin distinguir mayúsculas (D-046) | `zip_backup_of_several_projects_and_same_names_in_other_folders` |
| 4 | Eliminar pedía confirmación aun para la obra abierta o un archivo que no es obra; la prueba no pasaba por el diálogo | Revisión antes de preguntar; prueba con clics reales: confirmar, cancelar y protecciones (D-047) | prueba de uso u15–u18 |
| 5 | Comparar versiones no veía cambios en agrupadores; restaurar una versión no regresaba sus parámetros de cálculo y el costo directo podía no ser el de la versión | D-048 | `versions::tests` |
| 6 | El guardado incremental no comparaba la cantidad de agrupador | Se compara `group_quantity` | `incremental_save_*` (incluye cambios al azar de cantidad de agrupador) |
| 7 | CI: avisos de Node 20 en checkout/upload/download-artifact; errores X11 «BadWindow» al cerrar la prueba de uso | Acciones Node 24 verificadas; las pruebas sueltan el portapapeles antes de cerrar (D-049) | corrida local sin el aviso del portapapeles; CI 50851416294 sin avisos de Node 20 ni errores X11 |
| 8 | Dependencia `serde_json` declarada y sin uso (aviso de Cargo) | Se quitó | `cargo check --locked` sin avisos |

### Migraciones y compatibilidad

Esquema 4 (`quantity_set`). Probado: archivo de esquema 3 (sin la columna)
abre con el mismo costo directo, en el presupuesto y en sus versiones, y sigue
en esquema 3 hasta guardar; archivos de M1.0 abren como antes
(`m10_files_open_with_default_sheet_and_upgrade_on_save`). Las migraciones
publicadas (1 a 3) no cambiaron.

### Resultados (locales, 21/12/2026)

- `cargo fmt --all -- --check`, `cargo check --workspace --all-targets --locked`,
  `cargo clippy --workspace --all-targets --locked -- -D warnings`: sin avisos.
- `cargo test --workspace --locked`: 158 pasan, 0 fallan, 2 ignoradas (la
  prueba privada del Mini Súper y el auxiliar del corte de SQLite).
- Prueba de uso: **99 de 99** (antes 56); `docs/capturas/prueba-de-uso`.
- Recorrido de la interfaz: **62 de 62**; `docs/capturas`.
- Mini Súper: 47 conceptos, cada importe y el costo directo $402,567.80 al
  centavo, también después de guardar y abrir.
- CI: corrida 50851416294 (n.º 9) sobre `fdfe001`, 4 de 4 trabajos en verde
  (detalle en «Cierre y aprobación»).

### Criterios de cierre

| Criterio | Estado |
|----------|--------|
| 1. Alcance implementado | VERIFICADO |
| 2. Regla de agrupadores sin diferencias | CORREGIDO |
| 3. Restauración .zip segura y sin operaciones parciales | CORREGIDO |
| 4. Eliminar probado con su confirmación real | CORREGIDO (el selector de archivos es un diálogo del sistema; la prueba entrega la ruta) |
| 5. Pruebas de lógica, persistencia e interfaz | VERIFICADO (local y en la CI) |
| 6. Todo pasa en Linux y Windows | VERIFICADO: CI de `fdfe001` en verde en los 4 trabajos (Windows: 158 pruebas, prueba de uso del .exe 99/99, recorrido 62/62) |
| 7. Sin advertencias ni fallos escondidos | VERIFICADO: formato y Clippy sin avisos; los registros de la CI ya no muestran avisos de Node 20 ni errores X11 |
| 8. Mini Súper con el precio definitivo de la luminaria | VERIFICADO CON DATO PROVISIONAL: la prueba funcional pasa (47 conceptos, cada importe, costo directo y guardar/abrir); el precio comercial de IL-01 se actualizará después |
| 9. Documentación y evidencias al día | CORREGIDO |
| 10. Nada de M1.2 | VERIFICADO |

**Estado:** ver «Cierre y aprobación».

CI: la primera corrida (`edf1374`) falló en Windows por una prueba que
esperaba el nombre exacto «(2)»; en Windows, al no distinguir mayúsculas,
la copia quedó como «(3)» sin sobrescribir nada. Se corrigió la prueba
(`fdfe001`) y la corrida siguiente pasó completa.

## Cierre y aprobación (21/12/2026)

**M1.1 queda APROBADA Y CERRADA** por decisión de Antonio (21/12/2026). Código
de cierre: `fdfe00191673fbd853b6ce438c1a1d81e75ecf79` (después solo cambia la
documentación). Bitácora D-050.

Validación en GitHub Actions, corrida 50851416294 (n.º 9), 4 de 4 trabajos en
verde, revisada en sus registros:

| Trabajo | Resultado |
|---------|-----------|
| Formato, Clippy y pruebas (Linux) | `cargo fmt --check` y `cargo clippy -D warnings` sin avisos; 158 pruebas pasan (dominio 42, cálculo 17, servicios 52, persistencia 35, escritorio 12), 0 fallan |
| Compilación y pruebas (Windows) | 158 pruebas pasan, 0 fallan; ejecutable Release `neodapus.exe` (artefacto `neodapus-windows`) |
| Recorrido de la interfaz (Linux, pantalla virtual) | recorrido 62/62 y prueba de uso 99/99 |
| Prueba del .exe en Windows | con el ejecutable Release: recorrido 62/62 y prueba de uso 99/99 |

Los registros no muestran errores X11 «BadWindow» ni avisos de Node 20.

### Dato provisional del Mini Súper

El precio de la luminaria IL-01 sigue **provisional** ($1,196.52 por salida)
y podrá sustituirse después. El costo directo de $402,567.80 corresponde a la
versión actual de los datos de aceptación, no a un total comercial definitivo.
Cuando Antonio proporcione el precio definitivo, se actualizará el dato en la
carpeta privada de aceptación y se volverá a correr la prueba para obtener el
nuevo costo directo esperado. Esa actualización no reabre M1.1 ni cambia su
código, salvo que la prueba detecte un error de cálculo.

### Pendientes

- **De software:** ninguno de M1.1. M1.2 es la siguiente etapa y no ha
  empezado; empieza con su propia instrucción.
- **Datos del presupuesto (no de software):** precio definitivo de la
  luminaria IL-01 del Mini Súper, para actualizar la carpeta privada de
  aceptación y volver a correr la prueba.
- **Revisión manual opcional en Windows:** los diálogos de archivo del sistema
  y Ctrl+V desde un Excel abierto (las pruebas guionadas no manejan esos
  diálogos del sistema).
