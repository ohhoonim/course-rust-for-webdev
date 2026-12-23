# i18n과 Accessibility

## 목표

다국어를 지원하는 i18n 모듈을 작성할 수 있다.

---

## 상황

- button, label 등에 다국어 표시를 지원하는 `t()` 함수를 제공한다..
- 다국어 switcher 작성

## 힌트

### 의존성 추가

```sh
$ cargo add gloo-storage
$ cargo add web-sys
```

### Greeting card 컴포넌트

```rust
use leptos::prelude::*;

use crate::models::{t, use_lang};

#[component]
pub fn GreetingCard() -> impl IntoView {
    let lang = use_lang();
    view! {
        <section class="panel">
            <h2>{move || t(lang.get(), "title")}</h2>
            <p>{move || t(lang.get(), "greeting")}</p>
        </section>
    }
}

```

### 브라우저를 연결하는 추상화 계층

바인딩 엔진(wasm-bindgen) → JS 언어 표준 타입(js-sys) → 브라우저 Web API(web-sys) 

### i18n(Lang) 모델

```rust
use gloo_storage::{LocalStorage, Storage};
use leptos::prelude::*;

pub fn use_lang() -> RwSignal<Lang> {
    use_context::<RwSignal<Lang>>().expect("language context")
}

pub fn initial_language() -> Lang {
    let saved: Option<String> = LocalStorage::get(STORAGE_KEY).ok();
    let browser = web_sys::window().and_then(|window| window.navigator().language());
    pick_language(saved.as_deref(), browser.as_deref())
}

pub fn t(lang: Lang, key: &'static str) -> &'static str {
    lookup(lang, key).unwrap_or(key)
}

pub const STORAGE_KEY: &str = "course_lang";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    En,
    Es,
    Hi,
    Ar,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::En, Lang::Es, Lang::Hi, Lang::Ar];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::Hi => "hi",
            Lang::Ar => "ar",
        }
    }

    pub fn dir(self) -> &'static str {
        match self {
            Lang::Ar => "rtl",
            _ => "ltr",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::Hi => "हिन्दी",
            Lang::Ar => "العربية",
        }
    }

    fn from_tag(tag: &str) -> Option<Lang> {
        let primary = tag.split(['-', '_']).next()?.to_ascii_lowercase();
        Lang::ALL.into_iter().find(|lang| lang.code() == primary)
    }
}

fn pick_language(saved: Option<&str>, browser: Option<&str>) -> Lang {
    saved
        .and_then(Lang::from_tag)
        .or_else(|| browser.and_then(Lang::from_tag))
        .unwrap_or(Lang::En)
}

fn lookup(lang: Lang, key: &str) -> Option<&'static str> {
    table(lang)
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, message)| *message)
}

type Table = &'static [(&'static str, &'static str)];

const EN: Table = &[
    ("title", "i18n and Accessibility"),
    ("greeting", "Welcome to the course"),
    ("checkout", "Checkout"),
    ("save", "Save settings"),
    ("alert", "Your settings were saved"),
    ("name", "Name"),
    ("submit", "Submit"),
    ("direction", "Reading direction"),
    ("direction_note", "This text reads from left to right"),
];

const ES: Table = &[
    ("title", "i18n y Accesibilidad"),
    ("greeting", "Bienvenido al curso"),
    ("checkout", "Pagar"),
    ("save", "Guardar ajustes"),
    ("alert", "Tus ajustes fueron guardados"),
    ("name", "Nombre"),
    ("submit", "Enviar"),
    ("direction", "Dirección de lectura"),
    ("direction_note", "Este texto se lee de izquierda a derecha"),
];

const HI: Table = &[
    ("title", "अंतरराष्ट्रीयकरण और पहुंच"),
    ("greeting", "कोर्स में आपका स्वागत है"),
    ("checkout", "चेकआउट"),
    ("save", "सेटिंग सहेजें"),
    ("alert", "आपकी सेटिंग सहेज दी गई"),
    ("name", "नाम"),
    ("submit", "जमा करें"),
    ("direction", "पढ़ने की दिशा"),
    ("direction_note", "यह पाठ बाएं से दाएं पढ़ा जाता है"),
];

const AR: Table = &[
    ("title", "التدويل وإمكانية الوصول"),
    ("greeting", "مرحبًا بك في الدورة"),
    ("checkout", "الدفع"),
    ("save", "حفظ الإعدادات"),
    ("alert", "تم حفظ إعداداتك"),
    ("name", "الاسم"),
    ("submit", "إرسال"),
    ("direction", "اتجاه القراءة"),
    ("direction_note", "هذا النص يُقرأ من اليمين إلى اليسار"),
];

fn table(lang: Lang) -> Table {
    match lang {
        Lang::En => EN,
        Lang::Es => ES,
        Lang::Hi => HI,
        Lang::Ar => AR,
    }
}
```

