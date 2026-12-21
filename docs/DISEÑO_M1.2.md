# NEODAPUS · Diseño de M1.2: Catálogos de recursos

> Documento de análisis funcional y especificación técnica. **No es una entrega
> de código.** Al escribirlo no se modificó código, esquema, migraciones,
> pruebas, dependencias ni datos. M1.2 no ha empezado: este documento se
> revisa y aprueba antes de programar M1.2.1.
>
> Revisión 2.1 · 21/12/2026 · Base del repositorio: `main` en `e4d6443` (revisión 1
> de este documento) sobre el cierre de M1.1 (`e7ff9b7`, bitácora D-050) ·
> Esquema de obra vigente: versión 4.

## Registro de revisiones

| Revisión | Fecha | Cambio |
|---|---|---|
| 1 | 21/12/2026 | Primera versión: análisis del manual, propuesta y 16 decisiones pendientes |
| 2 | 21/12/2026 | Se aplican los dictámenes de Antonio a las 16 decisiones (§14) y la corrección sobre «Matrices donde se usa»; se sincroniza todo el documento: clave única por naturaleza, biblioteca `.neodapuslib`, tres monedas con el tipo de cambio en la dirección de OPUS, fórmulas de costo de los recursos en M1.2, IVA en cotizaciones, eliminación que protege la información histórica, consulta de utilización con fuente simulada, entregas reorganizadas en nueve |
| 2.1 | 21/12/2026 | Antonio aprueba DP‑17 (SHA‑256 con `sha2`) y DP‑18 (pestaña Monedas); se anotan como aprobadas. No queda ninguna decisión de diseño pendiente |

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
Anexo C. Contradicciones encontradas en la revisión 1 y cómo se resolvieron

---

## 0. Fuentes y cómo se citan

### 0.1 Fuentes

| Fuente | Archivo en el canal | Qué es |
|---|---|---|
| Manual OPUS Presupuesto programable (2016), «M1» | `uploads/hearth/0ab51e00-e375-48b4-b088-371462abd506` (612 516 bytes); Antonio lo reenvió el 21/12/2026 como `M1.pdf.txt`, idéntico | Texto extraído del PDF |
| Manual OPUS M1, PDF original | No está en el entorno donde se escribió este documento | Revisado visualmente por Antonio el 21/12/2026 (ver 0.2) |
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
- **Lo que consultó directamente quien escribe este documento:** el texto
  extraído completo y el folleto de OPUS 27. El PDF original no estuvo en este
  entorno, así que aquí no se afirma haber visto ninguna pantalla. Donde una
  afirmación depende de una pantalla, se cita como «texto de la imagen» (los
  rótulos que el extractor dejó como texto) o como dictamen de la revisión
  visual.
- **Numeración.** Las citas usan la **página impresa** del manual (el número
  del encabezado «Manual OPUS Presupuesto programable N»). Según la revisión
  visual, en las páginas inspeccionadas **la página física del PDF es la
  impresa + 2** por las páginas preliminares. Aquí no se pudo comprobar contra
  el PDF; el texto extraído es compatible con ese desfase. La matriz de
  trazabilidad (§12) da ambos números: `60 (62)`.
- **Precisión de las citas propias.** Del capítulo 3.6 en adelante, las páginas
  impares no tienen número visible en el texto extraído; se ubicaron por el
  índice del manual (págs. 2–8) y por las pares vecinas. Las que no cubrió la
  revisión visual pueden variar ±1 página.
- El texto extraído viene cortado en columnas verticales; cada frase se
  reconstruyó uniendo las franjas. Una frase incompleta no se usa como
  evidencia.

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
obras [D p. 62–64]. La reutilización entre obras se hace con un catálogo de
referencia, que es una obra designada [D p. 54, 146–147]. El costo de un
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
   heredadas abren como advertencia y no se pueden crear nuevas (dominio +
   índice único parcial en SQLite).
4. **Tres monedas** desde M1.2: obra, nacional y extranjera, con
   `Costo base = Costo nacional / TC_N + Costo extranjero / TC_E`, donde cada
   TC son unidades de esa moneda por una unidad de la moneda de la obra.
5. **Fórmulas de costo de los recursos** en M1.2: generales por naturaleza y
   moneda, particulares por recurso, índices 1–3 y 4–6, motor seguro.
6. **Cotizaciones con o sin IVA**, con la tasa capturada (nunca supuesta) y
   comparación sobre una base sin IVA.
7. **La eliminación protege la historia**: un recurso con historial,
   cotizaciones o adjuntos se desactiva; con usos se bloquea; homologado se
   conserva. No hay purga general en M1.2.
8. **«Matrices donde se usa»**: M1.2 deja el contrato, el panel y la
   navegación con una fuente de usos simulada; los usos reales llegan con
   M1.3.

**Entregas.** Nueve entregas pequeñas y secuenciales (§10): se agregó una
para monedas y fórmulas, y la integración final pasó a M1.2.9.

**Decisiones nuevas, ya aprobadas** (§14.2): al aplicar los dictámenes salieron
dos puntos más, que Antonio aprobó el 21/12/2026: SHA‑256 con el crate `sha2`
para el hash de los adjuntos (DP‑17) y el reemplazo del campo «Tipo de cambio»
de Datos de la obra de M1.0/M1.1 por la configuración de tres monedas (DP‑18).
No queda ninguna decisión de diseño pendiente.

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
| F5 desde la hoja de presupuesto y desde el desglose | Necesita matrices | M1.3 |
| FASAR, salario real, factor de salario gravable, cuadrillas | Motor de mano de obra | M1.4 |
| Análisis de costo horario, reserva y espera | Motor de maquinaria | M1.5 |
| Fórmulas que dependen de escalatorias, sobrecostos o del cálculo del PU (pie de precios, variables de sobrecosto [D p. 49]) | Sistemas de etapas posteriores | M1.6, M1.9, M2 |
| Presupuesto completo en dos monedas: pie de precios en dos partes, importes y reportes en ambas [D p. 49, 237–240] | Ya asignado en el roadmap | M1.9 |
| Actualizar precios en masa por porcentaje o desde otra obra [D p. 241–243] | Ya asignado en el roadmap; M1.2 deja historial y comparación | M1.9 |
| Importar y exportar con Excel por archivo (Liga Office) | Crate `neodapus-io` | M1.9 |
| Conversión entre unidades (para homologar unidades distintas) | Requiere un sistema de unidades y equivalencias [A DP‑6] | Futura, sin fecha |
| Purga irreversible de historial, cotizaciones o adjuntos | Protección de la historia [A DP‑15] | Fuera de M1.2; operación administrativa futura |
| Catálogo en línea del fabricante (ECOSTOS [D p. 64]) | NEODAPUS es local | Fuera de alcance |
| Compras: requisiciones, órdenes, comparativos de compra | En OPUS 27 es el Módulo 3 [D folleto p. 23–28] | M3 |

### 2.3 Lo que M1.2 no puede cambiar, y una excepción por decidir

- El funcionamiento aprobado de M1.1 (hoja, versiones, campos de la hoja,
  respaldos, búsqueda global).
- Las obras de esquema 1 a 4 abren sin pérdida y con el mismo costo directo.
- El precio provisional de la luminaria IL‑01 y los datos de aceptación del
  Mini Súper.
- **Dos cambios a comportamientos existentes que salen de los dictámenes:**
  F5 en las vistas de catálogo (aprobado, DP‑9) y el reemplazo del campo
  «Tipo de cambio» de Datos de la obra por la configuración de tres monedas,
  que invierte el sentido del factor (DP‑18, aprobado). Ninguno
  cambia importes: hoy ningún cálculo usa el tipo de cambio.

---

## 3. Análisis del manual con referencias de páginas

Páginas impresas del manual de OPUS 2016 salvo que diga «folleto». Para la
página del PDF, sumar 2 (§0.2).

### 3.1 Dónde viven los recursos

- [D p. 60] Los recursos se almacenan en sus catálogos según su naturaleza al
  crearse durante la presupuestación, y se dan de alta de cuatro formas:
  copiándolos de otra obra con F5, creándolos en el desglose de matrices,
  creándolos en los catálogos, o desde el portapapeles o la liga con Office.
- [D p. 54] Al capturar la clave de un recurso en el desglose, OPUS la busca en
  la obra; si no está, en el catálogo de referencia; si no está en ninguno,
  abre el alta. Si está en el de referencia, lo copia a la obra.
- [D p. 54] Cada recurso nuevo se crea en la obra y también en el catálogo de
  referencia, si así se configuró.
- [D p. 146–147] El catálogo de referencia reúne materiales, mano de obra,
  equipo, herramienta, auxiliares y matrices; se designa en la configuración
  general del sistema y se puede cambiar. Al pegar o teclear una clave de
  concepto que existe en él, OPUS inserta el concepto con su análisis. Hay una
  opción para agregar ahí los insumos nuevos. El usuario debe mantener sus
  precios al día porque de ahí se copian.
- [R] En OPUS el catálogo es de la obra; la reutilización entre obras es por
  copia, y lo copiado es un recurso propio de la obra.
- [D p. 64] La ventana F5 elige en qué catálogos buscar: las obras abiertas
  alguna vez y un catálogo en línea; los resultados traen la columna
  «Proyecto».
- [D folleto p. 20] En OPUS 27, el catálogo de contratistas se actualiza «en
  doble vía» entre la obra y el catálogo general, y antes de aceptar se
  muestran los registros modificados.

### 3.2 Naturalezas (tipos) de recurso

- [D p. 56] Simple (su costo se define directamente) o compuesto (su costo es
  la suma de los importes de otros).
- [D p. 57–58] Ocho naturalezas: material, mano de obra, herramienta, equipo,
  matriz, auxiliar, flete y trabajo. [D p. 58, texto de la imagen] El esquema
  del capítulo lista las mismas ocho.
- [D p. 30] El explorador de vistas muestra bajo Insumos: Todos y los ocho
  catálogos.
- [D p. 71, 73, 79, 83, 85] Materiales, mano de obra, auxiliares, fletes y
  trabajos tienen la casilla «insumo compuesto». [D p. 75] En herramienta no
  tiene efecto. [D p. 82] Las matrices siempre son compuestas.
- [D p. 77] El equipo es costo horario («H»), costo renta o compuesto. [D p.
  78] El de renta solo pide su costo por hora. [D p. 96] El costo horario lleva
  cargos fijos, consumos y operación (M1.5).
- [D p. 86] Tipo de trabajo: subcontrato (incluye todos los recursos), acarreo
  o destajo (solo la ejecución).
- [D p. 72] Tipo de material: de consumo (auxiliar, como cimbras) o de
  instalación permanente.
