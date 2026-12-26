# Entrega M1.2.5 · Historial de precios, proveedores y cotizaciones

> **Estado: APROBADA Y CERRADA por Antonio el 25/12/2026, hora de México** (bitácora D-149). Código aprobado: `1dc018e`,
> probado completo en Linux y en Windows (corrida 51875206932, 5 de 5). El cierre está en `CIERRE_M1.2.5.md`. **Quedan
> pendientes sus diez pasos a mano en Windows;** lo que salga se corrige. Diseño:
> `DISEÑO_M1.2.md`, revisión 2.19, §10. Plan aprobado el 25/12/2026 (bitácora D-137). Decisiones: D-137 a D-149.
> Auditoría final, con las correcciones posteriores a `bfc5318`: `AUDITORIA_M1.2.5.md`.
>
> Las páginas son las impresas del manual de OPUS. [D] lo dice el manual, [R] se deduce de él y [P] es
> regla propia de NEODAPUS.

## 1. Resultado

- **Proveedores:** nombre, RFC, ciudad y contacto. Se agregan también desde la ficha de un recurso. Uno en uso se desactiva.
- **Cotizaciones:** proveedor, fecha, vigencia, folio, moneda e IVA. Cada renglón guarda el precio como lo dio el
  proveedor y dice en cuánto queda, sin IVA y por la unidad del recurso.
- **Comparativo:** el mismo recurso con cada proveedor, y cuál es el más bajo.
- **Aplicar:** pasa los precios elegidos al catálogo, con una vista previa. Un solo Ctrl+Z los regresa.
- **Historial:** cada precio dice de qué cotización salió y con qué tipo de cambio, fórmulas e índices se calculó. Su
  nota se puede cambiar.
- **Listas:** se filtran y agrupan por proveedor, y se ven los precios de más de los días que se pidan.

![Renglones de una cotización](capturas/89_renglones_de_una_cotizacion.png)
![Comparativo con aviso](capturas/97_comparativo_con_aviso.png)
![Vista previa al aplicar](capturas/90_aplicar_precios_vista_previa.png)

El formato de los archivos no cambia: obra 8 y biblioteca 3. La versión que se anota en ellos pasa a `0.1.0-m1.2.5`.

## 2. Criterios de aceptación, prueba y resultado

Salvo que diga otra cosa, las pruebas son de `crates/neodapus-store/tests`; las `u` son pasos de la prueba de uso, con
ratón y teclado.

