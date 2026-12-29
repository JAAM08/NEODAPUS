# M1.2.8: documentos adjuntos y campos personalizados del catálogo

> **Estado: construido en la rama, en revisión.** Los pasos 1 a 7 están terminados y el 8 en curso; falta la revisión final independiente. Los resultados están en `ENTREGA_M1.2.8.md`. **Historia:** autorizado y en construcción. El 28/12/2026, a las 09:38, hora de México, Antonio contestó «Las 30 y construir». Con eso aprobó las 30 decisiones como estaban recomendadas (la 1 en su opción b), con 18B en la b y 21F en la a, y autorizó construir M1.2.8 **solo en la rama `revision/m1.2.8`** (D‑177). **Pasar a `main` no está autorizado:** se pregunta aparte. El trabajo sigue la sección 9 y se detiene al terminar el paso 3, para que él fije los límites con las mediciones. Esta es la quinta versión del plan; se construye sobre `main` en `153e09b`, con M1.2.7 cerrada. Las reglas RN, DP y § están en `DISEÑO_M1.2.md` y las D en `BITACORA.md`; «sección» sin más es de este plan. Qué cambió y por qué está en `TRAZABILIDAD_M1.2.8.md`.

Al terminar esta entrega vas a poder guardar dentro de la obra la ficha técnica de un cable, la foto de un equipo o la cotización de un proveedor, y agregar a tus catálogos los datos que te falten, como calibre, norma o costo por kilo.

**En M1.2.8 no cambia ningún importe.** Los documentos y los campos no entran en ningún precio, costo final ni total de la hoja.

La referencia funcional es el manual original de OPUS, Módulo 1. Las páginas son las impresas (en el PDF, súmale 2). «Folleto» es Novedades OPUS 27. **No tengo OPUS funcionando:** lo que digo de él sale de esos dos documentos y no de probarlo. La sección 13 dice qué demuestra cada página y qué no.

Cada punto lleva una marca:

- **[D]** Documentado en OPUS, con su página.
- **[R]** Se deduce de algo que el manual documenta, y se dice de qué (diseño, §0.4). Es una deducción, no una prueba.
- **[P] aprobado** Regla propia de NEODAPUS que ya aprobaste en el diseño o en la bitácora. No se vuelve a preguntar.
- **[P] aprobado** con un número de decisión o detalle: regla propia que aprobaste el 28/12/2026 (D‑177). Todas están en la sección 1.
- **[P] elegido por encargo** Lo elegí porque me pediste tomar la mejor opción según OPUS, y después lo dejaste como vigente. Solo son 18B y 21F.

## 1. Todas tus decisiones

**Autorizadas las 30 el 28/12/2026, como están recomendadas (D‑177).** Lo que sigue conserva cómo se presentaron: la regla que ya había, lo que cada una cambia o agrega y las opciones descartadas.

Son 30, en una sola lista. Todas tienen su comportamiento, sus límites y sus casos escritos. **No son 30 reglas nuevas.** Todas parten de algo que ya aprobaste, y esa parte sigue igual. Lo que autorizaste es lo que cada una cambia o agrega, y está en la tabla de abajo.

Las primeras nueve cambian lo que vas a ver o cómo quedan tus archivos, y cada una trae su recomendación. De la 10 a la 30 son detalles.

### Qué había y qué se autorizó

- **Modifica:** cambia lo que dice una regla aprobada.
- **Amplía:** la regla aprobada sigue igual, y se le agrega un caso, un límite o una precisión.
- **Nueva:** una función que hoy no existe en ninguna regla.

La autorización es de la columna «Lo que se propone».

| # | Asunto | Regla base, ya aprobada | Lo que se propone | Qué es | Autorización |
|---|---|---|---|---|---|
| 1 | Datos de cada campo | RN‑64 y RN‑65: alcance, cinco tipos, nombre, decimales y fórmula | 1b: descripción, comentario, longitud y formato. Obra 9 y biblioteca 4 | **Modifica** el contrato de campos | Autorizada, D‑177 |
| 2 | Mismo nombre en «Todos» y en un catálogo | RN‑66: único en su alcance y distinto de los datos fijos | Único también entre «Todos» y cada naturaleza | **Amplía** la unicidad | Autorizada, D‑177 |
| 3 | Falta un dato en un calculado | RN‑65: el calculado usa datos y campos numéricos. RN‑24 y D‑031 siguen en costos y en la hoja | Sin el dato no hay resultado, y se dice cuál falta | **Amplía:** la base no lo dice | Autorizada, D‑177 |
| 4 | Documentos al copiar | RN‑56 y RN‑68: el documento tiene un solo dueño; la copia lleva los valores de los campos | Llevar los documentos solo si se marca la casilla | **Nueva** | Autorizada, D‑177 |
| 5 | Tipos de archivo | DP‑7 y RN‑59: lista cerrada, tipo comprobado por dentro, textos en UTF‑8 | HEIC, y textos en Windows‑1252 | **Amplía** formatos y codificaciones | Autorizada, D‑177 |
| 6 | Respaldo .zip de bibliotecas | §9.5, RN‑63, D‑044 y D‑046: el respaldo es estricto y también será para bibliotecas | Hacerlo en M1.2.8 y reconocer la biblioteca por su identidad | **Amplía:** fija la etapa y el detalle | Autorizada, D‑177 |
| 7 | «Guardar una copia…» | RN‑60: el documento se abre desde una copia temporal comprobada | Sacar una copia a una carpeta, sin reemplazar sin preguntar | **Nueva** | Autorizada, D‑177 |
| 8 | Cómo se abre en Windows | RN‑60: lo abre la aplicación del sistema, sin línea de comandos | 8a, la biblioteca «open». 8b, la marca de archivo de internet | 8a **amplía;** 8b es **nueva** | Autorizada, D‑177 |
| 9 | «THWN / 2» | §6.7, D‑171 y D‑172: «THWN/2» ya se resalta y no descarta | Lo mismo con espacios, y con XHHW. Ninguna otra escritura | **Amplía** a seis escrituras | Autorizada, D‑177 |
| 10 | Nombres dentro de las fórmulas | RN‑65 y D‑031: qué datos lee la fórmula y cómo se escribe | Reservados, caracteres, referencias inexistentes y ambiguas | **Amplía** | Autorizada, D‑177 |
| 11 | Cambiar o eliminar un campo | RN‑67 y RN‑71: eliminar confirma, dice cuántos recursos y se deshace | Renombrar por referencia; bloquear eliminar y cambiar tipo | **Amplía** | Autorizada, D‑177 |
| 12 | Homologados e inactivos | §4.5, RN‑49, RN‑53 y RN‑54: qué se edita en cada estado | Que campos y documentos sigan esa regla | **Amplía** | Autorizada, D‑177 |
| 13 | Archivo vacío y nombres | RN‑56 y RN‑58: límites y nombres prohibidos | Rechazar 0 bytes, invisibles, y reservados con extensión | **Amplía** | Autorizada, D‑177 |
| 14 | El mismo documento dos veces | Ninguna que se modifique. RN‑57 (integridad) no cambia | Avisar de un repetido y confirmarlo byte por byte | **Nueva,** separada de la integridad | Autorizada, D‑177 |
| 15 | Cambios hechos al abrir | RN‑60: la copia es temporal y de solo lectura | Decirlo en la ventana y no recoger cambios | **Amplía** | Autorizada, D‑177 |
| 16 | Documento quitado | RN‑62: quitar es explícito, se confirma y se deshace | Decir qué puede quedar dentro del archivo; no prometer borrado seguro | **Amplía** | Autorizada, D‑177 |
| 17 | Documento de una cotización aplicada | RN‑41, RN‑42 y RN‑62: la cotización aplicada no se elimina; quitar un documento se confirma | La confirmación enseña los precios aplicados | **Amplía** | Autorizada, D‑177 |
| 18 | Documento alterado o dañado | RN‑57 y §8.4.7: huella distinta, no se abre el documento; sin contenido, no se abre la obra | Distinguir el error de lectura y dejar que el respaldo lleve un alterado, nombrándolo. Otro tamaño: 18B | **Amplía** | Por autorizar. **18B: vigente la b** (D‑175 y D‑176) |
| 19 | «Guardar como» sin poder leer | RN‑72, RN‑73 y D‑052: todo o nada | Decir qué documento falló y no sustituir el destino | **Amplía** | Autorizada, D‑177 |
| 20 | Qué columnas se ven | RN‑64 y D‑118: alcance de los campos y columnas configurables | Qué campos salen en cada lista, y filtro de con y sin documentos | **Amplía** | Autorizada, D‑177 |
| 21 | Pegar desde Excel | RN‑07 a RN‑07e y D‑121: el pegado de recursos, sus costos y sus fechas. No cambia | Pegar también en campos, con sus reglas y sus fechas ambiguas | **Amplía** el pegado a los campos | Por autorizar. **21F: vigente la a** (D‑175 y D‑176) |
| 22 | Campos entre archivos | RN‑68: pasan al campo del mismo nombre y tipo; si falta, se ofrece importarlo | Formato, moneda, longitud, acentos y destino elegido; desde otra obra y hacia la biblioteca | **Amplía** criterios y fuentes | Autorizada, D‑177 |
| 23 | Comparar con la biblioteca | §6.9 y D‑153: la comparación que ya existe | Enseñar diferencias de campos y qué documentos hay en cada lado | **Amplía** | Autorizada, D‑177 |
| 24 | Homologar | RN‑52 a RN‑54: vista previa; el sustituido conserva todo y se puede revertir | Nombrar los campos y documentos que quedan fuera | **Amplía** | Autorizada, D‑177 |
| 25 | Dónde se definen los campos | RN‑64: distintos de los de la hoja, para todos o para una naturaleza | El lugar en pantalla y la columna Alcance | **Amplía** | Autorizada, D‑177 |
| 26 | Resultado de un calculado | RN‑65 y D‑031: fórmula sobre datos numéricos | Declarar que el resultado siempre es número y listar lo que falta frente a OPUS | **Amplía:** precisa el límite | Autorizada, D‑177 |
| 27 | Qué se captura en un campo | RN‑65: los tipos. D‑020 y D‑036: lectura estricta de números | Texto de 256 a 2 000 sin recortar; un valor antiguo más largo se conserva; vacío distinto de 0, No y $0.00 | **Amplía;** va con la 1b | Autorizada, D‑177 |
| 28 | Descripción de cada documento | §8.3: el dato ya existe en el archivo | Límite de 256 en un renglón y cómo se edita | **Amplía** | Autorizada, D‑177 |
| 29 | Tareas largas | RN‑72, RN‑73 y D‑046: todo o nada | Avance, Cancelar y un solo momento de cambio | **Amplía** | Autorizada, D‑177 |
| 30 | Campo mal formado | D‑021 y D‑036: un número o una fecha ilegible impide abrir. No cambia | Que una **definición** mal formada no impida abrir y salga como «Error». Un valor largo no lo es (27) | **Amplía** | Autorizada, D‑177 |

**Cinco se relacionan de cerca con una regla aprobada, y no de la misma manera:**

| Decisión | Clasificación |
|---|---|
| 1b | **Modifica** el contrato de RN‑65 |
| 2 | **Amplía** RN‑66 |
| 5 | **Amplía** RN‑59 |
| 14 | **Función nueva** para detectar repetidos. **No modifica RN‑57:** usa la misma huella SHA‑256, pero para otra cosa |
| 22 | **Amplía** RN‑68 |

**Cuatro operaciones que se parecen y no son lo mismo:**

| Operación | Qué contesta | Regla o decisión |
|---|---|---|
| Integridad de un documento | ¿Este documento sigue siendo el que se guardó? Compara su contenido con su propia huella | RN‑57, aprobada. No cambia |
| Detección de contenido repetido | ¿Ya hay otro documento igual en el mismo dueño? Compara dos documentos: la huella avisa y los bytes confirman | Decisión 14, nueva |
| Correspondencia de definiciones entre archivos | ¿Qué campo de allá es este de aquí? Compara nombre, tipo, formato y moneda. No mueve nada | Decisión 22, sección 4.6 |
| Transferencia de valores entre archivos | Lleva el valor cuando el campo ya corresponde y el valor cabe. No crea ni cambia campos | RN‑68 y decisión 22, sección 4.6 |

### Las nueve primeras

| # | Asunto | Lo que recomiendo |
|---|---|---|
| 1 | Datos de cada campo | Agregar Descripción, Comentario, Longitud y Formato (1b) |
| 2 | Mismo nombre en «Todos» y en un catálogo | No permitirlo |
| 3 | Un campo calculado al que le falta un dato | No dar resultado y decir qué falta |
| 4 | Documentos al copiar un recurso a otro archivo | No llevarlos, salvo que marques la casilla |
| 5 | Tipos de archivo | Agregar la foto HEIC del iPhone y los textos en Windows‑1252, como los que guarda Excel en español |
| 6 | Respaldo .zip de bibliotecas | Incluirlo en esta entrega |
| 7 | «Guardar una copia…» de un documento | Agregarlo |
| 8 | Cómo se abre un documento en Windows | Usar la biblioteca de código «open» y, además, marcar la copia como archivo de internet |
| 9 | «THWN / 2» con espacios | Tratarla como ambigua, igual que «THWN 2» |

**1. Datos de cada campo.** Al crear un campo personalizado, OPUS pide nombre, descripción, comentario, tipo de dato, longitud y tipo de formato [D, pág. 38]. La fórmula es de los campos calculados [D, pág. 35]. El diseño solo dejó nombre, tipo, decimales y fórmula, y no dijo por qué (RN‑65).

- **a) Agregar solo Descripción y Comentario.** Deja fuera dos propiedades documentadas. Agregarlas después costaría otro cambio de formato.
- **b) También Longitud y Formato. Es lo que recomiendo, y el dictamen coincide.** Las reglas están en las secciones 4.2 a 4.4. Un campo de dinero dice siempre de qué moneda es y nunca forma un precio.
- **c) Dejarlo como está en el diseño.** No cambia el formato de los archivos, pero faltan las cuatro.

La a y la b cuestan el mismo cambio de formato: la obra pasa del 8 al 9 y la biblioteca del 3 al 4. Un archivo guardado con M1.2.8 ya no abre en versiones anteriores (sección 6).

**2. Mismo nombre en «Todos» y en un catálogo.** Un campo puede ser para todos los recursos o para una naturaleza (RN‑64). El diseño pide nombre único «en su alcance» (RN‑66). Lo probé: hoy entran un «Calibre» para Todos y otro «calibre» para Materiales. Un material tendría los dos y una fórmula con `[Calibre]` no sabría cuál usar.

- **a) No permitirlo. Es lo que recomiendo.** Dos catálogos distintos sí pueden repetir nombre, como «Color» en Materiales y en Equipo.
- **b) Permitirlo** y que gane el del catálogo. Es fácil leer el que no es.

**3. Falta un dato en un campo calculado.** Ejemplo: costo por kilo, en un recurso sin peso. Ni el manual ni el diseño dicen qué pasa.

- **a) No da resultado y dice «falta Peso». Es lo que recomiendo.** Es la regla de los índices en las fórmulas de costo (RN‑24).
- **b) Cuenta como 0,** como en los campos de la hoja (D‑031). Daría resultados que parecen buenos y no lo son.

La hoja no cambia con ninguna de las dos.

**4. Documentos al copiar a otro archivo.** El diseño dice qué pasa con los campos (RN‑68), pero no con los documentos. Hoy no viajan y la vista previa lo avisa.

- **a) Viajan, con la casilla marcada.** Era mi propuesta anterior. Se descarta: podrías mandar sin querer una cotización o un documento privado.
- **b) No viajan, salvo que marques «Traer sus documentos». Es lo que recomiendo, por el dictamen.** La casilla empieza siempre sin marcar y no recuerda lo que elegiste la vez anterior. Antes de copiar se ve cuántos documentos son y cuánto pesan en total, la marques o no.
- **c) No viajan nunca.** La ficha técnica que guardes en la biblioteca no llegaría a tus obras.

Con la b, vale en los dos sentidos entre obra y biblioteca, y desde otra obra. Solo viajan los documentos del recurso, nunca los de su proveedor ni los de sus cotizaciones. Si solo actualizas el precio de uno que ya existe, no se lleva ninguno.

**5. Tipos de archivo.** OPUS habla de documentos «en diferentes formatos» y de «cualquier documento» que se requiera anexar [D, pág. 121]. NEODAPUS usa una lista cerrada, por seguridad (DP‑7 y RN‑59): PDF, PNG, JPG, GIF, WEBP, TIFF, BMP, DOCX, XLSX, PPTX, ODT, ODS, TXT, CSV, DXF y DWG. Le faltan dos casos comunes:

- **5a) HEIC,** como guarda sus fotos el iPhone si no se cambió su ajuste.
- **5b) Textos que no son UTF‑8.** «CSV (delimitado por comas)» de Excel en Windows usa otra codificación, y los DXF antiguos de AutoCAD también. Con la regla actual se rechazan si traen acentos.

Recomiendo agregar los dos. Un CSV y un DXF son texto y **no traen una firma que diga su codificación**, como sí la traen un PDF o un HEIC. Por eso la 5b tiene un contrato propio, en la sección 3.4: se admiten **solo UTF‑8 y Windows‑1252**, NEODAPUS dice qué pudo comprobar y qué no, y el documento se guarda con sus bytes originales. No se convierte la foto ni el texto.

No se agrega ningún otro tipo de archivo. Siguen fuera XLS y DOC, porque pueden llevar macros, y ZIP, XML, video y programas. Para un XLS, se guarda como XLSX o PDF.

**6. Respaldo .zip de bibliotecas.** El diseño lo prevé (§9.5) pero no dice en qué entrega. Hoy el .zip solo acepta obras. Recomiendo hacerlo aquí, porque desde esta entrega tus fichas técnicas van a vivir en la biblioteca. La otra opción es M1.2.9; mientras, se respalda copiando el archivo.

Al restaurar, una biblioteca se reconoce por su identidad interna, no por su nombre. Nunca se escribe encima de un archivo ni se juntan dos por llamarse igual: si el nombre existe, se agrega «(2)», como en las obras. Si ya tienes registrada otra con la misma identidad, tú decides cuál usar (diseño, §4.2).

**7. «Guardar una copia…».** Para sacar un documento a una carpeta y mandarlo por correo. OPUS solo tiene Abrir y Eliminar [D, figura de la pág. 121]. Sin esto, habría que abrirlo y guardarlo desde su programa. Recomiendo agregarlo. No reemplaza un archivo sin preguntarte, no deja copias a medias y no toca el documento de la obra. El contrato completo está en la sección 3.7.

**8. Abrir en Windows.** Rust no trae cómo abrir un archivo con su programa sin pasar por la línea de comandos, que el diseño prohíbe (RN‑60).

- **8a) La biblioteca de código «open»** usa la función propia de Windows para eso. Es gratuita y trae otras tres piezas chicas. La comparé con «opener», que hace lo mismo y trae más de veinte. Se suma a `sha2`, que ya aprobaste (DP‑17).
- **8b) Marcar además la copia como «archivo de internet».** Con esa marca, Word y Excel suelen abrirla en vista protegida. Cuesta un clic más si quieres imprimir o editar.

**La marca es un complemento, no una garantía:**

- **Que se conserve depende del disco y de la carpeta.** Windows la guarda en un dato aparte del archivo, un «flujo alternativo». Según Microsoft, NTFS y UDF admiten esos flujos, y exFAT y FAT32 no.
- **Se puede perder al copiar** a un disco, una carpeta de red o un servicio en la nube que no los conserve.
- **Cada programa decide si le hace caso.** Un visor de PDF, de fotos o de planos puede ignorarla. Office tampoco la aplica en sus ubicaciones de confianza. Ninguna marca garantiza que un programa use la vista protegida.
- **No revisa virus** y no sustituye a un antivirus.

