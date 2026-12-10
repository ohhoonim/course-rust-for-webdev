# Iteration과 Control Flow

## ▶  목표

- Leptos에서 정적 목록(`Vec<_>`)을 렌더링하는 방법
- `<For>` 컴포넌트를 사용하여 동적 목록 렌더링 하기
- `<Show>` 컴포넌트를 사용한 조건별 새로고침 최적화 방법 활용하기 

---

## ▶ 상황
️
- Todo: 할 일을 등록하고 목록을 등록삭제 하는 컴포넌트
- Login Gate: 로그인 정보를 입력하고 아이디(이메일) validation을 수행하고, 검증 완료시 welcome 정보를 보여주는 간단한 컴포넌트. welcome에서는 logout을 form에서는 id, password를 표시하고 login 버튼을 보여준다.

##  ▶ 힌트

### Todo

```rust
// todo struct
pub struct Todo {
    id: u64,
    title: String,
}


// .get()을 사용하면 복제가 일어나므로 with 사용
{move || {
    todos.with(|todos| {
        todos.iter()
            .map(|todo| {
                view! {
                    <li>
                        {format!("{} {}", todo.id, todo.title)}
                    </li>
                }
            })
            .collect_view()
    })
}}

```

---

### Login Gate

```rust
// login form

 view! {
    <form class="stack" on:submit=move |event| {
        event.prevent_default();
        if email.read().contains('@') && password.read().len() >= 4 {
            logged_in.set(true);
        }
    }>
        <input
            type="email"
            placeholder="email"
            prop:value=email
            on:input:target=move |event| email.set(event.target().value())
        />
        <input
            type="password"
            placeholder="password"
            bind:value=password
        />
        <button type="submit">"Log in"</button>
    </form>
}


// success welcome

<div class="success">
    <strong>"Welcome back."</strong>
    <p>{move || format!("Signed in as {}", email.get())}</p>
    <button on:click=move |_| logged_in.set(false)>"Log out"</button>
</div>


// email validation
email.read().contains('@') && pasword.read().len() > 4

```

```css

.stack {
  display: grid;
  gap: 10px;
  max-width: 360px;
}
.success {
  background: #ecfdf5;
  color: #065f46;
  padding: 10px;
  border-radius: 6px;
}

input,
button {
  font: inherit;
  padding: 8px 10px;
  border-radius: 6px;
  border: 1px solid #b9c1d0;
}
```

---

###  ▶ RwSignal과 Form
signal() 을 사용하면 읽기와 쓰기 변수, 두 개를 사용하므로 Form요소에 사용하기 불편하다. 이럴때 signal() 보다는 RwGignal을 사용하면 하나의 변수로 처리되므로 편리하다.

```rust
let email = RwSignal::new(String::new());

view! {
    <input
        type="email"
        placeholder="email"
        prop:value=email
        on:input:target=move |event| email.set(event.target().value())
    />
}
```

---

### ▶  bind:

매번 prop:value와 on:input:target 을 사용하는 것은 비효율적이다. Leptos에서는 `bind:`기능을 제공한다. 

```rust
<input
    type="password"
    placeholder="password"
    bind:value=password
/>
```

---

### ▶  iter(), iter_mut(), into_iter() 의 차이 

| 구분 | iter() | iter_mut() | into_iter() |
|---|---|---|---|
| 반환 타입 | `&T` | `&mut T` | `T` |
| 소유권 | 유지 | 유지 | 이전 |
| 읽기 | 가능 | 가능 | 가능 |
| 수정 | 불가능 | 가능 | 가능 |
| 원본 재사용 | 가능 | 가능 | 불가능 |

---

### ▶  정적 목록 렌더링 (`Vec<_>`)

- 언제 쓰나요? 데이터 목록이 거의 변하지 않거나 정적일 때 사용합니다.
- 작동 방식: `Vec<T>` (T는 `IntoView`를 구현한 타입)를 그대로 뷰에 넣거나, Rust의 표준 `iterator`와 `.collect_view()`를 사용해 렌더링합니다.
- 주의점: 단순히 `Vec`을 리액티브하게(`Fn() -> Vec<_>`) 반환하여 렌더링할 수도 있지만, 이는 키(Key)가 없는(unkeyed) 업데이트 방식입니다. 목록의 끝에 아이템을 추가/삭제하는 것은 문제가 없지만, 중간에 아이템을 삽입하거나 순서를 바꾸면 브라우저가 불필요하게 전체를 다시 그릴 수 있어 입력 상태(input state) 등에 문제가 생길 수 있습니다.

```rust
#[component]
fn StaticList(length: usize) -> impl IntoView {
    let items = (1..=length)
        .map(|n| view! { <li>"아이템 #" {n}</li> })
        .collect_view();

    view! {
        <ul>
            {items}
        </ul>
    }
}
```

