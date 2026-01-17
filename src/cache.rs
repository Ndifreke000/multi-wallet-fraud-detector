use anyhow::Result;
use redis::{Client, Commands, Connection};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub struct CacheManager {
    client: Client,
    ttl: u64,
}

impl CacheManager {
    pub fn new(redis_url: &str, ttl: u64) -> Result<Self> {
        let client = Client::open(redis_url)?;
        Ok(CacheManager { client, ttl })
    }

    fn get_connection(&self) -> Result<Connection> {
        Ok(self.client.get_connection()?)
    }

    pub fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<Option<T>> {
        let mut conn = self.get_connection()?;
        let value: Option<String> = conn.get(key)?;
        
        match value {
            Some(v) => Ok(Some(serde_json::from_str(&v)?)),
            None => Ok(None),
        }
    }

    pub fn set<T: Serialize>(&self, key: &str, value: &T) -> Result<()> {
        let mut conn = self.get_connection()?;
        let serialized = serde_json::to_string(value)?;
        conn.set_ex(key, serialized, self.ttl)?;
        Ok(())
    }

    pub fn delete(&self, key: &str) -> Result<()> {
        let mut conn = self.get_connection()?;
        conn.del(key)?;
        Ok(())
    }

    pub fn exists(&self, key: &str) -> Result<bool> {
        let mut conn = self.get_connection()?;
        Ok(conn.exists(key)?)
    }

    /// Generate cache key for wallet analysis
    pub fn wallet_key(address: &str) -> String {
        format!("wallet:{}", address.to_lowercase())
    }

    /// Generate cache key for cluster analysis
    pub fn cluster_key(cluster_id: &str) -> String {
        format!("cluster:{}", cluster_id)
    }

    /// Generate cache key for protocol summary
    pub fn protocol_summary_key() -> String {
        "protocol:summary".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_keys() {
        assert_eq!(CacheManager::wallet_key("0xABC"), "wallet:0xabc");
        assert_eq!(CacheManager::cluster_key("cluster_1"), "cluster:cluster_1");
        assert_eq!(CacheManager::protocol_summary_key(), "protocol:summary");
    }
}
