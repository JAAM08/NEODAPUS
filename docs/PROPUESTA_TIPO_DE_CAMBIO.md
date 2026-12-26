# NEODAPUS: tipo de cambio y FIX de Banxico, propuesta descartada

> ## DESCARTADA POR DECISIÓN DEL USUARIO (26/12/2026)
>
> Antonio decidió, de forma definitiva, **mantener la captura manual del tipo de cambio, como OPUS** (bitácora D-148).
> No se consulta Banxico ni otro servicio, y no hay tokens, credenciales, API ni dependencia de internet.
>
> **Nada de este documento está aprobado, pendiente ni programado**, y ninguna de sus once decisiones espera respuesta.
> Se conserva solo como antecedente, tal como se escribió el 25/12/2026 sobre `bfc5318`. Lo vigente está en
> `DISEÑO_M1.2.md`, §3.4.

El tipo de cambio puede guardar su valor original, su fecha, su fuente y cada cambio sin mover un solo precio de las obras actuales. La consulta a Banxico queda como un botón opcional, y todo sigue funcionando sin internet.

Para prepararla no se modificó código ni los documentos vigentes del repositorio.

- **Paso 1, trazabilidad.** Guarda el tipo de cambio tal como se capturó, con fecha, fuente, autor y registro de cambios. Agrega la vista previa completa. No usa internet.
- **Paso 2, botón «Consultar Banxico».** Trae el valor de una fecha, enseña sus fechas y su efecto, y solo se aplica si se acepta.

Tres hallazgos cambian el diseño:

1. **El inverso puede mover un centavo.** Con el FIX del 24 de diciembre (19.8510), un precio de 5.00 dólares da hoy $99.25. La cuenta exacta es 99.255, que redondea a $99.26.
2. **Un mismo día tiene tres valores.** El 24 de diciembre se determinó 19.8510, el DOF publicó 19.9072 y para pagos regía 19.9640.
3. **No encontré en el catálogo de Banxico una serie con la fecha del DOF.** Esa fecha se tiene que deducir, y el programa debe decirlo.

## Decisiones que se proponían (ya no esperan respuesta)

Eran once.

1. **Qué valor manda en la cuenta.** Se recomienda que mande el valor tal como se capturó o se publicó: 19.8510 pesos por dólar multiplica, y 0.05 dólares por peso divide, como hoy. *Consecuencia:* la conversión da lo mismo que multiplicar en Excel por los pesos por dólar. Cambia RN‑15 y sube la versión del cálculo a 2. Una obra actual sigue dividiendo entre su factor hasta que alguien capture otro valor.
2. **Alcance del tipo de cambio.** Se recomienda uno por obra y por moneda, con una copia congelada en cada precio aplicado. *Consecuencia:* los mismos dólares cuestan los mismos pesos en toda la obra. Un tipo de cambio pactado con un proveedor se anota en su cotización, pero no entra en la cuenta.
3. **Criterio de fecha.** Se recomienda ofrecer tres (determinación, DOF y para pagos), preguntar la primera vez y recordar la elección en la obra. Se sugiere «para pagos en la fecha del presupuesto». *Consecuencia:* el 24 de diciembre, 100,000 dólares valen de $1,985,100 a $1,996,400 según el criterio. Por eso se elige a la vista.
4. **Días inhábiles y fechas históricas.** Se recomienda usar el último valor anterior que exista, enseñar siempre de qué día es y no ofrecer nada para fechas futuras. *Consecuencia:* nunca se promedia ni se inventa un valor. Para una fecha futura queda la captura manual con su referencia.
5. **Obras existentes.** Se recomienda conservar su factor y anotar «fecha y fuente sin dato». *Consecuencia:* ningún precio cambia y no se inventa un origen. El valor publicado queda vacío hasta que se capture.
6. **Quién hizo el cambio.** Hoy el programa no tiene usuarios. Se recomienda un nombre opcional escrito en Preferencias, que se guarda con cada cambio. *Consecuencia:* viaja con la obra compartida, y es un dato declarado, no comprobado.
7. **Detalle que guarda el registro.** Se recomienda guardar los valores, fechas, fuente, autor y cuántos recursos cambiaron, no el antes y el después de cada recurso. *Consecuencia:* el archivo no crece. La tabla completa se ve y se copia antes de aceptar.
8. **Volver a aplicar una cotización con otro tipo de cambio.** Se recomienda no agregar otro precio al historial, porque los dólares y la fecha son los mismos, y explicar por qué el costo en pesos es otro. *Consecuencia:* se conservan RN‑16 y la regla de que un precio son sus costos y su fecha.
9. **Token de Banxico.** Se recomienda que cada persona genere el suyo y que se guarde en el almacén de credenciales del sistema, con la opción de no guardarlo. *Consecuencia:* se agregan dependencias nuevas para la conexión y para el almacén. Nunca queda en la obra, en el repositorio ni en las preferencias.
10. **Monedas que se consultan.** Se recomienda solo el par peso y dólar. *Consecuencia:* euros y otras monedas siguen siendo manuales, con fecha y fuente.
11. **En qué entrega va cada paso.** Se recomienda el paso 1 como entrega intercalada entre M1.2.5 y M1.2.6, sin renumerar las demás, y el paso 2 después de M1.2.9 y antes de M1.3. *Consecuencia:* la biblioteca y las matrices nacen con el dato completo, y la biblioteca espera una entrega. Nada empieza antes de que cierres M1.2.5.

