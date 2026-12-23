# Javascript 상호운용성

## 목표

- wasm-bindget: Leptos에서 javascript 라이브러리를 사용하는 방법을 안다.
- web_sys: 브라우저 API(window,document 등)를 직접 다룰수 있다.
- js-sys: Javascript 바인딩
- NodeRef: 렌더링된 실제 DOM 요소에 접근할 수 있다. 

---

## 상황

- input 태그에 입력한 값을 clipboard에 카피하는 컴포넌트.

## 힌트

### Cargo.toml

```toml
web-sys = { version = "0.3", features = [
    "Blob", "CloseEvent", "CustomEvent", "DataTransfer", "Document",
    "DragEvent", "Element", "Event", "EventSource", "EventTarget", "File",
    "FileList", "FileReader", "FormData", "HtmlElement", "HtmlFormElement",
    "HtmlInputElement", "HtmlSelectElement", "HtmlTextAreaElement",
    "IntersectionObserver", "IntersectionObserverEntry", "KeyboardEvent",
    "Location", "MessageEvent", "Navigator", "Performance", "ProgressEvent",
    "Storage", "Url", "WebSocket", "Window", "XmlHttpRequest",
    "XmlHttpRequestUpload", "console","Clipboard",
] }
wasm-bindgen = "0.2.130"
wasm-bindgen-futures = "0.4.80"
js-sys = "0.3.107"
```

---

### javascript에서의 클립보드 복사 예제

<!DOCTYPE html>
<html lang="ko">
<head>
  <meta charset="UTF-8" />
  <title>클립보드 복사 예제</title>
</head>
<body>
  <input id="myInput" type="text" placeholder="복사할 내용을 입력하세요" />
  <button id="copyBtn" type="button">복사</button>
  <p id="status"></p>

  <script>
    const input = document.getElementById("myInput");
    const button = document.getElementById("copyBtn");
    const status = document.getElementById("status");

    button.addEventListener("click", async () => {
      const text = input.value;

      try {
        await navigator.clipboard.writeText(text);
        status.textContent = "클립보드에 복사되었습니다: " + text;
      } catch (err) {
        console.error("복사 실패:", err);
        status.textContent = "복사에 실패했습니다.";
      }
    });
  </script>
</body>
</html>

---

```html
<!DOCTYPE html>
<html lang="ko">
<head>
  <meta charset="UTF-8" />
  <title>클립보드 복사 예제</title>
</head>
<body>
  <input id="myInput" type="text" placeholder="복사할 내용을 입력하세요" />
  <button id="copyBtn" type="button">복사</button>
  <p id="status"></p>

  <script>
    const input = document.getElementById("myInput");
    const button = document.getElementById("copyBtn");
    const status = document.getElementById("status");

    button.addEventListener("click", async () => {
      const text = input.value;

      try {
        await navigator.clipboard.writeText(text);
        status.textContent = "클립보드에 복사되었습니다: " + text;
      } catch (err) {
        console.error("복사 실패:", err);
        status.textContent = "복사에 실패했습니다.";
      }
    });
  </script>
</body>
</html>
```

---

### `wasm-bindgen`, `web-sys`, `js-sys`를 함께 사용하는 예제

아래 시나리오에서는 다음 세 가지를 한 번에 다룹니다.

1. `wasm-bindgen`: 외부 JavaScript 함수(`show_toast`)를 Rust로 바인딩해 호출
2. `js_sys`: `js_sys::Array`를 생성해 값을 담고 `js_sys::Reflect`로 JS 객체 속성을 읽거나 `js_sys::Date::now()` 호출
3. `web_sys`: Leptos `NodeRef`로 `<input>` 엘리먼트를 잡아 `HtmlInputElement`로 캐스팅한 뒤 `.value()`를 읽고 `.focus()` 호출

#### `Cargo.toml` 의존성 설정

`web-sys`는 사용하는 DOM/브라우저 타입과 메서드에 맞춰 `features`를 명시해야 합니다.

```toml
[dependencies]
leptos = { version = "0.7", features = ["csr"] } # 프로젝트 구성에 맞게 csr / ssr / hydrate 조정
wasm-bindgen = "0.2"
js-sys = "0.3"
web-sys = { version = "0.3", features = [
    "Window",
    "Document",
    "HtmlElement",
    "HtmlInputElement",
    "Element",
] }
```

#### 외부 JavaScript 파일 (`pkg-glue.js` 또는 `index.html` 내 스크립트)

`#[wasm_bindgen]`으로 연결할 전역 JS 함수 예시입니다.

```html
<!-- index.html -->
<script>
  window.interopDemo = {
    showToast: function (message, tagsArray){
      console.log("[JS Toast]", message, "Tags:", tagsArray);
      alert(`${message}\n태그: ${tagsArray.join(", ")}`);
    },
    meta: {
      version: "1.0.0",
      source: "leptos-interop-demo"
    }
  };</script>
```

#### Leptos 컴포넌트 예제 (`src/lib.rs`)

