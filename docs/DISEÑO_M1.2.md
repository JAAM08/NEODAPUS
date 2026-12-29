# NEODAPUS · Diseño de M1.2: Catálogos de recursos

> Documento de análisis funcional y especificación técnica. **No es una entrega
> de código.** Aprobado el 22/12/2026 (revisión 2.4), antes de programar M1.2.1. M1.2 está en
> curso: M1.2.1 a M1.2.8 cerradas y M1.2.9 en construcción (`ROADMAP_M1.md`). Esquema vigente: obra 9 y
> biblioteca 4 (§8.5).
>
> Revisión 2.32 (lo corregido en el paso 5 de M1.2.9) · 29/12/2026. La 2.31 fue la de las decisiones del plan de M1.2.9, el mismo día. La 2.30 fue la del formato de M1.2.8 y la 2.29 (las reglas de M1.2.8 quedan aprobadas, §5.12), las dos del 28/12/2026. La 2.28 fue la del cierre documental de esas propuestas, el mismo día. La 2.27 separó esas propuestas de sus reglas base, el mismo día. La 2.26 fue la de las correcciones de la auditoría a esas propuestas, del mismo día. La 2.25 fue la que agregó esas propuestas, del 27/12/2026. La 2.24 fue la de los cuatro detalles del plan de M1.2.7, con su clasificación, del 26/12/2026. La 2.23 fue la de la selección vacía en Depurar y el aislamiento y la pared en los parecidos. La 2.22 fue la de las decisiones sobre M1.2.6 después de sus revisiones. La 2.20 fue la de las decisiones del plan de M1.2.6. La 2.19 fue la de los proveedores inactivos en el comparativo. La 2.18 fue la de la auditoría final de M1.2.5. La 2.17 fue la de lo que se precisó al terminar M1.2.5. La 2.16 fue la de la corrección de su revisión aparte. La 2.15 fue la de las decisiones de su plan. La 2.14 fue la de las correcciones de la auditoría de M1.2.4 y la 2.13, la de lo que se precisó al construirla. La 2.12 asignó dos detalles a su entrega. La 2.11 corrigió la cita de la clave única. La 2.10 fue de coherencia del documento. Ninguna
> de esas tres cambia una regla. La 2.9 es la
> de la protección del historial con todos los decimales y los pendientes con su etapa. La 2.8 definió los costos en 0.00 heredados de M1.1, Año y Ubicación actual, y
> la ficha de matriz hasta M1.3. La 2.7 precisó que el mismo importe con otra fecha es
> otro precio. La 2.6 comprobó las citas en el PDF original y precisó el costo
> cero y las unidades porcentuales. La 2.5 es la de las correcciones de la
> auditoría de M1.2.3. Las nueve son del 24/12/2026.
> El análisis partió de `main` en `89ad60d`, sobre el cierre de M1.1 (`e7ff9b7`, bitácora D-050),
> con la obra en esquema 4. Donde el texto dice «hoy» sin otra fecha, habla de ese momento.

## Registro de revisiones

| Revisión | Fecha | Cambio |
|---|---|---|
| 1 | 21/12/2026 | Primera versión: análisis del manual, propuesta y 16 decisiones planteadas a Antonio (resueltas en la revisión 2) |
| 2 | 21/12/2026 | Se aplican los dictámenes de Antonio a las 16 decisiones (§14) y la corrección sobre «Matrices donde se usa»; se sincroniza todo el documento: clave única por naturaleza, biblioteca `.neodapuslib`, tres monedas con el tipo de cambio en la dirección de OPUS, fórmulas de costo de los recursos en M1.2, IVA en cotizaciones, eliminación que protege la información histórica, consulta de utilización con fuente simulada, entregas reorganizadas en nueve |
| 2.1 | 21/12/2026 | Antonio aprueba DP‑17 (SHA‑256 con `sha2`) y DP‑18 (pestaña Monedas); se anotan como aprobadas. No queda ninguna decisión de diseño pendiente |
| 2.2 | 21/12/2026 | **Correcciones de consistencia técnica** tras la auditoría de Antonio, sin cambiar DP‑1 a DP‑18. (1) La unicidad por naturaleza dependía de que `legacy_dup` y `code_norm` fueran honestos: ahora la garantizan en SQLite una función de normalización registrada en cada conexión, triggers que impiden falsear `code_norm` o poner la marca heredada, la promoción del ancla y el índice parcial (§8.4). (2) El guardado borraba y reinsertaba recursos, lo que rompe las llaves foráneas: ahora actualiza en sitio, con claves temporales para los intercambios (§8.4.6). (3) El costo final aplicaba la fórmula antes de convertir, al revés de la pág. 238: ahora se convierte, se aplica la fórmula a cada parte y se suma, con análisis por capas del manual y ejemplo numérico (§3.5, §4.3, RN‑15, RN‑23). (4) El historial y su invariante se contradecían al cambiar factores o fórmulas: ahora se separan datos capturados y derivados, cada registro guarda una fotografía de sus parámetros y la invariante compara solo lo capturado (RN‑16 a RN‑21). (5) Un recurso que estuvo en una homologación revertida podía tratarse como eliminable y las llaves foráneas no decían qué se borra: ahora cualquier registro de homologación impide eliminar, nada histórico cae en cascada y se define cómo se elimina el registro inicial (RN‑44 a RN‑48, §8.7). Además, el título de §2.3 y la revisión completa de consistencia (Anexo C, C18 a C25) |
| 2.3 | 22/12/2026 | Tres hallazgos más de la auditoría de Antonio, sin cambiar DP‑1 a DP‑18. (A) `legacy_dup = NULL` eludía el trigger y el índice parcial, porque en SQLite una comparación con NULL no activa el `RAISE`: la columna pasa a `INTEGER NOT NULL DEFAULT 0` con `CHECK`, el trigger comprueba `IS NULL`, y las demás columnas que deciden un trigger quedan `NOT NULL` (§8.3, §8.4.4). (B) Un `DELETE` desde una conexión sin `neodapus_norm` podía borrar algunos recursos: `resource_protect_delete` llama a la función siempre y cada tabla del catálogo tiene una guardia de conexión (§8.4.3). (C) Los adjuntos de proveedores y cotizaciones podían quedar huérfanos: `attachment` pasa a tener una llave foránea real por dueño, un proveedor con adjuntos se desactiva y una cotización se elimina borrando primero sus adjuntos en la misma transacción (RN‑34, RN‑42, RN‑56, §8.7). Anexo C, C26 a C28 |
| 2.4 | 22/12/2026 | Hallazgo de Antonio: `INSERT OR REPLACE` y `UPDATE OR REPLACE` borran en silencio la fila que choca, y con `recursive_triggers` desactivado esa eliminación no dispara los triggers de borrado, así que desde una conexión de NEODAPUS se podía sustituir historial, homologaciones, bytes de adjuntos o recursos. Ahora: triggers contra colisiones en cada tabla protegida, que convierten todo reemplazo en un error antes de que borre nada; `PRAGMA recursive_triggers = ON` en cada conexión como segunda capa; prohibición de `REPLACE` y de `ON CONFLICT` en las tablas protegidas, comprobada por una prueba sobre el código; y pruebas de conflicto de id y de claves únicas (§8.4.3, §8.4.5, §8.4.6). Anexo C, C29 |
| 2.5 | 24/12/2026 | Decisiones de Antonio sobre la auditoría de M1.2.3 (bitácora D‑078 a D‑085). La fecha del recurso se separa de la fecha del precio (RN‑17a). El equipo de costo horario se da de alta sin costo. Quitar un precio se registra en el historial (origen `eliminacion`). Capturar y quitar un precio no impide eliminar: protege haber tenido **más de un precio** (RN‑44). Factor «Estándar» y campo «Propietario». Se marcan como reglas de NEODAPUS el costo obligatorio nacional o extranjero y la herramienta no porcentual. Una sola migración: obra 5 → 6 y biblioteca 1 → 2 (§8.5). La ficha de matriz **no cambia**: queda pendiente de decisión (§3.3) |
| 2.6 | 24/12/2026 | Pendientes P‑01, P‑02 y P‑03 autorizados por Antonio (bitácora D‑086 a D‑089). Condiciones de un recurso desactivado (RN‑49). Un costo capturado en cero se distingue de un costo sin capturar (RN‑08a). Una unidad con signo de porcentaje es una de las cuatro o no se acepta (RN‑11). Todas las citas del manual se compararon con el PDF original, página por página: se corrigen las que apuntaban a otra página, las que atribuían a OPUS algo que es deducción o decisión propia y las que repetían el texto cortado de la extracción (§0.2, §3, §4.1, §12 y Anexos B y C). La ficha de matriz **no cambia**; §3.3 separa lo documentado, lo contradictorio y lo que no se puede determinar |
| 2.7 | 24/12/2026 | Antonio decide que el mismo importe con otra fecha cuenta como otro precio (RN‑44, bitácora D‑090); el programa ya lo cumplía. §3.3 agrega qué contradice exactamente el texto de la pág. 82 a su figura y qué decisión falta sobre la matriz, cuya ficha **no cambia**. §1 deja de decir que no queda ninguna decisión pendiente: las abiertas están en `ENTREGA_M1.2.3.md` §11.3 |
| 2.8 | 24/12/2026 | Antonio define las tres decisiones que quedaban de M1.2.3 (bitácora D‑093 a D‑095). Los costos en 0.00 de obras de M1.1 se muestran $0.00 y se conservan (RN‑08b). Año del equipo pasa a M1.5 y Ubicación actual queda fuera del alcance (Anexo B). La ficha de matriz no cambia hasta M1.3; falta como evidencia una captura de OPUS (§3.3). La cantidad por expresión de la pág. 72 se asigna a M1.3 (§2.2, D‑096) |
| 2.9 | 24/12/2026 | El trigger `resource_protect_delete` compara los costos con todos sus decimales, igual que el dominio (§8.4.5, D‑097). Obra 6 → 7 y biblioteca 2 → 3, con las migraciones publicadas intactas (§8.5); Antonio decidió conservar esta segunda migración (D‑100). Los hallazgos de la auditoría que se atienden después tienen etapa, evidencia y criterio en `ROADMAP_M1.md` (§2.2, §10, D‑099). La ficha de matriz **no cambia** |
| 2.10 | 24/12/2026 | Coherencia, sin cambiar reglas: el encabezado dice el estado y el esquema vigentes; §1 y DP‑15 dicen que protege haber tenido más de un precio, como RN‑44; los avisos de §7.7 hablan de usted, como el programa; y las notas de la revisión 2.6 en el Anexo C pasan de C30 a C33 a C34 a C37, porque la bitácora ya usaba C30 a C32 para tres correcciones de M1.2.1 |
| 2.11 | 24/12/2026 | La clave única sí está en el manual: la pág. 253 dice que «las claves de los recursos son únicas dentro de los catálogos». T10 decía lo contrario (hallazgo F-26, Anexo C, C38). La regla no cambia: hay un catálogo por naturaleza y la clave es única en cada uno (RN‑03, DP‑4). El aviso de §7.7 al abrir una biblioteca como obra dice lo que se puede hacer hoy |
| 2.12 | 24/12/2026 | Los índices en las listas se asignan a M1.2.4 y editar la nota del historial y ver sus parámetros, a M1.2.5 (§10, bitácora D‑110, `ROADMAP_M1.md`). Ninguna regla cambia |
| 2.13 | 24/12/2026 | Decisiones del plan de M1.2.4 (bitácora D‑114) y lo que se precisó al construirla (D‑117 a D‑124). Las columnas de cada lista se guardan con la obra: 7 → 8, y la biblioteca se queda en 3 (§8.5). Todo compuesto sin precio dice «por analizar» (RN‑08a). Copiar un recurso arrastrándolo y pegar sin clave entran en M1.2.4 (§10). F5 abre el buscador hasta M1.2.6 (§6.4). «Precio reciente» pasa a M1.2.5 (§7.2) |
| 2.14 | 24/12/2026 | Correcciones de la auditoría de M1.2.4 (bitácora D‑127 a D‑135): reglas del pegado de recursos (RN‑07a a RN‑07e), qué enseñan «distinto de» y «no contiene» (§7.2), y qué pasa al abrir una obra con las columnas dañadas (§8.5). Ninguna regla de costos cambia |
| 2.15 | 25/12/2026 | Decisiones del plan de M1.2.5 (bitácora D‑137) y lo que se precisó al construir cotizaciones (D‑138). Aplicar pregunta qué pasa con la otra parte del costo y, si se quita, queda vacía (RN‑41, antes «en cero»). Lo aplicado no cambia (RN‑42a) y la unidad de un recurso cotizado tampoco (RN‑42b). Qué cuenta para el precio más bajo (RN‑40a). Los archivos siguen en obra 8 y biblioteca 3 |
| 2.16 | 25/12/2026 | Corrección de la revisión aparte de M1.2.5 (bitácora D‑140). RN‑42b dice qué pasa al deshacer si la unidad o la moneda se quedan, y qué se hace con lo que ya no corresponde. Ninguna regla aprobada cambia. Los archivos siguen en obra 8 y biblioteca 3 |
| 2.17 | 25/12/2026 | Lo que se precisó al terminar M1.2.5 (bitácora D‑141 a D‑146): qué enseña cada registro del historial (§7.3), y en qué listas hay proveedor y cómo se pide «sin precio reciente» (§7.2). Decisión de Antonio: con una cotización más nueva que no cuenta, o dos del mismo día, el más bajo lo elige el usuario (RN‑40b, D‑144). Los archivos siguen en obra 8 y biblioteca 3 |
| 2.18 | 25/12/2026 | Lo que se precisó en la auditoría final de M1.2.5 (bitácora D‑147). Dos precios que se ven iguales en el comparativo empatan (RN‑40a). El aviso de un salto de diez veces compara también el costo completo en la moneda de la obra, y se avisa si la fórmula del recurso no admite el precio (RN‑41). Una nota del historial es texto y no cambia si una cotización cuenta (RN‑42b). Todo es [P]. Los archivos siguen en obra 8 y biblioteca 3 |
| 2.19 | 25/12/2026 | Decisión de Antonio sobre Q‑29 (bitácora D‑148): las cotizaciones de un proveedor inactivo se ven con todos sus datos, no cuentan solas y se incluyen a mano en un comparativo, con advertencia y confirmación (RN‑40c, nueva, y RN‑34 y RN‑41). Es [P]. También decidió que el tipo de cambio se captura a mano, sin consultas en línea (§3.4). Los archivos siguen en obra 8 y biblioteca 3 |
| 2.20 | 26/12/2026 | Decisiones de Antonio para M1.2.6 (bitácora D‑150). La liga de origen es solo de lo copiado de una biblioteca; lo de otra obra se anota en el historial (§4.2, §6.4). Una biblioteca de una versión posterior se rechaza: §7.7 decía otra cosa que §8.5. Qué se puede hacer con una clave que ya existe, qué pasa con el proveedor y cuándo se confirma una fórmula con importe fijo (§6.9). Dos archivos con la misma identidad los resuelve el usuario (§4.2). El botón «Catálogo» de la caja de alta entra en M1.2.6 [D p. 61] (§6.1). Los archivos siguen en obra 8 y biblioteca 3 |
| 2.21 | 26/12/2026 | Decisión de Antonio sobre la parte del costo que el otro archivo no trae (bitácora D‑151): se pregunta si se conserva o queda en cero, y un cero escrito cuenta como precio (§6.9). En cada lectura se comprueba que el archivo de una biblioteca registrada siga siendo el suyo (§4.2, D‑152) |
| 2.22 | 26/12/2026 | Decisiones de Antonio después de la primera revisión de M1.2.6, las dos [P]: el precio de otra unidad no pasa a un recurso que ya existe (D‑154) y el buscador aclara que los costos se filtran sin convertir (D‑156). Un precio vacío en el otro archivo no quita el que hay (D‑155). «Marcar todo» no cambia la unidad de un recurso cuyo precio no pasa (D‑158). Todo en §6.9 |
| 2.23 | 26/12/2026 | Decisiones de Antonio sobre el plan de M1.2.7, todas [P]. Depurar empieza siempre sin nada marcado, también cuando existan matrices, y no recuerda selecciones (RN‑47). Dos aislamientos de cable distintos, o dos paredes de tubo distintas, descartan una descripción parecida; toda otra diferencia solo se resalta (§6.7). §6.7 explica cómo RN‑51 y §8.6 impiden las cadenas de homologación, sin cambiar ninguna de las dos. M1.2.7 no se ha construido: falta otra revisión y la autorización expresa de Antonio |
| 2.24 | 26/12/2026 | Cuatro detalles del plan de M1.2.7, autorizados por Antonio y clasificados con el manual a la vista. (1) Las palabras de enlace no cuentan para el 80 % (§6.7) [P]. (2) Una coincidencia de clave o de origen con otra unidad sale aparte (§6.7) [P]; que no se pueda homologar ya era RN‑51. (3) Depurar también se abre desde Validación (RN‑47): el icono en la ventana Auditoría es [D p. 40] y su equivalencia con Validación es [R]; no se ofrece en una biblioteca [P]. (4) «Dónde se usa» lleva las columnas C y Tipo [D p. 120] (§6.8). RN‑37, RN‑51 y §8.6 no cambian |
| 2.25 | 27/12/2026 | **Propuesta, sin aprobar.** Se agrega §5.12 con lo que cambiaría si Antonio aprueba el plan de M1.2.8 (`PLAN_M1.2.8.md`), con el dictamen de ChatGPT y las condiciones que dio Antonio ese día. Ninguna regla aprobada cambia: RN‑56 a RN‑68, §8.3 y §10 dicen lo mismo que en la 2.24. §3.11 y §3.12 precisan qué demuestra el manual y qué no. M1.2.8 no se ha construido ni autorizado |
| 2.26 | 28/12/2026 | **Propuesta, sin aprobar.** Se corrige §5.12 con la auditoría de ChatGPT sobre `795587e` que trajo Antonio: codificación de los textos (RN‑59), referencias y renombrado en fórmulas (RN‑65), dos operaciones con un solo vocabulario para importar definiciones y copiar valores (RN‑65 y RN‑68), fechas ambiguas al pegar en campos, y los cuatro casos de un adjunto dañado. **Corrige una cita:** la 2.25 no lo decía aquí, pero el plan y su trazabilidad apoyaban en D‑036 el rechazo de un adjunto sin contenido; el apoyo es §8.4.7. Ninguna regla aprobada cambia. Quedan dos preguntas abiertas: 18B y 21F. M1.2.8 no se ha construido ni autorizado |
| 2.27 | 28/12/2026 | **Propuesta, sin aprobar.** Con la auditoría de ChatGPT sobre `bfba5d0`, §5.12 separa la regla base ya aprobada de lo que se propone. Quedan elegidas 18B y 21F, por encargo de Antonio ese día (D‑175): un adjunto de otro tamaño se tratará como alterado y no impedirá abrir la obra; las fechas propias del recurso siguen en día/mes/año. Mientras no se construya, el programa sigue rechazando la obra con un adjunto de otro tamaño. Ninguna regla aprobada cambia: RN‑57, RN‑07 a RN‑07e y §8.4.7 dicen lo mismo. M1.2.8 no se ha construido ni autorizado |
| 2.28 | 28/12/2026 | **Propuesta, sin aprobar.** Con la auditoría final de ChatGPT sobre `11ba4b4` (D‑176), §5.12 separa una definición de campo mal formada de un texto antiguo más largo que su límite, que se conserva y se lee; precisa los mensajes y las restricciones de un adjunto de otro tamaño o alterado, los porcentajes en columnas mixtas y la decisión 7; y clasifica como función nueva el aviso de repetidos, que no modifica RN‑57. 18B (b) y 21F (a) quedan como vigentes por instrucción de Antonio. Ninguna regla aprobada cambia. M1.2.8 no se ha autorizado ni construido |
| 2.29 | 28/12/2026 | **Aprobada.** Antonio autorizó las 30 decisiones de M1.2.8 y su construcción en `revision/m1.2.8` (D‑177). §5.12 pasa de propuestas a reglas, sin cambiar su contenido. `main` no cambia |
| 2.30 | 28/12/2026 | Construcción de M1.2.8, paso 2 (D‑178): §8.3 trae las columnas nuevas de `resource_field`, §8.4.7 los dos casos de adjuntos y §8.5 la migración 8 a 9 y 3 a 4. Ninguna regla cambia |
| 2.31 | 29/12/2026 | Decisiones de Antonio sobre el plan de M1.2.9 (D‑195). §15, criterio 8, dice en qué casos se exigen los 200 ms; el límite no cambia. §9.3 dice que no se ha probado con archivos en carpetas sincronizadas, de red o memorias. Ninguna otra regla cambia |
| 2.32 | 29/12/2026 | Paso 5 de M1.2.9 (D‑196 y D‑197). Entran RN‑07f y RN‑07g (lo que Excel cambia o deja mal al pegar) y RN‑72a (la obra que ya no está en su lugar), las tres autorizadas por Antonio. RN‑32a dice qué pasa al deshacer con dos familias del mismo nombre. §7.2 anota tres diferencias de los filtros con el manual. Ninguna regla de costos cambia |

## Índice

0. Fuentes y cómo se citan
1. Resumen ejecutivo
2. Alcance y límites de M1.2
3. Análisis del manual con referencias de páginas
4. Funcionamiento de los catálogos
5. Reglas de negocio
6. Flujos de usuario
7. Propuesta de interfaz
8. Modelo de datos
9. Arquitectura e integración con NEODAPUS
10. División de entregas M1.2.1 a M1.2.9
11. Estrategia de pruebas
12. Matriz de trazabilidad
13. Riesgos técnicos
14. Decisiones y dictámenes
15. Criterios generales para aprobar M1.2

Anexo A. Estado actual del código que toca M1.2
Anexo B. Campos de la ficha por tipo
Anexo C. Contradicciones encontradas en las revisiones y cómo se resolvieron

---

## 0. Fuentes y cómo se citan

### 0.1 Fuentes

| Fuente | Archivo en el canal | Qué es |
|---|---|---|
| Manual OPUS Presupuesto programable (2016), «M1» | `uploads/hearth/0ab51e00-e375-48b4-b088-371462abd506` (612 516 bytes); Antonio lo reenvió el 21/12/2026 como `M1.pdf.txt`, idéntico | Texto extraído del PDF |
| Manual OPUS M1, PDF original | `uploads/hearth/d208981c-30a9-4a19-8923-56e29437a9e2` (260 páginas, con sus figuras) | Revisado visualmente por Antonio el 21/12/2026 y comparado con este documento el 24/12/2026 (ver 0.2) |
| Novedades OPUS 27 (folleto) | `uploads/hearth/6cf30b9a-1139-4ad0-acf7-1cf75fa37031` (PDF de 31 páginas) | PDF real |
| Capturas de OPUS 27 que mandó Antonio | `uploads/hearth/*.png` | Usadas en M1.0 (`docs/UI_UX_M1.md` §3.8 y §3.9) |
| Código y documentos de NEODAPUS | repositorio en `e4d6443` | Estado real del repositorio |

### 0.2 Revisión del PDF original y numeración de páginas

- **Revisión visual del PDF original (DP‑16, realizada).** Antonio revisó el
  `M1.pdf` original el 21/12/2026, incluidas las pantallas que no se podían ver
  en el texto, en estos apartados: clasificación y alta de recursos (págs.
  impresas 54–60), F5 y parámetros de búsqueda (62–65), monedas (46–48),
  catálogo de familias (116–117), homologación (117–118), matrices donde se usa
  (120), archivos adjuntos (121), catálogo de referencia (146–147) y fichas y
  fórmulas de recursos (71–86). Sus dictámenes (§14) incorporan esa revisión.
- **Comparación de las citas con el PDF original (24/12/2026, D‑089).** Las
  revisiones 1 a 2.5 se escribieron con el texto extraído, sin ver las figuras.
  Para la 2.6 se abrieron como imagen las páginas impresas 10, 11, 29, 30, 34 a
  38, 44 a 49, 52, 54 a 87, 94 a 97, 100, 115 a 121, 127, 128, 135, 146, 147 y 237 a
  243, y las páginas 13, 20 y 23 a 28 del folleto de OPUS 27. Cuando una
  afirmación sale de una figura y no del texto, se dice.
- **Numeración.** Las citas usan la **página impresa** del manual (el número
  del encabezado «Manual OPUS Presupuesto programable N»). La página del PDF es
  la impresa + 2 en todas las páginas abiertas. La matriz de trazabilidad (§12)
  da ambos números: `60 (62)`.
- **Páginas citadas sin abrir su figura.** De los apartados del FASAR (págs. 88
  a 93) y del análisis de costo horario (98, 99 y 101 a 114) solo se leyó el
  texto extraído. Son de M1.4 y M1.5; ninguna regla de M1.2 se apoya en ellas.
- **Color de un campo en una figura.** El manual no explica qué significa que un
  campo de una ficha aparezca en gris. Aquí se anota como «aparece en gris» y no
  como una regla.

### 0.3 Qué se leyó del manual

Se leyó el índice completo (págs. 2–8) y, completos, estos apartados:

| Apartado | Páginas impresas |
|---|---|
| Novedades de la versión 2016 que tocan recursos | 10–11 |
| 2.2.4 Explorador de vistas (grupo Insumos) | 29–30 |
| 2.2.7.1 Columnas, columnas calculadas y campos personalizados | 32–38 |
| 3.1.2.1 Parámetros del proyecto: decimales y monedas | 44–49 |
| 3.1.3.4 Desglose de un concepto (alta de recursos por clave) | 54–55 |
| 3.2 Clasificación de los recursos | 56–58 |
| 3.3 Relación concepto–matriz | 58–59 |
| 3.4 Catálogos de recursos (3.4.1 a 3.4.12) | 60–86 |
| 3.5.1–3.5.5 FASAR (lo que toca a la ficha) y recursos tipo porcentaje | 87–95 |
| 3.5.6 Temas particulares del equipo | 96–100 |
| 3.6 Herramientas generales de los recursos (3.6.1 a 3.6.7) | 116–121 |
| 3.6.8.4 Importación de datos de Excel (campos de recursos) | 127–128 |
| 3.5.7 (sic) Explosión de insumos | 135 |
| 3.8.5.1 Catálogo de referencia | 146–147 |
| 7.3 Presupuestos en dos monedas (fórmulas por moneda e índices) | 237–240 |
| 7.4 Actualización de precios y fechas | 241–243 |

El resto del manual se revisó por referencias cruzadas (raíces «provee»,
«cotiza», «famil», «homolog», «depur», «adjunt», «histor», «referencia», «F5»,
«campos», «elimin», «activo», «moneda», «fórmula», «fecha»). **Hallazgo
negativo:** el manual de M1 no documenta historial de precios, varias
cotizaciones por recurso, comparativo de proveedores, tratamiento de IVA en
cotizaciones ni estado activo/inactivo de un recurso. Lo que NEODAPUS hace en
esos temas es propio [P].

Del folleto de OPUS 27 se usaron sus páginas 4, 10–14, 20–21 y 23–28 (páginas
del PDF del folleto).

### 0.4 Clasificación obligatoria de cada hallazgo

- **[D] Documentado**: lo dice el manual (o el folleto) en la página citada.
- **[R] Deducido**: se infiere de un ejemplo o comportamiento documentado; se
  explica de qué.
- **[P] Propuesta NEODAPUS**: decisión de diseño propia. No es comportamiento
  de OPUS.
- **[A] Dictamen**: decisión de Antonio del 21/12/2026 (§14). Un dictamen
  convierte una propuesta en decisión del proyecto, no en comportamiento
  documentado de OPUS.

Sala limpia: se describe *qué hace* OPUS en palabras propias; no se copian
textos extensos, pantallas, nombres internos ni recursos del manual.

---

## 1. Resumen ejecutivo

**Qué es M1.2.** La etapa que convierte los catálogos de recursos, hoy de solo
consulta, en un sistema completo: alta, edición, baja segura, estados,
familias y subfamilias, búsqueda e inserción con F5, tres monedas con su
conversión, fórmulas de costo de los recursos, proveedores, historial de
precios, cotizaciones con o sin IVA, duplicados y homologación, consulta de
utilización preparada para M1.3, archivos adjuntos, campos personalizados del
catálogo y una biblioteca de referencia independiente.

**Cómo lo hace OPUS (según el manual).** Los recursos se guardan en catálogos
por naturaleza dentro de cada obra [D p. 60]; son ocho naturalezas [D p.
57–58]; un recurso puede ser simple o compuesto [D p. 56]. Las familias tienen
dos niveles [D p. 116]. F5 cambia según desde dónde se llama y busca en otras
obras [D p. 62–65]. La reutilización entre obras se hace con un catálogo de
referencia, que es una obra designada [D p. 55, 146–147]. El costo de un
recurso tiene una parte en moneda nacional y otra en extranjera que se
convierten a la moneda de la obra con un tipo de cambio expresado al revés de
lo habitual [D p. 46–48], y cada parte pasa por una fórmula de su naturaleza o
del propio recurso [D p. 71–86, 237–239]. Las herramientas generales son
depurar, homologar, insertar componente, cambiar familia, matrices donde se
usa y adjuntar archivo [D p. 116–121].

**Qué se decidió [A].**

1. **Modelo híbrido.** Cada obra conserva sus recursos y precios dentro de su
   `.neodapus`; aparte hay bibliotecas de referencia en archivos
   **`.neodapuslib`** (tipo interno `library`; la obra es `project`), de las
   que se copian recursos. La biblioteca nunca cambia una obra sin
   comparación, selección y confirmación, y la obra funciona sin la
   biblioteca.
2. **Ocho naturalezas** (las de `ResourceKind`, sin cambiar claves
   guardadas). Básicos como auxiliares o compuestos; subcontratos, acarreos y
   destajos como subtipos de Trabajos; conceptos de referencia como matrices
   reutilizables de la biblioteca.
3. **Clave única por naturaleza**, no en toda la obra. Las repeticiones
   heredadas abren como advertencia y no se pueden crear nuevas. Lo garantizan
   el dominio y SQLite: índice único parcial, triggers y una función de
   normalización registrada en cada conexión (§8.4).
4. **Tres monedas** desde M1.2: obra, nacional y extranjera, con
   `Costo base = Costo nacional / TC_N + Costo extranjero / TC_E`, donde cada
   TC son unidades de esa moneda por una unidad de la moneda de la obra. Para
   el costo final, cada parte se convierte primero, luego pasa por su fórmula
   y al final se suman [D p. 237–238].
5. **Fórmulas de costo de los recursos** en M1.2: generales por naturaleza y
   moneda, particulares por recurso, índices 1–3 y 4–6, motor seguro.
6. **Cotizaciones con o sin IVA**, con la tasa capturada (nunca supuesta) y
   comparación sobre una base sin IVA.
7. **La eliminación protege la historia**: un recurso que ha tenido más de un precio (RN‑44), con
   cotizaciones, adjuntos o que aparezca en cualquier registro de homologación
   (aunque esté revertida) se desactiva; con usos se bloquea; homologado se
   conserva. SQLite lo garantiza también. No hay purga en M1.2.
8. **«Matrices donde se usa»**: M1.2 deja el contrato, el panel y la
   navegación con una fuente de usos simulada; los usos reales llegan con
   M1.3.

**Entregas.** Nueve entregas pequeñas y secuenciales (§10): se agregó una
para monedas y fórmulas, y la integración final pasó a M1.2.9.

**Decisiones nuevas, ya aprobadas** (§14.2): al aplicar los dictámenes salieron
dos puntos más, que Antonio aprobó el 21/12/2026: SHA‑256 con el crate `sha2`
para el hash de los adjuntos (DP‑17) y el reemplazo del campo «Tipo de cambio»
de Datos de la obra de M1.0/M1.1 por la configuración de tres monedas (DP‑18).
Con eso no quedaba ninguna decisión de diseño pendiente al 21/12/2026. Las que surgieron al
programar M1.2.3 (ficha de matriz, ceros heredados de M1.1, Año y Ubicación actual) las
definió Antonio el 24/12/2026; están en `ENTREGA_M1.2.3.md` §11.3.

---

## 2. Alcance y límites de M1.2

### 2.1 Entra en M1.2

| Área | Contenido |
|---|---|
| Archivos | Obra `.neodapus` (tipo `project`) con migración 5; biblioteca `.neodapuslib` (tipo `library`) con su propio esquema que reutiliza las tablas de catálogo; validación del tipo al abrir |
| Ficha de recurso | Campos generales y particulares por tipo (Anexo B), validación, alta, edición, baja segura, activar/desactivar, deshacer |
| Monedas | Moneda de la obra, nacional y extranjera, con nombre, símbolo, abreviatura, fracción y factor; costo nacional y extranjero por recurso; costo base en moneda de la obra |
| Fórmulas de costo | Fórmulas generales por naturaleza y moneda; fórmulas particulares por recurso; índices 1–6; validación, evaluación y errores; costo final |
| Vistas | «Todos los insumos» y los ocho catálogos, con columnas por tipo, filtros, orden, agrupación, edición en celda, copiar y pegar con Excel |
| Clasificación | Familias y subfamilias compartidas por todos los tipos |
| Búsqueda | Buscador de recursos: componente común; F5 contextual en las vistas de catálogo; fuentes: obra, biblioteca activa y otras obras en solo lectura |
| Biblioteca | Crear, registrar varias, elegir la activa, copiar a la obra con liga de origen, comparar y actualizar con selección y confirmación, enviar de la obra a la biblioteca |
| Precios | Precio vigente con fecha; historial con las monedas y factores usados |
| Proveedores y cotizaciones | Proveedores; cotizaciones con o sin IVA; precio comparable sin IVA; comparativo; aplicar como vigente |
| Calidad del catálogo | Duplicados posibles, homologación reversible, depuración que solo elimina recursos sin información relacionada |
| Utilización | Contrato de consulta, panel, navegación y fuente simulada para pruebas; sin usos reales hasta M1.3 |
| Adjuntos | Dentro del archivo, con límites, hash de integridad, control de tipo y apertura segura |
| Campos personalizados del catálogo | Definición por tipo o para todos, valores, importar de otra obra o biblioteca |

### 2.2 No entra en M1.2 (y en qué etapa va)

| Tema | Por qué | Etapa |
|---|---|---|
| Composición de compuestos (desglose de matrices, auxiliares y básicos), rendimientos, cálculo de recursos porcentuales, explosión con cantidades | Motor de matrices | M1.3 |
| Usos reales en matrices y conceptos («Matrices donde se usa» con datos reales, cantidades, rendimientos, totales, navegación a matrices, edición desde el panel [D p. 10]) | Necesita la composición | M1.3 |
| Insertar componente en varias matrices [D p. 118–119] | Necesita la composición | M1.3 |
| Cantidad por expresión en materiales («Edición de cantidad en base a expresión» [D p. 72]) | Da la cantidad del recurso en los desgloses, que necesitan la composición (D‑096) | M1.3 |
| Peso en mano de obra y en fletes, «parámetro no aplicable» [D p. 74 y 84] | Solo importa al sumar el peso de la explosión (H‑13, D‑099) | M1.3 |
| F5 desde la hoja de presupuesto y desde el desglose | Necesita matrices | M1.3 |
| FASAR, salario real, factor de salario gravable, cuadrillas | Motor de mano de obra. Hasta entonces el costo final sale del salario base y la interfaz lo dice (H‑15, D‑098) | M1.4 |
| Análisis de costo horario, reserva y espera | Motor de maquinaria | M1.5 |
| Fórmulas que dependen de escalatorias, sobrecostos o del cálculo del PU (pie de precios, variables de sobrecosto [D p. 49]) | Sistemas de etapas posteriores | M1.6, M1.9, M2 |
| Presupuesto completo en dos monedas: pie de precios en dos partes, importes y reportes en ambas [D p. 49, 237–240] | Ya asignado en el roadmap | M1.9 |
| Actualizar precios en masa por porcentaje o desde otra obra [D p. 241–243] | Ya asignado en el roadmap; M1.2 deja historial y comparación | M1.9 |
| Importar y exportar con Excel por archivo (Liga Office) | Crate `neodapus-io` | M1.9 |
| Conversión entre unidades (para homologar unidades distintas) | Requiere un sistema de unidades y equivalencias [A DP‑6] | Futura, sin fecha |
| Purga irreversible de historial, cotizaciones o adjuntos | Protección de la historia [A DP‑15] | Fuera de M1.2; operación administrativa futura |
| Catálogo en línea del fabricante (ECOSTOS [D p. 65]) | NEODAPUS es local | Fuera de alcance |
| Compras: requisiciones, órdenes, comparativos de compra | En OPUS 27 es el Módulo 3 [D folleto p. 23–28] | M3 |

### 2.3 Lo que M1.2 no puede cambiar y los dos cambios aprobados

- El funcionamiento aprobado de M1.1 (hoja, versiones, campos de la hoja,
  respaldos, búsqueda global).
- Las obras de esquema 1 a 4 abren sin pérdida y con el mismo costo directo.
- El precio provisional de la luminaria IL‑01 y los datos de aceptación del
  Mini Súper.
- **Dos cambios aprobados a comportamientos existentes:** F5 en las vistas de
  catálogo (DP‑9) y el reemplazo del campo «Tipo de cambio» de Datos de la obra
  por la configuración de tres monedas, que invierte el sentido del factor
  (DP‑18). Ninguno cambia importes: hoy ningún cálculo usa el tipo de cambio.

---

## 3. Análisis del manual con referencias de páginas

Páginas impresas del manual de OPUS 2016 salvo que diga «folleto». Para la
página del PDF, sumar 2 (§0.2).

### 3.1 Dónde viven los recursos

- [D p. 60] Los recursos se almacenan en sus catálogos según su naturaleza al
  crearse durante la presupuestación, y se dan de alta de cuatro formas:
  copiándolos de otra obra con F5, creándolos en el desglose de matrices,
  creándolos en los catálogos, o desde el portapapeles o la liga con Office.
- [D p. 55] Al capturar la clave de un recurso en el desglose, OPUS la busca en
  la obra; si no está, en el catálogo de referencia; si no está en ninguno,
  abre el alta. Si está en el de referencia, lo copia a la obra [D p. 147]. En
  el filtro «Todos» pide además el tipo antes de buscar.
- [D p. 55] Cada recurso nuevo se crea en la obra y también en el catálogo de
  referencia, si así se configuró.
- [D p. 146–147] El catálogo de referencia reúne materiales, mano de obra,
  equipo, herramienta, auxiliares y matrices; se designa en la configuración
  general del sistema y se puede cambiar. Al pegar o teclear una clave de
  concepto que existe en él, OPUS inserta el concepto con su análisis. Hay una
  opción para agregar ahí los insumos nuevos. El usuario debe mantener sus
  precios al día porque de ahí se copian.
- [R] En OPUS el catálogo es de la obra; la reutilización entre obras es por
  copia, y lo copiado es un recurso propio de la obra.
