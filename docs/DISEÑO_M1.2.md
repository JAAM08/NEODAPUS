# NEODAPUS · Diseño de M1.2: Catálogos de recursos

> Documento de análisis funcional y especificación técnica. **No es una entrega
> de código.** Al escribirlo no se modificó código, esquema, migraciones,
> pruebas ni datos. M1.2 no ha empezado: este documento se revisa y aprueba
> antes de programar.
>
> Fecha: 21/12/2026 · Base del repositorio: `main` en `e7ff9b7` (cierre de M1.1,
> bitácora D-050) · Esquema de obra vigente: versión 4.

## Índice

1. Resumen ejecutivo
2. Alcance y límites de M1.2
3. Análisis del manual con referencias de páginas
4. Funcionamiento de los catálogos
5. Reglas de negocio
6. Flujos de usuario
7. Propuesta de interfaz
8. Modelo de datos
9. Arquitectura e integración con NEODAPUS
10. División de entregas M1.2.1 a M1.2.8
11. Estrategia de pruebas
12. Matriz de trazabilidad
13. Riesgos técnicos
14. Decisiones pendientes y recomendaciones
15. Criterios generales para aprobar M1.2

Anexo A. Estado actual del código que toca M1.2
Anexo B. Campos de la ficha por tipo

---

## 0. Fuentes y cómo se citan

### 0.1 Qué se consultó

| Fuente | Archivo en el canal | Qué es |
|---|---|---|
| Manual OPUS Presupuesto programable (2016), «M1» | `uploads/hearth/0ab51e00-e375-48b4-b088-371462abd506` (612 516 bytes). Antonio lo volvió a mandar el 21/12/2026 como `M1.pdf.txt`; es el mismo archivo (SHA-256 `55a40b69…342983a`, idéntico). | **Texto extraído del PDF, no el PDF.** |
| Novedades OPUS 27 (folleto) | `uploads/hearth/6cf30b9a-1139-4ad0-acf7-1cf75fa37031` (PDF de 31 páginas; mismo SHA-256 que el reenviado el 21/12) | PDF real |
| Capturas de OPUS 27 que mandó Antonio | `uploads/hearth/*.png` | Ya usadas en M1.0 (`docs/UI_UX_M1.md` §3.8 y §3.9) |
| Código y documentos de NEODAPUS | `/mnt/project-files/neodapus` en `e7ff9b7` | Estado real del repositorio |

### 0.2 Limitación importante: no hay `M1.pdf`

**El PDF `M1.pdf` no está en este entorno.** Busqué en la carpeta del canal y
en todo el disco: no existe. Lo que hay es el texto que se extrajo de ese PDF.
Por eso:

- **No pude inspeccionar imágenes, diagramas ni pantallas del manual.** Donde
  el manual explica algo con una captura (por ejemplo, la ventana de búsqueda
  F5 o la de homologar claves), solo tengo los rótulos de la captura que el
  extractor dejó como texto sueltos. Lo marco como «texto de la imagen» cuando
  lo uso.
- **Las páginas que cito son las impresas en el manual** (el número que aparece
  en el encabezado «Manual OPUS Presupuesto programable N»), no las del archivo
  PDF. Sin el PDF no puedo confirmar el desfase entre ambas. En la portada y
  la página de derechos el texto ya trae el número impreso 1, lo que sugiere
  que el desfase es de 0 o 1 página, pero **no está verificado**.
- **Del capítulo 3.6 en adelante, las páginas impares no tienen número
  visible en el texto extraído**; las ubiqué por el índice del manual (págs. 2
  a 8) y por las pares vecinas. Esas citas pueden variar ±1 página.
- El texto viene **cortado en columnas verticales** (el extractor leyó la
  página en franjas de ~15 caracteres). Reconstruí cada frase uniendo las
  franjas. Cuando una frase quedó incompleta, no la uso como evidencia.

Si Antonio comparte el `M1.pdf` original, conviene revisar contra él las
pantallas de: búsqueda F5 (págs. 62–65), homologar claves (págs. 117–118),
catálogo de familias (pág. 116), matrices donde se usa (pág. 120) y
catálogo de referencia (págs. 146–147). Está anotado en §14.

### 0.3 Qué se leyó del manual

Se leyó el índice completo (págs. 2–8) y, completos, los apartados que tocan
recursos y catálogos:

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
| 3.5.1–3.5.5 FASAR (solo lo que toca a la ficha) y recursos tipo porcentaje | 87–95 |
| 3.5.6 Temas particulares del equipo | 96–100 |
| 3.6 Herramientas generales de los recursos (3.6.1 a 3.6.7) | 116–121 |
| 3.6.8.4 Importación de datos de Excel (campos de recursos) | 127–128 |
| 3.5.7 (sic) Explosión de insumos | 135 |
| 3.8.5.1 Catálogo de referencia | 146–147 |
| 7.4 Actualización de precios y fechas | 241–243 |

Se revisaron por referencias cruzadas (búsqueda de raíces: «provee»,
«cotiza», «famil», «homolog», «depur», «adjunt», «histor», «referencia»,
«F5», «campos», «elimin», «activo», «moneda», «fecha») el resto del manual.
**Hallazgo negativo relevante:** el manual de M1 no documenta historial de
precios, varias cotizaciones por recurso, comparativo de proveedores ni
estado activo/inactivo de un recurso. Eso que proponemos es propio (§3.12).

Del folleto de OPUS 27 se usaron sus páginas 4, 10–14, 20–21 y 23–28 (páginas
del PDF).

### 0.4 Clasificación obligatoria de cada hallazgo

En todo el documento cada afirmación lleva una de estas marcas:

- **[D] Documentado**: lo dice el manual (o el folleto) en la página citada.
- **[R] Deducido**: se infiere razonablemente de un ejemplo o comportamiento
  documentado; se explica de qué.
- **[P] Propuesta NEODAPUS**: decisión de diseño propia. No es comportamiento
  de OPUS.

Sala limpia: se describe *qué hace* OPUS en palabras propias; no se copian
textos extensos, pantallas, nombres de tablas ni recursos del manual.

---

## 1. Resumen ejecutivo

**Qué es M1.2.** La etapa que convierte los catálogos de recursos, hoy de
solo consulta, en un sistema completo: alta, edición, baja segura, familias
y subfamilias, búsqueda e inserción con F5, proveedores, historial de precios
y cotizaciones, detección de duplicados y homologación, consulta de
utilización, archivos adjuntos y campos personalizados del catálogo.

**Cómo lo hace OPUS (según el manual).** Los recursos se guardan en catálogos
por naturaleza **dentro de cada obra** [D p. 60]. Hay ocho naturalezas:
material, mano de obra, herramienta, equipo, matriz, auxiliar, flete y
trabajo [D p. 57–58]. Cualquier recurso puede ser simple o compuesto [D p. 56].
Las familias tienen dos niveles (familia y subfamilia) y se administran en una
ventana propia [D p. 116]. La búsqueda F5 cambia según desde dónde se llama y
busca en los catálogos de otras obras y en un catálogo en línea [D p. 62–64].
Para compartir recursos entre obras existe el **catálogo de referencia**: una
obra designada que reúne los catálogos y desde la cual se copian recursos y
matrices a la obra al capturar su clave [D p. 54, 146–147]. Las herramientas
generales son depurar, homologar claves, insertar componente, cambiar familia,
matrices donde se usa y adjuntar archivo [D p. 116–121]. El manual **no**
documenta historial de precios ni cotizaciones múltiples.

**Qué proponemos.**

1. **Modelo híbrido** [P]: la obra conserva su propio catálogo dentro de su
   archivo (como hoy y como OPUS) y es la única fuente de sus cálculos. Aparte
   hay una **biblioteca de referencia** local (otro archivo SQLite) con el
   catálogo maestro, sus precios, proveedores, cotizaciones e historial.
   Copiar un recurso de la biblioteca a la obra deja una **liga de origen**;
   actualizar la biblioteca nunca cambia una obra sin que el usuario lo pida y
   vea antes qué cambia.
2. **Clasificación** [P sobre D]: conservar las ocho naturalezas de OPUS, que
   ya existen en el código (`ResourceKind`), con subtipos documentados
   (equipo costo horario o renta; trabajo subcontrato, acarreo o destajo;
   material de consumo o de instalación permanente; herramienta de mano o
   equipo de seguridad). De las ocho categorías del encargo, «Básicos»,
   «Subcontratos» y «Conceptos de referencia» no son naturalezas en OPUS; se
   explica en §4.1 a dónde va cada una.
3. **Un precio vigente por recurso y su historial** [P]: cada cambio de
   precio queda registrado con fecha y origen (captura, cotización, biblioteca,
   edición masiva). Las cotizaciones por proveedor se capturan, se comparan y
   una se puede aplicar como precio vigente.
4. **Integridad** [P]: clave única en toda la obra, baja bloqueada si el
   recurso se usa (con reemplazo u opción de desactivar), homologación con
   vista previa, en un solo comando que se puede deshacer y sin perder el
   historial.
5. **Preparado para M1.3** [P]: la consulta de utilización y la baja segura se
   apoyan en un índice de usos al que M1.3 agrega las matrices sin cambiar
   M1.2.

**Ocho entregas internas** (§10), en un orden ligeramente distinto al
propuesto: la biblioteca de referencia va antes que F5, porque F5 en M1.2
necesita algo dónde buscar.

**Lo que necesita aprobación de Antonio** está en §14: las 16 decisiones,
con la que recomiendo. Las más importantes son el modelo híbrido (DP‑1), la
forma de la biblioteca (DP‑2), la clasificación (DP‑3) y la clave única
(DP‑4).

---

## 2. Alcance y límites de M1.2

### 2.1 Entra en M1.2

| Área | Contenido |
|---|---|
| Ficha de recurso | Campos generales y particulares por tipo (Anexo B), validación, alta, edición, baja segura, activar/desactivar, deshacer |
| Vistas | «Todos los insumos» y los ocho catálogos con columnas por tipo, filtros, orden, agrupación, edición en celda, copiar y pegar con Excel |
| Clasificación | Familias y subfamilias: administrarlas, asignar, reasignar en lote, filtrar |
| Búsqueda | Buscador de recursos (F5) en los contextos que existen en M1.2: catálogo de la obra (traer de la biblioteca o de otra obra), renglones de cotización y proveedor de la ficha |
| Biblioteca de referencia | Archivo local con el catálogo maestro, abrir/crear/cambiar, copiar a la obra con liga de origen, enviar a la biblioteca, comparar y actualizar precios con vista previa |
| Precios | Precio vigente en moneda principal y en segunda moneda, fecha, historial |
| Proveedores y cotizaciones | Catálogo de proveedores, cotizaciones con renglones, comparativo, aplicar como vigente |
| Calidad del catálogo | Duplicados posibles, homologación, depurar (quitar no usados), consulta de utilización |
| Adjuntos | Fichas técnicas, cotizaciones, fotos y documentos guardados dentro del archivo |
| Campos personalizados del catálogo | Definición por tipo o para todos, valores por recurso, importar de otra obra o de la biblioteca |
| Persistencia | Migración 5 del esquema, guardado incremental, compatibilidad con obras de M1.0 y M1.1 |

### 2.2 No entra en M1.2 (y en qué etapa va)

| Tema | Por qué no | Etapa |
|---|---|---|
| Composición de recursos compuestos (desglose de matrices, auxiliares y básicos), rendimientos, recursos porcentuales calculados, explosión de insumos con cantidades | Es el motor de matrices | M1.3 |
| Insertar componente en varias matrices (OPUS 3.6.4) | Necesita composición | M1.3 |
| F5 desde la hoja de presupuesto (insertar concepto con matriz) y desde el desglose | Necesita matrices | M1.3 |
| Salario real / FASAR, factor de salario gravable, cuadrillas | Motor de mano de obra | M1.4 |
| Análisis de costo horario, equipo en reserva y en espera | Motor de maquinaria | M1.5 |
| Fórmulas de costo por naturaleza y por recurso (OPUS: «Fórmula M.N./M.E.») | Dependen de escalatorias y sobrecostos | M1.9 o M2 (DP‑11) |
| Actualizar precios por porcentaje o desde otra obra en masa (OPUS 7.4) | Ya asignado a M1.9 en el roadmap; M1.2 deja el historial y la comparación listos | M1.9 |
| Importar y exportar con Excel por archivo (Liga Office) | Crate `neodapus-io` | M1.9 |
| Catálogo en línea del fabricante del software (OPUS: ECOSTOS) | No existe equivalente; NEODAPUS es local | Fuera de alcance |
| Compras: requisiciones, órdenes, comparativos de compra | En OPUS son el Módulo 3 [D folleto p. 23–28] | M3 |

### 2.3 Lo que M1.2 no puede cambiar

- El funcionamiento aprobado de M1.1 (hoja, versiones, campos de la hoja,
  respaldos). La única excepción propuesta es el significado de la tecla F5,
  que requiere aprobación (DP‑9).
- Las obras creadas en M1.0 y M1.1 deben abrir con el mismo costo directo y los
  mismos recursos.
- El precio provisional de la luminaria IL‑01 y los datos de aceptación del
  Mini Súper (no se tocan).

---

## 3. Análisis del manual con referencias de páginas

Páginas impresas del manual de OPUS 2016 salvo que diga «folleto».

### 3.1 Dónde viven los recursos

- [D p. 60] Los recursos se almacenan en sus catálogos según su naturaleza al
  momento de crearse durante la presupuestación. Se dan de alta de cuatro
  formas: copiándolos de otra obra con la búsqueda F5, creándolos en el
  desglose de las matrices, creándolos directamente en los catálogos, o
  transfiriéndolos desde el portapapeles o la liga con Office.
- [D p. 54] Al capturar la clave de un recurso en el desglose, OPUS la busca
  primero en el catálogo de la obra; si no está, en el catálogo de referencia
  configurado; si no está en ninguno, abre la ventana para darlo de alta. Si
  está en el de referencia, lo copia a la obra.
- [D p. 54] Cada recurso nuevo se crea en el catálogo de la obra y también en
  el catálogo de referencia, si así se configuró.
- [D p. 146–147] El **catálogo de referencia** (o «catálogo general») reúne
  varios catálogos (materiales, mano de obra, equipo, herramienta, auxiliares,
  matrices); se designa en la configuración general del sistema y se puede
  cambiar. Al pegar o teclear una clave de concepto que existe en él, OPUS
  inserta el concepto con su análisis. Hay una opción para que los insumos
  nuevos se agreguen solos al catálogo de referencia. El manual advierte que
  el usuario debe mantener actualizados los precios del catálogo de referencia
  porque de ahí se copian a otras obras.
- [R] De lo anterior: en OPUS **el catálogo es de la obra**, y la reutilización
  entre obras se logra copiando (desde otra obra o desde el catálogo de
  referencia). Lo copiado queda como recurso propio de la obra.
- [D p. 64] La ventana F5 permite elegir en qué catálogos buscar: la lista son
  las obras que el usuario ha abierto alguna vez, más un catálogo en línea del
  fabricante. Los resultados traen una columna «Proyecto» para saber de qué
  obra viene cada uno.
- [D folleto p. 20] En OPUS 27 (Módulo 2) el catálogo de contratistas se
  actualiza «en doble vía» entre la obra y el catálogo general, y antes de
  aceptar se muestran los registros modificados. [R] Es la misma idea de
  copia con sincronización explícita, aplicada a otro catálogo.

### 3.2 Naturalezas (tipos) de recurso

- [D p. 56] Por su estructura, un recurso es **simple** (su costo se define
  directamente) o **compuesto** (su costo es la suma de los importes de otros).
- [D p. 57–58] Por su naturaleza hay ocho: **material**, **mano de obra**,
  **herramienta** (costo por desgaste de herramienta de mano), **equipo**
  (costo horario de máquinas), **matriz** (recurso compuesto que aporta el
  costo directo por unidad de su análisis), **auxiliar** (su costo sale de la
  matriz que representa o de una tarea específica), **flete** (acarreo de
  materiales, desperdicio o tierras hacia o desde la obra) y **trabajo**
  (actividad específica que puede incluir materiales, mano de obra, equipo y
  herramienta).
