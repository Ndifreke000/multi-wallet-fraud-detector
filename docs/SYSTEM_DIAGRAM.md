# System Architecture Diagram

## High-Level System Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                         DATA SOURCES                                 │
├─────────────────────────────────────────────────────────────────────┤
│  Dune Analytics  │  CSV Files  │  Linea RPC  │  Block Explorers    │
│   (Parquet)      │             │  (WebSocket)│   (REST API)        │
└────────┬─────────┴──────┬──────┴──────┬──────┴──────┬──────────────┘
         │                │             │             │
         └────────────────┴─────────────┴─────────────┘
                          │
                          ▼
         ┌────────────────────────────────────┐
         │     DATA INGESTION LAYER           │
         │  ┌──────────────────────────────┐  │
         │  │   DataIngester (Rust)        │  │
         │  │   - Polars DataFrames        │  │
         │  │   - Ethers.rs RPC Client     │  │
         │  │   - Parallel Processing      │  │
         │  └──────────────────────────────┘  │
         └────────────────┬───────────────────┘
                          │
                          ▼
         ┌────────────────────────────────────┐
         │   FEATURE ENGINEERING LAYER        │
         │  ┌──────────────────────────────┐  │
         │  │   FeatureEngine              │  │
         │  │   - Timing Entropy           │  │
         │  │   - Funding Similarity       │  │
         │  │   - Contract Overlap         │  │
         │  │   - Burstiness Score         │  │
         │  │   - Activity Mismatch        │  │
         │  └──────────────────────────────┘  │
         └────────────────┬───────────────────┘
                          │
                          ▼
         ┌────────────────────────────────────┐
         │     GRAPH CONSTRUCTION LAYER       │
         │  ┌──────────────────────────────┐  │
         │  │   GraphAnalyzer (Petgraph)   │  │
         │  │   - Build Wallet Network     │  │
         │  │   - Edge Weight Computation  │  │
         │  │   - Community Detection      │  │
         │  │   - Density Calculation      │  │
         │  └──────────────────────────────┘  │
         └────────────────┬───────────────────┘
                          │
                          ▼
         ┌────────────────────────────────────┐
         │    MACHINE LEARNING LAYER          │
         │  ┌──────────────────────────────┐  │
         │  │   AnomalyDetector            │  │
         │  │   - Isolation Forest-like    │  │
         │  │   - Statistical Analysis     │  │
         │  │   - Z-score Computation      │  │
         │  │   - Explainability           │  │
         │  └──────────────────────────────┘  │
         └────────────────┬───────────────────┘
                          │
                          ▼
         ┌────────────────────────────────────┐
         │      RISK SCORING LAYER            │
         │  ┌──────────────────────────────┐  │
         │  │   RiskScorer                 │  │
         │  │   - Multi-signal Aggregation │  │
         │  │   - Threshold Classification │  │
         │  │   - Top-3 Signal Selection   │  │
         │  │   - Human Explanations       │  │
         │  └──────────────────────────────┘  │
         └────────────────┬───────────────────┘
                          │
                          ▼
         ┌────────────────────────────────────┐
         │       PERSISTENCE LAYER            │
         │  ┌──────────────────────────────┐  │
         │  │   DuckDB (Embedded)          │  │
         │  │   - wallet_activity          │  │
         │  │   - wallet_features          │  │
         │  │   - wallet_edges             │  │
         │  │   - wallet_clusters          │  │
         │  │   - wallet_risk_scores       │  │
         │  │   - risk_signals             │  │
         │  └──────────────────────────────┘  │
         └────────────────┬───────────────────┘
                          │
                          ▼
         ┌────────────────────────────────────┐
         │        CACHING LAYER               │
         │  ┌──────────────────────────────┐  │
         │  │   Redis (In-Memory)          │  │
         │  │   - wallet:{address}         │  │
         │  │   - cluster:{id}             │  │
         │  │   - protocol:summary         │  │
         │  │   - TTL: 3600s               │  │
         │  └──────────────────────────────┘  │
         └────────────────┬───────────────────┘
                          │
                          ▼
         ┌────────────────────────────────────┐
         │          API LAYER                 │
         │  ┌──────────────────────────────┐  │
         │  │   Axum Web Framework         │  │
         │  │   GET /wallet/{address}      │  │
         │  │   GET /cluster/{id}          │  │
         │  │   GET /protocol/summary      │  │
         │  │   GET /health                │  │
         │  └──────────────────────────────┘  │
         └────────────────┬───────────────────┘
                          │
                          ▼
         ┌────────────────────────────────────┐
         │         CLIENTS                    │
         │   Frontend Dashboard │ CLI Tools   │
         │   Analytics Tools    │ Monitoring  │
         └────────────────────────────────────┘
```

## Data Flow Sequence

```
1. DATA INGESTION
   ├─ Dune Parquet → Polars DataFrame → WalletActivity[]
   ├─ CSV File → Polars DataFrame → WalletActivity[]
   └─ RPC Blocks → Ethers.rs → WalletActivity[]

2. FEATURE ENGINEERING
   WalletActivity[] → FeatureEngine → WalletFeatures[]
   ├─ Compute timing entropy
   ├─ Calculate funding similarity
   ├─ Measure contract overlap
   ├─ Analyze burstiness
   └─ Detect activity mismatch

3. GRAPH CONSTRUCTION
   WalletFeatures[] → GraphAnalyzer → WalletEdge[] + WalletCluster[]
   ├─ Build interaction graph
   ├─ Compute edge weights
   ├─ Detect communities
   └─ Calculate densities

