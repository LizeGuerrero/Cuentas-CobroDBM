use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AuditLog {
    pub id:         Uuid,
    pub company_id: Option<Uuid>,
    pub user_id:    Option<Uuid>,
    pub action:     String,
    pub entity:     String,
    pub entity_id:  Option<Uuid>,
    pub details:    Option<Value>,
    pub ip_address: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct AuditFilter {
    pub user_id:   Option<Uuid>,
    pub entity:    Option<String>,
    pub action:    Option<String>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date:   Option<DateTime<Utc>>,
    pub page:      Option<i64>,
    pub per_page:  Option<i64>,
}

/// Acciones auditadas del sistema
pub mod actions {
    pub const CREATE_ACCOUNT:    &str = "create_account";
    pub const EDIT_ACCOUNT:      &str = "edit_account";
    pub const DELETE_ACCOUNT:    &str = "delete_account";
    pub const CHANGE_STATUS:     &str = "change_status";
    pub const INVITE_USER:       &str = "invite_user";
    pub const ACCEPT_INVITATION: &str = "accept_invitation";
    pub const LOGIN:             &str = "login";
    pub const CHANGE_ROLE:       &str = "change_role";
    pub const CONFIG_CONSECUTIVE:&str = "config_consecutive";
    pub const CREATE_TEMPLATE:   &str = "create_template";
    pub const EDIT_TEMPLATE:     &str = "edit_template";
}
