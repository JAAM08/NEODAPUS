# M1.2.7: duplicados y homologación de recursos

> **Estado: construido y cerrado el 27/12/2026** (`CIERRE_M1.2.7.md`, D-172). Antonio autorizó construirlo ese día a las 12:32, hora de México, solo en la rama `revision/m1.2.7`, y a las 21:27 autorizó pasarlo a `main`. Reúne siete decisiones y tres dictámenes del 26/12/2026, y once detalles con cinco precisiones, seis decisiones (A a F), seis dictámenes y tres decisiones finales del 27/12/2026. Los límites de tiempo los fijó el mismo día, después de la primera medición. Están construidos los ocho pasos y corregido lo que encontraron las revisiones. Lo que este plan cambia de una línea del diseño ya está en él (revisión 2.24, sección 12).
> Revisado sobre el código de M1.2.6 (`a129b06`). Las reglas RN, DP y § están en `DISEÑO_M1.2.md`, y las D en `BITACORA.md`.

Al terminar esta entrega vas a poder encontrar recursos repetidos en tus catálogos, quedarte con uno y sustituir a los demás, viendo antes qué cambia y pudiendo regresarlo después.

**En M1.2.7 no cambia ningún importe del presupuesto.** Los conceptos todavía no toman su precio de los recursos: eso llega con las matrices, en M1.3. Lo que se deja listo y probado es que, cuando lleguen, sustituir un recurso no pierda un precio ni lo lea en otra unidad.

La referencia funcional es el manual original de OPUS, Módulo 1. Las páginas son las impresas (en el PDF, súmale 2). Cada punto lleva una marca:

- **[D]** Documentado en OPUS, con su página.
- **[R]** Se deduce de algo que el manual documenta, y se dice de qué. Es la definición del diseño (§0.4).
- **[P]** Regla propia de NEODAPUS, no de OPUS. Ya está aprobada, en el diseño o en la sección 1.
- **[P, en concepto]** Detalle propio que solo está en este plan. Son once y están juntos en la sección 1. Antonio los aprobó en concepto y después autorizó construirlos.

En este plan, «el que se queda» es el recurso que se conserva y «los sustituidos» son los que se homologan en él.

## 1. Decisiones aprobadas

Son de Antonio, del 26/12/2026 a las 20:30, hora de México. A las 20:39 dio tres dictámenes que precisan la 1, la 5 y la 6; donde difieren, manda el dictamen, como confirmó a las 20:47. Todas son **[P]**: el manual no define ninguno de estos casos. Lo que se agrega para poder aplicarlas dice **[P, en concepto]**.

| # | Asunto | Lo que se decidió |
|---|---|---|
| 1 | Recursos parecidos | Solo dos atributos descartan una coincidencia: aislamiento del cable y pared del tubo, si los dos recursos lo dicen y es distinto. Toda otra diferencia, también de calibre, amperaje, voltaje, longitud o capacidad, solo se resalta. Homologar a mano sigue disponible |
| 2 | Falta una parte del precio en el que se queda | Se advierte y se pide aceptarlo recurso por recurso. Un componente que no existe es distinto de un importe escrito en cero |
| 3 | Dónde quedan los sustituidos | Ocultos en las listas normales. Un filtro permite consultarlos, ver su destino y revisar su historial |
| 4 | Homologar dentro de una biblioteca | Se permite. Las obras que antes copiaron esos recursos no se modifican solas |
| 5 | Depurar | Empieza vacía siempre, también después de M1.3, y no recuerda selecciones. Tú marcas, puedes marcar todos, y la confirmación es reforzada. Las reglas de integridad no cambian |
| 6 | Cadenas | No se permiten. Para cambiar el destino, primero se revierten las homologaciones involucradas y después se hace la nueva |
| 7 | Entrega | Una sola rama de revisión. `main` no cambia sin autorización expresa |

### Decisión 1. Recursos parecidos

El diseño junta descripciones que comparten al menos 80 % de sus palabras (§6.7, criterio 4). Ese 80 % es el valor inicial y se puede ajustar, como dice el diseño. No cuentan palabras de enlace como «de», «en» o «con». Encima de eso:

1. **Solo dos atributos descartan una coincidencia:**
   - **Aislamiento del cable:** si los dos lo especifican y es distinto, no se proponen como parecidos.
   - **Pared del tubo:** si los dos la especifican y es distinta (delgada o gruesa), no se proponen como parecidos.
2. **Si uno de los dos no lo especifica, no hay contradicción.** Se pueden proponer y se resalta el dato que falta.
3. **Todo lo demás solo se resalta,** sin descartar: calibre, amperaje, voltaje, longitud, capacidad, marca, color, modelo y otros datos.

Estos tres puntos ya están en §6.7 del diseño.

**Dónde se ajusta el 80 % [P].** En la misma ventana de Duplicados posibles, entre 70 y 100 %. Siempre abre en 80 % y el cambio no se guarda, así que los archivos no cambian de formato. Es decisión de Antonio del 26/12/2026 a las 22:11: el diseño dice que se ajusta (§6.7), pero no dónde ni entre qué valores.

**Para qué sirven los números con su unidad.** La resolución de las 20:30 los tomaba en cuenta para detectar parecidos. Prevalece el dictamen: no descartan nada. Sirven para decir bien la diferencia: la ventana enseña «calibre 10» frente a «calibre 12», o «10 A y 5 m» frente a «5 A y 10 m», aunque las palabras sean las mismas. Nada se convierte.

**La unidad del recurso es otra cosa.** Para homologar, RN‑51 sigue pidiendo la misma naturaleza y la misma unidad normalizada. Una medida escrita en la descripción no es la unidad del recurso. Por eso un cable calibre 10 y uno calibre 12, los dos por metro, se proponen y se podrían homologar: la diferencia queda resaltada y quien decide es el usuario.

Repetí el ensayo con esta regla y el valor inicial de 80 %, fuera del programa. El porcentaje de la derecha ya no cuenta las palabras de enlace:

| Descripciones | Solo con el 80 % | Con la decisión 1 |
|---|---|---|
| Cable de cobre suave con aislamiento THW-LS 75 grados 600 V **calibre 10** AWG, y el mismo en **calibre 12** | 88 %: los propone | 86 %: sí, con el calibre resaltado |
| Interruptor termomagnético tipo QO 1 polo **20 A** 120/240 V 10 kA Square D, y el mismo de **30 A** | 87 %: los propone | 86 %: sí, con el amperaje resaltado |
| Extensión eléctrica de **10 A y 5 m**, y extensión eléctrica de **5 A y 10 m** | 100 %: los propone | 100 %: sí, con las dos medidas resaltadas |
| Cable de cobre suave con aislamiento **THHN** 90 grados 600 V calibre 10 AWG, y el mismo en **THWN** | 87 %: los propone | No: otro aislamiento |
| Ese cable **THHN**, y el mismo sin decir cuál es su aislamiento | 93 %: los propone | 92 %: sí, con el dato que falta resaltado |
| Tubo conduit galvanizado **pared delgada** 25 mm con cople, tramo de 3 m, y el mismo en **pared gruesa** | 86 %: los propone | No: otra pared |
| Ese tubo de **pared delgada**, y el mismo sin decir su pared | 85 %: los propone | 82 %: sí, con el dato que falta resaltado |
| Cemento gris CPC 30R saco 50 kg, y Cemento gris CPC-30R **en** saco **de** 50 kg | 78 %: no los propone | 100 %: sí |
| Cable THW-LS calibre 10 AWG color **negro** marca Condumex, y el mismo en **rojo** | 82 %: los propone | 82 %: sí, con el color resaltado |

El ensayo comprueba qué se propone. Cómo se resalta se prueba al construir la ventana.

Los aislamientos que se reconocen por su nombre son THW, THW-LS, THHW, THHW-LS, THHN, THWN, THWN-2, XHHW, XHHW-2 y RHW [P, en concepto]. Cuenta el identificador completo, con sus escrituras autorizadas, y primero el más específico (precisión 1). Uno que no esté en la lista se resalta como cualquier otra palabra.

Lo que resalta la ventana: el aislamiento o la pared que falte, las medidas con su unidad, marca, color, modelo, país, familia, proveedor, subtipo, si es compuesto, y cualquier palabra que solo esté en una de las dos descripciones. El color se toma de la descripción, porque la ficha no tiene ese campo y agregarlo cambiaría el formato.

