# M1.3: matrices y explosión de insumos

> **Estado: propuesta del 29/12/2026, sin aprobar.** Es solo el plan. No se ha escrito código y M1.3 no se inicia hasta que cierres M1.2. Este documento está en la rama `revision/m1.3` solo para revisarlo; la rama parte de `14f51b3`, el candidato de M1.2.9, y no cambia nada más. Las reglas RN, DP y § son de `docs/DISEÑO_M1.2.md`, las D son de `docs/BITACORA.md` y las H son de `docs/ROADMAP_M1.md`. «Sección» y «anexo» sin más son de este plan.

Con M1.3, el precio unitario de un concepto deja de teclearse y sale de su matriz: materiales, mano de obra, herramienta y equipo, cada uno con su cantidad y su costo. Si cambia el precio del cemento, cambian solas todas las matrices que lo llevan, sus conceptos y el total de la obra. Y la explosión dice cuánto cemento necesita la obra completa.

**Propongo dividirla en ocho entregas,** de M1.3.1 a M1.3.8. Cada una se prueba, se revisa y la cierras tú antes de iniciar la siguiente.

La referencia principal es el manual original de OPUS, Módulo 1. Las páginas son las impresas (en el PDF, súmale 2). Cada punto lleva su marca:

- **[D]** Documentado en el manual.
- **[R]** Deducido de algo documentado o de una captura.
- **[E]** Visto fuera del manual: tus capturas de OPUS 25 y 27, o las listas de cambios de OPUS 20 a 24. El anexo A dice cuál es cada fuente.
- **[P]** Propuesta propia de NEODAPUS. No se hace sin tu aprobación.
- **[A]** Decisión tuya ya aprobada.

## 1. Tus decisiones

Son nueve y todas están pendientes. Ninguna la resuelve el manual por sí solo.

| # | Asunto | Lo que recomiendo |
|---|---|---|
| 1 | En cuántas entregas y en qué orden | 1a: ocho, en el orden de la sección 3 |
| 2 | Si la unidad del concepto puede ser distinta de la de su matriz | 2a: sí, con aviso y marca, como OPUS 21 en adelante |
| 3 | Dónde va el desperdicio | 3a: dentro de la cantidad, como OPUS |
| 4 | Qué unidades de porcentaje se aceptan | 4a: las cuatro del manual por ahora |
| 5 | Qué pasa con los precios ya capturados | 5a: se quedan igual hasta que les pongas matriz |
| 6 | En qué momento se redondea | 6a: en cada renglón, como sale en tu captura de OPUS 27 |
| 7 | Funciones del manual que no tenían etapa | 7a: la tabla que propongo |
| 8 | Límites de tiempo | 8a: cinco, y se confirman midiendo |
| 9 | Con qué se prueba el Mini Súper | 9a: con las matrices de tu proyecto 400 de IngePresupuestos |

### Decisión 1. Las entregas y su orden

- **1a) Ocho entregas. Recomendada.** Primero la cuenta y el archivo, luego la pantalla, luego la hoja. Así cada cosa se apoya en algo ya probado. La explosión va en la sexta porque necesita que los conceptos ya tengan matriz.
- **1b) Menos entregas y más grandes.** Hay menos cierres, y si algo falla cuesta más encontrar dónde.

### Decisión 2. Unidad del concepto y unidad de la matriz

Aquí el manual y las versiones recientes dicen cosas distintas.

- El manual pide que la unidad de la matriz sea «estrictamente igual» a la del concepto (pág. 59), y al copiar pregunta antes de cambiarla (pág. 253) [D].
- La lista de cambios de OPUS 21 dice que la del concepto «puede ser diferente a la unidad de la matriz» [E]. Tus capturas de OPUS 25 lo apoyan: la hoja tiene dos columnas, «Unidad de matriz» y «Unidad» [E].

Las opciones:

- **2a) Se permite, con aviso. Recomendada.** Al asignar una matriz de otra unidad, el programa pregunta y después deja el renglón marcado. Nunca convierte nada: 10 de una unidad siguen siendo 10. Sirve cuando el catálogo del cliente dice «PIEZA» y tu matriz dice «pza», y es lo que dicen las versiones recientes.
- **2b) Se exige que sean iguales.** Es la letra del manual. Evita cobrar metros con una matriz por pieza, y te obliga a cambiar la unidad del concepto o la de la matriz.

En las dos, «M2» y «m2» cuentan como la misma unidad, igual que hoy en los catálogos.

### Decisión 3. El desperdicio

En OPUS no hay columna de desperdicio. En tu captura de OPUS 27 se ve cómo se hace: el concreto de una plantilla de 5 cm lleva cantidad 0.0505, que es 0.05 más 1 % [R]. El Reglamento también lo pone dentro del consumo: la cantidad del material incluye los desperdicios (art. 193).

- **3a) Dentro de la cantidad. Recomendada.** Puedes escribir `0.05*1.01` y el programa enseña 0.0505 y conserva lo que tecleaste. Sin columnas nuevas.
- **3b) Una columna aparte de desperdicio [P].** Se ve más claro cuánto pusiste, pero no es OPUS, y al comparar tu matriz con una de OPUS las cantidades no coinciden.