## 1. Diseño funcional

Cada moneda distinta de la moneda de la obra tiene un tipo de cambio vigente. Ese tipo de cambio es un registro completo, no un número suelto. Cambiarlo agrega otro registro y nunca corrige el anterior.

Marcas: **\[D\]** documentado en una fuente, **\[R\]** inferido, **\[P\]** decisión propia de NEODAPUS. El manual de OPUS pide capturar «los dólares que equivalen por cada peso» \[D pág. 48\]. No encontré en él, ni en Novedades OPUS 27, fecha, fuente, registro de cambios o consulta a Banxico. Todo eso es \[P\].

### Por obra, por cotización o por operación

| Alcance | Ventaja | Consecuencia |
| --- | --- | --- |
| **Por obra** (recomendado) | Los mismos dólares cuestan los mismos pesos en todo el presupuesto | Al cambiarlo se mueven todos los costos en dólares, por eso lleva vista previa |
| Por cotización | Respeta un tipo de cambio pactado con el proveedor | Ensucia el comparativo |
| Por operación | Cada costo queda como se aplicó | Mezcla tipos de cambio en un mismo presupuesto, y actualizarlo obliga a reaplicar uno por uno |

**Ejemplo por cotización.** Dos proveedores ofrecen lo mismo en 100 dólares, uno el 21 y otro el 24 de diciembre. Con el FIX de cada día serían $1,994.52 y $1,985.10. El segundo parecería 0.47 % más barato sin serlo.

**Ejemplo por operación.** Dos materiales de 100 dólares, aplicados con 20.0927 y con 19.8510, quedarían en $2,009.27 y $1,985.10 dentro de la misma matriz.

La recomendación toma lo útil de cada opción: rige el de la obra, y cada precio aplicado guarda una copia del que se usó.

### Relación con cotizaciones, precios e historial

| Elemento | Qué guarda | Qué pasa si cambia el tipo de cambio |
| --- | --- | --- |
| Cotización | Dólares, fecha y proveedor | Nada. Su equivalente en pesos se calcula al verla |
| Precio vigente | Dólares y fecha del precio | Los dólares no cambian; el costo en pesos se recalcula |
| Historial de precios | Dólares, tipo de cambio de ese día, costo y, ahora, el registro del que salió | Nada. Está protegido |
| Registro de tipos de cambio | Cada cambio, con el anterior y el nuevo | Se agrega un renglón |
| Versión congelada | Precios unitarios | Nada. En M1.3 debe guardar también su tipo de cambio |

**Una cotización de 100 dólares, paso por paso:**

1. Con 19.9072 se aplica la cotización. El historial guarda $1,990.72.
2. La obra pasa a 19.8510. La vista previa enseña $1,985.10, que son $5.62 menos, y se acepta.
3. El costo vigente es $1,985.10. El historial conserva $1,990.72 y el registro de tipos de cambio explica la diferencia.
4. Si se aplica otra vez la misma cotización, el programa dice: «Ya tiene ese precio con esa fecha. Su costo pasó de $1,990.72 a $1,985.10 porque el tipo de cambio de la obra pasó de 19.9072 a 19.8510».

Hoy en el paso 4 solo dice que ya tenía ese precio y que no cambió.

### Política de fechas

Hay cuatro fechas, y cada una tiene su campo. Ninguna se copia a otra.

- **Determinación:** el día hábil bancario en que Banxico calcula el FIX. Lo da a conocer desde las 12:00 \[D\].
- **Publicación en el DOF:** el día hábil bancario siguiente \[D, Circular 3/2012, art. 171\].
- **Para pagos:** un pago usa el publicado el día hábil bancario anterior \[D, art. 172\].
- **Fecha del presupuesto:** la que elige el usuario. La Ley Monetaria (art. 8) y la Circular hablan de pagar obligaciones. No encontré en ellas una regla para presupuestos, así que esta fecha es \[P\]. En una licitación mandan sus bases.

