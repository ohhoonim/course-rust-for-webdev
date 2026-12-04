use leptos::prelude::*;

mod models;
mod components;
use components::*;
use models::*;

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
        <main>
            <h1>"i18n and Accessibility"</h1>
            <LanguageSwitcher/>
            <GreetingCard/>
            <CheckoutButton/>
            <AlertBanner/>
            <AccessibleForm/>
            <DirectionPreview/>
            <KeyboardMenu/>
        </main>
    }
}

