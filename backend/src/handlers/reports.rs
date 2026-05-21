use axum::{extract::State, Json};
use sqlx::PgPool;
use serde::Serialize;

use crate::{
    config::Config,
    error::ApiResult,
    middleware::auth::Claims,
    require_permission,
};

#[derive(Debug, Serialize)]
pub struct DashboardStats {
    pub total_emitidas:   i64,
    pub total_pendientes: i64,
    pub total_pagadas:    i64,
    pub total_anuladas:   i64,
    pub monto_pendiente:  f64,
    pub monto_cobrado:    f64,
    pub monto_total:      f64,
}

#[derive(Debug, Serialize)]
pub struct RecentActivity {
    pub consecutive: String,
    pub tercero_name: String,
    pub amount:      f64,
    pub status:      String,
    pub issue_date:  String,
}

pub async fn dashboard(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<serde_json::Value>> {
    require_permission!(&pool, &claims, "view_accounts");

    // Conteos por estado
    let counts = sqlx::query!(
        r#"
        SELECT
            COUNT(*) FILTER (WHERE TRUE)                      AS total,
            COUNT(*) FILTER (WHERE status = 'pendiente'
                             AND payment_type = 'credito')    AS pendientes,
            COUNT(*) FILTER (WHERE status = 'pagada')         AS pagadas,
            COUNT(*) FILTER (WHERE status = 'anulada')        AS anuladas,
            COALESCE(SUM(amount) FILTER (WHERE status = 'pendiente'
                             AND payment_type = 'credito'), 0)::float8 AS "monto_pendiente!: f64",
            COALESCE(SUM(amount) FILTER (WHERE status = 'pagada'),    0)::float8 AS "monto_cobrado!: f64",
            COALESCE(SUM(amount) FILTER (WHERE status != 'anulada'),  0)::float8 AS "monto_total!: f64"
        FROM charge_accounts
        WHERE company_id = $1
        "#,
        claims.company_id
    )
    .fetch_one(&pool)
    .await?;

    // Actividad reciente (últimas 10)
    let recent: Vec<_> = sqlx::query!(
        r#"
        SELECT ca.consecutive, cl.full_name AS tercero_name,
               ca.amount::float8 AS amount, ca.status::text AS status,
               ca.issue_date::text AS issue_date
        FROM charge_accounts ca
        JOIN terceros cl ON cl.id = ca.tercero_id
        WHERE ca.company_id = $1
        ORDER BY ca.created_at DESC
        LIMIT 10
        "#,
        claims.company_id
    )
    .fetch_all(&pool)
    .await?;

    // Cuentas por tipo
    let by_type: Vec<_> = sqlx::query!(
        r#"
        SELECT doc_type::text AS tipo, COUNT(*) AS cantidad,
               SUM(amount)::float8 AS monto
        FROM charge_accounts
        WHERE company_id = $1 AND status != 'anulada'
        GROUP BY doc_type
        ORDER BY monto DESC
        "#,
        claims.company_id
    )
    .fetch_all(&pool)
    .await?;

    // Cuentas por mes (últimos 6 meses)
    let by_month: Vec<_> = sqlx::query!(
        r#"
        SELECT TO_CHAR(issue_date, 'YYYY-MM') AS mes,
               COUNT(*) AS cantidad,
               SUM(amount)::float8 AS monto
        FROM charge_accounts
        WHERE company_id = $1
          AND issue_date >= NOW() - INTERVAL '6 months'
        GROUP BY mes
        ORDER BY mes DESC
        "#,
        claims.company_id
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(serde_json::json!({
        "stats": {
            "total_emitidas":   counts.total,
            "total_pendientes": counts.pendientes,
            "total_pagadas":    counts.pagadas,
            "total_anuladas":   counts.anuladas,
            "monto_pendiente":  counts.monto_pendiente,
            "monto_cobrado":    counts.monto_cobrado,
            "monto_total":      counts.monto_total,
        },
        "actividad_reciente": recent.into_iter().map(|r| serde_json::json!({
            "consecutivo":  r.consecutive,
            "tercero":      r.tercero_name,
            "valor":        r.amount,
            "estado":       r.status,
            "fecha":        r.issue_date,
        })).collect::<Vec<_>>(),
        "por_tipo": by_type.into_iter().map(|r| serde_json::json!({
            "tipo":     r.tipo,
            "cantidad": r.cantidad,
            "monto":    r.monto,
        })).collect::<Vec<_>>(),
        "por_mes": by_month.into_iter().map(|r| serde_json::json!({
            "mes":      r.mes,
            "cantidad": r.cantidad,
            "monto":    r.monto,
        })).collect::<Vec<_>>(),
    })))
}

pub async fn by_user(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<serde_json::Value>> {
    require_permission!(&pool, &claims, "generate_reports");

    let rows: Vec<_> = sqlx::query!(
        r#"
        SELECT u.full_name AS usuario, u.email,
               COUNT(*) AS total,
               COUNT(*) FILTER (WHERE ca.status = 'pagada') AS pagadas,
               COUNT(*) FILTER (WHERE ca.status = 'pendiente') AS pendientes,
               SUM(ca.amount)::float8 AS monto_total
        FROM charge_accounts ca
        JOIN users u ON u.id = ca.user_id
        WHERE ca.company_id = $1
        GROUP BY u.id, u.full_name, u.email
        ORDER BY monto_total DESC
        "#,
        claims.company_id
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(serde_json::json!({
        "reporte_por_usuario": rows.into_iter().map(|r| serde_json::json!({
            "usuario":     r.usuario,
            "email":       r.email,
            "total":       r.total,
            "pagadas":     r.pagadas,
            "pendientes":  r.pendientes,
            "monto_total": r.monto_total,
        })).collect::<Vec<_>>()
    })))
}

pub async fn audit_logs(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    axum::extract::Query(filter): axum::extract::Query<crate::models::audit_log::AuditFilter>,
) -> ApiResult<Json<serde_json::Value>> {
    require_permission!(&pool, &claims, "view_audit");
    let logs = crate::services::audit_service::list(&pool, claims.company_id, &filter).await?;
    Ok(Json(serde_json::json!({ "logs": logs })))
}
