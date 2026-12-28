# M1.2.8: documentos adjuntos y campos personalizados del catálogo

> **Estado: en revisión, sin aprobar. Segunda versión, 27/12/2026.** Incorpora el dictamen de ChatGPT sobre `be817db` y las condiciones que dio Antonio ese día. Cuando el dictamen dice «aprobar», es su opinión: **ninguna de las 30 decisiones está aprobada por Antonio.** No se ha programado nada y nadie ha autorizado construir. Está en la rama `revision/m1.2.8`; el código es el de `main` en `153e09b`, con M1.2.7 cerrada. Las reglas RN, DP y § están en `DISEÑO_M1.2.md` y las D en `BITACORA.md`. Qué cambió y por qué está en `TRAZABILIDAD_M1.2.8.md`.

Al terminar esta entrega vas a poder guardar dentro de la obra la ficha técnica de un cable, la foto de un equipo o la cotización de un proveedor, y agregar a tus catálogos los datos que te falten, como calibre, norma o costo por kilo.

**En M1.2.8 no cambia ningún importe.** Los documentos y los campos no entran en ningún precio, costo final ni total de la hoja.

La referencia funcional es el manual original de OPUS, Módulo 1. Las páginas son las impresas (en el PDF, súmale 2). «Folleto» es Novedades OPUS 27. **No tengo OPUS funcionando:** lo que digo de él sale de esos dos documentos y no de probarlo. La sección 13 dice qué demuestra cada página y qué no.

Cada punto lleva una marca:

- **[D]** Documentado en OPUS, con su página.
- **[R]** Se deduce de algo que el manual documenta, y se dice de qué (diseño, §0.4).
- **[P] aprobado** Regla propia de NEODAPUS que ya aprobaste en el diseño o en la bitácora.
- **[P] por aprobar** Propuesta de este plan. Todas están en la sección 1, con su número. Ninguna se construye sin tu aprobación.

## 1. Todas tus decisiones

Son 30, en una sola lista. Las primeras nueve cambian lo que vas a ver o cómo quedan tus archivos, y necesitan tu respuesta. De la 10 a la 30 son detalles que el manual y el diseño no resuelven: puedes aprobarlos juntos y decirme cuáles no. Todas son **[P] por aprobar**.

### Nueve por contestar

| # | Asunto | Lo que recomiendo |
|---|---|---|
| 1 | Datos de cada campo | Agregar Descripción, Comentario, Longitud y Formato (1b) |
| 2 | Mismo nombre en «Todos» y en un catálogo | No permitirlo |
| 3 | Un campo calculado al que le falta un dato | No dar resultado y decir qué falta |
| 4 | Documentos al copiar un recurso a otro archivo | No llevarlos, salvo que marques la casilla |
| 5 | Tipos de archivo | Agregar la foto HEIC del iPhone y los textos que guarda Excel en español |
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

Recomiendo agregar los dos. El documento se guarda con sus bytes originales: no se convierte la foto ni la codificación del texto. Siguen fuera XLS y DOC, porque pueden llevar macros, y ZIP, XML, video y programas. Para un XLS, se guarda como XLSX o PDF. Si guardas el XML de tus facturas, dímelo y lo agrego a la lista.

**6. Respaldo .zip de bibliotecas.** El diseño lo prevé (§9.5) pero no dice en qué entrega. Hoy el .zip solo acepta obras. Recomiendo hacerlo aquí, porque desde esta entrega tus fichas técnicas van a vivir en la biblioteca. La otra opción es M1.2.9; mientras, se respalda copiando el archivo.

Al restaurar, una biblioteca se reconoce por su identidad interna, no por su nombre. Nunca se escribe encima de un archivo ni se juntan dos por llamarse igual: si el nombre existe, se agrega «(2)», como en las obras. Si ya tienes registrada otra con la misma identidad, tú decides cuál usar (diseño, §4.2).

**7. «Guardar una copia…».** Para sacar un documento a una carpeta y mandarlo por correo. OPUS solo tiene Abrir y Eliminar [D, figura de la pág. 121]. Sin esto, habría que abrirlo y guardarlo desde su programa. Recomiendo agregarlo.

**8. Abrir en Windows.** Rust no trae cómo abrir un archivo con su programa sin pasar por la línea de comandos, que el diseño prohíbe (RN‑60).

- **8a) La biblioteca de código «open»** usa la función propia de Windows para eso. Es gratuita y trae otras tres piezas chicas. La comparé con «opener», que hace lo mismo y trae más de veinte. Se suma a `sha2`, que ya aprobaste (DP‑17).
- **8b) Marcar además la copia como «archivo de internet».** Con esa marca, Word y Excel suelen abrirla en vista protegida. Cuesta un clic más si quieres imprimir o editar.

**La marca es un complemento, no una garantía.** Solo existe en discos con formato NTFS, y no en una memoria FAT32. Cada programa decide si le hace caso: un visor de PDF, de fotos o de planos puede ignorarla. Las ubicaciones de confianza de Office también. No revisa si el archivo trae un virus y no sustituye a un antivirus. Las protecciones propias siguen siendo la lista cerrada de tipos, la revisión por dentro, la copia de solo lectura y que NEODAPUS nunca ejecuta el documento (RN‑59 y RN‑60). Si la marca no se puede poner, el documento se abre igual y no se dice que está protegido.

Recomiendo las dos. Se pueden aprobar por separado.

**9. «THWN / 2» con espacios.** Es el pendiente D‑5 de M1.2.7 (D‑172). Hoy se lee como THWN y descarta a THWN‑2, así que un repetido puede no salir. Recomiendo tratarla como «THWN 2»: se resalta y no descarta. Vale igual para «THWN/ 2», «THWN /2» y las mismas con XHHW. No se agrega ninguna otra escritura. No cambian «THWN / 2/0», que trae un calibre completo, ni «THHN / THWN‑2», que son dos aislamientos.