- [D p. 58, texto de la imagen] El esquema del capítulo lista los mismos ocho
  bajo «costo directo».
- [D p. 30] El explorador de vistas muestra, bajo Insumos: Todos, Materiales,
  Mano de obra, Herramienta, Equipo, Auxiliares, Matrices, Fletes y Trabajos.
- [D p. 71, 73, 79, 83, 85] La ficha de materiales, mano de obra, auxiliares,
  fletes y trabajos tiene la casilla «insumo compuesto»: cualquiera de esos
  tipos puede ser compuesto. [D p. 75] En herramienta la casilla «no tiene
  efecto». [D p. 82] Las matrices siempre se crean como compuestas.
- [D p. 77] El equipo puede ser **costo horario** (se marca con «H»),
  **costo renta** o compuesto. [D p. 78] El de renta solo pide su costo por
  hora, sin análisis. [D p. 96] El costo horario lleva cargos fijos, consumos
  y operación (análisis en M1.5).
- [D p. 86] El trabajo tiene tipo: **subcontrato** (incluye todos los
  recursos), **acarreo** o **destajo** (solo la ejecución).
- [D p. 72] El material tiene tipo: **de consumo** (se usa de forma auxiliar,
  como cimbras) o **de instalación permanente** (se incorpora a la obra).
- [D p. 76] La herramienta tiene «tipo de factor»: **herramienta de mano** o
  **equipo de seguridad**, ambos como porcentaje de la mano de obra de la matriz.
- [D p. 95] **Recursos tipo porcentaje**: un recurso simple cuyo costo sale de
  la suma de otros de la matriz. Se marca en la unidad: `(%)mo` (de la mano de
  obra), `(%)m` (de materiales), `(%)e` (de equipo), `(%)he` (de
  herramienta). Ejemplo documentado: herramienta de mano al 3 % de la mano de
  obra, con cantidad 0.03.
- [D p. 10] La versión 2016 agregó la letra «H» en la columna de tipo para el
  equipo costo horario, y en el análisis de equipo admite como «otros
  consumos» material, mano de obra, herramienta, equipo, equipo costo horario,
  auxiliar, matriz, flete, **contrato** y porcentajes. [R] «Contrato» aparece
  solo en esa lista; no tiene catálogo propio en el manual.
- [D p. 128, texto de la tabla] Al importar composiciones desde Excel, los
  encabezados de sección incluyen «SUBCONTRATOS». [R] Es la etiqueta de la
  sección de trabajos tipo subcontrato en el desglose, no una naturaleza.
- [R] El manual no usa «básico» como tipo de recurso (las apariciones de la
  palabra son el adverbio «básicamente»). En el oficio, «básico» es un
  compuesto intermedio (mortero, concreto, cuadrilla); en OPUS eso se resuelve
  con **auxiliares** o con la casilla «compuesto» de un material o de la mano
  de obra [D p. 94: las categorías compuestas de mano de obra, como cuadrillas,
  suman los recursos que las componen].

### 3.3 Ficha del recurso

Común a todos los tipos [D p. 71–86, mismas definiciones repetidas en cada
catálogo]:

- Clave (identificador), tipo (solo se muestra), insumo compuesto, unidad,
  fecha (de creación o actualización), **clave de usuario** (clave alterna
  para estandarizar claves entre proyectos), familia, subfamilia, descripción.
- Costos: costo en moneda nacional, costo en moneda extranjera, **costo
  base** (suma de ambos convertida a la moneda de la obra) y **costo final**
  (costo total en moneda de la obra aplicando las fórmulas de datos
  adicionales, si las hay).
- Datos adicionales: peso (kg por unidad, para el peso total en la explosión),
  **índice INEGI** (clasificación oficial, para escalatorias), comentarios
  (características o especificaciones), fórmula de naturaleza en M.N. y M.E.
  (definida en la configuración general del proyecto para todos los recursos
  de ese tipo), fórmula para costo en M.N. y M.E. del recurso (si se define,
  invalida la general), índices 1 a 3 y 4 a 6 (campos numéricos para usar en
  las fórmulas; los 4 a 6 devuelven la cantidad).
- [D p. 72] Hay edición de cantidad por expresión, pensada para números
  generadores en el desglose.

Particulares [D]:

- **Materiales** (p. 71–72): proveedor, marca, país de origen, origen
  (nacional o extranjero), tipo de material (consumo o instalación permanente).
- **Mano de obra** (p. 73–74): unidad normalmente jornada; salario nominal
  M.N. y M.E.; casilla para calcular el FASAR (o capturarlo); salario real
  (nominal × FASAR); salario final. [D p. 10] La vista agrega «factor de
  demanda» y «salario tabulado», y el recurso tiene «factor de salario
  gravable».
- **Herramienta** (p. 75–76): unidad normalmente `(%)mo`; los costos «sin
  efecto»; tipo de factor.
- **Equipo** (p. 77–78): tipo (costo horario, renta o compuesto); unidad
  normalmente hora; tipo de propiedad (propio, rentado, rentado a compra),
  procedencia (nacional o extranjero), marca, modelo, placas, número de serie,
  país, uso actual, capacidad, vida útil en horas, propietario o proveedor.
  [D p. 10] El catálogo de equipo admite campos definidos por el usuario.
- **Auxiliares, matrices y fletes** (p. 79–84): solo los campos comunes.
- **Trabajos** (p. 85–86): tipo de trabajo (subcontrato, acarreo, destajo).

Columnas de las vistas [D p. 71, 73, 75, 77, 79, 81, 83, 85]: clave,
descripción, unidad, costo unitario y fecha; en mano de obra, salario nominal,
salario real y la bandera del FASAR; en equipo la columna C distingue costo
horario, compuesto o renta.

### 3.4 Operaciones de los catálogos

- [D p. 60] Las herramientas de los catálogos están en las pestañas «Principal»
  y «Herramientas» del menú de catálogos.
- [D p. 60] Portapapeles: copiar el renglón (o la selección) al portapapeles
  y pegar desde otra aplicación como Excel. Pegar da de alta en la vista el
  recurso que viene del portapapeles. Si lo pegado no trae la clave, solo se
  actualizan los datos de las columnas adyacentes [R: la frase está completa
  pero no dice de qué renglón; entiendo que del renglón donde se pega]. Si se
  pega sobre la vista «Todos», OPUS pide el tipo de recurso. Las columnas del
  portapapeles deben corresponder, en orden de izquierda a derecha, a las de
  la vista.
- [D p. 61] Grupo datos: «Agregar elemento» en la vista activa; en la vista
  «Todos» pregunta primero el tipo. La ventana de inserción pide la clave del
  recurso a crear o permite traer uno existente con el botón de catálogo, que
  abre la búsqueda (igual que F5, pero sobre el catálogo del tipo; en «Todos»,
  sobre todos los catálogos de las obras de búsqueda).
- [D p. 62] Modificar: las ventanas de modificación son idénticas a las de
  inserción. Desglosar: solo para compuestos; abre abajo el desglose de la
  matriz del recurso. **Eliminar: borra el recurso seleccionado del catálogo
  después de pedir confirmación.** [R] El manual no dice qué pasa si el
  recurso está en uso.

### 3.5 Búsqueda F5 y búsqueda en la vista

- [D p. 62] La búsqueda en catálogos («la F5») se llama con F5 o con el menú
  contextual. Es «inteligente»: su comportamiento depende del lugar desde
  donde se llama. Desde la hoja de presupuesto busca en los catálogos de
  matrices para insertar conceptos.
- [D p. 63–64] Parámetros: palabras a buscar; campo donde buscar (descripción
  por omisión, clave, o clave y descripción); en cualquier lugar o al inicio;
  todas las palabras o al menos una; catálogos a consultar (obras abiertas
  alguna vez más el catálogo en línea).
- [D p. 63–64] Resultados: lista ordenable por cualquier columna y filtrable
  con el menú contextual; columna «Proyecto». Doble clic o selección múltiple
  para transferir; también arrastrar con el ratón a la hoja.
- [D p. 64] Opciones de transferencia desde la hoja: agregar (concepto nuevo
  con la matriz), reemplazar solo la matriz del renglón, o reemplazar matriz,
  descripción y unidad.
- [D p. 64] Desde la ventana F5 se puede desglosar una matriz encontrada y
  pasar algunos de sus componentes al desglose actual. [D p. 10] Confirmado
  en las novedades de 2016.
- [D p. 66] Búsqueda directa en la vista: columna, dato a buscar, al inicio o
  dentro de la celda.
- [D p. 66–70] Visualizar: agrupar arrastrando encabezados (y combinar
  agrupaciones), quitar grupos, ordenar por una o varias columnas (Mayús+clic),
  filtros automáticos por columna y editor de filtros con operadores (igual,
  distinto, mayor, menor, entre, contiene, comienza, termina, es como, vacío…)
  combinados con Y / O.

### 3.6 Familias y subfamilias

- [D p. 116] Los recursos se clasifican en familias y subfamilias; el
  catálogo de familias es especial y solo se abre desde su ventana
  (Herramientas › Catálogo de familias). Operaciones: agregar familia,
  eliminar familia **con sus subfamilias**, agregar subfamilia, eliminar
  subfamilia; lista de familias y lista de subfamilias de la familia
  seleccionada.
- [D p. 116] En todas las vistas de recursos hay columnas Familia y
  Subfamilia; se recomienda asignar familia (y subfamilia si se puede) al
  dar de alta cada recurso.
- [D p. 119] Cambiar familia/subfamilia: a uno o varios recursos
  seleccionados en una vista, eligiendo de dos listas.
- [R] Son **dos niveles fijos**: no hay sub-subfamilias.
- [R] El manual no dice si una familia es de un tipo de recurso o de todos, ni
  qué pasa con los recursos de una familia que se elimina.

### 3.7 Depurar, homologar, insertar componente

- [D p. 117] **Depurar catálogo**: elimina los recursos que no intervienen en
  la hoja de presupuesto; se invoca desde cualquier catálogo y se aplica a
  todos.
- [D p. 117–118] **Homologar claves**: al presupuestar suelen quedar recursos
  repetidos con claves distintas. La ventana muestra los recursos de todos los
  catálogos con filtro por columna; el usuario marca los semejantes, elige
  cuál se conserva, y ése sustituye a los demás en todos los lugares donde
  aparecen. El manual recomienda revisar unidades y costos (distinta unidad
  puede dar un cálculo erróneo de rendimientos y cantidades), y considerar las
  fechas de creación o actualización para elegir el que se conserva.
- [D p. 118–119] **Insertar componente**: inserta un recurso (por ejemplo,
  herramienta menor o equipo de seguridad) en todas las matrices de los tipos
  elegidos, con unidad, cantidad o rendimiento. Si la clave no existe, OPUS
  inicia el alta. (M1.3.)

### 3.8 Matrices donde se usa

- [D p. 120] Desde el catálogo se abre, debajo del recurso, la lista de
  matrices que lo contienen: clave, descripción y unidad de la matriz,
  cantidad, rendimiento (inverso de la cantidad) y total del recurso en esa
  matriz. Se puede volver a ejecutar sobre una matriz encontrada para seguir
  hacia arriba y navegar.
- [D p. 10] Desde 2016 la cantidad, el rendimiento y el total se pueden
  editar en esa vista.
- [D folleto, capturas de Antonio, `UI_UX_M1.md` §3.9] En OPUS 27 sigue
  existiendo el panel «Matrices donde se usa» en el catálogo.

### 3.9 Adjuntar archivo

- [D p. 121] Se adjuntan documentos de cualquier formato (planos, fotos,
  especificaciones) a un recurso; se elige el archivo con el explorador de
  Windows; la columna «Documentos adjuntos» muestra la lista y el botón Abrir
  lo abre con su aplicación.
- [R] El manual no dice si OPUS copia el archivo o guarda la ruta.

### 3.10 Campos personalizados y columnas calculadas

- [D p. 35–38] En la configuración de columnas de una vista se crean columnas
  calculadas con fórmula (variables de la base de datos, operadores y
  funciones) y **campos personalizados** que se agregan a la base de datos:
  nombre, descripción, comentario, tipo de dato (texto, booleano, entero,
  entero largo, decimal, doble, fecha y hora), longitud y formato (numérico,
  moneda o porcentaje).
- [D p. 10] El catálogo de equipo admite campos definidos por el usuario.
- [D folleto p. 13] OPUS 27 importa campos personalizados desde otra obra
  (nombre, tipo, longitud, fórmula y su vista).

### 3.11 Monedas y decimales que tocan al catálogo

- [D p. 46–48] La obra tiene moneda de la obra, moneda nacional y moneda
  extranjera, con tipo de cambio; los recursos simples se capturan en su
  moneda.
- [D p. 71 y siguientes] Por eso la ficha tiene costo M.N. y costo M.E., y el
  costo base convierte ambos a la moneda de la obra.
- [D p. 44] Los decimales de insumos, matrices, factores y cantidades son
  parámetros de la obra.

### 3.12 Precios, fechas, proveedores y cotizaciones

- [D p. 71 y siguientes] Cada recurso tiene **una** fecha (creación o última
  actualización) y **un** proveedor (campo de texto en material y equipo).
- [D p. 242] Actualizar precios: por familia, por selección o todos; por
  incremento porcentual en M.N. y M.E.; o copiando los precios de otra obra.
  Actualizar fechas: al actualizar la fecha de un simple se actualiza la del
  compuesto si la suya es anterior [R: frase cortada, sentido claro].
- [D folleto p. 26] En OPUS 27 los comparativos de cotizaciones están en el
  **Módulo 3 (Compras)**, no en el de presupuesto.
- **No documentado en M1**: historial de precios, varias cotizaciones por
  recurso, comparativo, vigencia de la cotización, estado activo/inactivo.
  Todo eso es [P].

### 3.13 Relación concepto–matriz (para entender la frontera con M1.3)

- [D p. 58–59] Un concepto es un renglón de la hoja con clave, descripción,
  unidad, cantidad, precio unitario e importe. La matriz es un recurso del
  catálogo; el concepto es una instancia de ella. La unidad de la matriz debe
  ser estrictamente igual a la del concepto; las claves y descripciones pueden
  coincidir o no.

### 3.14 Diferencias entre las ocho categorías del encargo y OPUS

| Categoría propuesta | En OPUS | Diferencia |
|---|---|---|
| Materiales | Material [D p. 57] | Igual |
| Mano de obra | Mano de obra [D p. 57] | Igual |
| Herramientas | Herramienta [D p. 57] | Igual (OPUS la usa casi siempre como porcentaje) |
| Equipo | Equipo [D p. 57], con costo horario o renta [D p. 77] | Igual, con subtipo |
| Auxiliares | Auxiliar [D p. 57] | Igual |
| Básicos | No existe como tipo [R] | Es un uso del oficio; OPUS lo cubre con auxiliares o con la casilla «compuesto» |
| Subcontratos | Trabajo de tipo subcontrato [D p. 86] | Es un subtipo de trabajos; los trabajos también pueden ser acarreo o destajo |
| Conceptos de referencia | Catálogo de matrices de la obra [D p. 81] + catálogo de referencia [D p. 146] | Las matrices sí son un tipo; «conceptos de referencia» es la biblioteca de matrices |
| (falta) Matrices | Matriz [D p. 57] | Falta en la lista propuesta |
| (falta) Fletes | Flete [D p. 57] | Falta en la lista propuesta |

La propuesta de estructura definitiva está en §4.1 y en DP‑3.

---

## 4. Funcionamiento de los catálogos

### 4.1 Clasificación definitiva propuesta

**Ocho naturalezas** (igual que OPUS y que `ResourceKind` del código) [P sobre D]:

