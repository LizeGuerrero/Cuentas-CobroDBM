use axum::{extract::{Path, State}, Json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::Config,
    error::{ApiResult, AppError},
    middleware::auth::Claims,
    models::user::{UpdateUserRequest, UserResponse},
    require_permission,
};

pub async fn list(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Vec<UserResponse>>> {
    require_permission!(&pool, &claims, "manage_users");
    let users: Vec<_> = sqlx::query!(
        "SELECT id, company_id, email, username, full_name, active, last_login, created_at
         FROM users WHERE company_id = $1 ORDER BY full_name",
        claims.company_id
    )
    .fetch_all(&pool).await?;

    let resp: Vec<UserResponse> = users.into_iter().map(|u| UserResponse {
        id: u.id, company_id: u.company_id, email: u.email,
        username: u.username,
        full_name: u.full_name, active: u.active,
        last_login: u.last_login, created_at: u.created_at,
    }).collect();
    Ok(Json(resp))
}

pub async fn update(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateUserRequest>,
) -> ApiResult<Json<UserResponse>> {
    require_permission!(&pool, &claims, "manage_users");
    let u = sqlx::query!(
        "UPDATE users SET
           full_name = COALESCE($1, full_name),
           active    = COALESCE($2, active)
         WHERE id = $3 AND company_id = $4
         RETURNING id, company_id, email, username, full_name, active, last_login, created_at",
        req.full_name, req.active, id, claims.company_id
    ).fetch_optional(&pool).await?
     .ok_or_else(|| AppError::NotFound("Usuario no encontrado".into()))?;

    Ok(Json(UserResponse {
        id: u.id, company_id: u.company_id, email: u.email,
        username: u.username,
        full_name: u.full_name, active: u.active,
        last_login: u.last_login, created_at: u.created_at,
    }))
}

pub async fn me(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<UserResponse>> {
    let u = sqlx::query!(
        "SELECT id, company_id, email, username, full_name, active, last_login, created_at
         FROM users WHERE id = $1",
        claims.sub
    ).fetch_one(&pool).await?;

    Ok(Json(UserResponse {
        id: u.id, company_id: u.company_id, email: u.email,
        username: u.username,
        full_name: u.full_name, active: u.active,
        last_login: u.last_login, created_at: u.created_at,
    }))
}