### Veintiún detalles para aprobar juntos

| # | Asunto | Propuesta |
|---|---|---|
| 10 | Nombres dentro de las fórmulas | `costo_mn`, `costo_me`, `costo_base`, `costo_final`, `peso`, `indice1` a `indice6` y `[tu campo]`. En las fórmulas de costo, `costo_nacional` ya significa otra cosa (el costo convertido), por eso no se repite |
| 11 | Cambiar o eliminar un campo | Como en la hoja: renombrarlo corrige las fórmulas que lo usan; no se elimina si una fórmula lo usa; no cambia de tipo si ya tiene valores |
| 12 | Homologados e inactivos | En un homologado, documentos y campos solo se consultan. En un inactivo sí se editan, como su ficha |
| 13 | Archivo vacío y nombres | Uno de 0 bytes no se agrega. Del nombre se toma solo la última parte, nunca la ruta. Se rechazan los caracteres de control, los que Windows prohíbe, los invisibles y los que invierten el texto para esconder la extensión, y los nombres reservados aunque lleven extensión: «CON.pdf», COM¹, LPT² y parecidos. Mide hasta 180 caracteres, contados como en la sección 4.2, y conserva sus acentos. Cuenta la última extensión, y tiene que coincidir con el contenido: «plano.pdf.exe» se rechaza |
| 14 | El mismo documento dos veces | Si la huella SHA‑256 coincide con otro documento del mismo dueño, se comparan los dos **byte por byte**. Solo si son idénticos se dice cuál ya está y no se agrega otra vez. Con el mismo nombre y otro contenido entran los dos: ninguno reemplaza al otro ni cambia de nombre, se avisa y la lista los distingue por descripción, tamaño y fecha. En dueños distintos el mismo documento sí se puede repetir |
| 15 | Cambios hechos al abrir | Se abre una copia de solo lectura. NEODAPUS no vigila esa copia ni recoge lo que le cambies. Para conservar un cambio, guárdalo con otro nombre desde su programa y agrégalo como otro documento. El original no se toca. La ventana lo dice |
| 16 | Documento quitado | Deja de verse y Ctrl+Z lo regresa mientras no cierres la obra. Al guardar sale de la obra, pero **su contenido puede seguir dentro del archivo** hasta que uses «Guardar como». No se promete un borrado seguro. Los cuatro niveles están en la sección 3.1 |
| 17 | Quitar el documento de una cotización con precios aplicados | Se puede, porque quizá te equivocaste de archivo. La confirmación dice qué precios respalda |
| 18 | Un documento alterado o dañado | Se distinguen tres casos, y cada uno tiene su mensaje: **alterado, ilegible y ausente** (sección 3.2) |
| 19 | «Guardar como» cuando ya no está el archivo original | No se guarda a medias. Se dice qué documentos no se pudieron leer |
| 20 | Qué columnas se ven | En Todos, solo los campos para todos. En cada catálogo, también los suyos. «Documentos adjuntos» se puede filtrar por con y sin documentos |
| 21 | Pegar desde Excel | Los campos se copian hacia Excel y también se capturan pegando, siempre con vista previa y con el destino de cada columna a la vista y editable. Reglas en la sección 4.7 |
| 22 | Campos entre archivos | RN‑68 habla de copiar de la biblioteca. Vale igual desde otra obra y al enviar a la biblioteca. El valor pasa solo con correspondencia inequívoca de nombre, tipo, formato y moneda, y si cabe. No se recorta nada ni se cambia el campo del destino, y se dice uno por uno cuáles no pasan (sección 4.6) |
| 23 | Comparar con la biblioteca | Se enseñan las diferencias de los campos, sin marcar. No sirven para proponer ni para decidir que dos recursos son el mismo: los criterios de duplicados no cambian. De los documentos se dice cuántos tiene cada lado, y la ventana aclara que tener la misma cantidad no quiere decir que sean los mismos |
| 24 | Homologar | La vista previa enseña qué queda fuera: los documentos y los valores del sustituido, por su nombre. No pasan al que se queda y no se borran: siguen en el sustituido y se consultan ahí. Al revertir, el sustituido vuelve con los mismos, byte por byte |
| 25 | Dónde se definen los campos | En la vista Campos que ya existe, con una parte para la hoja y otra para los catálogos. En una biblioteca solo sale la de catálogos |
| 26 | Fórmulas de los campos calculados | El resultado siempre es un número, redondeado como en la hoja. Es un límite de NEODAPUS, no una regla de OPUS: el manual documenta 7 tipos de resultado, 20 operadores y 23 funciones [D, págs. 35 a 38]. Lo que falta está en la sección 4.5 |
| 27 | Qué se captura en un campo | Un texto admite 256 caracteres si no lo cambias, y el máximo que se puede poner es 2 000. Nunca se recorta (sección 4.2). Sin capturar es distinto de No, de 0 y de $0.00 |
| 28 | Descripción de cada documento | Opcional. Su lugar ya existe en el archivo. La lista enseña nombre, descripción, tamaño y fecha |
| 29 | Tareas largas | Respaldar, restaurar, copiar y guardar con documentos corren sin congelar la ventana, con avance y con Cancelar. Cada una tiene **un solo momento en que el cambio se hace de verdad** (sección 3.3). Antes de él, cancelar no deja nada; después, se termina |
| 30 | Un campo mal formado que viene de otro programa | La obra abre, se avisa en Validación y el campo sale como «Error». El dato original se conserva tal como vino, también al guardar, y se puede ver para saber qué trae. No se corrige solo |

### Lo que vas a decidir después

- **Los límites de tiempo y memoria,** cuando te presente la medición del paso 3. El trabajo se detiene ahí.
- **Pasar a `main`,** al final. Se pide aparte.

## 2. Qué hay y qué falta

