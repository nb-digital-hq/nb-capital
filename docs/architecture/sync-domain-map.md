# Cobertura del dominio de sincronización

> **Estado:** Aplicable. Implementado en `sincronizacion/dominio-v1.json` y sus adaptadores en ambos propietarios.

El [sobre de transporte](sync-contract.md) no es una representación válida de cualquier fila SQLite. Esta matriz
parte de las 38 tablas compartidas del esquema de NB Capital y de las tablas exclusivas del escritorio. Define las
fronteras que comprueban los adaptadores.

## Agregados y referencias

Una identidad de registro del protocolo nunca es un entero autoincremental. Cada instalación mantiene la
correspondencia entre identidad estable y clave local. Las referencias a otro agregado usan identidades
estables y se resuelven antes de confirmar. Una referencia ausente no permite crear una fila incompleta.

| Tabla | Entidad | Referencias | Columnas locales | Clave natural |
|---|---|---|---|---|
| `user_profiles` | `perfil` | — | `avatar_path`, `created_at`, `discreet_notifications`, `theme_mode` | — |
| `accounts` | `cuenta` | — | `created_at` | (name, kind, currency) |
| `categories` | `categoria` | — | `parent_id` | (system_key); (name, kind) |
| `pockets` | `bolsillo` | — | `balance_minor`, `created_at` | (name) |
| `payroll_rules` | `regla_nomina` | `pocket_id`→`pockets` | — | — |
| `transactions` | `movimiento` | `account_id`→`accounts`, `category_id`→`categories`, `pocket_id`→`pockets`, `counter_account_id`→`accounts` | `created_at`, `import_batch_id` | (account_id, fingerprint) |
| `pocket_movements` | `movimiento_bolsillo` | `pocket_id`→`pockets`, `transaction_id`→`transactions` | — | — |
| `goals` | `meta` | `pocket_id`→`pockets` | `board_x`, `board_y`, `created_at`, `image_path` | — |
| `goal_milestones` | `hito` | `goal_id`→`goals` | — | — |
| `wishes` | `deseo` | `pocket_id`→`pockets` | `created_at` | — |
| `debts` | `deuda` | `account_id`→`accounts` | `created_at` | — |
| `debt_payments` | `abono_deuda` | `debt_id`→`debts`, `transaction_id`→`transactions` | — | — |
| `term_deposits` | `cdt` | — | `created_at` | — |
| `investments` | `inversion` | — | `created_at` | (symbol, kind) |
| `investment_trades` | `operacion_inversion` | `investment_id`→`investments` | — | — |
| `assets` | `activo` | — | `created_at` | — |
| `asset_entries` | `registro_activo` | `asset_id`→`assets` | — | — |
| `notebook_clients` | `cliente` | — | `created_at` | — |
| `notebook_deals` | `acuerdo` | `client_id`→`notebook_clients` | `created_at` | — |
| `notebook_payments` | `abono` | `deal_id`→`notebook_deals` | — | — |
| `split_groups` | `grupo` | — | `created_at` | — |
| `split_members` | `integrante` | `group_id`→`split_groups` | — | — |
| `split_expenses` | `gasto_grupal` | `group_id`→`split_groups`, `payer_id`→`split_members` | — | — |
| `split_shares` | `parte` | `expense_id`→`split_expenses`, `member_id`→`split_members` | — | — |
| `subscriptions` | `suscripcion` | `account_id`→`accounts`, `category_id`→`categories` | `created_at` | — |
| `products` | `producto` | — | `created_at` | (barcode); (name, brand, unit) |
| `price_observations` | `precio` | `product_id`→`products` | — | — |
| `exchange_rates` | `tasa` | — | — | (currency, base, as_of) |
| `future_decisions` | `decision_futura` | `debt_id`→`debts` | `created_at` | — |
| `future_assumptions` | `supuestos_futuro` | — | — | — |
| `month_closes` | `cierre_mes` | — | — | (month) |
| `finding_reviews` | `aviso_revisado` | — | — | (fingerprint) |
| `shop_profiles` | `negocio` | `account_id`→`accounts` | — | — |
| `shop_products` | `articulo` | — | `created_at` | (name, currency) |
| `shop_stock_entries` | `entrada_mercancia` | `product_id`→`shop_products` | — | — |
| `shop_sales` | `venta` | `client_id`→`notebook_clients`, `deal_id`→`notebook_deals`, `transaction_id`→`transactions` | — | — |
| `shop_sale_items` | `articulo_vendido` | `sale_id`→`shop_sales`, `product_id`→`shop_products` | — | — |
| `shop_day_closes` | `caja_dia` | — | — | (day) |

Exclusivas del escritorio, nunca se envían: `import_batches`, `preferencias`, `instalacion`, `esc_revision_de_recursos`.

Los nombres de tabla y columna que llegan a SQL salen siempre de la especificación local, nunca del par; no existe
una entidad genérica. La tabla se genera con `scripts/generar-sincronizacion.mjs` desde `dominio-v1.json`.

## Dinero y proyecciones

Los montos viajan como enteros de centésimas (`*_minor`) y las tasas en puntos básicos (`*_bp`); las cantidades y
los precios por unidad de las inversiones, en decimal fijo de ocho cifras (`*_e8`). Nunca como texto con formato ni
coma flotante. Los saldos de cuentas y bolsillos (`balance_minor`) son proyecciones: cada equipo los
recalcula desde movimientos, saldos iniciales y traslados, y no se suman ni se sustituyen por el valor del otro
equipo. Lo mismo vale para el saldo de deudas tras sus pagos y para el saldo de El Cuaderno tras sus abonos.

La clave natural `(account_id, fingerprint)` de `transactions` impide que un mismo extracto importado en los dos
equipos produzca movimientos duplicados. Una transferencia son dos movimientos unidos por `transfer_group`; se
aplican juntos o no se aplican.

Las imágenes de metas, la foto de perfil y la posición en el tablero son locales: el otro equipo conserva las suyas.

## Atomicidad, conflictos y restauración

Una escritura local confirma registro, identidad y operación pendiente en una misma transacción de escritura.
La recepción confirma validación, aplicación, revisión y recibo idempotente conjuntamente. Repetir la misma
operación devuelve su recibo; reutilizar su identidad con otro contenido se rechaza. La revisión base impide
reemplazar silenciosamente una edición concurrente; las dos propuestas se conservan para resolverlas.

Una baja conserva su identidad y revisión hasta que los pares autorizados puedan reconciliarla. La ausencia de
una fila en una página o copia no equivale a una baja. Una restauración conserva la autoridad del llavero,
conserva cambios sin confirmar y cambia la época de reconciliación: no reutiliza un cursor antiguo para borrar
ediciones posteriores. La primera unión de dos instalaciones con historial requiere una elección explícita
antes de sustituir datos del perfil o resolver conflictos. Los relojes de los equipos no eligen un ganador.
