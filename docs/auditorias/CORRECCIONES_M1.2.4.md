# Correcciones de la auditoría de M1.2.4

> **Antonio cerró M1.2.4 el 25/12/2026** (`../CIERRE_M1.2.4.md`), después de este documento, que es la evidencia con que
> se revisó. La prueba con Excel abierto en Windows (§5) sigue pendiente.
> Encargo de Antonio del 24/12/2026, 20:21 UTC. La auditoría se hizo sobre `efec393`; las correcciones parten de
> `aaa1398`. La misma auditoría verificó por separado cada corrección y encontró dieciséis más. Las páginas son las impresas del manual de OPUS. «aud.» y «verif.» son las pruebas que escribió en cada vuelta.

## Resumen

- **22 defectos de la auditoría:** 4 críticos, 5 altos, 8 medios y 5 bajos. Los diez del encargo, A a J, están
  entre ellos. 21 están corregidos; el otro, P‑23, era una prueba que faltaba y ya está. Ninguno se quitó ni se
  reclasificó.
- **5 de la verificación** (R‑01 a R‑05): 3 críticos y 2 bajos, corregidos. La primera corrección no bastaba: con
  títulos arriba, sin encabezado o con un título desconocido, todavía se podía guardar un importe donde no iba.
- **3 de la segunda verificación** (R‑06 a R‑08): 1 crítico y 2 medios, corregidos. Sin encabezado, una tabla con
  las claves de la obra y un total o un grupo todavía se pegaba por posición. Se cambió la regla de fondo: ahora solo
  entra lo que se demuestra seguro (D‑133).
- **4 antes de subir** (R‑09 a R‑12): 2 críticos y 2 medios, corregidos. Cantidad y precio sin encabezado entraban
  como costo nacional y extranjero, y una copia de otra obra podía cambiar de moneda (D‑134).
- **6 más que salieron al corregir** (C‑01 a C‑06) **y 6 detalles de pantalla** (V‑01 a V‑06): corregidos.
- Los defectos se reprodujeron antes de corregir: 11 de las 12 primeras pruebas nuevas fallaban y otra cerraba
  el programa. De las 34 de la auditoría, `hallazgos.md` dice cuáles fallaban.
- **Queda por comprobar** lo que no se puede automatizar, sobre todo Excel abierto en Windows (§5).
- **4 más, los últimos** (R‑13 a R‑16), 3 medios y 1 crítico que no llegó a `main`, corregidos: el renglón que nombra otra moneda, muchos títulos seguidos y
  un importe sin encabezado en un costo que no se eligió (D‑135).
- **Una pregunta para Antonio** en §6.

## 1. Inventario

La gravedad es la que puso la auditoría.

### De la auditoría

#### P-01 · Una celda o un renglón vacío recorre los costos a otro recurso

- **Severidad:** crítico · punto A del encargo
- **Dónde:** `crates/neodapus-app/src/clipboard.rs (split_table, 309) y crates/neodapus-app/src/resource_paste.rs (plan, 382; read_row, 514)`
- **Cómo se reproduce:** Elegir la celda Costo nacional de MAT-003 y pegar «10.00», renglón vacío, «30.00». También con encabezado, con el vacío al principio, con dos columnas y con LF o CRLF. Se repitió con una copia real desde una hoja de cálculo.
- **Qué pasaba:** MAT-003 queda en 10 y MAT-004 en 30. El 30 era de MAT-005. La vista previa numera los renglones 1 y 3, pero no dice el recurso.
- **Qué debe pasar:** MAT-003 = 10, MAT-004 sin cambio, MAT-005 = 30. Los vacíos del final no cuentan.
- **Causa:** split_table quita los renglones sin datos y el pegado sin clave reparte por la posición que queda en la lista ya filtrada, no por el número de renglón original.
- **Corrección:** `split_rows` conserva los renglones vacíos con su número y solo quita los del final. El plan reparte por ese número. Un renglón vacío se cuenta aparte y no toca a nadie.
- **Pruebas:** aud. `p01_*` (5) · `a_empty_cells_keep_their_place` · `a_block_without_code_lands_cell_by_cell` · u173

#### P-02 · La moneda y otras palabras del encabezado se ignoran

- **Severidad:** crítico · punto B del encargo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (Target::from_header, 91)`
- **Cómo se reproduce:** Pegar «Clave / Costo USD» con MAT-003 y 10. Igual con Costo EUR, Costo CAD, Costo nacional USD, Costo extranjero EUR o MXN. También «CLAVE / PRECIO IVA / PRECIO» con 116 y 100, y «CLAVE SAT / CLAVE».
- **Qué pasaba:** 10 dólares entran como 10 pesos. Costo extranjero EUR entra como dólares. Con PRECIO IVA antes de PRECIO se guarda 116 en vez de 100; PRECIO ANT guarda el precio anterior. CLAVE SAT se toma como la clave y da de alta recursos repetidos.
- **Qué debe pasar:** Se acepta solo la moneda configurada en la obra para esa columna. Con cualquier otra, el importe no entra hasta que se diga qué hacer. «PRECIO IVA», «PRECIO ANT» y «CLAVE SAT» no son PRECIO ni CLAVE.
- **Causa:** Se quita cualquier palabra final de tres mayúsculas antes de buscar el nombre, sin comparar contra las monedas de la obra.
- **Corrección:** `read_heading` separa la moneda y la compara con las de la obra. Con otra moneda el pegado se detiene y dice cuál es, aunque la columna se elija a mano. Si no dice su moneda («Costo»), pregunta y no pega hasta elegirla (D‑131). En `6356476` faltaba la moneda escrita fuera del primer renglón: es R‑01. «PRECIO IVA», «PRECIO ANT» y «CLAVE SAT» ya no se confunden. No se ofrece conversión.
- **Pruebas:** aud. `p02_*` (5) · `b_a_foreign_header_never_lands_on_the_national_cost` · `a_currency_cannot_be_forced_by_hand` · `a_cost_without_currency_waits_for_it` · u177 y u186

#### P-03 · Al copiar con encabezados se pierde la moneda

- **Severidad:** crítico · punto C del encargo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (to_tsv, 27)`
- **Cómo se reproduce:** Copiar con encabezados MAT-009 (US$42.00) y pegarlo en una obra cuya moneda extranjera es EUR.
- **Qué pasaba:** El encabezado sale «Costo extranjero», sin moneda, y los 42 dólares quedan como 42 euros.
- **Qué debe pasar:** El encabezado dice la moneda (Costo extranjero USD, Costo nacional MXN) y la otra obra no acepta el importe si su moneda no coincide.
- **Causa:** Los encabezados se escriben con el nombre genérico de la columna y no con el título que lleva la moneda.
- **Corrección:** La copia escribe el título con su moneda. NEODAPUS recuerda además columnas y monedas de lo último que copió, para la copia sin encabezados.
- **Pruebas:** aud. `p03_*` (2) · `c_what_is_copied_says_its_currency` · `a_copy_without_headers_remembers_its_currencies` · u155 y u180

