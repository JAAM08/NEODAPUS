# Trazabilidad de la revisión de M1.2.8

> **27/12/2026. M1.2.8 sigue sin aprobar y sin construir.** Este documento dice qué pasó con cada uno de los 13 cambios de `RESPUESTA_AUDITORIA_M1.2.8.md` (`be817db`) y con las 30 decisiones de `PLAN_M1.2.8.md`. Solo cambiaron documentos: ni código, ni migraciones, ni `main`.

**Cómo leer el dictamen.** «Aprobar» y «ajustar» son la opinión de ChatGPT, que Antonio trajo en capturas. No son una aprobación de Antonio. Él escribió ese día que M1.2.8 «todavía no está aprobado» y que no hay autorización para programar.

**No tengo OPUS funcionando.** Lo que se dice de OPUS sale del manual (Módulo 1, versión 2016) y del folleto Novedades OPUS 27. Las páginas son las impresas; en el PDF del manual son dos más.

**Marcas:** [D] documentado en OPUS. [R] deducido de algo documentado. [P] propuesta propia de NEODAPUS.

Los documentos se nombran así: **Plan** es `PLAN_M1.2.8.md`, **Diseño** es `DISEÑO_M1.2.md`, **Bitácora** es `BITACORA.md` y **Roadmap** es `ROADMAP_M1.md`.

## 1. Los 13 cambios

### Seis con dictamen de aprobar

Se incorporaron como estaban propuestos, con las condiciones del dictamen.

| Cambio | Decisión o detalle | Qué quedó | Dónde | Referencia |
|---|---|---|---|---|
| **1. Propiedades de los campos** | Decisión 1 | Opción 1b: Descripción, Comentario, Longitud y Formato, con las condiciones de longitud, porcentaje y moneda | Plan, §1 y §4.2 a §4.4. Diseño, §3.12 y §5.12 | Propiedades [D] págs. 35 y 38. Reglas [P] |
| **3. Alcance de los calculados** | Detalle 26 | Resultado numérico como límite deliberado de esta entrega. Se listan las ausencias y no se afirma paridad | Plan, detalle 26 y §4.5. Diseño, §5.12. Roadmap, un renglón sin etapa | [D] págs. 12 y 35 a 38 |
| **7. Funciones excluidas** | Sección 2 | Fuera el vínculo vivo y la importación por archivo. No se agregó ninguna función | Plan, §2, «Qué queda fuera» | D‑137, punto 4. [D] págs. 122 a 134 |
| **8. Clasificación de reglas** | Sección 4 | Las reglas propias de los calculados llevan [P] | Plan, §4.5 | [P]; el manual no las menciona |
| **11. Orden de trabajo** | Sección 9 | La misma secuencia de nueve pasos. Longitud, porcentaje y moneda van en el paso 1, y el pegado en el 6 | Plan, §9 | No aplica |
| **12. Riesgos monetarios** | Sección 11 | El riesgo de confundir un campo de dinero con un precio, y sus precauciones | Plan, §4.4 y §11 | [P] |

### Siete con dictamen de ajustar

| Cambio | Decisión o detalle | Qué estaba incompleto o mal | Corrección | Dónde | Referencia |
|---|---|---|---|---|---|
| **2. Pegado desde Excel** | Detalle 21 | Se apoyaba en reconocer encabezados. Sin encabezado no pedía confirmar, y no hablaba de configuración regional | Diez reglas: vista previa siempre, destino visible y editable, el encabezado y el orden solo sugieren, «Precio» se pregunta, revisión completa de cada valor, nada a medias en silencio y un solo Ctrl+Z | Plan, §4.7 y §8. Diseño, §5.12 | Pegar por posición: [D] pág. 60. Que alcance a los campos: [R]. Reglas: [P] |
| **4. Longitud** | Detalle 27 | Decía «letras» sin definir cómo se cuentan | Puntos de código Unicode del texto que se guarda, con ejemplos. La misma función en captura, pegado, importación y copia. 256 y 2 000. No recorta. Reducir dice qué recursos lo impiden | Plan, §4.2. Diseño, §5.12 | 256: [D] págs. 35 y 38. Lo demás: [P] |
| **5. Copiar campos entre archivos** | Detalle 22 | Solo decía que contaban la moneda y la longitud | Cinco condiciones: nombre, tipo, formato, moneda y longitud. No se recorta ni se cambia el campo del destino. Los que no pasan se dicen uno por uno | Plan, §4.6. Diseño, §5.12 | RN‑68. [P]; no documentado en OPUS |
| **6. Importar definiciones** | Sección 2 | Marcaba [D] la importación en catálogos. El folleto no lo demuestra | Se separa de copiar valores. [D] queda solo para «OPUS importa definiciones entre obras». En los catálogos y desde bibliotecas es [P] | Plan, §2, §4.6 y §13. Diseño, §3.12 | Folleto, págs. 13 y 21 |
| **9. Formato de los archivos** | Decisión 1 | No decía qué pasa en cada caso ni si se puede regresar | Una tabla con siete situaciones. No hay ruta de regreso, salvo un respaldo anterior. Se aclara que son reglas de NEODAPUS | Plan, §6. Diseño, §5.12 | §8.5. [P] |
| **10. Casos de prueba** | Sección 8 | Faltaban casos de daño, duplicados, homologación, cancelación y recuperación | De 27 a 43 casos. Cada uno revisa resultado, integridad y que nada quede a medias | Plan, §8 | No aplica |
| **13. RN‑65 y RN‑68** | Sección 12 | RN‑65 no decía sus límites y RN‑68 no hablaba de formato, moneda ni longitud | RN‑65 define el campo y RN‑68 mueve valores. Importar no trae valores; copiar no cambia definiciones | Plan, §4.6 y §12. Diseño, §5.12 | [D] y [P] separados en cada renglón |

