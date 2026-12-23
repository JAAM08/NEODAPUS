# Entrega M1.2.1 · Modelo de datos, migraciones y tipos de archivo

> **Estado: APROBADA Y CERRADA por Antonio el 23/12/2026** (bitácora D-063).
> Código de cierre: `c494625`. Incluye las correcciones C30, C31 y C32 y el
> conflicto de presupuesto (D-061). Diseño aprobado: `DISEÑO_M1.2.md`,
> revisión 2.4 (`cd446ef`). La siguiente entrega es M1.2.2.

## 1. Resultado

La obra guarda todo lo que M1.2 necesita (esquema 5) y existe el archivo de
biblioteca `.neodapuslib` (esquema 1) con el mismo catálogo. Las obras de los
esquemas 1 a 4 abren con los mismos recursos y el mismo costo directo al
centavo. La interfaz no cambia, salvo las advertencias: todavía no hay pantallas
nuevas ni forma de editar recursos desde el programa (eso llega en M1.2.3).

![Obra de esquema 4 con sus avisos](capturas/39_obra_de_esquema_4_avisos.png)

## 2. Criterios de aceptación (§10), prueba y resultado

Las pruebas están en `crates/neodapus-store/src`; cada una guarda, cierra y
vuelve a abrir el archivo. Resultados de la CI: ver §4.

| Criterio | Prueba | Linux | Windows |
|---|---|---|---|
| **Migración.** Esquemas 1 a 4 con claves repetidas dentro de una naturaleza y entre naturalezas: mismos recursos, mismo costo directo, repeticiones como advertencia y ancla en el id menor | `tests_migration::files_of_every_previous_schema_open_with_the_same_content`, con archivos escritos por el programa de cada versión (`tests/datos`) | Pasa | Pasa |
| Un archivo de esquema 6 se rechaza; una migración que falla no toca el archivo | `tests_migration::a_file_of_a_future_schema_is_rejected`, `::a_migration_that_fails_leaves_the_file_as_it_was` | Pasa | Pasa |
| **Unicidad**, por el dominio y por SQL: cada caso de §8.4.8 | `tests_integrity::keys_are_unique_within_a_kind_by_domain_and_by_sql`, `::inserts_with_a_false_norm_or_a_mark_are_refused`, `::renaming_a_legacy_duplicate_to_a_free_key_drops_its_mark` | Pasa | Pasa |
| Promoción del ancla al eliminar, renombrar o cambiar de naturaleza, con uno, dos y tres heredados; dominio y SQLite coinciden | `tests_integrity::removing_the_anchor_promotes_the_lowest_id_in_sql_and_in_the_domain` | Pasa | Pasa |
| **Guardado en sitio.** Intercambiar dos claves; rotar 3 y 50 | `tests_in_place::two_resources_swap_their_keys`, `::n_resources_rotate_their_keys` | Pasa | Pasa |
| Clave de un heredado y de un ancla | `tests_in_place::keys_of_a_legacy_duplicate_and_of_an_anchor_change` | Pasa | Pasa |
| Recursos con historial, renglones, adjuntos y homologaciones vigentes y revertidas | `tests_in_place::resources_with_history_quotes_files_and_merges_are_updated_in_place` | Pasa | Pasa |
| Lote con altas, cambios, eliminaciones e intercambios | `tests_in_place::one_save_mixes_additions_changes_removals_and_swaps`, `::a_large_series_of_random_edits_always_matches_a_full_save` (480 ediciones) | Pasa | Pasa |
| Después de cada uno: ids y `uid` iguales, cada tabla completa comparada y ninguna clave temporal | `check_file`, en todas las de `tests_in_place` | Pasa | Pasa |
| **Fallo a mitad.** Error después del paso 2 y del 4 (y de los otros cuatro): archivo igual byte por byte y documento con sus cambios sin guardar | `tests_in_place::an_error_halfway_leaves_the_file_as_it_was`, `::a_session_keeps_its_unsaved_changes_when_saving_fails` | Pasa | Pasa |
| Corte del proceso durante el guardado | `tests_recovery::crash_inside_the_in_place_save_keeps_previous_version` (proceso real terminado con `abort()`) | Pasa | Pasa |
| **Historia y eliminación por SQL directo**; la nota sí cambia | `tests_integrity::history_and_merges_are_not_changed_nor_deleted_by_sql` | Pasa | Pasa |
| Eliminar un recurso con solo su registro inicial; **momento de la cascada** (§8.7) | `tests_integrity::the_cascade_runs_when_the_parent_row_is_already_gone` | Pasa | Pasa |
| **Marcas con NULL** | `tests_integrity::inserts_with_a_false_norm_or_a_mark_are_refused` | Pasa | Pasa |
| **Reemplazos** en las 11 tablas protegidas, por id y por cada índice único, con `recursive_triggers` activado y desactivado | `tests_integrity::replace_never_substitutes_a_protected_row` | Pasa | Pasa |
| El código no usa `REPLACE` ni `ON CONFLICT` en tablas protegidas; las conexiones se abren en un solo lugar | `tests_files::the_store_never_replaces_rows_of_protected_tables`, `::connections_are_opened_in_one_place` | Pasa | Pasa |
| **Herramienta externa:** lee todo, no escribe en ninguna de las 19 tablas; desde NEODAPUS sí se elimina | `tests_integrity::a_tool_without_the_function_only_reads` | Pasa | Pasa |
| **Apertura.** Trigger o índice quitado (uno por uno, todos), `code_norm` incoherente, clave temporal | `tests_files::a_file_changed_outside_the_program_is_rejected` | Pasa | Pasa |
| Biblioteca abierta como obra y obra como biblioteca | `tests_files::a_library_is_not_a_project_and_the_other_way_around` | Pasa | Pasa |
| Ida y vuelta sin pérdida de cada tabla con valores límite, en obra y en biblioteca | `tests_files::every_table_of_a_project_survives_with_its_limit_values`, `::a_library_is_created_read_and_saved_in_place` | Pasa | Pasa |
| **Dos sesiones** sobre el mismo archivo (C31): y archivos sin marca (C32): ver §3 | `tests_conflict`, 20 pruebas | Pasa | Pasa |
| **Índice utilizable en cada llave foránea** (C30): ver §3 | `tests_files::every_foreign_key_of_the_catalog_has_an_index`, `::deleting_a_family_uses_the_index_by_parent_and_names_stay_unique` | Pasa | Pasa |
| Mismo catálogo en los dos tipos de archivo (§8.5) | `tests_files::the_catalog_schema_is_the_same_in_both_file_types` | Pasa | Pasa |

