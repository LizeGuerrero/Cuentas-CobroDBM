use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;

pub async fn log(
    pool: &PgPool,
    company_id: Option<Uuid>,
    user_id: Option<Uuid>,
    action: &str,
    entity: &str,
    entity_id: Option<Uuid>,
    details: Option<Value>,
    ip_address: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        INSERT INTO audit_logs (company_id, user_id, action, entity, entity_id, details)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
        company_id,
        user_id,
        action,
        entity,
        entity_id,
        details,
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list(
    pool: &PgPool,
    company_id: Uuid,
    filter: &crate::models::audit_log::AuditFilter,
) -> Result<Vec<crate::models::audit_log::AuditLog>, AppError> {
    let page     = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(50).min(200);
    let offset   = (page - 1) * per_page;

    let logs = sqlx::query_as!(
        crate::models::audit_log::AuditLog,
        r#"
        SELECT
            id, company_id, user_id, action, entity, entity_id,
            details, NULL::text AS ip_address, created_at
        FROM audit_logs
        WHERE company_id = $1
          AND ($2::uuid IS NULL OR user_id = $2)
          AND ($3::text IS NULL OR entity  = $3)
          AND ($4::text IS NULL OR action  = $4)
          AND ($5::timestamptz IS NULL OR created_at >= $5)
          AND ($6::timestamptz IS NULL OR created_at <= $6)
        ORDER BY created_at DESC
        LIMIT $7 OFFSET $8
        "#,
        company_id,
        filter.user_id,
        filter.entity,
        filter.action,
        filter.from_date,
        filter.to_date,
        per_page,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok(logs)
}
