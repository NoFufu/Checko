use leptos::prelude::*;

/// Quick picks for a time field: Morgens, Vormittags, Nachmittags, Abends.
/// The exact time stays editable in the field itself.
const QUICK: [(&str, &str); 4] = [
    ("Morgens", "07:30"),
    ("Vormittags", "10:00"),
    ("Nachmittags", "14:00"),
    ("Abends", "19:00"),
];

#[component]
pub fn TimeQuick(value: RwSignal<String>) -> impl IntoView {
    view! {
        <div class="time-quick" role="group" aria-label="Tageszeit wählen">
            {QUICK
                .into_iter()
                .map(|(label, t)| {
                    view! {
                        <button
                            type="button"
                            class="time-quick-btn"
                            class:active=move || value.get() == t
                            aria-pressed=move || (value.get() == t).to_string()
                            title=t
                            on:click=move |_| {
                                if value.get_untracked() == t {
                                    value.set(String::new());
                                } else {
                                    value.set(t.to_string());
                                }
                            }
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}
