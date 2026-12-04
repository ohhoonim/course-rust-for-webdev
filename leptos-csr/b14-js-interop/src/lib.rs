use leptos::prelude::*;

mod components;
mod models;
use components::*;


#[component]
pub fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"JS Interop"</h1>
            <LocalStoragePanel/>
            <ClipboardPanel/>
            <IntersectionPanel/>
            <ChartPanel/>
            <EventBusPanel/>
        </main>
    }
}