Las protecciones propias siguen siendo la lista cerrada de tipos, la revisión por dentro, la copia de solo lectura y que NEODAPUS nunca ejecuta el documento (RN‑59 y RN‑60). Tampoco ellas prometen que un documento sea seguro. Si la marca no se puede poner, el documento se abre igual y no se dice que está protegido.

Si Windows no tiene con qué abrir ese tipo de archivo, se dice con claridad y se ofrece «Guardar una copia…» (decisión 7). El contrato completo está en la sección 3.7.

Recomiendo las dos. Se pueden aprobar por separado.

**9. «THWN / 2» con espacios.** Es el pendiente D‑5 de M1.2.7 (D‑172). Hoy se lee como THWN y descarta a THWN‑2, así que un repetido puede no salir. Recomiendo tratarla como «THWN 2»: se resalta y no descarta. Vale igual para «THWN/ 2», «THWN /2» y las mismas con XHHW. No se agrega ninguna otra escritura. No cambian «THWN / 2/0», que trae un calibre completo, ni «THHN / THWN‑2», que son dos aislamientos.

### Los veintiún detalles

| # | Asunto | Propuesta |
|---|---|---|
| 10 | Nombres dentro de las fórmulas | `costo_mn`, `costo_me`, `costo_base`, `costo_final`, `peso`, `indice1` a `indice6` y `[tu campo]`. Lo que va sin corchetes siempre es del sistema y lo que va entre corchetes siempre es un campo tuyo. Reservados, caracteres, colisiones, y referencias inexistentes o ambiguas: sección 4.5.1 |
| 11 | Cambiar o eliminar un campo | Renombrarlo corrige las fórmulas que lo usan, referencia por referencia y no con buscar y reemplazar. No se elimina si una fórmula lo usa. No cambia de tipo si ya tiene valores. Cómo se garantiza: sección 4.5.2 |
| 12 | Homologados e inactivos | En un homologado, que es el recurso **sustituido**, documentos y campos solo se consultan: no se cambian los valores de sus campos ni se agrega, quita o describe un documento. El que se queda y los inactivos sí se editan, como su ficha. Al revertir, el sustituido se vuelve a editar (sección 4.9) |
| 13 | Archivo vacío y nombres | Uno de 0 bytes no se agrega. Del nombre se toma solo la última parte, nunca la ruta. Se rechazan los caracteres de control, los que Windows prohíbe, los invisibles y los que invierten el texto para esconder la extensión, y los nombres reservados aunque lleven extensión: «CON.pdf», COM¹, LPT² y parecidos. Mide hasta 180 caracteres, contados como en la sección 4.2, y conserva sus acentos. Cuenta la última extensión, y tiene que coincidir con el contenido: «plano.pdf.exe» se rechaza |
| 14 | El mismo documento dos veces | Función nueva, aparte de la integridad. La huella SHA‑256 sigue sirviendo para saber si un documento cambió (RN‑57). Aquí además **avisa de un posible repetido** dentro del mismo dueño, y entonces se comparan los dos **byte por byte**. Solo si son idénticos se dice cuál ya está y no se agrega otra vez. Con el mismo nombre y otro contenido entran los dos: ninguno reemplaza al otro ni cambia de nombre, se avisa y la lista los distingue por descripción, tamaño y fecha. En dueños distintos el mismo documento sí se puede repetir |
| 15 | Cambios hechos al abrir | Se abre una copia de solo lectura. NEODAPUS no vigila esa copia ni recoge lo que le cambies, aunque le quites el solo lectura. Para conservar un cambio, guárdalo con otro nombre desde su programa y agrégalo como otro documento. El original no se toca. La ventana lo dice (sección 3.7) |
| 16 | Documento quitado | Deja de verse y Ctrl+Z lo regresa mientras no cierres la obra. Al guardar sale de la obra, pero **su contenido puede seguir dentro del archivo** hasta que uses «Guardar como». No se promete un borrado seguro. Los cuatro niveles están en la sección 3.1 |
| 17 | Quitar el documento de una cotización con precios aplicados | Se puede, porque quizá te equivocaste de archivo. Solo se quita el documento: precios, importes, proveedor, renglones e historial quedan idénticos. La confirmación enseña qué precios se aplicaron desde esa cotización (sección 3.5) |
| 18 | Un documento alterado o dañado | Se distinguen cuatro casos, cada uno con su mensaje: **sin contenido, de otro tamaño, alterado e ilegible** (sección 3.2). El mensaje dice qué se encontró y no por qué pasó, porque eso no se puede saber. El de otro tamaño se trata como alterado: es 18B, abajo |
| 19 | «Guardar como» cuando no se puede leer un documento de la obra | El original es el **archivo de la obra o de la biblioteca**, que lleva los documentos adentro, no el PDF que tenías en tu carpeta. Si un contenido que hace falta no se puede leer, se cancela todo, se dice cuál es y el destino queda como estaba (sección 3.6) |
| 20 | Qué columnas se ven | En Todos, solo los campos para todos. En cada catálogo, también los suyos, y nunca los de otra naturaleza. «Documentos adjuntos» se puede filtrar por con y sin documentos |
| 21 | Pegar desde Excel | Los campos se copian hacia Excel y también se capturan pegando, siempre con vista previa y con el destino de cada columna a la vista y editable. Una fecha que se puede leer de dos formas, como 01/02/2026, **la eliges tú** antes de poder pegar. Reglas en la sección 4.7 |
| 22 | Campos entre archivos | RN‑68 habla de copiar de la biblioteca. Vale igual desde otra obra y al enviar a la biblioteca. **Copiar valores nunca crea ni cambia un campo;** para eso está importar la definición, que es otra operación y pide su propia confirmación. El valor pasa solo si el nombre coincide sin duda («Año» y «Ano» no coinciden) o si tú eliges el destino, y si además coinciden tipo, formato y moneda, y cabe. No se recorta nada y se dice uno por uno cuáles no pasan (sección 4.6) |
| 23 | Comparar con la biblioteca | Se enseñan las diferencias de los campos, sin marcar. No sirven para proponer ni para decidir que dos recursos son el mismo: los criterios de duplicados no cambian. De los documentos se enseña cuántos y cuáles tiene cada lado, con nombre, descripción y tamaño. La ventana aclara que no se compara su contenido: **el mismo nombre o la misma cantidad no quiere decir que sean los mismos.** Comparar no cambia ningún recurso ni documento |
| 24 | Homologar | La vista previa enseña qué queda fuera: los documentos y los valores del sustituido, por su nombre. No pasan al que se queda y no se borran: siguen en el sustituido y se consultan ahí. Al revertir, el sustituido vuelve con los mismos, byte por byte |
| 25 | Dónde se definen los campos | En la vista Campos que ya existe, con una parte para la hoja y otra para los catálogos. En una biblioteca solo sale la de catálogos. Cada campo de catálogo dice su alcance: «Todos los recursos» o el nombre de una naturaleza (sección 4.8) |
| 26 | Fórmulas de los campos calculados | El resultado siempre es un número, redondeado como en la hoja. Es un límite de NEODAPUS, no una regla de OPUS: el manual documenta 7 tipos de resultado, 20 operadores y 23 funciones [D, págs. 35 a 38]. Lo que falta está en la sección 4.5.3 |
| 27 | Qué se captura en un campo | Un texto admite 256 caracteres si no lo cambias, y el máximo que se puede poner es 2 000. Nunca se recorta. Un valor antiguo más largo que su límite no es un campo mal formado: se conserva completo, se avisa y se puede leer (sección 4.2). Sin capturar es distinto de No, de 0 y de $0.00: los tres son valores |
| 28 | Descripción de cada documento | Opcional. Su lugar ya existe en el archivo, y el diseño no le pone límite: propongo **256 caracteres** en un solo renglón, contados como en la sección 4.2, sin recortar. Editarla no cambia el documento, su huella, su nombre ni su fecha, y se deshace con Ctrl+Z. La lista enseña nombre, descripción, tamaño y fecha |
| 29 | Tareas largas | Respaldar, restaurar, copiar y guardar con documentos corren sin congelar la ventana, con avance y con Cancelar. Cada una tiene **un solo momento en que el cambio se hace de verdad** (sección 3.3). Antes de él, cancelar no deja nada; después, se termina |
| 30 | Una definición de campo mal formada que viene de otro programa | Una fórmula que no se entiende, un nombre que hoy no se admite, una longitud que no va de 1 a 2 000, o un formato que no corresponde a su tipo o al que le falta la moneda. La obra abre, se avisa en Validación y la definición sale como «Error». Lo original se conserva tal como vino, también al guardar, y se puede ver para saber qué trae. Sus valores capturados se conservan y se leen; no se capturan nuevos hasta corregirla. No se corrige sola. **No entran aquí:** un texto más largo que su límite, que es un valor y no una definición (detalle 27); y lo que hoy impide abrir la obra, que sigue igual: un número, una fecha o un sí/no que no se puede leer (D‑021 y D‑036) y un tipo o un alcance de campo que no existe |

### Alcance, exclusiones y casos de cada decisión

El comportamiento y la regla base están en la primera tabla. Todo es **[P] aprobado**; en «Marca» se dice qué parte se apoya en OPUS. Los casos son los de la sección 8, y ninguno se ha ejecutado.

| # | Asunto | Marca | Alcance | Qué no incluye | Casos | Riesgo o límite |
|---|---|---|---|---|---|---|
| 1 | Datos de cada campo | Propiedades [D], págs. 35 y 38. Sus reglas, [P] | Campos de catálogo, en obras y bibliotecas | Campos de la hoja, conversión de moneda, cambios de costo | CF‑10, CE‑05 y CE‑05a a CE‑05e, CT‑04 y CT‑05, CM‑01 a CM‑06 | El archivo ya no abre en versiones anteriores |
| 2 | Mismo nombre | [P] | «Todos» contra cada naturaleza | Dos naturalezas distintas sí pueden repetir | CF‑03 y CF‑05 | Un archivo anterior puede traer el choque: se avisa |
| 3 | Falta un dato | [P] | Calculados de catálogo | La hoja y las fórmulas de costo | Sección 8.6, «Costo por kilo» | Un campo vacío deja sin resultado al recurso |
| 4 | Documentos al copiar | [P] | Entre obras y bibliotecas, solo los del recurso | Los de su proveedor y sus cotizaciones | CA‑05a, CA‑05b, CA‑09 y sección 8.6 | Mandar un documento privado: la casilla empieza sin marcar |
| 5 | Tipos de archivo | Anexar «cualquier documento»: [D], pág. 121. La lista, [P] | HEIC, y TXT, CSV y DXF en Windows‑1252 | XLS, DOC, ZIP, XML, video y programas | CA‑10 | La codificación no se puede confirmar. Falta probar con tu Excel y tu AutoCAD |
| 6 | Respaldo de bibliotecas | [P] | Respaldar y restaurar bibliotecas en .zip | Juntar o sobrescribir por nombre | Sección 8.6, «Respaldar y restaurar» | El .zip puede llevar lo que quitaste |
| 7 | «Guardar una copia…» | [P]. OPUS solo tiene Abrir y Eliminar, [D], pág. 121 | Sacar un documento a una carpeta | Sacar varios a la vez, o uno alterado | CA‑05c y CA‑08a a CA‑08d | La copia ya no la cuida NEODAPUS |
| 8 | Abrir en Windows | [P] | 8a, aplicación asociada. 8b, marca de internet | Antivirus, y abrir programas o tipos excluidos | CA‑06a y CA‑06b | La marca depende del disco y de cada programa. Falta probarla en Windows |
| 9 | «THWN / 2» | [P] | Seis escrituras | Cualquier otra escritura | Sección 8.6, «THWN / 2» | Ninguno en precios: solo resalta |
| 10 | Nombres en las fórmulas | [P] | Fórmulas de los calculados de catálogo | Funciones nuevas | CF‑01 a CF‑05 y CF‑05a | Un campo antiguo con nombre reservado hay que renombrarlo |
| 11 | Cambiar o eliminar un campo | [P] | Renombrar, eliminar y cambiar tipo en catálogos | Convertir valores. Renombrar campos de la hoja | CF‑06 a CF‑11 | Con valores capturados no hay cambio de tipo |
| 12 | Homologados e inactivos | [P] | Valores de campos y documentos en los estados que ya existen | Estados nuevos | CA‑11 y CA‑11a | Para editar un sustituido hay que revertir |
| 13 | Archivo vacío y nombres | [P] | Todo documento que se agrega o se abre | Tipos nuevos | CA‑02a, CA‑02b y sección 8.6 | Un nombre válido en otro sistema puede rechazarse |
| 14 | Documento repetido | [P] | Dentro del mismo dueño | La integridad (RN‑57) y los repetidos entre dueños | CA‑01, CA‑02 y sección 8.6, «Dos documentos con la misma huella» | El mismo documento puede ocupar lugar dos veces en dueños distintos |
| 15 | Cambios al abrir | [P] | La copia temporal | Vigilar o recoger cambios | CA‑06c | Quien edite la copia sin guardarla aparte pierde ese cambio |
| 16 | Documento quitado | [P] | Los cuatro niveles de la sección 3.1 | Borrado físico seguro | Sección 8.6, «Quitar un documento, guardar» | El contenido puede seguir en el archivo y en un .zip |
| 17 | Documento de una cotización aplicada | [P] | Quitar solo el documento | Cambiar precios, renglones o historial | CA‑07 | La cotización queda sin su respaldo |
| 18 | Alterado o dañado | [P]. OPUS no lo documenta | Los cuatro casos de la sección 3.2, con 18B en b | Reparar, y decir quién lo cambió | CA‑03 a CA‑06 y CA‑05a a CA‑05d | La huella se comprueba al usar el documento, no al abrir la obra |
| 19 | «Guardar como» sin poder leer | [P] | «Guardar como», respaldo y copia con documentos | Guardar sin ese documento | CA‑08, CA‑09 y CM‑06 | Un disco dañado impide sacar la obra completa |
| 20 | Columnas que se ven | [P] | «Todos» y los ocho catálogos | La hoja | CF‑12 | Ninguno en datos: solo cambia lo que se ve |
| 21 | Pegar desde Excel | Pegar: [D], pág. 60. Que alcance a los campos: [R]. Reglas: [P] | Campos de catálogo, y 21F en a para las fechas del recurso | Liga Office, archivos de Excel, crear campos | CE‑01 a CE‑07 y CE‑05a a CE‑05e | Falta probar con Excel abierto |
| 22 | Campos entre archivos | [P] | Los dos sentidos entre obra y biblioteca, y desde otra obra | Crear campos al copiar, recortar, convertir | CT‑01 a CT‑07 | Un nombre parecido pide que elijas |
| 23 | Comparar con la biblioteca | [P] | Enseñar diferencias de campos y la lista de documentos | Comparar el contenido, y usarlo para proponer duplicados | CT‑07a | Dos documentos iguales con otro nombre no se reconocen aquí |
| 24 | Homologar | [P] | Decir qué queda fuera | Pasar campos o documentos al que se queda | CA‑11 y sección 8.6, «Homologar» | Hay que copiar a mano lo que quieras conservar en el destino |
| 25 | Dónde se definen | [P] | La vista Campos y la columna Alcance | Alcances nuevos | CF‑12 | Ninguno en datos |
| 26 | Resultado de un calculado | Lo que tiene OPUS: [D], págs. 35 a 38. El límite, [P] | Resultado siempre numérico | Texto, fecha, sí/no y condiciones | CF‑03, CF‑06 y sección 8.6, «Costo por kilo» | No hay paridad con OPUS |
| 27 | Qué se captura | 256: [D], págs. 35 y 38. Lo demás, [P] | Captura, pegado, importación y copia | Recortar, y vaciar un valor antiguo | CF‑10, CT‑04 y CT‑04a a CT‑04e | Un valor antiguo largo no se puede copiar a un campo donde no cabe |
| 28 | Descripción del documento | [P] | Un renglón de 256 | Cambiar el documento | CA‑12 | Ninguno conocido |
| 29 | Tareas largas | [P] | Respaldar, restaurar, copiar y guardar | Detener la tarea después de su momento de cambio | CA‑08, CM‑06 y sección 8.6, «Cancelar o cortar» | Los tiempos se conocen hasta medir (sección 7) |
| 30 | Definición mal formada | [P] | Fórmula, nombre, longitud y formato | Valores ilegibles y valores largos | CF‑05a | Depende de que alguien la corrija |

### 18B y 21F: elegidas por tu encargo

El 28/12/2026 me encargaste elegirlas: «La decisión 18B y 21F. Toma la mejor opción de acuerdo a como lo maneje OPUS». Quedaron elegidas ese día (D‑175) y en tu instrucción siguiente las dejaste como vigentes: **18B, opción b; 21F, opción a** (D‑176). Ya no se preguntan. La otra opción de cada una queda escrita como registro.

**18B. Un documento cuyo contenido mide otra cosa.** La lista dice que pesa 2 MB y en el archivo hay 1.9. NEODAPUS puede ver la diferencia, pero no por qué ocurrió.

- **Qué dice OPUS:** nada sobre documentos dañados, ni en el manual ni en el folleto. Lo que sí enseña es que un documento se abre aparte: doble clic en su columna, la lista, y Abrir [D, pág. 121].
- **Elegida, la b: tratarlo como documento alterado** [P]. La obra abre, avisa cuál es y ese documento no se abre, no se copia a otra obra ni a una biblioteca y no se saca con «Guardar una copia…». Todo lo demás funciona. El respaldo lo lleva con los bytes que tiene y lo nombra como alterado (sección 3.2).
- **Por qué:** es una regla nuestra, no de OPUS. RN‑57 ya dice que, si la huella no coincide, se avisa y no se abre; con otro tamaño el contenido es otro. La aceptación de M1.2.8 (diseño, §10) pide detectar la alteración «al abrir el adjunto». Y un documento no entra en ningún importe.
- **Descartada, la a:** que la obra completa no abra. Es lo que hace el programa desde M1.2.1, aunque el diseño no lo escribe (§8.4.7 pide que cada adjunto «tenga sus bytes» y no menciona el tamaño). A su favor tenía que así decidiste con las homologaciones alteradas (D‑170), pero esas sí cambian costos.
- **Mientras no se construya, el programa sigue rechazando la obra.** Construirla cambia una revisión de M1.2.1 y su prueba. Un documento **sin contenido** sigue impidiendo abrir la obra: eso no cambia.

**21F. Las fechas propias del recurso.** Al pegar «Fecha» y «Fecha del precio», hoy 01/02/2026 se lee 1 de febrero, sin preguntar.

- **Qué dice OPUS:** sus fechas se ven en día/mes/año. En la columna Fecha de un catálogo de materiales dice 21/06/2012 [D, figura de la pág. 121]; también 20/02/2016 en la lista de obras (pág. 140) y el período 01/07/2026 – 31/07/2026 del folleto (pág. 16). La ventana para importar recursos de Excel tiene un lugar para la fecha [D, figura de la pág. 128], pero su texto no dice cómo la lee. Tampoco dice que pregunte.
- **Elegida, la a: dejarlas como están,** en día/mes/año y con el mes en letra en la vista previa. Que ese sea el orden de OPUS al leer es [R]: se deduce de cómo las enseña, porque no hay mes 21. No está documentado, y ese orden también podría venir de la configuración de Windows de quien hizo las figuras. La regla es [P], aprobada en M1.2.4.
- **Descartada, la b:** que también pregunten. OPUS no lo documenta y cambiaría un comportamiento aprobado.
- **El riesgo que queda:** una hoja con fechas en mes/día entra cambiada. Es el riesgo conocido 5 de `CIERRE_M1.2.4.md`, y se nota en el mes en letra.

En **tus campos personalizados** la fecha ambigua sí se pregunta (sección 4.7). Esa es una regla de este plan, no de OPUS.

### Lo que vas a decidir después

- **Los límites de tiempo y memoria,** cuando te presente la medición del paso 3. El trabajo se detiene ahí.
- **Pasar a `main`,** al final. Se pide aparte.

