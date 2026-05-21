use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::Config,
    error::{ApiResult, AppError},
    middleware::auth::Claims,
    require_permission,
};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AccountType {
    pub id:          Uuid,
    pub company_id:  Uuid,
    pub name:        String,
    pub description: Option<String>,
    pub active:      bool,
    pub created_at:  DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAccountTypeRequest {
    pub name:        String,
    pub description: Option<String>,
}

pub async fn list(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Vec<AccountType>>> {
    let types = sqlx::query_as!(
        AccountType,
        "SELECT * FROM account_types
         WHERE company_id = $1 AND active = true
         ORDER BY name",
        claims.company_id
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(types))
}

pub async fn list_all(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Vec<serde_json::Value>>> {
    require_permission!(&pool, &claims, "manage_templates");

    let types = sqlx::query!(
        r#"SELECT at.id, at.name, at.description, at.active,
                  COUNT(ca.id) AS cuentas_count
           FROM account_types at
           LEFT JOIN charge_accounts ca ON ca.account_type_id = at.id
           WHERE at.company_id = $1
           GROUP BY at.id, at.name, at.description, at.active
           ORDER BY at.name"#,
        claims.company_id
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(types.into_iter().map(|t| serde_json::json!({
        "id":          t.id,
        "name":        t.name,
        "description": t.description,
        "active":      t.active,
        "cuentas":     t.cuentas_count.unwrap_or(0),
        "puede_eliminar": t.cuentas_count.unwrap_or(0) == 0,
    })).collect()))
}

pub async fn create(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Json(req): Json<CreateAccountTypeRequest>,
) -> ApiResult<(StatusCode, Json<AccountType>)> {
    require_permission!(&pool, &claims, "manage_templates");

    let name = req.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("El nombre es obligatorio".into()));
    }

    let t = sqlx::query_as!(
        AccountType,
        r#"INSERT INTO account_types (company_id, name, description)
           VALUES ($1, $2, $3)
           ON CONFLICT (company_id, name)
           DO UPDATE SET active = true, description = EXCLUDED.description
           RETURNING *"#,
        claims.company_id, name, req.description
    )
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(t)))
}

pub async fn update(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateAccountTypeRequest>,
) -> ApiResult<Json<AccountType>> {
    require_permission!(&pool, &claims, "manage_templates");

    let t = sqlx::query_as!(
        AccountType,
        r#"UPDATE account_types
           SET name = $1, description = $2
           WHERE id = $3 AND company_id = $4
           RETURNING *"#,
        req.name.trim(), req.description, id, claims.company_id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Tipo de cuenta no encontrado".into()))?;

    Ok(Json(t))
}

pub async fn delete(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    require_permission!(&pool, &claims, "manage_templates");

    // Verificar que no tenga cuentas amarradas
    let count: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM charge_accounts
         WHERE account_type_id = $1",
        id
    )
    .fetch_one(&pool)
    .await?
    .unwrap_or(0);

    if count > 0 {
        return Err(AppError::Conflict(format!(
            "No se puede eliminar: hay {} cuenta(s) de cobro usando este tipo. \
             Reasígnalas primero o anúlalas.",
            count
        )));
    }

    // Desactivar en lugar de borrar físicamente (integridad referencial)
    sqlx::query!(
        "UPDATE account_types SET active = false
         WHERE id = $1 AND company_id = $2",
        id, claims.company_id
    )
    .execute(&pool)
    .await?;

    Ok(StatusCode::NO_CONTENT)
}
