# Entrega M1.2.6 · Biblioteca de recursos y F5

> **Estado: APROBADA Y CERRADA por Antonio el 26/12/2026** (bitácora D-159). Código aprobado: `a129b06`, que está en
> `main` y pasó completo en Linux y en Windows. El cierre está en `CIERRE_M1.2.6.md`. **Quedan pendientes sus once pasos
> a mano en Windows;** lo que salga se corrige. Plan: `PLAN_M1.2.6.md`, con catorce decisiones suyas del 26/12/2026.
> Diseño: `DISEÑO_M1.2.md`, revisión 2.22, §4.2, §6.4 y §6.9. Decisiones: D-150 a D-159.
>
> Las páginas son las impresas del manual de OPUS, Módulo 1. [D] lo dice el manual, [R] es un requisito técnico y [P] es
> regla propia de NEODAPUS.

## 1. Resultado

- **Bibliotecas:** se crean, se registran varias y se elige la activa. Se editan con los mismos catálogos y el mismo
  Ctrl+Z que una obra. Si se registra una copia, se muestran los dos archivos y decides cuál vale.
- **F5 en los catálogos:** busca en la biblioteca, en otras obras y en la obra abierta, y dice de dónde es cada resultado.
  Lo mismo hace el botón «Catálogo» de la caja de alta.
- **Copiar a la obra:** la vista previa dice qué pasa con cada recurso. Una clave que ya existe no se repite: se conserva
  o se actualiza solo su precio.
- **Actualizar desde la biblioteca:** enseña los datos distintos, uno al lado del otro, y cambia solo lo que marcas.
- **Enviar a la biblioteca:** igual, en el otro sentido. La obra no cambia.

![F5 en varias fuentes](capturas/prueba-de-uso/u233_buscar_en_varias_fuentes.png)
![Vista previa de la copia](capturas/prueba-de-uso/u235_vista_previa_de_la_copia.png)
![Comparar con la biblioteca](capturas/prueba-de-uso/u254_comparar_con_la_biblioteca.png)

El formato de los archivos no cambia: obra 8 y biblioteca 3, sin migración. La versión que se anota en ellos pasa a
`0.1.0-m1.2.6`. El tipo de cambio sigue siendo manual y nada usa internet.

## 2. Criterios de aceptación, prueba y resultado

Las pruebas son de `crates/neodapus-store/tests`; las `u` son pasos de la prueba de uso, con ratón y teclado.

