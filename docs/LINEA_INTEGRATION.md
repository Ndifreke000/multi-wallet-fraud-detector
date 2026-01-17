# Linea Blockchain Integration Guide

## Overview

This guide covers integration with Linea blockchain for on-chain data ingestion and analysis.

## Linea RPC Endpoints

### Public Endpoints

The system supports multiple Linea RPC endpoints for redundancy:

| Provider | HTTP Endpoint | WebSocket | Notes |
|----------|--------------|-----------|-------|
| Linea Official | `https://rpc.linea.build` | `wss://rpc.linea.build` | Primary endpoint |
| PublicNode | `https://linea-rpc.publicnode.com` | `wss://linea-rpc.publicnode.com` | High reliability |
| 1RPC | `https://1rpc.io/linea` | - | Privacy-focused |
| DRPC | `https://linea.drpc.org` | - | Load balanced |
| Owlracle | `https://rpc.owlracle.info/linea/{API_KEY}` | - | Requires API key |

### Configuration

Set in `.env`:
```bash
LINEA_RPC_URL=https://rpc.linea.build
LINEA_RPC_WSS=wss://linea-rpc.publicnode.com
LINEA_BACKUP_RPC=https://1rpc.io/linea
```

### Rate Limits

Public endpoints have rate limits:
- Linea Official: ~50 req/s
- PublicNode: ~100 req/s
- 1RPC: ~25 req/s

For production, consider:
1. Using multiple endpoints with load balancing
2. Getting dedicated RPC access
3. Running your own Linea node

## Data Sources

### 1. Dune Analytics (Recommended)

**Advantages:**
- Pre-indexed data
- Fast ingestion
- SQL-based queries
- Parquet export

**Setup:**

1. Create Dune query for Linea transactions:

```sql
SELECT
    "from" as wallet_address,
    block_time,
    hash as tx_hash,
    COUNT(*) OVER (PARTITION BY "from") as tx_count,
    COUNT(DISTINCT DATE(block_time)) OVER (PARTITION BY "from") as active_days,
    COUNT(DISTINCT "to") OVER (PARTITION BY "from") as contracts_interacted,
    SUM(value/1e18) OVER (PARTITION BY "from") as volume
FROM linea.transactions
WHERE block_time >= NOW() - INTERVAL '30' DAY
    AND "from" IS NOT NULL
ORDER BY block_time DESC
```

2. Export as Parquet

3. Ingest:
```bash
./target/release/ingest --source dune --file data/linea_dune_export.parquet
```

### 2. Direct RPC Indexing

**Advantages:**
- Real-time data
- No third-party dependency
- Full control

**Disadvantages:**
- Slower
- Higher resource usage
- Rate limits

**Usage:**

```bash
# Index recent blocks
./target/release/ingest \
    --source rpc \
    --start-block 2000000 \
    --end-block 2001000
```

**Optimization:**

```rust
// Batch requests
let batch_size = 100;
for chunk in (start..end).step_by(batch_size) {
    let futures: Vec<_> = (chunk..chunk+batch_size)
        .map(|block| provider.get_block_with_txs(block))
        .collect();
    let results = futures::future::join_all(futures).await;
}
```

### 3. Linea Block Explorers

**Lineascan (Etherscan):**
- API: `https://api.lineascan.build/api`
- Requires API key
- Rate limit: 5 calls/second

**Blockscout:**
- API: `https://explorer.linea.build/api`
- No API key required
- Rate limit: 10 calls/second

**Example API call:**

```bash
curl "https://api.lineascan.build/api?module=account&action=txlist&address=0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb&startblock=0&endblock=99999999&sort=asc&apikey=YOUR_API_KEY"
```

## Linea-Specific Considerations

### Block Time

- Average: ~2-3 seconds
- Faster than Ethereum mainnet
- Consider in timing entropy calculations

### Gas Patterns

Linea has different gas dynamics:
- Lower gas costs
- Different usage patterns
- Adjust volume thresholds accordingly

### Contract Addresses

Common Linea contracts to monitor:
- Bridges: `0x...` (Linea Bridge)
- DEXs: Uniswap, SushiSwap deployments
- Lending: Aave, Compound forks

### Sybil Attack Vectors on Linea

**Common patterns:**

1. **Airdrop Farming**
   - Multiple wallets with similar activity
   - Coordinated bridge transactions
   - Minimal unique interactions

2. **Volume Manipulation**
   - Wash trading between related wallets
   - Circular token transfers
   - Coordinated DEX interactions

