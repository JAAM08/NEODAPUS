# Entrega M1.2.4 · Familias, vista Todos, buscador, filtros y pegado

> **Estado: EN REVISIÓN. No está cerrada.** Construida y en `main` desde `efec393` (24/12/2026), por
> decisión de Antonio de trabajar directo ahí (bitácora D-125). Queda abierta para sus correcciones, y
> M1.2.5 no empieza hasta que él la cierre. Diseño: `DISEÑO_M1.2.md`, revisión 2.13, §10. Plan aprobado
> el 24/12/2026, 18:01 UTC (D-114). Fechas y horas en UTC.
>
> Las páginas son las impresas del manual de OPUS. [D] lo dice el manual, [R] se deduce de él y [P] es
> regla propia de NEODAPUS.

## 1. Resultado

- **Familias y subfamilias:** un árbol con el número de recursos de cada una. Se agregan, se
  renombran, se fusionan y se eliminan; un recurso se arrastra a otra, y a varios seleccionados se les
  cambia de una vez (Ctrl+Mayús+F).
- **Los ocho catálogos y «Todos los recursos» son la misma lista:** se edita en la celda, se ordena por
  varias columnas, se filtra, se busca y se agrupa igual en todas.
- **Columnas:** cuáles se ven, en qué orden y con qué ancho. Se guardan con la obra.
- **Buscador de recursos** en la obra, por descripción, clave o clave de usuario.
- **Copiar y pegar con Excel:** pegar agrega o actualiza por naturaleza y clave, con una vista previa
  que dice qué va a pasar con cada renglón.
- **Una nota o una fórmula sin aplicar no se pierde** al pasar a otra.
- **Todo se deshace,** también después de guardar. Un pegado completo es un solo Ctrl+Z.

![Familias](capturas/62_familias_y_subfamilias.png)
![Todos en dos grupos](capturas/60_todos_en_dos_grupos_1366x768.png)
![Pegar desde Excel](capturas/64_pegar_desde_excel.png)

El formato del archivo cambia: obra 7 → 8. La biblioteca se queda en 3.

## 2. Criterios de aceptación, prueba y resultado

`domain`, `app` y `store` son los `crates/neodapus-*`; las `u` son pasos de la prueba de uso, con ratón,
teclado y portapapeles. Los de arriba son los del diseño, §10; los demás los agregó el plan.

| Criterio | Prueba | Resultado |
|---|---|---|
| Eliminar una familia con recursos los mueve a la elegida y se deshace | app `removing_a_family_moves_its_resources_and_undoes`; store `families_removed_and_merged_are_saved_and_return_after_saving`; u148 | Pasa |
| Pegar 1 000 renglones es un solo comando, con su cuenta exacta | app `a_thousand_rows_are_one_command_with_an_exact_count`; u171, sobre una obra de 5 000 materiales | Pasa |
| En Todos, un renglón sin naturaleza no se aplica sin elegirla | app `in_all_a_row_without_kind_waits_for_it`; u158 | Pasa |
| El buscador da lo mismo que una consulta de referencia | app `every_combination_matches_the_reference_query`, 15 360 combinaciones; u152 a u154 | Pasa |
| Dos familias distintas pueden tener una subfamilia con el mismo nombre, y fusionarlas las junta | app `merging_joins_subfamilies_with_the_same_name`; u143 y u147 | Pasa |
| Orden, filtros y grupos dan lo mismo que un cálculo de referencia | app `the_list_matches_a_reference_query`; u133 a u136, u141, u142 y u165 | Pasa |
| Nada de lo anterior mueve el costo directo | u136, u148, u159, u162 y u164 | Pasa |
| Lo que el filtro oculta no entra en eliminar, desactivar, copiar ni cambiar familia | u87 y u88 (D-104); la copia y las familias usan la misma selección | Pasa |
| Con 5 000 recursos la lista se calcula una vez por cambio | u170 | Pasa |
| Si otra sesión cambió familias o columnas, el guardado se rechaza | store `another_sessions_columns_and_families_are_not_overwritten` | Pasa |
| Las obras de esquemas 1 a 7 abren y conservan todo | store `a_project_of_schema_7_only_gains_the_table_of_columns`, con un guardado interrumpido, y las de los esquemas anteriores | Pasa |
| Deshacer y rehacer familias al azar regresa todo igual | app `random_sequences_undo_and_redo_exactly` | Pasa |
| A 1366 × 768 las ventanas nuevas enseñan todos sus botones | u164 a u169: lista, grupos, columnas, familias, 300 renglones pegados y buscador | Pasa |
| Pasar a otra nota o fórmula con algo escrito pregunta | u125 a u131 (D-115) | Pasa |

Los pendientes que esta entrega atiende (H-10, H-12, H-16 en familias, H-19, A-01 y N-06) tienen su
criterio en `ROADMAP_M1.md`:

| Id | Cómo quedó | Prueba |
|---|---|---|
| H-10 | Columna C con «+» y «H»; se ordena y se filtra | app `the_list_matches_a_reference_query` |
| H-12 | La celda ofrece abrir la ficha con la unidad escrita, en los dos sentidos | u151 y u162 |
| H-16 | Con la lista vacía, la ficha dice cómo agregar la primera familia | u172 |
| H-19 | La ficha sugiere jor, (%)mo o hr; nunca se guarda sola | app `usual_units_are_the_three_of_the_manual`; u160 |
| A-01 | Índices 1 a 6 como columnas, ocultas al principio, que se editan y se deshacen | app `an_index_cell_recalculates_the_final_cost`; u137 |
| N-06 | Pregunta antes de sustituir lo escrito | u125 a u131 |

