FROM rust:1.75 as builder

WORKDIR /app

# Copy manifests
COPY Cargo.toml ./

# Copy source
COPY src ./src

# Build release
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binaries from builder
COPY --from=builder /app/target/release/api-server /usr/local/bin/
COPY --from=builder /app/target/release/ingest /usr/local/bin/
COPY --from=builder /app/target/release/analyze /usr/local/bin/

# Create data directory
RUN mkdir -p /data

EXPOSE 8080

CMD ["api-server"]
