# Cierre de M1.2.5

> **APROBADA Y CERRADA por Antonio el 25/12/2026, 19:24 hora de México** (26/12, 01:24 UTC): «Ciérrala y sigue»
> (bitácora D-149). Un momento antes autorizó llevarla a `main`: «Autorizo merge de 1.2.5».
>
> **Cerró sin la prueba a mano en Windows.** Los diez pasos quedan pendientes de Antonio, y ninguno está hecho. Lo que
> salga de ellos se corrige (§4).

## 1. Código aprobado

| Qué | Valor |
|---|---|
| Commit aprobado | `1dc018e` (`1dc018ea7c2442b0f794f2ca4ae528c82f735b09`). Es también el último con código |
| Cómo llegó a `main` | Avance directo desde `39ef395`, sin commit de mezcla: en `main` quedó el mismo SHA que se probó |
| Corrida en la rama | [51875206932](https://github.com/JAAM08/NEODAPUS/actions/runs/51875206932), 5 de 5 trabajos correctos |
| Corrida en `main` | [51877217119](https://github.com/JAAM08/NEODAPUS/actions/runs/51877217119), 5 de 5 trabajos correctos |
| Formato del archivo | Obra 8, biblioteca 3. No cambió en esta etapa |
| Versión que se anota en los archivos | `0.1.0-m1.2.5` |
| Diseño | `DISEÑO_M1.2.md`, revisión 2.19, §10 |

El commit que agrega este cierre es posterior y es solo de documentos, igual que `b76fa74`, el plan
de M1.2.6 en revisión, que quedó entre los dos: `git diff --stat 1dc018e..HEAD`. La rama
`revision/m1.2.5-auditoria` se conserva.

## 2. Pruebas sobre `1dc018e`

| Trabajo | Resultado | Duración |
|---|---|---|
| Formato, Clippy y pruebas (Linux) | Sin avisos; 666 pasan, 0 fallan | 8 min 36 s |
| Pruebas (Windows) | 666 pasan, 0 fallan | 7 min 57 s |
| Recorrido de la interfaz (Linux) | 87 de 87, y prueba de uso 450 de 450 | 4 min 54 s |
| Ejecutable (Windows) | Correcto | 2 min 34 s |
| Prueba del `.exe` en Windows | 87 de 87, y prueba de uso 450 de 450 | 7 min 2 s |

Las duraciones son de la corrida en la rama. La suite tiene además 3 pruebas que no corren en cada subida. En el equipo
de desarrollo pasó también el presupuesto real de aceptación, que cuadra al centavo; no corre en GitHub porque sus datos
son privados. **Ninguna de estas pruebas sustituye abrir y usar el programa en Windows.**

## 3. Alcance y hallazgos

El alcance del diseño, §10, está completo: proveedores, cotizaciones con IVA y equivalencias, comparativo, aplicar
precios con vista previa, historial con notas y parámetros, y listas por proveedor y por antigüedad del precio. Cada
criterio y su prueba están en `ENTREGA_M1.2.5.md`, §2.

| Origen | Hallazgos | Estado |
|---|---|---|
| Revisión aparte de la construcción | Q-01 a Q-20 y Q-22 | Atendidos antes de la auditoría; Q-07 y Q-08 los decidió Antonio |
| Auditoría final, defectos | Q-21, Q-24 a Q-28 y Q-30 a Q-32 | Corregidos. Al quitar cada corrección, su prueba falla |
| Decisión de Antonio | Q-29, cotizaciones de proveedores inactivos | Construida: RN-40c |
| Pruebas que no servían | Q-33 (la de Q-32) y Q-34 (Q-31 no tenía) | Reforzada una y agregada la otra |
| Huecos en la primera versión de Q-29 | Q-35 y Q-36 | Corregidos, con su prueba |
| Decisión de Antonio | Q-23, M1.2.4 avisa de columnas dañadas | Se queda como está. No toca datos |

La causa, la corrección y la prueba de cada uno están en `AUDITORIA_M1.2.5.md`. La revisión la hizo una sesión que no
escribió el programa y dio su visto bueno técnico a `1dc018e`.

## 4. Pendiente de Antonio

**Los diez pasos en Windows,** con la obra de demostración y el programa de la corrida (archivo `neodapus-windows`):

| Paso | Qué hacer | Hecho |
|---|---|---|
| 1 | Agregar el Proveedor A y el Proveedor B; un nombre repetido no se acepta | No |
| 2 | Cotizar MAT-007 con el Proveedor A por caja de 100 m, con IVA | No |
| 3 | Cotizarlo con el Proveedor B y ver el comparativo | No |
| 4 | Elegir los más bajos y aplicar | No |
| 5 | Ctrl+Z y Ctrl+Y | No |
| 6 | Capturar otra del mismo proveedor y día, diez veces más baja: avisos completos | No |
| 7 | Intentar cambiar o eliminar lo aplicado, y anularlo | No |
| 8 | Cambiar la nota de un registro del historial | No |
| 9 | Precio reciente, con 10 días | No |
| 10 | Guardar, cerrar y volver a abrir | No |

**La prueba de M1.2.4 con Excel abierto en Windows,** sobre una copia de una obra (`CIERRE_M1.2.4.md`, §4), sigue
pendiente.

## 5. Decisiones que quedaron tomadas

- **Proveedores inactivos (Q-29), 25/12/2026 hora de México:** sus cotizaciones se ven completas, no cuentan solas y se
  incluyen a mano, con una advertencia que nombra al proveedor y una confirmación. El historial no cambia (D-148).
- **Tipo de cambio, 25/12/2026 hora de México:** se captura a mano, como en OPUS, de forma definitiva. Sin Banxico ni
  otro servicio, sin tokens y sin internet. `PROPUESTA_TIPO_DE_CAMBIO.md` está descartada (D-148).
- **Columnas y M1.2.4 (Q-23):** se queda como está (D-149).

## 6. Limitaciones vigentes

1. **Un centavo por el tipo de cambio.** El factor se escribe al revés, con 12 decimales. Con 19.8510 pesos por dólar,
   5.00 USD se ven como $99.25, y la cuenta exacta es $99.255.
2. **Unidad cambiada con otro programa.** Si además alguien editó la nota de ese precio, ya no se descubre.
3. **Exento de IVA** no existe como dato: se captura como «No incluyen IVA», con el mismo importe.
4. **Equivalencias que no son exactas,** como 1/3, se escriben con 12 decimales.
5. **Precios de menos de una diezmilésima de peso** por unidad se ven iguales y empatan.
6. **Las cotizaciones en dólares** usan el tipo de cambio de la obra, no uno por precio.
7. **Incluir a un proveedor inactivo** vale solo en ese comparativo: no se guarda con la obra.
8. **M1.2.4 no conoce la columna Proveedor:** avisa que el acomodo está dañado y usa el inicial. No toca datos (Q-23).

## 7. Mejoras diferidas

| Qué | Etapa |
|---|---|
| Biblioteca y F5 en los catálogos | M1.2.6 |
| Agregar y abrir documentos adjuntos | M1.2.8 |
| «Factor de demanda» y «Salario tabulado» (S-02) | M1.4 |
| Variables del costo horario en la lista de equipo (S-03) | M1.5 |
| Actualizar precios por porcentaje o desde un archivo de Excel | M1.9 |
| Pegar desde Excel los renglones de una cotización | Sin etapa |

Sigue M1.2.6. Su plan está en revisión de Antonio (`PLAN_M1.2.6.md`) y no se construye hasta que lo apruebe.
