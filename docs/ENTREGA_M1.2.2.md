# Entrega M1.2.2 · Tres monedas y fórmulas de costo

> **Estado: pendiente de la nueva revisión de Antonio.** El commit `6078d0f` pasó
> la CI en Linux y Windows. Las dos correcciones de D-066 (§3) están probadas en
> Linux; sus pruebas de Windows no se han revisado. Diseño aprobado: `DISEÑO_M1.2.md`, revisión 2.4 (`cd446ef`), §10. M1.2.3 no
> está iniciada.

## 1. Resultado

Cada recurso tiene ya su costo base y su costo final, en la moneda de la obra y
calculados en el orden de la pág. 238 del manual: convertir cada parte, aplicarle
su fórmula, sumar y redondear una vez (RN‑15).

Lo que cambia en el programa:

- **Datos de la obra › Monedas** reemplaza el campo «Tipo de cambio» (DP‑18):
  moneda de la obra, nacional y extranjera, con su factor. Antes de aceptar se ve
  el costo base de tres recursos, antes y después.
- **Insumos › Fórmulas de costo** es una vista nueva: una fórmula por naturaleza y
  moneda, validada mientras se escribe, y una prueba paso por paso que no guarda
  nada.
- **Catálogos:** costo nacional y extranjero en su moneda, costo base y costo
  final. Si una fórmula falla, el recurso dice «Error» con el motivo.
- La obra de demostración tiene un recurso con parte en pesos y en dólares.

![Monedas](capturas/40_monedas.png)
![Fórmulas de costo](capturas/41_formulas_de_costo.png)

El formato del archivo no cambia: M1.2.1 ya tenía las tablas.

## 2. Criterios de aceptación (§10), prueba y resultado

`calc`, `domain`, `app` y `store` son los `crates/neodapus-*`. Las columnas son las
de la CI de `6078d0f` (§5).

| Criterio | Prueba | Linux | Windows |
|---|---|---|---|
| Resultados calculados a mano: obra = nacional, obra = extranjera, obra distinta de ambas, sin extranjera | calc `each_currency_setup_gives_the_result_worked_out_by_hand` | Pasa | Pasa |
| Dirección del tipo de cambio: se divide | La anterior y `the_base_cost_matches_an_integer_calculation` (20,000 casos contra un cálculo aparte con enteros) | Pasa | Pasa |
| Factor 0 y negativo rechazados | domain `factors_are_validated`; escritorio `currencies_are_captured_checked_and_undone_with_the_rest`; prueba de uso, paso u32 | Pasa | Pasa |
| `C_E` sin moneda extranjera rechazado | app `invalid_changes_are_rejected_and_nothing_moves`; domain `currencies_change_without_touching_prices_or_history` | Pasa | Pasa |
| Fórmula general y particular que la sustituye | calc `the_table_uses_the_own_formula_before_the_general_one`; store `parameters_change_the_result_but_never_the_history` | Pasa | Pasa |
| Índice sin capturar y división entre cero: error, no cero | calc `failing_formulas_say_why_and_keep_the_base_cost` | Pasa | Pasa |
| Referencia inexistente; `costo final` como ciclo | calc `formulas_are_checked_before_they_are_saved` | Pasa | Pasa |
| El error no cambia los costos capturados | calc `failing_formulas_say_why_and_keep_the_base_cost`; app `a_price_with_a_failing_formula_is_registered_with_the_reason` | Pasa | Pasa |
| Deshacer regresa todo | app `every_change_recalculates_and_undoes_without_touching_prices_or_history`; store `currencies_and_formulas_are_saved_in_place_and_undone_after_saving`; prueba de uso, pasos u36 y u37 | Pasa | Pasa |
| Resultados idénticos en Linux y Windows | Todas comparan valores decimales exactos | Pasa | Pasa |
| **Orden del cálculo.** Ejemplo 2 de §4.3: base `100.000000000000`, final `114.000000000000`; contraste con el orden inverso, `103.636363636364` | calc `example_2_converts_first_and_then_applies_each_formula` | Pasa | Pasa |
| `costo_nacional` en la extranjera y no en la nacional; parte vacía que no evalúa su fórmula; constantes en moneda de la obra | calc `each_part_reads_its_own_words_in_the_currency_of_the_project`, `formulas_are_checked_before_they_are_saved` | Pasa | Pasa |
| Un solo redondeo, con el criterio de la obra | calc `the_sum_is_rounded_once_with_the_rule_of_the_project` | Pasa | Pasa |
| **Historial y parámetros.** Cambiar `TC_N`, `TC_E`, fórmula general, fórmula particular e índice, cerrando y abriendo en cada paso: el precio, los registros y su número no cambian; ninguna `correccion` | store `parameters_change_the_result_but_never_the_history` | Pasa | Pasa |
| La ficha distinta del último registro sí recibe una `correccion` | store `a_sheet_that_differs_from_its_history_is_corrected_with_its_formula` | Pasa | Pasa |
| Vista previa de `SetCurrencies` | app `preview_shows_what_would_change`; prueba de uso, paso u30 | Pasa | Pasa |
| La generalización del motor no cambia la hoja | Las pruebas de fórmulas de M1.1, sin tocarse | Pasa | Pasa |