## 2. Qué hay y qué falta

| Parte | Ya construido | Falta |
|---|---|---|
| Lugar en el archivo | Las tablas de documentos, campos y valores existen en obras y bibliotecas desde M1.2.1, con sus candados | Descripción, Comentario, Longitud, Formato y moneda del campo, si apruebas la decisión 1b |
| Guardar y abrir | Se guardan, se leen y se comparan entre dos sesiones. Un documento no cambia de dueño ni de contenido | Leerlos solo cuando se piden. D‑055 lo dejó para esta entrega |
| Protección | Un recurso o proveedor con documentos se desactiva, no se elimina (M1.2.3 y M1.2.5). Eliminar una cotización sin aplicar se deshace con sus documentos | La comprobación de la huella (RN‑57) y los cuatro casos de la sección 3.2 |
| Agregar, ver, abrir y quitar documentos | Nada. La pestaña de la ficha sale apagada | Todo |
| Crear, capturar, calcular e importar campos | Solo en la hoja, desde M1.1. En catálogos, la pestaña sale apagada | Todo lo de catálogos |
| Convertir un recurso a otra naturaleza | Ya avisa qué campos se pierden | Nada |
| «Dónde se usa», Depurar y copiar entre archivos | Ya cuentan los documentos | Copiarlos (decisión 4) |

### Qué entra

| Qué vas a poder hacer | Origen |
|---|---|
| **Adjuntar archivo** a un recurso, desde Herramientas o con Ctrl+Mayús+J | [D] pág. 121. El atajo: [P] aprobado, §7.6. En la hoja, esas teclas siguen siendo «Agrupar» |
| **Columna «Documentos adjuntos»** con cuántos tiene cada recurso. Empieza oculta y se muestra cuando quieras | [D] pág. 121: «será necesario mostrar la columna», y la figura enseña la cantidad |
| **Doble clic en esa columna:** la lista de documentos, con Abrir y Eliminar | [D] pág. 121 y su figura |
| **Pestaña y panel Adjuntos** en la ficha y debajo del catálogo | [P] aprobado, §7.2 y §7.3 |
| **Documentos de proveedores y de cotizaciones** | [P] aprobado, RN‑56. El manual solo habla de recursos |
| **Hasta 25 MB por documento y 300 MB por archivo,** con aviso desde 240 | [P] aprobado, DP‑7 y RN‑56 |
| **Campos** de texto, número, fecha, sí/no y calculados, para todos o para una naturaleza | [D] págs. 35 a 38, y pág. 10 para equipo. Que sean esos cinco tipos y que se definan por naturaleza: [P] aprobado, RN‑64 y RN‑65. No es paridad con OPUS: entero, entero largo, decimal y doble son aquí un solo tipo, y una fecha no guarda la hora |
| **Capturarlos** en la ficha, en la celda y a varios recursos a la vez | [P] aprobado, §6.2 |
| **Usarlos como columna,** para ordenar, filtrar y agrupar | [D] pág. 38: referirlo como una nueva columna. Ordenar, filtrar y agrupar con él: [R], porque el manual lo describe para las columnas de los catálogos (págs. 66 a 70) y no menciona los personalizados |
| **Importar la definición de un campo** de los catálogos, de otra obra o de la biblioteca. No trae valores | [P] aprobado, §10. El folleto (pág. 13) documenta que OPUS importa definiciones entre obras, pero su ejemplo es de vistas del presupuesto y del proyecto: no demuestra que lo haga con los catálogos de recursos ni con bibliotecas |
| **Copiar los valores** junto con el recurso. Es otra operación y no crea ni cambia campos | [P] aprobado, RN‑68. Las condiciones y las otras fuentes: [P] aprobado, detalle 22 |
| **Copiar los campos hacia Excel** | [R]: se copia la información de las columnas de la vista (págs. 60, 251 y 252) y un campo es una columna (pág. 38) |
| **Pegar valores de campos desde Excel** | Pegar en la vista: [D] pág. 60. Que alcance a los campos personalizados: [R], el manual no lo muestra ni lo prohíbe. Las reglas: [P] aprobado, detalle 21 |

### Qué queda fuera

| Función | Etapa o motivo |
|---|---|
| Documentos en conceptos, partidas o la obra completa | No están en el diseño (RN‑56) |
| Ver el documento dentro del programa | No está en el manual ni en el diseño |
| Que un campo cambie un costo | RN‑65: no entran a las fórmulas de costo, para no crear ciclos |
| Campo de lista de opciones. Lo menciona `UI_UX_M1.md`, que es anterior | RN‑65 no lo incluye |
| Buscar por campos o documentos en F5 | §6.4 no lo pide |
| Fórmulas con texto, fechas o condiciones | Detalle 26. Es un límite de NEODAPUS frente a las págs. 35 a 38 |
| Liga Office con vínculo vivo, que se actualiza en los dos sentidos | Fuera de alcance: D‑137, punto 4 (págs. 122, 124, 125 y 133) |
| Importar o exportar un archivo de Excel | **Sigue en el roadmap, en M1.9** (diseño, §2.2). El pegado de M1.2.8 es una captura puntual: no lo sustituye, ni sustituye a Liga Office |
| Descripción, Comentario, Longitud y Formato en los campos de la hoja | No se tocan en M1.2.8. Queda propuesto en el roadmap, sin etapa |
| Quitar todos los documentos para mandar la obra a un cliente | Es una idea mía. No se propone ahora; ver el riesgo en la sección 11 |
| Preguntar por las fechas ambiguas de «Fecha» y «Fecha del precio» | 21F: siguen como en M1.2.4, en día/mes/año |

## 3. Cómo funcionan los documentos

1. Eliges el archivo. El programa lee sus bytes reales, no el tamaño que dice el sistema, y revisa nombre, peso y tipo (RN‑56, RN‑58 y RN‑59).
2. **El tipo se comprueba por dentro.** Un programa renombrado a «.pdf» se rechaza. Un DOCX, XLSX o PPTX con macros también, aunque le cambien la extensión.
3. Se calcula su huella (SHA‑256, DP‑17). Con ella se sabe después si alguien lo cambió.
4. Hasta que guardas, vive en una carpeta temporal privada (RN‑61). Entra al archivo en el mismo guardado que lo demás: todo o nada.
5. **Al abrirlo** se comprueba la huella, el nombre y el tipo otra vez, se crea una copia de solo lectura y se abre con su programa. NEODAPUS nunca lo ejecuta (RN‑60).
6. Al cerrar NEODAPUS se borran las copias. Si un programa todavía la tiene abierta, Windows no deja borrarla y se borra al iniciar la próxima vez (RN‑60).
7. **Quitar** pide confirmación y Ctrl+Z lo regresa, también después de guardar mientras no cierres la obra (RN‑62).

### 3.1 Qué pasa con el contenido de un documento quitado

«Quitar», «recuperar», «reutilizar» y «hacer chico el archivo» son cosas distintas:

| Nivel | Cuándo | Dónde está el contenido |
|---|---|---|
| **1. Quitado en pantalla** | Al quitarlo, antes de guardar | Sigue en el archivo. Ctrl+Z lo regresa |
| **2. Borrado lógico** | Al guardar | La obra ya no lo tiene ni lo enseña. Ctrl+Z todavía lo regresa mientras no cierres, desde una copia privada de la sesión |
| **3. Espacio libre** | Después de guardar | SQLite marca sus páginas como libres para usarlas después. **El contenido puede seguir ahí** y otro programa podría leerlo. El archivo no se hace chico |
| **4. Compactado** | «Guardar como» | Se escribe un archivo nuevo con lo que la obra tiene hoy. Ahí ya no va el documento. El archivo anterior queda como estaba |

Lo comprobé en M1.2.7: después de quitar 300 MB y guardar, el archivo pesaba lo mismo y encontré los 20 pedazos que busqué; con «Guardar como» quedó en 0.6 MB.

**Un respaldo .zip no limpia.** Copia el archivo página por página, con su espacio libre incluido, y puede llevar adentro lo que quitaste. Lo deduzco del código del respaldo y de una prueba con una base de datos aparte.

**Qué dice el programa.** Al quitar: «Ya no estará en la obra. Una parte de su contenido puede quedar en este archivo hasta que use Guardar como.» Si lo que quieres es mandar la obra a alguien, usa «Guardar como» y manda ese archivo nuevo.

**Qué no se promete.** Un borrado físico seguro. Aunque uses «Guardar como», puede haber copias en el archivo anterior, en respaldos, en las versiones de OneDrive y en el disco. SQLite tiene un ajuste que escribe ceros sobre lo borrado (`secure_delete`), pero no alcanza a ninguna de esas copias. No lo propongo en esta entrega.

### 3.2 Documento sin contenido, de otro tamaño, alterado o ilegible

Son cuatro casos distintos del documento sano. Ninguno se repara en silencio. **Los mensajes dicen qué se encontró y no quién o qué lo cambió:** NEODAPUS no lo puede saber.

| Condición que se detecta | Al abrir la obra | Al abrir el documento | Mensaje | ¿Se puede respaldar? | En qué se apoya |
|---|---|---|---|---|---|
| **A. Sin contenido.** El documento está en la lista y en el archivo no hay contenido | **No abre.** El archivo no se toca | No se llega | «El archivo está dañado: hay un documento sin su contenido. Abra un respaldo» | No desde NEODAPUS, porque la obra no abre. El archivo sigue ahí y se puede copiar a mano | [P] aprobado: diseño, §8.4.7, puntos 3 y 4. El programa ya lo hace |
| **B. Otro tamaño.** Hay contenido, pero mide otra cosa que lo anotado | Abre y avisa cuál es. Se trabaja normal | No se abre, no se copia a otra obra ni a una biblioteca y no se saca | «El tamaño de ficha.pdf no coincide con el registrado (1.9 MB en vez de 2.0). El documento no se abrirá. El resto de la obra permanece disponible» | Sí, como en C | [P] elegido por encargo, 18B. Se apoya en RN‑57 y §10 del diseño. **Hoy el programa no abre la obra** (`verify_data`, M1.2.1) y sigue así hasta construir |
| **C. Alterado.** Mide lo mismo, pero la huella no coincide | Abre y se trabaja normal | No se abre, no se copia a otra obra ni a una biblioteca y no se saca | «El contenido de ficha.pdf no coincide con su huella registrada. El documento no se abrirá. El resto de la obra permanece disponible» | Sí. El respaldo y «Guardar como» lo llevan con los bytes que tiene y lo nombran como alterado. Al restaurar se vuelve a decir | Avisar y no abrir: [P] aprobado, RN‑57. Que el respaldo siga: [P] aprobado, detalle 18 |
| **D. Ilegible.** El sistema da un error al leerlo del disco | Si pasa al abrir la obra, no abre y dice que no se pudo leer, no que esté dañada | No se abre. Se puede volver a intentar | «No se pudo leer ficha.pdf del archivo de la obra. Revise que el disco siga conectado» | No se termina a medias. Se repite cuando el disco se pueda leer | Que nada quede a medias: [P] aprobado, RN‑72 y D‑037. Distinguirlo de A, B y C: [P] aprobado, detalle 18 |

**Por qué el caso A sí impide abrir.** Es una inconsistencia de la estructura, no de un documento. NEODAPUS escribe la ficha del documento y su contenido en la misma transacción (RN‑61), y el archivo tiene un candado que impide borrar el contenido mientras exista la ficha (§8.4.5). Si falta, no se sabe por qué ni qué más cambió. El diseño manda rechazarlo sin repararlo. Hoy el programa lo dice con el mensaje general de §8.4.7: «el catálogo fue modificado fuera de NEODAPUS». El rechazo no cambia; para los documentos propongo el mensaje neutral de la tabla (detalle 18), y el mensaje general de los demás datos se queda como está aprobado.

**Por qué el caso B no es lo mismo.** El contenido existe; está cambiado. Es el caso C con otra medida, y se trata igual. Solo se revisa el tamaño al abrir, sin leer el documento completo. El tamaño que se anotó no se corrige: se conserva para que se note.

**Qué no se puede hacer con un documento de otro tamaño o alterado (B y C):** abrirlo, copiarlo a otra obra, enviarlo a una biblioteca y sacarlo con «Guardar una copia…». Las cuatro dicen por qué. Si ibas a copiar un recurso con «Traer sus documentos» marcada, la copia se cancela completa y nombra el documento; puedes desmarcar la casilla y copiar el recurso sin documentos (sección 3.6). Sus bytes, su huella, su tamaño anotado y su fecha no se tocan en ningún caso. Se puede quitar como cualquier otro.

**Por qué el caso C no impide abrir.** RN‑57 solo cierra ese documento, y ningún importe depende de él.

**Cuándo se nota cada uno.** A y B, al abrir la obra, sin leer los documentos completos. C, cuando el documento se lee: al abrirlo, copiarlo, respaldarlo o restaurarlo. Abrir la obra no comprueba las huellas, porque obligaría a leer los 300 MB.

Las versiones anteriores de este plan citaban D‑036 como apoyo del caso A. **Era un error:** D‑036 trata de cómo se leen los números guardados, no de los documentos. El apoyo es §8.4.7. Un archivo de SQLite con la estructura rota tampoco abre, como hoy (D‑037).

### 3.3 Cancelar sin dejar nada a medias

| Tarea | El momento en que el cambio se hace |
|---|---|
| Guardar | Al confirmar la transacción de SQLite (RN‑72). Si se cancela o se corta antes, el archivo queda como estaba |
| «Guardar como» y respaldo .zip | Se arma y se comprueba un archivo temporal en la misma carpeta. El cambio es ponerle su nombre final |
| Restaurar | Todo se saca y se comprueba en una carpeta temporal antes de poner el primer archivo (D‑046) |
| Copiar a otra obra o a la biblioteca | La transacción del archivo que recibe (RN‑73). Entran los recursos, sus campos y sus documentos juntos, o no entra nada |

Desde ese momento el botón Cancelar se apaga, porque ya no se puede detener a la mitad. Los temporales se borran al cancelar y, si hubo un corte, al iniciar la próxima vez.

### 3.4 Textos: TXT, CSV y DXF

Un PDF o un HEIC empiezan con una firma. Desde D‑187 un PDF puede traer algo antes, si su firma está en los primeros 1 024 bytes. Un texto no: la extensión y el contenido permiten decir «es texto y se puede leer así», pero **no garantizan con qué codificación se escribió**. Todo esto es [P] aprobado, decisión 5b.

**Qué se admite, y nada más:**

| Codificación | Cómo se identifica | Qué se puede afirmar |
|---|---|---|
| **UTF‑8,** con o sin su marca inicial | Todos los bytes del archivo forman UTF‑8 válido | Que es UTF‑8 válido. Un texto sin acentos también lo es |
| **Windows‑1252,** la de un byte de Windows en español. Falta comprobar que es la que usan tu Excel y tu AutoCAD | No es UTF‑8 válido, y ningún byte es de los cinco que Windows‑1252 no usa (81, 8D, 8F, 90 y 9D) ni un carácter de control | Solo que es **compatible** con Windows‑1252. Un archivo en otra codificación de un byte puede pasar la misma revisión. Por eso se dice «no confirmada» |

**Paso a paso:**

1. Se leen los bytes y se calcula su huella. La revisión trabaja sobre una copia de solo lectura en memoria.
2. Un byte nulo o un carácter de control, salvo tabulador, salto de línea y salto de página, lo rechaza: no es un texto. Se admite el fin de archivo antiguo (1A) solo al final.
3. Se prueba UTF‑8 en todo el archivo. Una sola secuencia inválida quiere decir que no es UTF‑8; no se reemplaza ni se salta.
4. Si no es UTF‑8, se prueba Windows‑1252. Un byte que no usa lo rechaza.
5. **En un DXF** se revisa además que tenga su estructura de texto: que abra con una sección (después de sus comentarios, si trae) y que termine con su marca de fin. El DXF puede declarar su página de códigos (`$DWGCODEPAGE`). Es un dato que ayuda, no una prueba: Autodesk advierte que AutoCAD no la mantiene al día. Si declara otra que no sea Windows‑1252 y el texto no es UTF‑8, se rechaza y se dice cuál declara. El DXF binario sigue fuera (RN‑59 pide DXF de texto).
6. **En un CSV o un TXT** no hay más que revisar. No se afirma que las columnas estén bien.

**Por qué una detección equivocada no daña nada.** NEODAPUS no enseña el texto, no lo convierte y no guarda en qué codificación cree que está. La codificación solo decide si el archivo entra o no. Lo que se guarda son los bytes originales, y se comprueba con la huella del paso 1. Abrir y «Guardar una copia» entregan esos mismos bytes, y el programa que los abre decide cómo leerlos.

**No hay selección manual,** porque elegir una codificación no cambiaría nada de lo que se guarda.

**Qué se te dice:**

- Entra sin confirmar: «lista.csv se agregó tal como está. Su codificación parece Windows‑1252, pero un CSV no lo dice con certeza».
- No se admite: «plano.dxf no se agregó. Su texto no está en UTF‑8 ni en Windows‑1252. Guárdelo de nuevo en UTF‑8 o como PDF». En un CSV, el mensaje nombra la opción de Excel: «CSV UTF‑8 (delimitado por comas)».
- UTF‑16 y otras se rechazan con ese mensaje. No se intenta adivinar cuál es.

### 3.5 Quitar el documento de una cotización con precios aplicados

Detalle 17, [P] aprobado. El documento es de la **cotización**, no de un precio: en el archivo, cada precio aplicado apunta a su renglón de cotización, y ninguno apunta al documento. Al quitarlo solo se borran la ficha del documento y su contenido.

**No cambia:** ningún precio aplicado, ningún importe, el proveedor, los renglones, la fecha, el folio ni el estado de la cotización, y ningún registro del historial. Desde el historial se sigue llegando a la cotización de donde salió cada precio.

**La confirmación enseña los precios que se aplicaron desde esa cotización:** clave del recurso, precio con su moneda y fecha en que se aplicó. Dice: «La cotización y estos 3 precios se quedan como están. Solo deja de estar el documento que los respalda.» Ctrl+Z lo regresa como cualquier otro (RN‑62).

No se agrega ninguna función de cotizaciones. Los candados de un renglón aplicado siguen iguales (D‑137, punto 2).

### 3.6 Cuando un documento no se puede leer al copiar o guardar

El **original** es el archivo `.neodapus` o `.neodapuslib` que lleva los documentos adentro. El PDF que elegiste al adjuntar ya no hace falta: puedes borrarlo o moverlo. Lo que sigue es [P] aprobado, detalle 19; que nada quede a medias ya es [P] aprobado (RN‑72 y RN‑73).

| Operación | ¿Necesita el contenido de los documentos? | Si uno no se puede leer |
|---|---|---|
| «Guardar como», respaldo .zip | Sí, de todos | **Se cancela completa** |
| Copiar un recurso con «Traer sus documentos» marcada | Sí, de los de ese recurso | **Se cancela completa.** Puedes desmarcar la casilla y copiar sin ellos |
| Copiar un recurso con la casilla sin marcar; copiar hacia Excel | No | Continúa. El documento no forma parte de lo que se copia |
| Guardar en el mismo archivo | Solo los que se agregaron | Un documento que no cambió no se vuelve a escribir |

**Un documento de otro tamaño o alterado sí se puede leer, pero no es de confiar** (sección 3.2, casos B y C). «Guardar como» y el respaldo .zip lo llevan con los bytes que tiene y lo nombran. Copiar el recurso con «Traer sus documentos» marcada se cancela completa, igual que con uno ilegible: nunca llega a otro archivo como si fuera válido.

Cuando se cancela: se dice qué documento fue y de qué recurso, proveedor o cotización; si ya había un archivo con el nombre de destino, no se sustituye; no quedan datos, referencias ni temporales sueltos; y el original queda intacto. La sesión sigue abierta con tus cambios. No se ofrece «guardar sin ese documento».

