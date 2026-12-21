# WASM performance

## 목표

배포시 WASM 바이너리 사이즈를 최적화 할 수 있다. 

---

## 상황

- WASM binary를 최적화하여 배포 

## 힌트

### cargo-leptos 설치

```sh
$ cargo install cargo-leptos
# trunk serve 대신 실행
cargo leptos watch --split
```

### workspace에서 제외하기

#### workspace의 Cargo.toml에서 exclude 로 설정. memebers에 추가하지 않는다. 

```toml
[workspace]
exclude = ["wasm"]
```

#### WASM 테스트해볼 서브크레이트의 Cargo.toml

```rust
[package]
name = "wasm"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib", "rlib"]

[[bin]]
name = "wasm"
path = "bin/server.rs"

[dependencies]
console_error_panic_hook = "0.1.7"
leptos = { version = "0.8.23", features = ["csr"] }

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = "0.2"

[package.metadata.leptos]
output-name = "wasm"
bin-target = "wasm"
site-root = "target/site"
site-pkg-dir = "pkg"
lib-default-features = false
site-addr = "127.0.0.1:4000"
reload-port = 4001

[workspace]

```

#### trunk 대신 사용할 임시 서빙 서버(bin/server.rs)

```rust
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Component, Path, PathBuf};

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "application/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("map") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

fn parse_request_path(buf: &[u8]) -> String {
    let req = String::from_utf8_lossy(buf);
    let first_line = req.lines().next().unwrap_or("");
    let raw_target = first_line.split_whitespace().nth(1).unwrap_or("/");
    let path_only = raw_target.split('?').next().unwrap_or("/");

    // 상위 디렉터리 탈출(..) 방지
    let cleaned: Vec<&str> = path_only
        .split('/')
        .filter(|seg| !seg.is_empty() && *seg != "." && *seg != "..")
        .collect();

    if cleaned.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", cleaned.join("/"))
    }
}

fn index_html(pkg_dir: &str, output_name: &str) -> String {
    let clean_pkg_dir = pkg_dir.trim_matches('/');
    format!(
        r#"<!doctype html>
<html lang="ko">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Leptos CSR Split</title>
  </head>
  <body>
    <div id="app"></div>
    <script type="module">
      import init from "/{clean_pkg_dir}/{output_name}.js";
      await init();
    </script>
  </body>
</html>"#
    )
}

fn is_pkg_asset_path(rel_path: &Path, pkg_dir: &str) -> bool {
    let first_component = rel_path.components().next();
    let expected_first = Path::new(pkg_dir.trim_matches('/')).components().next();
    matches!(
        (first_component, expected_first),
        (Some(Component::Normal(a)), Some(Component::Normal(b))) if a == b
    )
}

fn is_static_asset_ext(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("wasm" | "js" | "mjs" | "css" | "json" | "map" | "svg" | "png" | "ico")
    )
}

fn write_response(stream: &mut std::net::TcpStream, status: &str, mime: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn main() {
    let addr = std::env::var("LEPTOS_SITE_ADDR").unwrap_or_else(|_| "127.0.0.1:4000".to_string());
    let site_root = PathBuf::from(
        std::env::var("LEPTOS_SITE_ROOT").unwrap_or_else(|_| "target/site".to_string()),
    );
    let pkg_dir = std::env::var("LEPTOS_SITE_PKG_DIR").unwrap_or_else(|_| "pkg".to_string());
    let output_name = std::env::var("LEPTOS_OUTPUT_NAME").unwrap_or_else(|_| "wasm".to_string());

    let listener = TcpListener::bind(&addr).expect("failed to bind server address");
    println!(
        "Serving Leptos CSR split assets from {:?} (pkg: {pkg_dir}, entry: {output_name}.js) at http://{addr}",
        site_root
    );

    for stream in listener.incoming() {
        let Ok(mut stream) = stream else {
            continue;
        };

        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            continue;
        }

        let req_path = parse_request_path(&buf[..n]);

        if req_path == "/" {
            let html = index_html(&pkg_dir, &output_name);
            write_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
            );
            continue;
        }

        let rel = req_path.trim_start_matches('/');
        let rel_path = Path::new(rel);
        let mut file_path = site_root.join(rel_path);

        eprintln!("[server] {} -> {:?}", req_path, file_path);

        // wasm-bindgen 로더가 *_bg.wasm을 찾는데 실제 산출물이 *.wasm인 경우 보정
        if !file_path.is_file() {
            let bg_suffix = format!("{output_name}_bg.wasm");
            let main_wasm = format!("{output_name}.wasm");
            if rel.ends_with(&bg_suffix) {
                let fallback_rel = rel.replacen(&bg_suffix, &main_wasm, 1);
                let fallback_path = site_root.join(fallback_rel);
                if fallback_path.is_file() {
                    file_path = fallback_path;
                }
            }
        }

        if file_path.is_file() {
            match fs::read(&file_path) {
                Ok(bytes) => {
                    write_response(&mut stream, "200 OK", content_type(&file_path), &bytes);
                }
                Err(_) => {
                    write_response(
                        &mut stream,
                        "500 Internal Server Error",
                        "text/plain; charset=utf-8",
                        b"Read error",
                    );
                }
            }
        } else if is_pkg_asset_path(rel_path, &pkg_dir) || is_static_asset_ext(&file_path) {
            // 에셋/청크 누락 시 HTML 폴백 금지
            write_response(
                &mut stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                b"Asset not found",
            );
        } else {
            // HTML 라우트만 SPA 폴백
            let html = index_html(&pkg_dir, &output_name);
            write_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
            );
        }
    }
}

```

