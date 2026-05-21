// ── models/role.rs ──────────────────────────────────────────
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Role {
    pub id:          Uuid,
    pub company_id:  Uuid,
    pub name:        String,
    pub description: Option<String>,
    pub is_master:   bool,
    pub created_at:  DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateRoleRequest {
    pub name:        String,
    pub description: Option<String>,
    pub permission_codes: Vec<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RolePermission {
    pub role_id:               Uuid,
    pub permission_id:         Uuid,
    pub force_auto_date:       bool,
    pub force_auto_consecutive: bool,
}
