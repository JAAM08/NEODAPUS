# Cierre de M1.2.3 · Auditoría final

> Encargo de Antonio del 24/12/2026, 14:23 UTC. M1.2.4 no se inició. Las horas están en UTC.
> **Dictamen: §10.** A las 15:22 y 15:24 autorizó llevarla a `main` si todo pasa y eliminar después
> la rama de revisión. Este informe se escribió antes de hacerlo.
>
> **Después de este informe:** llegó a `main` en `1853eac` y Antonio la dio por cerrada a las 18:10
> (bitácora D-113). Donde dice que falta su cierre, ya no falta.
>
> Dos sesiones distintas hicieron este trabajo. La **de desarrollo** escribió el programa y este
> informe. La **de auditoría** no escribió el programa y solo leyó. Cada resultado dice de quién es.

## 1. HEAD y commits revisados

| Qué | Commit |
|---|---|
| `main`, hasta entregar este informe | `bc88c82`, sin cambios |
| `revision/m1.2.3` al empezar | `61b2195`, igual en GitHub y en el equipo; árbol limpio, sin cambios ajenos |
| Corrección de la precisión decimal | `a5e5820` (código) y `a1bec19` (documentos) |
| Posteriores a `a1bec19` | `28e7506`: D-100, etapas confirmadas y dos precisiones. `61b2195`: la auditoría a fondo en PDF y Word. Los dos son solo de documentos; se comprobó con el diff |
| Commits de esta auditoría | `5997271` (N-01), `fdacccd` y `b374ad0` (documentos), `8368e92` (F-01 a F-06, F-24, F-25 y T-01), `87a32b4` (documentos), `94bae55` (N-02, N-03 y N-04), `0fedafc` (un detalle de estilo y documentos), `1f034e7` (N-10 a N-12) |
| **Commit probado en Linux y en Windows** | **`1f034e7`** (`1f034e72ca9818b4a66e267869c57c5720d2d2af`) |

El commit que agrega los resultados de las pruebas a este informe es posterior al probado. Entre los
dos solo cambian archivos de `docs/`: `git diff --stat 1f034e7..HEAD`.

## 2. Archivos modificados y motivo

| Archivo | Motivo |
|---|---|
| `neodapus-app/src/views.rs` | N-01: tres textos de ayuda que hablaban de M1.0 como etapa vigente, y la prueba que lo vigila |
| `neodapus-store/src/tests_history_delete.rs` | Una prueba más: un borrado rechazado no elimina nada y conserva la transacción |
| `DISEÑO_M1.2.md`, revisiones 2.10 a 2.12 | El encabezado decía que M1.2 no había empezado y que el esquema era el 4; §1 y DP‑15 no decían «más de un precio»; numeración repetida en el Anexo C (F-15 y F-16); el manual sí dice que la clave es única (F-26); dos detalles con su entrega (D-110) |
| `ENTREGA_M1.2.3.md` | Estado de N-01, decisión final sobre la matriz, §13 y resultados finales |
| `BITACORA.md` | D-101 a D-112. D-085 aclara que habla de la fecha del recurso (F-17) |
| `ROADMAP_M1.md` | Por qué cada pendiente no es de M1.2.3; A-01 y A-02. Textos atrasados de M1.0 y del cierre de M1 (F-17) |
| `README.md`, `UI_UX_M1.md` y 21 capturas | Cifras y capturas atrasadas (F-14 y F-17) y lo que cambió en la ventana |

Por las correcciones que Antonio autorizó durante la auditoría («Sí, corrígelas», 14:33 y 14:54, y su decisión de las 15:41):

| Archivos | Motivo |
|---|---|
| `neodapus-desktop`: `app.rs`, `state.rs`, `widgets.rs`, `dialogs/`, `views/` y `shell/` | F-01 a F-06, F-24, F-25, N-02, N-03 y N-10 a N-12 (§5 y §6). `drafts.rs` es nuevo: lo que falta aplicar |
| `neodapus-domain`: `money.rs` y `currency.rs` | F-05: el formato recibe el criterio de redondeo. El cálculo no se toca |
| `neodapus-app`: `lib.rs` y `library.rs` | F-05 y F-06: el criterio de cada obra en «Obras en carpeta» y la ruta del menú de monedas |
| `neodapus-store`: `migrations.rs` y `sqlite.rs` | F-06: el texto de tres avisos. Ni el esquema ni lo que hace la migración |
| `usage.rs`, `screenshot.rs` y `script.rs`, y las pruebas de `neodapus-store` | Las pruebas de cada corrección y T-01 |