Un mismo FIX, el 19.9072 del 23 de diciembre de 2026, tiene tres fechas:

```mermaid
flowchart TD
    A["Miércoles 23 dic: se determina<br/>Banxico lo da a conocer desde las 12:00"]
    B["Jueves 24 dic: se publica en el DOF<br/>El siguiente día hábil bancario"]
    C["Desde el viernes 25 dic: para pagos<br/>Hasta el día en que se publique otro, inclusive"]
    A --> B --> C
```

Lo mismo día por día, con la tabla de Banxico consultada el 25 de diciembre:

| Fecha pedida | Determinado | Último en el DOF | Para pagos |
| --- | --- | --- | --- |
| 23 dic | 19.9072 | 19.9640 | 19.9452 |
| 24 dic | 19.8510 | 19.9072 | 19.9640 |
| 25 dic, inhábil | 19.8510, del 24 | 19.9072, del 24 | 19.9072 |

Reglas propuestas \[P\]:

1. **Día inhábil:** se usa el último valor anterior y se dice cuál. Ejemplo: «Pediste el 25 de diciembre. No hay FIX de ese día; el último es del 24».
2. **Hoy, sin dato todavía:** el programa no puede saber si el día es inhábil o si aún no se publica. Lo dice y ofrece el anterior.
3. **Fecha futura:** no se consulta ni se proyecta.
4. **Fecha histórica:** se consulta el rango necesario. Si la serie no llega a esa fecha, se dice.
5. **Días hábiles:** se deducen de los días con dato, no de un calendario de lunes a viernes. El 25 de diciembre de 2026 es viernes y no hubo FIX.
6. **Fecha del DOF:** se deduce como el siguiente día con determinación y se marca «deducida». Si aún no existe ese día, queda «pendiente».
7. **Corrección posterior:** volver a consultar nunca cambia lo guardado. Si Banxico publica otro valor, se enseña la diferencia y decide el usuario.
8. **Fecha del precio:** la de una cotización no elige el tipo de cambio ni lo cambia.

### Consulta a Banxico (paso 2)

La API oficial es la del Sistema de Información Económica (SIE), versión 1.5.2-rc1 según su página.

| Tema | Qué dice Banxico |
| --- | --- |
| Determinación | Serie SF43718 |
| Para pagos | Serie SF60653, «Fecha de liquidación» |
| Publicación en el DOF | No aparece como serie en «Tipos de cambio diarios» |
| Consulta por fechas | `/series/{series}/datos/{inicio}/{fin}`, hasta 20 series por llamada |
| Límite de rangos | 200 en 5 minutos y 10,000 por día, por token |
| Límite del dato más reciente | 80 por minuto y 40,000 por día, por token |
| Si se excede | Código 400, con los segundos que faltan para el desbloqueo |
| Conexión | TLS 1.3 obligatorio |
| Uso de los datos | Se permite, citando la fuente y la dirección de Banxico |

El programa haría una sola llamada por consulta, con las dos series y unos días antes y después de la fecha. Con esos datos deduce las tres fechas y comprueba que las series coincidan. Si no coinciden, no ofrece el valor.

La página de Banxico publica también euro, yen y dólar canadiense, pero aclara que son informativos y sin carácter oficial. Por eso no se ofrecen.

### Token

El token tiene 64 caracteres. Se genera en la página de Banxico con una imagen de seguridad y se reutiliza.

- **De cada persona:** un token dentro del programa quedaría visible, porque el repositorio es público, y todos compartirían un solo límite.
- **Dónde se guarda:** en el Administrador de credenciales de Windows, o en Secret Service en Linux. También se puede usar solo en esa sesión. Si no hay almacén, únicamente en la sesión.
- **Dónde nunca:** obra, biblioteca, respaldo, preferencias, mensajes, registros o capturas. Las preferencias actuales se guardan aparte, en un archivo sin cifrar, y por eso no sirven.
- **Cómo se envía:** en el encabezado `Bmx-Token`, nunca en la dirección, para que no quede en historiales ni en errores.
- **En el repositorio:** las pruebas usan un servidor simulado y un token falso. Una revisión automática rechaza cualquier cadena de 64 caracteres que parezca token.
- **Si se filtra:** se borra desde Preferencias y se genera otro. La página no explica cómo revocar el anterior.

## 2. Modelo de datos y migraciones

