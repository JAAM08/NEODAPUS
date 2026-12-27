# M1.2.7: duplicados y homologación de recursos

> **Estado: propuesta en revisión.** 26/12/2026. Las siete decisiones llevan recomendación, pero Antonio todavía no las aprueba. No se ha construido nada.
> Revisado sobre el código de M1.2.6 (`a129b06`). Las reglas RN, DP y § están en `DISEÑO_M1.2.md`, y las D en `BITACORA.md`.

Al terminar esta entrega vas a poder encontrar recursos repetidos en tus catálogos, quedarte con uno y sustituir a los demás, viendo antes qué cambia y pudiendo regresarlo después.

**En M1.2.7 no cambia ningún importe del presupuesto.** Los conceptos todavía no toman su precio de los recursos: eso llega con las matrices, en M1.3. Lo que se deja listo y probado es que, cuando lleguen, sustituir un recurso no pierda un precio ni lo lea en otra unidad.

La referencia funcional es el manual original de OPUS, Módulo 1. Las páginas son las impresas (en el PDF, súmale 2). Cada punto lleva una marca:

- **[D]** Documentado en OPUS, con su página.
- **[R]** Se deduce del manual, o es un requisito técnico para cumplir lo aprobado.
- **[P]** Regla propia de NEODAPUS. Dice si ya la aprobaste o si falta.

En este plan, «el que se queda» es el recurso que se conserva y «los sustituidos» son los que se homologan en él.

## 1. Lo que decides tú

Son siete. La 1, la 5 y la 6 cambian algo que el diseño aprobado ya decía. Las demás no están definidas en el manual, en el diseño ni en la bitácora. Si apruebas el plan sin cambios, tomo mis recomendaciones.

### Decisión 1. Recursos parecidos que tienen otra medida

El diseño propone como posibles repetidos los que comparten al menos 80 % de sus palabras. Lo probé con descripciones de material eléctrico:

| Descripciones | Con la regla del diseño | Con mi propuesta |
|---|---|---|
| Cable de cobre suave con aislamiento THW-LS 75 grados 600 V **calibre 10** AWG, y el mismo en **calibre 12** | 88 %: los propone | No los propone |
| Interruptor termomagnético tipo QO 1 polo **20 A** 120/240 V 10 kA Square D, y el mismo de **30 A** | 87 %: los propone | No los propone |
| Cemento gris CPC 30R saco 50 kg, y Cemento gris CPC-30R **en** saco **de** 50 kg | 78 %: no los propone | 100 %: los propone |

**Recomiendo** que solo se propongan si traen los mismos números y que no cuenten palabras como «de», «en» o «con». Un calibre 10 y un 12 son dos materiales distintos, y una lista llena de ellos invita a unir lo que no es igual. Los colores y las marcas sí pueden salir, con la palabra distinta resaltada.

Lo que te cuesta: «Clavo de 2"» y «Clavo de 2 pulgadas» no se proponen solos. Se pueden unir a mano, como en OPUS.

### Decisión 2. Cuando al que se queda le falta una parte del precio

Ejemplo: el cable A cuesta $100 + 5 USD y el cable B cuesta $90. Si se queda B, los 5 USD ya no estarían en ningún lado. Tu regla del 26 de diciembre pregunta cuando se *toma* un precio de otro archivo. Aquí no se toma ninguno: el de B no cambia (RN‑53, aprobada).

1. **Avisar y pedir que lo aceptes en cada recurso.** Sin aceptarlo, ese recurso no se sustituye. Los demás sí.
2. Solo avisar.
3. No permitirlo hasta que B tenga las dos partes.

**Recomiendo la 1.** Vale igual si B no tiene ningún precio. Un $0.00 escrito sí es un precio: se avisa, pero no se pide aceptarlo, como ya decidiste para copiar y comparar. Si quieres en B el precio de A, lo cambias en B y queda en su historial.

### Decisión 3. Dónde se ven los sustituidos

Hoy las listas enseñan todos los estados. Después de unir tres cementos, seguirías viendo los tres.

**Recomiendo** que no salgan en las listas normales y que el filtro de estado tenga una opción «Homologados» para consultarlos y regresarlos. En la ficha del que se queda se ve a quiénes sustituyó. El manual dice cuál se conserva, pero no dónde quedan los otros.