## 3. Contra el manual

| Función | Qué dice el manual | Qué hace NEODAPUS |
|---|---|---|
| Portapapeles, pág. 60 | Pegar da de alta en el orden de la vista; sin clave actualiza las columnas adyacentes; en Todos pide el tipo; Cortar sale en gris | Igual [D]. Se agrega la vista previa y el reconocimiento por encabezado [P]. Sin clave, los datos van del recurso elegido hacia abajo [R] |
| Buscador, págs. 62 a 65 | Descripción por omisión, clave o ambas; al inicio o en cualquier lugar; todas las palabras o al menos una | Igual [D], más clave de usuario, inactivos y filtros [P]. Con «al inicio» y «al menos una», el campo empieza con cualquiera [R] |
| Búsqueda en la vista y grupos, págs. 66 y 67 | Elegir columna; arrastrar títulos a un área, combinarlos, cambiar su orden y quitarlos | Igual [D], y también desde un menú [P] |
| Filtros, págs. 68 a 70 | Un texto por columna, y un editor con condiciones unidas por Y / O | Condiciones que se cumplen todas o alguna. Los grupos de condiciones dentro de otros quedan para la revisión de la interfaz (D-114) |
| Columnas, págs. 32, 33 y 35 | Ancho, mostrar, ocultar y restablecer; cargar el formato de otra obra | Igual [D], sin cargar de otra obra (D-114) |
| Columna C, págs. 73 a 85 | «+» compuesto; en equipo, H costo horario y vacío renta | Igual [D], también en materiales [P] |
| Familias, págs. 116, 117 y 119 | Agregar y eliminar en dos niveles; eliminar una quita sus subfamilias; cambiar la de varios recursos | Igual [D]. Renombrar, fusionar y a dónde van los recursos son [P] |
| Copiar arrastrando, pág. 253 | La copia recibe la clave consecutiva | Igual [D]. La copia empieza su propio historial [P] |

## 4. Diferencias con el diseño

- **F5 no abre el buscador todavía.** Se abre desde la cinta («En catálogos») y el menú contextual. F5
  sigue siendo la búsqueda global hasta M1.2.6 (D-120).
- **El filtro «precio reciente»** venía dibujado en la barra, pero no en el alcance. Llega con los
  precios, en M1.2.5.
- **Arrastrar una columna o un ancho se guarda con la obra,** así que la marca como modificada y se
  deshace con Ctrl+Z. En la hoja de presupuesto ya era así.
- **Una versión anterior de NEODAPUS no abre una obra guardada con esta.** Abrir no cambia el archivo:
  pasa al esquema 8 la primera vez que se guarda.

## 5. Verificación

Este es el único lugar del documento con las cifras de las pruebas.

| Grupo | Primera versión en `main`, `efec393`: Linux y Windows | Código actual: Linux, en el equipo de desarrollo |
|---|---|---|
| Formato y Clippy con `-D warnings` | Sin avisos | Sin avisos |
| Suite automática (`cargo test --workspace --locked`) | **418 pasan, 0 fallan** en cada sistema | **420 pasan, 0 fallan** |
| Por crate (dominio, cálculo, servicios, persistencia, escritorio) | 100, 26, 105, 154 y 33 | 100, 26, 106, 155 y 33 |
| Recorrido de la interfaz (`--screenshot`) | **87 de 87**, en Windows con el ejecutable Release | **87 de 87** |
| Prueba de uso (`--prueba-de-uso`) | **326 de 326**, en Windows con el ejecutable Release | **341 de 341** |
| Mini Súper | No se sube: usa datos privados | Cuadra al centavo |

- La primera columna es la corrida [51653355297](https://github.com/JAAM08/NEODAPUS/actions/runs/51653355297), 5 de 5 trabajos correctos.
- El código actual agrega a `efec393` dos pruebas automáticas y 15 comprobaciones de uso; enseña la
  columna Naturaleza en «Todos» desde el principio, porque al quitar el grupo por naturaleza no se
  distinguían dos recursos con la misma clave; y pone la etapa real en la barra de título.
- **El cierre necesita Linux y Windows completos sobre el mismo commit,** el último que tenga código.
- Pegar 1 000 renglones sobre 5 000 materiales tardó entre 0.7 y 0.8 s en el equipo de desarrollo, con
  la compilación sin optimizar.

### Tiempo de las pruebas en GitHub

| | Antes, `1853eac` | Ahora, `efec393` |
|---|---|---|
| Corrida completa | 34 min 6 s | **10 min 9 s** |
| Pruebas de Windows | 28 min 50 s | **6 min 14 s** |

Las dos corridas empezaron sin nada compilado de antes. Se corren las mismas pruebas de antes y las
nuevas (D-116).

## 6. Lo que falta para cerrar

| Quién | Qué |
|---|---|
| Antonio | Probar en Windows, con Excel abierto, copiar un catálogo y pegar cambios. No se puede automatizar |
| Antonio | Decir sus correcciones, o que se cierra |
| Antonio | Definir la etapa de S-02 (propuesta: M1.4), S-03 (M1.5) y S-06 (M1.9 o fuera de alcance) |

Queda fuera, como dice el plan: proveedores y cotizaciones (M1.2.5), biblioteca y F5 (M1.2.6),
homologar y depurar (M1.2.7), campos y adjuntos (M1.2.8), y usos reales y composición (M1.3).
