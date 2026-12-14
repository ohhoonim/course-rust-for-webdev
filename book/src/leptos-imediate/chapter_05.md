# Routing

## 목표

- URL이 애플리케이션의 상태를 주도한다는 Leptos 라우터의 기본 철학을 이해한다.
- 레이아웃으로서의 중첩 경로를 사용할 수 있다.  
- URL 데이터를 다루는 use_params_map과 use_params 를 사용 할 수 있다.

---

## 상황

- URL 경로를 이용한 Routtes, Route 컴포넌트 구성 
  - "/": HomePage
    - 대시보드로 이동하는 button 이 있다.(use_navigate())
  - "/about": AboutPage
  - "/users": UserListPage
    - User 목록을 보여주고 목록을 클릭하면 상세정보를 보여준다.
  - "/users/:id": UserDetailPage
    - `:id` 는 `use_params_map()`를 사용하여 가져온다. 
    - 목록으로 돌아가는 back 링크가 있다. (`<A />` 사용)
  - "/dashbord": DashbordLayout
    - "": DashboardHome
    - "/settings": DashboardSettings
      - Dashboard의 하위 메뉴이다.
  - 경로없음: NotFoundPage
- `<A>`를 사용한 `<NavBar/>` 컴포넌트 

---

## 힌트

```sh
# 의존성 추가
$ cargo add leptos_router
```

```rust
// User struct
#[derive(Clone)]
pub struct User {
    pub id: u32,
    pub name: &'static str,
    pub role: &'static str,
}
// User sample datass

fn users() -> Vec<User> {
    vec![
        User {
            id: 1,
            name: "Ada Lovelace",
            role: "Compiler pioneer",
        },
        User {
            id: 2,
            name: "Grace Hopper",
            role: "Debugger",
        },
        User {
            id: 3,
            name: "Barbara Liskov",
            role: "Type systems",
        },
        User {
            id: 4,
            name: "Graydon Hoare",
            role: "Rust creator",
        },
        User {
            id: 5,
            name: "Carol Nichols",
            role: "Rust educator",
        },
    ]
}


// Navbar 컴포넌트
#[component]
pub fn NavBar() -> impl IntoView {
    view! {
        <nav>
            <A href="/" exact=true>"Home"</A>
            <A href="/about">"About"</A>
            <A href="/users">"Users"</A>
            <A href="/dashboard">"Dashboard"</A>
            <A href="/dashboard/settings">"Settings"</A>
            <A href="/contact">"Contact"</A>
        </nav>
    }
}

```

```css
/* a 태그에 대한 스타일 */
nav { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 16px; }
a { color: #1f6feb; text-decoration: none; }
nav a, aside a { padding: 8px 10px; border-radius: 6px; background: #e5e7eb; color: #111827; }
a[aria-current="page"] { background: #1f6feb; color: white; }
/* dashbord */
panel { background: white; border: 1px solid #d9dee8; border-radius: 8px; padding: 18px; margin: 14px 0; }
.dashboard { display: grid; grid-template-columns: minmax(160px, 220px) 1fr; gap: 18px; }
.dashboard-body { border-left: 1px solid #e5e7eb; padding-left: 18px; }
aside { display: grid; align-content: start; gap: 8px; }
```

### Pages

```rust

#[component]
pub fn DashboardSettings() -> impl IntoView {
    view! {
        <h2>Dashboard Settings</h2>
    }
}
#[component]
pub fn DashboardHome() -> impl IntoView {
    view! {
        <h2>Dashboard Home</h2>
    }
}
#[component]
pub fn DashboardLayout() -> impl IntoView {
    view! {
        <section class="panel dashboard">
            <aside>
                <h2>"Dashboard"</h2>
                <A href="/dashboard" exact=true>"Overview"</A>
                <A href="/dashboard/settings">"Settings"</A>
            </aside>
            <div class="dashboard-body">
                <Outlet/>
            </div>
        </section>
    }
}
#[component]
pub fn UserDetailPage() -> impl IntoView {
    view! {
        <h2>User Detail page</h2>
    }
}

#[component]
pub fn UserListPage() -> impl IntoView {
    view! {
        <h2>User List Page</h2>
    }
}

#[component]
pub fn ContactPage() -> impl IntoView {
    view! {
        <h2>Contact page</h2>
    }
}

#[component]
pub fn AboutPage() -> impl IntoView {
    view! {
        <h2>About page</h2>
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <h2>Home page</h2>
    }
}

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <h2>Not Found</h2>
    }
}
```

---

### `<Routes>`와 `<Route>`

1. `<Router/>`: 앱 최상단(Root)에 위치하여 전역 라우팅 동작을 제공합니다. (앱 전체에 1개만 존재해야 함)
2. `<Routes/>`: 매칭된 라우트의 뷰가 렌더링될 위치를 지정합니다. (네비게이션 바 등 공통 UI는 바깥에 둘 수 있음)
3. `<Route/>`: 경로(`path`)와 렌더링할 뷰 컴포넌트(`view`)를 정의합니다. path에는 `path!` 매크로를 사용합니다.

