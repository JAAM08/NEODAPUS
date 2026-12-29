# Roadmap de M1 · Presupuesto programable

Cada etapa sigue el ciclo: análisis → diseño funcional y visual → arquitectura
→ implementación → pruebas → auditoría → cierre. **No se avanza a la siguiente
etapa sin aprobación de Antonio.** M2 (estimaciones y control de obra) empieza
cuando M1 se cierre.

| Etapa | Nombre | Estado |
|-------|--------|--------|
| M1.0 | Aplicación base | Aprobada (19/12/2026) |
| M1.1 | Obra y hoja de presupuesto | **APROBADA Y CERRADA** (21/12/2026) |
| M1.2 | Catálogos de recursos | En curso: M1.2.1 y M1.2.2 cerradas (23/12/2026); M1.2.3 cerrada (24/12/2026); M1.2.4 y M1.2.5 cerradas (25/12/2026); M1.2.6 cerrada (26/12/2026); M1.2.7 cerrada (27/12/2026); M1.2.8 cerrada (29/12/2026) |
| M1.3 | Matrices y análisis de precios unitarios | — |
| M1.4 | Mano de obra: salario real y cuadrillas | — |
| M1.5 | Maquinaria: costo horario | — |
| M1.6 | Sobrecostos | — |
| M1.7 | Programación | — |
| M1.8 | Informes | — |
| M1.9 | Herramientas de productividad | — |
| Cierre M1 | Caso real completo y auditoría | — |

## M1.0 · Aplicación base
**Alcance:** workspace Rust, arquitectura por capas, armazón de la ventana
(barra superior, cinta, explorador, área acoplable, panel contextual, barra de
estado), temas, componentes, registro de vistas, vistas pendientes, obra en
SQLite con migraciones, deshacer/rehacer, hoja de presupuesto con PU
capturado, catálogos de consulta, datos de la obra, respaldos, documentación.

**Criterios de aceptación:** compila; `fmt`, `check`, `test`, `clippy` sin
errores ni advertencias; la aplicación abre; navegación, paneles, vistas,
tablas y controles funcionan (recorrido automático `--screenshot`); probada
en 1600×900, 1366×768, 1280×720 y 1024×640.

**APROBADA (19/12/2026).** La paleta, el logo y los íconos siguen siendo
provisionales. El nombre quedó decidido: NEODAPUS, técnico `neodapus`, extensión `.neodapus`.

## M1.1 · Obra y hoja de presupuesto
- Hoja: arrastrar y soltar, edición masiva (por %, sustituir texto),
  numeración y renumeración de claves, estilos por nivel, búsqueda y
  reemplazo, pegar con asistente de columnas.
- Versiones del presupuesto (concurso, contrato, actualización) con versión
  congelada (base para M2).
- Configuración de columnas: orden, anchos guardados con la obra, campos
  personalizados y calculados (fórmulas), importar campos desde otra obra.
- Datos de la obra: divisiones (dependencia), logotipos, búsqueda de obras en
  carpeta, respaldo de varias obras.
- Escritura incremental en SQLite (sólo lo que cambió).
- **Prueba de cierre:** capturar a mano el catálogo de 44 conceptos del Mini
  Súper Gas La Última Estación con cantidades y PU capturados; costo directo
  igual al del proyecto 400 ($408,430.61) al centavo.

**Estado (19/12/2026):** todo el alcance está hecho y verificado (ver
`docs/ENTREGA_M1.1.md`). Prueba de cierre (21/12/2026): se hizo con la
cotización final que mandó Antonio (47 conceptos, no 44) y cuadra al centavo;
queda provisional hasta tener el precio definitivo de la luminaria. Los datos
del cliente están fuera del repositorio (bitácora D-040). Cierre del plan
(21/12/2026): importar parámetros de otra obra, eliminar obra a la papelera,
respaldo en .zip y agrupadores con unidad y cantidad (D-041 a D-044).
Auditoría final (21/12/2026): cantidad de agrupador sin capturar ≠ cero
(esquema 4), restauración .zip en una sola operación, eliminar probado con su
confirmación, versiones que restauran sus parámetros de cálculo (D-045 a
D-049); CI en verde en Linux y Windows.