El aislamiento y la pared solo descartan en las descripciones parecidas. Si dos recursos coinciden por clave, por clave de usuario o por venir del mismo recurso de la biblioteca, sí se proponen y la diferencia se resalta [P, §6.7]. Lo que no llega al 80 %, como «Clavo de 2"» y «Clavo de 2 pulgadas», se puede homologar a mano, como en OPUS [D, pág. 117].

### Decisión 2. Cuando al que se queda le falta una parte del precio

El cable A cuesta $100 + 5 USD y el cable B cuesta $90. Si se queda B, su precio no cambia (RN‑53) y los 5 USD no pasan.

| El que se queda | El sustituido | Qué pasa |
|---|---|---|
| $90, sin componente en dólares | $100 + 5 USD | Se advierte y se pide aceptarlo |
| 4 USD, sin componente en pesos | $100 + 5 USD | Se advierte y se pide aceptarlo |
| Sin ningún precio | $100 | Se advierte y se pide aceptarlo |
| $90 + 0 USD, el cero está escrito | $100 + 5 USD | El componente existe: se avisa del cero, sin pedir aceptarlo |
| $90 + 4 USD | $100 | No falta nada |

La aceptación es de cada recurso, nada viene aceptado y no hay un botón para aceptar todos. El que no se acepta no se sustituye; los demás sí. El programa no toma ni convierte ningún precio.

### Decisión 3. Dónde se ven los sustituidos

No salen en las listas normales. El filtro de estado tiene una opción «Homologados» con una columna que dice por cuál se sustituyó. Desde ahí se abre su ficha, con todo su historial, y se puede revertir. En la ficha del que se queda se ve a quiénes sustituyó.

### Decisión 4. Homologar dentro de una biblioteca

Tu obra trae el cable X, ligado a la biblioteca, y ahí X quedó sustituido por Y. La obra no cambia: ni el recurso, ni su precio, ni su liga. Al comparar dice «en la biblioteca lo sustituye Y» y no ofrece el precio de X. Si quieres Y, lo copias con F5 y homologas X en Y dentro de la obra.

### Decisión 5. Depurar

Ya está en RN‑47 del diseño. La selección empieza completamente vacía siempre, antes y después de que existan las matrices en M1.3. No recuerda lo que se marcó en otra ocasión. «Marcar todos» marca solo lo que cumple las condiciones de eliminación. Sin nada marcado, la depuración no se ejecuta.

La confirmación dice cuántos son y avisa que, hasta M1.3, el programa no sabe cuáles usarán las matrices (RN‑47). Lo que se usa en matrices o tiene información relacionada sigue protegido (RN‑44 y RN‑45).

Los que tienen información relacionada no se eliminan: desde Depurar solo se pueden desactivar (RN‑47). Salen en una lista aparte dentro de la misma ventana, cada uno con su motivo y también sin nada marcado [P]. «Marcar todos» no los toma. La lista aparte es decisión de Antonio del 26/12/2026 a las 22:11, porque el diseño no dice cómo se enseñan.

**Se puede deshacer,** también después de guardar: el recurso regresa con su misma identidad. Si mientras tanto otro tomó su clave, se rechaza y se dice por qué (§9.2).

Se abre desde Herramientas [D, pág. 117] y desde Validación. El manual pone el icono en la ventana Auditoría [D, pág. 40]; que a esa ventana le corresponda aquí Validación es [R], porque las dos señalan errores u omisiones.

En una biblioteca no se ofrece, porque no tiene hoja y todo saldría como «sin usar» [P].

### Decisión 6. Sin cadenas de homologación

Lo impiden dos reglas del diseño que se complementan. Ninguna cambia:

- **RN‑51:** ni el que se queda ni los sustituidos pueden estar ya homologados.
- **§8.6:** el recurso al que apunta un sustituido no puede estar homologado. Por eso, el que ya sustituye a otros no puede ser sustituido mientras esa homologación siga vigente. RN‑51 sola no lo dice.

RN‑37 es el precio neto sin IVA y el precio comparable de las cotizaciones; no tiene que ver con esto y tampoco cambia.

Ejemplo: A está homologado en B y quieres que los dos queden en C.

1. Al elegir B como sustituido, se bloquea y dice: «B sustituye a A. Primero revierte esa homologación».
2. Reviertes A en B. Si ese registro tenía más recursos, regresan todos, porque se revierte completo (RN‑54).
3. Homologas A y B en C. Es una operación nueva, con su registro.

El programa no revierte nada por su cuenta. Un registro ya revertido no estorba [P, en concepto], y su clave deja de llevar al otro recurso (precisión 3). B sí puede seguir recibiendo más sustituidos: eso no forma una cadena [P, en concepto].

### Decisión 7. Cómo se entrega

Todo queda en la rama `revision/m1.2.7`, que sale de `main` en `8f0da95`, ya con el cierre de M1.2.6. A `main` no pasa nada sin autorización expresa, después de las pruebas en Linux y Windows, la revisión independiente y la prueba manual de Antonio.

### Condiciones de Antonio para toda la entrega

1. Se mantienen las reglas ya aprobadas en `DISEÑO_M1.2.md`.
2. No se le atribuyen a OPUS decisiones que el manual no documenta.
3. Las reglas propias se clasifican como [P].
4. Las funciones documentadas conservan su comportamiento funcional.
5. No hay migraciones ni cambios de formato sin necesidad demostrada.
6. No se empieza a construir hasta terminar la actualización documental y dejar registradas las siete decisiones.

### Once detalles, aprobados en concepto

Antonio los aprobó en concepto el 27/12/2026, con cinco precisiones del dictamen de ChatGPT. A las 12:32 autorizó construirlos. Los once son propios de NEODAPUS [P]. La tercera columna separa lo que el manual sí dice [D].

| # | Detalle [P] | Qué dice el manual | Precisión | Dónde está |
|---|---|---|---|---|
| 1 | La lista de aislamientos que se reconocen por su nombre | No habla de aislamientos | 1, decisiones B y C, dictámenes 2 y 6, y decisiones finales 2 y 3 | Sección 1, decisión 1 |
| 2 | Una homologación ya revertida no estorba para hacer otra | No habla de revertir | 3, en lo que toca a revertir | Sección 1, decisión 6 |
| 3 | El que se queda puede recibir más sustituidos después | El que se conserva sustituye a los demás [D, pág. 118]. No dice si después recibe más | Ninguna | Sección 1, decisión 6 |
| 4 | Si hay empate en la fecha del precio, no se propone cuál se queda | Recomienda ver la fecha y el costo [D, pág. 118]. No habla de empates | 2 | Sección 4, paso 3 |
| 5 | La fecha que el programa le puso a un precio de M1.1 no cuenta como reciente | Lo mismo que el 4 [D, pág. 118]. No habla de fechas puestas por el programa | 2, decisión F, dictamen 3 y decisión final 1 | Sección 4, paso 3, y sección 5 |
| 6 | Un sustituido ya no cuenta como clave repetida, y la clave lleva al que se queda | Homologar es para recursos repetidos con diferente clave [D, pág. 117]. No dice qué pasa con la clave | 3 y dictamen 1 | Sección 5 |
| 7 | La clave de un sustituido se rechaza al pegar, y se dice cuál lo sustituyó | No lo dice | 3, decisión A y dictamen 1 | Sección 5 |
| 8 | Si una matriz trae los dos recursos, quedan dos renglones sin sumarse | Se sustituye en cualquier lugar donde se encuentre [D, pág. 118]. No habla de los renglones | Ninguna | Sección 7 |
| 9 | Dos recursos no se homologan si uno contiene al otro | No lo dice | Ninguna | Sección 7 |
| 10 | Un segundo cálculo comprueba que nada cambie | Recomienda verificar unidad, costo y fecha antes de elegir [D, pág. 118]. No habla de comprobar después | 4 | Secciones 8 y 10 |
| 11 | Con 50 000 recursos, buscar duplicados no congela la ventana y se puede cancelar | No da tiempos ni tamaños | 5, decisiones D y E, y dictamen 4 | Precisión 5, paso 3 de la sección 9 y sección 10 |

### Las cinco precisiones

Todas son [P]. Dicen cómo se cumplen los detalles de arriba; no agregan funciones. Ya incluyen las decisiones A a F y los seis dictámenes de las 12:27 y las tres decisiones finales.

**Precisión 1. Aislamientos (detalle 1).**

