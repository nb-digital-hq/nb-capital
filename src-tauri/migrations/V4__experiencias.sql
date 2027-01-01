-- Esquema 4: lo que guardan las experiencias de la 1.1.0 (ADR-018).
--
--   * «Tu futuro»: las decisiones que se sueltan sobre la línea y los supuestos cambiados.
--     Una decisión guarda su mes en el calendario, no «dentro de seis meses»: al pasar el
--     tiempo se acerca, no se corre.
--   * «El cierre del mes»: qué pasos se dieron de cada mes y qué avisos ya se revisaron.
--   * «El Mostrador»: el negocio, el catálogo, las entradas de mercancía, las ventas y la
--     caja de cada día. Las existencias no se guardan: se suman (entradas menos ventas), y
--     así vender a la vez en el teléfono y en el ordenador no pierde ninguna.
--   * Metas: una miniatura que viaja al otro equipo; la imagen grande sigue siendo local.
--
-- Cada tabla va en una línea porque así las lee `scripts/generar-sincronizacion.mjs`, que
-- escribe todo lo que hay después de la marca del final.

CREATE TABLE "future_decisions" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "plan" INTEGER NOT NULL DEFAULT 1, "kind" TEXT NOT NULL CHECK ("kind" IN ('purchase', 'job', 'pause', 'expense', 'cut', 'prepay')), "template" TEXT NOT NULL DEFAULT 'other', "title" TEXT NULL, "currency" TEXT NOT NULL, "starts_on" TEXT NOT NULL, "months" INTEGER NOT NULL DEFAULT 0, "price_minor" INTEGER NOT NULL DEFAULT 0, "down_minor" INTEGER NOT NULL DEFAULT 0, "annual_rate_bp" INTEGER NOT NULL DEFAULT 0, "monthly_minor" INTEGER NOT NULL DEFAULT 0, "once_minor" INTEGER NOT NULL DEFAULT 0, "income_minor" INTEGER NOT NULL DEFAULT 0, "share_bp" INTEGER NOT NULL DEFAULT 0, "debt_id" INTEGER NULL REFERENCES debts (id) ON DELETE CASCADE, "enabled" INTEGER NOT NULL DEFAULT 1 CHECK ("enabled" IN (0, 1)), "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "future_assumptions" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "currency" TEXT NOT NULL, "income_minor" INTEGER NULL, "expense_minor" INTEGER NULL, "variation_minor" INTEGER NULL, "yield_bp" INTEGER NOT NULL DEFAULT 0);
CREATE TABLE "month_closes" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "month" TEXT NOT NULL UNIQUE, "steps" TEXT NOT NULL DEFAULT '', "closed_at" TEXT NULL);
CREATE TABLE "finding_reviews" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "fingerprint" TEXT NOT NULL UNIQUE, "reviewed_on" TEXT NOT NULL);
CREATE TABLE "shop_profiles" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "contact" TEXT NULL, "logo" TEXT NULL, "currency" TEXT NOT NULL, "account_id" INTEGER NULL REFERENCES accounts (id) ON DELETE SET NULL);
CREATE TABLE "shop_products" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "name" TEXT NOT NULL, "price_minor" INTEGER NOT NULL, "cost_minor" INTEGER NULL, "currency" TEXT NOT NULL, "tracks_stock" INTEGER NOT NULL DEFAULT 0 CHECK ("tracks_stock" IN (0, 1)), "low_stock" INTEGER NOT NULL DEFAULT 0, "photo" TEXT NULL, "icon" TEXT NOT NULL DEFAULT 'etiqueta', "sort_order" INTEGER NOT NULL DEFAULT 0, "archived" INTEGER NOT NULL DEFAULT 0 CHECK ("archived" IN (0, 1)), "created_at" TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP));
CREATE TABLE "shop_stock_entries" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "product_id" INTEGER NOT NULL REFERENCES shop_products (id) ON DELETE CASCADE, "quantity" INTEGER NOT NULL, "unit_cost_minor" INTEGER NULL, "occurred_on" TEXT NOT NULL, "note" TEXT NULL);
CREATE TABLE "shop_sales" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "sold_at" TEXT NOT NULL, "currency" TEXT NOT NULL, "total_minor" INTEGER NOT NULL, "discount_minor" INTEGER NOT NULL DEFAULT 0, "method" TEXT NOT NULL CHECK ("method" IN ('cash', 'transfer', 'card', 'credit')), "client_id" INTEGER NULL REFERENCES notebook_clients (id) ON DELETE SET NULL, "deal_id" INTEGER NULL REFERENCES notebook_deals (id) ON DELETE SET NULL, "transaction_id" INTEGER NULL REFERENCES transactions (id) ON DELETE SET NULL, "note" TEXT NULL, "voided_at" TEXT NULL);
CREATE TABLE "shop_sale_items" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "sale_id" INTEGER NOT NULL REFERENCES shop_sales (id) ON DELETE CASCADE, "product_id" INTEGER NULL REFERENCES shop_products (id) ON DELETE SET NULL, "name" TEXT NOT NULL, "quantity" INTEGER NOT NULL, "unit_price_minor" INTEGER NOT NULL, "unit_cost_minor" INTEGER NULL);
CREATE TABLE "shop_day_closes" ("id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, "day" TEXT NOT NULL UNIQUE, "currency" TEXT NOT NULL, "opening_minor" INTEGER NOT NULL DEFAULT 0, "expected_minor" INTEGER NOT NULL, "counted_minor" INTEGER NOT NULL, "note" TEXT NULL, "closed_at" TEXT NOT NULL);

CREATE INDEX idx_shop_stock_product ON shop_stock_entries (product_id);
CREATE INDEX idx_shop_sales_day ON shop_sales (sold_at DESC);
CREATE INDEX idx_shop_items_sale ON shop_sale_items (sale_id);
CREATE INDEX idx_shop_items_product ON shop_sale_items (product_id);

ALTER TABLE "goals" ADD COLUMN "photo" TEXT NULL;
ALTER TABLE "goals" ADD COLUMN "scene" TEXT NULL;

-- == Sincronización: lo que sigue lo escribe scripts/generar-sincronizacion.mjs ==

DROP TRIGGER sc_sync_goals_au;
CREATE TRIGGER sc_sync_goals_au AFTER UPDATE OF "title", "story", "target_minor", "currency", "deadline_on", "pocket_id", "cadence", "achieved_at", "archived", "photo", "scene" ON "goals" BEGIN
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

-- future_decisions (decision_futura)
CREATE TRIGGER sc_sync_future_decisions_ai AFTER INSERT ON "future_decisions" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('future_decisions', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'future_decisions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'decision_futura', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'future_decisions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'future_decisions' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'future_decisions' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_future_decisions_au AFTER UPDATE OF "plan", "kind", "template", "title", "currency", "starts_on", "months", "price_minor", "down_minor", "annual_rate_bp", "monthly_minor", "once_minor", "income_minor", "share_bp", "debt_id", "enabled" ON "future_decisions" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'future_decisions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'decision_futura', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'future_decisions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'future_decisions' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'future_decisions' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_future_decisions_ad AFTER DELETE ON "future_decisions" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'future_decisions' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'future_decisions' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'decision_futura', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'future_decisions' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'future_decisions' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'future_decisions' AND clave = CAST(OLD."id" AS TEXT);
END;

-- future_assumptions (supuestos_futuro)
CREATE TRIGGER sc_sync_future_assumptions_ai AFTER INSERT ON "future_assumptions" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('future_assumptions', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'future_assumptions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'supuestos_futuro', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'future_assumptions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'future_assumptions' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'future_assumptions' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_future_assumptions_au AFTER UPDATE OF "currency", "income_minor", "expense_minor", "variation_minor", "yield_bp" ON "future_assumptions" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'future_assumptions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'supuestos_futuro', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'future_assumptions' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'future_assumptions' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'future_assumptions' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_future_assumptions_ad AFTER DELETE ON "future_assumptions" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'future_assumptions' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'future_assumptions' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'supuestos_futuro', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'future_assumptions' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'future_assumptions' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'future_assumptions' AND clave = CAST(OLD."id" AS TEXT);
END;

-- month_closes (cierre_mes)
CREATE TRIGGER sc_sync_month_closes_ai AFTER INSERT ON "month_closes" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('month_closes', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'month_closes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cierre_mes', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'month_closes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'month_closes' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'month_closes' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_month_closes_au AFTER UPDATE OF "month", "steps", "closed_at" ON "month_closes" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'month_closes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cierre_mes', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'month_closes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'month_closes' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'month_closes' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_month_closes_ad AFTER DELETE ON "month_closes" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'month_closes' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'month_closes' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'cierre_mes', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'month_closes' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'month_closes' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'month_closes' AND clave = CAST(OLD."id" AS TEXT);
END;

-- finding_reviews (aviso_revisado)
CREATE TRIGGER sc_sync_finding_reviews_ai AFTER INSERT ON "finding_reviews" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('finding_reviews', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'finding_reviews' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'aviso_revisado', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'finding_reviews' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'finding_reviews' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'finding_reviews' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_finding_reviews_au AFTER UPDATE OF "fingerprint", "reviewed_on" ON "finding_reviews" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'finding_reviews' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'aviso_revisado', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'finding_reviews' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'finding_reviews' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'finding_reviews' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_finding_reviews_ad AFTER DELETE ON "finding_reviews" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'finding_reviews' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'finding_reviews' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'aviso_revisado', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'finding_reviews' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'finding_reviews' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'finding_reviews' AND clave = CAST(OLD."id" AS TEXT);
END;

-- shop_profiles (negocio)
CREATE TRIGGER sc_sync_shop_profiles_ai AFTER INSERT ON "shop_profiles" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('shop_profiles', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_profiles' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'negocio', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_profiles' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_profiles' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_profiles' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_profiles_au AFTER UPDATE OF "name", "contact", "logo", "currency", "account_id" ON "shop_profiles" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_profiles' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'negocio', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_profiles' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_profiles' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_profiles' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_profiles_ad AFTER DELETE ON "shop_profiles" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'shop_profiles' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_profiles' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'negocio', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_profiles' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_profiles' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_profiles' AND clave = CAST(OLD."id" AS TEXT);
END;

-- shop_products (articulo)
CREATE TRIGGER sc_sync_shop_products_ai AFTER INSERT ON "shop_products" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('shop_products', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_products' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'articulo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_products' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_products' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_products' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_products_au AFTER UPDATE OF "name", "price_minor", "cost_minor", "currency", "tracks_stock", "low_stock", "photo", "icon", "sort_order", "archived" ON "shop_products" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_products' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'articulo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_products' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_products' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_products' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_products_ad AFTER DELETE ON "shop_products" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'shop_products' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_products' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'articulo', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_products' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_products' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_products' AND clave = CAST(OLD."id" AS TEXT);
END;

-- shop_stock_entries (entrada_mercancia)
CREATE TRIGGER sc_sync_shop_stock_entries_ai AFTER INSERT ON "shop_stock_entries" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('shop_stock_entries', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_stock_entries' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'entrada_mercancia', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_stock_entries' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_stock_entries' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_stock_entries' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_stock_entries_au AFTER UPDATE OF "product_id", "quantity", "unit_cost_minor", "occurred_on", "note" ON "shop_stock_entries" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_stock_entries' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'entrada_mercancia', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_stock_entries' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_stock_entries' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_stock_entries' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_stock_entries_ad AFTER DELETE ON "shop_stock_entries" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'shop_stock_entries' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_stock_entries' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'entrada_mercancia', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_stock_entries' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_stock_entries' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_stock_entries' AND clave = CAST(OLD."id" AS TEXT);
END;

-- shop_sales (venta)
CREATE TRIGGER sc_sync_shop_sales_ai AFTER INSERT ON "shop_sales" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('shop_sales', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_sales' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'venta', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_sales' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_sales' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_sales' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_sales_au AFTER UPDATE OF "sold_at", "currency", "total_minor", "discount_minor", "method", "client_id", "deal_id", "transaction_id", "note", "voided_at" ON "shop_sales" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_sales' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'venta', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_sales' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_sales' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_sales' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_sales_ad AFTER DELETE ON "shop_sales" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'shop_sales' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_sales' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'venta', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_sales' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_sales' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_sales' AND clave = CAST(OLD."id" AS TEXT);
END;

-- shop_sale_items (articulo_vendido)
CREATE TRIGGER sc_sync_shop_sale_items_ai AFTER INSERT ON "shop_sale_items" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('shop_sale_items', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_sale_items' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'articulo_vendido', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_sale_items' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_sale_items' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_sale_items' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_sale_items_au AFTER UPDATE OF "sale_id", "product_id", "name", "quantity", "unit_price_minor", "unit_cost_minor" ON "shop_sale_items" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_sale_items' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'articulo_vendido', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_sale_items' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_sale_items' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_sale_items' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_sale_items_ad AFTER DELETE ON "shop_sale_items" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'shop_sale_items' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_sale_items' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'articulo_vendido', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_sale_items' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_sale_items' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_sale_items' AND clave = CAST(OLD."id" AS TEXT);
END;

-- shop_day_closes (caja_dia)
CREATE TRIGGER sc_sync_shop_day_closes_ai AFTER INSERT ON "shop_day_closes" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('shop_day_closes', CAST(NEW."id" AS TEXT),
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_day_closes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'caja_dia', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_day_closes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_day_closes' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_day_closes' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_day_closes_au AFTER UPDATE OF "day", "currency", "opening_minor", "expected_minor", "counted_minor", "note", "closed_at" ON "shop_day_closes" BEGIN
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_day_closes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'caja_dia', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_day_closes' AND clave = CAST(NEW."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_day_closes' AND clave = CAST(NEW."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_day_closes' AND clave = CAST(NEW."id" AS TEXT);
END;
CREATE TRIGGER sc_sync_shop_day_closes_ad AFTER DELETE ON "shop_day_closes" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = 'shop_day_closes' AND clave = CAST(OLD."id" AS TEXT);
    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = 'shop_day_closes' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT 'caja_dia', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = 'shop_day_closes' AND clave = CAST(OLD."id" AS TEXT) AND (SELECT aplicando FROM sc_sync_control WHERE id = 1) = 0
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (SELECT registro FROM sc_sync_identidades WHERE tabla = 'shop_day_closes' AND clave = CAST(OLD."id" AS TEXT));
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = 'shop_day_closes' AND clave = CAST(OLD."id" AS TEXT);
END;
