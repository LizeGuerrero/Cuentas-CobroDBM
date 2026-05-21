use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Company {
    pub id:               Uuid,
    pub name:             String,
    pub nit:              String,
    pub legal_name:       String,
    pub commercial_name:  Option<String>,
    pub company_type:     Option<String>,  // "natural" | "juridica"
    pub regime:           Option<String>,  // "simplificado" | "comun"
    pub address:          Option<String>,
    pub city:             Option<String>,
    pub phone:            Option<String>,
    pub email:            Option<String>,
    pub logo_url:         Option<String>,
    pub contact_name:     Option<String>,
    pub contact_phone:    Option<String>,
    pub active:           bool,
    pub created_at:       DateTime<Utc>,
    pub updated_at:       DateTime<Utc>,
}

/// Paso 1 del registro — datos de acceso
#[derive(Debug, Deserialize)]
pub struct RegisterStep1 {
    pub username:         String,
    pub email:            String,
    pub password:         String,
    pub whatsapp:         Option<String>,
}

/// Paso 3 del registro — tipo de negocio + datos
#[derive(Debug, Deserialize)]
pub struct RegisterStep3 {
    pub company_type: String,  // "natural" | "juridica"

    // Persona Natural
    pub first_name:       Option<String>,
    pub second_name:      Option<String>,
    pub first_surname:    Option<String>,
    pub second_surname:   Option<String>,
    pub cedula:           Option<String>,
    pub commercial_name:  Option<String>,  // nombre del negocio

    // Persona Jurídica
    pub legal_name:       Option<String>,  // razón social
    pub nit:              Option<String>,  // NIT con dígito verificación
    pub company_name:     Option<String>,  // nombre comercial

    // Ambos
    pub regime:           String,          // "simplificado" | "comun"
    pub email:            Option<String>,  // email del paso 1
    pub address:          Option<String>,
    pub city:             Option<String>,
    pub phone:            Option<String>,
}

/// Registro completo en un solo paso (compatibilidad con Bruno/API)
#[derive(Debug, Deserialize)]
pub struct CreateCompanyRequest {
    // Acceso
    pub master_username:  String,
    pub master_email:     String,
    pub master_password:  String,

    // Tipo
    pub company_type:     Option<String>,  // "natural" | "juridica", default "juridica"

    // Persona Natural
    pub contact_name:     Option<String>,
    pub cedula:           Option<String>,

    // Persona Jurídica
    pub name:             String,
    pub nit:              String,
    pub legal_name:       String,
    pub commercial_name:  Option<String>,

    // Ambos
    pub regime:           Option<String>,
    pub address:          Option<String>,
    pub city:             Option<String>,
    pub phone:            Option<String>,
    pub email:            Option<String>,
}
