use anyhow::{ensure, Context, Result};
use clap::{Parser, Subcommand};
use std::{fs::File, sync::Arc};
use sybil_detection_engine::{db::Database, ingest::read_csv, rpc::LineaClient, Config};

/// Load transactions into the database.
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    source: Source,
}

#[derive(Subcommand)]
enum Source {
    /// Read a CSV file, such as a Dune export.
    Csv { file: String },
    /// Read blocks straight from Linea.
    Rpc {
        /// First block. Leave it out to read the newest blocks.
        #[arg(long)]
        start: Option<u64>,
        /// How many blocks to read.
        #[arg(long, default_value_t = 200)]
        blocks: u64,
    },
}

const STEP: u64 = 25;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter(filter()).init();
    let cli = Cli::parse();
    let config = Config::from_env()?;
    let db = Database::open(&config.database_path).await?;

    let (mut read, mut added) = (0, 0);
    match cli.source {
        Source::Csv { file } => {
            let source = File::open(&file).with_context(|| format!("cannot open {file}"))?;
            let transactions = read_csv(source).with_context(|| format!("cannot read {file}"))?;
            read = transactions.len();
            added = db.insert_transactions(&transactions).await?;
        }
        Source::Rpc { start, blocks } => {
            ensure!(blocks > 0, "--blocks must be at least 1");
            let client = Arc::new(LineaClient::connect(&config.rpc_urls).await?);
            let start = match start {
                Some(n) => n,
                None => (client.latest_block().await? + 1).saturating_sub(blocks),
            };
            let end = start + blocks - 1;
            println!("Reading blocks {start} to {end}");
            let mut missed = Vec::new();
            // Saved in small steps, so stopping early keeps what was read.
            for first in (start..=end).step_by(STEP as usize) {
                let last = (first + STEP - 1).min(end);
                let mut range = client.range(first, last).await;
                read += range.transactions.len();
                added += db.insert_transactions(&range.transactions).await?;
                missed.append(&mut range.missed);
                println!("  up to block {last}: {read} transactions");
            }
            if !missed.is_empty() {
                println!("Not read: {} blocks {missed:?}", missed.len());
            }
        }
    }
    println!("Read {read} transactions, {added} of them new");
    Ok(())
}

fn filter() -> tracing_subscriber::EnvFilter {
    tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())
}
