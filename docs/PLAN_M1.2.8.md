# M1.2.8: documentos adjuntos y campos personalizados del catálogo

> **Estado: subido para revisión el 27/12/2026, sin aprobar.** Está en la rama `revision/m1.2.8` para que Antonio lo revise con ChatGPT. No se ha programado nada, y subirlo no aprueba ninguna de sus 30 decisiones ni autoriza construir. Está revisado sobre `main` en `153e09b`, con M1.2.7 cerrada. Las reglas RN, DP y § están en `DISEÑO_M1.2.md` (revisión 2.24) y las D en `BITACORA.md`.

Al terminar esta entrega vas a poder guardar dentro de la obra la ficha técnica de un cable, la foto de un equipo o la cotización de un proveedor, y agregar a tus catálogos los datos que te falten, como calibre, norma o costo por kilo.

**En M1.2.8 no cambia ningún importe.** Los documentos y los campos no entran en ningún precio, costo final ni total de la hoja.

La referencia funcional es el manual original de OPUS, Módulo 1. Las páginas son las impresas (en el PDF, súmale 2). «Folleto» es Novedades OPUS 27. Cada punto lleva una marca:

- **[D]** Documentado en OPUS, con su página.
- **[R]** Se deduce de algo que el manual documenta, y se dice de qué (diseño, §0.4).
- **[P] aprobado** Regla propia de NEODAPUS que ya aprobaste en el diseño o en la bitácora.
- **[P] por aprobar** Propuesta de este plan. Todas están en la sección 1, con su número. Ninguna se construye sin tu aprobación.

## 1. Todas tus decisiones

Son 30, en una sola lista. Las primeras nueve cambian lo que vas a ver o cómo quedan tus archivos, y necesitan tu respuesta. De la 10 a la 30 son detalles que el manual y el diseño no resuelven: puedes aprobarlos juntos y decirme cuáles no. Todas son **[P] por aprobar**.

### Nueve por contestar

| # | Asunto | Lo que recomiendo |
|---|---|---|
| 1 | Datos de cada campo | Agregar Descripción y Comentario, como OPUS |
| 2 | Mismo nombre en «Todos» y en un catálogo | No permitirlo |
| 3 | Un campo calculado al que le falta un dato | No dar resultado y decir qué falta |
| 4 | Documentos al copiar un recurso a otro archivo | Llevarlos, con una casilla para no hacerlo |
| 5 | Tipos de archivo | Agregar la foto HEIC del iPhone y los textos que guarda Excel en español |
| 6 | Respaldo .zip de bibliotecas | Incluirlo en esta entrega |
| 7 | «Guardar una copia…» de un documento | Agregarlo |
| 8 | Cómo se abre un documento en Windows | Usar la biblioteca de código «open» y abrir como archivo de internet |
| 9 | «THWN / 2» con espacios | Tratarla como ambigua, igual que «THWN 2» |

**1. Datos de cada campo.** Al crear un campo, OPUS pide nombre, descripción, comentario, tipo, longitud y formato [D, pág. 38], y los importa entre obras [D, folleto pág. 13]. El diseño solo dejó nombre, tipo y decimales, y no dijo por qué (RN‑65).

- **a) Agregar Descripción y Comentario. Es lo que recomiendo.** Sirven para que dentro de un año sepas qué se captura en «REGISTRO Y AUT». Cambia el formato: la obra pasa del 8 al 9 y la biblioteca del 3 al 4. Un archivo guardado con M1.2.8 ya no abre en versiones anteriores (sección 6).
- **b) También Longitud y Formato.** Queda más parecido a OPUS. No lo recomiendo: el formato Moneda pone un signo de pesos sin decir de cuál moneda, y un número así se puede tomar por un precio. Cambia el formato igual que la a.
- **c) Dejarlo como está en el diseño.** No cambia el formato. Si después los quieres, habrá que cambiarlo entonces.

**2. Mismo nombre en «Todos» y en un catálogo.** Un campo puede ser para todos los recursos o para una naturaleza (RN‑64). El diseño pide nombre único «en su alcance» (RN‑66). Lo probé: hoy entran un «Calibre» para Todos y otro «calibre» para Materiales. Un material tendría los dos y una fórmula con `[Calibre]` no sabría cuál usar.

- **a) No permitirlo. Es lo que recomiendo.** Dos catálogos distintos sí pueden repetir nombre, como «Color» en Materiales y en Equipo.
- **b) Permitirlo** y que gane el del catálogo. Es fácil leer el que no es.

