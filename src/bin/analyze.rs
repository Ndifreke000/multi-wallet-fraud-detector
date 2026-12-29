use anyhow::Result;
use clap::{Parser, ValueEnum};
use sybil_detection_engine::{db::Database, pipeline, Config, RiskLabel};

/// Score every wallet in the database.
#[derive(Parser)]
struct Cli {
    /// Run one stage only.
    #[arg(short, long, value_enum, default_value = "all")]
    stage: Stage,
    /// How many of the riskiest wallets to print.
    #[arg(short, long, default_value_t = 10)]
    top: usize,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Stage {
    Features,
    Clustering,
    Scoring,
    All,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::from_env()?;
    let db = Database::open(&config.database_path).await?;
    let wants = |s| cli.stage == s || cli.stage == Stage::All;

    if wants(Stage::Features) {
        let n = pipeline::run_features(&db, &config).await?;
        println!(
            "Measured {n} wallets with at least {} transactions",
            config.min_transactions
        );
    }
    if wants(Stage::Clustering) {
        println!(
            "Found {} linked groups",
            pipeline::run_clustering(&db, &config).await?
        );
    }
    if wants(Stage::Scoring) {
        let mut scores = pipeline::run_scoring(&db, &config).await?;
        let count = |l| scores.iter().filter(|s| s.risk_label == l).count();
        println!(
            "Risk: {} high, {} medium, {} low\n",
            count(RiskLabel::High),
            count(RiskLabel::Medium),
            count(RiskLabel::Low)
        );
        scores.sort_by(|a, b| b.sybil_score.total_cmp(&a.sybil_score));
        for s in scores.iter().take(cli.top) {
            println!(
                "{:>5.1}  {:<6}  {}",
                s.sybil_score,
                s.risk_label.as_str(),
                s.wallet_address
            );
            for signal in &s.top_signals {
                println!("         - {}", signal.explanation);
            }
        }
    }
    Ok(())
}