- [D p. 65] La ventana F5 elige en qué catálogos buscar: las obras abiertas
  alguna vez y un catálogo en línea; los resultados traen la columna
  «Proyecto».
- [D folleto p. 20] En OPUS 27, el catálogo de contratistas se actualiza «en
  doble vía» entre la obra y el catálogo general, y antes de aceptar se
  muestran los registros modificados.

### 3.2 Naturalezas (tipos) de recurso

- [D p. 56] Simple (su costo se define directamente) o compuesto (su costo es
  la suma de los importes de otros).
- [D p. 57–58] Ocho naturalezas: material, mano de obra, herramienta, equipo,
  matriz, auxiliar, flete y trabajo. [D p. 58, figura] El esquema
  del capítulo lista las mismas ocho.
- [D p. 30] El explorador de vistas muestra bajo Insumos: Todos y los ocho
  catálogos.
- [D p. 71, 73, 79, 83, 85] Materiales, mano de obra, auxiliares, fletes y
  trabajos tienen la casilla «insumo compuesto». [D p. 75] En herramienta la
  casilla dice «(Sin efecto)», aunque la pág. 57 afirma que «cualquier recurso se
  puede componer de los otros» y su figura incluye la herramienta. [D p. 82] Las
  matrices siempre se crean como compuestas.
- [D p. 77] La columna «C» de la lista de equipo distingue costo horario
  («H»), compuesto («+») o renta (en blanco); la ficha que muestra la figura no
  trae la casilla «insumo compuesto». [D p.
  78] El de renta solo pide su costo por hora. [D p. 96] El costo horario lleva
  cargos fijos, consumos y operación (M1.5).
- [D p. 86] Tipo de trabajo: subcontrato (incluye todos los recursos), acarreo
  o destajo (solo la ejecución).
- [D p. 72] Tipo de material: de consumo (auxiliar, como cimbras) o de
  instalación permanente.
- [D p. 76] Tipo de factor de la herramienta: estándar (se puede aplicar a
  cualquier recurso), herramienta de mano o equipo de seguridad; estos dos, como
  porcentaje de la mano de obra de la matriz.
- [D p. 95] Recursos tipo porcentaje: su costo es la suma de otros de la
  matriz; la unidad lo indica: `(%)mo`, `(%)m`, `(%)e`, `(%)he`; la cantidad es
  la fracción (0.03 = 3 %). [D p. 75] La herramienta suele llevar `(%)mo`.
- [D p. 10] La versión 2016 marca con «H» el equipo costo horario y admite en
  «otros consumos» del equipo un tipo «contrato». [R] No tiene catálogo propio.
- [R] «Básico» no es un tipo en el manual; en el oficio es un compuesto
  intermedio (mortero, concreto, cuadrilla), que OPUS resuelve con auxiliares o
  con la casilla «compuesto» [D p. 94: las cuadrillas, que son mano de obra
  compuesta, suman los recursos que las componen].

### 3.3 Ficha del recurso

Común a todos los tipos [D p. 71–86; cada catálogo repite las definiciones, y
aquí se anotan las diferencias]:

- Clave, tipo (solo se muestra, no se captura), insumo compuesto, unidad, fecha
  (la ficha dice «Fecha de creación»; la columna de la lista, «Fecha de creación o
  actualización»), clave de usuario (clave alterna para
  estandarizar entre proyectos), familia, subfamilia, descripción.
- **Costos** [D p. 71 y 72]: costo unitario en moneda nacional (M.N.), costo
  unitario en moneda extranjera (M.E.), **costo base** (suma de ambos
  convertida a la moneda de la obra) y **costo final** (costo total en moneda de
  la obra aplicando las fórmulas, si las hay).
- **Datos adicionales** [D p. 72]: peso (kg por unidad, para el peso total en
  la explosión; «parámetro no aplicable» en mano de obra [p. 74] y en fletes
  [p. 84]), índice INEGI (clasificación oficial, para escalatorias),
  comentarios (características o especificaciones).
- **Fórmulas** [D p. 72 y repetido en cada catálogo]: fórmula de naturaleza en
  M.N. y en M.E. (definida en la configuración general del proyecto para todos
  los recursos de ese tipo) y fórmula del recurso en M.N. y en M.E. (si se
  define, invalida la general).
- **Índices** [D p. 72]: índices 1 a 3, numéricos, para las fórmulas en moneda
  nacional; índices 4 a 6, numéricos, para las fórmulas en moneda extranjera.
- [D p. 72, solo en materiales] «Edición de cantidad en base a expresión»: usa
  las variables de los números generadores en fórmulas que dan la cantidad del
  recurso en los desgloses. Una nota la destina a usos «fuera del ámbito de la
  construcción». No se relaciona con los índices. (M1.3.)

Particulares [D]: materiales (p. 71–72): proveedor, marca, país, origen
nacional o extranjero, tipo de material. Mano de obra (p. 73–74): unidad
normalmente jornada; salario nominal en M.N. y M.E.; casilla del FASAR; salario
real (nominal por FASAR) y final; su fórmula actúa sobre el salario real; [D p. 10] factor de demanda, salario tabulado y factor de salario
gravable. Herramienta (p. 75–76): unidad normalmente `(%)mo`; los cuatro costos
«(Sin efecto)»; tipo de factor. Equipo (p. 77–78): tipo; unidad normalmente hora;
propiedad (propio, rentado, rentado a compra), procedencia, marca, modelo,
placas, número de serie, país, uso actual, capacidad, vida útil y propietario
(«Proveedor del equipo»); Año y Ubicación actual solo están en la figura;
[D p. 10] campos definidos por el usuario. Auxiliares, matrices y fletes (p.
79–84): solo los comunes. Trabajos (p. 85–86): tipo de trabajo.

**Qué se captura en la ficha de matriz: sin cambios hasta M1.3 (24/12/2026, D‑084, D‑089 y
D‑095).**
Se volvió a revisar la pág. 82 en el PDF original y se comparó con las demás páginas
que tratan de matrices, costos y fórmulas. NEODAPUS conserva la ficha como estaba
(costos, fórmulas e índices se pueden capturar) por decisión de Antonio.

*Documentado en el manual:*

- El costo de una matriz sale de su análisis: compuesto es el recurso «cuyo costo se
  define por la suma de los importes de otros» (pág. 56); la matriz «aporta su costo
  directo derivado de la suma de los importes del análisis» (pág. 57); cantidad por
  costo de cada recurso determina «el costo unitario de la matriz» (pág. 58).
- «Las matrices siempre se crean como un recurso compuesto» (pág. 82, nota).
- El texto de la ficha define los cuatro costos (págs. 81 y 82), las fórmulas de
  naturaleza «para todas las matrices del proyecto», las fórmulas para costo en M.N. y
  M.E. «sólo para el recurso en cuestión», que invalidan la general, y los índices 1 a 6
  que «pueden utilizarse en las fórmulas» (pág. 82). Es el mismo texto de las demás
  naturalezas.
- La configuración de fórmulas por naturaleza tiene un renglón «Matriz» (pág. 238,
  figura).
- Las figuras de la ficha son de la ventana «[Insertar] - Matriz CONCRETO». En ellas
  aparecen en gris y en cero los cuatro costos (pág. 81), las cuatro fórmulas y los seis
  índices (pág. 82). Peso, Índice INEGI y Comentarios aparecen en blanco.
- Las ventanas de modificación «son idénticas a las ventanas de captura en la
  inserción» (pág. 62).

*Contradictorio o ambiguo:*

- **Texto contra figura en la pág. 82.** Es la contradicción principal:

  | Dato | Texto | Figura |
  |---|---|---|
  | Fórmula para costo en M.N. y en M.E. | «sólo para el recurso en cuestión»; «si se define, invalida la fórmula general» | En gris y vacías |
  | Índices 1 a 6 | «Campos numéricos, que pueden utilizarse en las fórmulas» | En gris, en 0.00 |
  | Fórmula de naturaleza en M.N. y en M.E. | «especificada en la configuración general» | En gris y vacías. No se contradicen: se capturan en otra ventana |

  Si el gris quiere decir deshabilitado, el texto describe datos que ahí no se pueden
  definir. El manual no lo aclara.
- La pág. 238 dice que los índices «se pueden capturar directamente en cada recurso» en
  la ventana de modificación, y la 239, que la fórmula general se sustituye por la
  particular «en la ventana de modificación de cada recurso». Con la pág. 62 (ventanas
  idénticas) y la figura de la 82, en una matriz no se podría.
- La pág. 238 da a la naturaleza Matriz fórmulas generales, y la 239 relaciona los campos
  por moneda y sus fórmulas con los recursos «considerados como simples».
- Las demás fichas no siguen un mismo patrón: en el auxiliar sin marcar como compuesto
  los costos, las fórmulas del recurso y los índices aparecen en blanco (págs. 79 y 80); en el equipo de costo
  horario, los costos y las fórmulas del recurso en gris y los índices en blanco (págs.
  77 y 78).

*No se puede determinar con el manual:*

- Qué significa el gris en esos campos. La pág. 34 advierte que en otra ventana el gris
  no quiere decir deshabilitado, pero habla de la lista de columnas, no de las fichas.
- Si los campos cambian cuando la matriz ya tiene análisis: no hay ninguna figura de esa
  ventana.
- Si la fórmula general de Matriz, la fórmula del recurso o los índices se aplican al
  costo que sale del análisis, y en qué orden.
- Si el gris de los costos impide capturarlos o solo indica que el análisis está vacío.

*Decisión de Antonio (D‑095):* la ficha se mantiene sin cambios; ni su estructura ni sus
campos se modifican hasta M1.3. En M1.3 habrá que resolver dos preguntas separadas:

1. **El costo nacional y el extranjero** (el base y el final se calculan). El manual sí dice
   de dónde sale el costo (del análisis) y la figura los muestra en gris, pero el análisis
   no existe hasta M1.3. Hasta entonces se siguen capturando.
2. **Las fórmulas del recurso y los índices.** Aquí el manual se contradice, y ninguna
   opción se puede presentar como comportamiento confirmado de OPUS: abiertos, como el
   texto, o deshabilitados, como la figura.

*Evidencia pendiente:* una captura de OPUS de la opción Modificar en una matriz ya
analizada, con sus dos pestañas. Hasta tenerla, la contradicción de la pág. 82 sigue sin
resolverse, y que falte no autoriza a cambiar el diseño.

### 3.4 Monedas y tipo de cambio

- [D p. 46] Los recursos pueden tener su costo en dos monedas distintas, o en
  una sola «si una de las dos es cero»; las partes en cada moneda se convierten siempre a una tercera, la
  **moneda de la obra**. En todo OPUS se pueden mostrar los costos en las tres
  monedas: nacional, extranjera y de la obra.
- [D p. 47] Cada moneda tiene nombre, símbolo, abreviatura y fracción
  monetaria (para los importes en letra). Por omisión la moneda de la obra es
  igual a la nacional; la nacional tiene un factor de conversión a la moneda de
  la obra; la extranjera también, y por omisión aparece «dólares».
- [D p. 48] **El tipo de cambio se captura al revés de lo habitual**: no los
  pesos que equivalen a un dólar, sino los dólares que equivalen a un peso.
  [D p. 47, 48 y 237, figuras] Cada factor son «cuántas unidades» de esa moneda
  «equivalen a una unidad de moneda de la obra». [R] Por eso, para convertir a la
  moneda de la obra se **divide** entre el factor.
- [D p. 48 y 49] El pie de precios se aplica en una sola moneda (la de la obra) o en
  dos (nacional y extranjera); esto último es del presupuesto en dos monedas
  (M1.9).
- [D p. 237–238] En la configuración del proyecto, las monedas nacional y
  extranjera llevan su tipo de cambio respecto a la moneda de la obra. Las
  partes del costo de un recurso en cada moneda se convierten a la moneda de la
  obra; a cada parte se le aplica una fórmula, y sumadas dan el costo final. El
  orden y las variables de esas fórmulas se analizan en §3.5.
- [D p. 240 y 241] Las monedas se pueden nombrar y presentar; el presupuesto
  se puede ver en moneda de la obra o en sus partes nacional y extranjera.
- [P] **El tipo de cambio se captura a mano**, en la misma dirección que en OPUS.
  El programa no lo consulta en Banxico ni en otro servicio, y no necesita
  internet. Es la decisión definitiva de Antonio (25/12/2026, D‑148).

### 3.5 Fórmulas de costo de los recursos

Esta sección separa cuatro cosas: lo que dice el texto del manual, lo que
muestran sus pantallas, lo que se deduce y lo que decide NEODAPUS. Las citas
se compararon con las páginas del PDF original (§0.2).

**a) Lo que dice el texto del manual**

- [D p. 238] Hay fórmulas generales por naturaleza (materiales, mano de obra,
  equipo, etc.), una para la parte en moneda nacional y otra para la
  extranjera, en la configuración de fórmulas del proyecto.
- [D p. 238] Orden: «cada parte es convertida en moneda de la obra (según se
  define en la configuración del proyecto), y a su vez se les aplica a cada
  parte una fórmula, y sumados da como resultado un costo final».
- [D p. 238] «Las fórmulas se aplican a cada moneda convertida a moneda de la
  obra, y estas obedecen a la configuración de fórmulas según la naturaleza».
- [D p. 238] Variables de la fórmula nacional: «El costo en moneda nacional.
  Tres índices para la moneda nacional».
- [D p. 238] Variables de la fórmula extranjera: «El costo en moneda nacional.
  Tres índices para moneda extranjera». El texto dice «moneda nacional» también
  aquí.
- [D p. 238] Los índices «no son otra cosa que, tres variables que se pueden
  capturar directamente en cada recurso, a través de la ventana de modificación, en
  la pestaña Datos adicionales».
- [D p. 239] Costo M.N.: costo unitario en moneda nacional; Costo M.E.: costo
  unitario en moneda extranjera; Costo base: «costo resultado de la suma de sus
  costos en moneda nacional y extranjera convertido a moneda de la obra»; Costo
  final: «costo total en moneda de la obra, aplicando las fórmulas de los datos
  adicionales (si las hubiera)».
- [D p. 239] Fórmula de naturaleza en M.N.: «Fórmula especificada en la
  configuración general para el cálculo del costo en moneda nacional, para todos los
  materiales del proyecto»; en M.E., lo mismo para la moneda extranjera. Fórmula para costo en M.N. (y en
  M.E.) «sólo para el recurso en cuestión (esta fórmula si se define, invalida
  la fórmula general)». Lo mismo en cada catálogo [D p. 72 y siguientes].
- [D p. 72] «Índice 1 al 3. Campos numéricos que pueden utilizarse en las
  fórmulas para moneda nacional.» «Índice 4 al 6. Campos numéricos que pueden
  utilizarse en las fórmulas para moneda extranjera.» La frase sobre la «cantidad»
  del recurso en los desgloses, que el texto extraído mezclaba con estas, es de otro
  dato de la misma página («Edición de cantidad en base a expresión», §3.3).
- [D p. 46–48] Las partes se convierten siempre a la moneda de la obra; por
  omisión, la moneda de la obra es la nacional; el factor se divide (§3.4).

**b) Lo que muestran las figuras** (págs. 237 a 239)

- Pág. 237: un diagrama con el orden del cálculo. «Costo MN» y «Costo ME» entran a
  la conversión a moneda de la obra; de ahí salen el «Costo base» y las dos fórmulas
  de naturaleza, y las dos fórmulas llegan al «Costo final». Los rótulos de las
  fórmulas nombran sus entradas: «(CostoMNMo)» la nacional y «(CostoMEMo)» la
  extranjera.
- Pág. 238: la configuración por naturaleza, con una columna de fórmula por moneda y
  los renglones Material, Mano de obra, Herramienta, Costo renta de equipo, Auxiliar,
  Matriz, Flete y Trabajo. No aparece un renglón de equipo de costo horario. El botón de
  tres puntos abre un generador de expresiones; para la moneda nacional ofrece el costo
  en moneda nacional y los índices 1 a 3.
- Pág. 239: los rótulos «Índices (1 al 3) para moneda nacional», «Fórmula particular
  para moneda nacional», «Fórmula general para moneda nacional», «Índices (4 al 6) para
  moneda extranjera», «Fórmula particular para moneda extranjera» y «Fórmula general
  para moneda extranjera».
- Ninguna figura trae un ejemplo numérico.

**c) Lo que se deduce [R]**

- El orden es: convertir cada parte a la moneda de la obra, aplicar a cada
  parte su fórmula y sumar. Lo dicen dos frases de la pág. 238 y el diagrama de la
  237 [D]; ninguna otra página lo contradice. La revisión 2.1 dedujo lo contrario a partir de los nombres de
  las variables; esa deducción se retira (Anexo C, C19).
- «El costo en moneda nacional» como variable de la fórmula extranjera admite
  dos lecturas, y ninguna exige suponer una errata:
  1. Es la parte extranjera ya convertida. Por omisión la moneda de la obra es
     la nacional [D p. 47]; en ese caso, la parte extranjera convertida está,
     literalmente, en moneda nacional. Esta lectura concuerda con «se aplican a
     cada moneda convertida a moneda de la obra» y con el rótulo «(CostoMEMo)» del
     diagrama de la pág. 237.
  2. La fórmula extranjera puede leer también el costo de la parte nacional.
  El manual no trae un ejemplo que distinga una de otra. Ambas son compatibles
  con el orden «convertir y luego aplicar».
- Los índices 4–6 son variables de la fórmula extranjera [D p. 72, 238 y 239].
  El manual no los relaciona con la cantidad del recurso en los desgloses.
- Solo una fórmula de la forma `k × costo` da lo mismo en los dos órdenes. Con
  una constante, `max`, `min` o `redondear`, el resultado cambia según se
  aplique antes o después de convertir (ejemplo en §4.3), así que el orden no
  es un detalle.

**d) Lo que decide NEODAPUS [P, dentro de DP‑10 y DP‑11]**

- Se sigue la pág. 238 al pie de la letra: primero se convierte, después se
  aplica la fórmula de cada parte y al final se suman (§4.3, RN‑15).
- Cada fórmula se evalúa en moneda de la obra. Su variable `costo` es su
  propia parte ya convertida (lectura 1). La fórmula extranjera recibe además
  `costo_nacional`, la parte nacional ya convertida, para cubrir la lectura 2
  sin obligar a nadie a usarla (RN‑23). Las constantes escritas en una fórmula
  están en moneda de la obra.
- Si se define, la fórmula particular del recurso sustituye a la general de su
  naturaleza para esa parte [D p. 72, 239].
- [D p. 49] Las fórmulas del pie de precios y de sobrecostos son otras (usan
  variables de sobrecosto) y no son de M1.2.

### 3.6 Operaciones de los catálogos

- [D p. 60] Herramientas en las pestañas «Principal» y «Herramientas» del menú
  de catálogos.
- [D p. 60] Portapapeles: copiar renglones; pegar da de alta en la vista lo que
  viene del portapapeles; si lo pegado no trae la clave, solo actualiza las
  columnas adyacentes [R: del renglón donde se pega]; si se pega en «Todos»,
  pide el tipo; las columnas deben corresponder en orden a las de la vista.
- [D p. 61] Agregar elemento en la vista activa; en «Todos» pregunta primero el
  tipo. La ventana de inserción pide la clave o trae un recurso existente con
  el botón de catálogo (búsqueda como F5 sobre el catálogo del tipo).
- [D p. 62] Modificar con las mismas ventanas que la inserción; Desglosar solo
  compuestos; **Eliminar borra el recurso seleccionado después de confirmar**.
  [R] El manual no dice qué pasa si está en uso.

### 3.7 Búsqueda F5 y búsqueda en la vista

- [D p. 62] F5 o menú contextual; su comportamiento depende del lugar desde
  donde se llama; desde la hoja busca matrices.
- [D p. 63–65] Parámetros: palabras; campo (descripción por omisión, clave, o
  clave y descripción); al inicio o en cualquier lugar; todas las palabras o al
  menos una; catálogos a consultar.
- [D p. 65] Resultados ordenables y filtrables, con la columna «Proyecto».
  [D p. 63 y 64] Selección múltiple, doble clic o arrastrar.
- [D p. 65] Desde la hoja: agregar, reemplazar matriz, o reemplazar matriz,
  descripción y unidad. Desde F5 se puede desglosar una matriz y pasar
  componentes al desglose actual [D p. 10 y 64]. (M1.3.)
- [D p. 66] Búsqueda directa en la vista por columna, al inicio o dentro.
- [D p. 66–70] Agrupar arrastrando encabezados, ordenar por varias columnas
  (Mayús+clic), filtros automáticos y editor de filtros con operadores
  combinados con Y / O.

### 3.8 Familias y subfamilias

- [D p. 116–117] Catálogo de familias especial, abierto desde su ventana: agregar
  familia, eliminar familia con sus subfamilias, agregar y eliminar subfamilia;
  lista de familias y de subfamilias de la seleccionada.
- [D p. 117] Columnas Familia y Subfamilia en todas las vistas; se recomienda
  asignarlas al dar de alta.
- [D p. 119] Cambiar familia/subfamilia de uno o varios recursos.
- [R] Dos niveles fijos; un solo catálogo de familias para todos los tipos.
- [R] El manual no dice qué pasa con los recursos de una familia eliminada.

### 3.9 Depurar, homologar, insertar componente

- [D p. 117] Depurar: elimina los recursos que no intervienen en la hoja de
  presupuesto; se aplica a todos los catálogos. [D p. 40] También está como icono
  en la ventana Auditoría, que busca errores u omisiones.
- [D p. 117–118] Homologar claves: elegir entre recursos semejantes el que se
  conserva, que sustituye a los demás donde aparezcan; el manual advierte que
  unidades distintas dan cálculos erróneos de rendimientos y cantidades y
  sugiere considerar las fechas para elegir.
- [D p. 118–119] Insertar componente en las matrices de los tipos elegidos
  (M1.3).

### 3.10 Matrices donde se usa

- [D p. 120] Debajo del recurso, la lista de matrices que lo contienen: C
  (identificador de recurso compuesto, «+»), clave, tipo, descripción y unidad de la
  matriz, cantidad, rendimiento y total; se puede seguir hacia arriba y navegar. Tipo
  sale en la figura de la página, no en su tabla de columnas. [D p. 10] Desde 2016 se editan cantidad,
  rendimiento y total en esa vista.

### 3.11 Adjuntar archivo

- [D p. 121] Documentos «en diferentes formatos» (planos, fotografías,
  especificaciones) y «cualquier documento» que se requiera anexar a un recurso; se
  eligen con el explorador; la columna «Documentos adjuntos» enseña cuántos hay, el
  doble clic abre la lista y Abrir los abre con su aplicación. Eliminar sale en la
  figura.
- No documentado: si copia el archivo o guarda la ruta, qué tamaño admite, y documentos
  de proveedores o cotizaciones.

### 3.12 Campos personalizados y columnas calculadas

- [D p. 35–38] Columnas calculadas con fórmula (p. 35) y campos personalizados
  (p. 38). Los dos llevan nombre, descripción, comentario, tipo (texto, booleano,
  entero, entero largo, decimal, doble, fecha y hora), longitud y formato (el ejemplo es
  un decimal como numérico, moneda o porcentaje). La fórmula solo está en la lista de
  los calculados, con 20 operadores y 23 funciones (p. 37–38).
- No documentado: cómo cuenta la longitud ni su máximo, de qué moneda es el formato
  Moneda, si un porcentaje se captura 12.5 o 0.125, y si un calculado usa otro.
- [D p. 10] El catálogo de equipo admite campos definidos por el usuario.
- [D folleto p. 13] OPUS 27 importa las **definiciones** de campos personalizados desde
  otra obra: nombre, tipo, longitud y fórmula, con su vista. No menciona valores
  capturados, formato ni bibliotecas, y su ejemplo es de vistas del presupuesto y del
  proyecto: no demuestra que lo haga con los campos de los catálogos de recursos.

### 3.13 Precios, fechas, proveedores y cotizaciones

- [D p. 71] Una fecha por recurso, sin decir que sea la del precio. [D p. 72] En
  materiales, un proveedor en texto. [D p. 78] En equipo, «Propietario. Proveedor del
  equipo». [D p. 128] La importación desde Excel lleva el proveedor «de los recursos
  materiales o equipo».
- [D p. 242] Actualizar precios por familia, selección o todos; por
  porcentaje en M.N. y M.E.; o copiando de otra obra. Actualizar fechas: la de un
  recurso simple obliga a actualizar la del compuesto que lo contenga, si la de este
  es anterior.
- [D folleto p. 26] Los comparativos de cotizaciones de OPUS 27 son del
  Módulo 3 (Compras).
- No documentado en M1: historial, varias cotizaciones, IVA, activo/inactivo.

### 3.14 Relación concepto–matriz

- [D p. 58–59] El concepto es una instancia de la matriz; la unidad de la matriz
  debe ser igual a la del concepto; clave y descripción pueden diferir.

### 3.15 Las ocho categorías del encargo frente a OPUS

| Categoría propuesta | En OPUS | Resultado [A DP‑3] |
|---|---|---|
| Materiales | Material [D p. 57] | Naturaleza |
| Mano de obra | Mano de obra [D p. 57] | Naturaleza |
| Herramientas | Herramienta [D p. 57] | Naturaleza |
| Equipo | Equipo [D p. 57], costo horario o renta [D p. 77] | Naturaleza con subtipo |
| Auxiliares | Auxiliar [D p. 57] | Naturaleza |
| Básicos | No existe como tipo [R] | Se administran como auxiliares o compuestos |
| Subcontratos | Trabajo de tipo subcontrato [D p. 86] | Subtipo de Trabajos (con acarreo y destajo) |
| Conceptos de referencia | Matrices y catálogo de referencia [D p. 81, 146] | Matrices reutilizables desde la biblioteca |
| (faltaba) Matrices | Matriz [D p. 57] | Naturaleza |
| (faltaba) Fletes | Flete [D p. 57] | Naturaleza |

---

## 4. Funcionamiento de los catálogos

### 4.1 Clasificación definitiva [A DP‑3]

| # | Naturaleza | Clave guardada (no cambia) | Subtipo | Compuesto |
|---|---|---|---|---|
| 1 | Materiales | `material` | De consumo · De instalación permanente [D p. 72] (opcional) | Casilla [D p. 71] |
| 2 | Mano de obra | `mano_obra` | — | Casilla [D p. 73] |
| 3 | Herramientas | `herramienta` | Estándar · Herramienta de mano · Equipo de seguridad [D p. 76] (opcional) | Nunca [P; el manual dice «(Sin efecto)», p. 75] |
| 4 | Equipo | `equipo` | Costo horario · Renta [D p. 77] (obligatorio [P]) | Casilla [R: la lista admite compuestos, p. 77; la ficha de la figura no trae la casilla] |
| 5 | Auxiliares | `auxiliar` | — (aquí van los básicos) | Casilla [D p. 79] |
| 6 | Matrices | `matriz` | — | Siempre [D p. 82] |
| 7 | Fletes | `flete` | — | Casilla [D p. 83] |
| 8 | Trabajos | `trabajo` | Subcontrato · Acarreo · Destajo [D p. 85 y 86] (obligatorio [P]) | Casilla [D p. 85] |

- No se crean categorías adicionales [A].
- `ResourceKind` y sus claves guardadas no cambian [A]. La variante del enum
  `Subcontract` (que ya se muestra como «Trabajos» y guarda `trabajo`) **se
  queda con ese nombre en M1.2**: renombrarla no es una necesidad técnica.
  Su documentación dice que representa Trabajos.
- Recursos porcentuales: modo de la unidad, guardado como `percent_base`
  (`mo`, `m`, `e`, `he`) y mostrado como `(%)mo`… [D p. 95]. Su cálculo es de
  M1.3.

### 4.2 Catálogo de la obra y biblioteca de referencia [A DP‑1, DP‑2]

1. El **catálogo de la obra** vive en su `.neodapus` y es la única fuente de
   los cálculos de la obra. La obra funciona igual sin ninguna biblioteca.
2. Una **biblioteca de referencia** es un archivo `.neodapuslib`:
   - tipo interno `library` (la obra es `project`), en `app_meta.file_kind`, y
     un `application_id` de SQLite distinto del de las obras;
   - mismas tablas de catálogo que la obra (recursos y sus datos por tipo,
     familias, proveedores, historial, cotizaciones, campos, adjuntos, monedas y
     fórmulas generales), definidas y leídas por el mismo código;
   - **sin** hoja de presupuesto, versiones, datos de licitación, contrato,
     cliente, concursante ni ningún otro dato propio de una obra;
   - su propio nombre, descripción y `file_uid`.
3. Se pueden **registrar varias bibliotecas**; una es la **activa** (la que se
   usa por omisión en F5 y en el alta por clave). El registro y la activa viven
   en las preferencias del programa (`Prefs`). Si dos archivos tienen la misma
   identidad, porque uno es copia del otro, se muestran los dos y el usuario
   decide cuál queda registrado; ninguno se elige, se sobrescribe ni se fusiona
   solo (D‑150). Si en la ruta de la registrada hay ahora otra biblioteca, no se
   usa y se dice cuál es (D‑152). La biblioteca **se edita** abriéndola en lugar de la obra, con
   los mismos catálogos y el mismo deshacer, sin hoja de presupuesto.
4. **Copiar** de la biblioteca a la obra crea recursos propios de la obra con
   **liga de origen** (`file_uid` de la biblioteca, `uid` del recurso, precio y
   fecha al copiar). Los recursos copiados son independientes. La liga es solo
   de lo copiado de una biblioteca: lo que se copia de **otra obra** anota en su
   registro inicial de cuál vino y no lleva liga (D‑150).
5. La biblioteca **nunca** modifica la obra por sí sola. **Actualizar desde la
   biblioteca** requiere: comparación (tabla de diferencias), selección (el
   usuario marca qué recursos y qué datos) y confirmación; se aplica en un solo
   comando que se puede deshacer y deja historial con origen «biblioteca».
6. **Enviar a la biblioteca** agrega o actualiza recursos de la obra en la
   biblioteca, con la misma comparación, selección y confirmación. Opcional,
   desactivado por omisión: proponer enviar cada recurso nuevo (equivalente a
   la opción de [D p. 147]).
7. Biblioteca y otras obras se abren **solo en lectura** para buscar y copiar;
   escribir en la biblioteca es una operación aparte, en su propia transacción.
8. Una biblioteca no se abre como obra ni una obra como biblioteca (§5.11).

### 4.3 Monedas del catálogo [A DP‑10]

| Elemento | Definición |
|---|---|
| Moneda de la obra | La moneda en que se expresan las partes convertidas, el costo base, el costo final y, después, el presupuesto. Factor 1 por definición |
| Moneda nacional | Moneda de captura de la parte nacional del costo |
| Moneda extranjera | Moneda de captura de la parte extranjera; opcional |
| `TC_N` | Unidades de moneda nacional que equivalen a **una** unidad de moneda de la obra |
| `TC_E` | Unidades de moneda extranjera que equivalen a **una** unidad de moneda de la obra |
| Costo nacional `C_N` | Dato capturado: costo del recurso en moneda nacional (≥ 0; vacío si no se usa) |
| Costo extranjero `C_E` | Dato capturado: costo del recurso en moneda extranjera (≥ 0; vacío si no se usa) |
| Parte nacional convertida `B_N` | `B_N = C_N / TC_N`, en moneda de la obra; 0 si `C_N` está vacío |
| Parte extranjera convertida `B_E` | `B_E = C_E / TC_E`, en moneda de la obra; 0 si `C_E` está vacío |
| **Costo base** | `B = B_N + B_E` |
| Parte final nacional `F_N` | `F_N = f_N(costo = B_N; indice1, indice2, indice3)`; 0 si `C_N` está vacío |
| Parte final extranjera `F_E` | `F_E = f_E(costo = B_E, costo_nacional = B_N; indice4, indice5, indice6)`; 0 si `C_E` está vacío |
| **Costo final** | `F = F_N + F_E`, en moneda de la obra |
| Fórmula efectiva `f_N`, `f_E` | La particular del recurso para esa parte si existe; si no, la general de su naturaleza para esa parte; si tampoco existe, la identidad (`f = costo`) |

**Orden del cálculo** (RN‑15):

1. Convertir: `B_N` y `B_E` con división `Decimal` exacta (28 dígitos
   significativos), sin redondear.
2. Aplicar a cada parte su fórmula efectiva, en moneda de la obra, sobre los
   valores exactos del paso 1.
3. Sumar: `B = B_N + B_E` y `F = F_N + F_E`.
4. Redondear una sola vez cada suma a 12 decimales con el criterio de la obra.
   Antes de eso solo redondea una fórmula que lo pide con `redondear`.

**Ejemplo 1, sin fórmulas** (cifras ilustrativas): obra y nacional en pesos
(`TC_N = 1`), extranjera en dólares con `TC_E = 0.05` dólares por peso. Un
recurso con `C_N = 200` pesos y `C_E = 10` dólares tiene `B = F = 200/1 +
10/0.05 = 400` pesos. Multiplicar 10 × 0.05 daría 0.5 pesos, que es el error
que se evita [A].

**Ejemplo 2, con fórmulas y la moneda de la obra distinta de las dos de
captura** (cifras ilustrativas, no son tipos de cambio reales). Obra en euros
(EUR); nacional en pesos (MXN) con `TC_N = 20` pesos por euro; extranjera en
dólares (USD) con `TC_E = 1.10` dólares por euro. Recurso con `C_N = 1 000`
MXN, `C_E = 55` USD e `indice4 = 0.08`. Fórmula nacional `max(costo, 60)` (un
mínimo de 60) y fórmula extranjera `redondear(costo * (1 + indice4), 0)`; las
dos son no lineales.

| Paso | Convertir y después aplicar la fórmula (págs. 237 y 238; **recomendado**) | Aplicar la fórmula y después convertir (lo que decía la revisión 2.1) |
|---|---|---|
| Parte nacional | `B_N = 1 000 / 20 = 50` EUR; `F_N = max(50, 60) = 60` EUR | `max(1 000, 60) = 1 000` MXN; `1 000 / 20 = 50` EUR |
| Parte extranjera | `B_E = 55 / 1.10 = 50` EUR; `F_E = redondear(50 × 1.08, 0) = 54` EUR | `redondear(55 × 1.08, 0) = redondear(59.4, 0) = 59` USD; `59 / 1.10 = 53.636363…` EUR |
| Costo base | `100.000000000000` EUR | `100.000000000000` EUR |
| Costo final | `60 + 54 =` **`114.000000000000` EUR** | `50 + 53.636363… =` **`103.636363636364` EUR** |

Los dos órdenes difieren en 10.363636363636 EUR. En el primero, el mínimo de
60 está en euros y `redondear(…, 0)` redondea euros; en el segundo, el mínimo
está en pesos y el redondeo cae sobre dólares. NEODAPUS usa el primero porque
es el que describen las págs. 237 y 238; el segundo solo sirve como contraste en las
pruebas de M1.2.2.

Reglas detalladas en RN‑13 a RN‑28.

### 4.4 Precios que no se deben confundir

| Precio | Dónde vive | Quién lo cambia | Qué lo usa |
|---|---|---|---|
| Precio del catálogo de la obra (`C_N`, `C_E`, con fecha) | `resource` de la obra | El usuario: captura, cotización aplicada, actualización desde la biblioteca | Costo base y final; en M1.3, el cálculo de matrices |
| Precio usado en una matriz | En M1.3, el costo final vigente del recurso al recalcular | Cambia cuando cambian el precio, los factores o las fórmulas de la obra | El PU del concepto (M1.3) |
| Precio histórico de una obra | Las versiones guardan el PU de cada concepto (`version_node.unit_price`, M1.1) | Nadie: una versión congelada no cambia (D‑032) | Concurso, contrato, estimaciones (M2) |
| Precio de la biblioteca | El `.neodapuslib` | El usuario, sobre la biblioteca | Nada de la obra hasta copiar o actualizar con confirmación |

Dependencia para M1.3: cuando el PU salga de matrices, una versión debe guardar
también los recursos, factores y fórmulas con que se calculó (§9.6). M1.2 no
cambia las versiones.

### 4.5 Ciclo de vida de un recurso [A DP‑14, DP‑15]

```mermaid
stateDiagram-v2
    [*] --> Activo: alta (captura, pegado, copia de biblioteca u otra obra)
    Activo --> Activo: editar ficha · cambiar precio (historial)
    Activo --> Inactivo: desactivar (o al pedir eliminar si tiene información relacionada)
    Inactivo --> Activo: reactivar
    Activo --> Homologado: homologar en otro recurso
    Inactivo --> Homologado: homologar en otro recurso
    Homologado --> Activo: revertir homologación
    Homologado --> Inactivo: revertir homologación (si estaba inactivo)
    Activo --> [*]: eliminar (solo sin usos y sin información relacionada)
    Inactivo --> [*]: eliminar (solo sin usos y sin información relacionada)
```

- **Activo**: aparece en vistas y en F5.
- **Inactivo**: conserva ficha, historial, cotizaciones y documentos; sigue
  valiendo donde ya se usa; no se puede elegir para nuevas incorporaciones; se
  puede reactivar (reglas en RN‑49).
- **Homologado**: condición distinta del inactivo; conserva todo y apunta al
  recurso que lo sustituyó; no se edita salvo para revertir; no se elimina.
  Revertir lo regresa a su estado anterior (activo o inactivo).

---

## 5. Reglas de negocio

Todas [P] salvo marca distinta. Las que vienen de un dictamen llevan [A].

### 5.1 Identidad y claves [A DP‑4, DP‑8]

- **RN‑01** Tres identificadores distintos [A DP‑8]: el **id local** del
  recurso (`ResourceId`, entero de 1 a `i64::MAX − 1`, ya validado en D‑025,
  nunca reutilizado en el archivo); el **`uid`** del recurso (UUID v4, 36
  caracteres en minúscula con guiones, persistente, se conserva al copiar como
  `origin_uid`); y el **`file_uid`** del archivo (UUID v4 en `app_meta`).
- **RN‑02** La clave es obligatoria: de 1 a 30 caracteres, sin espacios al
  inicio o al final, sin saltos de línea, tabuladores ni caracteres de control,
  sin caracteres de formato invisibles (U+200B a U+200F, U+2028 a U+202E,
  U+2060 a U+206F, U+FEFF) y sin caracteres de uso privado (U+E000 a U+F8FF;
  el programa reserva U+E000 para las claves temporales del guardado, §8.4.6).