Se agrega una tabla de solo agregar y columnas vacías a dos tablas que ya existen. Ninguna fila actual se reescribe. La obra pasa del esquema 8 al 9 y la biblioteca del 3 al 4. Los números suponen que ninguna otra entrega cambie el esquema antes.

### Qué se guarda de cada tipo de cambio

| Dato | Ejemplo con Banxico | Obra existente |
| --- | --- | --- |
| Valor que manda | 19.8510 | 0.05 |
| Cómo se lee | pesos por 1 dólar | dólares por 1 peso |
| Factor inverso | 0.050375295955 | 0.05 |
| Fuente | Banxico, SF43718 | sin dato |
| Criterio y fecha del presupuesto | determinación, 24/12/2026 | vacío |
| Determinación | 24/12/2026 | vacío |
| Publicación en el DOF | pendiente | vacío |
| Valor anterior | liga al registro previo | ninguno |
| Quién, cuándo y cómo | Antonio, 25/12/2026, consulta | migración |

### Propuesta de SQL

Es una propuesta, no código aplicado. La probé en una copia temporal de una obra de esquema 8 con un recurso en dólares. El historial y las monedas quedaron iguales, y la base rechazó cambiar o borrar un registro.

```sql
-- PROPUESTA: obra 8 -> 9, biblioteca 3 -> 4
CREATE TABLE rate_record (
  id            INTEGER PRIMARY KEY,
  role          TEXT NOT NULL
    CHECK (role IN ('nacional','extranjera')),
  previous_id   INTEGER
    REFERENCES rate_record (id) ON DELETE RESTRICT,
  currency_obra TEXT NOT NULL,
  currency_code TEXT,     -- NULL: se quitó la moneda
  value         TEXT,     -- como se capturó: '19.8510'
  value_base    TEXT CHECK (value_base IN
    ('obra_por_unidad','unidad_por_obra')),
  factor        TEXT,     -- inverso, 12 decimales
  source        TEXT NOT NULL CHECK (source IN
    ('sin_dato','manual','banxico')),
  reference     TEXT NOT NULL DEFAULT '',
  series        TEXT,
  criterion     TEXT CHECK (criterion IN
    ('determinacion','publicacion','pagos')),
  budget_date   TEXT,     -- fecha del presupuesto
  determined_on TEXT,
  published_on  TEXT,
  queried_at    TEXT,
  recorded_at   TEXT NOT NULL,
  origin        TEXT NOT NULL CHECK (origin IN
    ('migracion','captura','consulta',
     'importacion','quitada','deshacer')),
  changed_by    TEXT NOT NULL DEFAULT '',
  affected      INTEGER,  -- recursos que cambiaron
  note          TEXT NOT NULL DEFAULT '',
  CHECK ((value IS NULL) = (currency_code IS NULL)
    AND (value IS NULL) = (value_base IS NULL)
    AND (value IS NULL) = (factor IS NULL)),
  CHECK (value IS NOT NULL
    OR origin IN ('quitada','deshacer')),
  CHECK (source <> 'banxico' OR (
    series IS NOT NULL AND criterion IS NOT NULL
    AND budget_date IS NOT NULL
    AND determined_on IS NOT NULL
    AND queried_at IS NOT NULL))
);

ALTER TABLE currency ADD COLUMN rate_id INTEGER
  REFERENCES rate_record (id);

-- Copia congelada en el historial de precios.
-- NULL = registro anterior: se lee con su factor.
ALTER TABLE price_record ADD COLUMN rate_national TEXT;
ALTER TABLE price_record ADD COLUMN rate_national_base TEXT
  CHECK (rate_national_base IN
    ('obra_por_unidad','unidad_por_obra'));
ALTER TABLE price_record ADD COLUMN rate_national_id INTEGER
  REFERENCES rate_record (id);
-- y las tres equivalentes de la extranjera
```

### Paso de datos

1. Por cada moneda distinta de la moneda de la obra se crea un registro `migracion` con el factor actual, fuente `sin_dato` y fechas vacías.
2. `currency.factor` no cambia. Solo se agrega la liga a ese registro.
3. Las filas de `price_record` no se tocan. Sus columnas nuevas quedan vacías.
4. Se agregan los candados de no modificar y no borrar. Del registro solo se puede cambiar la nota, como en el historial de precios.
5. El candado `price_record_no_update` se vuelve a crear para que cubra también las columnas nuevas.

La tabla nueva entra en la revisión de estructura al abrir y en los candados contra sustitución que ya tiene el catálogo.

### Tipos propuestos

