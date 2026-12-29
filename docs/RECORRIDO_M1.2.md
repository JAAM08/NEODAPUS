# Recorrido de M1.2 en Windows

> Es el recorrido que falta de Antonio (criterio 1 de `DISEÑO_M1.2.md`, §15). **Ningún paso está hecho.** Junta en 27 los 44 que quedaron de M1.2.4 a M1.2.8;
> `PLAN_M1.2.9.md`, anexo C, dice a dónde fue cada uno. Antonio lo tiene en Word y PDF, con casillas.

Se necesita el `.exe` del commit candidato, Excel, la lista de insumos preparada, una copia de otra obra, un PDF, un DWG, un Excel viejo (.xls) y una foto de iPhone.
**Siempre se usa una copia de una obra, nunca la original.** Son seis partes; cada una termina guardando.

**Ensayo.** Con el programa ya corregido, en Linux: las partes B, D y E, en este orden y con estos datos, en los pasos u356 a u368 de la prueba de uso; las demás, una por una, en
los pasos de cada entrega. Excel abierto, las ventanas de Windows y los programas que abren cada documento solo se prueban aquí.

## Parte A. Excel

Obra nueva: Proyecto › Nueva. En la página Monedas deja MXN, marca «Usar moneda extranjera», pon USD y su tipo de cambio. Guárdala como «Recorrido A».

| Paso | Dónde | Qué hacer | Qué debe pasar | Está mal si |
|---|---|---|---|---|
| **1. Pegar tu lista** | Insumos › Todos | 1) En Excel abre tu lista ya preparada, elige toda la tabla con sus encabezados y presiona Ctrl+C. 2) En NEODAPUS haz clic en la lista de Todos y presiona Ctrl+V. 3) «Precio» no dice su moneda: arriba elige «Costo nacional MXN». 4) Presiona «Pegar 49 recursos». Guarda con Ctrl+S. | Antes de pegar ves los 49 renglones y a qué dato va cada columna. Entran 44 materiales, 2 herramientas y 3 trabajos, con las comillas de pulgadas y los acentos iguales. | Falta un renglón sin que lo diga, o cambia una clave, una unidad o un precio. |
| **2. Regresar precios de Excel** | Insumos › Materiales | 1) Elige cinco materiales con Ctrl y clic, y presiona «Copiar con encabezados». 2) Pégalos en un Excel vacío, cambia tres precios y deja un renglón vacío en medio. 3) Copia todo desde Excel, con encabezados, y pégalo de regreso en Materiales. | La vista previa dice 3 con cambios. Cambian solo esos tres precios y el renglón vacío no recorre a los demás. | Cambia otro material, o un precio cae en el renglón de junto. |
| **3. Buscar con F5** | Insumos › Materiales | 1) Haz clic en un renglón de la lista, no en un cuadro de texto, y presiona F5. 2) En «Buscar en» marca «Esta obra», escribe parte de una descripción tuya y presiona Intro. 3) Hazlo con cinco materiales. Cierra con Esc. 4) Repite uno desde Insumos › Todos. | Salen los cinco. Desde Materiales busca en materiales; desde Todos, en todo. Al cerrar nada cambió. | No sale uno que sí está, o F5 no abre el buscador desde esas dos listas. |

## Parte B. Cotizaciones

Proyecto › Obra de demostración. Guárdala como «Recorrido B». Trae el cable MAT-007 en $9.10 por metro. Sus datos son inventados.

