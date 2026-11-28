use crate::entities::component::Entities;
use crate::frontend::icons::{
    BrandMark, IconFilePlus, IconFilePlusProps, IconFiles, IconHouse, IconSpecimenJar, IconUserPlus,
};

use crate::frontend::notfound::NotFound;
use crate::reports::component::{CreateReport, Report, Reports, UpdateReport};
use crate::reports::server::{DeleteStudy, UpdateStudy};
use crate::users::component::{CreateUser, CurrentUser, HandleLogin, LoginUser, UserList};
use crate::users::dto::RoleDto;
use crate::users::server::{get_current_user, GetCurrentUser, LoginUser, LogoutUser};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::components::A;
use leptos_router::path;
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};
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

macro_rules! link {
    ($path:literal, $icon:ident, $text:literal, $role:expr $(,)?) => {
        pastey::paste! {
        HomePageLinkParams::new(
           $path,
        $icon(crate::frontend::icons::[< $icon Props>] {
            class: "size-5".to_string(),
        } ).into_any(),
        $text,
        $role
        )
        }
    };
}

struct HomePageLinkParams<T: IntoView> {
    pub href: &'static str,
    pub icon: T,
    pub text: &'static str,
    pub role_required: RoleDto,
}

impl<T: IntoView> HomePageLinkParams<T> {
    fn new(href: &'static str, icon: T, text: &'static str, role_required: RoleDto) -> Self {
        Self {
            href,
            icon,
            text,
            role_required,
        }
    }
}

#[component]
fn HomePageLink<T: IntoView>(params: HomePageLinkParams<T>) -> impl IntoView {
    let HomePageLinkParams {
        href,
        icon,
        text,
        #[allow(unused_variables)]
        role_required,
    } = params;
    view! {
        <a href=href class="flex items-center gap-2">
            {icon}
            {text}
        </a>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    // TODO: Si estos son los unicos, se puede dejar asi, si no capaz convenga en pensar en alguna
    // resolución un poquito más elegante
    let action: ServerAction<LoginUser> = ServerAction::new();
    let logout: ServerAction<LogoutUser> = ServerAction::new();
    let delete_action: ServerAction<DeleteStudy> = ServerAction::new();
    let update_action: ServerAction<UpdateStudy> = ServerAction::new();
    provide_context(action);
    provide_context(logout);
    provide_context(delete_action);
    provide_context(update_action);
    let user_resource = Resource::new(
        move || (action.version().get(), logout.version().get()),
        |_| get_current_user(),
    );
    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/patologias-rs.css" />

        // sets the document title
        <Title text="Patologias" />
        <div class="grid grid-cols-1 md:grid-cols-[20rem_1fr] gap-6 min-h-dvh">
            <aside class="flex flex-col md:sticky md:top-0 md:h-dvh py-10 gap-1 px-6 bg-white border-b md:border-r md:border-b-0 border-slate-200">
                <div class="flex items-center gap-2 mb-6 text-lg font-semibold">
                    <BrandMark class="size-8" />
                    "Patologías"
                </div>
                <Suspense fallback=|| ()>
                    {move || Suspend::new(async move {
                        match user_resource.await {
                            Ok(Some(user)) => {
                                get_buttons()
                                    .into_iter()
                                    .filter(|button| {
                                        user.role == RoleDto::Admin
                                            || button.role_required.eq(&user.role)
                                    })
                                    .map(|params| view! { <HomePageLink params /> })
                                    .collect_view()
                                    .into_any()
                            }
                            _ => view! {}.into_any(),
                        }
                    })}
                </Suspense>

                <div class="flex-1"></div>
                <div class="py-4 border-t border-slate-200">

                    <CurrentUser />
                </div>
            </aside>
            // content for this welcome page
            <Router>
                <main class="mt-10">
                    <Routes fallback=|| view! { <NotFound /> }>
                        <Route path=StaticSegment("") view=HandleLogin />
                        <Route path=path!("/reports") view=Reports />
                        <Route path=path!("/reports/:id") view=Report />
                        <Route path=path!("/reports/:id/edit") view=UpdateReport />
                        <Route path=path!("/create_report") view=CreateReport />
                        <Route path=path!("/entities") view=Entities />
                        <Route path=path!("/create_user") view=CreateUser />
                        <Route path=path!("/login") view=LoginUser />
                        <Route path=path!("/users") view=UserList />
                    </Routes>
                </main>
            </Router>
        </div>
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

fn get_buttons() -> Vec<HomePageLinkParams<AnyView>> {
    vec![
        link!("/", IconHouse, "Home", RoleDto::Operator),
        link!(
            "/create_report",
            IconFilePlus,
            "New Report",
            RoleDto::Operator
        ),
        link!("/reports", IconFiles, "Reports", RoleDto::Operator),
        link!("/entities", IconSpecimenJar, "Entities", RoleDto::Operator),
        link!("/create_user", IconUserPlus, "Create User", RoleDto::Admin),
        link!("/users", IconFiles, "Users", RoleDto::Admin),
    ]
}
