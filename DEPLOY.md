# Guía de Deploy — Cuentas de Cobro

Arquitectura de producción:
- **Neon** → Base de datos PostgreSQL (gratis)
- **Render** → Backend Rust (gratis)
- **Vercel** → Frontend Vue (gratis)

---

## 1. Base de datos en Neon

1. Crear cuenta en https://neon.tech
2. **New Project** → nombrar `cuentas-cobro`
3. Copiar la `Connection string` (formato `postgresql://...@...neon.tech/...?sslmode=require`)
4. Ir a **SQL Editor** y pegar todo el contenido de `docker/init.sql`
5. Ejecutar → las tablas quedan creadas

---

## 2. Backend en Render

1. Subir el código a GitHub (solo la carpeta `backend/` o el repo completo)
2. Crear cuenta en https://render.com
3. **New → Web Service** → conectar el repo
4. Configurar:
   - **Root Directory:** `backend`
   - **Environment:** `Docker`
   - **Dockerfile Path:** `./Dockerfile`
5. Agregar variables de entorno:

| Variable | Valor |
|----------|-------|
| `DATABASE_URL` | La connection string de Neon |
| `JWT_SECRET` | Genera uno: `openssl rand -base64 64` |
| `FRONTEND_URL` | `https://tu-proyecto.vercel.app` |
| `HOST` | `0.0.0.0` |
| `PORT` | `8080` |
| `RUST_LOG` | `info` |

6. Deploy → esperar ~5 minutos (Rust compila lento la primera vez)
7. Copiar la URL que Render asigna: `https://cuentas-cobro-xxx.onrender.com`

> ⚠️ El plan gratuito de Render "duerme" después de 15 min sin peticiones.
> La primera petición tarda ~30 segundos en despertar. Para presentación escolar está bien.

---

## 3. Frontend en Vercel

1. Subir el código a GitHub (carpeta `frontend/`)
2. Crear cuenta en https://vercel.com
3. **New Project** → importar el repo
4. Configurar:
   - **Root Directory:** `frontend`
   - **Framework Preset:** `Vite`
   - **Build Command:** `npm run build`
   - **Output Directory:** `dist`
5. Agregar variable de entorno:

| Variable | Valor |
|----------|-------|
| `VITE_API_URL` | `https://cuentas-cobro-xxx.onrender.com` |

6. Deploy → listo en ~2 minutos

---

## 4. Verificar que funciona

1. Abrir la URL de Vercel
2. Registrar una empresa nueva
3. Crear un tercero y una cuenta de cobro
4. Descargar el PDF

---

## Solución de problemas comunes

**Error CORS en producción:**
Verificar que `FRONTEND_URL` en Render tenga exactamente la URL de Vercel (sin `/` al final).

**Backend no responde:**
El plan gratuito de Render duerme. Hacer una petición y esperar 30 segundos.

**Error de SSL con Neon:**
La `DATABASE_URL` debe terminar en `?sslmode=require`.

**Las tablas no existen:**
Ejecutar el `docker/init.sql` en el SQL Editor de Neon.