**3. Falta un dato en un campo calculado.** Ejemplo: costo por kilo, en un recurso sin peso. Ni el manual ni el diseño dicen qué pasa.

- **a) No da resultado y dice «falta Peso». Es lo que recomiendo.** Es la regla de los índices en las fórmulas de costo (RN‑24).
- **b) Cuenta como 0,** como en los campos de la hoja (D‑031). Daría resultados que parecen buenos y no lo son.

La hoja no cambia con ninguna de las dos.

**4. Documentos al copiar a otro archivo.** El diseño dice qué pasa con los campos (RN‑68), pero no con los documentos. Hoy no viajan y la vista previa lo avisa.

- **a) Viajan con el recurso nuevo. Es lo que recomiendo.** La vista previa dice cuántos son y cuánto pesan, con la casilla «Traer sus documentos» marcada. Vale en los dos sentidos, entre obra y biblioteca, y de otra obra. Si solo actualizas el precio de uno que ya existe, no se lleva ninguno.
- **b) Lo mismo, con la casilla sin marcar.**
- **c) No viajan.** La ficha técnica que guardes en la biblioteca no llegaría a tus obras.

**5. Tipos de archivo.** OPUS acepta documentos «en diferentes formatos» [D, pág. 121]. NEODAPUS usa una lista cerrada, por seguridad (DP‑7 y RN‑59): PDF, PNG, JPG, GIF, WEBP, TIFF, BMP, DOCX, XLSX, PPTX, ODT, ODS, TXT, CSV, DXF y DWG. Le faltan dos casos comunes:

- **5a) HEIC,** como guarda sus fotos el iPhone si no se cambió su ajuste.
- **5b) Textos que no son UTF‑8.** «CSV (delimitado por comas)» de Excel en Windows usa otra codificación, y los DXF antiguos de AutoCAD también. Con la regla actual se rechazan si traen acentos.

Recomiendo agregar los dos. Siguen fuera XLS y DOC, porque pueden llevar macros, y ZIP, XML, video y programas. Para un XLS, se guarda como XLSX o PDF. Si guardas el XML de tus facturas, dímelo y lo agrego a la lista.

**6. Respaldo .zip de bibliotecas.** El diseño lo prevé (§9.5) pero no dice en qué entrega. Hoy el .zip solo acepta obras. Recomiendo hacerlo aquí, porque desde esta entrega tus fichas técnicas van a vivir en la biblioteca. La otra opción es M1.2.9; mientras, se respalda copiando el archivo.

**7. «Guardar una copia…».** Para sacar un documento a una carpeta y mandarlo por correo. OPUS solo tiene Abrir y Eliminar [D, figura de la pág. 121]. Sin esto, habría que abrirlo y guardarlo desde su programa. Recomiendo agregarlo.

**8. Abrir en Windows.** Rust no trae cómo abrir un archivo con su programa sin pasar por la línea de comandos, que el diseño prohíbe (RN‑60).

- **8a) La biblioteca de código «open»** usa la función propia de Windows para eso. Es gratuita y trae otras tres piezas chicas. La comparé con «opener», que hace lo mismo y trae más de veinte. Se suma a `sha2`, que ya aprobaste (DP‑17).
- **8b) Marcar la copia como «archivo de internet».** Así Word y Excel la abren en vista protegida, donde nada se ejecuta hasta que tú lo permitas. Cuesta un clic más si quieres imprimir o editar.

Recomiendo las dos. Se pueden aprobar por separado.

**9. «THWN / 2» con espacios.** Es el pendiente D‑5 de M1.2.7 (D‑172). Hoy se lee como THWN y descarta a THWN‑2, así que un repetido puede no salir. Recomiendo tratarla como «THWN 2»: se resalta y no descarta. Vale igual para «THWN/ 2», «THWN /2» y las mismas con XHHW. No cambian «THWN / 2/0», que trae un calibre completo, ni «THHN / THWN‑2», que son dos aislamientos.

### Veintiún detalles para aprobar juntos

