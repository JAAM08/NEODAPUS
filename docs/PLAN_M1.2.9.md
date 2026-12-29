# M1.2.9: integración y aceptación con tu catálogo real

> **Estado: aprobado por Antonio el 29/12/2026, con las seis decisiones como se recomiendan (D‑195).** Se construye en la rama `revision/m1.2.9`; `main` sigue en `2cdd725` con M1.2.8 cerrada y se le pregunta al final. El texto que sigue es el del plan que aprobó, en `a0517b8`: donde dice «pendiente» habla de ese momento. Las reglas RN, DP y § están en `docs/DISEÑO_M1.2.md` y las D en `docs/BITACORA.md`; «sección» y «anexo» sin más son de este plan. Lo que cambió en esta revisión está en el anexo E.

M1.2.9 es la última entrega de M1.2. **No agrega funciones**, salvo las tres protecciones que Antonio autorizó después para el paso 5 (D‑196). Comprueba que todo lo construido funciona junto, lo prueba con una lista de precios tuya y deja M1.2 lista para que decidas si la cierras. El formato de los archivos no cambia: obra 9 y biblioteca 4.

La referencia funcional es el manual original de OPUS, Módulo 1. Las páginas son las impresas (en el PDF, súmale 2). Cada punto lleva su marca:

- **[D]** Documentado en el manual.
- **[R]** Deducido de algo documentado.
- **[P]** Decisión o propuesta propia de NEODAPUS. Lo [P] nuevo no se hace sin tu aprobación.
- **[A]** Decisión tuya ya aprobada.

## 1. Tus decisiones

### Cómo están hoy

**Las seis están aprobadas por Antonio desde el 29/12/2026** («Las seis y construye», D‑195). En las seis eligió la opción que se recomendaba.

| # | Asunto | Opción aprobada | Estado | Referencia |
|---|---|---|---|---|
| 1 | Cuál es el catálogo real | 1a: su lista de 49 insumos y sus categorías de mano de obra | Aprobada; la prueba en privado está hecha | D‑195 (1a) |
| 2 | Cuándo se cierra M1.2 | 2a: después de su recorrido en Windows | Aprobada; el recorrido está sin hacer | D‑195 (2a) |
| 3 | Qué búsquedas deben cumplir los 200 ms | 3a: las tres que se miden, por cualquier columna, en Linux y Windows | Aprobada; `MEDICION_M1.2.9.md` | D‑195 (3a) |
| 4 | A qué etapa van los pendientes que no la tienen | 4a: Excel y fórmulas, a M1.9; las pantallas, a una revisión antes de cerrar M1 | Aprobada; `ROADMAP_M1.md` | D‑195 (4a) |
| 5 | Un detalle de los campos de la hoja que falla al renombrar | 5a: corregirlo aquí | Aprobada; corregido | D‑195 (5a) |
| 6 | Carpetas sincronizadas, de red y memorias USB | 6a: dejarlo escrito como algo no probado | Aprobada; escrito en `ENTREGA_M1.2.md`, §8 | D‑195 (6a) |

Las opciones que siguen, también las que no eligió, son las del borrador y no se cambiaron.

### Cómo estaban en el borrador, antes de D‑195

**Registro histórico.** Es el texto del plan que Antonio revisó, en `a0517b8`. Donde dice «pendiente» habla de ese momento, no de hoy.

«Son seis y las seis están pendientes: ninguna está aprobada.» Ninguna la contestan el manual, el diseño ni tus decisiones anteriores. Mi recomendación y la de ChatGPT coinciden en las seis.

| # | Asunto | Recomendación | Estado |
|---|---|---|---|
| 1 | Cuál es el catálogo real | 1a: tu lista de 49 insumos, tus categorías de mano de obra y otra lista tuya si la tienes | Pendiente en el borrador |
| 2 | Cuándo se cierra M1.2 | 2a: después de tu recorrido en Windows, si puedes hacerlo | Pendiente en el borrador |
| 3 | Qué búsquedas deben cumplir los 200 ms | 3a: las tres que se miden, también la que encuentra los 50 000 | Pendiente en el borrador |
| 4 | A qué etapa van los pendientes que no la tienen | 4a: Excel y fórmulas, a M1.9; las pantallas, a una revisión antes de cerrar M1 | Pendiente en el borrador |
| 5 | Un detalle de los campos de la hoja que falla al renombrar | 5a: corregirlo aquí | Pendiente en el borrador |
| 6 | Carpetas sincronizadas, de red y memorias USB | 6a: dejarlo escrito como algo no probado | Pendiente en el borrador |

### Decisión 1. Cuál es el catálogo real

El diseño pide un catálogo real de JADA, del tamaño que tenga, sin mínimo ni máximo (§11.3) [A]. En el proyecto solo está la hoja del Mini Súper, que son conceptos y no recursos. Según la conversación donde armamos aquel presupuesto, en tu computadora tienes `Insumos_MX_importar.xlsx`, con 49 insumos: 44 materiales, 2 equipos y 3 subcontratos. No tengo ese archivo.

- **1a) Esa lista, más tus tres categorías de mano de obra, y otra lista tuya si la tienes. Recomendada.** Es de una obra tuya y alcanza para empezar. Sus precios salieron de internet y 11 son estimados, pero aquí se prueba el programa y no los precios. Lo que no trae (dólares, familias, repetidos, cotizaciones con IVA) se completa con datos inventados, como permite el diseño.
- **1b) Esperar a tener una lista más grande.** Prueba más casos reales, y M1.2.9 se detiene en el paso 4 hasta que llegue.

En las dos, el archivo real no se copia al repositorio público, a GitHub ni a lo que GitHub guarda de cada corrida. No sirven los insumos peruanos que trae IngePresupuestos ni una base comprada: no son tuyos y no se copian.

### Decisión 2. Cuándo se cierra M1.2

Cerraste de M1.2.4 a M1.2.8 con tus pruebas de Windows pendientes. Ya son 44 pasos y ninguno está hecho.

- **2a) Primero tu recorrido y después el cierre. Recomendada, si puedes hacerlo.** Los 44 pasos quedan en 27, en una sola hoja (sección 6). M1.3 pone las matrices encima de estos catálogos: lo que salga mal cuesta menos corregirlo ahora. A cambio, M1.2 y el inicio de M1.3 esperan a que lo hagas.
- **2b) Cierre técnico condicionado.** Si no tienes a la mano la computadora o Excel, eso no detiene M1.3 sin fecha. Revisas lo entregado, apruebas por escrito el cierre técnico, y `docs/ENTREGA_M1.2.md` nombra uno por uno los pasos manuales que quedan sin hacer. Una falla que solo se vea en tu Windows o con Excel abierto aparecería con M1.3 ya empezada, y se corrige ahí.

En ninguna de las dos se escribe que una prueba manual se hizo si no se hizo.

### Decisión 3. Qué búsquedas deben cumplir los 200 ms

El límite ya está aprobado [A]: «una biblioteca de 50 000 recursos responde una búsqueda en menos de 200 ms en la CI» (§15, criterio 8). Es una meta de NEODAPUS; el manual de OPUS no pide ningún tiempo.

**Hoy no se vigila y, por lo que medí, no siempre se cumple.** La prueba que existe acepta hasta 2 segundos, y la entrega de M1.2.6 la dio por buena. En Linux, con el programa optimizado, la búsqueda más pesada pasa de 200 ms en casi todos los órdenes. Las medidas y sus condiciones están en la sección 4.

- **3a) Exigirlo en los tres casos: 3 570, 10 712 y 50 000 resultados, ordenados por cualquier columna. Recomendada.** Es una cobertura más estricta que la letra de §15 [P]: el diseño habla de «una búsqueda» y no dice cuántos resultados ni en qué orden. Va a pedir hacer la búsqueda más rápida por dentro, sin cambiar qué encuentra. Si aun así algún caso no cumple en Linux o en Windows, te enseño las medidas y tú decides.
- **3b) Exigirlo solo en los casos de 3 570 y 10 712,** y anotar el de 50 000 sin límite. Es menos trabajo, y deja fuera el caso más pesado.

El límite de 200 ms no cambia sin tu autorización.

### Decisión 4. Pendientes que no tienen etapa

Ponerles etapa no los aprueba: cada uno se revisa en el plan de esa etapa. El manual documenta varias de estas funciones, pero **no dice cuándo hacerlas: la etapa es planeación de NEODAPUS [P].** La tabla está en la sección 5.

- **4a) Ponerles la etapa que propongo. Recomendada.** Ninguno impide usar los catálogos. Incluye mandar a M1.9 la descripción, el comentario, la longitud y el formato de los campos **de la hoja**. Nadie les ha dado etapa y no son los campos de los catálogos, que ya tienen todo eso desde M1.2.8. Mientras no lo decidas siguen como «pendientes de clasificar».
- **4b) Cambiar la etapa de alguno, o traerlo a M1.2.9.** Dime cuál. Traerlo aquí alarga esta entrega y le agrega funciones.

### Decisión 5. Renombrar un campo de la hoja

Lo probé en `2cdd725`: con un campo «Peso» y una fórmula escrita `[ Peso ] * 2`, con espacios, el programa no deja renombrar «Peso» y contesta que ese campo no existe. La causa: `update_field` (`crates/neodapus-app/src/fields.rs`) busca el texto exacto `[Peso]`, y el lector de fórmulas (`crates/neodapus-calc/src/formula.rs`) sí acepta los espacios. No daña datos ni cambia un importe, pero el mensaje confunde. En los campos de los catálogos ya funciona bien.

- **5a) Corregirlo aquí, con sus pruebas. Recomendada.** Solo cambia el renombrado de los campos de la hoja [P]. No agrega operadores ni funciones y no toca la fórmula de costo.
- **5b) Dejarlo para M1.9,** con lo demás de las fórmulas. Mientras, se escribe sin espacios.

Con 5a, las pruebas mínimas son siete. Hoy solo hay una, `add_capture_rename_and_formula_follow`, que cubre la primera:

1. Renombrar «Peso» con la fórmula `[Peso]`.
2. Renombrar «Peso» con la fórmula `[ Peso ]`.
3. Varias referencias al mismo campo en una fórmula, escritas de las dos maneras.
4. Las referencias a otros campos no cambian, aunque su nombre se parezca, como «Peso neto».
5. Cada renglón da el mismo resultado que antes de renombrar.
6. Guardar, cerrar y abrir: la fórmula y los resultados siguen iguales.
7. Ctrl+Z regresa el nombre y la fórmula como estaban, con sus espacios, y Ctrl+Y los vuelve a cambiar.

