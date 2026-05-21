use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("No autenticado: {0}")]
    Unauthorized(String),
    #[error("Sin permiso: {0}")]
    Forbidden(String),
    #[error("No encontrado: {0}")]
    NotFound(String),
    #[error("Datos inválidos: {0}")]
    Validation(String),
    #[error("Conflicto: {0}")]
    Conflict(String),
    #[error("Error interno: {0}")]
    Internal(#[from] anyhow::Error),
    #[error("Error de base de datos: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Error JWT: {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Unauthorized(m) => (StatusCode::UNAUTHORIZED, m.clone()),
            AppError::Forbidden(m)    => (StatusCode::FORBIDDEN, m.clone()),
            AppError::NotFound(m)     => (StatusCode::NOT_FOUND, m.clone()),
            AppError::Validation(m)   => (StatusCode::UNPROCESSABLE_ENTITY, m.clone()),
            AppError::Conflict(m)     => (StatusCode::CONFLICT, m.clone()),
            AppError::Database(e) => {
                tracing::error!("DB error: {:?}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Error de base de datos".into())
            }
            _ => {
                tracing::error!("Error interno: {:?}", self);
                (StatusCode::INTERNAL_SERVER_ERROR, "Error interno del servidor".into())
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

pub type ApiResult<T> = Result<T, AppError>;
