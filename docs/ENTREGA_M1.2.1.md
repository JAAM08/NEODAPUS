# Entrega M1.2.1 · Modelo de datos, migraciones y tipos de archivo

> **Estado: lista para la revisión de Antonio. No está cerrada.** Diseño
> aprobado: `DISEÑO_M1.2.md`, revisión 2.4 (`cd446ef`). M1.2.2 no está iniciada.

## 1. Resultado

La obra guarda todo lo que M1.2 necesita (esquema 5) y existe el archivo de
biblioteca `.neodapuslib` (esquema 1) con el mismo catálogo. Las obras de los
esquemas 1 a 4 abren con los mismos recursos y el mismo costo directo al
centavo. La interfaz no cambia, salvo las advertencias: todavía no hay pantallas
nuevas ni forma de editar recursos desde el programa (eso llega en M1.2.3).

![Obra de esquema 4 con sus avisos](capturas/39_obra_de_esquema_4_avisos.png)

## 2. Criterios de aceptación (§10), prueba y resultado

Las pruebas están en `crates/neodapus-store/src`; cada una guarda, cierra y
vuelve a abrir el archivo. Los
resultados son de la corrida 51113474292 de GitHub Actions (22/12/2026), sobre
`a813442`; en Linux también se corrieron en el equipo de desarrollo.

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
| Mismo catálogo en los dos tipos de archivo (§8.5) | `tests_files::the_catalog_schema_is_the_same_in_both_file_types` | Pasa | Pasa |

**Comprobación pendiente del diseño (§8.7):** SQLite se comporta como se
esperaba. Cuando la cascada borra el registro inicial o los bytes de un adjunto,
la fila padre ya no existe. No hizo falta la variante B.

## 3. Verificación general (22/12/2026)

- Formato y Clippy con `-D warnings`: sin avisos.
- `cargo test --workspace --locked`: 225 pruebas pasan, ninguna falla (dominio
  71, cálculo 17, servicios 55, persistencia 70, escritorio 12). Al cierre de
  M1.1 eran 158. Otras 3 no corren en esa orden: la ayuda de la prueba del corte,
  que la lanza la propia prueba; una medición de tiempos; y la del Mini Súper.
- Aceptación del Mini Súper con los datos privados: pasa, cuadra al centavo igual
  que al cierre de M1.1.
- Recorrido automático 62 de 62 y prueba de uso 99 de 99 con el ejecutable. Las
  capturas nuevas se compararon con las del repositorio: solo cambian las horas,
  los tamaños de archivo y la posición de la hoja en la 38, así que se conservan
  las que había y se agrega la 39.
- **CI (corrida 51113474292, `a813442`): 4 de 4 trabajos en verde.** Las mismas
  225 pruebas pasan en Linux y en Windows; recorrido 62 de 62 y prueba de uso
  99 de 99 en Linux y con el ejecutable Release de Windows.
- **Solo en Linux:** la aceptación del Mini Súper (sus datos no están en el
  repositorio), la medición de tiempos y la captura 39.
- **Tiempo en Windows:** las pruebas de archivos tardan 234 s en la CI; en Linux,
  9 s. Son cientos de guardados pequeños y ninguna falla. No se midió cuánto tarda
  un guardado normal en un equipo con Windows; el rendimiento se revisa en M1.2.9.

Con 10,000 recursos (compilación optimizada, equipo de desarrollo): abrir 0.4 s,
guardar un precio 0.05 s, cambiar las 10,000 claves 0.6 s, eliminar 3,000 0.6 s.

## 4. Cambios en pruebas de M1.1

Siguen todas, con las mismas comprobaciones. Cambió la preparación de cuatro que
dañaban el archivo escribiendo en `resource` desde fuera: ahora los triggers lo
impiden, así que primero los quitan y luego los reponen. La de esquema 3 arma su
archivo con las migraciones publicadas en vez de retroceder uno nuevo.

## 5. Huecos del diseño que se resolvieron al programar

Ninguno cambia una regla ni una garantía aprobada. Para confirmar en la revisión:

1. **Guardar como con claves repetidas heredadas (D-052).** Escribe el archivo
   completo en una transacción, como la migración, y lo verifica antes de
   confirmar.
2. **Dos sesiones sobre el mismo archivo (D-053).** Si la otra registró precios
   u homologaciones que esta no conoce, no guarda y pide usar otro nombre.
3. **Costo sin fecha en obras anteriores (D-054).** Recibe la fecha del día, con
   aviso.
4. **Ocho índices más (D-056).** Sin ellos, eliminar muchos recursos tardaba
   mucho.
5. **Un archivo con triggers ajenos se rechaza (D-057).**

## 6. Lo que no se puede hacer todavía

- Capturar, editar o eliminar recursos desde la interfaz: M1.2.3.
- Evaluar fórmulas de costo y capturar las tres monedas: M1.2.2.
- Crear o abrir una biblioteca desde la interfaz: M1.2.6. El archivo ya se crea,
  se lee y se guarda desde el código.
