use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id:            Uuid,
    pub company_id:    Uuid,
    pub email:         String,
    pub username:      Option<String>,
    #[serde(skip_serializing)]
    pub password_hash: Option<String>,
    pub full_name:     String,
    pub google_id:     Option<String>,
    pub active:        bool,
    pub last_login:    Option<DateTime<Utc>>,
    pub created_at:    DateTime<Utc>,
    pub updated_at:    DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub email:     String,
    pub username:  String,
    pub full_name: String,
    pub password:  Option<String>,
    pub role_id:   Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub full_name: Option<String>,
    pub active:    Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id:         Uuid,
    pub company_id: Uuid,
    pub email:      String,
    pub username:   Option<String>,
    pub full_name:  String,
    pub active:     bool,
    pub last_login: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}
