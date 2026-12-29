# M1.2.8: medición de los documentos y de los campos

Son los tiempos que pide la sección 7 de `PLAN_M1.2.8.md`. Con ellos **Antonio decidió los ocho límites el 28/12/2026, a las 11:45, hora de México: «Sí, los ocho»** (D‑179). Solo él los cambia.

Los campos personalizados se midieron en el paso 6, con 50 000 materiales. Están en su propia sección.

## Límites de los documentos

La CI de Linux y Windows los exige a lo peor de todas las cargas, con el ejecutable optimizado. En otro equipo los tiempos solo se anotan.

| # | Qué se limita | Lo peor en Linux | Lo peor en Windows | Límite |
|---|---|---|---|---|
| 1 | Abrir la obra | 0.12 s | 0.52 s | **2 s** |
| 2 | Agregar, abrir o guardar un documento de 25 MB | 0.14 s | 6.84 s | **10 s** |
| 3 | Guardar un cambio de texto | 0.02 s | 0.03 s | **0.5 s** |
| 4 | «Guardar como», copiar a una biblioteca o restaurar | 3.0 s | 5.2 s | **15 s** |
| 5 | Respaldar en .zip | 7.3 s | 12.1 s | **30 s** |
| 6 | La pausa más larga de la ventana | 0.06 s | 0.25 s | **0.5 s** |
| 7 | Detener una tarea | 0.17 s | 0.45 s | **1 s** |
| 8 | La memoria más alta | 268 MB | 189 MB | **500 MB** |

**Por qué queda margen.** Las computadoras de GitHub cambian de una corrida a otra. Con un límite pegado a lo medido, la CI fallaría sin que el programa estuviera peor. Son topes para detectar que algo se echó a perder, no los tiempos de uso normal.

**El límite 2 tenía una rareza en Windows.** Casi siempre tardaba entre 0.36 y 0.54 s, y en unas pocas veces mucho más. Había una espera de más en el programa, y se quitó: está en «Dos esperas de más que se quitaron».

**La pausa de 0.25 s** ocurrió una vez, al abrir la obra de 300 MB. La siguiente más larga fue de 0.07 s.

Siguen vigentes los límites de duplicados (D‑164) y las 200 milésimas de F5.

## Cómo queda al terminar el paso 4