#### P-05 · Claves numéricas pegadas sin encabezado entran como precios

- **Severidad:** crítico
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (by_order, 251)`
- **Cómo se reproduce:** Pulsar un costo de MAT-003 y pegar «1001 / Cemento gris / saco / 250» y «1002 / Arena / m3 / 380».
- **Qué pasaba:** MAT-003 queda con costo nacional 1001 y costo extranjero 250; MAT-004 con 1002 y 380. Descripción y unidad quedan en «(no usar)».
- **Qué debe pasar:** Ningún importe entra a una columna que no le corresponde. Si el bloque no cabe desde la celda pulsada, no se propone nada hasta que se diga qué es cada columna.
- **Causa:** La misma de P-04: los números se acomodan en la siguiente columna que acepta números.
- **Corrección:** Si el bloque no cabe desde la celda elegida o parece traer clave, se pregunta y no se aplica nada hasta contestar. En `6356476` faltaban las claves que ya existen: es R‑02.
- **Pruebas:** aud. `p05_*` · `d_codes_that_are_numbers_are_never_a_cost` · `what_cannot_be_known_is_asked` · u176

#### P-04 · Pegar varias columnas no empieza en la celda pulsada

- **Severidad:** alto · punto D del encargo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (by_order, 251)`
- **Cómo se reproduce:** Pulsar Descripción de MAT-003 y pegar «Grava nueva / ton» y «Varilla nueva / kg». Igual desde Unidad, desde Familia y con una descripción que es número (3/4).
- **Qué pasaba:** El primer dato cae en Clave: se rechaza o se intenta un alta. Desde Costos, Fecha e Índices sí empieza bien. Las columnas que sobran quedan en «(no usar)» sin aviso.
- **Qué debe pasar:** El primer dato va a la celda pulsada y los demás siguen el orden de la vista, sin saltar columnas para buscar otro destino. Si sobran columnas, se dice.
- **Causa:** La celda pulsada solo se respeta si se pega una columna o si los datos son números o fechas; además el reparto salta las columnas que «no admiten» el dato.
- **Corrección:** Sin clave, el bloque empieza en la celda elegida y sigue el orden de la vista sin saltar columnas. Lo que no cabe se dice. En `6356476` faltaba lo mismo con clave: es R‑02.
- **Pruebas:** aud. `p04_*` (4) · `d_a_block_without_code_starts_in_the_clicked_column` · `a_block_without_code_lands_cell_by_cell` · u174

#### P-06 · Un renglón de datos se toma por encabezado

- **Severidad:** alto · punto E del encargo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (Setup::new, 192)`
- **Cómo se reproduce:** Pegar «MAT-001 / Unidad» y «MAT-002 / pza».
- **Qué pasaba:** El primer renglón se descarta como encabezado.
- **Qué debe pasar:** Un renglón dudoso se conserva como dato y la vista previa pide confirmar.
- **Causa:** Basta con reconocer la mitad de las celdas del primer renglón.
- **Corrección:** Un primer renglón dudoso se conserva como dato y se pregunta «son encabezados» o «son datos». «Pegar» queda apagado mientras tanto. En `6356476` faltaba el título que no se reconoce: es R‑03.
- **Pruebas:** aud. `p06_*` · `e_a_row_of_data_is_not_a_header` · u175

#### P-07 · Un solo dato inválido cambia el destino de toda la columna

- **Severidad:** alto · punto F del encargo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (shape_of, 150; by_order, 251)`
- **Cómo se reproduce:** Pulsar Costo nacional y pegar «10.00», «N/A», «12.00». También «MAT-003 / Grava / m3 / 10.00» con un N/A en otro renglón.
- **Qué pasaba:** Una columna: todo queda en «(no usar)» y no entra nada. Cuatro columnas: los costos pasan a Familia y, con «crear las familias que faltan», se crean familias llamadas «10.00» y «12.00».
- **Qué debe pasar:** Entran 10 y 12 en su recurso y N/A se rechaza como costo inválido.
- **Causa:** La columna se clasifica con todos sus valores; uno que no sea número la convierte en texto.
- **Corrección:** Cada columna se reconoce por la mayoría de sus datos. El dato malo se rechaza en su renglón.
- **Pruebas:** aud. `p07_*` (3) · `f_one_bad_cell_does_not_move_its_column` · `amounts_are_read_exactly_or_not_at_all`

#### P-15 · Ordenar una lista puede cerrar el programa

- **Severidad:** alto
- **Dónde:** `crates/neodapus-app/src/resource_list.rs (compare, 261 a 278)`
- **Cómo se reproduce:** Ordenar por Descripción con textos que solo cambian en mayúsculas y en ceros a la izquierda: Tubo 1, tubo 1, Tubo 01, tubo 01.
- **Qué pasaba:** El programa se cierra en 28 de 60 listas de prueba. Con 200 recursos y 4 parecidos, 4 de cada 200; en 500 con 20 parecidos, 112 de 200. Se vio en la ventana.
- **Qué debe pasar:** Nunca se cierra y el orden siempre es el mismo.
- **Causa:** La comparación no es un orden total: da iguales a dos textos que frente a un tercero quedan en lados distintos.
- **Corrección:** Los textos se comparan con un orden total (`natural_reading`); los empates se resuelven por la clave.
- **Pruebas:** aud. `p15_*` · u181, con 200 textos casi iguales

#### P-19 · La vista previa sin clave no dice a qué recurso va cada renglón

- **Severidad:** alto
- **Dónde:** `crates/neodapus-desktop/src/dialogs/resource_paste.rs (table, 166)`
- **Cómo se reproduce:** Cualquier pegado sin clave.
- **Qué pasaba:** Se ven el número de renglón, «Cambia costo nacional» y el dato. No se ven la clave ni la descripción del recurso.
- **Qué debe pasar:** Cada renglón dice clave y descripción del recurso destino, como lo pedía el plan aprobado.
- **Causa:** El dato existe en el plan (PlanRow.label) y la ventana no lo dibuja.
- **Corrección:** La vista previa dice en cada renglón a qué recurso va, qué dato cambia y cómo queda.
- **Pruebas:** aud. `p19_*` · u173, u174 y u179

#### P-08 · No se puede pegar solo Compuesto o solo Subtipo

