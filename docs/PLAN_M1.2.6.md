# M1.2.6: biblioteca de recursos y F5

> **Estado: construido y cerrado el 26/12/2026** (`CIERRE_M1.2.6.md`, D-159). Antonio aprobó empezar M1.2.6 y resolvió las
> once decisiones ese día. La entrega se hizo en la rama `revision/m1.2.6` y pasó a `main` con su autorización expresa.

Al terminar esta entrega vas a poder guardar tus recursos en una biblioteca propia, buscarlos con F5 desde los catálogos de cualquier obra, copiarlos y poner al día sus precios viendo antes qué cambia.

La referencia funcional es el manual original de OPUS, Módulo 1. Las páginas son las impresas (en el PDF, súmale 2). Cada punto lleva una marca:

- **[D]** Comportamiento documentado en OPUS, con su página.
- **[R]** Requisito técnico para que funcione bien, sin cambiar lo que ve o espera el usuario.
- **[P] aprobado** Regla propia de NEODAPUS que ya aprobaste en `DISEÑO_M1.2.md` o en la bitácora. Se conserva como está.

«Decisión 4» y las parecidas se refieren a la sección 1. Son [P] aprobado, menos la 11, que es [D].

## 1. Decisiones aprobadas

Todas son de Antonio, del 26/12/2026 (bitácora D‑150). El manual no especifica ninguno de estos casos, salvo el 11.

| # | Asunto | Lo que se decidió |
|---|---|---|
| 1 | Editar la biblioteca | Se abre en lugar de la obra, con los catálogos, las operaciones y el deshacer que ya existen. No tiene hoja de presupuesto |
| 2 | Liga de origen | Solo la llevan los recursos copiados de una biblioteca. Lo copiado de otra obra anota en el historial de cuál vino, sin liga |
| 3 | Biblioteca de una versión más nueva | Se rechaza con un aviso claro. No se modifica ni se abre |
| 4 | Clave que ya existe en esa naturaleza | Nunca se crea una repetida. Se muestra el recurso existente y se elige entre conservarlo o actualizar su precio. Su descripción, su unidad y lo demás no se tocan |
| 5 | Proveedor | No se asigna por coincidencia de nombre. Se muestra el de origen y se puede elegir uno que ya exista en el destino. Si no se elige, el recurso queda sin proveedor |
| 6 | Fórmula propia con un importe fijo, entre archivos con distinta moneda de obra | Se advierte que el resultado puede cambiar y se pide confirmarlo antes de copiar. La fórmula no se convierte ni se modifica |
| 7 | Obra antigua sin moneda | Se puede buscar en ella. Para copiar, primero hay que abrirla y configurar su moneda. Nunca se supone |
| 8 | Precio en cero o más viejo | Aviso informativo en la comparación. No bloquea, no desmarca y no cambia lo elegido |
| 9 | Dos archivos de biblioteca con la misma identidad | Se detecta, se muestran los dos archivos y se pide resolverlo. Ninguno se registra ni se descarta solo, y nada se sobrescribe ni se fusiona |
| 10 | Redondeo | La biblioteca muestra sus costos con la precisión habitual de NEODAPUS. Lo copiado usa el redondeo de la obra de destino |
| 11 | Botón «Catálogo» | Entra en M1.2.6, en la caja de alta, junto a la clave. **[D] pág. 61:** abre la búsqueda de F5 en el catálogo desde donde se llamó, o en todos desde Todos, para insertar un recurso existente |

### Decisión 12: la parte del costo que el otro archivo no trae

Es de Antonio, del 26/12/2026 (bitácora D‑151), [P] aprobado. Un recurso puede tener costo en moneda nacional y en extranjera. Al tomar un precio de otro archivo que solo trae una de las dos:

| Caso | La obra | La biblioteca | Qué pasa |
|---|---|---|---|
| Falta la extranjera | $100 + 5 USD | $90 | Se pregunta. Conservar: $90 + 5 USD. Eliminar: $90 + 0 USD |
| Falta la nacional | $100 + 5 USD | 4 USD | Se pregunta. Conservar: $100 + 4 USD. Eliminar: $0 + 4 USD |
| Los dos traen las dos | $100 + 5 USD | $90 + 4 USD | Queda $90 + 4 USD, sin preguntar |
| Solo el otro trae la extranjera | $100 | $90 + 4 USD | Queda $90 + 4 USD, sin preguntar |

Condiciones que puso Antonio:

