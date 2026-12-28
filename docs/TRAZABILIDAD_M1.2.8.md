# Trazabilidad de la revisión de M1.2.8

> **28/12/2026, 09:38, hora de México. Antonio autorizó las 30 decisiones y la construcción en `revision/m1.2.8`: «Las 30 y construir» (D‑177).** `main` no está incluida. Lo que sigue es el registro de las auditorías, como quedó antes de esa autorización: donde dice que algo falta autorizar o está sin construir, habla de ese momento. La tabla de la sección 5 sí está al día.

> **28/12/2026. Cierre documental. M1.2.8 está pendiente de la autorización final de Antonio y sin construir.** Este documento dice qué pasó con cada observación de las auditorías de ChatGPT sobre `11ba4b4` (la final), `bfba5d0` y `795587e`, con los 13 cambios de `RESPUESTA_AUDITORIA_M1.2.8.md` (`be817db`) y con las 30 decisiones de `PLAN_M1.2.8.md`. Solo cambiaron documentos: ni código, ni migraciones, ni `main`. Ninguna prueba se ha ejecutado.

> **18B y 21F están decididas:** 18B, opción b; 21F, opción a. Antonio encargó elegirlas con esta línea: «La decisión 18B y 21F. Toma la mejor opción de acuerdo a como lo maneje OPUS» (D‑175), y después las dejó como vigentes en su instrucción de cierre (D‑176). Ya no se preguntan. Eso no aprueba ninguna de las 30. Qué dice OPUS y qué se descartó está en la sección 3.4.

**Cómo leer los dictámenes.** «Aprobado», «ajustar» y «conservar» son la opinión de ChatGPT, que Antonio trajo. No son una aprobación de Antonio.

**Cómo leer el estado:**

- **Resuelto documentalmente:** los documentos ya dicen la regla completa. No quiere decir aprobada, construida ni probada.
- **Pendiente de decisión de Antonio:** falta que la autorice.
- **Pendiente de implementación y ejecución:** es una especificación. Vale para los 44 casos.
- **Mejora no bloqueante:** puede esperar y no es de M1.2.8.

**No tengo OPUS funcionando.** Lo que se dice de OPUS sale del manual (Módulo 1, versión 2016) y del folleto Novedades OPUS 27. Leerlos no equivale a probar el programa. Las páginas son las impresas; en el PDF del manual son dos más.

**Marcas:** [D] documentado en OPUS. [R] deducido de algo documentado, y se dice de qué. [P] propuesta propia de NEODAPUS.

Los documentos se nombran así: **Plan** es `PLAN_M1.2.8.md`, **Diseño** es `DISEÑO_M1.2.md`, **Bitácora** es `BITACORA.md`, **Roadmap** es `ROADMAP_M1.md` y **Respuesta** es `RESPUESTA_AUDITORIA_M1.2.8.md`.

## 1. Matriz de correcciones

El número del hallazgo es el de cada instrucción. «Sin observación» quiere decir que el dictamen anterior no lo mencionaba, no que estuviera aprobado. En «Autorización», **Sí** quiere decir que falta que Antonio autorice lo que ese número propone; la regla base ya está aprobada.

### 1.1 Auditoría sobre `bfba5d0`

| Hallazgo | Dictamen anterior | Corrección realizada | Documento | Sección | Referencia | Clasificación | Estado | Autorización |
|---|---|---|---|---|---|---|---|---|
| **1** Las 30 no son del todo nuevas | Se decían todas pendientes; ajustar | Una tabla con la regla base ya aprobada, lo que se propone, si modifica, amplía o es nueva, y su autorización. La base no se vuelve a preguntar | Plan; Trazabilidad; Diseño | Plan §1, primera tabla. Sección 5 de este documento. Diseño §5.12, inicio | Cada regla en su renglón | [P] | Resuelto documentalmente | Sí, solo lo que se propone |
| **2** CF‑10, tipo con valores | Ajustar | Escenarios aparte para «12», 0, No y $0.00, y uno vacío | Plan | §8.1 y §4.5.2 | RN‑65 y detalle 11 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Detalle 11 |
| **2** CA‑06, error de lectura | Ajustar | Falla provocada y repetible en vez de desconectar una USB. Cuatro mensajes distintos, sin temporales | Plan | §8.4 y §3.2, caso D | RN‑72 y detalle 18 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Detalle 18 |
| **2** CA‑08, «Guardar como» y .zip | Ajustar | La falla ocurre a la mitad de un contenido. Original y destino idénticos, sin temporales y sin .zip incompleto | Plan | §8.4 y §3.6 | RN‑72, D‑046 y D‑052 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Detalle 19 |
| **2** CA‑12, descripción | Ajustar | 256 entra; 257 y el salto se rechazan completos. Editar, borrar, Ctrl+Z, Ctrl+Y, guardar y reabrir, con el documento intacto | Plan | §8.4 | §8.3 y detalle 28 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Detalle 28 |
| **2** CM‑01, obra 8 a 9 | Ajustar | Un programa aparte compara todo lo que lleva la obra, no solo el costo directo | Plan | §8.5 y §6 | Diseño, §8.5 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Decisión 1 |
| **2** CM‑04, interrupciones | Ajustar | Cinco momentos y dos maneras: programa terminado de golpe y pérdida de energía simulada. Solo un 8 íntegro o un 9 íntegro. El corte de luz real es una prueba a mano, aparte | Plan | §8.5 y §6 | RN‑72 y D‑037 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Decisión 1 |
| **3** 18B, otro tamaño | Pendiente | Elegida la b: la obra abre y solo se bloquea ese documento. La a queda escrita como descartada. RN‑57 no cambia | Plan; Diseño; Bitácora | Plan §1, 18B, y §3.2. Diseño §5.12. Bitácora D‑175 | OPUS no lo documenta. RN‑57, §8.4.7 y §10 | [P] | Resuelto documentalmente. Mientras no se construya, el programa rechaza la obra | Elegida por encargo de Antonio |
| **4** 21F, fechas del recurso | Pendiente | Elegida la a: siguen en día/mes/año, sin preguntar. La b queda escrita como descartada | Plan; Diseño; Bitácora | Plan §1, 21F, y §4.7. Diseño §5.12. Bitácora D‑175 | Fechas en día/mes/año: [D] figuras de las págs. 121 y 140 | [P] aprobado en M1.2.4. Que OPUS las lea en ese orden: [R] | Resuelto documentalmente | Elegida por encargo de Antonio. No cambia nada de hoy |
| **4** Tres fechas de ejemplo | Confirmado | 01/25/2026 se acepta, 01/02/2026 es ambigua, y las imposibles o incompletas se rechazan. Vale para los campos personalizados | Plan | §4.7, CE‑01 y CE‑04 | Detalle 21 | [P] | Resuelto documentalmente | Detalle 21 |
| **5** Criterios confirmados | Confirmado | 0, No y $0.00 son valores. «Límite» y «Limite» chocan dentro de un archivo y no se corresponden solos entre dos | Plan | §4.5.2, §4.6, CF‑03, CF‑10 y CT‑02 | RN‑66, RN‑68 y §8.4.2 | [P] | Resuelto documentalmente | Detalles 11, 22 y 27 |
| **6** Trazabilidad de los casos | Ajustar | La sección 2 dice qué comprueba cada caso | Trazabilidad | Sección 2 | Plan, §8 | No aplica | Resuelto documentalmente | No |
| **7** Seis documentos | Ajustar | Los seis se sincronizaron. D‑174 no se tocó | Los seis | Bitácora D‑175. Diseño, revisión 2.27 | D‑173 y D‑174 | No aplica | Resuelto documentalmente | No |
| **8** Alcance | Conservar | No se agregó ninguna función | Plan; Roadmap | Plan §2, «Qué queda fuera» | D‑137 | No aplica | Resuelto documentalmente | No |
| **9** Etiquetas | Conservar | Se separa lo que se ve en una figura de OPUS, [D]; lo que se deduce, [R]; y lo nuestro, [P] | Plan; Trazabilidad | Plan §13. Sección 3.4 | Diseño, §0.4 | No aplica | Resuelto documentalmente | No |
| **10** Revisión cruzada | Pedida | Encontró dos errores, ya corregidos. Ver la sección 3.5 | Plan; Diseño | Plan, detalle 30, §12 y §13 | D‑021 y D‑036 | [P] | Resuelto documentalmente | Detalle 30 |

