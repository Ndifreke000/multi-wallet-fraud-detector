use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use sybil_detection_engine::{config::Config, db::Database, ingest::DataIngester};
use std::sync::Arc;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command(name = "ingest")]
#[command(about = "Ingest on-chain data from Linea blockchain")]
struct Cli {
    /// Data source type
    #[arg(short, long, value_enum)]
    source: DataSource,

    /// Input file path (for dune/csv sources)
    #[arg(short, long)]
    file: Option<String>,

    /// Start block (for RPC source)
    #[arg(long)]
    start_block: Option<u64>,

    /// End block (for RPC source)
    #[arg(long)]
    end_block: Option<u64>,
}

#[derive(Clone, ValueEnum)]
enum DataSource {
    Dune,
    Csv,
    Rpc,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "sybil_detection_engine=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cli = Cli::parse();
    let config = Config::from_env()?;

    info!("Starting data ingestion from Linea blockchain");
    info!("Primary Linea RPC: {}", config.linea_rpc_url);
    info!("Backup Linea RPC: {}", config.linea_backup_rpc);

    // Initialize database
    let db = Arc::new(Database::new(&config.database_path)?);
    
    // Create ingester with Linea RPC endpoints
    let ingester = DataIngester::with_backup(
        config.linea_rpc_url.clone(),
        config.linea_backup_rpc.clone(),
    );

    match cli.source {
        DataSource::Dune => {
            let file = cli.file.context("--file required for dune source")?;
            info!("Ingesting from Dune export: {}", file);
            
            let activities = ingester.ingest_from_parquet(&file)?;
            info!("Loaded {} wallet activities from Dune", activities.len());

            // TODO: Store activities in database
            info!("Ingestion complete");
        }
        DataSource::Csv => {
            let file = cli.file.context("--file required for csv source")?;
            info!("Ingesting from CSV: {}", file);
            
            let activities = ingester.ingest_from_csv(&file)?;
            info!("Loaded {} wallet activities from CSV", activities.len());

            // TODO: Store activities in database
            info!("Ingestion complete");
        }
        DataSource::Rpc => {
            let start = cli.start_block.context("--start-block required for rpc source")?;
            let end = cli.end_block.context("--end-block required for rpc source")?;
            
            info!("Ingesting from Linea RPC: blocks {} to {}", start, end);
            info!("This will index transactions directly from Linea blockchain");
            
            let activities = ingester.ingest_from_rpc(start, end).await?;
            info!("Loaded {} wallet activities from Linea RPC", activities.len());

            // TODO: Store activities in database
            info!("Ingestion complete");
        }
    }

    Ok(())
}
