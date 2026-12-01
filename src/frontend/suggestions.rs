use std::future::Future;

use leptos::prelude::*;

pub trait Suggestions {
    fn get_suggestions(
        &self,
    ) -> impl Future<Output = Result<Vec<String>, ServerFnError>> + Send + use<Self>;
}

#[component]
pub fn SuggestInput(
    field: impl Suggestions + 'static,
    #[prop(into)] id: String,
    /// Current value (e.g. from the URL query). The form reads the edited
    /// value through `name` on submit.
    #[prop(optional, into)]
    name: Option<String>,
    value: impl Fn() -> String + Send + Sync + 'static,
) -> impl IntoView {
    let list_id = format!("{id}-options");
    // Loaded in the browser only: suggestions are just a typing aid, and a Suspense here
    // ended up nested inside the form's Suspense, which broke hydration.
    let suggestions = LocalResource::new(move || field.get_suggestions());

    view! {
        <input
            class="border border-slate-400 px-3 py-2 rounded-md w-full"
            type="text"
            id=id.clone()
            name=name
            list=list_id.clone()
            autocomplete="off"
            value=value
        />
        <datalist id=list_id>
            {move || {
                suggestions
                    .get()
                    .and_then(Result::ok)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|v| view! { <option value=v /> })
                    .collect_view()
            }}
        </datalist>
    }
}
