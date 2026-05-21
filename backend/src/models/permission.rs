use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Permission {
    pub id:          Uuid,
    pub code:        String,
    pub description: String,
    pub module:      String,
}
