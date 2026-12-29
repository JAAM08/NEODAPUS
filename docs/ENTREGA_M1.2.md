# Entrega M1.2 · Catálogos de recursos

> **Estado: commit candidato. No está aprobada ni cerrada.** Faltan la revisión de Antonio, con su recorrido en Windows, y su aprobación
> por escrito (criterios 1 y 13), y la corrida de GitHub del commit nuevo (D‑220). `main` sigue en `2cdd725`, con M1.2.8 cerrada.
> Junta las nueve entregas. Plan de la última: `PLAN_M1.2.9.md`. Reglas: `DISEÑO_M1.2.md`. Decisiones: D‑050 a D‑220.
>
> [D] lo dice el manual de OPUS, [R] se deduce de él y [P] es regla propia de NEODAPUS.

## 1. Qué se puede hacer con M1.2

- **Capturar** materiales, mano de obra, herramienta, equipo, auxiliares, matrices, fletes y trabajos, con familias, tres monedas y
  fórmulas de costo.
- **Pegar desde Excel** una lista completa, viendo antes qué va a pasar con cada renglón.
- **Cotizar** con proveedores, con o sin IVA, comparar y aplicar precios. El historial dice de dónde salió cada uno.
- **Guardar una biblioteca** para varias obras, buscar en ella con F5, copiar, actualizar y enviar.
- **Encontrar repetidos**, homologarlos y regresarlos; depurar lo que no se usa.
- **Agregar documentos** y campos propios.

Las matrices de precios unitarios son de M1.3. «Matrices donde se usa» está probada con usos inventados.

## 2. Las nueve entregas

| Entrega | Qué trajo | Estado | Documentos |
|---|---|---|---|
| M1.2.1 | Archivos y catálogos nuevos; obras de M1.0 y M1.1 abren igual | Cerrada, `c494625` | `ENTREGA_M1.2.1.md` |
| M1.2.2 | Tres monedas y fórmulas de costo | Cerrada, `89bf675` | `ENTREGA_M1.2.2.md` |
| M1.2.3 | Ficha, alta, edición, estados y eliminación segura | Cerrada, `1f034e7` | `ENTREGA_M1.2.3.md`, `CIERRE_M1.2.3.md` |
| M1.2.4 | Familias, Todos, buscador, filtros y pegado | Cerrada, `30bddce` | `ENTREGA_M1.2.4.md`, `CIERRE_M1.2.4.md` |
| M1.2.5 | Historial, proveedores y cotizaciones | Cerrada, `1dc018e` | `ENTREGA_M1.2.5.md`, `CIERRE_M1.2.5.md` |
| M1.2.6 | Biblioteca y F5 | Cerrada, `a129b06` | `ENTREGA_M1.2.6.md`, `CIERRE_M1.2.6.md` |
| M1.2.7 | Duplicados, homologación y depurar | Cerrada, `2d63194` | `ENTREGA_M1.2.7.md`, `CIERRE_M1.2.7.md` |
| M1.2.8 | Documentos y campos personalizados | Cerrada, `29d49d2` | `ENTREGA_M1.2.8.md`, `CIERRE_M1.2.8.md` |
| M1.2.9 | Comprobar que todo funciona junto | **Candidata, sin aprobar** | `PLAN_M1.2.9.md`, `MEDICION_M1.2.9.md` y este documento |

## 3. Qué cambió en M1.2.9

No agrega funciones, salvo tres protecciones que autorizó Antonio (D‑196) [P]. **El formato no cambia:** obra 9 y biblioteca 4. La versión
que se anota en los archivos es `0.1.0-m1.2.9`.

| Qué | Antes | Ahora |
|---|---|---|
| Claves que Excel cambia | «00125» llegaba como «125» sin decir nada | La vista previa avisa y no cambia ninguna |
| Errores de Excel al pegar | «#¡REF!» o «#####» podían entrar como dato | El renglón se rechaza y dice cuál y en qué columna |
| Guardar una obra que ya no está en su lugar | Creaba otra | Se detiene, no crea nada y conserva los cambios. En «Guardar como», la movida se guarda solo si nadie más la cambió |
| «Guardar como» sobre un respaldo de la obra, si otra sesión ya la cambió | Lo sustituía | Pide un nombre nuevo, también si el respaldo es idéntico a lo último que guardó la sesión (D‑217, aprobado por Antonio, y D‑218) |
| Buscar en 50 000 recursos, lo peor en Windows | 1 229 ms | 138 ms |
| «Deshacer» con dos familias del mismo nombre | Podía atorarse | Sigue, y avisa que quedaron juntas |
| Renombrar un campo de la hoja escrito `[ Peso ]` | No dejaba | Se puede |

