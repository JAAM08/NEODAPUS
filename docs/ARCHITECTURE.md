# Arquitectura de NEODAPUS (hasta M1.2)

> Nombre del producto: **NEODAPUS** (decidido por Antonio el 19/12/2026). El nombre visible está en
> `neodapus_app::APP_DISPLAY_NAME`; el técnico (`neodapus`) en los nombres de
> crates y del ejecutable; la extensión de archivo (`.neodapus`) en
> `neodapus_app::PROJECT_FILE_EXTENSION`. Cambiarlos es un cambio mecánico
> (ver «Cómo renombrar» al final).

## 1. Objetivos de la arquitectura

1. El **motor de cálculo** es una biblioteca pura, probada con casos de
   referencia, sin interfaz ni base de datos.
2. La **interfaz** no contiene reglas financieras: muestra, captura y despacha
   acciones.
3. La **persistencia** está detrás de un puerto (`ProjectStore`); el dominio no
   sabe que existe SQLite.
4. **Una obra = un archivo SQLite** independiente, con esquema versionado y
   migraciones.
5. Todo cambio de datos es un **comando reversible** (deshacer/rehacer
   ilimitado en la sesión).
6. **Dinero exacto**: `rust_decimal`, nunca `f32`/`f64` para importes,
   cantidades o porcentajes. Se guardan como TEXTO decimal.
7. M1 se completa por etapas y **M2/M3 se agregan sin reconstruir M1**.

## 2. Estructura del workspace

```
neodapus/
├── Cargo.toml            workspace (edición 2024, resolver 3, versiones fijadas)
├── Cargo.lock            versiones exactas (se versiona)
├── README.md
├── LICENSE               GPL-3.0
├── docs/
│   ├── ARCHITECTURE.md   este documento
│   ├── UI_UX_M1.md       diseño de todas las pantallas de M1 con wireframes
│   ├── ROADMAP_M1.md     etapas M1.0 … M1.9 y criterios de cierre
│   ├── BITACORA.md       decisiones con su fuente (evidencia de sala limpia)
│   └── capturas/         capturas del programa: recorrido automático y prueba de uso
└── crates/
    ├── neodapus-domain/   1. dominio y modelos
    ├── neodapus-calc/     2. motor de cálculo
    ├── neodapus-app/      3. servicios y casos de uso
    ├── neodapus-store/    4. persistencia (SQLite)
    └── neodapus-desktop/  5. interfaz de escritorio (egui/eframe) → binario `neodapus`
```

Integraciones futuras (6) se agregarán como crates propios cuando su etapa lo
requiera, para no crear crates vacíos:

| Crate futuro       | Etapa | Contenido                                                     |
|--------------------|-------|---------------------------------------------------------------|
| `neodapus-reports`  | M1.8  | Plantillas Typst → PDF; Excel con `rust_xlsxwriter`; Word     |
| `neodapus-io`       | M1.9  | Importación/exportación (Excel con `calamine`, CSV, tabuladores) |
| `neodapus-mcp`      | por decidir | Servidor MCP sobre `neodapus-app` (mismos casos de uso que la UI) |
| `neodapus-control`  | M2    | Estimaciones y control de obra, referido al documento de M1   |

### Grafo de dependencias

```
                 ┌──────────────────┐
                 │ neodapus-desktop  │  egui, eframe, egui_extras, egui_dock, rfd, open
                 └──┬──────┬─────┬──┘
                    │      │     │
          ┌─────────▼┐ ┌───▼─────▼──────┐
          │  store   │ │      app       │  servicios, comandos, historial
          │ rusqlite │─▶  (ProjectStore)│
          └────┬─────┘ └───┬───────┬────┘
               │           │       │
               │      ┌────▼───┐   │
               │      │  calc  │   │
               │      └────┬───┘   │
               │      ┌────▼───────▼┐
               └─────▶│   domain    │  rust_decimal, chrono, serde
                      └─────────────┘
```

Reglas comprobables (`cargo tree`): `domain` y `calc` no dependen de `egui` ni
de `rusqlite`; `app` no depende de `egui` ni de `rusqlite`; sólo `desktop`
depende de `egui`; sólo `store` depende de `rusqlite`.

## 3. Responsabilidades