1. Vale igual en los dos sentidos, de la biblioteca a la obra y de la obra a la biblioteca, y al copiar, comparar y enviar.
2. La pregunta dice qué importe se conservaría y cuál se actualiza. Nada viene elegido.
3. La vista previa enseña completos los precios de origen y de destino antes de confirmar.
4. Cancelar no modifica nada.
5. No se convierten monedas ni se tocan los tipos de cambio.
6. Ningún otro dato del recurso cambia por esta decisión.
7. Cuenta si la parte **existe**, no si es distinta de cero. Un $0.00 escrito es un precio, también los heredados de M1.1: si el otro archivo dice 0 USD, se toma ese cero; si aquí hay 0 USD y allá nada, el cero se queda.

### Decisión 13: el precio de otra unidad no pasa

Es de Antonio, del 26/12/2026 (bitácora D‑154), [P] aprobado: es una decisión propia de NEODAPUS, no una regla del manual de OPUS. Por ejemplo, la obra mide el cable por metro y la biblioteca por kilo.

1. Si las unidades coinciden, el precio se actualiza con las reglas monetarias ya aprobadas.
2. Si son distintas, no cambia ninguna parte del precio, ni la nacional ni la extranjera, y el de destino se conserva completo.
3. La vista previa enseña las dos unidades y explica que la actualización está bloqueada por incompatibilidad.
4. No se puede forzar, tampoco con un comando armado a mano.
5. El bloqueo es de ese recurso. Los demás se actualizan normalmente.
6. No se cambia la descripción, la unidad ni otro dato para resolverlo.

En la comparación, «Marcar todo» y la casilla del recurso tampoco cambian la unidad cuando el precio está bloqueado por ella: el precio de aquí quedaría leído en otra unidad. La unidad se puede marcar a mano, y junto al dato se dice en qué queda, por ejemplo «su precio de $18.50 MXN queda por rollo; hoy es por m» (D‑158). Al comparar otra vez, las unidades ya coinciden y el precio se puede marcar.

Vale igual al copiar, al comparar con la biblioteca y al enviarle. Dos unidades son la misma con el criterio que ya usan las cotizaciones: no cuentan mayúsculas, acentos ni espacios de sobra («PZA» y «pza»). «m2», «m²» y «m 2» son distintas [R].

### Decisión 14: aclaración al filtrar por costo

Es de Antonio, del 26/12/2026 (bitácora D‑156), [P]: una aclaración de interfaz, sin reglas de cálculo nuevas. Cuando las fuentes elegidas en F5 tienen monedas distintas, o alguna no dice la suya, el buscador enseña: «Los costos se filtran por su valor numérico. No se realizan conversiones entre monedas. Los importes de distintas monedas no son directamente comparables». El filtro, sus límites y sus resultados no cambian, y cada resultado conserva su moneda.

### Lo que se precisó al aplicarlas

Son consecuencias directas de esas decisiones o de una regla ya aprobada [R].

- **4 y 2.** Actualizar el precio de un recurso que ya estaba en la obra no le pone liga, porque no se copió. Si ya tenía la liga con ese mismo recurso de la biblioteca, sí se renueva: es la actualización del diseño (§4.2).
- **2.** El historial solo existe si el recurso tiene precio (RN‑21). Uno sin precio copiado de otra obra no tiene dónde anotar de cuál vino, y la vista previa lo dice. Guardarlo en otro lugar pediría cambiar el formato.
- **2.** Enviar a la biblioteca tampoco pone liga en el recurso de la obra. En el historial de la biblioteca queda de qué obra vino.
- **5.** El proveedor no entra en la comparación con la biblioteca: los dos archivos tienen listas distintas y no se inventan equivalencias.
- **6.** Se confirma una vez por copia, y la ventana dice qué recursos son. Si no se confirma, se pueden desmarcar y copiar los demás.
- **9.** Si el archivo registrado ya no está en su lugar y se encuentra otro con la misma identidad, es la misma biblioteca movida. También ahí se pregunta antes de cambiar la ruta.

### Se retiró del plan

- **Copias automáticas de la biblioteca y «Regresar a la copia anterior».** Eran un mecanismo de recuperación nuevo, que no está en el manual ni en el diseño.
- **Pasar el arrastre a M1.3.** El diseño aprobado ya lo tiene como una forma de transferir desde el buscador (§6.4) y así se queda.
- **Copiar con otra clave** cuando la clave ya existe. No está entre las opciones que se aprobaron en la decisión 4.
- **Usar el proveedor de la obra con el mismo nombre.** La decisión 5 lo descarta.

### Cómo se entrega

