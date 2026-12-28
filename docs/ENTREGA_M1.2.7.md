# Entrega M1.2.7 · Duplicados y homologación

> **Estado: APROBADA Y CERRADA por Antonio el 27/12/2026** (bitácora D-172). Commit aprobado: `2d63194`, que está en `main` y
> pasó completo en Linux y en Windows. El cierre está en `CIERRE_M1.2.7.md`. **Quedan pendientes sus diez pasos a mano en
> Windows** (sección 7), y ninguno está hecho; lo que salga se corrige.
> Plan: `PLAN_M1.2.7.md`. Diseño: `DISEÑO_M1.2.md`, revisión 2.24, §6.7 y §6.8. Decisiones: D-160 a D-172.
>
> Las páginas son las impresas del manual de OPUS, Módulo 1. [D] lo dice el manual, [R] se deduce de él y [P] es
> regla propia de NEODAPUS.

## 1. Resultado

- **Homologar claves:** marcas los recursos que son el mismo, eliges cuál se conserva y termina. Los demás dejan de salir
  en las listas y conservan su precio, su historial y sus cotizaciones.
- **Vista previa:** cada renglón avisa lo suyo: un costo que quedaría en cero, una medida distinta o una fecha sin
  comprobar. El elegido se compara completo, con sus dos monedas, su costo final y su fecha.
- **Revertir homologación:** se puede aunque hayas guardado y cerrado. Antes enseña quiénes regresan.
- **Duplicados posibles:** junta los que parecen repetidos, dice por qué y resalta en qué son distintos. No une nada solo.
- **Reemplazar al eliminar:** si uno está en uso, se cambia por otro. Hasta M1.3 nada está en uso.
- **Matrices donde se usa:** el panel con sus columnas y para subir o bajar entre matrices. Hasta M1.3 dice que no hay
  usos registrados y lista lo que sí hay.
- **Depurar catálogo:** quita lo que no se usa y no tiene nada relacionado. Siempre abre sin nada marcado.

![Cada renglón avisa lo suyo](capturas/prueba-de-uso/u293_avisos_en_cada_renglon.png)
![Duplicados posibles](capturas/prueba-de-uso/u273_duplicados_posibles.png)
![Depurar](capturas/prueba-de-uso/u289_depurar_empieza_vacio.png)

El formato de los archivos no cambia: obra 8 y biblioteca 3, sin migración. La versión que se anota en ellos pasa a
`0.1.0-m1.2.7`.

## 2. Criterios de aceptación, prueba y resultado

Son los de `PLAN_M1.2.7.md`, §10. Las `u` son pasos de la prueba de uso, con ratón y teclado.

