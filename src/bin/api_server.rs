use anyhow::Result;
use sybil_detection_engine::{api::create_router, db::Database, Config};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let config = Config::from_env()?;
    let db = Database::open(&config.database_path).await?;
    let listener =
        tokio::net::TcpListener::bind((config.api_host.as_str(), config.api_port)).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, create_router(db))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