### Decisión 4. Homologar dentro de una biblioteca

La biblioteca se edita con los mismos catálogos que la obra, así que propongo que también ahí se pueda homologar. Falta decidir qué ven las obras que ya habían copiado un recurso que después se sustituyó en ella. Ejemplo: tu obra trae el cable X, ligado a la biblioteca, y ahí X quedó sustituido por Y.

1. **La obra no cambia sola.** Al comparar dice «en la biblioteca lo sustituye Y» y no ofrece el precio de X, que ya nadie actualiza. Si quieres Y, lo copias con F5 y homologas X en Y dentro de la obra.
2. Al comparar, ofrecer el precio de Y para el X de la obra.

**Recomiendo la 1.** Con la 2, un recurso recibiría el precio de otro sin que hayas dicho en esa obra que son el mismo.

### Decisión 5. «Depurar» mientras no haya matrices

Depurar elimina los recursos que no se usan en la hoja [D, págs. 40 y 117]. Hasta M1.3 el programa no sabe cuáles usarás, así que la lista traería casi todo el catálogo. Ya aprobaste que avise y pida una confirmación reforzada (RN‑47), pero ahí la lista viene marcada y tú desmarcas.

1. **Construirla ahora, sin nada marcado hasta M1.3.** Tú marcas lo que se elimina.
2. Construirla ahora con todo marcado, como dice el diseño.
3. Dejar el botón apagado hasta M1.3.

**Recomiendo la 1.** Al llegar las matrices se regresa a lo aprobado. En una biblioteca no se ofrece, porque no tiene hoja y todo saldría como «sin usar» [R].

### Decisión 6. Sustituir a uno que ya sustituyó a otros

Ejemplo: hoy homologas A en B, y la próxima semana B en C. El diseño dice que un sustituido no puede apuntar a otro sustituido, y no dice qué hacer en este caso.

1. **Permitirlo.** A sigue hasta C pasando por B. Para regresar, primero se revierte la última.
2. Obligar a revertir A y homologar los dos en C.

**Recomiendo la 1.** Después de homologar, B es un recurso como cualquier otro. Nunca se puede cerrar un círculo, y cada paso queda en su registro.

### Decisión 7. Cómo se entrega

**Recomiendo** hacerlo como M1.2.6: todo en una rama `revision/m1.2.7`, que sale de `main` ya con el cierre de M1.2.6. Con tu aprobación del plan subo a esa rama y corro ahí las pruebas sin preguntarte cada vez. A `main` no pasa nada sin tu autorización expresa, después de las pruebas en Linux y Windows, la revisión independiente y tu prueba manual.

## 2. Lo que ya aprobaste y no se vuelve a preguntar

| Regla | Origen |
|---|---|
| Solo se homologan recursos de la misma naturaleza y la misma unidad. Con otra unidad se bloquea. Nada se convierte | DP‑6, RN‑51 |
| Dos unidades son la misma sin contar mayúsculas, acentos ni espacios de sobra. «m2» y «m²» son distintas | Plan de M1.2.6, decisión 13 |
| El precio del que se queda no cambia. Los sustituidos conservan ficha, historial, cotizaciones y documentos | RN‑53 |
| Vista previa obligatoria antes de homologar | RN‑52 |
| Se propone que se quede el de precio más reciente y tú eliges otro si quieres | RN‑55 |
| Un inactivo no puede ser el que se queda. Sí puede ser sustituido | RN‑49, D‑086 |
| Se puede revertir antes y después de guardar. El registro se conserva como constancia | RN‑54 |
| Quien apareció en una homologación, aunque se revierta, no se elimina: se desactiva | RN‑44 y RN‑45 |
| Un sustituido no se edita, no se cotiza, no sale en F5 y no se copia | RN‑49, D‑086, M1.2.5 y M1.2.6 |
| La clave de un sustituido sigue ocupada, para que revertir nunca cree una repetida | RN‑03 |
| Los usos reales en matrices son de M1.3. Aquí se prueban con usos inventados que solo existen en las pruebas | §9.4 |

## 3. Qué entra