**Nada se sube a `main`.** Todo M1.2.6, incluido este plan, se queda en `revision/m1.2.6`, que sale de `f380b4d`. Las pruebas de GitHub se lanzan a mano sobre la rama. El merge espera la autorización expresa de Antonio, después de cuatro cosas: la implementación completa, Linux y Windows en verde sobre el mismo commit, la auditoría independiente y su prueba manual.

## 2. Qué entra

El alcance es el del diseño, §10, sin cambios.

| Qué vas a poder hacer | Origen |
|---|---|
| **Bibliotecas.** Crear una, registrar varias, elegir la activa, consultarla y editarla. Si se mueve de carpeta, se busca y se reconoce | [D] págs. 146 y 147: una obra designada como catálogo de referencia, que se puede cambiar por otra. Que sea un archivo propio y haya varias: [P] aprobado, DP‑1 y DP‑2 |
| **F5 en los catálogos.** Abre el buscador con el foco en la lista. En un texto, una celda en edición o una ventana no hace nada nuevo. Ctrl+F no cambia | [D] pág. 62: F5 según el lugar. Las reglas del foco: [P] aprobado, DP‑9 |
| **Buscar en varios lugares.** Biblioteca activa, otras obras y la obra, con la columna «Fuente». La lista de obras tiene las que se han abierto al menos una vez | [D] pág. 65: catálogos a consultar y columna «Proyecto». Que empiece en la biblioteca activa: [P] aprobado, §6.4 |
| **Resultados** que se ordenan por columna y se filtran, con costo y fecha. Se marcan varios | [D] págs. 63 a 65. Ordenar ya existe desde M1.2.4; filtrar los resultados está en el diseño (T27) y faltaba en este plan |
| **Copiar al catálogo** con el botón, Intro, doble clic o arrastrando | [D] págs. 60, 61 y 63: copiar desde otra obra con F5 y transferir a la vista donde se llamó. Arrastrar a un catálogo: [P] aprobado, §6.4; el manual lo describe para la hoja (pág. 64) |
| **Vista previa** antes de copiar, y un solo Ctrl+Z | [P] aprobado, §6.9 y RN‑71 |
| **Alta por clave.** Al teclear una clave nueva, se busca en la obra y luego en la biblioteca, y se ofrece copiarla | [D] pág. 55. Ofrecer en lugar de copiar directo: [P] aprobado, §6.1 |
| **Botón «Catálogo» en la caja de alta.** Abre el mismo buscador, en el catálogo desde donde se llamó. «Agregar recursos» los transfiere a la vista | [D] pág. 61. Decisión 11 |
| **Filtro «precio de hace más de N días»** en el buscador | [P] aprobado, §6.4. No es de OPUS; ver la sección 4 |
| **Comparar y actualizar desde la biblioteca.** Enseña qué cambió en cada recurso ligado; marcas recursos y datos, y confirmas | [P] aprobado, DP‑1 y §4.2. No sustituye a «Actualizar precios» de OPUS; ver la sección 4 |
| **Enviar a la biblioteca** recursos de la obra, con la misma comparación | [P] aprobado, §4.2 |
| **Proponer enviar cada recurso nuevo.** Opción apagada al inicio | [D] págs. 55 y 147: la casilla «Agregar insumos nuevos al catálogo de referencia». Preguntar antes de agregar: [P] aprobado, §4.2 |

### F5 por etapas

La separación ya está aprobada (DP‑9 y §6.4) y no cambia. Lo que falta en una etapa no es un error: es de la siguiente.

| Etapa | Qué hace F5 o el buscador | Manual |
|---|---|---|
| M1.2.4, construida | Buscador en la obra: campo, posición, todas o alguna palabra | Págs. 62 a 65 |
| **M1.2.6** | F5 en los ocho catálogos y en Todos. Busca en la naturaleza desde donde se llama, o en todas desde Todos, y copia al catálogo | Págs. 60, 61 y 63 a 65 |
| M1.3 | F5 en la hoja: buscar matrices, agregar conceptos, reemplazar matriz con o sin descripción y unidad | Págs. 62, 64 y 65 |
| M1.3 | F5 en el desglose: agregar componentes, desglosar un resultado y pasar sus componentes | Págs. 10, 55 y 64 |

Hasta M1.3, F5 en la hoja sigue siendo la búsqueda global de NEODAPUS. Es una diferencia temporal con OPUS que ya estaba aprobada.

### Qué queda fuera

