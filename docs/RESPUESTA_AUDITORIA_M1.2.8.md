# Respuesta a la auditoría de M1.2.8

> **27/12/2026. Solo investigación.** No cambié el plan, el código ni `main`. Este documento es lo único que se agregó a la rama `revision/m1.2.8`, para que Antonio lo revise con ChatGPT. Revisé `PLAN_M1.2.8.md` en el commit `c7fc004` y el programa en `153e09b`. Nada de lo que propongo aquí está aprobado.

> **Cierre del 28/12/2026.** La auditoría final de ChatGPT, sobre `11ba4b4`, encontró el plan casi completo y pidió una última corrección, sin más investigación: quitar la pregunta sobre 18B y 21F, clasificar bien la decisión 14, separar un campo mal formado de un texto antiguo largo, usar mensajes que no digan una causa que no se puede saber, precisar los porcentajes mixtos y completar CM‑01 y CM‑04. Está hecha y se ve renglón por renglón en `TRAZABILIDAD_M1.2.8.md`, sección 1.4, y en la bitácora, D‑176. **El plan queda listo para que Antonio decida; no está aprobado.** Lo que sigue abajo es el registro anterior y se conserva.

> **Nota del 28/12/2026.** Este documento es el registro de la respuesta del día 27 y su texto se conserva. Después hubo cuatro auditorías. **Donde no coincida con `PLAN_M1.2.8.md`, vale el plan.** Estos puntos ya no valen como están escritos aquí:
>
> | Aquí dice | Ahora | Dónde |
> |---|---|---|
> | Sección 2: la longitud «cuenta letras» | Cuenta puntos de código Unicode | Plan, sección 4.2 |
> | Sección 2: no dice cómo sale un Porcentaje hacia Excel | Sale con su signo: `12.5%` | Plan, sección 4.3 |
> | Sección 3: «se reconocen por el nombre exacto del campo» y, sin encabezado, van en el orden de la vista | El encabezado y el orden solo sugieren. Los acentos cuentan. Una fecha ambigua la eliges tú | Plan, sección 4.7 |
> | Sección 3: seis condiciones para pegar campos | Once reglas | Plan, sección 4.7 |
> | Sección 5: importar definiciones y copiar valores, sin decir qué pasa si falta el campo | Dos operaciones. Copiar valores nunca crea ni cambia un campo | Plan, sección 4.6 |
> | Secciones 4 y 6: fórmulas sin reglas de nombres ni de renombrado | Nombres reservados, referencias y renombrado por referencia | Plan, secciones 4.5.1 y 4.5.2 |
>
> **Sobre las decisiones:** 18B (documento de otro tamaño) y 21F (fechas del recurso) son posteriores a este documento. Se eligieron por encargo de Antonio el 28/12/2026, están vigentes y se explican en el plan, sección 1, y en la bitácora, D‑175 y D‑176.
>
> **Sobre Excel:** la sección 3 sigue bien. El vínculo vivo está fuera (D‑137, punto 4), importar y exportar por archivo sigue en M1.9, y pegar es una captura puntual que no sustituye a ninguno de los dos. Ninguna de estas correcciones aprueba nada.

Dos de mis recomendaciones cambian: la **decisión 1** y el **detalle 21**. El alcance del **detalle 26** se queda, pero su texto tiene que decir mejor qué es de OPUS y qué es límite nuestro. La cita del **folleto** es correcta para obras y para definiciones, no para bibliotecas ni valores.

**Fuentes.** Leí las páginas en imagen, con sus figuras.

- **Manual:** OPUS Presupuesto programable, Módulo 1. Doy la página impresa; en el PDF es dos más (la 35 es la 37). Es de la versión 2016, según su pág. 11 y sus figuras.
- **Folleto:** Novedades OPUS 27, 31 páginas. Sí tengo acceso a él.
- **NEODAPUS:** diseño de M1.2 (RN y §), bitácora (D), roadmap y código.

**Marcas.** [D] documentado en OPUS. [R] deducido de algo documentado. [P] decisión propia de NEODAPUS, aprobada o por aprobar.

## 1. Los cuatro puntos en una tabla