### Decisión 6. Carpetas sincronizadas, de red y memorias USB

No se ha probado trabajar directamente sobre una obra o una biblioteca guardada ahí. Eso no quiere decir que falle: no lo sé.

- **6a) Dejarlo escrito como límite de lo que se ha probado [P]. Recomendada.** El texto diría cuatro cosas: no se ha probado con los archivos de trabajo en carpetas sincronizadas, de red o memorias; mientras no se pruebe, no se garantiza; conviene tener los archivos que estás usando en el disco de tu computadora; y los respaldos pueden ir donde quieras.
- **6b) Probarlo.** Si piensas trabajar ahí, dímelo y agrego dos pasos a tu recorrido, porque solo se puede comprobar con tu cuenta y tu red.

No es una comparación con OPUS. El manual describe otra manera de trabajar: OPUS guarda sus datos en un servidor de datos (pág. 146) [D], y NEODAPUS en un archivo por obra.

### Lo que no te pregunto porque ya está decidido

- Los datos reales y sus resultados quedan fuera de GitHub (D‑040 y §11.3). En los documentos públicos solo van cuentas, como «49 recursos», sin claves, precios ni proveedores.
- Se trabaja en una rama aparte y `main` se te pregunta al final, como en M1.2.6 a M1.2.8.
- Los límites de tiempo que ya aprobaste siguen iguales.
- El precio de IL‑01 sigue provisional, no se cambia para que algo cuadre y no detiene nada.
- F5 en la hoja de presupuesto no busca materiales. En OPUS, F5 depende de dónde estás: desde el presupuesto busca matrices para insertar conceptos, y desde un catálogo busca recursos (págs. 62 a 65) [D]. En M1.2 funciona desde los catálogos y «Todos» (DP‑9) [A]. Insertar matrices desde la hoja y desde sus desgloses es de M1.3. **No es una falla de M1.2 ni entra en M1.2.9.**
- «Matrices donde se usa» se prueba con usos inventados. Los reales son de M1.3 (§9.4).

## 2. Los 13 criterios para aprobar M1.2

Los comprobé en `2cdd725` leyendo lo que cada prueba compara, no su nombre. **Cuatro se cumplen hoy, seis están a medias y tres faltan.** Los que se cumplen se comprueban otra vez sobre el commit final. El anexo A dice de cada prueba su archivo, qué revisa y qué le falta.

| Criterio del diseño, §15 | Cómo está | Qué hay | Qué falta |
|---|---|---|---|
| 1. Las nueve entregas cumplieron y Antonio revisó cada una | **A medias** | M1.2.1 a M1.2.8 cerradas por ti, cada una con su documento de entrega en `docs/` | M1.2.9 no se ha construido. Se cumple hasta que esté hecha y la revises (fase B, sección 3) |
| 2. Formato, revisión de código y pruebas limpias; GitHub en verde en Linux y Windows | **Se cumple** en `2cdd725` | Corrida 52540761229: 7 de 7 trabajos bien. 1 011 pruebas pasan en Linux y 1 011 en Windows. Otras 4 no corren solas y no se cuentan como aprobadas (anexo A) | Repetirlo en el commit final |
| 3. El recorrido automático y la prueba de uso cubren todas las áreas, con salida 0 | **Se cumple** en `2cdd725` | Las 14 áreas que enumera §15 tienen comprobaciones en la prueba de uso: 679 de 679 con el `.exe` en Windows, y 87 de 87 en el recorrido | Repetirlo en el commit final. Es automático: no sustituye la prueba con Excel y ventanas de Windows de verdad, que es la sección 6 |
| 4. Las obras de esquema 1 a 4 abren sin pérdida y con el mismo costo; el Mini Súper cuadra | **A medias** | En **cada** esquema, 1, 2, 3 y 4, se compara el costo directo exacto contra el que escribió la versión original, los 30 recursos completos, las claves repetidas y que abrir no toca el archivo. El Mini Súper cuadra con IL‑01 sin cambiar | La prueba no compara la hoja: sus 28 renglones, claves, cantidades y precios. Y los archivos de muestra no traen versiones ni campos. Lo revisé aparte y los renglones salen idénticos en los cuatro; la prueba se completa en el paso 2 |
| 5. Sin claves repetidas, sin perder historia y sin tocar versiones congeladas | **A medias** | Claves, historial, cotizaciones, adjuntos y homologaciones: con el programa y con SQL directo | Ninguna prueba compara las versiones congeladas después de usar los catálogos. Lo probé aparte y quedaron idénticas; eso no basta, y la prueba permanente va en el paso 2 |
| 6. Costo base y final correctos, y el historial no cambia con los factores | **Se cumple** | Convertir cada parte, aplicar su fórmula y sumar (§4.3): el ejemplo 2 da 114 y no 103.636363636364. Además, 20 000 casos contra otra cuenta hecha con enteros | Nada |
| 7. Una cotización con IVA y sin tasa nunca da un precio comparable; se compara sin IVA | **Se cumple** | Sin tasa queda incompleta y ni se compara ni se aplica. El comparable se redondea una sola vez | Nada |
| 8. Obra sin biblioteca, tipos que no se confunden y búsqueda en menos de 200 ms en GitHub | **A medias** | Una obra copia 200 recursos, pierde la biblioteca y calcula igual. Una biblioteca no abre como obra ni al revés | **Los 200 ms no se vigilan.** La prueba usa dos bibliotecas de 25 000 y no una de 50 000, ordena solo por costo y acepta 2 segundos. El flujo de GitHub mide duplicados, documentos y campos, no esta búsqueda (sección 4) |
| 9. «Matrices donde se usa» cumple su contrato con usos inventados y queda registrada para M1.3 | **A medias** | Lugar, clave, tipo, compuesto, si es de una versión, orden y cantidad. En pantalla: sube a la matriz que la contiene y baja de regreso, y con doble clic llega a ella, como en la pág. 120 [D] | Ninguna prueba compara el **rendimiento** y el **total** de cada uso. Y el apartado de M1.3 en `docs/ROADMAP_M1.md` no menciona los usos reales; el diseño sí (§9.4) |
| 10. Todo lo de §9.2 se deshace y rehace, también después de guardar; ids, `uid` y referencias se conservan, y un corte no daña el archivo | **A medias** | Hay pruebas por operación, varias al azar, y de corte del programa a media escritura | La matriz del anexo B dice cuáles no rehacen después de guardar. Nada mezcla todas las entregas en una misma obra. El corte a media escritura de un documento grande solo lo probó la revisión aparte |
| 11. Aceptación con tu catálogo real | **Falta** | — | La lista (decisión 1) y su prueba privada (sección 5) |
| 12. Documentos al día | **Falta** | `docs/ARCHITECTURE.md` §7 ya describe el formato de hoy | `docs/ENTREGA_M1.2.md` no existe y se crea. Lo demás está en la sección 7 |
| 13. Tu aprobación por escrito | **Falta** | — | Es solo tuya. No se anota en el commit técnico |

**Lo que no pude comprobar:**

- **Windows y Excel de verdad.** Aquí solo hay Linux. En Windows solo tengo lo que corre GitHub.
- **Regla por regla.** El diseño tenía 88 reglas RN (este plan contó 86; lo corrigió la auditoría) y no existía una tabla que diga qué prueba cubre cada una. Hacerla es el paso 1.
- **OPUS.** No lo tengo funcionando; lo que digo de él sale del manual.

## 3. Pasos para construir

Hay dos fases. La primera termina en un commit candidato, sin tu firma. La segunda es tuya. No se pasa a un paso si el anterior tiene fallas graves abiertas. Al terminar cada uno te aviso, y no pasa una hora de trabajo sin noticias.

**Cuándo se corre en GitHub.** En el paso 3 se corre una medición corta, solo de la búsqueda, para conocer los tiempos antes de corregir. La corrida completa y todas las mediciones van una vez, al final del paso 6. Se repiten si después cambia el programa.

### Fase A. Commit candidato de cierre técnico

| Paso | Qué se hace | Se da por bueno cuando |
|---|---|---|
| **0. Decisiones** | Anotar en la bitácora, el diseño y el roadmap lo que hayas decidido | Los documentos dicen lo mismo |
| **1. Auditoría general** | La hace una sesión que no construyó. Cuatro tablas: las 88 reglas RN, los 56 renglones de trazabilidad (§12), los casos límite (§11.2) y las páginas de catálogos del manual, contra lo construido | Cada renglón tiene su prueba o dice qué falta. Nada se corrige hasta tener la lista completa |
| **2. Pruebas que faltan** | Las seis de abajo | Coinciden con un segundo cálculo. Los errores puestos a propósito se detectan |
| **3. Medir la búsqueda** | La medición corta de la sección 4, en Linux y Windows, sin tocar todavía el programa | Están los tiempos de cada caso, uno por uno, y se sabe cuáles pasan de 200 ms |
| **4. Tu catálogo real** | La prueba de la sección 5, en privado, y lo que falte con datos inventados | Cada dato pegado es igual al de tu archivo, leído por otro camino |
| **5. Correcciones** | Lo que salga de los pasos 1 a 4: la búsqueda, si no cumplió, y la decisión 5 | Cada corrección tiene una prueba que falla sin ella. La medición corta se repite aquí en Linux |
| **6. Historia completa y corrida final** | Una sola obra, con ratón y teclado, de una lista **inventada** con formato de Excel al respaldo .zip, dentro de la prueba de uso. Después, la corrida completa en GitHub con todas las mediciones | Pasa en Linux y con el `.exe` de Windows, a 1366 × 768. La búsqueda cumple 200 ms en los dos |
| **7. Documentos** | La sección 7, y la hoja de tu recorrido probada antes con ese programa | Ningún documento contradice al programa. Los pendientes manuales están nombrados |
| **8. Revisión aparte** | Una sesión que no construyó revisa un solo commit. Si quieres, también tú con ChatGPT | Sin fallas abiertas. Queda el **commit candidato**, con los criterios 2 a 12, y el 1 y el 13 marcados como pendientes tuyos |