```rust
// PROPUESTA
pub enum RateBase {
    ProjectPerUnit, // 19.8510 pesos por 1 dólar
    UnitPerProject, // 0.05 dólares por 1 peso
}
pub struct Rate {
    pub value: Decimal,
    pub base: RateBase,
}
impl Rate {
    /// Única conversión del programa.
    pub fn to_project(&self, cost: Decimal)
        -> Option<Decimal>;
    /// Inverso a 12 decimales, solo informativo
    /// cuando manda ProjectPerUnit.
    pub fn factor(&self) -> Option<Decimal>;
}
```

Hoy convierten por separado `PriceSnapshot::convert` (`price.rs`) e `in_project` (`quotes.rs`). Las dos usarían `Rate::to_project`.

La conexión iría en un crate propio, `neodapus-banxico`, detrás de una interfaz de `neodapus-app`. Así el dominio, el cálculo y el archivo no dependen de la red.

## 3. Flujos de interfaz

Todo ocurre en Proyecto › Parámetros del proyecto › Configuración › Monedas, donde ya se captura el factor.

### A. Captura manual (paso 1)

```text
Dólar (USD)
1 USD = [ 19.9072 ] MXN
Factor: 0.050233081498 USD por 1 MXN
Fuente:     [ Manual        v ]
Referencia: [ DOF 24/12/2026  ]
Fecha del presupuesto: [ 24/12/2026 ]
[Capturar el factor]  [Ver cambios]
```

1. Se captura en pesos por dólar. El factor se ve debajo.
2. «Capturar el factor» deja la captura al estilo de OPUS. En ese caso manda el factor.
3. Se piden la referencia y la fecha. Se pueden dejar vacías, y entonces el registro dice «sin dato».
4. Aparece la vista previa del flujo C.

Con la obra en dólares y la moneda nacional en pesos, el valor se captura igual. Ahí el FIX ya es el factor y la cuenta divide.

### B. Consultar Banxico (paso 2)

1. Se pulsa «Consultar Banxico». Solo aparece si el par es peso y dólar.
2. Si no hay token, se explica cómo obtenerlo y se ofrece guardarlo o usarlo una vez.
3. Se eligen la fecha del presupuesto y el criterio.
4. El programa enseña el resultado, sin aplicar nada.

```text
Para pagos el 24/12/2026
1 USD = 19.9640 MXN
Determinado:       22/12/2026
Publicado (DOF):   23/12/2026 (deducida)
Fuente: Banco de México, SF60653
www.banxico.org.mx
[Ver efecto]  [Cancelar]
```

5. «Ver efecto» lleva al flujo C. Cancelar no deja rastro.

La consulta corre aparte, se puede cancelar y no detiene la ventana.

### C. Vista previa del efecto (paso 1)

Hoy se enseñan hasta tres recursos de muestra y el costo base. La propuesta enseña todos los afectados y también el costo final.

```text
De 19.9072 a 19.8510 (-0.28 %)
1 de 1 recurso con dólares cambia

MAT-0012  Interruptor  US$100.00
  Antes    $1,990.72
  Después  $1,985.10
  Cambio      -$5.62  (-0.28 %)

[ ] Revisé las diferencias
[Aplicar]  [Copiar tabla]  [Cancelar]
```

- La tabla se ordena por diferencia, por porcentaje o por clave. Se filtra y se copia a Excel.
- Separa tres grupos: cambia a la vista, cambia solo en decimales que no se ven y queda con error de fórmula.
- No suma las diferencias de los recursos, porque sin cantidades ese total no significa nada. Con las matrices de M1.3 agregará precios unitarios y total del presupuesto.
- Si algo cambió mientras se revisaba, no aplica nada y pide verla otra vez, como ya hace «Aplicar cotización».

La orden misma exige la aceptación. Así pasan por la vista previa todos los caminos: el diálogo, la consulta e «Importar parámetros» de otra obra. Deshacer y rehacer avisan cuántos recursos cambiaron.

### D. Ver cambios (paso 1)

Cada renglón enseña fecha y hora, valor anterior, valor nuevo, fuente, fechas, quién y cuántos recursos cambiaron. De ahí se puede volver a usar un valor anterior, que se agrega como un cambio nuevo.

### E. Sin internet o con error (paso 2)

| Qué pasa | Qué dice el programa |
| --- | --- |
| Sin conexión | «No hay conexión con Banxico. La obra no cambió. Puedes capturarlo a mano» |
| Token rechazado | Pide revisarlo, sin mostrarlo |
| Límite superado | Dice en cuánto tiempo se puede volver a intentar |
| Sin dato para la fecha | Ofrece el último anterior, con su fecha |
| Respuesta que no se entiende | No propone ningún valor |

