//! Measures how unusual a wallet is compared with all the others.
//!
//! This is a statistical test, not a trained model. For each feature it counts
//! how many standard deviations a wallet sits from the average, and only in the
//! direction that looks automated. A careful, slow, old wallet is unusual too,
//! but that is not a reason to suspect it.

use crate::models::*;

const N: usize = 7;

/// Name, and +1 if a high value is suspicious or -1 if a low one is.
const FEATURES: [(&str, f64); N] = [
    ("tx_timing_entropy", -1.0),
    ("funding_source_similarity", 1.0),
    ("contract_interaction_overlap", 1.0),
    ("avg_tx_interval", -1.0),
    ("burstiness_score", 1.0),
    ("wallet_age_days", -1.0),
    ("activity_mismatch", 1.0),
];

fn values(f: &WalletFeatures) -> [f64; N] {
    [
        f.tx_timing_entropy,
        f.funding_source_similarity,
        f.contract_interaction_overlap,
        f.avg_tx_interval.max(1.0).log10(),
        f.burstiness_score,
        (f.wallet_age_days.max(1) as f64).log10(),
        f.activity_mismatch,
    ]
}

/// The average and spread of each feature.
pub struct Baseline {
    mean: [f64; N],
    std: [f64; N],
}

impl Baseline {
    pub fn fit(all: &[WalletFeatures]) -> Self {
        let n = all.len().max(1) as f64;
        let (mut mean, mut std) = ([0.0; N], [0.0; N]);
        for f in all {
            for (m, v) in mean.iter_mut().zip(values(f)) {
                *m += v / n;
            }
        }
        for f in all {
            for ((s, m), v) in std.iter_mut().zip(mean).zip(values(f)) {
                *s += (v - m).powi(2) / n;
            }
        }
        Baseline {
            mean,
            std: std.map(f64::sqrt),
        }
    }

    /// Standard deviations towards the suspicious side, 0 if on the other side.
    fn suspicion(&self, f: &WalletFeatures) -> [f64; N] {
        let v = values(f);
        std::array::from_fn(|i| {
            if self.std[i] < 1e-9 {
                0.0
            } else {
                ((v[i] - self.mean[i]) / self.std[i] * FEATURES[i].1).max(0.0)
            }
        })
    }

    /// 0 for a wallet that is average or better on everything, rising towards 1.
    pub fn anomaly_score(&self, f: &WalletFeatures) -> f64 {
        let distance = self.suspicion(f).iter().map(|z| z * z).sum::<f64>() / N as f64;
        2.0 / (1.0 + (-distance).exp()) - 1.0
    }

    /// Features more than one standard deviation out, strongest first.
    pub fn unusual(&self, f: &WalletFeatures) -> Vec<RiskSignal> {
        let v = values(f);
        let raw = [
            f.tx_timing_entropy,
            f.funding_source_similarity,
            f.contract_interaction_overlap,
            f.avg_tx_interval,
            f.burstiness_score,
            f.wallet_age_days as f64,
            f.activity_mismatch,
        ];
        let mut found: Vec<RiskSignal> = self
            .suspicion(f)
            .iter()
            .enumerate()
            .filter(|(_, z)| **z > 1.0)
            .map(|(i, z)| RiskSignal {
                signal_name: FEATURES[i].0.into(),
                signal_value: raw[i],
                // Kept below 1 so a plain warning sign always ranks first.
                contribution: (z / 10.0).min(0.99) * 0.5,
                explanation: format!(
                    "{} is {:.1} standard deviations {} than the average wallet",
                    describe(FEATURES[i].0),
                    z,
                    if v[i] > self.mean[i] {
                        "higher"
                    } else {
                        "lower"
                    }
                ),
            })
            .collect();
        found.sort_by(|a, b| b.contribution.total_cmp(&a.contribution));
        found
    }
}

fn describe(name: &str) -> &'static str {
    match name {
        "tx_timing_entropy" => "Variety in the gaps between transactions",
        "funding_source_similarity" => "Match with another wallet's funders",
        "contract_interaction_overlap" => "Overlap in contracts used",
        "avg_tx_interval" => "Average gap between transactions",
        "burstiness_score" => "Burstiness",
        "wallet_age_days" => "Wallet age",
        _ => "Activity for its age",
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use chrono::Utc;

    pub(crate) fn wallet(name: &str, suspicious: bool) -> WalletFeatures {
        let (e, f, c, i, b, a, m) = if suspicious {
            (0.3, 0.95, 0.9, 60.0, 3.5, 5, 0.95)
        } else {
            (3.2, 0.1, 0.2, 5000.0, 0.8, 365, 0.15)
        };
        WalletFeatures {
            wallet_address: name.into(),
            tx_timing_entropy: e,
            funding_source_similarity: f,
            contract_interaction_overlap: c,
            avg_tx_interval: i,
            burstiness_score: b,
            wallet_age_days: a,
            activity_mismatch: m,
            computed_at: Utc::now(),
        }
    }

    #[test]
    fn only_the_suspicious_side_counts() {
        let all = [wallet("bot", true), wallet("person", false)];
        let b = Baseline::fit(&all);
        assert!(b.anomaly_score(&all[0]) > 0.4);
        assert_eq!(b.anomaly_score(&all[1]), 0.0);
        assert!(b.unusual(&all[1]).is_empty());
    }

    #[test]
    fn identical_wallets_are_not_unusual() {
        let all = [wallet("a", true), wallet("b", true)];
        assert_eq!(Baseline::fit(&all).anomaly_score(&all[0]), 0.0);
    }
}
