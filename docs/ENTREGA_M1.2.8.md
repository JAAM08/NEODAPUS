# Entrega M1.2.8 · Documentos adjuntos y campos personalizados

> **Estado: APROBADA Y CERRADA por Antonio el 29/12/2026** (bitácora D-194). Commit aprobado: `29d49d2`, que pasó completo en
> Linux y en Windows. El cierre está en `CIERRE_M1.2.8.md`. **Quedan pendientes sus diez pasos a mano en Windows**
> (sección 6), y ninguno está hecho; lo que salga se corrige.
> Plan: `PLAN_M1.2.8.md`. Diseño: `DISEÑO_M1.2.md`, §5.12. Decisiones: D-177 a D-194.
>
> [D] lo dice el manual de OPUS, [R] se deduce de él y [P] es regla propia de NEODAPUS. Las 30 decisiones y su
> clasificación están en la sección 1 del plan.

## 1. Resultado

- **Documentos:** a un recurso, un proveedor o una cotización le agregas PDF, fotos, planos, hojas y textos. Van dentro del
  archivo: hasta 25 MB cada uno y 300 MB en total. Se abren con el programa de tu equipo.
- **Campos propios en los catálogos:** texto, número, fecha, sí o no, y calculados. Con porcentaje, moneda y decimales.
- **Pegar desde Excel** también llena tus campos. Lo que se puede leer de dos maneras se pregunta.
- **Entre archivos:** al copiar, enviar, comparar y homologar se dice qué pasa con los campos y los documentos, y por qué.
- **Tareas largas:** con más de 4 MB de documentos, guardar, abrir, respaldar y restaurar siguen aparte, con «Cancelar».
- **Bibliotecas en el respaldo .zip,** con sus documentos.
- **«THWN / 2», con espacios,** ya no se lee como THWN: se resalta y no descarta (decisión 9).

![Los documentos de un recurso](capturas/prueba-de-uso/u303_descripcion_de_un_documento.png)
![Campos en la lista](capturas/prueba-de-uso/u318_campos_en_la_lista.png)
![Qué campos pasan al copiar](capturas/prueba-de-uso/u327_copiar_dice_que_campos_pasan.png)

**El formato del archivo cambia:** obra 9 y biblioteca 4. Se cambia la primera vez que guardas, no al abrir. **Después ya no
abre en M1.2.7.** Conviene respaldar antes. La versión que se anota en los archivos es `0.1.0-m1.2.8`.

## 2. Criterios de aceptación, prueba y resultado

Son los de la sección 10 del plan. Las `u` son pasos de la prueba de uso, con ratón y teclado.

| Criterio | Prueba | Resultado |
|---|---|---|
| Un PDF de 25 MB exactos se guarda, se respalda, se restaura y conserva su huella; con 1 byte más se rechaza | `--medir-documentos`; `a_document_enters_up_to_the_exact_limit`; `the_total_is_300_mb_exactly_and_warns_from_240` | Pasa |
| Se rechazan un programa renombrado, un documento con macros y los nombres prohibidos | `dangerous_names_are_rejected_and_accents_are_not`; `a_dangerous_name_in_the_file_is_not_used`; u302 | Pasa |
| Un documento alterado se detecta, y los cuatro casos se distinguen | `altered_documents_are_named_and_never_opened`; `a_document_without_content_stops_the_file_from_opening`; `a_read_error_only_stops_that_document` | Pasa |
| La copia temporal se borra al cerrar; lo no guardado desaparece | `what_is_opened_is_a_checked_read_only_copy`; u312 | Pasa |
| Quitar un documento o un campo se deshace, con sus valores | `documents_are_added_described_and_removed_with_undo`; `a_used_field_is_not_removed_and_removing_undoes_whole`; u307 y u323 | Pasa |
| Se importan definiciones, sin valores y solo al confirmar | `a_missing_definition_is_imported_apart`; u324 y u328 | Pasa |
| La longitud mide lo mismo en captura, pegado, importación, copia y archivo | `a_new_text_that_does_not_fit_is_rejected_whole`; `a_text_that_does_not_fit_is_named_and_never_cut`; `long_texts_of_m127_are_kept_point_by_point` | Pasa |
| Ninguna elección de porcentaje cambia una celda que no la necesitaba | `a_mixed_column_asks_only_what_can_be_read_twice`; u321 | Pasa |
| Un documento de otro tamaño o alterado no se abre, no se copia y no se saca; lo demás funciona | `altered_documents_are_named_and_never_opened`; `a_damaged_document_stops_the_whole_copy` | Pasa |
| «Guardar una copia…» no reemplaza sin preguntar ni deja una copia a medias | `a_copy_is_saved_whole_or_not_at_all`; u306 | Pasa |
| Ningún pegado aplica una columna sin ver su destino ni con una fecha sin elegir, y se deshace de una vez | `without_headings_the_order_has_to_be_confirmed`; `an_ambiguous_date_is_chosen_before_pasting`; u321 | Pasa |
| Ninguna copia crea ni cambia un campo, y «Año» nunca pasa solo a «Ano» | `copying_never_changes_a_definition`; `a_name_with_another_letter_is_chosen_by_hand`; `an_empty_one_that_only_looks_alike_never_clears_mine`; u327 | Pasa |
| Renombrar un campo no cambia ningún resultado ni toca otro | `renaming_fixes_every_formula_and_undoes_in_one_step`; u322 | Pasa |
| Quitar el documento de una cotización no cambia un precio ni un registro | `removing_the_pdf_of_an_applied_quote_keeps_its_prices_and_history`; u310 | Pasa |
| Abrir una obra no carga sus documentos | `--medir-documentos`, memoria más alta con 300 MB | Pasa |
| Ningún precio, costo, fecha, moneda ni total cambia por usar documentos o campos | Segundo cálculo en `tests_documents.rs` y `tests_format9.rs`; `the_dates_and_costs_of_a_resource_are_read_as_before` | Pasa |
| Ningún documento se pierde al guardar, copiar, respaldar o terminar el programa de golpe | `an_interruption_leaves_one_format_or_the_other`; `save_as_never_leaves_a_partial_file`; revisión independiente 2 | Pasa. El corte de luz real es a mano |
| Se cumplen los ocho límites de los documentos | `--medir-documentos`, exigidos en la CI | Pasa |
| Se cumplen los cuatro límites de los campos | `--medir-campos`, exigidos en la CI | Pasa |
| Las 854 pruebas y las 597 comprobaciones de M1.2.7 se conservan y el presupuesto real cuadra al centavo | Suite completa; `presupuesto_real_cuadra_al_centavo` | Pasa |

