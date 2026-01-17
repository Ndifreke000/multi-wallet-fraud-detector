use sybil_detection_engine::{
    config::Config,
    db::Database,
    features::FeatureEngine,
    graph::GraphAnalyzer,
    ml::AnomalyDetector,
    models::*,
    scoring::RiskScorer,
};
use chrono::{Duration, Utc};
use std::collections::HashMap;

#[test]
fn test_feature_computation() {
    let base = Utc::now();
    let timestamps = vec![
        base,
        base + Duration::seconds(60),
        base + Duration::seconds(120),
        base + Duration::seconds(180),
    ];

    let entropy = FeatureEngine::compute_tx_timing_entropy(&timestamps);
    assert!(entropy >= 0.0);
    assert!(entropy <= 5.0);

    let avg_interval = FeatureEngine::compute_avg_tx_interval(&timestamps);
    assert_eq!(avg_interval, 60.0);

    let burstiness = FeatureEngine::compute_burstiness(&timestamps);
    assert!(burstiness >= 0.0);
}

#[test]
fn test_funding_similarity() {
    let mut wallet_funding: HashMap<String, Vec<String>> = HashMap::new();
    
    wallet_funding.insert(
        "0xA".to_string(),
        vec!["0x1".to_string(), "0x2".to_string(), "0x3".to_string()],
    );
    
    wallet_funding.insert(
        "0xB".to_string(),
        vec!["0x1".to_string(), "0x2".to_string(), "0x4".to_string()],
    );

    let similarity = FeatureEngine::compute_funding_similarity(&wallet_funding, "0xA");
    assert!(similarity > 0.0);
    assert!(similarity <= 1.0);
}

#[test]
fn test_graph_clustering() {
    let mut analyzer = GraphAnalyzer::new();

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
        WalletEdge {
            wallet_a: "0xC".to_string(),
            wallet_b: "0xA".to_string(),
            interaction_weight: 0.75,
            shared_funding_score: 0.85,
            temporal_correlation: 0.65,
            contract_overlap: 0.75,
        },
    ];

    for edge in &edges {
        analyzer.add_edge(edge);
    }

    let clusters = analyzer.detect_clusters(2);
    assert!(!clusters.is_empty());
    
    // All three wallets should be in the same cluster
    if let Some(cluster_a) = clusters.get("0xA") {
        assert_eq!(clusters.get("0xB"), Some(cluster_a));
        assert_eq!(clusters.get("0xC"), Some(cluster_a));
    }
}

#[test]
fn test_anomaly_detection() {
    let detector = AnomalyDetector::new(0.7);

    let features = vec![
        WalletFeatures {
            wallet_address: "0xSuspicious".to_string(),
            tx_timing_entropy: 0.3,
            funding_source_similarity: 0.95,
            contract_interaction_overlap: 0.9,
            avg_tx_interval: 60.0,
            burstiness_score: 3.5,
            wallet_age_days: 5,
            activity_mismatch: 0.95,
            computed_at: Utc::now(),
        },
        WalletFeatures {
            wallet_address: "0xNormal".to_string(),
            tx_timing_entropy: 3.2,
            funding_source_similarity: 0.1,
            contract_interaction_overlap: 0.2,
            avg_tx_interval: 5000.0,
            burstiness_score: 0.8,
            wallet_age_days: 365,
            activity_mismatch: 0.15,
            computed_at: Utc::now(),
        },
    ];

    let scores = detector.detect_anomalies(&features);
    
    assert_eq!(scores.len(), 2);
    
    let suspicious_score = scores.get("0xSuspicious").unwrap();
    let normal_score = scores.get("0xNormal").unwrap();
    
    // Suspicious wallet should have higher anomaly score
    assert!(suspicious_score > normal_score);
}

#[test]
fn test_risk_scoring() {
    let scorer = RiskScorer::new(70.0, 40.0);

    let features = WalletFeatures {
        wallet_address: "0xTest".to_string(),
        tx_timing_entropy: 0.5,
        funding_source_similarity: 0.9,
        contract_interaction_overlap: 0.85,
        avg_tx_interval: 100.0,
        burstiness_score: 2.5,
        wallet_age_days: 7,
        activity_mismatch: 0.9,
        computed_at: Utc::now(),
    };

    let mut anomaly_scores = HashMap::new();
    anomaly_scores.insert("0xTest".to_string(), 0.85);

    let mut cluster_map = HashMap::new();
    cluster_map.insert("0xTest".to_string(), "cluster_1".to_string());

    let mut cluster_densities = HashMap::new();
    cluster_densities.insert("cluster_1".to_string(), 0.8);

    let detector = AnomalyDetector::new(0.7);
    let all_features = vec![features.clone()];

    let scores = scorer.compute_risk_scores(
        &all_features,
        &anomaly_scores,
        &cluster_map,
        &cluster_densities,
        &detector,
    );

    assert_eq!(scores.len(), 1);
    
    let score = &scores[0];
    assert_eq!(score.wallet_address, "0xTest");
    assert!(score.sybil_score >= 0.0);
    assert!(score.sybil_score <= 100.0);
    assert_eq!(score.risk_label, RiskLabel::High);
    assert!(!score.top_signals.is_empty());
}

