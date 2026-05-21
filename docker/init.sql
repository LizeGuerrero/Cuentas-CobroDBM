-- ============================================================
-- CUENTAS DE COBRO — Script de inicialización completo
-- Se ejecuta automáticamente la primera vez que inicia Docker
-- ============================================================

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- EMPRESAS
CREATE TABLE companies (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name            VARCHAR(200) NOT NULL,
    nit             VARCHAR(20)  NOT NULL UNIQUE,
    legal_name      VARCHAR(300) NOT NULL,
    address         TEXT,
    phone           VARCHAR(30),
    email           VARCHAR(200),
    logo_url        TEXT,
    active          BOOLEAN NOT NULL DEFAULT TRUE,
    company_type    VARCHAR(20)  DEFAULT 'juridica',
    regime          VARCHAR(20)  DEFAULT 'simplificado',
    city            VARCHAR(100),
    contact_name    VARCHAR(150),
    contact_phone   VARCHAR(30),
    commercial_name VARCHAR(150),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- USUARIOS
CREATE TABLE users (
    id                UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id        UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    email             VARCHAR(200) NOT NULL,
    password_hash     TEXT,
    full_name         VARCHAR(200) NOT NULL,
    username          VARCHAR(50),
    google_id         VARCHAR(200),
    active            BOOLEAN NOT NULL DEFAULT TRUE,
    email_verified    BOOLEAN NOT NULL DEFAULT FALSE,
    email_verify_code VARCHAR(8),
    email_verify_exp  TIMESTAMPTZ,
    last_login        TIMESTAMPTZ,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, email)
);
CREATE INDEX idx_users_company ON users(company_id);
CREATE INDEX idx_users_email   ON users(email);
CREATE UNIQUE INDEX idx_users_username ON users(username) WHERE username IS NOT NULL;

-- REGISTRO PENDIENTE
CREATE TABLE pending_registrations (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username      VARCHAR(50)  NOT NULL,
    email         VARCHAR(255) NOT NULL UNIQUE,
    password_hash TEXT         NOT NULL,
    whatsapp      VARCHAR(30),
    verify_code   VARCHAR(8),
    verified      BOOLEAN      NOT NULL DEFAULT FALSE,
    expires_at    TIMESTAMPTZ  NOT NULL,
    created_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- PERMISOS
CREATE TABLE permissions (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    code        VARCHAR(100) NOT NULL UNIQUE,
    description TEXT NOT NULL,
    module      VARCHAR(50)  NOT NULL
);
INSERT INTO permissions (code, description, module) VALUES
    ('create_accounts',        'Crear cuentas de cobro',             'accounts'),
    ('edit_accounts',          'Editar cuentas de cobro',            'accounts'),
    ('delete_accounts',        'Eliminar cuentas de cobro',          'accounts'),
    ('view_accounts',          'Ver cuentas de cobro',               'accounts'),
    ('change_status',          'Cambiar estado de cuentas',          'accounts'),
    ('generate_reports',       'Generar reportes',                   'reports'),
    ('manage_users',           'Gestionar usuarios',                 'users'),
    ('manage_roles',           'Gestionar roles y permisos',         'users'),
    ('configure_consecutives', 'Configurar consecutivos',            'settings'),
    ('modify_dates',           'Modificar fechas manualmente',       'accounts'),
    ('modify_consecutives',    'Modificar consecutivos manualmente', 'accounts'),
    ('manage_templates',       'Gestionar plantillas legales',       'settings'),
    ('manage_payment_methods', 'Gestionar formas de pago',           'settings'),
    ('invite_users',           'Invitar usuarios',                   'users'),
    ('view_audit',             'Ver auditoría del sistema',          'audit');

-- ROLES
CREATE TABLE roles (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    name        VARCHAR(100) NOT NULL,
    description TEXT,
    is_master   BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, name)
);

-- ROL-PERMISOS
CREATE TABLE role_permissions (
    role_id                UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id          UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    force_auto_date        BOOLEAN NOT NULL DEFAULT FALSE,
    force_auto_consecutive BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (role_id, permission_id)
);

-- USUARIO-ROLES
CREATE TABLE user_roles (
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id     UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    assigned_by UUID REFERENCES users(id),
    PRIMARY KEY (user_id, role_id)
);

