# Integración de distribución con NB Hub

> **Estado:** Aceptado.

## Contexto

La integración de Hub se incorpora al alcance de V1. Capital debe conservar su autonomía y la propiedad
exclusiva de los registros personales. El Hub ya gestiona paquetes por propietario con firmas y recibos.

## Decisión

Se sustituye la exclusión de Hub del ADR-006 por una integración de distribución: detectar, abrir, instalar,
actualizar y quitar una copia administrada. No se comparten registros financieros ni se expone una capacidad de
lectura o escritura del dominio al host. No se incorpora Mesh ni se modifica Capital Mobile.

El propietario es `nb.capital`, el repositorio oficial es `nb-digital-hq/nb-capital` y el ancla editorial es
la clave pública minisign de Capital. El catálogo firmado esquema 1 contiene los cuatro formatos Linux x86_64.
Solo el tar declara `capital_linux_v1`, con raíz `usr/` y ejecutable `bin/nb-capital`.

La marca `.nb-hub-managed` junto al ejecutable desactiva la búsqueda y la instalación independientes antes
de cualquier conexión. Ajustes muestra la autoridad confirmada por Rust. Quitar binarios administrados conserva
las bases y copias del usuario. Una marca dañada también bloquea el actualizador para no sustituir archivos del gestor.

## Alternativas descartadas

No se duplican tablas ni reglas financieras en Hub. Tampoco se inventa una capacidad de control remoto para
aprovechar el enlace de Sound: su contrato de frecuencia de copias no representa una función actual de Capital.
No se incluyen artefactos sin publicar en el catálogo incorporado de Hub como si fueran descargas oficiales.

## Consecuencias

Hub incluye Capital en su registro, verificador y tarjeta. Capital genera el catálogo firmado con los
paquetes de cada publicación. Las dependencias de ejecución de Capital no aumentan.