Con 3a se corrige el dibujo que hicimos en M1.0 (`docs/UI_UX_M1.md`, §6.1). Ahí puse una columna «Desp.%» y un rendimiento con cuadrilla arriba de la matriz. En OPUS el rendimiento va en cada renglón.

### Decisión 4. Unidades de porcentaje

- El manual da cuatro: `(%)mo`, `(%)m`, `(%)e` y `(%)he` (pág. 95) [D]. Son las que ya acepta NEODAPUS (D‑088) [A].
- La lista de cambios de OPUS 21 dice que hay más, «(%)Fle, (%)Con, etc.», para todos los tipos de insumo [E]. No trae la lista completa.

Las opciones:

- **4a) Las cuatro por ahora. Recomendada.** Cubren la herramienta menor y el equipo de seguridad. El motor se hace para poder agregar otras sin cambiar el archivo.
- **4b) Todas.** Necesito que me digas cuáles acepta tu OPUS, porque no voy a inventar las siglas.

### Decisión 5. Los precios que ya están capturados

- **5a) No cambia ningún importe al abrir la obra. Recomendada.** Un concepto sin matriz sigue con el precio que tecleaste y dice «Capturado». Igual un auxiliar o una matriz con costo tecleado. Al ponerle el primer componente, el programa enseña los dos importes, el tecleado y el calculado, y pide tu confirmación. El precio anterior queda en el historial.
- **5b) Crear una matriz vacía a cada concepto al abrir.** Se parece más a OPUS, donde todo concepto tiene matriz (pág. 58) [D], pero te deja la obra llena de matrices en cero.

### Decisión 6. El redondeo

El manual dice que todo se redondea y da los decimales: 2 en costos e importes, configurable de 0 a 6 (pág. 45) [D]. No dice en qué momento. Lo deduje de una matriz que se ve en tu captura de OPUS 27, la de la plantilla de concreto: con esta regla **sale al centavo, renglón por renglón** (sección 4).

- **6a) Redondear en cada renglón. Recomendada.** Cantidad a 6 decimales, costo a 2 e importe a 2. Lo que ves en pantalla es lo que se multiplica y lo puedes comprobar con calculadora. Es la misma idea que ya usa la hoja (D‑007) [A].
- **6b) Redondear solo al final.** Es más exacto en papel, pero en esa misma captura daría 1,373.94 y OPUS da 1,373.92. Además, los renglones a la vista no siempre suman el total.

**Queda un caso sin comprobar:** un costo que por dentro tenga más de dos decimales, como un material en dólares. No sé si OPUS lo redondea antes de multiplicar. Lo dice tu prueba B (sección 2). Mientras, 6a lo redondea antes.

### Decisión 7. Funciones del manual que no tenían etapa

El manual dice qué hacen. La etapa es propuesta mía [P].

| Función | Página | Etapa que propongo | Por qué |
|---|---|---|---|
| Desasociar la matriz de un renglón | 251 | M1.3.3 | Es parte de la relación entre concepto y matriz |
| Copiar renglones con sus cinco opciones | 252 y 253 | M1.3.4 | Decide si dos conceptos comparten matriz o cada uno tiene la suya |
| Igualar descripciones | 250 y 251 | M1.3.7 | Es chica |
| Grado de confiabilidad del análisis | 248 | M1.3.7 | Es una marca de tres colores: preliminar, intermedio y confiable |
| Ajustar importes a un precio deseado | 249 y 250 | M1.9 | El precio que ajusta incluye sobrecostos, y esos llegan en M1.6 |
| Capturar rendimientos en la hoja | 45 | M1.9 | Cambia la forma de calcular mano de obra y equipo. No aparece en tu captura de parámetros de OPUS 25 |
| Cantidad con variables de los generadores | 72 | M1.9 | Usa largo, alto, ancho y piezas, y los generadores se construyen en M1.9 |

La última cambia algo que aprobaste: la asignaste a M1.3 (D‑096). Al hacer este plan vi que **no se puede terminar en M1.3**, porque depende de los generadores. En M1.3 sí entra escribir operaciones como `1/150` en la cantidad (pág. 246).

- **7a) La tabla como está. Recomendada.**
- **7b) Cambiar la etapa de alguna.** Dime cuál.

### Decisión 8. Límites de tiempo

El manual no pide tiempos; son metas de NEODAPUS [P]. Propongo una obra de prueba de 5 000 conceptos y 5 000 matrices con 10 renglones cada una. **Todavía no están medidos.**

| Qué | Límite propuesto |
|---|---|
| Cambiar un precio y ver la hoja al día | 0.5 s |
| Recalcular toda la obra con F9 | 1 s |
| Explosión de toda la obra hasta insumos básicos | 2 s |
| Abrir la obra | 3 s |
| Guardar un cambio normal | 2 s |

