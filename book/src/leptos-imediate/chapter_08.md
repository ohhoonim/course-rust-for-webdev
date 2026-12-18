# Styling

## 목표

- 동적으로 class와 style을 지정할 수 있다. 
- Scoped CSS 적용을 위한 외부 크레이트를 활용할 수 있다. 

---

## 상황

- active 상태를 표현하는 Tab bar 컴포넌트
- opacity, transform, color의 동적 스타일을 지원하는 MotionCard 컴포넌트


## 힌트

```css
// 컴포넌트는 다음의 wrapper 클래스를 적용하시오.
:root { --primary: #2563eb; }
main { max-width: 940px; margin: 0 auto; padding: 32px 16px; }
.panel { background: color-mix(in srgb, currentColor 4%, transparent); border: 1px solid #94a3b8; border-radius: 8px; padding: 18px; margin: 14px 0; }
.row, .tabs, .swatches { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; }
input, button { font: inherit; padding: 8px 10px; border-radius: 6px; border: 1px solid #94a3b8; }
button { background: #e5e7eb; color: #111827; cursor: pointer; }
button.active, .tabs button.active { background: var(--primary); color: white; border-color: var(--primary);
}
```


### tabbar

```rust

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Tokens,
    Components,
    Layout,
}


#[component]
pub fn TabBar() -> impl IntoView {
    let active = RwSignal::new(Tab::Tokens);

    view! {
        <section class="panel">
            <h2>"class:active"</h2>
            <div class="tabs">
                <button>"Tokens"</button>
                <button>"Components"</button>
                <button>"Layout"</button>
            </div>
            <p>{move || match active.get() {
                Tab::Tokens => "디자인 토큰은 일관된 UI를 구현합니다.",
                Tab::Components => "컴포넌트 클래스는 작고 예측 가능한 상태로 유지됩니다.",
                Tab::Layout => "레이아웃 클래스는 구조와 장식을 분리합니다.",
            }}</p> 
        </section>
    }
}
```

### Motion Card

```rust
// opacity(1, 0.35), 
// transform(translateY(0), translate(16px)), 
// color(var(--primary), #64748b)
#[component]
pub fn MotionCard() -> impl IntoView {
    let visible = RwSignal::new(true);
    view! {
        <section class="panel">
            <h2>"Reactive style attributes"</h2>
            <button>"Toggle card"</button>
            <div class="motion-card">
                "Opacity, transform, and color are all driven by signals."
            </div>
        </section>
    }
}

```

---

### 동적 클래스

조건에 따라 HTML 요소의 CSS 클래스를 추가하거나 제거할 수 있습니다.

- 단일 클래스 제어: `class:red=move || count.get() % 2 == 1`과 같이 작성하면, `count`가 홀수일 때 `red` 클래스가 추가되고 짝수일 때 제거됩니다.
- 튜플 문법 (`class=(...)`): 특수 문자가 포함되거나 여러 클래스를 한 번에 제어할 때 사용합니다.
    - 예: `class=("button-20", move || count.get() % 2 == 1)`
    - 예: `class=(["button-20", "rounded"], move || count.get() % 2 == 1)`

```rust
<button
    on:click=move |_| {
        *set_count.write() += 1;
    }
    class:red=move || count.get() % 2 == 1
>
    "Click me"
</button>
```

- 하이픈과 숫자 또는 기타 문자가 혼합되어있는 경우 매크로에서 직접 파싱할 수 없다. 이러한 경우 튜블 구문을 사용한다.

```rust
class=("button-20", move || count.get() % 2 == 1)
```

- 여러 클래스를 지정해야 할 경우

```rust
class=(["button-20", "rounded"], move || count.get() % 2 == 1)
```

### 동적 스타일

CSS 속성을 직접 동적으로 변경할 수 있습니다.

- `style:left=move || format!("{}px", count.get() + 100)`처럼 클로저(함수)를 전달하면 신호(Signal) 값이 바뀔 때마다 스타일 속성이 실시간으로 업데이트됩니다.
- CSS 변수(`-columns`) 등도 동일한 방식으로 제어할 수 있습니다.

```rust
let (count, set_count) = signal(0);

view! {
    <button
        on:click=move |_| {
            *set_count.write() += 10;
        }
        style="position: absolute"
        style:left=move || format!("{}px", count.get() + 100)
        style:background-color=move || format!("rgb({}, {}, 100)", count.get(), 100)
        style:max-width="400px"
        style=("--columns", move || count.get().to_string())
    >
        "Click to Move"
    </button>
}
```

### Scoped CSS (Stylance) 

Leptos는 Styling과 관련된 기본 지침을 가지고 있지 않다. 즉, 강제하지 않는다. [Interlude: Styling](https://book.leptos.dev/interlude_styling.html) 문서를 참고. 이 문서의 내용중 Scoped CSS 지원용 Stylance 크레이트를 소개한다. 

- [Stylance 사용법](Stylance.md)


## 결과

### Tabbar 컴포넌트

```rust
#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Tokens,
    Components,
    Layout,
}

#[component]
pub fn TabBar() -> impl IntoView {
    let active = RwSignal::new(Tab::Tokens);

    view! {
        <section class="panel">
            <h2>"class:active"</h2>
            <div class="tabs">
                <button class:active=move || active.get() == Tab::Tokens on:click=move |_| active.set(Tab::Tokens)>"Tokens"</button>
                <button class:active=move || active.get() == Tab::Components on:click=move |_| active.set(Tab::Components)>"Components"</button>
                <button class:active=move || active.get() == Tab::Layout on:click=move |_| active.set(Tab::Layout)>"Layout"</button>
            </div>
            <p>{move || match active.get() {
                Tab::Tokens => "Design tokens drive a consistent UI.",
                Tab::Components => "Component classes stay small and predictable.",
                Tab::Layout => "Layout classes separate structure from decoration.",
            }}</p>
        </section>
    }
}

```

### MotionCard 컴포넌트

```rust
#[component]
pub fn MotionCard() -> impl IntoView {
    let visible = RwSignal::new(true);
    view! {
        <section class="panel">
            <h2>"Reactive style attributes"</h2>
            <button on:click=move |_| visible.update(|value| *value = !*value)>"Toggle card"</button>
            <div
                class="motion-card"
                style:opacity=move || if visible.get() { "1" } else { "0.35" }
                style:transform=move || if visible.get() { "translateY(0)" } else { "translateY(16px)" }
                style:color=move || if visible.get() { "var(--primary)" } else { "#64748b" }
            >
                "Opacity, transform, and color are all driven by signals."
            </div>
        </section>
    }
}

```

---

## 과제

- Dynamic gradient styles
- CSS custom properties(Theme palette)
- Dark mode root class

## 과제 풀이

`b09-styling/src/components` 참고