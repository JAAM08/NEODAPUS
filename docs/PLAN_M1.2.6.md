# M1.2.6: biblioteca de recursos y F5

> **Estado: propuesta, sin aprobar; nada construido.** Plan del 25/12/2026.

Plan de trabajo para tu aprobación. Revisado sobre el código que cerraste, commit 1dc018e.

**Todavía no se construye nada.** El programa no se tocó y no se subió código. Al terminar esta entrega vas a poder guardar tus recursos en una biblioteca propia, buscarlos con F5 desde cualquier obra, copiarlos y poner al día sus precios viendo antes qué cambia.

Las páginas son las impresas del manual de OPUS (en el PDF, súmale 2). **[D]** lo dice el manual, **[R]** se deduce de él y **[P]** es decisión propia de NEODAPUS.

## 1. Lo que decides tú

Son cuatro. Si apruebas el plan sin cambios, tomo mis recomendaciones.

### Decisión 1. Cómo se edita la biblioteca

En OPUS el catálogo de referencia es una obra más [D, pág. 147], así que se edita abriéndola [R]. **Recomiendo lo mismo:** «Editar biblioteca» la abre en la ventana en lugar de la obra, con los mismos catálogos, familias, proveedores, cotizaciones y Ctrl+Z, y sin la hoja de presupuesto.

Consecuencia: para corregir algo a mano dentro de la biblioteca sales de la obra un momento. Buscar, copiar, comparar y enviar se hacen sin salir de ella. La otra opción, tener las dos abiertas y editables a la vez, pide otra forma de guardar y de deshacer, y es más fácil cambiar el archivo equivocado.

### Decisión 2. Cómo se corrige un envío equivocado

La biblioteca es otro archivo. Lo que envías desde la obra se guarda ahí en ese momento, y Ctrl+Z en la obra no lo regresa. **Recomiendo que el programa guarde por su cuenta una copia de la biblioteca antes de cada envío** y conserve las cinco últimas en una carpeta junto a ella, con la opción «Regresar a la copia anterior».

Consecuencia: verás esa carpeta en tu equipo. Sin las copias, un envío mal hecho se corrige recurso por recurso.

### Decisión 3. Tres ajustes al diseño que aprobaste

| Qué decía el diseño | Qué recomiendo | Por qué |
|---|---|---|
| Todo lo copiado lleva una liga a su origen, también si viene de otra obra | La liga es solo con bibliotecas. Lo copiado de otra obra lleva una nota en su historial: «Copiado de la obra…». Si allá ya tenía liga con una biblioteca, la conserva | «Comparar» trabaja con bibliotecas. Además, una obra de M1.1 que no se ha vuelto a guardar cambia los identificadores de sus recursos cada vez que se lee, y la liga quedaría apuntando a nada. Lo comprobé |
| Una biblioteca hecha con un NEODAPUS más nuevo se abre solo para consulta | Rechazarla con un aviso que pide actualizar el programa, como ya pasa con las obras | Un programa viejo no sabe qué significan los datos nuevos y podría copiar un precio mal leído |
| Desde el buscador también se transfiere arrastrando | Dejarlo para M1.3, con la hoja. Aquí se usan Intro, doble clic o el botón | El manual lo describe para la hoja [D, pág. 64], donde importa en qué renglón sueltas. En un catálogo no cambia nada |

### Decisión 4. Cuándo se sube a main

Recomiendo lo mismo que en M1.2.5: **dos subidas directas a main**, una a la mitad y otra al final, cada una después de las pruebas completas en Linux y de la revisión de una sesión que no construyó. GitHub corre Linux y Windows en las dos. Subir no cierra: M1.2.6 queda abierta hasta que tú lo digas.

## 2. Qué entra