- **8a) Aprobarlos como meta y confirmarlos con la medida de M1.3.1. Recomendada.** Si alguno no se cumple, te enseño los tiempos y tú decides. No los cambio solo.
- **8b) Esperar a la medida para fijarlos.**

Los que ya aprobaste en M1.2 no cambian.

### Decisión 9. La prueba del Mini Súper

El roadmap pide «matrices del Mini Súper al centavo». **Con lo que hay hoy no se puede.** El total que usamos sale de una cotización, que trae el importe de cada concepto y no dice cuánto material ni cuánta mano de obra lleva. Inventar esas cantidades para que cuadre no probaría nada.

Las matrices de verdad están en tu computadora, en el proyecto 400 de IngePresupuestos.

- **9a) Usar las matrices del proyecto 400. Recomendada.** Me pasas el análisis de precios unitarios completo en Excel o PDF y se compara matriz por matriz. Su costo directo es otro, distinto del de la cotización, y está bien: lo que se prueba es la cuenta. IngePresupuestos es de otro país y puede redondear distinto. Cada diferencia se explica; ninguna se esconde.
- **9b) Solo unas diez matrices representativas.** Es menos trabajo para ti y alcanza para probar la cuenta, no la obra completa.

Los datos quedan en la carpeta privada. A GitHub solo van cuentas, como «44 de 44 coinciden».

### Lo que no te pregunto porque ya está decidido

- El tipo de cambio se captura a mano, como hoy. Banxico quedó descartado.
- Un insumo inactivo no se puede agregar a una matriz, y sigue valiendo donde ya estaba (RN‑49).
- Un insumo que se usa no se elimina: se desactiva o se cambia por otro (RN‑45).
- Se trabaja en una rama por entrega y `main` se te pregunta cada vez.
- La ficha de matriz no cambia hasta ver tu captura (D‑095).

## 2. Lo que necesito de ti

Ni el manual, ni Novedades de OPUS 27, ni las fuentes de internet que encontré contestan A y B.

### Prueba A. La ficha de una matriz

1. En OPUS, entra al catálogo de matrices y elige una que ya tenga desglose.
2. Dale **Modificar**.
3. Toma captura de las dos pestañas, Datos generales y Datos adicionales.
4. Si «Fórmula para costo en M.N.» te deja escribir, dime y pon una sencilla para ver si cambia el costo. Hazlo en una obra de prueba.

**Para qué:** el texto de la pág. 82 dice que ahí se capturan fórmulas e índices, y su figura los enseña en gris.

### Prueba B. El redondeo con dólares

En una obra de prueba en pesos:

1. En Monedas, escribe **0.050375295955** como tipo de cambio de la moneda extranjera. Acepta y vuelve a abrir para ver si lo conservó.
2. Crea un material con Costo M.N. **0** y Costo M.E. **10000**.
3. Anota el costo base que sale.
4. Cambia Costo M.E. a **5**, mete el material en una matriz con cantidad **1000** y anota el importe.

**Cómo se lee:** en el paso 4, 99,250.00 quiere decir que OPUS redondea el costo antes de multiplicar; 99,255.00 o 99,254.99, que no.

### Archivo C. Las matrices del proyecto 400

El análisis de precios unitarios completo, en Excel o PDF. De cada matriz: clave, unidad y, por renglón, insumo, unidad, cantidad o rendimiento, precio e importe.

### Qué depende de cada cosa

| Lo tuyo | Qué detiene | Qué no detiene |
|---|---|---|
| Prueba A | Solo la parte de la ficha en M1.3.7 | Todo lo demás |
| Prueba B | Un solo caso de M1.3.1: los costos con más de dos decimales | Las matrices en pesos |
| Archivo C | La prueba final de M1.3.8 | De M1.3.1 a M1.3.7 |

**La que más conviene hacer primero es la B,** porque es de la primera entrega. Si no puedes, M1.3.1 se cierra con la regla 6a y el caso anotado como no comprobado. El riesgo: si después resulta distinto, las obras con insumos en dólares moverían centavos.

**Si ya tienes OPUS abierto, tres cosas rápidas que me ayudarían:** si te deja asignar una matriz de otra unidad (decisión 2), qué unidades con % aparecen en la lista (decisión 4) y si en Parámetros generales sale «Capturar rendimientos en la hoja de presupuesto» (decisión 7).

## 3. Las ocho entregas

| Entrega | Qué vas a poder hacer | Espera algo tuyo |
|---|---|---|
| **M1.3.1. La cuenta y el archivo** | Nada nuevo en pantalla, salvo los decimales de las matrices | Prueba B, si puedes hacerla antes |
| **M1.3.2. El desglose** | Armar matrices, auxiliares y cuadrillas en los catálogos | No |
| **M1.3.3. El concepto y su matriz** | Que el precio de la hoja salga de su matriz | No |
| **M1.3.4. Buscar y copiar matrices** | Traer matrices con F5, de la biblioteca y de otras obras | No |
| **M1.3.5. Rendimientos y dónde se usa** | Analizar rendimientos y cambiar un insumo en muchas matrices | No |
| **M1.3.6. La explosión de insumos** | Saber cuánto de cada insumo pide la obra | No |
| **M1.3.7. La ficha y los detalles** | Confiabilidad, igualar descripciones y la ficha de matriz | Prueba A |
| **M1.3.8. Integración y aceptación** | La revisión de todo junto y tu recorrido | Archivo C |