| Parte | Ya construido | Falta |
|---|---|---|
| Lugar en el archivo | Las tablas de documentos, campos y valores existen en obras y bibliotecas desde M1.2.1, con sus candados | Descripción, Comentario, Longitud, Formato y moneda del campo, si apruebas la decisión 1b |
| Guardar y abrir | Se guardan, se leen y se comparan entre dos sesiones. Un documento no cambia de dueño ni de contenido | Leerlos solo cuando se piden. D‑055 lo dejó para esta entrega |
| Protección | Un recurso o proveedor con documentos se desactiva, no se elimina (M1.2.3 y M1.2.5). Eliminar una cotización sin aplicar se deshace con sus documentos | Nada |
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
| **Importar definiciones de campos** de los catálogos, de otra obra o de la biblioteca. No trae valores | [P] aprobado, §10. El folleto (pág. 13) documenta que OPUS importa definiciones entre obras, pero su ejemplo es de vistas del presupuesto y del proyecto: no demuestra que lo haga con los catálogos de recursos ni con bibliotecas |
| **Copiar los valores** junto con el recurso. Es otra operación | [P] aprobado, RN‑68 |
| **Copiar los campos hacia Excel** | [R]: se copia la información de las columnas de la vista (págs. 60, 251 y 252) y un campo es una columna (pág. 38) |
| **Pegar valores de campos desde Excel** | Pegar en la vista: [D] pág. 60. Que alcance a los campos personalizados: [R], el manual no lo muestra ni lo prohíbe. Las reglas: [P] por aprobar, detalle 21 |

### Qué queda fuera

| Función | Etapa o motivo |
|---|---|
| Documentos en conceptos, partidas o la obra completa | No están en el diseño (RN‑56) |
| Ver el documento dentro del programa | No está en el manual ni en el diseño |
| Que un campo cambie un costo | RN‑65: no entran a las fórmulas de costo, para no crear ciclos |
| Campo de lista de opciones. Lo menciona `UI_UX_M1.md`, que es anterior | RN‑65 no lo incluye |
| Buscar por campos o documentos en F5 | §6.4 no lo pide |
| Fórmulas con texto, fechas o condiciones | Detalle 26. Es un límite de NEODAPUS frente a las págs. 35 a 38 |
| Vínculo vivo con Excel, que se actualiza en los dos sentidos | Fuera de alcance: D‑137, punto 4 (págs. 122, 124, 125 y 133) |
| Importar o exportar un archivo de Excel | M1.9 (diseño, §2.2). Copiar y pegar es otra cosa y no lo sustituye |
| Descripción, Comentario, Longitud y Formato en los campos de la hoja | No se tocan en M1.2.8. Queda propuesto en el roadmap, sin etapa |
| Quitar todos los documentos para mandar la obra a un cliente | Es una idea mía. No se propone ahora; ver el riesgo en la sección 11 |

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

### 3.2 Documento alterado, ilegible o ausente

| Caso | Cómo se nota | Qué pasa |
|---|---|---|
| **Alterado** | Sus bytes se leen y miden lo mismo, pero la huella no coincide | La obra abre y se trabaja normal. Ese documento no se abre, no se copia y no se saca. El respaldo se hace, lo lleva tal como está y dice cuál es |
| **Ilegible** | La obra ya está abierta y no se puede leer del archivo, por ejemplo, porque se desconectó la memoria USB | No se abre y se dice que no se pudo leer, sin llamarlo alterado. Se puede volver a intentar. Un respaldo o un «Guardar como» que lo necesite no se termina a medias |
| **Ausente** | Está en la lista, pero en el archivo no hay contenido, o mide otra cosa | **El archivo completo se rechaza como dañado y no se toca.** Es la regla vigente (diseño, §8.4.7, y D‑036), y ya funciona así. Se usa un respaldo |

La versión anterior de este plan decía que la obra siempre abría. Para el tercer caso eso chocaba con la regla aprobada, así que lo corregí y la regla se queda. Un archivo de SQLite con la estructura rota tampoco abre, como hoy.

### 3.3 Cancelar sin dejar nada a medias

| Tarea | El momento en que el cambio se hace |
|---|---|
| Guardar | Al confirmar la transacción de SQLite (RN‑72). Si se cancela o se corta antes, el archivo queda como estaba |
| «Guardar como» y respaldo .zip | Se arma y se comprueba un archivo temporal en la misma carpeta. El cambio es ponerle su nombre final |
| Restaurar | Todo se saca y se comprueba en una carpeta temporal antes de poner el primer archivo (D‑046) |
| Copiar a otra obra o a la biblioteca | La transacción del archivo que recibe (RN‑73). Entran los recursos, sus campos y sus documentos juntos, o no entra nada |

Desde ese momento el botón Cancelar se apaga, porque ya no se puede detener a la mitad. Los temporales se borran al cancelar y, si hubo un corte, al iniciar la próxima vez.

## 4. Cómo funcionan los campos

### 4.1 Reglas generales


- **Nombre.** De 1 a 80 caracteres, distinto de los datos fijos como Clave o Unidad (RN‑66) y de otro campo que valga en el mismo recurso (decisión 2).
- **Descripción y Comentario.** Opcionales, de hasta 256 y 2 000 caracteres. Se ven al definir el campo y al pasar el ratón por su encabezado [P] por aprobar.
- **Eliminar.** Dice cuántos recursos tienen valor, pide confirmar y se deshace completo (RN‑67).
- **Eliminar un recurso.** Los valores no lo impiden (RN‑44); los documentos sí.

### 4.2 Longitud de un texto

OPUS pide la longitud «si el tipo de campo lo permite» y da 256 por omisión en las cadenas [D, págs. 35 y 38]. No dice cómo cuenta, cuál es el máximo ni qué hace con un texto que no cabe. Lo que sigue es [P] por aprobar.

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
- **Un texto demasiado largo que ya venga en el archivo** se conserva, se avisa y se puede leer (detalle 30).