| Qué vas a poder hacer | Origen |
|---|---|
| **Homologar claves.** Una ventana con los recursos de todos los catálogos y filtro por columna. Marcas los semejantes, das Siguiente, eliges el que se queda y das Terminar | [D] págs. 117 y 118 |
| **Duplicados posibles.** El programa junta los que parecen repetidos y dice por qué. No cambia nada solo | [P] aprobado, RN‑50 y §6.7. Decisión 1 |
| **Vista previa.** Clave, descripción, unidad, precio completo en sus dos monedas y fecha de cada uno, lo que se queda con los sustituidos y los usos que se moverían | [D] pág. 118: revisar unidades, costo y fecha. La pantalla: [P] aprobado, RN‑52 |
| **Revertir homologación,** aunque hayas guardado y cerrado | [P] aprobado, RN‑54 |
| **Reemplazar al eliminar.** El botón que hoy está apagado cuando un recurso está en uso. Hasta M1.3 nada está en uso, así que por ahora solo se prueba | [P] aprobado, RN‑45 |
| **Depurar catálogo,** desde Herramientas y desde Validación | [D] págs. 40 y 117. Solo lo que no tiene información relacionada: [P] aprobado, RN‑47. Decisión 5 |
| **Matrices donde se usa.** El panel con sus columnas y su navegación. Hasta M1.3 dice que no hay usos registrados y lista lo que sí hay: historial, cotizaciones, documentos y liga | [D] pág. 120. Por etapas: [P] aprobado, §6.8 |

### Qué criterios juntan a dos recursos

Siempre dentro de la misma naturaleza [P aprobado, §6.7]. Cada grupo dice cuál se cumplió:

1. La misma clave, en obras de M1.1 que ya la traían repetida.
2. La misma descripción y la misma unidad.
3. La misma clave de usuario y la misma unidad.
4. Descripciones parecidas y la misma unidad, con los ajustes de la decisión 1.
5. Copiados del mismo recurso de la misma biblioteca.

El diseño pide que ningún grupo junte unidades distintas, pero los criterios 1 y 5 no la mencionan. Se resuelve así [R]: si la unidad es otra, salen aparte, con el motivo y sin poder homologarse. No se esconden, porque una clave repetida hay que corregirla.

### Qué queda fuera

| Función | Etapa |
|---|---|
| Usos reales, su cambio en el costo directo y navegar a la matriz | M1.3 |
| Insertar componente en varias matrices [D, págs. 118 y 119] | M1.3 |
| Convertir entre unidades para poder homologar | Sin fecha (diseño, §2.2) |
| Documentos y campos personalizados | M1.2.8 |
| Marcar un grupo como «no son repetidos» para que ya no salga. Es una idea mía y pediría guardar un dato nuevo en el archivo | No se propone |

## 4. Cómo se homologa

1. Entras por Homologar claves, por Duplicados posibles, o marcando recursos en una lista y con el botón derecho.
2. Si hay naturalezas o unidades distintas, se dice cuáles y no se puede seguir con ellas.
3. Eliges el que se queda. Viene propuesto el de precio más reciente. No se propone ninguno si hay empate. Un precio de M1.1 al que el programa le puso la fecha del día en que se abrió la obra no cuenta como reciente [R].
4. La vista previa enseña todos los precios completos, con su moneda y su fecha. $0.00 y «sin precio» se ven distintos.
5. Aceptas lo que falte (decisión 2) y das Terminar. Todo es un solo paso: entra completo o no entra nada.

**Para regresar.** Antes de guardar, Ctrl+Z lo deja como si nunca hubiera pasado. Después de guardar, Ctrl+Z o «Revertir homologación» regresan a cada sustituido a como estaba, activo o inactivo, y el registro queda con la fecha en que se revirtió. Se revierte la homologación completa, no un recurso suelto, y si hubo varias seguidas, de la última a la primera. Los cambios que hayas hecho en el que se queda se conservan.

### Cómo se combina con tus reglas del 26 de diciembre

| Tu regla | Al homologar |
|---|---|
| Con otra unidad, el precio no pasa y no se puede forzar | La homologación se bloquea para ese recurso, tampoco con un comando armado a mano. Los demás siguen |
| La unidad no se cambia sola para resolverlo | Igual. Si la unidad está mal escrita, la corriges tú antes. Con cotizaciones, la unidad está protegida desde M1.2.5 |
| Preguntar si falta la parte en otra moneda | No se toma ningún precio, así que esa pregunta no aplica. Queda la decisión 2 |
| $0.00 no es lo mismo que «no existe» | Se conserva: $0.00 cuenta como precio y se avisa; lo que no existe se dice y se acepta |
| Las monedas no se convierten | Se comparan a la vista, cada importe en la suya. No se dice cuál es «más barato» entre monedas distintas |