- Se reconoce el identificador completo, de principio a fin. Un pedazo de otra palabra o de otro identificador no cuenta.
- Se busca primero el más específico: THW-LS antes que THW, THHW-LS antes que THHW, THWN-2 antes que THWN y XHHW-2 antes que XHHW. Lo que ya se reconoció no se vuelve a usar para uno más corto.
- Un cable THW-LS queda como THW-LS, nunca como THW. THW y THW-LS son distintos, así que descartan.
- Una variante que no está en la lista, como RHW-2, no se toma por RHW. Se trata como dato no reconocido: se resalta y no descarta.
- Mayúsculas y minúsculas son lo mismo.
- **Escrituras autorizadas (decisión C).** Salen de los diez nombres de la decisión 1; no hay ninguno nuevo. Cada una se reconoce completa:

| Aislamiento | Escrituras que se reconocen |
|---|---|
| THW-LS | THW-LS, THW LS, THWLS, THW - LS, THW -LS y THW- LS. Con guion largo: THW – LS, THW–LS, THW –LS y THW– LS |
| THHW-LS | THHW-LS, THHW LS, THHWLS y THHW - LS. Con guion largo: THHW–LS y THHW – LS |
| THWN-2 | THWN-2, THWN2 y, con guion largo, THWN–2. Con espacio es ambigua |
| XHHW-2 | XHHW-2, XHHW2 y, con guion largo, XHHW–2. Con espacio es ambigua |
| THW, THHW, THHN, THWN, XHHW y RHW | Solo así, sin otra variante |

Las cuatro escrituras con espacios junto al guion se autorizaron una por una (dictamen 6 y decisión final 3). No se quitan guiones ni espacios en general, y THHW-LS nunca se confunde con THW-LS. Una escritura parecida que no está en la tabla, como «THHW -LS», se trata igual que RHW-2: dato no reconocido, que se resalta y no descarta.

El guion largo es el que Word pone a veces en lugar del corto. Antonio autorizó esas ocho escrituras el 27/12/2026 (D‑166). La raya «—» no está autorizada: «THW — LS» se resalta y no descarta. Los tres guiones que se ven igual que el corto, U+2010, U+2011 y U+2012, se leen como el corto; Antonio los autorizó ese mismo día (D‑170). Tampoco están autorizados el signo menos ni otros trazos: «THWN—2» o «XHHW−2» se resaltan y no descartan. Lo mismo «THWN/2», y con la misma causa «THWN.2» y «THWN_2»: no están en la tabla y no se toman por THWN (D‑171).

- **Un 2 separado es ambiguo (dictamen 2 y decisión final 2).** «THWN 2 AWG» puede ser THWN-2 o THWN calibre 2, y «XHHW 2» tiene la misma duda. Se resaltan, no se reconocen como THWN-2 ni XHHW-2 y no se usan para descartar: si una de las dos descripciones trae uno, el aislamiento no descarta.
- **2/0 es un calibre completo (decisión final 2).** «XHHW 2/0» es XHHW en calibre 2/0 y «THWN 2/0» es THWN en calibre 2/0; no son ambiguos. «THWN-2/0» y «XHHW-2/0», con guion, no están en la tabla: el 2/0 se resalta como calibre, y el aislamiento queda como dato no reconocido, que no descarta.

- **Dos o más aislamientos (decisión B).** Se juntan los reconocidos en cada descripción. Si las dos tienen al menos uno y no comparten ninguno, se descarta el parecido. Si comparten uno, se propone y los demás se resaltan. Si una no tiene ninguno reconocido, no descarta.

| Una descripción | La otra | Resultado |
|---|---|---|
| THW-LS/THHW-LS | THW-LS | Comparten uno: se propone y se resalta THHW-LS |
| THW-LS/THHW-LS | THHN | No comparten: se descarta |
| THHN/THWN-2 | THWN-2 | Comparten uno: se propone y se resalta THHN |
| THHN/THWN-2 | THWN | No comparten: se descarta, porque THWN no es THWN-2 |

Que se proponga depende además del parecido entre las descripciones y de la misma unidad, como siempre.

**Precisión 2. Fechas de los precios de M1.1 (detalles 4 y 5).** Al abrir una obra de M1.1, a un costo sin fecha se le pone la del día (D‑054). Revisé qué queda guardado para poder comprobarlo después:

- El registro del historial dice que entró al actualizar la obra, con la hora en que se hizo.
- La «Fecha de creación o actualización» del recurso, que es otro dato, se deja vacía en los que no traían fecha y se llena en los que sí la traían.

Con eso se clasifica, mirando el registro donde esa fecha entró por primera vez:

| Qué dice el archivo | Qué se puede afirmar | ¿Cuenta como reciente? |
|---|---|---|
| Entró por captura, alta, pegado o cotización, y nada dice que llegó de otra obra o biblioteca | La puso esa operación, con el límite de abajo | Sí |
| Entró al actualizar la obra, y no coincide con el día en que se actualizó | Ya venía en la obra de M1.1 | Sí |
| Entró al actualizar la obra, coincide con ese día y la fecha del recurso está vacía | La puso el programa | No |
| Entró al actualizar la obra, coincide con ese día y el recurso sí tiene fecha | No se puede saber. Pudo capturarse ese mismo día, o la obra pasó antes por M1.2.1 o M1.2.2, que todavía no separaban las dos fechas | No. Dice «fecha sin comprobar» |
| Llegó de una biblioteca o de otra obra, con cualquier fecha | Es la que decía ese archivo. Aquí no hay cómo comprobar quién la puso allá | No. Dice «fecha sin comprobar» (decisión F) |

**Cómo se sabe que llegó de fuera.** De una biblioteca lo dicen el origen del registro o la liga del recurso, que guarda la fecha con que se copió. Si llegó de otra obra, o de una biblioteca sin quedar ligado, al copiarlo solo lo dice una nota del historial: «Copiado de…» o «Precio de…».

Hoy ningún dato del archivo comprueba una fecha importada, así que en la práctica ninguna cuenta. Si después capturas aquí un precio con otra fecha, esa sí cuenta. Se propone el más reciente entre los que cuentan; los demás enseñan su fecha y dicen que está sin comprobar.

La hora se guarda en tiempo universal, así que al comparar el día se admite el anterior y el siguiente. Si solo hay fechas que no cuentan, no se propone cuál se queda; tú eliges. El programa no cambia ninguna fecha ni agrega datos al archivo.

**Límites.** Alguien pudo capturar en M1.1 la fecha del mismo día en que se abrió la obra y después borrar la fecha del recurso: se vería como puesta por el programa, y tampoco se propone. Y la nota que dice que un precio llegó de otra obra se puede editar: si se borró, se ve como un alta o una captura. Lo mismo pasa con lo que se pega desde una lista copiada en otra obra: solo se ve que se pegó. Antonio aceptó ese límite (decisión final 1): se enseña la fecha que hay, tú eliges, y nunca se dice de dónde vino ni que está comprobada. La decisión F sigue igual para lo que el archivo sí dice que llegó de fuera.

**Precisión 3. Claves de los sustituidos (detalles 2, 6 y 7).**

- **La clave original se conserva.** El sustituido sigue en el archivo con su clave, y no se puede editar mientras lo esté. Además, el registro de la homologación la anota en su campo de nota, que ya existe, para que se siga viendo aunque después de revertir le cambies la clave.
- **A quién lleva.** Se juntan los recursos de esa naturaleza que tienen la clave, y cada sustituido se cambia por el que lo sustituyó. Si queda uno solo, es ese. Si quedan dos o más, la clave es ambigua: se dice cuáles son y no se elige ninguno.
- **Es un solo salto,** porque no hay cadenas. Si el que se queda cambió de clave, se enseña la que tiene hoy. Si está inactivo, se dice.
- **RN‑05 no cambia.** La clave del sustituido sigue ocupada (RN‑03), nadie más la puede tomar y no se crea otra repetida. Las marcas de repetidas de M1.1 no se tocan.
- **Al revertir se acaba.** Esto se calcula con las homologaciones vigentes y no se guarda aparte. Después de revertir, o de deshacer, la clave vuelve a llevar a su propio recurso. Si en M1.1 estaba repetida, el aviso regresa.
- **Solo informa.** Sirve para decir cuál es el vigente e ir a él. No escribe nada en otro recurso.
- **Al pegar desde Excel (decisión A y dictamen 1).** El renglón con la clave de un sustituido se rechaza y el aviso dice cuál es el vigente. No se redirige ni se modifica ningún recurso. Los demás renglones siguen como hoy.
- **Si esa clave también es la del vigente,** y no hay duda de cuál es, el renglón se acepta y entra al vigente, por su propia clave. Pasa con las repetidas de M1.1: había dos «001» y uno se homologó en el otro.
- **Si hay varios destinos posibles,** el renglón no entra, se dice cuáles son y no se elige ninguno.

