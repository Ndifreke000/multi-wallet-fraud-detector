#!/bin/bash

# Test all Linea RPC endpoints for connectivity and performance

echo "========================================="
echo "Linea RPC Endpoint Testing"
echo "========================================="
echo ""

# Array of Linea RPC endpoints
declare -a ENDPOINTS=(
    "https://rpc.linea.build"
    "https://linea-rpc.publicnode.com"
    "https://1rpc.io/linea"
    "https://linea.drpc.org"
    "https://linea.api.pocket.network"
)

# Expected Linea Chain ID
LINEA_CHAIN_ID="0xe708"  # 59144 in hex

test_endpoint() {
    local endpoint=$1
    echo "Testing: $endpoint"
    
    # Test 1: Get chain ID
    local start_time=$(date +%s%N)
    local response=$(curl -s -X POST "$endpoint" \
        -H "Content-Type: application/json" \
        -d '{"jsonrpc":"2.0","method":"eth_chainId","params":[],"id":1}' \
        --max-time 5)
    local end_time=$(date +%s%N)
    local duration=$(( (end_time - start_time) / 1000000 ))
    
    if [ -z "$response" ]; then
        echo "  ❌ No response (timeout or connection failed)"
        echo ""
        return 1
    fi
    
    local chain_id=$(echo "$response" | jq -r '.result' 2>/dev/null)
    
    if [ "$chain_id" = "$LINEA_CHAIN_ID" ]; then
        echo "  ✅ Chain ID: $chain_id (Linea)"
        echo "  ⏱️  Response time: ${duration}ms"
        
        # Test 2: Get latest block
        local block_response=$(curl -s -X POST "$endpoint" \
            -H "Content-Type: application/json" \
            -d '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}' \
            --max-time 5)
        
        local block_num=$(echo "$block_response" | jq -r '.result' 2>/dev/null)
        if [ ! -z "$block_num" ] && [ "$block_num" != "null" ]; then
            local block_dec=$((16#${block_num:2}))
            echo "  📦 Latest block: $block_dec"
            echo "  ✅ Status: HEALTHY"
        else
            echo "  ⚠️  Could not fetch block number"
            echo "  ⚠️  Status: DEGRADED"
        fi
    else
        echo "  ❌ Wrong chain ID: $chain_id (expected $LINEA_CHAIN_ID)"
        echo "  ❌ Status: FAILED"
    fi
    
    echo ""
}

# Test all endpoints
for endpoint in "${ENDPOINTS[@]}"; do
    test_endpoint "$endpoint"
done

echo "========================================="
echo "Testing WebSocket endpoint"
echo "========================================="
echo ""

WSS_ENDPOINT="wss://linea-rpc.publicnode.com"
echo "Testing: $WSS_ENDPOINT"
echo "Note: WebSocket testing requires wscat (npm install -g wscat)"
echo ""

if command -v wscat &> /dev/null; then
    echo '{"jsonrpc":"2.0","method":"eth_chainId","params":[],"id":1}' | \
        timeout 5 wscat -c "$WSS_ENDPOINT" 2>/dev/null | grep -q "$LINEA_CHAIN_ID" && \
        echo "  ✅ WebSocket connection successful" || \
        echo "  ❌ WebSocket connection failed"
else
    echo "  ⚠️  wscat not installed, skipping WebSocket test"
fi

echo ""
echo "========================================="
echo "Recommendation"
echo "========================================="
echo ""
echo "Based on the tests above, configure your .env file with:"
echo "- LINEA_RPC_URL: The endpoint with lowest latency"
echo "- LINEA_BACKUP_RPC: A different healthy endpoint"
echo "- LINEA_RPC_WSS: $WSS_ENDPOINT (if WebSocket needed)"
echo ""
echo "Example .env configuration:"
echo "LINEA_RPC_URL=https://rpc.linea.build"
echo "LINEA_BACKUP_RPC=https://1rpc.io/linea"
echo "LINEA_RPC_WSS=wss://linea-rpc.publicnode.com"
echo ""
