# Form과 Event

## 목표

- Controlled Inputs: 제어되는 입력과 제어되지 않는 입력의 차이를 이해한다.
- `bind:`를 사용하여 제어입력을 단순화 할 수 있다.

---

## 상황

- 옵션을 선택하는 환경설정 컴포넌트: Preferences
- 단계별 진행되는 컴포넌트: Multi-step Form

## 힌트

### css

다음의 style을 사용하십시오.

```css
body { margin: 0; font-family: system-ui, sans-serif; background: #f8fafc; color: #17202a; }
main { max-width: 900px; margin: 0 auto; padding: 32px 16px; }
.panel { background: white; border: 1px solid #d9dee8; border-radius: 8px; padding: 18px; margin: 14px 0; }
.stack { display: grid; gap: 10px; max-width: 430px; }
.row { display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }
.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 16px; }
input, button, select, textarea { font: inherit; padding: 8px 10px; border-radius: 6px; border: 1px solid #b9c1d0; }
button { background: #1f6feb; color: white; cursor: pointer; border-color: #1f6feb; }
label { display: grid; gap: 4px; margin: 4px 0; }
fieldset label { display: block; }
.preview, .summary { background: #f8fafc; border-radius: 6px; padding: 10px; }
.error-text { color: #b91c1c; min-height: 1rem; }
.success-text { color: #047857; font-weight: 600; }
.progress { height: 10px; background: #e5e7eb; border-radius: 999px; overflow: hidden; margin-bottom: 12px; }
.progress div { height: 100%; background: #1f6feb; transition: width 0.2s ease; }
```

### Preferences

```html
<section class="panel">
    <h2>Preferences</h2>
    <div class="grid">
        <fieldset>
            <legend>Notifications</legend>
            <label><input type="checkbox" checked/>Email</label>
            <label><input type="checkbox" />SMS</label>
            <label><input type="checkbox" />Product updates</label>
        </fieldset>
        <fieldset>
            <legend>Density</legend>
            <label><input type="radio" name="density" value="compact" />compact</label>
            <label><input type="radio" name="density" value="comfortable" />comfortable</label>
            <label><input type="radio" name="density" value="spacious" />spacious</label>
        </fieldset>
        <label>
            Timezone
            <select>
                <option value="UTC">UTC</option>
                <option value="Asia/Kolkata">Asia/Kolkata</option>
                <option value="America/New_York">America/New_York</option>
            </select>
        </label>
    </div>
    <div class="summary">
        Email: {}, SMS: {}, Product: {}, Density: {}, Timezone: {}
    </div>
</section>

```


### Multi-step

```html
<!-- section -->
<section class="panel">
    <h2>"Multi-step Form"</h2>
    <div class="progress"><div style="width:{progress}"></div></div>

    <!-- 여기에 스텝 stack 표시 -->

</section>

<!-- step1 view --> 
<div class="stack">
    <input placeholder="Name" />
    <input placeholder="Email"/>
    <button>Next</button>
</div>

<!-- step2 view --> 
<div class="stack">
    <input type="password" placeholder="Password" />
    <input type="password" placeholder="Confirm password" /> 
    <div class="row"><button>Back</button><button>Review</button></div>
</div>

<!-- final summary view --> 
<div class="stack">
    <p>Name: {} | Email: {}</p>
    <p>Passwords match</p> <!-- 패스워드 미매치시 "Passwords do not match"--> 
    <div class="row">
        <button>Back</button>
        <button>Submit</button>
    </div>
    <p class="success-text">Submitted</p> <!-- Submit 버튼 클릭후 나타나야함.-->
</div>
```


---

### 제어되는 입력과 제어되지 않는 입력

|구분|	제어되는 입력 (Controlled)	|제어되지 않는 입력 (Uncontrolled)|
|---|---|---|
|상태 관리 주체	| 프레임워크 (시그널/상태 변수)	|웹 브라우저 (DOM 내부)|
|값이 업데이트되는 시점	|사용자가 입력할 때마다 (매 순간)	|폼 제출 등 특정 이벤트가 발생할 때|
|접근 방법	|이벤트와 prop:value 속성	|NodeRef 등을 통한 DOM 엘리먼트 참조|
|주요 용도	|실시간 유효성 검사, 입력 제한 등	|단순 폼 제출, 전통적인 HTML 방식의 폼 처리|

### `bind:`를 사용하여 제어입력 단순화 하기