### 3.1 `neodapus-domain` — dominio y modelos
- Tipos de valor: `Money`, `Quantity`, `Percent` (envuelven `Decimal`),
  `RoundingPolicy` y `RoundingStrategy`. Formato contable mexicano.
- Obra: `ProjectInfo` (datos generales, cliente y concursante con RFC, CMIC y
  REPSE, responsables, licitación, contrato, moneda e impuestos, indicador
  económico, redondeo, etiquetas de niveles, marca de demostración).
- Presupuesto: `Budget` (árbol ordenado de `BudgetNode` agrupador/concepto) con
  operaciones que **devuelven lo necesario para revertirlas**
  (`insert`, `remove_subtree`→`RemovedSubtree`, `restore_subtree`,
  `move_node`, `set_field`→valor anterior) y reconstrucción desde
  almacenamiento (`from_rows`, que valida huérfanos, duplicados y ciclos).
- Recursos: `ResourceCatalog`, `Resource`, `ResourceKind` (materiales, mano de
  obra, herramienta, equipo, auxiliares, matrices, fletes, trabajos).
- Catálogo (M1.2.1, `catalog`): `Catalog` reúne recursos, historial (`price`),
  monedas (`currency`), familias (`family`), proveedores, cotizaciones y
  adjuntos (`purchasing`), homologaciones y campos. `norm` normaliza claves.
- Ficha (M1.2.3, `form`): `Catalog::resource_problems` es la única regla de qué ficha
  se admite; la usan `create_resource`, `update_resource` y `convert_resource`.
  `Catalog::state_of` y `return_to` deshacen por estados (D-075): saben qué está ya en
  el archivo y dejan constancia en el historial en vez de borrarlo.
- Listas (M1.2.4, `columns`): `ResourceList` y `ResourceColumns`, qué columnas enseña cada
  catálogo, en qué orden y con qué ancho.
- Hoja (M1.1, `sheet`): `SheetSettings` (columnas con orden, visibilidad y
  ancho; campos personalizados `CustomField`; estilos por nivel), `ColumnKey`
  (columna del programa o campo), `FieldValue`; cada `BudgetNode` guarda sus
  valores de campos en `extra`.
- Versiones (M1.1, `version`): `VersionList` y `BudgetVersion` (tipo, fecha,
  congelada, presupuesto y redondeo copiados).
- Texto (M1.1, `text`): comparación sin mayúsculas ni acentos, buscar y
  reemplazar con palabra completa.
- Errores: `DomainError` (invariantes violadas).

### 3.2 `neodapus-calc` — motor de cálculo
- M1.0: `concept_amount` y `BudgetTotals` (importes por concepto, totales por
  agrupador, costo directo, participación porcentual) con la política de
  redondeo de la obra. Criterio propio documentado (bitácora D-007).
- M1.1: `formula` (analizador y evaluador de fórmulas con decimales exactos,
  bitácora D-031) y `custom` (`CustomValues`: valores de los campos
  calculados por renglón y por agrupador, con sus errores).
- M1.2.2: `resource_cost`: convierte cada parte del costo a la moneda de la obra,
  le aplica su fórmula, suma y redondea una vez (RN‑15). `CostTable` tiene el
  costo base y el final de todos los recursos. El motor de `formula` es genérico:
  cada uso trae su vocabulario (`Vocabulary`), el de la hoja y el de los costos.
- **La regla de costo entra al dominio como dato** (`Costing`, D-064): el registro
  del historial guarda el resultado y el dominio no depende de `calc`.
- **Recursos** (`app::resources`, M1.2.3): lee la ficha y las celdas y arma los
  comandos; `removal_plan` dice qué pasa al eliminar cada uno (RN‑45).
- **Listas de recursos** (M1.2.4): `resource_list` da los renglones de una vista (orden,
  filtros, búsqueda, grupos) y sirve a los catálogos, a «Todos» y a las familias;
  `resource_search` es el buscador; `families` arma los comandos de familias; `resource_paste`
  convierte un texto de Excel en un plan con lo que pasa con cada renglón y un solo comando,
  y `paste_columns` decide qué es cada columna: encabezado, moneda, orden y cuándo preguntar (D‑127).
  Ninguno sabe de la pantalla.