### 3.7 Abrir un documento y guardar una copia

Todo es [P] aprobado (decisiones 7 y 8, y detalle 15), menos lo que cita una regla.

**Guardar una copia…**

1. Se comprueba la huella. Si no coincide, no se saca (sección 3.2).
2. Eliges carpeta y nombre. El que se propone es el del documento.
3. **Si ya hay un archivo ahí, no se reemplaza en silencio.** Se enseña su nombre y su carpeta y se pide confirmar. Si dices que no, no cambia nada. Una obra o una biblioteca, abierta o no, no se reemplaza nunca con la copia: se dice y se pide otro nombre (D‑184).
4. Se escribe un archivo temporal en esa misma carpeta, se comprueba que sus bytes sean los del documento y solo entonces toma su nombre. Si algo falla, se dice, no queda una copia a medias y el archivo que ya estaba sigue igual.
5. La copia es independiente. Cambiarla o borrarla no toca el documento de la obra.

**Abrir**

- **8a.** Se abre la copia temporal con la aplicación que Windows tiene para ese tipo (RN‑60). Si no hay ninguna: «Windows no tiene un programa para abrir archivos .heic. Puede guardar una copia o instalar uno». La obra sigue igual.
- **8b.** Antes de abrirla se intenta poner la marca de archivo de internet. Si el disco o la carpeta no la conserva, el documento se abre igual y no se dice que esté protegido ni que sea seguro.
- **No se abre un programa ni un tipo excluido,** aunque alguien lo haya metido al archivo con otra herramienta: el nombre y el tipo se revisan otra vez antes de abrir. La lista de tipos no cambia.
- **Lo que cambies en la copia no vuelve a la obra** (detalle 15). Ni aunque su programa te deje guardarla. La versión nueva se guarda aparte y se agrega como otro documento; el original conserva sus bytes y su huella.

## 4. Cómo funcionan los campos
### 4.1 Reglas generales

- **Nombre.** De 1 a 80 caracteres, distinto de los datos fijos como Clave o Unidad (RN‑66), de los nombres reservados (sección 4.5.1) y de otro campo que valga en el mismo recurso (decisión 2).
- **Descripción y Comentario.** Opcionales, de hasta 256 y 2 000 caracteres. Se ven al definir el campo y al pasar el ratón por su encabezado [P] aprobado.
- **Eliminar.** Dice cuántos recursos tienen valor, pide confirmar y se deshace completo (RN‑67).
- **Eliminar un recurso.** Los valores no lo impiden (RN‑44); los documentos sí.

### 4.2 Longitud de un texto

OPUS pide la longitud «si el tipo de campo lo permite» y da 256 por omisión en las cadenas [D, págs. 35 y 38]. No dice cómo cuenta, cuál es el máximo ni qué hace con un texto que no cabe. Lo que sigue es [P] aprobado.

**La unidad es una sola: el punto de código Unicode.** Se cuenta el texto tal como se va a guardar. No se cuentan bytes ni lo que el ojo ve como una letra.

| Texto | Cuenta | Por qué |
|---|---|---|
| `A`, `ñ`, `²`, `é` normal | 1 | Es un solo punto |
| `é` separada (`e` más el acento U+0301) | 2 | Se ve igual, pero son dos puntos. Pasa en algunos textos que vienen de Mac o de un PDF |
| Una cara 😀 | 1 | Un punto. Otros programas pueden contarlo como 2 |
| Una mano con tono de piel 👍🏽 | 2 | La mano y su tono |
| Una familia de tres 👨‍👩‍👧 | 5 | Tres personas y dos uniones invisibles |
| Un salto de línea | 1 | El de Windows, que son dos signos, se guarda como uno |

**Por qué esa unidad.** Es la que cuentan Rust (`chars().count()`) y SQLite (`length()`), y la que ya usan los demás límites del programa. La medí en los dos con esos ejemplos. Contar «lo que se ve» pediría otra biblioteca de código, y su resultado cambia con cada versión de Unicode.

**Una sola regla en todas las entradas.** Antes de contar se quitan los espacios de los extremos y se unifican los saltos de línea. No se cambia nada más: un acento separado se queda separado. La misma función revisa la captura, el pegado, la importación y la copia entre archivos, y al abrir un archivo se comprueba con `length()`. Un carácter nulo (U+0000) no se acepta, porque SQLite dejaría de contar ahí.

- **Límites:** 256 si no lo cambias; se puede poner de 1 a 2 000.
- **Nunca se recorta.** Un texto que no cabe no entra, y se dice cuánto mide y cuánto se admite.
- **Reducir la longitud** se rechaza si hay textos más largos. Dice cuántos recursos son y enseña su clave, naturaleza y medida. No se cambia ninguno.
- **Un valor antiguo más largo que su límite** se conserva. Las reglas están abajo.

**Un valor antiguo demasiado largo no es una definición mal formada.** Son dos problemas y se tratan aparte:

| | Definición mal formada (detalle 30) | Valor antiguo que no cabe (detalle 27) |
|---|---|---|
| **Qué está mal** | El campo: su fórmula, su nombre, su longitud o su formato | Un texto guardado. El campo está bien |
| **Ejemplo** | Longitud 0, o Moneda sin su código | 257 caracteres en un campo de 256 |
| **Qué se ve** | La definición sale como «Error» | El campo y el texto se ven normal, con un aviso: «mide 257 y el campo admite 256» |
| **Qué se conserva** | Lo original de la definición y sus valores | El texto completo, sin recortar ni vaciar |

**Con un valor antiguo que no cabe:**

- Se puede consultar, leer y copiar completo. Sale en Validación con su recurso, su campo y las dos medidas. No impide abrir ni guardar la obra, ni editar lo demás de ese recurso.
- Al guardar, cerrar, abrir, usar «Guardar como» o respaldar sigue idéntico, punto por punto.
- **Lo nuevo sí tiene que caber.** Si lo cambias, el texto nuevo se revisa como cualquier otro. Ctrl+Z puede regresar el anterior, porque no es una captura nueva.
- Al copiar el recurso a otro archivo pasa solo si cabe en el campo de destino (sección 4.6, condición 5). Si no cabe, se dice y no se recorta.
- La longitud del campo no se puede bajar mientras deje fuera algún valor. Sí se puede subir, y el aviso desaparece cuando ya cabe.

**De dónde puede venir.** NEODAPUS no deja crear uno: rechaza el texto nuevo que no cabe y no deja bajar la longitud. Llega en un archivo hecho o cambiado con otro programa. Un archivo de M1.2.7 no tenía longitud: sus campos de texto toman 2 000 al pasar al formato nuevo (sección 6), así que uno de 257 cabe sin aviso y uno de 2 001 se conserva con su aviso.

### 4.3 Formato Porcentaje

OPUS dice que un Decimal se puede tratar como Numérico, Moneda o Porcentaje, para mostrarlo [D, págs. 35 y 38]. No dice si se captura 12.5 o 0.125. La regla de NEODAPUS es [P] aprobado:

| Dónde | Qué hay |
|---|---|
| Se captura | `12.5` o `12.5%`. Los dos son lo mismo |
| Se guarda | `12.5` |
| Se ve | `12.5%` |
| En una fórmula | Vale `12.5`. Para aplicarlo como porcentaje se divide entre 100: `costo_base * [Merma] / 100` |

**Hacia Excel se escribe `12.5%`, con el signo.** Así Excel lo toma como porcentaje: guarda 0.125 y enseña 12.5%. Si se escribiera `12.5` sin signo y alguien le diera formato de porcentaje a la celda, Excel lo multiplicaría por 100 y diría 1250%. Microsoft lo documenta con su ejemplo de 10, que se vuelve 1000%.

**De regreso, al pegar en un campo de porcentaje:**

| Llega | Qué entra |
|---|---|
| `12.5%` | 12.5 |
| `12.5` sin signo | 12.5. No se multiplica |
| `0.125%` | 0.125 |
| `0.125` sin signo | **No se adivina.** Puede ser 0.125% o 12.5%. Esa celda queda sin resolver hasta que elijas |
| Más de 100% | Entra, con un aviso |

**Qué celdas se preguntan.** Solo las que no traen signo y están entre −1 y 1, contando los dos extremos y sin contar el cero. Las demás no: 12.5 es 12.5%, 0 es 0% y lo que trae % se toma como está.

**En una columna mixta, cada celda se resuelve por su cuenta:**

1. La vista previa señala una por una las celdas por resolver y enseña sus dos lecturas: «0.125%» y «12.5%», sin nada marcado.
2. Eliges en cada una, o con un botón para **todas las que faltan** de esa columna: «Son porcentajes» o «Son fracciones, multiplicar por 100».
3. **Lo que elijas vale solo para esas celdas.** Un 12.5 de la misma columna sigue siendo 12.5%, nunca 1250%. Que haya otros valores en la columna no resuelve ninguna. No hay excepción para la columna completa: nada de lo que entrega Excel demuestra que todas sean fracciones.
4. De cada celda se ve el valor que llegó y el que va a entrar, antes de aceptar.
5. **Mientras falte una, Pegar está apagado para todo el bloque,** como con las fechas (sección 4.7, regla 7), y se dice cuántas faltan. También puedes poner la columna en «(no usar)» o cancelar.
6. Un valor que no es un número se rechaza en su renglón, con su motivo.
7. Todo entra junto y sale con un solo Ctrl+Z.

**Lo que esta regla no puede saber:** si tu hoja trae fracciones, un 1.25 que quería decir 125% entra como 1.25%, porque está fuera del rango que se pregunta. Por eso la vista previa enseña los dos valores de todas las celdas. Lo seguro es copiar de Excel las celdas con su formato de porcentaje.

Un `12.5%` en un campo que no es de porcentaje se rechaza, como hoy en las cantidades. Nada de esto toca los porcentajes ni las fórmulas de los costos, que siguen como están aprobados.

**Excel entrega lo que se ve.** Si la celda enseña 13% y guarda 0.125, al copiarla llega `13%`. La vista previa enseña el valor de hoy y el que entraría, para que se note. Falta probarlo con Excel abierto.

### 4.4 Formato Moneda

Todo es [P] aprobado. El manual ofrece el formato Moneda, pero no dice de qué moneda es [D, págs. 35 y 38].

- **Se elige la moneda.** Al escoger el formato se pide un código de tres letras de la lista oficial (ISO 4217), como en las monedas de la obra (D‑071). Ninguno viene marcado.
- **El código siempre se ve,** en el encabezado y en la celda: «Flete (USD)» y «1,250.00 USD». Nunca un signo $ solo.
- **Es del campo, no de la obra.** No cambia la moneda de la obra, y cambiar la de la obra no cambia la del campo.
- **No se convierte nunca,** ni al mostrar, copiar, pegar o importar.
- **No forma precios.** No entra al costo base, al costo final, a las fórmulas de costo, al historial, a las cotizaciones ni al total de la hoja (RN‑65).
- **Con valores capturados, la moneda no se cambia ni se quita.** Se crea otro campo. Sigue la idea de D‑070: ningún importe cambia de moneda en silencio. Pasar un campo de Numérico a Moneda no toca los números, pero pide confirmar que los que ya están son de esa moneda.
- **Hacia Excel** sale el número sin símbolo y el código va en el encabezado, como hoy los costos.

**En un campo calculado,** el formato Moneda exige elegir la moneda del resultado. El programa revisa las monedas que usa la fórmula: `costo_mn` está en la nacional, `costo_me` en la extranjera, `costo_base` y `costo_final` en la de la obra, y cada campo de dinero en la suya. **Si hay dos distintas, o la del resultado es otra, lo advierte** al definirlo y en Validación. No lo impide, porque puedes traer tu propio factor en la fórmula, y no convierte nada por su cuenta. Un campo numérico sin moneda no cuenta para esa revisión, y la ayuda lo dice.

### 4.5 Fórmulas de los campos calculados

**M1.2.8 usa** los datos del detalle 10, tus campos numéricos, números, + − * / , paréntesis, `redondear`, `abs`, `min` y `max`. Es el motor que ya tienen la hoja y las fórmulas de costo: no se hace otro ni se le agregan funciones.

**Reglas propias, que el manual no dice:** un calculado no usa otro calculado, para que no haya vueltas [P] aprobado en catálogos (en la hoja es D‑031); no entra a las fórmulas de costo ([P] aprobado, RN‑65); si falta un dato no da resultado (decisión 3); y su resultado siempre es un número (detalle 26). Un error enseña «Error» con el motivo y no detiene nada.

#### 4.5.1 Nombres y referencias

El manual enseña fórmulas con nombres de campos (págs. 35 a 38), pero no dice cómo se escriben los nombres con espacios, cuáles están reservados ni qué pasa con uno repetido. Esto es [P] aprobado, detalle 10.

**La regla que evita las confusiones:** una palabra **sin corchetes** solo puede ser un dato o una función del sistema. Lo que va **entre corchetes** solo puede ser un campo tuyo. Nunca se busca en los dos lados.

| Tema | Regla |
|---|---|
| **Datos del sistema** | `costo_mn`, `costo_me`, `costo_base`, `costo_final`, `peso` e `indice1` a `indice6` |
| **Funciones** | `redondear`, `abs`, `min` y `max`. Solo son funciones si les sigue un paréntesis |
| **Nombres reservados** | Los dos renglones de arriba, más `costo` y `costo_nacional`, que en las fórmulas de costo quieren decir otra cosa. Un campo no puede llamarse así, ni como un dato fijo (RN‑66). Para comparar no cuentan mayúsculas, acentos, espacios ni guiones bajos: «Costo Final» e «Índice 1» también están reservados |
| **Mayúsculas y acentos** | En los datos y funciones del sistema no cuentan: `Costo_Base` e `índice1` valen. En `[tu campo]` no cuentan las mayúsculas y **sí los acentos y la ñ**: `[limite]` no es «Límite». Es la misma comparación de la sección 4.6 |
| **Caracteres de un nombre de campo** | Letras de cualquier idioma, números, espacios y signos como `. , - _ / % ( ) # °`. Lleva al menos una letra o un número. **No se admiten** los corchetes, el tabulador, el salto de línea, los caracteres de control ni los invisibles |
| **Espacios** | Se quitan los de los extremos y varios seguidos se vuelven uno. Se ve así antes de aceptar. Dentro de los corchetes, los de los extremos no cuentan: `[ Flete ]` es `[Flete]` |
| **Cómo se escribe** | `[Flete a obra] * 2`. Lo que hay entre corchetes se toma completo como un nombre: `[Merma %]` y `[A/B]` no son operaciones. Un campo sin corchetes se rechaza y se dice «escriba [Calibre]». Un dato del sistema entre corchetes también, y se dice que va sin ellos |
| **Referencia inexistente** | No se acepta la fórmula. Se dice el nombre, su posición y, si hay un campo parecido, se sugiere sin ponerlo. Un calculado para «Todos» solo puede usar campos para «Todos»; uno de Materiales, los de «Todos» y los de Materiales |
| **Referencia ambigua** | Es la que puede ser dos campos. Con la decisión 2 no se puede crear. Puede venir en un archivo anterior, con «Calibre» en Todos y en Materiales: la fórmula no se acepta o enseña «Error: hay dos campos “Calibre”». **Nunca se elige uno solo.** Se arregla renombrando |

**Cómo las reconoce el programa.** El analizador que ya existe separa la fórmula en sus partes y devuelve cada referencia con su posición. Al aceptarla, cada `[campo]` se liga con el número interno de un solo campo, y se guarda como se escribió (precisado al construir, D‑178: `[ flete ]` se queda así y Ctrl+Z lo regresa igual, como pide CF‑07; al renombrar el campo toma el nombre nuevo). Al abrir un archivo se repite la liga; si no da un campo y solo uno, sale «Error». Comparar textos no basta para nada de esto.

#### 4.5.2 Renombrar, eliminar y cambiar el tipo

[P] aprobado, detalle 11. Son reglas internas de NEODAPUS; el manual no las documenta.

**Renombrar.** Es un solo cambio, completo o nada:

1. Se revisa el nombre nuevo con las reglas de arriba.
2. Se analizan todas las fórmulas de los calculados y se juntan las referencias ligadas **a ese campo**, por su número interno. «Flete extra» y «Fletes» no son «Flete» y no se tocan.
3. En cada fórmula se cambia solo ese pedazo, por su posición. No se busca ni se reemplaza texto.
4. Se vuelven a analizar. Tienen que dar la misma operación, con las mismas ligas. Si una queda más larga que el máximo de una fórmula, que es de 500 caracteres, **no se renombra nada** y se dice cuál fue.
5. Se aplican juntos el nombre y las fórmulas. Los valores capturados no cambian.

Antes de aceptar se ve qué calculados se van a actualizar. Ctrl+Z regresa el nombre y cada fórmula exactamente como estaba escrita. Una fórmula que ya venía mal formada (detalle 30) no se puede analizar: no se toca y se nombra.

**Eliminar.** Si un calculado lo usa, no se elimina y se dice cuáles son y en qué catálogo. Primero se cambia o se elimina ese calculado, y entonces sí se puede. No hay botón para borrar todo junto. Si no lo usa nadie, vale RN‑67: dice cuántos recursos tienen valor, confirma y se deshace completo.

**Cambiar el tipo.** Con algún valor capturado no se cambia, **aunque el valor parezca convertible**, como un texto «12» a número. Un 0, un No y un $0.00 son valores y también lo bloquean; solo un campo sin capturar está vacío. Nada se convierte ni se recorta. Se dice cuántos recursos lo impiden, con su clave y su naturaleza. Tampoco se cambia si una fórmula lo usa y el tipo nuevo no es número. Sin valores ni fórmulas, se cambia y se deshace. La alternativa es crear otro campo.

#### 4.5.3 Lo que OPUS documenta y aquí no estará

[D, págs. 12 y 35 a 38]:

- Resultados de texto, sí/no y fecha.
- El residuo (%), las comparaciones y los operadores lógicos.
- Las funciones de condición (IIF), de texto y de fecha, y IVA, RedondearMas, RedondearMenos y Truncar.
- Constantes de texto, variables del usuario, porcentajes de sobrecosto y fórmulas estándar dentro de la fórmula.
- El generador de expresiones con sus siete partes. En su lugar propongo una lista para insertar datos y funciones, con su descripción [P] aprobado. Insertar desde ahí escribe la referencia completa, con sus corchetes.

Estas ausencias son límites de NEODAPUS. No son restricciones de OPUS.

### 4.6 Importar una definición y copiar valores

Son dos operaciones distintas y así se llaman en pantalla y en el diseño (§5.12).

| | A. Importar la definición de un campo | B. Copiar valores |
|---|---|---|
| **Qué hace** | **Crea en el destino un campo que no existe:** nombre, descripción, comentario, tipo, longitud, formato, moneda, decimales y fórmula | Lleva los valores de un recurso a campos que **ya existen** en el destino |
| **Cuándo ocurre** | Solo si la pides y la confirmas | Al copiar un recurso |
| **Trae valores** | Nunca | Sí |
| **Crea o cambia campos** | Crea. Nunca cambia uno que ya existe | **Nunca** |
| **En OPUS** | [D] folleto pág. 13: importa definiciones entre obras y enumera nombre, tipo, longitud y fórmula; descripción y comentario salen en su figura. No demuestra que lo haga con campos de catálogos de recursos | No documentado |
| **De otra obra** | [P] aprobado, §10. Que incluya formato y moneda, [P] aprobado | [P] aprobado, detalle 22 |
| **De la biblioteca** | [P] aprobado, §10 | [P] aprobado, RN‑68 |

**Si al copiar un recurso falta un campo en el destino,** RN‑68 pide ofrecer importarlo. Se cumple así: la vista previa dice «El campo “Norma” no existe aquí; su valor no pasa» y ofrece **Importar definiciones…**. Ese botón abre la operación A, con la lista de los campos que faltan sin marcar y su propia confirmación. Si la confirmas, el campo se crea y la vista previa se vuelve a calcular; entonces B ya tiene a dónde copiar. Si no, el recurso se copia sin ese valor. Copiar por sí solo no crea nada. Cada operación es su propio paso de Ctrl+Z. En una biblioteca, lo que ya se envió se corrige en la biblioteca, como hoy.