| # | Naturaleza (catálogo) | Clave interna actual | Subtipo | Puede ser compuesto |
|---|---|---|---|---|
| 1 | Materiales | `material` | De consumo · De instalación permanente [D p. 72] | Sí [D p. 71] |
| 2 | Mano de obra | `mano_obra` | — (las cuadrillas son mano de obra compuesta [D p. 94]) | Sí [D p. 73] |
| 3 | Herramienta | `herramienta` | Herramienta de mano · Equipo de seguridad [D p. 76] | No [D p. 75] |
| 4 | Equipo | `equipo` | Costo horario (H) · Renta [D p. 77] | Sí [D p. 77] |
| 5 | Auxiliares (básicos) | `auxiliar` | — | Normalmente sí |
| 6 | Matrices | `matriz` | — | Siempre [D p. 82] |
| 7 | Fletes | `flete` | — | Sí [D p. 83] |
| 8 | Trabajos | `trabajo` | Subcontrato · Acarreo · Destajo [D p. 86] | Sí [D p. 85] |

Recomendaciones [P]:

- **«Básicos» = auxiliares.** La vista se llama «Auxiliares» y su ayuda dice
  que ahí van los básicos (morteros, concretos, cuadrillas armadas como
  auxiliar). No se crea un noveno tipo, porque en OPUS no existe y partiría
  la misma idea en dos catálogos. Alternativa en DP‑3.
- **«Subcontratos» = trabajos de subtipo subcontrato.** El filtro rápido de
  la vista Trabajos ofrece «Subcontratos». En el código, la variante del
  enum se llama hoy `Subcontract` con etiqueta «Trabajos» y clave
  `trabajo`; recomiendo renombrar la variante a `Work` (cambio interno; la
  clave guardada `trabajo` no cambia, así que no afecta archivos).
- **«Conceptos de referencia» = matrices de la biblioteca de referencia.** La
  biblioteca (§4.2) guardará matrices en M1.3; en M1.2 queda la estructura
  y el tipo Matrices en la biblioteca, sin composición.
- **Recursos tipo porcentaje** [D p. 95]: no son un tipo; son un modo de la
  unidad. Se guarda estructurado (`percent_base`: mano de obra, materiales,
  equipo, herramienta) y se muestra como `(%)mo`, `(%)m`, `(%)e`, `(%)he`. En
  M1.2 se captura y valida; su costo se calcula en M1.3.

### 4.2 Catálogo de la obra y biblioteca de referencia

Alternativas analizadas:

| | A. Solo por obra (OPUS sin catálogo de referencia) | B. Solo global | **C. Híbrido (recomendado)** |
|---|---|---|---|
| Qué es | Cada obra tiene su catálogo; se copia de otras obras | Un solo catálogo para todas las obras; la obra referencia | La obra tiene su catálogo (copia autónoma) y existe una biblioteca local de la que se copia con liga de origen |
| Precios históricos | Seguros (cada obra tiene los suyos) | Riesgo alto: cambiar un precio cambia todas las obras | Seguros: la obra no cambia si no se pide |
| Obra portátil (un archivo, respaldo, enviar) | Sí | No: el archivo depende de otra base | Sí |
| Reutilización | Manual, buscando en otras obras | Total | Total, con F5 sobre la biblioteca |
| Actualizar precios de muchas obras | Uno por uno | Automático (peligroso) | Explícito, con vista previa |
| Coincide con OPUS | Sí [D p. 60, 64] | No | Sí: es su catálogo de referencia [D p. 54, 146] |
| Coincide con NEODAPUS (D‑002: una obra = un archivo) | Sí | No | Sí |

**Recomendación: C** (DP‑1). Reglas:

1. El **catálogo de la obra** vive en el archivo `.neodapus`, como hoy. Es la
   única fuente de los cálculos de la obra.
2. La **biblioteca de referencia** es un archivo local aparte (DP‑2), con el
   mismo esquema de recursos, familias, proveedores, cotizaciones, historial,
   adjuntos y campos. No tiene hoja de presupuesto. El usuario puede tener
   varias y elegir cuál es la activa (OPUS permite cambiar el catálogo de
   referencia [D p. 147]).
3. Copiar un recurso de la biblioteca a la obra crea un recurso propio de la
   obra con **liga de origen**: identificador de la biblioteca, identificador
   del recurso en ella y el precio y su fecha en el momento de copiar.
4. La obra **nunca** cambia porque cambió la biblioteca. Para traer cambios:
   «Comparar con la biblioteca» muestra, por recurso ligado, el precio de la
   obra, el de la biblioteca y la diferencia; el usuario marca cuáles
   actualizar y se aplica en un solo comando que se puede deshacer, que deja
   una entrada en el historial de precios con origen «biblioteca».
5. En sentido contrario, «Enviar a la biblioteca» agrega o actualiza recursos
   de la obra en la biblioteca, también con vista previa. Opcional y
   desactivado por omisión: enviar a la biblioteca cada recurso nuevo que se
   crea en la obra (equivalente a la opción documentada en [D p. 147]).
6. La biblioteca y las otras obras se abren **solo en lectura** para buscar.
   Escribir en la biblioteca es una operación aparte, sobre su archivo, con
   su propia transacción.
7. Un usuario sin biblioteca trabaja igual que hoy: todo queda en la obra.

### 4.3 Tres precios que no se deben confundir

| Precio | Dónde vive | Quién lo cambia | Qué lo usa |
|---|---|---|---|
| **Precio del catálogo de la obra** (vigente) | `resource` de la obra | El usuario: captura, cotización aplicada, actualización desde la biblioteca | El cálculo de matrices de la obra (M1.3) y el PU capturado no se ve afectado |
| **Precio usado en una matriz** | En M1.3, cada componente toma el precio vigente del recurso de la obra al recalcular | Cambia cuando cambia el precio vigente de la obra (recalcular en cascada, roadmap M1.3) | El PU del concepto |
| **Precio histórico de una obra** | Las versiones del presupuesto guardan el árbol con el PU de cada concepto (`version_node.unit_price`, M1.1) | Nadie: una versión congelada no cambia (D‑032) | Concurso, contrato, estimaciones (M2) |
| **Precio de la biblioteca** | Archivo de la biblioteca | El usuario sobre la biblioteca | Nada de la obra, hasta que se copie o se actualice explícitamente |

Consecuencia para M1.3 (dependencia anotada en §9.6): cuando el PU salga de
matrices, una versión debe guardar también los recursos y matrices con que se
calculó, para poder ver su desglose y su explosión sin depender del catálogo
actual. M1.2 no cambia las versiones.

### 4.4 Ciclo de vida de un recurso

```mermaid
stateDiagram-v2
    [*] --> Activo: alta (captura, pegado, copia de biblioteca u otra obra)
    Activo --> Activo: editar ficha · cambiar precio (historial)
    Activo --> Inactivo: desactivar
    Inactivo --> Activo: activar
    Activo --> Homologado: homologar en otro recurso
    Inactivo --> Homologado: homologar en otro recurso
    Activo --> [*]: eliminar (solo si no tiene usos)
    Inactivo --> [*]: eliminar (solo si no tiene usos)
    Homologado --> [*]: depurar registros de homologación (opcional, con confirmación)
```

- **Activo**: aparece en vistas y en F5.
- **Inactivo** [P]: sigue valiendo donde ya se usa (matrices de M1.3), no
  aparece en F5 salvo que se pida, y la vista lo muestra atenuado.
- **Homologado** [P]: ya no se muestra en las vistas normales; conserva su
  ficha, su historial y la referencia al recurso que lo sustituyó, para
  auditoría y para deshacer.

---

## 5. Reglas de negocio

Numeradas para citarlas en pruebas y en la matriz. Todas son [P] salvo que
se indique otra marca.

### 5.1 Identidad y claves

- **RN‑01** Cada recurso tiene un identificador interno (`ResourceId`, entero
  de 1 a `i64::MAX − 1`, ya validado en D‑025) que nunca se reutiliza en la
  obra, y un identificador universal (`uid`, 128 bits) que lo sigue entre
  archivos (obra ↔ biblioteca) y en la homologación.
- **RN‑02** La clave es obligatoria, de 1 a 30 caracteres, sin espacios al
  inicio o al final, sin saltos de línea ni tabuladores.
- **RN‑03** La clave es **única en toda la obra entre todos los tipos**,
  comparada sin distinguir mayúsculas ni acentos ni espacios repetidos. [R]
  OPUS busca la clave sin pedir el tipo y solo pide el tipo cuando la clave no
  existe [D p. 54, 119], lo que implica que la clave identifica al recurso en
  todos los catálogos. (DP‑4.)
- **RN‑04** Una obra de M1.0 o M1.1 que ya tenga claves repetidas **abre
  igual**: las repeticiones aparecen como advertencia en el panel de
  validación y en «Duplicados posibles». Ninguna edición puede crear una
  repetición nueva; renombrar una de las repetidas sí se permite.
- **RN‑05** La clave de usuario [D p. 71] es opcional, no única, y sirve para
  estandarizar entre obras y para buscar.

### 5.2 Ficha

- **RN‑06** Obligatorios en todos los tipos: tipo, clave, descripción (1 a
  2 000 caracteres) y unidad (1 a 12 caracteres). El costo vigente es
  obligatorio en los simples (puede ser 0 con advertencia «sin costo»).
- **RN‑07** Costos: no negativos, valor absoluto menor que 10¹², máximo 12
  decimales (las reglas vigentes D‑026 y D‑036). Se muestran con los decimales
  de PU de la obra; se guardan exactos como texto decimal.
- **RN‑08** Costo en segunda moneda: opcional, solo si la obra tiene segunda
  moneda configurada. El costo base = costo en moneda principal + costo en
  segunda moneda × tipo de cambio de la obra; se calcula, no se guarda.
  [D p. 71, el concepto de costo base] (DP‑10.)
- **RN‑09** La fecha del precio vigente es obligatoria cuando hay costo
  capturado; por omisión, la fecha de hoy. Una fecha futura se admite con
  advertencia (cotizaciones con vigencia adelantada).
- **RN‑10** Tipo de recurso: no se cambia en la ficha [D p. 71: «no es un
  campo de captura»]. Cambiar de tipo es una operación aparte
  («Convertir a…»), solo si el recurso no se usa y el tipo destino admite sus
  datos; los campos particulares que no existen en el destino se descartan
  después de confirmar. [P]
- **RN‑11** Subtipo obligatorio donde exista: equipo (costo horario o renta),
  trabajo (subcontrato, acarreo o destajo). Material y herramienta tienen
  subtipo opcional.
- **RN‑12** Compuesto: matrices siempre; herramienta nunca; los demás por
  casilla. En M1.2 un compuesto no tiene composición todavía: su costo se
  captura y queda con origen «capturado» (como el PU de la hoja en M1.0).
  En M1.3 el origen pasa a «composición» cuando se le agregan componentes.
- **RN‑13** Unidad porcentual: cualquier recurso simple puede tener unidad
  porcentual sobre una de las cuatro bases [D p. 95: las cuatro unidades]; el
  manual solo da el ejemplo de la herramienta de mano [D p. 95] y dice que la
  herramienta suele llevar `(%)mo` [D p. 75]. Un recurso porcentual no tiene
  costo propio en moneda: su costo es el total de la base en la matriz y su
  cantidad es el porcentaje en fracción (0.03 = 3 %) [D p. 95]. En M1.2 se
  captura y se valida la forma; el cálculo es de M1.3. [P] Que se limite a
  ciertos tipos queda abierto para M1.3.
- **RN‑14** Campos numéricos de la ficha (peso, vida útil, capacidad
  numérica, índices) siguen las mismas reglas de RN‑07 en rango y decimales.

### 5.3 Familias

- **RN‑15** Dos niveles: familia y subfamilia [D p. 116]. Una subfamilia
  pertenece a una familia.
- **RN‑16** Nombre obligatorio de 1 a 80 caracteres, único entre hermanos
  (sin mayúsculas ni acentos).
- **RN‑17** Asignar subfamilia implica su familia. Un recurso puede tener
  familia sin subfamilia, o ninguna («Sin familia»).
- **RN‑18** Eliminar una familia con recursos: OPUS elimina la familia y sus
  subfamilias [D p. 116] pero no dice qué pasa con los recursos. NEODAPUS
  pide elegir: mover sus recursos a otra familia o dejarlos «Sin familia».
  Nunca se borran recursos al borrar una familia. Un solo comando, se puede
  deshacer.
- **RN‑19** Renombrar una familia cambia la de todos sus recursos (es la
  misma entidad); fusionar dos familias mueve los recursos y elimina la
  vacía.
- **RN‑20** Las familias son de la obra y compartidas por todos los tipos
  (DP‑5). Al copiar un recurso de la biblioteca, su familia se busca por
  nombre en la obra y se crea si no existe.

### 5.4 Precios e historial

- **RN‑21** Cada recurso tiene a lo más un precio vigente (el de su ficha).
  Todo cambio del precio vigente o de su fecha agrega un registro al
  historial con: costo anterior y nuevo en ambas monedas, fecha del precio,
  fecha y hora del cambio, origen (captura, cotización, biblioteca, pegado,
  edición masiva, homologación, migración) y nota opcional.
- **RN‑22** Invariante: el último registro del historial coincide con el
  precio vigente de la ficha. Se verifica al abrir; si no coincide, se avisa
  y se agrega un registro de origen «corrección al abrir», sin cambiar el
  precio.
- **RN‑23** Deshacer un cambio de precio quita también su registro del
  historial (es parte del mismo comando). Lo guardado en el archivo no se
  reescribe hacia atrás salvo por deshacer en la sesión.
- **RN‑24** El historial no se edita a mano; se puede anotar (nota) y, con
  confirmación, eliminar registros anteriores a una fecha («Depurar
  historial»).
- **RN‑25** Las obras de M1.0 y M1.1 no tienen historial: la migración crea
  un registro inicial «migración» por recurso con su costo y fecha actuales.

### 5.5 Proveedores y cotizaciones

- **RN‑26** Proveedor: nombre obligatorio (único sin mayúsculas ni acentos);
  RFC opcional con validación de forma; contacto, teléfono, correo, ciudad y
  notas opcionales; activo/inactivo. No se borra si tiene cotizaciones; se
  desactiva.
- **RN‑27** Cotización: proveedor, fecha (obligatorios), vigencia opcional,
  folio, moneda (principal o segunda), notas y adjuntos. Renglones: recurso,
  descripción tal como la cotizó el proveedor, unidad cotizada, precio
  cotizado **sin IVA**, y factor de conversión de la unidad cotizada a la
  unidad del recurso (1 si son iguales).
- **RN‑28** Precio comparable por unidad del recurso = precio cotizado ÷
  factor. Se calcula exacto con `Decimal`; se muestra redondeado a los
  decimales de PU.
- **RN‑29** Una cotización con vigencia vencida se muestra como «vencida» y
  no se propone como mejor opción, pero se puede aplicar después de confirmar.
- **RN‑30** «Aplicar como vigente» cambia el precio del recurso al
  comparable de ese renglón (en su moneda), con la fecha de la cotización, y
  deja el registro de historial ligado al renglón (RN‑21).
- **RN‑31** El proveedor de la ficha de material y equipo, que en OPUS es un
  texto [D p. 72, 78], en NEODAPUS es una referencia opcional al catálogo de
  proveedores (también en trabajos). No hay nada que migrar: el esquema 4 no
  tiene ese campo.

### 5.6 Uso, baja y depuración

- **RN‑32** Un **uso** es cualquier referencia viva a un recurso: componente
  de una matriz o de otro compuesto (M1.3), concepto de la hoja ligado a una
  matriz (M1.3), versión del presupuesto que lo guarde (M1.3 en adelante).
  Los renglones de cotización, el historial, los adjuntos y la liga de origen
  **no** son usos: son datos del propio recurso.
- **RN‑33** Eliminar: solo si no tiene usos. Pide confirmación con el número
  de cotizaciones, registros de historial y adjuntos que se eliminan con él
  [D p. 62: confirmación]. Con usos, la confirmación se sustituye por la lista
  de usos y dos opciones: desactivar, o reemplazar por otro recurso (la
  homologación de §5.7 con un solo destino).
- **RN‑34** Depurar catálogo [D p. 117]: lista los recursos sin usos (y,
  opcionalmente, sin cotizaciones), permite desmarcar, y los elimina en un solo
  comando. En M1.2 todos los recursos están sin usos (no hay matrices), así que
  Depurar avisa que, sin matrices, eliminaría el catálogo entero, y pide una
  confirmación reforzada.
- **RN‑35** Desactivar no cambia ningún cálculo.