#### lib.rs 

main.rs는 작성하지 않습니다. (만들었으면 삭제))

```rust
use leptos::prelude::*;

use crate::components::Dashboard;

mod components;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <h2>WASM Performance</h2>
        <Dashboard />
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

```


### Dashboard 컴포넌트: 개별 함수 지연 로딩 (`#[lazy]`)

컴포넌트 내부에서 특정 무거운 연산이나 조건부로 쓰이는 함수를 별도의 WASM 청크로 분리할 때 사용합니다.

```rust
use leptos::prelude::*;

// 1. #[lazy] 매크로를 사용하여 별도의 WASM 청크로 분리
#[lazy]
fn heavy_chart_calculation(data_id: usize) -> String {
    // 복잡한 연산이나 무거운 로직 처리
    format!("Chart data result for ID: {}", data_id)
}

#[component]
fn Dashboard() -> impl IntoView {
    let (show_chart, set_show_chart) = signal(false);

    // #[lazy] 함수를 호출하면 비동기(Async) 함수로 변환됩니다.
    let chart_resource = Resource::new(
        move || show_chart.get(),
        move |should_load| async move {
            if should_load {
                // 첫 호출 시 서버에서 해당 WASM 청크를 동적으로 로드합니다.
                Some(heavy_chart_calculation(42).await)
            } else {
                None
            }
        }
    );

    view! {
        <div>
            <button on:click=move |_| set_show_chart.set(true)>"Load Chart"</button>
            <Suspense fallback=|| view! { <p>"Loading chart chunk..."</p> }>
                {move || {
                    chart_resource.get().map(|result| {
                        view! { <p>{result.unwrap_or_default()}</p> }
                    })
                }}
            </Suspense>
        </div>
    }
}
```

---

### 라우트 단위 코드 스플리팅 (`#[lazy_route]` & `LazyRoute`)

- 라우터(Router)와 연동하여 특정 페이지의 뷰(View)와 데이터 로딩을 동시에 분리하고 워터폴(Waterfall) 현상을 방지하는 예제입니다.
    
```rust
use leptos::prelude::*;
use leptos_router::{lazy_route, LazyRoute};

// 1. 라우트 데이터와 뷰를 매핑할 구조체 정의
#[derive(Debug, Clone)]
struct BlogListingRoute {
    titles: Resource<Vec<String>>,
}

// 2. #[lazy_route] 매크로로 해당 라우트의 뷰와 데이터 로딩을 분할
#[lazy_route]
impl LazyRoute for BlogListingRoute {
    // 페이지 이동과 동시에 백그라운드에서 데이터를 먼저 비동기로 로드
    fn data() -> Self {
        Self {
            titles: Resource::new(|| (), |_| async {
                // 서버 또는 API에서 블로그 글 목록을 불러오는 로직
                vec![
                    "Leptos Code Splitting Guide".to_string(),
                    "WASM Optimization Tips".to_string(),
                ]
            }),
        }
    }

    // 뷰(View) 렌더링 코드는 별도의 WASM 청크로 분리되어 필요할 때만 다운로드됨
    fn view(this: Self) -> AnyView {
        let BlogListingRoute { titles } = this;

        view! {
            <div class="blog-list">
                <h2>"Blog Posts"</h2>
                <Suspense fallback=|| view! { <p>"Loading posts..."</p> }>
                    {move || {
                        titles.get().map(|posts| {
                            posts.into_iter().map(|title| {
                                view! { <article><h3>{title}</h3></article> }
                            }).collect::<Vec<_>>()
                        })
                    }}
                </Suspense>
            </div>
        }
        .into_any()
    }
}
```
    
- LazyRoute 시그니처
    
```bash
pub trait LazyRoute: Sized + Clone + Send + Sync + 'static {
    // 1. 해당 라우트의 데이터(Resource 등)를 로드하는 비동기/동기 로직
    fn data() -> Self;

    // 2. data()의 결과를 받아 뷰를 렌더링하는 함수 (별도의 WASM 청크로 분할됨)
    fn view(this: Self) -> AnyView;
}
```

### 릴리즈 빌드와 실행

#### 1. 빌드

```sh
$ cargo leptos build --release --split
```

#### 2. 임시 서빙용 서버 실행 

```bash
LEPTOS_SITE_ADDR=127.0.0.1:4000 \
LEPTOS_SITE_ROOT=target/site \
LEPTOS_SITE_PKG_DIR=pkg \
LEPTOS_OUTPUT_NAME=wasm \
cargo run --release --bin wasm
```


---

## 결과

(N/A)

---

## 과제

(없음)

## 과제 풀이

(N/A)