# Preferencias y puerta única de red

> **Estado:** Aceptado.

## Contexto

Una función local no debe habilitar servicios remotos en silencio.

## Decisión

La red permanece desactivada de fábrica. Toda salida pasa por net.rs y verifica el interruptor general, consentimiento por servicio y anfitriones permitidos. La lista de servicios (cotizaciones de acciones y ETF, precios de cripto, tasas de cambio y actualizaciones) se amplía con el enlace local del [ADR-014](014-live-mobile-sync.md).

## Alternativas descartadas

Se descartan fetch desde el webview, telemetría, cuentas obligatorias y clientes HTTP en módulos de dominio.

## Consecuencias

Con consentimiento, los servicios de precios reciben símbolos o un código de moneda; ningún servicio recibe saldos, movimientos, perfil ni credenciales. Las credenciales del enlace local se rigen por el ADR-014 y permanecen fuera de las copias.