El programa completo de los pasos 1 a 4, sin las dos esperas que se explican abajo, en la corrida [52361663238](https://github.com/JAAM08/NEODAPUS/actions/runs/52361663238), commit `db36fc6`. Lo peor de cinco veces con hasta 300 MB. Cumple los ocho límites en los dos sistemas.

| # | Qué se limita | Lo peor en Linux | Lo peor en Windows | Límite |
|---|---|---|---|---|
| 1 | Abrir la obra | 0.11 s | 0.25 s | 2 s |
| 2 | Agregar, abrir o guardar un documento de 25 MB | 0.33 s | 1.22 s | 10 s |
| 3 | Guardar un cambio de texto | 0.07 s | 0.03 s | 0.5 s |
| 4 | «Guardar como», copiar a una biblioteca o restaurar | 3.5 s | 3.5 s | 15 s |
| 5 | Respaldar en .zip | 8.3 s | 7.0 s | 30 s |
| 6 | La pausa más larga de la ventana | 0.07 s | 0.18 s | 0.5 s |
| 7 | Detener una tarea | 0.46 s | 0.35 s | 1 s |
| 8 | La memoria más alta | 347 MB | 261 MB | 500 MB |

Procesadores: AMD EPYC 9V74 en Linux y AMD EPYC 9V45 en Windows, con 4 núcleos y 16 GB.

## Medición del código aprobado

Corrida [52431284169](https://github.com/JAAM08/NEODAPUS/actions/runs/52431284169), commit `29d49d2`. Cumple todos los límites en los dos sistemas.

| Qué se limita | Lo peor en Linux | Lo peor en Windows | Límite |
|---|---|---|---|
| Abrir la obra con documentos | 0.08 s | 0.35 s | 2 s |
| Agregar, abrir o guardar un documento de 25 MB | 0.26 s | 1.47 s | 10 s |
| Guardar un cambio de texto | 0.06 s | 0.02 s | 0.5 s |
| «Guardar como», copiar a una biblioteca o restaurar | 3.4 s | 5.2 s | 15 s |
| Respaldar en .zip | 7.8 s | 13.1 s | 30 s |
| La pausa más larga de la ventana, con documentos | 0.06 s | 0.06 s | 0.5 s |
| Detener una tarea | 0.36 s | 0.45 s | 1 s |
| La memoria más alta | 348 MB | 259 MB | 500 MB |
| Abrir la obra con campos | 0.94 s | 2.35 s | 3 s |
| Guardar un cambio | 0.63 s | 1.29 s | 2 s |
| Guardar con un campo cambiado en los 50 000 | 0.85 s | 1.55 s | 6 s |
| Guardar con el precio cambiado en los 50 000 | 1.38 s | 3.28 s | 6 s |
| Ordenar, filtrar, agrupar, deslizar, cambiar un valor o deshacerlo | 0.07 s | 0.21 s | 0.5 s |

**La de Linux es la segunda vez.** En la primera, en otra computadora, guardar un cambio de texto y la pausa de la ventana llegaron a 0.66 s, y cancelar un «Guardar como» con 300 MB, a 8.9 s. Ahí lo que usa el disco fue de dos a tres veces más lento, también lo que no había cambiado. Los límites no se tocaron. En un disco así de lento, cancelar puede tardar más de un segundo.

Procesadores: Intel Xeon 6973P-C en Linux e Intel Xeon Platinum 8573C en Windows.

## Medición sobre el cierre técnico

Corrida [52396181227](https://github.com/JAAM08/NEODAPUS/actions/runs/52396181227), commit `606a1dd`, con documentos y campos. Cumple los once límites en los dos sistemas.

| Qué se limita | Lo peor en Linux | Lo peor en Windows | Límite |
|---|---|---|---|
| Abrir la obra con documentos | 0.12 s | 0.19 s | 2 s |
| Agregar, abrir o guardar un documento de 25 MB | 0.17 s | 1.27 s | 10 s |
| Guardar un cambio de texto | 0.02 s | 0.02 s | 0.5 s |
| «Guardar como», copiar a una biblioteca o restaurar | 2.7 s | 3.4 s | 15 s |
| Respaldar en .zip | 8.1 s | 8.0 s | 30 s |
| La pausa más larga de la ventana, con documentos | 0.05 s | 0.07 s | 0.5 s |
| Detener una tarea | 0.25 s | 0.34 s | 1 s |
| La memoria más alta | 333 MB | 262 MB | 500 MB |
| Campos: abrir la obra | 1.57 s | 1.32 s | 3 s |
| Campos: guardar | 0.79 s | 0.85 s | 2 s |
| Campos: ordenar, filtrar, agrupar, deslizar, cambiar un valor o deshacerlo | 0.09 s | 0.11 s | 0.5 s |

Procesadores: AMD EPYC 7763 en Linux y AMD EPYC 9V45 en Windows, con 4 núcleos y 16 GB.

## Los campos personalizados, con 50 000 materiales

Es lo que pide la misma sección 7 para el paso 6. **Antonio decidió los tres límites el 28/12/2026, a las 16:12, hora de México: «Sí, los tres»** (D‑188). Solo él los cambia. La CI de Linux y Windows los exige a lo peor de todas las veces.

| Qué se limita | Lo peor en Linux | Lo peor en Windows | Límite |
|---|---|---|---|
| Abrir la obra | 1.2 s | 1.5 s | **3 s** |
| Guardar | 0.8 s | 1.0 s | **2 s** |
| Ordenar, filtrar, agrupar, deslizar, cambiar un valor o deshacerlo | 0.09 s | 0.11 s | **0.5 s** |

- **Programa:** el de verdad, optimizado y con su ventana. Commit `4887db4b860cd8376191e0a7d6fe15fce625288b`, corrida [52392199510](https://github.com/JAAM08/NEODAPUS/actions/runs/52392199510).
- **Datos:** 50 000 materiales inventados con diez campos, dos de ellos calculados, y las diez columnas a la vista.
- **Repeticiones:** cinco de cada caso.
- **Tiempo:** desde que se pide hasta que la ventana ya lo enseña con la lista calculada otra vez.
- **Además se comprueba el resultado:** el orden, cuántos quedan con cada filtro y el valor del calculado, con una cuenta aparte.
- **Procesadores:** Intel Xeon Platinum 8573C en Linux y AMD EPYC 9V74 en Windows, con 4 núcleos y 16 GB.

### Lo peor de cinco veces, en milisegundos

| Qué se hace | Linux | Windows |
|---|---|---|
| Abrir la obra | 1 249 | 1 536 |
| Ordenar por un texto | 51 | 80 |
| Ordenar por un número | 40 | 51 |
| Ordenar por un calculado | 83 | 107 |
| Filtrar por un texto | 50 | 65 |
| Filtrar por una fecha | 40 | 54 |
| Filtrar por un calculado | 86 | 103 |
| Agrupar por un campo | 59 | 78 |
| Deslizar la lista: el cuadro más lento | 23 | 34 |
| Cambiar un valor que usa un calculado | 76 | 98 |
| Deshacer ese cambio | 76 | 98 |
| Guardar | 807 | 997 |

**Por qué la primera vez guarda más lento.** La obra de la prueba trae 50 000 precios sin su registro en el historial. Al abrirla el programa los registra, como a cualquier obra así, y el primer guardado escribe los 50 000 registros. Después solo escribe lo que cambió: 0.15 s en Linux y 0.22 s en Windows.

**Corrección del 28/12/2026 (D‑190).** Aquí decía que ese primer guardado es lo que tarda guardar un cambio en todos los materiales a la vez. No es el mismo caso, y tarda más: hay que actualizar los 50 000 y, si cambió su precio, agregar además su registro al historial. Lo señaló la revisión final. Desde entonces se mide aparte, en la sección que sigue.

### Guardar con los 50 000 materiales cambiados

**Antonio decidió su límite el 28/12/2026, a las 17:43, hora de México: «6 s en ese caso»** (D‑191). Los demás guardados siguen en 2 s.

Se cambia un campo en los 50 000 y se guarda; luego se cambia el precio de los 50 000 y se guarda. Son cinco vueltas seguidas sobre la misma obra. Cada precio nuevo agrega 50 000 registros al historial, así que cada vuelta tarda un poco más: la última lleva 300 000. Tiempos de guardar, en milisegundos:

| Qué cambió en los 50 000 | Sistema | Antes, `1e40996` | Después, `edb5f70` |
|---|---|---|---|
| Un campo | Linux | 1 031 · 1 074 · 1 159 · 1 146 · 1 275 | 820 · 781 · 854 · 874 · 924 |
| Un campo | Windows | 1 701 · 1 821 · 1 942 · 1 831 · 1 952 | 1 362 · 1 386 · 1 580 · 1 754 · 1 995 |
| El precio | Linux | 1 437 · 1 510 · 1 535 · 1 655 · 2 012 | 1 164 · 1 321 · 1 408 · 1 479 · 1 546 |
| El precio | Windows | 2 326 · 2 618 · 2 909 · 3 383 · 4 116 | 2 331 · 2 742 · 3 129 · 3 407 · 4 549 |

- **Corridas:** [52405238178](https://github.com/JAAM08/NEODAPUS/actions/runs/52405238178), la de antes, y [52409435848](https://github.com/JAAM08/NEODAPUS/actions/runs/52409435848), la de después.
- **Las computadoras no fueron las mismas,** y en Windows la segunda fue más lenta: cambiar los 50 000, que no se tocó, pasó de 0.67 a 0.93 s. Por eso en Windows no se puede decir cuánto mejoró. En un mismo equipo con Linux, guardar con el precio cambiado bajó de 1.7 s a 1.4 s, y con un campo, de 1.4 s a 0.8 s.
- **Procesadores:** AMD EPYC 9V74 en los dos sistemas la primera vez; Intel Xeon 6973P-C en Linux y AMD EPYC 7763 en Windows la segunda.
- **Mientras guarda, la ventana se detiene.** Cambiar los 50 000 tarda hasta 0.9 s y solo se anota, sin límite.

**Ordenar por un texto se corrigió antes de proponer los límites.** Tardaba cerca de 0.4 s y ahora 0.05 s en Linux (D‑185). Una medición anterior, la corrida 52390410024, no sirve para la lista: medía cuadros en que la lista no estaba a la vista. Ahora la medición exige que se haya calculado y dibujado.

### Las cinco veces: Linux

| Qué se hace | Tiempo | Pausa más larga |
|---|---|---|
| Abrir la obra | 1 024 · 1 249 · 1 162 · 1 129 · 1 211 | 44 |
| Ordenar por un texto | 48 · 51 · 49 · 48 · 48 | 51 |
| Ordenar por un número | 38 · 40 · 39 · 38 · 39 | 40 |
| Ordenar por un calculado | 79 · 81 · 83 · 80 · 81 | 83 |
| Filtrar por un texto | 50 · 43 · 46 · 44 · 43 | 50 |
| Filtrar por una fecha | 39 · 39 · 40 · 40 · 39 | 40 |
| Filtrar por un calculado | 86 · 82 · 85 · 83 · 83 | 86 |
| Agrupar por un campo | 56 · 54 · 59 · 56 · 57 | 59 |
| Deslizar la lista: el cuadro más lento | 21 · 21 · 23 · 21 · 22 | 23 |
| Cambiar un valor que usa un calculado | 76 · 73 · 71 · 76 · 72 | 76 |
| Deshacer ese cambio | 75 · 72 · 70 · 76 · 72 | 76 |
| Guardar | 807 · 146 · 144 · 150 · 143 | 807 |

### Las cinco veces: Windows

| Qué se hace | Tiempo | Pausa más larga |
|---|---|---|
| Abrir la obra | 1 314 · 1 497 · 1 513 · 1 536 · 1 506 | 55 |
| Ordenar por un texto | 78 · 80 · 80 · 78 · 78 | 80 |
| Ordenar por un número | 49 · 49 · 51 · 50 · 49 | 51 |
| Ordenar por un calculado | 106 · 106 · 107 · 107 · 106 | 107 |
| Filtrar por un texto | 65 · 53 · 54 · 53 · 53 | 65 |
| Filtrar por una fecha | 51 · 54 · 53 · 54 · 53 | 54 |
| Filtrar por un calculado | 101 · 103 · 103 · 101 · 102 | 103 |
| Agrupar por un campo | 76 · 77 · 77 · 78 · 76 | 78 |
| Deslizar la lista: el cuadro más lento | 20 · 24 · 33 · 34 · 33 | 34 |
| Cambiar un valor que usa un calculado | 98 · 97 · 97 · 98 · 98 | 98 |
| Deshacer ese cambio | 95 · 98 · 97 · 98 · 97 | 98 |
| Guardar | 997 · 216 · 215 · 218 · 215 | 997 |

## Dos esperas de más que se quitaron

Las tablas de documentos de abajo son de la primera corrida, con la que se decidieron los límites. Después se midió dos veces más en Windows. **La segunda corrida, con el mismo programa, habría rebasado dos de los ocho límites:** abrir un documento de 25 MB tardó una vez 12.2 s (límite: 10) y detener un guardado, una vez 1.13 s (límite: 1). No era solo la computadora de GitHub.

1. **Al agregar o abrir un documento.** El programa hace una copia temporal y esperaba a que Windows la dejara escrita en el disco. Si el disco tenía otras escrituras pendientes, esperaba también por ellas. No hacía falta: es una copia que se borra al cerrar, y su contenido se comprueba con la huella. Se quitó en `838fa49`. Guardar la obra sigue esperando al disco, porque ahí sí hace falta.
2. **Al detener un guardado.** Con un documento grande, SQLite empezaba a escribir en el archivo antes de confirmar. Cancelar obligaba a regresarlo y a esperar al disco. Ahora hasta 64 MB esperan en memoria: con un documento de 25 MB el archivo no se toca hasta confirmar, y cancelar solo suelta memoria. Una prueba lo comprueba.

| Corrida en Windows | Programa | Procesador | Lo peor al agregar o abrir 25 MB | Veces que pasó de medio segundo |
|---|---|---|---|---|
| [52347069181](https://github.com/JAAM08/NEODAPUS/actions/runs/52347069181) | `bf3f209`, con la espera | Intel 8573C | 6.84 s | 7 de 40 |
| [52350476776](https://github.com/JAAM08/NEODAPUS/actions/runs/52350476776) | `aa48aa4`, con la espera | AMD 9V74 | 12.16 s | 4 de 40 |
| [52352091876](https://github.com/JAAM08/NEODAPUS/actions/runs/52352091876) | `838fa49`, sin la espera | AMD 7763 | 1.63 s | 2 de 40 |
| La misma, ocho vueltas más | `838fa49`, sin la espera | AMD 7763 | 0.22 s | 0 de 64 |

**Lo que no está comprobado.** Las corridas usaron procesadores distintos, así que no son una comparación exacta. Y quedan dos casos de cerca de 1.5 s, seguidos, sin una causa vista. Desde ahora, cuando un documento tarda más de medio segundo, la medición anota lo que el disco tarda por su cuenta en ese momento.

## Cómo se midieron los documentos

- **Programa:** el de verdad, optimizado y con su ventana. Commit `bf3f20997b6a29543fae6087bc9eb180a50f19d0`, corrida [52347069181](https://github.com/JAAM08/NEODAPUS/actions/runs/52347069181) de GitHub Actions.
- **Datos:** una obra inventada de 500 recursos, sin documentos, con 50 MB y con 300 MB. En pocos archivos de 25 MB o en muchos chicos.
- **Repeticiones:** cinco de cada caso. Se anotan las cinco y la peor.
- **Pausa:** el tiempo más largo entre dos cuadros de la ventana mientras trabaja.
- **Detener:** desde que se cancela a la mitad hasta que la tarea se detiene de verdad.
- **Memoria:** la más alta del programa completo durante el caso.
- **Al terminar** se comparan los documentos con los originales: llegaron iguales, y cancelar no cambió ningún archivo.

| | Linux | Windows |
|---|---|---|
| Procesador | AMD EPYC 7763 64-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C |
| Núcleos | 4 | 4 |
| Memoria | 15.6 GB | 16.0 GB |
| Sistema | Ubuntu 26.04.1 LTS | Microsoft Windows Server 2025 Datacenter 10.0.26100 |
| Equipo de GitHub | ubuntu26 20261214.36.1 | win25-vs2026 20261213.340.1 |
| Dibujo de la ventana | sin tarjeta de video (Mesa) | sin tarjeta de video (Mesa) |

No se midió en un disco lento, una memoria USB ni OneDrive, donde tardará más. Tampoco en la computadora de Antonio.

## Lo peor de cada caso

### Linux: lo peor de cinco veces, en milisegundos

| Qué se hace | Sin documentos | 50 MB, 2 grandes | 50 MB, 51 archivos | 300 MB, 12 grandes | 300 MB, 551 archivos |
|---|---|---|---|---|---|
| Abrir la obra | 37 | 53 | 45 | 124 | 124 |
| Agregar un documento de 25 MB | - | 76 | 64 | 64 | 63 |
| Guardar con el documento nuevo | - | 140 | 143 | 138 | 125 |
| Guardar un cambio de texto | 21 | 24 | 19 | 20 | 19 |
| Abrir un documento de 25 MB | - | 57 | 50 | 50 | 62 |
| «Guardar como» | 58 | 359 | 441 | 2 024 | 2 719 |
| Copiar los documentos a una biblioteca | 46 | 309 | 408 | 2 215 | 2 473 |
| Respaldar en .zip | 65 | 1 084 | 1 118 | 6 907 | 7 289 |
| Restaurar el .zip | 45 | 389 | 422 | 2 350 | 3 047 |
| Detener: agregar un documento de 25 MB | - | 31 | 16 | 31 | 43 |
| Detener: guardar con el documento nuevo | - | 121 | 124 | 108 | 123 |
| Detener: «Guardar como» | - | 137 | 169 | 147 | 84 |
| Detener: copiar los documentos a una biblioteca | - | 14 | 14 | 14 | 20 |
| Detener: respaldar en .zip | - | 15 | 15 | 45 | 48 |
| Detener: restaurar el .zip | - | 16 | 16 | 66 | 82 |

### Windows: lo peor de cinco veces, en milisegundos

| Qué se hace | Sin documentos | 50 MB, 2 grandes | 50 MB, 51 archivos | 300 MB, 12 grandes | 300 MB, 551 archivos |
|---|---|---|---|---|---|
| Abrir la obra | 43 | 125 | 79 | 520 | 359 |
| Agregar un documento de 25 MB | - | 435 | 3 682 | 6 838 | 1 861 |
| Guardar con el documento nuevo | - | 236 | 284 | 1 449 | 1 430 |
| Guardar un cambio de texto | 34 | 22 | 25 | 27 | 22 |
| Abrir un documento de 25 MB | - | 384 | 2 177 | 4 443 | 858 |
| «Guardar como» | 67 | 711 | 982 | 4 700 | 5 225 |
| Copiar los documentos a una biblioteca | 54 | 636 | 804 | 4 378 | 4 968 |
| Respaldar en .zip | 84 | 1 837 | 1 927 | 12 052 | 11 630 |
| Restaurar el .zip | 63 | 724 | 819 | 4 023 | 3 917 |
| Detener: agregar un documento de 25 MB | - | 407 | 31 | 371 | 30 |
| Detener: guardar con el documento nuevo | - | 32 | 33 | 35 | 32 |
| Detener: «Guardar como» | - | 395 | 446 | 165 | 158 |
| Detener: copiar los documentos a una biblioteca | - | 21 | 30 | 18 | 30 |
| Detener: respaldar en .zip | - | 41 | 21 | 150 | 33 |
| Detener: restaurar el .zip | - | 84 | 31 | 207 | 51 |

## Las cinco veces de cada caso

Tiempo y pausa en milisegundos, memoria en MB. Un guion quiere decir que no aplica o que terminó antes de poder detenerse.

### Linux, sin documentos

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 27 · 37 · 35 · 36 · 35 | 27 · 37 · 35 · 36 · 35 | 131 · 139 · 140 · 140 · 140 |
| Guardar un cambio de texto | 21 · 19 · 20 · 19 · 20 | 21 · 19 · 20 · 19 · 20 | 136 · 139 · 140 · 140 · 140 |
| «Guardar como» | 57 · 58 · 57 · 58 · 56 | 57 · 58 · 57 · 58 · 56 | 136 · 140 · 140 · 140 · 140 |
| Copiar los documentos a una biblioteca | 35 · 44 · 45 · 45 · 46 | 21 · 16 · 16 · 16 · 16 | 139 · 140 · 140 · 140 · 140 |
| Respaldar en .zip | 65 · 60 · 61 · 61 · 61 | 17 · 16 · 16 · 16 · 16 | 140 · 140 · 140 · 140 · 140 |
| Restaurar el .zip | 45 · 32 · 32 · 45 · 32 | 16 · 16 · 16 · 16 · 16 | 140 · 140 · 140 · 140 · 140 |

### Linux, 50 MB, 2 grandes

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 45 · 40 · 40 · 53 · 41 | 16 · 14 · 14 · 14 · 14 | 140 · 162 · 162 · 212 · 162 |
| Agregar un documento de 25 MB | 63 · 64 · 64 · 49 · 76 | 17 · 17 · 17 · 17 · 21 | 203 · 203 · 203 · 212 · 203 |
| Guardar con el documento nuevo | 112 · 114 · 122 · 140 · 139 | 17 · 17 · 17 · 17 · 22 | 237 · 237 · 237 · 237 · 238 |
| Guardar un cambio de texto | 18 · 18 · 18 · 18 · 24 | 18 · 18 · 18 · 18 · 24 | 212 · 212 · 212 · 212 · 212 |
| Abrir un documento de 25 MB | 47 · 46 · 49 · 46 · 57 | 16 · 16 · 18 · 17 · 21 | 212 · 212 · 212 · 212 · 212 |
| «Guardar como» | 359 · 332 · 327 · 323 · 329 | 23 · 22 · 20 · 21 · 23 | 237 · 237 · 237 · 237 · 237 |
| Copiar los documentos a una biblioteca | 289 · 309 · 305 · 304 · 285 | 18 · 18 · 19 · 18 · 17 | 239 · 264 · 262 · 264 · 264 |
| Respaldar en .zip | 1 034 · 1 084 · 1 072 · 1 074 · 1 044 | 25 · 26 · 25 · 25 · 26 | 212 · 212 · 262 · 212 · 212 |
| Restaurar el .zip | 389 · 377 · 374 · 380 · 377 | 24 · 27 · 24 · 23 · 23 | 212 · 212 · 262 · 212 · 212 |
| Detener: agregar un documento de 25 MB | 14 · 14 · 14 · 31 · 17 | 17 · 17 · 16 · 17 · 17 | 168 · 189 · 193 · 212 · 191 |
| Detener: guardar con el documento nuevo | 110 · 110 · 120 · 103 · 121 | 17 · 17 · 20 · 18 · 23 | 237 · 237 · 237 · 237 · 238 |
| Detener: «Guardar como» | 15 · 124 · 137 · 15 · 18 | 17 · 22 · 18 · 17 · 22 | 237 · 237 · 237 · 237 · 237 |
| Detener: copiar los documentos a una biblioteca | 13 · 14 · 13 · 14 · 13 | 16 · 16 · 16 · 16 · 16 | 212 · 212 · 237 · 212 · 212 |
| Detener: respaldar en .zip | 15 · 15 · 15 · 15 · 14 | 16 · 18 · 17 · 17 · 18 | 212 · 212 · 262 · 212 · 212 |
| Detener: restaurar el .zip | 16 · 15 · 15 · 15 · 15 | 19 · 18 · 17 · 18 · 16 | 212 · 212 · 262 · 212 · 212 |

### Linux, 50 MB, 51 archivos

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 45 · 41 · 40 · 40 · 40 | 15 · 14 · 13 · 13 · 13 | 162 · 165 · 165 · 164 · 164 |
| Agregar un documento de 25 MB | 64 · 63 · 62 · 63 · 62 | 17 · 16 · 16 · 17 · 17 | 203 · 203 · 203 · 203 · 203 |
| Guardar con el documento nuevo | 109 · 143 · 121 · 113 · 110 | 17 · 18 · 17 · 17 · 17 | 238 · 238 · 238 · 238 · 238 |
| Guardar un cambio de texto | 18 · 19 · 18 · 19 · 19 | 18 · 19 · 18 · 19 · 19 | 212 · 212 · 212 · 212 · 212 |
| Abrir un documento de 25 MB | 49 · 46 · 50 · 47 · 48 | 17 · 16 · 18 · 17 · 17 | 212 · 212 · 212 · 212 · 212 |
| «Guardar como» | 441 · 425 · 393 · 378 · 401 | 22 · 24 · 23 · 24 · 23 | 239 · 239 · 239 · 239 · 239 |
| Copiar los documentos a una biblioteca | 408 · 390 · 361 · 361 · 358 | 22 · 21 · 25 · 21 · 24 | 241 · 241 · 241 · 241 · 241 |
| Respaldar en .zip | 1 072 · 1 089 · 1 086 · 1 118 · 1 085 | 24 · 25 · 24 · 25 · 27 | 165 · 165 · 164 · 164 · 165 |
| Restaurar el .zip | 422 · 414 · 420 · 420 · 411 | 23 · 22 · 24 · 24 · 23 | 165 · 165 · 164 · 164 · 165 |
| Detener: agregar un documento de 25 MB | 13 · 16 · 14 · 14 · 14 | 16 · 18 · 16 · 17 · 17 | 177 · 192 · 193 · 192 · 191 |
| Detener: guardar con el documento nuevo | 124 · 13 · 107 · 109 · 108 | 17 · 16 · 17 · 18 · 17 | 238 · 185 · 238 · 238 · 238 |
| Detener: «Guardar como» | 169 · 169 · 145 · 152 · 147 | 22 · 21 · 19 · 22 · 18 | 239 · 239 · 239 · 239 · 239 |
| Detener: copiar los documentos a una biblioteca | 13 · 14 · 13 · 13 · 13 | 16 · 17 · 16 · 16 · 16 | 163 · 163 · 214 · 214 · 214 |
| Detener: respaldar en .zip | 14 · 15 · 14 · 15 · 15 | 17 · 17 · 16 · 16 · 17 | 165 · 165 · 164 · 164 · 165 |
| Detener: restaurar el .zip | 15 · 16 · 15 · 16 · 15 | 18 · 17 · 16 · 17 · 20 | 165 · 165 · 164 · 164 · 165 |

### Linux, 300 MB, 12 grandes

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 121 · 124 · 123 · 121 · 122 | 16 · 14 · 14 · 14 · 15 | 140 · 191 · 167 · 216 · 167 |
| Agregar un documento de 25 MB | 64 · 49 · 63 · 46 · 63 | 18 · 18 · 17 · 17 · 16 | 181 · 191 · 207 · 216 · 207 |
| Guardar con el documento nuevo | 138 · 92 · 109 · 97 · 121 | 17 · 17 · 17 · 21 · 17 | 216 · 216 · 241 · 216 · 241 |
| Guardar un cambio de texto | 19 · 20 · 18 · 18 · 20 | 19 · 20 · 18 · 18 · 20 | 190 · 216 · 216 · 216 · 216 |
| Abrir un documento de 25 MB | 46 · 50 · 50 · 47 · 46 | 16 · 18 · 19 · 16 · 16 | 190 · 216 · 216 · 216 · 216 |
| «Guardar como» | 1 992 · 1 798 · 2 024 · 1 871 · 1 996 | 28 · 26 · 27 · 25 · 27 | 216 · 216 · 241 · 216 · 241 |
| Copiar los documentos a una biblioteca | 1 685 · 2 211 · 1 770 · 2 215 · 1 653 | 29 · 24 · 27 · 27 · 24 | 243 · 268 · 268 · 268 · 268 |
| Respaldar en .zip | 6 796 · 6 806 · 6 907 · 6 767 · 6 697 | 31 · 28 · 39 · 27 · 28 | 191 · 167 · 216 · 167 · 216 |
| Restaurar el .zip | 2 350 · 2 150 · 2 302 · 2 289 · 2 304 | 31 · 28 · 26 · 26 · 29 | 191 · 167 · 216 · 167 · 216 |
| Detener: agregar un documento de 25 MB | 14 · 30 · 15 · 31 · 15 | 17 · 17 · 16 · 16 · 16 | 171 · 191 · 197 · 216 · 196 |
| Detener: guardar con el documento nuevo | 14 · 91 · 108 · 81 · 107 | 15 · 16 · 17 · 18 · 17 | 163 · 216 · 241 · 216 · 241 |
| Detener: «Guardar como» | 147 · 146 · 131 · 63 · 147 | 24 · 27 · 25 · 24 · 24 | 216 · 216 · 241 · 216 · 241 |
| Detener: copiar los documentos a una biblioteca | 14 · 13 · 13 · 13 · 13 | 23 · 21 · 17 · 16 · 19 | 191 · 216 · 216 · 216 · 216 |
| Detener: respaldar en .zip | 45 · 44 · 44 · 43 · 38 | 17 · 17 · 17 · 16 · 22 | 191 · 167 · 216 · 167 · 216 |
| Detener: restaurar el .zip | 65 · 66 · 66 · 66 · 63 | 25 · 27 · 24 · 25 · 24 | 191 · 167 · 216 · 167 · 216 |

### Linux, 300 MB, 551 archivos

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 120 · 122 · 124 · 122 · 122 | 15 · 14 · 14 · 15 · 14 | 216 · 168 · 169 · 168 · 169 |
| Agregar un documento de 25 MB | 46 · 62 · 63 · 62 · 63 | 16 · 16 · 17 · 16 · 17 | 216 · 207 · 207 · 207 · 207 |
| Guardar con el documento nuevo | 95 · 120 · 123 · 125 · 125 | 17 · 17 · 17 · 17 · 17 | 217 · 242 · 242 · 242 · 242 |
| Guardar un cambio de texto | 18 · 18 · 19 · 18 · 18 | 18 · 18 · 19 · 18 · 18 | 217 · 216 · 216 · 216 · 216 |
| Abrir un documento de 25 MB | 46 · 62 · 47 · 46 · 46 | 16 · 17 · 16 · 16 · 16 | 217 · 216 · 216 · 216 · 216 |
| «Guardar como» | 2 510 · 2 719 · 2 603 · 2 554 · 2 513 | 25 · 33 · 28 · 24 · 26 | 243 · 243 · 243 · 243 · 243 |
| Copiar los documentos a una biblioteca | 2 434 · 2 378 · 2 449 · 2 429 · 2 473 | 27 · 26 · 26 · 27 · 26 | 245 · 245 · 245 · 245 · 245 |
| Respaldar en .zip | 7 136 · 7 031 · 7 235 · 7 064 · 7 289 | 28 · 27 · 30 · 27 · 32 | 168 · 169 · 168 · 169 · 168 |
| Restaurar el .zip | 2 664 · 2 519 · 3 047 · 2 700 · 2 680 | 27 · 26 · 34 · 25 · 25 | 168 · 169 · 168 · 169 · 168 |
| Detener: agregar un documento de 25 MB | 43 · 13 · 13 · 14 · 14 | 16 · 17 · 17 · 17 · 17 | 216 · 198 · 198 · 197 · 198 |
| Detener: guardar con el documento nuevo | 76 · 121 · 123 · 107 · 112 | 18 · 17 · 20 · 17 · 18 | 217 · 242 · 242 · 242 · 242 |
| Detener: «Guardar como» | 63 · 82 · 83 · 83 · 84 | 23 · 27 · 26 · 24 · 27 | 217 · 216 · 216 · 216 · 216 |
| Detener: copiar los documentos a una biblioteca | 19 · 19 · 18 · 20 · 18 | 24 · 24 · 23 · 24 · 25 | 217 · 217 · 217 · 218 · 217 |
| Detener: respaldar en .zip | 44 · 46 · 48 · 46 · 48 | 19 · 16 · 17 · 18 · 18 | 168 · 169 · 168 · 169 · 168 |
| Detener: restaurar el .zip | 63 · 64 · 67 · 64 · 82 | 23 · 24 · 26 · 24 · 24 | 168 · 169 · 168 · 169 · 168 |

### Windows, sin documentos

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 35 · 43 · 43 · 41 · 41 | 35 · 43 · 43 · 41 · 41 | 99 · 105 · 105 · 105 · 107 |
| Guardar un cambio de texto | 34 · 20 · 19 · 19 · 18 | 34 · 20 · 19 · 19 · 18 | 104 · 105 · 106 · 106 · 106 |
| «Guardar como» | 66 · 67 · 64 · 65 · 64 | 66 · 67 · 64 · 65 · 64 | 105 · 105 · 106 · 106 · 106 |
| Copiar los documentos a una biblioteca | 46 · 52 · 54 · 50 · 47 | 28 · 21 · 20 · 20 · 30 | 108 · 108 · 109 · 109 · 109 |
| Respaldar en .zip | 84 · 80 · 81 · 64 · 69 | 19 · 19 · 30 · 35 · 23 | 106 · 107 · 108 · 108 · 109 |
| Restaurar el .zip | 51 · 63 · 44 · 54 · 44 | 19 · 30 · 18 · 21 · 18 | 107 · 108 · 107 · 109 · 108 |

### Windows, 50 MB, 2 grandes

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 64 · 62 · 56 · 125 · 64 | 23 · 22 · 36 · 73 · 24 | 106 · 107 · 105 · 106 · 106 |
| Agregar un documento de 25 MB | 427 · 413 · 435 · 395 · 379 | 36 · 31 · 33 · 33 · 37 | 132 · 136 · 136 · 133 · 133 |
| Guardar con el documento nuevo | 217 · 222 · 219 · 236 · 220 | 32 · 34 · 32 · 21 · 32 | 184 · 185 · 185 · 185 · 185 |
| Guardar un cambio de texto | 19 · 22 · 19 · 21 · 19 | 19 · 22 · 19 · 21 · 19 | 106 · 107 · 107 · 108 · 108 |
| Abrir un documento de 25 MB | 383 · 384 · 359 · 381 · 362 | 33 · 35 · 35 · 33 · 32 | 132 · 133 · 133 · 133 · 133 |
| «Guardar como» | 677 · 707 · 697 · 711 · 707 | 35 · 33 · 35 · 34 · 28 | 185 · 186 · 185 · 185 · 185 |
| Copiar los documentos a una biblioteca | 620 · 604 · 595 · 636 · 601 | 29 · 20 · 35 · 32 · 32 | 187 · 186 · 187 · 187 · 188 |
| Respaldar en .zip | 1 648 · 1 786 · 1 785 · 1 837 · 1 763 | 31 · 34 · 34 · 34 · 33 | 111 · 111 · 112 · 112 · 112 |
| Restaurar el .zip | 526 · 557 · 563 · 533 · 724 | 21 · 25 · 35 · 20 · 35 | 111 · 111 · 111 · 112 · 112 |
| Detener: agregar un documento de 25 MB | 407 · 25 · 407 · 19 · 381 | 35 · 25 · 35 · 19 · 35 | 136 · 120 · 134 · 123 · 135 |
| Detener: guardar con el documento nuevo | 25 · 20 · 27 · 32 · 21 | 25 · 20 · 27 · 32 · 21 | 119 · 120 · 123 · 119 · 120 |
| Detener: «Guardar como» | 12 · 20 · 395 · 14 · 12 | 25 · 22 · 33 · 35 · 32 | 184 · 185 · 185 · 185 · 185 |
| Detener: copiar los documentos a una biblioteca | 21 · 12 · 13 · 14 · 12 | 32 · 21 · 22 · 34 · 21 | 110 · 110 · 110 · 111 · 111 |
| Detener: respaldar en .zip | 20 · 14 · 41 · 13 · 12 | 20 · 20 · 20 · 20 · 28 | 111 · 112 · 112 · 112 · 112 |
| Detener: restaurar el .zip | 11 · 28 · 84 · 20 · 13 | 34 · 34 · 31 · 33 · 33 | 107 · 107 · 108 · 109 · 110 |

### Windows, 50 MB, 51 archivos

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 64 · 65 · 79 · 66 · 79 | 21 · 23 · 38 · 24 · 22 | 109 · 108 · 107 · 107 · 107 |
| Agregar un documento de 25 MB | 457 · 391 · 423 · 465 · 3 682 | 47 · 35 · 33 · 35 · 37 | 139 · 135 · 141 · 139 · 139 |
| Guardar con el documento nuevo | 222 · 231 · 223 · 238 · 284 | 21 · 33 · 22 · 23 · 27 | 186 · 186 · 186 · 185 · 186 |
| Guardar un cambio de texto | 19 · 20 · 17 · 21 · 25 | 19 · 20 · 17 · 21 · 25 | 110 · 110 · 110 · 109 · 110 |
| Abrir un documento de 25 MB | 412 · 396 · 409 · 439 · 2 177 | 32 · 35 · 33 · 34 · 37 | 135 · 135 · 135 · 134 · 136 |
| «Guardar como» | 811 · 805 · 815 · 958 · 982 | 31 · 30 · 34 · 30 · 27 | 186 · 187 · 186 · 188 · 189 |
| Copiar los documentos a una biblioteca | 759 · 733 · 725 · 790 · 804 | 30 · 30 · 34 · 28 · 23 | 187 · 189 · 188 · 188 · 189 |
| Respaldar en .zip | 1 784 · 1 868 · 1 880 · 1 927 · 1 792 | 31 · 35 · 33 · 33 · 26 | 113 · 113 · 112 · 113 · 113 |
| Restaurar el .zip | 662 · 785 · 600 · 819 · 585 | 35 · 33 · 34 · 30 · 33 | 112 · 112 · 112 · 113 · 112 |
| Detener: agregar un documento de 25 MB | 25 · 20 · 18 · 31 · 30 | 25 · 20 · 18 · 31 · 30 | 121 · 122 · 123 · 124 · 141 |
| Detener: guardar con el documento nuevo | 30 · 31 · 20 · 33 · 15 | 30 · 31 · 20 · 33 · 21 | 122 · 125 · 124 · 121 · 128 |
| Detener: «Guardar como» | 383 · 12 · 17 · 446 · 39 | 32 · 32 · 31 · 40 · 23 | 187 · 131 · 128 · 188 · 132 |
| Detener: copiar los documentos a una biblioteca | 25 · 12 · 10 · 30 · 16 | 25 · 33 · 35 · 30 · 24 | 111 · 112 · 111 · 112 · 112 |
| Detener: respaldar en .zip | 19 · 19 · 14 · 21 · 13 | 19 · 31 · 20 · 21 · 20 | 113 · 112 · 114 · 113 · 112 |
| Detener: restaurar el .zip | 31 · 12 · 30 · 21 · 18 | 29 · 20 · 30 · 31 · 33 | 111 · 110 · 110 · 111 · 110 |

### Windows, 300 MB, 12 grandes

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 520 · 260 · 263 · 272 · 264 | 252 · 23 · 24 · 36 · 33 | 107 · 92 · 57 · 36 · 38 |
| Agregar un documento de 25 MB | 414 · 432 · 425 · 460 · 6 838 | 33 · 34 · 31 · 36 · 33 | 141 · 114 · 79 · 70 · 70 |
| Guardar con el documento nuevo | 212 · 1 409 · 1 407 · 1 292 · 1 449 | 31 · 35 · 33 · 36 · 31 | 185 · 162 · 125 · 114 · 114 |
| Guardar un cambio de texto | 21 · 25 · 20 · 20 · 27 | 21 · 25 · 20 · 20 · 27 | 110 · 85 · 49 · 38 · 38 |
| Abrir un documento de 25 MB | 363 · 395 · 540 · 475 · 4 443 | 34 · 27 · 33 · 32 · 35 | 136 · 110 · 74 · 63 · 63 |
| «Guardar como» | 3 110 · 3 944 · 4 262 · 3 082 · 4 700 | 35 · 33 · 32 · 32 · 30 | 187 · 160 · 117 · 115 · 116 |
| Copiar los documentos a una biblioteca | 2 725 · 3 538 · 4 378 · 3 580 · 4 159 | 33 · 33 · 35 · 33 · 31 | 187 · 159 · 117 · 117 · 118 |
| Respaldar en .zip | 9 456 · 10 547 · 11 375 · 9 279 · 12 052 | 33 · 34 · 52 · 34 · 74 | 106 · 81 · 41 · 41 · 42 |
| Restaurar el .zip | 3 119 · 3 085 · 3 223 · 3 110 · 4 023 | 32 · 32 · 32 · 34 · 30 | 99 · 61 · 40 · 40 · 41 |
| Detener: agregar un documento de 25 MB | 18 · 25 · 33 · 371 · 29 | 18 · 25 · 33 · 32 · 29 | 126 · 106 · 62 · 67 · 56 |
| Detener: guardar con el documento nuevo | 19 · 19 · 35 · 19 · 19 | 19 · 19 · 35 · 19 · 19 | 125 · 97 · 62 · 48 · 50 |
| Detener: «Guardar como» | 165 · 49 · 55 · 69 · 66 | 35 · 33 · 33 · 30 · 32 | 187 · 161 · 122 · 115 · 115 |
| Detener: copiar los documentos a una biblioteca | 14 · 15 · 16 · 18 · 18 | 34 · 36 · 31 · 34 · 29 | 112 · 83 · 41 · 40 · 41 |
| Detener: respaldar en .zip | 42 · 33 · 41 · 38 · 150 | 34 · 32 · 23 · 34 · 30 | 108 · 82 · 41 · 40 · 43 |
| Detener: restaurar el .zip | 48 · 47 · 207 · 63 · 62 | 34 · 31 · 37 · 33 · 38 | 101 · 68 · 40 · 38 · 40 |

### Windows, 300 MB, 551 archivos

| Qué se hace | Tiempo | Pausa más larga | Memoria más alta |
|---|---|---|---|
| Abrir la obra | 359 · 283 · 282 · 274 · 274 | 32 · 23 · 22 · 34 · 36 | 39 · 38 · 37 · 37 · 38 |
| Agregar un documento de 25 MB | 1 861 · 414 · 408 · 411 · 425 | 23 · 35 · 30 · 30 · 35 | 65 · 66 · 66 · 66 · 71 |
| Guardar con el documento nuevo | 1 296 · 1 430 · 1 392 · 1 406 · 1 420 | 26 · 32 · 30 · 33 · 33 | 116 · 117 · 116 · 116 · 115 |
| Guardar un cambio de texto | 22 · 20 · 20 · 19 · 21 | 22 · 20 · 20 · 19 · 21 | 40 · 41 · 39 · 40 · 39 |
| Abrir un documento de 25 MB | 858 · 426 · 367 · 410 · 409 | 33 · 32 · 34 · 22 · 29 | 65 · 66 · 65 · 65 · 64 |
| «Guardar como» | 5 124 · 5 225 · 4 150 · 5 155 · 5 168 | 33 · 32 · 31 · 33 · 34 | 117 · 117 · 116 · 118 · 116 |
| Copiar los documentos a una biblioteca | 4 000 · 3 772 · 3 847 · 4 889 · 4 968 | 34 · 30 · 33 · 36 · 36 | 119 · 120 · 119 · 119 · 117 |
| Respaldar en .zip | 10 464 · 10 411 · 10 116 · 10 522 · 11 630 | 33 · 34 · 33 · 33 · 72 | 43 · 42 · 42 · 42 · 42 |
| Restaurar el .zip | 3 823 · 3 868 · 3 854 · 3 779 · 3 917 | 33 · 31 · 31 · 36 · 31 | 42 · 41 · 42 · 42 · 41 |
| Detener: agregar un documento de 25 MB | 18 · 22 · 30 · 30 · 21 | 18 · 22 · 30 · 30 · 21 | 53 · 55 · 55 · 56 · 53 |
| Detener: guardar con el documento nuevo | 26 · 17 · 27 · 32 · 28 | 26 · 17 · 27 · 32 · 28 | 55 · 55 · 52 · 54 · 50 |
| Detener: «Guardar como» | 158 · 50 · 63 · 68 · 58 | 27 · 33 · 32 · 32 · 29 | 44 · 44 · 44 · 43 · 43 |
| Detener: copiar los documentos a una biblioteca | 17 · 17 · 17 · 19 · 30 | 35 · 32 · 26 · 30 · 30 | 42 · 42 · 42 · 41 · 42 |
| Detener: respaldar en .zip | 32 · 30 · 29 · 33 · 20 | 31 · 35 · 28 · 29 · 21 | 43 · 43 · 42 · 43 · 43 |
| Detener: restaurar el .zip | 38 · 51 · 47 · 34 · 36 | 30 · 33 · 34 · 33 · 33 | 41 · 40 · 40 · 40 · 40 |
