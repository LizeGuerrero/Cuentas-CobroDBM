use axum::{extract::State, http::StatusCode, Json};
use sqlx::PgPool;

use crate::{
    config::Config,
    error::{ApiResult, AppError},
    middleware::auth::Claims,
    models::invitation::{AcceptInvitationRequest, CreateInvitationRequest, Invitation},
    models::audit_log::actions,
    require_permission,
    services::{audit_service, auth_service, email_service},
};

pub async fn create(
    claims: Claims,
    State((pool, cfg)): State<(PgPool, Config)>,
    Json(req): Json<CreateInvitationRequest>,
) -> ApiResult<(StatusCode, Json<Invitation>)> {
    require_permission!(&pool, &claims, "invite_users");

    // Verificar que el email no esté ya registrado en esta empresa
    let exists = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM users WHERE email=$1 AND company_id=$2) AS \"exists!\"",
        req.email, claims.company_id
    )
    .fetch_one(&pool)
    .await?;
    if exists {
        return Err(AppError::Conflict("Este email ya tiene una cuenta en la empresa".into()));
    }

    // Cancelar invitaciones pendientes anteriores para el mismo email
    sqlx::query!(
        "UPDATE invitations SET status='cancelled'
         WHERE email=$1 AND company_id=$2 AND status='pending'",
        req.email, claims.company_id
    )
    .execute(&pool)
    .await?;

    let token = auth_service::generate_invitation_token();

    let invitation = sqlx::query_as!(
        Invitation,
        r#"
        INSERT INTO invitations (company_id, invited_by, email, token, role_id)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#,
        claims.company_id,
        claims.sub,
        req.email,
        token,
        req.role_id,
    )
    .fetch_one(&pool)
    .await?;

    // Obtener nombre de empresa para el email
    let company_name: String = sqlx::query_scalar!(
        "SELECT name FROM companies WHERE id = $1",
        claims.company_id
    )
    .fetch_one(&pool)
    .await?;

    // TODO: enviar email cuando se configure SMTP
    // if cfg.smtp_enabled() { email_service::send_invitation(&cfg, &req.email, &company_name, &token).await.ok(); }
    tracing::info!("Invitación creada para {} — token: {}", req.email, &token[..8]);

    audit_service::log(
        &pool, Some(claims.company_id), Some(claims.sub),
        actions::INVITE_USER, "invitations", Some(invitation.id),
        Some(serde_json::json!({ "email": req.email })), None,
    ).await.ok();

    Ok((StatusCode::CREATED, Json(invitation)))
}

pub async fn accept(
    State((pool, cfg)): State<(PgPool, Config)>,
    Json(req): Json<AcceptInvitationRequest>,
) -> ApiResult<Json<crate::services::auth_service::AuthResponse>> {
    // Buscar invitación válida
    let inv = sqlx::query_as!(
        Invitation,
        "SELECT * FROM invitations
         WHERE token = $1 AND status = 'pending' AND expires_at > NOW()",
        req.token
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Invitación inválida o expirada".into()))?;

    if req.password.is_none() {
        return Err(AppError::Validation(
            "Se requiere contraseña para crear la cuenta".into(),
        ));
    }

    let pwd_hash = auth_service::hash_password(req.password.as_deref().unwrap())?;
    let username = req.username.trim().to_lowercase();

    // Verificar username disponible
    let taken = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM users WHERE LOWER(username) = $1) AS \"exists!\"",
        username
    )
    .fetch_one(&pool).await?;

    if taken {
        return Err(AppError::Conflict(format!(
            "El usuario '{}' ya existe. Elige otro.", username
        )));
    }

    let mut tx = pool.begin().await?;

    // Crear usuario
    let user = sqlx::query!(
        r#"INSERT INTO users (company_id, email, password_hash, full_name, username)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, company_id, email, full_name"#,
        inv.company_id, inv.email, pwd_hash, req.full_name, username
    )
    .fetch_one(&mut *tx)
    .await?;

    // Asignar rol si viene en la invitación
    if let Some(role_id) = inv.role_id {
        sqlx::query!(
            "INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)",
            user.id, role_id
        )
        .execute(&mut *tx)
        .await?;
    }

    // Marcar invitación como usada
    sqlx::query!(
        "UPDATE invitations SET status='accepted', used_at=NOW() WHERE id=$1",
        inv.id
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    audit_service::log(
        &pool, Some(inv.company_id), Some(user.id),
        actions::ACCEPT_INVITATION, "users", Some(user.id),
        Some(serde_json::json!({ "invitation_id": inv.id })), None,
    ).await.ok();

    // Generar JWT para el nuevo usuario
    let roles = auth_service::get_user_role_names(&pool, user.id).await?;
    let token = auth_service::generate_jwt(
        user.id, user.company_id, &user.email,
        roles.clone(), &cfg.jwt_secret, cfg.jwt_expires_hours,
    )?;

    Ok(Json(auth_service::AuthResponse {
        token,
        user_id:    user.id,
        company_id: user.company_id,
        email:      user.email,
        full_name:  user.full_name,
        roles,
    }))
}
