use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Tercero {
    pub id:            Uuid,
    pub company_id:    Uuid,
    pub full_name:     String,
    pub id_type:       String,
    pub id_number:     String,
    pub address:       Option<String>,
    pub phone:         Option<String>,
    pub email:         Option<String>,
    pub regimen:       Option<String>,   // "simplificado" | "comun"
    pub es_declarante: Option<bool>,
    pub ciudad:        Option<String>,
    pub created_at:    DateTime<Utc>,
    pub updated_at:    DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTerceroRequest {
    pub full_name:     String,
    pub id_type:       String,
    pub id_number:     String,
    pub address:       Option<String>,
    pub phone:         Option<String>,
    pub email:         Option<String>,
    pub regimen:       Option<String>,
    pub es_declarante: Option<bool>,
    pub ciudad:        Option<String>,
}
