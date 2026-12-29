# Sybil Detection Engine - Project Summary

## Overview

A high-performance Rust backend system for detecting Sybil wallets, bot behavior, and incentive abuse on the Linea blockchain. Designed to power read-only analytics dashboards with sub-500ms API response times.

## Key Features

### 🎯 Core Capabilities

- **Sybil Detection** - Identify coordinated wallet clusters through graph analysis
- **Bot Detection** - Detect automated behavior via transaction timing patterns
- **Incentive Abuse Quantification** - Estimate protocol-level leakage
- **Explainable Risk Scores** - Every score includes top 3 contributing signals with human-readable explanations
- **Fast Analytics** - Sub-500ms cached responses, <2s uncached

### 🔧 Technical Stack

- **Language**: Rust (high performance, memory safety)
- **Database**: DuckDB (embedded analytical database)
- **Cache**: Redis (sub-500ms responses)
- **Web Framework**: Axum (async, high concurrency)
- **Data Processing**: Polars (zero-copy DataFrames)
- **Graph Analysis**: Petgraph (clustering algorithms)
- **Blockchain**: Ethers.rs (Linea RPC integration)

## Architecture

### Data Flow Pipeline

```
Data Sources → Ingestion → Feature Engineering → Graph Analysis → ML Anomaly Detection → Risk Scoring → API
```

### Components

1. **Data Ingestion Layer**
   - Dune Analytics (Parquet exports)
   - CSV files
   - Direct RPC indexing
   - Polars for fast data processing

2. **Feature Engineering**
   - Transaction timing entropy (bot detection)
   - Funding source similarity (Sybil detection)
   - Contract interaction overlap (coordination)
   - Burstiness score (campaign detection)
   - Activity mismatch (new wallet abuse)

3. **Graph Construction**
   - Wallet interaction networks
   - Edge weights from multiple signals
   - Community detection (Louvain-like)
   - Cluster density calculation

4. **Machine Learning**
   - Isolation Forest-like anomaly detection
   - Statistical outlier detection
   - Multi-dimensional feature analysis

5. **Risk Scoring**
   - Combined signal scoring (0-100)
   - Three-tier classification (Low/Medium/High)
   - Explainable top-3 contributing features

6. **API Layer**
   - REST endpoints
   - Redis caching
   - CORS support
   - JSON responses

## API Endpoints

### GET /wallet/{address}
Returns comprehensive risk analysis for a wallet including:
- Sybil score (0-100)
- Risk label (Low/Medium/High)
- Cluster membership
- Top 3 contributing signals with explanations

### GET /cluster/{cluster_id}
Returns cluster analysis including:
- All member wallets
- Cluster size and density
- Average risk score
- Graph edges for visualization

### GET /protocol/summary
Returns protocol-wide metrics:
- Total wallets analyzed
- Risk distribution percentages
- Total clusters detected
- Estimated incentive leakage
- Abuse trends over time

### GET /health
Health check endpoint

## Behavioral Features

### 1. Transaction Timing Entropy
- **Purpose**: Detect bot-like regular patterns
- **Range**: 0.0 - 5.0
- **Interpretation**: Lower = more bot-like

### 2. Funding Source Similarity
- **Purpose**: Detect shared funding origins
- **Range**: 0.0 - 1.0
- **Interpretation**: Higher = more likely Sybil

### 3. Contract Interaction Overlap
- **Purpose**: Identify coordinated contract usage
- **Range**: 0.0 - 1.0
- **Interpretation**: Higher = more coordinated

### 4. Burstiness Score
- **Purpose**: Detect temporal clustering
- **Range**: 0.0 - 5.0+
- **Interpretation**: Higher = more bursty/suspicious

### 5. Activity Mismatch
- **Purpose**: New wallets with high activity
- **Range**: 0.0 - 1.0
- **Interpretation**: Higher = more suspicious

## Linea Integration

### Supported RPC Endpoints
- Linea Official: `https://rpc.linea.build`
- PublicNode: `https://linea-rpc.publicnode.com`
- 1RPC: `https://1rpc.io/linea`
- DRPC: `https://linea.drpc.org`

### Data Sources
1. **Dune Analytics** (Recommended)
   - Pre-indexed data
   - Fast ingestion
   - SQL-based queries

2. **Direct RPC**
   - Real-time data
   - Full control
   - Slower but comprehensive

3. **Block Explorers**
   - Lineascan API
   - Blockscout API

## Performance Metrics

- **Feature Computation**: ~10,000 wallets/second
- **Graph Clustering**: ~50,000 edges/second
- **API Response (cached)**: <100ms
- **API Response (uncached)**: <2s
- **Memory Usage**: ~100 bytes per edge, ~56 bytes per wallet