- 제어되는 입력을 만들 때 매번 `on:input:target`으로 이벤트를 잡아 시그널을 갱신하고, `prop:value`로 상태를 다시 주입하는 코드는 다소 번거롭고 보일러플레이트(반복 코드)를 유발합니다.
- Leptos가 제공하는 `bind:` 문법은 이 두 가지 동작을 자동으로 처리해 줍니다. 내부적으로 이벤트 리스너 생성과 동적 프로퍼티 바인딩을 알아서 수행하므로 코드가 대폭 줄어듭니다.

#### 텍스트 입력 (Signal 튜플 형태) 

```rust
let (name, set_name) = signal("Controlled".to_string());
// ...
<input type="text" bind:value=(name, set_name) />
```

#### 이메일 입력 (RwSignal 형태)

```rust
let email = RwSignal::new("".to_string());
// ...
<input type="email" bind:value=email />
```

#### 체크박스 (bind:checked)

```rust
let spam_me = RwSignal::new(true);
// ...
<input type="checkbox" bind:checked=spam_me />
```

#### 라디오 버튼 그룹 (bind:group)

```rust
let favorite_color = RwSignal::new("red".to_string());
// ...
<input type="radio" name="color" value="red" bind:group=favorite_color />
```

### 제어되지 않는 입력

- **브라우저가 상태를 관리**: 프레임워크(Leptos)가 사용자의 타이핑을 매 글자마다 실시간으로 추적·동기화하지 않습니다. 대신 입력창의 상태는 웹 브라우저가 직접 들고 관리하게 둡니다.
- **필요할 때만 값 가져오기**: 사용자가 타이핑하는 동안에는 프레임워크가 개입하지 않다가, 폼이 제출(`submit`)되는 시점처럼 특정 순간에만 입력된 값을 빼내어 사용합니다.

#### 제어되지 않는 입력의 특징

- NodeRef를 통한 DOM 참조

```rust
let input_element: NodeRef<Input> = NodeRef::new();
```

- 초기값 설정 (value=name): 제어되는 입력에서는 `prop:value`를 썼지만, 여기서는 일반 `value=name` 속성을 사용합니다.
- 제출 이벤트에서 값 추출 (on_submit)

```rust
let on_submit = move |ev: SubmitEvent| {
    ev.prevent_default(); // 페이지가 새로고침되는 기본 동작을 막음

    let value = input_element.get()
        .expect("<input> to exist")
        .value(); // 브라우저에 입력된 현재 값을 가져옴

    set_name.set(value);
};
```

### 특이케이스: textarea
- 특이점: 일반 `<input>`은 `value` 속성(Attribute)을 가지지만, `<textarea>`는 HTML 표준상 `value` 속성을 지원하지 않습니다. 대신 태그 내부의 자식 노드(텍스트)로 초기값을 받습니다.
- 해결 방법 (서버 렌더링 및 브라우저 제어 모두 만족):
    - 초기값을 화면에 띄우기 위해 태그 사이에 `{some_value}`를 자식 노드로 넣어줍니다.
    - 브라우저에서 사용자가 타이핑하며 값을 바꿀 수 있도록 `prop:value=move || some_value.get()`과 `on:input:target` 이벤트를 함께 사용합니다.

```rust
view! {
    <textarea
        prop:value= move || some_value.get()
        on:input:target= move |ev| some_value.set(ev.target().value())
    >
        {some_value}
    </textarea>
}
```

### 특이케이스: select
- 특이점: `<select>` 요소는 자기 자신에게 `value` 프로퍼티를 가지고 있으며, 이 값을 지정하면 내부에 있는 여러 `<option>` 중 일치하는 값을 가진 옵션이 자동으로 선택(Selected)됩니다.
- 해결 방법:
    - 사용자가 드롭다운에서 항목을 고를 때 발생하는 `on:change` 이벤트를 잡아 시그널 값을 업데이트합니다.
    - 이때 선택된 값의 현재 상태를 동기화하기 위해 `<select>` 태그에 `prop:value`를 연결해 줍니다.

```rust
let (value, set_value) = signal(0_i32);
view! {
  <select
    on:change:target= move |ev| {
      // 선택된 문자열 값을 숫자로 변환하여 시그널에 저장
      set_value.set(ev.target().value().parse().unwrap());
    }
    // 현재 시그널 값과 <select>의 value 프로퍼티를 동기화
    prop:value= move || value.get().to_string()
  >
    <option value="0">"0"</option>
    <option value="1">"1"</option>
    <option value="2">"2"</option>
  </select>

  // 버튼을 누를 때마다 값이 0 -> 1 -> 2 -> 0 으로 순환하며 드롭다운 선택도 바뀜
  <button on:click= move |_| set_value.update(|n| {
    if *n == 2 { *n = 0; } else { *n += 1; }
  })> "Next Option" </button>
}
```

