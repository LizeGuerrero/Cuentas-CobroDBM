-- Tipos de cuenta de cobro (configurables por empresa)
CREATE TABLE IF NOT EXISTS account_types (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    name        VARCHAR(100) NOT NULL,
    description TEXT,
    active      BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, name)
);

-- Insertar tipos por defecto para empresas existentes
INSERT INTO account_types (company_id, name, description)
SELECT id, 'Honorarios profesionales', 'Pago por servicios profesionales independientes'
FROM companies WHERE active = true
ON CONFLICT DO NOTHING;

INSERT INTO account_types (company_id, name, description)
SELECT id, 'Prestación de servicios', 'Servicios generales o técnicos'
FROM companies WHERE active = true
ON CONFLICT DO NOTHING;

INSERT INTO account_types (company_id, name, description)
SELECT id, 'Compra de bienes', 'Adquisición de productos o materiales'
FROM companies WHERE active = true
ON CONFLICT DO NOTHING;

INSERT INTO account_types (company_id, name, description)
SELECT id, 'Arrendamiento', 'Pago de alquiler de bienes muebles o inmuebles'
FROM companies WHERE active = true
ON CONFLICT DO NOTHING;

-- Agregar columna account_type_id a charge_accounts (opcional, para nuevas cuentas)
ALTER TABLE charge_accounts
    ADD COLUMN IF NOT EXISTS account_type_id UUID REFERENCES account_types(id);

CREATE INDEX IF NOT EXISTS idx_account_types_company ON account_types(company_id);
