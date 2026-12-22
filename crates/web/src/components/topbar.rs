use leptos::prelude::*;

use super::icon::{Glyph, Icon};

/// Page header: theme, settings, notifications and "Neu" on the right
/// (the page itself is already highlighted in the sidebar).
#[component]
pub fn Topbar() -> impl IntoView {
    view! {
            <header class="topbar">
                <super::space_switch::SpaceSwitch />
                <div class="flex items-center gap-2">
                    <super::theme::ThemeSwitch />
                    <a href=format!("{}/einstellungen", crate::BASE) class="btn-icon" aria-label="Einstellungen" title="Einstellungen">
                        <Icon glyph=Glyph::Settings size=18 />
                    </a>
    <a href=format!("{}/einstellungen?tab=erinnerungen", crate::BASE) class="btn-icon" aria-label="Erinnerungen einstellen" title="Erinnerungen">
                        <Icon glyph=Glyph::Bell size=18 />
                    </a>
                    <button
                        type="button"
                        class="btn btn-outline"
                        title="Mit Datum, Erinnerung und Wiederholung (Strg K)"
                        on:click=move |_| crate::store::Store::get().quick_add_open.set(true)
                    >
                        <Icon glyph=Glyph::Add size=16 />
                        "Neu mit Details"
                    </button>
                </div>
            </header>
        }
}

/// Phone-only header: logo, sync state, search/new and settings.
#[component]
pub fn MobileHeader() -> impl IntoView {
    let store = crate::store::Store::get();
    let sync = crate::sync::Sync::get();
    // "+" only where there is no entry field of its own: Heute and Kalender
    let pathname = leptos_router::hooks::use_location().pathname;
    let show_fab = move || {
        let p = pathname.get();
        let p = p
            .strip_prefix(crate::BASE)
            .unwrap_or(&p)
            .trim_end_matches('/');
        p.is_empty() || p == "/kalender"
    };
    let dot = move || match sync.status.get() {
        crate::sync::SyncStatus::Off => ("sync-dot off", "Nur lokal gespeichert"),
        crate::sync::SyncStatus::Syncing => ("sync-dot busy", "Synchronisiere …"),
        crate::sync::SyncStatus::Idle => ("sync-dot ok", "Synchronisiert"),
        crate::sync::SyncStatus::Error(_) => ("sync-dot err", "Sync-Fehler"),
    };
    view! {
        <header class="mobile-header">
            <a href=format!("{}/", crate::BASE) class="mobile-logo" aria-label="TuuDoo Startseite">
                <super::logo::Logo />
            </a>
            <div class="flex items-center gap-1">
                <a href=format!("{}/einstellungen", crate::BASE) class="mobile-sync" title=move || dot().1 aria-label=move || dot().1>
                    <span class=move || dot().0></span>
                </a>
                <button type="button" class="btn-icon" aria-label="Suchen" on:click=move |_| store.quick_add_open.set(true)>
                    <Icon glyph=Glyph::Search size=18 />
                </button>
                <a href=format!("{}/einstellungen", crate::BASE) class="btn-icon" aria-label="Einstellungen">
                    <Icon glyph=Glyph::Settings size=18 />
                </a>
            </div>
        </header>
        <div class="mobile-space"><super::space_switch::SpaceSwitch /></div>
        <Show when=show_fab>
            <button type="button" class="fab" aria-label="Neue Aufgabe" on:click=move |_| store.quick_add_open.set(true)>
                <Icon glyph=Glyph::Add size=26 />
            </button>
        </Show>
    }
}

/// Red bar under the header while syncing fails, so nobody works unknowingly offline.
#[component]
pub fn SyncBanner() -> impl IntoView {
    let sync = crate::sync::Sync::get();
    view! {
        {move || match sync.status.get() {
            // offline is no error: the grey offline note says it
            crate::sync::SyncStatus::Error(e) if super::status_banner::online() => Some(view! {
                <div class="sync-banner" role="alert">
                    <span>"Sync klappt gerade nicht: " {e.trim_end_matches('.').to_string()} ". Deine Änderungen bleiben auf diesem Gerät."</span>
                    <button type="button" class="btn btn-outline" on:click=move |_| sync.run(crate::store::Store::get())>"Nochmal versuchen"</button>
                </div>
            }),
            _ => None,
        }}
    }
}
