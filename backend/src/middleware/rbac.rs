use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::middleware::auth::Claims;

/// Verifica si un usuario tiene un permiso específico
pub async fn has_permission(
    pool: &PgPool,
    user_id: Uuid,
    permission_code: &str,
) -> Result<bool, AppError> {
    let result = sqlx::query_scalar!(
        r#"
        SELECT EXISTS(
            SELECT 1
            FROM user_roles ur
            JOIN roles r ON r.id = ur.role_id
            LEFT JOIN role_permissions rp ON rp.role_id = ur.role_id
            LEFT JOIN permissions p ON p.id = rp.permission_id
            WHERE ur.user_id = $1
              AND (r.is_master = TRUE OR p.code = $2)
        ) AS "exists!"
        "#,
        user_id,
        permission_code
    )
    .fetch_one(pool)
    .await?;

    Ok(result)
}

/// Requiere un permiso o retorna 403
pub async fn require(
    pool: &PgPool,
    claims: &Claims,
    permission_code: &str,
) -> Result<(), AppError> {
    if !has_permission(pool, claims.sub, permission_code).await? {
        return Err(AppError::Forbidden(format!(
            "Permiso requerido: {}",
            permission_code
        )));
    }
    Ok(())
}

/// Verifica si el rol del usuario fuerza fecha automática
pub async fn forces_auto_date(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
    let result = sqlx::query_scalar!(
        r#"
        SELECT EXISTS(
            SELECT 1
            FROM user_roles ur
            JOIN role_permissions rp ON rp.role_id = ur.role_id
            WHERE ur.user_id = $1 AND rp.force_auto_date = TRUE
        ) AS "exists!"
        "#,
        user_id
    )
    .fetch_one(pool)
    .await?;
    Ok(result)
}

/// Verifica si el rol fuerza consecutivo automático
pub async fn forces_auto_consecutive(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
    let result = sqlx::query_scalar!(
        r#"
        SELECT EXISTS(
            SELECT 1
            FROM user_roles ur
            JOIN role_permissions rp ON rp.role_id = ur.role_id
            WHERE ur.user_id = $1 AND rp.force_auto_consecutive = TRUE
        ) AS "exists!"
        "#,
        user_id
    )
    .fetch_one(pool)
    .await?;
    Ok(result)
}

/// Macro para requerir permiso en handlers
#[macro_export]
macro_rules! require_permission {
    ($pool:expr, $claims:expr, $perm:expr) => {
        $crate::middleware::rbac::require($pool, $claims, $perm).await?
    };
}