## 2. Las 30 decisiones frente al dictamen

Ninguna está aprobada por Antonio.

| # | Asunto | Dictamen de ChatGPT | Qué cambió en el plan |
|---|---|---|---|
| 1 | Datos de cada campo | 1b es la opción correcta | De 1a a 1b |
| 2 | Mismo nombre en «Todos» y en un catálogo | Aprobar | Nada |
| 3 | Falta un dato en un calculado | Aprobar | Nada |
| 4 | Documentos al copiar | Ajustar | La casilla empieza sin marcar y no se recuerda. Se ven cantidad y tamaño |
| 5 | HEIC y otras codificaciones | Aprobar, conservando los bytes originales | Se dice que no se convierte nada |
| 6 | Respaldo .zip de bibliotecas | Aprobar, con identidad interna y sin sobrescribir ni fusionar por nombre | Se agregó |
| 7 | «Guardar una copia…» | Aprobar | Nada |
| 8 | Abrir en Windows | Ajustar | La marca de internet es un complemento, con sus límites |
| 9 | «THWN / 2» | Aprobar, sin ampliar la normalización | Se dice que no se agrega otra escritura |
| 10 | Nombres dentro de las fórmulas | Sin observación | Nada |
| 11 | Cambiar o eliminar un campo | Sin observación | Nada |
| 12 | Homologados e inactivos | Sin observación | Nada |
| 13 | Archivo vacío y nombres | Aprobar con precisión | Rutas, controles, invisibles, reservados y extensiones |
| 14 | El mismo documento dos veces | Ajustar | La huella avisa y los bytes deciden. Mismo nombre con otro contenido: entran los dos |
| 15 | Cambios hechos al abrir | Aprobar con precisión | Copia de solo lectura; el cambio entra como otro documento |
| 16 | Documento quitado | Ajustar sustancialmente | Cuatro niveles. No se promete borrado seguro |
| 17 | Quitar el documento de una cotización aplicada | Sin observación | Nada |
| 18 | Documento alterado o dañado | Aprobar con precisión | Alterado, ilegible y ausente. Ver sección 3 |
| 19 | «Guardar como» sin el original | Sin observación | Nada |
| 20 | Qué columnas se ven | Sin observación | Nada |
| 21 | Pegar desde Excel | Aplicar el cambio 2 | Diez reglas |
| 22 | Campos entre archivos | Aplicar el cambio 5 | Cinco condiciones |
| 23 | Comparar con la biblioteca | Mostrar diferencias, sin volverlas criterio | Se dice, y también que la cantidad de documentos no demuestra que sean iguales |
| 24 | Homologar | Mostrar lo que queda fuera y garantizar que regrese | Se nombra y no se borra |
| 25 | Dónde se definen los campos | Sin observación | Nada |
| 26 | Resultado de un calculado | Mantener como límite deliberado | Se listan las ausencias |
| 27 | Qué se captura en un campo | Aplicar el cambio 4 | 256 y 2 000 |
| 28 | Descripción de cada documento | Sin observación | Nada |
| 29 | Tareas largas | Definir cancelación segura y punto de compromiso | Un solo momento por tarea (Plan, §3.3) |
| 30 | Campo mal formado | Conservar el dato | Se conserva tal como vino, también al guardar |

