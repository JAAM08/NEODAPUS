# Trazabilidad de la revisión de M1.2.8

> **28/12/2026. M1.2.8 sigue sin aprobar y sin construir.** Este documento dice qué pasó con cada observación de la auditoría de ChatGPT sobre `795587e`, con los 13 cambios de `RESPUESTA_AUDITORIA_M1.2.8.md` (`be817db`) y con las 30 decisiones de `PLAN_M1.2.8.md`. Solo cambiaron documentos: ni código, ni migraciones, ni `main`.

**Cómo leer los dictámenes.** «Aprobado», «ajustar» y «conservar» son la opinión de ChatGPT, que Antonio trajo. No son una aprobación de Antonio. «Resuelto» quiere decir que **el documento ya dice la regla completa**; no que esté aprobada ni construida.

**No tengo OPUS funcionando.** Lo que se dice de OPUS sale del manual (Módulo 1, versión 2016) y del folleto Novedades OPUS 27. Leerlos no equivale a probar el programa. Las páginas son las impresas; en el PDF del manual son dos más.

**Marcas:** [D] documentado en OPUS. [R] deducido de algo documentado, y se dice de qué. [P] propuesta propia de NEODAPUS.

Los documentos se nombran así: **Plan** es `PLAN_M1.2.8.md`, **Diseño** es `DISEÑO_M1.2.md`, **Bitácora** es `BITACORA.md`, **Roadmap** es `ROADMAP_M1.md` y **Respuesta** es `RESPUESTA_AUDITORIA_M1.2.8.md`.

## 1. Matriz de correcciones

El número del hallazgo es el de la instrucción del 28/12/2026. «Sin observación» quiere decir que el dictamen anterior no lo mencionaba, no que estuviera aprobado. En «Autorización», **Sí** quiere decir que la regla forma parte de las 30 decisiones y la tiene que aprobar Antonio.

### 1.1 Las ocho obligatorias

