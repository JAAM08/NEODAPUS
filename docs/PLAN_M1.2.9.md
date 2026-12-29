# M1.2.9: integración y aceptación con tu catálogo real

> **Estado: propuesto el 29/12/2026, sin aprobar.** Es solo el plan. No se ha programado nada y `main` sigue en `2cdd725` con M1.2.8 cerrada. En la rama `revision/m1.2.9` solo está este documento, para revisarlo. Las reglas RN, DP y § están en `DISEÑO_M1.2.md` y las D en `BITACORA.md`; «sección» sin más es de este plan.

M1.2.9 es la última entrega de M1.2. **No agrega funciones.** Comprueba que todo lo construido funciona junto, lo prueba con una lista de precios tuya y deja M1.2 lista para que decidas si la cierras. El formato de los archivos no cambia: obra 9 y biblioteca 4.

La referencia funcional es el manual original de OPUS, Módulo 1. Las páginas son las impresas (en el PDF, súmale 2). Cada punto lleva su marca: **[D]** documentado en el manual, **[R]** deducido de algo documentado, **[P]** regla propia de NEODAPUS. Lo [P] nuevo no se hace sin tu aprobación.

## 1. Tus decisiones

Son seis. Ninguna la contestan el manual, el diseño ni tus decisiones anteriores.

| # | Asunto | Lo que recomiendo |
|---|---|---|
| 1 | Cuál es el catálogo real | Tu lista de 49 insumos del Mini Súper, y otra lista tuya si la tienes a la mano |
| 2 | Cuándo se cierra M1.2 | Después de tu recorrido en Windows, no antes |
| 3 | Qué búsqueda debe cumplir los 200 ms | Todas, también la más pesada |
| 4 | A qué etapa van los pendientes que no la tienen | Los de Excel y fórmulas, a M1.9. Los de pantalla, a una revisión antes de cerrar M1 |
| 5 | Un detalle de los campos de la hoja que falla al renombrar | Corregirlo aquí |
| 6 | OneDrive, carpetas de red y memorias USB | Dejarlo escrito como límite, sin probarlo en M1.2 |

**1. Cuál es el catálogo real.** El diseño pide un catálogo real de JADA, sin tamaño mínimo (§11.3). En el proyecto solo está la hoja del Mini Súper, que son conceptos y no recursos. Según la conversación donde armamos aquel presupuesto, en tu computadora tienes `Insumos_MX_importar.xlsx`, con 49 insumos: 44 materiales, 2 equipos y 3 subcontratos. No tengo ese archivo.

- **a) Esa lista, más tus tres categorías de mano de obra, y otra lista tuya si la tienes. Es lo que recomiendo.** Es de una obra tuya y alcanza para empezar. Sus precios salieron de internet y 11 son estimados, pero aquí se prueba el programa y no los precios. Como es chica y no trae dólares, familias ni repetidos, eso se completa con datos inventados, como permite el diseño.
- **b) Esperar a tener una lista más grande.** Prueba más casos reales, y M1.2.9 se detiene en el paso 4 hasta que llegue.

No sirven los insumos peruanos que trae IngePresupuestos ni una base comprada: no son tuyos y no se copian.

**2. Cuándo se cierra M1.2.** Cerraste de M1.2.4 a M1.2.8 con tus pruebas de Windows pendientes. Ya son 44 pasos y ninguno está hecho.

- **a) Primero tu recorrido y después el cierre. Es lo que recomiendo.** Los 44 pasos quedan en 27, en una sola hoja (sección 6). M1.3 pone las matrices encima de estos catálogos: lo que salga mal cuesta menos corregirlo ahora. A cambio, M1.2 y el inicio de M1.3 esperan a que lo hagas.
- **b) Cerrar con el recorrido pendiente,** como las anteriores. Avanza antes, y una falla que solo se vea en tu Windows o con Excel abierto aparecería con M1.3 ya empezada.

**3. Qué búsqueda debe cumplir los 200 ms.** El límite ya está aprobado: menos de 200 ms con 50 000 recursos (§15, criterio 8). **Hoy no se vigila:** la prueba acepta hasta 2 segundos, y la entrega de M1.2.6 la dio por buena. Lo medí aquí, en Linux y con el programa optimizado:

| Búsqueda entre 50 000 | Tiempo normal | El peor de 30 |
|---|---|---|
| Encuentra 3 570 y ordena por costo | 19 ms | 22 ms |
| Encuentra 10 712 y ordena por costo | 43 ms | 81 ms |
| Encuentra los 50 000 y ordena por costo | 139 ms | 146 ms |

Esa última, en una corrida suelta, llegó a 257 ms. En Windows no lo he medido.

- **a) Exigirlo en todas, también en la que encuentra los 50 000. Es lo que recomiendo.** Es lo que dice el diseño. Puede pedir que la haga más rápida. Si aun así no cumple en Windows, te enseño las medidas y tú decides; no cambio el límite.
- **b) Exigirlo solo en búsquedas normales** y anotar la más pesada sin límite. Menos trabajo, y cambia el criterio que aprobaste.

En las dos se cuenta desde que se piden los resultados hasta que están listos, con los archivos ya abiertos. La primera vez hay que leer la biblioteca, y eso se mide aparte, sin límite.

**4. Pendientes que no tienen etapa.** Ponerles etapa no los aprueba: cada uno se revisa en el plan de esa etapa. La tabla está en la sección 5.

- **a) Ponerles la etapa que propongo. Es lo que recomiendo.** Ninguno impide usar los catálogos.
- **b) Traer alguno a M1.2.9.** Dime cuál. Alarga esta entrega y le agrega funciones.

**5. Renombrar un campo de la hoja.** Lo probé: con un campo «Peso» y una fórmula escrita `[ Peso ] * 2`, con espacios, el programa no deja renombrar «Peso» y contesta que ese campo no existe. No daña datos ni cambia un importe, pero el mensaje confunde. En los campos de los catálogos ya funciona bien.

- **a) Corregirlo aquí, con su prueba. Es lo que recomiendo.** Es un cambio chico, [P], en una parte de M1.1 ya cerrada.
- **b) Dejarlo para M1.9,** con lo demás de las fórmulas. Mientras, se escribe sin espacios.

**6. OneDrive, carpetas de red y USB.** No se ha probado ahí. El riesgo es que el servicio haga dos copias del archivo, y el programa no las puede juntar.

- **a) Dejarlo escrito como límite. Es lo que recomiendo:** obra y biblioteca en el disco de tu computadora, y los respaldos donde quieras.
- **b) Probarlo.** Si piensas trabajar ahí, dímelo y agrego dos pasos a tu recorrido, porque solo se puede comprobar con tu cuenta y tu red.

### Lo que no te pregunto porque ya está decidido

- Los datos reales y sus resultados quedan fuera de GitHub (D‑040 y §11.3). En los documentos públicos solo van cuentas, como «49 recursos», sin claves, precios ni proveedores.
- Se trabaja en una rama aparte y `main` se te pregunta al final, como en M1.2.6 a M1.2.8.
- Los límites de tiempo que ya aprobaste siguen iguales.
- El precio de IL‑01 sigue provisional y no detiene nada.
- «Matrices donde se usa» se prueba con usos inventados. Los reales son de M1.3 (§9.4).

## 2. Los 13 criterios para aprobar M1.2

Los comprobé en el código y en las pruebas de `2cdd725`, no solo en los documentos de cierre. **Cinco ya se cumplen, cinco están a medias y tres faltan.**