- **RN‑03** La clave es **única dentro de cada naturaleza** [A DP‑4]. El manual dice
  que las claves «son únicas dentro de los catálogos» [D p. 253] y hay un catálogo por
  naturaleza [D p. 60]; que el ámbito sea la naturaleza se deduce de los dos [R]. La
  misma clave puede existir en naturalezas distintas: material `001`, mano de
  obra `001` y equipo `001` son tres recursos válidos y distintos. La comparación
  usa la **clave normalizada** `code_norm = norm_v1(code)` (§8.4.2): sin
  distinguir mayúsculas ni acentos (la ñ sigue siendo distinta de la n), con
  los espacios de cualquier tipo quitados al inicio y al final y los repetidos
  reducidos a uno, y con los caracteres de ancho completo llevados a su forma
  normal. No se usa `NOCASE` de SQLite, que solo iguala mayúsculas y minúsculas
  del ASCII (`Á` y `á` serían distintas) y no trata acentos ni espacios. Cuentan
  todos los estados (activo, inactivo y homologado), para que revertir una
  homologación nunca cree una repetición.
- **RN‑04** Obras de esquema 1 a 4 con claves repetidas **dentro de una misma
  naturaleza** abren sin pérdida. La migración 5 (§8.5) agrupa los recursos
  por `(naturaleza, code_norm)`; en cada grupo de dos o más, el de id menor
  queda como **ancla** (`legacy_dup = 0`) y los demás como **repetición
  heredada** (`legacy_dup = 1`). La migración es lo único que pone esa marca, y
  corre una sola vez por archivo. Todos aparecen como advertencia en el panel
  de validación y en «Duplicados posibles», y se corrigen a mano (renombrar u
  homologar).
- **RN‑05** No se crean repeticiones nuevas, ni siquiera cuando ya hay
  heredadas: el dominio rechaza toda alta, edición, pegado, copia, conversión de
  tipo, restauración o renombre que deje dos recursos de la misma naturaleza con
  la misma clave normalizada, excepto el estado heredado que ya traía el
  archivo. En detalle:
  - Un recurso nuevo (alta, pegado, copia, o restauración de uno eliminado)
    siempre entra sin marca, así que choca con el ancla del grupo.
  - Ninguna operación pone la marca; solo se quita.
  - Un heredado conserva la marca mientras no cambien su naturaleza ni su
    `code_norm`: editar su descripción o su precio, o escribir la misma clave
    con otras mayúsculas o acentos, no la quita.
  - Renombrar o convertir de tipo un heredado a una clave libre le quita la
    marca.
  - Si el ancla se elimina, se renombra o cambia de naturaleza, el heredado de
    id menor que siga en el grupo pasa a ser el ancla (pierde la marca); si en
    el grupo solo quedaba él, el grupo deja de existir. El dominio y un trigger
    de SQLite aplican la misma regla (§8.4.4).
  - Deshacer antes de guardar regresa el estado exacto, marca incluida, porque
    nada llegó al archivo. Después de guardar, un deshacer que volvería a dejar
    repetido un recurso (por ejemplo, regresar un heredado ya renombrado a su
    clave antigua) se rechaza con el motivo y se propone otra clave; el aviso se
    da antes de confirmar la operación original. Es la única excepción a «todo
    se deshace» (§15, criterio 10).
  - SQLite garantiza estas reglas también ante SQL directo (§8.4).
- **RN‑06** La clave de usuario [D p. 71] es opcional, no única y buscable.
- **RN‑07** Cuando una clave se teclea **sin tipo** (por ejemplo, en el pegado
  sobre «Todos» o en el desglose de M1.3) y existe en varias naturalezas, se
  pide elegir; nunca se adivina. En «Insertar componente» OPUS busca la clave
  sin pedir el tipo [D p. 118–119]; en el desglose, el texto dice las dos cosas:
  que busca la clave y que en «Todos» pide antes el tipo [D p. 55]. [R] Con la
  unicidad por naturaleza, una búsqueda sin tipo puede dar varios resultados.
- **RN‑07a** **Cada dato pegado conserva su lugar [P, D‑127].** Los renglones se numeran como vienen
  del portapapeles. Un renglón vacío en medio no recorre a los demás: su recurso se queda como
  estaba. Una celda vacía no borra. Solo se quitan los renglones vacíos del final.
- **RN‑07b** **Moneda [P, D‑127].** El encabezado de un costo dice su moneda y se compara con las de
  la obra. Si es otra, el importe no entra, aunque la columna se elija a mano: al pegar no se
  convierte. Si el encabezado no dice la moneda («Costo», «Precio», «P. unitario»), el pegado se
  detiene hasta elegir si es el costo nacional o el extranjero: nunca se supone (decisión de Antonio,
  D‑131). También se detiene si un título, una nota, un importe («US$ 45») o una columna «Moneda»
  nombran otra moneda (D‑132). Con columna «Moneda», cada renglón debe estar en la de su costo o se
  rechaza. Lo que se copia de NEODAPUS lleva su moneda. «PRECIO IVA» o «CLAVE SAT» no son precio ni clave.
- **RN‑07c** **Sin clave [D p. 60; P el detalle].** El bloque empieza en la celda elegida y sigue el
  orden de las columnas a la vista, sin saltarse ninguna. Con un recurso elegido va de él hacia abajo;
  con varios, solo a los elegidos que se ven. Lo que no cabe se dice y no se acomoda en otro lado.
- **RN‑07c bis** **Qué dice que un número es un costo [P, D‑132].** El encabezado, la celda elegida
  cuando el bloque cabe exacto desde ella, la copia recordada, o el usuario en la vista previa. Sin
  nada de eso se pregunta, con clave o sin ella. Las columnas van seguidas: nunca se salta una para
  encontrarle lugar a un dato.
- **RN‑07c ter** **Varias columnas sin encabezado [P, D‑133].** Van por posición sin preguntar solo si
  se demuestra que no traen la clave: ninguna celda es una clave de la obra, tampoco en las columnas
  que no caben, y la primera columna no se lee como una clave ni como números seguidos. Un total, un
  grupo, una nota, un vacío o una clave repetida no demuestran nada. Sin clave, un total, un grupo o
  una nota entre los datos se pregunta: se salta o guarda su lugar.
  Dos columnas de números o más se preguntan aunque quepan exactas: pueden ser cantidad y precio (D‑134).
  Un solo importe entra sin preguntar solo en la celda de costo elegida (D‑135).
- **RN‑07d** **Ante la duda se pregunta [P, D‑127].** Si no se sabe si el primer renglón es encabezado,
  o un título, o si el bloque empieza en la clave o en la celda elegida, no se aplica nada hasta
  contestar. El encabezado puede estar bajo títulos y ocupar dos renglones. Una columna «ID» es la
  clave solo si trae claves de la obra. Dos encabezados son dos tablas y no se pegan juntas. Un dato
  malo se rechaza en su renglón y no cambia el destino de su columna.
- **RN‑07e** **Claves al pegar [P, D‑127].** Entra el primer renglón válido de cada clave y los
  siguientes se rechazan; uno rechazado no la aparta. Una clave que en la obra tienen dos recursos
  de la misma naturaleza, heredada de M1.1, se rechaza. De unidad normal a porcentual el costo se
  quita, se avisa antes y queda en el historial; al revés, el renglón debe traer el costo.
- **RN‑07f** **Claves que Excel pudo cambiar [P, D‑196].** La vista previa avisa en dos casos: la clave
  que llega es la de otro recurso de la misma naturaleza sin sus ceros de la izquierda («125» y ya
  existe «00125»), o claramente parece una fecha («01/03/2026», «3-ago»); si ya hay una clave que Excel
  leería como esa fecha, también se dice. El aviso sale arriba y en su renglón, con la clave que llegó y
  la que se parece. Solo avisa: no corrige, no agrega ceros, no relaciona ni junta claves, y se puede
  pegar. Ante la duda no dice nada: «MAR-26» y «01-02-03» son claves comunes. Una fecha que Excel ya
  convirtió en número no se puede reconocer. No reemplaza a RN‑03: «1» y «001» siguen siendo distintas.
- **RN‑07g** **Errores de Excel al pegar [P, D‑196].** Si una celda de una columna que se va a pegar trae
  completo, sin contar los espacios de afuera, un valor de error de Excel, en español o en inglés, o
  cuatro o más «#» seguidos, se rechaza su renglón y se dice en qué columna y qué llegó. Los demás
  renglones entran. No se toma por vacío ni por cero y no se corrige. Un texto que además trae otra cosa,
  como «Ver #REF! del plano», no es un error. La lista de errores es cerrada: solo los que Microsoft
  escribe así en su ayuda (D‑196). Vale al pegar en los catálogos; en la hoja del presupuesto no se revisa.

### 5.2 Ficha

- **RN‑08** Obligatorios: naturaleza, clave, descripción (1 a 2 000
  caracteres), unidad (1 a 12 caracteres) y subtipo donde sea obligatorio
  (equipo, trabajo). Que el subtipo sea obligatorio es regla de NEODAPUS [P].
  Herramienta no puede ser compuesta [P; en el manual la casilla no tiene efecto,
  p. 75]; matriz siempre lo es [D p. 82].
  **Costo obligatorio [P, D‑082]:** un recurso simple no porcentual lleva costo
  nacional, extranjero o los dos; el cero vale. Es una regla de NEODAPUS: el manual
  dice en qué campo se captura cada moneda (págs. 47 y 239) y que los datos «más
  importantes que debe capturar el usuario» son clave, descripción, unidad y costo (pág.
  55), no que el programa rechace un recurso sin costo. No se exige costo en los compuestos, en los porcentuales ni en el
  equipo de costo horario, cuyo costo sale de su análisis [D págs. 77 y 78; M1.5]
  (D‑079).
- **RN‑08a** **Costo cero y costo sin capturar [P, D‑087].** Son dos estados distintos
  en la ficha, en la lista, en el archivo y en el historial. Sin capturar: el costo
  queda vacío y la lista pone «—», o «por analizar» en todo recurso compuesto, sea de la
  naturaleza que sea, y en el equipo de costo horario (D‑114). Capturado en cero: se guarda y se muestra como cero en
  cualquier naturaleza. El manual no hace esta distinción: sus fichas muestran «0.00» por
  omisión y una moneda no se usa «si una de las dos es cero» (pág. 46). En el cálculo los
  dos dan la parte en 0; la diferencia es que un costo vacío no evalúa su fórmula
  (RN‑14).
- **RN‑08b** **Compatibilidad con archivos heredados [P, D‑093].** Un costo en 0.00 de una
  obra de M1.1 (esquemas 1 a 4) se muestra $0.00 en cualquier naturaleza, no se convierte a
  «por analizar» ni a vacío, y se conserva al abrir, editar y guardar. Limitación: en esos
  archivos el costo siempre tiene un número, así que no se puede saber si el cero se capturó
  o significaba «sin costo».
- **RN‑09** El tipo no se cambia en la ficha [D p. 71]. «Convertir a…» es una
  operación aparte, solo para recursos sin usos y sin información relacionada
  (§5.7) y cuya clave no exista ya en la naturaleza destino; los campos
  particulares que no existan en el destino se descartan tras confirmar.
- **RN‑10** Compuestos [P, provisional]: en M1.2 no tienen composición; su costo
  se captura y queda con origen «capturado». No es lo que describe OPUS, donde el costo
  de un compuesto es la suma de los importes de otros [D p. 56 y 57]. En M1.3 el origen pasa a «composición» al
  agregar componentes.
- **RN‑11** Unidad porcentual: cualquier recurso simple puede tener unidad
  porcentual sobre una de las cuatro bases [D p. 95]; no tiene costo propio en
  moneda (sus costos quedan vacíos); su cálculo es de M1.3. Un compuesto no
  puede ser porcentual.
  **Escritura de la unidad [P, D‑088]:** el manual da cuatro formas y dice que la unidad
  «debe escribirse como un porcentaje entre paréntesis y las siglas» [D p. 95]. Al
  capturar se reconocen con o sin paréntesis, con espacios y en mayúsculas o minúsculas
  (`%mo`, `( % ) MO`), y siempre se guardan y se muestran como `(%)mo`, `(%)m`, `(%)e` o
  `(%)he`. Una unidad con signo de porcentaje que no sea una de las cuatro (`%`,
  `(%)mat`, `3%mo`) no se acepta, porque quedaría como unidad ordinaria. Sin signo (`mo`)
  es una unidad ordinaria. Un archivo anterior que ya traiga una forma distinta se abre
  sin cambiarla y Validación la señala; la corrige el usuario.
  **Herramienta no porcentual [P, D‑081]:** el manual describe la herramienta con
  costos «(Sin efecto)» y dice que su unidad «Generalmente será un (%)mo» [D p. 75]; la
  de mano y el equipo de seguridad son factores sobre la mano de obra. La pág. 95 define
  `(%)he` como un porcentaje de la herramienta «que no es porcentaje», así que supone que
  existe, pero no dice cómo se captura. NEODAPUS admite una herramienta con otra unidad
  (por ejemplo, una broca por pieza), y esa sí lleva costo propio. La ficha lo dice junto
  a la unidad.
- **RN‑12** Peso, vida útil, horas de uso e índices siguen las reglas
  numéricas de RN‑13.

### 5.3 Precios, monedas y conversión [A DP‑10]

- **RN‑13** Todo número capturado (costos, factores, índices, pesos): no
  negativo salvo que se diga lo contrario, valor absoluto menor que 10¹²,
  máximo 12 decimales, forma estricta del programa (D‑020, D‑026, D‑036).
- **RN‑14** Monedas de la obra (y de cada biblioteca): moneda de la obra,
  nacional y, opcional, extranjera; cada una con código, nombre, símbolo,
  abreviatura y fracción [D p. 47]. `TC_N` y `TC_E` son mayores que 0. Si la
  moneda de la obra es la misma que la nacional (mismo código), `TC_N = 1` fijo
  y no se edita; igual con la extranjera. Si no hay moneda extranjera, `C_E` no
  se captura. Una parte con su costo vacío vale 0 y su fórmula no se evalúa
  (así una fórmula como `costo + 5` no inventa un costo donde no se capturó).
- **RN‑15** Conversión y fórmulas, en orden fijo [D p. 237–238]: (1) `B_N = C_N /
  TC_N` y `B_E = C_E / TC_E`, divisiones `Decimal` exactas (28 dígitos
  significativos), sin redondeo; (2) `F_N` y `F_E` con la fórmula efectiva de
  cada parte sobre esos valores, en moneda de la obra (RN‑22 a RN‑25); (3)
  `B = B_N + B_E` y `F = F_N + F_E`; (4) cada suma se redondea **una vez** a 12
  decimales con el criterio de redondeo de la obra (`rounding_strategy`). Nunca
  se multiplica por el factor [A] y nunca se aplica una fórmula a un costo sin
  convertir. `B` y `F` redondeados son los valores que guarda el historial y
  que usará M1.3. En pantalla se muestran con los decimales de PU de la obra,
  con el mismo criterio. El resultado depende solo de `C_N`, `C_E`, `TC_N`,
  `TC_E`, las dos fórmulas efectivas, los seis índices, el criterio de redondeo
  y la versión del cálculo (`calc_version`); con los mismos datos da el mismo
  valor en cualquier equipo (aritmética decimal propia, sin coma flotante).
- **RN‑16** **Datos capturados** del precio: `C_N`, `C_E` y la fecha del
  precio. Viven en la ficha y son lo único que el usuario fija como precio.
  **Datos derivados**: `B_N`, `B_E`, `B`, `F_N`, `F_E` y `F`. No se guardan en
  la ficha: se calculan con la configuración vigente (monedas, factores,
  fórmulas generales, fórmula particular e índices del recurso) cada vez que
  algo de eso cambia y al abrir. Cambiar `TC_N`, `TC_E`, una moneda, una
  fórmula general, una fórmula particular o un índice es un comando que se
  deshace, recalcula al momento los derivados de los recursos afectados y **no**
  agrega ni cambia registros del historial.
- **RN‑17** Fecha del precio vigente: obligatoria cuando hay costo; por
  omisión, hoy; una fecha futura se admite con advertencia. Una fecha de precio
  escrita sin ningún costo se rechaza con su motivo; nunca se descarta.
- **RN‑17a** **Fecha del recurso** [D p. 71: «Fecha de creación» en la ficha y «Fecha
  de creación o actualización» en la lista]:
  dato propio de la ficha, aparte de la fecha del precio (D‑078). Es opcional y existe
  también en recursos sin costo. En un alta se propone hoy. La captura el usuario;
  cambiar un precio no la mueve, ni al revés, y no agrega historial.
- **RN‑18** Todo cambio de un dato capturado (`C_N`, `C_E` o la fecha del
  precio) agrega un registro al historial con:
  - los datos capturados nuevos y los anteriores;
  - la **fotografía de los parámetros** de ese momento: códigos de la moneda
    de la obra, la nacional y la extranjera; `TC_N` y `TC_E`; texto de la
    fórmula efectiva de cada parte y su origen (`general`, `particular` o
    `ninguna`); índices 1 a 6; criterio de redondeo y `calc_version`;
  - los **resultados** de ese momento: `B` y `F`, o el motivo del error si la
    fórmula falló;
  - fecha y hora del registro (`recorded_at`, UTC), origen (`alta`, `captura`,
    `cotizacion`, `biblioteca`, `pegado`, `edicion_masiva`, `migracion`,
    `correccion`, `deshacer`, `eliminacion`), renglón de cotización si aplica y
    nota opcional.
  Con eso cada registro se entiende y se puede volver a calcular sin consultar
  la configuración actual.
  **Quitar el precio** (D‑080) también es un cambio: donde el costo no es
  obligatorio (RN‑08) se agrega un registro `eliminacion` sin costos, sin fecha y sin
  resultados, con el precio que tenía en los datos anteriores y la misma fotografía.
  Donde el costo es obligatorio no se puede quitar: se cambia o se pone en 0.
- **RN‑19** Invariante: para cada recurso con precio, los **datos capturados**
  del último registro (`C_N`, `C_E` y fecha del precio) son iguales a los de la
  ficha, comparados como valores decimales y fechas (no como texto). Los
  derivados no entran en la comparación: que el costo final actual difiera del
  que guarda el último registro es normal cuando cambió un factor, una fórmula
  o un índice, y no es un error. Al abrir: (1) se calculan los derivados con la
  configuración vigente; (2) se compara solo lo capturado; (3) si no coincide, o
  hay precio sin ningún registro, se avisa y se agrega un registro `correccion`
  con los datos capturados de la ficha y la fotografía vigente, sin cambiar el
  precio. Un registro antiguo cuyo cálculo se hizo con parámetros anteriores es
  válido tal cual y nunca provoca una corrección. Una ficha sin precio corresponde a no
  tener registros o a que el último sea sin precio. Si la ficha no tiene precio y el
  último registro sí, se agrega una `correccion` sin precio; si el costo es
  obligatorio, solo se avisa.
- **RN‑20** El historial no se modifica ni se borra en M1.2: SQLite solo
  admite agregar registros y cambiar su nota (§8.4.5). Deshacer un cambio de
  precio antes de guardar quita el registro que todavía no se guardó (es el
  mismo comando). Después de guardar, deshacer regresa los datos capturados
  anteriores y agrega un registro `deshacer`, así el archivo conserva lo que
  pasó; también cuando lo anterior era no tener precio.
- **RN‑21** El primer registro de un recurso (origen `alta` o `migracion`) se
  llama **registro inicial**. Las obras de esquema 1 a 4 reciben un registro
  inicial `migracion` por recurso con costo, con su costo y fecha actuales y la
  fotografía de la configuración que crea la migración (obra = nacional, factor
  1, sin fórmulas). Un registro solo se borra junto con su recurso, cuando RN‑45
  permite eliminarlo (§8.7).

### 5.4 Fórmulas de costo [A DP‑11]

- **RN‑22** Fórmulas generales: a lo más una por naturaleza y moneda (nacional,
  extranjera), guardadas con la obra o la biblioteca. Fórmulas particulares: a
  lo más una por recurso y moneda; si existe, sustituye a la general de su
  naturaleza en esa moneda [D p. 72].
- **RN‑23** Vocabulario permitido [D p. 238; decisión de §3.5 d]. Todas las
  variables están en moneda de la obra, y también las constantes que se
  escriban:

| Fórmula | Se evalúa en | `costo` | Otras variables |
|---|---|---|---|
| Nacional | Moneda de la obra | `B_N`, la parte nacional ya convertida | `indice1`, `indice2`, `indice3` |
| Extranjera | Moneda de la obra | `B_E`, la parte extranjera ya convertida | `costo_nacional` (= `B_N`), `indice4`, `indice5`, `indice6` |

  Además: números con punto decimal, `+ - * /`, paréntesis, signo menos y las
  funciones del motor de M1.1 (`redondear(valor, decimales)`, `abs`, `min`,
  `max`). Sin distinguir mayúsculas ni acentos.
- **RN‑24** Validación sintáctica al guardar la fórmula: cualquier identificador
  fuera del vocabulario es «referencia inexistente»; una referencia al resultado
  de otra fórmula, al costo base o al costo final se rechaza como **ciclo**
  (las fórmulas solo leen partes convertidas de datos capturados e índices;
  `costo_nacional` es `B_N`, no el resultado de la fórmula nacional, así que el
  grafo de dependencias no puede tener ciclos si se cumple esta regla). Un índice que la fórmula usa y el
  recurso no tiene capturado vale «sin dato» y produce error de evaluación, no
  cero.
- **RN‑25** Evaluación: aritmética decimal exacta con operaciones comprobadas
  (el motor de M1.1); división entre cero, desbordamiento, resultado negativo o
  fuera de rango son errores. El resultado de cada fórmula se suma sin
  redondear; el único redondeo es el del paso 4 de RN‑15, además del que la
  propia fórmula pida con `redondear`.
- **RN‑26** Un error de fórmula **no corrompe la ficha**: los costos capturados
  quedan intactos, el costo final se muestra como error con el motivo, el
  recurso aparece en el panel de validación, el historial guarda el motivo en
  lugar del costo final (RN‑18), y en M1.3 un costo final con error impide
  calcular las matrices que lo usan (no se sustituye por otro valor).
- **RN‑27** Sin fórmulas, `F_N = B_N` y `F_E = B_E`, así que el costo final es
  igual al costo base. Nunca se
  ejecuta código ni se usa `eval`; la fórmula es un árbol que el motor recorre.
- **RN‑28** Al copiar un recurso de la biblioteca a la obra se copian sus
  fórmulas particulares e índices; las generales son de cada archivo, así que
  el costo final en la obra se calcula con las generales de la obra, y la vista
  previa lo indica cuando difiere del de la biblioteca.

### 5.5 Familias [A DP‑5]

- **RN‑29** Dos niveles: familia y subfamilia [D p. 116]; compartidas por las
  ocho naturalezas; se filtran por tipo al consultar, sin árboles por tipo.
- **RN‑30** Nombre de 1 a 80 caracteres, único entre hermanos (normalizado).
- **RN‑31** Asignar subfamilia implica su familia; «Sin familia» es válido.
- **RN‑32** Eliminar una familia con recursos pide destino (otra familia o
  «Sin familia»); nunca se borran recursos. Renombrar cambia la de todos sus
  recursos; fusionar mueve los recursos y elimina la vacía. Todo se deshace.
- **RN‑32a** **Deshacer con dos familias del mismo nombre [P, D‑197].** Una familia usada por un recurso ya
  guardado se queda al deshacer (RN‑20). Si después debe regresar otra que llevaba ese nombre, quedan en una
  sola, la que regresa, con los recursos y las subfamilias de las dos, y se avisa. Ctrl+Y vuelve a separarlas.
- **RN‑33** Al copiar de la biblioteca, la familia se busca por nombre en la
  obra y se crea si no existe.

### 5.6 Proveedores y cotizaciones [A DP‑12]

- **RN‑34** Proveedor: nombre obligatorio y único (normalizado); RFC opcional
  con validación de forma; contacto, teléfono, correo, ciudad y notas;
  activo/inactivo. Se elimina solo si no tiene cotizaciones, no es proveedor por
  omisión de ningún recurso y **no tiene documentos adjuntos**; si no, se
  desactiva, y sus documentos se conservan. SQLite lo garantiza con llaves
  RESTRICT desde `quote`, `resource` y `attachment` (§8.7).
- **RN‑35** Cotización: proveedor y fecha obligatorios; vigencia, folio,
  notas, adjuntos; moneda de la cotización (nacional o extranjera de la obra o
  biblioteca); **tratamiento de IVA por omisión** para sus renglones (sin IVA o
  con IVA incluido, con su tasa si se conoce).
- **RN‑36** Renglón: recurso, descripción del proveedor, unidad cotizada,
  **precio original** tal como lo dio el proveedor, **tratamiento de IVA**
  (`sin_iva` o `con_iva`), **tasa de IVA** (obligatoria si `con_iva`, de 0 a
  100 %, máximo 4 decimales; **nunca se supone** ni se toma de la obra sin que el
  usuario la indique) y factor de conversión de la unidad cotizada a la del
  recurso (> 0; 1 si son iguales). La captura lo pregunta como «1 caja trae ___
  m» y el precio se **divide** entre él. Una tasa mayor que 0 y menor que 1 % se
  confirma antes de aceptarla (D‑138).
- **RN‑37** **Precio neto sin IVA** = precio original si `sin_iva`; precio
  original / (1 + tasa) si `con_iva`. **Precio comparable** = precio neto /
  factor, por unidad del recurso, en la moneda de la cotización. Exactos con
  `Decimal`, redondeados una vez a 12 decimales; se guardan los dos junto al
  original.
- **RN‑38** Un renglón `con_iva` sin tasa queda **incompleto**: no tiene
  precio neto ni comparable, no entra al comparativo y no se puede aplicar.
- **RN‑39** El comparativo compara solo precios comparables (sin IVA), en la
  misma moneda; si hay cotizaciones en monedas distintas, se comparan
  convertidas a moneda de la obra con los factores vigentes, y se indica.
- **RN‑40** Vigencia vencida: se marca «vencida», no se propone como mejor
  opción, se puede aplicar tras confirmar.
- **RN‑40a** Para el precio más bajo cuenta la **última cotización vigente de
  cada proveedor** para ese recurso. No cuentan las anuladas, las vencidas, las
  de fecha futura, las incompletas ni las de precio cero; se ven con el motivo.
  Un empate se dice y no se decide solo. Dos precios que se ven iguales, con
  cuatro decimales en la moneda de la obra, son un empate (revisión 2.18,
  D‑147). Ver el comparativo no elige ni aplica nada (revisión 2.15, D‑138).
- **RN‑40b** El precio más bajo **no se señala ni se elige solo** cuando es de una
  cotización con duda: el mismo proveedor tiene una más nueva que no cuenta, o
  tiene otra de la misma fecha para ese recurso. Se ve con su aviso y la elige
  el usuario; anular la que sobra quita la duda. Al aplicar cualquier precio que
  tenga otra cotización así, o una más nueva que sí cuenta, se avisa y hay que
  aceptarlo, desde cualquier ventana [P] (revisión 2.17, D‑144 y D‑146).
- **RN‑40c** La cotización de un proveedor **inactivo** se ve completa, con el
  letrero de inactivo, pero no cuenta para el precio más bajo, para los empates
  ni para ningún mínimo o máximo del comparativo, y no se elige sola. El usuario
  puede **incluirla** en el comparativo abierto: antes se le advierte de qué
  proveedor es y tiene que confirmar. Ya incluida sigue las mismas reglas que las
  demás (RN‑40 a RN‑40b) y el proveedor se sigue viendo inactivo. La inclusión es
  por cotización y vale solo para ese comparativo: no se guarda en el archivo y se
  olvida al cerrarlo, al abrir otro, al pasar a «Ver todos los cotizados», al cerrar
  la obra o al reactivar al proveedor.
  Desactivar, incluir o reactivar no escribe nada en las cotizaciones ni en el
  historial. Reactivado, sus cotizaciones cuentan como las de cualquiera [P]
  (decisión de Antonio, revisión 2.19, D‑148).
- **RN‑41** **Aplicar como vigente** pone el precio comparable en la parte del
  costo de la moneda de la cotización (`C_N` o `C_E`) con la fecha de la
  cotización. Si el recurso ya tiene costo en la otra moneda, la vista previa
  **siempre pregunta** si esa parte se queda o se quita, sin nada marcado; si se
  quita queda **vacía**, no en cero (revisión 2.15, D‑137). Se confirma aparte
  una cotización vencida o de fecha futura, una más vieja que el precio actual,
  un precio en cero, uno diez veces mayor o menor que el actual, un recurso
  inactivo y un proveedor inactivo (revisión 2.19, D‑148). El salto se mide contra la misma parte del costo y, si ahí no lo
  hay, contra el costo completo en la moneda de la obra. También se confirma un
  precio con el que la fórmula del recurso da error (revisión 2.18, D‑147).
  Varios precios se aplican juntos, todos o ninguno, y un recurso
  recibe uno solo; si algo cambió desde que se vio la vista previa, no se aplica
  nada. Deja un registro
  de historial con origen `cotizacion`, ligado al renglón, y una nota que dice
  que se aplicó el precio comparable sin IVA.
- **RN‑42** Una cotización con algún renglón aplicado no se elimina: se
  **anula** (queda visible y marcada, con sus renglones y documentos). Una sin
  renglones aplicados se elimina con confirmación, junto con sus renglones y
  sus documentos adjuntos, en este orden dentro de la misma transacción del
  guardado: (1) `DELETE FROM attachment WHERE quote_id = ?`, que borra en
  cascada sus `attachment_blob`; (2) `DELETE FROM quote_line WHERE quote_id =
  ?`; (3) `DELETE FROM quote WHERE id = ?`. Si un renglón está aplicado, el
  paso 2 falla por la llave RESTRICT de `price_record`; si quedara un adjunto o
  un renglón, el paso 3 falla por las llaves RESTRICT; en ambos casos se
  revierte la transacción entera. Deshacer después de guardar vuelve a insertar
  la cotización, sus renglones y sus adjuntos con sus mismos ids; para eso el
  comando conserva los bytes de los adjuntos borrados mientras siga en la pila
  de deshacer.

- **RN‑42a** Un renglón **aplicado** no cambia de precio, IVA, unidad,
  equivalencia, descripción ni recurso, y su cotización no cambia de fecha,
  proveedor, moneda ni IVA por omisión: es de donde salió un precio del
  historial. Folio, vigencia y notas sí se corrigen, y se le pueden agregar
  renglones. Para lo demás se anula y se captura otra a partir de una copia
  (revisión 2.15, D‑137).
- **RN‑42b** La **unidad de un recurso** no cambia mientras tenga renglones de
  cotización, vigentes o anulados: su equivalencia se escribió para esa unidad.
  Escribir la misma unidad de otra forma («M» y «m») sí se admite (revisión
  2.15, D‑137). Si al deshacer la unidad o la moneda se quedan, porque algo
  guardado las cita, tampoco regresa lo que se escribió para la anterior:
  renglones, cotizaciones ni precios. Lo que un archivo cambiado con otro programa
  ya no deja corresponder se señala y no se compara ni se aplica (revisión 2.16,
  D‑140). La nota de un registro es texto: una escrita o cambiada a mano nunca
  descalifica un renglón (revisión 2.18, D‑147).

### 5.7 Uso, información relacionada, baja y depuración [A DP‑15]

- **RN‑43** Un **uso** es una referencia viva desde otro elemento: componente
  de una matriz o de otro compuesto, concepto ligado a una matriz, o versión que
  guarde el recurso. En M1.2 no hay usos reales; las reglas se prueban con la
  **fuente de usos simulada** (§9.4). Los usos reales llegan con M1.3.
- **RN‑44** La **información relacionada** de un recurso es: **historial con más
  de un precio** (dos o más precios distintos, por costo nacional, costo extranjero o
  fecha; los costos se comparan como números, con todos sus decimales [D‑097]; **el mismo importe con otra fecha es otro
  precio** [P, D‑090]); renglones de cotización; documentos
  adjuntos; y **aparecer en cualquier registro de homologación**, como destino
  o como origen, vigente o revertido. Revertir una homologación regresa estados
  y usos, pero su registro se conserva como auditoría (RN‑54), así que sigue
  contando. (No cuentan: un solo precio, aunque se haya quitado o repuesto igual; los
  valores de campos personalizados, los datos por tipo ni la liga de origen.) Hasta la
  revisión 2.4 protegía cualquier registro además del inicial, y capturar un precio y
  quitarlo dejaba un recurso imposible de eliminar (D‑080).
- **RN‑45** Política de eliminación:

| Situación | Comportamiento |
|---|---|
| Sin usos y sin información relacionada | Se elimina con confirmación, con sus valores, datos por tipo, los registros de su único precio y liga de origen (orden y llaves foráneas en §8.7) |
| Con historial de más de un precio | Se desactiva (se explica por qué) |
| Con cotizaciones | Se desactiva |
| Con documentos adjuntos | Se desactiva |
| En algún registro de homologación, como destino u origen, aunque esté revertida | Se desactiva |
| Con usos activos | Se bloquea la eliminación; se ofrece desactivar o reemplazar por otro recurso (homologación con un destino) |
| Homologado | No se elimina; se conserva para auditoría y para revertir |

  SQLite rechaza por sí mismo la eliminación en todos los renglones de la tabla
  menos el primero (trigger `resource_protect_delete`, §8.4.5), así que ni un
  error del dominio ni una sentencia SQL directa pueden borrar información
  histórica. Los usos (M1.3) los protege el dominio y, cuando existan sus
  tablas, sus propias llaves foráneas.
- **RN‑46** Una selección mixta se trata recurso por recurso con una sola
  vista previa («se eliminan 3, se desactivan 5, se bloquean 2») y un solo
  comando.
- **RN‑47** **Depurar catálogo** [D p. 117]: lista los recursos sin usos y sin
  información relacionada, permite marcarlos y desmarcarlos, y elimina los
  marcados en un solo comando;
  los que tienen información relacionada solo se pueden desactivar desde ahí.
  En M1.2, sin usos reales, Depurar advierte que todavía no puede saber qué
  usarán las matrices y pide una confirmación reforzada.
  **La selección empieza siempre vacía** [P]: también cuando existan matrices
  (M1.3), y sin recordar selecciones anteriores. «Marcar todos» marca solo los
  recursos que cumplen las condiciones de eliminación (RN‑45). Sin recursos
  marcados, la depuración no se ejecuta.
  **Dónde se abre:** desde Herramientas [D p. 117] y desde el panel Validación. El
  manual pone el icono «Depurar catálogos» en la ventana Auditoría [D p. 40]; que a
  esa ventana le corresponda aquí Validación es [R], porque las dos señalan errores
  u omisiones. **No se ofrece en una biblioteca** [P]: el manual depura lo que no
  está en la hoja [D p. 117], y una biblioteca no tiene hoja (DP‑2).
- **RN‑48** No hay en M1.2 ninguna herramienta que borre historial (salvo los
  registros de un único precio, junto con su recurso), cotizaciones con renglones aplicados,
  renglones de cotización de un recurso, registros de homologación vigentes o
  revertidos, ni recursos con información relacionada. Un registro de
  homologación nunca se borra para permitir eliminar un recurso. No hay purga
  en M1.2; si algún día se aprueba, será una operación administrativa separada
  de una etapa futura.
- **RN‑49** Desactivar y reactivar no cambian ningún cálculo.
  **Desactivar en lugar de eliminar es una decisión propia de NEODAPUS
  [P, D‑080 y D‑086]**, no un comportamiento confirmado de OPUS: el manual solo dice que
  se elimina tras confirmar [D p. 62]. Un recurso sin usos que ha tenido dos o más
  precios distintos se desactiva para conservar su historial. Mientras está inactivo:
  1. **No se puede elegir para nuevas incorporaciones.** No sale en las búsquedas por
     omisión. Si se pide «incluir inactivos», se ve para consultarlo, pero no se
     transfiere ni se agrega: hay que reactivarlo antes. En M1.2.3 todavía no existe
     ninguna incorporación (la búsqueda solo lleva al catálogo). Lo deben cumplir y
     probar las que lleguen: F5 y copia desde la biblioteca u otra obra (M1.2.6),
     destino de una homologación (M1.2.7) y componentes de matrices (M1.3).
  2. **Su ficha y su historial se consultan** igual que los de uno activo, con todos
     los registros.
  3. **Se reactiva sin perder información:** solo cambian el estado y la hora de
     actualización, también después de guardar y reabrir.
  4. **La eliminación definitiva sigue disponible** si no tiene usos ni información
     relacionada (RN‑44), esté activo o inactivo.

### 5.8 Duplicados y homologación [A DP‑6]

- **RN‑50** «Duplicados posibles» no elimina ni cambia nada: propone grupos con
  el criterio que los juntó (§6.7). Solo agrupa recursos de la **misma
  naturaleza**.
- **RN‑51** Homologar: un destino que se conserva y uno o más orígenes que se
  sustituyen. Se exige **misma naturaleza** y **misma unidad normalizada**;
  ningún origen puede ser el destino ni estar homologado; el destino no puede
  estar homologado. Sin conversiones implícitas ni factores [A].
- **RN‑52** Vista previa obligatoria: recursos que se sustituyen (clave,
  descripción, unidad, costo final, fecha) y usos que se mueven (fuente
  simulada en M1.2; real en M1.3) con el efecto en el costo directo.
- **RN‑53** Efecto: los usos de los orígenes pasan al destino; los orígenes
  quedan `homologado` con referencia al destino y conservan historial,
  cotizaciones, documentos y ficha; el precio del destino no cambia; se guarda
  un **registro de homologación** con el estado anterior de cada origen y los
  usos movidos (para revertir).
- **RN‑54** Reversible: con deshacer en la sesión antes de guardar y, después
  de guardar, con «Revertir homologación» (también cuando se usa deshacer), que
  regresa los orígenes a su estado anterior y sus usos movidos (los que sigan
  existiendo) a su recurso original. El registro **se conserva** con su fecha
  de reversión (`reverted_at`), como auditoría, y nunca se borra. Deshacer una
  reversión ya guardada hace una homologación nueva, con registro propio.
- **RN‑55** El manual sugiere conservar el más reciente [D p. 118]: se propone
  como destino el de precio más reciente; decide el usuario.

### 5.9 Adjuntos [A DP‑7]

> Completadas por las reglas de M1.2.8, en §5.12.

- **RN‑56** Pertenecen a exactamente un recurso, proveedor o cotización, con
  llave foránea real hacia su dueño (§8.3); un adjunto no cambia de dueño. Se
  guardan dentro
  del archivo (obra o biblioteca). Límites: 25 MB por archivo y 300 MB por
  archivo de obra o biblioteca, medidos en bytes reales leídos (no el tamaño
  que informa el sistema); aviso al 80 %.
- **RN‑57** Integridad: se calcula un **hash** al agregar y se guarda con su
  algoritmo; al abrir o restaurar el adjunto se vuelve a calcular y, si no
  coincide, se avisa y no se abre. El algoritmo es SHA‑256 con el crate `sha2`
  [A DP‑17]; se guarda `hash_algorithm = 'sha256'` por si algún día cambia.
- **RN‑58** Nombre: se toma solo el nombre (sin carpeta), máximo 180
  caracteres, sin caracteres de control ni los que Windows prohíbe
  (`< > : " / \ | ? *`), sin nombres reservados de Windows (`CON`, `PRN`, `AUX`,
  `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`), sin punto o espacio al final.
