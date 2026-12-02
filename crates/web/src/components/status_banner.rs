//! Two calm notes under the header: "you are offline" and "new version".
//!
//! Checko keeps working offline (everything lives on the device and the
//! service worker keeps the app itself), so offline is no error. A new
//! version is noticed by comparing the app file the page was started with
//! against the one the server offers now.

use std::time::Duration;

use gloo_net::http::Request;
use leptos::prelude::*;

use crate::store::Store;
use crate::sync::Sync;

/// Is the browser online? (Best effort; `true` when unknown.)
pub fn online() -> bool {
    web_sys::window().is_none_or(|w| w.navigator().on_line())
}

/// Name of the app file in an HTML page, e.g. `checko-web-1a2b3c_bg.wasm`.
fn wasm_name(html: &str) -> Option<&str> {
    let from = html.find("checko-web-")?;
    let len = html[from..].find("_bg.wasm")?;
    Some(&html[from..from + len + "_bg.wasm".len()])
}

fn running_wasm() -> Option<String> {
    let html = web_sys::window()?
        .document()?
        .document_element()?
        .outer_html();
    wasm_name(&html).map(str::to_string)
}

async fn newest_wasm() -> Option<String> {
    let resp = Request::get(&format!("{}/", crate::BASE))
        .cache(web_sys::RequestCache::NoCache)
        .send()
        .await
        .ok()?;
    let html = resp.text().await.ok()?;
    wasm_name(&html).map(str::to_string)
}

#[component]
pub fn StatusBanner() -> impl IntoView {
    let store = Store::get();
    let sync = Sync::get();
    let is_online = RwSignal::new(online());
    let update = RwSignal::new(false);

    let on = window_event_listener(leptos::ev::online, move |_| {
        is_online.set(true);
        sync.run(store);
    });
    let off = window_event_listener(leptos::ev::offline, move |_| is_online.set(false));
    on_cleanup(move || {
        on.remove();
        off.remove();
    });

    let check = move || {
        if update.get_untracked() || !online() {
            return;
        }
        leptos::task::spawn_local(async move {
            if let (Some(now), Some(new)) = (running_wasm(), newest_wasm().await) {
                if now != new {
                    update.set(true);
                }
            }
        });
    };
    // a little after the start, when Checko comes back to the front, and every 30 minutes
    set_timeout(check, Duration::from_secs(20));
    let focus = window_event_listener(leptos::ev::focus, move |_| check());
    on_cleanup(move || focus.remove());
    let _ = set_interval_with_handle(check, Duration::from_secs(30 * 60));

    view! {
        <Show when=move || !is_online.get()>
            <div class="info-banner" role="status">
                <span>"Du bist offline. Checko funktioniert weiter, deine Änderungen werden gesendet, sobald du wieder Netz hast."</span>
            </div>
        </Show>
        <Show when=move || update.get()>
            <div class="info-banner" role="status">
                <span>"Eine neue Version von Checko ist da."</span>
                <button type="button" class="btn btn-outline" on:click=move |_| {
                    if let Some(w) = web_sys::window() {
                        let _ = w.location().reload();
                    }
                }>"Neu laden"</button>
            </div>
        </Show>
    }
}