Los 44 casos críticos de la sección 8 del plan, con sus subescenarios, tienen su prueba, y cada una lleva la clave de su caso.
El CA‑06a, sin programa para abrir un documento, es el paso u305.

## 3. Detalles que decidí

Todos son [P] y están en la bitácora, D-178, D-180 a D-187 y D-190. Los que más se notan:

- **Los documentos no esperan a «Aceptar» de la ficha.** Entran al momento y Ctrl+Z los deshace.
- **La columna «Documentos adjuntos» empieza oculta** y deja en blanco al que no tiene ninguno.
- **«Guardar una copia…» nunca reemplaza una obra ni una biblioteca,** abierta o no.
- **En la lista de documentos** las flechas eligen, Intro abre y Supr pregunta antes de quitar.
- **Un PDF con algo antes de su inicio** entra si su marca está en los primeros 1 024 bytes, como lo admiten los programas que
  los abren, y nunca si empieza como un programa de Windows.

Otras dos no las decía el plan y Antonio las confirmó el 29/12/2026: «Sí, déjalas» (D-193). También son [P]:

- **Si el otro archivo trae dos campos con el mismo nombre,** al copiar se pregunta a cuál va cada uno.
- **«Ajuste (USD)» junto a costos en MXN** entra en USD, como dice su encabezado, y la vista previa lo muestra.

## 4. Verificación

