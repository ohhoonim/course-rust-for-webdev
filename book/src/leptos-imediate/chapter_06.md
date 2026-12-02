# Async와 Resource

## 목표

- Resources: 비동기 데이터를 불러오는 동안 None(로딩 중)을 반환하다가, 데이터 로딩이 끝나면 Some(T)으로 변환되면서 시그널처럼 반응적으로 UI를 업데이트 할 수 있다.
- Suspense: 복잡한 match 분기 문을 직접 작성하지않고 로딩이 끝나면 자식뷰를 자동으로 렌더링해주는 `<Suspense />`를 사용할 줄 안다.
- Transition: 처음 페이지가 로드될 때만 fallback 화면을 보여주고, 그 이후에 데이터가 다시 로딩될 때는 이전 데이터를 계속 보여주면서 백그라운드에서 새 데이터를 불러올 수 있다.

---

## 상황

- 다음의 백엔드 데이터를 호출하는 Post 목록 페이지 
  - https://jsonplaceholder.typicode.com/posts?_limit=5
  - 데이터가 로딩중일때에는 skeleton 컴포넌트를 보여준다.

---

## 힌트

### 의존성 추가

```bash
$ cargo add gloo-net
$ cargo add serde --features derive
```

### Post 모델

```rust
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Post {
    pub id: u32,
    pub title: String,
    pub body: String,
}

pub async fn fetch_posts() -> Result<Vec<Post>, String> {
    Request::get("https://jsonplaceholder.typicode.com/posts?_limit=5")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .json::<Vec<Post>>()
        .await
        .map_err(|error| error.to_string())
}

pub async fn fetch_maybe_bad(use_bad_url: bool) -> Result<String, String> {
    let url = if use_bad_url {
        "https://jsonplaceholder.typicode.invalid/posts"
    } else {
        "https://jsonplaceholder.typicode.com/posts/1"
    };

    Request::get(url)
        .send()
        .await
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())
}

```

### User 모델

```rust

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct User {
    pub id: u32,
    pub name: String,
    pub email: String,
}

pub async fn fetch_users(query: String) -> Result<Vec<User>, String> {
    let mut users = Request::get("https://jsonplaceholder.typicode.com/users")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .json::<Vec<User>>()
        .await
        .map_err(|error| error.to_string())?;

    let query = query.trim().to_lowercase();
    if !query.is_empty() {
        users.retain(|user| {
            user.name.to_lowercase().contains(&query) || user.email.to_lowercase().contains(&query)
        });
    }
    Ok(users)
}
```

---

### Lepto에서의 비동기 처리

