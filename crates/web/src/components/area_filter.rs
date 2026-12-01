use leptos::prelude::*;

use crate::store::Store;
use crate::ui::{area_color, category_icon};

/// Segmented "Alle | Arbeit | Wohnung | …" filter: Überkategorien and
/// categories without one (sub-categories are filtered via their group).
#[component]
pub fn AreaFilter(area: RwSignal<Option<String>>) -> impl IntoView {
    let store = Store::get();
    view! {
        <div class="segmented" role="tablist" aria-label="Nach Kategorie filtern">
            <button
                type="button"
                role="tab"
                class="segment"
                class:active=move || area.get().is_none()
                aria-selected=move || area.get().is_none().to_string()
                on:click=move |_| area.set(None)
            >
                "Alle"
            </button>
            {move || {
                store
                    .space_tops()
                    .into_iter()
                    .map(|a| {
                        let is_active = {
                            let a = a.clone();
                            move || area.get().as_deref() == Some(a.as_str())
                        };
                        let pick = a.clone();
                        view! {
                            <button
                                type="button"
                                role="tab"
                                class="segment"
                                class:active=is_active.clone()
                                aria-selected=move || is_active().to_string()
                                on:click=move |_| area.set(Some(pick.clone()))
                            >
                                <span class="area-icon" aria-hidden="true" style=format!("--c:{}", area_color(&a))>{category_icon(&a)}</span>
                                {a.clone()}
                            </button>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}
