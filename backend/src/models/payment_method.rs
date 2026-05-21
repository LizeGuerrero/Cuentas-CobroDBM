use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── Forma de pago ────────────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PaymentMethod {
    pub id:          Uuid,
    pub company_id:  Uuid,
    pub name:        String,
    pub description: Option<String>,
    pub active:      bool,
    pub created_at:  DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePaymentMethodRequest {
    pub name:        String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AssignPaymentMethodRequest {
    pub user_id:           Uuid,
    pub payment_method_id: Uuid,
    pub is_default:        bool,
}