| Criterio del diseño, §15 | Cómo está | Con qué se comprueba | Qué falta |
|---|---|---|---|
| 1. Las nueve entregas cumplieron y las revisaste | **A medias** | Ocho cerradas por ti. De M1.2.4 a M1.2.8, cada criterio está ligado a su prueba en su entrega | M1.2.9, y tu recorrido en Windows |
| 2. Formato, revisión de código y pruebas limpias en Linux y Windows | **Se cumple** en `2cdd725`, según su cierre | El código tiene 1 015 pruebas, y 4 no corren solas: son las 1 011 que reporta el cierre | Repetirlo en el commit final |
| 3. El recorrido y la prueba de uso cubren todas las áreas | **Se cumple** | Hay pasos para cada área que pide: recursos (u48 a u79), familias (u143 a u148), monedas y fórmulas (u30 a u47), IVA (u194 a u201), biblioteca y F5 (u221 a u250), homologar y revertir (u277 a u283), depurar (u289 a u292), documentos y campos (u300 en adelante) | Repetirlo en el commit final |
| 4. Las obras de esquema 1 a 4 abren sin pérdida y el Mini Súper cuadra | **Se cumple** | `files_of_every_previous_schema_open_with_the_same_content`; `schema_3_files_keep_their_direct_cost`; `presupuesto_real_cuadra_al_centavo`. Las corrí hoy y pasan | Nada |
| 5. Sin claves repetidas, sin perder historia y sin tocar versiones congeladas | **A medias** | Claves e historia: `tests_integrity.rs`, `tests_history_delete.rs`, `nothing_related_to_a_merge_is_ever_deleted` | Ninguna prueba compara las versiones congeladas después de usar los catálogos. Lo probé aparte con cinco operaciones y quedaron idénticas; falta dejar la prueba |
| 6. Costo base y final correctos | **Se cumple** | `example_2_converts_first_and_then_applies_each_formula`; `the_base_cost_matches_an_integer_calculation`; `parameters_change_the_result_but_never_the_history` | Nada |
| 7. Una cotización con IVA y sin tasa nunca da un precio comparable | **Se cumple** | `a_line_without_its_rate_is_never_used`; `a_price_with_tax_and_no_rate_is_incomplete` | Nada |
| 8. Obra sin biblioteca, tipos que no se confunden y búsqueda en 200 ms | **A medias** | `two_hundred_copies_leave_two_hundred_links`; `projects_and_libraries_do_not_mix` | Los 200 ms no se vigilan (decisión 3) |
| 9. «Matrices donde se usa» cumple con usos inventados y queda registrada para M1.3 | **A medias** | `each_use_says_where_it_is`; `uses_move_with_the_merge_and_come_back`; u286 a u288 | El diseño la registra (§9.4), pero el apartado de M1.3 del roadmap no la menciona |
| 10. Todo se deshace, y un corte no daña el archivo | **A medias** | Cada entrega tiene sus pruebas al azar; `an_error_halfway_leaves_the_file_as_it_was`; `an_interruption_leaves_one_format_or_the_other` | Nada mezcla cotizaciones, biblioteca, homologar, documentos y campos en una misma obra. Terminar el programa a media escritura de un documento grande lo probó la revisión aparte, y esa prueba no quedó en el proyecto |
| 11. Aceptación con tu catálogo real | **Falta** | — | La lista (sección 4) y su prueba |
| 12. Documentos al día | **Falta** | Arquitectura y pantallas ya describen el formato 9 y todas las entregas | `ENTREGA_M1.2.md`, y lo atrasado de la sección 3, paso 7 |
| 13. Tu aprobación por escrito | **Falta** | — | Es tuya, al final |

**Lo que no pude comprobar:**

- **Los resultados de GitHub.** No tengo permiso para leer sus registros desde aquí. «7 de 7» y los tiempos de Windows salen del cierre de M1.2.8.
- **Windows y Excel de verdad.** Aquí solo hay Linux.
- **Regla por regla.** El diseño tiene 86 reglas RN y no existe una tabla que diga qué prueba cubre cada una. Hacerla es el paso 1.
- **OPUS.** No lo tengo funcionando; lo que digo de él sale del manual.

## 3. Pasos para construir

No se pasa a un paso si el anterior tiene fallas graves abiertas. Al terminar cada uno te aviso, y no pasa una hora de trabajo sin noticias. Aquí se corre solo lo rápido; la corrida completa y las mediciones van una vez en GitHub, al final del paso 6. Se repiten solo si después cambia el programa.

