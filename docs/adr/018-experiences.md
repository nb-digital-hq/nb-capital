# Las experiencias: futuro, río, cierre y mostrador

> **Estado:** Aceptado (v1.1.0).

## Contexto

La versión 1.0.0 responde qué pasó con el dinero. La 1.1.0 añade cuatro espacios que responden qué puede pasar, a
dónde se va, qué falta por ordenar y qué deja un negocio pequeño. Tienen que funcionar sin red, sincronizarse entre el
computador y el teléfono, y no inventar datos.

## Decisión

* **Esquema 4.** Diez tablas nuevas (`future_decisions`, `future_assumptions`, `month_closes`, `finding_reviews`,
  `shop_profiles`, `shop_products`, `shop_stock_entries`, `shop_sales`, `shop_sale_items`, `shop_day_closes`) y dos
  columnas en `goals` (`photo`, `scene`). La escribe la migración `V4__experiencias.sql`; su parte de sincronización
  la genera `scripts/generar-sincronizacion.mjs`. Las migraciones anteriores no cambian.
* **Tu futuro** proyecta con enteros y sin azar. El punto de partida sale de los datos propios (la mediana de los
  últimos seis meses completos, lo que hay en las cuentas y las deudas), y lo que no se sabe se muestra como supuesto
  editable. El motor vive en `src/lib/core/futuro.ts` y el móvil usa los mismos vectores (`futuro.vectores.json`): los
  dos equipos dan la misma cifra.
* **El río del dinero** y **el cierre del mes** no guardan cifras: se calculan de los movimientos. Del cierre solo se
  guardan los pasos vistos y si se cerró; cerrar un mes no bloquea nada, no hay rachas ni puntajes.
* **El Mostrador** reutiliza lo que ya existe. Una venta de contado crea un ingreso, y una fiada, un acuerdo de El
  Cuaderno. Las existencias no se guardan: son las entradas menos lo vendido sin anular, de modo que dos equipos que
  venden a la vez no se pisan. Anular conserva la venta, tachada, y no se permite si lo fiado ya tiene abonos.
* **Imágenes dentro de su fila.** La foto de un artículo, el logo y la imagen de una meta se reducen a menos de
  48 KiB antes de guardarse, porque una fila sincronizada no pasa de 64 KiB. Rust vuelve a comprobar tipo y tamaño.
* El Mostrador **no es facturación electrónica ni contabilidad legal**, y lo dicen la pantalla y cada recibo.

## Alternativas descartadas

* **Guardar las existencias como un número:** con dos equipos, el último en sincronizar borraría la venta del otro.
* **Simular el futuro con azar (Montecarlo):** da una nube difícil de leer y sugiere una precisión que no existe.
* **Bloquear los meses cerrados:** un gasto olvidado obligaría a reabrirlos y castigaría anotar tarde.
