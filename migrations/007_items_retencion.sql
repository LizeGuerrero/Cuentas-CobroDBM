-- migrations/007_items_retencion.sql

-- ── Ítems de la cuenta de cobro ──────────────────────────────
CREATE TABLE IF NOT EXISTS charge_account_items (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    account_id      UUID NOT NULL REFERENCES charge_accounts(id) ON DELETE CASCADE,
    description     TEXT NOT NULL,
    quantity        NUMERIC(10,2) NOT NULL DEFAULT 1,
    unit_price      NUMERIC(15,2) NOT NULL,
    subtotal        NUMERIC(15,2) GENERATED ALWAYS AS (quantity * unit_price) STORED,
    sort_order      INTEGER NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_items_account ON charge_account_items(account_id);

-- ── Tabla de tarifas de retención DIAN ───────────────────────
-- Configurable por el admin cuando hay reforma tributaria
CREATE TABLE IF NOT EXISTS retencion_tarifas (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    doc_type        VARCHAR(30) NOT NULL,   -- honorarios, servicios, bienes, arrendamientos
    descripcion     VARCHAR(200) NOT NULL,
    porcentaje      NUMERIC(5,2) NOT NULL,  -- ej: 3.50
    base_minima_uvt NUMERIC(8,2) NOT NULL DEFAULT 0, -- base mínima en UVT (0 = siempre aplica)
    vigente         BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(doc_type, descripcion)
);

-- Tarifas vigentes 2024-2025 (Reforma Tributaria Ley 2277/2022)
INSERT INTO retencion_tarifas (doc_type, descripcion, porcentaje, base_minima_uvt) VALUES
-- Honorarios (personas naturales declarantes de renta)
('honorarios', 'Honorarios y comisiones - personas naturales declarantes',      11.00, 0),
('honorarios', 'Honorarios y comisiones - personas naturales no declarantes',   10.00, 0),
('honorarios', 'Honorarios - contratos superiores a 3.300 UVT',                 11.00, 0),
-- Servicios
('servicios',  'Servicios en general',                                            4.00, 4),
('servicios',  'Servicios de transporte de carga',                                1.00, 4),
('servicios',  'Servicios de transporte nacional de pasajeros',                   3.50, 4),
('servicios',  'Arrendamiento de bienes muebles',                                 4.00, 0),
('servicios',  'Servicios de restaurante, hotel y hospedaje',                     3.50, 4),
('servicios',  'Servicios públicos',                                              2.50, 4),
('servicios',  'Servicios de vigilancia y aseo',                                  2.00, 4),
-- Compras de bienes
('bienes',     'Compras en general',                                              2.50, 27),
('bienes',     'Compras de café pergamino o cereza',                              0.50, 160),
('bienes',     'Compras de combustibles derivados del petróleo',                  0.10, 0),
('bienes',     'Compras de activos fijos por personas naturales',                 1.00, 0),
-- Arrendamiento
('arrendamientos', 'Arrendamiento de bienes raíces (personas naturales)',         3.50, 0),
('arrendamientos', 'Arrendamiento de bienes raíces (personas jurídicas)',         4.00, 0)
ON CONFLICT (doc_type, descripcion) DO NOTHING;

-- UVT vigente (actualizable por admin)
CREATE TABLE IF NOT EXISTS uvt_vigente (
    id      UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    anio    INTEGER NOT NULL UNIQUE,
    valor   NUMERIC(10,2) NOT NULL
);
INSERT INTO uvt_vigente (anio, valor) VALUES
    (2023, 42412),
    (2024, 47065),
    (2025, 49799)
ON CONFLICT (anio) DO NOTHING;

-- ── Cambios en charge_accounts ────────────────────────────────
-- Tipo de pago: contado o crédito
ALTER TABLE charge_accounts
    ADD COLUMN IF NOT EXISTS payment_type     VARCHAR(10) DEFAULT 'contado', -- contado | credito
    ADD COLUMN IF NOT EXISTS due_date         DATE,         -- fecha de vencimiento (crédito)
    ADD COLUMN IF NOT EXISTS paid_date        DATE,         -- fecha real de pago
    ADD COLUMN IF NOT EXISTS subtotal         NUMERIC(15,2),
    ADD COLUMN IF NOT EXISTS retencion_pct    NUMERIC(5,2) DEFAULT 0,
    ADD COLUMN IF NOT EXISTS retencion_valor  NUMERIC(15,2) DEFAULT 0,
    ADD COLUMN IF NOT EXISTS retencion_tarifa_id UUID REFERENCES retencion_tarifas(id),
    ADD COLUMN IF NOT EXISTS total            NUMERIC(15,2);

-- Agregar régimen al tercero (para calcular retención)
ALTER TABLE terceros
    ADD COLUMN IF NOT EXISTS regimen         VARCHAR(20) DEFAULT 'simplificado', -- simplificado | comun
    ADD COLUMN IF NOT EXISTS es_declarante   BOOLEAN DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS ciudad          VARCHAR(100);
