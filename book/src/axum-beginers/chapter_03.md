# Routing과 Handler

## 목표
- route 체이닝
- GET, POST method 동시 실행하기
- post 테스트를 위한 REST client 확장 사용하기

---

## 상황

- axum 서버를 기본 구성 형태로 작성한다.
- Todo를 호출하는 api를 route로 구성한다.
  - GET /todos 
  - POST /todos
  - GET /todos/{id}
- 프로젝트에 `requests` 폴더를 만들고 REST client가 사용할 `todos.http`파일에 api 호출을 작성한다.

---

## 힌트

### 의존성 추가

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
dotenvy = "0.15.7"
```

### 기본 구성

[이전 챕터의 결과에서 계속](chapter_02.md#결과)

---

### REST client 

REST Client 확장은 `.http` 또는 `.rest` 파일(또는 `http` / `plaintext` 언어 모드)에 HTTP 요청을 작성하고 에디터에서 바로 실행해 응답을 미리보는 VS Code 확장입니다.

#### 1. 설치 및 파일 준비

- 설치:  `rest client` 검색 및 설치
- 언어 모드: 확장자가 `.http` 또는 `.rest`이거나 첫 줄이 표준 요청 라인이면 자동 활성화되며, 아니면 우측 하단 언어 모드를 HTTP로 변경합니다.

#### 2. 기본 요청 작성

가장 단순한 형태는 URL만 적어도 GET으로 처리됩니다.

```
https://example.com/comments/1
```

메서드·헤더·바디를 포함하려면 헤더와 바디 사이에 빈 줄을 둡니다.

```
POST https://example.com/comments HTTP/1.1
content-type:application/json

{
    "name": "sample",
    "time": "Wed, 21 Oct 2015 18:27:50 GMT"
}
```

- 쿼리 파라미터 줄바꿈: 요청 라인 바로 아래에 `?`와 `&`로 시작하는 줄을 쓰면 여러 줄로 나눌 수 있습니다.
- 파일 바디 참조: 바디 첫 줄에 `< ./demo.xml`처럼 쓰면 파일 내용을 바디로 전송하며, 변수 치환이 필요하면 `<@ ./demo.xml`(인코딩 지정 시 `<@latin1 ./demo.xml`)을 사용합니다.

#### 3. 요청 실행 및 제어

- 실행:  `Send Request` CodeLens 클릭 

#### 4. 한 파일에 여러 요청 관리

연속된 `#` 3개 이상(`###`)으로 요청을 구분합니다. 실행할 블록 안에 커서를 두고 실행하면 됩니다. 요청 체이닝에 대한 내용은 관련 문서를 참고하십니오.

```
GET https://example.com/comments/1 HTTP/1.1

###

GET https://example.com/topics/1 HTTP/1.1
```

---

## 결과

```rust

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

```


### todos.http

```
@baseUrl = http://127.0.0.1:4013

### Todo 생성 (POST /todos)
POST {{baseUrl}}/todos
Content-Type: application/json

{
  "title": "axum 라우터 정리"
}

### 전체 목록 조회 (GET /todos)
GET {{baseUrl}}/todos

### 단건 조회 - 고정 ID 테스트 (GET /todos/1)
GET {{baseUrl}}/todos/2

```
