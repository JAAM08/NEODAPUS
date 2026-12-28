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
| `m11-sin-moneda.neodapus` | 4 | `fdfe001` (M1.1, código de cierre) |
| `esquema-5.neodapus` | 5 | `5080561` (M1.2.3, antes de las correcciones de la auditoría) |
| `biblioteca-1.neodapuslib` | biblioteca 1 | `5080561` (M1.2.3, antes de las correcciones de la auditoría) |
| `esquema-6.neodapus` | 6 | `c1e5617` (M1.2.3, código probado en Windows) |
| `esquema-7.neodapus` | 7 | `1853eac` (cierre de M1.2.3), al guardar `esquema-6` |
| `biblioteca-2.neodapuslib` | biblioteca 2 | `c1e5617` (M1.2.3, código probado en Windows) |
| `esquema-8.neodapus` | 8 | `153e09b` (cierre de M1.2.7) |
| `biblioteca-3.neodapuslib` | biblioteca 3 | `153e09b` (cierre de M1.2.7) |

`m11-sin-moneda` no tiene los recursos sintéticos: es la obra de demostración con la
moneda vacía y una versión congelada con precios. Lo usan `tests_currency.rs`, el
recorrido de la interfaz y la prueba de uso.

Cada `.txt` es lo que esa misma versión leyó de su archivo: el costo directo y,
por recurso, id, naturaleza, clave, descripción, unidad, familia, costo y fecha,
separados por tabuladores. Los usa `tests_migration.rs`.

`esquema-5` y `biblioteca-1` tienen todas las tablas del catálogo con datos: las ocho
naturalezas, historial con cambios de precio, cotizaciones, homologaciones, adjuntos,
campos personalizados y un recurso inactivo. Los usa `tests_catalog2.rs`, que compara
cada tabla antes y después de actualizar el archivo.

`esquema-6` y `biblioteca-2` tienen además seis matrices `P-*` con los precios de la
decisión D-097: dos importes que solo difieren en el doceavo decimal, el mismo importe en
otra fecha, el mismo importe escrito de tres formas, un solo precio y ninguno. Llevan
dentro la protección anterior, la que comparaba como `REAL`. Los usa
`tests_history_delete.rs`.

`esquema-7` tiene lo mismo que `esquema-6`, guardado por la versión siguiente. Lo usa
`tests_columns.rs`: la migración 8 solo agrega la tabla de las columnas de los catálogos.

`esquema-8` y `biblioteca-3` tienen todas las tablas del catálogo con datos, columnas
acomodadas (la obra) y tres documentos, uno por cada tipo de dueño. M1.2.7 no tenía
pantallas para agregarlos: los escribió su propio almacén, y las huellas SHA-256 se
calcularon aparte, con Python. Los usa `tests_format9.rs`.
