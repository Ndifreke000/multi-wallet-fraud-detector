use crate::{db::Database, models::*};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
    routing::get,
    Router,
};
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;

/// Read only, so any page may call it.
pub fn create_router(db: Database) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/wallet/{address}", get(wallet))
        .route("/cluster/{cluster_id}", get(cluster))
        .route("/protocol/summary", get(summary))
        .layer(CorsLayer::permissive())
        .with_state(db)
}

async fn health() -> Json<Value> {
    Json(json!({"status": "ok", "version": env!("CARGO_PKG_VERSION")}))
}

async fn wallet(
    State(db): State<Database>,
    Path(address): Path<String>,
) -> Result<Json<WalletAnalysis>, AppError> {
    db.wallet(&address)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound("wallet"))
}

async fn cluster(
    State(db): State<Database>,
    Path(id): Path<String>,
) -> Result<Json<ClusterAnalysis>, AppError> {
    db.cluster(&id)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound("cluster"))
}

async fn summary(State(db): State<Database>) -> Result<Json<ProtocolSummary>, AppError> {
    Ok(Json(db.summary().await?))
}

pub enum AppError {
    Internal(anyhow::Error),
    NotFound(&'static str),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(what) => (
                StatusCode::NOT_FOUND,
                format!("This {what} has not been scored"),
            ),
            AppError::Internal(e) => {
                // The details go to the log, not to the caller.
                tracing::error!("{e:#}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Something went wrong".to_string(),
                )
            }
        };
        (status, Json(json!({"error": message}))).into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Internal(e)
    }
}