Todas terminan igual que las de M1.2: pruebas, corrida en GitHub en Linux y Windows, revisión de una sesión que no construyó, tu prueba en Windows y tu cierre.

### M1.3.1. La cuenta y el archivo

**Trae:**

- Dónde se guardan los renglones de cada matriz, en la obra y en la biblioteca.
- La cuenta completa: cantidad por costo, porcentajes, matrices dentro de matrices y suma (sección 4).
- El parámetro «Cantidades en matrices», de 0 a 6 decimales y 6 al principio. El manual da el rango (pág. 45) [D] y tu captura de OPUS 25 enseña el 6 [E].
- El rechazo de ciclos: una matriz no puede llevarse a sí misma, ni a través de otras [P].
- El recálculo en cascada, solo de lo que cambió, y F9 para recalcular todo.
- La migración de las obras y bibliotecas que ya tienes (sección 5).

**Se da por buena cuando:**

1. Los ejemplos de la sección 4 salen al centavo.
2. 10 000 matrices inventadas dan lo mismo que una segunda cuenta, hecha aparte y con otro método.
3. Recalcular solo lo que cambió da lo mismo que recalcular todo, en cientos de cambios al azar.
4. Las obras de los formatos 1 a 9 y las bibliotecas 1 a 4 abren con los mismos importes.
5. Un archivo con un ciclo o un componente perdido se rechaza con un mensaje claro y no se toca.
6. Están medidos los cinco tiempos de la decisión 8, en Linux y Windows.

### M1.3.2. El desglose

**Trae:**

- El desglose de cualquier recurso compuesto, abajo de la vista o en su propia pestaña. En los catálogos y en la biblioteca [D, págs. 54 a 58].
- Las columnas de OPUS: compuesto, clave, descripción, unidad, cantidad, rendimiento, costo unitario, total y «Define rendimiento».
- Una ficha por tipo de insumo con su subtotal, y «Todos» [D, pág. 55].
- Insertar un renglón tecleando la clave: la busca en la obra, luego en la biblioteca activa y, si no existe, ofrece darla de alta [D, págs. 55, 56 y 147].
- Cambiar la cantidad o el rendimiento: uno mueve al otro. Escribir operaciones como `1/150`, que se conservan (la operación, pág. 246 [D]; que se guarde, deducido de la pág. 220 [R]).
- Quitar, subir y bajar renglones. Matriz siguiente y anterior [E, OPUS 24].
- Copiar y pegar renglones entre matrices con Ctrl+C y Ctrl+V [D, pág. 10].
- Entrar a un compuesto dentro de otro y regresar.
- Costo cero, insumo sin costo y porcentaje sin base se avisan en Validación.

**Mientras no lleguen las demás:** desde esta entrega, un insumo que está en una matriz ya no se puede eliminar ni depurar. Homologarlo se bloquea hasta M1.3.5. Copiar una matriz con desglose a otra obra se bloquea hasta M1.3.4, para no llevarse la matriz sin sus renglones.

**Se da por buena cuando:**

1. La matriz de la plantilla de concreto (sección 4) se arma desde cero con teclado y da el mismo total que en OPUS.
2. Todo se deshace y se rehace, también después de guardar.
3. Un inactivo no se puede agregar y uno que ya estaba sigue valiendo.
4. El ciclo se rechaza diciendo por cuál matriz pasa.
5. Funciona con ratón y con teclado a 1366 × 768.

### M1.3.3. El concepto y su matriz

**Trae:**

- Doble clic en el precio unitario, o Shift+F2, abre el desglose del concepto [D, págs. 54 y 55].
- El primer componente crea la matriz con la clave, la descripción y la unidad del concepto [P], con la confirmación de la decisión 5.
- Asignar otra matriz del catálogo y desasociar (pág. 251) [D]. Al desasociar, el precio se queda como estaba y pasa a «Capturado» [P].
- Una matriz para varios conceptos. El desglose dice siempre cuántos la usan, porque un cambio ahí los mueve a todos.
- Las columnas «Matriz» [D, pág. 251] y «Unidad de matriz» [E, OPUS 25].
- Las **versiones congeladas** guardan también los renglones, los costos y el tipo de cambio con que se calcularon. Una versión vieja no cambia y dice que no guardó su desglose.
- El cambio de moneda de la obra revisa también los importes de las matrices.

**Se da por buena cuando:**

1. Cambiar un precio mueve matriz, concepto, agrupador y total, y Ctrl+Z regresa todo.
2. Una versión congelada queda idéntica después de cambiar precios, renglones y monedas.
3. Los conceptos capturados conservan su importe hasta que les pones matriz.
4. El cambio en una matriz compartida mueve todos sus conceptos, y solo esos.
5. Con la decisión 2, un renglón de otra unidad se avisa y se marca.

