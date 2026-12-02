use leptos::prelude::*;

use super::ui::toggle_group::{ToggleGroup, ToggleGroupItem};
use crate::store::Store;

/// Global switch Privat | Arbeit: filters sidebar, lists and calendar.
#[component]
pub fn SpaceSwitch() -> impl IntoView {
    let store = Store::get();
    // Accent colours follow the area: CSS reads <html data-space="...">.
    Effect::new(move |_| {
        let name = store.space.get().to_lowercase();
        if let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        {
            let _ = el.set_attribute("data-space", &name);
        }
    });
    view! {
        <div class="space-switch" data-space=move || store.space.get().to_lowercase() role="group" aria-label="Bereich wählen">
            <ToggleGroup>
                {move || {
                    store
                        .profile
                        .with(|p| p.space_names())
                        .into_iter()
                        .map(|name| {
                            let n = name.clone();
                            let pick = name.clone();
                            view! {
                                <ToggleGroupItem
                                    class="px-4"
                                    title=format!("{name} anzeigen")
                                    pressed=Signal::derive(move || store.space.get().eq_ignore_ascii_case(&n))
                                    on_click=Callback::new(move |()| store.space.set(pick.clone()))
                                >
                                    {name}
                                </ToggleGroupItem>
                            }
                        })
                        .collect_view()
                }}
            </ToggleGroup>
        </div>
    }
}