| Paso | Dónde | Qué hacer | Qué debe pasar | Está mal si |
|---|---|---|---|---|
| **4. Proveedores** | Insumos › Proveedores | 1) Presiona Insert, escribe «Proveedor A» e Intro. Haz lo mismo con «Proveedor B». 2) Presiona Insert, escribe «proveedor a» e Intro. 3) Presiona Esc y elige «Descartar». | Quedan dos. El tercero no entra y dice que ya existe. | Quedan dos con el mismo nombre. |
| **5. Cotizar con IVA** | Insumos › Cotizaciones | 1) Presiona «Agregar». Elige Proveedor A, folio A-1, precios en MXN, «Incluyen IVA» y tasa 16. 2) Presiona «Aceptar y capturar renglones». Marca MAT-007 y presiona «Agregar renglón». 3) Escribe precio 1160, unidad caja y equivalencia 100. Termina con Ctrl+Intro. 4) Elige la cotización y presiona «Documentos…» › «Agregar…». Elige un PDF. | El renglón dice que queda en $10.00 por metro sin IVA. El botón de documentos dice 1. MAT-007 sigue en $9.10. | Sale otro precio, no cuenta el documento o cambia MAT-007. |
| **6. Comparar y aplicar** | Insumos › Cotizaciones y después Comparativo de cotizaciones | 1) Agrega otra cotización: Proveedor B, folio B-1, MXN, «No incluyen IVA». MAT-007 a 9.80, sin cambiar la unidad. 2) Abre Comparativo de cotizaciones y presiona «Elegir los más bajos». 3) Presiona «Aplicar lo elegido (1)…» y luego «Aplicar 1 precio». 4) Presiona Ctrl+Z y después Ctrl+Y. Mira MAT-007 en Materiales. | Elige la de B. Antes de aplicar enseña $9.10 y $9.80. Queda en $9.80, Ctrl+Z regresa $9.10 y Ctrl+Y vuelve a $9.80. | Elige la de A, o el precio no regresa igual. |
| **7. Precio dudoso** | Insumos › Cotizaciones y después Comparativo de cotizaciones | 1) Agrega otra de Proveedor B, del mismo día, folio B-2, sin IVA: MAT-007 a 0.98. 2) En el Comparativo presiona «Elegir los más bajos». 3) Haz clic en el renglón de MAT-007 y, abajo, en «Elegir» de la de $0.98. 4) Presiona «Aplicar lo elegido (1)…». Lee los avisos y presiona «Cancelar». | «Elegir los más bajos» no la toma. Al aplicarla a mano avisa que es 10 veces más baja y que ese proveedor tiene otra de la misma fecha. No deja aplicar sin marcar «Aplicarlo así». | La elige sola, o el aviso sale cortado. |
| **8. Lo aplicado se protege** | Insumos › Cotizaciones, con B-1 elegida | 1) Presiona «Renglones…» e intenta cambiar el 9.80. Sal con Esc. 2) Presiona «Eliminar…» y trata de aceptar. Cancela. 3) Presiona «Anular…» y acepta. | No deja cambiar el precio ni eliminarla, y dice por qué. Al anularla deja de verse, hasta que marques «Ver anuladas». MAT-007 sigue en $9.80. | Deja cambiarla, o cambia el precio de MAT-007. |
| **9. Historial y precio reciente** | Insumos › Materiales, con MAT-007 elegido | 1) Abajo abre la pestaña «Precios». En el último registro presiona «Ver». 2) Escribe una nota y guárdala con Ctrl+Intro. 3) Arriba presiona «Precio reciente…», escribe 10 e Intro. Después quita el filtro. 4) Guarda con Ctrl+S. | Cambia solo la nota. En la lista quedan los de precio más viejo y MAT-007 no sale. | Cambia el precio, o sale MAT-007. |

## Parte C. Documentos y campos

Sigue con «Recorrido B».

| Paso | Dónde | Qué hacer | Qué debe pasar | Está mal si |
|---|---|---|---|---|
| **10. Adjuntar** | Insumos › Materiales | 1) Doble clic en un material y abre la pestaña «Documentos». 2) Con «Agregar…» mete un PDF, un DWG y una foto de tu iPhone. 3) Intenta también un Excel viejo, .xls. Acepta la ficha. | Entran los tres. El .xls no entra, y te dice qué hacer. | Falta uno, o entra el .xls. |
| **11. Abrir y guardar una copia** | Insumos › Materiales | 1) Con el botón «Columnas» muestra «Documentos adjuntos». 2) Doble clic en el 3 de ese material. 3) Abre los tres con doble clic. Elige el PDF y usa «Guardar una copia…» en el escritorio. Ábrela. | Cada uno abre con su programa. Si no hay con qué, lo dice y ofrece guardar una copia. El PDF copiado abre igual. | No abre y no dice nada, o la copia sale distinta. |
| **12. Campo calculado** | Herramientas › Campos personalizados, abajo en el Explorador de vistas; pestaña «De los catálogos» | 1) «Agregar campo…»: alcance Materiales, nombre Calibre, tipo Texto. 2) Otro: alcance Materiales, nombre Costo por kilo, tipo Calculado, formato Moneda MXN, fórmula costo_base / peso. 3) En la ficha de dos materiales, pestaña «Datos adicionales», escribe su peso. En otro déjalo vacío. 4) Abre en los tres la pestaña «Campos». | Los dos con peso dan el costo entre su peso. El otro dice que le falta el peso. | Sale un número en el que no tiene peso. |
| **13. Campos con Excel** | Herramientas › Campos personalizados, y después Insumos › Materiales | 1) Para Materiales crea Merma (Número, Porcentaje), Flete (Número, Moneda USD) y Vence (Fecha). 2) Si no ves sus columnas en Materiales, muéstralas con «Columnas». Escribe 12.5% y un flete en dos materiales. 3) Elige esos dos, «Copiar con encabezados» y pégalos en Excel. 4) Cambia una merma y un flete, y en Vence escribe 01/02/2026 como texto, con un apóstrofo antes. Copia y pega de regreso. | En Excel dice 12.5%, no 1250%. Al regresar te pregunta si la fecha es 1 de febrero o 2 de enero. Cambian solo esos valores. | Un porcentaje sale 100 veces mayor, o la fecha entra sin preguntar. |
| **14. Quitar, guardar y abrir** | La ficha del paso 10 | 1) En «Documentos» elige la foto, «Quitar…» y «Quitar». Acepta la ficha. 2) Presiona Ctrl+Z hasta que regrese la foto. 3) Guarda, cierra la obra y ábrela otra vez. | La foto sigue. La nota del paso 9, los $9.80 de MAT-007 y las tres cotizaciones están como quedaron. | Falta algo o cambió. |

