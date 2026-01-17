use crate::models::*;
use crate::ml::AnomalyDetector;
use anyhow::Result;
use chrono::Utc;
use std::collections::HashMap;

pub struct RiskScorer {
    high_threshold: f64,
    medium_threshold: f64,
}

impl RiskScorer {
    pub fn new(high_threshold: f64, medium_threshold: f64) -> Self {
        RiskScorer {
            high_threshold,
            medium_threshold,
        }
    }

    /// Compute comprehensive risk score combining multiple signals
    pub fn compute_risk_scores(
        &self,
        features: &[WalletFeatures],
        anomaly_scores: &HashMap<String, f64>,
        cluster_map: &HashMap<String, String>,
        cluster_densities: &HashMap<String, f64>,
        detector: &AnomalyDetector,
    ) -> Vec<WalletRiskScore> {
        features
            .iter()
            .map(|f| self.compute_wallet_risk_score(f, anomaly_scores, cluster_map, cluster_densities, features, detector))
            .collect()
    }

    fn compute_wallet_risk_score(
        &self,
        features: &WalletFeatures,
        anomaly_scores: &HashMap<String, f64>,
        cluster_map: &HashMap<String, String>,
        cluster_densities: &HashMap<String, f64>,
        all_features: &[WalletFeatures],
        detector: &AnomalyDetector,
    ) -> WalletRiskScore {
        let wallet_address = &features.wallet_address;

        // Get anomaly score
        let anomaly_score = anomaly_scores.get(wallet_address).copied().unwrap_or(0.0);

        // Get cluster information
        let cluster_id = cluster_map.get(wallet_address).cloned();
        let cluster_risk = if let Some(ref cid) = cluster_id {
            cluster_densities.get(cid).copied().unwrap_or(0.0)
        } else {
            0.0
        };

        // Compute combined sybil score (0-100)
        let sybil_score = self.compute_sybil_score(features, anomaly_score, cluster_risk);

        // Determine risk label
        let risk_label = if sybil_score >= self.high_threshold {
            RiskLabel::High
        } else if sybil_score >= self.medium_threshold {
            RiskLabel::Medium
        } else {
            RiskLabel::Low
        };

        // Get top contributing signals
        let top_signals = detector.explain_anomaly(features, all_features);

        WalletRiskScore {
            wallet_address: wallet_address.clone(),
            sybil_score,
            anomaly_score,
            cluster_risk_contribution: cluster_risk,
            risk_label,
            top_signals,
            cluster_id,
            scored_at: Utc::now(),
        }
    }

    fn compute_sybil_score(
        &self,
        features: &WalletFeatures,
        anomaly_score: f64,
        cluster_risk: f64,
    ) -> f64 {
        // Weighted combination of signals
        let mut score = 0.0;

        // Anomaly score contribution (40%)
        score += anomaly_score * 40.0;

        // Cluster membership contribution (30%)
        score += cluster_risk * 30.0;

        // Direct feature contributions (30%)
        let feature_score = self.compute_feature_risk(features);
        score += feature_score * 30.0;

        score.min(100.0).max(0.0)
    }

    fn compute_feature_risk(&self, features: &WalletFeatures) -> f64 {
        let mut risk = 0.0;

        // Low entropy = bot-like (risky)
        if features.tx_timing_entropy < 1.0 {
            risk += 0.2;
        }

        // High funding similarity (risky)
        if features.funding_source_similarity > 0.7 {
            risk += 0.25;
        }

        // High contract overlap (risky)
        if features.contract_interaction_overlap > 0.7 {
            risk += 0.2;
        }

        // High burstiness (risky)
        if features.burstiness_score > 2.0 {
            risk += 0.15;
        }

        // High activity mismatch (risky)
        if features.activity_mismatch > 0.7 {
            risk += 0.2;
        }

        risk.min(1.0)
    }

    /// Generate explainable risk signals with human-readable explanations
    pub fn generate_risk_signals(
        &self,
        features: &WalletFeatures,
        cluster_id: &Option<String>,
        cluster_size: usize,
    ) -> Vec<RiskSignal> {
        let mut signals = Vec::new();

        // Funding source similarity signal
        if features.funding_source_similarity > 0.6 {
            signals.push(RiskSignal {
                signal_name: "funding_source_similarity".to_string(),
                signal_value: features.funding_source_similarity,
                contribution: features.funding_source_similarity,
                explanation: format!(
                    "High funding source similarity ({:.1}%) with other wallets suggests coordinated funding",
                    features.funding_source_similarity * 100.0
                ),
            });
        }

        // Contract overlap signal
        if features.contract_interaction_overlap > 0.6 {
            signals.push(RiskSignal {
                signal_name: "contract_overlap".to_string(),
                signal_value: features.contract_interaction_overlap,
                contribution: features.contract_interaction_overlap,
                explanation: format!(
                    "Contract interaction overlap of {:.1}% indicates coordinated behavior",
                    features.contract_interaction_overlap * 100.0
                ),
            });
        }

        // Cluster membership signal
        if let Some(cid) = cluster_id {
            if cluster_size >= 5 {
                signals.push(RiskSignal {
                    signal_name: "cluster_membership".to_string(),
                    signal_value: cluster_size as f64,
                    contribution: (cluster_size as f64 / 100.0).min(1.0),
                    explanation: format!(
                        "Member of Sybil cluster {} with {} wallets showing coordinated patterns",
                        cid, cluster_size
                    ),
                });
            }
        }

        // Timing entropy signal
        if features.tx_timing_entropy < 1.5 {
            signals.push(RiskSignal {
                signal_name: "tx_timing_entropy".to_string(),
                signal_value: features.tx_timing_entropy,
                contribution: 1.5 - features.tx_timing_entropy,
                explanation: format!(
                    "Low transaction timing entropy ({:.2}) suggests automated/bot behavior",
                    features.tx_timing_entropy
                ),
            });
        }

        // Burstiness signal
        if features.burstiness_score > 1.5 {
            signals.push(RiskSignal {
                signal_name: "burstiness".to_string(),
                signal_value: features.burstiness_score,
                contribution: (features.burstiness_score / 5.0).min(1.0),
                explanation: format!(
                    "High transaction burstiness ({:.2}) indicates suspicious temporal clustering",
                    features.burstiness_score
                ),
            });
        }

        // Activity mismatch signal
        if features.activity_mismatch > 0.6 {
            signals.push(RiskSignal {
                signal_name: "activity_mismatch".to_string(),
                signal_value: features.activity_mismatch,
                contribution: features.activity_mismatch,
                explanation: format!(
                    "New wallet ({} days old) with unusually high activity rate",
                    features.wallet_age_days
                ),
            });
        }

        // Sort by contribution and take top 3
        signals.sort_by(|a, b| b.contribution.partial_cmp(&a.contribution).unwrap());
        signals.truncate(3);

        signals
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_risk_scoring() {
        let scorer = RiskScorer::new(70.0, 40.0);

        let features = WalletFeatures {
            wallet_address: "0xTest".to_string(),
            tx_timing_entropy: 0.5,
            funding_source_similarity: 0.9,
            contract_interaction_overlap: 0.8,
            avg_tx_interval: 100.0,
            burstiness_score: 2.5,
            wallet_age_days: 5,
            activity_mismatch: 0.9,
            computed_at: Utc::now(),
        };

        let feature_risk = scorer.compute_feature_risk(&features);
        assert!(feature_risk > 0.5);

        let signals = scorer.generate_risk_signals(&features, &Some("cluster_1".to_string()), 10);
        assert!(!signals.is_empty());
    }
}