| Hallazgo | Dictamen anterior | Corrección realizada | Documento | Sección | Referencia | Clasificación | Estado | Autorización |
|---|---|---|---|---|---|---|---|---|
| **1.1** Codificación de CSV y DXF (decisión 5) | Aprobado con condición; ahora, ajustar | Solo UTF‑8 y Windows‑1252. La primera se valida completa; la segunda solo es «compatible, no confirmada». Lo que no cabe se rechaza con su motivo. No se convierte, no se guarda la codificación y no hay selección manual, porque no cambiaría nada. La huella se calcula antes de revisar | Plan; Diseño | Plan §1, decisión 5, y §3.4. Diseño §5.12, RN‑59 | RN‑59 y RN‑57. OPUS solo dice «diferentes formatos», [D] pág. 121 | [P] | Resuelto | Sí, decisión 5 |
| **1.2** Fechas ambiguas al pegar (detalle 21) | Ajustar | 01/02/2026 enseña sus dos lecturas y la elige el usuario, una por una o por columna. Pegar está apagado mientras falte una. No se deduce por la región ni por las demás fechas. 01/25/2026, que antes detenía la columna, tiene una sola lectura y se valida normal | Plan; Diseño | Plan §4.7, regla 7 y tabla. Diseño §5.12, RN‑07 | RN‑07 a RN‑07e. Pegar: [D] pág. 60. Que alcance a los campos: [R], un campo es una columna (pág. 38) | [P] | Resuelto en los campos. **Pendiente** en las fechas del recurso | Sí, detalle 21. Aparte, 21F |
| **1.3** Correspondencia entre archivos (cambio 5, detalle 22) | Ajustar | No cuentan las mayúsculas; sí los acentos y la ñ. «Año» no es «Ano». Lo dudoso no pasa solo: el usuario elige el destino y se revisan igual tipo, formato, moneda y longitud. No se recorta ni se cambia el destino, y se dice uno por uno | Plan; Diseño | Plan §4.6. Diseño §5.12, RN‑68 | RN‑68, RN‑66 y §8.4.2 | [P] | Resuelto | Sí, detalle 22 |
| **1.4** Referencias en fórmulas (detalle 10) | Sin observación; ahora, ajustar | Sin corchetes, solo sistema; con corchetes, solo campos. Lista de reservados, mayúsculas, caracteres, espacios, choques, inexistentes y ambiguas. Cada referencia se liga al número interno de un campo con el analizador que ya existe. Sin funciones nuevas | Plan; Diseño | Plan §4.5.1. Diseño §5.12, RN‑65, referencias | RN‑65, RN‑66 y D‑031. OPUS arma fórmulas con nombres de campos, [D] págs. 35 a 38, sin decir estas reglas | [P] | Resuelto | Sí, detalle 10 |
| **1.5** Renombrar, eliminar y cambiar tipo (detalle 11) | Sin observación; ahora, ajustar | Renombrar cambia cada referencia ligada, por su posición, en un solo paso que se deshace. Eliminar se bloquea y nombra los calculados. Cambiar tipo se bloquea con cualquier valor capturado y nombra los recursos | Plan; Diseño | Plan §4.5.2. Diseño §5.12, RN‑65 y RN‑67 | RN‑67, RN‑71 y D‑031. No documentado en OPUS | [P] | Resuelto | Sí, detalle 11 |
| **1.6** Quitar el documento de una cotización aplicada (detalle 17) | Sin observación; ahora, ajustar | Solo se quita el documento. Precios, importes, proveedor, renglones e historial quedan idénticos. La confirmación enseña los precios aplicados desde esa cotización | Plan; Diseño | Plan §3.5. Diseño §5.12, RN‑41, RN‑42 y RN‑62 | RN‑41, RN‑42, RN‑62, §8.7 y D‑137, punto 2 | [P] | Resuelto | Sí, detalle 17 |
| **1.7** Integridad de los adjuntos (detalle 18). Caso A, sin contenido | Aprobado con precisión; ahora, ajustar | La obra no abre: es una inconsistencia de la estructura. Se quitó D‑036 como apoyo | Plan; Diseño; Bitácora | Plan §3.2. Diseño §5.12. Bitácora D‑174 | §8.4.7, puntos 3 y 4; §8.4.5; RN‑61 | [P] aprobado | Resuelto | No: es la regla vigente |
| **1.7** Caso B, otro tamaño | Aprobado con precisión; ahora, ajustar | **No se da por resuelto.** El diseño no menciona el tamaño; el programa rechaza la obra desde M1.2.1. Se dan las dos opciones, con la recomendación de tratarlo como alterado | Plan; Diseño | Plan §1, pregunta 18B, y §3.2 | §8.4.7 (no lo dice), RN‑57, §10 y `verify_data` | [P] por aprobar | **Pendiente** | **Sí: falta la decisión 18B** |
| **1.7** Caso C, huella distinta | Aprobado con precisión; ahora, ajustar | La obra abre; ese documento no. El respaldo se hace y lo nombra | Plan; Diseño | Plan §3.2 | RN‑57 y RN‑63 | No abrirlo: [P] aprobado. El respaldo: [P] por aprobar | Resuelto | Sí, detalle 18, por el respaldo |
| **1.7** Caso D, error de lectura | Aprobado con precisión; ahora, ajustar | No es ausencia ni alteración. Se puede reintentar y no se deja nada a medias | Plan; Diseño | Plan §3.2 y §3.6 | RN‑72 y D‑037 | [P] por aprobar | Resuelto | Sí, detalles 18 y 19 |
| **1.8** RN‑65 frente a RN‑68 (cambio 13) | Ajustar | Dos operaciones con el mismo nombre en los dos documentos: A, importar la definición; B, copiar valores. Si falta un campo se ofrece A, con su confirmación. B nunca crea ni cambia campos | Plan; Diseño | Plan §4.6. Diseño §5.12, «Vocabulario», RN‑65 y RN‑68 | RN‑65, RN‑68 y §10. Folleto pág. 13: definiciones entre obras, [D] | A entre obras: [D] y [P]. Lo demás: [P] | Resuelto | Sí, detalle 22 |

### 1.2 Pruebas, clasificación y detalles