- [D p. 76] Tipo de factor de la herramienta: herramienta de mano o equipo de
  seguridad, como porcentaje de la mano de obra de la matriz.
- [D p. 95] Recursos tipo porcentaje: su costo es la suma de otros de la
  matriz; la unidad lo indica: `(%)mo`, `(%)m`, `(%)e`, `(%)he`; la cantidad es
  la fracción (0.03 = 3 %). [D p. 75] La herramienta suele llevar `(%)mo`.
- [D p. 10] La versión 2016 marca con «H» el equipo costo horario y admite en
  «otros consumos» del equipo un tipo «contrato». [R] No tiene catálogo propio.
- [R] «Básico» no es un tipo en el manual; en el oficio es un compuesto
  intermedio (mortero, concreto, cuadrilla), que OPUS resuelve con auxiliares o
  con la casilla «compuesto» [D p. 94: las categorías compuestas de mano de
  obra, como cuadrillas, suman sus componentes].

### 3.3 Ficha del recurso

Común a todos los tipos [D p. 71–86, mismas definiciones en cada catálogo]:

- Clave, tipo (solo se muestra, no se captura), insumo compuesto, unidad, fecha
  (de creación o actualización), clave de usuario (clave alterna para
  estandarizar entre proyectos), familia, subfamilia, descripción.
- **Costos** [D p. 71]: costo unitario en moneda nacional (M.N.), costo
  unitario en moneda extranjera (M.E.), **costo base** (suma de ambos
  convertida a la moneda de la obra) y **costo final** (costo total en moneda de
  la obra aplicando las fórmulas, si las hay).
- **Datos adicionales** [D p. 72]: peso (kg por unidad, para el peso total en
  la explosión), índice INEGI (clasificación oficial, para escalatorias),
  comentarios (características o especificaciones).
- **Fórmulas** [D p. 72 y repetido en cada catálogo]: fórmula de naturaleza en
  M.N. y en M.E. (definida en la configuración general del proyecto para todos
  los recursos de ese tipo) y fórmula del recurso en M.N. y en M.E. (si se
  define, invalida la general).
- **Índices** [D p. 72]: índices 1 a 3, numéricos, para las fórmulas en moneda
  nacional; índices 4 a 6, numéricos, para las fórmulas en moneda extranjera.
- [D p. 72] Hay edición de cantidad por expresión (para números generadores en
  el desglose; M1.3).

Particulares [D]: materiales (p. 71–72): proveedor, marca, país, origen
nacional o extranjero, tipo de material. Mano de obra (p. 73–74): unidad
normalmente jornada; salario nominal en M.N. y M.E.; casilla del FASAR; salario
real y final; [D p. 10] factor de demanda, salario tabulado y factor de salario
gravable. Herramienta (p. 75–76): unidad normalmente `(%)mo`; costos «sin
efecto»; tipo de factor. Equipo (p. 77–78): tipo; unidad normalmente hora;
propiedad (propio, rentado, rentado a compra), procedencia, marca, modelo,
placas, número de serie, país, uso actual, capacidad, vida útil, propietario;
[D p. 10] campos definidos por el usuario. Auxiliares, matrices y fletes (p.
79–84): solo los comunes. Trabajos (p. 85–86): tipo de trabajo.

### 3.4 Monedas y tipo de cambio

- [D p. 46] Los recursos pueden tener su costo en dos monedas distintas, o en
  una sola; las partes en cada moneda se convierten siempre a una tercera, la
  **moneda de la obra**. En todo OPUS se pueden mostrar los costos en las tres
  monedas: nacional, extranjera y de la obra.
- [D p. 47] Cada moneda tiene nombre, símbolo, abreviatura y fracción
  monetaria (para los importes en letra). Por omisión la moneda de la obra es
  igual a la nacional; la nacional tiene un factor de conversión a la moneda de
  la obra; la extranjera también, y por omisión aparece «dólares».
- [D p. 48] **El tipo de cambio se captura al revés de lo habitual**: no los
  pesos que equivalen a un dólar, sino los dólares que equivalen a un peso. [R]
  Es decir, cada factor son unidades de esa moneda por una unidad de la moneda
  de la obra; para convertir a la moneda de la obra se **divide** entre el
  factor.
- [D p. 48] El pie de precios se aplica en una sola moneda (la de la obra) o en
  dos (nacional y extranjera); esto último es del presupuesto en dos monedas
  (M1.9).
- [D p. 237–238] En la configuración del proyecto, las monedas nacional y
  extranjera llevan su tipo de cambio respecto a la moneda de la obra. Las
  partes del costo de un recurso en cada moneda se convierten a la moneda de la
  obra; a cada parte se le aplica una fórmula, y sumadas dan el costo final.
- [D p. 240] La moneda de la obra se puede nombrar y presentar; el presupuesto
  se puede ver en moneda de la obra o en sus partes nacional y extranjera.

### 3.5 Fórmulas de costo de los recursos

- [D p. 238] Hay un par de fórmulas generales por naturaleza (materiales, mano
  de obra, equipo, etc.): una para la parte en moneda nacional y otra para la
  extranjera. Se definen en la configuración de fórmulas del proyecto.
- [D p. 238] La fórmula de moneda nacional puede usar el costo en moneda
  nacional y tres índices para esa moneda; la de moneda extranjera, el costo en
  moneda extranjera y tres índices para ella. Los índices son tres variables que
  se capturan en cada recurso, en su pestaña de datos adicionales.
- [D p. 238–239, texto de la imagen] Junto a cada fórmula hay un botón para
  editarla con un generador de expresiones; cada fórmula general puede
  sustituirse por una particular del recurso.
- [D p. 72 y en cada catálogo] Si el recurso define su fórmula, invalida la
  general.
- [R] Orden de aplicación: cada fórmula recibe el costo en su propia moneda
  (es la variable que el manual dice que puede usar), así que la fórmula se
  aplica antes de convertir y el resultado se convierte a la moneda de la obra.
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
- [D p. 63–64] Parámetros: palabras; campo (descripción por omisión, clave, o
  clave y descripción); al inicio o en cualquier lugar; todas las palabras o al
  menos una; catálogos a consultar.
- [D p. 64] Resultados ordenables y filtrables, columna «Proyecto», selección
  múltiple, doble clic o arrastrar.
- [D p. 64] Desde la hoja: agregar, reemplazar matriz, o reemplazar matriz,
  descripción y unidad. Desde F5 se puede desglosar una matriz y pasar
  componentes al desglose actual [D p. 10]. (M1.3.)
- [D p. 66] Búsqueda directa en la vista por columna, al inicio o dentro.
- [D p. 66–70] Agrupar arrastrando encabezados, ordenar por varias columnas
  (Mayús+clic), filtros automáticos y editor de filtros con operadores
  combinados con Y / O.

### 3.8 Familias y subfamilias

- [D p. 116] Catálogo de familias especial, abierto desde su ventana: agregar
  familia, eliminar familia con sus subfamilias, agregar y eliminar subfamilia;
  lista de familias y de subfamilias de la seleccionada.
- [D p. 116] Columnas Familia y Subfamilia en todas las vistas; se recomienda
  asignarlas al dar de alta.
- [D p. 119] Cambiar familia/subfamilia de uno o varios recursos.
- [R] Dos niveles fijos; un solo catálogo de familias para todos los tipos.
- [R] El manual no dice qué pasa con los recursos de una familia eliminada.

### 3.9 Depurar, homologar, insertar componente

- [D p. 117] Depurar: elimina los recursos que no intervienen en la hoja de
  presupuesto; se aplica a todos los catálogos.
- [D p. 117–118] Homologar claves: elegir entre recursos semejantes el que se
  conserva, que sustituye a los demás donde aparezcan; el manual advierte que
  unidades distintas dan cálculos erróneos de rendimientos y cantidades y
  sugiere considerar las fechas para elegir.
- [D p. 118–119] Insertar componente en las matrices de los tipos elegidos
  (M1.3).

### 3.10 Matrices donde se usa

- [D p. 120] Debajo del recurso, la lista de matrices que lo contienen: clave,
  descripción y unidad de la matriz, cantidad, rendimiento y total; se puede
  seguir hacia arriba y navegar. [D p. 10] Desde 2016 se editan cantidad,
  rendimiento y total en esa vista.

### 3.11 Adjuntar archivo

- [D p. 121] Documentos de cualquier formato (planos, fotos,
  especificaciones); se eligen con el explorador; la columna «Documentos
  adjuntos» los lista y Abrir los abre con su aplicación. [R] El manual no dice
  si copia el archivo o guarda la ruta.

### 3.12 Campos personalizados y columnas calculadas

- [D p. 35–38] Columnas calculadas con fórmula y campos personalizados con
  nombre, descripción, comentario, tipo (texto, booleano, entero, entero
  largo, decimal, doble, fecha y hora), longitud y formato.
- [D p. 10] El catálogo de equipo admite campos definidos por el usuario.
- [D folleto p. 13] OPUS 27 importa campos personalizados desde otra obra.

### 3.13 Precios, fechas, proveedores y cotizaciones

- [D p. 71] Una fecha por recurso y [D p. 72, 78] un proveedor en texto.
- [D p. 242] Actualizar precios por familia, selección o todos; por
  porcentaje en M.N. y M.E.; o copiando de otra obra. Actualizar fechas [R:
  la del compuesto sigue a la del simple si es anterior].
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
| 3 | Herramientas | `herramienta` | Herramienta de mano · Equipo de seguridad [D p. 76] (opcional) | Nunca [D p. 75] |
| 4 | Equipo | `equipo` | Costo horario · Renta [D p. 77] (obligatorio) | Casilla [D p. 77] |
| 5 | Auxiliares | `auxiliar` | — (aquí van los básicos) | Casilla |
| 6 | Matrices | `matriz` | — | Siempre [D p. 82] |
| 7 | Fletes | `flete` | — | Casilla [D p. 83] |
| 8 | Trabajos | `trabajo` | Subcontrato · Acarreo · Destajo [D p. 86] (obligatorio) | Casilla [D p. 85] |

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
   en las preferencias del programa (`Prefs`).
