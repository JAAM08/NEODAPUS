# Cierre de M1.2.8

> **APROBADA Y CERRADA por Antonio el 29/12/2026, 08:21 hora de México** (14:21 UTC; bitácora D-194). Contestó «Pásala y
> ciérrala» a esta pregunta: «¿La paso a main y la cierro?», que le decía que sus diez pasos en Windows pueden ir después.
>
> **Cerró sin la prueba a mano en Windows.** Los diez pasos quedan pendientes de Antonio, y ninguno está anotado como
> hecho. Lo que salga de ellos se corrige (§4).

## 1. Código aprobado

| Qué | Valor |
|---|---|
| Commit aprobado | `29d49d2` (`29d49d2c6536765c5726d81114eb1b21ec34e67a`), que es también el último con código |
| Cómo llega a `main` | Avance directo desde `153e09b`, sin commit de mezcla: en `main` queda el mismo SHA que se probó |
| Corrida en la rama | [52431284169](https://github.com/JAAM08/NEODAPUS/actions/runs/52431284169), 7 de 7 trabajos correctos; la medición de Linux, en su segunda vez (§2) |
| Corrida en `main` | La que arranca al subir este cierre, en la [lista de corridas de `main`](https://github.com/JAAM08/NEODAPUS/actions?query=branch%3Amain) |
| Formato del archivo | Obra 9, biblioteca 4. **Cambió en esta etapa:** se cambia al guardar, no al abrir |
| Versión que se anota en los archivos | `0.1.0-m1.2.8` |
| Diseño | `DISEÑO_M1.2.md`, revisión 2.30, §5.12 |

Los dos commits que siguen al aprobado son solo de documentos: `git diff --stat 29d49d2..HEAD`. La rama `revision/m1.2.8` se
conserva.

## 2. Pruebas sobre `29d49d2`

| Trabajo | Resultado | Duración |
|---|---|---|
| Formato, Clippy y pruebas (Linux) | Sin avisos; 1 011 pasan, 0 fallan | 7 min 20 s |
| Pruebas (Windows) | 1 011 pasan, 0 fallan | 16 min 29 s |
| Recorrido de la interfaz (Linux) | 87 de 87, y prueba de uso 679 de 679 | 12 min 4 s |
| Ejecutable (Windows) | Correcto | 3 min 40 s |
| Prueba del `.exe` en Windows | 87 de 87, y prueba de uso 679 de 679 | 13 min 50 s |
| Medición con 50 000 recursos (Linux) | Cumple los límites en la segunda vez | 10 min 57 s |
| Medición con 50 000 recursos (Windows) | Cumple los límites | 14 min 35 s |

**La medición de Linux falló la primera vez.** Tres tiempos rebasaron su límite: guardar un cambio de texto y la pausa de la
ventana, 0.66 s cada uno, y cancelar un «Guardar como» con 300 MB, 8.9 s. En esa computadora de GitHub lo que usa el disco fue
de dos a tres veces más lento, también lo que no había cambiado. Se repitió solo esa medición, con el mismo commit, y cumplió.
Los límites no se tocaron.

| Lo peor medido | Límite de Antonio | Linux | Windows |
|---|---|---|---|
| Abrir una obra con 300 MB de documentos | 2 s | 0.08 s | 0.35 s |
| Agregar, abrir o guardar un documento de 25 MB | 10 s | 0.26 s | 1.5 s |
| Guardar un cambio de texto | 0.5 s | 0.06 s | 0.02 s |
| «Guardar como», copiar a una biblioteca o restaurar | 15 s | 3.4 s | 5.2 s |
| Respaldar en .zip | 30 s | 7.8 s | 13.1 s |
| La pausa más larga de la ventana, con documentos | 0.5 s | 0.06 s | 0.06 s |
| Detener una tarea | 1 s | 0.36 s | 0.45 s |
| La memoria más alta | 500 MB | 348 MB | 259 MB |
| Abrir una obra de 50 000 materiales con diez campos | 3 s | 0.9 s | 2.4 s |
| Guardarla | 2 s | 0.6 s | 1.3 s |
| Guardarla con los 50 000 materiales cambiados de golpe | 6 s | 1.4 s | 3.3 s |
| Ordenar, filtrar, agrupar, deslizar o cambiar un valor | 0.5 s | 0.07 s | 0.21 s |

Los tres límites de duplicados de M1.2.7 también se cumplen. **Ninguna de estas pruebas sustituye abrir y usar el programa en
Windows.**

## 3. Alcance y revisiones

Los nueve pasos del plan están completos: documentos adjuntos en recursos, proveedores y cotizaciones; campos propios y
calculados en los catálogos; pegarlos desde Excel; copiarlos, enviarlos y compararlos entre archivos; y las bibliotecas en el
respaldo .zip. Cada criterio y su prueba están en `ENTREGA_M1.2.8.md`, §2.

| Revisión, de una sesión que no construyó | Commit | Qué encontró | Estado |
|---|---|---|---|
| Primera, de los pasos 1 a 4 | `0fcd30d` | Dos fallas graves, cinco medias y tres bajas | Corregidas (D-183 a D-187) |
| Segunda | `8d95fae` | Confirmó nueve de las diez y señaló tres detalles | Corregidos |
| Final | `606a1dd` | Ninguna grave: dos medias, tres menores y un dato mal explicado | Corregidas y aclarado (D-190 y D-191) |
| Confirmación de esas correcciones | `29d49d2` | Ninguna falla abierta. Dos conductas que el plan no decía | Antonio las confirmó (D-193) |

## 4. Pendientes

**De Antonio: los diez pasos en Windows,** con **una copia** de una obra, porque cambia de formato, y el programa de la
corrida (archivo `neodapus-windows`). El detalle y lo que debe pasar están en `ENTREGA_M1.2.8.md`, §6:

| Paso | Qué hacer | Hecho |
|---|---|---|
| 1 | Adjuntar un PDF, un DWG y una foto de iPhone | No |
| 2 | Mostrar la columna «Documentos adjuntos» y abrir cada uno | No |
| 3 | Guardar una copia del PDF en el escritorio | No |
| 4 | Intentar adjuntar un Excel viejo (.xls) | No |
| 5 | Quitar la foto, Ctrl+Z, guardar, cerrar y abrir | No |
| 6 | Adjuntar la cotización de un proveedor | No |
| 7 | Crear «Calibre» y un calculado «Costo por kilo» | No |
| 8 | Crear «Merma» y «Flete», copiar a Excel, cambiar y pegar | No |
| 9 | Enviar a la biblioteca con documentos, y traer a otra obra sin ellos | No |
| 10 | Respaldar en .zip la obra y la biblioteca, y restaurarlas | No |

**De etapas anteriores siguen pendientes,** de Antonio y en Windows: los diez pasos de M1.2.7 (`CIERRE_M1.2.7.md`, §4), los
once de M1.2.6 (`CIERRE_M1.2.6.md`, §4), los diez de M1.2.5 (`CIERRE_M1.2.5.md`, §4) y la prueba de M1.2.4 con Excel abierto
(`CIERRE_M1.2.4.md`, §4).

## 5. Decisiones que quedaron tomadas

Son de Antonio, del 28 y 29/12/2026. Las 30 del plan están en `PLAN_M1.2.8.md`, §1, y todo está en la bitácora, D-173 a D-194.
Las que se tomaron después de autorizar la construcción:

- **Los ocho límites de los documentos** (D-179) **y los tres de los campos** (D-188).
- **6 segundos para guardar con los 50 000 materiales cambiados de golpe;** los demás guardados siguen en 2 (D-191).
- **Dos campos con el mismo nombre en el otro archivo:** se pregunta a cuál va cada uno (D-193).
- **«Ajuste (USD)» junto a costos en MXN** entra en USD, y la vista previa lo muestra (D-193).

Solo Antonio cambia los límites.

## 6. Limitaciones vigentes

1. **Una obra guardada con M1.2.8 no se abre en M1.2.7,** y no hay ruta de regreso. Conviene respaldar antes.
2. **El archivo lleva todos sus documentos.** Antes de mandarlo a un cliente, quita los que no deban ir, usa «Guardar como» y
   manda ese archivo nuevo.
3. **En un disco lento, una memoria USB u OneDrive tardará más,** y cancelar puede tardar más de un segundo.
4. **Guardar con 50 000 materiales cambiados de golpe detiene la ventana** mientras termina.
5. **«Fecha» y «Fecha del precio» se leen día/mes/año,** sin preguntar.

La lista completa está en `ENTREGA_M1.2.8.md`, §5.

## 7. Mejoras diferidas

| Qué | Etapa |
|---|---|
| Importar y exportar archivos de Excel completos | M1.9 |
| Descripción, comentario, longitud y formato en los campos de la hoja | Sin etapa |
| Usos reales, e insertar un componente en varias matrices | M1.3 |

Sigue M1.2.9, que no se ha iniciado.