«Sin observación» quiere decir que el dictamen no lo menciona. No quiere decir que esté aprobado.

## 3. Dónde chocan con reglas ya aprobadas

No cambié ninguna regla aprobada. Esto es lo que encontré:

**Un choque, resuelto a favor de la regla vigente**

- **Documento ausente (detalle 18).** El plan decía que la obra siempre abría. La regla vigente rechaza el archivo completo si a un documento le falta su contenido o mide otra cosa (Diseño, §8.4.7, y D‑036), y el programa ya lo hace. El plan se corrigió y la regla se queda.

**Cinco decisiones que sí cambiarían una regla aprobada, si Antonio las aprueba**

| Decisión | Regla de hoy | Qué cambiaría |
|---|---|---|
| 1b | RN‑65: nombre, tipo, decimales y fórmula | Más propiedades y un cambio de formato |
| 2 | RN‑66: nombre único «en su alcance» | Único también entre «Todos» y cada naturaleza |
| 5 | RN‑59: lista cerrada y textos en UTF‑8 | HEIC y otras codificaciones |
| 14 | RN‑57 usa la huella para integridad | Además, comparar los bytes para no repetir un documento |
| 22 | RN‑68: mismo nombre y tipo, desde la biblioteca | También formato, moneda y longitud, y desde otra obra |

**Una condición aplicada solo a los campos**

- **«Sin encabezados, el orden solo sugiere».** Para los campos, Pegar queda apagado hasta confirmar los destinos. Para los costos valen las reglas aprobadas: un solo importe pegado en la celda de costo elegida entra sin otra pregunta, después de la vista previa (D‑135 y RN‑07c ter). Pedir confirmación también ahí sería cambiar esa regla, y no lo hice.
- **Renglones rechazados.** D‑121 deja entrar los buenos y lista los malos. No choca con «sin operaciones parciales silenciosas», porque se dice antes y después.

## 4. Qué encontré al comprobar las condiciones

- **Un respaldo .zip puede llevar lo que quitaste.** El respaldo copia la base página por página, con su espacio libre. Lo vi en el código y lo repetí con una base de datos aparte: el contenido borrado seguía en la copia, y no en una escrita de nuevo. Está en el Plan, §3.1.
- **Rust y SQLite cuentan igual** los ejemplos de la sección 4.2 del Plan. La diferencia es el carácter nulo, donde SQLite deja de contar; por eso no se acepta.
- **Excel y el porcentaje.** Microsoft documenta que dar formato de porcentaje a una celda que ya tiene 10 la vuelve 1000%. Por eso se escribe `12.5%` y no `12.5`.
- **La marca de internet** solo existe en discos NTFS, según Microsoft, y no en FAT32.
- **«Actualizar precios desde Excel»** (págs. 243 y 244) no tenía renglón en el Roadmap. Se agregó sin etapa, junto con las fórmulas completas y las propiedades de los campos de la hoja.

`RESPUESTA_AUDITORIA_M1.2.8.md` se deja como registro. Donde no coincida con el Plan, vale el Plan: por ejemplo, el pegado, el folleto en los catálogos y cómo sale un porcentaje hacia Excel.

## 5. Lo que sigue sin poder verificarse

**Pide OPUS funcionando:**

- De qué moneda es el formato Moneda, y si Porcentaje se captura 12.5 o 0.125.
- Cómo cuenta la longitud, su máximo y si recorta.
- Qué formatos ofrece para texto, fecha y booleano.
- Si un calculado puede usar otro, qué da cuando falta un dato y qué argumentos lleva cada función.
- Si se puede pegar desde Excel en un campo personalizado.
- Si importar definiciones funciona con los campos de los catálogos, si trae valores o formato, qué hace con un nombre repetido y si acepta el catálogo general.
- Si al adjuntar guarda el archivo o su ruta, y qué hace con los documentos al copiar un recurso.
- Si OPUS 27 conserva lo que dice el manual de 2016.

**Pide Windows y Excel abierto,** y todavía no se prueba:

- Qué entrega Excel al copiar una celda con porcentaje y pocos decimales, y con otra configuración regional.
- Que `12.5%` entre como porcentaje en la versión que usa Antonio.
- Qué hace cada programa con la marca de internet.

**Pide construir primero:** los tiempos, la memoria y todo lo de la sección 8 del Plan. Nada de eso se ha programado.