4. **Copiar** de la biblioteca a la obra crea recursos propios de la obra con
   **liga de origen** (`file_uid` de la biblioteca, `uid` del recurso, precio y
   fecha al copiar). Los recursos copiados son independientes.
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
| Moneda de la obra | La moneda en que se expresan el costo base, el costo final y, después, el presupuesto. Factor 1 por definición |
| Moneda nacional | Moneda de captura de la parte nacional del costo |
| Moneda extranjera | Moneda de captura de la parte extranjera; opcional |
| `TC_N` | Unidades de moneda nacional que equivalen a **una** unidad de moneda de la obra |
| `TC_E` | Unidades de moneda extranjera que equivalen a **una** unidad de moneda de la obra |
| Costo nacional `C_N` | Costo del recurso en moneda nacional (≥ 0) |
| Costo extranjero `C_E` | Costo del recurso en moneda extranjera (≥ 0; vacío si no se usa) |
| **Costo base** | `B = C_N / TC_N + C_E / TC_E`, en moneda de la obra |
| **Costo final** | `F = f_N(C_N, i1, i2, i3) / TC_N + f_E(C_E, i4, i5, i6) / TC_E`, en moneda de la obra; `f` es la fórmula particular del recurso si existe, si no la general de su naturaleza, y si tampoco existe, la identidad (`f(C) = C`) |

Ejemplo (cifras ilustrativas): obra y nacional en pesos (`TC_N = 1`),
extranjera en dólares con `TC_E = 0.05` dólares por peso. Un recurso con
`C_N = 200` pesos y `C_E = 10` dólares tiene `B = 200/1 + 10/0.05 = 400` pesos.
Multiplicar 10 × 0.05 daría 0.5 pesos, que es el error que se evita [A].

Reglas detalladas en RN‑13 a RN‑21.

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
  valiendo donde ya se usa; no aparece en las búsquedas normales de F5 ni se
  propone para nuevas inserciones; se puede reactivar.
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
  inicio o al final, sin saltos de línea, tabuladores ni caracteres de control.
- **RN‑03** La clave es **única dentro de cada naturaleza** [A DP‑4]. La
  misma clave puede existir en naturalezas distintas: material `001`, mano de
  obra `001` y equipo `001` son tres recursos válidos y distintos. La comparación
  usa la **clave normalizada** (`code_norm`): sin distinguir mayúsculas ni
  acentos, sin espacios al inicio o final y con los espacios repetidos
  reducidos a uno. Cuentan todos los estados (activo, inactivo y homologado),
  para que revertir una homologación nunca cree una repetición.
- **RN‑04** Obras de esquema 1 a 4 con claves repetidas **dentro de una misma
  naturaleza** abren sin pérdida: al migrar, en cada grupo repetido se conserva
  sin marca el recurso de id menor y los demás quedan marcados como
  **repetición heredada** (`legacy_dup = 1`); todos aparecen como advertencia
  en el panel de validación y en «Duplicados posibles», y se corrigen a mano
  (renombrar u homologar).
- **RN‑05** No se crean repeticiones nuevas, ni siquiera cuando ya hay
  heredadas: el dominio rechaza toda alta, edición, pegado, copia o renombre que
  deje dos recursos de la misma naturaleza con la misma clave normalizada,
  excepto el estado heredado que ya traía el archivo. Renombrar un recurso
  heredado a una clave libre le quita la marca. Detalle de la protección en
  SQLite en §8.4.
- **RN‑06** La clave de usuario [D p. 71] es opcional, no única y buscable.
- **RN‑07** Cuando una clave se teclea **sin tipo** (por ejemplo, en el pegado
  sobre «Todos» o en el desglose de M1.3) y existe en varias naturalezas, se
  pide elegir; nunca se adivina. [R] OPUS busca la clave sin tipo [D p. 54,
  119]; con la unicidad por naturaleza esa búsqueda puede dar varios
  resultados.

### 5.2 Ficha

- **RN‑08** Obligatorios: naturaleza, clave, descripción (1 a 2 000
  caracteres), unidad (1 a 12 caracteres) y subtipo donde sea obligatorio
  (equipo, trabajo). Herramienta no puede ser compuesta; matriz siempre lo es.
- **RN‑09** El tipo no se cambia en la ficha [D p. 71]. «Convertir a…» es una
  operación aparte, solo para recursos sin usos y sin información relacionada
  (§5.7) y cuya clave no exista ya en la naturaleza destino; los campos
  particulares que no existan en el destino se descartan tras confirmar.
- **RN‑10** Compuestos: en M1.2 no tienen composición; su costo se captura y
  queda con origen «capturado». En M1.3 el origen pasa a «composición» al
  agregar componentes.
- **RN‑11** Unidad porcentual: cualquier recurso simple puede tener unidad
  porcentual sobre una de las cuatro bases [D p. 95]; no tiene costo propio en
  moneda (sus costos quedan vacíos); su cálculo es de M1.3. Un compuesto no
  puede ser porcentual.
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
  se captura (queda vacío) y la parte extranjera vale 0.
- **RN‑15** Conversión: `B = C_N / TC_N + C_E / TC_E` y la del costo final de
  §4.3. Nunca se multiplica por el factor [A]. Cálculo con `Decimal` exacto en
  cada división (28 dígitos significativos); la suma se redondea **una vez** a
  12 decimales con el criterio de redondeo de la obra (`rounding_strategy`) y
  ese es el valor que guardan los registros y que usará M1.3. En pantalla se
  muestra con los decimales de PU de la obra, con el mismo criterio. No hay
  redondeos intermedios por parte.
- **RN‑16** Cambiar `TC_N`, `TC_E` o una fórmula general es un cambio de
  parámetros de la obra: es un comando que se deshace, recalcula al momento el
  costo base y final de los recursos y **no** reescribe el historial. El
  historial conserva para cada registro los costos, factores, costo base y
  costo final de ese momento.
- **RN‑17** Fecha del precio vigente: obligatoria cuando hay costo; por
  omisión, hoy; una fecha futura se admite con advertencia.
- **RN‑18** Todo cambio de `C_N`, `C_E` o su fecha agrega un registro al
  historial: costos anteriores y nuevos, `TC_N` y `TC_E` usados, costo base y
  costo final resultantes, fecha del precio, fecha y hora del cambio, origen
  (`alta`, `captura`, `cotizacion`, `biblioteca`, `pegado`, `edicion_masiva`,
  `migracion`, `correccion`) y nota opcional.
- **RN‑19** Invariante: el último registro del historial coincide con el
  precio vigente de la ficha. Si al abrir no coincide, se avisa y se agrega un
  registro «correccion» sin cambiar el precio.
- **RN‑20** Deshacer un cambio de precio quita su registro (es el mismo
  comando). El historial no se edita ni se borra en M1.2; solo se le agregan
  notas.
- **RN‑21** El primer registro de un recurso (origen `alta` o `migracion`) se
  llama **registro inicial**. Las obras de esquema 1 a 4 reciben un registro
  inicial «migracion» por recurso con su costo y fecha actuales.

### 5.4 Fórmulas de costo [A DP‑11]

- **RN‑22** Fórmulas generales: a lo más una por naturaleza y moneda (nacional,
  extranjera), guardadas con la obra o la biblioteca. Fórmulas particulares: a
  lo más una por recurso y moneda; si existe, sustituye a la general de su
  naturaleza en esa moneda [D p. 72].
- **RN‑23** Vocabulario permitido [D p. 238]: en la fórmula nacional, `costo`
  (= `C_N`) e `indice1`, `indice2`, `indice3`; en la extranjera, `costo`
  (= `C_E`) e `indice4`, `indice5`, `indice6`. Números con punto decimal,
  `+ - * /`, paréntesis, signo menos y las funciones del motor de M1.1
  (`redondear`, `abs`, `min`, `max`). Sin distinguir mayúsculas ni acentos.
- **RN‑24** Validación sintáctica al guardar la fórmula: cualquier identificador
  fuera del vocabulario es «referencia inexistente»; una referencia al resultado
  de otra fórmula, al costo base o al costo final se rechaza como **ciclo**
  (las fórmulas solo leen datos capturados, así que el grafo de dependencias no
  puede tener ciclos si se cumple esta regla). Un índice que la fórmula usa y el
  recurso no tiene capturado vale «sin dato» y produce error de evaluación, no
  cero.
- **RN‑25** Evaluación: aritmética decimal exacta con operaciones comprobadas
  (el motor de M1.1); división entre cero, desbordamiento, resultado negativo o
  fuera de rango son errores. El resultado se redondea según RN‑15 (una sola
  vez, en la suma de las partes convertidas).
- **RN‑26** Un error de fórmula **no corrompe la ficha**: los costos capturados
  quedan intactos, el costo final se muestra como error con el motivo, el
  recurso aparece en el panel de validación, y en M1.3 un costo final con error
  impide calcular las matrices que lo usan (no se sustituye por otro valor).
- **RN‑27** Sin fórmulas, el costo final es igual al costo base. Nunca se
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
- **RN‑33** Al copiar de la biblioteca, la familia se busca por nombre en la
  obra y se crea si no existe.

### 5.6 Proveedores y cotizaciones [A DP‑12]

- **RN‑34** Proveedor: nombre obligatorio y único (normalizado); RFC opcional
  con validación de forma; contacto, teléfono, correo, ciudad y notas;
  activo/inactivo. Se elimina solo si no tiene cotizaciones ni es proveedor por
  omisión de algún recurso; si no, se desactiva.
- **RN‑35** Cotización: proveedor y fecha obligatorios; vigencia, folio,
  notas, adjuntos; moneda de la cotización (nacional o extranjera de la obra o
  biblioteca); **tratamiento de IVA por omisión** para sus renglones (sin IVA o
  con IVA incluido, con su tasa si se conoce).
- **RN‑36** Renglón: recurso, descripción del proveedor, unidad cotizada,
  **precio original** tal como lo dio el proveedor, **tratamiento de IVA**
  (`sin_iva` o `con_iva`), **tasa de IVA** (obligatoria si `con_iva`, de 0 a
  100 %, máximo 4 decimales; **nunca se supone** ni se toma de la obra sin que el
  usuario la indique) y factor de conversión de la unidad cotizada a la del
  recurso (> 0; 1 si son iguales).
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
- **RN‑41** **Aplicar como vigente** pone el precio comparable en la parte del
  costo de la moneda de la cotización (`C_N` o `C_E`) con la fecha de la
  cotización; la otra parte queda como estaba salvo que el usuario marque
  «poner la otra parte en cero» (la vista previa lo muestra). Deja un registro
  de historial con origen `cotizacion`, ligado al renglón, y una nota que dice
  que se aplicó el precio comparable sin IVA.
- **RN‑42** Una cotización con algún renglón aplicado no se elimina: se
  **anula** (queda visible y marcada). Una sin renglones aplicados se elimina
  con confirmación.

### 5.7 Uso, información relacionada, baja y depuración [A DP‑15]

- **RN‑43** Un **uso** es una referencia viva desde otro elemento: componente
  de una matriz o de otro compuesto, concepto ligado a una matriz, o versión que
  guarde el recurso. En M1.2 no hay usos reales; las reglas se prueban con la
  **fuente de usos simulada** (§9.4). Los usos reales llegan con M1.3.
