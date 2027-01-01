# Deudas

> **Estado:** Aplicable.

Cada deuda guarda tipo, acreedor, monto original, saldo actual, tasa efectiva anual, cuota mínima, día de pago y plazo.
**Registrar pago** descuenta el saldo; la parte marcada como abono extra va entera a capital. Se ven el avance y los
intereses pagados.

## Descompresor de deudas

Con el presupuesto mensual que puedes destinar a deudas (por omisión, la suma de las cuotas mínimas), compara dos
estrategias:

* **Bola de nieve**: primero la deuda más pequeña, para ganar impulso.
* **Avalancha**: primero la más cara, para pagar menos intereses.

Para cada una se ven los meses hasta quedar libre, los intereses totales y el orden en que se liquida cada deuda. Si
el presupuesto no cubre los intereses, se avisa: las deudas crecerían.

**Impacto de un abono extra** calcula cuántos meses antes terminas y cuántos intereses ahorras con un abono extra cada
mes en una deuda concreta.
