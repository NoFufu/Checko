//! Schriftgröße (Klein / Normal / Groß): gilt nur für dieses Gerät und steckt in
//! `<html data-fs>`; CSS skaliert damit alle rem-Größen. `index.html` setzt den Wert
//! schon vor dem Start, damit nichts springt.
use leptos::prelude::*;

use super::icon::{Glyph, Icon};
use super::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

const KEY: &str = "checko-fontsize";
const SIZES: [(&str, &str); 3] = [("klein", "Klein"), ("normal", "Normal"), ("gross", "Groß")];

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn apply(value: &str) {
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = el.set_attribute("data-fs", value);
    }
}

#[component]
pub fn FontSizeSetting() -> impl IntoView {
    let current = RwSignal::new(
        storage()
            .and_then(|s| s.get_item(KEY).ok().flatten())
            .filter(|v| SIZES.iter().any(|(k, _)| k == v))
            .unwrap_or_else(|| "normal".to_string()),
    );
    Effect::new(move |_| {
        let v = current.get();
        apply(&v);
        if let Some(s) = storage() {
            let _ = s.set_item(KEY, &v);
        }
    });
    view! {
        <section class="panel settings-section">
            <h2 class="section-head"><Icon glyph=Glyph::Notes size=18 />"Schriftgröße"</h2>
            <p class="text-sm text-muted">"Gilt nur für dieses Gerät. Kleiner heißt: mehr passt auf den Bildschirm."</p>
            <div class="space-switch" role="group" aria-label="Schriftgröße wählen">
                <ToggleGroup>
                    {SIZES
                        .iter()
                        .map(|(key, label)| {
                            let k = key.to_string();
                            let pick = key.to_string();
                            view! {
                                <ToggleGroupItem
                                    class="px-4"
                                    title=format!("Schrift: {label}")
                                    pressed=Signal::derive(move || current.get() == k)
                                    on_click=Callback::new(move |()| current.set(pick.clone()))
                                >
                                    {*label}
                                </ToggleGroupItem>
                            }
                        })
                        .collect_view()}
                </ToggleGroup>
            </div>
        </section>
    }
}
