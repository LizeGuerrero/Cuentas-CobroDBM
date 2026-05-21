-- migrations/001_initial.sql
-- Ejecutar con: sqlx migrate run

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- ============================================================
-- EMPRESAS
-- ============================================================
CREATE TABLE companies (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name        VARCHAR(200) NOT NULL,
    nit         VARCHAR(20)  NOT NULL UNIQUE,
    legal_name  VARCHAR(300) NOT NULL,
    address     TEXT,
    phone       VARCHAR(30),
    email       VARCHAR(200),
    logo_url    TEXT,
    active      BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- USUARIOS
-- ============================================================
CREATE TABLE users (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id      UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    email           VARCHAR(200) NOT NULL,
    password_hash   TEXT,
    full_name       VARCHAR(200) NOT NULL,
    google_id       VARCHAR(200),
    active          BOOLEAN NOT NULL DEFAULT TRUE,
    last_login      TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, email)
);
CREATE INDEX idx_users_company ON users(company_id);
CREATE INDEX idx_users_email ON users(email);

-- ============================================================
-- PERMISOS (catálogo fijo)
-- ============================================================
CREATE TABLE permissions (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    code        VARCHAR(100) NOT NULL UNIQUE,
    description TEXT NOT NULL,
    module      VARCHAR(50) NOT NULL
);

INSERT INTO permissions (code, description, module) VALUES
    ('create_accounts',         'Crear cuentas de cobro',            'accounts'),
    ('edit_accounts',           'Editar cuentas de cobro',           'accounts'),
    ('delete_accounts',         'Eliminar cuentas de cobro',         'accounts'),
    ('view_accounts',           'Ver cuentas de cobro',              'accounts'),
    ('change_status',           'Cambiar estado de cuentas',         'accounts'),
    ('generate_reports',        'Generar reportes',                  'reports'),
    ('manage_users',            'Gestionar usuarios',                'users'),
    ('manage_roles',            'Gestionar roles y permisos',        'users'),
    ('configure_consecutives',  'Configurar consecutivos',           'settings'),
    ('modify_dates',            'Modificar fechas manualmente',      'accounts'),
    ('modify_consecutives',     'Modificar consecutivos manualmente','accounts'),
    ('manage_templates',        'Gestionar plantillas legales',      'settings'),
    ('manage_payment_methods',  'Gestionar formas de pago',          'settings'),
    ('invite_users',            'Invitar usuarios',                  'users'),
    ('view_audit',              'Ver auditoría del sistema',         'audit');

-- ============================================================
-- ROLES
-- ============================================================
CREATE TABLE roles (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    name        VARCHAR(100) NOT NULL,
    description TEXT,
    is_master   BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, name)
);

-- ============================================================
-- ROL-PERMISOS (con restricciones adicionales)
-- ============================================================
CREATE TABLE role_permissions (
    role_id                 UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id           UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    force_auto_date         BOOLEAN NOT NULL DEFAULT FALSE,
    force_auto_consecutive  BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (role_id, permission_id)
);

-- ============================================================
-- USUARIO-ROLES
-- ============================================================
CREATE TABLE user_roles (
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id     UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    assigned_by UUID REFERENCES users(id),
    PRIMARY KEY (user_id, role_id)
);

-- ============================================================
-- INVITACIONES
-- ============================================================
CREATE TABLE invitations (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    invited_by  UUID NOT NULL REFERENCES users(id),
    email       VARCHAR(200) NOT NULL,
    token       VARCHAR(128) NOT NULL UNIQUE,
    role_id     UUID REFERENCES roles(id),
    status      VARCHAR(20) NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','accepted','expired','cancelled')),
    expires_at  TIMESTAMPTZ NOT NULL DEFAULT NOW() + INTERVAL '48 hours',
    used_at     TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_invitations_token ON invitations(token);
CREATE INDEX idx_invitations_email ON invitations(email);

-- ============================================================
-- CONSECUTIVOS
-- ============================================================
CREATE TABLE consecutives (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id      UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    doc_type        VARCHAR(50) NOT NULL,
    prefix          VARCHAR(20) NOT NULL DEFAULT 'CC',
    current_number  INTEGER NOT NULL DEFAULT 0,
    padding         INTEGER NOT NULL DEFAULT 6,
    reset_yearly    BOOLEAN NOT NULL DEFAULT FALSE,
    year_ref        INTEGER NOT NULL DEFAULT EXTRACT(YEAR FROM NOW()),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, doc_type)
);

