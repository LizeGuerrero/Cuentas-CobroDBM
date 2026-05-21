use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Invitation {
    pub id:         Uuid,
    pub company_id: Uuid,
    pub invited_by: Uuid,
    pub email:      String,
    pub token:      String,
    pub role_id:    Option<Uuid>,
    pub status:     String,
    pub expires_at: DateTime<Utc>,
    pub used_at:    Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateInvitationRequest {
    pub email:   String,
    pub role_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct AcceptInvitationRequest {
    pub token:     String,
    pub full_name: String,
    pub username:  String,
    pub password:  Option<String>,
}