**APROBADA Y CERRADA (21/12/2026), bitácora D-050.** Código de cierre
`fdfe001`; CI 50851416294 con 4 de 4 trabajos en verde (158 pruebas en Linux
y en Windows, recorrido 62/62, prueba de uso 99/99, también con el ejecutable
Release de Windows). El precio de la luminaria IL-01 del Mini Súper sigue
provisional: es una actualización futura de los datos de aceptación y no
reabre M1.1 salvo que la prueba detecte un error de cálculo.

## M1.2 · Catálogos de recursos
Captura, edición y eliminación segura en los 8 catálogos; familias y
subfamilias; búsqueda e inserción (F5); historial de precios y cotizaciones
por proveedor; depurar y homologar; «matrices donde se usa»; adjuntar
archivos; campos personalizados. Prueba: catálogo real de JADA.

Diseño aprobado el 22/12/2026 (`DISEÑO_M1.2.md`, rev. 2.4). Nueve entregas en
orden, cada una con la revisión de Antonio antes de la siguiente:

| Entrega | Estado |
|---|---|
| M1.2.1 Modelo de datos, migraciones y tipos de archivo | **APROBADA Y CERRADA** (23/12/2026), `c494625` (`ENTREGA_M1.2.1.md`) |
| M1.2.2 Tres monedas y fórmulas de costo | **APROBADA Y CERRADA** (23/12/2026), `89bf675` (`ENTREGA_M1.2.2.md`) |
| M1.2.3 Ficha, alta, edición, estados y eliminación segura | **APROBADA Y CERRADA** (24/12/2026), `1f034e7` (`ENTREGA_M1.2.3.md`, `CIERRE_M1.2.3.md`) |
| M1.2.4 Familias, vista Todos, buscador, filtros y pegado | **APROBADA Y CERRADA** (25/12/2026), `30bddce` (`ENTREGA_M1.2.4.md`, `CIERRE_M1.2.4.md`). Queda pendiente la prueba con Excel abierto en Windows |
| M1.2.5 Historial de precios, proveedores y cotizaciones | **APROBADA Y CERRADA** (25/12/2026), `1dc018e` (`ENTREGA_M1.2.5.md`, `AUDITORIA_M1.2.5.md`, `CIERRE_M1.2.5.md`). Quedan pendientes los diez pasos a mano en Windows |
| M1.2.6 Biblioteca y F5 | **APROBADA Y CERRADA** (26/12/2026), `a129b06` (`PLAN_M1.2.6.md`, `ENTREGA_M1.2.6.md`, `CIERRE_M1.2.6.md`). Quedan pendientes los once pasos a mano en Windows |
| M1.2.7 Duplicados y homologación | **APROBADA Y CERRADA** (27/12/2026), `2d63194` (`PLAN_M1.2.7.md`, `ENTREGA_M1.2.7.md`, `CIERRE_M1.2.7.md`). Quedan pendientes los diez pasos a mano en Windows |
| M1.2.8 Adjuntos y campos personalizados | **APROBADA Y CERRADA** (29/12/2026), `29d49d2` (`PLAN_M1.2.8.md`, `ENTREGA_M1.2.8.md`, `MEDICION_M1.2.8.md`, `CIERRE_M1.2.8.md`). Quedan pendientes los diez pasos a mano en Windows |
| M1.2.9 Integración y aceptación | **Construida, sin aprobar ni cerrar,** en `revision/m1.2.9` (29/12/2026; `PLAN_M1.2.9.md`, `MEDICION_M1.2.9.md`, `ENTREGA_M1.2.md`). Falta el recorrido de Antonio en Windows (`RECORRIDO_M1.2.md`), que junta los pasos a mano pendientes de M1.2.4 a M1.2.8 |

El catálogo de **proveedores** ya se captura en Insumos › Proveedores y desde la ficha del recurso.

### Qué queda pendiente de M1.2.4

Antonio la cerró sin hacer todavía la prueba con Excel abierto en Windows. Lo que salga de ella se corrige. Los
riesgos conocidos del pegado están en `CIERRE_M1.2.4.md`, §5.