| Qué vas a poder hacer | De dónde sale | Origen |
|---|---|---|
| **Bibliotecas.** Crear una, registrar varias, elegir la activa, consultarla y editarla. Si se mueve de carpeta, se busca y se reconoce | Diseño §4.2, DP‑1 y DP‑2 | [P]. OPUS usa una sola obra designada [D, págs. 146 y 147] |
| **F5 en los catálogos.** Abre el buscador con el foco en la lista. En un texto, una celda en edición o una ventana no hace nada nuevo. En la hoja sigue siendo la búsqueda global, y Ctrl+F no cambia | DP‑9, §6.4, D‑120 | F5 según el lugar: [D] pág. 62. En qué lugares: [P] |
| **Buscar en varios lugares.** Biblioteca activa, otras obras y la obra, con la columna «Fuente» | §6.4 | [D] págs. 63 a 65: lista de obras abiertas al menos una vez y columna «Proyecto» |
| **Filtro «precio de hace más de N días»** en el buscador | §6.4 | [P]. Estaba en el diseño y no se construyó en M1.2.4 |
| **Copiar a la obra** uno o varios, con vista previa y un solo Ctrl+Z | §6.9, RN‑28 y RN‑33 | Transferir varios: [D] pág. 63. Vista previa: [P] |
| **Alta por clave.** Al teclear una clave nueva, se busca en la obra y luego en la biblioteca, y se ofrece copiarla | §6.1 | [D] pág. 55 |
| **Comparar y actualizar.** Enseña qué cambió en cada recurso ligado; marcas recursos y datos, y confirmas | §4.2 y §6.9 | [P]. OPUS copia precios de otra obra [D, pág. 242]; su ventana no muestra una comparación |
| **Enviar a la biblioteca** recursos de la obra, con la misma comparación | §4.2 | [P] |
| **Proponer enviar cada recurso nuevo.** Opción apagada al inicio | §4.2, punto 6 | En OPUS es una casilla y agrega directo [D, pág. 147]. Preguntar antes es [P] |

### Qué queda fuera

| Función | Etapa |
|---|---|
| Duplicados, homologar, depurar y «dónde se usa» | M1.2.7 |
| Copiar adjuntos y valores de campos personalizados entre archivos. Si un recurso los trae, la vista previa lo dice | M1.2.8 |
| F5 desde la hoja y desde un desglose, reemplazar matriz, desglosar un resultado y pasar sus componentes [D, págs. 10, 64 y 65] | M1.3 |
| Copiar la composición de una matriz o de un compuesto. Hasta M1.3 solo se copia su ficha con el costo capturado | M1.3 |
| Pegar conceptos en la hoja y que tomen su matriz de la biblioteca [D, pág. 146] | M1.3 |
| Actualizar precios por porcentaje, por familia o copiándolos de otra obra [D, pág. 242] | M1.9 |
| Catálogo en línea ECOSTOS [D, pág. 65] | Fuera de alcance |

## 3. Cómo se copia un recurso

Es la parte más delicada: cada archivo tiene sus propias familias, proveedores, monedas y fórmulas. El diseño no lo definía todo; lo que falta queda así, y es [P].

| Dato | Qué pasa al copiar |
|---|---|
| Clave, descripción, unidad, subtipo, datos del tipo, índices y fórmulas propias | Se copian iguales |
| Costo nacional, extranjero y su fecha | Se copian iguales, sin convertir. Si la moneda nacional es otra, o la obra no tiene esa moneda extranjera, el recurso no se copia y se dice por qué |
| Fórmula propia con un importe fijo, como «mínimo 60» | Ese 60 está en la moneda de la obra. Si los dos archivos usan una moneda de obra distinta, el recurso no se copia. El diseño no lo contemplaba |
| Tipo de cambio y fórmulas generales | No se copian: manda la obra. Por eso el costo final puede cambiar, y la vista previa enseña los dos |
| Familia | Se busca por nombre y se crea si no existe (RN‑33) |
| Proveedor | Se busca por nombre. Si no existe, o tiene otro RFC, el recurso entra sin proveedor. Una casilla permite agregarlo |
| Historial, cotizaciones y homologaciones | Se quedan en su archivo. El recurso empieza con un registro que dice de dónde vino |
| Recurso inactivo | Se ve si pides «incluir inactivos», pero no se copia (RN‑49, D‑086). Un homologado no aparece |
| Clave que ya existe en esa naturaleza | Se queda el recurso de la obra. Puedes tomar solo el precio, si la unidad es la misma, o copiarlo con la clave que sigue. El manual también busca primero en la obra [D, pág. 55] |

### Al comparar y actualizar

- Nada viene marcado. Un botón marca todos los precios.
- Cada costo dice quién cambió: la biblioteca, la obra o las dos. La liga ya guarda el precio que se copió.
- Un costo vacío en la biblioteca nunca borra el de la obra. Uno en cero, uno más viejo que el de la obra o uno de un recurso inactivo allá se avisan aparte.
- La unidad no se cambia si el recurso tiene cotizaciones: es el candado que aprobaste en M1.2.5.
- El cambio queda en el historial con origen «biblioteca», y un Ctrl+Z regresa todo, también la liga.

