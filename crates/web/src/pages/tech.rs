use checko_core::tech_recent;
use leptos::prelude::*;

use crate::components::{
    icon::{Glyph, Icon},
    topbar::Topbar,
};
use crate::store::Store;

/// Technik-Protokoll: pick a room, write what was set up. Only in the Bereich "Arbeit".
#[component]
pub fn TechPage() -> impl IntoView {
    let store = Store::get();
    let room = RwSignal::new(String::new());
    let text = RwSignal::new(String::new());
    let all_rooms = RwSignal::new(false);
    let rooms_text = RwSignal::new(String::new());

    // First room as soon as the list is known.
    Effect::new(move |_| {
        let list = store.profile.with(|p| p.tech_room_list());
        if !list.contains(&room.get_untracked()) {
            room.set(list.first().cloned().unwrap_or_default());
        }
    });

    let save = move || {
        if store.add_tech(&room.get_untracked(), &text.get_untracked()) {
            text.set(String::new());
        }
    };

    let entries = move || {
        let r = room.get();
        let filter = (!all_rooms.get()).then_some(r);
        store.tech.with(|t| {
            tech_recent(t, filter.as_deref(), 30)
                .into_iter()
                .cloned()
                .collect::<Vec<_>>()
        })
    };

    view! {
        <Topbar />
        <div class="page">
            <div class="page-head">
                <div>
                    <h1 class="page-h1">"Technik"</h1>
                    <p class="text-muted">"Was habe ich in welchem Raum aufgebaut?"</p>
                </div>
            </div>
            <Show
                when=move || store.in_work()
                fallback=move || view! {
                    <section class="panel tech-panel">
                        <p class="font-semibold">"Das Technik-Protokoll gibt es nur im Bereich Arbeit."</p>
                        <button
                            type="button"
                            class="btn btn-primary"
                            on:click=move |_| store.space.set(checko_core::WORK_SPACE.to_string())
                        >
                            "Zu Arbeit wechseln"
                        </button>
                    </section>
                }
            >
                <section class="panel tech-panel" aria-label="Neuer Eintrag">
                    <label class="tech-label" for="tech-room">"Raum"</label>
                    <select
                        id="tech-room"
                        class="tech-select"
                        prop:value=move || room.get()
                        on:change=move |ev| room.set(event_target_value(&ev))
                    >
                        <For
                            each=move || store.profile.with(|p| p.tech_room_list())
                            key=|r| r.clone()
                            children=move |r| {
                                let v = r.clone();
                                let sel = r.clone();
                                view! { <option value=v selected=move || room.get() == sel>{r}</option> }
                            }
                        />
                    </select>
                    <label class="tech-label" for="tech-text">"Was ist aufgebaut?"</label>
                    <textarea
                        id="tech-text"
                        class="tech-text"
                        rows="3"
                        placeholder="z. B. Beamer, 2 Mikrofone, HDMI-Kabel"
                        prop:value=move || text.get()
                        on:input=move |ev| text.set(event_target_value(&ev))
                        on:keydown=move |ev| {
                            if ev.key() == "Enter" && (ev.ctrl_key() || ev.meta_key()) {
                                ev.prevent_default();
                                save();
                            }
                        }
                    ></textarea>
                    <div class="tech-actions">
                        <span class="text-sm text-muted">"Datum und Uhrzeit werden automatisch gespeichert."</span>
                        <button
                            type="button"
                            class="btn btn-primary"
                            disabled=move || text.with(|t| t.trim().is_empty())
                            on:click=move |_| save()
                        >
                            <Icon glyph=Glyph::Add size=16 />
                            "Speichern"
                        </button>
                    </div>
                </section>

                <section class="panel tech-panel" aria-label="Letzte Einträge">
                    <div class="tech-head">
                        <h2 class="tech-h2">
                            {move || if all_rooms.get() { "Letzte Einträge (alle Räume)".to_string() } else { format!("Letzte Einträge in {}", room.get()) }}
                        </h2>
                        <label class="tech-check">
                            <input
                                type="checkbox"
                                prop:checked=move || all_rooms.get()
                                on:change=move |ev| all_rooms.set(event_target_checked(&ev))
                            />
                            "Alle Räume"
                        </label>
                    </div>
                    <Show
                        when=move || !entries().is_empty()
                        fallback=|| view! { <p class="empty-line">"Noch nichts eingetragen."</p> }
                    >
                        <ul class="tech-list">
                            <For
                                each=entries
                                key=|e| (e.meta.id, e.meta.updated_at)
                                children=move |e| {
                                    let id = e.meta.id;
                                    view! {
                                        <li class="tech-item">
                                            <div>
                                                <p class="tech-meta">
                                                    <strong>{e.room.clone()}</strong>
                                                    " · "
                                                    {crate::time::local_label(e.meta.created_at)}
                                                </p>
                                                <p class="tech-note">{e.text.clone()}</p>
                                            </div>
                                            <button
                                                type="button"
                                                class="row-btn"
                                                title="Eintrag löschen"
                                                aria-label="Eintrag löschen"
                                                on:click=move |_| store.remove_tech(id)
                                            >
                                                <Icon glyph=Glyph::Trash size=16 />
                                            </button>
                                        </li>
                                    }
                                }
                            />
                        </ul>
                    </Show>
                </section>

                <details
                    class="panel tech-panel"
                    on:toggle=move |_| rooms_text.set(store.profile.with_untracked(|p| p.tech_room_list().join("\n")))
                >
                    <summary class="tech-sum">"Räume bearbeiten"</summary>
                    <p class="text-sm text-muted">"Ein Raum pro Zeile. Die Zahl in eckigen Klammern sind die Plätze."</p>
                    <textarea
                        class="tech-text"
                        rows="8"
                        aria-label="Raumliste"
                        prop:value=move || rooms_text.get()
                        on:input=move |ev| rooms_text.set(event_target_value(&ev))
                    ></textarea>
                    <div class="tech-actions">
                        <span></span>
                        <button type="button" class="btn btn-primary" on:click=move |_| store.set_tech_rooms(&rooms_text.get_untracked())>
                            "Räume speichern"
                        </button>
                    </div>
                </details>
            </Show>
        </div>
    }
}