- **RN‑44** La **información relacionada** de un recurso es: historial de
  precios **además del registro inicial**, renglones de cotización, documentos
  adjuntos, y recursos homologados en él. (No cuentan: el registro inicial, los
  valores de campos personalizados, los datos por tipo ni la liga de origen.)
- **RN‑45** Política de eliminación:

| Situación | Comportamiento |
|---|---|
| Sin usos y sin información relacionada | Se elimina con confirmación (con sus valores, datos por tipo, registro inicial y liga de origen) |
| Con historial de precios | Se desactiva (se explica por qué) |
| Con cotizaciones | Se desactiva |
| Con documentos adjuntos | Se desactiva |
| Con recursos homologados en él | Se desactiva |
| Con usos activos | Se bloquea la eliminación; se ofrece desactivar o reemplazar por otro recurso (homologación con un destino) |
| Homologado | No se elimina; se conserva para auditoría y para revertir |

- **RN‑46** Una selección mixta se trata recurso por recurso con una sola
  vista previa («se eliminan 3, se desactivan 5, se bloquean 2») y un solo
  comando.
- **RN‑47** **Depurar catálogo** [D p. 117]: lista los recursos sin usos y sin
  información relacionada, permite desmarcar y los elimina en un solo comando;
  los que tienen información relacionada solo se pueden desactivar desde ahí.
  En M1.2, sin usos reales, Depurar advierte que todavía no puede saber qué
  usarán las matrices y pide una confirmación reforzada.
- **RN‑48** No hay en M1.2 ninguna herramienta que borre historial,
  cotizaciones aplicadas, adjuntos de recursos con información relacionada o
  recursos homologados. La purga definitiva será, si se aprueba, una operación
  administrativa separada en una etapa futura.
- **RN‑49** Desactivar y reactivar no cambian ningún cálculo.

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
- **RN‑54** Reversible: con deshacer en la sesión y, después de guardar, con
  «Revertir homologación», que regresa los orígenes a su estado anterior y sus
  usos movidos (los que sigan existiendo) a su recurso original; el registro
  queda marcado como revertido.
- **RN‑55** El manual sugiere conservar el más reciente [D p. 118]: se propone
  como destino el de precio más reciente; decide el usuario.

### 5.9 Adjuntos [A DP‑7]

- **RN‑56** Pertenecen a un recurso, proveedor o cotización. Se guardan dentro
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
  confirmación, que se deshace en la sesión. Eliminar un recurso nunca quita sus
  adjuntos: un recurso con adjuntos se desactiva (RN‑45).
- **RN‑63** El respaldo `.zip` y la restauración conservan los adjuntos byte a
  byte (se comprueba el hash después de restaurar).

### 5.10 Campos personalizados del catálogo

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
- **RN‑73** Escribir en la biblioteca usa su propia transacción; si falla, la
  obra no cambia; no se promete atomicidad entre dos archivos y se informa con
  claridad.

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
    D -->|Con historial, cotizaciones, adjuntos u homologados| F[Se desactivará]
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
| Vista de un catálogo o Todos, con el foco en la tabla | **F5**, botón o menú | Biblioteca activa (por omisión), otras obras elegidas, la obra | Copia los marcados a la obra con liga de origen; si la clave ya existe en esa naturaleza, ofrece comparar precios | M1.2 |
| Renglones de una cotización | Botón «Agregar renglones…» (Insert) | La obra (o la biblioteca si se edita la biblioteca) | Agrega renglones | M1.2 |
| Ficha, campo Proveedor por omisión | Botón junto al campo | Proveedores | Asigna proveedor | M1.2 |
| Desglose de una matriz | F5 (a definir en M1.3) | Obra, biblioteca, otras obras | Agrega componentes [D p. 64] | M1.3 |
| Hoja de presupuesto | F5 (a definir en M1.3) | Matrices de la obra y de la biblioteca | Agregar o reemplazar [D p. 64] | M1.3 |
| Cualquier otra vista | F5 | — | Búsqueda global actual, sin cambio | Sin cambio |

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

Parámetros [D p. 63–64 más P]: texto; campo (descripción, clave, clave y
descripción, clave de usuario); posición (cualquier lugar, al inicio); palabras
(todas, al menos una); fuentes; filtros por naturaleza, subtipo, familia y
subfamilia; «incluir inactivos» (apagado por omisión [A DP‑14]); «precio de
hace más de N días». Los homologados no aparecen. Los resultados muestran la
naturaleza: la misma clave puede salir en varias.

Teclado: el foco empieza en el texto; Enter busca (si ya buscó, transfiere el
seleccionado); ↑↓ mueven en los resultados; Espacio marca; Ctrl+A marca todos;
Enter transfiere los marcados; Esc cierra; Alt+1 a Alt+4 cambian el campo.

### 6.5 Monedas y fórmulas

```mermaid
flowchart TD
    A[Datos de la obra › Monedas] --> B[Moneda de la obra, nacional, extranjera: código, nombre, símbolo, abreviatura, fracción]
    B --> C[TC_N y TC_E: unidades de esa moneda por 1 de la obra]
    C --> D[Vista previa: 3 recursos de ejemplo de la obra con su costo base antes y después]
    D -->|Aceptar| E[Comando: parámetros + recálculo de costos base y final]
    F[Catálogos › Fórmulas de costo] --> G[Por naturaleza: fórmula nacional y extranjera]
    G --> H[Editor: vocabulario permitido, validación en vivo, prueba con un recurso]
    H -->|Aceptar| E
```

En la ficha, la pestaña Precio muestra `C_N`, `C_E`, costo base, fórmula
efectiva de cada parte (particular o general), índices y costo final con su
desglose (`f_N(...) / TC_N + f_E(...) / TC_E`).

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
    C->>H: Registro «cotizacion» con costos, factores y nota
```

### 6.7 Duplicados y homologación

Criterios de «Duplicados posibles» (siempre dentro de la misma naturaleza):

1. Misma clave normalizada (repeticiones heredadas, RN‑04).
2. Misma descripción normalizada y misma unidad.
3. Misma clave de usuario y misma unidad.
4. Descripciones parecidas: coeficiente de Jaccard sobre palabras
   normalizadas ≥ 0.8 (ajustable) y misma unidad.
5. Mismo `origin_uid` (el mismo recurso de biblioteca copiado dos veces).

```mermaid
flowchart TD
    A[Duplicados posibles] --> B[Grupos por naturaleza con su criterio]
    B --> C[Marcar los que sí son el mismo y elegir el que se conserva]
    C --> D{¿Misma naturaleza y misma unidad normalizada?}
    D -->|No| E[Bloqueado con motivo]
    D -->|Sí| F[Vista previa: recursos sustituidos y usos que se mueven]
    F -->|Homologar| G[Un comando + registro de homologación]
    F -->|Cancelar| H[Nada cambia]
    G --> I[Revertir homologación cuando se pida]
```

### 6.8 Consulta de utilización («Dónde se usa»)

- **M1.2:** panel inferior que sigue al recurso seleccionado [D p. 120], con
  columnas: dónde (matriz, concepto o versión), clave, descripción, unidad,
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

### 7.3 Ficha (alta y modificación)

Una sola ventana [D p. 62], con pestañas:

1. **General**: naturaleza (solo lectura), subtipo, clave, clave de usuario,
   descripción, unidad (lista + libre; «porcentual»), familia y subfamilia,
   compuesto, estado.
2. **Precio**: `C_N`, `C_E`, fecha, proveedor por omisión; costo base y final
   calculados con su desglose; historial (solo lectura, con factores).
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
| Depurar catálogo | — | Herramientas [D p. 117] |
| Dónde se usa | Ctrl+U | Herramientas [D p. 120] |
| Adjuntar | Ctrl+Mayús+J | Herramientas [D p. 121] |
| Fórmulas de costo | — | Herramientas |
| Comparar con biblioteca / Enviar a la biblioteca | — | Herramientas |
| Deshacer / rehacer | Ctrl+Z / Ctrl+Y | (ya existe) |

### 7.7 Mensajes, estados vacíos, carga y errores

- Vacío: «El catálogo de Materiales está vacío. Agrega un recurso (Insert),
  pégalo desde Excel (Ctrl+V) o tráelo de una biblioteca (F5).»
- Vacío por filtro: «Ningún recurso cumple los filtros. Quitar filtros.»
- Biblioteca no encontrada: aviso no bloqueante con «Buscar archivo…»; las
  ligas siguen y se marcan «biblioteca no disponible»; la obra funciona igual.
- Biblioteca de una versión futura: se abre solo en lectura con aviso.
- Archivo del tipo equivocado: «Este archivo es una biblioteca de NEODAPUS.
  Ábrela desde Insumos › Biblioteca.» (y al revés).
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
| `PriceRecord` | Registro del historial con factores | ✓ | ✓ |
| `Quote`, `QuoteLine` | Cotización con IVA | ✓ | ✓ |
| `MergeRecord`, `MergeSource` | Homologación, estado anterior y usos movidos | ✓ | ✓ |
| `ResourceField`, `ResourceValue` | Campos del catálogo | ✓ | ✓ |
| `Attachment`, `AttachmentBlob` | Metadatos con hash; bytes aparte | ✓ | ✓ |
| `ResourceOrigin` | Liga a la biblioteca de la que se copió | ✓ | — |
| `LibraryInfo` | Nombre y descripción de la biblioteca | — | ✓ (`app_meta`) |

Herramienta, auxiliar, matriz y flete no tienen tabla particular en M1.2 (el
subtipo de herramienta va en `resource.subkind`).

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
    expression TEXT NOT NULL,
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
-- (§8.5); en la biblioteca se crea completa. Columnas en ambos casos:
--   id, kind, code, description, unit,
--   uid, code_norm, legacy_dup (0/1), user_code, subkind, is_compound, percent_base,
--   family_id → family, supplier_id → supplier,
--   cost_national, cost_foreign, cost_date, cost_origin ('capturado'|'composicion'),
--   formula_national, formula_foreign, index1 … index6,
--   weight_kg, inegi_index, specs,
--   status ('activo'|'inactivo'|'homologado'), merged_into → resource,
--   created, updated
-- (la obra conserva además las columnas antiguas family y cost, sin uso desde el esquema 5)

CREATE TABLE resource_material (resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    brand TEXT NOT NULL DEFAULT '', country TEXT NOT NULL DEFAULT '',
    origin TEXT CHECK (origin IN ('nacional','extranjero')));
CREATE TABLE resource_labor (resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    imss_class TEXT NOT NULL DEFAULT '');          -- FSR y demás: M1.4, migración propia
CREATE TABLE resource_equipment (resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    ownership TEXT CHECK (ownership IN ('propio','rentado','rentado_compra')),
    origin TEXT CHECK (origin IN ('nacional','extranjero')),
    brand TEXT NOT NULL DEFAULT '', model TEXT NOT NULL DEFAULT '',
    plates TEXT NOT NULL DEFAULT '', serial TEXT NOT NULL DEFAULT '',
    country TEXT NOT NULL DEFAULT '', capacity TEXT NOT NULL DEFAULT '',
    useful_life_hours TEXT, hours_used TEXT);       -- costo horario: M1.5, migración propia
CREATE TABLE resource_work (resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    scope TEXT NOT NULL DEFAULT '');

CREATE TABLE quote (
    id INTEGER PRIMARY KEY,
    supplier_id INTEGER NOT NULL REFERENCES supplier (id),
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
    quote_id INTEGER NOT NULL REFERENCES quote (id),
    resource_id INTEGER NOT NULL REFERENCES resource (id),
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
    resource_id INTEGER NOT NULL REFERENCES resource (id),
    cost_national TEXT, cost_foreign TEXT,
    prev_cost_national TEXT, prev_cost_foreign TEXT,
    factor_national TEXT NOT NULL, factor_foreign TEXT,   -- TC_N y TC_E usados
    base_cost TEXT NOT NULL, final_cost TEXT,            -- final NULL si había error de fórmula
    price_date TEXT NOT NULL,
    recorded_at TEXT NOT NULL,
    origin TEXT NOT NULL CHECK (origin IN
      ('alta','captura','cotizacion','biblioteca','pegado','edicion_masiva','migracion','correccion')),
    quote_line_id INTEGER REFERENCES quote_line (id),
    note TEXT NOT NULL DEFAULT ''
);
CREATE INDEX price_record_resource ON price_record (resource_id, recorded_at);

CREATE TABLE merge_record (
    id INTEGER PRIMARY KEY,
    target_id INTEGER NOT NULL REFERENCES resource (id),
    merged_at TEXT NOT NULL,
    reverted_at TEXT,
    note TEXT NOT NULL DEFAULT ''
);
CREATE TABLE merge_source (
    merge_id INTEGER NOT NULL REFERENCES merge_record (id),
    source_id INTEGER NOT NULL REFERENCES resource (id),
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
    expression TEXT NOT NULL DEFAULT ''
);
CREATE TABLE resource_value (
    resource_id INTEGER NOT NULL REFERENCES resource (id),
    field_id INTEGER NOT NULL REFERENCES resource_field (id),
    value TEXT NOT NULL,
    PRIMARY KEY (resource_id, field_id)
);

CREATE TABLE attachment (
    id INTEGER PRIMARY KEY,
    owner_kind TEXT NOT NULL CHECK (owner_kind IN ('recurso','proveedor','cotizacion')),
    owner_id INTEGER NOT NULL,
    file_name TEXT NOT NULL,
    media_type TEXT NOT NULL,                       -- tipo comprobado por firma
    size_bytes INTEGER NOT NULL CHECK (size_bytes BETWEEN 0 AND 26214400),
    hash_algorithm TEXT NOT NULL,
    hash TEXT NOT NULL,
    added TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT ''
);
CREATE INDEX attachment_owner ON attachment (owner_kind, owner_id);
CREATE TABLE attachment_blob (
    attachment_id INTEGER PRIMARY KEY REFERENCES attachment (id),
    data BLOB NOT NULL
);
```

