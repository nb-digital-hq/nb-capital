# Privacidad

> **Estado:** Aplicable.

Los registros financieros se conservan en SQLite local. Los extractos importados (CSV, OFX, PDF) y los códigos QR se
leen en memoria y no se guardan tras confirmar la importación. Las copias exportadas no están cifradas. La interfaz
solo almacena en su caché preferencias visuales, idioma y navegación. No hay telemetría, analítica ni informes de
fallos remotos. `telemetry.rs` registra localmente con redacción obligatoria: sin montos, nombres, comercios,
descripciones ni rutas.

Los servicios de precios (cotizaciones, cripto y tasas de cambio) reciben solo símbolos o un código de moneda y
exigen consentimiento por servicio. Las actualizaciones usan su propio servicio autorizado. Ninguna función pide,
guarda ni usa credenciales de banco, tarjeta o bróker. Los avisos del sistema pueden aparecer en la pantalla
bloqueada: la preferencia discreta oculta montos, comercios y nombres. La privacidad del equipo y del destino donde
se guarda una copia depende también del sistema.

El puente de precios con NB SelfCare está apagado de fábrica. Encendido, escribe en la carpeta común de la suite
(`nb-digital/puentes/nb.capital/precios-v1.json`) solo nombre de producto, unidad, precio por kilo, litro o unidad,
moneda y fecha; nunca cuentas, tiendas, saldos ni movimientos. No usa la red y se borra al apagarlo. Una prueba
comprueba que el archivo no contiene tiendas ni datos de cuentas.

Validaciones: guardianes de red y registros, pruebas de política y recorrido con red desactivada.
