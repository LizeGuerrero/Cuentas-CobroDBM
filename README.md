# Cuentas de Cobro Colombia 🇨🇴

Sistema profesional para gestionar cuentas de cobro para personas naturales y empresas que no están obligadas a facturar electrónicamente en Colombia.

## Tecnologías

| Capa | Tecnología |
|------|-----------|
| Backend | Rust + Axum |
| Frontend | Vue 3 + TypeScript |
| Desktop | Tauri (Rust + Vue) |
| Base de datos | PostgreSQL 16 |
| Auth | Argon2 + JWT + Google OAuth |

## Inicio rápido (modo local)

### 1. Requisitos previos

```bash
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Node.js 20+
# PostgreSQL 16 (o usar Docker)

# Docker (recomendado para la DB)
docker --version
```

### 2. Base de datos con Docker

```bash
docker compose up postgres -d
# Esperar que esté healthy, luego aplicar migración:
docker exec -i cuentas-cobro-db psql -U admin -d cuentas_cobro < migrations/001_initial.sql
```

### 3. Configurar el backend

```bash
cd backend
cp ../.env.example ../.env
# Editar .env con tus valores (JWT_SECRET obligatorio)
```

### 4. Iniciar el backend

```bash
cd backend
cargo run --bin server
# API disponible en http://localhost:8080
# Verificar: curl http://localhost:8080/health
```

### 5. Iniciar el frontend

```bash
cd frontend
npm install
npm run dev
# Abrir http://localhost:5173
```

### 6. Crear la primera empresa

```bash
curl -X POST http://localhost:8080/companies \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Mi Empresa",
    "nit": "12345678-9",
    "legal_name": "Mi Empresa SAS",
    "master_email": "admin@miempresa.com",
    "master_full_name": "Administrador",
    "master_password": "miContraseña123"
  }'
# Guardar el "id" de la respuesta - ese es tu company_id para el login
```

### 7. Login

Ve a `http://localhost:5173/login` e ingresa:
- **ID de empresa**: el UUID del paso anterior
- **Email**: `admin@miempresa.com`
- **Contraseña**: `miContraseña123`

---

## Arquitectura

```
cuentas-cobro/
├── backend/          # API Rust + Axum
│   ├── src/
│   │   ├── handlers/ # Endpoints HTTP
│   │   ├── services/ # Lógica de negocio
│   │   ├── models/   # Structs de datos
│   │   └── middleware/ # JWT, RBAC, auditoría
│   └── Dockerfile
├── frontend/         # Vue 3 + TypeScript
│   └── src/
│       ├── views/    # Páginas
│       ├── stores/   # Pinia (estado global)
│       └── api/      # Llamadas al backend
├── desktop/          # App Tauri (opcional)
├── migrations/       # SQL de la base de datos
└── docker-compose.yml
```

## Endpoints principales

### Auth
| Método | Ruta | Descripción |
|--------|------|-------------|
| POST | `/auth/login` | Login email + contraseña |
| POST | `/auth/google` | Login Google OAuth |
| GET  | `/auth/capabilities` | ¿OAuth disponible? |

### Cuentas de cobro
| Método | Ruta | Descripción |
|--------|------|-------------|
| GET    | `/accounts` | Listar (con filtros) |
| POST   | `/accounts` | Crear cuenta |
| GET    | `/accounts/:id` | Ver detalle |
| PUT    | `/accounts/:id` | Editar |
| PATCH  | `/accounts/:id/status` | Cambiar estado |
| DELETE | `/accounts/:id` | Eliminar |
| GET    | `/accounts/:id/download?format=pdf` | Descargar PDF |
| GET    | `/accounts/:id/download?format=xml` | Descargar XML |
| GET    | `/accounts/export/csv` | Exportar todo CSV |

### Dashboard
| Método | Ruta | Descripción |
|--------|------|-------------|
| GET | `/reports/dashboard` | Métricas globales |
| GET | `/reports/by-user` | Reporte por usuario |
| GET | `/reports/audit` | Log de auditoría |

## Roles predeterminados

| Rol | Descripción |
|-----|-------------|
| **Master** | Acceso total. Primer usuario de la empresa. |
| Configurable | Crear cualquier combinación de permisos vía `/roles` |

## Permisos disponibles

```
create_accounts      edit_accounts       delete_accounts
view_accounts        change_status       generate_reports
manage_users         manage_roles        configure_consecutives
modify_dates         modify_consecutives manage_templates
manage_payment_methods invite_users      view_audit
```

## Fundamento legal (Colombia)

El sistema incluye por defecto el texto legal exigido:

> *"De conformidad con el artículo 615 y 616-2 del Estatuto Tributario y la Resolución 000042 de 2020 de la DIAN, la persona natural cuyos ingresos no superan los topes establecidos en UVT no está obligada a expedir factura electrónica..."*

Este texto es configurable desde **Plantillas legales** en el panel de administración.

## Migración a servidor dedicado

```bash
# Solo cambiar DATABASE_URL en .env:
DATABASE_URL=postgresql://usuario:password@ip-servidor:5432/cuentas_cobro

# Con Docker Compose completo:
docker compose up -d
```

## App de escritorio (Tauri)

> **Importante en Windows:** Tauri ejecuta el frontend como proceso separado.
> Debes tener dos terminales abiertas.

### Paso 1 — Instalar dependencias del frontend (solo la primera vez)

```powershell
cd frontend
npm install
```

### Paso 2 — Terminal 1: iniciar el frontend

```powershell
cd frontend
npm run dev
# Debe mostrar: Local: http://localhost:5173/
# Dejar esta terminal abierta
```

### Paso 3 — Terminal 2: iniciar Tauri

```powershell
# Instalar Tauri CLI (solo la primera vez)
cargo install tauri-cli --version "^2"

cd desktop
cargo tauri dev
```

### Build final (instalador .exe)

```powershell
# Terminal 1
cd frontend && npm run build

# Terminal 2
cd desktop && cargo tauri build
# El instalador queda en: desktop/target/release/bundle/
```

---

## Licencia

Proyecto privado. Todos los derechos reservados.