### 1.2 Auditoría sobre `795587e`: las ocho obligatorias

| Hallazgo | Dictamen anterior | Corrección realizada | Documento | Sección | Referencia | Clasificación | Estado | Autorización |
|---|---|---|---|---|---|---|---|---|
| **1.1** Codificación de CSV y DXF (decisión 5) | Aprobado con condición; ahora, ajustar | Solo UTF‑8 y Windows‑1252. La primera se valida completa; la segunda solo es «compatible, no confirmada». Lo que no cabe se rechaza con su motivo. No se convierte, no se guarda la codificación y no hay selección manual, porque no cambiaría nada. La huella se calcula antes de revisar | Plan; Diseño | Plan §1, decisión 5, y §3.4. Diseño §5.12, RN‑59 | RN‑59 y RN‑57. OPUS solo dice «diferentes formatos», [D] pág. 121 | [P] | Resuelto documentalmente | Sí, decisión 5 |
| **1.2** Fechas ambiguas al pegar (detalle 21) | Ajustar | 01/02/2026 enseña sus dos lecturas y la elige el usuario, una por una o por columna. Pegar está apagado mientras falte una. No se deduce por la región ni por las demás fechas. 01/25/2026, que antes detenía la columna, tiene una sola lectura y se valida normal | Plan; Diseño | Plan §4.7, regla 7 y tabla. Diseño §5.12, RN‑07 | RN‑07 a RN‑07e. Pegar: [D] pág. 60. Que alcance a los campos: [R], un campo es una columna (pág. 38) | [P] | Resuelto documentalmente. En las fechas del recurso, 21F: siguen como hoy | Sí, detalle 21 |
| **1.3** Correspondencia entre archivos (cambio 5, detalle 22) | Ajustar | No cuentan las mayúsculas; sí los acentos y la ñ. «Año» no es «Ano». Lo dudoso no pasa solo: el usuario elige el destino y se revisan igual tipo, formato, moneda y longitud. No se recorta ni se cambia el destino, y se dice uno por uno | Plan; Diseño | Plan §4.6. Diseño §5.12, RN‑68 | RN‑68, RN‑66 y §8.4.2 | [P] | Resuelto documentalmente | Sí, detalle 22 |
| **1.4** Referencias en fórmulas (detalle 10) | Sin observación; ahora, ajustar | Sin corchetes, solo sistema; con corchetes, solo campos. Lista de reservados, mayúsculas, caracteres, espacios, choques, inexistentes y ambiguas. Cada referencia se liga al número interno de un campo con el analizador que ya existe. Sin funciones nuevas | Plan; Diseño | Plan §4.5.1. Diseño §5.12, RN‑65, referencias | RN‑65, RN‑66 y D‑031. OPUS arma fórmulas con nombres de campos, [D] págs. 35 a 38, sin decir estas reglas | [P] | Resuelto documentalmente | Sí, detalle 10 |
| **1.5** Renombrar, eliminar y cambiar tipo (detalle 11) | Sin observación; ahora, ajustar | Renombrar cambia cada referencia ligada, por su posición, en un solo paso que se deshace. Eliminar se bloquea y nombra los calculados. Cambiar tipo se bloquea con cualquier valor capturado y nombra los recursos | Plan; Diseño | Plan §4.5.2. Diseño §5.12, RN‑65 y RN‑67 | RN‑67, RN‑71 y D‑031. No documentado en OPUS | [P] | Resuelto documentalmente | Sí, detalle 11 |
| **1.6** Quitar el documento de una cotización aplicada (detalle 17) | Sin observación; ahora, ajustar | Solo se quita el documento. Precios, importes, proveedor, renglones e historial quedan idénticos. La confirmación enseña los precios aplicados desde esa cotización | Plan; Diseño | Plan §3.5. Diseño §5.12, RN‑41, RN‑42 y RN‑62 | RN‑41, RN‑42, RN‑62, §8.7 y D‑137, punto 2 | [P] | Resuelto documentalmente | Sí, detalle 17 |
| **1.7** Integridad de los adjuntos (detalle 18). Caso A, sin contenido | Aprobado con precisión; ahora, ajustar | La obra no abre: es una inconsistencia de la estructura. Se quitó D‑036 como apoyo | Plan; Diseño; Bitácora | Plan §3.2. Diseño §5.12. Bitácora D‑174 | §8.4.7, puntos 3 y 4; §8.4.5; RN‑61 | [P] aprobado | Resuelto documentalmente | No: es la regla vigente |
| **1.7** Caso B, otro tamaño | Aprobado con precisión; ahora, ajustar | El diseño no menciona el tamaño; el programa rechaza la obra desde M1.2.1. Se elige tratarlo como alterado | Plan; Diseño | Plan §1, 18B, y §3.2 | §8.4.7 (no lo dice), RN‑57, §10 y `verify_data` | [P] | Resuelto documentalmente | 18B, elegida por encargo de Antonio |
| **1.7** Caso C, huella distinta | Aprobado con precisión; ahora, ajustar | La obra abre; ese documento no. El respaldo se hace y lo nombra | Plan; Diseño | Plan §3.2 | RN‑57 y RN‑63 | No abrirlo: [P] aprobado. El respaldo: [P] por aprobar | Resuelto documentalmente | Sí, detalle 18, por el respaldo |
| **1.7** Caso D, error de lectura | Aprobado con precisión; ahora, ajustar | No es ausencia ni alteración. Se puede reintentar y no se deja nada a medias | Plan; Diseño | Plan §3.2 y §3.6 | RN‑72 y D‑037 | [P] por aprobar | Resuelto documentalmente | Sí, detalles 18 y 19 |
| **1.8** RN‑65 frente a RN‑68 (cambio 13) | Ajustar | Dos operaciones con el mismo nombre en los dos documentos: A, importar la definición; B, copiar valores. Si falta un campo se ofrece A, con su confirmación. B nunca crea ni cambia campos | Plan; Diseño | Plan §4.6. Diseño §5.12, «Vocabulario», RN‑65 y RN‑68 | RN‑65, RN‑68 y §10. Folleto pág. 13: definiciones entre obras, [D] | A entre obras: [D] y [P]. Lo demás: [P] | Resuelto documentalmente | Sí, detalle 22 |