| Punto | Evidencia | Qué hace OPUS | Propuesta para NEODAPUS | Recomendación |
|---|---|---|---|---|
| **1. Propiedades de los campos (decisión 1)** | Manual, págs. 35 y 38 (propiedades), 33 (prefijo y sufijo), 12. Folleto, pág. 13. RN‑65 y diseño §3.12 | Pide Nombre, Descripción, Comentario, Tipo, Longitud y Formato. La Fórmula es de los Calculados (pág. 35), no está en la lista de Personalizados (pág. 38). El formato es para mostrar: un Decimal se trata como Numérico, Moneda o Porcentaje. No dice de qué moneda | Las cuatro propiedades que faltan, en un solo cambio de formato. Moneda obliga a elegir cuál, y su código siempre se ve | **Cambia: de 1a a 1b, con las condiciones de la sección 2** |
| **2. Excel (detalle 21)** | Manual, págs. 60, 122 a 128, 132, 133, 243, 244, 251 y 252. D‑137, punto 4. D‑121. Roadmap | Tiene tres cosas distintas: portapapeles, transferencia por una vez y vínculo que se actualiza en los dos sentidos. Al pegar, las columnas van en el orden de la vista | Conservar copiar y pegar, y permitir que los campos también se peguen. El vínculo sigue fuera. Importar y exportar por archivo sigue en M1.9 | **Cambia: los campos sí se pegan, con vista previa** |
| **3. Fórmulas (detalle 26)** | Manual, págs. 35 a 38 y 12 | 7 tipos de resultado, 20 operadores, 23 funciones y un generador para armarlas | Resultado numérico, con + − * / , paréntesis, redondear, abs, min y max | **Se queda el alcance. Cambia el texto:** lo que falta se anota como límite de NEODAPUS |
| **4. Folleto, pág. 13** | Folleto, pág. 13 (texto y figura) y pág. 21 | Importa **definiciones** de campos, de **obra a obra**. No menciona valores ni bibliotecas | Definiciones desde obra [D] y desde biblioteca [P]. Los valores solo viajan al copiar el recurso [P], RN‑68 | **Se queda la función. Se precisa la cita** |

## 2. Decisión 1: propiedades de los campos

### Cómo funciona cada una en OPUS

| Propiedad | Lo que dice el manual | Lo que no dice |
|---|---|---|
| Nombre | «Nombre del nuevo campo» (pág. 38) | Largo máximo y si admite repetidos |
| Descripción | «Breve información sobre el objetivo o características» (págs. 35 y 38) | Dónde se ve después |
| Comentario | «Comentario adicional» (págs. 35 y 38) | Para qué se distingue de la descripción |
| Tipo de dato | Cadena de caracteres, booleano, entero (de −32,767 a 32,767), entero largo (de −2,147,483,648 a 2,147,483,648), decimal, doble y fecha y hora (págs. 35 y 38) | Si se puede cambiar cuando ya hay datos |
| Longitud | «Si el tipo de campo lo permite, es necesario capturar la longitud». En cadenas, 256 por omisión. El folleto enseña una de 250 | El máximo, y si al pasarse recorta o rechaza |
| Tipo de formato | Sirve para que los datos «puedan mostrarse». Un Decimal se puede tratar como Numérico, Moneda o Porcentaje (págs. 35 y 38) | De qué moneda, con cuántos decimales y si 12.5 % se captura como 12.5 o como 0.125 |
| Fórmula | Solo en los Calculados. Va sobre los demás campos y se arma en el generador (págs. 35 a 38) | Si un calculado puede usar otro calculado |

OPUS separa **qué se guarda** (el tipo) de **cómo se ve** (el formato). Aparte, el formato de cada columna acepta un prefijo y un sufijo libres (pág. 33), que tampoco dicen la moneda.

El folleto enseña el riesgo que preocupa. Sus campos «TOTAL USD» y «TOTAL EN USD» son `decimal(38,10)` y multiplican el Total por un factor escrito en la fórmula. En esa ventana, lo único que dice que son dólares es el nombre.

### Qué implicaría en NEODAPUS

**Longitud.** Solo aplica a texto. Propongo todo esto como [P] por aprobar, porque el manual no lo define:

- Empieza en 256, como OPUS [D], y se puede poner de 1 a 2 000. Cuenta letras, con o sin acento.
- Nunca recorta. Si un texto se pasa, no entra y dice por cuántas letras. Vale al capturar, al pegar y al copiar entre archivos.
- No se puede reducir por debajo de un texto ya guardado. Dice cuántos recursos lo impiden.

**Formato.** Solo aplica a número y calculado, con tres opciones: Numérico, Porcentaje y Moneda. **Nunca cambia el número guardado,** solo cómo se ve. Los decimales ya existen (RN‑65) y se quedan aparte.