---

### 체크박스 그룹이 2개 이상일때

```rust
use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
struct CheckOption {
    id: &'static str,
    label: &'static str,
    checked: bool,
}

#[component]
pub fn TwoCheckboxGroupsExample() -> impl IntoView {
    // 그룹 1: 알림 설정
    let notifications = RwSignal::new(vec![
        CheckOption { id: "email", label: "이메일 알림", checked: true },
        CheckOption { id: "push", label: "푸시 알림", checked: false },
        CheckOption { id: "sms", label: "SMS 알림", checked: false },
    ]);

    // 그룹 2: 관심 분야
    let interests = RwSignal::new(vec![
        CheckOption { id: "rust", label: "Rust", checked: true },
        CheckOption { id: "leptos", label: "Leptos", checked: true },
        CheckOption { id: "wasm", label: "WebAssembly", checked: false },
    ]);

    // 선택된 라벨 목록을 파생하는 헬퍼 클로저
    let selected_notifications = move || {
        notifications
            .get()
            .into_iter()
            .filter(|item| item.checked)
            .map(|item| item.label)
            .collect::<Vec<_>>()
    };

    let selected_interests = move || {
        interests
            .get()
            .into_iter()
            .filter(|item| item.checked)
            .map(|item| item.label)
            .collect::<Vec<_>>()
    };

    view! {
        <div class="groups">
            <fieldset>
                <legend>"그룹 1: 알림 설정"</legend>
                <For
                    each=move || notifications.get()
                    key=|item| item.id
                    children=move |item| {
                        let id = item.id;
                        let is_checked = Signal::derive(move || {
                            notifications
                                .get()
                                .into_iter()
                                .find(|x| x.id == id)
                                .map(|x| x.checked)
                                .unwrap_or(false)
                        });

                        view! {
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=is_checked
                                    on:change=move |ev| {
                                        let next_val = event_target_checked(&ev);
                                        notifications.update(|list| {
                                            if let Some(target) = list.iter_mut().find(|x| x.id == id) {
                                                target.checked = next_val;
                                            }
                                        });
                                    }
                                />
                                {item.label}
                            </label>
                        }
                    }
                />
            </fieldset>

            <fieldset>
                <legend>"그룹 2: 관심 분야"</legend>
                <For
                    each=move || interests.get()
                    key=|item| item.id
                    children=move |item| {
                        let id = item.id;
                        let is_checked = Signal::derive(move || {
                            interests
                                .get()
                                .into_iter()
                                .find(|x| x.id == id)
                                .map(|x| x.checked)
                                .unwrap_or(false)
                        });

                        view! {
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=is_checked
                                    on:change=move |ev| {
                                        let next_val = event_target_checked(&ev);
                                        interests.update(|list| {
                                            if let Some(target) = list.iter_mut().find(|x| x.id == id) {
                                                target.checked = next_val;
                                            }
                                        });
                                    }
                                />
                                {item.label}
                            </label>
                        }
                    }
                />
            </fieldset>
        </div>

        <p>"선택된 알림: " {move || selected_notifications().join(", ")}</p>
        <p>"선택된 관심 분야: " {move || selected_interests().join(", ")}</p>
    }
}
```

---

### `<select multiple>`

```rust
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlSelectElement;

#[component]
pub fn MultiSelectExample() -> impl IntoView {
    let options = vec![
        ("rust", "Rust"),
        ("leptos", "Leptos"),
        ("wasm", "WebAssembly"),
        ("actix", "Actix Web"),
    ];

    // 선택된 value 목록을 보관하는 시그널
    let selected = RwSignal::new(vec!["rust".to_string(), "leptos".to_string()]);

    let on_change = move |ev| {
        let select = event_target::<HtmlSelectElement>(&ev);
        let html_options = select.selected_options();
        let mut next = Vec::with_capacity(html_options.length() as usize);

        for i in 0..html_options.length() {
            if let Some(el) = html_options.item(i)
                && let Ok(opt) = el.dyn_into::<web_sys::HtmlOptionElement>()
            {
                next.push(opt.value());
            }
        }

        selected.set(next);
    };

    view! {
        <label for="tech-stack">"관심 기술 스택 (Ctrl/Cmd 또는 Shift로 다중 선택)"</label>
        <br />
        <select
            id="tech-stack"
            multiple=true
            size=4
            on:change=on_change
        >
            {options
                .into_iter()
                .map(|(val, label)| {
                    let is_selected = move || selected.get().iter().any(|v| v == val);
                    view! {
                        <option value=val prop:selected=is_selected>
                            {label}
                        </option>
                    }
                })
                .collect::<Vec<_>>()}
        </select>

        <p>"선택된 항목: " {move || selected.get().join(", ")}</p>
        <button on:click=move |_| selected.set(Vec::new())>
            "선택 해제"
        </button>
    }
}
```