## 3. Auditoría documental

Se contrastaron la entrega, el diseño, la bitácora, el plan, la auditoría a fondo, el código y las
pruebas.

| Tema | Resultado |
|---|---|
| Precisión decimal de `resource_protect_delete` | Coinciden. El SQL del diseño §8.4.5 es el del programa |
| Migraciones 6 → 7 y 2 → 3 | Coinciden. Son la segunda migración de M1.2.3, aceptada en D-100 |
| Compatibilidad entre versiones | Coincide: abrir no modifica; se actualiza al guardar; un programa anterior no abre el archivo actualizado ni lo toca |
| H-15 y el salario base | Coinciden. El aviso no está a la vista en las listas (§3.2) |
| D-093, D-094, D-095 y D-096 | Coinciden y el programa las cumple |
| Los siete pendientes y sus etapas | Coinciden. Faltaba decir por qué no son de M1.2.3; ya lo dice el plan |
| Estado de M1.2.3 | Abierta en los cuatro documentos |

Las diferencias encontradas eran de texto, ninguna de reglas, y están corregidas (§2).

### 3.1 N-01, textos de ayuda

| Vista | Decía | Dice |
|---|---|---|
| Todos los insumos | «En M1.0 solo consulta, filtro y orden» | Lo que se puede hacer: consultar, filtrar, agregar, abrir la ficha, desactivar y eliminar |
| Los ocho catálogos | Lo mismo, y daba por hechas las familias y las cotizaciones | Agregar, editar en la ficha o en la celda, desactivar, eliminar, filtrar y ordenar; el historial está en la ficha |
| Presupuesto | «En M1.0 el precio unitario se captura» | «Hoy el precio unitario se captura; en M1.3 vendrá de su matriz» |

El tercero no estaba en el hallazgo original. No queda en la interfaz otro texto que hable de M1.0
como etapa vigente. El nombre de la etapa que muestra la barra del programa, «M1.1», es otro hallazgo
(F-13): se cambia al cerrar.

### 3.2 H-15, salario base

| Lugar | Aviso |
|---|---|
| Ficha, pestaña Precio | A la vista, debajo del costo final |
| Ficha, pestaña Datos del tipo | A la vista: el factor y el salario real se calculan en M1.4 |
| Prueba de fórmulas | A la vista |
| Catálogo de mano de obra, Todos los insumos y Explosión | Solo al pasar el ratón por el encabezado del costo final |

**¿Se puede confundir con el salario real?** En la ficha, no. En las listas, sí: la columna dice
«Costo final» y el aviso no se ve si no se pasa el ratón. Ningún cálculo usa todavía ese costo, así
que hoy no altera un presupuesto.

**Mejora propuesta, sin aplicar:** en el catálogo de mano de obra, un renglón fijo sobre la lista con
el mismo aviso de la ficha, como el que ya tiene la Explosión. Son unas líneas de texto, sin tocar
cálculos ni columnas.

### 3.3 Alcance aprobado, punto por punto

El alcance es el del diseño, §10. Las pruebas automáticas dicen su `crate`; «uso» es un paso de la
prueba de uso, con teclado y ratón. **La auditoría hizo su propio cotejo, también en la ventana, y su
conclusión es la misma: el alcance está completo y no falta ninguna función.** Comprobó además que las
decisiones de Antonio están aplicadas.