Todo es de la corrida [52431284169](https://github.com/JAAM08/NEODAPUS/actions/runs/52431284169), sobre `29d49d2`, con sus 7 trabajos bien y todos los límites
exigidos. **La medición de Linux se corrió dos veces.** En la primera, tres tiempos rebasaron su límite: guardar un cambio de
texto y la pausa de la ventana, 0.66 s cada uno, y cancelar un «Guardar como» con 300 MB, 8.9 s. En esa computadora de GitHub
lo que usa el disco fue de dos a tres veces más lento, también lo que no había cambiado. Se repitió solo esa medición, con el
mismo commit, y cumplió. La tabla trae la segunda. En un disco así de lento, cancelar puede tardar más de un segundo.

| Prueba | Linux | Windows |
|---|---|---|
| Suite automática | **1 011 pasan, 0 fallan** | **1 011 pasan, 0 fallan** |
| Prueba de uso, con ratón y teclado | **679 de 679** | **679 de 679** |
| Recorrido de la interfaz | 87 de 87 | 87 de 87 |

| Lo peor medido | Linux | Windows | Límite de Antonio |
|---|---|---|---|
| Abrir una obra con 300 MB de documentos | 0.08 s | 0.35 s | 2 s |
| Agregar, abrir o guardar un documento de 25 MB | 0.26 s | 1.5 s | 10 s |
| Guardar un cambio de texto | 0.06 s | 0.02 s | 0.5 s |
| «Guardar como», copiar a una biblioteca o restaurar | 3.4 s | 5.2 s | 15 s |
| Respaldar en .zip | 7.8 s | 13.1 s | 30 s |
| La pausa más larga de la ventana, con documentos | 0.06 s | 0.06 s | 0.5 s |
| Detener una tarea | 0.36 s | 0.45 s | 1 s |
| La memoria más alta | 348 MB | 259 MB | 500 MB |
| Abrir una obra de 50 000 materiales con diez campos | 0.9 s | 2.4 s | 3 s |
| Guardarla la primera vez, con 50 000 precios que pasan al historial | 0.6 s | 1.3 s | 2 s |
| Guardarla con los 50 000 materiales cambiados de golpe | 1.4 s | 3.3 s | 6 s |
| Ordenar, filtrar, agrupar, deslizar o cambiar un valor | 0.07 s | 0.21 s | 0.5 s |

Los límites de duplicados de M1.2.7 también se cumplen: 3.1 s la búsqueda, 0.11 s la pausa y 0.17 s detener, lo peor de los
dos sistemas.

**Catorce pruebas de M1.2.7 se habían quitado por error** al construir el paso 2 (`2f74d62`), y ni las dos revisiones ni las
corridas lo notaron. Salieron al comparar los nombres de todas las pruebas de `main` con los de la rama. Regresaron sin cambios,
en `tests_sqlite.rs`, y las catorce pasan. Con eso están todas las de `main`; una cambió de nombre, porque el formato nuevo
agrega más que una tabla. De la prueba de uso no se quitó nada.

Los tiempos completos están en `MEDICION_M1.2.8.md`.

### Revisiones independientes

Otra sesión, que no construyó, revisó los pasos 1 a 4 sobre `0fcd30d` y encontró dos fallas graves, cinco medias y tres bajas.
**Las dos graves:** al restaurar sobre un guardado cortado podía volver la obra anterior, y lo pegado mientras se guardaba
podía perderse. Están corregidas desde `8d95fae`, y su segunda revisión lo confirmó: cortó el programa 120 veces y la obra
siempre quedó completa, y en 328 guardados no se perdió un cambio. La décima, menor, y los tres detalles de esa segunda
revisión también están corregidos (D-183 a D-186).

La revisión final, sobre `606a1dd`, no encontró fallas graves. Encontró dos medias al pegar dinero en un campo: no contaba la
moneda que la hoja dice fuera de la celda, y «(1,250.00 MXN)», un negativo de Excel, entraba como positivo. También tres
menores y un dato mal explicado, el tiempo de guardar con los 50 000 materiales cambiados. Todo está corregido (D-190).

La confirmación, sobre `29d49d2`, dio por corregidas las cinco, por aclarado ese dato, y no dejó ninguna falla abierta.

## 5. Riesgos y límites que quedan

- **El archivo lleva todos sus documentos.** Antes de mandar una obra a un cliente, revisa y quita los que no deban ir, usa
  «Guardar como» y manda ese archivo nuevo. Lo quitado puede quedar en el archivo anterior y en sus respaldos.
- **Una obra guardada con M1.2.8 no se abre en M1.2.7.**
- **En un disco lento, una memoria USB u OneDrive tardará más.** No se ha medido ahí.
- **La marca de archivo de internet** depende del disco y del programa. No es un antivirus.
- **Guardar con 50 000 materiales cambiados de golpe** detiene la ventana: hasta 1.5 s en Linux y 4.5 s en Windows en todas las corridas
  desde que se hizo más rápido, con tu límite de 6 s. Un guardado normal en esa misma obra tarda 0.2 s.
- **«Fecha» y «Fecha del precio»** se siguen leyendo día/mes/año, sin preguntar, como en OPUS (21F).

Queda fuera, como dice el plan: importar y exportar archivos de Excel completos (M1.9), Liga Office, buscar por campos o
documentos con F5 y los campos de la hoja del presupuesto, que no cambian.

## 6. Prueba manual

Con el `.exe` de la última corrida de `main` y **una copia** de una obra tuya, porque cambia de formato.

| # | Qué hacer | Qué debe pasar |
|---|---|---|
| 1 | Adjunta a un material una ficha en PDF, un DWG y una foto de tu iPhone | Entran los tres |
| 2 | Muestra la columna «Documentos adjuntos», da doble clic y abre cada uno | Abre cada uno con su programa. Si no hay con qué, lo dice y ofrece guardar una copia |
| 3 | Guarda una copia del PDF en tu escritorio | Abre igual que el original |
| 4 | Adjunta un Excel viejo (.xls) | Lo rechaza y dice qué hacer |
| 5 | Quita la foto, presiona Ctrl+Z, guarda, cierra y abre | La foto sigue ahí |
| 6 | Adjunta la cotización de un proveedor en su cotización | El botón dice cuántos documentos tiene |
| 7 | Crea «Calibre» y un calculado «Costo por kilo» en Materiales. Captura varios y revisa uno sin peso | El que no tiene peso dice qué le falta, sin inventar un número |
| 8 | Crea «Merma» en porcentaje y «Flete» en USD. Copia la lista a Excel, cambia dos valores y pégala. Prueba una fecha 01/02/2026 en un campo | Excel dice 12.5% y no 1250%. La fecha te la pregunta |
| 9 | Envía ese material a tu biblioteca marcando «Traer sus documentos», y tráelo a otra obra sin marcarla | A la biblioteca llegan los documentos; a la otra obra, no |
| 10 | Respalda en .zip la obra y la biblioteca, y restáuralas en otra carpeta | Abren con sus documentos y campos |