| Hallazgo | Dictamen anterior | Corrección realizada | Documento | Sección | Referencia | Clasificación | Estado | Autorización |
|---|---|---|---|---|---|---|---|---|
| **2** Casos de prueba (cambio 10) | Ajustar | 44 casos críticos con preparación, acción, resultado, persistencia y deshacer. La cobertura se ve en la sección 2 | Plan | §8.1 a §8.5 | Diseño, §10 | [P] | Resuelto como especificación. Ninguno se ha ejecutado | No |
| **3.1** Choque de los adjuntos | Ajustar | Lo aprobado y lo nuevo quedan separados | Trazabilidad | §3.1 | §8.4.7 y RN‑57 | [P] | Parcial, por 18B | 18B |
| **3.2** Las cinco reglas | Ajustar | Ya no se presentan como choques. Cada una dice si modifica, amplía o agrega. La decisión 14 separa integridad, aviso y confirmación | Trazabilidad; Plan; Diseño | §3.2. Plan, detalle 14. Diseño §5.12, RN‑57 | RN‑57, RN‑59, RN‑65, RN‑66 y RN‑68 | [P] | Resuelto | Sí: 1b, 2, 5, 14 y 22 |
| **3.2** Costos ya aprobados | Conservar | Ninguna regla de los campos se extiende a los costos | Plan; Diseño | Plan §4.7 y CE‑07. Diseño §5.12, RN‑07 | RN‑07b a RN‑07e, D‑121 y D‑135 | [P] aprobado | Resuelto | No |
| **4.1** Homologados e inactivos (detalle 12) | Sin observación; ahora, precisar | Sustituido: solo consulta. Destino e inactivo: se editan. Al revertir, el sustituido se edita otra vez. Sin estados nuevos | Plan; Diseño | Plan §4.9. Diseño §5.12 | §4.5, RN‑49, RN‑53 y RN‑54 | [P] | Resuelto | Sí, detalle 12 |
| **4.2** «Guardar como» (detalle 19) | Sin observación; ahora, precisar | El original es el archivo de la obra o biblioteca. Si falta un contenido necesario se cancela todo, se dice cuál y el destino no se sustituye. Si no hace falta, continúa | Plan; Diseño | Plan §3.6 | RN‑72, RN‑73 y D‑052 | [P] | Resuelto | Sí, detalle 19 |
| **4.3** Columnas visibles (detalle 20) | Sin observación; ahora, probar | Se conserva la regla y se agrega la prueba de las ocho naturalezas | Plan | §4.8 y CF‑12 | RN‑64 | [P] | Resuelto | Sí, detalle 20 |
| **4.4** Dónde se definen (detalle 25) | Sin observación; ahora, precisar | Columna Alcance: «Todos los recursos» o la naturaleza | Plan; Diseño | Plan §4.8. Diseño §5.12, RN‑64 | RN‑64 | [P] | Resuelto | Sí, detalle 25 |
| **4.5** Descripción del documento (detalle 28) | Sin observación; ahora, precisar | 256 caracteres en un renglón, sin recortar. Editarla no cambia el documento | Plan; Diseño | Plan, detalle 28. Diseño §5.12 | §8.3; el diseño no fijaba límite | [P] | Resuelto | Sí, detalle 28 |
| **5.1** Excel y roadmap | Ajustar la redacción | Vínculo vivo, fuera. Por archivo, sigue en M1.9. Pegado puntual, en M1.2.8 y sin sustituir a los otros | Trazabilidad; Plan; Roadmap; Respuesta | §4, cambio 7. Plan §2. Roadmap, «Excel por archivo» | D‑137, punto 4. [D] págs. 122 a 134 | [D] lo de OPUS; [P] las etapas | Resuelto | No |
| **5.2** Marca de internet (decisión 8) | Ajustar | Depende del disco, de la carpeta y del programa. NTFS y UDF la pueden guardar; exFAT y FAT32 no. No garantiza vista protegida ni sustituye a un antivirus | Plan; Diseño; Trazabilidad | Plan, decisión 8. Diseño §5.12, RN‑60. Sección 6 | RN‑60. Documentación de Microsoft | [P] | Resuelto | Sí, decisión 8 |
| **5.3** Etiquetas | Conservar | Ninguna regla propia lleva [D]. Se dice que leer no es probar | Los seis | Plan, inicio y §13. Este documento, inicio y §8 | Diseño, §0.4 | No aplica | Resuelto | No |
| **6** Seis documentos | No aplica | Los seis se corrigieron. Lo histórico se conserva: D‑173 no cambió y D‑174 dice qué se corrigió | Los seis | Bitácora D‑174. Diseño, revisión 2.26 | D‑173 | No aplica | Resuelto | No |

