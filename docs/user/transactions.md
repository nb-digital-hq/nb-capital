# Movimientos, extractos y facturas

> **Estado:** Aplicable.

**Movimientos** lista todo lo que entra y sale, de todas las cuentas, en páginas de 50. Se filtra por cuenta, tipo,
categoría y fechas; la búsqueda de la barra superior busca por descripción o comercio. Con un rango de fechas
elegido, **Por categoría en este periodo** resume el gasto. Se pueden marcar varios para cambiarles la categoría o
eliminarlos.

Anotar uno es cuestión de segundos: monto, categoría a un toque (las que más usas van primero), cuenta y fecha. La
cuenta propuesta es la última que usaste. **Más detalles** guarda la descripción, el comercio, el bolsillo, las cuotas
y las notas; sin descripción, el movimiento toma el nombre del comercio o de la categoría.

Un movimiento es un ingreso, un gasto, una transferencia entre cuentas o un ajuste. Puede llevar bolsillo, comercio,
número de cuotas (compras con tarjeta) y la marca «todavía no se refleja en el banco».

## Importar un extracto

**Importar extracto** acepta CSV (el separador se detecta solo), OFX y PDF con texto. El archivo se lee en este
equipo: no se sube a ningún sitio ni se guarda una copia. La vista previa enseña cada línea, marca las que ya estaban
importadas y permite invertir el signo de una línea o de todas. Solo se guardan las líneas marcadas.

También reconoce lo que ya habías anotado a mano, aunque el banco lo asiente unos días después: lo enseña sin marcar
para que no quede dos veces.

Si el PDF está protegido, NB Capital pide su clave: muchos bancos usan el número de documento. La clave solo abre el
archivo en ese momento y no se guarda. Cuando el extracto no dice si un monto entró o salió, se deduce del saldo que
deja cada línea, y en una tarjeta de crédito lo que va sin signo se toma como compra. Si un PDF es una imagen escaneada, no tiene texto que leer: usa el CSV u OFX del banco.

## Factura electrónica

**Leer factura electrónica** lee el código QR de una factura DIAN desde una foto (PNG o JPEG) o desde el texto del
QR, sin conexión. Muestra número, fecha, NIT del emisor, total e IVA, y la registra como gasto.

## Tickets de compra

En el mismo panel, **Elegir ticket (PDF o texto)** lee el ticket que envía el comercio en PDF o un recibo copiado
como texto; también sirve pegar ese texto donde va el del QR. Se toma el comercio de la cabecera, el NIT, la fecha,
el último total que no sea subtotal y el IVA, y se propone como gasto con el comercio como descripción. Una foto de un
ticket en papel no tiene texto que leer: NB Capital no incluye reconocimiento óptico de caracteres.