---

### ▶  format! 

Rust의 format!에서 Capture 기능은 지역 변수 이름만 직접 사용할 수 있고, 구조체 필드 접근(Field Access)은 지원하지 않는다.

| 표현식 | 지원 여부 |
|---|---|
| `{name}` | O |
| `{version}` | O |
| `{todo.id}` | X |
| `{todo.title}` | X |
| `{}` + 인자 전달 | O |


---

### ▶  Callback 타입으로 이벤트 전달하기

클로저로 전달할 수도 있으나, Leptos에서는 Callback이라는 별도의 타입을 제공한다. 전달 받은 이벤트를 실행하려면 `run()` 메서드를 호출하면 된다. 

```rust
#[component]
pub fn App() -> impl IntoView {
    let handle_click = Callback::new(move |_: MouseEvent| {
        println!("Button clicked!");
    });

    view! {
        <Button on_click=handle_click />
    }
}

#[component]
pub fn Button(
    on_click: Callback<MouseEvent>
) -> impl IntoView {
    view! {
        <button on:click=move |ev| on_click.run(ev)>
            "Click Me"
        </button>
    }
}
```

---

### ▶  클로저를 이해하는 질문 두 가지  

#### 질문 1. 외부 변수를 어떻게 가져오는가?

```rust
|| { ... }
move || { ... }
```

- 기본 클로저: <u>외부 변수를 사용하는 방식에 따라 참조 또는 소유권 이전을 결정</u>.
- move: **외부 변수를 값으로 캡처**.

#### 질문 2. 가져온 변수를 어떻게 사용하는가?

```
Fn
FnMut
FnOnce
```

#### 클로저에서 move를 이해하는 핵심은 소유권(Ownership)과 Borrowing의 차이와 같다.

| 구분 | 일반 클로저 | `move` 클로저 |
|---|---|---|
| 캡처 방식 | 사용 방식에 따라 결정 | 값으로 캡처 |
| 소유권 | 외부 변수의 소유권 유지 | 외부 변수의 소유권 이전(비-Copy 타입) |
| 원본 변수 사용 | 가능 | 불가능(소유권 이전 시) |

#### Rust에서 소유권이 이전되는 상황

| 상황 | 예제 | 소유권 이전 |
|---|---|---|
| 변수 대입 | `let b = a` | O |
| 함수 인자 전달 | `foo(a)` | O |
| 함수 반환 | `return a` | O |
| 구조체 필드 할당 | `User { name: a }` | O |
| Enum 생성 | `Some(a)` | O |
| 구조체 필드 분해 | `let a = user.name` | O |
| 컬렉션 삽입 | `vec.push(a)` | O |
| Box 생성 | `Box::new(a)` | O |
| for 반복 | `for x in vec` | O |
| move 클로저 |  | O |
| async move | `async move { ... }` | O |
| 참조 전달 | `foo(&a)` | X |
| 가변 참조 전달 | `foo(&mut a)` | X |
| iter() | `vec.iter()` | X |
| iter_mut() | `vec.iter_mut()` | X |

- 소유권 전달: 함수 인자, 함수 반환, 구조체 필드, 컬렉션 삽입 등.
- 소유권 캡처: move 클로저, async move 등.
- 소유권 분리 및 소비: 구조체 분해, into_iter() 등.

해당 표현식이 값을 요구하는가(T), 아니면 참조를 요구하는가(&T, &mut T)

### ▶  Rust와 Leptos를 연결해서 이해하기

- 일반 Rust 함수: 빌림(Borrow)을 적극적으로 활용한다.
- 이벤트 핸들러: 클로저가 데이터를 소유하도록 설계하는 경우가 많다.
- 컴포넌트 간 상태 공유: Signal을 활용한다.
- 컴포넌트 간 일회성 데이터 전달: Callback을 활용한다.

Leptos에서는 소유권 이전과 반응형 상태 공유가 중요한 설계 도구가 된다.  Rust의 Borrow가 웹 환경에서 덜 중요해지는 것은 아니라, 단지 이벤트의 비동기적·지연 실행 특성 때문에 참조를 직접 전달하는 것보다 소유권이나 Signal을 활용하는 편이 더 적합한 경우가 많다는 뜻이다.

---

### ▶  event.prevent_default()

form의 submit, a 태그와 같이 기본 버블링 동작이 있는 경우 leptos에서도 javascript로 작성할때와 마찬가지로 기본동작을 막아주어야 한다. 

```rust
view! {
    <form class="stack" on:submit=move |event| {
        event.prevent_default();
        if email.read().contains('@') && password.read().len() >= 4 {
            logged_in.set(true);
        }
    }>

    </form>
}
```

