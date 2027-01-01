
use axum::routing::{get};
use axum::{Router};


#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_handler))
        .route("/todos", get(list_todos).post(create_todo))
        .route("/todos/{id}", get(get_todo));

    let _ = dotenvy::dotenv();
    let port = std::env::var("AXUM_PORT").unwrap_or_else(|_| "3010".to_string());
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind address");

    println!("Listening on http://{}", listener.local_addr().unwrap());

    axum::serve(listener, app)
        .await
        .expect("서버 실행 중 에러");
}


async fn root() -> &'static str {
    "axum is running"
}

async fn health_handler() -> &'static str {
    "ok"
}
async fn list_todos() -> &'static str {
    "할 일 목록을 보여준다."
}

async fn create_todo() -> &'static str {
    "신규 할 일이 생성되었습니다"
}

async fn get_todo() -> &'static str {
    "오늘의 할 일"
}
