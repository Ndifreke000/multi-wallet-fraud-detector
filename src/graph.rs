//! Links wallets that share a funder, contracts or timing, and finds the groups.

use crate::{features, features::Activity, models::*};
use chrono::{DateTime, Utc};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Pairs from a contract or funder used by more wallets than this are skipped.
const MAX_GROUP: usize = 200;
const SAME_MOMENT_SECONDS: i64 = 60;

pub fn link_weight(funding: f64, timing: f64, contracts: f64) -> f64 {
    funding * 0.4 + timing * 0.3 + contracts * 0.3
}

/// Share of the transactions in `a` that have one from `b` within a minute.
fn followed(a: &[DateTime<Utc>], b: &[DateTime<Utc>]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let near = a
        .iter()
        .filter(|t| {
            let i = b.partition_point(|x| x < t);
            let gap = |x: Option<&DateTime<Utc>>| x.map(|x| (*x - **t).num_seconds().abs());
            [gap(b.get(i)), gap(i.checked_sub(1).and_then(|j| b.get(j)))]
                .into_iter()
                .flatten()
                .any(|g| g <= SAME_MOMENT_SECONDS)
        })
        .count();
    near as f64 / a.len() as f64
}

/// The weaker of the two directions, so a very busy wallet does not match everyone.
pub fn timing_match(a: &[DateTime<Utc>], b: &[DateTime<Utc>]) -> f64 {
    followed(a, b).min(followed(b, a))
}

/// Compare every pair of wallets that shares a funder or a contract.
pub fn build_edges(wallets: &Activity) -> Vec<WalletEdge> {
    let mut pairs: BTreeSet<(&str, &str)> = BTreeSet::new();
    let by_funder = features::index_by(wallets, |w| &w.funders);
    let by_contract = features::index_by(wallets, |w| &w.contracts);
    for group in by_funder.values().chain(by_contract.values()) {
        if group.len() > MAX_GROUP {
            continue;
        }
        // The index is filled in address order, so each pair has one direction.
        for (i, a) in group.iter().enumerate() {
            for b in &group[i + 1..] {
                pairs.insert((a, b));
            }
        }
    }
    pairs
        .into_iter()
        .map(|(a, b)| {
            let (x, y) = (&wallets[a], &wallets[b]);
            let funding = features::jaccard(&x.funders, &y.funders);
            let timing = timing_match(&x.times, &y.times);
            let contracts = features::overlap(&x.contracts, &y.contracts);
            WalletEdge {
                wallet_a: a.to_string(),
                wallet_b: b.to_string(),
                interaction_weight: link_weight(funding, timing, contracts),
                shared_funding_score: funding,
                temporal_correlation: timing,
                contract_overlap: contracts,
            }
        })
        .collect()
}

/// Wallets joined by links stronger than the threshold form a group.
pub fn find_clusters(edges: &[WalletEdge], threshold: f64, min_size: usize) -> Vec<WalletCluster> {
    let mut links: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut weights: HashMap<(&str, &str), f64> = HashMap::new();
    for e in edges {
        weights.insert((&e.wallet_a, &e.wallet_b), e.interaction_weight);
        if e.interaction_weight > threshold {
            links.entry(&e.wallet_a).or_default().insert(&e.wallet_b);
            links.entry(&e.wallet_b).or_default().insert(&e.wallet_a);
        }
    }

    let mut seen: HashSet<&str> = HashSet::new();
    let mut groups: Vec<Vec<&str>> = Vec::new();
    for start in links.keys() {
        if !seen.insert(start) {
            continue;
        }
        let (mut stack, mut group) = (vec![*start], Vec::new());
        while let Some(w) = stack.pop() {
            group.push(w);
            stack.extend(links[w].iter().copied().filter(|n| seen.insert(n)));
        }
        if group.len() >= min_size.max(2) {
            group.sort_unstable();
            groups.push(group);
        }
    }
    // Biggest first, so cluster_1 is the one to look at first.
    groups.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));

    groups
        .iter()
        .enumerate()
        .flat_map(|(n, group)| {
            let density = density(group, &weights);
            group.iter().map(move |w| WalletCluster {
                cluster_id: format!("cluster_{}", n + 1),
                wallet_address: w.to_string(),
                cluster_size: group.len(),
                internal_density: density,
            })
        })
        .collect()
}

/// Average link weight over every possible pair. A missing link counts as 0.
fn density(group: &[&str], weights: &HashMap<(&str, &str), f64>) -> f64 {
    let mut total = 0.0;
    for (i, a) in group.iter().enumerate() {
        for b in &group[i + 1..] {
            total += weights.get(&(*a, *b)).copied().unwrap_or(0.0);
        }
    }
    total / (group.len() * (group.len() - 1) / 2) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(a: &str, b: &str, weight: f64) -> WalletEdge {
        WalletEdge {
            wallet_a: a.into(),
            wallet_b: b.into(),
            interaction_weight: weight,
            shared_funding_score: weight,
            temporal_correlation: weight,
            contract_overlap: weight,
        }
    }

    #[test]
    fn strong_links_join_and_weak_links_do_not() {
        let edges = [
            edge("a", "b", 0.8),
            edge("b", "c", 0.7),
            edge("c", "d", 0.3),
        ];
        let found = find_clusters(&edges, 0.5, 3);
        let wallets: Vec<_> = found.iter().map(|c| c.wallet_address.as_str()).collect();
        assert_eq!(wallets, ["a", "b", "c"]);
        // Two of three pairs are linked: (0.8 + 0.7) / 3.
        assert!((found[0].internal_density - 0.5).abs() < 1e-9);
    }

    #[test]
    fn small_groups_are_ignored() {
        assert!(find_clusters(&[edge("a", "b", 0.9)], 0.5, 3).is_empty());
    }

    #[test]
    fn timing_needs_both_wallets_to_match() {
        let t = |s: i64| DateTime::from_timestamp(s, 0).unwrap();
        let quiet = [t(0), t(10_000)];
        let busy: Vec<_> = (0..1000).map(|i| t(i * 10)).collect();
        assert!(timing_match(&quiet, &busy) < 0.05);
        assert_eq!(timing_match(&quiet, &[t(30), t(10_030)]), 1.0);
    }
}