**Precisión 4. Comprobación de integridad (detalle 10).**

- **De verdad independiente.** Lee el archivo guardado con consultas propias y hace sus cuentas aparte. No usa ninguna función del programa: ni sus reglas, ni su conversión de monedas, ni sus fórmulas, ni su forma de leer y guardar. Se escribe a partir del diseño, no del código.
- **Qué compara,** en todos los recursos y no solo en los homologados: costo nacional y extranjero, monedas y tipos de cambio, fecha del precio y del recurso, unidad, costo base y costo final. También el historial y el total del presupuesto.
- **Cuándo.** Antes y después de homologar, de revertir y de cancelar; con deshacer y rehacer; y otra vez después de guardar, cerrar y abrir.
- **Qué sí puede cambiar al homologar y revertir:** el estado, a quién apunta, la hora de actualización, el registro de la homologación y los usos inventados que se mueven. Cualquier otra diferencia es una falla. Al cancelar no cambia nada.
- **Se prueba a la comprobación.** Se pone a propósito un error de cada tipo (precio, moneda, fecha, unidad y costo final) al homologar, al revertir y al cancelar. Tiene que encontrarlos todos.

**Precisión 5. Buscar duplicados entre 50 000 recursos (detalle 11).** El diseño ya pide que una búsqueda grande enseñe su avance, se cancele con Esc y no congele la ventana (§7.7). No da tiempos para duplicados; los 200 ms del diseño son del buscador F5. **Los límites de tiempo se fijaron después de medir (decisión D).** Se mide así:

| Qué se mide | Cómo | Qué se exige |
|---|---|---|
| Tiempo total | Los cinco criterios juntos | 10 segundos |
| Que la ventana responda | La pausa más larga entre dos respuestas de la ventana mientras busca, moviendo la lista y escribiendo | 0.3 segundos |
| Cancelar | Desde Esc hasta que la búsqueda se detiene, al principio, a la mitad y casi al final | 0.5 segundos |
| Después de cancelar | No se enseña ningún grupo, ni parcial. El catálogo y el archivo quedan idénticos y Ctrl+Z no gana pasos | Siempre, desde la primera medición |

- **Qué programa:** el de verdad, completo y optimizado, con su ventana y los cinco criterios. No un ensayo aparte.
- **Datos:** 50 000 recursos inventados, siempre los mismos, con repetidos sembrados de los cinco criterios. Y un catálogo difícil, del mismo tamaño, donde casi todas las descripciones comparten palabras.
- **Parecido:** 70, 80 y 100 % en los dos catálogos.
- **Repeticiones:** cinco veces cada caso, sin otro trabajo en el equipo. Se anotan las cinco y se señala la peor.
- **Qué se anota:** procesador, núcleos, memoria, sistema, versión del equipo de GitHub, commit del programa y todos los tiempos.
- **Dónde (decisión E).** En la CI de Linux y Windows, con la misma receta en las dos. Hoy la CI ya construye optimizado el ejecutable de Windows; el de Linux y la medición se agregan al construir. Esos equipos dibujan la ventana sin tarjeta de video, así que su respuesta se anota con esa condición. En la computadora de Antonio se mide y se anota como referencia; no aprueba ni reprueba.

**Cómo se deciden los límites:**

1. Se mide al final del paso 3, cuando ya existen los cinco criterios, la ventana y cancelar.
2. Se le presentan a Antonio todos los tiempos, con una propuesta para cada límite.
3. El trabajo se detiene ahí hasta que él decida. No se sigue con el paso 4.
4. Lo que decida se anota y desde entonces la CI lo exige en Linux y Windows. Si una medición no lo cumple, se corrige el programa o se le pregunta. El límite no se cambia por otra vía.
5. En el paso 7 se vuelve a medir sobre el commit final.

Mientras no hubo límites, la CI exigió que la medición corra y termine bien, que cancelar no deje resultados parciales ni cambios en los datos, y que queden registrados los tiempos y las condiciones. Ningún tiempo aprueba ni reprueba (dictamen 4).

Los 10 segundos, 200 milésimas y 1 segundo que traía este plan en `3c3cad7` eran una propuesta mía. No se aprobaron y no son criterio de nada.

**Primera medición del programa completo, 27/12/2026.** Está en `MEDICION_M1.2.7.md`, con todos los tiempos, los equipos y una propuesta de límites. Lo peor fue 5.2 segundos en total, 168 milésimas de pausa y 201 milésimas para cancelar. **Límites decididos por Antonio el 27/12/2026 a las 14:09** (D‑164): 10 segundos la búsqueda, 0.3 la pausa y 0.5 cancelar. La CI los exige en Linux y Windows, con los dos catálogos y los tres parecidos. Solo él los cambia: si una medición los rebasa, se corrige el programa o se le pregunta.

**Antes solo se había medido** un ensayo aparte, no el programa. Solo cubre el criterio 4, sin las reglas de aislamiento y pared ni quitar las palabras de enlace:

| Condición | Medida del 27/12/2026 |
|---|---|
| Equipo | Computadora virtual con Linux, 4 núcleos Intel Xeon a 2.1 GHz y 15 GB de memoria |
| Optimizado, cinco veces | De 7.5 a 7.7 segundos |
| Sin optimizar, dos veces | 80 segundos |

La versión anterior de este plan decía 2.5 segundos. En aquella ocasión no se anotó el equipo y hoy no se repite, así que ese dato se retira. Ese ensayo no sirve para fijar límites.

### Seis decisiones del 27 de diciembre

Son de Antonio, a las 10:48, hora de México, con el último dictamen de ChatGPT. Todas son [P]: el manual no habla de estos casos. Resuelven los puntos A a F, que estaban por decidir. Fue una aprobación de documentos.

| # | Asunto | Lo que se decidió | Dónde queda |
|---|---|---|---|
| A | Pegar desde Excel la clave de un sustituido | Se rechaza el renglón y se dice cuál es el recurso vigente. No se redirige ni se modifica nada solo. El dictamen 1, más abajo, dice cuándo entra porque también es la clave del vigente | Precisión 3 y sección 5 |
| B | Dos aislamientos en una descripción | Se descarta el parecido solo cuando los aislamientos reconocidos de una y de otra no comparten ninguno | Precisión 1 |
| C | El mismo aislamiento con espacio o sin guion | Se reconoce, solo con las escrituras completas autorizadas. Sin coincidencias parciales | Precisión 1 |
| D | Límites de tiempo | No se fijan todavía. Primero se mide el programa completo, se presentan los resultados con una propuesta y decide Antonio. Nadie más los cambia | Precisión 5, paso 3 de la sección 9 |
| E | Dónde se exige el rendimiento | En la CI de Linux y Windows, con el ejecutable optimizado y condiciones que se puedan repetir. En la computadora de Antonio solo se mide y se anota | Precisión 5 y sección 10 |
| F | Fechas que llegan de bibliotecas u otras obras | No cuentan como recientes cuando no se puede comprobar su procedencia | Precisión 2 |

### Seis dictámenes del 27 de diciembre

Son de Antonio, a las 12:27, hora de México, con los dictámenes de ChatGPT. Cierran los cinco puntos que este plan traía por aclarar y agregan una escritura. También fueron solo de documentos.

| # | Asunto | Lo que se decidió | Marca | Dónde queda |
|---|---|---|---|---|
| 1 | Pegar «001» cuando es la clave de un sustituido y también la del vigente | Se acepta y entra al vigente, si no hay duda de cuál es. Si hay varios destinos posibles, se dice y no se elige. La clave de un sustituido que no sea también la del vigente se sigue rechazando | [P] | Precisión 3, secciones 5 y 8 |
| 2 | «THWN 2 AWG» | Es ambiguo. Se resalta, no se reconoce solo como THWN-2 y no sirve para descartar | [P] | Precisión 1, sección 8 |
| 3 | Fechas de precios importados | La decisión F se conserva. No cambia sin autorización expresa de Antonio | [P] | Precisión 2 |
| 4 | La CI mientras no haya límites | La medición debe correr y terminar bien, cancelar no deja resultados parciales ni cambios, y se registran tiempos y condiciones. Nada falla por tardar hasta que Antonio decida un límite. Ejecutables optimizados en Linux y Windows | [P] | Precisión 5, secciones 9 y 10 |
| 5 | La marca [R] | Sigue siendo «Deducido», como en el diseño (§0.4) | No aplica | Inicio del plan |
| 6 | «THW - LS» | Se agrega a las escrituras autorizadas de THW-LS, como identificador completo. No se quitan separadores en general ni se aceptan pedazos | [P] | Precisión 1, sección 8 |

