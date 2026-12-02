# Form과 Event

## 목표

- Events: DOM의 기본 발생 이벤트를 방지하는 `event.prevent_default();` 사용법을 안다.
- Controlled inputs: 사용자가 입력한 겂이 on:input:target 에 반응하여 signal을 갱신하는 제어되는 흐름을 이해한다.
- Validation: 입력값이 submit 되기전에 유효성 검사를 수행할 줄 안다.

---

## 상황

- text input값에 실시간으로 반응하는 컴포넌트
    - 입력한 값의 문자 수를 캐치한다.
    - 입력한 값을 preview 영역에 보여준다.
- Login 입력값인 아이디, 패스워드를 submit 직전 유효성검사를 하는 컴포넌트
    - 아이디: `@` 문자를 포함해야한다.
    - 패스워드: 8개 이상의 문자를 입력해야다.
    - 유효성 검사를 통과하지 않으면 각 입력폼 하단에 에러메시지를 표시한다.
    - 유효성 검사를 통과하면 로그인 버튼 하단에 성공했음을 표시한다. 

## 힌트

```css
/* css가 필요하다면 다음을 활용하십시오.  */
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

## 결과

- Controlled Test Input

```rust
#[component]
pub fn LiveTextInput() -> impl IntoView {
    let text = RwSignal::new(String::new());
    let chars = Memo::new(move |_| text.read().chars().count());

    view! {
        <section class="panel">
            <h2>"Controlled Text Input"</h2>
            <input
                placeholder="Type a preview"
                prop:value=text
                on:input:target=move |event| text.set(event.target().value())
            />
            <p>"Characters: " <strong>{chars}</strong></p>
            <p class="preview">{move || if text.read().is_empty() { "Preview appears here".into() } else { text.get() }}</p>
        </section>
    }
}
```

- Login Validation

```rust

#[component]
pub fn LoginForm() -> impl IntoView {
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let email_error = RwSignal::new(String::new());
    let password_error = RwSignal::new(String::new());
    let success = RwSignal::new(String::new());

    view! {
        <section class="panel">
            <h2>"Login Validation"</h2>
            <form class="stack" on:submit=move |event| {
                event.prevent_default();
                email_error.set(String::new());
                password_error.set(String::new());
                success.set(String::new());

                let mut valid = true;
                if !email.read().contains('@') {
                    email_error.set("Email must contain @".into());
                    valid = false;
                }
                if password.read().len() < 8 {
                    password_error.set("Password must be at least 8 characters".into());
                    valid = false;
                }
                if valid {
                    success.set(format!("Logged in as {}", email.get()));
                }
            }>
                <label>"Email" <input prop:value=email on:input:target=move |event| email.set(event.target().value())/></label>
                <small class="error-text">{email_error}</small>
                <label>"Password" <input type="password" prop:value=password on:input:target=move |event| password.set(event.target().value())/></label>
                <small class="error-text">{password_error}</small>
                <button type="submit">"Log in"</button>
            </form>
            <p class="success-text">{success}</p>
        </section>
    }
}
```

---

## 과제

- 옵션을 선택하는 환경설정 컴포넌트: Preferences
- 단계별 진행되는 컴포넌트: Multi-step Form
- NodeRef를 활용한 검색 컴포넌트: Uncontrolled Search with NodeRef

## 과제 풀이

`b05-form-event/src/components` 참고