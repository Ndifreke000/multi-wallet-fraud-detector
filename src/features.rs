//! Turns raw transactions into seven numbers for each wallet.

use crate::{models::*, Config};
use chrono::{DateTime, Utc};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Everything the analysis needs to know about one wallet.
#[derive(Debug, Clone, Default)]
pub struct WalletActivity {
    /// Times of the transactions it sent, oldest first.
    pub times: Vec<DateTime<Utc>>,
    pub volume_eth: f64,
    /// Wallets that sent it plain ETH.
    pub funders: HashSet<String>,
    /// Contracts it called.
    pub contracts: HashSet<String>,
}

pub type Activity = BTreeMap<String, WalletActivity>;

/// Group transactions by sender and work out who funded each one.
///
/// Three things are left out because they would link strangers: wallets with too
/// few transactions to judge, senders that fund a very large number of wallets
/// (exchanges and faucets), and contracts that more than half of the wallets use.
pub fn collect(transactions: &[Transaction], config: &Config) -> Activity {
    let mut wallets = Activity::new();
    for tx in transactions {
        let w = wallets.entry(tx.from_address.clone()).or_default();
        w.times.push(tx.block_time);
        w.volume_eth += tx.value_eth;
        if let (true, Some(to)) = (tx.is_contract_call, &tx.to_address) {
            w.contracts.insert(to.clone());
        }
    }
    wallets.retain(|_, w| w.times.len() >= config.min_transactions.max(1));

    let mut funded: HashMap<&str, HashSet<&str>> = HashMap::new();
    for tx in transactions {
        if let Some(to) = &tx.to_address {
            if !tx.is_contract_call && tx.value_eth > 0.0 && *to != tx.from_address {
                funded.entry(&tx.from_address).or_default().insert(to);
            }
        }
    }
    for (funder, targets) in funded {
        if targets.len() > config.max_funder_wallets {
            continue;
        }
        for target in targets {
            if let Some(w) = wallets.get_mut(target) {
                w.funders.insert(funder.to_string());
            }
        }
    }

    let mut users: HashMap<String, usize> = HashMap::new();
    for w in wallets.values() {
        for c in &w.contracts {
            *users.entry(c.clone()).or_default() += 1;
        }
    }
    let total = wallets.len();
    for w in wallets.values_mut() {
        w.times.sort_unstable();
        if total >= 10 {
            w.contracts.retain(|c| users[c] * 2 <= total);
        }
    }
    wallets
}

fn intervals(times: &[DateTime<Utc>]) -> Vec<i64> {
    times
        .windows(2)
        .map(|w| (w[1] - w[0]).num_seconds())
        .collect()
}

/// Shannon entropy of the gaps between transactions, in bits.
pub fn timing_entropy(times: &[DateTime<Utc>]) -> f64 {
    let gaps = intervals(times);
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for g in &gaps {
        *counts.entry(*g).or_default() += 1;
    }
    let total = gaps.len() as f64;
    let entropy: f64 = counts
        .values()
        .map(|&c| {
            let p = c as f64 / total;
            -p * p.log2()
        })
        .sum();
    entropy.max(0.0)
}

pub fn average_interval(times: &[DateTime<Utc>]) -> f64 {
    let gaps = intervals(times);
    if gaps.is_empty() {
        return 0.0;
    }
    gaps.iter().sum::<i64>() as f64 / gaps.len() as f64
}

/// Standard deviation of the gaps divided by their average.
pub fn burstiness(times: &[DateTime<Utc>]) -> f64 {
    let gaps = intervals(times);
    let mean = average_interval(times);
    if gaps.len() < 2 || mean == 0.0 {
        return 0.0;
    }
    let variance = gaps.iter().map(|&g| (g as f64 - mean).powi(2)).sum::<f64>() / gaps.len() as f64;
    variance.sqrt() / mean
}

/// 0 to 1. High when a wallet does a lot in a short life.
/// Ten transactions a day or more gives 1.
pub fn activity_mismatch(age_days: i64, tx_count: usize, volume_eth: f64) -> f64 {
    let size = if volume_eth > 1.0 {
        volume_eth.log10()
    } else {
        0.0
    };
    ((tx_count as f64 + size) / age_days.max(1) as f64 / 10.0).min(1.0)
}

/// Shared items divided by all items.
pub fn jaccard(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    let shared = a.intersection(b).count();
    let all = a.len() + b.len() - shared;
    if all == 0 {
        0.0
    } else {
        shared as f64 / all as f64
    }
}

/// Shared items divided by the size of the smaller set.
pub fn overlap(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    let smaller = a.len().min(b.len());
    if smaller == 0 {
        0.0
    } else {
        a.intersection(b).count() as f64 / smaller as f64
    }
}

