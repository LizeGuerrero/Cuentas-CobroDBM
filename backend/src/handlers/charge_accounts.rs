use axum::{extract::{Path, Query, State}, http::StatusCode, Json};
use bigdecimal::FromPrimitive;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::Config,
    error::{ApiResult, AppError},
    middleware::{auth::Claims, rbac},
    models::charge_account::{
        AccountFilter, AccountItem, ChangeStatusRequest, ChargeAccount,
        CreateAccountRequest, RetencionTarifa, UpdateAccountRequest,
    },
    require_permission,
    services::{audit_service, consecutive_service, number_words},
    models::audit_log::actions,
};

// ── Helper: BigDecimal desde f64 ─────────────────────────────
fn bd(v: f64) -> sqlx::types::BigDecimal {
    sqlx::types::BigDecimal::from_f64(v).unwrap_or_default()
}

// ── Listar ───────────────────────────────────────────────────

pub async fn list(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Query(filter): Query<AccountFilter>,
) -> ApiResult<Json<Vec<ChargeAccount>>> {
    require_permission!(&pool, &claims, "view_accounts");
    let page     = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(20).min(100);
    let offset   = (page - 1) * per_page;

    let accounts = sqlx::query_as!(
        ChargeAccount,
        r#"SELECT id, company_id, user_id, tercero_id, template_id, payment_method_id,
               consecutive, doc_type AS "doc_type: _", concept,
               amount, amount_words, issue_date, status AS "status: _",
               notes, payment_type, due_date, paid_date,
               subtotal, retencion_pct, retencion_valor, retencion_tarifa_id, total,
               created_at, updated_at
           FROM charge_accounts
           WHERE company_id = $1
             AND ($2::text IS NULL OR status::text = $2)
             AND ($3::text IS NULL OR doc_type::text = $3)
             AND ($4::uuid IS NULL OR user_id = $4)
             AND ($5::uuid IS NULL OR tercero_id = $5)
             AND ($6::date IS NULL OR issue_date >= $6)
             AND ($7::date IS NULL OR issue_date <= $7)
             AND ($8::text IS NULL OR consecutive ILIKE '%'||$8||'%')
             AND ($9::text IS NULL OR payment_type = $9)
           ORDER BY tercero_id, created_at DESC LIMIT $10 OFFSET $11"#,
        claims.company_id, filter.status, filter.doc_type,
        filter.user_id, filter.tercero_id,
        filter.from_date, filter.to_date, filter.search,
        filter.payment_type,
        per_page, offset
    ).fetch_all(&pool).await?;
    Ok(Json(accounts))
}

// ── Crear ────────────────────────────────────────────────────