3. **Bridge Abuse**
   - Same funding source → multiple wallets → bridge
   - Coordinated bridge timing
   - Similar bridge amounts

## Data Pipeline for Linea

### Recommended Workflow

```bash
# 1. Initial historical data from Dune
./target/release/ingest --source dune --file data/linea_historical.parquet

# 2. Compute features
./target/release/analyze --stage features

# 3. Build graph and detect clusters
./target/release/analyze --stage clustering

# 4. Compute risk scores
./target/release/analyze --stage scoring

# 5. Start API server
./target/release/api-server

# 6. Incremental updates via RPC (cron job)
0 * * * * /opt/sybil-detection-engine/target/release/ingest --source rpc --start-block $(cat last_block.txt) --end-block latest
```

### Incremental Updates

For continuous monitoring:

```rust
// Pseudo-code for incremental indexing
let last_indexed_block = db.get_last_indexed_block()?;
let current_block = provider.get_block_number().await?;

for block in last_indexed_block..current_block {
    let activities = ingest_block(block).await?;
    db.insert_activities(&activities)?;
    
    if block % 1000 == 0 {
        // Recompute features and scores
        run_analysis_pipeline()?;
    }
}
```

## Linea-Specific Features

### Bridge Pattern Detection

```rust
pub fn detect_bridge_patterns(
    wallet_activities: &[WalletActivity],
) -> BridgePattern {
    let bridge_txs: Vec<_> = wallet_activities
        .iter()
        .filter(|a| is_bridge_contract(&a.contract))
        .collect();
    
    BridgePattern {
        bridge_count: bridge_txs.len(),
        avg_bridge_amount: calculate_avg(&bridge_txs),
        bridge_timing_regularity: calculate_entropy(&bridge_txs),
    }
}
```

### Cross-Chain Funding Detection

```rust
pub fn detect_cross_chain_funding(
    wallet: &str,
    linea_activities: &[WalletActivity],
) -> CrossChainFunding {
    // Check if first transaction is from bridge
    let first_tx = linea_activities.first()?;
    let is_bridged = is_bridge_contract(&first_tx.contract);
    
    CrossChainFunding {
        funded_via_bridge: is_bridged,
        funding_chain: detect_origin_chain(&first_tx),
        funding_amount: first_tx.volume,
    }
}
```

## Performance Optimization for Linea

### Parallel Block Processing

```rust
use rayon::prelude::*;

let activities: Vec<_> = (start_block..end_block)
    .into_par_iter()
    .map(|block| process_block(block))
    .flatten()
    .collect();
```

### Caching Strategy

```rust
// Cache frequently accessed Linea data
cache.set("linea:latest_block", current_block, 10); // 10s TTL
cache.set("linea:gas_price", gas_price, 60); // 1min TTL
```

## Monitoring Linea Integration

### Health Checks

```bash
# Check RPC connectivity
curl -X POST $LINEA_RPC_URL \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}'

# Check indexing lag
current_block=$(curl -s -X POST $LINEA_RPC_URL -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}' | jq -r '.result')
indexed_block=$(sqlite3 data/sybil_detection.duckdb "SELECT MAX(block_number) FROM wallet_activity")
echo "Lag: $((current_block - indexed_block)) blocks"
```

### Metrics to Track

- Blocks indexed per minute
- RPC request success rate
- Average block processing time
- Data freshness (indexing lag)

## Troubleshooting

### RPC Connection Issues

```bash
# Test all endpoints
for endpoint in \
    "https://rpc.linea.build" \
    "https://linea-rpc.publicnode.com" \
    "https://1rpc.io/linea"
do
    echo "Testing $endpoint"
    curl -s -X POST $endpoint \
        -H "Content-Type: application/json" \
        -d '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}' \
        | jq .
done
```

### Rate Limit Handling

```rust
use tokio::time::{sleep, Duration};

async fn fetch_with_retry(block: u64) -> Result<Block> {
    let mut retries = 0;
    loop {
        match provider.get_block(block).await {
            Ok(block) => return Ok(block),
            Err(e) if retries < 3 => {
                retries += 1;
                sleep(Duration::from_secs(2u64.pow(retries))).await;
            }
            Err(e) => return Err(e.into()),
        }
    }
}
```

## Future Enhancements

1. **Real-time WebSocket Streaming**
   - Subscribe to new blocks
   - Instant risk score updates

2. **Multi-chain Analysis**
   - Compare Linea patterns with Ethereum mainnet
   - Cross-chain Sybil detection

3. **Linea-specific ML Models**
   - Train on Linea-specific abuse patterns
   - Optimize thresholds for Linea ecosystem