- **Severidad:** medio · punto G del encargo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (Setup::check, 230)`
- **Cómo se reproduce:** Pegar «Compuesto / +» sobre MAT-003, o «Subtipo / Renta» sobre EQ-001.
- **Qué pasaba:** «Diga qué dato es al menos una columna.» Junto con otros datos sí funciona, en altas y en existentes.
- **Qué debe pasar:** Se aplica, porque la vista previa ofrece esos destinos.
- **Causa:** check exige al menos una columna de tipo Cell.
- **Corrección:** `check` acepta Compuesto y Subtipo como datos.
- **Pruebas:** aud. `p08_*` (2) · `g_compound_or_subkind_alone_can_be_pasted` · `compuesto_y_subtipo_con_otros`

#### P-09 · Pasar de unidad ordinaria a porcentual por pegado no se puede

- **Severidad:** medio · punto H del encargo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (read_row, 514); crates/neodapus-domain/src/resource.rs (640)`
- **Cómo se reproduce:** Pegar «Clave / Unidad» con «MAT-003 / (%)mo».
- **Qué pasaba:** Se rechaza porque el recurso conserva su costo, y no hay forma de resolverlo desde el pegado. El sentido contrario sí funciona: pide costo y lo acepta. Un importe con unidad porcentual se rechaza bien.
- **Qué debe pasar:** El cambio quita el costo, lo registra en el historial, la vista previa lo dice y deshacer regresa todo.
- **Causa:** Una celda vacía nunca quita un costo y falta la excepción para este cambio de unidad (H-12).
- **Corrección:** El cambio quita el costo, lo anota en el historial, lo avisa antes y se deshace. Una celda vacía sigue sin borrar nada en los demás casos.
- **Pruebas:** aud. `p09_*` (2) · `h_from_ordinary_to_percentage_the_cost_leaves_on_the_record` · `de_porcentual_a_ordinaria` · u178

#### P-11 · «Distinto de» y «no contiene» tratan distinto a los que no tienen el dato

- **Severidad:** medio
- **Dónde:** `crates/neodapus-app/src/filters.rs (FilterOp::NotEquals, 186 y 245)`
- **Cómo se reproduce:** En la obra de demostración (22 recursos): Costo nacional distinto de 999999, y Subfamilia distinta de «zz».
- **Qué pasaba:** Con el costo salen 15: faltan los 7 sin costo. Con la subfamilia salen los 22, aunque ninguno tiene. En números y fechas «no contiene» no se ofrece en la ventana, así que ahí no aplica.
- **Qué debe pasar:** «Distinto de» y «no contiene» enseñan también los que no tienen el dato, en todas las columnas.
- **Causa:** Un texto que falta se compara como cadena vacía; un número o una fecha que falta se excluye.
- **Corrección:** Los que no tienen el dato también salen con «distinto de» y «no contiene», en todas las columnas (decisión de Antonio, D‑128).
- **Pruebas:** aud. `p11_*` · `negaciones_y_vacios` · `filtros_y_o`

#### P-12 · Un renglón rechazado aparta la clave del renglón bueno

- **Severidad:** medio
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (read_row, 546)`
- **Cómo se reproduce:** Pegar N-1 con costo «mal» y abajo N-1 con costo 10.
- **Qué pasaba:** Se rechazan los dos: el segundo por «clave repetida».
- **Qué debe pasar:** El primero se rechaza y el segundo entra.
- **Causa:** La clave se anota como usada antes de validar el renglón.
- **Corrección:** La clave se aparta solo si el renglón entra.
- **Pruebas:** aud. `p12_*` · `a_rejected_row_does_not_reserve_the_code`

#### P-14 · Deshacer se atora después de pegar con familia nueva

- **Severidad:** medio
- **Dónde:** `crates/neodapus-app/src/command.rs (AddFamily y su inverso RemoveFamily, 534 a 548)`
- **Cómo se reproduce:** Pegar un alta con familia nueva, guardar, cambiarle el precio, guardar y deshacer tres veces.
- **Qué pasaba:** El segundo deshacer falla: la familia «tiene 1 recurso(s)». Tampoco se puede deshacer nada anterior.
- **Qué debe pasar:** Se deshace todo lo posible y lo anterior sigue disponible.
- **Causa:** El recurso con dos precios guardados se desactiva en vez de eliminarse (regla aprobada) y sigue ocupando la familia que el deshacer intenta quitar.
- **Corrección:** Al deshacer, la familia que usa un recurso desactivado se queda y se avisa; lo anterior se sigue pudiendo deshacer. La regla de desactivar no cambió.
- **Pruebas:** aud. `p14_*` · `undo_goes_all_the_way_back_after_saving` · `undo_never_gets_stuck` (150 secuencias al azar)

#### P-16 · Copiar arrastrando recursos con claves de 30 caracteres puede cerrar el programa

- **Severidad:** medio
- **Dónde:** `crates/neodapus-app/src/resources.rs (consecutive_code, 588)`
- **Cómo se reproduce:** Arrastrar para copiar 12 recursos con claves TUBO-CONDUIT-PG-GALVANIZADO-88 a -99.
- **Qué pasaba:** El programa se cierra. Es raro: exige claves del largo máximo y muy parecidas.
- **Qué debe pasar:** Encuentra una clave libre o dice que no pudo.
- **Causa:** La función se llama a sí misma sin fin cuando la clave siguiente se recorta a una ya ocupada.
- **Corrección:** La clave consecutiva se busca con un ciclo que siempre termina.
- **Pruebas:** aud. `p16_*` · `copying_long_codes_always_ends` · u184

#### P-20 · El equipo de renta sin costo dice «por analizar»

- **Severidad:** medio · punto I del encargo
- **Dónde:** `crates/neodapus-desktop/src/views/catalog.rs (cost_cell, 36)`
- **Cómo se reproduce:** Ver la celda de costo por subtipo, compuesto y precio (sin capturar, cero y 12.50).
- **Qué pasaba:** Renta simple sin precio: «por analizar». Auxiliar simple sin precio: «por analizar». Todo lo demás es correcto; el cero y el importe se ven bien en los diez casos.
- **Qué debe pasar:** Costo horario y todo compuesto: «por analizar». Lo demás sin costo: «—».
- **Causa:** La condición usaba la naturaleza Equipo o Auxiliar y no el subtipo ni si es compuesto.
- **Corrección:** La celda usa el subtipo: «por analizar» en compuestos y costo horario; «—» en los demás. Es lo que ya decía RN‑08a.
- **Pruebas:** `punto_i_por_analizar_segun_subtipo` (subtipo, compuesto y simple; sin capturar, cero y con costo)

#### P-21 · Copiar sin encabezados y pegar en una vista muy reacomodada mueve columnas

- **Severidad:** medio · punto D del encargo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (by_order, 251)`
- **Cómo se reproduce:** Ocultar y cambiar de lugar varias columnas, copiar con Ctrl+C y pegar en la misma vista.
- **Qué pasaba:** En 61 de 600 vistas al azar el pegado propone cambios (por ejemplo, Costo final en Costo extranjero). Con las columnas de fábrica, o con una sola movida u oculta, no cambia nada. Con encabezados, 600 de 600 bien.
- **Qué debe pasar:** Pegar la propia copia en la misma vista no cambia nada.
- **Causa:** La misma de P-04.
- **Corrección:** La copia recordada se reconoce entera, con las columnas que tenía.
- **Pruebas:** `copia_en_la_misma_vista` (600 vistas al azar) · `copia_sin_encabezados_con_una_columna_movida`

#### P-10 · El filtro dice «está vacío (o es cero)» y un cero no sale

