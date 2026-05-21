use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::Config,
    error::{ApiResult, AppError},
    middleware::auth::Claims,
    models::role::{CreateRoleRequest, Role},
    require_permission,
    services::audit_service,
    models::audit_log::actions,
};

pub async fn list(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Vec<Role>>> {
    require_permission!(&pool, &claims, "manage_roles");
    let roles = sqlx::query_as!(
        Role,
        "SELECT * FROM roles WHERE company_id = $1 ORDER BY name",
        claims.company_id
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(roles))
}

pub async fn create(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Json(req): Json<CreateRoleRequest>,
) -> ApiResult<(StatusCode, Json<Role>)> {
    require_permission!(&pool, &claims, "manage_roles");

    let mut tx = pool.begin().await?;

    let role = sqlx::query_as!(
        Role,
        "INSERT INTO roles (company_id, name, description) VALUES ($1, $2, $3) RETURNING *",
        claims.company_id,
        req.name,
        req.description
    )
    .fetch_one(&mut *tx)
    .await?;

    // Asignar permisos por código
    for code in &req.permission_codes {
        sqlx::query!(
            r#"
            INSERT INTO role_permissions (role_id, permission_id)
            SELECT $1, id FROM permissions WHERE code = $2
            ON CONFLICT DO NOTHING
            "#,
            role.id,
            code
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    audit_service::log(
        &pool,
        Some(claims.company_id),
        Some(claims.sub),
        actions::CHANGE_ROLE,
        "roles",
        Some(role.id),
        Some(serde_json::json!({ "nombre": req.name, "permisos": req.permission_codes })),
        None,
    )
    .await
    .ok();

    Ok((StatusCode::CREATED, Json(role)))
}

pub async fn delete(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    require_permission!(&pool, &claims, "manage_roles");

    // No permitir eliminar el rol Master
    let is_master: bool = sqlx::query_scalar!(
        "SELECT is_master FROM roles WHERE id = $1 AND company_id = $2",
        id,
        claims.company_id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Rol no encontrado".into()))?;

    if is_master {
        return Err(AppError::Forbidden("El rol Master no puede eliminarse".into()));
    }

    sqlx::query!(
        "DELETE FROM roles WHERE id = $1 AND company_id = $2",
        id,
        claims.company_id
    )
    .execute(&pool)
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Obtener permisos de un rol
pub async fn permissions(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<serde_json::Value>> {
    require_permission!(&pool, &claims, "manage_roles");

    let perms: Vec<_> = sqlx::query!(
        r#"
        SELECT p.code, p.description, p.module,
               rp.force_auto_date, rp.force_auto_consecutive
        FROM role_permissions rp
        JOIN permissions p ON p.id = rp.permission_id
        WHERE rp.role_id = $1
        ORDER BY p.module, p.code
        "#,
        id
    )
    .fetch_all(&pool)
    .await?;

    let result = perms
        .into_iter()
        .map(|p| {
            serde_json::json!({
                "code": p.code,
                "description": p.description,
                "module": p.module,
                "force_auto_date": p.force_auto_date,
                "force_auto_consecutive": p.force_auto_consecutive,
            })
        })
        .collect::<Vec<_>>();

    Ok(Json(serde_json::json!({ "permissions": result })))
}

/// Asignar rol a usuario
pub async fn assign_to_user(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<StatusCode> {
    require_permission!(&pool, &claims, "manage_roles");

    let user_id: Uuid = body["user_id"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| AppError::Validation("user_id inválido".into()))?;

    let role_id: Uuid = body["role_id"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| AppError::Validation("role_id inválido".into()))?;

    // Verificar que el usuario y rol pertenecen a la empresa
    let user_ok = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM users WHERE id=$1 AND company_id=$2) AS \"exists!\"",
        user_id,
        claims.company_id
    )
    .fetch_one(&pool)
    .await?;

    if !user_ok {
        return Err(AppError::NotFound("Usuario no encontrado en esta empresa".into()));
    }

    sqlx::query!(
        "INSERT INTO user_roles (user_id, role_id, assigned_by) VALUES ($1, $2, $3)
         ON CONFLICT (user_id, role_id) DO NOTHING",
        user_id,
        role_id,
        claims.sub
    )
    .execute(&pool)
    .await?;

    Ok(StatusCode::NO_CONTENT)
}
