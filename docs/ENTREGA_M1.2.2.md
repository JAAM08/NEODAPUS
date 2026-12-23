# Entrega M1.2.2 · Tres monedas y fórmulas de costo

> **Estado: pendiente de probar en Windows y de la revisión de Antonio.**
> Diseño aprobado: `DISEÑO_M1.2.md`, revisión 2.4 (`cd446ef`), §10. M1.2.3 no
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

`calc`, `domain`, `app` y `store` son los `crates/neodapus-*`. La columna de
Windows se llena con la CI.

| Criterio | Prueba | Linux | Windows |
|---|---|---|---|
| Resultados calculados a mano: obra = nacional, obra = extranjera, obra distinta de ambas, sin extranjera | calc `each_currency_setup_gives_the_result_worked_out_by_hand` | Pasa | Pendiente |
| Dirección del tipo de cambio: se divide | La anterior y `the_base_cost_matches_an_integer_calculation` (20,000 casos contra un cálculo aparte con enteros) | Pasa | Pendiente |
| Factor 0 y negativo rechazados | domain `factors_are_validated`; escritorio `currencies_are_captured_checked_and_undone_with_the_rest`; prueba de uso, paso u32 | Pasa | Pendiente |
| `C_E` sin moneda extranjera rechazado | app `invalid_changes_are_rejected_and_nothing_moves`; domain `currencies_change_without_touching_prices_or_history` | Pasa | Pendiente |
| Fórmula general y particular que la sustituye | calc `the_table_uses_the_own_formula_before_the_general_one`; store `parameters_change_the_result_but_never_the_history` | Pasa | Pendiente |
| Índice sin capturar y división entre cero: error, no cero | calc `failing_formulas_say_why_and_keep_the_base_cost` | Pasa | Pendiente |
| Referencia inexistente; `costo final` como ciclo | calc `formulas_are_checked_before_they_are_saved` | Pasa | Pendiente |
| El error no cambia los costos capturados | calc `failing_formulas_say_why_and_keep_the_base_cost`; app `a_price_with_a_failing_formula_is_registered_with_the_reason` | Pasa | Pendiente |
| Deshacer regresa todo | app `every_change_recalculates_and_undoes_without_touching_prices_or_history`; store `currencies_and_formulas_are_saved_in_place_and_undone_after_saving`; prueba de uso, pasos u36 y u37 | Pasa | Pendiente |
| Resultados idénticos en Linux y Windows | Todas comparan valores decimales exactos | Pasa | Pendiente |
| **Orden del cálculo.** Ejemplo 2 de §4.3: base `100.000000000000`, final `114.000000000000`; contraste con el orden inverso, `103.636363636364` | calc `example_2_converts_first_and_then_applies_each_formula` | Pasa | Pendiente |
| `costo_nacional` en la extranjera y no en la nacional; parte vacía que no evalúa su fórmula; constantes en moneda de la obra | calc `each_part_reads_its_own_words_in_the_currency_of_the_project`, `formulas_are_checked_before_they_are_saved` | Pasa | Pendiente |
| Un solo redondeo, con el criterio de la obra | calc `the_sum_is_rounded_once_with_the_rule_of_the_project` | Pasa | Pendiente |
| **Historial y parámetros.** Cambiar `TC_N`, `TC_E`, fórmula general, fórmula particular e índice, cerrando y abriendo en cada paso: el precio, los registros y su número no cambian; ninguna `correccion` | store `parameters_change_the_result_but_never_the_history` | Pasa | Pendiente |
| La ficha distinta del último registro sí recibe una `correccion` | store `a_sheet_that_differs_from_its_history_is_corrected_with_its_formula` | Pasa | Pendiente |
| Vista previa de `SetCurrencies` | app `preview_shows_what_would_change`; prueba de uso, paso u30 | Pasa | Pendiente |
| La generalización del motor no cambia la hoja | Las pruebas de fórmulas de M1.1, sin tocarse | Pasa | Pendiente |

## 3. Revisión propia contra los hallazgos anteriores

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

## 4. Verificación general

Equipo de desarrollo, Linux, 23/12/2026:

- Formato y Clippy con `-D warnings`: sin avisos.
- `cargo test --workspace --locked`: 274 pruebas pasan, ninguna falla (dominio 74,
  cálculo 25, servicios 62, persistencia 96, escritorio 17). M1.2.1 cerró con 245.
- Recorrido de la interfaz 68 de 68 y prueba de uso 121 de 121 con el ejecutable
  (antes, 62 y 99).
- **Mini Súper:** 47 conceptos, $402,567.80, al centavo. Usa datos privados que no
  están en el repositorio; no corre en la CI ni en Windows.
- Con 10,000 recursos y fórmulas en las dos partes, recalcular todos los costos
  tarda 12 ms y la vista previa de monedas 54 ms (compilación optimizada).

**Windows: pendiente.** Se prueba en la CI al subir el commit.

## 5. Cambios en pruebas anteriores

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

## 6. Huecos del diseño que se resolvieron al programar

Ninguno cambia una regla aprobada. Faltan por confirmar:

1. **Los campos de moneda de M1.1 quedan guardados sin uso (D-065).** Las monedas
   se capturan en un solo lugar.
2. **Cambios de moneda que se rechazan (D-066).** Quitar la extranjera mientras un
   costo o una cotización la use; dos monedas con el mismo código y factores
   distintos; un factor que saque de rango el costo de algún recurso.
3. **Cambiar el código de una moneda no convierte los números (D-066).** 100
   capturados en MXN se leerían como 100 de la moneda nueva; la vista previa lo
   advierte y dice cuántos recursos son.
4. **`redondear` dentro de una fórmula siempre es comercial (D-067),** como en la
   hoja. El criterio de la obra se usa en la suma final.
5. **Un cero capturado sí evalúa su fórmula (D-067).** Solo la parte vacía no.
   Así, `costo + 5` da 5 con un costo capturado en cero.
6. **Una fórmula vacía en el archivo se rechaza (D-069).**
7. **La prueba del editor admite datos escritos a mano.** El diseño pide probar con
   un recurso; se puede partir de uno y cambiar los números, porque los índices aún
   no se capturan en ninguna pantalla.

## 7. Lo que no se puede hacer todavía

- Capturar costos en moneda extranjera, índices y fórmulas particulares: van en la
  ficha, que es de M1.2.3. El modelo, el cálculo y los comandos ya están probados.
- Ver el historial de precios: M1.2.5.
- La hoja de presupuesto sigue mostrando «$» aunque la moneda de la obra sea otra;
  el presupuesto en dos monedas es de M1.9.
- El costo final de mano de obra y equipo no incluye el salario real (M1.4) ni el
  costo horario (M1.5).
