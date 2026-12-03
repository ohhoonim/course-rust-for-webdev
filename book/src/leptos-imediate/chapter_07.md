# State Management

## 목표
- 전역상태를 관리하는 3가지 방법을 이해한다.
    - 라우터를 사용하여 URL을 통해 전역 상태를 제어
    - 컨텍스트를 통해 신호 전달
    - 스토어를 사용하여 전역 상태 구조체 생성

---

## 상황

- Dark, Light 테마를 전환하는 테마 토글 컴포넌트
- 상품을 cart에 담으면 cart에 담은 제품목록과 총 가격을 보여주는 CartSummary 컴포넌트
  - 상품을 두번 추가하면 x2 와 같이 표기해준다.

---

## 힌트

```css
/* style */
.app {
  min-height: 100vh;
  padding: 1px 0;
}
.light {
  background: #f8fafc;
  color: #17202a;
}
.dark {
  background: #111827;
  color: #e5e7eb;
}
```

```rust
// Theme enum
#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Light,
    Dark,
}
```

```rust
// Cart Item 구조체
#[derive(Clone)]
pub struct CartItem {
    id: u32,
    name: String,
    price: f64,
    qty: u32,
}
// 제품정보 컴포넌트
#[component]
fn ProductCard(id: u32, #[prop(into)] name: String, price: f64) -> impl IntoView {
    let cart = use_context::<RwSignal<Vec<CartItem>>>().expect("cart context");
    // let notify = use_notify();
    let name_for_click = name.clone();

    view! {
        <article class="card">
            <strong>{name}</strong>
            <p>{format!("${price:.2}")}</p>
            <button on:click=move |_| {
                cart.update(|items| {
                    if let Some(existing) = items.iter_mut().find(|item| item.id == id) {
                        existing.qty += 1;
                    } else {
                        items.push(CartItem { id, name: name_for_click.clone(), price, qty: 1 });
                    }
                });
                // notify(format!("Added {name_for_click}"), Level::Success);
            }>"Add to Cart"</button>
        </article>
    }
}
```

---

### 전역 설정이 필요한이유와 Leptos에서 제공하는 3가지 방법

기본적으로는 각 컴포넌트가 로컬 상태를 가지는 것이 일반적이지만, 테마·사용자 설정·멀리 떨어진 컴포넌트 간 데이터 공유 등 전역 상태가 필요한 경우가 있을 수 있다. Leptos에서는 3가지 방법을 제공한다.

- URL을 전역 상태로 활용
    - 컴포넌트 트리 어디서든 접근할 수 있으며, `<form>`이나 `<a>` 같은 기본 HTML 요소로 손쉽게 URL을 갱신할 수 있다.
    - 페이지 새로고침이나 기기 간 공유 시에도 상태가 유지된다.
