-- Esquema 3: las inversiones dejan los números de coma flotante (ADR-012).
--
-- Antes, el último precio, el precio y la comisión de cada operación eran REAL, y la
-- cantidad también. Ahora:
--   * `last_price_e8`, `price_e8` y `quantity_e8`: enteros con ocho decimales fijos
--     (la unidad × 10^8), la precisión habitual de las criptomonedas, que valen
--     fracciones de centavo;
--   * `fee_minor`: la comisión en centésimas, como todo monto de NB Capital.
-- En un dividendo o una comisión suelta, `price_e8` sigue siendo el monto total.
--
-- Los disparadores de sincronización que nombran columnas se quitan antes y se
-- rehacen con los nombres nuevos: SQLite no deja borrar una columna que un
-- disparador menciona, y la conversión no es un cambio de la persona, así que no
-- debe marcarse como pendiente de enviar.

DROP TRIGGER sc_sync_investments_au;
DROP TRIGGER sc_sync_investment_trades_au;

ALTER TABLE "investments" ADD COLUMN "last_price_e8" INTEGER NULL;
UPDATE "investments"
    SET "last_price_e8" = CAST(ROUND("last_price" * 100000000) AS INTEGER)
    WHERE "last_price" IS NOT NULL;
ALTER TABLE "investments" DROP COLUMN "last_price";

ALTER TABLE "investment_trades" ADD COLUMN "quantity_e8" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "investment_trades" ADD COLUMN "price_e8" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "investment_trades" ADD COLUMN "fee_minor" INTEGER NOT NULL DEFAULT 0;
UPDATE "investment_trades" SET
    "quantity_e8" = CAST(ROUND("quantity" * 100000000) AS INTEGER),
    "price_e8" = CAST(ROUND("price" * 100000000) AS INTEGER),
    "fee_minor" = CAST(ROUND("fee" * 100) AS INTEGER);
ALTER TABLE "investment_trades" DROP COLUMN "quantity";
ALTER TABLE "investment_trades" DROP COLUMN "price";
ALTER TABLE "investment_trades" DROP COLUMN "fee";

CREATE TRIGGER sc_sync_investments_au AFTER UPDATE OF "symbol", "name", "kind", "currency", "last_price_at", "quote_online", "archived", "last_price_e8" ON "investments" BEGIN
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
CREATE TRIGGER sc_sync_investment_trades_au AFTER UPDATE OF "investment_id", "side", "occurred_on", "note", "quantity_e8", "price_e8", "fee_minor" ON "investment_trades" BEGIN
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
