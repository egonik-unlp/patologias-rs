use crate::reports::{component::QuickSearch, dto::SearchParams};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

#[component]
pub fn TopBar() -> impl IntoView {
    let params = use_query_map();
    let params = Memo::new(move |_| SearchParams::from_query(&params.read()));
    view! {
        <div class = "flex border mx-auto border-slate-600">
            <QuickSearch current= Signal::derive(move || params.get().q)/>
        </div>
    }
}
