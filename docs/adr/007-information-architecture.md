# Arquitectura de información

> **Estado:** Aceptado.

## Contexto

La distribución debe sentirse parte de la suite, permitir encontrar cada registro y aprovechar la pantalla grande sin
sobrecargar la barra lateral.

## Decisión

La barra lateral reúne la aplicación en quince espacios y cinco secciones, con Perfil y Ajustes al pie:

| Sección | Espacios |
|---|---|
| Tu dinero | Panel, Movimientos, Cuentas y productos, Bolsillos |
| Planea | Metas y deseos, Deudas, Inversiones y activos |
| Experiencias | Tu futuro, El río del dinero, El cierre del mes |
| Negocio y gente | El Mostrador, El Cuaderno, Gastos compartidos |
| Herramientas | Suscripciones y mercado, Laboratorio |

Los espacios con varias vistas usan pestañas en cabecera y recuerdan la elegida (`?vista=`): **Cuentas** (Cuentas,
Tarjetas de crédito, CDT), **Metas** (Tablero, Semáforo de deseos), **Inversiones** (Portafolio, Activos y
arriendos), **El Mostrador** (Vender, Artículos, Ventas, Caja), **Suscripciones** (Radar, Comparador del mercado) y **Laboratorio** (Amortización, Interés compuesto,
Abono a capital, CDT, Conversor). El resumen anual («Tu año») cuelga del Panel y marca el Panel como activo.

Importar extractos y leer facturas electrónicas viven en Movimientos. Las categorías se administran en Perfil, junto a
la moneda, el país, los días de pago y el fondo de emergencia. Copias, avisos, red, NB Hub y atajos viven en Ajustes.
El atajo global y la bandeja abren «Nuevo movimiento» sobre cualquier vista.

## Alternativas descartadas

Se descartan modos experto/simple, un destino por cada calculadora y destinos sueltos sin grupo.

## Consecuencias

Cada vista nueva llega por importación diferida para respetar el presupuesto de arranque. Añadir un destino exige
revisar esta tabla.