| Punto del alcance | Dónde está | Qué lo demuestra |
|---|---|---|
| Ficha con subtipos, costos, fórmulas e índices | `desktop/dialogs/resource.rs`; `app/resources.rs`, `ResourceForm` | Uso u48 a u53; recorrido 46 a 50 y 55 a 58 |
| Alta, edición y baja de las ocho naturalezas y sus subtipos; persiste al cerrar y abrir | `domain/form.rs`; `app/resources.rs` | store `every_kind_and_subkind_is_created_edited_and_removed_and_stays_after_reopening`; uso u57 |
| Alta desde la vista y desde Todos | `desktop/app.rs`; `desktop/views/grouped.rs` | Uso u49 y u51 |
| Edición en celda | `app/resources.rs`, `set_cell`; `desktop/views/catalog.rs` | Uso u54 y u55 |
| Registro inicial del historial, y uno por cada cambio de precio | `domain/catalog.rs` | domain `every_kind_and_subkind_is_created_with_its_initial_record` y `an_edit_changes_everything_or_nothing_and_records_the_price_with_the_new_formulas` |
| Estados activo e inactivo; el inactivo no sale en el buscador por omisión | `app/resources.rs`, `set_active` | app `states_change_nothing_but_the_state`; uso u60 y u71 a u74 |
| Conversión de tipo | `domain/form.rs`, `converted`; `domain/catalog.rs`, `convert_resource` | domain `conversion_drops_only_what_the_target_cannot_have`; uso u61 |
| Material, mano de obra y equipo `001` coexisten | `domain/catalog.rs`; índice único por naturaleza en `store/catalog_schema.rs` | store `the_same_code_lives_once_in_each_kind` |
| Un segundo `001`, ` 001 ` o con otro acento se rechaza en alta, celda, ficha y renombre, también con repetidos heredados | `domain/form.rs`, `resource_problems` | app `a_repeated_code_is_refused_in_the_form_the_cell_the_rename_and_the_conversion`; store `files_with_inherited_repetitions_do_not_accept_another_one`; uso u50, u55 y u62 |
| Con un solo precio se elimina; con otro precio, cotización o adjunto se desactiva; con un uso simulado se bloquea | `app/resources.rs`, `removal_plan`; `resource_protect_delete` en `store/catalog_schema.rs` | store `a_removal_that_the_file_protects_deactivates_and_a_use_blocks_it`; app `a_mixed_removal_deletes_deactivates_and_blocks_in_one_command`; uso u58, u59, u78 y u79 |
| Todo se deshace | Comandos de `app/resources.rs` | app `everything_undoes_and_redoes_step_by_step`; store `undo_works_the_same_before_and_after_saving_and_the_file_keeps_what_happened`; uso u56, u63, u64 y u69 |
| Una sola validación para la ficha y la celda | `domain/form.rs`, `resource_problems` | app `a_repeated_code_is_refused_in_the_form_the_cell_the_rename_and_the_conversion` |

**Lo que el diseño menciona en la ficha o la celda y llega después,** dicho desde la primera entrega
(`ENTREGA_M1.2.3.md` §7 y §8). Solo el primero aparece en un criterio de M1.2.3: el programa bloquea
el recurso en uso y ofrece desactivarlo; reemplazarlo necesita la homologación.

| Punto | Etapa |
|---|---|
| Reemplazar un recurso en uso por otro: el botón se ve, apagado | M1.2.7, homologación |
| Crear familias y proveedores: la ficha solo elige los que ya existan | M1.2.4 y M1.2.5 (H-16) |
| Editar la nota de un registro del historial y ver sus parámetros (A-02) | M1.2.5, decidido por Antonio (D-110) |
| Índices 1 a 6 en las listas (A-01) | M1.2.4, decidido por Antonio (D-110) |
| Campos personalizados en celda | M1.2.8 |
| Pestañas Campos y Adjuntos | M1.2.8 |

## 4. Auditoría técnica

### 4.1 Precisión decimal, por la sesión de desarrollo

Además de las pruebas del repositorio se usó un programa aparte, en Python, sin código de NEODAPUS:
inserta historiales en el archivo por SQL, borra el recurso y compara la respuesta con su propia
aritmética decimal.

| Archivo | Historiales al azar | Diferencias |
|---|---|---|
| Obra, esquema 7 | 20,000 | 0 |
| Biblioteca, esquema 3 | 20,000 | 0 |
| Obra 6 y biblioteca 2, con la protección anterior | 20,000 cada una | 2 en cada una, y 4 de los 15 casos fijos: es la falla que se corrigió, y muestra que el método la detecta |

