//! SQLite storage. One file, no server to run.

use crate::models::*;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions, SqliteRow},
    Row, SqlitePool,
};
use std::path::Path;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS transactions (
    tx_hash TEXT PRIMARY KEY,
    block_time INTEGER NOT NULL,
    from_address TEXT NOT NULL,
    to_address TEXT,
    value_eth REAL NOT NULL,
    is_contract_call INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_tx_from ON transactions(from_address);
CREATE TABLE IF NOT EXISTS wallet_features (
    wallet_address TEXT PRIMARY KEY,
    tx_timing_entropy REAL NOT NULL,
    funding_source_similarity REAL NOT NULL,
    contract_interaction_overlap REAL NOT NULL,
    avg_tx_interval REAL NOT NULL,
    burstiness_score REAL NOT NULL,
    wallet_age_days INTEGER NOT NULL,
    activity_mismatch REAL NOT NULL,
    computed_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS wallet_edges (
    wallet_a TEXT NOT NULL,
    wallet_b TEXT NOT NULL,
    interaction_weight REAL NOT NULL,
    shared_funding_score REAL NOT NULL,
    temporal_correlation REAL NOT NULL,
    contract_overlap REAL NOT NULL,
    PRIMARY KEY (wallet_a, wallet_b)
);
CREATE TABLE IF NOT EXISTS wallet_clusters (
    wallet_address TEXT PRIMARY KEY,
    cluster_id TEXT NOT NULL,
    cluster_size INTEGER NOT NULL,
    internal_density REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_cluster ON wallet_clusters(cluster_id);
CREATE TABLE IF NOT EXISTS wallet_risk_scores (
    wallet_address TEXT PRIMARY KEY,
    sybil_score REAL NOT NULL,
    anomaly_score REAL NOT NULL,
    cluster_risk_contribution REAL NOT NULL,
    risk_label TEXT NOT NULL,
    cluster_id TEXT
);
CREATE TABLE IF NOT EXISTS risk_signals (
    wallet_address TEXT NOT NULL,
    signal_name TEXT NOT NULL,
    signal_value REAL NOT NULL,
    contribution REAL NOT NULL,
    explanation TEXT NOT NULL,
    PRIMARY KEY (wallet_address, signal_name)
);
CREATE TABLE IF NOT EXISTS analysis_runs (
    id INTEGER PRIMARY KEY,
    run_at INTEGER NOT NULL,
    wallets INTEGER NOT NULL,
    high_risk_count INTEGER NOT NULL,
    cluster_count INTEGER NOT NULL,
    avg_sybil_score REAL NOT NULL
);
";

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

fn time(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).unwrap_or_default()
}

fn features_row(r: SqliteRow) -> WalletFeatures {
    WalletFeatures {
        wallet_address: r.get(0),
        tx_timing_entropy: r.get(1),
        funding_source_similarity: r.get(2),
        contract_interaction_overlap: r.get(3),
        avg_tx_interval: r.get(4),
        burstiness_score: r.get(5),
        wallet_age_days: r.get(6),
        activity_mismatch: r.get(7),
        computed_at: time(r.get(8)),
    }
}

fn edge_row(r: SqliteRow) -> WalletEdge {
    WalletEdge {
        wallet_a: r.get(0),
        wallet_b: r.get(1),
        interaction_weight: r.get(2),
        shared_funding_score: r.get(3),
        temporal_correlation: r.get(4),
        contract_overlap: r.get(5),
    }
}

impl Database {
    pub async fn open(path: &str) -> Result<Self> {
        if let Some(dir) = Path::new(path)
            .parent()
            .filter(|d| !d.as_os_str().is_empty())
        {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("cannot create {}", dir.display()))?;
        }
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(options)
            .await
            .with_context(|| format!("cannot open {path}"))?;
        sqlx::raw_sql(SCHEMA).execute(&pool).await?;
        Ok(Database { pool })
    }

    /// Returns how many were new. Loading the same file twice adds nothing.
    pub async fn insert_transactions(&self, transactions: &[Transaction]) -> Result<u64> {
        let mut db = self.pool.begin().await?;
        let mut added = 0;
        for t in transactions {
            added += sqlx::query("INSERT OR IGNORE INTO transactions VALUES (?, ?, ?, ?, ?, ?)")
                .bind(&t.tx_hash)
                .bind(t.block_time.timestamp())
                .bind(&t.from_address)
                .bind(&t.to_address)
                .bind(t.value_eth)
                .bind(t.is_contract_call)
                .execute(&mut *db)
                .await?
                .rows_affected();
        }
        db.commit().await?;
        Ok(added)
    }

    pub async fn transactions(&self) -> Result<Vec<Transaction>> {
        let rows = sqlx::query("SELECT * FROM transactions ORDER BY block_time, tx_hash")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| Transaction {
                tx_hash: r.get(0),
                block_time: time(r.get(1)),
                from_address: r.get(2),
                to_address: r.get(3),
                value_eth: r.get(4),
                is_contract_call: r.get(5),
            })
            .collect())
    }

    // Each stage replaces its own results, so old wallets never linger.

    pub async fn replace_features(&self, features: &[WalletFeatures]) -> Result<()> {
        let mut db = self.pool.begin().await?;
        sqlx::query("DELETE FROM wallet_features")
            .execute(&mut *db)
            .await?;
        for f in features {
            sqlx::query("INSERT INTO wallet_features VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
                .bind(&f.wallet_address)
                .bind(f.tx_timing_entropy)
                .bind(f.funding_source_similarity)
                .bind(f.contract_interaction_overlap)
                .bind(f.avg_tx_interval)
                .bind(f.burstiness_score)
                .bind(f.wallet_age_days)
                .bind(f.activity_mismatch)
                .bind(f.computed_at.timestamp())
                .execute(&mut *db)
                .await?;
        }
        Ok(db.commit().await?)
    }

    pub async fn features(&self) -> Result<Vec<WalletFeatures>> {
        let rows = sqlx::query("SELECT * FROM wallet_features ORDER BY wallet_address")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(features_row).collect())
    }

    pub async fn replace_graph(
        &self,
        edges: &[WalletEdge],
        clusters: &[WalletCluster],
    ) -> Result<()> {
        let mut db = self.pool.begin().await?;
        sqlx::query("DELETE FROM wallet_edges")
            .execute(&mut *db)
            .await?;
        sqlx::query("DELETE FROM wallet_clusters")
            .execute(&mut *db)
            .await?;
        for e in edges {
            sqlx::query("INSERT INTO wallet_edges VALUES (?, ?, ?, ?, ?, ?)")
                .bind(&e.wallet_a)
                .bind(&e.wallet_b)
                .bind(e.interaction_weight)
                .bind(e.shared_funding_score)
                .bind(e.temporal_correlation)
                .bind(e.contract_overlap)
                .execute(&mut *db)
                .await?;
        }
        for c in clusters {
            sqlx::query("INSERT INTO wallet_clusters VALUES (?, ?, ?, ?)")
                .bind(&c.wallet_address)
                .bind(&c.cluster_id)
                .bind(c.cluster_size as i64)
                .bind(c.internal_density)
                .execute(&mut *db)
                .await?;
        }
        Ok(db.commit().await?)
    }

    pub async fn clusters(&self) -> Result<Vec<WalletCluster>> {
        let rows = sqlx::query("SELECT * FROM wallet_clusters ORDER BY wallet_address")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| WalletCluster {
                wallet_address: r.get(0),
                cluster_id: r.get(1),
                cluster_size: r.get::<i64, _>(2) as usize,
                internal_density: r.get(3),
            })
            .collect())
    }

    pub async fn replace_scores(
        &self,
        scores: &[WalletRiskScore],
        cluster_count: usize,
    ) -> Result<()> {
        let mut db = self.pool.begin().await?;
        sqlx::query("DELETE FROM wallet_risk_scores")
            .execute(&mut *db)
            .await?;
        sqlx::query("DELETE FROM risk_signals")
            .execute(&mut *db)
            .await?;
        for s in scores {
            sqlx::query("INSERT INTO wallet_risk_scores VALUES (?, ?, ?, ?, ?, ?)")
                .bind(&s.wallet_address)
                .bind(s.sybil_score)
                .bind(s.anomaly_score)
                .bind(s.cluster_risk_contribution)
                .bind(s.risk_label.as_str())
                .bind(&s.cluster_id)
                .execute(&mut *db)
                .await?;
            for signal in &s.top_signals {
                sqlx::query("INSERT INTO risk_signals VALUES (?, ?, ?, ?, ?)")
                    .bind(&s.wallet_address)
                    .bind(&signal.signal_name)
                    .bind(signal.signal_value)
                    .bind(signal.contribution)
                    .bind(&signal.explanation)
                    .execute(&mut *db)
                    .await?;
            }
        }
        let high = scores
            .iter()
            .filter(|s| s.risk_label == RiskLabel::High)
            .count();
        let average =
            scores.iter().map(|s| s.sybil_score).sum::<f64>() / scores.len().max(1) as f64;
        sqlx::query(
            "INSERT INTO analysis_runs (run_at, wallets, high_risk_count, cluster_count, avg_sybil_score)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(Utc::now().timestamp())
        .bind(scores.len() as i64)
        .bind(high as i64)
        .bind(cluster_count as i64)
        .bind(average)
        .execute(&mut *db)
        .await?;
        Ok(db.commit().await?)
    }

    pub async fn wallet(&self, address: &str) -> Result<Option<WalletAnalysis>> {
        let address = address.to_lowercase();
        let Some(row) = sqlx::query(
            "SELECT sybil_score, risk_label, cluster_id FROM wallet_risk_scores WHERE wallet_address = ?",
        )
        .bind(&address)
        .fetch_optional(&self.pool)
        .await?
        else {
            return Ok(None);
        };
        let signals = sqlx::query(
            "SELECT signal_name, signal_value, contribution, explanation FROM risk_signals
             WHERE wallet_address = ? ORDER BY contribution DESC",
        )
        .bind(&address)
        .fetch_all(&self.pool)
        .await?;
        Ok(Some(WalletAnalysis {
            wallet_address: address,
            sybil_score: row.get(0),
            risk_label: RiskLabel::parse(row.get(1)),
            cluster_id: row.get(2),
            top_contributing_features: signals
                .into_iter()
                .map(|r| RiskSignal {
                    signal_name: r.get(0),
                    signal_value: r.get(1),
                    contribution: r.get(2),
                    explanation: r.get(3),
                })
                .collect(),
        }))
    }

    pub async fn cluster(&self, id: &str) -> Result<Option<ClusterAnalysis>> {
        let rows = sqlx::query(
            "SELECT c.wallet_address, c.internal_density, COALESCE(s.sybil_score, 0.0)
             FROM wallet_clusters c LEFT JOIN wallet_risk_scores s USING (wallet_address)
             WHERE c.cluster_id = ? ORDER BY c.wallet_address",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;
        if rows.is_empty() {
            return Ok(None);
        }
        let edges = sqlx::query(
            "SELECT e.* FROM wallet_edges e
             JOIN wallet_clusters a ON a.wallet_address = e.wallet_a
             JOIN wallet_clusters b ON b.wallet_address = e.wallet_b
             WHERE a.cluster_id = ?1 AND b.cluster_id = ?1 ORDER BY e.wallet_a, e.wallet_b",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;
        let total: f64 = rows.iter().map(|r| r.get::<f64, _>(2)).sum();
        Ok(Some(ClusterAnalysis {
            cluster_id: id.to_string(),
            cluster_size: rows.len(),
            avg_risk_score: total / rows.len() as f64,
            internal_density: rows[0].get(1),
            wallets: rows.iter().map(|r| r.get(0)).collect(),
            graph_edges: edges.into_iter().map(edge_row).collect(),
        }))
    }

    pub async fn summary(&self) -> Result<ProtocolSummary> {
        let row = sqlx::query(
            "SELECT COUNT(*), COALESCE(SUM(risk_label = 'High'), 0), COALESCE(SUM(risk_label = 'Medium'), 0)
             FROM wallet_risk_scores",
        )
        .fetch_one(&self.pool)
        .await?;
        let (total, high, medium): (i64, i64, i64) = (row.get(0), row.get(1), row.get(2));
        let clusters: i64 =
            sqlx::query_scalar("SELECT COUNT(DISTINCT cluster_id) FROM wallet_clusters")
                .fetch_one(&self.pool)
                .await?;
        let volume: f64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(t.value_eth), 0.0) FROM transactions t
             JOIN wallet_risk_scores s ON s.wallet_address = t.from_address WHERE s.risk_label = 'High'",
        )
        .fetch_one(&self.pool)
        .await?;
        let runs = sqlx::query(
            "SELECT run_at, wallets, high_risk_count, cluster_count, avg_sybil_score
             FROM (SELECT * FROM analysis_runs ORDER BY id DESC LIMIT 100) ORDER BY id",
        )
        .fetch_all(&self.pool)
        .await?;
        let percent = |n: i64| {
            if total > 0 {
                n as f64 * 100.0 / total as f64
            } else {
                0.0
            }
        };
        Ok(ProtocolSummary {
            total_wallets_analyzed: total as usize,
            high_risk_percentage: percent(high),
            medium_risk_percentage: percent(medium),
            low_risk_percentage: percent(total - high - medium),
            total_clusters: clusters as usize,
            high_risk_volume_eth: volume,
            history: runs
                .into_iter()
                .map(|r| RunPoint {
                    run_at: time(r.get(0)),
                    wallets: r.get::<i64, _>(1) as usize,
                    high_risk_count: r.get::<i64, _>(2) as usize,
                    cluster_count: r.get::<i64, _>(3) as usize,
                    avg_sybil_score: r.get(4),
                })
                .collect(),
        })
    }
}