Abrir, calcular, guardar y deshacer nunca llaman a internet. No hay consultas al iniciar ni en segundo plano.

## 4. Reglas de conversión y precisión

Manda lo que se capturó, en el sentido en que se capturó. El otro valor es derivado y solo informa.

| Cómo se capturó | Cuenta | Caso |
| --- | --- | --- |
| Moneda de la obra por 1 unidad | costo × valor | Obra en pesos, FIX 19.8510 |
| Unidades por 1 de la obra | costo ÷ valor | Factor de OPUS 0.05, y obra en dólares con FIX |

1. **Entrada:** mayor que cero, menor que un billón y hasta 12 decimales, como hoy. Se conservan los ceros finales: 19.8510 no se vuelve 19.851.
2. **Factor derivado:** 1 entre el valor, a 12 decimales, con la misma regla que usó la migración de M1.1. Si queda en cero, el valor se rechaza.
3. **Partes:** se convierten sin redondear y después reciben su fórmula, en el orden actual (RN‑15).
4. **Redondeo:** uno solo, de la suma, a 12 decimales y con el criterio de la obra. No cambia.
5. **Límite:** el tipo decimal guarda 28 cifras. Un precio y un tipo de cambio de cuatro decimales caben exactos.
6. **Una moneda, un valor:** si nacional y extranjera son la misma moneda, llevan el mismo tipo de cambio.
7. **Versión del cálculo:** los precios nuevos llevan la versión 2. Los registros con versión 1 se siguen comprobando con su factor.

### Por qué no basta el inverso

Estos resultados salieron del motor actual de NEODAPUS, en una copia temporal:

| Precio y FIX | Dividiendo entre el inverso | Multiplicando |
| --- | --- | --- |
| 100.00 × 18.1234 | 1812.340000015421, o $1,812.34 | 1812.34, o $1,812.34 |
| 100.00 × 19.8510 | 1985.099999994630, o $1,985.10 | 1985.10, o $1,985.10 |
| 5.00 × 19.8510 | 99.254999999732, o **$99.25** | 99.255, o **$99.26** |

Probé todos los precios de 0.01 a 10,000.00 dólares. Con 19.8510 cambia de centavo uno de cada mil; con 16.8947, uno de cada diez mil; con 19.9072, ninguno.

Guardar más decimales del inverso no lo resuelve del todo. Con 28 cifras, 5.00 dólares dan 99.2549999…, y una fórmula de costo que redondee a centavos volvería a dar 99.25.

### Otras combinaciones de monedas

| Obra | Otra moneda | Qué se puede usar |
| --- | --- | --- |
| MXN | USD | FIX, multiplicando |
| USD | MXN | FIX, dividiendo: 1,000 pesos ÷ 19.9072 = 50.233081498151 dólares |
| MXN | EUR | Captura manual |
| EUR | MXN y USD | Captura manual de las dos. El FIX no dice cuántos dólares vale un euro |

El aviso del DOF dice que las demás divisas se calculan con su cotización contra el dólar, y que los bancos la informan a quien la pida. NEODAPUS no hará ese cruce por su cuenta.

## 5. Compatibilidad con obras existentes

La migración no recalcula nada con otro valor: la obra sigue dividiendo entre el mismo factor. Cada costo debe quedar igual en sus 12 decimales.

| Caso | Qué pasa |
| --- | --- |
| Obra con factor 0.05 | Se lee «equivale a 20 pesos por dólar; fecha y fuente sin dato» |
| Obra con factor 0.055177284615 | Dice «equivale a 18.1234 aproximadamente». No afirma que ese fuera el valor publicado |
| Obra de M1.1 con tipo de cambio | Pasa por las migraciones actuales. El valor viejo de Datos de la obra sigue guardado y sin uso (D‑065) |
| Obra sin moneda extranjera | No recibe ningún registro |
| Biblioteca | Recibe la misma tabla. Copiar un recurso copia sus dólares, no el tipo de cambio |
| Importar parámetros | Trae el valor con su fecha y fuente, con vista previa. No trae el registro de cambios de la otra obra |
| Dos sesiones | Si otra cambió el tipo de cambio, el guardado se rechaza, como hoy (D‑061) |
| Deshacer antes de guardar | Quita el registro que no se ha guardado |
| Deshacer después de guardar | Agrega un registro «deshacer» con el valor anterior y su fuente |
| Respaldo .zip | Incluye el registro. El token no está ahí |
| Versión congelada | No cambia. D‑070 sigue bloqueando el cambio de moneda |