### Fase B. Tu revisión

| Paso | Qué se hace | Se da por bueno cuando |
|---|---|---|
| **9. Revisas** | Las nueve entregas, resumidas en `docs/ENTREGA_M1.2.md`, y tu recorrido en Windows si elegiste 2a | Lo que falle se corrige en otro candidato y repites solo ese paso |
| **10. Cierre** | Te pregunto aparte por `main` y por cerrar M1.2 | Tu aprobación por escrito. **Hasta entonces los criterios 1 y 13 siguen pendientes** |

### Las pruebas del paso 2

1. **Todo junto.** Obras al azar que mezclan pegar, familias, monedas y fórmulas, cotizaciones, biblioteca, homologar, depurar, documentos y campos, con guardar, abrir, deshacer y rehacer. Hoy cada entrega tiene las suyas; ninguna mezcla todas.
2. **Deshacer y rehacer, operación por operación.** Los huecos del anexo B. Cada una compara ids, `uid` y referencias, después de guardar y después de abrir.
3. **Versiones congeladas.** Una obra con dos versiones congeladas, una de contrato. Se comparan completas antes y después de cambiar factor, fórmula, precio, familia y campos, aplicar una cotización, homologar y revertir, depurar, copiar de la biblioteca, guardar y abrir.
4. **La hoja en los esquemas 1 a 4.** Se agregan a la prueba que ya existe los renglones, claves, cantidades, precios y notas, leídos del archivo viejo por otro camino. Las versiones y los campos, en los esquemas que ya los tenían.
5. **Rendimiento y total** de cada uso en «Matrices donde se usa», con usos inventados.
6. **Fallos al escribir.** Terminar el programa a media escritura de un documento grande, en obra y en biblioteca: queda el archivo anterior o el nuevo, completo. Se trae al proyecto lo que sirva de las pruebas de la revisión aparte, más la que nota si «Marcar todo» deja sin marcar una unidad que sí puede pasar.

**Qué hago con lo que encuentre.** Si el programa no cumple una regla que ya aprobaste, se corrige. Si corregirlo cambia una regla o agrega algo, te pregunto primero. Si es una función que falta, va al roadmap y no aquí.

La versión que se anota en los archivos sería `0.1.0-m1.2.9`, como en las entregas anteriores.

## 4. La búsqueda y los 200 ms

### Qué camino se mide

El que usa la ventana de F5 al buscar y al dar clic en el título de una columna: `ResourceSearchDraft::run` (`crates/neodapus-desktop/src/dialogs/resource_search.rs`), que llama a `search` (`crates/neodapus-app/src/sources.rs`). Ordenar es parte de la búsqueda: cada clic en un título vuelve a buscar. No sirve medir otra función.

### Lo que medí hoy en Linux

Equipo de trabajo con 4 núcleos, programa optimizado, biblioteca ya leída, ordenar incluido. Son dos grupos de datos porque el resultado cambia mucho.

**Primera medición, la del plan anterior.** Datos fáciles: claves ya en orden, misma unidad y sin familias. Ordenando solo por costo final.

| Resultados | Tiempo normal | El peor de 30 |
|---|---|---|
| 3 570 | 19 ms | 22 ms |
| 10 712 | 43 ms | 81 ms |
| 50 000 | 139 ms | 146 ms |

**Segunda medición, más parecida a la realidad.** Una biblioteca de 50 000 materiales con claves, descripciones, familias, unidades, costos y fechas revueltas, 12 repeticiones, más lo que la ventana hace al recibir los resultados. Por esos datos, las mismas palabras encontraron más recursos: 5 383, 26 859 y 50 000. Cada celda dice el tiempo normal y el peor, en milisegundos.

| Ordenado por | 5 383 resultados | 26 859 resultados | 50 000 resultados |
|---|---|---|---|
| Clave, como abre la ventana | 32 / 33 | 141 / 147 | **290 / 300** |
| Descripción | 71 / 74 | **341 / 352** | **668 / 749** |
| Unidad | 43 / 45 | 193 / 196 | **362 / 365** |
| Familia | 37 / 40 | 150 / 154 | **284 / 292** |
| Naturaleza | 34 / 38 | 139 / 145 | **269 / 271** |
| Fuente | 35 / 37 | 141 / 149 | **263 / 264** |
| Costo final | 26 / 34 | 102 / 105 | 195 / **205** |
| Fecha | 24 / 28 | 84 / 86 | 146 / 154 |

En negritas, lo que pasa de 200 ms. **Una búsqueda normal, de unos 5 000 resultados, va sobrada. La más pesada hoy no cumple.** Faltó medir el orden por estado, y en Windows no he medido nada.

**Leer la biblioteca la primera vez** tarda entre 0.61 y 0.67 segundos con 50 000 recursos. Se mide y se anota aparte, sin límite.

**La corrida de 257 ms.** Fue una corrida suelta de la prueba `fifty_thousand_are_searched_at_once`: mismos datos fáciles, mismo procedimiento, datos ya en memoria, los 50 000 resultados por costo final. Las otras tres dieron 137, 137 y 145 ms. No quedó anotado qué más hacía el equipo en ese momento. Hoy la repetí en 15 arranques, con 5 búsquedas en cada uno: la primera de cada arranque tardó de 99 a 135 ms y ninguna llegó a 139. **No se repitió, no sé por qué pasó y no la descarto.** Por eso la medición nueva guarda cada tiempo y no solo un promedio.

### Cómo se medirá

| Qué | Cómo |
|---|---|
| Biblioteca | Un solo `.neodapuslib` de 50 000 recursos exactos, generado con semilla fija. Dos versiones: la fácil y la revuelta |
| Consulta | Tres textos fijos, buscados en la descripción con «todas las palabras». Los datos se generan para que encuentren exactamente 3 570, 10 712 y 50 000; si la cuenta no sale, la medición falla |
| Orden | Las nueve columnas de la ventana, cada una por separado. **El orden está dentro del tiempo** |
| Qué se cuenta | Desde que se pide la búsqueda hasta que los resultados están listos para dibujarse |
| Archivos al empezar | Biblioteca ya leída. La lectura de la primera vez se mide aparte y se anota |
| Programa | El optimizado: el mismo `.exe` que se entrega en Windows, y su igual en Linux |
| Dónde | GitHub, Linux y Windows |
| Repeticiones | 30 por cada caso y orden |
| Qué decide | **El peor de los 30 tiempos debe ser menor de 200 ms.** Ni el promedio ni el tiempo normal |
| Qué se guarda | Todos los tiempos, uno por uno, con el equipo y el commit |
| Si uno se pasa | La medición falla. No se borra como «caso raro»: se anota, se busca la causa y, si se repite la corrida, se guardan las dos |

**La secuencia es:** medir en el paso 3, corregir en el paso 5 y aceptar en el paso 6 con la corrida completa. El límite lo vigila `.github/workflows/ci.yml` desde entonces.

## 5. Aceptación con tu catálogo real

### Qué hay hoy

| Dato | Dónde está | Sirve para M1.2.9 |
|---|---|---|
| Hoja del Mini Súper, 47 conceptos | Carpeta privada del proyecto | Para el criterio 4. No trae recursos |
| `Insumos_MX_importar.xlsx`, 49 insumos | En tu computadora, en la carpeta del Mini Súper dentro de Documentos. **No lo he recibido** | Sí. Es la base |
| `Soporte_precios_insumos.xlsx` | Junto al anterior, según la misma conversación | Sí, para saber de dónde salió cada precio |
| Tres categorías de mano de obra | En IngePresupuestos | Sí. Los salarios base los tengo en el resumen de ese presupuesto |
| Cotizaciones de proveedores en PDF | No encontré ninguna en el proyecto | Una real ayuda para tu recorrido |

### Qué necesito de ti

1. **`Insumos_MX_importar.xlsx`, tal como está.** Mándalo en el chat donde vemos NEODAPUS. No lo arregles: yo preparo lo que haga falta.
2. **`Soporte_precios_insumos.xlsx`,** si lo encuentras.
3. **Si tienes otra lista de materiales o precios,** también en Excel. Sirve con estas columnas, en cualquier orden:

| Columna | ¿Obligatoria? | Ejemplo inventado |
|---|---|---|
| Clave | Sí | CAB-010 |
| Descripción | Sí | Cable THW-LS 10 AWG |
| Unidad | Sí | m |
| Costo nacional MXN | Sí, sin IVA | 12.50 |
| Naturaleza | Sí, con el nombre completo | Material |
| Subtipo | Solo en equipo y en trabajos | Renta; Subcontrato |
| Familia y Subfamilia | No | Conductores; Cobre |
| Fecha del precio | No | 04/12/2026 |

Las búsquedas y los posibles repetidos los propongo yo con tu lista. Tú dices cuáles buscar y confirmas cuáles son el mismo.

### Qué pasaría hoy con tu lista

Lo probé con cuatro renglones inventados y los mismos encabezados: Código, Descripción, Unidad, Precio y Tipo.

- **«Precio» no dice la moneda,** así que el programa se detiene y te la pregunta. Es tu regla (D‑131) [A].
- **Los materiales y la mano de obra entran.**
- **Los equipos se rechazan** si no dicen si son renta o costo horario. Se elige en la misma ventana.
- **Los subcontratos se rechazan** si «Subcontrato» viene en Tipo: es un subtipo de Trabajo (pág. 86) [D]. Se escribe «Trabajo» en Tipo y «Subcontrato» en Subtipo.
- **Abreviaturas como MAT o EQ** detienen el pegado.

Ningún renglón entra mal ni se pierde sin aviso. Por eso no propongo cambiarlo aquí.

### Qué se comprueba

| Qué | Cómo |
|---|---|
| Pegar no pierde ni cambia nada | Clave, descripción, unidad y costo de cada renglón, contra el Excel leído por otro programa |
| Cuántos entran | El número por naturaleza, y el motivo de cada rechazado |
| Familias | Las que traiga tu lista, o las que propongo y tú confirmas |
| Buscar | Los recursos que tú indiques, con el resultado escrito antes. Si quieres, te propongo diez |
| Repetidos | Los que encuentre te los enseño. Solo se homologan los que confirmes, y se comprueba que se pueden regresar |
| Guardar, abrir, biblioteca y otra obra | Todo llega igual a los tres archivos |
| Lo que tu lista no trae | Datos inventados: dólares, cotizaciones con IVA, repetidos heredados y las demás naturalezas |