| Criterio | Prueba | Resultado |
|---|---|---|
| Con 500 recursos y 40 repetidos sembrados, encuentra los 40, sin juntar naturalezas ni unidades | `forty_seeded_among_five_hundred`; `each_criterion_and_its_unit` | Pasa |
| Homologar mueve los usos inventados y conserva todo en los sustituidos | `uses_move_with_the_merge_and_come_back`; `everything_of_the_replaced_one_stays_with_it` | Pasa |
| Revertir después de guardar y abrir deja la obra igual, salvo el registro | `any_order_leaves_what_a_separate_calculation_says`; `what_is_saved_is_kept_when_undoing`; u282 | Pasa |
| Después de revertir, eliminar a cualquiera de los dos lo desactiva | `nothing_related_to_a_merge_is_ever_deleted` | Pasa |
| Depurar no elimina nada con usos ni con información relacionada, que va aparte, con su motivo y sin marcar | `each_one_goes_to_its_list_and_nothing_is_marked`; `random_projects_agree_with_removing_one_by_one`; u289 a u291 | Pasa |
| Depurar se deshace antes y después de guardar | `undoing_returns_the_same_resource`; u291 | Pasa |
| Depurar empieza vacía, no se ejecuta sin selección y no elimina lo que no se marcó | `each_one_goes_to_its_list_and_nothing_is_marked`; `a_change_meanwhile_is_not_deleted`; u289 y u290 | Pasa |
| La vista previa enseña el costo final y el efecto en el costo directo, con usos inventados | `replacing_moves_everything_to_the_other_one`; u284 | Pasa |
| «Dónde se usa» enseña los usos inventados con todas sus columnas, y el mensaje cuando no hay | `each_use_says_where_it_is`; u286 a u288 | Pasa |
| Deshacer una reversión ya guardada crea una homologación nueva | `what_is_saved_is_kept_when_undoing` | Pasa |
| Un inactivo no puede ser el que se queda | `an_inactive_one_is_replaced_but_does_not_stay_and_returns_inactive` | Pasa |
| Los nueve casos de la decisión 1 dan lo aprobado; solo aislamiento y pared descartan | `the_nine_approved_cases`; `another_insulation_only_discards_what_looks_alike`; `what_is_different_is_pointed_out` | Pasa |
| El parecido va de 70 a 100 %, abre siempre en 80 % y no se guarda | `the_percent_is_exact`; `the_percent_changes_what_is_found`; u274 | Pasa |
| Al que le falta una parte del precio se le pide su propia aceptación; el que no se acepta queda fuera y los demás sí | `what_is_lost_is_accepted_one_by_one`; `a_missing_part_is_accepted_one_by_one_and_no_price_changes`; u280 y u295 | Pasa |
| Cada renglón resalta la medida, el color o la marca distinta, y avisa del costo en cero y de la fecha sin comprobar | `each_row_says_what_to_look_at`; `the_proposal_tells_of_a_later_price_left_out`; u293 y u294 | Pasa |
| Un sustituido solo se ve con su filtro, con su destino y su historial | `a_replaced_one_is_seen_only_with_its_filter`; u270 y u271 | Pasa |
| Homologar en la biblioteca no cambia una obra ya copiada | `a_library_merges_too` | Pasa |
| Ningún camino deja una cadena, tampoco un archivo cambiado con otro programa | `there_are_no_chains_by_any_path`; `a_file_with_a_chain_or_mixed_units_is_not_opened`; `returning_a_merge_by_hand_never_makes_a_chain`; `undoing_a_revert_never_mixes_units` | Pasa |
| Ningún precio, moneda, fecha, unidad ni costo final cambia, según el segundo cálculo | `any_order_leaves_what_a_separate_calculation_says`; `planted_errors_are_found`; `planted_errors_are_found_when_reverting_and_cancelling` | Pasa |
| Se reconoce el aislamiento completo en sus escrituras autorizadas, y con varios solo descarta si no comparten ninguno | `each_authorized_writing_is_its_insulation`; `what_is_not_in_the_list_is_only_pointed_out`; `several_insulations` | Pasa |
| THWN 2 y XHHW 2 se resaltan y nunca descartan; 2/0 es un calibre completo | `a_separate_two_is_ambiguous_and_two_aught_is_a_gauge` | Pasa |
| Una fecha que no se puede comprobar no cuenta como reciente, tampoco si llegó de otro archivo | `an_imported_date_never_counts_as_recent`; `an_edited_note_still_says_where_the_price_came_from`; `dates_from_an_old_project_say_only_what_can_be_known`; `the_day_of_the_update_is_compared_with_a_margin` | Pasa |
| Un precio sin procedencia enseña su fecha y no se presenta como comprobado | `a_price_without_a_trace_shows_its_date_and_claims_nothing` | Pasa |
| La clave de un sustituido lleva a uno solo o se declara ambigua, y al revertir deja de llevar | `a_code_leads_to_one_or_to_none` | Pasa |
| Pegar la clave de un sustituido se rechaza y dice cuál es el vigente, salvo que también sea la suya | `the_code_of_a_replaced_one_is_refused_and_says_who_stays`; `a_repeated_code_enters_the_one_that_stays`; u272 | Pasa |
| Cancelar la búsqueda no deja grupos parciales ni cambios, con 50 000 recursos | `cancelled_leaves_nothing`; `--medir-duplicados`; u296 | Pasa |
| La búsqueda cumple en la CI de Linux y Windows los límites de Antonio: 10, 0.3 y 0.5 segundos | `--medir-duplicados`; `MEDICION_M1.2.7.md` | Pasa |
| El presupuesto real de aceptación sigue cuadrando al centavo y no se quitó ninguna prueba anterior | `presupuesto_real_cuadra_al_centavo` | Pasa |

## 3. Contra el manual

| Función | Qué dice el manual | Qué hace NEODAPUS |
|---|---|---|
| Homologar claves, págs. 117 y 118 | Recursos de todos los catálogos, filtro por columna, casillas, Siguiente, elegir el que se conserva y Terminar | Igual [D] |
| Revisar unidad, costo y fecha, pág. 118 | Lo recomienda; otra unidad puede dar un cálculo erróneo | Los enseña antes de terminar [D]. Con otra unidad o naturaleza no deja [P] |
| Qué pasa con los sustituidos, y revertir | No lo dice | Se conservan completos, con su filtro, y se puede revertir [P] |
| Buscar los repetidos | No lo documenta: se buscan a mano | Duplicados posibles [P] |
| Depurar catálogos, págs. 40 y 117 | Elimina lo que no está en ninguna matriz usada | Elimina solo lo que marcas y no tiene información relacionada; lo demás solo se desactiva [P] |
| Matrices donde se usa, pág. 120 | Columnas C, Clave, Tipo, Descripción, Unidad, Cantidad, Rendimiento y Total; subir, bajar y cerrar | Lo mismo [D], con el lugar y si es de la obra o de una versión [P] |