## 2. Qué caso comprueba cada prueba pedida

| Tema | Prueba pedida | Caso del Plan, §8 |
|---|---|---|
| Campos y fórmulas | Reservados | CF‑01 |
| Campos y fórmulas | Choque entre variable y campo | CF‑02 |
| Campos y fórmulas | Acentos y nombres parecidos | CF‑03 y CF‑06 |
| Campos y fórmulas | Referencias inexistentes y ambiguas | CF‑04 y CF‑05 |
| Campos y fórmulas | Renombrar con varias fórmulas y resultados correctos después | CF‑06 y CF‑08 |
| Campos y fórmulas | Deshacer el renombrado | CF‑07 |
| Campos y fórmulas | Eliminar un campo usado; quitar antes la fórmula | CF‑09 |
| Campos y fórmulas | Cambio de tipo con valores | CF‑10 y CF‑11 |
| Campos y fórmulas | Visibilidad en las ocho naturalezas | CF‑12 |
| Excel | 01/02/2026 | CE‑01 |
| Excel | Elegir la lectura | CE‑02 y CE‑04 |
| Excel | Cancelar si no se resuelve | CE‑03 |
| Excel | Pegado completo y deshacer | CE‑05 |
| Excel | Encabezados engañosos o ambiguos | CE‑06 |
| Excel | Que los costos sigan igual | CE‑07 |
| Copia e importación | «Año» y «Ano» | CT‑01 y CT‑02 |
| Copia e importación | Tipos incompatibles | CT‑03 |
| Copia e importación | Longitud insuficiente | CT‑04 |
| Copia e importación | Monedas distintas | CT‑05 |
| Copia e importación | Crear la definición que falta | CT‑06 |
| Copia e importación | Copiar sin cambiar el esquema | CT‑07 |
| Adjuntos | Repetido con bytes idénticos | CA‑01 |
| Adjuntos | Mismo nombre, bytes diferentes | CA‑02 |
| Adjuntos | Huella alterada | CA‑03 |
| Adjuntos | Contenido ausente | CA‑04 |
| Adjuntos | Tamaño distinto | CA‑05. **Su resultado depende de 18B** |
| Adjuntos | Error de acceso o lectura | CA‑06, CA‑08 y CA‑09 |
| Adjuntos | Quitar el documento de una cotización aplicada, con los datos económicos idénticos | CA‑07 |
| Adjuntos | Codificación de los textos | CA‑10 |
| Adjuntos | Homologado, inactivo y revertido | CA‑11 |
| Adjuntos | Descripción | CA‑12 |
| Migraciones | Obra 8 a 9 | CM‑01 |
| Migraciones | Biblioteca 3 a 4 | CM‑02 |
| Migraciones | Fallo simulado y reversión completa | CM‑03 y CM‑04 |
| Migraciones | El original no se toca | CM‑05 |
| Migraciones | Sin destinos parciales o corruptos | CM‑06 |

Son casos escritos, no resultados. Cuentan como cobertura cuando existan y pasen.

## 3. Reglas aprobadas y decisiones nuevas

No cambié ninguna regla aprobada.

### 3.1 Adjuntos dañados

