-- migrations/003_consecutivos_por_tercero.sql
-- Los consecutivos van por tercero (client_id), no por tipo de documento

-- Nueva tabla de consecutivos por tercero
CREATE TABLE IF NOT EXISTS client_consecutives (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id      UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    client_id       UUID NOT NULL REFERENCES clients(id) ON DELETE CASCADE,
    current_number  INTEGER NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, client_id)
);

CREATE INDEX IF NOT EXISTS idx_client_consec_company ON client_consecutives(company_id);
CREATE INDEX IF NOT EXISTS idx_client_consec_client  ON client_consecutives(client_id);

-- Agregar columna consecutive_number a charge_accounts para búsqueda fácil
ALTER TABLE charge_accounts 
    ADD COLUMN IF NOT EXISTS consecutive_number INTEGER;

-- Actualizar registros existentes con número extraído del consecutivo actual
UPDATE charge_accounts 
SET consecutive_number = 1 
WHERE consecutive_number IS NULL;
