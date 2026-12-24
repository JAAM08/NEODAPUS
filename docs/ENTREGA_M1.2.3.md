# Entrega M1.2.3 · Ficha, alta, edición, estados y eliminación segura

> **Estado: abierta, por revisar por Antonio.** Diseño: `DISEÑO_M1.2.md`, revisión 2.6,
> §10. Autorizada el 23/12/2026 con el cierre de M1.2.2 (D-073). Primera versión:
> `5080561`. Corregida el 24/12/2026 con las decisiones de Antonio sobre la auditoría (§9) y con los
> pendientes P-01 a P-03 (§10).
> Probada en Linux; en Windows todavía no (§5).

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

El formato del archivo cambia: obra 5 → 6 y biblioteca 1 → 2 (§9.2).

## 2. Criterios de aceptación (§10), prueba y resultado

`domain`, `app` y `store` son los `crates/neodapus-*`. Las pruebas de `store` cierran y
abren el archivo. La columna Windows se llena con la CI, después de subir.

| Criterio | Prueba | Linux |
|---|---|---|
| Alta, edición y baja de cada naturaleza y subtipo; persiste tras cerrar y abrir | store `every_kind_and_subkind_is_created_edited_and_removed_and_stays_after_reopening`; domain `every_kind_and_subkind_is_created_with_its_initial_record` | Pasa |
| Material, mano de obra y equipo `001` coexisten | store `the_same_code_lives_once_in_each_kind`; prueba de uso u51 | Pasa |
| Un segundo material `001`, ` 001 ` o con otro acento se rechaza en alta, celda, ficha, renombre y conversión | app `a_repeated_code_is_refused_in_the_form_the_cell_the_rename_and_the_conversion`; domain `a_taken_code_is_refused_in_every_route`; prueba de uso u50, u55 y u61 | Pasa |
| Lo mismo si el archivo ya trae materiales `001` heredados | store `files_with_inherited_repetitions_do_not_accept_another_one` (esquemas 1 a 4); prueba de uso u62 | Pasa |
| Con un solo precio en su historial se elimina | store `a_removal_that_the_file_protects_deactivates_and_a_use_blocks_it`; prueba de uso u58 | Pasa |
| Con más de un precio, un renglón de cotización o un adjunto se desactiva | La misma prueba; app `a_mixed_removal_deletes_deactivates_and_blocks_in_one_command` | Pasa |
| Con un uso simulado se bloquea y ofrece desactivar o reemplazar | Las dos anteriores; app `a_resource_in_use_is_neither_removed_nor_converted_by_any_command`; prueba de uso u59 | Pasa |
| El inactivo no sale en el buscador por omisión | app `states_change_nothing_but_the_state`; prueba de uso u60 | Pasa |
| Todo se deshace | app `everything_undoes_and_redoes_step_by_step`; store `undo_works_the_same_before_and_after_saving_and_the_file_keeps_what_happened`; prueba de uso u56 y u57 | Pasa |
| Registro inicial y un registro por cada cambio de precio | domain `an_edit_changes_everything_or_nothing_and_records_the_price_with_the_new_formulas`; prueba de uso u49, u52 y u54 | Pasa |
| Conversión de tipo | domain `conversion_drops_only_what_the_target_cannot_have`; prueba de uso u61 | Pasa |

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

En el equipo de desarrollo (Linux, 24/12/2026):

- Formato y Clippy con `-D warnings`: sin avisos.
- `cargo test --workspace --locked`: 361 pruebas pasan, ninguna falla (dominio 92,
  cálculo 26, servicios 83, persistencia 135, escritorio 25). `5080561` tenía 334.
- Recorrido de la interfaz 85 de 85 y prueba de uso 183 de 183 con el ejecutable
  (`5080561` tenía 81 y 172).
- **Mini Súper:** 47 conceptos, $402,567.80, al centavo. Usa datos privados que no
  están en el repositorio; no corre en la CI ni en Windows.
- **Regresión:** las pruebas con que cerraron M1.2.1 y M1.2.2 siguen todas y pasan, con
  los tres ajustes de §6.

**Falta Windows.** M1.2.3 no se ha probado en Windows. Antonio decide cuándo.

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

Ninguno cambia una regla aprobada:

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
- Ver los usos reales de un recurso: M1.3, cuando existan las matrices. Aquí el bloqueo
  se prueba con usos simulados.
- Los porcentuales no muestran importe hasta que se usen en una matriz (M1.3).

## 9. Correcciones tras la auditoría (24/12/2026)

### 9.1 Qué cambió

| Punto | Decisión de Antonio | Cambio |
|---|---|---|
| 1 | Aprobado | El equipo de costo horario se da de alta sin costo (D-079) |
| 2 | Aprobado | Fecha del recurso y fecha del precio son dos datos. Una fecha de precio sin costo se rechaza con su motivo (D-078) |
| 3 | No autorizado todavía | Ninguno. Lo que dice el manual está en el diseño, §3.3 (D-084) |
| 4 | Aprobado como decisión propia | Se documenta y la ficha lo dice junto a la unidad (D-081) |
| 5 | Agregar lo que tenga respaldo | Factor «Estándar» (pág. 76) y «Propietario» (pág. 78). Año y Ubicación actual no se agregan (D-083) |
| 6 | Aprobado | Quitar un precio deja un registro `eliminacion` con el precio que tenía (D-080) |
| 7 | Conservar la regla | Se documenta como regla de NEODAPUS (D-082) |
| 8 | Aprobado | Lo que impide eliminar es haber tenido más de un precio (D-080) |

### 9.2 Formato del archivo

Una sola migración, obra 5 → 6 y biblioteca 1 → 2 (diseño §8.5, D-085).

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
| P-03 | Citas a otra página, frases mal leídas del texto extraído y reglas propias marcadas como de OPUS | Todas comparadas con el PDF original del manual (diseño, revisión 2.6, §0.2 y Anexo C, C30 a C33; D-089) |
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

- **Ceros de obras de M1.1.** Una obra anterior puede traer 0.00 en equipo, auxiliares o
  matrices sin que se haya capturado. El archivo no lo distingue. Ahora se ve $0.00 y no
  se convierte nada.
- **Que un inactivo no se elija para incorporarlo** solo se puede probar cuando existan
  las incorporaciones (M1.2.6, M1.2.7 y M1.3). Hoy el buscador ya lo oculta por omisión.
- **Ficha de matriz:** sin cambios, por decidir (diseño §3.3).

### 10.4 Verificación

En Linux, el 24/12/2026: 368 pruebas pasan (dominio 93, cálculo 26, servicios 83,
persistencia 140, escritorio 26), recorrido 85 de 85, prueba de uso 193 de 193 y Mini
Súper con 47 conceptos y $402,567.80. Formato y Clippy sin avisos. **En Windows no se ha
probado.**