- **Porcentaje:** se captura 12.5 y se ve «12.5 %». En una fórmula vale 12.5, y para aplicarlo se escribe `/ 100`. Así se escriben ya los porcentajes en el resto del programa. El manual no dice cómo lo hace OPUS, así que es [P] por aprobar.
- **Moneda:** con las condiciones que siguen.

### Cómo evitar que se confunda con la moneda del precio

Mi motivo para descartar 1b fue que Moneda pone un signo de pesos sin decir de cuál moneda. Eso es un problema de cómo se hace, no una razón para quitar el formato. Se resuelve con siete condiciones, todas [P] por aprobar:

1. **La moneda se elige, no se supone.** Al escoger Moneda se pide cuál, sin nada marcado. Sigue a D‑072: la moneda se pregunta, nunca se supone.
2. **El código siempre se ve,** en el encabezado y en la celda: «Flete (USD)» y «1,250.00 USD». Nunca un signo $ solo.
3. **El código pertenece al campo,** no a la obra. Si cambias la moneda de la obra, un campo en USD sigue en USD y no se convierte. Con valores capturados, su código no se cambia: se crea otro campo. Sigue la regla de D‑070, que ningún importe cambie de moneda en silencio.
4. **No es un precio.** No entra a costos, fórmulas de costo, historial, cotizaciones ni total de la hoja (RN‑65).
5. **Hacia Excel sale el número limpio** y el código va en el encabezado, como hoy los costos. Al pegar, un campo nunca llena el costo.
6. **Entre archivos,** el valor pasa solo si coinciden nombre, tipo y moneda. Si no, no se copia y se dice.
7. **En un calculado,** eliges su moneda. Si la fórmula usa otra o mezcla dos, avisa. No lo impide, porque puedes traer tu propio factor, como en el ejemplo del folleto.

**Hay una ventaja que no había visto.** Hoy, al cambiar la moneda de una obra que tenga campos con números, NEODAPUS avisa: «el programa no sabe si guardan dinero; revíselos». Con el formato Moneda sí lo sabría. Un campo numérico sin formato, llamado «Flete» o «Costo proveedor», es más ambiguo que uno que dice USD.

### Comparación

| Opción | A favor | En contra |
|---|---|---|
| **1a. Descripción y Comentario** | Menos trabajo y menos casos de prueba | Deja fuera dos propiedades documentadas. Si después se agregan, habrá otro cambio de formato (obra del 9 al 10) y otra versión que las anteriores no abren. El dinero guardado en un campo queda sin moneda |
| **1b. También Longitud y Formato, con condiciones** | Tiene las propiedades de la pág. 38. Un solo cambio de formato, el mismo número que 1a. El dinero queda identificado | Más reglas y más pruebas: textos largos, porcentajes, moneda en pantalla, copia, Excel e importación. Algunas reglas son nuestras, porque el manual no las define |
| **1c. Dejar el diseño como está** | No cambia el formato. M1.2.7 podría abrir los archivos | Faltan cuatro propiedades documentadas. RN‑65 las omitió sin decir por qué |

**Recomiendo 1b con esas condiciones.** El manual es la referencia funcional, el cambio de formato se paga una sola vez y el riesgo de la moneda se controla mejor diciendo cuál es que dejándola sin decir. La 1a seguiría siendo segura si prefieres una entrega más corta. No medí cuánto trabajo agrega 1b.

**Dos diferencias que quedarían con 1b:**

- Entero, entero largo, decimal y doble son un solo tipo, número con decimales (RN‑65, [P] aprobado). Fecha no guarda la hora.
- Los campos de la **hoja**, hechos en M1.1, seguirían sin estas propiedades. En OPUS, estas opciones están en la pestaña Vista, que sirve en general para todas las vistas (pág. 32). Propongo no tocarlos en M1.2.8 y anotarlo como pendiente.

## 3. Detalle 21: Excel y transferencia

### Tres operaciones distintas

**A. Dentro del programa**

| Operación | OPUS | NEODAPUS |
|---|---|---|
| Copiar componentes entre matrices con Ctrl+C y Ctrl+V | [D] pág. 10 | Con las matrices, en M1.3 |
| Copiar un recurso arrastrándolo en su catálogo | [D] pág. 253 | Construido (D‑122). Conserva sus campos |
| Traer recursos de otra obra con F5 | [D] pág. 60 | Construido en M1.2.6. Los campos se agregan en M1.2.8 (RN‑68) |