## 3. Corrección de D-066: importes que cambiarían de moneda en silencio

**Hallazgo de Antonio (23/12/2026).** La vista previa solo advertía de los costos de
los recursos. Se reprodujo en `6078d0f` con la obra de demostración: al pasar la
moneda de la obra de MXN a USD, los 18 precios unitarios de la hoja quedaban en
dólares con el mismo número, sin ningún aviso. Lo mismo pasaba con las
cotizaciones y con las versiones guardadas.

**Regla (D-070).** Ningún importe se convierte, como ya decía D-066. Se advierte y se
cuenta lo que el usuario puede volver a capturar, y hay que aceptarlo con una
casilla. Se rechaza cuando el importe es un documento y no guarda su moneda, sin
excepciones.

**Segundo hallazgo de Antonio (23/12/2026), bloqueante.** En `902a37b` los rechazos
solo valían si el código anterior tenía tres letras. Una obra de M1.1 con el código
«PESOS» y una cotización o una versión congelada con precios podía pasar a MXN: esos
importes ni impedían el cambio ni aparecían entre los que hay que aceptar. Se
reprodujo con pruebas, primero con la cotización y luego con la versión congelada, y
se quitó la condición en los dos lugares (`currency_blocks` y `currency_impact`). La
función que la permitía ya no existe. Los demás importes se tratan igual que antes.

| Importe guardado | Su moneda la da | Al cambiar ese código | Por qué |
|---|---|---|---|
| Costos capturados de un recurso (`cost_national`, `cost_foreign`) | Nacional o extranjera | Se advierte, se cuenta y hay que aceptarlo | Son del usuario y se pueden volver a capturar |
| Cotización: `original_price`, `net_price` y `comparable_price` | Nacional o extranjera, según `quote.currency` | **Se rechaza** | Es lo que ofreció el proveedor. Solo guarda el papel de su moneda, no el código. Cambiarlo equivale a quitar esa moneda, que ya se rechazaba |
| Precio unitario de la hoja, capturado | Obra | Se advierte, se cuenta y hay que aceptarlo | Es del usuario y se puede volver a capturar |
| Precio unitario de la hoja, calculado con su matriz | Obra | Igual, contado aparte | En M1.2 nada lo recalcula; M1.3 lo hará con los costos ya convertidos |
| Precios de una versión sin congelar | Obra | Se advierte, se cuenta y hay que aceptarlo | La versión no guarda su moneda, pero todavía se puede cambiar o eliminar |
| Precios de una versión congelada | Obra | **Se rechaza** | Es el presupuesto que se presentó o se contrató, y no guarda su moneda |
| Números de una fórmula de costo (`max(costo, 60)`), general o particular | Obra | Se advierte, se cuenta y hay que aceptarlo | El 60 sería de otra moneda. Una proporcional, como `costo * 1.1`, no cuenta |
| Costo de la biblioteca guardado en la liga del recurso | Nacional o extranjera | Se advierte, se cuenta y hay que aceptarlo | Sirve de referencia para comparar en M1.2.6 |
| Historial de precios: capturado, anterior, base y final | La de cada registro | Nada que advertir | Cada registro guarda los códigos de su momento |
| Campos personalizados con números | No se sabe | Se menciona, sin exigir aceptación | Pueden ser dinero o kilos |
| Totales, importes y costos base y final | Obra | Se recalculan | No se guardan |
| Moneda y tipo de cambio de M1.1 | — | Nada | Quedaron sin uso (D-065) |

Un importe en cero no cuenta. Impuestos, anticipo e indicador son porcentajes. Las
monedas de una biblioteca siguen la misma regla para sus cotizaciones; todavía no
se pueden cambiar desde el programa.

