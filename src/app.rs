use crate::{
    entities::component::Entities,
    frontend::{
        notfound::NotFound,
        sidebar::SideBar,
        topbar::TopBar,
    },
    reports::{
        component::{CreateReport, Last25, Report, Reports, UpdateReport},
        server::{DeleteStudy, UpdateStudy},
    },
    users::{
        component::{CreateUser, LoginUser, UserList},
        server::{get_current_user, LoginUser, LogoutUser},
    },
};

use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::path;
use leptos_router::components::{Outlet, ParentRoute, Route, Router, Routes};
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <link rel="icon" href="/favicon.ico" sizes="32x32" />
                <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
                <link rel="apple-touch-icon" href="/apple-touch-icon.png" />
                <link rel="manifest" href="/site.webmanifest" />
                <meta name="theme-color" content="#4B2E83" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body class="bg-slate-100 text-slate-800">
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    // TODO: Si estos son los unicos, se puede dejar asi, si no capaz convenga en pensar en alguna
    // resolución un poquito más elegante
    let delete_action: ServerAction<DeleteStudy> = ServerAction::new();
    let update_action: ServerAction<UpdateStudy> = ServerAction::new();
    let action: ServerAction<LoginUser> = ServerAction::new();
    let logout: ServerAction<LogoutUser> = ServerAction::new();
    provide_context(delete_action);
    provide_context(update_action);
    provide_context(action);
    provide_context(logout);
    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/patologias-rs.css" />

        // sets the document title
        <Title text="Patologias" />
        <Router>
            // Routes must be reachable without waiting for data: the server lists them at
            // startup (generate_route_list). The login gate lives in HomePageLayout, which
            // renders the matched child route through <Outlet/>.
            <Routes fallback=|| view! { <NotFound /> }>
                <ParentRoute path=path!("") view=HomePageLayout>
                    <Route path=path!("") view=Home />
                    <Route path=path!("/reports") view=Reports />
                    <Route path=path!("/reports/:id") view=Report />
                    <Route path=path!("/reports/:id/edit") view=UpdateReport />
                    <Route path=path!("/create_report") view=CreateReport />
                    <Route path=path!("/entities") view=Entities />
                    <Route path=path!("/create_user") view=CreateUser />
                    <Route path=path!("/users") view=UserList />
                </ParentRoute>
            </Routes>
        </Router>
    }
}

/// Content of "/" once logged in.
#[component]
fn Home() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <TopBar />
            <Last25 />
        </div>
    }
}

#[component]
fn HomePageLayout() -> impl IntoView {
    let action: ServerAction<LoginUser> = expect_context();
    let logout: ServerAction<LogoutUser> = expect_context();
    let user_resource = Resource::new(
        move || (action.version().get(), logout.version().get()),
        |_| get_current_user(),
    );
    // Single source of the current user: SideBar and CurrentUser read this
    // instead of creating their own resource.
    provide_context(user_resource);
    view! {
        <Suspense fallback=|| view! { <p>"Loading..."</p> }>
            <Show
                when=move || matches!(user_resource.get(), Some(Ok(Some(_))))
                fallback=|| {
                    view! {
                        <div class="mt-10">
                            <LoginUser />
                        </div>
                    }
                }
            >
                <div class="grid grid-cols-1 md:grid-cols-[20rem_1fr] gap-6 min-h-dvh">
                    <SideBar />
                    <main class="mt-10">
                        <Outlet />
                    </main>
                </div>
            </Show>
        </Suspense>
    }
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    // Creates a reactive value to update the button
    let count = RwSignal::new(0);
    let on_click = move |_| *count.write() += 1;

    view! {
        <h1>"Welcome to Leptos!"</h1>

        <button on:click=on_click>"Click Me: " {count}</button>
    }
}
