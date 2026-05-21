use axum::{extract::State, http::StatusCode, Json};
use rand::Rng;
use sqlx::PgPool;

use crate::{
    config::Config,
    error::{ApiResult, AppError},
    middleware::auth::Claims,
    models::company::{Company, CreateCompanyRequest, RegisterStep3},
    services::auth_service,
};

// ── Constantes de plantilla por defecto ──────────────────────
const DEFAULT_BODY: &str = "\
CUENTA DE COBRO No. {{consecutivo}}

Fecha: {{fecha}}

DATOS DEL EMISOR
{{empresa}}
NIT: {{nit_empresa}}
{{direccion}}
{{telefono}}

SEÑORES
{{tercero}}
Identificación: {{nit_tercero}}

El suscrito {{tercero}} se permite cobrar la siguiente suma:

CONCEPTO
{{concepto}}

VALOR: $ {{valor}}
SON: {{valor_letras}}

FORMA DE PAGO: {{forma_pago}}

{{texto_legal}}";

const DEFAULT_LEGAL_TEXT: &str = "\
De conformidad con el artículo 615 y 616-2 del Estatuto Tributario y la Resolución \
000042 de 2020 de la DIAN, el presente documento es válido como soporte de pago \
para personas no obligadas a facturar electrónicamente.";

// ── Registro completo en un paso (API / Bruno) ───────────────

pub async fn create_company(
    State((pool, _cfg)): State<(PgPool, Config)>,
    Json(req): Json<CreateCompanyRequest>,
) -> ApiResult<Json<serde_json::Value>> {

    // 1. Verificar NIT único
    let nit_exists = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM companies WHERE nit=$1) AS \"exists!\"",
        req.nit
    ).fetch_one(&pool).await?;
    if nit_exists {
        return Err(AppError::Conflict("Ya existe una empresa con ese NIT".into()));
    }

    // 2. Verificar username único
    let username = req.master_username.trim().to_lowercase();
    let user_exists = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM users WHERE LOWER(username)=$1) AS \"exists!\"",
        username
    ).fetch_one(&pool).await?;
    if user_exists {
        return Err(AppError::Conflict(format!(
            "El usuario '{}' ya está en uso", username
        )));
    }

    let company_type = req.company_type.as_deref().unwrap_or("juridica");
    let regime       = req.regime.as_deref().unwrap_or("simplificado");

    let mut tx = pool.begin().await?;

    // 3. Crear empresa
    let company = sqlx::query_as!(
        Company,
        r#"INSERT INTO companies
               (name, nit, legal_name, commercial_name, company_type, regime,
                address, city, phone, email, contact_name)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
           RETURNING *"#,
        req.name, req.nit, req.legal_name, req.commercial_name,
        company_type, regime,
        req.address, req.city, req.phone, req.email, req.contact_name
    ).fetch_one(&mut *tx).await?;

    // 4. Rol Master con todos los permisos
    let master_role = sqlx::query!(
        r#"INSERT INTO roles (company_id, name, description, is_master)
           VALUES ($1,'Master','Acceso total al sistema',true)
           RETURNING id"#,
        company.id
    ).fetch_one(&mut *tx).await?;

    sqlx::query!(
        "INSERT INTO role_permissions (role_id, permission_id)
         SELECT $1, id FROM permissions",
        master_role.id
    ).execute(&mut *tx).await?;

    // 5. Usuario master (email_verified=true porque creó directamente)
    let pwd_hash = auth_service::hash_password(&req.master_password)?;
    let master_user = sqlx::query!(
        r#"INSERT INTO users (company_id, email, password_hash, full_name, username, email_verified)
           VALUES ($1,$2,$3,$4,$5,true)
           RETURNING id"#,
        company.id, req.master_email, pwd_hash,
        req.contact_name.as_deref().unwrap_or(&req.name),
        username
    ).fetch_one(&mut *tx).await?;

    sqlx::query!(
        "INSERT INTO user_roles (user_id, role_id) VALUES ($1,$2)",
        master_user.id, master_role.id
    ).execute(&mut *tx).await?;

    // 6. Consecutivos iniciales
    sqlx::query!(
        r#"INSERT INTO consecutives (company_id, doc_type, prefix, current_number, padding)
           VALUES ($1,'honorarios','CC',0,6),
                  ($1,'servicios','CS',0,6),
                  ($1,'bienes','CB',0,6),
                  ($1,'arrendamientos','CA',0,6)"#,
        company.id
    ).execute(&mut *tx).await?;

    // 7. Formas de pago iniciales
    sqlx::query!(
        r#"INSERT INTO payment_methods (company_id, name) VALUES
           ($1,'Efectivo'),($1,'Transferencia bancaria'),
           ($1,'Cheque'),  ($1,'Crédito (pendiente de pago)')"#,
        company.id
    ).execute(&mut *tx).await?;

    // 8. Plantilla legal por defecto
    sqlx::query!(
        r#"INSERT INTO legal_templates
               (company_id, name, doc_type, body, legal_text, is_default)
           VALUES ($1,'Plantilla general','honorarios',$2,$3,true)"#,
        company.id, DEFAULT_BODY, DEFAULT_LEGAL_TEXT
    ).execute(&mut *tx).await?;

    // 9. Tipos de cuenta por defecto
    sqlx::query!(
        r#"INSERT INTO account_types (company_id, name, description) VALUES
           ($1,'Honorarios profesionales','Servicios profesionales independientes'),
           ($1,'Prestación de servicios', 'Servicios generales o técnicos'),
           ($1,'Compra de bienes',        'Adquisición de productos o materiales'),
           ($1,'Arrendamiento',           'Pago de alquiler de bienes muebles o inmuebles')"#,
        company.id
    ).execute(&mut *tx).await?;

    tx.commit().await?;

    tracing::info!("Empresa creada: {} ({}) tipo={}", company.name, company.nit, company_type);

    Ok(Json(serde_json::json!({
        "company_id": company.id,
        "name":       company.name,
        "nit":        company.nit,
        "type":       company_type,
        "message":    "Empresa creada exitosamente. Ya puedes iniciar sesión.",
        "username":   username,
    })))
}