![Aviso de claves que Excel cambió](capturas/prueba-de-uso/u340_pegar_claves_que_cambio_excel.png)
![Renglones con errores de Excel](capturas/prueba-de-uso/u341_pegar_errores_de_excel.png)
![Una lista pegada en la historia completa](capturas/prueba-de-uso/u346_historia_la_lista_en_la_obra.png)

## 4. Los 13 criterios

Son los de `DISEÑO_M1.2.md`, §15. Las `u` son pasos de la prueba de uso, con ratón y teclado.

| Criterio | Estado | Con qué se comprueba |
|---|---|---|
| 1. Las nueve entregas cumplieron y Antonio revisó cada una | **Pendiente de Antonio** | Falta que revise M1.2.9 |
| 2. Formato, revisión de código, pruebas y GitHub | Se cumple en `3dc6977`; **falta la corrida del commit nuevo** | §5: corrida 52593905724, 7 de 7 trabajos |
| 3. Recorrido y prueba de uso cubren todas las áreas | Se cumple en `3dc6977`, en Linux y en Windows; **falta la corrida del commit nuevo** | §5: 731 de 731 y 87 de 87 en los dos. La historia completa en una sola obra: u345 a u355 |
| 4. Las obras de esquema 1 a 4 abren igual, y el Mini Súper cuadra | Se cumple | `files_of_every_previous_schema_open_with_the_same_content`, ahora también renglón por renglón; `versions_and_sheet_fields_of_every_previous_schema_are_kept`; `presupuesto_real_cuadra_al_centavo`, corrida en privado el 29/12/2026 |
| 5. Sin claves repetidas, sin perder historia y sin tocar versiones congeladas | Se cumple | `tests_integrity.rs`; `a_document_without_owner_or_with_two_does_not_get_in_by_sql`; `no_operation_on_the_catalogs_changes_a_frozen_version`; `the_sheet_moves_on_and_the_frozen_version_stays` |
| 6. Costo base y final, e historial que no cambia con los factores | Se cumple | `example_2_converts_first_and_then_applies_each_formula`; `the_base_cost_matches_an_integer_calculation`; `parameters_change_the_result_but_never_the_history` |
| 7. Con IVA y sin tasa no hay precio comparable | Se cumple | `a_line_without_its_rate_is_never_used`; `a_price_with_tax_and_no_rate_is_incomplete` |
| 8. Obra sin biblioteca, tipos que no se confunden y búsqueda en menos de 200 ms | Se cumple en `3dc6977`: 64.1 ms en Linux y 75.9 en Windows, en los seis escenarios; **falta la corrida del commit nuevo** | `projects_and_libraries_do_not_mix`; `two_hundred_copies_leave_two_hundred_links`; `MEDICION_M1.2.9.md`, exigida en cada corrida |
| 9. «Matrices donde se usa» con usos inventados, y registrada para M1.3 | Se cumple | `each_use_says_where_it_is`, ahora con rendimiento y total; `ROADMAP_M1.md`, M1.3 |
| 10. Todo se deshace y rehace, también después de guardar, y un corte no daña el archivo | Se cumple | `every_operation_undoes_and_redoes_with_the_file_saved_in_between`, 40 operaciones; `everything_mixed_1` a `everything_mixed_3`; `killing_it_while_a_large_document_is_written_leaves_a_whole_file` |
| 11. Aceptación con el catálogo real | Se cumple, en privado | §6 |
| 12. Documentos al día | Se cumple | §7 |
| 13. Aprobación por escrito | **Pendiente de Antonio** | — |

**El corte del criterio 10** es terminar el programa de golpe mientras escribe. No es un corte de luz.

