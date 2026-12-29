# 🚀 Quick Start Guide

Get the Sybil Detection Engine running in 5 minutes.

## Prerequisites

- Rust 1.75+ OR Docker
- Redis (or use Docker Compose)

## Option 1: Automated Quick Start (Recommended)

```bash
# Clone the repository
git clone <repository-url>
cd sybil-detection-engine

# Run the quick start script
./scripts/quickstart.sh
```

This will:
1. Check prerequisites
2. Build the project
3. Start Redis (if needed)
4. Initialize the database
5. Start the API server
6. Test the endpoints

## Option 2: Docker Compose (Easiest)

```bash
# Start everything with one command
docker-compose up -d

# Check logs
docker-compose logs -f api

# Test the API
curl http://localhost:8080/health
```

## Option 3: Manual Setup

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 2. Install Redis

**Ubuntu/Debian:**
```bash
sudo apt update && sudo apt install redis-server
sudo systemctl start redis
```

**macOS:**
```bash
brew install redis
brew services start redis
```

**Docker:**
```bash
docker run -d --name redis -p 6379:6379 redis:7-alpine
```

### 3. Build the Project

```bash
cargo build --release
```

### 4. Configure Environment

```bash
cp .env.example .env
# Edit .env if needed (defaults work for local development)
```

### 5. Start the API Server

```bash
./target/release/api-server
```

The server will start on `http://localhost:8080`

## Verify Installation

```bash
# Health check
curl http://localhost:8080/health

# Expected response:
# {
#   "status": "healthy",
#   "service": "sybil-detection-engine",
#   "version": "0.1.0"
# }
```

## Next Steps

### 1. Ingest Sample Data

```bash
# Ingest the sample CSV
./target/release/ingest --source csv --file examples/sample_data.csv
```

### 2. Run Analysis

```bash
# Run the full analysis pipeline
./target/release/analyze
```

### 3. Query the API

```bash
# Get wallet analysis
curl http://localhost:8080/wallet/0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb | jq

# Get protocol summary
curl http://localhost:8080/protocol/summary | jq
```

## Common Issues

### Port 8080 Already in Use

```bash
# Change the port in .env
echo "API_PORT=8081" >> .env
```

### Redis Connection Failed

```bash
# Check if Redis is running
redis-cli ping
# Should return: PONG

# If not running, start it:
sudo systemctl start redis  # Linux
brew services start redis   # macOS
```

### Build Errors

```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build --release
```

## Development Mode

For development with auto-reload:

```bash
# Install cargo-watch
cargo install cargo-watch

# Run with auto-reload
make dev
```

## Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_feature_computation
```

## Stopping the Server

```bash
# Find the process
ps aux | grep api-server

# Kill it
kill <PID>

# Or if started with Docker Compose
docker-compose down
```

## What's Next?

- 📖 Read the [API Documentation](docs/API.md)
- 🏗️ Understand the [Architecture](docs/ARCHITECTURE.md)
- 🔗 Learn about [Linea Integration](docs/LINEA_INTEGRATION.md)
- 🚀 Deploy to [Production](docs/DEPLOYMENT.md)

## Getting Help

- Check [BUILD_SUMMARY.md](BUILD_SUMMARY.md) for project overview
- Read [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines
- Open an issue for bugs or questions

---

**You're all set! 🎉**

The Sybil Detection Engine is now running and ready to analyze on-chain behavior.