pub async fn create(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Json(req): Json<CreateAccountRequest>,
) -> ApiResult<(StatusCode, Json<serde_json::Value>)> {
    require_permission!(&pool, &claims, "create_accounts");

    let issue_date = if req.issue_date.is_none() || rbac::forces_auto_date(&pool, claims.sub).await? {
        chrono::Local::now().date_naive()
    } else {
        req.issue_date.unwrap()
    };

    let doc_type_str = req.doc_type.to_lowercase();
    if !["honorarios","servicios","bienes","arrendamientos"].contains(&doc_type_str.as_str()) {
        return Err(AppError::Validation(format!("Tipo inválido: '{}'", doc_type_str)));
    }

    // Calcular monto desde ítems o usar el campo amount
    let (concept, subtotal_val, items_vec): (String, f64, Vec<AccountItem>) =
        if let Some(items) = req.items.filter(|v| !v.is_empty()) {
            let sub: f64 = items.iter().map(|i| i.quantity * i.unit_price).sum();
            let concept = items.iter()
                .map(|i| i.description.clone())
                .collect::<Vec<_>>().join("; ");
            (concept, sub, items)
        } else {
            let amount = req.amount.unwrap_or(0.0);
            let concept = req.concept.clone().unwrap_or_default();
            let concept_clone = concept.clone();
            (concept, amount, vec![AccountItem {
                id: None,
                description: concept_clone,
                quantity: 1.0,
                unit_price: amount,
                subtotal: Some(amount),
            }])
        };

    // Calcular retención
    let retencion_pct = req.retencion_pct.unwrap_or(0.0);
    let retencion_val = (subtotal_val * retencion_pct / 100.0 * 100.0).round() / 100.0;
    let total_val     = subtotal_val - retencion_val;

    let amount_words = number_words::to_words(total_val);
    let (consecutive, _) = consecutive_service::next_consecutive_for_tercero(
        &pool, claims.company_id, req.tercero_id,
    ).await?;

    let payment_method_id = match req.payment_method_id {
        Some(id) => Some(id),
        None => sqlx::query_scalar!(
            "SELECT payment_method_id FROM user_payment_methods WHERE user_id=$1 AND is_default=true",
            claims.sub
        ).fetch_optional(&pool).await?,
    };

    let payment_type = req.payment_type.as_deref().unwrap_or("contado");

    // Contado = pagada inmediatamente con fecha de hoy
    let (status_str, paid_date) = if payment_type == "contado" {
        ("pagada", Some(chrono::Local::now().date_naive()))
    } else {
        ("pendiente", None)
    };

    let mut tx = pool.begin().await?;

    let account = sqlx::query_as!(
        ChargeAccount,
        r#"INSERT INTO charge_accounts
               (company_id, user_id, tercero_id, template_id, payment_method_id,
                consecutive, doc_type, concept, amount, amount_words, issue_date,
                payment_type, due_date, paid_date,
                subtotal, retencion_pct, retencion_valor, retencion_tarifa_id, total,
                status)
           VALUES ($1,$2,$3,$4,$5,$6,
                   CASE $7::text
                       WHEN 'servicios' THEN 'servicios'::account_doc_type
                       WHEN 'bienes'    THEN 'bienes'::account_doc_type
                       WHEN 'arrendamientos' THEN 'arrendamientos'::account_doc_type
                       ELSE 'honorarios'::account_doc_type
                   END,
                   $8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,
                   CASE $20::text
                       WHEN 'pagada'  THEN 'pagada'::account_status
                       WHEN 'anulada' THEN 'anulada'::account_status
                       ELSE 'pendiente'::account_status
                   END)
           RETURNING id, company_id, user_id, tercero_id, template_id, payment_method_id,
               consecutive, doc_type AS "doc_type: _", concept,
               amount, amount_words, issue_date, status AS "status: _",
               notes, payment_type, due_date, paid_date,
               subtotal, retencion_pct, retencion_valor, retencion_tarifa_id, total,
               created_at, updated_at"#,
        claims.company_id, claims.sub, req.tercero_id,
        req.template_id, payment_method_id, consecutive, doc_type_str,
        concept, bd(total_val), amount_words, issue_date,
        payment_type, req.due_date, paid_date,
        bd(subtotal_val), bd(retencion_pct), bd(retencion_val),
        req.retencion_tarifa_id, bd(total_val),
        status_str,
    ).fetch_one(&mut *tx).await?;

    // Insertar ítems
    for (i, item) in items_vec.iter().enumerate() {
        sqlx::query!(
            "INSERT INTO charge_account_items (account_id, description, quantity, unit_price, sort_order)
             VALUES ($1,$2,$3,$4,$5)",
            account.id,
            item.description,
            bd(item.quantity) as sqlx::types::BigDecimal,
            bd(item.unit_price) as sqlx::types::BigDecimal,
            i as i32
        ).execute(&mut *tx).await?;
    }

    tx.commit().await?;

    audit_service::log(&pool, Some(claims.company_id), Some(claims.sub),
        actions::CREATE_ACCOUNT, "charge_accounts", Some(account.id),
        Some(serde_json::json!({"consecutive": account.consecutive, "status": status_str})),
        None,
    ).await.ok();

    Ok((StatusCode::CREATED, Json(serde_json::json!({
        "id":          account.id,
        "consecutive": account.consecutive,
        "status":      status_str,
        "total":       total_val,
        "subtotal":    subtotal_val,
        "retencion":   retencion_val,
    }))))
}

// ── Ver detalle ───────────────────────────────────────────────

