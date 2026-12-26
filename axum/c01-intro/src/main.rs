use axum::{response::Json, routing::get, Router};
use serde::Serialize;
use std::{
    env,
    time::{SystemTime, UNIX_EPOCH},
};

// AXUM_PORT=4011 cargo run
// cargo install --locked bacon
// AXUM_PORT=4011 bacon run
#[tokio::main]
async fn main() {
    let port = requested_port();
    let address = format!("127.0.0.1:{port}");

    let app = Router::new()
        .route("/", get(root))
        .route("/text", get(text))
        .route("/json", get(json_hello))
        .route("/port", get(port_from_env))
        .route("/now", get(now));

    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .unwrap_or_else(|error| {
            panic!("could not bind {address}: {error} — is another course module already running on this port?")
        });


    axum::serve(listener, app)
        .await
        .expect("예상치 못하게 서버가 종료되었습니다.");
}

async fn root() -> &'static str {
    "이 서버는 /text, /json, /port and /now 총 4개의 엔드포인트를 제공합니다." 
}

async fn text() -> &'static str {
    "웹에서 모든 요청은 응답을 합니다. 브라우저에서 보이지 않는 HTTP의 header 정보를 보려면; curl 호출시  -i 옵션을 사용하세요.\n"
}

#[derive(Serialize)]
struct HelloJson {
    message: String,
    course: String,
    module: u8,
}

async fn json_hello() -> Json<HelloJson> {
    Json(HelloJson {
        message: "실제 json형식의 응답입니다.".to_string(),
        course: "Axum Course".to_string(),
        module: 1,
    })
}

fn requested_port() -> u16 {
    env::var("AXUM_PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(3001)
}

async fn port_from_env() -> String {
    match env::var("AXUM_PORT") {
        Ok(value) => format!(
            "AXUM_PORT={value}, so this server listens on 127.0.0.1:{value}.\nUnset it and the module default (3001) is used.\n"
        ),
        Err(_) => "AXUM_PORT is not set, so this server used the module default 3001.\nTry: AXUM_PORT=4011 cargo run -p c01-intro\n".to_string(),
    }
}

async fn now() -> String {
    let seconds_since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before 1970")
        .as_secs();

    format!(
        "서버 에포크 시간: {seconds_since_epoch}초. c01-intro/src/main.rs에서 이 문구를 수정한 뒤 저장하세요. bacon -p c01-intro run으로 실행 중이면 서버가 자동으로 재시작되어 이 줄도 함께 바뀝니다."
    )
}