## 4. Diferencias con el diseño y detalles que decidí

Todos son [P].

- **Los usos que se mueven salen del registro de la homologación.** El diseño (§9.4) tenía para eso una función aparte
  (`move_uses`). Así no hay dos cuentas que puedan decir cosas distintas.
- **Lo que se acepta perder se olvida si cambias al que se conserva,** porque ya se pierde otra cosa.
- **Desde «Duplicados posibles» ninguno empieza marcado.** Desde la lista empiezan marcados los que seleccionaste.
- **«Marcar todos», con un filtro puesto, marca solo los que se ven,** y el botón dice cuántos son.
  Es lo más seguro: no marca algo que no estás viendo.
- **Depurar cuenta aparte los ya inactivos.** No los ofrece: ya están como los dejaría.
- **«Lo sustituye» es una columna que aparece sola** con el filtro «Homologados».
- **Deshacer una reversión no siempre homologa otra vez.** Pasa si revertiste, le cambiaste la unidad a uno y guardaste una
  cotización en la unidad nueva. Esa cotización fija la unidad, así que los dos ya no se pueden homologar. Ctrl+Z los deja
  separados, lo avisa y sigue con los pasos anteriores. No se pierde ningún dato.

### Lo que Antonio confirmó al final

El 27/12/2026 contestó «Sí a los dos» (D‑170):

1. **Tres guiones que se ven igual que el del teclado** (U+2010, U+2011 y U+2012) se leen como ese guion en los
   aislamientos. Llegan al pegar desde Word o desde un PDF.
2. **Una obra que otro programa cambió no se abre** si sus homologaciones ya no coinciden con sus recursos. El mensaje dice
   por qué, que el archivo quedó como estaba y que se abra un respaldo.

## 5. Verificación