### M1.3.4. Buscar y copiar matrices

**Trae:**

- F5 desde la hoja busca matrices. Agregar crea el concepto con su clave, unidad y descripción [D, págs. 62 a 64].
- Reemplazar la matriz de un concepto, con o sin su descripción y unidad [D, págs. 65 y 253].
- F5 desde un desglose busca insumos, y permite abrir un resultado y pasar solo algunos de sus componentes [D, págs. 10 y 64].
- Copiar matrices completas, con todo lo que llevan dentro, desde y hacia la biblioteca u otra obra.
- Pegar conceptos en la hoja y que tomen su matriz de la biblioteca si la clave existe [D, pág. 146]. Se enseña antes de aplicar.
- Las cinco opciones al copiar renglones [D, págs. 252 y 253].

**Si un insumo ya existe en el destino con otro precio, se usa el del destino** y la diferencia se enseña antes de aceptar [P]. Es la regla de M1.2.6: nada se cambia en silencio. Si la unidad es distinta, se detiene y pregunta.

**Se da por buena cuando:**

1. Una matriz de tres niveles pasa a otra obra y calcula igual si los precios son iguales.
2. Copiar dos veces no repite insumos.
3. Cancelar no deja nada a medias.
4. Cada una de las cinco opciones hace lo que dice el manual, con unidades iguales y distintas.

### M1.3.5. Rendimientos y dónde se usa

**Trae:**

- La ventana Rendimiento: por consumo, por rendimiento, por duración y por número de unidades [D, págs. 246 y 247].
- «Define rendimiento»: un solo recurso por matriz [D, pág. 246].
- «Matrices donde se usa» con datos reales: cantidad, rendimiento y total, que se pueden cambiar ahí mismo, e ir a la matriz [D, págs. 10 y 120].
- Insertar un componente en varias matrices a la vez: en todas las de un tipo o en las seleccionadas [D, págs. 118 y 119]. Sirve para meter herramienta menor y equipo de seguridad en todas.
- Homologar cambia el insumo en todas las matrices, enseña antes cuánto se mueve el costo directo y se puede revertir (RN‑52 y RN‑53) [A].

**Se da por buena cuando:**

1. El ejemplo de la pág. 247 sale igual (sección 4).
2. Los totales de «donde se usa» son los mismos del desglose.
3. Insertar en 500 matrices es un solo Ctrl+Z.
4. Homologar y revertir deja la obra como estaba.

### M1.3.6. La explosión de insumos

**Trae:**

- La ventana de opciones: toda la obra o los renglones seleccionados; hasta insumos básicos, compuestos, primer nivel o compuestos del primer nivel; y qué tipos incluir [D, págs. 135 y 136].
- La tabla agrupada por tipo, con cantidad, costo, importe y porcentaje, y abajo el costo directo del presupuesto para comparar [D, pág. 136].
- Sin ajuste, o ajustada en los insumos de mayor importe, con la lista de cuáles se ajustaron [D, pág. 136]. Al principio, sin ajuste [P].
- El peso total [D, pág. 72], sin contar mano de obra ni fletes (H‑13) [A].
- Los conceptos sin matriz se dicen aparte, con su importe [P]. Los inactivos sí se explotan, marcados (F‑23) [P].
- Las cantidades de los agrupadores multiplican lo que tienen dentro, como ya hacen en la hoja [A].
- Cuánto del costo directo es material, mano de obra, equipo y lo demás.

**Que la explosión sin ajuste no cuadre al centavo es normal.** Lo dice el manual (pág. 136) [D] y se ve en tu captura: la explosión da $129,229.53 y el presupuesto $129,225.43, $4.10 de diferencia por redondeos [E].

**Se da por buena cuando:**

1. Las cantidades son iguales a las de una segunda cuenta hecha aparte, en 1 000 obras inventadas de varios niveles.
2. Con ajuste, el total es exactamente el costo directo de lo explotado.
3. La diferencia sin ajuste se puede explicar renglón por renglón.
4. Los cuatro niveles dan lo que dice el manual en una obra chica hecha a mano.

**No trae** «Explotar componentes de los costos horarios»: necesita el costo horario, que es de M1.5.

### M1.3.7. La ficha y los detalles

**Trae:**

- La ficha de matriz según tu prueba A (D‑095). Son dos preguntas y las decides con la captura enfrente: si los costos quedan solo de lectura y si las fórmulas e índices se abren o se cierran.
- El grado de confiabilidad, con su columna en la hoja [D, pág. 248].
- Igualar las descripciones de los conceptos con las de sus matrices [D, págs. 250 y 251].
- Una marca cuando la clave o la descripción difieren entre concepto y matriz [E, OPUS 22].

**Mientras no llegue tu captura,** si una matriz tiene fórmula, el programa avisa que todavía no la aplica al costo del desglose [P]. No supone nada.

**Se da por buena cuando** la ficha hace lo que decidiste, ninguna obra pierde la fórmula ni los índices que ya tenía, e igualar descripciones se deshace de una vez.

### M1.3.8. Integración y aceptación