- **Usos** (`app::usage`): `UsageSource` responde dónde se usa un recurso. Hasta M1.3
  es `NoUsage`; las pruebas usan `SimulatedUsage`. `Session` no ejecuta un comando que
  elimine o convierta un recurso en uso.
- **Cambio de moneda** (`app::currency_change`, D-070): `currency_impact` revisa
  todos los importes guardados. Un tipo de importe nuevo (matrices en M1.3, por
  ejemplo) se agrega ahí.
- Etapas siguientes agregan módulos: `matrix` (M1.3), `labor` (M1.4, FSR,
  RLOPSRM arts. 190–191), `equipment` (M1.5, arts. 194–206 y 210), `overhead`
  (M1.6, arts. 185, 211, 214, 219, 220), `schedule` (M1.7).
  Cada fórmula citará su artículo o se marcará como criterio propio.

### 3.3 `neodapus-app` — servicios y casos de uso
- `ProjectDocument`: todo lo que se guarda de una obra.
- `Command`: enumeración serializable de modificaciones. `apply` devuelve el
  **comando inverso** y un `Effect` (elementos creados/eliminados). `Batch`
  agrupa varios en un paso de deshacer y es **atómico** (si uno falla, se
  revierten los anteriores).
- `History`: pilas de deshacer/rehacer y marca del punto guardado (detecta
  «sin cambios» al volver por deshacer al estado guardado).
- `Session`: obra abierta + historial + totales + validaciones; abre y guarda
  a través del puerto `ProjectStore`.
- `budget_ops`: traduce intenciones de la hoja (insertar, sangrar, mover,
  eliminar selección, pegar, renglones visibles con filtro/contraído) en
  comandos. Se prueba sin interfaz.
- `validation`: observaciones no bloqueantes (sin clave, sin unidad, cantidad
  o precio en cero, agrupador vacío, clave repetida, datos de obra inválidos).
- `clipboard`: TSV compatible con Excel (copiar y pegar renglones).
- `search`: búsqueda global sin distinguir mayúsculas ni acentos.
- `views`: registro de **todas** las vistas de M1 con su pestaña de la cinta,
  grupo del explorador, etapa del roadmap y propósito. La interfaz se construye
  a partir de este registro y así no puede «olvidar» marcar una vista pendiente.
- `messages`: bitácora de la sesión (también se envía a `tracing`).
- `demo`: obra de demostración **marcada como tal** (`is_demo`).
- M1.1: `edit_ops` (arrastrar y soltar, agrupar, edición masiva, buscar y
  reemplazar, numerar claves), `filters` (filtros por columna), `fields`
  (crear, cambiar, capturar e importar campos), `versions` (guardar,
  restaurar y comparar versiones), `library` (obras en carpeta y respaldo de
  varias obras). El puerto `ProjectStore` gana `save_changes` y `save_token`
  para el guardado incremental; `Session` recuerda la base del último guardado.
- **Biblioteca y otras fuentes** (M1.2.6): `Session` abre también una biblioteca, con las mismas
  operaciones y el mismo deshacer, sin hoja ni ligas. `libraries` lleva las registradas por su
  identidad. `sources` lee otros archivos sin cambiarlos y busca en varios a la vez.
- **Pasar recursos entre archivos** (M1.2.6, D‑150 a D‑157): `transfer` es la única función que copia
  un recurso; lo que viaja (`Carried`) no lleva números internos del otro archivo. `compare` dice qué
  datos difieren y arma el comando de los elegidos. `send` junta las dos para escribir en la
  biblioteca. Las reglas se revisan en la vista previa y otra vez al aplicar.
- **Homologar** (M1.2.7, D‑160 a D‑167): `merge` arma la vista previa (`preview`, `revert_preview`), propone cuál se
  conserva (`propose`) y guarda lo que se va eligiendo (`Draft`). El comando revisa otra vez las reglas, así que no hay
  forma de dejar una cadena. La aplicación y su inversa están en `neodapus-domain::merge`.
- **Duplicados posibles**: `calc::similarity` compara descripciones, aislamientos y medidas; `duplicates` junta los grupos
  por los cinco criterios, en otro hilo y con cancelación. No cambia la obra.
- **Depurar y usos**: `purge` separa lo que se puede eliminar de lo que solo se desactiva. `usage` da los usos de un
  recurso por el puerto `UsageSource`; hasta M1.3 no hay reales y las pruebas usan `SimulatedUsage`.

