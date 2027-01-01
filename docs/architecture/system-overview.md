# Visión del sistema

> **Estado:** Aplicable.

La interfaz estática Svelte accede a Rust mediante `src/lib/core/ipc/`. `comandos.rs` valida el acceso y delega las
operaciones de dominio a un hilo de bloqueo. `Estado` comparte la base, rutas, política de red y servicio de avisos.

| Módulo | Responsabilidad |
|---|---|
| `perfil`, `categorias`, `panel`, `agenda` | Perfil y bienvenida, categorías, panel, inflación personal, resumen anual y vencimientos |
| `cuentas`, `movimientos`, `dinero` | Cuentas, tarjetas, CDT, movimientos, transferencias, filtros y redondeo de dinero |
| `importador`, `recibos`, `pdf` | Extractos CSV/OFX/PDF, QR DIAN, fugas, duplicados, recibos de El Cuaderno en PDF |
| `bolsillos`, `metas`, `deseos` | Sobres, reparto de nómina y sugerencias; tablero de metas e hitos; semáforo de deseos |
| `deudas`, `laboratorio` | Pagos, bola de nieve y avalancha, abono extra; amortización, interés compuesto, CDT y tasas de cambio |
| `inversiones`, `activos` | Operaciones, costo promedio, ganancias, cotizaciones con permiso; inmuebles y arriendos |
| `cuaderno`, `grupos` | Préstamos y ventas a cuotas; gastos compartidos y transferencias mínimas |
| `suscripciones`, `mercado`, `productos` | Radar, detección de cobros repetidos, comparador por precio unitario e historial |
| `ordenes` | Comandos de dominio generados desde las firmas de Rust (`scripts/generar-ordenes.mjs`) |
| `enlace_hub`, `autorizacion_hub`, `frecuencia_compartida`, `capacidades_compartidas` | Enlace local con NB Hub (ADR-015) |
| `db`, `copia`, `paths`, `imagenes` | Persistencia, migraciones, recuperación, aislamiento e imágenes locales |
| `net`, `telemetry` | Puerta de red y registros redactados |
| `avisos`, `bandeja`, `ventana`, `cortafuegos` | Integración con el escritorio |
| `sincronizacion` | Enlace con NB Capital Mobile por la red local |

No hay cuenta, nube, agregador bancario ni conexión con brókers. La infraestructura TLS del [enlace local](sync-contract.md) se valida por separado de la aplicación de registros. La [integración de Hub](hub.md)
administra binarios firmados; no comparte los registros personales.
