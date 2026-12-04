# Testing

## 목표

Leptos로 컴포넌트를 개발할 때 사용할 수 있는 적절한 테스팅 방법을 이해한다. 

---

## 상황

- 비즈니스 로직을 별도의 fn로 분리해야하는 상황의 Unit test code 작성
- E2E 테스트를 활용한 컴포넌트 검증 

## 힌트

###  클로저로 작성된 컴포넌트

```rust
#[component]
pub fn TodoApp() -> impl IntoView {
    let (todos, set_todos) = signal(vec![Todo { /* ... */ }]);
    let num_remaining = move || todos.read().iter().filter(|todo| !todo.completed).sum();
}
```

---

### 비즈니스 로직은 일반 Rust 테스트로 분리해서 테스트하기

컴포넌트 내부에 로직을 직접 포함하면 컴포넌트 자체를 렌더링해야 하므로 테스트하기가 까다로워집니다. 따라서 로직을 별도의 데이터 구조로 빼내어 일반적인 Rust 유닛 테스트를 작성하는 것이 좋습니다.

- **안 좋은 예 (컴포넌트 내부에 로직 포함):**
    
```rust
let num_remaining = move || todos.read().iter().filter(|todo| !todo.completed).sum();
// 컴포넌트 안에 묶여 있어 테스트하기 어려움
```
    
- **좋은 예 (로직을 구조체로 분리):**
    
```rust
pub struct Todos(Vec<Todo>);
impl Todos {
    pub fn num_remaining(&self) -> usize {
        self.0.iter().filter(|todo| !todo.completed).sum()
    }
}
// 일반적인 #[test] 함수로 쉽게 검증 가능
```

### E2E (End-to-End) 테스트를 활용한 컴포넌트 검증

실제 UI가 브라우저나 DOM 환경에서 올바르게 동작하는지 확인하기 위해 세 가지 대표적인 E2E 테스팅 도구 연동 방법을 소개합니다.

- **wasm-bindgen-test (`wasm-pack test` 사용)**
    - Rust 코드 안에서 직접 브라우저 환경(DOM)을 시뮬레이션하여 테스트하는 방식입니다.
    - `mount_to`를 통해 컴포넌트를 가상의 DOM에 마운트하고, 버튼 클릭(`clear.click()`) 후 반응형 시스템이 갱신되도록 `tick().await`을 호출하여 결과를 `assert_eq!`로 검증합니다.
- **Playwright with counters**
    - 프론트엔드 개발자들에게 익숙한 JS/TS 기반의 E2E 테스팅 도구인 Playwright를 사용해 브라우저 상에서 직접 버튼을 누르고 화면의 텍스트 변화(`toHaveText`)를 검증하는 방식입니다.
- **Gherkin/Cucumber Tests**
    - 자연어(BDD 방식) 기반의 테스트 프레임워크인 Cucumber를 사용하여 사람이 읽기 쉬운 시나리오 형식으로 테스트를 작성하고, 그 아래에서 Rust 코드로 동작을 정의하는 방식입니다. (예: `Given I see the app`, `When I click the Add button`)

### (참고) Leptos 전용 스토리북 도구: Holt

Leptos 생태계에는 React의 Storybook처럼 컴포넌트를 독립된 환경에서 격리하여 개발하고 문서화(Storybook)할 수 있게 해주는 Rust 기반의 UI 툴킷 겸 스토리북 솔루션인 Holt가 존재합니다.
- 사용 방식: 매크로(`#[story]`, `#[variant]`)를 이용해 컴포넌트의 다양한 상태(Variant)를 정의하고 웹에서 인터랙티브하게 확인 수 있습니다.
- Shadcn이나 Radix UI 패턴에서 영감을 받은 컴포넌트 시스템과 유기적으로 연동되도록 설계되어 있습니다.


## 결과

### 로직을 구조체로 분리

```rust
pub struct Todos(Vec<Todo>);
impl Todos {
    pub fn num_remaining(&self) -> usize {
        self.0.iter().filter(|todo| !todo.completed).sum()
    }
}

// 일반적인 #[test] 함수로 검증 (테스트보드 생략))
```




---

## 과제

- Leptos에서 활용가능한 다양한 테스트 도구 알아보기

## 과제 풀이

(N/A)