| Paso | Qué se hace | Se da por bueno cuando |
|---|---|---|
| Antes de empezar | Tus decisiones en la bitácora, el diseño y el roadmap | Los documentos dicen lo mismo |
| **1. Auditoría general** | La hace una sesión que no construyó. Cuatro tablas: las 86 reglas RN, los 56 renglones de trazabilidad (§12), los casos límite (§11.2) y las páginas de catálogos del manual, contra lo construido | Cada renglón tiene su prueba o dice qué falta. Nada se corrige hasta tener la lista completa |
| **2. Pruebas de todo junto** | Obras al azar que mezclan pegar, familias, monedas, cotizaciones, biblioteca, homologar, depurar, documentos y campos, con guardar, abrir, deshacer y rehacer. Además: versiones congeladas, corte con un documento grande y las pruebas de las revisiones que quedaron fuera del proyecto y sirvan | Coinciden con un segundo cálculo. Los errores puestos a propósito se detectan |
| **3. Búsqueda en 200 ms** | Medir las búsquedas de la decisión 3 en Linux y Windows, y exigir el límite en GitHub | Cumple en los dos. Si no, se hace más rápida; si aun así no cumple, se detiene y decides |
| **4. Tu catálogo real** | La prueba de la sección 4, en privado, y lo que falte con datos inventados | Cada dato pegado es igual al de tu archivo, leído por otro camino |
| **5. Correcciones** | Lo que salga de los pasos 1 a 4 y la decisión 5 | Cada corrección tiene una prueba que falla sin ella |
| **6. Una historia completa en pantalla** | Una sola obra, con ratón y teclado, de tu lista en Excel al respaldo .zip, dentro de la prueba de uso. Después, la corrida completa en GitHub | Pasa en Linux y con el `.exe` de Windows, a 1366 × 768 |
| **7. Documentos** | `ENTREGA_M1.2.md` y lo atrasado, abajo | Ningún documento contradice al programa |
| **8. Revisión final** | Una sesión que no construyó lo revisa sobre un solo commit. Si quieres, también tú con ChatGPT | Sin fallas abiertas |
| **9. Tu recorrido en Windows** | La hoja de la sección 6, con ese programa | Lo que falle se corrige y repites solo ese paso |
| **10. Cierre** | Te pregunto aparte por `main` y por cerrar M1.2 | Tu aprobación por escrito |

**Qué hago con lo que encuentre.** Si el programa no cumple una regla que ya aprobaste, se corrige. Si corregirlo cambia una regla o agrega algo, te pregunto primero.

**Documentos atrasados que ya encontré:**

- El roadmap da Q‑21 «sin etapa», y se corrigió en M1.2.5 (D‑147). Al apartado de M1.3 le faltan los usos reales de «Matrices donde se usa».
- `docs/capturas/prueba-de-uso/verificacion.txt` es de M1.2.3: dice 196 comprobaciones y hoy son 679.
- `UI_UX_M1.md`, §7, solo manda a §18 y §19, y lo construido llega a §23. Su tabla de columnas es la del plan original.
- `ARCHITECTURE.md` todavía se titula «M1.0».
- La bitácora no tiene la entrada por cada decisión de §14 que pide el criterio 12: son 18, DP‑1 a DP‑18.

La versión que se anota en los archivos sería `0.1.0-m1.2.9`, como en las entregas anteriores.

## 4. Aceptación con tu catálogo real

### Qué hay hoy

| Dato | Dónde está | Sirve para M1.2.9 |
|---|---|---|
| Hoja del Mini Súper, 47 conceptos | Carpeta privada del proyecto | Para el criterio 4. No trae recursos |
| `Insumos_MX_importar.xlsx`, 49 insumos | En tu computadora, en la carpeta del Mini Súper dentro de Documentos | Sí. Es la base |
| `Soporte_precios_insumos.xlsx` | Junto al anterior, según la misma conversación | Sí, para saber de dónde salió cada precio |
| Tres categorías de mano de obra | En IngePresupuestos | Sí. Los salarios base los tengo en el resumen de ese presupuesto |
| Cotizaciones de proveedores en PDF | No encontré ninguna en el proyecto | Una real ayuda para tu recorrido |

### Qué necesito de ti

1. **`Insumos_MX_importar.xlsx`, tal como está.** Mándalo en el chat donde vemos NEODAPUS. No lo arregles: yo preparo lo que haga falta.
2. **`Soporte_precios_insumos.xlsx`,** si lo encuentras.
3. **Si tienes otra lista de materiales o precios,** también en Excel. Sirve con estas columnas, en cualquier orden:

