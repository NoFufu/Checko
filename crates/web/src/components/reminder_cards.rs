//! Karte für eine ausgelöste Erinnerung: „Erledigt“ und ein Menü „Später“
//! (10 Min., 1 Std., morgen früh). Das Menü ist ein Popover (Rust/UI).

use leptos::prelude::*;

use super::icon::{Glyph, Icon};
use super::ui::popover::{Popover, PopoverContent};
use crate::notify::{self, DueReminder};
use crate::store::Store;

#[component]
pub fn ReminderCards() -> impl IntoView {
    let store = Store::get();
    view! {
        <div class="reminder-host" role="region" aria-label="Erinnerungen">
            <For each=move || store.due_reminders.get() key=|r| r.key.clone() let:r>
                <ReminderCard r=r />
            </For>
        </div>
    }
}

#[component]
fn ReminderCard(r: DueReminder) -> impl IntoView {
    let store = Store::get();
    let open = RwSignal::new(false);
    let is_task = r.id().is_some_and(|id| {
        store
            .tasks
            .with_untracked(|ts| ts.iter().any(|t| t.meta.id == id && !t.is_deleted()))
    });
    let key = StoredValue::new(r.key.clone());
    let later = move |minutes: i64, k: String| {
        open.set(false);
        notify::snooze(store, &k, minutes);
    };
    view! {
        <div class="reminder-card" role="alert">
            <span class="reminder-icon"><Icon glyph=Glyph::Bell size=16 /></span>
            <div class="reminder-text">
                <strong>{r.title.clone()}</strong>
                <span class="text-sm text-muted">{r.body()}</span>
            </div>
            <div class="reminder-actions">
                <button type="button" class="btn btn-primary btn-sm" on:click=move |_| notify::mark_done(store, &key.get_value())>
                    {if is_task { "Erledigt" } else { "Verstanden" }}
                </button>
                <Popover open>
                    <button
                        type="button"
                        class="btn btn-outline btn-sm"
                        aria-haspopup="menu"
                        aria-expanded=move || open.get().to_string()
                        on:click=move |_| open.update(|o| *o = !*o)
                    >
                        "Später"
                        <Icon glyph=Glyph::ChevronDown size=12 />
                    </button>
                    <PopoverContent label="Später erinnern" align_end=true>
                        <ul class="pop-list" role="menu">
                            <li role="none">
                                <button type="button" role="menuitem" class="pop-item" on:click=move |_| later(10, key.get_value())>"In 10 Min."</button>
                            </li>
                            <li role="none">
                                <button type="button" role="menuitem" class="pop-item" on:click=move |_| later(60, key.get_value())>"In 1 Std."</button>
                            </li>
                            <li role="none">
                                <button type="button" role="menuitem" class="pop-item" on:click=move |_| { open.set(false); notify::snooze_tomorrow(store, &key.get_value()) }>"Morgen früh (9:00)"</button>
                            </li>
                        </ul>
                    </PopoverContent>
                </Popover>
                <button type="button" class="reminder-x" aria-label="Schließen" on:click=move |_| notify::dismiss(store, &key.get_value())>
                    "×"
                </button>
            </div>
        </div>
    }
}
