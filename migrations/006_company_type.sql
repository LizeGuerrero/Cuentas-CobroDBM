-- Tipo de registrante y datos extendidos de empresa
ALTER TABLE companies
    ADD COLUMN IF NOT EXISTS company_type     VARCHAR(20)  DEFAULT 'juridica',
    ADD COLUMN IF NOT EXISTS regime           VARCHAR(20)  DEFAULT 'simplificado',
    ADD COLUMN IF NOT EXISTS city             VARCHAR(100),
    ADD COLUMN IF NOT EXISTS contact_name     VARCHAR(150),
    ADD COLUMN IF NOT EXISTS contact_phone    VARCHAR(30),
    ADD COLUMN IF NOT EXISTS commercial_name  VARCHAR(150);

-- company_type: 'natural' | 'juridica'
-- regime:       'simplificado' | 'comun'

-- Verificación de email
ALTER TABLE users
    ADD COLUMN IF NOT EXISTS email_verified     BOOLEAN     NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS email_verify_code  VARCHAR(8),
    ADD COLUMN IF NOT EXISTS email_verify_exp   TIMESTAMPTZ;

-- Marcar admin existente como verificado
UPDATE users SET email_verified = TRUE WHERE username = 'admin';

-- Registros pendientes de completar (proceso de registro por pasos)
CREATE TABLE IF NOT EXISTS pending_registrations (
    id           UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username     VARCHAR(50)  NOT NULL,
    email        VARCHAR(255) NOT NULL UNIQUE,
    password_hash TEXT        NOT NULL,
    whatsapp     VARCHAR(30),
    verify_code  VARCHAR(8),
    verified     BOOLEAN      NOT NULL DEFAULT FALSE,
    expires_at   TIMESTAMPTZ  NOT NULL,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
