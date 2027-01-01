# Quick start

## 목표
- 프로젝트 생성 및 의존성 추가: axum, tokio(feat. full)
- 첫번째 서버 만들기: router와 handler, listener, axum::serve
- 실행하기
---

## 상황

- Axum 프레임워크를 사용하여 최초 백엔드 API 서버를 구동한다.
- 시스템 환경정보에서 AXUM_PORT 값을 읽어서 port로 사용한다.

---

## 힌트

### 의존성 추가

```sh
$ cargo add axum
$ cargo add tokio --features full
```

### 기본 구성

```rust
#[tokio::main]
async fn main() {
    // router
    let app_router = Router::new()
        .route("/", get(root)) 
        .route("/health", get(health_handler));
    // listener
    let addr = format!("0.0.0.0:3002");
    let listener = TcpListener::bind(addr)
        .await.expect("포트 바인딩 실패");

    println!("Listening on http://{}", listener.local_addr().unwrap());
    // serving
    axum::serve(listener, app_router)
        .await.expect("서버 실행 중 에러");

}
```

---

### VSCode launch.json과 dotenv

#### launch.json

```json
{
    "name": "Debug executable 'c02-quick-start'",
    "type": "lldb",
    "request": "launch",
    "cargo": {
        "args": ["run", "--bin=[패키지명]", "--package=[패키지명]"]
    },
    "args": [],
    "env": {
        "AXUM_PORT": "4012"
    }
},
```

#### 환경변수 가져오기

```sh
$ cargo add dotenvy
```

```rust
let _ = dotenvy::dotenv();
let port = std::env::var("AXUM_PORT").unwrap_or_else(|_| "3002".to_string());
let addr = format!("0.0.0.0:{port}");
```


---

### .unwrap() 에 대하여

Rust에서 `unwrap()` 은 `Option<T>`나 `Result<T, E>` 안에 감싸진 값을 꺼내되, 값이 없거나(`None`) 실패(`Err`)하면 즉시 `panic!`을 발생시켜 프로그램을 중단시키는 메서드입니다.

앞선 `axum` 예제에서 `listener.local_addr().unwrap()`처럼 "실패할 일이 거의 없거나, 실패 시 서버가 떠도 의미가 없는 초기화 구간"에 자주 보셨을 겁니다.

#### 동작 방식

| 타입 | `unwrap()` 호출 시 | 실패 시 결과 |
| :--- | :--- | :--- |
| `Option<T>` | `Some(v)` → `v` 반환 | `None` → `panic!` |
| `Result<T, E>` | `Ok(v)` → `v` 반환 | `Err(e)` → `panic!(e)` (단, `E: Debug` 필요) |

```rust
let maybe_port: Option<u16> = Some(3000);
let port = maybe_port.unwrap(); // 3000

let parsed: Result<u16, _> = "abc".parse();
let _ = parsed.unwrap(); // 여기서 panic! 발생
```

#### 언제 써도 괜찮고, 언제 피해야 할까?

* 써도 무방한 경우
  * 테스트 코드, 프로토타입, 단발성 스크립트
  * 불변 조건이 컴파일러/로직상 이미 보장된 경우(예: `Vec`이 비어 있지 않음이 확실한 직후 등)
  * 부팅 시점의 치명적 실패(예: `TcpListener::bind`처럼 바인딩 자체가 불가능할 때—다만 메시지는 `expect()`가 더 친절함)
* 피해야 하는 경우
  * 사용자 입력 파싱, 네트워크 요청, 파일 I/O, DB 쿼리 같은 외부 요인 실패
  * 웹 서버(`axum`) 핸들러 내부: 한 요청의 실패로 프로세스 전체가 죽어 다른 사용자 요청까지 끊김

#### 실무에서 자주 쓰는 대안

| 대안 | 특징 | 예시 |
| :--- | :--- | :--- |
| `expect("메시지")` | `unwrap()`과 같지만 패닉 이유를 직접 남김 | `TcpListener::bind(&addr).await.expect("포트 바인딩 실패")` |
| `?` 연산자 | 에러를 호출자에게 전파(핸들러에서는 `IntoResponse`로 변환 가능) | `let port: u16 = raw.parse()?;` |
| `unwrap_or` / `unwrap_or_else` | 실패 시 기본값 또는 계산된 폴백 값 사용 | `env::var("PORT").unwrap_or_else(\|_\| "3000".into())` |
| `unwrap_or_default` | 타입의 `Default` 값 반환 | `input.trim().parse::<i32>().unwrap_or_default()` |
| `match` / `if let` / `let ... else` | 실패 분기를 명시적으로 처리하거나 조기 반환 | `let Ok(port) = raw.parse::<u16>() else { return ...; };` |

#### `axum` 핸들러에서

핸들러 안에서 `Result`를 다룰 때는 `unwrap()` 대신 `?`를 쓰고, 에러 타입을 `axum` 응답으로 매핑하는 편이 안전합니다. 예를 들어 `AppError` 같은 커스텀 에러에 `IntoResponse`를 구현해 두면 `400`/`500` 상태 코드 등을 반환할 수 있습니다.


---

## 결과

```rust
use axum::{Router, routing::get};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();
    let port = std::env::var("AXUM_PORT").unwrap_or_else(|_| "3002".to_string());
    let addr = format!("0.0.0.0:{port}");

    let app_router = Router::new()
        .route("/", get(root))
        .route("/health", get(health_handler));

    let listener = TcpListener::bind(&addr)
        .await
        .expect("포트 바인딩 실패");

    println!("Listening on http://{}", listener.local_addr().unwrap());

    axum::serve(listener, app_router)
        .await
        .expect("서버 실행 중 에러");
}

async fn root() -> &'static str {
    "axum is running"
}

async fn health_handler() -> &'static str {
    "ok"
}

```


---

## 과제

N/A

## 과제 풀이

N/A