| Qué | Quién |
|---|---|
| Copiar y pegar con Excel abierto en Windows, sobre una copia de una obra | Antonio |
| Dos mejoras del pegado (`CIERRE_M1.2.4.md`, §6): «perfil euro» en una descripción y «45 USD = 780 MXN» junto a un importe | M1.9 (D‑195) |
| La tercera, avisar la moneda al pegar números sueltos | Cerrada: la vista previa ya la dice en cada renglón (D‑195) |

### Qué queda pendiente de M1.2.5

Antonio la cerró sin hacer todavía los diez pasos a mano en Windows; ninguno está hecho. Lo que salga de ellos se
corrige. La lista y las limitaciones vigentes están en `CIERRE_M1.2.5.md`, §4 y §6.

| Qué | Quién |
|---|---|
| Los diez pasos a mano en Windows, con la obra de demostración | Antonio |
| Pegar desde Excel los renglones de una cotización | M1.9 (D‑195) |

### Qué queda pendiente de M1.2.6

Antonio la cerró sin hacer todavía los once pasos a mano en Windows; ninguno está hecho. Lo que salga de ellos se
corrige. La lista y las limitaciones vigentes están en `CIERRE_M1.2.6.md`, §4 y §6.

| Qué | Quién |
|---|---|
| Los once pasos a mano en Windows, con copias de dos obras | Antonio |
| Una biblioteca guardada en OneDrive o en una carpeta de red: no se ha probado | Queda escrito como límite de lo probado (D‑195) |

### Qué queda pendiente de M1.2.7

Antonio la cerró sin hacer todavía los diez pasos a mano en Windows; ninguno está hecho. Lo que salga de ellos se
corrige. La lista y las limitaciones vigentes están en `CIERRE_M1.2.7.md`, §4 y §6.

| Qué | Quién |
|---|---|
| Los diez pasos a mano en Windows, con una copia de una obra | Antonio |
| «THWN / 2», con espacios, se lee como THWN y descarta a THWN-2: tratarla como ambigua | Construido en M1.2.8, decisión 9 (D-177) |

### Qué queda pendiente de M1.2.8

Antonio la cerró sin hacer todavía los diez pasos a mano en Windows; ninguno está hecho. Lo que salga de ellos se
corrige. La lista y las limitaciones vigentes están en `CIERRE_M1.2.8.md`, §4 y §6.

| Qué | Quién |
|---|---|
| Los diez pasos a mano en Windows, con una copia de una obra | Antonio |
| Tiempos en una memoria USB, OneDrive o un disco lento: no se han medido | Queda escrito como límite de lo probado (D‑195) |

### Lo que se dejó para otra etapa

Ninguno es de M1.2.4. Los de la segunda tabla solo tienen etapa propuesta.

| Id | Qué es | Etapa |
|---|---|---|
| F-09 | El historial muestra igual dos precios que difieren en más decimales | Construido en M1.2.5 (D‑141) |
| A-02 | Editar la nota del historial y ver sus parámetros | Construido en M1.2.5 (D‑141) |
| H-16 | Catálogo de proveedores; agrupar por proveedor y filtro «precio reciente» | Construido en M1.2.5 (D‑138 y D‑142) |
| F5 | Que F5 abra el buscador en los catálogos, con la biblioteca y otras obras | Construido en M1.2.6 (`ENTREGA_M1.2.6.md`) |
| F-23 | Recursos inactivos en la explosión de insumos | M1.3 |
| H-13, H-17 y D-095 | Peso donde no aplica, cantidad por expresión y ficha de matriz | M1.3 |
| H-15 | Salario real con FASAR | M1.4 |
| F-19 | El costo horario se puede capturar, y en el manual aparece en gris | M1.5 |
| S-02 | «Factor de demanda» y «Salario tabulado» en mano de obra (pág. 10) | M1.4 (D-137) |
| S-03 | Editar en la lista de equipo las variables del costo horario (pág. 10) | M1.5 (D-137) |
| S-06 | Vínculo vivo con una celda de Excel (págs. 122 a 125) | Fuera de alcance (D-137) |
| Excel por archivo | Importar y exportar un archivo de Excel; al importar: renglón de inicio y de fin, una celda por columna y «confirmar actualización» (exportar, págs. 125 y 126; importar, págs. 127 y 128). **Sigue en el roadmap.** El manual lo pone dentro de Liga Office, pero no es el vínculo vivo de S-06, que es lo único que excluye D-137. El pegado puntual (M1.2.4 para los datos del recurso y aprobado en M1.2.8 para los campos) no lo sustituye | M1.9 (`DISEÑO_M1.2.md`, §2) |