// ── Registro paso 1: crear usuario temporal ──────────────────
// Guarda el usuario sin empresa — luego se completa en paso 3

pub async fn register_step1(
    State((pool, cfg)): State<(PgPool, Config)>,
    Json(req): Json<crate::models::company::RegisterStep1>,
) -> ApiResult<(StatusCode, Json<serde_json::Value>)> {

    let username = req.username.trim().to_lowercase();
    let email    = req.email.trim().to_lowercase();

    // Validaciones
    if username.len() < 3 {
        return Err(AppError::Validation("El usuario debe tener al menos 3 caracteres".into()));
    }
    if !username.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '_') {
        return Err(AppError::Validation(
            "El usuario solo puede contener letras, números, puntos y guiones bajos".into()
        ));
    }

    let user_exists = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM users WHERE LOWER(username)=$1) AS \"exists!\"",
        username
    ).fetch_one(&pool).await?;
    if user_exists {
        return Err(AppError::Conflict(format!("El usuario '{}' ya está en uso", username)));
    }

    let email_exists = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM users WHERE LOWER(email)=$1) AS \"exists!\"",
        email
    ).fetch_one(&pool).await?;
    if email_exists {
        return Err(AppError::Conflict("Ya existe una cuenta con ese correo".into()));
    }

    // Generar código de verificación
    let code: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Uniform::new(0, 10))
        .take(6)
        .map(|d| d.to_string())
        .collect();

    let pwd_hash = auth_service::hash_password(&req.password)?;

    // Crear usuario temporal (sin company_id — se completa en paso 3)
    // Usamos una empresa fantasma temporal identificada por UUID nulo
    // En su lugar guardamos en una tabla de registro pendiente
    sqlx::query!(
        r#"INSERT INTO pending_registrations
               (username, email, password_hash, whatsapp, verify_code, expires_at)
           VALUES ($1,$2,$3,$4,$5, NOW() + INTERVAL '30 minutes')
           ON CONFLICT (email) DO UPDATE
           SET username=EXCLUDED.username, password_hash=EXCLUDED.password_hash,
               verify_code=EXCLUDED.verify_code, expires_at=EXCLUDED.expires_at"#,
        username, email, pwd_hash,
        req.whatsapp.as_deref().unwrap_or(""),
        code
    ).execute(&pool).await?;

    // Enviar código si hay SMTP configurado
    let email_sent = false; // TODO: implementar cuando se configure SMTP

    Ok((StatusCode::CREATED, Json(serde_json::json!({
        "step":       2,
        "email":      email,
        "email_sent": email_sent,
        "code_hint":  if email_sent { None } else { Some(&code) }, // solo en dev sin SMTP
        "message":    if email_sent {
            "Código enviado a tu correo"
        } else {
            "Código generado (modo desarrollo - sin SMTP)"
        }
    }))))
}

