# Cierre de M1.2.7

> **APROBADA Y CERRADA por Antonio el 27/12/2026, 21:27 hora de México** (28/12/2026, 03:27 UTC; bitácora D-172). Contestó
> «Si» a esta pregunta: «¿Apruebas M1.2.7 y autorizas pasarla a main, dejando ese caso para después? Con tu sí se integra a
> main y la cierro con tus pasos de Windows como pendientes». «Ese caso» es «THWN / 2», con espacios (§4).
>
> **Cerró sin la prueba a mano en Windows.** Los diez pasos quedan pendientes de Antonio, y ninguno está anotado como
> hecho. Lo que salga de ellos se corrige (§4).

## 1. Código aprobado

| Qué | Valor |
|---|---|
| Commit aprobado | `2d63194` (`2d6319421f3a3ec7eebb6bc827fe68deeefadee3`) |
| Último commit con código | `ae2490f` (`ae2490fcf87ec5fa5d27ea2132cf4b4fca87212a`). El que le sigue solo anota resultados en documentos |
| Cómo llegó a `main` | Avance directo desde `8f0da95`, sin commit de mezcla: en `main` quedó el mismo SHA que se probó |
| Corrida en la rama | [52211624855](https://github.com/JAAM08/NEODAPUS/actions/runs/52211624855), 7 de 7 trabajos correctos |
| Corrida en `main` | [52217073841](https://github.com/JAAM08/NEODAPUS/actions/runs/52217073841), 7 de 7 trabajos correctos |
| Formato del archivo | Obra 8, biblioteca 3. No cambió en esta etapa |
| Versión que se anota en los archivos | `0.1.0-m1.2.7` |
| Diseño | `DISEÑO_M1.2.md`, revisión 2.24, §6.7 y §6.8 |

El commit que agrega este cierre es posterior y es solo de documentos: `git diff --stat 2d63194..HEAD`. La rama
`revision/m1.2.7` se conserva.

## 2. Pruebas sobre `2d63194`

| Trabajo | Resultado | Duración |
|---|---|---|
| Formato, Clippy y pruebas (Linux) | Sin avisos; 854 pasan, 0 fallan | 10 min 21 s |
| Pruebas (Windows) | 854 pasan, 0 fallan | 11 min 37 s |
| Recorrido de la interfaz (Linux) | 87 de 87, y prueba de uso 597 de 597 | 11 min 9 s |
| Ejecutable (Windows) | Correcto | 3 min |
| Prueba del `.exe` en Windows | 87 de 87, y prueba de uso 597 de 597 | 9 min 56 s |
| Medición con 50 000 recursos (Linux) | Cumple los tres límites | 4 min 30 s |
| Medición con 50 000 recursos (Windows) | Cumple los tres límites | 4 min 30 s |

| Con 50 000 recursos, el peor caso | Límite de Antonio | Linux | Windows |
|---|---|---|---|
| Búsqueda completa | 10 s | 2.325 s | 3.722 s |
| Pausa más larga de la ventana | 0.3 s | 0.090 s | 0.209 s |
| Detener con Esc | 0.5 s | 0.127 s | 0.218 s |

Las cifras son de la corrida en la rama. En el equipo de desarrollo pasó también el presupuesto real de aceptación, que
cuadra al centavo; no corre en GitHub porque sus datos son privados. **Ninguna de estas pruebas sustituye abrir y usar el
programa en Windows.**

## 3. Alcance y revisiones

Los ocho pasos del plan están completos: homologar y revertir, duplicados posibles, reemplazar al eliminar, matrices donde
se usa y depurar. Cada criterio y su prueba están en `ENTREGA_M1.2.7.md`, §2.

| Revisión | Commit | Qué encontró | Estado |
|---|---|---|---|
| Primera, de una sesión que no construyó | `54d2126` | Ninguna falla grave: tres medias, cinco bajas y tres huecos de prueba | Corregidos (D-167) |
| Final, de la misma sesión | `0efee36` y los dos commits que le siguen | Ninguna falla grave: una media, cuatro bajas y diez avisos sin prueba | Corregidos (D-169 y D-170) |
| De Antonio con ChatGPT | `9e251df` | Dos defectos menores y una inconsistencia en la entrega | Corregidos (D-171) |
| Confirmación de esas correcciones | `ae2490f` y `2d63194` | Ninguna falla abierta. Un caso por decidir, «THWN / 2» | Antonio lo dejó para la siguiente etapa |

## 4. Pendientes

**De Antonio: los diez pasos en Windows,** con una copia de una obra y el programa de la corrida (archivo
`neodapus-windows`). El detalle y lo que debe pasar están en `ENTREGA_M1.2.7.md`, §7:

| Paso | Qué hacer | Hecho |
|---|---|---|
| 1 | Duplicados posibles: mover el parecido, cerrar la pestaña y volver a abrirla | No |
| 2 | Homologar dos materiales repetidos | No |
| 3 | Intentar unir dos con distinta unidad | No |
| 4 | Unir uno con pesos y dólares en otro que solo tiene pesos | No |
| 5 | Filtro «Homologados», y abrir uno | No |
| 6 | Intentar homologar en otro al que se conservó | No |
| 7 | Guardar, cerrar, abrir y revertir la homologación | No |
| 8 | Pegar desde Excel un renglón con la clave de un sustituido | No |
| 9 | Depurar: marcar todos y cancelar, desactivar uno, eliminar otro y Ctrl+Z | No |
| 10 | Medir la búsqueda en su computadora | No |

**Para la siguiente etapa: «THWN / 2», con espacios.** Hoy se lee como THWN y descarta a THWN-2, así que un posible
duplicado puede no proponerse. No cambia ningún dato. La alternativa es tratarla como «THWN 2», que se resalta y no
descarta. No se ha construido.

**De etapas anteriores siguen pendientes,** de Antonio y en Windows: los once pasos de M1.2.6 (`CIERRE_M1.2.6.md`, §4), los
diez de M1.2.5 (`CIERRE_M1.2.5.md`, §4) y la prueba de M1.2.4 con Excel abierto (`CIERRE_M1.2.4.md`, §4).

## 5. Decisiones que quedaron tomadas

Son de Antonio, del 26 y 27/12/2026, y están completas en `PLAN_M1.2.7.md`, §1, y en la bitácora, D-160 a D-172. Las
principales:

- **Solo el aislamiento del cable y la pared del tubo descartan** una descripción parecida; toda otra diferencia se resalta.
- **El parecido abre en 80 %,** se ajusta de 70 a 100 y no se guarda.
- **Lo que se deja de usar de un precio se acepta recurso por recurso.**
- **No hay cadenas:** primero se revierte.
- **Depurar empieza siempre sin nada marcado.**
- **Los límites de tiempo son 10, 0.3 y 0.5 segundos,** y solo Antonio los cambia (D-164).
- **Una obra que otro programa cambió no se abre** si sus homologaciones ya no coinciden con sus recursos (D-170).

## 6. Limitaciones vigentes

1. **No edites con M1.2.6 una obra que ya homologaste con M1.2.7.** Podría dejar de abrirse en M1.2.7. No se pierde nada, y
   la entrega dice cómo arreglarlo.
2. **Repetidos escritos de otra forma,** como «cal.» y «calibre», pueden quedar abajo de 80 % de parecido.
3. **«m2» y «m²» son unidades distintas,** así que esos dos no se homologan.
4. **«THWN/2/0» y «THWN, 2» se leen como THWN.** En la primera, 2/0 es un calibre completo; en la segunda, la coma separa
   dos datos.
5. **Los usos son inventados hasta M1.3.** Con las matrices se conectan los de verdad.

La lista completa está en `ENTREGA_M1.2.7.md`, §6.

## 7. Mejoras diferidas

| Qué | Etapa |
|---|---|
| «THWN / 2», con espacios (§4) | La siguiente |
| Documentos y campos adicionales del catálogo | M1.2.8 |
| Usos reales, e insertar un componente en varias matrices | M1.3 |

Sigue M1.2.8, que no se ha iniciado.