Antonio les puso etapa el 29/12/2026 (D‑195). La etapa es planeación de NEODAPUS [P], no del manual, y no aprueba la
función: cada una se revisa en el plan de su etapa.

| Id | Qué es | Etapa |
|---|---|---|
| S-04 y S-05 | El resto del formato de columnas y los grupos de condiciones (D‑114) | Revisión de pantallas, antes de cerrar M1 |
| Sin id | El operador «No está entre» y las uniones «Y no» y «O no» de los filtros (págs. 69 y 70) [D], y «Es como», «No es como», «Es cualquier» y «No es ninguno» (pág. 70) [D]. Es una diferencia con OPUS: faltan y no se dan por equivalentes. Lo decidió Antonio el 29/12/2026 (D‑196) | Revisión de pantallas, antes de cerrar M1 |
| F-22 y O-1 | Orden de los botones; un doble clic lento al cerrar | Revisión de pantallas, antes de cerrar M1 |
| Sin id | Actualizar precios desde un archivo de Excel, por clave y unidad (págs. 243 y 244) [D]. No es lo mismo que pegar: se elige el archivo, la hoja, la celda de cada columna y el rango | M1.9 |
| Sin id | Fórmulas con comparaciones, condiciones, texto y fechas (págs. 35 a 38), a la vez en la hoja y en los catálogos [D]. Hoy el motor solo tiene aritmética, paréntesis, referencias y `redondear`, `abs`, `min` y `max` | M1.9 |
| Sin id | Que «Subcontrato» en la columna Tipo se entienda como Trabajo al pegar [P] | M1.9 |
| Sin id | Descripción, comentario, longitud y formato en los campos de la hoja (págs. 35 y 38) [D]. Los de los catálogos ya los tienen desde M1.2.8 | M1.9 |
| Sin id | Renombrar un campo de la **hoja** cuando su fórmula lo escribe con espacios, como `[ Peso ]` | Construido en M1.2.9 (D‑195 y D‑197) |
| F-13 | La versión que se anota en los archivos | Construido en M1.2.5: `0.1.0-m1.2.5` (D‑137) |
| Q-21 | Una nota del historial escrita a mano con la frase del programa y otra unidad hacía que una cotización buena dejara de contar | Corregido en M1.2.5 (D‑147) |
| Sin id | Cancelar en Parámetros descarta lo capturado sin preguntar | Revisión de pantallas, antes de cerrar M1 |

### Pendientes registrados en M1.2.3

Hallazgos de la auditoría que se atienden en otra etapa (D‑099). Los de M1.2.4 ya están construidos y
cerrados; lo que dice «Hoy» en cada uno describe cómo estaba al registrarlo. La
etapa de H-15, H-16 y H-17 ya estaba en el plan; la de H-10, H-12, H-13 y H-19 la confirmó
Antonio el 24/12/2026. Los criterios los propuso esta entrega y se revisan al iniciar cada etapa.
Cada uno dice por qué no es de M1.2.3, cuyo alcance es el del diseño, §10.

| Id | Pendiente | Etapa | Depende de |
|---|---|---|---|
| H-10 | Las listas no dicen qué recurso es compuesto | Construido en M1.2.4 (D‑118) | — |
| H-12 | Pasar de unidad ordinaria a porcentual, o al revés, desde la celda | Construido en M1.2.4 (D‑123) | — |
| H-13 | Peso en mano de obra y en fletes | M1.3 | Explosión de insumos con peso total |
| H-15 | Mano de obra calculada con el salario base | M1.4 | Motor de FASAR |
| H-16 | Catálogos de familias y de proveedores | Familias, construido en M1.2.4 (D‑119); proveedores, construido en M1.2.5 (D‑138 y D‑142) | Vista propia |
| H-17 | Cantidad por expresión | M1.3 (D‑096) | Desglose de matrices y generadores |
| H-19 | Sugerir la unidad habitual | Construido en M1.2.4 (D‑123) | — |
| D-095 | Ficha de matriz: contradicción de la pág. 82 | M1.3 | Captura de OPUS que falta |
| N-06 | Nota o fórmula que se pierde al pasar a otra sin aplicarla | Construido en M1.2.4 (D‑115) | — |
| A-01 | Índices 1 a 6 en las listas | Construido en M1.2.4 (D‑118) | — |
| A-02 | Editar la nota del historial y ver sus parámetros | Construido en M1.2.5 (D‑141) | Historial visible en ficha y panel |