### 1.3 Auditoría sobre `795587e`: pruebas, clasificación y detalles

| Hallazgo | Dictamen anterior | Corrección realizada | Documento | Sección | Referencia | Clasificación | Estado | Autorización |
|---|---|---|---|---|---|---|---|---|
| **2** Casos de prueba (cambio 10) | Ajustar | 44 casos críticos con preparación, acción, resultado, persistencia y deshacer. La cobertura se ve en la sección 2 | Plan | §8.1 a §8.5 | Diseño, §10 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | No |
| **3.1** Choque de los adjuntos | Ajustar | Lo aprobado y lo nuevo quedan separados | Trazabilidad | §3.1 | §8.4.7 y RN‑57 | [P] | Resuelto documentalmente | 18B, elegida por encargo |
| **3.2** Las cinco reglas | Ajustar | Ya no se presentan como choques. Cada una dice si modifica, amplía o agrega. La decisión 14 separa integridad, aviso y confirmación | Trazabilidad; Plan; Diseño | §3.2. Plan, detalle 14. Diseño §5.12, RN‑57 | RN‑57, RN‑59, RN‑65, RN‑66 y RN‑68 | [P] | Resuelto documentalmente | Sí: 1b, 2, 5, 14 y 22 |
| **3.2** Costos ya aprobados | Conservar | Ninguna regla de los campos se extiende a los costos | Plan; Diseño | Plan §4.7 y CE‑07. Diseño §5.12, RN‑07 | RN‑07b a RN‑07e, D‑121 y D‑135 | [P] aprobado | Resuelto documentalmente | No |
| **4.1** Homologados e inactivos (detalle 12) | Sin observación; ahora, precisar | Sustituido: solo consulta. Destino e inactivo: se editan. Al revertir, el sustituido se edita otra vez. Sin estados nuevos | Plan; Diseño | Plan §4.9. Diseño §5.12 | §4.5, RN‑49, RN‑53 y RN‑54 | [P] | Resuelto documentalmente | Sí, detalle 12 |
| **4.2** «Guardar como» (detalle 19) | Sin observación; ahora, precisar | El original es el archivo de la obra o biblioteca. Si falta un contenido necesario se cancela todo, se dice cuál y el destino no se sustituye. Si no hace falta, continúa | Plan; Diseño | Plan §3.6 | RN‑72, RN‑73 y D‑052 | [P] | Resuelto documentalmente | Sí, detalle 19 |
| **4.3** Columnas visibles (detalle 20) | Sin observación; ahora, probar | Se conserva la regla y se agrega la prueba de las ocho naturalezas | Plan | §4.8 y CF‑12 | RN‑64 | [P] | Resuelto documentalmente | Sí, detalle 20 |
| **4.4** Dónde se definen (detalle 25) | Sin observación; ahora, precisar | Columna Alcance: «Todos los recursos» o la naturaleza | Plan; Diseño | Plan §4.8. Diseño §5.12, RN‑64 | RN‑64 | [P] | Resuelto documentalmente | Sí, detalle 25 |
| **4.5** Descripción del documento (detalle 28) | Sin observación; ahora, precisar | 256 caracteres en un renglón, sin recortar. Editarla no cambia el documento | Plan; Diseño | Plan, detalle 28. Diseño §5.12 | §8.3; el diseño no fijaba límite | [P] | Resuelto documentalmente | Sí, detalle 28 |
| **5.1** Excel y roadmap | Ajustar la redacción | Vínculo vivo, fuera. Por archivo, sigue en M1.9. Pegado puntual, en M1.2.8 y sin sustituir a los otros | Trazabilidad; Plan; Roadmap; Respuesta | §4, cambio 7. Plan §2. Roadmap, «Excel por archivo» | D‑137, punto 4. [D] págs. 122 a 134 | [D] lo de OPUS; [P] las etapas | Resuelto documentalmente | No |
| **5.2** Marca de internet (decisión 8) | Ajustar | Depende del disco, de la carpeta y del programa. NTFS y UDF la pueden guardar; exFAT y FAT32 no. No garantiza vista protegida ni sustituye a un antivirus | Plan; Diseño; Trazabilidad | Plan, decisión 8. Diseño §5.12, RN‑60. Sección 6 | RN‑60. Documentación de Microsoft | [P] | Resuelto documentalmente | Sí, decisión 8 |
| **5.3** Etiquetas | Conservar | Ninguna regla propia lleva [D]. Se dice que leer no es probar | Los seis | Plan, inicio y §13. Este documento, inicio y §8 | Diseño, §0.4 | No aplica | Resuelto documentalmente | No |
| **6** Seis documentos | No aplica | Los seis se corrigieron. Lo histórico se conserva: D‑173 no cambió y D‑174 dice qué se corrigió | Los seis | Bitácora D‑174. Diseño, revisión 2.26 | D‑173 | No aplica | Resuelto documentalmente | No |

### 1.4 Auditoría final, sobre `11ba4b4`

