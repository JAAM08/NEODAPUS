# Entrega M1.2.3 · Ficha, alta, edición, estados y eliminación segura

> **Estado: abierta.** Antonio aprobó la revisión funcional y documental el 24/12/2026 (05:13) y
> pidió después una corrección y ordenar los pendientes (05:47, §12). **Falta validar ese resultado
> en Windows, cuando lo autorice, y su aprobación definitiva.** Diseño: `DISEÑO_M1.2.md`, revisión 2.9,
> §10. Autorizada el 23/12/2026 con el cierre de M1.2.2 (D-073). Primera versión:
> `5080561`. Corregida el 24/12/2026 con las decisiones de Antonio sobre la auditoría (§9), con los
> pendientes P-01 a P-03 (§10), con la revisión final (§11) y con el cierre de correcciones (§12).
> Código final: `a5e5820`, probado en Linux (§5). **En Windows el último probado es `c1e5617`,
> que no tiene esta corrección.**
> Decisiones: §11.3. Pendientes con su etapa: §12.4. Fechas y horas en UTC.

## 1. Resultado

Los ocho catálogos ya se capturan y se mantienen desde el programa:

- **Ficha** (Insert para agregar, Mayús+F2 o doble clic para modificar) con cinco
  pestañas: General, Precio, Fórmulas e índices, Datos del tipo y Datos adicionales.
  Lo que está mal se dice junto a su dato. El costo base y el final se ven mientras se
  escribe.
- **Edición en celda** (F2, Tab, Mayús+Tab, Enter, Esc) de clave, descripción, unidad,
  costos, fecha del recurso, fecha del precio y familia.
- **«Todos los insumos»** también agrega (pregunta la naturaleza), abre la ficha,
  desactiva y elimina.
- **Estados:** activo e inactivo (Ctrl+Mayús+D). El inactivo se ve en gris en su
  catálogo y no sale en el buscador, salvo que se marque «Incluir recursos inactivos».
- **Eliminar** (Supr) dice antes de confirmar qué pasa con cada recurso: se elimina, se
  desactiva porque ha tenido más de un precio, cotizaciones o adjuntos, o se bloquea porque está en
  uso.
- **Convertir a…** otra naturaleza, con lo que se pierde a la vista.
- Si la clave de un alta ya existe, la ficha ofrece ir a ese recurso.
- **Todo se deshace,** también después de guardar.

![Ficha](capturas/46_ficha_general.png)
![Precio](capturas/47_ficha_precio.png)
![Eliminar](capturas/52_eliminar_recursos.png)

El formato del archivo cambia: obra 5 → 7 y biblioteca 1 → 3, en dos pasos (§9.2 y §12.2).

## 2. Criterios de aceptación (§10), prueba y resultado

`domain`, `app` y `store` son los `crates/neodapus-*`. Las pruebas de `store` cierran y
abren el archivo. El resultado de Linux es de `a5e5820`; el de Windows, de `c1e5617`.

| Criterio | Prueba | Linux | Windows |
|---|---|---|---|
| Alta, edición y baja de cada naturaleza y subtipo; persiste tras cerrar y abrir | store `every_kind_and_subkind_is_created_edited_and_removed_and_stays_after_reopening`; domain `every_kind_and_subkind_is_created_with_its_initial_record` | Pasa | Pasa |
| Material, mano de obra y equipo `001` coexisten | store `the_same_code_lives_once_in_each_kind`; prueba de uso u51 | Pasa | Pasa |
| Un segundo material `001`, ` 001 ` o con otro acento se rechaza en alta, celda, ficha, renombre y conversión | app `a_repeated_code_is_refused_in_the_form_the_cell_the_rename_and_the_conversion`; domain `a_taken_code_is_refused_in_every_route`; prueba de uso u50, u55 y u61 | Pasa | Pasa |
| Lo mismo si el archivo ya trae materiales `001` heredados | store `files_with_inherited_repetitions_do_not_accept_another_one` (esquemas 1 a 4); prueba de uso u62 | Pasa | Pasa |
| Con un solo precio en su historial se elimina | store `a_removal_that_the_file_protects_deactivates_and_a_use_blocks_it`; prueba de uso u58 | Pasa | Pasa |
| Con más de un precio, un renglón de cotización o un adjunto se desactiva | La misma prueba; app `a_mixed_removal_deletes_deactivates_and_blocks_in_one_command` | Pasa | Pasa |
| Con un uso simulado se bloquea y ofrece desactivar o reemplazar | Las dos anteriores; app `a_resource_in_use_is_neither_removed_nor_converted_by_any_command`; prueba de uso u59 | Pasa | Pasa |
| El inactivo no sale en el buscador por omisión | app `states_change_nothing_but_the_state`; prueba de uso u60 | Pasa | Pasa |
| Todo se deshace | app `everything_undoes_and_redoes_step_by_step`; store `undo_works_the_same_before_and_after_saving_and_the_file_keeps_what_happened`; prueba de uso u56 y u57 | Pasa | Pasa |
| Registro inicial y un registro por cada cambio de precio | domain `an_edit_changes_everything_or_nothing_and_records_the_price_with_the_new_formulas`; prueba de uso u49, u52 y u54 | Pasa | Pasa |
| Conversión de tipo | domain `conversion_drops_only_what_the_target_cannot_have`; prueba de uso u61 | Pasa | Pasa |

## 3. Una sola regla para todo

El riesgo que señala el diseño es que la ficha y la celda validen distinto. La regla está
en un solo lugar, `Catalog::resource_problems` (`domain/form.rs`), y pasan por ella el
alta, la ficha, la celda, el renombre y la conversión. Lo comprueban las pruebas del
tercer renglón de la tabla. Pegar recursos es de M1.2.4 y tendrá que usar los mismos
comandos; importar parámetros de otra obra no trae recursos.