| Columna | ¿Obligatoria? | Ejemplo inventado |
|---|---|---|
| Clave | Sí | CAB-010 |
| Descripción | Sí | Cable THW-LS 10 AWG |
| Unidad | Sí | m |
| Costo nacional MXN | Sí, sin IVA | 12.50 |
| Naturaleza | Sí, con el nombre completo | Material |
| Subtipo | Solo en equipo y en trabajos | Renta; Subcontrato |
| Familia y Subfamilia | No | Conductores; Cobre |
| Fecha del precio | No | 04/12/2026 |

No tienes que preparar nada más. Las búsquedas y los posibles repetidos los propongo yo con tu lista, y tú confirmas en tu recorrido.

### Qué pasaría hoy con tu lista

Lo probé con cuatro renglones inventados y los mismos encabezados: Código, Descripción, Unidad, Precio y Tipo.

- **«Precio» no dice la moneda,** así que el programa se detiene y te la pregunta. Es tu regla (D‑131).
- **Los materiales y la mano de obra entran.**
- **Los equipos se rechazan** si no dicen si son renta o costo horario. Se elige en la misma ventana.
- **Los subcontratos se rechazan** si «Subcontrato» viene en Tipo: es un subtipo de Trabajo [D, pág. 86]. Se escribe «Trabajo» en Tipo y «Subcontrato» en Subtipo.
- **Abreviaturas como MAT o EQ** detienen el pegado.

Ningún renglón entra mal ni se pierde sin aviso. Por eso no propongo cambiarlo aquí.

### Qué se comprueba

| Qué | Cómo |
|---|---|
| Pegar no pierde ni cambia nada | Clave, descripción, unidad y costo de cada renglón, contra el Excel leído por otro programa |
| Cuántos entran | El número por naturaleza, y el motivo de cada rechazado |
| Familias | Las que traiga tu lista, o las que propongo y tú confirmas |
| Buscar | Diez búsquedas de tu lista, con el resultado escrito antes |
| Repetidos | Los que encuentre te los enseño. Solo se homologan los que confirmes, y se comprueba que se pueden regresar |
| Guardar, abrir, biblioteca y otra obra | Todo llega igual a los tres archivos |
| Lo que tu lista no trae | Datos inventados: dólares, cotizaciones con IVA, repetidos heredados y las demás naturalezas |

La prueba corre aquí y no en GitHub, porque lee la carpeta privada. Al terminar te quedas con una obra y una biblioteca con tu lista, para usarlas.

## 5. Pendientes de etapas anteriores

### Entran en M1.2.9

| Pendiente | Por qué aquí |
|---|---|
| Tus pruebas en Windows: 3 de M1.2.4 con Excel abierto, 10 de M1.2.5, 11 de M1.2.6, 10 de M1.2.7 y 10 de M1.2.8 | Son de M1.2 y caben en un recorrido (sección 6) |
| Una prueba que note si «Marcar todo» deja sin marcar una unidad que sí puede pasar (M1.2.6) | Es solo una prueba, y va en el paso 2 |
| Renombrar un campo de la hoja | Decisión 5 |

**Ya está hecho:** «THWN / 2», con espacios. El cierre de M1.2.7 lo dejó para la siguiente etapa y se construyó en M1.2.8 (decisión 9 de aquel plan). Lo comprobé en el código: `a_two_after_a_spaced_slash_is_ambiguous`.

### No tenían etapa: lo que propongo (decisión 4)

| Pendiente | Etapa | Por qué |
|---|---|---|
| Actualizar precios desde un archivo de Excel [D, págs. 243 y 244] | M1.9 | Ahí ya están la actualización de precios y la importación |
| Pegar desde Excel los renglones de una cotización [P] | M1.9 | Mismo trabajo de columnas |
| Dos mejoras del pegado: «perfil euro» en una descripción, que rechaza de más, y «45 USD = 780 MXN» junto a un importe [P] | M1.9 | Son textos poco comunes, y ahí se rehace la lectura de columnas |
| Avisar la moneda al pegar números sueltos [P] | Ninguna, se cierra | Ya se ve. Lo probé: la vista previa dice «Costo nacional: de 100 MXN a 45 MXN» en cada renglón |
| Que «Subcontrato» en Tipo se entienda como Trabajo [P] | M1.9 | Hoy se rechaza y dice por qué |
| Fórmulas con comparaciones, condiciones, texto y fechas [D, págs. 35 a 38] | M1.9 | Se hace a la vez en la hoja y en los catálogos |
| Descripción, comentario, longitud y formato en los campos de la hoja [D, págs. 35 y 38] | M1.9 | Va con las fórmulas de la hoja |
| Copiar el formato de columnas de otra obra (S‑04), grupos de condiciones en los filtros (S‑05), orden de los botones (F‑22), un doble clic lento al cerrar (O‑1) y que Cancelar en Parámetros no pregunte | Revisión de pantallas, antes de cerrar M1 | El roadmap la menciona y no le da lugar. Conviene hacerla con todas las ventanas de M1 ya construidas |

