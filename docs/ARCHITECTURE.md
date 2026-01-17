# Sybil Detection Engine Architecture

## System Overview

The Sybil Detection Engine is a high-performance Rust backend designed to detect coordinated wallet behavior, Sybil attacks, and incentive abuse on the Linea blockchain.

## Architecture Layers

### 1. Data Ingestion Layer

**Purpose:** Import and normalize on-chain data from multiple sources

**Components:**
- `DataIngester` - Handles data import from Parquet, CSV, and RPC
- Polars DataFrames - Zero-copy data processing
- Ethers.rs - Blockchain RPC interaction

**Data Sources:**
- Dune Analytics exports (Parquet)
- Custom CSV files
- Direct RPC indexing from Linea nodes

**Output:** Normalized `WalletActivity` records

### 2. Feature Engineering Layer

**Purpose:** Compute behavioral signals from raw transaction data

**Components:**
- `FeatureEngine` - Parallel feature computation
- Statistical analysis functions
- Time-series analysis

**Features Computed:**
- **tx_timing_entropy** - Measures transaction regularity (bot detection)
- **funding_source_similarity** - Detects shared funding origins
- **contract_interaction_overlap** - Identifies coordinated contract usage
- **avg_tx_interval** - Average time between transactions
- **burstiness_score** - Temporal clustering of activity
- **activity_mismatch** - New wallets with high activity (suspicious)

**Output:** `WalletFeatures` records

### 3. Graph Construction Layer

**Purpose:** Build wallet interaction networks

**Components:**
- `GraphAnalyzer` - Petgraph-based graph construction
- Edge weight computation
- Community detection algorithms

**Graph Edges Based On:**
- Shared funding sources (weight: 0.4)
- Temporal correlation (weight: 0.3)
- Contract interaction overlap (weight: 0.3)

**Clustering Algorithm:**
- Connected components with weight threshold (0.5)
- Minimum cluster size filter
- Density calculation for cluster quality

**Output:** `WalletCluster` records with cluster membership

### 4. Machine Learning Layer

**Purpose:** Detect anomalous wallet behavior

**Components:**
- `AnomalyDetector` - Statistical anomaly detection
- Feature normalization
- Z-score computation

**Algorithm:**
- Mahalanobis-like distance calculation
- Multi-dimensional feature space analysis
- Sigmoid normalization to 0-1 range

**Output:** Anomaly scores per wallet

### 5. Risk Scoring Layer

**Purpose:** Combine signals into explainable risk scores

**Components:**
- `RiskScorer` - Multi-signal risk aggregation
- Threshold-based classification
- Explainability generation

**Score Composition:**
- Anomaly score: 40%
- Cluster membership: 30%
- Direct features: 30%

**Risk Labels:**
- High: score ≥ 70
- Medium: 40 ≤ score < 70
- Low: score < 40

**Output:** `WalletRiskScore` with top 3 contributing signals

### 6. Data Layer

**Purpose:** Persistent storage and fast queries

**Components:**
- DuckDB - Embedded analytical database
- Optimized schemas with indexes
- Connection pooling

**Tables:**
- `wallet_activity` - Raw transaction data
- `wallet_features` - Computed features
- `wallet_edges` - Graph edges
- `wallet_clusters` - Cluster membership
- `wallet_risk_scores` - Final risk scores
- `risk_signals` - Explainability data

### 7. Caching Layer

**Purpose:** Sub-500ms API response times

**Components:**
- Redis - In-memory cache
- TTL-based expiration (1 hour default)
- Automatic cache invalidation

**Cache Keys:**
- `wallet:{address}` - Wallet analysis
- `cluster:{cluster_id}` - Cluster analysis
- `protocol:summary` - Protocol metrics

### 8. API Layer

**Purpose:** Expose analytics via REST endpoints

**Components:**
- Axum - High-performance async web framework
- Tower middleware - CORS, tracing
- JSON serialization

**Endpoints:**
- `GET /wallet/{address}` - Wallet risk analysis
- `GET /cluster/{cluster_id}` - Cluster details
- `GET /protocol/summary` - Protocol-wide metrics
- `GET /health` - Health check

## Data Flow

```
┌─────────────────┐
│  Data Sources   │
│ (Dune/CSV/RPC)  │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Data Ingestion │
│   (Polars DF)   │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│Feature Engineer │
│  (Parallel)     │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Graph Builder   │
│  (Petgraph)     │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ ML Anomaly Det. │
│ (Isolation F.)  │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Risk Scoring   │
│ (Multi-signal)  │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│    DuckDB       │
│   (Storage)     │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│   Redis Cache   │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│   API Server    │
│    (Axum)       │
└─────────────────┘
```

## Performance Characteristics

### Throughput
- Feature computation: ~10,000 wallets/second
- Graph clustering: ~50,000 edges/second
- API response (cached): < 100ms
- API response (uncached): < 2s

### Scalability
- Horizontal: Multiple API instances behind load balancer
- Vertical: Parallel feature computation via Rayon
- Storage: DuckDB handles millions of wallets efficiently

### Memory Usage
- Graph in-memory: ~100 bytes per edge
- Feature vectors: ~56 bytes per wallet
- Cache: Configurable Redis memory limit

## Security Considerations

1. **Read-Only API** - No write operations exposed
2. **Input Validation** - Address format validation
3. **Rate Limiting** - Should be added for production
4. **CORS** - Configurable for frontend integration

## Deployment

### Development
```bash
make build
make docker-up
make run
```

### Production
```bash
docker-compose up -d
```

### Monitoring
- Tracing via `tracing` crate
- Metrics: TODO - Add Prometheus metrics
- Health checks: `/health` endpoint

## Future Enhancements

1. **Real-time Updates** - WebSocket streaming
2. **Advanced ML** - Deep learning models
3. **Multi-chain** - Support for other EVM chains
4. **Historical Trends** - Time-series analysis
5. **Alert System** - Webhook notifications for high-risk wallets