**Dónde se exige.** En el comando, no solo en la pantalla. Así se cerró otro camino:
«Importar parámetros» traía las monedas de otra obra y bastaba «Aceptar», sin pasar
por la página Monedas.

![Importes que no se convierten](capturas/44_monedas_importes_que_no_se_convierten.png)

| Prueba | Qué demuestra | Linux | Windows |
|---|---|---|---|
| app `every_stored_amount_that_would_change_currency_is_counted` | Cada clase de importe se cuenta en su moneda y solo cuando cambia; los ceros no | Pasa | Pendiente |
| app `amounts_change_currency_only_if_it_is_accepted_and_no_number_moves` | Sin aceptar no cambia nada, tampoco dentro de otra acción; aceptado, solo cambian las monedas; el historial sigue en la suya; deshacer y rehacer | Pasa | Pendiente |
| app `a_quote_never_changes_its_currency` | Se rechaza con cotizaciones nacionales, extranjeras y anuladas; los factores y las otras monedas sí cambian; los tres precios quedan iguales | Pasa | Pendiente |
| app `a_frozen_version_keeps_the_currency_of_the_project` | Se rechaza con una versión congelada con precios | Pasa | Pendiente |
| app `a_malformed_code_does_not_open_a_way_around_the_protected_documents` | Con «PESOS» o «DÓLAR», una cotización nacional, extranjera o anulada y una versión congelada también lo impiden | Pasa | Pendiente |
| store `an_old_file_with_a_malformed_code_protects_its_documents_too` | Lo mismo desde el archivo: una obra de esquema 4 con versión congelada y una ya actualizada con cotización | Pasa | Pendiente |
| escritorio `a_frozen_version_with_a_malformed_code_stops_the_dialog_and_the_import` | Lo mismo en Datos de la obra y al importar parámetros, con la casilla marcada | Pasa | Pendiente |
| app `a_code_of_a_previous_version_that_names_no_currency_can_be_corrected` | Sin esos documentos, «PESOS» se puede corregir a MXN, con la casilla | Pasa | Pendiente |
| app `numbers_that_may_be_money_are_mentioned` | Los campos con números se mencionan | Pasa | Pendiente |
| calc `a_formula_is_tied_to_the_currency_unless_it_is_proportional` | Qué fórmulas cuentan | Pasa | Pendiente |
| store `an_accepted_change_of_currency_code_leaves_every_stored_amount_as_it_was` | En el archivo, tabla por tabla, solo cambia `currency`; los rechazos se mantienen después de abrir | Pasa | Pendiente |
| escritorio `importing_another_currency_does_not_change_the_prices_silently` | El camino de «Importar parámetros» | Pasa | Pendiente |
| Prueba de uso, pasos u39 a u41 | Con teclado y ratón: aviso, rechazo sin casilla, aceptación y Ctrl+Z | Pasa | Pendiente |

Se quitó cada parte de la primera corrección por separado, seis en total, y en todos
los casos fallaron al menos dos pruebas. Al volver a poner la excepción de «PESOS»
fallan dos pruebas si es en las cotizaciones y tres si es en las versiones.

**Frente al diseño aprobado (rev. 2.4).** RN‑16 dice que cambiar una moneda «es un
comando que se deshace» y no agrega registros al historial, y así sigue siendo. El
diseño no prevé que ese comando se pueda rechazar: los dos rechazos nuevos lo
limitan y Antonio tiene que confirmarlos. No se cambió el documento del diseño.

**Consecuencia.** Si la obra tiene una versión congelada con precios, su código de
moneda ya no se puede corregir, aunque estuviera mal escrito. Guardar la moneda
dentro de cada versión y de cada cotización quitaría esa limitación, pero cambia el
formato del archivo.

**Dos casos más, corregidos a petición de Antonio (23/12/2026, D-071).** Salieron al
revisar otras rutas. Cada uno se reprodujo con una prueba que falló antes de
corregirlo:

1. **Obra con código mal escrito y documentos protegidos.** Una obra en «PESOS» con
   una cotización o una versión congelada no podía cambiar un tipo de cambio ni
   agregar otra moneda: se exigían tres letras a todos los códigos, también al que no
   se puede corregir. Ahora se exigen solo al código que cambia o se agrega. Los dos
   rechazos siguen igual.
2. **Obra de M1.1 con la moneda vacía.** Pasaba a MXN sin decirlo. Ahora abre con dos
   avisos, que se ven en Validación y en Mensajes; el segundo queda además en la barra
   de estado: «La obra no tenía moneda: se tomó MXN». El otro cuenta los importes que
   quedan en MXN. No se repiten después de guardar.

