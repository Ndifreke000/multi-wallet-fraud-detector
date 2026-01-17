use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub linea_rpc_url: String,
    pub linea_rpc_wss: String,
    pub linea_backup_rpc: String,
    pub database_path: String,
    pub redis_host: String,
    pub redis_port: u16,
    pub cache_ttl: u64,
    pub min_cluster_size: usize,
    pub anomaly_threshold: f64,
    pub risk_high_threshold: f64,
    pub risk_medium_threshold: f64,
    pub api_host: String,
    pub api_port: u16,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenv::dotenv().ok();

        Ok(Config {
            linea_rpc_url: env::var("LINEA_RPC_URL")
                .unwrap_or_else(|_| "https://rpc.linea.build".to_string()),
            linea_rpc_wss: env::var("LINEA_RPC_WSS")
                .unwrap_or_else(|_| "wss://linea-rpc.publicnode.com".to_string()),
            linea_backup_rpc: env::var("LINEA_BACKUP_RPC")
                .unwrap_or_else(|_| "https://1rpc.io/linea".to_string()),
            database_path: env::var("DATABASE_PATH")
                .unwrap_or_else(|_| "./data/sybil_detection.duckdb".to_string()),
            redis_host: env::var("REDIS_HOST")
                .unwrap_or_else(|_| "localhost".to_string()),
            redis_port: env::var("REDIS_PORT")
                .unwrap_or_else(|_| "6379".to_string())
                .parse()?,
            cache_ttl: env::var("CACHE_TTL")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()?,
            min_cluster_size: env::var("MIN_CLUSTER_SIZE")
                .unwrap_or_else(|_| "3".to_string())
                .parse()?,
            anomaly_threshold: env::var("ANOMALY_THRESHOLD")
                .unwrap_or_else(|_| "0.7".to_string())
                .parse()?,
            risk_high_threshold: env::var("RISK_HIGH_THRESHOLD")
                .unwrap_or_else(|_| "70.0".to_string())
                .parse()?,
            risk_medium_threshold: env::var("RISK_MEDIUM_THRESHOLD")
                .unwrap_or_else(|_| "40.0".to_string())
                .parse()?,
            api_host: env::var("API_HOST")
                .unwrap_or_else(|_| "0.0.0.0".to_string()),
            api_port: env::var("API_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()?,
        })
    }
}
