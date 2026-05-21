use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::Config,
    error::{ApiResult, AppError},
    models::audit_log::actions,
    services::{audit_service, auth_service},
};

// ── Login con username + password (como Wompi) ───────────────

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

pub async fn login(
    State((pool, cfg)): State<(PgPool, Config)>,
    Json(req): Json<LoginRequest>,
) -> ApiResult<Json<auth_service::AuthResponse>> {
    let username = req.username.trim().to_lowercase();

    // Buscar usuario por username (único en todo el sistema)
    let user = sqlx::query!(
        r#"SELECT u.id, u.company_id, u.email, u.password_hash, u.full_name, u.active
           FROM users u
           WHERE LOWER(u.username) = $1"#,
        username
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Usuario o contraseña incorrectos".into()))?;

    if !user.active {
        return Err(AppError::Unauthorized("Usuario inactivo. Contacta al administrador.".into()));
    }

    let hash = user.password_hash.as_deref()
        .ok_or_else(|| AppError::Unauthorized("Usa Google para iniciar sesión".into()))?;

    if !auth_service::verify_password(&req.password, hash)? {
        return Err(AppError::Unauthorized("Usuario o contraseña incorrectos".into()));
    }

    // Actualizar last_login
    sqlx::query!("UPDATE users SET last_login = NOW() WHERE id = $1", user.id)
        .execute(&pool).await?;

    let roles = auth_service::get_user_role_names(&pool, user.id).await?;
    let token = auth_service::generate_jwt(
        user.id, user.company_id, &user.email,
        roles.clone(), &cfg.jwt_secret, cfg.jwt_expires_hours,
    )?;

    // Obtener nombre de empresa
    let company_name = sqlx::query_scalar!(
        "SELECT name FROM companies WHERE id = $1", user.company_id
    )
    .fetch_one(&pool).await.unwrap_or_default();

    audit_service::log(
        &pool, Some(user.company_id), Some(user.id),
        actions::LOGIN, "users", Some(user.id),
        Some(serde_json::json!({ "method": "password", "username": username })), None,
    ).await.ok();

    Ok(Json(auth_service::AuthResponse {
        token,
        user_id:      user.id,
        company_id:   user.company_id,
        email:        user.email,
        full_name:    user.full_name,
        roles,
    }))
}

// ── Verificar disponibilidad de username ─────────────────────

#[derive(Serialize)]
pub struct UsernameCheckResponse {
    pub available: bool,
    pub username:  String,
}

pub async fn check_username(
    State((pool, _)): State<(PgPool, Config)>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> ApiResult<Json<UsernameCheckResponse>> {
    let username = params.get("username")
        .ok_or_else(|| AppError::Validation("username requerido".into()))?
        .trim().to_lowercase();

    if username.len() < 3 {
        return Ok(Json(UsernameCheckResponse { available: false, username }));
    }

    // Solo letras, números, puntos y guiones bajos
    if !username.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '_') {
        return Ok(Json(UsernameCheckResponse { available: false, username }));
    }

    let taken = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM users WHERE LOWER(username) = $1) AS \"exists!\"",
        username
    )
    .fetch_one(&pool).await?;

    Ok(Json(UsernameCheckResponse { available: !taken, username }))
}

// ── Google OAuth ──────────────────────────────────────────────

#[derive(Deserialize)]
pub struct GoogleLoginRequest {
    pub username: String,
    pub id_token: String,
}

pub async fn login_google(
    State((pool, cfg)): State<(PgPool, Config)>,
    Json(req): Json<GoogleLoginRequest>,
) -> ApiResult<Json<auth_service::AuthResponse>> {
    if !cfg.google_oauth_enabled() {
        return Err(AppError::Validation("Google OAuth no está habilitado".into()));
    }

    let username = req.username.trim().to_lowercase();
    let info = auth_service::verify_google_token(&req.id_token).await?;

    let user = sqlx::query!(
        "SELECT id, company_id, email, full_name, active FROM users WHERE LOWER(username) = $1",
        username
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Usuario no encontrado".into()))?;

    if !user.active {
        return Err(AppError::Unauthorized("Usuario inactivo".into()));
    }

    if !user.email.to_lowercase().eq(&info.email.to_lowercase()) {
        return Err(AppError::Unauthorized("El email de Google no coincide con este usuario".into()));
    }

    sqlx::query!(
        "UPDATE users SET google_id = $1, last_login = NOW() WHERE id = $2",
        info.sub, user.id
    ).execute(&pool).await?;

    let roles = auth_service::get_user_role_names(&pool, user.id).await?;
    let token = auth_service::generate_jwt(
        user.id, user.company_id, &user.email,
        roles.clone(), &cfg.jwt_secret, cfg.jwt_expires_hours,
    )?;

    Ok(Json(auth_service::AuthResponse {
        token,
        user_id: user.id, company_id: user.company_id,
        email: user.email, full_name: user.full_name, roles,
    }))
}

#[derive(Serialize)]
pub struct ServerCapabilities { pub google_oauth: bool }

pub async fn capabilities(State((_, cfg)): State<(PgPool, Config)>) -> Json<ServerCapabilities> {
    Json(ServerCapabilities { google_oauth: cfg.google_oauth_enabled() })
}