### 4.3 Formato Porcentaje

OPUS dice que un Decimal se puede tratar como Numérico, Moneda o Porcentaje, para mostrarlo [D, págs. 35 y 38]. No dice si se captura 12.5 o 0.125. La regla de NEODAPUS es [P] por aprobar:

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
| `0.125` sin signo | **No se adivina.** Puede ser 0.125% o 12.5%. La columna se detiene y tú eliges entre «son porcentajes» y «son fracciones, multiplicar por 100», con un ejemplo de cada una |
| Más de 100% | Entra, con un aviso |

La pregunta sale cuando algún valor sin signo está entre −1 y 1 y no es cero. Un `12.5%` en un campo que no es de porcentaje se rechaza, como hoy en las cantidades.

**Excel entrega lo que se ve.** Si la celda enseña 13% y guarda 0.125, al copiarla llega `13%`. La vista previa enseña el valor de hoy y el que entraría, para que se note. Falta probarlo con Excel abierto.

### 4.4 Formato Moneda

Todo es [P] por aprobar. El manual ofrece el formato Moneda, pero no dice de qué moneda es [D, págs. 35 y 38].

- **Se elige la moneda.** Al escoger el formato se pide un código de tres letras de la lista oficial (ISO 4217), como en las monedas de la obra (D‑071). Ninguno viene marcado.
- **El código siempre se ve,** en el encabezado y en la celda: «Flete (USD)» y «1,250.00 USD». Nunca un signo $ solo.
- **Es del campo, no de la obra.** No cambia la moneda de la obra, y cambiar la de la obra no cambia la del campo.
- **No se convierte nunca,** ni al mostrar, copiar, pegar o importar.
- **No forma precios.** No entra al costo base, al costo final, a las fórmulas de costo, al historial, a las cotizaciones ni al total de la hoja (RN‑65).
- **Con valores capturados, la moneda no se cambia ni se quita.** Se crea otro campo. Sigue la idea de D‑070: ningún importe cambia de moneda en silencio. Pasar un campo de Numérico a Moneda no toca los números, pero pide confirmar que los que ya están son de esa moneda.
- **Hacia Excel** sale el número sin símbolo y el código va en el encabezado, como hoy los costos.

**En un campo calculado,** el formato Moneda exige elegir la moneda del resultado. El programa revisa las monedas que usa la fórmula: `costo_mn` está en la nacional, `costo_me` en la extranjera, `costo_base` y `costo_final` en la de la obra, y cada campo de dinero en la suya. **Si hay dos distintas, o la del resultado es otra, lo advierte** al definirlo y en Validación. No lo impide, porque puedes traer tu propio factor en la fórmula, y no convierte nada por su cuenta. Un campo numérico sin moneda no cuenta para esa revisión, y la ayuda lo dice.

### 4.5 Fórmulas: qué hay y qué falta

**M1.2.8 usa** los datos del detalle 10, tus campos numéricos, números, + − * / , paréntesis, `redondear`, `abs`, `min` y `max`.

**Reglas propias, que el manual no dice:** un calculado no usa otro calculado, para que no haya vueltas [P] por aprobar en catálogos (en la hoja es D‑031); no entra a las fórmulas de costo ([P] aprobado, RN‑65); si falta un dato no da resultado (decisión 3); y su resultado siempre es un número (detalle 26). Un error enseña «Error» con el motivo y no detiene nada.

**Lo que OPUS documenta y aquí no estará** [D, págs. 12 y 35 a 38]:

- Resultados de texto, sí/no y fecha.
- El residuo (%), las comparaciones y los operadores lógicos.
- Las funciones de condición (IIF), de texto y de fecha, y IVA, RedondearMas, RedondearMenos y Truncar.
- Constantes de texto, variables del usuario, porcentajes de sobrecosto y fórmulas estándar dentro de la fórmula.
- El generador de expresiones con sus siete partes. En su lugar propongo una lista para insertar datos y funciones, con su descripción [P] por aprobar.

Estas ausencias son límites de NEODAPUS. No son restricciones de OPUS.

### 4.6 Importar definiciones y copiar valores

Son dos operaciones distintas y así se llaman en pantalla.

| | Importar campos | Copiar un recurso |
|---|---|---|
| **Qué trae** | La definición: nombre, descripción, comentario, tipo, longitud, formato, moneda, decimales y fórmula | El recurso y los valores de sus campos |
| **Trae valores** | No | Sí |
| **En OPUS** | [D] folleto pág. 13: importa definiciones entre obras y enumera nombre, tipo, longitud y fórmula; descripción y comentario salen en su figura. No demuestra que lo haga con campos de catálogos de recursos | No documentado |
| **De otra obra** | [P] aprobado, §10. Que incluya formato y moneda, [P] por aprobar | [P] por aprobar, detalle 22 |
| **De la biblioteca** | [P] aprobado, §10 | [P] aprobado, RN‑68 |
| **Si el campo ya existe** | No se toca, y se dice | No se toca. El valor pasa solo si cumple las cinco condiciones de abajo |

**Cuándo pasa un valor.** Se cumplen las cinco, o no pasa:

1. **Mismo nombre,** sin distinguir mayúsculas ni acentos, y que el campo valga para esa naturaleza. Nunca por parecido ni por el número interno.
2. **Mismo tipo.** Un texto «12» no entra en un campo de número.
3. **Mismo formato.** Un 12.5 numérico no entra en un porcentaje.
4. **Misma moneda,** si es de dinero. No se convierte.
5. **Cabe en la longitud** del destino. No se recorta.

Los decimales del destino solo cambian cómo se ve; el número pasa completo. Los calculados no llevan valor: se calculan en el destino con sus datos.