4. ANOMALY DETECTION
   WalletFeatures[] → AnomalyDetector → AnomalyScores{}
   ├─ Build feature matrix
   ├─ Compute statistical distances
   ├─ Normalize scores
   └─ Generate explanations

5. RISK SCORING
   (WalletFeatures[], AnomalyScores{}, WalletCluster[]) → RiskScorer → WalletRiskScore[]
   ├─ Aggregate signals (40% anomaly + 30% cluster + 30% features)
   ├─ Classify risk level (High/Medium/Low)
   ├─ Select top-3 signals
   └─ Generate explanations

6. PERSISTENCE
   All Data → DuckDB
   ├─ Insert wallet_activity
   ├─ Insert wallet_features
   ├─ Insert wallet_edges
   ├─ Insert wallet_clusters
   └─ Insert wallet_risk_scores

7. API REQUEST
   HTTP Request → Cache Check → Database Query → Response
   ├─ Check Redis cache (hit: <100ms)
   ├─ Query DuckDB (miss: <2s)
   ├─ Cache result
   └─ Return JSON
```

## Component Interaction Matrix

```
┌─────────────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┐
│ Component   │ DB   │Cache │Graph │ML    │Score │API   │Ingest│
├─────────────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┤
│ Database    │  -   │  R   │  R   │  R   │  R   │  R   │  W   │
│ Cache       │  W   │  -   │  -   │  -   │  -   │  RW  │  -   │
│ Graph       │  RW  │  -   │  -   │  -   │  R   │  -   │  -   │
│ ML          │  RW  │  -   │  -   │  -   │  R   │  -   │  -   │
│ Scoring     │  RW  │  -   │  R   │  R   │  -   │  -   │  -   │
│ API         │  R   │  RW  │  -   │  -   │  -   │  -   │  -   │
│ Ingestion   │  W   │  -   │  -   │  -   │  -   │  -   │  -   │
└─────────────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┘

Legend: R = Read, W = Write, RW = Read/Write
```

## Deployment Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    PRODUCTION DEPLOYMENT                     │
└─────────────────────────────────────────────────────────────┘

                    ┌──────────────┐
                    │ Load Balancer│
                    │   (Nginx)    │
                    └──────┬───────┘
                           │
           ┌───────────────┼───────────────┐
           │               │               │
           ▼               ▼               ▼
    ┌──────────┐    ┌──────────┐    ┌──────────┐
    │ API      │    │ API      │    │ API      │
    │ Instance │    │ Instance │    │ Instance │
    │    #1    │    │    #2    │    │    #3    │
    └────┬─────┘    └────┬─────┘    └────┬─────┘
         │               │               │
         └───────────────┼───────────────┘
                         │
         ┌───────────────┴───────────────┐
         │                               │
         ▼                               ▼
  ┌─────────────┐                ┌─────────────┐
  │   Redis     │                │   DuckDB    │
  │   Cluster   │                │   (Shared)  │
  │  (Cache)    │                │  (Storage)  │
  └─────────────┘                └─────────────┘

         ┌───────────────────────────────┐
         │    Background Jobs            │
         ├───────────────────────────────┤
         │  Cron: Ingest (hourly)        │
         │  Cron: Analyze (daily)        │
         │  Cron: Backup (daily)         │
         └───────────────────────────────┘
```

## Performance Characteristics

```
┌─────────────────────────────────────────────────────────────┐
│                    PERFORMANCE METRICS                       │
└─────────────────────────────────────────────────────────────┘

Feature Computation:
[████████████████████████████████████] 10,000 wallets/sec

Graph Clustering:
[████████████████████████████████████] 50,000 edges/sec

API Response (Cached):
[██] <100ms

API Response (Uncached):
[████████] <2s

Memory per Wallet:
[█] ~56 bytes

Memory per Edge:
[██] ~100 bytes
```

## Security Layers

```
┌─────────────────────────────────────────────────────────────┐
│                      SECURITY STACK                          │
└─────────────────────────────────────────────────────────────┘

Layer 7: Application
├─ Input Validation (Address format)
├─ Read-Only Operations
└─ No PII Storage

Layer 6: API
├─ CORS Configuration
├─ Rate Limiting (TODO)
└─ Authentication (TODO)

Layer 5: Network
├─ HTTPS/TLS
├─ Firewall Rules
└─ DDoS Protection

Layer 4: Infrastructure
├─ Container Isolation
├─ Resource Limits
└─ Health Checks

Layer 3: Data
├─ Encrypted Backups
├─ Access Control
└─ Audit Logging
```

## Monitoring & Observability

```
┌─────────────────────────────────────────────────────────────┐
│                    MONITORING STACK                          │
└─────────────────────────────────────────────────────────────┘

Application Metrics:
├─ Request Rate
├─ Response Time (p50, p95, p99)
├─ Error Rate
├─ Cache Hit Rate
└─ Active Connections

System Metrics:
├─ CPU Usage
├─ Memory Usage
├─ Disk I/O
├─ Network I/O
└─ Database Connections

Business Metrics:
├─ Wallets Analyzed
├─ Clusters Detected
├─ High-Risk Wallets
├─ Estimated Leakage
└─ Analysis Freshness

Logging:
├─ Structured Logs (JSON)
├─ Log Levels (ERROR, WARN, INFO, DEBUG)
├─ Request Tracing
└─ Error Stack Traces
```