**Solo en la obra:**

```sql
CREATE TABLE resource_origin (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    library_file_uid TEXT NOT NULL,
    origin_uid TEXT NOT NULL,
    library_name TEXT NOT NULL DEFAULT '',
    copied_at TEXT NOT NULL,
    copied_cost_national TEXT, copied_cost_foreign TEXT,
    copied_price_date TEXT
);
```

**Índices de recursos** (en ambos tipos de archivo, después del paso de datos):

```sql
CREATE UNIQUE INDEX resource_uid ON resource (uid);
CREATE UNIQUE INDEX resource_kind_code_unique ON resource (kind, code_norm) WHERE legacy_dup = 0;
CREATE INDEX resource_kind_code_norm ON resource (kind, code_norm);
CREATE INDEX resource_family ON resource (family_id);
CREATE INDEX resource_status_kind ON resource (status, kind);
```

`owner_id` de `attachment` no tiene llave foránea porque apunta a tres tablas;
el dominio valida que exista.

### 8.4 Unicidad de la clave por naturaleza: dominio y SQLite [A DP‑4]

| Capa | Mecanismo |
|---|---|
| Dominio | `ResourceCatalog` mantiene un índice `(kind, code_norm) → ids` y el conjunto de ids con repetición heredada. Toda alta, edición, pegado, copia, conversión de tipo o renombre se valida contra **todos** los recursos de la naturaleza (incluidos inactivos, homologados y heredados). Renombrar un heredado a una clave libre quita su marca. Ninguna operación pone la marca. |
| SQLite | Índice único **parcial** `(kind, code_norm) WHERE legacy_dup = 0`: entre los recursos no marcados la clave es única. Como en cada grupo heredado uno queda sin marca (el de id menor), un recurso nuevo con esa clave choca con él aunque los demás estén marcados. |
| Guardado | El guardado incremental hoy borra y vuelve a insertar cada recurso cambiado, uno por uno; con un índice único eso puede chocar a mitad del guardado (por ejemplo, al intercambiar claves entre dos recursos). En M1.2 el guardado hace **dos pasadas** dentro de la misma transacción: primero borra todos los recursos cambiados (con sus filas dependientes que se reescriben) y luego los inserta todos; el estado final es único por el dominio. |
| Al abrir | Se recalcula `code_norm` y se verifica que las marcas `legacy_dup` sean coherentes (solo en grupos repetidos y nunca en el de id menor); si no lo son, se corrigen con advertencia. |

Se eligió un índice único parcial y no triggers porque expresa la regla en una
sola sentencia, SQLite la verifica en cada inserción y actualización, y no
depende del orden de las operaciones más allá de la doble pasada.

### 8.5 Migraciones

**Obra, esquema 4 → 5.** El tipo `Migration` gana un **paso de datos en
código** opcional entre dos bloques SQL (la normalización con acentos y los
UUID no se pueden hacer en SQL puro). Todo ocurre en la misma transacción:

1. *SQL 5a*, en este orden para que cada referencia exista: crear `currency`,
   `cost_formula`, `family`, `supplier`; luego `ALTER TABLE resource ADD
   COLUMN …` para cada columna nueva de §8.3 (las que referencian otra tabla,
   con valor por omisión NULL; `status DEFAULT 'activo'`, `legacy_dup DEFAULT
   0`, `cost_origin DEFAULT 'capturado'`); después las tablas que referencian a
   `resource`: tablas por tipo, `quote`, `quote_line`, `price_record`,
   `merge_record`, `merge_source`, `resource_field`, `resource_value`,
   `attachment`, `attachment_blob` y `resource_origin`.
2. *Paso de datos* (Rust):
   - `app_meta`: `file_kind = 'project'`, `file_uid` nuevo;
   - `currency` desde `project`: obra y nacional = `project.currency` (factor
     1); si `secondary_currency` existe: extranjera con ese código y `factor =
     redondear12(1 / exchange_rate)`, con advertencia «revisa el tipo de cambio:
     ahora se expresa como unidades de esa moneda por 1 de la obra» (hasta M1.1
     `exchange_rate` significaba «moneda base por unidad» y no se usaba en ningún
     cálculo, así que ningún importe cambia; ver DP‑18); `project.exchange_rate`
     se conserva sin uso;
   - recursos: `uid` nuevo, `code_norm`, `cost_national = cost` (columna de
     M1.0), `cost_foreign` NULL;
   - repeticiones heredadas: por cada `(kind, code_norm)` repetido, `legacy_dup
     = 1` en todos menos el de id menor;
   - familias: cada texto distinto de `resource.family` (normalizado) crea una
     familia y se asigna `family_id`;
   - historial: un registro `migracion` por recurso con costo (RN‑21), con
     `factor_national = 1`.
3. *SQL 5b*: crear los índices de §8.3.

Con esto la migración **no puede fallar por repeticiones** heredadas, y
después de ella no se pueden crear nuevas.

**Biblioteca, esquema de biblioteca 1.** Archivo nuevo con su propio
`application_id`, `app_meta.format = 'neodapuslib'`, `file_kind = 'library'`,
y el esquema de catálogo v1 completo (con `resource` creada entera, sin las
columnas antiguas). No tiene `project`, `budget_node`, versiones, partes,
responsables, logotipos ni divisiones. Tiene su propia lista de migraciones;
los cambios futuros al catálogo se agregan a las dos listas en la misma etapa,
y una prueba compara que las tablas de catálogo sean iguales en ambos tipos de
archivo (salvo las columnas antiguas de la obra).

**Compatibilidad obligatoria.** Archivos de esquema 1, 2, 3 y 4 abren con los
mismos recursos, las mismas familias (como entidades) y el mismo costo directo
al centavo; las repeticiones heredadas se reportan; guardar y volver a abrir da
lo mismo; un archivo de esquema 6 (futuro) se rechaza como hoy.

### 8.6 Restricciones de integridad

| Restricción | Dónde |
|---|---|
| Clave única por naturaleza (RN‑03 a RN‑05) | Dominio + índice parcial (§8.4) |
| `uid` único | Dominio + índice único |
| Tipo de archivo correcto | Al abrir: `application_id` + `format` + `file_kind` |
| Factores de moneda > 0; obra = 1; moneda igual a la de la obra = 1 | Dominio |
| Fórmulas solo con su vocabulario y sin ciclos | Dominio/cálculo al guardar la fórmula |
| Subfamilia con familia; dos niveles | Dominio + FK |
| `merged_into` con misma naturaleza y unidad, no homologado | Dominio |
| Último registro del historial = ficha | Dominio + verificación al abrir |
| Renglón `con_iva` con tasa para tener precio comparable | Dominio |
| Adjunto: tamaño, hash, tipo y nombre válidos | Servicio + CHECK de tamaño |
| Eliminación según RN‑45 | Dominio; además las FK impiden borrar un recurso con renglones de cotización o registros de homologación |
| Llaves foráneas | `PRAGMA foreign_keys = ON` |
| Números y fechas con la forma del programa | Lectura estricta existente (D‑036) |

### 8.7 Políticas de eliminación y conservación [A DP‑15]

