# JSON과 Dto

## 목표

- Content-Type: application/json 
- 응답객체를 struct로 내보내기(serialize)
- 응담객체가 비즈니스 엔벨로프(Envelope) 되어야하는 이유를 이해한다.

---

## 상황

- 브라우저가 이해해야할 Content-Type를 application/json으로 변경한다.
- 응답전용 struct를 생성한다.

---

## 힌트

### 의존성과 기본 구성

[이전 챕터의 결과에서 계속](chapter_04.md)

---

## IntoResponse

Axum의 `Router::route`에 등록하는 핸들러의 응답 타입은 `IntoResponse` 트레이트를 구현한 타입입니다. 기본 조합은 Axum이 이미 `IntoResponse`를 구현해 두어서, 단순 응답만으로는 커스텀이 거의 필요 없습니다.

### 기본 원칙: `IntoResponse`

* Axum은 핸들러 반환값이 `axum::response::IntoResponse`를 만족하면 HTTP 응답(`Response<Body>`)으로 변환합니다.
* 상태 코드, 헤더, 본문(Body)을 조합해 반환할 수 있으며, `Result<T, E>` 형태일 때는 성공 타입 `T`와 에러 타입 `E`가 모두 `IntoResponse`를 구현해야 합니다.

###  자주 쓰는 응답 패턴

#### 단일 값/빈 본문: 

`()`, `&'static str`, `String`, `StatusCode`

```rust
use axum::http::StatusCode;

// 200 OK, 빈 본문
async fn empty_response() {}

// 200 OK, text/plain; charset=utf-8
async fn static_str() -> &'static str {
    "Hello, Axum!"
}

// 200 OK, text/plain; charset=utf-8 (동적 문자열)
async fn dynamic_string() -> String {
    format!("현재 시각 또는 동적 메시지")
}

// 상태 코드만 반환 (예: 삭제 성공 후 204 No Content)
async fn delete_todo() -> StatusCode {
    StatusCode::NO_CONTENT
}
```


#### 상태 코드 커스터마이징: 

`(StatusCode, Json<T>)`, `(StatusCode, &'static str)`

```rust
use axum::{http::StatusCode, Json};
use serde::Serialize;

#[derive(Serialize)]
struct Todo {
    id: u64,
    title: String,
    done: bool,
}

// 201 Created + JSON 본문
async fn create_todo() -> (StatusCode, Json<Todo>) {
    let todo = Todo {
        id: 1,
        title: "Axum 공부하기".to_string(),
        done: false,
    };
    (StatusCode::CREATED, Json(todo))
}

// 400 Bad Request + 단순 문자열 메시지
async fn bad_request() -> (StatusCode, &'static str) {
    (StatusCode::BAD_REQUEST, "title은 비워둘 수 없습니다.")
}
```

#### 헤더 포함: 

`HeaderMap`이나 `AppendHeaders`를 함께 튜플로 조합

```rust
use axum::{
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{AppendHeaders, IntoResponse},
    Json,
};

// 방법 A: HeaderMap 사용
async fn with_header_map() -> (HeaderMap, Json<Todo>) {
    let mut headers = HeaderMap::new();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert("x-custom-header", HeaderValue::from_static("axum-demo"));

    let todo = Todo {
        id: 2,
        title: "헤더 테스트".to_string(),
        done: true,
    };
    (headers, Json(todo))
}

// 방법 B: AppendHeaders 사용 (간결한 문법)
async fn with_append_headers() -> impl IntoResponse {
    (
        StatusCode::OK,
        AppendHeaders([
            (header::SET_COOKIE, "session=abc123; HttpOnly"),
            (header::CACHE_CONTROL, "max-age=60"),
        ]),
        "쿠키와 캐시 헤더가 추가되었습니다.",
    )
}
```

#### 도메인 에러 분리: 

`Result<Json<Todo>, AppError>`처럼 커스텀 에러 타입에 `IntoResponse`를 구현해 상태 코드와 에러 JSON을 일관되게 반환

```rust
use axum::{
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

enum AppError {
    NotFound(String),
    InvalidInput(String),
    Internal,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::InvalidInput(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "서버 내부 오류가 발생했습니다.".to_string(),
            ),
        };

        (status, Json(ErrorBody { error: message })).into_response()
    }
}

async fn get_todo(Path(id): Path<u64>) -> Result<Json<Todo>, AppError> {
    if id == 0 {
        return Err(AppError::InvalidInput("id는 1 이상이어야 합니다.".to_string()));
    }
    if id != 1 {
        return Err(AppError::NotFound(format!("id {}를 찾을 수 없습니다.", id)));
    }

    Ok(Json(Todo {
        id,
        title: "Axum 공부하기".to_string(),
        done: false,
    }))
}
```
---

## 커스텀 IntoResponse가 필요한 경우

  "타입 자체의 의미를 HTTP 응답 규칙으로 한 번에 고정하고 싶을 때"입니다. 

### 타입 자체의 의미를 HTTP 응답 규칙으로 한 번에 고정하고 싶을 때의 의미 

이 타입을 리턴하면 무조건 이런 상태 코드·헤더·본문 포맷으로 나가야 한다”와 같은 규칙을 핸들러 밖에 두고 해당 규칙을 재조립하기 않게 만들때를 말한다.

#### 1. 튜플 조립 방식(규칙이 핸들러마다 흩어짐)

```rust
async fn get_user() -> Result<(StatusCode, Json<User>), (StatusCode, &'static str)> {
    // 어떤 핸들러는 404에 문자열을 주고, 어떤 핸들러는 404에 JSON을 줄 수 있음
}

```

* 상태 코드, 헤더, JSON 구조를 호출하는 쪽(핸들러)이 매번 직접 조합하고 있다.
* 실수로 헤더를 빼먹거나 에러 포맷이 엔드포인트마다 달라져도 컴파일러가 막아주지 못한다.