### 5.7 Duplicados y homologación

- **RN‑36** «Duplicados posibles» nunca elimina nada solo: propone grupos por
  criterios explicados (§6.6) y el usuario decide.
- **RN‑37** Homologar: un recurso que se conserva (destino) y uno o más que se
  sustituyen (origen). Condiciones:
  - mismo tipo (no se homologa un material con un equipo);
  - misma unidad normalizada; si las unidades difieren se bloquea, porque
    las cantidades de las matrices quedarían mal [D p. 118: el manual advierte
    exactamente ese error] (DP‑6);
  - ningún origen puede ser el destino ni estar ya homologado.
- **RN‑38** Efecto: cada uso de un origen pasa al destino (M1.3: cantidad y
  rendimiento sin cambio); los orígenes quedan en estado «homologado» con
  referencia al destino; su historial, cotizaciones y adjuntos se conservan
  en ellos (opción: mover cotizaciones y adjuntos al destino). El precio del
  destino no cambia.
- **RN‑39** Vista previa obligatoria: número de usos que se mueven por
  matriz y la diferencia de costo directo que provocaría (en M1.3; en M1.2,
  cero usos). Se aplica en un solo comando que se puede deshacer.
- **RN‑40** El manual sugiere conservar el más reciente por fecha [D p.
  118]; NEODAPUS propone como destino el que tiene precio más reciente, con
  la decisión final del usuario.

### 5.8 Adjuntos

- **RN‑41** Un adjunto pertenece a un recurso, a un proveedor o a una
  cotización. Tiene nombre original, tipo, tamaño, fecha y descripción
  opcional.
- **RN‑42** Se guarda **dentro del archivo** de la obra (DP‑7), hasta 25 MB
  por archivo y 300 MB por obra (propuesta, ajustable). Al pasar el 80 % se
  avisa.
- **RN‑43** No se aceptan ejecutables ni accesos directos (`.exe`, `.msi`,
  `.bat`, `.cmd`, `.com`, `.scr`, `.ps1`, `.vbs`, `.js`, `.lnk`, `.jar`).
  Abrir un adjunto lo copia a una carpeta temporal y lo abre con la aplicación
  del sistema.
- **RN‑44** Un adjunto agregado y no guardado se mantiene en una carpeta
  temporal de la sesión y se escribe en el archivo al guardar, dentro de la
  misma transacción del guardado.

### 5.9 Campos personalizados del catálogo

- **RN‑45** Son distintos de los campos de la hoja (M1.1): se definen para
  recursos, con alcance «todos los tipos» o un tipo.
- **RN‑46** Tipos: texto, número (con decimales), fecha, sí/no y calculado
  (fórmula sobre campos del recurso: costo, costo 2ª moneda, costo base, peso
  y otros campos numéricos). Reutilizan el motor de fórmulas de M1.1.
- **RN‑47** Nombre único dentro de su alcance y sin chocar con un campo fijo
  de la ficha.
- **RN‑48** Eliminar un campo elimina sus valores después de confirmar con el
  número de recursos que tienen valor. Se puede deshacer en la sesión.
- **RN‑49** Al copiar un recurso de la biblioteca, sus valores pasan a los
  campos de la obra con el mismo nombre y tipo; si no existen, se ofrece
  importarlos (como «Importar campos» de M1.1).

### 5.10 Transacciones y recuperación

- **RN‑50** Toda modificación es un comando reversible y atómico (D‑004). Las
  operaciones en lote (pegar, cambiar familia a muchos, homologar, depurar,
  aplicar cotizaciones, actualizar desde biblioteca) son un solo comando.
- **RN‑51** Guardar escribe todo en una transacción de SQLite (incremental,
  D‑033). Un corte a mitad del guardado deja el archivo como estaba (D‑037).
- **RN‑52** Escribir en la biblioteca usa su propia transacción. Si falla, la
  obra no cambia; si la obra falla después, la biblioteca ya quedó escrita y se
  informa con claridad (son dos archivos; no se promete atomicidad entre
  ambos).

---

## 6. Flujos de usuario

### 6.1 Alta de un recurso en su catálogo

```mermaid
flowchart TD
    A[Vista de catálogo o Todos] -->|Insert / Agregar| B{¿Vista Todos?}
    B -->|Sí| C[Elegir tipo]
    B -->|No| D[Ventana de alta del tipo]
    C --> D
    D --> E[Capturar clave]
    E --> F{¿La clave existe en la obra?}
    F -->|Sí| G[Aviso: ya existe · ir al recurso]
    F -->|No| H{¿Existe en la biblioteca activa?}
    H -->|Sí| I[Ofrecer copiar de la biblioteca con su precio y fecha]
    H -->|No| J[Ficha: datos generales y del tipo]
    I -->|Copiar| K[Recurso creado con liga de origen]
    I -->|Capturar nuevo| J
    J --> L[Validar RN-02 a RN-14]
    L -->|Errores| J
    L -->|Bien| M[Comando Alta + historial inicial]
```

[D p. 54, 61] OPUS hace la búsqueda de la clave en la obra y en el catálogo
de referencia; NEODAPUS hace lo mismo con la biblioteca [P].

### 6.2 Edición

- En celda (F2) para clave, descripción, unidad, familia, subfamilia, costo,
  fecha y campos personalizados; ficha completa con Mayús+F2 o doble clic.
- Cambiar costo o fecha agrega historial (RN‑21). Editar varios recursos a la
  vez: familia/subfamilia [D p. 119], activo/inactivo, proveedor, y campos
  personalizados.

### 6.3 Baja

```mermaid
flowchart TD
    A[Supr sobre uno o varios recursos] --> B[Calcular usos]
    B --> C{¿Alguno tiene usos?}
    C -->|No| D[Confirmar: N recursos, con X cotizaciones, Y registros de historial, Z adjuntos]
    D -->|Eliminar| E[Comando Eliminar]
    C -->|Sí| F[Lista de usos por recurso]
    F --> G{Elegir}
    G -->|Desactivar| H[Comando Desactivar]
    G -->|Reemplazar por...| I[Homologación con un destino]
    G -->|Cancelar| Z[Nada cambia]
```

### 6.4 Búsqueda e inserción (F5)

Contextos [P sobre D p. 62: «sensible al escenario»]:

| Desde | Busca en | Al aceptar | Etapa |
|---|---|---|---|
| Vista de un catálogo o Todos | Biblioteca activa (por omisión), otras obras elegidas | Copia los recursos a la obra (con liga de origen); si la clave ya existe, ofrece comparar precios | M1.2 |
| Renglones de una cotización | Catálogo de la obra (o de la biblioteca si se edita la biblioteca) | Agrega renglones con el recurso | M1.2 |
| Ficha de recurso, campo Proveedor | Catálogo de proveedores | Asigna proveedor | M1.2 |
| Desglose de una matriz | Obra, biblioteca, otras obras | Agrega componentes; puede traer componentes de una matriz encontrada [D p. 64] | M1.3 |
| Hoja de presupuesto | Matrices de la obra y de la biblioteca | Agregar concepto / reemplazar matriz / reemplazar matriz, descripción y unidad [D p. 64] | M1.3 |
| Cualquier otra vista | — | F5 hace lo que hace hoy: búsqueda global de la obra | Sin cambio |

```mermaid
flowchart LR
    A[F5] --> B{Contexto}
    B -->|Catálogo| C[Buscador · fuentes: biblioteca + obras]
    B -->|Cotización| D[Buscador · fuente: catálogo de la obra]
    B -->|Otro| E[Búsqueda global actual]
    C --> F[Resultados: clave, descripción, unidad, costo, fecha, familia, fuente]
    D --> F
    F -->|Enter / doble clic / arrastrar| G[Transferir según contexto]
    F -->|Esc| H[Cerrar sin cambios]
```

Parámetros del buscador (los de OPUS [D p. 63–64] más filtros propios [P]):
texto; campo (descripción, clave, clave y descripción, clave de usuario);
posición (cualquier lugar, al inicio); palabras (todas, al menos una); fuentes
(biblioteca activa, otras obras abiertas recientemente, la obra); filtros por
tipo, subtipo, familia y subfamilia, activo/inactivo, «con precio de hace más
de N días».

Teclado: el foco empieza en el texto; Enter busca (y si ya buscó, transfiere
el seleccionado); ↑↓ mueven en los resultados; Espacio marca para selección
múltiple; Ctrl+A marca todos; Enter transfiere los marcados; Esc cierra; Alt+1
a Alt+4 cambian campo; F5 de nuevo con el diálogo abierto vuelve al texto.

### 6.5 Precio, cotizaciones y comparativo

```mermaid
sequenceDiagram
    actor U as Usuario
    participant C as Catálogo
    participant Q as Cotización
    participant H as Historial
    U->>Q: Nueva cotización (proveedor, fecha, vigencia)
    U->>Q: F5: agregar renglones (recurso, unidad cotizada, precio, factor)
    Q-->>U: Precio comparable por unidad del recurso
    U->>C: Ver comparativo del recurso (todas sus cotizaciones)
    C-->>U: Mínimo, máximo, vigentes, vencidas, diferencia contra el vigente
    U->>C: Aplicar como vigente (un renglón o el mejor de cada recurso)
    C->>H: Registro con origen «cotización»
```

### 6.6 Duplicados y homologación

Criterios de «Duplicados posibles» [P], cada grupo dice por qué se propone:

1. Misma clave normalizada (solo en obras que ya los traen, RN‑04).
2. Misma descripción normalizada (sin mayúsculas, acentos, signos ni
   espacios repetidos) y misma unidad.
3. Misma clave de usuario y misma unidad.
4. Descripciones parecidas: palabras en común (coeficiente de Jaccard sobre
   palabras normalizadas ≥ 0.8, ajustable) y misma unidad, mismo tipo.
5. Mismo `uid` de origen en la biblioteca (el mismo recurso copiado dos veces).

```mermaid
flowchart TD
    A[Duplicados posibles] --> B[Grupos con criterio y semejanza]
    B --> C[El usuario abre un grupo]
    C --> D[Marca los que sí son el mismo y elige el que se conserva]
    D --> E{¿Mismo tipo y unidad?}
    E -->|No| F[Bloqueado: explica por qué]
    E -->|Sí| G[Vista previa: usos que se mueven, efecto en costo directo]
    G -->|Homologar| H[Un comando: orígenes pasan a homologados]
    G -->|Cancelar| I[Nada cambia]
```

También se homologa sin pasar por «Duplicados posibles», marcando recursos en
cualquier vista y eligiendo «Homologar…», como en OPUS [D p. 117–118].

### 6.7 Consulta de utilización («Dónde se usa»)

- Panel inferior del catálogo, siguiendo al recurso seleccionado (como el de
  OPUS [D p. 120] y la captura de OPUS 27 ya reflejada en `UI_UX_M1.md`
  §3.9).
- Columnas: dónde (matriz o concepto), clave, descripción, unidad, cantidad,
  rendimiento, importe del recurso en ese lugar, y si es la obra de trabajo o
  una versión (y cuál). Navegar: doble clic abre la matriz (M1.3) y «Subir»
  muestra dónde se usa esa matriz.
- En M1.2, sin matrices, el panel dice «Sin usos. Las matrices llegan en
  M1.3» y lista lo que sí hay: cotizaciones, historial, liga a la biblioteca.
- Editar cantidad y rendimiento desde ese panel [D p. 10] es de M1.3.

### 6.8 Biblioteca de referencia

```mermaid
flowchart TD
    A[Insumos › Biblioteca] --> B{¿Hay biblioteca activa?}
    B -->|No| C[Crear biblioteca nueva · abrir una existente]
    B -->|Sí| D[Explorar biblioteca en solo lectura]
    D --> E[Copiar a la obra]
    D --> F[Editar biblioteca: abre su archivo para escribir]
    A --> G[Comparar obra con biblioteca]
    G --> H[Tabla: recurso, precio obra, precio biblioteca, fechas, diferencia]
    H --> I[Marcar y actualizar: un comando + historial «biblioteca»]
    A --> J[Enviar a la biblioteca]
    J --> K[Vista previa: nuevos, cambian, sin cambio] --> L[Escribir biblioteca en su transacción]
```

---

## 7. Propuesta de interfaz

Se conserva la identidad de M1.0 y M1.1: cinta por tareas con pestañas fijas
(Inicio, Informes, Vista) y pestañas de la vista activa («Principal»,
«Herramientas») [D p. 60: los catálogos tienen sus pestañas Principal y
Herramientas], explorador lateral, área acoplable, panel contextual inferior,
barra de estado, paleta grafito y azul de ingeniería, íconos propios (D‑009,
D‑010). Tablas densas de escritorio, sin tarjetas ni tableros.

### 7.1 Acceso y navegación

```mermaid
flowchart LR
    X[Explorador › Insumos] --> T[Todos los insumos]
    X --> K1[Materiales]
    X --> K2[Mano de obra]
    X --> K3[Herramienta]
    X --> K4[Equipo]
    X --> K5[Auxiliares]
    X --> K6[Matrices]
    X --> K7[Fletes]
    X --> K8[Trabajos]
    X --> FA[Familias y subfamilias]
    X --> PR[Proveedores]
    X --> CO[Cotizaciones]
    X --> BI[Biblioteca de referencia]
    T & K1 & K2 --> P[Panel inferior: Dónde se usa · Precios · Cotizaciones · Adjuntos · Campos]
```

El explorador ya tiene el grupo Insumos con los ocho catálogos y contadores
(M1.0). Se agregan Proveedores, Cotizaciones y Biblioteca. «Familias y
subfamilias» ya existe como vista pendiente de M1.2.

### 7.2 Vista de catálogo