- 컨텍스트로 시그널 전달
    - [parent-child communication](https://book.leptos.dev/view/08_parent_child.html)에서 다룬 `provide_context`와 `use_context`를 활용해 상위 컴포넌트에서 제공한 시그널을 하위 트리의 어느 위치에서든 읽거나 쓸 수 있다.
    - 시그널이 실제로 읽히는 곳에서만 반응형 업데이트가 일어나므로 중간 컴포넌트들의 불필요한 리렌더링 없이 세밀한 반응성을 유지한다.
- 전역 상태 스토어 생성
    - `reactive_stores` 크레이트의 `#[derive(Store)]`를 구조체에 적용하고 `Store`로 감싼 뒤 컨텍스트로 제공한다.
    - Leptos 0.7 부터 기본 제공되며,  이전 버전을 사용한 경우 `reactive_stores` 크레이트를 이용할 수 있다.
    - 구조체의 개별 필드를 반응형으로 읽고 갱신할 수 있어, 특정 필드가 바뀌어도 다른 필드를 구독하는 컴포넌트에는 알림이 가지 않으며 하향식 데이터 흐름과 세밀한 반응성을 함께 얻을 수 있다.

### Store 사용 예제

```rust
#[derive(Clone, Debug, Default, Store)]
struct GlobalState {
    count: i32,
    name: String,
}

#[component]
fn App() -> impl IntoView {
    provide_context(Store::new(GlobalState::default()));

    // etc.
}

#[component]
fn GlobalStateCounter() -> impl IntoView {
    let state = expect_context::<Store<GlobalState>>();

    // this gives us reactive access to the `count` field only
    let count = state.count();

    view! {
        <div class="consumer blue">
            <button
                on:click=move |_| {
                    *count.write() += 1;
                }
            >
                "Increment Global Count"
            </button>
            <br/>
            <span>"Count is: " {move || count.get()}</span>
        </div>
    }
}
```

### Context로 시그널을 연결하는 방식과 Store 사용의 차이

- 반응성 추적의 세밀함 정도
    - 컨텍스트 시그널: 구조체 전체를 하나의 `RwSignal<GlobalState>`로 감싸서 컨텍스트에 넣으면, 구조체 내부의 한 필드만 수정해도 전체 시그널을 구독 중인 모든 곳에 알림이 간다. 이를 피하려면 필드마다 각각 별도의 `RwSignal`을 만들어야 하는 번거로움이 있다.
    - 스토어: `#[derive(Store)]` 매크로가 구조체의 각 필드에 대한 반응형 접근자를 자동으로 생성해 준다. 예를 들어 `state.user().name()`만 구독하는 컴포넌트는 `state.theme()`가 변경되어도 전혀 영향을 받지 않는다.
- 상태 모델링 및 보일러플레이트
    - 컨텍스트 시그널: 관리할 전역 데이터가 1~2개 정도로 적을 때는 추가 크레이트(`reactive_stores`) 없이 Leptos 기본 API만으로 빠르게 구현할 수 있다.(0.7버전 이전)
    - 스토어: 여러 필드가 얽힌 도메인 모델을 다룰 때 시그널 래핑 보일러플레이트를 크게 줄여주며, 하향식 데이터 흐름을 유지하기 쉽다.

### Context 사용 주의사항 

- 같은 타입 충돌 (덮어쓰기): Context는 변수명이 아니라 Rust 타입(TypeId)을 키로 삼아 탐색한다.  중간 하위 컴포넌트에서 동일한 타입으로 provide_context를 한 번 더 호출하면, 그 아래 자손들은 가장 가까운 상위 부모의 값을 받게 된다. (그래서 String이나 i32 같은 원시 타입을 그대로 넣기보다 struct Theme(...)처럼 뉴타입 패턴으로 감싸는 것이 안전하다.)
- 호출 순서 (같은 컴포넌트 내): 부모 컴포넌트 안에서 provide_context(...)를 실행한 이후에 자식 컴포넌트가 생성·마운트되어야 정상적으로 값을 물려받는다.
- 비동기 콜백·타이머 내부 주의: use_context / expect_context는 컴포넌트가 처음 실행되는 동기적 컨텍스트에 호출해 변수로 받아둔 뒤 클로저 안으로 캡처해 써야 한다. set_timeout이나 spawn_local 콜백 내부에서 직접 호출하면 컨텍스트를 잃어 찾지 못할 수 있다.


---

## 결과

### App root

```rust
#[component]
pub fn App() -> impl IntoView {
    let theme = RwSignal::new(Theme::Light);
    provide_context(theme);
    provide_context(RwSignal::new(Vec::<CartItem>::new()));

    view! {
        <div class=move || if theme.get() == Theme::Light { "app light" } else { "app dark" }>
            <main>
                <h1>"상태 관리"</h1>
                <section class="panel row between">
                    <span>"Theme context is provided at the root."</span>
                    <ThemeToggle/>
                </section>
                <CartSummary/>
            </main>
        </div>
    }
}

```

### 테마 토글 

```rust

#[component]
pub fn ThemeToggle() -> impl IntoView {
    let theme = use_context::<RwSignal<Theme>>().expect("theme context");
    view! {
        <button on:click=move |_| {
            theme.update(|value| *value = if *value == Theme::Light { Theme::Dark } else { Theme::Light });
        }>
            {move || if theme.get() == Theme::Light { "Switch to dark" } else { "Switch to light" }}
        </button>
    }
}



```

### Cart Summary

```rust
#[component]
pub fn CartSummary() -> impl IntoView {
    let cart = use_context::<RwSignal<Vec<CartItem>>>().expect("cart context");
    let count = Memo::new(move |_| cart.read().iter().map(|item| item.qty).sum::<u32>());
    let total = Memo::new(move |_| {
        cart.read()
            .iter()
            .map(|item| item.price * item.qty as f64)
            .sum::<f64>()
    });

    view! {
        <section class="panel">
            <h2>"Shopping Cart Context"</h2>
            <div class="grid">
                <ProductCard id=1 name="Leptos Hoodie" price=64.0/>
                <ProductCard id=2 name="Rust Mug" price=18.5/>
                <ProductCard id=3 name="WASM Sticker Pack" price=9.0/>
            </div>
            <p><strong>{count}</strong> " items, total " <strong>{move || format!("${:.2}", total.get())}</strong></p>
            <ul>
                <For
                    each=move || cart.get()
                    key=|item| item.id
                    children=move |item| {
                        let id = item.id;
                        let qty = move || {
                            cart.read().iter().find(|line| line.id == id).map(|line| line.qty).unwrap_or(0)
                        };
                        view! { <li>{item.name} " x" {qty}</li> }
                    }
                />
            </ul>
        </section>
    }
}
```

---

## 과제

- Wizard State Machine: Wizard 컴포넌트
- LocalStorage Persistence: PersistentCounter 컴포넌트
- Notification System: NotificationDemo, NonticationToast 컴포넌트

## 과제 풀이

- `b08-state-management/src/components`,`b08-state-management/src/model` 참고
- `b08-state-managent/style.css` 참고 