## Deployment Options

### Docker Compose (Recommended)
```bash
docker-compose up -d
```

### Manual Build
```bash
cargo build --release
./target/release/api-server
```

### Quick Start
```bash
./scripts/quickstart.sh
```

## Project Structure

```
sybil-detection-engine/
├── src/
│   ├── lib.rs              # Library root
│   ├── models.rs           # Data models
│   ├── db.rs               # Database layer (DuckDB)
│   ├── features.rs         # Feature engineering
│   ├── graph.rs            # Graph analysis
│   ├── ml.rs               # Anomaly detection
│   ├── scoring.rs          # Risk scoring
│   ├── ingest.rs           # Data ingestion
│   ├── cache.rs            # Redis caching
│   ├── api.rs              # API endpoints
│   ├── config.rs           # Configuration
│   └── bin/
│       ├── api_server.rs   # API server
│       ├── ingest.rs       # Data ingestion CLI
│       └── analyze.rs      # Analysis pipeline CLI
├── docs/
│   ├── API.md              # API documentation
│   ├── ARCHITECTURE.md     # System architecture
│   ├── FEATURES.md         # Feature engineering details
│   ├── LINEA_INTEGRATION.md # Linea blockchain integration
│   └── DEPLOYMENT.md       # Deployment guide
├── examples/
│   └── sample_data.csv     # Sample data
├── scripts/
│   ├── quickstart.sh       # Quick start script
│   └── test_api.sh         # API testing script
├── Cargo.toml              # Rust dependencies
├── Dockerfile              # Container image
├── docker-compose.yml      # Docker orchestration
├── Makefile                # Build automation
└── README.md               # Main documentation
```

## Usage Examples

### 1. Ingest Data
```bash
# From Dune export
./target/release/ingest --source dune --file data/linea_transactions.parquet

# From CSV
./target/release/ingest --source csv --file data/wallet_activity.csv

# From RPC
./target/release/ingest --source rpc --start-block 1000000 --end-block 1001000
```

### 2. Run Analysis
```bash
# Full pipeline
./target/release/analyze

# Individual stages
./target/release/analyze --stage features
./target/release/analyze --stage clustering
./target/release/analyze --stage scoring
```

### 3. Query API
```bash
# Wallet analysis
curl http://localhost:8080/wallet/0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb

# Cluster analysis
curl http://localhost:8080/cluster/cluster_42

# Protocol summary
curl http://localhost:8080/protocol/summary
```

## Risk Scoring Algorithm

### Score Composition
- **Anomaly Score** (40%): Statistical outlier detection
- **Cluster Risk** (30%): Membership in Sybil clusters
- **Feature Risk** (30%): Direct feature thresholds

### Classification Thresholds
- **High Risk**: Score ≥ 70
- **Medium Risk**: 40 ≤ Score < 70
- **Low Risk**: Score < 40

### Explainability
Every risk score includes:
1. Top 3 contributing signals
2. Signal values
3. Contribution weights
4. Human-readable explanations

Example:
```json
{
  "signal_name": "funding_source_similarity",
  "signal_value": 0.89,
  "contribution": 0.89,
  "explanation": "High funding source similarity (89.0%) with other wallets suggests coordinated funding"
}
```

## Security & Privacy

- **Read-Only**: No write operations exposed
- **No PII**: Only wallet addresses (public data)
- **Rate Limiting**: Should be added for production
- **CORS**: Configurable for frontend integration

## Future Enhancements

1. **Real-time Updates** - WebSocket streaming for live risk scores
2. **Advanced ML** - Deep learning models for pattern recognition
3. **Multi-chain** - Support for other EVM chains
4. **Historical Trends** - Time-series analysis of abuse patterns
5. **Alert System** - Webhook notifications for high-risk wallets
6. **Prometheus Metrics** - Monitoring and observability
7. **GraphQL API** - Alternative to REST
8. **Frontend Dashboard** - React-based visualization

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines.

## Documentation

- **[README.md](README.md)** - Getting started
- **[API.md](docs/API.md)** - API reference
- **[ARCHITECTURE.md](docs/ARCHITECTURE.md)** - System design
- **[FEATURES.md](docs/FEATURES.md)** - Feature engineering
- **[LINEA_INTEGRATION.md](docs/LINEA_INTEGRATION.md)** - Blockchain integration
- **[DEPLOYMENT.md](docs/DEPLOYMENT.md)** - Production deployment

## License

[Add your license here]

## Support

- GitHub Issues: Bug reports and feature requests
- Discussions: Questions and community support

---

**Built with Rust 🦀 for high performance and reliability**