#### 2. 타입에 규칙을 고정하는 방식(`IntoResponse` 구현)

```rust
async fn get_user() -> Result<Json<User>, AppError> {
    // 핸들러는 "무엇이 실패했는지(AppError)"만 반환
}

```

* `AppError`라는 타입 자체가 “`NotFound`면 `404` + `ErrorBody` JSON, `Internal`이면 로그만 남기고 `500` + 일반 메시지”라는 응답 규칙을 품고 있다.
* 페이지의 [도메인 에러 분리](chapter_05.md#도메인-에러-분리)나 [커스텀 IntoResponse가 필요한 5가지 경우](chapter_05.md#사용-사례)에서 말하는 1번(에러 매핑)·3번(엔벨로프)·4번(CSV/스트림 헤더 세트)이 전부 이 원리이다.


#### 사용 사례

1. 도메인 에러의 일관된 직렬화 & 상태 코드 매핑
    * `sqlx::Error`, 검증 실패, 권한 오류 등을 핸들러마다 `(StatusCode, Json(...))`로 중복 변환하지 않고 `AppError` 하나로 묶을 때 씁니다.
    * 내부 에러(DB 커넥션 실패 등)는 로그만 남기고 외부엔 `500` + 일반 메시지만 노출하는 보안/마스킹 규칙을 강제하기 좋습니다.

2. 외부 크레이트 에러 타입의 고아 규칙(Orphan Rule) 우회
    * `anyhow::Error`나 서드파티 에러는 내 크레이트에서 직접 `IntoResponse`를 구현할 수 없으므로, `struct ApiError(anyhow::Error)` 같은 뉴타입(newtype)으로 감싸서 구현합니다.

3. 비즈니스 엔벨로프(Envelope) / 메타데이터 강제
    * 모든 API 응답에 `success`, `data`, `trace_id` 같은 공통 포맷이나 버전 헤더를 자동으로 붙이고 싶을 때 타입 레벨로 강제할 수 있습니다.

4. 스트리밍·바이너리·특수 콘텐츠 타입 캡슐화
    * CSV 다운로드, NDJSON 스트림, SSE, 서명된 URL 리다이렉트처럼 `Content-Type`, `Content-Disposition`, `Cache-Control`이 항상 세트로 따라다녀야 하는 응답을 전용 타입으로 만듭니다.

5. 테스트/로깅 훅이나 민감 정보 필터링
    * 응답 변환 직전에 메트릭 카운터를 올리거나, 특정 조건에서 헤더를 제거하는 등 튜플 조합으로는 표현하기 어려운 후처리를 넣을 때 유용합니다.


#### 사용 사례 예시: CSV 다운로드 타입 (`CsvDownload`)

`Content-Type: text/csv; charset=utf-8`과 `Content-Disposition: attachment; filename="..."` 세트를 빠뜨리지 않도록 전용 타입으로 묶습니다.

```rust
use axum::{
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};

struct CsvDownload {
    filename: String,
    body: String,
}

impl IntoResponse for CsvDownload {
    fn into_response(self) -> Response {
        let disposition = format!("attachment; filename=\"{}\"", self.filename);
        let disposition = HeaderValue::from_str(&disposition)
            .unwrap_or_else(|_| HeaderValue::from_static("attachment; filename=\"export.csv\""));

        (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, HeaderValue::from_static("text/csv; charset=utf-8")),
                (header::CONTENT_DISPOSITION, disposition),
            ],
            self.body,
        )
            .into_response()
    }
}

async fn export_todos_csv() -> CsvDownload {
    CsvDownload {
        filename: "todos.csv".to_string(),
        body: "id,title,done\n1,Axum 공부하기,false\n".to_string(),
    }
}

```

#### 사용 사례 예시: 공통 API 응답 Envelope (`ApiResponse<T>`)

성공 응답을 항상 `{"ok": true, "data": ...}` 형태로 감싸고, 상태 코드도 함께 지정할 수 있게 고정합니다.

```rust
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

#[derive(Serialize)]
struct ApiResponse<T: Serialize> {
    ok: bool,
    data: T,
}

struct Envelope<T: Serialize> {
    status: StatusCode,
    data: T,
}

impl<T: Serialize> IntoResponse for Envelope<T> {
    fn into_response(self) -> Response {
        let body = ApiResponse {
            ok: true,
            data: self.data,
        };
        (self.status, Json(body)).into_response()
    }
}

#[derive(Serialize)]
struct Todo {
    id: u64,
    title: String,
}

async fn create_todo() -> Envelope<Todo> {
    Envelope {
        status: StatusCode::CREATED,
        data: Todo {
            id: 1,
            title: "Envelope 테스트".to_string(),
        },
    }
}

```

---

## 결과

```rust

async fn list_todos(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>
) -> Json<Vec<Todo>> {
    let needle = query.q.as_deref().unwrap_or("");
    let todos = state.todos.read().await;
    let mut items: Vec<Todo> = todos.values()
        .filter(|item| needle.is_empty() || item.title.contains(needle))
        .cloned().collect();

    items.sort_by_key(|t| t.id);

   Json(items) 
}

async fn create_todo(
    State(state): State<AppState>,
    Json(payload): Json<CreateTodoRequest>,
) -> Result<(StatusCode, Json<Todo>), StatusCode> {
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

    Ok( ( StatusCode::CREATED, Json(todo) )
    )
}

async fn get_todo(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Todo>, StatusCode> {
    let todos = state.todos.read().await;

    todos.get(&id).cloned().map(Json).ok_or(StatusCode::NOT_FOUND)
}
```

```
@baseUrl = http://127.0.0.1:4015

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

