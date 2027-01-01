-- Generado por scripts/generar-sincronizacion.mjs. No se edita a mano.
-- Asigna identidades nuevas a una base del esquema 1 restaurada o migrada al 2.

-- user_profiles (perfil)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'user_profiles', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "user_profiles";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'perfil', registro, 1 FROM sc_sync_identidades WHERE tabla = 'user_profiles';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "user_profiles" f JOIN sc_sync_identidades i
    ON i.tabla = 'user_profiles' AND i.clave = CAST(f."id" AS TEXT);

-- accounts (cuenta)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'accounts', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "accounts";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'cuenta', registro, 1 FROM sc_sync_identidades WHERE tabla = 'accounts';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "accounts" f JOIN sc_sync_identidades i
    ON i.tabla = 'accounts' AND i.clave = CAST(f."id" AS TEXT);

-- categories (categoria)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'categories', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "categories";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'categoria', registro, 1 FROM sc_sync_identidades WHERE tabla = 'categories';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "categories" f JOIN sc_sync_identidades i
    ON i.tabla = 'categories' AND i.clave = CAST(f."id" AS TEXT);

-- pockets (bolsillo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'pockets', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "pockets";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'bolsillo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'pockets';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "pockets" f JOIN sc_sync_identidades i
    ON i.tabla = 'pockets' AND i.clave = CAST(f."id" AS TEXT);

-- payroll_rules (regla_nomina)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'payroll_rules', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "payroll_rules";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'regla_nomina', registro, 1 FROM sc_sync_identidades WHERE tabla = 'payroll_rules';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "payroll_rules" f JOIN sc_sync_identidades i
    ON i.tabla = 'payroll_rules' AND i.clave = CAST(f."id" AS TEXT);

-- transactions (movimiento)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'transactions', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "transactions";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'movimiento', registro, 1 FROM sc_sync_identidades WHERE tabla = 'transactions';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "transactions" f JOIN sc_sync_identidades i
    ON i.tabla = 'transactions' AND i.clave = CAST(f."id" AS TEXT);

-- pocket_movements (movimiento_bolsillo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'pocket_movements', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "pocket_movements";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'movimiento_bolsillo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'pocket_movements';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "pocket_movements" f JOIN sc_sync_identidades i
    ON i.tabla = 'pocket_movements' AND i.clave = CAST(f."id" AS TEXT);

-- goals (meta)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'goals', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "goals";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'meta', registro, 1 FROM sc_sync_identidades WHERE tabla = 'goals';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "goals" f JOIN sc_sync_identidades i
    ON i.tabla = 'goals' AND i.clave = CAST(f."id" AS TEXT);

-- goal_milestones (hito)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'goal_milestones', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "goal_milestones";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'hito', registro, 1 FROM sc_sync_identidades WHERE tabla = 'goal_milestones';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "goal_milestones" f JOIN sc_sync_identidades i
    ON i.tabla = 'goal_milestones' AND i.clave = CAST(f."id" AS TEXT);

-- wishes (deseo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'wishes', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "wishes";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'deseo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'wishes';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "wishes" f JOIN sc_sync_identidades i
    ON i.tabla = 'wishes' AND i.clave = CAST(f."id" AS TEXT);

-- debts (deuda)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'debts', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "debts";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'deuda', registro, 1 FROM sc_sync_identidades WHERE tabla = 'debts';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "debts" f JOIN sc_sync_identidades i
    ON i.tabla = 'debts' AND i.clave = CAST(f."id" AS TEXT);

-- debt_payments (abono_deuda)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'debt_payments', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "debt_payments";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'abono_deuda', registro, 1 FROM sc_sync_identidades WHERE tabla = 'debt_payments';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "debt_payments" f JOIN sc_sync_identidades i
    ON i.tabla = 'debt_payments' AND i.clave = CAST(f."id" AS TEXT);

-- term_deposits (cdt)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'term_deposits', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "term_deposits";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'cdt', registro, 1 FROM sc_sync_identidades WHERE tabla = 'term_deposits';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "term_deposits" f JOIN sc_sync_identidades i
    ON i.tabla = 'term_deposits' AND i.clave = CAST(f."id" AS TEXT);

-- investments (inversion)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'investments', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "investments";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'inversion', registro, 1 FROM sc_sync_identidades WHERE tabla = 'investments';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "investments" f JOIN sc_sync_identidades i
    ON i.tabla = 'investments' AND i.clave = CAST(f."id" AS TEXT);

-- investment_trades (operacion_inversion)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'investment_trades', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "investment_trades";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'operacion_inversion', registro, 1 FROM sc_sync_identidades WHERE tabla = 'investment_trades';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "investment_trades" f JOIN sc_sync_identidades i
    ON i.tabla = 'investment_trades' AND i.clave = CAST(f."id" AS TEXT);

-- assets (activo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'assets', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "assets";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'activo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'assets';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "assets" f JOIN sc_sync_identidades i
    ON i.tabla = 'assets' AND i.clave = CAST(f."id" AS TEXT);

-- asset_entries (registro_activo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'asset_entries', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "asset_entries";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'registro_activo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'asset_entries';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "asset_entries" f JOIN sc_sync_identidades i
    ON i.tabla = 'asset_entries' AND i.clave = CAST(f."id" AS TEXT);

-- notebook_clients (cliente)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'notebook_clients', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "notebook_clients";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'cliente', registro, 1 FROM sc_sync_identidades WHERE tabla = 'notebook_clients';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "notebook_clients" f JOIN sc_sync_identidades i
    ON i.tabla = 'notebook_clients' AND i.clave = CAST(f."id" AS TEXT);

-- notebook_deals (acuerdo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'notebook_deals', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "notebook_deals";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'acuerdo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'notebook_deals';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "notebook_deals" f JOIN sc_sync_identidades i
    ON i.tabla = 'notebook_deals' AND i.clave = CAST(f."id" AS TEXT);

-- notebook_payments (abono)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'notebook_payments', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "notebook_payments";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'abono', registro, 1 FROM sc_sync_identidades WHERE tabla = 'notebook_payments';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "notebook_payments" f JOIN sc_sync_identidades i
    ON i.tabla = 'notebook_payments' AND i.clave = CAST(f."id" AS TEXT);

-- split_groups (grupo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'split_groups', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "split_groups";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'grupo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'split_groups';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "split_groups" f JOIN sc_sync_identidades i
    ON i.tabla = 'split_groups' AND i.clave = CAST(f."id" AS TEXT);

-- split_members (integrante)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'split_members', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "split_members";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'integrante', registro, 1 FROM sc_sync_identidades WHERE tabla = 'split_members';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "split_members" f JOIN sc_sync_identidades i
    ON i.tabla = 'split_members' AND i.clave = CAST(f."id" AS TEXT);

-- split_expenses (gasto_grupal)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'split_expenses', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "split_expenses";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'gasto_grupal', registro, 1 FROM sc_sync_identidades WHERE tabla = 'split_expenses';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "split_expenses" f JOIN sc_sync_identidades i
    ON i.tabla = 'split_expenses' AND i.clave = CAST(f."id" AS TEXT);

-- split_shares (parte)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'split_shares', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "split_shares";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'parte', registro, 1 FROM sc_sync_identidades WHERE tabla = 'split_shares';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "split_shares" f JOIN sc_sync_identidades i
    ON i.tabla = 'split_shares' AND i.clave = CAST(f."id" AS TEXT);

-- subscriptions (suscripcion)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'subscriptions', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "subscriptions";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'suscripcion', registro, 1 FROM sc_sync_identidades WHERE tabla = 'subscriptions';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "subscriptions" f JOIN sc_sync_identidades i
    ON i.tabla = 'subscriptions' AND i.clave = CAST(f."id" AS TEXT);

-- products (producto)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'products', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "products";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'producto', registro, 1 FROM sc_sync_identidades WHERE tabla = 'products';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "products" f JOIN sc_sync_identidades i
    ON i.tabla = 'products' AND i.clave = CAST(f."id" AS TEXT);

-- price_observations (precio)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'price_observations', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "price_observations";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'precio', registro, 1 FROM sc_sync_identidades WHERE tabla = 'price_observations';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "price_observations" f JOIN sc_sync_identidades i
    ON i.tabla = 'price_observations' AND i.clave = CAST(f."id" AS TEXT);

-- exchange_rates (tasa)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'exchange_rates', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "exchange_rates";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'tasa', registro, 1 FROM sc_sync_identidades WHERE tabla = 'exchange_rates';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "exchange_rates" f JOIN sc_sync_identidades i
    ON i.tabla = 'exchange_rates' AND i.clave = CAST(f."id" AS TEXT);
