use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
};
use chrono::Datelike;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::Config,
    error::{ApiResult, AppError},
    middleware::auth::Claims,
    require_permission,
    services::document_service::{self, DocumentData},
};

#[derive(Deserialize)]
pub struct DocFormat { pub format: Option<String> }

pub async fn download(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
    Path(id): Path<Uuid>,
    Query(q): Query<DocFormat>,
) -> ApiResult<impl IntoResponse> {
    require_permission!(&pool, &claims, "view_accounts");
    let data   = build_document_data(&pool, id, claims.company_id).await?;
    let format = q.format.as_deref().unwrap_or("pdf");

    match format {
        "xml" => {
            let xml      = document_service::generate_xml(&data);
            let filename = format!("attachment; filename=\"{}.xml\"", data.consecutivo);
            Ok((StatusCode::OK,
                [(header::CONTENT_TYPE,        "application/xml; charset=utf-8"),
                 (header::CONTENT_DISPOSITION, filename.as_str())],
                xml).into_response())
        }
        _ => {
            let pdf      = document_service::generate_pdf_bytes(&data)?;
            let filename = format!("attachment; filename=\"{}.pdf\"", data.consecutivo);
            Ok((StatusCode::OK,
                [(header::CONTENT_TYPE,        "application/pdf"),
                 (header::CONTENT_DISPOSITION, filename.as_str())],
                pdf).into_response())
        }
    }
}

pub async fn download_csv_report(
    claims: Claims,
    State((pool, _)): State<(PgPool, Config)>,
) -> ApiResult<impl IntoResponse> {
    require_permission!(&pool, &claims, "generate_reports");

    let rows = sqlx::query!(
        r#"SELECT
               ca.consecutive,
               ca.issue_date,
               ca.concept,
               ca.amount::text            AS "amount!",
               ca.amount_words,
               ca.status::text            AS "status!",
               ca.doc_type::text          AS "doc_type!",
               COALESCE(ca.notes,'')      AS "notes!",
               co.name                    AS company_name,
               co.nit                     AS company_nit,
               COALESCE(co.address,'')    AS "company_address!",
               COALESCE(co.phone,'')      AS "company_phone!",
               t.full_name                AS tercero_name,
               t.id_type||' '||t.id_number AS "tercero_nit!",
               COALESCE(t.phone,'')       AS "tercero_phone!",
               COALESCE(t.address,'')     AS "tercero_address!",
               COALESCE(pm.name,'No especificada') AS "payment_method!",
               u.full_name                AS user_name,
               COALESCE(lt.body,'')       AS "template_body!",
               COALESCE(lt.legal_text,'') AS "legal_text!"
           FROM charge_accounts ca
           JOIN companies  co ON co.id = ca.company_id
           JOIN terceros   t  ON t.id  = ca.tercero_id
           JOIN users      u  ON u.id  = ca.user_id
           LEFT JOIN payment_methods  pm ON pm.id = ca.payment_method_id
           LEFT JOIN legal_templates  lt ON lt.id = ca.template_id
           WHERE ca.company_id = $1
           ORDER BY ca.issue_date DESC, ca.created_at DESC"#,
        claims.company_id
    ).fetch_all(&pool).await?;

    let docs: Vec<DocumentData> = rows.into_iter().map(|r| DocumentData {
        consecutivo:       r.consecutive,
        fecha:             r.issue_date.to_string(),
        empresa:           r.company_name,
        nit_empresa:       r.company_nit,
        direccion:         r.company_address,
        telefono:          r.company_phone,
        tercero:           r.tercero_name,
        nit_tercero:       r.tercero_nit,
        telefono_tercero:  r.tercero_phone,
        direccion_tercero: r.tercero_address,
        concepto:          r.concept,
        doc_type:          r.doc_type,
        valor:             r.amount.clone(),
        subtotal:          r.amount.clone(),
        retencion_pct:     "0".to_string(),
        retencion_valor:   "0".to_string(),
        valor_letras:      r.amount_words,
        forma_pago:        r.payment_method,
        tipo_pago:         "contado".to_string(),
        fecha_vencimiento: String::new(),
        usuario:           r.user_name,
        estado:            r.status,
        texto_legal:       r.legal_text,
        notas:             r.notes,
        template_body:     r.template_body,
        items:             vec![],
    }).collect();

    let csv      = document_service::generate_csv(&docs)?;
    let filename = "attachment; filename=\"cuentas_de_cobro.csv\"";
    Ok((StatusCode::OK,
        [(header::CONTENT_TYPE,        "text/csv; charset=utf-8"),
         (header::CONTENT_DISPOSITION, filename)],
        csv).into_response())
}