**Comprobación pendiente del diseño (§8.7):** SQLite se comporta como se
esperaba. Cuando la cascada borra el registro inicial o los bytes de un adjunto,
la fila padre ya no existe. No hizo falta la variante B.

## 3. Correcciones de la auditoría

### C30 · Índice de `family.parent_id`

Se agregó `CREATE INDEX family_parent ON family (parent_id)`. El índice único
`family_sibling_name` sigue igual: es sobre una expresión, garantiza nombres
únicos entre hermanos y no sirve para buscar hijos. La prueba de índices ya no
tiene la excepción y, además de exigir el índice, revisa con `EXPLAIN QUERY PLAN`
que SQLite lo use en las 23 llaves foráneas de la obra y las 22 de la biblioteca.
Otra prueba comprueba, en el programa que SQLite ejecuta para borrar una familia,
que abre `family_parent`.

### C31 · Datos perdidos entre sesiones

**Causa.** Al guardar sobre un archivo que otra sesión había cambiado, se
comparaba el archivo con el documento. Lo que el documento no conocía parecía
eliminado por el usuario y se borraba. Se reprodujo en `a813442`: un adjunto
agregado por B desaparecía cuando A guardaba.

**Corrección** (`store/src/conflict.rs`). Dentro de la transacción y antes de
escribir se comparan la base de la sesión, el contenido del archivo y el documento.
Si el del archivo no es exactamente el de la base, el guardado se rechaza. La
comparación es del contenido completo, incluidos los bytes de los adjuntos y los
contadores, y no de una lista de tablas. Por eso lo que después se elimina es
siempre algo que la sesión conocía y decidió quitar. No se fusiona nada.

Mensaje, en el caso A: «otra sesión modificó este archivo y esta sesión no
conoce esos cambios (documentos adjuntos: 1 alta). No se escribió nada
y sus cambios siguen aquí, sin guardar. Abra nuevamente el archivo para resolver
el conflicto; si no quiere perder lo suyo, antes guárdelo con otro nombre».

**Otros caminos parecidos que se encontraron y se cerraron:**

