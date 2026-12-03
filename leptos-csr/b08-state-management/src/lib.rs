mod components;
mod models;

use leptos::prelude::*;
use components::*;
use models::*;


#[component]
pub fn App() -> impl IntoView {
    let theme = RwSignal::new(Theme::Light);
    provide_context(theme);
    provide_context(RwSignal::new(Vec::<CartItem>::new()));
    provide_context(RwSignal::new(Vec::<Notification>::new()));
    provide_context(NextNotificationId(RwSignal::new(1)));

    view! {
        <div class=move || if theme.get() == Theme::Light { "app light" } else { "app dark" }>
            <main>
                <h1>"상태 관리"</h1>
                <section class="panel row between">
                    <span>"Theme context is provided at the root."</span>
                    <ThemeToggle/>
                </section>
                <CartSummary/>
                <Wizard/>
                <PersistentCounter/>
                <NotificationDemo/>
                <NotificationToast/>
            </main>
        </div>
    }
}
