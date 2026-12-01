//! Alert Dialog nach Rust/UI, an Checko angepasst: Bestätigung vor dem Löschen.
//! `role="alertdialog"`, Fokus startet auf „Abbrechen“, Tab bleibt im Dialog,
//! Escape bricht ab.

use leptos::{html, prelude::*};

#[component]
pub fn AlertDialog(
    open: RwSignal<bool>,
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(into)] confirm_label: String,
    on_confirm: Callback<()>,
) -> impl IntoView {
    let cancel = NodeRef::<html::Button>::new();
    let confirm = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        if let Some(b) = cancel.get() {
            let _ = b.focus();
        }
    });
    let keydown = move |e: leptos::ev::KeyboardEvent| match e.key().as_str() {
        "Escape" => {
            e.stop_propagation();
            open.set(false);
        }
        "Tab" => {
            // nur zwei Knöpfe: Tab springt zwischen ihnen hin und her
            e.prevent_default();
            let on_cancel = cancel.get().is_some_and(|c| {
                let active = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.active_element());
                active.is_some_and(|a| a == **c)
            });
            let target = if on_cancel {
                confirm.get()
            } else {
                cancel.get()
            };
            if let Some(t) = target {
                let _ = t.focus();
            }
        }
        _ => {}
    };
    view! {
        <Show when=move || open.get()>
            <div class="dialog-backdrop alert-backdrop" on:click=move |_| open.set(false)>
                <div
                    class="dialog alert-dialog"
                    role="alertdialog"
                    aria-modal="true"
                    aria-labelledby="alert-title"
                    aria-describedby="alert-desc"
                    on:click=|e| e.stop_propagation()
                    on:keydown=keydown
                >
                    <h2 id="alert-title" class="alert-title">{title.clone()}</h2>
                    <p id="alert-desc" class="alert-desc">{description.clone()}</p>
                    <div class="alert-actions">
                        <button type="button" class="btn btn-outline btn-sm" node_ref=cancel on:click=move |_| open.set(false)>
                            "Abbrechen"
                        </button>
                        <button
                            type="button"
                            class="btn btn-danger btn-sm"
                            node_ref=confirm
                            on:click=move |_| {
                                open.set(false);
                                on_confirm.run(());
                            }
                        >
                            {confirm_label.clone()}
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