pub async fn get(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<serde_json::Value>> {
    require_permission!(&pool, &claims, "view_accounts");

    let account = sqlx::query_as!(
        ChargeAccount,
        r#"SELECT id, company_id, user_id, tercero_id, template_id, payment_method_id,
               consecutive, doc_type AS "doc_type: _", concept,
               amount, amount_words, issue_date, status AS "status: _",
               notes, payment_type, due_date, paid_date,
               subtotal, retencion_pct, retencion_valor, retencion_tarifa_id, total,
               created_at, updated_at
           FROM charge_accounts WHERE id=$1 AND company_id=$2"#,
        id, claims.company_id
    ).fetch_optional(&pool).await?
     .ok_or_else(|| AppError::NotFound("Cuenta no encontrada".into()))?;

    // Ítems
    let items: Vec<_> = sqlx::query!(
        "SELECT id, description, quantity::float8 AS qty, unit_price::float8 AS price,
                subtotal::float8 AS sub
         FROM charge_account_items WHERE account_id=$1 ORDER BY sort_order",
        id
    ).fetch_all(&pool).await?;

    let items_json: Vec<serde_json::Value> = items.into_iter().map(|i| serde_json::json!({
        "id":          i.id,
        "description": i.description,
        "quantity":    i.qty,
        "unit_price":  i.price,
        "subtotal":    i.sub,
    })).collect();

    Ok(Json(serde_json::json!({
        "account": account,
        "items":   items_json,
    })))
}

// ── Cambiar estado ────────────────────────────────────────────

pub async fn change_status(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
    Json(req): Json<ChangeStatusRequest>,
) -> ApiResult<Json<ChargeAccount>> {
    require_permission!(&pool, &claims, "change_status");
    let status_str = req.status.to_lowercase();
    if !["pendiente","pagada","anulada"].contains(&status_str.as_str()) {
        return Err(AppError::Validation(format!("Estado inválido: '{}'", status_str)));
    }

    let paid_date = if status_str == "pagada" {
        req.paid_date.or_else(|| Some(chrono::Local::now().date_naive()))
    } else { None };

    let account: ChargeAccount = sqlx::query_as!(
        ChargeAccount,
        r#"UPDATE charge_accounts
           SET status = (CASE $1
                   WHEN 'pagada'  THEN 'pagada'::account_status
                   WHEN 'anulada' THEN 'anulada'::account_status
                   ELSE 'pendiente'::account_status END),
               notes             = COALESCE($2, notes),
               paid_date         = COALESCE($3, paid_date),
               payment_method_id = COALESCE($4, payment_method_id)
           WHERE id=$5 AND company_id=$6
           RETURNING id, company_id, user_id, tercero_id, template_id, payment_method_id,
               consecutive, doc_type AS "doc_type: _", concept,
               amount, amount_words, issue_date, status AS "status: _",
               notes, payment_type, due_date, paid_date,
               subtotal, retencion_pct, retencion_valor, retencion_tarifa_id, total,
               created_at, updated_at"#,
        status_str, req.notes, paid_date, req.payment_method_id, id, claims.company_id,
    ).fetch_optional(&pool).await?
     .ok_or_else(|| AppError::NotFound("Cuenta no encontrada".into()))?;

    audit_service::log(&pool, Some(claims.company_id), Some(claims.sub),
        actions::CHANGE_STATUS, "charge_accounts", Some(id),
        Some(serde_json::json!({"estado": status_str})), None).await.ok();
    Ok(Json(account))
}

// ── Eliminar ──────────────────────────────────────────────────

pub async fn delete(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    require_permission!(&pool, &claims, "delete_accounts");
    let r = sqlx::query!(
        "DELETE FROM charge_accounts WHERE id=$1 AND company_id=$2",
        id, claims.company_id
    ).execute(&pool).await?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound("Cuenta no encontrada".into()));
    }
    audit_service::log(&pool, Some(claims.company_id), Some(claims.sub),
        actions::DELETE_ACCOUNT, "charge_accounts", Some(id), None, None).await.ok();
    Ok(StatusCode::NO_CONTENT)
}

// ── Tarifas de retención ──────────────────────────────────────

pub async fn list_retencion_tarifas(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<Json<Vec<RetencionTarifa>>> {
    let _ = claims; // autenticación ya verificada
    let doc_type = params.get("doc_type");

    let tarifas = if let Some(dt) = doc_type {
        sqlx::query_as!(
            RetencionTarifa,
            "SELECT id, doc_type, descripcion, porcentaje, base_minima_uvt, vigente
             FROM retencion_tarifas WHERE vigente=true AND doc_type=$1 ORDER BY porcentaje",
            dt
        ).fetch_all(&pool).await?
    } else {
        sqlx::query_as!(
            RetencionTarifa,
            "SELECT id, doc_type, descripcion, porcentaje, base_minima_uvt, vigente
             FROM retencion_tarifas WHERE vigente=true ORDER BY doc_type, porcentaje"
        ).fetch_all(&pool).await?
    };
    Ok(Json(tarifas))
}

// ── Actualizar (solo pendientes) ──────────────────────────────

pub async fn update(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateAccountRequest>,
) -> ApiResult<Json<ChargeAccount>> {
    require_permission!(&pool, &claims, "edit_accounts");

    let status: Option<String> = sqlx::query_scalar!(
        "SELECT status::text FROM charge_accounts WHERE id=$1 AND company_id=$2",
        id, claims.company_id
    ).fetch_optional(&pool).await?
     .ok_or_else(|| AppError::NotFound("Cuenta no encontrada".into()))?;

    if status.as_deref() != Some("pendiente") {
        return Err(AppError::Validation("Solo se pueden editar cuentas pendientes".into()));
    }

    let amount_words = req.amount.map(number_words::to_words);
    let amount_bd: Option<sqlx::types::BigDecimal> = req.amount.map(bd);

    let account = sqlx::query_as!(
        ChargeAccount,
        r#"UPDATE charge_accounts SET
               concept          = COALESCE($1, concept),
               amount           = COALESCE($2, amount),
               amount_words     = COALESCE($3, amount_words),
               payment_method_id= COALESCE($4, payment_method_id),
               notes            = COALESCE($5, notes),
               issue_date       = COALESCE($6, issue_date)
           WHERE id=$7 AND company_id=$8
           RETURNING id, company_id, user_id, tercero_id, template_id, payment_method_id,
               consecutive, doc_type AS "doc_type: _", concept,
               amount, amount_words, issue_date, status AS "status: _",
               notes, payment_type, due_date, paid_date,
               subtotal, retencion_pct, retencion_valor, retencion_tarifa_id, total,
               created_at, updated_at"#,
        req.concept, amount_bd, amount_words,
        req.payment_method_id, req.notes, req.issue_date,
        id, claims.company_id,
    ).fetch_one(&pool).await?;

    audit_service::log(&pool, Some(claims.company_id), Some(claims.sub),
        actions::EDIT_ACCOUNT, "charge_accounts", Some(id), None, None).await.ok();
    Ok(Json(account))
}