### Lo que no viaja al que se queda

Precio, historial, cotizaciones, proveedor, familia, documentos, fórmulas y liga con la biblioteca se quedan en cada sustituido. La vista previa dice cuántas cotizaciones vigentes dejarían de entrar al comparativo, para que no se te pierdan de vista.

## 5. Huecos entre el diseño y el programa

Los encontré en el código y con pruebas en una copia aparte. Todo es [R]: cómo se cumple lo aprobado.

| Lo que encontré | Qué se hace |
|---|---|
| **Una clave repetida de M1.1 seguiría marcada para siempre.** Homologué un «001» en el otro: el aviso no se quitó y traer un precio para «001» se siguió rechazando con «hay 2 con esa clave» | Un sustituido ya no cuenta como repetido. La clave lleva al que se queda |
| **Las reglas internas no revisan la unidad.** Todavía no hay botón para homologar, pero al hacerlo por dentro, metros en kilos entró sin protesta | Se rechaza en el comando y también al revisar el archivo |
| **El que se queda puede cambiar de unidad** aunque ya sustituya a otros | No cambia mientras tenga sustituidos. Escribir la misma unidad de otra forma sí se admite |
| **La biblioteca ofrece el precio de un sustituido.** Al comparar, el recurso X, ya homologado allá, todavía podía pasar su precio | Decisión 4 |
| **Las listas no tienen filtro para homologados** | Decisión 3 |
| **La clave de un sustituido solo dice «ya existe».** No dice quién la tiene ni qué usar | El mensaje dice cuál lo sustituyó. Al pegar desde Excel se rechaza ese renglón, como hoy, y se dice cuál es. Nunca se cambia de recurso solo |
| **La consulta de usos solo cuenta, no mueve.** El diseño pide que también mueva y regrese (§9.4) | Se completa y se prueba con usos inventados |
| **Un precio sin fecha de M1.1 parece el más nuevo,** porque al abrir la obra recibe la fecha del día (D‑054) | Se reconoce por su historial y no se propone como el más reciente |

## 6. Los archivos no cambian de formato

**No hay migración.** La obra se queda en el esquema 8 y la biblioteca en el 3. Los registros de homologación tienen su lugar desde M1.2.1. Guardé y volví a abrir obras con recursos homologados y llegaron iguales.

- Una obra con homologaciones abre en M1.2.6: ahí los sustituidos se ven como «homologado» y solo se consultan.
- SQLite ya impide borrar un registro de homologación o a quien aparece en él, aunque se intente con otro programa.
- La versión que se anota en los archivos pasa a `0.1.0-m1.2.7` (D‑137).

## 7. Lo que se deja preparado para M1.3

Se prueba con usos inventados, para que las matrices no obliguen a rehacer esto [R]:

- **La misma matriz trae los dos cables.** Quedan dos renglones del que se queda, sin sumarlos, para poder regresar cada uno a su lugar.
- **Uno contiene al otro.** Homologar un básico en un material que lleva dentro, o al revés, se bloquea: el costo daría vueltas sin fin.
- **Usos agregados después de homologar.** Al revertir se quedan con el que se quedó. Solo regresan los que se movieron.
- **Versiones congeladas.** No cambian nunca (D‑032).

## 8. Casos que intentan romperlo

Se escriben antes que el programa. Un segundo cálculo, hecho aparte y leyendo el archivo directamente, dirá qué debió quedar, también con obras al azar. Se pondrán errores a propósito: si uno pasa sin que falle una prueba, falta una prueba.

