use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "account_status", rename_all = "lowercase")]
pub enum AccountStatus { Pendiente, Pagada, Anulada }

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "account_doc_type", rename_all = "lowercase")]
pub enum AccountDocType { Servicios, Bienes, Honorarios, Arrendamientos }

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ChargeAccount {
    pub id:                   Uuid,
    pub company_id:           Uuid,
    pub user_id:              Uuid,
    pub tercero_id:           Uuid,
    pub template_id:          Option<Uuid>,
    pub payment_method_id:    Option<Uuid>,
    pub consecutive:          String,
    pub doc_type:             AccountDocType,
    pub concept:              String,
    pub amount:               sqlx::types::BigDecimal,
    pub amount_words:         String,
    pub issue_date:           NaiveDate,
    pub status:               AccountStatus,
    pub notes:                Option<String>,
    // Pago
    pub payment_type:         Option<String>,   // "contado" | "credito"
    pub due_date:             Option<NaiveDate>, // vencimiento crédito
    pub paid_date:            Option<NaiveDate>, // fecha de pago real
    // Retención
    pub subtotal:             Option<sqlx::types::BigDecimal>,
    pub retencion_pct:        Option<sqlx::types::BigDecimal>,
    pub retencion_valor:      Option<sqlx::types::BigDecimal>,
    pub retencion_tarifa_id:  Option<Uuid>,
    pub total:                Option<sqlx::types::BigDecimal>,
    pub created_at:           DateTime<Utc>,
    pub updated_at:           DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountItem {
    pub id:          Option<Uuid>,
    pub description: String,
    pub quantity:    f64,
    pub unit_price:  f64,
    pub subtotal:    Option<f64>,
}

// Request usa String para doc_type — evita problemas de deserialización del enum
#[derive(Debug, Deserialize)]
pub struct CreateAccountRequest {
    pub tercero_id:          Uuid,
    pub template_id:         Option<Uuid>,
    pub payment_method_id:   Option<Uuid>,
    pub doc_type:            String,
    // Un solo concepto O múltiples ítems
    pub concept:             Option<String>,
    pub items:               Option<Vec<AccountItem>>,
    pub amount:              Option<f64>,    // si no hay items, el total manual
    pub issue_date:          Option<NaiveDate>,
    pub notes:               Option<String>,
    // Pago
    pub payment_type:        Option<String>, // "contado" | "credito"
    pub due_date:            Option<NaiveDate>,
    // Retención
    pub retencion_tarifa_id: Option<Uuid>,
    pub retencion_pct:       Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAccountRequest {
    pub concept:           Option<String>,
    pub items:             Option<Vec<AccountItem>>,
    pub amount:            Option<f64>,
    pub payment_method_id: Option<Uuid>,
    pub notes:             Option<String>,
    pub issue_date:        Option<NaiveDate>,
    pub payment_type:      Option<String>,
    pub due_date:          Option<NaiveDate>,
    pub retencion_tarifa_id: Option<Uuid>,
    pub retencion_pct:     Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct AccountFilter {
    pub status:       Option<String>,
    pub doc_type:     Option<String>,
    pub payment_type: Option<String>,  // "contado" | "credito"
    pub user_id:      Option<Uuid>,
    pub tercero_id:   Option<Uuid>,
    pub from_date:    Option<NaiveDate>,
    pub to_date:      Option<NaiveDate>,
    pub search:       Option<String>,
    pub page:         Option<i64>,
    pub per_page:     Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct ChangeStatusRequest {
    pub status:            String,
    pub notes:             Option<String>,
    pub payment_method_id: Option<Uuid>,  // para créditos al pagar
    pub paid_date:         Option<NaiveDate>,
}

// ── Tarifas de retención ──────────────────────────────────────

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RetencionTarifa {
    pub id:              Uuid,
    pub doc_type:        String,
    pub descripcion:     String,
    pub porcentaje:      sqlx::types::BigDecimal,
    pub base_minima_uvt: sqlx::types::BigDecimal,
    pub vigente:         bool,
}