-- INVITACIONES
CREATE TABLE invitations (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    invited_by  UUID NOT NULL REFERENCES users(id),
    email       VARCHAR(200) NOT NULL,
    token       VARCHAR(128) NOT NULL UNIQUE,
    role_id     UUID REFERENCES roles(id),
    status      VARCHAR(20)  NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','accepted','expired','cancelled')),
    expires_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW() + INTERVAL '48 hours',
    used_at     TIMESTAMPTZ,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_invitations_token ON invitations(token);
CREATE INDEX idx_invitations_email ON invitations(email);

-- TERCEROS
CREATE TABLE terceros (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id    UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    full_name     VARCHAR(300) NOT NULL,
    id_type       VARCHAR(20)  NOT NULL DEFAULT 'CC'
                      CHECK (id_type IN ('NIT','CC','CE','PAS','NUIP')),
    id_number     VARCHAR(30)  NOT NULL,
    address       TEXT,
    phone         VARCHAR(30),
    email         VARCHAR(200),
    regimen       VARCHAR(20)  DEFAULT 'simplificado',
    es_declarante BOOLEAN      DEFAULT FALSE,
    ciudad        VARCHAR(100),
    created_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, id_type, id_number)
);
CREATE INDEX idx_terceros_company ON terceros(company_id);

-- CONSECUTIVOS POR TERCERO
CREATE TABLE tercero_consecutivos (
    id             UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id     UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    tercero_id     UUID NOT NULL REFERENCES terceros(id) ON DELETE CASCADE,
    current_number INTEGER NOT NULL DEFAULT 0,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, tercero_id)
);

-- CONSECUTIVOS GLOBALES
CREATE TABLE consecutives (
    id             UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id     UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    doc_type       VARCHAR(50) NOT NULL,
    prefix         VARCHAR(20) NOT NULL DEFAULT 'CC',
    current_number INTEGER     NOT NULL DEFAULT 0,
    padding        INTEGER     NOT NULL DEFAULT 6,
    reset_yearly   BOOLEAN     NOT NULL DEFAULT FALSE,
    year_ref       INTEGER     NOT NULL DEFAULT EXTRACT(YEAR FROM NOW()),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, doc_type)
);

-- FORMAS DE PAGO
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
    user_id           UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    payment_method_id UUID NOT NULL REFERENCES payment_methods(id) ON DELETE CASCADE,
    is_default        BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (user_id, payment_method_id)
);