| Parte | ¿Ya está aprobada? | Dónde |
|---|---|---|
| Un adjunto sin contenido impide abrir la obra | Sí | Diseño, §8.4.7, puntos 3 y 4. El programa lo hace |
| Si la huella no coincide, se avisa y ese adjunto no se abre | Sí | RN‑57 |
| Un adjunto con otro tamaño impide abrir la obra | **No está escrito.** Lo hace el programa desde M1.2.1 | `catalog_schema.rs`, `verify_data`. **Pregunta 18B** |
| Un error de lectura se distingue de lo demás | No, se propone | Detalle 18 |
| El respaldo lleva un documento alterado y lo nombra | No, se propone | Detalle 18 |

**La cita equivocada.** La versión anterior apoyaba el primer renglón en D‑036. D‑036 trata de cómo se leen los números guardados al abrir. §8.4.7 la menciona solo para decir que un archivo dañado se rechaza «con el mismo tratamiento» que un dato ilegible; no es una regla de adjuntos. El choque del que hablaba esa versión, que el plan dejaba abrir siempre la obra, era con §8.4.7, y se resolvió a favor de §8.4.7.

### 3.2 Cinco decisiones que tocarían una regla aprobada

**No son cinco contradicciones.** Cada una pide su propia autorización.

| Decisión | Regla | Qué es | Qué cambiaría |
|---|---|---|---|
| 1b | RN‑65 | **Modifica** el contrato de los campos | Más propiedades y un cambio de formato de los archivos |
| 2 | RN‑66 | **Modifica** la unicidad, para evitar ambigüedad | Único también entre «Todos» y cada naturaleza |
| 5 | RN‑59 | **Amplía** lo que se admite | HEIC, y textos en Windows‑1252 |
| 14 | RN‑57 | **Agrega** una función. No contradice la integridad | Avisar de un documento repetido |
| 22 | RN‑68 | **Amplía** los criterios y las fuentes de la copia | Formato, moneda, longitud y destino elegido; desde otra obra y hacia la biblioteca |

**En la decisión 14 hay tres cosas distintas:**

1. **La huella como control de integridad:** dice si un documento cambió. Es RN‑57 y no se toca.
2. **La huella como aviso:** dos iguales en el mismo dueño son un posible repetido. Es nuevo.
3. **La comparación byte por byte:** confirma antes de no agregar la copia. Es nuevo.

### 3.3 Diferencias que conviene conocer

- **Fechas del recurso.** Se pegan como se aprobó en M1.2.4 (día/mes, con el mes en letra; riesgo conocido 5 de su cierre). La regla nueva es solo de los campos. Pregunta 21F.
- **Costos sin encabezado.** Un solo importe pegado en la celda de costo elegida sigue entrando sin otra pregunta (D‑135 y RN‑07c ter). Pedir confirmación también ahí cambiaría esa regla.
- **Renglones rechazados.** D‑121 deja entrar los buenos y lista los malos. No es una operación parcial silenciosa, porque se dice antes y después. Una fecha ambigua no rechaza el renglón: detiene el bloque.
- **Cambiar el tipo.** La instrucción pide bloquearlo con valores incompatibles. El plan conserva lo que ya decía el detalle 11, que es más estricto: con cualquier valor capturado se bloquea, porque nada se convierte.
- **Nombres dentro de un archivo.** «Límite» y «Limite» siguen sin caber juntos (RN‑66, con `norm_v1`), aunque al copiar entre archivos no se correspondan solos. Las dos reglas evitan un error distinto.

## 4. Los 13 cambios de la primera auditoría

### Seis con dictamen de aprobar

Se incorporaron como estaban propuestos, con las condiciones del dictamen.