### Tres decisiones finales y autorización

Son de Antonio, del 27/12/2026 a las 12:32, hora de México. Todas son [P].

| # | Asunto | Lo que se decidió | Dónde queda |
|---|---|---|---|
| 1 | Precio sin procedencia: se pegó desde una lista de otra obra, o perdió la nota de su origen | Se acepta como límite. Se enseña la fecha disponible y tú eliges. No se inventa la procedencia ni se presenta como verificado. La decisión F sigue cuando sí se sabe que llegó de otra obra o biblioteca | Precisión 2, secciones 8 y 11 |
| 2 | Ambigüedad eléctrica | «XHHW 2» es ambiguo, igual que «THWN 2 AWG»: se resaltan y nunca se homologan solos. 2/0 es un calibre completo, no la terminación -2 | Precisión 1, sección 8 |
| 3 | Más escrituras autorizadas | THHW - LS es THHW-LS. THW -LS y THW- LS son THW-LS. Nunca se confunden entre sí | Precisión 1, sección 8 |

El programa nunca homologa solo ningún par, ambiguo o no. Homologar a mano sigue disponible.

**Autorización.** Antonio autorizó construir M1.2.7 en `revision/m1.2.7`, después de actualizar este plan. No incluye modificar ni integrar `main`. Al terminar se entregan los commits, el diff, las pruebas y la CI para una nueva revisión independiente.

### Decisiones durante las revisiones independientes

Son de Antonio, del 27/12/2026, hora de México: a las 16:30 y 16:32 después de la primera revisión, y a las 19:29 después de la final. [P].

| Asunto | Lo que se decidió | Dónde queda |
|---|---|---|
| Las escrituras ya autorizadas, con el guion largo de Word | Valen igual que con el corto: THW – LS, THW–LS, THW –LS y THW– LS son THW-LS; THHW–LS y THHW – LS son THHW-LS; THWN–2 es THWN-2 y XHHW–2 es XHHW-2 | Precisión 1, sección 8 |
| Los tres guiones de Word y de los PDF que se ven igual que el del teclado: U+2010, U+2011 y U+2012 | Autorizados: se leen como ese guion | Precisión 1, sección 8 |
| Una obra que otro programa cambió y cuyas homologaciones ya no coinciden con sus recursos | No se abre; se usa un respaldo | Secciones 6 y 8 |

**Ya no queda nada por decidir.** Los límites de tiempo, que faltaban, los fijó Antonio después de la primera medición (decisión D y D‑164).

## 2. Reglas que ya estaban aprobadas y no cambian

| Regla | Origen |
|---|---|
| Solo se homologan recursos de la misma naturaleza y la misma unidad. Con otra unidad se bloquea. Nada se convierte | DP‑6, RN‑51 |
| Dos unidades son la misma sin contar mayúsculas, acentos ni espacios de sobra. «m2» y «m²» son distintas | Plan de M1.2.6, decisión 13 |
| El precio del que se queda no cambia. Los sustituidos conservan ficha, historial, cotizaciones y documentos | RN‑53 |
| Ni el que se queda ni los sustituidos pueden estar ya homologados. Un recurso no se homologa en sí mismo | RN‑51 |
| El que ya sustituye a otros no puede ser sustituido hasta revertir esa homologación | §8.6, que complementa a RN‑51 |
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
| **Vista previa.** Clave, descripción, unidad, precio completo en sus dos monedas, costo final y fecha de cada uno, lo que se queda con los sustituidos, los usos que se moverían y su efecto en el costo directo. Hasta M1.3, los usos y ese efecto son inventados y solo salen en las pruebas | [D] pág. 118: revisar unidades, costo y fecha. La pantalla: [P] aprobado, RN‑52 |
| **Revertir homologación,** aunque hayas guardado y cerrado | [P] aprobado, RN‑54 |
| **Reemplazar al eliminar.** El botón que hoy está apagado cuando un recurso está en uso. Hasta M1.3 nada está en uso, así que por ahora solo se prueba | [P] aprobado, RN‑45 |
| **Depurar catálogo,** desde Herramientas y desde Validación | [D] págs. 40 y 117; que Validación corresponda a Auditoría es [R]. Se elimina solo lo que no tiene información relacionada; lo demás solo se puede desactivar desde ahí: [P] aprobado, RN‑47. Decisión 5 |
| **Matrices donde se usa.** El panel con su navegación y sus columnas: dónde se usa (matriz, concepto o versión), C (compuesto), clave, tipo, descripción, unidad, cantidad, rendimiento, total, y si es de la obra de trabajo o de una versión. Hasta M1.3 dice que no hay usos registrados y lista lo que sí hay: historial, cotizaciones, documentos y liga | [D] pág. 120. Por etapas: [P] aprobado, §6.8 |

### Qué criterios juntan a dos recursos

Siempre dentro de la misma naturaleza [P aprobado, §6.7]. Cada grupo dice cuál se cumplió:

1. La misma clave, en obras de M1.1 que ya la traían repetida.
2. La misma descripción y la misma unidad.
3. La misma clave de usuario y la misma unidad.
4. Descripciones parecidas y la misma unidad, con la regla de la decisión 1.
5. Copiados del mismo recurso de la misma biblioteca.

Ningún grupo junta unidades distintas. Si dos recursos coinciden por el criterio 1 o el 5 y su unidad es otra, salen aparte, con el motivo [P, §6.7], y no se pueden homologar (RN‑51). No se esconden, porque una clave repetida hay que corregirla.

### Qué queda fuera

| Función | Etapa |
|---|---|
| Usos reales, su efecto real en el costo directo y navegar a la matriz | M1.3 |
| Insertar componente en varias matrices [D, págs. 118 y 119] | M1.3 |
| Convertir entre unidades para poder homologar | Sin fecha (diseño, §2.2) |
| Documentos y campos personalizados | M1.2.8 |
| Marcar un grupo como «no son repetidos» para que ya no salga. Es una idea mía y pediría guardar un dato nuevo en el archivo | No se propone |

## 4. Cómo se homologa

1. Entras por Homologar claves, por Duplicados posibles, o marcando recursos en una lista y con el botón derecho.
2. Si hay naturalezas o unidades distintas, o alguno ya sustituye a otros, se dice cuáles y no se puede seguir con ellos.
3. Eliges el que se queda. Viene propuesto el de precio más reciente. No se propone ninguno si hay empate [P, en concepto]. Un precio de M1.1 al que el programa le puso la fecha del día en que se abrió la obra no cuenta como reciente [P, en concepto]; tampoco una que no se pueda comprobar, como las que llegan de bibliotecas u otras obras (precisión 2 y decisión F).
4. La vista previa enseña todos los precios completos, con su moneda y su fecha, el costo final y el efecto en el costo directo de los usos que se mueven (RN‑52), y resalta calibre, medidas, marca, color y las demás diferencias. $0.00 y «sin precio» se ven distintos.
5. Aceptas, recurso por recurso, donde falte una parte del precio (decisión 2) y das Terminar. Todo es un solo paso: entra completo o no entra nada.

**Para regresar.** Antes de guardar, Ctrl+Z lo deja como si nunca hubiera pasado. Después de guardar, Ctrl+Z o «Revertir homologación» regresan a cada sustituido a como estaba, activo o inactivo, y el registro queda con la fecha en que se revirtió. Si después deshaces una reversión que ya habías guardado, se hace una homologación nueva, con su propio registro (RN‑54). Se revierte la homologación completa, no un recurso suelto. Los cambios que hayas hecho en el que se queda se conservan.

### Cómo se combina con tus reglas del 26 de diciembre