**Deshacer no vuelve a revisar la ficha,** porque regresa a un estado que ya existía,
pero sí la clave. Si la clave ya la ocupa otro recurso y el archivo guardado ya no
admite la repetición, pide otra y sugiere una libre (RN‑05).

## 4. Revisión propia

| Qué se revisó | Resultado |
|---|---|
| Edición, deshacer y guardado al azar, con 80 semillas (12 quedan en la suite) | **Tres fallas encontradas y corregidas.** (1) Deshacer un cambio cualquiera en un `001` heredado pedía otra clave sin motivo. (2) y (3) Deshacer la eliminación de un recurso ya guardado intentaba reutilizar registros de historial que ya no existían en el archivo |
| La ventana, con teclado y ratón | **Una falla encontrada y corregida.** Un clic justo sobre un texto de la lista seleccionaba el texto y no el renglón |
| Dos sesiones en el mismo archivo | store `two_sessions_editing_resources_do_not_lose_each_others_work`: la segunda recibe el conflicto y no se pierde nada (D-061) |
| Obra con «PESOS» en lugar de MXN | store `a_project_whose_currency_is_written_as_pesos_keeps_its_costs_when_editing` |
| Archivos de los esquemas 1 a 4 con claves repetidas, vacías o sin unidad | Abren, se avisa en la columna de estado y en Validación, y se puede editar lo demás sin corregirlo antes |
| Pruebas que detectan fallas | Se quitaron nueve reglas del programa, una por una. Ocho las notó al menos una prueba. La novena, que un costo capturado no se borre en un recurso compuesto, no la notaba ninguna y se agregó una prueba. Esa regla cambió con D-080 (§9) |

**Una prueba de uso que ya existía fallaba a veces** (u33, fórmulas de costo, 2 de 7
corridas): hacía clic en un campo mientras la lista todavía se desplazaba. Ahora el clic
espera a que el control esté quieto. Era la prueba, no el programa. Después, seis
corridas seguidas sin fallas.

## 5. Verificación general

Este es el único lugar del documento con las cifras de las pruebas.

### 5.1 Verificación final