| Hallazgo | Dictamen anterior | Corrección realizada | Documento | Sección | Referencia | Clasificación | Estado | Autorización |
|---|---|---|---|---|---|---|---|---|
| **3.1** Confirmación obsoleta de 18B y 21F | Corregir | Se quitó de la sección 7 el renglón que pedía confirmarlas. Los seis documentos dicen lo mismo: 18B, b; 21F, a. Las descartadas quedan como registro | Trazabilidad; Plan; Diseño; Bitácora; Roadmap; Respuesta | Secciones 3.4 y 7. Plan §1, «18B y 21F». Diseño §5.12. Bitácora D‑176 | D‑175 | [P] | Resuelto documentalmente | Ya decididas |
| **3.2** Clasificación de cinco decisiones | Corregir | 1b modifica RN‑65; 2, 5 y 22 amplían RN‑66, RN‑59 y RN‑68; 14 es una función nueva que no modifica RN‑57. Se separan integridad, repetidos, correspondencia y transferencia | Plan; Trazabilidad; Diseño | Plan §1. Secciones 3.2 y 5. Diseño §5.12 | RN‑57, RN‑59, RN‑65, RN‑66 y RN‑68 | [P] | Resuelto documentalmente | Sí: 1b, 2, 5, 14 y 22 |
| **3.3** Definición mal formada y valor antiguo largo | Corregir | Son dos problemas. La definición sale como «Error». El valor largo se conserva completo, se avisa y se lee; el campo no sale como «Error» | Plan; Diseño | Plan §4.2 y §4.7; detalles 27 y 30; CF‑05a y CT‑04a a CT‑04e. Diseño §5.12 | RN‑65, D‑021 y D‑036 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí: 27 y 30 |
| **3.4** Mensajes y límites de un documento alterado | Corregir | Los mensajes dicen qué no coincide y no quién lo cambió. No se abre, no se copia a otra obra ni a una biblioteca y no se saca. El respaldo lleva sus bytes y lo nombra | Plan; Diseño | Plan §3.2 y §3.6; CA‑03, CA‑05 y CA‑05a a CA‑05d. Diseño §5.12 | RN‑57, 18B y §8.4.7 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, detalle 18 |
| **3.5** Porcentajes en columnas mixtas | Corregir | Se decide celda por celda. Lo elegido vale solo para las que no se pueden saber. Mientras falte una, Pegar está apagado | Plan; Diseño | Plan §4.3; CE‑05a a CE‑05e. Diseño §5.12 | RN‑65 y RN‑07 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, 1b y 21 |
| **3.6** CM‑04, captura de SQLite | Parcial | Procedimiento en seis pasos: qué diario se usa, dónde se detiene el proceso y cómo se copian la obra y su diario del mismo instante. Se dice qué no demuestra | Plan | Plan §6, «Cómo se interrumpe en CM‑04», y CM‑04 | RN‑72 y D‑037 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución. El corte de luz real queda a mano | Sí, 1b |
| **3.7** CM‑01, textos largos | Ampliar | Uno de 257 y uno de 2 001 en una obra del formato 8 | Plan | CM‑01a y CM‑01b | §8.5 y detalle 27 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, 1b y 27 |
| **4** Decisión 7 | Precisar | No reemplaza sin confirmar, no deja copias a medias y conserva los bytes | Plan; Diseño | Plan §3.7; CA‑08a a CA‑08d. Diseño §5.12, RN‑60 | RN‑60 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, decisión 7 |
| **4** Decisión 8 | Precisar | 8a y 8b por separado. Qué pasa sin programa asociado y cuando la marca no se puede poner. La lista de tipos no cambia | Plan; Diseño | Plan §1, decisión 8, y §3.7; CA‑06a y CA‑06b. Diseño §5.12 | RN‑59 y RN‑60 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, decisión 8 |
| **4** Detalle 12 | Precisar | Qué quiere decir editar: valores, agregar o quitar documentos, y describirlos. Se prueba en los cuatro estados | Plan | Plan §4.9; CA‑11a | §4.5 y RN‑54 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, detalle 12 |
| **4** Detalle 13 | Precisar | Pruebas de control, texto invertido, reservados con extensión, punto o espacio final, rutas y Unicode | Plan | CA‑02a y CA‑02b | RN‑58 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, detalle 13 |
| **4** Detalle 15 | Precisar | Cambiar la copia no cambia el original. La versión nueva se agrega como otro documento | Plan | Plan §3.7; CA‑06c | RN‑60 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, detalle 15 |
| **4** Detalle 23 | Precisar | Se ven los documentos de cada lado. Ni el nombre ni la cantidad demuestran que sean los mismos | Plan; Diseño | Plan, detalle 23; CT‑07a. Diseño §5.12 | §6.9 y D‑153 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, detalle 23 |
| **4** Detalle 27 | Precisar | 256, 257, 2 000 y 2 001, nuevos y antiguos, por los cuatro caminos, y la reducción bloqueada | Plan | Plan §4.2; CT‑04a a CT‑04e | RN‑65 | [P] | Resuelto documentalmente. Pendiente de implementación y ejecución | Sí, detalle 27 |
| **5** Casos de prueba | Revisar | Los 44 conservan su clave. Se agregaron 28 subescenarios con su criterio de falla, y una regla general de cuándo falla un caso | Plan; Trazabilidad | Plan §8 y §8.7. Sección 2 | No aplica | No aplica | Resuelto documentalmente. Pendiente de implementación y ejecución | No |
| **6** Las 30 decisiones | Completar | Una tabla con marca, alcance, exclusiones, casos y riesgo de cada una | Plan | Plan §1, «Alcance, exclusiones y casos» | Sección 5 | [P] | Resuelto documentalmente | Sí, las 30 |
| **7** Alcance | Conservar | No se agregó ninguna función. Lo excluido sigue excluido | Plan; Roadmap | Plan §2, «Qué queda fuera» | D‑137 | No aplica | Resuelto documentalmente | No |

## 2. Qué caso comprueba cada prueba pedida

**Los 44 casos conservan su clave.** Los 44 están en el mismo estado: **especificación escrita, pendiente de implementación y ejecución.** En el cierre se reescribieron CA‑05 y CM‑04 y se precisaron CF‑05, CE‑05, CT‑04, CA‑03 y CM‑01. **28 subescenarios** completan a sus casos con la clave y una letra (Plan, §8.7); no son casos aparte.