```rust
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            // <nav> 같은 공통 요소는 <Routes> 바깥에 두어 모든 페이지에 고정되게 합니다.
            <nav>
                <a href="/">"Home"</a>
                <a href="/users">"Users"</a>
            </nav>

            <main>
                // 매칭된 라우트가 렌더링될 자리입니다.
                // 일치하는 라우트가 없을 경우 fallback이 실행됩니다.
                <Routes fallback=|| "Not found.">
                    <Route path=path!("/") view=Home/>
                    <Route path=path!("/users") view=Users/>
                    <Route path=path!("/users/:id") view=UserProfile/>
                    <Route path=path!("/*any") view=|| view! { <h1>"Not Found"</h1> }/>
                </Routes>
            </main>
        </Router>
    }
}
```

### use_navigate()

```rust
#[component]
pub fn HomePage() -> impl IntoView {
    let navigate = use_navigate();
    view! {
        <section class="panel">
            <h2>"Home"</h2>
            <p>"This page demonstrates client-side navigation with the Leptos 0.8 router."</p>
            <button on:click=move |_| navigate("/dashboard", Default::default())>
                "Go to Dashboard"
            </button>
        </section>
    }
}
```
두번째 인자로 `NavigateOptions` 를 활용할 수 있다.

```rust
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

#[component]
pub fn SettingsActions() -> impl IntoView {
    let navigate = use_navigate();

    let go_replace = {
        let navigate = navigate.clone();
        move |_| {
            // 현재 히스토리 항목을 대체 (뒤로 가기 시 현재 화면을 건너뜀)
            navigate(
                "/home",
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        }
    };

    let go_relative = move |_| {
        // 현재 라우트 기준으로 상대 경로 이동
        navigate(
            "profile",
            NavigateOptions {
                resolve: true,
                scroll: false,
                ..Default::default()
            },
        );
    };

    view! {
        <div>
            <button on:click=go_replace>"홈으로 이동 (히스토리 대체)"</button>
            <button on:click=go_relative>"프로필로 이동 (상대 경로)"</button>
        </div>
    }
}
```

### `<ParentRoute>`

`<ParentRoute />` 를 사용하면 중첩된 라우팅을 구현할 수 있다. 중첩 경로는 단순히 코드를 줄이기 위한 단축키가 아니라, "여러 컴포넌트를 화면에 동시에(나란히) 렌더링하기 위한 레이아웃 방식"입니다.

```rust
<Routes fallback=|| "Not found.">
  <Route path=path!("/") view=Home/>
  <ParentRoute path=path!("/users") view=Users>
    <Route path=path!(":id") view=UserProfile/>
  </ParentRoute>
  <Route path=path!("/*any") view=|| view! { <h1>"Not Found"</h1> }/>
</Routes>
```

### `<Outlet />` 컴포넌트 
부모 컴포넌트 내부에서 "중첩된 자식 라우트의 뷰가 렌더링될 위치"를 지정해 주는 컴포넌트입니다. 반드시 있어야한다.

```rust
#[component]
fn ContactList() -> impl IntoView {
    view! {
        <div style="display: flex">
            // 1. 부모 영역 (연락처 목록 등)
            <p>"Contact List"</p>
            // 2. 자식 라우트가 렌더링될 자리 (필수!)
            <Outlet/>
        </div>
    }
}
```

### 라우트 리팩토링  
모든 라우트 설정을 하나의 거대한 파일에 작성하지 않고, 자식 라우트 그룹을 별도의 컴포넌트로 분리하여 모듈화할 수 있습니다. 
`#[component(transparent)]` 를 사용하여 일반 컴포넌트처럼 화면에 렌더링될 UI(View)를 반환하는 것이 아니라, **라우트 설정 데이터 구조체**를 그대로 반환하도록 지정합니다.

```rust
#[component]
pub fn App() -> impl IntoView {
    view! {
      <Router>
        <Routes fallback=|| "Not found.">
          <ParentRoute path=path!("/contacts") view=ContactList>
            // 별도로 분리한 라우트 컴포넌트를 조합
            <ContactInfoRoutes/>
          </ParentRoute>
        </Routes>
      </Router>
    }
}

#[component(transparent)]
fn ContactInfoRoutes() -> impl MatchNestedRoutes + Clone {
    view! {
      <ParentRoute path=path!(":id") view=ContactInfo>
        <Route path=path!("") view=EmailAndPhone/>
        <Route path=path!("address") view=Address/>
      </ParentRoute>
    }
    .into_inner()
    .into_any_nested_route()
}
```

### 라우트 스플릿팅 (아키텍처와 WASM 최적화)

