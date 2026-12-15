use std::sync::Arc;

#[tokio::main]
async fn main() {
    let db_path = std::env::var("KSTUDY_DB").unwrap_or_else(|_| "kstudy-server.db".into());
    let addr = std::env::var("KSTUDY_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let db = rusqlite::Connection::open(&db_path).expect("データベースを開けません");
    let state = kstudy_server::new_state(db, kstudy_server::github_verifier()).expect("初期化に失敗");
    let app = kstudy_server::router(state);
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("ポートを開けません");
    println!("K-Study サーバー: http://{addr}（DB: {db_path}）");
    let _ = Arc::new(());
    axum::serve(listener, app).await.unwrap();
}