| Función | Etapa |
|---|---|
| Depurar, homologar y «Matrices donde se usa» [D, págs. 117, 118 y 120], y duplicados posibles | M1.2.7 |
| Copiar adjuntos y valores de campos personalizados entre archivos. Si un recurso los trae, la vista previa lo dice | M1.2.8 |
| Todo F5 en la hoja y en el desglose | M1.3 |
| Copiar la composición de una matriz o de un compuesto. Hasta M1.3 solo se copia su ficha con el costo capturado | M1.3 |
| Pegar conceptos en la hoja y que tomen su matriz de la biblioteca [D, pág. 146] | M1.3 |
| Actualizar precios, actualizar fechas y actualizar precios desde Excel [D, págs. 241 a 244] | M1.9 |
| Catálogo en línea ECOSTOS [D, pág. 65] | Fuera de alcance |

## 3. Cómo se copia un recurso

El manual documenta que un recurso se copia desde otra obra con F5 (pág. 60) o desde el catálogo de referencia (págs. 55 y 147). **No detalla qué datos viajan ni cómo se resuelven las diferencias entre los dos archivos.** Lo que sigue es la regla aprobada en el diseño o en la sección 1, o un requisito técnico.

| Dato | Qué pasa al copiar | Origen |
|---|---|---|
| Clave, descripción, unidad, subtipo y datos del tipo | Se copian iguales | [P] aprobado, §4.2 |
| Fórmulas propias e índices | Se copian iguales | [P] aprobado, RN‑28. Con un importe fijo y otra moneda de obra se advierte y se pide confirmar: decisión 6 |
| Costo nacional, costo extranjero y fecha | Se copian iguales, cada uno en su moneda y sin convertir | Dos costos por recurso: [D] págs. 46, 47 y 239. Copiarlos por su moneda: [P] aprobado, §6.9 |
| Monedas que no coinciden | Si la obra no tiene la extranjera que usa el recurso, o la nacional es otra, ese recurso no se copia y la vista previa dice por qué | [P] aprobado, §6.9. El manual no define este caso. No se agrega ningún otro bloqueo: un recurso sin precio no tiene nada que leer en otra moneda y sí se copia |
| Origen que no dice su moneda (obra de M1.1) | Sale en la búsqueda, pero no se copia hasta abrirla y configurar su moneda | [P] aprobado, decisión 7 y D‑072 |
| Tipo de cambio y fórmulas generales | No se copian: manda la obra. La vista previa dice cuándo cambia el costo final | Son configuración de cada proyecto: [D] págs. 237 y 238. [P] aprobado, RN‑28 |
| Familia y subfamilia | Se busca por nombre en la obra y se crea si no existe | [P] aprobado, RN‑33 |
| Proveedor | La vista previa muestra el de origen. Se puede elegir uno activo del destino; si no, queda sin proveedor | [P] aprobado, decisión 5 |
| De dónde vino | De una biblioteca, la liga. De otra obra, una nota en su registro inicial | [P] aprobado, decisión 2 |
| Historial, cotizaciones y homologaciones | Se quedan en su archivo. El recurso empieza con su registro inicial | [P] aprobado, §4.2, §6.1 y RN‑21 |
| Recurso inactivo | Se ve si pides «incluir inactivos», pero no se copia. Un homologado no aparece | [P] aprobado, RN‑49 y D‑086 |
| Clave que ya existe en esa naturaleza | Nunca se crea una repetida. Se enseña el existente junto al de origen, con sus precios. Se conserva, que es lo que viene elegido, o se actualiza su precio | [P] aprobado, RN‑05, §6.4 y decisión 4. Si el origen no trae la parte en una moneda, decisión 12 |
| Precio sin fecha (obra de M1.1) | El buscador dice «sin fecha» y no lo cuenta como reciente. Al copiarlo queda con la fecha del día, y se avisa | [P] aprobado, D‑054 |

### Familias y subfamilias

- **Documentado:** son dos niveles, y la subfamilia depende de su familia [D, págs. 71, 116 y 117]. Se pueden cambiar a uno o varios recursos [D, pág. 119].
- **No documentado:** qué pasa con ellas al copiar un recurso entre obras o desde el catálogo de referencia.
- **Regla vigente:** RN‑33, por nombre. La comparación de nombres es la de RN‑30 y la subfamilia se busca dentro de su familia (RN‑31).
- **Casos que nadie define, solo registrados:** una familia que se renombró en uno de los dos archivos, y dos familias con el mismo nombre y distinto uso. Se aplica RN‑33 tal cual, la vista previa enseña la familia, y no se agrega ninguna correspondencia ni restricción.

### Al comparar y actualizar

