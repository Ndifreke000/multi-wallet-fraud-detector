use crate::models::*;
use anyhow::Result;
use chrono::Utc;
use duckdb::{Connection, params};
use std::sync::{Arc, Mutex};

pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Database {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        // Wallet activity table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS wallet_activity (
                wallet_address VARCHAR PRIMARY KEY,
                block_time TIMESTAMP,
                tx_hash VARCHAR,
                tx_count BIGINT,
                active_days BIGINT,
                contracts_interacted BIGINT,
                volume DOUBLE
            )",
            [],
        )?;

        // Wallet features table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS wallet_features (
                wallet_address VARCHAR PRIMARY KEY,
                tx_timing_entropy DOUBLE,
                funding_source_similarity DOUBLE,
                contract_interaction_overlap DOUBLE,
                avg_tx_interval DOUBLE,
                burstiness_score DOUBLE,
                wallet_age_days BIGINT,
                activity_mismatch DOUBLE,
                computed_at TIMESTAMP
            )",
            [],
        )?;

        // Wallet edges table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS wallet_edges (
                wallet_a VARCHAR,
                wallet_b VARCHAR,
                interaction_weight DOUBLE,
                shared_funding_score DOUBLE,
                temporal_correlation DOUBLE,
                contract_overlap DOUBLE,
                PRIMARY KEY (wallet_a, wallet_b)
            )",
            [],
        )?;

        // Wallet clusters table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS wallet_clusters (
                cluster_id VARCHAR,
                wallet_address VARCHAR,
                cluster_size INTEGER,
                internal_density DOUBLE,
                detected_at TIMESTAMP,
                PRIMARY KEY (cluster_id, wallet_address)
            )",
            [],
        )?;

        // Wallet risk scores table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS wallet_risk_scores (
                wallet_address VARCHAR PRIMARY KEY,
                sybil_score DOUBLE,
                anomaly_score DOUBLE,
                cluster_risk_contribution DOUBLE,
                risk_label VARCHAR,
                cluster_id VARCHAR,
                scored_at TIMESTAMP
            )",
            [],
        )?;

        // Risk signals table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS risk_signals (
                wallet_address VARCHAR,
                signal_name VARCHAR,
                signal_value DOUBLE,
                contribution DOUBLE,
                explanation VARCHAR,
                PRIMARY KEY (wallet_address, signal_name)
            )",
            [],
        )?;

        // Create indexes
        conn.execute("CREATE INDEX IF NOT EXISTS idx_wallet_cluster ON wallet_clusters(cluster_id)", [])?;
        conn.execute("CREATE INDEX IF NOT EXISTS idx_risk_label ON wallet_risk_scores(risk_label)", [])?;
        conn.execute("CREATE INDEX IF NOT EXISTS idx_edges_a ON wallet_edges(wallet_a)", [])?;
        conn.execute("CREATE INDEX IF NOT EXISTS idx_edges_b ON wallet_edges(wallet_b)", [])?;

        Ok(())
    }

    pub fn insert_wallet_features(&self, features: &WalletFeatures) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO wallet_features VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                &features.wallet_address,
                features.tx_timing_entropy,
                features.funding_source_similarity,
                features.contract_interaction_overlap,
                features.avg_tx_interval,
                features.burstiness_score,
                features.wallet_age_days,
                features.activity_mismatch,
                features.computed_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn insert_wallet_edge(&self, edge: &WalletEdge) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO wallet_edges VALUES (?, ?, ?, ?, ?, ?)",
            params![
                &edge.wallet_a,
                &edge.wallet_b,
                edge.interaction_weight,
                edge.shared_funding_score,
                edge.temporal_correlation,
                edge.contract_overlap,
            ],
        )?;
        Ok(())
    }

    pub fn insert_wallet_cluster(&self, cluster: &WalletCluster) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO wallet_clusters VALUES (?, ?, ?, ?, ?)",
            params![
                &cluster.cluster_id,
                &cluster.wallet_address,
                cluster.cluster_size as i64,
                cluster.internal_density,
                cluster.detected_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn insert_wallet_risk_score(&self, score: &WalletRiskScore) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        
        conn.execute(
            "INSERT OR REPLACE INTO wallet_risk_scores VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                &score.wallet_address,
                score.sybil_score,
                score.anomaly_score,
                score.cluster_risk_contribution,
                format!("{:?}", score.risk_label),
                score.cluster_id.as_ref().unwrap_or(&String::new()),
                score.scored_at.to_rfc3339(),
            ],
        )?;

        // Insert risk signals
        for signal in &score.top_signals {
            conn.execute(
                "INSERT OR REPLACE INTO risk_signals VALUES (?, ?, ?, ?, ?)",
                params![
                    &score.wallet_address,
                    &signal.signal_name,
                    signal.signal_value,
                    signal.contribution,
                    &signal.explanation,
                ],
            )?;
        }

        Ok(())
    }

    pub fn get_wallet_analysis(&self, address: &str) -> Result<Option<WalletAnalysis>> {
        let conn = self.conn.lock().unwrap();
        
        let mut stmt = conn.prepare(
            "SELECT sybil_score, risk_label, cluster_id FROM wallet_risk_scores WHERE wallet_address = ?"
        )?;
        
        let mut rows = stmt.query(params![address])?;
        
        if let Some(row) = rows.next()? {
            let sybil_score: f64 = row.get(0)?;
            let risk_label_str: String = row.get(1)?;
            let cluster_id: String = row.get(2)?;
            
            let risk_label = match risk_label_str.as_str() {
                "High" => RiskLabel::High,
                "Medium" => RiskLabel::Medium,
                _ => RiskLabel::Low,
            };

            // Get top signals
            let mut signal_stmt = conn.prepare(
                "SELECT signal_name, signal_value, contribution, explanation 
                 FROM risk_signals WHERE wallet_address = ? ORDER BY contribution DESC LIMIT 3"
            )?;
            
            let signals = signal_stmt.query_map(params![address], |row| {
                Ok(RiskSignal {
                    signal_name: row.get(0)?,
                    signal_value: row.get(1)?,
                    contribution: row.get(2)?,
                    explanation: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

            Ok(Some(WalletAnalysis {
                wallet_address: address.to_string(),
                sybil_score,
                risk_label,
                cluster_id: if cluster_id.is_empty() { None } else { Some(cluster_id) },
                top_contributing_features: signals,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn get_cluster_analysis(&self, cluster_id: &str) -> Result<Option<ClusterAnalysis>> {
        let conn = self.conn.lock().unwrap();
        
        // Get wallets in cluster
        let mut stmt = conn.prepare(
            "SELECT wallet_address, internal_density FROM wallet_clusters WHERE cluster_id = ?"
        )?;
        
        let wallets: Vec<(String, f64)> = stmt.query_map(params![cluster_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;

        if wallets.is_empty() {
            return Ok(None);
        }

        let internal_density = wallets[0].1;
        let wallet_addresses: Vec<String> = wallets.iter().map(|(addr, _)| addr.clone()).collect();

        // Get average risk score
        let mut avg_stmt = conn.prepare(
            "SELECT AVG(sybil_score) FROM wallet_risk_scores WHERE cluster_id = ?"
        )?;
        let avg_risk_score: f64 = avg_stmt.query_row(params![cluster_id], |row| row.get(0))?;

        // Get graph edges within cluster
        let placeholders = wallet_addresses.iter().map(|_| "?").collect::<Vec<_>>().join(",");
        let query = format!(
            "SELECT wallet_a, wallet_b, interaction_weight, shared_funding_score, temporal_correlation, contract_overlap 
             FROM wallet_edges WHERE wallet_a IN ({}) AND wallet_b IN ({})",
            placeholders, placeholders
        );
        
        let mut edge_stmt = conn.prepare(&query)?;
        let params: Vec<&dyn duckdb::ToSql> = wallet_addresses.iter()
            .chain(wallet_addresses.iter())
            .map(|s| s as &dyn duckdb::ToSql)
            .collect();
        
        let edges = edge_stmt.query_map(params.as_slice(), |row| {
            Ok(WalletEdge {
                wallet_a: row.get(0)?,
                wallet_b: row.get(1)?,
                interaction_weight: row.get(2)?,
                shared_funding_score: row.get(3)?,
                temporal_correlation: row.get(4)?,
                contract_overlap: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(Some(ClusterAnalysis {
            cluster_id: cluster_id.to_string(),
            wallets: wallet_addresses,
            cluster_size: wallets.len(),
            avg_risk_score,
            internal_density,
            graph_edges: edges,
        }))
    }

    pub fn get_protocol_summary(&self) -> Result<ProtocolSummary> {
        let conn = self.conn.lock().unwrap();
        
        let total_wallets: i64 = conn.query_row(
            "SELECT COUNT(*) FROM wallet_risk_scores",
            [],
            |row| row.get(0)
        )?;

        let high_risk: i64 = conn.query_row(
            "SELECT COUNT(*) FROM wallet_risk_scores WHERE risk_label = 'High'",
            [],
            |row| row.get(0)
        )?;

        let medium_risk: i64 = conn.query_row(
            "SELECT COUNT(*) FROM wallet_risk_scores WHERE risk_label = 'Medium'",
            [],
            |row| row.get(0)
        )?;

        let total_clusters: i64 = conn.query_row(
            "SELECT COUNT(DISTINCT cluster_id) FROM wallet_clusters",
            [],
            |row| row.get(0)
        )?;

        let total_f = total_wallets as f64;
        let high_risk_pct = if total_f > 0.0 { (high_risk as f64 / total_f) * 100.0 } else { 0.0 };
        let medium_risk_pct = if total_f > 0.0 { (medium_risk as f64 / total_f) * 100.0 } else { 0.0 };
        let low_risk_pct = 100.0 - high_risk_pct - medium_risk_pct;

        // Estimate incentive leakage (high risk wallets * avg volume)
        let leakage: f64 = conn.query_row(
            "SELECT COALESCE(SUM(wa.volume), 0) FROM wallet_activity wa 
             JOIN wallet_risk_scores wrs ON wa.wallet_address = wrs.wallet_address 
             WHERE wrs.risk_label = 'High'",
            [],
            |row| row.get(0)
        ).unwrap_or(0.0);

        Ok(ProtocolSummary {
            total_wallets_analyzed: total_wallets as usize,
            high_risk_percentage: high_risk_pct,
            medium_risk_percentage: medium_risk_pct,
            low_risk_percentage: low_risk_pct,
            total_clusters: total_clusters as usize,
            estimated_incentive_leakage: leakage,
            abuse_trend: vec![], // TODO: Implement time-series trend
            last_updated: Utc::now(),
        })
    }
}
