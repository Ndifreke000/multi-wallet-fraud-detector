//! Reads blocks from Linea, moving to the next endpoint when one fails.

use crate::models::Transaction;
use anyhow::{anyhow, bail, Context, Result};
use chrono::DateTime;
use serde_json::{json, Value};
use std::{sync::Arc, time::Duration};
use tokio::task::JoinSet;
use tracing::{info, warn};

const LINEA_CHAIN_ID: u64 = 59144;
const ROUNDS: u32 = 3;

pub struct LineaClient {
    http: reqwest::Client,
    urls: Vec<String>,
}

pub struct BlockRange {
    pub transactions: Vec<Transaction>,
    /// Blocks that could not be read from any endpoint.
    pub missed: Vec<u64>,
}

fn hex(v: &Value) -> Result<u128> {
    let s = v.as_str().context("expected a hex number")?;
    Ok(u128::from_str_radix(s.trim_start_matches("0x"), 16)?)
}

async fn ask(http: &reqwest::Client, url: &str, method: &str, params: Value) -> Result<Value> {
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let reply: Value = http
        .post(url)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    if let Some(e) = reply.get("error") {
        bail!("{e}");
    }
    Ok(reply["result"].clone())
}

impl LineaClient {
    /// Keeps only the endpoints that answer and are really Linea.
    pub async fn connect(urls: &[String]) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()?;
        let mut good = Vec::new();
        for url in urls {
            match ask(&http, url, "eth_chainId", json!([]))
                .await
                .and_then(|v| hex(&v))
            {
                Ok(id) if id == LINEA_CHAIN_ID as u128 => good.push(url.clone()),
                Ok(id) => warn!("{url} is chain {id}, not Linea. Skipped."),
                Err(e) => warn!("{url} did not answer: {e}"),
            }
        }
        if good.is_empty() {
            bail!("no Linea endpoint answered");
        }
        info!("reading Linea from {}", good.join(", "));
        Ok(LineaClient { http, urls: good })
    }

    async fn call(&self, method: &str, params: Value) -> Result<Value> {
        let mut last = anyhow!("no endpoint");
        for round in 0..ROUNDS {
            for url in &self.urls {
                match ask(&self.http, url, method, params.clone()).await {
                    Ok(v) => return Ok(v),
                    Err(e) => last = e,
                }
            }
            tokio::time::sleep(Duration::from_millis(500 << round)).await;
        }
        Err(last)
    }

    pub async fn latest_block(&self) -> Result<u64> {
        Ok(hex(&self.call("eth_blockNumber", json!([])).await?)? as u64)
    }

    async fn block(&self, number: u64) -> Result<Vec<Transaction>> {
        let block = self
            .call(
                "eth_getBlockByNumber",
                json!([format!("0x{number:x}"), true]),
            )
            .await?;
        if block.is_null() {
            bail!("block {number} does not exist");
        }
        parse_block(&block)
    }

    /// Reads eight blocks at a time.
    pub async fn range(self: &Arc<Self>, start: u64, end: u64) -> BlockRange {
        let (mut tasks, mut next) = (JoinSet::new(), start);
        let mut out = BlockRange {
            transactions: Vec::new(),
            missed: Vec::new(),
        };
        loop {
            while tasks.len() < 8 && next <= end {
                let (client, n) = (self.clone(), next);
                tasks.spawn(async move { (n, client.block(n).await) });
                next += 1;
            }
            match tasks.join_next().await {
                Some(Ok((_, Ok(mut found)))) => out.transactions.append(&mut found),
                Some(Ok((n, Err(e)))) => {
                    warn!("block {n} was not read: {e}");
                    out.missed.push(n);
                }
                Some(Err(e)) => warn!("a block reader stopped: {e}"),
                None => break,
            }
        }
        out.missed.sort_unstable();
        out
    }
}

pub fn parse_block(block: &Value) -> Result<Vec<Transaction>> {
    let seconds = hex(&block["timestamp"])? as i64;
    let block_time = DateTime::from_timestamp(seconds, 0).context("bad block time")?;
    block["transactions"]
        .as_array()
        .context("block has no transaction list")?
        .iter()
        .map(|t| {
            let text = |k: &str| t[k].as_str().map(str::to_lowercase);
            Ok(Transaction {
                tx_hash: text("hash").context("transaction has no hash")?,
                block_time,
                from_address: text("from").context("transaction has no sender")?,
                to_address: text("to"),
                value_eth: hex(&t["value"])? as f64 / 1e18,
                is_contract_call: t["input"].as_str().is_some_and(|i| i.len() > 2),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_becomes_transactions() {
        let block = json!({"timestamp": "0x65f00000", "transactions": [
            {"hash": "0xAB", "from": "0xC1", "to": "0xC2", "value": "0xde0b6b3a7640000", "input": "0x"},
            {"hash": "0xAC", "from": "0xC1", "to": null, "value": "0x0", "input": "0x6080"}]});
        let found = parse_block(&block).unwrap();
        assert_eq!(found[0].value_eth, 1.0);
        assert_eq!(found[0].from_address, "0xc1");
        assert!(!found[0].is_contract_call);
        assert_eq!(found[1].to_address, None);
        assert!(found[1].is_contract_call);
    }

    #[test]
    fn a_broken_block_is_an_error() {
        assert!(parse_block(&json!({"timestamp": "zz"})).is_err());
    }
}
