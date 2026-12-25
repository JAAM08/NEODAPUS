# Auditoría final de M1.2.5

> **M1.2.5 sigue ABIERTA y sin aprobar.** Este informe prepara el dictamen de Antonio; no lo sustituye. Encargo del
> 25/12/2026. Todo está en la rama `revision/m1.2.5-auditoria`, sin merge. `main` no cambió.
>
> [D] lo dice el manual de OPUS, [R] se deduce de él y [P] es decisión propia de NEODAPUS.

## 1. Código

| Qué | Valor |
|---|---|
| Entrega de la hoja anterior de Windows | `bfc5318`; Antonio todavía no la prueba |
| Punto de partida, `main` | `39ef395`: agrega a `bfc5318` solo `docs/PROPUESTA_TIPO_DE_CAMBIO.md` |
| Correcciones | Los commits de la rama: `git log 39ef395..revision/m1.2.5-auditoria` |
| Formato de los archivos | Sin cambio: obra 8 y biblioteca 3 |
| Reglas aprobadas y tipo de cambio | Sin cambio. La conversión sigue manual |

Dos sesiones distintas hicieron el trabajo: una corrigió y la otra buscó defectos y revisó cada corrección.

## 2. Hallazgos

| Id | Severidad | Qué pasaba | Estado |
|---|---|---|---|
| Q-21 | Baja | Una nota escrita a mano podía sacar una cotización del comparativo | Corregido |
| Q-23 | Baja | M1.2.4 avisa de columnas dañadas en una obra acomodada con M1.2.5 | Explicado: incompatibilidad esperada, sin corregir |
| Q-24 | Baja | El aviso al aplicar se cortaba antes del motivo | Corregido |
| Q-25 | Media | Un salto de diez veces no se avisaba si la cotización estaba en la otra moneda | Corregido |
| Q-26 | Baja | Un precio que la fórmula del recurso no admite no pedía aceptarlo | Corregido |
| Q-27 | Baja | Dos precios que se ven iguales, y uno salía como el más bajo | Corregido |
| Q-28 | Baja | «Sus cotizaciones» abría vacía sin decir que había una anulada | Corregido |
| Q-29 | Decisión | Un proveedor desactivado sigue ganando el comparativo | Espera a Antonio |
| Q-30 | Baja | El comparativo no cabía en la ventana más chica con el panel abierto | Corregido |
| Q-31 | Baja | «Falta la tasa de iva», en minúsculas | Corregido |
| Q-32 | Baja | En la ventana más chica se cortaba un costo de siete cifras al aplicar | Corregido |

Las reglas de cotizaciones y del comparativo que tocan estos hallazgos son todas [P]. El manual del módulo 1 de OPUS trae
el proveedor como campo de la ficha [D, págs. 72 y 78] y agrupar una lista por una columna [D, págs. 66 y 67]. El de
Compras, versión 16, trae el IVA en la cotización y en el comparativo [D, secciones 5.2.1 y 5.3.3]; no se
encontró que elija solo el más barato. Ese manual se leyó del texto extraído, sin sus figuras ni sus últimas páginas.

### Q-21 · Una nota escrita a mano podía sacar una cotización del comparativo

- **Reproducción:** aplicar un precio de $8.00 por metro y cambiar su nota en el historial por «Comparado con otro: queda
  en $8.00 por kg sin IVA». El renglón pasaba a «Ya no corresponde»: no se comparaba ni se podía aplicar.
- **Causa raíz:** el renglón no guarda la unidad que tenía el recurso. Para descubrir una unidad cambiada con otro
  programa, `outdated_lines` la buscaba dentro del texto de la nota, que es del usuario.
- **Corrección:** el programa solo reconoce la nota que él escribió. La vuelve a armar completa con los datos guardados
  (precio, unidad cotizada, IVA, equivalencia y moneda) y la compara letra por letra. A cualquier otra no le lee nada.
- **Lo que se conserva:** unidad, precio, IVA e historial no cambian con ninguna nota, y una unidad cambiada con otro
  programa se sigue descubriendo si la nota del programa está intacta.
- **Archivo:** `crates/neodapus-app/src/quotes.rs`.
- **Pruebas:** `a_note_written_by_hand_never_changes_what_a_quote_says`, con diez notas, antes y después de guardar, y
  `a_unit_changed_outside_is_still_found`, con seis combinaciones.
- **Límite:** si la nota se cambió a mano **y además** otro programa cambió la unidad del recurso, ya no se descubre.
  Evitarlo pide guardar la unidad como dato propio del renglón, y eso cambia el formato de los archivos.

### Q-23 · M1.2.4 avisa de columnas dañadas

- **Reproducción, con el programa de M1.2.4 (`30bddce`):** mover una columna de Materiales en M1.2.5, guardar y abrir en
  M1.2.4. Avisa «no se conoce la columna «proveedor»» y usa el acomodo inicial.