- **RN‑59** Tipo: **lista de tipos permitidos** (no de prohibidos) y
  comprobación del contenido por su firma, no solo por la extensión: PDF;
  imágenes PNG, JPEG, GIF, WEBP, TIFF, BMP; documentos de Office abiertos
  (DOCX, XLSX, PPTX, comprobados como ZIP con su manifiesto de Office y sin
  macros); ODF (ODT, ODS); texto UTF‑8 (TXT, CSV); DXF de texto; DWG por su
  firma. Si la extensión no coincide con el contenido, o el tipo no está en la
  lista, se rechaza con el motivo. Archivos comprimidos genéricos, ejecutables,
  scripts, accesos directos y documentos con macros no se aceptan.
- **RN‑60** Apertura segura: se escribe una **copia temporal** en una carpeta
  privada de la sesión (permisos solo del usuario, nombre aleatorio), con el
  nombre validado y marcada como solo lectura; se verifica el hash; se abre con
  la aplicación que el sistema asocia a ese tipo, pasando la ruta como
  argumento (nunca por una línea de comandos interpretada); la copia temporal se
  borra al cerrar el programa (y las que queden de una sesión anterior se borran
  al iniciar). El programa nunca ejecuta el contenido de un adjunto.
- **RN‑61** Un adjunto agregado y no guardado vive en la carpeta temporal y se
  escribe en el archivo dentro de la transacción del guardado.
- **RN‑62** Quitar un adjunto es una acción explícita sobre ese documento, con
  confirmación, que se deshace en la sesión. Eliminar un recurso o un proveedor
  nunca quita sus adjuntos: con adjuntos se desactivan (RN‑45, RN‑34). Solo al
  eliminar una cotización sin renglones aplicados se borran sus adjuntos, de
  forma explícita y antes que la cotización (RN‑42). Ninguna cascada borra un
  adjunto; solo sus bytes caen con él.
- **RN‑63** El respaldo `.zip` y la restauración conservan los adjuntos byte a
  byte (se comprueba el hash después de restaurar).

### 5.10 Campos personalizados del catálogo

> Completadas por las reglas de M1.2.8, en §5.12.

- **RN‑64** Son distintos de los campos de la hoja (M1.1): se definen para
  recursos con alcance «todos los tipos» o una naturaleza.
- **RN‑65** Tipos: texto, número (con decimales), fecha, sí/no y calculado
  (fórmula sobre campos del recurso: `C_N`, `C_E`, costo base, costo final,
  peso, índices y otros campos numéricos del catálogo). Los campos calculados no
  se pueden usar en las fórmulas de costo, para no crear ciclos.
- **RN‑66** Nombre único en su alcance y distinto de los campos fijos.
- **RN‑67** Eliminar un campo elimina sus valores tras confirmar con el número
  de recursos afectados; se deshace en la sesión.
- **RN‑68** Al copiar de la biblioteca, los valores pasan a los campos de la
  obra con el mismo nombre y tipo; si no existen, se ofrece importarlos.

### 5.11 Archivos, transacciones y recuperación [A DP‑2]

- **RN‑69** Un archivo se identifica por su contenido, no por su extensión:
  `application_id` de SQLite, `app_meta.format` y `app_meta.file_kind`
  (`project` o `library`). Abrir una biblioteca donde se espera una obra (o al
  revés) es un error con un mensaje que dice dónde abrirla. Una extensión que no
  coincide con el contenido se avisa; manda el contenido.
- **RN‑70** Las obras de esquema 1 a 4 no tienen `file_kind`: se reconocen como
  `project` por su `application_id`, y la migración 5 lo escribe.
- **RN‑71** Toda modificación es un comando reversible y atómico (D‑004); los
  lotes son un solo comando.
- **RN‑72** Guardar es una transacción de SQLite (incremental, D‑033); un corte
  a mitad deja el archivo como estaba (D‑037).
- **RN‑72a** **La obra que ya no está en su lugar [P, D‑196, D‑216 a D‑220].** Si al guardar el archivo que se abrió ya
  no está, porque se movió, cambió de nombre o se eliminó, no se crea otro. Se dice qué pasó, los cambios
  siguen en el programa y sin guardar, y se puede regresar el archivo y guardar otra vez o usar «Guardar
  como». Si no se comprobó, el programa no afirma cuál de las tres cosas pasó. En «Guardar como»:
  un nombre nuevo escribe la obra completa, también en el lugar de antes; el archivo movido se reconoce por su
  identidad y se guarda con las comprobaciones de siempre, así que si otra sesión lo cambió no se escribe nada;
  y otro archivo que ya exista no se sustituye. Con la obra en su lugar, «Guardar como» sustituye al archivo
  elegido como siempre, salvo un caso: si otra sesión ya la cambió, ningún archivo de esa misma obra se sustituye,
  tampoco un respaldo idéntico a lo último que esta sesión guardó, y se pide un nombre nuevo (D‑217, D‑218). Lo
  mismo si cambia mientras se está escribiendo, o si está ahí y el sistema no la deja leer o abrir. Una copia vieja
  que quede en el lugar de una obra movida se ve igual que una obra cambiada: la movida no se sustituye hasta
  cambiar esa copia de nombre o de carpeta, y el mensaje lo dice; otra obra que se elija sí, después de que Windows
  lo pregunta. Así lo aprobó Antonio el 29/12/2026 (D‑218). Una obra de esquema 1 a 4 no trae identidad: si otra
  sesión ya la guardó en el formato de hoy, o si se movió y en su lugar hay otra obra, tampoco se sustituye nada
  (D‑219). Si otra sesión quitó un documento que aquí sigue, no se puede guardar con otro nombre, porque ya no está
  en el archivo (decisión 19 de M1.2.8): el mensaje dice cuáles son y que, quitándolos aquí, lo demás sí se guarda. Si la obra tiene documentos guardados en el archivo movido, en uno
  nuevo no se puede guardar, y el mensaje no lo ofrece: se regresa el archivo a su lugar o se elige el movido.
  Un archivo vacío que aparezca en el lugar de la obra tampoco se sobrescribe. Un documento que se quitó se puede
  regresar con Ctrl+Z también después de guardar en la movida.
- **RN‑73** Escribir en la biblioteca usa su propia transacción; si falla, la
  obra no cambia; no se promete atomicidad entre dos archivos y se informa con
  claridad.

### 5.12 Reglas de M1.2.8 (aprobadas el 28/12/2026)

> **Aprobadas por Antonio el 28/12/2026 («Las 30 y construir», D‑177) y en construcción en
> `revision/m1.2.8`.** Completan o cambian la regla de la primera columna, y donde choquen
> vale esta sección. Lo que no se menciona sigue como está. Las decisiones, los detalles y
> las secciones de la tercera columna son los de `PLAN_M1.2.8.md`. Todo es [P], salvo lo que
> cita una página.
>
> El programa publicado en `main` sigue con las reglas anteriores hasta que se autorice
> integrar esta etapa. §8.3, §8.4.7 y §8.5 ya traen lo de esta etapa (D‑178).

**Vocabulario de los campos.** Son dos operaciones y no se mezclan:

- **A. Importar la definición de un campo:** crea en el destino un campo que no existe. Es
  explícita, con su propia confirmación. No trae valores y no cambia un campo que ya
  existe. Es «importar campos» de §10 y lo que RN‑68 llama «se ofrece importarlos».
- **B. Copiar valores:** lleva los valores de un recurso a campos que ya existen y son
  compatibles. **No crea, no cambia y no elimina definiciones.**

| Regla | Qué se aprobó | En el plan |
|---|---|---|
| RN‑65, propiedades | Agregar descripción, comentario, longitud (texto) y formato (número y calculado: numérico, porcentaje o moneda). Las propiedades son [D p. 35 y 38]; sus reglas, [P] | Decisión 1b |
| RN‑65, longitud | Se cuentan puntos de código Unicode del texto que se guarda: `chars().count()` en Rust y `length()` en SQLite. 256 por omisión [D p. 35 y 38], de 1 a 2 000. La misma función en captura, pegado, importación y copia. Nunca se recorta. No se reduce por debajo de lo guardado: se dice qué recursos lo impiden. **Un valor antiguo más largo que el límite** se conserva completo, se avisa y se puede leer; no impide abrir ni guardar y no vuelve «Error» al campo | Detalle 27 y §4.2 |
| RN‑65, porcentaje | Se guarda 12.5, se ve 12.5%, en fórmulas vale 12.5 y se divide entre 100 al aplicarlo. Hacia Excel se escribe con el signo %. Al pegar, un valor sin signo entre −1 y 1, salvo 0, se pregunta celda por celda; lo elegido no cambia las demás celdas y mientras falte una no se pega nada | §4.3 |
| RN‑65, moneda | Código ISO 4217 elegido por el usuario y siempre visible. No convierte, no cambia la moneda de la obra y no forma precios. Un calculado con ese formato exige moneda de salida y advierte si mezcla monedas | §4.4 |
| RN‑65, fórmulas | Resultado solo numérico, un calculado no usa otro y sin dato no hay resultado. Son límites de NEODAPUS | Decisión 3, detalle 26 y §4.5 |
| RN‑65, referencias | Sin corchetes, solo datos y funciones del sistema; entre corchetes, solo campos. Nombres reservados, caracteres admitidos, y rechazo de lo inexistente y de lo ambiguo. Cada referencia se liga al número interno de un solo campo con el analizador que ya existe | Detalle 10 y §4.5.1 |
| RN‑65 y RN‑67, cambios a un campo | Renombrar actualiza las referencias ligadas, por su posición y no por texto, en un solo comando que se deshace. No se elimina un campo del que depende un calculado. No se cambia el tipo con valores capturados (0, No y $0.00 son valores) ni si una fórmula lo impide | Detalle 11 y §4.5.2 |
| RN‑64 | Sin cambio. La interfaz dice el alcance de cada campo, «Todos los recursos» o una naturaleza, y un campo propio no sale en otra | Detalles 20 y 25, y §4.8 |
| RN‑66 | No permitir el mismo nombre en «Todos» y en una naturaleza. Dentro de un archivo se siguen comparando con `norm_v1` | Decisión 2 |
| RN‑68 | Es la operación B. Cinco condiciones para pasar un valor: campo de destino seguro, tipo, formato, moneda y longitud. El destino es seguro si el nombre coincide sin contar mayúsculas y **contando acentos y ñ** («Año» no es «Ano»), o si el usuario lo elige. No se recorta, no se cambia el campo del destino y se dice uno por uno cuáles no pasan. Vale en los dos sentidos y desde otra obra. Si falta el campo, se ofrece la operación A | Detalle 22 y §4.6 |
| RN‑07 a RN‑07e | Pegar valores en campos: vista previa siempre, destinos editables y encabezados solo como sugerencia. Un encabezado que puede ser un costo o un campo se pregunta. Una fecha con dos lecturas la elige el usuario y, mientras falte una, no se pega nada. **Las reglas de los costos y de las fechas del recurso no cambian:** «Fecha» y «Fecha del precio» siguen en día/mes/año, sin preguntar (21F) | Detalle 21, 21F y §4.7 |
| RN‑59 | Agregar HEIC. En TXT, CSV y DXF de texto, además de UTF‑8, solo Windows‑1252. La codificación no se guarda ni se afirma con certeza, y los bytes no se tocan. Ningún otro tipo de archivo | Decisión 5 y §3.4 |
| RN‑57, integridad | Sin cambio: huella al agregar, y si no coincide se avisa y no se abre ese adjunto. La obra sí abre. Se precisa que tampoco se copia a otra obra o biblioteca ni se saca, que el respaldo lo lleva y lo nombra, y que el mensaje dice qué no coincide y no quién lo cambió | Detalle 18 y §3.2, caso C |
| Aviso de repetidos (**función nueva;** RN‑57 no se modifica) | Usa la misma huella SHA‑256 para otra cosa: dos huellas iguales en el mismo dueño avisan de un posible repetido, y la comparación byte por byte lo confirma antes de no agregarlo | Detalle 14 |
| §8.4.7, adjunto sin bytes | Sin cambio: el archivo se rechaza (puntos 3 y 4). Solo para adjuntos se propone un mensaje que no diga la causa, en vez de «el catálogo fue modificado fuera de NEODAPUS» | §3.2, caso A |
| §8.4.7, adjunto con otro tamaño | §8.4.7 no menciona el tamaño; el programa lo revisa desde M1.2.1 y rechaza el archivo. **Vigente por encargo de Antonio:** tratarlo como alterado, según RN‑57 y la aceptación de §10. La obra abre, avisa con las dos medidas, y ese adjunto no se abre, no se copia y no se saca. El tamaño anotado no se corrige. OPUS no documenta este caso. Hasta construirlo queda como está el programa | 18B y §3.2, caso B |
| Error al leer un adjunto | Se distingue de sin contenido y de alterado. No se deja nada a medias (RN‑72) | §3.2, caso D, y §3.6 |
| D‑021 y D‑036, valores ilegibles | Sin cambio: un número, una fecha o un sí/no que no se puede leer impide abrir, también en un campo. Una **definición** mal formada (fórmula, nombre, longitud fuera de 1 a 2 000, o formato que no corresponde) no impide abrir: sale como «Error» y se conserva con sus valores. Un texto más largo que su límite es un valor legible y no una definición mal formada: detalle 27 | Detalles 27 y 30 |
| RN‑58 | También se rechazan los caracteres invisibles o que invierten el texto y los nombres reservados con extensión | Detalle 13 |
| RN‑49, RN‑53 y RN‑54 | Los campos y documentos siguen el estado del recurso (§4.5): el homologado solo se consulta; el destino y el inactivo se editan; al revertir, el sustituido se vuelve a editar. Sin estados nuevos | Detalle 12 y §4.9 |
| §6.9, comparar con la biblioteca | Enseñar las diferencias de campos y los adjuntos de cada lado, con nombre, descripción y tamaño. No se compara su contenido y se dice que ni el nombre ni la cantidad demuestran que sean los mismos. No propone duplicados | Detalle 23 |
| RN‑52 y RN‑54 | La vista previa nombra los documentos y valores que no pasan al que se queda; al revertir siguen en el sustituido | Detalle 24 |
| RN‑60, guardar una copia | Función nueva: sacar un adjunto a una carpeta. Confirma antes de reemplazar, enseñando nombre y carpeta; escribe completo o nada; conserva los bytes; y no toca el adjunto de la obra | Decisión 7 y §3.7 |
| RN‑60 | Si el sistema no tiene aplicación para ese tipo, se dice y se ofrece guardar una copia. Lo que se cambie en la copia temporal no se recoge. Marcar además la copia como archivo de internet en Windows. Es complementario: su conservación depende del disco y la carpeta, y su efecto, de cada programa. No garantiza que sea seguro ni sustituye a un antivirus | Decisión 8, detalle 15 y §3.7 |
| RN‑62 | Separar quitar, recuperar con Ctrl+Z, espacio libre de SQLite y compactar con «Guardar como». No se promete un borrado físico seguro | Detalle 16 y §3.1 |
| RN‑41, RN‑42 y RN‑62 | Quitar el documento de una cotización con precios aplicados no cambia precios, importes, proveedor, renglones ni historial. La confirmación los enseña | Detalle 17 y §3.5 |
| RN‑72 y RN‑73 | «Guardar como», el respaldo y la copia con documentos se cancelan completos si no se puede leer un contenido que hace falta, y el destino no se sustituye | Detalle 19 y §3.6 |
| §8.3, `attachment.description` | Opcional, hasta 256 puntos de código en un renglón. Editarla no cambia los bytes, la huella, el nombre ni la fecha. No cambia la tabla | Detalle 28 |
| RN‑56 y §6.9 | Al copiar un recurso, sus documentos no viajan salvo que se marque la casilla, que empieza sin marcar; antes se ven cantidad y tamaño | Decisión 4 |
| §8.3 y §8.5 | `resource_field` ganaría `description`, `comment`, `max_length`, `format` y `currency`. Obra 8 → 9 y biblioteca 3 → 4, en una sola migración y una sola transacción, que se revierte completa si algo falla. Un campo de texto que ya exista en un archivo tomaría el máximo de 2 000; un valor más largo que eso, puesto con otro programa, se conserva y se avisa. No hay ruta de regreso al formato anterior | Sección 6 |

---

## 6. Flujos de usuario

### 6.1 Alta de un recurso

```mermaid
flowchart TD
    A[Vista de catálogo o Todos] -->|Insert| B{¿Vista Todos?}
    B -->|Sí| C[Elegir naturaleza]
    B -->|No| D[Ventana de alta de la naturaleza]
    C --> D
    D --> E[Capturar clave]
    E -->|Botón Catálogo| Q[Buscador de F5: insertar uno existente]
    E --> F{¿La clave existe en esa naturaleza en la obra?}
    F -->|Sí| G[Aviso: ya existe · ir al recurso]
    F -->|No| H{¿Existe en esa naturaleza en la biblioteca activa?}
    H -->|Sí| I[Ofrecer copiar de la biblioteca con precio, fecha y fórmulas]
    H -->|No| J[Ficha: generales, costos, fórmulas, datos del tipo]
    I -->|Copiar| K[Recurso propio con liga de origen + registro inicial]
    I -->|Capturar nuevo| J
    J --> L[Validar RN-02 a RN-28]
    L -->|Errores| J
    L -->|Bien| M[Comando Alta + registro inicial]
```

La búsqueda de la clave es **dentro de la naturaleza** [A DP‑4]; una clave
igual en otra naturaleza no detiene el alta.

### 6.2 Edición

- En celda (F2): clave, descripción, unidad, familia, subfamilia, `C_N`,
  `C_E`, fecha, índices y campos personalizados; ficha completa con Mayús+F2 o
  doble clic.
- Cambiar costos o fecha agrega historial (RN‑18). En lote: familia y
  subfamilia [D p. 119], estado, proveedor por omisión y campos personalizados.

### 6.3 Baja

```mermaid
flowchart TD
    A[Supr sobre uno o varios recursos] --> B[Calcular usos e información relacionada]
    B --> C[Vista previa por recurso]
    C --> D{Por recurso}
    D -->|Sin usos ni información relacionada| E[Se eliminará]
    D -->|Con historial, cotizaciones, adjuntos o en alguna homologación, aunque esté revertida| F[Se desactivará]
    D -->|Con usos| G[Bloqueado: desactivar o reemplazar]
    D -->|Homologado| H[Se conserva]
    E & F & G & H --> I[Confirmar una vez: un solo comando]
```

### 6.4 Buscador de recursos y F5 [A DP‑9]

El **buscador de recursos** es un componente común. F5 lo abre solo en las
vistas de catálogo; en el resto de los contextos de M1.2 se abre con botones o
menús.

| Desde | Cómo se abre | Busca en | Al aceptar | Etapa |
|---|---|---|---|---|
| Vista de un catálogo o Todos, con el foco en la tabla | **F5**, botón o menú | Biblioteca activa (por omisión), otras obras elegidas, la obra | Copia los marcados a la obra, con liga si vienen de una biblioteca; si la clave ya existe en esa naturaleza, la muestra y ofrece conservarla o actualizar su precio (§6.9) | M1.2 |
| Caja de alta | Botón **«Catálogo»** junto a la clave [D p. 61] | Lo mismo, en la naturaleza desde donde se llamó; desde Todos, en todas | «Agregar recursos» los transfiere a la vista; al cancelar, la caja sigue como estaba | M1.2 |
| Renglones de una cotización | Botón «Agregar renglones…» (Insert) | La obra (o la biblioteca si se edita la biblioteca) | Agrega renglones | M1.2 |
| Ficha, campo Proveedor por omisión | Botón junto al campo | Proveedores | Asigna proveedor | M1.2 |
| Desglose de una matriz | F5 (a definir en M1.3) | Obra, biblioteca, otras obras | Agrega componentes [D p. 10 y 64] | M1.3 |
| Hoja de presupuesto | F5 (a definir en M1.3) | Matrices de la obra y de la biblioteca | Agregar o reemplazar [D p. 65] | M1.3 |
| Cualquier otra vista | F5 | — | Búsqueda global actual, sin cambio | Sin cambio |

**En M1.2.4** el buscador ya existe con la obra como única fuente. Se abre desde la cinta («En
catálogos») y el menú contextual, y al aceptar lleva a los recursos marcados en su catálogo.
Desde M1.2.6, F5 lo abre en los catálogos y busca también en la biblioteca y en otras obras (D‑120 y
D‑150).

Reglas de la tecla F5:

- **No intercepta la escritura**: si el foco está en un campo de texto, una
  celda en edición, un editor de fórmula o cualquier cuadro de diálogo, F5 no
  hace nada nuevo (conserva el comportamiento que ya tenga ese control).
- **Ctrl+F** sigue siendo la búsqueda global en todas partes.
- Dentro del buscador abierto, F5 no hace nada.

```mermaid
flowchart LR
    A[F5] --> B{¿Foco en texto, edición o diálogo?}
    B -->|Sí| X[No interceptar]
    B -->|No| C{¿Vista de catálogo o Todos?}
    C -->|Sí| D[Buscador de recursos · destino: catálogo de la obra]
    C -->|No| E[Búsqueda global actual]
    D --> F[Resultados: clave, descripción, unidad, costo final, fecha, familia, naturaleza, fuente]
    F -->|Enter / doble clic / arrastrar| G[Transferir]
    F -->|Esc| H[Cerrar sin cambios]
```

Parámetros [D p. 63–65 más P]: texto; campo (descripción, clave, clave y
descripción, clave de usuario); posición (cualquier lugar, al inicio); palabras
(todas, al menos una; con «al inicio» y «al menos una», el campo empieza con cualquiera de
ellas [R]); fuentes; filtros por naturaleza, subtipo, familia y
subfamilia; «incluir inactivos» (apagado por omisión [A DP‑14]; se ven, pero no se
transfieren, RN‑49); «precio de
hace más de N días». Los homologados no aparecen. Los resultados muestran la
naturaleza: la misma clave puede salir en varias.

Teclado: el foco empieza en el texto; Enter busca (si ya buscó, transfiere el
seleccionado); ↑↓ mueven en los resultados; Espacio marca; Ctrl+A marca todos;
Enter transfiere los marcados; Esc cierra; Alt+1 a Alt+4 cambian el campo.

### 6.5 Monedas y fórmulas

```mermaid
flowchart TD
    A[Parámetros del proyecto › Monedas] --> B[Moneda de la obra, nacional, extranjera: código, nombre, símbolo, abreviatura, fracción]
    B --> C[TC_N y TC_E: unidades de esa moneda por 1 de la obra]
    C --> D[Vista previa: 3 recursos de ejemplo de la obra con su costo base antes y después]
    D -->|Aceptar| E[Comando: parámetros + recálculo de los costos derivados, sin registros de historial]
    F[Catálogos › Fórmulas de costo] --> G[Por naturaleza: fórmula nacional y extranjera]
    G --> H[Editor: vocabulario permitido, validación en vivo, prueba con un recurso]
    H -->|Aceptar| E
```

En la ficha, la pestaña Precio muestra los datos capturados (`C_N`, `C_E`,
fecha), las partes convertidas `B_N` y `B_E`, el costo base, la fórmula
efectiva de cada parte con su origen (particular o general), los índices y el
costo final con su desglose (`f_N(B_N) + f_E(B_E)`, en moneda de la obra). En
el historial, cada registro muestra el costo final de su momento con la
fotografía de sus parámetros, y la pantalla aclara que puede diferir del actual
si después cambiaron factores o fórmulas (RN‑19).

### 6.6 Precio, cotizaciones y comparativo

```mermaid
sequenceDiagram
    actor U as Usuario
    participant Q as Cotización
    participant C as Catálogo
    participant H as Historial
    U->>Q: Nueva cotización (proveedor, fecha, vigencia, moneda, IVA por omisión)
    U->>Q: Agregar renglones (recurso, unidad cotizada, precio original, IVA y tasa, factor)
    Q-->>U: Precio neto sin IVA y precio comparable, o «incompleto» si falta la tasa
    U->>C: Comparativo de los recursos seleccionados
    C-->>U: Comparables sin IVA, vigentes y vencidas, diferencia contra el vigente
    U->>C: Aplicar como vigente (vista previa de la parte que cambia)
    C->>H: Registro «cotizacion» con datos capturados, fotografía de parámetros y nota
```

### 6.7 Duplicados y homologación

Criterios de «Duplicados posibles» (siempre dentro de la misma naturaleza):

1. Misma clave normalizada (repeticiones heredadas, RN‑04).
2. Misma descripción normalizada y misma unidad.
3. Misma clave de usuario y misma unidad.
4. Descripciones parecidas: coeficiente de Jaccard sobre palabras
   normalizadas ≥ 0.8 (ajustable) y misma unidad. Las palabras de enlace, como
   «de», «en» o «con», no cuentan [P]. Aislamiento del cable y pared del tubo pueden
   descartar la coincidencia, como se dice abajo.
5. Mismo `origin_uid` (el mismo recurso de biblioteca copiado dos veces).

**Misma clave o mismo origen, con otra unidad (criterios 1 y 5)** [P]. Si la unidad
normalizada es distinta, no se juntan en el grupo: salen aparte, con el motivo, y no
se pueden homologar (RN‑51). El manual solo recomienda verificar la unidad
[D p. 118].

**Atributos técnicos en las descripciones parecidas (criterio 4)** [P]. Es una
decisión propia de NEODAPUS; el manual no lo dice.

- **Solo dos atributos descartan una coincidencia:** el aislamiento del cable y la
  pared del tubo (delgada o gruesa), cuando los dos recursos lo especifican y es
  distinto.
- **Si uno de los dos no lo especifica, no hay contradicción:** se puede proponer y
  se resalta el dato que falta.
- **Las demás diferencias solo se resaltan,** sin descartar: calibre, amperaje,
  voltaje, longitud, capacidad, marca, color, modelo y otros datos.

Estos atributos no son la unidad del recurso. Para homologar se sigue exigiendo la
misma naturaleza y la misma unidad normalizada (RN‑51).

**Sin cadenas de homologación** [P]. Lo impiden dos reglas que se complementan:

- RN‑51: ni el destino ni un origen pueden estar ya homologados.
- §8.6: el recurso al que apunta `merged_into` no puede estar homologado. Por eso
  uno que ya sustituye a otros no se puede homologar en un tercero mientras esa
  homologación siga vigente. Primero se revierte (RN‑54) y después se hace la nueva.

```mermaid
flowchart TD
    A[Duplicados posibles] --> B[Grupos por naturaleza con su criterio]
    B --> C[Marcar los que sí son el mismo y elegir el que se conserva]
    C --> D{¿Misma naturaleza y misma unidad normalizada?}
    D -->|No| E[Bloqueado con motivo]
    D -->|Sí| F[Vista previa: recursos sustituidos y usos que se mueven]
    F -->|Homologar| G[Un comando + registro de homologación]
    F -->|Cancelar| H[Nada cambia]
    G --> I[Revertir homologación cuando se pida; el registro se conserva]
```

### 6.8 Consulta de utilización («Dónde se usa»)

- **M1.2:** panel inferior que sigue al recurso seleccionado [D p. 120], con
  columnas: dónde (matriz, concepto o versión), C (identificador de recurso
  compuesto, «+») [D p. 120], clave, tipo [D p. 120, en la figura], descripción, unidad,
  cantidad, rendimiento, total del recurso ahí y si es de la obra de trabajo o
  de una versión. Con la fuente real vacía muestra: «Sin usos registrados. Los
  usos en matrices se calculan a partir de M1.3», y lista lo que sí hay
  (historial, cotizaciones, adjuntos, liga). Las pruebas usan la fuente
  simulada para comprobar panel, navegación, baja y homologación.
- **M1.3:** fuente real con las composiciones; cantidades, rendimientos y
  totales reales; doble clic abre la matriz y «Subir» muestra dónde se usa esa
  matriz; edición de cantidad y rendimiento desde el panel [D p. 10].

### 6.9 Biblioteca

```mermaid
flowchart TD
    A[Insumos › Biblioteca] --> B{¿Hay biblioteca activa?}
    B -->|No| C[Crear .neodapuslib · registrar una existente]
    B -->|Sí| D[Explorar en solo lectura · cambiar la activa]
    D --> E[Copiar a la obra: vista previa con conflictos por naturaleza y clave]
    D --> F[Editar biblioteca: abre su archivo para escribir]
    A --> G[Comparar obra con biblioteca]
    G --> H[Diferencias por recurso ligado: costos, fecha, fórmulas, datos]
    H --> I[Seleccionar recursos y datos] --> J[Confirmar: un comando + historial «biblioteca»]
    A --> K[Enviar a la biblioteca] --> L[Comparación, selección y confirmación] --> M[Escribir la biblioteca en su transacción]
```

Al copiar entre archivos, las partes del costo se copian por su moneda: si la
obra no tiene la moneda extranjera que usa el recurso, o los códigos de moneda
nacional difieren, ese recurso no se copia y la vista previa dice por qué.

Decisiones de Antonio del 26/12/2026 para copiar (D‑150), todas [P]:

- **Clave que ya existe en esa naturaleza:** nunca se crea otra. Se muestra el
  recurso existente y se elige conservarlo, que es lo que viene elegido, o
  actualizar su precio. Lo demás de su ficha no se toca.
- **Proveedor:** no se asigna por coincidencia de nombre. Se muestra el de origen
  y se puede elegir uno activo del destino; si no, el recurso queda sin proveedor.
- **Fórmula particular con un importe fijo** (como «mínimo 60») entre archivos con
  distinta moneda de obra: se advierte y se pide confirmar antes de copiar. La
  fórmula se copia igual.
- **Obra que no dice su moneda:** se puede buscar en ella, pero no copiar hasta
  abrirla y configurarla (D‑072).
- **Precio en cero o más viejo que el de la obra:** aviso informativo en la
  comparación; no cambia lo elegido.
- **Parte del costo que el otro archivo no trae** (D‑151): si aquí hay costo en
  una moneda y allá no viene, se pregunta si se conserva o queda en cero. Un cero
  escrito cuenta como precio, no como parte que falta. Vale igual al copiar, al
  actualizar desde la biblioteca y al enviar a ella.
- **Otra unidad** (D‑154): el precio de un recurso que ya existe no se actualiza si
  la unidad del otro archivo es distinta. Se conserva completo, se dicen las dos
  unidades y no se puede forzar. Es por recurso: los demás sí se actualizan. Al
  comparar, «Marcar todo» tampoco pasa la unidad de ese recurso; se puede marcar
  a mano, y se dice en qué unidad quedaría leído su precio (D‑158).
- **Precio vacío en el otro archivo** (D‑155): no hay nada que actualizar y se
  conserva el que hay, también en compuestos, matrices y equipo de costo horario.
- **Filtro por costo en el buscador** (D‑156): compara números y no convierte. Si
  las fuentes elegidas tienen monedas distintas, o alguna no dice la suya, se aclara.
- **Redondeo:** una biblioteca muestra sus costos con el criterio normal del
  programa; lo copiado usa el de la obra.

---

## 7. Propuesta de interfaz

Se conserva la identidad de M1.0–M1.1: cinta por tareas con pestañas fijas
(Inicio, Informes, Vista) y pestañas de la vista activa («Principal»,
«Herramientas») [D p. 60], explorador lateral, área acoplable, panel
contextual inferior, barra de estado, paleta grafito y azul de ingeniería e
íconos propios (D‑009, D‑010). Tablas densas de escritorio.

### 7.1 Acceso y navegación

```mermaid
flowchart LR
    X[Explorador › Insumos] --> T[Todos los insumos]
    X --> K[Los 8 catálogos]
    X --> FA[Familias y subfamilias]
    X --> FO[Fórmulas de costo]
    X --> PR[Proveedores]
    X --> CO[Cotizaciones]
    X --> BI[Biblioteca de referencia]
    T & K --> P[Panel inferior: Dónde se usa · Precios · Cotizaciones · Adjuntos · Campos]
    DO[Datos de la obra] --> MO[Pestaña Monedas]
```

### 7.2 Vista de catálogo