| Caso pedido | Quién lo demuestra |
|---|---|
| Representaciones equivalentes | Python, y `the_sql_form_of_a_decimal_is_the_same_only_for_the_same_number`, que compara más de 600 números contra `Decimal` |
| Negativos y cero | Los mismos dos. `-5` y `5` son distintos; `-5` y `-5.00`, iguales; `-0` y `0`, iguales. El programa no admite costos negativos |
| Nulo frente a cero | Python, y `a_direct_delete_compares_the_prices_with_all_their_decimals`. Son distintos |
| Decimales significativos | Los mismos, hasta 28 cifras |
| Nacional y extranjero | Los mismos, por separado y juntos |
| Fechas diferentes | Los mismos: otra fecha es otro precio |
| `DELETE` directo por SQL | Todas borran por SQL, sin pasar por el dominio |
| Obra y biblioteca | Todas corren en los dos tipos de archivo |
| Archivos existentes | `a_file_with_the_previous_protection_receives_the_exact_one_when_saved`, con archivos que escribió `c1e5617` |
| Transacciones y errores | `a_refused_delete_removes_nothing_and_keeps_the_transaction` (nueva), `an_update_from_schema_6_is_all_or_nothing` y Python |
| Conexión sin las funciones del programa | `every_connection_finds_the_protection` y Python: puede leer, y no puede eliminar ningún recurso, tenga o no historial |

**¿Las pruebas dependen del mismo código que revisan?** No. Los resultados esperados de los trece
historiales están escritos a mano, la forma única se compara contra otra biblioteca de decimales y el
programa de Python no usa nada de NEODAPUS. Faltaba comprobar una sentencia que alcanza a varios
recursos dentro de una transacción; se agregó.

No se encontró ningún defecto en la corrección. Las migraciones que ya existían, obra 1 a 7 y biblioteca
1 a 3, no se tocaron.

### 4.2 Revisión independiente y funciones del manual, por la sesión de auditoría

**Protección del historial.** Se revisó sobre el código de `a5e5820`, con otro programa y otros casos:
54,243 historiales en nueve archivos (una obra nueva, las obras 1 a 6 y las bibliotecas 1 y 2, ya
actualizadas), sin ninguna diferencia. Sobre los archivos sin actualizar falló justo en los casos de la
precisión. Además:

| Situación | Resultado |
|---|---|
| `INSERT OR REPLACE`, `UPDATE OR REPLACE`, cambio del id, borrado de registros, sin llaves foráneas | Todo rechazado |
| 120 cortes del programa a media escritura y 240 al actualizar un archivo anterior | Siempre quedó la versión anterior o la nueva, completas |
| Archivo ocupado y disco lleno | Avisa, no daña el archivo y conserva los cambios sin guardar |

**Pruebas del repositorio.** Alteró la protección de 14 formas. Las pruebas notaron 12. Una no tiene
efecto. La otra, confundir el costo nacional con el extranjero, no la notaba ninguna: es T-01, y ya
hay una prueba. Su conclusión es que las pruebas demuestran lo que declaran y no dependen de la lógica
que verifican.

**Funciones del manual.** Comparó 17 funciones de M1.2.3 y 24 de otras etapas. Las de M1.2.3 están
todas; donde NEODAPUS se comporta distinto quedó clasificado. Salieron F-24, F-25, F-26 y seis funciones sin etapa
(§9).

**Las correcciones.** La auditoría revisó cada versión del código, en una copia y usando la ventana, y quitó las
correcciones para comprobar que las pruebas lo notan:

| Código | Qué revisó | Conclusión |
|---|---|---|
| `8368e92` | F-01 a F-06, F-24, F-25, T-01 y el alcance completo de M1.2.3 | Todas resueltas, sin regresiones; no falta ninguna función. Encontró N-02 a N-05 |
| `94bae55` | N-02, N-03 y N-04 | El aviso al cerrar funciona. Encontró N-10 y N-11, y pidió corregirlas antes de `main` |
| `1f034e7` | N-10, N-11 y N-12 | Corregidas; nada bloquea. Dejó dos observaciones, O-1 y O-2 (§9.2) |

## 5. Hallazgos nuevos