**La vista previa dice uno por uno qué campos no pasan** y por cuál de las cinco razones, con cuántos recursos afecta. El recurso se puede copiar sin ellos o se cancela. Si el campo no existe en el destino, se ofrece crearlo con la definición del origen (RN‑68). Una fórmula solo se importa si existen los campos que usa.

### 4.7 Pegar valores desde Excel

Es la misma ventana del pegado de recursos, con sus reglas ya aprobadas (RN‑07 a RN‑07e). **No es la Liga Office ni un vínculo con Excel:** se pega una vez y los dos quedan separados. Para los campos, todo esto es [P] por aprobar, menos lo que cita al manual:

1. **La vista previa sale siempre.** Enseña cada columna con su destino, y el destino se puede cambiar. Nada se aplica hasta que presionas Pegar.
2. **El encabezado solo sugiere.** Si es el nombre exacto de un campo, con o sin su moneda, lo propone. No evita la revisión.
3. **Sin encabezado, el orden de la vista solo sugiere** a qué columna va cada una [D, pág. 60, el orden]. Si alguna iría a un campo personalizado, Pegar queda apagado hasta que confirmes los destinos.
4. **«Precio» no se adivina.** Si tienes un campo que se llama igual que un encabezado de costo, como «Precio» o «Importe», la columna queda en «Elija qué es» con las dos opciones a la vista: el costo del recurso con su moneda, o tu campo. Un campo nunca llena un costo por su cuenta, ni al revés.
5. **Cada valor se revisa como en la ficha:** tipo, longitud, fecha, sí/no, porcentaje y moneda. «1,250 USD» no entra en un campo en MXN. Un «$» solo no dice la moneda: si el encabezado tampoco la dice, se confirma antes.
6. **Configuración regional.** Los números se leen como en México: 1,234.50. Si en una columna aparece algo que solo puede ser de otra región, como 1.234,50 o 12,5, **se detiene la columna completa** y se dice, porque los demás números también podrían leerse mal. Las fechas se leen día/mes/año o año-mes-día. Una como 01/25/2026 detiene la columna igual. Las que pueden ser cualquiera de las dos, como 01/02/2026, se enseñan con el mes en letra.
7. **Una celda vacía no borra** (D‑121). Para borrar un valor se hace en la ficha o en la celda.
8. **No se pega en un calculado y no se crean campos.** Una columna así se enseña como «(no usar)» y se dice por qué.
9. **Nada queda a medias sin decirlo.** Un renglón con un dato malo se rechaza completo, también su costo. Antes de aplicar se ve cuántos entran y cuáles no; el botón dice «Pegar 48 de 50» y al terminar queda la lista. Se puede cancelar y corregir en Excel.
10. **Un solo Ctrl+Z** regresa todo lo pegado.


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
| **Una columna de números tuya podría confundirse con un precio** al pegar en otra lista lo que copiaste | Nunca se adivina (sección 4.7, reglas 1 a 5). El pegado fue donde más fallas hubo en M1.2.4 |
| **La copia de un recurso con otra clave** (arrastrándolo) no lleva documentos (D‑122) | Se queda igual. Sus campos sí se copian, como hoy |
| **Dos ventanas de NEODAPUS abiertas** usarían carpetas temporales parecidas | Cada una tiene la suya. Al iniciar no se borra la de otra que siga abierta |

## 6. Formato de los archivos

Estas reglas de compatibilidad son de NEODAPUS. No describen a OPUS.

**Con la decisión 1a o 1b hay un solo cambio:** obra del 8 al 9 y biblioteca del 3 al 4. Las dos hacen el mismo cambio de número; la 1b agrega más columnas a la tabla de campos: descripción, comentario, longitud, formato y moneda. No toca recursos, precios, historial, la hoja ni los campos de la hoja.

| Situación | Qué pasa |
|---|---|
| M1.2.8 abre una obra 1 a 8 o una biblioteca 1 a 3 | Abre, con el mismo costo al centavo. **Abrir no cambia el archivo** (§8.5) |
| La guardas con M1.2.8 | Pasa al formato 9 o 4 y conserva su identidad. Desde ahí las versiones anteriores ya no la abren. Conviene respaldar antes, y la entrega lo va a decir |
| El guardado se corta | Queda como estaba, en su formato anterior |
| M1.2.7 o anterior abre un archivo ya guardado con M1.2.8 | Lo rechaza, dice que es de una versión más nueva y no lo toca |
| M1.2.7 busca con F5 en una biblioteca ya guardada con M1.2.8 | Tampoco la abre. Si usas dos computadoras, actualiza las dos antes de guardar la biblioteca |
| Un campo de texto que ya venía en el archivo | Toma la longitud máxima, 2 000, para que ningún valor quede fuera |
| Un campo de número que ya venía | Queda como Numérico, sin moneda. No se adivina si guarda dinero |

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

## 8. Casos que intentan romperlo

Se escriben antes que el programa. Un segundo cálculo independiente lee el archivo guardado por su cuenta y compara documentos byte por byte, valores, precios y total. Cada caso revisa tres cosas: el resultado, que los datos sigan íntegros y que nada haya quedado a medias. Se pondrán errores a propósito: si uno pasa sin que falle una prueba, falta una prueba.