## 5. Verificación

**Candidato `3dc6977`** (`3dc69777973f12a1f754f5b46d21f6b2b68383b2`), corrida
[52593905724](https://github.com/JAAM08/NEODAPUS/actions/runs/52593905724) de GitHub, del 29/12/2026: **los 7 trabajos bien.**

| Qué | Linux | Windows | Límite |
|---|---|---|---|
| Pruebas | 1 059 bien, 0 fallas, 5 aparte | 1 059 bien, 0 fallas, 5 aparte | — |
| Prueba de uso con ratón y teclado | 731 de 731 | 731 de 731, con el `.exe` | — |
| Recorrido por las pantallas | 87 de 87 | 87 de 87, con el `.exe` | — |
| Buscar en 50 000 recursos, el peor de los seis escenarios | 64.1 ms | 75.9 ms | 200 ms |
| Los demás límites aprobados, de M1.2.7 y M1.2.8 | Todos cumplen | Todos cumplen | `MEDICION_M1.2.7.md` y `MEDICION_M1.2.8.md` |

**Commit nuevo.** Es posterior a esa corrida. Trae D‑218, que entró en `e5064b8`, y D‑220:

| Qué | En el equipo de trabajo, en Linux | En GitHub |
|---|---|---|
| Formato y Clippy sin advertencias | Bien | **Pendiente** |
| Pruebas | 1 069 bien, 0 fallas, 5 aparte | **Pendiente**, en Linux y en Windows |
| Prueba de uso con ratón y teclado | 731 de 731 (`capturas/prueba-de-uso/verificacion.txt`) | **Pendiente**, en Linux y con el `.exe` |
| Recorrido por las pantallas y mediciones | No se repitieron aquí | **Pendiente** |

Una de las pruebas del commit nuevo solo existe en Linux, así que en Windows deben ser 1 068.

Las 5 pruebas aparte no corren solas. Dos de ellas, la del Mini Súper y la del catálogo real, se corrieron en privado sobre este mismo código, y
pasan.

**Todo esto es automático y no sustituye el recorrido a mano en Windows** (§8), que sigue sin hacer.

## 6. El catálogo real

La lista de insumos de Antonio, 49 renglones, más sus tres categorías de mano de obra. La prueba (`aceptacion_catalogo.rs`) corre fuera de
GitHub: la lista no está en el repositorio, ni en la CI, ni en lo que guarda.

| Qué se comprobó | Resultado |
|---|---|
| Pegarla tal como está | No entra ningún renglón. El programa pregunta si el primero es título y la moneda de «Precio», y rechaza los 49 porque el tipo viene abreviado. Dice el motivo de cada uno |
| Pegarla preparada | Entran los 49, sin avisos: 44 materiales, 2 herramientas y 3 trabajos. La tabla de abajo dice de qué tipo del Excel viene cada uno |
| Clave, tipo, descripción, unidad y costo | Iguales al Excel, leído con otro programa, en la obra, en la biblioteca y en otra obra |
| Diez búsquedas con su resultado escrito antes | Las diez coinciden |
| Homologar y revertir, cotizar con IVA y dólares, con datos inventados | De la lista solo cambia el recurso que se cotizó |

**Cómo se clasificó.** Se contrastaron los 49 renglones uno por uno con el Excel original. Los tipos «MAT», «EQ» y «SC» son abreviaturas de esa
lista, y no son las ocho naturalezas de OPUS (págs. 57 y 58) [D]:

| Tipo en el Excel | Cuántos | Naturaleza en NEODAPUS | Cuántos | Por qué |
|---|---|---|---|---|
| MAT | 44 | Material | 44 | Es la misma |
| EQ | 2 | Herramienta | 2 | Los dos están en porcentaje de la mano de obra. En el manual, eso es herramienta: su unidad «generalmente será un (%)mo» (pág. 75), y sus factores sobre la mano de obra son de este catálogo (pág. 76) [D]. El catálogo Equipo es para maquinaria de costo horario o de renta, con su costo, normalmente por hora (pág. 77) [D] |
| SC | 3 | Trabajo, subtipo Subcontrato | 3 | En el manual, el subcontrato es un tipo de trabajo (pág. 86) [D]. No se pierde: queda en la columna Subtipo |

Por eso el plan dice «2 equipos y 3 subcontratos» y aquí se leen herramientas y trabajos: el plan cuenta los tipos del Excel, antes de tener el
archivo, y esta entrega cuenta las naturalezas. No hubo una conversión errónea ni se cambió ningún renglón de tipo por su descripción.

**Qué hubo que preparar en Excel:** el tipo con su nombre completo, una columna Subtipo con «Subcontrato» en los trabajos, y sin precio los
dos en porcentaje de mano de obra, porque un recurso porcentual no lleva costo propio. Son reglas que ya existían; no se agregó nada para
esta lista. El programa escribe «%MO» como «(%)mo», igual que OPUS.

**Lo que esta prueba no cubre:** se pegó el texto que deja Excel, armado a partir del archivo. Pegar con Excel abierto en Windows es el paso 1
del recorrido.

## 7. Documentos

| Documento | Qué cambió |
|---|---|
| `UI_UX_M1.md` | §7 dice lo que hay hoy, y no el plan de M1.0; §24 es nueva |
| `ARCHITECTURE.md` | §7 explica cada esquema del 5 al 9, y cómo es la biblioteca |
| `DISEÑO_M1.2.md` | Revisión 2.32: cuatro reglas nuevas, RN‑72a con D‑216 a D‑220, y cómo se llama cada comando en el código |
| `ROADMAP_M1.md` | Todo pendiente tiene etapa |
| `BITACORA.md` | D‑195 a D‑197, D‑216 a D‑220, y una entrada por cada una de las 18 decisiones del diseño, D‑198 a D‑215 |
| `MEDICION_M1.2.9.md` | Nuevo, con los peores tiempos de tres corridas |

## 8. Lo que queda

**De Antonio, a mano en Windows.** Son 27 pasos en seis partes, en `RECORRIDO_M1.2.md`. Ninguno está hecho. Juntan los 44 que quedaron pendientes
de M1.2.4 a M1.2.8.

**Límites conocidos:**

- No se ha probado trabajar sobre archivos en OneDrive, en una carpeta de red o en una memoria. No se afirma que fallen (D‑195).
- El aviso de claves no reconoce los ceros que Excel quita a la derecha («1.10»), ni las claves que vuelve notación científica («1E5»). Tampoco
  una fecha que Excel ya convirtió en número. Vale al pegar recursos, no en la hoja del presupuesto.
- «#EXTERNAL!» no está en la lista de errores de Excel, porque no se encontró escrito así en la ayuda de Microsoft.
- En la hoja del presupuesto no se rechazan errores de Excel: un concepto con «#N/D» entra como texto. Ampliarlo lo decide Antonio.
- Una obra con documentos que se movió no se puede guardar con otro nombre: se regresa a su lugar o se elige donde esté ahora.
- Los filtros no tienen «No está entre», «Y no», «O no» (págs. 69 y 70), «Es como», «No es como», «Es cualquier» ni «No es ninguno» (pág. 70),
  que OPUS sí tiene [D]. Se ven en la revisión de pantallas, antes de
  cerrar M1.
- «Guardar como» sobre una copia de la obra, con la original en su lugar y sin cambios de otra sesión, la sustituye después de que Windows
  lo pregunta, como siempre.
- Si la obra se movió y en su lugar quedó una copia vieja, «Guardar como» no deja elegir la movida hasta cambiar esa copia de nombre o de
  carpeta, y el mensaje lo dice (D‑218, aprobado por Antonio). El programa no puede distinguirla de una obra que otra sesión cambió.
- Si otra sesión quitó un documento que aquí sigue, no se puede guardar hasta quitarlo también aquí. El mensaje dice cuál es (D‑220).
- Una obra de esquema 1 a 4 que otra sesión ya guardó en el formato de hoy, o que se movió y en su lugar hay otra, no se puede reconocer: con «Guardar como» no se sustituye ningún
  archivo que ya exista, y se elige un nombre nuevo.
- En un disco lento, los documentos grandes tardan más (`ENTREGA_M1.2.8.md`, §5).

M1.3 no se inicia hasta que Antonio cierre M1.2.
