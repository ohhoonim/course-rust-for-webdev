use axum::{Router, routing::get};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();
    let port = std::env::var("AXUM_PORT").unwrap_or_else(|_| "3002".to_string());
    let addr = format!("0.0.0.0:{port}");

    // router
    let app_router = Router::new()
        .route("/", get(root)) 
        .route("/health", get(health_handler));
    // listener
    let listener = TcpListener::bind(addr)
        .await.expect("포트 바인딩 실패");

    println!("Listening on http://{}", listener.local_addr().unwrap());
    // serving
    axum::serve(listener, app_router)
        .await.expect("서버 실행 중 에러");

}

// handler
async fn root() -> &'static str {
    "backend"
}
async fn health_handler() -> &'static str {
    "ok"
}