| Criterio | Prueba | Resultado |
|---|---|---|
| Con 50 000 recursos, una búsqueda responde en menos de 200 ms | `fifty_thousand_are_searched_at_once` | Pasa |
| Copiar 200 recursos deja 200 ligas y no cambia la biblioteca | `two_hundred_copies_leave_two_hundred_links` | Pasa |
| Copiar, comparar y revisar un envío de 50 000 no detiene la ventana | `fifty_thousand_are_copied_at_once` y `fifty_thousand_are_compared_at_once` | Pasa |
| Cambiar o borrar la biblioteca no cambia la obra, que abre y calcula igual | `two_hundred_copies_leave_two_hundred_links` | Pasa |
| «Comparar» detecta exactamente lo que cambió y solo se aplica lo marcado | `random_updates_match_the_second_calculation`; `only_what_is_chosen_changes`; u254 y u255 | Pasa |
| F5 y Ctrl+F cumplen sus reglas con teclas reales | u231 y u232 | Pasa |
| Un recurso inactivo no se transfiere | `inactive_and_merged_resources_do_not_travel` | Pasa |
| Cada dato copiado coincide con el segundo cálculo y ningún importe cambia de moneda | `random_files_match_the_second_calculation`; `costs_are_copied_in_their_currency_or_not_at_all`; `copiar_al_azar.rs` | Pasa |
| Una clave que ya existe nunca se repite; se conserva o se actualiza su precio (decisión 4) | `an_existing_code_is_never_repeated`; u237 y u238 | Pasa |
| El proveedor no se asigna por nombre (decisión 5) | `a_supplier_with_the_same_name_is_never_guessed` | Pasa |
| Un importe fijo entre monedas se acepta antes, fórmula por fórmula (decisión 6) | `a_fixed_amount_in_another_currency_needs_consent`; `each_fixed_formula_is_accepted_apart`; u244, u251 y u268 | Pasa |
| Una obra sin moneda se busca y no se copia (decisión 7) | `a_project_without_currency_is_found_but_not_copied`; u245 y u246 | Pasa |
| Precio en cero, más viejo o sin fecha: solo se avisa (decisión 8) | `zero_and_older_prices_are_only_mentioned`; `a_price_without_date_is_not_shown_as_todays` | Pasa |
| Dos archivos con la misma identidad se muestran y ninguno se registra solo (decisión 9) | `a_copied_file_is_shown_beside_the_registered_one`; u225 a u227 | Pasa |
| Botón «Catálogo» en la caja de alta (decisión 11) | u241 a u243 | Pasa |
| La parte del costo que el otro archivo no trae se pregunta cada vez (decisión 12) | `a_part_the_other_file_lacks_is_asked_for`; `a_written_zero_is_not_a_missing_part`; u252, u256, u261 y u267 | Pasa |
| Con otra unidad el precio no pasa, ni solo ni por lotes, y no se puede forzar (decisión 13) | `precio_y_unidad.rs`; u266 | Pasa |
| Filtrar por costo US$60 y $200 MXN compara números y se aclara (decisión 14) | `a_cost_filter_compares_numbers_without_converting`; u245 | Pasa |
| Un precio vacío en el otro archivo no quita el que hay | `without_a_price_there_the_one_here_stays` | Pasa |
| El mismo número en otra moneda es una diferencia | `the_same_number_in_another_currency_is_a_difference` | Pasa |
| Cancelar no cambia nada | u253 y u257 | Pasa |
| Si algo falla, entra todo o nada | `a_copy_enters_whole_or_not_at_all`; `a_choice_that_does_not_hold_is_refused_whole` | Pasa |
| Archivo dañado, ocupado, borrado o de una versión más nueva: se dice y no se toca | `a_bad_source_says_why`; `a_newer_library_is_rejected_untouched`; `a_library_that_cannot_be_written_stays_the_same`; u262 | Pasa |
| Dos sesiones sobre la misma biblioteca no se pisan | `two_sessions_never_overwrite_each_other`; `a_library_that_changed_is_not_written`; u239 y u258 | Pasa |
| Si otra biblioteca ocupa el archivo registrado, no se usa | `another_library_in_its_place_is_noticed`; `writing_checks_that_it_is_the_same_library`; u249 y u250 | Pasa |
| Deshacer regresa todo como estaba | `undoing_before_saving_leaves_no_trace`; `copiar_al_azar.rs` | Pasa |
| Se ve completo a 1366 × 768 y a 960 × 600 | u229, u248, u254, u265, u267 y u269 | Pasa |
| El presupuesto real de aceptación sigue cuadrando al centavo | `presupuesto_real_cuadra_al_centavo` | Pasa |

## 3. Contra el manual

| Función | Qué dice el manual | Qué hace NEODAPUS |
|---|---|---|
| F5 desde un catálogo, págs. 60, 61 y 64 | Busca en el catálogo desde donde se llama y transfiere lo elegido | Igual [D] |
| Botón «Catálogo» en la caja de alta, pág. 61 | Abre la misma búsqueda | Igual [D] |
| Alta por clave, pág. 55 | Primero la obra, luego el catálogo de referencia, luego la captura | Igual [D] |
| Buscar en otras obras, pág. 65 | Enseña las obras abiertas al menos una vez | Igual [D] |
| Biblioteca, págs. 146 y 147 | Una obra designada como catálogo de referencia, que se consulta y se puede cambiar por otra | Lo mismo [D], en un archivo propio de biblioteca [P] |
| Recursos nuevos, págs. 55 y 147 | La casilla «Agregar insumos nuevos al catálogo de referencia» | La misma opción [D]. Viene apagada y pregunta antes de agregar [P] |
| Comparar con la biblioteca y actualizar | No lo documenta | [P], DP‑1 y D‑153 |
| Unidad distinta, parte del costo que falta, importe fijo entre monedas | No lo documenta | [P], decisiones 6, 12 y 13 |

## 4. Diferencias con el diseño

- **La identidad de la biblioteca se comprueba en cada lectura y antes de escribir.** El diseño solo pedía registrarla.
- **Un precio vacío en el otro archivo nunca quita el que hay** (D‑155). El plan solo lo decía para el costo obligatorio.
- **La unidad de un recurso con precio de otra unidad solo se cambia a mano.** «Marcar todo» no la toca, y junto a
  ella se dice en qué unidad quedaría leído el precio (D‑158). Después se compara otra vez para tomar el precio.

## 5. Verificación

