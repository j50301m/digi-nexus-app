use std::net::SocketAddr;

#[tokio::test]
#[ignore = "child process entry; run through the owned account-erasure integration test"]
async fn serve_replica() {
    let fixture = std::env::var("ACCOUNT_ERASURE_REPLICA_FIXTURE").expect("owned replica fixture");
    let fixture: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture).unwrap()).unwrap();
    let mut cfg = crate::account_erasure_tests::config();
    std::fs::remove_dir(&cfg.erasure_journal_dir).unwrap();
    cfg.erasure_journal_dir = fixture["journal"].as_str().unwrap().into();
    cfg.erasure_journal_durability = fixture["durability"].as_str().unwrap().parse().unwrap();
    let state = crate::state::AppState::from_config(&cfg).await.unwrap();
    let _recovery = crate::account_erasure::spawn_recovery(state.clone());
    crate::handlers::live::spawn_deliverer(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    std::fs::write(
        fixture["ready"].as_str().unwrap(),
        format!("http://{}", listener.local_addr().unwrap()),
    )
    .unwrap();
    axum::serve(
        listener,
        crate::router::router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