| Camino | Antes | Ahora |
|---|---|---|
| Recursos, familias, campos, monedas y fórmulas creados o cambiados por otra sesión, y cambios en el mismo registro | Se borraban o ganaba la última | Conflicto |
| Dos sesiones abren una obra de esquema 1 a 4 y la otra la actualiza al guardar | Se reescribía completa, sin comparar | Conflicto |
| El archivo se sustituyó por otra obra con el mismo nombre | Se reescribía completo | Conflicto |
| La otra sesión guarda entre la lectura del contenido y la de su marca | La sesión tomaba la marca nueva con el contenido viejo | Contenido y marca salen de una sola transacción de lectura |
| «Guardar como» sobre el propio archivo, con la ruta escrita de otra forma | Se trataba como otro archivo | Se reconoce y se compara |
| Biblioteca abierta en dos sesiones | Igual que la obra | Conflicto, también por nombre o descripción |

**Presupuesto (D-061, decisión de Antonio del 23/12/2026).** En `4e2e907` la
comparación solo abarcaba el catálogo: si la otra sesión había cambiado el
presupuesto, la hoja, las versiones o los datos generales, ganaba la última que
guardaba, como en M1.1 (D-033). Ahora también es conflicto, con el mismo
tratamiento. Si la otra sesión guardó sin cambiar nada, no lo es. Al probarlo
apareció un falso conflicto y se corrigió: una versión creada en la sesión tenía
la hora con fracciones de segundo, que el archivo no guarda.

**Pruebas** (`tests_conflict`). En los casos A a D y en los demás del catálogo y
del presupuesto, `assert_doc_conflict` comprueba que el archivo quede igual byte por byte,
que los bytes de cada adjunto sean idénticos, que no haya registros huérfanos, que
la sesión siga con sus cambios (se deshacen, se rehacen y se guardan con otro
nombre) y que al reabrir se pueda seguir trabajando.

| Prueba | Escenario |
|---|---|
| `case_a_an_attachment_added_by_another_session_is_kept` | Caso A |
| `case_b_a_quote_and_its_lines_added_by_another_session_are_kept` | Caso B |
| `case_c_the_attachment_of_a_new_quote_is_kept_with_its_bytes` | Caso C |
| `case_d_a_supplier_with_a_new_attachment_is_not_deleted` | Caso D, con un proveedor libre y con uno que ya tenía cotización y adjunto |
| `any_other_catalog_change_by_another_session_is_kept` | 22 altas, cambios y bajas en las demás tablas |
| `both_sessions_changing_the_same_record_is_a_conflict` | Las dos cambian el mismo registro, o usan el mismo identificador para recursos distintos |
| `two_sessions_that_open_a_file_of_a_previous_schema_do_not_overwrite_each_other` | Obras de esquema 1 a 4 |
| `a_previous_version_of_the_program_saving_meanwhile_is_noticed` | La otra sesión es de una versión de M1.1 |
| `a_file_replaced_by_another_project_is_not_overwritten` | Archivo sustituido o borrado |
| `the_token_of_an_open_file_belongs_to_what_was_read` | Guardado ajeno durante la lectura |
| `two_sessions_on_a_library_do_not_lose_data_either` | Biblioteca |
| `any_change_outside_the_catalog_by_another_session_is_kept` | 25 cambios de presupuesto, hoja, versiones y datos generales, uno junto con el catálogo, y las dos sesiones con el mismo precio (D-061) |
| `a_save_by_another_session_that_changes_nothing_is_not_a_conflict` | Guardado ajeno sin cambios: se guarda normalmente |
| `a_version_created_in_the_session_is_the_one_in_the_file` | Una versión recién creada no parece un cambio ajeno |
| `a_library_without_its_token_is_not_an_empty_file` | C32: biblioteca con cotización y adjunto de otra sesión, sin marca, y sin marca ni identidad |
| `a_project_without_its_main_row_is_not_an_empty_file` | C32: obra sin la fila `project`, luego sin marca y luego sin presupuesto, con el catálogo y los adjuntos todavía ahí |
| `a_project_that_only_lost_its_token_is_compared_and_recovers_it` | C32: obra completa sin marca; se compara y, al guardar, la recupera |
| `a_previous_schema_without_its_main_row_is_not_an_empty_file` | C32: obras de esquema 1 a 4 en las que solo quedan los recursos |
| `a_file_is_blank_only_when_no_table_has_rows` | C32: con filas en una sola tabla, la que sea, el archivo no está vacío; el de cero bytes sí |
| `a_session_saved_twice_keeps_knowing_what_it_wrote` | Una sola sesión nunca recibe un conflicto por lo que ella misma guardó |