## Parte D. Biblioteca

Usa «Recorrido A» y una copia de otra obra tuya, llamada «Recorrido D».

| Paso | Dónde | Qué hacer | Qué debe pasar | Está mal si |
|---|---|---|---|---|
| **15. Crear y enviar** | «Recorrido A», Insumos › Biblioteca | 1) Presiona «Crear biblioteca…», ponle nombre y elige su carpeta. Si ya tenías otra, márcala en «Activa». 2) En Materiales elige uno y agrégale un PDF con «Adjuntar…». Guarda. 3) Elige cinco con Ctrl y clic, con ese incluido, y presiona «Enviar a ella». 4) Marca «Traer sus documentos» y acepta. | La primera biblioteca queda activa y con 0 recursos. Antes de enviar dice cuántos entran y a cuál. Después tiene 5, con el PDF. La obra no cambia. | Entran más o menos de cinco, o cambia la obra. |
| **16. Traer con F5** | «Recorrido D», Insumos › Materiales | 1) Haz clic en un renglón, presiona F5 e Intro. Marca los cinco y presiona «Agregar 5 recursos…». 2) Deja sin marcar «Traer sus documentos» y presiona «Copiar». 3) Presiona Ctrl+Z y después Ctrl+Y. | Se ven los cinco con el nombre de la biblioteca en «Fuente». Llegan con su precio y sin documentos. Ctrl+Z los quita y Ctrl+Y los regresa. | Llega otro precio, llegan documentos o no regresan. |
| **17. Repetido y botón Catálogo** | La misma lista | 1) Presiona F5, marca uno que ya copiaste y presiona «Agregar recurso…». Mira lo que dice y cancela. 2) Presiona Insert, escribe una clave y una descripción, y presiona «Catálogo». 3) Cierra el buscador sin elegir nada. | No se repite: ofrece «Conservar el que ya está» o «Actualizar solo su precio». Al cerrar el buscador, la ficha sigue con lo que escribiste. | Queda dos veces, o se borra lo escrito. |
| **18. Actualizar** | Insumos › Biblioteca, y después «Recorrido D» | 1) Guarda la obra. En Biblioteca presiona «Abrir para editar». Al primero de los cinco cámbiale el precio; al segundo, la unidad y el precio; al tercero, el precio. Guarda. 2) Abre «Recorrido D». Al tercero ponle también un costo en dólares. 3) En Materiales presiona «Actualizar desde ella». Sal con Esc. 4) Vuelve a entrar y presiona «Marcar todo». Haz clic en el tercero, elige «Conservar US$…» y acepta. | Con Esc nada cambia. Salen solo los tres distintos. El precio del segundo no se puede pasar, porque su unidad es otra. Por los dólares del tercero pregunta antes de seguir. | Cambia algo que no marcaste, pasa el precio del segundo, o los dólares se pierden sin preguntar. |
| **19. Biblioteca copiada** | Insumos › Biblioteca | 1) En el Explorador de Windows copia y pega el archivo de tu biblioteca. 2) Presiona «Registrar una que ya existe…» y elige la copia. 3) Presiona «Dejar la registrada». | Enseña los dos archivos con su ruta y fecha. No cambia nada hasta que elijas. | Cambia de biblioteca sin preguntar. |