// ── Registro paso 2: verificar código ────────────────────────

pub async fn register_verify(
    State((pool, _)): State<(PgPool, Config)>,
    Json(req): Json<serde_json::Value>,
) -> ApiResult<Json<serde_json::Value>> {

    let email = req["email"].as_str()
        .ok_or_else(|| AppError::Validation("email requerido".into()))?
        .to_lowercase();
    let code  = req["code"].as_str()
        .ok_or_else(|| AppError::Validation("code requerido".into()))?;

    let reg = sqlx::query!(
        "SELECT id, verify_code FROM pending_registrations
         WHERE LOWER(email)=$1 AND expires_at > NOW()",
        email
    ).fetch_optional(&pool).await?
     .ok_or_else(|| AppError::Validation("Código expirado o email no encontrado".into()))?;

    if reg.verify_code.as_deref() != Some(code) {
        return Err(AppError::Validation("Código incorrecto".into()));
    }

    // Marcar como verificado
    sqlx::query!(
        "UPDATE pending_registrations SET verified=true WHERE id=$1",
        reg.id
    ).execute(&pool).await?;

    Ok(Json(serde_json::json!({
        "step":    3,
        "email":   email,
        "verified": true,
    })))
}

// ── Registro paso 3: datos del negocio ───────────────────────

pub async fn register_step3(
    State((pool, cfg)): State<(PgPool, Config)>,
    Json(req): Json<RegisterStep3>,
) -> ApiResult<Json<serde_json::Value>> {

    // Determinar nombre, NIT y tipo según el tipo de registrante
    let (name, nit, legal_name, contact_name) = match req.company_type.as_str() {
        "natural" => {
            let fname = req.first_name.as_deref().unwrap_or("").trim().to_string();
            let sname = req.second_name.as_deref().unwrap_or("").trim().to_string();
            let fsur  = req.first_surname.as_deref().unwrap_or("").trim().to_string();
            let ssur  = req.second_surname.as_deref().unwrap_or("").trim().to_string();
            let full  = [fname.as_str(), sname.as_str(), fsur.as_str(), ssur.as_str()]
                .iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" ");
            let commercial = req.commercial_name.clone().unwrap_or_else(|| full.clone());
            let cedula = req.cedula.clone().unwrap_or_default();
            (commercial, cedula, full.clone(), Some(full))
        }
        _ => { // juridica
            let lname = req.legal_name.clone().unwrap_or_default();
            let nit   = req.nit.clone().unwrap_or_default();
            let cname = req.company_name.clone().unwrap_or_else(|| lname.clone());
            (cname, nit, lname, None)
        }
    };

    if name.is_empty() || nit.is_empty() {
        return Err(AppError::Validation("Faltan datos obligatorios del negocio".into()));
    }

    // Buscar el registro pendiente (con o sin verificación según SMTP)
    let email = req.email.clone()
        .ok_or_else(|| AppError::Validation("email requerido".into()))?
        .to_lowercase();

    struct PendingReg {
        username:      String,
        password_hash: String,
        whatsapp:      Option<String>,
    }

    let row = sqlx::query!(
        "SELECT username, password_hash, whatsapp, verified
         FROM pending_registrations WHERE LOWER(email)=$1",
        email
    ).fetch_optional(&pool).await?
     .ok_or_else(|| AppError::Validation("Email no encontrado. Vuelve al paso 1".into()))?;

    if cfg.smtp_enabled() && !row.verified {
        return Err(AppError::Validation("Debes verificar tu correo primero".into()));
    }

    let pending = PendingReg {
        username:      row.username,
        password_hash: row.password_hash,
        whatsapp:      row.whatsapp,
    };

    // Crear la empresa completa
    let created_username = pending.username.clone();
    let create_req = CreateCompanyRequest {
        master_username: pending.username,
        master_email:    email.clone(),
        master_password: String::new(), // ya tiene hash
        company_type:    Some(req.company_type.clone()),
        contact_name,
        cedula:          req.cedula.clone(),
        name:            name.clone(),
        nit:             nit.clone(),
        legal_name:      legal_name.clone(),
        commercial_name: req.commercial_name.clone()
            .or(req.company_name.clone()),
        regime:          Some(req.regime.clone()),
        address:         req.address.clone(),
        city:            req.city.clone(),
        phone:           req.phone.clone(),
        email:           Some(email.clone()),
    };

    // Reusar la lógica de create_company pero con hash ya existente
    create_company_from_pending(&pool, create_req, &pending.password_hash).await?;

    // Limpiar registro pendiente
    sqlx::query!(
        "DELETE FROM pending_registrations WHERE LOWER(email)=$1", email
    ).execute(&pool).await.ok();

    Ok(Json(serde_json::json!({
        "message":  "¡Cuenta creada exitosamente!",
        "username": created_username,
        "type":     req.company_type,
    })))
}

