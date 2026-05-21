use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LegalTemplate {
    pub id:         Uuid,
    pub company_id: Uuid,
    pub name:       String,
    pub doc_type:   String,
    pub body:       String,
    pub legal_text: Option<String>,
    pub active:     bool,
    pub is_default: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTemplateRequest {
    pub name:       String,
    pub doc_type:   String,
    pub body:       String,
    pub legal_text: Option<String>,
    pub is_default: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTemplateRequest {
    pub name:       Option<String>,
    pub body:       Option<String>,
    pub legal_text: Option<String>,
    pub active:     Option<bool>,
    pub is_default: Option<bool>,
}

pub const DEFAULT_LEGAL_TEXT: &str = "De conformidad con el artículo 615 y 616-2 del \
Estatuto Tributario y la Resolución 000042 de 2020 de la DIAN, la persona natural \
{{empresa}}, cuyos ingresos no superan los topes establecidos en UVT, no está \
obligada a expedir factura electrónica. El presente documento se emite como \
cuenta de cobro.";

pub const DEFAULT_BODY: &str = r#"CUENTA DE COBRO No. {{consecutivo}}

Fecha: {{fecha}}

Señores
{{tercero}}

El suscrito {{usuario}}, identificado según aparece en este documento, me permito
cobrar la suma de:

VALOR: ${{valor}}
SON: {{valor_letras}} PESOS M/CTE

Por concepto de: {{concepto}}

Forma de pago: {{forma_pago}}

{{texto_legal}}"#;