### App 컴포넌트 

```rust
use leptos::prelude::*;

use crate::{
    components::{GreetingCard, LanguageSwitcher},
    models::{initial_language, t},
};

mod components;
mod models;

#[component]
pub fn App() -> impl IntoView {
    let lang = RwSignal::new(initial_language());
    provide_context(lang);

    Effect::new(move |_| {
        let current = lang.get();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", current.code());
            let _ = root.set_attribute("dir", current.dir());
        }
        document().set_title(t(current, "title"));
    });

    view! {
        <h2>Leptos CSR: i18n and Accessibility</h2>
        <LanguageSwitcher />
        <GreetingCard />
    }
}

```

### Language switcher 컴포넌트

```rust
use leptos::prelude::*;

use gloo_storage::{LocalStorage, Storage};

use crate::models::{use_lang, Lang, STORAGE_KEY};

#[component]
pub fn LanguageSwitcher() -> impl IntoView {
    let lang = use_lang();
    view! {
        <section class="panel">
            <h2>"Language Switcher"</h2>
            <div class="row" role="group" aria-label="Language">
                {   Lang::ALL
                    .into_iter()
                    .map(|option| {
                        view! {
                            <button
                                lang=option.code()
                                aria-pressed=move || if lang.get() == option { "true" } else { "false" }
                                class:active=move || lang.get() == option
                                on:click=move |_| choose(lang, option)
                            >
                                {option.native_name()}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </section>
    }
}

fn choose(lang: RwSignal<Lang>, option: Lang) {
    lang.set(option);
    let _ = LocalStorage::set(STORAGE_KEY, option.code());
}

```


## 해설 

1) 앱 시작 시 언어 상태 초기화/공유

initial_language()로 초기 언어를 결정하고, RwSignal<Lang>을 컨텍스트로 제공합니다.

```rust
use leptos::prelude::*;
use crate::models::{initial_language, t};

#[component]
pub fn App() -> impl IntoView {
    let lang = RwSignal::new(initial_language()); // localStorage -> 브라우저 언어 -> En
    provide_context(lang);

    view! { /* ... */ }
}
```

2) 컴포넌트에서 번역 문자열 사용

use_lang()으로 컨텍스트를 읽고, t(lang, key)로 번역합니다. 키가 없으면 키 문자열 자체를 반환합니다.
```rust
use leptos::prelude::*;
use crate::models::{t, use_lang};

#[component]
pub fn GreetingCard() -> impl IntoView {
    let lang = use_lang();

    view! {
        <section>
            <h2>{move || t(lang.get(), "title")}</h2>
            <p>{move || t(lang.get(), "greeting")}</p>
        </section>
    }
}
```

- lang.get()을 move || ... 안에서 읽어야 언어 변경 시 UI가 반응형으로 갱신됩니다.

3) 언어 전환 + 저장

선택한 언어를 signal에 반영하고 LocalStorage에 저장합니다(다음 방문 시 복원).

```rust
use gloo_storage::{LocalStorage, Storage};
use leptos::prelude::*;
use crate::models::{use_lang, Lang, STORAGE_KEY};

fn choose(lang: RwSignal<Lang>, option: Lang) {
    lang.set(option);
    let _ = LocalStorage::set(STORAGE_KEY, option.code());
}

// 버튼 예시
let lang = use_lang();
view! {
    <button on:click=move |_| choose(lang, Lang::Es)>
        {Lang::Es.native_name()}
    </button>
};
Lang::ALL을 순회하면 스위처를 쉽게 만들 수 있습니다.
{Lang::ALL.into_iter().map(|option| view! {
    <button on:click=move |_| choose(lang, option)>{option.native_name()}</button>
}).collect_view()}
```


4) 문서 언어/방향(title 포함) 동기화

언어 변경에 맞춰 <html lang="...">, <html dir="...">, 문서 제목을 갱신합니다.

```rust
Effect::new(move |_| {
    let current = lang.get();
    if let Some(root) = document().document_element() {
        let _ = root.set_attribute("lang", current.code()); // "en", "ar" ...
        let _ = root.set_attribute("dir", current.dir());   // "ltr" / "rtl"
    }
    document().set_title(t(current, "title"));
});
```

5) 새 문구/언어 추가
- 문구 추가: 각 테이블(EN, ES, HI, AR)에 동일한 키를 추가합니다.

```rust
("logout", "Log out") // EN
("logout", "Cerrar sesión") // ES ...
```

사용: `t(lang.get(), "logout")`

- 언어 추가: Lang enum variant 추가 → ALL, code(), dir(), native_name(), table() 및 새 번역 테이블을 함께 갱신합니다. (from_tag는 ALL/code() 기반이라 자동으로 동작)

---

## 과제
(N/A)

## 과제 풀이
(N/A)