Código final: **`a5e5820`**, el 24/12/2026, probado en Linux en el equipo de desarrollo. El
commit que agrega este texto solo cambia documentos. La columna de Windows es de **`c1e5617`**, el
código anterior a la corrección de §12: la corrida
[51516722660](https://github.com/JAAM08/NEODAPUS/actions/runs/51516722660) de GitHub Actions,
lanzada a mano sobre `revision/m1.2.3`, sin pull request (4 de 4 trabajos correctos). **`a5e5820`
no se ha probado en Windows.**

| Grupo | Linux, `a5e5820` | Windows, `c1e5617` |
|---|---|---|
| Formato y Clippy con `-D warnings` | Sin avisos, con Clippy 1.100, el de la CI | No aplica: la CI los corre en Linux |
| Suite automática (`cargo test --workspace --locked`) | **381 pasan, 0 fallan** | 374 pasan, 0 fallan |
| Por crate (dominio, cálculo, servicios, persistencia, escritorio) | 95, 26, 83, 149 y 28 | 94, 26, 83, 144 y 27 |
| Recorrido de la interfaz (`--screenshot`) | **86 de 86** | 85 de 85, con el ejecutable Release |
| Prueba de uso (`--prueba-de-uso`) | **196 de 196** | 196 de 196, con el ejecutable Release |
| Mini Súper | 47 conceptos, $402,567.80, al centavo | No se ejecutó. Usa datos privados que no están en el repositorio |

- Sobre `c1e5617`, las dos listas de comprobaciones, la del recorrido y la de uso, son iguales en
  los dos sistemas. `a5e5820` agrega una al recorrido (§12.3).
- Van contadas arriba las pruebas del mismo importe con otra fecha (§11.1) y las de los
  costos 0.00 heredados (§11.7).
- La suite salta tres pruebas al correr completa, y no están entre las 381: el Mini Súper,
  que se corre aparte; una medición de tiempos con 10,000 recursos, que no comprueba nada; y
  un proceso auxiliar que lanza otra prueba.
- En la CI el ejecutable se prueba con OpenGL por software (Mesa), porque ese equipo no tiene
  tarjeta de video. Quedan para revisión manual los diálogos de archivo de Windows y pegar
  desde Excel abierto, como en M1.1.

### 5.2 Resultados de cada etapa (históricos)

Cada renglón es del código de su commit, en Linux. Solo el último describe el código final.

| Etapa | Commit del código | Automáticas | Recorrido | Uso | Mini Súper |
|---|---|---|---|---|---|
| Primera versión | `5080561` | 334 | 81 de 81 | 172 de 172 | Al centavo |
| Correcciones de la auditoría (§9) | `6abea57` | 361 | 85 de 85 | 183 de 183 | Al centavo |
| P-01 a P-03 y desactivados (§10) | `3a52b6a` | 368 | 85 de 85 | 193 de 193 | Al centavo |
| Revisión final (§11.1 a §11.5) | `d51e35e` | 372 | 85 de 85 | 196 de 196 | Al centavo |
| Detalles de la auditoría (§11.6) | `8f911a7` | 372 | 85 de 85 | 196 de 196 | Al centavo |
| Ceros heredados de M1.1 (§11.7) | `b933ac3` | 374 | 85 de 85 | 196 de 196 | Al centavo |
| Validación en Windows (§11.8) | `c1e5617` | 374 | 85 de 85 | 196 de 196 | Al centavo |
| **Precisión del historial (§12)** | **`a5e5820`** | **381** | **86 de 86** | **196 de 196** | **Al centavo** |

- `b5b44c2` y `ad01d3f` solo cambiaron documentos: les corresponden las cifras de
  `6abea57`.
- Las cifras de `6abea57` y `3a52b6a` se comprobaron otra vez el 24/12/2026 en una copia
  aparte de cada commit (automáticas, recorrido y uso). Las de `5080561` y los Mini Súper
  anteriores son los que se anotaron en su momento; no se repitieron.
- `fc30905` solo cambió documentos: le corresponden las cifras de `d51e35e`. En `8f911a7`
  el total no sube porque se ampliaron dos pruebas que ya existían. `b9da371`, `8c64e24` y
  `5b49b5b` también son solo de documentos, y `811d210`.
- Desglose por crate (dominio, cálculo, servicios, persistencia, escritorio): `6abea57`
  92, 26, 83, 135 y 25; `3a52b6a` 93, 26, 83, 140 y 26.
- **Regresión:** las pruebas con que cerraron M1.2.1 y M1.2.2 siguen todas y pasan, con
  los ajustes de §6 y §9.3.

## 6. Cambios en pruebas anteriores

Ninguna comprobación se quitó.

- `errors_are_listed_once_per_kind_and_reason` (`app/cost_ops.rs`) usa una herramienta
  sin costo. Ahora eso da un aviso, y la prueba lo espera además de los errores que ya
  revisaba.
- `out_of_range_values_are_an_error` (`store`) ponía un costo negativo en todos los
  recursos de la obra de demostración. La herramienta menor y el equipo de seguridad ya
  son porcentuales y no llevan costo, así que lo pone solo en los que tienen.
- Las del buscador indican si se incluyen los inactivos.

## 7. Huecos del diseño que se resolvieron al programar

Ninguno cambia una regla aprobada. Cuáles autorizó Antonio y cuáles siguen siendo criterio
propio está en §11.3:

1. **Qué costo es obligatorio.** El Anexo B lo pide y RN‑08 admite recursos sin costo.
   Quedó: obligatorio en los recursos simples, nacional o extranjero; el cero vale. No
   lo es en los porcentuales, en los compuestos ni en el equipo de costo horario. Es
   una regla de NEODAPUS, no de OPUS (D-082).
2. **Un costo se puede quitar donde no es obligatorio,** y el historial anota cuál era
   (D-080). Donde es obligatorio, se cambia o se pone en 0.
3. **La unidad `(%)mo`, `(%)m`, `(%)e` o `(%)he` es lo que hace porcentual a un
   recurso.** No hay una casilla aparte que pueda contradecirla.
4. **Lo que ya venía mal de una obra anterior no estorba.** Un recurso sin unidad se
   puede renombrar sin corregir antes la unidad; se avisa. Es el criterio de D-071.
5. **Un costo nuevo toma la fecha de hoy** como fecha del precio, salvo que se escriba
   otra. Una fecha futura solo se avisa. La fecha del recurso es otro dato (D-078).
6. **Deshacer un alta que ya se guardó y ya tiene historial** deja el recurso inactivo,
   con aviso, porque el historial no se borra (RN‑45).
7. **«Reemplazar por otro recurso» se ofrece apagado:** homologar es de M1.2.7.
8. **Las listas de familia y proveedor solo permiten elegir.** Se crean en M1.2.4 y
   M1.2.5.
9. **En celda no se editan los índices ni los campos personalizados,** que §6.2
   menciona: sus columnas llegan con las columnas configurables de M1.2.4 y los campos
   de M1.2.8. Los índices se capturan en la ficha. La subfamilia se escribe en la celda
   de familia.
10. **«Aceptar y nuevo» conserva subtipo y familia** en la siguiente ficha.
11. **Esc con datos sin guardar pregunta** antes de descartarlos.
12. **Los inactivos sí se ven en su catálogo,** en gris; el filtro de estado los oculta.

## 8. Lo que no se puede hacer todavía

- Ver los parámetros con que se calculó cada registro del historial y editar sus notas:
  M1.2.5. La ficha ya enseña todos los registros.
- Capturar campos personalizados y adjuntos en la ficha: M1.2.8. Sus pestañas salen
  apagadas.
- Pegar recursos desde Excel: M1.2.4.
- Dar la cantidad de un material por expresión (manual, pág. 72): M1.3.
- Ver los usos reales de un recurso: M1.3, cuando existan las matrices. Aquí el bloqueo
  se prueba con usos simulados.
- Los porcentuales no muestran importe hasta que se usen en una matriz (M1.3).

## 9. Correcciones tras la auditoría (24/12/2026)

### 9.1 Qué cambió

| Punto | Decisión de Antonio | Cambio |
|---|---|---|
| 1 | Aprobado | El equipo de costo horario se da de alta sin costo (D-079) |
| 2 | Aprobado | Fecha del recurso y fecha del precio son dos datos. Una fecha de precio sin costo se rechaza con su motivo (D-078) |
| 3 | No autorizado todavía; después, sin cambios hasta M1.3 (D-095) | Ninguno. Lo que dice el manual está en el diseño, §3.3 (D-084) |
| 4 | Aprobado como decisión propia | Se documenta y la ficha lo dice junto a la unidad (D-081) |
| 5 | Agregar lo que tenga respaldo | Factor «Estándar» (pág. 76) y «Propietario» (pág. 78). Año y Ubicación actual no se agregan (D-083) |
| 6 | Aprobado | Quitar un precio deja un registro `eliminacion` con el precio que tenía (D-080) |
| 7 | Conservar la regla | Se documenta como regla de NEODAPUS (D-082) |
| 8 | Aprobado | Lo que impide eliminar es haber tenido más de un precio (D-080) |

### 9.2 Formato del archivo

Una sola migración, obra 5 → 6 y biblioteca 1 → 2 (diseño §8.5, D-085). El paso siguiente, 7 y 3,
está en §12.2.

| Caso | Prueba en `store` |
|---|---|
| Obras de los esquemas 1 a 5 | `files_of_every_schema_reach_the_current_one_in_one_step`, `files_of_every_previous_schema_open_with_the_same_content` |
| Ningún valor de ninguna tabla cambia; se actualiza en su lugar | `a_project_of_schema_5_keeps_every_value_of_every_table`, `a_library_of_schema_1_is_updated_in_place_and_keeps_its_identity` |
| Guardado interrumpido | `an_interrupted_update_leaves_the_file_exactly_as_it_was` |
| Archivo alterado fuera del programa | `a_file_altered_outside_the_program_is_refused_and_not_touched` |
| Dos sesiones | `two_sessions_with_a_file_of_schema_5_do_not_lose_each_others_work` |
| Historial y deshacer, antes y después de guardar | `every_correction_works_on_a_file_of_the_previous_version_before_and_after_saving`, `a_deleted_resource_returns_with_all_its_history_after_saving` |

El ejecutable de `5080561` no abre una obra ya actualizada: dice que se guardó con una
versión más reciente y no la toca. Se comprobó a mano en Linux.

### 9.3 Cómo se comprobó

- Ocho pruebas (`store/tests_audit.rs`) se escribieron antes de corregir y las ocho
  fallaban con `5080561`. Ahora pasan.
- Se quitaron catorce reglas nuevas, una por una. Trece las notó una prueba. La otra, que
  el propietario se actualice en un equipo ya guardado, no la notaba ninguna: se agregó
  `los_datos_del_equipo_cambian_en_un_recurso_ya_guardado` y ya la detecta.
- La edición al azar ahora también quita precios.

**Pruebas anteriores que cambiaron de resultado esperado,** porque cambió la regla:

- Un costo capturado en un compuesto ya se puede quitar (antes se rechazaba).
- Pasar un recurso a porcentual agrega un registro al historial (antes no agregaba).
- Deshacer una eliminación guardada devuelve el historial completo (antes, un registro
  inicial nuevo).
- Los subtipos son 10 y el esquema de la obra es 6.

## 10. Pendientes P-01, P-02 y P-03, y condiciones de los desactivados (24/12/2026)

Encargo de Antonio del 24/12/2026, 02:12 y 02:15 UTC, sobre `b5b44c2`. No cambian el
formato del archivo, ningún cálculo, la regla para eliminar ni la ficha de matriz.

### 10.1 Qué cambió

| Punto | Qué pasaba | Cómo queda |
|---|---|---|
| P-01 | En equipo, auxiliares y matrices, un costo capturado en 0 se veía «por analizar» en las listas. El dato guardado estaba bien | Se ve $0.00. «Por analizar» y «—» son solo para lo que no tiene costo (RN‑08a, D-087) |
| P-02 | `%`, `(%)mat` o `3%mo` se guardaban como unidad ordinaria | No se aceptan y la ficha dice cuáles son las cuatro. `%mo` o `( % ) MO` se siguen guardando como `(%)mo` (RN‑11, D-088) |
| P-03 | Citas a otra página, frases mal leídas del texto extraído y reglas propias marcadas como de OPUS | Todas comparadas con el PDF original del manual (diseño, revisión 2.6, §0.2 y Anexo C, C34 a C37; D-089) |
| Desactivados | La ficha solo enseñaba los últimos ocho registros del historial | Enseña todos. Las cuatro condiciones están en RN‑49 (D-086) |

### 10.2 Pruebas nuevas

| Qué | Prueba |
|---|---|
| Cero, vacío y otro valor, en las ocho naturalezas y las cuatro columnas de costo | desktop `a_captured_zero_is_not_shown_as_a_missing_cost`; prueba de uso u75 |
| El cero y el vacío siguen distintos en el archivo y en el historial | store `a_captured_zero_stays_apart_from_a_missing_cost_in_the_file_and_its_history` |
| Captura y rechazo de unidades con % | domain `a_unit_with_a_percent_sign_is_one_of_the_four_or_is_refused`; prueba de uso u76 y u77 |
| Las cuatro unidades vuelven en su forma del manual tras cerrar y abrir | store `percent_units_are_saved_and_read_in_their_canonical_form` |
| Un archivo que ya trae otra forma abre sin cambios y avisa | store `a_file_with_a_misspelled_percent_unit_opens_unchanged_and_says_so` |
| Desactivar, guardar, reactivar y volver a abrir no pierde nada: precios, cotizaciones, adjuntos, homologación, fechas y campos | store `deactivating_and_reactivating_loses_nothing_even_after_saving`; prueba de uso u71 y u72 |
| Un inactivo sin usos y sin historial que proteger se elimina; uno con varios precios, no | store `an_inactive_resource_is_deleted_only_without_uses_or_history_worth_keeping`; prueba de uso u73 y u74 |

La primera prueba de costo cero y la primera de unidades se escribieron antes de corregir y
fallaban. La del historial en la ficha se comprobó regresando el límite de ocho: falla.

### 10.3 Lo que queda dicho y no resuelto

- **Ceros de obras de M1.1.** Decidido después: se quedan en $0.00 (§11.7).
- **Que un inactivo no se elija para incorporarlo** solo se puede probar cuando existan
  las incorporaciones (M1.2.6, M1.2.7 y M1.3). Hoy el buscador ya lo oculta por omisión.
- **Ficha de matriz:** decidido después: no cambia hasta M1.3 (diseño §3.3).

### 10.4 Verificación

En Linux, sobre `3a52b6a`. Las cifras están en §5.2, en el renglón de esa etapa. La
verificación vigente es la de §5.1.

## 11. Revisión final (24/12/2026)

Encargo de Antonio del 24/12/2026, 02:51 UTC, sobre `3a52b6a`. No cambia el formato del
archivo, ningún cálculo ni la ficha de matriz.

### 11.1 El mismo importe con otra fecha es otro precio

Decisión de Antonio (D-090). El programa ya lo cumplía y **la regla no se modificó**:
`PriceHistory::has_several_prices` compara costo nacional, costo extranjero y fecha, y el
trigger `resource_protect_delete` cuenta los precios distintos con esos mismos tres datos.
Lo que faltaba eran pruebas.

| Qué comprueba | Prueba |
|---|---|
| $100.00 del 01/01/2026 y $100.00 del 01/02/2026 son dos precios; con la misma fecha, uno. Nacional, extranjero, los dos y cero | domain `the_same_amount_on_another_date_is_another_price` |
| Eliminar un recurso con esos dos precios lo desactiva y conserva los dos registros al reabrir; con la misma fecha se elimina de verdad | store `the_same_amount_on_another_date_deactivates_instead_of_deleting` |
| La obra y la biblioteca responden igual a un borrado por SQL directo | store `the_same_amount_on_another_date_is_another_price_in_every_file` |
| Lo mismo en una obra de la versión anterior del archivo, después de actualizarla | store `another_date_protects_a_resource_of_a_file_of_the_previous_version` |
| Desde la ventana, con teclado | Prueba de uso u78 y u79 |

Al quitar la fecha de la comparación en el dominio fallan las cuatro. Al quitarla del
trigger fallan las dos de borrado directo; antes de esta revisión ninguna prueba lo habría
notado.

![Desactivado por otra fecha](capturas/prueba-de-uso/u79_otra_fecha_desactiva.png)

### 11.2 Regresión encontrada y corregida

`3a52b6a` (P-02) introdujo una falla: a un material de un archivo anterior con una unidad
como `(%)mat` o `3%mo` se le podía quitar el costo, que es obligatorio (D-082). El aviso de
la unidad ocultaba el del costo. En `b5b44c2` se rechazaba. Ahora se vuelve a rechazar
(D-091). Se agregó la comprobación a
`a_file_with_a_misspelled_percent_unit_opens_unchanged_and_says_so`, que fallaba antes de
corregir.

### 11.3 Estado de las decisiones

**Autorizadas por Antonio e implementadas** (24/12/2026):

| Tema | Autorización | Bitácora |
|---|---|---|
| Costo horario sin costo | 01:36, punto 1: aprobado | D-079 |
| Fecha del recurso aparte de la del precio | 01:36, punto 2: aprobado | D-078 |
| Herramienta no porcentual, como decisión propia | 01:36, punto 4: aprobada | D-081 |
| Factor «Estándar» y «Propietario» | 01:36, punto 5: agregar lo que tenga respaldo | D-083 |
| Quitar un precio se registra | 01:36, punto 6: aprobado | D-080 |
| Costo nacional o extranjero obligatorio, regla de NEODAPUS | 01:36, punto 7: conservarla | D-082 |
| Un solo precio no impide eliminar; dos distintos, sí | 01:36, punto 8, y 02:11: «Sí, que se desactive» | D-080 |
| Condiciones de un recurso desactivado | 02:12: «Sí, apruebo esa regla…» | D-086 |
| Costo cero visible, unidades porcentuales y citas | 02:15, P-01, P-02 y P-03 | D-087 a D-089 |
| Otra fecha es otro precio | 02:47: «una fecha diferente cuenta como otro precio, aunque el importe sea igual»; 02:51, punto 1 | D-090 |
| Los 0.00 heredados de M1.1 se quedan en $0.00 | 04:50: «No se convierten automáticamente a «por analizar» ni a vacío» | D-093 |

De las condiciones de los desactivados, una no se puede probar todavía: que no se elijan
para incorporarlos. Las incorporaciones llegan en M1.2.6, M1.2.7 y M1.3.

**Definidas sin cambio en M1.2.3** (Antonio, 24/12/2026, 04:53):

| Tema | Decisión | Bitácora |
|---|---|---|
| Año del equipo | Se pospone para M1.5 | D-094 |
| Ubicación actual del equipo | Queda fuera del alcance de NEODAPUS | D-094 |
| Ficha de matriz | Se mantiene sin cambios de estructura ni de campos hasta M1.3. La contradicción de la pág. 82 sigue sin resolverse; falta como evidencia la captura de OPUS que describe el diseño, §3.3 | D-095 |

**No queda ninguna de esas decisiones abierta.** Con la de los ceros, Antonio dio las tres
por definidas.

**Hallazgo H-17, asignado a M1.3** (Antonio, 24/12/2026, 04:57; D-096). La cantidad por
expresión, que el manual describe en la pág. 72 («Edición de cantidad en base a expresión»),
se atenderá en M1.3. No se implementa ahora y el alcance de M1.2.3 no cambia.

**Hallazgos H-10, H-12, H-13, H-15, H-16 y H-19.** No se corrigen en M1.2.3. Desde el encargo de
las 05:47 tienen etapa y criterio: §12.4 (D-099).

**Criterio propio, aplicado y sin confirmación expresa de Antonio.** No son preguntas
nuevas; se anotan para no darlas por aprobadas. De §7: lo heredado que no se toca no estorba
(4), deshacer un alta guardada la deja inactiva (6), índices fuera de las celdas (9, confirmado después en D-110),
«Aceptar y nuevo» (10), Esc pregunta (11) e inactivos en gris (12). También el mecanismo de
deshacer (D-075) y qué variantes de escritura se reconocen en las cuatro unidades (D-088).
Los puntos 3, 5, 7 y 8 de §7 siguen el diseño aprobado.

### 11.4 Revisión de los cambios desde `b5b44c2`

| Qué se revisó | Resultado |
|---|---|
| Costo cero y sin capturar, en lista, ficha, archivo e historial | Correcto. Ninguna otra parte del programa los confunde |
| Las cuatro unidades y sus variantes | Correctas. Con cuatro unidades mal escritas heredadas se probaron doce operaciones, con guardado, reapertura y deshacer; de ahí salió §11.2 |
| Persistencia, cierre y reapertura | Correcto, en obra y biblioteca |
| Historial de recursos desactivados | Completo en la ficha. Con miles de registros la pestaña se vuelve lenta (§11.5) |
| Eliminar y reactivar | Sin pérdida de información |
| Migraciones | Sin cambios desde `6abea57`: obra 6 y biblioteca 2. La 7 y la 3 llegaron después (§12.2) |
| Decisiones anteriores | Ninguna cambió, salvo la regresión de §11.2, ya corregida |
| Documentos | Se corrigió que el diseño decía «no queda ninguna decisión pendiente», que era cierto el 21/12/2026 y ya no |

### 11.5 Limitaciones conocidas

- **Usos reales** de un recurso: hasta M1.3 el bloqueo se prueba con usos simulados.
- **Costos con más de unas 16 cifras.** Corregido (§12.1). Queda una condición: un archivo guardado
  con un programa anterior conserva dentro la protección anterior hasta que se guarda con este.
- **Historiales muy largos.** La ficha dibuja todos los registros: con 200 precios tarda
  unos 6 ms por cuadro y con 3,000 unos 40 ms, que ya se nota al desplazarse.
- **Una unidad con % mal escrita que venga de un archivo anterior** impide marcar el recurso
  como compuesto y convertirlo a matriz hasta corregirla. Lo demás se puede editar.

### 11.6 Detalles menores de la auditoría

Una revisión aparte de `fc30905` no encontró nada que impidiera subirlo y señaló tres
detalles. Antonio pidió corregirlos el 24/12/2026, 04:38 UTC («Corrige y sube»).

| Detalle | Corrección |
|---|---|
| D-074 y D-075 describían reglas que ya habían cambiado, sin decirlo | La bitácora dice en cada una qué la sustituyó |
| En matrices y otros compuestos, el aviso de una unidad con % sugería cuatro unidades que ahí no se admiten | Ahora pide una unidad sin %. Cambia solo el texto (D-092). Lo revisan `a_unit_with_a_percent_sign_is_one_of_the_four_or_is_refused` y `a_file_with_a_misspelled_percent_unit_opens_unchanged_and_says_so` |
| Faltaba decir que una unidad con % mal escrita también impide convertir a matriz | Agregado en §11.5 y comprobado en la segunda de esas pruebas |

### 11.7 Compatibilidad con archivos heredados: costos en 0.00

Decisión de Antonio del 24/12/2026, 04:50 UTC (D-093), sobre los 0.00 que trae una obra de
M1.1:

1. Se muestran como $0.00.
2. No se convierten a «por analizar» ni a vacío.
3. El dato original se conserva al abrir, editar y guardar.

**El programa ya cumplía las tres reglas** y no se modificó. Faltaban pruebas con archivos de
M1.1:

| Qué comprueba | Prueba |
|---|---|
| Esquemas 1 a 4, con las ocho naturalezas en 0.00: al abrir, editar otro dato en la celda y en la ficha, guardar, reabrir, desactivar, reactivar y deshacer, el archivo sigue diciendo `0.00` y el historial conserva un solo registro | store `an_inherited_zero_cost_stays_a_zero_when_opening_editing_and_saving` |
| En equipo, auxiliares y material de esos archivos, los costos nacional, base y final se ven $0.00 al abrir, después de editar y al reabrir | desktop `an_inherited_zero_is_shown_as_zero` |

Las matrices se comprueban en el archivo con la primera y en la lista con
`a_captured_zero_is_not_shown_as_a_missing_cost`, porque las obras de prueba de M1.1 no traen
ninguna. Al hacer que la lista confunda el cero, o que la edición lo vacíe, las pruebas
fallan.

**Limitación de compatibilidad.** En una obra de M1.1 el costo siempre tiene un número, así
que el archivo no dice si un 0.00 lo capturó alguien o significaba «sin costo». NEODAPUS no
lo supone: lo muestra como está. Si no debía tener costo, el usuario puede quitarlo donde no
es obligatorio, y el historial lo anota.

### 11.8 Validación en Windows

Autorizada por Antonio el 24/12/2026, 05:13 UTC, solo sobre `revision/m1.2.3`.

| Corrida | Commit | Resultado |
|---|---|---|
| [51515855336](https://github.com/JAAM08/NEODAPUS/actions/runs/51515855336) | `5b49b5b` | Windows, completo y correcto: 374 pruebas, 85 de 85 y 196 de 196. **Falló Clippy en Linux,** y por eso sus pruebas y su recorrido no corrieron |
| [51516722660](https://github.com/JAAM08/NEODAPUS/actions/runs/51516722660) | `c1e5617` | **4 de 4 trabajos correctos** |

**Qué falló.** Ni el programa ni una prueba: un aviso de estilo. La CI usa Clippy 1.100, más
nuevo que el del equipo de desarrollo (1.97), y pide recorrer de otra forma los seis índices
de la ficha (`dialogs/resource.rs`). Se cambiaron dos líneas; la ficha enseña y guarda lo
mismo. Se repitió todo en Linux y en Windows.

**Qué no cubre.** El código cambió después (§12), así que esta validación no vale para `a5e5820`.
Hace falta otra corrida, que solo se lanza cuando Antonio la autorice.

**Mensajes que no son fallas.** Al cerrar el recorrido en la pantalla virtual de Linux salen
dos mensajes de X11 (`BadWindow`), después de terminar las comprobaciones. No salían en
M1.2.2 ni salen en Windows. La causa no se investigó.

## 12. Cierre de correcciones y pendientes (24/12/2026)

Encargo de Antonio del 24/12/2026, 05:47 UTC. Punto de partida: `revision/m1.2.3` en `c1e5617`, con
`811d210` encima, en local y solo de documentos. Código nuevo: `a5e5820`.

### 12.1 Precisión del historial

**La falla.** Lo que impide eliminar un recurso es haber tenido dos precios distintos (D-080 y
D-090). El dominio los compara como `Decimal`. El trigger `resource_protect_delete` pasaba los
costos a `REAL`, que distingue unas 16 cifras. Con 99999.123456789012 y 99999.123456789013 de la
misma fecha, el dominio veía dos precios y el archivo uno: un `DELETE` directo eliminaba el recurso
y su historial. Desde la ventana no pasaba, porque el dominio lo detenía antes.

**La corrección** (D-097). El trigger compara la forma única del texto decimal: si es negativo, y
sus cifras sin ceros sobrantes. «10», «10.0» y «10.00» dan lo mismo; dos números distintos nunca.

| Requisito | Cómo se cumple |
|---|---|
| 1. Precisión exacta | Compara texto; ningún costo pasa por punto flotante |
| 2. Importe y fecha | Costo nacional, costo extranjero y fecha, como `has_several_prices()` |
| 3. Dos precios protegen | Cuenta los distintos; más de uno rechaza la eliminación |
| 4. Uno solo no la impide | También si se quitó o se repuso igual |
| 5. Escrituras equivalentes | La forma única las junta |
| 6. Todas las conexiones | Solo usa funciones propias de SQLite. `neodapus_norm`, que ya existía, es aparte: un programa ajeno que no la registre no puede eliminar ningún recurso, tenga o no historial |
| 7. Sin incompatibilidades de más | Una migración nueva que cambia un trigger; las publicadas quedan igual (§12.2) |

La regla funcional y `has_several_prices()` no cambiaron.

### 12.2 Archivos ya guardados

Cada archivo lleva dentro sus triggers, y el programa exige su texto exacto al abrir. Cambiar solo
el programa habría hecho dos cosas: rechazar como dañadas todas las obras de esquema 6 y no
corregir ninguna. Por eso hay un paso nuevo: **obra 6 → 7 y biblioteca 2 → 3**, que sustituye ese
trigger y no toca ninguna tabla ni dato.

Es la segunda migración de M1.2.3. Antonio había permitido una (§9.2) y el 24/12/2026, 06:21 UTC,
decidió conservar las dos: «Sí, déjala» (D-100).

- Un archivo anterior se abre como siempre y abrir no lo modifica. **Recibe la protección la
  primera vez que se guarda;** hasta entonces conserva la anterior.
- El programa de `c1e5617` no abre un archivo ya actualizado: avisa que es de una versión más
  reciente y no lo toca. Se comprobó con ese código, en obra y biblioteca. Los programas cerrados
  (M1.0 a M1.2.2) ya no abrían los de esquema 6.

### 12.3 Pruebas agregadas

Ninguna prueba se quitó. La primera se escribió antes de corregir y fallaba.

| Qué comprueba | Prueba |
|---|---|
| `DELETE` directo con trece historiales, entre ellos los seis casos pedidos, en obra y biblioteca, en archivos escritos completos y por cambios; lo que se rechaza no pierde nada, y el dominio contesta lo mismo | store `a_direct_delete_compares_the_prices_with_all_their_decimals` |
| La forma única junta y separa igual que `Decimal`, con más de 600 números comparados todos contra todos | store `the_sql_form_of_a_decimal_is_the_same_only_for_the_same_number` |
| Conexión del programa, de solo lectura, sin llaves foráneas ni triggers recursivos, y de un programa ajeno | store `every_connection_finds_the_protection` |
| Una obra de esquema 6 y una biblioteca 2 escritas por `c1e5617`: tenían la falla, y al guardarse quedan protegidas sin que cambie un valor | store `a_file_with_the_previous_protection_receives_the_exact_one_when_saved` |
| Actualización interrumpida y archivo alterado | store `an_update_from_schema_6_is_all_or_nothing` |
| Los mismos casos en el dominio | domain `prices_are_compared_with_all_their_decimals` |
| El costo final de mano de obra dice que sale del salario base, y el de las otras siete no | desktop `the_final_cost_of_labor_says_that_it_comes_from_the_base_salary`; recorrido, captura 58 |

Se dañó la corrección de nueve formas, una por una, y las pruebas notaron las nueve: volver a
`REAL`, no comparar el extranjero o la fecha, quitar ceros a los enteros, comparar el texto tal
cual, distinguir -0 de 0, proteger con un solo precio, dejar el trigger anterior al actualizar y
actualizar sin comprobar el archivo. También se repitió el borrado con otro programa (Python), sobre
una obra antes y después de actualizarla. Para llegar a la comparación de precios hubo que
registrarle una `neodapus_norm`; sin ella, SQLite rechaza cualquier eliminación.

Tres pruebas anteriores esperaban los números de esquema 6 y 2 y ahora esperan los vigentes; no
revisan menos.

### 12.4 Pendientes para otras etapas

Ninguno se implementó. Comportamiento, evidencia del manual, criterio y dependencias están en
`ROADMAP_M1.md`, «Pendientes registrados en M1.2.3» (D-099).

| Id | Pendiente | Etapa | De quién es la etapa |
|---|---|---|---|
| H-10 | Indicador de compuesto en las listas | M1.2.4 | Propuesta, confirmada por Antonio |
| H-12 | Unidad porcentual desde la celda | M1.2.4 | Propuesta, confirmada por Antonio |
| H-13 | Peso en mano de obra y en fletes | M1.3 | Propuesta, confirmada por Antonio |
| H-15 | Salario real y FASAR | M1.4 | Antonio |
| H-16 | Familias y proveedores | M1.2.4 y M1.2.5 | Antonio |
| H-17 | Cantidad por expresión | M1.3 | Antonio (D-096) |
| H-19 | Unidad sugerida | M1.2.4 | Propuesta, confirmada por Antonio |
| D-095 | Captura de OPUS de una matriz existente al modificarla | M1.3 | Antonio |
| N-06 | Nota o fórmula que se pierde al pasar a otra sin aplicarla | Inicio de M1.2.4 | Antonio (D-111) |
| A-01 | Índices en las listas | M1.2.4 | Antonio (D-110) |
| A-02 | Editar la nota del historial y ver sus parámetros | M1.2.5 | Antonio (D-110) |

De H-15 sí se atendió una parte, porque el encargo pide que la interfaz no dé a entender otra cosa:
la ficha y la prueba de fórmulas dicen que el costo final sale del salario base (D-098). **En las
listas el aviso no está a la vista:** solo aparece al pasar el ratón por el encabezado de la columna.
El cálculo no cambió.

![Mano de obra](capturas/58_ficha_mano_de_obra_salario_base.png)

### 12.5 Decisiones que no debían cambiar

| Decisión | Comprobación |
|---|---|
| D-093, ceros de M1.1 en $0.00 | Pasan `an_inherited_zero_cost_stays_a_zero_when_opening_editing_and_saving` y `an_inherited_zero_is_shown_as_zero`, ahora hasta el esquema 7 |
| D-094, sin Año ni Ubicación actual | Ni la ficha ni el archivo los tienen |
| D-095, ficha de matriz | Mismos campos y misma estructura. Los avisos nuevos solo salen en mano de obra |
| D-096, cantidad por expresión en M1.3 | No hay nada implementado |

### 12.6 Hallazgos nuevos

| Id | Hallazgo | Severidad | Estado |
|---|---|---|---|
| N-01 | En el explorador de vistas, la ayuda de los catálogos dice «En M1.0 solo consulta, filtro y orden», que ya no es cierto (`app/views.rs`) | Menor, solo texto | Corregido en la auditoría final (D-101) |

## 13. Auditoría final (24/12/2026)

Encargo de Antonio del 24/12/2026, 14:23 UTC. El informe completo, con el dictamen, está en
[`CIERRE_M1.2.3.md`](CIERRE_M1.2.3.md). Aquí solo queda lo que cambió en el programa.

| Id | Qué cambió | Autorización | Bitácora |
|---|---|---|---|
| N-01 | La ayuda de las vistas dice lo que el programa hace hoy | 14:23, sección 2 | D-101 |
| F-01 | Ctrl+Z en una celda, ficha, nota o fórmula ya no trae el texto de otra | 14:33 | D-102 |
| F-02 | Guardar y cerrar toman en cuenta la celda abierta | 14:33 | D-103 |
| F-03 | Las acciones solo alcanzan recursos a la vista | 14:33 | D-104 |
| F-04 y F-06 | Lista de atajos completa en pantallas bajas; avisos con menús que existen | 14:33 | D-106 |
| F-05 | Los importes se muestran con el criterio de redondeo de la obra | 14:33 | D-105 |
| F-24 y F-25 | El doble clic en el Explorador abre la vista elegida; Vista › Columnas se apaga en los catálogos | 14:54 | D-107 |
| T-01 | Prueba del mismo importe que pasa de costo nacional a extranjero | 14:54 | |
| N-02 | Antes de cerrar se pregunta por lo que falta aplicar en notas, fórmulas generales y Parámetros | 15:41, punto 3 | D-108 |
| N-03 | Las seis pestañas del panel inferior se ven a 1366 × 768 | 15:41, punto 4 | D-109 |
| N-04 | Prueba propia de F-01 en las notas y en las fórmulas generales | 14:33 | D-102 |
| N-10 | El panel inferior conserva su alto en las seis pestañas | 15:41, punto 4 | D-112 |
| N-11 y N-12 | El doble clic no contesta la pregunta de guardar; el aviso al guardar empieza por lo que falta | 15:41, punto 3 | D-112 |

F-01, F-02 y F-05 también corrigen la hoja de presupuesto de M1.1. N-02 y N-03 ya existían antes de
M1.2.3 y son de toda la aplicación. El formato del archivo, los
cálculos y la ficha de matriz no cambiaron.

![Cambios sin aplicar](capturas/prueba-de-uso/u118_borradores_dato_invalido.png)
![Notas a 1366 × 768](capturas/prueba-de-uso/u105_panel_nota_con_el_raton.png)
![Atajos](capturas/59_atajos_1366x768.png)