**Para importar una definición:** el nombre cumple las reglas de la sección 4.5.1 y no choca con otro (RN‑66 y decisión 2), y una fórmula solo entra si existen los campos que usa, cada uno sin ambigüedad. Si ya hay uno con ese nombre, no se toca y se dice.

**Cuándo pasa un valor.** Se cumplen las cinco, o no pasa:

1. **El campo de destino es seguro.** O el nombre coincide sin duda y el campo vale para esa naturaleza, o lo elegiste tú.
2. **Mismo tipo.** Un texto «12» no entra en un campo de número.
3. **Mismo formato.** Un 12.5 numérico no entra en un porcentaje.
4. **Misma moneda,** si es de dinero. No se convierte.
5. **Cabe en la longitud** del destino. No se recorta.

**Cuándo un nombre coincide sin duda:**

| Origen y destino | ¿Coincide solo? |
|---|---|
| «Calibre» y «CALIBRE» | Sí. Las mayúsculas no cuentan |
| «Año» y «Ano» | **No.** La ñ es otra letra |
| «Límite» y «Limite» | **No.** Los acentos cuentan |
| «Costo flete» con dos espacios y con uno, o un acento escrito de otra manera | **No.** Se ven casi iguales, y por eso se pregunta |
| «Calibre», y en el destino hay dos campos «Calibre» que valen para ese recurso | **No.** No se elige uno |

**Cuando no coincide sin duda,** no pasa nada solo. El renglón dice «Elija a qué campo va», sin nada marcado, con los campos del destino de esa naturaleza que no son calculados. Si uno se parece, se dice, pero no se marca. Lo que elijas se revisa con las condiciones 2 a 5: elegir a mano no salta ninguna. Dos campos de origen no pueden ir al mismo destino. La elección vale solo para esa copia y no renombra nada.

**Es distinto de no repetir nombres.** Dentro de un mismo archivo, «Límite» y «Limite» siguen siendo el mismo nombre y no caben los dos (RN‑66), aunque «Año» y «Ano» sí, como con las claves (§8.4.2). Para no repetir, un acento no basta para distinguir; para copiar, un acento sí basta para dudar. Las dos reglas se van al lado seguro.

Los decimales del destino solo cambian cómo se ve; el número pasa completo. Los calculados no llevan valor: se calculan en el destino con sus datos.

**La vista previa dice uno por uno qué campos no pasan** y por cuál de las cinco razones, con cuántos recursos afecta. El recurso se puede copiar sin ellos o se cancela.

### 4.7 Pegar valores desde Excel

Es la misma ventana del pegado de recursos, con sus reglas ya aprobadas (RN‑07 a RN‑07e), que no cambian. **No es la Liga Office ni un vínculo con Excel:** se pega una vez y los dos quedan separados. Para los campos, todo esto es [P] aprobado, menos lo que cita al manual:

1. **La vista previa sale siempre.** Enseña cada columna con su destino, y el destino se puede cambiar. Enseña también el valor final que se va a guardar. Nada se aplica hasta que presionas Pegar.
2. **El encabezado solo sugiere.** Si coincide sin duda con el nombre de un campo (sección 4.6), con o sin su moneda, lo propone. No evita la revisión. «Limite» no propone «Límite»: queda en «Elija qué es».
3. **Sin encabezado, el orden de la vista solo sugiere** a qué columna va cada una [D, pág. 60, el orden]. Si alguna iría a un campo personalizado, Pegar queda apagado hasta que confirmes los destinos.
4. **«Precio» no se adivina.** Si tienes un campo que se llama igual que un encabezado de costo, como «Precio» o «Importe», la columna queda en «Elija qué es» con las dos opciones a la vista: el costo del recurso con su moneda, o tu campo. Un campo nunca llena un costo por su cuenta, ni al revés.
5. **Cada valor se revisa como en la ficha:** tipo, longitud, fecha, sí/no, porcentaje y moneda. Un texto de 257 en un campo de 256 no entra ni se recorta, y si el recurso ya tenía un valor antiguo, ese se queda como estaba (sección 4.2). Un porcentaje que se puede leer de dos formas lo eliges tú, celda por celda (sección 4.3). «1,250 USD» no entra en un campo en MXN. Un «$» solo no dice la moneda: si el encabezado tampoco la dice, se confirma antes.
6. **Números y configuración regional.** Se leen como en México: 1,234.50. Si en una columna aparece algo que solo puede ser de otra región, como 1.234,50 o 12,5, **se detiene la columna completa** y se dice, porque los demás números también podrían leerse mal.
7. **Una fecha ambigua la eliges tú.** Las reglas están abajo. Mientras quede una sin resolver, **Pegar está apagado para todo el bloque.**
8. **Una celda vacía no borra** (D‑121). Para borrar un valor se hace en la ficha o en la celda.
9. **No se pega en un calculado, no se crean campos y no se pegan documentos.** Una columna así se enseña como «(no usar)» y se dice por qué.
10. **Nada queda a medias sin decirlo.** Un renglón con un dato malo se rechaza completo, también su costo. Antes de aplicar se ve cuántos entran y cuáles no; el botón dice «Pegar 48 de 50» y al terminar queda la lista. Se puede cancelar y corregir en Excel.
11. **Un solo Ctrl+Z** regresa todo lo pegado, con las fechas que elegiste.

**Fechas en un campo personalizado:**

| Llega | Cuántas lecturas tiene | Qué pasa |
|---|---|---|
| `2026-02-01` | Una: 1 de febrero | Se valida normal |
| `25/01/2026` | Una: 25 de enero | Se valida normal |
| `01/25/2026` | Una: 25 de enero | Se valida normal, y la vista previa la enseña con el mes en letra |
| `05/05/2026` | Las dos dan 5 de mayo | Se valida normal |
| **`01/02/2026`** | **Dos: 1 de febrero o 2 de enero** | **Ambigua. No se aplica nada hasta que elijas** |
| `31/04/2026`, `01/02/26`, `46054` | Ninguna segura: no existe, el año no está completo o no dice que es fecha | Se rechaza en su renglón, con su motivo |

- **Cómo se elige.** Cada fecha ambigua enseña sus dos lecturas con el mes en letra, sin nada marcado. Eliges una por una, o con un botón para todas las ambiguas de esa columna: «Son día/mes» o «Son mes/día». Después puedes cambiar cualquiera.
- **No se deduce por lo demás.** Que otra fecha de la columna sea 25/01/2026, que Windows esté en español o que el encabezado diga «Fecha» no resuelve 01/02/2026. Si la columna mezcla los dos órdenes, además se avisa.
- **Si no quieres resolverlas,** puedes poner la columna en «(no usar)» o cancelar. Cancelar no cambia nada.
- **Al cambiar el destino** de la columna, lo elegido se borra y se vuelve a revisar. No se recuerda para la siguiente vez.
- **«Fecha» y «Fecha del precio» del recurso no entran en esta regla:** siguen como se aprobaron en M1.2.4, en día/mes/año (21F).

### 4.8 Dónde se definen los campos y qué columnas se ven

- **Tres lugares, sin mezclarse:** en una obra, la vista Campos tiene la parte de la hoja y la de los catálogos; en una biblioteca, solo la de catálogos. Un campo de la hoja nunca sale en un catálogo, ni al revés.
- **El alcance está a la vista.** La lista de campos de catálogo tiene la columna **Alcance**, que dice «Todos los recursos» o el nombre de la naturaleza. Al crear uno se elige, sin nada marcado. Sale también al pasar el ratón por el encabezado de su columna. Son los dos alcances de RN‑64; no se agrega ninguno.
- **Qué columnas se ven:** en «Todos», las de los campos para todos los recursos. En cada catálogo, esas y las suyas. Un campo de Materiales no sale en ningún otro catálogo, tampoco en la lista para elegir columnas, en los filtros ni en la ficha de otra naturaleza.
- **«Documentos adjuntos»** se filtra por con y sin documentos.

### 4.9 Qué se puede editar según el estado del recurso

Usa los tres estados que ya existen (diseño, §4.5): activo, inactivo y homologado. No se agrega ninguno. Que los documentos y campos sigan esa regla es [P] aprobado, detalle 12. «Editar» quiere decir tres cosas: cambiar los valores de los campos personalizados, agregar o quitar documentos, y cambiar la descripción de uno.

| Recurso | Estado en el archivo | Sus campos y documentos |
|---|---|---|
| **El sustituido** en una homologación | `homologado`, y apunta al que lo sustituye | Solo se consultan: se ven los valores, y un documento se abre o se guarda como copia. No se agrega, quita ni cambia nada |
| **El que se queda** (destino) | El que tenía. La homologación no se lo cambia | Se editan. No recibe los del sustituido (detalle 24) |
| **El sustituido, después de revertir** | Vuelve al que tenía antes: `activo` o `inactivo` (RN‑54) | **Se editan otra vez,** y son los mismos que tenía, byte por byte. La consulta sola termina al revertir |
| **Inactivo** | `inactivo` | Se editan, como su ficha |

En pantalla, un homologado dice por qué no se edita y quién lo sustituye. Si deshaces una reversión, vuelve a ser homologado y a solo consultarse. Editar en lote varios recursos se salta los homologados y lo dice.

## 5. Huecos entre el diseño y el programa

Los encontré en el código y con pruebas en una copia aparte.

| Lo que encontré | Qué se hace |
|---|---|
| **La obra carga todos sus documentos en memoria.** Con 300 MB, abrirla pasó de 11 a 338 MB de memoria. Además, F5 lee completas las otras obras y bibliotecas donde busca | Cada documento se lee solo cuando se abre, se copia o se respalda (D‑055) |
| **El respaldo detiene la ventana.** El .zip de esa obra tardó 11 segundos y usó unos 300 MB más de memoria | Detalle 29 |
| **Lo quitado sigue adentro.** Quité los 300 MB y guardé: el archivo pesaba lo mismo y encontré los 20 pedazos que busqué. En el archivo nuevo de «Guardar como» no estaban. Un respaldo .zip sí se los puede llevar | Se dice con claridad y no se promete un borrado seguro (sección 3.1) |
| **Las reglas internas aceptan nombres peligrosos,** como `..\..\x.exe` o `CON.pdf` | Se revisan al agregar y otra vez al abrir, por si el archivo viene de otro programa |
| **La huella no se comprueba.** Cambié el contenido de un documento con otro programa y la obra abrió sin aviso | Se comprueba al abrirlo, copiarlo y restaurarlo (RN‑57 y RN‑63) |
| **Un campo acepta una fórmula sin sentido** y el nombre de un dato fijo | Se rechaza al crearlo (RN‑65 y RN‑66). Si ya viene así en un archivo, detalle 30 |
| **Las columnas de las listas son fijas** | Se agregan las de campos. Se guardan con la obra, en la tabla que ya existe (D‑118) |
| **El nombre de un campo de catálogo acepta corchetes, saltos de línea y palabras reservadas** | Se rechaza al crearlo (sección 4.5.1). Si ya viene así en un archivo, se conserva, se avisa y se puede renombrar (detalle 30) |
| **Una columna de números tuya podría confundirse con un precio** al pegar en otra lista lo que copiaste | Nunca se adivina (sección 4.7, reglas 1 a 7). El pegado fue donde más fallas hubo en M1.2.4 |
| **La copia de un recurso con otra clave** (arrastrándolo) no lleva documentos (D‑122) | Se queda igual. Sus campos sí se copian, como hoy |
| **Dos ventanas de NEODAPUS abiertas** usarían carpetas temporales parecidas | Cada una tiene la suya. Al iniciar no se borra la de otra que siga abierta |

## 6. Formato de los archivos

Estas reglas de compatibilidad son de NEODAPUS. No describen a OPUS.

**Con la decisión 1a o 1b hay un solo cambio:** obra del 8 al 9 y biblioteca del 3 al 4. Las dos hacen el mismo cambio de número; la 1b agrega más columnas a la tabla de campos: descripción, comentario, longitud, formato y moneda. No toca recursos, precios, historial, la hoja ni los campos de la hoja.

| Situación | Qué pasa |
|---|---|
| M1.2.8 abre una obra 1 a 8 o una biblioteca 1 a 3 | Abre, con el mismo costo al centavo. **Abrir no cambia el archivo** (§8.5) |
| La guardas con M1.2.8 | Pasa al formato 9 o 4 y conserva su identidad. Desde ahí las versiones anteriores ya no la abren. Conviene respaldar antes, y la entrega lo va a decir |
| El guardado se corta o falla | Queda como estaba, en su formato anterior (abajo) |
| M1.2.7 o anterior abre un archivo ya guardado con M1.2.8 | Lo rechaza, dice que es de una versión más nueva y no lo toca |
| M1.2.7 busca con F5 en una biblioteca ya guardada con M1.2.8 | Tampoco la abre. Si usas dos computadoras, actualiza las dos antes de guardar la biblioteca |
| Un campo de texto que ya venía en el archivo | Toma la longitud máxima, 2 000. Un valor más largo que eso, que solo pudo llegar con otro programa, se conserva completo y se avisa (sección 4.2) |
| Un campo de número que ya venía | Queda como Numérico, sin moneda. No se adivina si guarda dinero |

**Cómo se hace el cambio.** Son las reglas que ya tuvieron las migraciones 5 a 6 y 7 a 8 (§8.5):

1. **Al abrir** se trabaja en memoria. El archivo no se escribe: sus bytes son los mismos.
2. **Al guardar** la primera vez, todo va en una sola transacción de SQLite: comprobar que el archivo sea exactamente del formato anterior, agregar las columnas, llenar los valores iniciales, comprobar el resultado y anotar el número nuevo.
3. **Si algo falla en cualquier punto,** la transacción se revierte completa. El archivo queda en el formato que tenía, con todos sus datos, y lo sigue abriendo M1.2.7. No hay un estado intermedio.
4. **Si el guardado se interrumpe,** SQLite regresa la última versión completa al volver a abrir. D‑037 lo probó con un programa terminado de golpe, no con un corte de luz.
5. **«Guardar como»** arma y comprueba un archivo aparte antes de ponerle su nombre. Si falla, no queda un archivo de destino a medias y el original no se toca.

**Las columnas nuevas no rechazan por sí solas** una longitud o un formato inválido. Los revisa el programa, para poder abrir la obra y avisar (detalle 30).

**Cómo se interrumpe en CM‑04.** Un archivo de SQLite a medio guardar son dos archivos: la obra y su diario, que se llama igual y termina en `-journal`. Con copias de momentos distintos la prueba no diría nada. Por eso:

1. **Qué diario se usa.** NEODAPUS no cambia el modo de SQLite: trabaja con el normal, el diario de reversión que se borra al confirmar (`journal_mode = DELETE`). No usa WAL. La prueba pregunta el modo antes de empezar, y si no es ese, se detiene y falla en vez de suponerlo.
2. **Quién guarda.** Un proceso aparte, el único que tiene abierto el archivo para escribir. Trabaja con la memoria mínima de SQLite, para que de verdad escriba en el disco antes de confirmar, como en la prueba de D‑037.
3. **Dónde se detiene.** En uno de los cinco momentos de CM‑04, siempre entre dos instrucciones de SQLite y nunca a la mitad de una escritura. Ahí avisa y espera. Mientras espera, nadie escribe.
4. **Manera 1, terminado de golpe:** se termina ese proceso y se abren los archivos que dejó.
5. **Manera 2, pérdida de energía simulada:** con el proceso detenido se copian a otra carpeta, con sus mismos nombres, la obra y su diario si existe. Se anotan el tamaño y la huella de cada uno antes y después de copiar. Si alguno cambió, la captura no sirve y la prueba falla. Después se termina el proceso y se abre **solo la copia,** sin nada de la memoria ni de los bloqueos del original.
6. **Qué se revisa.** El programa aparte de CM‑01 compara todo, y se comprueba que no queden diario ni temporales después de abrir.

En bibliotecas es igual, con `.neodapuslib` y su diario.

**Qué no demuestra la manera 2.** No es un corte de luz. La copia tiene lo que el sistema ya recibió, y un corte real puede perder escrituras que el disco todavía no terminaba. NEODAPUS no tiene una forma automática de probar eso y este plan no la inventa. Queda como comprobación a mano, aparte, y no se cuenta como cubierta. La manera de recuperarse no cambia: es la de SQLite, ya aprobada (RN‑72 y D‑037).

Los casos CM‑01 a CM‑06 de la sección 8 lo prueban. En esta revisión **no se ejecutó ninguna migración**.

**No hay ruta de regreso.** NEODAPUS no guarda en un formato anterior, y este plan no lo propone. La única forma de volver a M1.2.7 es un respaldo hecho antes de guardar con M1.2.8, sin lo que se haya capturado después.

**Con la decisión 1c no cambia.** M1.2.7 puede abrir la obra y conserva documentos y campos, aunque los carga todos en memoria y no los enseña. Lo probé con las columnas nuevas guardadas: abre, avisa que el acomodo de columnas está dañado y enseña las iniciales. No se pierde ningún dato. Aun así, no conviene editarla ahí, porque no tiene los candados nuevos.

En los dos casos, la versión que se anota en los archivos pasa a `0.1.0-m1.2.8` (D‑137).

## 7. Medición antes de fijar límites

Los 25 y 300 MB ya están aprobados. **El tiempo y la memoria no tienen límite todavía, y este plan no los propone.** Se mide el programa real y tú decides.

Esto medí hoy en M1.2.7, en una computadora virtual con Linux, 4 núcleos y 15 GB, una sola vez y sin la ventana. Solo sirve para saber dónde está el problema:

| Con 500 recursos | Sin documentos | 12 documentos de 25 MB |
|---|---|---|
| Abrir la obra | 0.02 s | 0.3 s |
| Memoria al abrirla | 11 MB | 338 MB |
| Guardar un cambio de texto | menos de 0.01 s | 0.01 s |
| Guardar cuando otra sesión cambió el archivo | 0.02 s | 0.2 s |
| Respaldar en .zip | 0.06 s | 11 s |
| Restaurar el .zip | 0.02 s | 0.7 s |

En un disco lento, una memoria USB o OneDrive será más. Calcular la huella de los 300 MB tomó 0.2 segundos.

**Qué se va a medir en el paso 3,** en la CI de Linux y Windows con el ejecutable optimizado, cinco veces cada caso:

- **Tamaños:** sin documentos, 50 y 300 MB. En pocos archivos grandes y en muchos chicos.
- **Tiempos:** abrir la obra, agregar y abrir un documento de 25 MB, guardar, «Guardar como», copiar a la biblioteca, respaldar y restaurar.
- **La pausa más larga de la ventana** mientras trabaja, y cuánto tarda en cancelar.
- **La memoria más alta** en cada caso.
- **50 000 recursos con diez campos,** dos de ellos calculados: abrir, ordenar, filtrar y deslizar la lista. Esta parte se mide en el paso 6, cuando existan los campos.

Te presento todos los tiempos con una propuesta para cada límite, y me detengo hasta que decidas. Desde entonces la CI los exige. Siguen vigentes los límites de duplicados (D‑164) y las 200 milésimas de F5.

**Medido y decidido el 28/12/2026 (D‑179).** Todos los tiempos están en `MEDICION_M1.2.8.md`. Aprobaste ocho límites, para lo peor de todas las cargas, hasta 300 MB:

| Qué se limita | Límite |
|---|---|
| Abrir la obra | 2 s |
| Agregar, abrir o guardar un documento de 25 MB | 10 s |
| Guardar un cambio de texto | 0.5 s |
| «Guardar como», copiar a una biblioteca o restaurar | 15 s |
| Respaldar en .zip | 30 s |
| La pausa más larga de la ventana | 0.5 s |
| Detener una tarea | 1 s |
| La memoria más alta | 500 MB |

