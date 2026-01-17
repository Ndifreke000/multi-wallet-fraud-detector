use anyhow::Result;
use sybil_detection_engine::{
    api::{create_router, AppState},
    cache::CacheManager,
    config::Config,
    db::Database,
};
use std::sync::Arc;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "sybil_detection_engine=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = Config::from_env()?;
    info!("🚀 Starting Sybil Detection Engine API Server");
    info!("📊 Analyzing Linea blockchain data");
    info!("🔗 Linea RPC: {}", config.linea_rpc_url);
    info!("🔗 Backup RPC: {}", config.linea_backup_rpc);
    info!("💾 Database: {}", config.database_path);
    info!("⚡ Redis: {}:{}", config.redis_host, config.redis_port);

    // Initialize database
    let db = Arc::new(Database::new(&config.database_path)?);
    info!("✅ Database initialized");

    // Initialize cache
    let redis_url = format!("redis://{}:{}", config.redis_host, config.redis_port);
    let cache = Arc::new(CacheManager::new(&redis_url, config.cache_ttl)?);
    info!("✅ Cache initialized (TTL: {}s)", config.cache_ttl);

    // Create app state
    let state = AppState { db, cache };

    // Create router
    let app = create_router(state);

    // Start server
    let addr = format!("{}:{}", config.api_host, config.api_port);
    info!("🌐 API server listening on http://{}", addr);
    info!("📡 Endpoints:");
    info!("   GET /health");
    info!("   GET /wallet/{{address}}");
    info!("   GET /cluster/{{cluster_id}}");
    info!("   GET /protocol/summary");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