## 4. Huecos entre el diseño y el programa

Lo revisé en el código y con pruebas en una copia aparte.

| Lo que encontré | Qué se hace |
|---|---|
| **Copiar tal cual mezcla los datos y nadie protesta.** Pasé un recurso de una obra a otra: su familia «Eléctrico» quedó como «Plomería», su proveedor pasó a ser otro y 5 dólares se leyeron como 5 euros | La copia pasa por una sola función que traduce familia, proveedor y moneda. Ninguna pantalla copia por su cuenta |
| **Actualizar no renovaría la liga.** El programa ignora una liga nueva al modificar un recurso, así que la siguiente comparación usaría el precio viejo como referencia | Un comando propio cambia los datos y la liga juntos, y los deshace juntos |
| **Dos archivos con la misma identidad.** Si copias la biblioteca con el Explorador de Windows, las dos dicen ser la misma | No se registran las dos. El programa lo explica y eliges cuál se queda |
| **Los resultados se guardan por número interno,** que se repite entre archivos | Cada resultado lleva su fuente y su identidad |
| **La biblioteca no se puede editar todavía.** Los comandos, Ctrl+Z y las pantallas solo conocen obras | Es la base de la decisión 1 |
| **La biblioteca no tiene criterio de redondeo.** La obra sí | Usa el normal del programa y lo dice. Al copiar, el costo final se calcula con el de la obra |
| **La lista de obras recientes guarda ocho.** OPUS ofrece todas las que se han abierto [D, pág. 65] | Las ocho recientes más «Agregar obra…» para buscar otra |
| **Una biblioteca grande tarda en abrir.** Con 50 000 recursos medí 1.4 s para abrirla y entre 0.02 y 0.04 s para buscar. Agregar muchos de golpe se hace cada vez más lento | Se abre en segundo plano y se conserva mientras no cambie. Se acelera el alta en bloque |

## 5. Los archivos no cambian de formato

**No hay migración.** La obra se queda en el esquema 8 y la biblioteca en el 3. La liga con la biblioteca, el origen «biblioteca» y la nota del historial ya tienen su lugar desde M1.2.1. Qué bibliotecas tienes registradas y cuál es la activa se guarda en tu equipo, no en la obra.

- Una obra guardada con M1.2.6 abre en M1.2.5 y conserva sus ligas.
- La obra abre y calcula igual aunque borres la biblioteca.
- La versión que se anota en los archivos pasa a 0.1.0-m1.2.6, como en cada entrega.
- El tipo de cambio sigue siendo manual. Nada de esta entrega usa internet.

## 6. Casos que intentan romperlo

Se escriben antes que el programa, como en M1.2.5. Un segundo cálculo, hecho aparte, dirá qué debió llegar a la obra, con miles de copias al azar entre archivos distintos. También se pondrán errores a propósito: si uno pasa sin que falle una prueba, falta una prueba.

| Se intenta | Debe pasar |
|---|---|
| Copiar entre archivos donde el mismo número interno es otra familia, otro proveedor u otro recurso | Llega con sus propios datos, comparados uno por uno |
| Obra en dólares y biblioteca en pesos; extranjera distinta, ausente o al revés; obra de M1.1 sin moneda; mismo dólar con otro tipo de cambio | Se copia el costo exacto en su moneda o no se copia. Nunca se convierte |
| Clave repetida en la obra, dos iguales en lo marcado, la misma clave en otra naturaleza, «Ácido» y «acido» | No se crea una repetida ni se cambia el recurso equivocado |
| Cambiar la biblioteca con la vista previa abierta | Se detiene y se vuelve a comparar. No se aplica lo que ya no es |
| Dos ventanas enviando a la misma biblioteca | La segunda se rechaza completa y dice qué cambió. No se pierde nada de la primera |
| Biblioteca dañada, vacía, borrada a mitad de la búsqueda, en una carpeta sin permiso, o una obra con la extensión cambiada | Un aviso claro. La obra sigue abierta y sin cambios |
| Biblioteca de los esquemas 1 y 2, y una más nueva que el programa | Las viejas abren y no se modifican al buscar. La nueva se rechaza |
| Corte de luz o disco lleno a mitad de un envío | La biblioteca queda como estaba y la obra también |
| Copiar, guardar, deshacer, rehacer, cerrar y abrir en cualquier orden | Todo regresa, también las familias que se crearon. El historial no miente sobre el origen |
| Un recurso inactivo o con clave repetida heredada | El inactivo no se copia ni se envía. El repetido no se envía sin otra clave |
| F5 con el foco en la lista, en un filtro, en una celda, en la ficha y con el buscador abierto | Solo abre desde la lista. Se prueba con teclas reales |
| Cancelar en cualquier paso | No cambia ningún archivo, ni un byte |