### 3.4 `neodapus-store` — persistencia
- `SqliteStore` implementa `ProjectStore` (guardar, abrir, respaldar).
- `PRAGMA application_id = 0x4E454F31` identifica archivos de obra; se rechaza
  cualquier otro SQLite.
- `PRAGMA user_version` = versión de esquema; `migrations::MIGRATIONS` se
  aplica en transacción. Un archivo de una versión **más reciente** se rechaza
  con un mensaje claro.
- Guardar es atómico (una transacción). Desde M1.1 es **incremental**
  (`incremental.rs`): se compara la obra con la del último guardado y se
  escribe solo lo que cambió; una obra de esquema 1 a 4 se reescribe
  completa. Si otra sesión cambió el archivo (marca `save_token` distinta y otro
  contenido), el guardado se rechaza (§7). Una prueba aplica 300 cambios al azar y compara el resultado con un guardado completo.
- Respaldo con la API de respaldo en línea de SQLite.
- M1.2.1: `connection`, `catalog_schema`, `catalog_read`, `catalog_write` y
  `library` (`SqliteLibraryStore`, archivos `.neodapuslib`); ver §7.

### 3.5 `neodapus-desktop` — interfaz
- `app.rs`: `NeoApp` (estado de la ventana) y **despachador único** de
  `Action`. Botones, menús, atajos y el recorrido automático solo encolan
  acciones; se ejecutan al final del cuadro. No hay lógica de negocio aquí.
- `shell/`: barra superior, cinta, explorador, área de trabajo (pestañas
  acoplables y flotantes con `egui_dock`), panel contextual, barra de estado.
- `views/`: inicio, hoja de presupuesto (tabla virtualizada con
  `egui_extras`), catálogos, mensajes; las demás vistas usan el componente
  `pending_view`.
- `dialogs/`: obra nueva, datos de la obra, columnas, confirmación de cambios,
  atajos, acerca de.
- `theme.rs`: paleta semántica propia (claro/oscuro); `widgets.rs`: componentes
  reutilizables (botón de cinta, grupo, insignia de etapa, vista pendiente…).
- `state.rs`: preferencias persistentes (paneles, tema, columnas, recientes) y
  estado de cada vista (selección, contraídos, edición en celda).
- `screenshot.rs`: recorrido automático que ejecuta acciones reales, comprueba
  su efecto y guarda capturas (`--screenshot <carpeta>`).

## 4. Flujo de datos

```
 teclado / ratón
       │
       ▼
  widget de egui ──encola──▶ Action ──▶ NeoApp::dispatch
                                          │
                     ┌────────────────────┼─────────────────────┐
                     ▼                    ▼                     ▼
             budget_ops::* ──▶ Command   ProjectStore         estado de UI
                                 │      (guardar/abrir)      (paneles, vistas)
                                 ▼
                      Session::execute → History → Command::apply(doc)
                                 │
                                 ▼
                 refresh(): BudgetTotals + CostTable + validate
                                 │
                                 ▼
                     siguiente cuadro: la UI lee Session (solo lectura)
```

La UI **lee** la sesión para dibujar y **escribe** solo mediante comandos.

## 5. Gestión de estado

| Estado | Dónde vive | Persistencia |
|--------|-----------|--------------|
| Datos de la obra | `Session::doc` | archivo `.neodapus` |
| Historial | `Session::history` | solo la sesión |
| Totales, costos de los recursos y validaciones | `Session` (derivados, se recalculan) | no se guardan |
| Selección, contraídos, edición | `ViewStates` | solo la sesión |
| Paneles, tema, columnas, recientes | `Prefs` | almacenamiento de eframe |
| Pestañas y su acomodo | `DockState<ViewId>` | almacenamiento de eframe |
| Pestaña activa de la cinta | memoria de egui | almacenamiento de eframe |

## 6. Sistema de vistas y navegación

- `ViewId` identifica cada vista; `ViewId::info()` da título, pestaña de la
  cinta, grupo del explorador, etapa y propósito.
- Se llega a una vista desde la cinta, el explorador de vistas, el árbol del
  proyecto, la búsqueda global o el panel de validación. `open_view` enfoca la
  pestaña si ya existe o la agrega.
