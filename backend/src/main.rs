mod config;
mod db;
mod error;
mod handlers;
mod middleware;
mod models;
mod router;
mod services;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let cfg = config::Config::from_env()?;
    let pool = db::create_pool(&cfg.database_url).await?;

    tracing::info!("Servidor iniciando en {}:{}", cfg.host, cfg.port);

    let app = router::build(pool, cfg.clone());
    let addr = format!("{}:{}", cfg.host, cfg.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    tracing::info!("Escuchando en http://{}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}
