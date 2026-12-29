# NEODAPUS

Programa de escritorio de presupuestos de obra, análisis de precios unitarios
y programación para México. Rust + egui. Licencia GPL-3.0-or-later.

> **M1.1 (obra y hoja de presupuesto) aprobada y cerrada el 21/12/2026;
> M1.2 (catálogos de recursos) está en curso.** Ya
> funcionan el
> armazón de la ventana, la hoja de presupuesto con precio unitario capturado
> a mano (arrastrar y soltar, edición masiva, buscar y reemplazar, numerar
> claves, agrupar, filtros por columna, columnas y estilos configurables,
> campos personalizados con fórmulas), versiones del presupuesto, datos de la
> obra con divisiones y logotipos, obras en carpeta y respaldo de varias obras,
> guardado incremental en SQLite, deshacer/rehacer, costos de recursos en tres
> monedas con sus fórmulas y los ocho catálogos de recursos con su ficha, su historial de
> precios, estados y eliminación segura (M1.2.3, cerrada el 24/12/2026), y
> familias, filtros, grupos y columnas en los catálogos, buscador de recursos y pegado desde Excel
> (M1.2.4, cerrada el 25/12/2026). Se capturan proveedores y cotizaciones, se
> comparan sin IVA y se aplican al catálogo (M1.2.5, cerrada el 25/12/2026). Hay bibliotecas de
> recursos, F5 en los catálogos y copiar, comparar y enviar entre la obra y la biblioteca (M1.2.6, cerrada el
> 26/12/2026). Los recursos repetidos se buscan, se homologan y se pueden regresar, y el catálogo se depura
> (M1.2.7, cerrada el 27/12/2026). Los recursos, proveedores y cotizaciones llevan documentos adjuntos, y los
> catálogos, campos propios y calculados (M1.2.8, cerrada el 29/12/2026). La última entrega de M1.2, que
> comprueba que todo funcione junto (M1.2.9), está construida y sin aprobar (`docs/ENTREGA_M1.2.md`).
> Las matrices, el salario real, el costo horario, los
> sobrecostos, el programa de obra y los informes llegan en etapas
> posteriores (ver `docs/ROADMAP_M1.md`); sus vistas existen y lo indican.

## Requisitos

- Rust 1.95 o más reciente (`rustup` instala la versión estable).
- Windows 10/11, Linux (X11 o Wayland) o macOS.
- En Linux: bibliotecas de X11/Wayland y `libxkbcommon-x11` (paquete
  `libxkbcommon-x11-0` en Ubuntu).

## Ejecutar

```
cargo run --release -p neodapus-desktop                # abre la aplicación
cargo run --release -p neodapus-desktop -- --demo      # abre la obra de demostración (datos ficticios)
cargo run --release -p neodapus-desktop -- obra.neodapus
```

El ejecutable queda en `target/release/neodapus` (`neodapus.exe` en Windows).

Opciones: `--demo`, `--reset-layout` (restablece paneles), `--screenshot
<carpeta>` (recorrido automático: ejecuta acciones reales, verifica su efecto,
guarda capturas y `verificacion.txt`), `--prueba-de-uso <carpeta>` (crea una
obra, captura con el teclado, pega desde el portapapeles como Excel, deshace,
rehace, guarda, cierra, abre, respalda y cambia tipos de cambio y fórmulas de
costo; termina con código 1 si algo falla).

Pruebas de aceptación con casos reales (datos fuera del repositorio):
`NEODAPUS_ACEPTACION=<carpeta> cargo test -p neodapus-store --test aceptacion_presupuesto -- --ignored --nocapture` y
`NEODAPUS_CATALOGO=<carpeta> cargo test -p neodapus-store --test aceptacion_catalogo -- --ignored --nocapture`.

### En Windows sin Git
1. Instalar Rust desde https://rustup.rs (opción predeterminada).
2. Descargar la carpeta `neodapus` del proyecto.
3. En PowerShell, dentro de la carpeta: `cargo run --release -p neodapus-desktop -- --demo`.

## Verificar

```
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
```

Cada cambio que llega a GitHub pasa por el flujo `.github/workflows/ci.yml`:
formato, compilación, Clippy sin advertencias y pruebas en Linux; el
recorrido automático de la interfaz y la prueba de uso en una pantalla virtual (las
cifras vigentes están en `docs/ENTREGA_M1.2.md`, §5); y en Windows pruebas, compilación y las mismas
dos pruebas con el `.exe`. El ejecutable de Windows y las
capturas del recorrido se descargan desde la pestaña Actions del repositorio
(artefactos `neodapus-windows`, `capturas-del-recorrido` y `pruebas-windows`).

## Copiar y pegar con Excel

La hoja copia en texto tabulado con las columnas `Nivel, Clave, Descripción,
Unidad, Cantidad, P. unitario, Importe, Tipo` («Tipo» dice agrupador o
concepto; un texto sin esa columna se sigue pegando). En un agrupador, la
cantidad vacía significa «sin capturar» (cuenta como una unidad si la obra
permite cantidad en agrupadores) y «0» es cero capturado. «Nivel» guarda la jerarquía: al
pegar, cada concepto vuelve a su agrupador. Copiar un agrupador copia todo su
contenido. También se pegan hojas de cinco columnas (`Clave, Descripción,
Unidad, Cantidad, P. unitario`); ahí cada agrupador recibe los conceptos que
le siguen. Los números se leen con validación estricta: `1,234.50` sí;
`1,2,3`, `12,34` o `50%` en un precio se rechazan con el motivo.

Los catálogos copian las columnas que se ven, y pegar agrega o actualiza recursos por naturaleza y
clave. Antes de aplicar, una vista previa dice qué pasa con cada renglón. Una celda vacía no borra
el dato que ya había.

## Estructura

| Carpeta | Contenido |
|---------|-----------|
| `crates/neodapus-domain` | Entidades y reglas (sin interfaz ni archivos) |
| `crates/neodapus-calc` | Motor de cálculo (importes, totales y fórmulas de campos calculados) |
| `crates/neodapus-app` | Casos de uso, comandos, deshacer/rehacer, validaciones, vistas |
| `crates/neodapus-store` | Archivo de obra SQLite con migraciones |
| `crates/neodapus-desktop` | Aplicación de escritorio |
| `docs/` | Arquitectura, diseño de interfaz de M1, roadmap, bitácora, capturas |

## Sala limpia
La forma de trabajo se inspira en los programas de presupuestos usados en
México; el código, los íconos, la paleta y los textos son propios. Ver
`docs/BITACORA.md` y la sección 0 de `docs/UI_UX_M1.md`.