**Trae:** ninguna función nueva. Es como M1.2.9.

- Una auditoría de todo M1.3 contra el manual, por una sesión que no construyó.
- Obras al azar que mezclan todo: matrices, copias, homologar, monedas, versiones, guardar y deshacer.
- La prueba del proyecto 400 (decisión 9), en privado.
- Los cinco tiempos, otra vez, con el programa terminado.
- Una sola hoja con tu recorrido en Windows, y los documentos al día.

**Se da por buena cuando** se cumple la sección 9.

## 4. La cuenta

1. **Cantidad:** se redondea a los decimales de las matrices (6). Rendimiento es 1 entre la cantidad [D, pág. 120].
2. **Costo unitario:** el costo final del recurso, a 2 decimales. Si el recurso es compuesto, es la suma de su propio desglose.
3. **Importe del renglón:** cantidad por costo, a 2 decimales.
4. **Porcentaje:** su cantidad es el factor (0.03 es 3 %) y su costo es la suma de los importes de ese tipo en la misma matriz, sin contar otros porcentajes [D, pág. 95].
5. **Costo de la matriz:** la suma de los importes [D, págs. 56 y 57].
6. **Precio del concepto:** el costo de su matriz. Los sobrecostos se agregan en M1.6.

Los decimales de los puntos 1 a 3 salen de la pág. 45 [D]. El momento en que se aplican es lo deducido [R].

### Lo que comprobé con esa regla

Las dos capturas de OPUS 27 son las que mandaste el 18 de diciembre para copiar la interfaz. Son de una obra de barda perimetral. Una trae abierto el desglose de la plantilla de concreto y la otra, la explosión de insumos.

**El desglose de la plantilla de concreto, concepto C‑03:**

| Renglón | Cuenta | Con la regla | En OPUS |
|---|---|---|---|
| Cuadrilla | 0.037037 × 2,089.07 | 77.37 | 77.37 |
| Herramienta, 3 % de mano de obra | 0.03 × 77.37 | 2.32 | 2.32 |
| Segundo porcentaje, 2 % | 0.02 × 77.37 | 1.55 | 1.55 |
| Concreto | 0.0505 × 2,357.26 | 119.04 | 119.04 |
| **Costo de la matriz** | Suma | **200.28** | **200.28** |
| Importe del concepto | 6.86 × 200.28 | 1,373.92 | 1,373.92 |

El rendimiento de la cuadrilla también lo confirma: OPUS enseña 27.000027, que es 1 ÷ 0.037037. Con la cantidad sin redondear daría 27 exacto.

**Las figuras del manual:**

| Página | Cuenta | Resultado |
|---|---|---|
| 95 | Herramienta: 0.03 × 777.38 | 23.32, igual |
| 246 | Cuadrilla: 0.00667 × 660.89 | 4.41, igual |
| 247 | Rendimiento: 1 ÷ 0.00667 | 149.92504, igual |
| 247 | Importe total: 519.87 × 0.00667 × 660.89 | 2,291.66, igual. Usa la duración completa y no el 3.47 que enseña |

**Lo que no prueba:** es una sola matriz completa de OPUS 27 más estas figuras, y ninguna tiene un costo con más de dos decimales. Para eso es tu prueba B.

**En la explosión** la regla es menos segura. De los 20 renglones de tu captura, 15 son cantidad por costo exactos y 5 difieren en un centavo. No se puede saber por qué. Propongo cantidad por costo [P], para que cada renglón se compruebe a la vista. Un porcentaje se presenta como en tu captura: base total por factor.

## 5. Tus obras de hoy

- **El formato cambia de obra 9 a 10 y de biblioteca 4 a 5,** en M1.3.1. Se intenta que sea un solo cambio para toda la etapa. Si M1.3.7 necesita otro, te lo digo antes.
- **Ningún importe cambia al abrir.** No se crean matrices solas y no se inventa ningún dato.
- Un auxiliar o matriz con costo tecleado lo conserva hasta su primer componente (decisión 5).
- El archivo se actualiza al guardar, como hasta hoy. Antes se comprueba; si está dañado, se rechaza sin tocarlo.
- Un archivo nuevo no abre en una versión anterior del programa. Conviene guardar un respaldo antes de la primera vez, y el programa lo recuerda.
- Las versiones congeladas de antes conservan sus precios.

Se prueba con archivos de cada formato, del 1 al 9, y con una copia del Mini Súper en privado, que debe dar el mismo total.

## 6. Reglas propias que se aprueban con el plan

Todas son [P]. El manual no las trata. Si apruebas el plan, las tomo por aprobadas, salvo las que me digas.