**B. Por una vez, con Excel**

| Operación | OPUS | NEODAPUS |
|---|---|---|
| Copiar los renglones o toda la vista y pegarlos en Excel | [D] págs. 60, 251 y 252 | Construido en M1.2.4. Faltan las columnas de campos |
| Pegar desde Excel en un catálogo. Con clave da de alta; sin clave actualiza las columnas adyacentes | [D] pág. 60 | Construido en M1.2.4, con vista previa (D‑121). Falta aceptar campos |
| «De OPUS a Excel»: completo o seleccionado, con títulos y desglose | [D] págs. 124 a 126 | M1.9, por archivo |
| «De Excel a OPUS»: renglón inicial y final, una celda por columna y «Confirmar actualización» | [D] págs. 127 y 128 | M1.9, por archivo |
| «Actualizar precios desde Excel», por clave y unidad | [D] págs. 243 y 244 | **No encontré que tenga etapa en el roadmap** |

**C. Vínculo que se actualiza en los dos sentidos**

| Operación | OPUS | NEODAPUS |
|---|---|---|
| Celdas de entrada, de salida o de las dos, que se refrescan entre OPUS y Excel | [D] págs. 122, 124, 125 y 133 | **Excluido por D‑137, punto 4** (S‑06 del roadmap) |

### La referencia D‑137

Es correcta, con una precisión: D‑137 tiene cinco decisiones y la del vínculo es la cuarta. **Solo excluye el vínculo vivo, no toda la Liga Office.** Importar y exportar por archivo está asignado a M1.9 en el diseño (§2.2) y en el roadmap.

El manual también las separa. «De OPUS a Excel» y «De Excel a OPUS» están en el grupo Transferir, y el vínculo en el grupo Vincular (pág. 124). Al importar un presupuesto, OPUS **pregunta** si quieres asociar los renglones (pág. 133). De eso deduzco que se puede importar sin dejar vínculo [R]. Por eso NEODAPUS puede conservar todo el grupo B sin hacer el C.

### Qué pasa con los campos

- **Hacia Excel:** se exportan las columnas visibles de la vista (pág. 125), y un campo personalizado se usa como columna (pág. 38). Que se exporten se deduce bien [R].
- **Pegando desde Excel:** la pág. 60 pide que las columnas correspondan a las de la vista. Que funcione con un campo personalizado es una deducción [R]. El manual no lo muestra ni lo prohíbe.
- **Con la ventana «De Excel a OPUS»:** la figura de la pág. 128 trae una lista cerrada de datos y no hay campos personalizados.

### Por qué cambia mi recomendación

El plan decía que los campos salen hacia Excel pero no se capturan pegando. Lo propuse porque el pegado fue donde más fallas hubo en M1.2.4. Ese riesgo es real, pero la restricción es más estrecha que la pág. 60 y el plan no lo decía. También te dejaría sin forma rápida de llenar, por ejemplo, la marca de 500 materiales cuando cada uno es distinto.

**Recomiendo permitir pegar campos en M1.2.8,** con estas condiciones [P] por aprobar:

1. Se reconocen por el **nombre exacto del campo** en el encabezado, o los eliges tú en la vista previa. Sin encabezado, van en el orden de la vista [D, pág. 60], y se ve antes de aplicar.
2. Si un encabezado puede ser un campo o un costo, no se adivina: queda en «Elija qué es».
3. Cada valor pasa por la misma revisión que en la ficha: tipo, longitud, fecha y moneda. «1,250 USD» no entra en un campo en MXN.
4. Una celda vacía no borra (D‑121). Un calculado no se pega. Pegar no crea campos nuevos.
5. Un campo nunca llena un costo, y un costo nunca llena un campo sin que lo elijas.
6. Todo es un solo cambio para Ctrl+Z.

## 4. Detalle 26: fórmulas

### Lo que documenta OPUS y lo que tendría M1.2.8