| Id | Hallazgo | Severidad | Quién | Estado |
|---|---|---|---|---|
| F-24 | El doble clic en un catálogo del Explorador abría el de abajo | Media | Auditoría | Corregido (D-107) |
| F-25 | En un catálogo, Vista › Columnas abría las columnas del presupuesto | Baja | Auditoría | Corregido (D-107) |
| F-26 | El diseño decía que el manual no habla de claves únicas; la pág. 253 lo dice | Baja, documento | Auditoría | Corregido; la regla no cambió |
| T-01 | Ninguna prueba revisaba el mismo importe pasado de costo nacional a extranjero | Baja, prueba | Auditoría | Prueba agregada; el programa ya lo hacía bien |
| N-02 | Al cerrar se perdía sin aviso lo escrito y no aplicado en las notas del renglón, en las fórmulas generales y en Parámetros del proyecto. Existía desde M1.1 y M1.2.2 | Media | Desarrollo y auditoría | Corregido (D-108). Uso u107 a u121 |
| N-03 | A 1366 × 768 las pestañas del panel inferior quedaban tapadas. Existía desde M1.0 | Media | Auditoría | Corregido (D-109). Uso u104 a u106 |
| N-04 | F-01 no tenía prueba propia en las notas ni en las fórmulas generales | Baja, prueba | Auditoría | Agregadas: uso u102 y u103 |
| N-10 | Después de ver Validación sin observaciones, o Detalle sin renglón, el panel inferior se encogía y Notas quedaba sin espacio | Media | Auditoría, sobre `94bae55` | Corregido (D-112). Uso u124 |
| N-11 | Con cambios sin guardar, un doble clic en «Descartar» contestaba también «No guardar» y se perdían | Media | Auditoría, sobre `94bae55` | Corregido (D-112). Uso u122 y u123 |
| N-12 | El aviso al guardar se cortaba antes de decir qué falta aplicar | Baja | Auditoría, sobre `94bae55` | Corregido (D-112). Uso u117 |
| N-05 | Ctrl+Enter en la ficha se toma como Enter si la tecla Ctrl se suelta en el mismo instante: guarda y no abre la siguiente. Con una pulsación normal funciona y no se pierde nada | Baja | Auditoría | Sin corregir. Propuesta: M1.2.4 |

N-02 y N-03 se corrigieron porque Antonio pidió resolverlos antes de `main` (15:41). Ninguno afecta los
datos guardados ni los cálculos.

**Cómo queda N-02.** Al cerrar el programa, o al cerrar o cambiar de obra, se nombra lo que falta aplicar y
se elige: aplicar, descartar o cancelar. Si un dato no es válido no se aplica nada, no se cierra y se dice
cuál es. Guardar avisa lo que quedó fuera, y la barra de estado dice «Cambios sin aplicar» en lugar de
«Guardado». **Queda igual que antes:** ir a otro renglón o a otra fórmula sustituye lo escrito sin preguntar
(N-06, al inicio de M1.2.4 por decisión de Antonio, D-111). Ver también §9.2.

**N-10 a N-12** aparecieron al revisar las correcciones de N-02 y N-03, antes de llegar a `main`. El reporte
de la auditoría las llama N-06, N-07 y N-08; aquí llevan otro número porque N-06 ya era el de D-111.

## 6. Estado de los hallazgos anteriores

### 6.1 Auditoría a fondo (F) y N-01