| Cambio | Decisión o detalle | Qué quedó | Dónde | Referencia |
|---|---|---|---|---|
| **1. Propiedades de los campos** | Decisión 1 | Opción 1b: Descripción, Comentario, Longitud y Formato, con las condiciones de longitud, porcentaje y moneda | Plan, §1 y §4.2 a §4.4. Diseño, §3.12 y §5.12 | Propiedades [D] págs. 35 y 38. Reglas [P] |
| **3. Alcance de los calculados** | Detalle 26 | Resultado numérico como límite deliberado de esta entrega. Se listan las ausencias y no se afirma paridad | Plan, detalle 26 y §4.5.3. Diseño, §5.12. Roadmap, un renglón sin etapa | [D] págs. 12 y 35 a 38 |
| **7. Funciones excluidas** | Sección 2 | Tres cosas separadas. **Liga Office con vínculo vivo:** fuera, D‑137. **Importar y exportar por archivo:** no está excluido, sigue en M1.9. **Pegado puntual:** en M1.2.8 para los campos, sin sustituir a los otros dos | Plan, §2, «Qué queda fuera». Roadmap, «Excel por archivo» y S‑06 | D‑137, punto 4. [D] págs. 122 a 134 |
| **8. Clasificación de reglas** | Sección 4 | Las reglas propias de los calculados llevan [P] | Plan, §4.5 | [P]; el manual no las menciona |
| **11. Orden de trabajo** | Sección 9 | La misma secuencia de nueve pasos. Las reglas van en el paso 1, y el renombrado y el pegado en el 6 | Plan, §9 | No aplica |
| **12. Riesgos monetarios** | Sección 11 | El riesgo de confundir un campo de dinero con un precio, y sus precauciones | Plan, §4.4 y §11 | [P] |

### Siete con dictamen de ajustar

| Cambio | Decisión o detalle | Qué estaba incompleto o mal | Corrección | Dónde | Referencia | Estado |
|---|---|---|---|---|---|---|
| **2. Pegado desde Excel** | Detalle 21 | Se apoyaba en reconocer encabezados. Sin encabezado no pedía confirmar, y no hablaba de configuración regional | Once reglas: vista previa siempre, destino visible y editable, el encabezado y el orden solo sugieren, «Precio» se pregunta, revisión completa de cada valor, nada a medias en silencio y un solo Ctrl+Z. **28/12:** una fecha con dos lecturas la elige el usuario | Plan, §4.7 y §8.2. Diseño, §5.12 | Pegar por posición: [D] pág. 60. Que alcance a los campos: [R]. Reglas: [P] | Resuelto en los campos. Pendiente 21F para las fechas del recurso |
| **4. Longitud** | Detalle 27 | Decía «letras» sin definir cómo se cuentan | Puntos de código Unicode del texto que se guarda, con ejemplos. La misma función en captura, pegado, importación y copia. 256 y 2 000. No recorta. Reducir dice qué recursos lo impiden | Plan, §4.2. Diseño, §5.12 | 256: [D] págs. 35 y 38. Lo demás: [P] | Resuelto |
| **5. Copiar campos entre archivos** | Detalle 22 | Solo decía que contaban la moneda y la longitud | Cinco condiciones: nombre, tipo, formato, moneda y longitud. No se recorta ni se cambia el campo del destino. Los que no pasan se dicen uno por uno. **28/12:** los acentos y la ñ cuentan, y lo dudoso lo elige el usuario | Plan, §4.6. Diseño, §5.12 | RN‑68 y RN‑66. [P]; no documentado en OPUS | Resuelto |
| **6. Importar definiciones** | Sección 2 | Marcaba [D] la importación en catálogos. El folleto no lo demuestra | Se separa de copiar valores. [D] queda solo para «OPUS importa definiciones entre obras». En los catálogos y desde bibliotecas es [P] | Plan, §2, §4.6 y §13. Diseño, §3.12 | Folleto, págs. 13 y 21 | Resuelto |
| **9. Formato de los archivos** | Decisión 1 | No decía qué pasa en cada caso ni si se puede regresar | Una tabla con siete situaciones. No hay ruta de regreso, salvo un respaldo anterior. Se aclara que son reglas de NEODAPUS. **28/12:** los cinco pasos del cambio y qué pasa si falla | Plan, §6 y §8.5. Diseño, §5.12 | §8.5. [P] | Resuelto |
| **10. Casos de prueba** | Sección 8 | Faltaban casos de daño, duplicados, homologación, cancelación y recuperación | **28/12:** 44 casos críticos, con preparación, acción, resultado, persistencia y deshacer, y otros 39. Ver la sección 2 | Plan, §8 | No aplica | Resuelto como especificación; ninguno ejecutado |
| **13. RN‑65 y RN‑68** | Sección 12 | RN‑65 no decía sus límites y RN‑68 no hablaba de formato, moneda ni longitud | RN‑65 define el campo y RN‑68 mueve valores. Importar no trae valores; copiar no crea ni cambia definiciones. **28/12:** si falta un campo se ofrece importar su definición, que es otra operación con su confirmación | Plan, §4.6 y §12. Diseño, §5.12 | [D] y [P] separados en cada renglón | Resuelto |