-- PLANTILLAS LEGALES
CREATE TABLE legal_templates (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    name        VARCHAR(200) NOT NULL,
    doc_type    VARCHAR(50)  NOT NULL,
    body        TEXT NOT NULL,
    legal_text  TEXT,
    active      BOOLEAN NOT NULL DEFAULT TRUE,
    is_default  BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- TIPOS DE CUENTA
CREATE TABLE account_types (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id  UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    name        VARCHAR(100) NOT NULL,
    description TEXT,
    active      BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(company_id, name)
);

-- TARIFAS DE RETENCIÓN DIAN
CREATE TABLE retencion_tarifas (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    doc_type        VARCHAR(30)  NOT NULL,
    descripcion     VARCHAR(200) NOT NULL,
    porcentaje      NUMERIC(5,2) NOT NULL,
    base_minima_uvt NUMERIC(8,2) NOT NULL DEFAULT 0,
    vigente         BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE(doc_type, descripcion)
);
INSERT INTO retencion_tarifas (doc_type, descripcion, porcentaje, base_minima_uvt) VALUES
('honorarios',     'Honorarios y comisiones - personas naturales declarantes',    11.00, 0),
('honorarios',     'Honorarios y comisiones - personas naturales no declarantes', 10.00, 0),
('honorarios',     'Honorarios - contratos superiores a 3.300 UVT',               11.00, 0),
('servicios',      'Servicios en general',                                          4.00, 4),
('servicios',      'Servicios de transporte de carga',                              1.00, 4),
('servicios',      'Servicios de transporte nacional de pasajeros',                 3.50, 4),
('servicios',      'Arrendamiento de bienes muebles',                               4.00, 0),
('servicios',      'Servicios de restaurante, hotel y hospedaje',                   3.50, 4),
('servicios',      'Servicios públicos',                                            2.50, 4),
('servicios',      'Servicios de vigilancia y aseo',                                2.00, 4),
('bienes',         'Compras en general',                                            2.50, 27),
('bienes',         'Compras de café pergamino o cereza',                            0.50, 160),
('bienes',         'Compras de combustibles derivados del petróleo',                0.10, 0),
('bienes',         'Compras de activos fijos por personas naturales',               1.00, 0),
('arrendamientos', 'Arrendamiento de bienes raíces (personas naturales)',           3.50, 0),
('arrendamientos', 'Arrendamiento de bienes raíces (personas jurídicas)',           4.00, 0)
ON CONFLICT (doc_type, descripcion) DO NOTHING;

-- UVT VIGENTE
CREATE TABLE uvt_vigente (
    id    UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    anio  INTEGER NOT NULL UNIQUE,
    valor NUMERIC(10,2) NOT NULL
);
INSERT INTO uvt_vigente (anio, valor) VALUES
    (2023, 42412), (2024, 47065), (2025, 49799)
ON CONFLICT (anio) DO NOTHING;

-- CUENTAS DE COBRO
CREATE TYPE account_status   AS ENUM ('pendiente','pagada','anulada');
CREATE TYPE account_doc_type AS ENUM ('servicios','bienes','honorarios','arrendamientos');

CREATE TABLE charge_accounts (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    company_id          UUID NOT NULL REFERENCES companies(id),
    user_id             UUID NOT NULL REFERENCES users(id),
    tercero_id          UUID NOT NULL REFERENCES terceros(id),
    template_id         UUID REFERENCES legal_templates(id),
    payment_method_id   UUID REFERENCES payment_methods(id),
    account_type_id     UUID REFERENCES account_types(id),
    consecutive         VARCHAR(50)      NOT NULL,
    consecutive_number  INTEGER,
    doc_type            account_doc_type NOT NULL DEFAULT 'honorarios',
    concept             TEXT             NOT NULL,
    amount              NUMERIC(18,2)    NOT NULL CHECK (amount > 0),
    amount_words        TEXT             NOT NULL,
    issue_date          DATE             NOT NULL DEFAULT CURRENT_DATE,
    status              account_status   NOT NULL DEFAULT 'pendiente',
    notes               TEXT,
    payment_type        VARCHAR(10)      DEFAULT 'contado',
    due_date            DATE,
    paid_date           DATE,
    subtotal            NUMERIC(15,2),
    retencion_pct       NUMERIC(5,2)     DEFAULT 0,
    retencion_valor     NUMERIC(15,2)    DEFAULT 0,
    retencion_tarifa_id UUID REFERENCES retencion_tarifas(id),
    total               NUMERIC(15,2),
    created_at          TIMESTAMPTZ      NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ      NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_accounts_company     ON charge_accounts(company_id);
CREATE INDEX idx_accounts_status      ON charge_accounts(status);
CREATE INDEX idx_accounts_date        ON charge_accounts(issue_date);
CREATE INDEX idx_accounts_user        ON charge_accounts(user_id);
CREATE INDEX idx_accounts_tercero     ON charge_accounts(tercero_id);
CREATE INDEX idx_accounts_consecutive ON charge_accounts(company_id, tercero_id, consecutive);

-- ÍTEMS
CREATE TABLE charge_account_items (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    account_id  UUID NOT NULL REFERENCES charge_accounts(id) ON DELETE CASCADE,
    description TEXT NOT NULL,
    quantity    NUMERIC(10,2) NOT NULL DEFAULT 1,
    unit_price  NUMERIC(15,2) NOT NULL,
    subtotal    NUMERIC(15,2) GENERATED ALWAYS AS (quantity * unit_price) STORED,
    sort_order  INTEGER       NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_items_account ON charge_account_items(account_id);

-- AUDITORÍA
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
CREATE INDEX idx_audit_company ON audit_logs(company_id);
CREATE INDEX idx_audit_user    ON audit_logs(user_id);
CREATE INDEX idx_audit_entity  ON audit_logs(entity, entity_id);
CREATE INDEX idx_audit_created ON audit_logs(created_at DESC);

-- TRIGGERS updated_at
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN NEW.updated_at = NOW(); RETURN NEW; END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_companies  BEFORE UPDATE ON companies       FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_users      BEFORE UPDATE ON users           FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_terceros   BEFORE UPDATE ON terceros        FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_templates  BEFORE UPDATE ON legal_templates FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_accounts   BEFORE UPDATE ON charge_accounts FOR EACH ROW EXECUTE FUNCTION set_updated_at();