El código final es `ae2490fcf87ec5fa5d27ea2132cf4b4fca87212a`. Su corrida en GitHub es la
[52209621698](https://github.com/JAAM08/NEODAPUS/actions/runs/52209621698), con sus 7 trabajos bien. El commit que le sigue
solo anota estos resultados en los documentos.

| Prueba | Linux | Windows |
|---|---|---|
| Suite automática | **854 pasan, 0 fallan** | **854 pasan, 0 fallan** |
| Prueba de uso, con ratón y teclado | **597 de 597** | **597 de 597** |
| Recorrido de la interfaz | 87 de 87 | 87 de 87 |
| Búsqueda completa, límite de 10 000 ms | 2 862 ms | 3 577 ms |
| Pausa más larga mientras busca, límite de 300 ms | 108 ms | 197 ms |
| Detener con Esc, límite de 500 ms | 185 ms | 196 ms |

La corrida de `9e251df`, antes de las últimas correcciones, tuvo 852 pruebas y 597 de 597 en los dos sistemas. Las dos que se
suman son de esas correcciones.

| Además | Resultado |
|---|---|
| Formato y Clippy con `-D warnings` | Sin avisos |
| Mini Súper, en el equipo de desarrollo | Cuadra al centavo |
| Errores puestos a propósito | Más de 130 en la construcción. Los que pasaban sin notarse ya tienen prueba. Quedan dos que no cambian nada de lo que se ve: volver a enseñar el recurso conservado, que la lista ya deja elegido, y qué recursos lleva la ventana de reemplazar, que cuida otra prueba |

No se quitó ninguna prueba anterior. Dos se cambiaron, porque dejaban distintos el registro y los recursos, que
ahora es un archivo que no se abre (D‑167).

### Tiempos con 50 000 recursos

Los límites son de Antonio (D‑164): 10 segundos la búsqueda, 0.3 la pausa y 0.5 cancelar con Esc. La CI los exige en Linux
y Windows, y falla también si de algún caso no se pudo medir ninguna cancelación. Los tiempos están en
`MEDICION_M1.2.7.md`.

### Revisión aparte

Otra sesión, que no construyó, revisó los pasos 1 a 4 sobre `54d2126` con sus propias pruebas: 1 200 obras al azar, 3 949
homologaciones y 1 325 reversiones, sin que cambiara un precio, una moneda, una fecha o una unidad. No encontró fallas
graves. Las tres medias, las cinco bajas y los tres huecos de prueba están corregidos (D‑167).

La revisión final, sobre `0efee36` y los dos commits que le siguen, tampoco encontró fallas graves. La media, las cuatro
bajas y los diez avisos sin prueba están corregidos (D‑169 y D‑170). Comparó la búsqueda rápida con una cuenta suya en
80 341 catálogos al azar: los mismos grupos.

### Revisión de Antonio con ChatGPT

La hizo sobre `9e251df` y encontró dos defectos menores y una inconsistencia en este documento. Los tres están corregidos
(D‑171):

1. **El rechazo de una biblioteca** que otro programa cambió decía «la obra». Ahora dice «la biblioteca». Sigue sin abrirse
   y el archivo no se toca.
2. **«THWN/2» se leía como THWN** y descartaba a THWN-2. Ahora se resalta como aislamiento que no se reconoce y no descarta.
   Con la misma causa y el mismo cambio, también «THWN.2» y «THWN_2».
3. **[R] es «deducido»,** como en el diseño (§0.4). Aquí decía «requisito técnico».

Se agregaron dos pruebas a las 852 de `9e251df`: `a_changed_project_and_a_changed_library_are_told_apart` y
`a_two_after_a_slash_is_not_half_recognized`. No se quitó ni se cambió ninguna.

## 6. Riesgos y lo que queda pendiente después del cierre

| Quién | Qué |
|---|---|
| Antonio | Los diez pasos a mano de la sección 7, en Windows. Ninguno está hecho |
| Antonio | Los pendientes de M1.2.4 (Excel abierto), M1.2.5 (diez pasos) y M1.2.6 (once pasos), en Windows |

- **No edites con M1.2.6 una obra que ya homologaste con M1.2.7.** M1.2.6 deja cambiar, por ejemplo, la unidad del recurso
  que se conservó, y entonces M1.2.7 ya no abre la obra. No se pierde nada: se arregla regresando la unidad en M1.2.6 o
  abriendo un respaldo.
- **Un precio pegado que ya no dice de dónde vino** puede contar como reciente. Es un límite aceptado: se enseña su fecha,
  no se presenta como comprobado y tú eliges.
- **Repetidos escritos de otra forma.** «cal.» y «calibre», o decir «AWG» y no decirlo, cuentan como palabras distintas, y
  el parecido puede quedar abajo de 80 %. Se encuentran con el filtro de Homologar claves o bajando el parecido.
- **«m2» y «m²» son unidades distintas,** como en M1.2.6, así que esos dos no se homologan.
- **«THWN-2/0», con guion,** se resalta y no se reconoce: no se sabe si el 2 es del aislamiento o del calibre.
- **«THWN/2/0» y «THWN / 2», con espacios,** se siguen leyendo como THWN. El plan no dice qué hacer con ellas: en la
  primera el calibre 2/0 se reconoce completo, y en la segunda la diagonal separa dos datos. Antonio dejó la segunda para
  la siguiente etapa (D-172).
- **Miles a la vez:** con 20 000 seleccionados, cada casilla que marques en Homologar tarda entre 1 y 1.5 segundos.
- **Con la computadora muy ocupada, detener la búsqueda puede tardar más.** En la revisión, con otras pruebas corriendo al
  mismo tiempo, llegó a 1.07 segundos; con el equipo libre, 0.17. El límite de 0.5 se exige en la CI.
- **La clave de un sustituido no se puede reutilizar.** Es a propósito, para poder revertir.
- **Los usos son inventados hasta M1.3.** Con las matrices se conectan los de verdad.

Queda fuera, como dice el plan: usos reales e insertar un componente en varias matrices (M1.3), convertir unidades para
homologar, documentos y campos adicionales (M1.2.8).

## 7. Prueba manual

Con el `.exe` de la rama y una copia de una obra tuya.

| # | Qué hacer | Qué debe pasar |
|---|---|---|
| 1 | Insumos › Duplicados posibles. Baja y sube el parecido, cierra la pestaña y vuelve a abrirla | Regresa a 80 %. Dime si lo que propone y lo que resalta tienen sentido con tus materiales |
| 2 | Selecciona dos materiales repetidos y usa Homologar claves. Siguiente, elige el que se conserva y Terminar | La lista solo enseña el que se conserva |
| 3 | Intenta unir dos con distinta unidad | No deja y dice por qué |
| 4 | Une uno con pesos y dólares en otro que solo tiene pesos | Pide aceptar, en ese recurso, los dólares que se dejarían de usar |
| 5 | En la lista, elige el filtro «Homologados» y abre uno | Dice cuál lo sustituye y conserva su historial |
| 6 | Intenta homologar en otro al que se conservó | Pide revertir primero |
| 7 | Guarda, cierra, abre y revierte la homologación | Regresa como estaba |
| 8 | Pega desde Excel un renglón con la clave de un sustituido, distinta de la del vigente | Lo rechaza y dice cuál es el vigente |
| 9 | Abre Depurar, usa «Marcar todos» y cancela. En la otra lista desactiva uno. Después elimina uno que no uses y presiona Ctrl+Z | Al cancelar nada cambia. Los de la otra lista dicen su motivo. Ctrl+Z lo regresa |
| 10 | Mide la búsqueda en tu computadora: en PowerShell, `.\neodapus.exe --medir-duplicados medicion` | Tarda unos minutos y deja los tiempos en la carpeta `medicion`. Solo se anotan |