| Tema | Prueba pedida | Caso del Plan, §8 | Qué comprueba |
|---|---|---|---|
| Campos y fórmulas | Reservados | CF‑01 | Los cinco nombres se rechazan y no se crea ninguno |
| Campos y fórmulas | Choque entre variable y campo | CF‑02 | `peso` da 2 y nunca 5 |
| Campos y fórmulas | Acentos y nombres parecidos | CF‑03 y CF‑06 | La suma da 25; los parecidos no se tocan |
| Campos y fórmulas | Referencias inexistentes y ambiguas | CF‑04 y CF‑05 | Se rechazan con su nombre y posición; nunca se elige una |
| Campos y fórmulas | Definición mal formada | CF‑05a | La obra abre, cada una sale como «Error» y nada se corrige solo. Un valor largo no cuenta |
| Campos y fórmulas | Renombrar con varias fórmulas | CF‑06 y CF‑08 | Dan 20, 13 y 40 antes y después; si una no cabe, no cambia nada |
| Campos y fórmulas | Deshacer el renombrado | CF‑07 | Las tres fórmulas regresan como se escribieron |
| Campos y fórmulas | Eliminar un campo usado; quitar antes la fórmula | CF‑09 | Primero se bloquea y nombra; después elimina y deshace con sus 5 000 valores |
| Campos y fórmulas | Cambio de tipo con valores | CF‑10 y CF‑11 | «12», 0, No y $0.00 lo bloquean por separado; vacío, no; una fórmula que lo usa, también lo bloquea |
| Campos y fórmulas | Visibilidad en las ocho naturalezas | CF‑12 | 56 combinaciones, sin que salga un campo ajeno |
| Excel | 01/02/2026 | CE‑01 | Enseña dos lecturas y Pegar está apagado |
| Excel | Elegir la lectura | CE‑02 y CE‑04 | Se guarda la elegida, comparada fecha por fecha |
| Excel | Cancelar si no se resuelve | CE‑03 | No cambia nada y Ctrl+Z no gana pasos |
| Excel | Pegado completo y deshacer | CE‑05 | 50 costos y 150 valores entran y salen con un Ctrl+Z |
| Excel | Porcentajes en columnas mixtas | CE‑05a a CE‑05e | Lo elegido solo cambia las celdas que lo pedían; cancelar, deshacer y rehacer |
| Excel | Encabezados engañosos o ambiguos | CE‑06 | Ningún costo cambia sin elegirlo |
| Excel | Que los costos y las fechas del recurso sigan igual (21F) | CE‑07 | Los mismos datos que en M1.2.7; 01/02/2026 entra como 1 de febrero |
| Copia e importación | «Año» y «Ano» | CT‑01 y CT‑02 | No pasa ningún valor hasta elegir el destino |
| Copia e importación | Tipos incompatibles | CT‑03 | No pasa ni al elegirlo a mano |
| Copia e importación | Longitud insuficiente | CT‑04 | El de 60 no pasa ni se recorta |
| Copia e importación | Longitud nueva, antigua y reducida | CT‑04a a CT‑04e | 257 y 2 001 nuevos no entran; los antiguos se conservan punto por punto |
| Copia e importación | Monedas distintas | CT‑05 | No pasa ni se convierte |
| Copia e importación | Crear la definición que falta | CT‑06 | Solo se crea al confirmarla |
| Copia e importación | Copiar sin cambiar el esquema | CT‑07 | Las definiciones del destino son idénticas antes y después |
| Copia e importación | Comparar con la biblioteca | CT‑07a | Enseña las diferencias sin dar por iguales dos documentos y sin cambiar nada |
| Adjuntos | Repetido con bytes idénticos | CA‑01 | Se comparan los bytes y queda uno |
| Adjuntos | Mismo nombre, bytes diferentes | CA‑02 | Quedan dos, cada uno con sus bytes |
| Adjuntos | Nombres que se admiten y que no | CA‑02a y CA‑02b | Control, invertidos, reservados, punto o espacio final, rutas y Unicode |
| Adjuntos | Huella alterada | CA‑03 | La obra abre y el documento no |
| Adjuntos | Contenido ausente | CA‑04 | La obra no abre y el archivo no cambia |
| Adjuntos | Tamaño distinto (18B) | CA‑05 y CA‑05a a CA‑05d | La obra abre. Los de otro tamaño no se abren, no se copian, no se envían y no se sacan; los demás sí, y nada se modifica |
| Adjuntos | Error de lectura | CA‑06, CA‑08 y CA‑09 | Falla provocada: mensaje propio, nada a medias, sin temporales |
| Adjuntos | Abrir: sin programa, marca de internet y copia cambiada | CA‑06a a CA‑06c | Mensaje claro, ninguna promesa de seguridad, y el original idéntico |
| Adjuntos | «Guardar como» y .zip con falla | CA‑08 | Original y destinos anteriores idénticos; ningún .zip incompleto |
| Adjuntos | «Guardar una copia…» | CA‑08a a CA‑08d | Destino libre, ocupado, cancelación y falla de escritura |
| Adjuntos | Documento de una cotización aplicada | CA‑07 | Precios, importes, proveedor, renglones e historial idénticos |
| Adjuntos | Codificación de los textos | CA‑10 | Entran solo los admitidos, byte por byte |
| Adjuntos | Homologado, inactivo y revertido | CA‑11 y CA‑11a | Quién se edita en cada estado, en las cinco operaciones y por los cuatro caminos |
| Adjuntos | Descripción | CA‑12 | 256 entra, 257 no, y el documento queda intacto |
| Migraciones | Obra 8 a 9 | CM‑01 | Dato por dato con un programa aparte |
| Migraciones | Textos largos al pasar de 8 a 9 | CM‑01a y CM‑01b | 257 y 2 001 completos; el campo queda en 2 000 y solo el segundo avisa |
| Migraciones | Biblioteca 3 a 4 | CM‑02 | Formato y recurso enviado en la misma transacción |
| Migraciones | Falla a la mitad y reversión completa | CM‑03 | El archivo sigue en su formato y M1.2.7 lo abre |
| Migraciones | Interrupción en varios momentos | CM‑04 | Con una captura de la obra y su diario del mismo instante: el estado anterior íntegro antes de confirmar, y el nuevo íntegro después |
| Migraciones | El original no se toca | CM‑05 | Idéntico byte por byte al abrir y cerrar |
| Migraciones | Sin destinos parciales o corruptos | CM‑06 | No aparece ningún archivo a medias |

Cuentan como cobertura cuando existan y pasen.

## 3. Reglas aprobadas y decisiones nuevas

No cambié ninguna regla aprobada.

### 3.1 Adjuntos dañados

| Parte | ¿Ya está aprobada? | Dónde |
|---|---|---|
| Un adjunto sin contenido impide abrir la obra | Sí | Diseño, §8.4.7, puntos 3 y 4. El programa lo hace |
| Si la huella no coincide, se avisa y ese adjunto no se abre | Sí | RN‑57 |
| Un adjunto con otro tamaño impide abrir la obra | **No está escrito.** Lo hace el programa desde M1.2.1, y seguirá así hasta construir | `catalog_schema.rs`, `verify_data`. 18B elige lo contrario |
| Un error de lectura se distingue de lo demás | No, se propone | Detalle 18 |
| El respaldo lleva un documento alterado y lo nombra | No, se propone | Detalle 18 |

