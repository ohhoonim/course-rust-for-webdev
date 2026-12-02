use leptos::prelude::*;

mod components;
mod models;

use components::*; 

#[component]
pub fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"Async and Resources"</h1>
            <PostList/>
            <UserSearch/>
            <ErrorResourceDemo/>
        </main>
    }
}