Las páginas son las impresas del manual. [D] está en el manual, [R] se deduce y [P] es
decisión propia de NEODAPUS.

**H-10 · Indicador de compuesto (M1.2.4)**
- *Hoy:* la casilla «Compuesto» está en la ficha y se guarda, pero ninguna lista lo dice. En
  equipo tampoco se distingue el costo horario de la renta.
- *Evidencia:* [D] columna C, con «+» para compuesto, en mano de obra, auxiliares, matrices,
  fletes y trabajos (págs. 73, 79, 81, 83 y 85). En equipo (pág. 77): H costo horario, «+»
  compuesto y vacío renta horaria. Materiales y herramienta no la tienen (págs. 71 y 75).
- *Aceptación:* las listas tienen una columna C con esos signos; el recurso simple queda vacío.
  También en materiales, porque su ficha admite compuestos (pág. 71) [P]; no en herramienta, que
  nunca lo es. Se puede ordenar y filtrar por ella.
  Una prueba comprueba que mostrarla, ordenar y filtrar no cambia naturaleza, costo ni costo
  directo, y que coincide con la ficha en las ocho naturalezas.
- *Por qué no en M1.2.3:* las columnas y los filtros de las listas son de M1.2.4 (diseño §10). El
  dato ya se captura, se guarda y se ve en la ficha.

**H-12 · Unidad porcentual desde la celda (M1.2.4)**
- *Hoy:* en la celda sí se cambia entre las cuatro porcentuales. Pasar de `pza` a `(%)mo` pide
  dejar vacío el costo, y vaciar el costo pide capturarlo; al revés pasa lo mismo. En la ficha
  funciona, porque los dos datos cambian juntos.
- *Evidencia:* [D] un porcentual no tiene costo propio, sale de otros recursos (pág. 95). [P]
  El manual no describe esta edición en la celda; las reglas son RN‑08, RN‑11 y D‑088.
- *Aceptación:* la celda no hace el cambio por su cuenta, porque quitaría un costo sin
  avisar. Ofrece abrir la ficha con la unidad nueva ya escrita, y ahí se confirma o se cancela.
  Las reglas de las unidades porcentuales no cambian y el historial anota el precio que se
  quitó. Un renglón pegado trae unidad y costo juntos y se revisa como la ficha. Prueba en los
  dos sentidos, con cancelar y deshacer.
- *Por qué no en M1.2.3:* el cambio ya se puede hacer en la ficha, y la celda lo rechaza sin perder
  datos. El atajo comparte la regla del pegado desde Excel, que es de M1.2.4 (diseño §10).

**H-13 · Peso donde no aplica (M1.3)**
- *Hoy:* la ficha captura el peso en las ocho naturalezas, sin aviso. No entra en ningún
  cálculo.
- *Mano de obra:* [D] pág. 74, «parámetro no aplicable». [R] Una jornada no tiene kilogramos.
- *Fletes:* [D] pág. 84, «Parámetro no aplicable». [R] Lo que se transporta ya pesa en su
  material; sumarlo en el flete lo contaría dos veces.
- En las dos figuras el campo se ve abierto y en 0, así que OPUS no impide capturarlo. No hay una
  justificación propia de NEODAPUS para conservarlo.
- *Aceptación, en cada una por separado:* la ficha no ofrece capturar el peso y dice que no
  aplica. Un peso que ya traiga el archivo se conserva, se ve y se puede quitar; no se borra
  solo. El peso total de la explosión no lo suma. Pegar o importar sigue la misma regla. Las
  otras seis naturalezas no cambian.
