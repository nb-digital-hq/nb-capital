# Distribución con NB Hub

> **Estado:** Implementado.

El [ADR-013](../adr/013-hub-distribution.md) define la integración. Hub detecta y abre el ejecutable,
verifica el catálogo editorial con la clave pública de Capital y administra únicamente los binarios del tar Linux
x86_64. `nb.capital` es el propietario; no se anuncia un recurso financiero ni un enlace de capacidades al host.

El paquete administrado tiene raíz `usr/`, ejecutable `bin/nb-capital`, licencia, NOTICE, avisos de terceros y
entrada de escritorio. Su contrato es `capital_linux_v1`. La marca del gestor vive en `usr/bin/` y no se
exporta en las copias personales. Los datos y su migración permanecen en las rutas estándar de Capital.

Rust detecta la marca junto al ejecutable canónico e informa `gestionadaPorHub` por el comando `salud`.
La interfaz muestra quién administra las actualizaciones. Ambas operaciones independientes, buscar e instalar,
comprueban la autoridad antes de consultar la red. La presencia de una marca dañada también bloquea su uso.

## Catálogo editorial

`node scripts/catalogo-hub.mjs <bundle> <salida> [unix-seconds]` reúne los cuatro formatos, sus firmas,
tamaños y SHA-256. Los nombres de publicación usan puntos en lugar de espacios, conservando los bytes firmados.
Solo el tar declara gestión administrada. También genera `latest.json` para el actualizador independiente, con el mismo tar y firma. No inventa
entradas Windows/macOS sin sus paquetes. El JSON de catálogo esquema 1 caduca a los catorce días y se firma por separado
con la clave de Capital. Generar el catálogo no lo publica ni habilita ninguna conexión.

La clave privada no entra en argumentos, repositorio ni salida. El catálogo se publica con cada versión
([publicación](../developer/releases.md)).

## Comprobación en Linux

El catálogo y el tar firmados pasaron el verificador de propietario, el almacén de metadatos, la caché y el
gestor de instalación reales. La retirada comprobó que SQLite externo al almacén se conserva. En la ventana
de Hub se comprobaron las tres tarjetas, la detección de Capital administrado, apertura mediante su
botón, proceso con perfil aislado y retirada confirmada conservando la base. El host pasó autenticación,
permisos, renovación y revocación; Capital no añadió recursos financieros al catálogo de capacidades.

Windows y macOS no se han comprobado en un equipo real.

## Inicio con el sistema

El autoinicio independiente conserva la ruta del ejecutable actual. El almacén de Hub usa rutas por
versión; sustituir y retirar una copia puede dejar esa referencia antigua. Por eso una copia administrada no crea
entradas de inicio de sesión; `inicio_con_sistema` lo rechaza y Ajustes lo explica, aunque permite retirar una entrada previa. La
instalación independiente conserva el autoinicio. Hub no modifica las preferencias privadas de Capital.

## NB Hub en segundo plano

Mientras NB Capital está abierta, `vigia_hub` mantiene NB Hub en marcha sin ventana, como un lanzador: si Hub está
instalado y no corre, lo arranca con `--segundo-plano`, y si se cierra a la fuerza lo vuelve a arrancar. Solo respeta
el cierre hecho desde «Salir de NB Hub» y espera mientras Hub se actualiza. Sin Hub instalado no hace nada: NB Capital
funciona completa por su cuenta. El acuerdo entre ambos (carpeta compartida, cerrojo y marcas) está descrito en el
contrato de residencia de NB Hub.

## Puente de precios con NB SelfCare

Apagado de fábrica y activable en Ajustes → NB Hub, `puente_precios.rs` publica en la carpeta común de la suite
`nb-digital/puentes/nb.capital/precios-v1.json`: el último precio por kilo, litro o unidad de cada producto del
comparador, con nombre, clave de cruce, moneda y fecha. Es de solo lectura, no usa la red ni requiere NB Hub y no
contiene cuentas, tiendas, saldos ni movimientos. El contrato y sus razones están en el
[ADR-017](../adr/017-price-bridge.md).

## Integración con NB Hub 1.1

> **Estado:** Aplicable desde la v1.0.0. Contrato de NB Hub: `docs/architecture/contracts/integracion-suite.md`
> (`nb_suite::CONTRATO = "1.1"`), `mesh.md` y `continuidad.md`.

NB Capital depende solo de la fachada `nb-suite`, vendorizada en `src-tauri/vendor/nb-shared` junto a `nb-protocol`,
`nb-capability` y `nb-backup` (todo Apache-2.0, regenerable con `node scripts/vendorizar-nb-shared.mjs <NB_Hub>`, que llama a
`scripts/shared-export.mjs --perfil copias` de NB Hub, y
comprobado por `verify.mjs`). Todo es opcional y degrada solo: sin NB Hub la aplicación funciona igual.

