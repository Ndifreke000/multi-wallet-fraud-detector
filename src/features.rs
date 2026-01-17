use crate::models::*;
use anyhow::Result;
use chrono::{DateTime, Utc};
use std::collections::{HashMap, HashSet};

pub struct FeatureEngine;

impl FeatureEngine {
    /// Compute transaction timing entropy (regularity vs automation)
    /// Higher entropy = more random/human-like, Lower = bot-like patterns
    pub fn compute_tx_timing_entropy(tx_timestamps: &[DateTime<Utc>]) -> f64 {
        if tx_timestamps.len() < 2 {
            return 0.0;
        }

        let mut intervals: Vec<i64> = tx_timestamps
            .windows(2)
            .map(|w| (w[1] - w[0]).num_seconds())
            .collect();

        intervals.sort_unstable();

        // Calculate Shannon entropy of interval distribution
        let mut interval_counts: HashMap<i64, usize> = HashMap::new();
        for &interval in &intervals {
            *interval_counts.entry(interval).or_insert(0) += 1;
        }

        let total = intervals.len() as f64;
        let entropy: f64 = interval_counts
            .values()
            .map(|&count| {
                let p = count as f64 / total;
                -p * p.log2()
            })
            .sum();

        entropy
    }

    /// Compute funding source similarity (shared origin detection)
    /// Returns score 0-1 indicating how similar funding sources are
    pub fn compute_funding_similarity(
        wallet_funding_sources: &HashMap<String, Vec<String>>,
        wallet_address: &str,
    ) -> f64 {
        let sources = match wallet_funding_sources.get(wallet_address) {
            Some(s) => s,
            None => return 0.0,
        };

        if sources.is_empty() {
            return 0.0;
        }

        let source_set: HashSet<_> = sources.iter().collect();
        let mut max_similarity = 0.0;

        // Compare with all other wallets
        for (other_wallet, other_sources) in wallet_funding_sources.iter() {
            if other_wallet == wallet_address {
                continue;
            }

            let other_set: HashSet<_> = other_sources.iter().collect();
            let intersection = source_set.intersection(&other_set).count();
            let union = source_set.union(&other_set).count();

            if union > 0 {
                let jaccard = intersection as f64 / union as f64;
                max_similarity = max_similarity.max(jaccard);
            }
        }

        max_similarity
    }

    /// Compute contract interaction overlap ratio
    pub fn compute_contract_overlap(
        wallet_contracts: &HashMap<String, Vec<String>>,
        wallet_address: &str,
    ) -> f64 {
        let contracts = match wallet_contracts.get(wallet_address) {
            Some(c) => c,
            None => return 0.0,
        };

        if contracts.is_empty() {
            return 0.0;
        }

        let contract_set: HashSet<_> = contracts.iter().collect();
        let mut overlap_scores = Vec::new();

        for (other_wallet, other_contracts) in wallet_contracts.iter() {
            if other_wallet == wallet_address {
                continue;
            }

            let other_set: HashSet<_> = other_contracts.iter().collect();
            let intersection = contract_set.intersection(&other_set).count();
            let min_size = contract_set.len().min(other_set.len());

            if min_size > 0 {
                overlap_scores.push(intersection as f64 / min_size as f64);
            }
        }

        if overlap_scores.is_empty() {
            0.0
        } else {
            overlap_scores.iter().sum::<f64>() / overlap_scores.len() as f64
        }
    }

    /// Compute average transaction interval
    pub fn compute_avg_tx_interval(tx_timestamps: &[DateTime<Utc>]) -> f64 {
        if tx_timestamps.len() < 2 {
            return 0.0;
        }

        let intervals: Vec<i64> = tx_timestamps
            .windows(2)
            .map(|w| (w[1] - w[0]).num_seconds())
            .collect();

        intervals.iter().sum::<i64>() as f64 / intervals.len() as f64
    }

    /// Compute burstiness score (temporal burst patterns)
    /// Higher score = more bursty behavior (suspicious)
    pub fn compute_burstiness(tx_timestamps: &[DateTime<Utc>]) -> f64 {
        if tx_timestamps.len() < 3 {
            return 0.0;
        }

        let intervals: Vec<i64> = tx_timestamps
            .windows(2)
            .map(|w| (w[1] - w[0]).num_seconds())
            .collect();

        let mean = intervals.iter().sum::<i64>() as f64 / intervals.len() as f64;
        let variance = intervals
            .iter()
            .map(|&x| {
                let diff = x as f64 - mean;
                diff * diff
            })
            .sum::<f64>()
            / intervals.len() as f64;

        let std_dev = variance.sqrt();

        if mean == 0.0 {
            return 0.0;
        }

        // Coefficient of variation as burstiness measure
        std_dev / mean
    }

    /// Compute wallet age vs activity mismatch
    /// High mismatch = new wallet with high activity (suspicious)
    pub fn compute_activity_mismatch(
        wallet_age_days: i64,
        tx_count: i64,
        volume: f64,
    ) -> f64 {
        if wallet_age_days == 0 {
            return 1.0; // Maximum mismatch
        }

        let activity_rate = (tx_count as f64 + volume.log10().max(0.0)) / wallet_age_days as f64;
        
        // Normalize to 0-1 range (higher = more suspicious)
        (activity_rate / 10.0).min(1.0)
    }

    /// Build complete feature set for a wallet
    pub fn build_wallet_features(
        wallet_address: &str,
        tx_timestamps: &[DateTime<Utc>],
        funding_sources: &HashMap<String, Vec<String>>,
        contracts: &HashMap<String, Vec<String>>,
        wallet_age_days: i64,
        tx_count: i64,
        volume: f64,
    ) -> WalletFeatures {
        WalletFeatures {
            wallet_address: wallet_address.to_string(),
            tx_timing_entropy: Self::compute_tx_timing_entropy(tx_timestamps),
            funding_source_similarity: Self::compute_funding_similarity(funding_sources, wallet_address),
            contract_interaction_overlap: Self::compute_contract_overlap(contracts, wallet_address),
            avg_tx_interval: Self::compute_avg_tx_interval(tx_timestamps),
            burstiness_score: Self::compute_burstiness(tx_timestamps),
            wallet_age_days,
            activity_mismatch: Self::compute_activity_mismatch(wallet_age_days, tx_count, volume),
            computed_at: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn test_tx_timing_entropy() {
        let base = Utc::now();
        let timestamps = vec![
            base,
            base + Duration::seconds(60),
            base + Duration::seconds(120),
            base + Duration::seconds(180),
        ];

        let entropy = FeatureEngine::compute_tx_timing_entropy(&timestamps);
        assert!(entropy >= 0.0);
    }

    #[test]
    fn test_burstiness() {
        let base = Utc::now();
        let timestamps = vec![
            base,
            base + Duration::seconds(1),
            base + Duration::seconds(2),
            base + Duration::seconds(1000),
        ];

        let burstiness = FeatureEngine::compute_burstiness(&timestamps);
        assert!(burstiness > 0.0);
    }
}