```
┌ Materiales · 1 284 recursos · Biblioteca: Materiales JADA 2026 ─────────────────────────────────────┐
│ [Buscar en la vista…] [Familia ▾] [Subfamilia ▾] [Activos ▾] [Sin precio reciente ▾]  ⟲ quitar filtros│
├────┬──────────┬───────────────────────────────┬──────┬────────────┬──────────┬──────────┬───────────┬─┤
│ ●  │ Clave ▲  │ Descripción                   │Unidad│ Familia    │Subfamilia│ Costo    │ Fecha     │…│
│ ●  │ MAT-0012 │ Cable THW-LS cal. 12 AWG …    │ m    │ Conductores│ Cobre    │   $18.40 │ 05/12/2026│ │
│ ○  │ MAT-0013 │ Cable THW-LS cal. 10 AWG …    │ m    │ Conductores│ Cobre    │   $27.15 │ 12/09/2026│ │  ← atenuado: inactivo
├────┴──────────┴───────────────────────────────┴──────┴────────────┴──────────┴──────────┴───────────┴─┤
│ Panel: [Dónde se usa] [Precios] [Cotizaciones] [Adjuntos] [Campos]                                    │
│ Dónde se usa · MAT-0012 · Sin usos. Las matrices llegan en M1.3.                                      │
└───────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

(Las cifras del dibujo son de ejemplo, no son datos.)

- Columna ●: estado (activo, inactivo), liga a biblioteca (ícono), adjuntos
  (clip), advertencias (sin costo, precio viejo, clave repetida).
- Columnas por tipo: Anexo B. Las de costo muestran «Costo», «Costo 2ª
  moneda» y «Costo base» si la obra tiene segunda moneda.
- Ordenar (clic y Mayús+clic), filtros por columna con las condiciones de
  M1.1 (D‑035), agrupar por familia, subfamilia, tipo o proveedor [D p.
  66–70]. Se reutiliza el filtro y el orden que ya tiene la vista de M1.0.
- Columnas configurables y campos personalizados del catálogo como en la
  hoja (§3.9 de `UI_UX_M1.md`), guardados con la obra por tipo de catálogo.
- Selección múltiple con Ctrl y Mayús; edición en celda con F2.

### 7.3 Ficha (ventana de alta y modificación)

Una sola ventana para alta y modificación [D p. 62], con pestañas:

1. **General**: tipo (solo lectura), subtipo, clave, clave de usuario,
   descripción, unidad (lista con las usadas en la obra + libre; botón
   «porcentual» para `(%)mo`…), familia y subfamilia, compuesto, activo.
2. **Precio**: costo en moneda principal, en segunda moneda, costo base
   (calculado), fecha, proveedor por omisión; tabla del historial (solo
   lectura) con origen.
3. **Datos del tipo**: los particulares del Anexo B.
4. **Datos adicionales**: peso, índice INEGI, especificaciones.
5. **Campos**: campos personalizados del catálogo.
6. **Adjuntos**.

Botones: Aceptar (Enter), Cancelar (Esc), Aceptar y nuevo (Ctrl+Enter).
Errores junto al campo, en lenguaje claro («La clave MAT-0012 ya la usa
"Cable THW-LS cal. 12" en Materiales»).

### 7.4 Familias y subfamilias

```
┌ Familias y subfamilias ────────────────────────────────────────────────────┐
│ ▾ Conductores (214)        │ Recursos de «Conductores › Cobre» (88)        │
│    ▸ Cobre (88)            │ Clave     Descripción              Tipo  …    │
│    ▸ Aluminio (40)         │ MAT-0012  Cable THW-LS cal. 12     MAT        │
│ ▸ Tubería (130)            │ …                                             │
│ ▸ Sin familia (35)         │                                               │
│ [+ Familia] [+ Subfamilia] [Renombrar] [Fusionar] [Eliminar…]              │
└────────────────────────────────────────────────────────────────────────────┘
```

Arrastrar recursos al árbol cambia su familia (comando en lote). Eliminar una
familia con recursos pide destino (RN‑18).

### 7.5 Buscador F5

```
┌ Buscar recursos · destino: catálogo de la obra (Materiales) ─────────────────────────┐
│ Texto [cable thw 12           ] Campo [Descripción ▾] [En cualquier lugar ▾] [Todas ▾]│
│ Fuentes ☑ Biblioteca JADA 2026  ☐ Obra «Bodega Norte»  ☐ Obra «Escuela Centro»         │
│ Tipo [Materiales ▾] Familia [Todas ▾] Subfamilia [Todas ▾] ☐ Incluir inactivos       │
├───┬──────────┬────────────────────────────┬──────┬─────────┬──────────┬──────────────┤
│ ☐ │ Clave    │ Descripción                │Unidad│ Costo   │ Fecha    │ Fuente       │
│ ☑ │ MAT-0012 │ Cable THW-LS cal. 12 …     │ m    │  $18.40 │05/12/2026│ Biblioteca   │
├───┴──────────┴────────────────────────────┴──────┴─────────┴──────────┴──────────────┤
│ 1 marcado · Enter: copiar a la obra · Esc: cerrar           [Copiar a la obra] [Cerrar]│
└──────────────────────────────────────────────────────────────────────────────────────┘
```

(Los nombres de obras son ilustrativos.)

### 7.6 Proveedores, cotizaciones y comparativo

- Vista Proveedores: tabla con nombre, RFC, ciudad, contacto, número de
  cotizaciones, última cotización, activo.
- Vista Cotizaciones: encabezados a la izquierda (proveedor, fecha, vigencia,
  folio, estado vigente/vencida, renglones) y renglones a la derecha (recurso,
  descripción del proveedor, unidad cotizada, precio, factor, precio
  comparable, diferencia contra el vigente).
- Comparativo: para los recursos seleccionados, matriz recurso × proveedor
  con el precio comparable; se resalta el menor vigente; «Aplicar el menor»
  o elegir por celda.

### 7.7 Menús contextuales y teclado

| Acción | Tecla | Menú |
|---|---|---|
| Agregar recurso | Insert | Principal › Datos |
| Ficha | Mayús+F2 / doble clic | contextual |
| Editar celda | F2 | contextual |
| Eliminar | Supr | contextual |
| Buscar recursos (contexto) | F5 | Principal › Buscar |
| Buscar en la obra (global) | Ctrl+F | Inicio |
| Copiar / pegar con Excel | Ctrl+C / Ctrl+V | Principal › Portapapeles [D p. 60] |
| Cambiar familia | Ctrl+Mayús+F | Herramientas |
| Activar / desactivar | Ctrl+Mayús+D | contextual |
| Homologar… | — | Herramientas [D p. 117] |
| Duplicados posibles | — | Herramientas |
| Depurar catálogo | — | Herramientas [D p. 117] |
| Dónde se usa | Ctrl+U | Herramientas [D p. 120] |
| Adjuntar | Ctrl+Mayús+J | Herramientas [D p. 121] |
| Comparar con biblioteca | — | Herramientas |
| Deshacer / rehacer | Ctrl+Z / Ctrl+Y | (ya existe) |

### 7.8 Mensajes, estados vacíos, carga y errores

- Vacío sin biblioteca: «El catálogo de Materiales está vacío. Agrega un
  recurso (Insert), pégalo desde Excel (Ctrl+V) o trae recursos de una
  biblioteca (F5).»
- Vacío por filtro: «Ningún recurso cumple los filtros. Quitar filtros.»
- Biblioteca no encontrada (se movió el archivo): aviso no bloqueante en la
  barra de estado y en la vista Biblioteca con «Buscar archivo…»; las ligas de
  origen siguen y se marcan «biblioteca no disponible».
- Biblioteca de una versión más reciente del programa: se abre en solo
  lectura con aviso (igual que una obra futura).
- Carga: buscar en una fuente grande muestra el avance y se puede cancelar con
  Esc; la interfaz no se congela (búsqueda en un hilo aparte con resultados
  que llegan por canal; hoy egui ya dibuja sin bloquear).
- Errores: siempre dicen qué y dónde («El recurso EQ-004 tiene un costo con
  más de 12 decimales»), como los de M1.1 (D‑021, D‑036).
- Confirmaciones: solo para lo que borra o cambia muchos registros; dicen el
  número exacto de elementos afectados.

---

## 8. Modelo de datos

### 8.1 Entidades

```mermaid
erDiagram
    RESOURCE ||--o| RESOURCE_MATERIAL : "datos de material"
    RESOURCE ||--o| RESOURCE_LABOR : "datos de mano de obra"
    RESOURCE ||--o| RESOURCE_TOOL : "datos de herramienta"
    RESOURCE ||--o| RESOURCE_EQUIPMENT : "datos de equipo"
    RESOURCE ||--o| RESOURCE_WORK : "datos de trabajo"
    FAMILY ||--o{ FAMILY : "subfamilias"
    FAMILY ||--o{ RESOURCE : "clasifica"
    SUPPLIER ||--o{ RESOURCE : "proveedor por omisión"
    RESOURCE ||--o{ RESOURCE_PRICE : "historial"
    SUPPLIER ||--o{ QUOTE : "emite"
    QUOTE ||--o{ QUOTE_LINE : "renglones"
    RESOURCE ||--o{ QUOTE_LINE : "cotizado en"
    QUOTE_LINE ||--o| RESOURCE_PRICE : "aplicado como"
    RESOURCE ||--o| RESOURCE : "homologado en"
    RESOURCE ||--o{ RESOURCE_VALUE : "valores"
    RESOURCE_FIELD ||--o{ RESOURCE_VALUE : "define"
    ATTACHMENT }o--|| RESOURCE : "de"
    ATTACHMENT }o--|| SUPPLIER : "de"
    ATTACHMENT }o--|| QUOTE : "de"
    RESOURCE ||--o| RESOURCE_ORIGIN : "liga a biblioteca"
```

| Entidad | Responsabilidad |
|---|---|
| `Resource` (ampliada) | Ficha común: identidad, tipo, clave, descripción, unidad, familia, precio vigente, estado |
| `MaterialData`, `LaborData`, `ToolData`, `EquipmentData`, `WorkData` | Campos particulares por tipo (Anexo B); auxiliar, matriz y flete no tienen tabla propia en M1.2 |
| `Family` | Familia (sin padre) o subfamilia (con padre) |
| `Supplier` | Proveedor |
| `PriceRecord` | Registro del historial de precios |
| `Quote`, `QuoteLine` | Cotización y sus renglones |
| `ResourceField`, `ResourceValue` | Campos personalizados del catálogo y sus valores |
| `Attachment` | Metadatos del adjunto; los bytes van en `attachment_blob` |
| `ResourceOrigin` | Liga de un recurso de la obra a la biblioteca de la que se copió |
| `LibraryRef` (en `app_meta`) | Identificador propio del archivo (`file_uid`) para que la obra pueda decir de qué biblioteca vino algo |

### 8.2 Identificadores

- `resource.id`: entero estable de la obra (ya existe, D‑025). Igual para
  `family`, `supplier`, `quote`, `quote_line`, `price_record`,
  `resource_field`, `attachment`: enteros de 1 a `i64::MAX − 1`, contadores en
  `app_meta` (`next_family_id`, …), validados al abrir como los actuales.
- `resource.uid`: 128 bits en texto (32 hexadecimales en minúscula). Se genera
  al crear; se conserva al copiar entre archivos como `origin_uid`; nunca se
  repite dentro de un archivo. Generarlo pide una dependencia (DP‑8).
- `app_meta.file_uid`: identidad de cada archivo (obra o biblioteca).

### 8.3 Esquema propuesto: migración 5

Es una propuesta de diseño, no código aplicado. Sigue las reglas vigentes:
nunca se edita una migración publicada; los números como TEXTO decimal; las
fechas como texto `AAAA-MM-DD`; la migración corre en memoria al abrir (el
archivo cambia al guardar).

```sql
-- En la migración real, las tablas nuevas (family, supplier, …) se crean
-- antes de las columnas que las referencian; aquí se agrupan por tema.
-- 1) Ficha común: columnas nuevas en la tabla existente.
ALTER TABLE resource ADD COLUMN uid            TEXT;                 -- se llena al abrir (ver 8.5)
ALTER TABLE resource ADD COLUMN code_norm      TEXT NOT NULL DEFAULT '';
ALTER TABLE resource ADD COLUMN user_code      TEXT NOT NULL DEFAULT '';
ALTER TABLE resource ADD COLUMN subkind        TEXT;                 -- según el tipo (CHECK en dominio)
ALTER TABLE resource ADD COLUMN is_compound    INTEGER NOT NULL DEFAULT 0;
ALTER TABLE resource ADD COLUMN percent_base   TEXT CHECK (percent_base IN ('mo','m','e','he'));
ALTER TABLE resource ADD COLUMN family_id      INTEGER REFERENCES family (id);
ALTER TABLE resource ADD COLUMN cost_secondary TEXT;                 -- costo en 2ª moneda, opcional
ALTER TABLE resource ADD COLUMN cost_origin    TEXT NOT NULL DEFAULT 'capturado';
ALTER TABLE resource ADD COLUMN supplier_id    INTEGER REFERENCES supplier (id);
ALTER TABLE resource ADD COLUMN weight_kg      TEXT;
ALTER TABLE resource ADD COLUMN inegi_index    TEXT NOT NULL DEFAULT '';
ALTER TABLE resource ADD COLUMN specs          TEXT NOT NULL DEFAULT '';
ALTER TABLE resource ADD COLUMN status         TEXT NOT NULL DEFAULT 'activo'
      CHECK (status IN ('activo','inactivo','homologado'));
ALTER TABLE resource ADD COLUMN merged_into    INTEGER REFERENCES resource (id);
ALTER TABLE resource ADD COLUMN created        TEXT;
ALTER TABLE resource ADD COLUMN updated        TEXT;
-- La columna antigua resource.family (texto) se conserva y deja de usarse.

CREATE TABLE family (
    id        INTEGER PRIMARY KEY,
    parent_id INTEGER REFERENCES family (id),
    name      TEXT NOT NULL,
    name_norm TEXT NOT NULL,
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

CREATE TABLE resource_material (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    brand TEXT NOT NULL DEFAULT '', country TEXT NOT NULL DEFAULT '',
    origin TEXT CHECK (origin IN ('nacional','extranjero'))
);
CREATE TABLE resource_labor (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    imss_class TEXT NOT NULL DEFAULT ''          -- el FSR y lo demás llegan en M1.4 (migración propia)
);
CREATE TABLE resource_tool (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id)
    -- el subtipo (herramienta de mano o equipo de seguridad) va en resource.subkind
);
CREATE TABLE resource_equipment (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    ownership TEXT CHECK (ownership IN ('propio','rentado','rentado_compra')),
    origin TEXT CHECK (origin IN ('nacional','extranjero')),
    brand TEXT NOT NULL DEFAULT '', model TEXT NOT NULL DEFAULT '',
    plates TEXT NOT NULL DEFAULT '', serial TEXT NOT NULL DEFAULT '',
    country TEXT NOT NULL DEFAULT '', capacity TEXT NOT NULL DEFAULT '',
    useful_life_hours TEXT, hours_used TEXT
    -- el análisis de costo horario llega en M1.5 (migración propia)
);
CREATE TABLE resource_work (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    scope TEXT NOT NULL DEFAULT ''                -- alcance del trabajo
);

CREATE TABLE price_record (
    id INTEGER PRIMARY KEY,
    resource_id INTEGER NOT NULL REFERENCES resource (id),
    cost TEXT NOT NULL, cost_secondary TEXT,
    prev_cost TEXT, prev_cost_secondary TEXT,
    price_date TEXT NOT NULL,                     -- fecha del precio
    recorded_at TEXT NOT NULL,                    -- fecha y hora del cambio
    origin TEXT NOT NULL CHECK (origin IN
      ('captura','cotizacion','biblioteca','pegado','edicion_masiva','homologacion','migracion','correccion')),
    quote_line_id INTEGER REFERENCES quote_line (id),
    note TEXT NOT NULL DEFAULT ''
);
CREATE INDEX price_record_resource ON price_record (resource_id, recorded_at);

CREATE TABLE quote (
    id INTEGER PRIMARY KEY,
    supplier_id INTEGER NOT NULL REFERENCES supplier (id),
    quote_date TEXT NOT NULL, valid_until TEXT,
    folio TEXT NOT NULL DEFAULT '',
    currency TEXT NOT NULL CHECK (currency IN ('principal','secundaria')),
    notes TEXT NOT NULL DEFAULT ''
);
CREATE TABLE quote_line (
    id INTEGER PRIMARY KEY,
    quote_id INTEGER NOT NULL REFERENCES quote (id),
    resource_id INTEGER NOT NULL REFERENCES resource (id),
    sort_index INTEGER NOT NULL,
    supplier_description TEXT NOT NULL DEFAULT '',
    quoted_unit TEXT NOT NULL,
    quoted_price TEXT NOT NULL,                   -- sin IVA
    unit_factor TEXT NOT NULL DEFAULT '1'         -- unidades cotizadas por unidad del recurso
);
CREATE INDEX quote_line_resource ON quote_line (resource_id);

CREATE TABLE resource_field (
    id INTEGER PRIMARY KEY, sort_index INTEGER NOT NULL,
    scope TEXT NOT NULL,                          -- 'todos' o la clave del tipo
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
    file_name TEXT NOT NULL, media_type TEXT NOT NULL DEFAULT '',
    size_bytes INTEGER NOT NULL, added TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT ''
);
CREATE INDEX attachment_owner ON attachment (owner_kind, owner_id);
CREATE TABLE attachment_blob (
    attachment_id INTEGER PRIMARY KEY REFERENCES attachment (id),
    data BLOB NOT NULL
);

CREATE TABLE resource_origin (
    resource_id INTEGER PRIMARY KEY REFERENCES resource (id),
    library_file_uid TEXT NOT NULL,
    origin_uid TEXT NOT NULL,
    library_name TEXT NOT NULL DEFAULT '',
    copied_at TEXT NOT NULL,
    copied_cost TEXT NOT NULL, copied_cost_secondary TEXT,
    copied_price_date TEXT
);

CREATE INDEX resource_code_norm ON resource (code_norm);
CREATE INDEX resource_family ON resource (family_id);
CREATE INDEX resource_status_kind ON resource (status, kind);
```

Notas:

- **Sin índice único sobre la clave en la base** (RN‑04): las obras de M1.0 y
  M1.1 podrían traer repeticiones y la migración no debe fallar. La unicidad
  la garantiza el dominio en cada edición y una prueba que recorre todas las
  rutas de alta, pegado, copia y renombre.
- `owner_id` de `attachment` no tiene llave foránea porque apunta a tres
  tablas; el dominio valida que exista y la baja de su dueño elimina sus
  adjuntos en el mismo comando.
- La biblioteca usa **las mismas tablas** (sin `budget_node` en uso). Ver
  DP‑2.

### 8.4 Restricciones de integridad (dominio + base)

| Restricción | Dónde |
|---|---|
| Clave única normalizada (RN‑03) | Dominio (al editar); advertencia al abrir |
| Subfamilia solo con familia; dos niveles | Dominio + llave foránea |
| `merged_into` apunta a un recurso del mismo tipo y unidad, no homologado | Dominio |
| Un `price_record` por cada cambio; el último coincide con la ficha (RN‑22) | Dominio + verificación al abrir |
| `quote_line.unit_factor` > 0 | Dominio |
| Adjuntos dentro de los límites (RN‑42) | Servicio |
| Llaves foráneas | `PRAGMA foreign_keys = ON` (como hoy) |
| Números decimales con la forma del programa y ≤ 12 decimales | Lectura estricta existente (D‑036) |

### 8.5 Estrategia de migración (4 → 5)

1. SQL de §8.3 dentro de la transacción de migración existente.
2. Pasos que no se pueden hacer en SQL puro (normalizar con acentos, generar
   `uid`) los hace el código de lectura al abrir una obra de esquema 4: llena
   `code_norm`, genera `uid`, convierte el texto de `resource.family` en filas
   de `family` (por nombre normalizado) y asigna `family_id`, y crea un
   `price_record` inicial «migración» por recurso con costo (RN‑25). Como la
   migración corre en memoria y el archivo se escribe al guardar, esto no
   cambia el archivo hasta que el usuario guarda.
3. Pruebas obligatorias: una obra de esquema 1, 2, 3 y 4 abre con los mismos
   recursos, la misma familia (ahora como entidad) y el mismo costo directo;
   guardar y volver a abrir da lo mismo; las repeticiones de clave se reportan
   sin error.

### 8.6 Índices y búsqueda

- En la obra, el catálogo completo se carga en memoria (como hoy) y la
  búsqueda usa la normalización existente (`search::normalize`, sin
  mayúsculas ni acentos) sobre clave, clave de usuario y descripción.
- Para la biblioteca y otras obras, se lee en solo lectura y se arma un índice
  en memoria por fuente al abrir el buscador (clave normalizada, palabras de la
  descripción). Meta: 50 000 recursos (el manual menciona un catálogo en línea
  de ese orden [D p. 64]) con búsqueda en menos de 200 ms en una máquina de
  oficina; si no se cumple, se agrega una tabla FTS5 de SQLite en una
  migración posterior.

### 8.7 Políticas de eliminación y conservación

| Elemento | Se elimina | Se conserva |
|---|---|---|
| Recurso sin usos | Sí, con su historial, cotizaciones (sus renglones), valores, adjuntos y liga | — |
| Recurso con usos | No | Se desactiva o se homologa |
| Recurso homologado | Solo con «Depurar homologados» y confirmación | Por omisión, para auditoría y deshacer |
| Familia con recursos | Sí, después de elegir a dónde van sus recursos | Los recursos |
| Proveedor con cotizaciones | No | Se desactiva |
| Cotización | Sí, con sus renglones; los registros de historial que la usaron se conservan con la nota «cotización eliminada» | El precio aplicado |
| Registro de historial | Solo con «Depurar historial» | — |
| Campo personalizado | Sí, con sus valores, con confirmación | — |

---

## 9. Arquitectura e integración con NEODAPUS

### 9.1 Qué va en cada crate

| Crate | M1.2 agrega |
|---|---|
| `neodapus-domain` | `Resource` ampliada; `ResourceSubkind`, `PercentBase`, `ResourceStatus`; datos por tipo; `Family`/`FamilyTree`; `Supplier`; `PriceRecord`/`PriceHistory`; `Quote`/`QuoteLine`; `ResourceField`/`ResourceValue`; `AttachmentMeta`; `ResourceOrigin`; validaciones RN‑02 a RN‑49; `ResourceCatalog` con índice por clave normalizada |
| `neodapus-calc` | Costo base con tipo de cambio; precio comparable de cotización; semejanza de descripciones; campos calculados del catálogo (reutiliza `formula.rs` de M1.1 con otras variables) |
| `neodapus-app` | Comandos nuevos (alta, edición, baja, estado, familia, precio, cotización, homologar, depurar, campos, adjuntos, copiar de biblioteca, actualizar desde biblioteca); `UsageIndex` (trait `UsageSource`, ver 9.4); servicio de búsqueda de recursos con fuentes; puerto `LibraryStore`; pegado de recursos desde Excel (reutiliza `split_table` de D‑038) |
| `neodapus-store` | Migración 5; lectura y escritura de las tablas nuevas; guardado incremental extendido; adjuntos por partes; adaptador de biblioteca (solo lectura y escritura propia) |
| `neodapus-desktop` | Vistas: catálogos completos, Todos, Familias, Proveedores, Cotizaciones, Biblioteca; ficha; buscador F5; panel inferior; diálogos de homologar, depurar, duplicados; recorrido automático y prueba de uso extendidos |

No se crea ningún crate nuevo en M1.2. `neodapus-io` (Excel por archivo)
sigue en M1.9.

### 9.2 Comandos (reversibles, `neodapus-app::command`)

Agregados al enum `Command` existente, con su inverso:

`AddResource`, `UpdateResource`, `RemoveResources`/`RestoreResources`,
`SetResourceStatus`, `SetResourcesFamily`, `SetResourcePrice` (lleva el
registro de historial), `AddFamily`/`RenameFamily`/`MergeFamilies`/
`RemoveFamily`/`RestoreFamily`, `AddSupplier`/`UpdateSupplier`/
`SetSupplierActive`, `AddQuote`/`UpdateQuote`/`RemoveQuote`/`RestoreQuote`,
`ApplyQuoteLines`, `MergeResources`/`UnmergeResources`, `PurgeResources`,
`AddResourceField`/`UpdateResourceField`/`RemoveResourceField`/
`RestoreResourceField`, `SetResourceValue`, `AddAttachment`/
`RemoveAttachment`, `ImportResources` (copiar de biblioteca u obra),
`UpdateFromLibrary`. Todos van dentro de `Batch` cuando son en lote.

### 9.3 Biblioteca: puerto y adaptador

- `neodapus-app::ports::LibraryStore`: `open_read_only(path)`,
  `open_for_write(path)`, `create(path, name)`, `search(query)`,
  `resources(ids)`, `write_changes(batch)`. Implementado en `neodapus-store`
  sobre el mismo esquema.
- Ruta de la biblioteca activa: en `Prefs` (almacenamiento de eframe, como
  las obras recientes). Lista de bibliotecas conocidas: también en `Prefs`.
- La obra guarda en `resource_origin` el `file_uid` de la biblioteca, no la
  ruta: si el archivo se mueve, se vuelve a encontrar por su identidad.

### 9.4 Índice de usos (puente hacia M1.3)

```rust
// Diseño, no código aplicado.
pub enum UseSite { MatrixComponent { matrix: ResourceId }, ConceptMatrix { node: NodeId }, Version { version: VersionId } }
pub struct ResourceUse { pub site: UseSite, pub quantity: Option<Quantity>, pub amount: Option<Money>, pub historical: bool }
pub trait UsageSource { fn uses(&self, doc: &ProjectDocument, id: ResourceId) -> Vec<ResourceUse>; }
```

En M1.2 el índice no tiene fuentes (todo devuelve «sin usos»). M1.3 registra
la fuente de matrices y conceptos; la baja segura, la homologación, la
depuración y el panel «Dónde se usa» ya funcionan sin tocar M1.2. Las pruebas
de M1.2 usan una fuente de prueba para verificar el bloqueo de baja y el
movimiento de usos al homologar.

### 9.5 Reutilización de lo que ya existe

| Ya existe (M1.0–M1.1) | Se reutiliza para |
|---|---|
| `ResourceKind` con 8 tipos y claves guardadas | Las ocho naturalezas (§4.1) |
| `ResourceCatalog::from_items` con validación de ids | Base de la carga ampliada |
| Validación estricta de números y fechas (D‑020, D‑021, D‑026, D‑036) | Todos los campos numéricos nuevos |
| `search::normalize`/`matches` | F5 y duplicados |
| Filtros por columna (D‑035), orden y selección de la vista de catálogo | Vistas de catálogo |
| Campos personalizados y motor de fórmulas (D‑031), «Importar campos» (D‑008) | Campos del catálogo |
| Pegado con asistente y lectura de celdas de Excel (D‑038) | Pegar recursos |
| Historial de deshacer/rehacer y comandos atómicos (D‑004) | Todas las operaciones |
| Guardado incremental con marca (D‑033) y recuperación probada (D‑037) | Tablas nuevas |
| Respaldo `.zip` con límites (D‑044, D‑046) | Las obras con adjuntos (límite por obra de 2 GB vigente) |
| Registro de vistas con etapa (`views.rs`) | Vistas nuevas y la de familias ya registrada |
| Recorrido automático y prueba de uso del ejecutable (D‑024, D‑039) | Aceptación de la interfaz |

### 9.6 Integración con el resto

| Con | Cómo |
|---|---|
| Obras | El catálogo sigue dentro del archivo; «Importar parámetros de otra obra» (D‑042) no copia recursos (sin cambio) |
| Hoja de presupuesto | M1.2 no la toca. En M1.3 un concepto con matriz apunta a un `ResourceId` de tipo matriz |
| Conceptos y matrices (M1.3) | M1.3 agrega `matrix_component (matrix_id, resource_id, quantity, …)` y se registra en `UsageSource` |
| Versiones (M1.1) | Sin cambio en M1.2. **Dependencia para M1.3**: guardar en la versión los recursos y matrices usados (tablas `version_resource`, `version_component`) para que su desglose no dependa del catálogo actual |
| Historial de precios | Base de «Actualizar precios» de M1.9 y de escalatorias de M2 |
| Proveedores | M3 (compras) podrá extenderlos; M1.2 no modela compras |
| Mano de obra (M1.4) | Migración propia que agrega a `resource_labor` el FSR y sus datos |
| Equipo (M1.5) | Migración propia para el análisis de costo horario |
| MCP (por decidir) | Los comandos de `neodapus-app` son los mismos que usaría el servidor |

---

## 10. División de entregas M1.2.1 a M1.2.8

Cambio respecto a la propuesta original: la **biblioteca de referencia** se
junta con F5 en M1.2.4, porque en M1.2 el F5 busca en la biblioteca y en
otras obras; sin eso no hay nada que insertar. El resto conserva el orden.

| Entrega | Nombre |
|---|---|
| M1.2.1 | Modelo de datos, migración 5 y compatibilidad |
| M1.2.2 | Ficha, alta, edición, baja segura y estado de recursos |
| M1.2.3 | Familias y subfamilias, vista Todos, búsqueda y filtros, pegar desde Excel |
| M1.2.4 | Biblioteca de referencia y buscador F5 |
| M1.2.5 | Proveedores, historial de precios y cotizaciones |
| M1.2.6 | Duplicados, homologación, depuración y consulta de utilización |
| M1.2.7 | Adjuntos y campos personalizados del catálogo |
| M1.2.8 | Integración, prueba con catálogo real, estabilización y documentación |

Cada entrega termina con: `fmt`, `clippy -D warnings`, todas las pruebas,
recorrido automático y prueba de uso del ejecutable en verde en la CI de
Linux y Windows; bitácora actualizada; capturas nuevas; y la revisión de
Antonio antes de la siguiente.

### M1.2.1 · Modelo de datos, migración 5 y compatibilidad

- **Objetivo:** que la obra pueda guardar todo lo de M1.2 sin romper nada.
- **Incluye:** tipos de dominio de §8.1 con sus validaciones; migración 5;
  lectura/escritura completa e incremental de todas las tablas; pasos de
  migración en código (§8.5); verificación al abrir (RN‑04, RN‑22); `uid`.
- **Depende de:** aprobación de DP‑1, DP‑2, DP‑4, DP‑5, DP‑8.
- **Afecta:** `domain/resource.rs` (y módulos nuevos), `store/migrations.rs`,
  `store/sqlite.rs`, `store/incremental.rs`, `app/document.rs`.
- **Riesgos:** migración de familias de texto; guardado incremental con tablas
  relacionadas (orden por llaves foráneas).
- **Aceptación:**
  - obras de esquema 1 a 4 (archivos de prueba guardados en el repositorio)
    abren con los mismos recursos y el mismo costo directo al centavo;
  - ida y vuelta (guardar y abrir) sin pérdida para cada tabla nueva, con
    valores límite (12 decimales, 10¹² − 1, textos de longitud máxima);
  - una obra con claves repetidas abre y las reporta;
  - corte a mitad del guardado (prueba de D‑037 extendida) deja el archivo
    anterior intacto.
- **Terminada cuando:** las pruebas pasan en Linux y Windows y la interfaz no
  cambió (la vista sigue siendo de consulta).

### M1.2.2 · Ficha, alta, edición, baja segura y estado

- **Objetivo:** capturar y mantener recursos de los ocho tipos.
- **Incluye:** ventana de ficha (§7.3) por tipo con subtipos; alta desde la
  vista (Insert) y desde Todos con selección de tipo; edición en celda y en
  ficha; baja con política RN‑33 (usando una fuente de usos de prueba);
  activar/desactivar; convertir de tipo; deshacer de todo; costo en segunda
  moneda y costo base.
- **Depende de:** M1.2.1; DP‑3, DP‑10, DP‑14, DP‑15.
- **Afecta:** `app/command.rs`, nuevo `app/resources.rs`, `desktop/views/
  catalog.rs`, nuevo `desktop/dialogs/resource.rs`, `desktop/shell/ribbon.rs`.
- **Riesgos:** validación inconsistente entre ficha y celda (se valida en un
  solo lugar, en el dominio, como en M1.1).
- **Aceptación:** alta, edición y baja de un recurso de cada tipo y subtipo
  con todas las validaciones de RN‑02 a RN‑14 cubiertas por pruebas; la clave
  repetida se rechaza en alta, edición en celda, ficha y renombrar; la baja de
  un recurso con un uso de prueba se bloquea y ofrece desactivar o reemplazar;
  deshacer y rehacer de cada operación; persistencia tras cerrar y abrir.
- **Terminada cuando:** el recorrido automático crea, edita, desactiva y
  elimina recursos de los ocho tipos y verifica el efecto.

### M1.2.3 · Familias, vista Todos, búsqueda y filtros, pegar

- **Objetivo:** clasificar y encontrar dentro de la obra.
- **Incluye:** vista Familias y subfamilias (§7.4) con todas sus operaciones
  (RN‑15 a RN‑20); cambiar familia en lote [D p. 119]; vista Todos los insumos
  completa; filtros por familia y subfamilia; búsqueda en la vista; agrupar;
  columnas configurables por catálogo; copiar con encabezados y pegar desde
  Excel creando o actualizando recursos por clave [D p. 60].
- **Depende de:** M1.2.2.
- **Afecta:** `desktop/views/catalog.rs`, nuevo `desktop/views/families.rs`,
  `app/clipboard.rs`, `app/filters.rs`.
- **Riesgos:** pegado ambiguo (clave existente de otro tipo): se muestra en el
  asistente y no se aplica sin confirmar.
- **Aceptación:** eliminar una familia con recursos los mueve a la elegida o a
  «Sin familia» y se puede deshacer; pegar 1 000 renglones de Excel crea o
  actualiza en un solo comando y reporta cuántos de cada cosa; filtros
  combinados dan los mismos resultados que una consulta de referencia en la
  prueba.
- **Terminada cuando:** el recorrido automático clasifica, filtra, pega y
  deshace.

### M1.2.4 · Biblioteca de referencia y buscador F5

- **Objetivo:** reutilizar recursos entre obras sin perder la autonomía de
  cada obra.
- **Incluye:** crear, abrir, cambiar y editar bibliotecas; copiar a la obra
  con liga de origen; «Enviar a la biblioteca» con vista previa; «Comparar con
  la biblioteca» y actualizar con historial; buscador F5 en los contextos de
  M1.2 (§6.4) con todos sus parámetros y teclado; buscar también en otras
  obras en solo lectura; alta por clave que encuentra la clave en la
  biblioteca (§6.1).
- **Depende de:** M1.2.3; DP‑1, DP‑2, DP‑9.
- **Afecta:** `app/ports.rs`, nuevo `app/library_catalog.rs`, nuevo
  `store/library.rs`, nuevo `desktop/dialogs/resource_search.rs`, `desktop/
  app.rs` (tecla F5), `desktop/views/` (vista Biblioteca).
- **Riesgos:** biblioteca movida o de una versión futura; búsqueda lenta en
  bibliotecas grandes; escritura en dos archivos (RN‑52).
- **Aceptación:** una biblioteca de prueba con 50 000 recursos responde una
  búsqueda en menos de 200 ms (medido en la CI); copiar 200 recursos de la
  biblioteca deja 200 ligas de origen y no cambia la biblioteca; cambiar
  precios en la biblioteca no cambia la obra; «Comparar» detecta exactamente
  los cambiados; F5 en una vista que no es de recursos sigue haciendo la
  búsqueda global de antes; todo el buscador se usa sin ratón (prueba de uso
  con teclas reales).
- **Terminada cuando:** se cumple lo anterior en Linux y Windows.

### M1.2.5 · Proveedores, historial de precios y cotizaciones

- **Objetivo:** saber de dónde sale cada precio y cuándo cambió.
- **Incluye:** catálogo de proveedores; historial (RN‑21 a RN‑25) visible en
  la ficha y en el panel; cotizaciones con renglones y F5; precio comparable
  con factor de unidad; vigente y vencida; comparativo; aplicar como vigente
  (uno o el menor de cada recurso).
- **Depende de:** M1.2.4 (F5); DP‑12.
- **Afecta:** nuevos `domain/quote.rs`, `domain/price.rs`, `app/quotes.rs`,
  `desktop/views/suppliers.rs`, `desktop/views/quotes.rs`.
- **Riesgos:** confusión de IVA y unidades (por eso precio sin IVA
  obligatorio y factor explícito).
- **Aceptación:** con un caso preparado (3 proveedores, 10 recursos, unidades
  distintas), el comparativo da los mínimos esperados al centavo; aplicar deja
  el historial correcto y deshacer lo quita; un proveedor con cotizaciones no
  se puede borrar; el historial de una obra migrada tiene un registro inicial
  por recurso.
- **Terminada cuando:** lo anterior y el recorrido automático capturan una
  cotización y la aplican.

### M1.2.6 · Duplicados, homologación, depuración y utilización

- **Objetivo:** catálogos limpios sin perder información.
- **Incluye:** «Duplicados posibles» con los cinco criterios (§6.6);
  homologar con vista previa y RN‑37 a RN‑40; deshacer homologación; depurar
  catálogo (RN‑34) y depurar homologados; panel «Dónde se usa» con el índice
  de usos (§9.4).
- **Depende de:** M1.2.5; DP‑6, DP‑15.
- **Afecta:** nuevos `app/merge.rs`, `app/usage.rs`, `calc/similarity.rs`,
  diálogos de homologar y depurar.
- **Riesgos:** falsos positivos de semejanza (solo se proponen); homologación
  que deje datos inconsistentes (se valida antes y se prueba con la fuente de
  usos de prueba).
- **Aceptación:** con un catálogo preparado de 500 recursos y 40 duplicados
  sembrados, el detector encuentra los 40 y ningún grupo junta tipos o
  unidades distintos; homologar mueve todos los usos de prueba al destino, deja
  a los orígenes con su historial y se deshace dejando todo como estaba
  (comparación completa del documento); intentar homologar unidades distintas
  se bloquea con mensaje.
- **Terminada cuando:** lo anterior en la CI y en el recorrido automático.

### M1.2.7 · Adjuntos y campos personalizados del catálogo

- **Objetivo:** documentar recursos y extender su ficha.
- **Incluye:** adjuntar, listar, abrir, quitar (RN‑41 a RN‑44); campos del
  catálogo (RN‑45 a RN‑49) con columnas en las vistas; importar campos desde
  otra obra o desde la biblioteca.
- **Depende de:** M1.2.6; DP‑7.
- **Afecta:** `store` (blobs por partes), nuevos `app/attachments.rs`,
  `app/resource_fields.rs`, `calc/custom.rs` (variables de recurso).
- **Riesgos:** tamaño del archivo; abrir archivos externos con seguridad.
- **Aceptación:** un adjunto de 25 MB se guarda, se respalda en `.zip`, se
  restaura y se abre idéntico byte a byte; uno de 26 MB se rechaza; una
  extensión ejecutable se rechaza; un adjunto no guardado desaparece al cerrar
  sin guardar; un campo calculado del catálogo se evalúa y su borrado se
  deshace con sus valores.
- **Terminada cuando:** lo anterior en Linux y Windows.

### M1.2.8 · Integración, prueba con catálogo real y estabilización

- **Objetivo:** cerrar M1.2.
- **Incluye:** auditoría general como las de M1.0 y M1.1; prueba de aceptación
  con un catálogo real de JADA (datos privados fuera del repositorio, como
  D‑040); documentos (`ENTREGA_M1.2.md`, `UI_UX_M1.md` §7, `ARCHITECTURE.md`
  §7, bitácora); recorrido automático y prueba de uso completos; revisión de
  rendimiento.
- **Depende de:** M1.2.1 a M1.2.7; DP‑13 (los datos).
- **Aceptación:** §15.

---

## 11. Estrategia de pruebas

### 11.1 Niveles

| Nivel | Qué cubre | Dónde |
|---|---|---|
| Unitarias del dominio | Validaciones RN‑02 a RN‑49, normalización, invariantes | `neodapus-domain` |
| Cálculo | Costo base, precio comparable, semejanza, campos calculados | `neodapus-calc` |
| Comandos | Cada comando y su inverso; lotes atómicos; deshacer después de guardar | `neodapus-app` |
| Persistencia | Ida y vuelta, migraciones 1→5, datos corruptos, corte a mitad del guardado | `neodapus-store` |
| Propiedades | Aplicar un comando y deshacerlo deja el documento igual (secuencias aleatorias con semilla fija, sin dependencia nueva) | `neodapus-app` |
| Interfaz | Recorrido automático `--screenshot` con verificación de efectos | CI Linux |
| Ejecutable | `--prueba-de-uso` con teclas reales, portapapeles y archivos | CI Linux y Windows |
| Aceptación | Catálogo real de JADA (privado) | Manual + prueba ignorada con variable de entorno |

### 11.2 Casos, incluidos los límite

| Tema | Casos |
|---|---|
| Alta y edición | cada tipo y subtipo; clave vacía, con espacios, con salto de línea, de 31 caracteres; descripción vacía; unidad vacía; costo negativo, 10¹², 13 decimales; fecha ilegible, futura |
| Claves duplicadas | igual con distinta mayúscula o acento; entre tipos distintos; al pegar; al copiar de biblioteca; al renombrar; obra antigua con repetidas |
| Referencias activas | baja con uso de prueba bloqueada; desactivar con uso; convertir de tipo con uso bloqueado |
| Familias | dos niveles; nombre repetido entre hermanos sí bloquea, entre familias distintas no; eliminar con recursos; fusionar; deshacer |
| Búsqueda y filtros | todas/alguna palabra; al inicio/cualquier lugar; acentos; texto vacío; 50 000 recursos; fuente que desaparece a mitad |
| Inserción | copiar de biblioteca con clave ya existente en la obra (ofrece comparar, no duplica); familia que no existe en la obra (se crea); campos que no existen (se ofrecen) |
| Historial | cada origen; invariante RN‑22 roto en archivo (se corrige con aviso); deshacer quita el registro |
| Cotizaciones | factor 0 o negativo rechazado; unidad distinta con factor; vencida; moneda secundaria sin tipo de cambio en la obra |
| Homologación | tipos distintos; unidades distintas; origen = destino; origen ya homologado; deshacer completo |
| Referencias históricas | homologar y eliminar no cambian versiones congeladas (comparación del árbol de versiones antes y después) |
| Adjuntos | 0 bytes; 25 MB exactos; 26 MB; nombre con caracteres no válidos en Windows; ejecutable; respaldo y restauración |
| Campos | nombre que choca con un campo fijo; fórmula con ciclo; fórmula con campo inexistente; borrar campo con valores |
| Persistencia | cerrar y abrir tras cada operación; migración en memoria sin tocar el archivo hasta guardar |
| Migraciones | archivos de esquema 1, 2, 3 y 4 de prueba; archivo de esquema 6 (futuro) rechazado como hoy |
| Recuperación | corte del proceso durante el guardado de muchos registros y de un adjunto grande |
| Integración M1.1 | el Mini Súper abre y cuadra al centavo con el precio provisional de IL‑01 (sin cambiarlo); las versiones, campos de la hoja y respaldos funcionan igual |
| Compatibilidad M1.3 | la fuente de usos de prueba simula componentes de matriz: baja bloqueada, homologación que mueve usos, panel con cantidades |

### 11.3 Prueba de aceptación con datos reales

Igual que en M1.1 (D‑040): un catálogo real de recursos de JADA, que
Antonio elija, guardado en `/mnt/project-files/neodapus-privado/` y fuera del
repositorio público. Se verifica: importación por pegado sin pérdidas, número
de recursos por tipo, familias, búsqueda de 20 recursos que Antonio indique,
y homologación de los duplicados que él confirme.

---

## 12. Matriz de trazabilidad

Grupo: **D** documentado · **R** deducido · **P** propuesta NEODAPUS.
Páginas impresas del manual de OPUS 2016 salvo «folleto».

| # | Funcionalidad o requisito | Referencia del manual (página) | Comportamiento documentado en OPUS | Propuesta NEODAPUS | Criterio de aceptación | Grupo |
|---|---|---|---|---|---|---|
| T01 | Catálogos por naturaleza dentro de la obra | 60 | Los recursos se guardan en su catálogo al crearse | Igual: catálogo en el archivo de la obra | Obra con recursos abre, guarda y vuelve a abrir sin pérdida | D |
| T02 | Ocho naturalezas | 57–58, 30 | Material, MO, herramienta, equipo, matriz, auxiliar, flete, trabajo | Las mismas ocho (`ResourceKind`) | Prueba de alta de cada tipo | D |
| T03 | Simple o compuesto | 56, 71, 75, 82 | Casilla «insumo compuesto»; herramienta no; matriz siempre | Igual; composición en M1.3 | Validación: herramienta compuesta se rechaza; matriz siempre compuesta | D |
| T04 | Subtipos | 72, 76, 77, 86 | Material consumo/permanente; herramienta de mano/seguridad; equipo horario/renta; trabajo subcontrato/acarreo/destajo | Subtipo estructurado | Equipo y trabajo sin subtipo se rechazan | D |
| T05 | «Básicos» | (no aparece) | No es tipo; se resuelve con auxiliares o compuestos | Auxiliares con ayuda «básicos» (DP‑3) | Vista Auxiliares los admite; no hay noveno tipo | R/P |
| T06 | «Subcontratos» | 86 | Subtipo de trabajo | Filtro rápido en Trabajos | Filtrar subcontratos da solo esos | D/P |
| T07 | «Conceptos de referencia» | 81, 146–147 | Catálogo de matrices y catálogo de referencia | Matrices en la biblioteca (M1.3) | Biblioteca admite tipo matriz | R/P |
| T08 | Recursos porcentuales | 95, 75 | Unidad `(%)mo`, `(%)m`, `(%)e`, `(%)he`; costo = total de la base, cantidad = fracción | `percent_base` estructurado | Se capturan, se guardan y se muestran con esa unidad; un compuesto porcentual se rechaza | D |
| T09 | Campos comunes de la ficha | 71–86 | Clave, tipo, compuesto, unidad, fecha, clave de usuario, familia, subfamilia, costos, descripción, datos adicionales | Anexo B | Prueba de ida y vuelta de cada campo | D |
| T10 | Campos particulares | 72, 74, 76, 78, 86 | Por tipo (marca, propiedad, placas, tipo de trabajo…) | Tablas por tipo | Prueba de cada tabla | D |
| T11 | Costo en dos monedas y costo base | 46–48, 71 | Costo M.N., M.E. y base convertida | `cost`, `cost_secondary`, base calculada | Base = principal + secundaria × TC al centavo | D/P (DP‑10) |
| T12 | Fórmulas de costo por naturaleza y por recurso | 71–86 | Fórmulas que sustituyen la general | No en M1.2 (DP‑11) | — | D (diferido) |
| T13 | Índices 1–6 | 71–86 | Numéricos para fórmulas | Campos personalizados del catálogo | — | D/P |
| T14 | Alta en la vista y en Todos | 61 | En Todos pide el tipo | Igual | Recorrido: alta desde Todos pide tipo | D |
| T15 | Alta por clave con catálogo de referencia | 54 | Busca en la obra, luego en referencia, luego alta | Igual con la biblioteca | Clave existente en biblioteca ofrece copiar | D |
| T16 | Modificar con la misma ventana | 62 | Ventanas idénticas | Una ficha para alta y edición | Prueba de interfaz | D |
| T17 | Eliminar con confirmación | 62 | Borra con aviso | Confirmación con conteos; bloqueo si hay usos | Baja con uso de prueba bloqueada | D + P |
| T18 | Clave única | 54, 119 | Se busca la clave sin pedir tipo | Única en toda la obra (DP‑4) | Repetición rechazada en todas las rutas | R |
| T19 | Copiar y pegar con Excel | 60 | Copiar renglones; pegar da de alta; sin clave actualiza columnas adyacentes; en Todos pide el tipo; columnas en orden | Asistente de M1.1; crea, o actualiza si la clave ya existe (propio) | 1 000 renglones en un comando | D/R/P |
| T20 | F5 sensible al contexto | 62 | Comportamiento según desde dónde se llama | Tabla de contextos §6.4 | Prueba por contexto | D |
| T21 | Parámetros de F5 | 63–64 | Campo, posición, todas/alguna, catálogos a consultar | Igual + filtros por tipo y familia | Prueba de cada combinación | D + P |
| T22 | Resultados de F5 | 64 | Ordenar, filtrar, columna Proyecto, arrastrar, selección múltiple | Igual, columna «Fuente» | Prueba de uso con teclado | D |
| T23 | Transferencias desde la hoja | 64 | Agregar, reemplazar matriz, reemplazar matriz+descr.+unidad | M1.3 | — | D (M1.3) |
| T24 | Componentes de una matriz encontrada | 64, 10 | Pasar componentes al desglose | M1.3 | — | D (M1.3) |
| T25 | Búsqueda en la vista | 66 | Columna, dato, al inicio o dentro | Búsqueda y filtros de M1.1 | Prueba de filtros | D |
| T26 | Agrupar, ordenar, filtros automáticos y editor | 66–70 | Agrupar por columnas, orden múltiple, filtros con operadores | Reutilizar filtros D‑035 y agrupar por familia/tipo/proveedor | Prueba de interfaz | D |
| T27 | Familias de dos niveles | 116 | Familia y subfamilia; ventana propia | Igual + árbol | No se crea un tercer nivel | D |
| T28 | Eliminar familia | 116 | Elimina familia y subfamilias | Pide destino de los recursos | Recursos nunca se borran | D + P |
| T29 | Cambiar familia en lote | 119 | Dos listas para los seleccionados | Igual + arrastrar al árbol | Un comando, se deshace | D |
| T30 | Depurar catálogo | 117 | Quita los no usados en la hoja | Con lista revisable y confirmación | No elimina recursos con usos de prueba | D |
| T31 | Homologar claves | 117–118 | Marcar semejantes, elegir el que se conserva, sustituye en todos lados; advierte unidades | Vista previa, bloqueo por unidad/tipo, conserva historial, se deshace | Caso de 40 duplicados | D + P |
| T32 | Duplicados posibles | (no documentado) | — | Cinco criterios explicados | Detector sin falsos grupos entre tipos | P |
| T33 | Insertar componente en varias matrices | 118–119 | Inserta un recurso en las matrices de los tipos elegidos | M1.3 | — | D (M1.3) |
| T34 | Matrices donde se usa | 120, 10 | Lista con cantidad, rendimiento, total; navegar; editar desde 2016 | Panel con índice de usos; editar en M1.3 | Panel con fuente de prueba | D |
| T35 | Adjuntar archivo | 121 | Documentos de cualquier formato; columna; abrir con su aplicación | Dentro del archivo, con límites y sin ejecutables | Ida y vuelta byte a byte | D + P |
| T36 | Campos personalizados | 35–38, 10; folleto 13 | Campos de usuario con tipo y formato; en equipo; importar de otra obra | Campos del catálogo por tipo o todos | Prueba de ciclo de vida | D |
| T37 | Catálogo de referencia | 146–147 | Obra designada; copia al teclear clave; agregar nuevos automáticamente; mantener precios | Biblioteca de referencia (DP‑1, DP‑2) | Cambiar biblioteca no cambia obra | D + P |
| T38 | Sincronización con vista previa | folleto 20 | Contratistas en doble vía mostrando los modificados | Comparar/enviar con vista previa | Comparar detecta exactamente los cambiados | D (otro módulo) + P |
| T39 | Una fecha por recurso | 71 | Fecha de creación o actualización | Fecha del precio vigente | Fecha obligatoria con costo | D |
| T40 | Historial de precios | (no documentado) | — | `price_record` con origen | Invariante RN‑22 | P |
| T41 | Proveedor | 72, 78 | Texto en material y equipo | Catálogo de proveedores referido desde la ficha | Un proveedor con cotizaciones no se borra; la ficha lo referencia | D + P |
| T42 | Cotizaciones y comparativo | folleto 26 (Módulo 3) | En OPUS 27 están en Compras | Cotizaciones ligeras en M1.2 | Comparativo al centavo | P |
| T43 | Activo/inactivo | (no documentado) | — | Estado del recurso | Inactivo fuera de F5 por omisión | P |
| T44 | Actualizar precios en masa | 241–243 | Por familia/selección/todos, %, desde otra obra | M1.9 (ya en roadmap) | — | D (M1.9) |
| T45 | Unidad igual entre concepto y matriz | 59 | Estrictamente igual | Regla para M1.3; homologación exige misma unidad | Bloqueo por unidad en homologación | D/R |
| T46 | Decimales de insumos y matrices | 44 | Parámetros de la obra | Se muestra con los de la obra; se guarda exacto | Ida y vuelta de 12 decimales | D |
| T47 | Clave de usuario | 71 | Clave alterna para estandarizar | Opcional, buscable | F5 por clave de usuario | D |
| T48 | Peso e índice INEGI | 72 | Peso para explosión; INEGI para escalatorias | Se capturan; uso en M1.3 y M2 | Ida y vuelta | D |

---

## 13. Riesgos técnicos

| # | Riesgo | Probabilidad / impacto | Mitigación |
|---|---|---|---|
| R1 | Guardado incremental con muchas tablas relacionadas y orden de llaves foráneas | Media / alto | Extender `write_changes` con el mismo orden (altas en preorden, bajas al revés); pruebas de corte (D‑037) |
| R2 | Migración de familias de texto con variantes («Cemento», «cemento ») | Alta / bajo | Normalizar y unir; reportar cuántas se unieron |
| R3 | Obras antiguas con claves repetidas | Media / medio | RN‑04: abrir con advertencia; sin índice único en la base |
| R4 | Tamaño del archivo por adjuntos; respaldo `.zip` lento | Media / medio | Límites RN‑42; blobs leídos solo al abrir el adjunto; límite de 2 GB por obra del `.zip` vigente |
| R5 | Rendimiento de F5 y de las vistas con 50 000 recursos | Media / alto | Índice en memoria; tablas virtualizadas de egui; medición en CI; FTS5 si hace falta |
| R6 | Escritura en dos archivos (obra y biblioteca) | Baja / medio | RN‑52: transacciones separadas, mensajes claros |
| R7 | Biblioteca movida, borrada o de una versión futura | Media / bajo | `file_uid`; abrir en solo lectura; ligas marcadas «no disponible» |
| R8 | Homologación que deje matrices inconsistentes en M1.3 | Media / alto | Bloqueo por tipo y unidad; vista previa; deshacer; pruebas con fuente de usos |
| R9 | Cambiar F5 rompe la costumbre aprobada de M1.1 | Baja / bajo | DP‑9; F5 global se conserva fuera de vistas de recursos |
| R10 | Diseñar de más para M1.3–M1.5 | Media / medio | Solo se deja el índice de usos y las tablas por tipo; los motores van en su etapa con migración propia |
| R11 | Abrir adjuntos ejecuta programas externos | Baja / alto | Lista de extensiones prohibidas; copia temporal; abrir con la aplicación del sistema, nunca ejecutar |
| R12 | Interpretación del manual sin las pantallas | Media / medio | Marcado D/R/P; revisar con el PDF original las pantallas de §0.2 |
| R13 | Dependencia nueva para `uid` | Baja / bajo | DP‑8: `uuid` ya está en `Cargo.lock` como dependencia transitiva |

---

## 14. Decisiones pendientes y recomendaciones

Ninguna se implementa sin la aprobación de Antonio.

| # | Decisión | Opciones | Recomiendo | Por qué |
|---|---|---|---|---|
| DP‑1 | Catálogos globales, por obra o ambos | A por obra · B global · C híbrido | **C** | Obra autónoma y portátil (D‑002), precios históricos seguros, reutilización real; es lo que hace OPUS con su catálogo de referencia [D p. 146] |
| DP‑2 | Forma de la biblioteca | a) archivo `.neodapus` marcado como biblioteca, mismo esquema · b) formato y extensión propios · c) cualquier obra puede ser biblioteca | **a**, con extensión propia para distinguirla en el explorador (p. ej. `.neodapus-bib`, por decidir) | Un solo código de persistencia; OPUS usa una obra como referencia [D p. 146]; la extensión evita abrir una biblioteca como obra por error |
| DP‑3 | Estructura de categorías | a) 8 naturalezas de OPUS con subtipos · b) 8 del encargo (con Básicos, Subcontratos y Conceptos de referencia) · c) 9+ tipos | **a** | Coincide con el manual y con el código; Básicos, Subcontratos y Conceptos de referencia quedan cubiertos (§4.1) sin partir ideas en dos catálogos |
| DP‑4 | Ámbito de la clave única | En toda la obra · por tipo | **En toda la obra** | [R p. 54, 119]; evita ambigüedad al teclear una clave en el desglose (M1.3) |
| DP‑5 | Familias por tipo o compartidas | Compartidas · por tipo | **Compartidas** con filtro por tipo | OPUS tiene un solo catálogo de familias [D p. 116]; si Antonio clasifica distinto por tipo, se cambia a «por tipo» |
| DP‑6 | Homologar con unidades distintas | Bloquear · permitir con factor de conversión | **Bloquear** en M1.2 | El manual advierte el error [D p. 118]; con factor se puede agregar después |
| DP‑7 | Adjuntos | Dentro del archivo · ruta a un archivo externo · carpeta junto a la obra | **Dentro del archivo** con límites | La obra sigue siendo un solo archivo que se respalda y se envía completo |
| DP‑8 | Generar `uid` | Agregar `uuid` como dependencia directa · generar con `getrandom` (ya transitiva) | **`uuid`** (versión ya fijada en `Cargo.lock`, 1.29.3) | No agrega código nuevo al árbol de dependencias |
| DP‑9 | Tecla F5 | F5 contextual en vistas de recursos (global en el resto) · dejar F5 global y usar otra tecla | **F5 contextual** | Es la costumbre de OPUS [D p. 62]; Ctrl+F sigue siendo la búsqueda global |
| DP‑10 | Segunda moneda en M1.2 | Guardar y mostrar costo base en M1.2 · todo en M1.9 | **Guardar y mostrar en M1.2**; presupuesto en dos monedas en M1.9 | La ficha de OPUS la trae siempre [D p. 71]; agregarla después obligaría a otra migración de la ficha |
| DP‑11 | Fórmulas de costo de OPUS | M1.2 · M1.9 · M2 | **No en M1.2**; decidir en M1.9 | Dependen de escalatorias y sobrecostos |
| DP‑12 | IVA en cotizaciones | Solo sin IVA · permitir con IVA y convertir | **Solo sin IVA** con aviso | Evita mezclar; el IVA de la obra puede cambiar |
| DP‑13 | Datos reales para la aceptación | Catálogo de JADA en Excel u otro | Que Antonio elija uno de 300 a 2 000 recursos | El roadmap pide «catálogo real de JADA»; sin datos no se cierra M1.2 |
| DP‑14 | Estado activo/inactivo | Sí · no | **Sí** | Permite retirar recursos sin romper matrices; no existe en OPUS [no documentado] |
| DP‑15 | Recurso sin usos pero con cotizaciones o historial | Eliminar todo con confirmación · obligar a desactivar | **Eliminar con confirmación** que diga cuántos registros se van | Simple y explícito |
| DP‑16 | Revisar contra el `M1.pdf` original | Sí, cuando Antonio lo comparta · no | **Sí** | Las pantallas de F5, homologar, familias, usos y referencia no se pudieron ver |

---

## 15. Criterios generales para aprobar M1.2

M1.2 se aprueba cuando se cumplen **todos**:

1. Las ocho entregas M1.2.1 a M1.2.8 cumplieron sus criterios (§10) y Antonio
   las revisó.
2. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y
   `cargo test --workspace` limpios; CI verde en Linux y Windows en el commit
   de cierre.
3. Recorrido automático y prueba de uso del ejecutable en Windows cubren alta,
   edición, baja bloqueada, familias, F5, biblioteca, cotización, homologación,
   depuración, adjuntos y campos, con código de salida 0.
4. Obras de esquema 1 a 4 abren con el mismo costo directo al centavo; el
   Mini Súper sigue cuadrando con el precio provisional de IL‑01 sin
   cambiarlo.
5. Ningún flujo puede crear una clave repetida, eliminar un recurso con usos
   (probado con la fuente de usos de prueba) ni cambiar una versión
   congelada.
6. Toda operación de §9.2 se deshace y rehace, y un corte durante el guardado
   no corrompe el archivo.
7. La biblioteca de referencia de 50 000 recursos responde F5 en menos de
   200 ms en la CI; una obra no cambia cuando cambia la biblioteca.
8. Aceptación con el catálogo real de JADA (§11.3), con los datos fuera del
   repositorio público.
9. Documentación al día: `ENTREGA_M1.2.md`, `UI_UX_M1.md` §7, `ARCHITECTURE.md`
   §7 (esquema 5), `ROADMAP_M1.md`, bitácora con una entrada por decisión de
   §14 tomada.
10. Antonio aprueba por escrito el cierre.

---

## Anexo A. Estado actual del código que toca M1.2 (`main` en `e7ff9b7`)

| Pieza | Estado | Qué hace falta en M1.2 |
|---|---|---|
| `domain/resource.rs` | `ResourceKind` (8 tipos, claves guardadas `material`…`trabajo`; la variante `Subcontract` se muestra como «Trabajos»); `Resource` con id, tipo, clave, descripción, unidad, familia (texto), costo, fecha; `ResourceCatalog` con ids validados, costo no negativo, ≤12 decimales | Ampliar la ficha, subtipos, estado, validaciones, unicidad de clave |
| Esquema SQLite | Versión 4; tabla `resource` desde la migración 1 con índice `(kind, code)`; sin historial, familias, proveedores, adjuntos ni campos de recurso | Migración 5 (§8.3) |
| `store/incremental.rs` | Recursos: compara colecciones y reescribe los cambiados | Extender a las tablas nuevas |
| `desktop/views/catalog.rs` | Consulta: filtro de texto, orden por columna, selección múltiple; aviso «la captura llega en M1.2» | Vistas completas |
| `app/views.rs` | Vistas registradas con etapa M1.2: Todos los insumos, los ocho catálogos, Familias y subfamilias | Agregar Proveedores, Cotizaciones, Biblioteca |
| `app/search.rs` | Búsqueda global en presupuesto y catálogos, sin mayúsculas ni acentos | Reutilizar en F5 |
| Tecla F5 | Hoy enfoca la búsqueda global (igual que Ctrl+F); el menú contextual de la hoja ya muestra «Insertar insumo (F5)» como acción pendiente | DP‑9 |
| Campos personalizados (M1.1) | Solo para renglones de la hoja (`custom_field`, `node_value`); tipos texto, número, fórmula | Campos propios del catálogo (RN‑45) |
| Versiones (M1.1) | Copia del árbol con PU por concepto; no copian recursos | Sin cambio en M1.2; dependencia para M1.3 (§9.6) |
| Hoja de presupuesto | PU capturado (`price_origin = capturado`); sin liga a recursos | Sin cambio en M1.2 |
| Preferencias globales | `Prefs` en el almacenamiento de eframe (recientes, paneles) | Ruta de la biblioteca activa |

## Anexo B. Campos de la ficha por tipo

«OPUS» indica la página donde aparece el campo; «—» es propuesta propia.

| Campo | Todos | MAT | MO | HER | EQ | AUX | MTZ | FLE | TRA | OPUS | Obligatorio |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Clave | ✓ | | | | | | | | | 71 | Sí |
| Clave de usuario | ✓ | | | | | | | | | 71 | No |
| Descripción | ✓ | | | | | | | | | 71 | Sí |
| Unidad (o porcentual) | ✓ | | | | | | | | | 71, 95 | Sí |
| Familia / subfamilia | ✓ | | | | | | | | | 71, 116 | No |
| Compuesto | | ✓ | ✓ | — | ✓ | ✓ | siempre | ✓ | ✓ | 71–85 | — |
| Costo (moneda principal) | ✓ | | | sin efecto si es % | | | | | | 71, 75 | Sí en simples |
| Costo 2ª moneda | ✓ | | | | | | | | | 71 | No |
| Costo base (calculado) | ✓ | | | | | | | | | 71 | — |
| Fecha del precio | ✓ | | | | | | | | | 71 | Sí con costo |
| Proveedor por omisión | | ✓ | | | ✓ | | | | ✓ | 72, 78 | No |
| Peso (kg/unidad) | ✓ | | | | | | | | | 72 | No |
| Índice INEGI | ✓ | | | | | | | | | 72 | No |
| Especificaciones (comentarios) | ✓ | | | | | | | | | 72 | No |
| Estado (activo/inactivo) | ✓ | | | | | | | | | — | — |
| Tipo de material | | consumo / permanente | | | | | | | | 72 | No |
| Marca, país, origen | | ✓ | | | ✓ | | | | | 72, 78 | No |
| Salario base (= costo) | | | ✓ | | | | | | | 73–74 | Sí |
| FSR, salario real y demás | | | M1.4 | | | | | | | 73–74, 87–94 | — |
| Clase de riesgo IMSS | | | ✓ | | | | | | | — (M1.4 la usa) | No |
| Tipo de factor | | | | de mano / seguridad | | | | | | 76 | No |
| Tipo de equipo | | | | | costo horario / renta | | | | | 77 | Sí |
| Propiedad | | | | | propio / rentado / rentado a compra | | | | | 78 | No |
| Modelo, placas, serie, capacidad, vida útil, uso | | | | | ✓ | | | | | 78 | No |
| Análisis de costo horario | | | | | M1.5 | | | | | 96–115 | — |
| Tipo de trabajo | | | | | | | | | subcontrato / acarreo / destajo | 86 | Sí |
| Alcance | | | | | | | | | ✓ | — | No |
| Composición | | | | | | M1.3 | M1.3 | M1.3 | M1.3 | 62 | — |

Diferencias con la tabla de columnas por tipo que se propuso en
`UI_UX_M1.md` §7.1 (M1.0, sin manual): «desperdicio usual» del material no
está en la ficha de OPUS (el desperdicio va en la matriz, M1.3); «origen/
destino, capacidad y distancia» de fletes no está documentado en la ficha
[D p. 83–84 solo trae los campos comunes] y queda para campos personalizados.
Al implementar M1.2.8 se actualiza §7.1 de ese documento.