| # | Asunto | Propuesta |
|---|---|---|
| 10 | Nombres dentro de las fórmulas | `costo_mn`, `costo_me`, `costo_base`, `costo_final`, `peso`, `indice1` a `indice6` y `[tu campo]`. En las fórmulas de costo, `costo_nacional` ya significa otra cosa (el costo convertido), por eso no se repite |
| 11 | Cambiar o eliminar un campo | Como en la hoja: renombrarlo corrige las fórmulas que lo usan; no se elimina si una fórmula lo usa; no cambia de tipo si ya tiene valores |
| 12 | Homologados e inactivos | En un homologado, documentos y campos solo se consultan. En un inactivo sí se editan, como su ficha |
| 13 | Archivo vacío y nombres | Uno de 0 bytes no se agrega. Los nombres reservados de Windows se rechazan también con extensión, como «CON.pdf», y también COM¹, COM², COM³, LPT¹, LPT² y LPT³. Un signo que invierte el texto para esconder la extensión también se rechaza |
| 14 | El mismo documento dos veces | Con el mismo contenido y el mismo dueño, no se agrega otra vez y se dice. Con el mismo nombre y otro contenido, sí, con su fecha |
| 15 | Cambios hechos al abrir | Lo que se abre es una copia. Si la editas, no regresa a la obra: se guarda aparte y se agrega como documento nuevo. La ventana lo dice |
| 16 | Documento quitado | Al guardar, su contenido se borra de verdad del archivo. Mientras no cierres la obra, queda aparte para Ctrl+Z. El archivo no se hace chico hasta «Guardar como», y se dice |
| 17 | Quitar el documento de una cotización con precios aplicados | Se puede, porque quizá te equivocaste de archivo. La confirmación dice qué precios respalda |
| 18 | Un documento alterado o dañado | La obra abre y se trabaja normal. Ese documento no se abre. El respaldo se hace y avisa cuál es |
| 19 | «Guardar como» cuando ya no está el archivo original | No se guarda a medias. Se dice qué documentos no se pudieron leer |
| 20 | Qué columnas se ven | En Todos, solo los campos para todos. En cada catálogo, también los suyos. «Documentos adjuntos» se puede filtrar por con y sin documentos |
| 21 | Pegar desde Excel | Los campos se copian hacia Excel, pero no se capturan pegando. Si el encabezado trae uno, esa columna se reconoce, no se usa y se dice |
| 22 | Campos entre archivos | RN‑68 habla de copiar de la biblioteca. Vale igual desde otra obra y al enviar a la biblioteca |
| 23 | Comparar con la biblioteca | Los campos salen como un dato más, sin marcar. De los documentos solo se dice cuántos tiene cada lado |
| 24 | Homologar | La vista previa cuenta documentos y campos del sustituido. No pasan al que se queda |
| 25 | Dónde se definen los campos | En la vista Campos que ya existe, con una parte para la hoja y otra para los catálogos. En una biblioteca solo sale la de catálogos |
| 26 | Resultado de un campo calculado | Siempre es un número, redondeado como en la hoja. OPUS también admite texto, fecha y sí/no [D, págs. 35 a 38]; eso queda fuera |
| 27 | Qué se captura en un campo | Un texto admite hasta 2 000 letras. Sin capturar es distinto de No, de 0 y de $0.00 |
| 28 | Descripción de cada documento | Opcional. Su lugar ya existe en el archivo. La lista enseña nombre, descripción, tamaño y fecha |
| 29 | Tareas largas | Respaldar, restaurar, copiar y guardar con documentos corren sin congelar la ventana, con avance. Se pueden cancelar, menos el guardado cuando ya empezó a escribir |
| 30 | Un campo mal formado que viene de otro programa | La obra abre, se avisa en Validación y el campo sale como «Error». No se corrige solo |

### Lo que vas a decidir después

- **Los límites de tiempo y memoria,** cuando te presente la medición del paso 3. El trabajo se detiene ahí.
- **Pasar a `main`,** al final. Se pide aparte.

## 2. Qué hay y qué falta

| Parte | Ya construido | Falta |
|---|---|---|
| Lugar en el archivo | Las tablas de documentos, campos y valores existen en obras y bibliotecas desde M1.2.1, con sus candados | Descripción y Comentario, si apruebas la decisión 1a |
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
| **Campos** de texto, número, fecha, sí/no y calculados, para todos o para una naturaleza | [D] págs. 35 a 38, y pág. 10 para equipo. Los cinco tipos: [P] aprobado, RN‑65 |
| **Capturarlos** en la ficha, en la celda y a varios recursos a la vez | [P] aprobado, §6.2 |
| **Usarlos como columna,** para ordenar, filtrar y agrupar | [D] pág. 38: referirlo como una nueva columna |
| **Importar campos** de otra obra o de la biblioteca | [D] folleto pág. 13. Desde la biblioteca: [P] aprobado, §10 |
| **Copiar los valores** con el recurso | [P] aprobado, RN‑68 |