No se revisa si los precios son buenos, y la velocidad no se mide con tu lista sino con los 50 000 inventados.

La prueba corre aquí, aparte de GitHub, porque lee la carpeta privada. Al terminar te quedas con una obra y una biblioteca con tu lista, para usarlas.

## 6. Tu recorrido en Windows

**De 44 pasos a 27, sin quitar ninguna comprobación.** Se ahorra porque varios repetían lo mismo: crear datos, guardar y abrir, Ctrl+Z, copiar a Excel o enviar a la biblioteca. El anexo C dice, uno por uno, a dónde fue cada paso y qué debe pasar.

Está en seis partes, y puedes hacer una por día: cada parte termina guardando. Necesitas Excel, una copia de una obra tuya, tu lista, un PDF, un DWG, un Excel viejo (.xls) y una foto de tu iPhone. **Nunca uses el original de una obra: siempre una copia.**

**La hoja final.** En el paso 7 la armo en Word y PDF, con los botones exactos, lo que debe pasar y una casilla de «bien» o «mal». Antes de dártela hago los pasos con el programa ya corregido, en todo lo que no pide Excel ni ventanas de Windows, para que no prometa algo que no sale. **Conviene esperar esa hoja** y hacerlo una sola vez. Lo que sigue es lo que debe contener.

**Si algo sale mal,** guarda siempre una captura de la ventana completa y copia lo que diga Mensajes. En cada paso se dice qué más conviene guardar.

### Parte A. Excel

Obra nueva en pesos, con dólares como moneda extranjera.

| Paso | Dónde empiezas | Qué haces | Qué debe pasar | Está mal si | Si falla, guarda también |
|---|---|---|---|---|---|
| **1. Pegar tu lista** | Insumos › Todos los recursos | Copia tu lista en Excel, con encabezados, y pégala | Antes de pegar se ve cada renglón y qué dato es cada columna. Lo dudoso lo pregunta, y lo rechazado dice su motivo | Falta un renglón sin aviso, o cambia una clave, unidad o precio | El Excel |
| **2. Regresar precios de Excel** | Insumos › Materiales | Copia con encabezados, pega en Excel, cambia tres precios, deja un renglón vacío en medio y pega de regreso | Cambian solo los tres precios. El renglón vacío no mueve los datos de los demás | Cambia otro recurso, o un precio cae en el renglón de junto | El Excel ya cambiado |
| **3. Buscar con F5** | Insumos › Materiales, con el cuadro de la lista elegido. Después, Todos los recursos | Presiona F5, marca la obra abierta como lugar donde buscar y busca cinco materiales tuyos por descripción | Salen los cinco. Desde Materiales busca en materiales; desde Todos, en todos. Esc cierra y nada cambia | No sale uno que sí está, o F5 no abre el buscador desde esas listas | Lo que escribiste |

El paso 3 se hace **desde los catálogos**. En la hoja de presupuesto, F5 lleva hoy a la búsqueda de la obra, igual que Ctrl+F, y así debe ser hasta M1.3.

### Parte B. Cotizaciones

Obra de demostración, guardada con otro nombre. Trae MAT-007 en $9.10 por metro.

| Paso | Dónde empiezas | Qué haces | Qué debe pasar | Está mal si | Si falla, guarda también |
|---|---|---|---|---|---|
| **4. Proveedores** | Insumos › Proveedores | Agrega Proveedor A y Proveedor B. Intenta agregar «proveedor a» | Quedan dos. El tercero no se acepta y dice por qué | Quedan dos con el mismo nombre | — |
| **5. Cotizar con IVA** | Insumos › Cotizaciones | Cotiza MAT-007 con A: $1,160 por caja de 100 m, con IVA del 16 %. Adjunta su PDF | Queda en $10.00 por metro sin IVA. El botón de documentos dice 1 | Otro precio, o no cuenta el documento | La cotización abierta |
| **6. Comparar y aplicar** | Insumos › Comparativo | Cotízalo con B a $9.80 por metro sin IVA. Elige los más bajos y aplica. Ctrl+Z y Ctrl+Y | Elige B. La vista previa dice $9.10 y $9.80. Queda en $9.80, regresa a $9.10 y vuelve a $9.80 | Elige A, o el precio no regresa igual | La vista previa |
| **7. Precio dudoso** | Insumos › Cotizaciones | Captura otra de B, del mismo día, a $0.98. Compara e intenta aplicarla a mano | No la elige sola. Al aplicarla avisa que es 10 veces más baja y que hay otra de la misma fecha, con el texto completo. Cancela | La elige sola, o el aviso sale cortado | El aviso |
| **8. Lo aplicado se protege** | La cotización de B ya aplicada | Intenta cambiar su precio y eliminarla. Después anúlala | No deja cambiar ni eliminar, y dice por qué. Al anular, MAT-007 sigue en $9.80 | Deja cambiarla, o cambia el precio de MAT-007 | La cotización |
| **9. Historial y precio reciente** | Insumos › Materiales, con MAT-007 elegido; pestaña Precios de abajo | Abre un registro y cambia su nota. Después usa Precio reciente con 10 días | Solo cambia la nota. En la lista quedan los de precio más viejo; MAT-007 no sale | Cambia el precio, o sale MAT-007 | El registro abierto |

### Parte C. Documentos y campos

La misma obra de la parte B.

| Paso | Dónde empiezas | Qué haces | Qué debe pasar | Está mal si | Si falla, guarda también |
|---|---|---|---|---|---|
| **10. Adjuntar** | Insumos › Materiales, ficha de un material, pestaña Documentos | Adjunta el PDF, el DWG y la foto. Intenta el .xls | Entran los tres. El .xls se rechaza y dice qué hacer | Falta uno, o entra el .xls | El archivo que falló |
| **11. Abrir y guardar copia** | Insumos › Materiales, columna Documentos adjuntos | Doble clic en la columna, abre los tres y guarda una copia del PDF en el escritorio | Cada uno abre con su programa; si no hay con qué, lo dice y ofrece guardar una copia. El PDF copiado abre igual | No abre y no dice nada, o la copia sale distinta | El archivo copiado |
| **12. Campo calculado** | Insumos › Campos personalizados, De los catálogos | Crea «Calibre» y el calculado «Costo por kilo» en Materiales. Captura varios y revisa uno sin peso | El que no tiene peso dice qué le falta | Sale un número en el que no tiene peso | La fórmula |
| **13. Campos con Excel** | Insumos › Materiales | Crea «Merma» en porcentaje, «Flete» en USD y una fecha. Copia la lista a Excel, cambia dos valores, escribe 01/02/2026 en la fecha y pega | Excel dice 12.5 % y no 1250 %. La fecha te la pregunta. Cambian solo esos valores | Un porcentaje sale 100 veces mayor, o la fecha entra sin preguntar | El Excel |
| **14. Quitar, guardar y abrir** | La ficha del paso 10 | Quita la foto, Ctrl+Z, guarda, cierra y abre. Revisa foto, nota, precio y cotizaciones | La foto sigue. La nota del paso 9, los $9.80 y las tres cotizaciones están como quedaron | Falta algo o cambió | La obra |

### Parte D. Biblioteca

La obra de la parte A y la copia de tu otra obra.

| Paso | Dónde empiezas | Qué haces | Qué debe pasar | Está mal si | Si falla, guarda también |
|---|---|---|---|---|---|
| **15. Crear y enviar** | Insumos › Biblioteca | Crea tu biblioteca. Adjunta el PDF a un material. Desde Materiales envía cinco, con ese incluido, y marca que lleven sus documentos | Nace como activa, con 0 recursos. Dice cuántos entran y a cuál biblioteca. Los documentos llegan. La obra no cambia | Entran más o menos de cinco, o cambia la obra | La biblioteca |
| **16. Traer con F5** | En la copia de tu otra obra, Insumos › Materiales | F5, marca los cinco y cópialos sin documentos. Ctrl+Z y Ctrl+Y | Se ven los cinco con su fuente. Llegan con su precio y sin documentos. Ctrl+Z los quita y Ctrl+Y los regresa | Llega otro precio, llegan documentos o no regresan | La vista previa de la copia |
| **17. Repetido y botón Catálogo** | La misma lista | F5 y copia otra vez uno. Después Insert, escribe algo, botón «Catálogo» y cancela | No se repite: ofrece conservarlo o actualizar solo su precio. Al cancelar, la caja sigue con lo que escribiste | Queda dos veces, o se borra lo escrito | — |
| **18. Actualizar** | Abre la biblioteca para editar; después la obra, Actualizar desde ella | En la biblioteca cambia el precio de uno, y la unidad y el precio de otro. En la obra ponle dólares a un tercero y cambia su precio en la biblioteca. Compara y sal con Esc. Vuelve a comparar, usa «Marcar todo» y actualiza | Con Esc nada cambia. Salen solo los distintos. Del que cambió de unidad no se puede marcar el precio y se ven las dos unidades. Del tercero pregunta si los dólares se conservan o quedan en cero | Cambia algo que no marcaste, pasa el precio con otra unidad, o los dólares se pierden sin preguntar | La comparación |
| **19. Biblioteca copiada** | Insumos › Biblioteca | Copia el archivo en el Explorador y regístralo | Enseña los dos archivos y no cambia nada hasta que elijas | Cambia de biblioteca sin preguntar | — |

### Parte E. Repetidos

La obra de la parte A. Antes, agrega a mano dos materiales iguales con distinta clave, uno con otra unidad y uno con pesos y dólares.

