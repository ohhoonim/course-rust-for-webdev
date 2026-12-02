mod components;

use components::*; 
use leptos::prelude::*;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"Forms 과 Events"</h1>
            <LiveTextInput/>
            <LoginForm/>
            <PreferenceForm/>
            <MultiStepForm/>
            <SearchNodeRef/>
        </main>
    }
}