### Qué queda fuera

| Función | Etapa o motivo |
|---|---|
| Documentos en conceptos, partidas o la obra completa | No están en el diseño (RN‑56) |
| Ver el documento dentro del programa | No está en el manual ni en el diseño |
| Que un campo cambie un costo | RN‑65: no entran a las fórmulas de costo, para no crear ciclos |
| Campo de lista de opciones. Lo menciona `UI_UX_M1.md`, que es anterior | RN‑65 no lo incluye |
| Buscar por campos o documentos en F5 | §6.4 no lo pide |
| Fórmulas con texto, fechas o condiciones | Detalle 26 |
| Quitar todos los documentos para mandar la obra a un cliente | Es una idea mía. No se propone ahora; ver el riesgo en la sección 11 |

## 3. Cómo funcionan los documentos

1. Eliges el archivo. El programa lee sus bytes reales, no el tamaño que dice el sistema, y revisa nombre, peso y tipo (RN‑56, RN‑58 y RN‑59).
2. **El tipo se comprueba por dentro.** Un programa renombrado a «.pdf» se rechaza. Un DOCX, XLSX o PPTX con macros también, aunque le cambien la extensión.
3. Se calcula su huella (SHA‑256, DP‑17). Con ella se sabe después si alguien lo cambió.
4. Hasta que guardas, vive en una carpeta temporal privada (RN‑61). Entra al archivo en el mismo guardado que lo demás: todo o nada.
5. **Al abrirlo** se comprueba la huella, el nombre y el tipo otra vez, se crea una copia de solo lectura y se abre con su programa. NEODAPUS nunca lo ejecuta (RN‑60).
6. Al cerrar NEODAPUS se borran las copias. Si un programa todavía la tiene abierta, Windows no deja borrarla y se borra al iniciar la próxima vez (RN‑60).
7. **Quitar** pide confirmación y Ctrl+Z lo regresa, también después de guardar mientras no cierres la obra (RN‑62).

## 4. Cómo funcionan los campos

- **Nombre.** De 1 a 80 letras, distinto de los datos fijos como Clave o Unidad (RN‑66) y de otro campo que valga en el mismo recurso (decisión 2).
- **Calculado.** Usa los datos del detalle 10 y tus campos numéricos. No puede usar otro calculado, para que no haya vueltas. Un error enseña «Error» con el motivo y no detiene nada.
- **Costos.** `costo_mn` y `costo_me` están cada uno en su moneda. Sumarlos mezcla monedas: la ayuda lo dice y recomienda `costo_base`, que ya está convertido.
- **Eliminar.** Dice cuántos recursos tienen valor, pide confirmar y se deshace completo (RN‑67).
- **Copiar.** El valor llega al campo con el mismo nombre y tipo. Si no existe, se ofrece crearlo. Si existe con otro tipo, no se copia y se dice (RN‑68).
- **Eliminar un recurso.** Los valores no lo impiden (RN‑44); los documentos sí.

## 5. Huecos entre el diseño y el programa

Los encontré en el código y con pruebas en una copia aparte.

| Lo que encontré | Qué se hace |
|---|---|
| **La obra carga todos sus documentos en memoria.** Con 300 MB, abrirla pasó de 11 a 338 MB de memoria. Además, F5 lee completas las otras obras y bibliotecas donde busca | Cada documento se lee solo cuando se abre, se copia o se respalda (D‑055) |
| **El respaldo detiene la ventana.** El .zip de esa obra tardó 11 segundos y usó unos 300 MB más de memoria | Detalle 29 |
| **Lo quitado sigue adentro.** Quité los 300 MB y guardé: el archivo pesaba lo mismo y encontré los 20 pedazos que busqué. «Guardar como» sí lo limpió | Detalle 16 |
| **Las reglas internas aceptan nombres peligrosos,** como `..\..\x.exe` o `CON.pdf` | Se revisan al agregar y otra vez al abrir, por si el archivo viene de otro programa |
| **La huella no se comprueba.** Cambié el contenido de un documento con otro programa y la obra abrió sin aviso | Se comprueba al abrirlo, copiarlo y restaurarlo (RN‑57 y RN‑63) |
| **Un campo acepta una fórmula sin sentido** y el nombre de un dato fijo | Se rechaza al crearlo (RN‑65 y RN‑66). Si ya viene así en un archivo, detalle 30 |
| **Las columnas de las listas son fijas** | Se agregan las de campos. Se guardan con la obra, en la tabla que ya existe (D‑118) |
| **Una columna de números tuya podría confundirse con un precio** al pegar en otra lista lo que copiaste | Detalle 21, con su prueba. El pegado fue donde más fallas hubo en M1.2.4 |
| **La copia de un recurso con otra clave** (arrastrándolo) no lleva documentos (D‑122) | Se queda igual. Sus campos sí se copian, como hoy |
| **Dos ventanas de NEODAPUS abiertas** usarían carpetas temporales parecidas | Cada una tiene la suya. Al iniciar no se borra la de otra que siga abierta |