```rust
use leptos::prelude::*;
use leptos_router::{lazy_route, LazyRoute};

// todo model

#[derive(Debug, Clone)]
pub struct Todo {
    pub id: u32,
    pub title: String,
}

impl Todo {
    pub fn init_todos() -> Vec<Todo> {
        vec![
            Todo {
                id: 1,
                title: "Rust 공부하기".to_string(),
            },
            Todo {
                id: 2,
                title: "Leptos 공부하기".to_string(),
            },
        ]
    }
}

// todo management

#[derive(Clone)]
struct TodoList {
    todos: RwSignal<Vec<Todo>>,
}

impl TodoList {
    fn new() -> Self {
        Self {
            todos: RwSignal::new(Todo::init_todos()),
        }
    }

    fn add(&self, todo: Todo) {
        self.todos.update(|items| items.push(todo));
    }

    pub fn todos(&self) -> RwSignal<Vec<Todo>> {
        self.todos
    }
}

// Route
// split: data(), view()

#[derive(Debug, Clone)]
struct TodoListRoute {
    list: TodoList,
}

#[lazy_route]
impl LazyRoute for TodoListRoute {

    fn data() -> Self {
        Self {
            list: TodoList::new();
        }
    }

    fn view(this: Self) -> AnyView {
         let list = this.list;

        let add_handle = Callback::new({
            let list = list.clone();

            move |todo: Todo| {
                list.add(todo);
            }
        });

        view! {
            <div>
                <h1>"할 일 관리"</h1>

                <TodoForm add_handle=add_handle />

                <TodoListView todos=list.todos() />
            </div>
        }
        .into_any()
    }
}

// todo form

#[component]
pub fn TodoForm(
    add_handle: Callback<Todo>
) -> impl IntoView {

    let new_todo = Todo {
        id: 3,
        title: String::from("새로운 일"),
    };
    view!{
        <input type="text" />
        <button on:click=move |_| add_handle.run(new_todo.clone())>등록</button>
    }
}


// list view

#[component]
pub fn TodoListView(
    todos: RwSignal<Vec<Todo>>
) -> impl IntoView {

    view! {
        <ul>
            {move || {
                todos.with(|items| {
                    items.iter()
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
        </ul>
    }
}

// 라우터 등록

view! {
    <Router>
        <Routes fallback=|| "페이지를 찾을 수 없습니다.">
            <Route
                path=StaticSegment("todos")
                view=Lazy::<TodoListRoute>::new()
            />
        </Routes>
    </Router>
}
```
#### 전체구조

```
TodoListRoute
│
├── data()
│    └── TodoList::new()
│         └── RwSignal<Vec<Todo>>
│
└── view()
     │
     ├── TodoForm
     │    └── Callback<Todo>
     │         └── TodoList::add()
     │
     └── TodoListView
          └── TodoList::todos()
```

#### 역할 분리

| 구성 요소 | 책임 |
|---|---|
| `Todo` | 개별 데이터 모델 |
| `TodoList` | 데이터 상태와 관리 로직 |
| `TodoListRoute` | 라우트 데이터 초기화와 화면 구성 |
| `TodoForm` | Todo 입력 UI |
| `TodoListView` | Todo 목록 표시 |

---

### `use_params_map()`, `use_params()`

웹 앱을 만들다 보면 /users/:id(파라미터)처럼 경로에 값을 넣거나, /search?q=Foo(쿼리)처럼 부가 정보를 전달해야 할 때가 있습니다.
- **비타입형 (`use_params_map`, `use_query_map`)**: 단순한 **Key-Value 지도(Map)** 형태로 값을 꺼냅니다. 다루기 편하지만 값이 있는지 일일이 확인해야 합니다.
- **타입형 (`use_params`, `use_query`)**: 구조체(Struct)를 정의하고 `Params` 트레이트를 파생(derive)시켜 **타입이 지정된 데이터**로 안전하게 파싱합니다.

### `<A />` 컴포넌트가 `<a />` 태그와 다른점

1. 상대 경로 자동 해결: 중첩 라우트 환경에서 일반 `<a>` 태그는 현재 URL 구조에 따라 상대 경로를 잘못 해석할 수 있지만, `<A/>`는 현재 중첩된 위치를 기준으로 정확한 경로를 만들어 줍니다. (예: `/contacts/:id` 안에서 `<A href="conversations">`는 현재 아이디에 맞춰 올바르게 이동)
2. 활성 상태 표시 (`aria-current="page"`): 현재 사용자가 보고 있는 페이지와 일치하는 링크라면 자동으로 `aria-current` 속성이 부여됩니다. 이를 이용해 CSS 선택자(`[aria-current="page"]`)로 현재 활성화된 메뉴의 색상을 다르게 꾸미거나 접근성(Accessibility)을 높일 수 있습니다.

## 결과

상세 페이지는 생략

```rust
// routing
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <main>
                <h1>"Routing"</h1>
                <NavBar/>
                <Routes fallback=|| view! { <NotFoundPage/> }>
                    <Route path=path!("/") view=HomePage/>
                    <Route path=path!("/about") view=AboutPage/>
                    <Route path=path!("/contact") view=ContactPage/>
                    <Route path=path!("/users") view=UserListPage/>
                    <Route path=path!("/users/:id") view=UserDetailPage/>
                    <ParentRoute path=path!("/dashboard") view=DashboardLayout>
                        <Route path=path!("") view=DashboardHome/>
                        <Route path=path!("settings") view=DashboardSettings/>
                    </ParentRoute>
                </Routes>
            </main>
        </Router>
    }
}
```
---

## 과제

(없음)

## 과제 풀이

(N/A)