| Id | Hallazgo | Estado | Prueba o motivo |
|---|---|---|---|
| F-01 | Ctrl+Z traía el texto de otro dato | Corregido, D-102 | Uso u80 a u82, u102 y u103; `a_text_box_that_changes_owner_forgets_what_was_typed_before` |
| F-02 | Guardar o cerrar dejaba fuera la celda abierta | Corregido, D-103 | Uso u82 a u86 |
| F-03 | Las acciones alcanzaban recursos ocultos | Corregido, D-104 | Uso u87 y u88 |
| F-04 | La lista de atajos no cabía en 1366 × 768 ni cerraba con Esc | Corregido, D-106 | Recorrido 59; uso u89 y u90 |
| F-05 | Los importes no seguían el criterio de redondeo | Corregido, D-105 | `the_format_follows_the_rounding_rule_of_the_project`, `costs_are_shown_with_the_rounding_rule_of_the_project` |
| F-06 | Avisos con menús que no existen | Corregido, D-106 | `the_path_to_the_currencies_is_the_one_in_the_menus` y dos pruebas de `store` ampliadas |
| F-07 | El orden separa mayúsculas y acentos, y pone MAT-10 antes que MAT-2 | Sin corregir | Propuesta: M1.2.4 |
| F-08 | Se corta el aviso de que otra sesión cambió el archivo | Sin corregir | Propuesta: al iniciar M1.2.4. No se pierden datos |
| F-09 | El historial muestra igual dos precios que difieren en más decimales | Sin corregir | Propuesta: M1.2.5 |
| F-10 | Se aceptan años imposibles sin aviso | Sin corregir | Propuesta: M1.2.4 |
| F-11 y F-12 | Insignia «M1.2» y «Fecha de costo» en Todos los insumos | Sin corregir | Propuesta: M1.2.4, que rehace esa vista |
| F-13 | El programa se presenta como «M1.1» | Sin corregir | Se decide al cerrar: cambia la versión que se anota en los archivos |
| F-14 a F-17 | Documentos y capturas atrasados | Corregidos | §2 |
| F-18, F-20 y F-21 | Detalles y nombres en las listas | Sin corregir | Propuesta: M1.2.4 |
| F-19 | El costo horario se puede capturar y en el manual aparece en gris | Sin corregir | Propuesta: M1.5, con el análisis |
| F-22 | Orden distinto de los botones en las ventanas | Sin corregir | Propuesta: cuando se revise la interfaz |
| F-23 | Texto del importe máximo, caracteres de control en la descripción e inactivos en la explosión | Sin corregir | Propuesta: M1.2.4; la explosión, M1.3 |
| N-01 | Ayudas que hablaban de M1.0 | Corregido, D-101 | `the_help_of_a_view_never_names_a_finished_stage` |

F-07 a F-13 y F-18 a F-23 no entraron porque la autorización fue para F-01 a F-06, F-24, F-25, T-01,
N-02 y N-03. Cada prueba nueva se corrió también sin su corrección, en una copia, y falló. En F-02 y N-02
la falla es que el programa se cierra sin preguntar y la prueba no termina.

### 6.2 Primera auditoría (H) y pendientes (P)

| Id | Estado |
|---|---|
| P-01, P-02 y P-03 | Corregidos en `3a52b6a` (D-087 a D-089) |
| H-10, H-12, H-13, H-15, H-16, H-17 y H-19 | Pasan a su etapa (§9). H-15 tiene además el aviso de D-098 |
| Los demás H | Corregidos o decididos antes de esta auditoría: `ENTREGA_M1.2.3.md` §9 a §12 |

## 7. Pruebas

### 7.1 El commit de cierre

