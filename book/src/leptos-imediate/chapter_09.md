# Animation

## 목표

Transitions, Keyframes 등 css의 animation 요소를 동적 스타일링할 수 있다.

---

## 상황

- 좌측에서 Navigation 목록이 나타나게 하는 SlideDrawer 컴포넌트

## 힌트

```css
.panel { background: white; border: 1px solid #d9dee8; border-radius: 8px; padding: 18px; margin: 14px 0; position: relative; overflow: hidden; }
button { font: inherit; padding: 8px 10px; border-radius: 6px; border: 1px solid #1f6feb; background: #1f6feb; color: white; cursor: pointer; margin: 3px; }
.overlay { position: fixed; inset: 0; background: rgba(15, 23, 42, 0.36); transition: opacity 0.3s ease; z-index: 2; }
.drawer { position: fixed; top: 0; bottom: 0; left: 0; width: min(320px, 80vw); background: white; color: #17202a; padding: 24px; box-shadow: 12px 0 30px rgba(0, 0, 0, 0.18); transition: transform 0.3s ease; z-index: 3; }
``` 

- style:transform=move || if open.get() { "translateX(0)" } else { "translateX(-110%)" }

```rust
#[component]
pub fn SlideDrawer() -> impl IntoView {
    let open = RwSignal::new(false);

    view! {
        <section class="panel drawer-demo">
            <h2>"SlideDrawer"</h2>
            <button>"Open drawer"</button>
            <div class="overlay"
                style:opacity=move || if open.get() { "1" } else { "0" }
                style:pointer-events=move || if open.get() { "auto" } else { "none" }
                on:click=move |_| open.set(false)
            ></div>
            <aside class="drawer" 
                style:transform="translateX(-110%)"
            >
                <h3>"Navigation"</h3>
                <p>"Transform transitions are GPU-friendly and predictable."</p>
                <button>"Close"</button>
            </aside>
        </section>
    }
}
```

---

### Transition

CSS `transition`은 요소의 속성 값이 바뀔 때 즉시 변하지 않고 **지정한 시간 동안 부드럽게 보간(중간 값 계산)되어 변하게 만드는 속성**입니다. 주로 `:hover`, `:focus`, `:active` 같은 의사 클래스(pseudo-class)나 자바스크립트로 클래스를 토글할 때 사용합니다.

#### 핵심 하위 속성

| **속성** | **역할** | **예시 값** |
| --- | --- | --- |
| `transition-property` | 전환 효과를 적용할 CSS 속성 지정 | `all`, `transform`, `background-color`, `opacity` |
| `transition-duration` | 전환이 완료되는 데 걸리는 시간 | `0.3s`, `300ms` |
| `transition-timing-function` | 시간 흐름에 따른 속도 곡선(가속/감속) | `ease`, `linear`, `ease-in-out`, `cubic-bezier(...)` |
| `transition-delay` | 상태 변화 후 전환이 시작되기까지의 대기 시간 | `0s`, `0.1s` |

#### 축약형(Shorthand) 문법

일반적으로 네 가지 속성을 한 줄로 묶어 씁니다.

```css
/* 문법: transition: [property] [duration] [timing-function] [delay]; */
.btn {
  background-color: #2563eb;
  transform: translateY(0);
  transition: background-color 0.25s ease-out, transform 0.25s ease-out;
}

.btn:hover {
  background-color: #1d4ed8;
  transform: translateY(-2px);
}
```

- **시간 값 규칙:** 숫자가 하나면 `duration`, 두 개면 첫 번째가 `duration`, 두 번째가 `delay`입니다(예: `0.3s 0.1s` → 0.1초 뒤 시작해 0.3초 동안 진행).
- **여러 속성 지정:** 쉼표(`,`)로 구분해 속성마다 다른 시간과 타이밍 함수를 줄 수 있습니다.

#### 실무에서 알아둘 포인트

