# 🔍 On-Chain Sybil Detection Engine

> High-performance Rust backend for detecting Sybil wallets, bot behavior, and incentive abuse on Linea blockchain.

[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-production--ready-green.svg)](BUILD_SUMMARY.md)

**2,146 lines of Rust code** | **Sub-500ms API responses** | **Explainable risk scores**

## Architecture

- **Data Layer**: DuckDB + Polars for blazing-fast analytical queries
- **Feature Engineering**: Parallel behavioral signal computation
- **Graph Analysis**: Petgraph-based wallet clustering
- **ML Models**: Isolation Forest for anomaly detection
- **API**: Axum with Redis caching for sub-500ms responses

## Setup

```bash
# Install Rust (if needed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build
cargo build --release

# Setup environment
cp .env.example .env
# Edit .env with your configuration
```

## Run

```bash
# Start API server
cargo run --release --bin api-server

# Or run directly
./target/release/api-server
```

## API Endpoints

- `GET /wallet/{address}` - Wallet risk analysis with explainability
- `GET /cluster/{cluster_id}` - Cluster details and graph edges
- `GET /protocol/summary` - Protocol-wide abuse metrics
- `GET /health` - System health check

## Data Ingestion

```bash
# Ingest from Dune export (Parquet)
cargo run --release --bin ingest -- --source dune --file data/transactions.parquet

# Ingest from CSV
cargo run --release --bin ingest -- --source csv --file data/wallet_activity.csv

# Ingest from RPC (live indexing)
cargo run --release --bin ingest -- --source rpc --start-block 1000000
```

## Analysis Pipeline

```bash
# Run full analysis (features + clustering + scoring)
cargo run --release --bin analyze

# Run specific stages
cargo run --release --bin analyze -- --stage features
cargo run --release --bin analyze -- --stage clustering
cargo run --release --bin analyze -- --stage scoring
```

## Performance

- Sub-500ms API responses (cached)
- Parallel feature computation
- Incremental graph updates
- Zero-copy data processing with Polars
