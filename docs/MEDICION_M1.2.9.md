# Medición de M1.2.9 · La búsqueda y los 200 ms

El criterio 8 de `DISEÑO_M1.2.md`, §15, pide menos de 200 ms para buscar en una biblioteca de 50 000 recursos. Antonio lo confirmó el
29/12/2026 para los tres tamaños de resultado, ordenados por cualquier columna, en Linux y en Windows (D‑195). **El límite no cambió.**

## Resultado

| | Antes, `43ce64d` | Después, `ac7fd85` | Límite |
|---|---|---|---|
| Lo peor en Linux | 718 ms | **82 ms** | 200 ms |
| Lo peor en Windows | 1 229 ms | **138 ms** | 200 ms |

Antes no cumplía. Los dos «peor» son el mismo caso: los 50 000 resultados ordenados por Descripción.

## Cómo se midió

- **Programa:** el de verdad, optimizado, con `--medir-busqueda`. En Windows, el mismo `.exe` que se entrega.
- **Qué se cuenta:** desde que se pide la búsqueda hasta que la ventana tiene los resultados ordenados, listos para dibujarse.
- **Datos:** dos bibliotecas inventadas de 50 000 recursos con semilla fija, una fácil y una revuelta. Tres textos que encuentran
  exactamente 3 570, 10 712 y 50 000; si la cuenta no sale, la medición falla.
- **Orden:** las nueve columnas de la ventana, una por una.
- **Veces:** 30 por caso, 1 620 tiempos por sistema. **Decide el peor de cada caso,** no el promedio.
- **Corridas:** antes, [52570500710](https://github.com/JAAM08/NEODAPUS/actions/runs/52570500710); después, [52577806398](https://github.com/JAAM08/NEODAPUS/actions/runs/52577806398).
- **Equipos de GitHub:** en la segunda corrida, AMD EPYC 7763 con 4 núcleos y 16 GB en los dos. En la primera, el de Windows fue
  Intel Xeon Platinum 8573C; por eso las dos columnas de Windows no son del mismo procesador.
- **Todos los tiempos** están en el registro de cada corrida desde `ac7fd85`.

## Qué se cambió

Para ordenar, el programa volvía a preparar los textos en cada comparación: quitar acentos y mayúsculas, y leer los números de una
clave. Con 50 000 renglones son cientos de miles de comparaciones. Ahora prepara cada dato una vez por renglón y luego solo compara.
**El orden es exactamente el mismo:** una prueba lo compara contra la forma anterior, por cada columna y por dos a la vez, hacia los
dos lados, con uno y con tres archivos (`searching_with_keys_gives_the_same_order_as_before`).

## Los peores tiempos, caso por caso

En milisegundos, antes → después.

### Datos revueltos, en Linux

| Ordenado por | 3 570 | 10 712 | 50 000 |
|---|---|---|---|
| Estado | 24 → 31 | 65 → 33 | 191 → 68 |
| Clave | 32 → 27 | 59 → 29 | 250 → 62 |
| Descripción | 55 → 26 | 145 → 32 | 718 → 82 |
| Unidad | 31 → 22 | 63 → 47 | 295 → 63 |
| Costo final | 26 → 22 | 42 → 37 | 150 → 62 |
| Fecha del precio | 23 → 24 | 29 → 27 | 86 → 54 |
| Familia | 31 → 24 | 76 → 30 | 324 → 68 |
| Naturaleza | 24 → 25 | 44 → 29 | 186 → 57 |
| Fuente | 24 → 24 | 50 → 27 | 185 → 57 |

### Datos revueltos, en Windows

| Ordenado por | 3 570 | 10 712 | 50 000 |
|---|---|---|---|
| Estado | 49 → 35 | 110 → 44 | 429 → 78 |
| Clave | 60 → 35 | 150 → 49 | 615 → 98 |
| Descripción | 106 → 44 | 238 → 63 | 1229 → 138 |
| Unidad | 65 → 33 | 125 → 48 | 647 → 109 |
| Costo final | 57 → 44 | 82 → 46 | 284 → 129 |
| Fecha del precio | 39 → 40 | 47 → 47 | 168 → 106 |
| Familia | 74 → 33 | 140 → 51 | 1048 → 132 |
| Naturaleza | 48 → 36 | 93 → 47 | 630 → 85 |
| Fuente | 49 → 41 | 112 → 52 | 527 → 87 |

### Datos fáciles, en Linux

| Ordenado por | 3 570 | 10 712 | 50 000 |
|---|---|---|---|
| Estado | 10 → 11 | 16 → 12 | 19 → 19 |
| Clave | 11 → 10 | 20 → 13 | 26 → 32 |
| Descripción | 37 → 20 | 103 → 20 | 538 → 54 |
| Unidad | 11 → 12 | 13 → 12 | 28 → 30 |
| Costo final | 10 → 11 | 10 → 12 | 17 → 24 |
| Fecha del precio | 14 → 11 | 16 → 12 | 24 → 22 |
| Familia | 15 → 11 | 16 → 12 | 31 → 22 |
| Naturaleza | 10 → 10 | 11 → 12 | 19 → 23 |
| Fuente | 10 → 10 | 12 → 11 | 20 → 19 |

### Datos fáciles, en Windows

| Ordenado por | 3 570 | 10 712 | 50 000 |
|---|---|---|---|
| Estado | 23 → 27 | 27 → 22 | 47 → 36 |
| Clave | 21 → 26 | 33 → 22 | 62 → 44 |
| Descripción | 72 → 31 | 187 → 42 | 948 → 98 |
| Unidad | 22 → 23 | 33 → 31 | 55 → 46 |
| Costo final | 23 → 27 | 27 → 32 | 36 → 42 |
| Fecha del precio | 21 → 23 | 24 → 30 | 41 → 39 |
| Familia | 33 → 27 | 27 → 47 | 43 → 48 |
| Naturaleza | 23 → 22 | 25 → 25 | 41 → 49 |
| Fuente | 21 → 28 | 34 → 22 | 40 → 39 |

## Leer la biblioteca la primera vez

Se anota aparte y no tiene límite. Con 50 000 recursos: 0.62 y 0.65 s en Linux; 0.97 y 1.32 s en Windows.

## Lo que no se midió

- Un equipo con menos núcleos o más lento que los de GitHub.
- Una biblioteca en una memoria, en OneDrive o en una carpeta de red.
- La corrida suelta de 257 ms del plan (sección 4) no se repitió y no se sabe por qué pasó.