async fn build_document_data(
    pool: &PgPool, account_id: Uuid, company_id: Uuid,
) -> Result<DocumentData, AppError> {
    let row = sqlx::query!(
        r#"SELECT
               ca.consecutive,
               ca.issue_date,
               ca.concept,
               ca.amount::text              AS "amount!",
               COALESCE(ca.subtotal::text, ca.amount::text) AS "subtotal!",
               COALESCE(ca.retencion_pct::text, '0')        AS "retencion_pct!",
               COALESCE(ca.retencion_valor::text, '0')      AS "retencion_valor!",
               COALESCE(ca.total::text, ca.amount::text)    AS "total!",
               ca.amount_words,
               ca.status::text              AS "status!",
               ca.doc_type::text            AS "doc_type!",
               COALESCE(ca.notes,'')        AS "notes!",
               COALESCE(ca.payment_type,'contado') AS "payment_type!",
               ca.due_date,
               co.name                      AS company_name,
               co.nit                       AS company_nit,
               COALESCE(co.address,'')      AS "company_address!",
               COALESCE(co.phone,'')        AS "company_phone!",
               t.full_name                  AS tercero_name,
               t.id_type||' '||t.id_number  AS "tercero_nit!",
               COALESCE(t.phone,'')         AS "tercero_phone!",
               COALESCE(t.address,'')       AS "tercero_address!",
               COALESCE(pm.name,'No especificada') AS "payment_method!",
               u.full_name                  AS user_name,
               COALESCE(lt.body,'')         AS "template_body!",
               COALESCE(lt.legal_text,'')   AS "legal_text!"
           FROM charge_accounts ca
           JOIN companies  co ON co.id = ca.company_id
           JOIN terceros   t  ON t.id  = ca.tercero_id
           JOIN users      u  ON u.id  = ca.user_id
           LEFT JOIN payment_methods  pm ON pm.id = ca.payment_method_id
           LEFT JOIN legal_templates  lt ON lt.id = ca.template_id
           WHERE ca.id = $1 AND ca.company_id = $2"#,
        account_id, company_id
    ).fetch_one(pool).await
     .map_err(|_| AppError::NotFound("Cuenta no encontrada".into()))?;

    // Traer ítems
    let raw_items: Vec<_> = sqlx::query!(
        "SELECT description, quantity::float8 AS qty, unit_price::float8 AS price,
                subtotal::float8 AS sub
         FROM charge_account_items WHERE account_id=$1 ORDER BY sort_order",
        account_id
    ).fetch_all(pool).await?;

    let items: Vec<document_service::DocumentItem> = raw_items.into_iter().map(|i| {
        document_service::DocumentItem {
            description: i.description,
            quantity:    i.qty.unwrap_or(1.0),
            unit_price:  format_cop_str(&format!("{:.2}", i.price.unwrap_or(0.0))),
            subtotal:    format_cop_str(&format!("{:.2}", i.sub.unwrap_or(0.0))),
        }
    }).collect();

    Ok(DocumentData {
        consecutivo:       row.consecutive,
        fecha:             format_date_es(row.issue_date),
        empresa:           row.company_name,
        nit_empresa:       row.company_nit,
        direccion:         row.company_address,
        telefono:          row.company_phone,
        tercero:           row.tercero_name,
        nit_tercero:       row.tercero_nit,
        telefono_tercero:  row.tercero_phone,
        direccion_tercero: row.tercero_address,
        concepto:          row.concept,
        doc_type:          row.doc_type,
        valor:             format_cop_str(&row.total),
        subtotal:          format_cop_str(&row.subtotal),
        retencion_pct:     row.retencion_pct,
        retencion_valor:   format_cop_str(&row.retencion_valor),
        valor_letras:      row.amount_words,
        forma_pago:        row.payment_method,
        tipo_pago:         row.payment_type,
        fecha_vencimiento: row.due_date.map(|d| format_date_es(d)).unwrap_or_default(),
        usuario:           row.user_name,
        estado:            row.status,
        texto_legal:       row.legal_text,
        notas:             row.notes,
        template_body:     row.template_body,
        items,
    })
}

fn format_date_es(d: chrono::NaiveDate) -> String {
    let meses = ["enero","febrero","marzo","abril","mayo","junio",
                 "julio","agosto","septiembre","octubre","noviembre","diciembre"];
    format!("{} de {} de {}", d.day(), meses[(d.month()-1) as usize], d.year())
}

fn format_cop_str(amount: &str) -> String {
    let parts: Vec<&str> = amount.split('.').collect();
    let chars: Vec<char> = parts[0].chars().rev().collect();
    let formatted: String = chars.chunks(3)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>().join(".")
        .chars().rev().collect();
    if parts.len() > 1 && parts[1] != "00" {
        format!("{},{}", formatted, parts[1])
    } else {
        formatted
    }
}