| Elemento | Se elimina | Si no |
|---|---|---|
| Recurso sin usos ni información relacionada | Sí, con sus valores, datos por tipo, registro inicial y liga de origen | — |
| Recurso con historial, cotizaciones, adjuntos u homologados | No | Se desactiva |
| Recurso con usos | No | Se desactiva o se reemplaza |
| Recurso homologado | No | Se conserva; se puede revertir |
| Familia con recursos | Sí, tras elegir destino de sus recursos | — |
| Proveedor con cotizaciones o asignado a recursos | No | Se desactiva |
| Cotización con renglones aplicados | No | Se anula |
| Cotización sin renglones aplicados | Sí, con confirmación (sus adjuntos con ella) | — |
| Registro de historial | No en M1.2 | — |
| Adjunto | Solo por acción explícita sobre él, con confirmación; se deshace en la sesión | — |
| Campo personalizado | Sí, con sus valores y confirmación | — |
| Registro de homologación | No | Se marca revertido |

---

## 9. Arquitectura e integración con NEODAPUS

### 9.1 Qué va en cada crate

| Crate | M1.2 agrega |
|---|---|
| `neodapus-domain` | `Resource` ampliada; `ResourceSubkind`, `PercentBase`, `ResourceStatus`; datos por tipo; `CurrencySet` (tres monedas y factores, con sus validaciones); `CostFormulaSet`; `Family`/`FamilyTree`; `Supplier`; `PriceRecord`/`PriceHistory`; `Quote`/`QuoteLine` con IVA; `MergeRecord`; `ResourceField`/`ResourceValue`; `AttachmentMeta`; `ResourceOrigin`; `FileKind`; reglas RN‑01 a RN‑68; `ResourceCatalog` con índice por `(kind, code_norm)` y repeticiones heredadas |
| `neodapus-calc` | Conversión a moneda de la obra (`B` y `F`, RN‑15); evaluación de fórmulas de costo con su vocabulario; precio neto y comparable; semejanza de descripciones; campos calculados del catálogo |
| `neodapus-app` | Comandos (§9.2); `UsageIndex` y trait `UsageSource` con la fuente simulada para pruebas (§9.4); buscador de recursos con fuentes; puerto `LibraryStore`; pegado de recursos (reutiliza `split_table`, D‑038); servicio de adjuntos (firma, hash, copia temporal, apertura); generación de `uid` |
| `neodapus-store` | Esquema de catálogo v1 compartido; migración 5 de la obra con paso de datos; esquema 1 de la biblioteca; lectura y escritura de las tablas nuevas; guardado incremental en dos pasadas; adjuntos por partes; reconocimiento del tipo de archivo |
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
acción de Depurar: solo recursos sin usos ni información relacionada),
`AddResourceField` / `UpdateResourceField` / `RemoveResourceField` /
`RestoreResourceField`, `SetResourceValue`, `AddAttachment` /
`RemoveAttachment`, `ImportResources` (copiar de biblioteca u obra),
`UpdateFromLibrary`. En lote, dentro de `Batch`.

### 9.3 Biblioteca: puerto y adaptador

- `neodapus-app::ports::LibraryStore`: `create(path, nombre)`,
  `open_read_only(path)`, `open_for_write(path)`, `info()`, `search(consulta)`,
  `resources(uids)`, `write_changes(lote)`. Implementado en `neodapus-store`
  con el mismo código de lectura y escritura del catálogo que usa la obra.
- Registro de bibliotecas y la activa: en `Prefs`, guardando ruta y
  `file_uid`; si el archivo se mueve, se vuelve a ubicar por su `file_uid`.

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

### 9.5 Reutilización de lo que ya existe

| Ya existe | Se reutiliza para |
|---|---|
| `ResourceKind` (8 tipos, claves guardadas) | Las ocho naturalezas, sin cambios de claves |
| `ResourceCatalog::from_items` con validación de ids | Base de la carga ampliada |
| Lectura estricta de números y fechas (D‑020, D‑021, D‑026, D‑036) | Campos nuevos |
| `search::normalize` / `matches` | Normalización de claves, F5, duplicados |
| Filtros por columna (D‑035), orden y selección | Vistas de catálogo |
| Motor de fórmulas (D‑031): parser a árbol, evaluación decimal comprobada, sin `eval` | Fórmulas de costo y campos calculados del catálogo. Hoy sus referencias integradas son las de la hoja (`cantidad`, `pu`, `importe`); se generaliza para que cada uso declare su vocabulario, sin cambiar el comportamiento de la hoja (las pruebas de M1.1 deben pasar igual). Si la generalización resultara forzada, se separa un evaluador para recursos que comparta solo el parser |
| «Importar campos» (D‑008) | Campos del catálogo |
| Pegado con asistente (D‑038) | Pegar recursos |
| Comandos atómicos y deshacer (D‑004) | Todas las operaciones |
| Guardado incremental (D‑033) y recuperación (D‑037) | Tablas nuevas (con la doble pasada de §8.4) |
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

- **Objetivo:** guardar todo lo de M1.2 sin romper nada y distinguir obra de
  biblioteca.
- **Incluye:** tipos de dominio de §8.1 con validaciones; esquema de catálogo
  v1 compartido; migración 5 de la obra con paso de datos (§8.5); esquema 1 de
  la biblioteca; `file_kind`, `application_id` y su validación al abrir;
  lectura/escritura completa e incremental (dos pasadas); `uuid` como
  dependencia directa; verificaciones al abrir (RN‑04, RN‑19).
- **Afecta:** `domain/resource.rs` y módulos nuevos, `store/migrations.rs`,
  `store/sqlite.rs`, `store/incremental.rs`, nuevo `store/catalog_schema.rs`,
  `app/document.rs`, `Cargo.toml` del crate que genere UUID.
- **Riesgos:** paso de datos dentro de la migración; índice parcial con
  repeticiones heredadas; orden del guardado.
- **Aceptación:** archivos de prueba de esquema 1–4 (incluidos con claves
  repetidas dentro de una naturaleza y entre naturalezas) abren con los mismos
  recursos y el mismo costo directo al centavo, y las repeticiones dentro de una
  naturaleza quedan como advertencia; un intento de insertar una repetición
  nueva por SQL directo falla por el índice; intercambiar las claves de dos
  recursos y guardar funciona; ida y vuelta sin pérdida de cada tabla con
  valores límite; una biblioteca abierta como obra y una obra abierta como
  biblioteca dan el error correcto; corte a mitad del guardado deja el archivo
  intacto.
- **Terminada cuando:** lo anterior en Linux y Windows, sin cambios visibles en
  la interfaz salvo las advertencias.

### M1.2.2 · Tres monedas y fórmulas de costo

- **Objetivo:** costo base y costo final correctos y reproducibles.
- **Incluye:** pestaña Monedas de Datos de la obra, que reemplaza el campo
  «Tipo de cambio» [A DP‑18];
  `SetCurrencies` con vista previa; cálculo `B` y `F` (RN‑15); vista «Fórmulas
  de costo» por naturaleza y moneda; fórmulas particulares e índices en el
  modelo; generalización del motor de fórmulas con vocabulario por uso;
  validación (referencias inexistentes, ciclos), evaluación y manejo de errores
  (RN‑22 a RN‑28).
- **Afecta:** `calc/formula.rs` (vocabulario), nuevo `calc/resource_cost.rs`,
  `domain/project.rs` (monedas), `desktop/dialogs/project.rs`, nueva vista de
  fórmulas.
- **Riesgos:** dirección del tipo de cambio (se prueba con casos que fallarían
  si se multiplicara); que la generalización del motor cambie la hoja (las
  pruebas de M1.1 deben pasar sin tocarse).
- **Aceptación:** casos de prueba con resultados calculados a mano: obra =
  nacional (`TC_N = 1`), obra = extranjera, obra distinta de ambas, sin
  extranjera; factor 0 y negativo rechazados; `C_E` sin moneda extranjera
  rechazado; fórmula general, particular que la sustituye, fórmula con índice
  sin capturar (error), con referencia inexistente, con referencia a `costo
  final` (ciclo), con división entre cero; el error no cambia los costos
  capturados; cambiar un factor recalcula y no toca el historial; deshacer
  regresa todo; los resultados son idénticos en Linux y Windows.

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
  recurso solo con registro inicial se elimina; con un cambio de precio, con un
  renglón de cotización o con un adjunto (preparados en la prueba) se desactiva;
  con un uso simulado se bloquea y ofrece desactivar o reemplazar; inactivo no
  sale en el buscador por omisión; todo se deshace; persiste tras cerrar y
  abrir.

### M1.2.4 · Familias, vista Todos, buscador sobre la obra, filtros y pegado

- **Objetivo:** clasificar y encontrar dentro de la obra.
- **Incluye:** vista Familias y subfamilias (RN‑29 a RN‑33); cambiar familia en
  lote; vista Todos completa; filtros por familia, subfamilia y naturaleza;
  búsqueda en la vista; agrupar; columnas configurables; **componente buscador
  de recursos** con la obra como fuente (sin F5 todavía); copiar con
  encabezados y pegar desde Excel creando o actualizando por `(naturaleza,
  clave)`, con selección de naturaleza por renglón en Todos (RN‑07).
- **Afecta:** `desktop/views/catalog.rs`, nuevos `desktop/views/families.rs` y
  `desktop/dialogs/resource_search.rs`, `app/clipboard.rs`, `app/filters.rs`.
- **Aceptación:** eliminar una familia con recursos los mueve a la elegida y se
  deshace; pegar 1 000 renglones crea o actualiza en un solo comando y reporta
  cuántos de cada cosa; un renglón sin naturaleza en Todos no se aplica sin
  elegirla; el buscador encuentra por clave, clave de usuario y descripción, con
  todas/alguna palabra y al inicio/cualquier lugar, igual que una consulta de
  referencia en la prueba.

### M1.2.5 · Historial de precios, proveedores y cotizaciones con IVA

- **Objetivo:** saber de dónde sale cada precio y comparar proveedores sin IVA.
- **Incluye:** historial visible en ficha y panel, con factores; proveedores;
  cotizaciones con moneda, IVA por omisión, renglones con precio original, IVA,
  tasa, factor, neto y comparable; incompletos; vigencia; comparativo; aplicar
  como vigente (RN‑41); anular y eliminar (RN‑42). Agregar renglones usa el
  buscador de M1.2.4.
- **Afecta:** nuevos `domain/quote.rs`, `domain/price.rs`, `app/quotes.rs`,
  `calc/quote.rs`, `desktop/views/suppliers.rs`, `desktop/views/quotes.rs`.
