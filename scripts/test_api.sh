#!/bin/bash

# Test script for Sybil Detection Engine API

BASE_URL="http://localhost:8080"

echo "Testing Sybil Detection Engine API"
echo "==================================="
echo ""

# Test health check
echo "1. Health Check"
curl -s "$BASE_URL/health" | jq .
echo ""
echo ""

# Test wallet analysis
echo "2. Wallet Analysis"
WALLET="0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb"
curl -s "$BASE_URL/wallet/$WALLET" | jq .
echo ""
echo ""

# Test cluster analysis
echo "3. Cluster Analysis"
CLUSTER="cluster_42"
curl -s "$BASE_URL/cluster/$CLUSTER" | jq .
echo ""
echo ""

# Test protocol summary
echo "4. Protocol Summary"
curl -s "$BASE_URL/protocol/summary" | jq .
echo ""
echo ""

# Test non-existent wallet (should return 404)
echo "5. Non-existent Wallet (should return 404)"
curl -s -w "\nHTTP Status: %{http_code}\n" "$BASE_URL/wallet/0xNonExistent"
echo ""

echo "==================================="
echo "API tests complete"