복잡한 반응형 프리미티브가 불필요한 상황에서는 Leptos에서 지원하는 spawn_local을 사용하여 작업을 실행하고 시그널(signal)을 업데이트하는 방식을 조합해 사용하는 것을 권장한다. 그 외에는 `<Suspense />`, `Resource` 등 반응형 프리미티브를 사용하면 된다. [Working with async](https://book.leptos.dev/async/index.html) 참고.


###  두 종류의 Resource

- `LocalResource` (클라이언트 전용):
    - `!Send` 타입의 브라우저 API 등 오직 브라우저 환경에서만 실행해야 하는 비동기 작업에 사용합니다.
    - 인자로 Future를 반환하는 '페처(Fetcher) 함수' 하나만 받습니다.
- `Resource` (서버 렌더링/SSR 기본값):
    - 서버 사이드 렌더링(SSR)을 할 때 주로 사용합니다.
    - 두 개의 함수(소스 함수 + 페처 함수)를 인자로 받습니다.
        1. 소스 함수: 의존하는 데이터(시그널 등)를 감지합니다. 이 값은 추적되지만, 페처 함수 안의 시그널은 추적되지 않습니다.
        2. 페처 함수: 소스에서 가져온 값을 받아 Future(데이터 로딩 작업)를 실행합니다.

```rust
#[component]
pub fn PostList() -> impl IntoView {
    let posts = LocalResource::new(fetch_posts);

    view! {
        <Suspense fallback=Skeleton>
            {move || posts.get().map(|result| match result {
                Ok(posts) => view! {
                    <div>
                        {posts.into_iter().map(|post| view! {
                            <article>
                                <strong>{format!("Post {}", post.id)}</strong>
                                <h3>{post.title}</h3>
                                <p>{post.body}</p>
                            </article>
                        }).collect_view()}
                    </div>
                }.into_any(),
                Err(error) => view! { <p class="error">{error}</p> }.into_any(),
            })}
        </Suspense>
    }
}
```

### `<Suspense />` 컴포넌트

복잡한 match 분기 문을 직접 작성할 필요가 없어집니다. 컴포넌트 안에서 리소스(데이터)를 읽기만 하면, Leptos가 알아서 데이터가 로딩 중일 때는 fallback 속성에 지정한 로딩 화면을 보여주고, 로딩이 끝나면 자식 뷰를 렌더링해 줍니다.

`<Await />` 컴포넌트도 있으니 관련 내용 참고. =>  [Await](https://book.leptos.dev/async/11_suspense.html#await)


### `<Transition/>` 컴포넌트

`<Suspense />`를 사용하면 데이터가 바뀔 때마다 화면이 매번 fallback(로딩 메시지)으로 바뀌면서 깜빡이는 현상이 발생합니다. `<Transition />` 은 데이터가 다시 로딩되는 동안에는 기존 데이터를 계속 보여줍니다.

```rust
#[component]
pub fn UserSearch() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let users = LocalResource::new(move || fetch_users(query.get()));

    view! {
        <section class="panel">
            <input
                placeholder="Search by name or email"
                prop:value=query
                on:input:target=move |event| query.set(event.target().value())
            />
            <Transition fallback=|| view! { <p>"Searching..."</p> }>
                {move || users.get().map(|result| match result {
                    Ok(users) => view! {
                        <ul class="cards">
                            {users.into_iter().map(|user| view! {
                                <li>
                                    <strong>{format!("{}: {}", user.id, user.name)}</strong>
                                    <span>{format!(" - {}", user.email)}</span>
                                </li>
                            }).collect_view()}
                        </ul>
                    }.into_any(),
                    Err(error) => view! { <p class="error">{error}</p> }.into_any(),
                })}
            </Transition>
        </section>
    }
}
```


### Action

데이터를 로드할 때와 달리 update 등 특정 동작에 응답하여 비동기 함수를 실행하려는 경우에는 Action을 사용하는 것이 좋다. 참고 => [Mutating Data with Actions](https://book.leptos.dev/async/13_actions.html#mutating-data-with-actions)



---

## 결과

```rust

#[component]
fn Skeleton() -> impl IntoView {
    view! {
        <div class="skeletons">
            <div></div><div></div><div></div>
        </div>
    }
}

#[component]
pub fn PostList() -> impl IntoView {
    let posts = LocalResource::new(fetch_posts);
    let refresh_count = RwSignal::new(0_u32);

    Effect::new(move |_| {
        if matches!(posts.get(), Some(Ok(_))) {
            refresh_count.update(|count| *count += 1);
        }
    });

    view! {
        <section class="panel">
            <h2>"PostList - Resource + Suspense"</h2>
            <div class="row">
                <button on:click=move |_| posts.refetch()>"Refetch posts"</button>
                <span>{move || format!("successful refreshes: {}", refresh_count.get())}</span>
            </div>
            <Suspense fallback=Skeleton>
                {move || posts.get().map(|result| match result {
                    Ok(posts) => view! {
                        <div class="cards">
                            {posts.into_iter().map(|post| view! {
                                <article>
                                    <strong>{format!("Post {}", post.id)}</strong>
                                    <h3>{post.title}</h3>
                                    <p>{post.body}</p>
                                </article>
                            }).collect_view()}
                        </div>
                    }.into_any(),
                    Err(error) => view! { <p class="error">{error}</p> }.into_any(),
                })}
            </Suspense>
        </section>
    }
}
```


---

## 과제

- 검색되는 동안 사용자 목록이 유지되는 User search 컴포넌트
- 잘못된 api를호출하면 에러내용을 보여주는 Error resource 컴포넌트 

## 과제 풀이

`b07-async-resource/src/components` 에 있는 샘플 소스 참고
