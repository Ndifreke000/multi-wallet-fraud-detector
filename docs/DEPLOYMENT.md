# Deployment Guide

## Prerequisites

- Rust 1.75+ (for building from source)
- Docker & Docker Compose (for containerized deployment)
- Redis 7+ (for caching)
- 4GB+ RAM
- 20GB+ disk space (for data storage)

## Quick Start (Docker)

### 1. Clone and Configure

```bash
git clone <repository>
cd sybil-detection-engine

# Copy and edit environment variables
cp .env.example .env
nano .env
```

### 2. Start Services

```bash
# Start Redis and API server
docker-compose up -d

# Check logs
docker-compose logs -f api
```

### 3. Verify Deployment

```bash
curl http://localhost:8080/health
```

Expected response:
```json
{
  "status": "healthy",
  "service": "sybil-detection-engine",
  "version": "0.1.0"
}
```

## Manual Deployment

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 2. Install Redis

**Ubuntu/Debian:**
```bash
sudo apt update
sudo apt install redis-server
sudo systemctl start redis
```

**macOS:**
```bash
brew install redis
brew services start redis
```

### 3. Build Application

```bash
cd sybil-detection-engine
cargo build --release
```

Binaries will be in `target/release/`:
- `api-server` - API server
- `ingest` - Data ingestion tool
- `analyze` - Analysis pipeline

### 4. Configure Environment

```bash
cp .env.example .env
nano .env
```

Key configurations:
- `LINEA_RPC_URL` - Your Linea RPC endpoint
- `DATABASE_PATH` - Path to DuckDB file
- `REDIS_HOST` - Redis server address

### 5. Initialize Database

```bash
# Database is auto-initialized on first run
mkdir -p data
```

### 6. Start API Server

```bash
./target/release/api-server
```

Or with custom config:
```bash
RUST_LOG=debug ./target/release/api-server
```

## Data Ingestion

### From Dune Analytics

1. Export Linea transaction data from Dune as Parquet
2. Place file in `data/` directory
3. Run ingestion:

```bash
./target/release/ingest --source dune --file data/linea_transactions.parquet
```

### From CSV

```bash
./target/release/ingest --source csv --file data/wallet_activity.csv
```

CSV format:
```csv
wallet_address,block_time,tx_hash,tx_count,active_days,contracts_interacted,volume
0x...,2026-01-15T10:30:00Z,0x...,45,10,8,1250.50
```

### From RPC (Live Indexing)

```bash
./target/release/ingest --source rpc --start-block 1000000 --end-block 1001000
```

**Note:** RPC indexing is slower. Use for small ranges or real-time updates.

## Running Analysis

### Full Pipeline

```bash
./target/release/analyze
```

This runs:
1. Feature computation
2. Graph clustering
3. Risk scoring

### Individual Stages

```bash
# Compute features only
./target/release/analyze --stage features

# Run clustering only
./target/release/analyze --stage clustering

# Compute risk scores only
./target/release/analyze --stage scoring
```

## Production Deployment

### Using systemd (Linux)

Create `/etc/systemd/system/sybil-api.service`:

```ini
[Unit]
Description=Sybil Detection Engine API
After=network.target redis.service

[Service]
Type=simple
User=sybil
WorkingDirectory=/opt/sybil-detection-engine
Environment="RUST_LOG=info"
EnvironmentFile=/opt/sybil-detection-engine/.env
ExecStart=/opt/sybil-detection-engine/target/release/api-server
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
```

Enable and start:
```bash
sudo systemctl enable sybil-api
sudo systemctl start sybil-api
sudo systemctl status sybil-api
```

### Using Docker Compose (Recommended)

Production `docker-compose.yml`:

```yaml
version: '3.8'

services:
  redis:
    image: redis:7-alpine
    restart: always
    volumes:
      - redis_data:/data
    command: redis-server --appendonly yes --maxmemory 2gb --maxmemory-policy allkeys-lru

  api:
    build: .
    restart: always
    ports:
      - "8080:8080"
    environment:
      - LINEA_RPC_URL=${LINEA_RPC_URL}
      - DATABASE_PATH=/data/sybil_detection.duckdb
      - REDIS_HOST=redis
      - REDIS_PORT=6379
      - RUST_LOG=info
    volumes:
      - ./data:/data
    depends_on:
      - redis
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8080/health"]
      interval: 30s
      timeout: 10s
      retries: 3

volumes:
  redis_data:
```

