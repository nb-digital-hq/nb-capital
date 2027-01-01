-- Generado por scripts/generar-sincronizacion.mjs. No se edita a mano.
-- Esquema 9 de NB Capital, idéntico en escritorio y Capital Mobile (ADR-014).
-- No modifica tablas del esquema 1: añade identidades estables, revisiones, diario de
-- cambios, recibos y conflictos. Los disparadores capturan cada escritura en su misma
-- transacción; al aplicar un cambio remoto el propietario marca sc_sync_control.

CREATE TABLE sc_sync_contexto (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    epoca TEXT NOT NULL CHECK (length(epoca) = 32 AND epoca NOT GLOB '*[^0-9a-f]*')
);
INSERT INTO sc_sync_contexto (id, epoca) VALUES (1, lower(hex(randomblob(16))));
CREATE TABLE sc_sync_control (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    aplicando INTEGER NOT NULL DEFAULT 0 CHECK (aplicando IN (0, 1)),
    origen TEXT NULL CHECK (origen IS NULL OR (length(origen) = 32 AND origen NOT GLOB '*[^0-9a-f]*')),
    registro TEXT NULL CHECK (registro IS NULL OR (length(registro) = 32 AND registro NOT GLOB '*[^0-9a-f]*'))
);
INSERT INTO sc_sync_control (id, aplicando, origen, registro) VALUES (1, 0, NULL, NULL);
CREATE TABLE sc_sync_revisiones (
    entidad TEXT NOT NULL CHECK (length(entidad) BETWEEN 1 AND 32),
    registro TEXT NOT NULL CHECK (length(registro) = 32 AND registro NOT GLOB '*[^0-9a-f]*'),
    revision INTEGER NOT NULL CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9007199254740991),
    PRIMARY KEY (entidad, registro)
);
CREATE TABLE sc_sync_identidades (
    tabla TEXT NOT NULL,
    clave TEXT NOT NULL,
    registro TEXT NOT NULL UNIQUE CHECK (length(registro) = 32 AND registro NOT GLOB '*[^0-9a-f]*'),
    compartida INTEGER NOT NULL DEFAULT 0 CHECK (compartida BETWEEN 0 AND 9007199254740991),
    eliminado INTEGER NOT NULL DEFAULT 0 CHECK (eliminado IN (0, 1)),
    en_conflicto INTEGER NOT NULL DEFAULT 0 CHECK (en_conflicto IN (0, 1)),
    PRIMARY KEY (tabla, clave)
);
CREATE TABLE sc_sync_diario (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    registro TEXT NOT NULL UNIQUE REFERENCES sc_sync_identidades (registro) ON UPDATE CASCADE,
    origen TEXT NULL
);
CREATE TABLE sc_sync_recibos (
    nodo TEXT NOT NULL CHECK (length(nodo) = 32 AND nodo NOT GLOB '*[^0-9a-f]*'),
    operacion TEXT NOT NULL CHECK (length(operacion) = 32 AND operacion NOT GLOB '*[^0-9a-f]*'),
    epoca TEXT NOT NULL CHECK (length(epoca) = 32 AND epoca NOT GLOB '*[^0-9a-f]*'),
    huella BLOB NOT NULL CHECK (typeof(huella) = 'blob' AND length(huella) = 32),
    resultado TEXT NOT NULL CHECK (resultado IN ('aplicado', 'conflicto')),
    revision INTEGER NOT NULL CHECK (typeof(revision) = 'integer' AND revision BETWEEN 0 AND 9007199254740991),
    PRIMARY KEY (nodo, operacion)
);
CREATE TABLE sc_sync_conflictos (
    nodo TEXT NOT NULL,
    operacion TEXT NOT NULL,
    actual TEXT CHECK (actual IS NULL OR (json_valid(actual) AND json_type(actual) = 'object'
        AND length(CAST(actual AS BLOB)) <= 65536)),
    propuesta TEXT NOT NULL CHECK (json_valid(propuesta) AND json_type(propuesta) = 'object'
        AND length(CAST(propuesta AS BLOB)) <= 69632),
    PRIMARY KEY (nodo, operacion),
    FOREIGN KEY (nodo, operacion) REFERENCES sc_sync_recibos(nodo, operacion) ON DELETE RESTRICT
);
CREATE TABLE sc_sync_pares (
    nodo TEXT NOT NULL PRIMARY KEY CHECK (length(nodo) = 32 AND nodo NOT GLOB '*[^0-9a-f]*'),
    epoca TEXT NULL,
    cursor INTEGER NOT NULL DEFAULT 0 CHECK (cursor >= 0),
    ultima TEXT NULL
);