- **Aceptación:** caso preparado de 3 proveedores y 10 recursos con unidades
  distintas, cotizaciones sin IVA y con IVA al 16 % y al 8 %: precios neto y
  comparable y mínimos del comparativo al centavo; un renglón con IVA sin tasa
  queda incompleto, no se compara ni se aplica, y el programa no pone una tasa
  por su cuenta; aplicar deja el historial con factores y la nota, y deshacer lo
  quita; una cotización aplicada no se elimina, se anula; un proveedor con
  cotizaciones no se elimina.

### M1.2.6 · Biblioteca `.neodapuslib` y F5 contextual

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
  Ctrl+F sigue igual (prueba de uso con teclas reales).

### M1.2.7 · Duplicados, homologación, depuración y consulta de utilización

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
  o unidades distintas; homologar mueve los usos simulados al destino, conserva
  todo en los orígenes y se revierte después de guardar y volver a abrir,
  dejando el documento igual (comparación completa); unidades o naturalezas
  distintas se bloquean con mensaje; depurar no elimina recursos con usos
  simulados ni con información relacionada; el panel muestra los usos
  simulados y el mensaje correcto sin ellos.
- **No incluye:** usos reales en matrices (M1.3).

### M1.2.8 · Adjuntos y campos personalizados del catálogo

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
| Claves por naturaleza | `001` en material, mano de obra y equipo a la vez (válido); `001` y ` 001 ` en material (rechazado); `Ácido` y `acido` en material (rechazado); repeticiones heredadas que abren y no permiten una tercera; renombrar un heredado a clave libre quita su marca; intercambio de claves y guardado; pegar en Todos con una clave que existe en dos naturalezas pide elegir |
| Monedas | Obra = nacional; obra = extranjera; obra distinta de ambas; sin extranjera; factor 0, negativo, 10¹², 13 decimales; dirección comprobada con un caso donde multiplicar daría otro resultado; cambio de factor con historial intacto; obra de M1.1 con moneda secundaria migra con advertencia |
| Fórmulas | Sin fórmula (final = base); general; particular que sustituye; vocabulario fuera de lugar (`indice4` en la nacional); referencia inexistente; ciclo; índice sin capturar; división entre cero; resultado negativo; desbordamiento; idéntico en Linux y Windows |
| Referencias activas | Baja con uso simulado bloqueada; desactivar con uso; convertir de tipo con uso bloqueado |
| Información relacionada | Solo registro inicial: se elimina; con cambio de precio, cotización, adjunto u homologados: se desactiva; selección mixta con una vista previa |
| Familias | Dos niveles; nombre repetido entre hermanos bloquea y entre familias no; eliminar con recursos; fusionar; deshacer |
| Búsqueda | Todas/alguna palabra; al inicio/cualquier lugar; acentos; texto vacío; inactivos excluidos e incluidos; homologados nunca; la misma clave en dos naturalezas sale dos veces con su naturaleza; fuente que desaparece a mitad |
| F5 | Vista de catálogo con foco en tabla; con foco en filtro de texto; celda en edición; ficha abierta; buscador abierto; vista de hoja; Ctrl+F en todas |
| Biblioteca | Crear, registrar dos, cambiar la activa; copiar con clave existente en la misma naturaleza (ofrece comparar) y en otra (copia normal); moneda extranjera ausente en la obra (no copia, con motivo); fórmulas e índices copiados; obra sin biblioteca; biblioteca futura; tipo de archivo cruzado |
| Historial | Cada origen; factores guardados; invariante roto en archivo; deshacer quita el registro |
| Cotizaciones | Sin IVA; con IVA al 16 %; con IVA sin tasa (incompleto); tasa 0 %; tasa 100 %; factor 0 o negativo rechazado; moneda extranjera; vencida; anular aplicada; aplicar con y sin «otra parte en cero» |
| Homologación | Naturalezas distintas; unidades distintas; origen = destino; ya homologado; destino homologado; revertir tras guardar; usos simulados movidos y regresados |
| Referencias históricas | Homologar, eliminar y cambiar factores no cambian versiones congeladas (comparación del árbol de versiones) |
| Adjuntos | 0 bytes; 25 MB exactos; 25 MB + 1; firma que no coincide con la extensión; documento con macros; nombre reservado; blob alterado; respaldo y restauración; copia temporal borrada |
| Campos | Nombre que choca con un campo fijo; calculado sobre costo final; calculado usado en fórmula de costo (rechazado); borrar con valores |
| Persistencia y migraciones | Cerrar y abrir tras cada operación; migración en memoria sin tocar el archivo hasta guardar; archivos de esquema 1, 2, 3 y 4; esquema 6 rechazado; biblioteca de esquema 1 |
| Recuperación | Corte durante el guardado de muchos registros y de un adjunto grande |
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
impresa (PDF = impresa + 2, según la revisión visual).

| # | Funcionalidad o requisito | Manual: página impresa (PDF) | Comportamiento documentado en OPUS | Propuesta NEODAPUS | Criterio de aceptación | Grupo |
|---|---|---|---|---|---|---|
| T01 | Catálogo por naturaleza dentro de la obra | 60 (62) | Los recursos se guardan en su catálogo al crearse | Igual, dentro del `.neodapus` | Ida y vuelta sin pérdida | D |
| T02 | Ocho naturalezas | 57–58 (59–60), 30 (32) | Las ocho | Las ocho de `ResourceKind`, claves sin cambio | Alta de cada una | D + A |
| T03 | Simple o compuesto | 56 (58), 71 (73), 75 (77), 82 (84) | Casilla; herramienta no; matriz siempre | Igual; composición en M1.3 | Herramienta compuesta rechazada | D |
| T04 | Subtipos | 72, 76, 77, 86 (74, 78, 79, 88) | Material, herramienta, equipo, trabajo | Subtipo estructurado | Equipo y trabajo sin subtipo rechazados | D |
| T05 | Básicos | — | No es tipo | Auxiliares o compuestos | No hay noveno tipo | R + A |
| T06 | Subcontratos, acarreos, destajos | 86 (88) | Subtipos de trabajo | Subtipos de Trabajos | Filtro por subtipo | D + A |
| T07 | Conceptos de referencia | 81 (83), 146–147 (148–149) | Matrices y catálogo de referencia | Matrices reutilizables desde la biblioteca (M1.3) | La biblioteca admite matrices | R + A |
| T08 | Recursos porcentuales | 95 (97), 75 (77) | `(%)mo` `(%)m` `(%)e` `(%)he` | `percent_base` | Compuesto porcentual rechazado | D |
| T09 | Campos comunes | 71–86 (73–88) | Clave, tipo, compuesto, unidad, fecha, clave de usuario, familias, costos, descripción, datos adicionales | Anexo B | Ida y vuelta de cada campo | D |
| T10 | Clave única | 54 (56), 119 (121) | Búsqueda de clave sin tipo | **Única por naturaleza** | `001` en tres naturalezas válido; repetida en una, rechazada | R + A |
| T11 | Repeticiones heredadas | — | — | Abren como advertencia; índice parcial | Migración sin fallar; no se crean nuevas | P + A |
| T12 | Tres monedas | 46–47 (48–49), 237 (239) | Obra, nacional, extranjera; nombre, símbolo, abreviatura, fracción | `currency` con roles | Configuración guardada y validada | D + A |
| T13 | Dirección del tipo de cambio | 48 (50) | Unidades de esa moneda por 1 de la obra | `B = C_N/TC_N + C_E/TC_E` | Caso donde multiplicar falla | D + A |
| T14 | Costo base y final | 71 (73), 238 (240) | Base convertida; final con fórmulas | §4.3 | Casos calculados a mano | D + A |
| T15 | Fórmulas generales por naturaleza y moneda | 72 (74), 238 (240) | Par de fórmulas por naturaleza en la configuración del proyecto | `cost_formula` | Se guardan y aplican | D + A |
| T16 | Fórmula particular sustituye a la general | 72 (74), 239 (241) | Si se define, invalida la general | Igual | Particular gana | D + A |
| T17 | Índices 1–3 y 4–6 | 72 (74), 238 (240) | 1–3 para moneda nacional, 4–6 para extranjera | `index1`…`index6`, vocabulario por moneda | `indice4` en la nacional rechazado | D + A |
| T18 | Evaluación segura de fórmulas | — | — | Motor de árbol, sin `eval`, errores sin corromper | Errores de §11.2 | P + A |
| T19 | Alta en la vista y en Todos | 61 (63) | En Todos pide tipo | Igual | Recorrido | D |
| T20 | Alta por clave con catálogo de referencia | 54 (56) | Obra, referencia, alta | Igual con la biblioteca, dentro de la naturaleza | Clave en biblioteca ofrece copiar | D + A |
| T21 | Modificar con la misma ventana | 62 (64) | Idénticas | Una ficha | Interfaz | D |
| T22 | Eliminar con confirmación | 62 (64) | Borra con aviso | RN‑45: elimina solo sin usos ni información relacionada; si no, desactiva o bloquea | Casos de §11.2 | D + A |
| T23 | Estado activo/inactivo | — | — | Inactivo fuera de F5, reactivable | Prueba de búsqueda | P + A |
| T24 | Copiar y pegar con Excel | 60 (62) | Pegar da de alta; sin clave actualiza adyacentes; en Todos pide tipo | Crea o actualiza por (naturaleza, clave) | 1 000 renglones | D/R/P |
| T25 | F5 sensible al contexto | 62 (64) | Según el lugar | Solo en vistas de catálogo; no intercepta texto ni diálogos; Ctrl+F global | Prueba de uso con focos | D + A |
| T26 | Parámetros de F5 | 63–64 (65–66) | Campo, posición, palabras, catálogos | Igual + naturaleza, familia, inactivos | Cada combinación | D + P |
| T27 | Resultados de F5 | 64 (66) | Ordenar, filtrar, Proyecto, arrastrar, varios | Igual, «Fuente» y naturaleza | Teclado | D |
| T28 | Transferencias desde la hoja y componentes | 64 (66), 10 (12) | Agregar, reemplazar; pasar componentes | M1.3 | — | D (M1.3) |
| T29 | Búsqueda, agrupar, ordenar y filtros en la vista | 66–70 (68–72) | Por columna, operadores Y/O | Filtros D‑035, agrupar | Interfaz | D |
| T30 | Familias de dos niveles compartidas | 116 (118) | Familia y subfamilia, catálogo único | Igual | Sin tercer nivel ni árbol por tipo | D/R + A |
| T31 | Eliminar familia | 116 (118) | Elimina familia y subfamilias | Pide destino de los recursos | Recursos nunca se borran | D + P |
| T32 | Cambiar familia en lote | 119 (121) | Dos listas | Igual + arrastrar | Un comando | D |
| T33 | Depurar catálogo | 117 (119) | Quita no usados | Solo sin usos ni información relacionada | No borra con usos simulados | D + A |
| T34 | Homologar | 117–118 (119–120) | Elegir el que se conserva; advierte unidades | Misma naturaleza y unidad, vista previa, reversible, conserva historia | 40 duplicados sembrados | D + A |
| T35 | Duplicados posibles | — | — | Cinco criterios dentro de la naturaleza | Sin grupos entre naturalezas | P |
| T36 | Insertar componente | 118–119 (120–121) | En matrices de tipos elegidos | M1.3 | — | D (M1.3) |
| T37 | Matrices donde se usa | 120 (122), 10 (12) | Lista con cantidad, rendimiento, total; navegar; editar | M1.2: contrato, panel y fuente simulada; M1.3: datos reales | Panel con fuente simulada | D + A |
| T38 | Adjuntar archivo | 121 (123) | Cualquier formato; columna; abrir con su aplicación | Dentro del archivo; límites; hash; tipos permitidos por firma; copia temporal | §10 M1.2.8 | D + A |
| T39 | Campos personalizados | 35–38 (37–40), 10 (12); folleto 13 | Campos de usuario; en equipo; importar | Campos del catálogo | Ciclo de vida | D |
| T40 | Catálogo de referencia | 146–147 (148–149) | Obra designada; copia al teclear; agregar nuevos; mantener precios | Biblioteca `.neodapuslib` tipo `library` | Tipo de archivo validado; obra sin biblioteca funciona | D + A |
| T41 | Sincronización con vista previa | folleto 20 | Contratistas en doble vía con modificados | Comparar, seleccionar, confirmar | Solo lo seleccionado | D (otro módulo) + A |
| T42 | Fecha del precio | 71 (73) | Fecha de creación o actualización | Fecha del precio vigente | Obligatoria con costo | D |
| T43 | Historial de precios | — | — | Con costos, factores, base y final | Invariante RN‑19 | P |
| T44 | Proveedor | 72, 78 (74, 80) | Texto | Catálogo de proveedores | No se borra con cotizaciones | D + P |
| T45 | Cotizaciones con o sin IVA | folleto 26 (Compras) | Comparativos en el Módulo 3 | Precio original, IVA, tasa, neto, comparable | Casos al centavo; sin tasa = incompleto | P + A |
| T46 | Aplicar cotización | — | — | Precio comparable a la parte de su moneda, con nota | Historial ligado | P + A |
| T47 | Actualizar precios en masa | 241–243 (243–245) | Por familia/selección/todos, %, otra obra | M1.9 | — | D (M1.9) |
| T48 | Unidad igual concepto–matriz | 59 (61) | Estrictamente igual | Regla para M1.3; homologación exige unidad igual | Bloqueo | D/R |
| T49 | Decimales | 44 (46) | Parámetros de la obra | Exacto a 12; pantalla con decimales de PU | Ida y vuelta | D |
| T50 | Clave de usuario | 71 (73) | Clave alterna | Opcional, buscable | F5 por clave de usuario | D |
| T51 | Peso e índice INEGI | 72 (74) | Peso para explosión; INEGI para escalatorias | Se capturan | Ida y vuelta | D |
| T52 | Identificadores | — | — | id local, `uid` v4, `file_uid` | Únicos y persistentes | P + A |