| Se intenta | Debe pasar |
|---|---|
| Unidades «m» y «M», «m2» y «m²», «PZA» y «pza», metro y rollo; con varios a la vez | Solo las que son la misma se homologan. Las otras se bloquean con su motivo |
| Todas las combinaciones de pesos, dólares, $0.00 y sin precio, en el que se queda y en los sustituidos | Ningún importe cambia. Se pide aceptar solo cuando falta una parte |
| Dos precios que solo se distinguen en decimales que no se ven | Se enseñan completos |
| La misma clave en otra naturaleza | Nunca se juntan ni se homologan |
| Clave repetida de M1.1: homologar el primero en el segundo y al revés; después pegar, copiar y buscar esa clave | El aviso se quita y la clave lleva siempre al que se queda |
| A en B, B en C, y C en A | Los dos primeros sí, el círculo no. Se revierten en orden contrario |
| Homologar, guardar, deshacer, rehacer, revertir, cerrar y abrir en cualquier orden, con cambios de precio, clave y estado en medio | Regresa cada quien a su estado. No se pierde ni se duplica un registro |
| El recurso cambia o se elimina con la vista previa abierta | Se detiene y se revisa otra vez. No se aplica lo que ya no es |
| Otra sesión guardó la misma obra o biblioteca | No se escribe nada y se dice qué cambió |
| Otro archivo ocupa el lugar de la biblioteca o de la obra abierta | Se comprueba su identidad antes de escribir. No se toca el que está ahí |
| Corte de luz o disco lleno al guardar | Quedan los datos del último guardado completo |
| Eliminar al que se queda o a un sustituido, antes y después de revertir; también con otro programa | Se desactiva o se rechaza. Nunca se borra su historia |
| Sustituido con cotizaciones vigentes, adjuntos o liga a la biblioteca | Conserva todo, y no se puede aplicar su cotización mientras esté sustituido |
| Biblioteca donde X se homologó en Y; comparar, enviar y copiar desde la obra | El precio de X no pasa. Se dice que lo sustituye Y |
| Depurar con inactivos, cotizados, con historial, con usos inventados y dentro de una biblioteca | Solo ofrece eliminar lo que no tiene nada relacionado. En la biblioteca no se ofrece |
| Cancelar en cualquier paso | No cambia nada y Ctrl+Z no gana ni pierde pasos |

## 9. Orden de trabajo

No se pasa a un paso si el anterior tiene fallas graves abiertas. Al terminar cada paso te aviso.

| Paso | Qué se construye | Se da por bueno cuando |
|---|---|---|
| 1. Casos, reglas y segundo cálculo | Homologar y revertir, sin pantallas, con sus candados y usos inventados | Los dos cálculos coinciden y se detectan los errores puestos a propósito |
| 2. Claves, listas y biblioteca | Los huecos de la sección 5 | Pasan los casos de claves repetidas, pegado, copia y comparación |
| 3. Duplicados posibles | Los cinco criterios y la ventana de grupos | Encuentra los 40 sembrados y ninguno de otra naturaleza o unidad |
| 4. Homologar claves | La ventana en dos pasos de OPUS, la vista previa, revertir y reemplazar al eliminar | Pasan todos los casos de precio, unidad y deshacer |
| **5. Primera revisión independiente** | Otra sesión intenta romper los pasos 1 a 4. Se corrige junto | Sin fallas graves |
| 6. Matrices donde se usa y Depurar | El panel con sus columnas y navegación, y la depuración | Cumplen con usos inventados y sin ellos |
| 7. Cierre técnico | Pantallas de 1366 × 768 y 960 × 600, velocidad, documentos y prueba de uso con teclado | Linux y Windows pasan sobre el mismo commit |
| **8. Revisión final independiente** | Otra sesión revisa todo sobre ese commit | Sin fallas abiertas |

Después se te entrega la rama para tu prueba manual. Ahí se espera tu autorización.

Se tocan sobre todo `domain/catalog.rs`, `domain/resource.rs`, `app/command.rs`, `app/usage.rs`, `app/compare.rs`, `app/resource_paste.rs` y `desktop/views/catalog.rs`. Son nuevos `app/merge.rs`, `calc/similarity.rs` y las ventanas de homologar, duplicados y depurar.

## 10. Cuándo se da por terminada