- Se muestran las diferencias, marcas qué recursos y qué datos, y confirmas. Lo que no marcas no cambia [P aprobado, §4.2].
- Un precio vacío en el otro archivo no quita el que hay: no hay nada que actualizar, sea el costo obligatorio o no (D‑155).
- La unidad no cambia si el recurso tiene cotizaciones: es el candado de M1.2.5 (D‑137).
- Si el precio de la biblioteca es cero o su fecha es anterior a la de la obra, se avisa. El aviso no cambia lo que marcaste (decisión 8).
- El cambio queda en el historial con origen «biblioteca» (RN‑18), y un Ctrl+Z lo regresa completo (RN‑71).

## 4. Precios y fechas: qué es de OPUS y qué es de NEODAPUS

| Función | Qué dice el manual | Dónde va |
|---|---|---|
| Actualizar precios por familia, selección o todos, con porcentaje en cada moneda | [D] págs. 241 y 242 | M1.9 |
| Copiar precios de otra obra | [D] pág. 242: es una opción de esa misma herramienta | M1.9 |
| Actualizar fechas, con confirmación opcional por recurso | [D] págs. 242 y 243 | M1.9 |
| Actualizar precios desde Excel, por clave y unidad | [D] págs. 243 y 244 | M1.9 |
| Mantener al día los precios del catálogo de referencia | [D] pág. 147: es trabajo del usuario; no describe una herramienta | M1.2.6, al editar la biblioteca |
| Comparar con la biblioteca y actualizar solo lo elegido | No documentado. [P] aprobado, DP‑1 | M1.2.6 |

**Fechas.** OPUS maneja una fecha por recurso, «de creación o actualización» [D, pág. 71], la muestra en los resultados de F5 [D, figuras de la pág. 64] y permite cambiarla [D, págs. 242 y 243]. **No define cuándo un precio es viejo.** El filtro de días es de NEODAPUS y usa la regla que ya tienen los catálogos desde M1.2.5 (D‑142): tú escribes los días, el programa no propone un número y los recursos sin precio se muestran aparte.

## 5. Qué obra, qué biblioteca y hacia dónde

El flujo aprobado se conserva: el encabezado del catálogo ya lleva la biblioteca activa (§7.2), buscar abre las fuentes solo para lectura y escribir en la biblioteca es una operación aparte (§4.2). Para que no haya confusión, cada pantalla debe decir [R]:

| Pantalla | Qué debe verse |
|---|---|
| Ventana principal | El nombre de la obra. Si lo que se edita es una biblioteca, que es una biblioteca y cuál |
| Catálogo | La biblioteca activa, o que no hay ninguna |
| Buscador | La fuente de cada resultado y a qué obra se va a copiar |
| Comparación | Una columna para la obra y otra para la biblioteca, con sus nombres |
| Dos bibliotecas con la misma identidad | Los dos archivos, con su ruta, su nombre, su fecha y cuántos recursos tienen |
| Confirmación | Cuántos recursos, de dónde y hacia dónde. «Copiar 3 a la obra…» o «Enviar 3 a la biblioteca…» |

## 6. Huecos entre el diseño y el programa

Lo revisé en el código y con pruebas en una copia aparte. Todo es [R]: cómo se cumple lo aprobado, sin reglas nuevas.

| Lo que encontré | Qué se hace |
|---|---|
| **Copiar tal cual mezcla los datos y nadie protesta.** Pasé un recurso de una obra a otra: su familia «Eléctrico» quedó como «Plomería», su proveedor pasó a ser otro y 5 dólares se leyeron como 5 euros | La copia pasa por una sola función que no arrastra números internos de otro archivo y aplica las reglas de la sección 3 |
| **Actualizar no renovaría la liga.** El programa ignora una liga nueva al modificar un recurso, así que la siguiente comparación usaría el precio viejo como referencia | Un comando propio cambia los datos y la liga juntos, y los deshace juntos |
| **Los resultados se guardan por número interno,** que se repite entre archivos | Cada resultado lleva su fuente y su identidad |
| **La biblioteca no se puede editar todavía.** Los comandos, Ctrl+Z y las pantallas solo conocen obras | Se adaptan sin cambiar su comportamiento en la obra (decisión 1) |
| **La lista de obras recientes guarda ocho.** El manual lista todas las abiertas al menos una vez [D, pág. 65] | La lista de fuentes se guarda aparte, en tu equipo, sin ese tope |
| **Una biblioteca grande tarda en abrir.** Con 50 000 recursos medí 1.4 s para abrirla y entre 0.02 y 0.04 s para buscar. Agregar muchos de golpe se hace cada vez más lento | Se abre en segundo plano, como pide el diseño (§7.7), y se acelera el alta en bloque |

