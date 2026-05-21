use crate::{config::Config, error::AppError};

pub async fn send_verify_code(
    to: &str,
    code: &str,
    cfg: &Config,
) -> Result<(), AppError> {
    use lettre::{
        message::header::ContentType,
        transport::smtp::authentication::Credentials,
        AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    };

    let body = format!(
        "Tu código de verificación para Cuentas de Cobro es: {}\n\nEste código expira en 30 minutos.",
        code
    );

    let email = Message::builder()
        .from(cfg.smtp_from.parse().map_err(|_| AppError::Internal(anyhow::anyhow!("SMTP from inválido")))?)
        .to(to.parse().map_err(|_| AppError::Internal(anyhow::anyhow!("Email destino inválido")))?)
        .subject("Código de verificación - Cuentas de Cobro")
        .header(ContentType::TEXT_PLAIN)
        .body(body)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Email error: {}", e)))?;

    let creds = Credentials::new(cfg.smtp_user.clone(), cfg.smtp_password.clone());

    let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay(&cfg.smtp_host)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("SMTP relay: {}", e)))?
        .credentials(creds)
        .build();

    mailer.send(email).await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("SMTP send: {}", e)))?;

    Ok(())
}
