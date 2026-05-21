use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;

/// Obtiene el siguiente consecutivo para un tercero específico.
/// Cada tercero tiene su propia numeración independiente.
/// Tercero A: CC-A-000001, CC-A-000002...
/// Tercero B: CC-B-000001, CC-B-000002...
pub async fn next_consecutive_for_tercero(
    pool: &PgPool,
    company_id: Uuid,
    tercero_id: Uuid,
) -> Result<(String, i32), AppError> {
    let mut tx = pool.begin().await?;

    // Obtener o crear el registro de consecutivo para este tercero
    // FOR UPDATE garantiza atomicidad
    let existing = sqlx::query!(
        r#"SELECT id, current_number
           FROM tercero_consecutivos
           WHERE company_id = $1 AND tercero_id = $2
           FOR UPDATE"#,
        company_id, tercero_id
    )
    .fetch_optional(&mut *tx)
    .await?;

    let next_number = match existing {
        Some(row) => {
            let next = row.current_number + 1;
            sqlx::query!(
                "UPDATE tercero_consecutivos SET current_number = $1
                 WHERE company_id = $2 AND tercero_id = $3",
                next, company_id, tercero_id
            )
            .execute(&mut *tx)
            .await?;
            next
        }
        None => {
            // Primer cobro para este tercero
            sqlx::query!(
                r#"INSERT INTO tercero_consecutivos (company_id, tercero_id, current_number)
                   VALUES ($1, $2, 1)"#,
                company_id, tercero_id
            )
            .execute(&mut *tx)
            .await?;
            1
        }
    };

    tx.commit().await?;

    // Formato: CC-000001 (6 dígitos con padding)
    let formatted = format!("CC-{:06}", next_number);
    Ok((formatted, next_number))
}

/// Obtiene el consecutivo actual de un tercero (para visualización)
pub async fn get_tercero_consecutive_info(
    pool: &PgPool,
    company_id: Uuid,
    tercero_id: Uuid,
) -> Result<i32, AppError> {
    let current = sqlx::query_scalar!(
        "SELECT current_number FROM tercero_consecutivos
         WHERE company_id = $1 AND tercero_id = $2",
        company_id, tercero_id
    )
    .fetch_optional(pool)
    .await?
    .unwrap_or(0);
    Ok(current)
}

/// Lista todos los consecutivos de terceros de una empresa
pub async fn list_tercero_consecutivos(
    pool: &PgPool,
    company_id: Uuid,
) -> Result<Vec<TerceroConsecutivoInfo>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT cc.tercero_id, cc.current_number,
                  cl.full_name AS tercero_name,
                  cl.id_type, cl.id_number
           FROM tercero_consecutivos cc
           JOIN terceros cl ON cl.id = cc.tercero_id
           WHERE cc.company_id = $1
           ORDER BY cl.full_name"#,
        company_id
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|r| TerceroConsecutivoInfo {
        tercero_id:      r.tercero_id,
        tercero_name:    r.tercero_name,
        id_type:        r.id_type,
        id_number:      r.id_number,
        current_number: r.current_number,
        next_number:    r.current_number + 1,
        next_formatted: format!("CC-{:06}", r.current_number + 1),
    }).collect())
}

// ── Mantener compatibilidad con el sistema general de consecutivos ──
pub async fn next_consecutive(
    pool: &PgPool,
    company_id: Uuid,
    doc_type: &str,
) -> Result<String, AppError> {
    // Este método ya no se usa para cuentas de cobro
    // Se mantiene por compatibilidad con otros módulos futuros
    use chrono::Datelike;
    let mut tx = pool.begin().await?;

    let existing = sqlx::query!(
        r#"SELECT id, prefix, current_number, padding, reset_yearly, year_ref
           FROM consecutives
           WHERE company_id = $1 AND doc_type = $2
           FOR UPDATE"#,
        company_id, doc_type
    )
    .fetch_optional(&mut *tx)
    .await?;

    let (prefix, padding, reset_yearly, year_ref, current_number) = match existing {
        Some(c) => (c.prefix, c.padding, c.reset_yearly, c.year_ref, c.current_number),
        None => {
            let row = sqlx::query!(
                r#"INSERT INTO consecutives (company_id, doc_type, prefix, current_number, padding, reset_yearly, year_ref)
                   VALUES ($1, $2, 'CC', 0, 6, false, EXTRACT(YEAR FROM NOW())::int)
                   RETURNING prefix, current_number, padding, reset_yearly, year_ref"#,
                company_id, doc_type
            )
            .fetch_one(&mut *tx)
            .await?;
            (row.prefix, row.padding, row.reset_yearly, row.year_ref, row.current_number)
        }
    };

    let current_year = chrono::Utc::now().year();
    let next_number: i32;

    if reset_yearly && year_ref != current_year {
        sqlx::query!(
            "UPDATE consecutives SET current_number = 1, year_ref = $1
             WHERE company_id = $2 AND doc_type = $3",
            current_year, company_id, doc_type
        ).execute(&mut *tx).await?;
        next_number = 1;
    } else {
        next_number = current_number + 1;
        sqlx::query!(
            "UPDATE consecutives SET current_number = $1
             WHERE company_id = $2 AND doc_type = $3",
            next_number, company_id, doc_type
        ).execute(&mut *tx).await?;
    }

    tx.commit().await?;
    let pad = padding as usize;
    Ok(format!("{}-{:0>width$}", prefix.trim(), next_number, width = pad))
}

pub async fn upsert_consecutive(
    pool: &PgPool,
    company_id: Uuid,
    doc_type: &str,
    prefix: &str,
    start_number: i32,
    padding: i32,
    reset_yearly: bool,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"INSERT INTO consecutives (company_id, doc_type, prefix, current_number, padding, reset_yearly, year_ref)
           VALUES ($1, $2, $3, $4, $5, $6, EXTRACT(YEAR FROM NOW())::int)
           ON CONFLICT (company_id, doc_type) DO UPDATE
           SET prefix = EXCLUDED.prefix,
               current_number = EXCLUDED.current_number,
               padding = EXCLUDED.padding,
               reset_yearly = EXCLUDED.reset_yearly"#,
        company_id, doc_type, prefix, start_number - 1, padding, reset_yearly
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_consecutives(
    pool: &PgPool,
    company_id: Uuid,
) -> Result<Vec<crate::models::consecutive::Consecutive>, AppError> {
    let rows = sqlx::query_as!(
        crate::models::consecutive::Consecutive,
        "SELECT * FROM consecutives WHERE company_id = $1 ORDER BY doc_type",
        company_id
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

#[derive(Debug, serde::Serialize)]
pub struct TerceroConsecutivoInfo {
    pub tercero_id:      Uuid,
    pub tercero_name:    String,
    pub id_type:        String,
    pub id_number:      String,
    pub current_number: i32,
    pub next_number:    i32,
    pub next_formatted: String,
}
