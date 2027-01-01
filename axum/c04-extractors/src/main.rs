use std::{collections::HashMap, sync::{Arc, atomic::{AtomicU64, Ordering}}};

use axum::{Json, Router, extract::{Path, Query, State}, http::StatusCode, routing::get};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;


#[tokio::main]
async fn main() {

    let state = AppState {
        next_id: Arc::new(AtomicU64::new(1)),
        todos: Arc::new(RwLock::new(HashMap::new())), 
    };

    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_handler))
        .route("/todos", get(list_todos).post(create_todo))
        .route("/todos/{id}", get(get_todo))
        .with_state(state);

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

#[derive(Clone, Serialize)]
struct Todo {
    id: u64,
    title: String,
    completed: bool,
}

#[derive(Deserialize)]
struct CreateTodoRequest {
    title: String,
}

#[derive(Clone)]
struct AppState {
    next_id: Arc<AtomicU64>,
    todos: Arc<RwLock<HashMap<u64, Todo>>>,
}

async fn root() -> &'static str {
    "axum is running"
}

async fn health_handler() -> &'static str {
    "ok"
}

#[derive(Deserialize)]
struct ListQuery {
    q: Option<String>,
}

async fn list_todos(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>
) -> Result<String , (StatusCode, String)> {
    let needle = query.q.as_deref().unwrap_or("");
    let todos = state.todos.read().await;
    let mut items: Vec<&Todo> = todos.values()
        .filter(|item| needle.is_empty() || item.title.contains(needle))
        .collect();

    items.sort_by_key(|t| t.id);

    serde_json::to_string(&items)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))

}

async fn create_todo(
    State(state): State<AppState>,
    Json(payload): Json<CreateTodoRequest>,
) -> Result<(StatusCode, String), StatusCode> {
    if payload.title.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let id = state.next_id.fetch_add(1, Ordering::SeqCst);
    let todo = Todo {
        id,
        title: payload.title,
        completed: false,
    };

    state.todos.write().await.insert(id, todo.clone());

    Ok(
        (
            StatusCode::CREATED, 
            serde_json::to_string(&todo).map_err(|e| StatusCode::INTERNAL_SERVER_ERROR)?,
        )
    )
}

async fn get_todo(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<String, StatusCode> {
    let todos = state.todos.read().await;
    let todo = todos.get(&id);
    serde_json::to_string(&todo).map_err(|e| StatusCode::INTERNAL_SERVER_ERROR)
}