## 5. Las 30 decisiones frente al dictamen

Ninguna está aprobada por Antonio.

| # | Asunto | Dictamen de ChatGPT (el más reciente) | Cómo queda en el plan |
|---|---|---|---|
| 1 | Datos de cada campo | 1b es la opción correcta | De 1a a 1b |
| 2 | Mismo nombre en «Todos» y en un catálogo | Aprobar | Sin cambios |
| 3 | Falta un dato en un calculado | Aprobar | Sin cambios |
| 4 | Documentos al copiar | Ajustar | La casilla empieza sin marcar y no se recuerda. Se ven cantidad y tamaño |
| 5 | HEIC y otras codificaciones | Ajustar: falta el contrato de codificación | HEIC, y en los textos solo UTF‑8 y Windows‑1252. Plan, §3.4 |
| 6 | Respaldo .zip de bibliotecas | Aprobar, con identidad interna y sin sobrescribir ni fusionar por nombre | Se agregó |
| 7 | «Guardar una copia…» | Aprobar | Sin cambios |
| 8 | Abrir en Windows | Mantener y precisar | Dónde se conserva la marca y dónde no |
| 9 | «THWN / 2» | Aprobar, sin ampliar la normalización | Se dice que no se agrega otra escritura |
| 10 | Nombres dentro de las fórmulas | Ajustar | Reservados, caracteres, referencias inexistentes y ambiguas. Plan, §4.5.1 |
| 11 | Cambiar o eliminar un campo | Ajustar | Cómo se renombra, qué bloquea eliminar y cambiar el tipo. Plan, §4.5.2 |
| 12 | Homologados e inactivos | Conservar y precisar | Sustituido, destino y revertido. Plan, §4.9 |
| 13 | Archivo vacío y nombres | Aprobar con precisión | Rutas, controles, invisibles, reservados y extensiones |
| 14 | El mismo documento dos veces | Ajustar la clasificación | Función aparte de la integridad |
| 15 | Cambios hechos al abrir | Aprobar con precisión | Copia de solo lectura; el cambio entra como otro documento |
| 16 | Documento quitado | Ajustar sustancialmente | Cuatro niveles. No se promete borrado seguro |
| 17 | Quitar el documento de una cotización aplicada | Ajustar | No cambia ningún dato económico. Plan, §3.5 |
| 18 | Documento alterado o dañado | Ajustar | Cuatro casos. **El B queda pendiente: 18B.** Plan, §3.2 |
| 19 | «Guardar como» sin el original | Conservar y precisar | Qué es el original y qué se cancela. Plan, §3.6 |
| 20 | Qué columnas se ven | Conservar y probar | Prueba para las ocho naturalezas, CF‑12 |
| 21 | Pegar desde Excel | Ajustar | Fechas ambiguas. Las del recurso quedan en la pregunta **21F.** Plan, §4.7 |
| 22 | Campos entre archivos | Ajustar | Nombres sin duda, elección a mano y dos operaciones. Plan, §4.6 |
| 23 | Comparar con la biblioteca | Mostrar diferencias, sin volverlas criterio | Se dice, y también que la cantidad de documentos no demuestra que sean iguales |
| 24 | Homologar | Mostrar lo que queda fuera y garantizar que regrese | Se nombra y no se borra |
| 25 | Dónde se definen los campos | Conservar y precisar | Columna Alcance. Plan, §4.8 |
| 26 | Resultado de un calculado | Mantener como límite deliberado | Se listan las ausencias |
| 27 | Qué se captura en un campo | Aplicar el cambio 4 | 256 y 2 000 |
| 28 | Descripción de cada documento | Precisar | 256 caracteres en un renglón. Plan, detalle 28 |
| 29 | Tareas largas | Definir cancelación segura y punto de compromiso | Un solo momento por tarea (Plan, §3.3) |
| 30 | Campo mal formado | Conservar el dato | Se conserva tal como vino, también al guardar |

