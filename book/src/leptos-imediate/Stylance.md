# Stylance 사용법

## 설치

둘 다 해줘야함.

```bash
$ cargo add stylance
$ cargo install stylance-cli
```

## Cargo.toml 설정

```toml
[package.metadata.stylance]
output_file = "./styles/bundle.scss" 
```

## Index.html 설정

```html
<!DOCTYPE html>
<html>
  <head>
    <!-- stylance가 생성할 파일을 trunk가 빌드하도록 연결 -->
    <link data-trunk rel="scss" href="styles/bundle.scss" />
  </head>
  <body></body>
</html>
```

## 개발 워크플로우:  trunk와 stylance 동시 실행

```bash
$ stylance --watch . & trunk serve; kill $!
```

### just를 이용한 방법

```bash
$ cargo install just
```

justfile 을 생성한다

```bash
dev:
    stylance --watch . & trunk serve; kill $!

build:
    stylance . && trunk build --release
```

실행: `just dev`

## 예시 코드 구성

```bash
src/
├── components/
│   ├── card.module.scss
│   └── card.rs
└── main.rs
```

### class 속성 적용하기

```scss
// card.module.scss
.card {
  padding: 16px;
  border-radius: 8px;
  background-color: #ffffff;
}

.title {
  font-size: 1.25rem;
  font-weight: 700;
}

.active {
  border: 2px solid #2563eb;
}
```

```rust
// card.rs
use leptos::prelude::*;
use stylance::{classes, import_style};

import_style!(style, "card.module.scss");

#[component]
pub fn Card(
    title: String,
    #[prop(into)] is_active: Signal<bool>,
) -> impl IntoView {
    view! {
        <div
            class=style::card
            class=("active-state", move || is_active.get())
            class=(style::active, move || is_active.get())
        >
            <h2 class=style::title>{title}</h2>
        </div>
    }
}
```

### 여러 class를 조합할 때

```scss
use leptos::prelude::*;
use stylance::{classes, import_style};

import_style!(style, "card.module.scss");

#[component]
pub fn HighlightCard(title: String, highlighted: bool) -> impl IntoView {
    // classes! 매크로는 전달된 클래스들을 하나의 문자열로 합쳐줍니다.
    let card_classes = classes!(
        style::card,
        highlighted.then_some(style::active)
    );

    view! {
        <article class=card_classes>
            <h3 class=style::title>{title}</h3>
        </article>
    }
}
```

## 없거나 사용하지 않는 클래스 경고

`#[allow(dead_code)]`를 붙여준다. 없는 클래스명을 사용하면 무조건 에러.

```rust
import_style!(#[allow(dead_code)] style, "card.module.scss"); 
```

## Rust-analyzer 캐싱 이슈

`import_crate_style!` 또는 `import_style!` 매크로가 처음 확장될 때 자동완성(`style::`)이 동작하지만, `.module.scss`에 새 클래스를 추가한 뒤 에디터 자동완성이 즉시 갱신되지 않는 경우가 있습니다. 이럴 때는 파일을 저장하거나 rust-analyzer를 재시작하면 새 상수가 반영됩니다.