- **Causa raíz:** M1.2.5 agregó la columna Proveedor. Al acomodar una lista se guardan todas sus columnas, y M1.2.4 no
  acepta una que no conoce.
- **Es una incompatibilidad esperada** entre una versión nueva y una anterior, no un daño. Solo afecta la presentación:
  acomodar columnas no escribe nada fuera de la tabla `resource_column`.

| Después de abrir en M1.2.4 | Qué queda al volver a M1.2.5 |
|---|---|
| Cambiar un recurso y guardar | El acomodo de M1.2.5, intacto |
| Acomodar columnas y guardar | El acomodo que se hizo en M1.2.4; se pierde el de M1.2.5 |

- **Prueba:** `arranging_columns_writes_nothing_but_the_arrangement`, y la ida y vuelta con el programa de M1.2.4.

| Alternativa | A favor | En contra |
|---|---|---|
| A. Dejarlo así | No toca el formato. M1.2.4 ya quedó atrás | Quien regrese a M1.2.4 ve el aviso |
| B. Guardar la columna nueva en otro lugar del archivo | M1.2.4 abre sin aviso | Es un dato más en el formato, y habría que repetirlo con cada columna nueva |
| C. No guardar la columna mientras esté oculta | M1.2.4 abre sin aviso si no se usa Proveedor | Se pierde su lugar en la lista, que el usuario pudo haber elegido |

Se recomienda A. B y C cambian lo que se guarda y son decisión de Antonio.

### Q-24 · El aviso al aplicar se cortaba antes del motivo

- **Reproducción:** a 1366 × 768, aplicar una cotización cuyo proveedor tiene otra más nueva que no cuenta. Se leía «…del
  20/12/2026, que no cuenta: v…».
- **Causa raíz:** cada aviso se dibujaba en un solo renglón de alto fijo y se cortaba.
- **Corrección:** el aviso ocupa los renglones que necesite y el alto se mide con el texto completo. En una pantalla
  angosta ceden las demás columnas. Los dos precios tampoco se cortan ya.
- **Archivo:** `crates/neodapus-desktop/src/views/purchasing/apply.rs`.
- **Prueba:** paso `u217b` de la prueba de uso, con el aviso largo en dos recursos. Revisa que cada aviso y su casilla
  estén dentro de su celda, y los botones dentro de la ventana, en siete casos: 1920 × 1080 al 100 y 150 %, 1440 × 860,
  1366 × 768 al 100, 125 y 150 %, y 960 × 600, la ventana más chica.

![El aviso completo a 1366 × 768](capturas/98_aviso_completo_1366x768.png)

### Q-25 · Un salto de diez veces no se avisaba entre monedas

- **Reproducción:** dólar a 20 pesos, recurso a $100 MXN y cotización capturada por error en 100 USD. El costo pasaba de
  $100 a $2,000 sin aviso. El mismo salto dentro de una moneda sí se avisaba.
- **Causa raíz:** `apply_row` comparaba el precio nuevo solo con la misma parte del costo, que aquí estaba vacía.
- **Corrección:** si ahí no hay salto, compara el costo completo antes y después en la moneda de la obra. Sale un solo
  aviso, que pide revisar la moneda, la unidad y la equivalencia.
- **Archivo:** `crates/neodapus-app/src/quotes.rs`. **Prueba:** `a_big_jump_is_said_also_across_currencies_and_only_once`.

### Q-26 · Un precio que la fórmula del recurso no admite

- **Reproducción:** fórmula `100 / (costo - 50)` y cotización de $50. El costo final quedaba con error y solo se veía en
  un texto gris chico.
- **Causa raíz:** el error se guardaba para enseñarlo, pero no entraba a los avisos.
- **Corrección:** es un aviso con su motivo, y hay que aceptarlo.
- **Archivo:** `crates/neodapus-app/src/quotes.rs`. **Prueba:** `a_price_that_breaks_the_formula_is_said_before_applying`.

### Q-27 · Dos precios que se ven iguales

- **Reproducción:** factor 0.050375295955, que es 19.8510 pesos por dólar escrito al revés. $99.255 MXN y 5.00 USD se
  ven iguales, pero el de dólares salía como «el más bajo» y el botón lo elegía.
- **Causa raíz:** el mínimo se buscaba con 28 cifras y la pantalla enseña cuatro decimales.
- **Corrección:** se comparan como se ven, así que empatan y decide el usuario. Lo que se aplica es el precio completo.
- **Archivo:** `crates/neodapus-app/src/quotes.rs`. **Prueba:** `prices_that_look_the_same_are_a_tie`.

### Q-28 · Una lista vacía que no decía por qué

- **Reproducción:** proveedor con una sola cotización, anulada. La lista de proveedores dice 1 y «Sus cotizaciones» abre
  vacía.
- **Causa raíz:** la vista empieza con «Ver anuladas» sin marcar y el mensaje no las mencionaba.
- **Corrección:** el mensaje dice cuántas hay ocultas y qué marcar.
- **Archivo:** `views/purchasing/quotes.rs`. **Prueba:** paso `u206`.