- Vistas pendientes: se abren y muestran su etapa y propósito, sin datos ni
  cálculos simulados. Sus pestañas llevan la etapa en el título (p. ej.
  «Programa de obra (Gantt) · M1.7»).
- Las vistas que requieren obra se cierran al cerrar la obra y no se restauran
  sin obra.

## 7. Persistencia: obra, esquema 9; biblioteca, esquema 4

El diseño original de M1.2 preveía un solo cambio, la obra en esquema 5 con la biblioteca. Al construirla hicieron falta
cuatro más. Cada uno tiene su apartado abajo:

| Obra | Biblioteca | Etapa | Qué agregó |
|---|---|---|---|
| 1 a 4 | No existía | M1.0 y M1.1 | La hoja, sus campos, las versiones y las cantidades de agrupador |
| 5 | 1 | M1.2.1 | El catálogo completo, igual en los dos archivos |
| 6 | 2 | M1.2.3 | Fecha del recurso, y registros del historial sin precio |
| 7 | 3 | M1.2.3 | Nada nuevo: la protección del historial compara con todos los decimales |
| 8 | 3 | M1.2.4 | Las columnas de las listas, solo en la obra |
| 9 | 4 | M1.2.8 | Descripción, comentario, longitud, formato y moneda de los campos |

**La biblioteca** (`.neodapuslib`) tiene las mismas tablas de catálogo que la obra y ninguna de la hoja: ni conceptos, ni
versiones, ni datos de la obra. Su `file_kind` dice `library`; el de la obra, `project`.
M1.2.9 no cambia ningún esquema.


| Tabla | Contenido |
|-------|-----------|
| `app_meta` | `created_with`, `format` |
| `project` | un renglón (`id = 1`): datos generales, licitación, contrato, moneda, impuesto, indicador, decimales y redondeo |
| `party` | `cliente` y `concursante` (RFC, domicilio, representante, CMIC, REPSE) |
| `responsible` | responsables en orden |
| `level_label` | etiquetas de nivel (Capítulo, Partida, Subpartida…) |
| `budget_node` | árbol: `id`, `parent_id` (FK), `sibling_index`, `kind`, clave, descripción, unidad, `quantity` y `unit_price` como TEXTO decimal, `price_origin`, notas |
| `resource` | recursos por tipo con costo TEXTO decimal y fecha |

Migración 2 (M1.1):

| Tabla | Contenido |
|-------|-----------|
| `division` | divisiones del cliente en orden (etiqueta y nombre) |
| `logo` | logotipos del cliente y del concursante (formato y bytes) |
| `custom_field` | campos personalizados (tipo, decimales, fórmula) |
| `sheet_column` | orden, visibilidad y ancho de las columnas |
| `level_style` | estilo de agrupador por nivel |
| `node_value` | valor de un campo en un renglón (FK a `budget_node`) |
| `budget_version`, `version_node`, `version_node_value` | versiones guardadas con su árbol y sus valores |

`app_meta` guarda además `save_token` y los contadores `next_node_id`,
`next_field_id` y `next_version_id`. Un archivo de M1.0 se abre con la hoja
por omisión y se actualiza a la versión 2 al guardarlo.

Migración 3 (M1.1, 21/12/2026): columna `group_quantities` en `project` y en
`budget_version` (opción «cantidad en agrupadores», bitácora D-041). Los
agrupadores ya guardaban unidad y cantidad en `budget_node`.

Migración 4 (M1.1, 21/12/2026): columna `quantity_set` en `budget_node` y en
`version_node`: 1 si el agrupador tiene cantidad capturada (cero incluido), 0
si no (bitácora D-045). La migración marca como capturadas solo las cantidades
de agrupador distintas de 0, que era el significado del esquema 3, así una
obra anterior abre con el mismo costo directo (prueba
`schema_3_files_keep_their_direct_cost`). Abrir sigue siendo de solo lectura:
la migración corre en memoria y el archivo se actualiza al guardar.

### Catálogo v1 (M1.2.1, 22/12/2026)

La migración 5 de la obra y la primera de la biblioteca (`.neodapuslib`) crean el
mismo catálogo (`store::catalog_schema`); una prueba compara tabla por tabla.

