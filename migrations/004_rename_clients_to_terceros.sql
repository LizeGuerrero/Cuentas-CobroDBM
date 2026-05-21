-- migrations/004_rename_clients_to_terceros.sql
-- Renombrar tabla clients → terceros en toda la base de datos

-- 1. Renombrar la tabla principal
ALTER TABLE clients RENAME TO terceros;

-- 2. Renombrar índices
ALTER INDEX IF EXISTS idx_users_company       RENAME TO idx_users_company_ok;
ALTER INDEX IF EXISTS idx_clients_company     RENAME TO idx_terceros_company;

-- Recrear índices con nombres correctos
DROP INDEX IF EXISTS idx_clients_company;
CREATE INDEX IF NOT EXISTS idx_terceros_company ON terceros(company_id);

-- 3. Renombrar tabla de consecutivos por tercero (si ya existe)
ALTER TABLE IF EXISTS client_consecutives RENAME TO tercero_consecutivos;
DROP INDEX IF EXISTS idx_client_consec_company;
DROP INDEX IF EXISTS idx_client_consec_client;
CREATE INDEX IF NOT EXISTS idx_tercero_consec_company ON tercero_consecutivos(company_id);
CREATE INDEX IF NOT EXISTS idx_tercero_consec_client  ON tercero_consecutivos(tercero_id);

-- 4. Renombrar la columna client_id → tercero_id en charge_accounts
ALTER TABLE charge_accounts RENAME COLUMN client_id TO tercero_id;

-- 5. Renombrar la columna client_id → tercero_id en tercero_consecutivos
ALTER TABLE tercero_consecutivos RENAME COLUMN client_id TO tercero_id;

-- 6. Actualizar el trigger de updated_at
DROP TRIGGER IF EXISTS trg_clients_updated ON terceros;
CREATE TRIGGER trg_terceros_updated
    BEFORE UPDATE ON terceros
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
