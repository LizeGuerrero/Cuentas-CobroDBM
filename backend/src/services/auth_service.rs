use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::Claims,
};

// ── Hashing ──────────────────────────────────────────────────

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Hash error: {}", e)))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Hash parse error: {}", e)))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

// ── JWT ──────────────────────────────────────────────────────

pub fn generate_jwt(
    user_id: Uuid,
    company_id: Uuid,
    email: &str,
    roles: Vec<String>,
    secret: &str,
    expires_hours: i64,
) -> Result<String, AppError> {
    let now = Utc::now();
    let claims = Claims {
        sub: user_id,
        company_id,
        email: email.to_string(),
        roles,
        exp: (now + Duration::hours(expires_hours)).timestamp() as usize,
        iat: now.timestamp() as usize,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(AppError::Jwt)
}

pub fn decode_jwt(token: &str, secret: &str) -> Result<Claims, AppError> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(AppError::Jwt)?;
    Ok(data.claims)
}

// ── Login local ──────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub company_id: Uuid,
    pub email:      String,
    pub password:   String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token:      String,
    pub user_id:    Uuid,
    pub company_id: Uuid,
    pub email:      String,
    pub full_name:  String,
    pub roles:      Vec<String>,
}

pub async fn login_local(
    pool: &PgPool,
    req: &LoginRequest,
    secret: &str,
    expires_hours: i64,
) -> Result<AuthResponse, AppError> {
    let user = sqlx::query!(
        "SELECT id, company_id, email, full_name, password_hash, active
         FROM users
         WHERE email = $1 AND company_id = $2",
        req.email,
        req.company_id
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Credenciales inválidas".into()))?;

    if !user.active {
        return Err(AppError::Unauthorized("Usuario inactivo".into()));
    }

    let hash = user
        .password_hash
        .as_deref()
        .ok_or_else(|| AppError::Unauthorized("Use Google OAuth para este usuario".into()))?;

    if !verify_password(&req.password, hash)? {
        return Err(AppError::Unauthorized("Credenciales inválidas".into()));
    }

    // Obtener roles
    let roles = get_user_role_names(pool, user.id).await?;

    // Actualizar last_login
    sqlx::query!(
        "UPDATE users SET last_login = NOW() WHERE id = $1",
        user.id
    )
    .execute(pool)
    .await?;

    let token = generate_jwt(user.id, user.company_id, &user.email, roles.clone(), secret, expires_hours)?;

    Ok(AuthResponse {
        token,
        user_id: user.id,
        company_id: user.company_id,
        email: user.email,
        full_name: user.full_name,
        roles,
    })
}

// ── Google OAuth ─────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct GoogleTokenInfo {
    pub sub:            String,
    pub email:          String,
    pub name:           Option<String>,
    pub email_verified: Option<bool>,
}

pub async fn verify_google_token(id_token: &str) -> Result<GoogleTokenInfo, AppError> {
    let url = format!(
        "https://oauth2.googleapis.com/tokeninfo?id_token={}",
        id_token
    );
    let resp = reqwest::get(&url)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Google OAuth error: {}", e)))?;

    if !resp.status().is_success() {
        return Err(AppError::Unauthorized("Token de Google inválido".into()));
    }

    resp.json::<GoogleTokenInfo>()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Google parse error: {}", e)))
}

pub async fn login_google(
    pool: &PgPool,
    company_id: Uuid,
    id_token: &str,
    secret: &str,
    expires_hours: i64,
) -> Result<AuthResponse, AppError> {
    let info = verify_google_token(id_token).await?;

    if info.email_verified != Some(true) {
        return Err(AppError::Unauthorized("Email de Google no verificado".into()));
    }

    // Buscar usuario por email en la empresa
    let user = sqlx::query!(
        "SELECT id, company_id, email, full_name, active, google_id
         FROM users
         WHERE email = $1 AND company_id = $2",
        info.email,
        company_id
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized(
        "Solo usuarios invitados pueden acceder. Contacta al administrador.".into()
    ))?;

    if !user.active {
        return Err(AppError::Unauthorized("Usuario inactivo".into()));
    }

    // Vincular google_id si no estaba vinculado
    if user.google_id.is_none() {
        sqlx::query!(
            "UPDATE users SET google_id = $1, last_login = NOW() WHERE id = $2",
            info.sub,
            user.id
        )
        .execute(pool)
        .await?;
    } else {
        sqlx::query!(
            "UPDATE users SET last_login = NOW() WHERE id = $1",
            user.id
        )
        .execute(pool)
        .await?;
    }

    let roles = get_user_role_names(pool, user.id).await?;
    let token = generate_jwt(user.id, user.company_id, &user.email, roles.clone(), secret, expires_hours)?;

    Ok(AuthResponse {
        token,
        user_id: user.id,
        company_id: user.company_id,
        email: user.email,
        full_name: user.full_name,
        roles,
    })
}

// ── Helpers ──────────────────────────────────────────────────

pub async fn get_user_role_names(pool: &PgPool, user_id: Uuid) -> Result<Vec<String>, AppError> {
    let roles = sqlx::query_scalar!(
        "SELECT r.name FROM roles r
         JOIN user_roles ur ON ur.role_id = r.id
         WHERE ur.user_id = $1",
        user_id
    )
    .fetch_all(pool)
    .await?;
    Ok(roles)
}

// ── Token de invitación ──────────────────────────────────────

pub fn generate_invitation_token() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let bytes: Vec<u8> = (0..32).map(|_| rng.gen()).collect();
    hex::encode(bytes)
}
