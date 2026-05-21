use axum::{extract::State, Json};
use sqlx::PgPool;

use crate::{
    config::Config,
    error::ApiResult,
    middleware::auth::Claims,
    models::consecutive::{Consecutive, UpsertConsecutiveRequest},
    require_permission,
    services::{audit_service, consecutive_service},
    models::audit_log::actions,
};

pub async fn list(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Vec<Consecutive>>> {
    require_permission!(&pool, &claims, "configure_consecutives");
    let items = consecutive_service::list_consecutives(&pool, claims.company_id).await?;
    Ok(Json(items))
}

pub async fn list_by_tercero(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<serde_json::Value>> {
    require_permission!(&pool, &claims, "view_accounts");
    let items = consecutive_service::list_tercero_consecutivos(&pool, claims.company_id).await?;
    Ok(Json(serde_json::json!({ "consecutivos": items })))
}

pub async fn upsert(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Json(req): Json<UpsertConsecutiveRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    require_permission!(&pool, &claims, "configure_consecutives");

    let start   = req.start_number.unwrap_or(1);
    let padding = req.padding.unwrap_or(6);
    let reset   = req.reset_yearly.unwrap_or(false);

    consecutive_service::upsert_consecutive(
        &pool, claims.company_id, &req.doc_type, &req.prefix, start, padding, reset,
    ).await?;

    audit_service::log(
        &pool, Some(claims.company_id), Some(claims.sub),
        actions::CONFIG_CONSECUTIVE, "consecutives", None,
        Some(serde_json::json!({ "doc_type": req.doc_type, "prefix": req.prefix })),
        None,
    ).await.ok();

    Ok(Json(serde_json::json!({
        "ok": true,
        "mensaje": format!("Consecutivo configurado: {}-{:0>width$}", req.prefix, start, width = padding as usize)
    })))
}