| Criterio | Prueba | Resultado |
|---|---|---|
| Tres proveedores y diez recursos con unidades distintas, sin IVA, al 16 % y al 8 %: neto, comparable y mínimos al centavo | `three_suppliers_and_ten_resources_to_the_cent` | Pasa |
| Un renglón con IVA y sin tasa queda incompleto: no se compara ni se aplica, y el programa no pone una tasa | `a_line_without_its_rate_is_never_used`; u194 | Pasa |
| Aplicar deja un registro con los parámetros de ese momento y la nota | `applying_leaves_a_record_that_explains_the_price`; u212 | Pasa |
| Deshacer antes de guardar quita el registro; después de guardar agrega uno `deshacer` | `applying_leaves_a_record_that_explains_the_price` y `redo_after_saving_still_says_where_the_price_came_from` | Pasa |
| Una cotización aplicada no se elimina, se anula | `an_applied_line_and_its_quote_do_not_change` y `a_voided_quote_stays_as_it_was_and_keeps_its_prices`; u201 y u205 | Pasa |
| Una sin renglones aplicados se elimina con sus renglones y adjuntos, completa | `an_unapplied_quote_is_removed_with_its_files_and_returns_whole`; `a_save_that_fails_halfway_leaves_quotes_and_prices_as_they_were` (`src/tests_quotes.rs`) | Pasa |
| Un proveedor con cotizaciones o adjuntos se desactiva, no se elimina | `a_supplier_in_use_is_deactivated_and_a_free_one_removed`; u206 | Pasa |
| Si la cotización más nueva de un proveedor no cuenta, la anterior se ve con aviso y no se elige sola (Q-07) | `an_older_quote_never_wins_alone_if_the_newer_one_does_not_count` | Pasa |
| Dos del mismo proveedor y la misma fecha se marcan y ninguna se elige sola; a mano sí (Q-08) | `two_quotes_of_the_same_day_are_both_marked_and_none_is_chosen`; u216 | Pasa |
| Si lo que eligió el botón se vuelve dudoso, al apretarlo otra vez lo suelta y lo cuenta; lo elegido a mano se queda (Q-22) | `choosing_the_lowest_again_releases_only_what_the_button_chose`; u216 | Pasa |
| Aplicar un precio con otra cotización que mirar avisa y hay que aceptarlo, desde cualquier ventana (Q-22) | `applying_a_doubtful_offer_says_it_and_must_be_accepted`; u217 | Pasa |
| Un proveedor inactivo se ve pero no cuenta solo; se incluye a mano con advertencia y confirmación, y su historial no cambia (Q-29) | `proveedor_inactivo.rs`, doce pruebas; u217c, u217d y u217e | Pasa |
| Si el recurso ya tiene costo en la otra moneda, se pregunta; si se quita, queda vacío | `the_other_part_of_the_cost_is_asked_and_removed_empty`; u199 y u200 | Pasa |
| Lo aplicado y la unidad de un recurso cotizado no cambian | `an_applied_line_and_its_quote_do_not_change` y `the_unit_of_a_quoted_resource_does_not_change`; u201 | Pasa |
| El precio llega al recurso del renglón, aunque haya otro con la misma descripción | `the_price_reaches_the_resource_of_the_line` | Pasa |
| Si algo cambió con la vista previa abierta, no se aplica nada | `a_preview_that_is_no_longer_true_applies_nothing` y `whatever_the_preview_showed_must_still_be_true_when_accepting` | Pasa |
| Deshacer, rehacer, guardar y abrir en cualquier orden nunca se atora ni cambia lo que un precio quiere decir | `undoing_everything_after_saving_never_gets_stuck`; `significado.rs` y `significado_al_azar.rs` | Pasa |
| Sin guardar, cada Ctrl+Z deja la obra exactamente como estaba y Ctrl+Y la regresa igual | `regresa_exacto.rs` | Pasa |
| Lo que no puede regresar se dice en la barra de estado | u220 | Pasa |
| Dos cálculos hechos aparte dan lo mismo | `thousands_of_random_lines_match_the_second_calculation`, 30 000 renglones | Pasa |
| De cada registro se llega a su costo final con sus propios datos; solo cambia la nota (A-02) | `every_record_keeps_what_is_needed_to_reach_its_cost` y `only_the_note_of_a_record_changes_and_it_is_kept`; u211 y u212 | Pasa |
| Dos precios que difieren en más decimales se ven distintos (F-09) | u211 y u212 | Pasa |
| Con la lista de proveedores vacía, la ficha dice cómo agregar el primero (H-16) | u207 | Pasa |
| Filtrar y agrupar por proveedor y por días del precio da lo mismo que una consulta aparte | `supplier_and_old_prices_match_a_separate_query`, 600 consultas al azar; u214 y u215 | Pasa |
| Pegar no cambia el proveedor | `pasting_with_the_supplier_column_in_sight_never_changes_it` | Pasa |
| Dos sesiones no pierden lo que capturó la otra | `two_sessions_with_quotes_do_not_lose_each_others_work` (`src/tests_quotes.rs`) | Pasa |
| A 1366 × 768 las ventanas enseñan todos sus botones | u218 | Pasa |
| Con 10 000 renglones la captura y el comparativo responden | u219 | Pasa |

## 3. Contra el manual

