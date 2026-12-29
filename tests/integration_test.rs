//! Runs the whole path on the sample file: load, analyse, then ask the API.

use axum::{body::Body, http::Request};
use serde_json::Value;
use sybil_detection_engine::{
    api::create_router, db::Database, ingest::read_csv, pipeline, Config, RiskLabel,
};
use tower::ServiceExt;

const SAMPLE: &str = include_str!("../examples/sample_transactions.csv");

/// The sample names its scripted wallets "ring", written in hex. It has 48 people,
/// 12 ring wallets and the wallet that funds the ring.
fn is_ring(address: &str) -> bool {
    address.starts_with("0x72696e67")
}

async fn analysed(dir: &tempfile::TempDir) -> Database {
    let db = Database::open(dir.path().join("t.db").to_str().unwrap())
        .await
        .unwrap();
    let transactions = read_csv(SAMPLE.as_bytes()).unwrap();
    assert_eq!(
        db.insert_transactions(&transactions).await.unwrap(),
        transactions.len() as u64
    );
    assert_eq!(
        db.insert_transactions(&transactions).await.unwrap(),
        0,
        "loading twice adds nothing"
    );
    let config = Config::default();
    assert_eq!(pipeline::run_features(&db, &config).await.unwrap(), 61);
    assert_eq!(pipeline::run_clustering(&db, &config).await.unwrap(), 1);
    pipeline::run_scoring(&db, &config).await.unwrap();
    db
}

async fn get(db: &Database, path: &str) -> (u16, Value) {
    let request = Request::get(path).body(Body::empty()).unwrap();
    let reply = create_router(db.clone()).oneshot(request).await.unwrap();
    let status = reply.status().as_u16();
    let body = axum::body::to_bytes(reply.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

#[tokio::test]
async fn the_scripted_wallets_stand_out() {
    let dir = tempfile::tempdir().unwrap();
    let db = analysed(&dir).await;
    let scores = pipeline::run_scoring(&db, &Config::default())
        .await
        .unwrap();
    for s in &scores {
        if is_ring(&s.wallet_address) {
            assert_eq!(
                s.risk_label,
                RiskLabel::High,
                "{} scored {}",
                s.wallet_address,
                s.sybil_score
            );
            assert_eq!(s.top_signals.len(), 3);
        } else {
            assert_ne!(
                s.risk_label,
                RiskLabel::High,
                "{} scored {}",
                s.wallet_address,
                s.sybil_score
            );
        }
    }
    assert_eq!(
        scores.iter().filter(|s| is_ring(&s.wallet_address)).count(),
        12
    );
}

#[tokio::test]
async fn the_api_answers_from_the_results() {
    let dir = tempfile::tempdir().unwrap();
    let db = analysed(&dir).await;

    let (status, summary) = get(&db, "/protocol/summary").await;
    assert_eq!(
        (status, &summary["total_wallets_analyzed"]),
        (200, &61.into())
    );
    assert!((summary["high_risk_percentage"].as_f64().unwrap() - 1200.0 / 61.0).abs() < 1e-9);
    assert_eq!(summary["history"].as_array().unwrap().len(), 1);

    let (status, group) = get(&db, "/cluster/cluster_1").await;
    assert_eq!((status, &group["cluster_size"]), (200, &12.into()));
    assert_eq!(group["graph_edges"].as_array().unwrap().len(), 66);

    let address = group["wallets"][0]
        .as_str()
        .unwrap()
        .replace("0x", "0X")
        .to_uppercase();
    let (status, wallet) = get(&db, &format!("/wallet/{address}")).await;
    assert_eq!((status, &wallet["risk_label"]), (200, &"High".into()));

    assert_eq!(get(&db, "/wallet/0xnobody").await.0, 404);
    assert_eq!(get(&db, "/cluster/none").await.0, 404);
    assert_eq!(get(&db, "/health").await.0, 200);
}

#[tokio::test]
async fn an_empty_database_says_what_to_do() {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::open(dir.path().join("t.db").to_str().unwrap())
        .await
        .unwrap();
    let error = pipeline::run_features(&db, &Config::default())
        .await
        .unwrap_err();
    assert!(error.to_string().contains("ingest"));
}