## 7. Los archivos no cambian de formato

**No hay migración.** La obra se queda en el esquema 8 y la biblioteca en el 3. La liga con la biblioteca, el origen «biblioteca» y la nota del historial ya tienen su lugar desde M1.2.1. Qué bibliotecas tienes registradas y cuál es la activa se guarda en tu equipo, no en la obra.

- Una obra guardada con M1.2.6 abre en M1.2.5 y conserva sus ligas.
- La obra abre y calcula igual aunque borres la biblioteca.
- La versión que se anota en los archivos pasa a 0.1.0-m1.2.6, como en cada entrega (D‑137).
- El tipo de cambio sigue siendo manual (D‑148). Nada de esta entrega usa internet.

## 8. Integridad de los datos

Son requisitos técnicos [R]. No agregan funciones ni cambian el resultado de ninguna operación. Lo que se garantiza es el contenido, no que el archivo físico quede idéntico: SQLite puede escribir en él, por ejemplo, al recuperarse de un corte.

| Situación | Qué se garantiza |
|---|---|
| Cancelar | No se aplica ni se guarda nada. La obra y la biblioteca conservan sus datos, y Ctrl+Z no gana ni pierde pasos |
| Falla al copiar a la obra | Entra todo lo confirmado o nada (RN‑71). La obra guardada no cambia hasta que guardes |
| Falla al escribir la biblioteca | La biblioteca conserva los datos de su último guardado completo y la obra no cambia (RN‑72 y RN‑73) |
| Corte de luz a mitad de un guardado | Al abrir de nuevo están los datos del último guardado completo (D‑037) |
| Otra sesión cambió la biblioteca | No se escribe nada y se dice qué cambió (D‑058) |
| Restaurar un respaldo | Los datos son los que tenía el archivo al respaldarse, y se comprueba que abra (D‑044 y D‑046) |

**Lo que no se promete:** que la obra y la biblioteca se guarden como una sola operación. Son dos archivos (RN‑73). Un envío ya guardado tampoco se regresa con Ctrl+Z desde la obra: se corrige en la biblioteca.

**Respaldos.** OPUS respalda y restaura en .zip cuando el usuario lo pide [D, págs. 140 a 143]. No describe copias automáticas antes de una operación, y este plan no las agrega. El diseño prevé usar el respaldo .zip también con bibliotecas (§9.5), sin decir en qué entrega. M1.2.6 no lo incluye.

## 9. Casos que intentan romperlo

Se escriben antes que el programa, como en M1.2.5. Un segundo cálculo, hecho aparte, dirá qué debió llegar a la obra, también con copias al azar entre archivos distintos. Se pondrán errores a propósito: si uno pasa sin que falle una prueba, falta una prueba.