## 7. Orden de trabajo

| Paso | Qué se construye | Se da por bueno cuando |
|---|---|---|
| 1. Casos y reglas | Los casos de la sección 6, el segundo cálculo y la función única que traduce un recurso entre archivos | Los dos cálculos coinciden y se detectan los errores puestos a propósito |
| 2. Bibliotecas | Crear, registrar, elegir la activa, ubicar una que se movió, consultar y editar | La biblioteca se edita con los mismos catálogos y no se confunde con una obra |
| 3. Buscador y F5 | Fuentes, columna «Fuente», filtro de días y carga en segundo plano | Da lo mismo que una consulta de referencia, fuente por fuente |
| 4. Copiar | Vista previa, claves que ya existen y alta por clave | Pasan todos los casos de copia |
| **Revisión 1** | Otra sesión intenta romper los pasos 1 a 4. Se corrige junto | Sin defectos críticos ni altos. Primera subida |
| 5. Actualizar | Comparación, selección y confirmación | Detecta exactamente lo que cambió y aplica solo lo marcado |
| 6. Enviar | Comparación, copia previa de la biblioteca y propuesta de recursos nuevos | Si algo falla, los dos archivos quedan como estaban |
| 7. Cierre | Pantallas de 1366 × 768 y 960 × 600, documentos y revisión 2 | Segunda subida. Linux y Windows pasan sobre el mismo commit |

Se tocan sobre todo app/ports.rs, app/resource_search.rs, app/command.rs, store/library.rs, desktop/app.rs y dialogs/resource_search.rs. Son nuevos el módulo que copia entre archivos y la vista Biblioteca.

## 8. Cuándo se da por terminada

| Criterio | Origen |
|---|---|
| Con 50 000 recursos, una búsqueda responde en menos de 200 ms en GitHub | Diseño |
| Copiar 200 recursos deja 200 ligas y no cambia la biblioteca | Diseño |
| Cambiar la biblioteca no cambia la obra, y la obra abre y calcula igual con la biblioteca borrada | Diseño |
| «Comparar» detecta exactamente lo que cambió y solo se aplica lo marcado y confirmado | Diseño |
| F5 y Ctrl+F cumplen sus reglas con teclas reales. Un inactivo no se transfiere | Diseño |
| Cada dato copiado coincide con el del segundo cálculo, y ningún importe cambia de moneda | Agregado |
| Un envío que falla no cambia ningún archivo, y uno equivocado se regresa con la copia anterior | Agregado |
| Abrir una biblioteca grande no congela la ventana | Agregado |
| El Mini Súper sigue al centavo y ninguna de las 666 pruebas actuales se quita ni se debilita | Agregado |

### Qué pruebas tú

Con el .exe y copias de dos obras: crea una biblioteca, envíale recursos de la primera, abre la segunda, tráelos con F5, cambia un precio en la biblioteca y actualiza. En Windows interesa además guardar la biblioteca en la carpeta donde de verdad la vas a tener.

## 9. Riesgos que quedan

| Riesgo | Cómo se cuida |
|---|---|
| Una biblioteca en OneDrive o en red, abierta en dos equipos | Dentro del mismo archivo, la segunda sesión se rechaza. Si OneDrive hace dos copias, el programa no puede juntarlas; al registrar la segunda, avisa |
| Un precio bien copiado pero viejo | La fecha se ve en el buscador, en la vista previa y en el filtro de días |
| Dos recursos distintos con la misma clave en la obra y en la biblioteca | La vista previa enseña las dos descripciones y unidades. Decidir si son el mismo es tuyo |
| Matrices y compuestos sin su composición | La vista previa lo dice hasta M1.3 |