| Tu regla | Al homologar |
|---|---|
| Con otra unidad, el precio no pasa y no se puede forzar | La homologación se bloquea para ese recurso, tampoco con un comando armado a mano. Los demás siguen |
| La unidad no se cambia sola para resolverlo | Igual. Si la unidad está mal escrita, la corriges tú antes. Con cotizaciones, la unidad está protegida desde M1.2.5 |
| Preguntar si falta la parte en otra moneda | No se toma ningún precio, así que esa pregunta no aplica. Se usa la decisión 2 |
| $0.00 no es lo mismo que «no existe» | Se conserva: $0.00 cuenta como precio y se avisa; lo que no existe se dice y se acepta |
| Las monedas no se convierten | Se comparan a la vista, cada importe en la suya. No se dice cuál es «más barato» entre monedas distintas |

### Lo que no viaja al que se queda

Precio, historial, cotizaciones, proveedor, familia, documentos, fórmulas y liga con la biblioteca se quedan en cada sustituido. La vista previa dice cuántas cotizaciones vigentes dejarían de entrar al comparativo, para que no se te pierdan de vista.

## 5. Huecos entre el diseño y el programa

Los encontré en el código y con pruebas en una copia aparte. Lo que se hace cumple la regla o la decisión que se cita, ya aprobada. Lo que no viene de ninguna dice [P, en concepto].

| Lo que encontré | Qué se hace |
|---|---|
| **Una clave repetida de M1.1 seguiría marcada para siempre.** Homologué un «001» en el otro: el aviso no se quitó y traer un precio para «001» se siguió rechazando con «hay 2 con esa clave» | Un sustituido ya no cuenta como repetido. La clave lleva al que se queda, si no hay duda de cuál es [P, en concepto], precisión 3 |
| **Las reglas internas no revisan la unidad.** Todavía no hay botón para homologar, pero al hacerlo por dentro, metros en kilos entró sin protesta | Se rechaza en el comando y también al revisar el archivo (RN‑51) |
| **El que se queda puede cambiar de unidad** aunque ya sustituya a otros | No cambia mientras tenga sustituidos. Escribir la misma unidad de otra forma sí se admite (§8.6) |
| **Las reglas internas aceptan una cadena.** Con A ya en B, homologar B en C entró sin protesta, aunque el diseño no lo permite (§8.6) | Se rechaza en el comando y también al revisar el archivo (decisión 6) |
| **La biblioteca ofrece el precio de un sustituido.** Al comparar, el recurso X, ya homologado allá, todavía podía pasar su precio | Decisión 4 |
| **Las listas no tienen filtro para homologados** | Decisión 3 |
| **La clave de un sustituido solo dice «ya existe».** No dice quién la tiene ni qué usar | El mensaje dice cuál lo sustituyó. Al pegar desde Excel se rechaza ese renglón, como hoy, y se dice cuál es. Nunca se cambia de recurso solo [P, en concepto] y decisión A. Si también es la clave del vigente, entra a él (dictamen 1) |
| **La consulta de usos solo cuenta, no mueve.** El diseño pide que también mueva y regrese (§9.4) | Se completa y se prueba con usos inventados (§9.4) |
| **Un precio sin fecha de M1.1 parece el más nuevo,** porque al abrir la obra recibe la fecha del día (D‑054) | Se reconoce por lo que quedó en el archivo, y si no se puede comprobar tampoco se propone [P, en concepto], precisión 2 |

## 6. Los archivos no cambian de formato

**No hay migración.** La obra se queda en el esquema 8 y la biblioteca en el 3. Los registros de homologación tienen su lugar desde M1.2.1. Guardé y volví a abrir obras con recursos homologados y llegaron iguales.

- Una obra con homologaciones abre en M1.2.6: ahí los sustituidos se ven como «homologado» y solo se consultan.
- No conviene editarla ahí. M1.2.6 no tiene todos los candados: por ejemplo, deja cambiar la unidad del recurso que se conservó, y entonces M1.2.7 ya no abre la obra. No se pierde nada: se regresa la unidad en M1.2.6 o se abre un respaldo.
- Si el registro de homologaciones y los recursos no dicen lo mismo, la obra no se abre. El mensaje dice por qué, que el archivo quedó como estaba y qué hacer (D‑170), y si es una obra o una biblioteca (D‑171).
- SQLite ya impide borrar un registro de homologación o a quien aparece en él, aunque se intente con otro programa.
- La versión que se anota en los archivos pasa a `0.1.0-m1.2.7` (D‑137).

## 7. Lo que se deja preparado para M1.3

Se prueba con usos inventados, para que las matrices no obliguen a rehacer esto:

- **La misma matriz trae los dos cables.** Quedan dos renglones del que se queda, sin sumarlos, para poder regresar cada uno a su lugar [P, en concepto].
- **Uno contiene al otro.** Homologar un básico en un material que lleva dentro, o al revés, se bloquea: el costo daría vueltas sin fin [P, en concepto].
- **Usos agregados después de homologar.** Al revertir se quedan con el que se quedó. Solo regresan los que se movieron (RN‑54).
- **Versiones congeladas.** No cambian nunca (D‑032).

## 8. Casos que intentan romperlo

Se escriben antes que el programa. Un segundo cálculo independiente (precisión 4) dirá qué debió quedar, también con obras al azar. Se pondrán errores a propósito: si uno pasa sin que falle una prueba, falta una prueba.

