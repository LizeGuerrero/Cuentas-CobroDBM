use axum::{
    http::{HeaderValue, Method},
    routing::{delete, get, patch, post, put},
    Router,
};
use sqlx::PgPool;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::{
    config::Config,
    handlers::{
        account_types, auth, charge_accounts, terceros, companies, consecutives, documents,
        invitations, payment_methods, permissions, reports, roles, templates, users,
    },
};

pub fn build(pool: PgPool, cfg: Config) -> Router {
    let state = (pool, cfg.clone());

    // CORS: permite el origen del frontend (Vercel en prod, localhost en dev)
    let cors = CorsLayer::new()
         .allow_origin(tower_http::cors::AllowOrigin::predicate(
        |origin: &HeaderValue, _| {
            let o = origin.to_str().unwrap_or("");
            o.ends_with(".vercel.app") || o == "http://localhost:5173"
        }
    ))
    .allow_methods([
        Method::GET, Method::POST, Method::PUT,
        Method::PATCH, Method::DELETE, Method::OPTIONS,
    ])
    .allow_headers(tower_http::cors::Any)
    .allow_credentials(false);

    Router::new()
        // ── Auth ─────────────────────────────────────────────
        .route("/auth/login",          post(auth::login))
        .route("/auth/google",         post(auth::login_google))
        .route("/auth/capabilities",   get(auth::capabilities))
        .route("/auth/check-username", get(auth::check_username))

        // ── Empresa ──────────────────────────────────────────
        .route("/companies",            post(companies::create_company))
        .route("/companies/me",         get(companies::get_company))
        // Registro por pasos tipo Wompi
        .route("/register/step1",       post(companies::register_step1))
        .route("/register/verify",      post(companies::register_verify))
        .route("/register/step3",       post(companies::register_step3))

        // ── Usuarios ─────────────────────────────────────────
        .route("/users",             get(users::list))
        .route("/users/me",          get(users::me))
        .route("/users/:id",         put(users::update))

        // ── Roles ────────────────────────────────────────────
        .route("/roles",             get(roles::list).post(roles::create))
        .route("/roles/:id",         delete(roles::delete))
        .route("/roles/:id/permissions", get(roles::permissions))
        .route("/roles/assign",      post(roles::assign_to_user))

        // ── Invitaciones ─────────────────────────────────────
        .route("/invitations",       post(invitations::create))
        .route("/invitations/accept",post(invitations::accept))

        // ── Terceros (antes "clients") ────────────────────────
        .route("/terceros",          get(terceros::list).post(terceros::create))
        .route("/terceros/:id",      get(terceros::get).put(terceros::update))

        // ── Consecutivos ─────────────────────────────────────
        .route("/consecutives/by-tercero", get(consecutives::list_by_tercero))
        .route("/consecutives",      get(consecutives::list).post(consecutives::upsert))

        // ── Formas de pago ───────────────────────────────────
        .route("/payment-methods",   get(payment_methods::list).post(payment_methods::create))
        .route("/payment-methods/:id", delete(payment_methods::delete))
        .route("/payment-methods/assign", post(payment_methods::assign_to_user))
        .route("/payment-methods/me", get(payment_methods::my_methods))

        // ── Plantillas legales ───────────────────────────────
        .route("/templates",         get(templates::list).post(templates::create))
        .route("/templates/:id",     put(templates::update).delete(templates::delete))
        .route("/templates/variables", get(templates::variables))

        // ── Tipos de cuenta de cobro ─────────────────────────
        .route("/account-types",        get(account_types::list).post(account_types::create))
        .route("/account-types/all",    get(account_types::list_all))
        .route("/account-types/:id",    put(account_types::update).delete(account_types::delete))

        // ── Cuentas de cobro ─────────────────────────────────
        .route("/accounts",              get(charge_accounts::list).post(charge_accounts::create))
        .route("/accounts/:id",          get(charge_accounts::get)
                                             .put(charge_accounts::update)
                                             .delete(charge_accounts::delete))
        .route("/accounts/:id/status",   patch(charge_accounts::change_status))
        .route("/retencion/tarifas",     get(charge_accounts::list_retencion_tarifas))

        // ── Documentos ───────────────────────────────────────
        .route("/accounts/:id/download", get(documents::download))
        .route("/accounts/export/csv",   get(documents::download_csv_report))

        // ── Reportes ─────────────────────────────────────────
        .route("/reports/dashboard",  get(reports::dashboard))
        .route("/reports/by-user",    get(reports::by_user))
        .route("/reports/audit",      get(reports::audit_logs))

        // ── Permisos ─────────────────────────────────────────
        .route("/permissions", get(permissions::list_permissions))

        // ── Health ───────────────────────────────────────────
        .route("/health", get(|| async { "OK" }))

        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