**Qué alcanza el MXN que se toma en el caso 2.** Ningún número cambia y el archivo no
se toca hasta guardar, pero sí les pone moneda a importes que no la decían:

| Importe | Qué pasa |
|---|---|
| Precios unitarios de la hoja y de versiones sin congelar; costos de recursos | Se leen en MXN. Si es otra moneda, se cambia en Datos de la obra › Monedas, con la casilla |
| Precios de versiones congeladas | También se leen en MXN, y **ya no se puede cambiar**, porque la regla de D-070 protege esa versión. El aviso lo dice y pide cerrar sin guardar si la obra está en otra moneda |
| Primer registro del historial de cada recurso | Se crea al abrir, con MXN como moneda de su momento. Cambiar después la moneda de la obra no lo corrige |

Para una obra con versión congelada que no esté en MXN, la salida hoy es capturar la
moneda con M1.1 en el archivo original y volver a abrirlo. Preguntar la moneda al abrir
lo resolvería dentro del programa; no se hizo porque no se pidió.

| Prueba | Qué demuestra | Linux | Windows |
|---|---|---|---|
| app `a_malformed_code_that_stays_does_not_stop_the_other_changes` | Con «PESOS», una cotización y una versión congelada: cambia un factor y se agrega el dólar, sin mover documentos; corregir «PESOS» sigue rechazado; un código nuevo mal escrito también; deshacer | Pasa | Pendiente |
| dominio `captured_currencies_are_tidied_and_validated` | El código se respeta solo en el papel que ya tenía | Pasa | Pendiente |
| escritorio `a_frozen_version_with_a_malformed_code_stops_the_dialog_and_the_import` | El cambio de factor también pasa desde Datos de la obra | Pasa | Pendiente |
| store `an_old_project_without_a_currency_opens_with_a_warning` | Moneda vacía o con espacios: los dos avisos con sus cuentas, ningún precio cambia en la hoja ni en las versiones, y no se repiten. Con «MXN» escrito no hay aviso | Pasa | Pendiente |

## 4. Revisión propia contra los hallazgos anteriores

| Hallazgo anterior | Qué se revisó aquí | Resultado |
|---|---|---|
| Pérdida de datos entre dos sesiones (C31) | 16 combinaciones de dos sesiones que cambian moneda, fórmula general y fórmula particular (`two_sessions_changing_currencies_and_formulas_do_not_overwrite_each_other`) | La segunda recibe el conflicto y el archivo no cambia ni un byte |
| Valores NULL y archivos alterados por fuera | Factor nulo, cero, negativo o ilegible; moneda borrada; fórmula nula, vacía o de otra parte (`a_tampered_factor_or_formula_never_gives_an_invented_cost`) | **Se encontró una falla y se corrigió:** una fórmula vacía en el archivo se tomaba por «sin fórmula» y cambiaba el costo final sin aviso. Ahora el archivo se rechaza (D-069) |
| Triggers eludidos | Las tablas `currency` y `cost_formula` no son de las protegidas; el historial, que sí lo es, no se toca al cambiarlas | Lo comprueba la prueba del historial |
| Archivos sin marca de guardado (C32) | Sin cambio en ese código; sus pruebas pasan | Pasa |

Para comprobar que las pruebas detectan fallas se alteró el programa siete veces:
multiplicar en vez de dividir; evaluar la fórmula sin convertir; tomar como cero un
índice sin capturar, una parte vacía o una fórmula con error; aceptar un resultado
negativo; y quitar la moneda extranjera en uso. En cada caso fallaron al menos dos
pruebas.

## 5. Verificación general

**Commit `6078d0fe0d8747372763d5cddb1c4195d8cdfbf0`,** antes de la corrección de §3.
Corrida 51451566908 de GitHub Actions, 4 de 4 trabajos correctos:

| Trabajo | Resultado |
|---|---|
| Formato, Clippy y pruebas (Linux) | 274 pruebas pasan, 0 fallan |
| Compilación y pruebas (Windows) | 274 pruebas pasan, 0 fallan; ejecutable Release compilado |
| Recorrido de la interfaz (Linux) | Recorrido 68 de 68; prueba de uso 121 de 121 |
| Prueba del .exe en Windows | Recorrido 68 de 68; prueba de uso 121 de 121 |

**Commit `902a37b24ce8be93a080577592ac5bcfb5bf0c53`,** la primera corrección de D-066.
Corrida 51456180347: los dos trabajos de Linux, correctos (283 pruebas, recorrido 70
de 70 y prueba de uso 126 de 126). Los de Windows quedaron corriendo y no se
esperaron, por indicación de Antonio.