| Paso | Dónde empiezas | Qué haces | Qué debe pasar | Está mal si | Si falla, guarda también |
|---|---|---|---|---|---|
| **20. Buscarlos** | Insumos › Duplicados posibles | Baja y sube el parecido, cierra la pestaña y ábrela | Regresa a 80 %. Lo que propone y resalta tiene sentido con tus materiales; eso lo dices tú | No regresa a 80 %, o junta cosas que no se parecen | Los que juntó mal |
| **21. Homologar** | Insumos › Materiales, Homologar claves | Une los dos iguales. Intenta con el de otra unidad. Une el de pesos y dólares con uno de solo pesos | En la lista queda solo el que se conserva. Con otra unidad no deja y dice por qué. El de dólares pide aceptar que se dejarían de usar | Une unidades distintas, o los dólares se pierden sin preguntar | La ventana de homologar |
| **22. Ver el sustituido** | Insumos › Materiales, filtro Homologados | Abre el sustituido. Intenta homologar en otro al que se conservó | Dice cuál lo sustituye y conserva su historial. El segundo intento pide revertir primero | No tiene historial, o deja homologarlo | La ficha |
| **23. Pegar su clave** | Insumos › Materiales | Pega desde Excel un renglón con la clave del sustituido | Lo rechaza y dice cuál es el vigente | Entra, o no dice cuál es | El renglón de Excel |
| **24. Revertir** | La ficha del sustituido | Guarda, cierra, abre y revierte la homologación | Los dos quedan como estaban antes de unirlos | Falta un dato o el precio cambió | La obra |
| **25. Depurar** | Insumos, Depurar catálogo | Usa «Marcar todos» y cancela. En la otra lista desactiva uno. Elimina uno que no uses y Ctrl+Z | Al cancelar nada cambia. Los de la otra lista dicen su motivo. Ctrl+Z regresa el eliminado | Cambia algo al cancelar, o no regresa | — |

### Parte F. Respaldo

| Paso | Dónde empiezas | Qué haces | Qué debe pasar | Está mal si | Si falla, guarda también |
|---|---|---|---|---|---|
| **26. Respaldar y restaurar** | La obra de la parte B y tu biblioteca | Respáldalas en .zip y restáuralas en otra carpeta | Abren con sus documentos y campos | No abre, o falta un documento | El .zip |
| **27. Medir en tu equipo** | PowerShell, en la carpeta del programa | `.\neodapus.exe --medir-duplicados medicion` | Tarda unos minutos y deja los tiempos en la carpeta `medicion`. Solo se anotan | No termina o no deja archivos | La carpeta `medicion` |

## 7. Documentos que se ponen al día

**Ninguno se toca ahora:** varios dependen de tus decisiones. Se corrigen en el paso 0 y en el paso 7, ya autorizada la construcción.

| Documento | Qué se hará |
|---|---|
| `docs/ENTREGA_M1.2.md` | **Se crea; hoy no existe.** Junta las nueve entregas: qué se construyó, los 13 criterios con su prueba, los tiempos medidos, tu recorrido y los pasos manuales que queden pendientes |
| `docs/UI_UX_M1.md`, §7 | Hoy es el plan de M1.0. Lista columnas que no se construyeron, como desperdicio usual, valor de adquisición, vida económica, origen y destino o distancia; y su aviso solo manda a §18 y §19. Se reescribe con las columnas, vistas y operaciones que sí existen, incluidos documentos y campos de M1.2.8 |
| `docs/ARCHITECTURE.md`, §7 | Ya describe la obra en esquema 9 y la biblioteca en 4. El criterio 12 dice «esquema 5», que era el del diseño original: se comprueba que explique qué agregó cada esquema del 5 al 9 y cómo es la biblioteca, y se dice por qué el número es otro. Su título todavía dice «M1.0» |
| `docs/ROADMAP_M1.md` | Las seis correcciones de abajo |
| `docs/BITACORA.md` | Una entrada por cada decisión de §14 del diseño. Son 18, DP‑1 a DP‑18, y hoy no la tienen |
| `docs/DISEÑO_M1.2.md` | Solo las decisiones que tomes, y los nombres de comandos de §9.2 que en el código se llaman distinto (anexo B) |
| `docs/capturas/prueba-de-uso/verificacion.txt` | Es de M1.2.3: dice 196 comprobaciones y hoy son 679 |

**Las correcciones del roadmap:**

1. **Q‑21** sale como pendiente «Sin etapa». Se resolvió en M1.2.5 (D‑147) y lo comprueba `a_note_written_by_hand_never_changes_what_a_quote_says`. Se quita de los pendientes; su regla no se reabre.
2. **Matrices donde se usa.** Al apartado de M1.3 se le agrega que los usos reales dependen de su motor de matrices. No es una función nueva: ya está en §9.4.
3. **Actualizar precios desde Excel, fórmulas avanzadas y propiedades de los campos de la hoja:** la etapa que elijas en la decisión 4.
4. **Revisión de pantallas antes de cerrar M1:** el roadmap la menciona y no le da lugar. Se le pone, con S‑04, S‑05, F‑22, O‑1 y Cancelar en Parámetros.
5. **Páginas de Excel por archivo.** Cita las págs. 127 y 128 para importar y exportar. Importar sí está ahí; **exportar está en las págs. 125 y 126.** Fue la única cita equivocada que encontré.
6. **Renombrar un campo de la hoja:** dice que se leyó en el código sin probarlo. Ya se probó (decisión 5).

## 8. Pendientes de etapas anteriores

### Entran en M1.2.9

| Pendiente | Por qué aquí |
|---|---|
| Tus pruebas en Windows: 3 de M1.2.4 con Excel abierto, 10 de M1.2.5, 11 de M1.2.6, 10 de M1.2.7 y 10 de M1.2.8 | Son de M1.2 y caben en un recorrido (sección 6) |
| La prueba de «Marcar todo» de M1.2.6 | Es solo una prueba, y va en el paso 2 |
| Renombrar un campo de la hoja | Decisión 5 |

**Ya está hecho:** «THWN / 2», con espacios. El cierre de M1.2.7 lo dejó para la siguiente etapa y se construyó en M1.2.8. Lo comprueba `a_two_after_a_spaced_slash_is_ambiguous`.

### No tienen etapa: lo que propongo (decisión 4)

La marca [D] dice que el manual documenta la función. **La etapa siempre es propuesta de NEODAPUS [P].**

| Pendiente | Etapa propuesta | Por qué |
|---|---|---|
| Actualizar precios desde un archivo de Excel (págs. 243 y 244) [D]. No es lo mismo que pegar: se elige el archivo, la hoja, la celda de cada columna y el rango, y se cambia todo o insumo por insumo | M1.9 | Ahí ya están la actualización de precios y la importación |
| Fórmulas con comparaciones, condiciones, texto, fechas y la condición IIF (págs. 35 a 38) [D]. Hoy NEODAPUS solo tiene operaciones aritméticas, paréntesis, referencias a campos y `redondear`, `abs`, `min` y `max` | M1.9 | Se hace a la vez en la hoja y en los catálogos |
| Descripción, comentario, longitud y formato de los campos **de la hoja** (págs. 35 y 38) [D]. Los de los catálogos ya los tienen | M1.9, si tú lo decides. Mientras, pendiente de clasificar | Va con las fórmulas de la hoja |
| Pegar desde Excel los renglones de una cotización [P] | M1.9 | Mismo trabajo de columnas |
| Dos mejoras del pegado: «perfil euro» en una descripción, que rechaza de más, y «45 USD = 780 MXN» junto a un importe [P] | M1.9 | Son textos poco comunes, y ahí se rehace la lectura de columnas |
| Que «Subcontrato» en Tipo se entienda como Trabajo [P] | M1.9 | Hoy se rechaza y dice por qué |
| Avisar la moneda al pegar números sueltos [P] | Ninguna, se cierra | Ya se ve. Lo probé: la vista previa dice «Costo nacional: de 100 MXN a 45 MXN» en cada renglón |
| Copiar el formato de columnas de otra obra (S‑04), grupos de condiciones en los filtros (S‑05), orden de los botones (F‑22), un doble clic lento al cerrar (O‑1) y que Cancelar en Parámetros no pregunte | Revisión de pantallas, antes de cerrar M1 | Conviene hacerla con todas las ventanas de M1 ya construidas |

### Excel: cuatro cosas distintas

| Qué es | Cómo está |
|---|---|
| Pegar una vez desde Excel | Construido en M1.2.4 y M1.2.8 |
| Importar y exportar un archivo de Excel (págs. 125 a 128) [D] | M1.9, ya asignado |
| Actualizar precios desde un archivo de Excel (págs. 243 y 244) [D] | M1.9, si apruebas 4a |
| Liga Office: una celda de Excel ligada en vivo (págs. 122 a 125) [D] | Fuera de NEODAPUS (D‑137) [A]. **Es lo único que excluye esa decisión** |

### Ya tenían etapa y siguen igual

Usos reales, insertar componente, buscar matrices con F5 desde la hoja, peso donde no aplica y cantidad por expresión: M1.3. Salario real, factor de demanda y salario tabulado: M1.4. Año del equipo y variables del costo horario: M1.5.

### Tuyos, y no detienen M1.2.9

| Qué | Para cuándo |
|---|---|
| Captura de OPUS: Modificar en una matriz ya analizada, con sus dos pestañas (pág. 82) | Antes del plan de M1.3 |
| Prueba de cuatro pasos en OPUS: decimales del tipo de cambio y redondeo | Antes de M1.3 |
| Precio definitivo de IL‑01 | Cuando lo tengas |

## 9. Riesgos

| Riesgo | Cómo se cuida |
|---|---|
| Tu lista es chica y no enseña fallas que saldrían con miles | El tamaño se prueba aparte con 50 000 inventados, y puedes mandar otra lista |
| La búsqueda más pesada no baja de 200 ms | Ya sé que hoy no cumple. Se mide en el paso 3 y se corrige en el 5. El límite no se cambia sin ti |
| GitHub da un tiempo alto por un equipo lento | Se guardan todos los tiempos. Se busca la causa y no se borra ninguno |
| La auditoría encuentra algo grande | Por eso es el paso 1. Se te dice antes de corregir si cambia una regla |
| La auditoría se alarga | Son cuatro tablas y no una revisión sin fin. Lo que ya tiene prueba suficiente no se vuelve a probar a mano |
| Un dato tuyo termina en GitHub | Se revisa cada subida contra tu lista: ni claves ni precios ni nombres |
| Tu recorrido encuentra una falla al final | Se corrige en otro candidato y repites solo ese paso. Si cambia el programa, se repite la corrida en GitHub |
| No puedes hacer el recorrido pronto | Decisión 2b: cierre técnico con los pendientes nombrados |

## 10. Qué queda fuera

- Funciones nuevas, y todo lo que la sección 8 manda a otra etapa.
- M1.3: matrices, usos reales y F5 desde la hoja. No se inicia hasta que cierres M1.2.
- Traer el tipo de cambio de internet: quedó descartado (D‑148). El instalador .msi y el servidor MCP siguen para después, como lo dejaste.
- Cambiar la regla del costo, el precio de IL‑01 o cualquier límite que ya aprobaste.

