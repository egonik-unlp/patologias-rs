use crate::frontend::icons::{
    BrandMark, IconFilePlus, IconFiles, IconHouse, IconSpecimenJar, IconUserPlus,
};
use crate::users::component::CurrentUser;
use crate::users::dto::{RoleDto, UserDto};
use leptos::prelude::*;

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
        link!("/users", IconFilePlus, "Users", RoleDto::Admin),
    ]
}
#[component]
pub fn SideBar() -> impl IntoView {
    let user_resource: Resource<Result<Option<UserDto>, ServerFnError>> = expect_context();
    view! {
            <aside class="flex flex-col md:sticky md:top-0 md:h-dvh py-10 gap-1 px-6 bg-white border-b md:border-r md:border-b-0 border-slate-200">
                <div class="flex items-center gap-2 mb-6 text-lg font-semibold">
                    <BrandMark class="size-8" />
                    "Patologías"
                </div>
                // Already loaded: HomePageLayout only renders this once the user is known.
                {move || match user_resource.get() {
                    Some(Ok(Some(user))) => {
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
                }}

                <div class="flex-1"></div>
                <div class="py-4 border-t border-slate-200">

                    <CurrentUser />

        </div>
                </aside>
    }
}
