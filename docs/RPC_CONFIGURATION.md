# Linea RPC Configuration Guide

## Overview

The Sybil Detection Engine connects to Linea blockchain via RPC endpoints for real-time data ingestion. This guide covers RPC configuration, failover, and optimization.

## Linea Chain Information

- **Chain ID**: 59144 (0xe708 in hex)
- **Network**: Linea Mainnet
- **Block Time**: ~2-3 seconds
- **Native Token**: ETH

## Available RPC Endpoints

### 1. Official Linea RPC (Recommended)

```
HTTP:  https://rpc.linea.build
WSS:   wss://rpc.linea.build
```

**Characteristics:**
- Official endpoint by Linea
- High reliability
- Rate limit: ~50 req/s
- Best for production

### 2. PublicNode

```
HTTP:  https://linea-rpc.publicnode.com
WSS:   wss://linea-rpc.publicnode.com
```

**Characteristics:**
- Community-run infrastructure
- Good reliability
- Rate limit: ~100 req/s
- Free tier available

### 3. 1RPC (Privacy-focused)

```
HTTP:  https://1rpc.io/linea
```

**Characteristics:**
- Privacy-preserving
- No request logging
- Rate limit: ~25 req/s
- Good for sensitive queries

### 4. DRPC

```
HTTP:  https://linea.drpc.org
```

**Characteristics:**
- Load-balanced infrastructure
- Good uptime
- Moderate rate limits

### 5. Pocket Network

```
HTTP:  https://linea.api.pocket.network
```

**Characteristics:**
- Decentralized RPC network
- Variable performance
- Free tier available

### 6. Owlracle (API Key Required)

```
HTTP:  https://rpc.owlracle.info/linea/{YOUR_API_KEY}
```

**Characteristics:**
- Requires API key
- Higher rate limits with paid plans
- Good for high-volume applications

## Configuration

### Environment Variables

Set in `.env` file:

```bash
# Primary endpoint (fastest/most reliable)
LINEA_RPC_URL=https://rpc.linea.build

# Backup endpoint (different provider)
LINEA_BACKUP_RPC=https://1rpc.io/linea

# WebSocket endpoint (for real-time subscriptions)
LINEA_RPC_WSS=wss://linea-rpc.publicnode.com
```

### Automatic Failover

The system automatically fails over to backup endpoints if primary fails:

1. Try `LINEA_RPC_URL`
2. If fails, try `LINEA_BACKUP_RPC`
3. If both fail, try all known endpoints
4. Return error if all fail

### Testing RPC Endpoints

Run the test script to check all endpoints:

```bash
./scripts/test_linea_rpc.sh
```

This will:
- Test connectivity to all endpoints
- Measure response times
- Verify chain ID (Linea = 59144)
- Check latest block number
- Recommend optimal configuration

## Rate Limiting

### Understanding Rate Limits

Public RPC endpoints have rate limits:

| Endpoint | Requests/Second | Requests/Day |
|----------|----------------|--------------|
| Linea Official | ~50 | ~4,320,000 |
| PublicNode | ~100 | ~8,640,000 |
| 1RPC | ~25 | ~2,160,000 |
| DRPC | ~50 | ~4,320,000 |

### Handling Rate Limits

The system includes automatic retry with exponential backoff:

```rust
// Automatic retry on rate limit
let mut retries = 0;
loop {
    match provider.get_block(block_num).await {
        Ok(block) => return Ok(block),
        Err(e) if retries < 3 => {
            retries += 1;
            sleep(Duration::from_secs(2u64.pow(retries))).await;
        }
        Err(e) => return Err(e),
    }
}
```

### Rate Limit Best Practices

1. **Use Multiple Endpoints**: Distribute load across providers
2. **Implement Caching**: Cache frequently accessed data
3. **Batch Requests**: Use `eth_batch` when possible
4. **Respect Limits**: Add delays between requests
5. **Monitor Usage**: Track request counts

## Performance Optimization

### 1. Connection Pooling

Reuse HTTP connections:

```rust
let provider = Provider::<Http>::try_from(url)?
    .interval(Duration::from_millis(2000));
```

### 2. Parallel Requests

Process multiple blocks in parallel:

```rust
use rayon::prelude::*;

let activities: Vec<_> = (start_block..end_block)
    .into_par_iter()
    .map(|block| process_block(block))
    .flatten()
    .collect();
```

### 3. Request Batching

Batch multiple RPC calls:

```rust
// Instead of N requests
for block in blocks {
    provider.get_block(block).await?;
}

// Use batch request (1 request)
let batch: Vec<_> = blocks.iter()
    .map(|&b| provider.get_block(b))
    .collect();
let results = futures::future::join_all(batch).await;
```

