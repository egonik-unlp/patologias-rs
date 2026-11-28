use leptos::prelude::*;
use leptos_router::components::{Form, A};

#[component]
pub fn QuickSearch(#[prop(into)] current: Signal<Option<String>>) -> impl IntoView {
    let text = move || current.get().unwrap_or_default();

    view! {
        <Form method="get" action="/reports">
            <input
                type="search"
                name="q"
                placeholder="Protocolo o paciente"
                // server-rendered HTML and first paint
                value=text
                // keeps it in sync on clear / back button
                prop:value=text
            />
            <button type="submit">"Buscar"</button>
            <Show when=move || current.get().is_some()>
                <A href=format!("/reports/?q={}", text())>"Limpiar"</A>
            </Show>
        </Form>
    }
}
