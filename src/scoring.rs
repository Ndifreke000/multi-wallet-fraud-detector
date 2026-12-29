//! Combines the three checks into one score from 0 to 100, with reasons.

use crate::{ml::Baseline, models::*, Config};
use std::collections::HashMap;

/// Unusual behaviour 40, membership of a linked group 30, plain warning signs 30.
pub fn combine(anomaly: f64, cluster_density: f64, warnings: f64) -> f64 {
    (anomaly * 40.0 + cluster_density * 30.0 + warnings * 30.0).clamp(0.0, 100.0)
}

pub fn label(score: f64, config: &Config) -> RiskLabel {
    if score >= config.risk_high_threshold {
        RiskLabel::High
    } else if score >= config.risk_medium_threshold {
        RiskLabel::Medium
    } else {
        RiskLabel::Low
    }
}

/// Fixed limits that do not depend on the other wallets. Adds up to 1.
pub fn warning_signs(f: &WalletFeatures) -> f64 {
    let checks = [
        (f.tx_timing_entropy < 1.0, 0.20),
        (f.funding_source_similarity > 0.7, 0.25),
        (f.contract_interaction_overlap > 0.7, 0.20),
        (f.burstiness_score > 2.0, 0.15),
        (f.activity_mismatch > 0.7, 0.20),
    ];
    checks.iter().filter(|(hit, _)| *hit).map(|(_, w)| w).sum()
}

pub fn score_all(
    features: &[WalletFeatures],
    clusters: &[WalletCluster],
    config: &Config,
) -> Vec<WalletRiskScore> {
    let baseline = Baseline::fit(features);
    let group: HashMap<&str, &WalletCluster> = clusters
        .iter()
        .map(|c| (c.wallet_address.as_str(), c))
        .collect();

    features
        .iter()
        .map(|f| {
            let cluster = group.get(f.wallet_address.as_str()).copied();
            let anomaly = baseline.anomaly_score(f);
            let density = cluster.map_or(0.0, |c| c.internal_density);
            let score = combine(anomaly, density, warning_signs(f));
            WalletRiskScore {
                wallet_address: f.wallet_address.clone(),
                sybil_score: score,
                anomaly_score: anomaly,
                cluster_risk_contribution: density,
                risk_label: label(score, config),
                top_signals: reasons(f, cluster, &baseline),
                cluster_id: cluster.map(|c| c.cluster_id.clone()),
            }
        })
        .collect()
}

/// The three strongest reasons, in plain English.
pub fn reasons(
    f: &WalletFeatures,
    cluster: Option<&WalletCluster>,
    baseline: &Baseline,
) -> Vec<RiskSignal> {
    let mut found = Vec::new();
    let mut add = |name: &str, value: f64, contribution: f64, explanation: String| {
        found.push(RiskSignal {
            signal_name: name.into(),
            signal_value: value,
            contribution,
            explanation,
        })
    };
    if let Some(c) = cluster {
        add(
            "cluster_membership",
            c.cluster_size as f64,
            1.0 + c.internal_density,
            format!(
                "Belongs to a group of {} linked wallets ({})",
                c.cluster_size, c.cluster_id
            ),
        );
    }
    if f.funding_source_similarity > 0.7 {
        add(
            "funding_source_similarity",
            f.funding_source_similarity,
            f.funding_source_similarity,
            format!(
                "Shares {:.0}% of its funders with another wallet",
                f.funding_source_similarity * 100.0
            ),
        );
    }
    if f.contract_interaction_overlap > 0.7 {
        add(
            "contract_interaction_overlap",
            f.contract_interaction_overlap,
            f.contract_interaction_overlap * 0.9,
            format!(
                "Uses {:.0}% of the same contracts as the wallets most like it",
                f.contract_interaction_overlap * 100.0
            ),
        );
    }
    if f.tx_timing_entropy < 1.0 {
        add(
            "tx_timing_entropy",
            f.tx_timing_entropy,
            0.95 - f.tx_timing_entropy * 0.2,
            "Sends transactions at almost identical gaps, like a script".into(),
        );
    }
    if f.activity_mismatch > 0.7 {
        add(
            "activity_mismatch",
            f.activity_mismatch,
            f.activity_mismatch * 0.8,
            match f.wallet_age_days {
                0 | 1 => "Very busy for a wallet seen for a day or less".into(),
                days => format!("Very busy for a wallet seen for only {days} days"),
            },
        );
    }
    if f.burstiness_score > 2.0 {
        add(
            "burstiness_score",
            f.burstiness_score,
            0.6,
            "Goes quiet for a long time, then acts in sudden bursts".into(),
        );
    }
    for extra in baseline.unusual(f) {
        if !found.iter().any(|s| s.signal_name == extra.signal_name) {
            found.push(extra);
        }
    }
    found.sort_by(|a, b| b.contribution.total_cmp(&a.contribution));
    found.truncate(3);
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::tests::wallet;

    #[test]
    fn labels_follow_the_thresholds() {
        let c = Config::default();
        assert_eq!(label(combine(0.9, 0.8, 1.0), &c), RiskLabel::High);
        assert_eq!(label(combine(0.5, 0.5, 0.25), &c), RiskLabel::Medium);
        assert_eq!(label(combine(0.1, 0.0, 0.0), &c), RiskLabel::Low);
    }

    #[test]
    fn a_wallet_alone_cannot_pass_seventy() {
        // Being part of a group is needed for a clear "high".
        assert!(combine(0.99, 0.0, 1.0) < 70.0);
    }

    #[test]
    fn every_flagged_wallet_has_reasons() {
        let all = [wallet("bot", true), wallet("person", false)];
        let scores = score_all(&all, &[], &Config::default());
        assert_eq!(scores[0].top_signals.len(), 3);
        assert!(scores[1].top_signals.is_empty());
        assert!(scores[0].sybil_score > scores[1].sybil_score);
    }
}