## 11. Cuándo se da por terminada

- **Commit candidato (fase A):** los criterios 2 a 12 dicen «Se cumple», cada uno con su prueba o su documento, en un solo commit. El 1 y el 13 dicen «pendiente de Antonio».
- **Cierre de M1.2 (fase B):** revisaste las nueve entregas, hiciste tu recorrido si elegiste 2a, y lo aprobaste por escrito.

Se tocarían sobre todo las pruebas de `neodapus-store` y de la ventana, `crates/neodapus-app/src/sources.rs` para acelerar la búsqueda, `crates/neodapus-app/src/fields.rs` por la decisión 5, `.github/workflows/ci.yml` para vigilar los 200 ms, y los documentos.

## Anexo A. Pruebas y evidencia

Todas se leyeron en `2cdd725`. **«Linux y Windows»** quiere decir que pasó en los dos en la corrida 52540761229. Los archivos están dentro de `crates/`; `store/tests_x.rs` es `neodapus-store/src/tests_x.rs`, `store/tests/x.rs` es `neodapus-store/tests/x.rs`, y `calc`, `app` y `desktop` son el `src` de su crate.

### Las cuatro que no corren solas

Llevan la marca `#[ignore]`. **No se cuentan entre las 1 011.** Ninguna de las tres primeras usa datos privados ni pide que alguien intervenga.

| Prueba | Archivo | Por qué no corre sola | Cómo se ejecuta | Resultado conocido |
|---|---|---|---|---|
| `tests_in_place::measure_ten_thousand_resources` | `store/tests_in_place.rs` | Mide tiempos y no comprueba nada | `cargo test -p neodapus-store --lib measure_ten_thousand_resources -- --ignored --nocapture` | La corrí hoy en Linux, sin optimizar: termina. No aprueba ni reprueba tiempos |
| `tests_format9::interrupted_helper` | `store/tests_format9.rs` | Es el ayudante que `an_interruption_leaves_one_format_or_the_other` lanza en otro proceso para cortarlo | La lanza esa prueba. Sola, sin sus variables, termina sin hacer nada | La prueba que la usa pasa en Linux y Windows |
| `tests_recovery::crash_helper` | `store/tests_recovery.rs` | Igual: la lanza `crash_while_saving`, que usan las pruebas de corte | La lanzan esas pruebas. Sola, termina sin hacer nada | Las pruebas que la usan pasan en Linux y Windows |
| `presupuesto_real_cuadra_al_centavo` | `store/tests/aceptacion_presupuesto.rs` | **Necesita datos privados** del Mini Súper | `NEODAPUS_ACEPTACION=<carpeta privada> cargo test -p neodapus-store --test aceptacion_presupuesto -- --ignored` | La corrí hoy en privado, en Linux: pasa. No corre en GitHub ni deja datos ahí |

### Prueba por criterio