Para comprobar que las pruebas detectan la falla se quitó cada corrección por
separado. En `4e2e907`: sin la comparación fallaban 11 de las 13 de entonces (las
otras dos cubren lo que no debe dar conflicto) y sin el índice, las dos de
índices. Ahora, sin la parte del presupuesto fallan cinco: la de los 25 cambios,
la del archivo sustituido, la de la versión anterior del programa y las dos de
M1.1 que se nombran en §5.

Con la regla anterior de C32 fallan tres: la de la biblioteca, la de la obra sin
fila `project` y la de cada tabla.

`two_sessions_on_the_same_file_never_lose_history`, de `a813442`, se sustituyó por
estas: aceptaba que un cambio ajeno en la ficha se perdiera.

### C32 · Un archivo sin marca de guardado se tomaba por vacío

**Causa.** Antes de comparar, `conflict::check` dejaba pasar el guardado si
faltaba `save_token` y el archivo «estaba vacío»; pero una biblioteca siempre se
consideraba vacía, y una obra, con solo faltarle la fila `project`. Después se
borraba el contenido y se escribía el documento de la sesión. Se reprodujo en
`004f0d5` en los dos tipos de archivo: el guardado terminaba sin aviso y los datos
de la otra sesión se perdían.

**Corrección.** Un archivo está vacío solo si ninguna de sus tablas tiene filas, y
se revisa antes de migrar. En cualquier otro caso, falte o no la marca, se compara
el contenido con lo que conoce la sesión. Si es distinto, o si no se puede leer
porque está incompleto, el guardado se rechaza y el archivo queda igual byte por
byte.

**Otros dos caminos que se encontraron y se corrigieron:**

| Camino | Antes | Ahora |
|---|---|---|
| Abrir una biblioteca que perdió la marca, como pide el mensaje de conflicto | «No contiene datos de una biblioteca», aunque los tuviera | Abre con todo; al guardar recupera la marca y conserva su identidad |
| Obra de esquema 1 a 4 con recursos y sin la fila `project` | La migración la trataba como vacía y no pasaba los recursos | Se rechaza y dice que faltan los datos generales |

## 4. Verificación general

**Commit auditado, `a813442078b24778b1c70de51692095b0f682d39`.** Corrida
51113474292 de GitHub Actions, 4 de 4 trabajos correctos: compilación y pruebas de
Windows; formato, Clippy y pruebas de Linux; recorrido de interfaz en Linux; y
prueba del ejecutable real en Windows. 225 pruebas en Linux y 225 en Windows;
recorrido 62 de 62 y prueba de uso 99 de 99 en los dos; ejecutable Release de
Windows compilado.

**Commit con las correcciones, `4e2e9074ccdf602a93c7ca2bd9e4aae6f5a16910`.**
Corrida 51122804788 de GitHub Actions, 4 de 4 trabajos correctos:

| Trabajo | Resultado |
|---|---|
| Formato, Clippy y pruebas (Linux) | 238 pruebas pasan, 0 fallan |
| Compilación y pruebas (Windows) | 238 pruebas pasan, 0 fallan; ejecutable Release compilado |
| Recorrido de la interfaz (Linux) | Recorrido 62 de 62; prueba de uso 99 de 99 |
| Prueba del .exe en Windows | Recorrido 62 de 62; prueba de uso 99 de 99 |

Las 13 pruebas de `tests_conflict` y las dos de índices pasan en los dos sistemas.
El commit que anota estos resultados solo cambia documentación.

**Commit con el conflicto de presupuesto (D-061),
`004f0d594f042bb48c8a3ea542014aecd81cc0e2`.** Corrida 51428142769 de GitHub
Actions, 4 de 4 trabajos correctos: 240 pruebas en Linux y 240 en Windows, ninguna
falla; ejecutable Release compilado; recorrido 62 de 62 y prueba de uso 99 de 99
en Linux y con el .exe en Windows.

**Commit de cierre, con la corrección de C32 (D-062),
`c494625dd68ad5ecce186c64e8c794a59ac3f2f4`.** Corrida 51432074555 de GitHub
Actions, 4 de 4 trabajos correctos:

| Trabajo | Resultado |
|---|---|
| Formato, Clippy y pruebas (Linux) | 245 pruebas pasan, 0 fallan |
| Compilación y pruebas (Windows) | 245 pruebas pasan, 0 fallan; ejecutable Release compilado |
| Recorrido de la interfaz (Linux) | Recorrido 62 de 62; prueba de uso 99 de 99 |
| Prueba del .exe en Windows | Recorrido 62 de 62; prueba de uso 99 de 99 |

