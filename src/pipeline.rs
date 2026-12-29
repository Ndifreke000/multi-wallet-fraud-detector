//! The three analysis stages. Each one reads from the database and writes back to it.

use crate::{db::Database, features, graph, models::*, scoring, Config};
use anyhow::{bail, Result};

pub async fn run_features(db: &Database, config: &Config) -> Result<usize> {
    let transactions = db.transactions().await?;
    if transactions.is_empty() {
        bail!("no transactions loaded yet, run the ingest command first");
    }
    let features = features::compute(&features::collect(&transactions, config));
    db.replace_features(&features).await?;
    Ok(features.len())
}

pub async fn run_clustering(db: &Database, config: &Config) -> Result<usize> {
    let wallets = features::collect(&db.transactions().await?, config);
    let edges = graph::build_edges(&wallets);
    let clusters = graph::find_clusters(&edges, config.link_threshold, config.min_cluster_size);
    db.replace_graph(&edges, &clusters).await?;
    Ok(count(&clusters))
}

pub async fn run_scoring(db: &Database, config: &Config) -> Result<Vec<WalletRiskScore>> {
    let features = db.features().await?;
    if features.is_empty() {
        bail!("no wallet features yet, run the features stage first");
    }
    let clusters = db.clusters().await?;
    let scores = scoring::score_all(&features, &clusters, config);
    db.replace_scores(&scores, count(&clusters)).await?;
    Ok(scores)
}

fn count(clusters: &[WalletCluster]) -> usize {
    clusters
        .iter()
        .map(|c| &c.cluster_id)
        .collect::<std::collections::HashSet<_>>()
        .len()
}