---

### ▶  Leptos 제어 흐름의 4가지 팁

- 표현식 기반의 Rust: Rust의 `if`나 `match`는 그 자체로 값을 반환하는 <u>표현식(Expression)이므로 UI 템플릿 안에서 곧바로 조건문을 선언형으로 사용할 수 있다.</u>
- `IntoView`와 반응형 타입: Leptos가 렌더링할 수 있는 타입(`IntoView`)이라면, `Option<T>`나 `Result<T>` 역시 렌더링이 가능하다. 특히 <u>`Fn() -> Option<T>` 같은 함수 형태는 반응형으로 동작</u>한다.Leptos에서 into_any() 메서드 제공
- 유용한 Rust 표준 메서드: `Option::map`, `bool::then` 같은 메서드를 활용하면 조건부 렌더링 코드를 선언적으로 작성할 수 있다.
- 반응성을 위한 클로저: UI가 <u>실시간으로 반응하게 하려면 값이 반드시 함수 형태여야 하므로, 템플릿 내부에서 `move ||` 클로저로 감싸주어야</u> 한다.


### 주요 제어 흐름 구현 방식

#### `if`문 (가벼운 조건식):
    
값이 바뀔 때마다 매번 조건식을 재실행하므로 가벼운 텍스트나 속성 변경에 적합.

```rust
view! {
    <p>{ move || if is_odd() { "Odd" } else { "Even" }}</p>
}
```

    
#### `Option`과 `bool::then()`:

조건이 참일 때만 요소를 렌더링하고, 거짓일 때는 아무것도 렌더링하지 않을 때 유용
    
```rust
let message = move || is_odd().then(|| "Ding ding ding!");
```
    
#### `match`문:

Rust의 패턴 매칭을 그대로 사용하여 여러 갈래의 조건 분기를 처리

#### 성능 최적화: `<Show/>` 컴포넌트

- 문제점: `{ move || if value.get() > 5 { <Big/> } else { <Small/> } }` 형태를 쓰면, 조건이 바뀔 때마다 매번 컴포넌트를 새로고침(리렌더링)하기 때문에 불필요한 연산이 발생
- 해결책 (`<Show/>`): 조건이 실제로 바뀌기 전까지는 기존 컴포넌트를 유지하고, 조건이 전환될 때만 한 번씩 렌더링하므로 무거운 컴포넌트나 UI 요소를 다룰 때 효율적

```rust
<Show
    when= move || { value.get() > 5 }
    fallback=|| view! { <Small/> }
>
    <Big/>
</Show>
```

#### 타입변환 (`.into_any()`)

- Rust는 정적 타이핑 언어이므로, <u>조건문의 각 분기가 서로 다른 HTML 태그(예: `<pre>`, `<p>`, `<textarea>`)를 반환하면 컴파일 에러가 발생한다.  이때 <u>각 분기의 결과에 `.into_any()`를 붙여주거나 `Either` enum을 사용</u>하면, 서로 다른 타입을 하나의 공통 타입(`AnyView`)으로 묶어 에러 없이 렌더링할 수 있다.</u>
- `Either`에 대해서는 각자 알아보자. 

```rust
view! {
    <main>
        {move || match is_odd() {
            true if value.get() == 1 => {
                // returns HtmlElement<Pre>
                view! { <pre>"One"</pre> }.into_any()
            },
            false if value.get() == 2 => {
                // returns HtmlElement<P>
                view! { <p>"Two"</p> }.into_any()
            }
            // returns HtmlElement<Textarea>
            _ => view! { <textarea>{value.get()}</textarea> }.into_any()
        }}
    </main>
}
```





---

### ▶  `<For>` 컴포넌트

```rust
let todos = RwSignal::new(vec![
        Todo {
            id: 1,
            title: "Render a keyed list".into(),
        },
        Todo {
            id: 2,
            title: "Delete one row without rebuilding the rest".into(),
        },
    ]);

view!{
   <ul class="list">
       <For
           each=move || todos.get()
           key=|todo| todo.id
           children=move |todo| {
               view! {
                   <li >
                       <span>>{todo.id}> " : " {todo.title}</span>
                   </li>
               }
           }
       />
   </ul>
}
```

#### let() 문법

데이터만 확인해보고 싶다면 ‘let(child)’ 문법을 사용할 수 있다. 

```rust
children=|child| view! { <p>{child.value}</p> }
// 이렇게 사용하거나 
// 아래와 같이 let 구문을 이용할 수 있다.
<For ..생략
let(child) />
    <p>{child.value}</p>
</For>
// 다음과 같이 구조 분해를 사용할 수도 있다. 
let(DatabaseEntiry {key, value} // DatabaseEntry struct
 
```