- *Por qué no en M1.2.3:* hoy el peso no entra en ningún cálculo. El doble conteo solo puede
  aparecer con el peso total de la explosión, que es de M1.3 (diseño §2.2).

**H-15 · Salario real y FASAR (M1.4)**
- *Hoy:* el costo final de mano de obra es el salario base con sus fórmulas. Desde `a5e5820` lo
  dicen la ficha (Precio y Fórmulas) y la prueba de fórmulas; en las listas solo sale al pasar el
  ratón por el encabezado de la columna (D‑098).
- *Evidencia:* [D] «Salario Real. Producto del Salario nominal por el FASAR» y las fórmulas de
  la parte nacional usan el salario real (pág. 74); la opción de calcular el FASAR (págs. 73, 74
  y 88); el salario en moneda extranjera no se afecta (pág. 88); la fórmula, con el artículo 191
  (pág. 87); los compuestos no entran en ese cálculo (pág. 94).
- *Aceptación:* la de M1.4, abajo.
- *Por qué no en M1.2.3:* el salario real sale del motor de FASAR, que es de M1.4 (diseño §2.2). Aquí
  solo se avisa.

**H-16 · Familias (M1.2.4) y proveedores (M1.2.5)**
- *Hoy:* las listas de la ficha solo permiten elegir. En una obra nueva salen vacías y la ficha
  no dice por qué. «Familias y subfamilias» se ve como vista pendiente.
- *Evidencia:* [D] catálogo de familias (págs. 116 y 117) y cambio en varios recursos (pág.
  119); proveedor en materiales (pág. 72) y «Proveedor del equipo» (pág. 78). [P] El catálogo de
  proveedores es de NEODAPUS (DP‑12).
- *Aceptación:* la de cada entrega en el diseño §10. Además, con una lista vacía la ficha dice
  cómo crear el primero. Mientras no pase, ningún documento da estos catálogos por completos.
- *Por qué no en M1.2.3:* cada catálogo tiene su propia entrega en el diseño aprobado, §10.

**H-17 · Cantidad por expresión (M1.3)**
- *Hoy:* no existe ni se implementó nada.
- *Evidencia:* [D] «Edición de cantidad en base a expresión» (pág. 72): usa las variables de los
  números generadores en fórmulas que dan la cantidad del recurso en los desgloses.
- *Aceptación:* en un desglose, la cantidad de un material sale de una expresión con variables
  del generador; se recalcula al cambiar la variable; un error se muestra y no deja una
  cantidad vieja como buena; la expresión se conserva al cerrar y abrir.
- *Por qué no en M1.2.3:* la cantidad de un recurso solo existe dentro del desglose de una matriz, que
  es de M1.3 (D‑096).

**H-19 · Unidad sugerida (M1.2.4)**
- *Hoy:* la unidad de un alta empieza vacía; hay una lista de unidades usuales, igual para todas
  las naturalezas.
- *Evidencia:* [D] «Generalmente» jornada (jor) en mano de obra (pág. 73), (%)mo en herramienta
  (pág. 75) y hora (hr) en equipo (pág. 77). [P] Que el programa la sugiera.
- *Aceptación:* solo se sugieren esas tres, y solo en un alta con la unidad vacía. En las otras
  naturalezas el manual no da una y no se sugiere nada. Se ve como sugerencia y el usuario la
  acepta o escribe otra; nunca se guarda sola, no sustituye lo escrito y no aparece al modificar
  ni al convertir. Aceptar sin unidad se sigue rechazando.
- *Por qué no en M1.2.3:* ningún criterio del diseño la pide y sin ella la captura es completa.
  Sugerir `(%)mo` en la celda necesita antes H-12.

**D-095 · Ficha de matriz (M1.3)**
- *Hoy:* la ficha no cambia, ni su estructura ni sus campos.
- *Evidencia que falta:* la ventana de OPUS para **modificar una matriz existente**, ya
  analizada, con sus dos pestañas. El manual solo enseña la de inserción (págs. 81 y 82), y ahí
  su texto y su figura se contradicen (diseño §3.3).
- Mientras falte, **no hay autorización para cambiar el diseño**: la falta de evidencia no es
  una respuesta.