### 4. Local Caching

Cache block data locally:

```rust
// Cache in Redis
cache.set(&format!("block:{}", block_num), &block_data, 3600)?;

// Check cache before RPC call
if let Some(cached) = cache.get(&format!("block:{}", block_num))? {
    return Ok(cached);
}
```

## Monitoring

### Health Checks

Check RPC health periodically:

```bash
# Check primary endpoint
curl -X POST https://rpc.linea.build \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}'
```

Expected response:
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": "0x1a2b3c"
}
```

### Metrics to Track

1. **Response Time**: Average time per request
2. **Success Rate**: % of successful requests
3. **Error Rate**: % of failed requests
4. **Rate Limit Hits**: Number of 429 errors
5. **Failover Events**: Times backup was used

### Logging

Enable detailed RPC logging:

```bash
RUST_LOG=sybil_detection_engine=debug,ethers=debug
```

## Troubleshooting

### Connection Timeout

**Symptom**: Requests timeout after 5 seconds

**Solutions:**
1. Check network connectivity
2. Try different endpoint
3. Increase timeout in code
4. Check firewall rules

### Rate Limit Errors

**Symptom**: HTTP 429 errors

**Solutions:**
1. Reduce request rate
2. Use multiple endpoints
3. Implement request queuing
4. Get API key for higher limits

### Wrong Chain ID

**Symptom**: Chain ID is not 59144

**Solutions:**
1. Verify endpoint URL
2. Check for typos in configuration
3. Ensure endpoint is for Linea mainnet (not testnet)

### Stale Data

**Symptom**: Block numbers not increasing

**Solutions:**
1. Check endpoint health
2. Clear local cache
3. Switch to different endpoint
4. Verify endpoint is synced

## Advanced Configuration

### Custom RPC Provider

Create custom provider with specific settings:

```rust
use sybil_detection_engine::rpc::{LineaRpcConfig, LineaRpcProvider};

let config = LineaRpcConfig {
    primary: "https://rpc.linea.build".to_string(),
    backup: "https://1rpc.io/linea".to_string(),
    wss: "wss://linea-rpc.publicnode.com".to_string(),
};

let mut provider = LineaRpcProvider::new(config);
let rpc = provider.get_provider().await?;
```

### Load Balancing

Distribute requests across multiple endpoints:

```rust
let endpoints = vec![
    "https://rpc.linea.build",
    "https://linea-rpc.publicnode.com",
    "https://1rpc.io/linea",
];

let endpoint = endpoints[block_num as usize % endpoints.len()];
let provider = Provider::<Http>::try_from(endpoint)?;
```

### WebSocket Subscriptions

For real-time updates:

```rust
let ws = Provider::<Ws>::connect("wss://linea-rpc.publicnode.com").await?;
let mut stream = ws.subscribe_blocks().await?;

while let Some(block) = stream.next().await {
    println!("New Linea block: {}", block.number.unwrap());
}
```

## Production Recommendations

### High Availability Setup

1. **Primary**: Official Linea RPC
2. **Backup 1**: PublicNode
3. **Backup 2**: 1RPC
4. **Monitoring**: Health checks every 60s
5. **Alerting**: Notify on failover events

### Configuration Example

```bash
# Production .env
LINEA_RPC_URL=https://rpc.linea.build
LINEA_BACKUP_RPC=https://linea-rpc.publicnode.com
LINEA_RPC_WSS=wss://linea-rpc.publicnode.com

# Aggressive retry settings
RPC_RETRY_COUNT=5
RPC_RETRY_DELAY=2000
RPC_TIMEOUT=10000
```

### Scaling Considerations

For high-volume applications:

1. **Run Your Own Node**: Best performance and no rate limits
2. **Paid RPC Service**: Higher limits and SLA
3. **Multiple API Keys**: Rotate across different accounts
4. **Request Queuing**: Implement queue to respect rate limits
5. **Caching Layer**: Redis/Memcached for frequently accessed data

## Resources

- [Linea Documentation](https://docs.linea.build/)
- [Linea RPC Endpoints](https://docs.linea.build/developers/quickstart/info-contracts)
- [Ethers.rs Documentation](https://docs.rs/ethers/)
- [JSON-RPC Specification](https://ethereum.org/en/developers/docs/apis/json-rpc/)

## Support

If you encounter RPC issues:

1. Run `./scripts/test_linea_rpc.sh`
2. Check logs with `RUST_LOG=debug`
3. Try alternative endpoints
4. Open an issue with error details
