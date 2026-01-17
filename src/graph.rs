use crate::models::*;
use anyhow::Result;
use chrono::Utc;
use petgraph::graph::{Graph, NodeIndex};
use petgraph::Undirected;
use std::collections::HashMap;

pub struct GraphAnalyzer {
    graph: Graph<String, f64, Undirected>,
    wallet_to_node: HashMap<String, NodeIndex>,
}

impl GraphAnalyzer {
    pub fn new() -> Self {
        GraphAnalyzer {
            graph: Graph::new_undirected(),
            wallet_to_node: HashMap::new(),
        }
    }

    /// Add wallet node to graph
    pub fn add_wallet(&mut self, wallet_address: String) -> NodeIndex {
        if let Some(&node) = self.wallet_to_node.get(&wallet_address) {
            return node;
        }

        let node = self.graph.add_node(wallet_address.clone());
        self.wallet_to_node.insert(wallet_address, node);
        node
    }

    /// Add edge between wallets with combined weight
    pub fn add_edge(&mut self, edge: &WalletEdge) {
        let node_a = self.add_wallet(edge.wallet_a.clone());
        let node_b = self.add_wallet(edge.wallet_b.clone());

        // Combined weight from multiple signals
        let weight = edge.shared_funding_score * 0.4
            + edge.temporal_correlation * 0.3
            + edge.contract_overlap * 0.3;

        self.graph.add_edge(node_a, node_b, weight);
    }

    /// Detect clusters using Louvain-like community detection
    /// Returns map of wallet_address -> cluster_id
    pub fn detect_clusters(&self, min_cluster_size: usize) -> HashMap<String, String> {
        let mut clusters: HashMap<String, String> = HashMap::new();
        let mut visited: HashMap<NodeIndex, bool> = HashMap::new();
        let mut cluster_counter = 0;

        // Simple connected components clustering
        for node in self.graph.node_indices() {
            if visited.get(&node).copied().unwrap_or(false) {
                continue;
            }

            let mut component = Vec::new();
            let mut stack = vec![node];

            while let Some(current) = stack.pop() {
                if visited.get(&current).copied().unwrap_or(false) {
                    continue;
                }

                visited.insert(current, true);
                component.push(current);

                // Add neighbors with strong connections (weight > 0.5)
                for neighbor in self.graph.neighbors(current) {
                    if !visited.get(&neighbor).copied().unwrap_or(false) {
                        if let Some(edge) = self.graph.find_edge(current, neighbor) {
                            if let Some(&weight) = self.graph.edge_weight(edge) {
                                if weight > 0.5 {
                                    stack.push(neighbor);
                                }
                            }
                        }
                    }
                }
            }

            // Only create cluster if size meets minimum
            if component.len() >= min_cluster_size {
                let cluster_id = format!("cluster_{}", cluster_counter);
                cluster_counter += 1;

                for &node_idx in &component {
                    if let Some(wallet) = self.graph.node_weight(node_idx) {
                        clusters.insert(wallet.clone(), cluster_id.clone());
                    }
                }
            }
        }

        clusters
    }

    /// Calculate internal density of a cluster
    pub fn calculate_cluster_density(&self, cluster_wallets: &[String]) -> f64 {
        if cluster_wallets.len() < 2 {
            return 0.0;
        }

        let nodes: Vec<NodeIndex> = cluster_wallets
            .iter()
            .filter_map(|w| self.wallet_to_node.get(w).copied())
            .collect();

        let mut edge_count = 0;
        let mut total_weight = 0.0;

        for i in 0..nodes.len() {
            for j in (i + 1)..nodes.len() {
                if let Some(edge) = self.graph.find_edge(nodes[i], nodes[j]) {
                    edge_count += 1;
                    if let Some(&weight) = self.graph.edge_weight(edge) {
                        total_weight += weight;
                    }
                }
            }
        }

        let max_edges = (nodes.len() * (nodes.len() - 1)) / 2;
        if max_edges == 0 {
            return 0.0;
        }

        // Density = (actual edges / max possible edges) * avg weight
        let density = edge_count as f64 / max_edges as f64;
        let avg_weight = if edge_count > 0 {
            total_weight / edge_count as f64
        } else {
            0.0
        };

        density * avg_weight
    }

    /// Build wallet clusters from detected communities
    pub fn build_wallet_clusters(
        &self,
        cluster_map: HashMap<String, String>,
    ) -> Vec<WalletCluster> {
        let mut cluster_wallets: HashMap<String, Vec<String>> = HashMap::new();

        for (wallet, cluster_id) in cluster_map.iter() {
            cluster_wallets
                .entry(cluster_id.clone())
                .or_insert_with(Vec::new)
                .push(wallet.clone());
        }

        let mut clusters = Vec::new();
        let now = Utc::now();

        for (cluster_id, wallets) in cluster_wallets.iter() {
            let density = self.calculate_cluster_density(wallets);
            let size = wallets.len();

            for wallet in wallets {
                clusters.push(WalletCluster {
                    cluster_id: cluster_id.clone(),
                    wallet_address: wallet.clone(),
                    cluster_size: size,
                    internal_density: density,
                    detected_at: now,
                });
            }
        }

        clusters
    }

    /// Get edges for a specific cluster
    pub fn get_cluster_edges(&self, cluster_wallets: &[String]) -> Vec<WalletEdge> {
        let mut edges = Vec::new();

        for i in 0..cluster_wallets.len() {
            for j in (i + 1)..cluster_wallets.len() {
                let wallet_a = &cluster_wallets[i];
                let wallet_b = &cluster_wallets[j];

                if let (Some(&node_a), Some(&node_b)) = (
                    self.wallet_to_node.get(wallet_a),
                    self.wallet_to_node.get(wallet_b),
                ) {
                    if let Some(edge) = self.graph.find_edge(node_a, node_b) {
                        if let Some(&weight) = self.graph.edge_weight(edge) {
                            // Reconstruct edge (in real impl, store full edge data)
                            edges.push(WalletEdge {
                                wallet_a: wallet_a.clone(),
                                wallet_b: wallet_b.clone(),
                                interaction_weight: weight,
                                shared_funding_score: weight * 0.4,
                                temporal_correlation: weight * 0.3,
                                contract_overlap: weight * 0.3,
                            });
                        }
                    }
                }
            }
        }

        edges
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_clustering() {
        let mut analyzer = GraphAnalyzer::new();

        // Create test edges
        let edges = vec![
            WalletEdge {
                wallet_a: "0xA".to_string(),
                wallet_b: "0xB".to_string(),
                interaction_weight: 0.8,
                shared_funding_score: 0.9,
                temporal_correlation: 0.7,
                contract_overlap: 0.8,
            },
            WalletEdge {
                wallet_a: "0xB".to_string(),
                wallet_b: "0xC".to_string(),
                interaction_weight: 0.7,
                shared_funding_score: 0.8,
                temporal_correlation: 0.6,
                contract_overlap: 0.7,
            },
        ];

        for edge in &edges {
            analyzer.add_edge(edge);
        }

        let clusters = analyzer.detect_clusters(2);
        assert!(!clusters.is_empty());
    }
}