| Se intenta | Debe pasar |
|---|---|
| Un PDF de 25 MB exactos y uno con 1 byte más; llegar a 300 MB exactos y pasarse por 1 byte | Los exactos entran. Los otros se rechazan y se dice por cuánto se pasan |
| Un archivo que crece mientras se lee, uno de 0 bytes, uno bloqueado y uno de OneDrive sin descargar | Se rechaza con su motivo. No queda nada a medias |
| Un programa renombrado a .pdf; un DOCX con macros renombrado; un ZIP renombrado a .xlsx; un XLSX hecho para inflarse al abrirlo | Se rechazan. La revisión no descomprime sin límite |
| HEIC, CSV de Excel con acentos, DXF antiguo y DWG de varias versiones | Entran y se abren (decisión 5) |
| Nombres con carpeta, reservados, con punto al final, de 180 y 181 letras, y con acentos | Solo pasan los válidos, y conservan sus acentos |
| Agregar, cerrar sin guardar y abrir | El documento no está y no queda copia temporal |
| Agregar, guardar, quitar, guardar, Ctrl+Z, rehacer, cerrar y abrir, en cualquier orden | Regresa el mismo documento, byte por byte |
| Quitar un documento, guardar y usar «Guardar como»; buscar su contenido en los dos archivos y en un .zip | En el archivo nuevo no aparece ningún pedazo. En el anterior y en el .zip puede aparecer, y ningún mensaje dice lo contrario |
| Cambiar los bytes, la huella o el nombre con otro programa | No se abre y se dice cuál. Lo demás funciona |
| «Guardar como» con la memoria USB del original desconectada, o con el original cambiado por otra sesión | No se guarda a medias, se dice qué faltó y la sesión sigue abierta |
| Dos sesiones: una quita un documento y la otra lo abre o guarda | Se dice que otra sesión cambió el archivo. No se escribe nada (D‑058) |
| Corte de luz y disco lleno al guardar un documento grande, al respaldar y al copiar a la biblioteca | Quedan los datos del último guardado completo. No queda un .zip a medias |
| Respaldar y restaurar una obra y una biblioteca con documentos, uno de ellos alterado | Todos iguales byte por byte. El alterado se nombra (detalle 18) |
| Cerrar NEODAPUS con el PDF abierto; dos ventanas a la vez; reiniciar después de un corte | Se borra al iniciar. No se toca la carpeta de la otra ventana |
| Eliminar un recurso, proveedor o cotización con documentos, con la ventana y con otro programa | El recurso y el proveedor se desactivan. La cotización sin aplicar se elimina completa y se deshace completa (RN‑42) |
| Quitar el único documento de un recurso y eliminarlo | Se puede, si no tiene otra información relacionada (RN‑44) |
| Copiar un recurso con documentos cuando el destino ya va en 290 MB | La casilla empieza sin marcar. Al marcarla se avisa que no caben, antes de confirmar |
| Copiar un recurso con documentos sin tocar la casilla; marcarla, copiar y volver a abrir la ventana | No viaja ninguno y se ve cuántos son y cuánto pesan. La segunda vez empieza otra vez sin marcar |
| Abrir un documento desde un disco sin NTFS o cuando la marca de internet no se puede poner | Se abre. No se dice que está protegido |
| Copiar entre archivos donde el mismo número interno es otro campo u otro documento | Llega lo suyo, comparado uno por uno |
| Campo con el mismo nombre y otro tipo, con mayúsculas o acentos distintos, y con el nombre de un dato fijo | No se mezclan y se dice por qué |
| Costo por kilo sin peso, con peso 0, sin precio, con error en el costo final, y en una herramienta porcentual | «Falta…» o «Error» con su motivo. Nunca un número inventado |
| Una fórmula que usa otro calculado, un campo borrado o a sí misma; usar un campo en una fórmula de costo | Se rechaza |
| Eliminar un campo con 5 000 valores y deshacer; convertir un recurso de naturaleza | Regresan todos. Al convertir, se avisa lo que se pierde |
| Texto de 256 y de 257 caracteres; los ejemplos de la sección 4.2 por captura, pegado, importación y copia | Miden lo mismo en las cuatro y en el archivo. El de 257 no entra y no se recorta |
| Reducir la longitud a 50 con tres textos más largos | Se rechaza y dice cuáles tres recursos. No cambia ninguno |
| Porcentaje: 12.5, 12.5%, 0.125 con y sin signo, 1250%; copiar a Excel y regresar; usarlo en una fórmula | Lo que dice la sección 4.3. Nunca se multiplica por 100 sin que lo elijas |
| Campo en USD junto a un costo en MXN; cambiar la moneda de la obra; cambiar la del campo con valores; una fórmula con dos monedas | Ningún importe, precio ni total cambia. La del campo no se cambia. La fórmula advierte |
| Un campo llamado «Precio» y una hoja con ese encabezado; la misma hoja sin encabezados | Se pregunta. Pegar queda apagado hasta contestar |
| Columna con 1.234,50 o con 01/25/2026 entre datos buenos | Se detiene la columna completa y se dice |
| Pegar 50 renglones con dos malos, celdas vacías y una columna de un calculado | Dice «48 de 50» y cuáles dos no. Las vacías no borran. Un Ctrl+Z regresa los 48 |
| Importar campos con el mismo nombre y otro formato o moneda | El que ya existe no se toca y se dice. No llega ningún valor |
| Homologar con documentos y campos en los dos; guardar, cerrar, abrir y revertir | La vista previa nombra lo que queda fuera. Al revertir, cada quien tiene lo suyo, byte por byte |
| Dos recursos con campos iguales y la misma cantidad de documentos | No salen como duplicados por eso. Se aclara que la cantidad no demuestra que sean los mismos |
| Dos documentos con la misma huella y contenido distinto, simulados en la prueba | Se comparan byte por byte y entran los dos |
| El mismo contenido con otro nombre; el mismo nombre con otro contenido; el mismo documento en dos recursos | El primero se avisa y no se repite. En los otros dos entran, y nada se reemplaza |
| Un documento alterado, uno que no se puede leer y uno sin contenido | Cada uno con su mensaje y su resultado (sección 3.2) |
| Copiar un recurso con diez campos: uno de otro tipo, uno de otro formato, uno en otra moneda, uno más largo y uno que solo se parece en el nombre | Pasan cinco. Los otros cinco se nombran uno por uno, con su razón. Ningún campo del destino cambia |
| Un campo con una fórmula mal formada; abrir, guardar y volver a abrir | Sale «Error» y el dato original sigue igual |
| Cancelar o cortar justo antes y justo después del momento de la sección 3.3, en las cuatro tareas | Antes: nada cambió y no quedan temporales. Después: está completo |
| Obras de los formatos 1 a 8 y bibliotecas 1 a 3; una del formato siguiente | Abren y calculan igual. La del futuro se rechaza |
| «THWN / 2», «THWN/ 2», «THWN /2», las tres con XHHW, contra THWN y THWN‑2; «THWN / 2/0»; «THHN / THWN‑2» | Las seis primeras se resaltan y no descartan. Las otras dos quedan como hoy |
| Cancelar en cualquier ventana antes de aplicar | No cambia nada y Ctrl+Z no gana pasos |