- **성능이 좋은 속성 위주로 사용:** `transform`과 `opacity`는 브라우저의 **합성(compositing)** 단계에서 처리되어 레이아웃(리플로우)과 페인트를 다시 유발하지 않으므로 애니메이션/전환에 가장 유리합니다. 반면 `width`, `height`, `top`, `margin` 등은 비용이 클 수 있습니다.
- **모든 속성이 전환되는 것은 아님:** 숫자로 중간 단계를 계산할 수 없는 값(예: `display: none` ↔ `block`)은 `transition`만으로 부드럽게 전환되지 않습니다. (요소를 숨길 때는 `opacity`와 `visibility` 조합 등을 활용합니다.)
- **`transition`은 기본 상태에 선언:** `.box` 기본 규칙에 `transition`을 두어야 마우스를 올릴 때뿐만 아니라 마우스를 뗄 때도 부드럽게 되돌아갑니다.

---

### Transform

`transform`은 요소의 **모양, 위치, 크기, 기울기 등을 시각적으로 변형하는 속성**입니다.

핵심 차이는 이겁니다.

- **`transform`**: 요소를 **어떻게 변형할지** 정하는 속성(이동, 회전, 확대/축소, 기울이기)
- **`transition`**: 속성 값이 바뀔 때 **어떻게 부드럽게 이어갈지**(시간, 속도, 지연) 정하는 속성

#### 주요 `transform` 함수

| **함수** | **역할** | **예시** |
| --- | --- | --- |
| `translate(x, y)` | 요소 위치 이동 (`translateX`, `translateY` 가능) | `transform: translateY(-4px);` |
| `scale(x, y)` | 크기 확대/축소 (`1`이 원래 크기, `1.05`는 5% 확대) | `transform: scale(1.05);` |
| `rotate(deg)` | 지정한 각도로 회전 | `transform: rotate(15deg);` |
| `skew(x, y)` | X축·Y축 방향으로 기울이기 | `transform: skewX(-10deg);` |

#### 왜 자주 같이 쓰일까?

`transform`만 쓰면 `:hover` 순간 **딱! 하고 즉시** 변하고, `transition`만 쓰면 **무엇을 부드럽게 바꿀지** 대상이 필요합니다. 그래서 보통 둘을 함께 씁니다.

```css
.card {
  transform: translateY(0) scale(1);
  transition: transform 0.25s ease-out; /* transform 변화를 0.25초 동안 부드럽게 */
}

.card:hover {
  transform: translateY(-6px) scale(1.02); /* 살짝 위로 뜨면서 약간 확대 */
}
```

#### `transform`만의 특징

- **주변 요소 레이아웃을 밀어내지 않음:** `margin`이나 `top/left`와 달리 `transform`으로 이동·확대해도 주변 요소가 재배치되지 않고 **시각적 레이어**에서만 움직입니다.
- **합성(Compositing) 단계에서 동작:** GPU/합성 단계에서 처리되기 쉬워 부드러운 움직임을 만들 때 유리합니다.
- **여러 함수를 공백으로 이어 붙임:** `transform: translateX(10px) rotate(5deg);`처럼 한 줄에 여러 변형을 조합할 수 있습니다(작성 순서에 따라 결과가 달라질 수 있습니다).

---

### @Keyframes

`@keyframes`는 CSS에서 **시간 흐름에 따른 애니메이션의 중간 단계(키프레임)를 정의하는 규칙**입니다.

앞에서 본 `transition`이 *"A 상태에서 B 상태로 바뀔 때 부드럽게 이어주는 것"*이라면, `@keyframes`는 *"0% → 50% → 100%처럼 여러 구간을 나누어 원하는 대로 움직이게 만드는 것"*입니다. 보통 **`animation`** 속성과 함께 사용합니다.

#### 기본 문법과 작성 방식

`0%`, `100%` 같은 **백분율**이나 `from`(0%), `to`(100%) 키워드로 각 시점의 스타일을 지정합니다.