**La cita equivocada.** La versión anterior apoyaba el primer renglón en D‑036. D‑036 trata de cómo se leen los números guardados al abrir. §8.4.7 la menciona solo para decir que un archivo dañado se rechaza «con el mismo tratamiento» que un dato ilegible; no es una regla de adjuntos. El choque del que hablaba esa versión, que el plan dejaba abrir siempre la obra, era con §8.4.7, y se resolvió a favor de §8.4.7.

### 3.2 Cinco decisiones relacionadas con una regla aprobada

**No son cinco contradicciones.** La regla base de cada una ya está aprobada y sigue vigente; lo que falta autorizar es la última columna.

| Decisión | Regla | Qué es | Qué cambiaría |
|---|---|---|---|
| 1b | RN‑65 | **Modifica** el contrato de los campos | Más propiedades y un cambio de formato de los archivos |
| 2 | RN‑66 | **Amplía** la unicidad, para evitar ambigüedad | Único también entre «Todos» y cada naturaleza |
| 5 | RN‑59 | **Amplía** lo que se admite | HEIC, y textos en Windows‑1252 |
| 14 | Ninguna. RN‑57 no cambia | **Función nueva.** Usa la huella SHA‑256 para detectar, no para comprobar la integridad | Avisar de un documento repetido |
| 22 | RN‑68 | **Amplía** los criterios y las fuentes de la copia | Formato, moneda, longitud y destino elegido; desde otra obra y hacia la biblioteca |

**En la decisión 14 hay tres cosas distintas:**

1. **La huella como control de integridad:** dice si un documento cambió. Es RN‑57 y no se toca.
2. **La huella como aviso:** dos iguales en el mismo dueño son un posible repetido. Es nuevo.
3. **La comparación byte por byte:** confirma antes de no agregar la copia. Es nuevo.

**Y en la 22 hay dos:** la **correspondencia de definiciones** dice qué campo de un archivo es cuál del otro, y no mueve nada; la **transferencia de valores** lleva el dato cuando el campo ya corresponde y el valor cabe, y no crea ni cambia campos.

### 3.3 Diferencias que conviene conocer

- **Fechas del recurso.** Se pegan como se aprobó en M1.2.4 (día/mes, con el mes en letra; riesgo conocido 5 de su cierre). La regla nueva es solo de los campos. Es 21F.
- **Costos sin encabezado.** Un solo importe pegado en la celda de costo elegida sigue entrando sin otra pregunta (D‑135 y RN‑07c ter). Pedir confirmación también ahí cambiaría esa regla.
- **Renglones rechazados.** D‑121 deja entrar los buenos y lista los malos. No es una operación parcial silenciosa, porque se dice antes y después. Una fecha ambigua no rechaza el renglón: detiene el bloque.
- **Cambiar el tipo.** La instrucción pide bloquearlo con valores incompatibles. El plan conserva lo que ya decía el detalle 11, que es más estricto: con cualquier valor capturado se bloquea, porque nada se convierte.
- **Nombres dentro de un archivo.** «Límite» y «Limite» siguen sin caber juntos (RN‑66, con `norm_v1`), aunque al copiar entre archivos no se correspondan solos. Las dos reglas evitan un error distinto.

### 3.4 18B y 21F: qué dice OPUS y qué se eligió

Busqué en el manual con sus imágenes y en el folleto. No probé OPUS.

| | 18B, documento de otro tamaño | 21F, fechas del recurso al pegar |
|---|---|---|
| **Qué documenta OPUS** | Un documento se abre aparte, desde su lista [D, pág. 121]. **Nada** sobre documentos dañados o de otro tamaño | Fechas en día/mes/año: 21/06/2012 en un catálogo [D, figura, pág. 121], 20/02/2016 [D, figura, pág. 140] y 31/07/2026 [folleto, pág. 16]. La importación desde Excel lleva una columna de fecha [D, figura, pág. 128]. **No dice** cómo lee una fecha de texto ni si pregunta |
| **Qué se deduce** | Nada que decida. No se le atribuye esta regla | Que el orden de OPUS es día/mes/año [R]. Puede venir de la configuración de Windows de las figuras |
| **Vigente** | **b.** La obra abre, avisa y solo se bloquea ese documento: no se abre, no se copia y no se saca. El respaldo lo lleva y lo nombra [P] | **a.** Siguen en día/mes/año, sin preguntar, con el mes en letra [P] aprobado en M1.2.4 |
| **Por qué** | RN‑57 y la aceptación del Diseño, §10, ya tratan así un contenido cambiado, y ningún importe depende de un documento | Es lo más parecido a lo que enseña OPUS, y no cambia nada aprobado |
| **Descartada** | a. Que la obra completa no abra, como hace hoy el programa | b. Que también pregunten |
| **Qué cambia al construir** | La revisión de M1.2.1, su prueba y el texto de §8.4.7 | Nada |

Las dos se eligieron por el encargo de Antonio citado al inicio (D‑175) y él las dejó como vigentes en el cierre (D‑176). No aprueban ninguna de las 30 ni autorizan construir.

### 3.5 Contradicciones que encontró la revisión cruzada

- **Detalle 30 y D‑036.** El plan decía que la obra abre con «un campo mal formado», sin separar la definición del valor. D‑036 y D‑021 piden rechazar un número o una fecha ilegible, también en los campos, y el programa lo hace. Ahora el detalle 30 habla solo de la definición.
- **Una referencia cruzada.** El Plan, §13, mandaba a la sección 5 de este documento para lo que falta saber de OPUS; es la 8.
- **Las 30 decisiones.** Se decían todas pendientes, sin nombrar la regla base. Ver la sección 5.

**En el cierre, sobre `11ba4b4`:**

