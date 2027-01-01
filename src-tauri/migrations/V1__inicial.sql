-- Esquema inicial de NB Capital.
--
-- Las tablas de datos de la persona son las mismas que las de NB Capital Mobile, con los
-- mismos nombres, tipos y codificaciones (fechas en texto ISO-8601, booleanos 0/1, dinero en
-- unidades menores enteras: centavos, nunca coma flotante): una copia del teléfono se lee
-- sin traducir nada (ADR-004). Las tablas propias del escritorio van al final.

CREATE TABLE "user_profiles" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "base_currency" TEXT NOT NULL DEFAULT 'COP', "country_code" TEXT NOT NULL DEFAULT 'CO', "payday_days_json" TEXT NOT NULL DEFAULT '[]', "emergency_months_goal" INTEGER NOT NULL DEFAULT 3, "avatar_path" TEXT NULL, "theme_mode" TEXT NOT NULL DEFAULT 'capital_boveda_esmeralda', "discreet_notifications" INTEGER NOT NULL DEFAULT 0 CHECK ("discreet_notifications" IN (0, 1)), "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "accounts" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "kind" TEXT NOT NULL, "institution" TEXT NULL, "currency" TEXT NOT NULL, "opening_balance_minor" INTEGER NOT NULL DEFAULT 0, "credit_limit_minor" INTEGER NULL, "statement_day" INTEGER NULL, "due_day" INTEGER NULL, "annual_rate_bp" INTEGER NULL, "handling_fee_minor" INTEGER NULL, "last_four" TEXT NULL, "include_in_net_worth" INTEGER NOT NULL DEFAULT 1 CHECK ("include_in_net_worth" IN (0, 1)), "archived" INTEGER NOT NULL DEFAULT 0 CHECK ("archived" IN (0, 1)), "sort_order" INTEGER NOT NULL DEFAULT 0, "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "categories" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "kind" TEXT NOT NULL, "parent_id" INTEGER NULL REFERENCES categories (id) ON DELETE SET NULL, "icon" TEXT NOT NULL DEFAULT 'otros', "system_key" TEXT NULL, "archived" INTEGER NOT NULL DEFAULT 0 CHECK ("archived" IN (0, 1)));
CREATE TABLE "pockets" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "kind" TEXT NOT NULL DEFAULT 'spending', "monthly_target_minor" INTEGER NOT NULL DEFAULT 0, "balance_minor" INTEGER NOT NULL DEFAULT 0, "icon" TEXT NOT NULL DEFAULT 'bolsillo', "rollover" INTEGER NOT NULL DEFAULT 1 CHECK ("rollover" IN (0, 1)), "archived" INTEGER NOT NULL DEFAULT 0 CHECK ("archived" IN (0, 1)), "sort_order" INTEGER NOT NULL DEFAULT 0, "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "payroll_rules" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "pocket_id" INTEGER NOT NULL REFERENCES pockets (id) ON DELETE CASCADE, "mode" TEXT NOT NULL, "value" INTEGER NOT NULL, "sort_order" INTEGER NOT NULL DEFAULT 0);
CREATE TABLE "import_batches" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "file_name" TEXT NOT NULL, "format" TEXT NOT NULL, "account_id" INTEGER NULL REFERENCES accounts (id) ON DELETE SET NULL, "rows_total" INTEGER NOT NULL DEFAULT 0, "rows_imported" INTEGER NOT NULL DEFAULT 0, "rows_duplicated" INTEGER NOT NULL DEFAULT 0, "imported_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "transactions" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "account_id" INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE, "kind" TEXT NOT NULL, "amount_minor" INTEGER NOT NULL, "currency" TEXT NOT NULL, "occurred_on" TEXT NOT NULL, "description" TEXT NOT NULL DEFAULT '', "merchant" TEXT NULL, "category_id" INTEGER NULL REFERENCES categories (id) ON DELETE SET NULL, "pocket_id" INTEGER NULL REFERENCES pockets (id) ON DELETE SET NULL, "counter_account_id" INTEGER NULL REFERENCES accounts (id) ON DELETE SET NULL, "transfer_group" TEXT NULL, "installments" INTEGER NOT NULL DEFAULT 1, "source" TEXT NOT NULL DEFAULT 'manual', "import_batch_id" INTEGER NULL REFERENCES import_batches (id) ON DELETE SET NULL, "fingerprint" TEXT NULL, "tax_document_id" TEXT NULL, "notes" TEXT NULL, "pending" INTEGER NOT NULL DEFAULT 0 CHECK ("pending" IN (0, 1)), "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "pocket_movements" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "pocket_id" INTEGER NOT NULL REFERENCES pockets (id) ON DELETE CASCADE, "amount_minor" INTEGER NOT NULL, "occurred_on" TEXT NOT NULL, "reason" TEXT NOT NULL, "transaction_id" INTEGER NULL REFERENCES transactions (id) ON DELETE SET NULL, "note" TEXT NULL);
CREATE TABLE "goals" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "title" TEXT NOT NULL, "story" TEXT NULL, "image_path" TEXT NULL, "target_minor" INTEGER NOT NULL, "currency" TEXT NOT NULL, "deadline_on" TEXT NULL, "pocket_id" INTEGER NULL REFERENCES pockets (id) ON DELETE SET NULL, "cadence" TEXT NOT NULL DEFAULT 'monthly', "board_x" REAL NOT NULL DEFAULT 0.0, "board_y" REAL NOT NULL DEFAULT 0.0, "achieved_at" TEXT NULL, "archived" INTEGER NOT NULL DEFAULT 0 CHECK ("archived" IN (0, 1)), "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "goal_milestones" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "goal_id" INTEGER NOT NULL REFERENCES goals (id) ON DELETE CASCADE, "title" TEXT NOT NULL, "amount_minor" INTEGER NOT NULL DEFAULT 0, "due_on" TEXT NULL, "done_at" TEXT NULL);
CREATE TABLE "wishes" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "title" TEXT NOT NULL, "price_minor" INTEGER NOT NULL, "currency" TEXT NOT NULL, "priority" INTEGER NOT NULL DEFAULT 2, "need_level" TEXT NOT NULL DEFAULT 'want', "pocket_id" INTEGER NULL REFERENCES pockets (id) ON DELETE SET NULL, "wanted_by" TEXT NULL, "bought_at" TEXT NULL, "discarded_at" TEXT NULL, "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "debts" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "lender" TEXT NULL, "kind" TEXT NOT NULL, "principal_minor" INTEGER NOT NULL, "balance_minor" INTEGER NOT NULL, "currency" TEXT NOT NULL, "annual_rate_bp" INTEGER NOT NULL DEFAULT 0, "min_payment_minor" INTEGER NOT NULL DEFAULT 0, "due_day" INTEGER NULL, "term_months" INTEGER NULL, "started_on" TEXT NOT NULL, "account_id" INTEGER NULL REFERENCES accounts (id) ON DELETE SET NULL, "closed_at" TEXT NULL, "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "debt_payments" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "debt_id" INTEGER NOT NULL REFERENCES debts (id) ON DELETE CASCADE, "amount_minor" INTEGER NOT NULL, "extra_minor" INTEGER NOT NULL DEFAULT 0, "interest_minor" INTEGER NOT NULL DEFAULT 0, "paid_on" TEXT NOT NULL, "transaction_id" INTEGER NULL REFERENCES transactions (id) ON DELETE SET NULL);
CREATE TABLE "term_deposits" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "institution" TEXT NOT NULL, "principal_minor" INTEGER NOT NULL, "currency" TEXT NOT NULL, "annual_rate_bp" INTEGER NOT NULL, "term_days" INTEGER NOT NULL, "withholding_bp" INTEGER NOT NULL DEFAULT 400, "opened_on" TEXT NOT NULL, "auto_renew" INTEGER NOT NULL DEFAULT 0 CHECK ("auto_renew" IN (0, 1)), "closed_at" TEXT NULL, "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "investments" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "symbol" TEXT NOT NULL, "name" TEXT NOT NULL, "kind" TEXT NOT NULL, "currency" TEXT NOT NULL, "last_price" REAL NULL, "last_price_at" TEXT NULL, "quote_online" INTEGER NOT NULL DEFAULT 0 CHECK ("quote_online" IN (0, 1)), "archived" INTEGER NOT NULL DEFAULT 0 CHECK ("archived" IN (0, 1)), "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "investment_trades" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "investment_id" INTEGER NOT NULL REFERENCES investments (id) ON DELETE CASCADE, "side" TEXT NOT NULL, "quantity" REAL NOT NULL, "price" REAL NOT NULL, "fee" REAL NOT NULL DEFAULT 0.0, "occurred_on" TEXT NOT NULL, "note" TEXT NULL);
CREATE TABLE "assets" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "kind" TEXT NOT NULL, "value_minor" INTEGER NOT NULL, "currency" TEXT NOT NULL, "acquired_on" TEXT NULL, "notes" TEXT NULL, "rented" INTEGER NOT NULL DEFAULT 0 CHECK ("rented" IN (0, 1)), "archived" INTEGER NOT NULL DEFAULT 0 CHECK ("archived" IN (0, 1)), "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "asset_entries" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "asset_id" INTEGER NOT NULL REFERENCES assets (id) ON DELETE CASCADE, "kind" TEXT NOT NULL, "amount_minor" INTEGER NOT NULL, "occurred_on" TEXT NOT NULL, "note" TEXT NULL);
CREATE TABLE "notebook_clients" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "phone" TEXT NULL, "notes" TEXT NULL, "archived" INTEGER NOT NULL DEFAULT 0 CHECK ("archived" IN (0, 1)), "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "notebook_deals" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "client_id" INTEGER NOT NULL REFERENCES notebook_clients (id) ON DELETE CASCADE, "kind" TEXT NOT NULL, "description" TEXT NOT NULL, "total_minor" INTEGER NOT NULL, "currency" TEXT NOT NULL, "interest_bp" INTEGER NOT NULL DEFAULT 0, "installments" INTEGER NOT NULL DEFAULT 1, "frequency_days" INTEGER NOT NULL DEFAULT 30, "start_on" TEXT NOT NULL, "closed_at" TEXT NULL, "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "notebook_payments" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "deal_id" INTEGER NOT NULL REFERENCES notebook_deals (id) ON DELETE CASCADE, "amount_minor" INTEGER NOT NULL, "paid_on" TEXT NOT NULL, "note" TEXT NULL);
CREATE TABLE "split_groups" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "currency" TEXT NOT NULL, "kind" TEXT NOT NULL DEFAULT 'trip', "closed_at" TEXT NULL, "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "split_members" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "group_id" INTEGER NOT NULL REFERENCES split_groups (id) ON DELETE CASCADE, "name" TEXT NOT NULL, "is_me" INTEGER NOT NULL DEFAULT 0 CHECK ("is_me" IN (0, 1)));
CREATE TABLE "split_expenses" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "group_id" INTEGER NOT NULL REFERENCES split_groups (id) ON DELETE CASCADE, "payer_id" INTEGER NOT NULL REFERENCES split_members (id) ON DELETE CASCADE, "description" TEXT NOT NULL, "amount_minor" INTEGER NOT NULL, "occurred_on" TEXT NOT NULL, "split_mode" TEXT NOT NULL DEFAULT 'equal');
CREATE TABLE "split_shares" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "expense_id" INTEGER NOT NULL REFERENCES split_expenses (id) ON DELETE CASCADE, "member_id" INTEGER NOT NULL REFERENCES split_members (id) ON DELETE CASCADE, "share_minor" INTEGER NOT NULL);
CREATE TABLE "subscriptions" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "amount_minor" INTEGER NOT NULL, "currency" TEXT NOT NULL, "cycle" TEXT NOT NULL, "next_charge_on" TEXT NOT NULL, "trial_ends_on" TEXT NULL, "account_id" INTEGER NULL REFERENCES accounts (id) ON DELETE SET NULL, "category_id" INTEGER NULL REFERENCES categories (id) ON DELETE SET NULL, "remind_days_before" INTEGER NOT NULL DEFAULT 3, "cancelled_on" TEXT NULL, "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "products" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "brand" TEXT NULL, "unit" TEXT NOT NULL, "barcode" TEXT NULL, "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "price_observations" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "product_id" INTEGER NOT NULL REFERENCES products (id) ON DELETE CASCADE, "store" TEXT NOT NULL, "price_minor" INTEGER NOT NULL, "currency" TEXT NOT NULL, "quantity" REAL NOT NULL, "observed_on" TEXT NOT NULL, "source" TEXT NOT NULL DEFAULT 'manual');
CREATE TABLE "exchange_rates" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "currency" TEXT NOT NULL, "base" TEXT NOT NULL, "rate" REAL NOT NULL, "as_of" TEXT NOT NULL, "source" TEXT NOT NULL DEFAULT 'manual');

