# Puente de precios con NB SelfCare

> **Estado:** Aceptado (v1.0.0).

## Contexto

La lista de la compra de NB SelfCare estima su costo con un precio por kilo, litro o unidad por ingrediente que hoy
se anota a mano. NB Capital conoce esos precios por el comparador de supermercado. El Documento Maestro pide cruzarlos
sin que NB SelfCare lea la base financiera y sin depender de NB Hub, que puede no estar instalado. El enlace de
capacidades de NB Hub y NB Mesh se rediseña en NB Hub 1.1.0.

## Decisión

* NB Capital publica un índice de solo lectura, **apagado de fábrica**, que se activa en Ajustes → NB Hub.
* El índice es `nb-digital/puentes/nb.capital/precios-v1.json` en la carpeta común de la suite (la misma que usa la
  presencia de NB Hub: `XDG_DATA_HOME` o `~/.local/share` en Linux, `%LOCALAPPDATA%` en Windows y
  `~/Library/Application Support` en macOS).
* Esquema 1: `esquema`, `propietario` (`nb.capital`), `generado` (UTC) y `productos`, cada uno con `nombre`, `clave`
  (minúsculas, sin tildes, un espacio), `unidad` (`kg`, `l` o `unidad`), `precio` en unidades mayores, `moneda` y
  `observado` (`AAAA-MM-DD`). Por producto y moneda se publica la observación más reciente y, ese día, la más
  barata por unidad. Como mucho 5000 productos.
* Se escribe de forma atómica (temporal y renombrado) al registrar o borrar un precio, al encender el puente y al
  abrir la aplicación. Al apagarlo se borra.
* No contiene cuentas, movimientos, saldos ni tiendas, no usa la red y un fallo al escribirlo no deshace el cambio de
  precio.
* **Puente inteligente: solo con NB Capital instalado.** La función de precios de NB SelfCare solo puede encenderse si
  NB Capital está instalado; si no, queda apagada y el interruptor deshabilitado. La señal fiable es, por orden:
  1. el registro de instalaciones de NB Hub, cuando NB Hub administra la instalación (`nb.capital` con estado
     instalado);
  2. el archivo de presencia `nb-digital/apps/nb.capital.json` (esquema 1: `esquema`, `app`, `version`, `ejecutable`,
     `actualizado`), que NB Capital reescribe de forma atómica cada vez que arranca. Solo cuenta como instalado si el
     archivo es válido **y** `ejecutable` existe en disco: al desinstalar, el binario desaparece y la señal cae aunque el
     archivo quede huérfano.
  Si la señal cae con la función encendida, NB SelfCare la apaga y vuelve a su precio anotado.

## Alternativas descartadas

* **Que NB SelfCare lea la base de NB Capital:** rompe la soberanía de cada app sobre su SQLite y expone datos
  financieros.
* **Capacidad del enlace de NB Hub ya en la v1.0.0:** el catálogo de capacidades y NB Mesh se rediseñan; adelantarlo
  obligaría a rehacerlo y haría el puente depender de que NB Hub esté instalado.
* **Publicar el historial completo o la tienda:** más datos de los que la lista de la compra necesita.

## Consecuencias

* NB SelfCare puede leer el archivo cuando exista y caer a su precio anotado si no existe o si el esquema no es 1.
* El catálogo cerrado de ámbitos de NB Mesh 1.1 no incluye `market.unit-prices`: el puente es local por archivo. Si un
  contrato posterior añade ese ámbito, el mismo índice se anunciará por él y el archivo quedará como respaldo local.
* El mismo patrón (archivo de solo lectura, opt-in, sin montos) sirve al puente de metas de ahorro
  `puentes/nb.capital/metas-v1.json` (ver [NB Hub](../architecture/hub.md)).
* Validación: pruebas de `puente_precios` (apagado borra, encendido publica el último precio por kilo, sin tiendas ni
  datos de cuentas) y de `presencia` (señal de instalación y metas sin montos).