- **Un texto largo no es una definición mal formada.** El detalle 30 lo ponía como ejemplo y la sección 4.2 decía que se conserva y se lee. Ver Plan, §4.2.
- **D‑037 no es un corte de luz.** El Plan, §6, lo citaba así. Esa prueba termina el programa de golpe; ahora se dice.
- **Sí existen fallas provocadas,** pero solo para los pasos del guardado (`fault.rs`). El Plan, §8, decía que ninguna.
- **El mensaje de §8.4.7,** aprobado, dice que el catálogo «fue modificado fuera de NEODAPUS». No se cambió. Para los documentos se propone uno que no diga la causa (detalle 18).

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
| **2. Pegado desde Excel** | Detalle 21 | Se apoyaba en reconocer encabezados. Sin encabezado no pedía confirmar, y no hablaba de configuración regional | Once reglas: vista previa siempre, destino visible y editable, el encabezado y el orden solo sugieren, «Precio» se pregunta, revisión completa de cada valor, nada a medias en silencio y un solo Ctrl+Z. **28/12:** una fecha con dos lecturas la elige el usuario | Plan, §4.7 y §8.2. Diseño, §5.12 | Pegar por posición: [D] pág. 60. Que alcance a los campos: [R]. Reglas: [P] | Resuelto documentalmente. Las fechas del recurso siguen como hoy (21F) |
| **4. Longitud** | Detalle 27 | Decía «letras» sin definir cómo se cuentan | Puntos de código Unicode del texto que se guarda, con ejemplos. La misma función en captura, pegado, importación y copia. 256 y 2 000. No recorta. Reducir dice qué recursos lo impiden | Plan, §4.2. Diseño, §5.12 | 256: [D] págs. 35 y 38. Lo demás: [P] | Resuelto documentalmente |
| **5. Copiar campos entre archivos** | Detalle 22 | Solo decía que contaban la moneda y la longitud | Cinco condiciones: nombre, tipo, formato, moneda y longitud. No se recorta ni se cambia el campo del destino. Los que no pasan se dicen uno por uno. **28/12:** los acentos y la ñ cuentan, y lo dudoso lo elige el usuario | Plan, §4.6. Diseño, §5.12 | RN‑68 y RN‑66. [P]; no documentado en OPUS | Resuelto documentalmente |
| **6. Importar definiciones** | Sección 2 | Marcaba [D] la importación en catálogos. El folleto no lo demuestra | Se separa de copiar valores. [D] queda solo para «OPUS importa definiciones entre obras». En los catálogos y desde bibliotecas es [P] | Plan, §2, §4.6 y §13. Diseño, §3.12 | Folleto, págs. 13 y 21 | Resuelto documentalmente |
| **9. Formato de los archivos** | Decisión 1 | No decía qué pasa en cada caso ni si se puede regresar | Una tabla con siete situaciones. No hay ruta de regreso, salvo un respaldo anterior. Se aclara que son reglas de NEODAPUS. **28/12:** los cinco pasos del cambio y qué pasa si falla | Plan, §6 y §8.5. Diseño, §5.12 | §8.5. [P] | Resuelto documentalmente |
| **10. Casos de prueba** | Sección 8 | Faltaban casos de daño, duplicados, homologación, cancelación y recuperación | **28/12:** 44 casos críticos, con preparación, acción, resultado, persistencia y deshacer, y otros 39. Ver la sección 2 | Plan, §8 | No aplica | Resuelto documentalmente. Pendiente de implementación y ejecución |
| **13. RN‑65 y RN‑68** | Sección 12 | RN‑65 no decía sus límites y RN‑68 no hablaba de formato, moneda ni longitud | RN‑65 define el campo y RN‑68 mueve valores. Importar no trae valores; copiar no crea ni cambia definiciones. **28/12:** si falta un campo se ofrece importar su definición, que es otra operación con su confirmación | Plan, §4.6 y §12. Diseño, §5.12 | [D] y [P] separados en cada renglón | Resuelto documentalmente |

## 5. Las 30 decisiones: regla base y ampliación

**No son 30 reglas nuevas.** La regla base de cada una ya está aprobada, sigue vigente y no se vuelve a preguntar. La autorización es de lo que se propone. Es la misma tabla del Plan, §1, con el último dictamen que ChatGPT dio de cada una. **Antonio autorizó las 30 el 28/12/2026 (D‑177).** El alcance, las exclusiones, los casos y el riesgo de cada una están en el Plan, §1.

