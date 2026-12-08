use leptos::prelude::*;

use super::ui::toggle_group::{ToggleGroup, ToggleGroupItem};
use crate::store::Store;

/// Global switch Privat | Arbeit: filters sidebar, lists and calendar.
#[component]
pub fn SpaceSwitch() -> impl IntoView {
    let store = Store::get();
    // In the calendar there is a third choice "Beide" (both Bereiche at once).
    let pathname = leptos_router::hooks::use_location().pathname;
    let in_calendar = move || pathname.get().trim_end_matches('/').ends_with("/kalender");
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
                                    pressed=Signal::derive(move || {
                                        !(in_calendar() && store.cal_both.get()) && store.space.get().eq_ignore_ascii_case(&n)
                                    })
                                    on_click=Callback::new(move |()| {
                                        store.cal_both.set(false);
                                        store.space.set(pick.clone());
                                    })
                                >
                                    {name}
                                </ToggleGroupItem>
                            }
                        })
                        .collect_view()
                }}
                <Show when=in_calendar>
                    <ToggleGroupItem
                        class="px-4"
                        title="Privat und Arbeit zusammen anzeigen"
                        pressed=Signal::derive(move || store.cal_both.get())
                        on_click=Callback::new(move |()| store.cal_both.set(true))
                    >
                        "Beide"
                    </ToggleGroupItem>
                </Show>
            </ToggleGroup>
        </div>
    }
}