async fn create_company_from_pending(
    pool: &PgPool,
    req: CreateCompanyRequest,
    pwd_hash: &str,
) -> Result<(), AppError> {
    let nit_exists = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM companies WHERE nit=$1) AS \"exists!\"", req.nit
    ).fetch_one(pool).await?;
    if nit_exists {
        return Err(AppError::Conflict("Ya existe una empresa con ese NIT o cédula".into()));
    }

    let company_type = req.company_type.as_deref().unwrap_or("juridica");
    let regime       = req.regime.as_deref().unwrap_or("simplificado");

    let mut tx = pool.begin().await?;

    let company = sqlx::query_as!(
        Company,
        r#"INSERT INTO companies
               (name, nit, legal_name, commercial_name, company_type, regime,
                address, city, phone, email, contact_name)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
           RETURNING *"#,
        req.name, req.nit, req.legal_name, req.commercial_name,
        company_type, regime,
        req.address, req.city, req.phone, req.email, req.contact_name
    ).fetch_one(&mut *tx).await?;

    let master_role = sqlx::query!(
        r#"INSERT INTO roles (company_id, name, description, is_master)
           VALUES ($1,'Master','Acceso total',true) RETURNING id"#,
        company.id
    ).fetch_one(&mut *tx).await?;

    sqlx::query!(
        "INSERT INTO role_permissions (role_id, permission_id) SELECT $1, id FROM permissions",
        master_role.id
    ).execute(&mut *tx).await?;

    let username = req.master_username.trim().to_lowercase();
    let full_name = req.contact_name.as_deref().unwrap_or(&req.name).to_string();

    let master_user = sqlx::query!(
        r#"INSERT INTO users (company_id, email, password_hash, full_name, username, email_verified)
           VALUES ($1,$2,$3,$4,$5,true) RETURNING id"#,
        company.id, req.master_email, pwd_hash, full_name, username
    ).fetch_one(&mut *tx).await?;

    sqlx::query!(
        "INSERT INTO user_roles (user_id, role_id) VALUES ($1,$2)",
        master_user.id, master_role.id
    ).execute(&mut *tx).await?;

    sqlx::query!(
        r#"INSERT INTO consecutives (company_id, doc_type, prefix, current_number, padding)
           VALUES ($1,'honorarios','CC',0,6),($1,'servicios','CS',0,6),
                  ($1,'bienes','CB',0,6),    ($1,'arrendamientos','CA',0,6)"#,
        company.id
    ).execute(&mut *tx).await?;

    sqlx::query!(
        r#"INSERT INTO payment_methods (company_id, name) VALUES
           ($1,'Efectivo'),($1,'Transferencia bancaria'),
           ($1,'Cheque'),  ($1,'Crédito (pendiente de pago)')"#,
        company.id
    ).execute(&mut *tx).await?;

    sqlx::query!(
        r#"INSERT INTO legal_templates (company_id,name,doc_type,body,legal_text,is_default)
           VALUES ($1,'Plantilla general','honorarios',$2,$3,true)"#,
        company.id, DEFAULT_BODY, DEFAULT_LEGAL_TEXT
    ).execute(&mut *tx).await?;

    sqlx::query!(
        r#"INSERT INTO account_types (company_id, name, description) VALUES
           ($1,'Honorarios profesionales','Servicios profesionales'),
           ($1,'Prestación de servicios', 'Servicios generales'),
           ($1,'Compra de bienes',        'Adquisición de materiales'),
           ($1,'Arrendamiento',           'Pago de alquiler')"#,
        company.id
    ).execute(&mut *tx).await?;

    tx.commit().await?;
    Ok(())
}

// ── Ver empresa propia ────────────────────────────────────────

pub async fn get_company(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Company>> {
    let company = sqlx::query_as!(
        Company,
        "SELECT * FROM companies WHERE id=$1",
        claims.company_id
    ).fetch_optional(&pool).await?
     .ok_or_else(|| AppError::NotFound("Empresa no encontrada".into()))?;
    Ok(Json(company))
}
