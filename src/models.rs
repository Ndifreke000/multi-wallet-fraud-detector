use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// One transaction as it appears on chain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transaction {
    pub tx_hash: String,
    pub block_time: DateTime<Utc>,
    pub from_address: String,
    /// Empty when the transaction creates a contract.
    pub to_address: Option<String>,
    pub value_eth: f64,
    pub is_contract_call: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletFeatures {
    pub wallet_address: String,
    /// How varied the gaps between transactions are. 0 means every gap is the same.
    pub tx_timing_entropy: f64,
    /// 0 to 1. How closely the funders match those of the most similar wallet.
    pub funding_source_similarity: f64,
    /// 0 to 1. Average contract overlap with the five most similar wallets.
    pub contract_interaction_overlap: f64,
    pub avg_tx_interval: f64,
    pub burstiness_score: f64,
    /// Days between the first and last transaction in the loaded data.
    pub wallet_age_days: i64,
    pub activity_mismatch: f64,
    pub computed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletEdge {
    pub wallet_a: String,
    pub wallet_b: String,
    pub interaction_weight: f64,
    pub shared_funding_score: f64,
    pub temporal_correlation: f64,
    pub contract_overlap: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletCluster {
    pub cluster_id: String,
    pub wallet_address: String,
    pub cluster_size: usize,
    pub internal_density: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletRiskScore {
    pub wallet_address: String,
    pub sybil_score: f64,
    pub anomaly_score: f64,
    pub cluster_risk_contribution: f64,
    pub risk_label: RiskLabel,
    pub top_signals: Vec<RiskSignal>,
    pub cluster_id: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RiskLabel {
    Low,
    Medium,
    High,
}

impl RiskLabel {
    pub fn as_str(self) -> &'static str {
        match self {
            RiskLabel::Low => "Low",
            RiskLabel::Medium => "Medium",
            RiskLabel::High => "High",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "High" => RiskLabel::High,
            "Medium" => RiskLabel::Medium,
            _ => RiskLabel::Low,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskSignal {
    pub signal_name: String,
    pub signal_value: f64,
    pub contribution: f64,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletAnalysis {
    pub wallet_address: String,
    pub sybil_score: f64,
    pub risk_label: RiskLabel,
    pub cluster_id: Option<String>,
    pub top_contributing_features: Vec<RiskSignal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterAnalysis {
    pub cluster_id: String,
    pub wallets: Vec<String>,
    pub cluster_size: usize,
    pub avg_risk_score: f64,
    pub internal_density: f64,
    pub graph_edges: Vec<WalletEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolSummary {
    pub total_wallets_analyzed: usize,
    pub high_risk_percentage: f64,
    pub medium_risk_percentage: f64,
    pub low_risk_percentage: f64,
    pub total_clusters: usize,
    /// ETH sent by high risk wallets. An upper bound on what they took part in,
    /// not a measured loss.
    pub high_risk_volume_eth: f64,
    /// One point for each time the analysis was run, oldest first.
    pub history: Vec<RunPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunPoint {
    pub run_at: DateTime<Utc>,
    pub wallets: usize,
    pub high_risk_count: usize,
    pub cluster_count: usize,
    pub avg_sybil_score: f64,
}
