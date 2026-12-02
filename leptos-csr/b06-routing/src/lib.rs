use leptos::prelude::*;
use leptos_router::{
    components::{ParentRoute, Route, Router, Routes},
    path,
};

mod components;
mod pages;
mod model;

use components::*;
use pages::*;


#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <main>
                <h1>"Routing"</h1>
                <NavBar/>
                <Routes fallback=|| view! { <NotFoundPage/> }>
                    <Route path=path!("/") view=HomePage/>
                    <Route path=path!("/about") view=AboutPage/>
                    <Route path=path!("/contact") view=ContactPage/>
                    <Route path=path!("/users") view=UserListPage/>
                    <Route path=path!("/users/:id") view=UserDetailPage/>
                    <ParentRoute path=path!("/dashboard") view=DashboardLayout>
                        <Route path=path!("") view=DashboardHome/>
                        <Route path=path!("settings") view=DashboardSettings/>
                    </ParentRoute>
                </Routes>
            </main>
        </Router>
    }
}