| Tabla | Contenido |
|-------|-----------|
| `resource` | ficha; gana `uid`, `code_norm`, `legacy_dup`, precio nacional y extranjero, fórmulas, índices, estado… `family` y `cost` quedan sin uso en la obra |
| `resource_material`, `_labor`, `_equipment`, `_work` | datos por naturaleza |
| `price_record` | historial de precios con la fotografía de sus parámetros; solo se agrega |
| `currency`, `cost_formula` | monedas y fórmulas generales |
| `family`, `supplier`, `quote`, `quote_line` | familias, proveedores y cotizaciones |
| `merge_record`, `merge_source` | homologaciones; no se borran |
| `resource_field`, `resource_value` | campos personalizados del catálogo |
| `attachment`, `attachment_blob` | documentos adjuntos |
| `resource_origin` | liga con la biblioteca (solo en la obra) |

- **Conexiones:** solo se abren en `store::connection`, que registra la función
  `neodapus_norm` y activa y comprueba `foreign_keys` y `recursive_triggers`.
  Sin la función, una herramienta externa lee el catálogo pero no lo escribe.
- **Clave única por naturaleza:** dominio, triggers e índice único parcial. Las
  repeticiones de obras anteriores se conservan marcadas (`legacy_dup`).
- **Guardado en sitio** (`store::catalog_write`): ningún recurso se borra y
  reinserta; los que cambian de clave pasan por una temporal. Nunca `REPLACE` ni
  `ON CONFLICT` en una tabla protegida (lo revisa una prueba sobre el código).
- **Conflicto entre sesiones** (`store::conflict`, D-058 y D-061): si otra
  sesión cambió algo del archivo desde que esta lo leyó (catálogo, presupuesto,
  hoja, versiones o datos generales), no se guarda nada y se avisa. Un archivo sin
  marca de guardado se compara igual; solo está vacío si ninguna tabla tiene
  filas (D-062).
- **Escritura completa** (archivo nuevo o de obra de esquema 1 a 4): como la
  migración, sin triggers y verificada antes de confirmar (D-052).
- **Al abrir:** identidad (`application_id`, `format`, `file_kind`), esquema
  idéntico al del programa y datos coherentes; si algo no cuadra, el archivo se
  rechaza sin repararlo.
- **Obra que no dice su moneda** (D-072): la migración 5 no supone una. `open`
  contesta `Opening::NeedsCurrency` y se vuelve a llamar con la que eligió el
  usuario. `peek` lee una obra sin abrirla (buscar, respaldar, importar) y su
  `currencies()` es `None` si no la dice.

### Catálogo v2 (M1.2.3, 24/12/2026)

La migración 6 de la obra y la 2 de la biblioteca son el mismo paso
(`migrations::catalog_2`, D-085). Agrega `resource.resource_date` (fecha del recurso,
D-078) y `resource_equipment.owner`, y rehace `price_record` para admitir registros sin
precio (origen `eliminacion`, D-080). `resource_protect_delete` cuenta precios
distintos, no registros. El catálogo v1 queda congelado en `catalog_schema`
(`Edition::V1`): sirve para comprobar el archivo antes de actualizarlo. Un archivo de
obra 5 o de biblioteca 1 se actualiza en su lugar al guardar, con la misma revisión de
conflictos.

### Catálogo v3 (M1.2.3, 24/12/2026)

La migración 7 de la obra y la 3 de la biblioteca (`migrations::catalog_3`, D-097) sustituyen
solo `resource_protect_delete`: compara los costos con todos sus decimales, sin pasar por `REAL`
(`catalog_schema::v3::exact`). Ninguna tabla ni dato cambia. El v2 queda congelado
(`Edition::V2`).

### Columnas de las listas (M1.2.4, 24/12/2026)

La migración 8 de la obra agrega `resource_column` (lista, orden, columna, visible, ancho) y nada
más (D-118). Son datos de la obra, no del catálogo: la biblioteca no la tiene. Solo guarda las
listas que difieren de `ResourceColumns::initial`. Al abrir se comprueba que cada lista tenga todas
sus columnas una vez, con la clave y la descripción a la vista.

### Catálogo v4 y documentos (M1.2.8, 28/12/2026)

La migración 9 de la obra y la 4 de la biblioteca (`migrations::catalog_4`, D-178) agregan a
`resource_field` descripción, comentario, longitud, formato y moneda. El v3 queda congelado
(`Edition::V3`).

