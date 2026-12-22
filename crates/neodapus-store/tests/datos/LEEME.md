# Obras de prueba de esquemas anteriores

Archivos escritos **por el propio programa** en cada versión publicada, no
armados a mano. Son la obra de demostración (datos ficticios) más nueve recursos
sintéticos: claves repetidas dentro de una naturaleza y entre naturalezas,
acentos, espacios, familias escritas de varias formas, un costo de 12 decimales,
costos sin fecha, un recurso sin clave y moneda secundaria.

| Archivo | Esquema | Escrito con el código de |
|---|---|---|
| `esquema-1.neodapus` | 1 | `7617f52` (M1.0) |
| `esquema-2.neodapus` | 2 | `50b0074` (M1.1) |
| `esquema-3.neodapus` | 3 | `fb0dcbb` (M1.1) |
| `esquema-4.neodapus` | 4 | `e7ff9b7` (M1.1, versión de cierre) |

Cada `.txt` es lo que esa misma versión leyó de su archivo: el costo directo y,
por recurso, id, naturaleza, clave, descripción, unidad, familia, costo y fecha,
separados por tabuladores. Los usa `tests_migration.rs`.