/// For each item, the wallets that have it.
pub fn index_by<'a>(
    wallets: &'a Activity,
    items: impl Fn(&'a WalletActivity) -> &'a HashSet<String>,
) -> HashMap<&'a str, Vec<&'a str>> {
    let mut index: HashMap<&str, Vec<&str>> = HashMap::new();
    for (address, w) in wallets {
        for item in items(w) {
            index.entry(item).or_default().push(address);
        }
    }
    index
}

/// Other wallets that share at least one item with this one.
fn neighbours<'a>(
    own: &HashSet<String>,
    index: &HashMap<&'a str, Vec<&'a str>>,
    me: &str,
) -> HashSet<&'a str> {
    own.iter()
        .filter_map(|item| index.get(item.as_str()))
        .flatten()
        .copied()
        .filter(|w| *w != me)
        .collect()
}

pub fn compute(wallets: &Activity) -> Vec<WalletFeatures> {
    let by_funder = index_by(wallets, |w| &w.funders);
    let by_contract = index_by(wallets, |w| &w.contracts);
    let now = Utc::now();

    wallets
        .iter()
        .map(|(address, w)| {
            let funding = neighbours(&w.funders, &by_funder, address)
                .into_iter()
                .map(|o| jaccard(&w.funders, &wallets[o].funders))
                .fold(0.0, f64::max);

            let mut closest: Vec<f64> = neighbours(&w.contracts, &by_contract, address)
                .into_iter()
                .map(|o| overlap(&w.contracts, &wallets[o].contracts))
                .collect();
            closest.sort_by(|a, b| b.total_cmp(a));
            closest.truncate(5);
            let contracts = closest.iter().sum::<f64>() / 5.0;

            let age = match (w.times.first(), w.times.last()) {
                (Some(a), Some(b)) => (*b - *a).num_days(),
                _ => 0,
            };
            WalletFeatures {
                wallet_address: address.clone(),
                tx_timing_entropy: timing_entropy(&w.times),
                funding_source_similarity: funding,
                contract_interaction_overlap: contracts,
                avg_tx_interval: average_interval(&w.times),
                burstiness_score: burstiness(&w.times),
                wallet_age_days: age,
                activity_mismatch: activity_mismatch(age, w.times.len(), w.volume_eth),
                computed_at: now,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn at(seconds: &[i64]) -> Vec<DateTime<Utc>> {
        let base = DateTime::from_timestamp(1_700_000_000, 0).unwrap();
        seconds
            .iter()
            .map(|s| base + Duration::seconds(*s))
            .collect()
    }

    fn set(items: &[&str]) -> HashSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_clockwork_wallet_has_no_entropy() {
        assert_eq!(timing_entropy(&at(&[0, 60, 120, 180])), 0.0);
        assert_eq!(timing_entropy(&at(&[0, 10, 50, 200, 1000])), 2.0);
        assert_eq!(average_interval(&at(&[0, 60, 120])), 60.0);
    }

    #[test]
    fn burstiness_is_zero_for_even_gaps_and_high_for_a_long_wait() {
        assert_eq!(burstiness(&at(&[0, 60, 120, 180])), 0.0);
        assert!(burstiness(&at(&[0, 1, 2, 3, 4, 5, 10_000])) > 2.0);
    }

    #[test]
    fn similarity_measures() {
        assert_eq!(jaccard(&set(&["1", "2", "3"]), &set(&["1", "2", "4"])), 0.5);
        assert_eq!(overlap(&set(&["1"]), &set(&["1", "2", "3", "4"])), 1.0);
        assert_eq!(jaccard(&set(&[]), &set(&[])), 0.0);
    }

    #[test]
    fn a_same_day_wallet_is_judged_on_what_it_did() {
        assert!(activity_mismatch(0, 3, 0.1) < 0.5);
        assert_eq!(activity_mismatch(0, 40, 0.1), 1.0);
        assert!(activity_mismatch(300, 40, 5.0) < 0.05);
    }

    fn tx(n: usize, from: &str, to: &str, value: f64, call: bool) -> Transaction {
        Transaction {
            tx_hash: format!("0x{n}"),
            block_time: at(&[n as i64 * 60])[0],
            from_address: from.into(),
            to_address: Some(to.into()),
            value_eth: value,
            is_contract_call: call,
        }
    }

    #[test]
    fn an_exchange_does_not_link_its_customers() {
        let mut txs = Vec::new();
        for i in 0..6 {
            txs.push(tx(txs.len(), "exchange", &format!("w{i}"), 1.0, false));
            txs.push(tx(txs.len(), &format!("w{i}"), "shop", 0.0, true));
        }
        let mut config = Config {
            min_transactions: 1,
            ..Config::default()
        };
        assert_eq!(collect(&txs, &config)["w0"].funders.len(), 1);
        config.max_funder_wallets = 5;
        assert!(collect(&txs, &config)["w0"].funders.is_empty());
    }

    #[test]
    fn quiet_wallets_are_left_out() {
        let txs = vec![tx(0, "a", "shop", 0.0, true)];
        assert!(collect(&txs, &Config::default()).is_empty());
    }
}
