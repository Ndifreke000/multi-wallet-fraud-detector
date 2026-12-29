use anyhow::{Context, Result};
use std::{env, str::FromStr};

#[derive(Debug, Clone)]
pub struct Config {
    /// Linea endpoints, tried in order.
    pub rpc_urls: Vec<String>,
    pub database_path: String,
    pub api_host: String,
    pub api_port: u16,
    /// Wallets that sent fewer transactions than this are not scored.
    pub min_transactions: usize,
    pub min_cluster_size: usize,
    /// A link weaker than this does not join two wallets into a group.
    pub link_threshold: f64,
    /// A sender that funds more wallets than this is treated as an exchange or
    /// a faucet, not as proof that the wallets belong together.
    pub max_funder_wallets: usize,
    pub risk_high_threshold: f64,
    pub risk_medium_threshold: f64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            rpc_urls: vec![
                "https://rpc.linea.build".into(),
                "https://linea-rpc.publicnode.com".into(),
                "https://1rpc.io/linea".into(),
            ],
            database_path: "./data/sybil.db".into(),
            api_host: "127.0.0.1".into(),
            api_port: 8080,
            min_transactions: 3,
            min_cluster_size: 3,
            link_threshold: 0.5,
            max_funder_wallets: 200,
            risk_high_threshold: 70.0,
            risk_medium_threshold: 40.0,
        }
    }
}

fn read<T: FromStr>(name: &str, default: T) -> Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    match env::var(name) {
        Ok(v) if !v.trim().is_empty() => v
            .trim()
            .parse()
            .with_context(|| format!("{name} is not valid: {v}")),
        _ => Ok(default),
    }
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();
        let d = Config::default();
        let rpc_urls = match env::var("LINEA_RPC_URLS") {
            Ok(v) if !v.trim().is_empty() => v
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            _ => d.rpc_urls,
        };
        Ok(Config {
            rpc_urls,
            database_path: read("DATABASE_PATH", d.database_path)?,
            api_host: read("API_HOST", d.api_host)?,
            api_port: read("API_PORT", d.api_port)?,
            min_transactions: read("MIN_TRANSACTIONS", d.min_transactions)?,
            min_cluster_size: read("MIN_CLUSTER_SIZE", d.min_cluster_size)?,
            link_threshold: read("LINK_THRESHOLD", d.link_threshold)?,
            max_funder_wallets: read("MAX_FUNDER_WALLETS", d.max_funder_wallets)?,
            risk_high_threshold: read("RISK_HIGH_THRESHOLD", d.risk_high_threshold)?,
            risk_medium_threshold: read("RISK_MEDIUM_THRESHOLD", d.risk_medium_threshold)?,
        })
    }
}