## 6. Formato de los archivos

**Con la decisión 1a o 1b hay un solo cambio:** obra del 8 al 9 y biblioteca del 3 al 4. Solo agrega columnas a la tabla de campos. No toca recursos, precios, historial ni la hoja. Las reglas son las de siempre (§8.5):

- Abrir no escribe nada. El archivo se actualiza la primera vez que lo guardas y conserva su identidad.
- Las obras de los formatos 1 a 8 y las bibliotecas 1 a 3 abren igual que hoy, con el mismo costo al centavo.
- Si el guardado se corta, queda como estaba, en su formato anterior.
- **M1.2.7 y anteriores no abren un archivo ya guardado con M1.2.8.** Dicen que es de una versión más nueva y no lo tocan. Conviene respaldar antes de guardar por primera vez.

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

Se escriben antes que el programa. Un segundo cálculo independiente lee el archivo guardado por su cuenta y compara documentos byte por byte, valores, precios y total. Se pondrán errores a propósito: si uno pasa sin que falle una prueba, falta una prueba.

| Se intenta | Debe pasar |
|---|---|
| Un PDF de 25 MB exactos y uno con 1 byte más; llegar a 300 MB exactos y pasarse por 1 byte | Los exactos entran. Los otros se rechazan y se dice por cuánto se pasan |
| Un archivo que crece mientras se lee, uno de 0 bytes, uno bloqueado y uno de OneDrive sin descargar | Se rechaza con su motivo. No queda nada a medias |
| Un programa renombrado a .pdf; un DOCX con macros renombrado; un ZIP renombrado a .xlsx; un XLSX hecho para inflarse al abrirlo | Se rechazan. La revisión no descomprime sin límite |
| HEIC, CSV de Excel con acentos, DXF antiguo y DWG de varias versiones | Entran y se abren (decisión 5) |
| Nombres con carpeta, reservados, con punto al final, de 180 y 181 letras, y con acentos | Solo pasan los válidos, y conservan sus acentos |
| Agregar, cerrar sin guardar y abrir | El documento no está y no queda copia temporal |
| Agregar, guardar, quitar, guardar, Ctrl+Z, rehacer, cerrar y abrir, en cualquier orden | Regresa el mismo documento, byte por byte |
| Quitar un documento y buscar su contenido en el archivo guardado | No aparece ningún pedazo (detalle 16) |
| Cambiar los bytes, la huella o el nombre con otro programa | No se abre y se dice cuál. Lo demás funciona |
| «Guardar como» con la memoria USB del original desconectada, o con el original cambiado por otra sesión | No se guarda a medias, se dice qué faltó y la sesión sigue abierta |
| Dos sesiones: una quita un documento y la otra lo abre o guarda | Se dice que otra sesión cambió el archivo. No se escribe nada (D‑058) |
| Corte de luz y disco lleno al guardar un documento grande, al respaldar y al copiar a la biblioteca | Quedan los datos del último guardado completo. No queda un .zip a medias |
| Respaldar y restaurar una obra y una biblioteca con documentos, uno de ellos dañado | Todos iguales byte por byte. El dañado se nombra (detalle 18) |
| Cerrar NEODAPUS con el PDF abierto; dos ventanas a la vez; reiniciar después de un corte | Se borra al iniciar. No se toca la carpeta de la otra ventana |
| Eliminar un recurso, proveedor o cotización con documentos, con la ventana y con otro programa | El recurso y el proveedor se desactivan. La cotización sin aplicar se elimina completa y se deshace completa (RN‑42) |
| Quitar el único documento de un recurso y eliminarlo | Se puede, si no tiene otra información relacionada (RN‑44) |
| Copiar un recurso con documentos cuando el destino ya va en 290 MB | Se avisa antes de confirmar. Se puede copiar sin documentos |
| Copiar entre archivos donde el mismo número interno es otro campo u otro documento | Llega lo suyo, comparado uno por uno |
| Campo con el mismo nombre y otro tipo, con mayúsculas o acentos distintos, y con el nombre de un dato fijo | No se mezclan y se dice por qué |
| Costo por kilo sin peso, con peso 0, sin precio, con error en el costo final, y en una herramienta porcentual | «Falta…» o «Error» con su motivo. Nunca un número inventado |
| Una fórmula que usa otro calculado, un campo borrado o a sí misma; usar un campo en una fórmula de costo | Se rechaza |
| Eliminar un campo con 5 000 valores y deshacer; convertir un recurso de naturaleza | Regresan todos. Al convertir, se avisa lo que se pierde |
| Copiar la lista con campos a Excel y pegarla en otro catálogo, con un campo de números junto al costo | El campo no se toma como precio y se avisa |
| Homologar y revertir con documentos y campos en los dos | Cada quien conserva lo suyo |
| Obras de los formatos 1 a 8 y bibliotecas 1 a 3; una del formato siguiente | Abren y calculan igual. La del futuro se rechaza |
| «THWN / 2», «THWN/ 2», «THWN /2», las tres con XHHW, contra THWN y THWN‑2; «THWN / 2/0»; «THHN / THWN‑2» | Las seis primeras se resaltan y no descartan. Las otras dos quedan como hoy |
| Cancelar en cualquier paso | No cambia nada y Ctrl+Z no gana pasos |

