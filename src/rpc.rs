/// Linea RPC endpoint management with automatic failover
use anyhow::Result;
use ethers::prelude::*;
use std::time::Duration;
use tracing::{info, warn};

/// Linea RPC endpoint configuration
#[derive(Debug, Clone)]
pub struct LineaRpcConfig {
    pub primary: String,
    pub backup: String,
    pub wss: String,
}

impl LineaRpcConfig {
    /// Create from environment or use defaults
    pub fn from_env() -> Self {
        Self {
            primary: std::env::var("LINEA_RPC_URL")
                .unwrap_or_else(|_| "https://rpc.linea.build".to_string()),
            backup: std::env::var("LINEA_BACKUP_RPC")
                .unwrap_or_else(|_| "https://1rpc.io/linea".to_string()),
            wss: std::env::var("LINEA_RPC_WSS")
                .unwrap_or_else(|_| "wss://linea-rpc.publicnode.com".to_string()),
        }
    }

    /// Get all available Linea RPC endpoints
    pub fn all_endpoints() -> Vec<String> {
        vec![
            "https://rpc.linea.build".to_string(),
            "https://linea-rpc.publicnode.com".to_string(),
            "https://1rpc.io/linea".to_string(),
            "https://linea.drpc.org".to_string(),
            "https://linea.api.pocket.network".to_string(),
        ]
    }
}

/// Linea RPC provider with automatic failover
pub struct LineaRpcProvider {
    config: LineaRpcConfig,
    current_provider: Option<Provider<Http>>,
}

impl LineaRpcProvider {
    pub fn new(config: LineaRpcConfig) -> Self {
        Self {
            config,
            current_provider: None,
        }
    }

    /// Get or create HTTP provider with failover
    pub async fn get_provider(&mut self) -> Result<&Provider<Http>> {
        if self.current_provider.is_none() {
            self.connect().await?;
        }
        Ok(self.current_provider.as_ref().unwrap())
    }

    /// Connect to Linea RPC with failover
    async fn connect(&mut self) -> Result<()> {
        // Try primary endpoint
        match self.try_connect(&self.config.primary).await {
            Ok(provider) => {
                info!("Connected to Linea primary RPC: {}", self.config.primary);
                self.current_provider = Some(provider);
                return Ok(());
            }
            Err(e) => {
                warn!("Primary Linea RPC failed: {}", e);
            }
        }

        // Try backup endpoint
        match self.try_connect(&self.config.backup).await {
            Ok(provider) => {
                info!("Connected to Linea backup RPC: {}", self.config.backup);
                self.current_provider = Some(provider);
                return Ok(());
            }
            Err(e) => {
                warn!("Backup Linea RPC failed: {}", e);
            }
        }

        // Try all other endpoints
        for endpoint in LineaRpcConfig::all_endpoints() {
            if endpoint == self.config.primary || endpoint == self.config.backup {
                continue;
            }

            match self.try_connect(&endpoint).await {
                Ok(provider) => {
                    info!("Connected to Linea RPC: {}", endpoint);
                    self.current_provider = Some(provider);
                    return Ok(());
                }
                Err(e) => {
                    warn!("Linea RPC {} failed: {}", endpoint, e);
                }
            }
        }

        Err(anyhow::anyhow!("All Linea RPC endpoints failed"))
    }

    /// Try to connect to a specific endpoint
    async fn try_connect(&self, url: &str) -> Result<Provider<Http>> {
        let provider = Provider::<Http>::try_from(url)?
            .interval(Duration::from_millis(2000));

        // Test connection by getting chain ID (Linea = 59144)
        let chain_id = provider.get_chainid().await?;
        if chain_id.as_u64() != 59144 {
            return Err(anyhow::anyhow!(
                "Wrong chain ID: expected 59144 (Linea), got {}",
                chain_id
            ));
        }

        Ok(provider)
    }

    /// Reconnect if current provider fails
    pub async fn reconnect(&mut self) -> Result<()> {
        self.current_provider = None;
        self.connect().await
    }
}

/// Test Linea RPC connectivity
pub async fn test_linea_rpc(url: &str) -> Result<bool> {
    let provider = Provider::<Http>::try_from(url)?;
    
    // Test by getting latest block number
    match tokio::time::timeout(Duration::from_secs(5), provider.get_block_number()).await {
        Ok(Ok(block_num)) => {
            info!("Linea RPC {} is healthy (block: {})", url, block_num);
            Ok(true)
        }
        Ok(Err(e)) => {
            warn!("Linea RPC {} error: {}", url, e);
            Ok(false)
        }
        Err(_) => {
            warn!("Linea RPC {} timeout", url);
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_linea_rpc_config() {
        let config = LineaRpcConfig::from_env();
        assert!(!config.primary.is_empty());
        assert!(!config.backup.is_empty());
        assert!(!config.wss.is_empty());
    }

    #[tokio::test]
    async fn test_all_endpoints() {
        let endpoints = LineaRpcConfig::all_endpoints();
        assert!(endpoints.len() >= 5);
        assert!(endpoints.iter().any(|e| e.contains("linea")));
    }
}