### Nginx Reverse Proxy

```nginx
upstream sybil_api {
    server localhost:8080;
}

server {
    listen 80;
    server_name api.yourdomain.com;

    location / {
        proxy_pass http://sybil_api;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        
        # CORS headers
        add_header Access-Control-Allow-Origin *;
        add_header Access-Control-Allow-Methods "GET, OPTIONS";
        add_header Access-Control-Allow-Headers "Content-Type";
    }
}
```

## Monitoring

### Health Checks

```bash
# API health
curl http://localhost:8080/health

# Redis health
redis-cli ping
```

### Logs

**Docker:**
```bash
docker-compose logs -f api
```

**Systemd:**
```bash
journalctl -u sybil-api -f
```

### Metrics (TODO)

Future enhancement: Prometheus metrics endpoint

## Scaling

### Horizontal Scaling

1. Deploy multiple API instances
2. Use load balancer (Nginx, HAProxy)
3. Share Redis cache across instances
4. Share DuckDB file via NFS or replicate

### Vertical Scaling

- Increase Redis memory limit
- Allocate more CPU cores (parallel processing)
- Use faster storage (SSD) for DuckDB

### Caching Strategy

- Default TTL: 1 hour
- Adjust based on data freshness requirements
- Monitor cache hit rate

```bash
# Check Redis stats
redis-cli info stats
```

## Backup & Recovery

### Database Backup

```bash
# Backup DuckDB
cp data/sybil_detection.duckdb data/backup_$(date +%Y%m%d).duckdb

# Automated backup
0 2 * * * cp /opt/sybil-detection-engine/data/sybil_detection.duckdb /backups/sybil_$(date +\%Y\%m\%d).duckdb
```

### Redis Backup

Redis automatically persists to disk with AOF enabled.

Manual backup:
```bash
redis-cli BGSAVE
cp /var/lib/redis/dump.rdb /backups/
```

## Troubleshooting

### API Not Starting

```bash
# Check logs
docker-compose logs api

# Common issues:
# - Redis not running
# - Port 8080 already in use
# - Database file permissions
```

### Slow Queries

```bash
# Check cache hit rate
redis-cli info stats | grep keyspace

# Clear cache if needed
redis-cli FLUSHALL
```

### High Memory Usage

```bash
# Check Redis memory
redis-cli info memory

# Set memory limit
redis-cli CONFIG SET maxmemory 2gb
redis-cli CONFIG SET maxmemory-policy allkeys-lru
```

### RPC Connection Issues

- Try alternative Linea RPC endpoints
- Check rate limits
- Verify network connectivity

```bash
# Test RPC
curl -X POST https://rpc.linea.build \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}'
```

## Security Checklist

- [ ] Change default Redis password
- [ ] Use HTTPS (TLS) for API
- [ ] Implement rate limiting
- [ ] Restrict API access by IP (if needed)
- [ ] Regular security updates
- [ ] Monitor for suspicious activity
- [ ] Backup encryption

## Performance Tuning

### DuckDB

```sql
-- Optimize for read-heavy workload
PRAGMA threads=4;
PRAGMA memory_limit='4GB';
```

### Redis

```bash
# Optimize for caching
maxmemory 2gb
maxmemory-policy allkeys-lru
save ""  # Disable RDB snapshots for pure cache
```

### Rust

```bash
# Build with optimizations
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

## Maintenance

### Regular Tasks

**Daily:**
- Monitor API health
- Check error logs
- Verify cache hit rate

**Weekly:**
- Run analysis pipeline
- Update risk scores
- Backup database

**Monthly:**
- Review and optimize queries
- Update dependencies
- Security audit

### Updates

```bash
# Pull latest code
git pull

# Rebuild
cargo build --release

# Restart service
docker-compose restart api
# or
sudo systemctl restart sybil-api
```
