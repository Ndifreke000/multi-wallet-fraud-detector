use crate::cache::CacheManager;
use crate::db::Database;
use crate::models::*;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::get,
    Router,
};
use serde_json::json;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing::info;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Database>,
    pub cache: Arc<CacheManager>,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/wallet/:address", get(get_wallet_analysis))
        .route("/cluster/:cluster_id", get(get_cluster_analysis))
        .route("/protocol/summary", get(get_protocol_summary))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "healthy",
        "service": "sybil-detection-engine",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn get_wallet_analysis(
    State(state): State<AppState>,
    Path(address): Path<String>,
) -> Result<Json<WalletAnalysis>, AppError> {
    info!("Fetching wallet analysis for: {}", address);

    // Check cache first
    let cache_key = CacheManager::wallet_key(&address);
    if let Ok(Some(cached)) = state.cache.get::<WalletAnalysis>(&cache_key) {
        info!("Cache hit for wallet: {}", address);
        return Ok(Json(cached));
    }

    // Query database
    let analysis = state
        .db
        .get_wallet_analysis(&address)?
        .ok_or_else(|| AppError::NotFound(format!("Wallet {} not found", address)))?;

    // Cache result
    let _ = state.cache.set(&cache_key, &analysis);

    Ok(Json(analysis))
}

async fn get_cluster_analysis(
    State(state): State<AppState>,
    Path(cluster_id): Path<String>,
) -> Result<Json<ClusterAnalysis>, AppError> {
    info!("Fetching cluster analysis for: {}", cluster_id);

    // Check cache first
    let cache_key = CacheManager::cluster_key(&cluster_id);
    if let Ok(Some(cached)) = state.cache.get::<ClusterAnalysis>(&cache_key) {
        info!("Cache hit for cluster: {}", cluster_id);
        return Ok(Json(cached));
    }

    // Query database
    let analysis = state
        .db
        .get_cluster_analysis(&cluster_id)?
        .ok_or_else(|| AppError::NotFound(format!("Cluster {} not found", cluster_id)))?;

    // Cache result
    let _ = state.cache.set(&cache_key, &analysis);

    Ok(Json(analysis))
}

async fn get_protocol_summary(
    State(state): State<AppState>,
) -> Result<Json<ProtocolSummary>, AppError> {
    info!("Fetching protocol summary");

    // Check cache first
    let cache_key = CacheManager::protocol_summary_key();
    if let Ok(Some(cached)) = state.cache.get::<ProtocolSummary>(&cache_key) {
        info!("Cache hit for protocol summary");
        return Ok(Json(cached));
    }

    // Query database
    let summary = state.db.get_protocol_summary()?;

    // Cache result
    let _ = state.cache.set(&cache_key, &summary);

    Ok(Json(summary))
}

#[derive(Debug)]
pub enum AppError {
    Database(anyhow::Error),
    NotFound(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::Database(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", err),
            ),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
        };

        let body = Json(json!({
            "error": message,
        }));

        (status, body).into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::Database(err)
    }
}