| Prueba y archivo | Qué compara de verdad | Regla o criterio | Dónde y resultado | Qué no cubre |
|---|---|---|---|---|
| Formato, compilación, Clippy y pruebas, `.github/workflows/ci.yml` | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` y `cargo test --workspace --locked` | Criterio 2 | Linux y Windows, 7 de 7 trabajos | El commit final |
| Prueba de uso, `desktop/usage.rs` y `desktop/usage/` | 679 comprobaciones con teclado, ratón, portapapeles y archivos | Criterio 3 | Linux, y el `.exe` en Windows: 679 de 679 | Excel real, ventanas de archivos de Windows y otros programas |
| Prueba de uso de F5, `desktop/usage/search.rs` | Desde Materiales abre en esa naturaleza y en la biblioteca activa. No hace nada dentro del buscador, en un texto, en una celda ni en la ficha. En la hoja va a la búsqueda de la obra. Flechas, marcar varios, copiar y un solo Ctrl+Z | DP‑9; §6.4; criterio 3 | Linux y Windows, pasa | Insertar matrices: es de M1.3 |
| `files_of_every_previous_schema_open_with_the_same_content`, `store/tests_migration.rs` | En los esquemas 1, 2, 3 y 4, uno por uno: costo directo exacto, 30 recursos completos, historial inicial, claves repetidas, avisos, que abrir no cambia el archivo, guardar y abrir | Criterio 4 | Linux y Windows, pasa | **Los 28 renglones de la hoja.** Sus archivos no traen versiones ni campos |
| `schema_3_files_keep_their_direct_cost` y `m10_files_open_with_default_sheet_and_upgrade_on_save`, `store/tests_m11.rs` | Costo de la hoja y versiones desde el esquema 3; hoja por omisión desde el 1 | Criterio 4 | Linux y Windows, pasan | Solo esos dos esquemas |
| `files_of_every_schema_reach_the_current_one_in_one_step`, `store/tests_catalog2.rs`; `files_of_m127_change_format_and_nothing_else`, `store/tests_format9.rs` | Cada esquema llega al actual de una vez; del 8 al 9 no cambia nada más | Criterio 4 | Linux y Windows, pasan | — |
| `keys_are_unique_within_a_kind_by_domain_and_by_sql`, `inserts_with_a_false_norm_or_a_mark_are_refused`, `history_and_merges_are_not_changed_nor_deleted_by_sql`, `replace_never_substitutes_a_protected_row` y `a_tool_without_the_function_only_reads`, `store/tests_integrity.rs` | Claves repetidas, historial, homologaciones, cotizaciones y contenido de adjuntos, con SQL directo | RN‑01 a RN‑07; §8.4; criterio 5 | Linux y Windows, pasan | Versiones congeladas |
| `nothing_related_to_a_merge_is_ever_deleted`, `store/tests/homologacion.rs` | Nada ligado a una homologación se elimina | RN‑44, RN‑45; criterio 5 | Linux y Windows, pasa | — |
| `frozen_versions_cannot_change`, `neodapus-domain/src/version.rs` | Una versión congelada no se elimina ni se renombra | Criterio 5 | Linux y Windows, pasa | **No la compara después de usar los catálogos. Esa prueba no existe** |
| `example_2_converts_first_and_then_applies_each_formula` y `the_base_cost_matches_an_integer_calculation`, `calc/resource_cost.rs` | El orden de §4.3 y 20 000 costos contra otra cuenta | RN‑15; criterio 6 | Linux y Windows, pasan | — |
| `parameters_change_the_result_but_never_the_history`, `store/tests_costs.rs` | Cambiar factores o fórmulas no agrega registros | RN‑16; criterio 6 | Linux y Windows, pasa | — |
| `a_line_without_its_rate_is_never_used`, `store/tests/cotizaciones.rs`; `a_price_with_tax_and_no_rate_is_incomplete` y `the_comparable_is_rounded_once`, `calc/quote.rs` | Sin tasa no se compara ni se aplica; sin IVA y un solo redondeo | RN‑37 a RN‑39; criterio 7 | Linux y Windows, pasan | — |
| `projects_and_libraries_do_not_mix`, `store/tests/bibliotecas.rs`; `two_hundred_copies_leave_two_hundred_links`, `store/tests/copiar_entre_archivos.rs` | Una no abre como la otra; la obra calcula igual sin su biblioteca | Criterio 8 | Linux y Windows, pasan | — |
| `fifty_thousand_are_searched_at_once`, `store/tests/buscar_en_archivos.rs` | 50 000 resultados de dos bibliotecas de 25 000, por costo, en menos de 2 segundos | Criterio 8 | Linux y Windows, pasa | **No es una de 50 000, no son 200 ms y es un solo orden** |
| `each_use_says_where_it_is`, `store/tests/depurar.rs` | Lugar, clave, tipo, compuesto, si es de una versión, orden y cantidad | §9.4; criterio 9 | Linux y Windows, pasa. Usos inventados | **Rendimiento y total** |
| `uses_move_with_the_merge_and_come_back` y `a_matrix_is_not_merged_with_what_it_contains`, `store/tests/homologacion.rs` | Los usos se mueven al homologar y regresan al revertir | RN‑53 y RN‑54; criterio 9 | Linux y Windows, pasan. Usos inventados | Matrices reales: M1.3 |
| Prueba de uso de «Donde se usa», `desktop/usage/purge.rs` | Sin usos lo dice; lista matriz, concepto y versión; sube, baja y abre la matriz; se ve completa a 960 × 600 | §6.8; criterio 9 | Linux y Windows, pasa | Matrices reales: M1.3 |
| Las del anexo B | Deshacer y rehacer | §9.2; criterio 10 | Linux y Windows, pasan | Los huecos que dice cada renglón |
| `an_error_halfway_leaves_the_file_as_it_was` y `an_error_halfway_leaves_the_library_as_it_was`, `store/tests_in_place.rs` | Falla en cada uno de los 6 pasos de guardar: ni un byte cambia | §8.4.6, RN‑72 y RN‑73; criterio 10 | Linux y Windows, pasan | — |
| `crash_during_save_keeps_previous_version`, `crash_inside_the_in_place_save_keeps_previous_version` y `crash_recovery_also_works_when_saving_next`, `store/tests_recovery.rs`; `an_interruption_leaves_one_format_or_the_other` y `save_as_never_leaves_a_partial_file`, `store/tests_format9.rs` | Se termina el programa a media escritura: queda el archivo anterior o el nuevo, completo | Criterio 10 | Linux y Windows, pasan | **Corte al escribir un documento grande:** no está en el proyecto |
| Catálogo real | — | §11.3; criterio 11 | **No existe.** Será privada y local, fuera de GitHub | — |
| Tu recorrido | Los 27 pasos | Criterios 1 y 13 | **Manual y pendiente.** No cuenta como automática | — |

## Anexo B. Deshacer y rehacer, operación por operación

Es el punto de partida del paso 2. Los nombres de §9.2 no siempre son los del código: por ejemplo, `UpdateResource` es `SetResource`, `ApplyQuoteLines` es `ApplyQuotes`, `UpdateFromLibrary` es `UpdateResources`, y `PurgeResources` es un `Batch` de `RemoveResource`.

**Lo que se espera en todas:**

- Al guardar, el archivo dice lo mismo que la pantalla. Al abrir, sigue igual y sin correcciones.
- Deshacer regresa los datos con el mismo id, `uid` y referencias. Lo histórico no se borra: se agrega un registro que lo dice.
- Rehacer los deja otra vez como estaban.

«Al azar» quiere decir que lo cubre una prueba que mezcla pasos, guardados, deshacer y rehacer con semilla fija.

| Operación | Regla | Prueba que hay | Guardar y abrir | Deshacer después de guardar | Rehacer después de guardar |
|---|---|---|---|---|---|
| Agregar y editar un recurso | RN‑01, RN‑02 y RN‑08 a RN‑13; §8.4.6 | `random_editing_undoing_and_saving_always_leaves_a_valid_file` | Sí | Sí, al azar | Sí, al azar |
| Cambiar su clave | RN‑05, la única excepción | `undoing_a_saved_rename_of_an_inherited_repetition_asks_for_another_code` | Sí | Se rechaza si repite una clave, y pide otra | Sí, al azar |
| Cambiar su precio | RN‑20: agrega un registro «deshacer» | `undo_works_the_same_before_and_after_saving_and_the_file_keeps_what_happened` | Sí | Sí | Sí |
| Convertir de tipo | RN‑09 | La misma | Sí | Sí | Sí |
| Activar y desactivar | RN‑49 | `deactivating_and_reactivating_loses_nothing_even_after_saving` | Sí | Sí | Sí, al azar |
| Eliminar | RN‑45; §8.7 | `a_deleted_resource_returns_with_all_its_history_after_saving` | Sí | Sí, con todo su historial | Sí, al azar |
| Familias: agregar, renombrar, juntar y eliminar | RN‑29 a RN‑32 | `families_removed_and_merged_are_saved_and_return_after_saving`; `random_sequences_undo_and_redo_exactly` | Sí | Sí | **Falta:** solo en memoria |
| Monedas | RN‑14 y RN‑16: no toca el historial | `currencies_and_formulas_are_saved_in_place_and_undone_after_saving`; `random_projects_1` a `random_projects_3` | Sí | Sí | Sí, al azar |
| Fórmulas de costo | RN‑16 y RN‑22 | `currencies_and_formulas_are_saved_in_place_and_undone_after_saving` | Sí | Sí | **Falta** |
| Proveedores | RN‑34 | `random_projects_1` a `random_projects_3` | Sí | Sí, al azar | Sí, al azar |
| Cotizaciones: agregar, cambiar, anular y eliminar | RN‑35 a RN‑42 | `an_unapplied_quote_is_removed_with_its_files_and_returns_whole`; `a_voided_quote_stays_as_it_was_and_keeps_its_prices`; `random_projects_1` a `random_projects_3` | Sí | Sí | Al azar sí; **falta con sus documentos** |
| Aplicar precios | RN‑20 y RN‑41 | `undoing_everything_after_saving_never_gets_stuck`; `redo_after_saving_still_says_where_the_price_came_from` | Sí | Sí | Sí |
| Nota del historial | D‑147 | `only_the_note_of_a_record_changes_and_it_is_kept`; las tres al azar | Sí | Sí, al azar | Sí, al azar |
| Homologar y revertir | RN‑51 a RN‑54 | `what_is_saved_is_kept_when_undoing`; `any_order_leaves_what_a_separate_calculation_says` | Sí | Sí, revierte y conserva el registro | Sí, al azar |
| Depurar | RN‑47 | `undoing_returns_the_same_resource` | Sí | Sí | **Falta** para el lote completo |
| Copiar de una obra o biblioteca | RN‑28 y RN‑33 | `random_files_match_the_second_calculation` | Sí | Sí, al azar | Sí, al azar |
| Actualizar desde la biblioteca | §6.9 | `random_updates_match_the_second_calculation` | Sí | **Falta:** deshace antes de guardar | **Falta** |
| Pegar | RN‑07 a RN‑07e | `undo_goes_all_the_way_back_after_saving`; `undo_never_gets_stuck` | Sí | Sí | Sí |
| Campos del catálogo: crear, renombrar y eliminar | RN‑64 a RN‑67 | `an_ambiguous_reference_is_never_guessed`; `renaming_fixes_every_formula_and_undoes_in_one_step`; `a_used_field_is_not_removed_and_removing_undoes_whole` | Sí | Crear y renombrar, sí. **Falta** eliminar uno con valores | **Falta:** solo en memoria |
| Valores de los campos | RN‑64 a RN‑67 | Las mismas, y la prueba de uso de campos | Sí | **Falta** | **Falta** |
| Documentos | RN‑56 a RN‑62 | `a_removed_document_returns_with_undo_and_leaves_with_save_as` | Sí, obra y biblioteca | Sí | Sí |
| Columnas de las listas | D‑114 | `columns_are_kept_when_saving_closing_and_opening` | Sí | **Falta** | **Falta** |
| Todo mezclado | §9.2 | `todo_junto.rs` mezcla solo lo de M1.2.4 | Parcial | **Falta** | **Falta** |

«Falta» quiere decir que no encontré una prueba que lo compruebe, no que falle. Enviar a la biblioteca no es un comando de §9.2: guarda en otro archivo y la obra no cambia; lo comprueba `random_sends_match_the_second_calculation`.

## Anexo C. Los 44 pasos originales

El número de la izquierda dice la entrega y el paso: 5.3 es el paso 3 de M1.2.5. Los originales están en `CIERRE_M1.2.4.md` (§4), `CIERRE_M1.2.5.md` (§4), y en la sección de Windows de `ENTREGA_M1.2.6.md`, `ENTREGA_M1.2.7.md` y `ENTREGA_M1.2.8.md`, todos en `docs/`.

| Original | Paso nuevo | Comprobación que se conserva | Resultado esperado |
|---|---|---|---|
| 4.1 (M1.2.4) | 2 | Copiar con encabezados a Excel de verdad, cambiar precios y pegar | Cambian solo esos precios |
| 4.2 (M1.2.4) | 2 | Un renglón vacío en medio | Conserva su lugar y no recorre a los demás |
| 4.3 (M1.2.4) | 1 | Pegar una hoja propia y revisar la vista previa | Se ve cada renglón y qué dato es cada columna |
| 5.1 (M1.2.5) | 4 | Dos proveedores, y un nombre repetido | El repetido no se acepta |
| 5.2 (M1.2.5) | 5 | Precio por caja de 100 m, con IVA | $1,160 por caja son $10.00 por metro sin IVA |
| 5.3 (M1.2.5) | 6 | Segunda cotización y comparativo | El de $9.80 sale como el más bajo |
| 5.4 (M1.2.5) | 6 | Elegir los más bajos y aplicar | La vista previa dice $9.10 y $9.80, y queda en $9.80 |
| 5.5 (M1.2.5) | 6 | Ctrl+Z y Ctrl+Y de un precio aplicado | Regresa a $9.10 y vuelve a $9.80 |
| 5.6 (M1.2.5) | 7 | Otra del mismo proveedor y día, diez veces más baja | Los dos avisos completos, y no la elige sola |
| 5.7 (M1.2.5) | 8 | Cambiar, eliminar y anular lo aplicado | No deja cambiar ni eliminar. Al anular, el precio sigue |
| 5.8 (M1.2.5) | 9 | Nota de un registro del historial | Cambia la nota y nada más |
| 5.9 (M1.2.5) | 9 | Precio reciente con 10 días | Quedan los más viejos; MAT-007 no sale |
| 5.10 (M1.2.5) | 14 | Guardar, cerrar y abrir con cotizaciones | Precio, proveedores, cotizaciones y nota siguen igual |
| 6.1 (M1.2.6) | 15 | Crear la biblioteca | Activa y con 0 recursos |
| 6.2 (M1.2.6) | 15 | Enviarle cinco | Dice cuántos y a cuál. La obra no cambia |
| 6.3 (M1.2.6) | 16 | F5 en Materiales de otra obra | Se ven los cinco con su fuente |
| 6.4 (M1.2.6) | 16 | Copiarlos, Ctrl+Z y Ctrl+Y | Llegan con su precio, se quitan y regresan |
| 6.5 (M1.2.6) | 17 | Copiar otra vez uno ya copiado | No se repite; ofrece conservar o actualizar solo su precio |
| 6.6 (M1.2.6) | 18 | Cambiar un precio en la biblioteca y actualizar | Sale solo ese y cambia solo su precio |
| 6.7 (M1.2.6) | 18 | Cambiar unidad y precio de otro, y «Marcar todo» | El precio no se puede marcar y se ven las dos unidades. La unidad queda sin marcar |
| 6.8 (M1.2.6) | 18 | Pesos y dólares contra solo pesos | Pregunta si los dólares se conservan o quedan en cero |
| 6.9 (M1.2.6) | 17 | Insert, escribir, «Catálogo» y cancelar | La caja sigue con lo escrito |
| 6.10 (M1.2.6) | 19 | Copiar el archivo en el Explorador y registrarlo | Enseña los dos y no cambia nada hasta elegir |
| 6.11 (M1.2.6) | 18 | Esc con la comparación abierta | Nada cambia |
| 7.1 (M1.2.7) | 20 | Mover el parecido, cerrar y abrir la pestaña | Regresa a 80 %. Tú dices si lo que propone tiene sentido |
| 7.2 (M1.2.7) | 21 | Homologar dos repetidos | La lista enseña solo el que se conserva |
| 7.3 (M1.2.7) | 21 | Unir dos con distinta unidad | No deja y dice por qué |
| 7.4 (M1.2.7) | 21 | Unir uno con dólares en otro de solo pesos | Pide aceptar los dólares que se dejarían de usar |
| 7.5 (M1.2.7) | 22 | Filtro Homologados y abrir uno | Dice cuál lo sustituye y conserva su historial |
| 7.6 (M1.2.7) | 22 | Homologar en otro al que se conservó | Pide revertir primero |
| 7.7 (M1.2.7) | 24 | Guardar, cerrar, abrir y revertir | Regresa como estaba |
| 7.8 (M1.2.7) | 23 | Pegar un renglón con la clave de un sustituido | Lo rechaza y dice cuál es el vigente |
| 7.9 (M1.2.7) | 25 | Depurar: marcar y cancelar, desactivar uno, eliminar otro y Ctrl+Z | Al cancelar nada cambia, los otros dicen su motivo y Ctrl+Z regresa |
| 7.10 (M1.2.7) | 27 | Medir los duplicados en tu computadora | Deja los tiempos en su carpeta. Solo se anotan |
| 8.1 (M1.2.8) | 10 | Adjuntar un PDF, un DWG y una foto de iPhone | Entran los tres |
| 8.2 (M1.2.8) | 11 | Columna Documentos adjuntos, doble clic y abrir cada uno | Abre con su programa; si no hay, lo dice y ofrece una copia |
| 8.3 (M1.2.8) | 11 | Guardar una copia del PDF | Abre igual que el original |
| 8.4 (M1.2.8) | 10 | Adjuntar un Excel viejo (.xls) | Lo rechaza y dice qué hacer |
| 8.5 (M1.2.8) | 14 | Quitar la foto, Ctrl+Z, guardar, cerrar y abrir | La foto sigue |
| 8.6 (M1.2.8) | 5 | Adjuntar la cotización del proveedor en su cotización | El botón dice cuántos documentos tiene |
| 8.7 (M1.2.8) | 12 | «Calibre» y el calculado «Costo por kilo», con uno sin peso | Dice qué le falta y no inventa un número |
| 8.8 (M1.2.8) | 13 | «Merma» y «Flete» con Excel, y la fecha 01/02/2026 | Excel dice 12.5 % y no 1250 %. La fecha se pregunta |
| 8.9 (M1.2.8) | 15 y 16 | Enviar con documentos y traer sin ellos | A la biblioteca llegan; a la otra obra, no |
| 8.10 (M1.2.8) | 26 | Respaldar en .zip obra y biblioteca, y restaurar | Abren con sus documentos y campos |

El paso 3 es el único nuevo: viene del diseño, §11.3, que pide buscar los recursos que tú indiques.

## Anexo D. Lo que dice el manual original

Leí las páginas en el PDF original, con sus imágenes. **El diseño coincide con ellas.** La única cita equivocada está en el roadmap (sección 7).

| Tema | Página | Qué documenta OPUS [D] | Cómo está NEODAPUS |
|---|---|---|---|
| Catálogos de recursos | 60 a 69 | Un catálogo por naturaleza, ocho en total, y «Todos». Alta, modificar, eliminar, copiar, pegar y buscar | Igual. Que lo que tiene historia se desactive en vez de eliminarse es regla propia (DP‑15) [A] |
| F5 | 62 a 65 | Depende de dónde se llama. Desde el presupuesto busca matrices, y puede agregarlas o reemplazar la del concepto. Desde un catálogo pasa lo elegido a esa vista. Busca por descripción si no se cambia; con todas las palabras o alguna. Los resultados se ordenan por cualquier columna | Desde los catálogos y «Todos». Matrices, en M1.3. No hay catálogo en internet |
| Botón «Catálogo» | 61 | En la ventana de alta abre la búsqueda de ese catálogo; desde «Todos», en todos | Igual. En renglones de cotización y en el campo Proveedor se abre con su botón y no con F5, porque F5 no actúa dentro de un texto o una ventana (DP‑9) [A] |
| Familias y herramientas | 116 a 121 | Familias y subfamilias, depurar, homologar claves, insertar componente, cambiar familia y adjuntar archivo | Todo menos insertar componente, que es de M1.3 |
| Matrices donde se usa | 120 | Abre abajo una lista con compuesto, clave, descripción, unidad, cantidad, rendimiento y total. Con una matriz elegida se vuelve a consultar para saber dónde se usa esa | La consulta y el recorrido ya están, con usos inventados. Los reales, en M1.3 |
| Catálogo de referencia | 146 y 147 | Dos usos: tomar recursos de ahí y guardarlos ahí. Vive en un servidor de datos | Es la biblioteca, en un archivo aparte (DP‑1 y DP‑2) [A] |
| Campos y fórmulas | 35 a 38 | 20 operadores y 23 funciones: aritmética, comparaciones, condiciones, texto, fecha y hora, e IIF | Solo aritmética, paréntesis, referencias y cuatro funciones. Lo demás está en la decisión 4 |
| Actualizar precios desde Excel | 243 y 244 | Archivo, hoja, celda de cada columna, renglón de inicio y de fin. Cambia el costo cuando coinciden clave y unidad; todos o confirmando cada uno | No está. Decisión 4 |
| Liga Office | 122 a 128 | Ligar una celda en vivo, exportar (125 y 126) e importar (127 y 128) | La liga viva queda fuera (D‑137) [A]. Importar y exportar, en M1.9 |

## Anexo E. Qué cambió en esta revisión

1. **La búsqueda.** El plan anterior daba a entender que hoy cumple 200 ms. Con datos más parecidos a los reales, la más pesada no cumple. Se agregaron las medidas, sus condiciones, lo que se sabe de los 257 ms y cómo se medirá.
2. **Criterio 4.** Pasó de «se cumple» a «a medias»: la prueba compara el costo en los cuatro esquemas, pero no los renglones de la hoja.
3. **Criterio 9.** Se agregó que nadie comprueba el rendimiento y el total de cada uso.
4. **Criterio 10.** Se agregó la matriz del anexo B, con los huecos marcados.
5. **F5.** Buscar materiales se hace desde los catálogos. Insertar matrices desde la hoja es de M1.3 y no es una falla.
6. **Orden de los pasos.** Se mide en el paso 3, se corrige en el 5 y se acepta en el 6.
7. **Cierre en dos fases.** El commit candidato no lleva tu aprobación. Los criterios 1 y 13 quedan para ti.
8. **Decisiones 2, 4, 5 y 6.** El cierre condicionado de 2b, la etapa como propuesta propia, las siete pruebas del renombrado y el texto sobre carpetas sincronizadas sin afirmar que fallan.
9. **Recorrido.** Cada paso dice dónde empieza, qué debe pasar, cuándo está mal y qué guardar. El anexo C sigue los 44 originales.
10. **Pruebas ignoradas.** Se nombran las cuatro, con su motivo, su comando y su resultado.
11. **Documentos.** Rutas exactas; `docs/ENTREGA_M1.2.md` se crea; seis correcciones al roadmap, con la página de exportar a Excel.

**Lo que esta revisión no pudo resolver:** los tiempos en Windows, por qué una corrida dio 257 ms, cómo se comporta con Excel y Windows de verdad, tu lista, que no he recibido, y comparar contra OPUS funcionando.

## Anexo F. Qué se corrigió en el paso 5

El plan aprobado no cambia. Esto dice qué salió de los pasos 1 a 4 y cómo quedó. Las reglas nuevas están en el diseño, revisión 2.32.

| Qué salió | De dónde | Cómo quedó | Prueba |
|---|---|---|---|
| Excel quita ceros a las claves o las vuelve fechas | Auditoría, M‑1; autorizado por Antonio (D‑196) | La vista previa avisa y no cambia ninguna clave (RN‑07f) | `excel_al_pegar.rs`, `app/excel.rs` y la prueba de uso u340 y u342 |
| Un error de Excel entraba como dato | Auditoría, M‑2; autorizado y ampliado por Antonio (D‑196) | Se rechaza el renglón completo y se dice cuál error (RN‑07g) | Las mismas y u341 |
| Al guardar una obra que ya no estaba en su lugar se creaba otra | Auditoría, m‑5; autorizado por Antonio (D‑196) | El guardado se detiene, no crea nada y conserva los cambios (RN‑72a) | `obra_movida.rs` y u343 |
| «Guardar como» sobre la obra movida borraba lo que otra sesión guardó | Revisión aparte de `ac7fd85` (D‑216) | Se reconoce por su identidad y se detiene si alguien la cambió; otra obra no se sustituye (RN‑72a) | `obra_movida.rs` |
| Un respaldo de la misma obra, si otra sesión ya la cambió | Revisión aparte de `fbbdf04`, M‑2; aprobado por Antonio (D‑217) | No se sustituye y pide un nombre nuevo | `obra_movida.rs` |
| Un documento quitado no regresaba al guardar en la movida | Revisión aparte de `fbbdf04`, m‑7 | Se conserva antes de escribir, leyéndolo de ella | `a_removed_document_comes_back_after_saving_in_the_moved_one` |
| Un respaldo idéntico a lo último que guardó la sesión sí se sustituía, aunque otra ya hubiera cambiado la obra | Auditoría final de ChatGPT sobre `3dc6977`, enviada por Antonio | Manda que la obra cambió, no en qué se distingue la copia (D‑218) | `a_backup_equal_to_the_last_save_is_kept_if_another_session_changed_the_project` |
| Cinco detalles de «Guardar como»: mensajes sin salida, una obra que no abre y una prueba | Revisión aparte de `e5064b8`; autorizados por Antonio (D‑220) | Corregidos | `obra_movida.rs`, `tests_documents.rs` y `new_file.rs` |
| Faltan «No está entre», «Y no» y «O no» en los filtros | Auditoría, m‑4 | No se construyó. Anotado en el diseño, §7.2, y en el roadmap | No lleva |
| «Deshacer» se atoraba con dos familias del mismo nombre | Paso 2, obras al azar | Regresa y se juntan (RN‑32a, D‑197) | `familia_que_regresa.rs`, `todo_m12.rs` y 600 obras al azar corridas aparte |
| Renombrar un campo de la hoja con `[ Peso ]` | Decisión 5 | Ya se puede | `renombrar_campo_de_la_hoja.rs`, los siete casos |
| La búsqueda pasaba de 200 ms | Paso 3 | Las claves de orden se calculan una sola vez (D‑197) | `searching_with_keys_gives_the_same_order_as_before` y la medición de GitHub |
| Cinco pruebas escribían sin comparar | Auditoría, m‑1 | Ahora comparan contra un resultado escrito | `verificacion_ciclo.rs`, `auditoria_copias.rs` (dos), `auditoria_listas.rs` y `verificacion_resto.rs` |
| Casos que solo probó la auditoría | Auditoría, m‑2 | Ya son pruebas del proyecto | `auditoria_general.rs`, `versiones_congeladas.rs`, `tests_format9.rs` y u344 |
| El origen «edición masiva» no lo usa ninguna función de M1.2 | Auditoría, m‑3 | No cambia: el archivo lo admite y se queda sin uso | No lleva |
| El plan contó 86 reglas y son 88 | Auditoría, m‑6 | Corregido arriba | No lleva |
