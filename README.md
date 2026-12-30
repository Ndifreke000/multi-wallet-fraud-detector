# Multi-Wallet Fraud Detector: finding one person behind many wallets

Finds wallets on the Linea network that are probably run by one person or one script, gives each wallet a risk score from 0 to 100, and says why in plain English.

Projects that hand out rewards per wallet lose money when one person opens hundreds of them. These are often called Sybil wallets. A score with reasons lets a team review them instead of blocking people blindly.

## Try it

You need [Rust](https://rustup.rs). Nothing else has to be installed or running.

```
make demo
```

This loads a small made-up data set, where 12 of the 61 wallets with enough activity are run by one script, and scores it:

```
Measured 61 wallets with at least 3 transactions
Linked groups: 1
Risk: 12 high, 1 medium, 48 low

 90.2  High    0x72696e6730303030000000000000000000000000
         - Belongs to a group of 12 linked wallets (cluster_1)
         - Shares 100% of its funders with another wallet
         - Sends transactions at almost identical gaps, like a script
```

The one medium wallet is the account that funded the 12. The sample was built to be easy to separate, so this shows that the method works as designed. It does not measure accuracy on real wallets.

## Use real data

Read the newest blocks straight from Linea, then score them:

```
cargo run --release --bin ingest -- rpc --blocks 200
cargo run --release --bin analyze
```

Add `--start 20000000` to begin at a chosen block. Progress is saved every 25 blocks, and loading the same block twice adds nothing.

Or load a CSV file, for example a Dune export, with these columns:

```
tx_hash,block_time,from_address,to_address,value_eth,is_contract_call
```

```
cargo run --release --bin ingest -- csv transactions.csv
```

A few hundred blocks cover only minutes. Group links and timing need days of data to mean much, so use an export for a real review.

## How the score is built

| Part | Points | What it measures |
| --- | --- | --- |
| Unusual behaviour | 40 | How far a wallet sits from the average on seven signals, counting only the suspicious direction |
| Linked group | 30 | How strongly it is tied to a group of wallets by funder (40%), timing (30%) and contracts (30%) |
| Warning signs | 30 | Fixed limits, such as sharing more than 70% of its funders with another wallet |

70 or more is high risk and 40 or more is medium. A wallet that is not part of a group cannot reach 70, whatever else it does.

The seven signals are variety in timing, shared funders, shared contracts, average gap, burstiness, age, and activity for its age. This is a statistical comparison, not a trained model.

Three things are ignored because they would link strangers: wallets with fewer than 3 transactions, senders that fund more than 200 wallets (usually exchanges), and contracts used by more than half of the wallets. The limits are in [.env.example](.env.example).

## API

```
cargo run --release --bin api-server
```

| Address | Returns |
| --- | --- |
| `GET /wallet/{address}` | Score, label, group and top three reasons |
| `GET /cluster/{id}` | Wallets in a group, their links and average score |
| `GET /protocol/summary` | Share of high, medium and low risk, and one point for each past run |
| `GET /health` | Whether the service is up |

It is read only and has no sign-in, so it listens on your own computer unless you set `API_HOST`. `docker compose up` also starts it on port 8080.

## Limits

- There is no labelled list of real Sybil wallets behind this, so its accuracy is unknown.
- Funding means plain ETH transfers inside the loaded data. Money that came through a contract or before the first block is not seen.
- Age is the time between the first and last transaction in the loaded data, not the true age of the wallet.
- People who share an employer or a friend can look linked. Treat a score as a reason to look, not as proof.

## Code

`src/pipeline.rs` shows the three stages in order. `features.rs`, `graph.rs`, `ml.rs` and `scoring.rs` hold one step each. Data is kept in a single SQLite file. Run the tests with `make test`.

The first version, from January 2026, did not compile and its analysis step was empty. Its documents are in [docs/history](docs/history).