1. El mismo insumo puede estar dos veces en una matriz. Se avisa en Validación y no se impide.
2. La cantidad de un renglón no puede ser negativa, como en la hoja de hoy. La lista de OPUS 24 menciona cantidades negativas en los conceptos; si las necesitas, se ve aparte.
3. Se conserva lo que tecleaste. Si escribiste rendimiento 27, el programa enseña 27 como lo capturado y 27.000027 como lo que se calcula.
4. Un costo que sale del desglose no llena el historial cada vez que cambia un insumo. El historial sigue siendo de los precios que tú capturas.
5. Un compuesto con costo tecleado y sin desglose se explota como insumo básico, y se dice.
6. En los porcentajes solo cuenta lo que está directo en la matriz. La mano de obra que va dentro de un auxiliar no entra en la base de la matriz de afuera. Lo deduzco de «en la matriz» (pág. 95).
7. Si un insumo no tiene costo, la matriz dice «incompleta» y no enseña un total que parezca bueno.
8. Quitar todos los renglones de una matriz deja su costo en cero, con aviso. No regresa el precio tecleado de antes; ese está en el historial.
9. Arrastrar un renglón en la hoja lo sigue moviendo, como en M1.1. Las cinco opciones salen al copiar.

## 7. Riesgos

| Riesgo | Cómo se cuida |
|---|---|
| Un centavo de diferencia que se repite en miles de renglones | Dos cuentas independientes, tus capturas de OPUS y el proyecto 400 |
| Cambiar una matriz compartida sin darte cuenta | El desglose dice siempre cuántos conceptos la usan |
| Que la obra se vuelva lenta | Se mide en la primera entrega, no al final |
| Que la regla de los dólares sea distinta en OPUS | La cuenta está en un solo lugar y tu prueba B lo decide antes de cerrar M1.3.1 |
| Perder los renglones al copiar o al homologar | Lo que todavía no los lleva se bloquea y lo dice |
| Que las obras viejas cambien | No se toca ningún importe al abrir, con prueba por cada formato |
| Que una versión congelada cambie | Se compara completa, antes y después |
| Que un dato del Mini Súper llegue a GitHub | Se revisa cada subida contra tus datos |
| Que la etapa se alargue | Ocho cierres. Cada entrega sirve por sí sola |

## 8. Qué queda fuera de M1.3

- Salario real y FASAR: M1.4. Mientras, la mano de obra usa el salario que captures.
- Costo horario y explotar sus componentes: M1.5.
- Sobrecostos, resumen del precio y ajustar importes: M1.6 y M1.9.
- Programa de suministros: M1.7. Imprimir o exportar matrices y explosión: M1.8.
- Matrices paramétricas, generadores, análisis gráfico y dos monedas en la hoja: M1.9.
- Agregar solos los insumos nuevos a la biblioteca (pág. 147). Decidiste que la biblioteca no cambia sin tu confirmación (DP‑1).
- Una base de precios como Ecostos. El servidor MCP y el instalador .msi siguen para después, como lo dejaste.

## 9. Cuándo se termina M1.3

1. Las ocho entregas están cerradas por ti.
2. Todos los ejemplos de la sección 4 salen al centavo.
3. Las matrices del proyecto 400 coinciden, o cada diferencia tiene su explicación por escrito.
4. La explosión ajustada da el costo directo exacto.
5. Las obras y bibliotecas anteriores abren con los mismos importes.
6. Los límites de tiempo que apruebes se cumplen en Linux y Windows.
7. Ninguna falla grave ni media abierta en la revisión aparte.
8. Tu recorrido en Windows.
9. Tu aprobación por escrito.

## Anexo A. Fuentes

| Fuente | Quién la publica | Versión y fecha | Cómo la leí |
|---|---|---|---|
| Manual de OPUS, Módulo 1 | Ecosoft, fabricante | Texto de 2016. El manual que Ecosoft publica hoy para OPUS 27 tiene el mismo texto | Página por página, con figuras |
| Novedades de OPUS 27 | Ecosoft | OPUS 27 | Completo. No dice nada de cómo se calculan las matrices |
| Dos capturas de OPUS 27: un desglose y una explosión | Las mandaste tú el 18 de diciembre, para copiar la interfaz | OPUS 27 | Hice las cuentas de cada renglón |
| Tus capturas de OPUS 25: parámetros, hoja, donde se usa y menús | Las mandaste tú. Algunas son de videos de Ecosoft y de NOVA Ingeniería de Costos | OPUS 25 | Igual |
| Listas de cambios de OPUS 20, 21, 22 y 24 | OPUS‑PLANET, distribuidor, en opus.mx | De 2020 a 2024 | Con lector automático, no a ojo. **No son del fabricante** |
| Folletos de OPUS 24 y 25 | Ecosoft | 24 y 25 | Con lector automático |
| Reglamento de la Ley de Obras Públicas, arts. 190, 193, 207 y 209 | Consultado en mley.mx | No pude confirmar la fecha de su última reforma | Con lector automático. Hay que cotejarlo con el oficial antes de citarlo en el programa |
| Videos: Academia OPUS, del canal oficial, y Curso de Opus | YouTube | Hace tres y cuatro años | **No los vi.** YouTube bloqueó la reproducción. Solo leí títulos y descripciones, y no uso nada de ellos |

Descarté una página que ofrece programas activados: no es confiable.

## Anexo B. Donde las fuentes no coinciden

