use leptos::prelude::*;

mod components;

use components::*;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"Styling"</h1>
            <TabBar/>
            <MotionCard/>
            <GradientPreview/>
            <ThemePalette/>
            <DarkModeToggle/>
        </main>
    }
}