**Con la segunda corrección y los dos casos de D-071,** en el equipo de desarrollo (Linux, 23/12/2026):

- Formato y Clippy con `-D warnings`: sin avisos.
- `cargo test --workspace --locked`: 288 pruebas pasan, ninguna falla (dominio 74,
  cálculo 26, servicios 70, persistencia 99, escritorio 19). M1.2.1 cerró con 245.
- Recorrido de la interfaz 70 de 70 y prueba de uso 126 de 126 con el ejecutable
  (M1.2.1 cerró con 62 y 99).
- **Mini Súper:** 47 conceptos, $402,567.80, al centavo. Usa datos privados que no
  están en el repositorio; no corre en la CI ni en Windows.
- Con 10,000 recursos y fórmulas en las dos partes, recalcular todos los costos
  tarda 12 ms (compilación optimizada, medido antes de la corrección, que no toca
  ese cálculo).
- **Windows: sin revisar** para ninguna de las correcciones.

Las pruebas de persistencia duraron 726 s en Windows. Es la duración de esa suite,
no la de un guardado (ver `ENTREGA_M1.2.1.md` §4).

## 6. Cambios en pruebas anteriores

Ninguna comprobación de cálculo ni de guardado se quitó. Cambiaron cuatro pruebas,
porque fijaban lo provisional de D-055 o una lista de vistas:

- `catalog_currencies_follow_the_project_data` (M1.2.1) exigía que las monedas
  siguieran a Datos de la obra. Ahora es `project_data_no_longer_touches_the_currencies`.
- `a_formula_never_records_an_invented_result` (M1.2.1) exigía que un recurso con
  fórmula no registrara precio, porque nadie la evaluaba. Ahora es
  `a_record_keeps_the_formula_and_the_result_of_its_rule`.
- `only_available_views_claim_to_work` admite también «Fórmulas de costo», como ya
  admitía los catálogos: tiene contenido y su etapa, M1.2, sigue en curso.
- `filter_and_sort_resources` ordena por las columnas nuevas; conserva sus
  comprobaciones y agrega otras.

Las demás solo cambiaron la forma de llamar a dos funciones.

## 7. Huecos del diseño que se resolvieron al programar

Ninguno cambia una regla aprobada, aunque el 3 limita un comando de RN‑16. Faltan por confirmar:

1. **Los campos de moneda de M1.1 quedan guardados sin uso (D-065).** Las monedas
   se capturan en un solo lugar.
2. **Cambios de moneda que se rechazan (D-066).** Quitar la extranjera mientras un
   costo o una cotización la use; dos monedas con el mismo código y factores
   distintos; un factor que saque de rango el costo de algún recurso.
3. **Cambiar el código de una moneda no convierte los números (D-066 y D-070).** Se
   advierte, se cuenta y hay que aceptarlo; con cotizaciones en esa moneda, o con
   una versión congelada si es la de la obra, se rechaza. Es la corrección de §3 y
   los dos rechazos no están en el diseño.
4. **`redondear` dentro de una fórmula siempre es comercial (D-067),** como en la
   hoja. El criterio de la obra se usa en la suma final.
5. **Un cero capturado sí evalúa su fórmula (D-067).** Solo la parte vacía no.
   Así, `costo + 5` da 5 con un costo capturado en cero.
6. **Una fórmula vacía en el archivo se rechaza (D-069).**
7. **La prueba del editor admite datos escritos a mano.** El diseño pide probar con
   un recurso; se puede partir de uno y cambiar los números, porque los índices aún
   no se capturan en ninguna pantalla.

8. **Una obra de M1.1 sin moneda se toma en MXN, con aviso (D-071).** Falta decidir si
   basta el aviso o si se debe preguntar la moneda al abrir, que es lo que serviría a
   una obra con versión congelada en otra moneda.

## 8. Lo que no se puede hacer todavía

- Capturar costos en moneda extranjera, índices y fórmulas particulares: van en la
  ficha, que es de M1.2.3. El modelo, el cálculo y los comandos ya están probados.
- Ver el historial de precios: M1.2.5.
- La hoja de presupuesto sigue mostrando «$» aunque la moneda de la obra sea otra;
  el presupuesto en dos monedas es de M1.9.
- El costo final de mano de obra y equipo no incluye el salario real (M1.4) ni el
  costo horario (M1.5).
