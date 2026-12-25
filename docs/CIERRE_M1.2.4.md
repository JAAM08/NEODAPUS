# Cierre de M1.2.4

> **APROBADA Y CERRADA por Antonio el 25/12/2026, 03:34 UTC** (24/12, 21:34 en México): «Sí, ciérrala y sigue»
> (bitácora D-136). Las horas están en UTC.
>
> **Cerró sin la prueba con Excel abierto en Windows.** Es lo único que no se pudo comprobar de forma
> automática. Queda pendiente de Antonio, y lo que salga de ella se corrige (§4).

## 1. Código aprobado

| Qué | Valor |
|---|---|
| Commit aprobado | `30bddce` (`30bddce4dbd2507490de2370216c6d7064d12fbb`), en `main` |
| Último commit con código | `c9d9ecb`. Entre los dos solo cambian archivos de `docs/` |
| Corrida | [51699124152](https://github.com/JAAM08/NEODAPUS/actions/runs/51699124152), 5 de 5 trabajos correctos |
| Formato del archivo | Obra 8, biblioteca 3 |
| Diseño | `DISEÑO_M1.2.md`, revisión 2.14, §10 |

El commit que agrega este cierre es posterior y es solo de documentos: `git diff --stat 30bddce..HEAD`.

## 2. Pruebas sobre `30bddce`

| Trabajo | Resultado | Duración |
|---|---|---|
| Formato, Clippy y pruebas (Linux) | Sin avisos; 562 pasan, 0 fallan | 7 min 30 s |
| Pruebas (Windows) | 562 pasan, 0 fallan | 9 min 40 s |
| Recorrido de la interfaz (Linux) | 87 de 87, y prueba de uso 374 de 374 | 7 min 11 s |
| Ejecutable (Windows) | Correcto | 2 min 11 s |
| Prueba del `.exe` en Windows | 87 de 87, y prueba de uso 374 de 374 | 6 min 3 s |

La suite tiene además 3 pruebas que no corren en cada subida. En el equipo de desarrollo, sobre el mismo código,
pasaron también las tablas largas al azar (`auditorias/CORRECCIONES_M1.2.4.md`, §2) y el presupuesto real de
aceptación, que cuadra al centavo. Ese presupuesto no corre en GitHub porque sus datos son privados.

## 3. Alcance y auditoría

El alcance del diseño, §10, está completo: familias y subfamilias, vista Todos, columnas, filtros y grupos,
buscador de recursos en la obra, y copiar y pegar con Excel. Cada criterio y su prueba están en
`ENTREGA_M1.2.4.md`, §2.

| Origen | Hallazgos | Estado |
|---|---|---|
| Auditoría, P-01 a P-23 | 22: 4 críticos, 5 altos, 8 medios y 5 bajos | Corregidos. P-23 era una prueba que faltaba, y se agregó |
| Verificaciones de esas correcciones, R-01 a R-16 | 16, de ellos 7 críticos. R-16 no llegó a `main` | Corregidos |
| Encontrados al corregir, C-01 a C-06 | 6 | Corregidos |
| Detalles de pantalla, V-01 a V-06 | 6 | Corregidos |

La auditoría la hizo una sesión que no escribió el programa. Verificó cada corrección, aprobó el código
`c9d9ecb` y recomendó pasar al dictamen. El inventario, con la causa y la prueba de cada uno, está en
`auditorias/CORRECCIONES_M1.2.4.md`.

## 4. Pendiente de Antonio: la prueba con Excel

En Windows, con Excel abierto y sobre **una copia** de una obra:

1. Copiar con encabezados un catálogo, cambiar precios en Excel y pegar de regreso.
2. Lo mismo, dejando un renglón vacío en medio.
3. Pegar una hoja propia de precios y revisar la vista previa.

Las pruebas automáticas usan un bloque con el formato de Excel, no Excel. Tampoco se comprobó con Excel en otro
idioma o con otro separador decimal, ni con una obra real grande que tenga precios en dos monedas.

## 5. Riesgos conocidos

Los cuatro primeros se evitan pegando con la clave y con encabezados que digan la moneda, como hace
«Copiar con encabezados».

1. **Dólares sueltos en Costo nacional entran como pesos.** Pasa si se elige esa celda y se pegan solo números, sin
   nada que diga la moneda. Es la regla del manual (pág. 60).
2. **Un renglón con nombre y sin costo, que trae algo más, guarda el lugar de un recurso** si se pega sin la clave.
3. **Claves nuevas de puras letras, pegadas desde una celda de texto,** se toman por el dato de esa celda.
4. **Un total sin nombre debajo de una sola columna de importes** se toma por el costo del recurso que sigue.
5. **12/01/2026 se lee 12 de enero.** Una hoja con fechas de Estados Unidos entraría cambiada. La vista previa
   escribe el mes en letra.
6. **Una versión anterior de NEODAPUS no abre una obra guardada con esta.** Abrir no cambia el archivo; pasa al
   esquema 8 la primera vez que se guarda.

## 6. Mejoras diferidas

Las tres primeras son límites conocidos del pegado; las demás son funciones de otra etapa. La lista completa está en
`ROADMAP_M1.md`, «Lo que se dejó para otra etapa».

| Qué | Etapa |
|---|---|
| Pegado: «Cambio de perfil euro» en una descripción rechaza el renglón de más | Sin etapa |
| Pegado: «45 USD = 780 MXN» junto a un importe se toma como tipo de cambio si el encabezado dice pesos | Sin etapa |
| Pegado: avisar la moneda cuando, sin encabezado, se toma el costo nacional | Sin etapa |
| Proveedores (H-16), nota y parámetros del historial (A-02), F-09 y «precio reciente» | M1.2.5 |
| F5 abre el buscador en los catálogos, con la biblioteca y otras obras | M1.2.6 |
| Importar un archivo de Excel (págs. 127 y 128). El pegado no la sustituye | M1.9 |
| Cargar el formato de columnas de otra obra (S-04) y grupos de condiciones (S-05) | Revisión de la interfaz |

## 7. Decisiones que quedan abiertas

Ninguna detiene el cierre. Decide Antonio.

| Id | Qué falta decidir | Propuesta |
|---|---|---|
| F-13 | La versión que se anota en los archivos. Sigue en `0.1.0-m1.1`; este cierre no la cambia | Va en el plan de M1.2.5 |
| S-02 | Etapa de «Factor de demanda» y «Salario tabulado» | M1.4 |
| S-03 | Etapa de las variables del costo horario en la lista de equipo | M1.5 |
| S-06 | Si se hace el vínculo vivo con una celda de Excel | M1.9 o fuera de alcance |

Sigue M1.2.5, que empieza por su plan.