| Parte | OPUS [D] | M1.2.8 | Límite de NEODAPUS |
|---|---|---|---|
| **Resultado** (pág. 35) | Texto, booleano, entero, entero largo, decimal, doble, fecha y hora | Número con decimales | Sin texto, sí/no ni fecha |
| **Datos que usa** (págs. 12 y 36) | Los campos de la vista, constantes numéricas y de texto, variables del usuario, porcentajes de sobrecosto y fórmulas estándar | Costos, peso, índices 1 a 6, campos numéricos y constantes numéricas | Sin textos, fechas, unidad ni familia, y sin variables del usuario, sobrecostos ni fórmulas estándar |
| **Aritmética** (pág. 37) | + − * / y % (residuo) | + − * / y paréntesis | Sin residuo |
| **Comparación** (pág. 37) | < > == = != <> <= >= | Ninguna | Falta completa |
| **Lógica** (pág. 37) | && , dos barras, ! , AND, OR, NOT y ^ (XOR) | Ninguna | Falta completa |
| **Generador** (págs. 36 a 38) | Listas de variables, constantes, operadores, categorías y funciones, con sintaxis, descripción y ejemplo | El plan no lo dice | Hay que decidirlo; propongo una lista para insertar datos y funciones |

En OPUS `^` es XOR, no potencia. NEODAPUS lo rechaza con un error, así que nadie obtiene un resultado distinto sin darse cuenta.

### Las 23 funciones

| Grupo | Funciones de OPUS (págs. 37 y 38) | En M1.2.8 |
|---|---|---|
| Con equivalente | Suma, Absoluto, Negativo y Redondear | `+`, `abs`, el signo − y `redondear(valor, decimales)` |
| Numéricas sin equivalente | IVA, RedondearMas, RedondearMenos y Truncar | No. El IVA se puede escribir multiplicando por tu tasa |
| Condición | IIF | No |
| Texto | NumeroLetra, Concatenar, LongitudTexto, Minusculas, Mayusculas, SubCadena, RemplazarTexto y RemoverEspacios | No |
| Fecha | Ahora, Hoy, DiaSemana, SumaFecha, ExtraeFecha y FechaALetra | No |

`min` y `max` son de NEODAPUS. No están en la lista del manual.

### Reglas nuestras que no son de OPUS

El manual no dice ninguna de estas. El plan debe marcarlas como [P]:

- Un calculado no puede usar otro calculado (D‑031 para la hoja; el plan la repite para catálogos).
- Un calculado no entra a las fórmulas de costo (RN‑65).
- Si falta un dato, no da resultado (decisión 3, por aprobar).
- El resultado siempre es numérico (detalle 26, por aprobar).

### Recomendación

**Conservar el alcance numérico en M1.2.8 y declararlo como limitación, no como comportamiento de OPUS.** Cubre casos como costo por kilo o total con merma. No cubre condiciones, textos ni fechas.

No recomiendo ampliarlo aquí por una razón concreta: el motor de fórmulas es el mismo de la hoja y de las fórmulas de costo. Agregar condiciones y textos lo cambia de fondo y pide volver a probar los importes. Conviene hacerlo una sola vez, para hoja y catálogos, en una etapa que tú decidas. Hoy no tiene renglón en el roadmap y propongo agregarlo.

**La alternativa** es sumar en M1.2.8 solo truncar, redondear hacia arriba y redondear hacia abajo. Son pocas, pero el manual describe RedondearMas como «redondea un número a su entero más próximo», sin decir «hacia arriba» ni qué hace con negativos.

## 5. Folleto Novedades OPUS 27, página 13

**Sí tengo el documento.** Leí la página y su figura ampliada.

**El texto dice:** «Se importan campos personalizados de forma directa desde otros proyectos, sin recapturar: eliges la obra origen y traes nombre, tipo, longitud y fórmula, con su vista.»

**La figura enseña** la ventana «Importar Campos Personalizados»: «Seleccione la obra desde la cual se importarán los campos personalizados a la obra en curso». Sus columnas son Nombre, Descripción, Comentario, Tipo en Sql, Longitud, Tipo y Fórmula. Los campos salen agrupados por vista.

La pág. 21 describe lo mismo en otro módulo: «eliges la obra y la configuración llega armada».

| Pregunta | Respuesta |
|---|---|
| ¿Importa definiciones? | **Sí, documentado** |
| ¿Importa valores capturados? | **No lo dice.** Ni el texto ni la figura muestran valores. Lo que enumera es la definición |
| ¿Entre obras? | **Sí, documentado** |
| ¿Con bibliotecas? | **No lo dice.** Solo habla de proyectos y obra origen |
| ¿Importa el formato? | **No se ve.** Ni el texto ni la ventana lo mencionan |
| ¿Sirve para campos de los catálogos de recursos? | **No se ve.** El ejemplo trae `vistaPresupuesto` y `vistaProyectoPropuesta` |