**Los campos se midieron en el paso 6,** con 50 000 materiales. Aprobaste tres límites (D‑188): 3 s para abrir la obra, 2 s para guardar y 0.5 s para ordenar, filtrar, agrupar, deslizar o cambiar un valor. Después agregaste 6 s para guardar cuando cambian los 50 000 materiales de golpe (D‑191).

## 8. Casos que intentan romperlo

Se escriben antes que el programa. Un segundo cálculo independiente lee el archivo guardado por su cuenta y compara documentos byte por byte, valores, precios y total. Se pondrán errores a propósito: si uno pasa sin que falle una prueba, falta una prueba. **Ninguno está programado ni se ha ejecutado,** porque nada está construido: son especificaciones. Las fallas provocadas existen solo para los pasos del guardado (`fault.rs`, desde M1.2.1); faltan las de leer un documento y las de escribir una copia. Tampoco existe el programa aparte que compara. Se harían en el paso 1.

Los **casos críticos** llevan clave y dicen con qué se prepara, qué se hace, qué debe salir, qué queda al cerrar y abrir, y si se deshace. Un caso cuenta como cubierto solo cuando su prueba comprueba el resultado escrito aquí, no cuando toca el tema. «Igual» en la quinta columna quiere decir que al guardar, cerrar y abrir el resultado es el mismo.

**Cuándo falla un caso:** si algo de lo escrito en resultado, persistencia o deshacer no se cumple, o si cambia un dato o un archivo que el caso no dijo que cambiaría. No hay casos «casi» aprobados. Los subescenarios de la sección 8.7 completan a su caso y llevan su clave con una letra; no son casos aparte.

### 8.1 Campos y fórmulas

| Caso | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Deshacer |
|---|---|---|---|---|---|
| **CF‑01** Reservados | Obra sin campos | Crear «costo_base», «Costo Final», «Índice 1», «Redondear» y «Clave» | Se rechazan los cinco, cada uno con su motivo. No se crea ninguno | Sigue sin campos | No hay nada que deshacer |
| **CF‑02** Choque entre dato y campo | Archivo hecho con otro programa: un material con peso 2 y un campo llamado «peso» con 5 | Abrir. Crear un calculado con `peso` y otro con `[peso]` | Abre y avisa el nombre reservado. `peso` da 2. `[peso]` no se acepta y pide renombrar el campo. Nunca da 5 | El campo y su 5 siguen ahí | El calculado creado se quita con Ctrl+Z |
| **CF‑03** Acentos y parecidos | Campos «Límite» = 10, «Año» = 20 y «Ano» = 5 | `[Límite] + [Año] - [Ano]`; luego `[Limite]`; luego crear un campo «Limite» | Da 25. `[Limite]` no se acepta y sugiere «Límite». «Limite» se rechaza por repetido | Da 25 | Cada paso aceptado, con un Ctrl+Z |
| **CF‑04** Referencias que no existen | Campo «Calibre» en Materiales | `[Calibr] * 2`; `Calibre * 2`; `costo_total`; y `[Calibre]` en un calculado para «Todos» | Las cuatro se rechazan con el nombre y su posición. La segunda dice «escriba [Calibre]» y la cuarta, que solo existe en Materiales | No se guardó ninguna | No hay nada que deshacer |
| **CF‑05** Referencia ambigua | Archivo de M1.2.7 con «Calibre» en Todos y «calibre» en Materiales, valores 1 y 2 | Abrir y crear `[Calibre] * 10` en Materiales. Renombrar uno y repetir | Primero no se acepta y dice que hay dos. Nunca da 10 ni 20. Después de renombrar usa el que conservó el nombre | Igual. Los valores 1 y 2 no cambiaron | El renombrado y el calculado, cada uno con un Ctrl+Z. Ver CF‑05a |
| **CF‑06** Renombrar con varias fórmulas | «Flete» = 10, «Flete extra» = 3 y «Fletes» = 50. Tres calculados: `[Flete]*2`, `[ flete ] + [Flete extra]` y `[Fletes] - [Flete]` | Renombrar «Flete» a «Acarreo» | Las tres citan `[Acarreo]`. «Flete extra» y «Fletes» no se tocan. Dan 20, 13 y 40, igual que antes | Igual, y cada referencia da un solo campo | Ver CF‑07 |
| **CF‑07** Deshacer el renombrado | CF‑06 terminado | Ctrl+Z, Ctrl+Y, guardar, Ctrl+Z | El nombre y las tres fórmulas regresan como se escribieron, también `[ flete ]`. Dan 20, 13 y 40 en cada paso | Lo que estaba al guardar, sin referencias rotas | Un solo paso para nombre y fórmulas |
| **CF‑08** Renombrar que no cabe | Dos calculados que usan «A»; uno mide 499 caracteres | Renombrar «A» a un nombre de 40 | Se rechaza todo y dice cuál fórmula no cabe. No cambian el nombre ni ninguna de las dos | Como al principio | No hay nada que deshacer |
| **CF‑09** Eliminar un campo usado | «Calibre» con 5 000 valores y dos calculados que lo usan | Eliminar «Calibre». Después eliminar los dos calculados, y otra vez «Calibre» | Primero se bloquea y nombra los dos. Después dice que hay 5 000 valores, confirma y se elimina | No están el campo ni sus valores | Cada Ctrl+Z regresa un paso, con los 5 000 valores y las fórmulas |
| **CF‑10** Cambiar tipo con valores | Cinco campos sin fórmulas que los usen, cada uno en su recurso: (a) texto «12»; (b) número 0; (c) sí/no en No; (d) número con formato Moneda en $0.00; (e) texto sin capturar | Cambiar el tipo de cada uno por separado: a y e a número; b, c y d a texto. Después quitar el valor de a y repetir | a, b, c y d se bloquean, cada uno con la clave de su recurso. Ninguno se convierte: siguen «12», 0, No y $0.00. e sí cambia. a cambia solo cuando ya no tiene valor | b, c y d con su tipo y su valor originales; a y e, número y sin valor. El segundo cálculo distingue 0, No y $0.00 de vacío | Un Ctrl+Z por cada cambio aceptado. Un bloqueo no agrega pasos |
| **CF‑11** Cambiar tipo de un campo usado | Campo de número sin valores, usado por un calculado | Cambiarlo a texto | Se bloquea y nombra el calculado | Sin cambio | No hay nada que deshacer |
| **CF‑12** Visibilidad en las ocho naturalezas | Un campo para «Todos» y uno propio en cada una: Materiales, Mano de obra, Herramientas, Equipo, Auxiliares, Matrices, Fletes y Trabajos | Abrir «Todos» y los ocho catálogos. Ver columnas, lista para elegir columnas, filtros y ficha | «Todos» enseña solo el global. Cada catálogo, el global y el suyo. En ninguno sale el de otra naturaleza: 56 combinaciones revisadas | Igual | No aplica |

### 8.2 Pegar desde Excel

| Caso | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Deshacer |
|---|---|---|---|---|---|
| **CE‑01** Fecha ambigua | Un campo de fecha y uno de texto. Tres renglones con clave, y sus fechas: 01/02/2026, 25/01/2026 y 2026‑03‑04 | Pegar, y ver la vista previa | Solo la primera está sin resolver y enseña «1 de febrero de 2026» y «2 de enero de 2026», sin marcar. Pegar está apagado. La segunda no la resuelve | No se ha guardado nada | Ctrl+Z no gana pasos |
| **CE‑02** Elegir la lectura | CE‑01 en pantalla | Elegir «2 de enero de 2026» y presionar Pegar | La vista previa enseña ese valor antes de aplicar. Entran 2 de enero, 25 de enero y 4 de marzo | Se lee 2026‑01‑02 en el archivo | Un solo Ctrl+Z quita las tres |
| **CE‑03** No resolver | CE‑01 en pantalla | Cancelar. Repetir y poner la columna en «(no usar)» | Al cancelar no cambia nada. En la segunda, entran las demás columnas y ninguna fecha | Igual | Al cancelar, ningún paso nuevo |
| **CE‑04** Muchas fechas | 40 ambiguas, 05/05/2026, 01/25/2026, 31/04/2026 y 01/02/26 | «Son mes/día» para la columna; cambiar una a mano; pegar | 05/05 y 01/25 no preguntan. Las 40 siguen lo elegido, menos la cambiada. Las dos últimas se rechazan con su motivo | Las 42 fechas, comparadas una por una | Un solo Ctrl+Z |
| **CE‑05** Pegado completo | 50 renglones con clave, costo en MXN y tres campos: texto, porcentaje con su signo y fecha de una sola lectura. Los porcentajes sin signo, en CE‑05a a CE‑05e | Pegar y deshacer | Entran 50 costos y 150 valores. Al deshacer no queda ninguno y vuelven los anteriores | Igual en los dos casos | Un solo Ctrl+Z regresa costos y campos |
| **CE‑06** Encabezados engañosos | Campos «Precio» (USD), «Límite» (número) y «Calibre» (número). Hoja con «Precio», «Limite» y un «Calibre» que trae importes con «$». Repetir sin encabezados | Pegar | «Precio» y «Limite» quedan en «Elija qué es». «Calibre» se propone y sus valores se rechazan por tipo. Sin encabezados, Pegar está apagado hasta confirmar destinos. Ningún costo cambia sin elegirlo | Solo lo elegido | Un solo Ctrl+Z |
| **CE‑07** Lo de los costos y las fechas del recurso no cambia | La misma hoja de recursos sin columnas de campos, en M1.2.7 y en M1.2.8 | Pegar en las dos, con «Fecha» y «Fecha del precio» en 01/02/2026 | La misma vista previa, las mismas preguntas y los mismos datos. Las dos fechas entran como 1 de febrero, sin preguntar, y se ven con el mes en letra (21F) | Los mismos precios, monedas y fechas | Un solo Ctrl+Z en las dos |

### 8.3 Importar definiciones y copiar valores

| Caso | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Deshacer |
|---|---|---|---|---|---|
| **CT‑01** «Año» y «Ano» | Origen: «Año» = 2026 en tres recursos. Destino: «Ano», número, vacío | Copiar los tres sin tocar nada. Repetir y elegir «Ano» como destino | Primero no pasa ningún valor y dice por qué. Al elegirlo, pasan los tres | Igual. El campo se sigue llamando «Ano» | Un solo Ctrl+Z por copia |
| **CT‑02** Coincide sin duda o no | Origen: «CALIBRE» y «Límite». Destino: «Calibre» y «Limite» | Copiar | «CALIBRE» pasa solo. «Límite» no pasa y pide elegir | Igual | Un solo Ctrl+Z |
| **CT‑03** Tipo incompatible | Origen: «Calibre» texto «12». Destino: «Calibre» número | Copiar; luego elegirlo a mano | No pasa en ninguna de las dos y dice que es otro tipo | El destino, vacío | No hay valor que deshacer |
| **CT‑04** No cabe | Texto de 60 caracteres y otro de 50. Destino con longitud 50 | Copiar los dos | Pasa el de 50. El de 60 se nombra con las dos medidas y no se recorta | Un valor completo, ninguno cortado | Un solo Ctrl+Z. Las demás medidas, en CT‑04a a CT‑04e |
| **CT‑05** Monedas distintas | «Flete» en USD y en el destino en MXN | Copiar | No pasa ni se convierte. Se dicen las dos monedas | El destino, vacío y en MXN | No hay valor que deshacer |
| **CT‑06** Crear la definición que falta | «Norma» en el origen, que no existe en el destino | Copiar sin importar. Repetir con «Importar definiciones…», marcar «Norma» y confirmar | Primero el recurso llega sin ese valor y el destino no gana campos. Después se crea «Norma» igual que en el origen y entonces pasa el valor | Igual | Dos pasos: uno quita lo copiado y otro la definición |
| **CT‑07** Copiar no cambia campos | Diez campos en cada lado, con diferencias de nombre, tipo, formato, moneda y longitud | Copiar en los tres sentidos: de otra obra, de la biblioteca y hacia ella | Pasan solo los que cumplen. Las definiciones del destino son idénticas antes y después | Definiciones idénticas | Un Ctrl+Z en la obra. Lo enviado a la biblioteca se corrige allá |

### 8.4 Documentos

| Caso | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Deshacer |
|---|---|---|---|---|---|
| **CA‑01** Repetido idéntico | Un recurso con «ficha.pdf» | Agregar los mismos bytes con otro nombre | Se comparan byte por byte, se dice cuál ya está y no se agrega | Un documento | Ningún paso nuevo |
| **CA‑02** Mismo nombre, otro contenido | «ficha.pdf» | Agregar otra «ficha.pdf» distinta | Entran las dos, con aviso. Ninguna reemplaza a la otra | Dos, cada una con sus bytes | Ctrl+Z quita solo la segunda |
| **CA‑03** Huella que no coincide | Cambiar bytes sin cambiar el tamaño, con otro programa | Abrir la obra, abrir el documento, respaldar y restaurar | La obra abre. El documento no, con el mensaje del caso C, que no dice quién lo cambió. El respaldo se hace y también lo nombra | Los demás documentos, precios y total, idénticos | No aplica |
| **CA‑04** Sin contenido | Borrar solo el contenido, con otro programa | Abrir la obra | No abre, con el mensaje del caso A. El archivo no cambia ni un byte | Sigue sin abrir. Un respaldo anterior sí abre | No aplica |
| **CA‑05** Otro tamaño (18B) | Obra con tres documentos en dos recursos. Con otro programa, dejar más corto el contenido de uno y más largo el de otro. Anotar bytes, huella, tamaño, nombre y fecha de los tres | Abrir la obra, abrir los tres, respaldar y restaurar. Después, CA‑05a a CA‑05d | La obra abre y nombra los dos, con las dos medidas de cada uno y el mensaje del caso B, sin decir quién los cambió. Esos dos no se abren; el tercero sí. No se dice que falten ni que no se pudieron leer. El respaldo se hace y los nombra como alterados | Lo mismo cada vez. Abrir no cambia el archivo ni corrige el tamaño anotado. Precios y total, idénticos | No aplica |
| **CA‑06** Error de lectura | Obra abierta con cuatro documentos sanos y precios. Una falla provocada por la prueba, que siempre ocurre en el mismo punto: el sistema da error al leer el contenido de uno. Desconectar una USB es solo una comprobación a mano, aparte | Abrir ese documento, abrir otro, quitar la falla y repetir | La obra sigue abierta. El documento no se abre y se dice que no se pudo leer: no dice sin contenido, ni otro tamaño, ni alterado (CA‑03, CA‑04 y CA‑05 dan otros mensajes). El otro abre. Sin la falla, abre el primero. No queda copia temporal de lo que se alcanzó a leer | El archivo es idéntico byte por byte, y los datos también | Ningún paso nuevo |
| **CA‑07** Documento de una cotización aplicada | Cotización con tres renglones, su PDF, y los tres precios aplicados. Anotar precios, importes, proveedor, renglones e historial | Quitar el PDF y confirmar | La confirmación nombra los tres recursos con su precio y su fecha. Solo falta el PDF. Todo lo anotado queda idéntico, y el historial sigue llevando a la cotización | Todo lo anotado, idéntico, leído por el segundo cálculo | Ctrl+Z regresa el PDF, byte por byte, y nada más |
| **CA‑08** «Guardar como» y respaldo sin poder leer | Obra con tres documentos y cambios sin guardar, y un archivo anterior con el nombre de destino. La falla provocada ocurre a la mitad del contenido del segundo | «Guardar como» sobre ese nombre y sobre uno libre. Después, respaldo .zip sobre uno que ya existe y sobre uno libre | Las cuatro se cancelan completas y dicen qué documento falló. El original y los dos archivos anteriores quedan idénticos byte por byte. En los nombres libres no aparece nada. No hay temporales ni datos a medias, y ningún .zip incompleto se enseña como respaldo | El original abre igual. El .zip anterior se restaura completo | La sesión conserva sus cambios sin guardar. Sin la falla, las cuatro terminan |
| **CA‑09** Copiar sin necesitar el documento | Recurso con un documento que no se puede leer, con el error simulado | Copiarlo con la casilla sin marcar; luego marcada | Sin marcar, se copia. Marcada, se cancela completa y dice cuál es | Primero el recurso sin documentos. Después, nada más | Un Ctrl+Z para la primera |
| **CA‑10** Codificación de los textos | CSV en UTF‑8, en Windows‑1252 y en UTF‑16; uno con el byte 81; uno en la página 850 que cabe en 1252; DXF que declara `ANSI_1252` y otro `ANSI_932`; DXF binario; un CSV con un byte nulo | Agregar cada uno y sacar una copia de los que entren | Entran los dos primeros, el de la página 850 y el DXF `ANSI_1252`; los tres últimos de esos, como «no confirmada». Los demás se rechazan con su motivo. Cada copia es idéntica al archivo elegido | Los mismos bytes y la misma huella | Ctrl+Z quita cada uno |
| **CA‑11** Homologado, inactivo y revertido | Dos materiales, cada uno con un documento y un valor. Uno estaba inactivo | Homologar el inactivo en el otro; intentar editar los dos; revertir; volver a intentar | El sustituido solo se consulta: su documento abre y nada se agrega, quita ni cambia. El que se queda se edita. Al revertir, el primero vuelve a inactivo y se edita | Igual en cada etapa. Documentos byte por byte | Deshacer la reversión lo regresa a solo consulta |
| **CA‑12** Descripción | Un documento sin descripción. Anotar sus bytes, su SHA‑256, su nombre, su tamaño y su fecha | Ponerle 256 puntos de código, con acentos y un emoji; intentar 257; intentar un salto de línea; editarla; borrarla; Ctrl+Z hasta el principio y Ctrl+Y hasta el final; guardar | Entra la de 256. La de 257 y la del salto se rechazan completas, sin recortar, y queda la anterior. Cada Ctrl+Z y Ctrl+Y da la descripción que toca. Lo anotado del documento no cambia en ningún paso | La última descripción aceptada. Bytes, SHA‑256, nombre, tamaño y fecha, idénticos | Un paso por cada cambio aceptado: poner, editar y borrar |

### 8.5 Cambio de formato