## 9. Orden de trabajo

No se pasa a un paso si el anterior tiene fallas graves abiertas. Al terminar cada paso te aviso, y no pasa una hora de trabajo sin noticias.

| Paso | Qué se construye | Se da por bueno cuando |
|---|---|---|
| Antes de empezar | Tus decisiones en la bitácora, en el diseño (sección 12) y en el roadmap | Los documentos dicen lo mismo |
| 1. Casos y reglas | Sin pantallas: límites, nombres, tipos por firma, huella, reglas de campos y fórmulas, «THWN / 2» y el segundo cálculo | Se detectan todos los errores puestos a propósito. «THWN / 2» da lo que dice la sección 8 y los demás aislamientos no cambian |
| 2. Documentos en el archivo | El cambio de formato, leer solo lo que se pide, guardar, «Guardar como», dos sesiones, borrado real, respaldo .zip de obras y bibliotecas en segundo plano | Un PDF de 25 MB se guarda, se respalda, se restaura y conserva su huella. Pasan los cortes y las obras anteriores |
| **3. Medición** | Los casos de documentos de la sección 7, en Linux y Windows | Tienes los tiempos y la memoria. **Se detiene hasta que decidas los límites** |
| 4. Documentos en pantalla | Adjuntar, columna, ventana, ficha, panel, proveedores, cotizaciones, abrir y guardar una copia | Pasan los casos de documentos, también con el .exe de Windows |
| **5. Primera revisión independiente** | Otra sesión intenta romper los pasos 1 a 4 | Sin fallas graves. Se corrige junto |
| 6. Campos | Definirlos, capturarlos, calcularlos, columnas, filtros e importar. Se mide con 50 000 recursos | Pasan los casos de campos. Decides su límite de tiempo |
| 7. Entre archivos | Copiar, enviar y comparar campos y documentos; avisos al homologar | Cada dato coincide con el segundo cálculo |
| 8. Cierre técnico | Pantallas de 1366 × 768 y 960 × 600, medición final, documentos y prueba de uso con teclado | Linux y Windows pasan sobre el mismo commit |
| **9. Revisión final independiente** | Otra sesión revisa todo sobre ese commit | Sin fallas abiertas |

**Cómo se entrega.** Todo queda en la rama `revision/m1.2.8`, que sale de `main` en `153e09b`. Después de tu prueba manual y de la revisión que hagas con ChatGPT, espero tu autorización expresa para pasar a `main`.

