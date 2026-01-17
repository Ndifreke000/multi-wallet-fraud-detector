# Sybil Detection Engine API Documentation

## Base URL
```
http://localhost:8080
```

## Endpoints

### Health Check
```http
GET /health
```

**Response:**
```json
{
  "status": "healthy",
  "service": "sybil-detection-engine",
  "version": "0.1.0"
}
```

---

### Get Wallet Analysis
```http
GET /wallet/{address}
```

Returns comprehensive risk analysis for a specific wallet.

**Parameters:**
- `address` (path) - Ethereum wallet address (e.g., `0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb`)

**Response:**
```json
{
  "wallet_address": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
  "sybil_score": 78.5,
  "risk_label": "High",
  "cluster_id": "cluster_42",
  "top_contributing_features": [
    {
      "signal_name": "funding_source_similarity",
      "signal_value": 0.89,
      "contribution": 0.89,
      "explanation": "High funding source similarity (89.0%) with other wallets suggests coordinated funding"
    },
    {
      "signal_name": "cluster_membership",
      "signal_value": 14.0,
      "contribution": 0.14,
      "explanation": "Member of Sybil cluster cluster_42 with 14 wallets showing coordinated patterns"
    },
    {
      "signal_name": "tx_timing_entropy",
      "signal_value": 0.45,
      "contribution": 1.05,
      "explanation": "Low transaction timing entropy (0.45) suggests automated/bot behavior"
    }
  ]
}
```

**Status Codes:**
- `200 OK` - Success
- `404 Not Found` - Wallet not found in database
- `500 Internal Server Error` - Database error

---

### Get Cluster Analysis
```http
GET /cluster/{cluster_id}
```

Returns detailed analysis of a Sybil cluster including all member wallets and graph edges.

**Parameters:**
- `cluster_id` (path) - Cluster identifier (e.g., `cluster_42`)

**Response:**
```json
{
  "cluster_id": "cluster_42",
  "wallets": [
    "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
    "0x8f3Cf7ad23Cd3CaDbD9735AFf958023239c6A063",
    "0x1a2b3c4d5e6f7g8h9i0j1k2l3m4n5o6p7q8r9s0t"
  ],
  "cluster_size": 14,
  "avg_risk_score": 72.3,
  "internal_density": 0.85,
  "graph_edges": [
    {
      "wallet_a": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
      "wallet_b": "0x8f3Cf7ad23Cd3CaDbD9735AFf958023239c6A063",
      "interaction_weight": 0.78,
      "shared_funding_score": 0.92,
      "temporal_correlation": 0.67,
      "contract_overlap": 0.75
    }
  ]
}
```

**Status Codes:**
- `200 OK` - Success
- `404 Not Found` - Cluster not found
- `500 Internal Server Error` - Database error

---

### Get Protocol Summary
```http
GET /protocol/summary
```

Returns protocol-wide abuse metrics and trends.

**Response:**
```json
{
  "total_wallets_analyzed": 125847,
  "high_risk_percentage": 8.3,
  "medium_risk_percentage": 15.7,
  "low_risk_percentage": 76.0,
  "total_clusters": 342,
  "estimated_incentive_leakage": 1847293.45,
  "abuse_trend": [
    {
      "date": "2026-01-10T00:00:00Z",
      "high_risk_count": 9842,
      "cluster_count": 298,
      "avg_sybil_score": 65.3
    },
    {
      "date": "2026-01-17T00:00:00Z",
      "high_risk_count": 10445,
      "cluster_count": 342,
      "avg_sybil_score": 67.8
    }
  ],
  "last_updated": "2026-01-17T12:34:56Z"
}
```

**Status Codes:**
- `200 OK` - Success
- `500 Internal Server Error` - Database error

---

## Caching

All endpoints use Redis caching with a default TTL of 3600 seconds (1 hour). Cache keys:
- Wallet: `wallet:{address}`
- Cluster: `cluster:{cluster_id}`
- Protocol Summary: `protocol:summary`

## Rate Limiting

Currently no rate limiting is implemented. Consider adding rate limiting for production deployments.

## Error Responses

All errors follow this format:
```json
{
  "error": "Error message description"
}
```

## Performance

- Target response time: < 500ms (cached)
- Target response time: < 2s (uncached)
- Concurrent requests: Supports high concurrency via Tokio async runtime