```css
@keyframes float-up {
  0% {
    opacity: 0;
    transform: translateY(16px);
  }
  50% {
    opacity: 1;
  }
  100% {
    opacity: 1;
    transform: translateY(0);
  }
}

.badge {
  animation: float-up 0.6s ease-out forwards;
}
```

- **중간 단계 세밀 제어:** `25%`, `50%`, `75%` 등으로 세분화해 흔들림(shake), 펄스(pulse), 로딩 스피너 같은 복합 동작을 만들 수 있습니다.
- **`from` / `to` 축약:** 시작과 끝 두 지점만 쓸 때는 `from { ... } to { ... }`로 간결하게 적을 수 있습니다.

#### `transition` vs `@keyframes` (`animation`)

| **구분** | **transition** | **@keyframes + animation** |
| --- | --- | --- |
| **시작 조건** | 상태 변화 필요 (`:hover`, 클래스 변경 등) | 요소 렌더링 시 자동 시작 가능 |
| **구간 제어** | 시작과 끝 2지점 중심 | `0%`~`100%` 다중 구간 지정 가능 |
| **반복·역재생** | 불가 | `animation-iteration-count`, `animation-direction` 지원 |
| **일시정지** | 불가 | `animation-play-state: paused` 지원 |

#### 실무에서 자주 쓰는 `animation` 속성

`@keyframes`로 이름을 정한 뒤, 요소에 아래 속성으로 적용합니다.

- **`animation-name`:** 정의한 `@keyframes` 이름
- **`animation-duration`:** 한 사이클 재생 시간 (예: `1s`, `500ms`)
- **`animation-timing-function`:** 속도 곡선 (`ease`, `linear`, `ease-in-out` 등)
- **`animation-iteration-count`:** 반복 횟수 (숫자 또는 `infinite`)
- **`animation-direction`:** 진행 방향 (`normal`, `reverse`, `alternate` 등)
- **`animation-fill-mode`:** 시작 전·종료 후 상태 유지 여부 (`forwards`, `backwards`, `both`)

> **팁:** `@keyframes` 안에서도 `transform`과 `opacity` 중심으로 작성하면 브라우저 합성 단계에서 처리되기 쉬워 프레임 드롭을 줄이는 데 유리합니다.
>

---

### animation

CSS `animation`은 `@keyframes` 규칙으로 정의한 애니메이션을 요소에 적용하고 재생 방식(시간, 반복 횟수, 방향, 상태 유지 등)을 제어하는 속성입니다.

이전 대화에서 본 `transition`이 *상태 변화(예: `:hover`)에 반응해 두 지점 사이를 이어주는 역할*이라면, `animation` + `@keyframes`는 *별도 상태 변화 없이도 다중 구간(`0%`~`100%`) 애니메이션을 반복하거나 역재생·일시정지까지 제어할 수 있는 속성*입니다.

#### 주요 하위 속성

| **속성** | **역할** | **대표 값** |
| --- | --- | --- |
| `animation-name` | 적용할 `@keyframes` 이름 | `bounce`, `fade-in`, `none` |
| `animation-duration` | 한 사이클 재생 시간 | `0.5s`, `1200ms` |
| `animation-timing-function` | 시간당 진행 속도 곡선 | `ease`, `linear`, `ease-in-out`, `steps(...)` |
| `animation-delay` | 시작 전 대기 시간 | `0s`, `0.2s` |
| `animation-iteration-count` | 반복 횟수 | `1`, `3`, `infinite` |
| `animation-direction` | 진행 방향 | `normal`, `reverse`, `alternate`, `alternate-reverse` |
| `animation-fill-mode` | 대기·종료 시 스타일 유지 여부 | `none`, `forwards`, `backwards`, `both` |
| `animation-play-state` | 재생 또는 일시정지 상태 | `running`, `paused` |

#### 축약형(Shorthand) 문법과 예제

하위 속성들을 공백으로 이어 한 줄로 작성할 수 있습니다. 여러 애니메이션을 쉼표(`,`)로 나열해 동시에 적용하는 것도 가능합니다.