---

## 결과

- Preferences

```rust
#[component]
pub fn PreferenceForm() -> impl IntoView {
    let email = RwSignal::new(true);
    let sms = RwSignal::new(false);
    let product = RwSignal::new(true);
    let density = RwSignal::new("comfortable".to_string());
    let timezone = RwSignal::new("UTC".to_string());

    view! {
        <section class="panel">
            <h2>"Preferences"</h2>
            <div class="grid">
                <fieldset>
                    <legend>"Notifications"</legend>
                    <label><input type="checkbox" prop:checked=email on:change:target=move |event| email.set(event.target().checked())/>" Email"</label>
                    <label><input type="checkbox" prop:checked=sms on:change:target=move |event| sms.set(event.target().checked())/>" SMS"</label>
                    <label><input type="checkbox" prop:checked=product on:change:target=move |event| product.set(event.target().checked())/>" Product updates"</label>
                </fieldset>
                <fieldset>
                    <legend>"Density"</legend>
                    {["compact", "comfortable", "spacious"].into_iter().map(|choice| view! {
                        <label>
                            <input
                                type="radio"
                                name="density"
                                value=choice
                                prop:checked=move || density.get() == choice
                                on:change=move |_| density.set(choice.to_string())
                            />
                            {format!(" {choice}")}
                        </label>
                    }).collect_view()}
                </fieldset>
                <label>
                    "Timezone"
                    <select prop:value=timezone on:change:target=move |event| timezone.set(event.target().value())>
                        <option value="UTC">"UTC"</option>
                        <option value="Asia/Kolkata">"Asia/Kolkata"</option>
                        <option value="America/New_York">"America/New_York"</option>
                    </select>
                </label>
            </div>
            <div class="summary">
                {move || format!(
                    "Email: {}, SMS: {}, Product: {}, Density: {}, Timezone: {}",
                    email.get(),
                    sms.get(),
                    product.get(),
                    density.get(),
                    timezone.get()
                )}
            </div>
        </section>
    }
}
```

- Multi-step Form

```rust
#[component]
pub fn MultiStepForm() -> impl IntoView {
    let step = RwSignal::new(1_u8);
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let confirm = RwSignal::new(String::new());
    let submitted = RwSignal::new(false);
    let progress = move || format!("{}%", (step.get() as u32 - 1) * 50);

    view! {
        <section class="panel">
            <h2>"Multi-step Form"</h2>
            <div class="progress"><div style:width=progress></div></div>
            {move || if step.get() == 1 {
                view! {
                    <div class="stack">
                        <input placeholder="Name" prop:value=name on:input:target=move |event| name.set(event.target().value())/>
                        <input placeholder="Email" prop:value=email on:input:target=move |event| email.set(event.target().value())/>
                        <button on:click=move |_| step.set(2)>"Next"</button>
                    </div>
                }.into_any()
            } else if step.get() == 2 {
                view! {
                    <div class="stack">
                        <input type="password" placeholder="Password" prop:value=password on:input:target=move |event| password.set(event.target().value())/>
                        <input type="password" placeholder="Confirm password" prop:value=confirm on:input:target=move |event| confirm.set(event.target().value())/>
                        <div class="row"><button on:click=move |_| step.set(1)>"Back"</button><button on:click=move |_| step.set(3)>"Review"</button></div>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="stack">
                        <p>{move || format!("Name: {} | Email: {}", name.get(), email.get())}</p>
                        <p>{move || if password.get() == confirm.get() { "Passwords match" } else { "Passwords do not match" }}</p>
                        <div class="row">
                            <button on:click=move |_| step.set(2)>"Back"</button>
                            <button on:click=move |_| submitted.set(true)>"Submit"</button>
                        </div>
                        <p class="success-text">{move || submitted.get().then_some("Submitted")}</p>
                    </div>
                }.into_any()
            }}
        </section>
    }
}
```

---

## 과제

- NodeRef를 활용한 검색 컴포넌트: Uncontrolled Search with NodeRef

## 과제 풀이

`b05-form-event/src/components` 참고