# Dominio financiero en Rust

> **Estado:** Aceptado.

## Contexto

Los cálculos de dinero deben ser exactos, iguales en todas las vistas y verificables sin webview. Un error de
redondeo en una cuota o un saldo es un error de producto, no de presentación.

## Decisión

Cada dominio conserva sus validaciones, cálculos y transacciones en Rust, un módulo por área: cuentas y tarjetas
(`cuentas.rs`), categorías, movimientos, importador forense (`importador.rs`), bolsillos, metas y deseos, deudas,
CDT, inversiones, activos, El Cuaderno (`cuaderno.rs` y `recibos.rs`), gastos compartidos (`grupos.rs`),
suscripciones, mercado, laboratorio, agenda de vencimientos y panel. La interfaz captura intención y presenta
resultados; no repite fórmulas.

* **Montos** en enteros de centésimas de la moneda (`*_minor`, valor × 100 también en COP). Las tasas en puntos
  básicos (`*_bp`, 1 % = 100). Nunca coma flotante para saldos, cuotas ni intereses.
* **Inversiones:** cantidades y precios por unidad en decimal fijo de ocho cifras (`*_e8`, valor × 10⁸, en
  `dinero.rs`), porque las fracciones de acción y de cripto no caben en centésimas; viajan a la interfaz como texto
  decimal exacto. Comisiones, costos, valores y ganancias son centésimas; los productos se calculan en `i128` y se
  redondean una sola vez. El esquema 3 convirtió los antiguos `REAL`.
* **Conversión de monedas** solo con tasas guardadas en el equipo (manuales o pedidas con permiso). Lo que no tiene
  tasa no se suma y se dice cuál falta.
* **Importación:** los extractos se leen en memoria (CSV, OFX, texto de PDF con `lopdf`, QR DIAN con `rqrr`), se
  enseñan en vista previa y se confirman con huella para no duplicar.
* Los comandos de dominio se generan desde las firmas de Rust (`scripts/generar-ordenes.mjs`): `ordenes.rs`, el
  registro en `lib.rs` y los envoltorios de TypeScript salen del mismo origen.

## Alternativas descartadas

Duplicar fórmulas en TypeScript, usar `f64` para dinero o presentar los hallazgos deterministas (fugas, duplicados,
inflación personal) como inteligencia artificial.

## Consecuencias

Los resultados son información para decidir, no asesoría financiera ([ADR-012](012-money-safety.md)). Las pruebas
de Rust verifican reglas, redondeos y límites de cada dominio.