## 9. Orden de trabajo

No se pasa a un paso si el anterior tiene fallas graves abiertas. Al terminar cada paso te aviso, y no pasa una hora de trabajo sin noticias.

| Paso | Qué se construye | Se da por bueno cuando |
|---|---|---|
| Antes de empezar | Tus decisiones en la bitácora, en el diseño (sección 12) y en el roadmap | Los documentos dicen lo mismo |
| 1. Casos y reglas | Sin pantallas: límites, nombres, tipos por firma, huella, longitud, porcentaje, moneda, reglas de campos y fórmulas, «THWN / 2» y el segundo cálculo | Se detectan todos los errores puestos a propósito. «THWN / 2» da lo que dice la sección 8 y los demás aislamientos no cambian |
| 2. Documentos en el archivo | El cambio de formato, leer solo lo que se pide, guardar, «Guardar como», dos sesiones, los cuatro niveles de la sección 3.1, respaldo .zip de obras y bibliotecas en segundo plano | Un PDF de 25 MB se guarda, se respalda, se restaura y conserva su huella. Pasan los cortes y las obras anteriores |
| **3. Medición** | Los casos de documentos de la sección 7, en Linux y Windows | Tienes los tiempos y la memoria. **Se detiene hasta que decidas los límites** |
| 4. Documentos en pantalla | Adjuntar, columna, ventana, ficha, panel, proveedores, cotizaciones, abrir y guardar una copia | Pasan los casos de documentos, también con el .exe de Windows |
| **5. Primera revisión independiente** | Otra sesión intenta romper los pasos 1 a 4 | Sin fallas graves. Se corrige junto |
| 6. Campos | Definirlos, capturarlos, calcularlos, columnas, filtros, importar definiciones y pegar valores desde Excel. Se mide con 50 000 recursos | Pasan los casos de campos. Decides su límite de tiempo |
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
| Un documento alterado dentro del archivo se detecta al abrirlo. Alterado, ilegible y ausente se distinguen | Diseño, §10, y detalle 18 |
| La copia temporal se borra al cerrar. Un documento no guardado desaparece al cerrar sin guardar | Diseño, §10 |
| Quitar un documento se deshace. Un campo calculado se evalúa y eliminarlo se deshace con sus valores | Diseño, §10 |
| Se importan definiciones de campos de otra obra y de la biblioteca, sin valores | Diseño, §10 |
| La longitud mide lo mismo en captura, pegado, importación, copia y archivo | Decisión 1 |
| Ningún pegado aplica una columna de campo sin que su destino se haya visto, y se deshace con un Ctrl+Z | Detalle 21 |
| Abrir una obra no carga el contenido de sus documentos, tampoco al buscar en ella con F5 | D‑055 |
| Ningún precio, costo, fecha, moneda, unidad ni total cambia por usar documentos o campos, comprobado con el segundo cálculo | Agregado. Se apoya en RN‑65 |
| Ningún documento se pierde ni cambia un byte al guardar, copiar, respaldar o cortar la luz | RN‑57, RN‑63 y D‑037 |
| Se cumplen tus decisiones 1 a 30, cada una con su prueba | Sección 1 |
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
8. Crea «Merma» con formato Porcentaje y «Flete» con formato Moneda en USD. Copia la lista a Excel, revisa que diga 12.5% y no 1250%, cambia dos valores y pégala de regreso.
9. Envía ese material a tu biblioteca marcando «Traer sus documentos», y tráelo a otra obra sin marcarla.
10. Respalda en .zip la obra y la biblioteca, y restáuralas en otra carpeta.

## 11. Riesgos que quedan

| Riesgo | Cómo se cuida |
|---|---|
| **Mandar la obra a un cliente con cotizaciones de proveedores adentro.** El archivo lleva todos sus documentos | Revisar y quitar los que no deban ir, usar «Guardar como» y mandar ese archivo nuevo, no el anterior ni un .zip de él (sección 3.1). Una entrega automática «sin documentos» no está en el plan |
| **Creer que un documento quitado ya no existe** | El mensaje al quitarlo lo dice. No se promete borrado seguro |
| **Confundir un campo de dinero con un precio** | Moneda elegida y siempre a la vista, sin conversión y fuera de todo costo (sección 4.4) |
| Obras pesadas, lentas en OneDrive, USB o correo | El límite de 300 MB, el aviso a los 240 y la medición |
| Un documento malicioso que sí es un PDF o un Word válido | Lista cerrada, sin macros y solo lectura. La marca de archivo de internet ayuda en algunos programas y no garantiza nada (decisión 8). NEODAPUS no es un antivirus |
| Que Windows no tenga con qué abrir un tipo, como HEIC o DWG | Se dice, y se puede guardar una copia |
| Leer documentos solo al pedirlos hace que la obra dependa de su archivo mientras está abierta | Detalle 19 y sus casos |
| Con la decisión 1a o 1b, no poder regresar a M1.2.7 | La entrega lo dice y conviene respaldar antes. No hay otra ruta de regreso (sección 6) |
| Tus pruebas pendientes en Windows: 31 pasos de M1.2.5 a M1.2.7 y la de M1.2.4 con Excel abierto | Lo que salga se corrige primero, porque los pasos 4 y 7 se apoyan en cotizaciones y biblioteca |