Un matiz sobre las bibliotecas: el manual dice que el catálogo general aparece en la lista de proyectos «como un proyecto más» (pág. 12). Quizá se pueda elegir como origen, pero ningún documento lo afirma y no lo voy a citar así.

**Para NEODAPUS,** la función se queda igual con cada parte en su lugar: definiciones desde otra obra [D]; definiciones desde la biblioteca [P] aprobado, §10; valores al copiar un recurso [P] aprobado, RN‑68. Como ya hace la hoja, importar campos no trae valores y no toca un campo que ya existe con ese nombre.

## 6. Cambios que propongo para PLAN_M1.2.8.md

No he aplicado ninguno. Los primeros cuatro necesitan tu decisión; los demás salen de ella o corrigen el texto.

1. **Decisión 1.** Recomendar 1b con las reglas de Longitud, Porcentaje y Moneda de la sección 2. Quitar el argumento de que Moneda no se puede usar y decir que Fórmula es de los Calculados.
2. **Detalle 21.** Cambiar «no se capturan pegando» por el pegado con las seis condiciones de la sección 3.
3. **Detalle 26.** Decir que el manual documenta 7 tipos de resultado, 20 operadores y 23 funciones, y que lo numérico es un límite de NEODAPUS. Agregar cómo se insertan datos y funciones al escribir una fórmula.
4. **Detalle 27.** Los 2 000 pasan a ser el máximo que se puede poner. Cada campo de texto empieza en 256.
5. **Detalle 22.** Para copiar un valor también cuentan la moneda y la longitud. Lo que no cabe no se recorta.
6. **Sección 2, qué entra.** «Importar campos» pasa a «Importar definiciones de campos»: de otra obra [D, folleto pág. 13]; de la biblioteca [P]; sin valores. Agregar el renglón de pegar campos.
7. **Sección 2, qué queda fuera.** Agregar el vínculo con Excel (D‑137, punto 4), importar y exportar por archivo (M1.9) y la lista de lo que falta en fórmulas.
8. **Sección 4.** Marcar como [P] las reglas propias de los calculados. Agregar las de Longitud y Formato.
9. **Sección 6.** Decir que 1a y 1b cuestan el mismo cambio de formato y cuáles datos se agregan. Los campos de la hoja no se tocan.
10. **Sección 8.** Agregar casos: texto de 256 y 257 letras; reducir la longitud con textos guardados; porcentaje en fórmula; campo en USD junto a un costo en MXN; cambiar la moneda de la obra; fórmula con dos monedas; copiar y pegar campos con y sin encabezado; un campo llamado «Precio».
11. **Sección 9.** Las reglas van en el paso 1, los datos nuevos en el 2 y el pegado en el 6, con su revisión antes del cierre.
12. **Sección 11.** Agregar el riesgo de confundir un campo de dinero con un precio, y las siete condiciones.
13. **Sección 12.** Anotar RN‑65 (propiedades, límites de fórmula) y RN‑68 (moneda y longitud).

**Fuera del plan, en el roadmap:** un renglón para las fórmulas completas de hoja y catálogos, otro para «Actualizar precios desde Excel» (págs. 243 y 244), que hoy no encontré asignado, y otro para llevar estas propiedades a los campos de la hoja.

## 7. Lo que no pude verificar

No tengo OPUS funcionando, solo sus documentos. Con ellos no se puede saber:

- De qué moneda es el signo del formato Moneda.
- Si en Porcentaje se captura 12.5 o 0.125.
- El máximo de Longitud, y si OPUS recorta o rechaza lo que se pasa.
- Qué formatos ofrece para texto, fecha y booleano. Solo pone el ejemplo de Decimal.
- Si un calculado puede usar otro calculado, y qué resulta cuando falta un dato.
- Qué argumentos lleva cada función. Solo se ve el ejemplo de Suma (pág. 36) y parte de un Redondear en el folleto.
- Si se puede pegar desde Excel en un campo personalizado.
- Si al importar campos se traen valores o formato, qué pasa con los nombres repetidos y si acepta el catálogo general.
- Si OPUS 27 conserva lo que dice el manual, que es de la versión 2016.

**Se puede aclarar en OPUS** con una prueba corta, si la quieres hacer: crear un campo Decimal con formato Moneda y otro con Porcentaje, capturar 12.5 en los dos, pegar un valor desde Excel e importarlos en otra obra. No detiene el plan, porque en esos casos la regla sería de NEODAPUS y así quedaría marcada.
