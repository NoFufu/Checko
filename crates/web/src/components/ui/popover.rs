//! Popover nach Rust/UI (popover / dropdown_menu), an Checko angepasst:
//! Checko‑Farben per CSS‑Variablen, ohne JS‑Bibliothek. Escape und Klick daneben
//! schließen, der Fokus springt beim Öffnen in das Fenster.
//!
//! ```ignore
//! let open = RwSignal::new(false);
//! view! { <Popover open><button on:click=move |_| open.update(|o| *o = !*o)>"…"</button>
//!   <PopoverContent label="…">…</PopoverContent></Popover> }
//! ```

use leptos::{html, prelude::*};

#[derive(Clone, Copy)]
struct PopoverCtx {
    open: RwSignal<bool>,
}

/// Rahmen um Auslöser (Knopf) und `PopoverContent`.
#[component]
pub fn Popover(open: RwSignal<bool>, children: Children) -> impl IntoView {
    provide_context(PopoverCtx { open });
    view! {
        <div
            class="pop"
            on:keydown=move |e| {
                if e.key() == "Escape" && open.get_untracked() {
                    e.stop_propagation();
                    open.set(false);
                }
            }
        >
            {children()}
        </div>
    }
}

/// Das aufklappende Fenster; nur sichtbar, solange `open` wahr ist.
#[component]
pub fn PopoverContent(
    children: ChildrenFn,
    #[prop(into)] label: String,
    /// Rechtsbündig unter dem Auslöser (sonst linksbündig).
    #[prop(optional)]
    align_end: bool,
) -> impl IntoView {
    let ctx = expect_context::<PopoverCtx>();
    let open = ctx.open;
    let panel = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(el) = panel.get() {
            if let Ok(Some(first)) = el.query_selector("input, select, button") {
                if let Ok(first) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(first) {
                    let _ = first.focus();
                }
            }
        }
    });
    view! {
        <Show when=move || open.get()>
            <div class="pop-backdrop" on:click=move |_| open.set(false)></div>
            <div
                class="pop-panel"
                class:pop-end=align_end
                role="dialog"
                aria-label=label.clone()
                node_ref=panel
            >
                {children()}
            </div>
        </Show>
    }
}
