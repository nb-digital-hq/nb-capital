# Enlace local con NB Hub

> **Estado:** Aceptado.

## Contexto

NB Hub distribuye y administra las aplicaciones de la suite. Puede ofrecer ajustes comunes, pero no debe acceder a
datos financieros ni ser necesario para usar NB Capital.

## Decisión

NB Capital incluye `nb-shared` (`nb-protocol`, `nb-capability`, `nb-backup` y `nb-suite`) vendorizado y verificado por
`vendor/nb-shared/verify.mjs`. El registro cerrado `capacidades_compartidas.rs` expone un único recurso de `nb.capital`:
`backup.frequency` / `schedule` (cada cuántos días se hace la copia automática: 0, 1, 7 o 30). NB Cloud y NB Turbo
quedan excluidos. Cada cambio usa revisiones con comparación previa (`frecuencia_compartida.rs`) en la tabla local
`esc_revision_de_recursos`; los permisos recordados viven en `autorizaciones-hub.sqlite3`, fuera de las copias. La
persona responde cada solicitud en un diálogo y puede revocar o volver a aceptar solicitudes en Ajustes → NB Hub.
La marca `.nb-hub-managed` sigue bloqueando el actualizador propio y el autoinicio en copias administradas.

## Alternativas descartadas

Compartir más preferencias o registros (riesgo de privacidad) y depender de NB Hub para funcionar.

## Consecuencias

Sin NB Hub la aplicación funciona igual y sin conexión. El autoinicio solo se ofrece en copias independientes.