### Ya tenían etapa y siguen igual

Usos reales, insertar componente, peso donde no aplica y cantidad por expresión: M1.3. Salario real, factor de demanda y salario tabulado: M1.4. Año del equipo y variables del costo horario: M1.5. Importar y exportar Excel: M1.9. El vínculo vivo con Excel sigue fuera (D‑137).

### Tuyos, y no detienen M1.2.9

| Qué | Para cuándo |
|---|---|
| Captura de OPUS: Modificar en una matriz ya analizada, con sus dos pestañas (pág. 82) | Antes del plan de M1.3 |
| Prueba de cuatro pasos en OPUS: decimales del tipo de cambio y redondeo | Antes de M1.3 |
| Precio definitivo de IL‑01 | Cuando lo tengas |

## 6. Tu recorrido en Windows

**De 44 pasos a 27, sin quitar ninguna comprobación.** Se ahorra porque varios repetían lo mismo: crear datos, guardar y abrir, Ctrl+Z, copiar a Excel o enviar a la biblioteca. Está en seis partes, y puedes hacer una por día: cada parte termina guardando.

Necesitas Excel, una copia de una obra tuya, tu lista, un PDF, un DWG y una foto de tu iPhone. La columna «Cubre» dice de dónde viene cada paso: 5.3 es el paso 3 de M1.2.5.

### Parte A. Excel

| Qué haces | Cubre |
|---|---|
| **1.** Obra nueva en pesos con dólares. Copia tu lista de Excel y pégala en Todos los recursos | 4.3 |
| **2.** Copia Materiales con encabezados, cambia tres precios, deja un renglón vacío en medio y pégalo de regreso | 4.1 y 4.2 |
| **3.** Busca con F5 cinco materiales tuyos | Diseño §11.3 |

### Parte B. Cotizaciones

| Qué haces | Cubre |
|---|---|
| **4.** Agrega dos proveedores e intenta repetir un nombre | 5.1 |
| **5.** Cotiza un cable por caja de 100 m con IVA y adjunta su PDF | 5.2 y 8.6 |
| **6.** Cotízalo más barato con el otro, compara, aplica el más bajo, Ctrl+Z y Ctrl+Y | 5.3, 5.4 y 5.5 |
| **7.** Captura otra del mismo proveedor y día, diez veces más baja | 5.6 |
| **8.** Intenta cambiar lo aplicado, y anula la cotización | 5.7 |
| **9.** Cambia la nota de un registro del historial y usa Precio reciente con 10 días | 5.8 y 5.9 |

### Parte C. Documentos y campos

| Qué haces | Cubre |
|---|---|
| **10.** Adjunta un PDF, un DWG y la foto. Intenta un Excel viejo, .xls | 8.1 y 8.4 |
| **11.** Muestra Documentos adjuntos, abre los tres y guarda una copia del PDF | 8.2 y 8.3 |
| **12.** Crea «Calibre» y un calculado «Costo por kilo». Revisa uno sin peso | 8.7 |
| **13.** Crea «Merma» y «Flete», copia a Excel, cambia dos valores y pega. Prueba la fecha 01/02/2026 | 8.8 |
| **14.** Quita la foto, Ctrl+Z, guarda, cierra y abre. Revisa foto, nota y cotizaciones | 8.5 y 5.10 |

### Parte D. Biblioteca