| Se intenta | Debe pasar |
|---|---|
| Unidades «m» y «M», «m2» y «m²», «PZA» y «pza», metro y rollo; con varios a la vez | Solo las que son la misma se homologan. Las otras se bloquean con su motivo |
| Todas las combinaciones de pesos, dólares, $0.00 y sin precio, en el que se queda y en los sustituidos | Ningún importe cambia. Se pide aceptar solo cuando falta una parte, y por separado en cada recurso |
| Otro calibre, amperaje, voltaje, longitud o capacidad; 10 A y 5 m contra 5 A y 10 m; 20 A contra 20 mm | Si llegan al 80 %, se proponen con cada medida resaltada. Ninguna diferencia de estas descarta |
| La misma medida, pero otra unidad del recurso: el mismo cable por metro y por rollo | No se juntan como parecidos ni se pueden homologar (RN‑51) |
| THHN contra THWN; pared delgada contra gruesa; uno que no dice su aislamiento o su pared; los dos sin decirlo | Los dos primeros no se proponen como parecidos. El tercero sí, con el dato que falta resaltado. En el cuarto no hay nada que comparar |
| THW contra THW-LS; THHW contra THHW-LS; THWN contra THWN-2; RHW contra RHW-2; una palabra que solo contiene esas letras; mayúsculas y minúsculas | Los tres primeros son distintos y no se proponen. RHW-2 no está en la lista: se resalta y no descarta. Un pedazo de palabra no cuenta |
| Cada escritura autorizada contra las otras del mismo aislamiento: THW-LS, THW LS, THWLS, THW - LS, THW -LS y THW- LS; THHW-LS, THHW LS, THHWLS y THHW - LS; THWN-2 y THWN2; XHHW-2 y XHHW2; y las ocho autorizadas con guion largo | Son el mismo aislamiento. No descartan |
| THW - LS, THW -LS y THW- LS contra THW; THHW - LS contra THHW y contra THW - LS | Siempre son aislamientos distintos |
| «THW - LSX»; «THHW -LS»; «THHW- LS»; las mismas con guion largo; «THW — LS» y «THWN—2», con raya; «XHHW−2», con signo menos; «THWN/2», «THWN.2» y «THWN_2» | No se reconocen como THW-LS ni como THHW-LS. Tampoco como THW ni THHW: se resaltan y no descartan |
| THW LS contra THW; THWLSX, XTHWLS y otras palabras que contienen el nombre | THW LS es THW-LS, distinto de THW. Las palabras que solo lo contienen no se reconocen |
| THWN 2 AWG y XHHW 2, contra THWN, THWN-2, XHHW y XHHW-2 | Ambiguos: se resaltan, no se reconocen con la terminación -2 y no descartan |
| THWN 2/0 y XHHW 2/0, contra THWN, THWN-2, XHHW y XHHW-2 | Son THWN y XHHW en calibre 2/0. Descartan contra la variante -2 y no contra la suya |
| THWN-2/0 y XHHW-2/0, con guion | 2/0 se resalta como calibre. El aislamiento no se reconoce y no descarta |
| Dos o tres aislamientos en una descripción, en distinto orden, repetidos, y con uno que no está en la lista | Solo se descarta si los reconocidos de una y otra no comparten ninguno. El que no está en la lista no cuenta para eso |
| Negro contra rojo, Condumex contra Viakon, con el dato en la descripción o en la ficha | Se proponen y se resalta cuál es la diferencia |
| Lista normal, filtro «Homologados», búsqueda, orden, copiar a Excel y agrupar | Un sustituido solo sale con su filtro, con su destino y todo su historial |
| Dos precios que solo se distinguen en decimales que no se ven | Se enseñan completos |
| La misma clave en otra naturaleza | Nunca se juntan ni se homologan |
| Clave repetida de M1.1: homologar el primero en el segundo y al revés; después pegar, copiar y buscar esa clave | El aviso se quita y la clave lleva al que se queda. Al pegar «001», el renglón entra al que se queda, porque también es su propia clave (dictamen 1) |
| Tres «001» de M1.1: uno homologado en otro recurso, y uno o dos todavía activos; pegar «001» | Si quedan varios destinos posibles, el renglón no entra, se dice cuáles son y ninguno cambia |
| Pegar desde Excel la clave de un sustituido que no es la del vigente, sola y entre renglones buenos; con el vigente activo, inactivo o con otra clave; con la clave ambigua | Ese renglón se rechaza y dice cuál es el vigente, o cuáles si hay duda. Ni el sustituido ni el vigente cambian. Los demás renglones entran |
| Tres recursos con la misma clave de M1.1: uno homologado en otro de los tres, o en uno de otra clave; dos homologados en destinos distintos | Si todos llevan al mismo, es ese. Si no, es ambigua: se dice cuáles son y no se elige |
| Cambiar la clave del que se queda, desactivarlo, revertir, deshacer, y cambiar después la clave del que fue sustituido | La clave lleva al mismo recurso con su clave de hoy, y se dice si está inactivo. Al revertir deja de llevar. El registro conserva la clave original |
| Obras de M1.1 con fecha, sin fecha y con la fecha del mismo día en que se abren; que pasaron por M1.2.1 o M1.2.2; abiertas cerca de la medianoche o en otra zona horaria; con el costo cambiado y la misma fecha | Cada fecha queda en su renglón de la tabla de la precisión 2. Ninguna sin comprobar cuenta como reciente, y ninguna cambia |
| Precios que llegan de una biblioteca, con liga y sin ella, y de otra obra: al copiar el recurso y al tomar solo su precio; con fecha de hoy, vieja y futura; contra uno capturado aquí; todos importados | Ninguno importado cuenta como reciente. Se propone el capturado aquí. Si todos son importados, no se propone ninguno |
| Un recurso importado al que después se le captura aquí un precio con otra fecha | Ese precio sí cuenta |
| Un precio pegado desde una lista copiada en otra obra, o que perdió la nota que decía de dónde llegó | Se enseña su fecha y se elige a mano o se acepta la propuesta. En ningún lado dice que está comprobada ni de dónde vino |
| A en B y después B en C, C en B o C en A; también con un comando armado a mano | B en C se bloquea y dice qué revertir. C en B sí se puede. C en A no, porque A ya está homologado |
| Revertir A en B, y después homologar A y B en C; deshacer y rehacer todo, guardando en medio | Se puede. Los dos registros se conservan y nunca queda una cadena |
| Un archivo que ya trae una cadena, porque se cambió con otro programa | Se detecta al abrir y se rechaza con el motivo |
| Homologar, guardar, deshacer, rehacer, revertir, cerrar y abrir en cualquier orden, con cambios de precio, clave y estado en medio | Regresa cada quien a su estado. No se pierde ni se repite un registro. Deshacer una reversión ya guardada sí agrega uno, porque es una homologación nueva |
| El recurso cambia o se elimina con la vista previa abierta | Se detiene y se revisa otra vez. No se aplica lo que ya no es |
| Otra sesión guardó la misma obra o biblioteca | No se escribe nada y se dice qué cambió |
| Otro archivo ocupa el lugar de la biblioteca o de la obra abierta | Se comprueba su identidad antes de escribir. No se toca el que está ahí |
| Corte de luz o disco lleno al guardar | Quedan los datos del último guardado completo |
| Eliminar al que se queda o a un sustituido, antes y después de revertir; también con otro programa | Se desactiva o se rechaza. Nunca se borra su historia |
| Sustituido con cotizaciones vigentes, adjuntos o liga a la biblioteca | Conserva todo, y no se puede aplicar su cotización mientras esté sustituido |
| Biblioteca donde X se homologó en Y; comparar, enviar y copiar desde la obra | El precio de X no pasa. Se dice que lo sustituye Y |
| Depurar con inactivos, cotizados, con historial, con usos inventados y dentro de una biblioteca; «Marcar todos»; marcar, cancelar y volver a abrir; aceptar sin marcar nada | Empieza vacía cada vez que se abre, también con usos inventados. Marcar todos toma solo lo que no tiene nada relacionado. Sin nada marcado no se ejecuta. En la biblioteca no se ofrece |
| Desde Depurar, eliminar o desactivar uno con historial de más de un precio, cotización, documentos o una homologación ya revertida | No se elimina. Sale en la lista aparte, con su motivo y sin marcar. Sí se puede desactivar, y conserva todo |
| Depurar y deshacer, antes y después de guardar; y deshacer cuando otro recurso ya tomó esa clave | El recurso regresa con su misma identidad. En el último caso se rechaza con el motivo |
| Ajustar el parecido a 70, 80 y 100 %; intentar 69 y 101; cerrar la ventana y volver a abrirla | Los grupos cambian con el valor. Fuera de 70 a 100 no se admite. Siempre abre en 80 y el archivo no cambia |
| Vista previa con y sin usos inventados | Enseña el costo final de cada recurso y el efecto en el costo directo de lo que se mueve. Sin usos, no hay efecto |
| Cancelar en cualquier paso | No cambia nada y Ctrl+Z no gana ni pierde pasos. Lo comprueba también el segundo cálculo |
| Cancelar la búsqueda de duplicados al principio, a la mitad y casi al final, con 50 000 recursos | No se enseña ningún grupo y el catálogo y el archivo quedan idénticos |

## 9. Orden de trabajo

No se pasa a un paso si el anterior tiene fallas graves abiertas. Al terminar cada paso te aviso.

