# i18n과 Accessibility

## 목표

다국어를 지원하는 i18n 모듀을 작성할 수 있다.

---

## 상황

- button, label 등에 다국어 표시를 지원하는 `t()` 함수를 제공한다..
- 다국어 switcher 작성

## 힌트

```sh
$ cargo add gloo-storage
```

## 결과


### i18n 모델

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

---

## 과제

## 과제 풀이