| Criterio | Origen |
|---|---|
| Con 500 recursos y 40 repetidos sembrados, encuentra los 40. Ningún grupo junta naturalezas ni unidades distintas | Diseño, §10 |
| Homologar mueve los usos inventados al que se queda y conserva todo en los sustituidos | Diseño, §10 |
| Revertir después de guardar y abrir deja la obra igual, salvo el registro, que queda marcado | Diseño, §10 |
| Después de revertir, eliminar a cualquiera de los dos lo desactiva, en la ventana y con otro programa | Diseño, §10 |
| Depurar no elimina nada con usos ni con información relacionada | Diseño, §10 |
| Un inactivo no puede ser el que se queda | Diseño, §10 |
| Calibre 10 y 12, 20 A y 30 A, no se proponen. El cemento de la decisión 1, sí | Decisión 1 |
| Ningún precio, moneda, fecha ni unidad cambia al homologar, revertir o cancelar, comprobado con el segundo cálculo | Agregado, [R] |
| Con 50 000 recursos, buscar duplicados no congela la ventana y se puede cancelar. En una prueba aparte, la búsqueda de parecidos tomó 2.5 s con datos inventados | Agregado, [R] |
| Las pruebas que ya existen se conservan y el presupuesto de aceptación sigue cuadrando al centavo | Diseño, §15 |

### Qué pruebas tú

Con el .exe de la rama y una copia de una obra tuya:

1. Abre Duplicados posibles y dime si lo que propone tiene sentido con tus materiales.
2. Homologa dos por Homologar claves, como en OPUS. Revisa que la lista solo enseñe el que se queda.
3. Intenta unir dos con distinta unidad.
4. Une uno con dólares en otro que solo tiene pesos.
5. Guarda, cierra, abre y revierte.
6. Pega desde Excel un renglón con la clave de un sustituido.
7. Abre Depurar y cancela.

## 11. Riesgos que quedan

| Riesgo | Cómo se cuida |
|---|---|
| Unir dos recursos que no son el mismo | Nada se une solo, la vista previa enseña las diferencias y se puede revertir después de guardar |
| Quedarse con el precio viejo o en $0.00 | Se avisa. El efecto en el presupuesto llega con M1.3, cuando los conceptos usen recursos |
| No poder reutilizar la clave de un sustituido | Es a propósito, para poder revertir. El mensaje dice quién la tiene |
| Que M1.3 necesite algo más para mover usos | La sección 7 se prueba desde ahora. El lugar para guardarlos ya existe en el archivo |
| Lo que salga de tus 11 pasos pendientes de M1.2.6 en Windows | Se corrige primero, porque esta entrega se apoya en la biblioteca |

## 12. Qué se corrige en el diseño si apruebas

- §8.6 dice que nadie se homologa en un sustituido. Se precisa para la cadena de la decisión 6.
- §6.7, criterio 4: los ajustes de la decisión 1. Criterios 1 y 5: la unidad, como en la sección 3.
- §6.8: al panel le faltan dos columnas que el manual sí trae, C (compuesto) y Tipo [D, pág. 120].
- RN‑47: nada marcado hasta M1.3, y no se ofrece en la biblioteca (decisión 5). Se agrega la entrada desde Validación [D, pág. 40].

## 13. Qué dice el manual de OPUS

| Comportamiento documentado | Página impresa (PDF) |
|---|---|
| Depurar catálogos desde la ventana Auditoría: elimina lo que no está en ninguna matriz usada | 40 (42), apartado 2.2.7.5 |
| Depurar catálogo desde cualquier catálogo, y aplica a todos | 117 (119), apartado 3.6.2 |
| Homologar claves: recursos repetidos con diferente clave, de todos los catálogos, con filtro por columna y casillas | 117 (119), apartado 3.6.3 |
| Elegir el que se conserva, que sustituye a los demás donde se encuentren | 118 (120), apartado 3.6.3 |
| Recomienda verificar unidad, costo y fecha: otra unidad puede dar un cálculo erróneo | 118 (120), apartado 3.6.3 |
| Matrices donde se usa: columnas C, Clave, Tipo, Descripción, Unidad, Cantidad, Rendimiento y Total; subir, bajar y cerrar | 120 (122), apartado 3.6.6 |

**Lo que el manual no dice:** si impide unir unidades o tipos distintos, qué pasa con los sustituidos, si se puede revertir, ni cómo encontrar repetidos sin buscarlos a mano. Todo eso es propio de NEODAPUS. El folleto de novedades de OPUS 27 no trae nada de homologar ni de depurar catálogos.