| Paso | Qué se construye | Se da por bueno cuando |
|---|---|---|
| Antes de empezar | En `BITACORA.md`: las siete decisiones, los tres dictámenes, lo decidido a las 22:11, los once detalles con sus cinco precisiones, las decisiones A a F, los seis dictámenes de las 12:27 y las tres decisiones finales con la autorización. La entrega, en `ROADMAP_M1.md`. `DISEÑO_M1.2.md` ya está al día (sección 12) | Los documentos dicen lo mismo |
| 1. Casos, reglas y segundo cálculo | Homologar y revertir, sin pantallas, con sus candados, sin cadenas y con usos inventados | Los dos cálculos coinciden y se detectan los errores puestos a propósito |
| 2. Claves, listas y biblioteca | Los huecos de la sección 5 | Pasan los casos de claves repetidas, pegado, copia y comparación |
| 3. Duplicados posibles | Los cinco criterios, el aislamiento y la pared que descartan, y la ventana con las diferencias resaltadas. Es una pestaña más del programa, para poder seguir trabajando mientras busca | Encuentra los 40 sembrados y ninguno de otra naturaleza o unidad. Se mide con 50 000 recursos en la CI de Linux y Windows, y **se detiene hasta que Antonio decida los límites** (precisión 5) |
| 4. Homologar claves | La ventana en dos pasos de OPUS, la vista previa, revertir y reemplazar al eliminar | Pasan todos los casos de precio, unidad y deshacer |
| **5. Primera revisión independiente** | Otra sesión intenta romper los pasos 1 a 4. Se corrige junto | Sin fallas graves |
| 6. Matrices donde se usa y Depurar | El panel con sus columnas y navegación, y la depuración | Cumplen con usos inventados y sin ellos |
| 7. Cierre técnico | Pantallas de 1366 × 768 y 960 × 600, medición de tiempos sobre el commit final con los límites decididos, documentos y prueba de uso con teclado | Linux y Windows pasan sobre el mismo commit |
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
| Desde Depurar, lo que tiene información relacionada solo se puede desactivar, en una lista aparte con su motivo y sin nada marcado | Diseño, RN‑47, y decisión 5 |
| Depurar se deshace antes y después de guardar | Diseño, §9.2 |
| La vista previa enseña el costo final y el efecto en el costo directo, con usos inventados | Diseño, RN‑52 |
| «Dónde se usa» enseña los usos inventados con todas sus columnas, y el mensaje correcto cuando no hay | Diseño, §10 y §6.8 |
| Deshacer una reversión ya guardada crea una homologación nueva, con su registro | Diseño, RN‑54 |
| Un inactivo no puede ser el que se queda | Diseño, §10 |
| Los nueve casos de la tabla de la decisión 1 dan lo que ahí dice, con el valor inicial de 80 %. Solo aislamiento y pared descartan, y toda otra diferencia se ve resaltada | Decisión 1 |
| El parecido se ajusta entre 70 y 100 % en la ventana, siempre abre en 80 % y no se guarda en ningún archivo | Decisión 1 |
| Ningún recurso al que le falte una parte del precio se sustituye sin su propia aceptación | Decisión 2 |
| Un sustituido solo se ve con su filtro, con su destino y su historial completo | Decisión 3 |
| Homologar en la biblioteca no cambia ningún dato de una obra ya copiada | Decisión 4 |
| Depurar empieza vacía cada vez, no se ejecuta sin selección y nunca elimina algo que no se marcó | Decisión 5 |
| Ningún camino deja una cadena: ventana, comando, deshacer, rehacer ni archivo | Decisión 6 |
| Ningún precio, moneda, fecha, unidad ni costo final cambia al homologar, revertir o cancelar, comprobado con el segundo cálculo independiente. Encuentra todos los errores puestos a propósito | Agregado, [P, en concepto], precisión 4 |
| Se reconoce el aislamiento completo y más específico, en sus escrituras autorizadas, nunca un pedazo. Con varios, solo descarta si no comparten ninguno | Agregado, [P, en concepto], precisión 1 y decisiones B y C |
| Ninguna fecha que no se pueda comprobar cuenta como reciente, tampoco las que llegan de bibliotecas u otras obras | Agregado, [P, en concepto], precisión 2 y decisión F |
| La clave de un sustituido lleva a un solo recurso o se declara ambigua, y al revertir deja de llevar | Agregado, [P, en concepto], precisión 3 |
| Pegar la clave de un sustituido se rechaza, dice cuál es el vigente y no modifica ningún recurso. Solo entra si también es la clave del vigente y no hay duda de cuál es | Decisión A y dictamen 1 |
| THWN 2 y XHHW 2 se resaltan y nunca descartan. 2/0 se reconoce como calibre completo | Dictamen 2 y decisión final 2 |
| Un precio sin procedencia enseña su fecha y nunca se presenta como comprobado | Decisión final 1 |
| Antes de que haya límites, la medición corre y termina en la CI de Linux y Windows, con tiempos y condiciones registrados, y no falla por tardar | Dictamen 4 |
| Con 50 000 recursos, cancelar la búsqueda de duplicados no deja grupos parciales ni cambios | Agregado, [P, en concepto], precisión 5 |
| La búsqueda cumple en la CI de Linux y Windows, con el ejecutable optimizado, los límites que decidió Antonio: 10 segundos la búsqueda, 0.3 la pausa y 0.5 cancelar | Decisiones D y E |
| Se entregan todos los tiempos, con su equipo y condiciones, y aparte los de la computadora de Antonio como referencia | Decisiones D y E |
| Las pruebas que ya existen se conservan y el presupuesto de aceptación sigue cuadrando al centavo | Diseño, §15 |

### Qué pruebas tú

Con el .exe de la rama y una copia de una obra tuya:

1. Abre Duplicados posibles y dime si lo que propone, y las diferencias que resalta, tienen sentido con tus materiales. Baja y sube el parecido, cierra y vuelve a abrir: debe regresar a 80 %.
2. Homologa dos por Homologar claves, como en OPUS. Revisa que la lista solo enseñe el que se queda.
3. Intenta unir dos con distinta unidad.
4. Une uno con dólares en otro que solo tiene pesos.
5. Con el filtro «Homologados», revisa el destino y el historial de uno.
6. Intenta homologar en otro al que se quedó. Debe pedirte revertir primero.
7. Guarda, cierra, abre y revierte.
8. Pega desde Excel un renglón con la clave de un sustituido, distinta de la del vigente. Debe rechazarlo y decirte cuál es el vigente.
9. Abre Depurar, usa «Marcar todos» y cancela. En la lista aparte, revisa los motivos y desactiva uno. Después elimina uno que no uses y deshazlo.
10. Mide la búsqueda de duplicados en tu computadora. Te diré cómo al entregar. Solo se anota.

## 11. Riesgos que quedan

| Riesgo | Cómo se cuida |
|---|---|
| Unir dos recursos que no son el mismo | Nada se une solo, la vista previa enseña las diferencias y se puede revertir después de guardar |
| Quedarse con el precio viejo o en $0.00 | Se avisa. El efecto en el presupuesto llega con M1.3, cuando los conceptos usen recursos |
| Unir dos medidas distintas, como calibre 10 y 12, porque se proponen juntas | Nada viene marcado. La medida distinta se ve resaltada en la lista y en la vista previa, y se puede revertir |
| Un repetido verdadero que no se propone, porque su descripción está escrita de otra forma | Se encuentra con el filtro de Homologar claves y se une a mano |
| Cambiar de destino pide más pasos | Es el costo de no tener cadenas. El mensaje dice qué revertir |
| No poder reutilizar la clave de un sustituido | Es a propósito, para poder revertir. El mensaje dice quién la tiene |
| Que no se proponga cuál se queda cuando los precios llegaron de una biblioteca u otra obra | Es a propósito (decisión F). La ventana enseña las fechas, dice cuáles están sin comprobar y tú eliges |
| Que cuente como reciente un precio que llegó de fuera sin que el archivo lo diga | Límite aceptado (decisión final 1). La ventana siempre enseña la fecha, no la presenta como comprobada y tú eliges |
| Que la búsqueda resulte lenta en el programa completo | Se mide al final del paso 3, antes de seguir, y Antonio decide los límites |
| Que M1.3 necesite algo más para mover usos | La sección 7 se prueba desde ahora. El lugar para guardarlos ya existe en el archivo |
| Lo que salga de tus 11 pasos pendientes de M1.2.6 en Windows | Se corrige primero, porque esta entrega se apoya en la biblioteca |

## 12. Qué líneas del diseño se actualizaron

Lo que este plan cambia de una línea del diseño ya está en él, por indicación de Antonio. Lo que solo agrega, como las decisiones 2, 3 y 4, el ajuste del 80 %, la lista aparte de Depurar, los once detalles con sus precisiones, las decisiones A a F, los seis dictámenes de las 12:27 y las tres decisiones finales, está nada más en este plan.

**Revisión 2.23:**

| Línea | Qué dice ahora | Por qué |
|---|---|---|
| RN‑47 | La selección empieza vacía siempre, no se recuerda y no se ejecuta sin nada marcado | Decisión 5 |
| §6.7, criterio 4 | Aislamiento y pared distintos descartan; las demás diferencias se resaltan | Decisión 1 |
| §6.7 | RN‑51 y §8.6 se complementan para que no haya cadenas | Decisión 6 |
| §9, §10, §11.2 y §12 | El comando de Depurar, la aceptación y los casos de prueba dicen lo mismo | Decisiones 1, 5 y 6 |

**Revisión 2.24:**

| Línea | Qué dice ahora | Marca |
|---|---|---|
| §6.7, criterio 4 | Las palabras de enlace no cuentan para el 80 % | [P], decisión 1 |
| §6.7, criterios 1 y 5 | Con otra unidad salen aparte, con el motivo. Que no se puedan homologar ya era RN‑51 | [P], sección 3 |
| RN‑47 | Depurar también se abre desde Validación | [D] pág. 40 el icono en Auditoría; [R] que corresponda a Validación |
| RN‑47 | Depurar no se ofrece en una biblioteca | [P], decisión 5 |
| §3.10 y §6.8 | «Dónde se usa» lleva las columnas C (compuesto) y Tipo | [D] pág. 120. Tipo, solo en la figura |

**No cambian** RN‑37, RN‑44, RN‑45, RN‑51 a RN‑55 ni §8.6. La decisión 6 aplica RN‑51 y §8.6 tal como están. El registro en la bitácora se hace antes de construir.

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