| Caso | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Deshacer |
|---|---|---|---|---|---|
| **CM‑01** Obra 8 a 9 | Obra de M1.2.7 con todo lo que puede llevar: recursos de las ocho naturalezas, activos, inactivos y homologados; costos, historial, proveedores, cotizaciones aplicadas y sin aplicar; campos y valores de cada tipo; documentos de los tres dueños; columnas acomodadas. Un programa aparte la lee y anota todo | Abrir, guardar un cambio, cerrar. El programa aparte lee la obra 9 y compara dato por dato | Abrir no cambia el archivo. Al guardar pasa a 9. **Son iguales antes y después:** identidad de la obra y de cada recurso, claves, unidades, estados, costos, historial, proveedores, cotizaciones, campos, valores, fichas de documentos, contenido byte por byte, huellas, relaciones, homologaciones y columnas. Solo difieren el cambio hecho, el número de formato, la versión anotada y las columnas nuevas con su valor inicial. El costo directo igual no basta para pasar | Lo mismo al volver a abrir. M1.2.7 la rechaza sin tocarla | El cambio hecho, sí. El formato no regresa. Textos largos, en CM‑01a y CM‑01b |
| **CM‑02** Biblioteca 3 a 4 | Biblioteca de M1.2.7 con lo mismo | Lo mismo, y además enviarle un recurso desde una obra | Pasa a 4 en la misma transacción que el recurso, o ninguna de las dos cosas | Formato 4, misma identidad | El formato no regresa |
| **CM‑03** Falla a la mitad | CM‑01 y CM‑02 | Provocar un error en cada paso de la sección 6, uno a la vez, y con el disco lleno | Cada vez se revierte completa. El archivo sigue en 8 o en 3, con todos sus datos | Lo abre M1.2.7 y calcula igual | La sesión conserva el cambio sin guardar |
| **CM‑04** Interrupción durante el cambio de formato | Las obras y bibliotecas de CM‑01 y CM‑02, con documentos. El procedimiento de la sección 6, «Cómo se interrumpe en CM‑04» | Interrumpir en cinco momentos: antes de escribir, con las columnas nuevas ya agregadas, a la mitad de los valores, con todo escrito y sin confirmar, y justo después de confirmar. Cada uno de dos maneras: (1) **el programa se termina de golpe;** (2) **pérdida de energía simulada,** con una copia de la obra y su diario tomada del mismo instante | **En los cuatro primeros, al abrir hay un estado íntegro del formato 8. En el quinto, uno íntegro del 9** (en biblioteca, 3 y 4). Nunca uno mezclado, columnas o valores a medias, contenidos incompletos o sin su documento, ni referencias rotas. No se pierde nada de lo ya confirmado. No quedan diario ni temporales. **O se hizo todo, o no se hizo nada.** Lo revisa el programa aparte de CM‑01 | El mismo estado al cerrar y abrir otra vez. Si quedó en el anterior, guardar de nuevo lo termina | No aplica. La simulación no equivale a un corte de luz real, que es una prueba a mano, aparte |
| **CM‑05** El original no se toca | Copia de bytes de una obra 8 y una biblioteca 3 | Abrir, recorrer, buscar con F5 y cerrar sin guardar | Los archivos son idénticos byte por byte | Siguen en 8 y 3 | No aplica |
| **CM‑06** Sin destinos a medias | Obra 8 con documentos | «Guardar como» con error a la mitad, con disco lleno y cancelando; con el nombre libre y con uno ocupado | No aparece ningún archivo nuevo o el ocupado queda idéntico. No hay temporales. El original sigue en 8 | El original abre igual | La sesión conserva sus cambios |

### 8.6 Los demás casos

| Se intenta | Debe pasar |
|---|---|
| Un PDF de 25 MB exactos y uno con 1 byte más; llegar a 300 MB exactos y pasarse por 1 byte | Los exactos entran. Los otros se rechazan y se dice por cuánto se pasan |
| Un archivo que crece mientras se lee, uno de 0 bytes, uno bloqueado y uno de OneDrive sin descargar | Se rechaza con su motivo. No queda nada a medias |
| Un programa renombrado a .pdf; un DOCX con macros renombrado; un ZIP renombrado a .xlsx; un XLSX hecho para inflarse al abrirlo | Se rechazan. La revisión no descomprime sin límite |
| HEIC y DWG de varias versiones | Entran y se abren con su programa (decisión 5) |
| Nombres de 180 y de 181 puntos de código | El de 180 entra y el de 181 no. Los demás nombres están en CA‑02a y CA‑02b |
| Agregar, cerrar sin guardar y abrir | El documento no está y no queda copia temporal |
| Agregar, guardar, quitar, guardar, Ctrl+Z, rehacer, cerrar y abrir, en cualquier orden | Regresa el mismo documento, byte por byte |
| Quitar un documento, guardar y usar «Guardar como»; buscar su contenido en los dos archivos y en un .zip | En el archivo nuevo no aparece ningún pedazo. En el anterior y en el .zip puede aparecer, y ningún mensaje dice lo contrario |
| Cambiar con otro programa el nombre de un documento a uno peligroso | No se abre y se dice cuál. Lo demás funciona |
| «Guardar como» con el original cambiado por otra sesión | No se guarda a medias, se dice qué cambió y la sesión sigue abierta (D‑058) |
| Dos sesiones: una quita un documento y la otra lo abre o guarda | Se dice que otra sesión cambió el archivo. No se escribe nada (D‑058) |
| Corte de luz y disco lleno al guardar un documento grande, al respaldar y al copiar a la biblioteca | Quedan los datos del último guardado completo. No queda un .zip a medias |
| Respaldar y restaurar una obra y una biblioteca con documentos | Todos iguales byte por byte |
| Cerrar NEODAPUS con el PDF abierto; dos ventanas a la vez; reiniciar después de un corte | Se borra al iniciar. No se toca la carpeta de la otra ventana |
| Eliminar un recurso, proveedor o cotización con documentos, con la ventana y con otro programa | El recurso y el proveedor se desactivan. La cotización sin aplicar se elimina completa y se deshace completa (RN‑42) |
| Quitar el único documento de un recurso y eliminarlo | Se puede, si no tiene otra información relacionada (RN‑44) |
| Copiar un recurso con documentos cuando el destino ya va en 290 MB | La casilla empieza sin marcar. Al marcarla se avisa que no caben, antes de confirmar |
| Copiar un recurso con documentos sin tocar la casilla; marcarla, copiar y volver a abrir la ventana | No viaja ninguno y se ve cuántos son y cuánto pesan. La segunda vez empieza otra vez sin marcar |
| Abrir un documento desde un disco o una carpeta que no conserva la marca de internet | Se abre y no se dice que está protegido. El detalle está en CA‑06b |
| Copiar entre archivos donde el mismo número interno es otro campo u otro documento | Llega lo suyo, comparado uno por uno |
| Costo por kilo sin peso, con peso 0, sin precio, con error en el costo final, y en una herramienta porcentual | «Falta…» o «Error» con su motivo. Nunca un número inventado |
| Una fórmula que usa otro calculado o a sí misma; usar un campo en una fórmula de costo | Se rechaza |
| Convertir un recurso de naturaleza cuando tiene valores en campos propios | Se avisa lo que se pierde, y al deshacer regresan todos |
| Los ejemplos de la tabla de la sección 4.2 (acento separado, emojis y salto de línea) por captura, pegado, importación y copia | Miden lo mismo en las cuatro y en el archivo |
| Reducir la longitud a 50 con tres textos más largos | Se rechaza y dice cuáles tres recursos. No cambia ninguno |
| Porcentaje: copiar a Excel y regresar; 1250%; usarlo en una fórmula | Regresa el mismo valor. 1250% entra con su aviso. En la fórmula vale 12.5. Las columnas mixtas están en CE‑05a a CE‑05e |
| Campo en USD junto a un costo en MXN; cambiar la moneda de la obra; cambiar la del campo con valores; una fórmula con dos monedas | Ningún importe, precio ni total cambia. La del campo no se cambia. La fórmula advierte |
| Columna con 1.234,50 entre números buenos | Se detiene la columna completa y se dice |
| Pegar 50 renglones con dos malos, celdas vacías y una columna de un calculado | Dice «48 de 50» y cuáles dos no. Las vacías no borran. Un Ctrl+Z regresa los 48 |
| Importar una definición con el mismo nombre y otro formato o moneda | El campo que ya existe no se toca y se dice. No llega ningún valor |
| Homologar con documentos y campos en los dos; guardar, cerrar, abrir y revertir | La vista previa nombra lo que queda fuera. Al revertir, cada quien tiene lo suyo, byte por byte |
| Dos recursos con campos iguales y la misma cantidad de documentos | No salen como duplicados por eso. Se aclara que la cantidad no demuestra que sean los mismos |
| Dos documentos con la misma huella y contenido distinto, simulados en la prueba | Se comparan byte por byte y entran los dos |
| El mismo documento en dos recursos | Entra en los dos |
| Un valor de número que no se puede leer; un tipo de campo que no existe | Los dos impiden abrir, como hoy (D‑036). Una definición mal formada está en CF‑05a |
| Cancelar o cortar justo antes y justo después del momento de la sección 3.3, en las cuatro tareas | Antes: nada cambió y no quedan temporales. Después: está completo |
| Obras de los formatos 1 a 7 y bibliotecas 1 y 2; una del formato siguiente | Abren y calculan igual. La del futuro se rechaza |
| «THWN / 2», «THWN/ 2», «THWN /2», las tres con XHHW, contra THWN y THWN‑2; «THWN / 2/0»; «THHN / THWN‑2» | Las seis primeras se resaltan y no descartan. Las otras dos quedan como hoy |
| Cancelar en cualquier ventana antes de aplicar | No cambia nada y Ctrl+Z no gana pasos |

### 8.7 Subescenarios de los casos críticos

Completan un caso con las precisiones del cierre documental. Llevan la clave de su caso y una letra, y **no cambian la cuenta de 44**. Son especificaciones: ninguno está programado ni se ha ejecutado.

**Campos**

| Subescenario | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Falla si |
|---|---|---|---|---|---|
| **CF‑05a** Definición mal formada | Obra de formato 9 cambiada con otro programa. Cuatro campos con valores o fórmula, cada uno con un solo defecto: (a) fórmula `[Calibre] * (`; (b) nombre con un tabulador; (c) texto con longitud 0; (d) número con formato Moneda y sin código. Uno sano y otro de texto de 256 con un valor de 257 | Abrir, ver los seis, capturar en c y en el sano, corregir b, Ctrl+Z, guardar | La obra abre. Validación nombra los cuatro, cada uno con su motivo, y salen como «Error». Lo original se puede ver y sus valores se leen. En c no se captura; en el sano sí. b se corrige y Ctrl+Z regresa el nombre como venía. El campo de 256 **no** sale como «Error»: solo se avisa de su valor | Las cuatro definiciones y todos los valores, como vinieron | La obra no abre, una definición se corrige sola, se pierde un valor o el campo sano o el de 256 salen como «Error» |

**Pegar porcentajes**

| Subescenario | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Falla si |
|---|---|---|---|---|---|
| **CE‑05a** 12.5 y 0.125 | Campo Porcentaje vacío en dos recursos. Columna sin signos: 12.5 y 0.125 | Pegar y ver; elegir «fracción» en la segunda; aceptar. Repetir eligiendo «porcentaje» | Solo 0.125 queda por resolver, con «0.125%» y «12.5%» a la vista. Pegar está apagado. La primera vez entran 12.5% y 12.5%; la segunda, 12.5% y 0.125% | 12.5 y 12.5; después, 12.5 y 0.125 | El 12.5 cambia, sale 1250%, o se pega sin elegir |
| **CE‑05b** Con signo | `12.5%`, `0.125%` y `125%` | Pegar | No pregunta nada. Entran 12.5, 0.125 y 125, el último con aviso de más de 100% | Los mismos tres | Pregunta por alguno o lo multiplica |
| **CE‑05c** Mezcla | `12.5%`, 0.5, −0.25, 1, 0, 3 y «abc» | Elegir «fracción» en 0.5, «porcentaje» en −0.25 y usar el botón para lo que falta | Piden decisión 0.5, −0.25 y 1, y ninguna otra. El botón solo cambia el 1. 0 y 3 entran como 0% y 3%. «abc» se rechaza en su renglón. El botón de pegar dice 6 de 7 | Cada valor, el que enseñó la vista previa | Una elección cambia una celda ya resuelta o una que no se preguntó |
| **CE‑05d** Cancelar | CE‑05c con dos celdas resueltas y una por resolver | Cancelar. Repetir y poner la columna en «(no usar)» | Al cancelar no cambia nada. En la segunda entran las demás columnas y ningún porcentaje | Los valores anteriores | Queda un valor o Ctrl+Z gana un paso al cancelar |
| **CE‑05e** Deshacer y rehacer | CE‑05c pegado, sobre campos que ya tenían valor | Ctrl+Z; guardar, cerrar y abrir. Pegar otra vez, Ctrl+Z, Ctrl+Y; guardar, cerrar y abrir | Un Ctrl+Z regresa todos los valores anteriores y Ctrl+Y pone los elegidos, sin volver a preguntar. Los costos no cambian | Primero los anteriores; después los elegidos | Hacen falta dos Ctrl+Z, o un valor regresa distinto |

**Agregados por la revisión final (D‑190)**

| Subescenario | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Falla si |
|---|---|---|---|---|---|
| **CE‑05f** La moneda dicha fuera de la celda | «Flete» en MXN. Hojas con «Moneda» = USD en un renglón, «Precios en USD» arriba, una nota «precio en USD» y un encabezado «Flete (USD)» | Pegar; contestar que sí es ese campo; elegirlo a mano | En todas se detiene y pregunta. El renglón en USD no entra aunque se conteste que sí. «Flete (USD)» no se puede llevar a ese campo. Si la hoja dice MXN no pregunta nada | Solo los renglones en MXN | 1250 dólares entran como 1250 pesos |
| **CE‑05g** Un negativo entre paréntesis | «Ajuste» en MXN: `(1,250.00 MXN)`, `-1,250.00 MXN` y `MXN (3)` | Pegar, y escribirlos en la ficha | Entra el segundo, como −1,250.00. Los otros dos se rechazan y dicen que se escriban con el signo menos | −1,250.00 | Uno entre paréntesis entra como positivo |
| **CT‑02a** Dos iguales en el otro archivo | Origen: «Calibre» para todos y «calibre» en Materiales, los dos con valor. Destino: un solo «Calibre» | Copiar; repetir y elegir uno | No pasa ninguno y pide elegir por los dos. Al elegir, pasa ese | El valor elegido | Pasa el primero por su orden |

**Longitud, copia y comparación**

| Subescenario | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Falla si |
|---|---|---|---|---|---|
| **CT‑04a** 256 y 257 nuevos | Campo de texto nuevo, con su longitud inicial | Meter 256 y 257 puntos de código por la ficha, por pegado, por importación y por copia | 256 entra en las cuatro. 257 se rechaza en las cuatro, con las dos medidas, y queda lo que había | El de 256 completo | Una entrada mide distinto, recorta o acepta 257 |
| **CT‑04b** 2 000 y 2 001 | Campo con longitud 2 000 | Capturar 2 000 y 2 001. Definir un campo con longitud 0 y otro con 2 001 | 2 000 entra y 2 001 no. Las dos definiciones se rechazan | El de 2 000 completo | Entra 2 001 o se acepta una de las dos definiciones |
| **CT‑04c** Valor antiguo de 257 en un campo de 256 | Obra de formato 9 cambiada con otro programa para que lo traiga, con acentos y un emoji. Anotar sus puntos de código | Abrir; leerlo; cambiar otro dato del recurso; guardar. «Guardar como» y respaldar. Capturar encima uno de 258 y luego uno de 100; Ctrl+Z | Abre y avisa «mide 257 y el campo admite 256». El texto se lee completo y el campo no sale como «Error». 258 se rechaza; 100 entra; Ctrl+Z regresa los 257 | Los 257, uno por uno, en la obra, en la de «Guardar como» y en la restaurada | Se recorta, se vacía, impide abrir o guardar, o cambia un punto |
| **CT‑04d** Valor antiguo de 2 001 | Lo mismo, en un campo de 2 000 | Lo mismo. Después copiar el recurso a una obra con el mismo campo | Igual que CT‑04c. Al copiar, ese valor no pasa y se dice con sus dos medidas; el recurso sí | Los 2 001 en el origen; vacío en el destino | Llega recortado al destino |
| **CT‑04e** Cambiar la longitud | Un campo de 300 con valores de 200 y 257 | Bajarla a 256, luego a 257; subirla a 400; Ctrl+Z dos veces | A 256 se rechaza y nombra el recurso con su medida. A 257 y a 400 se acepta. Con el campo de CT‑04c, subir a 257 quita el aviso | La longitud aceptada y los dos valores idénticos | Se acepta 256 o cambia un valor |
| **CT‑07a** Comparar con la biblioteca (detalle 23) | Un recurso ligado, con un campo distinto y tres documentos por lado: uno idéntico, uno con el mismo nombre y otro contenido, y uno que solo está en ese lado | Comparar, abrir el detalle y cerrar. Buscar duplicados | Se ve la diferencia del campo, sin marcar. Se ven los tres documentos de cada lado, con nombre, descripción y tamaño. Aunque hay tres y tres, dice que ni el nombre ni la cantidad demuestran que sean los mismos. No propone duplicado ni homologación por esto | Obra y biblioteca idénticas byte por byte | Dice que dos documentos son iguales por su nombre, marca algo solo o cambia un archivo |

**Documentos**

| Subescenario | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Falla si |
|---|---|---|---|---|---|
| **CA‑02a** Nombres que no se admiten | Un PDF sano y estos nombres: con U+0007; con U+202E, que invierte el texto; con U+200B, invisible; `CON.pdf` y `LPT1.txt`; `ficha.pdf.` y `ficha.pdf ` con espacio final; `..\ficha.pdf` y `C:/ficha.pdf` | Agregar con cada uno. Después, ponerlos con otro programa en una obra que ya tiene el documento, y abrirlo | Al agregar, de las rutas se toma solo «ficha.pdf» y los demás se rechazan con su motivo. En la obra cambiada, la obra abre y ninguno de esos documentos se abre ni se saca, tampoco los que traen ruta | Los nombres como estaban, sin corregirse solos | Uno entra, se crea un archivo fuera de la carpeta temporal o se corrige en silencio |
| **CA‑02b** Nombres que sí se admiten | «Ficha técnica Ñandú.pdf», «Ω 日本.pdf» y uno con el acento separado | Agregar, guardar una copia, respaldar y restaurar | Entran los tres y su nombre se conserva punto por punto en la lista, en la copia y en la restaurada | Los mismos nombres | Un carácter cambia o se rechaza |
| **CA‑05a** Copiar a otra obra uno de otro tamaño | CA‑05 y una obra de destino. Anotar los bytes de las dos | Copiar el recurso con «Traer sus documentos» marcada; después sin marcar | Marcada, se cancela completa y nombra el documento. Sin marcar, llega el recurso sin documentos. El alterado no llega nunca | Primero, el destino idéntico byte por byte. Después, solo el recurso | El documento llega, o llega el recurso a medias |
| **CA‑05b** Enviarlo a una biblioteca | CA‑05 y una biblioteca | Lo mismo que CA‑05a, hacia la biblioteca | Lo mismo | Lo mismo | Lo mismo |
| **CA‑05c** Guardarlo como archivo aparte | CA‑05 | «Guardar una copia…» de cada uno, con nombre libre y sobre un archivo que ya existe | Los dos alterados se rechazan antes de preguntar dónde, y no se crea ni cambia ningún archivo. El sano se guarda | El archivo que ya existía, idéntico | Sale un archivo con el contenido alterado |
| **CA‑05d** Nada se toca | Después de CA‑05 a CA‑05c | Comparar los tres documentos con lo anotado, abrir el sano, editar un precio y guardar | Bytes, huella, tamaño anotado, nombre y fecha, idénticos en los tres. El sano abre. El precio se edita y se guarda | Lo mismo, y el precio nuevo | Cambia un byte o un dato, o la obra queda bloqueada |
| **CA‑06a** Sin programa para abrirlo | Un HEIC en un Windows sin aplicación para ese tipo | Abrir | Dice que Windows no tiene con qué abrirlo y ofrece guardar una copia. La obra sigue abierta. No se intenta con otro programa | Sin cambio | No dice nada, se cierra la obra o se ejecuta otra cosa |
| **CA‑06b** Marca de internet | El mismo PDF con la carpeta temporal en NTFS y en exFAT | Abrir en las dos y leer la marca de la copia | En NTFS la copia la lleva. En exFAT no, el documento se abre igual y ningún mensaje dice que esté protegido ni que sea seguro | Bytes y huella de la obra, idénticos | Se bloquea la apertura o se afirma una protección que no existe |
| **CA‑06c** Cambiar la copia (detalle 15) | Un DOCX abierto desde la obra | Quitarle el solo lectura a la copia, cambiarla y guardarla desde su programa. Guardarla además con otro nombre en una carpeta. Volver a la obra, abrir el documento otra vez y agregar la versión cambiada | El documento de la obra abre como antes: mismos bytes y misma huella. NEODAPUS no recoge el cambio ni marca la obra como cambiada. La versión nueva entra como otro documento | Los dos, cada uno con sus bytes | El original cambia o el cambio entra solo |
| **CA‑08a** Guardar una copia, destino libre | Un PDF de la obra y una carpeta vacía | «Guardar una copia…» y después cambiar esa copia | Queda un solo archivo, idéntico al documento. Al cambiarlo, la obra no se entera | Bytes y huella del documento, idénticos | La copia difiere o queda un temporal |
| **CA‑08b** Destino ocupado | Ya existe un archivo con ese nombre, con otro contenido | Guardar y aceptar el reemplazo | Antes enseña nombre y carpeta, y pide confirmar. Al aceptar, el archivo es idéntico al documento | Lo mismo | Reemplaza sin preguntar |
| **CA‑08c** Cancelar | Lo mismo que CA‑08b | Decir que no al reemplazo. Repetir y cerrar la ventana de guardar | El archivo que ya existía sigue idéntico y no aparece otro | Sin cambio | Cambia un byte o queda un temporal |
| **CA‑08d** Falla al escribir | Disco lleno, y falla provocada a la mitad, con destino libre y ocupado | Guardar una copia | Dice que no se pudo y por qué. En el destino libre no aparece nada; el ocupado sigue idéntico. No quedan temporales | Sin cambio en la obra | Queda una copia incompleta con el nombre final |
| **CA‑11a** Quién se edita (detalle 12) | Los recursos de CA‑11: el sustituido, el destino, el sustituido después de revertir y uno inactivo. Cada uno con un documento y un valor | En cada uno: cambiar el valor, borrarlo, agregar un documento, quitarlo y cambiar su descripción. Desde la ficha, desde la lista, pegando y en lote | En el sustituido se rechazan las cinco por los cuatro caminos, y se dice quién lo sustituye. En los otros tres se aceptan. En lote y al pegar, los demás recursos sí cambian y se dice cuál se saltó | El sustituido, idéntico. Los demás, con sus cambios | Un camino deja editar al sustituido, o bloquea a uno de los otros tres |

