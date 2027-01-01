# Extractors와 URL 해석

## 목표

- axum의 Extractor 4종을 이해한다. 
    - Path
    - Query
    - State
    - Json
  
---

## 상황

- 공유 메모리를 이용하여 todo 목록과 next_id를 관리한다. 
- URL의 패스정보로 특정 id의 상세정보를 가져온다.
- URL의 'q' 쿼리로 목록을 검색한다.
- 할 일을 등록한다.

---

## 힌트

(참고) 응답처리에 대한 상세내용은 다음장 [JSON과 Dto](chapter_05.md) 에서 다룰 예정

### 의존성 추가

```toml
axum = "0.8"
tokio = { version = "1", features = ["full"] }
dotenvy = "0.15.7"
serde = { version="1", features=["derive"]}
serde_json = "1"
```

### 기본 구성

[이전 챕터의 결과에서 계속](chapter_03.md#결과)

### 사용 할 struct

```rust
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
```
---

### Extractors

Axum에서 Extractor(추출기)는 HTTP 요청(Request)에서 필요한 데이터를 타입 안전하게 꺼내 핸들러 함수의 인자로 주입하는 메커니즘입니다. 라우터가 핸들러를 등록할 때 인자 타입들이 Extractor 트레이트를 만족하는지 컴파일 타임에 검증하므로, 누락된 상태(State)나 잘못된 시그니처를 런타임 이전에 걸러낼 수 있습니다.

Extractor는 요청 본문(Body)을 소비하는지 여부에 따라 두 트레이트로 나뉩니다.

- `FromRequestParts<S>`: 메서드, URI, 헤더, Extensions 등 본문 외 파트
- `FromRequest<S>`: 요청 본문(Body)을 포함한 전체 요청. 핸들러에서 반드시 마지막 인자여야 함.

#### 자주 쓰는 내장 Extractor

- `Path<T>`: 경로 파라미터를 역직렬화합니다(axum 0.8+ 기준 /{id} 문법과 함께 사용).
- `Query<T>`: 쿼리스트링을 구조체나 HashMap으로 파싱합니다.
- `Json<T>`: Content-Type 검증 및 본문 JSON 역직렬화를 수행합니다.
- `State<S>`: Router::with_state로 공유한 애플리케이션 상태를 타입 안전하게 주입합니다(FromRef로 하위 상태 분리 가능).

---

### 동시성 상태 공유 조합(`Arc<Mutex<T>>` vs `Arc<tokio::sync::RwLock<T>>`)의 선택 기준

* 차이 두 가지
    * 락의 종류: `Mutex`(배타적 단독 접근, 단순·저오버헤드) vs `RwLock`(다중 읽기·단독 쓰기, 읽기 기아 주의)
    * 스케줄링 방식: OS 블로킹(`std::sync::Mutex` / `RwLock`, 워커 스레드 대기) vs `async yield`(`tokio::sync::Mutex` / `RwLock`, 태스크만 대기·상태 머신 오버헤드)


#### A. `tokio::sync::RwLock` 버전 (읽기/쓰기 분리 + `.await`)

```rust
use std::{collections::HashMap, sync::Arc};
use axum::{extract::State, Json};
use tokio::sync::RwLock;

#[derive(Clone)]
struct AppState {
    inner: Arc<RwLock<AppInner>>,
}

struct AppInner {
    next_id: u64,
    todos: HashMap<u64, String>,
}

// 조회: 읽기 락
async fn list_todos(State(state): State<AppState>) -> Json<Vec<(u64, String)>> {
    let guard = state.inner.read().await;
    let mut items: Vec<_> = guard.todos.iter().map(|(k, v)| (*k, v.clone())).collect();
    items.sort_by_key(|(k, _)| *k);
    Json(items)
}

// 생성: 쓰기 락
async fn create_todo(
    State(state): State<AppState>,
    Json(title): Json<String>,
) -> Json<(u64, String)> {
    let mut guard = state.inner.write().await;
    let id = guard.next_id;
    guard.next_id += 1;
    guard.todos.insert(id, title.clone());
    Json((id, title))
}

```

#### B. `std::sync::Mutex` 버전 (동기 락 + 블록 스코프로 조기 해제)

```rust
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use axum::{extract::State, Json};

#[derive(Clone)]
struct AppState {
    inner: Arc<Mutex<AppInner>>,
}

struct AppInner {
    next_id: u64,
    todos: HashMap<u64, String>,
}

// 조회: 동기 lock() (`.await` 없음)
async fn list_todos(State(state): State<AppState>) -> Json<Vec<(u64, String)>> {
    let items = {
        let guard = state.inner.lock().expect("mutex poisoned");
        let mut items: Vec<_> = guard.todos.iter().map(|(k, v)| (*k, v.clone())).collect();
        items.sort_by_key(|(k, _)| *k);
        items
    }; // 여기서 guard drop
    Json(items)
}

// 생성: 동기 lock()
async fn create_todo(
    State(state): State<AppState>,
    Json(title): Json<String>,
) -> Json<(u64, String)> {
    let id = {
        let mut guard = state.inner.lock().expect("mutex poisoned");
        let id = guard.next_id;
        guard.next_id += 1;
        guard.todos.insert(id, title.clone());
        id
    }; // 여기서 guard drop
    Json((id, title))
}

```

---

## 결과

```rust
fn main() {

    // .. 생략

    let state = AppState {
            next_id: Arc::new(AtomicU64::new(1)),
            todos: Arc::new(RwLock::new(HashMap::new())), 
        };
    // with_state 추가 
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_handler))
        .route("/todos", get(list_todos).post(create_todo))
        .route("/todos/{id}", get(get_todo))
        .with_state(state);

    // .. 생략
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
```

### todos.http

```
@baseUrl = http://127.0.0.1:4014

### Todo 생성 (POST /todos)
POST {{baseUrl}}/todos
Content-Type: application/json

{
  "title": "axum 라우터"
}

### 생성 2
POST {{baseUrl}}/todos
Content-Type: application/json

{
  "title": "axum handler"
}

### 전체 목록 조회 (GET /todos)
GET {{baseUrl}}/todos

### 전체 목록 검색
GET {{baseUrl}}/todos?q=handler

### 단건 조회 - 고정 ID 테스트 (GET /todos/1)
GET {{baseUrl}}/todos/2
```