-- user_profiles (perfil)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'user_profiles', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "user_profiles";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'perfil', registro, 1 FROM sc_sync_identidades WHERE tabla = 'user_profiles';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "user_profiles" f JOIN sc_sync_identidades i
    ON i.tabla = 'user_profiles' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_user_profiles_ai AFTER INSERT ON "user_profiles" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('user_profiles', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'user_profiles' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'perfil', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'user_profiles' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'user_profiles' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'user_profiles' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_user_profiles_au AFTER UPDATE OF "name", "base_currency", "country_code", "payday_days_json", "emergency_months_goal" ON "user_profiles" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'user_profiles' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'perfil', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'user_profiles' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'user_profiles' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'user_profiles' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_user_profiles_ad AFTER DELETE ON "user_profiles" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'user_profiles' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'user_profiles' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'perfil', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'user_profiles' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'user_profiles' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'user_profiles' AND clave = CAST(OLD."id" AS TEXT);
END;

-- accounts (cuenta)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'accounts', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "accounts";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'cuenta', registro, 1 FROM sc_sync_identidades WHERE tabla = 'accounts';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "accounts" f JOIN sc_sync_identidades i
    ON i.tabla = 'accounts' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_accounts_ai AFTER INSERT ON "accounts" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('accounts', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'accounts' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cuenta', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'accounts' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'accounts' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'accounts' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_accounts_au AFTER UPDATE OF "name", "kind", "institution", "currency", "opening_balance_minor", "credit_limit_minor", "statement_day", "due_day", "annual_rate_bp", "handling_fee_minor", "last_four", "include_in_net_worth", "archived", "sort_order" ON "accounts" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'accounts' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cuenta', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'accounts' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'accounts' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'accounts' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_accounts_ad AFTER DELETE ON "accounts" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'accounts' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'accounts' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cuenta', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'accounts' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'accounts' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'accounts' AND clave = CAST(OLD."id" AS TEXT);
END;

-- categories (categoria)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'categories', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "categories";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'categoria', registro, 1 FROM sc_sync_identidades WHERE tabla = 'categories';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "categories" f JOIN sc_sync_identidades i
    ON i.tabla = 'categories' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_categories_ai AFTER INSERT ON "categories" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('categories', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'categories' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'categoria', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'categories' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'categories' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'categories' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_categories_au AFTER UPDATE OF "name", "kind", "icon", "system_key", "archived" ON "categories" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'categories' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'categoria', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'categories' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'categories' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'categories' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_categories_ad AFTER DELETE ON "categories" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'categories' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'categories' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'categoria', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'categories' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'categories' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'categories' AND clave = CAST(OLD."id" AS TEXT);
END;

-- pockets (bolsillo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'pockets', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "pockets";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'bolsillo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'pockets';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "pockets" f JOIN sc_sync_identidades i
    ON i.tabla = 'pockets' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_pockets_ai AFTER INSERT ON "pockets" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('pockets', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'pockets' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'bolsillo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'pockets' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'pockets' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'pockets' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_pockets_au AFTER UPDATE OF "name", "kind", "monthly_target_minor", "icon", "rollover", "archived", "sort_order" ON "pockets" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'pockets' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'bolsillo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'pockets' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'pockets' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'pockets' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_pockets_ad AFTER DELETE ON "pockets" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'pockets' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'pockets' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'bolsillo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'pockets' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'pockets' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'pockets' AND clave = CAST(OLD."id" AS TEXT);
END;

-- payroll_rules (regla_nomina)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'payroll_rules', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "payroll_rules";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'regla_nomina', registro, 1 FROM sc_sync_identidades WHERE tabla = 'payroll_rules';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "payroll_rules" f JOIN sc_sync_identidades i
    ON i.tabla = 'payroll_rules' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_payroll_rules_ai AFTER INSERT ON "payroll_rules" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('payroll_rules', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'payroll_rules' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'regla_nomina', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'payroll_rules' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'payroll_rules' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'payroll_rules' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_payroll_rules_au AFTER UPDATE OF "pocket_id", "mode", "value", "sort_order" ON "payroll_rules" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'payroll_rules' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'regla_nomina', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'payroll_rules' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'payroll_rules' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'payroll_rules' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_payroll_rules_ad AFTER DELETE ON "payroll_rules" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'payroll_rules' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'payroll_rules' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'regla_nomina', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'payroll_rules' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'payroll_rules' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'payroll_rules' AND clave = CAST(OLD."id" AS TEXT);
END;

-- transactions (movimiento)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'transactions', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "transactions";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'movimiento', registro, 1 FROM sc_sync_identidades WHERE tabla = 'transactions';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "transactions" f JOIN sc_sync_identidades i
    ON i.tabla = 'transactions' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_transactions_ai AFTER INSERT ON "transactions" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('transactions', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'transactions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'movimiento', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'transactions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'transactions' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'transactions' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_transactions_au AFTER UPDATE OF "account_id", "kind", "amount_minor", "currency", "occurred_on", "description", "merchant", "category_id", "pocket_id", "counter_account_id", "transfer_group", "installments", "source", "fingerprint", "tax_document_id", "notes", "pending" ON "transactions" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'transactions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'movimiento', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'transactions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'transactions' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'transactions' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_transactions_ad AFTER DELETE ON "transactions" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'transactions' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'transactions' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'movimiento', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'transactions' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'transactions' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'transactions' AND clave = CAST(OLD."id" AS TEXT);
END;

-- pocket_movements (movimiento_bolsillo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'pocket_movements', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "pocket_movements";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'movimiento_bolsillo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'pocket_movements';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "pocket_movements" f JOIN sc_sync_identidades i
    ON i.tabla = 'pocket_movements' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_pocket_movements_ai AFTER INSERT ON "pocket_movements" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('pocket_movements', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'pocket_movements' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'movimiento_bolsillo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'pocket_movements' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'pocket_movements' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'pocket_movements' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_pocket_movements_au AFTER UPDATE OF "pocket_id", "amount_minor", "occurred_on", "reason", "transaction_id", "note" ON "pocket_movements" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'pocket_movements' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'movimiento_bolsillo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'pocket_movements' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'pocket_movements' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'pocket_movements' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_pocket_movements_ad AFTER DELETE ON "pocket_movements" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'pocket_movements' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'pocket_movements' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'movimiento_bolsillo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'pocket_movements' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'pocket_movements' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'pocket_movements' AND clave = CAST(OLD."id" AS TEXT);
END;

-- goals (meta)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'goals', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "goals";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'meta', registro, 1 FROM sc_sync_identidades WHERE tabla = 'goals';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "goals" f JOIN sc_sync_identidades i
    ON i.tabla = 'goals' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_goals_ai AFTER INSERT ON "goals" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('goals', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'goals' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'meta', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'goals' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'goals' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'goals' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_goals_au AFTER UPDATE OF "title", "story", "target_minor", "currency", "deadline_on", "pocket_id", "cadence", "achieved_at", "archived" ON "goals" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'goals' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'meta', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'goals' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'goals' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'goals' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_goals_ad AFTER DELETE ON "goals" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'goals' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'goals' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'meta', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'goals' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'goals' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'goals' AND clave = CAST(OLD."id" AS TEXT);
END;

-- goal_milestones (hito)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'goal_milestones', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "goal_milestones";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'hito', registro, 1 FROM sc_sync_identidades WHERE tabla = 'goal_milestones';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "goal_milestones" f JOIN sc_sync_identidades i
    ON i.tabla = 'goal_milestones' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_goal_milestones_ai AFTER INSERT ON "goal_milestones" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('goal_milestones', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'goal_milestones' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'hito', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'goal_milestones' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'goal_milestones' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'goal_milestones' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_goal_milestones_au AFTER UPDATE OF "goal_id", "title", "amount_minor", "due_on", "done_at" ON "goal_milestones" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'goal_milestones' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'hito', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'goal_milestones' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'goal_milestones' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'goal_milestones' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_goal_milestones_ad AFTER DELETE ON "goal_milestones" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'goal_milestones' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'goal_milestones' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'hito', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'goal_milestones' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'goal_milestones' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'goal_milestones' AND clave = CAST(OLD."id" AS TEXT);
END;

-- wishes (deseo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'wishes', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "wishes";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'deseo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'wishes';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "wishes" f JOIN sc_sync_identidades i
    ON i.tabla = 'wishes' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_wishes_ai AFTER INSERT ON "wishes" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('wishes', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'wishes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'deseo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'wishes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'wishes' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'wishes' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_wishes_au AFTER UPDATE OF "title", "price_minor", "currency", "priority", "need_level", "pocket_id", "wanted_by", "bought_at", "discarded_at" ON "wishes" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'wishes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'deseo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'wishes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'wishes' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'wishes' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_wishes_ad AFTER DELETE ON "wishes" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'wishes' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'wishes' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'deseo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'wishes' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'wishes' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'wishes' AND clave = CAST(OLD."id" AS TEXT);
END;

-- debts (deuda)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'debts', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "debts";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'deuda', registro, 1 FROM sc_sync_identidades WHERE tabla = 'debts';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "debts" f JOIN sc_sync_identidades i
    ON i.tabla = 'debts' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_debts_ai AFTER INSERT ON "debts" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('debts', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'debts' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'deuda', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'debts' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'debts' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'debts' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_debts_au AFTER UPDATE OF "name", "lender", "kind", "principal_minor", "balance_minor", "currency", "annual_rate_bp", "min_payment_minor", "due_day", "term_months", "started_on", "account_id", "closed_at" ON "debts" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'debts' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'deuda', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'debts' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'debts' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'debts' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_debts_ad AFTER DELETE ON "debts" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'debts' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'debts' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'deuda', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'debts' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'debts' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'debts' AND clave = CAST(OLD."id" AS TEXT);
END;

-- debt_payments (abono_deuda)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'debt_payments', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "debt_payments";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'abono_deuda', registro, 1 FROM sc_sync_identidades WHERE tabla = 'debt_payments';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "debt_payments" f JOIN sc_sync_identidades i
    ON i.tabla = 'debt_payments' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_debt_payments_ai AFTER INSERT ON "debt_payments" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('debt_payments', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'debt_payments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'abono_deuda', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'debt_payments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'debt_payments' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'debt_payments' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_debt_payments_au AFTER UPDATE OF "debt_id", "amount_minor", "extra_minor", "interest_minor", "paid_on", "transaction_id" ON "debt_payments" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'debt_payments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'abono_deuda', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'debt_payments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'debt_payments' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'debt_payments' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_debt_payments_ad AFTER DELETE ON "debt_payments" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'debt_payments' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'debt_payments' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'abono_deuda', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'debt_payments' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'debt_payments' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'debt_payments' AND clave = CAST(OLD."id" AS TEXT);
END;

-- term_deposits (cdt)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'term_deposits', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "term_deposits";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'cdt', registro, 1 FROM sc_sync_identidades WHERE tabla = 'term_deposits';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "term_deposits" f JOIN sc_sync_identidades i
    ON i.tabla = 'term_deposits' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_term_deposits_ai AFTER INSERT ON "term_deposits" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('term_deposits', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'term_deposits' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cdt', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'term_deposits' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'term_deposits' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'term_deposits' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_term_deposits_au AFTER UPDATE OF "institution", "principal_minor", "currency", "annual_rate_bp", "term_days", "withholding_bp", "opened_on", "auto_renew", "closed_at" ON "term_deposits" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'term_deposits' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cdt', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'term_deposits' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'term_deposits' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'term_deposits' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_term_deposits_ad AFTER DELETE ON "term_deposits" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'term_deposits' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'term_deposits' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cdt', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'term_deposits' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'term_deposits' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'term_deposits' AND clave = CAST(OLD."id" AS TEXT);
END;

-- investments (inversion)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'investments', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "investments";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'inversion', registro, 1 FROM sc_sync_identidades WHERE tabla = 'investments';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "investments" f JOIN sc_sync_identidades i
    ON i.tabla = 'investments' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_investments_ai AFTER INSERT ON "investments" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('investments', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'investments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'inversion', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'investments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'investments' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'investments' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_investments_au AFTER UPDATE OF "symbol", "name", "kind", "currency", "last_price", "last_price_at", "quote_online", "archived" ON "investments" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'investments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'inversion', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'investments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'investments' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'investments' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_investments_ad AFTER DELETE ON "investments" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'investments' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'investments' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'inversion', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'investments' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'investments' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'investments' AND clave = CAST(OLD."id" AS TEXT);
END;

-- investment_trades (operacion_inversion)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'investment_trades', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "investment_trades";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'operacion_inversion', registro, 1 FROM sc_sync_identidades WHERE tabla = 'investment_trades';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "investment_trades" f JOIN sc_sync_identidades i
    ON i.tabla = 'investment_trades' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_investment_trades_ai AFTER INSERT ON "investment_trades" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('investment_trades', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'investment_trades' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'operacion_inversion', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'investment_trades' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'investment_trades' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'investment_trades' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_investment_trades_au AFTER UPDATE OF "investment_id", "side", "quantity", "price", "fee", "occurred_on", "note" ON "investment_trades" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'investment_trades' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'operacion_inversion', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'investment_trades' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'investment_trades' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'investment_trades' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_investment_trades_ad AFTER DELETE ON "investment_trades" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'investment_trades' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'investment_trades' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'operacion_inversion', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'investment_trades' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'investment_trades' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'investment_trades' AND clave = CAST(OLD."id" AS TEXT);
END;

-- assets (activo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'assets', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "assets";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'activo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'assets';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "assets" f JOIN sc_sync_identidades i
    ON i.tabla = 'assets' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_assets_ai AFTER INSERT ON "assets" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('assets', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'assets' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'activo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'assets' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'assets' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'assets' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_assets_au AFTER UPDATE OF "name", "kind", "value_minor", "currency", "acquired_on", "notes", "rented", "archived" ON "assets" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'assets' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'activo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'assets' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'assets' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'assets' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_assets_ad AFTER DELETE ON "assets" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'assets' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'assets' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'activo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'assets' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'assets' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'assets' AND clave = CAST(OLD."id" AS TEXT);
END;

-- asset_entries (registro_activo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'asset_entries', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "asset_entries";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'registro_activo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'asset_entries';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "asset_entries" f JOIN sc_sync_identidades i
    ON i.tabla = 'asset_entries' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_asset_entries_ai AFTER INSERT ON "asset_entries" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('asset_entries', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'asset_entries' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'registro_activo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'asset_entries' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'asset_entries' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'asset_entries' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_asset_entries_au AFTER UPDATE OF "asset_id", "kind", "amount_minor", "occurred_on", "note" ON "asset_entries" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'asset_entries' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'registro_activo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'asset_entries' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'asset_entries' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'asset_entries' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_asset_entries_ad AFTER DELETE ON "asset_entries" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'asset_entries' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'asset_entries' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'registro_activo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'asset_entries' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'asset_entries' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'asset_entries' AND clave = CAST(OLD."id" AS TEXT);
END;

-- notebook_clients (cliente)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'notebook_clients', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "notebook_clients";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'cliente', registro, 1 FROM sc_sync_identidades WHERE tabla = 'notebook_clients';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "notebook_clients" f JOIN sc_sync_identidades i
    ON i.tabla = 'notebook_clients' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_notebook_clients_ai AFTER INSERT ON "notebook_clients" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('notebook_clients', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'notebook_clients' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cliente', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'notebook_clients' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'notebook_clients' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'notebook_clients' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_notebook_clients_au AFTER UPDATE OF "name", "phone", "notes", "archived" ON "notebook_clients" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'notebook_clients' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cliente', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'notebook_clients' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'notebook_clients' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'notebook_clients' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_notebook_clients_ad AFTER DELETE ON "notebook_clients" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'notebook_clients' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'notebook_clients' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cliente', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'notebook_clients' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'notebook_clients' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'notebook_clients' AND clave = CAST(OLD."id" AS TEXT);
END;

-- notebook_deals (acuerdo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'notebook_deals', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "notebook_deals";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'acuerdo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'notebook_deals';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "notebook_deals" f JOIN sc_sync_identidades i
    ON i.tabla = 'notebook_deals' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_notebook_deals_ai AFTER INSERT ON "notebook_deals" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('notebook_deals', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'notebook_deals' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'acuerdo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'notebook_deals' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'notebook_deals' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'notebook_deals' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_notebook_deals_au AFTER UPDATE OF "client_id", "kind", "description", "total_minor", "currency", "interest_bp", "installments", "frequency_days", "start_on", "closed_at" ON "notebook_deals" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'notebook_deals' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'acuerdo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'notebook_deals' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'notebook_deals' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'notebook_deals' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_notebook_deals_ad AFTER DELETE ON "notebook_deals" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'notebook_deals' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'notebook_deals' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'acuerdo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'notebook_deals' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'notebook_deals' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'notebook_deals' AND clave = CAST(OLD."id" AS TEXT);
END;

-- notebook_payments (abono)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'notebook_payments', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "notebook_payments";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'abono', registro, 1 FROM sc_sync_identidades WHERE tabla = 'notebook_payments';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "notebook_payments" f JOIN sc_sync_identidades i
    ON i.tabla = 'notebook_payments' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_notebook_payments_ai AFTER INSERT ON "notebook_payments" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('notebook_payments', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'notebook_payments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'abono', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'notebook_payments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'notebook_payments' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'notebook_payments' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_notebook_payments_au AFTER UPDATE OF "deal_id", "amount_minor", "paid_on", "note" ON "notebook_payments" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'notebook_payments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'abono', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'notebook_payments' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'notebook_payments' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'notebook_payments' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_notebook_payments_ad AFTER DELETE ON "notebook_payments" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'notebook_payments' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'notebook_payments' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'abono', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'notebook_payments' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'notebook_payments' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'notebook_payments' AND clave = CAST(OLD."id" AS TEXT);
END;

-- split_groups (grupo)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'split_groups', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "split_groups";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'grupo', registro, 1 FROM sc_sync_identidades WHERE tabla = 'split_groups';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "split_groups" f JOIN sc_sync_identidades i
    ON i.tabla = 'split_groups' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_split_groups_ai AFTER INSERT ON "split_groups" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('split_groups', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_groups' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'grupo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_groups' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_groups' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_groups' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_split_groups_au AFTER UPDATE OF "name", "currency", "kind", "closed_at" ON "split_groups" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_groups' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'grupo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_groups' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_groups' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_groups' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_split_groups_ad AFTER DELETE ON "split_groups" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'split_groups' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_groups' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'grupo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_groups' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_groups' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_groups' AND clave = CAST(OLD."id" AS TEXT);
END;

-- split_members (integrante)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'split_members', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "split_members";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'integrante', registro, 1 FROM sc_sync_identidades WHERE tabla = 'split_members';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "split_members" f JOIN sc_sync_identidades i
    ON i.tabla = 'split_members' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_split_members_ai AFTER INSERT ON "split_members" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('split_members', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_members' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'integrante', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_members' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_members' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_members' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_split_members_au AFTER UPDATE OF "group_id", "name", "is_me" ON "split_members" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_members' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'integrante', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_members' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_members' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_members' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_split_members_ad AFTER DELETE ON "split_members" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'split_members' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_members' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'integrante', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_members' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_members' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_members' AND clave = CAST(OLD."id" AS TEXT);
END;

-- split_expenses (gasto_grupal)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'split_expenses', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "split_expenses";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'gasto_grupal', registro, 1 FROM sc_sync_identidades WHERE tabla = 'split_expenses';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "split_expenses" f JOIN sc_sync_identidades i
    ON i.tabla = 'split_expenses' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_split_expenses_ai AFTER INSERT ON "split_expenses" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('split_expenses', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_expenses' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'gasto_grupal', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_expenses' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_expenses' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_expenses' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_split_expenses_au AFTER UPDATE OF "group_id", "payer_id", "description", "amount_minor", "occurred_on", "split_mode" ON "split_expenses" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_expenses' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'gasto_grupal', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_expenses' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_expenses' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_expenses' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_split_expenses_ad AFTER DELETE ON "split_expenses" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'split_expenses' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_expenses' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'gasto_grupal', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_expenses' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_expenses' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_expenses' AND clave = CAST(OLD."id" AS TEXT);
END;

-- split_shares (parte)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'split_shares', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "split_shares";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'parte', registro, 1 FROM sc_sync_identidades WHERE tabla = 'split_shares';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "split_shares" f JOIN sc_sync_identidades i
    ON i.tabla = 'split_shares' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_split_shares_ai AFTER INSERT ON "split_shares" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('split_shares', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_shares' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'parte', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_shares' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_shares' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_shares' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_split_shares_au AFTER UPDATE OF "expense_id", "member_id", "share_minor" ON "split_shares" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_shares' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'parte', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_shares' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_shares' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_shares' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_split_shares_ad AFTER DELETE ON "split_shares" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'split_shares' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'split_shares' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'parte', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'split_shares' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'split_shares' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'split_shares' AND clave = CAST(OLD."id" AS TEXT);
END;

-- subscriptions (suscripcion)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'subscriptions', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "subscriptions";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'suscripcion', registro, 1 FROM sc_sync_identidades WHERE tabla = 'subscriptions';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "subscriptions" f JOIN sc_sync_identidades i
    ON i.tabla = 'subscriptions' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_subscriptions_ai AFTER INSERT ON "subscriptions" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('subscriptions', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'subscriptions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'suscripcion', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'subscriptions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'subscriptions' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'subscriptions' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_subscriptions_au AFTER UPDATE OF "name", "amount_minor", "currency", "cycle", "next_charge_on", "trial_ends_on", "account_id", "category_id", "remind_days_before", "cancelled_on" ON "subscriptions" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'subscriptions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'suscripcion', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'subscriptions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'subscriptions' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'subscriptions' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_subscriptions_ad AFTER DELETE ON "subscriptions" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'subscriptions' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'subscriptions' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'suscripcion', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'subscriptions' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'subscriptions' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'subscriptions' AND clave = CAST(OLD."id" AS TEXT);
END;

-- products (producto)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'products', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "products";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'producto', registro, 1 FROM sc_sync_identidades WHERE tabla = 'products';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "products" f JOIN sc_sync_identidades i
    ON i.tabla = 'products' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_products_ai AFTER INSERT ON "products" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('products', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'products' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'producto', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'products' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'products' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'products' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_products_au AFTER UPDATE OF "name", "brand", "unit", "barcode" ON "products" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'products' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'producto', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'products' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'products' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'products' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_products_ad AFTER DELETE ON "products" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'products' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'products' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'producto', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'products' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'products' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'products' AND clave = CAST(OLD."id" AS TEXT);
END;

-- price_observations (precio)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'price_observations', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "price_observations";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'precio', registro, 1 FROM sc_sync_identidades WHERE tabla = 'price_observations';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "price_observations" f JOIN sc_sync_identidades i
    ON i.tabla = 'price_observations' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_price_observations_ai AFTER INSERT ON "price_observations" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('price_observations', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'price_observations' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'precio', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'price_observations' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'price_observations' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'price_observations' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_price_observations_au AFTER UPDATE OF "product_id", "store", "price_minor", "currency", "quantity", "observed_on", "source" ON "price_observations" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'price_observations' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'precio', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'price_observations' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'price_observations' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'price_observations' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_price_observations_ad AFTER DELETE ON "price_observations" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'price_observations' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'price_observations' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'precio', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'price_observations' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'price_observations' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'price_observations' AND clave = CAST(OLD."id" AS TEXT);
END;

-- exchange_rates (tasa)
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT 'exchange_rates', CAST("id" AS TEXT), lower(hex(randomblob(16))) FROM "exchange_rates";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT 'tasa', registro, 1 FROM sc_sync_identidades WHERE tabla = 'exchange_rates';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "exchange_rates" f JOIN sc_sync_identidades i
    ON i.tabla = 'exchange_rates' AND i.clave = CAST(f."id" AS TEXT);
CREATE TRIGGER sc_sync_exchange_rates_ai AFTER INSERT ON "exchange_rates" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('exchange_rates', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'exchange_rates' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'tasa', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'exchange_rates' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'exchange_rates' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'exchange_rates' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_exchange_rates_au AFTER UPDATE OF "currency", "base", "rate", "as_of", "source" ON "exchange_rates" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'exchange_rates' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'tasa', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'exchange_rates' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'exchange_rates' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'exchange_rates' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_exchange_rates_ad AFTER DELETE ON "exchange_rates" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'exchange_rates' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'exchange_rates' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'tasa', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'exchange_rates' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'exchange_rates' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'exchange_rates' AND clave = CAST(OLD."id" AS TEXT);
END;