| Función | Qué dice el manual | Qué hace NEODAPUS |
|---|---|---|
| Proveedor de un material, pág. 72, y del equipo, pág. 78 | Son campos de la ficha | Igual [D], elegido de un catálogo [P] |
| Agrupar una lista por una columna, págs. 66 y 67 | Con cualquier columna | Igual [D]. Que proveedor sea una de ellas es [P] |
| Cotizaciones y comparativo | El manual de OPUS 16 no los trae en este módulo. El folleto de OPUS 27 los presenta en Compras (pág. 26) | Son [P], con las reglas RN‑34 a RN‑43 |
| Historial de precios | No lo describe | Es [P] (RN‑18) |

## 4. Diferencias con el diseño

- **RN‑41 cambió con la aprobación del plan:** la otra parte del costo, si se quita, queda vacía y no en cero.
- **El proveedor es columna solo donde existe:** Todos, Materiales, Equipo y Trabajos. Empieza oculta.
- **«Precio reciente» no propone un número de días.** Lo escribe quien consulta.
- **Columnas y M1.2.4:** si se acomodan columnas en M1.2.5 y la obra se abre después con M1.2.4, esa versión avisa que
  el acomodo está dañado y usa el inicial. No toca datos ni precios (Q-23); alternativas en la auditoría.

## 5. Verificación

| Grupo | Resultado en el equipo de desarrollo, Linux |
|---|---|
| Formato y Clippy con `-D warnings` | Sin avisos |
| Suite automática (`cargo test --workspace --locked`) | **666 pasan, 0 fallan** y 3 que solo corren si se piden |
| Recorrido de la interfaz (`--screenshot`) | **87 de 87** |
| Prueba de uso (`--prueba-de-uso`) | **450 de 450** |
| Mini Súper | Cuadra al centavo |
| Obras al azar que revisan que ningún precio cambie de unidad ni de moneda | 3 000 más 1 000, sin fallas; otras 1 000 regresan exactamente igual con Ctrl+Z y Ctrl+Y sin guardar, y 1 000 guardando a ratos |
| Errores puestos a propósito | 27 y 12 durante la construcción, todos detectados. De los 32 que puso la revisión aparte más 13 nuevos se detectan 43; los otros dos no cambian ningún resultado |

La corrida completa en Linux y Windows se hace en GitHub sobre el commit que se sube. La primera mitad, `e229db1`, pasó
5 de 5 trabajos: 621 pruebas en cada sistema, prueba de uso 419 de 419 y recorrido 87 de 87, también con el `.exe`
([corrida 51753757655](https://github.com/JAAM08/NEODAPUS/actions/runs/51753757655)). Las del código aprobado están en
`CIERRE_M1.2.5.md`, §2.

### Revisión aparte

Otra sesión, que no construyó, revisó la primera mitad y encontró 18 puntos, 4 de ellos críticos: al deshacer después
de guardar, un precio podía quedar escrito en otra unidad o en otra moneda. Al revisar la corrección encontró dos más,
Q-19 y Q-20. En la segunda mitad encontró tres: Q-21, Q-22 y Q-23. Los de la primera
mitad y Q-22 están corregidos, cada uno con su prueba (D-140 y D-143 a D-146). Q-07 y Q-08 cambiaban una regla
aprobada y los decidió Antonio.

## 6. Lo que queda pendiente después del cierre

| Quién | Qué |
|---|---|
| Antonio | Los diez pasos a mano en Windows. Ninguno está hecho |
| Antonio | La prueba de M1.2.4 con Excel abierto en Windows |

Q-21 y Q-24 a Q-28 y Q-30 a Q-32 quedaron corregidas en la auditoría final, y Q-29 se construyó como la decidió Antonio.
Q-23 se queda como está (D-149). Las limitaciones vigentes están en `CIERRE_M1.2.5.md`, §6.
El tipo de cambio se queda manual, como en OPUS (D-148).

Queda fuera, como dice el plan: agregar o abrir documentos adjuntos (M1.2.8), la biblioteca y F5 (M1.2.6), actualizar
precios por porcentaje o desde Excel (M1.9), y pegar desde Excel los renglones de una cotización (sin etapa).