#### `<For />` 컴포넌트 사용시 주의 사항

Leptos의 <For/> 컴포넌트는 성능 최적화를 위해 "고유한 Key가 변경되었을 때만" 해당 행(Row)을 다시 렌더링(Rerender)하도록 설계되어 있다. 다음의 코드를 실행해보자. 자세한 내용은 [Iterating over More Complex Data with <For/>](https://book.leptos.dev/view/04b_iteration.html) 문서를 참고

```rust
#[component]
pub fn App() -> impl IntoView {
    // start with a set of three rows
    let (data, set_data) = signal(vec![
        DatabaseEntry {
            key: "foo".to_string(),
            value: 10,
        },
        DatabaseEntry {
            key: "bar".to_string(),
            value: 20,
        },
        DatabaseEntry {
            key: "baz".to_string(),
            value: 15,
        },
    ]);
    view! {
        // when we click, update each row,
        // doubling its value
        <button on:click=move |_| {
            set_data.update(|data| {
                for row in data {
                    row.value *= 2;
                }
            });
            // log the new value of the signal
            leptos::logging::log!("{:?}", data.get());
        }>
            "Update Values"
        </button>
        // iterate over the rows and display each value
        <For
            each=move || data.get()
            key=|state| state.key.clone()
            let(child)
        >
            <p>{child.value}</p>
        </For>
    }
}
```

- `signal`의 값 자체는 정상적으로 수정되고, 로그를 찍어보면 `value`가 2배로 바뀐 것이 출력됩니다.
- 하지만 화면(DOM)상에서는 **`<p>{child.value}</p>`로 렌더링된 값들이 전혀 바뀌지 않고 그대로 유지**됩니다. (즉, 화면이 갱신되지 않습니다.)


---

## ▶  결과

- Todo Component

```rust
#[derive(Clone)]
pub struct Todo {
    id: u64,
    title: String,
}

#[component]
pub fn TodoList() -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let todos = RwSignal::new(vec![
        Todo {
            id: 1,
            title: "Render a keyed list".into(),
        },
        Todo {
            id: 2,
            title: "Delete one row without rebuilding the rest".into(),
        },
    ]);

    let next_id = RwSignal::new(3_u64);

    let add_todo = move || {
        let title = draft.read().trim().to_string();
        if title.is_empty() {
            return;
        }
        let id = next_id.get();
        next_id.set(id + 1);
        todos.update(|items| items.push(Todo { id, title }));
        draft.set(String::new());
    };

    view! {
        <section class="panel">
            <h2>"TodoList - keyed <For/>"</h2>
            <form class="row" on:submit=move |event| {
                event.prevent_default();
                add_todo();
            }>
                <input
                    placeholder="New todo"
                    prop:value=draft
                    on:input:target=move |event| draft.set(event.target().value())
                />
                <button type="submit">"Add"</button>
            </form>
            <ul class="list">
                <For
                    each=move || todos.get()
                    key=|todo| todo.id
                    children=move |todo| {
                        let id = todo.id;
                        view! {
                            <li class="row between">
                                <span><code>{format!("#{}", todo.id)}</code> " " {todo.title}</span>
                                <button class="danger" on:click=move |_| {
                                    todos.update(|items| items.retain(|item| item.id != id));
                                }>"Delete"</button>
                            </li>
                        }
                    }
                />
            </ul>
        </section>
    }
}

```

- Login Gate 

```rust
#[component]
pub fn LoginGate() -> impl IntoView {
    let logged_in = RwSignal::new(false);
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());

    view! {
        <section class="panel">
            <h2>"LoginGate - <Show/>"</h2>
            <Show
                when=move || logged_in.get()
                fallback=move || view! {
                    <form class="stack" on:submit=move |event| {
                        event.prevent_default();
                        if email.read().contains('@') && password.read().len() >= 4 {
                            logged_in.set(true);
                        }
                    }>
                        <input
                            type="email"
                            placeholder="email"
                            prop:value=email
                            on:input:target=move |event| email.set(event.target().value())
                        />
                        <input
                            type="password"
                            placeholder="password"
                            prop:value=password
                            on:input:target=move |event| password.set(event.target().value())
                        />
                        <button type="submit">"Log in"</button>
                    </form>
                }
            >
                <div class="success">
                    <strong>"Welcome back."</strong>
                    <p>{move || format!("Signed in as {}", email.get())}</p>
                    <button on:click=move |_| logged_in.set(false)>"Log out"</button>
                </div>
            </Show>
        </section>
    }
}
```
---

## ▶  과제

- Tab panel
- User Card
- Safe Divider

## 과제 풀이

`b04-control-flow/src/components` 참고 