## Parte E. Repetidos

Usa «Recorrido A». Antes agrega con Insert cuatro materiales: REP-1 y REP-2 «Cable de prueba 12 AWG» en m, con $10 y $12; REP-3 igual, en rollo, con $900; y REP-4 igual, en m, con $11 y US$1.

| Paso | Dónde | Qué hacer | Qué debe pasar | Está mal si |
|---|---|---|---|---|
| **20. Buscarlos** | Insumos › Duplicados posibles | 1) Mira los grupos en «Posibles» y en «Con otra unidad». 2) Cambia el parecido a 70 y presiona «Buscar». Después 90. 3) Cierra la pestaña y ábrela otra vez. | Empieza en 80 % y regresa a 80 % al abrirla otra vez. Salen los REP. Si lo demás que junta tiene sentido, lo dices tú. | No regresa a 80 %, o junta cosas que no se parecen. |
| **21. Homologar** | Insumos › Materiales | 1) Elige REP-1 y REP-2, presiona «Homologar claves», conserva REP-1 y presiona «Terminar». 2) Haz lo mismo con REP-1 y REP-3. Cancela. 3) Haz lo mismo con REP-1 y REP-4, y conserva REP-1. Lee el aviso, marca «Aceptarlo para «REP-4»» y termina. | En la lista queda REP-1. Con REP-3 no deja, porque su unidad es distinta. Con REP-4 pide aceptar que el dólar ya no contaría. | Une unidades distintas, o los dólares se pierden sin preguntar. |
| **22. Ver el sustituido** | Insumos › Materiales | 1) En el filtro «Activos e inactivos» elige «Homologados» y abre REP-2. 2) Mira quién lo sustituye y su historial en la pestaña «Precio». Cancela. 3) Quita el filtro. Elige REP-1 y otro material, e intenta homologar REP-1 en el otro. | Dice que lo sustituye REP-1 y conserva su historial. El segundo intento pide revertir primero. | No tiene historial, o deja homologarlo. |
| **23. Pegar su clave** | Insumos › Materiales | En Excel escribe los encabezados Clave y Costo nacional MXN, y abajo REP-2 y 50. Copia y pega. | El renglón se rechaza y dice que el vigente es REP-1. | Entra, o no dice cuál es. |
| **24. Revertir** | La ficha de REP-2, con el filtro «Homologados» | 1) Guarda, cierra la obra y ábrela. 2) Abre REP-2, presiona «Revertir homologación…» y «Revertir». | REP-1 y REP-2 quedan como antes de unirlos, con $10 y $12. | Falta un dato o cambió un precio. |
| **25. Depurar** | Botón «Depurar», en Materiales | 1) Presiona «Marcar todos» y después «Cancelar». 2) Entra otra vez. En «Solo se pueden desactivar» marca uno. 3) En «Se pueden eliminar» marca REP-3. Presiona «Continuar», marca que ya los revisaste y termina. 4) Presiona Ctrl+Z. | Al cancelar nada cambia. Los que solo se desactivan dicen por qué. Ctrl+Z regresa los dos. | Cambia algo al cancelar, o no regresan. |

## Parte F. Respaldo

Cierra Excel y guarda todo.

| Paso | Dónde | Qué hacer | Qué debe pasar | Está mal si |
|---|---|---|---|---|
| **26. Respaldar y restaurar** | Pestaña Inicio › Obras en carpeta, y después Insumos › Biblioteca | 1) Elige la carpeta y «Buscar». Marca «Recorrido B» y «En un solo .zip», y respáldala. 2) Presiona «Restaurar un respaldo .zip…» y elige una carpeta vacía. Abre la obra restaurada. 3) En Biblioteca presiona «Respaldar…» en la tuya, y «Restaurar un respaldo .zip…» en otra carpeta. Si pregunta cuál usar, elige «Dejar la registrada». | La obra restaurada abre con sus documentos y campos. La biblioteca se restaura sin cambiar la que usas. | No abre, o falta un documento. |
| **27. Medir en tu equipo** | PowerShell, en la carpeta del programa | Escribe .\neodapus.exe --medir-duplicados medicion y presiona Intro. | Tarda unos minutos y deja los tiempos en la carpeta «medicion». Solo se anotan. | No termina, o no deja archivos. |

Si un paso sale mal: una captura de la ventana completa y lo que diga la pestaña Mensajes.