#[test]
fn test_risk_label_classification() {
    let scorer = RiskScorer::new(70.0, 40.0);

    let high_risk_features = WalletFeatures {
        wallet_address: "0xHigh".to_string(),
        tx_timing_entropy: 0.3,
        funding_source_similarity: 0.95,
        contract_interaction_overlap: 0.9,
        avg_tx_interval: 50.0,
        burstiness_score: 3.0,
        wallet_age_days: 3,
        activity_mismatch: 0.95,
        computed_at: Utc::now(),
    };

    let medium_risk_features = WalletFeatures {
        wallet_address: "0xMedium".to_string(),
        tx_timing_entropy: 1.5,
        funding_source_similarity: 0.6,
        contract_interaction_overlap: 0.5,
        avg_tx_interval: 500.0,
        burstiness_score: 1.5,
        wallet_age_days: 30,
        activity_mismatch: 0.5,
        computed_at: Utc::now(),
    };

    let low_risk_features = WalletFeatures {
        wallet_address: "0xLow".to_string(),
        tx_timing_entropy: 3.5,
        funding_source_similarity: 0.1,
        contract_interaction_overlap: 0.15,
        avg_tx_interval: 10000.0,
        burstiness_score: 0.5,
        wallet_age_days: 365,
        activity_mismatch: 0.1,
        computed_at: Utc::now(),
    };

    let mut anomaly_scores = HashMap::new();
    anomaly_scores.insert("0xHigh".to_string(), 0.9);
    anomaly_scores.insert("0xMedium".to_string(), 0.5);
    anomaly_scores.insert("0xLow".to_string(), 0.1);

    let cluster_map = HashMap::new();
    let cluster_densities = HashMap::new();
    let detector = AnomalyDetector::new(0.7);

    let all_features = vec![
        high_risk_features.clone(),
        medium_risk_features.clone(),
        low_risk_features.clone(),
    ];

    let scores = scorer.compute_risk_scores(
        &all_features,
        &anomaly_scores,
        &cluster_map,
        &cluster_densities,
        &detector,
    );

    // Find each score
    let high_score = scores.iter().find(|s| s.wallet_address == "0xHigh").unwrap();
    let medium_score = scores.iter().find(|s| s.wallet_address == "0xMedium").unwrap();
    let low_score = scores.iter().find(|s| s.wallet_address == "0xLow").unwrap();

    // Verify risk labels
    assert_eq!(high_score.risk_label, RiskLabel::High);
    assert!(matches!(medium_score.risk_label, RiskLabel::Medium | RiskLabel::High));
    assert!(matches!(low_score.risk_label, RiskLabel::Low | RiskLabel::Medium));

    // Verify score ordering
    assert!(high_score.sybil_score > medium_score.sybil_score);
    assert!(medium_score.sybil_score > low_score.sybil_score);
}

#[test]
fn test_database_operations() {
    use tempfile::tempdir;
    
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("test.duckdb");
    let db = Database::new(db_path.to_str().unwrap()).unwrap();

    // Test feature insertion
    let features = WalletFeatures {
        wallet_address: "0xTest".to_string(),
        tx_timing_entropy: 2.5,
        funding_source_similarity: 0.3,
        contract_interaction_overlap: 0.4,
        avg_tx_interval: 1000.0,
        burstiness_score: 1.2,
        wallet_age_days: 100,
        activity_mismatch: 0.2,
        computed_at: Utc::now(),
    };

    db.insert_wallet_features(&features).unwrap();

    // Test edge insertion
    let edge = WalletEdge {
        wallet_a: "0xA".to_string(),
        wallet_b: "0xB".to_string(),
        interaction_weight: 0.7,
        shared_funding_score: 0.8,
        temporal_correlation: 0.6,
        contract_overlap: 0.7,
    };

    db.insert_wallet_edge(&edge).unwrap();

    // Test cluster insertion
    let cluster = WalletCluster {
        cluster_id: "cluster_test".to_string(),
        wallet_address: "0xTest".to_string(),
        cluster_size: 5,
        internal_density: 0.75,
        detected_at: Utc::now(),
    };

    db.insert_wallet_cluster(&cluster).unwrap();

    // Test risk score insertion
    let risk_score = WalletRiskScore {
        wallet_address: "0xTest".to_string(),
        sybil_score: 65.5,
        anomaly_score: 0.7,
        cluster_risk_contribution: 0.6,
        risk_label: RiskLabel::Medium,
        top_signals: vec![
            RiskSignal {
                signal_name: "test_signal".to_string(),
                signal_value: 0.8,
                contribution: 0.8,
                explanation: "Test explanation".to_string(),
            },
        ],
        cluster_id: Some("cluster_test".to_string()),
        scored_at: Utc::now(),
    };

    db.insert_wallet_risk_score(&risk_score).unwrap();

    // Test retrieval
    let analysis = db.get_wallet_analysis("0xTest").unwrap();
    assert!(analysis.is_some());
    
    let analysis = analysis.unwrap();
    assert_eq!(analysis.wallet_address, "0xTest");
    assert_eq!(analysis.risk_label, RiskLabel::Medium);
}
