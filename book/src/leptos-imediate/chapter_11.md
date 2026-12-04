# WASM performance

## 목표

배포시 WASM 바이너리 사이즈를 최적화 할 수 있다. 

---

## 상황

- WASM binary를 최적화하여 배포 

## 힌트

---

### 개별 함수 지연 로딩 (`#[lazy]`)

컴포넌트 내부에서 특정 무거운 연산이나 조건부로 쓰이는 함수를 별도의 WASM 청크로 분리할 때 사용합니다.

```rust
use leptos::prelude::*;

// 1. #[lazy] 매크로를 사용하여 별도의 WASM 청크로 분리
#[lazy]
fn heavy_chart_calculation(data_id: usize) -> String {
    // 복잡한 연산이나 무거운 로직 처리
    format!("Chart data result for ID: {}", data_id)
}

#[component]
fn Dashboard() -> impl IntoView {
    let (show_chart, set_show_chart) = signal(false);

    // #[lazy] 함수를 호출하면 비동기(Async) 함수로 변환됩니다.
    let chart_resource = Resource::new(
        move || show_chart.get(),
        move |should_load| async move {
            if should_load {
                // 첫 호출 시 서버에서 해당 WASM 청크를 동적으로 로드합니다.
                Some(heavy_chart_calculation(42).await)
            } else {
                None
            }
        }
    );

    view! {
        <div>
            <button on:click=move |_| set_show_chart.set(true)>"Load Chart"</button>
            <Suspense fallback=|| view! { <p>"Loading chart chunk..."</p> }>
                {move || {
                    chart_resource.get().map(|result| {
                        view! { <p>{result.unwrap_or_default()}</p> }
                    })
                }}
            </Suspense>
        </div>
    }
}
```

### 라우트 단위 코드 스플리팅 (`#[lazy_route]` & `LazyRoute`)

- 라우터(Router)와 연동하여 특정 페이지의 뷰(View)와 데이터 로딩을 동시에 분리하고 워터폴(Waterfall) 현상을 방지하는 예제입니다.
    
```rust
use leptos::prelude::*;
use leptos_router::{lazy_route, LazyRoute};

// 1. 라우트 데이터와 뷰를 매핑할 구조체 정의
#[derive(Debug, Clone)]
struct BlogListingRoute {
    titles: Resource<Vec<String>>,
}

// 2. #[lazy_route] 매크로로 해당 라우트의 뷰와 데이터 로딩을 분할
#[lazy_route]
impl LazyRoute for BlogListingRoute {
    // 페이지 이동과 동시에 백그라운드에서 데이터를 먼저 비동기로 로드
    fn data() -> Self {
        Self {
            titles: Resource::new(|| (), |_| async {
                // 서버 또는 API에서 블로그 글 목록을 불러오는 로직
                vec![
                    "Leptos Code Splitting Guide".to_string(),
                    "WASM Optimization Tips".to_string(),
                ]
            }),
        }
    }

    // 뷰(View) 렌더링 코드는 별도의 WASM 청크로 분리되어 필요할 때만 다운로드됨
    fn view(this: Self) -> AnyView {
        let BlogListingRoute { titles } = this;

        view! {
            <div class="blog-list">
                <h2>"Blog Posts"</h2>
                <Suspense fallback=|| view! { <p>"Loading posts..."</p> }>
                    {move || {
                        titles.get().map(|posts| {
                            posts.into_iter().map(|title| {
                                view! { <article><h3>{title}</h3></article> }
                            }).collect::<Vec<_>>()
                        })
                    }}
                </Suspense>
            </div>
        }
        .into_any()
    }
}
```
    
- LazyRoute 시그니처
    
```bash
pub trait LazyRoute: Sized + Clone + Send + Sync + 'static {
    // 1. 해당 라우트의 데이터(Resource 등)를 로드하는 비동기/동기 로직
    fn data() -> Self;

    // 2. data()의 결과를 받아 뷰를 렌더링하는 함수 (별도의 WASM 청크로 분할됨)
    fn view(this: Self) -> AnyView;
}
```

### 빌드 실행 방법

코드 스플리팅을 활성화하려면 빌드 및 실행 명령어에 `--split` 옵션을 반드시 추가해야 합니다.

```bash
cargo leptos build --split
# 또는 개발 서버 실행 시
cargo leptos watch --split
```


---

## 결과

(N/A)

---

## 과제

(없음)

## 과제 풀이

(N/A)