| # | Asunto | Regla base, ya aprobada | Lo que se propone | Qué es | Autorización | Dictamen de ChatGPT |
|---|---|---|---|---|---|---|
| 1 | Datos de cada campo | RN‑64 y RN‑65: alcance, cinco tipos, nombre, decimales y fórmula | 1b: descripción, comentario, longitud y formato. Obra 9 y biblioteca 4 | **Modifica** el contrato de campos | Autorizada, D‑177 | 1b es la opción correcta |
| 2 | Mismo nombre en «Todos» y en un catálogo | RN‑66: único en su alcance y distinto de los datos fijos | Único también entre «Todos» y cada naturaleza | **Amplía** la unicidad | Autorizada, D‑177 | Aprobar |
| 3 | Falta un dato en un calculado | RN‑65: el calculado usa datos y campos numéricos. RN‑24 y D‑031 siguen en costos y en la hoja | Sin el dato no hay resultado, y se dice cuál falta | **Amplía:** la base no lo dice | Autorizada, D‑177 | Aprobar |
| 4 | Documentos al copiar | RN‑56 y RN‑68: el documento tiene un solo dueño; la copia lleva los valores de los campos | Llevar los documentos solo si se marca la casilla | **Nueva** | Autorizada, D‑177 | Ajustar |
| 5 | Tipos de archivo | DP‑7 y RN‑59: lista cerrada, tipo comprobado por dentro, textos en UTF‑8 | HEIC, y textos en Windows‑1252 | **Amplía** formatos y codificaciones | Autorizada, D‑177 | Ajustar: falta el contrato de codificación |
| 6 | Respaldo .zip de bibliotecas | §9.5, RN‑63, D‑044 y D‑046: el respaldo es estricto y también será para bibliotecas | Hacerlo en M1.2.8 y reconocer la biblioteca por su identidad | **Amplía:** fija la etapa y el detalle | Autorizada, D‑177 | Aprobar, con identidad interna y sin sobrescribir ni fusionar por nombre |
| 7 | «Guardar una copia…» | RN‑60: el documento se abre desde una copia temporal comprobada | Sacar una copia a una carpeta, sin reemplazar sin preguntar | **Nueva** | Autorizada, D‑177 | Aprobar |
| 8 | Cómo se abre en Windows | RN‑60: lo abre la aplicación del sistema, sin línea de comandos | 8a, la biblioteca «open». 8b, la marca de archivo de internet | 8a **amplía;** 8b es **nueva** | Autorizada, D‑177 | Mantener y precisar |
| 9 | «THWN / 2» | §6.7, D‑171 y D‑172: «THWN/2» ya se resalta y no descarta | Lo mismo con espacios, y con XHHW. Ninguna otra escritura | **Amplía** a seis escrituras | Autorizada, D‑177 | Aprobar, sin ampliar la normalización |
| 10 | Nombres dentro de las fórmulas | RN‑65 y D‑031: qué datos lee la fórmula y cómo se escribe | Reservados, caracteres, referencias inexistentes y ambiguas | **Amplía** | Autorizada, D‑177 | Ajustar |
| 11 | Cambiar o eliminar un campo | RN‑67 y RN‑71: eliminar confirma, dice cuántos recursos y se deshace | Renombrar por referencia; bloquear eliminar y cambiar tipo | **Amplía** | Autorizada, D‑177 | Ajustar |
| 12 | Homologados e inactivos | §4.5, RN‑49, RN‑53 y RN‑54: qué se edita en cada estado | Que campos y documentos sigan esa regla | **Amplía** | Autorizada, D‑177 | Conservar y precisar |
| 13 | Archivo vacío y nombres | RN‑56 y RN‑58: límites y nombres prohibidos | Rechazar 0 bytes, invisibles, y reservados con extensión | **Amplía** | Autorizada, D‑177 | Aprobar con precisión |
| 14 | El mismo documento dos veces | Ninguna que se modifique. RN‑57 (integridad) no cambia | Avisar de un repetido y confirmarlo byte por byte | **Nueva,** separada de la integridad | Autorizada, D‑177 | Ajustar la clasificación |
| 15 | Cambios hechos al abrir | RN‑60: la copia es temporal y de solo lectura | Decirlo en la ventana y no recoger cambios | **Amplía** | Autorizada, D‑177 | Aprobar con precisión |
| 16 | Documento quitado | RN‑62: quitar es explícito, se confirma y se deshace | Decir qué puede quedar dentro del archivo; no prometer borrado seguro | **Amplía** | Autorizada, D‑177 | Ajustar sustancialmente |
| 17 | Documento de una cotización aplicada | RN‑41, RN‑42 y RN‑62: la cotización aplicada no se elimina; quitar un documento se confirma | La confirmación enseña los precios aplicados | **Amplía** | Autorizada, D‑177 | Ajustar |
| 18 | Documento alterado o dañado | RN‑57 y §8.4.7: huella distinta, no se abre el documento; sin contenido, no se abre la obra | Distinguir el error de lectura y dejar que el respaldo lleve un alterado, nombrándolo. Otro tamaño: 18B | **Amplía** | Por autorizar. **18B: vigente la b** (D‑175 y D‑176) | Ajustar |
| 19 | «Guardar como» sin poder leer | RN‑72, RN‑73 y D‑052: todo o nada | Decir qué documento falló y no sustituir el destino | **Amplía** | Autorizada, D‑177 | Conservar y precisar |
| 20 | Qué columnas se ven | RN‑64 y D‑118: alcance de los campos y columnas configurables | Qué campos salen en cada lista, y filtro de con y sin documentos | **Amplía** | Autorizada, D‑177 | Conservar y probar |
| 21 | Pegar desde Excel | RN‑07 a RN‑07e y D‑121: el pegado de recursos, sus costos y sus fechas. No cambia | Pegar también en campos, con sus reglas y sus fechas ambiguas | **Amplía** el pegado a los campos | Por autorizar. **21F: vigente la a** (D‑175 y D‑176) | Ajustar |
| 22 | Campos entre archivos | RN‑68: pasan al campo del mismo nombre y tipo; si falta, se ofrece importarlo | Formato, moneda, longitud, acentos y destino elegido; desde otra obra y hacia la biblioteca | **Amplía** criterios y fuentes | Autorizada, D‑177 | Ajustar |
| 23 | Comparar con la biblioteca | §6.9 y D‑153: la comparación que ya existe | Enseñar diferencias de campos y qué documentos hay en cada lado | **Amplía** | Autorizada, D‑177 | Mostrar diferencias, sin volverlas criterio |
| 24 | Homologar | RN‑52 a RN‑54: vista previa; el sustituido conserva todo y se puede revertir | Nombrar los campos y documentos que quedan fuera | **Amplía** | Autorizada, D‑177 | Mostrar lo que queda fuera y garantizar que regrese |
| 25 | Dónde se definen los campos | RN‑64: distintos de los de la hoja, para todos o para una naturaleza | El lugar en pantalla y la columna Alcance | **Amplía** | Autorizada, D‑177 | Conservar y precisar |
| 26 | Resultado de un calculado | RN‑65 y D‑031: fórmula sobre datos numéricos | Declarar que el resultado siempre es número y listar lo que falta frente a OPUS | **Amplía:** precisa el límite | Autorizada, D‑177 | Mantener como límite deliberado |
| 27 | Qué se captura en un campo | RN‑65: los tipos. D‑020 y D‑036: lectura estricta de números | Texto de 256 a 2 000 sin recortar; un valor antiguo más largo se conserva; vacío distinto de 0, No y $0.00 | **Amplía;** va con la 1b | Autorizada, D‑177 | Aplicar el cambio 4 |
| 28 | Descripción de cada documento | §8.3: el dato ya existe en el archivo | Límite de 256 en un renglón y cómo se edita | **Amplía** | Autorizada, D‑177 | Precisar |
| 29 | Tareas largas | RN‑72, RN‑73 y D‑046: todo o nada | Avance, Cancelar y un solo momento de cambio | **Amplía** | Autorizada, D‑177 | Definir cancelación segura y punto de compromiso |
| 30 | Campo mal formado | D‑021 y D‑036: un número o una fecha ilegible impide abrir. No cambia | Que una **definición** mal formada no impida abrir y salga como «Error». Un valor largo no lo es (27) | **Amplía** | Autorizada, D‑177 | Conservar el dato |

## 6. Qué encontré al comprobar las condiciones

- **D‑036 estaba mal citada.** Ver la sección 3.1.
- **El programa revisa el tamaño de cada adjunto al abrir,** y su prueba también (`tests_files.rs`). El diseño no lo dice. De ahí salió 18B.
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

**Resuelto documentalmente:** todos los renglones de la sección 1.

**Pendiente de decisión de Antonio**

- Autorizar las 30 decisiones. Todas tienen su contrato completo: no falta ninguna definición ni información externa para decidir. Cinco se relacionan con una regla aprobada: 1b, 2, 5, 14 y 22.
- Después de medir, los límites de tiempo y memoria. Y, cada una aparte, construir y pasar a `main`.

**Pendiente de implementación y ejecución**

- Los 44 casos críticos, sus 28 subescenarios (Plan, §8.7) y los demás del Plan, §8.6. Ninguno está programado.
- Las fallas provocadas al leer un documento y al escribir una copia, y el programa aparte que compara los archivos.
- 18B, ya decidida, en el programa y en el Diseño, §8.4.7.
- Las comprobaciones a mano: desconectar una USB, cortar la luz, y Excel, AutoCAD y Windows reales.

**Mejoras no bloqueantes, sin etapa**

- Renombrar los campos de la hoja por referencia y no por texto.
- Las propiedades de la decisión 1b en los campos de la hoja.
- Fórmulas con condiciones, textos y fechas.
- Actualizar precios desde un archivo de Excel.

## 8. Lo que sigue sin poder verificarse

**Pide OPUS funcionando:**

- Cómo lee una fecha de texto al pegar o importar, si pregunta cuando es ambigua, y qué hace con un documento dañado.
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