### Q-29 · Un proveedor desactivado sigue contando

No es un defecto: el programa cumple lo escrito, que al desactivar un proveedor «todo lo que ya lo usa queda igual». Pero
su cotización puede salir como la más baja y aplicarse sin que nada diga que está inactivo. Tres opciones: dejarlo así,
avisar en el comparativo y al aplicar, o que no se elija solo. No se cambia sin decisión de Antonio.

### Q-30, Q-31 y Q-32 · Detalles de la ventana

- **Q-30:** con la ventana en 960 × 600 y el panel inferior abierto, el comparativo calculaba para su tabla un alto
  menor que cero. **Corrección:** un alto mínimo. **Archivo:** `views/purchasing/comparison.rs`. **Prueba:** `u217b`.
- **Q-31:** «Cómo se calculó» pasaba el motivo completo a minúsculas. **Corrección:** se escribe tal cual. **Archivo:**
  `views/purchasing/comparison.rs`. **Prueba:** revisado en la captura del paso `u217b`.
- **Q-32:** al angostar las columnas para que cupiera el aviso (Q-24), en 960 × 600 un «Costo final $3,209,456.55»
  salía cortado. **Corrección:** también pasa al renglón siguiente. **Archivo:** `views/purchasing/apply.rs`.
  **Prueba:** `u217b`, con ese importe.

## 3. Lo que se revisó y salió bien

| Tema | Cómo se revisó | Resultado |
|---|---|---|
| Conversión | 2 000 cuentas con la obra en MXN, USD y EUR, rehechas fuera del programa con fracciones exactas | 0 diferencias |
| Dirección del tipo de cambio | Cuántas unidades de la moneda equivalen a una de la obra, capturado a mano | Igual que OPUS [D, págs. 47, 48 y 237]. Que el importe se divida entre ese factor sale de cómo se define [R] |
| Redondeo | Costo base a 12 decimales; se redondea una vez | Correcto [P] |
| Vista previa contra aplicar | 12 cambios hechos entre una y otra: moneda, precio, vigencia, proveedor, una más nueva | Los 12 se rechazan sin dejar nada |
| Guardar, abrir, deshacer y rehacer | Unas 26 600 órdenes al azar en 960 obras | El catálogo queda idéntico |
| Captura | 23 precios, 20 tasas, 8 equivalencias, 9 unidades y 8 fechas escritos de formas distintas | Nada entra con otro valor |
| Proveedores | Nombres repetidos, intercambiados y reusados; 13 formas de RFC; desactivado en captura, copia y aplicación | Correcto |
| Dos ventanas con la misma obra | Una aplica y la otra intenta borrar | No se pierde lo aplicado |

### IVA

| Caso | Qué hace | Clasificación |
|---|---|---|
| Incluido, con tasa | Precio entre (1 + tasa) | Correcto [P] |
| Más IVA | Se captura como «No incluyen IVA» y se compara tal cual | Correcto [P] |
| Tasa cero | Incluido con 0 %: el mismo precio | Correcto [P] |
| Exento | No existe como dato. Se captura como «No incluyen IVA», con el mismo importe | Falta de alcance, no error de cálculo |
| Tasa ambigua: 0.16, 1.16, 1.08 | Se pregunta antes de aceptarla | Correcto [P] |
| Falta la tasa | Queda incompleta: no se compara ni se aplica | Correcto [P] |

## 4. Los diez pasos en Windows

`crates/neodapus-store/tests/diez_pasos_windows.rs` hace los diez pasos de la hoja con la obra de demostración y
comprueba cada resultado que promete. Eso verifica la hoja; **no es la prueba en Windows**, que sigue pendiente de
Antonio. Cambiaron cuatro: el 3 dice los dos importes, el 6 comprueba Q-24 y el 8, Q-21, y el 10 ya no pide una obra real.

## 5. Riesgos y límites

- **Inverso del tipo de cambio:** el factor se escribe con 12 decimales. Con 19.8510 pesos por dólar, 5.00 USD dan
  99.254999999732 y se ven $99.25; el cálculo exacto, 99.255, daría $99.26 en una obra que redondea hacia arriba. No se
  corrige sin decisión de Antonio.
- **Equivalencias que no son exactas**, como 1/3, se escriben con 12 decimales.
- **Unidad cambiada con otro programa y nota cambiada a mano:** ya no se descubre (Q-21).
- **Precios de menos de una diezmilésima de peso** por unidad se ven iguales y empatan (Q-27): decide el usuario.
- **Cambiar el tipo de cambio** mueve el costo de hoy de los recursos en dólares, como está aprobado. El historial
  conserva el que se usó. El módulo de Compras de OPUS lleva un tipo de cambio en cada precio de proveedor [D, pág. 54 de
  ese manual]; NEODAPUS usa el de la obra [P].
- **Sin probar a mano:** ni esta entrega en Windows, ni la de M1.2.4 con Excel abierto.