```rust
use leptos::prelude::*;
use wasm_bindgen::prelude::*;

// 1. wasm-bindgen: 외부 JS 함수 바인딩
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "interopDemo"], js_name = "showToast")]
    fn js_show_toast(message: &str, tags: &js_sys::Array);

    #[wasm_bindgen(js_namespace = ["window", "interopDemo"])]
    static meta: JsValue;
}

#[component]
pub fn JsInteropExample() -> impl IntoView {
    // 3. web_sys: DOM 요소 참조를 위한 NodeRef
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let (status, set_status) = signal(String::from("대기 중"));

    // 마운트 시 input에 자동 포커스 (web_sys)
    Effect::new(move |_| {
        if let Some(input_el) = input_ref.get() {
            // leptos의 HtmlElement를 web_sys::HtmlInputElement로 변환
            let raw: &web_sys::Element = input_el.as_ref();
            if let Ok(html_input) = raw.clone().dyn_into::<web_sys::HtmlInputElement>() {
                let _ = html_input.focus();
            }
        }
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();

        let Some(input_el) = input_ref.get() else {
            return;
        };

        // web_sys::HtmlInputElement로 입력값 읽기 및 포커스 유지
        let Ok(html_input) = input_el
            .as_ref()
            .clone()
            .dyn_into::<web_sys::HtmlInputElement>()
        else {
            return;
        };

        let text = html_input.value();
        let trimmed = text.trim();

        if trimmed.is_empty() {
            set_status.set("입력값이 비어 있습니다. 다시 입력해 주세요.".into());
            let _ = html_input.focus();
            return;
        }

        // 2. js_sys: JS Array와 Date, Reflect 활용
        let tags = js_sys::Array::new();
        tags.push(&JsValue::from_str("leptos"));
        tags.push(&JsValue::from_str("wasm-bindgen"));
        tags.push(&JsValue::from_str("web-sys"));

        let now_ms = js_sys::Date::now();
        let version = js_sys::Reflect::get(&meta, &JsValue::from_str("version"))
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_else(|| "unknown".into());

        // wasm-bindgen으로 바인딩한 JS 함수 호출
        let payload = format!("{trimmed} (ts: {now_ms:.0}, v{version})");
        js_show_toast(&payload, &tags);

        // 입력창 초기화 및 포커스 복귀 (web_sys)
        html_input.set_value("");
        let _ = html_input.focus();
        set_status.set(format!("전송 완료: {payload}"));
    };

    view! {
        <div class="interop-box">
            <h3>"Leptos + wasm-bindgen + web_sys + js_sys 예제"</h3>
            <form on:submit=on_submit>
                <input
                    node_ref=input_ref
                    type="text"
                    placeholder="메시지를 입력하세요"
                />
                <button type="submit">"JS로 전달"</button>
            </form>
            <p>{move || status.get()}</p>
        </div>
    }
}
```

#### 각 라이브러리가 맡은 역할 정리

- **`wasm-bindgen`**: `extern "C"` 블록으로 JS 함수(`js_show_toast`)와 전역 값(`meta`)을 Rust 시그니처와 연결합니다.
- **`js_sys`**: `js_sys::Array::new()`로 JS 배열을 만들어 넘기고, `js_sys::Date::now()`와 `js_sys::Reflect::get()`으로 언어/객체 수준의 작업을 처리합니다.
- **`web_sys`**: `NodeRef`로 얻은 요소를 `web_sys::HtmlInputElement`로 캐스팅해 `.value()`, `.set_value()`, `.focus()` 같은 브라우저 DOM API를 직접 호출합니다.

> **참고:** SSR(`ssr` 피처)이 활성화된 프로젝트라면 `Effect::new`나 이벤트 핸들러 내부처럼 클라이언트에서만 실행되는 경로에 두고, 네이티브 서버 빌드 시 미사용 경고가 나지 않도록 `#[cfg(target_arch = "wasm32")]`로 감싸는 패턴도 자주 사용합니다.
>

---

## 결과

### clipboard

```rust
#[component]
pub fn ClipboardPanel() -> impl IntoView {
    let text = RwSignal::new("Copied from Rust/WASM".to_string());
    let status = RwSignal::new(String::from("Clipboard idle"));

    view! {
        <section class="panel">
            <h2>"navigator.clipboard (async API)"</h2>
            <input aria-label="Text to copy" prop:value=text on:input:target=move |event| text.set(event.target().value())/>
            <button on:click=move |_| {
                let value = text.get_untracked();
                status.set("Copying...".into());
                leptos::task::spawn_local(async move {
                    let message = match copy_to_clipboard(&value).await {
                        Ok(()) => "Copied".to_string(),
                        Err(message) => message,
                    };
                    let _ = status.try_set(message);
                });
            }>"Copy"</button>
            <p role="status">{status}</p>
        </section>
    }
}

async fn copy_to_clipboard(text: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "There is no browser window".to_string())?;
    let navigator = window.navigator();
    let available = js_sys::Reflect::get(&navigator, &JsValue::from_str("clipboard"))
        .map(|value| !value.is_undefined() && !value.is_null())
        .unwrap_or(false);
    if !available {
        return Err("The clipboard needs a secure page (https or localhost)".into());
    }
    wasm_bindgen_futures::JsFuture::from(navigator.clipboard().write_text(text))
        .await
        .map(|_| ())
        .map_err(|error| format!("The browser blocked the copy ({})", describe_error(&error)))
}


```

---

## 과제

(없음)

## 과제 풀이

(N/A)