| Se intenta | Debe pasar |
|---|---|
| Copiar entre archivos donde el mismo número interno es otra familia, otro proveedor u otro recurso | Llega con sus propios datos, comparados uno por uno |
| Obra en dólares y biblioteca en pesos; extranjera distinta, ausente o al revés; mismo dólar con otro tipo de cambio | Se cumple §6.9: el costo exacto en su moneda, o no se copia y se dice por qué. Nunca se convierte |
| Clave repetida en la obra, dos iguales en lo marcado, la misma clave en otra naturaleza, «Ácido» y «acido» | No se crea una repetida ni se cambia el recurso equivocado |
| La misma subfamilia en dos familias distintas; una familia escrita con otros acentos o mayúsculas | Se cumplen RN‑30, RN‑31 y RN‑33 |
| Cambiar la biblioteca con la vista previa abierta | Se detiene y se vuelve a comparar. No se aplica lo que ya no es |
| Dos ventanas enviando a la misma biblioteca | La segunda se rechaza completa y dice qué cambió. No se pierde nada de la primera |
| Biblioteca dañada, vacía, borrada a mitad de la búsqueda, en una carpeta sin permiso, o una obra con la extensión cambiada | Un aviso claro. La obra sigue abierta y sin cambios |
| Una biblioteca del esquema siguiente al del programa | Se rechaza con un aviso claro y el archivo queda igual (decisión 3) |
| Registrar una copia de una biblioteca ya registrada; moverla; que otro archivo ocupe su ruta | Se muestran los dos archivos y no cambia nada hasta que se elija (decisión 9) |
| Mismo proveedor escrito igual en los dos archivos; proveedor elegido que se elimina con la vista previa abierta | No se asigna solo. Si el elegido ya no está, se detiene y se vuelve a comparar (decisión 5) |
| Fórmula «mínimo 60» entre una obra en pesos y otra en dólares, y la misma con la misma moneda | Solo en el primer caso se pide confirmar. La fórmula llega igual (decisión 6) |
| Obra de M1.1 sin moneda, con precios y sin ellos | Se encuentra. No se copia y se dice cómo resolverlo (decisión 7) |
| Clave existente: conservar, actualizar el precio, inactivo o con cotizaciones | Solo cambia el precio y solo si se pidió. Lo demás queda igual, comparado campo por campo (decisión 4) |
| Clave existente con la misma unidad, con otra, y varios a la vez de los dos casos; al copiar, comparar, enviar y con un comando armado a mano | Con otra unidad se conserva el precio completo y se dicen las dos; los demás se actualizan (decisión 13) |
| Compuesto, matriz o equipo de costo horario con precio aquí y sin ninguno en el otro archivo | Se conserva el precio de aquí (D‑155) |
| Filtrar por costo US$60 y $200 MXN | Se comparan 60 y 200, sin convertir, y se aclara (decisión 14) |
| Precio en cero o más viejo, con todo marcado | Se avisa y todo sigue marcado (decisión 8) |
| «Catálogo» desde un catálogo y desde Todos; cancelar la búsqueda con la caja de alta a medio llenar | Busca donde dice la pág. 61. Al cancelar, la caja sigue abierta con lo escrito (decisión 11) |
| Biblioteca de los esquemas 1 y 2 | Abren y se puede buscar en ellas sin guardarles nada |
| Corte de luz o disco lleno a mitad de un envío | Los dos archivos conservan los datos de su último guardado completo |
| Copiar, guardar, deshacer, rehacer, cerrar y abrir en cualquier orden | Se cumplen las reglas de deshacer del diseño (RN‑20 y §9.2), también con las familias que se crearon |
| Un recurso inactivo o con clave repetida heredada | El inactivo no se copia. El repetido no entra repetido a la biblioteca |
| F5 con el foco en la lista, en un filtro, en una celda, en la ficha y con el buscador abierto | Solo abre desde la lista. Se prueba con teclas reales |
| Cancelar en cualquier paso | Se cumple la sección 8 |

## 10. Orden de trabajo

No se pasa a un paso si el anterior tiene defectos críticos o altos abiertos. Los casos de cada flujo se escriben antes que el flujo.

| Paso | Qué se construye | Se da por bueno cuando |
|---|---|---|
| 1. Casos, reglas y segundo cálculo | Los casos de la sección 9, el segundo cálculo independiente y la función única que copia un recurso entre archivos | Los dos cálculos coinciden y se detectan los errores puestos a propósito |
| 2. Bibliotecas | Crear, registrar, seleccionar, localizar una que se movió, consultar y editar | La biblioteca se edita con los mismos catálogos y no se confunde con una obra |
| 3. Buscador F5 | Fuentes, columna «Fuente», filtros, resultados y carga en segundo plano | Da lo mismo que una consulta de referencia, fuente por fuente |
| 4. Copiar | Vista previa, claves que ya existen, alta por clave y botón «Catálogo» | Pasan todos los casos de copia |
| **5. Primera revisión independiente** | Otra sesión intenta romper los pasos 1 a 4. Se corrige junto | Sin defectos críticos ni altos |
| 6. Comparar y actualizar | Comparación con la biblioteca, selección y confirmación | Detecta exactamente lo que cambió y aplica solo lo marcado |
| 7. Enviar | Comparación, confirmación y propuesta de recursos nuevos | Si algo falla, se cumple la sección 8 |
| **8. Revisión final** | Pantallas de 1366 × 768 y 960 × 600, documentos, auditoría independiente y pruebas de aceptación | Linux y Windows pasan sobre el mismo commit final |

Después se entrega la rama para la prueba manual y el dictamen. Ahí se espera la autorización del merge.

Se tocan sobre todo app/ports.rs, app/resource_search.rs, app/command.rs, store/library.rs, desktop/app.rs y dialogs/resource_search.rs. Son nuevos el módulo que copia entre archivos y la vista Biblioteca.

## 11. Cuándo se da por terminada

