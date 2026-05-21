use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── Consecutivo ─────────────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Consecutive {
    pub id:             Uuid,
    pub company_id:     Uuid,
    pub doc_type:       String,
    pub prefix:         String,
    pub current_number: i32,
    pub padding:        i32,
    pub reset_yearly:   bool,
    pub year_ref:       i32,
    pub created_at:     DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpsertConsecutiveRequest {
    pub doc_type:      String,
    pub prefix:        String,
    pub start_number:  Option<i32>,
    pub padding:       Option<i32>,
    pub reset_yearly:  Option<bool>,
}