**Capturar el publicado en una obra que ya existe** es un cambio como cualquier otro. Si tenía 0.050375295955 y se captura 19.8510, la vista previa avisa que casi todos cambian solo en decimales que no se ven, y cuáles se mueven un centavo.

**Abrir no modifica el archivo.** El programa lo actualiza en memoria y escribe el esquema nuevo al guardar. Después de eso, M1.2.5 ya no puede abrirlo y lo dice. No encontré que hoy se haga una copia antes de ese primer guardado. Propongo ofrecerla.

## 6. Pruebas necesarias

Se escriben antes que el programa y corren en Linux y Windows.

### Paso 1

- **Migración:** obras de los esquemas 1 a 8 y bibliotecas 1 a 3. Todos los costos y todo el historial iguales, comparados como texto a 12 decimales.
- **Mini Súper:** abre y cuadra igual.
- **Cuenta:** los ejemplos de la sección 4 y un segundo cálculo independiente con enteros grandes, sobre miles de precios al azar.
- **Sentido:** casos que fallan si se multiplica donde toca dividir, con obra en pesos, dólares y euros.
- **Registros de versión 1:** «Con estos datos la cuenta vuelve a dar lo mismo» sigue saliendo.
- **Registro de cambios:** anterior, nuevo, fecha, fuente y autor en captura, importación, quitar moneda, deshacer y rehacer, antes y después de guardar.
- **Candados:** SQL directo que intenta cambiar, borrar o sustituir un registro.
- **Nada en silencio:** cada orden que cambia el tipo de cambio sin vista previa aceptada se rechaza. Si algo cambió mientras tanto, también.
- **Reaplicar:** mismo precio y fecha con otro tipo de cambio. Explica la diferencia y no agrega precio.
- **Dos sesiones, guardar como, respaldo y restauración.**
- **Rendimiento:** vista previa con 50,000 recursos sin detener la ventana.
- **Errores puestos a propósito,** como en M1.2.5, para comprobar que las pruebas los detectan.

### Paso 2

- **Servidor simulado:** respuesta normal, día sin dato, «N/E», número mal escrito, página en lugar de datos, serie equivocada, respuesta cortada, lenta y vacía.
- **Errores:** códigos 400 con espera, 401, 403, 404 y 500, sin red y sin TLS 1.3.
- **Fechas:** los días del 19 al 25 de diciembre de 2026 contra la tabla de Banxico, fin de semana, puente, Semana Santa, cambio de año, hoy antes de las 12:00 y fecha futura.
- **Series que no coinciden:** no se ofrece el valor.
- **Sin internet:** toda la batería actual corre con la red bloqueada. Además se comprueba que el dominio, el cálculo y el archivo no dependan de la conexión.
- **Token:** se busca un token de prueba en la obra, el respaldo, las preferencias, los mensajes, los registros y las capturas. No debe aparecer.
- **Con la API real:** una prueba manual con el token de Antonio, fuera del repositorio y de la CI.

## 7. Riesgos

Las decisiones están al inicio. Estos son los riesgos que quedan aun con lo recomendado:

| Riesgo | Cómo se reduce |
| --- | --- |
| Dos formas de convertir | Una sola función, y pruebas de sentido |
| Alguien captura 0.05 donde van pesos por dólar | Se enseñan las dos lecturas, y un salto de 10 veces o más pide confirmarse |
| Se usa una fecha creyendo que es otra | Cada valor dice su criterio y sus fechas |
| La fecha del DOF deducida falla en un caso raro | Se marca «deducida». Para un trámite se confirma en el DOF |
| Banxico cambia series, límites o formato | La consulta falla sin tocar la obra; la captura manual sigue |
| Se corrompe la liga entre moneda y registro | Se revisa al abrir. Manda el registro protegido, y Validación lo dice |
| Dependencias nuevas de red | Un crate aparte, revisado antes de agregarlo |
| Windows 10 no trae TLS 1.3 en su propio sistema | Usar una biblioteca que lo incluya, como rustls |
| El nombre de quien cambia viaja en la obra | Es opcional y se avisa |
| No se guarda el efecto por recurso ni los cambios de fórmulas generales | El costo de un día pasado se conoce si hubo un registro de precio; no siempre se puede reconstruir |

### Reglas aprobadas que cambian

| Regla | Cambio |
| --- | --- |
| RN‑14 y DP‑10 | El tipo de cambio lleva valor, sentido, fecha y fuente |
| RN‑15 | Se agrega multiplicar por el valor capturado. Nunca se multiplica por el factor |
| RN‑16 | Sigue sin agregar precios al historial; agrega un registro de tipo de cambio |
| RN‑18 | La fotografía de cada precio incluye valor, sentido y registro |
| RN‑41 | Aplicar explica un costo distinto por tipo de cambio |
| DP‑18 y §7.4 | La pantalla pide primero pesos por dólar; el factor de OPUS queda disponible |
| D‑068 | Importar parámetros trae también fecha y fuente, con vista previa |
| D‑137 | El formato pasa de obra 8 y biblioteca 3 a 9 y 4 |

