# M1.2.7: primera medición de «Duplicados posibles»

Son los tiempos que pide la precisión 5 de `PLAN_M1.2.7.md`. Con ellos Antonio decidió los límites, que están al final.

## Cómo se midió

- **Programa:** el de verdad, optimizado, con su ventana y los cinco criterios. Commit `284ac6c299b74e2d3d0d82d06aec0653e9825a33`, corrida [52162649165](https://github.com/JAAM08/NEODAPUS/actions/runs/52162649165) de GitHub Actions.
- **Datos:** dos catálogos de 50 000 recursos inventados, siempre los mismos, con 200 repetidos sembrados, 40 de cada criterio. En el difícil casi todas las descripciones comparten palabras: son cables que solo cambian en aislamiento, calibre, color, marca y largo.
- **Repeticiones:** cinco de cada caso. Se anotan las cinco y la peor.
- **Pausa:** el tiempo más largo entre dos cuadros de la ventana, mientras se mueve la lista de Materiales y se escribe en su buscador. Para comparar, también se midió usando esa lista sin buscar duplicados.
- **Cancelar:** desde que se presiona Esc hasta que la búsqueda se detiene de verdad. «Al principio» es en el primer cuadro después de empezar; para entonces la lectura ya había avanzado entre 9 y 25 %.
- **Tiempo total:** desde que se pide la búsqueda hasta que están listos los grupos. Dibujarlos cuenta en la pausa.

| | Linux | Windows |
|---|---|---|
| Procesador | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor |
| Núcleos | 4 | 4 |
| Memoria | 15.3 GB | 16.0 GB |
| Sistema | Ubuntu 26.04.1 LTS | Microsoft Windows Server 2025 Datacenter 10.0.26100 |
| Equipo de GitHub | ubuntu26 20261214.36.1 | win25-vs2026 20261213.340.1 |
| Dibujo de la ventana | sin tarjeta de video (Mesa) | sin tarjeta de video (Mesa) |

Antonio no ha medido en su computadora. Sería solo de referencia.

## Lo peor de todo

| Qué se mide | Linux | Windows |
|---|---|---|
| Tiempo total | 5 230 ms | 4 503 ms |
| Tiempo total al 80 %, como abre | 2 365 ms | 2 024 ms |
| Pausa más larga mientras busca | 150 ms | 168 ms |
| Pausa más larga usando la lista sin buscar | 138 ms | 162 ms |
| Cancelar con Esc | 100 ms | 201 ms |

En las 30 búsquedas completas de cada sistema salieron los 200 sembrados con su motivo. Después de las 90 cancelaciones no quedó ningún grupo, y el catálogo, el archivo y Ctrl+Z quedaron igual.

## Todos los tiempos, en milisegundos

### Linux, catálogo común

| Caso | Tiempo, cinco veces | Peor | Pausa más larga, cinco veces | Peor |
|---|---|---|---|---|
| Usar la lista sin buscar | — | — | 74 · 72 · 79 · 77 · 74 | 79 |
| Búsqueda completa, 70 % (266 grupos) | 890 · 824 · 854 · 829 · 821 | 890 | 81 · 72 · 78 · 78 · 77 | 81 |
| Cancelar al principio, 70 % | 26 · 26 · 24 · 24 · 27 | 27 | 24 · 23 · 23 · 23 · 24 | 24 |
| Cancelar a la mitad, 70 % | 75 · 63 · 75 · 79 · 76 | 79 | 23 · 23 · 24 · 23 · 22 | 24 |
| Cancelar casi al final, 70 % | 64 · 61 · 62 · 61 · 62 | 64 | 23 · 24 · 22 · 23 · 23 | 24 |
| Búsqueda completa, 80 % (239 grupos) | 748 · 683 · 692 · 704 · 698 | 748 | 82 · 74 · 79 · 77 · 75 | 82 |
| Cancelar al principio, 80 % | 30 · 33 · 25 · 26 · 28 | 33 | 24 · 22 · 23 · 23 · 23 | 24 |
| Cancelar a la mitad, 80 % | 87 · 80 · 60 · 78 · 77 | 87 | 23 · 23 · 22 · 23 · 23 | 23 |
| Cancelar casi al final, 80 % | 58 · 68 · 68 · 61 · 62 | 68 | 23 · 23 · 23 · 24 · 23 | 24 |
| Búsqueda completa, 100 % (200 grupos) | 671 · 628 · 625 · 618 · 615 | 671 | 75 · 79 · 77 · 76 · 80 | 80 |
| Cancelar al principio, 100 % | 27 · 31 · 27 · 25 · 29 | 31 | 23 · 22 · 23 · 23 · 23 | 23 |
| Cancelar a la mitad, 100 % | 73 · 81 · 62 · 64 · 79 | 81 | 23 · 23 · 23 · 23 · 23 | 23 |
| Cancelar casi al final, 100 % | 63 · 58 · 61 · 63 · 60 | 63 | 23 · 23 · 22 · 23 · 23 | 23 |

### Linux, catálogo difícil

| Caso | Tiempo, cinco veces | Peor | Pausa más larga, cinco veces | Peor |
|---|---|---|---|---|
| Usar la lista sin buscar | — | — | 138 · 122 · 131 · 113 · 113 | 138 |
| Búsqueda completa, 70 % (286 grupos) | 5 163 · 5 045 · 5 016 · 5 120 · 5 230 | 5 230 | 137 · 145 · 140 · 140 · 150 | 150 |
| Cancelar al principio, 70 % | 24 · 24 · 23 · 23 · 23 | 24 | 27 · 26 · 26 · 26 · 27 | 27 |
| Cancelar a la mitad, 70 % | 86 · 100 · 83 · 99 · 92 | 100 | 25 · 26 · 26 · 26 · 26 | 26 |
| Cancelar casi al final, 70 % | 83 · 81 · 81 · 77 · 81 | 83 | 26 · 26 · 26 · 26 · 26 | 26 |
| Búsqueda completa, 80 % (1 168 grupos) | 2 365 · 2 272 · 2 242 · 2 211 · 2 176 | 2 365 | 124 · 119 · 135 · 134 · 124 | 135 |
| Cancelar al principio, 80 % | 22 · 22 · 22 · 22 · 24 | 24 | 25 · 25 · 25 · 25 · 26 | 26 |
| Cancelar a la mitad, 80 % | 85 · 87 · 85 · 85 · 95 | 95 | 23 · 26 · 26 · 25 · 25 | 26 |
| Cancelar casi al final, 80 % | 80 · 82 · 78 · 74 · 77 | 82 | 25 · 25 · 24 · 25 · 25 | 25 |
| Búsqueda completa, 100 % (359 grupos) | 1 255 · 1 245 · 1 210 · 1 258 · 1 302 | 1 302 | 121 · 145 · 122 · 147 · 140 | 147 |
| Cancelar al principio, 100 % | 23 · 22 · 23 · 22 · 22 | 23 | 25 · 25 · 27 · 25 · 25 | 27 |
| Cancelar a la mitad, 100 % | 94 · 87 · 90 · 97 · 88 | 97 | 25 · 25 · 24 · 25 · 25 | 25 |
| Cancelar casi al final, 100 % | 77 · 81 · 74 · 79 · 79 | 81 | 25 · 25 · 25 · 25 · 25 | 25 |

### Windows, catálogo común

| Caso | Tiempo, cinco veces | Peor | Pausa más larga, cinco veces | Peor |
|---|---|---|---|---|
| Usar la lista sin buscar | — | — | 88 · 89 · 88 · 88 · 88 | 89 |
| Búsqueda completa, 70 % (266 grupos) | 855 · 871 · 871 · 871 · 851 | 871 | 95 · 99 · 94 · 109 · 99 | 109 |
| Cancelar al principio, 70 % | 49 · 60 · 49 · 52 · 48 | 60 | 36 · 37 · 38 · 35 · 33 | 38 |
| Cancelar a la mitad, 70 % | 93 · 86 · 95 · 88 · 88 | 95 | 33 · 36 · 38 · 34 · 38 | 38 |
| Cancelar casi al final, 70 % | 71 · 72 · 82 · 68 · 84 | 84 | 38 · 38 · 35 · 34 · 37 | 38 |
| Búsqueda completa, 80 % (239 grupos) | 733 · 715 · 752 · 720 · 725 | 752 | 98 · 100 · 98 · 97 · 97 | 100 |
| Cancelar al principio, 80 % | 51 · 58 · 62 · 56 · 58 | 62 | 34 · 42 · 36 · 35 · 40 | 42 |
| Cancelar a la mitad, 80 % | 78 · 91 · 104 · 90 · 85 | 104 | 38 · 35 · 39 · 43 · 36 | 43 |
| Cancelar casi al final, 80 % | 64 · 80 · 88 · 85 · 102 | 102 | 38 · 37 · 42 · 41 · 37 | 42 |
| Búsqueda completa, 100 % (200 grupos) | 778 · 855 · 802 · 808 · 859 | 859 | 100 · 133 · 126 · 119 · 153 | 153 |
| Cancelar al principio, 100 % | 56 · 62 · 60 · 55 · 56 | 62 | 44 · 41 · 38 · 38 · 41 | 44 |
| Cancelar a la mitad, 100 % | 93 · 95 · 118 · 123 · 105 | 123 | 39 · 37 · 39 · 38 · 40 | 40 |
| Cancelar casi al final, 100 % | 101 · 61 · 72 · 73 · 104 | 104 | 38 · 55 · 39 · 45 · 36 | 55 |

### Windows, catálogo difícil

| Caso | Tiempo, cinco veces | Peor | Pausa más larga, cinco veces | Peor |
|---|---|---|---|---|
| Usar la lista sin buscar | — | — | 156 · 162 · 156 · 149 · 147 | 162 |
| Búsqueda completa, 70 % (286 grupos) | 4 351 · 4 395 · 4 383 · 4 501 · 4 503 | 4 503 | 152 · 162 · 157 · 168 · 158 | 168 |
| Cancelar al principio, 70 % | 48 · 48 · 38 · 45 · 58 | 58 | 39 · 38 · 36 · 36 · 36 | 39 |
| Cancelar a la mitad, 70 % | 128 · 118 · 106 · 117 · 124 | 128 | 39 · 59 · 38 · 38 · 37 | 59 |
| Cancelar casi al final, 70 % | 119 · 124 · 114 · 104 · 115 | 124 | 41 · 38 · 38 · 39 · 38 | 41 |
| Búsqueda completa, 80 % (1 168 grupos) | 1 970 · 1 961 · 2 001 · 1 944 · 2 024 | 2 024 | 153 · 148 · 159 · 152 · 157 | 159 |
| Cancelar al principio, 80 % | 45 · 45 · 56 · 201 · 43 | 201 | 39 · 37 · 36 · 37 · 36 | 39 |
| Cancelar a la mitad, 80 % | 118 · 119 · 105 · 107 · 103 | 119 | 38 · 37 · 38 · 39 · 42 | 42 |
| Cancelar casi al final, 80 % | 93 · 101 · 104 · 120 · 111 | 120 | 38 · 38 · 38 · 38 · 38 | 38 |
| Búsqueda completa, 100 % (359 grupos) | 1 203 · 1 157 · 1 175 · 1 184 · 1 141 | 1 203 | 166 · 165 · 165 · 161 · 157 | 166 |
| Cancelar al principio, 100 % | 47 · 43 · 43 · 57 · 54 | 57 | 37 · 36 · 37 · 37 · 37 | 37 |
| Cancelar a la mitad, 100 % | 126 · 141 · 99 · 106 · 108 | 141 | 37 · 37 · 38 · 38 · 38 | 38 |
| Cancelar casi al final, 100 % | 96 · 111 · 115 · 97 · 90 | 115 | 38 · 37 · 38 · 38 · 38 | 38 |

## Límites

Los decidió Antonio el 27/12/2026 a las 14:09, hora de México (D-164), y solo él los cambia. Valen para la medición en la CI, en Linux y en Windows, con los dos catálogos y los tres parecidos. Dejan cerca del doble de lo peor medido, porque los equipos de GitHub no siempre son iguales.

| Qué se mide | Lo peor medido | Límite |
|---|---|---|
| Tiempo total | 5 230 ms | 10 000 ms |
| Pausa más larga mientras busca | 168 ms | 300 ms |
| Cancelar con Esc | 201 ms | 500 ms |

La pausa casi no la causa la búsqueda: la misma lista, sin buscar nada, ya hace pausas parecidas al escribir en su buscador con 50 000 recursos.

## Medición final

Es la del código final, commit `ae2490fcf87ec5fa5d27ea2132cf4b4fca87212a`, corrida [52209621698](https://github.com/JAAM08/NEODAPUS/actions/runs/52209621698), con los límites exigidos. Entre la primera medición y esta se cambió la forma de comparar, que da los mismos grupos y tarda la tercera parte (D-168).

| Qué se mide, lo peor de todos los casos | Límite | Linux | Windows |
|---|---|---|---|
| Búsqueda completa | 10 000 ms | 2 862 ms | 3 577 ms |
| Pausa más larga mientras busca | 300 ms | 108 ms | 197 ms |
| Cancelar con Esc | 500 ms | 185 ms | 196 ms |

GitHub no siempre da el mismo equipo. En esta corrida los dos fueron AMD EPYC 7763. En la de `9e251df` (52205548099) tocaron otros más rápidos: Intel Xeon 6973P-C en Linux y AMD EPYC 9V45 en Windows, con 2 120 y 1 748 ms. La diferencia es del equipo. En uno mismo, con nueve búsquedas al 70 % en el catálogo difícil, repetidas dos veces, la de en medio tardó 1 492 y 1 518 ms con `9e251df`, y 1 515 y 1 541 ms con `ae2490f`.

Lo peor de cada caso, en milisegundos. Los de Homologar no tienen límite:

| Catálogo | Caso | Linux, tiempo | Linux, pausa | Windows, tiempo | Windows, pausa |
|---|---|---|---|---|---|
| Común | Usar la lista sin buscar | — | 53 | — | 84 |
| Común | Abrir «Homologar recursos» y filtrar | — | 101 | — | 145 |
| Común | Abrir «Homologar recursos» con miles seleccionados | — | 308 | — | 360 |
| Común | Búsqueda completa, 70 % | 990 | 58 | 1 168 | 100 |
| Común | Cancelar al principio, 70 % | 46 | 26 | 79 | 42 |
| Común | Cancelar a la mitad, 70 % | 99 | 27 | 125 | 42 |
| Común | Cancelar casi al final, 70 % | 88 | 27 | 98 | 42 |
| Común | Búsqueda completa, 80 % | 1 027 | 60 | 1 098 | 95 |
| Común | Cancelar al principio, 80 % | 41 | 31 | 80 | 43 |
| Común | Cancelar a la mitad, 80 % | 119 | 28 | 125 | 41 |
| Común | Cancelar casi al final, 80 % | 91 | 30 | 98 | 41 |
| Común | Búsqueda completa, 100 % | 975 | 66 | 1 113 | 87 |
| Común | Cancelar al principio, 100 % | 50 | 27 | 90 | 41 |
| Común | Cancelar a la mitad, 100 % | 122 | 29 | 101 | 47 |
| Común | Cancelar casi al final, 100 % | 85 | 27 | 103 | 42 |
| Difícil | Usar la lista sin buscar | — | 82 | — | 116 |
| Difícil | Abrir «Homologar recursos» y filtrar | — | 100 | — | 126 |
| Difícil | Abrir «Homologar recursos» con miles seleccionados | — | 1 273 | — | 1 429 |
| Difícil | Búsqueda completa, 70 % | 2 862 | 108 | 3 577 | 197 |
| Difícil | Cancelar al principio, 70 % | 38 | 40 | 83 | 44 |
| Difícil | Cancelar a la mitad, 70 % | 166 | 39 | 166 | 50 |
| Difícil | Cancelar casi al final, 70 % | 127 | 37 | 196 | 57 |
| Difícil | Búsqueda completa, 80 % | 2 146 | 100 | 2 453 | 127 |
| Difícil | Cancelar al principio, 80 % | 33 | 31 | 68 | 49 |
| Difícil | Cancelar a la mitad, 80 % | 185 | 38 | 153 | 43 |
| Difícil | Cancelar casi al final, 80 % | 137 | 33 | 152 | 41 |
| Difícil | Búsqueda completa, 100 % | 1 505 | 104 | 1 570 | 137 |
| Difícil | Cancelar al principio, 100 % | 41 | 36 | 76 | 47 |
| Difícil | Cancelar a la mitad, 100 % | 165 | 36 | 147 | 41 |
| Difícil | Cancelar casi al final, 100 % | 117 | 41 | 119 | 42 |