- *Aceptación:* con la captura, Antonio decide qué se captura en la ficha antes de que M1.3 la
  modifique.
- *Por qué no en M1.2.3:* falta esa evidencia, y lo que cambiaría depende de la composición, que es de
  M1.3.

**N-06 · Lo escrito al pasar a otro renglón o a otra fórmula (inicio de M1.2.4)**
- *Hoy:* cerrar el programa o la obra ya pregunta por lo que falta aplicar (D‑108, D‑112). Elegir otro renglón
  con la pestaña Notas abierta, o abrir otra fórmula general, sustituye lo escrito sin preguntar. La
  pantalla dice «Nota modificada sin aplicar».
- *Evidencia:* [P] el manual no describe este caso.
- *Aceptación:* con algo escrito y sin aplicar, pasar a otro renglón o a otra fórmula no lo pierde sin
  aviso: se puede aplicar, descartar o quedarse donde estaba. Sin nada escrito no pregunta. Una prueba
  con ratón y teclado para las notas y otra para las fórmulas, con un dato inválido incluido.
- *Junto con esto, propuesto por la auditoría:* una prueba del aviso «Solo se aplicó una parte» (O‑2).
- *Por qué no en M1.2.3:* existía desde M1.1 y M1.2.2, no daña lo guardado y Antonio decidió dejarlo
  para esa etapa el 24/12/2026.

**A-01 · Índices en las listas (M1.2.4)**
- *Hoy:* los seis índices se capturan en la ficha, pestaña Fórmulas e índices. Las listas no los
  muestran.
- *Evidencia:* [D] los índices 1 a 6 son datos del recurso (págs. 72, 238 y 239). [P] Editarlos en la
  celda es del diseño, §6.2.
- *Aceptación:* se pueden agregar como columnas de los ocho catálogos, apagadas al principio. La celda
  acepta y rechaza lo mismo que la ficha, recalcula el costo final si la fórmula usa el índice y se
  deshace. Mostrar u ocultar la columna no cambia ningún costo.
- *Por qué no en M1.2.3:* depende de las columnas configurables. Lo decidió Antonio el 24/12/2026.

**A-02 · Nota y parámetros del historial (M1.2.5)**
- *Hoy:* la ficha enseña todos los registros con su precio, fecha, origen y nota. La nota no se edita y
  no se ve con qué factores y fórmulas se calculó cada uno, aunque el archivo los guarda.
- *Evidencia:* [P] el manual no describe un historial de precios; es del diseño, §7.3 y RN‑18.
- *Aceptación:* la nota de cualquier registro se edita, se deshace y se conserva al guardar; el precio,
  la fecha y los parámetros no se pueden cambiar. De cada registro se consultan sus monedas, factores,
  fórmulas e índices de ese momento, y con ellos se llega a su costo final.
- *Por qué no en M1.2.3:* el historial con sus factores es el alcance de M1.2.5. Lo decidió Antonio el
  24/12/2026.

## M1.3 · Matrices y análisis de precios unitarios
Motor `calc::matrix`: matrices por concepto y compartidas, básicos y
anidados (sin ciclos), rendimientos, desperdicios, recursos porcentuales
(arts. 207 y 209), relación concepto–matriz, desglose y explosión de
insumos, recálculo en cascada. Prueba: matrices del Mini Súper al centavo. Un
recurso inactivo no se puede agregar a una matriz (diseño de M1.2, RN‑49).
Antes de cambiar la ficha de matriz hace falta la captura de OPUS que aclare la
pág. 82 (diseño de M1.2, §3.3; D‑095). Incluye la cantidad por expresión en
materiales (manual, pág. 72; H-17, D‑096) y el tratamiento del peso en mano de obra y fletes
(H-13). Criterios en «Pendientes registrados en M1.2.3».

«Matrices donde se usa» recibe aquí sus **usos reales**, que dependen de este motor: cantidades, rendimientos y totales,
ir a la matriz y editar desde el panel. M1.2 deja la consulta y su contrato probados con usos inventados (diseño de
M1.2, §9.4). También es de aquí F5 desde la hoja y desde los desgloses, para buscar e insertar matrices.