```css
@keyframes pulse-scale {
  0%, 100% {
    transform: scale(1);
  }
  50% {
    transform: scale(1.08);
  }
}

.status-dot {
  /* 문법: animation: [name] [duration] [timing-function] [delay] [iteration-count] [direction] [fill-mode] [play-state]; */
  animation: pulse-scale 1.5s ease-in-out 0s infinite alternate running;
}

.status-dot:hover {
  animation-play-state: paused;
}
```

- **시간 값 두 개:** 첫 번째 시간이 `animation-duration`, 두 번째 시간이 `animation-delay`입니다.
- **`alternate` 활용:** `infinite`와 `alternate`를 함께 쓰면 `0% → 100%`로 갔다가 `100% → 0%`로 부드럽게 왕복합니다.
- **`forwards` 활용:** 반복 횟수가 유한할 때 애니메이션이 끝난 뒤 `100%`(또는 `0%` 역재생 끝) 프레임의 스타일을 요소에 남깁니다.

#### 실무에서 신경 쓸 점

- **합성 속성 우선:** `transform`과 `opacity` 위주로 구성하면 레이아웃 재계산과 페인트 비용을 줄여 부드러운 프레임을 유지하기 쉽습니다.
- **접근성 고려(`prefers-reduced-motion`):** 움직임에 민감한 사용자를 위해 미디어 쿼리로 애니메이션을 줄이거나 끄는 처리를 고려하는 것이 좋습니다.

```css
@media (prefers-reduced-motion: reduce) {
  .status-dot {
    animation: none;
  }
}
```



---

## 결과

### FadeInOut with deferred removal 컴포넌트

```rust

#[component]
pub fn FadeInOut() -> impl IntoView {
    let visible = RwSignal::new(true);
    let mounted = RwSignal::new(true);
    let generation = RwSignal::new(0_u32);
    view! {
        <section class="panel">
            <h2>"FadeInOut with deferred removal"</h2>
            <button on:click=move |_| {
                let current = generation.get_untracked() + 1;
                generation.set(current);
                if visible.get_untracked() {
                    visible.set(false);
                    Timeout::new(420, move || {
                        if generation.try_get_untracked() == Some(current) {
                            mounted.set(false);
                        }
                    })
                    .forget();
                } else {
                    // Mount first at opacity zero, then fade in on the next frames.
                    mounted.set(true);
                    Timeout::new(30, move || {
                        if generation.try_get_untracked() == Some(current) {
                            visible.set(true);
                        }
                    })
                    .forget();
                }
            }>"Toggle"</button>
            <Show when=move || mounted.get()>
                <div
                    class="fade-box"
                    style:opacity=move || if visible.get() { "1" } else { "0" }
                    style:transition="opacity 0.4s ease"
                >
                    "The node stays mounted until the exit animation completes."
                </div>
            </Show>
        </section>
    }
}
```

### Slide Droawer 컴포넌트

```rust
#[component]
pub fn SlideDrawer() -> impl IntoView {
    let open = RwSignal::new(false);

    view! {
        <section class="panel drawer-demo">
            <h2>"SlideDrawer"</h2>
            <button on:click=move |_| open.set(true)>"Open drawer"</button>
            <div
                class="overlay"
                style:opacity=move || if open.get() { "1" } else { "0" }
                style:pointer-events=move || if open.get() { "auto" } else { "none" }
                on:click=move |_| open.set(false)
            ></div>
            <aside
                class="drawer"
                style:transform=move || if open.get() { "translateX(0)" } else { "translateX(-110%)" }
            >
                <h3>"Navigation"</h3>
                <p>"Transform transitions are GPU-friendly and predictable."</p>
                <button on:click=move |_| open.set(false)>"Close"</button>
            </aside>
        </section>
    }
}
```

---

## 과제

- AnimatedCounter
- StaggeredList
- BouncingBall loop

## 과제 풀이

`b10-animation/src/components` 참고