Se tocan sobre todo `domain/purchasing.rs`, `domain/catalog.rs`, `domain/columns.rs`, `store/catalog_read.rs`, `store/catalog_write.rs`, `store/conflict.rs`, `store/migrations.rs`, `app/library.rs`, `app/transfer.rs`, `calc/custom.rs`, `calc/similarity.rs` y `desktop/dialogs/resource.rs`. Son nuevos `app/attachments.rs` y `app/resource_fields.rs`.

## 10. Cuándo se da por terminada

| Criterio | Origen |
|---|---|
| Un PDF de 25 MB exactos se guarda, se respalda en .zip, se restaura y se abre con la misma huella. Uno con 1 byte más se rechaza | Diseño, §10 |
| Se rechazan un ejecutable renombrado a .pdf, un documento con macros renombrado a .docx y los nombres prohibidos o reservados | Diseño, §10 |
| Un documento alterado dentro del archivo se detecta al abrirlo | Diseño, §10 |
| La copia temporal se borra al cerrar. Un documento no guardado desaparece al cerrar sin guardar | Diseño, §10 |
| Quitar un documento se deshace. Un campo calculado se evalúa y eliminarlo se deshace con sus valores | Diseño, §10 |
| Se importan campos de otra obra y de la biblioteca | Diseño, §10 |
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
8. Envía ese material a tu biblioteca y tráelo a otra obra, con sus documentos.
9. Respalda en .zip la obra y la biblioteca, y restáuralas en otra carpeta.

## 11. Riesgos que quedan

| Riesgo | Cómo se cuida |
|---|---|
| **Mandar la obra a un cliente con cotizaciones de proveedores adentro.** El archivo lleva todos sus documentos | La lista de documentos se puede revisar y quitar. Una entrega automática «sin documentos» no está en el plan |
| Obras pesadas, lentas en OneDrive, USB o correo | El límite de 300 MB, el aviso a los 240 y la medición |
| Un documento malicioso que sí es un PDF o un Word válido | Lista cerrada, sin macros, solo lectura y vista protegida (decisión 8). NEODAPUS no es un antivirus |
| Que Windows no tenga con qué abrir un tipo, como HEIC o DWG | Se dice, y se puede guardar una copia |
| Leer documentos solo al pedirlos hace que la obra dependa de su archivo mientras está abierta | Detalle 19 y sus casos |
| Con la decisión 1a, no poder regresar a M1.2.7 | Se avisa en la entrega y conviene respaldar antes |
| Tus pruebas pendientes en Windows: 31 pasos de M1.2.5 a M1.2.7 y la de M1.2.4 con Excel abierto | Lo que salga se corrige primero, porque los pasos 4 y 7 se apoyan en cotizaciones y biblioteca |

## 12. Qué cambiaría en el diseño

No lo he tocado. Si apruebas el plan, esto se actualiza antes de construir. Las seis primeras son huecos o contradicciones que encontré al comparar.

| Línea | Qué le falta o qué choca | Con qué se resuelve |
|---|---|---|
| RN‑65 y §3.12 | §3.12 reconoce que OPUS pide descripción, comentario, longitud y formato [D], y RN‑65 los omite sin decirlo | Decisión 1 y detalle 26 |
| RN‑66 | «Único en su alcance» deja dos campos iguales en un mismo recurso | Decisión 2 |
| RN‑65 y RN‑24 | No dice qué pasa con un dato vacío. RN‑24 y D‑031 dan respuestas opuestas para otros casos | Decisión 3 |
| RN‑59 | Pide texto UTF‑8 y deja fuera el CSV normal de Excel | Decisión 5 |
| §9.5 | El .zip de bibliotecas no tiene entrega | Decisión 6 |
| §11.2 | Lista el caso de 0 bytes sin decir el resultado | Detalle 13 |
| RN‑68 | Solo habla de la biblioteca y de campos | Decisión 4 y detalles 22 y 23 |
| RN‑58, RN‑60 y RN‑62 | Se completan | Decisiones 7 y 8, detalles 13 a 19 y 28 |
| §8.3 y §8.5 | Las columnas nuevas y el cambio de formato | Decisión 1 |
| §6.7 | «THWN / 2» | Decisión 9. La tabla de escrituras vive en `PLAN_M1.2.7.md`; se anota en la bitácora y ese plan cerrado no se cambia |

**No cambian** DP‑7, DP‑15, DP‑17 ni las reglas de precios, cotizaciones, biblioteca y homologación.