## 12. Qué cambiaría en el diseño

Las reglas aprobadas del diseño siguen igual. En `DISEÑO_M1.2.md`, §5.12, anoté estas propuestas como **pendientes**, para que los documentos no se contradigan. Si apruebas el plan, pasan a las reglas antes de construir.

| Línea | Qué le falta o qué choca | Con qué se resuelve |
|---|---|---|
| RN‑65 y §3.12 | §3.12 reconoce que OPUS pide descripción, comentario, longitud y formato [D], y RN‑65 los omite sin decirlo | Decisión 1, detalle 26 y secciones 4.2 a 4.5 |
| RN‑66 | «Único en su alcance» deja dos campos iguales en un mismo recurso | Decisión 2 |
| RN‑65 y RN‑24 | No dice qué pasa con un dato vacío. RN‑24 y D‑031 dan respuestas opuestas para otros casos | Decisión 3 |
| RN‑59 | Pide texto UTF‑8 y deja fuera el CSV normal de Excel | Decisión 5 |
| §9.5 | El .zip de bibliotecas no tiene entrega | Decisión 6 |
| §11.2 | Lista el caso de 0 bytes sin decir el resultado | Detalle 13 |
| RN‑68 | Solo habla de la biblioteca y de campos, y no dice qué pasa si el valor no cabe o su moneda es otra | Decisión 4, detalles 22 y 23 y sección 4.6 |
| RN‑07 a RN‑07e | No hablan de campos personalizados | Detalle 21 y sección 4.7. Las reglas de los costos no cambian |
| RN‑58, RN‑60 y RN‑62 | Se completan | Decisiones 7 y 8, detalles 13 a 19 y 28 |
| §8.3 y §8.5 | Las columnas nuevas y el cambio de formato | Decisión 1 y sección 6 |
| §6.7 | «THWN / 2» | Decisión 9. La tabla de escrituras vive en `PLAN_M1.2.7.md`; se anota en la bitácora y ese plan cerrado no se cambia |

**No cambian** DP‑7, DP‑15, DP‑17 ni las reglas de precios, cotizaciones, biblioteca y homologación.

## 13. Qué demuestra cada referencia de OPUS

**No tengo OPUS funcionando.** El manual y el folleto demuestran que una función está documentada, no cómo se comporta en cada caso. Leí estas páginas en imagen, con sus figuras.

| Referencia | Qué demuestra | Qué no demuestra |
|---|---|---|
| Manual, pág. 121 | Adjuntar un archivo a un recurso, la columna «Documentos adjuntos» con su cantidad y la ventana con Abrir y Eliminar | Si guarda el archivo o solo su ruta, tamaños, tipos rechazados, qué pasa al copiar el recurso, y documentos de proveedores o cotizaciones |
| Manual, pág. 10 | El catálogo de equipos admite campos definidos por el usuario | Que funcione igual en los demás catálogos |
| Manual, págs. 32 a 34 | Calculados y Personalizados están en la pestaña Vista, que sirve «en general» para todas las vistas. Cada columna acepta un prefijo y un sufijo | La moneda de un importe |
| Manual, págs. 35 a 38 | Calculados: nombre, descripción, comentario, 7 tipos de dato, longitud, formato y fórmula, con 20 operadores y 23 funciones. Personalizados: lo mismo, sin fórmula en su lista | Cómo cuenta la longitud, su máximo, la moneda del formato, cómo se captura un porcentaje, y si un calculado usa otro |
| Manual, pág. 12 | Las fórmulas incluyen variables del usuario, porcentajes de sobrecosto y fórmulas estándar | Su sintaxis |
| Manual, pág. 60 | Copiar un renglón hacia Excel. Pegar en la vista por posición: con clave da de alta y sin clave solo actualiza | Que se pueda pegar en un campo personalizado |
| Manual, págs. 66 a 70 | Buscar, agrupar, ordenar y filtrar por las columnas de la vista | Que incluya las de campos personalizados |
| Manual, págs. 251 y 252 | Pasar una vista completa a Excel copiando y pegando. El ejemplo es la hoja de presupuesto | Que incluya campos personalizados |
| Manual, págs. 122 a 134 | Liga Office: exportar, importar y, aparte, vincular celdas que se actualizan entre los dos. La lista para importar catálogos no trae campos personalizados | Que el vínculo sea necesario para importar. La pág. 133 lo pregunta aparte |
| Manual, págs. 243 y 244 | Actualizar precios desde un archivo de Excel, por clave y unidad | Relación con campos personalizados |
| Folleto, pág. 13 | Importar definiciones de campos de otra obra: nombre, tipo, longitud y fórmula, con su vista. La ventana enseña también descripción y comentario | Que funcione con los campos de los catálogos de recursos (su ejemplo trae las vistas del presupuesto y del proyecto), que traiga valores o formato, que acepte bibliotecas, y qué hace con un nombre repetido |
| Folleto, pág. 21 | Lo mismo en otro módulo: «la configuración llega armada» | Lo mismo |

**Fuentes que no son de OPUS:** que `length()` cuenta puntos de código, y qué hace `secure_delete`, está en la documentación de SQLite (`lang_corefunc.html` y `pragma.html`). Lo de 10 y 1000% está en «Format numbers as percentages in Excel», y los límites de la marca de internet en «Macros from the internet are blocked by default in Office», las dos de Microsoft.

**Falta probar en la práctica:** todo lo de Excel, con Excel abierto en Windows; y la marca de internet, en Windows. Lo que falta saber de OPUS está en `TRAZABILIDAD_M1.2.8.md`, sección 5.