| Función | Dónde | Qué hace |
|---|---|---|
| Módulos removibles | `Cargo.toml` (`copias-nbbackup`, activada de fábrica) | `nb-suite` sin características ofrece buzón, Spotlight y agenda; `copias-nbbackup` añade `nb-backup` y el acceso al host de NB Hub (`hub`, solo para `backup_app_key`). NB Capital no compila `mesh`, `modelos`, `continuidad` ni `entrada`: no abre su propio nodo, no carga modelos (ADR-002) ni controla la entrada del sistema |
| Tablero (widget «Saldos») | `suite.rs` | Opt-in en Ajustes → NB Hub. Publica `nb.capital.json` en el buzón (`moneda`, `saldoTotal`, `cuentas[{nombre, saldo, moneda}]` hasta 8, `presupuestoMes {gastado, limite}` = gasto frente a ingresos del mes, `copia {ultima, frecuencia}`, `agenda`, `montosOcultos`). Con «Mostrar montos» apagado, o con los avisos discretos, no viaja ninguna cifra: solo nombres y la proporción del mes. Nunca números de cuenta, entidades ni movimientos. Se recalcula cada 2 s y solo se escribe si cambió |
| Órdenes | `suite::interpretar` | Acciones anunciadas: `abrir` (`{ruta}` solo vistas propias, p. ej. `nb-capital://cuentas/3`), `buscar` y `dictado` (`{texto}`). Sondeo cada 500 ms; lo no anunciado o inválido se descarta |
| NB Spotlight | `suite::buscar` | Responde a `nb.capital.consulta.json` con cuentas, metas, deudas, suscripciones y descripciones de movimientos; detalle sin montos si están ocultos |
| Agenda de Vida | `suite::agenda` | Vencimientos de los próximos 60 días (`agenda::proximos`) como eventos de día completo, UID `<tipo>-<origen>-<fecha>` |
| Dictado | `suite::borrador` + `EntradaRapida.svelte` | NB Hub transcribe con la ruta única de modelos y deja texto; NB Capital extrae tipo, monto y descripción (ES/EN/PT) y abre la entrada rápida prellenada. Nunca se guarda sin confirmar |
| Copias `.nbbackup` | `copia_cifrada.rs` | Con la clave de NB Capital (`backup_app_key`: `HKDF-SHA256` de la Llave Soberana para `nb.capital`, llavero del sistema, servicio `NB Backup App v1`, cuenta `nb.capital`) las copias automáticas pasan a `nb.capital-AAAAMMDDTHHMMSSZ.nbbackup` con `nb_backup::automatico` (frecuencia compartida, rotación de 5). NB Capital la pide a NB Hub antes de cada copia automática con `nb_suite::acceso::clave_app` (acceso mínimo que NB Hub deja en el llavero al vincular, característica `hub` de `nb-suite`) y la guarda en su cuenta propia; con ella el cifrado se activa solo, sin pedir la frase; la persona puede apagarlo u olvidar la clave. Respaldo manual sin NB Hub: escribir la frase una vez; NB Capital deriva la misma clave y no guarda la frase. Restaurar acepta `.nbbackup`: se descifra con la clave en la caché privada y se comprueba como un `.sqlite`; si la clave no la abre, se pide la frase solo para esa copia. NB Hub verifica y restaura estas copias con la frase |
| QR único | Ajustes → NB Hub | El teléfono se vincula una vez para toda la suite desde NB Hub. NB Capital pide `nb_suite::ambitos_de("nb.capital")`: `nb.hub/mesh.presence` y `nb.capital/balances.read` (solo lectura); NB Hub lo sirve desde la instantánea del buzón |
| Modelos compartidos | — | NB Capital no declara modelos (`ApplicationModelRequirements` vacío) |
| Señal de instalación | `presencia.rs` (`nb_suite::presencia`) | `nb-digital/apps/nb.capital.json` con el ejecutable, formato oficial de la suite; las señales de otras apps se leen con `nb_suite::presencia::leer_en`; ver [ADR-017](../adr/017-price-bridge.md) |
| Metas de ahorro para NB SelfCare | `presencia::metas_en` | Opt-in. `puentes/nb.capital/metas-v1.json`: `clave`, `titulo`, `porcentaje` y `fechaLimite` de cada meta activa, sin montos |
| Compras de NB Books | `puentes_entrada.rs` | Opt-in, solo si NB Books está instalado (presencia válida en `nb-digital/apps/`, su instantánea en el buzón o su carpeta de puentes); si no, el interruptor queda deshabilitado con explicación. Lee `puentes/nb.books/compras-v1.json` (`version` 1, `app` `nb.books`, `compras[{titulo, importe, decimales (2 si falta), moneda, fecha}]`; conversión entera, p. ej. 5.000.000 con 2 decimales = 50.000 COP) cada minuto y crea gastos en la categoría «Libros» (se crea si falta) de la primera cuenta en esa moneda o convertidos a la primera cuenta. Sin duplicados: huella `nb.books:<sha256>` en el movimiento (`source = hub`) |
| Compra de NB SelfCare | `puentes_entrada.rs` | Opt-in, solo con NB SelfCare instalado. Muestra en Ajustes → NB Hub, para el presupuesto de comida, el costo estimado de `puentes/nb.selfcare/compra-v1.json` (esquema 1, propietario `nb.selfcare`) junto a lo gastado este mes en «Mercado» (convertido si hay tasa). Solo lectura. NB Sound no publica nada que NB Capital consuma |
| Teléfono | `sincronizacion/` | NB Capital Mobile mantiene su enlace propio con el esquema compartido; converge al canal de datos de NB Mesh cuando NB Capital Mobile adopte el contrato 1.1 |
| Permisos | `autorizacion_hub.rs`, `capacidades_compartidas.rs` | Sin cambios: el único recurso compartido por el enlace local sigue siendo `backup.frequency` |

NB Cloud y NB Turbo siguen siendo exclusivos de NB Hub: el registro de capacidades rechaza sus identificadores.

