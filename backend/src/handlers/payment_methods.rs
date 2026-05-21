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
    models::payment_method::{
        AssignPaymentMethodRequest, CreatePaymentMethodRequest, PaymentMethod,
    },
    require_permission,
};

pub async fn list(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<Vec<PaymentMethod>>> {
    let methods = sqlx::query_as!(
        PaymentMethod,
        "SELECT * FROM payment_methods WHERE company_id = $1 AND active = true ORDER BY name",
        claims.company_id
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(methods))
}

pub async fn create(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Json(req): Json<CreatePaymentMethodRequest>,
) -> ApiResult<(StatusCode, Json<PaymentMethod>)> {
    require_permission!(&pool, &claims, "manage_payment_methods");
    let method = sqlx::query_as!(
        PaymentMethod,
        "INSERT INTO payment_methods (company_id, name, description) VALUES ($1, $2, $3) RETURNING *",
        claims.company_id,
        req.name,
        req.description
    )
    .fetch_one(&pool)
    .await?;
    Ok((StatusCode::CREATED, Json(method)))
}

pub async fn delete(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    require_permission!(&pool, &claims, "manage_payment_methods");
    sqlx::query!(
        "UPDATE payment_methods SET active = false WHERE id = $1 AND company_id = $2",
        id,
        claims.company_id
    )
    .execute(&pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Asignar forma de pago predeterminada a un usuario
pub async fn assign_to_user(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Json(req): Json<AssignPaymentMethodRequest>,
) -> ApiResult<StatusCode> {
    require_permission!(&pool, &claims, "manage_payment_methods");

    if req.is_default {
        sqlx::query!(
            "UPDATE user_payment_methods SET is_default = false WHERE user_id = $1",
            req.user_id
        )
        .execute(&pool)
        .await?;
    }

    sqlx::query!(
        r#"
        INSERT INTO user_payment_methods (user_id, payment_method_id, is_default)
        VALUES ($1, $2, $3)
        ON CONFLICT (user_id, payment_method_id) DO UPDATE SET is_default = EXCLUDED.is_default
        "#,
        req.user_id,
        req.payment_method_id,
        req.is_default
    )
    .execute(&pool)
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Formas de pago del usuario actual (para autocompletar al crear cuenta)
pub async fn my_methods(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<Json<serde_json::Value>> {
    let methods: Vec<_> = sqlx::query!(
        r#"
        SELECT pm.id, pm.name, pm.description, upm.is_default
        FROM user_payment_methods upm
        JOIN payment_methods pm ON pm.id = upm.payment_method_id
        WHERE upm.user_id = $1 AND pm.active = true
        ORDER BY upm.is_default DESC, pm.name
        "#,
        claims.sub
    )
    .fetch_all(&pool)
    .await?;

    let result = methods
        .into_iter()
        .map(|m| {
            serde_json::json!({
                "id":          m.id,
                "name":        m.name,
                "description": m.description,
                "is_default":  m.is_default,
            })
        })
        .collect::<Vec<_>>();

    Ok(Json(serde_json::json!({ "methods": result })))
}
