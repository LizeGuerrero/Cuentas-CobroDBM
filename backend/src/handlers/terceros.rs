use axum::{extract::{Path, State}, http::StatusCode, Json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::Config,
    error::{ApiResult, AppError},
    middleware::auth::Claims,
    models::tercero::{CreateTerceroRequest, Tercero},
    require_permission,
};

pub async fn list(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Vec<Tercero>>> {
    require_permission!(&pool, &claims, "view_accounts");
    let terceros = sqlx::query_as!(
        Tercero,
        "SELECT id, company_id, full_name, id_type, id_number, address, phone, email,
                regimen, es_declarante, ciudad, created_at, updated_at
         FROM terceros WHERE company_id = $1 ORDER BY full_name",
        claims.company_id
    ).fetch_all(&pool).await?;
    Ok(Json(terceros))
}

pub async fn create(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Json(req): Json<CreateTerceroRequest>,
) -> ApiResult<(StatusCode, Json<Tercero>)> {
    require_permission!(&pool, &claims, "create_accounts");

    let tercero = sqlx::query_as!(
        Tercero,
        r#"INSERT INTO terceros
               (company_id, full_name, id_type, id_number, address, phone, email,
                regimen, es_declarante, ciudad)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
           ON CONFLICT (company_id, id_type, id_number)
           DO UPDATE SET
               full_name     = EXCLUDED.full_name,
               address       = EXCLUDED.address,
               phone         = EXCLUDED.phone,
               email         = EXCLUDED.email,
               regimen       = EXCLUDED.regimen,
               es_declarante = EXCLUDED.es_declarante,
               ciudad        = EXCLUDED.ciudad
           RETURNING id, company_id, full_name, id_type, id_number, address, phone, email,
                     regimen, es_declarante, ciudad, created_at, updated_at"#,
        claims.company_id,
        req.full_name, req.id_type, req.id_number,
        req.address, req.phone, req.email,
        req.regimen.as_deref().unwrap_or("simplificado"),
        req.es_declarante.unwrap_or(false),
        req.ciudad
    ).fetch_one(&pool).await?;

    Ok((StatusCode::CREATED, Json(tercero)))
}

pub async fn get(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Tercero>> {
    require_permission!(&pool, &claims, "view_accounts");
    let tercero = sqlx::query_as!(
        Tercero,
        "SELECT id, company_id, full_name, id_type, id_number, address, phone, email,
                regimen, es_declarante, ciudad, created_at, updated_at
         FROM terceros WHERE id = $1 AND company_id = $2",
        id, claims.company_id
    ).fetch_optional(&pool).await?
     .ok_or_else(|| AppError::NotFound("Tercero no encontrado".into()))?;
    Ok(Json(tercero))
}

pub async fn update(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateTerceroRequest>,
) -> ApiResult<Json<Tercero>> {
    require_permission!(&pool, &claims, "edit_accounts");
    let tercero = sqlx::query_as!(
        Tercero,
        r#"UPDATE terceros SET
               full_name = $1, id_type = $2, id_number = $3,
               address = $4, phone = $5, email = $6,
               regimen = $7, es_declarante = $8, ciudad = $9
           WHERE id = $10 AND company_id = $11
           RETURNING id, company_id, full_name, id_type, id_number, address, phone, email,
                     regimen, es_declarante, ciudad, created_at, updated_at"#,
        req.full_name, req.id_type, req.id_number,
        req.address, req.phone, req.email,
        req.regimen.as_deref().unwrap_or("simplificado"),
        req.es_declarante.unwrap_or(false),
        req.ciudad,
        id, claims.company_id
    ).fetch_optional(&pool).await?
     .ok_or_else(|| AppError::NotFound("Tercero no encontrado".into()))?;
    Ok(Json(tercero))
}
