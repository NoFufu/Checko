//! Tooltip nach Rust/UI, an TuuDoo angepasst: reines CSS (Hover und Tastatur‑Fokus),
//! der Text hängt per `aria-describedby` am Auslöser. Escape ist nicht nötig, weil
//! der Tipp nur beim Hovern/Fokussieren sichtbar ist.

use leptos::prelude::*;

/// Rahmen um einen Auslöser; zeigt `text` als kleinen Tipp.
#[component]
pub fn Tooltip(#[prop(into)] text: String, id: &'static str, children: Children) -> impl IntoView {
    view! {
        <span class="tip" aria-describedby=id>
            {children()}
            <span class="tip-text" role="tooltip" id=id>{text}</span>
        </span>
    }
}
