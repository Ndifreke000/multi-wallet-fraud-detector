FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked --bins

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/api-server /app/target/release/ingest /app/target/release/analyze /usr/local/bin/
ENV DATABASE_PATH=/data/sybil.db API_HOST=0.0.0.0
VOLUME /data
EXPOSE 8080
CMD ["api-server"]
