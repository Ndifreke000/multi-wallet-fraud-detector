#!/bin/bash

set -e

echo "========================================="
echo "Sybil Detection Engine - Quick Start"
echo "========================================="
echo ""

# Check prerequisites
echo "Checking prerequisites..."

if ! command -v cargo &> /dev/null; then
    echo "❌ Rust not found. Please install: https://rustup.rs/"
    exit 1
fi
echo "✓ Rust found"

if ! command -v redis-cli &> /dev/null; then
    echo "⚠️  Redis not found. Starting with Docker..."
    if ! command -v docker &> /dev/null; then
        echo "❌ Docker not found. Please install Redis or Docker"
        exit 1
    fi
    docker run -d --name sybil-redis -p 6379:6379 redis:7-alpine
    echo "✓ Redis started in Docker"
else
    echo "✓ Redis found"
fi

# Create directories
echo ""
echo "Creating directories..."
mkdir -p data
mkdir -p logs
echo "✓ Directories created"

# Setup environment
echo ""
echo "Setting up environment..."
if [ ! -f .env ]; then
    cp .env.example .env
    echo "✓ Created .env file (please review and update if needed)"
else
    echo "✓ .env file already exists"
fi

# Build project
echo ""
echo "Building project (this may take a few minutes)..."
cargo build --release
echo "✓ Build complete"

# Initialize database
echo ""
echo "Initializing database..."
echo "Database will be auto-initialized on first run"

# Check if sample data exists
if [ ! -f examples/sample_data.csv ]; then
    echo "⚠️  No sample data found"
else
    echo ""
    echo "Ingesting sample data..."
    ./target/release/ingest --source csv --file examples/sample_data.csv || echo "⚠️  Sample data ingestion failed (this is OK for first run)"
fi

# Start API server in background
echo ""
echo "Starting API server..."
RUST_LOG=info ./target/release/api-server > logs/api.log 2>&1 &
API_PID=$!
echo "✓ API server started (PID: $API_PID)"

# Wait for server to start
echo ""
echo "Waiting for server to be ready..."
for i in {1..30}; do
    if curl -s http://localhost:8080/health > /dev/null 2>&1; then
        echo "✓ Server is ready!"
        break
    fi
    if [ $i -eq 30 ]; then
        echo "❌ Server failed to start. Check logs/api.log"
        kill $API_PID 2>/dev/null || true
        exit 1
    fi
    sleep 1
done

# Test API
echo ""
echo "Testing API..."
curl -s http://localhost:8080/health | jq . || echo "Response received (jq not installed for formatting)"

echo ""
echo "========================================="
echo "✓ Quick Start Complete!"
echo "========================================="
echo ""
echo "API Server: http://localhost:8080"
echo "API PID: $API_PID"
echo "Logs: logs/api.log"
echo ""
echo "Next steps:"
echo "1. Ingest data: ./target/release/ingest --source csv --file your_data.csv"
echo "2. Run analysis: ./target/release/analyze"
echo "3. Query API: curl http://localhost:8080/wallet/0x..."
echo ""
echo "To stop the server: kill $API_PID"
echo "Or use: make docker-up for full Docker deployment"
echo ""
echo "Documentation:"
echo "- API: docs/API.md"
echo "- Architecture: docs/ARCHITECTURE.md"
echo "- Deployment: docs/DEPLOYMENT.md"
echo "- Linea Integration: docs/LINEA_INTEGRATION.md"
echo ""