```
┌ Materiales · 1 284 recursos · Biblioteca activa: Materiales JADA 2026 ──────────────────────────────────┐
│ [Buscar en la vista…] [Familia ▾] [Subfamilia ▾] [Activos ▾] [Sin precio reciente ▾]  ⟲ quitar filtros    │
├───┬──────────┬────────────────────────────┬──────┬────────────┬──────────┬─────────┬─────────┬───────────┤
│ ● │ Clave ▲  │ Descripción                │Unidad│ Familia    │Subfamilia│ Costo MN│ Costo ME│Costo final│
│ ● │ MAT-0012 │ Cable THW-LS cal. 12 …     │ m    │ Conductores│ Cobre    │  $18.40 │      —  │   $18.40  │
│ ○ │ MAT-0013 │ Cable THW-LS cal. 10 …     │ m    │ Conductores│ Cobre    │  $27.15 │      —  │   $27.15  │ ← inactivo
├───┴──────────┴────────────────────────────┴──────┴────────────┴──────────┴─────────┴─────────┴───────────┤
│ Panel: [Dónde se usa] [Precios] [Cotizaciones] [Adjuntos] [Campos]                                        │
│ Dónde se usa · MAT-0012 · Sin usos registrados. Los usos en matrices se calculan a partir de M1.3.        │
└───────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

(Cifras de ejemplo, no son datos.)

- Columna ●: estado, liga a biblioteca, adjuntos, advertencias (sin costo,
  precio viejo, clave repetida heredada, error de fórmula).
- Columnas de costo: «Costo MN», «Costo ME» (si hay moneda extranjera), «Costo
  base» y «Costo final» en moneda de la obra, con los símbolos de cada moneda.
- Ordenar, filtros por columna (D‑035), agrupar por familia, subfamilia,
  naturaleza o proveedor [D p. 66–70]; columnas configurables por catálogo;
  selección múltiple; edición en celda.
- Las columnas, su orden y su ancho se guardan con la obra; el orden de los renglones, los
  filtros y los grupos, no (D‑117 y D‑118). En «Precio reciente» se escribe
  de cuántos días y quedan los recursos con un precio más viejo; los que no tienen precio salen aparte (D‑142).
- El proveedor es columna, filtro y grupo en Todos, Materiales, Equipo y Trabajos. La columna empieza
  oculta. Pegar no cambia el proveedor (D‑142).
- «Distinto de» y «no contiene» enseñan también los recursos que no tienen el dato, en todas las
  columnas (decisión de Antonio, D‑128). «Está vacío» es sin capturar: un costo en cero no lo es.
- **Diferencia con OPUS sin resolver.** El manual trae el operador «No está entre» y las uniones «Y no» y
  «O no» [D págs. 69 y 70], y también «Es como», «No es como», «Es cualquier» y «No es ninguno» [D pág. 70].
  NEODAPUS no los tiene (D‑196). «Es como» y «No es como» parecen quedar cubiertos por «Contiene» y «No
  contiene», que tampoco distinguen mayúsculas [R]. No se consideran equivalentes a lo que hay, aunque algunos
  casos se puedan escribir con dos condiciones. Se ven en la revisión de pantallas, antes de cerrar M1.

### 7.3 Ficha (alta y modificación)

Una sola ventana para agregar y modificar [D p. 62], con pestañas:

1. **General**: naturaleza (solo lectura), subtipo, clave, clave de usuario,
   descripción, unidad (lista + libre; «porcentual»), fecha del recurso (RN‑17a),
   familia y subfamilia, compuesto, estado.
2. **Precio**: datos capturados (`C_N`, `C_E`, fecha del precio), proveedor por omisión;
   partes convertidas, costo base y final calculados con su desglose (§6.5);
   historial (solo lectura, cada registro con la fotografía de sus parámetros y
   sus resultados de ese momento; solo la nota se puede editar). «Ver» abre el registro
   completo y repite la cuenta con esos parámetros (D‑141).
3. **Fórmulas e índices**: fórmula particular nacional y extranjera (vacía =
   usa la general, que se muestra), índices 1–3 y 4–6, prueba en vivo.
4. **Datos del tipo**: los del Anexo B.
5. **Datos adicionales**: peso, índice INEGI, especificaciones.
6. **Campos** personalizados.
7. **Adjuntos**.

Botones: Aceptar (Enter fuera de campos de texto multilínea), Cancelar (Esc),
Aceptar y nuevo (Ctrl+Enter). Errores junto al campo y en lenguaje claro
(«La clave MAT-0012 ya la usa otro material»).

### 7.4 Monedas (Datos de la obra)

```
┌ Monedas ─────────────────────────────────────────────────────────────────────┐
│            Código  Nombre            Símbolo  Abrev.  Fracción  Factor         │
│ De la obra [MXN ]  [Pesos        ]   [$ ]     [MN ]   [centavos] 1 (fijo)       │
│ Nacional   [MXN ]  [Pesos        ]   [$ ]     [MN ]   [centavos] 1 (= obra)     │
│ Extranjera [USD ]  [Dólares      ]   [US$]    [USD]   [centavos] [0.05     ]    │
│ El factor es cuántas unidades de esa moneda equivalen a 1 unidad de la obra   │
│ (aquí: 0.05 dólares por cada peso). Costo base = MN / factor + ME / factor.    │
└──────────────────────────────────────────────────────────────────────────────┘
```

### 7.5 Familias, buscador, proveedores, cotizaciones

- **Familias**: árbol de dos niveles a la izquierda con conteos; recursos de la
  rama a la derecha con su naturaleza; agregar, renombrar, fusionar, eliminar
  con destino; arrastrar recursos al árbol.
- **Buscador**: texto, campo, posición, palabras, fuentes (biblioteca activa,
  obras), naturaleza, familia, subfamilia, incluir inactivos; resultados con
  casilla, clave, descripción, unidad, naturaleza, costo final, fecha y fuente.
- **Proveedores**: nombre, RFC, ciudad, contacto, cotizaciones, última, activo.
- **Cotizaciones**: encabezados (proveedor, fecha, vigencia, folio, moneda, IVA
  por omisión, estado vigente/vencida/anulada) y renglones (recurso,
  descripción del proveedor, unidad cotizada, precio original, IVA, tasa,
  factor, precio neto, precio comparable, diferencia contra el vigente,
  «incompleto» si falta la tasa).
- **Comparativo**: recurso × proveedor con precios comparables sin IVA; resalta
  el menor vigente; aplicar el menor o elegir por celda.

### 7.6 Menús contextuales y teclado

| Acción | Tecla | Menú |
|---|---|---|
| Agregar recurso | Insert | Principal › Datos |
| Ficha | Mayús+F2 / doble clic | contextual |
| Editar celda | F2 | contextual |
| Eliminar o desactivar (según RN‑45) | Supr | contextual |
| Buscador de recursos | F5 (solo vistas de catálogo, foco en la tabla) | Principal › Buscar |
| Búsqueda global | Ctrl+F | Inicio |
| Copiar / pegar con Excel | Ctrl+C / Ctrl+V | Principal › Portapapeles [D p. 60] |
| Cambiar familia | Ctrl+Mayús+F | Herramientas |
| Activar / desactivar | Ctrl+Mayús+D | contextual |
| Homologar… / Revertir homologación | — | Herramientas [D p. 117] |
| Duplicados posibles | — | Herramientas |
| Depurar catálogo | — | Herramientas [D p. 117] y Validación [D p. 40, R] |
| Dónde se usa | Ctrl+U | Herramientas [D p. 120] |
| Adjuntar | Ctrl+Mayús+J | Herramientas [D p. 121] |
| Fórmulas de costo | — | Herramientas |
| Comparar con biblioteca / Enviar a la biblioteca | — | Herramientas |
| Deshacer / rehacer | Ctrl+Z / Ctrl+Y | (ya existe) |

### 7.7 Mensajes, estados vacíos, carga y errores

- Vacío: «El catálogo de Materiales está vacío. Agregue un recurso (Insert),
  péguelo desde Excel (Ctrl+V) o tráigalo de una biblioteca (F5).»
- Vacío por filtro: «Ningún recurso cumple los filtros. Quitar filtros.»
- Biblioteca no encontrada: aviso no bloqueante con «Buscar archivo…»; las
  ligas siguen y se marcan «biblioteca no disponible»; la obra funciona igual.
- Biblioteca de una versión futura: se rechaza con un aviso claro, igual que una obra (§8.5, D‑150).
- Archivo del tipo equivocado: «Este archivo es una biblioteca de NEODAPUS.
  Ábrala desde Insumos › Biblioteca.» (y al revés).
- Error de fórmula: celda «Error» con el motivo en la información emergente y
  en el panel de validación.
- Carga: la búsqueda en una fuente grande muestra avance, se cancela con Esc y
  no congela la interfaz (hilo aparte con resultados por canal).
- Confirmaciones solo para lo que elimina, desactiva o cambia muchos registros,
  con el número exacto de cada cosa.

---

## 8. Modelo de datos

### 8.1 Entidades

```mermaid
erDiagram
    CURRENCY ||--o{ RESOURCE : "convierte"
    COST_FORMULA }o--|| CURRENCY : "por moneda"
    RESOURCE ||--o| RESOURCE_MATERIAL : "datos"
    RESOURCE ||--o| RESOURCE_LABOR : "datos"
    RESOURCE ||--o| RESOURCE_EQUIPMENT : "datos"
    RESOURCE ||--o| RESOURCE_WORK : "datos"
    FAMILY ||--o{ FAMILY : "subfamilias"
    FAMILY ||--o{ RESOURCE : "clasifica"
    SUPPLIER ||--o{ RESOURCE : "proveedor por omisión"
    RESOURCE ||--o{ PRICE_RECORD : "historial"
    SUPPLIER ||--o{ QUOTE : "emite"
    QUOTE ||--o{ QUOTE_LINE : "renglones"
    RESOURCE ||--o{ QUOTE_LINE : "cotizado en"
    QUOTE_LINE ||--o{ PRICE_RECORD : "aplicado como"
    RESOURCE ||--o{ MERGE_RECORD : "destino"
    MERGE_RECORD ||--|{ MERGE_SOURCE : "orígenes"
    RESOURCE_FIELD ||--o{ RESOURCE_VALUE : "define"
    RESOURCE ||--o{ RESOURCE_VALUE : "valores"
    ATTACHMENT ||--|| ATTACHMENT_BLOB : "bytes"
    RESOURCE ||--o| RESOURCE_ORIGIN : "liga a biblioteca (solo obra)"
```

| Entidad | Responsabilidad | Obra | Biblioteca |
|---|---|---|---|
| `Currency` | Moneda de la obra, nacional y extranjera, con su factor | ✓ | ✓ |
| `CostFormula` | Fórmula general por naturaleza y moneda | ✓ | ✓ |
| `Resource` (ampliada) | Ficha común: ids, naturaleza, clave, costos, fórmulas particulares, índices, estado | ✓ | ✓ |
| `MaterialData`, `LaborData`, `EquipmentData`, `WorkData` | Datos particulares (Anexo B) | ✓ | ✓ |
| `Family` | Familia o subfamilia | ✓ | ✓ |
| `Supplier` | Proveedor | ✓ | ✓ |
| `PriceRecord`, `PriceHistory` | Registro del historial con datos capturados, fotografía de parámetros y resultados; historial de un recurso, solo agregable | ✓ | ✓ |
| `Quote`, `QuoteLine` | Cotización con IVA | ✓ | ✓ |
| `MergeRecord`, `MergeSource` | Homologación, estado anterior y usos movidos | ✓ | ✓ |
| `ResourceField`, `ResourceValue` | Campos del catálogo | ✓ | ✓ |
| `Attachment`, `AttachmentBlob` | Metadatos con hash; bytes aparte | ✓ | ✓ |
| `ResourceOrigin` | Liga a la biblioteca de la que se copió | ✓ | — |
| `LibraryInfo` | Nombre y descripción de la biblioteca | — | ✓ (`app_meta`) |

Herramienta, auxiliar, matriz y flete no tienen tabla particular en M1.2 (el
subtipo de herramienta va en `resource.subkind`).

`PriceRecord` y `PriceHistory` (diseño, no código aplicado):

```rust
pub struct CapturedPrice { pub national: Option<Money>, pub foreign: Option<Money>, pub date: Date }
pub enum FormulaSource { General, Particular, None }
pub struct PriceSnapshot {              // parámetros vigentes al registrar
    pub currency_obra: CurrencyCode, pub currency_national: CurrencyCode, pub currency_foreign: Option<CurrencyCode>,
    pub factor_national: Decimal, pub factor_foreign: Option<Decimal>,
    pub formula_national: String, pub formula_national_source: FormulaSource,
    pub formula_foreign: String, pub formula_foreign_source: FormulaSource,
    pub indices: [Option<Decimal>; 6],
    pub rounding: RoundingStrategy, pub calc_version: u32,
}
pub struct PriceRecord {
    pub id: PriceRecordId, pub resource: ResourceId,
    pub captured: CapturedPrice, pub previous: Option<CapturedPrice>,
    pub snapshot: PriceSnapshot,
    pub base_cost: Money, pub final_cost: Result<Money, String>,   // resultado de ese momento
    pub recorded_at: UtcDateTime, pub origin: PriceOrigin,
    pub quote_line: Option<QuoteLineId>, pub note: String,
}
pub struct PriceHistory(Vec<PriceRecord>);  // orden por id; solo push y cambio de nota
```

`PriceHistory::matches(&ficha)` compara solo `captured` del último registro
con la ficha (RN‑19); nunca compara `base_cost` ni `final_cost`.

### 8.2 Identificadores

- Ids locales enteros de 1 a `i64::MAX − 1` para todas las tablas, con
  contadores en `app_meta` (`next_family_id`, …), validados al abrir.
- `resource.uid`: UUID v4 en texto (36 caracteres, minúsculas); se genera al
  crear; único dentro del archivo (índice único); se copia como `origin_uid`.
- `app_meta.file_uid`: UUID v4 del archivo.
- Generación con la dependencia **directa** `uuid` (característica `v4`)
  [A DP‑8], declarada en el crate que crea los recursos; se recomienda
  `neodapus-app`, para que el dominio reciba el `uid` ya hecho y siga siendo
  determinista en pruebas (se confirma al implementar M1.2.1).

### 8.3 Esquema propuesto

Propuesta de diseño, no SQL aplicado. Reglas vigentes: no se edita una
migración publicada; números como TEXTO decimal; fechas `AAAA-MM-DD`; fechas y
horas ISO 8601 en UTC; la migración corre en memoria al abrir y el archivo
cambia al guardar.

**Tablas de catálogo compartidas** (las mismas en obra y biblioteca, definidas
una sola vez en el código como «esquema de catálogo v1»). Se listan en el orden
en que se crean, para que cada referencia exista antes:

```sql
CREATE TABLE currency (
    role         TEXT PRIMARY KEY CHECK (role IN ('obra','nacional','extranjera')),
    code         TEXT NOT NULL,                -- ISO 4217
    name         TEXT NOT NULL DEFAULT '',
    symbol       TEXT NOT NULL DEFAULT '',
    abbreviation TEXT NOT NULL DEFAULT '',
    fraction     TEXT NOT NULL DEFAULT '',     -- nombre de la fracción, para importes en letra
    factor       TEXT NOT NULL                 -- unidades de esta moneda por 1 de la obra; '1' en 'obra'
);

CREATE TABLE cost_formula (
    kind       TEXT NOT NULL,                  -- clave de ResourceKind
    part       TEXT NOT NULL CHECK (part IN ('nacional','extranjera')),
    expression TEXT NOT NULL,                  -- vocabulario de RN‑23; se evalúa en moneda de la obra
    PRIMARY KEY (kind, part)
);

CREATE TABLE family (
    id         INTEGER PRIMARY KEY,
    parent_id  INTEGER REFERENCES family (id),
    name       TEXT NOT NULL,
    name_norm  TEXT NOT NULL,
    sort_index INTEGER NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX family_sibling_name ON family (IFNULL(parent_id, 0), name_norm);

CREATE TABLE supplier (
    id INTEGER PRIMARY KEY, name TEXT NOT NULL, name_norm TEXT NOT NULL UNIQUE,
    rfc TEXT NOT NULL DEFAULT '', contact TEXT NOT NULL DEFAULT '',
    phone TEXT NOT NULL DEFAULT '', email TEXT NOT NULL DEFAULT '',
    city TEXT NOT NULL DEFAULT '', notes TEXT NOT NULL DEFAULT '',
    active INTEGER NOT NULL DEFAULT 1
);

-- resource: en la obra ya existe (migración 1) y se amplía con ALTER TABLE
-- (§8.5); en la biblioteca se crea completa. Las columnas que deciden un trigger
-- o el índice parcial se declaran igual en los dos casos (ver abajo). Todas:
--   id, kind, code, description, unit,
--   uid, code_norm, legacy_dup (0/1), user_code, subkind, is_compound, percent_base,
--   family_id → family, supplier_id → supplier,
--   cost_national, cost_foreign, cost_date, cost_origin ('capturado'|'composicion'),
--   formula_national, formula_foreign, index1 … index6,
--   weight_kg, inegi_index, specs,
--   status ('activo'|'inactivo'|'homologado'), merged_into → resource,
--   created, updated,
--   resource_date (fecha del recurso, RN‑17a; desde obra 6 / biblioteca 2)
-- family_id, supplier_id y merged_into: REFERENCES … ON DELETE RESTRICT.
-- code_norm y legacy_dup: los protegen la función neodapus_norm, los triggers y el índice de §8.4.
-- Los costos base y final no son columnas: son datos derivados (RN‑16).
-- (la obra conserva además las columnas antiguas family y cost, sin uso desde el esquema 5)

CREATE TABLE resource_material (resource_id INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    brand TEXT NOT NULL DEFAULT '', country TEXT NOT NULL DEFAULT '',
    origin TEXT CHECK (origin IN ('nacional','extranjero')));
CREATE TABLE resource_labor (resource_id INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    imss_class TEXT NOT NULL DEFAULT '');          -- FSR y demás: M1.4, migración propia
CREATE TABLE resource_equipment (resource_id INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    ownership TEXT CHECK (ownership IN ('propio','rentado','rentado_compra')),
    owner TEXT NOT NULL DEFAULT '',                 -- propietario; desde obra 6 / biblioteca 2
    origin TEXT CHECK (origin IN ('nacional','extranjero')),
    brand TEXT NOT NULL DEFAULT '', model TEXT NOT NULL DEFAULT '',
    plates TEXT NOT NULL DEFAULT '', serial TEXT NOT NULL DEFAULT '',
    country TEXT NOT NULL DEFAULT '', capacity TEXT NOT NULL DEFAULT '',
    useful_life_hours TEXT, hours_used TEXT);       -- costo horario: M1.5, migración propia
CREATE TABLE resource_work (resource_id INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    scope TEXT NOT NULL DEFAULT '');

CREATE TABLE quote (
    id INTEGER PRIMARY KEY,
    supplier_id INTEGER NOT NULL REFERENCES supplier (id) ON DELETE RESTRICT,
    quote_date TEXT NOT NULL, valid_until TEXT,
    folio TEXT NOT NULL DEFAULT '',
    currency_role TEXT NOT NULL CHECK (currency_role IN ('nacional','extranjera')),
    default_tax_mode TEXT NOT NULL CHECK (default_tax_mode IN ('sin_iva','con_iva')),
    default_tax_rate TEXT,                          -- NULL = sin indicar
    status TEXT NOT NULL DEFAULT 'vigente' CHECK (status IN ('vigente','anulada')),
    notes TEXT NOT NULL DEFAULT ''
);
CREATE TABLE quote_line (
    id INTEGER PRIMARY KEY,
    quote_id INTEGER NOT NULL REFERENCES quote (id) ON DELETE RESTRICT,       -- nunca en cascada
    resource_id INTEGER NOT NULL REFERENCES resource (id) ON DELETE RESTRICT, -- nunca en cascada
    sort_index INTEGER NOT NULL,
    supplier_description TEXT NOT NULL DEFAULT '',
    quoted_unit TEXT NOT NULL,
    original_price TEXT NOT NULL,                   -- tal como lo dio el proveedor
    tax_mode TEXT NOT NULL CHECK (tax_mode IN ('sin_iva','con_iva')),
    tax_rate TEXT,                                  -- obligatorio si con_iva (dominio)
    unit_factor TEXT NOT NULL DEFAULT '1',          -- unidades cotizadas por unidad del recurso
    net_price TEXT,                                 -- calculado; NULL si incompleto
    comparable_price TEXT                           -- calculado; NULL si incompleto
);
CREATE INDEX quote_line_resource ON quote_line (resource_id);

CREATE TABLE price_record (
    id INTEGER PRIMARY KEY,
    -- CASCADE con guardia: los triggers de §8.4.5 impiden borrar un recurso que ha
    -- tenido más de un precio y borrar un registro de un recurso que existe.
    resource_id INTEGER NOT NULL REFERENCES resource (id) ON DELETE CASCADE,
    -- datos capturados (RN‑16)
    cost_national TEXT, cost_foreign TEXT,
    price_date TEXT,                                             -- NULL = sin precio (rev. 2.5)
    prev_cost_national TEXT, prev_cost_foreign TEXT, prev_price_date TEXT,
    -- fotografía de los parámetros de ese momento (RN‑18)
    currency_obra TEXT NOT NULL, currency_national TEXT NOT NULL, currency_foreign TEXT,
    factor_national TEXT NOT NULL, factor_foreign TEXT,          -- TC_N y TC_E
    formula_national TEXT NOT NULL DEFAULT '',                   -- texto de la fórmula efectiva
    formula_national_source TEXT NOT NULL CHECK (formula_national_source IN ('general','particular','ninguna')),
    formula_foreign TEXT NOT NULL DEFAULT '',
    formula_foreign_source TEXT NOT NULL CHECK (formula_foreign_source IN ('general','particular','ninguna')),
    index1 TEXT, index2 TEXT, index3 TEXT, index4 TEXT, index5 TEXT, index6 TEXT,
    rounding_strategy TEXT NOT NULL,
    calc_version INTEGER NOT NULL,
    -- resultados de ese momento (no se recalculan)
    base_cost TEXT,                                              -- NULL si no hay precio
    final_cost TEXT,                                             -- NULL si la fórmula dio error
    final_error TEXT,                                            -- motivo del error, o NULL
    recorded_at TEXT NOT NULL,
    origin TEXT NOT NULL CHECK (origin IN
      ('alta','captura','cotizacion','biblioteca','pegado','edicion_masiva','migracion','correccion','deshacer',
       'eliminacion')),
    quote_line_id INTEGER REFERENCES quote_line (id) ON DELETE RESTRICT,
    note TEXT NOT NULL DEFAULT '',                               -- lo único que se puede cambiar
    -- sin precio: sin costos, sin fecha y sin resultados, y solo con tres orígenes
    CHECK ((price_date IS NULL) = (cost_national IS NULL AND cost_foreign IS NULL)),
    CHECK ((price_date IS NULL) = (base_cost IS NULL)),
    CHECK ((final_cost IS NOT NULL) + (final_error IS NOT NULL) = (price_date IS NOT NULL)),
    CHECK (CASE WHEN price_date IS NULL THEN origin IN ('eliminacion','deshacer','correccion')
                                             AND quote_line_id IS NULL
                ELSE origin <> 'eliminacion' END)
);
CREATE INDEX price_record_resource ON price_record (resource_id, recorded_at);

CREATE TABLE merge_record (
    id INTEGER PRIMARY KEY,
    target_id INTEGER NOT NULL REFERENCES resource (id) ON DELETE RESTRICT,
    merged_at TEXT NOT NULL,
    reverted_at TEXT,
    note TEXT NOT NULL DEFAULT ''
);
CREATE TABLE merge_source (
    merge_id INTEGER NOT NULL REFERENCES merge_record (id) ON DELETE RESTRICT,
    source_id INTEGER NOT NULL REFERENCES resource (id) ON DELETE RESTRICT,
    prev_status TEXT NOT NULL CHECK (prev_status IN ('activo','inactivo')),
    moved_uses TEXT NOT NULL DEFAULT '[]',          -- usos movidos; M1.3 define su forma
    PRIMARY KEY (merge_id, source_id)
);

CREATE TABLE resource_field (
    id INTEGER PRIMARY KEY, sort_index INTEGER NOT NULL,
    scope TEXT NOT NULL,                            -- 'todos' o la clave de una naturaleza
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('texto','numero','fecha','sino','formula')),
    decimals INTEGER NOT NULL DEFAULT 0,
    expression TEXT NOT NULL DEFAULT '',
    -- M1.2.8 (obra 9, biblioteca 4). Una longitud o un formato inválido no los rechaza la
    -- tabla: los revisa el programa, para poder abrir la obra y avisar
    description TEXT NOT NULL DEFAULT '',
    comment TEXT NOT NULL DEFAULT '',
    max_length INTEGER,                             -- solo en los de texto
    format TEXT NOT NULL DEFAULT '',                -- '', 'porcentaje' o 'moneda'
    currency TEXT NOT NULL DEFAULT ''               -- código, solo con formato 'moneda'
);
CREATE TABLE resource_value (
    resource_id INTEGER NOT NULL REFERENCES resource (id) ON DELETE CASCADE,
    field_id INTEGER NOT NULL REFERENCES resource_field (id) ON DELETE CASCADE,
    value TEXT NOT NULL,
    PRIMARY KEY (resource_id, field_id)
);

CREATE TABLE attachment (
    id INTEGER PRIMARY KEY,
    -- dueño: exactamente uno, con llave foránea real; nunca se borra en cascada
    resource_id INTEGER REFERENCES resource (id) ON DELETE RESTRICT,
    supplier_id INTEGER REFERENCES supplier (id) ON DELETE RESTRICT,
    quote_id    INTEGER REFERENCES quote (id) ON DELETE RESTRICT,
    file_name TEXT NOT NULL,
    media_type TEXT NOT NULL,                       -- tipo comprobado por firma
    size_bytes INTEGER NOT NULL CHECK (size_bytes BETWEEN 0 AND 26214400),
    hash_algorithm TEXT NOT NULL,
    hash TEXT NOT NULL,
    added TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    CHECK ((resource_id IS NOT NULL) + (supplier_id IS NOT NULL) + (quote_id IS NOT NULL) = 1)
);
CREATE INDEX attachment_resource ON attachment (resource_id) WHERE resource_id IS NOT NULL;
CREATE INDEX attachment_supplier ON attachment (supplier_id) WHERE supplier_id IS NOT NULL;
CREATE INDEX attachment_quote ON attachment (quote_id) WHERE quote_id IS NOT NULL;
CREATE TABLE attachment_blob (
    attachment_id INTEGER PRIMARY KEY REFERENCES attachment (id) ON DELETE CASCADE,
    data BLOB NOT NULL
);
```

Definición obligatoria de las columnas de `resource` que deciden un trigger o
el índice parcial. En la obra son estas sentencias `ALTER TABLE` (válidas en
SQLite: sin `UNIQUE` y con valor por omisión no nulo donde hay `NOT NULL`;
SQLite comprueba cada `CHECK` contra las filas existentes al agregar la
columna, y todas toman el valor por omisión). En la biblioteca, el `CREATE
TABLE resource` lleva exactamente las mismas definiciones de columna.

```sql
ALTER TABLE resource ADD COLUMN uid TEXT NOT NULL DEFAULT '';        -- lo llena el paso de datos
ALTER TABLE resource ADD COLUMN code_norm TEXT NOT NULL DEFAULT '';  -- lo llena el paso de datos
ALTER TABLE resource ADD COLUMN legacy_dup INTEGER NOT NULL DEFAULT 0
    CHECK (typeof(legacy_dup) = 'integer' AND legacy_dup IN (0, 1));
ALTER TABLE resource ADD COLUMN status TEXT NOT NULL DEFAULT 'activo'
    CHECK (status IN ('activo','inactivo','homologado'));
ALTER TABLE resource ADD COLUMN is_compound INTEGER NOT NULL DEFAULT 0
    CHECK (is_compound IN (0, 1));
ALTER TABLE resource ADD COLUMN cost_origin TEXT NOT NULL DEFAULT 'capturado'
    CHECK (cost_origin IN ('capturado','composicion'));
ALTER TABLE resource ADD COLUMN merged_into INTEGER REFERENCES resource (id) ON DELETE RESTRICT;
```

En SQLite una comparación con NULL no es verdadera ni falsa, y un `RAISE` cuya
condición da NULL no se ejecuta; un `CHECK` que da NULL tampoco rechaza. Por
eso toda columna que interviene en una condición de trigger o en el `WHERE`
del índice parcial es `NOT NULL`, y los triggers comparan con `IS` / `IS NOT`
o comprueban `IS NULL` de forma explícita (§8.4.4).

**Solo en la obra:**

```sql
CREATE TABLE resource_origin (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id) ON DELETE CASCADE,
    library_file_uid TEXT NOT NULL,
    origin_uid TEXT NOT NULL,
    library_name TEXT NOT NULL DEFAULT '',
    copied_at TEXT NOT NULL,
    copied_cost_national TEXT, copied_cost_foreign TEXT,
    copied_price_date TEXT
);
```

**Índices de recursos** (en ambos tipos de archivo, después del paso de datos;
los triggers de §8.4.4 y §8.4.5 se crean en el mismo paso):

```sql
CREATE UNIQUE INDEX resource_uid ON resource (uid);
CREATE UNIQUE INDEX resource_kind_code_unique ON resource (kind, code_norm) WHERE legacy_dup = 0;
CREATE INDEX resource_kind_code_norm ON resource (kind, code_norm);
CREATE INDEX resource_family ON resource (family_id);
CREATE INDEX resource_status_kind ON resource (status, kind);
```

Hasta la revisión 2.2, `attachment` tenía un `owner_id` sin llave foránea
porque apuntaba a tres tablas, y un proveedor o una cotización podían
borrarse dejando documentos huérfanos. Ahora tiene una columna con llave
foránea real por cada tipo de dueño y un `CHECK` que exige exactamente una:
ningún dueño con adjuntos se puede borrar desde ninguna conexión (RESTRICT), y
la única cascada sobre documentos es la de los bytes (`attachment_blob`) de un
adjunto que se está borrando.

### 8.4 Unicidad, guardado y protección de la historia en SQLite [A DP‑4, DP‑15]

#### 8.4.1 Capas

| Capa | Qué garantiza |
|---|---|
| Dominio | `ResourceCatalog` mantiene un índice `(kind, code_norm) → ids`, el conjunto de heredados tal como se leyeron del archivo y la regla de promoción del ancla (RN‑05). Toda alta, edición, pegado, copia, conversión de tipo, restauración o renombre se valida contra **todos** los recursos de la naturaleza (incluidos inactivos, homologados y heredados), con mensajes para el usuario. |
| SQLite | Las mismas reglas, de modo que ni un error del programa ni una sentencia SQL directa pueden romperlas: columnas `NOT NULL` con `CHECK` (§8.3), función de normalización registrada en cada conexión y guardias de conexión (§8.4.3), triggers de la clave (§8.4.4), índice único parcial y triggers de la historia y de la eliminación (§8.4.5). |
| Guardado | Actualiza en sitio, con claves temporales para los intercambios, dentro de una sola transacción (§8.4.6). |
| Al abrir | Comprueba el esquema y los datos; un archivo incoherente se rechaza como dañado, no se corrige en silencio (§8.4.7). |

El índice parcial por sí solo no basta: un `INSERT` con `legacy_dup = 1`, o con
una `code_norm` que no corresponde a la clave, lo eludiría. Por eso se combina
con la función y los triggers. Se descartaron dos alternativas: una columna
generada `code_norm` (la tabla no podría leerse sin la función, y en la obra
no se puede agregar una columna generada guardada con `ALTER TABLE`) y la
comparación `NOCASE` (no iguala acentos, ni mayúsculas fuera del ASCII, ni
espacios; RN‑03).

#### 8.4.2 Normalización de la clave `norm_v1`

Función pura de `neodapus-domain`, sin dependencias nuevas, que usan el
dominio, el paso de datos de la migración y la función SQL. Pasos, en orden:

1. Ancho completo: U+FF01 a U+FF5E pasan a su carácter ASCII (U+0021 a
   U+007E); U+3000 pasa a espacio.
2. Composición mínima: `n` o `N` seguida de la tilde combinante U+0303 pasa a
   `ñ`, para que una «ñ» escrita en dos caracteres no se vuelva «n».
3. Se quitan las marcas combinantes U+0300 a U+036F (acentos escritos como
   carácter aparte).
4. Tabla propia del programa, fija para la versión 1: mayúsculas a minúsculas,
   y letras con diacrítico a su letra base, en los bloques Latín básico, Latín‑1
   suplementario, Latín extendido A, griego (U+0370 a U+03FF) y cirílico
   (U+0400 a U+045F). Excepciones: `Ñ` y `ñ` pasan a `ñ` (en español es otra
   letra, no una n con acento); `ß` pasa a `ss`; `æ`/`Æ` a `ae` y `œ`/`Œ` a
   `oe`. Los caracteres fuera de esos bloques quedan igual.
5. Espacios: todo carácter con la propiedad Unicode White_Space (lista fija:
   U+0009 a U+000D, U+0020, U+0085, U+00A0, U+1680, U+2000 a U+200A, U+2028,
   U+2029, U+202F, U+205F, U+3000) cuenta como espacio; se quitan al inicio y
   al final, y cada racha interna se reduce a un espacio U+0020.

Ejemplos: `Ácido`, `acido` y `ACIDO` dan `acido`; ` 001 ` da `001`; `TUBO  PVC`
(con dos espacios, o con un espacio sin separación U+00A0) da `tubo pvc`;
`Año` da `año` y `Ano` da `ano`, que son distintas; `ＡＢ１` (ancho completo) da
`ab1`.

Por qué una tabla propia: `NOCASE` no basta (RN‑03); `search::normalize`
(M1.1) solo cubre las vocales acentuadas y no trata espacios; las mayúsculas y
minúsculas de la biblioteca estándar de Rust siguen la versión de Unicode del
compilador, que cambia con el tiempo, y con una tabla propia el mismo texto da
la misma clave normalizada con cualquier versión del programa. Una
normalización Unicode completa (NFKD) necesitaría la dependencia nueva
`unicode-normalization`, que el proyecto no tiene; la tabla cubre lo que se
teclea en catálogos en español, y se puede ampliar después con una migración.

`app_meta.code_norm_version = 1`. Cambiar el algoritmo exige una migración que
quite los triggers, recalcule `code_norm`, marque como heredadas las
repeticiones que la nueva versión descubra (con el mismo procedimiento que la
migración 5) y vuelva a crear los triggers.

#### 8.4.3 Función SQL `neodapus_norm`

- Se registra en **cada** conexión que abre el programa (obra o biblioteca,
  lectura o escritura), en un solo punto del código, antes de las migraciones y
  de cualquier lectura o escritura: `create_scalar_function("neodapus_norm", 1,
  SQLITE_UTF8 | SQLITE_DETERMINISTIC | SQLITE_INNOCUOUS, …)`, que llama a
  `norm_v1`. `SQLITE_INNOCUOUS` permite usarla en triggers aunque
  `trusted_schema` estuviera desactivado. Un argumento que no sea texto es
  error.
- Una herramienta externa (por ejemplo, la consola `sqlite3`) no tiene la
  función. Puede leer todo, porque `code_norm` es una columna guardada, pero no
  puede escribir ninguna tabla del catálogo: cada sentencia dispara un trigger
  que llama a la función, y SQLite la rechaza al prepararla con «no such
  function: neodapus_norm». En `resource`, `INSERT` y `UPDATE` pasan por
  `resource_key_insert` y `resource_key_update`, y `DELETE` por
  `resource_protect_delete`, que llama a la función siempre, también cuando el
  recurso no tiene relaciones ni hay heredados que promover (§8.4.5). Las
  demás tablas del catálogo llevan **guardias de conexión** (abajo). El
  archivo falla cerrado: fuera de NEODAPUS el catálogo solo se puede leer.
- Guardias de conexión. Para cada tabla del catálogo (`currency`,
  `cost_formula`, `family`, `supplier`, `resource_material`, `resource_labor`,
  `resource_equipment`, `resource_work`, `quote`, `quote_line`,
  `price_record`, `merge_record`, `merge_source`, `resource_field`,
  `resource_value`, `attachment`, `attachment_blob`, `resource_origin`), el
  esquema crea tres triggers, para `INSERT`, `UPDATE` y `DELETE`, generados por
  el código desde una sola lista y verificados al abrir (§8.4.7). Por ejemplo:

  ```sql
  CREATE TRIGGER quote_guard_delete BEFORE DELETE ON quote
  BEGIN SELECT neodapus_norm(''); END;
  ```

  Dentro de NEODAPUS la llamada no hace nada; fuera, impide preparar la
  sentencia. También se disparan en las cascadas, que dentro de NEODAPUS
  tienen la función registrada. `app_meta` y las tablas de M1.1 no llevan
  guardias en M1.2; la verificación al abrir valida lo que el catálogo toma de
  `app_meta`.
- `PRAGMA foreign_keys = ON` y `PRAGMA recursive_triggers = ON` en cada
  conexión, en el mismo punto donde se registra la función, y se leen de
  vuelta: si alguno no quedó activo, la conexión no se usa. Con
  `recursive_triggers` activado, las filas que SQLite borra al resolver un
  conflicto con `REPLACE` disparan sus triggers de borrado (§8.4.5). Ningún
  trigger del catálogo se vuelve a disparar a sí mismo: la promoción del ancla
  solo cambia `legacy_dup`, que no dispara `resource_anchor_after_update`
  (`OF kind, code_norm`) ni ningún trigger de borrado; las guardias solo leen;
  los demás triggers solo abortan. Así, activar el pragma no cambia la
  promoción del ancla ni las cascadas, y M1.2.1 corre todas sus pruebas de
  guardado con él activado.

#### 8.4.4 Triggers de la clave e índice único parcial

SQL propuesto (no aplicado). Los mensajes de `RAISE` los traduce el programa a
un texto para el usuario; si aparecen, es un error del programa o un SQL
directo, porque el dominio rechaza antes los mismos casos.

```sql
CREATE TRIGGER resource_key_insert BEFORE INSERT ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: code_norm no corresponde a la clave')
     WHERE NEW.code_norm IS NOT neodapus_norm(NEW.code);
    SELECT RAISE(ABORT, 'neodapus: un recurso nuevo no entra como repetición heredada')
     WHERE NEW.legacy_dup IS NOT 0;                -- también rechaza NULL
    SELECT RAISE(ABORT, 'neodapus: uid inválido')
     WHERE length(NEW.uid) IS NOT 36;
END;

CREATE TRIGGER resource_key_update BEFORE UPDATE ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: code_norm no corresponde a la clave')
     WHERE NEW.code_norm IS NOT neodapus_norm(NEW.code);
    SELECT RAISE(ABORT, 'neodapus: el uid no cambia')
     WHERE NEW.uid IS NOT OLD.uid;
    SELECT RAISE(ABORT, 'neodapus: la marca de repetición heredada no se pone')
     WHERE NEW.legacy_dup IS NULL OR NEW.legacy_dup NOT IN (0, 1)
        OR (OLD.legacy_dup = 0 AND NEW.legacy_dup IS NOT 0);
    SELECT RAISE(ABORT, 'neodapus: un recurso que cambia de clave o de naturaleza deja de ser heredado')
     WHERE NEW.legacy_dup = 1 AND (NEW.kind IS NOT OLD.kind OR NEW.code_norm IS NOT OLD.code_norm);
    SELECT RAISE(ABORT, 'neodapus: una repetición heredada necesita el ancla de su grupo')
     WHERE NEW.legacy_dup = 1 AND NOT EXISTS (
           SELECT 1 FROM resource a
            WHERE a.kind = NEW.kind AND a.code_norm = NEW.code_norm
              AND a.legacy_dup = 0 AND a.id <> NEW.id);
END;

-- Promoción del ancla: si el ancla sale de su grupo (se elimina, cambia de
-- clave o de naturaleza), el heredado de id menor ocupa su lugar en la misma
-- sentencia. Pasar de 1 a 0 está permitido.
CREATE TRIGGER resource_anchor_after_delete AFTER DELETE ON resource
WHEN OLD.legacy_dup = 0
BEGIN
    UPDATE resource SET legacy_dup = 0
     WHERE id = (SELECT min(id) FROM resource
                  WHERE kind = OLD.kind AND code_norm = OLD.code_norm AND legacy_dup = 1);
END;

CREATE TRIGGER resource_anchor_after_update AFTER UPDATE OF kind, code_norm ON resource
WHEN OLD.legacy_dup = 0 AND (NEW.kind IS NOT OLD.kind OR NEW.code_norm IS NOT OLD.code_norm)
BEGIN
    UPDATE resource SET legacy_dup = 0
     WHERE id = (SELECT min(id) FROM resource
                  WHERE kind = OLD.kind AND code_norm = OLD.code_norm AND legacy_dup = 1);
END;

-- Entre los no marcados, la clave normalizada no se repite dentro de la naturaleza.
CREATE UNIQUE INDEX resource_kind_code_unique ON resource (kind, code_norm) WHERE legacy_dup = 0;
```

Con `legacy_dup` `NOT NULL` y su `CHECK` (§8.3), un `NULL` ya lo rechaza la
columna; el trigger lo comprueba además con `IS NULL`, porque `NULL NOT IN (0,
1)` da NULL y no dispararía el `RAISE`. Así, ni un ancla (0 → NULL) ni un
heredado (1 → NULL) pueden salir del índice parcial ni dejar un grupo sin
ancla.

Cómo se protege el **ancla**: no se le puede poner la marca (0 → 1 prohibido);
no puede tener un gemelo sin marca (índice); los heredados de su grupo no
pueden quedarse sin ella (último `RAISE` de `resource_key_update`); y si sale
del grupo, el trigger de promoción la sustituye antes de que termine la
sentencia. Con eso, en todo momento cada grupo heredado tiene exactamente un
ancla y cada recurso marcado pertenece a un grupo con ancla. Como solo la
migración pone marcas y un recurso nuevo entra siempre sin marca, ningún
camino posterior crea un grupo ni agranda uno.

La promoción solo cambia `legacy_dup`, así que no vuelve a disparar
`resource_anchor_after_update` (que es `OF kind, code_norm`); sí pasa por
`resource_key_update`, que la admite.

#### 8.4.5 Triggers de la historia y de la eliminación

```sql
-- Eliminar un recurso: SQLite solo deja pasar el primer renglón de RN‑45.
CREATE TRIGGER resource_protect_delete BEFORE DELETE ON resource
BEGIN
    -- Llama a la función siempre: sin ella (fuera de NEODAPUS) el DELETE no se prepara.
    SELECT RAISE(ABORT, 'neodapus: code_norm no corresponde a la clave')
     WHERE neodapus_norm(OLD.code) IS NOT OLD.code_norm;
    SELECT RAISE(ABORT, 'neodapus: recurso homologado; no se elimina')
     WHERE OLD.status = 'homologado';
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene historial de precios; se desactiva')
     WHERE (SELECT count(*) FROM (          -- más de un precio distinto (RN‑44, rev. 2.9)
            SELECT DISTINCT <forma única de cost_national>, <forma única de cost_foreign>, price_date
              FROM price_record WHERE resource_id = OLD.id AND price_date IS NOT NULL)) > 1;
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene renglones de cotización; se desactiva')
     WHERE EXISTS (SELECT 1 FROM quote_line WHERE resource_id = OLD.id);
    SELECT RAISE(ABORT, 'neodapus: el recurso aparece en una homologación; se desactiva')
     WHERE EXISTS (SELECT 1 FROM merge_record WHERE target_id = OLD.id)
        OR EXISTS (SELECT 1 FROM merge_source WHERE source_id = OLD.id)
        OR EXISTS (SELECT 1 FROM resource WHERE merged_into = OLD.id);
    SELECT RAISE(ABORT, 'neodapus: el recurso tiene documentos adjuntos; se desactiva')
     WHERE EXISTS (SELECT 1 FROM attachment WHERE resource_id = OLD.id);
END;

-- Forma única de un costo c (`catalog_schema::v3::exact`): dos columnas, si es negativo y sus
-- cifras sin ceros sobrantes. Compara texto con funciones propias de SQLite, sin pasar por REAL.
--   substr(c, 1, 1) = '-' AND ltrim(c, '-0.') <> ''
--   ltrim(CASE WHEN instr(c, '.') THEN rtrim(rtrim(c, '0'), '.') ELSE c END, '-0')
-- «10», «10.0» y «10.00» dan «10»; 99999.123456789012 y …013 son distintos; NULL sigue NULL.

-- Historial: solo se agregan registros; de uno existente solo cambia la nota.
CREATE TRIGGER price_record_no_update
BEFORE UPDATE OF id, resource_id, cost_national, cost_foreign, price_date,
       prev_cost_national, prev_cost_foreign, prev_price_date,
       currency_obra, currency_national, currency_foreign, factor_national, factor_foreign,
       formula_national, formula_national_source, formula_foreign, formula_foreign_source,
       index1, index2, index3, index4, index5, index6, rounding_strategy, calc_version,
       base_cost, final_cost, final_error, recorded_at, origin, quote_line_id
ON price_record
BEGIN SELECT RAISE(ABORT, 'neodapus: el historial de precios no se modifica'); END;

-- Un registro solo se borra cuando su recurso ya no existe, es decir, en la
-- cascada de una eliminación que resource_protect_delete dejó pasar.
CREATE TRIGGER price_record_no_delete BEFORE DELETE ON price_record
WHEN EXISTS (SELECT 1 FROM resource WHERE id = OLD.resource_id)
BEGIN SELECT RAISE(ABORT, 'neodapus: el historial de precios no se borra'); END;

-- Homologación: auditoría permanente; solo se registra la reversión, una vez.
CREATE TRIGGER merge_record_no_delete BEFORE DELETE ON merge_record
BEGIN SELECT RAISE(ABORT, 'neodapus: los registros de homologación no se borran'); END;
CREATE TRIGGER merge_source_no_delete BEFORE DELETE ON merge_source
BEGIN SELECT RAISE(ABORT, 'neodapus: los registros de homologación no se borran'); END;
CREATE TRIGGER merge_record_update BEFORE UPDATE OF id, target_id, merged_at, reverted_at ON merge_record
WHEN NEW.id IS NOT OLD.id OR NEW.target_id IS NOT OLD.target_id OR NEW.merged_at IS NOT OLD.merged_at
  OR OLD.reverted_at IS NOT NULL OR NEW.reverted_at IS NULL
BEGIN SELECT RAISE(ABORT, 'neodapus: de una homologación solo se registra su reversión'); END;
CREATE TRIGGER merge_source_no_update BEFORE UPDATE ON merge_source
BEGIN SELECT RAISE(ABORT, 'neodapus: los registros de homologación no se modifican'); END;
```

```sql
-- Adjuntos: el dueño no cambia, y los bytes solo se borran con su adjunto.
CREATE TRIGGER attachment_owner_fixed BEFORE UPDATE OF resource_id, supplier_id, quote_id ON attachment
BEGIN SELECT RAISE(ABORT, 'neodapus: un adjunto no cambia de dueño'); END;
CREATE TRIGGER attachment_blob_no_delete BEFORE DELETE ON attachment_blob
WHEN EXISTS (SELECT 1 FROM attachment WHERE id = OLD.attachment_id)
BEGIN SELECT RAISE(ABORT, 'neodapus: los bytes de un adjunto solo se borran con él'); END;
```

**Reemplazos implícitos (`REPLACE`).** `INSERT OR REPLACE`, `REPLACE INTO` y
`UPDATE OR REPLACE` resuelven una colisión de llave primaria o de índice único
borrando la fila que ya existía y escribiendo la nueva. Con
`recursive_triggers` desactivado, ese borrado no dispara los triggers de
borrado, y así una conexión con la función registrada podría sustituir un
registro de historial, un registro de homologación, los bytes de un adjunto o
un recurso (saltándose `resource_protect_delete` y la promoción del ancla). La
cláusula de conflicto de la sentencia manda sobre la del esquema, así que no
basta con declarar las restricciones con `ON CONFLICT ABORT`. La garantía
tiene tres capas:

1. **Triggers contra colisiones** en cada tabla protegida: `resource`,
   `supplier`, `family`, `quote`, `quote_line`, `price_record`,
   `merge_record`, `merge_source`, `attachment`, `attachment_blob` y
   `resource_field`. Un `BEFORE INSERT` aborta si ya existe una fila con la
   misma llave primaria o con el mismo valor de cualquier índice único; un
   `BEFORE UPDATE` aborta si cambia la llave primaria o si el valor nuevo de un
   índice único ya lo tiene otra fila. Los `BEFORE` se ejecutan antes de que
   SQLite resuelva el conflicto, así que un `REPLACE` se convierte en error sin
   haber borrado nada, con el pragma activado o no. Se generan desde la misma
   lista que las guardias y se verifican al abrir.
2. **`recursive_triggers = ON`** (§8.4.3): si alguna vez un `REPLACE` llegara a
   borrar una fila (por ejemplo, en una tabla nueva a la que le faltaran sus
   triggers), su borrado pasaría por los mismos triggers que un `DELETE`.
3. **El programa no usa `REPLACE` ni `ON CONFLICT`** en las tablas
   protegidas: filas nuevas con `INSERT` y existentes con `UPDATE … WHERE id`
   (§8.4.6). Una prueba recorre las sentencias SQL de `neodapus-store` y falla
   si encuentra `REPLACE`, `OR REPLACE` u `ON CONFLICT` sobre una tabla
   protegida. `ON CONFLICT DO UPDATE` solo se usa en las tablas de datos
   puramente dependientes (`resource_material`, `resource_labor`,
   `resource_equipment`, `resource_work`, `resource_value`,
   `resource_origin`, `currency`, `cost_formula`), donde sustituir una fila por
   otra con la misma llave equivale a actualizarla y no se pierde historia.

```sql
CREATE TRIGGER resource_no_collision_insert BEFORE INSERT ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: el recurso choca con uno existente; no se reemplaza')
     WHERE EXISTS (SELECT 1 FROM resource WHERE id = NEW.id)
        OR EXISTS (SELECT 1 FROM resource WHERE uid = NEW.uid)
        OR EXISTS (SELECT 1 FROM resource
                    WHERE kind = NEW.kind AND code_norm = NEW.code_norm AND legacy_dup = 0);
END;

CREATE TRIGGER resource_no_collision_update BEFORE UPDATE ON resource
BEGIN
    SELECT RAISE(ABORT, 'neodapus: el id de un recurso no cambia')
     WHERE NEW.id IS NOT OLD.id;
    SELECT RAISE(ABORT, 'neodapus: el recurso choca con uno existente; no se reemplaza')
     WHERE EXISTS (SELECT 1 FROM resource WHERE uid = NEW.uid AND id <> OLD.id)
        OR (NEW.legacy_dup = 0 AND EXISTS (
            SELECT 1 FROM resource
             WHERE kind = NEW.kind AND code_norm = NEW.code_norm
               AND legacy_dup = 0 AND id <> OLD.id));
END;

-- Mismo patrón en las demás tablas protegidas; por ejemplo:
CREATE TRIGGER price_record_no_collision_insert BEFORE INSERT ON price_record
WHEN EXISTS (SELECT 1 FROM price_record WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, 'neodapus: el historial no se reemplaza'); END;

CREATE TRIGGER supplier_no_collision_update BEFORE UPDATE ON supplier
WHEN NEW.id IS NOT OLD.id
  OR EXISTS (SELECT 1 FROM supplier WHERE name_norm = NEW.name_norm AND id <> OLD.id)
BEGIN SELECT RAISE(ABORT, 'neodapus: el proveedor choca con uno existente; no se reemplaza'); END;

-- Los bytes de un adjunto no se cambian: se agrega otro adjunto.
CREATE TRIGGER attachment_blob_no_update BEFORE UPDATE ON attachment_blob
BEGIN SELECT RAISE(ABORT, 'neodapus: los bytes de un adjunto no se reemplazan'); END;
```

Índices únicos que cubren estos triggers: `resource` (id, `uid`, y `(kind,
code_norm)` entre los no marcados), `supplier` (id, `name_norm`), `family` (id,
`(IFNULL(parent_id, 0), name_norm)`), `merge_source` (`(merge_id,
source_id)`), `attachment_blob` (`attachment_id`) y el id de las demás. En
`price_record`, `merge_record` y `merge_source`, el `BEFORE UPDATE` ya existe
(ninguno deja cambiar su llave) y solo se agrega el de `INSERT`. Que un
`UPDATE OR REPLACE` ponga `legacy_dup = NULL` para que SQLite lo cambie por el
valor por omisión 0 tampoco pasa: `resource_key_update` ve el NULL antes y
aborta (§8.4.4). El índice parcial y las llaves primarias se conservan: son la
última barrera si alguien cambia el esquema y sirven a las consultas.

Durante el guardado (§8.4.6) estos triggers no estorban: el paso 2 lleva cada
clave a una temporal única, el paso 3 pone claves que el dominio ya comprobó
libres, la promoción del ancla deja un solo ancla por grupo y las altas del paso
4 usan ids nuevos.

Cotizaciones: un renglón aplicado no se puede borrar porque
`price_record.quote_line_id` lo referencia con RESTRICT, y una cotización con
renglones no se puede borrar porque `quote_line.quote_id` es RESTRICT. Ninguna
cascada llega a cotizaciones, homologaciones ni historial, salvo el registro
inicial en el caso que permite `resource_protect_delete` (§8.7).

#### 8.4.6 Guardado incremental en sitio

Hoy (D‑033) el guardado borra y vuelve a insertar cada recurso cambiado. Con
las llaves foráneas de M1.2 eso ya no sirve: borrar un recurso con historial,
cotizaciones u homologaciones lo rechazan los triggers y las llaves RESTRICT,
y si pasara se llevaría en cascada sus datos dependientes; además, cualquier
reinserción con otro id rompería las referencias. M1.2 lo sustituye por
**actualizaciones en sitio** dentro de una sola transacción (`BEGIN IMMEDIATE`
… `COMMIT`):

| Paso | Qué hace | Por qué en este orden |
|---|---|---|
| 1. Eliminaciones | `DELETE FROM resource WHERE id = ?` de los recursos que el dominio eliminó (RN‑45). Las cascadas quitan datos por tipo, valores, liga de origen y los registros de su único precio; los triggers de §8.4.5 rechazan cualquier otro caso; si se elimina un ancla, se promueve el siguiente heredado | Libera las claves que otros van a ocupar |
| 2. Claves temporales | Cada recurso existente cuya `(kind, code_norm)` cambia recibe `code = U+E000 ‖ 'swap:' ‖ uid`, `code_norm = neodapus_norm(code)` y `legacy_dup = 0` | Ninguna clave final queda ocupada por un recurso que se va a mover. La temporal es única porque el `uid` lo es y nunca choca con una de usuario porque RN‑02 prohíbe U+E000. Los triggers la aceptan: `code_norm` es la correcta, la marca solo baja (1 → 0) y, si el recurso era un ancla, el trigger promueve al siguiente heredado de su grupo antiguo |
| 3. Valores finales | `UPDATE resource SET … WHERE id = ?` con la clave final y todos los campos de los recursos cambiados (los del paso 2 y los que cambiaron sin mover su clave). `legacy_dup` solo se escribe, como 0, en los del paso 2; en los demás no se toca | Las claves finales ya están libres; el índice parcial comprueba cada una y los triggers comprueban `code_norm` |
| 4. Altas | `INSERT` de los recursos nuevos, con `legacy_dup = 0` | Pueden ocupar claves liberadas en los pasos 1 y 2 |
| 5. Tablas dependientes | Datos por tipo y valores con `INSERT … ON CONFLICT DO UPDATE` por su llave, solo en las tablas puramente dependientes de §8.4.5 (al convertir de tipo se borra la fila del tipo anterior); historial y registros de homologación solo con `INSERT`, y de estos se marca `reverted_at` con `UPDATE`; cotizaciones, renglones, adjuntos y campos con `INSERT` si son nuevos y `UPDATE … WHERE id` si existen. Nunca `REPLACE` ni `ON CONFLICT` en una tabla protegida | Ninguna tabla dependiente se reconstruye, ningún id cambia y ninguna fila protegida se sustituye |
| 6. Comprobación | `SELECT count(*) FROM resource WHERE substr(code, 1, 1) = char(57344)` debe dar 0; si no, `ROLLBACK` | Ninguna clave temporal llega al archivo |
| 7. Cierre | Contadores de `app_meta` y `COMMIT`; después se leen las marcas `legacy_dup` del archivo y se comparan con las que predijo el dominio | El archivo manda; una diferencia queda en el registro como error del programa |

Consecuencias: los recursos existentes conservan su id local y su `uid`;
ninguna referencia (`price_record`, `quote_line`, `resource_value`,
`resource_origin`, `merge_record`, `merge_source`, tablas por tipo) se toca
para cambiar una clave; intercambiar las claves de dos o de N recursos es un
caso más del paso 2; todo corre con el índice y los triggers activos. Si
cualquier sentencia falla, `ROLLBACK` deja el archivo exactamente como estaba
(D‑037), el documento conserva sus cambios sin guardar y el usuario recibe el
motivo. Las bibliotecas usan el mismo código.

#### 8.4.7 Verificaciones al abrir

1. Se registra la función y se activan y comprueban `foreign_keys` y
   `recursive_triggers` (§8.4.3) antes de nada.
2. Los triggers e índices de §8.4.3 (guardias), §8.4.4 y §8.4.5 (incluidos los
   triggers contra colisiones) existen, ninguna restricción del esquema
   declara `ON CONFLICT REPLACE`, y su
   SQL es exactamente el esperado para la versión del esquema (comparación con
   `sqlite_master`), igual que las definiciones de columna de §8.3.
3. Datos: `code_norm = neodapus_norm(code)` en todos los recursos; cada
   heredado tiene ancla en su grupo; `legacy_dup` vale 0 o 1 en todos; no hay
   claves temporales; `uid` válido y único; cada adjunto tiene sus bytes y un
   solo dueño.
4. Si 2 o 3 fallan, el archivo se rechaza como dañado con el motivo («el
   catálogo fue modificado fuera de NEODAPUS»), con el mismo tratamiento que hoy
   reciben los datos ilegibles (D‑036). No se repara en silencio: hasta la
   revisión 2.1 se proponía corregir las marcas con una advertencia, pero con
   los triggers una marca incoherente solo puede venir de una modificación
   externa del esquema.
5. RN‑19, solo sobre datos capturados.
6. **Desde M1.2.8 (D‑178):** un adjunto sin contenido se rechaza con su propio mensaje: «El
   archivo está dañado: hay un documento sin su contenido. Abra un respaldo». Uno cuyo contenido
   mide otra cosa que lo anotado no impide abrir: se avisa con las dos medidas y solo ese
   documento no se usa (§5.12, 18B). Las huellas no se comprueban al abrir, porque obligaría a leer
   todos los documentos. Las definiciones de campos mal formadas y los textos más largos que su
   límite salen en Validación.

Una obra de esquema 1 a 4 no pasa por estas comprobaciones hasta después de
su migración, que las ejecuta al final dentro de la misma transacción (§8.5).

#### 8.4.8 Por qué pasa cada caso

| Caso | Resultado | Por qué |
|---|---|---|
| `001` en materiales, mano de obra y equipo | Se admite | El índice es por `(kind, code_norm)`: tres naturalezas, tres llaves distintas |
| `001` dos veces en materiales | Se rechaza | Dominio (RN‑05); en SQLite los dos entran sin marca (`resource_key_insert`) y el índice parcial choca |
| `001` y ` 001 ` en materiales | Se rechaza | Dominio: RN‑02 y RN‑05; en SQLite, `neodapus_norm(' 001 ') = '001'`, el trigger obliga a guardar esa `code_norm` y el índice choca |
| `Ácido` y `acido` en la misma naturaleza | Se rechaza | `norm_v1` da `acido` a las dos (§8.4.2) |
| `INSERT` por SQL directo de un repetido con `legacy_dup = 1` | Se rechaza | `resource_key_insert` no deja entrar un recurso marcado; sin marca, choca con el índice |
| Cambiar `code_norm` por SQL para que no corresponda a `code` | Se rechaza | `resource_key_update` la compara con `neodapus_norm(code)`; fuera de NEODAPUS, sin la función, la sentencia ni siquiera se prepara |
| Cambiar `legacy_dup` de 0 a 1 | Se rechaza | `resource_key_update` |
| Renombrar un heredado a una clave libre | Se admite y pierde la marca | El guardado escribe `legacy_dup = 0` (1 → 0 permitido); conservar la marca con otra clave lo rechaza el trigger; la clave libre pasa el índice |
| Eliminar el ancla de un grupo heredado | El grupo queda coherente | `resource_anchor_after_delete` quita la marca al heredado de id menor; si quedaba uno solo, el grupo deja de existir; el dominio aplica la misma regla y el paso 7 del guardado comprueba que coincidan |
| Intercambiar claves entre recursos | Se admite | Paso 2 del guardado (claves temporales) y paso 3 (claves finales) |
| Borrar por SQL un registro de historial o de homologación | Se rechaza | `price_record_no_delete`, `merge_record_no_delete`, `merge_source_no_delete` |
| Borrar por SQL un recurso que estuvo en una homologación revertida | Se rechaza | `resource_protect_delete` y llaves RESTRICT de `merge_record` y `merge_source` |
| `INSERT` con `legacy_dup = NULL` | Se rechaza | `NOT NULL` y `CHECK` de la columna; además, `NEW.legacy_dup IS NOT 0` en `resource_key_insert` |
| Cambiar un ancla de 0 a NULL, o un heredado de 1 a NULL | Se rechaza; las marcas del grupo quedan igual | `NOT NULL` y `CHECK`; además, `NEW.legacy_dup IS NULL` en `resource_key_update`. La sentencia se aborta completa |
| `DELETE` desde una conexión sin la función: recurso sin relaciones, heredado o ancla sin repetidos | Se rechaza | `resource_protect_delete` llama siempre a `neodapus_norm`, así que la sentencia no se prepara |
| `DELETE` o `UPDATE` desde una conexión sin la función en cualquier otra tabla del catálogo | Se rechaza | Guardias de conexión (§8.4.3) |
| Eliminar desde NEODAPUS un recurso sin relaciones | Se admite | La función existe y `resource_protect_delete` no encuentra nada que lo impida |
| Borrar por SQL un proveedor o una cotización con adjuntos | Se rechaza | `attachment.supplier_id` y `attachment.quote_id` son RESTRICT |
| Borrar por SQL los bytes de un adjunto que sigue existiendo | Se rechaza | `attachment_blob_no_delete` |
| `INSERT OR REPLACE` en `price_record`, `merge_record`, `merge_source` o `attachment_blob` con un id (o llave) existente | Se rechaza; la fila existente queda igual | Trigger contra colisiones (`BEFORE INSERT`), que aborta antes de que SQLite borre nada |
| `INSERT OR REPLACE` o `UPDATE OR REPLACE` en `resource` que choca por id, `uid` o `(kind, code_norm)` con un ancla | Se rechaza; el ancla, su historial y las marcas del grupo quedan igual | `resource_no_collision_insert` y `resource_no_collision_update` |
| `UPDATE OR REPLACE` con `legacy_dup = NULL` | Se rechaza | `resource_key_update` ve el NULL antes de que SQLite lo cambie por el valor por omisión |
| Cambiar los bytes de un adjunto | Se rechaza | `attachment_blob_no_update` |

#### 8.4.9 Lo que SQLite no puede impedir

Los triggers, el índice y las llaves foráneas protegen contra cualquier
`INSERT`, `UPDATE` o `DELETE`, del programa o de SQL directo. No pueden
impedir que alguien con el archivo en sus manos cambie primero el esquema
(`DROP TRIGGER`, `PRAGMA writable_schema`) y después los datos; eso no lo
impide ningún motor de base de datos. Para ese caso queda la verificación al
abrir (§8.4.7), que detecta triggers faltantes o alterados y datos
incoherentes. Una repetición insertada con los triggers quitados y luego
restaurados idénticos, y con su marca coherente, no se distingue de una
heredada; eso queda fuera del alcance, porque el archivo es del usuario.

### 8.5 Migraciones

**Obra, esquema 4 → 5.** El tipo `Migration` gana un **paso de datos en
código** opcional entre dos bloques SQL (la normalización con acentos y los
UUID no se pueden hacer en SQL puro). Todo ocurre en la misma transacción y
en una conexión que ya tiene registrada `neodapus_norm` (§8.4.3):

1. *SQL 5a*, en este orden para que cada referencia exista: crear `currency`,
   `cost_formula`, `family`, `supplier`; luego `ALTER TABLE resource ADD
   COLUMN …` para cada columna nueva de §8.3 (las que referencian otra tabla,
   con valor por omisión NULL; `uid`, `code_norm`, `legacy_dup`, `status`,
   `is_compound` y `cost_origin` con la definición `NOT NULL` y `CHECK` de
   §8.3); después las tablas que referencian a
   `resource`: tablas por tipo, `quote`, `quote_line`, `price_record`,
   `merge_record`, `merge_source`, `resource_field`, `resource_value`,
   `attachment`, `attachment_blob` y `resource_origin`, con las llaves
   foráneas de §8.3 (CASCADE en datos dependientes, RESTRICT en lo histórico).
   Todavía no hay triggers ni índices de catálogo.
2. *Paso de datos* (Rust):
   - `app_meta`: `file_kind = 'project'`, `file_uid` nuevo;
   - `currency` desde `project`: obra y nacional = `project.currency` (factor
     1); si `secondary_currency` existe: extranjera con ese código y `factor =
     redondear12(1 / exchange_rate)`, con advertencia «revisa el tipo de cambio:
     ahora se expresa como unidades de esa moneda por 1 de la obra» (hasta M1.1
     `exchange_rate` significaba «moneda base por unidad» y no se usaba en ningún
     cálculo, así que ningún importe cambia; ver DP‑18); `project.exchange_rate`
     se conserva sin uso;
   - recursos: `uid` nuevo, `code_norm = norm_v1(code)`, `cost_national =
     cost` (columna de M1.0), `cost_foreign` NULL; `app_meta.code_norm_version
     = 1`;
   - repeticiones heredadas, de forma controlada: por cada `(kind, code_norm)`
     con dos o más recursos, `legacy_dup = 1` en todos menos el de id menor,
     que queda como ancla, y una advertencia por grupo. Es el único momento en
     que se escribe `legacy_dup = 1`;
   - familias: cada texto distinto de `resource.family` (normalizado) crea una
     familia y se asigna `family_id`;
   - historial: un registro `migracion` por recurso con costo (RN‑21), con la
     fotografía de la configuración recién creada (moneda de la obra =
     nacional, `factor_national = 1`, fórmulas `ninguna`, índices vacíos) y
     `base_cost = final_cost = cost`.
3. *SQL 5b*: crear los índices de §8.3 y los triggers de §8.4.4 y §8.4.5.
4. Verificaciones de §8.4.7, dentro de la misma transacción; si fallan, la
   migración se revierte y la obra no se abre.

Con esto la migración **no puede fallar por repeticiones** heredadas, y
después de ella no se pueden crear nuevas: desde el paso 3, ninguna sentencia
puede poner la marca.

**Biblioteca, esquema de biblioteca 1.** Archivo nuevo con su propio
`application_id`, `app_meta.format = 'neodapuslib'`, `file_kind = 'library'`,
y el esquema de catálogo v1 completo (con `resource` creada entera, sin las
columnas antiguas, y con los mismos índices, triggers y llaves foráneas). Una
biblioteca nueva nunca tiene repeticiones heredadas: todo lo que se le copia
entra como recurso nuevo. No tiene `project`, `budget_node`, versiones, partes,
responsables, logotipos ni divisiones. Tiene su propia lista de migraciones;
los cambios futuros al catálogo se agregan a las dos listas en la misma etapa,
y una prueba compara que las tablas de catálogo sean iguales en ambos tipos de
archivo (salvo las columnas antiguas de la obra).

**Compatibilidad obligatoria.** Archivos de esquema 1, 2, 3 y 4 abren con los
mismos recursos, las mismas familias (como entidades) y el mismo costo directo
al centavo; las repeticiones heredadas se reportan; guardar y volver a abrir da
lo mismo; un archivo de un esquema posterior al que conoce el programa se rechaza.

**Obra 5 → 6 y biblioteca 1 → 2 (rev. 2.5, D‑085).** Un solo paso, el mismo para los
dos tipos de archivo (`migrations::catalog_2`), en una transacción:

1. Comprueba que el esquema y los datos del catálogo sean exactamente los de la
   edición anterior. Un archivo alterado se rechaza sin tocarlo.
2. Agrega `resource.resource_date` y `resource_equipment.owner`.
3. Llena la fecha del recurso: con precio, la fecha del precio, que era la única que
   la ficha mostraba; sin precio, el día en que se registró el recurso. Queda vacía en
   los costos de M1.1 que nunca dijeron su fecha: no se inventa.
4. Rehace `price_record` para admitir registros sin precio y copia los que hay con el
   mismo id y los mismos textos.
5. Vuelve a crear los triggers y comprueba el resultado.

Abrir no escribe: el archivo se actualiza la primera vez que se guarda. Un archivo de
obra 5 o de biblioteca 1 se actualiza **en su lugar** y conserva su identidad (`file_uid`
y `uid`) y la revisión de conflictos entre sesiones; una obra de esquema 1 a 4 se
reescribe completa, como antes. Si el guardado se interrumpe, el archivo queda como estaba, en
su esquema anterior. Un ejecutable anterior no abre un archivo ya actualizado: avisa
que se guardó con una versión más reciente y no lo toca.

**Obra 6 → 7 y biblioteca 2 → 3 (rev. 2.9, D‑097).** Sustituye solo
`resource_protect_delete` (`migrations::catalog_3`); ninguna tabla, índice ni dato cambia.
Antes comprueba que el esquema sea el de la edición anterior. Hace falta subir el número porque
el trigger vive dentro de cada archivo y el programa exige su texto exacto (§8.4.7): con el mismo
número, los archivos ya guardados se rechazarían como dañados. Valen las mismas reglas: abrir no
escribe, el archivo recibe la protección la primera vez que se guarda, y hasta entonces conserva
la anterior. Es la segunda migración de M1.2.3: el permiso inicial era para una, y Antonio decidió
conservar las dos (D‑100).

**Obra 7 → 8 (rev. 2.13, D‑118).** Agrega la tabla `resource_column`: lista, orden, columna, visible
y ancho. No cambia ninguna otra tabla ni dato, y la biblioteca se queda en 3. Solo guarda las
listas que el usuario cambió; una tabla vacía significa las columnas iniciales. Valen las mismas
reglas: abrir no escribe, y una versión anterior del programa no abre el archivo ya guardado. Si esa tabla está
dañada, y solo esa, la obra abre con las columnas iniciales y un aviso; el archivo no cambia hasta
que se guarda. Las tablas con precios se siguen revisando igual (D‑129).

**Obra 8 → 9 y biblioteca 3 → 4 (rev. 2.30, D‑178).** Agrega a `resource_field` las cinco columnas
de §8.3 (`migrations::catalog_4`). Antes comprueba que el esquema y los datos sean los de la edición
anterior. Un campo de texto que ya existe toma la longitud de 2 000, porque el formato anterior no
guardaba ninguna; un valor más largo se conserva y se avisa. Ninguna otra tabla, índice, trigger ni
dato cambia, tampoco los documentos. Valen las mismas reglas: abrir no escribe, el archivo se
actualiza en su lugar la primera vez que se guarda, en la misma transacción que el cambio, y una
versión anterior del programa no lo abre ni lo toca.

### 8.6 Restricciones de integridad

| Restricción | Dónde |
|---|---|
| Clave única por naturaleza (RN‑03 a RN‑05) | Dominio + función `neodapus_norm` + triggers + índice parcial (§8.4) |
| `code_norm` igual a la normalización real de `code` | Triggers + verificación al abrir |
| Marca heredada solo desde la migración; ancla protegida y promovida | Triggers (§8.4.4) |
| `uid` único e inmutable | Dominio + índice único + trigger |
| Ninguna clave temporal en el archivo | Guardado (paso 6) + verificación al abrir |
| Tipo de archivo correcto | Al abrir: `application_id` + `format` + `file_kind` |
| Factores de moneda > 0; obra = 1; moneda igual a la de la obra = 1 | Dominio |
| Fórmulas solo con su vocabulario y sin ciclos | Dominio/cálculo al guardar la fórmula |
| Subfamilia con familia; dos niveles | Dominio + FK |
| `merged_into` con misma naturaleza y unidad, no homologado | Dominio |
| Datos capturados del último registro = ficha (RN‑19) | Dominio + verificación al abrir |
| Historial solo se agrega; de un registro solo cambia la nota | Triggers (§8.4.5) |
| Registro con precio: con resultado o con motivo de error, nunca ambos; registro sin precio: sin ninguno | CHECK de `price_record` |
| Registros de homologación nunca se borran; solo se marca su reversión, una vez | Triggers (§8.4.5) |
| Renglón aplicado y cotización con renglones no se borran | FK RESTRICT |
| Renglón `con_iva` con tasa para tener precio comparable | Dominio |
| Adjunto: tamaño, hash, tipo y nombre válidos | Servicio + CHECK de tamaño |
| Adjunto con exactamente un dueño, que no cambia ni se borra mientras tenga adjuntos | FK RESTRICT + CHECK + trigger `attachment_owner_fixed` |
| Columnas que deciden triggers o el índice: nunca NULL | `NOT NULL` + `CHECK` (§8.3) |
| Fuera de NEODAPUS el catálogo solo se lee | Triggers que llaman a `neodapus_norm` y guardias de conexión (§8.4.3) |
| Ninguna fila protegida se sustituye con `REPLACE` | Triggers contra colisiones + `recursive_triggers = ON` + prueba sobre el código (§8.4.5) |
| Eliminación según RN‑45 | Dominio + trigger `resource_protect_delete` + FK RESTRICT (§8.4.5, §8.7) |
| Llaves foráneas | `PRAGMA foreign_keys = ON` en cada conexión; CASCADE solo en datos dependientes de la ficha (§8.7) |
| Números y fechas con la forma del programa | Lectura estricta existente (D‑036) |

### 8.7 Políticas de eliminación y conservación [A DP‑15]

| Elemento | Se elimina | Si no |
|---|---|---|
| Recurso sin usos ni información relacionada | Sí, con sus valores, datos por tipo, los registros de su único precio y liga de origen | — |
| Recurso con más de un precio en su historial, cotizaciones, adjuntos u homologados | No | Se desactiva |
| Recurso con usos | No | Se desactiva o se reemplaza |
| Recurso homologado | No | Se conserva; se puede revertir |
| Familia con recursos | Sí, tras elegir destino de sus recursos | — |
| Proveedor con cotizaciones, con documentos adjuntos o asignado a recursos | No | Se desactiva; sus documentos se conservan |
| Cotización con renglones aplicados | No | Se anula |
| Cotización sin renglones aplicados | Sí, con confirmación: primero sus adjuntos, luego sus renglones y al final la cotización, en la misma transacción (RN‑42) | — |
| Registro de historial | Solo los de un recurso con un único precio, junto con él | Se conserva |
| Adjunto | Solo por acción explícita sobre él, con confirmación; se deshace en la sesión | — |
| Campo personalizado | Sí, con sus valores y confirmación | — |
| Registro de homologación | No, tampoco para permitir eliminar un recurso | Se marca revertido y se conserva |

**Orden de la eliminación de un recurso** (paso 1 del guardado, §8.4.6):

1. El dominio decide con RN‑45: sin usos y sin información relacionada (nunca ha
   tenido dos precios distintos).
2. `DELETE FROM resource WHERE id = ?`.
3. `resource_protect_delete` comprueba en SQLite lo mismo; si algo no cuadra,
   aborta y la transacción entera se revierte.
4. SQLite borra la fila y aplica las acciones de llave foránea: borra en
   cascada los datos por tipo, los valores de campos, la liga de origen y los
   registros de su único precio. `price_record_no_delete` los deja pasar porque su
   recurso ya no existe.
5. Si el recurso era un ancla, `resource_anchor_after_delete` promueve al
   siguiente heredado.

Deshacer esa eliminación después de guardar vuelve a insertar el recurso con
su mismo id y `uid`, sus datos y su historial completo, con las fechas y los orígenes
que tenía y la nota «restaurado», salvo que volviera a crear una repetición (RN‑05).

| Tabla hija | Llave foránea | Al borrar el padre | Motivo |
|---|---|---|---|
| `resource_material`, `resource_labor`, `resource_equipment`, `resource_work` | `resource_id` | CASCADE | Datos de la ficha, sin vida propia |
| `resource_value` | `resource_id`; `field_id` → `resource_field` | CASCADE en las dos | Valores de campos; borrar un campo borra sus valores |
| `resource_origin` | `resource_id` | CASCADE | Liga a la biblioteca |
| `attachment_blob` | `attachment_id` | CASCADE | Bytes del adjunto |
| `price_record` | `resource_id` | CASCADE con guardia | Solo caen los registros de un único precio: los triggers impiden borrar un recurso que ha tenido más de uno y borrar un registro de un recurso que existe |
| `price_record` | `quote_line_id` → `quote_line` | RESTRICT | Un renglón aplicado no se borra |
| `quote_line` | `resource_id`; `quote_id` → `quote` | RESTRICT en las dos | Ninguna cotización cae en cascada |
| `quote` | `supplier_id` → `supplier` | RESTRICT | Proveedor con cotizaciones se desactiva |
| `attachment` | `resource_id`, `supplier_id`, `quote_id` | RESTRICT en las tres | Ningún dueño con adjuntos se borra en ninguna conexión; los adjuntos de una cotización se borran antes y de forma explícita (RN‑42) |
| `merge_record` | `target_id` | RESTRICT, y un trigger impide borrarlo | Auditoría permanente |
| `merge_source` | `source_id`; `merge_id` | RESTRICT, y un trigger impide borrarlo | Auditoría permanente |
| `resource` | `merged_into`, `family_id`, `supplier_id` | RESTRICT | El dominio reasigna antes |
| `attachment_blob` (borrado directo) | — | — | `attachment_blob_no_delete` solo deja borrar los bytes cuando su adjunto ya no existe |

Que el recurso ya no exista cuando la cascada borra su registro inicial es el
comportamiento de SQLite (las acciones de llave foránea se ejecutan después de
borrar la fila padre); M1.2.1 lo comprueba con una prueba. Si la prueba
mostrara otra cosa, se usa la **variante B**: `price_record.resource_id` con
RESTRICT, el guardado borra primero el registro inicial con una sentencia
propia y `price_record_no_delete` lo deja pasar solo si es el único registro
del recurso y su origen es `alta` o `migracion`. La diferencia es que entonces
un SQL directo podría borrar un registro inicial suelto; la verificación al
abrir (RN‑19) lo repondría como `correccion`. La misma prueba cubre
`attachment_blob_no_delete`, que depende del mismo orden; su variante B es
borrar primero los bytes con una sentencia propia y dejar pasar el borrado solo
cuando el adjunto se borra en la misma transacción, condición que la
verificación al abrir comprueba (cada adjunto tiene sus bytes).

---

## 9. Arquitectura e integración con NEODAPUS

### 9.1 Qué va en cada crate

| Crate | M1.2 agrega |
|---|---|
| `neodapus-domain` | `Resource` ampliada; `ResourceSubkind`, `PercentBase`, `ResourceStatus`; datos por tipo; `CurrencySet` (tres monedas y factores, con sus validaciones); `CostFormulaSet`; `Family`/`FamilyTree`; `Supplier`; `PriceRecord`/`PriceHistory` con datos capturados, fotografía y resultados (§8.1); `Quote`/`QuoteLine` con IVA; `MergeRecord`; `ResourceField`/`ResourceValue`; `AttachmentMeta`; `ResourceOrigin`; `FileKind`; reglas RN‑01 a RN‑73; `norm_v1` (clave normalizada, §8.4.2); `ResourceCatalog` con índice por `(kind, code_norm)`, repeticiones heredadas y promoción del ancla |
| `neodapus-calc` | Conversión a moneda de la obra y fórmulas en el orden de RN‑15 (convertir, aplicar, sumar, redondear una vez); evaluación de fórmulas de costo con su vocabulario; precio neto y comparable; semejanza de descripciones; campos calculados del catálogo |
| `neodapus-app` | Comandos (§9.2); `UsageIndex` y trait `UsageSource` con la fuente simulada para pruebas (§9.4); buscador de recursos con fuentes; puerto `LibraryStore`; pegado de recursos (reutiliza `split_table`, D‑038); servicio de adjuntos (firma, hash, copia temporal, apertura); generación de `uid` |
| `neodapus-store` | Esquema de catálogo v1 compartido; migración 5 de la obra con paso de datos; esquema 1 de la biblioteca; lectura y escritura de las tablas nuevas; registro de `neodapus_norm` en cada conexión (§8.4.3); triggers, índices y llaves foráneas del catálogo y su verificación al abrir; guardado incremental en sitio con claves temporales (§8.4.6); adjuntos por partes; reconocimiento del tipo de archivo |
| `neodapus-desktop` | Vistas: catálogos completos, Todos, Familias, Fórmulas de costo, Proveedores, Cotizaciones, Biblioteca; pestaña Monedas de Datos de la obra; ficha; buscador; panel inferior; diálogos de homologar, depurar y duplicados; F5 contextual; recorrido automático y prueba de uso extendidos |

No se crea ningún crate nuevo. `neodapus-io` sigue en M1.9.

### 9.2 Comandos (reversibles)

`AddResource`, `UpdateResource`, `RemoveResources` (aplica RN‑45: elimina,
desactiva o rechaza por recurso) / `RestoreResources`, `SetResourceStatus`,
`ConvertResourceKind`, `SetResourcesFamily`, `SetResourcePrice` (con su
registro), `SetCurrencies`, `SetCostFormula`, `AddFamily` / `RenameFamily` /
`MergeFamilies` / `RemoveFamily` / `RestoreFamily`, `AddSupplier` /
`UpdateSupplier` / `SetSupplierActive` / `RemoveSupplier`, `AddQuote` /
`UpdateQuote` / `VoidQuote` / `RemoveQuote` / `RestoreQuote`,
`ApplyQuoteLines`, `MergeResources` / `RevertMerge`, `PurgeResources` (la
acción de Depurar: solo recursos marcados, sin usos ni información relacionada),
`AddResourceField` / `UpdateResourceField` / `RemoveResourceField` /
`RestoreResourceField`, `SetResourceValue`, `AddAttachment` /
`RemoveAttachment`, `ImportResources` (copiar de biblioteca u obra),
`UpdateFromLibrary`. En lote, dentro de `Batch`.

En el código, algunos se llaman distinto o se juntaron (`app::command::Command`):

| Aquí | En el código |
|---|---|
| `UpdateResource`, `SetResourcePrice` | `SetResource` |
| `RemoveResources`, `PurgeResources` | `Batch` de `RemoveResource` y `SetResourceStatus` |
| `RestoreResources` | `ReturnResource` |
| `ConvertResourceKind` | `ConvertResource` |
| `SetResourcesFamily` | `SetFamilies` |
| `RenameFamily`, `MergeFamilies`, `RestoreFamily` | `SetFamily`; `Batch` de `SetFamilies` y `RemoveFamily`; `ReturnFamily` y `ReturnFamilies` |
| `UpdateSupplier`, `SetSupplierActive` | `SetSupplier` |
| `UpdateQuote`, `RestoreQuote` | `SetQuote` y `PutQuoteLines`; `ReturnQuote` |
| `ApplyQuoteLines` | `ApplyQuotes` |
| `AddResourceField`, `UpdateResourceField`, `RemoveResourceField`, `RestoreResourceField` | `AddCatalogField`, `SetCatalogField`, `RemoveCatalogField`, `ReturnCatalogFields` |
| `SetResourceValue` | `SetCatalogValues` |
| `AddAttachment`, `RemoveAttachment` | `AddAttachments`, `RemoveAttachments`, `DescribeAttachment` |
| `UpdateFromLibrary` | `UpdateResources` |

Deshacer y rehacer funcionan igual antes de guardar. Después de guardar, como
el archivo protege lo histórico: deshacer un cambio de precio agrega un
registro `deshacer` (RN‑20); deshacer una homologación la revierte y conserva
su registro (RN‑54); deshacer una eliminación vuelve a insertar el recurso con
su id y `uid` (§8.7); y un deshacer que volvería a crear una repetición se
rechaza con el motivo (RN‑05). `RemoveResources` y `PurgeResources` nunca
borran historial (salvo el de un único precio, con su recurso) ni registros de
homologación; si SQLite rechaza una eliminación al guardar, se revierte la
transacción completa y el comando queda sin guardar con el motivo.
`SetCurrencies` y `SetCostFormula` cambian solo derivados y no tocan el
historial (RN‑16).

### 9.3 Biblioteca: puerto y adaptador

- `neodapus-app::ports::LibraryStore`: `create(path, nombre)`,
  `open_read_only(path)`, `open_for_write(path)`, `info()`, `search(consulta)`,
  `resources(uids)`, `write_changes(lote)`. Implementado en `neodapus-store`
  con el mismo código de lectura y escritura del catálogo que usa la obra.
- Registro de bibliotecas y la activa: en `Prefs`, guardando ruta y
  `file_uid`; si el archivo se mueve, se vuelve a ubicar por su `file_uid`.

- **Límite de lo probado [P, D‑195]:** no se ha probado trabajar directamente sobre
  una obra o una biblioteca guardada en una carpeta sincronizada, de red o en una
  memoria. Mientras no se pruebe no se garantiza; no se afirma que falle. Se
  recomienda tener en el disco de la computadora los archivos en uso; los respaldos
  pueden ir a otro lado.

### 9.4 Consulta de utilización: contrato en M1.2, datos reales en M1.3

```rust
// Diseño, no código aplicado.
pub enum UseSite { MatrixComponent { matrix: ResourceId }, ConceptMatrix { node: NodeId }, Version { version: VersionId } }
pub struct ResourceUse {
    pub site: UseSite,
    pub quantity: Option<Quantity>,     // cantidad del recurso en ese lugar
    pub yield_: Option<Decimal>,        // rendimiento
    pub amount: Option<Money>,          // total del recurso en ese lugar
    pub historical: bool,               // de una versión, no de la obra de trabajo
}
pub trait UsageSource {
    fn uses(&self, doc: &ProjectDocument, id: ResourceId) -> Vec<ResourceUse>;
    fn move_uses(&self, doc: &mut ProjectDocument, from: ResourceId, to: ResourceId) -> Vec<MovedUse>;
}
```

- **M1.2:** el índice de usos no tiene fuente real. La interfaz, la baja
  (RN‑45), la depuración (RN‑47) y la homologación (RN‑52 a RN‑54) se prueban con
  una **fuente simulada** que vive solo en las pruebas y en el modo de
  recorrido automático. «Matrices donde se usa» **no está integrada con matrices
  en M1.2**.
- **M1.3:** registra la fuente real sobre las composiciones; calcula
  cantidades, rendimientos y totales reales; habilita la navegación a matrices
  y la edición desde el panel. Es un criterio de aceptación de M1.3, no de M1.2.
  También lo es que un recurso inactivo no se pueda agregar a una composición, y que
  siga valiendo donde ya estaba (RN‑49).

### 9.5 Reutilización de lo que ya existe

| Ya existe | Se reutiliza para |
|---|---|
| `ResourceKind` (8 tipos, claves guardadas) | Las ocho naturalezas, sin cambios de claves |
| `ResourceCatalog::from_items` con validación de ids | Base de la carga ampliada |
| Lectura estricta de números y fechas (D‑020, D‑021, D‑026, D‑036) | Campos nuevos |
| `search::normalize` / `matches` | F5 y duplicados. No sirve para la clave: solo cubre las vocales acentuadas y no trata espacios; la clave usa `norm_v1` (§8.4.2) |
| Filtros por columna (D‑035), orden y selección | Vistas de catálogo |
| Motor de fórmulas (D‑031): parser a árbol, evaluación decimal comprobada, sin `eval` | Fórmulas de costo y campos calculados del catálogo. Hoy sus referencias integradas son las de la hoja (`cantidad`, `pu`, `importe`); se generaliza para que cada uso declare su vocabulario, sin cambiar el comportamiento de la hoja (las pruebas de M1.1 deben pasar igual). Si la generalización resultara forzada, se separa un evaluador para recursos que comparta solo el parser |
| «Importar campos» (D‑008) | Campos del catálogo |
| Pegado con asistente (D‑038) | Pegar recursos |
| Comandos atómicos y deshacer (D‑004) | Todas las operaciones |
| Guardado incremental (D‑033) y recuperación (D‑037) | Tablas nuevas. Para los recursos, el borrado y reinserción de hoy se sustituye por el guardado en sitio de §8.4.6; la transacción única y la recuperación ante cortes no cambian |
| Respaldo `.zip` (D‑044, D‑046) | Obras con adjuntos; también bibliotecas |
| Registro de vistas con etapa | Vistas nuevas |
| Recorrido automático y prueba de uso (D‑024, D‑039) | Aceptación de la interfaz |

### 9.6 Integración con el resto

| Con | Cómo |
|---|---|
| Obras y Datos de la obra | Catálogo dentro del archivo; pestaña Monedas nueva (DP‑18); «Importar parámetros de otra obra» (D‑042) incluye monedas y fórmulas generales |
| Hoja de presupuesto | Sin cambio en M1.2 |
| Matrices (M1.3) | M1.3 agrega la composición, registra su `UsageSource`, usa el costo final del recurso y define F5 en desglose y hoja |
| Versiones (M1.1) | Sin cambio en M1.2. Dependencia para M1.3: guardar recursos, factores y fórmulas con que se calculó cada versión |
| Historial de precios | Base de «Actualizar precios» (M1.9) y escalatorias (M2) |
| Presupuesto en dos monedas (M1.9) | Usa las monedas y fórmulas de M1.2 sin cambiarlas |
| Mano de obra (M1.4) y equipo (M1.5) | Migraciones propias sobre `resource_labor` y `resource_equipment` |

---

## 10. División de entregas M1.2.1 a M1.2.9

La división cambió respecto a la revisión 1: las tres monedas y las fórmulas
de costo son ahora alcance de M1.2 [A DP‑10, DP‑11] y tienen su propia
entrega, antes de la ficha, porque la ficha muestra el costo base y el final.
El buscador se construye en M1.2.4 sobre la obra y se extiende a la biblioteca
y a F5 en M1.2.6. La integración final pasa a M1.2.9. No hay dependencias
circulares: cada entrega depende solo de las anteriores.

| Entrega | Nombre | Depende de |
|---|---|---|
| M1.2.1 | Modelo de datos, migraciones y tipos de archivo | — |
| M1.2.2 | Tres monedas y fórmulas de costo | M1.2.1 |
| M1.2.3 | Ficha, alta, edición, estados y eliminación segura | M1.2.2 |
| M1.2.4 | Familias, vista Todos, buscador sobre la obra, filtros y pegado | M1.2.3 |
| M1.2.5 | Historial de precios, proveedores y cotizaciones con IVA | M1.2.4 |
| M1.2.6 | Biblioteca `.neodapuslib` y F5 contextual | M1.2.5 |
| M1.2.7 | Duplicados, homologación, depuración y consulta de utilización (fuente simulada) | M1.2.6 |
| M1.2.8 | Adjuntos y campos personalizados del catálogo | M1.2.7 |
| M1.2.9 | Integración, aceptación con catálogo real, rendimiento y documentación | M1.2.1 a M1.2.8 |

Cada entrega termina con `fmt`, `clippy -D warnings`, todas las pruebas,
recorrido automático y prueba de uso del ejecutable en verde en la CI de Linux
y Windows, bitácora y capturas al día, y **la revisión de Antonio** antes de la
siguiente.

### M1.2.1 · Modelo de datos, migraciones y tipos de archivo

- **Objetivo:** guardar todo lo de M1.2 sin romper nada, distinguir obra de
  biblioteca y dejar en SQLite las garantías de integridad.
- **Incluye:** tipos de dominio de §8.1 con validaciones (incluidos
  `PriceRecord` y `PriceHistory`); `norm_v1`; esquema de catálogo v1
  compartido con sus llaves foráneas (§8.7); función `neodapus_norm` registrada
  en cada conexión; triggers e índices de §8.4.4 y §8.4.5; migración 5 de la
  obra con paso de datos y marcas heredadas (§8.5); esquema 1 de la biblioteca;
  `file_kind`, `application_id` y su validación al abrir; lectura y escritura
  completa; guardado incremental en sitio con claves temporales (§8.4.6);
  verificaciones al abrir (§8.4.7, RN‑19); `uuid` como dependencia directa.
- **Afecta:** `domain/resource.rs` y módulos nuevos (normalización, historial),
  `store/migrations.rs`, `store/sqlite.rs` (registro de la función),
  `store/incremental.rs` (guardado en sitio), nuevo `store/catalog_schema.rs`,
  `app/document.rs`, `Cargo.toml` del crate que genere UUID.
- **Riesgos:** paso de datos dentro de la migración; que la promoción del
  ancla del dominio y la de SQLite difieran; el momento de la cascada del
  registro inicial (§8.7); una conexión abierta sin la función.
- **Aceptación** (cada caso, además, cerrando y abriendo el archivo después):
  - *Migración:* archivos de esquema 1–4, incluidos con claves repetidas
    dentro de una naturaleza y entre naturalezas, abren con los mismos recursos
    y el mismo costo directo al centavo; las repeticiones dentro de una
    naturaleza quedan como advertencia, con ancla en el de id menor.
  - *Unicidad, por el dominio y por SQL directo:* los casos de §8.4.8, uno por
    uno: `001` en tres naturalezas se admite; dos `001`, `001` con ` 001 ` y
    `Ácido` con `acido` en la misma naturaleza se rechazan; `INSERT` con
    `legacy_dup = 1`, `code_norm` falsa y `legacy_dup` de 0 a 1 se rechazan;
    renombrar un heredado a clave libre se admite y quita la marca; eliminar,
    renombrar o cambiar de naturaleza el ancla promueve al heredado de id menor,
    con dos y con tres heredados en el grupo.
  - *Guardado en sitio:* intercambiar las claves de dos recursos; rotar las de
    N recursos (N = 3 y N = 50); cambiar la clave de un heredado y la de un
    ancla; actualizar un recurso con historial, renglones de cotización y
    adjuntos; actualizar recursos que son destino u origen de homologaciones
    vigentes y revertidas; guardar un lote con altas, cambios, eliminaciones e
    intercambios. Después de cada uno: ids y `uid` iguales, todas las
    referencias intactas (comparación completa de cada tabla) y ninguna clave
    temporal en el archivo.
  - *Fallo a mitad:* un error provocado después del paso 2 y otro después del
    paso 4 del guardado dejan el archivo igual que antes (comparación de todas
    las tablas) y el documento con sus cambios sin guardar; un corte del
    proceso durante el guardado también (D‑037).
  - *Historia y eliminación por SQL directo:* cambiar un costo de un registro
    de historial, borrar un registro de historial o de homologación, borrar un
    renglón aplicado y borrar un recurso con historial, cotización, adjunto o
    que estuvo en una homologación revertida se rechazan; cambiar la nota de un
    registro se admite; un recurso con solo el registro inicial se elimina y sus
    datos dependientes desaparecen en cascada; una prueba confirma el momento
    de la cascada del registro inicial (§8.7).
  - *Marcas con NULL:* `INSERT` con `legacy_dup = NULL`, ancla de 0 a NULL y
    heredado de 1 a NULL fallan y las marcas del grupo quedan intactas.
  - *Reemplazos:* `INSERT OR REPLACE`, `REPLACE INTO` y `UPDATE OR REPLACE`
    con un id existente y con cada índice único (`uid`, `(kind, code_norm)`
    contra un ancla, `name_norm` del proveedor, nombre de familia entre
    hermanos) en `resource`, `price_record`, `merge_record`, `merge_source`,
    `attachment_blob` y las demás tablas protegidas fallan, y la fila existente,
    su historial y sus referencias quedan iguales; cada prueba se corre con
    `recursive_triggers` activado y desactivado, para comprobar que los triggers
    contra colisiones bastan solos. Con el pragma activado, la promoción del
    ancla, la cascada del registro inicial y la de los bytes de un adjunto, y
    todas las pruebas de guardado, siguen pasando. La prueba sobre el código de
    `neodapus-store` no encuentra `REPLACE` ni `ON CONFLICT` en tablas
    protegidas.
  - *Herramienta externa:* sin la función registrada, las lecturas funcionan;
    `DELETE` de un recurso sin relaciones, de un heredado y de un ancla sin
    repetidos falla, igual que cualquier escritura en las demás tablas del
    catálogo; desde NEODAPUS, la eliminación autorizada sigue funcionando.
  - *Apertura:* un archivo con un trigger quitado, una `code_norm` incoherente
    o una clave temporal se rechaza como dañado; una biblioteca abierta como
    obra y una obra abierta como biblioteca dan el error correcto; ida y vuelta
    sin pérdida de cada tabla con valores límite.
- **Terminada cuando:** lo anterior en Linux y Windows, sin cambios visibles en
  la interfaz salvo las advertencias.

### M1.2.2 · Tres monedas y fórmulas de costo

- **Objetivo:** costo base y costo final correctos y reproducibles.
- **Incluye:** pestaña Monedas de Datos de la obra, que reemplaza el campo
  «Tipo de cambio» [A DP‑18];
  `SetCurrencies` con vista previa; cálculo de `B` y `F` en el orden de
  RN‑15 (convertir, aplicar la fórmula de cada parte, sumar, redondear una
  vez); fotografía de parámetros en cada registro del historial (RN‑18) y
  recálculo de derivados sin agregar registros (RN‑16, RN‑19); vista «Fórmulas
  de costo» por naturaleza y moneda; fórmulas particulares e índices en el
  modelo; generalización del motor de fórmulas con vocabulario por uso;
  validación (referencias inexistentes, ciclos), evaluación y manejo de errores
  (RN‑22 a RN‑28).
- **Afecta:** `calc/formula.rs` (vocabulario), nuevo `calc/resource_cost.rs`,
  `domain/project.rs` (monedas), `desktop/dialogs/project.rs`, nueva vista de
  fórmulas.
- **Riesgos:** dirección del tipo de cambio (se prueba con casos que fallarían
  si se multiplicara); orden de conversión y fórmulas (se prueba con el ejemplo
  2 de §4.3 y su contraste); que la generalización del motor cambie la hoja (las
  pruebas de M1.1 deben pasar sin tocarse).
- **Aceptación:** casos de prueba con resultados calculados a mano: obra =
  nacional (`TC_N = 1`), obra = extranjera, obra distinta de ambas, sin
  extranjera; factor 0 y negativo rechazados; `C_E` sin moneda extranjera
  rechazado; fórmula general, particular que la sustituye, fórmula con índice
  sin capturar (error), con referencia inexistente, con referencia a `costo
  final` (ciclo), con división entre cero; el error no cambia los costos
  capturados; deshacer regresa todo; los resultados son idénticos en Linux y
  Windows.
  - *Orden del cálculo:* el ejemplo 2 de §4.3 (obra en EUR, nacional MXN con
    `TC_N = 20`, extranjera USD con `TC_E = 1.10`, fórmulas `max(costo, 60)` y
    `redondear(costo * (1 + indice4), 0)`) da costo base `100.000000000000` y
    costo final `114.000000000000`; una prueba de contraste comprueba que
    aplicar la fórmula antes de convertir habría dado `103.636363636364`, para
    que un cambio de orden no pase inadvertido. También: `costo_nacional` en la
    fórmula extranjera; `costo_nacional` en la nacional (referencia
    inexistente); parte vacía que no evalúa su fórmula; constante interpretada
    en moneda de la obra.
  - *Historial y parámetros:* registrar un precio; cambiar `TC_N`; cambiar
    `TC_E`; cambiar una fórmula general; cambiar una fórmula particular;
    cambiar un índice; cerrar y abrir. Después de cada paso: el precio
    capturado es el registrado; los costos derivados son los recalculados con
    la configuración vigente; los registros anteriores siguen idénticos (misma
    fotografía y mismos resultados); el número de registros no cambió y no
    aparece ningún registro `correccion`. Un archivo preparado con la ficha
    distinta del último registro sí recibe una `correccion` al abrir.

### M1.2.3 · Ficha, alta, edición, estados y eliminación segura

- **Objetivo:** capturar y mantener recursos de las ocho naturalezas.
- **Incluye:** ficha (§7.3) con subtipos, costos, fórmulas e índices; alta
  desde la vista y desde Todos; edición en celda; registro inicial de historial;
  estados activo e inactivo; conversión de tipo; eliminación según RN‑45 con la
  fuente simulada de usos y datos relacionados preparados en las pruebas;
  deshacer de todo.
- **Afecta:** `app/command.rs`, nuevo `app/resources.rs`,
  `desktop/views/catalog.rs`, nuevo `desktop/dialogs/resource.rs`,
  `desktop/shell/ribbon.rs`.
- **Riesgos:** validación distinta entre ficha y celda (se valida en el
  dominio, en un solo lugar).
- **Aceptación:** alta, edición y baja de cada naturaleza y subtipo; material
  `001`, mano de obra `001` y equipo `001` coexisten; un segundo material `001`
  (o ` 001 `, o con acento distinto) se rechaza en alta, celda, ficha y
  renombre, también cuando el archivo ya trae materiales `001` heredados; un
  recurso que solo ha tenido un precio se elimina (rev. 2.5); con otro precio, con un
  renglón de cotización o con un adjunto (preparados en la prueba) se desactiva;
  con un uso simulado se bloquea y ofrece desactivar o reemplazar; inactivo no
  sale en el buscador por omisión; todo se deshace; persiste tras cerrar y
  abrir.

### M1.2.4 · Familias, vista Todos, buscador sobre la obra, filtros y pegado

- **Estado:** aprobada y cerrada el 25/12/2026 (`CIERRE_M1.2.4.md`).
- **Objetivo:** clasificar y encontrar dentro de la obra.
- **Incluye:** vista Familias y subfamilias (RN‑29 a RN‑33); cambiar familia en
  lote; vista Todos completa; filtros por familia, subfamilia y naturaleza;
  búsqueda en la vista; agrupar; columnas configurables; **componente buscador
  de recursos** con la obra como fuente (sin F5 todavía); copiar con
  encabezados y pegar desde Excel creando o actualizando por `(naturaleza,
  clave)`, con selección de naturaleza por renglón en Todos (RN‑07).
- **Pendientes de la auditoría de M1.2.3 que atiende** (criterios en `ROADMAP_M1.md`, D‑099):
  indicador de compuesto (H‑10), unidad porcentual desde la celda (H‑12), familias de H‑16 y
  unidad sugerida (H‑19). También los índices 1 a 6 como columnas de las listas (A‑01, D‑110) y,
  al inicio, lo escrito que se pierde al pasar a otra nota o fórmula (N‑06, D‑111).
- **Se agregó con el plan** (D‑114): copiar un recurso arrastrándolo (pág. 253), pegar sin clave
  (pág. 60), condiciones «comienza con», «acaba con» y «está entre», ordenar por varias columnas
  y las correcciones F‑07, F‑08, F‑10 a F‑12, F‑18, F‑20, F‑21, F‑23, N‑05 y O‑2.
- **Afecta:** `desktop/views/catalog.rs`, nuevos `desktop/views/families.rs` y
  `desktop/dialogs/resource_search.rs`, `app/clipboard.rs`, `app/filters.rs`.
- **Aceptación:** eliminar una familia con recursos los mueve a la elegida y se
  deshace; pegar 1 000 renglones crea o actualiza en un solo comando y reporta
  cuántos de cada cosa; un renglón sin naturaleza en Todos no se aplica sin
  elegirla; el buscador encuentra por clave, clave de usuario y descripción, con
  todas/alguna palabra y al inicio/cualquier lugar, igual que una consulta de
  referencia en la prueba.

### M1.2.5 · Historial de precios, proveedores y cotizaciones con IVA

- **Estado:** aprobada y cerrada el 25/12/2026 (`CIERRE_M1.2.5.md`).
- **Objetivo:** saber de dónde sale cada precio y comparar proveedores sin IVA.
- **Incluye:** historial visible en ficha y panel, con factores; proveedores;
  cotizaciones con moneda, IVA por omisión, renglones con precio original, IVA,
  tasa, factor, neto y comparable; incompletos; vigencia; comparativo; aplicar
  como vigente (RN‑41); anular y eliminar (RN‑42). Agregar renglones usa el
  buscador de M1.2.4.
- **Pendientes de la auditoría de M1.2.3 que atiende:** proveedores de H‑16, y editar la nota de un
  registro del historial y consultar sus parámetros (A‑02, D‑110). Criterios en `ROADMAP_M1.md`.
- **Afecta:** nuevos `domain/quote.rs`, `domain/price.rs`, `app/quotes.rs`,
  `calc/quote.rs`, `desktop/views/suppliers.rs`, `desktop/views/quotes.rs`.
- **Aceptación:** caso preparado de 3 proveedores y 10 recursos con unidades
  distintas, cotizaciones sin IVA y con IVA al 16 % y al 8 %: precios neto y
  comparable y mínimos del comparativo al centavo; un renglón con IVA sin tasa
  queda incompleto, no se compara ni se aplica, y el programa no pone una tasa
  por su cuenta; aplicar deja un registro con la fotografía de parámetros y la
  nota; deshacer antes de guardar lo quita y después de guardar agrega un
  registro `deshacer`; una cotización aplicada no se elimina, se anula; una
  cotización sin renglones aplicados se elimina junto con sus renglones y
  adjuntos en una sola transacción (RN‑42); un proveedor con cotizaciones o
  con adjuntos no se elimina, se desactiva.

### M1.2.6 · Biblioteca `.neodapuslib` y F5 contextual

- **Estado:** aprobada y cerrada el 26/12/2026 (`CIERRE_M1.2.6.md`).
- **Objetivo:** reutilizar recursos entre obras sin quitar autonomía a la obra.
- **Incluye:** crear, registrar varias, elegir la activa, explorar en solo
  lectura, editar; copiar a la obra con liga, fórmulas particulares e índices
  (RN‑28) y reglas de monedas (§6.9); comparar y actualizar con selección y
  confirmación; enviar a la biblioteca; buscar también en otras obras; alta por
  clave que la encuentra en la biblioteca (§6.1); **F5 contextual** con sus
  reglas (§6.4).
- **Afecta:** `app/ports.rs`, nuevos `app/library_catalog.rs` y
  `store/library.rs`, `desktop/app.rs` (F5), vista Biblioteca.
- **Riesgos:** biblioteca movida o futura; rendimiento; dos archivos (RN‑73).
- **Aceptación:** con una biblioteca controlada de 50 000 recursos, una
  búsqueda responde en menos de 200 ms (medido en la CI); copiar 200 recursos
  deja 200 ligas y no cambia la biblioteca; cambiar la biblioteca no cambia la
  obra; «Comparar» detecta exactamente los cambiados y solo se aplica lo
  seleccionado y confirmado; la obra abre y calcula igual con la biblioteca
  borrada; F5 abre el buscador en una vista de catálogo con el foco en la tabla,
  no hace nada nuevo con el foco en un campo de texto, una celda en edición o un
  diálogo, y fuera de las vistas de catálogo hace la búsqueda global de antes;
  Ctrl+F sigue igual (prueba de uso con teclas reales); un recurso inactivo, aun
  visible con «incluir inactivos», no se transfiere (RN‑49).

### M1.2.7 · Duplicados, homologación, depuración y consulta de utilización

- **Estado:** aprobada y cerrada el 27/12/2026 (`CIERRE_M1.2.7.md`).
- **Objetivo:** catálogos limpios sin perder información, y el puente hacia
  M1.3.
- **Incluye:** «Duplicados posibles» (§6.7); homologar con RN‑50 a RN‑55;
  revertir homologación; depurar (RN‑47); `UsageIndex` y `UsageSource` con la
  fuente simulada; panel «Dónde se usa» con su contrato, columnas, mensaje sin
  usos y navegación probada con la fuente simulada.
- **Afecta:** nuevos `app/merge.rs`, `app/usage.rs`, `calc/similarity.rs`,
  diálogos de homologar y depurar, panel inferior.
- **Aceptación:** con un catálogo preparado de 500 recursos y 40 duplicados
  sembrados (incluidos pares con la misma clave en naturalezas distintas, que
  **no** deben agruparse), se encuentran los 40 y ningún grupo junta naturalezas
  o unidades distintas; dos descripciones parecidas con otro aislamiento u otra
  pared no se proponen, y con otro calibre o amperaje sí, con la diferencia
  resaltada (§6.7); homologar mueve los usos simulados al destino, conserva
  todo en los orígenes y se revierte después de guardar y volver a abrir,
  dejando el documento igual (comparación completa) salvo el registro, que se
  conserva marcado como revertido; después de revertir, pedir eliminar el
  destino o un origen los desactiva (no los elimina), por la interfaz y por
  SQL directo; unidades o naturalezas distintas se bloquean con mensaje; un recurso que
  ya sustituye a otros no se homologa hasta revertir (§8.6); depurar empieza sin nada
  marcado, también con usos simulados, y no se ejecuta sin selección (RN‑47); depurar no elimina recursos con usos
  simulados ni con información relacionada; el panel muestra los usos
  simulados y el mensaje correcto sin ellos; un inactivo no se admite como destino
  de una homologación, porque recibiría usos nuevos (RN‑49).
- **No incluye:** usos reales en matrices (M1.3).

### M1.2.8 · Adjuntos y campos personalizados del catálogo

- **Estado:** aprobada y cerrada el 29/12/2026 (`CIERRE_M1.2.8.md`).
- **Objetivo:** documentar recursos y extender su ficha.
- **Incluye:** adjuntos con RN‑56 a RN‑63 (hash SHA‑256, DP‑17); campos del
  catálogo con RN‑64 a RN‑68; importar campos de otra obra o de la biblioteca.
- **Afecta:** `store` (blobs por partes), nuevos `app/attachments.rs` y
  `app/resource_fields.rs`, `calc/custom.rs`, `Cargo.toml` (dependencia directa
  `sha2`, DP‑17).
- **Aceptación:** un PDF de 25 MB exactos se guarda, se respalda en `.zip`, se
  restaura y se abre con el mismo hash; uno de 25 MB + 1 byte se rechaza; un
  ejecutable renombrado a `.pdf` se rechaza por su firma; un documento con
  macros renombrado a `.docx` se rechaza; nombres con caracteres prohibidos o
  reservados se rechazan; una alteración del blob en el archivo se detecta al
  abrir el adjunto; la copia temporal se borra al cerrar; un adjunto no guardado
  desaparece al cerrar sin guardar; quitar un adjunto se deshace; un campo
  calculado se evalúa y su eliminación se deshace con sus valores.

### M1.2.9 · Integración, aceptación con catálogo real, rendimiento y documentación

- **Objetivo:** cerrar M1.2.
- **Incluye:** auditoría general; aceptación con un catálogo real de JADA
  (§11.3); pruebas de rendimiento con datos controlados; documentos
  (`ENTREGA_M1.2.md`, `UI_UX_M1.md` §7, `ARCHITECTURE.md` §7, `ROADMAP_M1.md`,
  bitácora); recorrido automático y prueba de uso completos.
- **Aceptación:** §15.

---

## 11. Estrategia de pruebas

### 11.1 Niveles

| Nivel | Qué cubre | Dónde |
|---|---|---|
| Unitarias del dominio | RN‑01 a RN‑68, normalización, invariantes, unicidad por naturaleza | `neodapus-domain` |
| Cálculo | Conversión de monedas, fórmulas, neto y comparable, semejanza, campos calculados | `neodapus-calc` |
| Comandos | Cada comando y su inverso; lotes atómicos; deshacer después de guardar | `neodapus-app` |
| Persistencia | Ida y vuelta, migraciones 1→5, biblioteca, tipo de archivo, datos corruptos, corte a mitad del guardado | `neodapus-store` |
| Propiedades | Secuencias aleatorias (semilla fija) de comandos y su deshacer dejan el documento igual | `neodapus-app` |
| Interfaz | Recorrido automático con verificación de efectos | CI Linux |
| Ejecutable | `--prueba-de-uso` con teclas reales (incluido F5 con distintos focos), portapapeles y archivos | CI Linux y Windows |
| Aceptación | Catálogo real de JADA (privado) | Prueba ignorada con variable de entorno |
| Rendimiento | Biblioteca de 50 000 recursos generada | CI |

### 11.2 Casos, incluidos los límite

| Tema | Casos |
|---|---|
| Alta y edición | Cada naturaleza y subtipo; clave vacía, con espacios, con salto de línea, de 31 caracteres; descripción o unidad vacía; costo negativo, 10¹², 13 decimales; fecha ilegible o futura |
| Claves por naturaleza | `001` en material, mano de obra y equipo a la vez (válido); `001` y ` 001 ` en material (rechazado); `Ácido` y `acido` en material (rechazado); `Año` y `Ano` (distintas, válido); clave con espacio sin separación, con ancho completo o con acento escrito aparte; clave con U+E000 o con un carácter invisible (rechazada); repeticiones heredadas que abren y no permiten una tercera; renombrar un heredado a clave libre quita su marca; deshacer después de guardar ese renombre (rechazado con motivo); pegar en Todos con una clave que existe en dos naturalezas pide elegir |
| Reemplazos implícitos | `INSERT OR REPLACE`, `REPLACE INTO` y `UPDATE OR REPLACE` con conflicto de id y de cada índice único en las once tablas protegidas, con `recursive_triggers` activado y desactivado; `UPDATE OR REPLACE` con `legacy_dup = NULL`; cambiar los bytes de un adjunto; la conexión no se usa si un pragma no quedó activo; prueba sobre el código sin `REPLACE` ni `ON CONFLICT` en tablas protegidas |
| Unicidad en SQLite (SQL directo) | Los casos de §8.4.8; `legacy_dup = NULL` al insertar, ancla de 0 a NULL y heredado de 1 a NULL (rechazados, con las marcas del grupo intactas); `legacy_dup = 2` o `'x'` (rechazado); `DELETE` sin la función de un recurso sin relaciones, de un heredado y de un ancla sin repetidos (rechazados) y el mismo borrado desde NEODAPUS (admitido); escritura sin la función en cada tabla del catálogo (rechazada); promoción del ancla con dos y tres heredados al eliminar, renombrar o cambiar de naturaleza el ancla; escritura sin la función registrada (falla); archivo con un trigger quitado o una `code_norm` alterada (rechazado al abrir) |
| Guardado en sitio | Intercambio de claves de 2 recursos; rotación de 3 y de 50; cambio de clave de un heredado y de un ancla; recurso con historial, cotizaciones y adjuntos; recursos en homologaciones vigentes y revertidas; lote mixto; fallo provocado después de los pasos 2 y 4; corte del proceso; después de cada uno, cerrar y abrir y comparar ids, `uid` y todas las referencias |
| Monedas | Obra = nacional; obra = extranjera; obra distinta de ambas; sin extranjera; factor 0, negativo, 10¹², 13 decimales; dirección comprobada con un caso donde multiplicar daría otro resultado; cambio de factor con historial intacto; obra de M1.1 con moneda secundaria migra con advertencia |
| Fórmulas | Sin fórmula (final = base); general; particular que sustituye; vocabulario fuera de lugar (`indice4` o `costo_nacional` en la nacional); `costo_nacional` en la extranjera; referencia inexistente; ciclo; índice sin capturar; división entre cero; resultado negativo; desbordamiento; parte vacía que no evalúa su fórmula; idéntico en Linux y Windows |
| Orden de conversión y fórmulas | Ejemplo 2 de §4.3 (114.000000000000 EUR) y su contraste con el orden contrario (103.636363636364 EUR); fórmula lineal `costo * 1.1`, que da lo mismo en los dos órdenes; redondeo único de la suma |
| Referencias activas | Baja con uso simulado bloqueada; desactivar con uso; convertir de tipo con uso bloqueado |
| Información relacionada | Un solo precio, aunque se haya quitado: se elimina, con sus datos dependientes en cascada; con más de un precio, cotización, adjunto, o como destino u origen de una homologación vigente o revertida: se desactiva; el registro de homologación no se borra; selección mixta con una vista previa |
| Familias | Dos niveles; nombre repetido entre hermanos bloquea y entre familias no; eliminar con recursos; fusionar; deshacer |
| Búsqueda | Todas/alguna palabra; al inicio/cualquier lugar; acentos; texto vacío; inactivos excluidos e incluidos; homologados nunca; la misma clave en dos naturalezas sale dos veces con su naturaleza; fuente que desaparece a mitad |
| F5 | Vista de catálogo con foco en tabla; con foco en filtro de texto; celda en edición; ficha abierta; buscador abierto; vista de hoja; Ctrl+F en todas |
| Biblioteca | Crear, registrar dos, cambiar la activa; copiar con clave existente en la misma naturaleza (ofrece comparar) y en otra (copia normal); moneda extranjera ausente en la obra (no copia, con motivo); fórmulas e índices copiados; obra sin biblioteca; biblioteca futura; tipo de archivo cruzado |
| Historial | Cada origen; fotografía completa en cada registro; registro con error de fórmula (motivo en lugar del costo final); cambiar `TC_N`, `TC_E`, una fórmula general, una particular o un índice no agrega registros ni produce correcciones, antes y después de cerrar y abrir; invariante de datos capturados roto en un archivo preparado (agrega `correccion`); deshacer antes de guardar quita el registro y después agrega `deshacer`; cambiar o borrar un registro por SQL (rechazado) |
| Cotizaciones | Sin IVA; con IVA al 16 %; con IVA sin tasa (incompleto); tasa 0 %; tasa 100 %; factor 0 o negativo rechazado; moneda extranjera; vencida; anular aplicada; aplicar con y sin «otra parte en cero» |
| Homologación | Naturalezas distintas; unidades distintas; origen = destino; ya homologado; destino homologado; origen que ya sustituye a otros (bloqueado hasta revertir, §8.6); revertir tras guardar (el registro se conserva); revertir dos veces (rechazado); deshacer una reversión guardada (homologación nueva); eliminar el destino o un origen después de revertir (se desactivan); usos simulados movidos y regresados |
| Referencias históricas | Homologar, eliminar y cambiar factores no cambian versiones congeladas (comparación del árbol de versiones) |
| Adjuntos | Adjunto sin dueño o con dos (rechazado por `CHECK`); cambiar su dueño (rechazado); eliminar un proveedor con adjuntos (se desactiva; por SQL, rechazado); eliminar una cotización sin renglones aplicados con adjuntos (adjuntos, bytes, renglones y cotización se borran en una transacción; fallo provocado entre pasos deja todo igual); borrar por SQL los bytes de un adjunto existente (rechazado); deshacer la eliminación de la cotización después de guardar (regresa con sus adjuntos y los mismos ids); 0 bytes; 25 MB exactos; 25 MB + 1; firma que no coincide con la extensión; documento con macros; nombre reservado; blob alterado; respaldo y restauración; copia temporal borrada |
| Campos | Nombre que choca con un campo fijo; calculado sobre costo final; calculado usado en fórmula de costo (rechazado); borrar con valores |
| Persistencia y migraciones | Cerrar y abrir tras cada operación; migración en memoria sin tocar el archivo hasta guardar; archivos de esquema 1, 2, 3 y 4; un esquema posterior al del programa, rechazado; biblioteca de esquema 1 |
| Recuperación | Corte durante el guardado de muchos registros, de un intercambio de claves y de un adjunto grande |
| Integración M1.1 | Mini Súper abre y cuadra al centavo con IL‑01 provisional sin cambiarlo; versiones, campos de la hoja y respaldos funcionan igual; fórmulas de la hoja dan lo mismo tras generalizar el motor |
| Compatibilidad M1.3 | La fuente simulada representa componentes de matriz: baja bloqueada, homologación que mueve usos, panel con cantidades y rendimientos |

### 11.3 Aceptación con datos reales [A DP‑13]

- Un catálogo real de JADA, del tamaño que tenga, **sin un mínimo ni máximo
  arbitrario**, suficientemente representativo de las funciones disponibles.
- Los datos reales quedan **fuera del repositorio público**, en
  `/mnt/project-files/neodapus-privado/`, como en D‑040.
- Se completan con **datos sintéticos** los tipos de recurso o situaciones que
  el catálogo real no tenga (por ejemplo, moneda extranjera, cotizaciones con
  IVA, repeticiones heredadas).
- Se verifica: importación por pegado sin pérdidas; número de recursos por
  naturaleza; familias; búsqueda de los recursos que Antonio indique;
  homologación de los duplicados que él confirme.
- El **rendimiento** se mide aparte, con conjuntos controlados (biblioteca de
  50 000 recursos), no con el catálogo real.

---

## 12. Matriz de trazabilidad

Grupo: **D** documentado · **R** deducido · **P** propuesta NEODAPUS · **A**
dictamen de Antonio (convierte una P en decisión; no la vuelve D). Páginas:
impresa (PDF = impresa + 2, comprobado en el PDF original).

| # | Funcionalidad o requisito | Manual: página impresa (PDF) | Comportamiento documentado en OPUS | Propuesta NEODAPUS | Criterio de aceptación | Grupo |
|---|---|---|---|---|---|---|
| T01 | Catálogo por naturaleza dentro de la obra | 60 (62) | Los recursos se guardan en su catálogo al crearse | Igual, dentro del `.neodapus` | Ida y vuelta sin pérdida | D |
| T02 | Ocho naturalezas | 57–58 (59–60), 30 (32) | Las ocho | Las ocho de `ResourceKind`, claves sin cambio | Alta de cada una | D + A |
| T03 | Simple o compuesto | 56–57 (58–59), 71 (73), 75 (77), 82 (84) | Casilla; en herramienta «(Sin efecto)»; matriz siempre | Casilla; herramienta nunca; matriz siempre; composición en M1.3 | Herramienta compuesta rechazada | D + P |
| T04 | Subtipos | 72, 76, 77, 86 (74, 78, 79, 88) | Material, herramienta, equipo, trabajo | Subtipo estructurado; obligatorio en equipo y trabajo | Equipo y trabajo sin subtipo rechazados | D + P |
| T05 | Básicos | — | No es tipo | Auxiliares o compuestos | No hay noveno tipo | R + A |
| T06 | Subcontratos, acarreos, destajos | 86 (88) | Subtipos de trabajo | Subtipos de Trabajos | Filtro por subtipo | D + A |
| T07 | Conceptos de referencia | 81 (83), 146–147 (148–149) | Matrices y catálogo de referencia | Matrices reutilizables desde la biblioteca (M1.3) | La biblioteca admite matrices | R + A |
| T08 | Recursos porcentuales | 95 (97), 75 (77) | `(%)mo` `(%)m` `(%)e` `(%)he` | `percent_base`; una unidad con % es una de las cuatro (RN‑11) | Compuesto porcentual rechazado; «(%)mat» rechazada | D + P |
| T09 | Campos comunes | 71–86 (73–88) | Clave, tipo, compuesto, unidad, fecha, clave de usuario, familias, costos, descripción, datos adicionales | Anexo B | Ida y vuelta de cada campo | D |
| T10 | Clave única | 253 (255), 55 (57), 118–119 (120–121) | «Las claves de los recursos son únicas dentro de los catálogos» (pág. 253); búsqueda por clave | **Única por naturaleza**, porque hay un catálogo por cada una, con `norm_v1` | `001` en tres naturalezas válido; repetida en una, con espacios o con acento distinto, rechazada | D + R + A |
| T11 | Repeticiones heredadas | — | — | Abren como advertencia; solo la migración las marca; ancla protegida y promovida | Migración sin fallar; no se crean nuevas; promoción del ancla | P + A |
| T12 | Tres monedas | 46–48 (48–50), 237 (239) | Obra, nacional, extranjera; nombre, símbolo, abreviatura, fracción | `currency` con roles | Configuración guardada y validada | D + A |
| T13 | Dirección del tipo de cambio | 47–48 (49–50), 237 (239) | Unidades de esa moneda por 1 de la obra | `B_N = C_N/TC_N`, `B_E = C_E/TC_E` | Caso donde multiplicar falla | D + A |
| T14 | Costo base y final | 71–72 (73–74), 237–239 (239–241) | Base: suma convertida. Final: cada parte se convierte, se le aplica su fórmula y se suman | Convertir, aplicar, sumar y redondear una vez (§4.3, RN‑15) | Ejemplo 2 de §4.3 y su contraste | D + A |
| T15 | Fórmulas generales por naturaleza y moneda | 72 (74), 238 (240) | Par de fórmulas por naturaleza en la configuración del proyecto | `cost_formula` | Se guardan y aplican | D + A |
| T16 | Fórmula particular sustituye a la general | 72 (74), 239 (241) | Si se define, invalida la general | Igual | Particular gana | D + A |
| T17 | Índices 1–3 y 4–6 | 72 (74), 238–239 (240–241) | 1–3 para moneda nacional, 4–6 para extranjera | `index1`…`index6`, vocabulario por moneda | `indice4` en la nacional rechazado | D + A |
| T18 | Evaluación segura de fórmulas | — | — | Motor de árbol, sin `eval`, errores sin corromper | Errores de §11.2 | P + A |
| T19 | Alta en la vista y en Todos | 61 (63) | En Todos pide tipo | Igual | Recorrido | D |
| T20 | Alta por clave con catálogo de referencia | 55 (57), 147 (149) | Obra, referencia, alta | Igual con la biblioteca, dentro de la naturaleza | Clave en biblioteca ofrece copiar | D + A |
| T21 | Modificar con la misma ventana | 62 (64) | Idénticas | Una ficha | Interfaz | D |
| T22 | Eliminar con confirmación | 62 (64) | Borra con aviso | RN‑45: elimina solo sin usos ni información relacionada (incluida cualquier homologación); si no, desactiva o bloquea; SQLite lo garantiza | Casos de §11.2 | D + A |
| T23 | Estado activo/inactivo | — | — | Inactivo fuera de F5, reactivable | Prueba de búsqueda | P + A |
| T24 | Copiar y pegar con Excel | 60 (62) | Pegar da de alta; sin clave actualiza adyacentes; en Todos pide tipo | Crea o actualiza por (naturaleza, clave) | 1 000 renglones | D/R/P |
| T25 | F5 sensible al contexto | 62 (64) | Según el lugar | Solo en vistas de catálogo; no intercepta texto ni diálogos; Ctrl+F global | Prueba de uso con focos | D + A |
| T26 | Parámetros de F5 | 63–65 (65–67) | Campo, posición, palabras, catálogos | Igual + naturaleza, familia, inactivos | Cada combinación | D + P |
| T27 | Resultados de F5 | 63–65 (65–67) | Ordenar, filtrar, Proyecto, arrastrar, varios | Igual, «Fuente» y naturaleza | Teclado | D |
| T28 | Transferencias desde la hoja y componentes | 64–65 (66–67), 10 (12) | Agregar, reemplazar; pasar componentes | M1.3 | — | D (M1.3) |
| T29 | Búsqueda, agrupar, ordenar y filtros en la vista | 66–70 (68–72) | Por columna, operadores Y/O | Filtros D‑035, agrupar | Interfaz | D |
| T30 | Familias de dos niveles compartidas | 116–117 (118–119) | Familia y subfamilia, catálogo único | Igual | Sin tercer nivel ni árbol por tipo | D/R + A |
| T31 | Eliminar familia | 116 (118) | Elimina familia y subfamilias | Pide destino de los recursos | Recursos nunca se borran | D + P |
| T32 | Cambiar familia en lote | 119 (121) | Dos listas | Igual + arrastrar | Un comando | D |
| T33 | Depurar catálogo | 117 (119), 40 (42) | Quita no usados | Solo sin usos ni información relacionada; empieza sin nada marcado [P] | No borra con usos simulados; no se ejecuta sin selección | D + A + P |
| T34 | Homologar | 117–118 (119–120) | Elegir el que se conserva; advierte unidades | Misma naturaleza y unidad, vista previa, reversible, conserva historia | 40 duplicados sembrados | D + A |
| T35 | Duplicados posibles | — | — | Cinco criterios dentro de la naturaleza; en el 4, aislamiento y pared distintos descartan | Sin grupos entre naturalezas; otro calibre se propone, resaltado | P |
| T36 | Insertar componente | 118–119 (120–121) | En matrices de tipos elegidos | M1.3 | — | D (M1.3) |
| T37 | Matrices donde se usa | 120 (122), 10 (12) | Lista con cantidad, rendimiento, total; navegar; editar | M1.2: contrato, panel y fuente simulada; M1.3: datos reales | Panel con fuente simulada | D + A |
| T38 | Adjuntar archivo | 121 (123) | Cualquier formato; columna; abrir con su aplicación | Dentro del archivo; límites; hash; tipos permitidos por firma; copia temporal | §10 M1.2.8 | D + A |
| T39 | Campos personalizados | 35–38 (37–40), 10 (12); folleto 13 | Campos de usuario; en equipo; importar | Campos del catálogo | Ciclo de vida | D |
| T40 | Catálogo de referencia | 146–147 (148–149) | Obra designada; copia al teclear; agregar nuevos; mantener precios | Biblioteca `.neodapuslib` tipo `library` | Tipo de archivo validado; obra sin biblioteca funciona | D + A |
| T41 | Sincronización con vista previa | folleto 20 | Contratistas en doble vía con modificados | Comparar, seleccionar, confirmar | Solo lo seleccionado | D (otro módulo) + A |
| T42 | Fecha del recurso | 71 (73) | Fecha de creación (ficha); de creación o actualización (lista) | Fecha del recurso, aparte de la fecha del precio vigente (RN‑17 y RN‑17a) | Opcional; la del precio es obligatoria con costo | D + P |
| T43 | Historial de precios | — | — | Datos capturados, fotografía de parámetros y resultados de su momento; solo agregable | Cambiar factores o fórmulas no produce correcciones (RN‑19) | P |
| T44 | Proveedor | 72 (74), 78 (80), 128 (130) | Texto en materiales; en equipo, «Propietario» | Catálogo de proveedores | No se borra con cotizaciones | D + P |
| T45 | Cotizaciones con o sin IVA | folleto 26 (Compras) | Comparativos en el Módulo 3 | Precio original, IVA, tasa, neto, comparable | Casos al centavo; sin tasa = incompleto | P + A |
| T46 | Aplicar cotización | — | — | Precio comparable a la parte de su moneda, con nota | Historial ligado | P + A |
| T47 | Actualizar precios en masa | 241–243 (243–245) | Por familia/selección/todos, %, otra obra | M1.9 | — | D (M1.9) |
| T48 | Unidad igual concepto–matriz | 59 (61) | Estrictamente igual | Regla para M1.3; homologación exige unidad igual | Bloqueo | D/R |
| T49 | Decimales | 45 (47) | Parámetros de la obra | Exacto a 12; pantalla con decimales de PU | Ida y vuelta | D |
| T50 | Clave de usuario | 71 (73) | Clave alterna | Opcional, buscable | F5 por clave de usuario | D |
| T51 | Peso e índice INEGI | 72 (74) | Peso para explosión; INEGI para escalatorias | Se capturan | Ida y vuelta | D |
| T52 | Identificadores | — | — | id local, `uid` v4, `file_uid` | Únicos y persistentes | P + A |
| T53 | Unicidad protegida en SQLite | — | — | Función `neodapus_norm`, triggers e índice parcial (§8.4) | Casos de §8.4.8 por SQL directo | P + A |
| T54 | Guardado en sitio | — | — | Actualizaciones en sitio con claves temporales (§8.4.6) | Intercambio de 2 y N claves; ids y referencias intactos; fallo a mitad | P |
| T55 | Variable «costo en moneda nacional» de la fórmula extranjera | 238 (240) | La lista entre sus variables | `costo` = parte extranjera convertida y `costo_nacional` = parte nacional convertida (§3.5) | Las dos variables en una prueba | D + R + P |
| T56 | Conservación de homologaciones | 117–118 (119–120) | Homologar | El registro nunca se borra; sus participantes no se eliminan, se desactivan | Eliminar después de revertir desactiva | P + A |

---

## 13. Riesgos técnicos

| # | Riesgo | Prob. / impacto | Mitigación |
|---|---|---|---|
| R1 | Guardado incremental con muchas tablas, triggers y el índice único parcial | Media / alto | Guardado en sitio con orden fijo y claves temporales (§8.4.6); comprobación antes de `COMMIT`; pruebas de intercambio de N claves, de fallo provocado y de corte (D‑037) |
| R2 | Paso de datos dentro de la migración | Media / alto | Misma transacción; en memoria hasta guardar; archivos de prueba de cada esquema |
| R3 | Marcas de repetición heredada incoherentes, o promoción del ancla distinta entre dominio y SQLite | Baja / medio | Triggers (§8.4.4); misma regla de id menor en el dominio; el guardado compara las marcas después de `COMMIT`; un archivo incoherente se rechaza al abrir |
| R4 | Dirección del tipo de cambio | Media / alto | Pruebas que fallarían si se multiplicara; texto de ayuda en la pantalla; DP‑18 |
| R5 | Generalizar el motor de fórmulas cambie la hoja | Baja / alto | Las pruebas de M1.1 no se tocan y deben pasar; alternativa de evaluador separado (§9.5) |
| R6 | Redondeos de la conversión distintos entre equipos | Baja / medio | `Decimal` exacto, un solo redondeo a 12; pruebas idénticas en Linux y Windows |
| R7 | Tamaño de archivos con adjuntos; respaldo lento | Media / medio | Límites RN‑56; blobs leídos al abrir el adjunto; límite de 2 GB por obra del `.zip` |
| R8 | Abrir adjuntos con riesgo | Baja / alto | Tipos permitidos por firma, sin macros, copia temporal, nunca ejecutar |
| R9 | Rendimiento con 50 000 recursos | Media / alto | Índice en memoria; tablas virtualizadas; medición en CI; FTS5 si hace falta |
| R10 | Dos archivos (obra y biblioteca) | Baja / medio | Transacciones separadas, mensajes claros |
| R11 | Biblioteca movida, borrada o futura | Media / bajo | `file_uid`; solo lectura; la obra no depende de ella |
| R12 | Homologación inconsistente cuando lleguen las matrices | Media / alto | Misma naturaleza y unidad; registro de usos movidos; contrato `UsageSource` probado con fuente simulada |
| R13 | Diseñar de más para M1.3–M1.5 | Media / medio | Solo contrato de usos y tablas por tipo; motores en su etapa |
| R14 | F5 interfiere con la escritura | Baja / medio | Regla de foco y prueba de uso con teclas reales |
| R15 | Una conexión sin `neodapus_norm` registrada | Baja / alto | Todas las conexiones se abren en un solo punto del código; prueba que abre obra y biblioteca y escribe; sin la función, toda escritura del catálogo falla cerrada (§8.4.3) |
| R20 | Un valor NULL que una condición de trigger no detecte | Baja / alto | Columnas de decisión `NOT NULL` con `CHECK`; condiciones con `IS` / `IS NOT`; pruebas con NULL en cada trigger |
| R21 | Una sentencia `REPLACE` u `ON CONFLICT` que sustituya una fila protegida | Baja / alto | Triggers contra colisiones; `recursive_triggers = ON`; prueba sobre el código; pruebas con el pragma activado y desactivado |
| R16 | Momento de la cascada del registro inicial distinto del esperado | Baja / medio | Prueba en M1.2.1; variante B definida (§8.7) |
| R17 | Normalización incompleta para algún alfabeto, o cambio futuro del algoritmo | Baja / medio | Tabla fija e independiente del compilador; `code_norm_version`; ampliarla exige una migración que recalcula y marca heredadas |
| R18 | Orden de fórmulas distinto del que aplica OPUS en la práctica | Media / medio | Se siguen el texto de la pág. 238 y el diagrama de la 237; el ejemplo de §4.3 queda como prueba; si una comparación con OPUS mostrara otro orden, se cambia con una nueva `calc_version` sin tocar el historial, que guarda su fotografía |
| R19 | Modificación externa del esquema (quitar triggers) | Baja / medio | Verificación del esquema al abrir; límite explicado en §8.4.9 |

---

## 14. Decisiones y dictámenes

### 14.1 Las 16 decisiones (estado definitivo)

| # | Decisión | Dictamen de Antonio (21/12/2026) | Dónde se aplicó |
|---|---|---|---|
| DP‑1 | Catálogos globales, por obra o ambos | **Aprobada: modelo híbrido.** La obra conserva sus recursos y precios; biblioteca independiente; copia; sin cambios automáticos; actualizar con comparación, selección y confirmación; la obra funciona sin biblioteca | §1, §4.2, §6.9, RN‑73, §10 M1.2.6 |
| DP‑2 | Forma de la biblioteca | **Aprobada con cambios:** archivo `.neodapuslib`, tipo interno `library` (obra `project`), validación del tipo al abrir, sin hoja ni datos de obra, varias bibliotecas con una activa, sin duplicar la persistencia | §4.2, RN‑69, RN‑70, §8.3, §8.5, §9.3 |
| DP‑3 | Estructura de categorías | **Aprobada: ocho naturalezas** con básicos en auxiliares o compuestos, subcontratos/acarreos/destajos en Trabajos y conceptos de referencia como matrices de la biblioteca; sin categorías nuevas; `ResourceKind` y claves sin cambio | §3.15, §4.1 |
| DP‑4 | Ámbito de la clave única | **Cambiada: única por naturaleza**, normalizada; heredadas abren como advertencia; no se crean nuevas; estrategia dominio + SQLite | RN‑01 a RN‑07, §6.1, §6.4, §6.7, §8.3, §8.4, §8.5, §11.2, T10–T11 |
| DP‑5 | Familias | **Aprobada: compartidas**, dos niveles, filtros por tipo | RN‑29 a RN‑33 |
| DP‑6 | Homologación con unidades distintas | **Aprobada: bloquear en M1.2**; misma naturaleza y unidad; vista previa; conserva historia; reversible; sin conversiones | RN‑50 a RN‑55, §6.7 |
| DP‑7 | Adjuntos | **Aprobada: dentro del archivo**, 25 MB y 300 MB, tamaño real, hash, nombres, temporales seguros, respaldo sin pérdida, copia temporal, nunca ejecutar, controles de tipo de contenido | RN‑56 a RN‑63, §8.3; algoritmo del hash: DP‑17 |
| DP‑8 | `uid` | **Aprobada: UUID v4 como dependencia directa**; id local, `uid` e id de archivo separados | RN‑01, §8.2 |
| DP‑9 | Tecla F5 | **Aprobada: contextual** en vistas de catálogo; global fuera; Ctrl+F global; no intercepta texto, editores ni diálogos | §6.4, §7.6, §10 M1.2.6 |
| DP‑10 | Monedas | **Aprobada con cambios: tres monedas desde M1.2** con `B = C_N/TC_N + C_E/TC_E`; precisión, redondeo, validación, monedas no usadas, persistencia, factores en el historial, cambios posteriores y precios históricos definidos | §3.4, §4.3, RN‑13 a RN‑21, §8.3, §10 M1.2.2; el cambio de la pantalla de M1.1 queda en DP‑18 |
| DP‑11 | Fórmulas de costo | **Cambiada: fórmulas de los recursos en M1.2** (generales por naturaleza y moneda, particulares, índices, validación, evaluación, errores); fuera las de escalatorias, sobrecostos y PU | §3.5, RN‑22 a RN‑28, §8.3, §10 M1.2.2 |
| DP‑12 | IVA en cotizaciones | **Aprobada con cambios: ambas modalidades**, tasa indicada por el usuario, original conservado, comparación sin IVA | RN‑35 a RN‑42, §8.3 |
| DP‑13 | Datos reales | **Aprobada con cambios:** catálogo real sin mínimo, fuera del repositorio, sintéticos para lo que falte, rendimiento aparte con 50 000 | §11.3 |
| DP‑14 | Activo/inactivo | **Aprobada** | §4.5, RN‑45, RN‑49, §6.4 |
| DP‑15 | Recurso con historial, cotizaciones o adjuntos | **Cambiada: se protege la historia**; con información relacionada se desactiva; sin purga en M1.2. Desde la revisión 2.5, del historial protege haber tenido más de un precio (RN‑44) | RN‑43 a RN‑49, §8.7 |
| DP‑16 | Revisión contra el PDF original | **Aprobada y realizada** (revisión visual de Antonio; PDF = impresa + 2) | §0.2, §12 |

### 14.2 Decisiones nuevas (aprobadas)

| # | Decisión | Por qué surge | Opciones | Dictamen de Antonio (21/12/2026) |
|---|---|---|---|---|
| DP‑17 | Algoritmo y biblioteca del hash de adjuntos | DP‑7 exige hash de integridad y ninguna dependencia directa del proyecto calcula uno | a) SHA‑256 con el crate `sha2` (dependencia nueva) · b) CRC32 con `crc32fast` (ya está en `Cargo.lock` como dependencia transitiva; detecta corrupción accidental, no alteración intencional) | **Aprobada: a) SHA‑256 con `sha2`**, dependencia directa nueva que se agrega en M1.2.8; el algoritmo queda guardado en el esquema (`hash_algorithm`) |
| DP‑18 | Reemplazar el campo «Tipo de cambio» de Datos de la obra (M1.0/M1.1) | DP‑10 pide la dirección de OPUS; hoy el campo dice «moneda base por unidad» (la dirección contraria) y no lo usa ningún cálculo | a) Reemplazarlo por la pestaña Monedas con la dirección de OPUS y migrar el valor (1 / valor, con aviso) · b) Conservar el campo viejo y agregar uno nuevo | **Aprobada: a)** pestaña Monedas en la dirección de OPUS; el valor anterior se migra como 1/valor con aviso; ningún importe cambia porque nadie lo usaba |

### 14.3 Recomendaciones que no requieren decisión

- Mantener el nombre de la variante `ResourceKind::Subcontract` (el dictamen
  DP‑3 pide no cambiar identificadores sin necesidad técnica).
- Generar el `uid` en `neodapus-app` para que el dominio sea determinista en
  pruebas.

---

## 15. Criterios generales para aprobar M1.2

M1.2 se aprueba cuando se cumplen **todos**:

1. Las nueve entregas M1.2.1 a M1.2.9 cumplieron sus criterios (§10) y Antonio
   revisó cada una.
2. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y
   `cargo test --workspace` limpios; CI verde en Linux y Windows en el commit de
   cierre.
3. Recorrido automático y prueba de uso del ejecutable en Windows cubren alta,
   edición, estados, eliminación protegida, familias, monedas, fórmulas, F5 con
   sus reglas de foco, biblioteca, cotización con IVA, homologación y su
   reversión, depuración, adjuntos y campos, con código de salida 0.
4. Obras de esquema 1 a 4, incluidas las que traen claves repetidas, abren sin
   pérdida y con el mismo costo directo al centavo; el Mini Súper sigue cuadrando
   con el precio provisional de IL‑01 sin cambiarlo.
5. Ningún flujo ni sentencia SQL directa crea una clave repetida dentro de una
   naturaleza (y la misma clave en naturalezas distintas funciona); ningún flujo
   elimina historial (salvo el de un único precio, con su recurso), cotizaciones
   aplicadas, adjuntos ni registros de homologación al eliminar recursos;
   ninguna operación cambia una versión congelada.
6. El costo base y el final cumplen §4.3 en todos los casos de prueba,
   incluidos los que fallarían si se multiplicara por el tipo de cambio o si se
   aplicara la fórmula antes de convertir; cambiar factores o fórmulas no
   agrega registros ni correcciones al historial.
7. Las cotizaciones con IVA sin tasa nunca producen un precio comparable; las
   comparaciones son sin IVA.
8. Una obra funciona igual sin biblioteca; una biblioteca no se abre como obra
   ni al revés; una biblioteca de 50 000 recursos responde una búsqueda en menos
   de 200 ms en la CI. Desde D‑195 se exige con 3 570, 10 712 y 50 000 resultados,
   ordenados por cualquier columna, en Linux y en Windows [P].
9. «Matrices donde se usa» cumple su contrato con la fuente simulada y queda
   registrada como dependencia de M1.3; no se declara integrada con matrices.
10. Toda operación de §9.2 se deshace y rehace, con las reglas de §9.2
    después de guardar (y la única excepción de RN‑05); el guardado conserva
    ids, `uid` y referencias, y un fallo o un corte durante el guardado no
    corrompe el archivo.
11. Aceptación con el catálogo real de JADA (§11.3), con los datos fuera del
    repositorio público.
12. Documentación al día: `ENTREGA_M1.2.md`, `UI_UX_M1.md` §7, `ARCHITECTURE.md`
    §7 (esquema 5 y biblioteca; hoy obra 9 y biblioteca 4), `ROADMAP_M1.md` y bitácora con una entrada por
    cada decisión de §14.
13. Antonio aprueba por escrito el cierre.

---

## Anexo A. Estado actual del código que toca M1.2 (`main` en `e4d6443`)

| Pieza | Estado | Qué hace falta en M1.2 |
|---|---|---|
| `domain/resource.rs` | `ResourceKind` (8 tipos, claves `material`…`trabajo`; la variante `Subcontract` se muestra como «Trabajos»); `Resource` con id, tipo, clave, descripción, unidad, familia (texto), costo, fecha; ids validados, costo no negativo, ≤12 decimales; sin unicidad de clave | Ampliar ficha, subtipos, estados, monedas, fórmulas, unicidad por naturaleza |
| `domain/project.rs` | `currency` (base), `secondary_currency` opcional, `exchange_rate` «moneda base por unidad», validado > 0, sin uso en cálculos | Tres monedas con la dirección de OPUS (DP‑18) |
| Esquema SQLite | Versión 4; `resource` desde la migración 1 con índice no único `(kind, code)`; `app_meta.format = 'neodapus'`; `application_id` propio; `PRAGMA foreign_keys = ON` al abrir; ninguna función SQL propia ni triggers | Migración 5 con triggers, índices y llaves foráneas del catálogo; función `neodapus_norm` en cada conexión; esquema de biblioteca |
| `store/incremental.rs` | Recursos cambiados: borra e inserta uno por uno | Guardado en sitio con claves temporales (§8.4.6) y tablas nuevas |
| `calc/formula.rs` | Parser a árbol, evaluación decimal comprobada, referencias `cantidad`, `pu`, `importe`, `[campo]`, funciones `redondear`, `abs`, `min`, `max` | Vocabulario por uso |
| `desktop/views/catalog.rs` | Consulta con filtro, orden, selección; aviso de M1.2 | Vistas completas |
| `app/views.rs` | Vistas de M1.2 registradas: Todos, ocho catálogos, Familias | Fórmulas de costo, Proveedores, Cotizaciones, Biblioteca |
| Tecla F5 | Hoy enfoca la búsqueda global en todas partes | Contextual (DP‑9) |
| Campos personalizados (M1.1) | Solo de la hoja | Campos del catálogo |
| Versiones (M1.1) | Copia del árbol con PU; sin recursos | Sin cambio; dependencia de M1.3 |
| `Cargo.lock` | `uuid` 1.29.3 y `crc32fast` 1.5.6 como transitivas; sin `sha2` | `uuid` directa (DP‑8); `sha2` directa (DP‑17) |

## Anexo B. Campos de la ficha por tipo

| Campo | Todos | MAT | MO | HER | EQ | AUX | MTZ | FLE | TRA | Manual (impresa) | Obligatorio |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Clave (única por naturaleza) | ✓ | | | | | | | | | 71 | Sí |
| Clave de usuario | ✓ | | | | | | | | | 71 | No |
| Descripción | ✓ | | | | | | | | | 71 | Sí |
| Unidad (o porcentual) | ✓ | | | | | | | | | 71, 95 | Sí |
| Familia / subfamilia | ✓ | | | | | | | | | 71, 116 | No |
| Compuesto | | ✓ | ✓ | nunca [P] | ✓ [R] | ✓ | siempre | ✓ | ✓ | 71, 73, 75, 77, 79, 82, 83, 85 | — |
| Costo en moneda nacional `C_N` | ✓ | | | sin efecto si es % | | | | | | 71 | `C_N`, `C_E` o los dos en simples no porcentuales [P, D‑082]; no en costo horario |
| Costo en moneda extranjera `C_E` | ✓ | | | | | | | | | 71 | Igual que el renglón anterior (solo si hay extranjera) |
| Costo base (calculado) | ✓ | | | | | | | | | 71 | — |
| Costo final (calculado) | ✓ | | | | | | | | | 72, 238–239 | — |
| Fecha del recurso (RN‑17a) | ✓ | | | | | | | | | 71 | No |
| Fecha del precio | ✓ | | | | | | | | | — [P, RN‑17] | Sí con costo |
| Fórmula particular nacional / extranjera | ✓ | | | | | | | | | 72, 239 | No |
| Índices 1–3 / 4–6 | ✓ | | | | | | | | | 72, 238–239 | No |
| Proveedor por omisión | | ✓ | | | ✓ | | | | ✓ [P] | 72, 128; en Trabajos el manual no lo tiene | No |
| Peso (kg/unidad) | ✓ | | no aplica; se atiende en M1.3 (H‑13) | | | | | igual que MO | | 72, 74, 84 | No |
| Índice INEGI | ✓ | | | | | | | | | 72 | No |
| Especificaciones (comentarios) | ✓ | | | | | | | | | 72 | No |
| Estado (activo/inactivo/homologado) | ✓ | | | | | | | | | — | — |
| Tipo de material | | consumo / permanente | | | | | | | | 72 | No |
| Marca, país, origen | | ✓ | | | ✓ | | | | | 72, 78 | No |
| Salario base (= `C_N`) | | | ✓ | | | | | | | 73–74 | Sí |
| FSR, salario real y demás | | | M1.4 | | | | | | | 73–74, 87–94 | — |
| Clase de riesgo IMSS | | | ✓ | | | | | | | — (la usa M1.4) | No |
| Tipo de factor | | | | estándar / de mano / seguridad | | | | | | 76 | No |
| Tipo de equipo | | | | | costo horario / renta | | | | | 77 | Sí [P] |
| Propiedad | | | | | propio / rentado / rentado a compra | | | | | 78 | No |
| Propietario (proveedor del equipo) | | | | | ✓ | | | | | 78 | No |
| Modelo, placas, serie, capacidad, vida útil, uso | | | | | ✓ | | | | | 78 | No |
| Análisis de costo horario | | | | | M1.5 | | | | | 96–115 | — |
| Tipo de trabajo | | | | | | | | | subcontrato / acarreo / destajo | 85, 86 | Sí [P] |
| Alcance | | | | | | | | | ✓ [P] | — | No |
| Composición | | | | | | M1.3 | M1.3 | M1.3 | M1.3 | 62 | — |

**Año y Ubicación actual del equipo no están en la ficha (D‑083).** En el manual solo
aparecen como etiquetas en la figura de la pág. 78, sin texto que diga para qué sirven.
**Decisión de Antonio (D‑094):** Año se pospone para M1.5, con el costo horario; Ubicación
actual queda fuera del alcance de NEODAPUS. Ninguno se agrega en M1.2.

Diferencias con la tabla que se propuso en `UI_UX_M1.md` §7.1 (M1.0, sin
manual): «desperdicio usual» del material no está en la ficha de OPUS (va en la
matriz, M1.3); «origen/destino, capacidad y distancia» de fletes no está en la
ficha [D p. 83–84] y queda para campos personalizados. Ese documento se
actualiza en M1.2.9.

## Anexo C. Contradicciones encontradas en las revisiones y cómo se resolvieron

| # | Contradicción o error | Resolución |
|---|---|---|
| C1 | Clave única en toda la obra (RN‑03 anterior), con ejemplos y pruebas que la suponían | Única por naturaleza en reglas, flujo de alta, F5, homologación, esquema, índices, migración, pruebas y matriz (DP‑4) |
| C2 | Sin índice único en la base «porque las obras viejas pueden tener repetidos»: la base no protegía nada | Índice único parcial con marca de repetición heredada y doble pasada en el guardado (revisión 2; completado en la 2.2 por C18 y C20) |
| C3 | Costo base = principal + secundaria × tipo de cambio | `B = C_N/TC_N + C_E/TC_E` con la dirección de OPUS [D p. 48] (DP‑10) |
| C4 | Fórmulas de costo fuera de M1.2 e índices 1–6 sustituidos por campos personalizados | Fórmulas e índices en M1.2 (DP‑11). La revisión 1 decía que los índices 4–6 «devuelven la cantidad»; las págs. 72, 238 y 239 los asignan a la moneda extranjera (véanse C24 y C34) |
| C5 | Cotizaciones solo sin IVA | Ambas modalidades con tasa indicada (DP‑12) |
| C6 | Eliminar un recurso borraba su historial, cotizaciones y adjuntos; existía una depuración del historial y de los homologados | Se desactiva si tiene información relacionada; sin purga en M1.2 (DP‑15) |
| C7 | Si cualquier registro de historial impidiera eliminar, ningún recurso con precio se podría eliminar (todos tienen registro inicial) | El registro inicial no cuenta como información relacionada (RN‑44) |
| C8 | «Matrices donde se usa» descrito como funcionalidad de M1.2 | Contrato y fuente simulada en M1.2; datos reales en M1.3 (§6.8, §9.4) |
| C9 | Biblioteca como archivo `.neodapus` marcado, extensión por decidir | `.neodapuslib`, `file_kind = library`, `application_id` propio, sin tablas de obra (DP‑2) |
| C10 | F5 «vuelve al texto» dentro del buscador y contextos en diálogos (campo proveedor) | F5 solo en vistas de catálogo con foco en la tabla; nunca en texto ni diálogos; botones en los demás contextos (DP‑9) |
| C11 | Datos reales de 300 a 2 000 recursos | Sin mínimo; sintéticos para lo que falte; rendimiento aparte (DP‑13) |
| C12 | §0.2 decía que el PDF no estaba disponible y que había pantallas sin revisar | Revisión visual realizada por Antonio; aquí se distingue lo que se consultó directamente (DP‑16) |
| C13 | Renombrar `Subcontract` a `Work` | No se renombra (DP‑3) |
| C14 | Ocho entregas con la biblioteca y F5 juntas y sin lugar para monedas y fórmulas | Nueve entregas secuenciales sin dependencias circulares (§10) |
| C15 | Campos personalizados calculados podían usar el costo final y las fórmulas de costo podrían leerlos | Los calculados del catálogo no entran a las fórmulas de costo (RN‑65), así no hay ciclos |
| C16 | La revisión 1 mostraba en un ejemplo de pantalla nombres de obras reales | Se usan nombres genéricos (ya corregido al subir la revisión 1) |
| C17 | Las FK se citaban como protección contra borrar un recurso con historial, pero el registro inicial también es historial | La regla RN‑45 vive en el dominio; las FK protegen renglones de cotización y homologaciones, y el borrado permitido de un recurso incluye su registro inicial (completado en la 2.2 por C22) |

Revisión 2.2 (auditoría técnica de Antonio):

| # | Contradicción o error | Resolución |
|---|---|---|
| C18 | El índice parcial dependía de que `legacy_dup` y `code_norm` fueran honestos: un `INSERT` con `legacy_dup = 1` o una `code_norm` falsa lo eludían, contra el criterio de M1.2.1 de rechazar un duplicado por SQL directo; además, al abrir se «corregían» marcas incoherentes | Función `neodapus_norm` en cada conexión, triggers que validan `code_norm`, prohíben poner la marca, exigen ancla y la promueven; marcas solo desde la migración; un archivo incoherente se rechaza (§8.4, RN‑04, RN‑05). Quedó abierto por el caso NULL y se completó en la 2.3 (C26) |
| C19 | §3.5 y §4.3 aplicaban la fórmula antes de convertir (`F = f_N(C_N)/TC_N + …`), al revés de la pág. 238 | Convertir, aplicar y sumar (RN‑15); análisis por capas del manual (§3.5); ejemplo con los dos órdenes (§4.3); `costo_nacional` para la lectura literal de la fórmula extranjera (RN‑23) |
| C20 | El guardado en dos pasadas borraba y reinsertaba recursos: con llaves foráneas falla o se lleva datos dependientes, y cambiar ids rompe referencias | Guardado en sitio con claves temporales (§8.4.6) |
| C21 | RN‑16 decía que cambiar un factor recalcula los costos y no reescribe el historial, y RN‑19 exigía que el último registro coincidiera con la ficha sin decir qué se compara: tras cambiar un factor o una fórmula aparecerían correcciones falsas | Datos capturados contra derivados (RN‑16); fotografía de parámetros y resultados en cada registro (RN‑18); invariante solo sobre lo capturado (RN‑19) |
| C22 | Un recurso que estuvo en una homologación revertida no contaba como información relacionada, aunque su registro lo referencia; no se decía qué borra una cascada | RN‑44 y RN‑45 cuentan cualquier registro de homologación; CASCADE solo en datos dependientes y en el registro inicial con guardia; RESTRICT y triggers en lo histórico; orden de la eliminación (§8.7) |
| C23 | RN‑20 quitaba el registro al deshacer un cambio de precio también después de guardar, lo que choca con un historial que SQLite protege | Antes de guardar se quita; después se agrega un registro `deshacer` (RN‑20); reglas de deshacer después de guardar en §9.2 |
| C24 | C4 de la revisión 2.1 afirmaba que leer «cantidad» en los índices 4–6 era un error, pero el texto de la pág. 72 está cortado y sí menciona fórmulas que dan la cantidad en los desgloses | Se presenta como ambigüedad: en M1.2 son variables de la fórmula extranjera (§3.5 c, T17). Superada por C30 |
| C25 | El título de §2.3 decía «una excepción por decidir» cuando DP‑9 y DP‑18 ya estaban aprobadas | Título y texto corregidos; no queda ninguna mención de decisiones pendientes |

Revisión 2.3 (segunda auditoría de Antonio) y 2.4:

| # | Contradicción o error | Resolución |
|---|---|---|
| C26 | `legacy_dup` admitía NULL: `NULL NOT IN (0, 1)` da NULL y no dispara el `RAISE`, y el índice parcial (`WHERE legacy_dup = 0`) deja fuera la fila, así que un ancla podía salir del índice y permitir otro duplicado | `legacy_dup INTEGER NOT NULL DEFAULT 0 CHECK (…)` en obra y biblioteca; `IS NULL` en el trigger; las demás columnas que deciden triggers también `NOT NULL` (§8.3, §8.4.4) |
| C27 | §8.4.3 afirmaba que fuera de NEODAPUS no se podía borrar en `resource`, pero `resource_protect_delete` no usaba la función y la promoción solo la usaba si había heredados | `resource_protect_delete` llama siempre a `neodapus_norm`; guardias de conexión en las demás tablas del catálogo (§8.4.3, §8.4.5) |
| C28 | `attachment.owner_id` sin llave foránea: RN‑34 permitía eliminar un proveedor con adjuntos y RN‑42 eliminaba una cotización «con sus adjuntos» sin orden ni garantía en SQLite | Una llave foránea RESTRICT por dueño con `CHECK` de un solo dueño; proveedor con adjuntos se desactiva; cotización: adjuntos, renglones y cotización en ese orden y en una transacción; los bytes solo caen con su adjunto (RN‑34, RN‑42, RN‑56, RN‑62, §8.7) |
| C29 | §8.4.3 dejaba `recursive_triggers` desactivado y nada impedía `INSERT OR REPLACE` / `UPDATE OR REPLACE`: SQLite borra la fila que choca sin disparar los triggers de borrado, y así se podía sustituir historial, homologaciones, bytes de adjuntos o recursos desde una conexión de NEODAPUS | Triggers contra colisiones en las once tablas protegidas, `recursive_triggers = ON` en cada conexión, prohibición de `REPLACE` y `ON CONFLICT` en esas tablas comprobada por una prueba, y pruebas de conflicto con el pragma activado y desactivado (§8.4.3, §8.4.5, §8.4.6) |

Revisión 2.6 (comparación de las citas con el PDF original). C30 a C32 son de la bitácora
(D‑058, D‑060 y D‑062) y no están aquí:

| # | Contradicción o error | Resolución |
|---|---|---|
| C34 | C24 daba por ambigua la pág. 72 porque se leyó el texto extraído, que mezcla dos columnas: la frase sobre la «cantidad» no habla de los índices sino de «Edición de cantidad en base a expresión» | La página se lee completa en el PDF. Los índices 4 a 6 son de la fórmula extranjera y nada más; se retira la ambigüedad (§3.3, §3.5, T17) |
| C35 | §3.5 decía que las pantallas no muestran el orden del cálculo | El diagrama de la pág. 237 sí lo muestra y coincide con RN‑15 |
| C36 | «Nunca [D p. 75]» para la herramienta compuesta, subtipo obligatorio como [D] y proveedor en Trabajos con cita del manual | Son reglas de NEODAPUS [P]; el manual dice «(Sin efecto)» (pág. 75), no dice que el subtipo sea obligatorio y no pone proveedor en Trabajos (págs. 85 y 86) |
| C37 | Citas que apuntaban a otra página: alta por clave (54 por 55), parámetros y resultados de F5 (64 por 65), decimales (44 por 45), definiciones de costos y fórmulas (238 por 239), costo final (71 por 72), nombre de las monedas (240 por 241) | Corregidas en todo el documento |

Revisión 2.11 (auditoría final de M1.2.3):

| # | Contradicción o error | Resolución |
|---|---|---|
| C38 | T10 decía que el manual «no dice que sea única» la clave | La pág. 253, sobre copiar un recurso, sí lo dice. Se agrega a T10 y a RN‑03; la regla ya era esa |
