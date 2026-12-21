# Nginx에 배포하기


## --release 빌드를 실행할 때 만들어지는 실행 파일

실행 파일은 `target/release/` 폴더에 들어갑니다. 소스 파일명이 아니라 `Cargo.toml`의 `[[bin]]`에 적은 `name = ""`이 출력 파일명을 결정합니다.

### 빌드 산출물이 들어가는 위치

- 실행 바이너리(네이티브 서버): `target/release/`
    - `path = "bin/server.rs"`는 컴파일할 입력 소스 위치만 지정합니다.
    - `name = "wasm"`은 출력 바이너리 이름을 지정합니다.
- 참고(디버그 / `cargo-leptos` 산출물):
    - 디버그 실행 시: `target/debug/wasm`
    - 웹용 WASM/JS/분할 청크(`cargo leptos build --release --split`): `target/site/pkg/` 아래(`wasm.js`, `wasm.wasm`, `split_*.wasm` 등)


## `*.d` 파일

`*.d` 파일은 Rust 컴파일러(rustc)가 생성하는 의존성 정보 파일(Makefile 스타일 디펜던시 파일)입니다. 배포와는 무관합니다.

## Nginx 설정 예시

```
server {
    listen 80;
    server_name _;

    root /var/www/leptos-csr;
    index index.html;

    # WASM / JS / 분할 청크 MIME 타입 및 누락 시 404 유지
    location /pkg/ {
        alias /var/www/leptos-csr/pkg/;
        types {
            application/javascript js mjs;
            application/wasm wasm;
            text/css css;
            application/json json map;
        }

        # 임시: wasm_bg.wasm 요청을 wasm.wasm으로 보정 (근본 해결 후 제거 권장)
        rewrite ^/pkg/(.+)_bg\.wasm$ /pkg/$1.wasm last;

        try_files $uri =404;
        add_header Cache-Control "public, max-age=31536000, immutable";
    }

    # SPA 라우팅 폴백 (정적 파일은 404, HTML 경로만 index.html)
    location / {
        try_files $uri $uri/ /index.html;
    }
}
```

## Nginx 배포용 index.html 예시

```html
<!doctype html>
<html lang="ko">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Leptos CSR Split</title>
    <link rel="stylesheet" href="/pkg/wasm.css" />
  </head>
  <body>
    <div id="app"></div>
    <script type="module">
      import init from "/pkg/wasm.js";

      async function boot() {
        await init({ module_or_path: "/pkg/wasm.wasm" });
      }

      boot().catch((err) => {
        console.error("Failed to initialize WASM app:", err);
      });
    </script>
  </body>
</html>
```

