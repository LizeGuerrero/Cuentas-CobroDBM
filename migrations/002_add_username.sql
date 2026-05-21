-- Agregar columna username a users
ALTER TABLE users ADD COLUMN IF NOT EXISTS username VARCHAR(50);

-- Índice único: username único en todo el sistema (no por empresa)
CREATE UNIQUE INDEX IF NOT EXISTS idx_users_username ON users(username)
    WHERE username IS NOT NULL;

-- Para usuarios existentes, generar username desde email (parte antes del @)
UPDATE users SET username = LOWER(SPLIT_PART(email, '@', 1))
WHERE username IS NULL;
