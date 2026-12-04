mod components;
use leptos::prelude::*;
use components::*;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"Animations"</h1>
            <FadeInOut/>
            <SlideDrawer/>
            <AnimatedCounter/>
            <StaggeredList/>
            <BouncingBall/>
        </main>
    }
}