## M1.4 · Mano de obra
Motor `calc::labor`: FSR con días pagados y laborados, IMSS por clase de
riesgo, INFONAVIT, SAR, CEAV, tablas anuales (salario mínimo, UMA);
cuadrillas. Prueba: oficial con salario nominal $600, clase V, días 2026,
contra Excel revisado por Antonio.

Atiende H-15. Alcance necesario para el salario real, con la numeración impresa del manual:

- **Orden del cálculo:** salario base nacional × FASAR = salario real (pág. 74); la fórmula de la
  parte nacional se aplica al salario real; la parte extranjera no lleva FASAR (pág. 88); la suma
  de las dos es el salario final.
- **Opción «Calcular FASAR» por categoría** (págs. 74 y 88): sin ella, el factor se captura, y
  con 1 el salario real es el base.
- **Compuestos:** no llevan FASAR propio; suman el de sus recursos (pág. 94).
- **Trazabilidad:** la ficha y las listas muestran por separado salario base, FASAR, salario real
  y salario final. Cada registro del historial guarda los cuatro y los parámetros del factor.
- **Lo ya guardado:** el salario base capturado no cambia. Los registros anteriores conservan su
  costo final, calculado con el salario base, y se distinguen por su versión de cálculo
  (`calc_version`). No se recalculan.
- **Aceptación:** la prueba de arriba; categorías con FASAR calculado, capturado y en 1; una con
  salario en dos monedas; una obra de M1.2.3 que se abre, conserva su historial y recalcula; y se
  quitan los avisos de «salario base» de H-15.

## M1.5 · Maquinaria
Motor `calc::equipment`: cargos fijos, consumos, operación, reserva, espera
y renta (arts. 194–206 y 210). Incluye el dato Año del equipo, pospuesto de M1.2.3
(D‑094). Prueba: ejemplo resuelto con el Reglamento.

## M1.6 · Sobrecostos
Motor `calc::overhead`: pie de PU configurable, indirectos de oficina
central y campo, personal indirecto, financiamiento con anticipos y
estimaciones, utilidad, cargos adicionales; total en barra de estado.
Prueba: indirectos $23,800, financiamiento 0 %, utilidad 8 % sobre CD
$408,430.61 → subtotal $466,809.06 antes de IVA.

## M1.7 · Programación
Calendario, Gantt con barras editables, dependencias, ruta crítica,
programas de suministros. Alimenta el financiamiento de M1.6.

## M1.8 · Informes
Crate `neodapus-reports`: Typst (PDF), `rust_xlsxwriter` (Excel), Word;
explorador, plantillas, encabezados y pies, vista preliminar. Primeros tres
formatos por definir con Antonio.

## M1.9 · Productividad
Generadores, medición sobre planos, dos monedas, actualización de precios
y fechas, matrices paramétricas, análisis gráfico y de rendimientos,
importación/exportación (`calamine`). También lo que D‑195 mandó aquí: actualizar precios desde un archivo de Excel,
fórmulas con condiciones, texto y fechas, las propiedades de los campos de la hoja, pegar los renglones de una
cotización y tres mejoras del pegado.

## Revisión de pantallas
Antes de cerrar M1, con todas sus ventanas ya construidas: S-04, S-05, F-22, O-1 y que Cancelar en Parámetros pregunte
(D‑195).

## Cierre de M1
Presupuesto real completo del Mini Súper (47 conceptos) al centavo, con
reportes; auditoría de sala limpia (bitácora); decisión sobre el servidor
MCP (crate `neodapus-mcp`, SDK `rmcp`).

## Dependencias futuras verificadas (18/12/2026)

Se comprobó con `cargo check` que estas versiones compilan junto con las del
workspace (egui 0.38.1, rusqlite 0.44, rust_decimal 1.43). Se agregarán al
workspace en su etapa para no cargar dependencias sin uso:

| Crate | Versión | Etapa |
|-------|---------|-------|
| `typst` + `typst-pdf` | 0.15.1 | M1.8 |
| `rust_xlsxwriter` | 0.106.0 | M1.8 |
| `calamine` | 0.40.0 | M1.9 |
| `rmcp` | 3.16.0 | por decidir |