CREATE INDEX idx_transactions_account_date ON transactions (account_id, occurred_on DESC);
CREATE INDEX idx_transactions_date ON transactions (occurred_on DESC);
CREATE INDEX idx_transactions_category ON transactions (category_id);
CREATE UNIQUE INDEX idx_transactions_fingerprint ON transactions (account_id, fingerprint) WHERE fingerprint IS NOT NULL;
CREATE INDEX idx_pocket_movements_pocket ON pocket_movements (pocket_id, occurred_on);
CREATE INDEX idx_debt_payments_debt ON debt_payments (debt_id, paid_on);
CREATE INDEX idx_investment_trades_inv ON investment_trades (investment_id, occurred_on);
CREATE INDEX idx_notebook_payments_deal ON notebook_payments (deal_id, paid_on);
CREATE INDEX idx_price_observations_product ON price_observations (product_id, observed_on DESC);
CREATE UNIQUE INDEX idx_exchange_rates_unique ON exchange_rates (currency, base, as_of);

-- Propias del escritorio ------------------------------------------------------

-- Preferencias de la aplicación (idioma, tema, avisos, política de red), cada una
-- como JSON. La interfaz solo escribe las claves que `preferencias.rs` admite.
CREATE TABLE "preferencias" (
    "clave" TEXT NOT NULL PRIMARY KEY,
    "valor" TEXT NOT NULL
) STRICT;

-- Metadatos de la instalación: cuándo se creó la base y con qué versión.
CREATE TABLE "instalacion" (
    "clave" TEXT NOT NULL PRIMARY KEY,
    "valor" TEXT NOT NULL
) STRICT;
INSERT INTO "instalacion" ("clave", "valor") VALUES ('creada', strftime('%Y-%m-%dT%H:%M:%S', 'now'));
INSERT INTO "instalacion" ("clave", "valor") VALUES ('id_instalacion', lower(hex(randomblob(16))));

-- Revisión de cada recurso compartido con NB Hub (ADR-015).
CREATE TABLE "esc_revision_de_recursos" (
  "recurso" TEXT NOT NULL PRIMARY KEY,
  "secuencia" INTEGER NOT NULL CHECK ("secuencia" >= 0)
);
INSERT INTO "esc_revision_de_recursos" ("recurso", "secuencia") VALUES ('copia_frecuencia', 0);