- **Severidad:** bajo · punto J del encargo
- **Dónde:** `crates/neodapus-app/src/filters.rs (FilterOp::label)`
- **Cómo se reproduce:** Filtrar Costo nacional con esa condición y un recurso con costo 0.
- **Qué pasaba:** El recurso con costo cero no aparece. El filtro trabaja bien; el texto no.
- **Qué debe pasar:** «está vacío» en las listas de recursos.
- **Causa:** Texto compartido con el filtro del presupuesto.
- **Corrección:** En las listas dice «está vacío». La hoja conserva su texto, porque ahí el cero sí cuenta como vacío.
- **Pruebas:** aud. `p10_*` · app `a_resource_being_edited_stays_and_a_zero_cost_is_not_empty`

#### P-13 · Se crea la familia de un renglón rechazado

- **Severidad:** bajo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (drop_unused_families, 470)`
- **Cómo se reproduce:** Con «crear las familias que faltan»: A-1 con costo «mal» y familia Fantasma, A-2 bueno y familia Real.
- **Qué pasaba:** Se crean Fantasma y Real.
- **Qué debe pasar:** Solo Real.
- **Causa:** Solo se quitan las familias sin uso que quedaron al final de la lista de cambios.
- **Corrección:** Solo se crean las familias de los renglones que entran.
- **Pruebas:** aud. `p13_*` · u156 y u157

#### P-18 · Una descripción de varios renglones cambia al copiarla y pegarla

- **Severidad:** bajo
- **Dónde:** `crates/neodapus-app/src/resource_paste.rs (to_tsv, 27)`
- **Cómo se reproduce:** Copiar y pegar en la misma obra un recurso con salto de línea en la descripción.
- **Qué pasaba:** Los renglones se unen con un espacio. La vista previa lo marca como cambio.
- **Qué debe pasar:** Copiar y pegar lo mismo no cambia nada, o el diseño dice que las descripciones van en un renglón.
- **Causa:** La copia cambia los saltos de línea por espacios.
- **Corrección:** La copia guarda los saltos de renglón entre comillas, como Excel.
- **Pruebas:** aud. `p18_*` · `celdas_con_saltos_y_comillas`

#### P-22 · Una falla en la tabla de columnas impide abrir toda la obra

- **Severidad:** bajo
- **Dónde:** `crates/neodapus-store (lectura del esquema 8)`
- **Cómo se reproduce:** Alterar a mano solo la tabla que guarda el acomodo de columnas.
- **Qué pasaba:** La obra no abre y se dice el motivo. El archivo no cambia.
- **Qué debe pasar:** Es seguro, pero esa tabla solo guarda la apariencia. Conviene abrir con las columnas de fábrica y avisar.
- **Causa:** Se trata igual que a las tablas con precios.
- **Corrección:** Si solo está dañada esa tabla, la obra abre con las columnas iniciales y avisa. El archivo no cambia al abrir. Las tablas con precios se revisan igual. En `6356476` faltaba guardar después: es R‑04.
- **Pruebas:** store `damaged_columns_open_with_the_initial_ones_and_a_notice`

#### P-23 · Faltaba una prueba sobre la copia de un recurso inactivo

- **Severidad:** bajo
- **Dónde:** `crates/neodapus-app/src/resources.rs (duplicate)`
- **Cómo se reproduce:** Cambiar esa línea a propósito y correr las pruebas del repositorio.
- **Qué pasaba:** Ninguna prueba lo detecta. Los otros 19 errores puestos a propósito sí se detectan.
- **Qué debe pasar:** Una prueba que falle si cambia el estado de la copia.
- **Causa:** Cobertura.
- **Corrección:** Se agregó la prueba. La copia queda **activa**, porque es un recurso nuevo (D‑122).
- **Pruebas:** `the_copy_of_an_inactive_resource_is_active`


### De la verificación de `6356476`

#### R-01 · La moneda solo se leía en el primer renglón

- **Severidad:** crítico, resto de P‑02
- **Dónde:** `paste_columns.rs (guess_header, read_heading)` y `resource_paste.rs (Setup::propose)`
- **Cómo se reproduce:** un título arriba y abajo «Clave / Descripción / Unidad / Costo USD»; «Costo» y abajo «USD»; o una columna «Moneda» con USD y MXN.
- **Qué pasaba:** 45 dólares entraban como 45 pesos.
- **Qué debe pasar:** la moneda escrita en cualquier parte cuenta, o el pegado se detiene.
- **Causa:** solo se revisaba el primer renglón con algo escrito.
- **Corrección:** el encabezado se busca debajo de los títulos y puede ocupar dos renglones. Otra moneda en un título, una nota, un importe o una columna «Moneda» detiene el pegado. Cada renglón debe estar en la moneda de su costo o se rechaza (D‑132).
- **Pruebas:** verif. `r01_*` · `pegado_monedas.rs` `r01_*` (5) y `a_currency_next_to_the_amount_is_not_dropped` · u187 y u188

#### R-02 · Con clave y sin encabezado, los importes se acomodaban donde cabían

- **Severidad:** crítico, resto de P‑04 y P‑05
- **Dónde:** `paste_columns.rs (code_columns)`
- **Cómo se reproduce:** pegar «MAT‑003 / Grava / m3 / 12.5 / 480», o «MAT‑003 / 480» con la celda de costo elegida.
- **Qué pasaba:** 12.5 entraba como pesos y 480 como dólares; en el otro caso, el precio reemplazaba la descripción.
- **Qué debe pasar:** se pregunta y no se aplica nada.
- **Causa:** se buscaba la siguiente columna que aceptara el dato, que es lo que el punto D prohíbe.
- **Corrección:** las columnas van seguidas. Desde la primera que no corresponde se pregunta. Un importe sin encabezado solo entra si se eligió la celda y el bloque cabe exacto. Si las claves de la obra vienen en otra columna, se pregunta.
- **Pruebas:** verif. `r02_*` · `pegado_monedas.rs` `r02_*` (2) · u189

#### R-03 · Un título que no se reconoce recorría los importes un recurso

- **Severidad:** crítico, resto de P‑06
- **Dónde:** `paste_columns.rs (guess_header)`
- **Cómo se reproduce:** elegir el costo de MAT‑003 y pegar «VALOR», «45», «46».
- **Qué pasaba:** 45 quedaba en MAT‑004 y 46 en MAT‑005; con «USD», además como pesos.
- **Qué debe pasar:** se pregunta si es un título.
- **Causa:** sin ningún nombre conocido, el primer renglón se daba por dato.
- **Corrección:** un texto arriba de importes, o el nombre de la lista arriba de la tabla, se pregunta. También un segundo renglón de texto bajo el encabezado cuando no hay clave.
- **Pruebas:** verif. `r03_*` · `pegado_monedas.rs` `r03_*` (2) y `r01_the_row_under_the_header_is_asked` · u190

#### R-04 · Sin la tabla de columnas, acomodarlas y guardar daba error

- **Severidad:** bajo, resto de P‑22
- **Dónde:** `neodapus-store/src/incremental.rs`
- **Cómo se reproduce:** quitar esa tabla del archivo, abrir, mover una columna y guardar.
- **Qué pasaba:** «no such table: resource_column», aunque el aviso decía que guardar lo corregía.
- **Qué debe pasar:** guardar la repone.
- **Causa:** el guardado suponía que la tabla existía.
- **Corrección:** si falta o perdió un campo, se crea igual que en una obra nueva. Nada más cambia en el archivo.
- **Pruebas:** verif. `r04_*` · `a_lost_table_of_columns_is_made_again_on_save`

#### R-05 · Faltaban dos pruebas

- **Severidad:** bajo, de P‑21 y P‑09. El programa ya se portaba bien.
- **Corrección:** se agregaron las dos.
- **Pruebas:** `what_is_remembered_only_counts_for_that_text` · `the_notice_counts_the_ones_that_lose_their_cost`

**Además, de sus observaciones:** una columna «ID» con 1, 2, 3 daba de alta recursos con esas claves. Ahora es la
clave solo si trae claves de la obra; si no, se pregunta (`an_id_column_is_the_code_only_if_it_brings_codes`).

### De la segunda verificación, sobre `0c3f9af`

#### R-06 · Con un total o un grupo, las claves se pegaban como costos

- **Severidad:** crítico, resto de P‑05
- **Dónde:** `paste_columns.rs (Order::guess, Order::from)`
- **Cómo se reproduce:** con los materiales 1001 y 1002 en la obra, elegir el costo nacional de MAT‑001 y pegar sin encabezado «1001 / 250», «1002 / 380» y «TOTAL GENERAL / 630». También con un grupo, una nota, un vacío o una clave repetida; y con la clave después del importe, en una columna que ya no cabe en la vista.
- **Qué pasaba:** MAT‑001 quedaba con 1001 pesos y 250 dólares, sin preguntar. De 60 000 tablas, 2 661 cambiaban lo que no debían.
- **Qué debe pasar:** se pregunta si la primera columna es la clave.
- **Causa:** se listaban los casos dudosos. Una celda vacía o repetida bastaba para dar por seguro que no eran claves, y lo que no cabía en la vista no se comparaba con la obra.
- **Corrección:** es al revés: sin encabezado, varias columnas solo van por posición si se demuestra que no traen la clave. Una sola clave de la obra, en cualquier columna y escrita aun como «1,002.00», hace que se pregunte. También los números seguidos, como 1.01 y 1.02 (D‑133).
- **Pruebas:** verif. `r06_*` y `sin_encabezado_y_con_claves` · `pegado_sin_encabezado.rs` `r06_*` (4) · u191

#### R-07 · La pregunta de la moneda no decía que lo pegado nombra otra

- **Severidad:** medio, resto de R‑01
- **Dónde:** `resource_paste.rs (doubt_currencies, check_currency)`
- **Cómo se reproduce:** pegar «PRECIOS EN USD» y abajo «Clave / Costo».
- **Qué pasaba:** solo decía que «Costo» no dice su moneda. Contestar «nacional» metía 45 dólares como 45 pesos.
- **Qué debe pasar:** la pregunta dice dónde aparece la otra moneda.
- **Causa:** las otras monedas solo se buscaban para los costos ya reconocidos.
- **Corrección:** la pregunta lo dice. Además, un renglón que nombra otra moneda en una celda que no se usa se rechaza, aunque se conteste «nacional».
- **Pruebas:** verif. `r07_*` · `pegado_sin_encabezado.rs` `r07_*`

#### R-08 · Algunas maneras de escribir otra moneda no se notaban

- **Severidad:** medio, resto de R‑01
- **Dónde:** `paste_columns.rs (words_of, named_currency, only_currency, signals)`
- **Cómo se reproduce:** «Precios en moneda extranjera» arriba de «Clave / Costo nacional», o «USD/m3» en una columna sin título.
- **Qué pasaba:** el importe entraba en pesos. Fallaban 50 de 480 casos, todos con un encabezado que dice pesos.
- **Qué debe pasar:** se detiene, igual que con «USD».
- **Causa:** no estaban en la lista de nombres, y una unidad pegada al código lo escondía.
- **Corrección:** se agregaron esas y otras. Fuera de una descripción, cualquier celda que nombre otra moneda detiene el costo.
- **Pruebas:** verif. `r08_*` y `otra_moneda_en_cualquier_lugar` (480 casos) · `pegado_sin_encabezado.rs` `r08_*`

**De sus observaciones:** un renglón vacío justo debajo del encabezado, sin clave, ahora se pregunta. No choca con el
punto A: nada se recorre sin que el usuario lo diga, y un vacío en medio sigue guardando su lugar. Se agregó la
prueba de una obra cuya moneda nacional no es el peso (`pesos_are_not_the_national_currency_of_every_site`).

### De las verificaciones antes de subir

#### R-09 · Cantidad y precio entraban como costo nacional y extranjero

- **Severidad:** crítico
- **Dónde:** `paste_columns.rs (Order::propose)`
- **Cómo se reproduce:** elegir un costo nacional y pegar sin encabezado «2 / 250.50» y «4 / 380». También precio e IVA, precio y precio anterior, o «ton / 2 / 450» desde Unidad.
- **Qué pasaba:** quedaban 2 pesos y 250.50 dólares, sin preguntar.
- **Qué debe pasar:** se pregunta qué es cada columna.
- **Causa:** bastaba con que el bloque cupiera exacto desde la celda elegida.
- **Corrección:** con dos o más columnas de números y alguna que caería en un costo, se pregunta por cada una. Una sola columna sigue entrando igual (D‑134).
- **Pruebas:** verif. `r09_*` · `pegado_sin_encabezado.rs` `r09_*`

#### R-10 · Un grupo no se notaba si su texto estaba en una columna sin usar

- **Severidad:** medio, resto de C‑06
- **Dónde:** `resource_paste.rs (Setup::odd)`
- **Cómo se reproduce:** «Insumo / Costo MXN» y abajo «Cemento / 10», «ACEROS», «Varilla / 20».
- **Qué pasaba:** «ACEROS» ocupaba el lugar del segundo recurso.
- **Qué debe pasar:** se pregunta.
- **Causa:** solo se miraban las columnas que se pegan.
- **Corrección:** se miran todas las que traen datos.
- **Pruebas:** verif. `r10_*` · `pegado_sin_encabezado.rs` `r10_r11_*`

#### R-11 · Una sola respuesta para renglones distintos

- **Severidad:** medio, resto de C‑06
- **Dónde:** `resource_paste.rs (set_skip_odd)` y la vista previa
- **Cómo se reproduce:** un renglón bueno sin unidad y, más abajo, un «TOTAL».
- **Qué pasaba:** se saltaban los dos o ninguno.
- **Qué debe pasar:** cada uno se contesta aparte.
- **Causa:** la respuesta se guardaba una sola vez.
- **Corrección:** se pregunta por renglón. Si son varios, también se pueden contestar todos juntos.
- **Pruebas:** verif. `r11_*` · `pegado_sin_encabezado.rs` `r10_r11_*` · u191

#### R-12 · Una copia de otra obra con otras monedas entraba con las de esta

- **Severidad:** crítico
- **Dónde:** `paste_columns.rs (Order::propose)`
- **Cómo se reproduce:** copiar sin encabezados de una obra en dólares, cerrar y abrir el programa, y pegar en la celda de la clave de una obra en pesos con la misma vista.
- **Qué pasaba:** 11 dólares quedaban como 11 pesos. Mientras NEODAPUS recuerda la copia, no pasaba.
- **Qué debe pasar:** se pregunta qué costo es cada columna.
- **Causa:** la columna del estado se tomaba por prueba de que la copia era de esta vista. Dice qué es cada columna, no en qué moneda está.
- **Corrección:** se quitó esa excepción. El aviso dice que copiar con encabezados evita la pregunta.
- **Pruebas:** verif. `r12_*` · `what_is_copied_comes_back_the_same`

### Los últimos, sobre `eeab8ae`

#### R-13 · Contestar «nacional» metía un renglón que dice otra moneda

- **Severidad:** medio
- **Dónde:** `resource_paste.rs (check_currency)`
- **Cómo se reproduce:** pegar un renglón que dice «Dlls» en Unidad, y contestar que el costo es el nacional.
- **Qué pasaba:** el pegado se detenía y decía dónde estaba la otra moneda; al contestar «nacional», ese renglón entraba en pesos.
- **Qué debe pasar:** ese renglón se rechaza y los demás entran.
- **Causa:** por renglón solo se revisaban las columnas que no se usan.
- **Corrección:** se revisan todas. En una descripción, «perfil euro» no es una moneda; «Dlls» sola o «precio en dólares» sí.
- **Pruebas:** verif. `r13_*` (2) · `pegado_sin_encabezado.rs` `r13_*`

#### R-14 · Muchos títulos seguidos no se notaban

- **Severidad:** medio, resto de R‑10
- **Dónde:** `paste_columns.rs (odd_rows)`
- **Cómo se reproduce:** sin clave, «Varilla / 10», «MALLAS», «PINTURAS», «TUBOS», «Malla / 20».
- **Qué pasaba:** no preguntaba, y 20 iba al quinto recurso.
- **Qué debe pasar:** se pregunta, como cuando hay uno solo.
- **Causa:** se notaban solo si la mitad o más de los renglones traían varios datos.
- **Corrección:** un renglón de solo texto se pregunta si algún otro trae texto e importe. Si se contesta que es un dato, guarda su lugar.
- **Pruebas:** verif. `r14_*` (2) · `pegado_sin_encabezado.rs` `r14_*`

#### R-15 · Un solo importe caía en un costo que no se eligió

- **Severidad:** medio, resto de R‑12
- **Dónde:** `paste_columns.rs (Order::propose)`
- **Cómo se reproduce:** con un solo costo a la vista, pegar en la celda de la clave una copia sin encabezados de otra obra en otra moneda.
- **Qué pasaba:** 11 dólares entraban como 11 pesos.
- **Qué debe pasar:** se pregunta qué costo es.
- **Causa:** con una sola columna de números bastaba con que cayera en su lugar.
- **Corrección:** sin encabezado, un importe solo entra sin preguntar en la celda de costo que se eligió (D‑135).
- **Pruebas:** verif. `r15_*` · `pegado_sin_encabezado.rs` `r15_*`

#### R-16 · Con dos columnas de claves de la obra, la segunda no detenía el pegado

- **Severidad:** crítico; estuvo solo en `87f0bd4`, que no se subió a `main`
- **Dónde:** `paste_columns.rs (Order::elsewhere)`
- **Cómo se reproduce:** con A1 y MAT‑001 en la obra, pegar sin encabezado «A1 / MAT‑001 / 45» en la celda de la clave.
- **Qué pasaba:** solo se preguntaba la moneda; 45 quedaba en A1, con MAT‑001 como descripción.
- **Qué debe pasar:** se pregunta qué es cada columna, porque no se sabe cuál dice el recurso.
- **Causa:** un ajuste para no preguntar de más cuando una descripción es igual a otra clave.
- **Corrección:** se quitó el ajuste. Se pregunta de más, y eso no daña nada.
- **Pruebas:** verif. `r16_dos_columnas_de_claves`

### Encontrados al corregir

#### C-01 · Con varios recursos elegidos, los datos pasaban a otros

- **Severidad:** alto
- **Dónde:** `neodapus-desktop/src/app.rs (paste_resources)`
- **Cómo se reproduce:** elegir MAT‑002 y MAT‑005, y pegar dos costos sin clave.
- **Qué pasaba:** iban del último pulsado hacia abajo, a recursos que no estaban elegidos.
- **Qué debe pasar:** van solo a los elegidos que se ven, en su orden; lo que sobra se rechaza.
- **Causa:** solo se tomaba en cuenta el recurso activo, no la selección.
- **Corrección:** `resource_paste::targets`.
- **Pruebas:** `the_selection_decides_the_resources` · u179

#### C-02 · Una clave repetida desde M1.1 se pegaba en el primer recurso que la tuviera

- **Severidad:** medio
- **Dónde:** `neodapus-app/src/resource_paste.rs (find)`
- **Cómo se reproduce:** en una obra de M1.1 con dos materiales de la misma clave, pegar un costo con esa clave.
- **Qué pasaba:** cambiaba uno de los dos sin decirlo.
- **Qué debe pasar:** se rechaza y se dice que la clave está repetida.
- **Causa:** la búsqueda devolvía el primero.
- **Corrección:** `with_code` devuelve todos; con más de uno el renglón se rechaza.
- **Pruebas:** `a_code_repeated_since_m11_is_not_guessed`

#### C-03 a C-05 · Tres de pantalla, vistos en las capturas

- **Severidad:** bajo
- **C-03:** la flecha de «465 → 10» no existe en la letra del programa y salía un cuadro. Ahora dice «de 465 MXN a 10 MXN».
- **C-04:** la lista para elegir qué es cada columna no enseñaba todas las opciones. **La primera corrección
  no bastó:** la lista seguía cortada y había que recorrerla. Lo mostró la prueba propia que pidió la verificación. Ahora caben las 21.
  `the_list_of_a_column_shows_every_option`, a 1366 × 768 y 1920 × 1080, · u177
- **C-05:** al sobrar datos con varios elegidos, el motivo hablaba de un solo elegido. Se corrigió el texto.

#### C-06 · Sin clave, un grupo o un total ocupaba el lugar de un recurso

- **Severidad:** alto
- **Dónde:** `neodapus-app/src/resource_paste.rs (plan)`
- **Cómo se reproduce:** elegir la descripción de MAT‑001 y pegar «Grava / m3 / 45», «ACEROS» y «Varilla / kg / 20».
- **Qué pasaba:** MAT‑002 cambiaba su descripción a «ACEROS» y los datos de la varilla iban a MAT‑003. Un total al final cambiaba un recurso más.
- **Qué debe pasar:** se pregunta si ese renglón se salta o guarda su lugar.
- **Causa:** cada renglón con algo escrito contaba como un recurso.
- **Corrección:** `odd_rows` los encuentra y «Pegar» queda apagado hasta contestar. Con clave no hace falta.
- **Pruebas:** `rows_that_are_not_a_resource_are_asked_and_skipped` · u191

### Detalles de pantalla

| Id | Corrección | Prueba |
|---|---|---|
| V-01 | Es P‑19: la vista previa dice a qué recurso va cada renglón | u173 |
| V-02 | Los dos cuadros de «está entre» tienen el mismo ancho | u182 |
| V-03 | «Quitar todas» va junto a «Agregar condición» | u182 |
| V-04 | «1 nuevo y 1 con cambios» | u157 |
| V-05 | Renombrar, Fusionar y Eliminar van en el mismo renglón | u183 |
| V-06 | «Acerca de» explica que el número interno de versión cambia al cerrar la etapa. El número no cambió | Sin prueba propia: solo es texto |

## 2. Pruebas que se corrieron

En el equipo de desarrollo, Linux, con el código que se sube:

| Qué | Resultado |
|---|---|
| Formato y Clippy con `-D warnings` | Sin avisos |
| Suite completa | **562 pasan, 0 fallan** (antes 420) |
| Prueba de uso, con ratón, teclado y portapapeles | **374 de 374** (antes 341) |
| Recorrido de pantallas | 87 de 87 |
| Mini Súper | Cuadra al centavo |

La corrida de GitHub en Linux y Windows sobre el commit que se sube se anota en el informe que se entrega a
Antonio: su número no existe hasta que se sube.

**Pruebas nuevas,** en `crates/neodapus-store/tests/`. Trabajan sobre un archivo real y comparan contra
resultados escritos a mano o llevados aparte, no contra el código que prueban:

| Archivo | Pruebas | Qué comprueba |
|---|---|---|
| `auditoria_hallazgos.rs` | 34 | Las de la auditoría, una o más por hallazgo |
| `auditoria_copias.rs` | 8 | Copiar y pegar en 600 vistas reacomodadas, comillas, inactivos y homologados |
| `auditoria_listas.rs` | 6 | Filtros y buscador contra una consulta de referencia, choques entre dos sesiones, fórmulas |
| `auditoria_matriz.rs` | 1 | 4 000 tablas al azar con encabezado, contra una hoja calculada aparte |
| `pegado_matriz.rs` | 1 | La matriz de casos de abajo |
| `pegado_monedas.rs` | 13 | R‑01 a R‑03 con sus variantes, «ID», dos tablas juntas; 8 000 tablas de proveedor al azar, de las que se sabe qué es cada importe |
| `pegado_sin_encabezado.rs` | 14 | R‑06 a R‑15 y C‑06: claves de números y de letras, con totales, grupos, notas, vacíos y repetidas, en cada columna y desde cada celda |
| `verificacion_*.rs` | 16 | Las de la primera verificación independiente; una prueba 32 000 tablas al azar |
| `verificacion_final_*.rs` | 17 | Las de las verificaciones siguientes: 6 000 tablas sin encabezado, 1 000 semillas de cotización, 480 casos de moneda y 1 728 de costo |
| `pegado_recursos.rs` | 25 | A a H uno por uno; 3 000 bloques sin clave al azar, revisados celda por celda |
| `todo_junto.rs` | 3 | 120 obras con 40 cambios al azar cada una: solo cambia lo que se pidió; deshacer, rehacer, guardar y abrir |

**La matriz del pegado,** 1 296 combinaciones, todas:

| Qué se combina | Variantes |
|---|---|
| Encabezado y moneda | Sin encabezado; «Costo nacional MXN»; «Costo MXN»; «Costo» sin moneda, que se detiene hasta elegirla; costo nacional en euros; costo extranjero en euros |
| Clave | Con ella, mezclando recursos nuevos y existentes; sin ella, desde la celda elegida |
| Renglones vacíos en medio | 0, 1 y 2, y siempre uno al final |
| Columnas | De fábrica, movidas y con la descripción oculta; familia y subfamilia van vacías |
| Unidad | Igual, otra, porcentual sin importe, porcentual con importe |
| Errores | Ninguno, uno y dos |

852 se aplicaron, 432 se detuvieron por los euros y en 12 no había ningún renglón bueno. En cada una se revisa qué
recurso recibió cada dato, qué campo cambió, el importe y su moneda, los renglones rechazados, el historial, y que
deshacer y rehacer regresan lo mismo. Una de cada siete, además, se guarda y se vuelve a abrir.

**Tablas al azar.** Aparte de lo que corre siempre, se probaron más: 60 000 tablas propias y 160 000 de la prueba de
la auditoría, cinco veces sus semillas. Ninguna dejó un importe en otro recurso, otro dato u otra moneda. Antes de
llegar ahí esas pruebas encontraron más variantes de R‑01 a R‑03, ya corregidas: títulos seguidos, un renglón vacío bajo el título, claves en otra columna o «1001 M.N.» tomado por descripción, entre otros.

Con la regla de D‑133 a D‑135 se corrieron aparte las 60 000 tablas sin encabezado de la segunda verificación, sus 6 000
semillas de cotización, 30 000 tablas propias y 8 000 semillas más de la primera: ninguna dejó un importe fuera de su lugar.

La de bloques sin clave es otra: 3 000 bloques sin clave sobre vistas cualesquiera. 1 225 se aplicaron, 191 no cambiaban
nada, 1 002 terminaron en pregunta y los demás traían la clave dentro, que es otro caso.

**Cambios a pruebas que ya existían.** Ninguna se quitó. En la última vuelta, las que pegaban «10 / 1» y «20 / 2» sin
encabezado (P‑04, P‑07, `r02_*`, `d_*`, `what_cannot_be_known_is_asked` y la matriz), y dos que pegan su propia copia sin encabezados, contestan primero la pregunta de
R‑09 y conservan su resultado.

- Tres de la auditoría se ajustaron. Una buscaba un renglón por su posición, y ahora los vacíos cuentan. Dos
  esperaban lo contrario de lo que Antonio decidió después: que «distinto de» no enseñe lo que no tiene el dato
  (D‑128), y que «Costo» sin moneda entre como nacional (D‑131). Donde la auditoría escribió «Costo» para probar
  otra cosa, la prueba elige la moneda, como hará quien pega.
- Una comparaba el texto del motivo de C‑05, y el paso u155 de la prueba de uso esperaba los encabezados sin
  moneda. El paso u158 contesta ahora la pregunta de dónde empieza el bloque. A las demás solo se les cambió la
  forma de llamar al pegado, no lo que esperan.
- `columns_are_recognized_by_header_or_by_order` **sí cambió, como proponía la auditoría.** Pedía que un precio sin
  encabezado se saltara Familia y Subfamilia hasta un costo. R‑02 mostró que así una cantidad entra como pesos y el
  precio como dólares, y el punto D lo prohíbe. Ahora pide que se pregunte. La versión anterior de este documento
  defendía lo contrario: era un error.
- Por lo mismo, las que pegaban sin encabezado para probar otra cosa contestan la pregunta: P‑07 y F, el paso u158,
  y la copia en la misma vista, que contesta con la columna verdadera. La matriz elige la celda de la clave.

## 3. Qué se revisó y qué no

«Comprobado» quiere decir que se corrió y se comparó el resultado, no que se leyó el código.

| Área | Comprobado | No se comprobó |
|---|---|---|
| Portapapeles y pegado | Vacíos, LF y CRLF, comillas, encabezados repetidos y desconocidos, columnas ocultas y movidas, selección múltiple, inactivos, homologados, claves repetidas, familias, subtipos, porcentuales, fechas, signo, miles y precisión máxima | Excel abierto en Windows, con otro idioma o separador decimal |
| Costos | Que editar, pegar, copiar, mover de familia, guardar o abrir no cambie otro costo ni moneda; cero y sin capturar; historial y origen; fórmulas al pegar | Una obra real grande con precios en dos monedas |
| Listas y filtros | Todas las condiciones contra una consulta de referencia, Y / O, orden de textos casi iguales, grupos, y que mirar no cambia nada | — |
| Acciones sobre varios | Eliminar, desactivar, copiar, cambiar de familia y arrastrar solo toman lo que se ve (u87, u88 y u185) | — |
| Familias | Agregar, renombrar, fusionar con subfamilias del mismo nombre, eliminar, deshacer, guardar y abrir, dos sesiones | — |
| Columnas | Mover, ocultar, restablecer, guardar, obras de esquemas 1 a 7, tabla dañada, dos sesiones | — |
| Buscador | Contra una consulta de referencia: palabras, inicio, acentos, ñ, naturaleza, subtipo, familia, estado | — |

## 4. Paridad con OPUS

**El pegado no es la importación de Excel del manual.** Son dos herramientas distintas:

| | Pegar, pág. 60 | Importar de Excel, págs. 127 y 128 |
|---|---|---|
| Qué toma | Lo que se copió | Una hoja: renglón de inicio y de fin, y una celda por cada campo |
| Actualizar los que existen | Sí, con vista previa | Solo con «confirmar actualización», y si coinciden unidad y tipo |
| Campos | Los de la vista | Además peso, origen y proveedor; también matrices |
| En NEODAPUS | Implementado | **No está.** Es de M1.9 (Liga Office) |

| Función | Manual | Estado | Etapa |
|---|---|---|---|
| Copiar y pegar en los catálogos | Pág. 60 | Implementado; se agregan la vista previa y la revisión de moneda [P] | M1.2.4 |
| Familias: agregar, eliminar, cambiar a varios | Págs. 116, 117 y 119 | Implementado; renombrar y fusionar son propios [P] | M1.2.4 |
| Ordenar, agrupar y buscar en la vista | Págs. 66 y 67 | Implementado | M1.2.4 |
| Copiar un recurso arrastrándolo | Pág. 253 | Implementado | M1.2.4 |
| Editor de filtros | Págs. 68 a 70 | **Parcial:** sin grupos de condiciones dentro de otros | Revisión de la interfaz (D‑114) |
| Formato de columnas | Págs. 32, 33 y 35 | **Parcial:** no se carga de otra obra | Revisión de la interfaz (D‑114) |
| Buscador de recursos | Págs. 62 a 65 | **Parcial:** solo la obra; F5 no lo abre | M1.2.6 (D‑120) |
| Proveedor en las listas; «precio reciente» | Págs. 66 a 70 | **Diferido** | M1.2.5 |
| Importar de Excel | Págs. 127 y 128 | **Fuera de M1.2.4** | M1.9 |
| Vínculo vivo con Excel (S‑06) | Págs. 122 a 125 | **Fuera de M1.2.4** | Decide Antonio |
| Factor de demanda y salario tabulado (S‑02); costo horario en la lista (S‑03) | Pág. 10 | **Fuera de M1.2.4** | Propuesta: M1.4 y M1.5 |

Contra el manual, lo que era defecto de M1.2.4 es lo de §1; ninguna diferencia de esta tabla se corrigió
adelantando otra etapa.

## 5. Cierre técnico

**Qué fallaba de fondo.** El pegado adivinaba: quitaba renglones vacíos, ignoraba la moneda, y buscaba otra columna
cuando un dato no cabía. Ahora conserva la posición, compara la moneda y, si no puede saber, pregunta y no aplica.

**Riesgos que quedan.** Los cuatro primeros se evitan pegando con la clave y con encabezados que digan la moneda, como
hace «Copiar con encabezados».

1. **Sin encabezados, la celda elegida dice qué costo es.** Si se elige Costo nacional y se pegan números sueltos que
   en realidad eran dólares, sin nada que lo diga, entran como pesos. Si se elige otra celda, ya
   se pregunta. Es la regla del manual (pág. 60).
2. **Un renglón con nombre y sin costo, que trae algo más, guarda el lugar de un recurso.** Por ejemplo «2 / MALLAS», o un
   grupo con nota, guion o cero, si se pega sin la clave.
3. **Claves nuevas de puras letras, desde una celda de texto,** se toman por el dato de esa celda si no están en la obra.
4. **Un total sin nombre debajo de una sola columna de importes** se toma por el costo del recurso que sigue. En estos tres,
   la vista previa enseña a qué recurso va cada renglón y qué cambia.
5. **12/01/2026 se lee 12 de enero.** Una hoja con fechas de Estados Unidos entraría cambiada. La vista previa
   escribe el mes en letra.
6. Una versión anterior del programa no abre una obra guardada con esta. No es nuevo: viene de las columnas.

**Mejora anotada para otra entrega:** «Cambio de perfil euro» en una descripción rechaza el renglón de más, porque
«cambio» y «euro» juntos se leen como una moneda. «45 USD = 780 MXN» junto a un importe entra si el encabezado dice pesos,
porque nombra las dos monedas y se toma como tipo de cambio. Y falta el aviso de moneda cuando sin encabezado se toma el costo nacional.

**Lo que le toca comprobar a Antonio**

1. En Windows, con Excel abierto: copiar con encabezados un catálogo, cambiar precios y pegar de regreso.
2. Lo mismo dejando un renglón vacío en medio.
3. Pegar una hoja suya de precios, sobre **una copia** de una obra, y revisar la vista previa.

## 6. Pregunta para Antonio

**Número interno de versión.** Sigue en `0.1.0-m1.1` y es el que se anota en los archivos (F‑13). Se decide en
el plan de M1.2.5.

Dos puntos que la auditoría dejó a revisar se quedan como están, por reglas ya aprobadas: un auxiliar simple sin
precio dice «—» (RN‑08a), y la copia de un recurso inactivo queda activa, porque es un recurso nuevo (D‑122).