---

## 13. Riesgos técnicos

| # | Riesgo | Prob. / impacto | Mitigación |
|---|---|---|---|
| R1 | Guardado incremental con muchas tablas y el índice único parcial | Media / alto | Doble pasada (§8.4); orden por FK; pruebas de corte (D‑037) |
| R2 | Paso de datos dentro de la migración | Media / alto | Misma transacción; en memoria hasta guardar; archivos de prueba de cada esquema |
| R3 | Marcas de repetición heredada incoherentes | Baja / medio | Verificación y corrección al abrir con advertencia |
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
| DP‑15 | Recurso con historial, cotizaciones o adjuntos | **Cambiada: se protege la historia**; con información relacionada se desactiva; sin purga en M1.2 | RN‑43 a RN‑49, §8.7 |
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
5. Ningún flujo crea una clave repetida dentro de una naturaleza (y la misma
   clave en naturalezas distintas funciona); ningún flujo elimina historial,
   cotizaciones aplicadas o adjuntos al eliminar recursos; ninguna operación
   cambia una versión congelada.
6. El costo base y el final cumplen §4.3 en todos los casos de prueba,
   incluidos los que fallarían si se multiplicara por el tipo de cambio.
7. Las cotizaciones con IVA sin tasa nunca producen un precio comparable; las
   comparaciones son sin IVA.
8. Una obra funciona igual sin biblioteca; una biblioteca no se abre como obra
   ni al revés; una biblioteca de 50 000 recursos responde una búsqueda en menos
   de 200 ms en la CI.
9. «Matrices donde se usa» cumple su contrato con la fuente simulada y queda
   registrada como dependencia de M1.3; no se declara integrada con matrices.
10. Toda operación de §9.2 se deshace y rehace, y un corte durante el guardado
    no corrompe el archivo.
11. Aceptación con el catálogo real de JADA (§11.3), con los datos fuera del
    repositorio público.
12. Documentación al día: `ENTREGA_M1.2.md`, `UI_UX_M1.md` §7, `ARCHITECTURE.md`
    §7 (esquema 5 y biblioteca), `ROADMAP_M1.md` y bitácora con una entrada por
    cada decisión de §14.
13. Antonio aprueba por escrito el cierre.

---

## Anexo A. Estado actual del código que toca M1.2 (`main` en `e4d6443`)

| Pieza | Estado | Qué hace falta en M1.2 |
|---|---|---|
| `domain/resource.rs` | `ResourceKind` (8 tipos, claves `material`…`trabajo`; la variante `Subcontract` se muestra como «Trabajos»); `Resource` con id, tipo, clave, descripción, unidad, familia (texto), costo, fecha; ids validados, costo no negativo, ≤12 decimales; sin unicidad de clave | Ampliar ficha, subtipos, estados, monedas, fórmulas, unicidad por naturaleza |
| `domain/project.rs` | `currency` (base), `secondary_currency` opcional, `exchange_rate` «moneda base por unidad», validado > 0, sin uso en cálculos | Tres monedas con la dirección de OPUS (DP‑18) |
| Esquema SQLite | Versión 4; `resource` desde la migración 1 con índice no único `(kind, code)`; `app_meta.format = 'neodapus'`; `application_id` propio | Migración 5; esquema de biblioteca |
| `store/incremental.rs` | Recursos cambiados: borra e inserta uno por uno | Doble pasada y tablas nuevas |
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
| Compuesto | | ✓ | ✓ | nunca | ✓ | ✓ | siempre | ✓ | ✓ | 71–85 | — |
| Costo en moneda nacional `C_N` | ✓ | | | sin efecto si es % | | | | | | 71 | Sí en simples no porcentuales |
| Costo en moneda extranjera `C_E` | ✓ | | | | | | | | | 71 | No (solo si hay extranjera) |
| Costo base (calculado) | ✓ | | | | | | | | | 71 | — |
| Costo final (calculado) | ✓ | | | | | | | | | 71, 238 | — |
| Fecha del precio | ✓ | | | | | | | | | 71 | Sí con costo |
| Fórmula particular nacional / extranjera | ✓ | | | | | | | | | 72, 239 | No |
| Índices 1–3 / 4–6 | ✓ | | | | | | | | | 72, 238 | No |
| Proveedor por omisión | | ✓ | | | ✓ | | | | ✓ | 72, 78 | No |
| Peso (kg/unidad) | ✓ | | | | | | | | | 72 | No |
| Índice INEGI | ✓ | | | | | | | | | 72 | No |
| Especificaciones (comentarios) | ✓ | | | | | | | | | 72 | No |
| Estado (activo/inactivo/homologado) | ✓ | | | | | | | | | — | — |
| Tipo de material | | consumo / permanente | | | | | | | | 72 | No |
| Marca, país, origen | | ✓ | | | ✓ | | | | | 72, 78 | No |
| Salario base (= `C_N`) | | | ✓ | | | | | | | 73–74 | Sí |
| FSR, salario real y demás | | | M1.4 | | | | | | | 73–74, 87–94 | — |
| Clase de riesgo IMSS | | | ✓ | | | | | | | — (la usa M1.4) | No |
| Tipo de factor | | | | de mano / seguridad | | | | | | 76 | No |
| Tipo de equipo | | | | | costo horario / renta | | | | | 77 | Sí |
| Propiedad | | | | | propio / rentado / rentado a compra | | | | | 78 | No |
| Modelo, placas, serie, capacidad, vida útil, uso | | | | | ✓ | | | | | 78 | No |
| Análisis de costo horario | | | | | M1.5 | | | | | 96–115 | — |
| Tipo de trabajo | | | | | | | | | subcontrato / acarreo / destajo | 86 | Sí |
| Alcance | | | | | | | | | ✓ | — | No |
| Composición | | | | | | M1.3 | M1.3 | M1.3 | M1.3 | 62 | — |

Diferencias con la tabla que se propuso en `UI_UX_M1.md` §7.1 (M1.0, sin
manual): «desperdicio usual» del material no está en la ficha de OPUS (va en la
matriz, M1.3); «origen/destino, capacidad y distancia» de fletes no está en la
ficha [D p. 83–84] y queda para campos personalizados. Ese documento se
actualiza en M1.2.9.

## Anexo C. Contradicciones encontradas en la revisión 1 y cómo se resolvieron

| # | Contradicción o error | Resolución |
|---|---|---|
| C1 | Clave única en toda la obra (RN‑03 anterior), con ejemplos y pruebas que la suponían | Única por naturaleza en reglas, flujo de alta, F5, homologación, esquema, índices, migración, pruebas y matriz (DP‑4) |
| C2 | Sin índice único en la base «porque las obras viejas pueden tener repetidos»: la base no protegía nada | Índice único parcial con marca de repetición heredada y doble pasada en el guardado (§8.4) |
| C3 | Costo base = principal + secundaria × tipo de cambio | `B = C_N/TC_N + C_E/TC_E` con la dirección de OPUS [D p. 48] (DP‑10) |
| C4 | Fórmulas de costo fuera de M1.2 e índices 1–6 sustituidos por campos personalizados | Fórmulas e índices en M1.2 (DP‑11); se corrigió también que la revisión 1 decía que los índices 4–6 «devuelven la cantidad»: son los de la moneda extranjera [D p. 72, 238] |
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
| C17 | Las FK se citaban como protección contra borrar un recurso con historial, pero el registro inicial también es historial | La regla RN‑45 vive en el dominio; las FK protegen renglones de cotización y homologaciones, y el borrado permitido de un recurso incluye su registro inicial |