| Grupo | Resultado en el equipo de desarrollo, Linux |
|---|---|
| Formato y Clippy con `-D warnings` | Sin avisos |
| Suite automática | **773 pasan, 0 fallan** y las que solo corren si se piden |
| Prueba de uso (`--prueba-de-uso`) | **545 de 545**; el recorrido de la interfaz, 87 de 87 |
| Mini Súper | Cuadra al centavo |
| Errores puestos a propósito | Más de 120 en la construcción. Los que pasaban sin notarse ya tienen prueba; queda uno que no cambia ningún resultado |

Con las correcciones de las dos revisiones, `7cfebbf` pasó 5 de 5 trabajos en GitHub, en Linux y en Windows, también con
el `.exe` ([corrida 51987115578](https://github.com/JAAM08/NEODAPUS/actions/runs/51987115578)). Las del código
aprobado, `a129b06`, están en `CIERRE_M1.2.6.md`, §2. No se quitó ninguna prueba anterior.

### Revisión aparte

Otra sesión, que no construyó, revisó la entrega en cuatro vueltas, con sus propias pruebas y errores puestos a propósito.
En la primera, sobre `aa0c9ed`, encontró nueve puntos y un caso por decidir; en la segunda, sobre `9c9dfc6`, siete; en
la tercera, sobre `7cfebbf`, dos. Todos están corregidos, cada uno con su prueba (D‑151, D‑152 y D‑154 a D‑158). Los
más serios eran perder un importe en dólares sin aviso, copiar otro recurso si se sustituía el archivo de la biblioteca,
borrar un precio completo al comparar y dejar un precio leído en otra unidad. La cuarta, sobre `a129b06`, la
aprobó sin fallas abiertas.

## 6. Riesgos y lo que queda pendiente después del cierre

| Quién | Qué |
|---|---|
| Antonio | Los once pasos a mano de la sección 7, en Windows. Ninguno está hecho |
| Antonio | Los pendientes de M1.2.4 (Excel abierto) y M1.2.5 (diez pasos), en Windows |

- **OneDrive o carpetas de red:** dentro de un mismo archivo la segunda sesión se rechaza. Si OneDrive crea dos copias,
  el programa no puede juntarlas. No se ha probado en una carpeta de esas.
- **Enviar a la biblioteca no tiene Ctrl+Z desde la obra.** Se corrige editando la biblioteca.
- **«m2», «m²» y «m 2» cuentan como unidades distintas,** así que el precio no pasa entre ellas.
- **Dos recursos distintos con la misma clave:** la comparación enseña los dos; decidir si son el mismo es tuyo.
- Las matrices y los compuestos se copian sin su composición, que llega en M1.3. La vista previa lo dice.

Queda fuera, como dice el plan: insertar en la hoja y en matrices (M1.3), duplicados y homologación (M1.2.7), adjuntos y
campos adicionales (M1.2.8), y actualizar precios por porcentaje o desde Excel (M1.9).

## 7. Prueba manual

Con el `.exe` de la rama y copias de dos obras.

| # | Qué hacer | Qué debe pasar |
|---|---|---|
| 1 | Insumos › Biblioteca › Crear biblioteca, en la carpeta donde la vas a tener | Aparece como activa, con 0 recursos |
| 2 | En la primera obra, selecciona cinco materiales y usa Enviar a ella | Dice cuántos entran y a cuál biblioteca. La obra no cambia |
| 3 | Abre la segunda obra, entra a Materiales y presiona F5 | Se ven los cinco, con su fuente |
| 4 | Márcalos y cópialos | Llegan con su precio. Un Ctrl+Z los quita y Ctrl+Y los regresa |
| 5 | Busca otra vez uno que ya copiaste | No se repite: ofrece conservarlo o actualizar solo su precio |
| 6 | Abre la biblioteca para editar, cambia un precio y guarda. En la obra usa Actualizar desde ella | Sale solo ese recurso. Marca el precio y cambia nada más eso |
| 7 | En la biblioteca cambia la unidad de otro y su precio, y vuelve a actualizar con «Marcar todo» | El precio no se puede marcar y se dicen las dos unidades. La unidad queda sin marcar, y dice en qué quedaría el precio |
| 8 | En la obra ponle a uno pesos y dólares, y en la biblioteca déjalo solo en pesos. Actualiza su precio | Pregunta si los dólares se conservan o quedan en cero |
| 9 | Insert en Materiales, escribe algo y presiona «Catálogo». Cancela la búsqueda | La caja sigue abierta con lo que escribiste |
| 10 | Copia el archivo de la biblioteca en el Explorador y regístralo | Enseña los dos archivos y no cambia nada hasta que elijas |
| 11 | Con la comparación abierta, presiona Esc | Nada cambia |