D‑061, D‑065, D‑066 y D‑070 no cambian.

### Lo que no se pudo comprobar

Sin token no se puede llamar a la API. Quedan como pruebas previas al paso 2:

- Cómo viene un día sin dato: ausente o como «N/E».
- Si SF60653 trae fines de semana y a qué hora aparece el valor del día. En la página de Banxico sí hay valor «Para pagos» en sábado y domingo.
- Desde qué fecha hay datos en cada serie, y el formato de números y ceros finales.
- El contenido exacto de los errores 401, 403 y 404. La documentación solo los nombra.
- El funcionamiento en Windows 10 y detrás de un proxy de empresa.

Los artículos 171 y 172 se leyeron en el texto del DOF de 2012. El índice del texto compilado conserva sus títulos, pero no pude leer ahí su redacción vigente. La página actual de Banxico describe las mismas reglas.

## Dónde se cumple cada requisito

| Requisito | Sección | Paso |
| --- | --- | --- |
| 1. Valor original y factor inverso | 2 y 4 | 1 |
| 2. Compatibilidad sin alterar precios | 5 | 1 |
| 3. Registro de cada modificación | 2 y 3 D | 1 |
| 4. Relación con cotizaciones, precios e historial | 1 | 1 |
| 5. Por obra, cotización u operación | 1, decisión 2 | 1 |
| 6. Captura manual y consulta opcional | 3 A y 3 B | 1 y 2 |
| 7. Funcionamiento sin internet | 3 E | 1 y 2 |
| 8. Valor, fechas y fuente antes de aplicar | 3 B | 2 |
| 9. Vista previa y nada en silencio | 3 C | 1 |
| 10. API, token y credenciales | 1, decisión 9 | 2 |
| Fechas históricas y días inhábiles | 1, decisiones 3 y 4 | 1 y 2 |

## Fuentes

Consultadas el 25 de diciembre de 2026.

- [Tipo de cambio para solventar obligaciones, tabla y notas](https://www.banxico.org.mx/tipcamb/tipCamMIAction.do), Banxico
- [SIE API, inicio y TLS 1.3](https://www.banxico.org.mx/SieAPIRest/service/v1/?locale=es), Banxico
- [Límite de consultas](https://www.banxico.org.mx/SieAPIRest/service/v1/doc/limiteConsultas), Banxico
- [Consulta por rango de fechas](https://www.banxico.org.mx/SieAPIRest/service/v1/doc/consultaDatosSerieRango), Banxico
- [Catálogo de series](https://www.banxico.org.mx/SieAPIRest/service/v1/doc/catalogoSeries), Banxico
- [Token de consulta](https://www.banxico.org.mx/SieAPIRest/service/v1/token), Banxico
- [Salvedad de uso](https://www.banxico.org.mx/footer-es/salvedad-politicas-uso-banco-.html), Banxico
- [Otras divisas](https://www.banxico.org.mx/tipcamb/otrasDivAction.do?idioma=sp), Banxico
- [Circular 3/2012, artículos 171 y 172](https://sidof.segob.gob.mx/notas/docFuente/5236273), DOF
- [Aviso del tipo de cambio del 9 de septiembre de 2026](https://sidof.segob.gob.mx/notas/docFuente/5798377), DOF
- [Ley Monetaria, artículo 8](https://www.ordenjuridico.gob.mx/Documentos/Federal/html/wo14412.html), Orden Jurídico Nacional
- [Versiones de Windows con TLS 1.3](https://learn.microsoft.com/windows/win32/secauthn/protocols-in-tls-ssl--schannel-ssp-), Microsoft
- [Almacenes que admite keyring](https://docs.rs/crate/keyring/3.6.3/source/README.md), docs.rs
- Manual OPUS, páginas 47 y 48 impresas (49 y 50 del PDF), y Novedades OPUS 27
- Código de NEODAPUS en `bfc5318`: `currency.rs`, `price.rs`, `catalog.rs`, `quotes.rs`, `cost_ops.rs`, `currency_change.rs`, `catalog_schema.rs`, `migrations.rs`, `sqlite.rs` y `project.rs`
- `DISEÑO_M1.2.md`, `BITACORA.md` y `ROADMAP_M1.md`