- **Contenido de los documentos:** `AttachmentBlob` no trae los bytes, dice de dónde leerlos
  (`StoredContent`): del archivo (`store::stored::InFile`) o de la carpeta privada de la ventana
  (`app::attachments::Workspace`). Las copias de un documento comparten su origen: al guardar,
  todas pasan a leerlo del archivo, también las que Ctrl+Z puede regresar.
- **Archivo completo:** `store::new_file` arma el temporal junto al destino, lo comprueba con la
  huella de cada documento y le pone su nombre. Lo usan «Guardar como» y la biblioteca nueva; los
  respaldos hacen lo mismo en `app::library` con `ArchiveStore`.
- **Tareas largas:** `app::task::Control` lleva el avance y la cancelación, con un solo momento en
  que el cambio se hace. En la ventana las corre `desktop::tasks`.
- **Limpieza:** la carpeta privada y los temporales quedan anotados; al iniciar se borran los de
  una ventana que ya no está abierta.
- **En la ventana** (D-180)**:** `views::documents` tiene la lista, que es la misma en la ficha, el
  panel del catálogo y la ventana, y las preguntas; `desktop::documents` hace lo que lee o escribe
  archivos. Abrir usa `open::that_detached`, que en Windows llama a `ShellExecuteEx`.
- **Campos del catálogo** (D-185)**:** las definiciones y sus valores están en `domain::fields`; las reglas para
  definir, renombrar y eliminar, en `app::catalog_fields`; leer y escribir un valor, en `app::field_values`, igual para
  la celda, la ficha, el lote y el pegado. `calc::resource_fields` liga cada `[Nombre]` a un solo campo y calcula al
  pedirlo.
- **Entre archivos** (D-186)**:** `app::carry` decide qué valor pasa y a qué campo, y prepara los documentos leídos y
  comprobados. Lo usan copiar (`transfer`), enviar (`send`) y comparar (`compare`); el comando vuelve a revisar todo.

Reglas de evolución: nunca se edita una migración publicada; cada etapa agrega
la suya. M2 agregará tablas propias referidas a `budget_node.id` sin alterar las
de M1.

## 8. Errores y registro

- `DomainError` → `AppError` → mensaje en la bitácora de la sesión
  (`MessageLog`) y en `tracing` (consola; nivel con `RUST_LOG`).
- Las operaciones fallidas no cambian el documento (comandos atómicos).
- Errores de archivo explican la causa (no es obra, versión más reciente,
  decimal inválido en tal campo, presupuesto inconsistente).
- Cerrar con cambios sin guardar pide confirmación (Guardar / No guardar /
  Cancelar), también al cerrar la ventana.

## 9. Pruebas

- Unitarias por crate (`cargo test`): dinero y redondeo, árbol de presupuesto,
  comandos y atomicidad, historial y punto guardado, validaciones, portapapeles,
  búsqueda, operaciones de la hoja, registro de vistas, persistencia (ida y
  vuelta sin pérdida, decimales como texto, archivos ajenos o futuros,
  respaldo, datos corruptos), lógica de diálogos y de catálogos.
- Recorrido automático de la interfaz (`neodapus --screenshot docs/capturas`):
  ejecuta acciones reales, verifica su efecto y genera `verificacion.txt`.

## 10. Preparado para M2 y siguientes

- El documento de obra crece por agregación (nuevas entidades y tablas), sin
  cambiar las existentes.
- `ViewId`, `RibbonTab` y `Stage` se extienden; el despachador y el armazón no
  cambian.
- M2 tendrá su propio crate de dominio/servicios que referencia la versión de
  contrato del presupuesto de M1.

## 11. Cómo renombrar (ya se hizo de neoopus a neodapus el 19/12/2026)

1. Cambiar `APP_DISPLAY_NAME`, `APP_TECHNICAL_NAME` y
   `PROJECT_FILE_EXTENSION` en `crates/neodapus-app/src/lib.rs`.
2. Renombrar carpetas y `name` de los crates `neodapus-*` y el `[[bin]]`.
3. Buscar y reemplazar `neodapus_` en los `use` (cambio mecánico).
4. `application_id` puede mantenerse para seguir abriendo obras ya creadas.