**Cambio de formato**

| Subescenario | Preparación | Acción | Resultado esperado | Tras cerrar y abrir | Falla si |
|---|---|---|---|---|---|
| **CM‑01a** Texto de 257 | La obra de CM‑01, en formato 8, con un campo de texto que trae 257 puntos de código, con acentos y un emoji. Anotarlos uno por uno | Abrir, leerlo, guardar para pasarla a 9, cerrar y abrir | El valor es el mismo, punto por punto. El campo toma la longitud 2 000, porque el formato 8 no guardaba ninguna. Por eso 257 cabe y no hay aviso | Lo mismo | Se recorta, cambia un punto, el campo queda en 256 o aparece un aviso que no corresponde |
| **CM‑01b** Texto de 2 001 | Lo mismo, con un valor de 2 001 puesto con otro programa | Lo mismo | El valor completo. El campo queda en 2 000 y se avisa que ese valor mide 2 001. No impide abrir ni guardar | Lo mismo, con el aviso | Se recorta, se vacía, sube el límite del campo o impide la migración |

## 9. Orden de trabajo

No se pasa a un paso si el anterior tiene fallas graves abiertas. Al terminar cada paso te aviso, y no pasa una hora de trabajo sin noticias.

| Paso | Qué se construye | Se da por bueno cuando |
|---|---|---|
| Antes de empezar | Tus decisiones en la bitácora, en el diseño (sección 12) y en el roadmap | Los documentos dicen lo mismo |
| 1. Casos y reglas | Sin pantallas: límites, nombres, tipos por firma, textos y su codificación, huella, longitud, porcentaje, moneda, fechas ambiguas, comparación de nombres, referencias y renombrado, «THWN / 2» y el segundo cálculo | Se detectan todos los errores puestos a propósito. «THWN / 2» da lo que dice la sección 8 y los demás aislamientos no cambian |
| 2. Documentos en el archivo | El cambio de formato, leer solo lo que se pide, guardar, «Guardar como», dos sesiones, los cuatro niveles de la sección 3.1, respaldo .zip de obras y bibliotecas en segundo plano | Un PDF de 25 MB se guarda, se respalda, se restaura y conserva su huella. Pasan los cortes y las obras anteriores |
| **3. Medición** | Los casos de documentos de la sección 7, en Linux y Windows | Tienes los tiempos y la memoria. **Se detiene hasta que decidas los límites** |
| 4. Documentos en pantalla | Adjuntar, columna, ventana, ficha, panel, proveedores, cotizaciones, abrir y guardar una copia | Pasan los casos de documentos, también con el .exe de Windows |
| **5. Primera revisión independiente** | Otra sesión intenta romper los pasos 1 a 4 | Sin fallas graves. Se corrige junto |
| 6. Campos | Definirlos, capturarlos, calcularlos, columnas, filtros, renombrar, importar definiciones y pegar valores desde Excel. Se mide con 50 000 recursos | Pasan los casos de campos. Decides su límite de tiempo |
| 7. Entre archivos | Copiar, enviar y comparar campos y documentos; avisos al homologar | Cada dato coincide con el segundo cálculo |
| 8. Cierre técnico | Pantallas de 1366 × 768 y 960 × 600, medición final, documentos y prueba de uso con teclado | Linux y Windows pasan sobre el mismo commit |
| **9. Revisión final independiente** | Otra sesión revisa todo sobre ese commit | Sin fallas abiertas |

**Cómo se entrega.** Todo queda en la rama `revision/m1.2.8`, que sale de `main` en `153e09b`. Después de tu prueba manual y de la revisión que hagas con ChatGPT, espero tu autorización expresa para pasar a `main`.

Se tocarían sobre todo `app/resource_paste.rs`, `app/paste_columns.rs`, `domain/purchasing.rs`, `domain/catalog.rs`, `domain/columns.rs`, `store/catalog_read.rs`, `store/catalog_write.rs`, `store/conflict.rs`, `store/migrations.rs`, `app/library.rs`, `app/transfer.rs`, `calc/custom.rs`, `calc/similarity.rs` y `desktop/dialogs/resource.rs`. Son nuevos `app/attachments.rs` y `app/resource_fields.rs`.

## 10. Cuándo se da por terminada

| Criterio | Origen |
|---|---|
| Un PDF de 25 MB exactos se guarda, se respalda en .zip, se restaura y se abre con la misma huella. Uno con 1 byte más se rechaza | Diseño, §10 |
| Se rechazan un ejecutable renombrado a .pdf, un documento con macros renombrado a .docx y los nombres prohibidos o reservados | Diseño, §10 |
| Un documento alterado dentro del archivo se detecta al abrirlo. Los cuatro casos de la sección 3.2 se distinguen | Diseño, §10, detalle 18 y 18B |
| La copia temporal se borra al cerrar. Un documento no guardado desaparece al cerrar sin guardar | Diseño, §10 |
| Quitar un documento se deshace. Un campo calculado se evalúa y eliminarlo se deshace con sus valores | Diseño, §10 |
| Se importan definiciones de campos de otra obra y de la biblioteca, sin valores y solo al confirmarlo | Diseño, §10, y detalle 22 |
| La longitud mide lo mismo en captura, pegado, importación, copia y archivo. Un valor antiguo más largo se conserva completo | Decisión 1 y detalle 27 |
| Ninguna elección de porcentaje cambia una celda que no la necesitaba | Decisión 1 |
| Un documento de otro tamaño o alterado no se abre, no se copia y no se saca, y el resto de la obra funciona | 18B y detalle 18 |
| «Guardar una copia…» nunca reemplaza sin preguntar ni deja una copia a medias | Decisión 7 |
| Ningún pegado aplica una columna de campo sin que su destino se haya visto, ni con una fecha ambigua sin elegir, y se deshace con un Ctrl+Z | Detalle 21 |
| Ninguna copia de valores crea ni cambia un campo, y «Año» nunca pasa solo a «Ano» | Detalle 22 |
| Renombrar un campo no cambia ningún resultado ni toca otro campo | Detalles 10 y 11 |
| Quitar el documento de una cotización no cambia ningún precio ni registro | Detalle 17 |
| Abrir una obra no carga el contenido de sus documentos, tampoco al buscar en ella con F5 | D‑055 |
| Ningún precio, costo, fecha, moneda, unidad ni total cambia por usar documentos o campos, comprobado con el segundo cálculo | Agregado. Se apoya en RN‑65 |
| Ningún documento se pierde ni cambia un byte al guardar, copiar, respaldar o terminar el programa de golpe. El corte de luz real se comprueba a mano | RN‑57, RN‑63 y D‑037 |
| Se cumplen las decisiones que autorices, cada una con los casos de su renglón | Sección 1 |
| Se cumplen los límites que decidas después de medir | Sección 7 |
| Las 854 pruebas y las 597 comprobaciones de hoy se conservan, y el presupuesto de aceptación cuadra al centavo | Diseño, §15 |

### Qué pruebas tú

Con el .exe de la rama y una copia de una obra tuya:

1. Adjunta una ficha técnica en PDF, un DWG y una foto de tu iPhone a un material.
2. Muestra la columna «Documentos adjuntos», da doble clic y abre cada uno.
3. Guarda una copia del PDF en tu escritorio.
4. Adjunta un archivo de Excel viejo (.xls). Debe rechazarlo y decirte qué hacer.
5. Quita la foto, deshaz con Ctrl+Z, guarda, cierra y abre.
6. Adjunta la cotización de un proveedor en su cotización.
7. Crea «Calibre» y «Costo por kilo» en Materiales. Captura varios y revisa uno sin peso.
8. Crea «Merma» con formato Porcentaje y «Flete» con formato Moneda en USD. Copia la lista a Excel, revisa que diga 12.5% y no 1250%, cambia dos valores y pégala de regreso. Prueba también una columna de fechas con 01/02/2026: debe preguntarte.
9. Envía ese material a tu biblioteca marcando «Traer sus documentos», y tráelo a otra obra sin marcarla.
10. Respalda en .zip la obra y la biblioteca, y restáuralas en otra carpeta.

## 11. Riesgos que quedan

| Riesgo | Cómo se cuida |
|---|---|
| **Mandar la obra a un cliente con cotizaciones de proveedores adentro.** El archivo lleva todos sus documentos | Revisar y quitar los que no deban ir, usar «Guardar como» y mandar ese archivo nuevo, no el anterior ni un .zip de él (sección 3.1). Una entrega automática «sin documentos» no está en el plan |
| **Creer que un documento quitado ya no existe** | El mensaje al quitarlo lo dice. No se promete borrado seguro |
| **Una fecha leída al revés** | En tus campos se pregunta (sección 4.7). En «Fecha» y «Fecha del precio» sigue el riesgo conocido de M1.2.4 (21F): se leen día/mes/año, como las enseña OPUS |
| **Que un texto en otra codificación pase como Windows‑1252** | No se puede descartar y se dice. No daña nada, porque se guardan los bytes originales (sección 3.4) |
| **Una fracción mayor que 1 que se lee como porcentaje,** como 1.25 | No se pregunta y entra como 1.25%. La vista previa enseña lo que llegó y lo que entra (sección 4.3) |
| **Un corte de luz real en un disco que miente sobre lo que ya guardó** | SQLite pide asegurar cada paso, pero depende del disco. Se comprueba a mano y conviene tener respaldos (sección 6) |
| **Confundir un campo de dinero con un precio** | Moneda elegida y siempre a la vista, sin conversión y fuera de todo costo (sección 4.4) |
| Obras pesadas, lentas en OneDrive, USB o correo | El límite de 300 MB, el aviso a los 240 y la medición |
| Un documento malicioso que sí es un PDF o un Word válido | Lista cerrada, sin macros y solo lectura. La marca de archivo de internet ayuda en algunos programas y no garantiza nada (decisión 8). NEODAPUS no es un antivirus |
| Que Windows no tenga con qué abrir un tipo, como HEIC o DWG | Se dice, y se puede guardar una copia |
| Leer documentos solo al pedirlos hace que la obra dependa de su archivo mientras está abierta | Detalle 19 y sus casos |
| Con la decisión 1a o 1b, no poder regresar a M1.2.7 | La entrega lo dice y conviene respaldar antes. No hay otra ruta de regreso (sección 6) |
| Tus pruebas pendientes en Windows: 31 pasos de M1.2.5 a M1.2.7 y la de M1.2.4 con Excel abierto | Lo que salga se corrige primero, porque los pasos 4 y 7 se apoyan en cotizaciones y biblioteca |

## 12. Qué cambiaría en el diseño

Con tu autorización, `DISEÑO_M1.2.md`, §5.12, dejó de ser una lista de propuestas: son reglas aprobadas (revisión 2.29). Las tablas de §8.3, §8.4.7 y §8.5 se escriben ahí en el paso 2, junto con el programa.

| Línea | Qué le falta o qué choca | Con qué se resuelve |
|---|---|---|
| RN‑65 y §3.12 | §3.12 reconoce que OPUS pide descripción, comentario, longitud y formato [D], y RN‑65 los omite sin decirlo | Decisión 1, detalle 26 y secciones 4.2 a 4.4 |
| RN‑65, fórmulas | No dice qué nombres están reservados, cómo se escribe una referencia, ni qué pasa al renombrar, eliminar o cambiar el tipo | Detalles 10 y 11, y secciones 4.5.1 y 4.5.2 |
| RN‑66 | «Único en su alcance» deja dos campos iguales en un mismo recurso | Decisión 2 |
| RN‑65 y RN‑24 | No dice qué pasa con un dato vacío. RN‑24 y D‑031 dan respuestas opuestas para otros casos | Decisión 3 |
| RN‑59 | Pide texto UTF‑8 y deja fuera el CSV normal de Excel | Decisión 5 y sección 3.4 |
| §9.5 | El .zip de bibliotecas no tiene entrega | Decisión 6 |
| §11.2 | Lista el caso de 0 bytes sin decir el resultado | Detalle 13 |
| §8.4.7 | Pide que cada adjunto «tenga sus bytes» y no habla del tamaño. El programa sí lo revisa y rechaza la obra. Además, su mensaje dice que el catálogo «fue modificado fuera de NEODAPUS» | 18B, elegida por encargo: otro tamaño se trata como alterado. Para los documentos, mensajes que no digan la causa (detalle 18). Al construir se escribe en §8.4.7 |
| RN‑68 | Solo habla de la biblioteca y de campos, no dice qué pasa si el valor no cabe o su moneda es otra, y «se ofrece importarlos» se podía leer como que copiar crea campos | Decisión 4, detalles 22 y 23 y sección 4.6 |
| RN‑07 a RN‑07e | No hablan de campos personalizados ni de fechas ambiguas | Detalle 21 y sección 4.7. Las reglas de los costos y de las fechas del recurso no cambian (21F) |
| RN‑57 | No cambia. Se agrega la función aparte de avisar repetidos | Detalle 14 |
| D‑021 y D‑036 | No cambian: un valor ilegible impide abrir. Una definición mal formada, no. Un texto más largo que su límite tampoco: es legible | Detalles 27 y 30, y sección 4.2 |
| RN‑58, RN‑60 y RN‑62 | Se completan | Decisiones 7 y 8, y detalles 13 a 19 y 28 |
| §8.3 y §8.5 | Las columnas nuevas y el cambio de formato | Decisión 1 y sección 6 |
| §6.7 | «THWN / 2» | Decisión 9. La tabla de escrituras vive en `PLAN_M1.2.7.md`; se anota en la bitácora y ese plan cerrado no se cambia |

**No cambian** DP‑7, DP‑15, DP‑17 ni las reglas de precios, cotizaciones, biblioteca y homologación.

## 13. Qué demuestra cada referencia de OPUS

**No tengo OPUS funcionando.** El manual y el folleto demuestran que una función está documentada, no cómo se comporta en cada caso. Leí estas páginas en imagen, con sus figuras.

| Referencia | Qué demuestra | Qué no demuestra |
|---|---|---|
| Manual, pág. 121 | Adjuntar un archivo a un recurso, la columna «Documentos adjuntos» con su cantidad y la ventana con Abrir y Eliminar. Su figura enseña la columna Fecha en día/mes/año: 21/06/2012 | Qué hace con un documento dañado o de otro tamaño. Si guarda el archivo o solo su ruta, tamaños, tipos rechazados, qué pasa al copiar el recurso, y documentos de proveedores o cotizaciones |
| Manual, pág. 10 | El catálogo de equipos admite campos definidos por el usuario | Que funcione igual en los demás catálogos |
| Manual, págs. 32 a 34 | Calculados y Personalizados están en la pestaña Vista, que sirve «en general» para todas las vistas. Cada columna acepta un prefijo y un sufijo | La moneda de un importe |
| Manual, págs. 35 a 38 | Calculados: nombre, descripción, comentario, 7 tipos de dato, longitud, formato y fórmula, con 20 operadores y 23 funciones. Personalizados: lo mismo, sin fórmula en su lista | Cómo cuenta la longitud, su máximo, la moneda del formato, cómo se captura un porcentaje, y si un calculado usa otro |
| Manual, pág. 12 | Las fórmulas incluyen variables del usuario, porcentajes de sobrecosto y fórmulas estándar | Su sintaxis |
| Manual, pág. 60 | Copiar un renglón hacia Excel. Pegar en la vista por posición: con clave da de alta y sin clave solo actualiza | Que se pueda pegar en un campo personalizado |
| Manual, págs. 66 a 70 | Buscar, agrupar, ordenar y filtrar por las columnas de la vista | Que incluya las de campos personalizados |
| Manual, págs. 251 y 252 | Pasar una vista completa a Excel copiando y pegando. El ejemplo es la hoja de presupuesto | Que incluya campos personalizados |
| Manual, págs. 122 a 134 | Liga Office: exportar, importar y, aparte, vincular celdas que se actualizan entre los dos. La lista para importar catálogos no trae campos personalizados | Que el vínculo sea necesario para importar. La pág. 133 lo pregunta aparte |
| Manual, págs. 128, 140 y 243, y folleto, pág. 16 | Un lugar para la Fecha al importar recursos de Excel (128). Fechas en día/mes/año: 20/02/2016 (140) y 31/07/2026 (folleto). La de la 243, 12/04/2016, no permite saber el orden | Cómo lee una fecha escrita como texto, si pregunta cuando es ambigua, y si el orden viene de Windows |
| Manual, págs. 243 y 244 | Actualizar precios desde un archivo de Excel, por clave y unidad | Relación con campos personalizados |
| Folleto, pág. 13 | Importar definiciones de campos de otra obra: nombre, tipo, longitud y fórmula, con su vista. La ventana enseña también descripción y comentario | Que funcione con los campos de los catálogos de recursos (su ejemplo trae las vistas del presupuesto y del proyecto), que traiga valores o formato, que acepte bibliotecas, y qué hace con un nombre repetido |
| Folleto, pág. 21 | Lo mismo en otro módulo: «la configuración llega armada» | Lo mismo |

**Fuentes que no son de OPUS:** que `length()` cuenta puntos de código, y qué hace `secure_delete`, está en la documentación de SQLite (`lang_corefunc.html` y `pragma.html`). Lo de 10 y 1000% está en «Format numbers as percentages in Excel», los límites de la marca de internet en «Macros from the internet are blocked by default in Office», y qué discos admiten flujos alternativos en «File System Functionality Comparison», las tres de Microsoft. Que AutoCAD no mantiene al día la página de códigos de un DXF lo dice la referencia de DXF de Autodesk (`$DWGCODEPAGE`). El modo del diario, cuándo lo reconoce SQLite y que su nombre termina en `-journal` los leí en el código de SQLite 3.55.0 que usa NEODAPUS y en `tests_recovery.rs`. Los cinco bytes que Windows‑1252 no usa los comprobé con el decodificador de Python, y no con Excel ni con AutoCAD.

**Leer el manual y el folleto no es probar el programa.** Ninguna regla de este plan se comprobó en OPUS.

**Falta probar en la práctica:** todo lo de Excel, con Excel abierto en Windows; los CSV y DXF guardados por Excel y AutoCAD; y la marca de internet, en Windows. Lo que falta saber de OPUS está en `TRAZABILIDAD_M1.2.8.md`, sección 8.