El commit que anota el cierre solo cambia documentación.

En el equipo de desarrollo (Linux, 23/12/2026):

- Formato y Clippy con `-D warnings`: sin avisos.
- `cargo test --workspace --locked`: 245 pruebas pasan, ninguna falla (dominio
  71, cálculo 17, servicios 55, persistencia 90, escritorio 12). Las pruebas de
  M1.1 siguen pasando, dos con otro resultado esperado (§5). Otras 3 no corren en esa orden: la ayuda de la prueba del
  corte, que la lanza la propia prueba; una medición de tiempos; y la del Mini
  Súper.
- Recorrido 62 de 62 y prueba de uso 99 de 99 con el ejecutable.
- **Mini Súper:** depende de datos privados que no están en el repositorio. El
  resultado (cuadra al centavo) es de la prueba local en Linux; no corre en la CI
  ni se ha corrido en Windows.
- Con 10,000 recursos (compilación optimizada, medido el 22/12/2026): abrir 0.4 s, guardar un precio
  0.05 s, cambiar las 10,000 claves 0.6 s, eliminar 3,000 0.6 s.

**Rendimiento en Windows: pendiente de medir.** Las pruebas de persistencia de la
corrida 51113474292 duraron 234 s en Windows; las de la 51122804788, 520 s, y las
de la 51428142769, 703 s, por las pruebas agregadas. Es la duración de esa suite, con cientos de archivos y
guardados; no mide un guardado. El tiempo de guardado en una
PC con Windows se mide aparte, en M1.2.9.

## 5. Cambios en pruebas de M1.1

Dos cambiaron de resultado esperado, por la decisión D-061:

- `foreign_change_forces_full_rewrite` exigía que la última sesión reescribiera el
  archivo. Ahora se llama `foreign_change_is_a_conflict` y exige que se rechace,
  que el archivo conserve lo ajeno y la sesión lo suyo.
- `base_from_another_file_is_ignored` guardaba sobre un archivo con la base de otro
  y exigía que se reescribiera completo. Es lo mismo que encontrar otra obra en
  lugar de la que se abrió: ahora exige que se rechace, y que solo sin base
  («Guardar como» sobre otro archivo) se sustituya.

Las demás siguen con las mismas comprobaciones. Cambió la preparación de cuatro que
dañaban el archivo escribiendo en `resource` desde fuera: ahora los triggers lo
impiden, así que primero los quitan y luego los reponen. La de esquema 3 arma su
archivo con las migraciones publicadas en vez de retroceder uno nuevo.

## 6. Huecos del diseño que se resolvieron al programar

Ninguno cambia una regla ni una garantía aprobada. Antonio los confirmó al cerrar
la entrega (23/12/2026, D-063):

1. **Guardar como con claves repetidas heredadas (D-052).** Escribe el archivo
   completo en una transacción, como la migración, y lo verifica antes de
   confirmar.
2. **Dos sesiones sobre el mismo archivo.** D-053 se sustituyó por D-058 con la
   corrección de C31, y D-059 por D-061 (§3).
3. **Costo sin fecha en obras anteriores (D-054).** Recibe la fecha del día, con
   aviso.
4. **Nueve índices más (D-056 y D-060).** Sin ellos, eliminar muchos recursos tardaba
   mucho.
5. **Un archivo con triggers ajenos se rechaza (D-057).**

## 7. Pendientes y limitaciones

- **Programa de M1.1 abierto a la vez.** Si guarda después, sigue con su propia
  regla y reescribe la obra, mientras el archivo sea de esquema 4. Uno ya
  actualizado al esquema 5 lo rechaza.
- **Sin fusión.** Un conflicto se resuelve a mano: guardar lo propio con otro
  nombre, abrir de nuevo el archivo y repetir el cambio.
- **Archivos guardados con el ejecutable de `a813442`.** No tienen el índice nuevo
  y este programa los rechaza al abrir. No afecta a las obras de M1.1.
- **Rendimiento de guardado en Windows:** sin medir (§4).

## 8. Lo que no se puede hacer todavía

- Capturar, editar o eliminar recursos desde la interfaz: M1.2.3.
- Evaluar fórmulas de costo y capturar las tres monedas: M1.2.2.
- Crear o abrir una biblioteca desde la interfaz: M1.2.6. El archivo ya se crea,
  se lee y se guarda desde el código.