## 6. Qué encontré al comprobar las condiciones

- **D‑036 estaba mal citada.** Ver la sección 3.1.
- **El programa revisa el tamaño de cada adjunto al abrir,** y su prueba también (`tests_files.rs`). El diseño no lo dice. De ahí sale 18B.
- **`norm_v1` ya distingue la ñ, pero no los acentos.** «Año» y «Ano» ya eran nombres distintos en el programa; «Límite» y «Limite» no. El plan decía «sin distinguir acentos», y eso es lo que se corrigió.
- **El analizador de fórmulas ya separa cada referencia** y distingue lo que va entre corchetes. No hace falta otro. Los nombres de campo de los catálogos aceptan hoy corchetes y saltos de línea; los de la hoja no.
- **Al renombrar un campo de la hoja, el programa reemplaza texto** (`app/fields.rs`). Lo leí, no lo probé. La hoja no es de M1.2.8; quedó en el Roadmap como mejora no bloqueante.
- **Cinco bytes no existen en Windows‑1252** (81, 8D, 8F, 90 y 9D). Un texto en la página 850 puede pasar como Windows‑1252: lo comprobé con «Límite año». Por eso se dice «no confirmada».
- **Autodesk advierte que AutoCAD no mantiene al día** la página de códigos que declara un DXF.
- **La marca de internet** necesita un sistema de archivos con flujos alternativos. Microsoft lista NTFS y UDF con ellos, y exFAT y FAT32 sin ellos. También se puede perder al copiar.
- **Un respaldo .zip puede llevar lo que quitaste.** Copia la base página por página, con su espacio libre. Lo vi en el código y lo repetí con una base de datos aparte. Está en el Plan, §3.1.
- **Rust y SQLite cuentan igual** los ejemplos de la sección 4.2 del Plan. La diferencia es el carácter nulo, donde SQLite deja de contar; por eso no se acepta.
- **Excel y el porcentaje.** Microsoft documenta que dar formato de porcentaje a una celda que ya tiene 10 la vuelve 1000%. Por eso se escribe `12.5%` y no `12.5`.
- **«Actualizar precios desde Excel»** (págs. 243 y 244) no tenía renglón en el Roadmap. Se agregó sin etapa, junto con las fórmulas completas y las propiedades de los campos de la hoja.

La Respuesta se deja como registro, con una nota al inicio que dice qué puntos ya no valen. Donde no coincida con el Plan, vale el Plan.

## 7. Qué queda pendiente

**Parcial**

- **Adjunto de otro tamaño** (1.7, caso B, y 3.1). Falta la decisión 18B. Mientras, vale lo que hace el programa.
- **Fechas del recurso al pegar** (1.2). Resuelto en los campos. Extenderlo cambia un comportamiento aprobado: decisión 21F.

**Decisiones que requieren autorización de Antonio**

- Las 30 del Plan. Cinco tocan una regla aprobada: 1b, 2, 5, 14 y 22.
- 18B y 21F.
- Después de medir, los límites de tiempo y memoria. Y, cada una aparte, construir y pasar a `main`.

**Mejoras no bloqueantes, sin etapa**

- Renombrar los campos de la hoja por referencia y no por texto.
- Las propiedades de la decisión 1b en los campos de la hoja.
- Fórmulas con condiciones, textos y fechas.
- Actualizar precios desde un archivo de Excel.

## 8. Lo que sigue sin poder verificarse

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
- Qué hace cada programa con la marca de internet, y en qué carpetas se conserva.
- Con qué codificación guardan sus CSV y DXF las versiones de Excel y AutoCAD que usa Antonio.

**Pide construir primero:** los tiempos, la memoria y todo lo de la sección 8 del Plan. Nada de eso se ha programado.
