.PHONY: build run test clean docker-up docker-down ingest analyze

build:
	cargo build --release

run:
	cargo run --release --bin api-server

test:
	cargo test

clean:
	cargo clean
	rm -rf data/*.duckdb

docker-up:
	docker-compose up -d

docker-down:
	docker-compose down

docker-build:
	docker-compose build

# Data ingestion examples
ingest-dune:
	cargo run --release --bin ingest -- --source dune --file data/transactions.parquet

ingest-csv:
	cargo run --release --bin ingest -- --source csv --file data/wallet_activity.csv

ingest-rpc:
	cargo run --release --bin ingest -- --source rpc --start-block 1000000 --end-block 1001000

# Analysis pipeline
analyze:
	cargo run --release --bin analyze

analyze-features:
	cargo run --release --bin analyze -- --stage features

analyze-clustering:
	cargo run --release --bin analyze -- --stage clustering

analyze-scoring:
	cargo run --release --bin analyze -- --stage scoring

# Development
dev:
	cargo watch -x 'run --bin api-server'

fmt:
	cargo fmt

lint:
	cargo clippy -- -D warnings
