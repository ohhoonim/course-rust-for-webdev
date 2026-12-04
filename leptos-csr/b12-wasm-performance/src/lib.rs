use leptos::prelude::*;

mod components;
use components::*;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"WASM Performance"</h1>
            <BatchingBenchmark/>
            <MemoBenchmark/>
            <UntrackDemo/>
            <LazyList/>
            <SizeGuidance/>
        </main>
    }
}