| Qué haces | Cubre |
|---|---|
| **15.** Crea tu biblioteca y envíale cinco materiales, uno con sus documentos | 6.1, 6.2 y 8.9 |
| **16.** En la copia de tu otra obra, F5, márcalos y cópialos sin documentos. Ctrl+Z y Ctrl+Y | 6.3, 6.4 y 8.9 |
| **17.** Busca otra vez uno ya copiado. Con Insert, usa «Catálogo» y cancela | 6.5 y 6.9 |
| **18.** En la biblioteca cambia un precio, y en otro la unidad y el precio. En la obra ponle dólares a un tercero. Compara, sal con Esc, vuelve y actualiza | 6.6, 6.7, 6.8 y 6.11 |
| **19.** Copia el archivo de la biblioteca en el Explorador y regístralo | 6.10 |

### Parte E. Repetidos

| Qué haces | Cubre |
|---|---|
| **20.** Duplicados posibles: cambia el parecido, cierra la pestaña y vuelve a abrirla | 7.1 |
| **21.** Homologa dos repetidos. Intenta con otra unidad, y con uno que tenga dólares | 7.2, 7.3 y 7.4 |
| **22.** Usa el filtro Homologados y abre uno. Intenta homologar el que se conservó | 7.5 y 7.6 |
| **23.** Pega desde Excel un renglón con la clave del sustituido | 7.8 |
| **24.** Guarda, cierra, abre y revierte la homologación | 7.7 |
| **25.** Depurar: marca todos y cancela. Desactiva uno, elimina otro y Ctrl+Z | 7.9 |

### Parte F. Respaldo

| Qué haces | Cubre |
|---|---|
| **26.** Respalda en .zip la obra y la biblioteca, y restáuralas en otra carpeta | 8.10 |
| **27.** Mide la búsqueda de duplicados en tu computadora, con el comando de la hoja | 7.10 |

### La hoja

En el paso 9 te daré una hoja en Word y PDF con los botones exactos, lo que debe pasar en cada paso y una casilla de «bien» o «mal». Antes de dártela hago los pasos con el programa en todo lo que no pide Excel ni ventanas de Windows, para que la hoja no prometa algo que no sale. **Conviene esperar esa hoja** y hacerlo una sola vez, con el programa ya corregido.

## 7. Riesgos

| Riesgo | Cómo se cuida |
|---|---|
| Tu lista es chica y no enseña fallas que saldrían con miles | El tamaño se prueba aparte con 50 000 inventados, y puedes mandar otra lista |
| La búsqueda más pesada no cumple 200 ms en Windows | Se mide en el paso 3, antes de lo demás. El límite no se cambia sin ti |
| La auditoría encuentra algo grande | Por eso es el paso 1. Se te dice antes de corregir si cambia una regla |
| La auditoría se alarga | Son cuatro tablas y no una revisión sin fin. Lo que ya tiene prueba no se vuelve a probar a mano |
| Un dato tuyo termina en GitHub | Se revisa cada subida contra tu lista: ni claves ni precios ni nombres |
| Tu recorrido encuentra una falla al final | Se corrige y repites solo ese paso. Si cambia el programa, se repite la corrida en GitHub |
| Una falla solo con tu Excel o tu configuración | Es lo que busca el recorrido. Una captura basta para reportarla |

## 8. Qué queda fuera

- Funciones nuevas, y todo lo que la sección 5 manda a otra etapa.
- M1.3: matrices y usos reales. No se inicia hasta que cierres M1.2.
- Traer el tipo de cambio de internet: quedó descartado (D‑148). El instalador .msi y el servidor MCP siguen para después, como lo dejaste.
- Volver a medir lo que ya cumple. Solo se agrega la búsqueda de 200 ms; las demás mediciones se repiten en la corrida final.

## 9. Cuándo se da por terminada

M1.2.9 termina cuando los 13 criterios de la sección 2 dicen «Se cumple», cada uno con su prueba o su documento, en un solo commit. El 1 necesita tu recorrido si eliges la decisión 2a. El 13 es tuyo.

Se tocarían sobre todo las pruebas de `neodapus-store` y de la ventana, `app/sources.rs` si hay que acelerar la búsqueda, `app/fields.rs` por la decisión 5, `ci.yml` para vigilar los 200 ms, y los documentos.