-- ============================================================
-- FORMAS DE PAGO
-- ============================================================
CREATE TABLE payment_methods (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    name        VARCHAR(200) NOT NULL,
    description TEXT,
    active      BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, name)
);

CREATE TABLE user_payment_methods (
    user_id             UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    payment_method_id   UUID NOT NULL REFERENCES payment_methods(id) ON DELETE CASCADE,
    is_default          BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (user_id, payment_method_id)
);

-- ============================================================
-- CLIENTES
-- ============================================================
CREATE TABLE clients (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    full_name   VARCHAR(300) NOT NULL,
    id_type     VARCHAR(20) NOT NULL DEFAULT 'NIT'
                    CHECK (id_type IN ('NIT','CC','CE','PAS','NUIP')),
    id_number   VARCHAR(30) NOT NULL,
    address     TEXT,
    phone       VARCHAR(30),
    email       VARCHAR(200),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, id_type, id_number)
);

-- ============================================================
-- PLANTILLAS LEGALES
-- ============================================================
CREATE TABLE legal_templates (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    name        VARCHAR(200) NOT NULL,
    doc_type    VARCHAR(50) NOT NULL,
    body        TEXT NOT NULL,
    legal_text  TEXT,
    active      BOOLEAN NOT NULL DEFAULT TRUE,
    is_default  BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- CUENTAS DE COBRO
-- ============================================================
CREATE TYPE account_status AS ENUM ('pendiente','pagada','anulada');
CREATE TYPE account_doc_type AS ENUM (
    'servicios','bienes','honorarios','arrendamientos'
);

CREATE TABLE charge_accounts (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id          UUID NOT NULL REFERENCES companies(id),
    user_id             UUID NOT NULL REFERENCES users(id),
    client_id           UUID NOT NULL REFERENCES clients(id),
    template_id         UUID REFERENCES legal_templates(id),
    payment_method_id   UUID REFERENCES payment_methods(id),
    consecutive         VARCHAR(50) NOT NULL,
    doc_type            account_doc_type NOT NULL DEFAULT 'honorarios',
    concept             TEXT NOT NULL,
    amount              NUMERIC(18,2) NOT NULL CHECK (amount > 0),
    amount_words        TEXT NOT NULL,
    issue_date          DATE NOT NULL DEFAULT CURRENT_DATE,
    status              account_status NOT NULL DEFAULT 'pendiente',
    notes               TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, consecutive)
);
CREATE INDEX idx_accounts_company ON charge_accounts(company_id);
CREATE INDEX idx_accounts_status  ON charge_accounts(status);
CREATE INDEX idx_accounts_date    ON charge_accounts(issue_date);
CREATE INDEX idx_accounts_user    ON charge_accounts(user_id);

-- ============================================================
-- AUDITORÍA
-- ============================================================
CREATE TABLE audit_logs (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID REFERENCES companies(id),
    user_id     UUID REFERENCES users(id),
    action      VARCHAR(100) NOT NULL,
    entity      VARCHAR(100) NOT NULL,
    entity_id   UUID,
    details     JSONB,
    ip_address  INET,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_audit_company    ON audit_logs(company_id);
CREATE INDEX idx_audit_user       ON audit_logs(user_id);
CREATE INDEX idx_audit_entity     ON audit_logs(entity, entity_id);
CREATE INDEX idx_audit_created    ON audit_logs(created_at DESC);

-- ============================================================
-- TRIGGER updated_at automático
-- ============================================================
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN NEW.updated_at = NOW(); RETURN NEW; END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_companies_updated    BEFORE UPDATE ON companies         FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_users_updated        BEFORE UPDATE ON users             FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_clients_updated      BEFORE UPDATE ON clients           FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_templates_updated    BEFORE UPDATE ON legal_templates    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_accounts_updated     BEFORE UPDATE ON charge_accounts    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
