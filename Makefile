.PHONY: demo test run lint

# Load the made-up sample and score it
demo:
	cargo run --bin ingest -- csv examples/sample_transactions.csv
	cargo run --bin analyze

test:
	cargo test

run:
	cargo run --release --bin api-server

lint:
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
