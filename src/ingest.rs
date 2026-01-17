use crate::models::*;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use ethers::prelude::*;
use polars::prelude::*;
use std::collections::HashMap;
use std::path::Path;

pub struct DataIngester {
    rpc_url: String,
    backup_rpc_url: Option<String>,
}

impl DataIngester {
    pub fn new(rpc_url: String) -> Self {
        DataIngester { 
            rpc_url,
            backup_rpc_url: None,
        }
    }

    pub fn with_backup(rpc_url: String, backup_rpc_url: String) -> Self {
        DataIngester {
            rpc_url,
            backup_rpc_url: Some(backup_rpc_url),
        }
    }

    /// Ingest from Parquet file (Dune export)
    pub fn ingest_from_parquet(&self, file_path: &str) -> Result<Vec<WalletActivity>> {
        let df = LazyFrame::scan_parquet(file_path, Default::default())?
            .collect()?;

        self.parse_dataframe_to_wallet_activity(df)
    }

    /// Ingest from CSV file
    pub fn ingest_from_csv(&self, file_path: &str) -> Result<Vec<WalletActivity>> {
        let df = LazyCsvReader::new(file_path)
            .finish()?
            .collect()?;

        self.parse_dataframe_to_wallet_activity(df)
    }

    fn parse_dataframe_to_wallet_activity(&self, df: DataFrame) -> Result<Vec<WalletActivity>> {
        let mut activities = Vec::new();

        let wallet_addresses = df.column("wallet_address")?.utf8()?;
        let tx_hashes = df.column("tx_hash")?.utf8()?;
        let block_times = df.column("block_time")?.utf8()?;
        let tx_counts = df.column("tx_count")?.i64()?;
        let active_days = df.column("active_days")?.i64()?;
        let contracts = df.column("contracts_interacted")?.i64()?;
        let volumes = df.column("volume")?.f64()?;

        for i in 0..df.height() {
            let wallet_address = wallet_addresses.get(i).context("Missing wallet_address")?;
            let tx_hash = tx_hashes.get(i).context("Missing tx_hash")?;
            let block_time_str = block_times.get(i).context("Missing block_time")?;
            let tx_count = tx_counts.get(i).context("Missing tx_count")?;
            let active_day = active_days.get(i).context("Missing active_days")?;
            let contract = contracts.get(i).context("Missing contracts_interacted")?;
            let volume = volumes.get(i).context("Missing volume")?;

            let block_time = DateTime::parse_from_rfc3339(block_time_str)
                .context("Invalid block_time format")?
                .with_timezone(&Utc);

            activities.push(WalletActivity {
                wallet_address: wallet_address.to_string(),
                block_time,
                tx_hash: tx_hash.to_string(),
                tx_count,
                active_days: active_day,
                contracts_interacted: contract,
                volume,
            });
        }

        Ok(activities)
    }

    /// Ingest from RPC (live indexing from Linea)
    pub async fn ingest_from_rpc(
        &self,
        start_block: u64,
        end_block: u64,
    ) -> Result<Vec<WalletActivity>> {
        // Try primary Linea RPC endpoint
        let provider = match Provider::<Http>::try_from(&self.rpc_url) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!("Primary Linea RPC failed: {}, trying backup", e);
                if let Some(backup) = &self.backup_rpc_url {
                    Provider::<Http>::try_from(backup.as_str())?
                } else {
                    return Err(e.into());
                }
            }
        };

        let mut activities = Vec::new();

        tracing::info!(
            "Starting Linea blockchain indexing from block {} to {}",
            start_block,
            end_block
        );

        for block_num in start_block..=end_block {
            // Fetch block with retry logic
            let block = match self.fetch_block_with_retry(&provider, block_num).await {
                Ok(Some(b)) => b,
                Ok(None) => {
                    tracing::warn!("Block {} not found on Linea", block_num);
                    continue;
                }
                Err(e) => {
                    tracing::error!("Failed to fetch block {}: {}", block_num, e);
                    continue;
                }
            };

            // Extract block timestamp
            let block_time = if let Some(timestamp) = block.timestamp {
                DateTime::from_timestamp(timestamp.as_u64() as i64, 0)
                    .unwrap_or_else(|| Utc::now())
            } else {
                Utc::now()
            };

            // Process transactions
            for tx in block.transactions {
                if let Some(from) = tx.from {
                    let activity = WalletActivity {
                        wallet_address: format!("{:?}", from).to_lowercase(),
                        block_time,
                        tx_hash: format!("{:?}", tx.hash).to_lowercase(),
                        tx_count: 1,
                        active_days: 1,
                        contracts_interacted: if tx.to.is_some() { 1 } else { 0 },
                        volume: tx.value.as_u128() as f64 / 1e18, // Convert from Wei to ETH
                    };
                    activities.push(activity);
                }
            }

            if block_num % 100 == 0 {
                tracing::info!(
                    "Processed Linea block {} ({} transactions so far)",
                    block_num,
                    activities.len()
                );
            }
        }

        tracing::info!(
            "Completed Linea indexing: {} transactions from {} blocks",
            activities.len(),
            end_block - start_block + 1
        );

        Ok(activities)
    }

    /// Fetch block with retry logic for Linea RPC
    async fn fetch_block_with_retry(
        &self,
        provider: &Provider<Http>,
        block_num: u64,
    ) -> Result<Option<Block<Transaction>>> {
        let mut retries = 0;
        let max_retries = 3;

        loop {
            match provider.get_block_with_txs(block_num).await {
                Ok(block) => return Ok(block),
                Err(e) => {
                    if retries >= max_retries {
                        return Err(anyhow::anyhow!(
                            "Failed to fetch block {} after {} retries: {}",
                            block_num,
                            max_retries,
                            e
                        ));
                    }
                    retries += 1;
                    tracing::warn!(
                        "Retry {}/{} for block {}: {}",
                        retries,
                        max_retries,
                        block_num,
                        e
                    );
                    tokio::time::sleep(tokio::time::Duration::from_secs(2u64.pow(retries))).await;
                }
            }
        }
    }

    /// Aggregate wallet activities
    pub fn aggregate_wallet_data(
        &self,
        activities: &[WalletActivity],
    ) -> HashMap<String, AggregatedWalletData> {
        let mut aggregated: HashMap<String, AggregatedWalletData> = HashMap::new();

        for activity in activities {
            let entry = aggregated
                .entry(activity.wallet_address.clone())
                .or_insert_with(|| AggregatedWalletData {
                    wallet_address: activity.wallet_address.clone(),
                    tx_timestamps: Vec::new(),
                    funding_sources: Vec::new(),
                    contracts_interacted: Vec::new(),
                    total_tx_count: 0,
                    total_volume: 0.0,
                    first_seen: activity.block_time,
                    last_seen: activity.block_time,
                });

            entry.tx_timestamps.push(activity.block_time);
            entry.total_tx_count += activity.tx_count;
            entry.total_volume += activity.volume;
            entry.first_seen = entry.first_seen.min(activity.block_time);
            entry.last_seen = entry.last_seen.max(activity.block_time);
        }

        aggregated
    }
}

#[derive(Debug, Clone)]
pub struct AggregatedWalletData {
    pub wallet_address: String,
    pub tx_timestamps: Vec<DateTime<Utc>>,
    pub funding_sources: Vec<String>,
    pub contracts_interacted: Vec<String>,
    pub total_tx_count: i64,
    pub total_volume: f64,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}

impl AggregatedWalletData {
    pub fn wallet_age_days(&self) -> i64 {
        (self.last_seen - self.first_seen).num_days()
    }
}