Linux y Windows corrieron sobre **el mismo commit, `1f034e7`**, en GitHub Actions:
[corrida 51631597895](https://github.com/JAAM08/NEODAPUS/actions/runs/51631597895).

| Trabajo | Qué corrió | Resultado |
|---|---|---|
| [Linux: formato, Clippy y pruebas](https://github.com/JAAM08/NEODAPUS/actions/runs/51631597895/job/159592007610) | Clippy 1.101 con `-D warnings`; suite completa | Sin avisos; 387 pasan, 0 fallan |
| [Linux: recorrido de la interfaz](https://github.com/JAAM08/NEODAPUS/actions/runs/51631597895/job/159594960979) | Recorrido y prueba de uso en una pantalla virtual | 87 de 87 y 259 de 259 |
| [Windows: compilación y pruebas](https://github.com/JAAM08/NEODAPUS/actions/runs/51631597895/job/159592008504) | Suite completa y ejecutable Release | 387 pasan, 0 fallan |
| [Windows: prueba del `.exe`](https://github.com/JAAM08/NEODAPUS/actions/runs/51631597895/job/159601245114) | Recorrido y prueba de uso con ese ejecutable | 87 de 87 y 259 de 259 |

Por crate, en los dos sistemas: dominio 96, cálculo 26, servicios 84, persistencia 150 y escritorio 31. Las
listas de comprobaciones del recorrido y de la prueba de uso son iguales en Linux y en Windows.

En el equipo de desarrollo pasó lo mismo en Linux, y además el presupuesto real de aceptación, que cuadra al
centavo. Esa prueba no corre en GitHub porque sus datos son privados.

### 7.2 Corridas anteriores, que no cuentan para el cierre

| Corrida | Commit | Qué pasó |
|---|---|---|
| [51623929135](https://github.com/JAAM08/NEODAPUS/actions/runs/51623929135) | `94bae55` | Windows completo pasó. Linux se detuvo en Clippy: GitHub empezó a usar Rust 1.101 y marcó una referencia de más. No era una falla del programa |
| [51624896667](https://github.com/JAAM08/NEODAPUS/actions/runs/51624896667) | `0fedafc` | Cancelada, porque la auditoría encontró N-10 y N-11 |

### 7.3 Lo que no se probó

- En Windows, los diálogos de archivo del sistema y pegar desde Excel abierto. Las pruebas usan la ruta que
  daría el diálogo y un bloque con el formato de Excel. Falta hacerlo a mano.
- El aviso «Solo se aplicó una parte» (O-2). No se encontró cómo provocarlo.
- En GitHub la ventana se dibuja por software; no se probó con una tarjeta de video.

## 8. Compatibilidad y migraciones

| Caso | Resultado | Prueba |
|---|---|---|
| Obras de esquema 1 a 6 y bibliotecas 1 y 2 | Abren con el mismo contenido y se actualizan al guardar | `files_of_every_schema_reach_the_current_one_in_one_step`, `files_of_every_previous_schema_open_with_the_same_content` y la de `c1e5617` |
| Abrir | No modifica el archivo | Las mismas, byte por byte |
| Actualización interrumpida | El archivo queda como estaba | `an_interrupted_update_leaves_the_file_exactly_as_it_was`, `an_update_from_schema_6_is_all_or_nothing` |
| Archivo alterado fuera del programa | Se rechaza y no se toca | `a_file_altered_outside_the_program_is_refused_and_not_touched` |
| Programa anterior con un archivo actualizado | Avisa que es de una versión más reciente y no lo toca | A mano en Linux, con el código de `c1e5617`, el 24/12/2026 |
| Ceros de M1.1 (D-093) | Siguen en $0.00 | `an_inherited_zero_cost_stays_a_zero_when_opening_editing_and_saving`, `an_inherited_zero_is_shown_as_zero` |

El formato del archivo no cambió en esta auditoría: obra 7 y biblioteca 3.

## 9. Lo que pasa a otras etapas

Descripción, evidencia, criterio completo, dependencias y motivo están en `ROADMAP_M1.md`, «Pendientes
registrados en M1.2.3». No cambió ninguna asignación; N-06, A-01 y A-02 son nuevas (D-110 y D-111).

| Id | Pendiente | Etapa | Criterio de aceptación, en breve | Por qué no es de M1.2.3 |
|---|---|---|---|---|
| H-10 | Las listas no dicen qué recurso es compuesto | M1.2.4 | Columna C con los signos del manual, que se ordena y se filtra sin cambiar costos | Las columnas y los filtros son de M1.2.4 |
| H-12 | Unidad porcentual desde la celda | M1.2.4 | La celda ofrece abrir la ficha con la unidad nueva; nada se borra sin confirmar | Ya se puede en la ficha; comparte la regla del pegado, de M1.2.4 |
| H-13 | Peso en mano de obra y en fletes | M1.3 | La ficha no lo pide, conserva el que ya exista y la explosión no lo suma | El peso no entra en ningún cálculo hasta la explosión |
| H-15 | Salario real y FASAR | M1.4 | Salario base × FASAR, con los cuatro valores a la vista y en el historial; se quitan los avisos | Necesita el motor de mano de obra |
| H-16 | Familias y proveedores | M1.2.4 y M1.2.5 | Cada catálogo completo; con una lista vacía, la ficha dice cómo crear el primero | Cada catálogo tiene su entrega |
| H-17 | Cantidad por expresión | M1.3 | La cantidad del desglose sale de una expresión, se recalcula y se conserva | La cantidad vive en la matriz |
| H-19 | Unidad sugerida | M1.2.4 | Solo en un alta con la unidad vacía; nunca se guarda sola | Ningún criterio de M1.2.3 la pide |
| D-095 | Ficha de matriz, pág. 82 | M1.3 | Antonio decide con la captura de OPUS que falta | Falta la evidencia; la ficha no cambió |
| N-06 | Nota o fórmula que se pierde al pasar a otra sin aplicarla | Inicio de M1.2.4 (D-111) | Se puede aplicar, descartar o quedarse; con un dato inválido incluido | Es anterior a esta entrega y no daña lo guardado; lo decidió Antonio |
| A-01 | Índices 1 a 6 en las listas | M1.2.4 | Columnas de los ocho catálogos con la misma regla de la ficha; mostrarlas no cambia costos | Depende de las columnas configurables; ya se capturan en la ficha |
| A-02 | Editar la nota del historial y ver sus parámetros | M1.2.5 | La nota se edita y se deshace; el precio no. De cada registro se ven factores, fórmulas e índices | El historial con sus factores es el alcance de M1.2.5 |

### 9.1 Funciones del manual sin etapa

Las encontró la auditoría. Ninguna es del alcance aprobado de M1.2.3. **La etapa es una propuesta;
decide Antonio,** y hasta entonces no están en el plan.

| Id | Función | Pág. | Etapa propuesta | Criterio propuesto |
|---|---|---|---|---|
| S-01 | Arrastrar un recurso dentro de su lista para copiarlo con clave consecutiva | 253 | M1.2.4 | La copia es un recurso nuevo, con otra clave y su propio historial |
| S-02 | Columnas «Factor de demanda» y «Salario tabulado» en mano de obra | 10 | M1.4 | Se capturan y se ven con el motor de FASAR |
| S-03 | Editar en la lista de equipo las variables del costo horario | 10 | M1.5 | Un cambio en la lista da el mismo resultado que en el análisis |
| S-04 | Formato de las columnas de una vista, y guardar varias vistas | 33 a 35 y 39 | M1.2.4: precisar qué entra | El diseño de M1.2.4 dice qué propiedades se configuran y cuáles no |
| S-05 | Filtros con Y / O, «está entre», «comienza con»; ordenar por varias columnas | 69 y 70 | M1.2.4: precisar qué entra | El diseño de M1.2.4 dice qué condiciones se admiten |
| S-06 | Vínculo vivo entre una celda de Excel y un dato | 122 a 125 | M1.9 o fuera de alcance | Antonio decide si se hace |

### 9.2 Limitaciones conocidas

- La primera de D-086, que un recurso inactivo no se elija para incorporarlo, se cumplirá cuando
  existan las incorporaciones: M1.2.6, M1.2.7 y M1.3.
- Hasta M1.3 los usos de un recurso son simulados.
- Un archivo anterior conserva dentro su protección anterior hasta que se guarda con este programa.
- Quien abra el archivo con otro programa y quite primero los triggers puede alterar los datos. Al
  abrirlo, NEODAPUS lo detecta y lo rechaza.
- En una lista, el aviso del salario base solo sale al pasar el ratón (§3.2).
- Cerrar Parámetros con Cancelar o con su X descarta lo capturado sin preguntar. Los demás diálogos, como
  Columnas y estilos o Edición masiva, no entran en el aviso al cerrar. No tienen etapa asignada.
- **O-1.** Las preguntas al cerrar muestran sus botones en gris medio segundo. Un doble clic más lento, que
  Windows permite configurar, no queda cubierto. Etapa propuesta: la revisión de la interfaz.
- **O-2.** Falta una prueba del aviso «Solo se aplicó una parte». Etapa propuesta: inicio de M1.2.4, con N-06.
- La cinta ocupa en los catálogos unos 17 puntos más que antes, por F-24.

## 10. Dictamen

**M1.2.3 queda aprobada con observaciones.** Se puede cerrar.

| Condición | Resultado |
|---|---|
| Alcance aprobado completo | Sí, revisado por las dos sesiones (§3.3) |
| Defectos bloqueantes | Ninguno |
| Linux y Windows sobre el mismo commit | Pasan, 4 de 4 trabajos (§7.1) |
| Archivos, migraciones y cálculos | Sin cambios en esta auditoría (§8) |
| Pendientes | Todos descritos; los que no tienen etapa decidida lo dicen (§5, §6 y §9) |

Las observaciones son las de §5, §6 y §9 marcadas «sin corregir» o con otra etapa. Ninguna daña un archivo
ni cambia un importe. La más visible es N-06: una nota o una fórmula escrita y sin aplicar todavía se pierde
al pasar a otra.

**Lo que decide Antonio:** dar M1.2.3 por cerrada y la etapa de S-01 a S-06 (§9.1). Ninguna de las dos
detiene lo que ya autorizó, llevarla a `main` y eliminar la rama de revisión. M1.2.4 no se inicia hasta que él lo pida.
