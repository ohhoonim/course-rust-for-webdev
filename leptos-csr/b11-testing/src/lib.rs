use leptos::prelude::*;

mod components;
mod models;
use components::*;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"Testing"</h1>
            <section class="panel">
                <h2>"Component Under Test"</h2>
                <Counter/>
            </section>
            <TestReport/>
        </main>
    }
}

