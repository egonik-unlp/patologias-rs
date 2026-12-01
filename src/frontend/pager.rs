use leptos::prelude::*;

/// `query` is an already-encoded query string (e.g. `SearchParams::to_query()`), kept on
/// every page link. Empty means no filters.
#[component]
pub fn Pager(
    current: i64,
    total_pages: i64,
    base_url: &'static str,
    #[prop(into, optional)] query: String,
) -> impl IntoView {
    // No results still counts as one (empty) page: shows "1/1", not "1/0".
    let total_pages = total_pages.max(1);
    let url = move |page: i64| {
        if query.is_empty() {
            format!("{base_url}?page={page}")
        } else {
            format!("{base_url}?page={page}&{query}")
        }
    };
    let prev_url = url((current - 1).max(1));
    let next_url = url((current + 1).min(total_pages));
    view! {
        <div class="flex mx-auto text-lg text-slate-700 px-2 py-2 gap-1">
            <a href=prev_url>"<"</a>
            <span>{format!("{}/{}", current, total_pages)}</span>
            <span></span>
            <a href=next_url>">"</a>
        </div>
    }
}
