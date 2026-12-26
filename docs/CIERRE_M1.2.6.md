# Cierre de M1.2.6

> **APROBADA Y CERRADA por Antonio el 26/12/2026, 17:30 hora de México** (23:30 UTC): «Ciérrala con pendientes»
> (bitácora D-159). Un momento antes autorizó pasarla a `main`: «Autorizo».
>
> **Cerró sin la prueba a mano en Windows.** Los once pasos quedan pendientes de Antonio, y ninguno está anotado como
> hecho. Lo que salga de ellos se corrige (§4).

## 1. Código aprobado

| Qué | Valor |
|---|---|
| Commit aprobado | `a129b06` (`a129b06ecb82e1d03dc3b639d6c58ebc9da40b70`). Es también el último con código |
| Cómo llegó a `main` | Avance directo desde `f380b4d`, sin commit de mezcla: en `main` quedó el mismo SHA que se probó |
| Corrida en la rama | [51993277938](https://github.com/JAAM08/NEODAPUS/actions/runs/51993277938), 5 de 5 trabajos correctos |
| Corrida en `main` | [52025283177](https://github.com/JAAM08/NEODAPUS/actions/runs/52025283177), 5 de 5 trabajos correctos |
| Formato del archivo | Obra 8, biblioteca 3. No cambió en esta etapa |
| Versión que se anota en los archivos | `0.1.0-m1.2.6` |
| Diseño | `DISEÑO_M1.2.md`, revisión 2.22, §4.2, §6.4 y §6.9 |

El commit que agrega este cierre es posterior y es solo de documentos: `git diff --stat a129b06..HEAD`. La rama
`revision/m1.2.6` se conserva.

## 2. Pruebas sobre `a129b06`

| Trabajo | Resultado | Duración |
|---|---|---|
| Formato, Clippy y pruebas (Linux) | Sin avisos; 773 pasan, 0 fallan | 9 min 52 s |
| Pruebas (Windows) | 773 pasan, 0 fallan | 14 min 48 s |
| Recorrido de la interfaz (Linux) | 87 de 87, y prueba de uso 545 de 545 | 9 min 27 s |
| Ejecutable (Windows) | Correcto | 3 min 12 s |
| Prueba del `.exe` en Windows | 87 de 87, y prueba de uso 545 de 545 | 8 min 9 s |

Las duraciones son de la corrida en la rama. La suite tiene además 3 pruebas que no corren en cada subida. En el equipo
de desarrollo pasó también el presupuesto real de aceptación, que cuadra al centavo; no corre en GitHub porque sus datos
son privados. **Ninguna de estas pruebas sustituye abrir y usar el programa en Windows.**

## 3. Alcance y hallazgos

Los ocho pasos del plan están completos: bibliotecas, F5 en los catálogos, copiar entre archivos, comparar y actualizar
desde la biblioteca, y enviar a ella. Cada criterio y su prueba están en `ENTREGA_M1.2.6.md`, §2.

Una sesión que no escribió el programa lo revisó en cuatro vueltas:

| Vuelta | Commit | Qué encontró | Estado |
|---|---|---|---|
| Primera | `aa0c9ed` | Nueve puntos y un caso por decidir | Corregidos; el caso lo decidió Antonio (D-154) |
| Segunda | `9c9dfc6` | Siete puntos | Corregidos (D-157) |
| Tercera | `7cfebbf` | Dos puntos: «Marcar todo» y la ventana de copiar | Corregidos (D-158) |
| Cuarta | `a129b06` | Ninguno en el programa. Falta una prueba menor (§7) | Aprobada, sin fallas abiertas |

## 4. Pendiente de Antonio

**Los once pasos en Windows,** con copias de dos obras y el programa de la corrida (archivo `neodapus-windows`). El
detalle y lo que debe pasar están en `ENTREGA_M1.2.6.md`, §7:

| Paso | Qué hacer | Hecho |
|---|---|---|
| 1 | Crear una biblioteca en la carpeta donde se va a tener | No |
| 2 | Enviarle cinco materiales de la primera obra | No |
| 3 | Buscarlos con F5 desde la segunda obra | No |
| 4 | Copiarlos, y Ctrl+Z y Ctrl+Y | No |
| 5 | Buscar otra vez uno que ya se copió | No |
| 6 | Cambiar un precio en la biblioteca y actualizar la obra | No |
| 7 | Cambiar una unidad y su precio, y actualizar con «Marcar todo» | No |
| 8 | Actualizar uno con pesos y dólares desde otro que solo tiene pesos | No |
| 9 | Botón «Catálogo» en la caja de alta, y cancelar | No |
| 10 | Registrar una copia del archivo de la biblioteca | No |
| 11 | Esc con la comparación abierta | No |

**De etapas anteriores siguen pendientes** los diez pasos de M1.2.5 en Windows (`CIERRE_M1.2.5.md`, §4) y la prueba de
M1.2.4 con Excel abierto en Windows (`CIERRE_M1.2.4.md`, §4).

## 5. Decisiones que quedaron tomadas

Todas son de Antonio, del 26/12/2026, y están completas en `PLAN_M1.2.6.md`, §1.

- **Las once del plan** (D-150).
- **Una parte del costo que el otro archivo no trae** se pregunta cada vez: se conserva o queda en cero (D-151).
- **Con otra unidad, el precio de un recurso que ya existe no se actualiza** y no se puede forzar (D-154). Es regla
  propia de NEODAPUS.
- **El filtro por costo no convierte monedas** y lo aclara en el buscador (D-156).

## 6. Limitaciones vigentes

1. **OneDrive o carpetas de red: no probado.** Si el servicio crea dos copias de la biblioteca, el programa no las junta.
2. **Lo enviado a la biblioteca no se deshace con Ctrl+Z desde la obra.** Se corrige editando la biblioteca.
3. **«m2», «m²» y «m 2» cuentan como unidades distintas,** así que el precio no pasa entre ellas.
4. **Dos recursos distintos con la misma clave** se enseñan juntos; decidir si son el mismo es del usuario.
5. **Las matrices y los compuestos se copian sin su composición,** que llega en M1.3. La vista previa lo dice.

## 7. Mejoras diferidas

| Qué | Etapa |
|---|---|
| Duplicados, homologar y depurar | M1.2.7 |
| Copiar adjuntos y campos adicionales | M1.2.8 |
| Actualizar precios por porcentaje o desde un archivo de Excel | M1.9 |
| Insertar desde la biblioteca en la hoja y en matrices | M1.3 |
| Una prueba que note si «Marcar todo» dejara sin marcar una unidad que sí puede pasar. No daña datos | Al volver a tocar esa parte |

Sigue M1.2.7, que no se ha iniciado.
