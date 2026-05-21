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
    models::legal_template::{CreateTemplateRequest, LegalTemplate, UpdateTemplateRequest},
    models::audit_log::actions,
    require_permission,
    services::audit_service,
};

pub async fn list(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Vec<LegalTemplate>>> {
    require_permission!(&pool, &claims, "manage_templates");
    let templates = sqlx::query_as!(
        LegalTemplate,
        "SELECT * FROM legal_templates WHERE company_id = $1 ORDER BY name",
        claims.company_id
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(templates))
}

pub async fn create(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Json(req): Json<CreateTemplateRequest>,
) -> ApiResult<(StatusCode, Json<LegalTemplate>)> {
    require_permission!(&pool, &claims, "manage_templates");

    // Si es default, quitar default de las demás del mismo doc_type
    if req.is_default == Some(true) {
        sqlx::query!(
            "UPDATE legal_templates SET is_default = false
             WHERE company_id = $1 AND doc_type = $2",
            claims.company_id,
            req.doc_type
        )
        .execute(&pool)
        .await?;
    }

    let template = sqlx::query_as!(
        LegalTemplate,
        r#"
        INSERT INTO legal_templates (company_id, name, doc_type, body, legal_text, is_default)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING *
        "#,
        claims.company_id,
        req.name,
        req.doc_type,
        req.body,
        req.legal_text,
        req.is_default.unwrap_or(false)
    )
    .fetch_one(&pool)
    .await?;

    audit_service::log(
        &pool,
        Some(claims.company_id),
        Some(claims.sub),
        actions::CREATE_TEMPLATE,
        "legal_templates",
        Some(template.id),
        Some(serde_json::json!({ "name": template.name })),
        None,
    )
    .await
    .ok();

    Ok((StatusCode::CREATED, Json(template)))
}

pub async fn update(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTemplateRequest>,
) -> ApiResult<Json<LegalTemplate>> {
    require_permission!(&pool, &claims, "manage_templates");

    let template = sqlx::query_as!(
        LegalTemplate,
        r#"
        UPDATE legal_templates SET
            name       = COALESCE($1, name),
            body       = COALESCE($2, body),
            legal_text = COALESCE($3, legal_text),
            active     = COALESCE($4, active),
            is_default = COALESCE($5, is_default)
        WHERE id = $6 AND company_id = $7
        RETURNING *
        "#,
        req.name,
        req.body,
        req.legal_text,
        req.active,
        req.is_default,
        id,
        claims.company_id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Plantilla no encontrada".into()))?;

    audit_service::log(
        &pool,
        Some(claims.company_id),
        Some(claims.sub),
        actions::EDIT_TEMPLATE,
        "legal_templates",
        Some(id),
        None,
        None,
    )
    .await
    .ok();

    Ok(Json(template))
}

pub async fn delete(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    require_permission!(&pool, &claims, "manage_templates");
    sqlx::query!(
        "DELETE FROM legal_templates WHERE id = $1 AND company_id = $2",
        id,
        claims.company_id
    )
    .execute(&pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Devuelve las variables disponibles para usar en plantillas
pub async fn variables() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "variables": [
            { "nombre": "{{empresa}}",      "descripcion": "Nombre de la empresa emisora" },
            { "nombre": "{{nit_empresa}}",  "descripcion": "NIT de la empresa" },
            { "nombre": "{{tercero}}",      "descripcion": "Nombre del tercero (proveedor/acreedor)" },
            { "nombre": "{{nit_tercero}}", "descripcion": "Documento de identidad del tercero" },
            { "nombre": "{{valor}}",        "descripcion": "Valor en formato $1.000.000" },
            { "nombre": "{{valor_letras}}", "descripcion": "Valor en letras (UN MILLÓN DE PESOS)" },
            { "nombre": "{{concepto}}",     "descripcion": "Concepto del cobro" },
            { "nombre": "{{fecha}}",        "descripcion": "Fecha de emisión en español" },
            { "nombre": "{{consecutivo}}",  "descripcion": "Número consecutivo (CC-000001)" },
            { "nombre": "{{forma_pago}}",   "descripcion": "Forma de pago" },
            { "nombre": "{{usuario}}",      "descripcion": "Nombre del usuario emisor" },
            { "nombre": "{{texto_legal}}",  "descripcion": "Texto legal configurable" },
            { "nombre": "{{direccion}}",    "descripcion": "Dirección de la empresa" },
            { "nombre": "{{telefono}}",     "descripcion": "Teléfono de la empresa" },
        ]
    }))
}