| Criterio | Origen |
|---|---|
| Con 50 000 recursos, una búsqueda responde en menos de 200 ms en GitHub | Diseño |
| Copiar 200 recursos deja 200 ligas y no cambia la biblioteca | Diseño |
| Cambiar la biblioteca no cambia la obra, y la obra abre y calcula igual con la biblioteca borrada | Diseño |
| «Comparar» detecta exactamente lo que cambió y solo se aplica lo marcado y confirmado | Diseño |
| F5 y Ctrl+F cumplen sus reglas con teclas reales. Un inactivo no se transfiere | Diseño |
| Cada dato copiado coincide con el del segundo cálculo, y ningún importe cambia de moneda en silencio | Agregado, [R] |
| Se cumplen las garantías de la sección 8 | Agregado, [R] |
| Cada pantalla dice la obra, la biblioteca y el destino (sección 5) | Agregado, [R] |
| Abrir una biblioteca grande no congela la ventana | Diseño, §7.7 |
| Las pruebas existentes se conservan, sin quitar ninguna ni reducir su cobertura, y las nuevas cubren cada comportamiento que se construya | Agregado, [R] |
| Las obras de entregas anteriores abren y calculan igual, y el presupuesto de aceptación sigue cuadrando al centavo | Diseño, §15 |

### Qué pruebas tú

Con el .exe de la rama y copias de dos obras: crea una biblioteca, envíale recursos de la primera, abre la segunda, tráelos con F5, cambia un precio en la biblioteca y actualiza. Prueba también el botón «Catálogo» de la caja de alta y registrar una copia de la biblioteca hecha en el Explorador. En Windows interesa además guardar la biblioteca en la carpeta donde de verdad la vas a tener.

## 12. Riesgos que quedan

| Riesgo | Cómo se cuida |
|---|---|
| Una biblioteca en OneDrive o en red, abierta en dos equipos | Dentro del mismo archivo, la segunda sesión se rechaza. Si OneDrive hace dos copias, el programa no puede juntarlas |
| Enviar algo equivocado a la biblioteca | La confirmación dice cuántos, qué y hacia cuál. Se corrige editando la biblioteca |
| Un precio bien copiado pero viejo | La fecha se ve en el buscador y en la vista previa |
| Dos recursos distintos con la misma clave en la obra y en la biblioteca | La comparación enseña las dos descripciones y unidades. Decidir si son el mismo es tuyo |
| Un recurso sin precio copiado de otra obra no deja anotado de cuál vino | El historial empieza con el primer precio (RN‑21). La vista previa lo dice |
| Matrices y compuestos sin su composición | La vista previa lo dice hasta M1.3 |

## 13. Referencias al manual de OPUS, Módulo 1

| Comportamiento documentado | Apartado | Página impresa (PDF) |
|---|---|---|
| Pasar componentes de una matriz al desglose desde F5 | Novedades de la versión | 10 (12) |
| Costo en dos monedas, moneda de la obra y tipo de cambio | 3.1.2.1 | 46 a 48 (48 a 50) |
| Alta por clave: primero la obra, luego el catálogo de referencia, luego la captura | 3.1.3.4 | 55 (57) |
| Los recursos se dan de alta copiándolos desde otra obra con F5 | 3.4 | 60 (62) |
| Caja «Inserción de recurso»: clave, botón «Catálogo», búsqueda en el catálogo desde donde se llama y «Agregar recursos» | 3.4.2 | 61 (63) |
| F5 depende del lugar; desde la hoja busca matrices | 3.4.3.1 | 62 (64) |
| Doble clic transfiere a la vista donde se llamó; se transfieren varios | 3.4.3.1 | 63 (65) |
| Arrastrar a la hoja, desglosar un resultado, opciones de búsqueda | 3.4.3.1 | 64 (66) |
| Obras a consultar, ordenar y filtrar resultados, columna «Proyecto», reemplazar matriz | 3.4.3.1 | 65 (67) |
| Fecha, familia, subfamilia y costos en la ficha del material | 3.4.5.2 | 71 (73) |
| Proveedor como dato del material | 3.4.5.2 | 72 (74) |
| Familias de dos niveles | 3.6.1 | 116 y 117 (118 y 119) |
| Cambiar familia y subfamilia | 3.6.5 | 119 (121) |
| Respaldar y restaurar en .zip a petición del usuario | 3.8.2 | 140 a 143 (142 a 145) |
| Catálogo de referencia: consulta, agregar insumos nuevos y cambiarlo | 3.8.5.1 | 146 y 147 (148 y 149) |
| Presupuestos en dos monedas y fórmulas por naturaleza | 7.3 | 237 a 239 (239 a 241) |
| Actualizar precios, fechas y precios desde Excel | 7.4 | 241 a 244 (243 a 246) |
