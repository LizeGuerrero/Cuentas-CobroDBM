// Ruta adicional: GET /permissions
// Lista el catálogo completo de permisos del sistema
// Agregar al router.rs:
//   .route("/permissions", get(list_permissions))

use axum::{extract::State, Json};
use sqlx::PgPool;
use crate::{config::Config, error::ApiResult, middleware::auth::Claims,
            models::permission::Permission};

pub async fn list_permissions(
    _claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Vec<Permission>>> {
    let perms = sqlx::query_as!(
        Permission,
        "SELECT * FROM permissions ORDER BY module, code"
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(perms))
}