| Asunto | Una dice | Otra dice | Qué propongo |
|---|---|---|---|
| Unidad de concepto y matriz | Manual, pág. 59: igual | OPUS 21: puede ser distinta. OPUS 25: dos columnas | Decisión 2 |
| Unidades de porcentaje | Manual, pág. 95: cuatro | OPUS 21: todos los tipos | Decisión 4 |
| Agrupación de la explosión | Manual, pág. 136: no se puede modificar | OPUS 20: se puede quitar el agrupado por tipo | Como el manual. Quitarlo se ve en la revisión de pantallas |
| Capturar rendimientos en la hoja | Manual, pág. 45: es un parámetro | OPUS 25: no sale en tu captura | Decisión 7 |
| Fórmulas e índices de la matriz | Pág. 82, texto: se capturan | Pág. 82, figura: en gris | Tu prueba A |
| Desasociar matriz | Manual, pág. 251: quita la relación | Nuestro `UI_UX_M1.md`, §5.3: copia la matriz para el renglón | Como el manual. Se corrige nuestro documento |
| Desperdicio | OPUS 27: dentro de la cantidad | Nuestro `UI_UX_M1.md`, §6.1: columna propia | Decisión 3 |
| Cantidad con variables | D‑096: en M1.3 | Roadmap: los generadores son de M1.9 | Decisión 7 |

## Anexo C. Lo que estaba asignado a M1.3 y dónde quedó

| Asunto | De dónde viene | Entrega |
|---|---|---|
| Motor, ciclos, porcentajes, desperdicio, cascada | Roadmap | M1.3.1 |
| Costo final con error no da precio | Diseño M1.2 | M1.3.1 |
| Inactivo no se agrega | RN‑49 | M1.3.2 |
| Baja y depuración bloqueadas por usos | RN‑45 y RN‑47 | M1.3.2 |
| Origen de costo «composición» | RN‑10 | M1.3.2 |
| Copiar y pegar componentes | Pág. 10 | M1.3.2 |
| Relación entre concepto y matriz | Roadmap | M1.3.3 |
| Versiones con sus recursos, fórmulas y factores | §9.6 | M1.3.3 |
| Cambio de moneda con importes de matrices | D‑070 y §9.6 | M1.3.3 |
| F5 en la hoja y en el desglose | Roadmap | M1.3.4 |
| Copiar la composición con la biblioteca y otras obras | Plan de M1.2.6 | M1.3.4 |
| Pegar conceptos con su matriz | Pág. 146 | M1.3.4 |
| Matrices donde se usa, con usos reales | §9.4 | M1.3.5 |
| Homologar mueve los usos | RN‑52 y RN‑53 | M1.3.5 |
| Insertar componente | Págs. 118 y 119 | M1.3.5 |
| Explosión | Roadmap | M1.3.6 |
| Peso donde no aplica | H‑13 | M1.3.6 |
| Inactivos en la explosión | F‑23 | M1.3.6 |
| Ficha de matriz | D‑095 | M1.3.7 |
| Prueba con el Mini Súper | Roadmap | M1.3.8 |
| Cantidad con variables de generadores | H‑17 y D‑096 | Propongo M1.9 (decisión 7) |

## Anexo D. Lo que no pude comprobar

- **OPUS funcionando.** No lo tengo. Lo que digo de él sale del manual, de tus capturas y de las listas.
- **Los videos.** Ninguno se vio.
- **Las listas de cambios** son de un distribuidor. Dicen que algo existe, no cómo se ve ni todos sus casos.
- **Los tiempos** de la decisión 8 no están medidos.
- **El proyecto 400:** no lo tengo. No sé si su exportación trae todos los datos.
- **El orden exacto** con que OPUS ajusta los insumos de mayor importe. El manual dice cuáles escoge, no cuánto a cada uno.

## Anexo E. Notas para quien construya

- Base: `14f51b3`, rama `revision/m1.2.9`. Si M1.2 cierra en otro commit, se revisa contra ese.
- El concepto ya distingue `PriceOrigin::Captured` y `PriceOrigin::Matrix`, y la edición masiva ya respeta el segundo. El recurso ya tiene `is_compound`, `percent_base` y `cost_origin`. Faltan los renglones de la composición y la relación entre concepto y matriz.
- `RoundingPolicy` tiene decimales de cantidad, precio e importe. Falta el de cantidades en matrices. La regla de redondeo va en una sola función, para poder cambiarla según la prueba B.
- La explosión usa las cantidades de agrupador que ya calcula `BudgetTotals`.
- `UsageSource` se registra con la fuente real en M1.3.2. `encode_moved` y `decode_moved` ya guardan usos movidos.
- `version_node` guarda solo el precio. Las versiones nuevas necesitan sus tablas de recursos, renglones, monedas y fórmulas, en la misma migración de M1.3.1.
- El origen de los registros de precio tiene una lista cerrada de valores en la tabla. Si se agrega uno, hay que rehacerla en la migración.
- De tus capturas se usan solo los números de la cuenta, sin claves, descripciones ni catálogo. Todo lo del proyecto 400 va en pruebas privadas.
