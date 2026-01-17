use crate::models::*;
use anyhow::Result;
use ndarray::{Array1, Array2};
use std::collections::HashMap;

pub struct AnomalyDetector {
    threshold: f64,
}

impl AnomalyDetector {
    pub fn new(threshold: f64) -> Self {
        AnomalyDetector { threshold }
    }

    /// Compute anomaly scores using Isolation Forest-like approach
    /// Returns map of wallet_address -> anomaly_score (0-1)
    pub fn detect_anomalies(&self, features: &[WalletFeatures]) -> HashMap<String, f64> {
        if features.is_empty() {
            return HashMap::new();
        }

        // Build feature matrix
        let n_samples = features.len();
        let feature_matrix = self.build_feature_matrix(features);

        // Compute anomaly scores using statistical approach
        let scores = self.compute_statistical_anomaly_scores(&feature_matrix);

        // Map back to wallet addresses
        features
            .iter()
            .zip(scores.iter())
            .map(|(f, &score)| (f.wallet_address.clone(), score))
            .collect()
    }

    fn build_feature_matrix(&self, features: &[WalletFeatures]) -> Array2<f64> {
        let n_samples = features.len();
        let n_features = 7; // Number of features we're using

        let mut matrix = Array2::zeros((n_samples, n_features));

        for (i, f) in features.iter().enumerate() {
            matrix[[i, 0]] = f.tx_timing_entropy;
            matrix[[i, 1]] = f.funding_source_similarity;
            matrix[[i, 2]] = f.contract_interaction_overlap;
            matrix[[i, 3]] = f.avg_tx_interval.log10().max(0.0);
            matrix[[i, 4]] = f.burstiness_score;
            matrix[[i, 5]] = (f.wallet_age_days as f64).log10().max(0.0);
            matrix[[i, 6]] = f.activity_mismatch;
        }

        matrix
    }

    fn compute_statistical_anomaly_scores(&self, matrix: &Array2<f64>) -> Vec<f64> {
        let n_samples = matrix.nrows();
        let n_features = matrix.ncols();

        // Compute mean and std for each feature
        let mut means = Vec::new();
        let mut stds = Vec::new();

        for j in 0..n_features {
            let column = matrix.column(j);
            let mean = column.sum() / n_samples as f64;
            let variance = column.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / n_samples as f64;
            let std = variance.sqrt().max(1e-10);

            means.push(mean);
            stds.push(std);
        }

        // Compute anomaly score for each sample (Mahalanobis-like distance)
        let mut scores = Vec::new();

        for i in 0..n_samples {
            let mut distance = 0.0;

            for j in 0..n_features {
                let value = matrix[[i, j]];
                let z_score = (value - means[j]) / stds[j];
                distance += z_score.powi(2);
            }

            // Normalize to 0-1 range using sigmoid
            let score = 1.0 / (1.0 + (-distance / n_features as f64).exp());
            scores.push(score);
        }

        scores
    }

    /// Identify top contributing features for anomaly
    pub fn explain_anomaly(
        &self,
        features: &WalletFeatures,
        all_features: &[WalletFeatures],
    ) -> Vec<RiskSignal> {
        let feature_matrix = self.build_feature_matrix(all_features);
        let n_features = feature_matrix.ncols();

        // Compute feature means and stds
        let mut feature_stats = Vec::new();
        for j in 0..n_features {
            let column = feature_matrix.column(j);
            let mean = column.sum() / column.len() as f64;
            let variance = column.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / column.len() as f64;
            let std = variance.sqrt().max(1e-10);
            feature_stats.push((mean, std));
        }

        // Compute z-scores for this wallet
        let feature_values = vec![
            ("tx_timing_entropy", features.tx_timing_entropy),
            ("funding_source_similarity", features.funding_source_similarity),
            ("contract_interaction_overlap", features.contract_interaction_overlap),
            ("avg_tx_interval", features.avg_tx_interval.log10().max(0.0)),
            ("burstiness_score", features.burstiness_score),
            ("wallet_age_days", (features.wallet_age_days as f64).log10().max(0.0)),
            ("activity_mismatch", features.activity_mismatch),
        ];

        let mut signals: Vec<RiskSignal> = feature_values
            .iter()
            .enumerate()
            .map(|(i, (name, value))| {
                let (mean, std) = feature_stats[i];
                let z_score = (value - mean) / std;
                let contribution = z_score.abs();

                let explanation = self.generate_explanation(name, *value, z_score);

                RiskSignal {
                    signal_name: name.to_string(),
                    signal_value: *value,
                    contribution,
                    explanation,
                }
            })
            .collect();

        // Sort by contribution and take top 3
        signals.sort_by(|a, b| b.contribution.partial_cmp(&a.contribution).unwrap());
        signals.truncate(3);

        signals
    }

    fn generate_explanation(&self, feature_name: &str, value: f64, z_score: f64) -> String {
        let deviation = if z_score > 0.0 { "higher" } else { "lower" };
        
        match feature_name {
            "tx_timing_entropy" => {
                if z_score < -1.0 {
                    format!("Very low transaction timing entropy ({:.2}) indicates automated/bot-like behavior", value)
                } else {
                    format!("Transaction timing entropy is {}", deviation)
                }
            }
            "funding_source_similarity" => {
                if z_score > 1.0 {
                    format!("High funding source similarity ({:.2}) with other wallets suggests coordinated funding", value)
                } else {
                    format!("Funding source similarity is {}", deviation)
                }
            }
            "contract_interaction_overlap" => {
                if z_score > 1.0 {
                    format!("High contract overlap ({:.2}) indicates coordinated interaction patterns", value)
                } else {
                    format!("Contract interaction overlap is {}", deviation)
                }
            }
            "burstiness_score" => {
                if z_score > 1.0 {
                    format!("High burstiness score ({:.2}) shows suspicious temporal clustering of transactions", value)
                } else {
                    format!("Transaction burstiness is {}", deviation)
                }
            }
            "activity_mismatch" => {
                if z_score > 1.0 {
                    format!("High activity mismatch ({:.2}) - new wallet with unusually high activity", value)
                } else {
                    format!("Activity vs age ratio is {}", deviation)
                }
            }
            _ => format!("{} is {} than average ({:.2})", feature_name, deviation, value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_anomaly_detection() {
        let detector = AnomalyDetector::new(0.7);

        let features = vec![
            WalletFeatures {
                wallet_address: "0xA".to_string(),
                tx_timing_entropy: 0.5,
                funding_source_similarity: 0.9,
                contract_interaction_overlap: 0.8,
                avg_tx_interval: 100.0,
                burstiness_score: 2.0,
                wallet_age_days: 10,
                activity_mismatch: 0.9,
                computed_at: Utc::now(),
            },
            WalletFeatures {
                wallet_address: "0xB".to_string(),
                tx_timing_entropy: 3.5,
                funding_source_similarity: 0.1,
                contract_interaction_overlap: 0.2,
                avg_tx_interval: 10000.0,
                burstiness_score: 0.5,
                wallet_age_days: 365,
                activity_mismatch: 0.1,
                computed_at: Utc::now(),
            },
        ];

        let scores = detector.detect_anomalies(&features);
        assert_eq!(scores.len(), 2);
        assert!(scores.get("0xA").unwrap() > scores.get("0xB").unwrap());
    }
}
